//! Story 32-3 — le motif de la couche de services, sur ses deux pilotes
//! (rapports, plan comptable).
//!
//! Ce fichier fige **par la route** ce que chacun des dix-huit handlers de
//! rapport (vingt avant la Story 83-6, qui retire les deux de l'ancien rapport
//! par taux) écrit au journal d'audit (AC9 (b′)) : une table unique
//! ([`TABLE_DES_TRACES`]), paramétrée par des symboles (`$fy`, `$debut`…),
//! résolus à chaque jeu.
//!
//! Fixtures **synthétiques** : `seed_accounting_company`, plus une facture
//! validée et non réglée à une ligne au taux normal, une écriture débitant le
//! compte d'impôt préalable, un projet portant une écriture imputée, et (Story
//! 83-1b) une inscription au registre des assujettis et l'année
//! [`ANNEE_TVA`] réglée en méthode effective, trimestrielle, contre-prestations
//! convenues — le formulaire de décompte y est servi.
#![allow(clippy::too_many_arguments)]

mod common;

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::errors::AppError;
use kesh_api::middleware::auth::CurrentUser;
use kesh_api::services::acces::{ContexteAcces, IdentiteCleMcp, Portee};
use kesh_api::services::formulaire_tva;
use kesh_api::services::plan_comptable;
use kesh_api::services::poignees::{Lecture, Trace};
use kesh_api::services::rapports::{
    self, Affichage, DemandeGrandLivre, DemandeJournaux, DemandePeriode, DemandeProjet, Export,
    FormatExport, ModeProjet, Rapport,
};
use kesh_api::services::vat_xml;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine, Role};
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_report::{GeneralLedger, MAX_LEDGER_LIMIT};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::lecture_seule::{lecture_seule, pool_lecture_seule};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

/// Bornes explicites des demandes qui en portent.
const BORNE_DEBUT: &str = "2026-01-01";
const BORNE_FIN: &str = "2026-12-31";
/// Bornes de l'exercice seedé (`kesh_db::test_fixtures::seed_accounting_company`,
/// `crates/kesh-db/src/test_fixtures.rs:118`) — celles d'une demande sans bornes.
const EXERCICE_DEBUT: &str = "2020-01-01";
const EXERCICE_FIN: &str = "2030-12-31";
/// Story 83-1b — l'année de TVA réglée par les fixtures, et la période du
/// formulaire de la table (premier trimestre ; bornes calendaires dans la
/// ligne 18).
const ANNEE_TVA: i32 = 2026;
const PERIODE_TVA: &str = "1";
/// Un numéro de période hors de `1..=4` pour l'année trimestrielle (cas (c-lec)).
const PERIODE_TVA_INEXISTANTE: &str = "9";

// ============================================================
// Montage HTTP (recopié de `reports_e2e.rs:54-80`)
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config() -> Config {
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

async fn spawn_app(pool: MySqlPool) -> TestApp {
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
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{}", addr),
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

// ============================================================
// Fixtures synthétiques
// ============================================================

/// Ce que posent les fixtures, et dont les symboles de la table ont besoin.
struct Livres {
    seeded: SeededCompany,
    /// Le projet portant une écriture imputée.
    projet_id: i64,
    /// Story 84-3a — le brouillon de décompte de `ANNEE_TVA`/`PERIODE_TVA`
    /// (ligne 25 de la table : son XML).
    depot_tva: i64,
}

impl Livres {
    fn company_id(&self) -> i64 {
        self.seeded.company_id
    }
    fn user_id(&self) -> i64 {
        self.seeded.admin_user_id
    }
    fn fy(&self) -> i64 {
        self.seeded.fiscal_year_id
    }
    /// Le compte du filtre du grand livre (le compte bancaire seedé).
    fn compte(&self) -> i64 {
        self.seeded.accounts["1100"]
    }
}

/// Pose les livres : société seedée, facture validée et non réglée portant une
/// ligne au taux `8.10` (balance âgée), écriture débitant le compte d'impôt
/// préalable (posée pour l'ancien rapport par taux, retiré par la Story 83-6 ;
/// gardée, elle peuple les journaux et le grand livre), projet portant une
/// écriture imputée (rapports de projet).
///
/// ⚠️ Pas d'`INSERT INTO company_invoice_settings` : `seed_accounting_company`
/// pose déjà la ligne (clé `company_id`).
async fn poser_livres(pool: &MySqlPool) -> Livres {
    use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
    use kesh_db::entities::{NewInvoice, NewInvoiceLine};
    use kesh_db::repositories::{contacts, invoices};

    let seeded = seed_accounting_company(pool).await.unwrap();

    let contact_id = contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client Synthétique SA".into(),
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

    // TTC 108.10 : multiple de 0.05, l'arrondi à 5 centimes n'intervient pas.
    let date = NaiveDate::from_ymd_opt(2026, 3, 5).unwrap();
    let (facture, _) = invoices::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation synthétique".into(),
                quantity: dec!(1),
                unit_price: dec!(100),
                vat_rate: dec!(8.10),
            }],
        },
    )
    .await
    .unwrap();
    invoices::validate_invoice(
        pool,
        seeded.company_id,
        facture.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .unwrap();

    // Impôt préalable : débit du compte récupérable configuré (`1000`).
    poser_ecriture(pool, &seeded, "1000", "2000", dec!(8.10), None).await;

    let projet_id: i64 = sqlx::query_scalar(
        "INSERT INTO projects (company_id, parent_id, code, name, archived) \
         VALUES (?, NULL, 'SYNTH', 'Projet synthétique', FALSE) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    poser_ecriture(pool, &seeded, "4000", "2000", dec!(120), Some(projet_id)).await;

    // Story 83-1b : inscrite dès 2020, l'année `ANNEE_TVA` réglée (effective,
    // trimestrielle, contre-prestations convenues) — le formulaire est servi.
    {
        use kesh_core::accounting::vat_codes::VatMethod;
        use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
        use kesh_db::entities::VatRegistrationFields;
        use kesh_db::repositories::vat_settings;
        let mut tx = pool.begin().await.unwrap();
        vat_settings::create_registration_in_tx(
            &mut tx,
            seeded.company_id,
            &VatRegistrationFields {
                registered_from: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
                registered_to: None,
                // Story 83-5b : un UID fictif valide (chiffre de contrôle
                // calculé), que le fichier XML de la ligne 22 exige.
                vat_number: "CHE100000012".into(),
            },
        )
        .await
        .unwrap();
        vat_settings::create_year_in_tx(
            &mut tx,
            seeded.company_id,
            &ReglageAnnee {
                year: ANNEE_TVA,
                method: VatMethod::Effective,
                periodicity: VatPeriodicity::Quarterly,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }

    // Story 84-3a : le brouillon du décompte de la période (terminée au jour de
    // l'horloge de test), figé par le service de création — sans audit (le
    // handler l'écrit).
    let depot_tva = {
        let acces = api_societe(seeded.company_id, seeded.admin_user_id, Role::Admin);
        let horloge = kesh_api::horloge::horloge_de_test();
        let mut tx = pool.begin().await.unwrap();
        let v = kesh_api::services::depots_tva::creer_brouillon_in_tx(
            &mut tx,
            &acces,
            &*horloge,
            ANNEE_TVA,
            PERIODE_TVA.parse().unwrap(),
            kesh_core::accounting::vat_returns::VatReturnKind::Initial,
            None,
            None,
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        v.id
    };

    Livres {
        seeded,
        projet_id,
        depot_tva,
    }
}

/// Une écriture équilibrée au journal des achats, le 2026-06-01.
async fn poser_ecriture(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    debit: &str,
    credit: &str,
    montant: Decimal,
    projet: Option<i64>,
) {
    journal_entries::create(
        pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
            journal: Journal::Achats,
            description: "Écriture synthétique".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: seeded.accounts[debit],
                    debit: montant,
                    credit: Decimal::ZERO,
                    project_id: projet,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: seeded.accounts[credit],
                    debit: Decimal::ZERO,
                    credit: montant,
                    project_id: projet,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .unwrap();
}

// ============================================================
// La table des traces — une ligne par handler (AC6), constante unique
// ============================================================

/// Service de rapport visé par une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Svc {
    Bilan,
    CompteDeResultat,
    Balance,
    Journaux,
    GrandLivre,
    BalanceAgee,
    DepensesProjet,
    RendementProjet,
    /// Story 83-1b — le formulaire de décompte de la TVA d'une période.
    FormulaireTva,
    /// Story 83-3a — la concordance de la TVA d'une période (affichage seul,
    /// sans export : `usage_export` rend `None`).
    ConcordanceTva,
    /// Story 84-3a — le XML d'un décompte déposé (ligne 25 seulement). Hors de
    /// `SERVICES` : jamais servi au MCP (`portee_mcp: None`), il n'entre pas aux
    /// cas par portée de l'AC8 ; son refus et son contrôle positif sont dans
    /// `vat_returns_e2e.rs`.
    DepotTva,
}

/// Usage d'une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Usg {
    Affichage,
    Pdf,
    Csv,
    /// Story 83-5b — le fichier XML du décompte : pas un `Rapport` (C-5b-16,
    /// `FormatExport` reste `Pdf | Csv`), joué par un bras propre de `jouer`.
    Xml,
}

impl Usg {
    fn format(self) -> Option<&'static str> {
        match self {
            Usg::Affichage => None,
            Usg::Pdf => Some("pdf"),
            Usg::Csv => Some("csv"),
            Usg::Xml => Some("xml"),
        }
    }
}

/// La demande d'une ligne, jouée à l'identique au service et par la route.
#[derive(Debug, Clone, Copy)]
enum Dem {
    /// Rapport à période : bornes explicites (`BORNE_*`) ou celles de l'exercice.
    Periode {
        bornes: bool,
        journal: Option<&'static str>,
    },
    /// Grand livre sur `BORNE_*`, filtré sur `$compte` ou non.
    GrandLivre {
        filtre: bool,
    },
    BalanceAgee,
    /// Rapport de projet, en mode `fiscal_year` (exercice, sans bornes) ou
    /// `cumulative`.
    Projet {
        cumule: bool,
    },
    /// Story 83-1b — une période de TVA de `ANNEE_TVA` (`PERIODE_TVA`, ou
    /// `PERIODE_TVA_INEXISTANTE` si `Params::periode_inexistante`).
    PeriodeTva,
}

/// Une ligne de la table des traces.
struct Ligne {
    num: u8,
    nom: &'static str,
    svc: Svc,
    usage: Usg,
    dem: Dem,
    action: &'static str,
    /// `details_json` attendu, écrit avec les symboles `$fy`, `$debut`, `$fin`,
    /// `$du`, `$au`, `$compte`, `$pid`, `$asof`.
    details: &'static str,
}

const SANS_BORNES: Dem = Dem::Periode {
    bornes: false,
    journal: None,
};
const BORNES: Dem = Dem::Periode {
    bornes: true,
    journal: None,
};

/// La table de l'AC9 (b), relue par (b′) — **constante unique**.
const TABLE_DES_TRACES: &[Ligne] = &[
    Ligne {
        num: 1,
        nom: "bilan_affichage",
        svc: Svc::Bilan,
        usage: Usg::Affichage,
        dem: SANS_BORNES,
        action: "report.generated",
        details: r#"{"report_type": "balance-sheet", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 2,
        nom: "bilan_export_pdf",
        svc: Svc::Bilan,
        usage: Usg::Pdf,
        dem: BORNES,
        action: "report.exported",
        details: r#"{"report_type": "balance-sheet", "format": "pdf", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 3,
        nom: "compte_de_resultat_affichage",
        svc: Svc::CompteDeResultat,
        usage: Usg::Affichage,
        dem: BORNES,
        action: "report.generated",
        details: r#"{"report_type": "income-statement", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 4,
        nom: "compte_de_resultat_export_csv",
        svc: Svc::CompteDeResultat,
        usage: Usg::Csv,
        dem: BORNES,
        action: "report.exported",
        details: r#"{"report_type": "income-statement", "format": "csv", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 5,
        nom: "balance_affichage",
        svc: Svc::Balance,
        usage: Usg::Affichage,
        dem: BORNES,
        action: "report.generated",
        details: r#"{"report_type": "trial-balance", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 6,
        nom: "balance_export_pdf",
        svc: Svc::Balance,
        usage: Usg::Pdf,
        dem: BORNES,
        action: "report.exported",
        details: r#"{"report_type": "trial-balance", "format": "pdf", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 7,
        nom: "journaux_affichage_filtre_achats",
        svc: Svc::Journaux,
        usage: Usg::Affichage,
        dem: Dem::Periode {
            bornes: true,
            journal: Some("Achats"),
        },
        action: "report.generated",
        details: r#"{"report_type": "journals", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": "Achats"}"#,
    },
    Ligne {
        num: 8,
        // Filtrée (revue de code P1, E2) : seule ligne qui voie le filtre de
        // journal d'un **export** tracé ; les exports 2, 4 et 6 tiennent le
        // `null` (l'export 10, celui de l'ancien rapport par taux, est retiré
        // par la Story 83-6).
        nom: "journaux_export_csv_filtre_achats",
        svc: Svc::Journaux,
        usage: Usg::Csv,
        dem: Dem::Periode {
            bornes: true,
            journal: Some("Achats"),
        },
        action: "report.exported",
        details: r#"{"report_type": "journals", "format": "csv", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": "Achats"}"#,
    },
    // Story 83-6 : les lignes 9 et 10 (l'ancien rapport par taux, affichage
    // et export PDF) sont retirées avec lui ; les suivantes sont renumérotées.
    Ligne {
        num: 9,
        nom: "grand_livre_affichage_filtre_compte",
        svc: Svc::GrandLivre,
        usage: Usg::Affichage,
        dem: Dem::GrandLivre { filtre: true },
        action: "report.generated",
        details: r#"{"report_type": "general-ledger", "period_start": "$du", "period_end": "$au", "account_ids": ["$compte"]}"#,
    },
    // Story 33-7 (#729) : l'export du grand livre se trace comme un export, avec
    // son format, et non plus comme une consultation.
    Ligne {
        num: 10,
        nom: "grand_livre_export_pdf",
        svc: Svc::GrandLivre,
        usage: Usg::Pdf,
        dem: Dem::GrandLivre { filtre: false },
        action: "report.exported",
        details: r#"{"report_type": "general-ledger", "format": "pdf", "period_start": "$du", "period_end": "$au", "account_ids": null}"#,
    },
    Ligne {
        num: 11,
        nom: "balance_agee_affichage",
        svc: Svc::BalanceAgee,
        usage: Usg::Affichage,
        dem: Dem::BalanceAgee,
        action: "report.generated",
        details: r#"{"report_type": "aged-receivables", "as_of": "$asof"}"#,
    },
    Ligne {
        num: 12,
        nom: "balance_agee_export_csv",
        svc: Svc::BalanceAgee,
        usage: Usg::Csv,
        dem: Dem::BalanceAgee,
        action: "report.exported",
        details: r#"{"report_type": "aged-receivables", "format": "csv", "as_of": "$asof"}"#,
    },
    Ligne {
        num: 13,
        nom: "depenses_projet_affichage_fiscal_year",
        svc: Svc::DepensesProjet,
        usage: Usg::Affichage,
        dem: Dem::Projet { cumule: false },
        action: "report.generated",
        details: r#"{"report_type": "project-expenses", "project_id": "$pid", "mode": "fiscal_year"}"#,
    },
    Ligne {
        num: 14,
        nom: "depenses_projet_export_pdf_fiscal_year",
        svc: Svc::DepensesProjet,
        usage: Usg::Pdf,
        dem: Dem::Projet { cumule: false },
        action: "report.exported",
        details: r#"{"report_type": "project-expenses", "format": "pdf", "project_id": "$pid", "mode": "fiscal_year"}"#,
    },
    Ligne {
        num: 15,
        nom: "rendement_projet_affichage_cumulative",
        svc: Svc::RendementProjet,
        usage: Usg::Affichage,
        dem: Dem::Projet { cumule: true },
        action: "report.generated",
        details: r#"{"report_type": "project-return", "project_id": "$pid", "mode": "cumulative"}"#,
    },
    Ligne {
        num: 16,
        nom: "rendement_projet_export_csv_cumulative",
        svc: Svc::RendementProjet,
        usage: Usg::Csv,
        dem: Dem::Projet { cumule: true },
        action: "report.exported",
        details: r#"{"report_type": "project-return", "format": "csv", "project_id": "$pid", "mode": "cumulative"}"#,
    },
    Ligne {
        num: 17,
        // Story 32-4a (#738 P2-2) : seule ligne qui trace les journaux SANS
        // filtre — un filtre absent tracé comme présent n'était vu par aucune
        // ligne ; la 7 reste filtrée (seule à exercer « affichage avec
        // filtre »). Deuxième ligne du couple (Journaux, Affichage).
        nom: "journaux_affichage_sans_filtre",
        svc: Svc::Journaux,
        usage: Usg::Affichage,
        dem: BORNES,
        action: "report.generated",
        details: r#"{"report_type": "journals", "fiscal_year_id": "$fy", "period_start": "$debut", "period_end": "$fin", "journal_filter": null}"#,
    },
    Ligne {
        num: 18,
        // Story 83-1b (AC-7) : bornes calendaires du premier trimestre de
        // `ANNEE_TVA`, pas d'exercice ; l'export : lignes 19 et 20 (Story 83-2a ;
        // 20 à 22 avant la Story 83-6).
        nom: "formulaire_tva_affichage",
        svc: Svc::FormulaireTva,
        usage: Usg::Affichage,
        dem: Dem::PeriodeTva,
        action: "report.generated",
        details: r#"{"report_type": "vat-form", "year": 2026, "period": 1, "period_start": "2026-01-01", "period_end": "2026-03-31"}"#,
    },
    Ligne {
        num: 19,
        // Story 83-2a (AC-3) : l'export du formulaire, mêmes clés que
        // l'affichage plus `format` (patron des exports à période).
        nom: "formulaire_tva_export_pdf",
        svc: Svc::FormulaireTva,
        usage: Usg::Pdf,
        dem: Dem::PeriodeTva,
        action: "report.exported",
        details: r#"{"report_type": "vat-form", "format": "pdf", "year": 2026, "period": 1, "period_start": "2026-01-01", "period_end": "2026-03-31"}"#,
    },
    Ligne {
        num: 20,
        nom: "formulaire_tva_export_csv",
        svc: Svc::FormulaireTva,
        usage: Usg::Csv,
        dem: Dem::PeriodeTva,
        action: "report.exported",
        details: r#"{"report_type": "vat-form", "format": "csv", "year": 2026, "period": 1, "period_start": "2026-01-01", "period_end": "2026-03-31"}"#,
    },
    Ligne {
        num: 21,
        // Story 83-3a (AC-10) : la concordance, affichage seul, bornes
        // calendaires du premier trimestre de `ANNEE_TVA`.
        nom: "concordance_tva_affichage",
        svc: Svc::ConcordanceTva,
        usage: Usg::Affichage,
        dem: Dem::PeriodeTva,
        action: "report.generated",
        details: r#"{"report_type": "vat-concordance", "year": 2026, "period": 1, "period_start": "2026-01-01", "period_end": "2026-03-31"}"#,
    },
    Ligne {
        num: 22,
        // Story 83-5b (AC-10, C-5b-15) : le fichier XML du décompte, demande sans
        // paramètre (type 1, arrondi de l'année) ; clés de l'export plus le type,
        // l'arrondi et le 500 du fichier ; bornes calendaires.
        nom: "formulaire_tva_export_xml",
        svc: Svc::FormulaireTva,
        usage: Usg::Xml,
        dem: Dem::PeriodeTva,
        action: "report.exported",
        details: r#"{"report_type": "vat-form", "format": "xml", "year": 2026, "period": 1, "period_start": "2026-01-01", "period_end": "2026-03-31", "submission_type": 1, "rounding": "cent", "payable_tax": "0.00"}"#,
    },
    Ligne {
        num: 23,
        // Story 84-3a (C-3a-13) : le XML d'un décompte déposé (ici le brouillon de
        // `poser_livres`), `report_type` `vat-return`, sans bornes.
        nom: "depot_tva_export_xml",
        svc: Svc::DepotTva,
        usage: Usg::Xml,
        dem: Dem::PeriodeTva,
        action: "report.exported",
        details: r#"{"report_type": "vat-return", "format": "xml", "vat_return_id": "$vrid", "year": 2026, "period": 1, "kind": "initial", "revision": 1, "status": "draft", "submission_type": 1}"#,
    },
];

/// Les valeurs des symboles d'une ligne.
struct Symboles {
    fy: i64,
    debut: String,
    fin: String,
    du: String,
    au: String,
    compte: i64,
    pid: i64,
    asof: String,
    /// Story 84-3a — l'identifiant du brouillon de `poser_livres`.
    vrid: i64,
}

impl Symboles {
    fn valeur(&self, symbole: &str) -> Value {
        match symbole {
            "$vrid" => json!(self.vrid),
            "$fy" => json!(self.fy),
            "$debut" => json!(self.debut),
            "$fin" => json!(self.fin),
            "$du" => json!(self.du),
            "$au" => json!(self.au),
            "$compte" => json!(self.compte),
            "$pid" => json!(self.pid),
            "$asof" => json!(self.asof),
            autre => panic!("symbole inconnu dans la table : {autre}"),
        }
    }
}

/// Résout le gabarit `details` d'une ligne : chaque chaîne `$…` est remplacée
/// par la valeur de son symbole.
fn resoudre(gabarit: &str, symboles: &Symboles) -> Value {
    fn remplacer(v: &mut Value, s: &Symboles) {
        match v {
            Value::String(x) if x.starts_with('$') => *v = s.valeur(x),
            Value::Array(a) => a.iter_mut().for_each(|e| remplacer(e, s)),
            Value::Object(o) => o.values_mut().for_each(|e| remplacer(e, s)),
            _ => {}
        }
    }
    let mut v: Value = serde_json::from_str(gabarit).expect("gabarit JSON valide");
    remplacer(&mut v, symboles);
    v
}

/// Une trace lue au journal d'audit.
#[derive(Debug)]
struct LigneAudit {
    action: String,
    entity_type: String,
    entity_id: i64,
    details: Value,
}

/// Plus grand `id` de `audit_log` (0 si vide) — repère avant un appel.
async fn repere_audit(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar::<_, Option<i64>>("SELECT MAX(id) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
        .unwrap_or(0)
}

/// Les traces de l'utilisateur écrites après le repère.
async fn traces_depuis(pool: &MySqlPool, user_id: i64, repere: i64) -> Vec<LigneAudit> {
    let rows: Vec<(String, String, i64, Option<Vec<u8>>)> = sqlx::query_as(
        "SELECT action, entity_type, entity_id, details_json FROM audit_log \
         WHERE user_id = ? AND id > ? ORDER BY id",
    )
    .bind(user_id)
    .bind(repere)
    .fetch_all(pool)
    .await
    .unwrap();
    rows.into_iter()
        .map(|(action, entity_type, entity_id, details)| LigneAudit {
            action,
            entity_type,
            entity_id,
            details: details
                .map(|b| serde_json::from_slice(&b).expect("details_json JSON valide"))
                .unwrap_or(Value::Null),
        })
        .collect()
}

/// Vérifie qu'un appel a écrit **exactement une** trace, égale à la ligne de la
/// table (pour l'un des `attendus` — plusieurs seulement pour `$asof`, accepté
/// à la date d'avant ou d'après l'appel). Rend le message d'échec, nommé.
fn verifier_trace(
    volet: &str,
    ligne: &Ligne,
    traces: &[LigneAudit],
    attendus: &[Value],
) -> Result<(), String> {
    let nom = format!("{volet}#{} {}", ligne.num, ligne.nom);
    if traces.len() != 1 {
        return Err(format!(
            "{nom} : {} trace(s) neuve(s), une attendue : {traces:?}",
            traces.len()
        ));
    }
    let t = &traces[0];
    if t.action != ligne.action {
        return Err(format!(
            "{nom} : action {:?}, attendue {:?}",
            t.action, ligne.action
        ));
    }
    if t.entity_type != "report" || t.entity_id != 0 {
        return Err(format!(
            "{nom} : entité ({:?}, {}), attendue (\"report\", 0)",
            t.entity_type, t.entity_id
        ));
    }
    if !attendus.contains(&t.details) {
        return Err(format!(
            "{nom} : details_json {}, attendu {}",
            t.details,
            attendus
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(" ou ")
        ));
    }
    Ok(())
}

// ============================================================
// AC9 (b′) — la même table, par la route
// ============================================================

/// La requête HTTP d'une ligne (route du tableau de l'AC6).
fn requete(ligne: &Ligne, livres: &Livres) -> String {
    // Story 83-1b : le formulaire de TVA vit sous `/vat-periods` ; son export
    // (Story 83-2a) sous `…/form/export?format=…`. Story 83-3a : la
    // concordance sous `…/concordance`, sans export.
    // Story 84-3a : le XML d'un décompte déposé, sous `/vat-returns/{id}/xml`.
    if ligne.svc == Svc::DepotTva {
        return format!("/api/v1/vat-returns/{}/xml", livres.depot_tva);
    }
    if let Dem::PeriodeTva = ligne.dem {
        let periode = format!("/api/v1/vat-periods/{ANNEE_TVA}/{PERIODE_TVA}");
        // Story 83-5b : le fichier XML sous `…/xml`, **sans** `format=` (C-5b-16).
        if ligne.usage == Usg::Xml {
            assert_eq!(ligne.svc, Svc::FormulaireTva, "seul le formulaire a un XML");
            return format!("{periode}/xml");
        }
        return match (ligne.svc, ligne.usage.format()) {
            (Svc::FormulaireTva, None) => format!("{periode}/form"),
            (Svc::FormulaireTva, Some(f)) => format!("{periode}/form/export?format={f}"),
            (Svc::ConcordanceTva, None) => format!("{periode}/concordance"),
            (Svc::ConcordanceTva, Some(f)) => panic!("la concordance n'a pas d'export ({f})"),
            (autre, _) => panic!("{autre:?} ne vit pas sous /vat-periods"),
        };
    }
    let base = |chemin: &str| {
        let export = if ligne.usage == Usg::Affichage {
            ""
        } else {
            "/export"
        };
        format!("/api/v1/reports/{chemin}{export}")
    };
    let mut params: Vec<String> = Vec::new();
    let chemin = match ligne.dem {
        Dem::Periode { bornes, journal } => {
            params.push(format!("fiscalYearId={}", livres.fy()));
            if bornes {
                params.push(format!("periodStart={BORNE_DEBUT}&periodEnd={BORNE_FIN}"));
            }
            if let Some(j) = journal {
                params.push(format!("journal={j}"));
            }
            base(match ligne.svc {
                Svc::Bilan => "balance-sheet",
                Svc::CompteDeResultat => "income-statement",
                Svc::Balance => "trial-balance",
                Svc::Journaux => "journals",
                autre => panic!("{autre:?} n'est pas un rapport à période"),
            })
        }
        Dem::GrandLivre { filtre } => {
            params.push(format!("from={BORNE_DEBUT}&to={BORNE_FIN}"));
            if filtre {
                params.push(format!("accountIds={}", livres.compte()));
            }
            base("general-ledger")
        }
        Dem::BalanceAgee => base("aged-receivables"),
        Dem::Projet { cumule } => {
            params.push(format!("projectId={}", livres.projet_id));
            if cumule {
                params.push("mode=cumulative".into());
            } else {
                params.push(format!("mode=fiscal_year&fiscalYearId={}", livres.fy()));
            }
            base(match ligne.svc {
                Svc::DepensesProjet => "project-expenses",
                Svc::RendementProjet => "project-return",
                autre => panic!("{autre:?} n'est pas un rapport de projet"),
            })
        }
        Dem::PeriodeTva => panic!("période de TVA : chemin rendu plus haut"),
    };
    if let Some(f) = ligne.usage.format() {
        params.push(format!("format={f}"));
    }
    if params.is_empty() {
        chemin
    } else {
        format!("{chemin}?{}", params.join("&"))
    }
}

/// Les symboles d'une ligne jouée par la route : `debut`/`fin` sont ceux de la
/// demande, ou ceux de l'exercice seedé pour la ligne sans bornes.
fn symboles_route(ligne: &Ligne, livres: &Livres, asof: NaiveDate) -> Symboles {
    let (debut, fin) = match ligne.dem {
        Dem::Periode { bornes: false, .. } => (EXERCICE_DEBUT, EXERCICE_FIN),
        _ => (BORNE_DEBUT, BORNE_FIN),
    };
    Symboles {
        fy: livres.fy(),
        debut: debut.into(),
        fin: fin.into(),
        du: BORNE_DEBUT.into(),
        au: BORNE_FIN.into(),
        compte: livres.compte(),
        pid: livres.projet_id,
        asof: asof.format("%Y-%m-%d").to_string(),
        vrid: livres.depot_tva,
    }
}

/// AC9 (b′) — pour chacune des vingt-trois lignes (la 22, le fichier XML du
/// décompte, Story 83-5b ; la 23, le XML d'un décompte déposé, Story 84-3a ; les
/// deux de l'ancien rapport par taux retirées par la Story 83-6), la requête de sa
/// route, puis exactement une trace neuve égale à la ligne. Seul volet qui voie un
/// handler appeler le mauvais service.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn table_des_traces_par_la_route(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(livres.user_id(), "Admin", livres.company_id());
    assert_eq!(
        TABLE_DES_TRACES.len(),
        23,
        "vingt-trois lignes pour vingt-deux couples (service, usage)"
    );
    let couples: BTreeSet<(u8, u8)> = TABLE_DES_TRACES
        .iter()
        .map(|l| (l.svc as u8, l.usage as u8))
        .collect();
    assert_eq!(couples.len(), 22, "vingt-deux couples (service, usage)");

    let mut echecs = Vec::new();
    for ligne in TABLE_DES_TRACES {
        // Story 35-5b : le jour de l'horloge de test, celui que lisent les rapports.
        let avant = common::jour::aujourd_hui_test();
        let repere = repere_audit(&pool).await;
        let url = requete(ligne, &livres);
        let resp = app
            .client
            .get(app.url(&url))
            .bearer_auth(&jwt)
            .send()
            .await
            .unwrap();
        let apres = common::jour::aujourd_hui_test();
        if resp.status() != 200 {
            echecs.push(format!(
                "route#{} {} : {url} → {}",
                ligne.num,
                ligne.nom,
                resp.status()
            ));
            continue;
        }
        let traces = traces_depuis(&pool, livres.user_id(), repere).await;
        let attendus: Vec<Value> = [avant, apres]
            .iter()
            .map(|d| resoudre(ligne.details, &symboles_route(ligne, &livres, *d)))
            .collect();
        if let Err(e) = verifier_trace("route", ligne, &traces, &attendus) {
            echecs.push(e);
        }
    }
    assert!(echecs.is_empty(), "AC9 (b′) :\n{}", echecs.join("\n"));
}

// ============================================================
// Au niveau du service : contextes, poignées, demandes
// ============================================================

/// Les dix services de rapport (le formulaire de TVA depuis la Story 83-1b, la
/// concordance depuis la Story 83-3a ; l'ancien rapport par taux retiré
/// par la Story 83-6).
const SERVICES: [Svc; 10] = [
    Svc::Bilan,
    Svc::CompteDeResultat,
    Svc::Balance,
    Svc::Journaux,
    Svc::GrandLivre,
    Svc::BalanceAgee,
    Svc::DepensesProjet,
    Svc::RendementProjet,
    Svc::FormulaireTva,
    Svc::ConcordanceTva,
];

/// Un id positif qu'aucune fixture ne pose.
const INEXISTANT: i64 = 999_999_999;

// `pool_lecture_seule` et `lecture_seule` (la `Lecture` du chapeau de l'AC9) :
// `tests/common/lecture_seule.rs`, partagées avec `services_rollout.rs`
// (Story 32-4a, C-32-4a-9).

fn mcp(livres: &Livres, portees: &[Portee]) -> ContexteAcces {
    ContexteAcces::mcp(
        IdentiteCleMcp {
            company_id: livres.company_id(),
            user_id: livres.user_id(),
            cle_id: 1,
        },
        portees.iter().copied().collect::<BTreeSet<_>>(),
    )
}

fn mcp_societe(company_id: i64, user_id: i64, portees: &[Portee]) -> ContexteAcces {
    ContexteAcces::mcp(
        IdentiteCleMcp {
            company_id,
            user_id,
            cle_id: 1,
        },
        portees.iter().copied().collect(),
    )
}

/// Les cinq portées : l'énumération unique de la base (Story 32-5b, AC-b2).
const TOUTES: [Portee; 5] = Portee::ALL;

/// Toutes les portées **sauf** `p` — la clé la plus riche à qui manque la
/// portée exigée (Story 32-5b, AC-b2) : un refus qui tient contre elle tient
/// contre toute clé privée de `p`.
fn toutes_sauf(p: Portee) -> Vec<Portee> {
    TOUTES.into_iter().filter(|q| *q != p).collect()
}

fn api(livres: &Livres, role: Role) -> ContexteAcces {
    api_societe(livres.company_id(), livres.user_id(), role)
}

fn api_societe(company_id: i64, user_id: i64, role: Role) -> ContexteAcces {
    ContexteAcces::depuis_api(&CurrentUser {
        user_id,
        role,
        company_id,
        exp: i64::MAX,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    })
}

/// Portée qu'exige l'affichage d'un service.
fn portee_exigee(svc: Svc) -> Portee {
    match svc {
        Svc::BalanceAgee => Portee::InvoicesRead,
        // Story 83-1b : les exigences du formulaire de TVA (C-1-13). Même portée
        // que le bras par défaut, écrite à part pour que la concordance de la
        // 83-3a (C-3a-10) y pose la sienne sans toucher aux autres services.
        Svc::FormulaireTva => Portee::BooksRead,
        // Story 83-3a : les exigences du formulaire (aucun outil MCP n'expose la
        // concordance, mais le service exige la même portée).
        Svc::ConcordanceTva => Portee::BooksRead,
        _ => Portee::BooksRead,
    }
}

/// Les quatre autres portées — insuffisantes, même ensemble.
fn autres_portees(svc: Svc) -> Vec<Portee> {
    toutes_sauf(portee_exigee(svc))
}

/// Demande par défaut d'un service.
fn dem_defaut(svc: Svc) -> Dem {
    match svc {
        Svc::GrandLivre => Dem::GrandLivre { filtre: false },
        Svc::BalanceAgee => Dem::BalanceAgee,
        Svc::DepensesProjet | Svc::RendementProjet => Dem::Projet { cumule: false },
        Svc::FormulaireTva => Dem::PeriodeTva,
        Svc::ConcordanceTva => Dem::PeriodeTva,
        _ => BORNES,
    }
}

/// Usage d'export d'un service (la balance âgée n'exporte qu'en CSV), `None`
/// pour un service sans export (Story 83-1b : la forme `Option`, que les
/// boucles d'export sautent ; la concordance de 83-3a n'aura pas d'export). Le
/// formulaire de TVA est générique sur l'usage dès la 83-1b ; son export a sa
/// route depuis la 83-2a (lignes 19 et 20 de la table).
fn usage_export(svc: Svc) -> Option<Usg> {
    // Les boucles qui sautent un service sans export (`let Some(export) = …
    // else { continue }`) sautent la concordance de la 83-3a (C-1b-6,
    // C-3a-10), qui n'a pas d'export.
    match svc {
        Svc::BalanceAgee => Some(Usg::Csv),
        Svc::FormulaireTva => Some(Usg::Pdf),
        Svc::ConcordanceTva => None,
        _ => Some(Usg::Pdf),
    }
}

/// Paramètres des demandes — modifiés par les cas (c) de l'AC8.
#[derive(Debug, Clone, Copy)]
struct Params {
    fy: i64,
    pid: i64,
    compte: i64,
    /// Grand livre : bornes inversées (`from > to`).
    gl_inverse: bool,
    /// Formulaire de TVA : numéro de période hors de `1..=n` (Story 83-1b).
    periode_inexistante: bool,
    /// Story 84-3a — le brouillon de décompte de `poser_livres`.
    depot_tva: i64,
}

impl Params {
    fn de(livres: &Livres) -> Self {
        Self {
            fy: livres.fy(),
            pid: livres.projet_id,
            compte: livres.compte(),
            gl_inverse: false,
            periode_inexistante: false,
            depot_tva: livres.depot_tva,
        }
    }

    /// Le numéro de période du formulaire de TVA (segment de chemin).
    fn periode_tva(&self) -> &'static str {
        if self.periode_inexistante {
            PERIODE_TVA_INEXISTANTE
        } else {
            PERIODE_TVA
        }
    }
}

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn demande_periode(dem: Dem, p: &Params) -> DemandePeriode {
    let bornes = matches!(dem, Dem::Periode { bornes: true, .. });
    DemandePeriode {
        fiscal_year_id: p.fy,
        period_start: bornes.then(|| date(BORNE_DEBUT)),
        period_end: bornes.then(|| date(BORNE_FIN)),
    }
}

fn demande_journaux(dem: Dem, p: &Params) -> DemandeJournaux {
    let journal = match dem {
        Dem::Periode {
            journal: Some("Achats"),
            ..
        } => Some(Journal::Achats),
        Dem::Periode {
            journal: Some(autre),
            ..
        } => panic!("journal non prévu par la table : {autre}"),
        _ => None,
    };
    DemandeJournaux {
        periode: demande_periode(dem, p),
        journal,
    }
}

fn demande_grand_livre(dem: Dem, p: &Params) -> DemandeGrandLivre {
    let filtre = matches!(dem, Dem::GrandLivre { filtre: true });
    let (from, to) = if p.gl_inverse {
        (date(BORNE_FIN), date(BORNE_DEBUT))
    } else {
        (date(BORNE_DEBUT), date(BORNE_FIN))
    };
    DemandeGrandLivre {
        from,
        to,
        account_ids: filtre.then(|| p.compte.to_string()),
        include_zero: false,
        offset: None,
        limit: None,
        focus_entry_id: None,
        with_documents: true,
    }
}

fn demande_projet(dem: Dem, p: &Params) -> DemandeProjet {
    let cumule = matches!(dem, Dem::Projet { cumule: true });
    DemandeProjet {
        project_id: p.pid,
        mode: if cumule {
            ModeProjet::Cumule
        } else {
            ModeProjet::Exercice
        },
        fiscal_year_id: (!cumule).then_some(p.fy),
        period_start: None,
        period_end: None,
    }
}

/// Ce qu'expose un `Rapport` — relevé **avant** `afficher`/`exporter`.
#[derive(Debug, Default)]
struct Releve {
    periode: Option<(NaiveDate, NaiveDate)>,
    bornes_gl: Option<(NaiveDate, NaiveDate)>,
    as_of: Option<NaiveDate>,
    /// `AgedReceivables.as_of` du contenu (balance âgée seulement).
    as_of_contenu: Option<NaiveDate>,
}

fn relever<T, U>(r: &Rapport<T, U>) -> Releve {
    Releve {
        periode: r.periode().map(|p| (p.start_date, p.end_date)),
        bornes_gl: r.bornes_grand_livre().map(|p| (p.from, p.to)),
        as_of: r.as_of(),
        as_of_contenu: None,
    }
}

/// Ce que fait le test du `Rapport` rendu par le service.
#[derive(Clone, Copy)]
enum Fin<'a> {
    /// L'abandonner sans tracer.
    Aucune,
    /// `afficher`/`exporter` sur cette `Trace`, rendu réussi.
    Tracer(&'a Trace),
    /// `exporter` avec un rendu qui échoue (en affichage : comme `Tracer`).
    RenduEnEchec(&'a Trace),
}

impl<'a> Fin<'a> {
    fn trace(self) -> Option<&'a Trace> {
        match self {
            Fin::Aucune => None,
            Fin::Tracer(t) | Fin::RenduEnEchec(t) => Some(t),
        }
    }
}

fn format_de(usage: Usg) -> FormatExport {
    match usage {
        Usg::Pdf => FormatExport::Pdf,
        Usg::Csv => FormatExport::Csv,
        Usg::Affichage => panic!("pas de format en affichage"),
        Usg::Xml => panic!("le XML n'est pas un FormatExport (C-5b-16)"),
    }
}

fn rendu_en_echec() -> AppError {
    AppError::Internal("rendu en échec (test)".into())
}

/// Appelle un service générique sur l'usage, puis applique la `Fin`.
macro_rules! servir {
    ($usage:expr, $fin:expr, |$u:ident| $appel:expr) => {{
        match $usage {
            Usg::Affichage => {
                let $u = Affichage;
                let r = $appel.await?;
                let rel = relever(&r);
                if let Some(t) = $fin.trace() {
                    let _ = r.afficher(t).await;
                }
                rel
            }
            Usg::Pdf | Usg::Csv => {
                let $u = Export(format_de($usage));
                let r = $appel.await?;
                let rel = relever(&r);
                match $fin {
                    Fin::Aucune => {}
                    Fin::Tracer(t) => {
                        r.exporter(t, |_| Ok(Vec::new())).await?;
                    }
                    Fin::RenduEnEchec(t) => {
                        r.exporter(t, |_| Err(rendu_en_echec())).await?;
                    }
                }
                rel
            }
            Usg::Xml => panic!("le XML n'est pas un Rapport : bras propre de `jouer`"),
        }
    }};
}

/// Joue un service de rapport (service, usage, demande) dans un contexte et
/// sur une `Lecture`, puis applique la `Fin`.
async fn jouer(
    svc: Svc,
    usage: Usg,
    dem: Dem,
    p: &Params,
    a: &ContexteAcces,
    l: &Lecture,
    fin: Fin<'_>,
) -> Result<Releve, AppError> {
    let rel = match svc {
        Svc::Bilan => servir!(usage, fin, |u| rapports::bilan(
            a,
            l,
            demande_periode(dem, p),
            u
        )),
        Svc::CompteDeResultat => servir!(usage, fin, |u| rapports::compte_de_resultat(
            a,
            l,
            demande_periode(dem, p),
            u
        )),
        Svc::Balance => servir!(usage, fin, |u| rapports::balance(
            a,
            l,
            demande_periode(dem, p),
            u
        )),
        Svc::Journaux => servir!(usage, fin, |u| rapports::journaux(
            a,
            l,
            demande_journaux(dem, p),
            u
        )),
        Svc::GrandLivre => servir!(usage, fin, |u| rapports::grand_livre(
            a,
            l,
            demande_grand_livre(dem, p),
            u
        )),
        Svc::DepensesProjet => servir!(usage, fin, |u| rapports::depenses_projet(
            a,
            l,
            demande_projet(dem, p),
            u
        )),
        Svc::RendementProjet => servir!(usage, fin, |u| rapports::rendement_projet(
            a,
            l,
            demande_projet(dem, p),
            u
        )),
        Svc::FormulaireTva => {
            assert!(
                matches!(dem, Dem::PeriodeTva),
                "formulaire de TVA : demande {dem:?}"
            );
            if usage == Usg::Xml {
                // Story 83-5b (AC-10) : le service XML, appelé comme la route ;
                // il trace lui-même un succès sur la `Trace` donnée.
                let Fin::Tracer(t) = fin else {
                    panic!("XML : seule la fin Tracer a un sens (le service trace son succès)");
                };
                vat_xml::xml_tva(
                    a,
                    l,
                    t,
                    vat_xml::DemandeXml {
                        year: ANNEE_TVA,
                        period: p.periode_tva().to_string(),
                        type_de_depot: kesh_vat::SubmissionType::FirstFiling,
                        arrondi: None,
                        acknowledge_lines_not_counted: false,
                    },
                )
                .await?;
                // Bornes calendaires de la période (symboles `$debut`/`$fin`), par
                // la fonction pure de 83-1a.
                let n: u32 = p.periode_tva().parse().expect("période numérique");
                let cal = kesh_core::accounting::vat_form::periode(
                    ANNEE_TVA,
                    kesh_core::accounting::vat_settings::VatPeriodicity::Quarterly,
                    n,
                )
                .expect("période de l'année trimestrielle");
                return Ok(Releve {
                    periode: Some((cal.du, cal.au)),
                    ..Releve::default()
                });
            }
            servir!(usage, fin, |u| rapports::formulaire_tva_rapport(
                a,
                l,
                ANNEE_TVA,
                p.periode_tva(),
                u
            ))
        }
        Svc::ConcordanceTva => {
            assert!(
                matches!(dem, Dem::PeriodeTva),
                "concordance de la TVA : demande {dem:?}"
            );
            match usage {
                Usg::Affichage => {
                    let r = rapports::concordance_tva_rapport(
                        a,
                        l,
                        ANNEE_TVA,
                        p.periode_tva(),
                        Affichage,
                    )
                    .await?;
                    let rel = relever(&r);
                    if let Some(t) = fin.trace() {
                        let _ = r.afficher(t).await;
                    }
                    rel
                }
                Usg::Pdf | Usg::Csv | Usg::Xml => {
                    panic!("la concordance n'a pas d'export ({usage:?})")
                }
            }
        }
        Svc::DepotTva => {
            // Story 84-3a (C-3a-13) : le XML d'un décompte déposé, appelé comme
            // la route ; le service trace lui-même un succès.
            assert_eq!(usage, Usg::Xml, "décompte déposé : XML seulement");
            let Fin::Tracer(t) = fin else {
                panic!("XML : seule la fin Tracer a un sens (le service trace son succès)");
            };
            kesh_api::services::depots_tva::xml_du_depot(a, l, t, p.depot_tva).await?;
            Releve::default()
        }
        Svc::BalanceAgee => match usage {
            Usg::Affichage => {
                let r = rapports::balance_agee(a, l, Affichage).await?;
                let mut rel = relever(&r);
                if let Some(t) = fin.trace() {
                    rel.as_of_contenu = Some(r.afficher(t).await.as_of);
                }
                rel
            }
            Usg::Pdf | Usg::Csv => {
                let r = rapports::balance_agee(a, l, Export(format_de(usage))).await?;
                let mut rel = relever(&r);
                let mut vu = None;
                match fin {
                    Fin::Aucune => {}
                    Fin::Tracer(t) => {
                        r.exporter(t, |c| {
                            vu = Some(c.as_of);
                            Ok(Vec::new())
                        })
                        .await?;
                    }
                    Fin::RenduEnEchec(t) => {
                        r.exporter(t, |_| Err(rendu_en_echec())).await?;
                    }
                }
                rel.as_of_contenu = vu;
                rel
            }
            Usg::Xml => panic!("la balance âgée n'a pas de XML"),
        },
    };
    Ok(rel)
}

/// Résumé d'un résultat pour les messages d'échec.
fn resume(r: &Result<Releve, AppError>) -> String {
    match r {
        Ok(_) => "Ok".into(),
        Err(e) => format!("Err({e:?})"),
    }
}

// ============================================================
// AC8 — un test de refus par service, et son contrôle positif
// ============================================================

/// AC8 (a) — canal MCP sans la portée exigée (portées vides, puis les quatre
/// autres portées ensemble — Story 32-5b, AC-b2) → `Forbidden`, pour les dix
/// services.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_a_refus_mcp_sans_la_portee(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        for portees in [vec![], autres_portees(svc)] {
            let r = jouer(
                svc,
                Usg::Affichage,
                dem_defaut(svc),
                &p,
                &mcp(&livres, &portees),
                &lecture,
                Fin::Aucune,
            )
            .await;
            if !matches!(r, Err(AppError::Forbidden)) {
                echecs.push(format!(
                    "AC8 (a) {svc:?} portées {portees:?} : {}",
                    resume(&r)
                ));
            }
        }
    }
    for portees in [vec![], toutes_sauf(Portee::BooksRead)] {
        let r = plan_comptable::lister(&mcp(&livres, &portees), &lecture, false).await;
        if !matches!(r, Err(AppError::Forbidden)) {
            echecs.push(format!(
                "AC8 (a) lister portées {portees:?} : {:?}",
                r.err()
            ));
        }
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC8 (b) — contrôle positif : canal MCP avec la portée exigée → `Ok`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_b_controle_positif_mcp_avec_la_portee(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        let r = jouer(
            svc,
            Usg::Affichage,
            dem_defaut(svc),
            &p,
            &mcp(&livres, &[portee_exigee(svc)]),
            &lecture,
            Fin::Aucune,
        )
        .await;
        if r.is_err() {
            echecs.push(format!("AC8 (b) {svc:?} : {}", resume(&r)));
        }
    }
    let r = plan_comptable::lister(&mcp(&livres, &[Portee::BooksRead]), &lecture, false).await;
    if let Err(e) = r {
        echecs.push(format!("AC8 (b) lister : {e:?}"));
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// Un cas (c) : sans portée → `Forbidden` ; avec la portée (contrôle) → une
/// erreur qui n'est pas `Forbidden` — la demande échoue bien sans le contrôle.
async fn cas_c(
    volet: &str,
    svc: Svc,
    p: &Params,
    livres: &Livres,
    lecture: &Lecture,
    echecs: &mut Vec<String>,
) {
    let dem = dem_defaut(svc);
    let refuse = jouer(
        svc,
        Usg::Affichage,
        dem,
        p,
        &mcp(livres, &[]),
        lecture,
        Fin::Aucune,
    )
    .await;
    if !matches!(refuse, Err(AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 ({volet}) {svc:?} sans portée : {}",
            resume(&refuse)
        ));
    }
    let controle = jouer(
        svc,
        Usg::Affichage,
        dem,
        p,
        &mcp(livres, &[portee_exigee(svc)]),
        lecture,
        Fin::Aucune,
    )
    .await;
    if !matches!(controle, Err(ref e) if !matches!(e, AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 ({volet}) {svc:?} contrôle avec portée — la demande devait échouer : {}",
            resume(&controle)
        ));
    }
}

/// AC8 (c-val) — le refus précède la **validation** : `fiscalYearId = 0`
/// (rapports à période), période inversée (grand livre), `projectId = 0`
/// (rapports de projet). Sans objet pour la balance âgée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_c_val_refus_avant_la_validation(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let base = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        let p = match svc {
            Svc::BalanceAgee => continue,
            // Story 83-1b : sans objet — le service ne juge rien avant de lire
            // (l'année est contrôlée par le handler, la période se juge après
            // `year_not_set`) ; le refus avant la lecture est le cas (c-lec).
            Svc::FormulaireTva => continue,
            // Story 83-3a : sans objet pour la même raison (lue par année et
            // période comme le formulaire).
            Svc::ConcordanceTva => continue,
            Svc::GrandLivre => Params {
                gl_inverse: true,
                ..base
            },
            Svc::DepensesProjet | Svc::RendementProjet => Params { pid: 0, ..base },
            _ => Params { fy: 0, ..base },
        };
        cas_c("c-val", svc, &p, &livres, &lecture, &mut echecs).await;
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC8 (c-lec) — le refus précède la **lecture** : exercice inexistant
/// (rapports à période), projet inexistant (rapports de projet), société
/// inexistante (`lister`). Le grand livre ne lit, avant sa génération, aucune
/// entité que nomme la demande, et la demande de la balance âgée ne porte rien :
/// pas de cas pour eux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_c_lec_refus_avant_la_lecture(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let base = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        let p = match svc {
            Svc::BalanceAgee | Svc::GrandLivre => continue,
            Svc::DepensesProjet | Svc::RendementProjet => Params {
                pid: INEXISTANT,
                ..base
            },
            // Story 83-1b : période hors de `1..=4` sur l'année réglée — refus
            // sans la portée, `404 VAT_PERIOD_NOT_FOUND` avec elle.
            Svc::FormulaireTva => Params {
                periode_inexistante: true,
                ..base
            },
            // Story 83-3a : la concordance, lue par année et période, comme le
            // formulaire.
            Svc::ConcordanceTva => Params {
                periode_inexistante: true,
                ..base
            },
            _ => Params {
                fy: INEXISTANT,
                ..base
            },
        };
        cas_c("c-lec", svc, &p, &livres, &lecture, &mut echecs).await;
    }
    let refuse = plan_comptable::lister(
        &mcp_societe(INEXISTANT, livres.user_id(), &[]),
        &lecture,
        false,
    )
    .await;
    if !matches!(refuse, Err(AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 (c-lec) lister sans portée : {:?}",
            refuse.err()
        ));
    }
    let controle = plan_comptable::lister(
        &mcp_societe(INEXISTANT, livres.user_id(), &[Portee::BooksRead]),
        &lecture,
        false,
    )
    .await;
    if !matches!(controle, Err(AppError::Internal(_))) {
        echecs.push(format!(
            "AC8 (c-lec) lister contrôle — Internal attendu : {:?}",
            controle.err()
        ));
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// Story 33-3a, AC18 — la synthèse de l'accueil : le canal MCP est refusé quelle
/// que soit la portée, avant toute lecture ; l'API la lit sur une `Lecture` en
/// lecture seule, pour tous les rôles.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn synthese_accueil_motif(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(rapports::EXIGENCE_SYNTHESE_ACCUEIL.portee_mcp, None);

    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        let refuse =
            rapports::synthese_accueil(&mcp(&livres, portees), &lecture, None, false).await;
        assert!(
            matches!(refuse, Err(AppError::Forbidden)),
            "canal MCP, portées {portees:?} : {:?}",
            refuse.err()
        );
    }
    // Refus avant la lecture : une société inexistante rendrait autrement une
    // synthèse vide, sans erreur.
    let refuse_sans_livres = rapports::synthese_accueil(
        &mcp_societe(INEXISTANT, livres.user_id(), &toutes),
        &lecture,
        None,
        false,
    )
    .await;
    assert!(matches!(refuse_sans_livres, Err(AppError::Forbidden)));

    // Contrôle positif, sur la connexion en lecture seule.
    let lue = rapports::synthese_accueil(&api(&livres, Role::Consultation), &lecture, None, false)
        .await
        .expect("lecture seule : aucune écriture ni verrou");
    assert_eq!(
        lue.state,
        kesh_report::homepage_summary::SummaryState::Open,
        "contrôle : l'exercice des livres couvre le jour"
    );
    // 95-5 : les deux paramètres lisent aussi sur la connexion en lecture seule, et
    // leur exclusion se refuse avant toute lecture.
    let par_defaut =
        rapports::synthese_accueil(&api(&livres, Role::Consultation), &lecture, None, true)
            .await
            .expect("defaultFiscalYear : lecture seule");
    assert_eq!(
        par_defaut.state,
        kesh_report::homepage_summary::SummaryState::Open
    );
    let les_deux =
        rapports::synthese_accueil(&api(&livres, Role::Consultation), &lecture, Some(1), true)
            .await;
    assert!(
        matches!(les_deux, Err(AppError::Validation(_))),
        "{:?}",
        les_deux.err()
    );
}

/// Story 74-4a (D6) — le résumé d'un compte : le canal MCP est refusé quelle
/// que soit la portée, avant toute lecture ; l'API le lit sur une `Lecture` en
/// lecture seule, pour tous les rôles.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn resume_compte_motif(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(rapports::EXIGENCE_RESUME_COMPTE.portee_mcp, None);

    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        let refuse =
            rapports::resume_compte(&mcp(&livres, portees), &lecture, livres.compte(), None).await;
        assert!(
            matches!(refuse, Err(AppError::Forbidden)),
            "canal MCP, portées {portees:?} : {:?}",
            refuse.err()
        );
    }

    // Contrôle positif, sur la connexion en lecture seule.
    let lu = rapports::resume_compte(
        &api(&livres, Role::Consultation),
        &lecture,
        livres.compte(),
        None,
    )
    .await
    .expect("lecture seule : aucune écriture ni verrou");
    assert_eq!(lu.account_id, livres.compte());
}

/// Story 83-1b (revue de code P1, M-1) — les trois services publics du
/// formulaire de décompte, qui exigent **eux-mêmes** l'affichage des livres
/// (83-3a et 83-5b les appellent tels quels, sans passer par
/// `rapports::formulaire_tva_rapport`) : canal MCP sans la portée `BooksRead`
/// refusé **avant** toute lecture (société inexistante : sans l'exigence, `409
/// year_not_set` le trahirait), canal MCP portant la portée et API servis sur
/// une `Lecture` en lecture seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn formulaire_tva_services_publics_motif(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(
        rapports::EXIGENCES_FORMULAIRE_TVA.affichage.portee_mcp,
        Some(Portee::BooksRead)
    );

    // Refus : aucune portée, puis toutes sauf `BooksRead`, sur les trois services.
    for portees in [vec![], toutes_sauf(Portee::BooksRead)] {
        let acces = mcp(&livres, &portees);
        let r = formulaire_tva::periodes_de_l_annee_tva(&acces, &lecture, ANNEE_TVA).await;
        assert!(
            matches!(r, Err(AppError::Forbidden)),
            "liste, portées {portees:?} : {:?}",
            r.err()
        );
        let r = formulaire_tva::formulaire_tva_et_entree(&acces, &lecture, ANNEE_TVA, PERIODE_TVA)
            .await;
        assert!(
            matches!(r, Err(AppError::Forbidden)),
            "formulaire et entrée, portées {portees:?} : {:?}",
            r.err()
        );
        let r = formulaire_tva::formulaire_tva(&acces, &lecture, ANNEE_TVA, PERIODE_TVA).await;
        assert!(
            matches!(r, Err(AppError::Forbidden)),
            "formulaire, portées {portees:?} : {:?}",
            r.err()
        );
        // La variante sur connexion exige aussi, avant toute lecture.
        let mut conn = pool.acquire().await.unwrap();
        let r = formulaire_tva::formulaire_tva_et_entree_sur(
            &mut conn,
            &acces,
            NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
            ANNEE_TVA,
            PERIODE_TVA,
        )
        .await;
        assert!(
            matches!(r, Err(AppError::Forbidden)),
            "formulaire sur connexion, portées {portees:?} : {:?}",
            r.err()
        );
    }

    // Refus avant la lecture : une société inexistante, sans portée.
    let sans_livres = mcp_societe(INEXISTANT, livres.user_id(), &[]);
    let r = formulaire_tva::periodes_de_l_annee_tva(&sans_livres, &lecture, ANNEE_TVA).await;
    assert!(matches!(r, Err(AppError::Forbidden)), "{:?}", r.err());
    let r =
        formulaire_tva::formulaire_tva_et_entree(&sans_livres, &lecture, ANNEE_TVA, PERIODE_TVA)
            .await;
    assert!(matches!(r, Err(AppError::Forbidden)), "{:?}", r.err());

    // Contrôles positifs, sur la `Lecture` en lecture seule : canal MCP avec la
    // portée, puis API (rôle Consultation).
    for acces in [
        mcp(&livres, &[Portee::BooksRead]),
        api(&livres, Role::Consultation),
    ] {
        let liste = formulaire_tva::periodes_de_l_annee_tva(&acces, &lecture, ANNEE_TVA)
            .await
            .expect("liste : lecture seule, aucune écriture ni verrou");
        assert_eq!(liste.year, ANNEE_TVA);
        assert_eq!(liste.periods.len(), 4, "année trimestrielle");
        let (entree, formulaire) =
            formulaire_tva::formulaire_tva_et_entree(&acces, &lecture, ANNEE_TVA, PERIODE_TVA)
                .await
                .expect("formulaire : lecture seule, aucune écriture ni verrou");
        assert_eq!(entree.reglage.year, ANNEE_TVA);
        assert_eq!(formulaire.period.number, 1);
        let seul = formulaire_tva::formulaire_tva(&acces, &lecture, ANNEE_TVA, PERIODE_TVA)
            .await
            .expect("formulaire sans l'entrée");
        assert_eq!(seul, formulaire);
    }
}

/// Story 87-4 (AC-8, T-26, R7) — l'échéancier : le canal MCP est refusé quelle
/// que soit la portée, **avant** la validation de `year` (absente ou non
/// numérique : sans l'exigence, un `400` le trahirait) et **avant** toute
/// lecture (société inexistante) ; l'API le lit sur une `Lecture` en lecture
/// seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn echeancier_tva_motif(pool: MySqlPool) {
    use kesh_api::services::echeancier_tva;
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(echeancier_tva::EXIGENCE_LIRE_ECHEANCIER.portee_mcp, None);
    let annee = |v: &str| vec![("year".to_string(), v.to_string())];
    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        for paires in [Vec::new(), annee("abc"), annee(&ANNEE_TVA.to_string())] {
            for acces in [
                mcp(&livres, portees),
                mcp_societe(INEXISTANT, livres.user_id(), portees),
            ] {
                let r = echeancier_tva::echeancier(&acces, &lecture, &paires).await;
                assert!(
                    matches!(r, Err(AppError::Forbidden)),
                    "portées {portees:?}, {paires:?} : {:?}",
                    r.err()
                );
            }
        }
    }
    // Contrôle positif, sur la connexion en lecture seule.
    let lu = echeancier_tva::echeancier(
        &api(&livres, Role::Consultation),
        &lecture,
        &annee(&ANNEE_TVA.to_string()),
    )
    .await
    .expect("lecture seule : aucune écriture ni verrou");
    assert_eq!(lu.year, ANNEE_TVA);
    assert_eq!(lu.periods.len(), 4, "année trimestrielle");
}

/// Story 87-5a (AC-7, T-29, R7) — les acomptes : le canal MCP est refusé quelle
/// que soit la portée, **avant** la validation de `year` (absente, non
/// numérique ou doublée) et **avant** toute lecture (société inexistante) ;
/// l'API les lit sur une `Lecture` en lecture seule, `today` servi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acomptes_tva_motif(pool: MySqlPool) {
    use kesh_api::services::acomptes_tva;
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(acomptes_tva::EXIGENCE_LIRE_ACOMPTES.portee_mcp, None);
    assert_eq!(acomptes_tva::EXIGENCE_SAISIR_ACOMPTES.portee_mcp, None);
    let annee = |v: &str| vec![("year".to_string(), v.to_string())];
    let doublee = vec![
        ("year".to_string(), ANNEE_TVA.to_string()),
        ("year".to_string(), ANNEE_TVA.to_string()),
    ];
    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        for paires in [
            Vec::new(),
            annee("abc"),
            doublee.clone(),
            annee(&ANNEE_TVA.to_string()),
        ] {
            for acces in [
                mcp(&livres, portees),
                mcp_societe(INEXISTANT, livres.user_id(), portees),
            ] {
                let r = acomptes_tva::acomptes_de_l_annee(&acces, &lecture, &paires).await;
                assert!(
                    matches!(r, Err(AppError::Forbidden)),
                    "portées {portees:?}, {paires:?} : {:?}",
                    r.err()
                );
            }
        }
    }
    // Contrôle positif, sur la connexion en lecture seule.
    let lu = acomptes_tva::acomptes_de_l_annee(
        &api(&livres, Role::Consultation),
        &lecture,
        &annee(&ANNEE_TVA.to_string()),
    )
    .await
    .expect("lecture seule : aucune écriture ni verrou");
    assert_eq!(lu.year, ANNEE_TVA);
    assert!(lu.instalments.is_empty());
    assert_eq!(lu.summary.annual_return_id, None);
    assert_eq!(lu.today, lecture.aujourd_hui());
}

/// Story 86-3 (AC-11, R7) — le service des parts des activités : jamais servi au
/// MCP (refus même avec toutes les portées, **avant** toute lecture : société
/// inexistante), contrôle positif sur une `Lecture` en lecture seule (rôle
/// Consultation). Lecture sans trace : hors de la table des traces.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn parts_activites_motif(pool: MySqlPool) {
    use kesh_api::services::parts_activites;
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(parts_activites::EXIGENCE_PARTS_ACTIVITES.portee_mcp, None);
    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        let r =
            parts_activites::parts_des_activites(&mcp(&livres, portees), &lecture, ANNEE_TVA).await;
        assert!(
            matches!(r, Err(AppError::Forbidden)),
            "portées {portees:?} : {:?}",
            r.err()
        );
    }
    let sans_livres = mcp_societe(INEXISTANT, livres.user_id(), &[]);
    let r = parts_activites::parts_des_activites(&sans_livres, &lecture, ANNEE_TVA).await;
    assert!(matches!(r, Err(AppError::Forbidden)), "{:?}", r.err());

    let lu = parts_activites::parts_des_activites(
        &api(&livres, Role::Consultation),
        &lecture,
        ANNEE_TVA,
    )
    .await
    .expect("lecture seule : aucune écriture ni verrou");
    assert_eq!(lu.year, ANNEE_TVA);
    assert!(lu.warnings.is_empty());
}

/// Le client de [`poser_livres`] (sa facture de 108.10, validée et non réglée).
async fn client_des_livres(pool: &MySqlPool, livres: &Livres) -> i64 {
    sqlx::query_scalar("SELECT id FROM contacts WHERE company_id = ? AND name = ?")
        .bind(livres.company_id())
        .bind("Client Synthétique SA")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 72-1 (D12, AC 13, AC 14) — le compte d'un client, motif R7 : le canal
/// MCP est refusé quelle que soit la portée, **avant** la lecture (un contact
/// absent rend `Forbidden`, non `NotFound`) ; l'API le lit sur une `Lecture` en
/// lecture seule, pour tous les rôles, sans trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_client_motif(pool: MySqlPool) {
    use kesh_api::services::comptes_clients::{self, DemandeCompteClient};
    let livres = poser_livres(&pool).await;
    let client = client_des_livres(&pool, &livres).await;
    let lecture = lecture_seule(&pool).await;
    assert_eq!(comptes_clients::EXIGENCE_COMPTE_CLIENT.portee_mcp, None);
    assert_eq!(
        comptes_clients::EXIGENCE_COMPTE_CLIENT.role_api,
        Role::Consultation
    );

    let toutes: Vec<Portee> = TOUTES.into_iter().collect();
    for portees in [&[][..], &toutes[..]] {
        for contact in [client, 999_999_999] {
            let refuse = comptes_clients::compte(
                &mcp(&livres, portees),
                &lecture,
                contact,
                DemandeCompteClient::default(),
            )
            .await;
            assert!(
                matches!(refuse, Err(AppError::Forbidden)),
                "canal MCP, portées {portees:?}, contact {contact} : {:?}",
                refuse.err()
            );
        }
    }

    // Contrôle positif, sur la connexion en lecture seule, sans trace.
    let avant: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    for role in [Role::Consultation, Role::Comptable, Role::Admin] {
        let lu = comptes_clients::compte(
            &api(&livres, role),
            &lecture,
            client,
            DemandeCompteClient::default(),
        )
        .await
        .expect("lecture seule : aucune écriture ni verrou");
        assert_eq!(lu.balance.total, dec!(108.10), "fixture opérante");
        assert_eq!(lu.open_invoices.len(), 1);
    }
    let apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(apres, avant, "aucune trace d'audit");
}

/// Story 72-1 (AC 11) — le contact est lu **avant** toute autre lecture : la
/// table des factures renommée, un contact absent rend `NotFound` (et non une
/// erreur SQL) ; un contact présent, lui, atteint bien les factures (témoin).
/// *Mutation M18.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_client_lit_le_contact_d_abord(pool: MySqlPool) {
    use kesh_api::services::comptes_clients::{self, DemandeCompteClient};
    let livres = poser_livres(&pool).await;
    let client = client_des_livres(&pool, &livres).await;
    sqlx::query("RENAME TABLE invoices TO invoices_absente")
        .execute(&pool)
        .await
        .unwrap();
    let lecture = lecture_seule(&pool).await;
    let acces = api(&livres, Role::Consultation);

    let absent = comptes_clients::compte(
        &acces,
        &lecture,
        999_999_999,
        DemandeCompteClient::default(),
    )
    .await;
    assert!(
        matches!(
            absent,
            Err(AppError::Database(kesh_db::errors::DbError::NotFound))
        ),
        "contact absent : NotFound avant toute lecture de facture, reçu {:?}",
        absent.err()
    );
    let present =
        comptes_clients::compte(&acces, &lecture, client, DemandeCompteClient::default()).await;
    assert!(
        matches!(&present, Err(e) if !matches!(e, AppError::Database(kesh_db::errors::DbError::NotFound))),
        "témoin : le compte d'un contact présent lit les factures, reçu {:?}",
        present.as_ref().err()
    );
}

/// AC8 (d) — les exports ne sont jamais servis au MCP, même avec toutes les
/// portées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_d_exports_jamais_servis_au_mcp(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        let Some(export) = usage_export(svc) else {
            continue;
        };
        let r = jouer(
            svc,
            export,
            dem_defaut(svc),
            &p,
            &mcp(&livres, &TOUTES),
            &lecture,
            Fin::Aucune,
        )
        .await;
        if !matches!(r, Err(AppError::Forbidden)) {
            echecs.push(format!("AC8 (d) {svc:?} export : {}", resume(&r)));
        }
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC8 (e) — canal API : l'export de la balance âgée exige `Comptable` ;
/// l'affichage de chaque rapport, les autres exports et `lister` sont servis à
/// `Consultation`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_e_canal_api(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let p = Params::de(&livres);
    let mut echecs = Vec::new();

    let agee = |role| {
        let a = api(&livres, role);
        let lecture = lecture.clone();
        async move {
            jouer(
                Svc::BalanceAgee,
                Usg::Csv,
                Dem::BalanceAgee,
                &p,
                &a,
                &lecture,
                Fin::Aucune,
            )
            .await
        }
    };
    let r = agee(Role::Consultation).await;
    if !matches!(r, Err(AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 (e) balance_agee export Consultation : {}",
            resume(&r)
        ));
    }
    let r = agee(Role::Comptable).await;
    if r.is_err() {
        echecs.push(format!(
            "AC8 (e) balance_agee export Comptable : {}",
            resume(&r)
        ));
    }

    let consultation = api(&livres, Role::Consultation);
    for svc in SERVICES {
        let mut usages = vec![Usg::Affichage];
        if svc != Svc::BalanceAgee {
            usages.extend(usage_export(svc));
        }
        for usage in usages {
            let r = jouer(
                svc,
                usage,
                dem_defaut(svc),
                &p,
                &consultation,
                &lecture,
                Fin::Aucune,
            )
            .await;
            if r.is_err() {
                echecs.push(format!(
                    "AC8 (e) {svc:?} {usage:?} Consultation : {}",
                    resume(&r)
                ));
            }
        }
    }
    if let Err(e) = plan_comptable::lister(&consultation, &lecture, false).await {
        echecs.push(format!("AC8 (e) lister Consultation : {e:?}"));
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC8 — l'aide `identite_societe` : jamais servie au MCP (le refus précède la
/// lecture, même sur une société inexistante) ; servie à `Consultation`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_identite_societe(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let mut echecs = Vec::new();

    let r = rapports::identite_societe(&mcp(&livres, &TOUTES), &lecture).await;
    if !matches!(r, Err(AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 identite_societe MCP toutes portées : {:?}",
            r.err()
        ));
    }
    let r = rapports::identite_societe(
        &mcp_societe(INEXISTANT, livres.user_id(), &TOUTES),
        &lecture,
    )
    .await;
    if !matches!(r, Err(AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 identite_societe MCP société inexistante : {:?}",
            r.err()
        ));
    }
    match rapports::identite_societe(&api(&livres, Role::Consultation), &lecture).await {
        Ok((nom, _)) if nom == "CI Test Company" => {}
        autre => echecs.push(format!("AC8 identite_societe API Consultation : {autre:?}")),
    }
    // Contrôle : sans refus, la société inexistante échoue bien à la lecture.
    let r = rapports::identite_societe(
        &api_societe(INEXISTANT, livres.user_id(), Role::Consultation),
        &lecture,
    )
    .await;
    if !matches!(r, Err(ref e) if !matches!(e, AppError::Forbidden)) {
        echecs.push(format!(
            "AC8 identite_societe contrôle société inexistante : {r:?}"
        ));
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

// ============================================================
// AC9 — la trace s'écrit, et sur `Trace`
// ============================================================

/// Témoin du chapeau de l'AC9 : la `Lecture` de test refuse bien l'écriture
/// (1792) — sans quoi M1 serait vert.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_temoin_la_lecture_de_test_refuse_l_ecriture(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let ro = pool_lecture_seule(&pool).await;
    let e = sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id) \
         VALUES (?, 'report.generated', 'report', 0)",
    )
    .bind(livres.user_id())
    .execute(&ro)
    .await
    .expect_err("l'INSERT doit échouer sur la connexion en lecture seule");
    let numero = e
        .as_database_error()
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .map(|m| m.number());
    assert_eq!(numero, Some(1792), "erreur attendue 1792 : {e:?}");
}

/// AC9 (a) — les dix services (affichage et export), `lister` et
/// `identite_societe` réussissent sur une `Lecture` en lecture seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_a_les_services_lisent_sur_une_lecture_en_lecture_seule(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    let trace = Trace::new(pool.clone());
    let admin = api(&livres, Role::Admin);
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        for usage in std::iter::once(Usg::Affichage).chain(usage_export(svc)) {
            let r = jouer(
                svc,
                usage,
                dem_defaut(svc),
                &p,
                &admin,
                &lecture,
                Fin::Tracer(&trace),
            )
            .await;
            if r.is_err() {
                echecs.push(format!("AC9 (a) {svc:?} {usage:?} : {}", resume(&r)));
            }
        }
    }
    match plan_comptable::lister(&admin, &lecture, true).await {
        Ok(comptes) if comptes.len() == 5 => {}
        autre => echecs.push(format!("AC9 (a) lister : {:?}", autre.map(|c| c.len()))),
    }
    if let Err(e) = rapports::identite_societe(&admin, &lecture).await {
        echecs.push(format!("AC9 (a) identite_societe : {e:?}"));
    }
    // Les fixtures atteignent bien la branche visée : une ligne de balance âgée
    // (le contrôle d'une ligne de TVA de l'ancien rapport par taux est retiré avec
    // lui, Story 83-6).
    match rapports::balance_agee(&admin, &lecture, Affichage).await {
        Ok(r) => {
            if r.afficher(&trace).await.rows.is_empty() {
                echecs.push("AC9 (a) balance_agee : aucune ligne — fixture inopérante".into());
            }
        }
        Err(e) => echecs.push(format!("AC9 (a) balance_agee : {e:?}")),
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC9 (b) — la table des traces au niveau du service : chaque appel reçoit la
/// `Lecture` **en lecture seule**, `afficher`/`exporter` la `Trace` du pool
/// ordinaire ; exactement une trace neuve, égale à la ligne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_b_table_des_traces_au_service(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    let trace = Trace::new(pool.clone());
    let admin = api(&livres, Role::Admin);
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for ligne in TABLE_DES_TRACES {
        let repere = repere_audit(&pool).await;
        let rel = match jouer(
            ligne.svc,
            ligne.usage,
            ligne.dem,
            &p,
            &admin,
            &lecture,
            Fin::Tracer(&trace),
        )
        .await
        {
            Ok(rel) => rel,
            Err(e) => {
                echecs.push(format!("service#{} {} : {e:?}", ligne.num, ligne.nom));
                continue;
            }
        };
        if ligne.svc == Svc::BalanceAgee && rel.as_of != rel.as_of_contenu {
            echecs.push(format!(
                "service#{} {} : as_of du rapport {:?} ≠ du contenu {:?}",
                ligne.num, ligne.nom, rel.as_of, rel.as_of_contenu
            ));
        }
        let jour = |d: Option<NaiveDate>| {
            d.map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        };
        let symboles = Symboles {
            fy: p.fy,
            debut: jour(rel.periode.map(|x| x.0)),
            fin: jour(rel.periode.map(|x| x.1)),
            du: jour(rel.bornes_gl.map(|x| x.0)),
            au: jour(rel.bornes_gl.map(|x| x.1)),
            compte: p.compte,
            pid: p.pid,
            asof: jour(rel.as_of),
            vrid: p.depot_tva,
        };
        let traces = traces_depuis(&pool, livres.user_id(), repere).await;
        if let Err(e) = verifier_trace(
            "service",
            ligne,
            &traces,
            &[resoudre(ligne.details, &symboles)],
        ) {
            echecs.push(e);
        }
    }
    assert!(echecs.is_empty(), "AC9 (b) :\n{}", echecs.join("\n"));
}

// ============================================================
// Story 33-7 — AC-6 (#729) et AC-8 : l'export du grand livre, l'attribution
// ============================================================

/// La ligne « export CSV du grand livre » — hors de la table, qui garde une ligne
/// par couple (service, usage) nommé par son AC ; même forme que la ligne 10.
const GRAND_LIVRE_EXPORT_CSV: Ligne = Ligne {
    num: 0,
    nom: "grand_livre_export_csv",
    svc: Svc::GrandLivre,
    usage: Usg::Csv,
    dem: Dem::GrandLivre { filtre: false },
    action: "report.exported",
    details: r#"{"report_type": "general-ledger", "format": "csv", "period_start": "$du", "period_end": "$au", "account_ids": null}"#,
};

/// AC-6 (#729) — l'export CSV du grand livre, par la route, trace `report.exported`
/// et son format. Le PDF et l'écran sont les lignes 10 et 9 de la table, jouées
/// aux deux chemins par `table_des_traces_par_la_route` et
/// `ac9_b_table_des_traces_au_service`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn export_csv_du_grand_livre_trace_son_format(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(livres.user_id(), "Admin", livres.company_id());
    let ligne = &GRAND_LIVRE_EXPORT_CSV;
    let repere = repere_audit(&pool).await;
    let resp = app
        .client
        .get(app.url(&requete(ligne, &livres)))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let traces = traces_depuis(&pool, livres.user_id(), repere).await;
    let attendu = resoudre(
        ligne.details,
        &symboles_route(ligne, &livres, common::jour::aujourd_hui_test()),
    );
    verifier_trace("route", ligne, &traces, &[attendu]).unwrap();
}

/// L'auteur de la dernière trace : `(actor_type, actor_api_key_id, user_id,
/// details_json)`.
async fn auteur_de_la_derniere_trace(pool: &MySqlPool) -> (String, Option<i64>, i64, Value) {
    let (actor_type, cle, user_id, details): (String, Option<i64>, i64, Vec<u8>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, user_id, details_json FROM audit_log \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    (
        actor_type,
        cle,
        user_id,
        serde_json::from_slice(&details).unwrap(),
    )
}

/// AC-8 — en table, les vingt-trois lignes (donc les onze émetteurs : l'export du
/// formulaire de TVA a sa route depuis la Story 83-2a ; la concordance de la
/// Story 83-3a a son propre handler ; le fichier XML de la Story 83-5b trace par
/// sa propre fonction d'audit ; le XML d'un décompte déposé, Story 84-3a, par le
/// service des dépôts ; l'ancien rapport par taux est retiré par la
/// Story 83-6), par la route :
/// sous une clé d'API, `actor_type = api_key` et le bon `actor_api_key_id` ; sous
/// une session, `user` et rien. Dans les deux cas, ni `channel` ni `mcp_key_id` :
/// c'est la colonne qui dit la clé d'API.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_huit_emetteurs_attribuent_la_trace_a_la_cle_d_api(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(livres.user_id(), "Admin", livres.company_id());
    // Des clés leurres : le numéro de la clé servie s'écarte de celui de l'utilisateur
    // (assertion de montage : sans quoi `actor_api_key_id = user_id` passerait à vide).
    for nom in ["leurre-1", "leurre-2", "leurre-3"] {
        common::create_key_via_http(&app.client, &app.base_url, &jwt, nom, "read").await;
    }
    let (cle_id, cle) =
        common::create_key_via_http(&app.client, &app.base_url, &jwt, "lecture", "read").await;
    assert_ne!(
        cle_id,
        livres.user_id(),
        "montage : numéro de clé ≠ utilisateur"
    );

    let mut echecs = Vec::new();
    for ligne in TABLE_DES_TRACES {
        let url = requete(ligne, &livres);
        for (nom, bearer, attendu_type, attendu_cle) in [
            ("session", &jwt, "user", None),
            ("clé d'API", &cle, "api_key", Some(cle_id)),
        ] {
            let repere = repere_audit(&pool).await;
            let resp = app
                .client
                .get(app.url(&url))
                .bearer_auth(bearer)
                .send()
                .await
                .unwrap();
            let nom = format!("#{} {} par {nom}", ligne.num, ligne.nom);
            if resp.status() != 200 {
                echecs.push(format!("{nom} : {}", resp.status()));
                continue;
            }
            if repere_audit(&pool).await == repere {
                echecs.push(format!("{nom} : aucune trace"));
                continue;
            }
            let (actor_type, cle_ecrite, user_id, details) =
                auteur_de_la_derniere_trace(&pool).await;
            if actor_type != attendu_type || cle_ecrite != attendu_cle {
                echecs.push(format!(
                    "{nom} : ({actor_type}, {cle_ecrite:?}), attendu ({attendu_type}, {attendu_cle:?})"
                ));
            }
            if user_id != livres.user_id() {
                echecs.push(format!("{nom} : user_id {user_id}"));
            }
            if details.get("channel").is_some() || details.get("mcp_key_id").is_some() {
                echecs.push(format!("{nom} : canal MCP dans {details}"));
            }
        }
    }
    assert!(echecs.is_empty(), "AC-8 :\n{}", echecs.join("\n"));
}

/// AC9 (c) — `exporter` avec un rendu qui échoue → `Err`, et **aucune** trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_c_rendu_en_echec_aucune_trace(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    let trace = Trace::new(pool.clone());
    let admin = api(&livres, Role::Admin);
    let p = Params::de(&livres);
    let mut echecs = Vec::new();
    for svc in SERVICES {
        let Some(export) = usage_export(svc) else {
            continue;
        };
        let repere = repere_audit(&pool).await;
        let r = jouer(
            svc,
            export,
            dem_defaut(svc),
            &p,
            &admin,
            &lecture,
            Fin::RenduEnEchec(&trace),
        )
        .await;
        if !matches!(r, Err(AppError::Internal(_))) {
            echecs.push(format!("AC9 (c) {svc:?} : {}", resume(&r)));
        }
        let traces = traces_depuis(&pool, livres.user_id(), repere).await;
        if !traces.is_empty() {
            echecs.push(format!("AC9 (c) {svc:?} : trace écrite {traces:?}"));
        }
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}

/// AC9 (d) — un service qui échoue (période hors exercice) n'écrit aucune
/// trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_d_service_en_echec_aucune_trace(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    let admin = api(&livres, Role::Admin);
    let repere = repere_audit(&pool).await;
    let demande = DemandePeriode {
        fiscal_year_id: livres.fy(),
        period_start: Some(date("2019-01-01")),
        period_end: None,
    };
    let r = rapports::bilan(&admin, &lecture, demande, Affichage).await;
    assert!(
        r.is_err(),
        "période hors exercice : le service doit échouer"
    );
    let traces = traces_depuis(&pool, livres.user_id(), repere).await;
    assert!(traces.is_empty(), "aucune trace attendue : {traces:?}");
}

// ============================================================
// Les deux régimes du grand livre (revue de code P1, E1)
// ============================================================

/// Les identifiants des lignes de la section du compte `compte`, et son
/// `line_count` (avant pagination).
fn lignes_du_compte(gl: &GeneralLedger, compte: i64) -> (Vec<i64>, i64) {
    let section = gl
        .sections
        .iter()
        .find(|s| s.account_id == compte)
        .expect("la section du compte demandé");
    (
        section.lines.iter().map(|l| l.line_id).collect(),
        section.line_count,
    )
}

/// Les deux régimes de `rapports::grand_livre` : l'affichage lit `offset` et
/// borne `limit` (défaut et plafond `MAX_LEDGER_LIMIT`) ; l'export rend le livre
/// **entier**, quels que soient `offset` et `limit`.
///
/// ⚠️ Le générateur borne **par compte** (`fetch_lines` : `LIMIT ? OFFSET ?`
/// sur les lignes d'un seul compte, `limit` écrêté à `[1, MAX_LEDGER_LIMIT]`) :
/// la fixture pose donc `MAX_LEDGER_LIMIT + 1` lignes sur **un** compte — une
/// écriture synthétique de `MAX_LEDGER_LIMIT + 2` lignes. C'est le seul moyen de
/// distinguer « aucune borne » du plafond.
///
/// Mutations que ce test tue (jouées à la remédiation de la P1) : l'export
/// tronqué à `MAX_LEDGER_LIMIT` ; l'export qui lit `offset` ; l'affichage sans
/// plafond par défaut ; l'affichage qui ne lit pas `offset`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn grand_livre_les_deux_regimes(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let compte = seeded.accounts["1100"];
    let plafond = usize::try_from(MAX_LEDGER_LIMIT).unwrap();
    let total = plafond + 1;
    let attendu = i64::try_from(total).unwrap();

    let mut lines: Vec<NewJournalEntryLine> = (0..total)
        .map(|_| NewJournalEntryLine {
            account_id: compte,
            debit: dec!(1),
            credit: Decimal::ZERO,
            project_id: None,
            foreign: None,
            vat: None,
        })
        .collect();
    lines.push(NewJournalEntryLine {
        account_id: seeded.accounts["2000"],
        debit: Decimal::ZERO,
        credit: Decimal::from(attendu),
        project_id: None,
        foreign: None,
        vat: None,
    });
    journal_entries::create(
        &pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: date("2026-06-01"),
            journal: Journal::Achats,
            description: "Écriture synthétique à nombreuses lignes".into(),
            project_id: None,
            lines,
        },
    )
    .await
    .unwrap();

    let lecture = lecture_seule(&pool).await;
    let trace = Trace::new(pool.clone());
    let admin = api_societe(seeded.company_id, seeded.admin_user_id, Role::Admin);
    let demande = |offset: Option<i64>, limit: Option<i64>| DemandeGrandLivre {
        from: date(BORNE_DEBUT),
        to: date(BORNE_FIN),
        account_ids: Some(compte.to_string()),
        include_zero: false,
        offset,
        limit,
        focus_entry_id: None,
        with_documents: true,
    };

    // Export sans paramètre : le livre entier, au-delà du plafond d'écran.
    let mut vu = None;
    rapports::grand_livre(
        &admin,
        &lecture,
        demande(None, None),
        Export(FormatExport::Pdf),
    )
    .await
    .unwrap()
    .exporter(&trace, |gl| {
        vu = Some(lignes_du_compte(gl, compte));
        Ok(Vec::new())
    })
    .await
    .unwrap();
    let (entier, n) = vu.take().unwrap();
    assert_eq!(n, attendu, "line_count de la fixture");
    assert_eq!(
        entier.len(),
        total,
        "export : le livre entier ({total} lignes), jamais tronqué au plafond {plafond}"
    );

    // Export avec `offset` et `limit` : ignorés, le même livre entier.
    rapports::grand_livre(
        &admin,
        &lecture,
        demande(Some(1), Some(1)),
        Export(FormatExport::Csv),
    )
    .await
    .unwrap()
    .exporter(&trace, |gl| {
        vu = Some(lignes_du_compte(gl, compte));
        Ok(Vec::new())
    })
    .await
    .unwrap();
    let (export_pagine, _) = vu.take().unwrap();
    assert_eq!(
        export_pagine, entier,
        "export : `offset` et `limit` sont ignorés — le livre entier, depuis la première ligne"
    );

    // Affichage sans paramètre : le plafond par défaut, depuis la première ligne.
    let gl = rapports::grand_livre(&admin, &lecture, demande(None, None), Affichage)
        .await
        .unwrap()
        .afficher(&trace)
        .await;
    let (ecran, n) = lignes_du_compte(&gl, compte);
    assert_eq!(n, attendu, "line_count avant pagination");
    assert_eq!(
        ecran,
        entier[..plafond],
        "affichage : le défaut est le plafond ({plafond} lignes), depuis la première"
    );

    // Affichage paginé : `offset` et `limit` lus.
    let gl = rapports::grand_livre(&admin, &lecture, demande(Some(1), Some(1)), Affichage)
        .await
        .unwrap()
        .afficher(&trace)
        .await;
    let (page, _) = lignes_du_compte(&gl, compte);
    assert_eq!(
        page,
        entier[1..2],
        "affichage : `offset=1&limit=1` rend la deuxième ligne seule"
    );
}

// ============================================================
// AC10 — garde lexicale de la frontière
// ============================================================

/// Exceptions écrites de la garde (v-1) : (fichier relatif à `src/`, ligne
/// réduite de ses blancs de tête et de fin). **Vide en 32-3** ; un faux rouge
/// s'y inscrit, jamais par un motif affaibli.
const EXCEPTIONS_V1: &[(&str, &str)] = &[
    // Story 32-6a (AC-a26) — un faux rouge : le chemin du module
    // `kesh_db::pool` (la fabrique du pool des outils du MCP), non l'accesseur
    // `pool` d'une poignée.
    (
        "lib.rs",
        "kesh_db::pool::pool_lecture_seule(&state.pool, mcp::MCP_POOL_CONNEXIONS, delai);",
    ),
    // Story v0174-correctifs-2 (#842, #540) — le même faux rouge : le chemin du
    // module `kesh_db::pool` (le crochet de remise à zéro de session du pool de
    // production), non l'accesseur `pool` d'une poignée.
    (
        "main.rs",
        "kesh_db::pool::avec_remise_a_zero_de_session(MySqlPoolOptions::new())",
    ),
    // sqlx 0.9 (#1385) — le même faux rouge : le chemin du module
    // `kesh_db::pool` (les options de connexion lues de `DATABASE_URL`), non
    // l'accesseur `pool` d'une poignée.
    (
        "main.rs",
        "let options = kesh_db::pool::options_de_connexion(&config.database_url)?;",
    ),
    // Story 82-3a, revue de code P1 (M-2) — le même faux rouge : le chemin du
    // module `kesh_db::pool` (la transaction `READ COMMITTED` du lot des codes
    // TVA par défaut), non l'accesseur `pool` d'une poignée.
    (
        "routes/accounts.rs",
        "let mut tx = kesh_db::pool::begin_read_committed(pool).await?;",
    ),
    // Story 82-3b — le même faux rouge : la transaction `READ COMMITTED` du lot
    // du recodage des lignes sans code TVA ; depuis la 82-4a (revue de code P1,
    // L2), la tentative générique qu'emprunte aussi le lot de l'appariement.
    (
        "routes/vat_recoding.rs",
        "let mut tx = kesh_db::pool::begin_read_committed(pool).await?;",
    ),
];

/// Les six fabriques de poignées, au câblage de `lib.rs` (v-2) — trois
/// jusqu'à la 32-8b, qui ajoute les deux poignées des envois ; la 32-10a-ii y
/// ajoute la lecture des prompts.
const FABRIQUES_V2: &[(&str, &str)] = &[
    (
        "lib.rs",
        // Story 35-5a0 — la poignée prend l'horloge de l'état.
        "services::poignees::Lecture::new(self.pool.clone(), self.horloge.clone())",
    ),
    (
        "lib.rs",
        "services::poignees::Trace::new(self.pool.clone())",
    ),
    // Story 32-6a (AC-a26) — la lecture des outils du MCP, sur le pool en
    // lecture seule, enveloppée une fois dans `LectureOutils` ; Story 32-8b
    // (AC-B15, point 3) — le pool, lié une fois, est cloné pour la seconde
    // enveloppe. Story 35-5a0 — la `Lecture` prend l'horloge de l'état, puis
    // `LectureOutils` l'enveloppe à la ligne suivante.
    (
        "lib.rs",
        "let lecture_pool = services::poignees::Lecture::new(pool_outils.clone(), horloge_outils);",
    ),
    // Story 32-8b (AC-B10) — les deux poignées des envois du serveur MCP : la
    // relecture sur le pool en lecture seule, le dépôt sur le pool ordinaire.
    (
        "lib.rs",
        // Story 32-10a-ii : le pool est cloné pour une troisième enveloppe.
        "let lecture_envois = services::poignees::LectureEnvois::new(pool_outils.clone());",
    ),
    // Story 32-10a-ii (AC-ii3) — la lecture des prompts du serveur MCP, sur le
    // pool en lecture seule.
    (
        "lib.rs",
        "let lecture_prompts = services::poignees::LecturePrompts::new(pool_outils);",
    ),
    (
        "lib.rs",
        "let ecriture_envois = services::poignees::EcritureEnvois::new(state.pool.clone());",
    ),
    // Story 32-10a-iii (AC-iii1) — l'écriture des prompts par un agent
    // (`proposer_prompt`), sur le pool ordinaire.
    (
        "lib.rs",
        "let ecriture_prompts = services::poignees::EcriturePrompts::new(state.pool.clone());",
    ),
];

/// Les deux lignes de code de `services/` qui nomment `axum`, `AppState` ou
/// `CurrentUser` (AC1, (vi)).
const RESIDUS_VI: &[(&str, &str)] = &[
    (
        "services/acces.rs",
        "use crate::middleware::auth::CurrentUser;",
    ),
    (
        "services/acces.rs",
        "pub fn depuis_api(u: &CurrentUser) -> Self {",
    ),
];

const MOTIF_V1: &str = r"\.\s*pool\s*\(|::\s*pool\b";
const MOTIF_V2: &str = r"\bLecture::new\(|\bTrace::new\(|\bLectureEnvois::new\(|\bEcritureEnvois::new\(|\bLecturePrompts::new\(|\bEcriturePrompts::new\(";
const MOTIF_VI: &str = r"axum|AppState|CurrentUser";

fn racine_src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Tous les `.rs` de `dir`, récursivement, triés.
fn fichiers_rs(dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).expect("répertoire lisible") {
        let p = e.unwrap().path();
        if p.is_dir() {
            v.extend(fichiers_rs(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            v.push(p);
        }
    }
    v.sort();
    v
}

/// Chemin relatif à `src/`, séparateur `/`.
fn relatif(p: &Path) -> String {
    p.strip_prefix(racine_src())
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Ligne de commentaire au sens de l'AC1 : son premier caractère non blanc
/// ouvre `//` (`///` et `//!` compris).
fn est_commentaire(ligne: &str) -> bool {
    ligne.trim_start().starts_with("//")
}

/// Les lignes de code d'un texte : (numéro 1-based, ligne).
fn lignes_de_code(texte: &str) -> Vec<(usize, &str)> {
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| !est_commentaire(l))
        .map(|(i, l)| (i + 1, l))
        .collect()
}

/// Les sources de `src/` : (chemin relatif, texte). Plancher de fichiers lus.
fn sources() -> Vec<(String, String)> {
    let v: Vec<(String, String)> = fichiers_rs(&racine_src())
        .into_iter()
        .map(|p| {
            let t = std::fs::read_to_string(&p).unwrap();
            (relatif(&p), t)
        })
        .collect();
    assert!(
        v.len() >= 80,
        "balayage de src/ : {} fichiers lus, plancher 80 — chemin faux ?",
        v.len()
    );
    v
}

/// Les couples (fichier, ligne réduite) des lignes de code qui satisfont `motif`.
fn couples(sources: &[(String, String)], motif: &regex::Regex) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (f, t) in sources {
        for (_, l) in lignes_de_code(t) {
            if motif.is_match(l) {
                v.push((f.clone(), l.trim().to_string()));
            }
        }
    }
    v.sort();
    v
}

fn attendus(liste: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = liste
        .iter()
        .map(|(f, l)| (f.to_string(), l.to_string()))
        .collect();
    v.sort();
    v
}

/// Ôte d'un corps ses commentaires : blocs `/* … */` (sur le corps entier,
/// plusieurs lignes comprises), lignes de commentaire, fin de ligne après `//`.
///
/// ⚠️ **Limite** (revue de code P1 de la 32-4a, B4) : l'aide ne connaît pas
/// les littéraux. Un `//` **dans une chaîne** (`"https://…"`) coupe la ligne
/// comme un commentaire, si bien qu'un `state.pool` écrit après lui sur la même
/// ligne échappe au détecteur ; de même, un `/*` dans une chaîne ouvrirait un
/// bloc, qui avalerait tout jusqu'au `*/` suivant, sur plusieurs lignes. Aucun
/// des quatre fichiers lus par les gardes (ii) et (iii) — `routes/accounts.rs`,
/// `journal_entries.rs`, `letterings.rs`, `contacts.rs` — ne porte aujourd'hui
/// de chaîne contenant `//` ou `/*` (relevé de la revue P1 sur trois fichiers
/// et le seul `//`, étendu à `accounts.rs` et à `/*` en P2) ; la limite est
/// écrite aussi à la doc de `ac12_iii_inventaire_des_sites_non_resolus`.
fn sans_commentaires(corps: &str) -> String {
    let blocs = regex::Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let sans_blocs = blocs.replace_all(corps, " ");
    sans_blocs
        .lines()
        .filter(|l| !est_commentaire(l))
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Les corps des `pub async fn <prefixe>…` d'un texte : de la ligne d'ouverture
/// à la première ligne égale à `}`.
fn corps_des_handlers<'a>(texte: &'a str, prefixe: &str) -> Vec<(String, Vec<&'a str>)> {
    let lignes: Vec<&str> = texte.lines().collect();
    let ouverture = format!("pub async fn {prefixe}");
    let mut v = Vec::new();
    let mut i = 0;
    while i < lignes.len() {
        if lignes[i].starts_with(&ouverture) {
            let nom = lignes[i]
                .trim_start_matches("pub async fn ")
                .split('(')
                .next()
                .unwrap()
                .to_string();
            let fin = (i..lignes.len())
                .find(|&j| lignes[j] == "}")
                .expect("corps de handler fermé");
            v.push((nom, lignes[i..=fin].to_vec()));
            i = fin;
        }
        i += 1;
    }
    v
}

/// Témoins : chaque motif est d'abord trouvé dans un texte témoin — une faute de
/// frappe ne rend pas la garde vide.
#[test]
fn ac10_temoins_des_motifs() {
    let v1 = regex::Regex::new(MOTIF_V1).unwrap();
    for forme in ["lecture.pool()", "Lecture::pool(&l)", ".map(Lecture::pool)"] {
        assert!(v1.is_match(forme), "(v-1) doit voir {forme}");
    }
    assert!(
        !v1.is_match("state.pool"),
        "(v-1) ne doit pas voir le champ"
    );
    let v2 = regex::Regex::new(MOTIF_V2).unwrap();
    assert!(v2.is_match("Lecture::new(p)") && v2.is_match("x::Trace::new(p)"));
    assert!(
        !v2.is_match("DetailsTrace::new(p)"),
        "(v-2) : frontière de mot"
    );
    // Story 32-10a-ii (AC-ii3) : la poignée des prompts.
    assert!(v2.is_match("x::LecturePrompts::new(p)"));
    // Story 32-10a-iii (AC-iii1) : la poignée d'écriture des prompts.
    assert!(v2.is_match("x::EcriturePrompts::new(p)"));
    assert!(!v2.is_match("AutreEcriturePrompts::new(p)"));
    assert!(!v2.is_match("AutreLecturePrompts::new(p)"));
    // Story 32-8b (AC-B10) : les poignées des envois.
    assert!(v2.is_match("LectureEnvois::new(p)") && v2.is_match("x::EcritureEnvois::new(p)"));
    assert!(
        !v2.is_match("DetailsLectureEnvois::new(p)"),
        "(v-2) : frontière de mot, poignées des envois"
    );
    let vi = regex::Regex::new(MOTIF_VI).unwrap();
    assert!(
        vi.is_match("use axum::Router;") && vi.is_match("&AppState") && vi.is_match("CurrentUser")
    );
    assert!(
        est_commentaire("   /// doc") && est_commentaire("//! m") && !est_commentaire("x // y")
    );
    let temoin = "pub async fn export_x() {\n    // rapport.exporter(&t)\n    /*\n    rapport.exporter(&t)\n    */\n    let a = 1; // r.exporter(\n}\n";
    assert!(
        !sans_commentaires(temoin).contains(".exporter("),
        "(vii) : un commentaire ne compte pas"
    );
    assert!(sans_commentaires("    r.exporter(&t, f)").contains(".exporter("));
    let corps = corps_des_handlers(temoin, "export_");
    assert_eq!(corps.len(), 1);
    assert_eq!(corps[0].0, "export_x");
}

/// AC10 (i) et (ii) — `routes/reports.rs` sans `state.pool` ni `MySqlPool` ;
/// le corps de `list_accounts` et des cinq lectures de la 32-4a
/// ([`HANDLERS_MIGRES`]) sans `state.pool`, par le détecteur aplati
/// ([`MOTIF_POOL`], AC12 de la 32-4a ; témoins :
/// `ac12_temoins_du_detecteur_du_pool`).
#[test]
fn ac10_i_ii_handlers_sans_le_pool() {
    let src = racine_src();
    let reports = std::fs::read_to_string(src.join("routes/reports.rs")).unwrap();
    let fautes: Vec<String> = lignes_de_code(&reports)
        .into_iter()
        .filter(|(_, l)| l.contains("state.pool") || l.contains("MySqlPool"))
        .map(|(n, l)| format!("routes/reports.rs:{n}: {l}"))
        .collect();
    assert!(fautes.is_empty(), "AC10 (i) :\n{}", fautes.join("\n"));

    // (ii) — étendue par la Story 32-4a (AC12) aux cinq lectures du rollout,
    // puis par la 32-4b (AC13) aux six lectures des factures : le corps de
    // chaque handler migré ne lit pas `state.pool`.
    let mut fautes = Vec::new();
    for (fichier, handler) in HANDLERS_MIGRES {
        let texte = code_avant_les_tests(&src.join(fichier));
        let corps = corps_du_handler(&texte, handler)
            .unwrap_or_else(|| panic!("{fichier} : {handler} introuvable"));
        assert!(
            corps.len() > 3,
            "{fichier} : corps de {handler} non vide ({} lignes)",
            corps.len()
        );
        let n = occurrences_du_pool(&corps.join("\n"));
        if n > 0 {
            fautes.push(format!("{fichier} : {handler} lit state.pool ({n} fois)"));
        }
    }
    assert!(fautes.is_empty(), "AC10 (ii) :\n{}", fautes.join("\n"));
}

/// Les handlers dont la lecture passe par un service : `list_accounts` (32-3),
/// les cinq lectures de la 32-4a et les six de la 32-4b (factures clientes et
/// fournisseur).
const HANDLERS_MIGRES: &[(&str, &str)] = &[
    ("routes/accounts.rs", "list_accounts"),
    ("routes/journal_entries.rs", "list_journal_entries"),
    ("routes/journal_entries.rs", "get_journal_entry"),
    ("routes/letterings.rs", "get_open_items"),
    ("routes/contacts.rs", "list_contacts"),
    ("routes/contacts.rs", "get_contact"),
    ("routes/invoices.rs", "list_invoices"),
    ("routes/invoices.rs", "get_invoice"),
    ("routes/invoices.rs", "list_due_dates_handler"),
    ("routes/invoices.rs", "list_invoice_settlements_handler"),
    ("routes/supplier_invoices.rs", "list_supplier_invoices"),
    ("routes/supplier_invoices.rs", "get_supplier_invoice"),
    // Story 32-9a (AC-a12) : la liste des exercices.
    ("routes/fiscal_years.rs", "list_fiscal_years"),
    // Story 32-9b (AC-b1) : la liste des pièces importées.
    ("routes/imported_supplier_invoices.rs", "list_imported"),
    // Story 73-1b (#1404) : un document par identifiant.
    ("routes/imported_supplier_invoices.rs", "get_imported"),
    // Story 83-1b : les périodes de TVA et le formulaire de décompte.
    ("routes/vat_periods.rs", "get_vat_periods"),
    ("routes/vat_periods.rs", "get_vat_period_form"),
    // Story 83-3a : la concordance de la TVA.
    ("routes/vat_periods.rs", "get_vat_period_concordance"),
    // Story 83-5b : le fichier XML du décompte.
    ("routes/vat_periods.rs", "export_vat_xml"),
    // Story 84-3a : les quatre lectures des décomptes déposés.
    ("routes/vat_returns.rs", "list_vat_returns"),
    ("routes/vat_returns.rs", "get_vat_return"),
    ("routes/vat_returns.rs", "get_vat_return_lines"),
    ("routes/vat_returns.rs", "export_vat_return_xml"),
    // Story 87-4 : l'échéancier de la TVA.
    ("routes/vat_calendar.rs", "get_vat_calendar"),
    // Story 87-5a : les acomptes du décompte annuel.
    ("routes/vat_instalments.rs", "list_vat_instalments"),
    // Story 72-1 (#2083) : le compte d'un client.
    ("routes/contacts.rs", "get_customer_account"),
];

/// Une ligne de [`SITES_NON_RESOLUS`] : (fichier, `pub async fn`, `async fn`
/// toutes visibilités, handlers sur `state.pool`, aides sur `state.pool`).
type SiteNonResolu = (
    &'static str,
    usize,
    usize,
    &'static [&'static str],
    &'static [&'static str],
);

/// AC12 (iii) — l'inventaire clos des sites non résolus des fichiers du
/// rollout : (fichier, nombre de `pub async fn`, nombre d'`async fn` toutes
/// visibilités, handlers qui lisent encore `state.pool`, **aides hors corps**
/// qui lisent `state.pool`) — les dix mutants de la 32-4a (C-32-0-4), les deux
/// lectures de lettrage qu'aucun outil ne sert (C-32-4a-1) ; pour la 32-4b,
/// les douze mutants des factures, l'export CSV de l'échéancier (C-32-4b-1) et
/// les deux aides des mutants de `invoices.rs` (AC13 (iii)).
const SITES_NON_RESOLUS: &[SiteNonResolu] = &[
    // Story 32-9b (AC-b1, C-32-9-61) : la liste des pièces passe par
    // `pieces::lister_tout` ; les huit autres gestionnaires — l'import, la
    // complétion, l'écart, les fournisseurs proposés, les documents, qu'aucun
    // outil ne sert — restent sur `state.pool`. Les trois `async fn` non
    // publiques (`complete_import_once`, `attach_source_document_once`,
    // `detach_source_document_once`) reçoivent le pool en paramètre.
    (
        "routes/imported_supplier_invoices.rs",
        10,
        13,
        &[
            "attach_source_document",
            "complete_import",
            "detach_source_document",
            "discard_import",
            "get_imported_source_document",
            "get_supplier_candidates",
            "get_supplier_invoice_source_document",
            "post_inbox_import",
        ],
        &[],
    ),
    // Story 32-9a (AC-a12) : la liste des exercices passe par
    // `exercices::lister` ; les six autres gestionnaires — qu'aucun outil ne
    // sert — restent sur `state.pool`. Story 37-2 : + `update_rate_kinds`
    // (genres des cours d'un exercice), qu'aucun outil ne sert non plus.
    (
        "routes/fiscal_years.rs",
        8,
        8,
        &[
            "close_fiscal_year",
            "create_fiscal_year",
            "get_closing_checks",
            "get_fiscal_year",
            "reopen_fiscal_year",
            "update_fiscal_year",
            "update_rate_kinds",
        ],
        &[],
    ),
    (
        // Story 37-3b (AC-2 bis) : + `create_conversion` (handler, pool) et
        // `conversion_refusal` (aide privée, réécrit la réponse d'un refus) — 8 / 9.
        // Story 55-3a : + `get_journal_entry_documents`, sur le service
        // `ecritures::justificatifs` (aucun `state.pool`) — 9 / 10.
        // Story 82-1a : + `vat_assistant` (handler, pool : une transaction de
        // lecture terminée par `rollback`, qui n'écrit rien) — 10 / 11.
        // Story 82-2a : + `patch_line_attributes` (handler, pool) — 11 / 12.
        "routes/journal_entries.rs",
        11,
        12,
        &[
            "create_conversion",
            "create_journal_entry",
            "delete_journal_entry",
            "patch_line_attributes",
            "reverse_journal_entry",
            "reverse_journal_entry_at_next_fiscal_year_start",
            "update_journal_entry",
            "vat_assistant",
        ],
        &[],
    ),
    (
        "routes/letterings.rs",
        5,
        5,
        &[
            "create_lettering",
            "delete_lettering",
            "get_lettering",
            "get_lettering_proposals",
        ],
        &[],
    ),
    // Story 72-1 (#2083) : 5 → 6 — le compte d'un client, lecture par un service.
    // Réactivation d'un contact (#2304) : 6 → 7, mutant qu'aucun outil ne sert.
    (
        "routes/contacts.rs",
        7,
        7,
        &[
            "archive_contact",
            "create_contact",
            "reactivate_contact",
            "update_contact",
        ],
        &[],
    ),
    // Story 36-16a (#1167) : 13 → 14 `pub async fn`, 15 → 16 `async fn` — le
    // changement de compte analytique d'une facture, mutant qu'aucun outil ne sert.
    // Story tva1-2a (#395) : 16 → 17 `async fn` — l'aide `controler_les_taux`, le
    // contrôle des taux à la date des deux mutants `create_invoice` et
    // `update_invoice` (remplace l'appel au module `vat`, hors de ce fichier).
    // Story 85-4a : 17 → 18 `async fn` — l'aide `preparer_les_lignes`, la
    // préparation codée des lignes des deux mutants `create_invoice` et
    // `update_invoice` (dépôt `sale_documents_vat`).
    // Story 115-3b (#1609) : 18 → 20 `async fn` — `lire_la_fiche`, la fiche commune
    // à `get_invoice` et à un envoi répété, qui ne reçoit que la `Lecture` ; et
    // `deja_enregistree`, le contrôle du numéro d'une facture émise ailleurs, aide du
    // mutant `create_invoice`.
    // Story 80-5a-bis : 20 → 21 `async fn` — l'aide `controler_la_capacite`, le contrôle
    // du PDF d'un brouillon avant sa validation, seule ou en lot.
    (
        "routes/invoices.rs",
        14,
        21,
        &[
            "cancel_invoice_settlement_handler",
            "create_invoice",
            "delete_invoice",
            "export_due_dates_csv_handler",
            "reassign_project_handler",
            "settle_invoice_handler",
            "unvalidate_invoice_handler",
            "update_invoice",
            "validate_invoice_handler",
            "write_off_invoice_handler",
        ],
        &[
            "controler_la_capacite",
            "controler_les_taux",
            "deja_enregistree",
            "ensure_contact_belongs_to_company",
            "preparer_les_lignes",
            "with_draft_rounding_preview",
        ],
    ),
    // Story v017-4a (#849) : 7 → 11 `pub async fn`, 8 → 13 `async fn` — le
    // `PUT` (et sa tentative `update_supplier_invoice_once`, qui reçoit le
    // pool en paramètre), le `DELETE`, la validation et la dévalidation d'une
    // facture fournisseur, mutants qu'aucun outil ne sert. Story 34-8 (#938) :
    // 13 → 12 `async fn` — la méthode indentée `load_with_settlement_cancellation`,
    // relecture après le commit, est retirée (les gestes rendent la vue lue dans
    // leur transaction) ; les `pub async fn` restent 11.
    (
        "routes/supplier_invoices.rs",
        11,
        12,
        &[
            "cancel_supplier_invoice",
            "cancel_supplier_invoice_settlement",
            "create_supplier_invoice",
            "delete_supplier_invoice",
            "pay_supplier_invoice",
            "unvalidate_supplier_invoice",
            "update_supplier_invoice",
            "validate_supplier_invoice",
        ],
        &[],
    ),
];

/// Le détecteur commun de (ii) et (iii) (Story 32-4a, AC12) : `state.pool` sur
/// un texte **aplati** et sans commentaires — `\s` traverse les fins de ligne,
/// si bien que la forme coupée par rustfmt (`state` / `.pool`) compte aussi
/// (#738 B4, pour cette seule forme).
const MOTIF_POOL: &str = r"\bstate\s*\.\s*pool\b";

/// Nombre d'occurrences de [`MOTIF_POOL`] dans `texte`, commentaires ôtés.
fn occurrences_du_pool(texte: &str) -> usize {
    regex::Regex::new(MOTIF_POOL)
        .unwrap()
        .find_iter(&sans_commentaires(texte))
        .count()
}

/// Le texte d'un fichier de `src/`, tronqué à sa première ligne `#[cfg(test)]`.
fn code_avant_les_tests(chemin: &Path) -> String {
    std::fs::read_to_string(chemin)
        .unwrap_or_else(|e| panic!("{} illisible : {e}", chemin.display()))
        .lines()
        .take_while(|l| l.trim() != "#[cfg(test)]")
        .collect::<Vec<_>>()
        .join("\n")
}

/// Le corps du handler de nom **exact** `nom` (définition de
/// [`corps_des_handlers`]) — le préfixe `get_lettering` rendrait aussi
/// `get_lettering_proposals`.
fn corps_du_handler<'a>(texte: &'a str, nom: &str) -> Option<Vec<&'a str>> {
    corps_des_handlers(texte, nom)
        .into_iter()
        .find(|(n, _)| n == nom)
        .map(|(_, corps)| corps)
}

/// Témoins du détecteur commun (AC12 (ii), #738 A5) : il trouve `state.pool`
/// en une ligne, coupé par rustfmt, et dans le corps réel de `get_lettering` ;
/// il ne le trouve ni dans un commentaire ni dans `lecture.pool()`.
#[test]
fn ac12_temoins_du_detecteur_du_pool() {
    assert_eq!(occurrences_du_pool("let c = state.pool.acquire();"), 1);
    assert_eq!(
        occurrences_du_pool("let mut conn = state\n        .pool\n        .acquire()"),
        1,
        "forme coupée par rustfmt"
    );
    assert_eq!(occurrences_du_pool("    // state.pool"), 0, "commentaire");
    assert_eq!(occurrences_du_pool("lecture.pool()"), 0, "poignée");
    let letterings = code_avant_les_tests(&racine_src().join("routes/letterings.rs"));
    let corps = corps_du_handler(&letterings, "get_lettering").expect("get_lettering");
    assert!(
        occurrences_du_pool(&corps.join("\n")) >= 1,
        "corps réel de get_lettering"
    );
}

/// Les corps des **aides** d'un texte (Story 32-4b, AC13 (iii)) : les fonctions
/// de premier niveau dont la ligne d'ouverture **commence** par `fn ` ou
/// `async fn `, non `pub` ou de visibilité restreinte (`pub(super)`, `pub(crate)` :
/// l'aide d'un autre fichier de routes, Story 80-5a), de la ligne d'ouverture à la première ligne égale à
/// `}` — la définition du corps d'un handler ([`corps_des_handlers`]).
fn corps_des_aides(texte: &str) -> Vec<(String, Vec<&str>)> {
    let lignes: Vec<&str> = texte.lines().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < lignes.len() {
        let ligne = lignes[i]
            .strip_prefix("pub(super) ")
            .or_else(|| lignes[i].strip_prefix("pub(crate) "))
            .unwrap_or(lignes[i]);
        let reste = ligne
            .strip_prefix("async fn ")
            .or_else(|| ligne.strip_prefix("fn "));
        if let Some(reste) = reste {
            let nom = reste.split(['(', '<']).next().unwrap().trim().to_string();
            let fin = (i..lignes.len())
                .find(|&j| lignes[j] == "}")
                .expect("corps d'aide fermé");
            v.push((nom, lignes[i..=fin].to_vec()));
            i = fin;
        }
        i += 1;
    }
    v
}

/// AC12 (iii) — dans les fichiers du rollout, l'ensemble des handlers dont
/// le corps lit `state.pool` est exactement [`SITES_NON_RESOLUS`] ; le nombre
/// de `pub async fn` et d'`async fn` toutes visibilités est figé ; et, au
/// niveau du fichier, aucune occurrence hors d'un corps (le compte du fichier
/// égale la somme des corps des handlers **et des aides**, Story 32-4b) — ce
/// qui voit une fonction asynchrone non `pub` ou une aide synchrone posée entre
/// deux handlers ; l'ensemble des aides ([`corps_des_aides`]) qui lisent
/// `state.pool` est figé lui aussi (cinquième champ).
///
/// **Limites** (#738 B4, hors périmètre) : le champ lu sous un autre nom que
/// `state` — déstructuration `State(AppState { pool, .. })`, liaison renommée
/// (`s.pool`, `let st = &state;` puis `st.pool`), `self.pool` dans un
/// `impl AppState`, `(&state).pool`, `state.clone().pool`, `tx::begin(&state)` —, une macro à
/// paramètre ident ; et, dans `accounts.rs`, une aide appelée par
/// `list_accounts` (ce fichier porte légitimement `state.pool` hors de tout
/// corps : il n'est pas compté au niveau du fichier) ; enfin, une chaîne qui
/// contient `//` ou `/*`, que [`sans_commentaires`] prend pour un commentaire —
/// elle masque un `state.pool` de la même ligne pour `//`, ou de toute ligne
/// jusqu'au `*/` suivant pour `/*` (revue de code P1 de la 32-4a, B4).
#[test]
fn ac12_iii_inventaire_des_sites_non_resolus() {
    let async_fn = regex::Regex::new(r"^\s*(pub(\([^)]*\))?\s+)?async\s+fn\b").unwrap();
    let mut fautes = Vec::new();
    for (fichier, nb_pub, nb_async, attendus, aides_attendues) in SITES_NON_RESOLUS {
        let texte = code_avant_les_tests(&racine_src().join(fichier));
        let corps = corps_des_handlers(&texte, "");
        if corps.len() != *nb_pub {
            fautes.push(format!(
                "{fichier} : {} pub async fn, {nb_pub} attendus",
                corps.len()
            ));
        }
        let n_async = lignes_de_code(&texte)
            .iter()
            .filter(|(_, l)| async_fn.is_match(l))
            .count();
        if n_async != *nb_async {
            fautes.push(format!(
                "{fichier} : {n_async} async fn (toutes visibilités), {nb_async} attendues"
            ));
        }
        let mut lisent: Vec<&str> = Vec::new();
        let mut somme = 0;
        for (nom, lignes) in &corps {
            let n = occurrences_du_pool(&lignes.join("\n"));
            somme += n;
            if n > 0 {
                lisent.push(nom.as_str());
            }
        }
        lisent.sort();
        let mut attendus = attendus.to_vec();
        attendus.sort();
        if lisent != attendus {
            fautes.push(format!(
                "{fichier} : handlers sur state.pool {lisent:?}, attendus {attendus:?}"
            ));
        }
        // Story 32-4b — les aides hors corps qui lisent `state.pool`.
        let mut aides: Vec<&str> = Vec::new();
        let mut somme_aides = 0;
        let corps_aides = corps_des_aides(&texte);
        for (nom, lignes) in &corps_aides {
            let n = occurrences_du_pool(&lignes.join("\n"));
            somme_aides += n;
            if n > 0 {
                aides.push(nom.as_str());
            }
        }
        aides.sort();
        let mut aides_attendues = aides_attendues.to_vec();
        aides_attendues.sort();
        if aides != aides_attendues {
            fautes.push(format!(
                "{fichier} : aides sur state.pool {aides:?}, attendues {aides_attendues:?}"
            ));
        }
        let fichier_entier = occurrences_du_pool(&texte);
        if fichier_entier != somme + somme_aides {
            fautes.push(format!(
                "{fichier} : {fichier_entier} occurrences de state.pool dans le fichier, {somme} dans les corps des handlers et {somme_aides} dans ceux des aides — une occurrence hors d'un handler ou d'une aide"
            ));
        }
    }
    assert!(fautes.is_empty(), "AC12 (iii) :\n{}", fautes.join("\n"));
}

/// Les formes permises de `state` dans le corps d'un handler migré (Story
/// 32-4b, AC13 (ix)) : l'extracteur `State(state)`, et les poignées
/// `state.lecture()`, `state.trace()` et le bundle `state.i18n` — blancs
/// tolérés (rustfmt peut couper).
const FORMES_PERMISES_DE_STATE: [&str; 3] = [
    r"State\s*\(\s*state\s*\)",
    r"\bstate\s*\.\s*(lecture|trace)\s*\(\s*\)",
    r"\bstate\s*\.\s*i18n\b",
];

/// Ce que (ix) reproche à un corps de handler migré, aplati et sans
/// commentaires : l'absence de `State(state)`, ou une occurrence de `state` qui
/// n'est aucune des [`FORMES_PERMISES_DE_STATE`] (le compte des `\bstate\b`
/// doit égaler la somme des comptes des formes permises).
fn usages_interdits_de_state(corps: &str) -> Option<String> {
    let texte = sans_commentaires(corps);
    let extracteur = regex::Regex::new(FORMES_PERMISES_DE_STATE[0]).unwrap();
    if !extracteur.is_match(&texte) {
        return Some("pas d'extracteur State(state)".into());
    }
    let permis: usize = FORMES_PERMISES_DE_STATE
        .iter()
        .map(|m| regex::Regex::new(m).unwrap().find_iter(&texte).count())
        .sum();
    let tous = regex::Regex::new(r"\bstate\b")
        .unwrap()
        .find_iter(&texte)
        .count();
    (tous != permis)
        .then(|| format!("{tous} occurrences de state, {permis} sous une forme permise"))
}

/// AC13 (ix) — Story 32-4b (C-32-4b-9) : dans le corps de chacun des
/// [`HANDLERS_MIGRES`], les **seuls** usages de `state` sont `State(state)`,
/// `state.lecture()`, `state.trace()` et `state.i18n`. Ferme, pour les handlers
/// migrés, les formes de #738 B4 que (ii) ne voit pas : une aide appelée avec
/// `&state` (le trou de `get_invoice`, qui passait `&state` à une aide lisant le
/// pool), une liaison renommée (`let st = &state;`), un `state.clone()`, et une
/// déstructuration (`State(AppState { pool, .. })`, faute de `State(state)`).
/// Ne lit que les corps des handlers migrés : une aide appelée **depuis une
/// aide** n'est vue que par (iii).
#[test]
fn ac13_ix_les_seuls_usages_de_state_d_un_handler_migre() {
    // Témoins : chaque forme interdite est vue, chaque forme permise acceptée.
    let ouvre = "pub async fn h(\n    State(state): State<AppState>,\n) -> R {\n";
    for interdite in [
        "    f(&state, x).await?;",
        "    let p = &state.pool;",
        "    let st = &state;",
        "    let s = state.clone();",
    ] {
        assert!(
            usages_interdits_de_state(&format!("{ouvre}{interdite}\n}}")).is_some(),
            "(ix) doit voir {interdite}"
        );
    }
    assert!(
        usages_interdits_de_state(
            "pub async fn h(\n    State(AppState { pool, .. }): State<AppState>,\n) -> R {\n    f(&pool)\n}"
        )
        .is_some(),
        "(ix) doit refuser un corps sans State(state)"
    );
    for permise in [
        "    s(&state.lecture()).await?;",
        "    s(&state . lecture ()).await?;",
        "    let t = state\n        .trace();",
        "    let m = state.i18n.format(&l, k, None);",
        "    // f(&state, x) : un commentaire ne compte pas",
    ] {
        assert_eq!(
            usages_interdits_de_state(&format!("{ouvre}{permise}\n}}")),
            None,
            "(ix) doit accepter {permise}"
        );
    }

    let src = racine_src();
    let mut fautes = Vec::new();
    for (fichier, handler) in HANDLERS_MIGRES {
        let texte = code_avant_les_tests(&src.join(fichier));
        let corps = corps_du_handler(&texte, handler)
            .unwrap_or_else(|| panic!("{fichier} : {handler} introuvable"));
        if let Some(faute) = usages_interdits_de_state(&corps.join("\n")) {
            fautes.push(format!("{fichier} : {handler} — {faute}"));
        }
    }
    assert!(fautes.is_empty(), "AC13 (ix) :\n{}", fautes.join("\n"));
}

/// Les cinq modules de services du rollout (AC12 (viii)) : trois de la 32-4a,
/// deux de la 32-4b.
const SERVICES_DU_ROLLOUT: [&str; 5] = [
    "services/ecritures.rs",
    "services/postes_ouverts.rs",
    "services/carnet.rs",
    "services/factures.rs",
    "services/factures_fournisseur.rs",
];

const MOTIF_VIII: &str = r"\bTrace\b|\btrace\b";

/// AC12 (viii) — les services du rollout ne tracent rien : leurs lignes de code
/// ne nomment ni `Trace` ni `trace`. Témoins : le motif voit `trace: &Trace`,
/// pas `tracing::warn!`.
#[test]
fn ac12_viii_les_services_du_rollout_ne_tracent_pas() {
    let motif = regex::Regex::new(MOTIF_VIII).unwrap();
    assert!(
        motif.is_match("trace: &Trace"),
        "(viii) doit voir trace: &Trace"
    );
    assert!(
        !motif.is_match("tracing::warn!(\"x\")"),
        "(viii) ne doit pas voir tracing"
    );
    let sources: Vec<(String, String)> = sources()
        .into_iter()
        .filter(|(f, _)| SERVICES_DU_ROLLOUT.contains(&f.as_str()))
        .collect();
    assert_eq!(sources.len(), 5, "les cinq services du rollout lus");
    let trouves = couples(&sources, &motif);
    assert!(
        trouves.is_empty(),
        "AC12 (viii) : un service du rollout nomme la trace : {trouves:?}"
    );
}

/// AC10 (v-1) — aucun appel ni chemin de l'accesseur `pool` hors de `services/`.
#[test]
fn ac10_v1_aucun_acces_au_pool_hors_des_services() {
    let motif = regex::Regex::new(MOTIF_V1).unwrap();
    let hors: Vec<(String, String)> = sources()
        .into_iter()
        .filter(|(f, _)| !f.starts_with("services/"))
        .collect();
    let trouves = couples(&hors, &motif);
    assert_eq!(
        trouves,
        attendus(EXCEPTIONS_V1),
        "AC10 (v-1) : accès au pool d'une poignée hors de services/"
    );
}

/// AC10 (v-2) — `Lecture::new(`/`Trace::new(` aux seules lignes du câblage de
/// `lib.rs` (deux en 32-3 ; trois depuis la 32-6a, la lecture des outils du MCP ;
/// cinq depuis la 32-8b, les poignées des envois).
#[test]
fn ac10_v2_les_poignees_ne_se_fabriquent_qu_au_cablage() {
    let motif = regex::Regex::new(MOTIF_V2).unwrap();
    assert_eq!(
        couples(&sources(), &motif),
        attendus(FABRIQUES_V2),
        "AC10 (v-2) : fabrique de poignée hors du câblage de lib.rs"
    );
}

/// AC10 (vi) — la règle de l'AC1 : dans `services/`, exactement deux lignes de
/// code nomment `axum`, `AppState` ou `CurrentUser`.
#[test]
fn ac10_vi_services_sans_axum_ni_app_state() {
    let motif = regex::Regex::new(MOTIF_VI).unwrap();
    let services: Vec<(String, String)> = sources()
        .into_iter()
        .filter(|(f, _)| f.starts_with("services/"))
        .collect();
    assert_eq!(
        services.len(),
        31,
        "services/ : trente et un fichiers attendus (parts_activites.rs de la 86-3 ; transition_tva.rs de la 87-3a ; acomptes_tva.rs de la 87-5a ; echeancier_tva.rs et parametres.rs de la 87-4 ; paiement_tva.rs de la tva4b-3 ; decompte_ecriture.rs de la tva4b-1 ; cinq de la 32-3, trois de la 32-4a, deux de la 32-4b, \
         cles_mcp.rs de la 32-5b, serveur_mcp.rs de la 32-6a, envois_mcp.rs de la 32-8b, \
         exercices.rs de la 32-9a, pieces.rs de la 32-9b, prompts_mcp.rs de la 32-10a-ii, \
         formulaire_tva.rs de la 83-1b, concordance_tva.rs de la 83-3a, vat_xml.rs et \
         vat_xml_tests.rs de la 83-5b, depots_tva.rs et depots_tva_tests.rs de la 84-3a, \
         concordance_annuelle.rs de la 84-5, comptes_clients.rs de la 72-1), {:?}",
        services.iter().map(|(f, _)| f).collect::<Vec<_>>()
    );
    assert_eq!(
        couples(&services, &motif),
        attendus(RESIDUS_VI),
        "AC10 (vi) : type d'Axum ou AppState dans le code de services/"
    );
}

/// AC10 (vii) — le bon usage à chaque handler : huit `export_…` qui appellent
/// `.exporter(` et jamais `.afficher(`, huit `get_…` l'inverse (neuf chacun
/// avant la Story 83-6, qui retire les deux de l'ancien rapport par taux).
#[test]
fn ac10_vii_le_bon_usage_a_chaque_handler() {
    let reports = std::fs::read_to_string(racine_src().join("routes/reports.rs")).unwrap();
    let mut fautes = Vec::new();
    for (prefixe, present, absent) in [
        ("export_", ".exporter(", ".afficher("),
        ("get_", ".afficher(", ".exporter("),
    ] {
        let corps = corps_des_handlers(&reports, prefixe);
        assert_eq!(corps.len(), 8, "huit handlers {prefixe}… attendus");
        for (nom, lignes) in corps {
            let texte = lignes.join("\n");
            if !sans_commentaires(&texte).contains(present) {
                fautes.push(format!("{nom} : n'appelle pas {present}"));
            }
            if lignes
                .iter()
                .any(|l| !est_commentaire(l) && l.contains(absent))
            {
                fautes.push(format!("{nom} : appelle {absent}"));
            }
        }
    }
    assert!(fautes.is_empty(), "AC10 (vii) :\n{}", fautes.join("\n"));
}

// ============================================================
// #1741 — un export ne lit pas les justificatifs
// ============================================================

/// La table des pièces jointes supprimée, l'union des justificatifs échoue dès
/// qu'elle est lue (sa septième branche nomme la table) : la même demande,
/// `with_documents` à vrai, réussit à l'export et échoue à l'affichage, au
/// grand livre comme au journal. L'affichage est d'abord joué avant la
/// suppression, et réussit : son échec ne vient que de la table.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_exports_ne_lisent_pas_les_justificatifs(pool: MySqlPool) {
    let livres = poser_livres(&pool).await;
    let lecture = lecture_seule(&pool).await;
    let admin = api(&livres, Role::Admin);
    let demande = DemandeGrandLivre {
        from: date(BORNE_DEBUT),
        to: date(BORNE_FIN),
        account_ids: None,
        include_zero: false,
        offset: None,
        limit: None,
        focus_entry_id: None,
        with_documents: true,
    };
    let journaux = DemandeJournaux {
        periode: DemandePeriode {
            fiscal_year_id: livres.fy(),
            period_start: None,
            period_end: None,
        },
        journal: None,
    };
    rapports::grand_livre(&admin, &lecture, demande.clone(), Affichage)
        .await
        .map(|_| ())
        .expect("écran du grand livre, table présente");
    rapports::journaux(&admin, &lecture, journaux, Affichage)
        .await
        .map(|_| ())
        .expect("écran des journaux, table présente");
    sqlx::query("DROP TABLE journal_entry_documents")
        .execute(&pool)
        .await
        .unwrap();
    for format in [FormatExport::Csv, FormatExport::Pdf] {
        rapports::grand_livre(&admin, &lecture, demande.clone(), Export(format))
            .await
            .map(|_| ())
            .expect("grand livre exporté sans lire les justificatifs");
        rapports::journaux(&admin, &lecture, journaux, Export(format))
            .await
            .map(|_| ())
            .expect("journaux exportés sans lire les justificatifs");
    }
    assert!(
        rapports::grand_livre(&admin, &lecture, demande.clone(), Affichage)
            .await
            .is_err(),
        "l'écran du grand livre lit les justificatifs"
    );
    assert!(
        rapports::journaux(&admin, &lecture, journaux, Affichage)
            .await
            .is_err(),
        "l'écran des journaux lit les justificatifs"
    );
}
