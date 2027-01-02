//! Story 80-5a (#223) — la facture liée à un bail : création sous le verrou du bail,
//! période déjà facturée ou qui en touche une autre, contraintes de la base, natures
//! des lignes, brouillon qui ne change que par ses montants et ses désignations, bail
//! archivé qui occupe encore son objet, concurrence.

use chrono::NaiveDate;
use kesh_core::accounting::{PriceType, VatRounding};
use kesh_core::leases::ChargesRegime;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::lease::{LeaseFields, LeaseWithAmounts, NewLease, NewLeaseAmount};
use kesh_db::entities::{
    Invoice, InvoiceLine, InvoiceUpdate, LeaseKind, LeaseLineNature, LineType, NewCreditNote,
    NewInvoice, NewInvoiceLine,
};
use kesh_db::errors::{DbError, LeaseRefusal, RefusDePeriode};
use kesh_db::repositories::invoices::{self, LienDeBail};
use kesh_db::repositories::{credit_notes, leases};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

struct Monte {
    company_id: i64,
    admin: i64,
    acteur: Acteur,
    contact: i64,
    loyers: i64,
    objet: i64,
}

async fn inserer(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

async fn monter(pool: &MySqlPool) -> Monte {
    let s = seed_accounting_company(pool).await.unwrap();
    let c = s.company_id;
    let contact = inserer(
        pool,
        &format!(
            "INSERT INTO contacts (company_id, contact_type, name, is_client) \
             VALUES ({c}, 'Personne', 'Jean Exemple', TRUE)"
        ),
    )
    .await;
    let loyers = inserer(
        pool,
        &format!(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES ({c}, '3400', 'Loyers', 'Revenue')"
        ),
    )
    .await;
    let immeuble = inserer(
        pool,
        &format!("INSERT INTO buildings (company_id, name) VALUES ({c}, 'Lac 4')"),
    )
    .await;
    let objet = inserer(
        pool,
        &format!(
            "INSERT INTO building_units (building_id, label) VALUES ({immeuble}, 'Appartement 1')"
        ),
    )
    .await;
    Monte {
        company_id: c,
        admin: s.admin_user_id,
        acteur: Acteur::utilisateur(s.admin_user_id),
        contact,
        loyers,
        objet,
    }
}

fn du_au(m: &Monte, debut: NaiveDate, fin: Option<NaiveDate>) -> LeaseFields {
    LeaseFields {
        start_date: debut,
        fixed_term: false,
        end_date: fin,
        due_terms: None,
        notice_months: None,
        termination_terms: None,
        reference_rate: None,
        cpi_at_signature: None,
        last_adjustment_date: None,
        deposit_held: false,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        remark: None,
        billing_months: 1,
        billing_anchor_month: 1,
        standing_order: false,
        rent_account_id: m.loyers,
        vat_code_id: None,
        family_home: false,
        joint_liability: None,
        amounts: vec![NewLeaseAmount {
            valid_from: debut,
            rent_amount: dec!(1500.00),
            charges_regime: ChargesRegime::Included,
            charges_amount: None,
        }],
        parties: Vec::new(),
    }
}

async fn creer_bail(
    pool: &MySqlPool,
    m: &Monte,
    fields: LeaseFields,
) -> Result<LeaseWithAmounts, DbError> {
    let new = NewLease {
        company_id: m.company_id,
        contact_id: m.contact,
        unit_id: m.objet,
        fields,
    };
    leases::create(pool, m.acteur, new).await
}

/// Un bail mensuel dès le 1er janvier 2027, sans fin.
async fn bail(pool: &MySqlPool, m: &Monte) -> LeaseWithAmounts {
    creer_bail(pool, m, du_au(m, d(2027, 1, 1), None))
        .await
        .unwrap()
}

fn ligne(description: &str, unit_price: Decimal, compte: i64) -> NewInvoiceLine {
    NewInvoiceLine {
        description: description.into(),
        quantity: dec!(1),
        unit_price,
        vat_rate: dec!(0),
        revenue_account_id: Some(compte),
        line_type: LineType::Priced,
        vat_code_id: None,
        price_type: PriceType::Net,
    }
}

/// La facture de loyer du bail `id` du `debut` au `fin`, à deux lignes.
fn loyer(
    m: &Monte,
    id: i64,
    version: i32,
    (debut, fin): (NaiveDate, NaiveDate),
) -> (NewInvoice, LienDeBail) {
    (
        NewInvoice {
            company_id: m.company_id,
            contact_id: m.contact,
            date: debut,
            due_date: Some(debut),
            payment_terms: None,
            project_id: None,
            vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE,
            reverse_charge: None,
            lines: vec![
                ligne("Loyer A", dec!(1500), m.loyers),
                ligne("Loyer B", dec!(1500), m.loyers),
            ],
        },
        LienDeBail {
            lease_id: id,
            lease_version: version,
            kind: LeaseKind::Rent,
            period_start: debut,
            period_end: fin,
            natures: vec![Some(LeaseLineNature::Rent); 2],
        },
    )
}

const JANVIER: (u32, u32, u32) = (1, 1, 31);
const FEVRIER: (u32, u32, u32) = (2, 2, 28);

/// Les bornes d'une période de 2027.
fn periode((du, au, jour): (u32, u32, u32)) -> (NaiveDate, NaiveDate) {
    (d(2027, du, 1), d(2027, au, jour))
}

async fn facturer(
    pool: &MySqlPool,
    m: &Monte,
    id: i64,
    version: i32,
    p: (NaiveDate, NaiveDate),
) -> Result<invoices::FactureOuRefus, DbError> {
    let (new, lien) = loyer(m, id, version, p);
    invoices::create_for_lease(pool, m.acteur, new, lien, &[]).await
}

async fn facturer_ok(
    pool: &MySqlPool,
    m: &Monte,
    id: i64,
    p: (NaiveDate, NaiveDate),
) -> (Invoice, Vec<InvoiceLine>) {
    facturer(pool, m, id, 1, p).await.unwrap().unwrap()
}

/// Exige « déjà facturée », vu par le **contrôle**, et rend la facture nommée.
fn exiger_deja_facturee(
    r: Result<invoices::FactureOuRefus, DbError>,
) -> (i64, String, Option<String>) {
    match r {
        Ok(Err(RefusDePeriode::DejaFacturee(Some(f)))) => {
            (f.invoice_id, f.status, f.invoice_number)
        }
        autre => panic!("« déjà facturée », avec sa facture, attendu : {autre:?}"),
    }
}

/// Exige le refus de chevauchement par `bail`, archivé, et sa facture.
fn exiger_occupe<T: std::fmt::Debug>(r: Result<T, DbError>, bail: i64, facture: i64) {
    match r {
        Err(DbError::Lease(LeaseRefusal::UnitOverlap(o))) => {
            assert_eq!((o.lease_id, o.archived_invoice_id), (bail, Some(facture)));
        }
        autre => panic!("chevauchement attendu : {autre:?}"),
    }
}

/// Attend qu'une autre connexion de la base exécute une requête qui commence par
/// `debut` et finit par `fin` : elle attend un verrou.
async fn attendre_la_requete(pool: &MySqlPool, debut: &str, fin: &str) {
    for _ in 0..200 {
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
             WHERE DB = DATABASE() AND ID <> CONNECTION_ID() AND INFO LIKE ? AND INFO LIKE ?",
        )
        .bind(format!("{debut}%"))
        .bind(format!("%{fin}"))
        .fetch_one(pool)
        .await
        .unwrap();
        if n > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("aucune requête « {debut} … {fin} » en attente");
}

/// Insère en SQL direct une facture liée, sans aucun contrôle du dépôt.
async fn facture_sql<'e, E: sqlx::MySqlExecutor<'e>>(
    executor: E,
    m: &Monte,
    bail: i64,
    genre: &str,
    (debut, fin): (NaiveDate, NaiveDate),
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, date, lease_id, lease_kind, \
         lease_period_start, lease_period_end) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(m.company_id)
    .bind(m.contact)
    .bind(debut)
    .bind(bail)
    .bind(genre)
    .bind(debut)
    .bind(fin)
    .execute(executor)
    .await
    .map(|r| r.last_insert_id() as i64)
}

// ---------------------------------------------------------------------------
// Création
// ---------------------------------------------------------------------------

/// Le lien, les natures et leur trace d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn facture_de_loyer_ecrite_avec_son_lien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, lignes) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    assert_eq!(
        (
            f.lease_id,
            f.lease_kind,
            f.lease_period_start,
            f.lease_period_end
        ),
        (
            Some(b.lease.id),
            Some(LeaseKind::Rent),
            Some(d(2027, 1, 1)),
            Some(d(2027, 1, 31))
        )
    );
    assert_eq!(f.status, "draft");
    assert_eq!(f.total_amount, dec!(3000));
    assert!(
        lignes
            .iter()
            .all(|l| l.lease_nature == Some(LeaseLineNature::Rent))
    );
    let audit: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ? \
         AND action = 'invoice.created'",
    )
    .bind(f.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (cle, valeur) in [
        ("leaseId", serde_json::json!(b.lease.id)),
        ("leaseKind", serde_json::json!("rent")),
        ("leasePeriodStart", serde_json::json!("2027-01-01")),
        ("leasePeriodEnd", serde_json::json!("2027-01-31")),
    ] {
        assert_eq!(audit[cle], valeur, "{cle}");
    }
    assert_eq!(audit["lines"][0]["leaseNature"], "rent");
}

/// Une création ordinaire ne pose ni lien ni nature.
#[sqlx::test(migrations = "./test-schema")]
async fn facture_ordinaire_sans_lien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (new, _) = loyer(&m, 0, 1, periode(JANVIER));
    let (f, lignes) = invoices::create(&pool, m.acteur, new).await.unwrap();
    assert_eq!((f.lease_id, f.lease_kind), (None, None));
    assert!(lignes.iter().all(|l| l.lease_nature.is_none()));
}

#[sqlx::test(migrations = "./test-schema")]
async fn deux_creations_successives_de_la_meme_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let r = facturer(&pool, &m, b.lease.id, 1, periode(JANVIER)).await;
    assert_eq!(exiger_deja_facturee(r), (f.id, "draft".into(), None));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
    facturer_ok(&pool, &m, b.lease.id, periode(FEVRIER)).await;
}

/// M2 — février facturé, puis le trimestre de janvier à mars.
#[sqlx::test(migrations = "./test-schema")]
async fn periode_qui_en_chevauche_une_autre_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(FEVRIER)).await;
    sqlx::query("UPDATE leases SET billing_months = 3 WHERE id = ?")
        .bind(b.lease.id)
        .execute(&pool)
        .await
        .unwrap();
    match facturer(&pool, &m, b.lease.id, 1, periode((1, 3, 31))).await {
        Ok(Err(RefusDePeriode::Chevauche(x))) => assert_eq!(
            (x.invoice_id, x.period_start, x.period_end),
            (f.id, d(2027, 2, 1), d(2027, 2, 28))
        ),
        autre => panic!("{autre:?}"),
    }
    // Les périodes voisines passent.
    facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    facturer_ok(&pool, &m, b.lease.id, periode((3, 3, 31))).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn bail_d_une_autre_societe_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let autre = inserer(
        &pool,
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1', 'Independant', 'FR', 'FR')",
    )
    .await;
    let (mut new, lien) = loyer(&m, b.lease.id, 1, periode(JANVIER));
    new.company_id = autre;
    let r = invoices::create_for_lease(&pool, m.acteur, new, lien, &[]).await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
}

/// M4 — la fiche modifiée, puis archivée, depuis le calcul.
#[sqlx::test(migrations = "./test-schema")]
async fn fiche_changee_depuis_le_calcul_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let mut f = du_au(&m, d(2027, 1, 1), None);
    f.standing_order = true;
    leases::update(&pool, m.company_id, b.lease.id, 1, m.acteur, f)
        .await
        .unwrap();
    let r = facturer(&pool, &m, b.lease.id, 1, periode(JANVIER)).await;
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");
    leases::archive(&pool, m.company_id, b.lease.id, 2, m.acteur)
        .await
        .unwrap();
    // Archivée : refusée même à sa version du moment.
    let r = facturer(&pool, &m, b.lease.id, 3, periode(JANVIER)).await;
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");
}

/// D9, M6 — l'avoir annule la facture ; sa période reste facturée.
#[sqlx::test(migrations = "./test-schema")]
async fn periode_annulee_reste_facturee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let numero = valider_puis_annuler(&pool, &m, f.id).await;
    let r = facturer(&pool, &m, b.lease.id, 1, periode(JANVIER)).await;
    assert_eq!(
        exiger_deja_facturee(r),
        (f.id, "cancelled".into(), Some(numero))
    );
}

/// Valide la facture, puis l'annule par un avoir ; rend son numéro.
async fn valider_puis_annuler(pool: &MySqlPool, m: &Monte, facture: i64) -> String {
    let v = invoices::validate_invoice(pool, m.company_id, facture, m.acteur)
        .await
        .unwrap();
    credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: m.company_id,
            invoice_id: facture,
            date: v.invoice.date,
        },
        m.acteur,
    )
    .await
    .unwrap();
    v.invoice.invoice_number.unwrap()
}

/// AC-16 — effacer un brouillon libère sa période ; dévalider, non.
#[sqlx::test(migrations = "./test-schema")]
async fn brouillon_efface_libere_la_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let v = invoices::validate_invoice(&pool, m.company_id, f.id, m.acteur)
        .await
        .unwrap();
    invoices::unvalidate(&pool, m.company_id, f.id, m.acteur, v.invoice.version)
        .await
        .unwrap();
    let r = facturer(&pool, &m, b.lease.id, 1, periode(JANVIER)).await;
    let (id, statut, numero) = exiger_deja_facturee(r);
    assert_eq!((id, statut.as_str()), (f.id, "draft"));
    assert!(numero.is_some(), "une facture dévalidée garde son numéro");

    let (g, _) = facturer_ok(&pool, &m, b.lease.id, periode(FEVRIER)).await;
    invoices::delete(&pool, m.company_id, g.id, m.admin)
        .await
        .unwrap();
    facturer_ok(&pool, &m, b.lease.id, periode(FEVRIER)).await;
}

// ---------------------------------------------------------------------------
// La base
// ---------------------------------------------------------------------------

/// M1 — la contrainte seule ; et sa traduction, quand elle voit le doublon que le
/// contrôle ne voit pas (une facture de même début rangée hors de la période).
#[sqlx::test(migrations = "./test-schema")]
async fn la_base_refuse_deux_loyers_au_meme_debut(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    facture_sql(&pool, &m, b, "rent", periode(JANVIER))
        .await
        .unwrap();
    let e = facture_sql(&pool, &m, b, "rent", periode((1, 3, 31)))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("uq_invoices_lease_rent"), "{e}");
}

/// M5 — un loyer et un décompte au même début.
#[sqlx::test(migrations = "./test-schema")]
async fn la_base_admet_un_loyer_et_un_decompte_au_meme_debut(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    for genre in ["rent", "statement", "statement"] {
        facture_sql(&pool, &m, b, genre, periode(JANVIER))
            .await
            .unwrap();
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn quatre_colonnes_ou_aucune(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let id = facture_sql(&pool, &m, b, "rent", periode(JANVIER))
        .await
        .unwrap();
    for faux in [
        "lease_id = NULL",
        "lease_kind = NULL",
        "lease_period_start = NULL",
        "lease_period_end = NULL",
        "lease_kind = 'Rent'",
        "lease_kind = 'autre'",
        "lease_period_end = '2026-12-31'",
    ] {
        let r = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE invoices SET {faux} WHERE id = ?"
        )))
        .bind(id)
        .execute(&pool)
        .await;
        assert!(r.is_err(), "{faux}");
    }
    sqlx::query(
        "UPDATE invoices SET lease_id = NULL, lease_kind = NULL, lease_period_start = NULL, \
         lease_period_end = NULL WHERE id = ?",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
}

/// Une nature se compare à l'octet près, et ne va que sur une ligne chiffrée.
#[sqlx::test(migrations = "./test-schema")]
async fn nature_sur_un_commentaire_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let id = facture_sql(&pool, &m, b, "rent", periode(JANVIER))
        .await
        .unwrap();
    let mut position = 0;
    let mut ligne = async |line_type: &str, nature: &str| {
        position += 1;
        sqlx::query(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
             vat_rate, line_total, line_type, lease_nature) VALUES (?, ?, 'x', ?, 0, 0, 0, ?, ?)",
        )
        .bind(id)
        .bind(position)
        .bind(i32::from(line_type == "priced"))
        .bind(line_type)
        .bind(nature)
        .execute(&pool)
        .await
    };
    let e = ligne("comment", "rent").await.unwrap_err();
    assert!(
        e.to_string()
            .contains("chk_invoice_lines_unpriced_no_lease_nature"),
        "{e}"
    );
    let e = ligne("priced", "Rent").await.unwrap_err();
    assert!(
        e.to_string().contains("chk_invoice_lines_lease_nature"),
        "{e}"
    );
    for nature in [
        "rent",
        "advance",
        "flat",
        "statement_charges",
        "statement_balance",
        "statement_consumption",
    ] {
        ligne("priced", nature).await.expect(nature);
    }
}

/// AC-8 — une valeur que l'entité ne connaît pas est une erreur, jamais ignorée.
#[test]
fn genre_et_nature_inconnus_refuses() {
    assert_eq!("rent".parse(), Ok(LeaseKind::Rent));
    assert_eq!("statement".parse(), Ok(LeaseKind::Statement));
    assert!("Rent".parse::<LeaseKind>().is_err());
    for nature in [
        "rent",
        "advance",
        "flat",
        "statement_charges",
        "statement_balance",
        "statement_consumption",
    ] {
        let lue: LeaseLineNature = nature.parse().unwrap();
        assert_eq!(lue.as_str(), nature);
        assert_eq!(serde_json::to_value(lue).unwrap(), nature);
    }
    assert!("autre".parse::<LeaseLineNature>().is_err());
}

// ---------------------------------------------------------------------------
// Modifier le brouillon
// ---------------------------------------------------------------------------

/// Les champs d'une facture, tels quels.
fn inchange(f: &Invoice, lignes: &[InvoiceLine]) -> InvoiceUpdate {
    InvoiceUpdate {
        contact_id: f.contact_id,
        date: f.date,
        due_date: f.due_date,
        payment_terms: f.payment_terms.clone(),
        project_id: f.project_id,
        reverse_charge: f.reverse_charge,
        lines: lignes
            .iter()
            .map(|l| NewInvoiceLine {
                description: l.description.clone(),
                quantity: l.quantity,
                unit_price: l.unit_price,
                vat_rate: l.vat_rate,
                revenue_account_id: l.revenue_account_id,
                line_type: l.line_type,
                vat_code_id: l.vat_code_id,
                price_type: l.price_type,
            })
            .collect(),
    }
}

/// D11, M15 — montant et désignation se modifient, les natures restent.
#[sqlx::test(migrations = "./test-schema")]
async fn natures_gardees_apres_modification(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, lignes) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    // Une nature différente au second rang : elle se réapplique **par position**.
    sqlx::query("UPDATE invoice_lines SET lease_nature = 'advance' WHERE id = ?")
        .bind(lignes[1].id)
        .execute(&pool)
        .await
        .unwrap();
    let mut c = inchange(&f, &lignes);
    c.lines[0].unit_price = dec!(1400);
    c.lines[1].description = "Loyer B, réduit".into();
    let (apres, neuves) = invoices::update(&pool, m.company_id, f.id, f.version, m.acteur, c)
        .await
        .unwrap();
    assert_eq!(apres.version, f.version + 1);
    assert_eq!(apres.total_amount, dec!(2900));
    assert_eq!(neuves[1].description, "Loyer B, réduit");
    let natures: Vec<_> = neuves.iter().map(|l| l.lease_nature).collect();
    assert_eq!(
        natures,
        [Some(LeaseLineNature::Rent), Some(LeaseLineNature::Advance)]
    );
    assert_eq!(apres.lease_id, Some(b.lease.id), "le lien reste");
}

/// AC-14 — chaque champ verrouillé, nommé avec le rang de sa ligne.
#[sqlx::test(migrations = "./test-schema")]
async fn chaque_champ_verrouille_est_nomme(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, lignes) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let code = inserer(
        &pool,
        &format!(
            "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective) \
             VALUES ({}, 'V1', 'Vente 1', 'sale', TRUE)",
            m.company_id
        ),
    )
    .await;
    sqlx::query("UPDATE invoice_lines SET vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(lignes[1].id)
        .execute(&pool)
        .await
        .unwrap();
    let mut base = inchange(&f, &lignes);
    base.lines[1].vat_code_id = Some(code);

    type Cas = (&'static str, Option<usize>, fn(&mut InvoiceUpdate));
    let cas: [Cas; 14] = [
        ("contactId", None, |c| c.contact_id += 1),
        ("date", None, |c| c.date = d(2027, 1, 2)),
        ("dueDate", None, |c| c.due_date = None),
        ("paymentTerms", None, |c| {
            c.payment_terms = Some("30 jours".into())
        }),
        // Un projet inconnu est refusé avant : seul son retrait se juge ici.
        ("reverseCharge", None, |c| c.reverse_charge = Some(true)),
        ("lines", None, |c| {
            c.lines.pop();
        }),
        ("lines", None, |c| c.lines.push(c.lines[0].clone())),
        ("lineType", Some(1), |c| {
            c.lines[0] = NewInvoiceLine {
                description: "Texte".into(),
                quantity: dec!(0),
                unit_price: dec!(0),
                revenue_account_id: None,
                line_type: LineType::Comment,
                ..c.lines[0].clone()
            }
        }),
        ("quantity", Some(2), |c| c.lines[1].quantity = dec!(2)),
        ("revenueAccountId", Some(2), |c| {
            c.lines[1].revenue_account_id = None
        }),
        ("vatCodeId", Some(2), |c| c.lines[1].vat_code_id = None),
        ("vatCodeId", Some(2), |c| {
            c.lines[1].vat_code_id = c.lines[1].vat_code_id.map(|x| x + 1)
        }),
        ("vatRate", Some(1), |c| c.lines[0].vat_rate = dec!(8.10)),
        ("priceType", Some(1), |c| {
            c.lines[0].price_type = PriceType::Gross
        }),
    ];
    for (champ, rang, changer) in cas {
        let mut c = base.clone();
        changer(&mut c);
        let r = invoices::update(&pool, m.company_id, f.id, f.version, m.acteur, c).await;
        match r {
            Err(DbError::Lease(LeaseRefusal::InvoiceFieldLocked { field, line })) => {
                assert_eq!((field, line), (champ, rang));
            }
            autre => panic!("{champ} : {autre:?}"),
        }
    }
    // Le corps inchangé passe, sans rien écrire.
    let (meme, _) = invoices::update(&pool, m.company_id, f.id, f.version, m.acteur, base)
        .await
        .unwrap();
    assert_eq!(meme.version, f.version);
}

/// M16 — la date d'un brouillon lié ne se change pas ; celle d'un autre, si.
#[sqlx::test(migrations = "./test-schema")]
async fn date_d_un_brouillon_lie_verrouillee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, lignes) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let mut c = inchange(&f, &lignes);
    c.date = d(2027, 1, 15);
    let r = invoices::update(&pool, m.company_id, f.id, f.version, m.acteur, c).await;
    assert!(
        matches!(
            r,
            Err(DbError::Lease(LeaseRefusal::InvoiceFieldLocked {
                field: "date",
                line: None
            }))
        ),
        "{r:?}"
    );
    let (new, _) = loyer(&m, 0, 1, periode(JANVIER));
    let (g, lignes) = invoices::create(&pool, m.acteur, new).await.unwrap();
    let mut c = inchange(&g, &lignes);
    c.date = d(2027, 1, 15);
    invoices::update(&pool, m.company_id, g.id, g.version, m.acteur, c)
        .await
        .unwrap();
}

/// D15 — une ligne sans code en reçoit un, et prend son taux.
#[sqlx::test(migrations = "./test-schema")]
async fn code_pose_sur_une_ligne_sans_code(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, lignes) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let code = inserer(
        &pool,
        &format!(
            "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective) \
             VALUES ({}, 'V1', 'Vente 1', 'sale', TRUE)",
            m.company_id
        ),
    )
    .await;
    let mut c = inchange(&f, &lignes);
    c.lines[0].vat_code_id = Some(code);
    c.lines[0].vat_rate = dec!(8.10);
    let (_, neuves) = invoices::update(&pool, m.company_id, f.id, f.version, m.acteur, c)
        .await
        .unwrap();
    assert_eq!(neuves[0].vat_code_id, Some(code));
    assert_eq!(neuves[1].vat_code_id, None);
}

/// D12 — le loyer change sur la fiche : la facture garde le sien.
#[sqlx::test(migrations = "./test-schema")]
async fn montant_change_ne_touche_pas_la_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    let mut champs = du_au(&m, d(2027, 1, 1), None);
    champs.amounts[0].rent_amount = dec!(1700);
    leases::update(&pool, m.company_id, b.lease.id, 1, m.acteur, champs)
        .await
        .expect("une ligne facturée se change");
    let relue = invoices::find_by_id(&pool, m.company_id, f.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (relue.total_amount, relue.version),
        (f.total_amount, f.version)
    );
}

// ---------------------------------------------------------------------------
// Le bail archivé qui a une facture (D13)
// ---------------------------------------------------------------------------

/// M18 — les trois gestes : création, `PUT` qui déplace les dates, réactivation. Le
/// refus nomme la facture à la période la plus ancienne, non la première écrite.
#[sqlx::test(migrations = "./test-schema")]
async fn bail_archive_et_facture_bloque_son_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Un bail de 2025, archivé sans facture : il se réactivera sur 2027.
    let ancien = creer_bail(&pool, &m, du_au(&m, d(2025, 1, 1), None))
        .await
        .unwrap()
        .lease
        .id;
    leases::archive(&pool, m.company_id, ancien, 1, m.acteur)
        .await
        .unwrap();
    // Un bail de 2026, actif, qu'un `PUT` allongera.
    let de_2026 = du_au(&m, d(2026, 1, 1), Some(d(2026, 12, 31)));
    let court = creer_bail(&pool, &m, de_2026).await.unwrap().lease.id;

    let b = bail(&pool, &m).await.lease.id;
    facturer_ok(&pool, &m, b, periode(FEVRIER)).await;
    let (premiere, _) = facturer_ok(&pool, &m, b, periode(JANVIER)).await;
    for f in invoices::list_all_by_company(&pool, m.company_id)
        .await
        .unwrap()
    {
        invoices::validate_invoice(&pool, m.company_id, f.id, m.acteur)
            .await
            .unwrap();
    }
    leases::archive(&pool, m.company_id, b, 1, m.acteur)
        .await
        .unwrap();

    let neuf = creer_bail(&pool, &m, du_au(&m, d(2027, 6, 1), None)).await;
    exiger_occupe(neuf, b, premiere.id);
    let long = du_au(&m, d(2026, 1, 1), None);
    let r = leases::update(&pool, m.company_id, court, 1, m.acteur, long).await;
    exiger_occupe(r, b, premiere.id);
    leases::archive(&pool, m.company_id, court, 1, m.acteur)
        .await
        .unwrap();
    let r = leases::reactivate(&pool, m.company_id, ancien, 2, m.acteur).await;
    exiger_occupe(r, b, premiere.id);

    // Le bail archivé lui-même se réactive : il ne se bloque pas.
    leases::reactivate(&pool, m.company_id, b, 2, m.acteur)
        .await
        .unwrap();
}

/// M19 — un brouillon suffit ; effacé, l'objet est libre.
#[sqlx::test(migrations = "./test-schema")]
async fn bail_archive_avec_brouillon_bloque_son_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let (f, _) = facturer_ok(&pool, &m, b, periode(JANVIER)).await;
    leases::archive(&pool, m.company_id, b, 1, m.acteur)
        .await
        .unwrap();
    let r = creer_bail(&pool, &m, du_au(&m, d(2027, 1, 1), None)).await;
    exiger_occupe(r, b, f.id);
}

#[sqlx::test(migrations = "./test-schema")]
async fn brouillon_efface_libere_l_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let (f, _) = facturer_ok(&pool, &m, b, periode(JANVIER)).await;
    leases::archive(&pool, m.company_id, b, 1, m.acteur)
        .await
        .unwrap();
    invoices::delete(&pool, m.company_id, f.id, m.admin)
        .await
        .unwrap();
    bail(&pool, &m).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn bail_archive_libere_par_l_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let (f, _) = facturer_ok(&pool, &m, b, periode(JANVIER)).await;
    leases::archive(&pool, m.company_id, b, 1, m.acteur)
        .await
        .unwrap();
    valider_puis_annuler(&pool, &m, f.id).await;
    bail(&pool, &m).await;
}

/// Le premier bail en conflit par date d'entrée, archivé ou non.
#[sqlx::test(migrations = "./test-schema")]
async fn le_premier_bail_en_conflit_l_emporte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let archive = creer_bail(&pool, &m, du_au(&m, d(2027, 1, 1), Some(d(2027, 1, 31))))
        .await
        .unwrap()
        .lease
        .id;
    let (f, _) = facturer_ok(&pool, &m, archive, periode(JANVIER)).await;
    leases::archive(&pool, m.company_id, archive, 1, m.acteur)
        .await
        .unwrap();
    let actif = creer_bail(&pool, &m, du_au(&m, d(2027, 2, 1), Some(d(2027, 12, 31))))
        .await
        .unwrap()
        .lease
        .id;
    let r = creer_bail(&pool, &m, du_au(&m, d(2027, 1, 15), None)).await;
    exiger_occupe(r, archive, f.id);
    match creer_bail(&pool, &m, du_au(&m, d(2027, 2, 1), None)).await {
        Err(DbError::Lease(LeaseRefusal::UnitOverlap(o))) => {
            assert_eq!((o.lease_id, o.archived_invoice_id), (actif, None));
        }
        autre => panic!("{autre:?}"),
    }
}

// ---------------------------------------------------------------------------
// Concurrence
// ---------------------------------------------------------------------------

/// Lance `create_for_lease` de janvier, à la version 1 de la fiche.
fn lancer(
    pool: &MySqlPool,
    m: &Monte,
    bail: i64,
) -> tokio::task::JoinHandle<Result<invoices::FactureOuRefus, DbError>> {
    let (new, lien) = loyer(m, bail, 1, periode(JANVIER));
    let (pool, acteur) = (pool.clone(), m.acteur);
    tokio::spawn(async move { invoices::create_for_lease(&pool, acteur, new, lien, &[]).await })
}

/// Une première transaction tient le bail et a inséré ; la seconde attend, puis rend
/// le refus typé, avec la facture de la première.
#[sqlx::test(migrations = "./test-schema")]
async fn deux_preparations_simultanees(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM leases WHERE id = ? FOR UPDATE")
        .bind(b)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let f = facture_sql(&mut *a, &m, b, "rent", periode(JANVIER))
        .await
        .unwrap();
    let tache = lancer(&pool, &m, b);
    attendre_la_requete(&pool, "SELECT active, version FROM leases", "FOR UPDATE").await;
    assert!(!tache.is_finished());
    a.commit().await.unwrap();
    assert_eq!(
        exiger_deja_facturee(tache.await.unwrap()),
        (f, "draft".into(), None)
    );
}

/// M3 — la fiche change dans une transaction non validée : la création **attend**,
/// puis voit la version neuve.
#[sqlx::test(migrations = "./test-schema")]
async fn changement_de_periodicite_pendant_une_preparation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await.lease.id;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("UPDATE leases SET billing_months = 3, version = version + 1 WHERE id = ?")
        .bind(b)
        .execute(&mut *a)
        .await
        .unwrap();
    let mut tache = lancer(&pool, &m, b);
    // La création ne finit pas tant que la fiche est tenue.
    let attente = tokio::time::timeout(std::time::Duration::from_secs(2), &mut tache).await;
    assert!(attente.is_err(), "elle doit attendre : {attente:?}");
    a.commit().await.unwrap();
    let r = tache.await.unwrap();
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");
}

/// M20 — le bail A, archivé et sans facture, reçoit un brouillon dans une transaction
/// non validée qui tient l'objet ; la création de B, déjà en attente (son instantané
/// ouvert), le voit une fois validé.
#[sqlx::test(migrations = "./test-schema")]
async fn brouillon_du_bail_archive_vu_apres_l_attente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let archive = bail(&pool, &m).await.lease.id;
    leases::archive(&pool, m.company_id, archive, 1, m.acteur)
        .await
        .unwrap();
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM building_units WHERE id = ? FOR UPDATE")
        .bind(m.objet)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let f = facture_sql(&mut *a, &m, archive, "rent", periode(JANVIER))
        .await
        .unwrap();
    let neuf = NewLease {
        company_id: m.company_id,
        contact_id: m.contact,
        unit_id: m.objet,
        fields: du_au(&m, d(2027, 1, 1), None),
    };
    let (pool2, acteur) = (pool.clone(), m.acteur);
    let tache = tokio::spawn(async move { leases::create(&pool2, acteur, neuf).await });
    attendre_la_requete(&pool, "SELECT u.active FROM building_units", "FOR UPDATE").await;
    assert!(!tache.is_finished());
    a.commit().await.unwrap();
    exiger_occupe(tache.await.unwrap(), archive, f);
}

// ---------------------------------------------------------------------------
// La périodicité (Story 80-5a-bis)
// ---------------------------------------------------------------------------

/// Enregistre la fiche avec une autre périodicité.
async fn changer_la_periodicite(
    pool: &MySqlPool,
    m: &Monte,
    bail: &LeaseWithAmounts,
    (mois, ancre): (i8, i8),
) -> Result<LeaseWithAmounts, DbError> {
    let mut f = du_au(m, bail.lease.start_date, bail.lease.end_date);
    f.billing_months = mois;
    f.billing_anchor_month = ancre;
    modifier(pool, m, bail, f).await
}

async fn modifier(
    pool: &MySqlPool,
    m: &Monte,
    bail: &LeaseWithAmounts,
    f: LeaseFields,
) -> Result<LeaseWithAmounts, DbError> {
    let (id, version) = (bail.lease.id, bail.lease.version);
    leases::update(pool, m.company_id, id, version, m.acteur, f).await
}

/// Exige le refus de périodicité, et le dernier jour facturé qu'il nomme.
fn exiger_hors_limite(r: Result<LeaseWithAmounts, DbError>, facture_jusqu_au: NaiveDate) {
    match r {
        Err(DbError::Lease(refus)) => {
            assert_eq!(refus.code(), "LEASE_PERIODICITY_NOT_AT_BOUNDARY");
            assert!(
                format!("{refus:?}").contains(&facture_jusqu_au.to_string()),
                "{refus:?}"
            );
        }
        autre => panic!("refus de périodicité attendu : {autre:?}"),
    }
}

/// M1 — janvier facturé : aucune grille qui ne reprend pas au 1er février.
#[sqlx::test(migrations = "./test-schema")]
async fn periodicite_changee_hors_limite_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    for periodicite in [(3, 1), (6, 1), (12, 1), (3, 3)] {
        let r = changer_la_periodicite(&pool, &m, &b, periodicite).await;
        exiger_hors_limite(r, d(2027, 1, 31));
    }
    // L'ancrage seul, sur un trimestre facturé.
    let en_trimestre = "UPDATE leases SET billing_months = 3";
    sqlx::query(en_trimestre).execute(&pool).await.unwrap();
    sqlx::query("UPDATE invoices SET lease_period_end = '2027-03-31' WHERE id = ?")
        .bind(f.id)
        .execute(&pool)
        .await
        .unwrap();
    let r = changer_la_periodicite(&pool, &m, &b, (3, 2)).await;
    exiger_hors_limite(r, d(2027, 3, 31));
}

/// Sans facture, tout changement ; après, à une limite de la nouvelle grille. Une fiche
/// qui garde sa périodicité se modifie toujours.
#[sqlx::test(migrations = "./test-schema")]
async fn periodicite_changee_a_la_limite_acceptee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let b = changer_la_periodicite(&pool, &m, &b, (3, 3)).await.unwrap();
    let b = changer_la_periodicite(&pool, &m, &b, (1, 1)).await.unwrap();
    for mois in [JANVIER, FEVRIER] {
        facturer(&pool, &m, b.lease.id, b.lease.version, periode(mois))
            .await
            .unwrap()
            .unwrap();
    }
    // Le 1er mars commence un trimestre ancré en décembre.
    let b = changer_la_periodicite(&pool, &m, &b, (3, 12))
        .await
        .unwrap();
    assert_eq!(
        (b.lease.billing_months, b.lease.billing_anchor_month),
        (3, 12)
    );
    // D'un trimestre au mois : toute limite convient.
    let b = changer_la_periodicite(&pool, &m, &b, (1, 1)).await.unwrap();
    // Un autre champ seul, dans une grille que le 1er mars ne suit pas : rien à juger.
    sqlx::query("UPDATE leases SET billing_months = 3, billing_anchor_month = 1")
        .execute(&pool)
        .await
        .unwrap();
    let mut f = du_au(&m, d(2027, 1, 1), None);
    f.billing_months = 3;
    f.remark = Some("Clé rendue".into());
    modifier(&pool, &m, &b, f).await.unwrap();
}

/// M26 — un loyer facturé dans une transaction non validée qui tient l'objet : le
/// changement de périodicité, déjà en attente (son instantané ouvert), le voit une fois
/// validé.
#[sqlx::test(migrations = "./test-schema")]
async fn periodicite_juge_la_facture_nee_pendant_l_attente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM building_units WHERE id = ? FOR UPDATE")
        .bind(m.objet)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    facture_sql(&mut *a, &m, b.lease.id, "rent", periode(JANVIER))
        .await
        .unwrap();
    let mut f = du_au(&m, b.lease.start_date, b.lease.end_date);
    (f.billing_months, f.billing_anchor_month) = (3, 1);
    let (pool2, acteur, societe) = (pool.clone(), m.acteur, m.company_id);
    let (id, version) = (b.lease.id, b.lease.version);
    let tache =
        tokio::spawn(async move { leases::update(&pool2, societe, id, version, acteur, f).await });
    attendre_la_requete(&pool, "SELECT u.active FROM building_units", "FOR UPDATE").await;
    assert!(!tache.is_finished());
    a.commit().await.unwrap();
    exiger_hors_limite(tache.await.unwrap(), d(2027, 1, 31));
}

/// M9 — la dernière facture, annulée par un avoir, compte comme les autres.
#[sqlx::test(migrations = "./test-schema")]
async fn periodicite_apres_une_facture_annulee_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = bail(&pool, &m).await;
    let (f, _) = facturer_ok(&pool, &m, b.lease.id, periode(JANVIER)).await;
    valider_puis_annuler(&pool, &m, f.id).await;
    let r = changer_la_periodicite(&pool, &m, &b, (3, 1)).await;
    exiger_hors_limite(r, d(2027, 1, 31));
}
