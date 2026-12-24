# Story 114-5 : champ de compte, choix d'un contact, pagination (lot sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5) par `bmad-create-story`, sans interaction, dans le worktree `kesh-114-5`, branche `story/114-5-listes-de-choix`, partie de `origin/epic/114-nettoyage` (tête `12fb3148e`, kickoff de l'epic). Sources : fichier d'epic `_bmad-output/planning-artifacts/epic-114-nettoyage.md` (§ 114-5), notes de tri `kesh-gate-logs/e114/verif-E.md` (lignes 1935, 1168, 2063, 1238, 1170) et `verif-H.md` (1240, 1186), les sept issues relues (`gh issue view`, lecture seule) et **le code du worktree, lu aujourd'hui** (les numéros de ligne ci-dessous sont ceux de `12fb3148e`, non ceux des issues, qui sont périmés). **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge. Lot **sans risque** : attributs ARIA, un défilement, une garde de touche répétée, une condition d'affichage ; **aucune règle métier, aucune migration, aucun contrat d'API, aucun code d'erreur**. Release visée : v0.29.1.*

## Story

En tant qu'utilisateur de Kesh qui travaille au clavier ou avec un lecteur d'écran,
je veux que le champ de compte s'annonce comme une liste de choix et nomme l'option désignée, que l'option désignée reste visible dans les deux listes de choix, et que la pagination ne perde pas le curseur,
afin de choisir un compte, un client ou une page sans perdre de vue ce que je fais.

## Périmètre — décompte

Recompté depuis le fichier d'epic (§ *114-5-listes-de-choix*, 7 puces) : **7 issues, 5 fermes, 2 conditionnelles** ; 2 P3 (#1935 ferme, #2063 conditionnelle), 5 P4 ; 5 portent `bug` : 3 fermes (#1935, #1168, #1238 ; #1186 et #1240 portent `technical-debt`) et les 2 conditionnelles (#1170, #2063). **Sorties : aucune** (chaque constat a été retrouvé au code, ci-dessous). **Stories de correction : aucune** (aucune issue ne demande de changer une règle, une route ou un schéma).

| Issue | Prio | Nature | État au code (`12fb3148e`) | Décision |
|---|---|---|---|---|
| **#1935** | P3 | ferme | `AccountAutocomplete.svelte:594-595` : `aria-autocomplete="list"` et `aria-expanded={open}` sur l'`<Input>` sans `role` ; la liste `:704-707` est un `role="listbox"` **sans `id`** ; exclusion axe `tests/e2e/products-vat-disabled.spec.ts:92-97` (`.exclude('#form-revenue-account')`) **et** `tests/e2e/account-field-load-failure.spec.ts:78-82` (`.disableRules(['aria-allowed-attr'])`, que le fichier d'epic ne nomme pas). | retenue (§ 1) |
| **#1168** | P4 | ferme | `AccountAutocomplete.svelte:714-722` : `<li role="option">` sans `id` ; aucun `aria-activedescendant` sur le champ (`:573-605`). Modèles : `ContactPicker.svelte:66-68,334-336,356` et `VatCodeSelect.svelte:313-317`. | retenue (§ 1) |
| **#1238** | P4 | ferme | Aucun `scrollIntoView` dans `AccountAutocomplete.svelte` ni dans `ContactPicker.svelte` (grep vide dans les deux) ; listes bornées `max-h-60 overflow-auto` (`account-autocomplete-classes.ts:20-21`) et `max-h-64 overflow-auto` (`ContactPicker.svelte:346`). Modèle : `VatCodeSelect.svelte:187-194` (`scrollIntoView?.({ block: 'nearest' })`). | retenue (§ 2) |
| **#1186** | P4 | ferme | `AccountAutocomplete.svelte:373-377` : `showNoMatch` ne lit pas `active` (`:279-287`). `noMatchDraft` n'est posé que si `active.length > 0` (E4, `:490-493`) ; si `accounts` change ensuite sans laisser de compte proposable, `filtered` est vide et le message reste. Théorique aujourd'hui (aucun écran ne recharge la liste pendant la saisie). | retenue (§ 3) |
| **#1240** | P4 | ferme | `ContactPicker.svelte:222-225` : `results.length === 0` → `runSearch(...)` sans regarder `e.repeat` ; seule *Entrée* l'écarte (`:246-249`). La garde `searching` (`:218-221`) borne à une requête par aller-retour, non à une par geste : une flèche maintenue relance en série. | retenue (§ 3) |
| **#1170** | P4 | **conditionnelle** | `AccountAutocomplete.svelte:202-205` : `displayLabel` rend `labelOf(undefined) = ''` tant que `selected` (`:187`) est introuvable, donc pendant le chargement ; commentaire de l'exception `:500-502`. Le composant **n'a pas de prop de chargement** : il ne voit qu'une liste vide. | **Q1** |
| **#2063** | P3 | **conditionnelle** | `pagination.svelte:66` `disabled={offset === 0}`, `:75` `disabled={offset + limit >= total}` : le bouton qui avait le focus s'éteint, le focus retombe sur `body`. Employé par `invoices/+page.svelte:631`, `supplier-invoices/+page.svelte:456`, `payment-batches/+page.svelte:588` (sous un `fieldset disabled` quand la liste est figée) et `design-system/+page.svelte`. | **Q2** |

## Questions au Project Lead

- **Q1 — #1170, ce que montre un champ de compte pendant le chargement.** Condition du fichier d'epic : « le texte de chargement (décision de Guy) ». Options : (a) le champ montre « Chargement… » en gris (placeholder) ; (b) un indicateur visuel sans texte ; (c) l'identifiant interne (écarté : la 89-8 l'a retiré, il se prend pour un numéro de compte, `:197-200`). **Recommandation : (a)**, réglée ainsi : placeholder `i18nMsg('common-loading', 'Chargement…')` **quand `value !== null && accounts.length === 0 && !loadError`** — la clé `common-loading` existe dans les quatre locales (`crates/kesh-i18n/locales/fr-CH/messages.ftl:1256`, `de-CH:1179`, `it-CH:1179`, `en-CH:1179`) : **aucun catalogue ne change**, un site d'appel de plus (`sitesTotal`, § *Fichiers partagés*). La condition `accounts.length === 0` (et non `selected === undefined`) évite d'écrire « Chargement… » à demeure sur une valeur non résoluble dans une liste chargée. Si Guy refuse les trois, #1170 sort du lot et reste ouverte.
- **Q2 — #2063, où va le focus quand *Suivant* ou *Précédent* s'éteint.** Options de l'issue : l'autre bouton, la liste, la plage « 51–100 sur 120 ». **Recommandation : l'autre bouton de la pagination** (*Précédent* à la dernière page, *Suivant* à la première) : il reste dans la navigation, il est toujours actif après un changement de page, et la plage n'est pas focalisable (`<span role="status">`, `:57`). Cas rare écrit, non codé : si l'autre bouton est éteint lui aussi (`fieldset disabled` de la liste des lots figée, ou pagination qui disparaît parce que la liste tient désormais sur une page), le focus n'est pas déplacé. Si Guy ne tranche pas avant la coupure, #2063 sort du lot.
- **Q3 — fichiers touchés hors de la déclaration du kickoff.** Le passage à `role="combobox"` (#1935) **change le rôle par lequel les tests visent le champ de compte**. Le fichier d'epic déclare `AccountAutocomplete.svelte`, `ContactPicker.svelte`, `pagination.svelte` (c) et `products-vat-disabled.spec.ts` ; il faut en plus adapter, **sans toucher au code de production d'aucun autre module**, les fichiers de test listés au § 1 *Ondes sur les tests* (13 fichiers Vitest, 6 spécifications Playwright, en plus de `AccountAutocomplete.test.ts`). Aucun n'est nommé par une autre story de l'epic (vérifié contre le tableau *Fichiers et modules déclarés*). **Recommandation : accepter** ; c'est la conséquence directe du remède que l'issue demande, et les tests ne comptent pas comme modules (CLAUDE.md, § *La passe ciblée*). Alternative : sortir #1935 et #1168 du lot (le remède seul de #1168 tient sur un `textbox`, mais il laisse la violation axe).

## § 1 — #1935 et #1168 : le motif *combobox* complet

**État actuel** : `<Input>` (`:573-605`) porte `aria-autocomplete="list"`, `aria-expanded={open}`, sans `role`, sans `aria-controls`, sans `aria-activedescendant` ; la liste n'est rendue que si `open && !loadError && filtered.length > 0` (`:703`). `open` passe à `true` **au focus** (`:583-587`), même quand la liste est vide : sur un champ non touché qui porte un compte, `query` vaut le libellé affiché et `filtered` est vide (commentaire `:315-320`, C-36-1-10). Aujourd'hui, le champ dit donc `aria-expanded="true"` alors qu'aucune liste n'est montrée.

**Remède** (sur le modèle de `VatCodeSelect.svelte:299-317`, qui l'a déjà) :

1. `const listboxId = \`account-listbox-${uid}\`` et `const optionId = (id: number) => \`account-opt-${uid}-${id}\`` (le `uid` de `$props.id()`, `:147` ; jamais `crypto.randomUUID()`).
2. `const listeVisible = $derived(open && !loadError && filtered.length > 0)` : **source unique** de la condition `{#if}` de `:703` et de `aria-expanded`.
3. Sur l'`<Input>` : `role="combobox"`, `aria-expanded={listeVisible}`, `aria-controls={listeVisible ? listboxId : undefined}`, `aria-activedescendant={listeVisible && highlightIndex >= 0 && filtered[highlightIndex] ? optionId(filtered[highlightIndex].id) : undefined}` ; `aria-autocomplete="list"` reste. `<Input>` transmet `role` et les `aria-*` par `...restProps` (`components/ui/input/input.svelte`).
4. `<ul id={listboxId} role="listbox">` ; chaque `<li>` reçoit `id={optionId(acc.id)}`.
5. **Ne pas toucher** à `open` ni à la logique des touches (*Échap* lit `open`, `:431-436`) : la story change ce qui est **annoncé**, non ce que font les touches. **Relevé hors lot** : avec la liste invisible mais `open` vrai, le premier *Échap* est absorbé sans effet visible (`:431-434`) ; préexistant, à vérifier puis ouvrir en issue à la clôture (P4), non corrigé ici.

**Pourquoi `aria-expanded={listeVisible}` et non `{open}`** : axe exige `aria-controls` sur un *combobox* déplié, et refuse un `aria-controls` qui désigne un élément absent ; garder `{open}` ferait passer la violation de `aria-allowed-attr` à `aria-required-attr` ou `aria-valid-attr-value` au focus d'un champ non touché.

**Retrait des exclusions** : `products-vat-disabled.spec.ts:92-97` (le commentaire et `.exclude('#form-revenue-account')`) et `account-field-load-failure.spec.ts:78-82` (le commentaire et `.disableRules(['aria-allowed-attr'])`). En mode dégradé, le champ est `readonly` avec `role="combobox"` et `aria-expanded="false"` : valide.

**Ondes sur les tests (à adapter, sans affaiblir)** — inventaire relevé aujourd'hui, à recompter à l'étape 0 par les commandes données :

- *Rôle `textbox` → `combobox`* : `grep -rnE "ByRole\('textbox', \{ name: '(Compte|Compte de contrepartie|Compte d’arrondi|Compte de charge|Compte de produit)' \}\)" frontend/src frontend/tests` rend **24 sites dans 12 fichiers** (`JournalEntryForm.{a11y,account-info,assistant,create,duplicate,fx,partial-line,vat-frozen,vat}.test.ts`, `VatAssistant.test.ts`, `ManualMatchModal.test.ts`, `VatReturnSettlementPanel.test.ts` : 1+2+1+1+1+5+1+1+4+3+2+2 = 24), plus `VatAssistant.test.ts:142` (`{ name }` passé par l'assistant `pick`) et **29 lignes** `ByRole('textbox')` sans nom dans `AccountAutocomplete.test.ts` (`grep -c "ByRole('textbox')"`). Les autres sites `textbox` du dépôt visent d'autres champs (*Débit, ligne 1*, *Code*, *Nom*, écrans MCP et cours de change) : **ne pas y toucher**. Les assertions de nombre (`toHaveLength(2)`, `JournalEntryForm.vat.test.ts:347,351,1033`, `JournalEntryForm.fx.test.ts:174-177`) rougissent bruyamment si un site est oublié (0 trouvé) : elles ne passent pas à vide.
- *Sélecteurs CSS qui distinguaient le champ de compte du sélecteur de code TVA par l'absence du rôle* : `input[aria-autocomplete="list"]:not([role="combobox"])` — **6 sites dans 5 spécifications** (`fx-entries.spec.ts:374`, `journal-entry-vat-codes.spec.ts:90,370`, `vat-assistant.spec.ts:196`, `journal-entry-purchase-code-on-revenue.spec.ts:58`, `invoice-vat-codes.spec.ts:173`). Après le correctif ils ne trouvent plus rien. Remplacer par `input[aria-autocomplete="list"]:not([data-testid$="-vat-code"])` (`VatCodeSelect` pose `data-testid={champId}`, `champId = \`${idPrefix}-vat-code\``, `VatCodeSelect.svelte:89,317`) : **aucun changement de production**.
- *`aria-expanded` lu sur le champ de compte* : `GapTreatmentPanel.test.ts:158-170` attend `aria-expanded="true"` après une flèche sur un champ **non touché** dont la liste est vide (champ trouvé par `input[aria-autocomplete="list"]`, `:84-86`). Avec `listeVisible`, il lira `false` : adapter le test pour qu'une liste soit réellement montrée (taper un brouillon qui correspond, ou vérifier la présence du `listbox`), en gardant son objet (le premier *Échap* ne ferme pas le panneau).
- *Inchangés, à vérifier* : `InvoiceForm.test.ts:1271,1784,1914,2565` et `InvoiceForm.reverse-charge.test.ts:239,347` (`querySelector('input[role="combobox"]')`) visent le `ContactPicker`, premier *combobox* du formulaire (`InvoiceForm.svelte:1351`, avant `VatCodeSelect:1605` et `AccountAutocomplete:1682`) : l'ordre ne change pas. `supplier-invoice-vat-codes.spec.ts:311` compte les `[role="combobox"]` d'une ligne de facture fournisseur, qui n'emploie pas `AccountAutocomplete` (absent de `grep -rln AccountAutocomplete frontend/src`). `ContactPicker.test.ts:88` vise déjà `combobox`.

**Tests qui prouvent le correctif** (`AccountAutocomplete.test.ts`) :

- T1 (#1935) : `getByRole('combobox', { name: 'Compte' })` existe ; focus sur un champ vide avec comptes → `aria-expanded="true"` et `aria-controls` égal à l'`id` du `listbox` présent ; champ non touché portant un compte, focus → `aria-expanded="false"`, pas d'`aria-controls`. Rouge sans correctif (aucun *combobox*).
- T2 (#1168) : saisie `10`, `ArrowDown` → `aria-activedescendant` égal à l'`id` de l'option `aria-selected="true"` ; *Échap* → attribut absent. Rouge sans correctif (attribut absent, options sans `id`).
- E2E : `products-vat-disabled.spec.ts` et `account-field-load-failure.spec.ts` passent **sans exclusion** — rouges sans correctif (la violation `aria-allowed-attr` revient).

## § 2 — #1238 : l'option désignée reste visible

**Remède**, dans les deux composants, sur le modèle `VatCodeSelect.svelte:187-194` : un `$effect` qui lit l'index désigné (`highlightIndex` / `highlighted`) et, s'il désigne une option rendue, appelle `document.getElementById(optionId(...))?.scrollIntoView?.({ block: 'nearest' })`. `?.` sur la méthode : jsdom n'a pas `scrollIntoView` (motif déjà employé, `LineAttributesDialog.test.ts:207-212`). `nearest` : rien ne bouge si l'option est déjà visible. Ne rien faire quand l'index vaut `-1`.

**Tests** : dans `AccountAutocomplete.test.ts` et `ContactPicker.test.ts`, espion `Element.prototype.scrollIntoView = vi.fn()` (retiré en `afterEach`, modèle `LineAttributesDialog.test.ts`) ; trois `ArrowDown` → l'espion a été appelé avec `{ block: 'nearest' }` **sur l'élément de l'option désignée** (`mock.contexts` ou `mock.instances` = le `<li>` `aria-selected="true"`). Rouge sans correctif (jamais appelé).

## § 3 — #1186 et #1240

- **#1186** (`AccountAutocomplete.svelte:373-377`) : ajouter `active.length > 0` à `showNoMatch`. Test : comptes chargés, saisie `zzz`, *Entrée* → `account-no-match` visible ; `rerender({ accounts: [] })` → le message disparaît. Rouge sans correctif (le message reste). Le reste de la table E0–E5 (`:440-507`) est inchangé.
- **#1240** (`ContactPicker.svelte:222-225`) : dans `onArrow`, sur la branche `results.length === 0`, **ne pas relancer si `e.repeat`** (la liste s'ouvre, rien n'est désigné). Le premier appui (non répété) relance toujours (P4-2, test existant `ContactPicker.test.ts:425-434`). Test : réponse vide, attendre la fin de la recherche du focus, relever `listContactsMock.mock.calls.length`, `keyDown ArrowDown { repeat: true }` puis attendre → aucun appel de plus. Rouge sans correctif (un appel de plus). Aucun effet sur ce qui est désigné (l'issue le dit : coût en requêtes seulement).

## § 4 — conditionnelles (étape 0 du développement)

- **#1170** — condition : réponse de Guy à **Q1**. Si (a) : placeholder comme décrit en Q1, au calcul de `placeholder` (`:590-592`, après le cas `loadError`). Mettre à jour le commentaire d'E4-bis (`:500-502`, « exception préexistante d'E2, #1170 ») : le champ ne paraît plus vide, il dit qu'il charge. Test : `value: 1, accounts: []` → `placeholder === 'Chargement…'` (selon le simulacre d'`i18nMsg` du fichier) et `value === ''` ; `rerender({ accounts: COMPTES })` → libellé du compte. Rouge sans correctif. Le titre (`title`, `:580`) reste absent pendant le chargement.
- **#2063** — condition : réponse de Guy à **Q2**. Si l'autre bouton : dans `pagination.svelte`, `bind:ref` des deux `Button` (`components/ui/button/button.svelte:57` expose `ref = $bindable(null)`), un `$effect.pre` qui note quel bouton avait le focus avant la mise à jour, puis un `$effect` qui, si ce bouton est maintenant `disabled` et l'autre non, donne le focus à l'autre — motif déjà employé par `AccountAutocomplete.svelte:250-269` (bouton *Réessayer* qui disparaît). Un `onclick` qui attendrait le nouvel `offset` ne suffit pas : `supplier-invoices` change de page par la navigation (`navigate`, `:463`), donc plus tard. Test (`pagination.test.ts`) : `rendre(120, 50)`, focus sur *Suivant*, `rerender({ offset: 100 })` → `document.activeElement` est *Précédent* ; symétrique pour *Précédent* vers la première page. Rouge sans correctif. E2E : sur la liste des factures (`invoice-pagination`), *Suivant* jusqu'à la dernière page au clavier → le focus est sur *Précédent* (`toBeFocused()`).

## Critères d'acceptation

1. **AC1 (#1935)** : le champ de compte est un *combobox* ; `aria-expanded` vaut `true` si et seulement si la liste est montrée, et `aria-controls` désigne alors la liste ; les deux exclusions axe sont retirées et les deux spécifications passent (T1, E2E).
2. **AC2 (#1168)** : l'option désignée au clavier est annoncée par `aria-activedescendant`, absent quand rien n'est désigné (T2).
3. **AC3 (#1238)** : dans le champ de compte et dans le choix d'un contact, l'option désignée au clavier défile dans la vue (`block: 'nearest'`) (§ 2).
4. **AC4 (#1186)** : le message « aucun compte ne correspond » disparaît si plus aucun compte n'est proposable (§ 3).
5. **AC5 (#1240)** : une flèche maintenue sur une liste de contacts vide ne relance pas la recherche ; un appui simple la relance toujours (§ 3).
6. **AC6 (#1170, si Q1 tranche)** : un champ de compte qui porte un compte montre « Chargement… » tant que la liste des comptes n'est pas arrivée (§ 4).
7. **AC7 (#2063, si Q2 tranche)** : quand le bouton de pagination qui a le focus s'éteint, le focus passe sur l'autre bouton (§ 4).
8. **AC8** : aucun test existant n'est affaibli ; chaque site adapté (§ 1, *Ondes*) vise toujours le même champ ; le nombre de sites adaptés est recompté et écrit au Dev Agent Record.

## Tâches (tests d'abord)

- [ ] **0. Étape 0** : relire Q1, Q2, Q3 ; une conditionnelle sans réponse sort du lot (écrit au Change Log) ; recompter les inventaires du § 1 par leurs commandes.
- [ ] **1. #1935 / #1168** (AC1, AC2) : T1, T2 rouges ; le motif ; adapter les ondes (§ 1) ; retirer les deux exclusions.
- [ ] **2. #1238** (AC3) : tests à l'espion rouges ; `$effect` dans les deux composants.
- [ ] **3. #1186, #1240** (AC4, AC5) : tests rouges ; les deux gardes.
- [ ] **4. #1170** (AC6, si Q1) et **#2063** (AC7, si Q2).
- [ ] **5. Manuel** (`docs/manual/fr/`, `.tex` seulement, aucun PDF) :
  - #1935, #1168, #1186, #1240 : aucune règle visible nouvelle (annonce au lecteur d'écran, message, requêtes) ; rien à écrire, le constater au Dev Agent Record.
  - #1238 : rien à écrire (comportement attendu d'une liste, sans règle).
  - #1170 (si retenue) : une phrase, **une fois**, au chapitre *Écritures comptables*, § `sec:champ-compte-indisponible` (`ecritures-comptables.tex:4`, paragraphe « Si la liste des comptes… », `:25`) : pendant le chargement de la liste, un champ qui porte déjà un compte affiche « Chargement… » ; les autres chapitres y renvoient déjà (`facturation.tex:229`, `carnet-d-adresses.tex:158`, `comptabilite-multi-devises.tex:258`).
  - #2063 (si retenue) : une phrase, **une fois**, à `facturation.tex:63` (R463, *Précédent* / *Suivant* grisés) : au clavier, quand le bouton s'éteint, le curseur passe sur l'autre ; `factures-fournisseurs-et-paiements.tex:722-723` (même règle) y renvoie au lieu de la répéter. Angle mort à vérifier : `tracabilite-journal-d-audit.tex:106` décrit la pagination du journal d'audit, qui **n'emploie pas** le composant (absent de `grep -rln "components/ui/pagination" frontend/src`) : la phrase ne doit pas s'y appliquer.
  - Les documents pour l'utilisateur ne nomment que des numéros de release, jamais un epic.
  - **Grep du symptôme** sur tout le dépôt après chaque correction, la valeur et non la formulation : `#1935`, `aria-allowed-attr`, `not([role="combobox"])`, `#1170` (commentaire `:502`), `ByRole('textbox'` sur les noms de champ de compte ; puis code, tests, fiches, i18n des quatre locales, manuels (PDF aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
- [ ] **6. Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/e114/114-5/`) : (a) champ de compte d'une écriture, plan à plus de dix comptes proposables, quinze flèches vers le bas : l'option désignée visible en bas de la liste ; (b) choix du client d'une facture, cinquante contacts, même geste ; (c) si #1170 : un champ de compte portant un compte, liste retardée (route Playwright suspendue) : « Chargement… » ; (d) si #2063 : liste des factures à la dernière page atteinte au clavier, anneau de focus sur *Précédent*. Jointes au Dev Agent Record et au prompt de la revue de code.
- [ ] **7. Gates** (§ *Gates*).

## Gates

- **Front** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` (tous les tests Vitest : le composant est nommé par treize fichiers `.svelte`, dont onze l'emploient, `grep -rln AccountAutocomplete frontend/src --include=*.svelte`), `npm run build` — par `scripts/mem-guard.sh`.
- **E2E complet** au dernier commit de code (composants partagés), montage de `docs/testing.md` § *Prérequis Playwright local* ; « vert » = seulement les échecs attendus, jugés fichier par fichier.
- **Rust** : aucun code Rust ne change. **`textes_coherents`** (`cargo nextest run -E 'binary(textes_coherents)'`) **si un manuel change** (#1170 ou #2063 retenues).
- Aucune migration, aucun `kesh-db` : pas de gate complet Rust exigé par la story ; le gate de l'epic et celui de la release s'appliquent.

## Fichiers touchés

- **Production (3 modules du frontend)** : `frontend/src/lib/features/journal-entries/AccountAutocomplete.svelte` (`features/journal-entries`), `frontend/src/lib/components/invoices/ContactPicker.svelte` (`components/invoices`), `frontend/src/lib/components/ui/pagination/pagination.svelte` (`components/ui`, seulement si #2063). Sous la borne de la règle de splitting.
- **Tests** : `AccountAutocomplete.test.ts`, `ContactPicker.test.ts`, `pagination.test.ts` (si #2063), `products-vat-disabled.spec.ts` ; **et, sous Q3**, les ondes du § 1 : `JournalEntryForm.{a11y,account-info,assistant,create,duplicate,fx,partial-line,vat-frozen,vat}.test.ts`, `VatAssistant.test.ts`, `ManualMatchModal.test.ts`, `VatReturnSettlementPanel.test.ts`, `GapTreatmentPanel.test.ts`, `account-field-load-failure.spec.ts`, `fx-entries.spec.ts`, `journal-entry-vat-codes.spec.ts`, `vat-assistant.spec.ts`, `journal-entry-purchase-code-on-revenue.spec.ts`, `invoice-vat-codes.spec.ts`.
- **Manuel** (si #1170 ou #2063) : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, `facturation.tex`, `factures-fournisseurs-et-paiements.tex`.
- **Non touchés** : `sprint-status.yaml` (tenu par l'orchestrateur), CHANGELOG, PDF.

### Fichiers partagés avec les cinq autres stories (rédigées et développées en parallèle)

- **Catalogues i18n** (quatre locales) : **aucune clé neuve** si Q1 retient `common-loading` ; sinon, la clé neuve va dans le bloc de la 114-5, et un conflit se résout en gardant les deux côtés.
- **`sitesTotal`** (`frontend/src/lib/shared/i18n-keys.test.ts:1893`, 5736 à `12fb3148e`) : +1 si #1170 est retenue (un appel `i18nMsg` de plus). Le compteur **se recompte depuis la garde après chaque fusion** dans `epic/114-nettoyage` (« expected N to be M »), jamais par addition des fiches ; une ligne de commentaire au-dessus de la valeur, dans le style du fichier.
- **Interaction à surveiller** : la 114-4 (#1531) traite « Précédent / Suivant » en dur des pages Contacts et Utilisateurs ; si elle les passe au composant `Pagination`, la règle de #2063 s'y applique aussi, et la recette (d) se rejoue sur une de ces pages après la fusion.

## Angles morts assumés (cas rares, écrits, non codés)

- #2063 : si l'autre bouton est éteint aussi, ou si la pagination disparaît (liste tenant sur une page après un changement concurrent), le focus n'est pas déplacé.
- #1170 : une valeur posée qui n'existe pas dans une liste **chargée** non vide s'affiche vide, comme aujourd'hui (la liste des comptes est complète, D11 ; cas d'une donnée incohérente).
- #1238 : `block: 'nearest'` peut faire défiler la page englobante quand la liste dépasse le bas de l'écran ; c'est l'effet voulu.

## Notes de version

- Le champ de compte s'annonce aux lecteurs d'écran comme une liste de choix et nomme le compte désigné au clavier.
- Dans le champ de compte et le choix d'un client, le choix désigné au clavier reste visible dans la liste.
- Une flèche maintenue sur une liste de contacts vide ne relance plus la recherche à répétition.
- *(si retenu)* Pendant le chargement de la liste des comptes, un champ qui porte déjà un compte affiche « Chargement… » au lieu de paraître vide.
- *(si retenu)* Au clavier, quand *Suivant* ou *Précédent* s'éteint en bout de liste, le curseur passe sur l'autre bouton.
- Sans migration, sans changement de l'API.

## Hors périmètre

- Les autres stories de l'epic ; le comportement des touches du champ de compte (table E0–E5, *Échap*) ; la pagination propre au journal d'audit et aux pages qui n'emploient pas le composant ; le premier *Échap* absorbé sur une liste invisible (§ 1, issue à ouvrir à la clôture si confirmé).

## Dev Notes

- **À préserver** (invariants lus au code, à ne pas casser) : `displayLabel` dérivé de `value` (`:154-205`) ; `highlightIndex ≥ 0` si et seulement si un compte a été désigné (`:325-364`) ; *Entrée* ne choisit que l'option désignée, liste ouverte (`:467-473`) ; le clic dans la liste ne fait pas perdre le focus (`onmousedown` + `preventDefault`, `:716-719`) ; mode dégradé en lecture seule (`:379-383`, `:577`). Côté `ContactPicker` : `searchSeq` et l'abandon de la recherche (`:100-117`), désignation à l'arrivée de la réponse (`:181-190`).
- **Pas d'`id` passé par le parent dans les ids ARIA** : `id` (prop, `:99`) est celui du `<label for>` ; les ids de liste et d'options viennent de `$props.id()`, comme dans `ContactPicker` (`:44-48` contre `:66-68`).
- **Modèle le plus proche** : `VatCodeSelect.svelte` (même dépôt, même rôle, `listeVisible`, `aria-activedescendant`, `scrollIntoView`) ; ses tests (`VatCodeSelect.test.ts:41-60`) montrent comment vérifier rôle, `aria-expanded`, `aria-controls` et option désignée.
- **Tests qui prouvent moins** : pas d'assertion vraie par construction (ex. vérifier que `aria-controls` égale l'`id` qu'on vient de lire sur le même attribut) ; chaque test nouveau se voit rouge, correctif retiré, avant d'être déclaré (mutation remise puis fichier touché, pour que le binaire ne reste pas périmé).
- **Le story file n'affirme que ce qui a tourné.**

## Change Log

- 2026-12-24 — Fiche créée (Opus 5.5), `bmad-create-story` sans interaction. 7 issues : 5 fermes, 2 conditionnelles ; aucune sortie. Écart à la déclaration du kickoff : ondes de #1935 sur 19 fichiers de test (13 Vitest, 6 Playwright) et une seconde exclusion axe (`account-field-load-failure.spec.ts`) que le kickoff ne nommait pas — soumis en Q3.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
