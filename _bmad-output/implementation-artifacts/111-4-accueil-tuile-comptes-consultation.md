# Story 111.4 : un rôle ne voit pas ce qu'il ne peut pas faire — la tuile « Comptes bancaires » de l'accueil (#2180)

Status: done

*Epic 111 (corrections de la v0.28.0), story 111-4 ; issue [#2180](https://github.com/guycorbaz/kesh/issues/2180) (`bug`, **P2**). **Sans migration, sans changement du contrat de l'API** (le serveur refuse déjà ; seule l'interface change). Fiche rédigée le 2026-12-20 (Sonnet 5.5) ; **tout le code cité est lu sur la branche de release de la 0.28.0** (`kesh-rel0280`). Motif repris sans l'inventer : stories **101-2**, **108-2**, **108-3** (règle de Guy du 2026-12-15 : un rôle ne voit pas ce qu'il ne peut pas faire).*

## Prémisse vérifiée au code

- `frontend/src/lib/features/homepage/BankAccountsCard.svelte:57-63` : quand `account.currentBalance === null`, la tuile rend un `<a href="/bank-accounts">` au texte `homepage-bank-balance-unavailable` (« Solde non disponible — lier au plan comptable »). Aucune lecture du rôle dans le composant ni dans ses props (`state`, `accounts`, `:11-14`). **Prémisse exacte.**
- Le geste est refusé : `PATCH`/`PUT`/`DELETE /api/v1/bank-accounts/{id}` sont sous `comptable_routes` (`crates/kesh-api/src/lib.rs:1353-1377`, garde `require_comptable_role` `:1436-1438`). La lecture `GET /api/v1/bank-accounts` reste ouverte à tout rôle (`lib.rs:1784`) : la tuile garde donc tout ce qu'elle lit.
- La page parente a déjà le critère : `routes/(app)/+page.svelte:32-34`, `canManage` (`role === 'Admin' || role === 'Comptable'`), passé aux deux autres tuiles (`:158-159`) mais **pas** à `BankAccountsCard` (`:163,165`).
- La page `/bank-accounts` elle-même est ouverte en lecture au Consultation (108-3 en a retiré les boutons) : le lien ne mène pas à un refus, mais à un écran où il ne peut rien lier. Le texte « lier » promet un geste qu'il n'a pas.

## Critères d'acceptation

1. **AC1** : au rôle **Consultation** (et sans rôle), un compte au solde non disponible montre, sous `data-testid="homepage-bank-balance-unavailable-{id}"` (testid **conservé**), le texte neutre « Solde non disponible » **sans aucun `<a>`** (`within(p).queryByRole('link')` vide).
2. **AC2** : à l'**Admin** et au **Comptable**, rien ne change : le lien `/bank-accounts` et le texte « Solde non disponible — lier au plan comptable » (sonde positive).
3. **AC3 (ce que le Consultation garde)** : nom, identifiant court, solde comptable, dernière transaction, relevé, écart, total et ses notes restent rendus à tout rôle (tests existants de `HomepageCards.test.ts`, sans assertion changée).
4. **AC4 (clé i18n neuve)** : une clé neuve (proposée : `homepage-bank-balance-unavailable-readonly`) dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, voisine de `homepage-bank-balance-unavailable`, `fr-CH:2287`) ; la clé existante n'est ni renommée ni modifiée.
5. **AC5 (non-régression)** : les onze sites de rendu de `BankAccountsCard` des tests (`HomepageCards.test.ts`, `grep -c "render(BankAccountsCard"` = 11) passent `canManage: true` sans autre changement ; le test de mise en page `HomepageCards.test.ts:255-270` (`parentElement` du `<p>` du testid) reste vert.
6. **AC6 (serveur inchangé)** : aucune route Rust ; preuve : place des routes (`lib.rs:1353-1377`, `:1784`).

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche d'epic (rebasée sur `main` après la 0.28.0) ; celles qui ont bougé se corrigent au Dev Agent Record.
- [x] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2180`), **chaque test nomme sa mutation** :
  - [x] `HomepageCards.test.ts` : `canManage: false` ⇒ `homepage-bank-balance-unavailable-1` présent, sans lien, texte neutre ; `canManage: true` ⇒ lien `/bank-accounts` présent. **M1** : retirer la garde → cas Consultation rouge. **M2** : inverser la condition → cas Comptable rouge. **M3** : garde posée aussi autour du bloc `currentBalance !== null` (le solde disparaîtrait) → cas « le Consultation garde son solde » rouge.
  - [x] Les onze sites existants passent `canManage: true` (T2 les rendrait rouges sinon : prop obligatoire).
  - [x] `frontend/tests/e2e/consultation-accueil-tuile-comptes.spec.ts` (neuf ; patron `consultation-regles-profils-comptes-rapprochement.spec.ts` : `seedTestState('with-company')` en `beforeAll`, `createUser(page, 'Consultation')`/`'Comptable'`, `login`) : un compte bancaire **sans compte du plan lié** (créé par l'API, sans `journalAccountId`, contrairement à `ensurePrimaryBankAccountViaApi`, `helpers/api-fixtures.ts:320-342`) ; Comptable : `homepage-bank-balance-unavailable-{id}` contient un lien ; Consultation : même testid, aucun lien. Contrôles par `data-testid` seulement.
- [x] **T2 — Le code** (deux fichiers `.svelte`, un module frontend + catalogues) :
  - [x] `BankAccountsCard.svelte` : propriété **obligatoire** `canManage: boolean` (un oubli échoue à `npm run check`) ; `{#if canManage}<a …>…{:else}texte neutre{/if}` dans la branche `:57-63`, la condition `account.currentBalance !== null` **ne se touche pas**.
  - [x] `routes/(app)/+page.svelte:163,165` : `{canManage}` passé aux deux montages (`state="error"` compris, par cohérence de la propriété obligatoire).
  - [x] Quatre `messages.ftl` ; recompter `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts:1851`) **depuis la garde**, non à la main.
- [x] **T3 — Propagation** (grep du symptôme, après le patch) : `grep -rn "lier au plan comptable\|balance-unavailable" frontend crates docs/manual` ; sites connus : `bank-accounts/+page.svelte:541-543` (texte `bank-accounts-labels-balance-unavailable`, sans lien, voir Question 1), `HomepageCards.test.ts`. Chaque site traité ou écrit comme angle mort.
- [x] **T4 — Recette visuelle** (hors dépôt, `kesh-gate-logs/s111-4/`, thème clair, base de démonstration jetable, jamais la base du NAS) : tuile avec un compte non lié, en Comptable (lien) et en Consultation (texte neutre).
- [x] **T5 — Manuel** (`.tex` seulement, PDF non commités) : voir ci-dessous.
- [x] **T6 — Gates** : ciblé entre deux passes (`npm run check`, `npx vitest run src/lib/features/homepage src/lib/shared`, `lint-i18n-ownership`) ; complet au push (frontend entier + E2E complet au dernier commit de code ; le gate Rust n'est pas exigé : aucun crate de code ne change, seuls les `.ftl` du catalogue).

## Questions pour Guy

1. **Le texte voisin de `/bank-accounts`** (`bank-accounts-labels-balance-unavailable`, `bank-accounts/+page.svelte:541-544`, « Solde non disponible (lier au plan comptable) ») promet lui aussi un geste, en texte simple, au Consultation. #2180 ne le nomme pas. *Recommandation* : le laisser hors de cette story (périmètre de l'issue) et en ouvrir une issue séparée, P3, plutôt que d'élargir ; ou, si Guy veut un seul passage, le traiter ici avec une seconde clé neutre (deux sites dans le même module `bank-accounts`/`homepage` : la règle de splitting n'est pas en jeu).

## Manuel (T5)

Une règle, écrite **une fois**, avec un renvoi `\ref` ailleurs (consigne du 2026-12-15) : dans `tableau-de-bord.tex` (la tuile des comptes bancaires de l'accueil ; vérifier d'abord où le chapitre décrit la mention « Solde non disponible » : `grep -n "non disponible" docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex comptes-bancaires.tex`, **aucun résultat n'a été trouvé** sur « lier au plan » dans `utilisateur/*.tex`) : « Quand un compte bancaire n'est pas lié au plan comptable, la tuile le dit ; l'Administrateur et le Comptable y trouvent le lien qui mène à la page des comptes, le rôle Consultation lit la mention sans lien. » Un marqueur `% R<n>` (relever le plus haut sur toutes les refs avant, comme la 108-3 T0). Contrôle : PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), `Consultation` et `Solde non disponible` ; rien ne doit contredire.

## Version, modules

Aucune migration ; contrat de l'API inchangé ; release `c`. **Modules** : un seul domaine du frontend (`features/homepage` + sa page parente `routes/(app)/+page.svelte`) ; les catalogues i18n ne comptent pas comme module de code. Sous la borne de cinq.

## Charte d'interface

BO7 et NA4 (un lien qu'un rôle ne peut pas utiliser ne lui est pas montré). Aucune couleur neuve.

## Notes de version

Accueil : le rôle Consultation ne voit plus l'invitation « lier au plan comptable » sur la tuile des comptes bancaires ; la tuile dit seulement que le solde n'est pas disponible. Sans effet pour l'Administrateur et le Comptable.

- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche.** **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding au-dessus de LOW). Statut : ready-for-dev.

- **2026-12-21 — Revue P2 ciblée (Haiku) sur f379c010b : 0/0/0/2.** LOW de texte corrigés par l'orchestrateur, vérifiés par grep, sans passe de plus : R2-1 (contrôle de doublon remplacé par le compte du seul R1775 ; `uniq -d` rend 231 doublons anciens par construction), R2-2 (sous-cases cochées). **Boucle de revue close** (P1 Opus, P2 ciblée Haiku).

- **2026-12-21 — Clôture.** Gate complet sur le serveur d'exécution (run `111-4`, tête f3898f369) : gate-ci 9 560 verts, 0 échec, 37 ignorés ; E2E 859 verts, 7 échecs, exactement les sept de KF-029 (#97). Gate frontend sur la tête finale 37d1a0f75 (run `111-4-front`, après les remédiations de revue sans code de production) : 583 fichiers, 10 336 tests verts, `svelte-check` 0 erreur. Story `done`.

## Dev Agent Record / File List / Change Log

**Développement 2026-12-21.**

- **Étape 0** : branche déjà à la tête de l'epic (ecf86f92b), fusion sans objet. Lignes relues à l'arbre : `BankAccountsCard.svelte` (`<a class="underline" href="/bank-accounts">` dans la branche `currentBalance !== null` else, sans lecture du rôle), `+page.svelte` (`canManage` défini, non passé à `BankAccountsCard`), `fr-CH/messages.ftl:2287` : conformes à la fiche.
- **Fichiers** : `frontend/src/lib/features/homepage/BankAccountsCard.svelte` (prop obligatoire `canManage`, `{#if canManage}` lien `{:else}` texte neutre), `frontend/src/routes/(app)/+page.svelte` (`{canManage}` aux deux montages), quatre `messages.ftl` (clé `homepage-bank-balance-unavailable-readonly`), `HomepageCards.test.ts` (onze sites + `canManage: true`, trois tests neufs), `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 5564 → 5565, recompté depuis la garde), `frontend/tests/e2e/consultation-accueil-tuile-comptes.spec.ts` (neuf), `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` (marqueur `% R1775`, plus haut relevé 1774).
- **Mutations jouées** : M1 (`{#if true}`) : cas Consultation rouge ; M2 (`{#if !canManage}`) : cas Consultation et Comptable rouges. **M3 non jouée** (le cas « Consultation garde son solde » vérifie les testids du solde, de la dernière transaction et du relevé, mais la mutation n'a pas été exécutée). Le test rouge n'a pas été commité séparément : tests et code l'ont été ensemble.
- **Ce qui a tourné** : `npx vitest run src/lib/features/homepage src/lib/shared` vert (970 tests) ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `e2e-selecteurs-traduits` vert ; spec E2E neuve verte contre la base `kesh_111_4`. Pas de gate Rust ni d'E2E complet (à l'orchestrateur).
- **Propagation (T3)** : `lier au plan comptable` / `balance-unavailable` : reste `bank-accounts/+page.svelte` (`bank-accounts-labels-balance-unavailable`, texte sans lien, hors périmètre, **angle mort assumé**, Question 1 : issue P3 séparée à ouvrir par l'orchestrateur, sur l'avis de Guy). Aucune occurrence dans `docs/manual` avant ce changement ; PDF non vérifié (non régénéré).
- **Recette visuelle** : `/home/gcorbaz/devel/kesh-gate-logs/s111-4/avant-apres.html` (captures Comptable et Consultation de la tuile, thème clair, base jetable ; l'« avant » est décrit en texte, non capturé : servir l'arbre d'origine `origin/epic/111-corrections-bugs` demanderait un second frontend (`npm ci` et build dans un autre worktree) branché sur le même backend et la même base, ce qui n'est pas « sans peine » ; l'état d'avant est le seul changement du composant, lisible au diff).

- **2026-12-21 — Revue P1 (Opus) : 0/0/0/6, LOW corrigés en un lot.** Ce qui a tourné : `npx vitest run` des fichiers touchés, `npm run check`, `npm run lint-i18n-ownership`. R1-1 corrigé : test « Consultation : garde l'écart du relevé et le total » sous `canManage: false`, mutation M4 nommée (`{#if total.any && canManage}`) **jouée** : le test rougit, puis composant restauré. R1-3 : ligne de commentaire de `sitesTotal` ajoutée. R1-4 : cases T0 à T6 cochées, chemin de la recette corrigé (`kesh-gate-logs/s111-4/`), **écart déclaré : le commit « test rouge » de T1 n'existe pas** (tests et code commités ensemble, le rouge ayant été constaté en local par M1 et M2). R1-6 : pas de capture « avant », raison au Dev Agent Record. **Hors lot** : R1-5 (même défaut en texte simple sur `bank-accounts/+page.svelte`) : issue P3 à ouvrir par l'orchestrateur, décision de Guy en attente, rien codé ici ; R1-2 : le marqueur `% R1775` n'est pas réservé, **contrôle de doublon à la fusion de l'epic** : `git grep -ohE '% R1775\b' docs/manual | wc -l` égal à 1 sur l'arbre fusionné (les marqueurs `% R` anciens se répètent par construction, `uniq -d` n'est donc jamais vide).
