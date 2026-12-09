# Story 76-1-roles-page-utilisateurs : La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818)

Status: done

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

- **Pas déjà corrigée.** `frontend/src/routes/(app)/users/+page.svelte` : colonne de la liste `:329` (`<Table.Cell>{user.role}</Table.Cell>`) ; liste de choix de la création `:402-411` (déclencheur `{createRole}` en `:404`, entrées `:408` `label={role}`) ; liste de choix de la modification `:438-447` (déclencheur et entrées `:444`). Aucun `i18nMsg` n'est importé dans la page ; `ROLES: Role[] = ['Admin', 'Comptable', 'Consultation']` en `:16` (relu à la P2 ; `:15` est `PAGE_SIZE`). Les entrées portent aussi `label={role}` (`:408`, `:444`), que bits-ui emploie pour la recherche au clavier.
- **La page entière est en français en dur** (« Vous », « Actif », « Rôle », titres de dialogues) : le périmètre de cette story est **le seul rôle**, comme l'issue ; le reste de la page n'est pas traduit ici (l'issue #1777 existe déjà, à la décision du Project Lead).
- **Les clés `layout-role-*` de l'issue ne sont pas dans `main`.** `git grep layout-role` sur `main` (`34e48cb25`) : zéro ligne. Elles existent sur `epic/71-corrections-0204` (story 71-2a : `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation`, dans les quatre `messages.ftl`), **branche d'un autre epic, pas encore dans `main`** ; « une branche d'epic n'est pas une base » (CLAUDE.md § Cadence). **Relu à la validation P1 (2026-12-02)** : `origin/main` est encore à `34e48cb25`, l'Epic 71 entre dans la 0.23.0 (décision du Project Lead du 2026-12-02) : le développement attend cette fusion (D1). La coque lit le rôle par une chaîne `if` de trois appels littéraux (`+layout.svelte:339-343` de la branche d'epic), fallback `layout-user-fallback` quand le rôle est absent (relu à la P2 : `:345-349` sur `origin/release/2026-12-02`, `afbbd778e`, qui portera la 0.23.0 ; les numéros se relisent sur `main` au développement).
- Aucun test E2E ne s'appuie sur le texte du rôle (`frontend/tests/e2e/users.spec.ts` : aucune occurrence de `Comptable` ni de `Consultation`).
- `lint-i18n-ownership` ne contrôle que `src/lib/features/` : une clé de domaine `users-` s'emploie librement depuis `features/users/`.

## Décision à confirmer (D1)

- **D1 (réécrite à la validation P1, 2026-12-02) — On reprend les clés `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation` de la 71-2a ; aucune clé neuve, aucun catalogue modifié.** *Motif* : le Project Lead a décidé le 2026-12-02 que l'Epic 71 entre dans la release 0.23.0, publiée le jour même ; l'Epic 76 partira donc **après** lui, et les clés seront dans `main`. Créer `users-role-*` doublerait trois libellés dans quatre catalogues et obligerait à une issue d'unification. Valeurs (déjà au catalogue de la 71-2a) : fr Admin, Comptable, Consultation ; de Administrator, Buchhalter, Lesezugriff ; en Administrator, Accountant, Read-only ; it Amministratore, Contabile, Consultazione. **Attente du développement** : il ne commence pas avant que la 0.23.0 soit fusionnée dans `main` ; contrôle d'entrée, `git grep -c "layout-role-" -- crates/kesh-i18n/locales` doit rendre **3** par catalogue (fr-CH, de-CH, en-CH, it-CH). Si le compte est inférieur, la story attend (jamais de repli sur `users-role-*`, jamais de reprise depuis la branche d'epic).
- **D1-bis — Où vit l'aide : `frontend/src/lib/shared/utils/role-label.ts`, non `features/users/`.** `lint-i18n-ownership` (`scripts/lint-i18n-ownership.js:184-190`, qui parcourt aussi les `.ts`) exige qu'une clé employée sous `src/lib/features/users/` commence par `users` : `layout-role-*` y serait une violation (la liste `KNOWN_VIOLATIONS` n'est pas à enrichir pour cela). Les `routes/` et `shared/` ne sont pas parcourus par ce lint. L'aide porte **trois appels littéraux** (un `switch` sur la valeur : les gardes i18n lisent des clés littérales, comme la 71-2a), avec les **mêmes replis que la coque** (`'Admin'`, `'Comptable'`, `'Consultation'`), égaux aux valeurs du catalogue `fr-CH` : c'est `i18n-repli-divergent-actif.test.ts` (sans filtre de préfixe, clés présentes au catalogue `fr-CH`) qui le contrôle ; `i18n-un-repli-par-cle.test.ts` ne couvre pas le préfixe `layout-` (sa liste `PREFIXES`, relue à la P2), et, le transfert fait, l'aide est le seul site de ces clés. **Signature** : `roleLabel(role: string): string` (un rôle inconnu, de type `string`, rend la valeur brute). **Pas de libellé calculé au chargement du module** (P2-M1) : `i18nMsg` lit `_messages`, un `$state` rempli par `loadI18nMessages()` **après** l'import ; une constante `ROLE_OPTIONS = [{ value, label: i18nMsg(…) }]` évaluée à l'import figerait les replis français et ne suivrait jamais le catalogue — le défaut même de l'issue, sur une interface allemande. `ROLE_OPTIONS` ne porte donc que les **valeurs** (`readonly Role[]`), et le libellé se calcule au rendu par `roleLabel(value)` ; ou bien l'aide expose une **fonction** `roleOptions()` appelée dans le gabarit. **La coque (`routes/(app)/+layout.svelte`, menu de profil) appelle cette aide** à la place de sa chaîne `if` (DRY : sinon trois libellés et leurs replis écrits deux fois) ; le test `layout-i18n.test.ts` de la 71-2a, qui reste inchangé, est le garde de ce transfert, et `sitesTotal` ne bouge pas par ce transfert (−3 dans la coque, +3 dans l'aide ; `relever()` de `i18n-keys.test.ts` compte les `.ts` hors `.test.`, relu à la P2). La coque garde sa branche d'utilisateur absent : `authState.currentUser ? roleLabel(authState.currentUser.role) : i18nMsg('layout-user-fallback', 'Utilisateur')` — le site `layout-user-fallback` reste où il est ; les cas « sans utilisateur » et « rôle inconnu brut » de `layout-i18n.test.ts` gardent ce rendu. `roleLabel` n'a qu'un paramètre : `findRelays` ne le compte pas comme relais (`ATTENDU.relais` inchangé). **La page n'appelle `roleLabel` (ou `roleOptions()`) que dans son gabarit** (ou dans un `$derived`), jamais dans une constante de son `<script>` évaluée une fois : même défaut que M6, un cran plus haut (P3-L1).

## Critères d'acceptation

- **AC1 — La colonne Rôle.** Pour chacun des trois rôles, la cellule de la liste montre le libellé de la langue de l'interface (via `roleLabel`, clés `layout-role-*`). Un rôle inconnu du client s'affiche **brut**, sans erreur.
- **AC2 — Les deux listes de choix.** Le déclencheur **et** les entrées (texte et prop `label`) de la création et de la modification montrent le libellé traduit ; la **valeur** de chaque entrée, et celle envoyée en `POST /users` et `PUT /users/{id}`, reste `Admin` | `Comptable` | `Consultation`.
- **AC3 — Un seul endroit.** Un module `frontend/src/lib/shared/utils/role-label.ts` (D1-bis) porte `roleLabel(role)` et `ROLE_OPTIONS` (les trois valeurs brutes, **sans libellé figé** : D1-bis) ; un libellé suit le catalogue chargé après l'import ; la page n'a plus de `ROLES` ni de `{user.role}` brut, et la coque appelle `roleLabel` au lieu de sa chaîne `if`.
- **AC4 — Les catalogues.** Aucun catalogue ne change ; les trois clés `layout-role-*` existent dans les quatre (contrôle d'entrée de D1), `npm run test:unit -- i18n-keys` et `i18n-un-repli-par-cle` verts, `sitesTotal` **recompté depuis la source** (attendu inchangé : −3 dans la coque, +3 dans l'aide ; s'il bouge, le dire) ; `npm run lint-i18n-ownership` vert **sans** entrée neuve dans `KNOWN_VIOLATIONS`.
- **AC5 — Le manuel.** Voir § Manuel.
- **AC6 — Notes de version.** « La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818). »

## Tests rouges d'abord

1. `frontend/src/lib/shared/utils/role-label.test.ts` (nouveau) : les valeurs de `ROLE_OPTIONS` égalent exactement `['Admin','Comptable','Consultation']` ; **le libellé suit un catalogue chargé après l'import** (P2-M1) : le mock de `i18nMsg` lit une table mutable (`messages[key] ?? fallback`), vide à l'import ; le test la remplit **après** l'import du module, puis constate que `roleLabel('Comptable')` (et, si l'aide expose `roleOptions()`, le libellé de son entrée) rend la valeur neuve, non le repli ; `roleLabel` des trois rôles passe par `layout-role-admin`, `layout-role-comptable`, `layout-role-consultation` (mock `i18nMsg` qui rend `⟦clé⟧`, comme `layout-i18n.test.ts`) ; `roleLabel('Inconnu')` rend `Inconnu`. **Garde du catalogue** dans le même fichier : les quatre `messages.ftl` portent chacun les trois clés (lecture de `crates/kesh-i18n/locales/*/messages.ftl`) ; ce test **rougit tant que la 71-2a n'est pas dans `main`**, ce qui matérialise l'attente de D1.
2. `frontend/src/routes/(app)/users/users-roles-page.test.ts` (nouveau, `@testing-library/svelte`, modèle `users-dates-page.test.ts` pour les mocks `auth`/`api-client`, plus un mock de `$lib/shared/utils/i18n.svelte` rendant `⟦clé⟧`) : trois utilisateurs, un par rôle ; la page montre `⟦layout-role-admin⟧`, `⟦layout-role-comptable⟧`, `⟦layout-role-consultation⟧` dans la colonne et **aucun** rôle brut comme texte de cellule. **Rouge** sur le code actuel.
3. Même fichier, **les listes de choix** (AC2, absente de la fiche première version) : clic sur `user-create-button`, le déclencheur `#create-role` porte `⟦layout-role-comptable⟧` (valeur par défaut `Comptable`) ; ouvrir la liste (clic sur le déclencheur) et constater que les trois entrées portent les trois libellés ; idem pour la modification (clic sur le bouton d'édition d'une ligne, déclencheur `#edit-role`). Si bits-ui n'ouvre pas la liste en jsdom, le dire au Dev Agent Record et porter l'assertion des entrées à la recette visuelle, **jamais** la retirer en silence (la 71-2a a le même cas pour le `DropdownMenu`). Une valeur d'entrée reste brute : `POST` simulé, corps contenant `role: 'Comptable'`.
4. Le test 1 est rouge à la création du module (absent), les tests 2 et 3 sur la page. `layout-i18n.test.ts` (71-2a) reste vert après le transfert de la coque.

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : la cellule redevient `{user.role}` → le test 2 rougit.
- **M2** : `ROLE_OPTIONS` met le **libellé** en `value` → le test 1 rougit (la valeur envoyée ne serait plus la valeur brute). Couverte aussi, côté page, par **M7** (revue P1) : `value={role}` devient `value={userRoleLabel(role)}` dans les deux listes → les tests « valeur brute » de création et de modification rougissent.
- **M3** : `roleLabel` rend toujours le français (fallback sans clé) → le test 1 rougit sur le mock.
- **M4** : le déclencheur de la liste de création redevient `{createRole}` brut → le test 3 rougit. **M5** : la coque reprend un libellé en dur pour `Consultation` → `layout-i18n.test.ts` rougit. **M6** (P2) : les libellés se calculent une fois, à l'import du module (constante) → le test 1 (catalogue chargé après l'import) rougit.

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
- 2026-12-02 : validation P2, voir § Validation P2 ; statut laissé `drafted` : un MEDIUM (libellés figés à l'import) remédié dans la fiche, la *Review Iteration Rule* appelle une passe P3 (Sonnet, contexte frais). Tendance : P1 0/0/2/3 (Sonnet 5.5) → P2 0/0/1/3 (Opus 5.5).
- 2026-12-02 : validation P3 (ciblée, Sonnet 5.5, sur le commit `28b8bb685`), voir § Validation P3 ; 0/0/0/1, remédié ; statut `ready-for-dev`.
- 2026-12-03 : développement, statut `review` ; voir § Dev Agent Record.
- 2026-12-03 : revue de code P1, 0/0/1/6, remédiée en un lot : M-1 (tests de la valeur brute envoyée à la création et à la modification, mutation M7 rouge puis restaurée) ; L-1 (commentaire de la garde et Dev Agent Record : la candidate est la fonction exportée) ; L-2 (M2 couverte par M7) ; L-3 (`roleLabel` exportée renommée `userRoleLabel`) ; L-4 (Change Log remis dans l'ordre, issue #1777 citée) ; L-5 (manuel : la colonne française donne le nom enregistré) ; L-6 (provenance du binaire et nature de la base). Gate ciblé : voir § Dev Agent Record.

## Dev Agent Record

Développement du 2026-12-03 (Sonnet 5.5), après reprise de `origin/main` (0.23.0) : contrôle d'entrée D1 passé, `git grep -c "layout-role-"` rend 3 dans chacun des quatre catalogues.

**Fichiers** : `frontend/src/lib/shared/utils/role-label.ts` (neuf : `ROLE_OPTIONS` en valeurs brutes, `roleLabel` en `switch` de trois appels littéraux), `routes/(app)/users/+page.svelte` (colonne, deux déclencheurs, entrées avec `label` traduit ; plus de `ROLES`), `routes/(app)/+layout.svelte` (appelle `roleLabel`, garde sa branche « utilisateur absent »), tests `role-label.test.ts` et `users-roles-page.test.ts`, `i18n-libelle-en-dur.test.ts` (compteurs), `docs/manual/fr/admin-manual.tex` (§ Création des utilisateurs et rôles : langue du rôle et tableau des quatre langues ; PDF non commité). Aucun catalogue, aucune migration, aucun changement d'API.

**Déviation déclarée** : `ROLE_OPTIONS` (dans `shared/utils`, parcouru par `i18n-libelle-en-dur.test.ts`) ajoute une candidate conforme : `CANDIDATES_ATTENDUES` 178 → 179, `conforme` 157 → 158, commentaire daté. `sitesTotal` de `i18n-keys.test.ts` inchangé (−3 coque, +3 aide), comme prévu.

**Tests rouges** : commit `test(76-1) : rouge` avant le correctif. Le rouge n'a pas été observé en exécution avant le correctif (un premier lancement a été interrompu, le module `node_modules` du worktree manquant) ; il l'est par les mutations ci-dessous, qui rendent chaque test rouge sur le code corrigé. Le test 3 (listes de choix) **tourne en jsdom** : bits-ui ouvre la liste (clic puis `ArrowDown`), pas de repli vers la recette visuelle. Le POST simulé porte `role: 'Comptable'`.

**Mutations** (Edit puis restauration par Edit, `touch` du fichier ; gates : `role-label.test.ts`, `users/`, `layout-i18n.test.ts`) :
- M1 (cellule `{user.role}`) : `la colonne Rôle montre les libellés` rouge.
- M4 (déclencheur de création `{createRole}`) : `le déclencheur de la création` rouge.
- M5 (coque : `Consultation` en dur) : `layout-i18n.test.ts` « le rôle Consultation passe par layout-role-consultation » rouge.
- M2 (`ROLE_OPTIONS` avec une valeur modifiée) : `ROLE_OPTIONS ne porte que les trois valeurs brutes` rouge.
- M3 (`roleLabel('Admin')` rend le repli en dur) : `chaque rôle passe par sa clé` rouge.
- M6 (libellé de `Comptable` constant à l'import) : `le libellé suit un catalogue chargé après l'import` et `chaque rôle passe par sa clé` rouges.
- M7 (revue P1 : `value={role}` remplacé par `value={userRoleLabel(role)}` dans les deux listes de la page) : `choisir une entrée à la création…` et `choisir une entrée à la modification…` rouges (journal local `/tmp/v761m.log`, 2 échecs sur 13) ; restaurée par Edit, `touch` ensuite, 13/13 verts.
Tous restaurés ; vert confirmé ensuite.

**Revue P1 (0/0/1/6), lot de remédiation** : M-1 : deux tests de la valeur envoyée (création : entrée Admin choisie, `postMock` reçoit `{ role: 'Admin' }` ; modification : `apiClient.put` simulé, entrée Comptable choisie, la valeur envoyée est `Comptable`) ; l'entrée se choisit par un `pointerUp`, que bits-ui écoute. L-1 : la candidate de plus de la garde `i18n-libelle-en-dur.test.ts` (179 / 158) est la **fonction exportée** `userRoleLabel` (suffixe `Label`), non `ROLE_OPTIONS` ; l'entrée « Déviation déclarée » ci-dessus se lit avec cette correction. L-3 : l'aide exportée `roleLabel` devient `userRoleLabel` (page Utilisateurs, coque, tests) ; les fonctions locales `roleLabel` de `accounts/+page.svelte` et de `settings/opening-balances/+page.svelte` ne changent pas.

**Gate ciblé de la remédiation** (journaux `/tmp/c761.log`, `/tmp/l761.log`, `/tmp/u761.log`, tête avant le commit de la remédiation, `touch` de la page après M7) : `npm run check` 0 erreur (30 avertissements préexistants), `npm run lint-i18n-ownership` PASS, `npm run test:unit` 373 fichiers / 6581 tests verts, dont la garde `i18n-libelle-en-dur` à 179 / 158 après le renommage. `npm run build`, gate complet et E2E : non relancés ici.

**Provenance du binaire des captures** : `/tmp/kesh-api-761` (233 Mo, daté du 2026-12-03 01:14) n'a laissé aucune trace de sa branche ni de son commit (ni script de compilation, ni journal) ; la provenance n'est pas retrouvée. La base `kesh_761` est une **base jetable vide**, non une base de démonstration.

**Gate ciblé** : `npm run check` 0, `npm run lint-i18n-ownership` 0 (aucune entrée neuve), `npm run test:unit` : 372/373 fichiers verts au premier passage, le seul rouge (`i18n-libelle-en-dur`, compteurs ci-dessus) corrigé et rejoué vert avec `i18n-keys` (52 tests). Pas de Rust touché : fmt et clippy non lancés. `npm run build` vert. Gate complet et E2E complet : au serveur, non lancés ici.

**Recette visuelle** (thème clair, base jetable `kesh_761`, binaire d'une autre branche à frontend servi du worktree, `KESH_LANG` par langue ; script `kesh-gate-logs/e76/76-1/capture.sh`) dans `kesh-gate-logs/e76/76-1/captures/` : `liste-fr.png`, `liste-de.png` (Administrator / Buchhalter / Lesezugriff), `creation-en.png` (liste ouverte : Administrator / Accountant / Read-only, déclencheur Accountant), `modification-it.png` (Amministratore / Contabile / Consultazione). Relevé visuel : le reste de la page demeure en français, hors périmètre (fiche).

**Notes de version** : « La page Utilisateurs affiche le rôle dans la langue de l'interface (#1818). »

## Validation P1

Passe 1, complète, contexte frais (Sonnet 5.5, `bmad-create-story validate`). **Décompte : 0 CRITICAL / 0 HIGH / 2 MEDIUM / 3 LOW, tous remédiés.**

- **M1 (MEDIUM, décision du Project Lead du 2026-12-02)** : D1 créait `users-role-*` en double des `layout-role-*` ; réécrite pour reprendre les clés de la 71-2a, avec attente de la 0.23.0 dans `main` et contrôle d'entrée (D1).
- **M2 (MEDIUM)** : l'aide prévue en `features/users/roles.ts` aurait employé `layout-role-*` sous un dossier que `lint-i18n-ownership` parcourt (`.ts` compris) et fait échouer ; déplacée dans `shared/utils/role-label.ts`, la coque l'appelle (D1-bis, AC3) ; replis identiques exigés par `i18n-un-repli-par-cle`.
- **L1** : les listes de choix (AC2) n'avaient aucun test ; test 3 et M4 ajoutés (avec repli déclaré si jsdom n'ouvre pas la liste). **L2** : citation du manuel fausse (la phrase « exactement ces trois rôles » est à `admin-manual.tex:1783`, non avant le tableau) ; correspondances par langue ajoutées au manuel (règle du 2026-12-02 : toute règle visible s'écrit). **L3** : AC4 et modules mis à jour (aucun catalogue ; deux modules).

**Axes exercés** : réalité du symptôme au code (`+page.svelte:15`, `:329`, `:402-411`, `:438-447`) ; clés `layout-role-*` dans les quatre catalogues de `origin/epic/71-corrections-0204` et absence dans `main` (`34e48cb25`) ; coque de la 71-2a (`+layout.svelte:339-343`) ; règle de propriété des clés (`lint-i18n-ownership.js:184-190`, parcours `.ts`) ; garde « un repli par clé » et mécanisme de `sitesTotal` ; tests existants de la page et specs E2E (aucun texte de rôle) ; AC, test rouge, mutations ; manuel FR `.tex` et PDF aplati (admin) ; autres textes de rôle (grep `Comptable`/`Consultation` dans `docs/`, `website/`, `README.md` : valeurs enregistrées seulement, aucun libellé affiché à changer). **Non exercés** : exécution des tests et du lint ; comportement de bits-ui `Select` en jsdom ; rendu réel ; manuels DE, IT, EN (seul un `README.md`) ; brochure.

## Validation P2

Passe 2, complète, contexte frais (Opus 5.5, `bmad-create-story validate`), worktree à `51a6619ad`, comparée à `origin/release/2026-12-02` (`afbbd778e`) et `origin/epic/71-corrections-0204` (`9cc4da96b`) ; `origin/main` toujours à `34e48cb25`. **Décompte : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 3 LOW, tous remédiés dans la fiche.**

- **P2-M1 (MEDIUM)** : AC3 décrivait `ROLE_OPTIONS` comme « valeur brute + libellé ». Écrite en constante de module, elle appelle `i18nMsg` à l'import ; or `_messages` (`i18n.svelte.ts:11`) est un `$state` que `loadI18nMessages()` remplit **après** : les listes de choix afficheraient les replis français pour toujours, sur une interface allemande — le défaut de l'issue, reproduit par son correctif. Et le test 1 prévu (mock qui rend toujours `⟦clé⟧`) l'aurait laissé passer. Remédié : D1-bis et AC3 (valeurs seules, libellé au rendu ou fonction `roleOptions()`), test 1 (mock à table mutable remplie après l'import), mutation M6.
- **P2-L1** : `ROLES` est en `+page.svelte:16`, non `:15` ; la coque est en `:345-349` sur la branche de release (`:339-343` sur celle de l'epic). Corrigé aux Constats.
- **P2-L2** : D1-bis donnait `i18n-un-repli-par-cle.test.ts` pour la garde des replis ; sa liste `PREFIXES` (`supplier-invoices-`, `imported-supplier-invoices-`, `payment-batches-`, `onboarding-`, `open-items-`, …) ne couvre pas `layout-`. La garde qui joue est `i18n-repli-divergent-actif.test.ts` (sans filtre de préfixe). Corrigé.
- **P2-L3** : la fiche ne disait ni la signature de `roleLabel` ni ce que devient la branche « utilisateur absent » de la coque, ni la prop `label` des entrées (recherche au clavier de bits-ui). Écrit à D1-bis et AC2.

**Axes exercés** (dont les non exercés de la P1 qui se lisent sans code) :
- **`lint-i18n-ownership`**, lu : `frontend/scripts/lint-i18n-ownership.js:251-259` ne parcourt que `FEATURES_PATH` (`src/lib/features`), `.svelte` et `.ts`. Une aide sous `src/lib/shared/utils/` n'est pas lue, la page sous `routes/` non plus : vert sans entrée dans `KNOWN_VIOLATIONS`. Non exécuté, faute de code.
- **Rendu de la coque** sur la branche de release : la chaîne `if` et ses cinq cas (trois rôles, rôle inconnu brut, utilisateur absent → `layout-user-fallback`), et les six cas de `layout-i18n.test.ts`. Le transfert garde le même rendu si la branche « absent » reste dans la coque (P2-L3).
- **`sitesTotal`** : `relever()` (`i18n-keys.test.ts:1653-1688`) compte tout site `i18nMsg` des `.svelte` et `.ts` hors `.test.`, donc −3 dans la coque et +3 dans l'aide, solde nul ; la page n'en gagne aucun (elle appelle `roleLabel`). `ATTENDU.relais` (6) inchangé : `findRelays` exige deux paramètres `string`. `clesDepuisTsMin` est un minimum.
- **Réactivité** de `i18nMsg` (`$state`) et effet sur `ROLE_OPTIONS` : P2-M1.
- **Tests des listes de choix** : aucun test du dépôt n'ouvre un `Select` de bits-ui en jsdom (les `findAllByRole('option')` existants visent des autocomplétions). Le repli du test 3 vers la recette visuelle reste donc probable, et il est déclaré.
- **Mutations** M1 à M5 relues contre les tests qu'elles visent, et M6 ajoutée. M5 rougit bien : `layout-i18n.test.ts:100-112` attend `⟦layout-role-*⟧`.
- **Correspondances du manuel** contre les quatre catalogues de `origin/release/2026-12-02` (`fr-CH:4857-4859`, `de-CH:4776-4778`, `en-CH:4782-4784`, `it-CH:4777-4779`) : identiques à la fiche et à D1. Lieu de l'ajout relu (`admin-manual.tex:1771-1789`) ; la branche de release ne touche pas ces lignes. `user-manual.tex:131` et `:158` y disent déjà « dans la langue de l'interface » (71-2a). PDF aplati : rien sur la langue du rôle.
- **Autres affichages bruts du rôle**, par grep `{….role}` dans `src` : seuls ceux de la page Utilisateurs (`ContactPersonsManager` affiche le rôle d'un contact, texte libre, hors sujet).
- **Manuels DE, IT, EN** : `README.md` seulement, rien à tenir.

**Non exercés** : exécution des tests, du lint et de `npm run check` (aucun code, interdit) ; ouverture réelle de bits-ui `Select` en jsdom ; rendu dans un navigateur ; brochure (aucune mention des rôles affichés).

## Validation P3

Passe 3, **ciblée** (une lentille : libellés de rôle calculés au rendu, jamais à l'import), contexte frais (Sonnet 5.5), sur le seul commit de remédiation de la P2, `28b8bb685`. **Décompte : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 1 LOW, remédié dans la fiche.** Aucun finding au-dessus de LOW : la boucle se clôt, la dernière remédiation ne touchant que du texte de fiche.

- **Aucune constante qui appelle `i18nMsg` à l'import** : `grep -nF "ROLE_OPTIONS"` sur la fiche (D1-bis, AC3, test 1, M2, § P2) ne la montre plus qu'en valeurs brutes (`readonly Role[]`) ; les libellés passent par `roleLabel(value)` ou `roleOptions()` au rendu.
- **Test sous M6** : le mock de `i18nMsg` lit une table mutable vide à l'import, remplie après ; une constante d'import rendrait le repli, le test attend la valeur neuve : rouge. Le test couvre `roleLabel` même si `roleOptions()` n'existe pas.
- **Coque** : la branche « utilisateur absent » reste dans la coque (`layout-user-fallback`), les cas « sans utilisateur » et « rôle inconnu brut » de `layout-i18n.test.ts` gardent leur rendu.
- **Repli du `Select` de bits-ui** : test 3, assertion portée à la recette visuelle et déclarée au Dev Agent Record si jsdom n'ouvre pas la liste, jamais retirée en silence.
- **P3-L1 (LOW, remédié)** : la fiche gardait le module, mais non la page : une constante du `<script>` de la page (`const options = ROLE_OPTIONS.map(… roleLabel …)`) rejouerait M6. Phrase ajoutée à D1-bis.

**Axes exercés** : constantes à l'import (D1-bis, AC3, tests, mutations) ; test 1 contre M6 ; coque et branche absente ; repli jsdom ; cohérence d'AC3, du test 1 et de M2 avec la remédiation. **Non exercés** : exécution des tests ; ouverture réelle de bits-ui en jsdom ; code, catalogues et manuel (relus à la P2, non touchés par le commit de remédiation).
- 2026-12-03 : story close. Gate complet sur idefix vert sur `fbd8a80c3` (run 20261203-012923 : gate-ci 7321 passés, 0 échoué ; E2E 622 passés, 7 échecs, tous de la KF-029).
