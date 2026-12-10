# Story 70-1b-2 : la facture prend le prix à sa date — sélecteur d'articles et bouton « Prix du catalogue à cette date »

Status: drafted (réalignée le 2026-12-10 ; boucle de validation neuve à ouvrir)

> **Réalignée le 2026-12-10** sur `epic/70-factures-recurrentes` (tête `075201d27` : 70-1a, 70-1c, 70-1b-1 closes, `main`
> v0.26.0 reprise) après la suspension du 2026-12-03 (validation arrêtée après P6, 0/0/5/8 : base périmée). Le détail des
> changements est au Change Log, entrée « 2026-12-10 — réalignement sur epic/70 après la 70-1b-1 et main v0.26.0» ;
> **le signal de recyclage et la variante la plus simple à proposer au Project Lead sont en tête du Change Log.** Rapport
> P6 : `/home/gcorbaz/devel/kesh-gate-logs/701/70-1b-2-validation-P6.md`.

*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
Validations P1 à P6 faites le 2026-12-03 (voir le Change Log) ; la boucle recommence à P1 sur cette fiche réalignée.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**. Issues : **#1832**, au service de
**#223** (Epic 80). **Dépend de la 70-1a** (règle du prix à une date, routes) **et de la 70-1b-1** (close le 2026-12-10 :
elle a posé `ProductResponse.priceDate`, `getProduct(id, priceDate?)` et leurs tests ; cette fiche les **réemploie** et
n'ajoute que `priceDate` à la **liste**). **Dépend aussi de la 75-2** (`<fieldset disabled>` et gardes du formulaire,
dans `main` depuis la v0.23.1) : la lecture bloquante de DP17-bis s'y **branche** au lieu de le doubler (E2). Q8 (ordre
avec l'Epic 77) est **levée** : la 77-0 (un fichier par chapitre) et la 77-1a (chapitre *Facturation* réécrit) sont dans
`main`.

## Story

En tant que comptable,
je veux que la ligne de facture reprise du catalogue prenne **le prix en vigueur à la date de la facture**, et
pouvoir, **d'un clic**, reprendre les prix du catalogue à une nouvelle date,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** (production) : `kesh-i18n` (textes, quatre locales ; seuls les catalogues `messages.ftl` changent), le domaine
des factures du frontend (`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`,
`lib/features/invoices/invoice-lines.ts`), et `frontend/src/lib/features/products` pour le seul client API
(`products.api.ts`, `products.types.ts` : `priceDate` de la **liste**, rien d'autre). Les tests, la fiche, le manuel FR
(`docs/manual/fr/chapitres/utilisateur/facturation.tex`) et les helpers E2E ne comptent pas comme modules (CLAUDE.md
§ *La passe ciblée*). Borne de cinq respectée ; la story ne touche ni `kesh-api` ni `kesh-db`.

## Le code actuel (lu à `epic/70-factures-recurrentes` = `075201d27` — 70-1b-1 close, `main` v0.26.0)

*Les numéros de ligne sont ceux de cette base ; ils se relisent au développement (les désignations par titre ou par
nom de fonction font foi).*

- **Sélecteur d'articles** `frontend/src/lib/components/invoices/ProductPicker.svelte` (125 lignes ; seul appelant :
  `InvoiceForm.svelte` l. 1439) : `listProducts({ search: q, includeArchived: false, limit: 50 })` (l. 48), sans date ;
  `pick` rend le `ProductResponse` complet par `onSelect` (l. 74-77) ; la ligne de liste montre
  `{formatInvoiceTotal(p.unitPrice)} CHF · TVA {p.vatRate}%` (l. 113) ; textes en dur (« Sélectionner un produit »,
  « Rechercher un produit… », « Fermer ») ; un échec de lecture passe par `notifyError` (l. 53-54).
- **Client API (posé par la 70-1b-1, à réemployer)** : `products.types.ts` — `ProductResponse.priceDate` (l. 37, la date
  **demandée**) ; `products.api.ts` — `getProduct(id, priceDate?)` (l. 42-45, `encodeURIComponent`) et son test
  (`products.api.test.ts`, « getProduct avec priceDate »). **Reste à faire ici** : `ListProductsQuery`
  (`products.types.ts` l. 105-112) n'a pas `priceDate`, et `buildQueryString` (`products.api.ts` l. 19-27) ne
  l'écrit pas. Le serveur accepte `priceDate` sur la liste et sur `GET /api/v1/products/{id}`
  (`kesh-api/src/routes/products.rs` l. 68 et 76, 70-1a F8), borné aux années 1000 à 9999, et rend la `priceDate`
  **demandée** (le jour de Zurich si absente).
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` (1480 lignes) : `date`
  (l. 198, `todayLocal()` par défaut ; champ `invoice-date`, `bind:value={date}`, l. 1042) ; `onProductSelect` (l. 565)
  recopie nom, prix (`unitPriceFieldValue`), taux, compte dans une **ligne neuve** ; `lecturePrix` est un `const` local
  de `validateClient` (l. 736 : le nom est **pris**, d'où `lectureCatalogue` pour l'état de cette fiche) ;
  `reloadFromServer` (l. 939-1000) écrit `date = fresh.date` et remplace `lines` par `ligneDepuisReponse` ;
  `ContactPicker.svelte` n'a pas de prop `disabled` ; `AccountAutocomplete` (l. 1290) est déjà sous garde (89-8).
- **Ce que la 75-2 a posé et que cette fiche réemploie (E2)** : l'état `unknownOutcome` (l. 296) ; **un seul**
  `<fieldset class="m-0 min-w-0 space-y-6 border-0 p-0 disabled:opacity-60" disabled={unknownOutcome}
  data-testid="invoice-fields">` (l. 1024-1396) qui enveloppe **les champs, les lignes et les trois boutons d'ajout**
  (Contact, date, échéance, conditions, projet, tableau, « Ligne libre », « Depuis catalogue », « Commentaire »). Restent
  **hors** du `fieldset` : l'avis `invoice-unknown-outcome` et son bouton `invoice-resume-entry` (l. 1398-1423), le
  bandeau « Configurez les comptes de facturation » (l. 1015-1018, un lien) et le **pied** « Annuler »
  (`data-testid="invoice-form-cancel"`) / « Enregistrer » (`create-invoice-button`, **retiré** sous `unknownOutcome`,
  l. 1425-1434). **Gardes de fonction** déjà posées sur `unknownOutcome` : `onContactSelect` (l. 512), `addFreeLine`
  (l. 530), `addCommentLine` (l. 553), `onProductSelect` (l. 566), `removeLine` (l. 592, avec `submitting`,
  `conflictOpen`, `reloading`), `moveLine` (l. 615, idem), `onSubmit` (l. 802, **après** `e.preventDefault()` l. 789),
  l'`onclick` de « Depuis catalogue » (l. 1379), la sélection du compte de ligne (l. 1303), et `verrouille`
  (l. 1139 : ↑, ↓ et poubelle).
- **Lignes** `features/invoices/invoice-lines.ts` : `LigneFormulaire` (l. 31-43) sans champ d'article, avec `_uiKey`
  (jamais envoyé) ; `ligneDepuisReponse` (l. 51), `deplacerLigne` (l. 85) ; `ligneAEnvoyer` (l. 108-120) construit un
  **objet explicite** (pas de spread) : un champ `_…` n'y part jamais par construction.
- **Prix** `features/invoices/unit-price.ts` : `unitPriceFieldValue(raw)` (forme du champ pour un prix du serveur,
  « 1100.0000 » → `1100.00`) ; `unitPricePayload(saisie)` rend `string | null` (charge envoyée ; `null` pour une saisie
  vide, ambiguë ou illisible).
- **Dates** : `estDateStockable` (`shared/utils/date-filtre.ts` l. 19-25 : format, année ≥ 1000, date réelle) ;
  `formatSwissDate` (`shared/utils/swiss-date.ts`).
- **Tests Vitest** `InvoiceForm.test.ts` (2633 lignes) : le mock de `products.api` (l. 55-57) n'exporte que
  `listProducts` ; `notifyError` et `notifySuccess` sont mockés (l. 62) ; `pinClock()` (`shared/utils/pin-clock.test-helper.ts`)
  fige l'horloge à `2026-11-04T23:30:00Z`, soit le **2026-11-05 à Zurich** ; le `describe` de la 49-2 (l. 1919) exerce
  `submitting`, conflit et rechargement ; le `describe` de la 75-2 (l. 2324) porte les aides **locales** `choisir`,
  `monter`, `soumettre`, `rangs` et `gele = (el) => el.matches(':disabled')` (l. 2388, qui tient compte du `fieldset`
  ancêtre), et un **précédent** pour les gardes de fonction : « La cible est le bouton lui-même (jamais son icône) :
  `fireEvent` n'écarte pas un `disabled` » (l. 2611), sans retirer aucun attribut à la main.
- **i18n** : `i18n-keys.test.ts` — `sitesTotal: 4359` (l. 1492), `sitesNonResolus: 31` (l. 1493), `sitesGabarit: 13`
  (l. 1501) à `075201d27` ; les sept clés de la fiche sont libres dans les catalogues et dans `frontend/src`
  (relevé du 2026-12-10). `npm run lint-i18n-ownership` : les composants de `lib/components` n'ont pas de feature, donc
  des clés `invoice-…` y passent.
- **Manuel FR** (chapitre réécrit de la 77-1a, un fichier par chapitre depuis la 77-0)
  `docs/manual/fr/chapitres/utilisateur/facturation.tex` : `\subsection{Le prix et le taux de TVA d'une ligne}`
  (l. 163, `\label{sec:prix-taux-ligne}`), `\subsection{Le compte de produit d'une ligne}` (l. 191) dont la règle
  R047 « La copie a lieu une fois~: la ligne ne reste pas liée à l'article. » (l. 206) ; `\subsection{Créer une facture}`
  (l. 56). Il n'y a **plus** de `\section{Facturation QR Bill}` ni de `\subsection{Création d'une facture}`. Chaque
  `\subsection` suit `\keshconcept`, `\keshmiseenoeuvre`, `\keshregles` (`python3 -I scripts/langage-clair.py structure`).
  Les règles reportées d'un epic portent `% report epic N` (77-0 ; lu par des gardes). Le chapitre
  `carnet-d-adresses.tex` (l. 123-175, « Les prix datés d'un produit », 70-1b-1) dit déjà qu'« une facture déjà émise ne
  change jamais quand le prix de l'article change » : la nouvelle section s'y accorde.
- **E2E** : `frontend/tests/e2e/invoices.spec.ts` (l. 798 : « Depuis catalogue »), `invoice-line-reorder.spec.ts` ;
  `product-dated-prices.spec.ts` (70-1b-1) crée ses articles et ses prix **par l'API, en ligne** (`ctx.post('/api/v1/products')`,
  `…/prices`) : **aucun helper partagé** (`createProductViaApi`, `addPriceViaApi`, `archiveProductViaApi` absents d'
  `helpers/api-fixtures.ts`) ; `createFiscalYearViaApi(page)` (`api-fixtures.ts` l. 535) ne crée que l'exercice de
  **l'année du jour** ; `todayInZurich()` (l. 527) ; `ajouterJoursIso` (`helpers/dates.ts` l. 31).

## Recoupements avec les epics en cours (relevé du 2026-12-10)

- **Epic 100** (`origin/epic/100-socle-interface-suite`, suite de l'Epic 98 : 98-4 tableau commun, 98-5 formulaires,
  98-6 champ de date suisse, 98-7 erreurs qui restent) :
  - **garde `ui/tableaux-inventory.test.ts` (98-4)** : elle fixe **`InvoiceForm.svelte: 1`** `<table>` à la main. Cette
    fiche **n'ajoute ni ne retire aucun `<table>`** (le message du bouton est une zone `role="status"`, le sélecteur une
    liste) : la garde reste verte ; une table de plus la ferait rougir. Elle exige aussi que tout `<th>`/`<tr>` à
    gestionnaire de souris figure à l'inventaire `CLICS` : aucun n'est posé. À la fusion de l'epic dans `main`,
    **relire l'inventaire** (le fichier n'est pas encore dans `epic/70`) ;
  - **98-5 (`FormField`)** : pilote **Comptes analytiques** seulement ; le formulaire de facture est **écarté** du socle
    (« TVA du contributeur, 94-3b, 96-3 »). Aucun `FormField` ici ;
  - **98-6 (`DateInput`)** : pilotes = Comptes analytiques et filtres des Factures ; une garde des `type="date"` restants
    y listera `InvoiceForm` (`invoice-date` et `invoice-due-date`, l. 1042 et 1046). Cette fiche **n'ajoute aucun champ de
    date** ; elle lit `date` en `AAAA-MM-JJ`. **Si #1897 déploie `DateInput` sur `invoice-date`**, l'état `date` doit rester
    `AAAA-MM-JJ` (c'est ce qu'`estDateStockable` et `getProduct` consomment) et les tests qui posent la date
    (`fireEvent.input` sur `#invoice-date`) se reprennent : à relire à la reprise de cet epic ;
  - **98-7 (erreurs qui restent)** : un `notifyError` devient persistant jusqu'à sa fermeture. L'échec du bouton reste
    dans **sa zone `role="status"`** (jamais un toast, E2) ; l'échec de chargement du sélecteur garde son `notifyError`
    d'origine (non modifié par cette fiche).
- **Socle de l'interface de l'Epic 98 (`main` v0.26.0)** : `PageHeader`, `StatusBadge`, `ui/table`, `Amount` ne servent
  pas ici — pas de titre de page, de pastille ni de tableau neufs. `Amount` s'emploie « pour tout montant d'une colonne
  ou d'un total » : la ligne du sélecteur n'est ni l'un ni l'autre, le montant garde donc `formatInvoiceTotal` en texte
  (arbitrage de la fiche, à confirmer en revue). `gabarit-inventory.test.ts` (98-3) : aucun `<h1>` ajouté.
- **89-8** : la garde `features/accounts/account-autocomplete-retry-inventory.test.ts` compte les balises
  `<AccountAutocomplete`. Cette fiche **n'en ajoute aucune** ; si le développement en ajoutait une, la garde s'étend dans
  le même commit (`loadError=` et `onRetry=`, ou entrée à `SANS_LOAD_ERROR` avec motif).
- **89-7 (taux désactivé)** : le bouton ne relit **que le prix** ; une ligne au taux désactivé le garde, avec sa marque
  « (désactivé) » et le refus à l'enregistrement (`validateClient`). Rien à coder ; AC-3 (b) vérifie « taux inchangé ».
- **75-2, `main` v0.23.1** : mécanisme du gel réemployé (E2) ; ses tests (`describe` l. 2324) restent verts.
- **Epic 77** : les règles s'écrivent dans le chapitre réécrit (AC-10). **Epic 80** (factures récurrentes) : la colonne
  `invoice_lines.product_id` y reste « à étudier » (DP11) ; aucun recoupement de fichier.
- **70-1b-1** : close ; la fusion d'`epic/70` dans la branche de la story a **déjà** `getProduct(id, priceDate?)` ; les
  catalogues, `i18n-keys.test.ts` (`sitesTotal`) et le manuel sont ceux de `075201d27`.

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend le prix **rendu pour cette date**. La liste du
  sélecteur affiche le prix **à cette date** et l'étiquette « prix au <date> » (date par `formatSwissDate`, texte par
  `i18nMsg`, clé `invoice-…`). La date n'est envoyée que si elle est **stockable** au sens d'`estDateStockable`,
  jamais par une expression réécrite à la main ; vide ou incomplète, le paramètre est **omis**, le serveur prend le
  jour de Zurich. **Source unique de l'étiquette** : elle lit **toujours** la `priceDate` **de la réponse** ; absente,
  pas d'étiquette ; jamais la date de la facture ni `todayLocal()`. Avant le premier prix d'un article, le serveur rend
  le premier prix (DP4) : l'écran recopie ce qu'il reçoit. **Aucune règle de prix à une date n'est réécrite côté
  écran** : `product-prices.ts` (70-1b-1, `entreeEnVigueur`) sert à l'historique d'**un** article ; ici le prix vient
  toujours du serveur.
- **E2 — changer la date ne déclenche rien ; un bouton relit les prix au clic (DP17, qui remplace DP6).**
  - **Changer la date** (champ `invoice-date`) : aucune lecture, aucun message, aucune minuterie. Les lignes gardent
    leur prix. Aucun gestionnaire n'est attaché au champ date pour cette story, et aucun `$effect` sur `date`.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` gagne `_productId?: number` et
    `_pickedPrice?: string | null` (`null` ou absent : « non posé » ; c'est le type que rend `unitPricePayload`), jamais
    envoyés au serveur (comme `_uiKey` ; `ligneAEnvoyer` construit un objet explicite) ; `onProductSelect` pose
    `_productId` et `_pickedPrice = unitPricePayload(<valeur écrite dans le champ>)` ; `addFreeLine`, `addCommentLine`
    et `ligneDepuisReponse` ne les posent pas. La ligne ne garde pas l'article côté serveur (70-1a F6, F8) : **les lignes
    déjà enregistrées d'un brouillon rouvert n'ont pas de lien** et ne sont jamais éligibles ; une ligne prise au
    catalogue **après** la réouverture a son lien. Limite **assumée et écrite au manuel** (DP11) ; la colonne
    `invoice_lines.product_id` est à étudier avec l'Epic 80.
  - **Ligne éligible** : ligne chiffrée, `_productId` posé et `_pickedPrice` non nul, prix **non retapé** :
    `unitPricePayload(unitPrice)` n'est pas `null` et **égale** `_pickedPrice`. Les deux charges sont lisibles par
    `Big` par construction ; elles se comparent en `Big` (`eq`), si bien que « 1'000 » retapé sur « 1000.00 » n'est
    pas un prix retapé, et qu'une ligne retapée puis **remise** à la valeur d'origine redevient éligible. Une saisie
    vide, ambiguë ou illisible rend la ligne inéligible, sans exception. **La description ne compte pas** : une ligne
    dont seule la description a changé reste éligible. À l'étape 5, c'est **le prix rendu** qu'on compare à
    `_pickedPrice` (la charge du prix tel qu'écrit à la dernière prise ou mise à jour), **jamais** au texte du champ.
  - **Le bouton « Prix du catalogue à cette date »** se place avec les boutons d'ajout, sous le tableau des lignes,
    **dans le `fieldset` de la 75-2** (il est donc gelé comme eux). Il est **inactif** (`disabled`, visible) quand : une
    lecture est en cours ; `submitting`, `conflictOpen` ou `reloading` ; la saisie est gelée (`saisieGelee`, ci-dessous) ;
    la date affichée n'est pas stockable (`estDateStockable`) ; aucune ligne n'est éligible.
  - **Au clic** : le gestionnaire revérifie ces conditions (il ne fait rien si l'une manque), puis :
    1. **efface le message du clic précédent**, lit **la date affichée à cet instant** (`date`), la mémorise
       (`dateDuClic`) et **bloque le formulaire** (`lectureCatalogue = true`, voir *Lecture bloquante*). Il n'y a ni
       jeton de clic, ni empreinte des lignes, ni comparaison de date à la réponse : rien ne peut changer pendant la
       lecture (DP17-bis) ;
    2. dans **un seul `try { … } catch { … } finally { … }`** : appelle `GET /api/v1/products/{id}?priceDate=<dateDuClic>`
       (`getProduct(id, dateDuClic)`) **une fois par article distinct** des lignes éligibles, toutes les lectures
       ensemble ;
    3. **tout ou rien** : si une seule lecture échoue, **aucune ligne ne change** et le `catch` écrit le message
       d'échec ;
    4. sinon, **toutes les nouvelles valeurs se calculent d'abord** (une exception de `Big` ou de
       `unitPriceFieldValue` va au `catch` et ne laisse aucune ligne à moitié changée), **puis** s'écrivent : pour chaque
       ligne éligible dont le prix rendu **diffère** (en `Big`) de `_pickedPrice`, retrouvée par son `_uiKey` :
       `unitPrice = unitPriceFieldValue(<prix rendu>)` et `_pickedPrice = unitPricePayload(unitPrice)`. Rien d'autre ne
       change (ni description, ni quantité, ni taux, ni compte). Le message dit le nombre de lignes **dont le prix a
       changé** : « N lignes mises à jour au <date> » (`<date>` = `formatSwissDate(dateDuClic)`), ou « Aucune ligne à
       mettre à jour » si ce nombre est nul ;
    5. `finally` : `lectureCatalogue = false` (le formulaire se réactive, **succès ou échec**), puis `await tick()` et
       le **focus revient sur le bouton**, par **`bouton?.focus()`** (après « Annuler » pendant la lecture, la
       page est partie et la référence `bind:this` vaut `null`, comme dans `moveLine`) : le bouton cliqué était
       inactif, et sans cela le focus tombe sur `body`.
    - **Pluriel : deux clés plates, pas de sélecteur Fluent.** `i18nMsg` lit un dictionnaire que le serveur
      pré-résout **sans arguments** : un `select` y est figé sur sa branche `*[other]` (piège établi par
      `i18n.svelte.test.ts`, « un sélecteur Fluent arrive AMPUTÉ »). Deux clés : `invoice-catalog-prices-updated-one`
      (« 1 ligne mise à jour au { $date } ») et `invoice-catalog-prices-updated-other` (« { $count } lignes mises à jour
      au { $date } ») ; le code choisit la clé selon le nombre (1 ou autre).
    - **Défense en profondeur** : les revérifications du gestionnaire (conditions de l'état inactif) ne sont pas
      atteignables **par un clic réel** (le bouton est alors inactif) ; elles se testent comme les gardes de la 75-2, par
      `fireEvent.click` sur le bouton lui-même (AC-3 (j'''), qui ne retire aucun attribut). De même la condition
      `lineType`.
    - **Un échec de lecture** ne change aucune ligne et affiche le message d'échec **dans la zone `role="status"`,
      jamais dans un toast** (« Annuler » reste actif pendant la lecture : un échec arrivant après la navigation
      s'écrit dans un composant démonté, sans effet, et ne doit pas faire surgir un toast sur une autre page) ; le
      formulaire se réactive dans tous les cas.
  - **Lecture bloquante (DP17-bis), par le gel de la 75-2.** Un seul état dérivé, **`saisieGelee = unknownOutcome ||
    lectureCatalogue`** (`$derived`), remplace `unknownOutcome` **dans le `disabled` du `fieldset` existant** et **dans
    chacune de ses gardes de fonction** (`onContactSelect`, `addFreeLine`, `addCommentLine`, `onProductSelect`,
    `removeLine`, `moveLine`, la sélection du compte de ligne, l'`onclick` de « Depuis catalogue », `onSubmit`, et
    `verrouille` pour ↑, ↓ et la poubelle). **Aucun second `fieldset`** ; l'étendue, les classes (`min-w-0`,
    `space-y-6`, `disabled:opacity-60`) et le `data-testid="invoice-fields"` restent ceux de la 75-2. Ce que le
    `fieldset` **ne couvre pas**, par construction de la 75-2 :
    - **« Annuler »** (`invoice-form-cancel`) reste actif : il est dans le pied, **hors** du `fieldset`, et reste **hors**
      de toute expression de gel (c'est une navigation, non une modification) ;
    - **« Enregistrer » / « Créer la facture »** (`create-invoice-button`) est aussi dans le pied : son `disabled` gagne
      `|| lectureCatalogue` (le `{#if !unknownOutcome}` qui l'entoure reste), et `onSubmit` rend la main sous
      `saisieGelee` (garde **après** `e.preventDefault()`, la forme de la 75-2 : l'envoi implicite par Entrée dans un
      champ n'ouvre jamais l'envoi natif) ;
    - le **bandeau** « Configurez les comptes de facturation » reste un lien actif, comme « Annuler » (le manuel dit
      « sauf Annuler et les liens ») ;
    - le sélecteur d'article et la modale de conflit sont hors du `<form>` (dialogues en portail) : le premier ne
      s'ouvre que par « Depuis catalogue » (gelé), la seconde que par un 409 (impossible, « Enregistrer » étant gelé).
    L'indicateur « lecture des prix… » (texte neuf, `invoice-…`) s'affiche près du bouton. La lecture dure quelques
    centaines de millisecondes, bornées par le délai du client API (`REQUEST_TIMEOUT_MS` = 30 000, `api-client.ts`
    l. 42) : voir *Charge des lectures*. Ni l'enregistrement, ni la modale de conflit, ni le rechargement, ni un
    changement de date ou de ligne ne peuvent donc survenir pendant elle ; **aucune réponse n'est jamais à écarter**. Il
    n'y a pas de raccourci à garder : Ctrl+S envoie `kesh:save`, que seul `JournalEntryForm` écoute. **Le gel grise le
    formulaire** (`disabled:opacity-60`, hérité de la 75-2) : c'est un état visible, écrit au manuel et à Q10.
  - **Message** : une zone `role="status"` près du bouton, présente avant tout clic (vide), comme la zone d'annonce de
    la 49-2. Un nouveau clic remplace le message ; `reloadFromServer` l'efface, sans condition.
  - **Identifiants de test** : `data-testid="invoice-catalog-prices-button"` (bouton),
    `data-testid="invoice-catalog-prices-status"` (zone `role="status"`),
    `data-testid="invoice-catalog-prices-reading"` (indicateur) et `data-testid="invoice-product-price-date"`
    (étiquette « prix au <date> » du sélecteur) ; sous la modale de conflit, la bibliothèque de dialogue masque le reste
    de la page, et une requête par rôle n'y trouve pas le bouton.
  - Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons, `invoices/[id]/edit/+page.svelte`)
    et l'avoir n'a pas de sélecteur d'articles : le bouton ne les concerne pas.

## Critères d'acceptation

1. **Client API** : `ProductResponse.priceDate` et `getProduct(id, priceDate?)` **existent** (70-1b-1, avec leurs
   tests) : cette fiche **n'y touche pas**. Elle ajoute `priceDate?` à `ListProductsQuery` et à `buildQueryString`
   (écrit comme `getProduct`, par `URLSearchParams`), et **un test** à `products.api.test.ts` (présent : chaîne de
   requête avec `priceDate=2027-01-15` ; absent : pas de `priceDate`). La garde « omis s'il est incomplet »
   appartient à l'**appelant** (`ProductPicker`), non au client API, qui envoie ce qu'on lui donne.
   **Mocks des tests neufs** (`describe` à part en fin d'`InvoiceForm.test.ts`, sous `pinClock()` : jour de Zurich
   simulé = 2026-11-05). Le mock de `products.api` est étendu (`getProduct`). Deux articles factices :
   **A** (id 501, « Loyer, objet A ») : 1000.00 dès le 2026-11-01 (son premier prix), 1100.00 dès le 2027-01-01 ;
   **B** (id 502, « Loyer, objet B ») : 500.00 dès le 2026-11-01, 550.00 dès le 2027-01-01. Les prix sont rendus à
   quatre décimales (« 1100.0000 »), comme le serveur. Le mock de `listProducts` et de `getProduct` **applique la
   règle du prix à une date** :
   - `priceDate` fourni → le prix en vigueur à cette date (avant le 2026-11-01, le premier prix : DP4) et
     `priceDate` = la date fournie ;
   - `priceDate` absent → la règle appliquée au **2026-11-06**, jour du serveur simulé, distinct du jour client
     simulé (2026-11-05), et `priceDate: '2026-11-06'` ; sans quoi une étiquette lue de `todayLocal()` passerait.
   Les mocks existants de `listProducts` d'`InvoiceForm.test.ts` restent tels quels (articles **sans** `priceDate`).
   **Aides de test** : celles du `describe` de la 75-2 (`choisir`, `monter`, `soumettre`, `rangs`, `gele`, `settle`)
   sont locales à ce `describe` ; **les remonter au niveau du fichier** (déplacement sans changer leur corps, la 75-2
   reste verte) plutôt que les recopier (DRY).
2. **Sélecteur (E1)**, Vitest :
   - (a) facture datée du 2027-01-15, article A choisi → la ligne porte `1100.00` **et**
     `listProductsMock.mock.calls[…][0].priceDate === '2027-01-15'` ;
   - (b) datée du 2026-12-20 → `1000.00` ; datée du 2026-10-15, avant le premier prix → `1000.00` (témoin de DP4,
     règle du serveur ; l'écran recopie le prix rendu) ;
   - (c) date incomplète (année `0202`) ou vide → paramètre `priceDate` **absent** de l'appel, aucun toast d'erreur ;
   - (d) étiquette « prix au <date> » : elle lit **toujours** la `priceDate` de la réponse, formatée par
     `formatSwissDate` : date de facture valide 2027-01-15 → « 15.01.2027 » (le mock rend la date demandée) ; date
     vide ou incomplète → « 06.11.2026 » (jour du serveur simulé), jamais « 05.11.2026 » ;
   - (e) avec un mock existant (article sans `priceDate`), **même pour une date valide** : aucun « prix au undefined »,
     pas d'étiquette, jamais la date de la facture en repli ;
   - le composant garde ses textes en dur existants (« Sélectionner un produit », « Fermer ») : AC-6 ne vise que les
     textes **neufs** de `ProductPicker.svelte`.
3. **Le bouton (E2)**, Vitest. Sauf mention, deux lignes prises au catalogue le 2026-12-20 (A, puis A de nouveau) à
   `1000.00`, puis la date changée au 2027-01-15. Les réponses de `getProduct` sont des promesses différées quand le
   test le demande. **Une ligne retapée, puis remise à la valeur d'origine, redevient éligible** (règle visible, (c)).
   - (a) **changer la date ne déclenche rien** : après le changement (événements `input` et `change`) et le rendu,
     `getProductMock` n'a pas été appelé, **`listProductsMock` n'a pas été rappelé depuis son dernier état** (nombre
     d'appels relevé avant le changement), les deux lignes restent à `1000.00`, la zone de message est vide ;
     (a') **identifiants** : le bouton et la zone se retrouvent par `invoice-catalog-prices-button` et
     `invoice-catalog-prices-status` ;
   - (b) **clic** : `getProductMock` est appelé **une seule fois** (un article distinct), avec `(501, '2027-01-15')` ;
     les deux lignes passent à `1100.00` (forme du champ, depuis « 1100.0000 ») ; description, quantité, **taux** et
     compte inchangés ; message « 2 lignes mises à jour au 15.01.2027 », **avec un dictionnaire servi comme le
     serveur** : le test charge le dictionnaire par `loadI18nMessages`, `apiClient.get` **espionné** (`vi.spyOn`, non
     mocké au niveau du module : `isApiError`, du même module, sert au formulaire), avec les deux clés `-one` et
     `-other` pré-résolues **sans arguments** ; `_messages`, état du module, est **remis à vide** en `afterEach`
     (`loadI18nMessages` sur `{}`) pour ne pas fuir vers les tests suivants du fichier ; le test vérifie la forme
     plurielle. Puis date remise au 2026-12-20 et nouveau clic, sans retoucher les prix : les deux lignes reviennent
     à `1000.00` (preuve que `_pickedPrice` a suivi) ; (b') même dispositif, mais **une seule ligne A** (non le
     montage par défaut à deux lignes) → « 1 ligne mise à jour au 15.01.2027 » (et non « 1 lignes ») : le test est
     rouge si le code n'a qu'une clé ;
   - (c) une ligne A retapée à `1050` avant le clic n'est **pas** touchée, l'autre l'est ; message « 1 ligne mise à
     jour au 15.01.2027 » ; **puis la ligne retapée est remise à `1000.00`** : elle redevient éligible, un nouveau clic
     la met à `1100.00` ;
   - (c') une ligne A retapée à `1'000` (même montant, autre forme) **reste éligible** et passe à `1100.00` ;
   - (d) une ligne A dont **seule la description** a changé (« Loyer janvier ») reste éligible et passe à `1100.00` ;
     sa description reste « Loyer janvier » ;
   - (e) une ligne libre et une ligne de commentaire ne sont jamais éligibles : avec elles seules, le bouton est
     inactif ; avec une ligne A en plus, le clic ne touche qu'elle ;
   - (f) un brouillon ouvert (`invoice` fourni, lignes enregistrées) : bouton **inactif**, aucun `getProduct`, à
     l'ouverture, après un changement de date, et après `reloadFromServer` ; (f') dans ce brouillon, une ligne
     **ajoutée** depuis le catalogue → bouton actif ; date changée, clic → `getProduct` n'est appelé que pour
     l'article de cette ligne, seule elle change, les lignes enregistrées gardent leur prix ; (f'') même règle après
     un « Recharger » (`reloadFromServer` ne pose aucun lien) ;
   - (g) date vide ou incomplète (`0202`) → bouton inactif, aucun appel ;
   - (h) **aucun écart** : clic à une date où le catalogue donne les prix affichés (2026-12-20) → lignes inchangées,
     message « Aucune ligne à mettre à jour » ;
   - (i) **tout ou rien** : une ligne A et une ligne B ; la date est **changée avant le clic** (sans écart de prix,
     N20 ne serait pas tuée) ; la lecture de B échoue → aucune des deux ne change, message d'échec ;
   - (j) **pendant la lecture** (montage par défaut, promesse différée, formulaire bloqué, DP17-bis) : le bouton est
     `toBeDisabled()` (sous un `fieldset`, l'attribut n'est pas porté par chaque contrôle : `toBeDisabled()` et
     `:disabled` lisent aussi le `fieldset`) et l'indicateur « lecture des prix… » est présent ; **le message d'un clic
     précédent** (« 2 lignes mises à jour… », obtenu avant) **a disparu** dès le clic suivant, pendant la lecture ;
   - (j') **assertion générique** : **avant le clic**, le test relève l'ensemble des `input`, `select`, `textarea` et
     `button` du `<form>` qui sont **actifs** (`!gele(el)`) **sauf « Annuler »** (`invoice-form-cancel`) ; ↑ de la ligne 1
     et ↓ de la dernière sont déjà inactifs et n'en font pas partie. **Pendant la lecture, tout cet ensemble est
     `gele`** (il attrape un contrôle oublié, Contact, Échéance, Conditions et Projet compris, ainsi que
     « Enregistrer » qui est **hors** du `fieldset` : son propre `disabled`). Le test vérifie que l'ensemble relevé n'est
     pas vide et contient « Enregistrer », la date, le prix d'une ligne et les gestes de ligne ; **« Annuler » est
     asserté `not.toBeDisabled()`** (la règle « Annuler reste actif » a son test, et sa mutation N46) ; le bandeau-lien
     « Configurez les comptes de facturation » n'est pas dans l'ensemble (il reste actif) ;
   - (j'') **la réponse résolue** : tout l'ensemble relevé en (j') est de nouveau actif (`!gele`), l'indicateur
     disparaît, le **focus est sur le bouton** (`document.activeElement`) et les lignes sont à `1100.00` ; **même chose
     quand la lecture échoue** (promesse rejetée) : contrôles réactivés, focus sur le bouton, lignes inchangées, message
     d'échec **dans la zone `role="status"`, aucun toast** (`notifyError` non appelé) ; **« Annuler » pendant la
     lecture** (`goto` mocké, la lecture résolue ensuite) : aucune exception non rattrapée (`?.focus()`) ;
   - (j''') **gardes de fonction, dans un test à part de (j'')** et **sans retirer aucun attribut** (précédent de la
     75-2, l. 2611) : pendant la lecture, `fireEvent.click` **sur le bouton lui-même** (jamais son icône) — (1) la
     poubelle d'une ligne ne la retire pas (`removeLine`), (2) ↓ ne la déplace pas (`moveLine`), (3) « Depuis
     catalogue » n'ouvre pas le sélecteur (garde de l'`onclick`, `listProductsMock` non appelé), (4) « Ligne libre » et
     « Commentaire » n'ajoutent rien, (5) un clic sur le bouton « Prix du catalogue » lui-même n'ajoute **aucune
     seconde lecture** (revérification de `lectureCatalogue` au gestionnaire : `getProductMock` reste à un appel) ;
     (6) **un `submit` sur un formulaire envoyable** (contact choisi, lignes valides, réglages de facturation complets,
     comme le montage de la 75-2) n'appelle ni `getInvoiceSettings` ni `createInvoice` ni `updateInvoice` (`onSubmit`,
     Entrée dans un champ), **et le même `submit` envoyé après la fin de la lecture appelle bien
     `getInvoiceSettings`** (témoin positif : sans lui, un formulaire non envoyable rendrait (6) vert à vide) ; la garde
     de `onSubmit` est **après `e.preventDefault()`** ;
   - (k) dans un brouillon ouvert, une ligne A ajoutée depuis le catalogue, date changée, clic (message affiché) ;
     puis enregistrement : bouton inactif pendant `submitting` ; réponse 409 → bouton inactif pendant la modale de
     conflit ; « Recharger » avec une relecture différée → bouton inactif pendant le rechargement ; après la relecture,
     la zone de message est **vide** (harnais du `describe` de la 49-2) ; **« Annuler » pendant le rechargement**
     (`reloading` seul, la modale fermée, comme le test « AC5 (L10) » de la 49-2) → bouton **toujours inactif** (N26) ;
     le gel de la lecture ne couvre pas ces trois états, d'où N24 à N26 ;
   - (l) **issue inconnue (75-2, dans `main`)** : le bouton est inactif quand `unknownOutcome` est vrai (même `fieldset`,
     même `saisieGelee`) et **se réactive à « reprendre la saisie »** ; test ordinaire de cette story (la 75-2 y est) ;
     témoin : sous `unknownOutcome`, `lectureCatalogue` est faux et l'indicateur « lecture des prix… » **absent** ;
   - (m) **charge envoyée** : `ligneAEnvoyer` d'une ligne portant `_productId` et `_pickedPrice` rend un objet
     strictement égal à celui d'une ligne sans ces champs (égalité stricte) : ils ne partent jamais au serveur ;
4. **Une facture émise ne change jamais**, vu de l'écran, E2E. **Dates relatives au jour** J = `todayInZurich()`
   (`tests/e2e/helpers/api-fixtures.ts`), décalées par `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais
   `new Date()` : D = J+20 (date des factures), V = J+10 (date du prix ajouté après coup). V ≠ J, puisque le premier
   prix de l'article est daté du jour de sa création (`add_price` refuse une date déjà prise, 409), et V ≤ D. Le test
   crée l'exercice de l'année de D s'il en a besoin (helper à paramètre d'année, voir plus bas).
   - Un article à 1000.00 créé par l'API ; une facture validée et un brouillon, datés de D, montés depuis cet article
     **avant** l'ajout du prix (lignes à 1000.00).
   - Un prix de 1200.00 ajouté à V **par l'API** (`POST …/prices`, indépendant de l'écran de la 70-1b-1 ; il exige la
     `version` de l'article, relue après chaque ajout ; **session administrateur** : un prix daté du futur est permis
     au comptable (70-1c), mais le test n'en dépend pas).
   - **Non-vacuité** : avant de rouvrir les factures, le test asserte que `GET /products/{id}?priceDate=D` rend
     1200.00.
   - La facture validée et le brouillon rouverts montrent 1000.00.
   - **Observateur réseau** : `page.on('request')` relève toute requête dont l'URL contient `/api/v1/products` (sans
     barre finale : la liste, `…/products?search=…`, en fait partie), **posé après le chargement du brouillon**
     (réseau au repos, sans quoi les requêtes de chargement parasitent l'assertion). Dans le brouillon rouvert, la date
     passe à D+1 ; après une attente d'**une seconde** (seule elle compte : `waitForLoadState('networkidle')`, appelé
     sur un réseau déjà au repos, se résout aussitôt) puis le réseau au repos, aucune requête relevée, le bouton « Prix
     du catalogue à cette date » est inactif, la ligne reste à 1000.00.
   - **Témoin positif**, dans le même brouillon : une ligne ajoutée depuis le catalogue (1200.00, « prix au » D+1) ;
     le bouton devient actif ; **le relevé est vidé juste avant le clic** (la liste du sélecteur y a laissé ses
     requêtes) ; clic → l'observateur relève **une** requête dont l'URL est `/api/v1/products/<id>?priceDate=<D+1>`
     (filtre sur ce chemin), et la ligne enregistrée reste à 1000.00.
   - **Helpers à écrire dans `helpers/api-fixtures.ts`** (aucun n'existe ; `product-dated-prices.spec.ts` les écrit en
     ligne) : `createProductViaApi`, `addPriceViaApi` (relit la `version`), `archiveProductViaApi`, et un
     **paramètre d'année** à `createFiscalYearViaApi(page, year?)` (défaut : l'année du jour ; **tolère un exercice déjà
     présent**) : D et D_tard tombent dès décembre dans l'année suivante. Les deux specs partagent ces helpers.
5. **E2E** `frontend/tests/e2e/invoice-dated-prices.spec.ts` (neuf) : parcours « préparer en décembre la facture de
   janvier », en dates relatives (mêmes helpers qu'AC-4) : article « Loyer, objet A » créé par l'API à 1000.00
   (premier prix daté de J), puis 1100.00 ajouté à V = J+30 (montants factices, **aucune donnée réelle**) ; D_tôt =
   J+10, D_tard = J+40 ; exercice de l'année de D_tard créé s'il le faut.
   - Une facture datée de D_tard, ligne prise au catalogue : 1100.00, étiquette « prix au <D_tard> ».
   - Une autre datée de D_tôt : 1000.00. Dans celle-ci, la date passe à D_tard : la ligne **reste** à 1000.00 ; clic
     sur « Prix du catalogue à cette date » : 1100.00 et le message « 1 ligne mise à jour au <D_tard> » (dictionnaire
     **réel** du serveur : second test qui tue N30).
   - **Article archivé** : une troisième facture, datée de D_tôt, ligne prise au catalogue (1000.00) ; l'article est
     ensuite **archivé par l'API**, **avant le clic** ; la date passe à D_tard, puis clic : le bouton relit quand même
     le prix de l'article archivé (`GET /products/{id}?priceDate=…` ne filtre pas sur `active`), la ligne passe à
     1100.00, aucun message d'échec.
   Les trois cas se lisent aussi à `axe` (pas de violation sur le bouton, la zone `role="status"` et le formulaire gelé),
   comme le fait `product-dated-prices.spec.ts` pour le dialogue des prix.
6. **Textes** : chaque texte neuf a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/
   messages.ftl`) : étiquette du sélecteur, libellé du bouton, messages « 1 ligne mise à jour au <date> » (`-one`) et
   « N lignes mises à jour au <date> » (`-other`) : **deux clés plates, sans sélecteur Fluent** (le dictionnaire servi
   arrive sans arguments, E2), « Aucune ligne à mettre à jour », échec, et « lecture des prix… » ; par `i18nMsg`.
   **Clés nommées** (sept, dans chacun des quatre catalogues) : `invoice-product-price-date` (étiquette du sélecteur) et,
   pour le bouton, `invoice-catalog-prices-button` (libellé), `invoice-catalog-prices-updated-one`,
   `invoice-catalog-prices-updated-other`, `invoice-catalog-prices-none`, `invoice-catalog-prices-failed`,
   `invoice-catalog-prices-reading` ; les `data-testid` d'E2 reprennent les mêmes noms. `npm run lint-i18n-ownership`
   vert ; `sitesGabarit`, `sitesNonResolus` et `sitesTotal` (4359, 31 et 13 à `075201d27`) **recomptés depuis la source**
   après les ajouts, puis à la fusion de l'epic dans `main` (l'Epic 100 porte sa propre valeur : 4317 à sa tête).
   Dates affichées par `formatSwissDate` (`local-date-guard.test.ts`).
7. **Test rouge d'abord** : AC-2 (a) et AC-3 (b) rouges au premier commit, hash et sortie au Dev Agent Record.
8. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché). Chaque mutation nomme le
   test qui la tue :
   - N1 le sélecteur n'envoie pas `priceDate` → AC-2 (a) (assertion sur l'appel) ;
   - N2 le sélecteur reçoit `todayLocal()` au lieu de la date de la facture → AC-2 (a) (jour simulé 2026-11-05 :
     ligne à 1000.00 et appel avec `2026-11-05`) ;
   - N3 la garde `estDateStockable` retirée du sélecteur → AC-2 (c) (`priceDate: '0202-…'` présent dans l'appel) ;
   - N4 l'étiquette lue de `todayLocal()` au lieu de la `priceDate` de la réponse → AC-2 (d) (date vide : « 05.11.2026 ») ;
   - N5 l'étiquette lue de la date de la facture en repli quand la réponse n'a pas de `priceDate` → AC-2 (e) ;
   - N6 un gestionnaire `onchange` (ou un `$effect`) sur `date` qui déclenche la relecture du bouton → AC-3 (a) ;
   - N7 le clic lit la date de la facture au choix de l'article au lieu de la date affichée → AC-3 (b) (appel avec
     `2026-12-20`) ;
   - N8 la garde `estDateStockable` retirée de l'état inactif du bouton → AC-3 (g) ;
   - N9 les lignes à prix retapé ne sont pas exclues → AC-3 (c) ;
   - N10 la comparaison du prix retapé faite sur le texte brut (`unitPrice === _pickedPrice`) au lieu des charges en
     `Big` → AC-3 (c') ;
   - N11 l'éligibilité compare aussi la description → AC-3 (d) ;
   - N12 `onProductSelect` ne pose pas `_productId` → AC-3 (b) (bouton inactif) ;
   - N13 `ligneDepuisReponse` pose un `_productId` (par exemple l'`id` de la ligne) et `_pickedPrice` (la charge du
     prix enregistré) → AC-3 (f) (bouton actif, `getProduct` appelé) ;
   - N14 la condition « aucune ligne éligible » retirée de l'état inactif du bouton → AC-3 (e) (lignes libre et de
     commentaire seules : bouton actif) ;
   - N15 une lecture par ligne au lieu d'une par article distinct → AC-3 (b) (deux appels) ;
   - N16 la mise à jour écrit aussi la description de l'article → AC-3 (d) (« Loyer janvier » remplacé par le nom de
     l'article) ;
   - N17 la valeur écrite est le prix brut du serveur, sans `unitPriceFieldValue` → AC-3 (b) (« 1100.0000 » au lieu de
     `1100.00`) ;
   - N18 `_pickedPrice` n'est pas mis à jour après la mise à jour → AC-3 (b), second clic (les lignes, devenues
     « retapées », restent à 1100.00) ;
   - N19 le message compte les lignes éligibles au lieu des lignes changées → AC-3 (h) (« 2 lignes mises à jour ») ;
   - N20 les lectures réussies sont appliquées malgré un échec (`Promise.allSettled` appliqué ligne à ligne) → AC-3 (i) ;
   - N23 `saisieGelee` perd `lectureCatalogue` (`unknownOutcome` seul) → AC-3 (j') (assertion générique : un contrôle au
     moins reste actif). **Une seule mutation pour le gel** : retirer `lectureCatalogue` de l'expression `disabled` d'un
     contrôle pris isolément (le bouton, la date, le prix, un geste, le sélecteur) ne change rien tant que le `fieldset`
     le couvre : ces mutations seraient équivalentes et ne sont pas écrites ;
   - N47 « Enregistrer » perd `|| lectureCatalogue` de son `disabled` (il est hors du `fieldset`) → AC-3 (j') ;
   - N46 « Annuler » déplacé dans le `fieldset`, ou gelé par `saisieGelee` → AC-3 (j') (`not.toBeDisabled()`) ;
   - N24 `submitting` retiré de l'état inactif → AC-3 (k) ; N25 `conflictOpen` retiré → AC-3 (k) ; N26 `reloading` retiré
     → AC-3 (k) (« Annuler » pendant le rechargement : `reloading` seul) ;
   - N27 `reloadFromServer` n'efface pas le message → AC-3 (k) (le message d'un clic préalable reste après
     « Recharger ») ;
   - N30 une seule clé de message (pluriel par sélecteur, ou clé unique) → AC-3 (b') (dictionnaire servi sans
     arguments : « 1 lignes ») **et** AC-5 (dictionnaire réel : « 1 ligne mise à jour ») ;
   - N31 `ligneAEnvoyer` reprend la ligne par spread (`_productId` et `_pickedPrice` partent au serveur) → AC-3 (m) ;
   - **Gardes de fonction (DP17-bis)**, chacune → AC-3 (j''') (`fireEvent.click` sur le bouton lui-même) : N40
     `saisieGelee` remplacé par `unknownOutcome` dans la garde de `removeLine` ; N41 dans celle de `moveLine` ; N42 la
     garde de `onSubmit` retirée ou placée **avant** `e.preventDefault()` (le témoin positif de (6) la fait mordre) ; N48
     dans l'`onclick` de « Depuis catalogue » ; N49 dans `addFreeLine` ou `addCommentLine` ; N50 la revérification de
     `lectureCatalogue` du gestionnaire du bouton retirée (double clic) ;
   - N38 `lectureCatalogue` non remis à faux après la réponse → AC-3 (j'') ; N39 non remis à faux après un échec de
     lecture (`finally` remplacé par le seul chemin de succès) → AC-3 (j'') ;
   - N43 le message du clic précédent n'est pas effacé à l'étape 1 → AC-3 (j) ; N44 le focus ne revient pas sur le
     bouton → AC-3 (j'') ; N45 l'échec de lecture passe par un toast (`notifyError`) au lieu de la zone
     `role="status"` → AC-3 (j'') ; N51 `bouton.focus()` sans `?.` → AC-3 (j'') (« Annuler » pendant la lecture) ;
   - *Numéros retirés, non réutilisés* : N21, N22, N28, N29 et N32 portaient sur la comparaison de date, l'empreinte
     et les états de rejet, que DP17-bis supprime ; **N33 à N37** (un contrôle laissé actif, un par contrôle),
     équivalentes sous le gel, remplacées par N23.
   *Défense en profondeur, sans mutation* : la condition `lineType` (lignes libres et de commentaire), structurelle
   (`_productId` n'est posé que par `onProductSelect`, `deplacerLigne` conserve les objets, aucune affectation de
   `lineType` n'existe dans le formulaire ; AC-3 (e) la garde comme témoin) ; **les revérifications du gestionnaire**
   au clic autres que `lectureCatalogue` (N8, N14, N24 à N26 : elles ne sont pas atteignables par un clic réel, le
   bouton étant alors inactif ; seule celle de `lectureCatalogue` se teste, par (j''') (5)).
9. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
   Record et au prompt de la revue de code) : sélecteur d'articles montrant « prix au <date> » ; ligne de facture
   reprise au prix de la date ; bouton actif et bouton inactif (date incomplète, brouillon rouvert) ; message après
   une mise à jour au pluriel et au singulier (« 1 ligne mise à jour ») ; message « Aucune ligne à mettre à jour » ;
   message d'échec ; formulaire **grisé** avec l'indicateur « lecture des prix… » et « Annuler » actif (lecture ralentie
   pour la capture). Les captures **du manuel** ne se font pas à la main (D11 de l'Epic 77) : `facture-nouvelle.png`
   reste sous `% TODO capture` dans `facturation.tex` tant que la 77-1b ne l'a pas produite ; aucune capture du manuel
   n'est ajoutée ici.
10. **Manuel FR**, dans le chapitre réécrit `docs/manual/fr/chapitres/utilisateur/facturation.tex`, au style du guide de
    rédaction (`docs/manual/guide-de-redaction.md`) : **une `\subsection` neuve**, *Le prix d'un article à la date de la
    facture*, placée après *Le prix et le taux de TVA d'une ligne*, avec `\keshconcept`, `\keshmiseenoeuvre`,
    `\keshregles` dans cet ordre et sans `\subsubsection` ni `\paragraph` ; ses règles portent `% report epic 70`
    (comme celles de la 75-2 ; relire la garde de la 77-0 qui les lit). **Forme** (D17 de l'Epic 77) : phrases de
    **25 mots au plus**, étapes de 20 ; **aucune mention de version, de numéro d'issue ni de décision** dans le corps.
    **Règles visibles à écrire** (règle du Project Lead du 2026-12-01) :
    - le prix repris à la **date de la facture** au choix de l'article ; l'étiquette « prix au <date> » du
      sélecteur ; une date vide ou incomplète donne le prix du jour (Zurich) ; avant le premier prix d'un article, le
      premier prix ;
    - changer ensuite la date ne change aucun prix ;
    - le bouton « Prix du catalogue à cette date » relit les prix **à la date affichée au moment du clic** ;
    - les lignes concernées : celles prises au catalogue pendant la saisie et dont le prix n'a pas été retapé ; une
      ligne au prix retapé n'est pas touchée ; le même montant écrit autrement (« 1'000 ») ne compte pas comme
      retapé ; une ligne retapée puis remise au prix d'origine redevient concernée ; **la description ne compte pas** ;
    - seul le prix change, jamais la description, la quantité, le taux ni le compte ;
    - le message dit combien de lignes ont changé, ou qu'aucune n'était à mettre à jour ; en cas d'échec, il s'affiche
      dans la page et ne disparaît pas tout seul ;
    - le bouton est inactif quand la date est vide ou incomplète, quand aucune ligne n'est concernée, et pendant une
      lecture, un enregistrement, un conflit ou un rechargement ;
    - l'article repris peut être archivé depuis : le bouton relit son prix quand même (règle testée en AC-5) ;
    - **tout ou rien** : si la lecture échoue pour un article, aucune ligne ne change, et un message le dit ;
    - pendant la lecture des prix, la facture ne se modifie pas : les champs, les lignes et l'enregistrement sont
      inactifs et grisés, **sauf « Annuler » et les liens** ; ils se réactivent à la réponse, réussie ou non ;
    - les lignes déjà enregistrées d'un brouillon rouvert, ou rechargées après un conflit, ne sont pas concernées :
      elles se corrigent à la main, ou en reprenant l'article au catalogue ; une ligne prise au catalogue après la
      réouverture l'est ;
    - une facture émise, comme un brouillon, garde ses prix.
    **Texte périmé corrigé dans la même passe** (même chapitre, PDF aplati compris :
    `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la règle R047 de *Le compte de produit d'une ligne*
    (« La copie a lieu une fois~: la ligne ne reste pas liée à l'article »), à nuancer pour le bouton ; elle reste vraie
    pour la description, le taux et le compte. Une phrase de *Créer une facture* ou de *Les lignes de facture* qui dit
    « Depuis catalogue » sans la date est relue. Captures : AC-9. PDF non commités. **Seul le manuel FR** (DP9).
11. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p
    kesh-i18n`, gate complet au push), **E2E complet** en local avant tout push de code et au dernier commit de code.
    Gardes du socle à relire au développement : `tableaux-inventory` (`InvoiceForm.svelte: 1`, Epic 100, si l'epic est
    entré), `gabarit-inventory`, `account-autocomplete-retry-inventory`, `local-date-guard`.

## Tâches / sous-tâches

- [ ] **T0 — reprise.** La 70-1a, la 70-1c et la 70-1b-1 sont fusionnées dans `epic/70-factures-recurrentes` (tête
      `075201d27`) ; `main` v0.26.0, la 75-2 et la 77-1a y sont. **Base de départ** : la branche de l'epic telle qu'elle
      est. **Étape 0** : relire chaque ligne citée de *Le code actuel* ; `git diff --name-only origin/main
      origin/epic/100-socle-interface-suite` et `origin/epic/…` des autres epics ouverts sur `InvoiceForm.svelte`,
      `ProductPicker.svelte`, `facturation.tex` ; vérifier que la 75-2 n'a pas changé (`fieldset`, gardes). **Partage
      avec la 70-1b-1 (close)** : `getProduct(id, priceDate?)`, `ProductResponse.priceDate` et leurs tests existent ;
      la fiche n'ajoute que `priceDate` à la liste. `i18n-keys.test.ts` (`sitesTotal`) et le manuel : recomptés après
      toute fusion.
- [ ] T1 — test rouge (AC-7).
- [ ] T2 — client API de la liste, mocks, remontée des aides de test (AC-1).
- [ ] T3 — sélecteur et formulaire de facture (AC-2).
- [ ] T4 — bouton « Prix du catalogue à cette date » et `saisieGelee` (AC-3).
- [ ] T5 — textes et catalogues (AC-6).
- [ ] T6 — helpers E2E, E2E (AC-4, AC-5) ; mutations (AC-8).
- [ ] T7 — recette visuelle (AC-9) ; manuel (AC-10) ; notes de version. **Contrôle de forme avant la revue**, sur
      `docs/manual/fr/chapitres/utilisateur/facturation.tex` **et** sur le PDF aplati : `python3 -I
      scripts/langage-clair.py mesure … --label sec:facturation --detail` (phrases au-dessus de 25 mots, étapes au-dessus de
      20), `… glossaire …` et `… structure …` ; **l'extraction de la section est non vide** : le contrôle affiche le
      **nombre de phrases lues** de la sous-section neuve, et **une sonde positive** (une phrase de 26 mots ajoutée
      un instant à la sous-section doit faire échouer le contrôle) prouve qu'il voit la section. Motifs interdits sur le
      texte neuf ou retouché **et** le PDF aplati :
      `grep -nE '#[0-9]{3,}|\b[Vv]ersion|DP[0-9]|[Dd]écision|\bv?[0-9]+\.[0-9]+(\.[0-9]+)?\b|\bD[0-9]+\b|\b[Ee]pic\b|\b[Ss]tory\b'`
      vide (`\b` écarte « conversion » ; le motif des nombres pointés attrape « v0.24.0 » et « 0.24 », mais aussi un
      montant d'exemple « 1100.00 » : les résultats se lisent un à un). Le PDF aplati sert au contrôle des motifs et à y
      repérer le texte périmé de l'AC-10 ; les PDF ne sont pas commités.
- [ ] T8 — gates (AC-11).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal ; si une autre story se développe en même temps, des ressources
distinctes (port, bases `kesh_<clé>`) : par exemple **port 3702**, bases **`kesh_702`** et **`kesh_e2e_702`**. Montage
Playwright : `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des
deux côtés, `LANG=fr_CH.UTF-8` installée). Voies de verrou : `docs/agents-orchestration.md` § 5.1.

### Charge des lectures

Le bouton lance jusqu'à 200 lectures simultanées (`MAX_LINES`, `InvoiceForm.svelte` l. 654 ; 200 articles distincts) ; l'API n'a pas de limiteur
de débit, aucun défaut à ce jour. Le formulaire restant **bloqué** pendant la lecture (DP17-bis), il l'est jusqu'à
la dernière réponse ou, au plus, jusqu'au délai du client API (`REQUEST_TIMEOUT_MS` = 30 000 ms, `api-client.ts`
l. 42) ; « Annuler » reste le recours de l'utilisateur.

### Hors périmètre

- La fiche de l'article (type, section Prix, droits, concurrence) : 70-1b-1, close.
- Le contrat récurrent et la date de **période** (Epic 80 : la période facturée, non la date de la facture, y fixe
  le prix) ; le prix propre au contrat (D7).
- Le lien persistant d'une ligne de facture à son article (colonne `invoice_lines.product_id`), qui rendrait éligibles
  les lignes d'un brouillon rouvert : à étudier avec l'Epic 80 (DP11).
- Un choix ligne par ligne au bouton, et toute relecture déclenchée par la date (DP17).
- Le champ de date suisse (`DateInput`, Epic 100 / #1897), les gabarits de formulaire (98-5) et les tableaux (98-4).
- Les manuels DE, IT, EN (DP9).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1b-1-fiche-article-prix-dates.md] (client API, `product-prices.ts`)
- [Source: _bmad-output/implementation-artifacts/70-1b-prix-dates-ecrans.md] (fiche mère, découpée)
- [Source: _bmad-output/implementation-artifacts/75-2-facture-reponse-perdue.md] (`fieldset`, gardes, `unknownOutcome`)
- [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: frontend/src/lib/features/invoices/unit-price.ts]
- [Source: docs/manual/fr/chapitres/utilisateur/facturation.tex#Le prix et le taux de TVA d'une ligne]
- [Source: docs/manual/guide-de-redaction.md]

## Questions au Project Lead

- **Q8 — levée le 2026-12-10.** Elle portait sur l'ordre avec l'Epic 77. La 77-0 (un fichier par chapitre) et la 77-1a
  (chapitre *Facturation* réécrit) sont dans `main` ; AC-10 s'écrit dans ce chapitre, captures du manuel comprises
  (D11 : jamais à la main).

- **Q9 — sans objet depuis DP17 (2026-12-03).** Elle portait sur les choix de la fiche autour de l'avis de DP6. Il en
  reste deux règles, désormais écrites : « une ligne au prix retapé n'est pas touchée » (DP17) et « la description ne
  compte pas » (règle de la fiche, écrite au manuel, AC-10).

- **Q10 — décisions de produit que la fiche a tranchées seule, à confirmer (ouverte, sans bloquer le travail).**
  Treize choix, **sous réserve** de l'avis du Project Lead. **Recommandation de l'orchestrateur : les garder**, tous
  conformes à « rien ne change sans geste » :
  1. « 1'000 » retapé sur « 1000.00 » **ne compte pas comme retapé** (comparaison en `Big`) ;
  2. le message compte les lignes **dont le prix a changé**, non les lignes éligibles ;
  3. la **description ne compte pas** dans l'éligibilité : une ligne dont seule la description a changé est mise à
     jour ;
  4. **la lecture est bloquante** (DP17-bis) : pendant elle, les champs, les lignes et « Enregistrer » sont inactifs et
     le bouton aussi ;
  5. **le bouton relit le prix d'un article archivé depuis la prise au catalogue**, comme le fait le serveur (il ne
     filtre pas sur `active`) ; l'alternative serait d'écarter cet article ou de le signaler à l'écran ;
  6. **le bouton est toujours visible**, inactif quand rien n'est éligible, au lieu d'apparaître au besoin ;
  7. **seul le prix est relu** : ni le taux de TVA ni le compte de l'article ne suivent (E2, AC-10) ;
  8. **« Annuler » reste actif** pendant la lecture (une navigation, non une modification), et **les liens du formulaire
     aussi** (le bandeau « Configurez les comptes de facturation ») ;
  9. **le blocage reprend le gel de la 75-2** (un seul `fieldset`, un seul état `saisieGelee`) : Contact, Échéance,
     Conditions de paiement et Projet compris ; « Enregistrer », hors du `fieldset`, a son propre `disabled` ;
  10. **une ligne retapée puis remise à la valeur d'origine redevient éligible** (conséquence de la comparaison en
      `Big`) ; écrit au manuel ;
  11. **l'échec de lecture ne passe jamais par un toast** : il s'écrit dans la zone `role="status"` du bouton (le
      formulaire emploie `notifyError` ailleurs) ;
  12. **le formulaire entier est grisé** pendant la lecture (`disabled:opacity-60`, hérité de la 75-2) : c'est un état
      visible, écrit au manuel ;
  13. **la ligne du sélecteur garde un montant en texte** (`formatInvoiceTotal`), sans le composant `Amount`, la ligne
      n'étant ni une colonne ni un total.
## Décisions du Project Lead

Inscrites telles quelles depuis la fiche mère (numérotation de la fiche mère conservée) :

- **DP4 (2026-12-02)** — Une facture datée avant le premier prix reçoit ce premier prix.
- **DP6 (2026-12-02)** — **Remplacée par DP17 le 2026-12-03.** *Texte d'origine :* Changer la date d'une facture en
  brouillon ne réécrit pas ses lignes, mais un avis propose de reprendre les prix en vigueur à la nouvelle date. C'est
  la règle « propose, ne crée jamais ».
- **DP9 (2026-12-02)** — Seul le manuel FR se met à jour dans ces stories.
- **DP11 (2026-12-02)** — Option (a) : la limite de l'avis de DP6 s'écrit au manuel ; une ligne déjà enregistrée ne
  garde pas son article. L'option (c), la colonne `invoice_lines.product_id`, est à étudier avec la 70-2. *(Depuis
  DP17, la limite vaut pour le bouton : les lignes enregistrées d'un brouillon rouvert ne sont pas éligibles.)*
- **2026-12-03** — Découper la 70-1b ; la facture forme une story indépendante de la fiche de l'article.
- **DP17 (2026-12-03)** — Un bouton explicite remplace l'avis automatique de DP6.
  - Le sélecteur d'article prend le prix à la date de la facture, avec l'étiquette « prix au <date> » (E1, inchangé).
  - Changer la date ne déclenche rien : aucune lecture, aucun avis, aucune minuterie. Les lignes gardent leur prix.
  - Un bouton « Prix du catalogue à cette date », près des lignes, n'agit qu'au clic. Il lit la date au moment du
    clic, celle affichée, et ne fait rien si elle n'est pas stockable (bouton inactif).
  - Il relit les prix à cette date pour les lignes prises au catalogue (`_productId`) dont le prix n'a pas été retapé
    (`unitPricePayload(unitPrice)` égale `_pickedPrice`), met à jour ces lignes, puis affiche « N lignes mises à jour
    au <date> » ou « aucune ligne à mettre à jour ».
  - Tout ou rien : si une lecture échoue, aucune ligne ne change, et un message d'échec s'affiche.
  - Le bouton est inactif pendant la lecture, l'enregistrement, un conflit ou un rechargement, et quand aucune ligne
    n'est éligible.
  - Si la date ou les lignes changent pendant la lecture, la réponse est écartée (jeton de clic) et un message invite
    à recommencer. *(Texte d'origine, **remplacé par DP17-bis ci-dessous** : plus aucune réponse n'est écartée.)*
  - Après la mise à jour, `_pickedPrice` prend le nouveau prix.
  - Les lignes d'un brouillon rouvert ne portent pas de lien d'article (DP11) : elles ne sont pas éligibles, et le
    manuel le dit.
  - Q9 devient sans objet, sauf « une ligne au prix retapé n'est pas touchée », qui devient la règle ; « la
    description ne compte pas » reste une règle écrite au manuel.
- **DP17-bis (2026-12-03) — décision de conception de l'orchestrateur, signalée au Project Lead.** *Elle précise le
  mécanisme de DP17 sans en changer le principe ni le comportement visible, sauf qu'on ne peut plus rien modifier
  pendant la lecture.* La lecture du bouton est **bloquante** : pendant elle, le formulaire entier est inactif
  (« Enregistrer », date, lignes, sélecteur d'article, bouton) et un indicateur « lecture des prix… » s'affiche ; il
  se réactive à la réponse, réussie ou non. La date et les lignes ne pouvant plus changer pendant la lecture, ni
  l'enregistrement, ni le conflit, ni le rechargement ne pouvant y survenir, **la réponse n'est plus jamais écartée** :
  l'empreinte des lignes, la comparaison de date, les états de rejet (`submitting`, `conflictOpen`, `reloading` à
  l'arrivée) et le message « recommencer » disparaissent ; `reloadFromServer` efface simplement le message.
  *Motif : trois MEDIUM de la validation P4 (M1, M2, M3) naissaient des remédiations successives de ce mécanisme.*
  Le texte de DP17 ci-dessus reste celui d'origine : sa ligne sur la réponse écartée est remplacée par DP17-bis.

## Notes de version

- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; le sélecteur
  d'articles le dit (« prix au <date> »).
- Changer la date d'un brouillon ne modifie aucun prix.
- Le bouton « Prix du catalogue à cette date » reprend, au clic, les prix du catalogue à la date affichée. Il
  concerne les lignes prises au catalogue pendant la saisie, dont le prix n'a pas été retapé.
- Les lignes déjà enregistrées d'un brouillon rouvert ne sont pas concernées. Pendant la lecture des prix, la facture
  ne se modifie pas. Si la lecture échoue, aucune ligne ne change.
- Les factures émises et les brouillons gardent leurs prix.


## Change Log

> **Signal de recyclage, à juger par le Project Lead (2026-12-10) — variante la plus simple à proposer** (CLAUDE.md
> § *Les cas rares s'écrivent, ils ne se codent pas*, premier recyclage).
>
> **Constat.** Tendance des findings tous niveaux, P1 à P6 : 7, 11, 9, 12, 11, 13 ; MEDIUM 4, 4, 3, 4, 2, 5 ; aucun HIGH
> depuis la P3. Le premier recyclage (P2, HIGH : cinq mutations devenues équivalentes) a déjà été simplifié par DP17 (un
> bouton à la place de l'avis automatique). **Le second** : les MEDIUM de la P4, de la P5 et de la P6 (M1, M2, M4)
> naissent tous de la **lecture bloquante** de DP17-bis — le `fieldset`, ses gardes de fonction, les tests de gel et le
> procédé `removeAttribute` — c'est-à-dire de la conception du gel, non du bouton ni du sélecteur ; M3 et M5 de la P6
> étaient d'origine neuve (garde de `onSubmit`, titres du manuel). La sévérité ne monte pas, mais ne baisse pas.
>
> **Ce que ce réalignement change déjà** : la 75-2 est entrée dans `main` et a posé **le** `fieldset` et **toutes** les
> gardes ; la fiche ne bâtit plus son propre gel, elle ajoute `lectureCatalogue` à l'état que la 75-2 gèle déjà
> (`saisieGelee = unknownOutcome || lectureCatalogue`). Les M1, M2 et M4 de la P6 disparaissent par construction (pas de
> fusion de deux `fieldset`, « Annuler » déjà hors du `fieldset`, précédent de test sans `removeAttribute`). Si la
> nouvelle boucle recycle encore, **la variante la plus simple à proposer** :
>
> 1. **Variante A (la plus simple).** Cette story ne livre que **E1** : le sélecteur prend le prix à la date de la
>    facture, avec l'étiquette « prix au <date> » ; **le bouton « Prix du catalogue à cette date » (E2, DP17, DP17-bis)
>    sort dans une story 70-1b-3** de l'Epic 70, qui deviendrait à six stories (70-1a, 70-1c, 70-1b-1, 70-1b-2, 70-1b-3,
>    70-5), soit la borne. Un geste explicite existe déjà pour recalculer une ligne : la retirer et la reprendre au
>    catalogue à la nouvelle date. Retirent de cette fiche : `_productId`, `_pickedPrice`, l'éligibilité, la lecture, le
>    gel, six des sept clés, AC-3 et les mutations N6 à N51.
> 2. **Variante B.** Garder le bouton, mais **sans lecture bloquante** : un refus plutôt qu'un blocage — le bouton est
>    inactif pendant sa lecture et n'écrit que les lignes dont le prix est encore, **à la réponse**, celui du clic. Cette
>    forme a déjà recyclé (P3 : réponse écartée, jeton, empreinte) et n'est proposée qu'en second.
>
> La fiche n'en tranche aucune : la décision est celle du Project Lead.


- 2026-12-03 — née du découpage de la 70-1b le 2026-12-03 (signal de splitting déclaré au Project Lead, décision de
  simplifier : pas de fusion, verrou renvoyé à #1821). Rédigée par Opus depuis la fiche mère
  (`70-1b-prix-dates-ecrans.md`, à `6fc59a0d5`) : E1 (sélecteur et étiquette « prix au <date> ») et E2 (l'avis de
  DP6). Reprend deux correctifs du rapport de la validation P3 du 2026-12-03 de la fiche mère
  (`kesh-gate-logs/701/70-1b-validation-P3.md`) : l'annulation d'un calcul en vol par `reloadFromServer`, « Reprendre »
  et « Garder » (E2, AC-3 (n), N11) ; la règle exacte du brouillon rouvert — ses lignes déjà enregistrées ne sont pas
  proposées, une ligne ajoutée ensuite l'est (E2, AC-3 (e'), AC-10, notes de version). Complète aussi AC-3 (h) (la
  nouvelle proposition au changement suivant, N10). L'E2E de la facture crée l'article et ses prix par l'API, pour ne
  pas dépendre de l'écran de la 70-1b-1. Les étiquettes de findings repartent à zéro. AC, tests et mutations
  renumérotés depuis 1. **Borne de l'epic** : le découpage porte l'Epic 70 à sept stories, une de plus que la borne de
  six ; à arbitrer par le Project Lead. Statut `drafted`, en attente d'une validation P1 complète.
- 2026-12-03 — validation P1 (Sonnet) 0/1/4/7, remédiée en un lot : H1 (l'avis s'efface à tout geste sur la date, avant
  la garde ; annulation au démontage ; AC-3 (o), (p), (q), N12, N13) ; M1 (liste du bandeau dérivée de l'état courant) ;
  M2 (dates D et V fixées, non-vacuité, helpers d'API à écrire, AC-4 et AC-5) ; M3 (mutations N14 à N21, (e') précisé) ;
  M4 (règles visibles ajoutées à AC-10) ; L1 (forme de la 77-1a, marqueurs `% Rnnn`) ; L2 (`décision` au contrôle T7) ;
  L3 (la 70-1b-1 seule propriétaire des tests du client API) ; L4 (démontage) ; L5 (tout ou rien, (i') et N19) ;
  L6 (étiquette tolérante à l'absence de `priceDate`, périmètre d'AC-6) ; L7 (AC-3 (j) si la 75-2 entre avant).
  Décisions de produit de la fiche rassemblées en Q9, recommandation : les garder, sous réserve.
- 2026-12-03 — **P2 Opus 0/1/4/11 ; recyclage déclaré au Project Lead ; DP6 remplacée par un bouton explicite
  (DP17).** Le HIGH de la P2 (H1 : cinq mutations devenues équivalentes) naissait de la remédiation de la P1 ; la
  cause commune était l'avis automatique (minuterie, séquence de calcul, bandeau dérivé, annulations en vol). Rapport :
  `kesh-gate-logs/701/70-1b-2-validation-P2.md`. Réécriture selon DP17 :
  - **retiré** : l'avis, sa minuterie de 300 ms, la séquence de calcul, le bandeau dérivé, « Reprendre ces prix »,
    « Garder les prix actuels », l'effacement au geste sur la date, l'annulation au démontage, et les tests et
    mutations qui s'y rapportaient ; P2-H1, P2-M2, P2-L4 et P2-L11 deviennent sans objet ;
  - **E2 devient le bouton** « Prix du catalogue à cette date » (date lue au clic, éligibilité, tout ou rien, jeton de
    clic et empreinte des lignes, message, états inactifs) ;
  - **gardé** de la P1 et de la P2 : contrat et client API (AC-1), E1 et son étiquette (AC-2) ; mocks spécifiés avec et
    sans `priceDate`, jour du serveur simulé distinct du jour client, N21 de la P2 supprimée (P2-M1) ; non-vacuité de
    l'E2E d'AC-4 (dates D et V, observateur réseau nommé, attente, témoin positif ; P2-M4) ; règles visibles au
    manuel, dont les refus du bouton pendant un conflit ou un rechargement, testés (P2-M3) ; contrôle de forme de T7
    (`\b[Vv]ersion`, outil de comptage nommé ; P2-L10) ; comparaison par `unitPricePayload` (P2-L3) ; dates relatives
    d'AC-5 et terme « ajouté après coup » d'AC-4 (P2-L5) ; « dont le prix n'a pas été retapé » aux notes de version
    (P2-L9) ; `pinClock` dans les tests (P2-L2) ; en-tête à jour (P2-L7) ; AC-10 sans « ligne par ligne » (P2-L8) ;
    « la description ne compte pas » écrite au manuel (P2-L6) ;
  - **Q9 sans objet**, sauf ses deux règles, désormais écrites ;
  - **AC, tests et mutations renumérotés depuis 1** : AC-3 (a) à (l), mutations N1 à N27, chacune nommant le test qui
    la tue.
  Statut `drafted`, en attente de la validation P3, complète.
- 2026-12-03 — validation P3 (Sonnet) 0/1/3/5, remédiée ; défauts d'origine neuve, pas de recyclage. Rapport :
  `kesh-gate-logs/701/70-1b-2-validation-P3.md`. Tendance 7, 11, 9 (P1 à P3, tous niveaux ; HIGH 1 en P3).
  - H1 : pluriel par deux clés plates `-one` et `-other` (le dictionnaire servi arrive sans arguments), AC-3 (b) et
    (b') sur un dictionnaire servi comme le serveur, N30 ;
  - M1 : réponse écartée aussi pendant `submitting`, `conflictOpen`, `reloading` ; `reloadFromServer` efface le
    message au remplacement des lignes ; AC-3 (k'), (k''), N29, N32 ; règle au manuel ;
  - M2 : AC-3 (j'') et N28 ; M3 : observateur sur `/api/v1/products` après le chargement, `listProductsMock`
    asserté en AC-3 (a) ;
  - L1 : source unique de l'étiquette (AC-2 (d), (e), N4, N5) ; L2 : jeton de clic retiré, revérifications déclarées
    défense en profondeur sans mutation ; L3 : `data-testid` (AC-3 (a')) ; L4 : AC-3 (m), N31 ; L5 : (i), (j),
    (f''), charge des lectures en Dev Notes, article archivé au manuel ;
  - les quatre décisions de produit tranchées par la fiche sont réunies en **Q10** (garder, sous réserve).
- 2026-12-03 — validation P4 (Opus) 0/0/4/8 ; trois MEDIUM nés de la remédiation P3 ; lecture bloquante (DP17-bis), qui
  retire l'empreinte et les états de rejet. Rapport : `kesh-gate-logs/701/70-1b-2-validation-P4.md`. Tendance 7, 11, 9,
  12 (tous niveaux ; plus de HIGH). M1, M2 et M3 (réponse écartée, N29, N32) naissaient du mécanisme de rejet ; au lieu
  d'un compteur de saisie, **le formulaire est inactif pendant la lecture** : retirés l'empreinte des lignes, la
  comparaison de date, les états de rejet, « recommencer », l'effacement synchronisé de `reloadFromServer` (il efface
  sans condition), les tests (j'), (j''), (k'), (k'') d'avant et les mutations N21, N22, N28, N29, N32 ; ajoutés AC-3
  (j), (j'), (j'') (formulaire inactif puis réactivé, y compris en cas d'échec), N33 à N39, l'indicateur « lecture des
  prix… » et la règle au manuel. Autres : M4 (AC-5 archive l'article avant le clic) ; L1 sans objet ; L2 (N30 aussi
  tuée par AC-5, `_messages` remis à vide, `apiClient.get` espionné) ; L3 (relevé vidé avant le clic, attente d'une
  seconde) ; L4 (contrôle de forme élargi, coupe sur `[.!?]`, section isolée) ; L5 (Q10, cinq choix) ; L6 (DP17 rendue
  dans sa forme d'origine, la précision va en DP17-bis) ; L7 (captures du singulier et de l'indicateur) ; L8 (ligne A
  unique en (b'), notes de version scindées). Reclassement : E2 gagne la *Lecture bloquante*. Pas de recyclage
  déclaré : la sévérité baisse.
- 2026-12-03 — validation P5 (Sonnet) 0/0/2/9, remédiée ; MEDIUM nés de DP17-bis (mécanisme non fixé), pas de
  recyclage. Rapport : `kesh-gate-logs/701/70-1b-2-validation-P5.md`. Tendance 7, 11, 9, 12, 11 (tous niveaux ; plus
  de HIGH depuis la P3). M1 : le blocage est **un `<fieldset disabled={lectureCatalogue}>`** autour de tout le contenu
  du formulaire (couvre `ContactPicker` sans toucher un module de plus), « Annuler » actif, gardes de `verrouille`,
  `removeLine`, `moveLine` étendues, AC-3 (j') en assertion générique (`toBeDisabled()`). M2 : N23 devient la seule
  mutation du `fieldset`, N33 à N37 retirées (équivalentes), N40 à N42 par garde de fonction (appel direct), N37
  déclarée défense en profondeur. L1 : garde `onSubmit` ; L2 : état nommé `lectureCatalogue` (`lecturePrix` pris par
  `validateClient`) ; L3 : échec dans la zone `role="status"`, jamais un toast, délai du client en Dev Notes ; L4 :
  focus rendu au bouton (N44) ; L5 : calcul avant écriture, message précédent effacé à l'étape 1 (N43) ; L6 : contrôle
  de longueur sur le `.tex` ; L7 : Q10 portée à dix choix ; L8 : ordre (l) avant (m), renvoi à DP17-bis ; L9 : sept clés
  et quatre `data-testid` nommés (le rapport en comptait six : le sélecteur a la sienne).

- 2026-12-10 — **réalignement sur epic/70 après la 70-1b-1 et main v0.26.0** (réécriture par Sonnet 5.5, base `075201d27` ; la
  validation, suspendue après P6, **recommence à P1** : boucle neuve, contenu réécrit sur une base neuve ; les étiquettes
  de findings repartent à zéro). Lu au code actuel, fichier par fichier ; les entrées P1 à P6 ci-dessus restent des
  relevés datés, non réécrits. Changements :
  - **P6 inscrite ici** (elle ne l'était qu'à l'en-tête et au rapport `kesh-gate-logs/701/70-1b-2-validation-P6.md`, lu le
    2026-12-10 ; **passe suspendue, non remédiée**) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 8 LOW. M1 (fusion avec le `fieldset` de la
    75-2, base de T0 périmée), M2 (« Annuler » sans test), M3 (N42 non tuée), M4 (`removeAttribute`), M5 (section du manuel
    inexistante) et L1 à L8 sont **tous repris** dans les changements ci-dessous, chacun relu au code actuel ;
  - **base** : `epic/70-factures-recurrentes` (70-1a, 70-1c, 70-1b-1 closes, 75-2, 77-0, 77-1a, Epics 94, 95, 96, 98 dans
    `main` v0.26.0) ; tous les numéros de ligne relus (`InvoiceForm.svelte` 1480 lignes, `ProductPicker.svelte` 125,
    `InvoiceForm.test.ts` 2633) ; T0 réécrit (plus de base « v0.23.0 ») ; Q8 **levée** (77-0 et 77-1a dans `main`) ;
  - **70-1b-1 réemployée, non redécrite** : `ProductResponse.priceDate`, `getProduct(id, priceDate?)`,
    `product-prices.ts` et les tests du client API existent ; AC-1 se réduit à `priceDate?` sur la **liste**
    (`ListProductsQuery`, `buildQueryString`) et son test ; « indépendante de la 70-1b-1 » devient « dépend de la
    70-1b-1 » ;
  - **gel par le mécanisme de la 75-2 (E2, AC-3 (j) à (l))** : un état dérivé `saisieGelee = unknownOutcome ||
    lectureCatalogue` dans le `fieldset` existant et dans ses gardes de fonction ; plus de `fieldset` propre, plus
    de fusion en AC-3 (l) (devenu un test ordinaire) ; « Enregistrer » (hors du `fieldset`) reçoit son propre
    `disabled` ; « Annuler » reste hors du gel (`invoice-form-cancel`) ; le lien du bandeau reste actif (P6-M1, P6-M2,
    P6-L7) ;
  - **tests de gel** : `removeAttribute` retiré (P6-M4), précédent de la 75-2 (`fireEvent` sur le bouton lui-même,
    `gele = :disabled`) ; gardes de fonction dans un test **à part** (j''') ; `onSubmit` testé sur un formulaire
    **envoyable** avec témoin positif, garde **après** `e.preventDefault()` (P6-M3) ; « Annuler » asserté actif (N46) ;
    (j') relève les contrôles **actifs avant le clic** (P6-L1) ; sélecteur d'article gardé sur l'`onclick`, avec N48 ;
    `?.focus()` (P6-L3, N51) ; ordre `try/catch/finally` (P6-L2) ; `_pickedPrice?: string | null` (P6-L5) ; ligne
    retapée puis remise testée (P6-L6) ; comparaison au **prix rendu** écrite (P6-L8) ; mutations N23 réécrite, N40 à
    N42 reformulées, N46 à N51 ajoutées ;
  - **manuel (P6-M5)** : la section n'est plus `\section{Facturation QR Bill}` ni `\subsection{Création d'une facture}`
    (inexistantes) ; chapitre `docs/manual/fr/chapitres/utilisateur/facturation.tex`, **sous-section neuve** *Le prix d'un
    article à la date de la facture* (structure `keshconcept`/`keshmiseenoeuvre`/`keshregles`, marqueur `% report epic 70`),
    nuance de R047 sous *Le compte de produit d'une ligne* ; T7 mesure avec `scripts/langage-clair.py`, exige une
    extraction **non vide** et une **sonde positive** ; accord avec `carnet-d-adresses.tex` ;
  - **recoupements ajoutés** : Epic 100 (garde `tableaux-inventory` : `InvoiceForm.svelte: 1` table, aucune ajoutée ; 98-5,
    pilote hors facture ; 98-6, `type="date"` restants listés, `date` reste `AAAA-MM-JJ` ; 98-7, échec du bouton hors
    toast), socle de l'Epic 98 (`PageHeader`, `StatusBadge`, `ui/table`, `Amount` : aucun emploi, arbitrage Q10-13), garde
    89-8 (aucune balise `AccountAutocomplete` ajoutée), 89-7 (taux désactivé : seul le prix est relu) ;
  - **E2E (P6-L4)** : helpers `createProductViaApi`, `addPriceViaApi`, `archiveProductViaApi` et `createFiscalYearViaApi(page,
    year?)` à écrire (la 70-1b-1 écrit ses appels en ligne) ; passage à `axe` ajouté ; session administrateur ;
  - **i18n** : `sitesTotal` 4359, `sitesNonResolus` 31, `sitesGabarit` 13 relus à `075201d27` ; fichiers `messages.ftl` des
    quatre locales nommés ; Q10 portée à **treize** choix (gel grisé, lien actif, toast, `Amount`) ;
  - **signal de recyclage** déclaré en tête du présent Change Log, avec la variante la plus simple, sans la trancher ;
  - **borne des cinq modules** : trois (`kesh-i18n`, factures, produits du frontend) ; le manuel, les tests et les helpers
    E2E ne comptent pas ; **la règle de splitting préventif ne se déclenche pas** par le nombre de modules, mais par le
    recyclage (voir la variante A).
  Statut `drafted`, en attente de la validation P1 de la boucle neuve (modèle différent de celui de la réécriture, Sonnet 5.5 : Opus d'abord).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
