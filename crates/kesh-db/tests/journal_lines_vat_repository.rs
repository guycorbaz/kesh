//! Story tva1-4a (AC-3, AC-4, AC-6, AC-7) — la ligne d'écriture codée et le
//! code TVA par défaut d'un compte, côté dépôt, sur le squash :
//!
//! - transport : une ligne codée s'écrit et se relit à l'identique ; un `PUT`
//!   qui la reprend la garde codée, un `PUT` qui ne change qu'un code n'est pas
//!   un no-op, un `PUT` dont la ligne omet `vat` l'écrit sans code (audit
//!   `before` / `after`) ; une contre-passation recopie les codes ; l'audit
//!   d'une écriture sans TVA ne porte pas de clé `vat` ;
//! - défaut d'un compte : refus dans l'ordre (inconnu ou d'une autre société,
//!   inactif sauf s'il est déjà le défaut, compte de TVA), `details`
//!   (`account_id`) à la modification seulement, absent = inchangé, retrait,
//!   audit `defaultVatCodeId` (`null` compris), aucune ligne touchée ;
//! - emplois et intégrité : `references_of_in_tx` compte les lignes et les
//!   défauts ; les messages 1451 / 1452 dont dépend la traduction.
//!
//! Fixtures fictives.

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    AccountRole, AccountType, AccountUpdate, DefaultVatCodeChange, LineVat, NewAccount,
    NewJournalEntry, NewJournalEntryLine, VatLineRole,
};
use kesh_db::errors::{DbError, VatCodeReferenceReason};
use kesh_db::repositories::{accounts, journal_entries, vat_codes};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Code TVA de la société, actif ou non ; rend son identifiant.
///
/// **Hors champ** (genre `outside`, chiffre 900, sans catégorie) depuis la Story
/// tva1-4b, et le compte 1100 — où ces tests passent la ligne de TVA — reçoit le
/// rôle d'impôt préalable : la société n'est pas assujettie, et les contrôles de
/// fond refuseraient un code imposable (rang 3) ou une ligne de TVA hors compte
/// de TVA (rang 6). Ce fichier éprouve le transport, non les contrôles.
async fn code(pool: &MySqlPool, company_id: i64, code: &str, actif: bool) -> i64 {
    sqlx::query(
        "UPDATE accounts SET role = 'VatRecoverable' WHERE company_id = ? AND number = '1100'",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .bind(actif)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn tva(code_id: i64, role: VatLineRole, group: i16, base: Option<Decimal>) -> Option<LineVat> {
    Some(LineVat {
        code_id,
        role,
        group,
        base_amount: base,
        activity_id: None,
    })
}

fn ligne(
    account_id: i64,
    debit: Decimal,
    credit: Decimal,
    vat: Option<LineVat>,
) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat,
    }
}

/// Une vente codée : charge 4000 au débit 100 (base), TVA 8.10 sur 1100 avec
/// base déclarée, contrepartie 1000 au crédit 108.10.
fn corps_code(s: &SeededCompany, x: i64, description: &str) -> NewJournalEntry {
    NewJournalEntry {
        company_id: s.company_id,
        entry_date: d(2026, 3, 1),
        journal: Journal::OD,
        description: description.into(),
        project_id: None,
        lines: vec![
            ligne(
                s.accounts["4000"],
                dec!(100),
                dec!(0),
                tva(x, VatLineRole::Base, 1, None),
            ),
            ligne(
                s.accounts["1100"],
                dec!(8.10),
                dec!(0),
                tva(x, VatLineRole::Tax, 1, Some(dec!(100))),
            ),
            ligne(s.accounts["1000"], dec!(0), dec!(108.10), None),
        ],
    }
}

fn sans_tva(mut corps: NewJournalEntry) -> NewJournalEntry {
    for l in &mut corps.lines {
        l.vat = None;
    }
    corps
}

async fn audit_details(pool: &MySqlPool, action: &str, entity_id: i64) -> serde_json::Value {
    let s: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_str(&s).unwrap()
}

// ---------------------------------------------------------------------------
// Transport des attributs TVA (AC-3, AC-6)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_codee_s_ecrit_et_se_relit(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    let e = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        corps_code(&s, x, "codée"),
    )
    .await
    .unwrap();
    let relue = journal_entries::find_by_id(&pool, s.company_id, e.entry.id)
        .await
        .unwrap()
        .unwrap();
    let vats: Vec<Option<LineVat>> = relue.lines.iter().map(|l| l.vat()).collect();
    assert_eq!(
        vats,
        vec![
            tva(x, VatLineRole::Base, 1, None),
            tva(x, VatLineRole::Tax, 1, Some(dec!(100))),
            None
        ]
    );
    // L'audit de création porte `vat` sur les lignes codées seulement.
    let audit = audit_details(&pool, "journal_entry.created", e.entry.id).await;
    let lignes = audit["lines"].as_array().expect("lines");
    assert_eq!(
        lignes[1]["vat"],
        serde_json::json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": "100.0000" })
    );
    assert!(lignes[2].get("vat").is_none(), "{audit}");
}

/// AC-3 — l'audit d'une écriture sans TVA est celui d'avant la story : aucune
/// clé `vat`, ni dans la ligne ni ailleurs.
#[sqlx::test(migrations = "./test-schema")]
async fn l_audit_d_une_ecriture_sans_tva_ne_change_pas(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    let e = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        sans_tva(corps_code(&s, x, "sans")),
    )
    .await
    .unwrap();
    let audit = audit_details(&pool, "journal_entry.created", e.entry.id).await;
    for l in audit["lines"].as_array().unwrap() {
        let cles: Vec<&String> = l.as_object().unwrap().keys().collect();
        assert_eq!(
            cles,
            vec!["accountId", "credit", "debit", "lineOrder", "projectId"],
            "{audit}"
        );
    }
}

/// AC-3 — un `PUT` qui reprend une ligne codée la rend codée à l'identique
/// (no-op) ; un `PUT` qui ne change qu'un code n'est PAS un no-op ; un `PUT`
/// dont les lignes omettent `vat` les écrit sans code, audit `before` / `after`.
#[sqlx::test(migrations = "./test-schema")]
async fn un_put_qui_reprend_une_ligne_codee_la_garde_codee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    let y = code(&pool, s.company_id, "Y", true).await;
    let acteur = Acteur::utilisateur(s.admin_user_id);
    let e = journal_entries::create(&pool, s.fiscal_year_id, acteur, corps_code(&s, x, "put"))
        .await
        .unwrap();
    let v0 = e.entry.version;

    // Même corps : no-op, version inchangée, lignes codées à l'identique.
    let meme = journal_entries::update(
        &pool,
        s.company_id,
        e.entry.id,
        v0,
        acteur,
        corps_code(&s, x, "put"),
    )
    .await
    .unwrap();
    assert_eq!(meme.entry.version, v0, "no-op attendu");
    assert_eq!(
        meme.lines[1].vat(),
        tva(x, VatLineRole::Tax, 1, Some(dec!(100)))
    );

    // Seul le code change (sur les deux lignes du groupe : depuis la tva1-4b,
    // un groupe ne porte qu'un code, rang 9) : écrit, version + 1, le code neuf
    // est relu.
    let autre = corps_code(&s, y, "put");
    let change = journal_entries::update(&pool, s.company_id, e.entry.id, v0, acteur, autre)
        .await
        .unwrap();
    assert_eq!(
        change.entry.version,
        v0 + 1,
        "un code changé n'est pas un no-op"
    );
    assert_eq!(change.lines[0].vat(), tva(y, VatLineRole::Base, 1, None));
    assert_eq!(
        change.lines[1].vat(),
        tva(y, VatLineRole::Tax, 1, Some(dec!(100)))
    );

    // Lignes sans `vat` : écrites sans code (C-4a-p3-2), audit montrant le retrait.
    let retire = journal_entries::update(
        &pool,
        s.company_id,
        e.entry.id,
        v0 + 1,
        acteur,
        sans_tva(corps_code(&s, x, "put")),
    )
    .await
    .unwrap();
    assert!(
        retire
            .lines
            .iter()
            .all(|l| l.vat().is_none() && l.vat_code_id.is_none())
    );
    let audit = audit_details(&pool, "journal_entry.updated", e.entry.id).await;
    assert_eq!(
        audit["before"]["lines"][0]["vat"]["codeId"],
        serde_json::json!(y)
    );
    assert!(audit["after"]["lines"][0].get("vat").is_none(), "{audit}");
}

/// AC-6 (C-4-10) — la contre-passation recopie code, rôle, groupe et base,
/// débit et crédit permutés.
#[sqlx::test(migrations = "./test-schema")]
async fn la_contre_passation_recopie_les_codes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    let acteur = Acteur::utilisateur(s.admin_user_id);
    let e = journal_entries::create(&pool, s.fiscal_year_id, acteur, corps_code(&s, x, "cp"))
        .await
        .unwrap();
    let inverse = journal_entries::reverse(&pool, s.company_id, e.entry.id, acteur, d(2026, 6, 1))
        .await
        .unwrap();
    assert_eq!(inverse.lines.len(), 3);
    for (o, r) in e.lines.iter().zip(inverse.lines.iter()) {
        assert_eq!((r.debit, r.credit), (o.credit, o.debit));
        assert_eq!(r.vat(), o.vat());
    }
}

/// AC-5 (revue de code P1, L4) — une ligne **en devise** peut être codée : les
/// treize paramètres de l'`INSERT` de la branche « devise » (`insert_lines`)
/// relisent à l'identique la partie devise **et** la partie TVA, et la
/// contre-passation recopie les deux. `vat_base_amount` est en CHF.
#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_en_devise_codee_s_ecrit_se_relit_et_se_contre_passe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE fiscal_years SET multi_currency = TRUE WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let usd: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency, role) \
         VALUES (?, '1020', 'Compte USD', 'Asset', 'USD', 'VatPayable')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let x = code(&pool, s.company_id, "X", true).await;
    let acteur = Acteur::utilisateur(s.admin_user_id);
    let mut ligne_usd = ligne(
        usd,
        dec!(9.12),
        dec!(0),
        tva(x, VatLineRole::Tax, 2, Some(dec!(8))),
    );
    ligne_usd.foreign = Some(kesh_db::entities::ForeignAmount {
        declared_currency: None,
        amount: dec!(10),
        rate: dec!(0.912),
        source: Some(kesh_db::entities::RateProvenance::Manual),
        rate_derived: false,
    });
    let e = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        acteur,
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: d(2026, 3, 15),
            journal: Journal::OD,
            description: "devise codée".into(),
            project_id: None,
            lines: vec![
                ligne_usd,
                ligne(s.accounts["3000"], dec!(0), dec!(9.12), None),
            ],
        },
    )
    .await
    .unwrap();
    let relue = journal_entries::find_by_id(&pool, s.company_id, e.entry.id)
        .await
        .unwrap()
        .unwrap();
    let l = &relue.lines[0];
    assert_eq!(l.vat(), tva(x, VatLineRole::Tax, 2, Some(dec!(8))));
    let f = l.foreign().expect("partie devise relue");
    assert_eq!(
        (f.currency.as_str(), f.amount, f.rate),
        ("USD", dec!(10), dec!(0.912))
    );
    // La provenance du cours (`rate_source`) est relue elle aussi.
    assert_eq!(f.source, kesh_db::entities::RateProvenance::Manual);
    assert_eq!(relue.lines[1].vat(), None);
    assert!(relue.lines[1].foreign().is_none());

    let inverse = journal_entries::reverse(&pool, s.company_id, e.entry.id, acteur, d(2026, 6, 1))
        .await
        .unwrap();
    assert_eq!(inverse.lines[0].vat(), l.vat());
    assert_eq!(inverse.lines[0].foreign(), l.foreign());
    assert_eq!(
        (inverse.lines[0].debit, inverse.lines[0].credit),
        (dec!(0), dec!(9.12))
    );
}

// ---------------------------------------------------------------------------
// Code TVA par défaut d'un compte (AC-4)
// ---------------------------------------------------------------------------

fn nouveau(
    s: &SeededCompany,
    numero: &str,
    t: AccountType,
    role: Option<AccountRole>,
    defaut: Option<i64>,
) -> NewAccount {
    let mut a = NewAccount::new(s.company_id, numero, "Compte", t, None).with_role(role, true);
    a.default_vat_code_id = defaut;
    a
}

fn tel_quel(a: &kesh_db::entities::Account, defaut: DefaultVatCodeChange) -> AccountUpdate {
    AccountUpdate {
        name: a.name.clone(),
        account_type: a.account_type,
        role: a.role,
        postable: a.postable,
        currency: Default::default(),
        own_fx_accounts: Default::default(),
        mirror: Default::default(),
        parent: Default::default(),
        default_vat_code: defaut,
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_defaut_d_un_compte_et_ses_refus(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let u = s.admin_user_id;
    let x = code(&pool, s.company_id, "X", true).await;
    let inactif = code(&pool, s.company_id, "I", false).await;
    let autre_societe = {
        let b: i64 = sqlx::query_scalar(
            "INSERT INTO companies (name, address, org_type, accounting_language, \
             instance_language) VALUES ('B', 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        code(&pool, b, "Z", true).await
    };

    // Création : refus dans l'ordre, sans `account_id`.
    let refus = |r: Result<kesh_db::entities::Account, DbError>| r.unwrap_err();
    assert!(matches!(
        refus(
            accounts::create(
                &pool,
                Acteur::utilisateur(u),
                nouveau(&s, "3200", AccountType::Revenue, None, Some(x + 1000))
            )
            .await
        ),
        DbError::VatCodeReferenceRefused {
            field: "defaultVatCodeId",
            reason: VatCodeReferenceReason::Unknown
        }
    ));
    assert!(matches!(
        refus(
            accounts::create(
                &pool,
                Acteur::utilisateur(u),
                nouveau(&s, "3201", AccountType::Revenue, None, Some(autre_societe))
            )
            .await
        ),
        DbError::VatCodeReferenceRefused {
            reason: VatCodeReferenceReason::Unknown,
            ..
        }
    ));
    assert!(matches!(
        refus(
            accounts::create(
                &pool,
                Acteur::utilisateur(u),
                nouveau(&s, "3202", AccountType::Revenue, None, Some(inactif))
            )
            .await
        ),
        DbError::VatCodeReferenceRefused {
            reason: VatCodeReferenceReason::Inactive,
            ..
        }
    ));
    assert!(matches!(
        refus(
            accounts::create(
                &pool,
                Acteur::utilisateur(u),
                nouveau(
                    &s,
                    "2201",
                    AccountType::Liability,
                    Some(AccountRole::VatPayableDeferred),
                    Some(x)
                )
            )
            .await
        ),
        DbError::VatDefaultOnVatAccount { account_id: None }
    ));
    // Story 81-1c (AC-6) : un compte de TVA étrangère ne porte jamais de code
    // par défaut non plus.
    for (numero, role) in [
        ("2210", AccountRole::ForeignVatPayable),
        ("1175", AccountRole::ForeignVatRecoverable),
    ] {
        assert!(role.is_vat_account());
        assert!(matches!(
            refus(
                accounts::create(
                    &pool,
                    Acteur::utilisateur(u),
                    nouveau(&s, numero, AccountType::Liability, Some(role), Some(x))
                )
                .await
            ),
            DbError::VatDefaultOnVatAccount { account_id: None }
        ));
    }
    // Un rôle de TVA avec un code inconnu rend le premier refus.
    assert!(matches!(
        refus(
            accounts::create(
                &pool,
                Acteur::utilisateur(u),
                nouveau(
                    &s,
                    "2203",
                    AccountType::Liability,
                    Some(AccountRole::VatPayableDeferred),
                    Some(x + 1000)
                )
            )
            .await
        ),
        DbError::VatCodeReferenceRefused {
            reason: VatCodeReferenceReason::Unknown,
            ..
        }
    ));

    // Création valide : le défaut est posé, l'audit le porte.
    let c = accounts::create(
        &pool,
        Acteur::utilisateur(u),
        nouveau(&s, "3203", AccountType::Revenue, None, Some(x)),
    )
    .await
    .unwrap();
    assert_eq!(c.default_vat_code_id, Some(x));
    assert_eq!(
        audit_details(&pool, "account.created", c.id).await["defaultVatCodeId"],
        serde_json::json!(x)
    );

    // Absent = inchangé : un PUT qui renomme garde le défaut.
    let mut renomme = tel_quel(&c, DefaultVatCodeChange::Unchanged);
    renomme.name = "Renommé".into();
    let c = accounts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(u),
        renomme,
        false,
    )
    .await
    .unwrap();
    assert_eq!(c.default_vat_code_id, Some(x));

    // Le code devient inactif : le reposer tel quel passe (déjà le défaut).
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(x)
        .execute(&pool)
        .await
        .unwrap();
    let mut reposer = tel_quel(&c, DefaultVatCodeChange::Set(x));
    reposer.name = "Reposé".into();
    let c = accounts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(u),
        reposer,
        false,
    )
    .await
    .unwrap();
    assert_eq!(c.default_vat_code_id, Some(x));
    // Un autre code inactif est refusé.
    assert!(matches!(
        accounts::update(
            &pool,
            c.id,
            c.version,
            Acteur::utilisateur(u),
            tel_quel(&c, DefaultVatCodeChange::Set(inactif)),
            false
        )
        .await
        .unwrap_err(),
        DbError::VatCodeReferenceRefused {
            reason: VatCodeReferenceReason::Inactive,
            ..
        }
    ));

    // Le rôle devient un rôle de TVA sur un compte qui porte un défaut : refus,
    // `account_id` posé.
    let mut tva_role = tel_quel(&c, DefaultVatCodeChange::Unchanged);
    tva_role.account_type = AccountType::Liability;
    tva_role.role = Some(AccountRole::VatPayableDeferred);
    assert!(matches!(
        accounts::update(&pool, c.id, c.version, Acteur::utilisateur(u), tva_role, true).await.unwrap_err(),
        DbError::VatDefaultOnVatAccount { account_id: Some(id) } if id == c.id
    ));

    // Retrait : `null`, audit before / after.
    let before = c.clone();
    let c = accounts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(u),
        tel_quel(&c, DefaultVatCodeChange::Clear),
        false,
    )
    .await
    .unwrap();
    assert_eq!(c.default_vat_code_id, None);
    let audit = audit_details(&pool, "account.updated", c.id).await;
    assert_eq!(audit["before"]["defaultVatCodeId"], serde_json::json!(x));
    assert_eq!(audit["after"]["defaultVatCodeId"], serde_json::Value::Null);
    assert!(before.default_vat_code_id.is_some());
}

/// AC-4 — changer le défaut d'un compte ne touche aucune ligne.
#[sqlx::test(migrations = "./test-schema")]
async fn changer_le_defaut_ne_touche_aucune_ligne(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let u = s.admin_user_id;
    let x = code(&pool, s.company_id, "X", true).await;
    let y = code(&pool, s.company_id, "Y", true).await;
    let compte = accounts::find_by_id(&pool, s.accounts["4000"])
        .await
        .unwrap()
        .unwrap();
    let compte = accounts::update(
        &pool,
        compte.id,
        compte.version,
        Acteur::utilisateur(u),
        tel_quel(&compte, DefaultVatCodeChange::Set(x)),
        false,
    )
    .await
    .unwrap();
    let e = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        Acteur::utilisateur(u),
        corps_code(&s, x, "défaut"),
    )
    .await
    .unwrap();
    accounts::update(
        &pool,
        compte.id,
        compte.version,
        Acteur::utilisateur(u),
        tel_quel(&compte, DefaultVatCodeChange::Set(y)),
        false,
    )
    .await
    .unwrap();
    let relue = journal_entries::find_by_id(&pool, s.company_id, e.entry.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue.lines[0].vat_code_id, Some(x));
}

// ---------------------------------------------------------------------------
// Emplois et intégrité (AC-7)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn les_emplois_comptent_lignes_et_defauts(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    journal_entries::create(
        &pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        corps_code(&s, x, "e"),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(x)
        .bind(s.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let mut emplois = vat_codes::references_of_in_tx(&mut tx, x).await.unwrap();
    emplois.sort();
    assert_eq!(
        emplois,
        vec![
            ("accounts.default_vat_code_id".to_string(), 1),
            ("journal_entry_lines.vat_code_id".to_string(), 2)
        ]
    );
}

/// AC-7 — la forme des messages 1451 / 1452 dont dépendent les traductions
/// (route du `DELETE`, traduction globale) : préfixe et nom de contrainte.
#[sqlx::test(migrations = "./test-schema")]
async fn les_messages_1451_et_1452_portent_prefixe_et_contrainte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(&pool, s.company_id, "X", true).await;
    let y = code(&pool, s.company_id, "Y", true).await;
    journal_entries::create(
        &pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        corps_code(&s, x, "fk"),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(y)
        .bind(s.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();
    let fk = |e: DbError| match e {
        DbError::ForeignKeyViolation(m) => m,
        autre => panic!("ForeignKeyViolation attendue, reçu {autre:?}"),
    };

    // 1451 : `delete_in_tx` appelé directement, sans le décompte de la route.
    for (id, contrainte) in [(x, "fk_jel_vat_code"), (y, "fk_accounts_default_vat_code")] {
        let mut tx = pool.begin().await.unwrap();
        let m = fk(vat_codes::delete_in_tx(&mut tx, s.company_id, id, 0)
            .await
            .unwrap_err());
        assert!(m.contains("Cannot delete or update a parent row"), "{m}");
        assert!(m.contains(contrainte), "{m}");
    }

    // 1452 : une ligne, puis un compte, vers un code inexistant.
    let e: i64 = sqlx::query_scalar("SELECT id FROM journal_entries LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    let r = sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, 99, 1, 0, ?, 'base', 1)",
    )
    .bind(e)
    .bind(s.accounts["4000"])
    .bind(x + 1000)
    .execute(&pool)
    .await
    .map_err(kesh_db::errors::map_db_error);
    let m = fk(r.unwrap_err());
    assert!(
        m.contains("Cannot add or update a child row") && m.contains("fk_jel_vat_code"),
        "{m}"
    );
    let r = sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(x + 1000)
        .bind(s.accounts["4000"])
        .execute(&pool)
        .await
        .map_err(kesh_db::errors::map_db_error);
    let m = fk(r.unwrap_err());
    assert!(
        m.contains("Cannot add or update a child row")
            && m.contains("fk_accounts_default_vat_code"),
        "{m}"
    );
}
