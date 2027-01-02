//! Les sommes de contrôle des tables de base — extraites de `mcp_outils_e2e.rs` (Story
//! 32-9a) par la Story 66-1a (AC9), qui les réemploie pour prouver que l'e-mail d'essai
//! n'écrit rien dans les livres.

use std::collections::BTreeMap;

use sqlx::MySqlPool;

/// Pour chaque table de base du schéma courant : le nombre de lignes et la combinaison
/// (XOR) des CRC32 de ses lignes, colonnes **stockées** seules.
///
/// Témoin : plus de 40 tables lues, faute de quoi une liste vide passerait à vide.
pub async fn sommes_de_controle(pool: &MySqlPool) -> BTreeMap<String, (i64, Option<i64>)> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(table_name AS CHAR) FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    // Témoin que la liste ne passe pas à vide : le schéma de test en porte 45
    // au relevé du 2026-10-27.
    assert!(tables.len() > 40, "tables lues : {}", tables.len());
    // `CHECKSUM TABLE` n'est pas stable sur une table à colonne générée
    // virtuelle (`accounts.singleton_role` : deux mesures sans aucune écriture
    // différaient, relevé du 2026-10-27, C-32-9-45) : la somme porte sur les
    // seules colonnes **stockées**, ligne par ligne (CRC32 combinés par XOR,
    // et le nombre de lignes).
    //
    // ⚠️ Angles morts écrits (revue de code P1, B1, A9) : le XOR ne voit pas
    // l'échange des contenus de deux lignes d'une même table, ni un `|`
    // déplacé d'une colonne à la voisine ; une écriture qui ferait l'un ou
    // l'autre, et rien d'autre, passerait. Le témoin positif de
    // `aucun_outil_n_ecrit` établit qu'un UPDATE ordinaire est vu.
    let mut v = BTreeMap::new();
    for t in tables {
        let colonnes: Vec<String> = sqlx::query_scalar(
            "SELECT CAST(column_name AS CHAR) FROM information_schema.columns \
             WHERE table_schema = DATABASE() AND table_name = ? \
             AND extra NOT LIKE '%GENERATED%' ORDER BY ordinal_position",
        )
        .bind(&t)
        .fetch_all(pool)
        .await
        .unwrap();
        let liste = colonnes
            .iter()
            .map(|c| format!("COALESCE(CAST(`{c}` AS CHAR), '<nul>')"))
            .collect::<Vec<_>>()
            .join(", ");
        let (n, somme): (i64, Option<i64>) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*), CAST(BIT_XOR(CRC32(CONCAT_WS('|', {liste}))) AS SIGNED) FROM `{t}`"
        )))
        .fetch_one(pool)
        .await
        .unwrap();
        v.insert(t, (n, somme));
    }
    v
}

/// Le prochain `AUTO_INCREMENT` de chaque table de base qui en porte un
/// (`information_schema.TABLES`, lu en direct par MariaDB). Le témoin positif est à
/// l'appelant : une insertion attendue (la ligne d'audit de l'essai) doit s'y voir.
pub async fn auto_increments(pool: &MySqlPool) -> BTreeMap<String, i64> {
    let lignes: Vec<(String, Option<u64>)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(auto_increment AS UNSIGNED) \
         FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .filter_map(|(t, a)| a.map(|a| (t, a as i64)))
        .collect()
}
