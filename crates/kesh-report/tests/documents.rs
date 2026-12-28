//! Story 55-3a (#1607) — les justificatifs d'une écriture : la définition
//! commune des neuf rattachements (`kesh_report::documents` ; le sixième, les
//! pièces du dépôt d'un décompte de TVA, Story tva4b-2 ; le septième, les
//! pièces jointes à l'écriture, Story 41-4b ; les huitième et neuvième, la pièce
//! d'une transition de TVA), le booléen
//! `hasDocuments` du journal et du grand livre, et le contrat additif.
//!
//! Les données sont **posées en SQL direct** quand le cas est un négatif que
//! l'application n'écrit pas (avoir brouillon portant une écriture, document
//! écarté, ligne d'une société qui pointe l'écriture d'une autre) : le schéma
//! les admet (aucune contrainte ne les refuse, relevé au T0), et chaque filtre
//! n'est éprouvé que par une ligne qu'il est seul à écarter.
//!
//! Les tests appellent `entries_with_documents` et `documents_of_entry`
//! **directement** (AC-4), ici et non dans un `mod tests` de `src/` (AC-5 :
//! `src/` ne porte que la définition et les deux appels des rapports).
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::{Journal, NewJournalEntry, NewJournalEntryLine};
use kesh_db::repositories::journal_entries;
use kesh_db::repositories::journal_entry_documents::{self, NewJournalEntryDocument};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_report::documents::{
    EntryDocument, EntryDocumentKind, PdfStatus, documents_of_entry, entries_with_documents,
};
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

const DEBUT: (i32, u32, u32) = (2026, 1, 1);
const FIN: (i32, u32, u32) = (2026, 12, 31);

/// La société A (seedée), son contact, et la société B posée en SQL avec le
/// sien.
struct Ctx {
    a: SeededCompany,
    contact_a: i64,
    b: i64,
    contact_b: i64,
    /// Compteur des numéros et des empreintes (uniques par société).
    seq: std::cell::Cell<u32>,
}

impl Ctx {
    fn suivant(&self) -> u32 {
        let n = self.seq.get() + 1;
        self.seq.set(n);
        n
    }
    fn compte(&self, code: &str) -> i64 {
        self.a.accounts[code]
    }
}

async fn contact(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    sqlx::query("INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Entreprise', ?)")
        .bind(company_id)
        .bind(nom)
        .execute(pool)
        .await
        .expect("contact")
        .last_insert_id() as i64
}

async fn poser(pool: &MySqlPool) -> Ctx {
    let a = seed_accounting_company(pool).await.expect("seed");
    let contact_a = contact(pool, a.company_id, "Client A").await;
    let b = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue B 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .expect("société B")
    .last_insert_id() as i64;
    let contact_b = contact(pool, b, "Client B").await;
    Ctx {
        a,
        contact_a,
        b,
        contact_b,
        seq: Default::default(),
    }
}

/// Une écriture équilibrée de la société A, au débit de 1100 et au crédit de
/// 3000 : deux sections du grand livre.
async fn ecriture(pool: &MySqlPool, ctx: &Ctx, date: NaiveDate, libelle: &str) -> i64 {
    journal_entries::create(
        pool,
        ctx.a.fiscal_year_id,
        Acteur::utilisateur(ctx.a.admin_user_id),
        NewJournalEntry {
            company_id: ctx.a.company_id,
            entry_date: date,
            journal: Journal::Ventes,
            description: libelle.into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: ctx.compte("1100"),
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: ctx.compte("3000"),
                    debit: dec!(0),
                    credit: dec!(10),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .expect("écriture")
    .entry
    .id
}

/// Facture client posée en SQL : `status`, écriture, figée ou non.
async fn facture(
    pool: &MySqlPool,
    ctx: &Ctx,
    company_id: i64,
    contact_id: i64,
    status: &str,
    je: Option<i64>,
    figee: bool,
) -> i64 {
    let n = ctx.suivant();
    let (chemin, empreinte, langue) = if figee {
        (
            Some(format!("invoices/f-{n}.pdf")),
            Some(format!("{n:064}")),
            Some("FR"),
        )
    } else {
        (None, None, None)
    };
    sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, \
             journal_entry_id, pdf_storage_path, pdf_sha256, pdf_frozen_at, pdf_language) \
         VALUES (?, ?, ?, ?, '2026-03-01', ?, ?, ?, IF(? IS NULL, NULL, NOW(3)), ?)",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(format!("F-{n}"))
    .bind(status)
    .bind(je)
    .bind(&chemin)
    .bind(&empreinte)
    .bind(&chemin)
    .bind(langue)
    .execute(pool)
    .await
    .expect("facture")
    .last_insert_id() as i64
}

/// Règlement d'une facture (`internal_account` ou `write_off`).
async fn reglement(
    pool: &MySqlPool,
    ctx: &Ctx,
    company_id: i64,
    invoice_id: i64,
    je: i64,
    genre: &str,
) -> i64 {
    let (nature, tva) = if genre == "write_off" {
        (Some("discount"), Some("[]"))
    } else {
        (None, None)
    };
    // `bank_transfer` vise un compte bancaire, les deux autres un compte du
    // plan (`chk_invoice_settlements_counterparty`).
    let (banque, compte) = if genre == "bank_transfer" {
        let banque = sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, iban) \
             VALUES (?, 'Banque', 'CH9300762011623852957')",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .expect("compte bancaire")
        .last_insert_id() as i64;
        (Some(banque), None)
    } else {
        (None, Some(ctx.compte("1000")))
    };
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
             settled_on, settlement_type, settlement_bank_account_id, settlement_account_id, \
             write_off_nature, write_off_vat) \
         VALUES (?, ?, ?, 1, '2026-03-10', ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(je)
    .bind(genre)
    .bind(banque)
    .bind(compte)
    .bind(nature)
    .bind(tva)
    .execute(pool)
    .await
    .expect("règlement")
    .last_insert_id() as i64
}

/// Avoir posé en SQL (sur une facture qui lui est propre : un avoir par
/// facture).
async fn avoir(
    pool: &MySqlPool,
    ctx: &Ctx,
    company_id: i64,
    contact_id: i64,
    status: &str,
    je: i64,
) -> i64 {
    let facture_id = facture(pool, ctx, company_id, contact_id, "draft", None, false).await;
    let n = ctx.suivant();
    sqlx::query(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, \
             status, date, journal_entry_id) VALUES (?, ?, ?, ?, ?, '2026-03-05', ?)",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(facture_id)
    .bind(format!("AV-{n}"))
    .bind(status)
    .bind(je)
    .execute(pool)
    .await
    .expect("avoir")
    .last_insert_id() as i64
}

/// Facture fournisseur posée en SQL : achat `purchase`, règlement facultatif
/// (statut `paid`), sinon `status`.
async fn facture_fournisseur(
    pool: &MySqlPool,
    ctx: &Ctx,
    company_id: i64,
    contact_id: i64,
    status: &str,
    achat: i64,
    paiement: Option<i64>,
) -> i64 {
    let n = ctx.suivant();
    sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, supplier_invoice_number, \
             internal_number, status, invoice_date, purchase_journal_entry_id, \
             settlement_type, settlement_account_id, settlement_journal_entry_id, paid_at) \
         VALUES (?, ?, ?, ?, ?, '2026-02-01', ?, IF(? IS NULL, NULL, 'internal_account'), \
                 IF(? IS NULL, NULL, ?), ?, IF(? IS NULL, NULL, NOW(3)))",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(format!("EXT-{n}"))
    .bind(format!("FF-{n}"))
    .bind(status)
    .bind(achat)
    .bind(paiement)
    .bind(paiement)
    .bind(ctx.compte("1000"))
    .bind(paiement)
    .bind(paiement)
    .execute(pool)
    .await
    .expect("facture fournisseur")
    .last_insert_id() as i64
}

/// Document importé, rattaché à la facture fournisseur `si`.
async fn document(pool: &MySqlPool, ctx: &Ctx, company_id: i64, si: i64, status: &str) -> String {
    let n = ctx.suivant();
    let nom = format!("doc-{n}.pdf");
    sqlx::query(
        "INSERT INTO imported_supplier_invoices (company_id, status, supplier_invoice_id, \
             file_hash, storage_path, original_filename, mime_type, byte_size) \
         VALUES (?, ?, ?, ?, ?, ?, 'application/pdf', 1)",
    )
    .bind(company_id)
    .bind(status)
    .bind(si)
    .bind(format!("{n:064}"))
    .bind(format!("inbox/{nom}"))
    .bind(&nom)
    .execute(pool)
    .await
    .expect("document");
    nom
}

/// Les justificatifs d'une écriture, réduits à `(genre, id, état du PDF)`.
async fn liste(pool: &MySqlPool, company_id: i64, je: i64) -> Vec<EntryDocument> {
    documents_of_entry(pool, company_id, je)
        .await
        .expect("documents_of_entry")
}

/// Un justificatif réduit à ce que les cas comparent.
type Resume = (EntryDocumentKind, i64, Option<PdfStatus>);

fn genres(docs: &[EntryDocument]) -> Vec<Resume> {
    docs.iter().map(|d| (d.kind, d.id, d.pdf_status)).collect()
}

fn periode() -> (NaiveDate, NaiveDate) {
    (ymd(DEBUT.0, DEBUT.1, DEBUT.2), ymd(FIN.0, FIN.1, FIN.2))
}

/// Le journal et le grand livre de la société A sur l'année de test (les mêmes appels pour
/// AC-3 et AC-4).
async fn rapports(pool: &MySqlPool, ctx: &Ctx) -> (JournalReport, GeneralLedger) {
    let a = ctx.a.company_id;
    let (from, to) = periode();
    let journal = generate_journal_report(
        pool,
        a,
        &ReportPeriod {
            fiscal_year_id: ctx.a.fiscal_year_id,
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
        a,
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

async fn avec_justificatifs(pool: &MySqlPool, company_id: i64) -> std::collections::HashSet<i64> {
    let (from, to) = periode();
    entries_with_documents(pool, company_id, from, to)
        .await
        .expect("entries_with_documents")
}

/// Les cas de l'AC-3 et de l'AC-10 : une écriture chacun, la liste attendue,
/// puis la comparaison du booléen du journal et du grand livre à la liste,
/// sur tous les cas (même constructeur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_chaque_rattachement_rend_sa_liste_et_le_booleen_la_suit(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let c = ctx.contact_a;
    let jour = ymd(2026, 3, 1);
    let mut attendu: BTreeMap<&str, (i64, Vec<Resume>)> = BTreeMap::new();

    // Facture validée non figée : un justificatif, `notFrozen`.
    let e = ecriture(&pool, &ctx, jour, "validée non figée").await;
    let f = facture(&pool, &ctx, a, c, "validated", Some(e), false).await;
    attendu.insert(
        "validée non figée",
        (
            e,
            vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::NotFrozen))],
        ),
    );
    let f_reglee = f;

    // Facture validée figée : `frozen`.
    let e = ecriture(&pool, &ctx, jour, "validée figée").await;
    let f = facture(&pool, &ctx, a, c, "validated", Some(e), true).await;
    attendu.insert(
        "validée figée",
        (
            e,
            vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::Frozen))],
        ),
    );
    let f_figee = f;

    // Émise hors de Kesh (Story 115-3a) : sans PDF `missing`, avec lui `frozen`.
    for (cas, avec_pdf, etat) in [
        ("externe sans original", false, PdfStatus::Missing),
        ("externe avec original", true, PdfStatus::Frozen),
    ] {
        let e = ecriture(&pool, &ctx, jour, cas).await;
        let f = facture(&pool, &ctx, a, c, "validated", Some(e), avec_pdf).await;
        sqlx::query("UPDATE invoices SET pdf_origin = 'external' WHERE id = ?")
            .bind(f)
            .execute(&pool)
            .await
            .expect("origine");
        attendu.insert(cas, (e, vec![(EntryDocumentKind::Invoice, f, Some(etat))]));
    }

    // Validée non figée, envoyée (`emailed_at`) : `notFrozen` aussi (D12).
    let e = ecriture(&pool, &ctx, jour, "envoyée non figée").await;
    let f = facture(&pool, &ctx, a, c, "validated", Some(e), false).await;
    sqlx::query("UPDATE invoices SET emailed_at = NOW(6) WHERE id = ?")
        .bind(f)
        .execute(&pool)
        .await
        .unwrap();
    attendu.insert(
        "envoyée non figée",
        (
            e,
            vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::NotFrozen))],
        ),
    );

    // Facture annulée figée : un justificatif.
    let e = ecriture(&pool, &ctx, jour, "annulée figée").await;
    let f = facture(&pool, &ctx, a, c, "cancelled", Some(e), true).await;
    attendu.insert(
        "annulée figée",
        (
            e,
            vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::Frozen))],
        ),
    );

    // Facture annulée jamais figée : aucun.
    let e = ecriture(&pool, &ctx, jour, "annulée non figée").await;
    facture(&pool, &ctx, a, c, "cancelled", Some(e), false).await;
    attendu.insert("annulée non figée", (e, vec![]));

    // Règlement simple (virement) : la facture réglée.
    let e = ecriture(&pool, &ctx, jour, "règlement simple").await;
    reglement(&pool, &ctx, a, f_reglee, e, "bank_transfer").await;
    attendu.insert(
        "règlement simple",
        (
            e,
            vec![(
                EntryDocumentKind::Invoice,
                f_reglee,
                Some(PdfStatus::NotFrozen),
            )],
        ),
    );

    // Règlement par compte interne : la facture réglée.
    let e = ecriture(&pool, &ctx, jour, "règlement interne").await;
    reglement(&pool, &ctx, a, f_reglee, e, "internal_account").await;
    attendu.insert(
        "règlement interne",
        (
            e,
            vec![(
                EntryDocumentKind::Invoice,
                f_reglee,
                Some(PdfStatus::NotFrozen),
            )],
        ),
    );

    // Solde du reste : la facture.
    let e = ecriture(&pool, &ctx, jour, "solde du reste").await;
    reglement(&pool, &ctx, a, f_figee, e, "write_off").await;
    attendu.insert(
        "solde du reste",
        (
            e,
            vec![(EntryDocumentKind::Invoice, f_figee, Some(PdfStatus::Frozen))],
        ),
    );

    // Règlement client groupé de deux factures : deux, par identifiant.
    let e_ventes1 = ecriture(&pool, &ctx, jour, "vente groupée 1").await;
    let g1 = facture(&pool, &ctx, a, c, "validated", Some(e_ventes1), false).await;
    let e_ventes2 = ecriture(&pool, &ctx, jour, "vente groupée 2").await;
    let g2 = facture(&pool, &ctx, a, c, "validated", Some(e_ventes2), true).await;
    attendu.insert(
        "vente groupée 1",
        (
            e_ventes1,
            vec![(EntryDocumentKind::Invoice, g1, Some(PdfStatus::NotFrozen))],
        ),
    );
    attendu.insert(
        "vente groupée 2",
        (
            e_ventes2,
            vec![(EntryDocumentKind::Invoice, g2, Some(PdfStatus::Frozen))],
        ),
    );
    let e = ecriture(&pool, &ctx, jour, "règlement groupé").await;
    // Inséré dans l'ordre inverse : la liste trie par identifiant.
    reglement(&pool, &ctx, a, g2, e, "internal_account").await;
    reglement(&pool, &ctx, a, g1, e, "internal_account").await;
    attendu.insert(
        "règlement groupé",
        (
            e,
            vec![
                (EntryDocumentKind::Invoice, g1, Some(PdfStatus::NotFrozen)),
                (EntryDocumentKind::Invoice, g2, Some(PdfStatus::Frozen)),
            ],
        ),
    );

    // Avoir émis : un.
    let e = ecriture(&pool, &ctx, jour, "avoir émis").await;
    let av = avoir(&pool, &ctx, a, c, "issued", e).await;
    attendu.insert(
        "avoir émis",
        (e, vec![(EntryDocumentKind::CreditNote, av, None)]),
    );

    // Facture fournisseur à document : l'achat et le règlement.
    let achat = ecriture(&pool, &ctx, jour, "achat à document").await;
    let paiement = ecriture(&pool, &ctx, jour, "paiement à document").await;
    let si = facture_fournisseur(&pool, &ctx, a, c, "paid", achat, Some(paiement)).await;
    document(&pool, &ctx, a, si, "completed").await;
    attendu.insert(
        "achat à document",
        (achat, vec![(EntryDocumentKind::SupplierDocument, si, None)]),
    );
    attendu.insert(
        "paiement à document",
        (
            paiement,
            vec![(EntryDocumentKind::SupplierDocument, si, None)],
        ),
    );

    // Règlement fournisseur groupé de deux factures à document : deux.
    let paiement_groupe = ecriture(&pool, &ctx, jour, "paiement groupé").await;
    let mut groupe = Vec::new();
    for i in 0..2 {
        let achat = ecriture(&pool, &ctx, jour, &format!("achat groupé {i}")).await;
        let si = facture_fournisseur(&pool, &ctx, a, c, "paid", achat, Some(paiement_groupe)).await;
        document(&pool, &ctx, a, si, "completed").await;
        groupe.push(si);
        attendu.insert(
            if i == 0 {
                "achat groupé 0"
            } else {
                "achat groupé 1"
            },
            (achat, vec![(EntryDocumentKind::SupplierDocument, si, None)]),
        );
    }
    attendu.insert(
        "paiement groupé",
        (
            paiement_groupe,
            groupe
                .iter()
                .map(|si| (EntryDocumentKind::SupplierDocument, *si, None))
                .collect(),
        ),
    );

    // Facture fournisseur sans document : aucun.
    let e = ecriture(&pool, &ctx, jour, "achat sans document").await;
    facture_fournisseur(&pool, &ctx, a, c, "open", e, None).await;
    attendu.insert("achat sans document", (e, vec![]));

    // Facture fournisseur annulée, écriture d'achat : le document.
    let e = ecriture(&pool, &ctx, jour, "achat annulé").await;
    let si = facture_fournisseur(&pool, &ctx, a, c, "cancelled", e, None).await;
    document(&pool, &ctx, a, si, "completed").await;
    attendu.insert(
        "achat annulé",
        (e, vec![(EntryDocumentKind::SupplierDocument, si, None)]),
    );

    // Une écriture sans rien.
    let e = ecriture(&pool, &ctx, jour, "sans rien").await;
    attendu.insert("sans rien", (e, vec![]));

    for (cas, (e, docs)) in &attendu {
        assert_eq!(&genres(&liste(&pool, a, *e).await), docs, "cas « {cas} »");
    }

    // Le document fournisseur porte son nom de fichier et son numéro interne ;
    // la facture et l'avoir leur numéro, sans nom de fichier.
    let docs = liste(&pool, a, attendu["achat à document"].0).await;
    assert!(
        docs[0]
            .file_name
            .as_deref()
            .is_some_and(|n| n.starts_with("doc-"))
    );
    assert!(
        docs[0]
            .number
            .as_deref()
            .is_some_and(|n| n.starts_with("FF-"))
    );
    let docs = liste(&pool, a, attendu["avoir émis"].0).await;
    assert!(
        docs[0]
            .number
            .as_deref()
            .is_some_and(|n| n.starts_with("AV-"))
    );
    assert_eq!(docs[0].file_name, None);

    // Le booléen du journal et du grand livre est vrai SI ET SEULEMENT SI la
    // liste est non vide, sur tous les cas.
    let ensemble = avec_justificatifs(&pool, a).await;
    let (journal, ledger) = rapports(&pool, &ctx).await;
    let mut vus_journal = 0;
    for row in journal.journals.iter().flat_map(|j| &j.entries) {
        let attendu = !liste(&pool, a, row.entry_id).await.is_empty();
        assert_eq!(
            row.has_documents, attendu,
            "journal, écriture {}",
            row.entry_id
        );
        assert_eq!(ensemble.contains(&row.entry_id), attendu);
        vus_journal += 1;
    }
    assert_eq!(
        vus_journal,
        attendu.len(),
        "toutes les écritures au journal"
    );
    // Chaque écriture a une ligne au débit de 1100 et une au crédit de 3000 :
    // elle se lit dans deux sections, et chacune porte le booléen.
    let mut sections_par_ecriture: BTreeMap<i64, usize> = BTreeMap::new();
    for line in ledger.sections.iter().flat_map(|s| &s.lines) {
        let attendu = !liste(&pool, a, line.entry_id).await.is_empty();
        assert_eq!(
            line.has_documents, attendu,
            "grand livre, écriture {}",
            line.entry_id
        );
        *sections_par_ecriture.entry(line.entry_id).or_default() += 1;
    }
    assert_eq!(sections_par_ecriture.len(), attendu.len());
    assert!(sections_par_ecriture.values().all(|n| *n == 2));
    assert!(
        journal
            .journals
            .iter()
            .flat_map(|j| &j.entries)
            .any(|r| r.has_documents)
            && journal
                .journals
                .iter()
                .flat_map(|j| &j.entries)
                .any(|r| !r.has_documents),
        "les deux valeurs sont exercées"
    );
}

/// AC-4 — chaque filtre, éprouvé par une ligne qu'il est seul à écarter ;
/// appels directs, société A puis B.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_les_filtres_ecartent_ce_que_le_schema_admet(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let (a, b) = (ctx.a.company_id, ctx.b);
    let (ca, cb) = (ctx.contact_a, ctx.contact_b);
    let jour = ymd(2026, 4, 1);
    let mut negatifs: Vec<(&str, i64)> = Vec::new();

    // Statuts : avoir brouillon portant une écriture ; facture brouillon
    // portant une écriture ; document écarté d'une facture fournisseur qui
    // porte l'achat.
    let e = ecriture(&pool, &ctx, jour, "avoir brouillon").await;
    avoir(&pool, &ctx, a, ca, "draft", e).await;
    negatifs.push(("cn.status", e));
    let e = ecriture(&pool, &ctx, jour, "facture brouillon").await;
    facture(&pool, &ctx, a, ca, "draft", Some(e), false).await;
    negatifs.push(("i.status (vente)", e));
    let e = ecriture(&pool, &ctx, jour, "règlement d'une facture brouillon").await;
    let brouillon = facture(&pool, &ctx, a, ca, "draft", None, false).await;
    reglement(&pool, &ctx, a, brouillon, e, "internal_account").await;
    negatifs.push(("i.status (règlement)", e));
    let e = ecriture(&pool, &ctx, jour, "document écarté").await;
    let si = facture_fournisseur(&pool, &ctx, a, ca, "open", e, None).await;
    document(&pool, &ctx, a, si, "discarded").await;
    negatifs.push(("isi.status (achat)", e));
    let achat = ecriture(&pool, &ctx, jour, "achat d'un document écarté").await;
    let e = ecriture(&pool, &ctx, jour, "paiement d'un document écarté").await;
    let si = facture_fournisseur(&pool, &ctx, a, ca, "paid", achat, Some(e)).await;
    document(&pool, &ctx, a, si, "to_complete").await;
    negatifs.push(("isi.status (règlement)", e));
    negatifs.push(("isi.status (achat, à compléter)", achat));

    // Sociétés, par branche : une ligne de B qui pointe une écriture de A.
    let e = ecriture(&pool, &ctx, jour, "facture de B").await;
    facture(&pool, &ctx, b, cb, "validated", Some(e), true).await;
    negatifs.push(("i.company_id (vente)", e));
    let e = ecriture(&pool, &ctx, jour, "règlement de B d'une facture de A").await;
    // `validated` exige une écriture (`chk_invoices_validated_has_je`) : la
    // facture de A porte la sienne.
    let e_fa = ecriture(&pool, &ctx, jour, "vente de A").await;
    let fa = facture(&pool, &ctx, a, ca, "validated", Some(e_fa), false).await;
    reglement(&pool, &ctx, b, fa, e, "internal_account").await;
    negatifs.push(("s.company_id", e));
    let e = ecriture(&pool, &ctx, jour, "règlement de A d'une facture de B").await;
    let e_fb = ecriture(&pool, &ctx, jour, "écriture de la facture de B").await;
    let fb = facture(&pool, &ctx, b, cb, "validated", Some(e_fb), true).await;
    reglement(&pool, &ctx, a, fb, e, "internal_account").await;
    negatifs.push(("i.company_id (règlement)", e));
    negatifs.push(("i.company_id (vente, bis)", e_fb));
    let e = ecriture(&pool, &ctx, jour, "avoir de B").await;
    avoir(&pool, &ctx, b, cb, "issued", e).await;
    negatifs.push(("cn.company_id", e));
    let e = ecriture(&pool, &ctx, jour, "facture fournisseur de B, document de A").await;
    let si_b = facture_fournisseur(&pool, &ctx, b, cb, "open", e, None).await;
    document(&pool, &ctx, a, si_b, "completed").await;
    negatifs.push(("si.company_id (achat)", e));
    let achat = ecriture(&pool, &ctx, jour, "achat de A").await;
    let e = ecriture(&pool, &ctx, jour, "paiement de B").await;
    let si_b = facture_fournisseur(&pool, &ctx, b, cb, "paid", achat, Some(e)).await;
    document(&pool, &ctx, a, si_b, "completed").await;
    negatifs.push(("si.company_id (achat, bis)", achat));
    negatifs.push(("si.company_id (règlement)", e));
    let e = ecriture(&pool, &ctx, jour, "document de B, facture fournisseur de A").await;
    let si_a = facture_fournisseur(&pool, &ctx, a, ca, "open", e, None).await;
    document(&pool, &ctx, b, si_a, "completed").await;
    negatifs.push(("isi.company_id", e));

    let ensemble = avec_justificatifs(&pool, a).await;
    for (filtre, e) in &negatifs {
        assert!(
            liste(&pool, a, *e).await.is_empty(),
            "filtre {filtre} : l'écriture {e} ne doit rien rendre"
        );
        assert!(
            !ensemble.contains(e),
            "filtre {filtre} : écriture {e} au journal"
        );
    }
    // Contrôle positif : la vente de A est bien vue (le montage n'est pas vide).
    assert!(ensemble.contains(&e_fa));
    assert_eq!(liste(&pool, a, e_fa).await.len(), 1);

    // Story 94-6 (#1737) — les mêmes négatifs lus par les rapports eux-mêmes, `has_documents`
    // affirmé **faux** de façon indépendante (non dérivé de `liste`, qui peut se tromper avec
    // le rapport). Montage : chaque écriture négative se retrouve au journal et au grand
    // livre ; la vente de A en est le contrôle positif (`true` aux deux).
    let (journal, ledger) = rapports(&pool, &ctx).await;
    let lignes_du_journal: Vec<_> = journal.journals.iter().flat_map(|j| &j.entries).collect();
    let lignes_du_livre: Vec<_> = ledger.sections.iter().flat_map(|s| &s.lines).collect();
    for (filtre, e) in &negatifs {
        let au_journal: Vec<_> = lignes_du_journal
            .iter()
            .filter(|r| r.entry_id == *e)
            .collect();
        assert_eq!(
            au_journal.len(),
            1,
            "montage : filtre {filtre}, l'écriture {e} se lit au journal"
        );
        assert!(
            !au_journal[0].has_documents,
            "journal, filtre {filtre} : l'écriture {e} n'a aucun justificatif"
        );
        let au_livre: Vec<_> = lignes_du_livre
            .iter()
            .filter(|l| l.entry_id == *e)
            .collect();
        assert!(
            !au_livre.is_empty(),
            "montage : filtre {filtre}, l'écriture {e} se lit au grand livre"
        );
        assert!(
            au_livre.iter().all(|l| !l.has_documents),
            "grand livre, filtre {filtre} : l'écriture {e} n'a aucun justificatif"
        );
    }
    assert!(
        lignes_du_journal
            .iter()
            .any(|r| r.entry_id == e_fa && r.has_documents),
        "contrôle positif : la vente de A a un justificatif au journal"
    );
    assert!(
        lignes_du_livre
            .iter()
            .filter(|l| l.entry_id == e_fa)
            .all(|l| l.has_documents)
            && lignes_du_livre.iter().any(|l| l.entry_id == e_fa),
        "contrôle positif : la vente de A a un justificatif au grand livre"
    );

    // `je.company_id` : la société B ne voit aucune écriture de A, même celles
    // qui portent une ligne de B.
    assert!(avec_justificatifs(&pool, b).await.is_empty());
    assert!(liste(&pool, b, e_fa).await.is_empty());
}

/// AC-5 — la période borne la lecture : une écriture hors période n'est pas
/// lue ; le règlement annulé (supprimé) ne rattache plus rien
/// (non-régression).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac5_hors_periode_et_reglement_supprime(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let dans = ecriture(&pool, &ctx, ymd(2026, 12, 31), "dernier jour").await;
    facture(
        &pool,
        &ctx,
        a,
        ctx.contact_a,
        "validated",
        Some(dans),
        false,
    )
    .await;
    let hors = ecriture(&pool, &ctx, ymd(2027, 1, 1), "lendemain").await;
    facture(
        &pool,
        &ctx,
        a,
        ctx.contact_a,
        "validated",
        Some(hors),
        false,
    )
    .await;
    let avant = ecriture(&pool, &ctx, ymd(2025, 12, 31), "veille").await;
    facture(
        &pool,
        &ctx,
        a,
        ctx.contact_a,
        "validated",
        Some(avant),
        false,
    )
    .await;

    let ensemble = avec_justificatifs(&pool, a).await;
    assert!(ensemble.contains(&dans));
    assert!(!ensemble.contains(&hors));
    assert!(!ensemble.contains(&avant));
    // La liste d'une écriture ne dépend d'aucune période.
    assert_eq!(liste(&pool, a, hors).await.len(), 1);

    let reg = ecriture(&pool, &ctx, ymd(2026, 6, 1), "règlement annulé").await;
    let f = facture(&pool, &ctx, a, ctx.contact_a, "validated", Some(dans), true).await;
    let s = reglement(&pool, &ctx, a, f, reg, "internal_account").await;
    assert_eq!(liste(&pool, a, reg).await.len(), 1);
    sqlx::query("DELETE FROM invoice_settlements WHERE id = ?")
        .bind(s)
        .execute(&pool)
        .await
        .unwrap();
    assert!(liste(&pool, a, reg).await.is_empty());
    assert!(!avec_justificatifs(&pool, a).await.contains(&reg));
}

/// AC-3 — dédoublonnage : une facture rattachée deux fois à la même écriture
/// (par la vente et par un règlement, ce que rien au schéma n'interdit) ne
/// sort qu'une fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_une_facture_ne_sort_qu_une_fois(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 5, 1), "vente et règlement").await;
    let f = facture(&pool, &ctx, a, ctx.contact_a, "validated", Some(e), false).await;
    reglement(&pool, &ctx, a, f, e, "internal_account").await;
    assert_eq!(
        genres(&liste(&pool, a, e).await),
        vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::NotFrozen))]
    );
}

// ============================================================
// AC-6 — contrat additif : JSON et exports
// ============================================================

fn cles(v: &serde_json::Value) -> Vec<String> {
    let mut c: Vec<String> = v.as_object().expect("objet").keys().cloned().collect();
    c.sort();
    c
}

/// AC-6 — une écriture sans justificatif sérialise exactement les clés d'avant
/// la 55-3a ; avec, `hasDocuments: true` s'y ajoute et rien d'autre. Les
/// exports CSV (chaînes égales) et PDF (texte extrait égal, qui contient le
/// numéro de l'écriture) du journal et du grand livre ne changent pas selon
/// `has_documents`. Garde de non-régression : le champ n'est lu par aucun
/// rendu, elle ne rougit qu'à une régression.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_le_champ_est_additif_et_les_exports_l_ignorent(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let avec = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Vente JUSTIF-55").await;
    facture(&pool, &ctx, a, ctx.contact_a, "validated", Some(avec), true).await;
    let sans = ecriture(&pool, &ctx, ymd(2026, 3, 2), "Vente SANS-55").await;
    let (from, to) = periode();

    let journal = generate_journal_report(
        &pool,
        a,
        &ReportPeriod {
            fiscal_year_id: ctx.a.fiscal_year_id,
            start_date: from,
            end_date: to,
        },
        None,
        true,
    )
    .await
    .unwrap();
    let ledger = generate_general_ledger(
        &pool,
        a,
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
    .unwrap();

    // JSON, journal.
    let json = serde_json::to_value(&journal).unwrap();
    let rows: Vec<&serde_json::Value> = json["journals"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|j| j["entries"].as_array().unwrap())
        .collect();
    let row = |id: i64| *rows.iter().find(|r| r["entryId"] == id).unwrap();
    let avant = [
        "description",
        "entryDate",
        "entryId",
        "entryNumber",
        "lines",
    ];
    assert_eq!(
        cles(row(sans)),
        avant,
        "écriture sans justificatif : JSON d'avant"
    );
    let mut avec_cle: Vec<&str> = avant.to_vec();
    avec_cle.push("hasDocuments");
    avec_cle.sort();
    assert_eq!(cles(row(avec)), avec_cle);
    assert_eq!(row(avec)["hasDocuments"], true);

    // JSON, grand livre.
    let json = serde_json::to_value(&ledger).unwrap();
    let lignes: Vec<&serde_json::Value> = json["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["lines"].as_array().unwrap())
        .collect();
    let avant = [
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
    for l in &lignes {
        if l["entryId"] == sans {
            assert_eq!(cles(l), avant, "ligne sans justificatif : JSON d'avant");
        } else {
            let mut attendu: Vec<&str> = avant.to_vec();
            attendu.push("hasDocuments");
            attendu.sort();
            assert_eq!(cles(l), attendu);
        }
    }

    // Exports : le même rapport, champ basculé partout.
    let bascule_journal = |valeur: bool| {
        let mut j = journal.clone();
        for row in j.journals.iter_mut().flat_map(|s| s.entries.iter_mut()) {
            row.has_documents = valeur;
        }
        j
    };
    let bascule_ledger = |valeur: bool| {
        let mut g = ledger.clone();
        for line in g.sections.iter_mut().flat_map(|s| s.lines.iter_mut()) {
            line.has_documents = valeur;
        }
        g
    };
    let numero = journal
        .journals
        .iter()
        .flat_map(|s| &s.entries)
        .next()
        .unwrap()
        .entry_number;
    let ctx_pdf = PdfContext::fr_ch_default("CI Test Company");

    let csv_journal = |j: &JournalReport| {
        let mut out = Vec::new();
        render_journal_report_csv(j, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    };
    let csv_ledger = |g: &GeneralLedger| {
        let mut out = Vec::new();
        render_general_ledger_csv(g, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(
        csv_journal(&bascule_journal(true)),
        csv_journal(&bascule_journal(false))
    );
    assert_eq!(
        csv_ledger(&bascule_ledger(true)),
        csv_ledger(&bascule_ledger(false))
    );

    let texte = |pdf: Vec<u8>| texte_pdf::lignes(&pdf);
    let pj_vrai = texte(render_journal_report_pdf(&bascule_journal(true), &ctx_pdf).unwrap());
    let pj_faux = texte(render_journal_report_pdf(&bascule_journal(false), &ctx_pdf).unwrap());
    assert!(
        pj_vrai.iter().any(|l| l.contains("JUSTIF-55")),
        "le texte extrait contient une écriture connue (n° {numero}) : {pj_vrai:?}"
    );
    assert_eq!(pj_vrai, pj_faux);
    let pl_vrai = texte(render_general_ledger_pdf(&bascule_ledger(true), &ctx_pdf).unwrap());
    let pl_faux = texte(render_general_ledger_pdf(&bascule_ledger(false), &ctx_pdf).unwrap());
    assert!(pl_vrai.iter().any(|l| l.contains("JUSTIF-55")));
    assert_eq!(pl_vrai, pl_faux);
}

// ============================================================
// Story tva4b-2 — les pièces du dépôt, justificatifs de l'écriture de décompte
// (cas 13 à 19 de la fiche)
// ============================================================

/// Un décompte de la période `period` de 2026, posé en SQL direct ; rend son
/// identifiant.
async fn decompte_tva(
    pool: &MySqlPool,
    ctx: &Ctx,
    company_id: i64,
    (period, kind, revision, status): (i16, &str, i32, &str),
    supersedes: Option<i64>,
    ecriture: Option<i64>,
) -> i64 {
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         filed_at, filed_by, supersedes_id, settlement_entry_id, created_by) \
         VALUES (?, 2026, ?, '2026-01-01', '2026-03-31', ?, ?, ?, 'effective', 'quarterly', \
         'agreed', '{}', FALSE, '2026-04-10 10:00:00', ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(period)
    .bind(kind)
    .bind(revision)
    .bind(status)
    .bind(ctx.a.admin_user_id)
    .bind(supersedes)
    .bind(ecriture)
    .bind(ctx.a.admin_user_id)
    .execute(pool)
    .await
    .expect("décompte")
    .last_insert_id() as i64
}

/// Une pièce du dépôt du décompte `vr`, posée en SQL direct ; rend son
/// identifiant.
async fn piece(pool: &MySqlPool, ctx: &Ctx, company_id: i64, vr: i64, kind: &str) -> i64 {
    let n = ctx.suivant();
    sqlx::query(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_by) \
         VALUES (?, ?, ?, ?, ?, 'application/pdf', 1, ?, ?)",
    )
    .bind(vr)
    .bind(company_id)
    .bind(kind)
    .bind(format!("{n:064x}.pdf"))
    .bind(format!("piece-{n}.pdf"))
    .bind(format!("{n:064x}"))
    .bind(ctx.a.admin_user_id)
    .execute(pool)
    .await
    .expect("pièce")
    .last_insert_id() as i64
}

/// Un justificatif réduit à ce que les cas 13 à 19 comparent.
type Piece = (EntryDocumentKind, i64, Option<i64>, Option<String>);

fn pieces(docs: &[EntryDocument]) -> Vec<Piece> {
    docs.iter()
        .map(|d| (d.kind, d.id, d.vat_return_id, d.document_kind.clone()))
        .collect()
}

/// Cas 13 et 14 (AC-7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_decompte_avec_pdf_et_xml(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    let vr = decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, Some(e)).await;
    let pdf = piece(&pool, &ctx, a, vr, "portal_pdf").await;
    let xml = piece(&pool, &ctx, a, vr, "xml_sent").await;
    let docs = liste(&pool, a, e).await;
    assert_eq!(
        pieces(&docs),
        vec![
            (
                EntryDocumentKind::VatReturnDocument,
                pdf,
                Some(vr),
                Some("portal_pdf".to_string())
            ),
            (
                EntryDocumentKind::VatReturnDocument,
                xml,
                Some(vr),
                Some("xml_sent".to_string())
            ),
        ]
    );
    assert_eq!(docs[0].number, None);
    assert_eq!(docs[0].pdf_status, None);
    assert!(docs[0].file_name.as_deref().unwrap().starts_with("piece-"));
    let v = serde_json::to_value(&docs[0]).unwrap();
    assert_eq!(v["kind"], "vatReturnDocument");
    assert_eq!(v["vatReturnId"], vr);
    assert_eq!(v["documentKind"], "portal_pdf");
    assert!(v["number"].is_null());
}

/// Cas 14 (AC-7) : sans pièce, liste vide et pas de `hasDocuments`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_decompte_sans_piece(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, Some(e)).await;
    assert!(liste(&pool, a, e).await.is_empty());
    assert!(!avec_justificatifs(&pool, a).await.contains(&e));
}

/// Cas 15 (AC-12, M6) : une pièce d'une autre société pointant le décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_d_une_autre_societe_non_rendue(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    let vr = decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, Some(e)).await;
    piece(&pool, &ctx, ctx.b, vr, "portal_pdf").await;
    assert!(liste(&pool, a, e).await.is_empty());
    assert!(!avec_justificatifs(&pool, a).await.contains(&e));
}

/// Cas 16 (AC-12, M6) : un décompte d'une autre société désignant l'écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn decompte_d_une_autre_societe_non_rendu(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    let vr = decompte_tva(
        &pool,
        &ctx,
        ctx.b,
        (1, "initial", 1, "filed"),
        None,
        Some(e),
    )
    .await;
    piece(&pool, &ctx, ctx.b, vr, "portal_pdf").await;
    assert!(liste(&pool, a, e).await.is_empty());
    assert!(!avec_justificatifs(&pool, a).await.contains(&e));
}

/// Cas 17 (C-2-6, M7, M9) : chaque version ne montre que ses pièces.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn version_remplacee_montre_ses_pieces_seulement(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e1 = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA v1").await;
    let e2 = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA v2").await;
    let v1 = decompte_tva(
        &pool,
        &ctx,
        a,
        (1, "initial", 1, "superseded"),
        None,
        Some(e1),
    )
    .await;
    let v2 = decompte_tva(
        &pool,
        &ctx,
        a,
        (1, "correction", 2, "filed"),
        Some(v1),
        Some(e2),
    )
    .await;
    let p1 = piece(&pool, &ctx, a, v1, "portal_pdf").await;
    let p2 = piece(&pool, &ctx, a, v2, "portal_pdf").await;
    assert_eq!(
        pieces(&liste(&pool, a, e1).await),
        vec![(
            EntryDocumentKind::VatReturnDocument,
            p1,
            Some(v1),
            Some("portal_pdf".into())
        )]
    );
    assert_eq!(
        pieces(&liste(&pool, a, e2).await),
        vec![(
            EntryDocumentKind::VatReturnDocument,
            p2,
            Some(v2),
            Some("portal_pdf".into())
        )]
    );
}

/// Cas 18 et 18 bis (AC-7, C-2-7) : une écriture ordinaire n'a aucune entrée de
/// ce genre ; une facture garde sa branche ; une écriture annulée et son
/// inverse n'ont pas de pièce.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_ordinaire_sans_entree_de_ce_genre(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let vente = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Vente").await;
    let f = facture(
        &pool,
        &ctx,
        a,
        ctx.contact_a,
        "validated",
        Some(vente),
        true,
    )
    .await;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    let vr = decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, Some(e)).await;
    let p = piece(&pool, &ctx, a, vr, "other").await;
    let ordinaire = ecriture(&pool, &ctx, ymd(2026, 3, 2), "Ordinaire").await;
    assert!(liste(&pool, a, ordinaire).await.is_empty());
    assert_eq!(
        genres(&liste(&pool, a, vente).await),
        vec![(EntryDocumentKind::Invoice, f, Some(PdfStatus::Frozen))]
    );
    assert_eq!(
        pieces(&liste(&pool, a, e).await),
        vec![(
            EntryDocumentKind::VatReturnDocument,
            p,
            Some(vr),
            Some("other".into())
        )]
    );
    // La facture ne porte pas les champs de la pièce.
    let v = serde_json::to_value(&liste(&pool, a, vente).await[0]).unwrap();
    assert!(v.get("vatReturnId").is_none() && v.get("documentKind").is_none());
}

/// Cas 18 bis (C-2-7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulee_et_inverse_sans_piece(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let annulee = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte TVA").await;
    let inverse = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Contre-passation").await;
    let vr = decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, None).await;
    piece(&pool, &ctx, a, vr, "portal_pdf").await;
    sqlx::query(
        "INSERT INTO vat_return_settlement_cancellations (company_id, vat_return_id, \
         journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by) \
         VALUES (?, ?, ?, ?, '2026-04-20 09:00:00', ?)",
    )
    .bind(a)
    .bind(vr)
    .bind(annulee)
    .bind(inverse)
    .bind(ctx.a.admin_user_id)
    .execute(&pool)
    .await
    .unwrap();
    assert!(liste(&pool, a, annulee).await.is_empty());
    assert!(liste(&pool, a, inverse).await.is_empty());
}

/// Cas 19 (M8) : `entries_with_documents` et les deux rapports suivent l'union.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn entries_with_documents_suit_l_union(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let avec = ecriture(&pool, &ctx, ymd(2026, 3, 31), "Décompte avec pièce").await;
    let vr = decompte_tva(&pool, &ctx, a, (1, "initial", 1, "filed"), None, Some(avec)).await;
    piece(&pool, &ctx, a, vr, "portal_pdf").await;
    let sans = ecriture(&pool, &ctx, ymd(2026, 6, 30), "Décompte sans pièce").await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         filed_at, filed_by, settlement_entry_id, created_by) \
         VALUES (?, 2026, 2, '2026-04-01', '2026-06-30', 'initial', 1, 'filed', 'effective', \
         'quarterly', 'agreed', '{}', FALSE, '2026-07-10 10:00:00', ?, ?, ?)",
    )
    .bind(a)
    .bind(ctx.a.admin_user_id)
    .bind(sans)
    .bind(ctx.a.admin_user_id)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let ensemble = avec_justificatifs(&pool, a).await;
    assert!(ensemble.contains(&avec));
    assert!(!ensemble.contains(&sans));
    let (journal, ledger) = rapports(&pool, &ctx).await;
    let au_journal: BTreeMap<i64, bool> = journal
        .journals
        .iter()
        .flat_map(|j| &j.entries)
        .map(|r| (r.entry_id, r.has_documents))
        .collect();
    assert_eq!(au_journal.get(&avec), Some(&true));
    assert_eq!(au_journal.get(&sans), Some(&false));
    for l in ledger.sections.iter().flat_map(|s| &s.lines) {
        if l.entry_id == avec {
            assert!(l.has_documents);
        } else if l.entry_id == sans {
            assert!(!l.has_documents);
        }
    }
}

// ============================================================
// Story 41-4b — les pièces jointes à l'écriture, septième rattachement
// ============================================================

/// Une pièce jointe à l'écriture `je`, au compte de la société `company_id` ;
/// rend `(id, nom d'origine)`.
async fn piece_jointe(pool: &MySqlPool, ctx: &Ctx, company_id: i64, je: i64) -> (i64, String) {
    let n = ctx.suivant();
    let empreinte = format!("{n:064x}");
    let chemin = format!("{empreinte}.docx");
    let nom = format!("contrat-{n}.docx");
    let mut tx = pool.begin().await.unwrap();
    let p = journal_entry_documents::insert_in_tx(
        &mut tx,
        &NewJournalEntryDocument {
            company_id,
            journal_entry_id: je,
            storage_path: &chemin,
            original_filename: &nom,
            size_bytes: 1,
            sha256: &empreinte,
            uploaded_at: ymd(2026, 3, 1).and_hms_opt(12, 0, 0).unwrap(),
            uploaded_by: ctx.a.admin_user_id,
        },
    )
    .await
    .expect("pièce jointe");
    tx.commit().await.unwrap();
    (p.id, nom)
}

/// Les pièces jointes sortent après les autres justificatifs, triées par `id`,
/// avec leur nom ; ni numéro, ni état de PDF, ni décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pieces_jointes_apres_les_autres_justificatifs(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Vente avec pièces").await;
    let (p1, n1) = piece_jointe(&pool, &ctx, a, e).await;
    let f = facture(&pool, &ctx, a, ctx.contact_a, "validated", Some(e), true).await;
    let (p2, n2) = piece_jointe(&pool, &ctx, a, e).await;
    let docs = liste(&pool, a, e).await;
    assert_eq!(
        genres(&docs),
        vec![
            (EntryDocumentKind::Invoice, f, Some(PdfStatus::Frozen)),
            (EntryDocumentKind::EntryDocument, p1, None),
            (EntryDocumentKind::EntryDocument, p2, None),
        ]
    );
    assert_eq!(docs[1].file_name.as_deref(), Some(n1.as_str()));
    assert_eq!(docs[2].file_name.as_deref(), Some(n2.as_str()));
    assert_eq!(
        serde_json::to_value(&docs[1]).unwrap(),
        serde_json::json!({
            "kind": "entryDocument", "id": p1, "number": null, "fileName": n1
        })
    );
}

/// Une pièce jointe est à elle seule un justificatif : liste, ensemble, journal
/// et grand livre ; l'écriture voisine sans pièce n'a rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_jointe_seule_marque_l_ecriture(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let avec = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Avec pièce").await;
    let sans = ecriture(&pool, &ctx, ymd(2026, 3, 2), "Sans pièce").await;
    let (p, _) = piece_jointe(&pool, &ctx, a, avec).await;
    assert_eq!(
        genres(&liste(&pool, a, avec).await),
        vec![(EntryDocumentKind::EntryDocument, p, None)]
    );
    assert!(liste(&pool, a, sans).await.is_empty());
    let ensemble = avec_justificatifs(&pool, a).await;
    assert!(ensemble.contains(&avec));
    assert!(!ensemble.contains(&sans));
    let (journal, ledger) = rapports(&pool, &ctx).await;
    let au_journal: BTreeMap<i64, bool> = journal
        .journals
        .iter()
        .flat_map(|j| &j.entries)
        .map(|r| (r.entry_id, r.has_documents))
        .collect();
    assert_eq!(au_journal.get(&avec), Some(&true));
    assert_eq!(au_journal.get(&sans), Some(&false));
    let au_livre: Vec<_> = ledger.sections.iter().flat_map(|s| &s.lines).collect();
    assert_eq!(au_livre.iter().filter(|l| l.entry_id == avec).count(), 2);
    for l in au_livre {
        assert_eq!(l.has_documents, l.entry_id == avec, "ligne {}", l.line_id);
    }
}

/// Une pièce à rattacher (son écriture a disparu) n'est le justificatif
/// d'aucune écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_a_rattacher_n_est_montree_nulle_part(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Écriture détachée").await;
    let (p, _) = piece_jointe(&pool, &ctx, a, e).await;
    sqlx::query("UPDATE journal_entry_documents SET journal_entry_id = NULL WHERE id = ?")
        .bind(p)
        .execute(&pool)
        .await
        .unwrap();
    assert!(liste(&pool, a, e).await.is_empty());
    assert!(avec_justificatifs(&pool, a).await.is_empty());
}

/// La pièce d'une société posée sur l'écriture d'une autre, ce que le schéma
/// admet, ne sort nulle part.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_jointe_d_une_autre_societe_non_rendue(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let (a, b) = (ctx.a.company_id, ctx.b);
    let e = ecriture(&pool, &ctx, ymd(2026, 3, 1), "Pièce de B").await;
    // Le dépôt refuse cette ligne (`insert_in_tx` : `NotFound`) : elle est posée en
    // SQL, pour éprouver le filtre de la lecture, non celui de l'écriture.
    let posee = sqlx::query(
        "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
         original_filename, size_bytes, sha256, uploaded_by) \
         VALUES (?, ?, 'piece-de-b.pdf', 'piece-de-b.pdf', 1, REPEAT('b', 64), ?)",
    )
    .bind(b)
    .bind(e)
    .bind(ctx.a.admin_user_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(posee.rows_affected(), 1);
    for societe in [a, b] {
        assert!(liste(&pool, societe, e).await.is_empty());
        assert!(avec_justificatifs(&pool, societe).await.is_empty());
    }
    let (journal, ledger) = rapports(&pool, &ctx).await;
    assert!(
        journal
            .journals
            .iter()
            .flat_map(|j| &j.entries)
            .all(|r| !r.has_documents)
    );
    let au_livre: Vec<_> = ledger.sections.iter().flat_map(|s| &s.lines).collect();
    assert!(!au_livre.is_empty());
    assert!(au_livre.iter().all(|l| !l.has_documents));
}

// ---------------------------------------------------------------------------
// L'écriture d'une transition de TVA (Story 87-3a) : le lien vers la pièce est
// dans la trace `vat_transition.posted`. La transition réelle, passée par
// l'API, est éprouvée par `vat_mode_transitions_e2e` (kesh-api).
// ---------------------------------------------------------------------------

/// Une trace posée en SQL : société, action, type d'entité, `details_json`.
async fn trace(
    pool: &MySqlPool,
    ctx: &Ctx,
    societe: i64,
    action: &str,
    entite: &str,
    details: Option<String>,
) {
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, company_id) \
         VALUES (?, ?, ?, 2026, ?, ?)",
    )
    .bind(ctx.a.admin_user_id)
    .bind(action)
    .bind(entite)
    .bind(details)
    .bind(societe)
    .execute(pool)
    .await
    .expect("trace");
}

/// Une facture validée ou annulée, avec sa propre écriture de vente (le schéma
/// l'exige) : `(facture, écriture de vente)`.
async fn vendue(
    pool: &MySqlPool,
    ctx: &Ctx,
    societe: i64,
    contact: i64,
    status: &str,
    figee: bool,
) -> (i64, i64) {
    // Un libellé par vente : deux écritures semblables sont refusées en doublon probable.
    let libelle = format!("Vente {}", ctx.suivant());
    let vente = ecriture(pool, ctx, ymd(2026, 2, 1), &libelle).await;
    let id = facture(pool, ctx, societe, contact, status, Some(vente), figee).await;
    (id, vente)
}

const TRANSITION: (&str, &str) = ("vat_transition.posted", "vat_year");

/// Les `details` d'une transition : `(écriture, genre, pièce)`, avec le numéro et la
/// date de l'écriture, comme Kesh les écrit.
async fn details(pool: &MySqlPool, entrees: &[(i64, &str, i64)]) -> Option<String> {
    let mut v = Vec::new();
    for (e, g, p) in entrees {
        let (numero, jour): (i64, NaiveDate) =
            sqlx::query_as("SELECT entry_number, entry_date FROM journal_entries WHERE id = ?")
                .bind(e)
                .fetch_one(pool)
                .await
                .expect("écriture de la trace");
        v.push(
            serde_json::json!({ "journalEntryId": e, "pieceKind": g, "pieceId": p,
                                     "entryNumber": numero, "entryDate": jour }),
        );
    }
    Some(serde_json::json!({ "direction": "agreed_to_received", "entries": v }).to_string())
}

/// Après la restauration d'une sauvegarde, le journal d'audit reste et les écritures
/// changent : l'identifiant de la trace peut désigner une autre écriture. Autre numéro,
/// autre date, ou trace sans l'un ni l'autre (versions de développement) vers une écriture qui n'a pas la
/// forme d'une correction : aucun justificatif, comme au dépôt.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_de_tva_ne_rattache_pas_une_autre_ecriture(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 1, 1), "Autre écriture").await;
    let (id, _) = vendue(&pool, &ctx, a, ctx.contact_a, "validated", true).await;
    let juste: serde_json::Value =
        serde_json::from_str(&details(&pool, &[(e, "invoice", id)]).await.unwrap()).unwrap();
    let numero = juste["entries"][0]["entryNumber"].as_i64().unwrap();
    for (champ, valeur) in [
        ("entryNumber", serde_json::json!(numero + 1)),
        ("entryDate", serde_json::json!("2026-01-02")),
        ("entryNumber", serde_json::Value::Null),
    ] {
        let mut fausse = juste.clone();
        fausse["entries"][0][champ] = valeur;
        let d = Some(fausse.to_string());
        trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, d).await;
        assert!(liste(&pool, a, e).await.is_empty(), "{champ}");
        assert!(!avec_justificatifs(&pool, a).await.contains(&e), "{champ}");
    }
    let d = Some(juste.to_string());
    trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, d).await;
    assert_eq!(liste(&pool, a, e).await.len(), 1);
}

/// La facture client (validée ; annulée figée) et le document complété de la
/// facture fournisseur ; ni une annulée jamais figée, ni un document non
/// complété. Le journal et le grand livre suivent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_de_tva_montre_la_piece_concernee(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let jour = ymd(2026, 1, 1);
    let mut e = Vec::new();
    for i in 0..5 {
        e.push(ecriture(&pool, &ctx, jour, &format!("Transition {i}")).await);
    }
    let achat = ecriture(&pool, &ctx, ymd(2026, 2, 1), "Achats").await;
    let (validee, vente_validee) = vendue(&pool, &ctx, a, ctx.contact_a, "validated", false).await;
    let (annulee, vente_annulee) = vendue(&pool, &ctx, a, ctx.contact_a, "cancelled", true).await;
    let (sans_pdf, _) = vendue(&pool, &ctx, a, ctx.contact_a, "cancelled", false).await;
    let si = facture_fournisseur(&pool, &ctx, a, ctx.contact_a, "open", achat, None).await;
    document(&pool, &ctx, a, si, "completed").await;
    let ecarte = facture_fournisseur(&pool, &ctx, a, ctx.contact_a, "open", achat, None).await;
    document(&pool, &ctx, a, ecarte, "discarded").await;
    let d = details(
        &pool,
        &[
            (e[0], "invoice", validee),
            (e[1], "invoice", annulee),
            (e[2], "invoice", sans_pdf),
            (e[3], "supplierInvoice", si),
            (e[4], "supplierInvoice", ecarte),
        ],
    )
    .await;
    trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, d).await;

    let attendus = [
        vec![(
            EntryDocumentKind::Invoice,
            validee,
            Some(PdfStatus::NotFrozen),
        )],
        vec![(EntryDocumentKind::Invoice, annulee, Some(PdfStatus::Frozen))],
        vec![],
        vec![(EntryDocumentKind::SupplierDocument, si, None)],
        vec![],
    ];
    for (je, attendu) in e.iter().zip(&attendus) {
        assert_eq!(
            &genres(&liste(&pool, a, *je).await),
            attendu,
            "écriture {je}"
        );
    }
    let vus = avec_justificatifs(&pool, a).await;
    // Avec les écritures de vente et d'achat des mêmes pièces.
    assert_eq!(
        vus,
        [e[0], e[1], e[3], vente_validee, vente_annulee, achat]
            .into_iter()
            .collect()
    );
    let (journal, _) = rapports(&pool, &ctx).await;
    for r in journal.journals.iter().flat_map(|j| &j.entries) {
        assert_eq!(r.has_documents, vus.contains(&r.entry_id), "{}", r.entry_id);
    }
}

/// La même écriture nommée deux fois avec sa pièce — dans une trace, puis dans
/// une seconde — ne donne qu'un justificatif de chaque genre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_de_tva_nommee_deux_fois_sans_doublon(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let client = ecriture(&pool, &ctx, ymd(2026, 1, 1), "Transition client").await;
    let fournisseur = ecriture(&pool, &ctx, ymd(2026, 1, 1), "Transition fournisseur").await;
    let achat = ecriture(&pool, &ctx, ymd(2026, 2, 1), "Achat").await;
    let (id, _) = vendue(&pool, &ctx, a, ctx.contact_a, "validated", true).await;
    let si = facture_fournisseur(&pool, &ctx, a, ctx.contact_a, "open", achat, None).await;
    document(&pool, &ctx, a, si, "completed").await;
    let d = details(
        &pool,
        &[
            (client, "invoice", id),
            (client, "invoice", id),
            (fournisseur, "supplierInvoice", si),
            (fournisseur, "supplierInvoice", si),
        ],
    )
    .await;
    for _ in 0..2 {
        trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, d.clone()).await;
        assert_eq!(
            genres(&liste(&pool, a, client).await),
            [(EntryDocumentKind::Invoice, id, Some(PdfStatus::Frozen))]
        );
        assert_eq!(
            genres(&liste(&pool, a, fournisseur).await),
            [(EntryDocumentKind::SupplierDocument, si, None)]
        );
    }
}

/// Le filtre de société, table par table (KF-002) : la trace d'une autre société,
/// la pièce d'une autre société, le document d'une autre société ne sortent pas ;
/// ni une trace d'une autre action, ni celle d'un autre type d'entité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_de_tva_bornee_par_la_societe_et_par_la_trace(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let (a, b) = (ctx.a.company_id, ctx.b);
    let e = ecriture(&pool, &ctx, ymd(2026, 1, 1), "Transition").await;
    let achat = ecriture(&pool, &ctx, ymd(2026, 1, 2), "Achat").await;
    let (de_a, _) = vendue(&pool, &ctx, a, ctx.contact_a, "validated", true).await;
    let (de_b, _) = vendue(&pool, &ctx, b, ctx.contact_b, "validated", true).await;
    let si_b = facture_fournisseur(&pool, &ctx, b, ctx.contact_b, "open", achat, None).await;
    document(&pool, &ctx, b, si_b, "completed").await;
    // Facture fournisseur de A, dont le document est à B.
    let si_a = facture_fournisseur(&pool, &ctx, a, ctx.contact_a, "open", achat, None).await;
    document(&pool, &ctx, b, si_a, "completed").await;

    let bonne = details(&pool, &[(e, "invoice", de_a)]).await;
    trace(&pool, &ctx, b, TRANSITION.0, TRANSITION.1, bonne.clone()).await;
    trace(
        &pool,
        &ctx,
        a,
        "vat_transition.autre",
        TRANSITION.1,
        bonne.clone(),
    )
    .await;
    trace(&pool, &ctx, a, TRANSITION.0, "vat_autre", bonne.clone()).await;
    let croisees = details(
        &pool,
        &[
            (e, "invoice", de_b),
            (e, "supplierInvoice", si_b),
            (e, "supplierInvoice", si_a),
        ],
    )
    .await;
    trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, croisees).await;
    for societe in [a, b] {
        assert!(liste(&pool, societe, e).await.is_empty(), "{societe}");
        assert!(!avec_justificatifs(&pool, societe).await.contains(&e));
    }
    // Montage prouvé : la même trace, de la bonne société, rattache.
    trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, bonne).await;
    assert_eq!(liste(&pool, a, e).await.len(), 1);
    assert!(avec_justificatifs(&pool, a).await.contains(&e));
    assert!(liste(&pool, b, e).await.is_empty());
}

/// Une trace d'une autre forme ne fait échouer ni la liste ni les rapports, et
/// ne masque pas une trace bien formée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_de_tva_trace_d_une_autre_forme(pool: MySqlPool) {
    let ctx = poser(&pool).await;
    let a = ctx.a.company_id;
    let e = ecriture(&pool, &ctx, ymd(2026, 1, 1), "Transition").await;
    let (id, _) = vendue(&pool, &ctx, a, ctx.contact_a, "validated", true).await;
    let formes = [
        None,
        Some("null".to_string()),
        Some("[]".to_string()),
        Some("\"texte\"".to_string()),
        Some("{}".to_string()),
        Some(r#"{"entries":3}"#.to_string()),
        Some(r#"{"entries":{"journalEntryId":1}}"#.to_string()),
        Some(format!(
            r#"{{"entries":["x",null,[],{{}},{{"journalEntryId":{e}}},{{"journalEntryId":{e},"pieceId":{id}}},{{"journalEntryId":"abc","pieceKind":7,"pieceId":{{}}}},{{"journalEntryId":123456789012345678901234,"pieceKind":"invoice","pieceId":[1]}}]}}"#
        )),
    ];
    for f in formes {
        trace(&pool, &ctx, a, TRANSITION.0, TRANSITION.1, f).await;
    }
    assert!(liste(&pool, a, e).await.is_empty());
    assert!(!avec_justificatifs(&pool, a).await.contains(&e));
    // Tronquée : la contrainte de la colonne la refuse ; levée ici pour éprouver
    // la lecture elle-même.
    let mut c = pool.acquire().await.unwrap();
    sqlx::query("SET SESSION check_constraint_checks = 0")
        .execute(&mut *c)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, company_id) \
         VALUES (?, 'vat_transition.posted', 'vat_year', 2026, '{\"entries\":[{', ?)",
    )
    .bind(ctx.a.admin_user_id)
    .bind(a)
    .execute(&mut *c)
    .await
    .expect("trace tronquée");
    sqlx::query("SET SESSION check_constraint_checks = 1")
        .execute(&mut *c)
        .await
        .unwrap();
    drop(c);
    trace(
        &pool,
        &ctx,
        a,
        TRANSITION.0,
        TRANSITION.1,
        details(&pool, &[(e, "invoice", id)]).await,
    )
    .await;
    assert_eq!(liste(&pool, a, e).await.len(), 1);
    let (journal, ledger) = rapports(&pool, &ctx).await;
    assert!(
        journal
            .journals
            .iter()
            .flat_map(|j| &j.entries)
            .all(|r| r.has_documents)
    );
    assert!(
        ledger
            .sections
            .iter()
            .flat_map(|s| &s.lines)
            .all(|l| l.has_documents)
    );
}
