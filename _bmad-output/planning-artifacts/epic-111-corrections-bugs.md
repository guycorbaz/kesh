# Epic 111 — Corrections de bugs après la 0.28.0

*Kickoff du 2026-12-20 (Opus 5.5).* Branche : `epic/111-corrections-bugs`.

**Lecture du code et base.** Les fiches se rédigent et se valident sur la branche de release de la 0.28.0 (`release/2026-12-22`), qui porte les Epics 108, 110, la partie close du 72 et la PR #2185 (règle du 2026-12-04 sur les fiches dont le code change dans un epic pas encore dans `main`). **Le développement part de `main` après l'entrée de la 0.28.0** : la branche d'epic, qui ne porte d'ici là que des fiches, est alors rebasée sur `main`.

**Release visée** : celle qui suit la 0.28.0 (numéro provisoire jusqu'au tag). **Sans migration.** L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

**Origine** : tri du 2026-12-20 (baisse du stock d'issues), ouverture et rédaction des fiches décidées par Guy le 2026-12-20. **Décompte au kickoff** (2026-12-20, `gh issue list`) : **898** issues ouvertes, dont **316** bugs (`bug` ou `known-failure`) et 2 P1 (#936, traitée par la 108-1 ; #2167, corrigée par Beat, PR #2185).

**Objectif** : neuf issues fermées, dont huit bugs. Un objectif, non une barrière. Aucun P1 n'est à prendre ; les cinq P2 sont tous les P2 de comportement restants hors epics réservés et hors milestone v0.28.0.

## Stories

Ordre : priorité, puis usage réel du Project Lead, puis ancienneté. Une issue par story.

| Story | Issue | Priorité | Modules | Motif |
|---|---|---|---|---|
| **111-1-facture-fournisseur-plafonds** | #825 | P2 | kesh-core (purchase.rs), kesh-db (supplier_invoices.rs, errors.rs), kesh-api (routes/limits.rs, invoices.rs, supplier_invoices.rs, errors.rs), kesh-i18n — quatre modules | Facture fournisseur sans plafond de quantité, de prix ni de total : `quantity * unit_price` sans `checked_mul` fait paniquer sur dépassement (lignes 400 et 426 citées par l'issue ; aucun `MAX_*`/`checked_mul` au fichier, `grep` vide vérifié) ; usage réel : factures fournisseur et pain.001. |
| **111-2-compte-parent-non-imputable-trace** | #1432 | P2 | kesh-db (repositories/accounts.rs) | Un compte rendu non imputable parce qu'il devient parent n'a ni ligne d'audit ni incrément de `version` (`UPDATE accounts SET postable = FALSE` aux lignes 401, 1746, 2618, vérifié) : piste de contrôle incomplète. |
| **111-3-e2e-pool-timed-out** | #1666 | P2 | tests E2E (kesh-api, harnais de fixtures) | « pool timed out » en cascade au premier passage de l'E2E complet ; revu le 2026-12-14 (91 échecs, 81 `pool timed out`, Epic 104) : le gate complet lui-même n'est plus fiable tant que la cause (fuite de connexions ?) n'est pas établie ; story d'enquête d'abord. |
| **111-4-accueil-tuile-comptes-consultation** | #2180 | P2 | frontend (features/homepage/BankAccountsCard.svelte) | Rôle Consultation : la tuile de l'accueil lui propose de lier un compte au plan, geste qu'il n'a pas (règle de Guy du 2026-12-15) ; lecture du code : lien `/bank-accounts` sans test de rôle, ligne 60. |
| **111-5-import-bancaire-depot-consultation** | #2182 | P2 | frontend (routes/(app)/bank-import/+page.svelte) | Rôle Consultation : zone de dépôt d'un relevé affichée alors que le serveur refuse en 403 ; `<BankImportUpload>` sans condition de rôle (ligne 113, vérifié). |
| **111-6-sauvegarde-auto-champ-vide** | #1813 | P3 | frontend (features/admin-backup/) | Sauvegarde automatique : un champ vidé (intervalle, rétention) devient 0 sans message ; usage réel : sauvegardes ; modèle : `integerOf`, déjà employé aux rappels. |
| **111-7-total-de-ligne-arrondi-ecran** | #1443 | P3 | frontend (features/invoices/invoice-helpers.ts) ; kesh-db en lecture | Total de ligne arrondi au pair au serveur, au demi supérieur à l'écran : écart d'un dix-millième, parfois d'un centime ; l'écran s'aligne sur le serveur (qui fait foi), donc aucune facture déjà émise ne change ; usage réel : factures clients émises par Guy. |
| **111-8-reglements-part-frais-rappel** | #1826 | P3 | kesh-api (liste des règlements) + frontend | Rappels : la liste des règlements d'une facture ne rend pas la part de frais de chaque règlement, l'écran ne peut donc pas nommer le règlement qui empêche d'annuler un rappel ; ajout d'un champ, `c` ; usage réel : rappels. |
| **111-9-carte-de-credit-facture-client** | #1033 | P3 | kesh-reconciliation / kesh-api (proposition « facture ») | Une transaction de carte de crédit peut régler une facture client par la proposition de la réconciliation (le dialogue de règlement le refuse déjà : `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`) : règlement porté sur un mauvais compte. |
| **111-10-solde-dette-epic** | — | — | selon la dette | story de solde ; plafond : trois issues |

**Dix stories**, solde compris. **Si la semaine ne tient pas**, sortent dans cet ordre : 111-9, 111-8, 111-7, 111-6 ; les P2 restent.

## Points à trancher à la fiche

- **111-1 (#825)** : **tranché par Guy le 2026-12-20** — les plafonds de ligne de la facture client, refus 400 et non panique ; aucune limite du nombre de lignes ; refus clair d'un total de facture que la base ne peut enregistrer (valeur du plafond de total : question Q7, recommandation 10^14). Règle visible : au manuel.
- **111-2 (#1432)** : la fiche a écarté l'incrément de `version` du parent (pas de 409 neuf pour un client à l'ancienne version) ; seule la trace au journal d'audit est ajoutée. Livrée le 2026-12-21.
- **111-3 (#1666)** : enquête d'abord (reproduire, mesurer les connexions du pool), correction ensuite ; peut se clore par un rapport si la cause ne s'établit pas.
- **111-4 et 111-5** : déployer le motif de la 101-2 (un rôle ne voit pas ce qu'il ne peut faire), sans le réinventer.
- **111-7 (#1443)** : l'écran s'aligne sur le serveur, jamais l'inverse : aucune facture émise ne change.

## Dépendances et recoupements

- **Dépend de** la 0.28.0 dans `main`. Ne bloque rien.
- **Epic 80** (baux et loyers) : `repositories/accounts.rs` ↔ 111-2 ; le second arrivé résout.
- **Epic 72** (comptes clients) : `kesh-reconciliation/src/matching.rs` et `routes/reconciliation.rs` ↔ 111-9.
- **Epic 112** (nettoyage, en parallèle) : catalogues i18n, `i18n-keys.test.ts`, manuels ; 112-4 (specs E2E) ↔ 111-3.
- **Recoupements internes** : `routes/invoices.rs` ↔ 111-1 (bornes extraites vers `limits.rs`) et 111-8 (réponse des règlements) ; catalogues i18n et `sitesTotal` de `i18n-keys.test.ts` ↔ 111-1, 111-4, 111-6, 111-8, 111-9 — chaque story dans son bloc, les compteurs se recomptent après fusion.
- **Contributeur** : liste soumise à l'agent de Beat le 2026-12-20, avant la rédaction des fiches.

## Gates

Gate complet et E2E complet à la clôture de chaque story ; gate complet même en cours de boucle pour la 111-2 (repository). Recette visuelle pour les 111-4 à 111-8, captures hors dépôt (`kesh-gate-logs/e111/`).
