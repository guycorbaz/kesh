# Story 70-1b-2 : la facture prend le prix à sa date — sélecteur d'articles et bouton « Prix du catalogue à cette date »

Status: drafted (à réaligner)

> **Validation suspendue après P6 (0/0/5/8) le 2026-12-03 : base périmée (fieldset de la 75-2, titres du chapitre
> réécrit de la 77-1a) ; réécriture sur `main` après la v0.23.1, puis nouvelle boucle.** Rapport P6 :
> `/home/gcorbaz/devel/kesh-gate-logs/701/70-1b-2-validation-P6.md`.


*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
Validations P1 et P2 faites ; réécrite le 2026-12-03 selon DP17, qui remplace l'avis automatique de DP6 par un bouton.
Validations P3 (0/1/3/5), P4 (0/0/4/8) et P5 (0/0/2/9) faites, remédiées ; lecture du bouton bloquante, DP17-bis,
par un `<fieldset disabled>` ; en attente d'une passe de contrôle.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**. Issues : **#1832**, au service de
**#223**. **Dépend de la 70-1a** (règle du prix à une date, routes), close et fusionnée dans
`epic/70-factures-recurrentes`. **Indépendante de la 70-1b-1** (la fiche de l'article) : les deux partagent le client
API des articles (T0). **Dépend aussi, pour son manuel, de l'Epic 77** (Q8, **sous réserve de l'arbitrage du Project
Lead**) : elle se développe **après** l'entrée de la 77-1a et de la 77-0.

## Story

En tant que comptable,
je veux que la ligne de facture reprise du catalogue prenne **le prix en vigueur à la date de la facture**, et
pouvoir, **d'un clic**, reprendre les prix du catalogue à une nouvelle date,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes, quatre locales ; seuls les catalogues `.ftl` changent), le domaine des factures du
frontend (`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`, `lib/features/invoices/invoice-lines.ts`),
et `frontend/src/lib/features/products` pour le seul client API (`products.api.ts`, `products.types.ts` : `priceDate`).
Borne de cinq respectée.

## Le code actuel (lu à `epic/70-factures-recurrentes` = `e23c3e9ad` — v0.23.0 et 70-1a)

*Les numéros de ligne sont ceux de cette base ; ils se relisent au développement (les désignations par titre ou par
nom de fonction font foi).*

- **Sélecteur d'articles** `frontend/src/lib/components/invoices/ProductPicker.svelte` (125 lignes) : `listProducts({
  search, includeArchived: false, limit: 50 })` (l. 48), sans date ; `onSelect(p)` rend l'article ; aucun texte
  traduit.
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` : `date` (l. 193, `todayLocal()`
  par défaut ; champ `invoice-date`, `bind:value={date}`, l. 966), `onProductSelect` (l. 526) recopie nom, prix
  (`unitPriceFieldValue`, l. 531), taux, compte dans une **ligne neuve** ; `removeLine` refusé pendant `submitting`,
  `conflictOpen` ou `reloading` (l. 551-552) ; la charge d'un prix part par `unitPricePayload` (l. 598, 607) ;
  `verrouille = submitting || conflictOpen || reloading` désactive ↑, ↓ et la poubelle (l. 1063) ; `onSubmit` ne
  garde que `submitting` ; `validateClient` déclare déjà un `const lecturePrix` local (l. 696 : le nom est donc
  **pris**, d'où `lectureCatalogue` pour l'état de cette fiche) ; `ContactPicker.svelte` n'a pas de prop `disabled`
  (`AccountAutocomplete.svelte` en a une) ; les boutons
  « Ligne libre », « Depuis catalogue » et « Commentaire » sont sous le tableau des lignes (l. 1270-1290) ;
  `reloadFromServer` (l. 871-890) écrit `date = fresh.date` et remplace `lines` par `ligneDepuisReponse`.
- **Lignes** `features/invoices/invoice-lines.ts` : `LigneFormulaire` (l. 31-43) sans champ d'article, avec `_uiKey`
  (jamais envoyé) ; `initLines`, `addFreeLine`, `addCommentLine`, `ligneDepuisReponse`.
- **Prix** `features/invoices/unit-price.ts` : `unitPriceFieldValue(raw)` (forme du champ pour un prix du serveur,
  « 1100.0000 » → `1100.00`) ; `unitPricePayload(saisie)` (charge envoyée : « 1'000 » → `1000`, `null` pour une saisie
  vide, ambiguë ou illisible).
- **Client API** : `frontend/src/lib/features/products/products.api.ts`, `products.types.ts` (`ProductResponse`,
  `ListProductsQuery` sans date). Le serveur (70-1a F8) accepte `priceDate` sur la liste et sur `GET
  /api/v1/products/{id}`, borné aux années 1000 à 9999, et rend la `priceDate` **demandée** dans la réponse (le jour
  de Zurich si absente).
- **Dates** : `estDateStockable` (`shared/utils/date-filtre.ts` l. 19-25 : format, année ≥ 1000, date réelle) ;
  `formatSwissDate`.
- **Tests Vitest** : le mock de `products.api` d'`InvoiceForm.test.ts` (l. 55-57) n'exporte que `listProducts` ;
  `pinClock()` (`shared/utils/pin-clock.test-helper.ts`) fige l'horloge à `2026-11-04T23:30:00Z`, soit le
  **2026-11-05 à Zurich** ; le `describe` « réordonner les lignes (Story 49-2) » exerce déjà les verrous `submitting`,
  conflit et rechargement (l. 1994-2106).
- **i18n** : `i18n-keys.test.ts` (`sitesTotal: 4114`, l. 1376) ; `lint-i18n-ownership.js` : les composants de
  `lib/components` n'ont pas de feature, donc des clés `invoice-…` y passent.
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Création d'une facture* (bouton *Depuis catalogue* ; « la ligne
  ne reste pas liée à lui »). **Avant l'Epic 77** (Q8). Sections désignées **par leur titre**.
- **E2E** : `frontend/tests/e2e/invoices.spec.ts`, `invoice-line-reorder.spec.ts` (créent des articles par l'API).

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend le prix **rendu pour cette date**. La liste du
  sélecteur affiche le prix **à cette date** et l'étiquette « prix au <date> » (date par `formatSwissDate`, texte par
  `i18nMsg`, clé `invoice-…`). La date n'est envoyée que si elle est **stockable** au sens d'`estDateStockable`,
  jamais par une expression réécrite à la main ; vide ou incomplète, le paramètre est **omis**, le serveur prend le
  jour de Zurich. **Source unique de l'étiquette** : elle lit **toujours** la `priceDate` **de la réponse** ; absente,
  pas d'étiquette ; jamais la date de la facture ni `todayLocal()`. Avant le premier prix d'un article, le serveur rend le premier prix (DP4) :
  l'écran recopie ce qu'il reçoit.
- **E2 — changer la date ne déclenche rien ; un bouton relit les prix au clic (DP17, qui remplace DP6).**
  - **Changer la date** (champ `invoice-date`) : aucune lecture, aucun message, aucune minuterie. Les lignes gardent
    leur prix. Aucun gestionnaire n'est attaché au champ date pour cette story, et aucun `$effect` sur `date`.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` gagne `_productId?: number` et
    `_pickedPrice?: string`, jamais envoyés au serveur (comme `_uiKey`) ; `onProductSelect` pose `_productId` et
    `_pickedPrice = unitPricePayload(<valeur écrite dans le champ>)` ; `addFreeLine`, `addCommentLine` et
    `ligneDepuisReponse` ne les posent pas. La ligne ne garde pas l'article côté serveur (70-1a F6, F8) : **les lignes
    déjà enregistrées d'un brouillon rouvert n'ont pas de lien** et ne sont jamais éligibles ; une ligne prise au
    catalogue **après** la réouverture a son lien. Limite **assumée et écrite au manuel** (DP11) ; la colonne
    `invoice_lines.product_id` est à étudier avec la 70-2.
  - **Ligne éligible** : ligne chiffrée, `_productId` et `_pickedPrice` posés, prix **non retapé** :
    `unitPricePayload(unitPrice)` n'est pas `null` et **égale** `_pickedPrice`. Les deux charges sont lisibles par
    `Big` par construction ; elles se comparent en `Big` (`eq`), si bien que « 1'000 » retapé sur « 1000.00 » n'est
    pas un prix retapé. Une saisie vide, ambiguë ou illisible rend la ligne inéligible, sans exception. **La
    description ne compte pas** : une ligne dont seule la description a changé reste éligible.
  - **Le bouton « Prix du catalogue à cette date »** se place avec les boutons d'ajout, sous le tableau des lignes.
    Il est **inactif** (`disabled`, visible) quand : une lecture est en cours ; `submitting`, `conflictOpen` ou
    `reloading` ; la date affichée n'est pas stockable (`estDateStockable`) ; aucune ligne n'est éligible.
  - **Au clic** : le gestionnaire revérifie ces conditions (il ne fait rien si l'une manque), puis :
    1. **efface le message du clic précédent**, lit **la date affichée à cet instant** (`date`), la mémorise
       (`dateDuClic`) et **bloque le formulaire** (`lectureCatalogue = true`, voir *Lecture bloquante* ci-dessous).
       Il n'y a ni jeton de clic, ni empreinte des lignes, ni comparaison de date à la réponse : rien ne peut
       changer pendant la lecture (DP17-bis) ;
    2. appelle `GET /api/v1/products/{id}?priceDate=<dateDuClic>` (`getProduct(id, dateDuClic)`) **une fois par
       article distinct** des lignes éligibles, toutes les lectures ensemble ;
    3. à la réponse (succès ou échec), `lectureCatalogue` repasse à faux (`finally`), le formulaire se réactive, puis
       `await tick()` et le **focus revient sur le bouton** (le bouton cliqué était inactif : sans cela le focus
       tombe sur `body` et l'utilisateur au clavier perd sa place), puis l'étape 4 ou 5 s'applique ;
    4. **tout ou rien** : si une seule lecture échoue, aucune ligne ne change et le message d'échec s'affiche ;
    5. sinon, **toutes les nouvelles valeurs se calculent d'abord**, dans le `try` (une exception de `Big` ou de
       `unitPriceFieldValue` va au message d'échec et ne laisse aucune ligne à moitié changée), **puis** s'écrivent :
       pour chaque ligne éligible dont le prix rendu **diffère** (en `Big`) de `_pickedPrice`, retrouvée par
       son `_uiKey` : `unitPrice = unitPriceFieldValue(<prix rendu>)` et `_pickedPrice =
       unitPricePayload(unitPrice)`. Rien d'autre ne change (ni description, ni quantité, ni taux, ni compte). Le
       message dit le nombre de lignes **dont le prix a changé** : « N lignes mises à jour au <date> » (`<date>` =
       `formatSwissDate(dateDuClic)`), ou « Aucune ligne à mettre à jour » si ce nombre est nul.
    - **Pluriel : deux clés plates, pas de sélecteur Fluent.** `i18nMsg` lit un dictionnaire que le serveur
      pré-résout **sans arguments** : un `select` y est figé sur sa branche `*[other]` (piège établi par
      `i18n.svelte.test.ts`, « un sélecteur Fluent arrive AMPUTÉ »). Deux clés : `invoice-…-updated-one` (« 1 ligne
      mise à jour au { $date } ») et `invoice-…-updated-other` (« { $count } lignes mises à jour au { $date } ») ; le
      code choisit la clé selon le nombre (1 ou autre).
    - **Défense en profondeur, sans mutation** : les revérifications du gestionnaire (conditions de l'état inactif)
      ne sont pas atteignables par l'interface, le bouton étant alors inactif ; de même la condition `lineType`.
    - **Un échec de lecture** ne change aucune ligne et affiche le message d'échec **dans la zone `role="status"`,
      jamais dans un toast** (« Annuler » reste actif pendant la lecture : un échec arrivant après la navigation
      s'écrit dans un composant démonté, sans effet, et ne doit pas faire surgir un toast sur une autre page) ; le
      formulaire se réactive dans tous les cas.
  - **Lecture bloquante (DP17-bis), par un `<fieldset disabled={lectureCatalogue}>`.** Un seul `<fieldset>` enveloppe
    **tout le contenu du `<form>`** : Contact, Échéance, Conditions de paiement, Projet, date, lignes (tous les
    champs, dont le prix), boutons d'ajout, bouton « Prix du catalogue à cette date » et « Enregistrer ». C'est le
    seul moyen de couvrir `ContactPicker` sans toucher un module de plus (il n'a pas de prop `disabled`). **« Annuler »
    reste actif** (une navigation, non une modification) : il est **hors du `fieldset`**, ou le test l'exclut. Le
    sélecteur d'article ne peut pas s'ouvrir (son bouton « Depuis catalogue » est dans le `fieldset`). **Les gardes de
    fonction s'étendent aussi** : `verrouille` (↑, ↓, poubelle) et les gardes de `removeLine` et `moveLine` gagnent
    `|| lectureCatalogue`, et `onSubmit` commence par `if (lectureCatalogue) return;` (l'envoi implicite par Entrée dans
    un champ ne dépend plus du seul bouton désactivé, comportement du navigateur). Le bouton a **en plus** sa propre
    expression `disabled` (états inactifs ci-dessus). Un indicateur « lecture des prix… » (texte neuf, `invoice-…`)
    s'affiche près du bouton. La lecture dure quelques centaines de millisecondes, bornées par le délai du client API
    (`REQUEST_TIMEOUT_MS`, `api-client.ts`) : voir *Charge des lectures*. Ni l'enregistrement, ni la modale de
    conflit, ni le rechargement, ni un changement de date ou de ligne ne peuvent donc survenir pendant elle ;
    **aucune réponse n'est jamais à écarter**. Il n'y a pas de raccourci à garder : Ctrl+S envoie `kesh:save`, que
    seul `JournalEntryForm` écoute.
  - **Message** : une zone `role="status"` près du bouton, présente avant tout clic (vide), comme la zone d'annonce de
    la 49-2. Un nouveau clic remplace le message ; `reloadFromServer` l'efface, sans condition.
  - **Identifiants de test** : `data-testid="invoice-catalog-prices-button"` (bouton),
    `data-testid="invoice-catalog-prices-status"` (zone `role="status"`),
    `data-testid="invoice-catalog-prices-reading"` (indicateur) et `data-testid="invoice-product-price-date"`
    (étiquette « prix au <date> » du sélecteur) ; sous la modale de conflit, la bibliothèque
    de dialogue masque le reste de la page, et une requête par rôle n'y trouve pas le bouton.
  - Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons, `invoices/[id]/edit/+page.svelte`
    l. 63) et l'avoir n'a pas de sélecteur d'articles : le bouton ne les concerne pas.

## Critères d'acceptation

1. **Client API** : `ProductResponse` gagne `priceDate` (la date **demandée**, 70-1a F8) ; `ListProductsQuery` et
   `getProduct` gagnent `priceDate?`. **La 70-1b-1 est seule propriétaire des tests du client API** (chaîne de requête,
   `priceDate` présent ou absent) : cette fiche n'écrit que ce qu'elle consomme (`listProducts` et `getProduct` avec
   `priceDate`, via les mocks de ses propres tests) et renvoie aux tests de la 70-1b-1. La garde « omis s'il est
   incomplet » appartient à l'**appelant**, non au client API, qui envoie ce qu'on lui donne. Partage avec la
   70-1b-1 : T0.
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
   test le demande.
   - (a) **changer la date ne déclenche rien** : après le changement (événements `input` et `change`) et le rendu,
     `getProductMock` n'a pas été appelé, **`listProductsMock` n'a pas été rappelé depuis son dernier état** (nombre
     d'appels relevé avant le changement), les deux lignes restent à `1000.00`, la zone de message est vide ;
     (a') **identifiants** : le bouton et la zone se retrouvent par `invoice-catalog-prices-button` et
     `invoice-catalog-prices-status` ;
   - (b) **clic** : `getProductMock` est appelé **une seule fois** (un article distinct), avec `(501, '2027-01-15')` ;
     les deux lignes passent à `1100.00` (forme du champ, depuis « 1100.0000 ») ; description, quantité, taux et compte
     inchangés ; message « 2 lignes mises à jour au 15.01.2027 », **avec un dictionnaire servi comme le serveur** : le
     test charge le dictionnaire par `loadI18nMessages`, `apiClient.get` **espionné** (`vi.spyOn`, non mocké au niveau
     du module : `isApiError`, du même module, sert au formulaire), avec les deux clés `-one` et `-other`
     pré-résolues **sans arguments** ; `_messages`, état du module, est **remis à vide** en `afterEach`
     (`loadI18nMessages` sur `{}`) pour ne pas fuir vers les tests suivants du fichier ; le test vérifie la forme
     plurielle. Puis date remise au 2026-12-20 et nouveau clic, sans retoucher les prix : les deux lignes reviennent
     à `1000.00` (preuve que `_pickedPrice` a suivi) ; (b') même dispositif, mais **une seule ligne A** (non le
     montage par défaut à deux lignes) → « 1 ligne mise à jour au 15.01.2027 » (et non « 1 lignes ») : le test est
     rouge si le code n'a qu'une clé ;
   - (c) une ligne A retapée à `1050` avant le clic n'est **pas** touchée, l'autre l'est ; message « 1 ligne mise à
     jour au 15.01.2027 » ;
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
     `toBeDisabled()` (sous un `fieldset`, l'attribut n'est pas porté par chaque contrôle : `toBeDisabled()` lit aussi
     le `fieldset`) et l'indicateur « lecture des prix… » est présent ; **le message d'un clic précédent**
     (« 2 lignes mises à jour… », obtenu avant) **a disparu** dès le clic suivant, pendant la lecture ;
     (j') **assertion générique** : **tous** les `input`, `select`, `textarea` et `button` du `<form>`, **sauf
     « Annuler »** (qui reste actif), sont `toBeDisabled()` ; l'ensemble est lu **au rendu**, non énuméré (il attrape
     un contrôle oublié, Contact, Échéance, Conditions et Projet compris) ; le test vérifie aussi que cet ensemble
     n'est pas vide et contient « Enregistrer », la date, le prix d'une ligne et les gestes de ligne ; le sélecteur
     d'article ne s'ouvre pas ; **gardes de fonction, par appel direct** : pendant la lecture, l'attribut `disabled`
     du `fieldset` et du bouton visé est retiré à la main (`removeAttribute`), puis (1) un clic sur la poubelle
     d'une ligne ne la retire pas (`removeLine`), (2) un clic sur ↓ ne la déplace pas (`moveLine`), (3) un
     évènement `submit` sur le `<form>` n'appelle pas `getInvoiceSettings` ni `createInvoice`/`updateInvoice`
     (`onSubmit`, Entrée dans un champ) ; (j'') **la réponse résolue**, tous ces contrôles sont de nouveau actifs,
     l'indicateur disparaît, le **focus est sur le bouton** (`document.activeElement`) et les lignes sont à
     `1100.00` ; **même chose quand la lecture échoue** (promesse rejetée) : contrôles réactivés, focus sur le
     bouton, lignes inchangées, message d'échec **dans la zone `role="status"`, aucun toast** (`notifyError` non
     appelé) ;
   - (k) dans un brouillon ouvert, une ligne A ajoutée depuis le catalogue, date changée, clic (message affiché) ;
     puis enregistrement : bouton inactif pendant `submitting` ; réponse 409 → bouton inactif pendant la modale de
     conflit ; « Recharger » avec une relecture différée → bouton inactif pendant le rechargement ; après la relecture,
     la zone de message est **vide** (harnais du `describe` de la 49-2) ; **« Annuler » pendant le rechargement**
     (`reloading` seul, la modale fermée, comme le test « AC5 (L10) » de la 49-2) → bouton **toujours inactif** (N26) ;
     le `fieldset` ne couvre pas ces trois états, d'où N24 à N26 ;
   - (l) **renvoyé à la revue du code d'intégration** (la 75-2 n'est pas dans la base de départ, T0) : si la 75-2 y
     est, le bouton est inactif quand l'issue de l'enregistrement est inconnue (`unknownOutcome`), comme les autres
     gestes de saisie qu'elle gèle. **Si la 75-2 est entrée dans `main` avant le développement** (revérifier au
     départ), (l) devient un test ordinaire de cette story : la garde `onProductSelect` de la 75-2 touche la même
     fonction que E2 (ajout de `_productId` et `_pickedPrice`), les deux ajouts se reprennent ensemble ; son
     `<fieldset disabled={unknownOutcome}>` et celui de cette fiche se **fondent en un seul** (`disabled={unknownOutcome
     || lectureCatalogue}`) ;
   - (m) **charge envoyée** : `ligneAEnvoyer` d'une ligne portant `_productId` et `_pickedPrice` rend un objet
     strictement égal à celui d'une ligne sans ces champs (égalité stricte) : ils ne partent jamais au serveur ;
4. **Une facture émise ne change jamais**, vu de l'écran, E2E. **Dates relatives au jour** J = `todayInZurich()`
   (`tests/e2e/helpers/api-fixtures.ts`), décalées par `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais
   `new Date()` : D = J+20 (date des factures), V = J+10 (date du prix ajouté après coup). V ≠ J, puisque le premier
   prix de l'article est daté du jour de sa création (`add_price` refuse une date déjà prise, 409), et V ≤ D. Le test
   crée l'exercice de l'année suivante s'il en a besoin (`createFiscalYearViaApi`).
   - Un article à 1000.00 créé par l'API ; une facture validée et un brouillon, datés de D, montés depuis cet article
     **avant** l'ajout du prix (lignes à 1000.00).
   - Un prix de 1200.00 ajouté à V **par l'API** (`POST …/prices`, indépendant de l'écran de la 70-1b-1 ; il exige la
     `version` de l'article, relue après chaque ajout).
   - **Non-vacuité** : avant de rouvrir les factures, le test asserte que `GET /products/{id}?priceDate=D` rend
     1200.00.
   - La facture validée et le brouillon rouverts montrent 1000.00.
   - **Observateur réseau** : `page.on('request')` relève toute requête dont l'URL contient `/api/v1/products` (sans
     barre finale : la liste, `…/products?search=…`, en fait partie), **posé après le chargement du brouillon**
     (réseau au repos, sans quoi les requêtes de chargement parasitent l'assertion). Dans
     le brouillon rouvert, la date passe à D+1 ; après une attente d'**une seconde** (seule elle compte :
     `waitForLoadState('networkidle')`, appelé sur un réseau déjà au repos, se résout aussitôt) puis le réseau au
     repos, aucune requête relevée, le bouton « Prix du catalogue à cette date » est inactif, la ligne reste à 1000.00.
   - **Témoin positif**, dans le même brouillon : une ligne ajoutée depuis le catalogue (1200.00, « prix au » D+1) ;
     le bouton devient actif ; **le relevé est vidé juste avant le clic** (la liste du sélecteur y a laissé ses
     requêtes) ; clic → l'observateur relève **une** requête dont l'URL est `/api/v1/products/<id>?priceDate=<D+1>`
     (filtre sur ce chemin), et la ligne enregistrée reste à 1000.00.
   - Aucun helper d'API pour créer un article ni ajouter un prix n'existe dans `api-fixtures.ts`
     (`createProductViaApi`, `addPriceViaApi` absents) : à écrire, dans ce fichier.
5. **E2E** `frontend/tests/e2e/invoice-dated-prices.spec.ts` (neuf) : parcours « préparer en décembre la facture de
   janvier », en dates relatives (mêmes helpers qu'AC-4) : article « Loyer, objet A » créé par l'API à 1000.00
   (premier prix daté de J), puis 1100.00 ajouté à V = J+30 (montants factices, **aucune donnée réelle**) ; D_tôt =
   J+10, D_tard = J+40 ; exercice suivant créé s'il le faut.
   - Une facture datée de D_tard, ligne prise au catalogue : 1100.00, étiquette « prix au <D_tard> ».
   - Une autre datée de D_tôt : 1000.00. Dans celle-ci, la date passe à D_tard : la ligne **reste** à 1000.00 ; clic
     sur « Prix du catalogue à cette date » : 1100.00 et le message « 1 ligne mise à jour au <D_tard> » (dictionnaire
     **réel** du serveur : second test qui tue N30).
   - **Article archivé** : une troisième facture, datée de D_tôt, ligne prise au catalogue (1000.00) ; l'article est
     ensuite **archivé par l'API**, **avant le clic** ; la date passe à D_tard, puis clic : le bouton relit quand même
     le prix de l'article archivé (`GET /products/{id}?priceDate=…` ne filtre pas sur `active`), la ligne passe à
     1100.00, aucun message d'échec.
   Helpers d'API de l'AC-4, partagés, plus `archiveProductViaApi` (à écrire dans `api-fixtures.ts`).
6. **Textes** : chaque texte neuf a sa clé dans les **quatre** catalogues : étiquette du sélecteur, libellé du bouton,
   messages « 1 ligne mise à jour au <date> » (`-one`) et « N lignes mises à jour au <date> » (`-other`) : **deux
   clés plates, sans sélecteur Fluent** (le dictionnaire servi arrive sans arguments, E2), « Aucune ligne à mettre à
   jour », échec, et « lecture des prix… » ; par `i18nMsg`. **Clés nommées** (sept, dans chacun des quatre
   catalogues) : `invoice-product-price-date` (étiquette du sélecteur) et, pour le bouton,
   `invoice-catalog-prices-button` (libellé), `invoice-catalog-prices-updated-one`,
   `invoice-catalog-prices-updated-other`, `invoice-catalog-prices-none`, `invoice-catalog-prices-failed`,
   `invoice-catalog-prices-reading` ; les `data-testid` d'E2 reprennent les mêmes noms. `npm run lint-i18n-ownership` vert ; `sitesGabarit`,
   `sitesNonResolus` et `sitesTotal` (4114 à `e23c3e9ad`) **recomptés depuis la source** après les ajouts, puis à la
   fusion de la branche de release. Dates affichées par `formatSwissDate` (`local-date-guard.test.ts`).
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
   - N23 le `fieldset` perd `disabled={lectureCatalogue}` → AC-3 (j') (assertion générique : un contrôle au moins
     reste actif). **Une seule mutation pour le `fieldset`** : retirer `lectureCatalogue` de l'expression `disabled`
     d'un contrôle pris isolément (le bouton, « Enregistrer », la date, le prix, un geste, le sélecteur) ne change
     rien tant que le `fieldset` le couvre : ces mutations seraient équivalentes et ne sont pas écrites ;
   - N24 `submitting` retiré de l'état inactif → AC-3 (k) ; N25 `conflictOpen` retiré → AC-3 (k) ; N26 `reloading`
     retiré → AC-3 (k) (« Annuler » pendant le rechargement : `reloading` seul) ;
   - N27 `reloadFromServer` n'efface pas le message → AC-3 (k) (le message d'un clic préalable reste après
     « Recharger ») ;
   - N30 une seule clé de message (pluriel par sélecteur, ou clé unique) → AC-3 (b') (dictionnaire servi sans
     arguments : « 1 lignes ») **et** AC-5 (dictionnaire réel : « 1 ligne mise à jour ») ;
   - N31 `ligneAEnvoyer` reprend la ligne par spread (`_productId` et `_pickedPrice` partent au serveur) → AC-3 (m) ;
   - **Gardes de fonction (DP17-bis)**, chacune → AC-3 (j') (appel direct, le `fieldset` ne les couvre pas alors) :
     N40 `lectureCatalogue` retiré de la garde de `removeLine` ; N41 retiré de la garde de `moveLine` ; N42 la
     garde `if (lectureCatalogue) return;` de `onSubmit` retirée ;
   - N38 `lectureCatalogue` non remis à faux après la réponse → AC-3 (j'') ; N39 non remis à faux après un échec de
     lecture (`finally` remplacé par le seul chemin de succès) → AC-3 (j'') ;
   - N43 le message du clic précédent n'est pas effacé à l'étape 1 → AC-3 (j) ; N44 le focus ne revient pas sur le
     bouton → AC-3 (j'') ; N45 l'échec de lecture passe par un toast (`notifyError`) au lieu de la zone
     `role="status"` → AC-3 (j'').
   - *Numéros retirés, non réutilisés* : N21, N22, N28, N29 et N32 portaient sur la comparaison de date, l'empreinte
     et les états de rejet, que DP17-bis supprime ; **N33 à N37** (un contrôle laissé actif, un par contrôle),
     équivalentes sous le `fieldset`, remplacées par N23.
   *Défense en profondeur, sans mutation* : la condition `lineType` (lignes libres et de commentaire), structurelle
   (`_productId` n'est posé que par `onProductSelect`, `deplacerLigne` conserve les objets, aucune affectation de
   `lineType` n'existe dans le formulaire ; AC-3 (e) la garde comme témoin) ; **les revérifications du gestionnaire**
   au clic, inatteignables par l'interface puisque le bouton est alors inactif (N8, N14, N24 à N26). *Défense en
profondeur, sans mutation aussi* : la garde de `onProductSelect` sous lecture (le dialogue du sélecteur est hors du
`<form>` et ne s'ouvre que par un bouton que le `fieldset` désactive : aucune cible distincte).
9. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
   Record et au prompt de la revue de code) : sélecteur d'articles montrant « prix au <date> » ; ligne de facture
   reprise au prix de la date ; bouton actif et bouton inactif (date incomplète, brouillon rouvert) ; message après
   une mise à jour au pluriel et au singulier (« 1 ligne mise à jour ») ; message « Aucune ligne à mettre à jour » ;
   message d'échec ; formulaire inactif avec l'indicateur « lecture des prix… » (lecture ralentie pour la capture). *Sous réserve de l'arbitrage de Q8* :
   les captures du **manuel** ne se font plus à la main (D11 de l'Epic 77) ; `facture-nouvelle.png` n'existe pas dans
   `docs/manual/fr/screenshots/`. Elle passe par le mécanisme de la 77-1b une fois livré ; d'ici là, le manuel garde
   sa ligne sous `% TODO capture`.
10. **Manuel FR** — *sous réserve de l'arbitrage de Q8* : écrit **après** l'entrée de la 77-1a et de la 77-0, **dans
    le chapitre réécrit**, au style du guide de rédaction de l'Epic 77, section *Création d'une facture*, désignée
    par son titre. **Forme** (D17 de l'Epic 77) : phrases de **25 mots au plus** ; **aucune mention de version, de
    numéro d'issue ni de décision** dans le corps. **Règles visibles à écrire** (règle du Project Lead du
    2026-12-01) :
    - le prix repris à la **date de la facture** au choix de l'article ; l'étiquette « prix au <date> » du
      sélecteur ; une date vide ou incomplète donne le prix du jour (Zurich) ; avant le premier prix d'un article, le
      premier prix ;
    - changer ensuite la date ne change aucun prix ;
    - le bouton « Prix du catalogue à cette date » relit les prix **à la date affichée au moment du clic** ;
    - les lignes concernées : celles prises au catalogue pendant la saisie et dont le prix n'a pas été retapé ; une
      ligne au prix retapé n'est pas touchée ; le même montant écrit autrement (« 1'000 ») ne compte pas comme
      retapé ; **la description ne compte pas** ;
    - seul le prix change, jamais la description, la quantité, le taux ni le compte ;
    - le message dit combien de lignes ont changé, ou qu'aucune n'était à mettre à jour ;
    - le bouton est inactif quand la date est vide ou incomplète, quand aucune ligne n'est concernée, et pendant une
      lecture, un enregistrement, un conflit ou un rechargement ;
    - l'article repris peut être archivé depuis : le bouton relit son prix quand même (règle testée en AC-5) ;
    - **tout ou rien** : si la lecture échoue pour un article, aucune ligne ne change, et un message le dit ;
    - pendant la lecture des prix, la facture ne se modifie pas : le formulaire entier est inactif (contact,
      échéance, conditions, projet, date, lignes, enregistrement), sauf « Annuler », puis se réactive à la réponse,
      réussie ou non ;
    - une ligne dont le prix est retapé puis remis à la valeur d'origine redevient concernée ;
    - les lignes déjà enregistrées d'un brouillon rouvert, ou rechargées après un conflit, ne sont pas concernées :
      elles se corrigent à la main, ou en reprenant l'article au catalogue ; une ligne prise au catalogue après la
      réouverture l'est ;
    - une facture émise, comme un brouillon, garde ses prix.
    **Forme de la 77-1a** (chapitre réécrit) : les règles s'écrivent dans la forme du chapitre réécrit, avec ses
    marqueurs `% Rnnn` ; si une garde de l'Epic 77 l'impose, elles s'inscrivent à l'inventaire des règles
    (`77-1a-inventaire-regles.md`). **Texte périmé corrigé dans la même passe** (même section, PDF aplati compris :
    `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la phrase de la copie unique de l'article dans la ligne (dans le
    chapitre réécrit : « La copie a lieu une fois : la ligne ne reste pas liée à l'article », marqueur R047), à nuancer
    pour le bouton ; elle reste vraie pour la description, le taux et le compte. Captures : AC-9. PDF non commités.
    **Seul le manuel FR** (DP9).
11. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p
    kesh-i18n`, gate complet au push), **E2E complet** en local avant tout push de code et au dernier commit de code.

## Tâches / sous-tâches

- [ ] **T0 — reprise.** La 70-1a est fusionnée dans l'epic. **Base de départ** : la branche de l'epic telle qu'elle
      est (v0.23.0 et 70-1a), non `main` après l'Epic 73 ni la story 75-2. **Partage avec la 70-1b-1** : les deux
      étendent `products.types.ts` et `products.api.ts` (`ProductResponse.priceDate`, `getProduct(id, priceDate?)`) ;
      la première fusionnée dans l'epic écrit ces ajouts, la seconde les reprend après avoir repris l'epic (DRY), sans
      les réécrire ; **les tests du client API appartiennent à la seule 70-1b-1** (AC-1). Les deux touchent aussi les
      quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`, chacune dans son bloc, recompté après la fusion) et le
      même chapitre du manuel. **Epic 77 (Q8, sous réserve de l'arbitrage)** : la story se développe après l'entrée
      de la 77-1a et de la 77-0 ; captures et manuel suivent AC-9 et AC-10. Recouvrements relevés :
      - **Epic 77** : 77-1a réécrit `\section{Facturation QR Bill}` (dont *Création d'une facture* et le paragraphe
        des lignes) ; 77-1b génère les captures du manuel (`facture-nouvelle.png`) ; 77-0 découpe le manuel ;
      - **Epic 78, story 78-5** : touche les quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`) et
        `user-manual.tex` ;
      - **Epic 74, story 74-4 (#1852, Beat)** : pose une bulle « partout où un compte s'affiche », dont les lignes
        d'`InvoiceForm` ; aucune branche visible sur `origin` au découpage ;
      - `origin/epic/71-corrections-0204` modifie `InvoiceForm.svelte` (+28/−5 : bandeau vers l. 189,
        `clientErrorShown`/`showClientError` et son `$effect` vers l. 724-745, `onSubmit`, libellé Contact
        `id="invoice-contact"` vers l. 952, à dix lignes du champ date), `InvoiceForm.test.ts` (+82 en fin de
        fichier), `invoices.spec.ts` et `invoice-line-reorder.spec.ts` ; ni `date`, ni `onProductSelect`, ni l'ajout
        de ligne, ni le chargement d'un brouillon ;
      - `origin/story/75-2-facture-reponse-perdue` (tête `7cad1b23e` au relevé) modifie `InvoiceForm.svelte` (+134 :
        `unknownOutcome`, `<fieldset disabled={unknownOutcome}>` autour des champs, date comprise, gardes dans
        `onProductSelect` et le bouton « Depuis catalogue », `catch` borné autour de `createInvoice`) : le bouton
        « Prix du catalogue à cette date » se place dans le `fieldset` ou y est gardé explicitement (AC-3 (l), à la
        revue du code d'intégration) ;
      - `origin/epic/73-corrections-suite` et les stories 75-3 et 75-4 touchent `user-manual.tex` hors de la section
        de la facture ;
      - tests neufs dans des `describe` à part, en fin de fichier.
- [ ] T1 — test rouge (AC-7).
- [ ] T2 — client API et mocks (AC-1).
- [ ] T3 — sélecteur et formulaire de facture (AC-2).
- [ ] T4 — bouton « Prix du catalogue à cette date » (AC-3).
- [ ] T5 — textes et catalogues (AC-6).
- [ ] T6 — E2E (AC-4, AC-5) ; mutations (AC-8).
- [ ] T7 — recette visuelle (AC-9) ; manuel (AC-10) ; notes de version. **Contrôle de forme avant la revue** :
      les **motifs interdits** sur le `.tex` neuf ou retouché **et** sur le PDF aplati ; la **longueur des
      phrases sur le `.tex`** de la section (une phrase par ligne, ou coupe sur `[.!?]`), car sur le PDF aplati
      le titre se colle à la première phrase (aucun `[.!?]` après lui), la table des matières contient aussi le
      titre, et l'extraction par `sed -n` entre deux titres est fragile :
      - `grep -nE '#[0-9]{3,}|\b[Vv]ersion|DP[0-9]|[Dd]écision|\bv?[0-9]+\.[0-9]+(\.[0-9]+)?\b|\bD[0-9]+\b|\b[Ee]pic\b|\b[Ss]tory\b'`
        vide sur le texte neuf ou retouché (`\b` écarte « conversion » ; le motif des nombres pointés attrape
        « v0.24.0 » et « 0.24 », mais aussi un montant d'exemple « 1100.00 » : les résultats se lisent un à un) ;
      - phrases de plus de 25 mots, coupées **sur `[.!?]` seulement** (un `:` ou un `;` ne finit pas une phrase),
        sortie vide exigée, appliquée au **texte `.tex` de la seule section *Création d'une facture*** (extrait
        du fichier de son chapitre entre `\subsection{Création d'une facture}` et la sous-section suivante, ou
        la phrase par ligne de la 77-1a), les commandes LaTeX ôtées à la lecture ; le PDF aplati ne sert qu'au
        contrôle des motifs interdits, et à y repérer le texte périmé de l'AC-10.
- [ ] T8 — gates (AC-11).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal ; si la 70-1b-1 se développe en même temps, des ressources
distinctes des siennes (port, bases `kesh_<clé>`) : par exemple **port 3702**, bases **`kesh_702`** et
**`kesh_e2e_702`**. Montage Playwright : `docs/testing.md` § *Prérequis Playwright local*
(`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Charge des lectures

Le bouton lance jusqu'à 200 lectures simultanées (`MAX_LINES`, 200 articles distincts) ; l'API n'a pas de limiteur
de débit, aucun défaut à ce jour. Le formulaire restant **bloqué** pendant la lecture (DP17-bis), il l'est jusqu'à
la dernière réponse ou, au plus, jusqu'au délai du client API (`REQUEST_TIMEOUT_MS`, `api-client.ts`) ; « Annuler »
reste le recours de l'utilisateur.

### Hors périmètre

- La fiche de l'article (type, section Prix, droits, concurrence) : 70-1b-1.
- Le contrat récurrent et la date de **période** (70-2, 70-3 : la période facturée, non la date de la facture, y fixe
  le prix) ; le prix propre au contrat (D7).
- Le lien persistant d'une ligne de facture à son article (colonne `invoice_lines.product_id`), qui rendrait éligibles
  les lignes d'un brouillon rouvert : à étudier avec la 70-2 (DP11).
- Un choix ligne par ligne au bouton, et toute relecture déclenchée par la date (DP17).
- Les manuels DE, IT, EN (DP9).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1b-prix-dates-ecrans.md] (fiche mère, découpée)
- [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: frontend/src/lib/features/invoices/unit-price.ts]
- [Source: docs/manual/fr/user-manual.tex#Création d'une facture]

## Questions au Project Lead

- **Q8 — recouvrement avec l'Epic 77, ordre de développement, à arbitrer (ouverte).** La 77-1a (statut `review`)
  réécrit tout `\section{Facturation QR Bill}`, dont la section *Création d'une facture* que modifie AC-10 ; D11
  (2026-12-02) veut des captures du manuel **générées, jamais faites à la main** (la 77-1b les génère) ; D17 retire
  des manuels les numéros d'issue et les mentions de version ; la 77-0 découpera le manuel en un fichier par
  chapitre. **Recommandation de l'orchestrateur** (la fiche est écrite ainsi, **sous réserve de l'arbitrage**) :
  - la story se développe **après** l'entrée de la 77-1a et de la 77-0 ;
  - son texte s'écrit dans le chapitre réécrit, au style du guide de rédaction (25 mots au plus, ni version ni
    issue), section désignée par son titre ;
  - ses captures de recette restent dans `kesh-gate-logs/` ; celles du manuel passent par la 77-1b, ou restent en
    `% TODO capture`.
  Alternative : développer sur la forme actuelle du manuel et laisser l'Epic 77 reprendre sa section (coût : un second
  passage de réécriture ; captures à la main interdites par D11).

- **Q9 — sans objet depuis DP17 (2026-12-03).** Elle portait sur les choix de la fiche autour de l'avis de DP6. Il en
  reste deux règles, désormais écrites : « une ligne au prix retapé n'est pas touchée » (DP17) et « la description ne
  compte pas » (règle de la fiche, écrite au manuel, AC-10).

- **Q10 — décisions de produit que la fiche a tranchées seule, à confirmer (ouverte, sans bloquer le travail).**
  Dix choix, **sous réserve** de l'avis du Project Lead. **Recommandation de l'orchestrateur : les garder**, tous
  conformes à « rien ne change sans geste » :
  1. « 1'000 » retapé sur « 1000.00 » **ne compte pas comme retapé** (comparaison en `Big`) ;
  2. le message compte les lignes **dont le prix a changé**, non les lignes éligibles ;
  3. la **description ne compte pas** dans l'éligibilité : une ligne dont seule la description a changé est mise à
     jour ;
  4. **la lecture est bloquante** (DP17-bis) : pendant elle, le formulaire entier est inactif et le bouton aussi ;
  5. **le bouton relit le prix d'un article archivé depuis la prise au catalogue**, comme le fait le serveur (il ne
     filtre pas sur `active`) ; l'alternative serait d'écarter cet article ou de le signaler à l'écran ;
  6. **le bouton est toujours visible**, inactif quand rien n'est éligible, au lieu d'apparaître au besoin ;
  7. **seul le prix est relu** : ni le taux de TVA ni le compte de l'article ne suivent (E2, AC-10) ;
  8. **« Annuler » reste actif** pendant la lecture (une navigation, non une modification) ;
  9. **le blocage couvre tout le formulaire**, Contact, Échéance, Conditions de paiement et Projet compris
     (`<fieldset disabled>`), non les seules lignes et la date ;
  10. **une ligne retapée puis remise à la valeur d'origine redevient éligible** (conséquence de la comparaison en
      `Big`) ; écrit au manuel.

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
