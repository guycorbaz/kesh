# Story 111.4 : un rôle ne voit pas ce qu'il ne peut pas faire — la tuile « Comptes bancaires » de l'accueil (#2180)

Status: ready-for-dev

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

- [ ] **T0** — Relire les lignes citées à la tête de la branche d'epic (rebasée sur `main` après la 0.28.0) ; celles qui ont bougé se corrigent au Dev Agent Record.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2180`), **chaque test nomme sa mutation** :
  - [ ] `HomepageCards.test.ts` : `canManage: false` ⇒ `homepage-bank-balance-unavailable-1` présent, sans lien, texte neutre ; `canManage: true` ⇒ lien `/bank-accounts` présent. **M1** : retirer la garde → cas Consultation rouge. **M2** : inverser la condition → cas Comptable rouge. **M3** : garde posée aussi autour du bloc `currentBalance !== null` (le solde disparaîtrait) → cas « le Consultation garde son solde » rouge.
  - [ ] Les onze sites existants passent `canManage: true` (T2 les rendrait rouges sinon : prop obligatoire).
  - [ ] `frontend/tests/e2e/consultation-accueil-tuile-comptes.spec.ts` (neuf ; patron `consultation-regles-profils-comptes-rapprochement.spec.ts` : `seedTestState('with-company')` en `beforeAll`, `createUser(page, 'Consultation')`/`'Comptable'`, `login`) : un compte bancaire **sans compte du plan lié** (créé par l'API, sans `journalAccountId`, contrairement à `ensurePrimaryBankAccountViaApi`, `helpers/api-fixtures.ts:320-342`) ; Comptable : `homepage-bank-balance-unavailable-{id}` contient un lien ; Consultation : même testid, aucun lien. Contrôles par `data-testid` seulement.
- [ ] **T2 — Le code** (deux fichiers `.svelte`, un module frontend + catalogues) :
  - [ ] `BankAccountsCard.svelte` : propriété **obligatoire** `canManage: boolean` (un oubli échoue à `npm run check`) ; `{#if canManage}<a …>…{:else}texte neutre{/if}` dans la branche `:57-63`, la condition `account.currentBalance !== null` **ne se touche pas**.
  - [ ] `routes/(app)/+page.svelte:163,165` : `{canManage}` passé aux deux montages (`state="error"` compris, par cohérence de la propriété obligatoire).
  - [ ] Quatre `messages.ftl` ; recompter `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts:1851`) **depuis la garde**, non à la main.
- [ ] **T3 — Propagation** (grep du symptôme, après le patch) : `grep -rn "lier au plan comptable\|balance-unavailable" frontend crates docs/manual` ; sites connus : `bank-accounts/+page.svelte:541-543` (texte `bank-accounts-labels-balance-unavailable`, sans lien, voir Question 1), `HomepageCards.test.ts`. Chaque site traité ou écrit comme angle mort.
- [ ] **T4 — Recette visuelle** (hors dépôt, `kesh-gate-logs/e111/111-4/`, thème clair, base de démonstration jetable, jamais la base du NAS) : tuile avec un compte non lié, en Comptable (lien) et en Consultation (texte neutre).
- [ ] **T5 — Manuel** (`.tex` seulement, PDF non commités) : voir ci-dessous.
- [ ] **T6 — Gates** : ciblé entre deux passes (`npm run check`, `npx vitest run src/lib/features/homepage src/lib/shared`, `lint-i18n-ownership`) ; complet au push (frontend entier + E2E complet au dernier commit de code ; le gate Rust n'est pas exigé : aucun crate de code ne change, seuls les `.ftl` du catalogue).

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

## Dev Agent Record / File List / Change Log

*(à remplir au développement ; mutations non jouées à déclarer.)*
