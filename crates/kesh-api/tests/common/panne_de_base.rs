//! Une **panne de base provoquée** en cours de lot de rapprochement (Story
//! 108-1, #936, AC2) : un déclencheur `BEFORE UPDATE` (ou `INSERT`) **sélectif**
//! lève `SIGNAL SQLSTATE '45000'` avec une chaîne témoin, sur la seule ligne
//! visée — une proposition saine du même lot passe.
//!
//! Le texte attendu dans `details.message` est écrit **en dur** ici, jamais
//! relu de la constante de production.

use serde_json::Value;
use sqlx::MySqlPool;

/// La chaîne témoin, levée par le déclencheur : elle ne doit apparaître nulle
/// part dans le corps de la réponse.
pub const TEMOIN: &str = "secret-interne-xyz";

/// Le `details.message` fixe d'un `DATABASE_ERROR`.
pub const MESSAGE_FIXE: &str = "erreur de base de données, détail au journal du serveur";

/// Le nom du déclencheur posé.
const NOM: &str = "t_108_1_panne";

/// Pose le déclencheur : `moment` est `UPDATE` ou `INSERT`, la panne frappe
/// la ligne de `table` dont `colonne` vaut `valeur` (un littéral SQL, entier
/// ou chaîne entre apostrophes).
pub async fn poser(pool: &MySqlPool, moment: &str, table: &str, colonne: &str, valeur: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE TRIGGER {NOM} BEFORE {moment} ON {table} FOR EACH ROW \
         BEGIN IF NEW.{colonne} = {valeur} THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '{TEMOIN}'; END IF; END"
    )))
    .execute(pool)
    .await
    .expect("poser le déclencheur de panne");
}

/// La panne sur la transaction bancaire `tx_id` (`BEFORE UPDATE ON
/// bank_transactions`).
pub async fn poser_sur_transaction(pool: &MySqlPool, tx_id: i64) {
    poser(
        pool,
        "UPDATE",
        "bank_transactions",
        "id",
        &tx_id.to_string(),
    )
    .await;
}

/// Retire le déclencheur (avant les assertions d'état).
pub async fn retirer(pool: &MySqlPool) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP TRIGGER {NOM}")))
        .execute(pool)
        .await
        .expect("retirer le déclencheur de panne");
}

/// Une réponse **500** dont le corps ne porte pas [`TEMOIN`] : la panne est
/// rendue sans le texte interne du déclencheur. Consomme la réponse.
pub async fn assert_500_sans_fuite(r: reqwest::Response) {
    assert_eq!(r.status(), 500);
    let brut = r.text().await.expect("corps de la réponse");
    assert!(!brut.contains(TEMOIN), "fuite du texte interne : {brut}");
}

/// Le corps **brut** ne contient pas `temoin`, et `failed` porte, pour
/// `tx_id`, exactement `DATABASE_ERROR` et le `details` fixe.
pub fn assert_panne_sans_fuite(brut: &str, temoin: &str, tx_id: i64) -> Value {
    assert!(!brut.contains(temoin), "fuite du texte interne : {brut}");
    let body: Value = serde_json::from_str(brut).expect("corps JSON");
    let failed = body["failed"].as_array().expect("failed[]");
    let f = failed
        .iter()
        .find(|f| f["bankTransactionId"].as_i64() == Some(tx_id))
        .unwrap_or_else(|| panic!("{tx_id} absent de failed[] : {body}"));
    assert_eq!(f["errorCode"], "DATABASE_ERROR", "{body}");
    assert_eq!(
        f["details"],
        serde_json::json!({ "message": MESSAGE_FIXE }),
        "{body}"
    );
    body
}
