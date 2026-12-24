//! Les interblocages déterministes des tests « route victime » (Story 84-7,
//! C-7-1 ; patron de la Story 15-5e1, `rejeu_interblocage_e2e.rs`).
//!
//! InnoDB annule, dans un cycle, la transaction **la plus légère**. Une
//! transaction de test alourdie par un lest gagne donc le cycle qu'elle forme
//! avec une route : c'est la route qui est annulée, puis rejouée par son
//! enveloppe — ce que le test veut voir.

use sqlx::{MySql, MySqlPool, Transaction};

/// Une transaction de test **alourdie** : 500 lignes insérées dans une table de
/// lest, hors de tout flux métier (le DDL se fait hors transaction).
pub async fn transaction_lourde(pool: &MySqlPool) -> Transaction<'static, MySql> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS lest_rejeu (id INT AUTO_INCREMENT PRIMARY KEY, x INT) \
         ENGINE=InnoDB",
    )
    .execute(pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    for _ in 0..10 {
        sqlx::query("INSERT INTO lest_rejeu (x) SELECT seq FROM seq_1_to_50")
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx
}
