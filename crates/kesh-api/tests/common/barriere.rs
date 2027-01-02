//! Une **barrière** de test sur la création d'une session (Story 113-6a, #958) :
//! un déclencheur `BEFORE INSERT ON refresh_tokens`, **sélectif** (sur l'échéance,
//! ou sur la condition que le test donne : [`poser_si`], Story 113-6b), retient l'insertion visée tant que le test n'a pas levé la barrière. Les
//! autres insertions passent.
//!
//! Le renouvellement recopie l'échéance de la session qu'il renouvelle ; un
//! autre geste calcule la sienne. Le test marque donc sa session d'une échéance
//! fixe ([`marquer_session`]) : seule la création faite par le renouvellement de
//! cette session s'arrête à la barrière.
//!
//! La barrière est une ligne d'une table de lest, propre à la base du test,
//! tenue par une transaction du test ; le déclencheur la lit avant que la ligne
//! neuve soit écrite.

use kesh_db::repositories::refresh_tokens::token_digest;
use kesh_db::test_fixtures::attendre_des_requetes_en_cours_depuis;
use sqlx::{MySql, MySqlPool, Transaction};

/// Durée minimale, en millisecondes, depuis laquelle une requête doit être en
/// cours pour compter comme « en attente » ([`en_attente`]).
pub const ATTENTE_MIN_MS: i64 = 300;

/// L'échéance qui marque la session du test (fixe, lointaine, distincte de
/// toute échéance calculée).
pub const ECHEANCE: &str = "2031-03-04 05:06:07";

/// Le nom du déclencheur posé.
const NOM: &str = "t_113_6_barriere";

/// La barrière posée : tant que cette valeur vit, l'insertion visée attend.
pub struct Barriere {
    tenue: Transaction<'static, MySql>,
}

/// Donne à la session du `jeton` l'échéance [`ECHEANCE`].
pub async fn marquer_session(pool: &MySqlPool, jeton: &str) {
    let r = sqlx::query("UPDATE refresh_tokens SET expires_at = ? WHERE token = ?")
        .bind(ECHEANCE)
        .bind(token_digest(jeton))
        .execute(pool)
        .await
        .expect("marquer la session");
    assert_eq!(r.rows_affected(), 1, "montage : la session est marquée");
}

/// Pose la barrière sur la création d'une session d'échéance [`ECHEANCE`] : à
/// faire après la création des sessions du montage.
pub async fn poser(pool: &MySqlPool) -> Barriere {
    poser_si(pool, &format!("NEW.expires_at = '{ECHEANCE}'")).await
}

/// [`poser`], pour la création que désigne `condition` (une expression SQL sur
/// `NEW`, écrite par le test).
pub async fn poser_si(pool: &MySqlPool, condition: &str) -> Barriere {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS lest_barriere (id INT PRIMARY KEY) ENGINE=InnoDB; \
         INSERT IGNORE INTO lest_barriere (id) VALUES (1)",
    )
    .execute(pool)
    .await
    .expect("table de lest");
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE TRIGGER {NOM} BEFORE INSERT ON refresh_tokens FOR EACH ROW \
         BEGIN DECLARE v INT; IF {condition} THEN \
         SELECT id INTO v FROM lest_barriere WHERE id = 1 FOR UPDATE; END IF; END"
    )))
    .execute(pool)
    .await
    .expect("poser le déclencheur de barrière");
    let mut tenue = pool.begin().await.expect("transaction de la barrière");
    sqlx::query("SELECT id FROM lest_barriere WHERE id = 1 FOR UPDATE")
        .fetch_one(&mut *tenue)
        .await
        .expect("tenir la barrière");
    Barriere { tenue }
}

impl Barriere {
    /// Lève la barrière : l'insertion retenue reprend.
    pub async fn lever(self) {
        self.tenue.commit().await.expect("lever la barrière");
    }
}

/// Retire le déclencheur (avant les assertions d'état).
pub async fn retirer(pool: &MySqlPool) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP TRIGGER {NOM}")))
        .execute(pool)
        .await
        .expect("retirer le déclencheur de barrière");
}

/// Attend qu'au moins `au_moins` requêtes de la base du test soient en cours
/// depuis [`ATTENTE_MIN_MS`] : `true` quand elles sont vues, `false` si
/// `interrompre` rend vrai avant (la tâche observée a fini sans attendre).
pub async fn en_attente(
    pool: &MySqlPool,
    au_moins: i64,
    interrompre: impl FnMut() -> bool,
) -> bool {
    attendre_des_requetes_en_cours_depuis(pool, &[" "], au_moins, ATTENTE_MIN_MS, interrompre).await
}
