//! Story 85-5 (AC-1, C-5-15) — la forme de la décision de codage d'une
//! diminution, point d'accroche de 86-4a et de 87-1a :
//!
//! - une issue anticipée d'une étape en tête (substitut de l'étape 0 de 86-4a)
//!   n'évalue aucune des étapes suivantes ni les contrôles de l'étape 4 ; elle
//!   ne fait construire la version codée que si elle demande le jugement du gel ;
//! - l'étape 4 juge la liste **rendue** par la construction (une liste modifiée,
//!   substitut de `appliquer_mode_recu_aux_lignes` de 87-1a, est celle que les
//!   contrôles voient) ;
//! - les étapes 1 à 3 lisent le statut reçu, sans le relire.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, StatutTva, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::NewJournalEntryLine;
use kesh_db::errors::DbError;
use kesh_db::repositories::diminutions_tva::{
    ContexteDecision, DecisionDiminution, ETAPES, Etape, FormeVente, Suite,
    decider_codage_diminution,
};
use kesh_db::repositories::invoice_settlements::SaleEntryLine;
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn servi() -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: None,
            du: d(2024, 1, 1),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2025,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

/// Une vente codée (une base, code 9).
fn vente() -> Vec<SaleEntryLine> {
    vec![SaleEntryLine {
        account_id: 1,
        debit: dec!(0),
        credit: dec!(100),
        vat: Some(LineVat {
            code_id: 9,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
            activity_id: None,
        }),
    }]
}

/// Une version codée dont le code n'existe pas : les contrôles, s'ils
/// couraient, rendraient un refus de rang 1 (défaut de construction, 500).
fn version_au_code_inconnu(compte: i64) -> Vec<NewJournalEntryLine> {
    vec![NewJournalEntryLine {
        account_id: compte,
        debit: dec!(100),
        credit: dec!(0),
        project_id: None,
        foreign: None,
        vat: Some(LineVat {
            code_id: 999_999,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
            activity_id: None,
        }),
    }]
}

static ETAPES_EVALUEES: AtomicUsize = AtomicUsize::new(0);

fn etape_comptee(_: &ContexteDecision<'_>) -> Suite {
    ETAPES_EVALUEES.fetch_add(1, Ordering::SeqCst);
    Suite::Continuer
}

fn etape_0_sans_gel(_: &ContexteDecision<'_>) -> Suite {
    Suite::Replier {
        avertissement: None,
        juger_le_gel: false,
    }
}

fn etape_0_avec_gel(_: &ContexteDecision<'_>) -> Suite {
    Suite::Replier {
        avertissement: Some(serde_json::json!({ "code": "SUBSTITUT" })),
        juger_le_gel: true,
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_issue_anticipee_court_circuite_les_etapes_et_les_controles(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let statut = servi();
    let lignes = vente();
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
        // Story 86-4a : une vente effective (l'étape 0 continue).
        forme_vente: FormeVente::TvaSeparee,
        invoice_id: 1,
    };
    let compte = seeded.accounts["3000"];
    let construites = AtomicUsize::new(0);

    // Sans gel : aucune étape suivante, aucune construction.
    let etapes: [Etape; 3] = [etape_0_sans_gel, etape_comptee, etape_comptee];
    let mut tx = pool.begin().await.unwrap();
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &etapes,
        || {
            construites.fetch_add(1, Ordering::SeqCst);
            Ok(version_au_code_inconnu(compte))
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(dec, DecisionDiminution::ReplierSansAvertissement),
        "{dec:?}"
    );
    assert_eq!(ETAPES_EVALUEES.load(Ordering::SeqCst), 0, "étapes 1 à 3");
    assert_eq!(construites.load(Ordering::SeqCst), 0);

    // Avec gel : la version est construite et jugée par le gel seul — les
    // contrôles (qui rendraient un 500 sur ce code inconnu) ne courent pas.
    let etapes: [Etape; 3] = [etape_0_avec_gel, etape_comptee, etape_comptee];
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &etapes,
        || {
            construites.fetch_add(1, Ordering::SeqCst);
            Ok(version_au_code_inconnu(compte))
        },
    )
    .await
    .unwrap();
    assert!(
        matches!(&dec, DecisionDiminution::ReplierSignale(a) if a["code"] == "SUBSTITUT"),
        "{dec:?}"
    );
    assert_eq!(ETAPES_EVALUEES.load(Ordering::SeqCst), 0);
    assert_eq!(construites.load(Ordering::SeqCst), 1);
}

/// L'étape 4 juge la liste RENDUE par la construction (substitut de la
/// modification de 87-1a). Revue de code P1 (L6), rendu probant : la liste de
/// départ porte un code **existant** de la société — jugée seule, elle rend un
/// repli (`code_unusable`, la société n'étant pas inscrite à la date : rang 3),
/// jamais un 500 ; seule la modification y pose un code inconnu, que les
/// contrôles voient (défaut de construction → `Invariant`).
#[sqlx::test(migrations = "./test-schema")]
async fn l_etape_4_juge_la_liste_finale(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'CH', 'VN', 'Libellé fictif', 'sale', NULL, 'normal', TRUE, TRUE, TRUE) \
         RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let statut = servi();
    let lignes = vente();
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
        // Story 86-4a : une vente effective (l'étape 0 continue).
        forme_vente: FormeVente::TvaSeparee,
        invoice_id: 1,
    };
    let compte = seeded.accounts["3000"];
    let version_valide = || {
        let mut l = version_au_code_inconnu(compte);
        l[0].vat.as_mut().unwrap().code_id = code;
        l
    };
    let mut tx = pool.begin().await.unwrap();
    // Témoin : la liste de départ, jugée telle quelle, se replie.
    let temoin = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || Ok(version_valide()),
    )
    .await
    .unwrap();
    assert!(
        matches!(&temoin, DecisionDiminution::ReplierSignale(a)
            if a["details"]["reason"] == "code_unusable"),
        "{temoin:?}"
    );
    // La liste modifiée : c'est elle que les contrôles jugent.
    let r = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || {
            let mut l = version_valide();
            l[0].vat.as_mut().unwrap().code_id = 888_888;
            Ok(l)
        },
    )
    .await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
}

/// La production enchaîne l'étape 1 puis le prédicat : une vente non codée se
/// replie sans construire la version codée.
#[sqlx::test(migrations = "./test-schema")]
async fn une_vente_non_codee_ne_construit_rien(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let statut = servi();
    let mut lignes = vente();
    lignes[0].vat = None;
    let ctx = ContexteDecision {
        lignes_vente: &lignes,
        document_code: true,
        statut: &statut,
        // Story 86-4a : une vente effective (l'étape 0 continue).
        forme_vente: FormeVente::TvaSeparee,
        invoice_id: 1,
    };
    let mut tx = pool.begin().await.unwrap();
    let dec = decider_codage_diminution(
        &mut tx,
        seeded.company_id,
        d(2025, 4, 1),
        &ctx,
        &ETAPES,
        || panic!("aucune construction pour une vente non codée"),
    )
    .await
    .unwrap();
    assert!(
        matches!(&dec, DecisionDiminution::ReplierSignale(a)
            if a["details"]["reason"] == "origin_not_coded"),
        "{dec:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 85-8a1 (AC-1, AC-2 b, AC-3) — une version codée qui porte un code
// d'achat ou d'acquisition se replie, signalée, après le jugement du gel.
// ---------------------------------------------------------------------------

/// Inscrit la société dès 2024, 2025 réglée en méthode effective (le statut
/// que `controler_tva_in_tx` relit en base).
async fn assujettir_2025(pool: &MySqlPool, company_id: i64) {
    use kesh_db::entities::VatRegistrationFields;
    use kesh_db::repositories::vat_settings;
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: d(2024, 1, 1),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    let StatutTva::Assujetti { reglage, .. } = servi() else {
        unreachable!("servi() est assujetti")
    };
    vat_settings::create_year_in_tx(&mut tx, company_id, &reglage)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// Un code fictif de la société, du genre donné (aucun nom du jeu suisse).
async fn code_du_genre(pool: &MySqlPool, company_id: i64, nom: &str, kind: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'CH', ?, 'Libellé fictif', ?, NULL, NULL, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// La version codée d'un avoir : une ligne de base au débit de `compte`, codée
/// `code`, et sa contrepartie non codée.
fn version_codee(compte: i64, contrepartie: i64, code: i64) -> Vec<NewJournalEntryLine> {
    vec![
        NewJournalEntryLine {
            account_id: compte,
            debit: dec!(100),
            credit: dec!(0),
            project_id: None,
            foreign: None,
            vat: Some(LineVat {
                code_id: code,
                role: VatLineRole::Base,
                group: 1,
                base_amount: None,
                activity_id: None,
            }),
        },
        NewJournalEntryLine {
            account_id: contrepartie,
            debit: dec!(0),
            credit: dec!(100),
            project_id: None,
            foreign: None,
            vat: None,
        },
    ]
}

/// La forme fixée du repli (C-8a1-7), relue par 85-8b.
fn repli_code_d_achat() -> serde_json::Value {
    serde_json::json!({ "code": "VAT_DOCUMENT_NOT_CODED",
        "details": { "reason": "purchase_code_on_sale" } })
}

async fn decider(
    pool: &MySqlPool,
    company_id: i64,
    date: NaiveDate,
    lignes: Vec<NewJournalEntryLine>,
) -> Result<DecisionDiminution, DbError> {
    let statut = servi();
    let vente = vente();
    let ctx = ContexteDecision {
        lignes_vente: &vente,
        document_code: true,
        statut: &statut,
        // Story 86-4a : une vente effective (l'étape 0 continue).
        forme_vente: FormeVente::TvaSeparee,
        invoice_id: 1,
    };
    let mut tx = pool.begin().await.unwrap();
    decider_codage_diminution(&mut tx, company_id, date, &ctx, &ETAPES, || Ok(lignes)).await
}

/// AC-2 b — un code d'achat ou d'acquisition sur la version codée replie,
/// signalé, sur un compte de produit **et** sur un compte d'actif (le genre se
/// lit sur le code, jamais sur le type du compte : M-S2) ; la même version d'un
/// code de vente se code.
#[sqlx::test(migrations = "./test-schema")]
async fn s8a1_un_code_d_achat_replie_la_diminution(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    assujettir_2025(&pool, s.company_id).await;
    let vente_code = code_du_genre(&pool, s.company_id, "VF", "sale").await;
    let achat = code_du_genre(&pool, s.company_id, "AF", "purchase").await;
    let acquisition = code_du_genre(&pool, s.company_id, "QF", "acquisition").await;
    let date = d(2025, 4, 10);
    for (quoi, compte) in [("produit", "3000"), ("actif", "1100")] {
        for code in [achat, acquisition] {
            let dec = decider(
                &pool,
                s.company_id,
                date,
                version_codee(s.accounts[compte], s.accounts["2000"], code),
            )
            .await
            .unwrap();
            assert!(
                matches!(&dec, DecisionDiminution::ReplierSignale(a) if *a == repli_code_d_achat()),
                "{quoi}, code {code} : {dec:?}"
            );
        }
    }
    let dec = decider(
        &pool,
        s.company_id,
        date,
        version_codee(s.accounts["3000"], s.accounts["2000"], vente_code),
    )
    .await
    .unwrap();
    assert!(matches!(dec, DecisionDiminution::Coder(_)), "{dec:?}");
}

/// AC-2 b, AC-3, C-8a1-11 — le repli d'un code d'achat juge le gel : une version
/// codée datée d'une période déposée est refusée `VAT_PERIOD_FILED` (M-S3).
#[sqlx::test(migrations = "./test-schema")]
async fn s8a1_le_repli_d_un_code_d_achat_juge_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    assujettir_2025(&pool, s.company_id).await;
    let achat = code_du_genre(&pool, s.company_id, "AF", "purchase").await;
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         filed_at, filed_by, created_by) \
         VALUES (?, 2025, 2, '2025-04-01', '2025-06-30', 'initial', 1, 'filed', 'effective', \
         'quarterly', 'agreed', '{}', FALSE, NOW(3), ?, ?)",
    )
    .bind(s.company_id)
    .bind(s.admin_user_id)
    .bind(s.admin_user_id)
    .execute(&pool)
    .await
    .unwrap();
    let r = decider(
        &pool,
        s.company_id,
        d(2025, 5, 15),
        version_codee(s.accounts["3000"], s.accounts["2000"], achat),
    )
    .await;
    assert!(matches!(r, Err(DbError::VatPeriodFiled { .. })), "{r:?}");
    // Hors de la période déposée : le repli.
    let dec = decider(
        &pool,
        s.company_id,
        d(2025, 7, 1),
        version_codee(s.accounts["3000"], s.accounts["2000"], achat),
    )
    .await
    .unwrap();
    assert!(
        matches!(&dec, DecisionDiminution::ReplierSignale(a) if *a == repli_code_d_achat()),
        "{dec:?}"
    );
}
