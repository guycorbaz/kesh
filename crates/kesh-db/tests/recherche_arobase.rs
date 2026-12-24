//! #2074 — une recherche dont le terme contient « @ » ou « % » ne lève plus
//! d'erreur SQL (`ERROR 1064`, donc 500) dans aucun des six dépôts qui
//! appellent `escape_boolean_ft`.
//!
//! Défaut de fond de #2074 : le test d'origine ne regardait que la chaîne
//! produite par le nettoyage, jamais son exécution. Ces tests **exécutent la
//! vraie requête** `MATCH … AGAINST` sur MariaDB.
//!
//! - `garde_aucun_caractere_ne_leve_d_erreur` part du **symptôme** (tout
//!   caractère ASCII imprimable, plus quelques autres) et ne dépend d'aucune
//!   liste d'opérateurs : c'est elle qui aurait vu « % ».
//! - Un test par dépôt prouve le câblage (un dépôt qui changerait la forme du
//!   terme échapperait à la garde, pas à son test).
//!
//! Les six dépôts lient tous `format!("{escaped}*")` à un
//! `MATCH … AGAINST(? IN BOOLEAN MODE)` : la grammaire testée par la garde
//! (contacts) est donc la même partout.

use chrono::NaiveDate;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::Salutation;
use kesh_db::entities::{
    AccountType, ContactType, Journal, Language, NewAccount, NewCompany, NewContact, NewFiscalYear,
    NewInvoice, NewInvoiceLine, NewJournalEntry, NewJournalEntryLine, NewProduct, NewUser, OrgType,
    Role,
};
use kesh_db::repositories::contacts::{ContactListQuery, ContactSortBy};
use kesh_db::repositories::invoices::InvoiceListQuery;
use kesh_db::repositories::journal_entries::JournalEntryListQuery;
use kesh_db::repositories::products::{ProductListQuery, ProductSortBy};
use kesh_db::repositories::{
    accounts, companies, contacts, fiscal_years, invoices, journal_entries, products, users,
};
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

/// Les termes de l'issue (une adresse, ses fragments) et les deux signes.
const TERMES: [&str; 6] = ["test@exemple.ch", "a@b", "@", "test@", "%", "%%"];

fn aujourd_hui() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
}

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

async fn create_company(pool: &MySqlPool) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: "Recherche SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_admin(pool: &MySqlPool, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: format!("admin-{company_id}"),
            password_hash: "$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams".into(),
            role: Role::Admin,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

async fn create_contact(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
    name: &str,
    email: Option<&str>,
) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(user_id),
        NewContact {
            company_id,
            vat_number: None,
            contact_type: ContactType::Entreprise,
            name: name.into(),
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
            email: email.map(String::from),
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
    .id
}

/// La cible (aucun mot du nom dans l'e-mail) et deux témoins qui ne partagent
/// aucun mot du nom avec les termes `test@…` : le second a `test` dans son
/// e-mail (`testeur`), mais pas `test@`.
async fn semer_contacts(pool: &MySqlPool, user: i64, company: i64) -> (i64, i64, i64) {
    let cible = create_contact(pool, user, company, "Dupont Marie", Some("test@exemple.ch")).await;
    let temoin = create_contact(pool, user, company, "Témoin Zeta SA", Some("zeta@autre.ch")).await;
    let temoin2 = create_contact(
        pool,
        user,
        company,
        "Zeta Bis",
        Some("testeur.zeta@autre.ch"),
    )
    .await;
    (cible, temoin, temoin2)
}

async fn chercher_contacts(pool: &MySqlPool, company: i64, terme: &str) -> Vec<i64> {
    let r = contacts::list_by_company_paginated(
        pool,
        company,
        ContactListQuery {
            search: Some(terme.into()),
            sort_by: ContactSortBy::Name,
            limit: 100,
            ..Default::default()
        },
    )
    .await
    .unwrap_or_else(|e| panic!("contacts, terme {terme:?} : {e:?}"));
    r.items.iter().map(|c| c.id).collect()
}

// ===========================================================================
// T2 — la garde par le symptôme
// ===========================================================================

/// Tout caractère ASCII imprimable (et quelques autres) passe, sous sept
/// formes, dans la vraie requête `MATCH … AGAINST` des contacts : aucune ne
/// doit lever d'erreur. Ne dépend d'aucune liste d'opérateurs.
#[sqlx::test(migrations = "./test-schema")]
async fn garde_aucun_caractere_ne_leve_d_erreur(pool: MySqlPool) {
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    semer_contacts(&pool, user, company).await;

    let mut caracteres: Vec<char> = (0x20u8..=0x7E).map(char::from).collect();
    caracteres.extend(['é', '·', '\u{00A0}', '’', '…', '€', '§', '°']);
    caracteres.extend(['\u{200B}', '\u{00AD}', '\t']);

    let mut echecs = Vec::new();
    let mut essais = 0usize;
    for c in caracteres {
        let formes = [
            format!("{c}"),
            format!("{c}*"),
            format!("a{c}"),
            format!("a{c}b*"),
            format!("{c}{c}"),
            format!("{c}abc"),
            format!("abc {c} def"),
        ];
        for terme in formes {
            essais += 1;
            let r = contacts::list_by_company_paginated(
                &pool,
                company,
                ContactListQuery {
                    search: Some(terme.clone()),
                    limit: 100,
                    ..Default::default()
                },
            )
            .await;
            if let Err(e) = r {
                echecs.push(format!("caractère {c:?}, forme {terme:?} : {e:?}"));
            }
        }
    }
    assert_eq!(
        essais,
        (0x7E - 0x20 + 1 + 11) * 7,
        "la garde doit parcourir toute la plage"
    );
    assert!(
        echecs.is_empty(),
        "requêtes en erreur :\n{}",
        echecs.join("\n")
    );
}

// ===========================================================================
// Un test par dépôt appelant
// ===========================================================================

/// Contacts : l'adresse (ou son fragment) retrouve le contact par son e-mail
/// (`LIKE` sur le terme brut) ; les témoins sont absents.
#[sqlx::test(migrations = "./test-schema")]
async fn contacts_adresse_retrouve_le_contact(pool: MySqlPool) {
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    let (cible, temoin, temoin2) = semer_contacts(&pool, user, company).await;

    for terme in ["test@exemple.ch", "test@", "@exemple.ch"] {
        let ids = chercher_contacts(&pool, company, terme).await;
        assert!(ids.contains(&cible), "terme {terme:?} : cible absente");
        assert!(!ids.contains(&temoin), "terme {terme:?} : témoin présent");
        assert!(
            !ids.contains(&temoin2),
            "terme {terme:?} : second témoin présent"
        );
    }
    // « @ » seul : le terme nettoyé est vide, `LIKE '%@%'` retrouve la cible.
    assert!(
        chercher_contacts(&pool, company, "@")
            .await
            .contains(&cible)
    );
    // `a@b` : aucune erreur (le préfixe `b*` peut retrouver `Zeta Bis`).
    chercher_contacts(&pool, company, "a@b").await;
    // « % » et « %% » : liste vide affirmée (aucun e-mail ni numéro semé n'en porte).
    for terme in ["%", "%%"] {
        assert!(
            chercher_contacts(&pool, company, terme).await.is_empty(),
            "terme {terme:?}"
        );
    }
}

/// Préfixe court (sonde 0 bis) : une, deux et trois lettres suffisent.
#[sqlx::test(migrations = "./test-schema")]
async fn contacts_prefixe_court_du_dernier_mot(pool: MySqlPool) {
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    let marcel = create_contact(&pool, user, company, "Marcel", None).await;
    create_contact(&pool, user, company, "Zeta", None).await;
    for terme in ["M", "Ma", "Mar", "Marc"] {
        assert_eq!(
            chercher_contacts(&pool, company, terme).await,
            vec![marcel],
            "terme {terme:?}"
        );
    }
}

async fn semer_factures(pool: &MySqlPool, user: i64, company: i64) -> (i64, i64) {
    let client = create_contact(pool, user, company, "Alpha Conseil", None).await;
    let day = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();
    let ligne = NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Priced,
        description: "Conseil".into(),
        quantity: dec!(1),
        unit_price: dec!(100.00),
        vat_rate: dec!(8.10),
    };
    let mut ids = Vec::new();
    for terms in [Some("2 % escompte".to_string()), None] {
        let (inv, _) = invoices::create(
            pool,
            Acteur::utilisateur(user),
            NewInvoice {
                company_id: company,
                contact_id: client,
                date: day,
                due_date: Some(day),
                payment_terms: terms,
                lines: vec![ligne.clone()],
                project_id: None,
                reverse_charge: None,
                vat_rounding: Default::default(),
            },
        )
        .await
        .unwrap();
        ids.push(inv.id);
    }
    (ids[0], ids[1])
}

fn requete_factures(terme: &str) -> InvoiceListQuery {
    InvoiceListQuery {
        search: Some(terme.into()),
        limit: 100,
        ..Default::default()
    }
}

/// Factures clients : liste (site 2), résumé de l'échéancier (site 3) et
/// export CSV (`list_for_export`, autre appelant du site 2).
#[sqlx::test(migrations = "./test-schema")]
async fn factures_liste_echeancier_export(pool: MySqlPool) {
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    let (avec_conditions, _sans) = semer_factures(&pool, user, company).await;

    for terme in TERMES {
        let liste = invoices::list_by_company_paginated(
            &pool,
            company,
            requete_factures(terme),
            aujourd_hui(),
        )
        .await
        .unwrap_or_else(|e| panic!("liste, terme {terme:?} : {e:?}"));
        invoices::due_dates_summary(&pool, company, &requete_factures(terme), aujourd_hui())
            .await
            .unwrap_or_else(|e| panic!("échéancier, terme {terme:?} : {e:?}"));
        invoices::list_for_export(&pool, company, &requete_factures(terme), aujourd_hui(), 100)
            .await
            .unwrap_or_else(|e| panic!("export, terme {terme:?} : {e:?}"));
        let ids: Vec<i64> = liste.items.iter().map(|i| i.id).collect();
        match terme {
            // `payment_terms LIKE '%\%%'` retrouve « 2 % escompte », et elle seule.
            "%" => assert_eq!(ids, vec![avec_conditions], "terme {terme:?}"),
            // Aucun numéro ni condition ne porte « @ » ni « %% ».
            "@" | "%%" => assert!(ids.is_empty(), "terme {terme:?} : {ids:?}"),
            _ => {}
        }
    }
}

/// Articles : `@` seul, `%` et `%%` rendent une liste vide (`AND FALSE`), les
/// autres termes ne lèvent pas d'erreur.
#[sqlx::test(migrations = "./test-schema")]
async fn articles_aucune_erreur(pool: MySqlPool) {
    // Reprise de main (v0.29.0) dans l'Epic 70 : le jour des prix datés.
    let jour = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    products::create(
        &pool,
        Acteur::utilisateur(user),
        NewProduct {
            company_id: company,
            name: "Café Marie".into(),
            description: Some("Mélange de la maison".into()),
            unit_price: dec!(10.00),
            vat_rate: dec!(8.1),
            product_type: "other".into(),
            default_revenue_account_id: None,
            vat_code_id: None,
            price_type: Default::default(),
        },
        jour,
    )
    .await
    .unwrap();

    for terme in TERMES {
        let r = products::list_by_company_paginated(
            &pool,
            company,
            ProductListQuery {
                search: Some(terme.into()),
                sort_by: ProductSortBy::Name,
                limit: 100,
                ..Default::default()
            },
            jour,
        )
        .await
        .unwrap_or_else(|e| panic!("articles, terme {terme:?} : {e:?}"));
        if ["@", "%", "%%"].contains(&terme) {
            assert!(r.items.is_empty(), "terme {terme:?}");
        }
    }
}

/// Journal : filtre `description`, mêmes termes.
#[sqlx::test(migrations = "./test-schema")]
async fn journal_aucune_erreur(pool: MySqlPool) {
    let company = create_company(&pool).await;
    let user = create_admin(&pool, company).await;
    let fy = fiscal_years::create_for_seed(
        &pool,
        NewFiscalYear {
            company_id: company,
            name: "Exercice 2026".into(),
            start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (number, name, account_type) in [
        ("1000", "Actif test", AccountType::Asset),
        ("6000", "Charge test", AccountType::Expense),
    ] {
        comptes.push(
            accounts::create(
                &pool,
                Acteur::utilisateur(user),
                NewAccount {
                    company_id: company,
                    number: number.into(),
                    name: name.into(),
                    account_type,
                    parent_id: None,
                    role: None,
                    postable: true,
                    currency: None,
                    own_fx_accounts: None,
                    mirror_account_id: None,
                    default_vat_code_id: None,
                },
            )
            .await
            .unwrap()
            .id,
        );
    }
    journal_entries::create(
        &pool,
        fy.id,
        Acteur::utilisateur(user),
        NewJournalEntry {
            company_id: company,
            entry_date: NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
            journal: Journal::Achats,
            description: "Facture fournisseur Marie".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: comptes[1],
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: comptes[0],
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
    .unwrap();

    for terme in TERMES {
        let r = journal_entries::list_by_company_paginated(
            &pool,
            company,
            JournalEntryListQuery {
                description: Some(terme.into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap_or_else(|e| panic!("journal, terme {terme:?} : {e:?}"));
        if ["@", "%", "%%"].contains(&terme) {
            assert!(r.items.is_empty(), "terme {terme:?}");
        }
    }
}
