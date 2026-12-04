# Story 74-5 : lot sans risque des rapports (frontend)

Status: done

Epic : `_bmad-output/planning-artifacts/epic-74-nos-defauts.md`, § *74-5 — Lot sans risque des rapports (frontend)*.
Branche `story/74-5-lot-rapports`, partie de `epic/74-nos-defauts` à `5f61054f7` (kickoff).

**Dix issues**, toutes des tests, des commentaires, des textes ou du cosmétique dans `frontend/src/lib/features/reports/`,
`frontend/src/routes/(app)/reports/` et les liens soulignés : #1645, #1733, #1735, #1739, #1740, #1745, #1718, #1724,
#1725, #1736. Aucune règle métier, aucune route, aucune migration, aucun changement de contrat de l'API.

**Hors de la story** (fichier d'epic, décision du 2026-12-02) : l'infobulle « numéro — nom » des liens de compte est
**retirée** du lot, remplacée par la bulle d'information de la 74-4. Le `title` d'`AccountLink` et de `LedgerIconLink`
**ne change pas** ; aucune issue du lot ne l'exige.

## Story

En tant que mainteneur de Kesh,
je veux que les tests des Rapports éprouvent ce qu'ils nomment, que leurs textes se règlent par langue et que le
soulignement des liens soit tenu par une garde,
afin qu'une régression de la navigation, des justificatifs ou du style des liens rougisse un test au lieu de passer
en silence, et qu'un germanophone ou un anglophone lise ses propres guillemets et son propre ordre de mots.

## Vérification préalable (relevé au code de `epic/74-nos-defauts`, `5f61054f7`)

Chaque issue a été relue contre le code de la branche de l'epic avant d'écrire cette fiche. **Aucune n'est déjà
corrigée ni sans objet** :

| Issue | Ligne lue à `5f61054f7` | Constat |
|---|---|---|
| #1645 | `frontend/src/lib/features/reports/reports-grouping.test.ts:225` — `resolve(process.cwd(), '../crates/kesh-report/tests/fixtures/ouverture_par_niveau.json')` | toujours relatif au répertoire courant ; la table n'a aucun cas « niveau plus profond que le plan » à une profondeur éloignée (cas présents : `all`×1–4, 1×1–4, 2×1–4, 3×1–4, 20×19, 20×20) |
| #1733 | `frontend/src/routes/(app)/reports/reports-page-url.test.ts` — aucun test de l'AC-8 (a) ; aucun « 0 `goto` » au *Retour* ; AC-9 : un seul test (`:620`), sans le lien du menu ni le vidage du rapport analytique par une adresse | ouverte |
| #1735 | même fichier, `:1034-1049` (R-1, variante « un autre onglet ») et `:728-735` (AC-3) | ouverte |
| #1739 | `frontend/src/lib/features/reports/GeneralLedgerView.test.ts` — aucune occurrence d'`openFor` ni de `fetchEntryDocuments` | ouverte |
| #1740 | `reports-page-url.test.ts:594-618` — aucune assertion des exports avant le retrait ; ni « Hors exercice » ni « Cumulé » | ouverte |
| #1745 | `frontend/src/lib/features/reports/reports.api.ts:584-587` (le commentaire a glissé de `:643-645`, cité par l'issue) — « sortie inchangée à l'octet près » | ouverte |
| #1718 | `frontend/src/lib/features/reports/fiscal-year-menu.ts:153` — `` `« ${texte} »` `` | ouverte |
| #1724 | `frontend/src/lib/features/reports/entry-documents.ts:109-113` — `${kind} ${ref}` puis `${base} — ${fileName}` | ouverte |
| #1725 | `entry-documents.ts:120-125` → `pdfErrorMessage` (`frontend/src/lib/shared/utils/pdf-error.ts:41,49` : repli `invoice-pdf-error-generic`, « Erreur lors du téléchargement du PDF ») | ouverte |
| #1736 | aucun test ne lit la classe des liens hors d'`AccountLink`/`EntryLink` ; la garde de la 55-2 (AC-16) était un `grep` joué à la main | ouverte |

## Acceptance Criteria

Chaque critère nomme **la mutation qui doit le faire rougir** ; le Dev Agent Record dit, pour chacune, qu'elle a été
jouée et le test rouge relevé (ou pourquoi elle ne l'est pas).

### #1645 — table d'ouverture lue sans dépendre du répertoire courant (P4)

1. **AC-1.** `reports-grouping.test.ts` lit `ouverture_par_niveau.json` par un chemin résolu depuis le fichier de test
   (forme de `company-conflict.test.ts:86-90`, le `URL` de jsdom n'étant pas accepté par `readFileSync` :
   `resolve(dirname(fileURLToPath(import.meta.url)), '../../../../../crates/kesh-report/tests/fixtures/ouverture_par_niveau.json')`),
   non depuis `process.cwd()`. *Constat* : la suite passe lancée depuis `frontend/`
   (`npm run test:unit`) **et** avec un autre répertoire courant (depuis la racine du dépôt,
   `frontend/node_modules/.bin/vitest run --root frontend <fichier>` ; la commande exacte jouée et sa sortie vont au Dev Agent Record), et
   l'ancienne forme y échoue (preuve du rouge avant correction). Plus aucun `process.cwd()` dans ce fichier (`grep -n "process.cwd" reports-grouping.test.ts` vide).
2. **AC-2.** La table reçoit des cas « niveau plus profond que le plan, à une profondeur éloignée » : au moins
   `{ niveau: 20, profondeur: 1, ouvert: true }` et `{ niveau: 20, profondeur: 4, ouvert: true }` (le plan des tests le
   plus profond a cinq niveaux, `maxDepth: 5`). Le fichier garde son format (indentation d'un espace, clés `niveau`,
   `profondeur`, `ouvert`). Le test Rust qui lit la même table
   (`crates/kesh-report/src/groupes.rs:1267`, `est_ouvert_suit_la_table_partagee_avec_le_frontend`) passe sans
   modification. *Mutation* : une règle fausse loin du niveau (`depth < detailLevel && depth >= detailLevel - 2` dans
   `openByLevel`) → tous les cas d'avant restent verts (le plus éloigné est `20×19`), le cas neuf `20×1` rougit.
   *Preuve* : les deux cas neufs figurent dans les noms des tests Vitest exécutés (`niveau 20, profondeur 1 : ouvert`),
   et une mutation de la **table** (`ouvert: false` sur `20×1`) rougit **les deux** suites, Vitest et Rust.

### #1733 — tests manquants de la navigation par l'adresse (P3)

Dans `frontend/src/routes/(app)/reports/reports-page-url.test.ts` :

3. **AC-3 (AC-8 a de la 55-1a, lu après D16).** Le texte d'origine (« sa réponse s'affiche », sans seconde requête)
   est **caduc depuis D16** : relevé au code et à l'exécution le 2026-12-03 (test d'exploration jeté), le clic sur
   *Balance*, jamais affichée, lance sa requête (`loadActiveIfNeeded`, `+page.svelte:902-929`, `void generate()` à `:928`), qui **périme** celle du Compte de
   résultat (`invalidateInFlight`, « la dernière demande l'emporte », AC-21) ; le retour au Compte de résultat en lance
   une **seconde**. Ce comportement est voulu par D16 (le clic charge l'onglet) et n'est pas un défaut. Le test fixe
   l'AC-8 (a) **relu** : Compte de résultat suspendu, clic *Balance* (1 requête, réponse fournie par le test), clic
   Compte de résultat (2ᵉ requête, réponse au contenu distinct) ; la seconde réponse s'affiche ; la **première**,
   libérée **ensuite**, ne remplace pas l'écran (contenu de la seconde toujours présent, onglet *Compte de résultat*
   `aria-selected`). *Mutation* : la garde `mySeq === genSeq` retirée de l'acceptation d'une réponse (la ligne exacte est
   citée au Dev Agent Record) → rouge. L'écart avec le texte de la 55-1a est écrit dans un commentaire du test et au Dev
   Agent Record ; la fiche 55-1a, `done`, n'est pas récrite.
4. **AC-4 (AC-7 de la 55-1a, « 0 `goto` » au *Retour*).** Dans les tests AC-1 et AC-2 existants (`:208`, `:229`), ou dans
   un test neuf : `m.goto.mockClear()` juste avant `retour()`, puis *Retour* et *Suivant* vers des adresses dont le
   rapport est affiché → `m.goto` **non appelé**. Cas « en vol » : un *Retour* vers une adresse dont la demande **de
   l'adresse atteinte** est en vol (patron du test « AC-10 — une adresse égale à la clé en vol », `:987`, ou une
   construction équivalente) → 0 requête de plus, 0 `goto`. *Mutation* : la garde d'égalité de `writeUrl`
   (`+page.svelte:1179`) retirée → rouge.
5. **AC-5 (AC-9 de la 55-1a, lien du menu).** Page sur le Compte de résultat (clic sur son onglet, réponse arrivée), puis
   `naviguer('/reports')` (le lien du menu latéral) : onglet *Bilan* `aria-selected`, **0 requête** de plus pour le Bilan
   (repris de la mémoire), l'adresse normalisée en celle du Bilan de l'exercice par défaut. *Mutation* : l'onglet par
   défaut d'une adresse sans `tab` changé (ou l'adresse sans `tab` qui garde l'onglet courant) → rouge.
6. **AC-6 (AC-9, rapport analytique vidé par une adresse).** Rapport *Dépenses par compte analytique* généré sur
   l'exercice 2026 (patron du test `:567`), puis une **adresse** d'un autre exercice (`naviguer` vers une adresse du
   Bilan 2025, puis retour à l'onglet analytique par un clic, ou une adresse de l'onglet analytique avec des dates 2025 —
   la forme réellement prise par l'URL d'un onglet analytique est relevée au développement) : le rapport analytique est
   **vidé** (exports désactivés — assertion décisive, `hasProjectReport`, `+page.svelte:167` — et plus de
   `project-expenses-view`, `ProjectExpensesView.svelte:38` ; `report-content` reste rendu vide et ne prouve rien,
   `+page.svelte:1797-1840`, div à `:1806`), son compte (`project-report-project`
   = `5`) et son mode restent. *Mutation* : `fiscalYearChanged` qui ne vide plus `projectExpenses` → rouge.
7. **AC-7 (le test AC-9 existant, « passe par construction »).** Relevé à l'exécution le 2026-12-03 : la mutation
   « `fiscalYearChanged` périme toujours la demande en vol » (`invalidateInFlight()` sans condition, `:480`) laisse le
   test `:620` **vert**, parce qu'`applyUrl` pose la période (`setPeriod` → `syncMenu` → `fiscalYearChanged`,
   `:1206-1211`, `:486-489`) **avant** de lancer la demande (`loadActiveIfNeeded`). Le test n'est discriminant que
   contre la régression que l'AC-9 visait : un vidage **postérieur** à la demande. Au développement, jouer la mutation
   « P17 rétabli » — `fiscalYearChanged()` (périmant toujours) appelé depuis un `$effect` sur `selectedFiscalYearId`,
   donc après le `generate()` de l'adresse — **et** la mutation « ordre inversé dans `applyUrl` » (`loadActiveIfNeeded`
   avant `setPeriod`, avec `invalidateInFlight()` sans condition). Si le test rougit sous l'une ou l'autre, il est gardé,
   son commentaire nomme la mutation qu'il tue ; s'il reste vert, il est récrit pour qu'elles le fassent rougir. Le
   résultat va au Dev Agent Record.

### #1735 — deux tests de la 55-1b qui passent par un autre chemin (P3)

8. **AC-8 (R-1, variante « un autre onglet »).** La variante isole la garde de `writeUrlAtResponse`
   (`+page.svelte:660-665`) : l'onglet visé par la navigation a son rapport **en mémoire** (affiché auparavant), si bien
   que la navigation ne lance **aucune** requête et ne périme pas la redemande du Bilan. Le test asserte : 0 requête du
   Compte de résultat au moment de la navigation ; la redemande du Bilan, à sa réponse, est **acceptée** (preuve : un
   clic ensuite sur l'onglet *Bilan* montre le niveau 3 **sans requête**) ; l'adresse n'est **pas** réécrite.
   *Mutation* : la garde de `writeUrlAtResponse` retirée (les deux `return` des lignes 662-663 supprimés, `writeUrl`
   inconditionnel) → la variante rougit. *Mutation de contrôle* : la péremption à la navigation (l'ancien chemin) n'est
   plus nécessaire au vert — écrit au Dev Agent Record.
   La variante « dates dans deux exercices » est relue de même ; si elle passe aussi par la péremption, elle reçoit le
   même traitement, sinon le constat (ligne lue) va au Dev Agent Record.
9. **AC-9 (AC-3 de la 55-1b, `goto` compté par moment).** Le test `:728` compte les `goto` **par moment** : réponse du
   Bilan suspendue ; nombre de `goto` **avant** la réponse (normalisation de l'adresse), puis **après** la réponse. Le
   comportement réel est asserté tel quel (relevé du 2026-12-03 : le code l'émet à la normalisation — à confirmer au
   développement). L'écart avec le texte de l'AC-3 de la 55-1b (« 1 `goto` à la réponse ») est écrit au Dev Agent Record
   et dans un commentaire du test ; la fiche 55-1b, `done`, n'est pas récrite. **Si** le relevé montrait un défaut de
   comportement (deux `goto`, ou une adresse fausse entre les deux), il sort du lot et devient une issue demandée au
   rapport.

### #1739 — le clic sur l'icône des justificatifs du Grand livre (P3)

10. **AC-10.** `GeneralLedgerView.test.ts` (ou un fichier voisin `GeneralLedgerView.documents.test.ts`) : la ligne
    `lineId: 1, entryId: 70, hasDocuments: true` ; clic sur `ledger-entry-documents-1` → `fetchEntryDocuments` appelé
    **une fois, avec `70`** (l'écriture, non la ligne), le dialogue `entry-documents-dialog` ouvert, son titre « Justificatifs
    de l'écriture n° … » égal à l'`aria-label` de l'icône. Patron : `EntryDocuments.test.ts:124`. *Mutations* :
    `openFor(l.lineId, …)` → rouge ; `onOpen` qui n'appelle rien → rouge.

### #1740 — les exports avant un retrait (P3)

11. **AC-11.** Le test « revue P1-3 (AC-26) » (`reports-page-url.test.ts:594`) asserte que les deux exports
    (`project-report-export-pdf`, `-csv`) sont **actifs** avant la saisie des dates (sans quoi le « désactivés » d'après
    ne prouve rien). Le test attend `project-expenses-view` (et non `report-content`, rendu même vide,
    `+page.svelte:1797-1840`, div à `:1806`). *Mutation* : `disabled` des deux exports forcé (`+page.svelte:1708`, `:1717`, p. ex.
    `!hasProjectReport` remplacé par `true`) → dans ce test, seule l'assertion « avant » rougit (le test `:567`, à `:582`, et l'AC-13 rougissent aussi).
12. **AC-12 (« Hors exercice »).** Même chemin, dates hors de tout exercice (p. ex. `2024-01-01` → `2024-06-30`) : rapport
    retiré, message `report-needs-one-fy`, aucune requête, exports désactivés. *Mutation* : `menu.kind !== 'fy'` remplacé
    par `menu.kind === 'multiple'` → rouge.
13. **AC-13 (« Cumulé »).** Mode *Cumulé depuis l'origine* : le rapport n'est **pas** retiré quand les dates des champs
    sont dans deux exercices (menu et dates masqués, `+page.svelte:963-969`) — rapport affiché, exports actifs. Le
    chemin exact (dates saisies en mode Exercice puis passage en Cumulé et *Générer*, ou autre) est relevé au
    développement. *Mutation* : la condition `projectMode === 'fiscal_year'` retirée de `hiddenByMenu` → rouge.

### #1745 — commentaire de `ledgerHref` (P4)

14. **AC-14.** Le commentaire de `ledgerHref` (`reports.api.ts:584-587`) borne « inchangée à l'octet près » aux appels
    dont les deux dates sont renseignées, et dit ce que devient une date vide (relevé au code de `buildReportSearch` :
    paramètre omis, ou écrit vide — la forme réelle est citée ; une date vide retire aussi `entryId`,
    `reports-url.ts:183`). Aucun code ne change. *Constat* : les tests de `ledgerHref` sont dans `reports-url.test.ts`
    (`:97-108`, `:253-258`) ; s'il n'y a pas de cas « date vide », un cas y est ajouté qui fixe la sortie réelle
    (relevé, non décidé), `entryId` compris.

### #1718 — guillemets du nom d'exercice par langue (P4, `bug`)

15. **AC-15.** `enTetePeriode` ne met plus de guillemets dans le code : une partie d'un exercice **au nom saisi** rend une
    clé neuve `reports-nav-heading-part-named` avec l'argument `name` (le nom seul) ; la partie d'un exercice au nom par
    défaut garde `reports-nav-heading-part` et `fiscalYear` (les années). Le type `EnTete` reçoit la variante neuve,
    `ReportPeriodHeading.svelte` un appel **littéral** de plus (règle de la garde i18n-keys, commentaire `:31`). La
    clé neuve, dans les quatre locales, porte les guillemets de la langue :
    - fr-CH : `Du { $from } au { $to } (partie de l’exercice « { $name } »)` (espaces comme le code d'avant) ;
    - de-CH : `Vom { $from } bis { $to } (Teil des Geschäftsjahres «{ $name }»)` (usage dominant du catalogue pour un nom
      saisi, `«{ $bank }»`, `de-CH/messages.ftl:278` ; 48 lignes à `«{ $` contre 18 à `„{ $`) ;
    - it-CH : `Dal { $from } al { $to } (parte dell’esercizio «{ $name }»)` ;
    - en-CH : `From { $from } to { $to } (part of fiscal year “{ $name }”)`.
    `fiscal-year-menu.test.ts:118-124` est récrit : `{ key: 'reports-nav-heading-part-named', args: { name: 'Compta TVA', … } }`.
    Plus aucun `«` dans `fiscal-year-menu.ts` hors commentaires. *Mutation* : la branche « nom saisi » rendue avec
    `reports-nav-heading-part` → rouge.

### #1724 — libellé d'un justificatif réglé par langue (P4, `bug`)

16. **AC-16.** `entryDocumentItemLabel` assemble le libellé par **deux messages Fluent à variables** :
    `reports-nav-documents-item = { $kind } { $number }` et
    `reports-nav-documents-item-file = { $kind } { $number } — { $fileName }` (quatre locales ; l'ordre et la ponctuation
    se règlent par langue). `kind` est le libellé du genre (`entryDocumentKindLabel`), `number` le numéro ou `#<id>`.
    Les sorties d'aujourd'hui sont inchangées en français (test `EntryDocumentsViewer.test.ts:105` vert sans
    modification). Un test unitaire neuf, avec un `i18nMsg` simulé qui rend la **clé**, prouve que la clé à variables est
    employée (et non la concaténation). *Mutation* : retour à `` `${base} — ${doc.fileName}` `` → le test neuf rougit.
    Un nom de fichier qui contient `$&` ou `{ $x }` est rendu tel quel — un cas de test qui emploie le **vrai** `i18nMsg`
    (`i18n.svelte.ts:19-27`, catalogue vide, donc le repli), non le simulacre des tests de la visionneuse, qui passerait
    par construction.

### #1725 — message d'erreur propre à la lecture (P4, `bug`)

17. **AC-17.** Dans la visionneuse des justificatifs, une erreur d'API sur une facture ou un avoir dont le code **n'a pas
    de message propre** affiche « Le document n’a pas pu être affiché. » (clé neuve
    `reports-nav-documents-error-generic`, quatre locales), et non « Erreur lors du téléchargement du PDF ». Les codes
    nommés gardent leur message (`410 INVOICE_PDF_GONE` : le message du serveur, test `EntryDocumentsViewer.test.ts:189`
    vert sans modification ; `INVOICE_NOT_VALIDATED`, `PDF_GENERATION_FAILED`, `NOT_FOUND`… : leur clé). Mise en œuvre
    **sans copie et sans site i18n non résolu** : `pdfErrorMessage(err, generic?: string)` reçoit un texte de repli
    **déjà résolu** ; l'appelant le résout par un appel **littéral** — dans `entry-documents.ts`,
    `i18nMsg('reports-nav-documents-error-generic', 'Le document n’a pas pu être affiché.')` (apostrophe courbe, la
    même dans le repli et dans fr-CH, garde `i18n-repli-divergent-actif.test.ts`) —, si bien que la clé est
    relevée par la garde B et ses voisines, et que `sitesNonResolus` ne bouge pas. Sans le second argument, rien ne
    change pour les fiches facture et avoir (`invoices/[id]`, `credit-notes/[id]`), dont les tests passent sans
    modification. Le repli s'applique au code inconnu ; le cas non-`ApiError` ne passe pas par `pdfErrorMessage` dans la
    visionneuse (`entry-documents.ts:124`) et reste celui de `DocumentPreview`. *Mutations* : le second argument ignoré
    → le test neuf de la visionneuse rougit ; le repli appliqué aussi aux codes nommés → le test `410` ou un test neuf
    d'un code nommé (`PDF_GENERATION_FAILED`) rougit.

### #1736 — la garde du soulignement léger (P3)

18. **AC-18 (garde par inventaire).** Un Vitest (`frontend/src/lib/shared/navigation/link-class.test.ts`) lit, dans le
    **balisage** des fichiers `.svelte` de `frontend/src` (blocs `<script>` et commentaires HTML masqués, balises sur
    plusieurs lignes comprises) :
    - toutes les balises `<a …>` (leur attribut `class`) ;
    - les balises `<AccountLink …>` et `<EntryLink …>` qui passent `linkClass=` (valeur littérale ou expression) ;
    et exige de chaque classe lue l'une des formes suivantes :
    - le jeton `underline` **sans variante** (pas seulement `hover:underline`) ;
    - une des constantes partagées (`{LINK_CLASS}`, `{LINK_UNDERLINE_CLASS}`), seules ou dans un gabarit ;
    - une **forme de bouton**, jeton **sans variante** : `bg-…` (hors `bg-transparent`, `bg-none`) ou exactement `border`
      / `border-<n>` (n ≥ 1) ;
    - sinon, une entrée d'une **liste close d'exceptions** écrite au test (fichier, extrait discriminant, motif) :
      navigation (menu latéral `routes/(app)/+layout.svelte`, trois balises ; logos `AppBrand.svelte` et
      `routes/onboarding/+layout.svelte`), lien icône (chevron `journal-entries/+page.svelte`, exclu par la 55-2 ; icône
      de `LedgerIconLink`, `ICON_LINK_CLASS`), classe passée en propriété et lue à ses sites d'appel (`class={linkClass}`
      d'`AccountLink.svelte` et `EntryLink.svelte`, défaut `LINK_CLASS` tenu par leurs tests), `button.svelte`
      (`class={cn(buttonVariants…)}`, variante `link` tenue par l'AC-19), constante locale composée d'une constante
      partagée (`ACCOUNT_LINK_CLASS` d'`accounts/+page.svelte`, lue par le test).
    La garde **échoue fermée** sur toute expression de classe qu'elle ne sait pas lire (`class={cond ? … : …}`, variable
    hors des constantes nommées, `class:…`, `{...rest}`) tant qu'elle n'est pas une exception écrite. Une exception qui
    ne correspond plus à aucune balise fait rougir la garde (exception périmée). Le nombre de balises lues est asserté
    au-dessus d'un plancher (garde contre une lecture vide). Relevé du 2026-12-03 (script hors dépôt,
    `kesh-gate-logs/s74-5/anchors.mjs`, et passes de validation P1, P2) : quatorze `<a>` hors de la règle « souligné ou
    constante » (menu ×3, logos ×2, chevron, cinq en forme de bouton, `AccountLink`, `EntryLink`, `button.svelte`) ; des `linkClass=` littéraux soulignés (`LetteringGroupPanel`,
    `ProposalsPanel`, `OpenItemsTable`, `ExpensePieCard`, `RevaluationPanel`). L'inventaire exact est **recompté au
    développement** et sa sortie va au Dev Agent Record. **Angle mort écrit** : `<Button href variant="…">` — la garde
    ne lit pas la variante d'un `<Button>` ; les `<Button href>` sont aujourd'hui `variant="outline"` ou de la variante par
    défaut (bouton plein : `OnboardingDone.svelte:143`, `OnboardingDemo.svelte:48`, `ResetPasswordForm.svelte:121`) — relevé repris au développement.
    **Choix délibéré** : la garde accepte le jeton nu `underline` (plus de soixante-dix liens soulignés en plein, recomptés au développement) ; #1736
    dit « exige la classe partagée » : cette exigence est portée **par site** par l'AC-19, sur les sites du balayage ;
    les liens déjà soulignés en plein restent tels quels (55-2, AC-16 et R-7, question au mainteneur alors posée).
    **Racine des fichiers** lue depuis le fichier de test (`dirname(fileURLToPath(import.meta.url))`), non depuis le
    répertoire courant — la dépendance que #1645 corrige. **Constat** : le lien « Postes ouverts » du grand livre
    (`GeneralLedgerView.svelte:487-491`) garde `text-primary underline` — décision R-7 de la 55-2 (« liens déjà soulignés
    inchangés », test `GeneralLedgerView.test.ts:492`), non un écart.
19. **AC-19 (par site).** Les sites du balayage de la 55-2 portent la classe partagée, **site par site** : pour chacun des
    fichiers `ForgotPasswordForm.svelte`, `ResetPasswordForm.svelte`, `routes/login/+page.svelte`,
    `supplier-invoices/new/+page.svelte` (deux liens), `supplier-invoices/[id]/edit/+page.svelte`,
    `BankProfileList.svelte`, `invoices/[id]/edit/+page.svelte` (deux liens), le nombre de balises `<a>` dont la classe
    référence `LINK_UNDERLINE_CLASS` est égal au nombre écrit au test ; `ReportSelector.svelte` : le **bouton**
    « Exercice entier » (`<button>`, `:179-186`) porte `{LINK_CLASS}` ; `button.svelte` : la variante `link` vaut
    `` `text-primary ${LINK_UNDERLINE_CLASS}` ``. La liste des sites est **relevée au développement** depuis le code (le
    site `invoices/[id]/+page.svelte:979` de la fiche 55-2 a migré vers `invoices/[id]/edit`), avec sa sortie au Dev
    Agent Record. *Mutations* : `{LINK_UNDERLINE_CLASS}` remplacé par `hover:underline` dans `routes/login/+page.svelte`
    → AC-18 **et** AC-19 rouges ; une balise `<a class="text-primary hover:bg-muted">` ajoutée dans un fichier quelconque
    → AC-18 rouge ; `linkClass="text-primary hover:underline"` sur un `<AccountLink>` → AC-18 rouge.

## Tasks / Subtasks

- [x] **T0** — Relire chaque ligne citée ci-dessus contre la tête de `story/74-5-lot-rapports` ; écart → Change Log.
- [x] **T1** (AC-1, AC-2) — #1645 : chemin par `import.meta.url`, deux cas ajoutés à la table JSON ; preuve de lancement
      depuis la racine ; mutation de table jouée dans les deux suites.
- [x] **T2** (AC-3 à AC-7) — #1733 : tests neufs ou renforcés ; mutations jouées.
- [x] **T3** (AC-8, AC-9) — #1735 : variante R-1 isolée, `goto` par moment ; mutations jouées.
- [x] **T4** (AC-10) — #1739 : test du clic.
- [x] **T5** (AC-11 à AC-13) — #1740.
- [x] **T6** (AC-14) — #1745 : commentaire, éventuel cas de test.
- [x] **T7** (AC-15) — #1718 : clé neuve, type, en-tête, test, quatre locales.
- [x] **T8** (AC-16) — #1724 : deux clés neuves, fonction, tests.
- [x] **T9** (AC-17) — #1725 : repli facultatif de `pdfErrorMessage`, clé neuve, tests.
- [x] **T10** (AC-18, AC-19) — #1736 : garde Vitest.
- [x] **T11** — `sitesTotal` (et les autres valeurs de contrôle, `sitesNonResolus` inchangé attendu) de `frontend/src/lib/shared/i18n-keys.test.ts`
      **recomptés par la garde** (« expected N to be M »), jamais incrémentés à la main ; le commentaire de la valeur dit
      le périmètre (de la base de la branche à sa tête) et les sites ajoutés. `npm run lint-i18n-ownership` vert.
- [x] **T12** — Gates (ci-dessous) faits ; recette visuelle (faite à la revue de code) de l'en-tête « partie de l'exercice » d'un exercice renommé et de la
      liste des justificatifs (thème clair, `kesh-gate-logs/s74-5/`).

## Dev Notes

### Ce qui ne change pas

- Aucun texte visible en **français** ne change, sauf le message d'erreur de la visionneuse (#1725) : en-tête « partie de
  l'exercice « Compta TVA » » et libellés « Facture F-1 », « Document fournisseur FF-2026-004 — facture-mai.pdf »
  identiques.
- `title` d'`AccountLink` / `LedgerIconLink` : intacts (74-4).
- Les fiches facture et avoir gardent « Erreur lors du téléchargement du PDF » (c'est un téléchargement).
- Aucun fichier Rust modifié. La fixture `crates/kesh-report/tests/fixtures/ouverture_par_niveau.json` l'est (AC-2) :
  elle est lue par un test Rust de `kesh-report`, d'où nextest de ce crate. La 74-3 touche `kesh-report/src/` mais non
  cette fixture (fichier d'epic, *Fichiers et modules communs*) ; la seconde arrivée reprend l'autre.

### i18n

- Le frontend résout les messages **sans** sélecteurs Fluent : `i18nMsg(clé, repli, args)` remplace `{ $x }` dans le texte
  pré-résolu (`frontend/src/lib/shared/utils/i18n.svelte.ts:19-27`). D'où une **clé par forme** (#1718) et non un
  sélecteur.
- Quatre locales, même ensemble de clés (garde A, `kesh-i18n/src/loader.rs`, `parity_between_locales`) ; chaque clé
  neuve dans le bloc de la 55-1a / 55-3b de chaque catalogue (`reports-nav-…`), sans toucher aux blocs des autres
  stories de l'epic (74-1 à 74-4 écrivent ailleurs).
- Garde B (`frontend/src/lib/shared/i18n-keys.test.ts`) : chaque appel littéral compte un site ; `sitesTotal` se
  recompte (T11). Garde « un repli par clé » (`i18n-un-repli-par-cle.test.ts`) : le repli d'une clé est le même à tous
  ses sites.
- Gardes voisines que les clés neuves traversent : `i18n-entrees-a-variables.test.ts` (arguments du site ↔ `{ $x }` du
  repli ↔ quatre locales : `name`, `kind`, `number`, `fileName`), `i18n-repli-divergent-actif.test.ts` (le repli égale
  la valeur fr-CH), `i18n-libelle-en-dur.test.ts` (ses compteurs, si une fonction `*Label` ou `*Text` naît).
- Rust `crates/kesh-api/tests/textes_coherents.rs` : relu pour toute règle sur les clés `reports-nav-*` ou les guillemets ;
  nextest du workspace le joue.

### Tests de la page des Rapports

- Patron : `monter`, `suspendre`, `naviguer`, `retour`, `suivant`, `rechercheCourante`, `m.goto` qui écrit l'adresse
  (`reports-page-url.test.ts:1-150`, `page-url.test-helper.svelte.ts`).
- `getTrialBalance` est simulée en échec par défaut (`'non servi'`) : un test qui clique *Balance* lui donne sa propre
  implémentation.
- La garde R-1 : `writeUrlAtResponse` (`+page.svelte:652-665`) ; la péremption : `genSeq`, « la dernière demande
  l'emporte » (AC-21 de la 55-1a).
- Rapports analytiques : `fiscalYearChanged` (`+page.svelte:474-480`), `hiddenByMenu` (`:963-969`).

### Gates (prompt de la story)

- Ciblés pendant le travail : `npx vitest run <fichiers>`.
- Au dernier commit de code : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ;
  `cargo nextest` sur le workspace (`.ftl` et fixture Rust touchés) ; E2E partiel : les specs touchées,
  `account-links*.spec.ts` et les specs des rapports (`reports*.spec.ts`).
- Sous `scripts/mem-guard.sh` et `kesh-gate-logs/heavy.sh` ; cible cargo propre au worktree ; bases sur dev2 ou dev4
  seulement ; rien de lourd sous 6 Go de `MemAvailable`.
- Pas de boucle de revue de code : la story s'arrête en `review` (accord du mainteneur attendu).

### References

- Issues : textes dans le document des issues de l’epic, hors dépôt (`kesh-gate-logs/epic-74/`) (hors dépôt).
- Fiches 55-1a (AC-7 à AC-9), 55-1b (AC-3, R-1), 55-2 (AC-16), 55-3b (AC-4, AC-6), 46-7 (LOW-2).

## Change Log

- 2026-12-03 — Reprise de `epic/74-nos-defauts` (74-2, 74-4a, 74-4b fusionnées) dans la branche (`a3ef5ecb1`) : deux
  conflits, `sprint-status.yaml` (les lignes de l'epic gardées, celle de la 74-5 à `done`) et `sitesTotal` (côté de
  l'epic, **4139**, relevé par la garde : la revue de la 74-5 n'ajoute aucun site). La garde des liens reste verte
  après les changements d'`AccountLink`, `EntryLink` et `LedgerIconLink` de la 74-4 (exceptions inchangées). Gates
  ciblés : Vitest `src/lib/shared`, `src/lib/features/reports`, `routes/(app)/reports` — 79 fichiers, 1226 tests
  verts (`revue/apres-reprise-vitest.log`) ; `lint-i18n-ownership` PASS ; `cargo fmt --check`, `clippy --workspace
  --all-targets -D warnings` verts, nextest `kesh-i18n`, `kesh-report`, `textes_coherents` sur dev4 — 416 passés
  (`revue/apres-reprise-nextest.log`).

- 2026-12-03 — Gates de fin de boucle, au dernier commit de code (`eb9e89783` ; les commits suivants ne portent que la
  fiche et les prompts), journaux hors dépôt `kesh-gate-logs/s74-5/revue/` :
  - frontend (`final-front.log`, sous `mem-guard`) : `npm run check` 0 erreur, `lint-i18n-ownership` PASS,
    `npm run build` vert ; `test:unit` rejoué à la tête (`final-test-unit-tete.log`, `1dc1949b5`, code identique à
    `eb9e89783`) : **375 fichiers, 6608 tests** verts ;
  - `cargo nextest run --workspace --profile ci` sur dev4, base `kesh_745` recréée (`final-nextest.log`) : **7320
    passés, 20 ignorés** ;
  - E2E partiel, backend de la story sur dev4 (`final-e2e.log`) : `reports*.spec.ts` et `account-links*.spec.ts`,
    **63 passés, 1 échec** — `reports-balance-groupes.spec.ts:62` (cellules du groupe 19 lues vides) ; rejoué seul
    deux fois (`rerun-balance-1.log`, `-2.log`) : **vert les deux fois** — échec qui change d'identité d'un run à
    l'autre (`docs/testing.md` § *Les échecs attendus*), sur une spec et un code que la story ne touche pas ;
  - recette visuelle (thème clair), `captures/` : en-tête « partie d'un exercice au nom saisi » et message générique
    de la visionneuse, en français, allemand et anglais — « Du 01.01.2020 au 31.03.2020 (partie de l’exercice
    « Compta TVA ») », « Vom … bis … (Teil des Geschäftsjahres «Compta TVA») », « From … to … (part of fiscal year
    “Compta TVA”) » ; « Le document n’a pas pu être affiché. », « Das Dokument konnte nicht angezeigt werden. », « The
    document could not be displayed. » (spec jetable hors dépôt, `zz-recette-745.spec.ts`, copiée le temps du run puis
    retirée ; un premier run, backend lancé hors du worktree, avait servi le catalogue d'un autre arbre et n'est pas
    compté). Story `done`.

- 2026-12-03 — Revue de code P6 (ciblée sur `eb9e89783`, `74-5-lot-rapports-frontend-review-prompt-p6.md`) : 0/0/0/2.
  **Boucle de revue de code terminée** (P1 0/0/2/7 complète → P2 0/0/0/2 complète → P3 0/0/0/4 ciblée → P4 0/0/1/3
  ciblée → P5 0/0/0/2 ciblée → P6 0/0/0/2 ciblée ; passes complètes sur deux modèles alternés, passes ciblées sur deux
  autres alternés ; aucune ligne de code de production touchée par la revue — fichiers de test seulement). Sévérité :
  les deux MEDIUM de la P1 étaient d'origine ; le MEDIUM de la P4 est né de la remédiation (liste noire des jetons
  `bg-`), réglé en changeant de forme (liste blanche) plutôt qu'en l'allongeant une quatrième fois. Les deux LOW de
  la P6 restent **ouverts dans la story**, la règle interdisant à l'orchestrateur de remédier dès la sixième passe :
  L-1 (le plancher `PALETTE.size > 200` voit une lecture vide, non la perte d'une gamme) et L-2 (`olive`, `taupe`,
  `mist` sans cas de test ; seul `mauve` en a un). Sans effet sur la garde aujourd'hui : les fonds des liens du dépôt
  n'emploient aucune de ces gammes. Observation O-1 : les `restored-diff-status=1` de la section P5 du journal ont le
  sens écrit en tête de la section P4.

- 2026-12-03 — Revue de code P5 (ciblée sur `bf3938bc3`, `74-5-lot-rapports-frontend-review-prompt-p5.md`) : 0/0/0/2 —
  rien au-dessus de LOW. Les deux LOW, du périmètre, corrigés en un lot (fichier de test seulement) : L-1 (la palette
  de Tailwind 4.2.2 compte aussi `mauve`, `olive`, `mist`, `taupe`, lu dans `node_modules/tailwindcss/theme.css`) —
  la palette est désormais **lue** dans ce fichier (`PALETTE`), non recopiée, avec un plancher contre une lecture
  vide ; L-2 (cas `bg-white`, `bg-black/50`, `bg-gray-950`, `bg-mauve-500` admis, `bg-red-55` refusé ; mutations
  « palette ignorée » et « `white`/`black` retirés » rouges, journal `mutations-revue.log`, section « Revue P5 »).

- 2026-12-03 — Revue de code P4 (ciblée sur `3fd66c92e`, le lot de la P3, `74-5-lot-rapports-frontend-review-prompt-p4.md`) :
  0/0/1/3. M-1, prémisse lue dans Tailwind 4.2.2 (`node_modules/tailwindcss/dist/chunk-F4544Y4M.mjs`,
  `functional("bg", …)` : une valeur arbitraire non typée se range selon sa forme, `50%` en position, `10px` en
  taille, et seul le cas par défaut pose `background-color`) : la liste noire `BG_SANS_FOND` laissait passer
  `bg-[50%]` pour un fond — la **troisième** retouche de cette liste noire (P1 L-1, P2 L-1, P3 F1-F3), signe qu'elle ne
  converge pas. Remplacée par une **liste blanche** `poseUnFond` : palette à nuance, `white`, `black`, `current`,
  couleurs du thème lues dans `src/app.css` (`--color-<nom>`), valeurs arbitraires de couleur ; opacité `/n` admise ;
  tout le reste échoue fermé (dégradés `bg-linear-…`, images `bg-[url(…)]`, `bg-inherit` — L-2 et L-3 de la P4 réglés
  par là). Cas ajoutés : `bg-[50%]`, `bg-[10px]`, `bg-[url(/x.png)]`, `bg-linear-to-r`, `bg-inherit` refusés ;
  `bg-red-50`, `bg-primary/10`, `bg-[rgb(…)]` admis. C-1 : l'entrée P3 nomme son commit (`3fd66c92e`) ; le sens de
  `restored-diff-status=1` du journal est écrit dans le journal. Mutations (journal `mutations-revue.log`, section
  « Revue P4 ») : couleurs du thème ignorées, valeur arbitraire toute admise, retour à « tout `bg-` est un fond » —
  rouges. Fichier de test seulement.

- 2026-12-03 — Revue de code P3 (ciblée sur `0d3d5bff9`, `74-5-lot-rapports-frontend-review-prompt-p3.md`) : 0/0/0/4.
  Les quatre LOW, du périmètre, corrigés en un lot (`3fd66c92e`, fichier de test seulement) : F1 (`bg-[…]` : seules les valeurs
  arbitraires typées sans fond — `length`, `size`, `position`, `percentage`, `image`, `url` — sont refusées ;
  `bg-[#fff]` est un fond), F2 (`bg-current` peint `currentColor` : retiré des jetons sans fond), F3 (`repeat` en
  double dans la regex), F4 (mutations et Vitest journalisés : `kesh-gate-logs/s74-5/revue/mutations-revue.log` —
  les trois fichiers de test touchés par la revue, 12 tests verts à la tête ; treize mutations des passes P1 à P3,
  toutes rouges).

- 2026-12-03 — Revue de code P2 (complète, autre modèle, `74-5-lot-rapports-frontend-review-prompt-p2.md`) : 0/0/0/2.
  Axes déclarés : l'axe 8 (régressions de la remédiation P1) complet ; les axes 2 (navigation par l'adresse) et 6
  (manuel) lus en surface ou non exercés — exercés en profondeur par la P1, sur un code que la remédiation P1 ne touche
  pas (fichiers de test seulement : `link-class.test.ts`, `GeneralLedgerView.documents.test.ts`,
  `ReportPeriodHeading.test.ts`, commentaire de `sitesTotal`). LOW du périmètre corrigés en un lot : L-1 (`BG_SANS_FOND`
  : `bg-size-…`, `bg-position-…`, `bg-radial`, `bg-conic`, valeurs arbitraires `bg-[…]` refusés, mots ancrés à droite) ;
  L-2 (la lecture des balises extraite en fonction pure `lireBalises`, ses cas limites testés : `{...rest}` sur un
  `<a>`, `{linkClass}` et `{...props}` sur un composant, guillemets simples et `>` dans un attribut, trois niveaux
  d'accolades signalés) ; remarque 2 : angle mort `decoration-transparent`/`border-transparent` écrit en tête du test.
  Mutations jouées, rouges : `illisible` neutralisé, guillemets simples retirés de `TAG`, `size|position` retirés de
  `BG_SANS_FOND`. Gate ciblé après la remédiation P1 (`8a0746742`) : Vitest `src/lib/shared`, `src/lib/features/reports`,
  `routes/(app)/reports` — 1207 tests verts ; `cargo fmt --check` et `clippy --workspace --all-targets -D warnings`
  verts (`kesh-gate-logs/s74-5/revue/p1-fmt-clippy.log`). Aucun code de production touché.

- 2026-12-03 — Revue de code P1 (complète, `74-5-lot-rapports-frontend-review-prompt-p1.md`) : 0/0/2/7. Remédié, chaque
  prémisse lue au code : M-1 (la garde des liens échouait **ouverte** : `<AccountLink>`/`<EntryLink>` dont la classe
  passe par `{linkClass}` ou `{...}` ignorés comme « défaut », `link-class.test.ts:71` ; balise à trois niveaux
  d'accolades ou à `>` entre guillemets simples non lue, sans signal) — chaque ouverture `<a`, `<AccountLink`,
  `<EntryLink` du balisage doit être lue (test neuf), guillemets simples lus, `{linkClass}`/`{...}` illisibles donc hors
  de la règle ; M-2 (T12 coché sans recette visuelle ; rendu de l'en-tête non testé) — T12 décoché, test de rendu
  `ReportPeriodHeading.test.ts` (deux cas, partie d'exercice aux années et au nom saisi). LOW du périmètre corrigés dans
  le même lot : L-1 (`no-underline` refusé ; `bg-` sans fond — `bg-center`, `bg-clip-…`, `bg-opacity-…` — refusés),
  L-2 (une constante ne couvre plus une expression inconnue ni `no-underline`), L-3 (`{...rest}` sur un `<a>` :
  illisible), L-4 (titre du second test de `GeneralLedgerView.documents.test.ts`), L-5 (`i18n-keys.test.ts` : « relevé
  par la garde »), L-6 (« Exercice entier » ancré sur `data-testid="report-fy-whole"`), L-7 (titre du dialogue égal à
  l'`aria-label`, lu sur `[data-slot="dialog-title"]`). Mutations jouées, toutes rouges : `<a class="underline"
  {...rest}>`, `<AccountLink {linkClass} />`, `<a>` à trois niveaux d'accolades, `<a title='a > b'
  class='text-primary'>`, `class="{LINK_CLASS} no-underline"`, « Exercice entier » sans `{LINK_CLASS}`, branche
  `reports-nav-heading-part-named` retirée de `ReportPeriodHeading.svelte` ; `<a class='underline'>` reste vert
  (conforme). Aucun code de production touché.

- 2026-12-03 — Reprise de `epic/74-nos-defauts` (74-1 et 74-3 fusionnées) dans la branche (`de4037e79`) : un conflit,
  `sitesTotal`, les deux côtés gardés, 4114 + 2 (74-3) + 4 (74-5) = **4120**, confirmé par la garde. Gates ciblés
  rejoués : Vitest `src/lib/shared`, `src/lib/features/reports`, `routes/(app)/reports` — 77 fichiers, 1204 tests
  verts ; `lint-i18n-ownership` PASS ; nextest `kesh-i18n`, `kesh-report`, `textes_coherents` sur dev4 — 416 passés
  (`nextest-apres-reprise.log`).
- 2026-12-03 — Développement (`619cb07d0`) : les dix issues traitées, mutations jouées (Dev Agent Record) ; gates verts
  au dernier commit de code ; statut `review`. Pas de boucle de revue de code avant l'accord du mainteneur.
- 2026-12-03 — Validation P3 (ciblée sur `b8b80040b`, `74-5-lot-rapports-frontend-validation-prompt-p3.md`) :
  0/0/0/7. **Boucle de validation terminée** (P1 0/1/6/8 → P2 0/0/2/5 → P3 0/0/0/7 ; un modèle différent à chaque passe). Les sept LOW
  corrigés dans la fiche (citations `:86-90` et `:1797-1840`, portée de la mutation de l'AC-11, compte des liens
  soulignés, `ResetPasswordForm.svelte:121`, comptes de lignes allemands, apostrophe courbe) ; aucun code touché.
- 2026-12-03 — Validation P2 (complète, autre modèle, même prompt) : 0/0/2/5. Remédié : M-1 (AC-6 : `project-expenses-view`
  et non `report-content`, rendu vide), M-2 (AC-11 : mutation sur le `disabled` des exports) ; LOW L-1 (forme
  `fileURLToPath` de `company-conflict.test.ts`, racine de la garde des liens), L-2 (lignes `:480`, `:902-929`), L-3
  (quatorze ; jeton nu `underline` accepté, choix écrit), L-4 (apostrophe courbe), L-5 (précédent allemand). Aucune
  ligne de code de production touchée.
- 2026-12-03 — Validation P1 (complète, `74-5-lot-rapports-frontend-validation-prompt-p1.md`) : 0/1/6/8. Remédié :
  H-1 (AC-3 relue après D16, comportement relevé à l'exécution), M-1 (mutation de l'AC-2), M-2 (AC-4 : mutation sur la
  garde d'égalité de `writeUrl`, cas « en vol » de l'adresse atteinte), M-3 (AC-7 : mutation sans effet constatée à
  l'exécution, mutations « P17 rétabli » et « ordre inversé »), M-4 (AC-17 : repli résolu par un appel littéral, aucun
  site non résolu), M-5 (AC-18 : forme de bouton sans variante, garde fermée), M-6 (AC-18 : `linkClass=` lus) ; LOW L-1
  (`multiple`), L-2 (`reports-url.test.ts`, `entryId`), L-3 (vrai `i18nMsg`), L-4 (« Exercice entier » est un bouton),
  L-5 (cinq en forme de bouton ; « Postes ouverts » : R-7 de la 55-2, constat), L-6 (commande, import `resolve`), L-7
  (gardes i18n voisines), L-8 (angle mort `<Button href>` écrit).
- 2026-12-03 — Fiche créée (`ready-for-dev`), dix issues relues au code de `5f61054f7`, aucune déjà corrigée.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (contexte de la fiche), 2026-12-03.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/s74-5/` : `dev-notes.txt` (mutations), `gate-frontend.log`, `nextest.log`,
`e2e.log`, `e2e-backend.log`, `mut-1733b.log` ; scripts `mut.sh`, `nextest.sh`, `e2e.sh`, `anchors.mjs`.

### Completion Notes List

**T0.** Lignes relues à la tête de la branche (`559fa1351`, code identique à `5f61054f7`) : aucun écart avec la fiche.

**Sort des dix issues** — toutes **traitées** dans la story ; aucune déjà corrigée, aucune reportée :

| Issue | Sort | Preuve (mutation jouée → rouge) |
|---|---|---|
| #1645 | corrigée | ancienne forme lancée depuis la racine (`frontend/node_modules/.bin/vitest run --root frontend …`) : `ENOENT …/kesh-wt/crates/…`, aucun test ; nouvelle forme : 70/70 depuis `frontend/` et depuis la racine. Règle `depth >= detailLevel - 2` → 2 rouges (`20×1`, `20×4`) ; table `20×1` à `false` → Vitest rouge (Rust : ci-dessous) |
| #1733 | corrigée | garde `mySeq === genSeq` du Compte de résultat retirée → AC-8 (a) rouge ; garde d'égalité de `writeUrl` retirée → 8 rouges, dont les deux AC-7 neufs ; `fiscalYearChanged` sans vidage → 2 rouges (`:567` et l'AC-9 neuf) ; onglet par défaut `?? activeTab` → lien du menu rouge. Test `:620` : vert sous « `invalidateInFlight()` sans condition » (passe par construction pour elle : `applyUrl` pose la période avant la demande), **rouge sous « P17 rétabli »** (`$effect` sur `selectedFiscalYearId` qui périme) — gardé, commentaire qui nomme la mutation |
| #1735 | corrigée | garde de `writeUrlAtResponse` retirée → les deux variantes R-1 rouges. Relevé : avec l'ancienne cible (`L2` sur le Compte de résultat, affiché en `level=all`), la navigation **redemandait** le Compte de résultat (1 → 2) — c'était bien la péremption ; la cible prend désormais la présentation affichée. AC-3 : 1 `goto` à la normalisation, 0 à la réponse (écart avec la rédaction de la 55-1b, écrit au test) |
| #1739 | corrigée | `openFor(l.lineId, …)` → rouge ; `onOpen` vide → rouge |
| #1740 | corrigée | `disabled` du PDF forcé → 3 rouges (« avant » de P1-3, « Hors exercice », Cumulé) ; `menu.kind === 'multiple'` → « Hors exercice » rouge ; condition `projectMode === 'fiscal_year'` retirée → Cumulé rouge |
| #1745 | corrigée | commentaire borné ; cas neuf (`reports-url.test.ts`) : date vide **omise**, `entryId` omis avec elle |
| #1718 | corrigée | branche « nom saisi » rendue avec `reports-nav-heading-part` → rouge ; plus de `«` dans le code de `fiscal-year-menu.ts` |
| #1724 | corrigée | retour à la concaténation → rouge ; vrai `i18nMsg`, nom de fichier `prix $& { $kind }.pdf` rendu tel quel |
| #1725 | corrigée | second argument ignoré → 2 rouges ; repli appliqué à tous les codes → 2 rouges |
| #1736 | corrigée | `hover:underline` à la place de `{LINK_UNDERLINE_CLASS}` (login) → inventaire **et** par site rouges ; `<a class="text-primary hover:bg-muted">` → rouge ; `linkClass="text-primary hover:underline"` → rouge ; logo souligné (exception périmée) → rouge |

**Choix** (dans le sens de la fiche) : séparateur `—` dans `reports-nav-documents-item-file` des quatre locales (usage
dominant des catalogues : 330 à 337 « — » contre 1 à 10 « – ») ; inventaire d'exceptions de la garde des liens :
neuf entrées, douze balises (menu ×3, logos ×2, chevron, `AccountLink`, `EntryLink`, `button.svelte`,
`LedgerIconLink` ×2, `accounts/+page.svelte`). Aucun défaut de comportement révélé : aucune issue à ouvrir.

**i18n** : quatre clés neuves dans les quatre locales (`reports-nav-heading-part-named`, `reports-nav-documents-item`,
`-item-file`, `reports-nav-documents-error-generic`) ; `sitesTotal` **4114 → 4118**, relevé par la garde ;
`sitesNonResolus` inchangé ; `lint-i18n-ownership` vert.

**Gates au dernier commit de code** (`619cb07d0` ; `ddcacf3e2` ne porte que des comptes rendus et les deux prompts) :
- frontend (`gate-frontend.log`, place sans base de `heavy.sh`, sous `mem-guard`) : `npm run check` 0 erreur
  (30 avertissements, tous dans quatre fichiers que la story ne touche pas) ; `lint-i18n-ownership` PASS ;
  `test:unit` **374 fichiers, 6596 tests** verts ; `npm run build` vert ;
- `cargo nextest run --workspace --profile ci` sur `kesh-mariadb-dev4` (base `kesh_745` recréée, migrations et seed),
  cible cargo du worktree (`nextest.log`) : **7302 passés, 20 ignorés**. Un premier run, le même jour, partagé avec
  le nextest d'une autre story sur dev4, a rempli le tmpfs (918 bases `_sqlx_test`, « No more room in record
  file ») et n'est pas compté ; il a aussi révélé un défaut réel de la story, corrigé par `ddcacf3e2` : les deux
  prompts de validation citaient des chemins de la station (garde `aucun_chemin_de_station_dans_les_fichiers_versionnes`) ;
- mutation de la table partagée côté Rust : `ouvert: false` sur `20×1` → `est_ouvert_suit_la_table_partagee_avec_le_frontend` rouge ;
- E2E partiel (`e2e.log`), backend de la story sur dev4 (port 3745) : `reports*.spec.ts` et `account-links*.spec.ts`
  (onze fichiers ; aucune spec n'est touchée par la story) : **63 passés**, 0 échec.

**Recette visuelle** : non faite. Les seuls textes visibles qui changent sont l'en-tête « partie de l'exercice » d'un
exercice renommé en allemand, italien et anglais (le français est identique) et le message d'erreur de la
visionneuse ; les tests les fixent au texte près. Question au mainteneur : captures exigées avant la revue ?
*(Annoté le 2026-12-03, revue de code P1, M-2 : « les tests les fixent au texte près » était faux pour l'en-tête —
seuls la clé et les arguments d'`enTetePeriode` étaient testés, non le rendu de `ReportPeriodHeading` ; test de rendu
ajouté à la revue, `ReportPeriodHeading.test.ts`.)*

### File List

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `crates/kesh-report/tests/fixtures/ouverture_par_niveau.json`
- `frontend/src/lib/features/reports/entry-documents.ts`, `entry-documents.test.ts` (neuf)
- `frontend/src/lib/features/reports/EntryDocumentsViewer.test.ts`
- `frontend/src/lib/features/reports/fiscal-year-menu.ts`, `fiscal-year-menu.test.ts`, `ReportPeriodHeading.svelte`, `ReportPeriodHeading.test.ts` (neuf, revue P1)
- `frontend/src/lib/features/reports/GeneralLedgerView.documents.test.ts` (neuf)
- `frontend/src/lib/features/reports/reports-grouping.test.ts`, `reports-url.test.ts`, `reports.api.ts`
- `frontend/src/lib/shared/utils/pdf-error.ts`, `pdf-error.test.ts`
- `frontend/src/lib/shared/navigation/link-class.test.ts` (neuf)
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/routes/(app)/reports/reports-page-url.test.ts`
