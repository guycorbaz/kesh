# Story 56-5 : le numéro d'écriture ouvre l'écriture, sa ligne surlignée

Status: done

**Entrée dans l'epic le 2026-11-26 au soir** (décision de l'utilisateur et avis UX ; fichier d'epic, Q1 tranchée, D13).
*Avant* : story proposée.

## ⚠️ Décisions du 2026-11-26 (soir), versées au-delà de la sixième passe

La fiche était validée en P7 ; les décisions y entrent sans passe de remédiation. Une passe ciblée les relit ; ses points
au-dessus de LOW vont ici, en R-3 et suivants, à trancher au **T0**, ligne lue citée au Change Log.

- **R-1 (D13)** — L'écriture s'ouvre toujours **en vue**, avec son bouton d'édition pour qui a `canWrite` (AC-7) ; le
  surlignage d'une ligne s'estompe comme au Grand livre (AC-3 amendé).
- **R-2 (D4 récrite)** — La pièce du Grand livre (BE2) remplace d'abord l'URL par la ligne ouverte, **par la vue**
  (`openEntry` de `GeneralLedgerView`, AC-8 récrite le 2026-11-28 ; la propriété `onOpenEntry` de l'AC-15 de la 56-1
  n'est pas créée) ; à l'arrivée sur un Grand livre surligné, le focus va au lien de la pièce (AC-8).
- **R-3 (DC-8, MEDIUM, passe ciblée du 2026-11-26 au soir, `kesh-gate-logs/s55-56-decisions/epic-56-decisions-validation.md`)** — La prémisse de l'AC-7 est fausse : `editing` n'est
  posé à `false` qu'à l'initialisation (`journal-entries/[id]/+page.svelte:317`) et par *Annuler* ou l'enregistrement
  (`:360`, `:366`, `:537`) ; `loadEntry` ne le remet pas. Un lien ou un *Retour* depuis le mode édition rouvre l'autre
  écriture en saisie. Au T0 : remettre `editing` à `false` au changement d'`id` (et décider du sort d'une saisie en cours,
  qui rejoint l'issue h de la garde), avec un Vitest « en édition, changement d'`id` → la vue » ; le Vitest prévu ne
  l'attrape pas.

## Décisions du mainteneur du 2026-11-28, versées le même jour

Fichier d'epic, § *Décisions du mainteneur du 2026-11-28* :
- **L'icône « Grand livre » à côté d'un champ** (groupe A, D14) est **posée ici** : `LedgerIconLink.svelte`, à côté
  d'`AccountLink` (AC-9), et ses trois sites de filtre, **E1** (filtre « Compte » de la liste des écritures), **L1** (compte
  des postes ouverts) et **Q1** (dépenses par compte analytique) (AC-10). La 56-4 la reprend pour les réglages (S1, S5 à
  S7) : la **56-5 passe avant la 56-4**.
- **L'AC-15 de la 56-1** (ouvrir une pièce remplace d'abord l'URL) est **portée ici** (AC-8, récrite) : son seul
  déclencheur est le lien de la pièce (BE2).
- La recherche du Grand livre est hors de l'epic (#1647).

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1, D5, D8, D9 et, depuis le 2026-11-28,
D14. Sites de l'inventaire,
section B :
- vers l'écriture : **BE1**, **BE2**, **BE3** et **BE4** ;
- *(2026-11-28)* l'icône « Grand livre » à côté d'un filtre : **E1**, **L1** et **Q1** (inventaire, section A) ;
- surlignage d'une ligne à l'arrivée : **BE10**, **BE11** et **BE12**.

Issue : #À-VENIR (b, `enhancement`, P4). Release : celle de l'epic. **Frontend seulement.**

Cette story suit :
- la 56-2, pour le *Retour* ;
- la **56-3**, parce que `LetteringGroupPanel.svelte` est touché par les deux ;
- la 55-2 et la 55-3b, qui touchent `JournalReportView` et `GeneralLedgerView`.

## Story

En tant que comptable,
je veux que le numéro d'une écriture ouvre l'écriture, dans le journal, le grand livre, le rapport des dépenses par compte
analytique et la liste des écritures,
et qu'en arrivant depuis un poste ouvert la ligne concernée soit surlignée,
afin d'aller du rapport à la pièce comme de la pièce au rapport, avec le même *Retour*.

## Modules touchés (règle de splitting préventif)

**Six modules** depuis le 2026-11-28 (cinq avant), comptés selon la règle du fichier d'epic (D10) :
- `lib/shared/navigation` : `EntryLink.svelte`, neuf, qui reprend `highlight.ts` de la 56-1 ;
- `routes/(app)/journal-entries` : la liste, et la vue `[id]` pour le surlignage d'une ligne ;
- `lib/features/reports` : `JournalReportView.svelte`, `GeneralLedgerView.svelte` et `ProjectExpensesView.svelte` ; depuis
  le 2026-11-28, `LedgerIconLink.svelte` (neuf) et `AccountLink.svelte` (`hideUnresolved`) ;
- `lib/features/open-items` : `OpenItemsTable.svelte`, `LetteringGroupPanel.svelte` et `ProposalsPanel.svelte` ; depuis
  le 2026-11-28, `OpenItemsScreen.svelte` (L1) ;
- `routes/(app)/reports` *(2026-11-28)* : `+page.svelte`, qui passe à `ProjectExpensesView` la période de Q1 (AC-10) ;
- `docs/manual/fr/user-manual.tex`.

Aucune clé i18n neuve (D9) : le texte `sr-only` de l'icône reprend `reports-ledger-open-from-balance` (55-2) ; ce site d'appel
neuf fait bouger `sitesTotal`, relevé par la garde. S'y ajoute `frontend/tests/e2e`.

*Pourquoi six* (validation ciblée du 2026-11-28, V-1) : E1 est dans la liste des écritures
(`routes/(app)/journal-entries`, déjà comptée pour BE4), L1 dans `lib/features/open-items`, l'icône et l'AC-8 dans
`lib/features/reports` ; **Q1 demande la période du rapport**, que seule la page connaît (`ProjectExpensesView` ne reçoit
que `{ report }`, et le DTO ne porte que `periodLabel` et `mode`) : `routes/(app)/reports/+page.svelte` est le **sixième
module**. ⚠️ **Signal de splitting déclaré au mainteneur** (fichier d'epic, Q17) ; *repli* s'il le refuse : Q1 sort vers une
issue, la story revient à cinq modules. La logique de l'AC-8 reste dans la vue (si le T0 montre que la page doit
enregistrer la clé, elle le fait dans ce même module, déjà compté).

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`.

- **BE1** — `lib/features/reports/JournalReportView.svelte:60` : `<span class="font-mono">#{entry.entryNumber}</span>`,
  avec la clé de boucle `entry.entryId` (`:57`).
- **BE2** — `GeneralLedgerView.svelte:286` : `<td class="px-2 py-1 font-mono">{piece(s, l)}</td>` (`piece`, `:151-155`).
  `l.entryId` et `l.lineId` sont connus (`reports.types.ts:331-332`).
- **BE3** — `ProjectExpensesView.svelte:79` : « #n — date — libellé » des écritures dépliées. C'est un `<td>`, hors du
  bouton de la ligne du compte (`:65-73`).
- **BE4** — `routes/(app)/journal-entries/+page.svelte:644` : `<td class="py-2 tabular-nums">{entry.entryNumber}</td>`. Le
  chevron (`:663-670`, `href` `:664`) est déjà un lien.
- **BE10 à BE12** sont **déjà des liens** `href="/journal-entries/{…}"`, qui connaissent la ligne :
  - BE10 : `OpenItemsTable.svelte:120`, `item.lineId` ;
  - BE11 : `LetteringGroupPanel.svelte:97-98`, `l.id`, l'identifiant de ligne ;
  - BE12 : `ProposalsPanel.svelte:30-31`, `l.lineId`.
- **Les autres liens vers une écriture**, hors de la story, ont tous la forme `href="/journal-entries/{…}"` :
  `supplier-invoices/[id]/+page.svelte:903,1229`, `bank-import/[id]/+page.svelte:190`, `ProviderReviewPage.svelte:547,604`,
  `reconciliation/stripe/+page.svelte:162`, `InvoiceSettlements.svelte:83`, `RecentEntriesCard.svelte:35`,
  `RevaluationPanel.svelte:393,456`, `journal-entries/[id]/+page.svelte:568,577`, `FiscalYearChecks.svelte:280`, et le
  chevron de la liste, `journal-entries/+page.svelte:664`, qui reste.
- **La vue d'une écriture.**
  - Elle rend une ligne par `line` (`journal-entries/[id]/+page.svelte:658`, `line.id`) et ne lit que `page.params.id`
    (`:88`).
  - Elle recharge par un `$effect` sur `id` (`:100-102`), et après ses actions (`:361`, `:367`, `:388`, `:424`). Pendant
    `{#if loading}` (`:518`), le tableau est démonté.
  - SvelteKit réutilise le composant d'une écriture à l'autre.
  - `GET /api/v1/journal-entries/{id}` est ouvert à tout rôle (`crates/kesh-api/src/lib.rs:1226-1228`).
- **La 55-3b** ajoute une icône de justificatifs sur la ligne d'en-tête d'une écriture du Journal (« `#numéro`, date »), et
  une colonne au grand livre.

## Critères d'acceptation

1. **AC-1 — `EntryLink`.**
   - Le composant `lib/shared/navigation/EntryLink.svelte` a pour propriétés `{ entryId: number; label: string;
     lineId?: number | null; testId?: string; linkClass?: string }`. Il ne dépend d'aucune feature : il construit une
     chaîne d'URL.
   - Il rend un `<a href={url}>`, une **expression**, où `url` vaut `/journal-entries/<entryId>`, suivi de `?lineId=<n>`
     si `lineId` est un entier positif sûr (`Number.isSafeInteger(lineId) && lineId > 0`). Un `lineId` invalide (0,
     négatif, non entier) est omis.
   - **Sans titre** (D9). Le texte (« #12 ») est le nom accessible, à côté de la date et du libellé.
   - `linkClass` vaut par défaut `LINK_CLASS` (`lib/shared/navigation/link-class.ts`, 55-2, D17 de l'Epic 55 ; et non
     `highlight.ts`). BE10 à BE12 passent la leur, `text-primary
     underline`.
   - *Constat* : Vitest `EntryLink.test.ts` :
     - `href` sans `lineId`, avec, avec `lineId` nul, et avec `lineId` invalide ;
     - classe par défaut, et classe passée ;
     - `data-testid`.
2. **AC-2 — Les numéros deviennent des liens (BE1 à BE4).**
   - Le numéro est rendu par `EntryLink`, avec le texte d'aujourd'hui.
   - Pour BE2, la pièce passe `lineId = l.lineId` : depuis le grand livre, l'écriture s'ouvre sur sa ligne.
   - Pour BE4, le chevron reste.
   - Les classes de mise en forme d'aujourd'hui restent sur leur élément : le `<span class="font-mono">` de BE1 garde sa
     classe et contient le lien, `tabular-nums` reste sur la cellule de BE4.
   - Pour BE3, seul « #n » est lié, avec un soulignement : `linkClass = \`${LINK_CLASS} underline\``, la classe complète,
     qui ne retire pas celle du lien. Il est pris dans un texte atténué,
     et la couleur seule ne le distinguerait pas (règle `link-in-text-block`, WCAG 1.4.1). La date et le libellé restent
     du texte. La classe est constatée par le Vitest de `ProjectExpensesView` (elle contient `LINK_CLASS` et `underline`),
     non par un `axe`.
   - Les `data-testid` sont `journal-entry-link-{entryId}` (BE1), `ledger-piece-link-{lineId}` (BE2),
     `project-expenses-entry-link-{entryId}` (BE3) et `journal-entries-number-link-{entryId}` (BE4).
   - Dans le Journal, le lien et l'icône de la 55-3b sont deux contrôles voisins : le lien d'abord, puis l'icône, chacun
     avec son nom accessible.
   - *Constat* :
     - Vitest de `JournalReportView`, `GeneralLedgerView` (`href` avec `lineId`), `ProjectExpensesView` et de la page de la
       liste des écritures (`href` d'`entry.id`, chevron conservé) ;
     - garde : `grep -rnE 'href="/journal-entries/\{' frontend/src --include=*.svelte`. **Au T0**, on relève sa sortie sur
       la base de la branche ; la liste de la P2 compte 17 lignes à `origin/main`, `FiscalYearChecks.svelte:280` compris,
       et d'autres lignes s'ajoutent avec l'Epic 39 ou 53.
       La comparaison se fait **sans numéros de ligne**, la story décalant les lignes des fichiers qu'elle touche :
       `grep -rhoE 'href="/journal-entries/\{[^}]*\}' frontend/src --include=*.svelte | sort | uniq -c`, et le même motif
       en `-rlE` pour la liste des fichiers. Après la story, le résultat est celui du T0, moins BE10 à BE12.
       `EntryLink.svelte` n'y figure pas, son `href` étant une expression. Les deux sorties vont au Change Log.
3. **AC-3 — Surlignage d'une ligne à l'arrivée (BE10 à BE12).** *(Amendé par D13 : vaut aussi pour la pièce du Grand
   livre, BE2, qui passe `lineId` ; le surlignage **s'estompe** vers un fond pâle qui reste visible, par les mêmes
   `HIGHLIGHT_CLASSES` que la 56-1, AC-4 — sans transition sous `prefers-reduced-motion`.)*
   - Les trois liens passent par `EntryLink`, avec `lineId`.
   - Sur `/journal-entries/[id]?lineId=<n>`, la ligne `line.id === n` porte `aria-current="true"`,
     `data-testid="entry-line-highlighted"` et `HIGHLIGHT_CLASSES` (56-1).
   - Le `lineId` de l'URL suit la règle d'`entryId`, par le même analyseur, `parsePositiveSafeInt`
     (`lib/shared/navigation/positive-int.ts`, 56-1). Seule la première valeur compte si le paramètre est répété.
   - Une valeur invalide, ou une ligne absente de l'écriture : rien n'est surligné, sans avis. L'écriture entière est à
     l'écran. L'URL n'est pas réécrite.
   - **Pas d'amenée à l'écran** (*retrait à la P6*) : la ligne est surlignée, sans centrage, sans `navigating`, sans
     `data-scroll-target`. L'écriture tient sur un écran (C-56-5-1), et le *Retour* revient entièrement au module de la
     56-2. Le centrage d'une longue écriture va à l'issue e), parmi les autres liens à trier.
   - **Une `lineId` morte.** Modifier une écriture supprime et réinsère ses lignes
     (`crates/kesh-db/src/repositories/journal_entries.rs:1925`). Un lien ancien ne surligne donc plus rien, sans avis
     (C-56-5-1). C'est testé.
   - *Constat* :
     - Vitest de la page :
       - ligne surlignée, `lineId` invalide, ligne d'une autre écriture, `lineId` morte ;
       - un changement de `lineId` seul, qui ne rejoue pas `loadEntry`.
     - Préparation : `journal-entry-page.test.ts:22-24` simule `$app/state` avec `page` seul, et
       `page-state.test-helper.svelte.ts:13` n'a que `params`. Les deux gagnent `url`. Ces adaptations sont nommées au
       Change Log ;
     - Vitest des trois composants des postes ouverts : `href` avec `lineId`.
4. **AC-4 — *Retour*.**
   - Le défilement vient de la 56-2, et l'état de la page d'origine de l'URL : 55-1a pour les Rapports, et l'URL des
     postes ouverts.
   - *Constat* : E2E `account-links.spec.ts`, bloc `56-5`, fenêtre basse, pages défilées à la main.
     - **Journaux**
       - Données : douze écritures dans l'exercice du preset, créées par l'API.
       - Parcours : rapport généré (période de l'exercice), clic sur un `#n` bas → vue de l'écriture → *Retour* → même
         URL, rapport affiché sans *Générer*, `window.scrollY` rendu.
     - **Postes ouverts**
       - Données : quinze postes ouverts sur un compte lettrable, sur le modèle d'`open-items.spec.ts`, pour que la liste
         défile à `1280 × 420`.
       - Parcours : clic sur la référence d'un poste → écriture, ligne surlignée (`aria-current`) → *Retour* → même URL de
         `/open-items`, `window.scrollY` rendu. La liste est défilée avant le clic (`window.scrollY > 0` constaté). Il en va de même pour
         les Journaux.
       - Preuve du rouge : sans le correctif, aucune ligne surlignée.
5. **AC-5 — Rien d'autre ne bouge.** Les exports PDF et CSV, les colonnes, les textes affichés et les droits sont
   inchangés. `axe` sans violation sur le Journal, le grand livre et la vue d'une écriture surlignée, dans
   `account-links.spec.ts`, bloc `56-5`.
6. **AC-6 — Manuel.** Une phrase chacun, à ces endroits :
   - § *Journal des écritures* (`user-manual.tex:4393`) ;
   - § *Grand livre* (`:4261`), la pièce ;
   - § *Les deux rapports par compte analytique* (`:4554`) ;
   - § *Recherche d'écritures* (`:924`), la liste ;
   - § *L'écran Postes ouverts* (`:4022`) ;
   - *(2026-11-28)* l'icône « Grand livre » : une phrase au § *Recherche d'écritures* (le filtre « Compte »), au § *L'écran
     Postes ouverts* (le compte choisi) et au § *Les deux rapports par compte analytique* (la ligne d'un compte).

   Les lignes sont celles d'`origin/main`, à relever au T0. Le PDF aplati est contrôlé : aucune phrase ne devient fausse,
   relevé à la P1. `.tex` seul.

7. **AC-7 — Toujours la vue** (D13). Tout lien de la story mène à `/journal-entries/{id}` (avec `?lineId=` s'il y a une
   ligne), page qui s'ouvre **en vue**, jamais en saisie : `editing` vaut `false` à chaque changement d'`id` ou de
   `lineId` (relevé au T0 : `journal-entries/[id]/+page.svelte:317`), et le bouton d'édition reste celui d'aujourd'hui,
   pour qui a `canWrite` (`:290-292`, `:446`). *Constat* : Vitest de la page — arrivée par `?lineId=` : la vue, le bouton
   d'édition présent pour un rôle qui écrit, absent pour la consultation.
8. **AC-8 — La pièce du Grand livre et le *Retour*** (D4 récrite ; *récrite le 2026-11-28 : elle porte l'AC-15 de la
   56-1*).
   - Le lien de la pièce (BE2, `ledger-piece-link-{lineId}`), au clic **sans modificateur** (ni Ctrl, ni Maj, ni Méta, ni
     Alt, bouton principal), empêche la navigation par défaut et appelle `openEntry(l.entryId, href)` de
     `GeneralLedgerView`, qui :
     1. **remplace** l'URL courante par la même, `entryId` égal à l'écriture de cette pièce : `goto(url, { replaceState:
        true, keepFocus: true, noScroll: true })`, `url` construite depuis `page.url` (`$app/state`) par `reports-url.ts`
        (ordre canonique, D2) ; la page des Rapports la traite comme un changement d'`entryId` seul : l'écriture étant
        dans les lignes chargées, **aucune requête** (D2, 56-1) ;
     2. **puis** navigue vers `href`, **après** que le remplacement est fait (`await` du premier `goto` ; ordre constaté au
        T0 contre `client.js`, un second `goto` dans la même tâche pouvant abandonner le premier — 55-1a, *Où l'URL
        s'écrit*).
   - Avec un modificateur ou le bouton du milieu, le navigateur fait ce qu'il fait d'un lien, sans remplacement. Aucun
     autre clic dans le Grand livre n'écrit l'URL.
   - **Où vit la logique.** Dans la vue (`lib/features/reports`), non dans la page : la propriété `onOpenEntry` que
     l'AC-15 faisait passer par la page n'est pas créée. Si le T0 montre qu'un changement d'`entryId` écrit par la vue
     déclenche une requête ou un recentrage indésirable, la page enregistre la clé (`lastHandledKey`) ; elle est déjà
     comptée (Q1), le nombre de modules ne change pas.
   - À l'arrivée sur un Grand livre surligné (lien, rechargement, *Retour*, *Suivant*), après le centrage de la 56-1,
     **le focus va au lien de la pièce** de la première ligne surlignée (`focus({ preventScroll: true })`), au lieu de la
     ligne.
   - *Constat* : Vitest de `GeneralLedgerView` — ordre des deux `goto` (le second après la résolution du premier),
     options du premier, URL du premier égale à celle de la page avec le seul `entryId` changé, aucun `goto` avec
     modificateur ni bouton du milieu ; focus sur le lien ; Vitest de la page des Rapports : un changement d'`entryId`
     seul vers une écriture chargée ne fait aucune requête (filet, la règle étant celle de la 56-1). E2E
     `account-links.spec.ts`, bloc `56-5` : Bilan → lien d'un compte → Grand livre → clic sur une pièce → vue de
     l'écriture ; *Retour* → le Grand livre, **cette** ligne surlignée (`aria-current`), dans la fenêtre, le focus sur sa
     pièce ; *Retour* → le Bilan. `history.length` n'a gagné qu'une entrée pour l'ouverture de la pièce. Rouge sans le
     correctif (le premier *Retour* ne surligne rien).
9. **AC-9 — L'icône « Grand livre » à côté d'un champ** (D14, décision du mainteneur du 2026-11-28).
   - **`LedgerIconLink.svelte`** (neuf, `lib/features/reports`) : propriétés `{ accountId: number | null | undefined;
     testId?: string } & ({ from: string; to: string } | { at: LinkPeriodAt })`. Il rend un `AccountLink` (lu par import,
     même dossier) avec :
     - `hideUnresolved` (propriété neuve d'`AccountLink`, facultative, en fin, par défaut faux) : sans période résolue, en
       échec, ou sans compte, **rien n'est rendu** — ni lien, ni icône ;
     - `children` : l'icône `BookOpen` de `@lucide/svelte` (`aria-hidden="true"`, `h-4 w-4`), puis un `<span
       class="sr-only">` au texte de `reports-ledger-open-from-balance` (« Voir le détail dans le grand livre ») ;
     - `linkClass` : une cible d'au moins 24 × 24 px (`inline-flex h-6 w-6 items-center justify-center rounded`), la
       couleur des liens et un anneau de focus visible (`focus-visible:ring-2`) ;
     - le `title` d'`AccountLink`, inchangé.
   - `accountId` nul ou non défini : rien n'est rendu (un filtre vide, « Tous les comptes »).
   - `AccountLink` sans `hideUnresolved` : comportement d'aujourd'hui, à l'octet (les Vitest existants passent sans
     changement).
   - *Constat* : Vitest `LedgerIconLink.test.ts` — `href` avec `from`/`to` et avec `at` ; rien avant résolution, rien en
     échec, rien sans compte ; nom accessible (texte `sr-only`) ; icône `aria-hidden` ; Vitest d'`AccountLink` :
     `hideUnresolved` ne rend rien en repli, et son absence garde le repli en texte (mutation : défaut à vrai → rouge).
10. **AC-10 — Les trois filtres : E1, L1, Q1** (groupe A).
   - **E1** — `routes/(app)/journal-entries/+page.svelte`, à côté du déclencheur du filtre « Compte » (`:561-564` à la
     base de la branche) : `LedgerIconLink`, `accountId` = le compte filtré, la période `dateFrom`–`dateTo` si les deux
     sont posées, sinon `at = { today: true }`, `testId = journal-entries-account-filter-ledger`. Sans filtre de compte,
     rien.
   - **L1** — `lib/features/open-items/OpenItemsScreen.svelte`, à côté du sélecteur du compte (`:401-406`) :
     `LedgerIconLink`, `accountId` = le compte choisi, `at = { date: asOf }` (l'exercice qui contient la date
     d'arrêté ; sans `asOf`, `{ today: true }`), `testId = open-items-account-ledger`.
   - **Q1** — `lib/features/reports/ProjectExpensesView.svelte`, à côté du bouton qui déplie la ligne (`:65-73`), **hors**
     du bouton : `LedgerIconLink`, `accountId = row.accountId`, `testId = project-expenses-ledger-{projectId}-{accountId}`
     (un compte peut paraître sous plusieurs sous-projets ; la clé de ligne existante est `${projectId}:${accountId}`).
     **La période** : la page des Rapports passe à la vue une propriété neuve, facultative, `period?: { from: string; to:
     string } | null`, égale aux bornes qu'elle a envoyées (`periodStart`, `periodEnd`, `reports/+page.svelte:542-543`) ; en
     mode cumulé, sans borne, `period` est nul et l'icône prend `at = { today: true }` (l'exercice courant ; **choix de la
     fiche**, non une décision du mainteneur, dit au Change Log). La période est celle de la **requête du rapport
     affiché** (`displayedProject['project-expenses']`, `reports/+page.svelte:732` à `ec93c63a2`), non l'état vivant des
     champs de la page. `displayedProject` étant un `let` non réactif (`:273`), la page tient la période passée dans un
     `$state`, posé à l'application de la réponse et **vidé avec `displayedProject`** au changement d'exercice
     (`fiscalYearChanged`, `reports/+page.svelte:472` à `ec93c63a2`) — aucun avertissement `non_reactive_update` au
     `check`.
   - Le filtre, son libellé et son `data-testid` restent inchangés ; l'icône suit le champ sur la même ligne (D14).
   - *Constat* : Vitest de la page de la liste des écritures, d'`OpenItemsScreen` et de `ProjectExpensesView` : `href` de
     l'icône (période, compte), rien sans compte, `testId` unique pour un compte sous deux sous-projets, mode cumulé sur
     l'exercice courant ; Vitest de la page des Rapports : `period` passé égal aux bornes de la requête du rapport affiché, non aux champs modifiés
     depuis (mutation : `projectQuery()` vivant → rouge). E2E, bloc `56-5` : sur `/journal-entries`, filtrer un compte, défiler,
     cliquer sur l'icône → grand livre du compte sur la période → *Retour* → même URL filtrée, `window.scrollY` rendu ;
     `axe` sans violation sur la liste filtrée et les postes ouverts.

## Tests à écrire, et la preuve du rouge

- **Vitest** :
  - `EntryLink.test.ts` ;
  - les trois vues des Rapports ;
  - la page de la liste et la page de la vue d'une écriture ;
  - `OpenItemsTable.test.ts`, dont l'assertion `a[href="/journal-entries/10"]` (`:37`) est adaptée au `?lineId=`
    (adaptation nommée au Change Log) ;
  - `panels.test.ts`, qui importe les deux panneaux (`:12-13`), à compléter, et dont l'assertion
    `a[href="/journal-entries/51"]` (`:38`) est adaptée de même.
- *(2026-11-28)* `LedgerIconLink.test.ts`, `AccountLink.test.ts` (`hideUnresolved`), le Vitest d'`OpenItemsScreen`, celui de
  `ProjectExpensesView` et celui de la page des Rapports (`period`, avec le cas « régénérer avec d'autres dates dans le
  même exercice »), pour l'AC-9 et l'AC-10.
- Aucune clé neuve ; le texte `sr-only` de l'icône est un **site d'appel neuf** de `reports-ledger-open-from-balance` :
  `sitesTotal` bouge, relevé par la garde.
- Rouges sans le correctif. Journal : `kesh-gate-logs/s56-dev2/56-5/vitest-rouge-avant.log` *(chemin corrigé à la revue
  de code P1, R1-12 : la fiche disait `s56-5/`, dossier qui n'a jamais existé)*.

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-dev2/captures/` (préfixe `56-5-` ; chemin corrigé à la revue de code
P1, R1-12) :
- le Journal, avec l'icône de la 55-3b ;
- le Grand livre ;
- les dépenses par compte analytique ;
- la liste des écritures ;
- la vue d'une écriture, ligne surlignée ;
- l'icône « Grand livre » à côté du filtre de la liste des écritures, des postes ouverts et des dépenses par compte
  analytique, et son focus clavier.

## Tâches

- [x] **T0** — Relever les lignes sur la branche, après la 56-3, la 55-2 et la 55-3b.
- [x] **T1** — Écrire les tests rouges.
- [x] **T2** — `EntryLink`, et les sites BE1 à BE4.
- [x] **T3** — `lineId` sur la vue d'une écriture, et BE10 à BE12.
- [x] **T3bis** — `LedgerIconLink`, `hideUnresolved`, et E1, L1, Q1 (AC-9, AC-10) ; l'ouverture d'une pièce (AC-8).
- [x] **T4** — Manuel, E2E et captures.
- [x] **T5** — Gates.

## Gates

- **Frontend** : les quatre commandes.
- **E2E** : `account-links.spec.ts`, `reports*.spec.ts`, `open-items.spec.ts`, `journal-entr*.spec.ts`.
- **À la clôture** : `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`, le manuel changeant. `kesh-i18n` n'est
  pas touché.

## Note de version

*Rapports, écritures, postes ouverts* : le numéro d'une écriture ouvre l'écriture. Depuis un poste ouvert ou le grand
livre, la ligne concernée est surlignée et amenée à l'écran, et l'écriture s'ouvre toujours en lecture, avec son bouton de modification
pour qui peut écrire. Après avoir ouvert une pièce du Grand livre, le *Retour* du navigateur ramène à sa ligne, surlignée. Une icône « Grand livre » à côté du
filtre « Compte » des écritures, du compte des postes ouverts et de chaque compte des dépenses par compte analytique
ouvre le grand livre de ce compte. (refs #À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-5-1 — `lineId` sans avis d'absence.** L'écriture tient sur un écran, et une ligne absente ne cache rien.
- **C-56-5-2 — `EntryLink` sous `lib/shared/navigation`.** Il ne construit qu'une chaîne et ne dépend d'aucune feature :
  les Rapports, les postes ouverts et la liste l'importent sans dépendance croisée. C'est aussi ce qui tient la story à
  cinq modules (D10). *(2026-11-28 : six, depuis Q1 ; voir § Modules touchés.)*

### References

- `epic-56-liens-de-compte.md`, Q1.
- Inventaire, section B.1.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (agent de développement de l'Epic 56), 2026-11-30.

### Completion Notes List

**T0 — lignes lues sur la branche, à `64ee18a15` (après la 56-1, la 56-2, la 56-3 en revue, la 55-2 et la 55-3b).**

- BE1 `JournalReportView.svelte:75` (`#{entry.entryNumber}` dans le `<span class="font-mono">`) ; BE2
  `GeneralLedgerView.svelte:496` (`{piece(s, l)}`, `piece` `:309`) ; BE3 `ProjectExpensesView.svelte:79`, hors du
  bouton `:63` ; BE4 `journal-entries/+page.svelte:644`, chevron `:664` ; BE10 `OpenItemsTable.svelte:120`
  (`item.lineId`) ; BE11 `LetteringGroupPanel.svelte:122` (`l.id`) ; BE12 `ProposalsPanel.svelte:30` (`l.lineId`).
- E1 `journal-entries/+page.svelte:560` (`Select.Trigger id="filter-account"`) ; L1 `OpenItemsScreen.svelte:399`
  (`data-testid="open-items-account"`) ; Q1 `ProjectExpensesView.svelte:63` (bouton qui déplie).
- **R-3, lue** : `journal-entries/[id]/+page.svelte:319` (`let editing = $state(false)`), `:354` (`editing = true`),
  `:362`, `:368`, `:539` (*Annuler*) ; le `$effect` de chargement `:103` (`void loadEntry(id)`) ne remet pas `editing`.
  Prémisse confirmée : corrigée par un effet sur `id` et `lineId` (AC-7). **Sort d'une saisie en cours** : abandonnée,
  comme aujourd'hui en quittant la page ; elle rejoint l'issue h (garde de toute l'application).
- `canWrite` `:292` ; `page.params.id` `:90`.
- **P5 V-1 de la validation des décisions, cité** : `reports/+page.svelte:552-553` (bornes `periodStart`/`periodEnd`
  de `projectQuery`, `:544`) et `:744` (`displayedProject['project-expenses'] = q`) à `64ee18a15` — les numéros de la
  fiche (`:459-462`, `:733` à `ec93c63a2`) ont glissé avec la 56-1 ; `displayedProject` `:283`, `fiscalYearChanged`
  `:469-472`. La période est posée à l'application de la réponse et vidée dans `fiscalYearChanged` et dans l'effet de
  changement de compte analytique ou de mode (`:505-516`).
- **Garde `href` (AC-2), sans numéros de ligne** : au T0, 18 lignes (17 à `origin/main` plus Wise,
  `reconciliation/wise/+page.svelte`) — sortie au journal `$GATE_LOGS/s56-dev2/56-5/garde-href-t0.txt` ; après la story,
  `garde-href-apres.txt` : **le T0 moins BE10 à BE12, exactement** (`{item.entryId}` ×1 et `{l.entryId}` ×2 retirés,
  `OpenItemsTable`, `LetteringGroupPanel`, `ProposalsPanel` sortis de la liste des fichiers ; `EntryLink.svelte` n'y
  figure pas, son `href` étant une expression).
- **AC-8, ordre des deux `goto`** : le premier est attendu (`await`) avant le second ; constaté par le Vitest
  (`GeneralLedgerView.piece.test.ts`, le second ne part qu'après la résolution du premier) et par l'E2E (une seule entrée
  d'historique gagnée, la ligne surlignée au *Retour*). La page des Rapports n'a pas eu besoin d'enregistrer la clé : le
  changement d'`entryId` seul vers une écriture chargée ne fait aucune requête (Vitest de la page, filet).
- **LOW repris au T0** :
  - V6-4 tombe (fiche) ; **V6-5** (nom accessible de BE2 et BE4) : le numéro seul, sous l'en-tête « Pièce » ou « N° »,
    sans titre ni clé neuve (D9) — gardé ; **V6-6** : la page de la liste et la sélection des postes ouverts ne sont pas
    rendues au *Retour* — écrit au manuel (§ *L'écran Postes ouverts*), issue f) ; **V6-7** : `loadEntry` sans garde
    d'ordre — issue g) ; **V6-8** : phrases du manuel et note de version relues.
  - **V7-1** : « tient le plus souvent sur un écran » ; le centrage d'une longue écriture → *Issues à ouvrir*.
  - **V7-2** : l'E2E vise le poste de la ligne du compte lettrable, `entry-line-highlighted` unique qui contient le lien
    de ce compte (`journal-entry-line-account-{lineId}`).
  - **V7-3** : Vitest « `lineId` seul qui change » — `aria-current` change de ligne, un seul `getJournalEntry`.
  - **V7-4** : les simulations `$app/state` adaptées (ci-dessous) ; constat de BE3 au Vitest.

**Écarts à la fiche.**

1. `EntryLink` gagne une propriété facultative `onclick` (le clic de la pièce, AC-8), et exporte `entryHref(entryId,
   lineId)` (bloc `module`) que la vue du Grand livre réutilise pour l'adresse de `openEntry` — sans copie de la règle.
2. BE3 garde la classe par défaut `LINK_CLASS`, qui **contient déjà `underline`** (D17 de la 55-2) :
   `${LINK_CLASS} underline` aurait répété la classe ; le Vitest constate `LINK_CLASS` et `underline`.
3. AC-8 : **pas de remplacement** quand l'adresse ne peut pas porter d'écriture (Grand livre de tous les comptes,
   sans `accountId` : `entryId` n'y vaut rien, D2) ou qu'elle est déjà la bonne ; seul le `goto` vers l'écriture part.
   Un remplacement rejeté n'empêche pas d'ouvrir l'écriture.
4. `LedgerIconLink` ne monte pas `AccountLink` sans compte : aucune lecture des exercices pour un filtre vide.
5. L'estompage (deux cadres) est extrait en `afterFirstPaint` dans `highlight.ts`, partagé par le Grand livre (sa
   mécanique de la 56-1, à l'identique) et la vue d'une écriture.
6. Q1, mode cumulé : `at = { today: true }`, l'exercice courant — **choix de la fiche**, non une décision du mainteneur.
7. Six modules (Q17) : tenus tels que déclarés ; aucun repli.
8. **Preuve du rouge en E2E non rejouée** (postes ouverts, AC-8) : le rouge est prouvé par les Vitest (journal
   `vitest-rouge-avant.log`) ; l'E2E n'a pas été lancé sur le code d'avant.
9. `axe` des postes ouverts : le pied de la liste (`<p>` dans un `<dl>`, règle `definition-list`) est exclu, comme au
   bloc `56-3` — défaut antérieur à l'epic.

**Adaptations de tests existants (nommées).** `GeneralLedgerView.highlight.test.ts` (le focus va au lien de la pièce,
AC-8) ; `OpenItemsTable.test.ts` (`/journal-entries/10` → `?lineId=1`) ; `panels.test.ts` (`/journal-entries/51` →
`?lineId=42`, plus BE11) ; `page-state.test-helper.svelte.ts` gagne `url`, remise à zéro dans l'`afterEach` de
`journal-entry-page.test.ts` ; `OpenItemsScreen.test.ts` et `ProjectExpensesView.test.ts` doublent la liste des
exercices (vide par défaut) ; `i18n-keys.test.ts` : `sitesTotal` 3993 → 3994, relevé par la garde (« expected 3994 to
be 3993 », `front-1/front-test-unit.log`), commentaire daté. `CANDIDATES_ATTENDUES` et la ventilation de
`i18n-libelle-en-dur.test.ts` ne bougent pas (garde verte).

**Ce qui a tourné** (journaux sous `$GATE_LOGS/s56-dev2/56-5/`).

- Vitest rouge : `vitest-rouge-avant.log` — 13 fichiers, **31 échecs**, 282 passés (deux fichiers sans composant).
- Vitest ciblé vert : `vitest-vert-2.log` — 39 fichiers, **794 tests**, aucune erreur non capturée
  (`vitest-vert-1.log` passait aussi, avec des rejets non gérés : doublures d'exercices sans valeur, corrigées).
- `front.sh` complet (`front-1/`) : `check` 0 erreur (aucun avertissement sur les fichiers touchés),
  `lint-i18n-ownership` vert, `build` vert ; `test:unit` 6146/6147 avant le relevé de `sitesTotal`, puis la garde
  (`vitest-sites.log`, 2 fichiers, 52 tests) verte après. Le `test:unit` complet n'a pas été rejoué après le relevé.
- `clippy.sh` (`clippy/`) : fmt et clippy verts ; nextest `-p kesh-i18n` **42/42**, `-p kesh-api -E
  'binary(textes_coherents)'` **35/35** (manuel changé ; `messages.ftl` inchangé).
- E2E du bloc `56-5` (`e2e-2/e2e.log`) : **5 passés** (`e2e-1` : 4 passés, 1 échec `axe` sur le pied des postes
  ouverts, voir écart 9). Captures `56-5-1` à `56-5-7` dans `$GATE_LOGS/s56-dev2/captures/`, relues.
- E2E des specs voisines (`e2e-voisins/e2e.log`) : `journal-entries`, `open-items`, `homepage-charts` et les huit
  `reports*` — **83 passés, 6 ignorés, 0 échec**. La suite complète n'a pas tourné (fin d'epic).

### Issues à ouvrir

- **P4, `enhancement`** — `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` (rendu des lignes) : la vue
  d'une écriture surligne la ligne de `?lineId=` sans l'amener à l'écran ; une longue écriture peut la laisser hors de la
  fenêtre. *Texte* : « Vue d'une écriture : amener à l'écran la ligne surlignée d'une longue écriture (`?lineId=`), comme
  le Grand livre (centrage après la fin de la navigation). » Epic 56, story 56-5 (V7-1).
  *(Annoté le 2026-11-30 : corrigé dans la story, voir le Change Log ; plus à ouvrir.)*
- **P4, `enhancement`** (revue de code P1, R1-3) — `frontend/src/routes/(app)/journal-entries/[id]/+page.svelte`
  (bouton « Retour » en tête de la vue, antérieur à la story) : il fait `goto('/journal-entries')` et mène à la liste,
  non à la page d'origine, alors que la vue d'une écriture est désormais la page d'arrivée des liens du Grand livre, des
  postes ouverts et des rapports. *Texte* : « Vue d'une écriture : le bouton « Retour » mène à la liste des écritures,
  non à la page d'où l'on vient (Grand livre, postes ouverts) ; le renommer « Liste des écritures », ou revenir en
  arrière (`history.back()`) quand on vient d'une page de Kesh. » Epic 56, story 56-5. Le manuel le dit en attendant
  (§ *Grand livre*).
- Déjà au fichier d'epic, rappelés : f) page et sélection des postes ouverts perdues au *Retour* ; g) `loadEntry` sans
  garde d'ordre (`journal-entries/[id]/+page.svelte`, `loadEntry`) ; h) garde des modifications non enregistrées dans
  toute l'application (une saisie en cours dans la vue d'une écriture est abandonnée au changement d'`id`).
- Le pied des postes ouverts (`OpenItemsTable.svelte`, `<dl data-testid="open-items-footer">` qui contient un `<p>`,
  règle `axe` `definition-list`) : tracé par la 56-3 (son Dev Agent Record) ; à ne pas ouvrir deux fois.

### File List

- `frontend/src/lib/shared/navigation/EntryLink.svelte` (neuf), `EntryLink.test.ts` (neuf), `highlight.ts`
- `frontend/src/lib/features/reports/LedgerIconLink.svelte` (neuf), `LedgerIconLink.test.ts` (neuf),
  `AccountLink.svelte`, `AccountLink.test.ts`, `GeneralLedgerView.svelte`, `GeneralLedgerView.piece.test.ts` (neuf),
  `GeneralLedgerView.highlight.test.ts`, `JournalReportView.svelte`, `JournalReportView.test.ts`,
  `ProjectExpensesView.svelte`, `ProjectExpensesView.test.ts`
- `frontend/src/lib/features/open-items/OpenItemsTable.svelte`, `ProposalsPanel.svelte`, `LetteringGroupPanel.svelte`,
  `OpenItemsScreen.svelte`, `OpenItemsTable.test.ts`, `panels.test.ts`, `OpenItemsScreen.test.ts`
- `frontend/src/routes/(app)/journal-entries/+page.svelte`, `journal-entries-list-page.test.ts`,
  `[id]/+page.svelte`, `[id]/journal-entry-page.test.ts`, `[id]/page-state.test-helper.svelte.ts`
- `frontend/src/routes/(app)/reports/+page.svelte`, `reports-page-url.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/account-links.spec.ts` (bloc `56-5`)
- `docs/manual/fr/user-manual.tex` (§ *Recherche d'écritures*, *L'écran Postes ouverts*, *Grand livre*, *Journal des
  écritures*, *Les deux rapports par compte analytique*)

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Sonnet) 0/0/4/5, remédiée et récrite.
  - V1-1 : garde `grep` au motif réel, avec un ensemble clos attendu ; BE10 à BE12 par `EntryLink`.
  - V1-2 : règle du défilement, et pas de recentrage au `popstate`.
  - V1-3 : constats.
  - V1-4 : contrat d'`EntryLink` et dossier, titre et clé.
  - LOW V1-5 à V1-9 repris : grammaire de `lineId`, ordre après la 56-3, manuel, lignes, données de l'E2E, voisinage de
    la 55-3b.
- 2026-11-26 : validation P2 (Opus) 0/0/2/6, remédiée.
  - V2-1 : la garde se relève au T0, `FiscalYearChecks.svelte:280` compris, avec le cas d'`EntryLink`.
  - V2-2 : l'E2E des postes ouverts a 30 lignes, une fenêtre basse et un rouge prouvé.
  - LOW V2-3 à V2-8 repris :
    - `lineId` morte ;
    - cibles partagées nommées (`highlight.ts`, `parsePositiveSafeInt`, `trackArrival`) ;
    - types de navigation, par le helper commun ;
    - préparation des tests ;
    - rédaction et `testId` ;
    - ordre au fichier d'epic.
  - `EntryLink` passe sous `lib/shared/navigation`, sans titre ni clé neuve, pour tenir cinq modules (D10).
- 2026-11-26 : validation P3 (Sonnet) 0/0/1/7, remédiée.
  - V3-1 : la garde compare sans numéros de ligne ; le `href` d'`EntryLink` est une expression.
  - LOW repris :
    - les deux assertions à adapter, et `panels.test.ts` ;
    - résidus i18n retirés ;
    - « dit au manuel » retiré ;
    - données et défilement préalable de l'E2E ;
    - chemin `kesh-db` ;
    - `FiscalYearChecks:280` ;
    - mécanique du défilement : `claimArrival` synchrone, `<tr>` cherché après `tick()` ;
    - BE3 souligné ;
    - `lineId` invalide.
- 2026-11-26 : validation P4 ciblée (Opus) 0/1/4/4, et P4 du fichier d'epic (V4-1, V4-2, V4-8), remédiées.
  - V4-1 : `navigating.type`, l'API publique (56-1).
  - V4-2 : `untrack`, et `centerLineId` posé seulement sur un vrai.
  - V4-3 : mémoire par instance et par navigation (`createArrival`), et second clic à l'E2E.
  - V4-4 : simulations existantes nommées et adaptées.
  - V4-5 : `EntryLink` sans import de feature.
  - LOW repris :
    - N postes fixé ;
    - centrage après la fin de la navigation ;
    - classe complète pour BE3 ;
    - le résidu du fichier d'epic.
- 2026-11-26 : validation P5 ciblée (Sonnet) 0/1/1/5, remédiée par la **simplification de la 56-1** :
  - plus de décision par type de navigation ;
  - centrage au premier rendu d'une clé dans l'instance, après la fin de la navigation ;
  - `data-scroll-target` ;
  - effet distinct de celui du chargement.

  V5-1 et V5-2 tombent avec le mécanisme. V5-5 est repris (effet distinct, `lineId` invalide). V5-6 est aligné sur la
  56-1. V5-3 et V5-4 vont à la 56-2. V5-7 est repris.

  **Signal de splitting** : la P4 avait remonté un HIGH (`navigating.current`) après une P3 à MEDIUM, né de la remédiation
  de la 56-1. C'est un recyclage, déclaré au mainteneur (Q12).
- 2026-11-26 : validation P6 (Opus) 0/0/3/5. **Sixième passe : l'orchestrateur ne remédie plus, il retire** (`CLAUDE.md`
  § *Review Iteration Rule*).
  - V6-1 : variante « retrait » retenue. L'amenée à l'écran est retirée de la 56-5, seule la ligne surlignée reste, et
    `navigating` et `data-scroll-target` partent de la vue d'une écriture.
  - V6-2 : la phrase sur le `popstate` tombe avec elle.
  - V6-3 : le contrôle de BE3 passe au Vitest, l'`axe` qui ne la couvrait pas étant retiré.
  - Les LOW V6-4 à V6-8 se reprennent **au T0**, ligne lue citée au Change Log : V6-4 tombe ; V6-5 (nom accessible de BE2
    et BE4) ; V6-6 (pagination et sélection des postes ouverts perdues au *Retour* : limite à écrire et issue à ouvrir) ;
    V6-7 (`loadEntry` sans garde d'ordre, `:210` : *Issues à ouvrir*) ; V6-8 (phrases du manuel et note de version).
  - Passe P7 ciblée sur ce retrait.
- 2026-11-26 : validation P7 ciblée (Sonnet) 0/0/0/4 — **validation terminée**.
  - Tendance : P1 Sonnet 0/0/4/5 → P2 Opus 0/0/2/6 → P3 Sonnet 0/0/1/7 → P4 ciblée Opus 0/1/4/4 → P5 ciblée Sonnet
    0/1/1/5 → P6 Opus 0/0/3/5 (retrait) → P7 ciblée Sonnet 0/0/0/4.
  - Sous réserve de Q1 : la story est proposée.
  - Les quatre LOW se reprennent **au T0**, ligne lue citée au Change Log :
    - V7-1 : « tient en général sur un écran », et le centrage d'une longue écriture à *Issues à ouvrir*
      (`enhancement`, P4) plutôt qu'à l'issue e) ;
    - V7-2 : le poste sur la seconde ligne, et un `entry-line-highlighted` unique qui porte le compte lettrable ;
    - V7-3 : `aria-current` qui change de ligne, et un seul appel de `getJournalEntry` ;
    - V7-4 : `:23-25`, lignes `:63-64` devenues inutiles, ligne `:145` récrite, constat de BE3 rappelé.
- 2026-11-26 : au **T0** (P7 de la 56-1, V7-3), « l'écriture tient le plus souvent sur un écran », même point que V7-1 de la P7 de la 56-5.
- 2026-11-26 (soir) : **Q1 tranchée, la story entre dans l'epic** ; décisions de l'utilisateur et avis UX versées sans
  passe de remédiation (fiche au-delà de la sixième passe) : D13, toujours la vue (AC-7), surlignage estompé (AC-3) ;
  D4 récrite, la pièce du Grand livre et le *Retour* (AC-8) ; `LINK_CLASS` venue de la 55-2 ; R-1, R-2. Passe ciblée hors
  décompte ; ses points au T0 (R-3 et suivants).
- 2026-11-26 (soir) : passe ciblée hors décompte (Sonnet) 0/0/1/1 ; aucune remédiation : R-3 au T0.
- 2026-11-28 : **décisions du mainteneur versées** (fichier d'epic, § *Décisions du mainteneur du 2026-11-28*) : AC-8
  récrite (porte l'AC-15 de la 56-1, logique dans la vue) ; AC-9 neuve (`LedgerIconLink`, `hideUnresolved`) ; AC-10 neuve
  (E1, L1, Q1) ; story avant la 56-4 ; toujours cinq modules (*six après la P1 ciblée, ligne suivante*). Passe ciblée de validation sur le versement
  (`kesh-gate-logs/s56-dev2/validation-decisions/`).
- 2026-11-28 : remédiation de la passe ciblée P1 (Opus) 0/1/3/8 : V-1 (Q1 sans période : la page la passe, six modules,
  Q17), V-3 (R-2 récrite, logique dans la vue), V-4 (`testId` unique de Q1).
- 2026-11-28 : remédiation de la passe ciblée P2 (Sonnet) 0/0/3/3 : W-2 (six modules propagés, `routes/(app)/reports` listé), W-4
  (période de Q1 prise sur la requête du rapport affiché ; mode cumulé : choix de la fiche), W-5 (restes de l'ancienne
  logique).
- 2026-11-28 : remédiation de la passe ciblée P3 (Opus) 0/0/1/5 : X-3 (période de Q1 tenue dans un `$state`), X-5 (tests
  nommés), X-6 (un seul paragraphe « Six modules ») ; `sitesTotal` bouge (site d'appel neuf).
- 2026-11-28 : remédiation de la passe ciblée P4 (Sonnet) 0/0/1/3 : V-3 (période de Q1 vidée au changement d'exercice).
- 2026-11-28 : passe ciblée P5 (Opus) 0/0/0/3, validation du versement terminée ; au **T0** : citer `reports/+page.svelte:459-462`
  et `:733` à `ec93c63a2` (P5 V-1).
- 2026-11-30 : **développée** (T0 à T5), statut `review`. T0 cité au Dev Agent Record (R-3, P5 V-1, garde `href`, LOW
  V6-5 à V6-8 et V7-1 à V7-4) ; neuf écarts écrits ; Vitest rouge 31 échecs puis 794/794 ciblés ; `front.sh` vert sauf
  `sitesTotal`, relevé par la garde (3993 → 3994) ; clippy, nextest `kesh-i18n` 42/42 et `textes_coherents` 35/35 ;
  E2E du bloc `56-5` 5/5 ; E2E voisins (`journal-entries`, `open-items`, `homepage-charts`, `reports*`, onze specs) 83 passés, 6 ignorés, aucun échec (`e2e-voisins/e2e.log`). Revue de code à faire.
- 2026-11-30 : **revue de code P1** (Opus, complète, trois lentilles) 0/0/3/9 (rapport : `kesh-gate-logs/s56-dev2/revue-56-5/rapport-p1.md`),
  remédiée ; un commit par finding, sauf R1-3 et R1-8 (même phrase du manuel, un commit).
  - R1-1 (MEDIUM) : `axeSansViolation` sur le Journal, test « Journaux » du bloc `56-5`, avant le clic ; aucune exclusion
    nécessaire (`61d26be88`).
  - R1-2 (MEDIUM) : `account-links.spec.ts` **entier** a tourné à la tête `3d25474aa` (code de la 56-5 compris) :
    16 passés (`s56-dev2/tete-1/e2e-account-links/`) ; frontend complet au même commit : `check` 0 erreur, `test:unit`
    6147/6147, build vert (`s56-dev2/tete-1/front/`). Rejoué après cette remédiation (ci-dessous).
  - R1-3 (MEDIUM) : manuel (§ *Recherche d'écritures*, *L'écran Postes ouverts*, *Grand livre*) et note de version : « le
    *Retour* du navigateur » ; au § *Grand livre*, une phrase dit que le bouton *Retour* de la fiche mène à la liste. Le
    bouton lui-même, antérieur à la story, va aux *Issues à ouvrir* (P4, `enhancement`) (`70ea8c232`, fiche ci-dessus).
  - R1-4 : `startEdit` capture une génération que l'effet de l'AC-7 avance à chaque changement d'`id` ou de `lineId` ;
    une génération dépassée à la fin des lectures n'ouvre pas la saisie (`ef71f8318`).
  - R1-5 : `fadedKey` remis à `null` à chaque changement d'`id` (effet distinct) ; le retour sur 12|5 après 13 repart du
    fond soutenu (`92ec52619`).
  - R1-6 : le second `goto` d'`openEntry` dans un `try/catch`, l'échec tracé par
    `console.error('[GeneralLedgerView.openEntry]', err)`, comme `errorMessageOf` (`1f16bc3c1`).
  - R1-7 : deux tests — adresse déjà juste (un seul `goto`), premier `goto` rejeté (le second part) (`3d1ce6ce4`).
  - R1-8 : manuel, « ramène aux lignes de cette écriture sur ce compte, surlignées, la première au centre de l'écran, le
    curseur sur sa pièce » (`70ea8c232`).
  - R1-9 : choix le plus simple, la période corrigée par repli — `dateFrom <= dateTo` exigé, sinon l'exercice courant
    comme sans dates ; une seule journée reste cette journée (`8858503f4`).
  - R1-10 : contenu des deux conteneurs réindenté, blancs seuls (`git diff -w` vide) (`27a191506`).
  - R1-11 : deux tests à la page des Rapports — changement d'exercice (plus de rapport ni d'icône ; régénéré, la période
    du nouvel exercice) et mode cumulé après un rapport sur une période (l'exercice courant, non l'ancienne période) ;
    la liste des exercices est simulée pour la résolution de `{ today }`. La remise à nul de `projectExpensesPeriod` dans
    `fiscalYearChanged` n'est pas observable seule : elle accompagne celle de `projectExpenses`, et les deux ne
    s'écrivent qu'ensemble à la réponse (`e94d942fb`).
  - R1-12 : chemins de la fiche corrigés (`s56-dev2/56-5/`, `s56-dev2/captures/`) (ce commit).
  - **Preuve du rouge** (`s56-dev2/56-5/remed-p1/vitest-rouge.log`, quatre fichiers, avant le code) : 5 échecs, 194
    passés — R1-4, R1-5, R1-6, R1-9 rouges comme attendu ; le cinquième (R1-11, mode cumulé) était un défaut du test
    (aucun utilisateur connecté, `{ today }` non résolu), corrigé dans le test. R1-7 et R1-11 (changement d'exercice)
    verts d'emblée : tests de comportements déjà justes.
  - **Gates**, au commit `70ea8c232` (le manuel ; derniers commits de code `e94d942fb`, `61d26be88`, `8858503f4`, `92ec52619`, tous antérieurs aux gates — annoté à la revue P2, R2-2) : Vitest ciblé (six fichiers) 265/265 (`vitest-vert.log`) ;
    `front.sh` complet vert — `check` 0 erreur, 30 avertissements (autant qu'à `tete-1`, aucun dans un fichier touché),
    `lint-i18n-ownership` vert, `test:unit` 6156/6156 (346 fichiers ; +9 tests), build vert (`front/`) ; E2E
    `account-links.spec.ts` entier 16 passés, aucun échec, `axe` du Journal compris (`e2e-account-links/`) ; nextest
    `-p kesh-api -E 'binary(textes_coherents)'` 35/35 (`nextest-textes.log`). Journaux sous `s56-dev2/56-5/remed-p1/`.
    Statut laissé à `review` ; prochaine passe à décider par l'orchestrateur (le correctif touche la production).
- 2026-11-30 : **revue de code P2** (Sonnet, trois lentilles sur la remédiation, `…-revue-prompt-p2.md`) **0/0/0/3** :
  R2-1 réfuté à la lecture — `errorMessageOf` trace bien (`error-message.ts:66`, `console.error('[errorMessageOf]', err)`
  pour une erreur qui n'est pas une `ApiError`) : le commentaire de `GeneralLedgerView.svelte` dit vrai, inchangé ; R2-2
  (désignation du « dernier commit de code » de l'entrée P1, annotée) ; R2-3 (manuel, `.tex` seul : « le *Retour* du
  navigateur » dans les phrases de l'Epic 56 qui disaient « *Retour* ramène… », § *Écritures*, *Comptes bancaires*,
  *Règles d'affectation*, *Annuler un rapprochement*, *Postes ouverts* ; symptôme grepé : `\emph{Retour}` sans « du
  navigateur » ne reste qu'au titre du paragraphe d'introduction, qui le définit, à « Ce que *Retour* ne rend pas » qui
  le suit, et au § *Grand livre*, déjà précisé par la P1). Aucune ligne de code de production touchée par cette
  remédiation, aucun finding au-dessus de LOW : **revue de code terminée**. Tendance : P1 Opus 0/0/3/9 → P2 Sonnet
  0/0/0/3. Statut `done` ; la suite E2E complète se joue à la tête de l'epic.
- 2026-11-30 : **suite de la validation, V7-1, corrigée dans la story** (règle du mainteneur du 2026-11-27 : un point du
  périmètre se corrige dans la story plutôt que de s'ouvrir en issue). La vue d'une écriture amène la ligne de
  `?lineId=` au centre de l'écran à la fin de la navigation (`afterNavigate`, après le défilement de SvelteKit en haut
  de page) et l'écriture lue, dans un ordre ou dans l'autre ; le *Retour* du navigateur (`popstate`) ne centre pas. Le
  retrait de la P6 (AC-3, « Pas d'amenée à l'écran ») est levé ; le mécanisme n'est pas celui que la P4 avait mis en
  cause (`navigating`). Vitest : quatre cas (lien, écriture lue après la fin de la navigation, `popstate`, ligne
  absente), deux rouges avant le correctif ; E2E : écriture de 24 lignes, à l'ouverture et depuis la pièce du Grand
  livre. Manuel (§ *Grand livre*, « La pièce ouvre l'écriture ») et note de version complétés.
- 2026-11-30 : **passe ciblée des suites 8 et 9** (Sonnet) : S89-4 (LOW, tests : cas sans `lineId`, `lineId` seul qui
  change, d'une écriture à l'autre) et S89-5 (LOW : le centrage n'est consommé que par l'écriture de l'adresse,
  `entry?.id === id`) corrigés ; le détail est au Change Log de la 56-4.

