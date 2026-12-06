# Story 89-8-champ-compte-mode-degrade : Quand la liste des comptes ne se charge pas, le champ de compte est en lecture seule, dit pourquoi et propose « Réessayer » : plus aucun nombre tapé ne devient un identifiant de compte (#1938)

Status: ready-for-dev

<!-- Fiche écrite par bmad-create-story le 2026-12-06 (Sonnet 5.5), sur `epic/89-corrections-p1-p2` à `7ff6c716e`. Aucune passe de validation encore : la première ne va pas à Haiku et n'est pas ciblée (CLAUDE.md, § Review Iteration Rule). -->

## Story

En tant que **comptable qui saisit une écriture, une ligne de facture ou la fiche d'un article pendant que le plan comptable ne se charge pas**,
je veux que **le champ de compte ne me laisse plus taper un nombre, me dise que la liste manque et me propose de la recharger**,
afin que **ce que je tape comme numéro du plan ne parte jamais comme identifiant interne d'un autre compte, et que les livres ne soient pas faussés sans signal**.

- Issue : [#1938](https://github.com/guycorbaz/kesh/issues/1938), **P1** (fausse les livres sans le dire). Milestone `v0.25.0`. **Epic 89**, fichier d'epic `_bmad-output/planning-artifacts/epic-89-corrections-p1-p2.md`.
- **Décision de Guy du 2026-12-06** : story 89-8 dans la v0.25.0 ; en mode dégradé, le champ passe en **lecture seule**, avec un message et un bouton « Réessayer » qui relance le chargement.
- **Story de correction** (une issue de comportement par story). **Aucune migration, aucun changement du serveur** (§ *Constats*, inventaire des chemins : aucun autre chemin ne transforme une saisie en `accounts.id`). Pas de changement du contrat de l'API.
- **Code de départ : `main`** (la 91-2 de l'Epic 91 n'y est pas ; § *Recoupement avec la 91-2*).
- Modules de production : **trois domaines du frontend** — `features/journal-entries` (le composant `AccountAutocomplete.svelte`, `JournalEntryForm`, `VatPurchaseAssistant`, `ConversionAssistant` et les trois pages `routes/(app)/journal-entries/…` qui chargent les comptes), `components/invoices` (`InvoiceForm.svelte`), `routes/(app)/products` — plus `kesh-i18n` (catalogues des quatre locales) et le manuel. **Quatre modules de production**, cinq avec le manuel : sous la borne (« plus de cinq » déclenche le signal) ; le refus d'enregistrement (D1-bis) touche les mêmes fichiers (`JournalEntryForm`, `ConversionAssistant`, `InvoiceForm`, `products/+page`), **aucun module de plus**, mais environ quatre points de code et quatre tests de plus. **Pas de signal de splitting** ; la variante de repli (point 4 des questions ouvertes de la 91-2, reprise ici) est décrite en § *Décisions*, D4.

## Constats relus au code (`7ff6c716e`, 2026-12-06)

### Le défaut

- `frontend/src/lib/features/journal-entries/AccountAutocomplete.svelte`, `handleInput`, l. 336-340 :
  ```ts
  if (loadError) {
      const n = Number(target.value);
      onSelect(Number.isFinite(n) && n > 0 ? n : null);
  }
  ```
  En mode dégradé (`loadError` vrai), tout nombre tapé part par `onSelect` comme **identifiant interne** (`accounts.id`, clé `AUTO_INCREMENT`), alors que l'utilisateur ne connaît que le **numéro du plan**. `Number()` aggrave : « 1e3 » donne 1000, « 0x10 » donne 16. Une saisie non numérique appelle `onSelect(null)` : elle **efface** le compte déjà posé d'une ligne.
- `displayLabel` (l. 185-189) affiche `String(value)` en mode dégradé : l'identifiant interne est montré à l'utilisateur, qui le prend pour un numéro de compte.
- Le `placeholder` (l. 530-531, clé `account-autocomplete-unavailable`, `messages.ftl:349`, quatre locales) invite à « saisir l'ID du compte ». L'avis de la page des articles (`products/+page.svelte:152-157`, clé `product-form-revenue-account-load-error`, `messages.ftl:3199` en fr-CH) dit que « le compte de produit devra être saisi par son identifiant ».
- Le serveur refuse un compte d'une autre société, inconnu, archivé ou non imputable, mais **accepte l'identifiant de tout autre compte actif et imputable** de la société : il ne peut pas savoir lequel l'utilisateur voulait (issue #1938, relevé de la validation de la 91-2).

### L'inventaire clos des appelants d'`AccountAutocomplete`

Relevé par `git grep -n "<AccountAutocomplete" -- frontend` sur `7ff6c716e` : **dix balises dans huit fichiers de production** (plus `AccountAutocomplete.test.ts`, `InvoiceForm.test.ts`, et `fx-account-filter-inventory.test.ts` qui n'emploie le nom que dans des chaînes de garde). Aucun appelant hors `frontend/` (`crates/` ne cite le composant que dans un commentaire, `products.rs:426`).

| # | Fichier : ligne | Passe `loadError` ? | Où les comptes se chargent (lieu de `loadError`) | Mode dégradé aujourd'hui | Après la story |
|---|---|---|---|---|---|
| 1 | `components/invoices/InvoiceForm.svelte:1279` (compte de produit d'une ligne, `allowClear`) | oui, `accountsLoadError` (l. 243) | `$effect` l. 244-258 (`fetchAccounts(true)`), échec → `accountsLoadError = true`, **jamais rechargé** | saisie libre ; un nombre devient `line.revenueAccountId` ; un texte non numérique efface le compte de la ligne | lecture seule ; le compte posé est gardé ; message + « Réessayer » qui relance `fetchAccounts(true)` |
| 2 | `features/journal-entries/ConversionAssistant.svelte:427` (compte d'une colonne) | oui (prop `accountsLoadError`, l. 64) | page `journal-entries/conversion/+page.svelte:46-56` (`load()`, `fetchAccounts(false)`) ; bouton « Réessayer » de la page déjà présent (`journal-entries-conversion-retry`) mais il ne s'affiche que si la société ou les exercices manquent (`contextLoadError`) | idem (`selectAccount(side, id)`) | idem ; `onRetry` relayé par l'assistant |
| 3 | `ConversionAssistant.svelte:498` (compte du frais) | oui | idem | idem (`setFee`) | idem |
| 4 | `features/journal-entries/JournalEntryForm.svelte:1043` (compte d'une ligne d'écriture) | oui (prop, l. 92) | pages `journal-entries/+page.svelte:143-166` (`loadFiltered`, `fetchAccounts(false)`, **avec les écritures et les projets**) et `journal-entries/[id]/+page.svelte:253-278` (`fetchAccounts(true)`, avec l'écriture) | `selectAccount(i, id)` : le nombre devient `line.accountId` | idem ; `onRetry` relayé vers les champs de ligne **et** vers `VatPurchaseAssistant` |
| 5 | `features/journal-entries/VatPurchaseAssistant.svelte:280` (compte de charge) | oui (prop, l. 31) | via `JournalEntryForm` (mêmes pages) | `chargeAccountId = id` | idem |
| 6 | `VatPurchaseAssistant.svelte:355` (contrepartie) | oui | idem | `counterpartyAccountId = id` | idem |
| 7 | `routes/(app)/products/+page.svelte:773` (compte de produit de l'article, `allowClear`) | oui (l. 108, 778) | `loadAccounts()` l. 138-158 (déjà isolée ; sur échec, un toast `notifyError` qui invite à saisir l'identifiant) | `formRevenueAccountId = id` ; l'article part avec cet identifiant, et **le compte de l'article se propage ensuite aux factures qui le reprennent** (#1938) | idem ; le toast ne parle plus d'identifiant |
| 8 | `features/reconciliation/ManualMatchModal.svelte:190` | **non** | `ReconciliationProposals.svelte:253-262` : échec → `accounts = []`, silencieux | `loadError` reste faux : liste vide, aucun nombre ne part (la saisie n'est jamais prise pour un identifiant) | **inchangé** (angle mort assumé, § *Angles morts*) |
| 9 | `features/reconciliation/TransactionSplitModal.svelte:406` | **non** | idem | idem | **inchangé** |
| 10 | `features/reconciliation/GroupSettlementModal.svelte:1052` (`allowClear`) | **non** | idem | idem | **inchangé** |

Constats de l'inventaire :

- Le mode dégradé n'est **atteignable que depuis les appelants 1 à 7** (cinq lieux de chargement : `InvoiceForm`, `journal-entries/+page`, `journal-entries/[id]/+page`, `journal-entries/conversion/+page`, `products/+page`). Les appelants 8 à 10 ne passent pas `loadError` : défaut `false`, jamais de saisie d'identifiant. **Aucun appelant ne passe `loadError` autrement que depuis un drapeau d'échec de chargement** (`git grep -n "loadError=" -- frontend/src --include=*.svelte` : sept lignes, les sept ci-dessus).
- Aucun appelant ne passe de `onRetry` (la prop n'existe pas) : **le geste « Réessayer » n'existe nulle part** ; la seule issue actuelle est de recharger la page, ce qui perd le formulaire en cours (fiche d'article, assistant TVA, écriture en saisie).
- **Les drapeaux se rafraîchissent déjà au rechargement de la page** : `journal-entries/+page` remet `accountsLoadError = false` à chaque `loadFiltered` réussi (l. 162) ; mais ce chargement relit aussi les écritures et les projets, ce qu'un « Réessayer » ne doit pas faire (il remplacerait la liste affichée, et pour `JournalEntryForm` il serait sans effet sur les données du formulaire).

### Les autres chemins où un nombre tapé devient un `accounts.id` (parti du symptôme, non d'une liste)

Symptôme cherché : une saisie (champ texte, paramètre d'URL) convertie en nombre qui nourrit un identifiant de compte. Relevé par `git grep -nE "parseInt\(|Number\(" -- frontend/src` filtré sur « account|compte », puis par `git grep -n 'type="number"'` filtré de même, puis par la recherche des `bind:value` de champs d'identifiant de compte :

- `parseInt` sur un compte : **0 occurrence**. `type="number"` sur un compte : **0 occurrence** (ceux de `settings/dunning` sont des jours et des montants).
- `Number(` sur un identifiant de compte, **tous lus à une source qui n'est pas une saisie libre** :
  - valeur d'un `<select>` natif (le choix d'une `<option value={a.id}>`, jamais un texte tapé) : `AccountCurrencyFields.svelte:68,71` et `fx-accounts.ts:123,181` (comptes de gain et de perte de change), `account-options.ts:189` et `accounts/+page.svelte:275` (compte parent), `accounts/groups/+page.svelte:130,278`, `mirror.ts:90,102` (compte miroir), `settings/dunning/+page.svelte:165` (compte des frais de rappel), `journal-entries/+page.svelte:283` (filtre par compte), `OpenItemsScreen.svelte:265` (postes ouverts) ; `SupplierInvoiceForm.svelte:1193` + `supplier-invoice-form.ts:216` (compte de charge d'une ligne de facture fournisseur : `<select bind:value>` sur `a.id`, valeur 0 = « Compte ») ;
  - paramètre d'URL : `query-helpers.ts:78` et `open-items.ts:53` (filtre en lecture seule ; entier strictement positif exigé, un identifiant inconnu rend une liste vide ; **n'écrit rien**).
- Le champ à saisie libre de compte est **donc `AccountAutocomplete` seul** ; le défaut n'a pas d'autre site. L'API REST et le serveur MCP prennent des identifiants par construction (clients programmatiques, hors périmètre). *Angle mort de la preuve* : un site futur qui convertirait une saisie en identifiant ne serait pas vu par ce relevé ; le test de garde de la § *Tests* (T7, un test d'inventaire) ferme la porte pour les balises `<AccountAutocomplete`.

## Décisions de conception

- **D1 — En mode dégradé, le champ n'accepte plus de saisie libre.** Quand `loadError` est vrai :
  - l'`<input>` porte `readonly` (focalisable, lu par les lecteurs d'écran, ne reçoit ni frappe ni collage) ; `handleInput` **remet d'abord `target.value = query` (la valeur affichée : le `bind:value` interne de `Input` garde sinon la frappe dans le DOM), puis sort**, sans toucher `draft` ni `open`, et **n'appelle jamais `onSelect`** (la branche `Number(target.value)` disparaît) ; le champ est vide : `displayLabel` ne rend plus `String(value)` et **l'identifiant interne ne s'affiche plus dans le champ** (la fiche de l'écriture, `journal-entries/[id]/+page.svelte:289`, garde son `#id` : il n'est pas saisissable, hors périmètre) ;
  - la valeur déjà posée est **gardée, jamais effacée** : aucun `onSelect` en mode dégradé, ni à la frappe, ni au départ du champ (`handleBlur` sort déjà en mode dégradé), ni par le bouton × (`showClear` gagne `&& !loadError`) ;
  - le `placeholder` dit « Liste des comptes indisponible » (clé `account-autocomplete-unavailable`, texte réécrit) ;
  - sous le champ, dans la région `role="status"` existante, le motif : « La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi et l'enregistrement est suspendu jusqu'à son chargement. » (`account-autocomplete-load-failed`), suivi, si une valeur est posée (`value !== null`), de « Le compte déjà choisi est conservé. » (`account-autocomplete-value-kept`) ; le champ le désigne par `aria-describedby` ;
  - **juste après** la région de statut (hors d'elle : une région vivante ne porte pas de contrôle), un bouton « Réessayer » (`account-autocomplete-retry`, `type="button"`) qui appelle la **nouvelle prop facultative `onRetry?: () => void`**. **Sans `onRetry`, le bouton n'apparaît pas.** Quand le chargement réussit, `loadError` repasse à faux : le bouton disparaît ; **s'il avait le focus, le champ le reçoit** (sans quoi le focus tombe sur `body`) ;
  - *Entrée* dans le champ en mode dégradé reste inchangée (l. 351, test `i.` existant : l'événement suit son cours) ; **c'est le formulaire qui refuse l'envoi** (D1-bis).
  - **Un motif et un bouton par champ** : une facture de plusieurs lignes en échec en affiche autant (autant de régions `role="status"`). Choix assumé, montré à la recette visuelle (capture « plusieurs lignes »).
  - **D1-bis — L'enregistrement est refusé tant que la liste des comptes n'est pas chargée.** *Décision de Guy du 2026-12-06 (Q-1, variante (a), motif « éviter les erreurs comptables »), qui **remplace** sa première décision (« le formulaire reste envoyable »)*, aux **trois écrans** où le champ peut passer en mode dégradé : écritures (assistants *TVA* et *Conversion* compris), factures, articles. Un *Réessayer* réussi débloque tout, **sans rien perdre de la saisie**. Le refus se pose en **deux points par écran**, le bouton et la fonction d'envoi, pour que ni le bouton, ni Ctrl+S, ni *Entrée* n'envoient rien (relevé au code de `main`) :
    | Écran | Drapeau | Point 1 : bouton | Point 2 : fonction d'envoi (atteinte par *Entrée*, Ctrl+S, relances) |
    |---|---|---|---|
    | Écriture (`JournalEntryForm.svelte`) | prop `accountsLoadError` (l. 140) | `disabled={!canSubmit}` (l. 1510) | `canSubmit` (`$derived.by`, l. 646-657) gagne `if (accountsLoadError) return false;` : il porte `handleSubmit` (l. 689 `if (!canSubmit) return;`), le raccourci Ctrl+S (l. 919 `if (canSubmit) handleSubmit();`) et la relance `fetchMissingMonth` (l. 511, qui appelle `handleSubmit`). **Aucun `<form>`** : *Entrée* n'envoie rien ici. |
    | Conversion (`ConversionAssistant.svelte`) | prop `accountsLoadError` (l. 64) | `disabled={plan.kind !== 'ready' \|\| submitting \|\| !canSendFrom(phase)}` (bouton du bloc `showSubmit`, l. 677-690) : ajouter `\|\| accountsLoadError` | `submit()` (l. 291-294) : `if (accountsLoadError \|\| plan.kind !== 'ready' \|\| …) return;` |
    | Facture (`InvoiceForm.svelte`) | `accountsLoadError` (l. 243, posé l. 251) | bouton `type="submit"` (`data-testid="create-invoice-button"`, `disabled=…` l. 1415) : ajouter `\|\| accountsLoadError` | `onSubmit` (l. 780, branché sur `<form onsubmit>` l. 992 : *Entrée* y passe) : refuser **avant** `submitting = true` (l. 793), sans erreur 500, en `showClientError` du message |
    | Article (`products/+page.svelte`) | `accountsLoadError` (l. 108, posé l. 142 et 146) | bouton `type="submit"` (l. 809, `disabled={formSubmitting \|\| !!formValidation}`) : ajouter `\|\| accountsLoadError` | `submitForm()` (l. 397, branché sur `<form onsubmit>` l. 686 : *Entrée* y passe) : refuser en tête |

    **Autres boutons qui enregistrent depuis ces écrans** (relevé) : (i) `confirmDuplicate` de `JournalEntryForm` (l. 751-757) et celui de `ConversionAssistant` (l. 326-330) renvoient le **corps déjà formé** d'un envoi parti avec une liste chargée (le drapeau ne passe à vrai qu'à un chargement, jamais après un envoi) : **non gardés**, hors périmètre ; (ii) `fetchMissingMonth` (l. 511) passe par `handleSubmit` : couvert ; (iii) `VatPurchaseAssistant` n'enregistre rien (il pose des lignes dans le formulaire) : aucun refus à y poser ; (iv) le bouton *Valider* d'une facture déjà créée (`invoices/[id]`) agit sur une facture enregistrée, sans champ de compte : hors périmètre ; (v) aucun autre bouton d'enregistrement dans les quatre écrans.
    **Chargement initial** (d'après le code actuel) : le refus se fonde sur l'**échec** (`accountsLoadError`), non sur l'attente. Les deux pages d'écritures n'affichent `JournalEntryForm` qu'une fois `loading` retombé (`journal-entries/[id]/+page.svelte:602,610` ; liste l. 609), c'est-à-dire **après** que `Promise.allSettled` a fixé `accounts` et `accountsLoadError` : pas de fenêtre. La page de conversion n'a pas de fenêtre au-delà de son propre état de chargement. `InvoiceForm` (`$effect` l. 244-258) et la page des articles (`loadAccounts`, l. 138-158) affichent leur formulaire **pendant** que les comptes arrivent (`accounts = []`, drapeau faux) : cette fenêtre, brève, laisse aujourd'hui un champ vide et aucun compte tapé ne peut partir (la liste vide ne propose rien ; une valeur déjà posée sur une ligne de facture existante est conservée) ; **le plus simple qui ne laisse pas enregistrer de comptes invisibles** : le refus ne regarde que l'échec, et la fenêtre de chargement reste telle qu'elle est (aucun drapeau « en cours » de plus). Si Guy veut le refus aussi pendant le chargement, c'est un drapeau `accountsLoaded` de plus aux deux écrans : à demander.
    **Le message** : le motif existant sous le champ (`account-autocomplete-load-failed`) dit désormais aussi que l'enregistrement est suspendu (§ *Textes*) ; le bouton désactivé ne porte pas de second texte. Pour la facture, `showClientError` du refus de `onSubmit` reprend la même clé.
- **D2 — Aucun brouillon ne survit à un changement de mode.** Le brouillon (`draft`) se jette à **chaque** changement de `loadError`, dans les deux sens (un effet qui suit `loadError`, remet `draft = null`, `highlightIndex = -1`, `noMatchDraft = null`). Sinon un champ où l'on tapait « zzz » au moment où la liste échoue resterait lisible et en lecture seule, montrant un texte qui ne correspond à rien. (C'est la partie de la 91-2 D2 / #1085 que D1 rend nécessaire ; § *Recoupement*.)
- **D3 — « Réessayer » relance le seul chargement des comptes**, chez chaque parent qui passe `loadError`, avec **le même appel `fetchAccounts(...)` que le chargement initial du lieu** et le même drapeau : succès → `accounts` rempli, drapeau remis à faux, le libellé du compte gardé s'affiche ; échec → le drapeau reste vrai, le motif reste. Les cinq lieux :
  1. `InvoiceForm.svelte:243-258` : le `$effect` devient une fonction `loadAccounts()` appelée par l'effet et par `onRetry`, même garde `cancelled` à l'annulation du composant ;
  2. `journal-entries/+page.svelte` : une fonction `retryAccounts()` qui ne relit que `fetchAccounts(false)` (jamais les écritures ni les projets) et pose `accounts` et `accountsLoadError` ; relayée par `JournalEntryForm` (champs de ligne et `VatPurchaseAssistant`) ;
  3. `journal-entries/[id]/+page.svelte` : idem avec `fetchAccounts(true)` ;
  4. `journal-entries/conversion/+page.svelte` : idem avec `fetchAccounts(false)`, relayée par `ConversionAssistant` (ses deux champs) ;
  5. `products/+page.svelte` : `loadAccounts()` est déjà isolée ; elle devient `onRetry`.

  **D3-bis — Le relais ne peut pas être oublié.** Dans `JournalEntryForm`, `VatPurchaseAssistant` et `ConversionAssistant`, la prop de relais est **obligatoire** : `onRetryAccounts: () => void`. Un parent ou un relais qui l'omet est une erreur de `npm run check`, que la garde textuelle ne voit pas (elle ne lit que les balises `<AccountAutocomplete`). `AccountAutocomplete.onRetry` reste facultative (les trois dialogues de rapprochement ne passent pas `loadError`). Les tests existants qui montent ces trois composants reçoivent un relais factice.

  **Deux clics rapides** lancent deux chargements identiques ; le dernier écrit, sans effet sur les comptes : angle mort assumé (§ *Angles morts*), pas de compteur de séquence.
- **D4 — Variante de repli si Guy veut un seul domaine** (non retenue, proposée en question ouverte) : « Réessayer » seulement là où le parent est dans le domaine `journal-entries` ; `InvoiceForm` et la page des articles gardent la lecture seule et le motif, sans bouton, et le texte dit de recharger la page (le formulaire en cours se perdrait). Écartée parce que le retour d'un champ bloqué sans geste de reprise, sur la fiche d'article et la facture, ferait perdre la saisie.
- **D5 — Les textes** (quatre locales ; repli Svelte dans le composant et dans la page des articles ; § *Textes*). Le motif de la page des articles (`product-form-revenue-account-load-error`) se réécrit : plus aucune invitation à saisir un identifiant.
- **D6 — Le serveur ne change pas.** Un client qui envoie un identifiant existant le voit accepté, comme avant ; ce n'est pas un chemin de saisie de l'utilisateur (§ *Constats*).

## Critères d'acceptation

Chacun est testé, et **rougit sous la mutation indiquée** (§ *Mutations*).

- **AC1 — Lecture seule en mode dégradé.** `loadError: true` : le champ porte l'attribut `readonly` ; `input.value` vaut `''` (y compris avec `value: 5` : l'identifiant ne s'affiche pas) ; le `placeholder` est « Liste des comptes indisponible ». Des événements `input` forcés (`fireEvent` passe outre `readonly`) — « abc », « 7.5 », « 1e3 », « 3200 », « 0x10 », « ␠12␠ », blanc — **n'appellent jamais `onSelect`** et `input.value` **revient à `''`** (D1 : `handleInput` remet `target.value = query` avant de sortir). Joué **deux fois** : `value: null` et `value: 5`, par un harnais qui réinjecte `value` comme un parent. *Mutations M1, M2, M2-bis.*
- **AC2 — La valeur posée est gardée.** Avec `value: 5` en mode dégradé : `focus` puis `blur`, un clic sur le bouton × d'un champ `allowClear` (le bouton est **absent**), *Échap* et *Entrée* n'appellent jamais `onSelect`. *Entrée* : l'événement suit son cours (`defaultPrevented` faux, test `i.` existant, attente inchangée). *Mutations M2, M3.*
- **AC3 — Le message.** En mode dégradé, la région `role="status"` du champ contient « La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi et l'enregistrement est suspendu jusqu'à son chargement. » ; avec `value: 5` s'y ajoute « Le compte déjà choisi est conservé. », absent avec `value: null` ; le champ le désigne par `aria-describedby` (le nom accessible reste celui du champ). Hors mode dégradé : ni le message ni le `readonly`. *Mutation M4.*
- **AC4 — « Réessayer ».**
  - (a) *Composant* : le bouton « Réessayer » apparaît **seulement** en mode dégradé **avec** `onRetry` ; un clic appelle `onRetry` **une fois** ; sans `onRetry`, aucun bouton. `loadError` repassé à faux : plus de `readonly`, plus de motif, plus de bouton. Si le bouton avait le focus au moment où `loadError` repasse à faux, `document.activeElement` est le champ.
  - (b) *Chez chaque parent* (cinq lieux, D3 ; pour la page des écritures et celle d'une écriture, **les champs de ligne et ceux de l'assistant TVA**, chacun) : `fetchAccounts` simulé en échec au chargement, puis en succès au clic : le champ devient **utilisable** (plus de `readonly`, la liste s'ouvre à la frappe, le libellé du compte gardé s'affiche à la place du champ vide) et le motif disparaît ; `fetchAccounts` simulé en échec au clic aussi : le champ reste en lecture seule, le motif reste. **Un clic ne relit que les comptes** : sur `journal-entries/+page`, `fetchJournalEntries` et `listProjects` ne sont pas rappelés. *Mutations M5, M6.* Le déblocage (le bouton redevient actif **sans rien perdre de la saisie** : descriptions, montants, autres lignes) se vérifie dans chacun de ces tests. La **conversion** se teste dans un fichier neuf, `routes/(app)/journal-entries/conversion/conversion-page.test.ts` (`fetchAccounts` simulé : échec puis succès au clic) ; `ConversionAssistant.test.ts` ne prouve que le relais.
- **AC5 — Aucune saisie ne peut plus faire partir un autre compte, et rien ne s'enregistre tant que la liste manque (D1-bis).** Chez les trois écrans qui écrivent, **un test par écran** :
  - *Écriture* (`JournalEntryForm`, plus la page `journal-entries/[id]` pour l'édition) : avec `accountsLoadError: true` et un formulaire par ailleurs valide (deux lignes équilibrées), le bouton `journal-entry-submit` est **désactivé**, Ctrl+S n'appelle ni `createJournalEntry` ni `updateJournalEntry`, `fetchMissingMonth` n'envoie rien ; une frappe forcée « 3200 » n'appelle ni le rappel de sélection ni n'altère le compte de la ligne. `accountsLoadError` repassé à faux : le bouton est actif, Ctrl+S envoie, la charge utile porte les comptes posés (ou la valeur absente d'origine). *Mutation M10.*
  - *Conversion* (`ConversionAssistant.test.ts`) : plan prêt avec `accountsLoadError: true` : bouton désactivé, `submit()` n'envoie rien ; repassé à faux : l'envoi part. *Mutation M11.*
  - *Facture* (`InvoiceForm.test.ts`) : `fetchAccounts` en échec : `create-invoice-button` désactivé, *Entrée* dans un champ (envoi du `<form>`) n'appelle pas la création, le refus dit pourquoi ; après un *Réessayer* réussi, l'envoi part. *Mutation M12.*
  - *Article* (`products-page.test.ts`) : idem sur le bouton du formulaire et *Entrée*. *Mutation M13.*
  *Mutation M1.*
- **AC6 — Aucun brouillon ne survit (D2).** Champ à `value: 1`, liste chargée, « zzz » tapé ; `rerender({ loadError: true })` : `input.value` est `''` ; `rerender({ loadError: false })` : le champ affiche « 3000 — Ventes » (jeu d'essai de `AccountAutocomplete.test.ts:553-555` : `V3000 = acc({ id: 1, … })`, donc `value: 1`) et non « zzz ». Pas `value: 5` : aucun compte d'`id` 5 n'existe au jeu d'essai. *Mutation M7.*
- **AC7 — Accessibilité.** (a) *Vitest* : le bouton est un `<button type="button">` natif, atteignable à *Tab* **juste après** le champ, nom accessible « Réessayer » ; la région de statut est toujours présente et ne contient pas le bouton ; le champ en lecture seule reste focalisable. (b) *E2E* : axe-core **borné au champ, à son message et à son bouton** (`new AxeBuilder({ page }).include('<conteneur du champ de ligne>')`, patron de `products.spec.ts:78`), sans violation : aucune mesure n'existe sur la page de saisie entière (aucune spec `journal-entries*` ne lance axe-core), et le composant documente un défaut connu dans un voisin ; **toute violation préexistante hors du champ va en issue, elle ne se corrige pas ici** ; au clic réussi, le focus est sur le champ. *Mutations M8, M9.*
- **AC8 — Textes.** Les cinq clés (§ *Textes*) existent dans les **quatre** locales, avec leur repli dans le composant ; la garde `i18n-keys.test.ts` et `textes_coherents.rs` restent vertes ; **plus aucun texte du dépôt n'invite à saisir un identifiant de compte** (`git grep -niE "ID du compte|par son identifiant|Konto-ID|ID del conto|account ID|Kennung|identificatore|by its identifier|Autocomplétion indisponible"` sur `frontend/src`, `crates/`, `docs/manual/`, `website/`, `README.md` : 0 ligne relative au champ de compte).
- **AC9 — Manuel.** Voir § *Manuel*.
- **AC10 — Appelants sans `loadError` inchangés.** Les trois dialogues de rapprochement (appelants 8 à 10) se comportent comme avant : leurs tests existants restent verts, sans modification.

## Tests (rouges d'abord, constatés rouges sur la tête avant le correctif)

1. **Vitest, `AccountAutocomplete.test.ts`** (harnais `monter` à réinjection comme un parent) — le test existant « mode dégradé : le brouillon tapé reste affiché au `blur` (Story 35-7, AC1) » (l. 169-186) **encode le défaut** (`expect(onSelect).toHaveBeenCalledWith(7)`) : il se **réécrit** (AC1/AC2), il ne se contourne pas. À écrire : AC1 (deux fois, `value: null` et `5`), AC2, AC3, AC4a, AC6, AC7a. Le test `z.` (l. 1026-1035, message « aucun compte » effacé au passage en mode dégradé) et `i.` (Entrée) restent verts.
2. **Vitest, chez les parents** (AC4b, AC5) : un test par lieu de chargement, `fetchAccounts` simulé en échec puis en succès :
   - `InvoiceForm.test.ts` (`fetchAccounts` déjà simulé ; l. 135 et suiv.) ;
   - `routes/(app)/journal-entries/` (page liste) et `journal-entries/[id]/` (`journal-entry-page.test.ts` pour la seconde) ;
   - `routes/(app)/journal-entries/conversion/conversion-page.test.ts` (**fichier neuf** : la page charge les comptes et n'a aucun test ; `fetchAccounts` simulé, échec puis succès au clic) ; `ConversionAssistant.test.ts` pour le seul relais ;
   - `routes/(app)/products/products-page.test.ts` (l'avis réécrit : le texte ne contient plus « identifiant »).
   Les tests existants qui passent `accountsLoadError: false` (`JournalEntryForm.*.test.ts`, `VatPurchaseAssistant.fx.test.ts`) restent verts : la prop `onRetry` est facultative.
3. **Test d'inventaire (garde, AC5)** : dans `frontend/src/lib/features/accounts/` à côté de `fx-account-filter-inventory.test.ts` — ou dans `AccountAutocomplete.test.ts` —, un test qui lit les sources et exige que **toute balise `<AccountAutocomplete` qui passe `loadError=` passe aussi `onRetry=`** (cette garde textuelle ne voit que les balises `<AccountAutocomplete` ; **le relais des trois composants intermédiaires est tenu par le typage**, D3-bis), et inversement qu'une balise sans `loadError=` figure sur une liste fermée écrite au test (les trois dialogues de rapprochement, déclarés angle mort). Il échoue si un huitième appelant passe `loadError` sans geste de reprise. *Vérifier par une sonde positive que la garde voit les dix balises de l'inventaire* (leçon du pathspec muet : un contrôle vide se prouve par une sonde).
4. **E2E Playwright, fichier neuf `frontend/tests/e2e/account-field-load-failure.spec.ts`** (convention : `*.spec.ts`, son propre `seedTestState('with-company')`, patron de `product-revenue-account.spec.ts`) :
   - **Sélecteurs** : la garde KF-043 (`e2e-selecteurs-traduits.test.ts`, `docs/testing.md:319-326`) refuse un sélecteur sur un libellé français ; le motif et le bouton portent donc `data-testid="account-load-failed"` et `data-testid="account-retry"` (un bouton par champ : viser celui de la première ligne par `.first()` ou par le conteneur de la ligne).
   - **Scénario 1, écriture** : connexion, `page.route('**/api/v1/accounts*', route => route.fulfill({ status: 500 }))` posé **avant `page.goto('/journal-entries')`** (les comptes se chargent au montage de la liste, `loadFiltered` dans `onMount` ; `openCreate` ne recharge rien) ; le champ de compte d'une ligne est en lecture seule, le message est visible, une frappe est sans effet (le champ reste vide) ; `page.unroute(...)`, clic sur *Réessayer* : le champ est utilisable, on tape « 10 », la liste propose un compte dont le numéro commence par 10, on le choisit ; **avant le clic, une écriture par ailleurs valide ne s'enregistre pas** (bouton *Valider* désactivé, Ctrl+S sans requête d'enregistrement : `page.on('request')` n'en voit aucune) ; **après le clic réussi, le bouton est actif, la saisie est intacte, et l'écriture enregistrée porte ce compte** (lecture de l'écriture, ou `page.request`). axe-core borné au champ (AC7b), au moment de l'échec.
   - **Scénario 2, fiche d'article** : même échec ; *Nouveau produit* : le champ *Compte de produit* est en lecture seule, l'avis ne parle plus d'identifiant ; *Réessayer* le rend utilisable.
   - **Scénario 3, le défaut d'origine ne revient pas** : en mode dégradé, on tente de taper « 3200 » dans le champ de la ligne ; aucune requête d'enregistrement ne peut porter l'identifiant 3200 (le champ est vide, la ligne reste incomplète). Ce test a un **adversaire concret** : il **rougit** sur `main`, où « 3200 » est accepté.
   Les cas où le chargement n'est pas simulé par `page.route` ne prouvent rien : le test est vert par construction si le serveur répond 200. *Vérifier l'adversaire : le test est rouge sur `main`.*
5. **Rust** : aucun test, aucun code serveur (D6).

## Mutations (au Dev Agent Record ; copie, mutation, `touch`, test, restauration, `touch`)

Une mutation se joue sur une copie, le fichier est **touché ensuite** (cargo et vitest gardent un cache périmé sinon) ; chaque résultat s'écrit au Dev Agent Record.

- **M1 — la saisie libre revient** : `handleInput` rétabli (`onSelect(Number(...))` en mode dégradé) → rougissent AC1 (« 3200 », « 1e3 »), AC5 et le scénario 3 de l'E2E.
- **M2 — le champ n'est plus `readonly`** : attribut retiré → AC1 (la propriété `readOnly`) rougit.
- **M2-bis — le DOM garde la frappe** : la remise `target.value = query` retirée de `handleInput` → AC1 (`input.value` revient à `''`) rougit.
- **M10 à M13 — le refus retiré** : `accountsLoadError` retiré de `canSubmit` (M10, écriture), du `submit()` ou du bouton de `ConversionAssistant` (M11), de `onSubmit` ou du bouton d'`InvoiceForm` (M12), de `submitForm` ou du bouton de la page des articles (M13) → le test de l'écran, AC5, rougit ; pour la facture et l'article, une mutation du seul bouton laisse rougir *Entrée*, et inversement.
- **M3 — le bouton × reste en mode dégradé** : `showClear` sans `&& !loadError` → AC2 (bouton absent) rougit.
- **M4 — le motif retiré** (bloc du message supprimé, ou `value-kept` rendu sans `value !== null`) → AC3 rougit.
- **M5 — « Réessayer » sans effet** (`onRetry` non appelé, ou appelé deux fois) → AC4a rougit ; **un relais débranché** (`onRetryAccounts` retiré de la balise `<VatPurchaseAssistant`, par exemple) → `npm run check` rougit (prop obligatoire, D3-bis) ; `onRetry` retiré d'une balise `<AccountAutocomplete` qui passe `loadError=` → la garde d'inventaire rougit.
- **M6 — « Réessayer » relit tout** (`retryAccounts` de `journal-entries/+page` appelle `loadFiltered`) → AC4b (`fetchJournalEntries` rappelé) rougit.
- **M7 — le brouillon survit** (effet de D2 retiré) → AC6 rougit.
- **M8 — le focus tombe** (retour du focus au champ retiré) → AC7a/AC7b (focus) rougit.
- **M9 — le bouton hors tabulation ou dans la région de statut** → AC7a rougit.
- Aucune mutation côté serveur : le code n'est pas modifié.

## Textes (quatre locales ; clé, texte, repli Svelte)

Les clés vivent dans `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, **dans le bloc de `account-autocomplete-unavailable`** (l. 349) pour les quatre premières, au bloc des clés `product-*` pour la dernière. Le **repli** (second argument de `i18nMsg`) est le texte fr-CH, dans le composant et dans `products/+page.svelte`.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `account-autocomplete-unavailable` (réécrit) | Liste des comptes indisponible | Kontenliste nicht verfügbar | Elenco dei conti non disponibile | Account list unavailable |
| `account-autocomplete-load-failed` (neuf) | La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi et l'enregistrement est suspendu jusqu'à son chargement. | Die Kontenliste konnte nicht geladen werden: Es kann kein Konto gewählt werden, und das Speichern ist bis zum Laden gesperrt. | L'elenco dei conti non è stato caricato: non è possibile scegliere alcun conto e il salvataggio è sospeso fino al caricamento. | The account list could not be loaded: no account can be chosen and saving is suspended until it loads. |
| `account-autocomplete-value-kept` (neuf) | Le compte déjà choisi est conservé. | Das bereits gewählte Konto bleibt erhalten. | Il conto già scelto viene mantenuto. | The account already chosen is kept. |
| `account-autocomplete-retry` (neuf) | Réessayer | Erneut versuchen | Riprova | Retry |
| `product-form-revenue-account-load-error` (réécrit) | Impossible de charger le plan comptable : le compte de produit ne peut pas être choisi et l'enregistrement est suspendu jusqu'à son chargement. | Der Kontenplan konnte nicht geladen werden: Das Ertragskonto kann nicht gewählt werden, und das Speichern ist bis zum Laden gesperrt. | Impossibile caricare il piano dei conti: non è possibile scegliere il conto di ricavo e il salvataggio è sospeso fino al caricamento. | Could not load the chart of accounts: the revenue account cannot be chosen and saving is suspended until it loads. |

Recompter `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **depuis la source** après l'écriture (trois sites neufs au composant, aucun site dynamique) ; les clés d'identifiants de texte suivent `docs/testing.md` § catalogues. **Ces mêmes clés sont reprises par la 91-2** (§ *Recoupement*) : le texte ne se récrit pas.

## Manuel (règle visible, CLAUDE.md § Qualité du code)

- **Fichier** : `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, puce *Compte* de la liste des champs d'une ligne (l. 20, aujourd'hui « sélection dans le plan comptable »). **La sous-section « Saisie d'une écriture en partie double » n'a pas de `\label`** (le premier est à la l. 73) : le développeur en pose un (par exemple `\label{sec:champ-compte-indisponible}`) que citent les renvois. Le `.tex` seul change : **aucun PDF commité** dans la branche (règle des fichiers communs). La 91-2 écrit dans le même paragraphe « Le champ de compte » ; le second arrivé résout en gardant les deux (§ *Recoupement*).
- **Règle à écrire** : « Si la liste des comptes ne peut pas se charger, le champ de compte est **bloqué** : il ne se remplit plus au clavier et dit « Liste des comptes indisponible ». Le compte déjà choisi sur la ligne est **conservé**, et aucun autre ne peut être choisi tant que la liste manque. **Kesh refuse alors d'enregistrer** (le bouton *Valider* est grisé, Ctrl+S n'envoie rien) : sans la liste, les comptes des lignes ne s'affichent pas, et un montant pourrait aller sur un compte que vous ne voyez pas. Cliquez sur *Réessayer* pour relancer le chargement des comptes : le champ redevient utilisable, l'enregistrement aussi, et la saisie en cours (les autres lignes, les montants) n'est pas perdue. Une ligne neuve, sans compte, ne peut pas être complétée avant le retour de la liste. »
- **Renvois d'une phrase** : `carnet-d-adresses.tex:96` (puce *Compte de produit* de la fiche d'un article) et `facturation.tex:180` (« Choisissez le compte dans la colonne *Compte de produit* ») : ajouter « Si la liste des comptes ne se charge pas, ce champ se bloque et l'enregistrement est refusé ; *Réessayer* le relance (voir \S\ref{…} du chapitre *Écritures comptables*) », avec le `\label` de la sous-section de la règle ci-dessus. **Trois règles visibles de plus** : (1) *Facturation* : en mode dégradé, le placeholder qui nomme le compte par défaut (`InvoiceForm.svelte:1287`) est remplacé par « Liste des comptes indisponible », et une ligne sans compte suit alors le défaut de la société ; (2) le bouton × disparaît : la consigne « Videz le champ pour revenir au défaut » (`facturation.tex:180`) n'est plus praticable tant que la liste manque ; (3) l'assistant *Conversion* (`comptabilite-multi-devises.tex`, `\label{sec:conversion-devises}`, l. 251) reçoit lui aussi un renvoi d'une phrase. Chaque renvoi dit aussi, d'une phrase, que l'enregistrement est refusé tant que la liste manque (*Entrée* comprise, pour la facture et l'article) ; la règle et sa cause sont au chapitre *Écritures comptables*.
- Chaque bord est **vérifié au code à la rédaction**, ligne lue citée au Dev Agent Record (le bouton n'existe que si le parent relaie `onRetry` : cinq lieux ; les rapprochements bancaires n'ont pas de mode dégradé, le manuel ne les promet pas).
- **Promesse fausse à retirer** (règle du 2026-12-05, sans issue) : aucune phrase du manuel n'invitait à saisir un identifiant (`grep` : « ID du compte », « identifiant du compte » dans `docs/manual/fr/chapitres/` : 0 ligne au 2026-12-06) ; à relire au développement. Pas de manuel DE/IT/EN. Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), le PDF régénéré par `make fr` dans `docs/manual/` pour la vérification **sans être commité**.

## Notes de version

« Champ de compte : quand la liste des comptes ne peut pas se charger (réseau, serveur), le champ ne se remplit plus au clavier — le nombre qu'on y tapait partait comme identifiant interne d'un compte, et l'écriture, la ligne de facture ou le compte de produit d'un article pouvait ainsi viser un autre compte que celui voulu (#1938). Le champ se bloque désormais, dit pourquoi, garde le compte déjà choisi et propose *Réessayer*, qui relance le chargement sans perdre la saisie. Ce qui a pu être enregistré à tort avant : une écriture se corrige par une écriture de correction, une facture déjà émise par un avoir, la fiche d'un article se rouvre. » *(Texte final à reprendre à l'assemblage ; aucun script de rattrapage : un compte faux enregistré n'est pas distinguable d'un choix voulu.)*

## Recette visuelle (CLAUDE.md § Recette visuelle)

La story modifie un **contrôle visible** : captures, **thème clair seulement**, sur une base de démonstration, **hors du dépôt** (`kesh-gate-logs/`), jointes au Dev Agent Record **et** au prompt de la revue de code. Chaque état, sur **trois écrans** (nouvelle écriture ; fiche d'article ; facture de plusieurs lignes) :

1. **Chargement** (liste en cours) : le champ ordinaire, avant l'arrivée des comptes.
2. **Échec** : champ en lecture seule vide, placeholder « Liste des comptes indisponible », motif sous le champ, bouton « Réessayer ». Une capture **sans** compte posé et une capture **avec** compte posé (« Le compte déjà choisi est conservé. » visible).
3. **Plusieurs lignes** (L-8) : une **facture de plusieurs lignes** dont le chargement des comptes échoue (un motif et un bouton par ligne, choix assumé).
4. **Nouvel essai** : pendant le clic (si le chargement est visible) et **après un nouvel essai réussi** (champ utilisable, liste ouverte à la frappe) ; une capture d'un **nouvel essai qui échoue** (le motif reste).
5. Le **focus** visible sur le bouton « Réessayer » (tabulation depuis le champ) puis sur le champ après la reprise.
6. Une capture de l'**avis de la page des articles** réécrit (toast).

Moyen : `page.route('**/api/v1/accounts*', …)` (l'E2E fait déjà échouer le chargement) ; captures prises avec Playwright sur le serveur de développement, base de démonstration `scripts/seed-dev-db.sql`.

## Tâches

- [ ] **T0 — Recontrôles** : `git pull --ff-only` ; relire au code les lignes citées (le fichier peut avoir bougé) ; relancer le relevé de l'inventaire (`git grep -n "<AccountAutocomplete" -- frontend` : dix balises, huit fichiers de production) et celui des chemins `Number(` ; lire `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, `ATTENDU`) avant d'écrire un `i18nMsg` ; contrôler le recoupement avec la 91-2 (§ *Recoupement*).
- [ ] **T1 — Tests rouges** (AC1 à AC7) : Vitest du composant et des cinq lieux, garde d'inventaire, E2E (adversaire rouge sur `main`) ; constatés rouges un à un.
- [ ] **T2 — `AccountAutocomplete`** (D1, D2) : `readonly`, `handleInput` sans branche d'identifiant, `displayLabel`, `showClear`, motif et région de statut, bouton « Réessayer », retour du focus, effet de D2 ; mettre à jour les commentaires périmés (l. 178-184 `displayLabel`, l. 336 le « mode dégradé (14-3b) », l. 464-466 `handleBlur`, `products/+page.svelte:143-151`).
- [ ] **T2-ter — Refus d'enregistrement** (D1-bis) : les huit points du tableau (quatre écrans, deux points chacun), sans rien changer aux `confirmDuplicate`.
- [ ] **T2-bis — « Réessayer » chez les parents** (D3, D3-bis : prop `onRetryAccounts` obligatoire) : `JournalEntryForm` (relais vers ses champs et `VatPurchaseAssistant`), `VatPurchaseAssistant`, `ConversionAssistant` ; les cinq lieux de chargement (`InvoiceForm`, `journal-entries/+page`, `[id]/+page`, `conversion/+page`, `products/+page`), chacun avec une fonction qui ne relit que les comptes.
- [ ] **T3 — i18n** (§ *Textes*) : quatre locales, replis, `sitesTotal` recompté, `lint-i18n-ownership`.
- [ ] **T4 — Mutations M1 à M9** (§ *Mutations*), résultats au Dev Agent Record.
- [ ] **T5 — Manuel** (§ *Manuel*) : `ecritures-comptables.tex`, les deux renvois ; `make fr` pour vérifier la compilation, **sans commiter le PDF**.
- [ ] **T6 — Recette visuelle** (§ précédent) : captures hors du dépôt, jointes au Dev Agent Record.
- [ ] **T7 — Gates** (CLAUDE.md § *Test Locally First*) : frontend — `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; **backend** — `cargo fmt --all -- --check`, `build --workspace --all-targets`, `clippy -D warnings`, `cargo test --workspace` (les catalogues i18n sont lus par `kesh-i18n` et `textes_coherents` : le gate Rust est requis, même sans code serveur) ; **E2E complète** au dernier commit de code, montage de `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true`, `LANG=fr_CH.UTF-8`) ; « vert » au sens de `docs/testing.md` § *Les échecs attendus* ; base remise à zéro avant le gate complet. Via `scripts/mem-guard.sh` et le verrou `flock` des gates lourds.
- [ ] **T8 — Revue** : la boucle de § *Review Iteration Rule*, prompts versionnés à côté de la fiche, **le manuel nommé parmi les axes** (PDF aplati), axes exercés et non exercés déclarés ; **la lentille de la passe ciblée sur le commit de remédiation**.

## Dev Notes

### Ce qui doit être préservé

- Les comportements de la 36-1 (Entrée E0 à E5), 35-7 (champ strict, pas de nullification au `blur` d'un champ obligatoire), 16-1b (`allowClear`, `markInvalid`, `postableExemptAccountId`) : **hors mode dégradé, rien ne change**. Le correctif ne touche que les branches `loadError`.
- `markInvalid` : `isInvalid` renvoie déjà faux en mode dégradé (l. 245) ; inchangé.
- `InvoiceForm.svelte:371,395` : en mode dégradé, `validateClient` et le filtre refusent déjà de juger les comptes ; inchangés.

### Angles morts assumés (CLAUDE.md, « Les cas rares s'écrivent »)

- **Les trois dialogues de rapprochement** (appelants 8 à 10) ne passent pas `loadError` : un échec de `fetchAccounts` y laisse `accounts = []` (`ReconciliationProposals.svelte:256-261`), liste vide silencieuse. Aucun identifiant n'y part (pas de chemin de saisie libre) : **ne fausse ni les comptes ni les données** ; le défaut est d'affichage (champ vide sans motif). À écrire en une phrase au manuel de rapprochement **si Guy le demande** ; sinon issue P4 par l'orchestrateur (« dialogues de rapprochement : liste des comptes en échec sans motif »), **après vérification qu'aucune issue ne la couvre** (CLAUDE.md, *Avant d'ouvrir une issue*).
- **Deux clics rapides sur « Réessayer »** : deux chargements identiques, le dernier écrit, aucun effet sur les comptes.
- **Un compte archivé depuis** dont la ligne persistée est en mode dégradé : le champ est vide (comme tout compte non résolu) et le message « conservé » est vrai ; rien n'est écrit.

### Recoupement avec la 91-2 (voir la note pour l'orchestrateur du rapport)

La fiche 91-2 de l'Epic 91 (`kesh-e91`, branche partie de `main` avant la 89-8) prévoit **déjà** ce dessin sous sa décision D3 (« en mode dégradé, le champ n'accepte plus de saisie libre ») et sa tâche T2-bis, avec les mêmes clés et les mêmes textes. La 89-8 reprend **ce seul mode dégradé** (D1 à D3 ci-dessus), plus l'effet de D2 que D1 rend nécessaire, **dans les mêmes termes**, pour que la 91-2 le garde sans conflit après l'entrée de l'Epic 89 dans `main`. Fichiers communs : `AccountAutocomplete.svelte` (le **même bloc de `handleInput`, `displayLabel`, `showClear`, du `placeholder` et du gabarit sous le champ**), `InvoiceForm.svelte:243-258` et `1282`, `VatPurchaseAssistant.svelte:283,358`, `JournalEntryForm.svelte:996,1046`, `ConversionAssistant.svelte:430,501`, les trois pages `journal-entries/…`, `products/+page.svelte:138-158,778`, les catalogues et `ecritures-comptables.tex` (même paragraphe). **Le second arrivé résout** (règle des fichiers communs), en gardant les textes exacts de cette fiche. Conséquence pour la 91-2 : voir la note du rapport ; le périmètre de #1166 et de #1085 est **couvert ici** (à confirmer par l'orchestrateur, règle « avant d'ouvrir une issue ou de la retenir : déjà couverte »).

### Fichiers autres epics (contrôle au 2026-12-06, `git diff --name-only origin/main...<branche>`)

- **89-7** (même epic, `products/+page.svelte` l. 313-812 : `openEdit`, sélecteur de taux, liste) : la 89-8 touche la même page à d'autres lignes (138-158, 773-778). Pas de conflit de logique ; **le second arrivé résout** dans la branche d'epic ; la 89-7 touche aussi `messages.ftl` dans le bloc `product-*` (clés distinctes) **et réécrit la liste des champs de la fiche d'un article dans `carnet-d-adresses.tex` (fiche 89-7, l. 128 : « Réécrire la liste sur les cinq champs réels »), puce *Compte de produit* comprise, où la 89-8 ajoute son renvoi (l. 157) : second arrivé résout.**
- **89-1** (lots de paiement) : aucun fichier commun, hors catalogues (un bloc chacun).
- **Epic 90** (`InvoiceForm.svelte` aux l. 1347 et suivantes) et **Epic 94** (`JournalEntryForm.svelte` l. 1005-1026 et 1398) : lignes voisines, pas les nôtres (l. 243-258 et 1282 ; 996 et 1046) ; second arrivé résout.
- **Epic 70** (70-1b modifie `InvoiceForm.svelte` et `ProductPicker.svelte`, **et réécrit `products/+page.svelte`**, fiche 89-7, l. 186) : fichiers communs, lignes distinctes ; si l'Epic 70 est déjà dans `main` à la reprise, la 89-8 reprend `main`.
- **Epic 77** : `ecritures-comptables.tex`, `carnet-d-adresses.tex`, `facturation.tex` sont des chapitres que l'Epic 77 réécrit à son rythme ; le second arrivé résout en gardant les phrases de cette story (règles visibles).
- **Contributeur (Epics 81 à 88, TVA)** : aucun fichier commun (leurs fichiers : `vat_report.rs`, `period.rs`, `journal_entries.rs`, etc., côté serveur, non touchés ici) ; catalogues et manuels : un bloc chacun.

### Références

- [Source : issue #1938, relevé de la validation de la 91-2 (#1166, #1085)]
- [Source : `_bmad-output/implementation-artifacts/91-2-champ-de-compte-et-listes-de-choix.md` (branche `kesh-e91`), D3, T2-bis, § *Proposé à Guy (remédiation P1)*]
- [Source : `CLAUDE.md` § Priorités des défauts (P1 = fausse les comptes), § Qualité du code (« Toute règle visible s'écrit au manuel »), § Test Locally First, § Recette visuelle, § Les cas rares s'écrivent]
- [Source : `crates/kesh-i18n/locales/fr-CH/messages.ftl:349,3199` ; `frontend/src/lib/features/journal-entries/AccountAutocomplete.svelte:336-340`]

## Change Log

- 2026-12-06 — Fiche rédigée (Sonnet 5.5) sur la décision de Guy du 2026-12-06 (lecture seule, message, Réessayer).
- 2026-12-06 — Validation P1 (Opus) 0/1/5/8 ; remédiée, Q-1 (M-5) en attente de Guy ; décisions de Guy du 2026-12-06 reportées (1 : seul le champ en échec est bloqué, le formulaire reste envoyable ; 2 : « Réessayer » aux cinq lieux de chargement ; 3 : #1166 et #1085 couvertes par la 89-8, fermées avec sa PR, la 91-2 retire ce qu'elle en prévoyait) ; passe P2 (Sonnet) à suivre.
- 2026-12-06 — Q-1 tranchée par Guy (2026-12-06), variante (a) aux trois écrans, qui remplace la décision 1 ; contenu neuf décidé par Guy : boucle neuve ouverte, prochaine passe P1' (Opus).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
