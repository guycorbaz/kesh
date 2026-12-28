//! Story 82-2a (AC-2 à AC-5, AC-7 à AC-9) — le geste « attributs de ligne »,
//! côté dépôt (`line_attributes::apply_in_tx`, `apply_one`), sur le squash :
//!
//! - écriture **en place** : identifiants, ordre, comptes, montants, lettrage,
//!   date, journal, numéro et exercice intacts ; `version` incrémentée une fois ;
//!   audit `journal_entry.line_attributes_changed` (avant, après, accusé) ;
//! - **rien à faire** : rien d'écrit, ni version, ni audit ;
//! - **ordre des refus** : écriture absente ou d'une autre société (`404`, non
//!   `500`), version, ligne étrangère, réévaluation, garde de propriété (pour le
//!   libellé et le compte analytique seulement), compte analytique archivé avant
//!   un gel ;
//! - **la table des gels**, case par case, l'accusé et son exposition (tous les
//!   gels à accuser, exercice clos et verrou à la fois) ; sous verrou de
//!   période, le code TVA figé (`PERIOD_LOCKED` même accusé) ;
//! - **le contrat de l'appel** : deux écritures dont la seconde refusée (rien
//!   d'écrit, l'écriture nommée), deux appels dans deux points de sauvegarde ;
//! - le compte archivé depuis : recodé par le geste, refusé au `PUT`.
//!
//! Les codes TVA sont créés par les tests, **hors champ** (genre `outside`), que
//! les contrôles de fond admettent sans assujettissement ; un code de genre
//! `sale` sert de code refusé (société non assujettie, rang 3). Aucun code du jeu
//! suisse n'est nommé. Fixtures fictives.

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{LineVat, NewJournalEntry, NewJournalEntryLine, VatLineRole};
use kesh_db::errors::{ClosedPeriodExposure, DbError, ModificationGuard, ReversalBlocker};
use kesh_db::repositories::line_attributes::{
    self, AppliedEntry, Change, Ctx, EntryAttributesChange, LineAttributesChange,
};
use kesh_db::repositories::{journal_entries, project_reassignment};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company, seed_stub_company_only};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// La date des écritures, et la borne des gels et du verrou.
fn date() -> NaiveDate {
    d(2026, 3, 10)
}

fn borne() -> NaiveDate {
    d(2026, 3, 31)
}

fn admin(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
}

/// Un code TVA hors champ de la société (admis sans assujettissement).
async fn code_hors_champ(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    code(pool, company_id, nom, "outside", None).await
}

/// Un code de vente imposable (catégorie de taux) : refusé à une date non
/// assujettie (rang 3) — la société des tests n'est pas inscrite.
async fn code_refuse(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    code(pool, company_id, nom, "sale", Some("normal")).await
}

async fn code(
    pool: &MySqlPool,
    company_id: i64,
    nom: &str,
    kind: &str,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', ?, ?, TRUE, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(kind)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn tva(code_id: i64, role: VatLineRole, base: Option<Decimal>) -> LineVat {
    LineVat {
        code_id,
        role,
        group: 1,
        base_amount: base,
        activity_id: None,
    }
}

fn ligne(account_id: i64, debit: Decimal, credit: Decimal) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    }
}

/// Une écriture `debit` / `credit` de 100 à [`date`] ; rend son identifiant.
async fn creer(pool: &MySqlPool, s: &SeededCompany, debit: &str, credit: &str) -> i64 {
    creer_le(pool, s, date(), debit, credit).await
}

async fn creer_le(
    pool: &MySqlPool,
    s: &SeededCompany,
    le: NaiveDate,
    debit: &str,
    credit: &str,
) -> i64 {
    journal_entries::create(
        pool,
        s.fiscal_year_id,
        admin(s),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: le,
            journal: Journal::OD,
            description: "Écriture à coder".into(),
            project_id: None,
            lines: vec![
                ligne(s.accounts[debit], dec!(100), Decimal::ZERO),
                ligne(s.accounts[credit], Decimal::ZERO, dec!(100)),
            ],
        },
    )
    .await
    .expect("écriture de montage")
    .entry
    .id
}

async fn lire(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
) -> kesh_db::entities::JournalEntryWithLines {
    journal_entries::find_by_id(pool, s.company_id, id)
        .await
        .unwrap()
        .expect("écriture")
}

/// La version et les identifiants de lignes d'une écriture.
async fn etat(pool: &MySqlPool, s: &SeededCompany, id: i64) -> (i32, Vec<i64>) {
    let e = lire(pool, s, id).await;
    (e.entry.version, e.lines.iter().map(|l| l.id).collect())
}

async fn audits(pool: &MySqlPool, id: i64) -> Vec<serde_json::Value> {
    let lignes: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .iter()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect()
}

fn vat_de(line_id: i64, v: LineVat) -> LineAttributesChange {
    LineAttributesChange {
        line_id,
        vat: Change::Set(v),
        project_id: Change::Unchanged,
    }
}

/// Une demande sur `id` à la version lue.
async fn demande(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
    description: Option<&str>,
    lines: Vec<LineAttributesChange>,
) -> EntryAttributesChange {
    let (version, _) = etat(pool, s, id).await;
    EntryAttributesChange {
        entry_id: id,
        version,
        description: description.map(str::to_string),
        lines,
    }
}

/// L'auteur du geste.
#[derive(Clone, Copy)]
enum Auteur {
    /// Administrateur en session.
    Admin { accuse: bool },
    /// Comptable, ou clé d'API.
    Autre,
}

async fn appliquer(
    pool: &MySqlPool,
    s: &SeededCompany,
    auteur: Auteur,
    change: EntryAttributesChange,
) -> Result<AppliedEntry, DbError> {
    let (may, ack) = match auteur {
        Auteur::Admin { accuse } => (true, accuse),
        Auteur::Autre => (false, true),
    };
    line_attributes::apply_one(pool, admin(s), may, s.company_id, change, ack).await
}

const ADMIN: Auteur = Auteur::Admin { accuse: false };

async fn geler(pool: &MySqlPool, account_id: i64, full: bool) {
    let (f, a) = if full {
        (Some(borne()), None)
    } else {
        (None, Some(borne()))
    };
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(f)
    .bind(a)
    .bind(account_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn verrouiller(pool: &MySqlPool, s: &SeededCompany) {
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(borne())
        .bind(s.company_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn clore(pool: &MySqlPool, s: &SeededCompany) {
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn exercice_posterieur_clos(pool: &MySqlPool, s: &SeededCompany) {
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice postérieur', '2031-01-01', '2031-12-31', 'Closed')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn nom_exercice(pool: &MySqlPool, s: &SeededCompany) -> String {
    sqlx::query_scalar("SELECT name FROM fiscal_years WHERE id = ?")
        .bind(s.fiscal_year_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// L'état d'une écriture que [`rien_d_ecrit`] compare : `version`,
/// `updated_at` (AC-3) et identifiants de lignes.
#[derive(Debug, Clone, PartialEq)]
struct Avant {
    version: i32,
    updated_at: chrono::NaiveDateTime,
    lignes: Vec<i64>,
}

async fn avant_de(pool: &MySqlPool, s: &SeededCompany, id: i64) -> Avant {
    let e = lire(pool, s, id).await;
    Avant {
        version: e.entry.version,
        updated_at: e.entry.updated_at,
        lignes: e.lines.iter().map(|l| l.id).collect(),
    }
}

/// Rien n'a changé : version, `updated_at`, lignes et audit.
async fn rien_d_ecrit(pool: &MySqlPool, s: &SeededCompany, id: i64, avant: &Avant) {
    let e = lire(pool, s, id).await;
    assert_eq!(e.entry.version, avant.version, "version inchangée");
    assert_eq!(e.entry.updated_at, avant.updated_at, "updated_at inchangé");
    assert_eq!(
        e.lines.iter().map(|l| l.id).collect::<Vec<_>>(),
        avant.lignes,
        "lignes inchangées"
    );
    assert!(
        e.lines.iter().all(|l| l.vat_code_id.is_none()),
        "aucun code posé : {:?}",
        e.lines
    );
    assert_eq!(e.entry.description, "Écriture à coder", "libellé inchangé");
    assert!(audits(pool, id).await.is_empty(), "aucun audit");
}

#[track_caller]
fn exposition(r: Result<AppliedEntry, DbError>, accuse_attendu: bool) -> ClosedPeriodExposure {
    match (r, accuse_attendu) {
        (Err(DbError::LineAttributesClosedPeriod(e)), true) => e,
        (Err(DbError::LineAttributesClosedPeriodAdminOnly(e)), false) => e,
        (other, _) => panic!("refus de période close attendu, reçu {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// AC-7, AC-8 — écriture en place, audit
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn le_geste_pose_un_code_en_place_sans_rien_toucher_d_autre(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let avant = lire(&pool, &s, id).await;
    let l1 = avant.lines[0].id;

    let fait = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![vat_de(l1, tva(x, VatLineRole::Base, None))],
        )
        .await,
    )
    .await
    .expect("geste");
    assert!(fait.changed);
    assert_eq!(fait.entry.version, avant.entry.version + 1);
    assert_eq!(fait.lines[0].vat(), Some(tva(x, VatLineRole::Base, None)));

    let apres = lire(&pool, &s, id).await;
    assert_eq!(apres.entry.version, avant.entry.version + 1, "version + 1");
    for (a, b) in avant.lines.iter().zip(&apres.lines) {
        assert_eq!(
            (a.id, a.line_order, a.account_id, a.debit, a.credit),
            (b.id, b.line_order, b.account_id, b.debit, b.credit),
            "ligne identique hors attributs"
        );
        assert_eq!(
            (&a.amount_currency, &a.exchange_rate, &a.rate_source),
            (&b.amount_currency, &b.exchange_rate, &b.rate_source)
        );
        assert_eq!(
            (a.lettering_key, &a.lettering_origin),
            (b.lettering_key, &b.lettering_origin)
        );
    }
    assert_eq!(
        (
            apres.entry.entry_date,
            apres.entry.journal,
            apres.entry.entry_number,
            apres.entry.fiscal_year_id,
            &apres.entry.description
        ),
        (
            avant.entry.entry_date,
            avant.entry.journal,
            avant.entry.entry_number,
            avant.entry.fiscal_year_id,
            &avant.entry.description
        )
    );
    assert_eq!(apres.lines[0].vat(), Some(tva(x, VatLineRole::Base, None)));
    assert_eq!(apres.lines[1].vat(), None);

    let a = audits(&pool, id).await;
    assert_eq!(a.len(), 1, "une entrée d'audit");
    assert_eq!(a[0]["closedPeriodsAcknowledged"], false);
    assert!(a[0]["before"]["lines"][0].get("vat").is_none(), "{}", a[0]);
    assert_eq!(a[0]["after"]["lines"][0]["vat"]["codeId"], x);
    assert_eq!(a[0]["after"]["version"], avant.entry.version + 1);
    assert!(a[0].get("vatWarnings").is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_libelle_seul_incremente_la_version(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (v, ids) = etat(&pool, &s, id).await;
    let fait = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(&pool, &s, id, Some("  Libellé corrigé  "), vec![]).await,
    )
    .await
    .unwrap();
    assert_eq!(
        fait.entry.description, "Libellé corrigé",
        "écrit après trim"
    );
    assert_eq!(etat(&pool, &s, id).await, (v + 1, ids));
}

#[sqlx::test(migrations = "./test-schema")]
async fn retirer_un_code_vide_les_quatre_colonnes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![vat_de(l1, tva(x, VatLineRole::Base, None))],
        )
        .await,
    )
    .await
    .unwrap();
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![LineAttributesChange {
                line_id: l1,
                vat: Change::Clear,
                project_id: Change::Unchanged,
            }],
        )
        .await,
    )
    .await
    .unwrap();
    let l = &lire(&pool, &s, id).await.lines[0];
    assert_eq!(
        (l.vat_code_id, &l.vat_role, l.vat_group, l.vat_base_amount),
        (None, &None, None, None)
    );
}

// ---------------------------------------------------------------------------
// AC-2 — rien à faire
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn rien_a_faire_n_ecrit_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let projet: i64 = sqlx::query_scalar(
        "INSERT INTO projects (company_id, code, name) VALUES (?, 'P1', 'Analytique') RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    // Une ligne de TVA avec base déclarée, pour comparer `1.0` et `1.00`.
    sqlx::query(
        "UPDATE accounts SET role = 'VatRecoverable' WHERE company_id = ? AND number = '4000'",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![LineAttributesChange {
                line_id: l1,
                vat: Change::Set(tva(x, VatLineRole::Tax, Some(dec!(1.0)))),
                project_id: Change::Set(projet),
            }],
        )
        .await,
    )
    .await
    .unwrap();
    let avant = etat(&pool, &s, id).await;
    let n_audits = audits(&pool, id).await.len();

    let fait = appliquer(
        &pool,
        &s,
        Auteur::Autre,
        demande(
            &pool,
            &s,
            id,
            Some(" Écriture à coder "),
            vec![LineAttributesChange {
                line_id: l1,
                vat: Change::Set(tva(x, VatLineRole::Tax, Some(dec!(1.00)))),
                project_id: Change::Set(projet),
            }],
        )
        .await,
    )
    .await
    .expect("rien à faire");
    assert!(!fait.changed);
    assert!(fait.warnings.is_empty());
    assert_eq!(
        etat(&pool, &s, id).await,
        avant,
        "version et lignes inchangées"
    );
    assert_eq!(audits(&pool, id).await.len(), n_audits, "aucun audit");
}

/// « Rien à faire » ne lit aucun gel : sous gel complet, il passe.
#[sqlx::test(migrations = "./test-schema")]
async fn rien_a_faire_ne_juge_aucun_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    geler(&pool, s.accounts["4000"], true).await;
    let fait = appliquer(
        &pool,
        &s,
        Auteur::Autre,
        demande(&pool, &s, id, Some("Écriture à coder"), vec![]).await,
    )
    .await
    .expect("rien à faire, même gelée");
    assert!(!fait.changed);
}

// ---------------------------------------------------------------------------
// AC-3 — ordre des refus, rien d'écrit
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn une_ecriture_absente_ou_d_une_autre_societe_est_introuvable(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        EntryAttributesChange {
            entry_id: id + 10_000,
            version: 1,
            description: Some("x".into()),
            lines: vec![],
        },
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");

    let autre = seed_stub_company_only(&pool).await.unwrap();
    let r = line_attributes::apply_one(
        &pool,
        admin(&s),
        true,
        autre,
        demande(&pool, &s, id, Some("x"), vec![]).await,
        false,
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_version_perimee_est_un_conflit(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let avant = avant_de(&pool, &s, id).await;
    let mut c = demande(&pool, &s, id, Some("Autre"), vec![]).await;
    c.version -= 1;
    let r = appliquer(&pool, &s, ADMIN, c).await;
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");
    rien_d_ecrit(&pool, &s, id, &avant).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_d_une_autre_ecriture_est_refusee_a_son_rang(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let autre = creer(&pool, &s, "3000", "2000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    let etrangere = lire(&pool, &s, autre).await.lines[0].id;
    let avant = avant_de(&pool, &s, id).await;
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![
                vat_de(l1, tva(x, VatLineRole::Base, None)),
                vat_de(etrangere, tva(x, VatLineRole::Base, None)),
            ],
        )
        .await,
    )
    .await;
    assert!(
        matches!(r, Err(DbError::LineAttributesUnknownLine { position: 2 })),
        "{r:?}"
    );
    assert_eq!(
        DbError::LineAttributesUnknownLine { position: 2 }.error_code(),
        "LINE_ATTRIBUTES_UNKNOWN_LINE"
    );
    rien_d_ecrit(&pool, &s, id, &avant).await;
}

/// Une écriture de réévaluation se refuse, quel que soit l'attribut.
#[sqlx::test(migrations = "./test-schema")]
async fn une_ecriture_de_reevaluation_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    sqlx::query(
        "UPDATE journal_entry_lines SET amount_currency = 0, exchange_rate = 1, \
         rate_source = 'revaluation' WHERE id = ?",
    )
    .bind(l1)
    .execute(&pool)
    .await
    .unwrap();
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(&pool, &s, id, Some("Autre"), vec![]).await,
    )
    .await;
    assert!(matches!(r, Err(DbError::EntryIsFxRevaluation)), "{r:?}");
}

/// La garde de propriété juge le libellé, non la TVA (AC-3, pas 5).
#[sqlx::test(migrations = "./test-schema")]
async fn une_ecriture_contre_passee_se_recode_mais_ne_change_pas_de_libelle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let inverse = journal_entries::reverse(&pool, s.company_id, id, admin(&s), date())
        .await
        .expect("contre-passation");
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(&pool, &s, id, Some("Autre libellé"), vec![]).await,
    )
    .await;
    assert!(matches!(r, Err(DbError::EntryIsReversed)), "{r:?}");

    let l1 = lire(&pool, &s, id).await.lines[0].id;
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![vat_de(l1, tva(x, VatLineRole::Base, None))],
        )
        .await,
    )
    .await
    .expect("la contre-passée se recode");

    // La contre-passation : son libellé est gardé (IS_A_REVERSAL), elle se
    // recode, et son recodage est contrôlé.
    let rid = inverse.entry.id;
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(&pool, &s, rid, Some("Autre libellé"), vec![]).await,
    )
    .await;
    assert!(
        matches!(
            r,
            Err(DbError::EntryNotModifiable(ModificationGuard::Owned {
                blocker: ReversalBlocker::IsAReversal,
                ..
            }))
        ),
        "{r:?}"
    );
    let r1 = lire(&pool, &s, rid).await.lines[0].id;
    let vente = code_refuse(&pool, s.company_id, "VTE").await;
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            rid,
            None,
            vec![vat_de(r1, tva(vente, VatLineRole::Base, None))],
        )
        .await,
    )
    .await;
    assert!(matches!(r, Err(DbError::VatLineRefused(_))), "{r:?}");
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            rid,
            None,
            vec![vat_de(r1, tva(x, VatLineRole::Base, None))],
        )
        .await,
    )
    .await
    .expect("la contre-passation se recode d'un code admis");
}

/// Un compte analytique archivé parle avant un gel (AC-3, pas 6 avant 7).
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_analytique_archive_parle_avant_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let archive: i64 = sqlx::query_scalar(
        "INSERT INTO projects (company_id, code, name, archived) VALUES (?, 'ARC', 'Archivé', TRUE) \
         RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    geler(&pool, s.accounts["4000"], true).await;
    let r = appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![LineAttributesChange {
                line_id: l1,
                vat: Change::Unchanged,
                project_id: Change::Set(archive),
            }],
        )
        .await,
    )
    .await;
    assert!(
        matches!(r, Err(DbError::IllegalStateTransition(_))),
        "{r:?}"
    );
}

/// Les gels avant les contrôles de TVA (C-82-2-17) : exercice clos et code
/// refusé → `FISCAL_YEAR_CLOSED`.
#[sqlx::test(migrations = "./test-schema")]
async fn les_gels_parlent_avant_la_tva(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let vente = code_refuse(&pool, s.company_id, "VTE").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let l1 = lire(&pool, &s, id).await.lines[0].id;
    clore(&pool, &s).await;
    let c = demande(
        &pool,
        &s,
        id,
        None,
        vec![vat_de(l1, tva(vente, VatLineRole::Base, None))],
    )
    .await;
    let r = appliquer(&pool, &s, ADMIN, c.clone()).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "{r:?}");
    // L'exercice rouvert, le même code est refusé par la TVA : l'ordre est
    // bien celui des gels d'abord.
    sqlx::query("UPDATE fiscal_years SET status = 'Open' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let r = appliquer(&pool, &s, ADMIN, c).await;
    assert!(matches!(r, Err(DbError::VatLineRefused(_))), "{r:?}");
}

// ---------------------------------------------------------------------------
// AC-4, AC-5 — la table des gels, case par case, et l'accusé
// ---------------------------------------------------------------------------

/// La demande de TVA (code sur la première ligne) et la demande de libellé.
async fn demandes(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
) -> (EntryAttributesChange, EntryAttributesChange) {
    let x = code_hors_champ(pool, s.company_id, "HC1").await;
    let l1 = lire(pool, s, id).await.lines[0].id;
    (
        demande(
            pool,
            s,
            id,
            None,
            vec![vat_de(l1, tva(x, VatLineRole::Base, None))],
        )
        .await,
        demande(pool, s, id, Some("Libellé corrigé"), vec![]).await,
    )
}

#[sqlx::test(migrations = "./test-schema")]
async fn exercice_clos_refuse_la_tva_et_demande_l_accuse_pour_le_libelle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    clore(&pool, &s).await;
    let avant = avant_de(&pool, &s, id).await;
    let r = appliquer(&pool, &s, Auteur::Admin { accuse: true }, vat.clone()).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "{r:?}");
    let e = exposition(
        appliquer(&pool, &s, Auteur::Autre, libelle.clone()).await,
        false,
    );
    assert_eq!(e.fiscal_years, vec![nom_exercice(&pool, &s).await]);
    assert_eq!((e.entry_count, e.locked_through), (1, None));
    exposition(appliquer(&pool, &s, ADMIN, libelle.clone()).await, true);
    rien_d_ecrit(&pool, &s, id, &avant).await;

    // Mixte : TVA et libellé → le refus de la TVA, rien d'écrit.
    let mut mixte = vat.clone();
    mixte.description = Some("Libellé corrigé".into());
    let r = appliquer(&pool, &s, Auteur::Admin { accuse: true }, mixte).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "{r:?}");
    rien_d_ecrit(&pool, &s, id, &avant).await;

    appliquer(&pool, &s, Auteur::Admin { accuse: true }, libelle)
        .await
        .expect("libellé accusé");
    assert_eq!(
        audits(&pool, id).await[0]["closedPeriodsAcknowledged"],
        true
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn exercice_posterieur_clos_refuse_la_tva_et_demande_l_accuse_pour_le_libelle(
    pool: MySqlPool,
) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    exercice_posterieur_clos(&pool, &s).await;
    let r = appliquer(&pool, &s, Auteur::Admin { accuse: true }, vat).await;
    assert!(
        matches!(r, Err(DbError::LaterFiscalYearClosed { ref fiscal_year_name, .. }) if fiscal_year_name == "Exercice postérieur"),
        "{r:?}"
    );
    let e = exposition(appliquer(&pool, &s, ADMIN, libelle.clone()).await, true);
    assert_eq!(e.fiscal_years, vec!["Exercice postérieur".to_string()]);
    appliquer(&pool, &s, Auteur::Admin { accuse: true }, libelle)
        .await
        .expect("libellé accusé");
}

#[sqlx::test(migrations = "./test-schema")]
async fn gel_complet_refuse_les_deux_gestes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    geler(&pool, s.accounts["1000"], true).await;
    let avant = avant_de(&pool, &s, id).await;
    for c in [vat, libelle] {
        let r = appliquer(&pool, &s, Auteur::Admin { accuse: true }, c).await;
        assert!(
            matches!(r, Err(DbError::AccountFrozen { account_id, .. }) if account_id == s.accounts["1000"]),
            "{r:?}"
        );
    }
    rien_d_ecrit(&pool, &s, id, &avant).await;
}

/// Verrou de période (décision du mainteneur, Epic 84) : le code TVA d'une
/// ligne est figé — `PERIOD_LOCKED` même accusé par l'Administrateur, rien
/// d'écrit ; le libellé reste acquittable.
#[sqlx::test(migrations = "./test-schema")]
async fn verrou_de_periode_refuse_la_tva_et_demande_l_accuse_pour_le_libelle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    verrouiller(&pool, &s).await;
    let avant = avant_de(&pool, &s, id).await;
    for auteur in [Auteur::Autre, ADMIN, Auteur::Admin { accuse: true }] {
        let r = appliquer(&pool, &s, auteur, vat.clone()).await;
        assert!(
            matches!(r, Err(DbError::PeriodLocked { locked_through, .. }) if locked_through == borne()),
            "{r:?}"
        );
    }
    rien_d_ecrit(&pool, &s, id, &avant).await;
    let e = exposition(
        appliquer(&pool, &s, Auteur::Autre, libelle.clone()).await,
        false,
    );
    assert_eq!((e.entry_count, e.locked_through), (1, Some(borne())));
    assert!(e.fiscal_years.is_empty());
    exposition(appliquer(&pool, &s, ADMIN, libelle.clone()).await, true);
    appliquer(&pool, &s, Auteur::Admin { accuse: true }, libelle)
        .await
        .expect("libellé accusé");
}

#[sqlx::test(migrations = "./test-schema")]
async fn gel_des_montants_permet_les_deux_gestes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    geler(&pool, s.accounts["1000"], false).await;
    let fait = appliquer(&pool, &s, Auteur::Autre, vat).await.expect("TVA");
    let mut libelle = libelle;
    libelle.version = fait.entry.version;
    appliquer(&pool, &s, Auteur::Autre, libelle)
        .await
        .expect("libellé");
}

/// Deux gels : exercice clos et gel des montants — TVA refusée, libellé avec
/// accusé.
#[sqlx::test(migrations = "./test-schema")]
async fn deux_gels_exercice_clos_et_gel_des_montants(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (vat, libelle) = demandes(&pool, &s, id).await;
    clore(&pool, &s).await;
    geler(&pool, s.accounts["1000"], false).await;
    let r = appliquer(&pool, &s, Auteur::Admin { accuse: true }, vat).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "{r:?}");
    exposition(appliquer(&pool, &s, ADMIN, libelle.clone()).await, true);
    appliquer(&pool, &s, Auteur::Admin { accuse: true }, libelle)
        .await
        .expect("libellé accusé");
}

/// Un refus que l'accusé ne lève pas parle avant celui qu'il lève : gel complet
/// et période verrouillée non accusée → `ACCOUNT_FROZEN`.
#[sqlx::test(migrations = "./test-schema")]
async fn gel_complet_et_verrou_non_accuse_rendent_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (_, libelle) = demandes(&pool, &s, id).await;
    verrouiller(&pool, &s).await;
    geler(&pool, s.accounts["4000"], true).await;
    let r = appliquer(&pool, &s, ADMIN, libelle).await;
    assert!(matches!(r, Err(DbError::AccountFrozen { .. })), "{r:?}");
}

/// L'exposition vient de **tous** les gels à accuser : sous exercice clos et
/// verrou à la fois, `fiscalYears` et `lockedThrough` sont remplis.
#[sqlx::test(migrations = "./test-schema")]
async fn l_accuse_nomme_l_exercice_clos_et_le_verrou(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, "4000", "1000").await;
    let (_, libelle) = demandes(&pool, &s, id).await;
    clore(&pool, &s).await;
    verrouiller(&pool, &s).await;
    let e = exposition(appliquer(&pool, &s, ADMIN, libelle).await, true);
    assert_eq!(e.entry_count, 1);
    assert_eq!(e.fiscal_years, vec![nom_exercice(&pool, &s).await]);
    assert_eq!(e.locked_through, Some(borne()));
}

// ---------------------------------------------------------------------------
// AC-9 — le contrat de l'appel
// ---------------------------------------------------------------------------

/// L'état d'une écriture lu **dans la transaction** de l'appel : `version`,
/// `updated_at`, audits du geste, lignes codées.
async fn dans_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    id: i64,
) -> (i32, chrono::NaiveDateTime, i64, i64) {
    let (version, updated_at): (i32, chrono::NaiveDateTime) =
        sqlx::query_as("SELECT version, updated_at FROM journal_entries WHERE id = ?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await
            .unwrap();
    let n_audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .unwrap();
    let codees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ? AND vat_code_id IS NOT NULL",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .unwrap();
    (version, updated_at, n_audits, codees)
}

/// Deux écritures dans un appel, la seconde refusée : rien d'écrit, l'écriture
/// refusée nommée. La première (plus petit `id`, traitée d'abord) est valide
/// et changeante (TVA et libellé) ; « rien d'écrit » se vérifie **dans la
/// transaction, avant le `ROLLBACK`** — après l'annulation, il serait vrai par
/// construction (revue de code P1, M1). Sonde : la même lecture voit l'écriture
/// d'un appel réussi dans la même transaction.
#[sqlx::test(migrations = "./test-schema")]
async fn un_appel_a_deux_ecritures_dont_la_seconde_refusee_n_ecrit_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let premiere = creer(&pool, &s, "4000", "1000").await;
    let seconde = creer(&pool, &s, "3000", "2000").await;
    assert!(premiere < seconde, "la première est traitée d'abord");
    geler(&pool, s.accounts["3000"], true).await;
    let a = (
        avant_de(&pool, &s, premiere).await,
        avant_de(&pool, &s, seconde).await,
    );
    let changes = vec![
        demande(&pool, &s, seconde, Some("Autre"), vec![]).await,
        demande(
            &pool,
            &s,
            premiere,
            Some("Autre"),
            vec![vat_de(a.0.lignes[0], tva(x, VatLineRole::Base, None))],
        )
        .await,
    ];
    let mut tx = pool.begin().await.unwrap();
    let borne_livres = project_reassignment::lock_company_sentinel_in_tx(&mut tx, s.company_id)
        .await
        .unwrap();
    let ctx = Ctx {
        company_id: s.company_id,
        acteur: admin(&s),
        may_acknowledge: true,
        acknowledge: false,
        books_locked_through: borne_livres,
    };
    let r = line_attributes::apply_in_tx(&mut tx, &ctx, &changes).await;
    let err = r.expect_err("la seconde est gelée");
    assert_eq!(err.entry_id, seconde, "le refus nomme l'écriture");
    assert!(
        matches!(err.error, DbError::AccountFrozen { .. }),
        "{err:?}"
    );
    // Dans la transaction, avant le `ROLLBACK`.
    for (id, av) in [(premiere, &a.0), (seconde, &a.1)] {
        assert_eq!(
            dans_tx(&mut tx, id).await,
            (av.version, av.updated_at, 0, 0),
            "écriture {id} intacte dans la transaction après le refus"
        );
    }
    // Sonde : un appel réussi (la première seule) se voit dans la même lecture.
    line_attributes::apply_in_tx(&mut tx, &ctx, &changes[1..])
        .await
        .expect("la première seule passe");
    let (version, _, n_audits, codees) = dans_tx(&mut tx, premiere).await;
    assert_eq!(
        (version, n_audits, codees),
        (a.0.version + 1, 1, 1),
        "la lecture en transaction voit l'écriture d'un appel réussi"
    );
    tx.rollback().await.unwrap();
    rien_d_ecrit(&pool, &s, premiere, &a.0).await;
    rien_d_ecrit(&pool, &s, seconde, &a.1).await;
}

/// Ex æquo au rang entre écritures d'un lot (AC-4) : `VatAttributes` avant
/// `OtherAttributes`, **puis** la plus petite écriture. Le libellé seul de la
/// première et la TVA de la seconde, toutes deux sous gel complet : le refus
/// nomme la seconde (revue de code P1, L1).
#[sqlx::test(migrations = "./test-schema")]
async fn ex_aequo_entre_ecritures_la_tva_d_abord(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let premiere = creer(&pool, &s, "4000", "1000").await;
    let seconde = creer(&pool, &s, "3000", "2000").await;
    assert!(premiere < seconde);
    geler(&pool, s.accounts["4000"], true).await;
    geler(&pool, s.accounts["3000"], true).await;
    let l2 = lire(&pool, &s, seconde).await.lines[0].id;
    let changes = vec![
        demande(&pool, &s, premiere, Some("Autre"), vec![]).await,
        demande(
            &pool,
            &s,
            seconde,
            None,
            vec![vat_de(l2, tva(x, VatLineRole::Base, None))],
        )
        .await,
    ];
    let mut tx = pool.begin().await.unwrap();
    let borne_livres = project_reassignment::lock_company_sentinel_in_tx(&mut tx, s.company_id)
        .await
        .unwrap();
    let ctx = Ctx {
        company_id: s.company_id,
        acteur: admin(&s),
        may_acknowledge: true,
        acknowledge: false,
        books_locked_through: borne_livres,
    };
    let err = line_attributes::apply_in_tx(&mut tx, &ctx, &changes)
        .await
        .expect_err("les deux sont gelées");
    tx.rollback().await.unwrap();
    assert_eq!(err.entry_id, seconde, "la TVA parle avant le libellé");
    assert!(
        matches!(err.error, DbError::AccountFrozen { account_id, .. } if account_id == s.accounts["3000"]),
        "{err:?}"
    );
}

/// Deux appels dans deux points de sauvegarde : le second refusé et annulé, le
/// premier écrit et audité.
#[sqlx::test(migrations = "./test-schema")]
async fn deux_appels_dans_deux_points_de_sauvegarde(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let premiere = creer(&pool, &s, "4000", "1000").await;
    let seconde = creer(&pool, &s, "3000", "2000").await;
    geler(&pool, s.accounts["3000"], true).await;
    let a2 = avant_de(&pool, &s, seconde).await;
    let c1 = demande(&pool, &s, premiere, Some("Libellé corrigé"), vec![]).await;
    let c2 = demande(&pool, &s, seconde, Some("Autre"), vec![]).await;

    let mut tx = pool.begin().await.unwrap();
    let borne_livres = project_reassignment::lock_company_sentinel_in_tx(&mut tx, s.company_id)
        .await
        .unwrap();
    let ctx = Ctx {
        company_id: s.company_id,
        acteur: admin(&s),
        may_acknowledge: true,
        acknowledge: false,
        books_locked_through: borne_livres,
    };
    sqlx::query("SAVEPOINT e1").execute(&mut *tx).await.unwrap();
    line_attributes::apply_in_tx(&mut tx, &ctx, &[c1])
        .await
        .expect("première");
    sqlx::query("RELEASE SAVEPOINT e1")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SAVEPOINT e2").execute(&mut *tx).await.unwrap();
    let r = line_attributes::apply_in_tx(&mut tx, &ctx, &[c2]).await;
    assert_eq!(r.expect_err("gelée").entry_id, seconde);
    sqlx::query("ROLLBACK TO SAVEPOINT e2")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(
        lire(&pool, &s, premiere).await.entry.description,
        "Libellé corrigé"
    );
    assert_eq!(audits(&pool, premiere).await.len(), 1);
    rien_d_ecrit(&pool, &s, seconde, &a2).await;
}

// ---------------------------------------------------------------------------
// AC-6 — le compte archivé depuis
// ---------------------------------------------------------------------------

/// Le geste ne juge pas la validité des comptes (C-82-2-19) : une ligne dont le
/// compte a été archivé depuis se recode ; le `PUT` de la même écriture reste
/// refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_d_un_compte_archive_depuis_se_recode(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, s.company_id, "HC1").await;
    let id = creer(&pool, &s, "4000", "1000").await;
    let avant = lire(&pool, &s, id).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(s.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();
    appliquer(
        &pool,
        &s,
        ADMIN,
        demande(
            &pool,
            &s,
            id,
            None,
            vec![vat_de(avant.lines[0].id, tva(x, VatLineRole::Base, None))],
        )
        .await,
    )
    .await
    .expect("recodage sur un compte archivé depuis");

    let relue = lire(&pool, &s, id).await;
    let put = journal_entries::update(
        &pool,
        s.company_id,
        id,
        relue.entry.version,
        admin(&s),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: date(),
            journal: Journal::OD,
            description: "Autre".into(),
            project_id: None,
            lines: vec![
                ligne(s.accounts["4000"], dec!(100), Decimal::ZERO),
                ligne(s.accounts["1000"], Decimal::ZERO, dec!(100)),
            ],
        },
    )
    .await;
    assert!(
        matches!(put, Err(DbError::InactiveOrInvalidAccounts)),
        "le PUT reste refusé sur le compte archivé : {put:?}"
    );
}
