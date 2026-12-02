# Story 76-1-roles-page-utilisateurs : La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

## Story

En tant qu'**Administrateur**,
je veux **voir le rôle des utilisateurs dans la langue de l'interface**, dans la liste comme dans les deux listes de choix,
afin de **ne pas lire « Admin », « Comptable », « Consultation » en français sur une interface allemande, italienne ou anglaise**.

- Issue : [#1818](https://github.com/guycorbaz/kesh/issues/1818) (P4). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Frontend et catalogues i18n seulement. Aucune migration, aucun changement d'API ni de règle métier** : la valeur envoyée au serveur reste la valeur brute (`Admin`, `Comptable`, `Consultation`).
- Modules (deux) : `frontend` (route `users`, aide `shared/utils/role-label.ts`, coque `routes/(app)/+layout.svelte` pour l'appel de l'aide) et `docs/manual/fr`. **Aucun catalogue modifié** (clés de la 71-2a, D1).
- **Dépendance** : l'Epic 71 (0.23.0) dans `main` avant le développement (D1). Release de cette story : la première qui suit la 0.23.0.

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `frontend/src/routes/(app)/users/+page.svelte` : colonne de la liste `:329` (`<Table.Cell>{user.role}</Table.Cell>`) ; liste de choix de la création `:402-411` (déclencheur `{createRole}` en `:404`, entrées `:408` `label={role}`) ; liste de choix de la modification `:438-447` (déclencheur et entrées `:444`). Aucun `i18nMsg` n'est importé dans la page ; `ROLES: Role[] = ['Admin', 'Comptable', 'Consultation']` en `:15`.
- **La page entière est en français en dur** (« Vous », « Actif », « Rôle », titres de dialogues) : le périmètre de cette story est **le seul rôle**, comme l'issue ; le reste de la page n'est pas traduit ici (ouvrir une issue séparée, à la décision du Project Lead).
- **Les clés `layout-role-*` de l'issue ne sont pas dans `main`.** `git grep layout-role` sur `main` (`34e48cb25`) : zéro ligne. Elles existent sur `epic/71-corrections-0204` (story 71-2a : `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`, dans les quatre `messages.ftl`), **branche d'un autre epic, pas encore dans `main`** ; « une branche d'epic n'est pas une base » (CLAUDE.md § Cadence). **Relu à la validation P1 (2026-12-02)** : `origin/main` est encore à `34e48cb25`, l'Epic 71 entre dans la 0.23.0 (décision du Project Lead du 2026-12-02) : le développement attend cette fusion (D1). La coque lit le rôle par une chaîne `if` de trois appels littéraux (`+layout.svelte:339-343` de la branche d'epic), fallback `layout-user-fallback` quand le rôle est absent.
- Aucun test E2E ne s'appuie sur le texte du rôle (`frontend/tests/e2e/users.spec.ts` : aucune occurrence de `Comptable` ni de `Consultation`).
- `lint-i18n-ownership` ne contrôle que `src/lib/features/` : une clé de domaine `users-` s'emploie librement depuis `features/users/`.

## Décision à confirmer (D1)

- **D1 (réécrite à la validation P1, 2026-12-02) — On reprend les clés `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation` de la 71-2a ; aucune clé neuve, aucun catalogue modifié.** *Motif* : le Project Lead a décidé le 2026-12-02 que l'Epic 71 entre dans la release 0.23.0, publiée le jour même ; l'Epic 76 partira donc **après** lui, et les clés seront dans `main`. Créer `users-role-*` doublerait trois libellés dans quatre catalogues et obligerait à une issue d'unification. Valeurs (déjà au catalogue de la 71-2a) : fr Admin, Comptable, Consultation ; de Administrator, Buchhalter, Lesezugriff ; en Administrator, Accountant, Read-only ; it Amministratore, Contabile, Consultazione. **Attente du développement** : il ne commence pas avant que la 0.23.0 soit fusionnée dans `main` ; contrôle d'entrée, `git grep -c "layout-role-" -- crates/kesh-i18n/locales` doit rendre **3** par catalogue (fr-CH, de-CH, en-CH, it-CH). Si le compte est inférieur, la story attend (jamais de repli sur `users-role-*`, jamais de reprise depuis la branche d'epic).
- **D1-bis — Où vit l'aide : `frontend/src/lib/shared/utils/role-label.ts`, non `features/users/`.** `lint-i18n-ownership` (`scripts/lint-i18n-ownership.js:184-190`, qui parcourt aussi les `.ts`) exige qu'une clé employée sous `src/lib/features/users/` commence par `users` : `layout-role-*` y serait une violation (la liste `KNOWN_VIOLATIONS` n'est pas à enrichir pour cela). Les `routes/` et `shared/` ne sont pas parcourus par ce lint. L'aide porte **trois appels littéraux** (un `switch` sur la valeur : les gardes i18n lisent des clés littérales, comme la 71-2a), avec les **mêmes replis que la coque** (`'Admin'`, `'Comptable'`, `'Consultation'`) : la garde « une clé, un repli » (`i18n-un-repli-par-cle.test.ts`) l'exige entre deux sites de la même clé. **La coque (`routes/(app)/+layout.svelte`, menu de profil) appelle cette aide** à la place de sa chaîne `if` (DRY : sinon trois libellés et leurs replis écrits deux fois) ; le test `layout-i18n.test.ts` de la 71-2a, qui reste inchangé, est le garde de ce transfert, et `sitesTotal` ne bouge pas par ce transfert (−3 dans la coque, +3 dans l'aide).

## Critères d'acceptation

- **AC1 — La colonne Rôle.** Pour chacun des trois rôles, la cellule de la liste montre le libellé de la langue de l'interface (via `roleLabel`, clés `layout-role-*`). Un rôle inconnu du client s'affiche **brut**, sans erreur.
- **AC2 — Les deux listes de choix.** Le déclencheur **et** les entrées de la création et de la modification montrent le libellé traduit ; la **valeur** de chaque entrée, et celle envoyée en `POST /users` et `PUT /users/{id}`, reste `Admin` | `Comptable` | `Consultation`.
- **AC3 — Un seul endroit.** Un module `frontend/src/lib/shared/utils/role-label.ts` (D1-bis) porte `roleLabel(role)` et `ROLE_OPTIONS` (valeur brute + libellé) ; la page n'a plus de `ROLES` ni de `{user.role}` brut, et la coque appelle `roleLabel` au lieu de sa chaîne `if`.
- **AC4 — Les catalogues.** Aucun catalogue ne change ; les trois clés `layout-role-*` existent dans les quatre (contrôle d'entrée de D1), `npm run test:unit -- i18n-keys` et `i18n-un-repli-par-cle` verts, `sitesTotal` **recompté depuis la source** (attendu inchangé : −3 dans la coque, +3 dans l'aide ; s'il bouge, le dire) ; `npm run lint-i18n-ownership` vert **sans** entrée neuve dans `KNOWN_VIOLATIONS`.
- **AC5 — Le manuel.** Voir § Manuel.
- **AC6 — Notes de version.** « La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818). »

## Tests rouges d'abord

1. `frontend/src/lib/shared/utils/role-label.test.ts` (nouveau) : `ROLE_OPTIONS.map(o => o.value)` égale exactement `['Admin','Comptable','Consultation']` ; `roleLabel` des trois rôles passe par `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation` (mock `i18nMsg` qui rend `⟦clé⟧`, comme `layout-i18n.test.ts`) ; `roleLabel('Inconnu')` rend `Inconnu`. **Garde du catalogue** dans le même fichier : les quatre `messages.ftl` portent chacun les trois clés (lecture de `crates/kesh-i18n/locales/*/messages.ftl`) ; ce test **rougit tant que la 71-2a n'est pas dans `main`**, ce qui matérialise l'attente de D1.
2. `frontend/src/routes/(app)/users/users-roles-page.test.ts` (nouveau, `@testing-library/svelte`, modèle `users-dates-page.test.ts` pour les mocks `auth`/`api-client`, plus un mock de `$lib/shared/utils/i18n.svelte` rendant `⟦clé⟧`) : trois utilisateurs, un par rôle ; la page montre `⟦layout-role-admin⟧`, `⟦layout-role-comptable⟧`, `⟦layout-role-consultation⟧` dans la colonne et **aucun** rôle brut comme texte de cellule. **Rouge** sur le code actuel.
3. Même fichier, **les listes de choix** (AC2, absente de la fiche première version) : clic sur `user-create-button`, le déclencheur `#create-role` porte `⟦layout-role-comptable⟧` (valeur par défaut `Comptable`) ; ouvrir la liste (clic sur le déclencheur) et constater que les trois entrées portent les trois libellés ; idem pour la modification (clic sur le bouton d'édition d'une ligne, déclencheur `#edit-role`). Si bits-ui n'ouvre pas la liste en jsdom, le dire au Dev Agent Record et porter l'assertion des entrées à la recette visuelle, **jamais** la retirer en silence (la 71-2a a le même cas pour le `DropdownMenu`). Une valeur d'entrée reste brute : `POST` simulé, corps contenant `role: 'Comptable'`.
4. Le test 1 est rouge à la création du module (absent), les tests 2 et 3 sur la page. `layout-i18n.test.ts` (71-2a) reste vert après le transfert de la coque.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : la cellule redevient `{user.role}` → le test 2 rougit.
- **M2** : `ROLE_OPTIONS` met le **libellé** en `value` → le test 1 rougit (la valeur envoyée ne serait plus la valeur brute).
- **M3** : `roleLabel` rend toujours le français (fallback sans clé) → le test 1 rougit sur le mock.
- **M4** : le déclencheur de la liste de création redevient `{createRole}` brut → le test 3 rougit. **M5** : la coque reprend un libellé en dur pour `Consultation` → `layout-i18n.test.ts` rougit.

## Recette visuelle (CLAUDE.md § Recette visuelle)

Colonne ajoutée à aucun écran, mais **un état d'écran change** : captures sur la base de démonstration, thème clair, dans `kesh-gate-logs/e76/76-1/` — la liste des utilisateurs en **fr-CH** et en **de-CH** (trois rôles visibles), la liste de choix de la création ouverte en **en-CH**, et celle de la modification en **it-CH**. Jointes au Dev Agent Record et au prompt de la revue.

## Manuel

`docs/manual/fr/admin-manual.tex`, § *Création des utilisateurs et rôles* (l. 1770 environ) : après le paragraphe « Kesh définit exactement ces trois rôles (`Role::Admin`, …) … ni de sélecteur de société » (l. 1783-1786, relue à la validation P1 : le tableau des rôles finit à `:1782`), ajouter que **l'écran Utilisateurs, comme le menu utilisateur, affiche le rôle dans la langue de l'interface**, avec le tableau des correspondances (fr Admin / Comptable / Consultation ; de Administrator / Buchhalter / Lesezugriff ; en Administrator / Accountant / Read-only ; it Amministratore / Contabile / Consultazione), que ce sont **les mêmes trois rôles** dont la première colonne du tableau donne le nom enregistré, et que le **rôle enregistré et envoyé au serveur ne change pas avec la langue**. La phrase du manuel de l'utilisateur (`user-manual.tex:131` et `:158`, « affiche votre rôle ») est traitée par la 71-2a. Le manuel n'existe qu'en français : pas de DE/IT/EN à tenir (README seulement). Le PDF aplati (`admin-manual.pdf`, 0.22.0) ne dit rien de la langue du rôle : l'ajout est neuf, pas une correction. Le PDF **ne se commite pas** dans la branche de la story (régénéré à la release). Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Notes de version

Voir AC6.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-1`, branche `story/76-1-roles-page-utilisateurs`, port **3761**, base `kesh_761`, base E2E `kesh_e2e_761`. Gate ciblé : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, puis `build` ; gate complet au push (CLAUDE.md § Test Locally First). E2E : `users.spec.ts` en ciblé, la suite complète au dernier commit de code.

## Dev Notes

- Modèle de test : `frontend/src/routes/(app)/reconciliation/rules/rules-page.test.ts` (rendu de page, mocks) et `layout-i18n.test.ts` de l'Epic 71 (mock `i18nMsg` marqué).
- Ne pas toucher au type `Role` (`$lib/shared/types/user`) ni aux comparaisons `=== 'Admin'` des autres écrans : ce sont des valeurs, pas des textes.
- `i18nMsg(key, fallback)` : `frontend/src/lib/shared/utils/i18n.svelte.ts:19`.
- Les tests existants de la page (`users-page.test.ts`, `users-dates-page.test.ts`) ne lisent aucun texte de rôle (relevé à la P1) ; `users-dates-page.test.ts` ne simule pas `i18n.svelte` : `i18nMsg` rend le repli, donc `Comptable`, inchangé.
- Le texte « Rôle » du libellé de champ et le reste de la page restent en français (hors périmètre, comme l'issue).

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1, voir § Validation P1 ; statut laissé `drafted` : la passe a rendu deux MEDIUM, la *Review Iteration Rule* appelle une passe P2 (Opus, contexte frais) avant `ready-for-dev`. Développement, ensuite, après la fusion de la 0.23.0 dans `main`.

## Validation P1

Passe 1, complète, contexte frais (Sonnet 5.5, `bmad-create-story validate`). **Décompte : 0 CRITICAL / 0 HIGH / 2 MEDIUM / 3 LOW, tous remédiés.**

- **M1 (MEDIUM, décision du Project Lead du 2026-12-02)** : D1 créait `users-role-*` en double des `layout-role-*` ; réécrite pour reprendre les clés de la 71-2a, avec attente de la 0.23.0 dans `main` et contrôle d'entrée (D1).
- **M2 (MEDIUM)** : l'aide prévue en `features/users/roles.ts` aurait employé `layout-role-*` sous un dossier que `lint-i18n-ownership` parcourt (`.ts` compris) et fait échouer ; déplacée dans `shared/utils/role-label.ts`, la coque l'appelle (D1-bis, AC3) ; replis identiques exigés par `i18n-un-repli-par-cle`.
- **L1** : les listes de choix (AC2) n'avaient aucun test ; test 3 et M4 ajoutés (avec repli déclaré si jsdom n'ouvre pas la liste). **L2** : citation du manuel fausse (la phrase « exactement ces trois rôles » est à `admin-manual.tex:1783`, non avant le tableau) ; correspondances par langue ajoutées au manuel (règle du 2026-12-02 : toute règle visible s'écrit). **L3** : AC4 et modules mis à jour (aucun catalogue ; deux modules).

**Axes exercés** : réalité du symptôme au code (`+page.svelte:15`, `:329`, `:402-411`, `:438-447`) ; clés `layout-role-*` dans les quatre catalogues de `origin/epic/71-corrections-0204` et absence dans `main` (`34e48cb25`) ; coque de la 71-2a (`+layout.svelte:339-343`) ; règle de propriété des clés (`lint-i18n-ownership.js:184-190`, parcours `.ts`) ; garde « un repli par clé » et mécanisme de `sitesTotal` ; tests existants de la page et specs E2E (aucun texte de rôle) ; AC, test rouge, mutations ; manuel FR `.tex` et PDF aplati (admin) ; autres textes de rôle (grep `Comptable`/`Consultation` dans `docs/`, `website/`, `README.md` : valeurs enregistrées seulement, aucun libellé affiché à changer). **Non exercés** : exécution des tests et du lint ; comportement de bits-ui `Select` en jsdom ; rendu réel ; manuels DE, IT, EN (seul un `README.md`) ; brochure.
