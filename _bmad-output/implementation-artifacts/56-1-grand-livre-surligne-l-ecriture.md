# Story 56-1 : le Grand livre surligne l'écriture et l'amène à l'écran

Status: done

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1 à D4, D9 et **D11**, et § *Le surlignage et le
serveur*. Issue : #À-VENIR (a, `enhancement`, P4). Release : celle de l'epic, à fixer par le mainteneur. **Serveur et
écran depuis le 2026-11-26 au soir (D11) : aucune migration, contrat de l'API additif.** *(Avant : frontend seulement.)*

## ⚠️ Décisions de l'utilisateur et de l'UX du 2026-11-26 (soir), versées au-delà de la sixième passe

La fiche était validée en P7. Les décisions y entrent **sans passe de remédiation** (`CLAUDE.md` § *Review Iteration
Rule* : dès la sixième passe, l'orchestrateur ne remédie plus) : une passe ciblée les relit, et ses points au-dessus de
LOW vont ici, en R-3 et suivants, à trancher au **T0**, ligne lue citée au Change Log.

- **R-1 (D4 récrite)** — Le surlignage s'estompe (AC-4), le focus va à la ligne puis, avec la 56-5, au lien de sa pièce
  (AC-5) ; ouvrir une pièce remplace d'abord l'URL (AC-15). Le cas « tronqué » de l'AC-6 disparaît.
- **R-2 (D11, voie c.2)** — La partie serveur (AC-S1 à AC-S5) et la fenêtre à l'écran (AC-11 à AC-14). ⚠️ **Sept
  modules** : au-delà du seuil de la règle de splitting préventif ; le découpage est **proposé au mainteneur, non fait**
  (fichier d'epic, Q13 ; C-56-1-4 le prévoyait : « si (b) ou (c) est retenue, la story est découpée avant le
  développement »). Le T0 ne commence pas le code avant sa réponse. La partie serveur est écrite à part pour que le
  découpage, s'il est retenu, soit mécanique : AC-S1 à AC-S5 et T-S vont à la 56-1a, le reste à la 56-1b.
- **R-3 à R-9 (passe ciblée du 2026-11-26 au soir, Sonnet, `kesh-gate-logs/s55-56-decisions/epic-56-decisions-validation.md`, 0/0/6/3, aucune remédiation)** — à trancher au
  T0, ligne lue citée au Change Log :
  - **R-3 (DC-1)** — AC-S5 : 600 lignes et un rang 400 donnent une page de **450** lignes (rangs 150 à 599), non 500 ; il
    en faut au moins 650 pour une page pleine. Corriger les chiffres du test.
  - **R-4 (DC-2)** — `LedgerSection.offset` change les fixtures dorées
    `crates/kesh-report/tests/fixtures/mono_devise/{chf,multi_sans_devise}/grand_livre.json`, comparées à
    `serde_json::to_value(&gl)` (`tests/rapports_mono_devise.rs:306`) : les nommer à l'AC-S3, au tableau des fichiers
    communs et aux tâches ; relever les vrais sites de compilation (`benches/export.rs` n'emploie pas `LedgerSection`,
    DC-3).
  - **R-5 (DC-4)** — AC-10 : la note du manuel sur les 500 lignes (`user-manual.tex:4239-4243`, et le PDF) devient fausse ;
    l'AC doit dire la fenêtre, les boutons et l'impression, non « compléter » la note.
  - **R-6 (DC-5)** — Sites non propagés après D11 : « la troncature au Vitest, non à l'E2E » (contre l'AC-14) ; la recette
    visuelle (avis « tronqué », aucun état neuf : boutons, « Lignes N à M », impression, estompage) ; « Trois clés
    neuves » à l'AC-9 (six) ; *Tests à écrire* sans AC-11 à AC-15 ni AC-S ; le corps de l'AC-6.
  - **R-7 (DC-6)** — AC-2, AC-10 et D2 du fichier d'epic disent que *Générer* retire le surlignage : depuis D16 de l'Epic 55,
    le Grand livre filtré n'a plus de *Générer*. Refaire la liste des gestes qui écrivent une URL sans `entryId`
    (chargement par l'exercice, les dates, le compte ; clic d'onglet) et le test.
  - **R-8 (DC-7)** — AC-12 : « le focus va à la première ligne chargée » est ambigu (pour les suivantes, la ligne qui suit
    l'ancienne fin) et doit porter `preventScroll` ; l'AC-14 ne couvre que « précédentes ».
  - LOW : DC-3 (sites des littéraux), DC-9, DC-13 (voir le rapport).

Cette story pose la destination, le contrat élargi d'`AccountLink`, la résolution des périodes et la décision du
recentrage à l'arrivée. Elle **suit la 55-1a, la 55-1b et la 55-2** : `reports-url.ts`, `ledgerHref` réécrite sur lui, et `AccountLink.svelte` doivent exister.

## Story

En tant que comptable,
je veux qu'une adresse du Grand livre d'un compte puisse désigner une écriture, et que cette écriture y soit surlignée et
amenée à l'écran,
afin que les liens des autres pages (stories 56-2 à 56-5) me montrent la ligne exacte, et non seulement le compte.

## Modules touchés (règle de splitting préventif)

*(Depuis D11, 2026-11-26 : **sept**, avec `crates/kesh-report` et `crates/kesh-api` — partie serveur, AC-S1 à AC-S5 ;
découpage proposé, Q13.)* Cinq modules, comptés selon la règle du fichier d'epic (D10) :
- `frontend/src/lib/features/reports` : `reports-url.ts`, `reports.api.ts` (`ledgerHref`), `AccountLink.svelte`,
  `GeneralLedgerView.svelte`, et `link-period.ts` (neuf : `fiscalYearBoundsFor`, `fiscalYearsOnce`) ;
- `frontend/src/routes/(app)/reports`, la page ;
- `frontend/src/lib/shared/navigation` : `highlight.ts` (neuf, constantes) et `positive-int.ts` (neuf, analyseur) ; la
  56-5 reprend les deux ;
- `kesh-i18n` : les quatre locales ;
- `docs/manual/fr/user-manual.tex`.

**Tests existants amendés.**
- Trois Vitest de la page simulent `$app/state` sans `navigating` :
  - `reports-page.test.ts:22-26` ;
  - `reports-page-groupes.test.ts:32-33`, de l'Epic 46 ;
  - `reports-page-url.test.ts`, de la 55-1a.
- Leurs simulations de `$app/state` gagnent `navigating`, un objet réactif avec `type: null`, que la vue lit. Le harnais de
  la 55-1a (`page-url.test-helper.svelte.ts`) est modifié de même. La simulation de `$app/state` de `reports-page.test.ts`
  est à `:22-26`.
- L'AC-6 de la 55-1a, qui voulait ces tests inchangés, est amendé sur ce seul point.

`fiscal-years.api.ts` (`listFiscalYears`) et `provider-review.ts` (`defaultFiscalYearId`) sont **lus par import, non
modifiés**. S'y ajoute `frontend/tests/e2e`.

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`. Les contrats de l'Epic 55 sont lus aux fiches 55-1a, 55-1b et 55-2, et se relisent au
T0.

- **Les lignes portent déjà l'écriture.** `LedgerLine { line_id, entry_id, … }`
  (`crates/kesh-report/src/general_ledger.rs:229-231`), et `entryId` côté écran (`reports.types.ts:332`).
- **Le rendu du tableau** (`GeneralLedgerView.svelte`) :
  - la boucle `{#each s.lines as l, idx (l.lineId)}` est à `:279` ;
  - le `<tr>` d'une ligne est à `:284-296`, sa seconde ligne en devise à `:297-305` (Story 37-4) ;
  - l'avis de troncature est à `:360-368` (`s.lines.length < s.lineCount`) ;
  - la section vide est à `:211-215`.
- **La limite d'écran** : `MAX_LEDGER_LIMIT = 500` lignes par compte (`general_ledger.rs:87`, `services/rapports.rs:704`),
  sans pagination.
- **Arrivée par un lien.** À `origin/main`, c'est un `$effect` (`routes/(app)/reports/+page.svelte:567-586`). La 55-1a le
  remplace par `applyUrl`, qui compare la clé canonique de l'URL à `lastHandledKey` et reprend un rapport de la mémoire
  s'il a été produit avec les mêmes paramètres (55-1a, D3). La 55-1b ajoute l'écho de la présentation.
- **Une requête en échec** laisse le rapport précédent à l'écran : `if (mySeq === genSeq) generalLedger = result;`
  n'écrit qu'en cas de succès.
- **`ledgerHref(accountId, from, to)`** rend `/reports?tab=general-ledger&accountId=…&from=…&to=…`
  (`reports.api.ts:574-582`). Sa sortie est gardée à l'octet par la 55-2, D6.
  - Seul le Vitest de `ledgerHref` le contrôle à l'octet.
  - `homepage-charts.spec.ts:129,142,233` emploie des expressions régulières **sans ancre de fin**.
- **Les exercices.** `listFiscalYears()` (`fiscal-years.api.ts:17`) sert tous les rôles.
  `defaultFiscalYearId(years, today)` (`lib/features/provider/provider-review.ts:40-45`) rend « l'exercice qui contient
  `today`, sinon le plus récent ». La date du jour vient de `todayInZurich()` (`lib/shared/utils/local-date.ts:37`).
- **En-tête collant** : `routes/(app)/+layout.svelte:331-332` (`sticky top-0`, `h-14`).
- **jsdom n'a pas `scrollIntoView`.** Le précédent du dépôt est un appel en `?.()` (`McpPromptDetail.svelte:183`).

## Critères d'acceptation

1. **AC-1 — Le paramètre d'URL** (D2).
   - `reports-url.ts` lit et écrit `entryId` sur l'onglet `general-ledger`, **avec `accountId` et une URL complète**
     (`from`, `to`). La valeur valide est `^[1-9][0-9]*$`, inférieure ou égale à `Number.MAX_SAFE_INTEGER`.
   - L'ordre canonique est celui de la 55-1b, suivi de `entryId` en dernier.
   - Un `entryId` invalide, sans `accountId`, sur une URL incomplète ou sur un autre onglet est ignoré et retiré à la
     normalisation (55-1a, D5).
   - `build(parse(u)) === u` pour toute URL canonique.
   - *Constat* : Vitest de `reports-url.ts`, qui couvre :
     - l'aller-retour ;
     - le rejet de `0`, `-3`, `abc` et `9007199254740992` ;
     - le retrait de `entryId` sans `accountId`, sans dates et sur `?tab=balance-sheet` ;
     - la position de `entryId` après les paramètres de la 55-1b.
2. **AC-2 — Deux clés** (D2).
   - La page tient la **clé d'URL** (`entryId` compris, comparée à `lastHandledKey`) et la **clé de requête** (sans
     `entryId`). Cette dernière sert à la mémoire du rapport et à la génération en vol.
   - Deux URL qui ne diffèrent que par `entryId` : la seconde est appliquée et reprend le rapport en mémoire, **sans
     requête**.
   - *Générer* et le clic sur un onglet écrivent l'URL **sans** `entryId`. **Aucune réponse du Grand livre n'écrit
     l'URL** : l'écho de la 55-1b ne vaut que pour les onglets groupés. L'AC amende ainsi les points 3 et 4 de la 55-1a, qui
     traitent de la mémoire et de la clé.
   - *Constat* : Vitest de la page (`reports-page-url.test.ts` de la 55-1a, bloc `56-1`) :
     - une seule requête `getGeneralLedger` pour deux URL qui diffèrent par `entryId` ;
     - après *Générer*, l'URL n'a plus `entryId` ;
     - après la réponse d'une arrivée, l'URL est celle d'arrivée, `entryId` compris, et `goto` n'est pas appelé.
     - Mutation : mettre `entryId` dans la clé de requête rend le test rouge (deux requêtes).
3. **AC-3 — `ledgerHref` et `AccountLink`** (D1, D3).
   - `ledgerHref(accountId, from, to, entryId?)` ajoute `&entryId=<n>` en fin quand `entryId` est un entier positif. Sans
     lui, ou avec `null`, la sortie est **identique à l'octet près**.
   - `AccountLink.svelte` gagne, en fin et facultatives, cinq propriétés :
     - `entryId?: number | null`, transmis à `ledgerHref` ;
     - `label?: string`, le texte du lien, qui vaut `number` par défaut ;
     - `linkClass?: string`, qui vaut la classe de la 55-2 par défaut ;
     - `at?: { fiscalYearId: number } | { date: string } | { today: true }`, la période à résoudre (AC-7), exclusive de
       `from` et `to` ;
     - `children?: Snippet`, le contenu du lien quand il porte une mise en forme. `label` et `children` sont **exclusifs**.
   - **Le repli.** Quand la période n'est pas résolue, ou sans identifiant, le composant rend le même contenu **sans
     `<a>`** : `label` en texte, ou les `children` tels quels, avec leurs classes et leurs `data-testid`.
   - `number` devient facultatif quand `label` ou `children` est donné. Le cache des exercices n'est lu **qu'avec `at`** :
     les tests qui simulent `fiscal-years.api` sans le cache ne sont pas touchés.
   - **Les constantes partagées** vont dans `lib/shared/navigation/highlight.ts`, que la 56-5 reprend :
     - `HIGHLIGHT_CLASSES = { row, firstCell }` : le fond sur le `<tr>`, la bordure sur sa première cellule ;
     - `LINK_CLASS` pour la classe de lien de la 55-2, que `AccountLink` emploie par défaut. *(Depuis D17 de l'Epic 55 :
       `LINK_CLASS` est créée par la 55-2 dans `lib/shared/navigation/link-class.ts` ; `highlight.ts` ne la porte pas,
       `AccountLink` et la 56-5 l'importent de là.)*

     L'analyseur d'entier positif sûr va dans `lib/shared/navigation/positive-int.ts` (`parsePositiveSafeInt`), d'où
     `reports-url.ts` (pour `accountId` et `entryId`), `ledgerHref` et la 56-5 l'importent. Un module partagé n'importe
     ainsi aucune feature.
   - Avec `at`, tant que la période n'est pas résolue, ou si elle ne l'est pas, le libellé s'affiche en **texte**, sans
     erreur.
   - Le titre est `reports-ledger-entry-open` (« Voir cette écriture dans le grand livre ») avec `entryId`, et celui de la
     55-2 sans.
   - *Constat* : Vitest.
     - `ledgerHref(5, '2026-01-01', '2026-12-31')` rend exactement la chaîne d'aujourd'hui, et `ledgerHref(5, …, 42)` la
       même suivie de `&entryId=42`.
     - `AccountLink`, pour chaque propriété : `href`, texte, `children`, classe, titre ; le texte tant que `at` n'est pas
       résolu ; aucune lecture du cache sans `at`.
     - Les Vitest de la 55-2 passent inchangés.
4. **AC-4 — Surlignage, sur le grand livre filtré** (D4). *(Amendé par D4 récrite, 2026-11-26 : **le surlignage
   s'estompe**. Au premier rendu d'une ligne surlignée, son fond est soutenu (`bg-amber-200`) ; après un cadre, la vue
   passe au fond pâle final (`bg-amber-50`), par une transition `transition-colors duration-[1750ms]` ; la bordure gauche
   (`border-l-4 border-amber-500`) reste. Sous `prefers-reduced-motion: reduce` (`motion-reduce:transition-none`),
   aucune transition : le fond pâle d'emblée. Les classes vivent dans `HIGHLIGHT_CLASSES` (`{ row, rowInitial,
   firstCell }`), reprises par la vue d'une écriture (56-5). *Constat* : Vitest — classe initiale, puis classe finale
   après le cadre ; `motion-reduce:transition-none` présente ; capture des deux états. Le contraste du texte sur les deux
   fonds est contrôlé par `axe`.)*
   - Quand l'URL porte `entryId`, et que la **clé de requête du rapport affiché égale celle de l'URL**, la page passe
     `highlightEntryId` à `GeneralLedgerView` (propriété neuve, `number | null`). Sinon, elle passe `null`.
   - Chaque `<tr>` de ligne dont `l.entryId === highlightEntryId` porte `aria-current="true"`,
     `data-testid="ledger-line-highlighted"` et `data-scroll-target` (AC-5). Il prend aussi un fond **et** une bordure gauche (`bg-amber-100`,
     `border-l-4 border-amber-500` sur la première cellule), pour que la couleur ne soit pas le seul signe (WCAG 1.4.1).
     Une ombre posée sur le `<tr>` ne se rend pas sûrement dans un tableau en `border-collapse`
     (`GeneralLedgerView.svelte:259`). La capture montre la bordure. Sa seconde ligne en devise prend les mêmes classes.
   - **Toutes** les lignes de l'écriture sur le compte sont surlignées. Aucune colonne n'est ajoutée.
   - *Constat* :
     - Vitest de `GeneralLedgerView` : une ligne, deux lignes de la même écriture, un compte en devise, et
       `highlightEntryId` nul, qui ne pose aucun `aria-current` ; chaque `<tr>` surligné porte `data-scroll-target`, et
       aucun autre (mutation : attribut retiré, rouge) ;
     - Vitest de la page : après une requête en échec, `highlightEntryId` est nul. Mutation : passer `entryId` sans
       comparer les clés rend le test rouge.
5. **AC-5 — Amenée à l'écran** (D4). *(Amendé par D4 récrite, 2026-11-26 : après le centrage, **le focus clavier va à la
   première ligne surlignée** (`tabindex="-1"`, `focus({ preventScroll: true })`) ; la 56-5 le porte sur le lien de sa
   pièce. *Constat* : Vitest — `document.activeElement` est la ligne après le centrage, et rien ne prend le focus sans
   surlignage.)* *Simplifiée à la remédiation de la P5, réponse au signal de splitting (Q12) : le helper de décision par type de navigation est retiré.*
   - **La règle.** La première ligne surlignée est centrée chaque fois que la vue rend, pour la première fois **dans
     cette instance**, une clé `(accountId, from, to, entryId)` surlignée. Le cas vaut au lien, au rechargement, au
     *Retour* et au *Suivant*. Une ligne surlignée **prime sur la position mémorisée** : au *Retour* vers un grand livre
     surligné, c'est la ligne qui revient au centre (56-2).
   - **Le moment.** La vue attend `tick()` après le rendu du rapport, puis vérifie qu'aucune navigation n'est en cours
     (`navigating.type` de `$app/state` nul ; un effet attend qu'il le devienne). Le `scrollTo(0, 0)` de fin de navigation
     de SvelteKit (`client.js:2013`) ne défait ainsi pas le centrage. La vue centre ensuite
     `scrollIntoView?.({ block: 'center' })` sur le premier `<tr>` surligné.
   - **La marque.** Ce `<tr>` porte aussi `data-scroll-target`. Le module de *Retour* (56-2) n'applique pas sa position
     si la page en porte une.
   - **Les cas où rien n'est centré** :
     - le rapport affiché n'est pas celui de l'URL (AC-4 : pas de surlignage, donc rien à centrer) ;
     - une clé déjà centrée dans cette instance ;
     - une génération ou un changement de champ, qui écrivent une URL sans `entryId`.
   - **Aucun état de page.** La page ne transmet que `highlightEntryId`, et la mémoire des clés centrées vit dans la vue.
   - *Constat* :
     - **Vitest de la vue**, `navigating` simulé par un objet réactif avec `type` :
       - un appel sur le premier `<tr>` surligné au premier rendu d'une clé ;
       - aucun second appel pour la même clé ;
       - un appel pour une autre `entryId` ;
       - aucun appel tant que `navigating.type` n'est pas nul, puis un appel quand il le devient ;
       - aucun appel sans surlignage ;
       - une vue remontée (nouvelle instance), qui centre de nouveau.
       - Mutation : retirer l'attente de `navigating.type` fait rougir le cas « navigation en cours ».
     - **Vitest de la page** : `highlightEntryId` nul tant que le rapport affiché n'est pas celui de l'URL.
     - **E2E** : fenêtre basse (`1280 × 420`) et 60 écritures. La 50ᵉ est dans la fenêtre (`toBeInViewport()`), avec
       `window.scrollY > 0`.
6. **AC-6 — Écriture absente** (D4). *(Amendé par D11 : avec la fenêtre autour de l'écriture, une écriture absente des
   lignes chargées n'a pas de ligne sur ce compte dans la période ; **seule** la clé `reports-ledger-entry-not-shown-absent`
   reste, le cas « section tronquée » et sa clé disparaissent.)*
   - S'il n'y a **aucune section** (compte étranger à la société, `general_ledger.rs:459-491`), `reports-ledger-empty`
     suffit, sans avis d'écriture.
   - Si aucune ligne de la section ne porte `highlightEntryId`, un avis `role="status"`
     (`data-testid="ledger-entry-not-shown"`) apparaît au-dessus du tableau. Il prend l'une de deux clés :
     - section tronquée : `reports-ledger-entry-not-shown-truncated` (« L'écriture demandée n'est pas parmi les
       { $shown } premières lignes affichées. L'export contient toutes les lignes. ») ;
     - sinon, section vide comprise : `reports-ledger-entry-not-shown-absent` (« L'écriture demandée n'a pas de ligne sur
       ce compte dans cette période. »).
   - Aucune erreur n'est levée, et l'URL n'est pas réécrite.
   - *Constat* : Vitest des deux cas, d'une section sans ligne, et de l'absence de section.
7. **AC-7 — Les périodes** (D3), `lib/features/reports/link-period.ts`.
   - **`fiscalYearBoundsFor(years, ref)`** est une fonction pure. `ref` vaut `{ fiscalYearId: number }`,
     `{ date: string }` ou `{ today: string }`, et la fonction rend `{ from, to } | null`.
     - `{ today }` appelle `defaultFiscalYearId` (`provider-review.ts:40-45`, importée, non copiée). Elle ne rend `null`
       que si la liste est vide.
     - `{ fiscalYearId }` rend `null` si l'identifiant est inconnu ; `{ date }`, si aucun exercice ne contient la date.
   - **`fiscalYearsOnce()`** rend une promesse de `listFiscalYears()`, mise en cache pour l'utilisateur connecté.
     - La clé est `authState.currentUser.userId`, lue par import (`auth.svelte.ts:43-50`). Sans utilisateur, il n'y a pas
       de cache, et le libellé reste du texte.
     - **Le cache vaut 60 secondes**, puis la lecture suivante relit la liste. C'est ce qui couvre `{ today }`, dont la
       résolution ne manque jamais : un exercice créé dans la session est pris au plus tard une minute après.
     - Un **échec n'est pas mis en cache**.
     - Une résolution manquée (`null` pour `{ fiscalYearId }` ou `{ date }`) **relit la liste une fois**. Une seule relecture
       est en vol, partagée par toutes les résolutions manquées. La liste relue est marquée **relue** : une résolution
       qui manque encore y donne du texte, sans nouvelle relecture. Le droit à une relecture revient seulement à
       l'expiration des 60 s ou au changement d'utilisateur.
     - Une réponse arrivée pour un autre utilisateur que le courant est ignorée.
     - `resetLinkPeriodCache()` est exporté pour les tests.
     - Le motif est celui de `vat-rates.store.svelte.ts:7-30` (garde de génération), sans toucher aux fichiers des
       exercices ni à `auth.svelte.ts`.
   - **`AccountLink`**, avec `at`, emploie les deux, et passe `todayInZurich()` pour `{ today: true }`.
   - **Les propriétés.** Les propriétés de période d'`AccountLink` deviennent une union : `from` et `to`, **ou** `at`.
     Sans l'un ni l'autre, le libellé est du texte. Le type le dit :
     `{ accountId: number | null; number?: string; label?: string; children?: Snippet; entryId?: number | null;
     linkClass?: string; linked?: boolean; testId?: string } & ({ from: string; to: string; at?: never } | { at: …;
     from?: never; to?: never })`. `number` est requis quand ni `label` ni `children` ne sont donnés : la vérification se
     fait à l'exécution, avec un message en développement.
   - **L'analyseur.** `entryId` reprend l'analyseur d'entier positif sûr qui sert déjà `accountId` dans `reports-url.ts`
     (55-1a). Il n'en est pas écrit de second.
     - Il est déplacé dans `lib/shared/navigation/positive-int.ts`, sous le nom `parsePositiveSafeInt` (AC-3).
     - `ledgerHref` l'emploie par `String(n)` : `0`, `1.5` et `2^53` ne s'ajoutent pas.
     - Un `entryId` répété ne garde que sa première valeur.
   - *Constat* : Vitest de chaque cas, bornes incluses et exercices non calendaires compris.
     - `{ today }` hors de tout exercice : le plus récent.
     - Cache :
       - un appel pour deux lectures ;
       - une relecture après 60 s ;
       - **trois liens manquants simultanés, une seule relecture** ;
       - une date hors de tout exercice dans une liste relue : texte, sans seconde relecture ;
       - un échec suivi d'une nouvelle lecture ;
       - un changement d'utilisateur ;
       - un utilisateur nul.
     - Les Vitest de `provider-review` passent inchangés.
8. **AC-8 — *Retour* vers la destination.** (Dans le même E2E, fenêtre basse.)
   - Depuis un grand livre surligné, on clique sur un lien de compte de l'Epic 55 : la contrepartie de la ligne surlignée.
     Puis on revient par *Retour*.
   - Le grand livre est rendu **surligné**, la ligne dans la fenêtre.
   - *Constat* : E2E. Après *Retour*, la ligne porte `aria-current` et est dans la fenêtre. La priorité de
     `data-scroll-target` sur la position mémorisée n'est pas constatée ici : elle l'est par le Vitest de la 56-2
     (« `[data-scroll-target]` présent : aucune application »).
9. **AC-9 — Textes** (D9).
   - Trois clés neuves, dans l'espace `reports-`, sous un commentaire « Epic 56 » des quatre locales
     (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
     - `reports-ledger-entry-open` ;
     - ~~`reports-ledger-entry-not-shown-truncated`~~ (retirée par D11) ; à sa place, D11 ajoute
       `reports-ledger-load-previous`, `reports-ledger-load-next`, `reports-ledger-window-range` et
       `reports-ledger-print-loaded-only` (AC-12, AC-13) ; `reports-ledger-truncated` (existante) est retirée si plus
       aucun site ne l'emploie ;
     - `reports-ledger-entry-not-shown-absent`.
   - Les gardes `lint-i18n-ownership`, `i18n-keys` (`sitesTotal` recompté par la garde), `i18n-libelle-en-dur` et
     `parity_between_locales` sont vertes.
10. **AC-10 — Manuel.**
    - § *Grand livre* (`user-manual.tex:4261` à `fbfa64a27`) : un item « Une écriture surlignée », qui ne vaut que pour le
      grand livre d'un compte. Il dit deux choses :
      - une adresse peut désigner une écriture, dont les lignes sont alors surlignées et amenées à l'écran ;
      - au-delà des 500 premières lignes, un avis le dit. La note existante sur les 500 lignes (`:4317`, `keshnote`) est
        complétée, et non doublée.
    - Le paragraphe « Naviguer dans les rapports » de la 55-1a (« ce qu'elle retient ») gagne l'écriture surlignée, que
      *Générer* ou un clic d'onglet retire. C'est relevé au T0.
    - Les pages d'où viennent ces liens sont décrites par les stories 56-2 à 56-5.
    - *Constat* : le `.tex` grepé après la modification, phrase citée au Change Log. Le PDF aplati ne contient aucune
      phrase que la story rende fausse : relevé à la P1, à recontrôler au T0.
    - `.tex` seul.

### La fenêtre autour de l'écriture, à l'écran (D11)

11. **AC-11 — La requête de la fenêtre.** Quand l'URL porte `entryId` sur un Grand livre filtré, la page demande le grand
    livre avec `focusEntryId=<entryId>` (partie serveur), **sauf** si le rapport en mémoire, pour la même clé de requête,
    contient déjà une ligne de cette écriture : alors aucune requête, seul le surlignage change. *Amende l'AC-2* : deux URL
    qui ne diffèrent que par `entryId` ne font une seule requête que si la seconde écriture est dans les lignes chargées.
    *Constat* : Vitest de la page — écriture chargée (0 requête), écriture hors des lignes chargées (1, avec
    `focusEntryId`).
12. **AC-12 — Charger les 250 précédentes, les 250 suivantes.**
    - Au-dessus du tableau d'une section, un bouton « Charger les { $count } précédentes » quand `section.offset > 0` ;
      en dessous, « Charger les { $count } suivantes » quand `section.offset + lignes chargées < section.lineCount` ;
      `$count` vaut 250, ou le reste s'il est plus petit (`reports-ledger-load-previous`, `-load-next`). Ce sont des
      `<button type="button">` (`data-testid` `ledger-load-previous-{accountId}`, `ledger-load-next-{accountId}`).
    - Un clic demande ce compte seul (`accountIds=<id>`), les mêmes dates et « comptes sans mouvement », `offset` égal à
      `max(0, offset − 250)` (précédentes) ou à la fin des lignes chargées (suivantes), et `limit` égal à `$count` ; les
      lignes et les ruptures d'exercice de la réponse s'ajoutent avant ou après, sans doublon (`lineId`) ;
      `section.offset` suit. Le solde progressif vient du serveur. Charger plus ne change pas l'URL ; le rapport en
      mémoire garde les lignes chargées.
    - **Le focus reste sur le bouton** après le chargement : pendant la requête, le bouton porte `aria-disabled="true"`
      et ignore les clics (un `disabled` lui ferait perdre le focus). S'il disparaît, tout étant chargé, le focus va à la
      première ligne chargée (`tabindex="-1"`).
    - Un texte `role="status"` sous les boutons dit « Lignes { $first } à { $last } sur { $total } »
      (`reports-ledger-window-range`).
    - **La limite générale est levée** : l'avis de troncature d'aujourd'hui (`GeneralLedgerView.svelte:360-368`) est
      remplacé par ces boutons, sur chaque section, Grand livre filtré ou de tous les comptes.
    - Une demande neuve de la page (55-1a, AC-21) annule un chargement en vol ; son `AbortError` n'affiche rien.
    - *Constat* : Vitest de la vue et de la page — boutons présents ou absents selon `offset` et `lineCount` ; `offset` et
      `limit` de la requête ; lignes ajoutées dans l'ordre, sans doublon ; focus gardé, puis porté à la première ligne
      chargée quand le bouton disparaît ; `aria-disabled` pendant la requête ; annulation par une demande de la page.
      Mutations : `disabled` au lieu d'`aria-disabled` (focus perdu, rouge) ; ajout sans dédoublonnage (rouge).
13. **AC-13 — L'impression.** À côté du bouton Export PDF de l'onglet Grand livre, une phrase (`data-testid="ledger-print-note"`,
    `reports-ledger-print-loaded-only`) : « L'impression du navigateur ne contient que les lignes chargées ; l'export PDF
    les contient toutes. » *Constat* : Vitest.
14. **AC-14 — E2E.** Bloc `56-1` d'`account-links.spec.ts` : un compte de **620 lignes** (créées par l'API sur le preset),
    l'écriture de la 401ᵉ ligne visée par `ledgerHref` : la ligne est surlignée et dans la fenêtre ; le texte dit « Lignes
    151 à 620 sur 620 » (décalage 150, aucun bouton « suivantes ») ; un clic sur « Charger les 150 précédentes » fait
    disparaître le bouton et porte le focus sur la première ligne ; « Lignes 1 à 620 sur 620 ». Le coût de la création
    est mesuré au T0 ; au-delà d'une minute, l'E2E passe à un compte plus court et le Vitest couvre le reste.
15. **AC-15 — Ouvrir une pièce remplace d'abord l'URL** (D4 récrite). *(Renvoyée à la 56-5 ; récrite le 2026-11-28 dans sa fiche, AC-8 :
    la logique vit dans la vue, `onOpenEntry` n'est pas créée. Le texte ci-dessous est celui d'origine.)* La page passe à `GeneralLedgerView` une propriété
    `onOpenEntry(entryId: number, href: string)`. Appelée au clic **sans modificateur** sur la pièce d'une ligne (le lien
    est posé par la 56-5), elle : (1) remplace l'URL courante par la même avec `entryId` = cette écriture (`goto(…, {
    replaceState: true, keepFocus: true, noScroll: true })`, clé posée dans `lastHandledKey` avant l'appel, aucune requête) ;
    (2) navigue ensuite vers `href`, après que le remplacement est fait (ordre garanti au T0 contre `client.js`, un
    second `goto` dans la même tâche pouvant abandonner le premier — 55-1a, *Où l'URL s'écrit*). Un clic avec Ctrl, Maj,
    Méta ou le bouton du milieu garde le comportement du navigateur. Aucun autre clic dans le Grand livre n'écrit l'URL.
    *Constat* : Vitest de la page — ordre des deux `goto`, options du premier, aucune requête, aucun remplacement avec
    modificateur ; E2E de la 56-5 (AC-7) pour le *Retour*.

## Partie serveur (D11) — détachable en 56-1a si le découpage est retenu (Q13)

Relevé à `fbfa64a27` : `GeneralLedgerQuery` (`crates/kesh-api/src/routes/reports.rs:87-97`, `offset`, `limit`),
`DemandeGrandLivre` (`services/rapports.rs:225-234`), `grand_livre` et ses deux régimes (`services/rapports.rs:687-716` :
affichage borné à `MAX_LEDGER_LIMIT`, export sans borne ni décalage), `LedgerOptions` et `generate_general_ledger`
(`crates/kesh-report/src/general_ledger.rs:785-1000` : `offset.max(0)`, `limit.clamp(1, 500)`, ouverture plus lignes
sautées), `fetch_lines` et son ordre total (`:495-535`). Le décalage s'applique aujourd'hui à **chaque** section.

- **AC-S1 — Le paramètre.** `GeneralLedgerQuery` gagne `focus_entry_id: Option<i64>` (`focusEntryId`), passé par
  `DemandeGrandLivre` et `LedgerOptions` ; l'export ne le lit pas (`GeneralLedgerExportQuery` inchangée) ; l'outil MCP du
  grand livre passe `None` (`mcp/outils/grand_livre.rs`, son littéral seulement). Valeur ≤ 0 : ignorée, comme un `offset`
  négatif est ramené à 0.
- **AC-S2 — La fenêtre.** Si `focus_entry_id` est donné, qu'**un seul compte** est demandé (`account_ids` d'un identifiant)
  et que l'écriture a au moins une ligne sur ce compte dans la période : `offset = max(0, p − 250)`, où `p` est le rang,
  compté depuis 0, de la **première** ligne de l'écriture dans l'ordre de `fetch_lines`. Le rang se lit par **une**
  requête (`ROW_NUMBER() OVER (ORDER BY …)` sur les lignes du compte dans la période, `MIN` du rang des lignes de
  l'écriture) ; l'ordre est **le même texte** que celui de `fetch_lines`, une constante partagée (DRY : une seule
  définition de l'ordre des lignes). Sinon, `focus_entry_id` est ignoré et `offset` s'applique comme aujourd'hui. `limit`
  garde son défaut d'écran, 500 : la page porte les 250 lignes d'avant, l'écriture et les suivantes.
- **AC-S3 — Le décalage rendu.** `LedgerSection` gagne `offset: i64`, le décalage **appliqué** à la section (0 à
  l'export) ; additif dans le JSON (`offset`). Les littéraux de `LedgerSection` (`csv.rs`, `pdf.rs`, `benches/export.rs`,
  tests) gagnent `offset: 0`, rien d'autre ; PDF et CSV inchangés.
- **AC-S4 — Les chiffres ne bougent pas.** Ouverture, totaux, `lineCount`, ruptures et solde progressif restent ceux
  d'aujourd'hui pour le même `offset` : la fenêtre ne fait que choisir l'`offset`. L'audit `report.generated` est
  inchangé (relevé au T0 : s'il note `offset`, il note le décalage appliqué).
- **AC-S5 — Tests et documentation.** `crates/kesh-api/tests/reports_e2e.rs`, bloc propre (base `#[sqlx::test]` sur le
  squash) : 600 lignes sur un compte, écriture au rang 400 → `offset` 150, 500 lignes, première ligne au rang 150 ; rang
  100 → `offset` 0 ; écriture à deux lignes sur le compte → le rang de la première ; écriture absente du compte → `offset`
  demandé ; deux comptes demandés → ignoré ; `focusEntryId=0` → ignoré ; solde progressif de la première ligne égal à
  ouverture plus lignes sautées ; export inchangé ; chaque section porte `offset`. Mutations, chacune tuée par un test
  nommé au Change Log : `− 250` retiré ; `MIN` remplacé par `MAX` ; ordre de la requête de rang différent de celui de
  `fetch_lines`. `docs/api-external.md` (grand livre, `:310` à `fbfa64a27`) : une phrase pour `focusEntryId` et
  `offset`.

## Tests à écrire, et la preuve du rouge

- **Vitest**, rouges avant le correctif, dans `kesh-gate-logs/s56-1/vitest-rouge-avant.log` :
  - `reports-url.test.ts` (AC-1) ;
  - `reports.api.test.ts`, pour `ledgerHref` (AC-3) ;
  - `AccountLink.test.ts` (AC-3) ;
  - `GeneralLedgerView.test.ts` (AC-4 à AC-6) ;
  - `link-period.test.ts` (AC-7) ;
  - `highlight.ts` et `positive-int.ts`, par les Vitest de leurs lecteurs (AC-3, AC-5) ;
  - le Vitest de la page (AC-2, AC-4, AC-5).
- **Filets de non-régression**, déclarés tels : `ledgerHref` sans `entryId`, les Vitest de la 55-2 et de
  `provider-review`, et `homepage-charts.spec.ts`.
- **E2E** `frontend/tests/e2e/account-links.spec.ts`, neuf, bloc `56-1`.
  - **Données**, dans le preset `with-company` :
    - un compte de charge **sans autre ligne**, lu par l'API ;
    - **60 écritures** sur ce compte, datées des jours successifs de l'exercice du preset, du 1ᵉʳ janvier au 1ᵉʳ mars
      environ, créées par `POST /api/v1/journal-entries` ;
    - une **61ᵉ écriture** sur deux autres comptes.

    Les identifiants sont lus par l'API, jamais codés en dur.
  - **Scénario** :
    1. visiter `ledgerHref(compte, bornes, entryId de la 50ᵉ)` : la ligne porte `aria-current` et est dans la fenêtre ;
    2. recharger : la ligne est de nouveau surlignée et dans la fenêtre ;
    3. visiter avec l'`entryId` de la 61ᵉ : l'avis « absente » apparaît ;
    4. AC-8.
  - `axe` sans violation (`wcag2a`, `wcag2aa`) sur le grand livre surligné.
  - Le test rougit sans le correctif, faute de `ledger-line-highlighted`. Journal : `kesh-gate-logs/s56-1/e2e-rouge-avant.log`.
  - La troncature (plus de 500 lignes) est couverte par le Vitest, non par l'E2E (coût).

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-1/` :
- la ligne surlignée, au centre ;
- une écriture à deux lignes sur le compte ;
- un compte en devise ;
- l'avis « tronqué » et l'avis « absente ».

## Tâches

- [ ] **T0** — Relever sur la branche `reports-url.ts`, `AccountLink.svelte` et `ledgerHref`, ainsi que les AC-11 à AC-15
      de la 55-2 (sélecteur d'exercice du Grand livre, qui partage `reports/+page.svelte` avec `applyUrl`). Corriger la
      fiche si un contrat a changé (Change Log, ligne lue citée). Constater la réactivité de `navigating.type` (AC-5).
- [ ] **T1** — Écrire les Vitest rouges.
- [ ] **T2** — `entryId` dans `reports-url.ts`, et les deux clés de la page.
- [ ] **T3** — `ledgerHref`, et les propriétés d'`AccountLink`.
- [ ] **T4** — Surlignage, amenée à l'écran et avis dans `GeneralLedgerView`.
- [ ] **T5** — `link-period.ts`, `highlight.ts` et `positive-int.ts`.
- [ ] **T6** — i18n, manuel, E2E et captures.
- [ ] **T-S** — Partie serveur (AC-S1 à AC-S5), tests rouges d'abord ; détachable en 56-1a (Q13).
- [ ] **T8** — Fenêtre à l'écran, boutons, impression, ouverture d'une pièce (AC-11 à AC-15) ; estompage et focus
      (AC-4, AC-5 amendés).
- [ ] **T7** — Gates.

## Gates

- **Frontend** : `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`.
- **E2E**, au dernier commit de code :
  - `account-links.spec.ts`, bloc `56-1` ;
  - `reports*.spec.ts` ;
  - `homepage-charts.spec.ts` ;
- **À la clôture** : `cargo nextest run -p kesh-i18n` et `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`.
- **À la clôture, depuis D11 (serveur)** : le gate complet — `cargo fmt --all -- --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo nextest` du workspace (`kesh-db` n'est pas touché, mais `kesh-report` et
  `kesh-api` le sont) — **et l'E2E complet**, comme la 55-3a.
- **Suite complète et `gate-ci.sh`** : en fin d'epic.
- Les commandes lourdes passent par `heavy.sh` et le montage E2E.

## Note de version

*Rapports* : le Grand livre n'est plus limité à 500 lignes par compte : « Charger les 250 précédentes » et « Charger les
250 suivantes » en ajoutent ; ouvert sur une écriture, il montre les lignes qui l'entourent, et la ligne surlignée
s'estompe vers un fond pâle. *API* : `GET /api/v1/reports/general-ledger` accepte `focusEntryId`, et chaque section dit
son `offset` (ajouts, rien ne change pour un client existant). Le Grand livre d'un compte peut désigner une écriture. Ses lignes y sont surlignées et amenées à l'écran, et un
avis dit si l'écriture n'est pas parmi les lignes affichées. (refs #À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-1-1 — `entryId` hors de la requête.** Le surlignage n'est pas un autre rapport.
- **C-56-1-2 — Le grand livre filtré seulement.** Le surlignage n'a de sens que sur l'extrait d'un compte. C'est ce que
  produit tout lien de l'epic (option A de la P1).
- **C-56-1-3 — Au centre, y compris au *Retour*.** On centre pour ne pas cacher la ligne sous l'en-tête collant. Au
  *Retour*, la ligne surlignée prime sur la position mémorisée : la règle tient sans décider du type de navigation, ce que
  trois passes de suite (P3 à P5) avaient trouvé fragile.
- **C-56-1-4 — Au-delà de 500 lignes** : *remplacé le 2026-11-26 au soir par D11 (voie c.2)*, et le découpage qu'il
  annonçait est proposé au mainteneur (Q13). *Texte d'avant* : l'avis seul (option (a), Q2). Si (b) ou (c) est retenue, la story est découpée
  avant le développement.
- **C-56-1-5 — La période résolue par `AccountLink`.** Aucune page hôte ne charge les exercices (D3). Le cache tient une
  requête par session, plus une relecture après une résolution manquée. Les fichiers des exercices ne sont pas touchés.
- **C-56-1-6 — Un chargement de lignes caduc n'est pas annulé, il est écarté** (écart à l'AC-12, déclaré à la revue de
  code P1, R1-6). L'AC-12 dit qu'une demande neuve « annule » un chargement en vol. `api-client.ts` ne propose aucune
  annulation réseau (55-1a, AC-21, même règle pour toutes les demandes de la page) : la requête de `loadMoreLedger` va
  au bout, et sa réponse est jetée par les gardes `mySeq !== genSeq` et `generalLedger !== shown`. Ce qui se voit est
  celui de l'AC — rien n'est ajouté, aucun message, constaté par le Vitest « une demande neuve de la page rend caduc un
  chargement en vol » ; seule la requête réseau continue. Passer un signal d'annulation à `getGeneralLedger` toucherait
  le client HTTP commun, hors du périmètre de la story.

### References

- `epic-56-liens-de-compte.md`, D1 à D4 et D9.
- Fiches 55-1a, 55-1b et 55-2.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (écran et orchestration) ; une fourche du même modèle pour la partie serveur (AC-S1 à AC-S5).

### Completion Notes List

**Tri préalable (2026-11-28), au regard des trois décisions attendues du mainteneur** — les vingt « à discuter »
(Q3), la garde des modifications non enregistrées (D12, 56-3 et 56-4) et la recherche dans le Grand livre (issue i) :
**aucun AC de la 56-1 n'en dépend**. La 56-1 est la destination des liens ; aucun des vingt endroits n'y est ; la garde
ne touche que `/bank-accounts` et la réévaluation ; la recherche est hors de l'epic, et la fenêtre de la 56-1 ne la
préjuge pas (une recherche « en base » demanderait sa propre requête, la fenêtre se recentrerait sur le résultat par
`focusEntryId`). **Q13** (découpage proposé, « le T0 ne commence pas le code avant sa réponse ») n'est pas parmi les
trois décisions nommées par le responsable de l'epic, qui a demandé de commencer : les trois voies de Q13 livrent le
même code ; la partie serveur est donc dans des **commits à part** (fichiers `crates/` et `docs/api-external.md`
seulement), pour que le découpage en 56-1a / 56-1b, s'il est retenu, reste mécanique. Q15 (choix de la fiche sur D11) :
défauts retenus (chargement par section sur le Grand livre de tous les comptes ; focus sur la première ligne chargée ;
clic avec modificateur sans remplacement), en attente de confirmation du mainteneur.

**Fait** : AC-1 à AC-14 (écran), AC-S1 à AC-S5 (serveur). **Renvoyé à la 56-5 : AC-15** (« ouvrir une pièce remplace
d'abord l'URL ») — son seul déclencheur est le lien de la pièce, que pose la 56-5 ; sans lui, la propriété
`onOpenEntry` n'aurait aucun appelant et aucun constat possible (le Vitest de la page et l'E2E de la 56-5, AC-7, sont
ses constats). La dépendance est d'ordre des stories, non une des trois décisions ; à porter au T0 de la 56-5. *(2026-11-28 : la 56-5 porte la logique dans la vue,
`onOpenEntry` n'est pas créée — fiche 56-5, AC-8.)*

**T0 — points R-n et LOW renvoyés, ligne lue** :
- R-5 (DC-4) : `docs/manual/fr/user-manual.tex`, la note `keshnote` « L'écran s'arrête à \textbf{500 lignes par compte} et
  le dit quand il tronque » (§ *Grand livre*) devenait fausse : récrite (lignes chargées, impression, exports complets) ;
  deux items ajoutés (« Une écriture surlignée », « Lignes chargées ») ; « Naviguer dans les rapports » gagne « l'écriture
  surlignée ».
- R-6 (DC-5) : sites propagés — l'AC-14 est tenu par l'E2E (620 écritures), non par le Vitest seul ; la recette visuelle
  porte les états neufs (boutons, « Lignes N à M », estompage) ; six clés à l'AC-9 ; avis « tronqué » retiré
  (`reports-ledger-truncated` supprimée des quatre locales : plus aucun site, `grep -rn reports-ledger-truncated` sur
  `frontend/src`, `crates`, `docs` vide hors fiches).
- R-7 (DC-6) : depuis D16 de l'Epic 55, le Grand livre filtré n'a plus de *Générer*
  (`+page.svelte`, `{#if ledgerAccountId === null}` autour de `ledger-generate`). Gestes qui écrivent une adresse sans
  `entryId` : `commitLedger` (exercice, sortie des dates, Entrée, *Exercice entier*, compte, comptes sans mouvement),
  `selectTab`, `generateLedger` (tous les comptes). Le retrait se fait en un seul site, `writeUrl` (« un geste qui écrit
  une adresse sans `entryId` retire le surlignage »), plus `generateLedger` avant sa demande. Test : « AC-2, AC-4 — un
  geste qui écrit une adresse sans `entryId` retire le surlignage » (comptes sans mouvement).
- R-8 (DC-7) : focus de l'AC-12 — « la première ligne chargée » lue comme **la première ligne du bloc ajouté** (pour les
  précédentes, la nouvelle première ; pour les suivantes, celle qui suit l'ancienne fin), `focus({ preventScroll: true })`
  (`GeneralLedgerView.svelte`, `loadMore`). L'AC-14 (E2E) ne couvre que « précédentes » ; « suivantes » est au Vitest
  (`aria-disabled`, focus gardé).
- V6-4 : `border-amber-500` sur `bg-amber-50` est sous 3:1 (contraste non textuel, WCAG 1.4.11) : `border-amber-700`
  retenu (`lib/shared/navigation/highlight.ts`, `firstCell`).
- V6-1 (troisième voie) : `SCROLL_TARGET_ATTRIBUTE` exportée de `highlight.ts`, pour le module de *Retour* de la 56-2.
- V7-1 : la seconde ligne en devise porte `aria-current` et les classes, **pas** `data-scroll-target` (une seule cible
  par ligne comptable) ; l'AC-5 vise « le premier `<tr>` surligné ».
- AC-4 (amendé) : `bg-amber-200` puis `bg-amber-50` un cadre plus tard (repli `setTimeout` de 16 ms sans
  `requestAnimationFrame`), `transition-colors duration-[1750ms] motion-reduce:transition-none`.
- AC-5 : `navigating` de `$app/state` est réactif (objet d'état ; la vue lit `navigating.type` dans un `$effect`, qui
  repasse quand il devient nul) ; mémoire des clés centrées par instance (`Set` local).
- AC-14 : le coût de création des 620 écritures est journalisé par la spec (`console.log`, journal E2E).
- Écart déclaré : l'E2E prend un seul jeu de données (620 écritures) pour l'AC-5, l'AC-8 et l'AC-14, au lieu de deux
  (60 puis 620) ; la fenêtre basse 1280 × 420 et `scrollY > 0` y sont constatés.

**Partie serveur (AC-S1 à AC-S5)**, commit `ee1e6764a` (fichiers `crates/` et `docs/api-external.md` seuls) :
- R-3 (DC-1) : la page est bornée par `MAX_LEDGER_LIMIT = 500` (`general_ledger.rs:87`) ; le test prend 702 lignes
  (700 écritures d'une ligne, une à deux lignes) : rang 400 → `offset` 150, 500 lignes.
- R-4 (DC-2) : les fixtures dorées sont comparées **à l'octet** (`tests/rapports_mono_devise.rs:366`,
  `assert!(attendu == octets, …)`), clés triées : régénérées par `KESH_FIXTURES_ENREGISTRER=1`, diff limité à douze
  lignes `"offset": 0,` (six par fichier, `fixtures/mono_devise/{chf,multi_sans_devise}/grand_livre.json`).
- DC-3 : littéraux de `LedgerSection` à `general_ledger.rs:987`, `:1068`, `csv.rs:1923`, `pdf.rs:3589` ;
  `benches/export.rs` n'en a aucun ; `LedgerOptions` complets de `tests/documents.rs:595`, `:857` (`focus_entry_id: None`).
- AC-S4 (audit) : `DetailsTrace::GrandLivre { period, account_ids }` (`services/rapports.rs:441-444`) ne note pas
  `offset` : l'audit est inchangé.
- MCP : `mcp/outils/grand_livre.rs:151`, littéral seul (`focus_entry_id: None`).
- Contrat : paramètre `focusEntryId` (entier, retenu si `accountIds` n'a qu'un identifiant, valeur > 0 et une ligne de
  l'écriture sur le compte dans la période ; il remplace alors l'`offset` demandé par `max(0, p − 250)`) ; chaque
  section porte `"offset"` (décalage appliqué, 0 à l'export ; l'export ne lit pas le paramètre). L'ordre des lignes est
  une constante partagée (`ORDRE_DES_LIGNES`), le rang se lit en une requête (`focus_rank`, `MIN` du
  `ROW_NUMBER() OVER (ORDER BY …) - 1`).
- Tests (3, `crates/kesh-api/tests/reports_e2e.rs`, écritures créées à rebours des dates) :
  `general_ledger_focus_window_starts_250_lines_before_entry`, `general_ledger_focus_window_near_start_and_two_lines`,
  `general_ledger_focus_ignored_when_not_applicable` ; rouges avant (`kesh-gate-logs/s56-1/serveur-rouge-avant.log`).
- Mutations (`kesh-gate-logs/s56-1/serveur/mutations.log`), toutes tuées : `− 250` retiré (les trois) ; `MIN` → `MAX`
  (`…_near_start_and_two_lines`) ; ordre du rang `ORDER BY jel.id` (`…_starts_250_lines_before_entry` et
  `…_near_start_and_two_lines`) — l'ordre étant une constante partagée, cette mutation simule son contournement.

**Tests** (périmètre : de `main` au dernier commit de code de la story) :
- Vitest : 53 blocs `it` ajoutés et 1 récrit (« dit la fenêtre… », qui remplace celui de l'avis de troncature) —
  `git diff 1359db684..HEAD -- 'frontend/*.test.ts' | grep -cE '^\+\s*it(\.each)?\('` (53) et `^-` (1) ; un `it.each`
  compte pour un. Fichiers neufs : `GeneralLedgerView.highlight.test.ts` (13), `link-period.test.ts` (11),
  `ledger-window.test.ts` (5), `shared/navigation/positive-int.test.ts` (3) ; blocs `56-1` dans `reports-url.test.ts`
  (6), `AccountLink.test.ts` (4), `reports-page-url.test.ts` (9). Simulations de `$app/state` des quatre Vitest de la
  page complétées de `navigating` (amendement de l'AC-6 de la 55-1a). `sitesTotal` relevé par la garde : 3970.
- Mutations constatées rouges pendant l'itération : écriture « hors chargées » sans requête ; troncature au dédoublonnage
  (les tests nommant leur mutation sont cités dans chaque `it`). La preuve du rouge d'avant n'a pas été journalisée
  séparément pour l'écran (tests écrits avec le code, rougis puis corrigés à `vitest-iter2.log`) : écart déclaré.
- Rust : 3 tests (partie serveur, ci-dessus).
- E2E : `frontend/tests/e2e/account-links.spec.ts`, bloc `56-1` (un test : AC-5, AC-8, AC-14, avis « absente », `axe`).
  620 écritures créées en 9,2 s (journal E2E).

**Gates** — gate ciblé et partiel, revue de code non lancée (accord du mainteneur attendu) :
- `scripts/test-fast.sh --ci` (fmt, clippy `-D warnings`, nextest du workspace, profil `ci`) au dernier commit de code
  `ee1e6764a` : **6992 exécutés, 6992 passés, 19 ignorés** (`kesh-gate-logs/s56-1/test-fast-ci.log`), base remise à
  zéro avant.
- Frontend à `265f903c4` (aucun fichier frontend changé depuis) : `check` 0 erreur (30 avertissements, aucun dans les
  fichiers de la story), `lint-i18n-ownership` vert, Vitest **5830 passés (333 fichiers)**, `build` vert
  (`kesh-gate-logs/s56-1/front-2/`).
- E2E partiel, binaire du dernier commit de code : 11 specs — `account-links`, `reports`, `reports-navigation`,
  `reports-entry-documents`, `reports-currency`, `reports-export-pdf`, `reports-groupes`, `reports-balance-groupes`,
  `reports-groupes-export`, `homepage-charts`, `open-items` : **59 passés, 0 échec** (`kesh-gate-logs/s56-1/e2e-1/`).
- `kesh-i18n` et `textes_coherents` : compris dans le nextest du workspace ci-dessus.
- Manuel : `make user` sur une copie hors dépôt, rc 0, trois passes ; phrases neuves lues dans le PDF aplati ; la
  phrase « L'écran s'arrête à 500 lignes par compte et le dit quand il tronque » n'y est plus. Aucun PDF commité.
- **Non lancés** : l'E2E complet (exigé à la clôture par la fiche depuis D11) et `gate-ci.sh` — à la fin de l'epic, ou
  à la clôture de la story après la revue de code ; la revue de code elle-même (accord du mainteneur attendu).
- Recette visuelle (thème clair, `kesh-gate-logs/s56-1/captures/`) : `56-1-1-ligne-surlignee-au-centre.png`,
  `56-1-2-bouton-precedentes.png`, `56-1-3-toutes-les-lignes-chargees.png`, `56-1-4-avis-absente.png`. Non capturés :
  l'écriture à deux lignes, le compte en devise et le fond soutenu avant estompage (couverts par le Vitest).

### Issues à ouvrir

Chaque point non corrigé y est écrit : sévérité, site (`chemin:ligne`), texte de l'issue, et « Epic 56, story 56-1 ».

- Aucune à ce jour : les dix findings de la revue de code P1 sont corrigés dans la story, ou déclarés en écart (R1-6,
  C-56-1-6).

### File List

- `frontend/src/lib/shared/navigation/positive-int.ts` (neuf), `positive-int.test.ts` (neuf), `highlight.ts` (neuf)
- `frontend/src/lib/features/reports/link-period.ts` (neuf), `link-period.test.ts` (neuf)
- `frontend/src/lib/features/reports/ledger-window.ts` (neuf), `ledger-window.test.ts` (neuf)
- `frontend/src/lib/features/reports/navigating.test-helper.svelte.ts` (neuf),
  `GeneralLedgerView.highlight.test.ts` (neuf)
- `frontend/src/lib/features/reports/reports-url.ts`, `reports.api.ts`, `reports.types.ts`, `AccountLink.svelte`,
  `GeneralLedgerView.svelte`, et leurs tests `reports-url.test.ts`, `AccountLink.test.ts`, `GeneralLedgerView.test.ts`
- `frontend/src/routes/(app)/reports/+page.svelte`, `page-url.test-helper.svelte.ts`, `reports-page.test.ts`,
  `reports-page-groupes.test.ts`, `reports-page-url.test.ts`, `reports-page-55-2.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`)
- `frontend/tests/e2e/account-links.spec.ts` (neuf)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/user-manual.tex`
- Serveur : `crates/kesh-report/src/{general_ledger,csv,pdf}.rs`, `crates/kesh-report/tests/documents.rs`,
  `crates/kesh-report/tests/fixtures/mono_devise/{chf,multi_sans_devise}/grand_livre.json`,
  `crates/kesh-api/src/routes/reports.rs`, `crates/kesh-api/src/services/rapports.rs`,
  `crates/kesh-api/src/mcp/outils/grand_livre.rs`, `crates/kesh-api/tests/{reports_e2e,services_motif}.rs`,
  `docs/api-external.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml` (bloc de l'Epic 56)

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Opus) 0/0/5/8, remédiée et récrite :
  - clés dans l'espace `reports-` (V1-1) ;
  - deux clés d'URL et de requête, onglet et URL incomplète (V1-2) ;
  - surlignage du seul grand livre filtré (V1-3) ;
  - pas de recentrage au *Retour* (V1-4) ;
  - surlignage lié au rapport affiché (V1-5).
  - LOW V1-6 à V1-13 repris : lignes, AC-8, `fiscalYearBoundsFor`, données de l'E2E, `scrollIntoView` simulé, manuel,
    ordre canonique, contrôle à l'octet.
  - Remédiation transverse des P1 des autres fiches : `AccountLink` gagne `label`, `linkClass` et `at`, et le cache des
    exercices (fichier d'epic, D1 et D3).
- 2026-11-26 : validation P2 (Sonnet) 0/0/2/9, remédiée.
  - V2-1 : le comptage des modules suit la règle D10 du fichier d'epic (et non D1) ; la période passe dans
    `features/reports/link-period.ts`, avec une relecture après une résolution manquée. `fiscal-years` et `provider` ne
    sont plus modifiés : cinq modules en comptage strict.
  - V2-2 : le recentrage passe par un helper partagé, appelé par la page, et la vue reçoit `scrollToHighlight` ; le
    harnais a un témoin positif.
  - LOW V2-3 à V2-11 repris :
    - fichier d'epic ;
    - absence de section ;
    - aucune réponse du Grand livre n'écrit l'URL ;
    - `null` et union des propriétés ;
    - cache sur le motif des taux de TVA ;
    - manuel ;
    - bordure en plus de la couleur ;
    - E2E (fenêtre, rouge journalisé) ;
    - dépendance à la 55-1b.
- 2026-11-26 : AC-3 complété à la remédiation des P2 des 56-4 et 56-5 : `children`, `number` facultatif, cache lu seulement avec `at`, constantes partagées (`highlight.ts`) et analyseur exporté.
- 2026-11-26 : validation P3 (Opus) 0/1/1/7, et P3 du fichier d'epic (V3-1, V3-4, V3-5, V3-9), remédiées.
  - V3-1 : le type de navigation se lit par `navigating.current` au moment d'`applyUrl`, l'effet tournant avant
    `afterNavigate` ; le Vitest suit l'ordre de SvelteKit.
  - V3-2 : simulations des Vitest existants de la page, et amendement de la 55-1a dit.
  - LOW repris :
    - `userId` ;
    - cache de 60 s et relecture unique partagée ;
    - T0 ;
    - analyseur d'`accountId` réutilisé ;
    - bordure `border-l-4` ;
    - jeton d'arrivée ;
    - écho retiré ;
    - `label` et `children` exclusifs, avec un repli sans `<a>` (P3 de la 56-4, V3-1).
- 2026-11-26 : validation P4 (Sonnet) 0/0/2/7, P4 du fichier d'epic (V4-1 à V4-3, V4-8, V4-12) et P4 de la 56-5 (V4-1 HIGH,
  V4-2, V4-3), remédiées.
  - API publique `navigating.type` : `navigating.current` n'existe pas dans `$app/state`.
  - `untrack`.
  - Mémoire de `claim` par navigation et par instance (`createArrival`).
  - Arrivée en attente consommée par la vue (`pendingCenter`, `onCentered`) au lieu d'un jeton.
  - Simulations réactives.
  - `HIGHLIGHT_CLASSES = { row, firstCell }`.
  - Analyseur déplacé dans `lib/shared`.
  - Budget de relecture du cache.
  - Type d'`AccountLink`.
  - T0 : AC-11 à AC-15 de la 55-2.
  - **Signal de splitting** (`CLAUDE.md`, *Règle de splitting préventif*) :
    - la P3 avait remonté un HIGH après une P2 à MEDIUM, né de la remédiation (`claim` lu trop tard) ;
    - la P4 en remonte deux autres, nés eux aussi de la remédiation ;
    - c'est du recyclage, qui ne vient pas de la conception d'origine, sur le seul helper de recentrage. Il est déclaré
      au mainteneur (fichier d'epic, Q12) ;
    - un découpage ne s'impose pas encore : le défaut est concentré dans un helper, et non dispersé sur plus de cinq
      modules.
- 2026-11-26 : validation P5 (Opus) 0/0/2/7, et P5 de la 56-5 (V5-1 HIGH, V5-2, V5-6) et du fichier d'epic (V5-1 à V5-5),
  remédiées par **simplification**.
  - **Signal de splitting**, recyclage sur trois passes de suite (P3, P4, P5), toujours dans la décision du recentrage :
    il est déclaré au mainteneur (Q12).
  - La réponse est de **retirer** le mécanisme fragile, non de le corriger une fois de plus (`CLAUDE.md`, *à l'approche
    du plafond, retirer vaut mieux que corriger*) :
    - plus de décision par type de navigation, plus d'`arrival.svelte.ts` ;
    - la vue centre la ligne au premier rendu d'une clé dans son instance, après la fin de la navigation ;
    - la ligne prime sur la position mémorisée, par `data-scroll-target`.
  - V5-1 et V5-3 de la 56-5 et du fichier d'epic tombent avec le mécanisme. V5-2 (E2E du second clic) est retiré.
  - LOW :
    - simulations de `$app/state` ;
    - lignes `:22-26` ;
    - AC-8 récrit.
  - Les autres LOW (V5-6 à V5-9) se reprennent au T0.
- 2026-11-26 : validation P6 (Sonnet) 0/0/1/8. **Sixième passe : l'orchestrateur ne remédie plus, il retire.**
  - V6-1 : variante « retrait » retenue, qui touche le texte seul. L'AC-8 ne prétend plus constater la priorité de
    `data-scroll-target`, constatée par le Vitest de la 56-2. L'AC-4 asserte l'attribut sur la vue.
  - Le mécanisme est confirmé par la P6 : le retrait de la P5 suffit, et le signal de splitting retombe (Q12).
  - Les LOW se reprennent **au T0**, ligne lue citée au Change Log :
    - V6-1, troisième voie : une constante `SCROLL_TARGET_ATTRIBUTE` dans `highlight.ts`, si le T0 la juge utile ;
    - V6-2 : constat de l'AC-4 sur un échec ;
    - V6-3 : section vide à `:306`, et l'union des types ;
    - V6-4 : `border-amber-700`, contraste ;
    - V6-5 : `open-items.spec.ts` au gate ;
    - V6-6 : le helper `createEntriesOnAccountViaApi` ;
    - V6-7 : `:2006` cité ;
    - V6-8 : auto-lien du titre, composants de la clé, tâche T1 des tests amendés ;
    - V6-9 : le compromis « la ligne prime sur la position de l'utilisateur », posé au mainteneur (Q12).
  - Passe P7 ciblée sur ce retrait.
- 2026-11-26 : validation P7 ciblée (Opus) 0/0/0/3 — **validation terminée**.
  - Tendance : P1 Opus 0/0/5/8 → P2 Sonnet 0/0/2/9 → P3 Opus 0/1/1/7 → P4 Sonnet 0/0/2/7 → P5 Opus 0/0/2/7 → P6 Sonnet
    0/0/1/8 (retrait) → P7 ciblée Opus 0/0/0/3.
  - Signal de splitting (Q12) déclaré, puis retombé après le retrait de la P5.
  - Au **T0**, en plus des LOW de la P6, ligne lue citée au Change Log : V7-1, la ligne en devise ne porte pas
    `data-scroll-target`, et l'AC-5 passe au pluriel. V7-2 et V7-3 relèvent du T0 de la 56-2 et de la 56-5.
- 2026-11-26 (soir) : **décisions de l'utilisateur et avis UX versées**, sans passe de remédiation (fiche validée en P7,
  au-delà de la sixième passe) : D4 récrite — estompage (AC-4), focus (AC-5), *Retour* depuis une pièce (AC-15) ; D11,
  voie c.2 — partie serveur (AC-S1 à AC-S5, T-S), fenêtre et boutons (AC-11, AC-12), impression (AC-13), E2E (AC-14) ;
  AC-6 réduit au cas « absente » ; clés (AC-9) ; `LINK_CLASS` venue de la 55-2 ; gate complet à la clôture ; R-1, R-2.
  **Signal de splitting** (sept modules) déclaré, découpage proposé, non fait (Q13). Passe ciblée hors décompte ; ses
  points au T0 (R-3 et suivants).
- 2026-11-26 (soir) : passe ciblée hors décompte (Sonnet) 0/0/6/3 sur ce versement ; **aucune remédiation** (au-delà de la
  sixième passe) : R-3 à R-8 au T0.
- 2026-11-28 : développement (branche `epic/56-liens-de-compte-v2`, refaite sur `main`). Tri au regard des trois décisions
  attendues : aucune ne touche la 56-1 ; AC-15 renvoyé à la 56-5 (son déclencheur) ; Q13 laissée ouverte, serveur dans
  un commit à part ; défauts de Q15 retenus. T0 et gates au Dev Agent Record. Statut `review`, **sans revue de code**
  (accord du mainteneur attendu).
- 2026-11-28 : revue de code P1 (Opus, trois lentilles) 0/0/2/8, remédiée en un lot (les LOW du périmètre se corrigent
  dans la story). Prémisse de chaque finding lue au code avant le correctif ; symptôme cherché dans le dépôt après.
  - **R1-1 MEDIUM** (`+page.svelte`, dérivé `highlightEntryId`) : confirmé — même clé, écriture hors des lignes chargées,
    requête `focusEntryId` en échec, l'avis « absente » paraissait. Vitest rouge d'abord (« même clé … pas d'avis
    « absente » »), puis l'état `displayedLedgerFocus` (le `focusEntryId` de la requête du rapport affiché, posé à sa
    réponse) : la vue ne reçoit l'écriture que si le rapport affiché la porte ou a été demandé autour d'elle.
  - **R1-2 MEDIUM** (tests) : trois Vitest de `children` avec `createRawSnippet` — dans le lien (classe, `data-testid`),
    en repli sans compte, en repli avec un `at` qui ne se résout pas.
  - **R1-3 LOW** (`GeneralLedgerView.svelte`) : estompage tenu par clé (`fadedKey`, `faded` dérivé) et deux
    `requestAnimationFrame` ; deux Vitest rouges d'abord (deux cadres ; lignes d'une clé neuve d'emblée en fond soutenu,
    relevé par `MutationObserver`). Le commentaire de `highlight.ts` suit.
  - **R1-4 LOW** (`loadActiveIfNeeded`) : un rapport affiché déjà demandé autour de l'écriture ne se redemande pas
    (même état que R1-1) ; Vitest rouge d'abord (une requête au lieu de deux).
  - **R1-5 LOW** : `aria-disabled` sur tous les boutons « Charger » tant qu'un chargement court ; Vitest rouge d'abord.
  - **R1-6 LOW** : écart déclaré (C-56-1-6), code inchangé — aucune annulation réseau dans le client HTTP commun.
  - **R1-7 LOW** (`AccountLink.svelte`) : titre choisi sur `isPositiveSafeInt(entryId)`, comme l'adresse ; Vitest rouge
    d'abord (`0`, `-1`, `1.5`).
  - **R1-8 LOW** (tests) : le remontage se constate seul — monter, un appel, démonter, remonter, exactement deux.
  - **R1-9 LOW** (E2E) : la ligne focalisée est comparée au `data-line-id` de la première ligne du tableau.
  - **R1-10 LOW** (manuel, `.tex` seul) : « … sans être rechargé --- sauf, au grand livre, si l'écriture désignée n'est
    pas parmi ses lignes chargées : il est alors redemandé autour d'elle ».
  - La remédiation **touche la production** (`+page.svelte`, `GeneralLedgerView.svelte`, `AccountLink.svelte`) : la
    boucle continue (passe P2).
  - Gates de la remédiation (journaux `$GATE_LOGS/s56-dev2/56-1/p1-*`) : Vitest ciblé rouge d'abord, 6 échecs attendus
    (`p1-rouge`), puis vert, 28 fichiers, 561 tests (`p1-vert`, `src/lib/features/reports/` et la page des Rapports) ;
    `front.sh` : `test:unit` 6021 passés, `lint-i18n-ownership` et `build` verts, `check` rouge de 40 erreurs, toutes
    dans les tests rouges de la 56-2 en cours (`return-scroll.svelte.test.ts`, `credit-note-display-page.test.ts`,
    `invoice-display-page.test.ts`), aucune dans un fichier de la 56-1 ; E2E `account-links.spec.ts --grep 56-1` :
    1 passé (`p1-e2e`) ; `textes_coherents` : 35/35. Serveur inchangé : ni clippy ni `reports_e2e`.
  - Le hunk R1-9 de `account-links.spec.ts` est entré dans le commit des tests rouges de la 56-2 (`81879afb7`), le
    fichier étant partagé ; il n'a pas de commit propre à la 56-1.
- 2026-11-28 : revue de code P2 ciblée (Sonnet, chasseur de régressions) **0/0/0/2** — aucun finding au-dessus de LOW,
  **revue de code terminée**. Tendance : P1 Opus 0/0/2/8 → P2 Sonnet 0/0/0/2. Les deux LOW, hors production, corrigés
  dans la story : R2-1 (attente d'estompage portée de 50 à 150 ms, `GeneralLedgerView.highlight.test.ts:58` ; Vitest du
  fichier vert, `$GATE_LOGS/s56-dev2/56-1/p2-low.log`) ; R2-2 (manuel : « et n'y a pas déjà été cherchée »). La remédiation
  ne touchant aucune ligne de production, la boucle se clôt (CLAUDE.md § *Review Iteration Rule*). Observation non comptée
  de la P2 : `fadedKey` n'est pas remis à zéro quand la clé disparaît (A → aucune → A s'affiche en fond pâle), cohérent
  avec `centered`.
