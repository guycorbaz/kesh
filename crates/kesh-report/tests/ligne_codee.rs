//! Story 81-5b (AC-2) — le code TVA d'une ligne au grand livre et au journal.
//!
//! - une ligne codée porte `vatCode` (le code court, `vat_codes.code`) ; une ligne
//!   sans code sérialise exactement les clés d'avant (contrat additif) ;
//! - la jointure `vat_codes` porte le prédicat de société : une ligne dont
//!   `vat_code_id` désigne, par SQL direct, un code d'une **autre** société rend
//!   un rapport sans `vatCode` (jamais le texte du code étranger) ;
//! - les exports CSV et PDF ne lisent pas le champ (C-5-7).
//!
//! Les codes sont posés en SQL direct : la société seedée n'en porte aucun.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::{
    Journal, LineVat, NewJournalEntry, NewJournalEntryLine, VatLineRole,
};
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_report::general_ledger::{LedgerOptions, LedgerPeriod};
use kesh_report::period::ReportPeriod;
use kesh_report::{
    GeneralLedger, JournalReport, PdfContext, generate_general_ledger, generate_journal_report,
    render_general_ledger_csv, render_general_ledger_pdf, render_journal_report_csv,
    render_journal_report_pdf, texte_pdf,
};
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date valide")
}

/// Un code TVA posé en SQL direct pour `company_id`.
async fn code_tva(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective) \
         VALUES (?, ?, ?, 'outside', TRUE)",
    )
    .bind(company_id)
    .bind(code)
    .bind(format!("Libellé {code}"))
    .execute(pool)
    .await
    .expect("code TVA")
    .last_insert_id() as i64
}

/// Une écriture de la société seedée : débit 1100, crédit 3000 ; la ligne de
/// 3000 porte `vat` s'il est donné (ligne de base).
async fn ecriture(
    pool: &MySqlPool,
    seed: &SeededCompany,
    date: NaiveDate,
    libelle: &str,
    vat: Option<LineVat>,
) -> i64 {
    journal_entries::create(
        pool,
        seed.fiscal_year_id,
        Acteur::utilisateur(seed.admin_user_id),
        NewJournalEntry {
            company_id: seed.company_id,
            entry_date: date,
            journal: Journal::Ventes,
            description: libelle.into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: seed.accounts["1100"],
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: seed.accounts["3000"],
                    debit: dec!(0),
                    credit: dec!(10),
                    project_id: None,
                    foreign: None,
                    vat,
                },
            ],
        },
    )
    .await
    .expect("écriture")
    .entry
    .id
}

async fn rapports(pool: &MySqlPool, seed: &SeededCompany) -> (JournalReport, GeneralLedger) {
    let (from, to) = (ymd(2026, 1, 1), ymd(2026, 12, 31));
    let journal = generate_journal_report(
        pool,
        seed.company_id,
        &ReportPeriod {
            fiscal_year_id: seed.fiscal_year_id,
            start_date: from,
            end_date: to,
        },
        None,
        true,
    )
    .await
    .expect("journal");
    let ledger = generate_general_ledger(
        pool,
        seed.company_id,
        &LedgerPeriod::new(from, to).unwrap(),
        &LedgerOptions {
            account_ids: None,
            include_zero: false,
            offset: 0,
            limit: None,
            focus_entry_id: None,
            with_documents: true,
        },
    )
    .await
    .expect("grand livre");
    (journal, ledger)
}

fn cles(v: &serde_json::Value) -> Vec<String> {
    let mut c: Vec<String> = v.as_object().expect("objet").keys().cloned().collect();
    c.sort();
    c
}

/// Les lignes JSON du journal : `(entryId, ligne)`.
fn lignes_journal(journal: &JournalReport) -> Vec<(i64, serde_json::Value)> {
    let json = serde_json::to_value(journal).unwrap();
    json["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap().clone())
        .flat_map(|e| {
            let id = e["entryId"].as_i64().unwrap();
            e["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| (id, l.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Les lignes JSON du grand livre : `(numéro du compte, ligne)`.
fn lignes_grand_livre(ledger: &GeneralLedger) -> Vec<(String, serde_json::Value)> {
    let json = serde_json::to_value(ledger).unwrap();
    json["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| {
            let numero = s["accountNumber"].as_str().unwrap_or_default().to_string();
            s["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| (numero.clone(), l.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

const CLES_JOURNAL_AVANT: [&str; 6] = [
    "accountId",
    "accountName",
    "accountNumber",
    "credit",
    "debit",
    "lineOrder",
];

const CLES_GRAND_LIVRE_AVANT: [&str; 13] = [
    "counterpart",
    "credit",
    "debit",
    "description",
    "entryDate",
    "entryId",
    "entryNumber",
    "fiscalYearId",
    "fiscalYearName",
    "journal",
    "letteringCode",
    "lineId",
    "runningBalance",
];

fn avec_vat_code(avant: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = avant.iter().map(|s| s.to_string()).collect();
    v.push("vatCode".into());
    v.sort();
    v
}

/// AC-2 — une ligne codée porte `vatCode` au journal et au grand livre ; une
/// ligne sans code sérialise les clés d'avant (test d'égalité) ; CSV et PDF
/// identiques avec ou sans le champ.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_le_code_de_la_ligne_au_journal_et_au_grand_livre(pool: MySqlPool) {
    let seed = seed_accounting_company(&pool).await.expect("seed");
    let code_id = code_tva(&pool, seed.company_id, "V81").await;
    let codee = ecriture(
        &pool,
        &seed,
        ymd(2026, 3, 1),
        "Vente CODEE-81",
        Some(LineVat {
            code_id,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
            activity_id: None,
        }),
    )
    .await;
    let sans = ecriture(&pool, &seed, ymd(2026, 3, 2), "Vente SANS-81", None).await;
    let (journal, ledger) = rapports(&pool, &seed).await;

    // Journal : la ligne de 3000 de l'écriture codée porte le code ; toutes les
    // autres sont celles d'avant.
    let mut vues = 0;
    for (entry_id, l) in lignes_journal(&journal) {
        if entry_id == codee && l["accountNumber"] == "3000" {
            assert_eq!(l["vatCode"], "V81");
            assert_eq!(cles(&l), avec_vat_code(&CLES_JOURNAL_AVANT));
            vues += 1;
        } else {
            assert!(entry_id == codee || entry_id == sans);
            assert_eq!(
                cles(&l),
                CLES_JOURNAL_AVANT,
                "ligne sans code : JSON d'avant"
            );
        }
    }
    assert_eq!(vues, 1, "une ligne codée au journal");

    // Grand livre : la section 3000 porte le code sur la ligne de l'écriture codée.
    let mut vues = 0;
    for (numero, l) in lignes_grand_livre(&ledger) {
        if l["entryId"] == codee && numero == "3000" {
            assert_eq!(l["vatCode"], "V81");
            assert_eq!(cles(&l), avec_vat_code(&CLES_GRAND_LIVRE_AVANT));
            vues += 1;
        } else {
            assert_eq!(
                cles(&l),
                CLES_GRAND_LIVRE_AVANT,
                "ligne sans code : JSON d'avant"
            );
        }
    }
    assert_eq!(vues, 1, "une ligne codée au grand livre");

    // Exports : le même rapport, champ retiré partout — CSV et PDF égaux.
    let sans_code_journal = {
        let mut j = journal.clone();
        for line in j
            .journals
            .iter_mut()
            .flat_map(|s| s.entries.iter_mut())
            .flat_map(|e| e.lines.iter_mut())
        {
            line.vat_code = None;
        }
        j
    };
    let sans_code_ledger = {
        let mut g = ledger.clone();
        for line in g.sections.iter_mut().flat_map(|s| s.lines.iter_mut()) {
            line.vat_code = None;
        }
        g
    };
    let csv_j = |j: &JournalReport| {
        let mut out = Vec::new();
        render_journal_report_csv(j, &mut out).unwrap();
        out
    };
    let csv_g = |g: &GeneralLedger| {
        let mut out = Vec::new();
        render_general_ledger_csv(g, &mut out).unwrap();
        out
    };
    assert_eq!(csv_j(&journal), csv_j(&sans_code_journal));
    assert_eq!(csv_g(&ledger), csv_g(&sans_code_ledger));
    let ctx_pdf = PdfContext::fr_ch_default("CI Test Company");
    let texte = |pdf: Vec<u8>| texte_pdf::lignes(&pdf);
    let pj = texte(render_journal_report_pdf(&journal, &ctx_pdf).unwrap());
    assert!(pj.iter().any(|l| l.contains("CODEE-81")));
    assert!(
        !pj.iter().any(|l| l.contains("V81")),
        "le PDF du journal ne porte pas le code"
    );
    assert_eq!(
        pj,
        texte(render_journal_report_pdf(&sans_code_journal, &ctx_pdf).unwrap())
    );
    let pg = texte(render_general_ledger_pdf(&ledger, &ctx_pdf).unwrap());
    assert!(pg.iter().any(|l| l.contains("CODEE-81")));
    assert_eq!(
        pg,
        texte(render_general_ledger_pdf(&sans_code_ledger, &ctx_pdf).unwrap())
    );
}

/// AC-2 — prédicat de société dans la jointure : une ligne dont `vat_code_id`
/// désigne un code d'une autre société (posé en SQL direct, `vat_role` et
/// `vat_group` avec lui : `chk_jel_vat_all_or_none`) ne porte pas de `vatCode`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_un_code_d_une_autre_societe_ne_se_lit_jamais(pool: MySqlPool) {
    let seed = seed_accounting_company(&pool).await.expect("seed");
    let b = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue B 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .expect("société B")
    .last_insert_id() as i64;
    let etranger = code_tva(&pool, b, "ETR81").await;
    let entry = ecriture(&pool, &seed, ymd(2026, 4, 1), "Vente ETR-81", None).await;
    let n = sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'base', vat_group = 1 \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(etranger)
    .bind(entry)
    .bind(seed.accounts["3000"])
    .execute(&pool)
    .await
    .expect("ligne au code étranger")
    .rows_affected();
    assert_eq!(n, 1, "la ligne est bien posée sur le code étranger");

    let (journal, ledger) = rapports(&pool, &seed).await;
    let lj = lignes_journal(&journal);
    assert_eq!(lj.len(), 2);
    for (_, l) in &lj {
        assert!(l.get("vatCode").is_none(), "journal : {l}");
    }
    let lg = lignes_grand_livre(&ledger);
    assert_eq!(lg.len(), 2, "cardinalité inchangée par la jointure");
    for (_, l) in &lg {
        assert!(l.get("vatCode").is_none(), "grand livre : {l}");
    }
}
