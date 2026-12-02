# Epic 76 — Nettoyage, jeudi : P3 et P4 simples

*Ouvert le 2026-12-02 sur décision du Project Lead : ajouter des P3 et P4 simples à la release du vendredi
2026-12-04. **Coupure le jeudi 2026-12-03 au soir** : n'entre que ce qui est clos ; le reste part à la release
suivante. Branche `epic/76-nettoyage-jeudi`, partie de `main` à `34e48cb25`. Sans migration ni changement de
règle métier. **Une issue par story.***

## Stories

| Story | Issue | Objet | Priorité |
|---|---|---|---|
| 76-1-roles-page-utilisateurs | #1818 | page Utilisateurs : le rôle s'affiche brut dans toutes les langues | P4 |
| 76-2-mcp-instructions | #803 | MCP : le texte INSTRUCTIONS dit « en lecture seule » alors que `proposer_prompt` écrit | P3 |
| 76-3-mcp-401-id | #805 | MCP : le 401 rend un corps JSON-RPC sans `id` pour une requête bien formée | P3 |
| 76-4-manuel-restauration | #709 | manuel : le test de restauration périodique exige un SHA-256 identique de l'export | P3 |
| 76-5-taux-tva-fournisseur | #826 | facture fournisseur : le taux de TVA est arrondi en silence par sa colonne | P3 — **sortie vers l'Epic 67** le 2026-12-03 (décision du Project Lead) : elle refuse ce qui était accepté, donc release `b` (0.24.0), avec #401 |
| 76-6-refus-description | #763 | message de refus d'une description qui ne nomme pas le caractère | P3 |

## Modules (prévision)

`features/users`, `crates/kesh-api` (MCP, routes fournisseur), `kesh-i18n`, `docs/manual/fr`.
