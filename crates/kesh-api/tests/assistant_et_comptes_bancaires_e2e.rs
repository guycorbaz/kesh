//! Story 119-2 — l'assistant de démarrage et les comptes bancaires, par HTTP :
//! le compte du plan lié rejugé dans la transaction (#1703, #1039, #1002), la
//! longueur du prénom et du nom (#1345), et la garde du second envoi avec solde
//! d'ouverture (#1359).
//!
//! Deux montages : une société à l'étape 6 de l'assistant ([`a_l_etape_bancaire`])
//! et une société prête ([`societe_prete`]). Données synthétiques seulement.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{
    attendre_une_requete_en_cours, mark_onboarding_complete, seed_accounting_company,
};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";
const IBAN: &str = "CH9300762011623852957";
/// La relecture du type du compte lié par une route, sous verrou partagé.
const RELECTURE_DU_TYPE: &str = "account_type, active FROM accounts";

struct Banc {
    pool: MySqlPool,
    base_url: String,
    client: reqwest::Client,
    jeton: String,
    societe: i64,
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

/// Les quatre catalogues du dépôt.
fn catalogues() -> kesh_i18n::I18nBundle {
    kesh_i18n::I18nBundle::load(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales")
            .as_path(),
    )
    .expect("catalogues")
}

/// Démarre le serveur et connecte `admin`.
async fn demarrer(pool: &MySqlPool, mot_de_passe: &str) -> Banc {
    let config = test_config();
    let limiteur = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(catalogues());
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let etat = AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(limiteur), i18n);
    let app = build_router(etat, "nonexistent-static-dir".to_string());
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse: SocketAddr = ecoute.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            ecoute,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let base_url = format!("http://{adresse}");
    let client = reqwest::Client::new();
    let reponse = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": mot_de_passe }))
        .send()
        .await
        .unwrap();
    assert_eq!(reponse.status(), 200, "connexion");
    let corps: Value = reponse.json().await.unwrap();
    let societe = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    Banc {
        pool: pool.clone(),
        base_url,
        client,
        jeton: corps["accessToken"].as_str().unwrap().to_string(),
        societe,
    }
}

/// Une société de `seed_accounting_company`, assistant terminé, avec un actif
/// 1020 et un compte 2970 de rôle *Bénéfice/perte reporté*.
async fn societe_prete(pool: &MySqlPool) -> Banc {
    let graine = seed_accounting_company(pool).await.expect("graine");
    mark_onboarding_complete(pool).await.expect("assistant");
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, role, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', NULL, 1, 1), \
                (?, '2970', 'Report', 'Liability', 'RetainedEarnings', 1, 1)",
    )
    .bind(graine.company_id)
    .bind(graine.company_id)
    .execute(pool)
    .await
    .unwrap();
    demarrer(pool, "admin123").await
}

/// Base vide, puis le parcours de production par les routes jusqu'à l'étape 5
/// (les coordonnées restent à envoyer), plan PME chargé.
async fn a_l_etape_des_coordonnees(pool: &MySqlPool) -> Banc {
    ensure_admin_user(pool, &test_config()).await.unwrap();
    kesh_db::repositories::onboarding::init_state(pool)
        .await
        .unwrap();
    let banc = demarrer(pool, TEST_ADMIN_PASSWORD).await;
    for (route, corps) in [
        ("language", json!({ "language": "FR" })),
        ("mode", json!({ "mode": "guided" })),
        ("start-production", Value::Null),
        ("org-type", json!({ "orgType": "Pme" })),
        ("accounting-language", json!({ "language": "FR" })),
    ] {
        let (statut, reponse) = banc.post(&format!("onboarding/{route}"), corps).await;
        assert_eq!(statut, 200, "{route} : {reponse}");
    }
    assert_eq!(banc.etape().await, 5);
    banc
}

/// [`a_l_etape_des_coordonnees`], coordonnées envoyées : étape 6.
async fn a_l_etape_bancaire(pool: &MySqlPool) -> Banc {
    let banc = a_l_etape_des_coordonnees(pool).await;
    let (statut, reponse) = banc
        .post(
            "onboarding/coordinates",
            coordonnees("Exemple Banque SA", None),
        )
        .await;
    assert_eq!(statut, 200, "{reponse}");
    assert_eq!(banc.etape().await, 6);
    banc
}

fn coordonnees(nom: &str, personne: Option<(&str, &str)>) -> Value {
    json!({
        "name": nom,
        "firstName": personne.map(|p| p.0),
        "lastName": personne.map(|p| p.1),
        "address": {"street": "Rue du Lac", "building": "12", "postalCode": "1003",
                    "city": "Lausanne", "country": "CH"},
        "ideNumber": null,
    })
}

fn compte(lien: i64) -> Value {
    json!({ "bankName": "UBS", "iban": IBAN, "journalAccountId": lien })
}

fn code(corps: &Value) -> &str {
    corps["error"]["code"].as_str().unwrap_or_default()
}

impl Banc {
    fn requete(&self, chemin: &str, corps: &Value) -> reqwest::RequestBuilder {
        let r = self
            .client
            .post(format!("{}/api/v1/{chemin}", self.base_url))
            .bearer_auth(&self.jeton);
        if corps.is_null() { r } else { r.json(corps) }
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        let r = self.requete(chemin, &corps).send().await.unwrap();
        (r.status().as_u16(), r.json().await.unwrap_or(Value::Null))
    }

    async fn etape(&self) -> i32 {
        sqlx::query_scalar("SELECT step_completed FROM onboarding_state")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn numero(&self, numero: &str) -> i64 {
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = ?")
            .bind(self.societe)
            .bind(numero)
            .fetch_one(&self.pool)
            .await
            .unwrap_or_else(|e| panic!("compte {numero} : {e}"))
    }

    async fn comptes_bancaires(&self) -> i64 {
        self.compter("SELECT COUNT(*) FROM bank_accounts").await
    }

    async fn ecritures(&self) -> i64 {
        self.compter("SELECT COUNT(*) FROM journal_entries").await
    }

    async fn compter(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Envoie `corps` pendant qu'une transaction tient la ligne du compte `lien`,
    /// changée par `changement` et non validée : le pré-vol lit encore l'ancien
    /// compte, la route attend à la relecture sous verrou (vue bloquée), puis le
    /// changement est validé. Rend la réponse.
    async fn course(
        &self,
        chemin: &str,
        corps: Value,
        lien: i64,
        changement: &str,
    ) -> (u16, Value) {
        let mut tenue = self.pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
            .bind(lien)
            .execute(&mut *tenue)
            .await
            .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE accounts SET {changement} WHERE id = ?"
        )))
        .bind(lien)
        .execute(&mut *tenue)
        .await
        .unwrap();
        let requete = self.requete(chemin, &corps);
        let envoi = tokio::spawn(async move {
            let r = requete.send().await.unwrap();
            (r.status().as_u16(), r.json().await.unwrap_or(Value::Null))
        });
        // Une route qui ne relit pas sous verrou finit sans attendre, ou n'attend qu'à
        // l'`INSERT` (clé étrangère vers `accounts`) : on lit alors sa vraie issue, au lieu
        // d'attendre dix secondes.
        tokio::select! {
            _ = attendre_une_requete_en_cours(
                &self.pool,
                &[RELECTURE_DU_TYPE, "LOCK IN SHARE MODE"],
                || envoi.is_finished(),
            ) => {}
            _ = attendre_une_requete_en_cours(
                &self.pool,
                &["INSERT INTO bank_accounts"],
                || envoi.is_finished(),
            ) => {}
        }
        tenue.commit().await.unwrap();
        envoi.await.unwrap()
    }
}

// --- § 1, #1703 : un compte devenu groupe se liait à la création ---------------

/// Le compte lié devient un groupe entre le pré-vol et la transaction : la création
/// le refuse, sans compte bancaire ; avec un solde d'ouverture, sans écriture non
/// plus. Sans `refuse_if_not_postable_in_tx`, le compte se liait (`201`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn creation_refuse_un_compte_devenu_groupe(pool: MySqlPool) {
    let banc = societe_prete(&pool).await;
    let lien = banc.numero("1020").await;
    let mut avec_solde = compte(lien);
    avec_solde["openingBalance"] = json!({ "amount": "100", "side": "debit" });
    for corps in [compte(lien), avec_solde] {
        let (statut, reponse) = banc
            .course("bank-accounts", corps.clone(), lien, "postable = FALSE")
            .await;
        assert_eq!(statut, 400, "{corps} : {reponse}");
        assert_eq!(code(&reponse), "ACCOUNT_NOT_POSTABLE", "{reponse}");
        assert!(
            reponse["error"]["message"]
                .as_str()
                .unwrap()
                .contains("1020"),
            "le refus nomme le compte : {reponse}"
        );
        assert_eq!(banc.comptes_bancaires().await, 0, "{corps}");
        assert_eq!(banc.ecritures().await, 0, "{corps}");
        sqlx::query("UPDATE accounts SET postable = TRUE WHERE id = ?")
            .bind(lien)
            .execute(&pool)
            .await
            .unwrap();
    }
}

// --- § 2, #1039 : l'assistant ne relisait pas le type du compte lié ------------

/// Le compte lié passe en charge entre le pré-vol et la transaction de l'étape
/// bancaire : refusé, l'étape reste à 6, aucun compte bancaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etape_bancaire_refuse_un_compte_passe_en_charge(pool: MySqlPool) {
    let banc = a_l_etape_bancaire(&pool).await;
    let lien = banc.numero("1020").await;
    let (statut, reponse) = banc
        .course(
            "onboarding/bank-account",
            compte(lien),
            lien,
            "account_type = 'Expense'",
        )
        .await;
    assert_eq!(statut, 400, "{reponse}");
    assert_eq!(code(&reponse), "INVALID_ACCOUNT_TYPE", "{reponse}");
    assert_eq!(banc.etape().await, 6);
    assert_eq!(banc.comptes_bancaires().await, 0);
}

// --- § 3, #1002 : un lien inchangé était refusé --------------------------------

/// Le compte lié est devenu un groupe : renvoyer le même lien, avec un autre nom de
/// banque, est accepté ; en changer pour un groupe reste refusé, et un lien archivé,
/// changé ou non, reste introuvable (comme au `PUT` d'un compte bancaire).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etape_bancaire_ne_juge_imputable_qu_un_lien_change(pool: MySqlPool) {
    let banc = a_l_etape_bancaire(&pool).await;
    let lien = banc.numero("1020").await;
    let groupe = banc.numero("10").await;
    let route = "onboarding/bank-account";
    let (statut, reponse) = banc.post(route, compte(lien)).await;
    assert_eq!(statut, 200, "{reponse}");
    let revenir = "UPDATE onboarding_state SET step_completed = 6";
    sqlx::query(revenir).execute(&pool).await.unwrap();
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(lien)
        .execute(&pool)
        .await
        .unwrap();

    let (statut, reponse) = banc.post(route, compte(groupe)).await;
    assert_eq!(statut, 400, "{reponse}");
    assert_eq!(code(&reponse), "ACCOUNT_NOT_POSTABLE", "{reponse}");
    assert_eq!(banc.etape().await, 6);

    let mut autre_nom = compte(lien);
    autre_nom["bankName"] = json!("Banque Exemple");
    let (statut, reponse) = banc.post(route, autre_nom).await;
    assert_eq!(statut, 200, "{reponse}");
    let ligne: (String, Option<i64>) =
        sqlx::query_as("SELECT bank_name, journal_account_id FROM bank_accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(ligne, ("Banque Exemple".to_string(), Some(lien)));

    sqlx::query(revenir).execute(&pool).await.unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(lien)
        .execute(&pool)
        .await
        .unwrap();
    let (statut, reponse) = banc.post(route, compte(lien)).await;
    assert_eq!(statut, 404, "{reponse}");
    assert_eq!(code(&reponse), "ACCOUNT_NOT_FOUND", "{reponse}");
}

// --- § 4, #1345 : le refus de longueur parlait d'une société à une personne ----

/// 35 + 35 lettres : refusé en parlant du prénom et du nom, avec le compte réel ;
/// une raison sociale trop longue garde son message ; 35 + 34 passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn prenom_et_nom_trop_longs_se_disent_comme_tels(pool: MySqlPool) {
    let banc = a_l_etape_des_coordonnees(&pool).await;
    let route = "onboarding/coordinates";
    let (long, juste) = ("é".repeat(35), "é".repeat(34));

    let (statut, reponse) = banc
        .post(route, coordonnees("", Some((&long, &long))))
        .await;
    assert_eq!(statut, 400, "{reponse}");
    assert_eq!(code(&reponse), "VALIDATION_ERROR", "{reponse}");
    assert_eq!(
        reponse["error"]["message"],
        "Le prénom et le nom dépassent ensemble 70 caractères (71, espace compris) : raccourcissez l'un ou l'autre."
    );

    let (statut, reponse) = banc.post(route, coordonnees(&"é".repeat(71), None)).await;
    assert_eq!(statut, 400, "{reponse}");
    assert_eq!(
        reponse["error"]["message"],
        "Le nom de la société dépasse 70 caractères (71) : la QR-facture n'en admet pas davantage."
    );
    assert_eq!(banc.etape().await, 5);

    let (statut, reponse) = banc
        .post(route, coordonnees("", Some((&long, &juste))))
        .await;
    assert_eq!(statut, 200, "{reponse}");
}

// --- § 11, #1359 : garde du second envoi avec solde d'ouverture ----------------

/// Une réponse perdue, puis un second clic : avec un solde d'ouverture, le second envoi
/// identique est refusé — un compte, une écriture. Vert d'emblée : c'est ce qui borne le
/// défaut aux créations sans solde, que l'écran couvre par son avis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn second_envoi_identique_avec_solde_ne_double_rien(pool: MySqlPool) {
    let banc = societe_prete(&pool).await;
    let mut corps = compte(banc.numero("1020").await);
    corps["openingBalance"] = json!({ "amount": "100", "side": "debit" });

    let (statut, reponse) = banc.post("bank-accounts", corps.clone()).await;
    assert_eq!(statut, 201, "{reponse}");
    let (statut, reponse) = banc.post("bank-accounts", corps).await;
    assert_eq!(statut, 409, "{reponse}");
    assert_eq!(
        code(&reponse),
        "OPENING_COMPLEMENT_ACCOUNT_MOVED",
        "{reponse}"
    );
    assert_eq!(banc.comptes_bancaires().await, 1);
    assert_eq!(banc.ecritures().await, 1);
}

// --- § 5, #1831 : le refus d'un caractère caché, catalogue chargé --------------

/// Par HTTP, le message vient du catalogue et porte la position et le code ; les quatre
/// langues les reprennent toutes deux (le test unitaire ne lit que le repli écrit en Rust).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn caractere_cache_d_un_prestataire_nomme_dans_les_quatre_langues(pool: MySqlPool) {
    let banc = societe_prete(&pool).await;
    let mut corps = compte(banc.numero("1020").await);
    corps["paypal"] = json!({ "account": "PayPal\u{200B}www", "feeAccountId": null });
    let (statut, reponse) = banc.post("bank-accounts", corps).await;
    assert_eq!(statut, 400, "{reponse}");
    assert_eq!(
        reponse["error"]["message"],
        "Le nom du compte du prestataire contient un caractère interdit à la position 7 (U+200B) : saut de ligne, caractère de contrôle ou caractère invisible."
    );

    let catalogues = catalogues();
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("position", "1234");
    args.set("code", "U+200B");
    let mut vus = std::collections::HashSet::new();
    for langue in [
        kesh_i18n::Locale::FrCh,
        kesh_i18n::Locale::DeCh,
        kesh_i18n::Locale::ItCh,
        kesh_i18n::Locale::EnCh,
    ] {
        let texte = catalogues.format(&langue, "error-provider-account-hidden-char", Some(&args));
        assert!(
            texte.contains("1234") && texte.contains("U+200B"),
            "{langue:?} : {texte}"
        );
        vus.insert(texte);
    }
    assert_eq!(vus.len(), 4, "une langue retombe sur une autre : {vus:?}");
}
