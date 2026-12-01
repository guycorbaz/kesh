# Story 56-2 : depuis une écriture, une facture ou un avoir, le compte ouvre le grand livre, ligne surlignée, et *Retour* rend la page

Status: done

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1, D3, D5 et D8. Sites de l'inventaire :
**E3**, **F1** et **F2**. Issue : #À-VENIR (a, `enhancement`, P4). Release : celle de l'epic. **Frontend seulement, aucune
migration.**

Cette story suit la 56-1. Elle pose aussi, **pour toute l'application**, le rendu de la position de défilement au
*Retour*.

## Note du 2026-11-26 (soir) — décisions de l'utilisateur et de l'UX

Deux décisions touchent le module de *Retour* sans changer cette fiche (validée en P6, au-delà de la sixième passe, aucune
remédiation) ; le **T0** les relit, ligne lue citée au Change Log :
- **D4 récrite** (fichier d'epic) : ouvrir une pièce depuis le Grand livre remplace d'abord l'URL par la ligne ouverte
  (56-1, AC-15) ; au *Retour*, cette ligne porte `data-scroll-target` et prime, comme le dit déjà l'AC-5. Le remplacement
  est un `goto` du même chemin : il passe par le départ (`beforeNavigate`) qui écrit la position de l'URL quittée, sans
  effet sur le rendu, la ligne surlignée primant.
- **D12** : une navigation refusée par la garde des modifications non enregistrées (56-3, AC-9) n'a pas d'`afterNavigate`.
  Si c'était un `popstate`, l'automate reste à l'état *annoncé* jusqu'à la navigation suivante, qui le ramène au repos
  sans rien appliquer (AC-5) : à constater par un Vitest au T0 (un `popstate` annoncé puis aucun `afterNavigate`, puis un
  lien : rien n'est appliqué, puis un *Retour* : la position est rendue).

## Note du 2026-11-28 — décisions du mainteneur

Versée sans changer les critères de cette fiche (fichier d'epic, § *Décisions du mainteneur du 2026-11-28*) :
- **Aucun site neuf** dans la 56-2. Le filtre « Compte » de la liste des écritures (E1, groupe A) va à la **56-5**, qui
  pose l'icône de D14 et touche déjà la liste des écritures ; la 56-2 reste à cinq modules.
- **D12 récrite** (dialogue de confirmation au lieu d'un refus) : la note ci-dessus reste juste. Une navigation annulée
  par la garde n'a pas d'`afterNavigate`, et celle que rejoue *Quitter sans enregistrer* (un `goto`, ou `history.go(delta)`
  pour un `popstate`) est une navigation ordinaire pour l'automate de l'AC-5 : un `popstate` rejoué est annoncé par son
  `beforeNavigate` et rend la position mémorisée, comme un *Retour*. Le Vitest du T0 de la note ci-dessus le constate
  aussi pour ce rejeu.

## Story

En tant que comptable,
je veux que le compte d'une ligne d'écriture, d'une facture ou d'un avoir ouvre le grand livre de ce compte sur l'exercice
de l'écriture, la ligne de cette écriture surlignée,
et que *Retour* me ramène à la page d'où je suis parti, à la même hauteur,
afin de vérifier une imputation dans son contexte sans perdre ma place.

## Modules touchés (règle de splitting préventif)

Cinq modules, comptés selon la règle du fichier d'epic (D10) :
1. **La navigation de l'application** : `frontend/src/lib/shared/navigation/return-scroll.svelte.ts`, neuf. Son
   installation est un appel d'une ligne dans `frontend/src/routes/(app)/+layout.svelte`, qui compte avec lui (D10).
2. **Les écritures** : `routes/(app)/journal-entries/[id]`.
3. **Les factures** : `routes/(app)/invoices/[id]`.
4. **Les avoirs** : `routes/(app)/credit-notes/[id]`.
5. **Le manuel** : `docs/manual/fr/user-manual.tex`.

S'y ajoute `frontend/tests/e2e`. Aucune clé i18n neuve.

`lib/features/accounts/account-label.ts` **n'est pas touché**. Le lien couvre le libellé tel qu'il est rendu aujourd'hui
(D1, propriété `label` d'`AccountLink`), et l'identifiant du compte est déjà connu de la page.

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`.

### Vue d'une écriture (E3)

- `routes/(app)/journal-entries/[id]/+page.svelte:226-229` : `accountLabel(accountId)` rend « numéro — nom », ou `#id`.
- La boucle est à `:658` (`{#each entry.lines as line (line.id)}`), et le rendu à `:661`.
- `entry` porte `id`, `entryDate` et `fiscalYearId` (`journal-entries.types.ts:65`).
- La page charge par un `$effect` (`:100-102`), qui pose `loading = true; entry = null;` (`:173-175`).

### Facture (F1)

- `routes/(app)/invoices/[id]/+page.svelte:1407-1409` : la cellule `invoice-line-revenue-account` est rendue par
  `revenueAccountCell` (`:325-332`), qui appelle `invoiceRevenueAccountLabel` (`account-label.ts:32-48`).
- Cette fonction rend :
  - un brouillon : « numéro — nom », ou « … (défaut) » ;
  - une facture émise : « — » si la ligne est à `null` (`:42`), sinon le compte.
- Le statut est `draft`, `validated` ou `cancelled` (`invoices.types.ts:14`) ; une facture payée est une facture
  `validated` dont `paidAt` est posé (`:97`).
- Une facture annulée par un avoir **garde son écriture** (`crates/kesh-db/src/repositories/credit_notes.rs:843`, `journal_entry_id` inchangé). La date de
  l'écriture d'une facture est celle de la facture (`crates/kesh-db/src/repositories/invoices.rs:2560`).
- Le compte est `l.revenueAccountId`, ou `invoiceSettings.defaultRevenueAccountId` pour un brouillon dont la ligne est à
  `null`.
- La validation refuse une facture de plus de huit lignes imprimées (`MAX_LINES_PER_PDF = 9`,
  `invoice_pdf_service.rs:80` ; `400 INVOICE_LINES_DO_NOT_FIT_PDF` ; manuel `:1490`).

### Avoir (F2)

- `routes/(app)/credit-notes/[id]/+page.svelte:198-200`, rendu par `revenueAccountCell` (`:82-84`), qui appelle
  `creditNoteRevenueAccountLabel`.
- L'écriture est `creditNote.journalEntryId`, et sa date est `creditNote.date` (`crates/kesh-db/src/repositories/credit_notes.rs:760`).

### Le défilement au *Retour*, aujourd'hui

- SvelteKit rend la position enregistrée à la fin d'une navigation `popstate` (`client.js:2006`, SvelteKit 2.70.3 de la
  station). Mais les pages chargent leurs données après le montage (treize routes seulement ont un `+page.ts`) : la page
  est alors courte, et la position revient vers zéro.
- Une page qui normalise son URL au montage par un `goto` en `replaceState` **supplante** la navigation de *Retour* avant
  son défilement :
  - les pages concernées sont la liste des écritures (`journal-entries/+page.svelte:225-233`) et la liste des factures
    (`invoices/+page.svelte:153`) ;
  - le mécanisme : `token = nav_token` (`client.js:1726-1727`) ; puis, après deux `tick`, `if (token !== nav_token) …
    'navigation aborted'` (`:1985-1991`) ; ces lignes précèdent `:2006` et `:2047`.
  - *Établi par lecture, à constater au T0.*
- Le `snapshot` ne convient pas, pour deux raisons :
  - il est rendu aussi **au démarrage** (`client.js:742`) ;
  - un `replaceState` le recapture sur l'entrée courante et écrase la position (`:1863`, `:1874`).
- La page défile sur `window` d'après la mise en page (`+layout.svelte:329`, `min-h-screen` ; `:483`, `<main
  class="flex-1 overflow-auto">` sans hauteur bornée). À confirmer au T0.

## Critères d'acceptation

1. **AC-1 — Écriture (E3).**
   - Dans la vue d'une écriture, le libellé du compte de chaque ligne devient un `AccountLink`, avec :
     - `accountId = line.accountId` ;
     - `label = accountLabel(line.accountId)`, c'est-à-dire le texte d'aujourd'hui ;
     - `entryId = entry.id` ;
     - `at = { fiscalYearId: entry.fiscalYearId }` ;
     - `testId = journal-entry-line-account-{line.id}`.
   - Un libellé en `#id` reste un lien (D3).
   - *Constat* : Vitest de la page :
     - le `href` exact, `ledgerHref(…, entry.id)` ;
     - le texte inchangé ;
     - le texte sans lien tant que les exercices ne sont pas résolus, et quand ils sont en échec ;
     - un lien sur une écriture d'un exercice clos.
2. **AC-2 — Facture (F1).**
   - Le libellé du compte de produit (`revenueAccountCell`) devient un `AccountLink`, avec `label` égal au libellé
     d'aujourd'hui, `at = { date: invoice.date }`, l'identifiant du compte affiché, et
     `testId = invoice-line-revenue-account-link-{index}`.
   - `entryId = invoice.journalEntryId` hors brouillon, c'est-à-dire sur une facture `validated` (payée ou non) ou
     `cancelled`. Un `journalEntryId` nul (cas résiduel) donne un lien sans surlignage. Sur un brouillon, il n'y a pas d'`entryId`, et « (défaut) » est dans le libellé, donc dans le lien.
   - « — » reste du texte. Un brouillon daté hors de tout exercice aussi : la période n'est pas résolue (56-1, AC-7).
   - *Constat* : Vitest, sur huit cas :
     - validée ;
     - validée et payée (`paidAt` posé), filet de non-régression déclaré tel, la règle ne lisant pas `paidAt` ;
     - annulée ;
     - brouillon au compte choisi ;
     - brouillon au compte par défaut ;
     - « — » ;
     - `journalEntryId` nul ;
     - exercices en échec.
3. **AC-3 — Avoir (F2).** La même règle, avec `entryId = creditNote.journalEntryId`, `at = { date: creditNote.date }` et
   `testId = credit-note-line-revenue-account-link-{index}`.
   Le statut est `draft`, `issued` ou `cancelled` : un avoir `issued` ou `cancelled` porte son écriture. « — » reste du
   texte, et un `journalEntryId` nul donne un lien sans surlignage.
   - *Constat* : Vitest, sur cinq cas : émis, annulé, « — », `journalEntryId` nul, exercices en échec.
4. **AC-4 — Aucune lecture des exercices par ces pages.** La période est résolue par `AccountLink`, par le cache de la
   56-1 (`fiscalYearsOnce`, D3). La vue d'une écriture garde sa lecture d'aujourd'hui.
   - *Constat* : Vitest de la **facture** : deux `AccountLink` provoquent un seul appel de `listFiscalYears`. La vue d'une
     écriture appelle déjà `listFiscalYears` elle-même (`journal-entries/[id]/+page.svelte:137`, `:338`). Ce compte ne la
     vise donc pas.
5. **AC-5 — Le module de *Retour*** (D5), `return-scroll.svelte.ts`. Une fonction `installReturnScroll()` est appelée
   **une fois**, pendant l'initialisation de `routes/(app)/+layout.svelte`. Elle pose `beforeNavigate`, `afterNavigate`
   et `onDestroy`.
   - **Le vocabulaire de SvelteKit.** L'objet `Navigation` ne signale pas un remplacement : `goto` vaut pour un
     `pushState` comme pour un `replaceState` (`client.js:3352-3368`). SvelteKit n'appelle pas `beforeNavigate` pendant
     une navigation (`client.js:1683-1686`). Les règles ne parlent donc que de types et de chemins.
   - **La table** associe chaque URL à sa position. Elle vit en `sessionStorage`, bornée à 50 entrées : l'entrée la
     **moins récemment écrite** part la première. Une erreur de stockage, ou une table illisible, est ignorée.
   - **Départ.** À chaque `beforeNavigate`, **avant toute transition** et sur l'état d'avant, la position
     (`window.scrollX`, `window.scrollY`) est écrite pour `navigation.from.url.href`, sauf dans l'état *attente* pour l'URL
     `w` qu'elle garde.
   - **Un automate à trois états** :
     - **repos**, l'état initial et l'état de fin ;
     - **annoncé**, qui garde l'URL annoncée `u` (`navigation.to.url.href` du `popstate`) ;
     - **attente**, qui garde la position `(x, y)` et l'URL `w` de la page attendue.

     **Toute sortie de l'état *attente*** exécute le nettoyage : l'observateur est déconnecté, la minuterie annulée et les
     écouteurs retirés.

     | Événement | Depuis | Vers |
     |---|---|---|
     | `beforeNavigate` de type `popstate` | tout état (nettoyage si *attente*) | **annoncé**, `u = to.url.href` |
     | tout autre `beforeNavigate` | annoncé | **repos** : un `beforeNavigate` reçu en annoncé prouve qu'aucune navigation n'est en vol, donc que le `popstate` a été annulé (aucun rappel, `client.js:2879`) |
     | `beforeNavigate` de type `leave`, `link` ou `form`, ou un `goto` vers un autre chemin que `w` | attente | **repos** |
     | `afterNavigate` de type `popstate` | annoncé | `table[to.url.href]` seule ; `w = to.url.href`. Un `popstate` redirigé arrive avec l'URL de la redirection : hors de `(app)` (`/login`, `/onboarding`), le layout est démonté et ses rappels retirés (`client.js:2241-2246`) ; dans `(app)`, la seule redirection (`users/+page.ts:9`, vers `/`) applique la position mémorisée de l'accueil, juste. Si l'entrée est présente : **attente** ; sinon **repos** |
     | `afterNavigate` d'un `goto` du **même chemin** que `u` | annoncé | `table[u]` (c'est le `goto` de normalisation qui a supplanté le `popstate`) ; `w = to.url.href`. Si l'entrée est présente : **attente** ; sinon **repos** |
     | tout autre `afterNavigate` (`link`, `form`, `enter`, `goto` vers un autre chemin) | annoncé | **repos**, sans rien appliquer : une navigation partie pendant le `popstate` n'émet pas de `beforeNavigate` (`client.js:1683-1686`) |
     | `afterNavigate` d'un `goto` du même chemin que `w` | attente | **attente**, même position, `w = to.url.href` |
     | `afterNavigate` de type `popstate` | repos | `table[to.url.href]` : un *Retour* pressé pendant une navigation arrive sans annonce. Présente : **attente** ; sinon **repos** |
     | tout autre `afterNavigate` | attente | **repos** |
     | geste de l'utilisateur, position appliquée, délai, démontage | attente | **repos** |

     - À `enter`, Kesh étant en `ssr = false` (le démarrage passe par `navigate`, `client.js:404-409`), `from` est un objet
       dont `url` est nul : le module ne lit pas `from.url` dans ce cas.
     - Le repli sur `from.url` des versions précédentes est retiré. Pour un `popstate` qui va au bout, `from.url` est la
       page **quittée** (`client.js:1664`, `:1933`).
     - **La page qui se positionne elle-même l'emporte.** Avant d'appliquer, le module cherche un élément
       `[data-scroll-target]` (ligne surlignée du Grand livre, 56-1). S'il en trouve un, il n'applique rien et revient
       au repos : la ligne surlignée prime sur la position mémorisée.
   - **Appliquer.** Dans l'état *attente*, la position est appliquée :
     - **tout de suite** si `document.documentElement.scrollHeight - document.documentElement.clientHeight >= y - 1` ;
     - sinon **dès que la condition est vraie** (`ResizeObserver` sur `document.body`).

     `window.scrollTo(x, y)` n'est appelé qu'une fois. La mise en page impose `min-w-[1280px]` (`+layout.svelte:329`) :
     `x` compte. Ensuite, l'observateur est déconnecté, la minuterie annulée et les
     écouteurs retirés.
   - **Les gestes** sont `wheel`, `touchstart`, `keydown` et `pointerdown`. Ils sont écoutés à partir de l'entrée en
     *attente*.
     - Les touches de navigation sont ignorées : `Alt` ou `Meta` avec une flèche, `BrowserBack`, ainsi que les boutons
       *Précédent* et *Suivant* d'une souris (`pointerdown` des boutons 3 et 4).
     - Les événements des 300 premières millisecondes sont ignorés. *(Annoté le 2026-11-28, revue de code P1, R5 :
       sauf un choix — `pointerdown` du bouton 0 hors toucher (revue P2, R2-1), `keydown` Entrée ou Espace non répété —, sans quoi la phrase
       suivante était fausse pendant la grâce.)*
     - Un `wheel` horizontal est ignoré (`|deltaX| > |deltaY|`, balayage arrière d'un pavé).
     - Un tri, une page ou un onglet choisis par l'utilisateur passent par un geste : l'attente s'arrête avant leur
       `goto`.
   - **Délai** : au bout de trois secondes, la position est appliquée, bornée par le navigateur.
   - **Portée.** Le module n'agit qu'au *Retour* et au *Suivant*, jamais à un lien.
     - Au rechargement (`enter`), le module ne fait rien. En `ssr = false`, SvelteKit rend la position enregistrée après
       la navigation de démarrage (`client.js:409`), sur une page encore courte : la position est **perdue au
       rechargement**, et au *Retour* qui recharge l'application. C'est une limite, écrite à l'AC-6 et constatée au T0.
   - *Constat* : Vitest du module, avec `ResizeObserver`, `scrollTo`, les rappels de navigation et le stockage simulés,
     dans l'ordre où SvelteKit les appelle. Chaque cas nomme la mutation qu'il tue :
     - application immédiate ;
     - application après agrandissement ;
     - maximum fractionnaire (`y - 1`) ;
     - arrêt sur chacun des quatre gestes ;
     - aucun arrêt sur une touche de navigation, un `wheel` des 300 premières ms, ou un `wheel` horizontal ;
     - repos sur `link`, et sur un `goto` vers un autre chemin ;
     - attente gardée, cible non relue, sur un `goto` du même chemin qui change l'URL ;
     - aucune écriture de la table pour l'URL en attente ;
     - cible absente, donc repos ;
     - cible lue sur `u` quand un `goto` du même chemin a supplanté le `popstate` ;
     - `popstate` dont `to` est absente de la table et `from` présente : **repos** (mutation : repli sur `from`) ;
     - `popstate` redirigé hors de `(app)` : aucun `scrollTo` ;
     - `link`, et `goto` vers un autre chemin, dans l'état annoncé sans `beforeNavigate` : **repos**, sans application ;
     - second *Retour* pendant l'attente : la minuterie et l'observateur du premier sont annulés (mutation : nettoyage
       omis, et un `scrollTo(0, y1)` survient) ;
     - `leave` : **repos** ;
     - `enter` avec `from` nul : aucune erreur ;
     - `popstate` annulé suivi d'un `link`, donc repos ;
     - deux *Retour* rapides dont le second n'émet pas `beforeNavigate` : seule la position du second s'applique ;
     - délai ;
     - nettoyage après application et au démontage ;
     - aucune action à `link` ni à `enter`, `enter` étant simulé avec `from.url` nul ;
     - transition après le *Départ* : un second *Retour* pendant l'attente laisse `table[u1]` inchangée (mutation :
       transition avant le *Départ*) ;
     - un `link` dans les 300 ms laisse `table[w]` inchangée ;
     - un `popstate` non annoncé, depuis le repos ;
     - un `beforeNavigate` reçu en annoncé ramène au repos (`popstate` annulé) ;
     - un `[data-scroll-target]` présent : aucune application ;
     - les boutons 3 et 4 n'arrêtent rien ;
     - `scrollTo(x, y)` avec la position horizontale ;
     - table bornée ;
     - stockage en échec.
6. **AC-6 — Ce que *Retour* rend, et ce qu'il ne rend pas** (dit au manuel et dans les commentaires du module) :
   - l'URL, avec les filtres qui y sont tenus ;
   - la position de défilement.
   - Il ne rend pas un dialogue ouvert au moment du clic.
   - Il ne rend pas un filtre tenu dans un `$state`, sauf les pages qui posent leur `snapshot` : le plan comptable (56-4)
     et les comptes bancaires (56-3).
   - Une page dont le contenu se vide pendant un chargement lancé par *Retour* sur la même route peut perdre la position.
     Elle est bornée si sa hauteur passe sous `y` pendant l'attente. Ce cas est à constater au T0 sur la page des Rapports,
     et la limite est écrite ici.
   - La position est bornée si la page a changé de hauteur.
   - Une ligne surlignée du Grand livre (56-1) prime sur la position mémorisée : celle de l'utilisateur, s'il avait défilé
     ailleurs, n'est pas rendue (compromis posé au mainteneur, Q12).
   - Au rechargement, la position est perdue (AC-5, *Portée*).
7. **AC-7 — E2E du *Retour* depuis trois pages d'origine.** `frontend/tests/e2e/account-links.spec.ts`, bloc `56-2`. Les
   E2E ont une fenêtre basse (`page.setViewportSize({ width: 1280, height: 420 })`, la mise en page ayant `min-w-[1280px]`)
   pour que les pages défilent. Chaque page est défilée **à la main** avant le clic.
   - **Écriture** :
     1. ouvrir une écriture de **24 lignes**, créée par l'API, et défiler jusqu'à la ligne 20 ;
     2. cliquer sur son compte : le grand livre s'ouvre, la ligne surlignée (`aria-current`) ;
     3. revenir par *Retour* : on est sur `/journal-entries/<id>`, et `window.scrollY` est rendu à ±2 px.
   - **Facture** :
     1. ouvrir une facture **validée de six lignes sans TVA, aux montants ronds**, défilée jusqu'à la dernière (la validation
        refuse une facture que son PDF ne contient pas ; huit lignes avec TVA peuvent l'être, `kesh-qrbill`) ;
     2. cliquer sur son compte de produit : le grand livre s'ouvre, la ligne surlignée ;
     3. revenir par *Retour* : l'URL est celle de la facture, et `window.scrollY` est rendu.
   - **Liste des écritures**, le cas du `replaceState` :
     1. ouvrir `/journal-entries?…`, filtrée (période), avec 40 écritures, et défiler ;
     2. cliquer sur le chevron d'une écriture basse, puis revenir par *Retour* ;
     3. le filtre est dans l'URL, et `window.scrollY` est rendu.
   - **Données** : le preset `with-company`, et des pièces créées par l'API. Deux helpers sont à écrire dans
     `frontend/tests/e2e/helpers/api-fixtures.ts`, à côté de `createAndValidateInvoiceViaApi` (`:145`, une ligne) et de
     `createJournalEntryViaApi` (deux lignes) : une écriture de *n* lignes, et une facture validée de *n* lignes. Un avoir
     est créé par l'API pour l'`axe`, par un troisième helper, `createCreditNoteViaApi`, qui émet l'avoir (`POST
     /credit-notes`). Les identifiants sont lus par l'API (modèle `invoice-write-off.spec.ts:131-136`).
   - **Mesures.** La position de référence est `window.scrollY`, lue juste avant le clic.
     - Le clic se fait par `locator.dispatchEvent('click')`, et non par `click()`, dont le défilement automatique fausserait
       la référence.
     - Le lien visé est désigné par son `data-testid` de ligne (`journal-entry-line-account-{lineId}`,
       `invoice-line-revenue-account-link-{index}`), puisque plusieurs liens portent le même nom.
     - Avant le clic, l'E2E attend `toHaveAttribute('href', /entryId=/)` sur ce `data-testid` : le repli d'`AccountLink`
       porte le même `data-testid` sur du texte.
     - Après le *Retour*, la position est lue par `expect.poll(…, { timeout: 2000 })`, avant le délai de trois secondes.
   - *Preuve du rouge*, constatée et notée au journal :
     - sans le correctif, aucun lien ;
     - sans le module, `window.scrollY` est **inférieur à `y − 2`** au retour sur chacune des trois pages.
   - `axe` sans violation (`wcag2a`, `wcag2aa`) sur la vue d'une écriture, une facture validée et un avoir.
8. **AC-8 — Rien d'autre ne bouge.**
   - Les libellés, leur texte, l'ordre des colonnes, les `data-testid` existants et les droits sont inchangés.
   - Les Vitest existants passent. Les adaptations, de la cellule de texte au lien, sont nommées au Change Log.
   - Les specs de navigation existantes passent sans modification : Rapports de l'Epic 55 et `homepage-charts`. À `origin/main`, aucun E2E
     n'emploie `goBack` (`grep -rn "goBack" frontend/tests/e2e`, vide à la P2) : les E2E de *Retour* des Epics 55 et 56 sont
     les premiers, et le T0 le revérifie.
9. **AC-9 — Manuel.**
   - Une phrase chacun, sur le lien et la ligne surlignée :
     - § *Écritures comptables*, vers *Cycle de vie d'une écriture* ou *Modifier ou supprimer une écriture*
     (`user-manual.tex:618`, `:626`), le manuel n'ayant pas de sous-section sur la vue d'une écriture ;
     - § *Validation d'une facture* (`:1514`) ;
     - § *Avoirs* (`:1952`).
   - **Correction** de la phrase de `:1520`, déjà fausse et présente dans le PDF. Elle devient : « (défaut) » sur un
     brouillon ; sur une facture émise, le compte inscrit, ou « — ».
   - La règle du *Retour* (AC-6) va à la présentation de l'interface (vers `:137`, relevé au T0).
   - `.tex` seul.

## Tests à écrire, et la preuve du rouge

- **Vitest** :
  - `return-scroll.svelte.test.ts`, neuf (AC-5) ;
  - les Vitest des trois vues, existants ou à créer (relevés au T0).
- Les Vitest et les E2E sont rouges sans le correctif. Journal : `kesh-gate-logs/s56-2/vitest-rouge-avant.log`.

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-2/` :
- la vue d'une écriture ;
- une facture validée, et une facture brouillon avec « (défaut) » ;
- un avoir ;
- le grand livre d'arrivée.

## Tâches

- [x] **T0** — Relever les lignes sur la branche, après la 56-1. Constater le défaut du `replaceState` sur la liste des
      écritures (E2E de l'AC-7, rouge), et le défilement sur `window`. Relever les E2E qui reviennent par *Retour*.
      Constater ce que la page des Rapports affiche pendant une requête lancée par *Retour* (AC-6).
- Les Vitest des trois vues, `journal-entry-page.test.ts`, `invoice-display-page.test.ts` et
  `credit-note-display-page.test.ts`, posent `authState.currentUser` (`authState.login`, comme `accounts-page.test.ts`). Ils
  simulent `listFiscalYears` et appellent `resetLinkPeriodCache()` : sans utilisateur, il n'y a pas de cache, et le lien
  reste du texte (56-1, AC-7).
- [x] **T1** — Écrire les tests rouges.
- [x] **T2** — Le module et son installation.
- [x] **T3** — E3, F1 et F2.
- [x] **T4** — Manuel, E2E et captures.
- [x] **T5** — Gates.

## Gates

- **Frontend** : les quatre commandes.
- **E2E** : `account-links.spec.ts`, et les specs des trois pages (à nommer au T0).
- **Suite E2E complète** au dernier commit de code de cette story, parce que le module touche toutes les pages.
- **À la clôture** : `nextest -p kesh-i18n` et `binary(textes_coherents)`, parce que le manuel change.

## Note de version

*Écritures, factures, avoirs* : le compte d'une ligne ouvre le grand livre de ce compte sur l'exercice de l'écriture, la
ligne surlignée. *Retour* ramène à la page à la même hauteur, avec les filtres qu'elle tient dans son adresse. (refs
#À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-2-1 — Une table URL → position, non le `snapshot`.** Le `snapshot` est rendu au démarrage et recapturé par un
  `replaceState`. La table, elle, est indépendante des deux.
- **C-56-2-2 — Attendre la hauteur, non un signal de chaque page.** Les pages restent inchangées.
- **C-56-2-3 — Le libellé entier en lien, hors des Rapports.** Le texte et les fonctions de libellé restent inchangés (D1).
- **C-56-2-4 — Deux visites de la même URL dans l'historique partagent une position.** C'est la dernière mémorisée.
  Limite assumée.

### References

- `epic-56-liens-de-compte.md`, D1, D3 et D5.
- Fiche 56-1.
- Inventaire : E3, F1 et F2.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (2026-11-28).

### Completion Notes List

**T0 — relevé sur la branche `epic/56-liens-de-compte-v2`, après la 56-1** (lignes lues) :
- Vue d'une écriture : `accountLabel` à `journal-entries/[id]/+page.svelte:226-229` (inchangé) ; la boucle des lignes
  était à `:658`, le libellé à `:661`. La page lit déjà `listFiscalYears` elle-même (`:132-143`), ce que l'AC-4 exclut du
  compte.
- Facture : `revenueAccountCell` à `invoices/[id]/+page.svelte:325-332`, cellule à `:1407-1409` ; avoir :
  `revenueAccountCell` à `credit-notes/[id]/+page.svelte:82-84`, cellule à `:198-200`. Statuts de l'avoir lus à
  `credit-notes.types.ts:8` (`draft`, `issued`, `cancelled`), `journalEntryId: number | null` à `:46`.
- Mise en page : `min-h-screen min-w-[1280px]` à `(app)/+layout.svelte:331` (la fiche disait `:329`), `<main
  class="flex-1 overflow-auto">` à `:489` (`:483`), sans hauteur bornée : la page défile sur `window` — **constaté** par
  l'E2E (les positions lues sont celles de `window.scrollY`, 368 à 1708 px).
- SvelteKit 2.70.3 (`node_modules/@sveltejs/kit/package.json`) : le défilement de fin de navigation (`client.js:2002-2014`)
  précède les rappels `afterNavigate` (`:2038-2040`) : une position appliquée dans `afterNavigate` n'est pas défaite.
  `_before_navigate` n'appelle pas les rappels pendant une navigation (`:1683-1686`) ; un `popstate` annulé est
  contrebalancé par `history.go`, filtré à `:2877-2879`.
- `replaceState` au montage : liste des écritures `journal-entries/+page.svelte:225-233` (le `goto` à `:232`), liste des
  factures `invoices/+page.svelte:153`. **Défaut constaté** par l'E2E de la liste des écritures, rouge sans le module
  (écart de 1708 px au retour).
- E2E qui reviennent par *Retour* : `grep -rn "goBack" frontend/tests/e2e` n'est **plus vide** (il l'était à
  `fbfa64a27`) : `reports-navigation.spec.ts` (7), `reports-entry-documents.spec.ts` (1), `account-links.spec.ts` (bloc
  56-1, 1) — ceux de l'Epic 55 et de la 56-1, fusionnés depuis. Ils passent sans modification dans la suite complète
  (ci-dessous).
- La seule redirection dans `(app)` : `users/+page.ts:8-10`, vers `/` (V6-3).
- **Page des Rapports pendant une requête lancée par *Retour*** (AC-6), **établi par lecture, non constaté à
  l'exécution** : sans rapport gardé, la page n'affiche que « Chargement… » (`reports/+page.svelte:780`, `:1787-1790`) ;
  avec un rapport gardé, l'ancien reste grisé (`:779`, `:1795`). Arrivée par *Retour* d'une autre route, la page est
  remontée et courte pendant la requête : le module attend la hauteur. La limite écrite à l'AC-6 vaut pour le cas où la
  position a déjà été appliquée et où la page se vide ensuite.
- D4 récrite (note du 2026-11-26) et D12 (notes des 2026-11-26 et 2026-11-28), relues : la ligne surlignée prime
  (`[data-scroll-target]`, cas Vitest) ; un `popstate` annulé puis un lien, puis un *Retour*, et le rejeu par
  `history.go` : deux cas Vitest.
- LOW V6 repris : V6-1 (modificateurs seuls ignorés, cas Vitest), V6-2 (limite après le délai ou un geste, au manuel et au
  commentaire du module), V6-3 (ci-dessus), V6-6 (table bornée : cas Vitest), V6-7 (*Suivant* : cas Vitest). V6-4 et V6-5
  sans objet ici.

**Code** : `lib/shared/navigation/return-scroll.svelte.ts` (neuf) — la table en `sessionStorage` (50 entrées), l'automate
de l'AC-5 (`createReturnScroll`, testé seul) et `installReturnScroll()`, appelé une fois dans `(app)/+layout.svelte`. E3,
F1 et F2 passent par `AccountLink` (56-1), libellés et fonctions de libellé inchangés (`account-label.ts` non touché) ; la
facture gagne `revenueAccountCellId` (le compte affiché : celui de la ligne, ou le défaut sur un brouillon, sinon `null`,
« — » restant du texte).

**Tests** (de `81879afb7^` à `e642e2ef8`, fichiers de la 56-2 seulement ; périmètre corrigé à la revue P1, R10 — il disait « de `ea3c3fb78^` », un commit de la 56-1 postérieur aux commits de code de la 56-2) :
- `return-scroll.svelte.test.ts`, neuf : 40 cas (`vitest-vert-2.log`).
- Vues : 4 cas pour l'écriture, 9 pour la facture (AC-2 et AC-4), 5 pour l'avoir — tous rouges sans le correctif :
  `56-2/vitest-rouge-avant.log`, 18 échecs (4 + 9 + 5) et le fichier du module introuvable.
- **Mutations** du module (`56-2/mutations.log`, `mutation-m1.log`) : douze, toutes tuées — `y - 1` → `y`, Départ sans
  exception, repli sur `from`, `[data-scroll-target]` ignoré, `scrollTo(0, y)`, grâce de 300 ms omise, `wheel` horizontal,
  `popstate` non annoncé ignoré, lecture sur `to` au `goto` supplantant, transition avant le Départ, boutons 3 et 4,
  nettoyage omis. (La première M1 avait muté le commentaire d'en-tête, non le code : rejouée sur la ligne de code.)
- E2E `account-links.spec.ts`, bloc `56-2` : quatre tests (écriture de 24 lignes, facture validée de six lignes sans TVA,
  avoir, liste filtrée de 40 écritures) ; trois helpers neufs dans `helpers/api-fixtures.ts`
  (`createJournalEntryWithLinesViaApi`, `createInvoiceWithLinesViaApi`, `createCreditNoteViaApi`).
  - *Preuve du rouge sans le module* (`56-2/e2e-rouge-sans-module/e2e.log`, pages liées, module absent) : écarts de 853,
    368 et 1708 px au retour sur l'écriture, la facture et la liste ; l'avoir (sans *Retour*) passe.
  - *Sans le correctif, aucun lien* : établi par les Vitest rouges ci-dessus, non par un E2E de plus.
  - `axe` (`wcag2a`, `wcag2aa`, sur `main`) sur la vue d'une écriture, une facture validée et un avoir.

**Gates** :
- Frontend complet (`56-2/front-1/`) : `lint-i18n-ownership`, `test:unit` (338 fichiers, 6021 tests) et `build` verts ;
  `check` rouge sur le typage de deux tests neufs (39 erreurs, toutes dans `invoice-display-page.test.ts` et
  `credit-note-display-page.test.ts`), corrigé (`36a8868eb`) puis `npm run check` seul vert (`56-2/check-2/`, 0 erreur).
  `sitesTotal` et `CANDIDATES_ATTENDUES` inchangés (aucune clé ni libellé neufs ; gardes vertes).
- **E2E, suite complète** au dernier commit de code (`d131534ea`, `56-2/e2e-complet-1/`) : 595 tests, **561 passés, 14
  échecs, 20 ignorés** (56,4 min). Jugés spec par spec contre `docs/testing.md` § *Les échecs attendus* :
  - sept échecs de la KF-029 (#97), tous attendus : `mode-expert.spec.ts:26`, `:41`, `onboarding-path-b.spec.ts:65`,
    `:92`, `onboarding.spec.ts:57`, `:77`, `:150` ;
  - sept échecs des sept premiers tests de la suite (`account-links.spec.ts`, cinq ; `accounts-groups.spec.ts:86`,
    `:186`), tous à l'attente de `#username` dans la page de connexion. **Récrit à la revue P1 (R1)** : la cause
    d'abord écrite ici (« le `npm run build` du gate frontend réécrivait `frontend/build` ») n'est pas celle que
    montrent les journaux. Ce qu'ils établissent :
    - `front.sh` (`56-2/front-1/`) et `e2e.sh` sont partis à la **même seconde**, 15:26:54 (naissance de
      `front-check.log` et de `e2e-front-build.log`) : le `npm run check` du gate frontend (`svelte-kit sync &&
      svelte-check`, fini à 15:27:36) a tourné pendant le `vite build` de l'E2E (fini à 15:28:02) ;
    - le backend de l'E2E démarre à 15:28:08 et Playwright à 15:28:09 ; le test 1 (3,0 min) puis les tests 2 à 7
      (30,1 s chacun) occupent la plage de 15:28:10 à 15:34:30 environ ;
    - le `vite build` du gate frontend ne commence qu'après Vitest, à 15:33:11, et finit à 15:34:14 : les tests 1 à 5
      ont échoué **avant** lui, seuls les tests 6 et 7 pendant ;
    - `e2e-backend.log` ne reçoit **aucune requête d'API** de 15:28:08 à 15:34:39 (hors la sauvegarde automatique de
      15:33:08) : l'application servie ne faisait aucun appel, donc ne s'exécutait pas, dès le départ ; la première
      requête arrive 25 s après la fin du build du gate frontend, et la suite passe ensuite.
    Il s'ensuit que les 554 tests suivants ont été servis par le build du gate frontend, non par celui de l'E2E (même
    code de production, `d131534ea`). **Hypothèse, non établie** (les traces de Playwright n'ont pas été ouvertes) : le
    `svelte-kit sync` concurrent a réécrit `.svelte-kit/` pendant le `vite build` de l'E2E, qui a produit une sortie
    inutilisable. Faute d'environnement, non de code : tous les échecs attendent `#username` sans qu'aucune requête
    n'atteigne le serveur, et les deux specs **rejouées seules**, sans autre construction en cours, passent
    (`56-2/e2e-cible-2/` : 7 passés ; `56-2/e2e-cible-3/`, après le déplacement des captures : 5 passés). La suite
    complète a été rejouée à la remédiation P1 (Change Log).
  - Les specs de navigation de l'Epic 55 et des trois pages passent sans modification dans la suite complète :
    `reports-navigation` (14), `reports-entry-documents` (5), `homepage-charts` (11), `journal-entries` (25),
    `invoice-revenue-account` (3), `credit-notes` (2), `fx-entries` (9).
  - Les commits suivants ne touchent que des tests (`36a8868eb`, typage Vitest ; capture déplacée dans
    `account-links.spec.ts`), rejoués par `e2e-cible-3`.
- **Clôture** (manuel changé) : `nextest -p kesh-i18n` 42 passés, `-p kesh-api -E 'binary(textes_coherents)'` 35 passés
  (`56-2/nextest-i18n.log`, `56-2/nextest-textes.log`).
- **Captures** (thème clair, `s56-dev2/captures/`) : `56-2-1-vue-ecriture`, `56-2-2-facture-validee`,
  `56-2-3-facture-brouillon-defaut`, `56-2-4-avoir`, `56-2-5-grand-livre-arrivee`.

**Écarts à la fiche** :
- Le manuel ne dit pas encore que le plan comptable et les comptes bancaires gardent leurs cases au *Retour* (AC-6) : ces
  `snapshot` sont posés par la 56-3 et la 56-4 ; l'écrire maintenant serait faux. Le commentaire du module le dit, avec
  les stories.
- Les captures sont dans `s56-dev2/captures/` (consigne de l'orchestrateur), préfixe `56-2-`, non dans `s56-2/`.
- Le cas Vitest « `popstate` redirigé hors de `(app)` » simule le démontage du layout (`destroy`), le module ne voyant
  pas la redirection elle-même.

### Issues à ouvrir

- LOW, outillage des gates de l'epic (hors dépôt ; récrit à la revue P1, R1) : lancés à la même seconde, `front.sh`
  et `e2e.sh` ont fait tomber les sept premiers tests de la suite complète (paragraphe des gates ci-dessus, faits et
  hypothèse). L'outillage a changé depuis (16:31) : les deux `npm run build` passent sous un verrou commun et
  l'E2E sert une copie à part du build. **Reste ouvert** : le `npm run check` de
  `front.sh` (`svelte-kit sync`, qui réécrit `.svelte-kit/`) n'est pas sous ce verrou, alors que c'est lui qui
  tournait pendant le build de l'E2E ; si l'hypothèse est juste, le cas se reproduirait. À mettre sous le même
  verrou, ou à ne pas lancer les deux ensemble. Pas une issue du produit : à transmettre à l'orchestrateur, Epic 56,
  story 56-2.

### File List

- `frontend/src/lib/shared/navigation/return-scroll.svelte.ts` (neuf)
- `frontend/src/lib/shared/navigation/return-scroll.svelte.test.ts` (neuf)
- `frontend/src/routes/(app)/+layout.svelte`
- `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`
- `frontend/src/routes/(app)/journal-entries/[id]/journal-entry-page.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/routes/(app)/invoices/[id]/invoice-display-page.test.ts`
- `frontend/src/routes/(app)/credit-notes/[id]/+page.svelte`
- `frontend/src/routes/(app)/credit-notes/[id]/credit-note-display-page.test.ts`
- `frontend/tests/e2e/account-links.spec.ts`
- `frontend/tests/e2e/helpers/api-fixtures.ts`
- `docs/manual/fr/user-manual.tex`
- `_bmad-output/implementation-artifacts/56-2-depuis-l-ecriture-et-la-facture.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Opus) 0/3/6/10, remédiée et récrite :
  - priorité entre le recentrage et le *Retour* (V1-1 : pas de recentrage au `popstate`, 56-1 AC-5) ;
  - facture de huit lignes et fenêtre basse (V1-2) ;
  - module récrit sur une table URL → position, qui résiste au `replaceState` et ignore le démarrage (V1-3, V1-4) ;
  - E2E de l'écriture avec `scrollY`, et liste des écritures (V1-5) ;
  - statuts réels, annulée comprise (V1-6) ;
  - libellé entier en lien, `account-label.ts` inchangé (V1-7) ;
  - correction du manuel `:1520` (V1-8) ;
  - cas du module et mutations (V1-9).
  - LOW V1-10 à V1-19 repris : lignes, délai, `#id`, `pointerdown`, aucune requête de plus, Epic 39 au layout, paragraphes
    du manuel, stockage, valeur du rouge, pages d'`axe`.
- 2026-11-26 : validation P2 (Sonnet) 0/1/2/6, remédiée.
  - V2-1 : les règles du module sont écrites en types et en chemins, l'objet `Navigation` ne distinguant pas le
    `replaceState`.
  - V2-2 : la table n'est pas écrite pour une URL en attente.
  - V2-3 : le recentrage se décide sur le type d'arrivée par un helper partagé, posé à la 56-1, qu'un `goto` de
    normalisation ne trompe pas.
  - LOW repris :
    - restes du fichier d'epic ;
    - helpers de l'E2E, et `axe` de l'avoir ;
    - aucun `goBack` existant ;
    - démontage ;
    - mesure et clic ;
    - chemins sous `kesh-db` ;
    - `journalEntryId` nul ;
    - cas « payée » déclaré comme filet.
  - Le comptage des modules renvoie à D10, non à D1 (P2 de la 56-1, V2-1).
- 2026-11-26 : remédiation de la P2 du fichier d'epic (V2-1 HIGH, V2-2, V2-11) : drapeau « retour » et cible lue dans `afterNavigate` (`beforeNavigate` n'est pas appelé pendant une navigation) ; normalisation définie par le chemin, avec sa limite ; écouteurs armés après la navigation, `Alt+←` et inertie ignorés ; facture de six lignes sans TVA.
- 2026-11-26 : validation P3 (Opus) 0/0/3/9, et P3 du fichier d'epic (V3-2), remédiées.
  - V3-1 : le module devient un automate à trois états. La cible est lue une fois, sur `to.url`, sinon sur `from.url`, et
    gardée par un `goto` du même chemin. Un `popstate` annulé ne laisse rien.
  - V3-2 : la variante E2E « normalisation après la fin du `popstate` » est retirée et renvoyée au Vitest.
  - V3-3 : la formule de hauteur passe par `clientHeight`, avec `y - 1`.
  - LOW repris :
    - V3-4 à relever au T0 ;
    - AC-4 : un appel de `listFiscalYears` ;
    - statuts de l'avoir ;
    - tableau du fichier d'epic ;
    - rechargement servi par SvelteKit ;
    - « la moins récemment écrite » ;
    - note de version ;
    - lignes ;
    - `wheel` horizontal.
- 2026-11-26 : validation P4 (Sonnet) 0/0/3/5, et P4 du fichier d'epic (V4-6, V4-7, V4-9), remédiées.
  - V4-1 : pas de repli sur `from.url` pour un `popstate`. L'URL annoncée est gardée ; le repli ne vaut que pour un
    `goto` du même chemin.
  - V4-2 : dans l'état annoncé, tout autre `afterNavigate` ramène au repos.
  - V4-3 : toute sortie de l'attente nettoie.
  - LOW :
    - comptes bancaires à l'AC-6 ;
    - `leave` et `enter` sans `from` ;
    - E2E (`dispatchEvent`, `data-testid` de ligne, `expect.poll`) ;
    - V3-4, désormais au T0 et à l'AC-6 ;
    - helper d'avoir ;
    - utilisateur posé dans les Vitest.
- 2026-11-26 : validation P5 (Opus) 0/0/1/8, et P5 du fichier d'epic (V5-1, V5-6), remédiées.
  - V5-1 : le *Départ* se décide avant toute transition, et l'attente garde son URL `w`.
  - LOW :
    - redirection décrite ;
    - `enter` avec `from.url` nul ;
    - position perdue au rechargement, écrite en limite ;
    - boutons 3 et 4 ;
    - compte de l'AC-4 sur la facture ;
    - E2E : attente du `href` ;
    - `x` gardé ;
    - `beforeNavigate` reçu en annoncé qui ramène au repos ;
    - citations et noms des Vitest ;
    - brouillon hors exercice ;
    - `popstate` non annoncé.
  - **Simplification de la 56-1** : une ligne surlignée (`data-scroll-target`) l'emporte sur la position mémorisée.
  - **Signal de splitting** : les P3 et P4 ont trouvé chacune trois MEDIUM dans l'automate, nés de sa remédiation
    précédente. C'est un recyclage, déclaré au mainteneur (Q12). L'automate reste dans un seul module ; la P6 dira s'il
    converge.
- 2026-11-26 : validation P6 (Sonnet) 0/0/0/7 — **validation terminée**.
  - Tendance : P1 Opus 0/3/6/10 → P2 Sonnet 0/1/2/6 → P3 Opus 0/0/3/9 → P4 Sonnet 0/0/3/5 → P5 Opus 0/0/1/8 → P6
    Sonnet 0/0/0/7. Le signal de splitting (Q12) retombe : 3, 3, 1, puis 0 au-dessus de LOW.
  - Retrait de texte, sans passe, après le retrait de l'amenée à l'écran de la 56-5 (P6 de la 56-5) : la 56-5 ne porte
    plus `data-scroll-target`, et les deux renvois à la 56-5 sont retirés.
  - Les sept LOW se reprennent **au T0**, ligne lue citée au Change Log :
    - V6-1 : modificateurs seuls ignorés (`Alt`, `AltGraph`, `Control`, `Meta`, `Shift`), avec un cas Vitest ;
    - V6-2 : limite après le délai ou après un geste, écrite à l'AC-6 ;
    - V6-3 : « les pages réservées redirigent vers `/` » ;
    - V6-4 : `restore_snapshot` après l'application, relevé au T0 de la 56-3 ;
    - V6-5 : 56-5, sans objet après son retrait ;
    - V6-6 : rédaction des cas et de la table bornée ;
    - V6-7 : *Suivant*, même `popstate` (`delta` > 0).
- 2026-11-26 : au **T0** (P7 de la 56-1, V7-2), le cas Vitest « `[data-scroll-target]` présent : aucune application » précise que l'attribut apparaît pendant l'*attente*, avant l'agrandissement ou le délai.
- 2026-11-26 (soir) : note d'en-tête sur D4 récrite et D12 (garde), à relire au T0 ; sans passe de remédiation.
- 2026-11-28 : note des décisions du mainteneur (E1 à la 56-5, D12 récrite en dialogue) ; aucun critère changé ; passe
  ciblée de validation sur le versement (`kesh-gate-logs/s56-dev2/validation-decisions/`).
- 2026-11-28 : développement (`bmad-dev-story`) — T0 (lignes lues au Dev Agent Record), tests rouges, module de *Retour*
  et son installation, E3, F1, F2, manuel ; statut `review`, sans revue de code.
  - Manuel (lignes de la branche) : § *Vue d'ensemble de l'interface* (`:140`, la fiche disait `:137`) gagne le
    paragraphe du *Retour* ; § *Cycle de vie d'une écriture* (`:700`, fiche `:618`) ; § *Validation d'une facture*
    (`:1595`, fiche `:1514`) et la phrase de `:1601` (fiche `:1520`) corrigée : « (défaut) » sur un brouillon, sur une
    facture émise le compte inscrit ou « — » ; § *Avoirs et notes de crédit* (`:2034`, fiche `:1952`).
  - Adaptations des Vitest existants : aucune ; les trois fichiers de vues gagnent leurs cas, et la facture et l'avoir un
    simulacre de `listFiscalYears` (et, pour l'avoir, de l'utilisateur connecté).

- 2026-11-28 : **revue de code P1** (Opus, trois lentilles) 0/0/1/9, remédiée en un lot (`f7f658f8c` tests,
  `ae241d451` code, `be66f0231` manuel). Prémisse de chaque finding lue au code ou aux journaux avant correction.
  - R1 (MEDIUM, record) : paragraphe des gates et *Issues à ouvrir* récrits d'après les horodatages de
    `56-2/e2e-complet-1/` et `56-2/front-1/` (départ simultané à 15:26:54, `check` du gate frontend pendant le build de
    l'E2E, tests 1 à 5 tombés avant le build du gate frontend, aucune requête d'API avant 15:34:39). La cause est
    écrite comme hypothèse (`svelte-kit sync` concurrent), non établie. Reste ouvert, à l'issue : le `check` de
    `front.sh` n'est pas sous le verrou de build posé depuis.
  - R2 (LOW, D7) : la suite E2E complète est rejouée au dernier commit de code de cette remédiation (ci-dessous).
  - R3 (LOW, tests) : les trois cas « exercices en échec » attendent l'appel de `listFiscalYears`, la consommation de
    son rejet et un tour de minuterie avant de contrôler le `SPAN`.
  - R4 (LOW, DRY, production) : `revenueAccountCellId` retiré ; `revenueAccountCell` rend `{ id, label }`, le compte du
    lien se déduisant du libellé de `invoiceRevenueAccountLabel` (seule source de la règle) : une ligne à `null` vise le
    défaut de la société, sauf quand le libellé est « — ». Un seul appel par ligne (`{@const}`). Reste dans la page :
    `account-label.ts` n'est pas touché, le compte des modules (D10) ne change pas. Même symptôme cherché ailleurs :
    l'avoir et l'écriture passent le compte de la ligne tel quel, sans règle dupliquée.
  - R5 (LOW, production) : pendant la grâce de 300 ms, un choix — `pointerdown` du bouton 0, `keydown` Entrée ou
    Espace non répété — arrête l'attente (`isChoice`) ; `wheel`, `touchstart`, une touche répétée et les autres
    boutons restent ignorés. Rouge d'abord : `56-2/remed-p1/vitest-rouge-r5.log`, 3 échecs (clic, Entrée, Espace),
    puis vert. Cas neufs : les trois choix suivis d'un `goto` du même chemin (aucun `scrollTo`), `touchstart` de la
    grâce ignoré, Entrée répétée, `PageDown` et bouton 2 de la grâce ignorés. AC-5 annotée (phrase des 300 ms),
    commentaire du module complété.
  - R6 (LOW, commentaire) : la limite « page qui se vide » reformulée (pendant l'attente, la position attend ; après
    le délai ou un geste, le module n'agit plus et la page qui se vide la perd), lignes recoupées.
  - R7 (LOW, manuel, `.tex` seul) : « hors brouillon » à l'aperçu du *Retour* (`:162`) ; au § *Validation d'une
    facture*, un brouillon daté hors de tout exercice garde ses comptes en texte, et un tiret reste sans lien.
  - R8 (LOW, E2E) : `toHaveURL((u) => u.pathname + u.search === href)` au lieu d'une expression régulière non
    échappée. Même symptôme cherché (`new RegExp(\`${`) : les autres sites d'`account-links.spec.ts` interpolent des
    identifiants numériques ou une date ; `journal-entries.spec.ts:769` (hors story) interpole un préfixe constant.
  - R9 (LOW, tests) : cas « `goto` du même chemin redirigé ailleurs » ; mutation « `toIdle` omis dans `after` en
    attente » tuée (`56-2/remed-p1/mutation-r9.log`, 1 échec), module rétabli.
  - R10 (LOW, record) : périmètre des tests corrigé en `81879afb7^..e642e2ef8`.
  - Vitest ciblé (cinq fichiers : module, trois vues, `account-label.test.ts`) : 125 passés
    (`56-2/remed-p1/vitest-vert.log`).
  - **Gates de la remédiation** (arbre de travail partagé avec la 56-3, dont le code non commité était présent à
    chaque construction : les gates mesurent la 56-2 **avec** l'état en cours de la 56-3).
    - Frontend complet (`56-2/remed-p1/front/`) : `lint-i18n-ownership` et `build` verts ; `test:unit` 6084 passés,
      7 échecs ; `check` 13 erreurs. Tous dans des fichiers de la 56-3 en cours (`CancelReconciliationDialog`,
      `ReconciliationProposals`, `UnsavedChangesDialog`, `unsaved-changes`, `bank-accounts-page-links`,
      `modals-no-ledger-link`, et les gardes i18n `i18n-keys` et `i18n-libelle-en-dur`, que les catalogues modifiés
      par la 56-3 font bouger) ; aucun dans un fichier de la 56-2, dont les cinq fichiers Vitest sont verts (ci-dessus).
    - E2E ciblé (`56-2/remed-p1/e2e-cible/`, `journal-entries`, `invoice-revenue-account`, `credit-notes`, bloc 56-2
      d'`account-links`) : 34 passés, 6 ignorés, aucun échec ; les quatre tests du bloc 56-2 verts.
    - **E2E, suite complète** au dernier commit de code de la remédiation (`be66f0231`, `56-2/remed-p1/e2e-complet/`,
      17:00 à 17:57) : 556 passés, 19 échecs, 20 ignorés, 6 non joués (56,9 min). Jugés spec par spec :
      - sept de la KF-029 (#97), attendus : `mode-expert.spec.ts:26`, `:41`, `onboarding-path-b.spec.ts:65`, `:92`,
        `onboarding.spec.ts:57`, `:77`, `:150` ;
      - quatre du bloc 56-3 d'`account-links.spec.ts` (`:452`, `:524`, `:649`, `:673`), story en développement ;
      - huit autres (`bank-accounts-crud.spec.ts:81`, `bank-import.spec.ts:130`, `fiscal-years.spec.ts:475`,
        `homepage-charts.spec.ts:121`, `:263`, `homepage-dashboard.spec.ts:53`, `invoices-settle-unknown-outcome.spec.ts:139`,
        `reconciliation-unreject.spec.ts:134`). **Environnement en cause pour l'essentiel, établi par les journaux** :
        à 17:18:07, un E2E de la 56-3 (`56-3/e2e-1/`) a recréé la base `kesh_e56_e2e` et remplacé la copie servie
        pendant que la suite tournait ; son backend n'a pas pu se lier au port 3556 (`Address already in use`), et
        ses six tests ont tourné contre le backend de la suite. Datés par les durées cumulées (estimation qui retarde
        d'une à trois minutes), cinq des huit tombent après 17:18 ; `bank-accounts-crud:81`, `bank-import:130` et
        `fiscal-years:475` avant.
      - **Rejeu seul des sept specs** (`56-2/remed-p1/e2e-rejeu-2/`, 18:03 à 18:07, aucun autre E2E pendant,
        backend lié sans erreur) : 46 passés, **1 échec**, `bank-import.spec.ts:130` (« refuses a CAMT.053 statement
        it cannot reread ») : `toHaveCount(rowsBefore)` attend 0 ligne, en reçoit 1. Le test lit `rowsBefore` dès que
        le titre est visible, peut-être avant que la liste ait chargé l'import du test précédent (`:102`) ; il
        passait à la suite complète de la 56-2 (`56-2/e2e-complet-1/`). Hypothèse, non établie (trace non ouverte) ;
        aucun fichier de l'import bancaire n'a changé dans la 56-2 ni dans sa remédiation. Issue à ouvrir ci-dessous.
      - Un premier rejeu (`56-2/remed-p1/e2e-rejeu/`) est sans valeur : il a croisé un second E2E de la 56-3
        (`56-3/e2e-2/`, 17:59), qui tenait le binaire (`Text file busy`) et le port.
    - Clôture (manuel changé) : `nextest -p kesh-api -E 'binary(textes_coherents)'` 35 passés
      (`56-2/remed-p1/nextest-textes.log`).
  - Issues à ouvrir, à transmettre à l'orchestrateur :
    - outillage des gates de l'epic (hors dépôt) : `e2e.sh` n'a pas de verrou d'ensemble ; deux E2E du même worktree
      partagent la base `kesh_e56_e2e`, le port 3556, la copie servie et le binaire copié, et le second, dont le
      backend ne se lie pas, joue ses tests contre le backend du premier (il ne vérifie que `/health`). C'est ce qui a
      faussé la suite complète de la remédiation. À poser sous un verrou, ou à faire échouer le second.
    - `bank-import.spec.ts:130` rouge au rejeu seul (ci-dessus), à confirmer : lecture de `rowsBefore` avant le
      chargement de la liste ? P3 (test défaillant), à trier.
- 2026-11-28 : **revue de code P2 ciblée** (Sonnet, chasseur de régressions, prompt `…-revue-prompt-p2.md`) **0/0/0/2**,
  deux LOW de production corrigés en un lot : R2-1, un `pointerdown` tactile (`button === 0`) arrêtait l'attente pendant
  la grâce alors que le `touchstart` du même toucher y est ignoré — `isChoice` exclut `pointerType === 'touch'`
  (`35de61c60` rouge d'abord, `$GATE_LOGS/s56-dev2/56-2/remed-p2/vitest-rouge.log` : 1 échec sur 48 ; `b1ec802df`) ;
  R2-2, le tiret « — » recopié dans `invoices/[id]/+page.svelte` — `NO_ACCOUNT_LABEL` exporté d'`account-label.ts`,
  seule source, utilisé par les deux fonctions de libellé et par la page (symptôme grepé : aucune autre comparaison à un
  tiret littéral dans `frontend/src`). AC-5 annotée (« hors toucher »). Gates : Vitest ciblé (module, `account-label`,
  pages facture, écriture, avoir) 229 passés (`56-2/remed-p2/vitest-vert.log`) ; E2E `account-links.spec.ts -g 56-2`
  4 passés (`56-2/remed-p2/e2e-cible/`), build frontend compris ; `npm run check` complet au gate frontend de la 56-3.
- 2026-11-28 : **revue de code P3 ciblée** (Haiku, prompt `…-revue-prompt-p3.md`) **0/0/0/0** : **revue de code
  terminée**. Tendance : P1 Opus 0/0/1/9 → P2 Sonnet 0/0/0/2 → P3 Haiku 0/0/0/0. Statut `done`.
  - Suite E2E complète au dernier commit de code (D7) : les deux suites de la story sont faussées (la première par un
    `check` concurrent, la seconde par la collision avec `56-3/e2e-1`) ; la suite complète propre se joue à la tête de
    l'epic, après la 56-3 (`$GATE_LOGS/s56-dev2/enquete-connexion/constat-2026-11-28.md`), et sera citée ici.
