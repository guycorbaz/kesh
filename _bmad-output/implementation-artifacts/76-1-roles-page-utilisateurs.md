# Story 76-1-roles-page-utilisateurs : La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

## Story

En tant qu'**Administrateur**,
je veux **voir le rôle des utilisateurs dans la langue de l'interface**, dans la liste comme dans les deux listes de choix,
afin de **ne pas lire « Admin », « Comptable », « Consultation » en français sur une interface allemande, italienne ou anglaise**.

- Issue : [#1818](https://github.com/guycorbaz/kesh/issues/1818) (P4). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Frontend et catalogues i18n seulement. Aucune migration, aucun changement d'API ni de règle métier** : la valeur envoyée au serveur reste la valeur brute (`Admin`, `Comptable`, `Consultation`).
- Modules (trois) : `frontend` (route `users` et un petit module `features/users`), `kesh-i18n` (quatre catalogues), `docs/manual/fr`.

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `frontend/src/routes/(app)/users/+page.svelte` : colonne de la liste `:329` (`<Table.Cell>{user.role}</Table.Cell>`) ; liste de choix de la création `:402-411` (déclencheur `{createRole}` en `:404`, entrées `:408` `label={role}`) ; liste de choix de la modification `:438-447` (déclencheur et entrées `:444`). Aucun `i18nMsg` n'est importé dans la page ; `ROLES: Role[] = ['Admin', 'Comptable', 'Consultation']` en `:15`.
- **La page entière est en français en dur** (« Vous », « Actif », « Rôle », titres de dialogues) : le périmètre de cette story est **le seul rôle**, comme l'issue ; le reste de la page n'est pas traduit ici (ouvrir une issue séparée, à la décision du Project Lead).
- **Les clés `layout-role-*` de l'issue ne sont pas dans `main`.** `git grep layout-role` sur `main` (`34e48cb25`) : zéro ligne. Elles existent sur `epic/71-corrections-0204` (story 71-2a : `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`, dans les quatre `messages.ftl`), **branche d'un autre epic, pas encore dans `main`** ; « une branche d'epic n'est pas une base » (CLAUDE.md § Cadence).
- Aucun test E2E ne s'appuie sur le texte du rôle (`frontend/tests/e2e/users.spec.ts` : aucune occurrence de `Comptable` ni de `Consultation`).
- `lint-i18n-ownership` ne contrôle que `src/lib/features/` : une clé de domaine `users-` s'emploie librement depuis `features/users/`.

## Décision à confirmer (D1)

- **D1 — Clés propres `users-role-admin`, `users-role-comptable`, `users-role-consultation`, non les `layout-role-*`.** *Motif* : reprendre les `layout-role-*` lierait cette story à l'Epic 71, qui n'entre dans `main` qu'à l'intégration du vendredi ; une story qui dépend d'une branche non fusionnée ne peut pas se clore le jeudi. **Valeurs identiques à celles de la 71-2a** (fr : Admin, Comptable, Consultation ; de : Administrator, Buchhalter, Lesezugriff ; en : Administrator, Accountant, Read-only ; it : Amministratore, Contabile, Consultazione), pour que la coque et la page disent la même chose. **Conséquence signalée, non traitée** : trois libellés en double entre la coque et la page ; l'unification (la coque reprendrait `users-role-*`, ou l'inverse) se fait **après** l'entrée de l'Epic 71 dans `main`, par une issue `technical-debt` P4 que l'orchestrateur ouvre au tag. Si le Project Lead préfère les `layout-role-*` : la story attend l'Epic 71 et sort de la release.

## Critères d'acceptation

- **AC1 — La colonne Rôle.** Pour chacun des trois rôles, la cellule de la liste montre le libellé de la langue de l'interface (via `i18nMsg('users-role-…', <fr>)`). Un rôle inconnu du client s'affiche **brut**, sans erreur.
- **AC2 — Les deux listes de choix.** Le déclencheur **et** les entrées de la création et de la modification montrent le libellé traduit ; la **valeur** de chaque entrée, et celle envoyée en `POST /users` et `PUT /users/{id}`, reste `Admin` | `Comptable` | `Consultation`.
- **AC3 — Un seul endroit.** Un module `frontend/src/lib/features/users/roles.ts` porte `roleLabel(role)` et `ROLE_OPTIONS` (valeur brute + libellé) ; la page n'a plus de `ROLES` ni de `{user.role}` brut.
- **AC4 — Les catalogues.** Les trois clés existent dans `fr-CH`, `de-CH`, `en-CH`, `it-CH` (valeurs de D1), au domaine `users-` ; `npm run test:unit -- i18n-keys` vert, `sitesTotal` **recompté depuis la source** (le test le dit) ; parité des quatre locales vérifiée par la garde existante.
- **AC5 — Le manuel.** Voir § Manuel.
- **AC6 — Notes de version.** « La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818). »

## Tests rouges d'abord

1. `frontend/src/lib/features/users/roles.test.ts` (nouveau) : `ROLE_OPTIONS.map(o => o.value)` égale exactement `['Admin','Comptable','Consultation']` ; `roleLabel('Consultation')` passe par la clé `users-role-consultation` (mock `i18nMsg` qui rend `⟦clé⟧`, comme `layout-i18n.test.ts`) ; `roleLabel('Inconnu')` rend `Inconnu`.
2. `frontend/src/routes/(app)/users/users-roles-page.test.ts` (nouveau, `@testing-library/svelte`, modèle `rules-page.test.ts`) : `apiClient` simulé rend trois utilisateurs, un par rôle ; la page rendue montre `⟦users-role-admin⟧`, `⟦users-role-comptable⟧`, `⟦users-role-consultation⟧` dans la colonne et **ni** `Admin` **ni** `Comptable` bruts comme texte de cellule. **Rouge** sur le code actuel (la cellule porte `Comptable`).
3. Le test 1 est rouge à la création du module (module absent), le test 2 sur la page.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : la cellule redevient `{user.role}` → le test 2 rougit.
- **M2** : `ROLE_OPTIONS` met le **libellé** en `value` → le test 1 rougit (la valeur envoyée ne serait plus la valeur brute).
- **M3** : `roleLabel` rend toujours le français (fallback sans clé) → le test 1 rougit sur le mock.

## Recette visuelle (CLAUDE.md § Recette visuelle)

Colonne ajoutée à aucun écran, mais **un état d'écran change** : captures sur la base de démonstration, thème clair, dans `kesh-gate-logs/e76/76-1/` — la liste des utilisateurs en **fr-CH** et en **de-CH** (trois rôles visibles), la liste de choix de la création ouverte en **en-CH**, et celle de la modification en **it-CH**. Jointes au Dev Agent Record et au prompt de la revue.

## Manuel

`docs/manual/fr/admin-manual.tex`, § *Création des utilisateurs et rôles* (l. 1770 environ) : après la phrase « Kesh définit exactement ces trois rôles », ajouter que **l'écran Utilisateurs affiche le rôle dans la langue de l'interface** (le français garde « Admin », « Comptable », « Consultation » ; les autres langues emploient leurs propres libellés) et que le **rôle enregistré ne change pas de langue avec l'interface**. Le manuel n'existe qu'en français : pas de DE/IT/EN à tenir (README seulement). Le PDF **ne se commite pas** dans la branche de la story (régénéré à la release). Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Notes de version

Voir AC6.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-1`, branche `story/76-1-roles-page-utilisateurs`, port **3761**, base `kesh_761`, base E2E `kesh_e2e_761`. Gate ciblé : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, puis `build` ; gate complet au push (CLAUDE.md § Test Locally First). E2E : `users.spec.ts` en ciblé, la suite complète au dernier commit de code.

## Dev Notes

- Modèle de test : `frontend/src/routes/(app)/reconciliation/rules/rules-page.test.ts` (rendu de page, mocks) et `layout-i18n.test.ts` de l'Epic 71 (mock `i18nMsg` marqué).
- Ne pas toucher au type `Role` (`$lib/shared/types/user`) ni aux comparaisons `=== 'Admin'` des autres écrans : ce sont des valeurs, pas des textes.
- `i18nMsg(key, fallback)` : `frontend/src/lib/shared/utils/i18n.svelte.ts:19`.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
