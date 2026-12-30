//! Story 106-1 (#2049, AC14) — le **binaire** démarre et répond sur une base
//! qui porte des numéros de client fautifs : le câblage de `main.rs` (bloc
//! 4-bis) ne quitte plus, il avertit.
//!
//! La base éphémère est montée par le vrai `MIGRATOR` (fichier inscrit à
//! `ALLOWED_REAL_MIGRATOR_FILES`) : le binaire doit trouver une base déjà
//! migrée où l'on a posé une collision entre actifs et un actif trop long. Le
//! journal du binaire va dans `sortie.log` (comme `arret_propre.rs`) ;
//! `capture_trace.rs`, abonné par fil du processus de test, ne le verrait pas.
//! Mutations : remettre `exit(1)` sur rapport non vide rougit ce test (le
//! processus sort avant `/health`) ; retirer le `warn!` aussi (journal muet).

use std::time::Duration;

use sqlx::MySqlPool;

#[path = "common/binaire_serveur.rs"]
mod binaire_serveur;

use binaire_serveur::lancer;

#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn le_binaire_demarre_et_avertit_sur_des_numeros_fautifs(pool: MySqlPool) {
    let company: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Démarrage SA', 'x', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let ligatures = "\u{FB01}".repeat(50);
    let mut ids = Vec::new();
    for (nom, numero) in [
        ("A", "DEM-1"),
        ("B", "dem-1"),
        ("Long", ligatures.as_str()),
        ("Sain", "SAIN-1"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, active, client_number) \
             VALUES (?, 'Personne', ?, TRUE, TRUE, ?) RETURNING id",
        )
        .bind(company)
        .bind(nom)
        .bind(numero)
        .fetch_one(&pool)
        .await
        .unwrap();
        ids.push(id);
    }

    let mut lance = lancer(&pool, |_| {});
    lance.attendre_pret(); // /health 200 : le binaire n'est pas sorti
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        lance
            .enfant
            .try_wait()
            .expect("état du processus")
            .is_none(),
        "le binaire est toujours vivant : {}",
        lance.texte()
    );

    let texte = lance.texte();
    let avertissements: Vec<&str> = texte
        .lines()
        .filter(|l| l.contains("Numéros de client à corriger"))
        .collect();
    assert_eq!(avertissements.len(), 1, "un seul avertissement : {texte}");
    for attendu in ["DEM-1", "dem-1", &format!("contact {}", ids[2])] {
        assert!(texte.contains(attendu), "« {attendu} » nommé : {texte}");
    }
    assert!(
        !texte
            .lines()
            .any(|l| l.contains("ERROR") && l.to_lowercase().contains("backfill")),
        "aucune ligne d'erreur de backfill : {texte}"
    );

    // La fiche saine est réconciliée par le démarrage ; les fautives non.
    let canon: Option<String> = sqlx::query_scalar(
        "SELECT CAST(client_number_canonical AS CHAR) FROM contacts WHERE id = ?",
    )
    .bind(ids[3])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(canon.as_deref(), Some("sain-1"));
}

/// #173 — `main.rs` écrit au journal l'état des proxys de confiance. La forme de la
/// ligne se prouve dans `config.rs` ; ce test prouve qu'elle s'écrit au démarrage.
/// Mutation : retirer l'appel de `ligne_des_proxys` dans `main.rs` le rougit.
#[sqlx::test(migrator = "kesh_db::MIGRATOR")]
async fn le_binaire_dit_les_proxys_de_confiance(pool: MySqlPool) {
    let mut lance = lancer(&pool, |_| {});
    lance.attendre_pret();
    let texte = lance.texte();
    let lignes = texte.matches("Proxys de confiance : aucun").count();
    assert_eq!(lignes, 1, "{texte}");
}
