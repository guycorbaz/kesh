# Story 91-2 : Champ de compte, listes de choix, bornes de saisie (#1005, #1081, #1085, #1166, #1168, #1170, #1185, #1186, #1238, #1335)

Status: drafted

*Fiche écrite le 2026-12-06 (Sonnet 5.5), sur la branche `epic/91-nettoyage-menu-parametres`, tête `c91ced286`
(fusion de `main` à `772c228c1` : `5371d3126`). Epic 91, nettoyage de la semaine : issues sans risque, regroupées par
module (`CLAUDE.md` § *Cadence*). Dix issues, toutes P4 : #1005, #1081, #1085, #1166, #1168, #1170, #1185,
#1186, #1238 et #1335 (étiquettes lues par `gh issue view` : `bug` pour neuf, `technical-debt` pour #1186 ; milestone v0.25.0). Release visée : celle de l'Epic 91, après la release de la TVA, à fixer (Guy, 2026-12-06). **Aucune migration. Aucun changement du contrat de l'API.
Aucun droit changé. Aucune route serveur.** Du frontend, un catalogue i18n (trois clés neuves, deux textes réécrits,
§ T6) et le manuel. **Remédiation P1 du 2026-12-06** : le mode dégradé du champ de compte change de dessin (D3, § *Proposé
à Guy*), en attente de l'accord de Guy.*

*Code lu à `c91ced286`. Depuis `5371d3126`, `git diff --stat 5371d3126 HEAD -- frontend crates docs` est vide : les
lignes citées valent pour les deux. Les trois composants n'ont pas changé depuis leurs dernières livraisons
(`git log -3` : v0.23.0, v0.22.0, v0.19.1). **Les numéros de ligne des issues sont périmés** (le fichier a grossi depuis la
36-1) : les lignes de cette fiche sont celles d'aujourd'hui**, relues sur `d05be1f9a` à la remédiation P1 (sept citations
corrigées, L-1).*

## Story

En tant qu'utilisateur qui saisit une écriture, une facture ou une fiche de contact,
je veux que les champs de compte et de contact se comportent comme ils le montrent — une ligne désignée au clavier qui
reste dans la vue, un texte tapé qui n'est ni jeté par un clic sur l'ascenseur ni gardé sans effet, un champ de compte
qui, privé de sa liste, ne laisse partir aucun autre compte que celui déjà choisi, un lecteur d'écran
qui annonce la ligne désignée —, et que les champs à longueur bornée refusent un texte trop long avec un motif au lieu
de le couper en silence,
afin de ne plus voir à l'écran autre chose que ce que Kesh enregistrera.

## Ce qui se lit au code

Chemins relatifs à `frontend/src/` sauf mention. Lignes lues à `c91ced286`.

### Verdict par issue

| Issue | Priorité | Verdict | Preuve au code |
|---|---|---|---|
| #1081 | P4 | **réel**, à traiter | `lib/features/journal-entries/AccountAutocomplete.svelte:613-616` : le `<ul role="listbox">` n'a pas d'`onmousedown` ; seules les options en ont un (l. 625-628). `ContactPicker.svelte:342-347` l'a (V2-7). |
| #1085 | P4 | **réel** | l. 214-219 : l'effet qui jette le brouillon ne suit que `value` (`lastValue !== value`, l. 215) ; `loadError` repassant à faux ne le jette pas ; `query = draft ?? displayLabel` (l. 201) garde l'identifiant tapé. |
| #1166 | P4 | **réel** | l. 336-340 : en mode dégradé, `Number(target.value)` ; hors `Number.isFinite(n) && n > 0`, `onSelect(null)` ; le texte reste affiché tant que `value` ne bouge pas (`query`, l. 201), mais **disparaît** si le parent réinjecte `null` (effet l. 214-219, cas d'une ligne qui portait un compte : H-1 de la validation P1). Aucun message. **Voir le défaut voisin ci-dessous, plus grave (M-6).** |
| #1168 | P4 | **réel** | `grep -n "aria-activedescendant" lib/features/journal-entries/AccountAutocomplete.svelte` : rien ; les `<li role="option">` (l. 623-634) n'ont pas d'`id`. `ContactPicker.svelte:333-336` et `:355` l'ont (modèle). |
| #1170 | P4 | **réel** | l. 185-189 : `displayLabel` rend `labelOf(selected)` = `''` tant que `accounts` ne contient pas le compte ; le champ paraît vide alors que `value` est posée. Le commentaire de `handleEnter` (l. 443-445) la nomme déjà « exception préexistante d'E2, #1170 ». |
| #1185 | P4 | **réel** | l. 257-273 : le troisième terme du filtre compare à `labelOf(a)` (l. 270 ; « 3200 — Honoraires », tiret cadratin l. 175) ; « 3200 - Hon » (trait d'union) ne correspond à rien, `showNoMatch` s'affiche. |
| #1186 | P4 (`technical-debt`) | **réel**, trivial | l. 322-327 : `showNoMatch = !loadError && noMatchDraft !== null && draft === noMatchDraft && filtered.length === 0` ; pas de `active.length > 0`, alors que `handleEnter` (l. 433-448) ne pose `noMatchDraft` que si `active.length > 0`. Si `active` se vide ensuite, le message « choisissez un compte dans la liste » reste, faux. |
| #1238 | P4 | **réel**, deux composants | `grep -rn scrollIntoView lib/features/journal-entries/AccountAutocomplete.svelte lib/components/invoices/ContactPicker.svelte` : rien. Listes `max-h-60` (`account-autocomplete-classes.ts:21`) et `max-h-64` (`ContactPicker.svelte:345`), 20 et 50 lignes au plus. |
| #1335 | P4 | **réel** | `lib/features/contacts/ContactPersonsManager.svelte:148-152` : `maxlength` 70, 70, 100, 320, 50. **Les cinq sont refusées par le serveur** : `crates/kesh-api/src/routes/contact_persons.rs:23-26` (constantes), `:96` (prénom, nom), `:102` (fonction), `:109` (e-mail, plus la forme), `:116` (téléphone), tous en `chars().count()`. Le refus s'affiche (`errorMessageOf`, #1343, l. 70-77 du composant). Le retrait du `maxlength` est donc sûr, champ par champ. |
| #1005 | P4 | **réel** | `routes/(app)/bank-accounts/+page.svelte:1660` (création) et `:1958` (modification), `routes/onboarding/+page.svelte:814` (assistant) : `maxlength={BANK_ACCOUNT_DESCRIPTION_MAX}` (60, `lib/features/bank-accounts/format.ts:91`). Le serveur compte en **caractères** (`crates/kesh-api/src/routes/bank_accounts.rs:570`, message « La description ne peut pas dépasser 60 caractères »). L'assistant hérite du défaut (trois sites, pas deux). |

**Aucune issue n'est déjà corrigée par le code.** Aucune ne sort du lot comme défaut de comportement à part entière,
avec **deux réserves** déclarées ici (tranchées par Guy le 2026-12-06, Q1 et Q3) :

- **#1166 cache un défaut voisin, plus grave que son titre, et qui peut fausser les comptes** (validation P1, M-6 ;
  établi au code de `main` le 2026-12-06, `772c228c1`, code du composant et du serveur identique sur la branche). En mode
  dégradé, le champ envoie comme **identifiant interne** (`accounts.id`, clé `AUTO_INCREMENT`,
  `crates/kesh-db/migrations/20260411000001_accounts.sql:7`) tout nombre tapé (`onSelect(n)`, l. 338-339), alors que
  l'utilisateur ne connaît que le **numéro** du plan comptable : aucun écran ne montre l'identifiant, et le placeholder
  l'invite à « saisir l'ID du compte » (`messages.ftl:349`), l'avis de la page des articles à saisir le compte « par son
  identifiant » (`messages.ftl:3199`). Le serveur refuse un identifiant **d'une autre société, inconnu ou archivé**, et
  un compte non imputable (`validate_lines_accounts_in_tx`, `journal_entries.rs:226-300` ; `invoices.rs:664-700` pour
  le compte de produit, qui contrôle aussi le type) ; il **accepte** l'identifiant d'un autre compte actif et
  imputable de la société : il ne peut pas savoir lequel l'utilisateur voulait. Taper « 3200 » enregistre donc
  l'écriture, la ligne de facture ou le compte de produit de l'article sur le compte d'identifiant 3200 s'il existe dans
  la société. La collision demande des identifiants à quatre chiffres (un plan de base compte 83 à 86 comptes,
  `crates/kesh-core/assets/charts/*.json`), donc une base qui en a créé plus de mille — plusieurs sociétés, plans
  recréés, imports —, mais rien ne l'empêche, et le compte de l'article se propage à chaque facture qui le reprend.
  `Number()` indulgent aggrave le même chemin (« 1e3 » envoie l'identifiant 1000). Aucune issue ne le couvre
  (`gh issue list --state all`, recherches « AccountAutocomplete identifiant », « mode dégradé compte identifiant »,
  « AccountAutocomplete loadError », « ID du compte numéro » : seules #1085, #1170 et #1000, d'autres sujets). Le code le
  savait (`routes/(app)/products/+page.svelte:147-151` : « peut y taper un numéro de compte en croyant bien faire —
  `3200` est alors envoyé comme `id` ») et s'est contenté d'un avis. **P1 possible** (« ce qui fausse la
  comptabilité ») : l'issue s'ouvre par l'orchestrateur. **Remédiation de la fiche : D3 retire la saisie libre du mode
  dégradé** (§ *Proposé à Guy*), ce qui ferme #1166, le « 1e3 » et M-6 par un seul geste ; la décision de Guy sur Q3
  (« le 1e3 reste dans la story ») est tenue, sous une autre forme.
- **#1935** (P3, `aria-expanded` sans `role="combobox"`) touche le même composant : sa propre story, après la 89-7 (§ *Renvoi*, Q2).

### Faits utiles aux décisions

- **Consommateurs de `AccountAutocomplete`** (`grep -rlF '<AccountAutocomplete' frontend/src --include=*.svelte`, huit
  fichiers) : `routes/(app)/products/+page.svelte`, `ManualMatchModal.svelte`, `TransactionSplitModal.svelte`,
  `GroupSettlementModal.svelte`, `VatPurchaseAssistant.svelte`, `ConversionAssistant.svelte`, `JournalEntryForm.svelte`,
  `InvoiceForm.svelte` : le changement atteint tous ces écrans, par le seul composant. (`AccountMirrorField.svelte:13`
  dit « Jamais `AccountAutocomplete` » ; `invoices/+page` et `invoices/due-dates/+page` emploient `ContactPicker`.)
- **Consommateurs qui passent `loadError`** (`grep -rn 'loadError=' frontend/src --include=*.svelte`) :
  `products/+page.svelte:778`, `InvoiceForm.svelte:1282`, `ConversionAssistant.svelte:430,501`,
  `VatPurchaseAssistant.svelte:283,358`, `JournalEntryForm.svelte:1046`. Les comptes se chargent en cinq lieux :
  `routes/(app)/journal-entries/+page.svelte:160-166`, `routes/(app)/journal-entries/[id]/+page.svelte:272-278`,
  `routes/(app)/journal-entries/conversion/+page.svelte:45-55`, `routes/(app)/products/+page.svelte:138-158`
  (`loadAccounts`, fonction déjà isolée), `InvoiceForm.svelte:243-256` (un `$effect`). C'est là que se branche le geste
  « Réessayer » de D3. Les trois dialogues de rapprochement ne passent pas `loadError` (0 occurrence) :
  `ReconciliationProposals.svelte:256-261` pose `accounts = []` en cas d'échec (angle mort, § *Dev Notes*).
- **`common-loading`** existe (`crates/kesh-i18n/locales/fr-CH/messages.ftl:1114` : « Chargement… ») : #1170 n'exige pas de clé neuve.
- **Clés** (§ T6) : trois neuves (`account-autocomplete-load-failed`, `account-autocomplete-value-kept`,
  `account-autocomplete-retry`), deux textes réécrits (`account-autocomplete-unavailable`, `messages.ftl:349`, qui invite
  aujourd'hui à « saisir l'ID du compte » ; `product-form-revenue-account-load-error`, `messages.ftl:3199`, qui annonce
  une saisie « par son identifiant »), quatre locales chacune. Il n'existe pas de clé commune « Réessayer » (seulement
  `opening-balances-retry`, `onboarding-retry`, `journal-entries-conversion-retry`… propres à leur domaine).
- **`scrollIntoView` n'existe pas en jsdom** : les tests le posent sur `HTMLElement.prototype` (précédent
  `routes/(app)/journal-entries/[id]/journal-entry-page.test.ts:852`) ; le code l'appelle par `?.()` (précédent
  `GeneralLedgerView.svelte:124`).
- **`aria-activedescendant` est permis sur un `<input>` sans rôle de combobox** ; `aria-expanded`, non. D'où la séparation
  de #1935 (le rôle) et de #1168 (la ligne annoncée).
- **Le manuel ne dit rien du champ de compte** : `grep -rn -i "ne correspond\|aucun compte\|début du numéro\|autocompl"
  docs/manual/fr/chapitres` ne trouve que des phrases d'autres sujets ; la ligne `ecritures-comptables.tex:20` dit
  seulement « **Compte** : sélection dans le plan comptable ». Les règles de la 35-7 et de la 36-1 (brouillon jeté,
  *Entrée*, message) n'y sont pas non plus : c'est un écart préexistant, que la tâche « manuel » 1 comble pour tout le
  champ (elle liste les règles une à une, bouton ×, marqueur « Compte invalide » et clavier compris, M-5), pas seulement
  pour ce que cette story change.

## Décisions de la fiche

- **D1 — #1081.** `onmousedown={(e) => e.preventDefault()}` sur le `<ul>` de la liste, comme sur ses options et comme
  `ContactPicker` (V2-7). Le champ garde le focus au clic sur la barre de défilement.
- **D2 — #1085.** Le brouillon se jette à **chaque** changement de `loadError`, dans les deux sens : un effet qui ne suit
  que `loadError` et assigne `draft = null` (lecture sans suivi du reste), et remet aussi `highlightIndex = -1` et
  `noMatchDraft = null`. Les deux sens sont voulus (L-9) : de vrai à faux, le champ redevient ordinaire et montre le
  libellé du compte gardé ; de faux à vrai (la liste échoue pendant une frappe), le champ passe en lecture seule (D3) et
  un brouillon n'y aurait plus de sens. Au montage, `draft` est déjà `null`. Avec D3, aucun identifiant ne se tape
  plus en mode dégradé : #1085 se ferme par D2 et D3 ensemble.
- **D3 — #1166 et M-6 (remédiation P1) : en mode dégradé, le champ n'accepte plus de saisie libre.** Quand `loadError`
  est vrai :
  - l'`<input>` porte `readonly` (il reste focalisable et lu par les lecteurs d'écran, mais ne reçoit plus de frappe ni
    de collage) ; `handleInput` sort d'emblée en mode dégradé et **n'appelle jamais `onSelect`** (la branche
    `Number(target.value)` des l. 336-340 disparaît) ; `displayLabel` ne rend plus `String(value)` (l. 187) : le champ est
    vide, et l'identifiant interne ne s'affiche plus nulle part ;
  - la valeur déjà posée est **gardée, jamais effacée** : aucun `onSelect` en mode dégradé, ni à la frappe, ni au départ
    du champ (`handleBlur` sort déjà en mode dégradé, l. 466), ni par le bouton × (`showClear`, l. 208, ajoute
    `!loadError`) ;
  - le `placeholder` dit « Liste des comptes indisponible » (`account-autocomplete-unavailable`, texte réécrit) ;
  - sous le champ, dans la région `role="status"` existante (même place que « aucun compte ne correspond »), le motif :
    « La liste des comptes n'a pas pu se charger : aucun compte ne peut être choisi pour l'instant. »
    (`account-autocomplete-load-failed`), suivi, si une valeur est posée, de « Le compte déjà choisi est conservé. »
    (`account-autocomplete-value-kept`) ; le champ le désigne par `aria-describedby` ;
  - juste après la région de statut (hors d'elle : une région vivante ne porte pas de contrôle), un bouton
    « Réessayer » (`account-autocomplete-retry`, `type="button"`) qui appelle une **nouvelle prop facultative
    `onRetry?: () => void`**. Chaque parent qui passe `loadError` passe aussi `onRetry`, qui relance **le seul**
    chargement des comptes (même appel `fetchAccounts(...)` que le chargement initial du lieu, même drapeau) : succès →
    `accounts` rempli, `loadError` faux, le libellé du compte gardé s'affiche (D2) ; échec → `loadError` reste vrai, le
    motif reste. Les cinq lieux de chargement et les relais sont nommés au § *Faits utiles* et à T2-bis. Sans `onRetry`,
    le bouton n'apparaît pas (aucun consommateur dans ce cas aujourd'hui) ;
  - *Entrée* sur le champ en mode dégradé reste inchangée (l. 351, test `i.`) : le formulaire s'envoie avec la valeur
    gardée — jamais avec un compte tapé.

  Ce dessin rend **sans objet** la règle « chiffres seulement » de l'ancien D3, le « 1e3 », le texte rogné et « 1 2 »
  (M-2), et la disparition du texte tapé sur une ligne qui portait un compte (H-1) : il n'y a plus de texte tapé.
  *Écartées* : (1) **l'ancien D3** — accepter en mode dégradé un identifiant fait de chiffres seulement, avec un message
  pour toute autre saisie : il laisse ouvert le faux compte de M-6 (« 3200 » tapé pour le numéro part comme
  identifiant) ; (2) filtrer les caractères non numériques à la frappe — un texte qui disparaît sans avertissement est le
  défaut même de #1005 et #1335 ; (3) afficher le numéro du compte gardé en mode dégradé — la liste qui le donnerait
  est justement celle qui manque.
- **D4 — #1168.** Chaque `<li role="option">` porte un `id` (`account-opt-${uid}-${acc.id}`), le `<ul>` un `id` de liste ;
  le champ porte `aria-activedescendant` = l'`id` de la ligne désignée, **absent** quand rien n'est désigné, la liste
  fermée, ou le mode dégradé. Même condition que `ContactPicker.svelte:333-336`. Le rôle `combobox` et `aria-controls`
  restent hors de cette story (#1935, sa propre story, Q2).
- **D5 — #1170.** Tant qu'une valeur est posée (`value !== null`), que la liste est vide (`accounts.length === 0`) et
  qu'on n'est pas en mode dégradé, le champ montre « Chargement… » (`common-loading`) **comme `placeholder`** (le champ
  reste vide, on ne fabrique pas de texte qu'on prendrait pour une saisie) et porte `aria-busy="true"`. *Écarté* :
  afficher l'identifiant brut comme en mode dégradé — il entrerait dans le filtre de la liste (`query`) et
  changerait ce qu'elle propose pour une valeur non résoluble. L'exception d'E2 que décrit le commentaire des l. 443-445
  se réécrit : le champ ne paraît plus vide pendant le chargement. En mode dégradé, D3 prime (motif, non « Chargement… »).
- **D6 — #1185.** Le troisième terme du filtre compare des formes **normalisées** : toute suite
  `espaces* (— | – | -) espaces*` devient `—` des deux côtés (libellé et saisie). Seul le terme du libellé est concerné
  (le nom et le numéro ne changent pas : « Frais-bancaires » se cherche toujours tel quel).
- **D7 — #1186.** `showNoMatch` ajoute `active.length > 0` (la condition même sous laquelle `handleEnter` pose le message).
- **D8 — #1238.** Quand une option est désignée et la liste ouverte, elle est amenée dans la vue :
  `scrollIntoView({ block: 'nearest' })` (le défilement le plus court, sans sauter la page), appelé par `?.()`. Un petit
  module **dans `features/journal-entries/`** (à côté de `account-autocomplete-classes.ts`, même couplage que celui que
  `ContactPicker` assume déjà) porte la fonction, lue par les deux composants (DRY). Pas de défilement au survol à la
  souris (rien n'est désigné).
- **D9 — #1335.** Les cinq `maxlength` de `ContactPersonsManager` disparaissent ; le serveur borne et refuse (cf. tableau).
  Aucune borne serveur à ajouter. Le motif s'affiche sous le titre « Personnes de contact » (`role="alert"`, existant).
- **D10 — #1005.** Les trois `maxlength` de la description d'un compte bancaire disparaissent (création, modification,
  assistant) ; le refus du serveur et l'aide « 60 caractères au plus » (déjà visible, quatre locales) tiennent lieu de
  limite. **Aucun contrôle côté écran** : le serveur est la seule autorité, et un comptage en code dupliquerait sa règle.
  La constante `BANK_ACCOUNT_DESCRIPTION_MAX` n'a plus de lecteur : elle part avec son test (`format.test.ts:135-138`),
  pour ne pas laisser une borne morte qui laisserait croire qu'elle sert.

## Recoupements

Contrôle du 2026-12-06 : `git diff --name-only origin/main...origin/<branche>` sur `epic/70-factures-recurrentes`,
`epic/80-baux-loyers`, `epic/89-corrections-p1-p2`, `epic/90-corrections-audit-interface`, `epic/93-dependances-2027`,
`epic/94-nettoyage-issues-simples`, et sur les branches `story/…` poussées qui les nomment (`89-1`, `89-7`, `90-1`, `90-3`,
`94-1`, `80-1a`, `70-1…`). La plupart des branches `story/…` anciennes ne servent pas : leur diff contre `main` rend
toute leur histoire squashée.

- **Aucun des trois composants** (`AccountAutocomplete.svelte`, `ContactPicker.svelte`, `ContactPersonsManager.svelte`)
  ni leurs tests n'est touché par ces epics ni par ces stories. Seule `story/16-1…`/`16-2…` (anciennes, déjà squashées
  dans `main`) les nomment.
- **Epic 94** : `routes/(app)/bank-accounts/+page.svelte:1946` (libellé « Type de compte », clé `bank-accounts-labels-kind-colon`) ;
  mes lignes sont 1660 et 1958 : **voisines à douze lignes, non communes**. La 94 ajoute une clé aux catalogues
  (blocs distincts) et modifie `JournalEntryForm.svelte`, `ManualMatchModal.svelte` (consommateurs de `AccountAutocomplete`,
  pour #1812 : `id` et `ariaLabel` passés au champ, aucune ligne du composant). Elle change aussi `facturation.tex:968`
  (je touche la ligne 49). **`i18n-keys.test.ts` (`sitesTotal`)** : recomptage commun à toute fusion, § Tâches.
- **Epic 89** : `story/89-7` sort dans sa spec E2E `products-vat-disabled.spec.ts:95` l'exclusion
  `.exclude('#form-revenue-account')` (axe, #1935). **Elle n'est pas dans `main`** : #1935 est une story propre
  (Q2) : sa remédiation (« retirer l'exclusion ») attend l'entrée de la 89-7 dans `main`. La 89-7 touche aussi
  `carnet-d-adresses.tex:82-110` (je touche 58-64) et la 89-1 `comptes-bancaires.tex:125-140` (je touche 8) : lignes distinctes.
  La 89-5 touche la page `bank-accounts` (lignes différentes, kickoff).
- **Epic 70** : aucun fichier commun (`git diff --name-only … | grep -E "components/invoices|i18n"` : seuls les
  catalogues, bloc distinct) ; `ContactPicker.svelte` est voisin d'`InvoiceForm.svelte` et `ProductPicker.svelte` que la
  70-1b modifie, fichier distinct.
- **Epics 80, 90, 93** : `facturation.tex` (80-1a, 90-1, 90-3, 94-1 : lignes 35-36, 286, 721, 737, 934, 968, 1074 ; je touche 49) ; rien dans le code de cette story.
- **Epic 91 (91-1a1, 91-1b)** : aucun fichier commun (Paramètres, menu ; ici, composants et pages métier).
  Les catalogues : un bloc chacun. **91-1c** (même branche, L-7) nomme `routes/onboarding/+page.svelte`, `InvoiceForm.svelte`
  et `VatPurchaseAssistant.svelte` (replis de textes, `91-1c-textes-qui-nomment-un-lieu.md:42-45`) et peut toucher
  `onboarding.tex:34` : fichiers communs, lignes distinctes (ici : `+page.svelte:814` ; `InvoiceForm` l. 243-256 et 1282 ;
  `VatPurchaseAssistant` l. 283 et 358, relais de `onRetry`). La seconde des deux à se fusionner résout.
- **Fichiers ajoutés par la remédiation P1** (relais de `onRetry`, D3), contrôlés le 2026-12-06 par
  `git diff --name-only origin/main...<branche>` : `epic/90` (et `story/90-1`) change `InvoiceForm.svelte` aux l. 1347 et
  suivantes (ici 243-256, 1282) ; `epic/94` (et `story/94-1`) change `JournalEntryForm.svelte` aux l. 1005-1026 et 1398
  (ici 996 et 1046 : **voisines**) ; `story/89-7` change `products/+page.svelte` aux l. 313-812 (ici 138-158 et 778, hors
  de ses blocs). Les trois pages `routes/(app)/journal-entries/…`, `ConversionAssistant.svelte` et
  `VatPurchaseAssistant.svelte` ne sont touchées par aucune de ces branches. Lignes distinctes : aucun recoupement bloquant.
- **Epic 77** : `ecritures-comptables.tex`, `carnet-d-adresses.tex`, `comptes-bancaires.tex`, `facturation.tex` et
  `onboarding.tex` sont des chapitres que l'Epic 77 réécrit à son rythme : si l'un l'est avant la coupure, le second
  arrivé résout, en gardant les phrases de cette story (règles visibles).
- **Aucun recoupement bloquant.**

## Renvoi : #1935, sa propre story (Q2)

**#1935 — `AccountAutocomplete` : `aria-expanded` sur un `<input>` sans `role="combobox"`** (P3, `bug`, milestone « Plus tard »,
ouverte le 2026-12-06 par la 89-7) n'est **pas dans cette story** et n'est pas comptée dans les dix. **Décision de Guy
(2026-12-06) : sa propre story de correction, après la 89-7** (après l'entrée de la 89-7 dans `main`, et après cette story,
D4 posant les `id` d'option dont elle aura besoin).

Pour cette story à venir, à garder : `role="combobox"` sur l'`<input>` (`AccountAutocomplete.svelte:516-544`, `aria-expanded`
l. 535, `aria-autocomplete` l. 534), `aria-controls` vers la liste, puis retrait de l'exclusion de la spec 89-7. Le rôle
accessible du champ passe de `textbox` à `combobox` : **vingt-deux** `getByRole('textbox')` de `AccountAutocomplete.test.ts`,
ceux de `ManualMatchModal.test.ts:302`, des tests de `JournalEntryForm.*`, `VatPurchaseAssistant.fx`, `InvoiceForm.test.ts`
(quatre `input[role="combobox"]`, qui visent aujourd'hui le seul `ContactPicker` et deviendraient ambigus) et des specs E2E
(`product-revenue-account`, `invoice-revenue-account`, `invoices`) se réécrivent.

## Questions au Project Lead

**Q1 — Règle de splitting : six modules, seuil de cinq.** Les modules de production touchés : (1) `features/journal-entries`
(`AccountAutocomplete`, nouveau petit module de défilement), (2) `components/invoices` (`ContactPicker`), (3) `features/contacts`
(`ContactPersonsManager`), (4) `features/bank-accounts` + la page `bank-accounts` (`format.ts`, `+page.svelte`),
(5) `routes/onboarding` (`+page.svelte:814`, **issue #1005 : l'assistant hérite**), (6) `kesh-i18n` (une clé).
Le kickoff en comptait cinq (sans `routes/onboarding`, que le fichier d'epic ne nommait pas). Les changements sont
mécaniques, indépendants, sans règle comptable, sans cycle de dépendances, et le plafond est une règle
de prévention contre le recyclage en validation. **Retenue : garder la story entière et déclarer la dérogation**
(section ci-dessous), les six modules étant chacun d'une ou deux lignes de production. Variantes : **(b)** sortir
**#1005 en entier** (une issue ne se scinde pas sur deux releases) vers la 91-6 de solde ou vers l'epic de
nettoyage suivant, ce qui ramène la story à cinq modules ; **(c)** scinder en deux stories (champ de compte + liste de
contacts | bornes de saisie). **Décision de Guy (2026-12-06) : variante (a), #1005 reste dans la story.** La dérogation ci-dessous est définitive.

**Q2 — #1935 : ajoutée, ou sa propre story ?** § *Renvoi*. **Décision de Guy (2026-12-06) : sa propre story, après la 89-7.**

**Q3 — Le « 1e3 » de #1166** (§ *Verdict*) : gardé dans cette story (reco), ou ouvert comme issue à part (priorité à fixer
par le Project Lead : le défaut ne s'atteint qu'en mode dégradé, par saisie d'un identifiant exponentiel) ?
**Décision de Guy (2026-12-06) : le « 1e3 » reste dans la story.** *Remédiation P1 : la décision est tenue — le « 1e3 »
se ferme dans cette story —, mais par le nouveau D3 (plus de saisie libre en mode dégradé), non par la règle « chiffres
seulement » sur laquelle Guy avait tranché. Soumis à Guy au § *Proposé à Guy (remédiation P1)*.*

**Q4 — Texte du message de D3 et du placeholder de D5** : « Saisissez l'identifiant numérique du compte (des chiffres
seulement). » et « Chargement… » (clé existante). Non bloquant : se corrige à la relecture du manuel et des captures.
**Décision de Guy (2026-12-06) : texte retenu, faute d'objection.** *Remédiation P1 : le message « Saisissez l'identifiant
numérique… » n'a plus d'objet (il invitait justement à la saisie qui fausse le compte, M-6). « Chargement… » (D5) reste.
Les nouveaux textes du mode dégradé sont soumis à Guy au § *Proposé à Guy (remédiation P1)*.*

## Proposé à Guy (remédiation P1)

*Écrit le 2026-12-06 par la remédiation de la validation P1 (Opus). Guy avait tranché Q3 et Q4 sur l'ancien dessin de
D3 ; le nouveau dessin les touche, d'où cette section. Rien n'est codé avant sa réponse.*

**Constat (M-6, établi au code de `main`)** : en mode dégradé, un nombre tapé part comme identifiant interne ; le
serveur accepte l'identifiant de tout autre compte actif et imputable de la société. Un utilisateur qui tape le numéro
« 3200 » peut donc enregistrer une écriture, une ligne de facture ou le compte de produit d'un article sur un autre
compte, sans aucun signal (§ *Verdict*, première réserve). C'est un défaut qui peut fausser les comptes : **P1
possible**, l'issue s'ouvre par l'orchestrateur.

**Proposé : la variante la plus simple qui le rend impossible** (`CLAUDE.md`, « au premier recyclage… un refus plutôt
qu'une fusion ») — **en mode dégradé, le champ n'accepte plus de saisie libre** : lecture seule, motif sous le champ,
geste « Réessayer » qui relance le chargement des comptes, valeur déjà enregistrée gardée sans être effacée (D3).

Ce que Guy est invité à confirmer :

1. **Le dessin de D3** au lieu de l'ancien (option rejetée, en une ligne : *accepter en mode dégradé un identifiant fait
   de chiffres seulement, avec un message pour toute autre saisie — laisse « 3200 » partir comme identifiant*).
2. **Q3** : le « 1e3 » reste fermé dans cette story, par ce dessin.
3. **Q4** : les textes neufs, fr-CH — placeholder « Liste des comptes indisponible » ; motif « La liste des comptes n'a
   pas pu se charger : aucun compte ne peut être choisi pour l'instant. » ; « Le compte déjà choisi est conservé. » ;
   bouton « Réessayer » ; avis de la page des articles réécrit : « Impossible de charger le plan comptable : le compte
   de produit ne peut pas être choisi pour l'instant. » (au lieu de « devra être saisi par son identifiant »).
4. **Le périmètre grandit** : « Réessayer » se branche aux cinq lieux qui chargent les comptes et passe par trois relais
   (§ *Faits utiles*, T2-bis). Un module de production de plus : `products` (`routes/(app)/products/+page.svelte`) ; les
   pages `routes/(app)/journal-entries/…` relèvent du domaine `journal-entries`, déjà compté. **Sept modules au lieu de
   six** : la dérogation de Q1 a été décidée sur six (§ *Dérogation*). Variante de repli si Guy veut tenir six modules :
   le bouton « Réessayer » seulement là où le parent est déjà dans la story (`journal-entries`, `components/invoices`),
   et sur la page des articles un motif sans bouton, qui demande de recharger la page (le formulaire d'article se
   perdrait).
5. **Le défaut M-6 est-il traité ici ou en release dédiée ?** S'il est classé P1, `CLAUDE.md` veut qu'il parte en
   priorité dans la release suivante ; la story part avec l'Epic 91, **après la release de la TVA** (Guy, 2026-12-06), et non plus en v0.25.0. Si Guy préfère une story de correction à part (une
   issue par story pour un défaut de comportement), D3 en sort avec #1166 et ses tests, et cette story revient à neuf
   issues.

## Dérogation règle de splitting

**Décision de Guy du 2026-12-06 (Q1, variante (a)) : la story garde ses six modules et n'est pas découpée.** La story
touche six modules (cinq plus `routes/onboarding`), d'une à trois lignes de production chacun, sans règle métier
changée, sans migration, sans changement d'API. Le découpage n'apporterait que des fusions intermédiaires et deux fois
les gates ; il ne préviendrait aucun recyclage, les dix issues étant indépendantes et déjà revues à leur ouverture.
Nombre de releases : une (celle de l'Epic 91).

*Décompte (L-10)* : les pages `routes/(app)/bank-accounts` et `routes/(app)/journal-entries/…` se comptent avec leur
domaine (`features/bank-accounts`, `features/journal-entries`) ; compter chaque dossier `routes/` à part, comme
`routes/onboarding`, donnerait sept modules avant la remédiation P1. **La remédiation P1 ajoute `products`
(`routes/(app)/products/+page.svelte`, relais de `onRetry`) : sept modules au décompte par domaine.** La dérogation a été
décidée sur six : son extension est soumise à Guy (§ *Proposé à Guy*, point 4). Le fichier d'epic
(`planning-artifacts/epic-91-nettoyage-menu-parametres.md`) compte encore cinq modules et ne dit pas la dérogation : à
mettre à jour par l'orchestrateur (cette remédiation n'écrit que dans la fiche).

## Critères d'acceptation

1. **#1081 — la barre de défilement ne jette rien.** Dans un champ de compte **strict** (sans `allowClear`) portant un
   brouillon, un `mousedown` sur le `<ul>` de la liste est empêché (`defaultPrevented`), le champ garde le focus, le
   brouillon et la liste restent.
2. **#1085 — aucun brouillon ne survit à un changement de mode.** (a) `value: 7` au départ (le compte 7 = « 7000 — … »
   dans la liste rendue au retour), mode dégradé ; un événement `input` « 07 » forcé sur le champ (`fireEvent` passe
   outre `readonly`) : `onSelect` n'est pas appelé, `input.value` reste `''` ; `rerender({ loadError: false, accounts })` :
   le champ affiche « 7000 — … ». (b) Harnais `monter` (réinjection), `value: 5`, liste chargée, « zzz » tapé ;
   `rerender({ loadError: true })` : le brouillon est jeté, `input.value` = `''` ; `rerender({ loadError: false })` : le
   libellé du compte 5. Les deux cas sont constatés **rouges sur la tête** avant le correctif (aujourd'hui, « 07 »
   appelle `onSelect(7)` et reste affiché ; « zzz » survit au passage en mode dégradé).
3. **#1166 et M-6 — en mode dégradé, aucune saisie ne choisit de compte.** Joué **deux fois**, `value: null` et
   `value: 5`, par le harnais `monter` (réinjection, comme un parent) : le champ porte `readonly`, `input.value` = `''`,
   son `placeholder` est « Liste des comptes indisponible » ; des événements `input` forcés (« abc », « 7.5 », « 1e3 »,
   « 3200 », « ␠12␠ », blanc) **n'appellent jamais `onSelect`** et `value` reste ce qu'elle était ; le motif de D3 est
   dans la région de statut, désigné par `aria-describedby` ; « Le compte déjà choisi est conservé. » paraît avec
   `value: 5`, non avec `value: null` ; `focus` puis `blur` n'appellent pas `onSelect` ; sur un champ `allowClear` avec
   `value: 5`, le bouton × est absent. Le bouton « Réessayer » appelle `onRetry` une fois par clic ; sans `onRetry`, il
   est absent. *Entrée* : l'événement suit son cours (test `i.` existant, attente inchangée). `loadError` repassé à faux :
   plus de `readonly`, plus de motif, plus de bouton. Chez les cinq parents (T2-bis) : un échec du chargement des comptes
   puis « Réessayer » réussi rend la liste au champ (un test par lieu de chargement, `fetchAccounts` simulé en échec puis
   en succès). **Ni « 3200 » ni « 1e3 » n'envoient plus d'identifiant.**
4. **#1168 — la ligne désignée s'annonce.** Liste ouverte et option désignée (par la saisie ou une flèche) : le champ porte
   `aria-activedescendant` = l'`id` de cette ligne, et cet `id` existe dans le DOM. Rien de désigné, liste fermée ou mode
   dégradé : l'attribut est absent.
5. **#1170 — le chargement se voit.** `value` posée, `accounts` vide, hors mode dégradé : le champ est vide, son
   `placeholder` est « Chargement… », il porte `aria-busy="true"`. Les comptes arrivés : le libellé du compte, plus de
   `aria-busy`. `value` nulle : le `placeholder` d'origine (« Compte » ou celui du parent).
6. **#1185 — le trait d'union vaut le tiret cadratin.** « 3200 - Honoraires », « 3200-Honoraires », « 3200 – Hon » (tiret
   demi-cadratin) et « 3200 - Hon » désignent le compte « 3200 — Honoraires » (brouillon non blanc, liste ouverte).
   Une saisie sans séparateur (« 3200 », « honor ») se comporte comme avant ; le nom d'un compte portant un trait
   d'union se cherche toujours tel quel.
7. **#1186 — le message ne survit pas à la disparition des comptes.** « zzz » refusé par *Entrée* (message affiché) ; la
   liste des comptes proposables se vide : le message disparaît.
8. **#1238 — la ligne désignée reste dans la vue, sur les deux listes.** Avec 25 comptes (liste du champ de compte) et 50
   contacts (`ContactPicker`), des flèches vers le bas désignent une ligne hors de la vue : `scrollIntoView` est appelé
   sur elle avec `{ block: 'nearest' }`. Liste fermée, ou rien de désigné, ou survol à la souris : aucun appel.
9. **#1335 — le texte collé n'est plus coupé.** Aucun des cinq champs d'ajout d'un interlocuteur ne porte `maxlength`. Un
   texte trop long (prénom de 71 caractères, par exemple) part tel quel ; le refus du serveur s'affiche sous le titre
   « Personnes de contact », le formulaire garde ce qui a été saisi.
10. **#1005 — la description d'un compte n'est plus coupée.** Les champs de description (création, modification,
    assistant de démarrage) ne portent pas `maxlength` ; un texte de plus de 60 caractères part tel quel et le refus du
    serveur (« La description ne peut pas dépasser 60 caractères ») s'affiche, dans les trois écrans. L'aide « 60
    caractères au plus » reste. Un texte de 60 caractères hors du plan de base (60 emojis sans sélecteur de variante,
    😀 U+1F600 : un emoji suivi de U+FE0F est refusé pour une autre raison, `comptes-bancaires.tex:8`) n'est plus coupé à
    30. Les deux attentes E2E `toHaveAttribute('maxlength', '60')` de `frontend/tests/e2e/bank-accounts-crud.spec.ts:225`
    (création) et `:247` (modification) sont **retournées** (`not.toHaveAttribute('maxlength')`), non supprimées.
11. **Aucune régression des consommateurs.** `npm run test:unit` : tous les tests de `AccountAutocomplete`,
    `ContactPicker`, `JournalEntryForm.*`, `ManualMatchModal`, `InvoiceForm` passent sans modification d'attente, hors
    les attentes qui changent, listées au Dev Agent Record : celles de `maxlength` de la description d'un compte bancaire
    (`bank-accounts-page.test.ts:264,276`, `onboarding-bank-step.test.ts:325`, `format.test.ts:135-138`) et les deux E2E
    de l'AC10 ; et, pour D3, le test du mode dégradé `AccountAutocomplete.test.ts:169-186` (« le brouillon tapé reste
    affiché au `blur` », qui attend `onSelect(7)`), **retourné** : plus d'appel, champ vide. Aucun test existant des
    interlocuteurs ne porte d'attente `maxlength` (`grep -nF maxlength lib/features/contacts/*.test.ts` : rien) ; ceux de la
    48-15 (`routes/(app)/contacts/contacts-page.test.ts:996-1080`, « aucun maxlength », fiche du contact) ne changent pas.
12. **Manuel** (FR) : chaque règle du § *Tâche « manuel »* y est écrite ; **PDF régénérés à la release seulement**.
13. **Recette visuelle** : une capture par état du § *Recette visuelle*, au Dev Agent Record et au prompt de la revue.
14. **Gates** : **gate complet** (`scripts/test-fast.sh`, ou `scripts/gate-ci.sh <base>`), base remise à zéro
    (`CLAUDE.md` § *Base de gate*), avant tout push, avant `done` et au dernier commit d'une boucle de revue : aucun
    fichier Rust ne change, mais les catalogues sont lus par des gardes de `kesh-api` (`textes_coherents.rs`,
    `audit_label_registry.rs`… : `grep -rlF 'messages.ftl' crates --include=*.rs`, M-4). Entre deux passes de revue, gate
    ciblé : `cargo nextest` de `kesh-i18n` et `-E 'binary(textes_coherents)'`. Frontend : `npm run check`,
    `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`. E2E complet local au dernier commit de code,
    « vert » au sens de `docs/testing.md` § *Les échecs attendus*.

## Tests rouges d'abord et mutations

Les tests s'écrivent **avant** le correctif, constatés rouges sur la tête de la branche, puis verts. Fichiers :
`lib/features/journal-entries/AccountAutocomplete.test.ts`, `lib/components/invoices/ContactPicker.test.ts`,
`lib/features/contacts/ContactPersonsManager.test.ts`, `routes/(app)/bank-accounts/bank-accounts-page.test.ts`,
`routes/onboarding/onboarding-bank-step.test.ts`, `lib/features/bank-accounts/format.test.ts` ; pour « Réessayer » (D3) :
`routes/(app)/journal-entries/journal-entries-list-page.test.ts`, `routes/(app)/journal-entries/[id]/journal-entry-page.test.ts`,
`routes/(app)/products/products-page.test.ts`, `lib/components/invoices/InvoiceForm.test.ts`, et un fichier neuf pour
`routes/(app)/journal-entries/conversion/` (aucun test de page aujourd'hui) ; `frontend/tests/e2e/bank-accounts-crud.spec.ts`
(AC10).

| AC | Test | Mutation (doit rougir) |
|---|---|---|
| 1 | `fireEvent.mouseDown(ul)` rend `false` (`defaultPrevented`) ; champ strict, brouillon et liste conservés | retirer l'`onmousedown` du `<ul>` |
| 2 | les deux cas de l'AC2 : (a) `value: 7`, mode dégradé, `input` forcé « 07 », retour de la liste : « 7000 — … » ; (b) `monter`, `value: 5`, « zzz », `rerender({ loadError: true })` : `''`, puis retour : libellé. **Constatés rouges sur la tête** avant tout correctif | retirer l'effet de D2 ; ne le déclencher que de vrai à faux (cas b) |
| 3 | `value: null` **et** `value: 5`, harnais `monter` : `readonly`, `placeholder`, motif et « compte conservé », `aria-describedby` ; `input` forcés (« abc », « 7.5 », « 1e3 », « 3200 », « ␠12␠ », blanc), `blur`, × absent : `onSelect` jamais appelé, `value` inchangée ; « Réessayer » → `onRetry` ; sans `onRetry`, pas de bouton ; retour de la liste : plus rien de tout cela. Un test par lieu de chargement (cinq) : échec puis « Réessayer » réussi rend la liste | remettre la branche `Number(...)` de `handleInput` ; retirer `readonly` ; garder `String(value)` dans `displayLabel` ; laisser le × en mode dégradé ; ne pas brancher `onRetry` chez un des cinq parents |
| 4 | flèche bas : `aria-activedescendant` = `id` d'une option présente ; rien de désigné / liste fermée / mode dégradé : absent | retirer l'attribut ; poser l'`id` sur le `<ul>` seulement ; ne pas le retirer en mode dégradé |
| 5 | `value: 7`, `accounts: []` : `placeholder` « Chargement… », `aria-busy` ; `rerender` avec les comptes : libellé | calculer le chargement sans `accounts.length === 0` (alors « Chargement… » à tort sur un compte non résoluble après chargement) |
| 6 | trois formes de séparateur + non-régression (« 3200 », nom à trait d'union) | ne normaliser que la saisie (le libellé garde son tiret cadratin : plus de correspondance) ; normaliser aussi le nom (« Frais-bancaires » ne se retrouve plus tel quel) |
| 7 | message affiché, `rerender` avec comptes proposables vides : message absent | retirer `active.length > 0` |
| 8 | `HTMLElement.prototype.scrollIntoView` posé en `vi.fn()` (puis supprimé en `afterEach`) : appelé avec `{ block: 'nearest' }` sur la bonne ligne, deux composants ; non appelé liste fermée, rien désigné | retirer l'effet ; appeler sur `highlight - 1` ; appeler aussi au survol |
| 9 | cinq champs sans `maxlength` (`hasAttribute('maxlength')` faux) ; envoi d'un prénom de 71 caractères : `createContactPerson` reçoit les 71 ; `ApiError` du serveur : alerte avec son message | remettre un `maxlength` sur l'un des cinq |
| 10 | trois écrans : `hasAttribute('maxlength')` faux (précédents : `bank-accounts-page-credit-card.test.ts:173-180`, `onboarding-motif.test.ts:323-330`) ; refus serveur affiché ; l'attente `maxlength === '60'` des tests existants (`bank-accounts-page.test.ts:264,276`, `onboarding-bank-step.test.ts:325`) et des E2E (`bank-accounts-crud.spec.ts:225,247`) est **retournée**, non supprimée ; `format.test.ts:135-138` part avec la constante | remettre `maxlength` sur l'assistant seul (le troisième site) |

Une mutation se joue **fichier touché ensuite** (`touch`) : cargo et vitest gardent un cache périmé sinon (leçon
`mutation-restauree-binaire-perime`). Chaque mutation s'écrit au Dev Agent Record avec son résultat.

## Tâches

- [ ] **T0 — Recontrôles** (tous AC) : relire les lignes citées au § *Ce qui se lit au code* sur la tête de la branche ;
  relancer le contrôle de recoupement contre les branches du jour ; poser les réponses de Q1 à Q4 : **faite**
  (2026-12-06), elles sont posées à la fiche ; **la réponse de Guy au § *Proposé à Guy (remédiation P1)* est requise
  avant T1**. Déjà vérifié à la validation P1 (L-11) : l'assistant de démarrage affiche le refus du serveur
  (`routes/onboarding/+page.svelte:92-96`, chaque `catch` passe par `errorMessageOf`, garde
  `onboarding-catch-guard.test.ts`) ; la page `bank-accounts` affiche `formError` (l. 1059 et 1129 ; alertes l. 1747 et
  2038) : AC10 tient sans code d'affichage neuf.
- [ ] **T1 — Tests rouges** (AC 1-10) : écrire les tests du tableau ci-dessus, constatés rouges un à un.
- [ ] **T2 — `AccountAutocomplete`** (D1, D2, D3, D4, D5, D6, D7) ; le petit module de défilement (D8) et son appel ;
  mise à jour des commentaires que le changement périme (l. 443-445, en-tête de `handleBlur`, commentaire du mode
  dégradé de `handleInput` l. 336, `products/+page.svelte:143-151`).
- [ ] **T2-bis — « Réessayer » chez les parents** (D3) : prop `onRetry` relayée par `JournalEntryForm` (vers ses champs de
  compte et `VatPurchaseAssistant`), `VatPurchaseAssistant`, `ConversionAssistant` ; une fonction qui ne recharge que les
  comptes, au même drapeau que le chargement initial, dans `routes/(app)/journal-entries/+page.svelte`,
  `[id]/+page.svelte`, `conversion/+page.svelte`, `products/+page.svelte` (`loadAccounts`, déjà isolée) et
  `InvoiceForm.svelte` (le `$effect` des l. 243-256 devient une fonction appelée par l'effet et par `onRetry`, même garde
  `cancelled`).
- [ ] **T3 — `ContactPicker`** (D8).
- [ ] **T4 — `ContactPersonsManager`** (D9).
- [ ] **T5 — Description d'un compte bancaire** (D10) : page `bank-accounts` (deux sites), assistant (un site),
  constante et son test.
- [ ] **T6 — Catalogues** : `account-autocomplete-load-failed`, `account-autocomplete-value-kept`,
  `account-autocomplete-retry` (neuves) ; `account-autocomplete-unavailable` et `product-form-revenue-account-load-error`
  (textes réécrits, D3, plus aucune invitation à saisir un identifiant), et le repli Svelte de chacune, dans fr-CH, de-CH,
  it-CH, en-CH ; recompter
  `sitesTotal` de `i18n-keys.test.ts` **depuis la source** (la 94 le change aussi : à refaire à la fusion).
- [ ] **T7 — Manuel** : § suivant.
- [ ] **T8 — Recette visuelle** : § suivant.
- [ ] **T9 — Gates** : AC 14. Gate ciblé entre deux passes de revue (`kesh-i18n`, `binary(textes_coherents)`, frontend) ;
  gate complet avant push, avant `done`, au dernier commit d'une boucle ; base remise à zéro avant le gate complet
  (`CLAUDE.md` § *Base de gate*).
- [ ] **T10 — Revue** : la boucle de `CLAUDE.md` § *Review Iteration Rule*, prompts versionnés à côté de la fiche, **le
  manuel nommé parmi les axes** (PDF aplati avant de greper), axes exercés et non exercés déclarés.

### Tâche « manuel » (règles visibles, FR)

Chapitres de `docs/manual/fr/chapitres/utilisateur/`, **le `.tex` seul** (aucun PDF commité dans une branche d'epic).

1. **`ecritures-comptables.tex`** (ligne 20, « **Compte** : sélection dans le plan comptable »), un paragraphe *Le champ de
   compte* qui dit, **pour tous les écrans qui l'emploient** : on tape le début du numéro ou un fragment du nom ; la liste
   propose vingt comptes au plus, actifs et imputables seulement (et du type attendu, hors devise quand l'écran ne les
   accepte pas) ; la ligne **désignée** (fond plein) est la seule qu'*Entrée* choisit, et elle reste dans la vue quand on
   parcourt la liste aux flèches ; un libellé retapé (« 3200 — Honoraires ») retrouve son compte, **avec un trait d'union
   comme avec un tiret** ; *Entrée* sur un texte non choisi n'envoie pas le formulaire (la liste s'ouvre, ou le
   message « Aucun compte ne correspond à cette saisie » s'affiche) ; un texte tapé et non choisi **est jeté** au départ du
   champ, le compte retenu réapparaît ; une valeur posée alors que les comptes se chargent s'annonce par « Chargement… » ;
   *Échap* ferme la liste ; les flèches ouvrent la liste, la flèche vers le bas part de la première ligne, la flèche vers
   le haut de la dernière ; sur un champ facultatif (compte de produit d'un article ou d'une ligne de facture, compte de l'écart
   d'un règlement groupé au rapprochement), le
   bouton × efface le compte, et un champ vidé puis quitté l'efface aussi — sauf pendant le chargement des comptes, où un
   champ vide n'efface rien ; sur un champ obligatoire, un champ vidé puis quitté réaffiche le compte retenu ; un compte
   retenu qui n'est plus utilisable porte la mention « Compte invalide — non imputable, archivé ou de type inattendu » ;
   **si la liste des comptes ne se charge pas**, le champ ne se remplit plus au clavier : il dit « Liste des comptes
   indisponible » et que le compte déjà choisi est conservé, et le bouton *Réessayer* relance le chargement ; aucun compte
   ne peut être choisi tant que la liste manque, et *Entrée* envoie le formulaire avec le compte déjà choisi.
2. **`facturation.tex`** (ligne 49, champ *Contact*) : la liste se parcourt aux flèches, la ligne désignée reste dans la
   vue, *Entrée* choisit la ligne désignée seule. La règle du texte tapé est **déjà écrite** (L-3, lue le 2026-12-06) :
   `facturation.tex:62` (sur la facture, un texte tapé mais non choisi bloque l'enregistrement et reste affiché), `:63`
   (champ vidé puis quitté : le client retenu réapparaît), `:64` (filtres des listes : le texte non choisi s'abandonne) ;
   n'y ajouter que les flèches et la ligne désignée qui reste dans la vue, à côté.
3. **`carnet-d-adresses.tex`** (lignes 58-64, personnes de contact) : les **bornes** — prénom et nom 70 caractères,
   fonction 100, e-mail 320 (et d'une forme d'adresse valable), téléphone 50 — ; **un texte collé trop long n'est pas
   coupé : il est refusé à l'ajout, avec le motif du serveur**, et la saisie reste dans le formulaire. Une adresse e-mail
   trop longue est refusée par le même motif qu'une adresse mal formée (« Format d'email invalide »,
   `contact_persons.rs:108-111`, L-6) : la phrase ne promet pas un motif qui nomme la borne.
4. **`comptes-bancaires.tex`** (ligne 8) et **`onboarding.tex`** (ligne 34) : la description de 60 caractères au plus **se
   compte en caractères** (un emoji compte pour un) ; **un texte plus long n'est pas coupé** : il est refusé, avec le
   motif, à l'enregistrement du compte comme à l'étape bancaire de l'assistant.

Chaque phrase se **greppe** sur les `.tex` avant la revue. Les traductions DE, IT, EN du manuel viendront plus tard
(`CLAUDE.md` § *Documentation à synchroniser*, 4-ter). L'annexe « Ce qui a changé » reçoit sa ligne à la release, par
l'orchestrateur (pas dans la story).

### Recette visuelle

Base de démonstration jetable (jamais le NAS), thème clair, 1440 px, backend lancé **depuis le worktree** (les
catalogues se lisent relativement au répertoire courant). Captures sous `kesh-gate-logs/e91-2/` :

1. Formulaire d'écriture : champ de compte, plan de 25 comptes au moins, **aux flèches**, la ligne désignée en bas de la
   liste visible ; avant et après (la liste défile).
2. Formulaire de facture : champ *Contact*, 50 contacts, même geste ; avant et après.
3. Champ de compte en **mode dégradé** (réponse de la liste des comptes en erreur, par `page.route` ou blocage réseau) :
   une ligne **vide** et une ligne **qui portait un compte** (écriture existante ouverte en modification), chacune avec
   le placeholder, le motif, « Le compte déjà choisi est conservé. » sur la seconde, et le bouton *Réessayer* ; puis
   *Réessayer* avec la réponse rétablie : la liste revenue, le libellé du compte gardé ; la page des articles en mode
   dégradé (avis réécrit).
4. Champ de compte à valeur posée **pendant le chargement** (réponse de la liste retardée) : « Chargement… » dans le champ.
5. Champ de compte : « 3200 - Hon » (trait d'union) avec la liste filtrée et la ligne désignée.
6. Fiche d'un contact Entreprise : un prénom de 71 caractères collé, *Ajouter* : le refus du serveur sous le titre ; le
   formulaire intact.
7. Compte bancaire : description de 61 caractères (puis de 31 emojis sans sélecteur de variante, 😀) : le refus du serveur, le texte intact, dans
   *Comptes bancaires* (création) **et** à l'étape bancaire de l'assistant.

Le clic sur la barre de défilement (AC 1) ne se montre pas en capture : il se prouve par le test.

## Dev Notes

- **Aucune migration, aucune route serveur, aucun droit changé** ; les bornes serveur (#1005, #1335) existent et
  refusent déjà (cf. tableau). Aucune borne à ajouter, contrairement à ce que prévoyait #1335 « sinon ajouter la borne serveur d'abord ».
- **`$derived` / `$effect` de Svelte 5** : D2 et D8 sont des effets ; le motif de `ContactPicker` (`untrack`, suivi d'un
  seul identifiant) est le modèle. `AccountAutocomplete` lit `highlightIndex` (un `$derived` réassignable) : l'effet de
  défilement suit l'**identifiant** de l'option désignée, non l'index seul.
- **Les cas rares s'écrivent** (`CLAUDE.md`) : le comportement d'une valeur persistée qui ne se résout jamais après le
  chargement (compte supprimé) n'est pas traité ici ; D5 n'annonce « Chargement… » que tant que `accounts` est vide.
  Un plan comptable vide et une valeur posée (cas hors usage réel) montrent « Chargement… » durablement : angle mort assumé,
  une phrase au manuel n'est pas justifiée. De même (L-2) : les trois dialogues de rapprochement ne passent pas
  `loadError` ; en cas d'échec, `ReconciliationProposals.svelte:256-261` pose `accounts = []`, et un champ qui porterait
  une valeur y montrerait « Chargement… » durablement (D5). Leur valeur part de `null` en pratique, et le champ n'y
  accepte de toute façon que les comptes de la liste : rien ne se fausse ; angle mort assumé.
- **Angles morts assumés du nouveau D3** (cas rares qui ne faussent rien) : dans un formulaire de dix lignes, le motif et
  le bouton *Réessayer* se répètent sous chaque champ de compte (le mode dégradé est rare ; un clic sur n'importe lequel
  recharge pour tous) ; deux clics rapprochés sur *Réessayer* lancent deux chargements, le dernier arrivé l'emporte, sur
  la même liste ; *Entrée* en mode dégradé envoie le formulaire avec la valeur gardée — sur un champ `allowClear` laissé
  vide, `null` (« suit le défaut de la société »), comme si le champ n'avait pas été touché : aucun compte n'est changé
  par un geste absent (M-2).
- **Le dessin de D3 protège les données** (`CLAUDE.md`, « ce qui protège les données se code toujours ») : il ferme
  M-6, chemin par lequel une saisie part sur un autre compte que celui voulu.
- **Écarts connus des issues** : les lignes de #1081, #1085, #1166, #1170, #1186 renvoient à une version plus ancienne du
  fichier (leur `:387-390` est aujourd'hui `:613-616`, etc.). Le défaut reste, la ligne a bougé.
- **Un seul défaut de logique, et il peut fausser les comptes** : le mode dégradé (D3 ; M-6, `Number()` indulgent
  compris). Le reste est du texte, des attributs et de la présentation.

### Modules (règle de splitting)

Voir **Q1** : `features/journal-entries` (avec les pages `routes/(app)/journal-entries/…`), `components/invoices`,
`features/contacts`, `features/bank-accounts` (avec la page `bank-accounts`), `routes/onboarding`, `kesh-i18n` : **six**
à la décision de Guy ; **sept** avec `products` (`routes/(app)/products/+page.svelte`), ajouté par la remédiation P1
(§ *Dérogation*, § *Proposé à Guy*, point 4). Les fichiers de test, la fiche et le manuel ne comptent pas.

## Notes de version

- Champ de compte : la ligne désignée au clavier reste dans la vue et est exposée aux lecteurs d'écran
  (`aria-activedescendant`) ; un clic sur l'ascenseur de la liste ne fait plus perdre le texte tapé ;
  « 3200 - Honoraires », avec un trait d'union, retrouve son compte ; pendant le chargement des comptes, le champ le dit.
- **Correction (peut fausser les comptes)** : si la liste des comptes ne se charge pas, le champ de compte n'accepte
  plus de saisie. Jusqu'ici, un numéro tapé (« 3200 ») partait comme identifiant interne et pouvait enregistrer
  l'écriture, la ligne de facture ou l'article sur un autre compte de la société. Le champ dit désormais que la liste
  manque, garde le compte déjà choisi et propose *Réessayer*.
- Liste des contacts : la ligne désignée reste dans la vue.
- Personnes de contact et description d'un compte bancaire : un texte trop long n'est plus coupé en silence ; il est refusé,
  avec le motif, à l'enregistrement.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche écrite (Sonnet 5.5), statut `drafted`. Dix issues relues au code sur `c91ced286` : **aucune déjà
  corrigée** ; les numéros de ligne de cinq d'entre elles sont périmés. Deux réserves déclarées : #1166 cache un défaut
  voisin (`Number()` indulgent : « 1e3 » envoie le compte 1000), fermé par la règle de D3 ; #1935 proposée, non comptée
  (Q2). **Signal de splitting déclaré** (Q1) : six modules, dont `routes/onboarding`, que le kickoff ne nommait pas
  (#1005 : l'assistant hérite) ; dérogation provisoire sous Q1. Recoupements contrôlés sur les Epics 70, 80, 89, 90, 93,
  94 : aucun recoupement bloquant. Aucune validation encore.
- 2026-12-06 — décisions de Guy inscrites (Q1 : variante (a), #1005 reste dans la story, dérogation de splitting définitive ; Q2 : #1935 sa propre story après la 89-7, retirée de « Proposée » et renvoyée au § *Renvoi* ; Q3 : le « 1e3 » reste dans la story ; Q4 : texte retenu, faute d'objection). Entrée passée non réécrite.
- 2026-12-06 — **Validation P1 (Opus) 0/1/6/11, remédiée ; passe P2 (Sonnet) à suivre.** Rapport :
  `kesh-gate-logs/e91/91-2-validation-P1.md`. **Réponse à M-6, établie au code de `main` (`772c228c1`) : oui, défaut en
  production** — en mode dégradé, un numéro tapé (« 3200 ») part comme identifiant interne, et le serveur accepte
  l'identifiant de tout autre compte actif et imputable de la société (`journal_entries.rs:226-300`,
  `invoices.rs:664-700`) : écriture, ligne de facture ou compte de produit d'un article sur un autre compte. P1
  possible, issue à ouvrir par l'orchestrateur ; aucune issue existante ne le couvre. Remédiation : **D3 redessiné, le
  mode dégradé n'accepte plus de saisie libre** (lecture seule, motif, *Réessayer* par une prop `onRetry` branchée aux
  cinq lieux de chargement, valeur gardée) ; ancienne variante gardée en une ligne comme option rejetée ; Q3 et Q4
  annotés, soumis à Guy au § *Proposé à Guy (remédiation P1)*, avec un septième module (`products`) qui étend la
  dérogation. Traitement des findings : H-1 et M-2 sans objet par le nouveau D3 (plus de texte tapé ; *Entrée* et
  champ `allowClear` vide écrits en angle mort) ; M-1 corrigé (AC2 à deux cas, rouges sur la tête) ; M-3 corrigé (deux
  attentes E2E retournées) ; M-4 corrigé (gate complet) ; M-5 corrigé (tâche « manuel » 1 complétée : ×, champ vidé,
  marqueur « Compte invalide », *Échap* et flèches, mode dégradé) ; M-6 corrigé par D3. L-1 corrigé (sept citations) ;
  L-2 corrigé (huit consommateurs ; dialogues de rapprochement en angle mort) ; L-3 corrigé (règle déjà au manuel,
  `facturation.tex:62-64`) ; L-4 corrigé ; L-5 corrigé (😀 sans sélecteur) ; L-6 corrigé (une phrase à la tâche
  « manuel » 3) ; L-7 corrigé (91-1c aux recoupements, avec les fichiers ajoutés par D3) ; L-8 corrigé (notes de
  version) ; L-9 corrigé (D2, les deux sens voulus) ; L-10 corrigé à la fiche (décompte écrit ; fichier d'epic à mettre à
  jour par l'orchestrateur) ; L-11 corrigé (T0). Aucun finding réfuté. Aucune entrée passée réécrite.
