# Story 70-1b-3 : le bouton « Prix du catalogue à cette date »

Status: done (close le 2026-12-11 ; développée le 2026-12-11 par Sonnet 5.5 ; gate complet et E2E complet à l'orchestrateur, sur le serveur d'exécution ; relue au code le 2026-12-11, tête `50e1a68d9` ; validation close : P1 (Opus) 0/0/6/11, P2 (Sonnet) 0/0/1/9, P3 ciblée (Haiku) 0/0/0/3)

*(Sortie de la 70-1b-2 le 2026-12-10, variante A, décision de Guy. La 70-1b-2 est développée, close et fusionnée dans
`epic/70-factures-recurrentes` : cette fiche s'écrit sur son code, non plus sur son texte d'avant la variante A.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` (sixième story de l'epic, à la borne de six, avec
la 70-5). Issues : **#1832**, au service de **#223** (Epic 80). **Dépend de la 70-1b-2** (close : sélecteur au prix de la
date, `priceDate` de la liste, étiquette « prix au <date> ») et de la **70-1b-1** (close : `getProduct(id, priceDate?)`,
`ProductResponse.priceDate`), et réemploie le gel de la **75-2** (`fieldset` et gardes, dans `main` depuis la v0.23.1).

## Story

En tant que comptable,
je veux, **d'un clic**, reprendre les prix du catalogue à la nouvelle date de ma facture pour les lignes prises au
catalogue et non retouchées,
afin de préparer en décembre une facture de janvier sans retirer ni reprendre chaque ligne.

## Objectif

Un bouton « Prix du catalogue à cette date » (DP17) relit, au clic, les prix des articles des lignes éligibles à la date
affichée. Changer la date ne déclenche rien (E2 de la 70-1b-2, livré). Tout ou rien ; lecture bloquante (DP17-bis) qui
réemploie le gel de la 75-2.

## Ce que la 70-1b-2 a livré (ne s'y refait pas) et ce qui reste ici

*(Relevé au code du 2026-12-11. Les numéros de ligne sont ceux de la tête `50e1a68d9` ; ils se relisent au développement, les
désignations par nom de fonction font foi.)*

- **Livré par la 70-1b-2** : `ProductPicker.svelte` (151 lignes) reçoit `priceDate`, ne l'envoie à `listProducts` que s'il
  passe `estDateStockable`, et rend `data-testid="product-picker-price-date"` (« prix au <date> », lue de la `priceDate` de la
  **réponse**, clé `invoice-product-price-date`, quatre catalogues) ; `ListProductsQuery.priceDate` et `buildQueryString`
  (`products.api.ts` l. 26, `products.types.ts` l. 116) ; `InvoiceForm.svelte` passe `priceDate={date}` au sélecteur
  (l. 1439-1444) ; **aucun gestionnaire ni `$effect` sur `date`** (le champ `invoice-date` est `bind:value={date}`, l. 1042) ;
  la section du manuel *Le prix d'un article à la date de la facture* (`facturation.tex` l. 191-221,
  `\label{sec:prix-date-facture}`) ; les helpers E2E `createProductViaApi`, `addPriceViaApi`,
  `createFiscalYearViaApi(page, year?, { tolerateExisting })` (`helpers/api-fixtures.ts` l. 539-620) et
  `invoice-dated-prices.spec.ts` (deux tests) ; `pickFirstProduct(container, getByText, name?)`
  (`InvoiceForm.test.ts` l. 164) ; le `describe` « prix à la date de la facture (70-1b-2) » (l. 2655-2867), qui porte les
  articles A (501, « Loyer, objet A », 1000.0000 puis 1100.0000 dès le 2027-01-01) et B (502, 500.0000 puis 550.0000), le mock
  de `listProducts` qui applique la règle du prix à une date (DP4) et rend la `priceDate` demandée, `JOUR_SERVEUR` =
  `2026-11-06`, `pinClock()` (jour client 2026-11-05) ; la règle du rappel (E3), au manuel.
- **Déjà là, réemployé** : `getProduct(id, priceDate?)` (`products.api.ts` l. 43-46, `encodeURIComponent`) et
  `ProductResponse.priceDate` (`products.types.ts` l. 37), posés par la 70-1b-1 ; `GET /api/v1/products/{id}?priceDate=`
  (`kesh-api/src/routes/products.rs` l. 396-410, `find_by_id_at` de `kesh-db/src/repositories/products.rs` l. 423-439) ne
  filtre pas sur `active` : un article archivé depuis sa prise au catalogue se relit quand même.
- **Resté ici** : le bouton et tout ce qui le fait vivre (éligibilité, lecture, tout ou rien, message, gel), `_productId` et
  `_pickedPrice`, six clés i18n, le gel `saisieGelee`, l'E2E du bouton, la règle datée du mock de `getProduct` (aujourd'hui un
  espion nu, `InvoiceForm.test.ts` l. 56-60, asserté « non appelé » par la 70-1b-2), l'emploi de l'article B (502), le helper
  `archiveProductViaApi` (absent d'`api-fixtures.ts`), les règles du bouton au manuel.

## Modules touchés (règle de splitting préventif)

**Trois** modules de production : `kesh-i18n` (six clés, quatre catalogues `messages.ftl`), le domaine des factures du
frontend (`lib/components/invoices/InvoiceForm.svelte` et `lib/features/invoices/invoice-lines.ts`) et `features/products`
(`products.api.ts` : `getProduct` gagne un troisième paramètre facultatif `call?: CallOptions`, passé à
`apiClient.get` seulement s'il est défini ; sans lui, appel et assertions existantes inchangés pour les autres appelants ; voir M2 au Change Log). Les tests, la fiche, le
manuel FR (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) et les helpers E2E ne comptent pas (CLAUDE.md § *La
passe ciblée*). Ni `kesh-api`, ni `kesh-db`. **Borne de cinq respectée** : pas de signal de splitting par le nombre de modules. Le recyclage qui a justifié cette
story (variante A) est un fait d'histoire de la 70-1b-2, déclaré à son Change Log ; le Change Log de cette fiche porte ses
propres passes (relecture, P1, P2).

## Décisions de la fiche

- **E2 — changer la date ne déclenche rien ; un bouton relit les prix au clic (DP17, qui remplace DP6).**
  - **Changer la date** (champ `invoice-date`) : aucune lecture, aucun message, aucune minuterie. Les lignes gardent
    leur prix. **Déjà vrai** à la tête (70-1b-2) ; cette story n'attache aucun gestionnaire au champ date et n'écrit aucun
    `$effect` sur `date`.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` (`invoice-lines.ts` l. 31-42) gagne `_productId?: number`
    et `_pickedPrice?: string | null` (`null` ou absent : « non posé » ; c'est le type que rend `unitPricePayload`, soit
    `amountEntryPayload`, `balance.ts` l. 173), jamais envoyés au serveur (comme `_uiKey` ; `ligneAEnvoyer`, l. 108, construit
    un objet explicite, et ne change pas) ; `onProductSelect` (`InvoiceForm.svelte` l. 565) pose `_productId = p.id` et
    `_pickedPrice = unitPricePayload(<valeur écrite dans le champ>)` ; `addFreeLine` (l. 529), `addCommentLine` (l. 552)
    et `ligneDepuisReponse` (`invoice-lines.ts` l. 51, qui sert l'ouverture, l. 145, et `reloadFromServer`, l. 966) ne les
    posent pas. La ligne ne garde pas l'article côté serveur (70-1a F6, F8) : **les lignes déjà enregistrées d'un brouillon
    rouvert n'ont pas de lien** et ne sont jamais éligibles ; une ligne prise au catalogue **après** la réouverture a son
    lien. Limite **assumée et écrite au manuel** (DP11, décision du Project Lead du 2026-12-02, option (a), inscrite à la
    fiche de la 70-1b-2, § *Décisions du Project Lead*) ; la colonne `invoice_lines.product_id` est à étudier avec l'Epic 80.
    `deplacerLigne` (l. 85) rend les **mêmes objets** : les liens suivent un déplacement.
  - **Ligne éligible** : ligne chiffrée, `_productId` posé et `_pickedPrice` non nul, prix **non retapé** :
    `unitPricePayload(unitPrice)` n'est pas `null` et **égale** `_pickedPrice`. Les deux charges sont lisibles par
    `Big` par construction ; elles se comparent en `Big` (`eq`), si bien que « 1'000 » retapé sur « 1000.00 » n'est
    pas un prix retapé, et qu'une ligne retapée puis **remise** à la valeur d'origine redevient éligible. Une saisie
    vide, ambiguë ou illisible rend la ligne inéligible, sans exception. **La description ne compte pas** : une ligne
    dont seule la description a changé reste éligible. À l'étape 5, c'est **le prix rendu** qu'on compare à
    `_pickedPrice` (la charge du prix tel qu'écrit à la dernière prise ou mise à jour), **jamais** au texte du champ.
    La fonction d'éligibilité est **pure et vit dans `invoice-lines.ts`** (nom proposé : `estEligiblePrixCatalogue`), avec ses
    tests unitaires dans `invoice-lines.test.ts`, en plus des tests du formulaire.
  - **Le bouton « Prix du catalogue à cette date »** se place avec les boutons d'ajout (`<div class="mt-3 flex gap-2">`,
    l. 1374), sous le tableau des lignes, **dans le `fieldset` de la 75-2** (l. 1024-1028, fermé l. 1396 : il est donc gelé
    comme eux). Il est **inactif** (`disabled`, visible) quand : la saisie est gelée (`saisieGelee`, ci-dessous : une lecture en cours,
    ou une issue inconnue) ; `submitting`, `conflictOpen` ou `reloading` (l. 289, 306, 307) ; la date affichée n'est pas
    stockable (`estDateStockable`, `shared/utils/date-filtre.ts` l. 19, déjà importé par `ProductPicker`, à importer dans
    `InvoiceForm`) ; aucune ligne n'est éligible. **Ces conditions s'écrivent une seule fois**, en **un seul état dérivé**
    (`$derived`), `prixCatalogueInactif = saisieGelee || submitting || conflictOpen || reloading ||
    !estDateStockable(date) || !uneLigneEligible` (`uneLigneEligible` : au moins une ligne pour laquelle
    `estEligiblePrixCatalogue` est vraie). **Cette même expression** sert au `disabled` du bouton **et** à la garde du
    gestionnaire (DRY ; `lectureCatalogue` n'y figure pas seul : `saisieGelee` le porte déjà, et un test séparé de la même
    condition ferait une seconde garde équivalente).
  - **Au clic** : la première instruction du gestionnaire est **`if (prixCatalogueInactif) return;`** (il ne fait rien si
    l'une des conditions manque), puis :
    1. **efface le message du clic précédent**, lit **la date affichée à cet instant** (`date`), la mémorise
       (`dateDuClic`) et **bloque le formulaire** (`lectureCatalogue = true`, voir *Lecture bloquante*). Il n'y a ni
       jeton de clic, ni empreinte des lignes, ni comparaison de date à la réponse : rien ne peut changer pendant la
       lecture (DP17-bis) ;
    2. dans **un seul `try { … } catch { … } finally { … }`** : appelle `GET /api/v1/products/{id}?priceDate=<dateDuClic>`
       (`getProduct(id, dateDuClic, { retry: false })`, à importer de `$lib/features/products/products.api` ; **une seule tentative**, voir *Lecture sans relance*) **une fois par article distinct** des
       lignes éligibles, toutes les lectures ensemble ;
    3. **tout ou rien** : si une seule lecture échoue, **aucune ligne ne change** et le `catch` écrit le message
       d'échec ;
    4. sinon, **toutes les nouvelles valeurs se calculent d'abord** (une exception de `Big` ou de
       `unitPriceFieldValue` va au `catch` et ne laisse aucune ligne à moitié changée), **puis** s'écrivent : pour chaque
       ligne éligible dont le prix rendu **diffère** (en `Big`) de `_pickedPrice`, retrouvée par son `_uiKey` :
       `unitPrice = unitPriceFieldValue(<prix rendu>)` et `_pickedPrice = unitPricePayload(unitPrice)`. Rien d'autre ne
       change (ni description, ni quantité, ni taux, ni compte). Le message dit le nombre de lignes **dont le prix a
       changé** : « N lignes mises à jour au <date> » (`<date>` = `formatSwissDate(dateDuClic)`, `shared/utils/swiss-date.ts`
       l. 69), ou « Aucune ligne à mettre à jour » si ce nombre est nul ;
    5. `finally` : `lectureCatalogue = false` (le formulaire se réactive, **succès ou échec**), puis `await tick()` et
       le **focus revient sur le bouton**, par **`bouton?.focus()`** (le composant `Button` expose `ref = $bindable(null)`,
       `ui/button/button.svelte` l. 57, donc `bind:ref={bouton}` ; après « Annuler » pendant la lecture, la page est partie et
       la référence vaut `null` ; le test le simule par `unmount()`) : le bouton cliqué était inactif, et sans cela le focus tombe sur `body`.
    - **Pluriel : deux clés plates, pas de sélecteur Fluent.** `i18nMsg` (`shared/utils/i18n.svelte.ts` l. 19) lit un
      dictionnaire que le serveur pré-résout **sans arguments** : un `select` y est figé sur sa branche `*[other]` (piège établi
      par `i18n.svelte.test.ts`, « un sélecteur Fluent arrive AMPUTÉ », l. 61). Deux clés : `invoice-catalog-prices-updated-one`
      (« 1 ligne mise à jour au { $date } ») et `invoice-catalog-prices-updated-other` (« { $count } lignes mises à jour
      au { $date } ») ; le code choisit la clé selon le nombre (1 ou autre), **par deux appels `i18nMsg` à clé littérale**,
      jamais une clé concaténée (sinon `sitesNonResolus` de `i18n-keys.test.ts` bouge).
    - **Défense en profondeur** : la garde du gestionnaire (`prixCatalogueInactif`) n'est pas atteignable **par un clic
      réel** (le bouton est alors inactif) ; elle se teste comme les gardes de la 75-2, par
      `fireEvent.click` sur le bouton lui-même (AC-1 (j''') ; précédent : `InvoiceForm.test.ts` l. 2604-2640, `fireEvent.click`
      sur le bouton lui-même, l. 2630), qui ne retire aucun attribut. La condition `lineType` n'est pas dans `prixCatalogueInactif` : elle est couverte par `estEligiblePrixCatalogue` (AC-1 (e)), donc par `uneLigneEligible`.
    - **Un échec de lecture** ne change aucune ligne et affiche le message d'échec **dans la zone `role="status"`,
      jamais dans un toast** (« Annuler » reste actif pendant la lecture : un échec arrivant après la navigation
      s'écrit dans un composant démonté, sans effet, et ne doit pas faire surgir un toast sur une autre page) ; le
      formulaire se réactive dans tous les cas.
  - **Lecture bloquante (DP17-bis), par le gel de la 75-2.** Un seul état dérivé, **`saisieGelee = unknownOutcome ||
    lectureCatalogue`** (`$derived`), remplace `unknownOutcome` **dans le `disabled` du `fieldset` existant** (l. 1026) et
    **dans chacune de ses gardes de fonction** : `onContactSelect` (l. 512), `addFreeLine` (l. 530), `addCommentLine`
    (l. 553), `onProductSelect` (l. 566), `removeLine` (l. 592), `moveLine` (l. 615), la sélection du compte de ligne
    (l. 1303, où la forme est `if (!unknownOutcome)` → `if (!saisieGelee)`), l'`onclick` de « Depuis catalogue » (l. 1379), `onSubmit` (l. 802 : la garde est `unknownOutcome || created`, elle devient **`saisieGelee || created`**, `created` restant, 75-2 D3) et `verrouille` (l. 1139, pour ↑, ↓ et la
    poubelle). **Aucun second `fieldset`** ; l'étendue, les classes (`m-0 min-w-0 space-y-6 border-0 p-0
    disabled:opacity-60`) et le `data-testid="invoice-fields"` restent ceux de la 75-2. Ce que le `fieldset` **ne couvre
    pas**, par construction de la 75-2 :
    - **« Annuler »** (`invoice-form-cancel`, l. 1426) reste actif : il est dans le pied, **hors** du `fieldset`, et reste
      **hors** de toute expression de gel (c'est une navigation, non une modification) ;
    - **« Enregistrer » / « Créer la facture »** (`create-invoice-button`, l. 1428) est aussi dans le pied : son `disabled`
      (l. 1430) gagne `|| lectureCatalogue` (le `{#if !unknownOutcome}` de l. 1427 reste), et `onSubmit` rend la main sous
      `saisieGelee` (la garde de l. 802 existe déjà **après** `e.preventDefault()`, l. 789 : l'envoi implicite par Entrée dans un
      champ n'ouvre jamais l'envoi natif ; elle reste après) ;
    - le **bandeau** « Configurez les comptes de facturation » (`invoice-config-warning`, l. 1015, hors du `fieldset`) reste un
      lien actif, comme « Annuler » (le manuel dira « sauf Annuler et les liens » : c'est la règle qu'AC-6 doit écrire) ;
    - le sélecteur d'article (`<ProductPicker>`, l. 1439) et la modale de conflit (l. 1446) sont hors du `<form>` (dialogues en
      portail) : le premier ne s'ouvre que par « Depuis catalogue » (gelé), la seconde que par un 409 (impossible,
      « Enregistrer » étant gelé).
    L'indicateur « lecture des prix… » (texte neuf, clé `invoice-catalog-prices-reading`) s'affiche près du bouton, **dans la zone `role="status"`** (présente avant le clic, vide) : les lecteurs d'assistance annoncent ainsi que
    le formulaire est figé, pas seulement le résultat (le message d'un clic précédent est effacé à l'étape 1, l'indicateur
    prend sa place, puis le résultat remplace l'indicateur ; l'indicateur garde son `data-testid`). La lecture
    dure quelques centaines de millisecondes et, **sans relance** (`{ retry: false }`, voir *Lecture sans relance*), **au plus
    une tentative du client API** (`REQUEST_TIMEOUT_MS` = 30 000 ms, `api-client.ts` l. 42 ; le rejeu après un 401, avec
    rafraîchissement du jeton, `request` l. 494-540, est un angle mort assumé : rare, il ajoute des délais sans fausser les comptes) : voir *Charge des lectures*. Ni l'enregistrement, ni la modale de conflit, ni le rechargement,
    ni un changement de date ou de ligne ne peuvent donc survenir pendant elle ; **aucune réponse n'est jamais à écarter**.
    Il n'y a pas de raccourci à garder : Ctrl+S envoie `kesh:save`, que seul `JournalEntryForm` écoute. **Le gel grise le
    formulaire** (`disabled:opacity-60`, hérité de la 75-2) : c'est un état visible, écrit au manuel et à Q10.
  - **Lecture sans relance (choix de l'orchestrateur du 2026-12-11, non du Project Lead ; à confirmer avec le choix 13 de Q10, sans bloquer).**
    `getProduct` passe par `apiClient.get`, qui rejoue un GET (`DEGRADED_RETRY_DELAYS_MS` = 300, 1000, 3000, 10000 ms ;
    `api-client.ts` l. 39 et 430) : sans option, une lecture en échec durerait jusqu'à cinq tentatives de 30 s plus 14,3 s
    d'attentes, soit environ **164 s** de formulaire gelé, « Annuler » (qui jette la saisie) étant le seul recours. Le bouton
    lit donc **sans relance** : `getProduct(id, priceDate?, call?: CallOptions)` (`products.api.ts`) passe `call` à `apiClient.get` **seulement s'il est défini** (`call ? apiClient.get(url, call) : apiClient.get(url)` : sans `call`, l'appel reste à un seul argument, et les deux assertions existantes de `products.api.test.ts` (l. 27 et 32, `toHaveBeenCalledWith('/api/v1/products/7')` et `…?priceDate=2027-01-01`) restent **inchangées**, comme les cinq autres appelants ; passer `undefined` les ferait rougir, Vitest comparant la liste des arguments) ;
    le bouton appelle `getProduct(id, dateDuClic, { retry: false })`. Une seule tentative, puis le message d'échec dans la zone
    `role="status"` ; le formulaire se libère aussitôt et l'utilisateur peut cliquer de nouveau. Le comportement par défaut de
    `getProduct` (avec relances) ne change pas pour les autres appelants. Test : `products.api.test.ts` (les deux tests existants, **non modifiés**, prouvent que sans `call` `apiClient.get` est appelé
    à un seul argument ; un test neuf : avec `{ retry: false }`, il le reçoit) et AC-1 (b) (le mock reçoit `{ retry: false }` en troisième
    argument ; mutation N53).
  - **Message** : une zone `role="status"` visible près du bouton, présente avant tout clic (vide), comme la zone d'annonce de
    la 49-2 (`data-testid="invoice-lines-move-status"`, l. 1183-1190, qui est `sr-only` : celle-ci ne l'est pas). Un nouveau
    clic remplace le message ; `reloadFromServer` l'efface, sans condition, au remplacement des lignes (`lines = …`, l. 966).
  - **Identifiants de test** : `data-testid="invoice-catalog-prices-button"` (bouton),
    `data-testid="invoice-catalog-prices-status"` (zone `role="status"`) et `data-testid="invoice-catalog-prices-reading"`
    (indicateur). L'étiquette du sélecteur a déjà son identifiant (`product-picker-price-date`, 70-1b-2). Sous la modale de
    conflit, la bibliothèque de dialogue masque le reste de la page, et une requête par rôle n'y trouve pas le bouton.

## Critères d'acceptation

**Montage commun** : le `describe` neuf de cette story vit au niveau du fichier `InvoiceForm.test.ts`, avec `pinClock()`. Aides à
**remonter au niveau du fichier** (aujourd'hui locales à des `describe`) : `PRIX`, `NOMS`, `JOUR_SERVEUR`, `prixA`, `article`,
`prixDesLignes`, `dater`, `dernierAppel` (du `describe` de la 70-1b-2, l. 2655-2750) ; **`prixDesLignes(c)` filtre sur
`i[0]?.value === NOMS[501]` et rend `[]` dès qu'une description est changée** (AC-1 (d), « Loyer janvier ») : T1 ajoute une aide
`prixDeLaLigne(c, rang)` qui lit le prix **par rang de ligne** (`rangs(c)[rang]`, troisième champ texte), et (d) s'en sert ; le mock
`article()` (l. 2678-2692) rend `defaultRevenueAccountId: null` : l'article de `getProduct` aux valeurs distinctes de (b) est une
**variante à écrire** (T1) ; le `beforeEach` du mock de `listProducts` **n'est pas remonté** : au
niveau du fichier il remplacerait la liste vide du `beforeEach` global (l. 200-207) pour tous les `describe` ; il est **rejoué dans le
`describe` neuf** ; `choisir`, `monter`, `soumettre`, `valeurs`, `gele`, `listContactsMock` (du `describe` de la 75-2,
l. 2337-2402 : `monter` est un formulaire envoyable, client choisi, ligne décrite) ; `rangs` (défini deux fois, l. 2375 et
2707). Le mock de `getProduct` (l. 56-60 ; la factory de la l. 60 ne transmet aujourd'hui que `(id, d)` : elle transmet aussi le
troisième argument `call`) reçoit sa **règle datée** : `getProductMock.mockImplementation(async (id, d) => article(id, d))`, qui
rend la `priceDate` demandée, **avec un article aux valeurs distinctes de celles de la ligne** (taux `8.10`, compte par défaut
non nul, nom différent : voir (b)) ; l'article B (502) sert ici (tout ou rien).
**Piège du dictionnaire** : le fichier moque **tout** `$lib/shared/utils/i18n.svelte` (l. 17-23, `i18nMsg` seul), donc
`loadI18nMessages` y est absent et un test ne peut pas y charger un dictionnaire servi comme le serveur. Le test (b) et (b')
exigent le module **réel** : remplacer ce mock par le module réel (le `_messages` vide rend alors le repli, comme le mock ;
**à prouver en rejouant tout le fichier** avant d'écrire le test (b)), ou le conserver et écrire (b) et (b') dans un fichier
neuf sans ce mock. Le choix se fait à T1 et s'écrit au Dev Agent Record.

1. **Le bouton (E2)**, Vitest. Sauf mention, deux lignes prises au catalogue le 2026-12-20 (A, puis A de nouveau) à
   `1000.00`, puis la date changée au 2027-01-15 (les helpers `dater` et `pickFirstProduct(container, getByText, NOMS[501])`
   existent). Les réponses de `getProduct` sont des promesses différées quand le test le demande. **Une ligne retapée, puis
   remise à la valeur d'origine, redevient éligible** (règle visible, (c)).
   - (a) **changer la date ne déclenche rien** : après le changement (événements `input` et `change`) et le rendu,
     `getProductMock` n'a pas été appelé ; la zone de message
     est vide, **seul élément neuf** : ce que le test « changer la date ne change aucun prix » de la 70-1b-2 (l. 2817-2840) asserte déjà
     (`getProductMock` non appelé, `listProductsMock` non rappelé, prix gardés) n'est pas redemandé ; test **ajouté** à ceux de la
     70-1b-2, non refait ;
     (a') **identifiants** : le bouton et la zone se retrouvent par `invoice-catalog-prices-button` et
     `invoice-catalog-prices-status` ;
   - (b) **clic** : `getProductMock` est appelé **une seule fois** (un article distinct), avec `(501, '2027-01-15', { retry: false })` (trois arguments) ;
     les deux lignes passent à `1100.00` (forme du champ, depuis « 1100.0000 ») ; description, quantité, **taux** et
     compte inchangés, **prouvés par des valeurs distinctes de celles de l'article** : le mock de `getProduct` rend un article
     de taux `8.10`, de compte par défaut non nul et de nom différent, et, **avant le clic**, la ligne porte un taux `2.60`, un compte
     (`SERVICES`) et une quantité `3`, que le test asserte identiques après (sans cela un code qui réécrirait le taux, le compte
     ou la quantité depuis l'article laisserait (b) au vert, le taux et le compte de la ligne prise au catalogue étant ceux de
     l'article) ; message « 2 lignes mises à jour au 15.01.2027 », **avec un dictionnaire servi comme le
     serveur** : le test charge le dictionnaire par `loadI18nMessages`, `apiClient.get` **espionné** (`vi.spyOn`, non
     mocké au niveau du module : `isApiError`, du même module, sert au formulaire), avec les deux clés `-one` et
     `-other` pré-résolues **sans arguments** ; `_messages`, état du module, est **remis à vide** en `afterEach`
     (`loadI18nMessages` avec `apiClient.get` rendant `{ locale: 'fr-CH', messages: {} }`) pour ne pas fuir vers les tests
     suivants du fichier ; le test vérifie la forme plurielle. Puis date remise au 2026-12-20 et nouveau clic, sans
     retoucher les prix : les deux lignes reviennent à `1000.00` (preuve que `_pickedPrice` a suivi) ; (b') même
     dispositif, mais **une seule ligne A** (non le montage par défaut à deux lignes) → « 1 ligne mise à jour au
     15.01.2027 » (et non « 1 lignes ») : le test est rouge si le code n'a qu'une clé ;
   - (c) une ligne A retapée à `1050` avant le clic n'est **pas** touchée, l'autre l'est ; message « 1 ligne mise à
     jour au 15.01.2027 » ; **puis la ligne retapée est remise à `1000.00`** : elle redevient éligible, un nouveau clic
     la met à `1100.00` ;
   - (c') une ligne A retapée à `1'000` (même montant, autre forme) **reste éligible** et passe à `1100.00` ;
   - (d) une ligne A dont **seule la description** a changé (« Loyer janvier ») reste éligible et passe à `1100.00` ;
     sa description reste « Loyer janvier » ;
   - (e) une ligne libre et une ligne de commentaire ne sont jamais éligibles : avec elles seules, le bouton est
     inactif ; avec une ligne A en plus, le clic ne touche qu'elle ;
   - (f) un brouillon ouvert (`invoice` fourni, `invoiceWith([null, null])`, lignes enregistrées) : bouton **inactif**, aucun
     `getProduct`, à l'ouverture, après un changement de date, et après `reloadFromServer` ; (f') dans ce brouillon, une ligne
     **ajoutée** depuis le catalogue → bouton actif ; date changée, clic → `getProduct` n'est appelé que pour
     l'article de cette ligne, seule elle change, les lignes enregistrées gardent leur prix ; (f'') même règle après
     un « Recharger » (`reloadFromServer` ne pose aucun lien) ;
   - (g) date vide ou incomplète (`0202-01-15`) → bouton inactif, aucun appel ;
   - (h) **aucun écart** : clic à une date où le catalogue donne les prix affichés (2026-12-20) → lignes inchangées,
     message « Aucune ligne à mettre à jour » ;
   - (i) **tout ou rien** : une ligne A et une ligne B ; la date est **changée avant le clic** (sans écart de prix,
     N20 ne serait pas tuée) ; la lecture de B échoue → aucune des deux ne change, message d'échec ;
   - (j) **pendant la lecture** (montage par défaut, promesse différée, formulaire bloqué, DP17-bis) : le bouton est
     `gele` (`el.matches(':disabled')`, aide du fichier : le projet n'installe pas `jest-dom`, `toBeDisabled` n'existe pas ;
     sous un `fieldset`, l'attribut n'est pas porté par chaque contrôle, et `:disabled` lit aussi le `fieldset` ; la propriété
     `.disabled` ne convient pas) et l'indicateur « lecture des prix… » est présent ; **le message d'un clic
     précédent** (« 2 lignes mises à jour… », obtenu avant) **a disparu** dès le clic suivant, pendant la lecture ;
   - (j') **assertion générique** : **avant le clic**, le test relève l'ensemble des `input`, `select`, `textarea` et
     `button` du `<form>` qui sont **actifs** (`!gele(el)`) **sauf « Annuler »** (`invoice-form-cancel`) ; ↑ de la ligne 1
     et ↓ de la dernière sont déjà inactifs et n'en font pas partie. **Pendant la lecture, tout cet ensemble est
     `gele`** (il attrape un contrôle oublié, Contact, Échéance, Conditions et Projet compris, ainsi que
     le bouton d'enregistrement (`create-invoice-button`) qui est **hors** du `fieldset` : son propre `disabled`). Le test vérifie que l'ensemble relevé n'est
     pas vide et contient le bouton d'enregistrement (`data-testid="create-invoice-button"` : son libellé est « Créer la facture » sur une facture neuve, « Enregistrer » sur un brouillon, on ne le désigne jamais par le libellé), la date, le prix d'une ligne et les gestes de ligne ; **« Annuler » est
     asserté `!gele(…)`** (la règle « Annuler reste actif » a son test, et sa mutation N46) ; le bandeau-lien
     « Configurez les comptes de facturation » n'est pas dans l'ensemble (il reste actif) ;
   - (j'') **la réponse résolue** : tout l'ensemble relevé en (j') est de nouveau actif (`!gele`), l'indicateur
     disparaît, le **focus est sur le bouton** (`document.activeElement`) et les lignes sont à `1100.00` ; **même chose
     quand la lecture échoue** (promesse rejetée) : contrôles réactivés, focus sur le bouton, lignes inchangées, message
     d'échec **dans la zone `role="status"`, aucun toast** (`notifyError` non appelé) ; **le composant démonté
     pendant la lecture** (`unmount()` du `render`, car `goto` est un `vi.fn()` : rien ne navigue et le composant resterait monté, la
     référence du bouton jamais `null`), puis la promesse résolue : aucune exception non rattrapée (`?.focus()` ; Vitest fait
     échouer le fichier sur un rejet non géré) ; le test sert N51 ;
   - (j''') **gardes de fonction, dans un test à part de (j'')** et **sans retirer aucun attribut** (précédent de la
     75-2, l. 2604-2640) : pendant la lecture, `fireEvent.click` **sur le bouton lui-même** (jamais son icône) — (1) la
     poubelle d'une ligne ne la retire pas (`removeLine`), (2) ↓ ne la déplace pas (`moveLine`), (3) « Depuis
     catalogue » n'ouvre pas le sélecteur (garde de l'`onclick`, `listProductsMock` non appelé), (4) « Ligne libre » et
     « Commentaire » n'ajoutent rien, (5) un clic sur le bouton « Prix du catalogue » lui-même n'ajoute **aucune
     seconde lecture** (garde `if (prixCatalogueInactif) return;` du gestionnaire : `getProductMock` reste à un appel ; la
     garde étant l'**unique** test de la condition, sa suppression, N50, laisse partir une seconde lecture et (5) rougit) ;
     (6) **un `submit` sur un formulaire envoyable** (`monter()` de la 75-2 : contact choisi, ligne valide, réglages de
     facturation complets) n'appelle ni `getInvoiceSettings` ni `createInvoice` ni `updateInvoice` (`onSubmit`,
     Entrée dans un champ), **l'événement est annulé** (`expect(await fireEvent.submit(form)).toBe(false)` : `fireEvent` rend le résultat de `dispatchEvent`, faux
     si `preventDefault` a été appelé ; c'est ce qui tue la seconde forme de N42) **et le même `submit` envoyé après la fin de la lecture appelle bien
     `getInvoiceSettings`** (témoin positif : sans lui, un formulaire non envoyable rendrait (6) vert à vide) ; la garde
     de `onSubmit` est **après `e.preventDefault()`** ;
     (7) **le choix d'un contact** sous le gel (`choisir(container, AUTRE)` de la 75-2 : la liste s'ouvre sur un champ `disabled`,
     `InvoiceForm.test.ts` l. 2644-2647) ne change pas le contact (garde `onContactSelect`, l. 512 ; N54) ;
   - (k) dans un brouillon ouvert (`invoiceWith`, `getInvoiceMock` et `updateInvoiceMock` du fichier), une ligne A ajoutée
     depuis le catalogue, date changée, clic (message affiché) ; puis enregistrement : bouton inactif pendant
     `submitting` ; réponse 409 (`OPTIMISTIC_LOCK_CONFLICT`) → bouton inactif pendant la modale de conflit ; « Recharger »
     avec une relecture différée → bouton inactif pendant le rechargement ; après la relecture, la zone de message est
     **vide** (harnais du test « AC5 (L10) » de la 49-2, l. 2191-2231) ; **« Annuler » pendant le rechargement** (`reloading`
     seul, la modale fermée, comme ce même test) → bouton **toujours inactif** (N26) ; le gel de la lecture ne couvre pas ces
     trois états, d'où N24 à N26 ;
   - (l) **issue inconnue (75-2, dans `main`)** : le bouton est inactif quand `unknownOutcome` est vrai (même `fieldset`,
     même `saisieGelee`) et **se réactive à « reprendre la saisie »** (`invoice-resume-entry`) ; témoin : sous
     `unknownOutcome`, `lectureCatalogue` est faux et l'indicateur « lecture des prix… » **absent** ;
   - (m) **charge envoyée** (`invoice-lines.test.ts`, `ligneAEnvoyer` est pure) : une ligne portant `_productId` et
     `_pickedPrice` rend un objet strictement égal (`toStrictEqual`) à celui d'une ligne sans ces champs : ils ne partent
     jamais au serveur ; (m') **éligibilité**, tests unitaires de la fonction pure (cas (c), (c'), (d), (e), prix vide,
     ambigu, illisible, lien absent).
2. **Textes** (les six clés du bouton ; l'étiquette du sélecteur est à la 70-1b-2) : `invoice-catalog-prices-button`
   (libellé), `invoice-catalog-prices-updated-one`, `invoice-catalog-prices-updated-other`, `invoice-catalog-prices-none`,
   `invoice-catalog-prices-failed`, `invoice-catalog-prices-reading`, dans les **quatre** catalogues
   (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, à côté de `invoice-product-price-date`, l. 807 ou 811) ; deux
   clés plates pour le pluriel, sans sélecteur Fluent ; les `data-testid` d'E2 reprennent les mêmes noms. Clés libres
   aujourd'hui (grep `invoice-catalog-prices` vide hors fiche). `sitesTotal` (**4360** à la tête, `i18n-keys.test.ts` l. 1493),
   `sitesNonResolus` (31) et `sitesGabarit` (13) **recomptés depuis la source** après les ajouts (valeur posée à zéro, garde
   lancée, valeur lue) : les deux derniers ne bougent pas (aucun site dynamique ajouté). `npm run lint-i18n-ownership` : les
   composants de `lib/components` n'ont pas de feature, une clé `invoice-…` y passe.
3. **E2E** : étendre `frontend/tests/e2e/invoice-dated-prices.spec.ts` (70-1b-2, deux tests ; ses helpers locaux
   `commencerUneFacture`, `ouvrirLeSelecteur`, `entree`, `prixDeLaLigne`, `supprimerLaLigne`, `creerUneFactureParLEcran`
   servent) par **un troisième test** (et non en modifiant les deux premiers, dont le second reste le témoin du geste
   explicite) : article à 1000.00 dès J et 1100.00 dès V = J+30 ; dans la facture datée de D_tôt = J+10, la date passe à
   D_tard = J+40, clic sur le bouton : 1100.00 et le message « 1 ligne mise à jour au <D_tard> » (dictionnaire **réel** du
   serveur : c'est ce test qui tue N30) ; **article archivé** avant le clic (helper `archiveProductViaApi(page, productId)`
   **à écrire** dans `helpers/api-fixtures.ts` : `GET /api/v1/products/{id}` pour la `version`, puis
   `PUT /api/v1/products/{id}/archive` avec `{ version }`, comme `addPriceViaApi`) : le bouton relit quand même le prix (la
   route ne filtre pas sur `active`), la ligne passe à 1100.00, aucun message d'échec ; dans un brouillon rouvert
   (`/invoices/<id>/edit`, après `creerUneFactureParLEcran`), le bouton est inactif, et un clic après l'ajout d'une ligne
   depuis le catalogue relève **une** requête `/api/v1/products/<id>?priceDate=<date>` (observateur réseau comme le
   premier test). Lecture à `axe` : bouton, zone `role="status"`, formulaire **gelé** (**risque noté** : avec `disabled:opacity-60`, les textes qui ne sont pas des contrôles, l'indicateur et la zone `role="status"`, placés dans le `fieldset`, sont atténués et peuvent lever `color-contrast` ; si c'est le cas à la recette, issue et exclusion comme #2047, et la zone `role="status"` et l'indicateur se placent hors du `fieldset`) (lecture ralentie par `page.route` sur
   `/api/v1/products/*` avec délai), avec les **mêmes exclusions** que le second test (tableau des lignes #2047 ;
   `withTags` WCAG A et AA, `heading-order` #2048), à retirer quand ces issues se ferment.
4. **Mutations** (reportées de la 70-1b-2, où N1 à N6 et N52 sont jouées ; chacune nomme le test qui la tue) :
   - N7 le clic lit la date de la facture au choix de l'article au lieu de la date affichée → AC-1 (b) (appel avec
     `2026-12-20`) ;
   - N8 la garde `estDateStockable` retirée de `prixCatalogueInactif` → AC-1 (g) ;
   - N9 les lignes à prix retapé ne sont pas exclues → AC-1 (c) ;
   - N10 la comparaison du prix retapé faite sur le texte brut (`unitPrice === _pickedPrice`) au lieu des charges en
     `Big` → AC-1 (c') ;
   - N11 l'éligibilité compare aussi la description → AC-1 (d) ;
   - N12 `onProductSelect` ne pose pas `_productId` → AC-1 (b) (bouton inactif) ;
   - N13 `ligneDepuisReponse` pose un `_productId` (par exemple l'`id` de la ligne) et `_pickedPrice` (la charge du
     prix enregistré) → AC-1 (f) (bouton actif, `getProduct` appelé) ;
   - N14 la condition « aucune ligne éligible » retirée de `prixCatalogueInactif` → AC-1 (e) (lignes libre et de
     commentaire seules : bouton actif) ;
   - N15 une lecture par ligne au lieu d'une par article distinct → AC-1 (b) (deux appels) ;
   - N16 la mise à jour écrit aussi la description de l'article → AC-1 (d) (« Loyer janvier » remplacé par le nom de
     l'article) ; **N16-bis, N16-ter, N16-quater** : la mise à jour écrit aussi le taux, le compte, la quantité → AC-1 (b)
     (valeurs de la ligne distinctes de celles de l'article) ;
   - N53 le bouton appelle `getProduct(id, date)` sans `{ retry: false }` → AC-1 (b) (troisième argument du mock) ;
   - N17 la valeur écrite est le prix brut du serveur, sans `unitPriceFieldValue` → AC-1 (b) (« 1100.0000 » au lieu de
     `1100.00`) ;
   - N18 `_pickedPrice` n'est pas mis à jour après la mise à jour → AC-1 (b), second clic (les lignes, devenues
     « retapées », restent à 1100.00) ;
   - N19 le message compte les lignes éligibles au lieu des lignes changées → AC-1 (h) (« 2 lignes mises à jour ») ;
   - N20 les lectures réussies sont appliquées malgré un échec (`Promise.allSettled` appliqué ligne à ligne) → AC-1 (i) ;
   - N23 `saisieGelee` perd `lectureCatalogue` (`unknownOutcome` seul) → AC-1 (j') (assertion générique : un contrôle au
     moins reste actif). **Une seule mutation pour le gel** : retirer `lectureCatalogue` de l'expression `disabled` d'un
     contrôle pris isolément (le bouton, la date, le prix, un geste, le sélecteur) ne change rien tant que le `fieldset`
     le couvre : ces mutations seraient équivalentes et ne sont pas écrites ;
   - N47 « Enregistrer » perd `|| lectureCatalogue` de son `disabled` (il est hors du `fieldset`) → AC-1 (j') ;
   - N46 « Annuler » déplacé dans le `fieldset`, ou gelé par `saisieGelee` → AC-1 (j') (`!gele(…)`) ;
   - N24 `submitting` retiré de `prixCatalogueInactif` → AC-1 (k) ; N25 `conflictOpen` retiré → AC-1 (k) ; N26 `reloading` retiré
     → AC-1 (k) (« Annuler » pendant le rechargement : `reloading` seul) ;
   - N27 `reloadFromServer` n'efface pas le message → AC-1 (k) (le message d'un clic préalable reste après
     « Recharger ») ;
   - N30 une seule clé de message (pluriel par sélecteur, ou clé unique) → AC-1 (b') (dictionnaire servi sans
     arguments : « 1 lignes ») **et** AC-3 (dictionnaire réel : « 1 ligne mise à jour ») ;
   - N31 `ligneAEnvoyer` reprend la ligne par spread (`_productId` et `_pickedPrice` partent au serveur) → AC-1 (m) ;
   - **Gardes de fonction (DP17-bis)**, chacune → AC-1 (j''') (`fireEvent.click` sur le bouton lui-même) : N40
     `saisieGelee` remplacé par `unknownOutcome` dans la garde de `removeLine` ; N41 dans celle de `moveLine` ; N42 la
     garde de `onSubmit` retirée (le témoin positif de (6) la fait mordre) ou placée **avant** `e.preventDefault()` (l'assertion
     d'annulation de l'événement de (6) la fait mordre) ; N48
     dans l'`onclick` de « Depuis catalogue » ; N49 dans `addFreeLine` ou `addCommentLine` ; N54 dans `onContactSelect` (AC-1 (j''') (7)) ; N50 la garde
     `if (prixCatalogueInactif) return;` du gestionnaire du bouton retirée (double clic : une seconde lecture part) →
     AC-1 (j''') (5) ;
   - N38 `lectureCatalogue` non remis à faux après la réponse → AC-1 (j'') ; N39 non remis à faux après un échec de
     lecture (`finally` remplacé par le seul chemin de succès) → AC-1 (j'') ;
   - N43 le message du clic précédent n'est pas effacé à l'étape 1 → AC-1 (j) ; N44 le focus ne revient pas sur le
     bouton → AC-1 (j'') ; N45 l'échec de lecture passe par un toast (`notifyError`) au lieu de la zone
     `role="status"` → AC-1 (j'') ; N51 `bouton.focus()` sans `?.` → AC-1 (j'') (composant démonté pendant la lecture) ;
   - *Numéros retirés, non réutilisés* : N21, N22, N28, N29 et N32 portaient sur la comparaison de date, l'empreinte
     et les états de rejet, que DP17-bis supprime ; **N33 à N37** (un contrôle laissé actif, un par contrôle),
     équivalentes sous le gel, remplacées par N23. **N1 à N6 et N52** sont à la 70-1b-2 (jouées) : les numéros de cette
     fiche **ne les reprennent pas**.
   *Angles morts assumés (gardes de fonction sans test, inventaire clos des dix sites de `saisieGelee`)* : (i) `onProductSelect`
   (l. 566) : le sélecteur d'article ne s'ouvre que par « Depuis catalogue » (gelé) et la modale de dialogue est hors du `<form>` ;
   aucun geste de l'utilisateur n'atteint la fonction pendant la lecture, et la garde est équivalente sous « Depuis catalogue » ;
   (ii) le choix du compte de ligne (l. 1303) : le champ est dans le `fieldset`, donc `disabled` (même raisonnement que pour les mutations retirées N33 à N37) ; la
   mutation de cette garde `if (!saisieGelee)` en `if (!unknownOutcome)` (forme d'avant, comme N40 et N41) est équivalente ; (iii) `verrouille` (l. 1139, ↑, ↓ et poubelle) :
   équivalente sous le `fieldset`, même raisonnement. Les sept autres sites (`onContactSelect`, `addFreeLine`, `addCommentLine`,
   `removeLine`, `moveLine`, `onSubmit`, « Depuis catalogue ») sont testés par (j''') et N40 à N42, N48, N49, N54.
   *État `created`* (angle mort assumé, sans code) : après un envoi réussi, `created` est vrai, `goto` n'est pas attendu, et le
   bouton « Prix du catalogue » (comme « Ligne libre ») reste actif jusqu'au départ de la page ; cela n'écrit rien ; il n'est pas
   dans `prixCatalogueInactif`.
   *Défense en profondeur, sans mutation* : la condition `lineType` (lignes libres et de commentaire), structurelle
   (`_productId` n'est posé que par `onProductSelect`, `deplacerLigne` conserve les objets, aucune affectation de
   `lineType` n'existe dans le formulaire, relevé au grep du 2026-12-11 ; AC-1 (e) la garde comme témoin) ; **la
   garde du gestionnaire** n'est plus une revérification en doublon : elle est l'expression même du `disabled`
   (`prixCatalogueInactif`), si bien que N8, N14 et N24 à N26 mutent l'expression partagée et sont tuées par (g), (e) et (k)
   (l'état du bouton), et N50 par (j''') (5) (même famille que N33 à N37 : retirer un terme que couvre une autre expression est
   équivalent et ne s'écrit pas ; il n'y a plus ici de terme couvert). Comme à la 70-1b-2 : chaque mutation est suivie d'un `npm run build`, et le fichier restauré par
   `git checkout -- f` puis `touch f` (cargo et vite gardent l'artefact muté).
5. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`) : bouton actif et bouton
   inactif (date incomplète, brouillon rouvert) ; message après une mise à jour au pluriel et au singulier (« 1 ligne mise à
   jour ») ; message « Aucune ligne à mettre à jour » ; message d'échec ; formulaire **grisé** avec l'indicateur « lecture des
   prix… » et « Annuler » actif (lecture ralentie pour la capture). Aucune capture du manuel à la main (D11).
6. **Manuel FR** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) : **sous-section sœur** neuve, juste après *Le prix d'un
   article à la date de la facture* (l. 191-221), `\subsection{Le bouton «~Prix du catalogue à cette date~»}` avec
   `\label{sec:bouton-prix-catalogue}`, même structure (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`), marqueur
   `% report epic 70` seul (aucun script ni test ne lit ce marqueur ; pas de `% Rnnn` neuf). **Règles visibles à écrire**, chacune
   sa ligne dans `\keshregles` :
   - le bouton « Prix du catalogue à cette date » relit les prix **à la date affichée au moment du clic** ;
   - les lignes concernées : celles prises au catalogue pendant la saisie et dont le prix n'a pas été retapé ; une
     ligne au prix retapé n'est pas touchée ; le même montant écrit autrement (« 1'000 ») ne compte pas comme
     retapé ; une ligne retapée puis remise au dernier prix repris du catalogue (celui de la prise au catalogue ou de la dernière mise à jour par le bouton) redevient concernée ; **la description ne compte pas** ;
   - seul le prix change, jamais la description, la quantité, le taux ni le compte ;
   - le message dit combien de lignes ont changé, ou qu'aucune n'était à mettre à jour ; en cas d'échec, il s'affiche
     dans la page et ne disparaît pas tout seul ;
   - le bouton est inactif quand la date est vide ou incomplète, quand aucune ligne n'est concernée, et pendant une
     lecture, un enregistrement, un conflit, un rechargement, ou après une réponse perdue du serveur (issue inconnue : il se
     réactive à « reprendre la saisie », comme le reste du formulaire) ;
   - l'article repris peut être archivé depuis : le bouton relit son prix quand même (règle testée en AC-3) ;
   - **tout ou rien** : si la lecture échoue pour un article, aucune ligne ne change, et un message le dit ; **le bouton ne
     retente pas la lecture** : si elle échoue, le formulaire se libère aussitôt et un message le dit ; cliquez de nouveau pour
     réessayer ;
   - pendant la lecture des prix, la facture ne se modifie pas : les champs, les lignes et l'enregistrement sont
     inactifs et grisés, **sauf « Annuler » et les liens** ; ils se réactivent à la réponse, réussie ou non ;
   - les lignes déjà enregistrées d'un brouillon rouvert, ou rechargées après un conflit, ne sont pas concernées :
     elles se corrigent à la main, ou en reprenant l'article au catalogue ; une ligne prise au catalogue après la
     réouverture l'est ;
   - la ligne reprise reste une copie (R047) : le bouton ne change que le prix ;
  - **le bouton ne modifie que l'écran** : rien n'est écrit au serveur par le clic ; il faut enregistrer la facture pour
    garder les prix ;
  - **le message de la dernière lecture reste affiché** tant qu'on ne clique pas de nouveau ni ne recharge la facture, même
    après d'autres modifications (choix 14 de Q10).
   **Trois lignes existantes à reprendre dans la même release** : (0) **R022** (`facturation.tex` l. 127, « Chaque bouton ajoute sa
ligne en fin de tableau. % R022 ») : le bouton neuf se range dans la même rangée sous le tableau (« Sous le tableau, cliquez sur
*Ligne libre*, *Depuis catalogue* ou *Commentaire*, l. 120) mais **n'ajoute aucune ligne** : la phrase se réécrit (« Chacun de ces
trois boutons ajoute sa ligne… », le bouton « Prix du catalogue à cette date » étant décrit à part) en gardant le marqueur R022 ; (1) la règle de la section voisine « Pour recalculer une
   ligne à une autre date, retirez-la, puis reprenez l'article au catalogue » (l. 216) devient **vraie mais incomplète** : elle
   renvoie au bouton (`\S\ref{sec:bouton-prix-catalogue}`) pour les lignes prises au catalogue, et garde le geste
   « retirer, reprendre » pour les autres ; la ligne « Changer ensuite la date de la facture ne change aucun prix » (l. 215)
   reste vraie ; (2) la règle R047 (l. 239, « La copie a lieu une fois~: la ligne ne reste pas liée à l'article. ») est à
   nuancer pour le bouton, elle reste vraie pour la description, le taux et le compte. Contrôles de forme comme à la 70-1b-2 :
   `scripts/langage-clair.py` (`mesure --label sec:bouton-prix-catalogue --detail`, extraction **non vide**, **sonde positive**
   d'une phrase de plus de 25 mots, `glossaire`, `structure`), lus sur le `.tex` sans commentaires ; accord avec
   `carnet-d-adresses.tex` (« Les prix datés d'un produit », « une facture déjà émise ne change jamais quand le prix de
   l'article change »). **PDF jamais commités** (CLAUDE.md § *Fusions et fichiers communs*) ; manuels DE, IT et EN plus tard (DP9).

## Tâches / sous-tâches

- [x] T0 — reprise : relire chaque ligne citée à la tête de la branche de la story (`InvoiceForm.svelte`, `invoice-lines.ts`,
  `InvoiceForm.test.ts`, `facturation.tex`, `i18n-keys.test.ts`) ; vérifier la 75-2 (`fieldset` l. 1024, gardes) ; prouver que
  le fichier de test passe avec le module `i18n.svelte` réel (piège du dictionnaire).
- [x] T1 — test rouge : AC-1 (b) rouge ; aides de test remontées ; règle datée du mock de `getProduct`.
- [x] T2 — `LigneFormulaire` (`_productId`, `_pickedPrice`), `onProductSelect`, éligibilité pure (`invoice-lines.ts`), AC-1 (m).
- [x] T3 — bouton, `saisieGelee`, gardes, message, focus (`InvoiceForm.svelte`) ; `getProduct(id, priceDate?, call?)` et son test
  (`products.api.ts`, `products.api.test.ts`), appel du bouton en `{ retry: false }`.
- [x] T4 — textes et catalogues (AC-2).
- [x] T5 — helper `archiveProductViaApi` et E2E (AC-3) ; mutations (AC-4).
- [x] T6 — recette visuelle (AC-5) ; manuel (AC-6) ; notes de version ; contrôle de forme comme à la 70-1b-2.
- [ ] T7 — gates (frontend, `cargo test -p kesh-i18n`, E2E complet).

## Dev Notes

### Ressources

Worktree propre à la story ; si une autre story se développe en même temps, des ressources distinctes (port, bases
`kesh_<clé>`). Montage Playwright : `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`,
`KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée). Voies de verrou : `docs/agents-orchestration.md` § 5.1.

### Charge des lectures

Le bouton lance jusqu'à 200 lectures simultanées (`MAX_LINES`, `InvoiceForm.svelte` l. 654 ; 200 articles distincts) ; l'API
n'a pas de limiteur de débit, aucun défaut à ce jour. Le formulaire restant **bloqué** pendant la lecture (DP17-bis), il l'est
jusqu'à la dernière réponse ou, au plus, jusqu'au délai **d'une tentative** du client API (`REQUEST_TIMEOUT_MS` = 30 000 ms,
`api-client.ts` l. 42 ; **rejeu d'un jeton expiré (401) non compris** : le rafraîchissement et le rejeu ajoutent chacun un
délai, cas rare écrit comme angle mort assumé, sans effet sur les comptes ni les données), puisque le bouton lit **sans relance** (`{ retry: false }`, § *Lecture sans relance* : avec les relances
par défaut d'un GET, `api-client.ts` l. 39 et 430, le gel aurait atteint environ 164 s). Après un échec, l'utilisateur clique de
nouveau ; « Annuler » reste le recours pendant la lecture.

### Recoupements propres au bouton (relevé du 2026-12-11)

- **98-7 (erreurs qui restent, Epic 100, pas encore dans `main` : `notify.ts` y garde ses durées de 4 et 6 s)** : un
  `notifyError` y deviendra persistant jusqu'à sa fermeture. L'échec du bouton reste dans **sa zone `role="status"`** (jamais un
  toast, E2) ; l'échec de chargement du sélecteur garde son `notifyError` d'origine (non modifié par cette fiche).
- **Epic 100, 98-4 et 98-6** (relevés de la 70-1b-2, branche `origin/epic/100-socle-interface-suite`) : la garde
  `components/ui/tableaux-inventory.test.ts` fixe `InvoiceForm.svelte: 1` `<table>` : cette fiche n'en ajoute aucun ; si #1897
  déploie `DateInput` sur `invoice-date`, l'état `date` reste `AAAA-MM-JJ` (le bouton le lit tel quel pour `getProduct` et
  `estDateStockable`) et les tests qui posent la date (`dater`) se reprennent. À relire à la fusion de l'epic dans `main`.
- **89-8** : la garde `features/accounts/account-autocomplete-retry-inventory.test.ts` compte les balises
  `<AccountAutocomplete`. Cette fiche **n'en ajoute aucune** ; si le développement en ajoutait une, la garde s'étend dans
  le même commit (`loadError=` et `onRetry=`, ou entrée à `SANS_LOAD_ERROR` avec motif).
- **89-7 (taux désactivé)** : le bouton ne relit **que le prix** ; une ligne au taux désactivé le garde, avec sa marque
  « (désactivé) » et le refus à l'enregistrement (`validateClient`). Rien à coder ; AC-1 (b) vérifie « taux inchangé ».
- **Socle de l'Epic 98** : le message et le bouton n'emploient ni `PageHeader`, ni `StatusBadge`, ni `Amount` ; aucun `<h1>`
  ajouté (`gabarit-inventory.test.ts`, 98-3). Le bouton est un `Button` (`variant="outline"`) comme ses voisins.
- **70-1b-1** : sa fiche (`70-1b-1-fiche-article-prix-dates.md` l. 630) renvoie encore le bouton à « la 70-1b-2 » ; fiche close,
  non reprise ici : le bouton est à cette story.

### Findings de recyclage hérités (validation P1 à P6 du 2026-12-03, rapports `kesh-gate-logs/701/70-1b-2-validation-P*.md`)

Le second recyclage de la 70-1b-2 venait de **la lecture bloquante** (DP17-bis) et non du sélecteur : M1 de la P4 (réponse
écartée, jeton), M2 de la P5 (mutations équivalentes du `fieldset`, N33 à N37), M4 de la P6 (`removeAttribute` dans les tests
de gel), M1 et M2 de la P6 (fusion avec le `fieldset` de la 75-2, « Annuler » sans test), M3 de la P6 (garde de `onSubmit`
non tuée, N42). Réponses déjà écrites ci-dessus : un seul état `saisieGelee` dans le `fieldset` de la 75-2, « Enregistrer »
au `disabled` propre, « Annuler » hors du gel, gardes de fonction testées par `fireEvent.click` sur le bouton lui-même
(précédent de la 75-2, l. 2604-2640), garde de `onSubmit` après `e.preventDefault()` avec témoin positif. **Si cette fiche
recycle encore**, la variante B de l'ancien signal est la suivante : garder le bouton **sans lecture bloquante** (un refus
plutôt qu'un blocage : bouton inactif pendant sa lecture, n'écrit que les lignes dont le prix est encore, à la réponse, celui
du clic).

## Questions au Project Lead

- **Q10 (ouverte, sans bloquer le travail)** — choix de produit que la fiche a tranchés seule, à confirmer ; recommandation de
  l'orchestrateur : les garder, tous conformes à « rien ne change sans geste ». Quatorze choix, numérotés « choix 1 » à « choix 14 » de Q10 (la « Q10-13 » de la 70-1b-2, `Amount`, est un autre
  point, d'une autre fiche : ici 13 et 14 sont les numéros de cette liste) :
  1. « 1'000 » retapé sur « 1000.00 » **ne compte pas comme retapé** (comparaison en `Big`) ;
  2. le message compte les lignes **dont le prix a changé**, non les lignes éligibles ;
  3. la **description ne compte pas** dans l'éligibilité : une ligne dont seule la description a changé est mise à
     jour ;
  4. **la lecture est bloquante** (DP17-bis) : pendant elle, les champs, les lignes et « Enregistrer » sont inactifs et
     le bouton aussi ;
  5. **le bouton relit le prix d'un article archivé depuis la prise au catalogue**, comme le fait le serveur (il ne
     filtre pas sur `active`, vérifié au code le 2026-12-11) ; l'alternative serait d'écarter cet article ou de le signaler
     à l'écran ;
  6. **le bouton est toujours visible**, inactif quand rien n'est éligible, au lieu d'apparaître au besoin ;
  7. **seul le prix est relu** : ni le taux de TVA ni le compte de l'article ne suivent (E2, AC-6) ;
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
  13. **la lecture du bouton se fait sans relance** (une tentative, puis le message ; cliquer de nouveau pour réessayer) —
      choix de l'orchestrateur du 2026-12-11 ; recommandation : le garder. L'alternative était de garder les relances du client
      API (gel jusqu'à environ 164 s) et de l'écrire au manuel (voir *Lecture sans relance*) ;
  14. **le message de la dernière lecture reste affiché** tant qu'on ne reclique pas ni ne recharge, même après d'autres
      modifications de la facture ; recommandation : le garder, écrit au manuel.
- **Q8 de la 70-1b-2 (ordre avec l'Epic 77)** : levée (la 77-0 et la 77-1a sont dans `main`) ; le manuel s'écrit dans le
  chapitre réécrit (AC-6).

## Décisions du Project Lead

*(Texte reporté de la 70-1b-2, relu le 2026-12-11 contre sa fiche et le fichier d'epic ; le statut de chacune est dit.)*

- **DP17 (2026-12-03) — décidée par le Project Lead.** Un bouton explicite remplace l'avis automatique de DP6.
  - Le sélecteur d'article prend le prix à la date de la facture, avec l'étiquette « prix au <date> » (E1) : **livré par la
    70-1b-2** (« DP17 (2026-12-03) — partie qui reste ici », sa fiche, § *Décisions du Project Lead*).
  - Changer la date ne déclenche rien : aucune lecture, aucun avis, aucune minuterie. Les lignes gardent leur prix
    (**livré**, 70-1b-2, E2).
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
- **DP11 (2026-12-02) — décidée par le Project Lead** (fiche de la 70-1b-2, § *Décisions du Project Lead*) : option (a), la
  limite s'écrit au manuel ; une ligne déjà enregistrée ne garde pas son article ; l'option (c), la colonne
  `invoice_lines.product_id`, est à étudier avec l'Epic 80 (fichier d'epic, § *À étudier avec la 70-2*, devenu l'Epic 80).
- **Variante A (2026-12-10) — décidée par Guy** (fiche de la 70-1b-2, Change Log, entrée du 2026-12-10 ; fichier d'epic,
  l. 3 et 77 ; **le texte de la variante B ne se lit plus qu'à l'historique** : `git show 7a632dcf4:_bmad-output/implementation-artifacts/70-1b-2-facture-prix-dates.md`, l. 693-695) : le bouton sort de la 70-1b-2 et devient cette story. Guy a retenu la variante A et non la variante B (le bouton
  **sans** lecture bloquante), qui reste le repli de cette fiche (voir *Findings de recyclage hérités*).
- **DP17-bis (2026-12-03) — décision de conception de l'orchestrateur, signalée au Project Lead ; non remise en cause par la
  variante A, qui sortait le bouton sans toucher à son mécanisme.** *Elle précise le mécanisme de DP17 sans en changer le
  principe ni le comportement visible, sauf qu'on ne peut plus rien modifier pendant la lecture.* La lecture du bouton est
  **bloquante** : pendant elle, le formulaire entier est inactif (« Enregistrer », date, lignes, sélecteur d'article, bouton)
  et un indicateur « lecture des prix… » s'affiche ; il se réactive à la réponse, réussie ou non. La date et les lignes ne
  pouvant plus changer pendant la lecture, ni l'enregistrement, ni le conflit, ni le rechargement ne pouvant y survenir, **la
  réponse n'est plus jamais écartée** : l'empreinte des lignes, la comparaison de date, les états de rejet (`submitting`,
  `conflictOpen`, `reloading` à l'arrivée) et le message « recommencer » disparaissent ; `reloadFromServer` efface simplement
  le message. *Motif : trois MEDIUM de la validation P4 (M1, M2, M3) naissaient des remédiations successives de ce
  mécanisme.* Le texte de DP17 ci-dessus reste celui d'origine : sa ligne sur la réponse écartée est remplacée par DP17-bis.
  **À confirmer par Guy avec Q10 (choix 4, 9 et 12)**, sans bloquer.
- **Question de Guy du 2026-12-10 (rappel)** — vérifiée et écrite au manuel par la 70-1b-2 : un rappel reprend les lignes de
  la facture d'origine telles qu'enregistrées. Rien à faire ici ; le bouton n'agit que sur un brouillon en saisie.

## Notes de version

- Le bouton « Prix du catalogue à cette date » reprend, au clic, les prix du catalogue à la date affichée. Il concerne les
  lignes prises au catalogue pendant la saisie, dont le prix n'a pas été retapé.
- Les lignes déjà enregistrées d'un brouillon rouvert ne sont pas concernées. Pendant la lecture des prix, la facture
  ne se modifie pas. Si la lecture échoue, aucune ligne ne change.

## Change Log

- 2026-12-10 — née du report de la 70-1b-2 (variante A, décision de Guy, premier recyclage de la 70-1b-2). Texte reporté
  tel quel depuis la fiche du 2026-12-10 (`075201d27`), **non revalidé**. Statut `drafted`.
- 2026-12-11 — **relecture au code à la tête `50e1a68d9`** (Sonnet 5.5, avant la validation) ; statut `ready-for-dev`. Aucun
  code modifié. Rien n'a été exécuté (ni gate, ni compilation, ni test) : tout est lu.
  - **Références corrigées** : les numéros de ligne de `InvoiceForm.svelte` (fichier passé de 1480 à 1481 lignes ; gardes
    l. 512, 530, 553, 566, 592, 615, 802, 1026, 1139, 1303, 1379, 1430 ; `MAX_LINES` l. 654 inchangé), `InvoiceForm.test.ts` (2867
    lignes ; précédent de la 75-2 « l. 2611 » → l. 2604-2640), `invoice-lines.ts`, `facturation.tex` (section de la 70-1b-2 l. 191-221,
    lignes à reprendre l. 215, 216 et 239), `i18n-keys.test.ts` (`sitesTotal` 4360, non 4359), `api-client.ts` l. 42 (juste) ;
    `data-testid` de l'étiquette du sélecteur : `product-picker-price-date` (la fiche écrivait `invoice-product-price-date`, qui
    est la clé i18n) ; la numérotation des AC (3, 6, 8, 9, 10, 11, sans 1 ni 2) repart de 1 : AC-1 le bouton, AC-2 textes, AC-3
    E2E, AC-4 mutations, AC-5 recette visuelle, AC-6 manuel.
  - **Sorti de la fiche (livré par la 70-1b-2)** : changer la date ne déclenche rien, le sélecteur au prix de la date,
    l'étiquette, `priceDate` de la liste, `getProduct(id, priceDate?)` (70-1b-1), les helpers E2E `createProductViaApi` et
    `addPriceViaApi`, la section du manuel de la 70-1b-2, `pickFirstProduct` à nom facultatif, les articles A et B et le mock
    de `listProducts`.
  - **Entré (manquait)** : (1) **piège du dictionnaire** : `InvoiceForm.test.ts` moque tout `i18n.svelte` (l. 17-23) et le mock
    n'a pas `loadI18nMessages` : AC-1 (b) et (b') ne pouvaient pas s'écrire ; décision à T1 (module réel, ou fichier neuf) ;
    (2) aides de test à **remonter** au niveau du fichier (aujourd'hui locales à deux `describe`, dont `rangs` en double) ;
    (3) éligibilité en **fonction pure** de `invoice-lines.ts` avec tests unitaires (AC-1 (m')) ; (4) `getProductMock` n'est
    qu'un espion : sa règle datée s'écrit ici ; (5) `archiveProductViaApi` décrit (version, `PUT …/archive`) ; (6) E2E : un
    **troisième** test, sans modifier les deux premiers, `axe` avec les exclusions de #2047 et #2048 ; (7) deux lignes du manuel
    de la 70-1b-2 à reprendre (l. 216, « retirez-la, puis reprenez », et R047 l. 239) ; (8) deux appels `i18nMsg` à clé
    littérale (garde `sitesNonResolus`) ; (9) `bind:ref` du `Button` pour le focus ; (10) recoupement 98-7 relu (pas encore dans
    `main`).
  - **Décisions** : DP17 et DP11 (Project Lead) et variante A (Guy, 2026-12-10) marquées décidées, avec leur source ; DP17-bis
    reste une décision de conception de l'orchestrateur, **non rattachée à une décision de Guy** (Guy a écarté la variante B,
    sans la citer) : à confirmer avec Q10, sans bloquer. Q10 reste ouverte, recommandation inchangée (les garder).
  - **Modules** : deux (`kesh-i18n`, domaine des factures du frontend) ; pas de signal de splitting.
  - **À lancer par l'orchestrateur** : validation P1 en contexte frais, **modèle Opus** (la relecture a été faite par Sonnet),
    avec le manuel nommé parmi les axes (PDF aplati) et les axes exercés ou non déclarés.
- 2026-12-11 — **validation P1 (Opus) 0/0/6/11 remédiée ; M2 tranché par l'orchestrateur (une seule tentative) ; passe suivante :
  complète, Sonnet** (rapport `kesh-gate-logs/e70/70-1b-3/validation-P1.md`). Prémisses relues au code avant correction : toutes
  exactes (`jest-dom` absent ; `api-client.ts` l. 39, 42 et 430 ; `getProduct` sans `CallOptions`, `products.api.ts` l. 43-46 ;
  `goto` en `vi.fn()` ; mock de `getProduct` l. 56-60). Aucun finding écarté.
  - **M1** : `gele(el)` (`:disabled`) à la place de `toBeDisabled` en (j), (j') et N46. **M2** : choix de l'orchestrateur, non du
    Project Lead : lecture **sans relance** (`getProduct(id, date, { retry: false })`, option ajoutée à `products.api.ts`, défaut
    inchangé) ; le gel dure au plus une tentative ; la durée de 30 s est maintenant exacte ; `features/products` entre dans les
    modules (**trois**) ; ligne de manuel ajoutée ; N53 ; hors Q10, dite ouverte à confirmation. **M3** : article du mock aux valeurs
    distinctes, ligne à taux `2.60`, compte, quantité `3`, N16-bis à N16-quater. **M4** : `unmount()` pendant la lecture (N51).
    **M5** : `await fireEvent.submit(form) === false` (N42, seconde forme). **M6** : (7) `onContactSelect` testé (N54) ; angles morts
    assumés déclarés pour `onProductSelect`, le choix du compte et `verrouille`.
  - **LOW (les onze, en un lot)** : L1 (a) réduit à la zone vide ; L2 « le manuel dira » ; L3 R022 ajouté aux lignes à reprendre ;
    L4 état figé après réponse perdue dans la règle du bouton inactif ; L5 variante B citée par `git show 7a632dcf4` ; L6 **cas
    « article supprimé » retiré** (aucune route ne supprime un article, `lib.rs` : seul l'archivage ; un 404 relève du tout ou rien ;
    la fiche ne le portait pas) ; L7 `beforeEach` de `listProducts` rejoué dans le `describe` neuf, non remonté ; L8 risque de
    contraste `axe` du formulaire grisé noté à AC-3 ; L9 « dernier prix repris du catalogue » ; L10 `saisieGelee || created` ;
    L11 mock l. 56-60. Axe 8 : fiche close de la 70-1b-1 non touchée.
  - **Propagation (grep de la valeur)** : `toBeDisabled` (n'apparaît plus que dans l'explication de son absence), `30 s` / `30 000`
    (sites de § *Charge des lectures* et du gel reformulés), `article supprimé` (aucun site), `Chaque bouton ajoute sa ligne` (cité
    comme R022 à reprendre), nombre de modules (deux → trois, § *Modules touchés* et Change Log).

- 2026-12-11 — **validation P2 (Sonnet) 0/0/1/9 remédiée ; passe suivante : ciblée (une lentille : N50 et la garde partagée), Haiku**
  (rapport `kesh-gate-logs/e70/70-1b-3/validation-P2.md`). Prémisses relues au code avant correction : exactes
  (`products.api.test.ts` l. 27 et 32 asserte un seul argument ; `prixDesLignes`, `InvoiceForm.test.ts` l. 2711-2716, filtre sur
  le nom ; le bouton du pied est « Créer la facture » sur une facture neuve). Aucun finding écarté.
  - **M1** (N50 équivalente) : une seule expression dérivée, `prixCatalogueInactif`, sert au `disabled` du bouton et à la
    garde `if (prixCatalogueInactif) return;` du gestionnaire ; N50 = garde retirée, tuée par (j''') (5) ; N8, N14, N24 à N26
    mutent l'expression, tuées par (g), (e), (k) ; N33 à N37 (même famille) étaient déjà écartées, les angles morts (ii) et (iii)
    gardés ; le paragraphe « revérifications » réécrit.
  - **L1** : `getProduct` ne passe `call` que s'il est défini (`call ? get(url, call) : get(url)`) : les deux assertions
    existantes restent inchangées, les autres appelants aussi ; AC-1 (b) attend `(501, '2027-01-15', { retry: false })`.
    **L2** : borne = une tentative, rejeu après 401 écrit comme angle mort. **L3** : phrase périmée de § *Modules touchés*
    réécrite. **L4** : Q10-13 (lecture sans relance, garder) ; **L6** : Q10-14 (message qui reste affiché) et deux règles au
    manuel (le bouton ne modifie que l'écran ; le message reste). **L5** : `create-invoice-button`, jamais le libellé.
    **L7** : l'indicateur dans la zone `role="status"`. **L8** : aide `prixDeLaLigne` par rang, variante de `article()`.
    **L9** : `created` angle mort assumé. Axe 8 : fiche close de la 70-1b-1 non touchée.
  - **Propagation (grep de la valeur)** : `toHaveBeenCalledWith(` (l. 167 seule, les autres assertions ne sont pas de la fiche),
    `30 s` (l. 165 et 616, historique de P1 ; § *Charge des lectures* et le gel corrigés), `Enregistrer` (désignations de test
    corrigées, les autres sites sont des libellés ou des mutations), `N50` (trois sites alignés), « revérifi » (réécrit).

- 2026-12-11 — **développement** (Sonnet 5.5) : tests rouges puis verts, bouton, gel `saisieGelee`, six clés, E2E, manuel, mutations jouées (une survivante équivalente, N43 ; N41 tuée après renforcement du test) ; statut `review`. Détail et chiffres au Dev Agent Record. Aucune prémisse fausse qui change une règle.

## Dev Agent Record

### Agent Model Used

Sonnet 5.5 (développement, 2026-12-11).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/e70/70-1b-3/` : `mutations.log` (une ligne par mutation), `build-api.log`, `backend.log`, `captures/`.

### Completion Notes List

**Étape 0 (prémisses relues au code).** Exactes : `getProduct(id, priceDate?)` sans `CallOptions` ; `Button` expose `ref = $bindable(null)` ; `fieldset` et gardes de la 75-2 aux sites nommés ; `invoice-form-cancel` hors du `fieldset` ; clés `invoice-catalog-prices-*` libres ; `sitesTotal` 4360. **T0 prouvé** : `InvoiceForm.test.ts` passe avec le module `i18n.svelte` **réel** (le mock retiré, 129 tests verts avant tout ajout) : choix « module réel », pas de fichier neuf. Aucune prémisse fausse qui change une règle. Trois écarts de réalisation, sans effet sur une règle :
- **N43 est équivalente** (survivante) : la zone `role="status"` rend l'indicateur **à la place** du message tant que `lectureCatalogue` est vrai, puis le résultat (succès ou échec) remplace l'indicateur ; le message du clic précédent n'est donc jamais visible pendant la lecture, avec ou sans l'effacement de l'étape 1. L'effacement est gardé (il suit la fiche, et défendrait un balisage où l'indicateur ne remplacerait plus le message) ; (j) asserte quand même l'absence du message ancien.
- **N41 survivait** au premier jeu : (j''') (2) descendait la ligne 2, échangée avec une ligne A identique, donc invisible. (2) descend maintenant la ligne 1 (libre) sous une ligne A ; N41 rouge au rejeu.
- **Playwright ne tient pas un `fieldset` pour un contrôle désactivable** (`toBeDisabled` rend « enabled » sur `<fieldset disabled>`) : l'E2E lit l'attribut `disabled` du `fieldset` et `toBeDisabled` d'un champ du `fieldset` (la date) et du bouton d'enregistrement.

**Réalisé.** `LigneFormulaire` gagne `_productId` et `_pickedPrice` ; `estEligiblePrixCatalogue` (pure, `invoice-lines.ts`, comparaison en `Big`) ; `onProductSelect` pose le lien ; `saisieGelee = unknownOutcome || lectureCatalogue` remplace `unknownOutcome` aux dix sites de la fiche (`disabled` du `fieldset` compris) ; `prixCatalogueInactif` (un seul `$derived`) sert au `disabled` du bouton et à `if (prixCatalogueInactif) return;` ; `lirePrixCatalogue` (une lecture par article distinct, `getProduct(id, dateDuClic, { retry: false })`, `Promise.all`, tout calculé avant d'écrire, `finally` : `lectureCatalogue = false`, `await tick()`, `boutonCatalogue?.focus()`) ; message et indicateur dans la zone `role="status"` (dans le `fieldset`, près du bouton) ; « Enregistrer » gagne `|| lectureCatalogue` ; `reloadFromServer` efface le message ; `getProduct(id, priceDate?, call?)` ne transmet `call` que s'il est défini ; six clés dans les quatre `messages.ftl` ; `sitesTotal` 4366 (6 appels `i18nMsg`, lu à la garde).

**Tests, ce qui a tourné (chiffres).**
- Rouge puis vert : `invoice-lines.test.ts` 8 rouges → 27 verts ; `InvoiceForm.test.ts` 23 rouges → 152 verts (129 avant) ; `products.api.test.ts` 2 tests ajoutés, `{ retry: false }` transmis et appel à un seul argument sans option (les deux assertions existantes, non modifiées, passent).
- Aides remontées au niveau du fichier : `listContactsMock`, `CLIENT`, `AUTRE`, `choisir`, `rangs` (une seule définition), `monter`, `soumettre`, `valeurs`, `gele`, `PRIX`, `NOMS`, `JOUR_SERVEUR`, `prixA`, `article`, `prixDesLignes`, `dater`, `dernierAppel` ; ajoutées : `prixDeLaLigne(c, rang)` et `articleRelu` (nom, taux `8.10` et compte distincts de la ligne, taux `2.60` et compte `SERVICES` posés avant le clic). Le `beforeEach` de `listProducts` est rejoué dans le `describe` neuf, non remonté. Le mock de `getProduct` reçoit sa règle datée et transmet le troisième argument.
- Final, rejoué après la dernière correction du code et des tests : `npm run test:unit` **427 fichiers, 7564 tests verts** (157 s) ; `npm run check` **0 erreur** (30 avertissements, 4 fichiers, hors fiche) ; `npm run lint-i18n-ownership` vert ; `npm run build` vert ; `cargo test -p kesh-i18n` 43 verts ; `cargo fmt --all -- --check` vert ; `cargo build -p kesh-api` vert (rien de Rust ne change).
- **Playwright** (backend 3113, `kesh_e2e_7013`, build du frontend à la tête) : `invoice-dated-prices.spec.ts` **3 verts** (23,7 s), dont le troisième (bouton, article archivé relu, brouillon rouvert, une seule requête de lecture, formulaire gelé lu à `axe` avec les exclusions #2047 et #2048 : **aucune violation `color-contrast`**, le risque noté à AC-3 ne s'est pas produit, zone et indicateur restent dans le `fieldset`) ; en voisinage, `invoice-comment-lines`, `invoice-create-unknown-outcome`, `invoice-line-reorder`, `invoice-revenue-account`, `invoice-edit-guard` : **8 verts**. **Le gate complet et l'E2E complet ne sont pas joués ici.**

**Mutations jouées** (`mutations.log` ; chacune : motif vérifié unique avant écriture, rouge lu, restauration par `git checkout -- <fichier>` puis `touch`, `git status` propre ensuite ; `npm run build` rejoué à la fin sur l'arbre restauré). Trois fichiers de test à chaque rejeu : `invoice-lines`, `products.api`, `InvoiceForm`. **Rouges** : N7, N8, N9, N10, N11, N12, N13, N14, N15, N16, N16-bis, N16-ter, N16-quater, N53, N17, N18, N19, N20, N23, N47, N46, N24, N25, N26, N27, N30 (rouge aussi à l'E2E : « 1 lignes mises à jour », dictionnaire réel du serveur), N31, N40, N41 (après renforcement de (2), voir ci-dessus), N42 (les deux formes : garde retirée, garde avant `preventDefault`), N48, N49 (`addFreeLine` et `addCommentLine`), N54, N50, N38, N39, N44, N45, N51. **N50 rouge, comme la fiche le demandait** : (j''') (5) rougit (un second `getProduct` part), ainsi que (g). **Survivante : N43**, équivalente (voir plus haut). Formes données aux mutations que la fiche ne figeait pas : N7 `dateDuClic = todayLocal()` ; N11 l'éligibilité exige une description commençant par « Loyer, objet » ; N13 `ligneDepuisReponse` pose `_productId: l.id` et `_pickedPrice` ; N16* écrivent description, taux, compte (valeurs de l'article relu) et quantité `'1'` ; N20 `Promise.allSettled` et application ligne à ligne.

**Recette visuelle** (thème clair, base E2E de démonstration, `kesh-gate-logs/e70/70-1b-3/captures/`) : `01-bouton-actif`, `02-bouton-inactif-date-incomplete`, `03-message-pluriel`, `04-aucune-ligne`, `05-message-singulier`, `06-message-echec` (échec simulé par une réponse 500), `07-formulaire-gele-lecture` (page entière : champs grisés, « lecture des prix… », « Annuler » actif), `08-brouillon-rouvert-bouton-inactif`. Un premier essai de l'échec par `route.abort()` a allumé le bandeau « Base de données temporairement indisponible » (comportement existant du client API pour une coupure, non lié au bouton) : la capture est refaite avec une réponse 500. La spec de capture, temporaire, n'est pas versionnée.

**Manuel FR** : sous-section `\subsection{Le bouton «~Prix du catalogue à cette date~»}` (`sec:bouton-prix-catalogue`), seize règles qui couvrent toutes celles de la liste de la fiche (la règle du bouton inactif scindée en deux : état courant, et réponse perdue) ; les trois lignes existantes reprises (R022, la règle « retirez-la, puis reprenez » de la section voisine, R047). `scripts/langage-clair.py` : `mesure --label sec:bouton-prix-catalogue` 0 phrase au-dessus de 25 mots (sonde positive : trois phrases détectées à la première rédaction, réécrites), `structure` 0 erreur ; `glossaire` : un seul terme (« relance », ligne 270, section du compte de produit, **d'avant cette story**). Aucun PDF commité.

**Écarts de méthode à connaître.** Quelques remplacements de texte ont été faits par un script Python et non par l'outil d'édition : trois sur `InvoiceForm.test.ts` (mock de `getProduct`, ajout d'imports lors du déplacement des aides, suppression de blocs) et l'insertion des six clés dans les quatre `messages.ftl` ; contenu relu au `git diff` et tests verts. Les mutations passent par un script (permis, § 7 de `docs/agents-orchestration.md`).

**Reste à l'orchestrateur** : gate complet (`gate-ci.sh`), E2E complet, revue de code, `epic/70` ; Q10 (choix 1 à 14) et DP17-bis toujours à confirmer par Guy ; notes de version de la fiche inchangées (vraies).

### File List

- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (six clés)
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.test.ts`
- `frontend/src/lib/features/invoices/invoice-lines.ts`, `invoice-lines.test.ts`
- `frontend/src/lib/features/products/products.api.ts`, `products.api.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 4366)
- `frontend/tests/e2e/invoice-dated-prices.spec.ts`, `frontend/tests/e2e/helpers/api-fixtures.ts` (`archiveProductViaApi`)
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `_bmad-output/implementation-artifacts/70-1b-3-bouton-prix-catalogue.md`, `sprint-status.yaml`

*Entrée de la validation P3 (historique, rangée ici par la fiche de validation) :*
- 2026-12-11 — validation P3, passe ciblée (Haiku, commit `c968e12c2` seul) : 0/0/0/3 ; rapport `kesh-gate-logs/e70/70-1b-3/validation-P3-ciblee.md`. Prémisses relues par l'orchestrateur (`InvoiceForm.svelte:1303` : `if (!unknownOutcome)` à la tête, devenant `if (!saisieGelee)` par la story). LOW-1 (deux « Q10-13 » distinctes : les choix de Q10 s'écrivent désormais « choix 13 », « choix 14 » ; l'entrée du Change Log de la P2 garde sa forme), LOW-2 (angle mort (ii) réécrit avec la mutation réelle ; N33 à N37 cités comme retirés), LOW-3 (`lineType` couverte par `estEligiblePrixCatalogue`) corrigés, LOW de texte vérifiés par grep, sans passe de plus. **Validation close** : P1 Opus 0/0/6/11, P2 Sonnet 0/0/1/9, P3 ciblée Haiku 0/0/0/3. À confirmer au développement : la mutation N50 rougit (5) en exécution réelle.
- 2026-12-11 — revue de code P1 (Opus) 0/0/1/5 remédiée ; passe suivante : ciblée, Sonnet. M1 : capture 07 reprise après stabilisation de l'opacité calculée du bouton « Enregistrer » (0.5, `disabled` vrai) : pas de défaut de code, la première prise était en cours de transition. L1 : test de la couleur du message dans (j'') ; mutations jouées, rouges (retrait de `messageCatalogueEchec = false;` à l'étape 1, retrait de `messageCatalogueEchec = true;`). L2 : l'E2E retient la lecture sur une promesse libérée après `axe`, assertion du `fieldset` gelé avant libération, `waitForTimeout(500)` remplacé par une attente de la valeur du champ date. L3 : `not.toHaveAttribute('disabled')`. L4 : `formulaireOccupe` (`$derived`) réemployé aux sites des l. 697, 720, 1247 et dans `prixCatalogueInactif`. L5 : exemple du manuel réécrit (`facturation.tex`, `langage-clair.py` : plus longue phrase 23 mots). Gates : `npm run check` 0 erreur, `lint-i18n-ownership` PASS, `build` vert, `test:unit` 427 fichiers / 7564 tests verts, `invoice-dated-prices.spec.ts` 3/3.
- 2026-12-11 — revue de code P2, passe ciblée (Sonnet, commit `4bea0edc0` seul) : 0/0/0/3 ; rapport `kesh-gate-logs/e70/70-1b-3/review-P2-ciblee.md`. LOW-1 (mutations de L1 absentes de `mutations.log`, journal hors dépôt) : le Dev Agent Record les décrit, jouées par l'agent ; le gate le confirmera. LOW-2 (pas de `finally` autour de `libererLecture()`) : accepté sans code — il ne joue que si `axe` échoue, le test est alors déjà rouge et la page se ferme avec sa route. LOW-3 (deux `waitForTimeout` aux l. 149 et 211 d'`invoice-dated-prices.spec.ts`) : antérieurs à la story (70-1b-2), hors périmètre. **Revue de code close** : P1 Opus 0/0/1/5, P2 ciblée Sonnet 0/0/0/3. Reste : gate complet et E2E complet sur le serveur d'exécution.
- 2026-12-11 — Gate complet sur le serveur d'exécution (run `20261211-081316`, tête `5a13217f1`) : gate-ci 7648 passés, 0 échoué ; frontend vert ; E2E 694 passés, 7 échoués (exactement les sept de la KF-029). **Story close.** Reste ouvert à Guy : Q10 (choix 1 à 14) et DP17-bis, recommandations appliquées, révisables par une story de suivi.
