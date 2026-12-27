# Correctif #1666 — lentilles des revues de code

Résumé des axes demandés aux deux passes complètes, repris de l'en-tête et des sections de leurs rapports (tenus hors
du dépôt, sous `kesh-gate-logs/fix-1666/`). Contexte frais, lecture seule, aucune mutation du code ; liste des axes
exercés et non exercés exigée.

## Passe 1 — complète (Opus), sur a44783a37 et 7c9ac17dc

1. La prémisse, à la source de sqlx-core et sqlx-mysql 0.8.6 : restitution non bornée, fermeture sur erreur du
   crochet, abandon pendant `prepare_statement`, autres points d'abandon.
2. Une connexion désynchronisée peut-elle revenir au pool comme saine ?
3. Le délai de 5 s face au travail long, aux verrous nommés et à `FOREIGN_KEY_CHECKS`.
4. Les autres pools ; l'horloge de tokio.
5. Le test : rouge pour la bonne raison, intermittence, fuites.
6. La documentation et le manuel (PDF aplati compris).
7. Les règles du dépôt.

## Passe 2 — complète (Fable), sur les cinq commits de la branche

1. Le `ROLLBACK` en tête du crochet peut-il annuler un travail voulu ? Inventaire clos des sites (transactions
   brutes, `SAVEPOINT`, `close_on_drop`, verrous nommés, migrations, `COMMIT` abandonné en vol).
2. L'ordre des instructions à la restitution.
3. Le cas inverse : du code qui dépendrait d'une transaction orpheline validée plus tard.
4. L'isolation : `SET TRANSACTION` sans `SESSION` et le crochet (vérifié au client `mariadb`).
5. Les autres pools (MCP, seed, démarrage).
6. Les tests : ce qu'ils prouvent, fuites, exécution en série.
7. Manuel (PDF aplati compris) et documentation.
8. Règles : mots-clés de fermeture, chemins de la station, migrations.
