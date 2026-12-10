# Story 70-1b-1 : la fiche d'un article — type, prix datés, droits

Status: done

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**, **D6**, **D8**, **DP18** à **DP23**.
Issues : **#1832**, au service de **#223** ; **#881** et **#1371** retenues (DP10). **Dépend de la 70-1a** (migration,
règle du prix à une date, routes) **et de la 70-1c** (droits sur les prix), closes et fusionnées dans
`epic/70-factures-recurrentes`. **Indépendante de la 70-1b-2** (la facture) : les deux partagent le client API des
articles (T0). Q8 de l'ancienne fiche est **levée** : la 77-0 (un fichier par chapitre) et la 77-1a sont dans `main`
depuis la v0.25.0 ; le manuel s'écrit dans `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`.

## Ce que cette réécriture change (2026-12-10)

La fiche du 2026-12-03 décrivait **un seul dialogue** qui portait la fiche, le champ prix, la section Prix, un recalage
avant chaque enregistrement (DP17) et un jeton à trois états. Le Project Lead a décidé le 2026-12-03 de **séparer** les
gestes ; la fiche est réécrite sur le code de `main` v0.26.0 (Epics 89 et 98 compris). Le détail est au Change Log.

## Story

En tant que comptable,
je veux voir et tenir sur la fiche d'un article son **type** et ses **prix datés**,
afin d'annoncer en décembre le loyer de janvier sans toucher aux prix déjà en vigueur.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes, quatre locales ; seuls les catalogues `.ftl` changent), `frontend/src/lib/features/products`
avec `routes/(app)/products` (le domaine des articles), et, pour le seul texte « 32 tables » (AC-13), `routes/(app)/export`.
Hors production : un test de `kesh-api` (garde de l'AC-13, sans code de production) et quatre fichiers de test partagés
(`i18n-keys.test.ts`, `gabarit-inventory.test.ts`, `pastilles-inventory.test.ts`, `vocabulaire-analytique.test.ts`). Le serveur
(`kesh-api`, `kesh-db`) **ne change pas** (décision de l'orchestrateur du 2026-12-10, Q1). Les composants du socle (Epic 98 :
`PageHeader`, `StatusBadge`, `Amount`) sont **employés, non modifiés** : `components/ui` ne change pas. Borne de cinq
respectée. La réécriture **retire** du périmètre le recalage, le jeton à trois états et la fusion : la story est plus
petite que celle du 2026-12-03 ; **aucun signal de splitting**.

## Le code actuel (lu à `3c74e1dd0` = `epic/70-factures-recurrentes` après la reprise de `main` v0.26.0)

*Les numéros de ligne sont ceux de cette base ; ils se relisent au développement (les désignations par nom font foi).*

- **Écran du catalogue** `frontend/src/routes/(app)/products/+page.svelte` (951 lignes, fortement remanié par la 89-7 et la
  89-8) :
  - `<h1>` écrit à la main (l. 589-591) ; bouton « Nouveau produit » (l. 592) ; tableau Nom, Description, Prix, TVA,
    Actions (l. 630-661), `colspan="5"` des lignes de chargement et vide (l. 664, 667) ; prix par `formatPrice` (l. 679) ;
    la marque « Taux désactivé » (l. 682-689, `data-testid="product-list-vat-disabled-badge"`) est un `<span>` aux classes
    `bg-amber-100 text-amber-900` ; « Modifier » et « Archiver » ne sont offerts qu'aux articles actifs (`{#if p.active}`,
    l. 692) ; la page **ne lit aucun rôle** (`authState` absent) ;
  - `openCreate` (l. 293-308), **`openEdit(p)` (l. 310-332)** : remplit le formulaire **de l'élément de `products`**,
    chargé une seule fois avec la liste ; remet le prix à deux décimales par `fixed.replace(/(\.\d{2})0+$/, '$1')`
    (l. 317-322, **#881**) ; **ne remplace plus** le taux par `vatOptions[0]` (89-7, l. 323-326) ;
  - **règles de la 89-7 (#1854, P1), à garder avec leurs tests** : `notAnActiveRate` (l. 336), `vatRateDisabled` (l. 345),
    l'effet qui **vide** le champ tant qu'il porte le taux désactivé (l. 352-354), `showVatNotice` (l. 357),
    `vatChoiceMissing` (l. 360), la marque de la liste `rowVatRateDisabled` (l. 365), le sélecteur sans option
    « (désactivé) » et son invite « Choisir un taux » (l. 806-819), l'avis nommant l'ancien taux (l. 820-831) ; le `PUT`
    n'est refusé au serveur que pour un taux désactivé ;
  - **règle de la 89-8 (#1938)** : `accountsLoaded` (l. 112) ; rien ne s'enregistre tant que le plan comptable n'est pas
    chargé, Entrée comprise (l. 442, 893) ; **règle de la 48-15** : nom sans `maxlength`, refusé au-delà de 255 caractères
    comptés par points de code (l. 395-402) ; **règle de la 48-10** : prix lu comme un montant d'écriture, refus **sous le
    champ** (`priceMessageFor`, l. 373-386 ; champ `#form-price`, l. 775-801 ; `onPriceInput`, l. 434-437) ;
  - `submitForm` (l. 439-525) : charge `{ name, description, unitPrice, vatRate, defaultRevenueAccountId }`, le compte
    **toujours envoyé** (l. 483-486) ; `PUT` avec `version: editing.version` (l. 490) ; sur 409
    `OPTIMISTIC_LOCK_CONFLICT`, le formulaire se ferme, la saisie est perdue et le dialogue « Conflit de version » s'ouvre
    (l. 502-507, **#1371**) ; chaque refus est affiché au pied **et** par `notifyError` (l. 513, 516, 520) ;
  - `confirmArchive` (l. 533-563) et le dialogue « Conflit de version » (l. 930-951) : **hors périmètre**, inchangés ;
  - dialogue de création et de modification (l. 736-903) : Nom, Description (`maxlength={1000}`), Prix, Taux TVA, Compte
    de produit, pied d'erreur, boutons ; pagination écrite à la main (l. 719-732, #1525).
- **Client API et types** : `frontend/src/lib/features/products/products.api.ts` (`listProducts`, `getProduct(id)`,
  `createProduct`, `updateProduct`, `archiveProduct`) et `products.types.ts` (`ProductResponse` sans `productType` ni
  `priceDate` ; `CreateProductRequest` l. 38, `UpdateProductRequest` l. 56, sans type) ; `product-helpers.ts`
  (`formatPrice` l. 30 : **deux décimales** par `formatAmountOr(d, d ?? '')`, repli **brut** pour une valeur illisible, doc-comment
  l. 21-28 ; `classifyPriceInput`, `normalizePriceInput`) et son test `product-helpers.test.ts` (l. 33 :
  `formatPrice('not-a-number')` rend `'not-a-number'`).
- **Serveur (70-1a, 70-1c)** — contrats que l'écran suit, relus au code :
  - `GET /api/v1/products/{id}[?priceDate=]` rend `ProductResponse` avec **`productType`, `priceDate`** (la date lue, le jour
    de Zurich par défaut) et `unitPrice` = le prix en vigueur à cette date ; il rend aussi un article archivé (200) ;
    **la liste** rend les mêmes champs (`routes/products.rs` l. 184-210) ;
  - `GET …/{id}/prices` → `[{ id, validFrom, unitPrice }]`, **par date croissante**, ouvert à tout rôle ;
    `GET /api/v1/product-types` → `[{ code, proposedVatRate }]` (six codes, `ProductType::ALL` ; **`proposedVatRate` est
    nullable** : `Some(0)` pour `Rent`, `None` pour les autres, `routes/products.rs` l. 121, `kesh-core/src/products.rs`
    l. 75-82) ;
  - `POST …/{id}/prices` `{ validFrom, unitPrice, version }` → 201 avec l'article ; `DELETE …/{id}/prices/{priceId}?version=`
    → 200 avec l'article, **réservé à l'administrateur connecté** (`admin_routes`, `lib.rs` l. 606) ;
  - **`PUT /products/{id}` exige `unitPrice`** (`UpdateProductRequest.unit_price`, non facultatif) ; `productType` y est
    facultatif (absent = inchangé, un code inconnu refusé 400 `PRODUCT_TYPE_UNKNOWN`) ; `products::update`
    (`repositories/products.rs` l. 605) n'écrit une entrée du jour que si `unitPrice` diffère du prix en vigueur
    (l. 728) ; **s'il diffère** et qu'une entrée du jour existe, un comptable reçoit 403 `PRODUCT_PRICE_TODAY_LOCKED`,
    **rien n'est écrit** (l. 691-698), sauf le jour de la création de l'article ; l'administrateur remplace l'entrée du jour
    **sans signe** ;
  - `add_price` (l. 913) : date **passée** par un non-administrateur → 403 `PRODUCT_PRICE_PAST_FORBIDDEN` (l. 932) ; date
    déjà portée → 409 `PRODUCT_PRICE_DATE_TAKEN` ; ordre des contrôles (70-1c, F5) : forme, 404, archivé
    (`ILLEGAL_STATE_TRANSITION`), `version` périmée (`OPTIMISTIC_LOCK_CONFLICT`), puis le droit, puis l'effet ;
    `remove_price` (l. 975) : dernière entrée → 409 `PRODUCT_PRICE_LAST_ENTRY` ; les messages des quatre codes existent au
    catalogue (`error-product-price-*`, `fr-CH` l. 625-628) ;
  - un 422 sur une date (`dates_recues.rs`) est rendu en texte : `parseErrorResponse` (`api-client.ts` l. 303) en fait
    `UNKNOWN_ERROR`.
- **Le socle de l'interface (Epic 98, dans `main` ; `ui/table` aussi, `frontend/src/lib/components/ui/table/`)** : `ui/page-header` (`PageHeader`, `title`, emplacement `actions`) ;
  `ui/status-badge` (`StatusBadge`, `tone` ∈ `neutral|info|success|warning|danger`, `label`, attributs `data-*` admis) ;
  `ui/amount` (`Amount`, reçoit un texte **déjà formaté**) ; jetons de couleur d'`app.css` (`--color-badge-*`,
  `--color-destructive`, `--color-text-muted`) ; `formatSwissAmount` (`shared/utils/amount-format.ts` l. 25) ;
  `formatExactAmount` (`features/invoices/invoice-helpers.ts` l. 95 : deux décimales, quatre si le montant porte une
  fraction de centime). **`gabarit-inventory.test.ts`** inscrit la page des articles à `H1_A_LA_MAIN` (l. 76) et à
  `PAGINATION_A_LA_MAIN` (l. 103, #1525) : « les tables ne font que raccourcir ». **`pastilles-inventory.test.ts`**
  (`components/ui/status-badge/`, l. 45) inscrit `'routes/(app)/products/+page.svelte': 1` (état : taux désactivé, « à
  corriger ») : la table ne fait que raccourcir aussi.
- **Lecture des montants et des dates** : `classifyPriceInput` et `normalizePriceInput` (déjà employés par la page) ;
  `estDateStockable` (`shared/utils/date-filtre.ts` l. 19 : format, année ≥ 1000, date réelle) ; `formatSwissDate`
  (`shared/utils/swiss-date.ts` l. 69). **Droits** : patron `authState.currentUser?.role` (`OpenItemsScreen.svelte`
  l. 108 ; `routes/(app)/+layout.svelte` l. 80).
- **Tests Vitest** : `products-page.test.ts` (813 lignes ; mock de `products.api` l. 49 : `listProducts`, `createProduct`,
  `updateProduct`, `archiveProduct` seulement). **Ceux qui changent de sens** : tout ce qui saisit ou rouvre le **prix
  d'un article existant** dans `#form-price` — `modification : « 1,250 » …` (l. 318), `rouvert au prix … (M3)`
  (l. 385-397), `prix effacé à l'édition` (l. 399), les cas d'`ouvrirEdition` du bloc « prix ambigu » (l. 238-478) :
  le champ n'existe plus en modification ; la lecture du prix se **teste désormais sur la création et sur le champ du
  montant de la section Prix**. Les tests de la 89-7 (l. 524-730), de la 89-8 (l. 732-813), de la 48-15 et de la 36-1 **ne
  changent pas de sens** : ils ouvrent la fiche par « Modifier », qui relit maintenant l'article (le mock gagne
  `getProduct`).
- **E2E** : `tests/e2e/products.spec.ts` (création au champ `#form-price`, l. 49-173 ; « Modifier » sans toucher au prix,
  l. 247 et 271), `product-revenue-account.spec.ts` (`fillProductForm` remplit `#form-price`, **à la création**, l. 129),
  `products-vat-disabled.spec.ts` (ouvre « Modifier » l. 78 ; axe sur le dialogue), `montants-ambigus.spec.ts` (bloc
  « article, prix », l. 470-540 : création, puis **réouverture d'un prix `1.2340` en modification**, qui devient sans
  objet), `account-field-load-failure.spec.ts` (création). Sélecteurs : par `id` ou `data-testid`, **jamais par un
  libellé traduit** (garde `e2e-selecteurs-traduits`, KF-043).
- **i18n** : `i18n-keys.test.ts` (`frontend/src/lib/shared/`) : `sitesTotal: 4314` (l. 1490), `sitesGabarit: 12`
  (l. 1499), `MOTIFS_DYNAMIQUES` (l. 1531, **10 préfixes**) et son doc-comment « Les 10 préfixes dynamiques » (l. 1505),
  `CARDINALITES` (l. 1617), `SITES_GABARIT_ATTENDUS` (l. 1708, 12 sites) et son doc-comment « Les 12 sites de gabarit »
  (l. 1699), le titre « les 10 préfixes dynamiques … leurs 12 sites » (l. 1921) ; `frontend/scripts/lint-i18n-ownership.js`
  (`keyBelongsToFeature`, l. 187) : dans `features/products/`, **toute clé doit commencer par `products-`** ; les clés
  `product-…` ne se résolvent que dans la page (`routes/`). Les six `product-type-<code>` et les quatre `error-product-price-*`
  existent déjà (`fr-CH` l. 618-628).
- **Page d'export** : le texte dit « 31 tables » dans les quatre catalogues (`export-global-content-includes` : `fr-CH`
  l. 2795, `it-CH`, `de-CH` et `en-CH` l. 2700) et dans le **repli** de `routes/(app)/export/+page.svelte` (l. 76) ; clé lue
  par `vocabulaire-analytique.test.ts` (l. 52) ; l'export global compte **32 tables** depuis la 70-1a
  (`TABLES_EXPORTEES`, `crates/kesh-api/src/exports/global.rs` l. 120). **Le chapitre réécrit du manuel
  (`exports-de-souverainete.tex`) n'écrit plus ce nombre** : le texte de la page est seul à corriger.
- **Manuel FR** `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, `\subsection{Catalogue produits}` (l. 80) :
  `\subsubsection{Création d'un produit}` (l. 84 : **Nom**, **Description**, **Prix unitaire**, **Taux TVA**, **Compte de
  produit**), `\subsubsection{Modification d'un produit}` (l. 98, avec les deux règles de la 89-7), puis le paragraphe
  **« Qui peut modifier les prix »** (l. 108-118, posé par la 70-1c) qui **suit** la section de modification. Le chapitre
  **n'est pas réécrit en trois parties** (rédaction ancienne ; ligne `% TODO capture` l. 86). L'Epic 99 modifie les sections
  *Contacts* du même fichier (`origin/epic/99-listes-et-contacts`).

## Décisions de la fiche

Étiquettes **neuves** (E1 à E12) : elles ne renvoient pas à celles de la fiche du 2026-12-03.

- **E1 — le socle de l'interface s'emploie.** `PageHeader` remplace le `<h1>` et son conteneur (titre
  `products-page-title`, bouton « Nouveau produit » dans `actions`) : la ligne `routes/(app)/products/+page.svelte` **sort
  de `H1_A_LA_MAIN`** (la table raccourcit, comme elle doit) ; la pagination reste à la main (`PAGINATION_A_LA_MAIN`,
  #1525, inchangée). La marque « Taux désactivé » devient un `StatusBadge` de ton `warning` (`data-testid` conservé) ; la
  marque « En vigueur » de la section Prix, un `StatusBadge` de ton `info`. **Aucune classe de la palette brute** dans le
  texte neuf : seuls les jetons d'`app.css` (`text-destructive`, `text-text-muted`…). Les montants d'une colonne ou d'un
  tableau passent par `Amount`, **déjà formatés** par `formatPrice`. **`formatPrice` change** (`product-helpers.ts`, tâche
  T3) : il **passera** par `formatAmountOr(d, d ?? '', (r) => hasSubCentime(r) ? 4 : 2)`, la règle de `formatExactAmount`
  (`hasSubCentime` vient de `features/invoices/invoice-helpers.ts` : **import d'un domaine dans l'autre, assumé** ; aucune règle
  ESLint ne l'interdit ; l'extraction de la règle des décimales dans `shared/utils/amount-format.ts` n'est pas faite ici) ; **le repli brut est gardé** (une valeur illisible est rendue telle quelle), si bien que `product-helpers.test.ts`
  l. 33 ne change pas ; seul change l'affichage d'un prix qui porte une fraction de centime : `0.1250` s'affiche `0.1250`,
  non `0.13` (changement visible voulu, dit dans la note de version) ; le doc-comment de `formatPrice` (« 2 décimales »)
  se réécrit ; les tests de `product-helpers.test.ts` gagnent le cas `0.1250` → `0.1250` et `1500.0000` → `1’500.00`. L'avis de la 89-7 (`text-amber-900`) n'est pas
  retouché : hors périmètre, ses tests le figent.
- **E2 — la liste.** Colonne **Type** (libellé `product-type-<code>`, résolu **dans la page** par le gabarit
  `product-type-${code}` ; un code hors des six, rendu tel quel par le serveur, s'affiche « Autre (type non reconnu) »,
  clé `product-form-type-unknown`, **hors du préfixe `product-type-`**) ; les `colspan` passent de 5 à 6 ; la colonne
  **Prix** est le prix en vigueur aujourd'hui (celui de la liste). Nouveau bouton **« Prix »** par ligne (icône, `aria-label`
  `product-list-prices`, `data-testid="product-list-prices"`), **pour les articles actifs seulement**, comme « Modifier » :
  un article archivé ne se modifie plus et n'offre ni l'un ni l'autre ; son historique n'est pas visible à l'écran (dit
  au manuel). Aucun rappel du prix à venir dans la liste (DP12) : la liste de la 70-1a ne rend pas le prochain prix, et un
  `GET …/prices` par ligne serait un N+1.
- **E3 — « Modifier le produit » : sans champ prix.** Le dialogue porte **Nom, Description, Type, Taux TVA, Compte de
  produit** et affiche **en lecture seule** « Prix en vigueur aujourd'hui : <montant> (au <date>) » (`Amount`,
  `formatSwissDate(priceDate)`), avec l'aide « Pour changer ce prix ou en annoncer un nouveau, utilisez le bouton Prix de la
  liste ». **Il n'existe plus de `#form-price` en modification** ; le dialogue de **création** garde le champ
  « Prix unitaire » (il écrit le premier prix de l'article, qui vaut dès sa création et avant, DP4), avec toutes ses règles
  de la 48-10. Un seul `Dialog` sert la création et la modification, comme aujourd'hui.
- **E4 — « Modifier » relit l'article (DP15).** `openEdit(p)` ne remplit rien depuis l'élément de `products` (possiblement
  périmé : liste lue la veille d'un prix annoncé) : il appelle `getProduct(p.id)` (sans `priceDate`) et **n'ouvre le
  dialogue qu'à la réponse**. L'article relu devient `editing` et **remplace, par son `id`, l'élément de `products`**.
  - **Garde de séquence** : un compteur `jeton`, avancé à chaque ouverture **et** à chaque fermeture ; une réponse dont le
    jeton n'est plus le dernier est ignorée (deux clics rapides sur deux lignes n'ouvrent que la seconde). Le jeton garde
    aussi la relecture d'un 409 (E6). **L'ouverture de « Prix », d'« Archiver » ou de « Nouveau produit » avance aussi ce
    jeton** : une réponse de `getProduct` qui arrive après l'ouverture d'un autre dialogue est ignorée, et n'ouvre pas « Modifier »
    par-dessus.
  - **`getProduct` en échec** : le dialogue ne s'ouvre pas ; un `notifyError` « Impossible de lire le produit ; réessayez »
    (aucun dialogue n'est ouvert : le message n'est pas masqué par un dialogue modal, cf. 98-7). Rien n'est rempli depuis la
    donnée de la liste.
  - **Article relu archivé** (`active = false`) : le dialogue s'ouvre dans l'état « archivé » (E7).
  - **Les règles de la 89-7 et de la 89-8 s'appliquent à l'article relu**, non à celui de la liste : `vatRateDisabled`
    se juge sur `editing.vatRate` (l'article relu) ; le champ se vide, l'avis nomme l'ancien taux, *Enregistrer* exige un
    choix ; `accountsLoaded` bloque toujours l'enregistrement.
- **E5 — le type (D6).** Liste lue par `GET /api/v1/product-types` (`listProductTypes`), **une fois au montage** de la page,
  comme les taux de TVA. Libellés `product-type-<code>`. **Création** : le type choisi part dans `createProduct`
  (`productType`) ; par défaut « Autre » (le serveur prend `other` si la clé est absente). **Modification** : tant que
  l'utilisateur ne touche pas le sélecteur, `productType` est **omis** du `PUT` (absent = inchangé, 70-1a F7 ; renvoyer un
  code inconnu serait refusé, 400) ; l'option « Autre (type non reconnu) », proposée **seulement** quand le code de
  l'article est hors des six, **n'est jamais envoyée**, même si l'on touche le sélecteur puis qu'on y revient.
  `listProductTypes` en échec : le sélecteur ne propose que le type courant (« Autre » à la création) ; l'enregistrement
  reste possible.
- **E6 — enregistrer, et un 409 (DP15, DP16, #1371).** Le `PUT` envoie `name`, `description`, **`unitPrice` = le prix de
  l'article relu, tel que le serveur l'a rendu** (le serveur l'exige ; égal au prix du jour, il n'écrit aucune entrée),
  `vatRate`, `defaultRevenueAccountId` (toujours), `version` de l'article relu, `productType` selon E5.
  **Relecture minimale avant le `PUT` (décision de l'orchestrateur du 2026-12-10, Q1, option (a))** : *Enregistrer* appelle
  d'abord `getProduct(id)` (sans `priceDate`), sous le jeton et sous le drapeau d'envoi `formSubmitting`. **Les gardes locales
  (`accountsLoaded`, taux manquant, nom ; en modification le prix n'est plus saisi, la validation `priceMessage`
  ne vaut qu'à la création) se jugent avant la relecture** : un formulaire invalide ne relit pas.
  **Verrou de fermeture (même mécanisme que E8)** : tant que `formSubmitting` est vrai, pendant la relecture comme pendant
  le `PUT`, le dialogue **ne peut pas se fermer** : le wrapper `Dialog` du projet tient sa propre copie d'`open`, un
  `onOpenChange` n'est qu'une notification et ne peut rien empêcher ; la garde vit donc dans `Dialog.Content`
  (patron de `DeleteBankImportAction.svelte` l. 122-133 et de `WriteOffDialog`) : `Dialog.Root` garde **`bind:open`**, et
  `Dialog.Content` porte `escapeKeydownBehavior={formSubmitting ? 'ignore' : 'close'}`,
  `interactOutsideBehavior={formSubmitting ? 'ignore' : 'close'}` et `showCloseButton={!formSubmitting}`. **Échap et le clic
  extérieur sont sans effet, la croix est absente du DOM (`[data-slot="dialog-close"]`), « Annuler » (le bouton réel du
  pied) est `disabled`**, et « Enregistrer » est inactif : l'utilisateur ne ferme jamais sans savoir si son geste a eu lieu,
  et un refus arrive toujours dans un dialogue ouvert. Aucun composant neuf. Si le **prix en vigueur relu** diffère (comparé en `Big`) de celui que la
  fiche affiche, **rien n'est envoyé** : le cas est traité comme un 409 (ci-dessous : dialogue ouvert, **tout le formulaire**
  et la `version` prennent la valeur relue, le prix affiché aussi) avec le message de `product-error-price-changed`. Si la
  relecture échoue : **rien n'est envoyé**, message « Impossible de relire le produit ; réessayez » (`product-error-reread-failed`),
  saisie et `version` inchangées. Si l'article relu est **archivé (`active = false`) et que son prix diffère aussi**, E7 prime
  (message « archivé », rien n'est envoyé). Si le prix est identique, le `PUT` part avec la `version` **tenue** (une `version` plus
  récente se heurte au 409 ci-dessous). Les refus sont
  affichés **dans le dialogue** (`role="alert"`, `data-testid="product-form-error"`), **sans `notifyError`** : un toast
  d'erreur n'est pas atteignable à la souris ni au clavier tant qu'un dialogue modal est ouvert (story 98-7, Epic 100) ; les
  `notifyError` qui doublent aujourd'hui le pied (l. 513, 516, 520) sont retirés. Par `err.code` :
  - `OPTIMISTIC_LOCK_CONFLICT` (**aucune fusion, aucune saisie gardée**) : le dialogue **reste ouvert** ; l'article est relu
    (`getProduct`, sous le jeton) ; **tout le formulaire** (nom, description, type revenu à « non touché », taux, compte) et la
    `version` prennent la valeur relue ; un message, dans une région `role="status"` présente dès l'ouverture, dit « Le
    produit a été modifié entre-temps ; vos modifications n'ont pas été enregistrées. Vérifiez-le, puis ressaisissez-les. » ;
    **jamais** de succès, **jamais** de fermeture, **jamais** le dialogue « Conflit de version » (réservé à l'archivage).
    Relecture en échec : dialogue ouvert, **rien n'est remplacé**, message « Impossible de relire le produit ; réessayez »,
    `version` **inchangée** (l'essai suivant repart en 409, puis relit). Les règles de la 89-7 s'appliquent à l'article relu.
  - `ILLEGAL_STATE_TRANSITION` (archivé entre-temps) : état « archivé » (E7), `loadProducts()`.
  - **`PRODUCT_PRICE_TODAY_LOCKED` (403, comptable)** : **filet** de la relecture ci-dessus (la fenêtre d'une fraction de
    seconde entre la relecture et le `PUT`) ; traité **comme le changement de prix détecté avant l'envoi** : même relecture,
    même remplacement du formulaire, même message **propre à l'écran** (`product-error-price-changed`) : « Le prix en vigueur
    a changé pendant que la fiche était ouverte. Rien n'a été enregistré ; la fiche montre maintenant le prix à jour :
    vérifiez-la, puis recommencez. » La `version` n'a pas bougé, mais le prix lu était périmé. **Q1 est tranchée.**
  - `RESOURCE_CONFLICT` (nom déjà pris) : `product-error-name-duplicate`, comme aujourd'hui ; tout autre refus (400, 403
    `FORBIDDEN`, réseau) : le message du serveur, ou `error-unexpected`. La saisie est **gardée**.
- **E7 — un article archivé entre-temps.** À l'ouverture (E4), à l'enregistrement (`ILLEGAL_STATE_TRANSITION`) ou à la relecture
  d'un 409 : dialogue ouvert, message « Ce produit a été archivé ; il ne se modifie plus. », saisie visible, *Enregistrer*
  neutralisé, liste rechargée (`loadProducts`). Pour un corps valide, le serveur juge l'archivage avant la `version` (F5).
- **E8 — « Prix » : le deuxième dialogue** (composant `lib/features/products/ProductPricesDialog.svelte`, clés `products-prices-…`
  ; les libellés de type et de rôle viennent de la page par props, la règle `lint-i18n-ownership` l'imposant). **Il s'ouvre
  immédiatement**, sur « Chargement… », puis lit **en parallèle** `getProduct(id)` et `listProductPrices(id)` sous le jeton ;
  l'un des deux en échec : message « Impossible de lire les prix ; fermez la fenêtre et réessayez », **ni « Ajouter » ni
  « Retirer »**. Contenu :
  - **Le tableau** (`ui/table`, importé sous le nom `Table` ; date de validité, montant, par date croissante) ; le prix **en vigueur aujourd'hui** porte la marque
    « En vigueur » (`StatusBadge` ton `info`), *aujourd'hui* étant la **`priceDate` rendue par le serveur**. **Règle du prix à
    une date** (70-1a, DP4), pure, dans `features/products/product-prices.ts` : le prix à la date *d* est celui de l'entrée la
    plus récente dont `validFrom ≤ d` ; s'il n'en existe aucune, celui de **la plus ancienne** entrée ; en conséquence, si
    toutes les entrées sont futures, la marque est sur la plus ancienne.
  - **« Prochain prix annoncé : <montant> à partir du <date> »** au-dessus du tableau, pour **le plus proche** des prix futurs
    (DP12) ; sans prix futur, aucune ligne. *(La fiche du 2026-12-03 le plaçait sous le champ prix de la fiche unique ; le
    champ n'existe plus : c'est ici qu'il se lit.)*
  - **Droits (DP13, DP18)** selon le rôle de `authState` : **Consultation** ne voit ni la zone « Ajouter un prix » ni « Retirer »
    (absents du DOM), le tableau reste lisible ; **Comptable** ajoute, ne retire pas ; **Administrateur** ajoute et retire.
    Une clé d'API n'atteint pas l'écran. Le serveur refuse déjà les gestes interdits (E9 les traite en filet).
  - **Ajouter un prix** : champs *Valable à partir du* (`<input type="date" id="price-valid-from">` **à la main** : `DateInput` de la 98-6 n'est ni dans
    `main` ni dans `epic/100-socle-interface-suite` au 2026-12-10, la 98-6 y est `backlog` et sortie vers la v0.27.0 ; **la 98-6 reprendra ce
    champ, qui doit figurer à l'inventaire de sa garde des `type="date"` restants** ; `estDateStockable` reste la garde de la
    règle, la 98-6 ne change que la forme de la saisie) et *Prix*
    (`id="price-amount"`). La date proposée est la **`priceDate` de la dernière lecture** de l'article (le jour de Zurich),
    jamais `todayLocal()`. « Ajouter » est **inactif** tant que (a) la date n'est pas stockable (`estDateStockable` : vide,
    incomplète comme `0202`, hors des années 1000 à 9999), motif sous le champ ; (b) le montant est vide, illisible, ambigu ou **négatif**
    (`classifyPriceInput`, mêmes refus qu'à la création, `priceMessageFor` : ambigu par `common-amount-ambiguous`, négatif et illisible par
    `products-prices-amount-negative` et `products-prices-amount-invalid`, les clés de la page `product-error-price-*` appartenant à
    un autre espace que `features/products/` ; `1.250` refusé ; `1'250` et la virgule admis ; quatre
    décimales au plus ; ce qui part est `normalizePriceInput`, jamais la saisie brute) ; (c) **pour un non-administrateur**, la
    date est **antérieure** à la `priceDate` : motif « Seul un administrateur ajoute un prix daté d'une date passée »
    (DP18). Le prix d'un jour déjà porté et les bornes du montant sont jugés par le serveur (E9).
  - **Retirer** (administrateur seul), par ligne, **désactivé sur la dernière entrée**, son motif dit par un texte relié en
    `aria-describedby` (non une infobulle). **Confirmation (DP13)** : un **panneau de confirmation dans le dialogue** (non un
    dialogue imbriqué : le comportement d'Échap de deux dialogues `bits-ui` imbriqués n'a jamais été éprouvé) nomme l'entrée
    (« Retirer le prix de <montant> valable à partir du <date> ? ») ; « Annuler » le ferme sans écrire ; seul « Retirer » du
    panneau appelle `removeProductPrice(id, priceId, version)`. Corriger une entrée, c'est ajouter un prix à une autre date, puis retirer l'entrée fautive (la dernière entrée ne se retire pas) ; le jour de sa création, l'administrateur ajoute un prix daté de la veille (date passée admise pour lui seul), puis retire l'entrée du jour : le prix corrigé porte cette date.
  - **Après un ajout ou un retrait réussi** : l'article rendu (nouvelle `version`, prix du jour, `priceDate`) remplace l'article
    tenu ; l'historique est relu ; la zone d'ajout revient à la `priceDate` et au montant vide ; le parent remplace **par son
    `id`** l'élément de `products` (callback `onChanged(article)`), si bien que le prix de la liste et la `version` suivent
    sans rechargement ; un `notifySuccess` (« Prix ajouté » / « Prix retiré ») s'efface seul.
  - **Exclusion et fermeture** : un seul drapeau `enCours` ; tant qu'une écriture est en vol, « Ajouter », « Retirer » et le
    bouton du panneau sont **inactifs**, et le dialogue **ne se ferme pas** : même patron qu'E6 (`bind:open` ; `Dialog.Content` avec
    `escapeKeydownBehavior` et `interactOutsideBehavior` à `'ignore'` et `showCloseButton={false}` tant que `enCours`, référence
    `DeleteBankImportAction.svelte` l. 122-133), la croix est absente, « Fermer » `disabled` ; l'utilisateur ne ferme jamais sans
    savoir si son geste a eu lieu). Le jeton avance à l'ouverture et à la fermeture.
- **E9 — refus et échecs du dialogue « Prix », par `err.code`**, tous affichés **dans le dialogue** (aucun toast d'erreur, E6) :
  - `PRODUCT_PRICE_DATE_TAKEN` (409) : message du serveur **sous le champ de la date**, saisie gardée, aucune relecture.
  - **`PRODUCT_PRICE_PAST_FORBIDDEN` (403)** : message du serveur sous le champ de la date, saisie gardée (filet : l'écran
    l'a normalement prévenu, E8 (c)) ; **jamais** un message générique.
  - 400 `VALIDATION_ERROR` (prix hors bornes, décimales) : sous le champ du montant, saisie gardée. `PRODUCT_TYPE_UNKNOWN`
    n'est pas joignable ici.
  - `PRODUCT_PRICE_LAST_ENTRY` (409) : **pas joignable** depuis l'écran (le serveur juge la `version` avant le décompte, et
    le bouton est inactif sur la dernière entrée) ; traitement **défensif** : message sous la ligne, historique relu.
  - `OPTIMISTIC_LOCK_CONFLICT` (409, **aucune fusion**) : l'action est refusée, le dialogue reste ouvert, article et historique
    sont relus ; l'article tenu et sa `version` suivent la relecture ; la date revient à la `priceDate` relue, le montant se
    vide, **le panneau de confirmation ouvert se ferme** ; message « Le produit a été modifié entre-temps ; votre ajout (ou
    votre retrait) n'a pas été enregistré. Vérifiez le tableau, puis recommencez. » ; **jamais** de succès ni de fermeture.
    Relecture en échec : rien n'est remplacé, message « Impossible de relire les prix ; réessayez », `version` inchangée.
  - `ILLEGAL_STATE_TRANSITION` (409, archivé entre-temps) : message « Ce produit a été archivé ; ses prix ne se modifient
    plus. », « Ajouter » et « Retirer » neutralisés, `onArchived()` fait recharger la liste.
  - **Toute autre erreur** (`UNKNOWN_ERROR`, dont le 422 rendu en texte ; 404 d'un article ou d'une entrée introuvable ;
    403 `FORBIDDEN` d'un rôle changé ; réseau) : message dans la section, saisie gardée, historique relu.
- **E10 — la proposition de TVA du loyer (DP14), à la création seulement.** Dans le dialogue de **création**, choisir « Loyer »
  propose le taux rendu par `listProductTypes` (`proposedVatRate`), retrouvé **en `Big`** parmi les taux **actifs**
  (`vatOptions`, 89-7), si l'utilisateur n'a pas déjà choisi un taux dans ce dialogue (drapeau `vatTouched`, **remis à `false`
  à chaque `openCreate`** : les `$state` de la page survivent à la fermeture). Un avis le dit (« Proposé pour un loyer : TVA
  exclue (art. 21 LTVA), sauf option ») ; le champ reste modifiable. **Aucun taux à 0 % actif** : rien n'est proposé, pas
  d'avis. Repasser à un autre type ne remet pas l'ancien taux. **En modification**, changer le type ne touche jamais au
  taux et n'affiche pas l'avis. **Aucun compte de produits n'est proposé selon le type** (DP8).
- **E11 — le formulaire dit où corriger, à la main (recoupement 98-5).** La 98-5 (Epic 100, `FormField`, `NativeSelect`)
  déploie ses composants aux articles **après** cet epic (« 98-5-d2 ») : cette story écrit donc les champs **à la main**,
  sous la forme que le composant reprendra sans la changer : `<label for>` et `id`, `<select>` natif, erreur d'un champ dans un
  `<p id="…-error" role="alert">` relié par `aria-describedby`, `aria-invalid` ; après un refus **du serveur** sur le montant ou
  la date du dialogue « Prix », le focus va sur ce champ (`document.getElementById(…)?.focus()`, comme la 89-7 pour le taux).
  Aucune dépendance à `FormField` ni à `focusFirstInvalid`.
- **E12 — #881 et #1371 (DP10).** **#881** (le prix d'un article rouvert garde des zéros de fin) **disparaît avec le champ** :
  il n'existe plus de champ prix en modification ; le prix lu s'affiche par `formatPrice` (E1) ; le champ « Prix » de
  la section ne s'ouvre jamais pré-rempli. L'issue se ferme avec la story, **preuve à l'appui** (test de l'AC-4). **#1371** est
  traitée par E6 (refus simple, sans fusion). `unitPriceFieldValue` n'est **plus** employé par la page.

### Angles morts assumés

- **Fenêtre résiduelle de quelques millisecondes** : entre la relecture d'*Enregistrer* et l'arrivée du `PUT` (E6), **une
  seule cause** : un prix annoncé entre en vigueur à la seconde exacte de minuit (aucune écriture, `version` inchangée). L'ajout
  concurrent d'un prix daté d'aujourd'hui par un autre utilisateur **est fermé par la `version`** : `add_price` verrouille
  l'article et la fait monter, le `PUT` écrit `WHERE … AND version = ?` avant l'`INSERT … ON DUPLICATE KEY UPDATE` et part avec
  la `version` tenue : l'un des deux reçoit un 409, l'entrée neuve n'est jamais écrasée. Dans la fenêtre de minuit, un comptable
  reçoit `PRODUCT_PRICE_TODAY_LOCKED` (rien n'est écrit, E6) ; **un administrateur remplace l'entrée du jour par le prix
  qu'il tenait** (le `PUT` écrit `ON DUPLICATE KEY UPDATE` quand le prix envoyé diffère). Cas de deux gestes confondus à la
  milliseconde, assumé ; la fermeture complète serait un `unitPrice` facultatif au `PUT` (issue à proposer, Q1) ; **le cas
  principal (fiche ouverte au passage de minuit) est fermé par la relecture** (Q1, tranchée le 2026-12-10).
- **Un prix saisi par erreur à la création, le jour même, par un comptable** : le serveur l'accepterait (DP20, le comptable
  remplace le prix du jour de création), mais **aucun geste de l'écran ne le fait plus** (le champ n'existe plus ; « Ajouter »
  à la même date est refusé, « Retirer » est réservé à l'administrateur). **Q2, restée ouverte** (la fiche dit les deux branches).
- **Écriture déjà partie, dialogue fermé** : exclue par construction (croix absente, « Fermer »/« Annuler » `disabled`, Échap et clic extérieur sans effet pendant la relecture et l'envoi, E6 et E8).

## Critères d'acceptation

1. **Types et client API.** `ProductResponse` gagne `productType` et `priceDate` (la date **demandée**, 70-1a F8) ;
   `getProduct(id, priceDate?)` ; nouvelles fonctions `listProductPrices` (réponse `[{ id, validFrom, unitPrice }]`),
   `addProductPrice`, `removeProductPrice` (`DELETE …/prices/{priceId}?version=`), `listProductTypes` (réponse
   `[{ code, proposedVatRate }]`, **`proposedVatRate: string | null`**) ;
   `CreateProductRequest` et `UpdateProductRequest` gagnent `productType?`, **facultatif** contre la convention du fichier,
   justifié en doc-comment (absent = inchangé ; un code inconnu doit pouvoir être omis). **Tests Vitest du client**
   (`products.api.test.ts`, neuf) : chaîne de requête de `priceDate` (présent, absent), URL et `version` du `DELETE`, corps
   du `POST` — **la 70-1b-1 en est seule propriétaire**, la 70-1b-2 ne les réécrit pas. Le mock de `products.api` de
   `products-page.test.ts` gagne `getProduct`, `listProductTypes`, `listProductPrices`, `addProductPrice`,
   `removeProductPrice`. Partage avec la 70-1b-2 : T0.
2. **La règle du prix à une date** (`product-prices.ts`, pure, `product-prices.test.ts`) : entrée en vigueur à une date ;
   toutes futures → la plus ancienne ; liste vide → aucune ; prochain prix futur = **le plus proche** ; date égale à une
   entrée = cette entrée.
3. **Liste (E1, E2).** Vitest : colonne **Type** (libellé ; code inconnu « Autre (type non reconnu) ») ; prix d'aujourd'hui
   (`0.1250` → `0.1250`, `1500.0000` → `1’500.00`) ; **aucune** marque de prix à venir ; bouton « Prix » présent pour un article
   actif, **absent** pour un archivé ; « Taux désactivé » rendu par `StatusBadge` (89-7 AC7 inchangé) ; `colspan` 6 ;
   `gabarit-inventory.test.ts` vert **avec la ligne de la page retirée de `H1_A_LA_MAIN`**, et
   `pastilles-inventory.test.ts` vert **avec la ligne `'routes/(app)/products/+page.svelte': 1` retirée** ; `formatPrice` :
   `product-helpers.test.ts` gagne `0.1250` → `0.1250` et `1500.0000` → `1’500.00`, le repli brut de la l. 33 reste vert.
4. **« Modifier » (E3, E4, E12).** Vitest :
   - **article lu la veille** : la liste porte le prix A, le serveur rend B ; « Modifier » appelle `getProduct` ; le prix lu
     affiché est B ; « Enregistrer » sans rien toucher envoie **`unitPrice` de B** et la `version` **relue** (le mock
     de `getProduct` rend B à l'ouverture **et** à la relecture d'*Enregistrer*) ;
   - **aucun `#form-price`** dans le dialogue de modification ; le prix en vigueur et sa date s'y lisent ; **dans le dialogue
     de création, `#form-price` existe** et toutes les règles de la 48-10 y tiennent (tests de création conservés) ;
   - **#881** : un article à `0.1250` se lit `0.1250`, à `100.0000` se lit `100.00` (lecture seule) ;
   - **réponses inversées** (promesses différées) : « Modifier » sur l'article 1 puis sur l'article 2, les réponses du premier
     résolues **après** celles du second → le dialogue montre l'article 2 ;
   - `getProduct` en échec → dialogue **non ouvert**, `notifyError` appelé, aucun champ rempli depuis la liste ; `getProduct`
     rend `active = false` → état « archivé », *Enregistrer* neutralisé ;
   - **les règles de la 89-7 et de la 89-8 tiennent sur l'article relu** : taux désactivé → champ vide, avis, bouton
     inactif ; plan comptable non chargé → envoi refusé.
5. **Type (E5).** Vitest : liste lue du serveur ; code inconnu affiché « Autre (type non reconnu) » et **absent du corps du
   `PUT`** tant que le sélecteur n'est pas touché ; sélecteur touché → le code choisi part ; touché puis remis sur « Autre
   (type non reconnu) » → **toujours omis** ; **création** : le code du type choisi part dans `createProduct` ; `listProductTypes`
   rejeté → sélecteur réduit au type courant, « Enregistrer » reste actif.
6. **Enregistrer et 409 (E6, E7).** Vitest, avec `updateProduct` rejetant :
   - `OPTIMISTIC_LOCK_CONFLICT`, **trois cas** (champ non touché, taux non touché, saisie retapée) : dialogue **ouvert**,
     `getProduct` rappelé, **tous les champs prennent la valeur relue**, message « modifié entre-temps » présent dans la
     région `role="status"`, **aucun succès**, le dialogue « Conflit de version » **ne s'ouvre pas** ; l'enregistrement suivant
     envoie les champs et la `version` **relus** ;
   - **relecture en échec** après le 409 : rien n'est remplacé, message « réessayez », `version` inchangée (le suivant envoie
     l'ancienne) ; **article relu archivé** → état « archivé » ; **jeton** (promesses différées) : 409 sur l'article 1, dialogue
     fermé puis article 2 ouvert, la relecture arrive après → le dialogue garde l'article 2 ;
   - **le prix change sous la fiche ouverte (Q1, option (a))** : `getProduct` rend B à l'ouverture, **C ≠ B à la relecture
     d'*Enregistrer*** → **`updateProduct` n'est jamais appelé**, le dialogue reste ouvert, **le formulaire entier, le prix
     affiché et la `version` prennent la valeur relue**, `product-error-price-changed` dans la région `role="status"`, aucun
     succès ; **même résultat pour un administrateur et un comptable** ; relecture d'*Enregistrer* en échec → **aucun
     `updateProduct`**, message « réessayez », saisie et `version` inchangées ; prix identique → un seul `updateProduct`
     avec la `version` tenue ; `PRODUCT_PRICE_TODAY_LOCKED` (filet) → même traitement que le changement détecté (relecture
     sous le jeton, formulaire remplacé, message `product-error-price-changed`), ni succès ni fermeture ; `ILLEGAL_STATE_TRANSITION` → état « archivé », `listProducts` rappelé ; `RESOURCE_CONFLICT` → doublon de nom ;
   - **aucun `notifyError`** sur un refus d'enregistrement (le message est dans le dialogue) ;
   - **verrou de fermeture (E6)** : pendant la relecture d'*Enregistrer* (promesse différée) **et** pendant le `PUT`,
     « Enregistrer » et « Annuler » sont `disabled`, la croix est **absente** (`[data-slot="dialog-close"]`, comme
     `invoice-write-off-page.test.ts` l. 246-249), Échap et le clic extérieur laissent le dialogue ouvert ; la réponse
     (refus compris) arrive dans le dialogue ouvert ; après la fin, la fermeture redevient possible ;
   - **ordre (E6)** : formulaire invalide (nom vide, taux manquant, plan comptable non chargé) → **aucun `getProduct`** de
     relecture ; relecture rendant `active = false` **et** un prix différent → état « archivé », aucun `updateProduct`.
7. **« Prix » : lecture et droits (E8).** Vitest (`ProductPricesDialog.test.ts`, neuf) :
   - **marque** du prix en vigueur à la `priceDate` du serveur ; toutes futures → marque sur la plus ancienne ; « Prochain
     prix annoncé » du **plus proche** de deux prix futurs ; aucune ligne sans prix futur ;
   - **droits** (`authState` mocké) : `Consultation` → ni « Ajouter » ni « Retirer » dans le DOM, tableau présent ;
     `Comptable` → « Ajouter » présent, « Retirer » **absent** ; `Admin` → les deux présents ;
   - `getProduct` ou `listProductPrices` rejeté à l'ouverture → message, ni « Ajouter » ni « Retirer ».
8. **« Prix » : ajout (E8).** Vitest : la date proposée est la **`priceDate` lue** (mock rendant une date distincte de
   l'horloge simulée, pour que `todayLocal()` ne passe pas) ; `validFrom` vide ou `0202` → « Ajouter » inactif, motif sous le
   champ, aucun appel ; montant `1.250` → inactif, message d'ambiguïté ; `1'250` et `1250,50` → `addProductPrice` reçoit
   `1250` et `1250.50` ; cinq décimales, texte illisible ou **montant négatif** (`-5`) → inactif, avec leur message ; **comptable, date antérieure à la `priceDate`** →
   inactif avec le motif « Seul un administrateur… », aucun appel ; **administrateur, même date** → appelé ; double clic →
   **un seul** `addProductPrice` ; après l'ajout : l'article rendu remplace l'article tenu (le `PUT` suivant de la fiche, ou
   l'ajout suivant, envoie la nouvelle `version`), `onChanged` reçoit l'article, l'historique est relu, le montant se vide.
9. **« Prix » : retrait (E8).** Vitest : « Retirer » **désactivé** sur la dernière entrée, motif relié par `aria-describedby` ;
   « Retirer » ouvre le panneau qui **nomme l'entrée** (date par `formatSwissDate`, montant par `formatPrice`) ; « Annuler » →
   `removeProductPrice` jamais appelé ; confirmer → appelé **une fois**, avec l'`id` de l'entrée et la `version` tenue ; retirer
   l'entrée en vigueur avec une précédente → le prix du jour rendu est celui de la précédente ; pendant l'envoi, « Retirer »,
   « Ajouter » et le bouton du panneau sont inactifs et la croix est absente, « Fermer » est `disabled`, Échap et le clic extérieur ne ferment pas.
10. **« Prix » : refus et échecs (E9)**, Vitest, **un test par code** : `PRODUCT_PRICE_DATE_TAKEN` → message du serveur sous la
    date, saisie gardée, **aucun `getProduct`** ; **`PRODUCT_PRICE_PAST_FORBIDDEN`** → message du serveur sous la date, saisie
    gardée ; 400 `VALIDATION_ERROR` → sous le montant, focus sur le champ ; `PRODUCT_PRICE_LAST_ENTRY` (défensif) → message,
    historique relu ; **409 `OPTIMISTIC_LOCK_CONFLICT` d'un ajout** → dialogue **jamais fermé**, **aucun succès**, date et
    montant remplacés, historique relu, message présent, l'ajout suivant envoie la `version` relue ; **même cas d'un retrait**
    (le panneau ouvert se ferme, l'entrée n'est pas retirée de la liste sans relecture) ; **relecture en échec** → rien
    n'est remplacé, `version` inchangée ; `ILLEGAL_STATE_TRANSITION` → message, deux boutons neutralisés, `onArchived` appelé ;
    `UNKNOWN_ERROR` et 404 → message dans la section, saisie gardée, `listProductPrices` rappelé, ni fermeture ni succès ;
    **aucun `notifyError`** pour ces refus ; **jeton** (promesses différées) : lecture lancée sur l'article 1, dialogue fermé
    puis rouvert sur l'article 2, la réponse du premier arrive après → le dialogue garde l'article 2.
11. **Création et proposition du loyer (E10)**, Vitest : à la création, « Loyer » choisi sans taux touché → taux à 0 % et avis ;
    taux déjà choisi → inchangé ; aucun taux à 0 % actif → rien, pas d'avis ; deux créations de suite, un taux choisi à la
    première → la seconde propose de nouveau ; **en modification**, un article à 8.10 % passé à « Loyer » garde 8.10 %, sans
    avis, et le `PUT` envoie 8.10.
12. **E2E** `frontend/tests/e2e/product-dated-prices.spec.ts` (neuf), sélecteurs par `id` et `data-testid` : en
    **administrateur**, créer l'article « Loyer, objet A » de type Loyer (montants factices, **aucune donnée réelle**),
    constater la TVA proposée ; ouvrir « Prix » ; ajouter un prix au 1er janvier suivant ; le tableau montre les deux entrées,
    « En vigueur » sur la première et « Prochain prix annoncé » ; **retirer** l'entrée de janvier par le panneau de
    confirmation ; ouvrir « Modifier » : **aucun `#form-price`**, le prix en vigueur se lit ; **changer le type de l'article et enregistrer** :
    le type change dans la liste et le prix est inchangé (un `PUT` porte le prix relu) ; en **comptable** (`createUser`) :
    « Ajouter » présent, « Retirer » absent, une date passée refusée par l'écran ; en **consultation** : le tableau, rien
    d'autre ; **axe** sur le dialogue « Prix ». Dates relatives au jour par `todayInZurich()`
    (`tests/e2e/helpers/api-fixtures.ts`) et `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais `new Date()` ; aucun
    exercice à créer. **Les specs existantes se reprennent** : le bloc « article, prix » de `montants-ambigus.spec.ts`
    (l. 515-526 : la réouverture d'un `1.2340` dans `#form-price` n'existe plus ; **il se reconvertit** : le même prix à
    quatre décimales se constate en lecture seule dans « Modifier » et dans la colonne Prix, sans `#form-price`) ; `products.spec.ts` et `product-revenue-account.spec.ts` n'éditent plus le
    prix à la modification.
13. **Page d'export : « 32 tables »** : le texte cite **32 tables** et énumère les prix des articles (`product_prices`) dans les
    **quatre** catalogues ; le **repli** de `routes/(app)/export/+page.svelte` (l. 76) est **identique au texte fr-CH** ;
    `vocabulaire-analytique.test.ts` reste vert. **Garde** : un test de `crates/kesh-api/tests/` compare le nombre écrit dans les
    quatre catalogues **et dans le repli** (lu comme fichier) à `TABLES_EXPORTEES.len()`, avec une **sonde positive** (un
    nombre faussé dans un catalogue, ou dans le repli, fait rougir le test). Texte seul. **Le manuel n'écrit pas ce nombre.**
14. **Textes.** Chaque texte neuf a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`), les termes
    DE, IT et EN contrôlés contre les clés voisines ; `npm run lint-i18n-ownership` vert : dans `features/products/`, clés
    `products-…` seulement ; les libellés `product-type-<code>` se résolvent **dans la page** par le gabarit
    `product-type-${code}`. `i18n-keys.test.ts`, **cinq points** : le préfixe `'product-type-'` ajouté à `MOTIFS_DYNAMIQUES`
    avec ses six codes et à `CARDINALITES` (`'product-type-': 6`) ; la ligne
    `'routes/(app)/products/+page.svelte  product-type-'` ajoutée à `SITES_GABARIT_ATTENDUS` ; le titre du test (l. 1921) et ses **deux
    doc-comments** (l. 1505 « Les 10 préfixes dynamiques », l. 1699 « Les 12 sites de gabarit ») passent de « 10 préfixes … 12
    sites » à **11 préfixes et 13 sites** ; `sitesGabarit` de 12 à 13 ;
    `sitesNonResolus` et `sitesTotal` (4314 à `3c74e1dd0`) **recomptés depuis la source** après les ajouts, puis après la
    fusion de la branche de release (valeur posée à zéro, garde lancée, valeur lue). Dates affichées par `formatSwissDate`
    (`local-date-guard.test.ts`). **Clés neuves (fr-CH ; le reste se lit au développement)** :
    - page : `product-col-type` « Type » ; `product-form-type` « Type » ; `product-form-type-unknown` « Autre (type non
      reconnu) » ; `product-form-price-current` « Prix en vigueur aujourd'hui » ; `product-form-price-current-help` ;
      `product-form-type-rent-vat` (avis du loyer) ; `product-list-prices` « Prix » ; `product-error-open-failed` ;
      `product-error-archived-meanwhile` ; `product-error-modified-meanwhile` ; `product-error-reread-failed` ;
      `product-error-price-changed` ;
    - dialogue : `products-prices-title`, `-loading`, `-load-error`, `-col-date`, `-col-price`, `-in-force`, `-next`,
      `-add-title`, `-add-date`, `-add-amount`, `-add-submit`, `-added`, `-past-admin-only`, `-date-invalid`, `-remove`,
      `-remove-last`, `-remove-confirm`, `-remove-cancel`, `-removed`, `-close`, `-error-modified-add`,
      `-error-modified-remove`, `-error-archived`, `-error-reread-failed`, `-amount-negative`, `-amount-invalid` (messages sous le
      champ du montant ; l'ambiguïté réemploie `common-amount-ambiguous`).
15. **Test rouge d'abord.** AC-4 (article lu la veille : l'envoi porte le prix relu ; aucun `#form-price` en modification) et AC-10
    (409 d'un ajout : ni fermeture ni succès) **rouges au premier commit**, hash et sortie au Dev Agent Record.
16. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré **puis touché**) :
    - MU1 la relecture retirée à l'ouverture de « Modifier » (champ rempli depuis `products`) → AC-4 (prix B) rouge ;
    - MU2 la garde de séquence de l'ouverture retirée → AC-4 (réponses inversées) rouge ;
    - MU3 un `#form-price` rétabli en modification → AC-4 rouge ;
    - MU4 le `PUT` renvoie le `unitPrice` de la **liste** et non celui de l'article relu → AC-4 rouge ;
    - MU5 le `PUT` envoie le code de type inconnu → AC-5 rouge ; MU6 l'option « type non reconnu », revenue après un geste,
      envoie le code inconnu → AC-5 rouge ; MU7 la création n'envoie pas `productType` → AC-5 rouge ;
    - MU8 le 409 du `PUT` referme le dialogue ou ouvre « Conflit de version » → AC-6 rouge ; MU9 la `version` relue n'est pas
      adoptée → AC-6 rouge ; MU10 **un champ de l'ancienne saisie survit au 409** → AC-6 rouge ; MU11 le 409 adopte la `version`
      sans relire les champs → AC-6 rouge ; MU12 la relecture en échec fait avancer la `version` ou remplace des champs → AC-6
      rouge ; MU13 la relecture d'un 409 n'est pas sous le jeton → AC-6 (jeton) rouge ;
    - MU14 `PRODUCT_PRICE_TODAY_LOCKED` traité comme une erreur sans message propre ni relecture → AC-6 rouge ; MU15 un refus
      d'enregistrement notifié par un toast (`notifyError` rétabli) → AC-6 rouge ; MU16 `ILLEGAL_STATE_TRANSITION` traité comme
      une erreur quelconque → AC-6 et AC-10 rouges ;
    - MU17 « Ajouter » et « Retirer » affichés quel que soit le rôle → AC-7 rouge ; **MU18 « Retirer » affiché au comptable** →
      AC-7 rouge ;
    - MU19 la garde `estDateStockable` retirée de `validFrom` → AC-8 (`0202`, appel parti) rouge ; MU20 le lecteur du montant
      retiré (saisie brute envoyée) → AC-8 rouge ; MU21 la date proposée lue de `todayLocal()` → AC-8 rouge ; MU22 **le
      comptable peut ajouter une date passée** → AC-8 rouge ; MU23 le rappel prend le plus lointain des prix futurs, ou
      s'affiche sans prix futur → AC-7 rouge ; MU24 la marque ne va pas sur la plus ancienne quand toutes sont futures →
      AC-2 et AC-7 rouges ;
    - MU25 « Retirer » actif sur la dernière entrée → AC-9 rouge ; MU26 la confirmation retirée (« Retirer » appelle directement
      `removeProductPrice`) → AC-9 (« Annuler ») rouge ; MU27 le drapeau `enCours` ne neutralise pas les boutons (double clic :
      deux appels) → AC-8 et AC-9 rouges ; MU28 « Fermer » actif, Échap actif ou la croix affichée pendant l'envoi → AC-9 rouge ;
    - MU29 `PRODUCT_PRICE_DATE_TAKEN` traité comme un conflit (relecture) → AC-10 (aucun `getProduct`) rouge ; MU30
      `PRODUCT_PRICE_PAST_FORBIDDEN` rendu en message générique → AC-10 rouge ; MU31 le 409 d'un ajout ferme le dialogue sur
      un message de succès → AC-10 rouge ; MU32 le panneau de retrait reste ouvert après un 409 → AC-10 rouge ;
    - MU33 à la création, « Loyer » écrase un taux déjà choisi (`vatTouched` ignoré) → AC-11 rouge ; MU34 la proposition joue aussi
      en modification → AC-11 rouge ; MU35 `vatTouched` n'est pas remis à `false` à `openCreate` → AC-11 rouge ; MU36 E10 propose
      un taux quand aucun taux à 0 % n'est actif → AC-11 rouge ;
    - MU37 la règle de la 89-7 (champ vidé) retirée de l'article relu → AC-4 (89-7) rouge ;
    - **MU38** la relecture d'*Enregistrer* retirée (le `PUT` part avec le prix tenu) → AC-6 (prix C) rouge ; **MU39** la
      relecture en échec n'empêche pas le `PUT` → AC-6 rouge ; **MU40** le prix relu différent est ignoré (le `PUT` part
      quand même) pour l'administrateur → AC-6 rouge ;
    - **MU41** `formatPrice` revient à deux décimales → AC-3 (`0.1250`) et `product-helpers.test.ts` rouges ;
    - **MU42** (E10) repasser à un autre type remet l'ancien taux → AC-11 rouge ; **MU43** (E2) le bouton « Prix » s'affiche
      sur un article archivé → AC-3 rouge ; **MU44** (E8) la relecture en échec du dialogue « Prix » fait avancer la
      `version` → AC-10 rouge ; **MU45** (E9) le focus ne va pas sur le champ après un 400 → AC-10 rouge ; **MU46** (E5)
      `listProductTypes` en échec bloque l'enregistrement ou vide le sélecteur → AC-5 rouge ;
    - **MU47** (E6) la relecture d'*Enregistrer* n'est pas sous le jeton (ou sous `formSubmitting`) → AC-6 (verrou, jeton) rouge ;
      **MU48** (E6) Échap, le clic extérieur ou « Annuler » ferment, ou la croix reste affichée, pendant la relecture ou le `PUT` (garde posée sur `onOpenChange` au lieu de `Dialog.Content`) → AC-6 (verrou) rouge ; **MU49** (E6)
      les gardes locales se jugent après la relecture → AC-6 (ordre) rouge.
17. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent Record et
    au prompt de la revue de code) : catalogue avec colonne Type, bouton « Prix » et `PageHeader` ; marque « Taux désactivé »
    en `StatusBadge` ; « Modifier » avec prix en lecture seule et son aide ; article au type non reconnu (« Autre (type non
    reconnu) ») ; sélecteur réduit au type courant après l'échec de `listProductTypes` ; proposition de TVA du loyer à la
    création ; dialogue « Prix » en administrateur (marque « En vigueur », « Prochain prix annoncé », zone d'ajout) ; **article
    dont tous les prix sont futurs** ; « Ajouter » inactif sur une date `0202`, sur un montant `1.250`, et **sur une date passée
    en comptable (motif)** ; « Retirer » désactivé sur la dernière entrée et son motif ; panneau de confirmation du retrait ;
    refus de la date déjà portée (sous le champ) ; dialogue « Prix » en **comptable** (sans « Retirer ») et en
    **consultation** (tableau seul) ; message « modifié entre-temps » de « Modifier » et du dialogue « Prix » ; message
    `product-error-price-changed` ; article archivé pendant sa modification ; échec de lecture des prix ; message d'échec de
    `getProduct` (toast, hors dialogue) ; boutons inactifs pendant une écriture **et pendant la relecture d'*Enregistrer*** ; message `product-error-reread-failed`
    de la relecture d'*Enregistrer* ; refus 400 du montant sous le champ avec le
    focus. *Les captures du **manuel** ne se font plus à la main* (D11 de l'Epic 77) : la ligne `produit-nouveau.png` reste sous
    `% TODO capture`, et les nouvelles captures s'y ajoutent en `% TODO capture` jusqu'au mécanisme de la 77-1b.
18. **Manuel FR** — `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, désignations **par titre**, jamais par ligne.
    **Forme** (`docs/manual/guide-de-redaction.md`) : phrases de **25 mots au plus** pour tout texte neuf ou retouché, étapes de
    20 mots au plus, **aucune mention de version, de numéro d'issue ni de décision** dans le corps ; le chapitre n'étant pas
    réécrit en trois parties, le texte neuf suit le guide pour la forme et se range en sous-sections neuves, **à confirmer à
    l'étape 0** (`docs/manual/README.md` : règle des trois parties, l. 12 ; garde G29 et `chapitres.txt`, l. 112-135). **Règles visibles à écrire**, une par puce :
    - **Création** : le type et sa liste ; le prix saisi est le premier prix de l'article, valable dès sa création ; la
      lecture du prix (virgule et apostrophe admises, `1.250` refusé comme ambigu, quatre décimales au plus, jamais négatif,
      au plus 1 000 000 000) ; la **proposition de TVA du loyer** (à la création seulement, seulement sans taux déjà choisi,
      seulement si un taux à 0 % est actif ; **repasser à un autre type ne remet pas l'ancien taux** ; aucun compte proposé
      selon le type) ;
    - **Modification** : la fiche n'a plus de champ prix ; elle montre le prix en vigueur aujourd'hui ; le prix se change par le
      bouton *Prix* ; **elle relit l'article à l'ouverture** (le prix d'aujourd'hui, même si la liste date de la veille) ; si elle
      ne peut pas lire l'article, elle ne s'ouvre pas et le dit ; un type non reconnu se lit « Autre (type non reconnu) » et reste
      inchangé tant qu'on ne touche pas au sélecteur ; un article archivé n'offre ni *Modifier* ni *Prix*, son historique n'est
      pas visible ; un article archivé pendant sa modification ne s'enregistre plus ; **un article modifié entre-temps par
      quelqu'un d'autre : l'enregistrement est refusé et la saisie est abandonnée** (formulaire remplacé par l'article relu,
      rien de ce qui a été tapé n'est enregistré, vérifier puis ressaisir) ; si la relecture échoue, le message le dit et l'on
      réessaie ; quand le prix change (à minuit, par exemple) sous une fiche ouverte, **l'enregistrement est refusé pour tous les rôles**, la
      fiche se recharge avec le prix à jour et l'on vérifie, puis ressaisit ; **le comptable qui s'est trompé de prix le jour de
      la création de l'article ne peut pas le corriger par l'écran : un administrateur retire l'entrée, puis en ajoute une** (Q2,
      branche retenue tant que le Project Lead ne tranche pas autrement) ;
    - **Les prix datés** : le prix en vigueur à une date est celui de l'entrée la plus récente au plus tard à cette date ; avant
      le premier prix, le premier prix ; le prix du jour est le prix en vigueur aujourd'hui ; la marque *En vigueur*, **placée
      sur la plus ancienne entrée quand toutes sont futures** ; le prochain prix annoncé se lit **dans la fenêtre *Prix*
      seulement**, non dans la liste ; la colonne *Prix* de la liste est le prix d'aujourd'hui ; *Type* est une colonne de la
      liste ;
    - **Ajouter un prix** : la date proposée est celle du jour **relue** par la fenêtre (une fenêtre ouverte au passage de minuit
      peut encore proposer la veille) ; une date déjà portée est refusée ; années 1000 à 9999 ; montant lu comme à la création ;
      **un comptable ajoute un prix daté d'aujourd'hui ou d'une date future, jamais d'une date passée** ; quand un ajout change
      le prix du jour : une date postérieure à l'entrée en vigueur et au plus égale à aujourd'hui le change, une date future ne
      le change pas, et si toutes les entrées sont futures une date antérieure à toutes le change ;
    - **Retirer un prix** : réservé à l'administrateur ; confirmation demandée ; la dernière entrée ne se retire pas ; retirer
      l'entrée en vigueur donne le prix de la précédente, ou, faute de précédente, celui de la plus ancienne entrée restante ;
      **corriger une entrée, c'est ajouter un prix à une autre date, puis retirer l'entrée fautive** ;
    - **Droits** : un utilisateur en lecture seule lit les prix et ne voit ni *Ajouter* ni *Retirer* ; le paragraphe **« Qui peut
      modifier les prix »** (posé par la 70-1c) se **réconcilie avec l'écran** : le comptable ne remplace pas le prix déjà fixé
      pour aujourd'hui (l'exception du jour de création vaut pour l'API, non pour l'écran) ; une clé d'API d'un administrateur se
      comporte comme un comptable ;
    - **Pendant une écriture** : les boutons d'écriture sont inactifs, « Fermer » est inactif, la croix disparaît, Échap et le clic extérieur sont sans effet jusqu'à la fin ; **la fiche *Modifier* de même, dès la relecture qui précède l'enregistrement** ;
    - **Un autre refus d'un ajout ou d'un retrait** : écrit dans la fenêtre ; la saisie reste ; l'historique est relu ; **un 409**
      (produit modifié entre-temps) : la saisie de la fenêtre est abandonnée comme celle de la fiche, la confirmation de
      retrait ouverte se ferme ; si la lecture des prix échoue, la fenêtre l'écrit et n'offre ni *Ajouter* ni *Retirer*, si
      celle des types échoue, le sélecteur ne propose que le type courant et l'enregistrement reste possible.
    **Texte périmé corrigé dans la même passe** (mêmes sections, **PDF aplati compris** : `pdftotext f.pdf - | tr '\n' ' ' |
    tr -s ' '`) : la ligne `\keshscreenshot{produit-nouveau.png}` garde son `% TODO capture` ; le texte de *Modification d'un
    produit* (« avec les mêmes champs et les mêmes règles ») devient faux et se réécrit. PDF non commités. **Seul le manuel FR**
    (DP9). **Le manuel d'administration et le chapitre des exports n'écrivent pas le nombre de tables** : rien à y changer, à
    **vérifier par `grep`** (`\b3[12]\b` près de « tables »).
19. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p kesh-i18n`, le test
    de l'AC-13, gate complet au push), **E2E complet** en local avant tout push de code et au dernier commit de code.

## Tâches / sous-tâches

- [x] **T0 — reprise et étape 0.** La 70-1a et la 70-1c sont fusionnées dans l'epic. **Base de départ** : la branche de l'epic
      telle qu'elle est (`main` v0.26.0 repris). **Étape 0 à rejouer** : (a) relire les sites de « Le code actuel » ; (b)
      `git diff --name-only origin/main...origin/epic/100-socle-interface-suite` : si l'Epic 100 est entré, voir le tableau des
      **recoupements** ; (c) lire `docs/manual/README.md` pour la forme d'une section neuve dans un chapitre non réécrit ;
      (d) **Q2** : la réponse du Project Lead ; la fiche est écrite pour la branche (i) (voir Q2). **Q1 est tranchée.** **Partage avec la
      70-1b-2** : les deux étendent `products.types.ts` et `products.api.ts` (`ProductResponse.priceDate`,
      `getProduct(id, priceDate?)`) ; la première fusionnée dans l'epic écrit ces ajouts, la seconde les reprend après avoir
      repris l'epic (DRY), sans les réécrire. **Les tests du client API appartiennent à la seule 70-1b-1** (AC-1). Les deux
      touchent aussi les quatre catalogues et `i18n-keys.test.ts` (`sitesTotal`, chacune dans son bloc, recompté après la
      fusion). Tests neufs dans des `describe` à part, en fin de fichier.
- [x] T1 — test rouge (AC-15).
- [x] T2 — types, client API, `product-prices.ts` (AC-1, AC-2).
- [x] T3 — la liste : `PageHeader`, `StatusBadge`, colonne Type, bouton « Prix », `formatPrice` (`product-helpers.ts` et son
      test, doc-comment compris), ligne retirée de `pastilles-inventory.test.ts` (AC-3).
- [x] T4 — « Modifier » : relecture, sans champ prix, type, refus et 409 (AC-4 à AC-6) ; **la relecture minimale avant le
      `PUT` (E6, Q1 tranchée : MU38 à MU40), le verrou de fermeture et l'ordre des gardes (MU47 à MU49)** ; la proposition du loyer (AC-11).
- [x] T5 — `ProductPricesDialog` : lecture, droits, ajout, retrait, refus (AC-7 à AC-10).
- [x] T6 — textes et catalogues (AC-14) ; « 32 tables » et sa garde (AC-13).
- [x] T7 — reprise des tests existants qui changent de sens (voir « Le code actuel », tests et E2E) ; E2E neuf (AC-12) ;
      mutations (AC-16).
- [x] T8 — recette visuelle (AC-17) ; manuel (AC-18) ; notes de version. **Contrôle de forme avant la revue** : sur le `.tex` neuf
      et sur le PDF aplati, aucune phrase de plus de 25 mots (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed
      's/\([.!?;:]\) /\1\n/g' | awk 'NF>25 {print NF": "$0}'`, restreint aux phrases neuves ou retouchées : sortie vide) ; et
      `grep -nEi '#[0-9]{3,}|\bversions?\b|\bDP?[0-9]+\b|décision|story|epic'` sur le texte neuf : **chaque occurrence se lit à la
      main**, le résultat se consigne au Dev Agent Record.
- [x] T9 — gates (AC-19).

## Recoupements avec les epics voisins (relevés le 2026-12-10)

| Epic ou story | Fichiers communs | Conduite |
|---|---|---|
| **Epic 100, 98-4** (tableau commun ; **close le 2026-12-09 dans `epic/100-socle-interface-suite`**, pas encore dans `main` ; `ui/table` existe déjà dans `main`) | `ui/gabarit.test-helper.ts`, `tableaux-inventory.test.ts` (« les tables ne font que raccourcir : un tableau neuf s'écrit avec `ui/table` »), catalogues, `i18n-keys.test.ts` | **Tranché** : la table des prix du dialogue, **neuve**, s'écrit avec `ui/table`, importé sous le nom `Table`, quel que soit l'ordre d'entrée des epics ; la liste des articles reste à la main (une ligne de `TABLES_A_LA_MAIN` à l'intégration). Rien n'est « repris » plus tard. Contrôler à l'étape 0 que `ui/table` est inchangé **dans `main`** (l'Epic 100 le modifie : `table-sort-head.svelte` neuf, `index.ts`, `p-2` devenu `px-2 py-1` ; les captures de la recette se refont après son entrée) ; l'import s'écrit sous la **forme exacte** `import * as Table from '$lib/components/ui/table'` (garde `tableaux-inventory.test.ts`, d). |
| **Epic 100, 98-5** (formulaire qui dit où corriger, `FormField`, `NativeSelect`) | catalogues, `i18n-keys.test.ts`, le fichier d'inventaire des `<select>` bruts, **à créer par la 98-5** (nom provisoire ; il n'existe ni dans `main` ni dans `epic/100`) | Déploiement aux articles **après** l'Epic 70 (E11). La page porte un `<select>` brut (taux de TVA) et en gagne **un second** (type) ; le dialogue « Prix » n'en porte aucun : **la ligne de la page passe à 2** si la 98-5 est entrée, sinon elle la reprend. Aucune dépendance de la story à ses composants. |
| **Epic 100, 98-7** (les erreurs restent à l'écran) | catalogues, `i18n-keys.test.ts` | Aucun fichier de production commun. **Règle suivie** : une erreur survenue dialogue ouvert s'écrit **dans** le dialogue (E6, E9) ; le seul `notifyError` neuf (E4) part **sans dialogue ouvert**. |
| **Epic 100, 98-6** (`DateInput`, champ de date suisse ; `backlog`, sortie vers la v0.27.0, même release que l'Epic 70) | garde des `type="date"` restants (inventaire par fichier), catalogues | `DateInput` n'est dans aucune branche : le dialogue « Prix » écrit `<input type="date">` à la main (E8). **La 98-6 reprend ce champ à son déploiement et inscrit `ProductPricesDialog.svelte` à l'inventaire de sa garde** ; à contrôler à l'étape 0 (`git diff --name-only origin/main...origin/epic/100-socle-interface-suite`) : si `DateInput` est entré, l'employer. |
| **Epic 99** (listes et contacts) | `carnet-d-adresses.tex` (sections *Contacts*), catalogues, `i18n-keys.test.ts` | Pas de recouvrement de section : conflit de texte seulement. `sitesTotal` recompté après chaque fusion (AC-14). |
| **Epic 80** (factures récurrentes, dépend de celui-ci) | produits, `products.types.ts` | Ne touche pas aux écrans des articles ; reprend les prix datés. |
| **70-1b-2** (la facture) | `products.types.ts`, `products.api.ts`, catalogues, `i18n-keys.test.ts`, `carnet-d-adresses.tex`/`facturation.tex` | T0. |
| **Epic 74, 74-4 (#1852, Beat)** | bulle « partout où un compte s'affiche », dont le compte du dialogue de l'article | Aucune branche visible sur `origin` au 2026-12-10 ; à recontrôler au développement (`git diff --name-only`). |

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal, **port 3701**, bases **`kesh_701`** et **`kesh_e2e_701`** (si la 70-1b-2 se
développe en même temps, elle prend d'autres ressources : port 3702, bases `kesh_702`). Montage Playwright :
`docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés,
`LANG=fr_CH.UTF-8` installée). Les consignes communes sont dans `docs/agents-orchestration.md`.

### Hors périmètre

- **Le verrou d'édition** d'un article : renvoyé à plus tard, issue **#1821** (milestone « Plus tard »).
- **La fusion automatique** des saisies après un 409 (le patron `companyEditConflict` de la société et des comptes bancaires) :
  écartée par DP15.
- **Le recalage avant chaque enregistrement** (DP17 du 2026-12-03) : remplacé par la **relecture minimale** d'*Enregistrer*
  (E6, Q1 tranchée), qui ne compare que le prix en vigueur.
- La facture : le sélecteur d'articles et le bouton « Prix du catalogue à cette date » (70-1b-2).
- Le contrat récurrent et la date de période (Epic 80) ; le prix propre au contrat (D7) ; un compte de produits proposé selon le
  type (DP8) ; les manuels DE, IT, EN (DP9).
- **#1340** (champs coupés par `maxlength`) : non retenue (DP10) ; le `maxlength={1000}` de la description reste.
- Les droits des autres gestes de la page (« Nouveau produit », « Modifier », « Archiver ») : DP13 ne vise que les deux boutons
  de la section Prix ; un utilisateur en lecture seule voit encore « Modifier », dont l'enregistrement est refusé par le serveur
  (comportement d'aujourd'hui).
- La migration des champs vers `FormField` (98-5, déploiement), du tableau **de la liste** vers `ui/table` (98-4 ; la table
  des prix du dialogue, neuve, l'emploie déjà) et de la pagination vers `Pagination` (#1525).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1c-droits-prix-serveur.md] (DP18 à DP23, F1 à F7, matrice des rôles)
- [Source: _bmad-output/implementation-artifacts/70-1b-prix-dates-ecrans.md] (fiche mère, découpée)
- [Source: _bmad-output/implementation-artifacts/89-7-article-taux-tva-inactif.md] (AC1 à AC4, AC7, AC10)
- [Source: frontend/src/routes/(app)/products/+page.svelte]
- [Source: docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex#Catalogue produits]

## Questions au Project Lead

- **Q1 — le `PUT` de la fiche porte un prix, et le jour peut changer sous une fiche ouverte : TRANCHÉE** (décision de
  l'orchestrateur du 2026-12-10, CLAUDE.md § *Les cas rares s'écrivent* : « ce qui protège les données se code toujours :
  les écrasements »). Le serveur exige `unitPrice` au `PUT` ; une fiche ouverte au passage de minuit tenait un prix périmé et un
  administrateur aurait remplacé en silence l'entrée du jour. **Option (a) retenue** : relecture minimale avant le `PUT`
  (E6), sans toucher au serveur (pas de sixième module) ; l'option (b), l'angle mort, est écartée. Seule reste une fenêtre de
  quelques millisecondes, écrite en angle mort. Un `unitPrice` facultatif au `PUT` (absent = inchangé) reste possible plus tard, en
  issue, si le Project Lead le veut ; il n'est pas retenu ici.
- **Q2 — corriger un prix saisi par erreur le jour de la création (conséquence à signaler).** Le serveur permet au comptable de
  remplacer le prix du jour le jour de la création (DP20) ; **plus aucun geste de l'écran** ne l'offre. Le comptable doit demander
  à un administrateur, qui, le jour même, ajoute un prix daté de la veille (ou d'une date passée), puis retire l'entrée fautive du jour : le prix corrigé porte cette date (revue P1 M1, P2 M1). **Deux branches** : *(i)* acceptée (**la fiche est écrite pour elle**) : le comptable demande à un
  administrateur (ajouter un prix daté de la veille, puis retirer l'entrée du jour), et le manuel le dit (AC-18) ; *(ii)* un geste de l'écran offre la correction au comptable le jour de
  la création : cela change la règle visible (DP20 et l'écran), ajoute un geste, ses tests et ses mutations, et sort de cette
  story (nouvelle fiche ou issue). *Recommandation* : (i) ; si l'usage la rend gênante, une issue plus tard. **Question
  ouverte, au Project Lead : ne pas la trancher dans la fiche.** *Aussi à lui proposer* : donner à **#881** le milestone `v0.27.0`
  (elle n'en porte aucun, alors que #1371 et #1832 portent `v0.27.0`) ; rien n'est écrit sur GitHub par cette fiche.

## Décisions du Project Lead

Inscrites telles quelles depuis la fiche mère (numérotation de la fiche mère conservée) :

- **DP4 (2026-12-02)** — Une facture datée avant le premier prix reçoit ce premier prix.
- **DP5 (2026-12-02)** — Un prix modifié dans la fiche du produit (`PUT /products/{id}`) vaut à partir d'aujourd'hui. Un prix
  futur ou passé se saisit dans la section des prix datés. *(Avec les deux dialogues, la fiche n'envoie plus que le prix en
  vigueur : le geste « modifier un prix » passe entièrement par le dialogue « Prix ».)*
- **DP7 (2026-12-02)** — La colonne `products.unit_price` reste ; son retrait est tracé par **#1833**.
- **DP8 (2026-12-02)** — Aucun compte de produits n'est proposé selon le type de produit.
- **DP9 (2026-12-02)** — Seul le manuel FR se met à jour dans ces stories.
- **DP10 (2026-12-02)** — La 70-1b retient **#881** et **#1371** ; **#1340** n'est pas retenue.
- **DP12 (2026-12-02)** — La marque « nouveau prix le <date> » figure sur la fiche de l'article seulement. *(Elle se lit dans le
  dialogue « Prix », E8.)*
- **DP13 (2026-12-02)** — « Ajouter un prix » et « Retirer » sont masqués pour un utilisateur en lecture seule, et une
  confirmation est demandée avant « Retirer ».
- **DP14 (2026-12-02)** — La proposition d'un taux de 0 % pour « Loyer » ne se fait qu'à la création d'un article.
- **DP15 (2026-12-03, numérotée par la fiche)** — **Simplifier et découper.** Pas de fusion automatique sur la fiche de l'article.
  Sur un 409 `OPTIMISTIC_LOCK_CONFLICT` d'un enregistrement, d'un ajout ou d'un retrait de prix : l'action est refusée et le
  dialogue reste ouvert ; l'article et son historique sont relus ; jamais de message de succès, jamais de fermeture. Le verrou
  d'édition est renvoyé à plus tard (**#1821**). La relecture à l'ouverture de « Modifier » est gardée.
- **DP16 (2026-12-03, option b, numérotée par la fiche)** — **La saisie est abandonnée après un 409** : le formulaire entier
  et la saisie de la section Prix sont remplacés par l'article et l'historique relus, la `version` relue devenant celle du
  dialogue ; message « L'article a été modifié entre-temps ; vos modifications n'ont pas été enregistrées. Vérifiez-le, puis
  ressaisissez-les. » ; relecture en échec : dialogue ouvert, message « réessayez », `version` inchangée.
- **Deux dialogues séparés (2026-12-03)** — « Modifier l'article » porte le nom, la description, le type, la TVA et le compte, et
  affiche **en lecture seule** le prix en vigueur, **sans champ prix** ; « Prix » porte l'historique, l'ajout, et le retrait pour
  l'administrateur. **Le recalage de DP17 du 2026-12-03 devient sans objet** ; le `PUT` exigeant un prix, une relecture minimale le
  remplace (E6, Q1 tranchée le 2026-12-10).
- **DP18 à DP23 (2026-12-03, fiche 70-1c)** — droits sur les prix : le comptable allonge l'historique (aujourd'hui ou futur, date
  libre) ; l'administrateur seul ajoute une date passée, remplace le prix du jour et retire une entrée ; une clé d'API agit
  comme un comptable ; le `PUT` est atomique.

## Notes de version

- La fiche d'un produit sépare deux fenêtres : **Modifier le produit** (nom, description, type, taux de TVA, compte de produit ;
  le prix en vigueur s'y lit, sans champ) et **Prix** (historique des prix datés, ajout, retrait). On y annonce un nouveau
  prix à une date future ; le prochain prix annoncé se lit dans la fenêtre *Prix*.
- Le prix d'un produit ne se modifie plus dans la fiche : il passe par la fenêtre *Prix*. Un comptable ajoute un prix daté
  d'aujourd'hui ou d'une date future ; **seul l'administrateur ajoute un prix daté d'une date passée et retire un prix**
  (avec confirmation). Un utilisateur en lecture seule ne voit ni *Ajouter* ni *Retirer*.
- Le catalogue montre le type de chaque produit ; la colonne Prix est le prix d'aujourd'hui, avec ses quatre décimales quand le
  prix en porte (un prix de 0.1250 ne s'arrondit plus à 0.13 à l'affichage).
- Choisir le type « Loyer » à la création d'un produit propose la TVA à 0 %.
- « Modifier » relit le produit, et « Enregistrer » le relit encore : un prix annoncé entré en vigueur depuis le chargement
  de la liste, ou pendant que la fiche est ouverte, n'est plus écrasé ; l'enregistrement est refusé et la fiche se recharge. Un
  produit modifié entre-temps par quelqu'un d'autre ne ferme plus le formulaire : l'enregistrement est refusé, le produit relu
  remplace la saisie, et l'on vérifie puis ressaisit.
- La page d'export annonce 32 tables, les prix des produits compris.
- Corrigé : le prix d'un produit ne se rouvre plus sous une forme tronquée ou rallongée (le champ n'existe plus en
  modification) (#881) ; un produit modifié entre-temps ne perd plus la saisie sans le dire (#1371).
- **2026-12-10 — revue de code close.** Tendance : P1 Opus 0/0/3/7 → P2 Sonnet 0/0/1/4 (MEDIUM né de la remédiation P1 : manuel contradictoire) → P3 ciblée Haiku (commit 4a9099248) 0/0/1/0. Reclassement par l'orchestrateur : le MEDIUM de P3 (« le comptable ne peut pas corriger un prix » faux de l'API, exception de création de `update`, défaut #1855 ouvert) devient une précision de texte — le manuel utilisateur décrit l'écran ; « à l'écran » ajouté aux deux phrases (l. 166 et 173 de `carnet-d-adresses.tex`), vérifié par grep, sans passe de plus (CLAUDE.md § LOW de texte). Prémisse du manuel vérifiée au code : `may_rewrite_prices` (`routes/products.rs` l. 437-439) réserve la date passée à l'administrateur connecté. Choix de produit de la correction du prix du jour (bouton « Remplacer ») posé au Project Lead ; s'il est retenu, il ouvre une boucle neuve. Restent : gate complet et E2E complet sur idefix.
- 2026-12-10 — **Story close.** Gate complet sur idefix, tête 6c6d9d0af, base remise à zéro par le script du serveur : gate-ci 7648 passés, 0 échoué ; E2E 691 passés, 7 échecs, tous de la KF-029 (`mode-expert.spec.ts:26`, `:41`, `onboarding-path-b.spec.ts:65`, `:92`, `onboarding.spec.ts:57`, `:77`, `:150`) ; journaux `kesh-gate-logs/idefix/20261210-041443-story_70-1b-1-fiche-article-prix-dates-tout/`. Revue de code close (P3 ciblée). Q12 (bouton « Remplacer » sur l'entrée du jour) reste posée à Guy ; retenue, elle ouvrira une story ou une boucle neuve. À l'intégration avec l'Epic 80 : l'export compte 34 tables (G32 compte depuis `TABLES_EXPORTEES`).

## Dev Agent Record

*(Développement du 2026-12-10, Opus 5.5, branche `story/70-1b-1-fiche-article-prix-dates`. Journaux : `kesh-gate-logs/e70/70-1b-1/`.)*

**Branche Q2 : (i).** Le comptable qui s'est trompé de prix le jour de la création demande à un administrateur d'ajouter un prix à une autre date, puis de retirer l'entrée fautive ; le manuel le dit ; la branche (ii) n'est pas implémentée. Q1 : option (a), relecture minimale d'*Enregistrer*, comme écrit.

**Étape 0 (T0).** (a) sites relus ; (b) `git diff --name-only origin/main...origin/epic/100-socle-interface-suite` : `ui/table` y change (`table-sort-head.svelte` neuf, `index.ts`, `table-cell`, `table-head`, `table-header`, `table-row`) ; aucun `DateInput` : le champ de date est écrit à la main, importé `import * as Table from '$lib/components/ui/table'` ; les captures se refont après l'entrée de l'Epic 100 ; (c) `docs/manual/README.md` lu : texte neuf en sous-sections neuves du chapitre non réécrit ; (d) Q2 ouverte, branche (i).

**Rouge d'abord (AC-15).** Premier commit `ec3cc7149` : 30 tests rouges sur 110 (`kesh-gate-logs/e70/70-1b-1/rouge-t1.log`) — AC-4 (article lu la veille, aucun `#form-price`), AC-5, AC-6, AC-11 de la page ; `ProductPricesDialog.test.ts` rouge par import manquant (AC-7 à AC-10, dont le 409 d'un ajout). Les tests du client API et de `product-prices.ts` étaient verts d'emblée (fonctions neuves, écrites avec leurs tests).

**Ce qui a tourné (résultats).**
- `npm run check` : 0 erreur (30 avertissements préexistants) ; `npm run lint-i18n-ownership` : PASS ; `npm run test:unit` : 427 fichiers, **7510 tests verts** ; `npm run build` : vert.
- `cargo fmt --all -- --check` : vert ; `cargo clippy -p kesh-api --tests -- -D warnings` : vert ; `cargo test -p kesh-api --test textes_coherents` : 50 verts, dont la garde neuve **G32** (nombre de tables des quatre catalogues et du repli de la page d'export contre `TABLES_EXPORTEES.len()`, sonde positive de l'extracteur) ; `cargo test -p kesh-i18n` : 43 verts. Gate complet (`gate-ci`, nextest) et E2E complet **non lancés** (à l'orchestrateur, idefix).
- **E2E local** (montage de `docs/testing.md`, port 3701, base `kesh_e2e_70_1b_1`, `LANG=fr_CH.UTF-8`) : les sept fichiers touchés ou voisins — `product-dated-prices.spec.ts` (neuf, 2 tests, axe sur le dialogue « Prix » compris), `montants-ambigus.spec.ts` (bloc « article, prix » reconverti), `products`, `product-revenue-account`, `products-vat-disabled`, `account-field-load-failure`, `export-global` : **34 passés, 0 échec** (`e2e-cible-final.log`). La suite complète n'a pas été jouée.
- **Mutations** (`mutations.py`, `mutations.log`) : 21 appliquées, restaurées par `git checkout` puis `touch`, **toutes rouges** — MU1, MU2, MU3, MU5, MU7, MU11, MU18, MU19, MU22, MU24, MU25, MU27, MU28, MU29, MU32, MU33, MU34, MU35, MU38, MU41, MU48. MU32 a d'abord survécu (la relecture réussie ferme déjà le panneau) : test ajouté (409 d'un retrait, relecture en échec), puis rouge. **Non jouées** (couvertes par un test, sans mutation) : MU4, MU6, MU8 à MU10, MU12 à MU17, MU20, MU21, MU23, MU26, MU30, MU31, MU36, MU37, MU39, MU40, MU42 à MU47, MU49.
- **Défauts trouvés en route** : l'axe a relevé deux `<th>` vides du tableau des prix (corrigé : texte `sr-only`) ; le dialogue « Prix » restait à `sm:max-w-sm` (`max-w-2xl` perd contre la classe de base à partir de 640 px ; corrigé en `sm:max-w-2xl`) ; les gardes de texte ont refusé « 9999 » dans un message et dans le manuel (lu comme un numéro de compte) et « schliessen » en de-CH (réservé aux panneaux) : reformulés.

**Recette visuelle (AC-17).** 19 captures, thème clair, base E2E de démonstration, dans `kesh-gate-logs/e70/70-1b-1/captures/` (script jetable conservé : `zz-captures-70-1b-1.spec.ts.txt`) : catalogue (colonne Type, bouton « Prix », `PageHeader`), « Modifier » avec prix en lecture seule, 409 « modifié entre-temps », prix changé sous la fiche, article archivé pendant la modification, TVA du loyer à la création, sélecteur réduit (types indisponibles), échec de `getProduct` (toast), dialogue « Prix » en administrateur, « Ajouter » inactif (date `0202`, montant `1.250`), date déjà portée, panneau de confirmation, 409 d'un ajout, 400 sous le montant, écriture en vol, dernière entrée, échec de lecture des prix, comptable (date passée), consultation. **Non capturés** : l'article au type non reconnu et l'article dont tous les prix sont futurs (l'article à prix tous futurs existe : un administrateur ajoute un prix futur, puis retire l'entrée du jour ; couverts par des tests Vitest), la marque « Taux désactivé » en `StatusBadge` (couverte par les tests de la 89-7, inchangés), le refus de relecture d'*Enregistrer* (test seul). Les captures se refont après l'entrée de l'Epic 100 (`ui/table`).

**Manuel (AC-18).** Seul `carnet-d-adresses.tex` change (aucun PDF commité) ; `make fr/user-manual.pdf` compile (3 passes, stable), la sortie lue par `pdftotext` ; contrôle de forme : aucune phrase neuve de plus de 25 mots, aucune occurrence de `#NNN`, `version`, `DP`, décision, story, epic dans le texte neuf. `grep` de « 31 » ou « 32 tables » dans `docs/manual/fr` : rien (le chapitre des exports et le manuel d'administration n'écrivent pas le nombre). Le paragraphe « Qui peut modifier les prix » est réconcilié avec l'écran.

**À l'orchestrateur.** Gate complet et E2E complet sur idefix ; recomptage de `sitesTotal` (4359 ici après la revue P1) après la fusion de la branche de release et de l'Epic 100 ; une ligne de `TABLES_A_LA_MAIN` (liste des articles) et le `<select>` de la 98-5 à l'intégration ; `unit-price.ts` (`unitPriceFieldValue`) n'est plus employé que par les factures ; **#881** et **#1371** se ferment avec la story, preuves : tests de l'AC-4 (lecture seule `0.1250`) et de l'AC-6 (409 sans fusion) ; milestone `v0.27.0` proposé pour #881.

**Réserve.** Les 28 mutations non jouées ci-dessus ne l'ont pas été faute de temps ; leurs tests existent. Le jeton de séquence de `ProductPricesDialog` (réouverture sur un autre article) est testé (AC-10), non muté.

## Change Log

- 2026-12-03 — née du découpage de la 70-1b le 2026-12-03 (signal de splitting déclaré au Project Lead, décision de
  simplifier : pas de fusion, verrou renvoyé à #1821). Rédigée par Opus depuis la fiche mère
  (`70-1b-prix-dates-ecrans.md`, à `6fc59a0d5`) et le rapport de sa validation P3 du 2026-12-03
  (`kesh-gate-logs/701/70-1b-validation-P3.md`, 0/0/1/11), dont elle reprend les correctifs qui tiennent encore :
  valeurs d'affichage des messages par `formatPrice` (E7, E8) ; garde de séquence à l'ouverture (E5, AC-5, N12) ;
  `base` pris de l'article relu, le repli de TVA en issue à proposer (E5) ; erreurs non classées de l'ajout et du
  retrait (E10, AC-9) ; date proposée = `priceDate` relue (E4, AC-4, N6) ; règles visibles et captures complétées
  (AC-16, AC-17). Le MEDIUM de cette passe (fusion après un 409 d'ajout, annonçant un succès) disparaît avec la
  fusion ; AC-6 prouve qu'un 409 d'ajout ne ferme jamais le dialogue et n'annonce jamais de succès (N15). Le cas d'une
  relecture d'enregistrement en échec est fermé par un refus (E7, N19). **Retirés** avec la fusion de #1371 :
  `companyEditConflict`, `conflictNotice`, `CompanyConflictNotice`, les normalisateurs canoniques et le modèle
  `bankAccountConflictValues`, les états `merged`, `changed` et `already-saved`, leurs tests et leurs mutations.
  Les étiquettes de findings repartent à zéro. AC, tests et mutations renumérotés depuis 1. **Borne de l'epic** : le
  découpage porte l'Epic 70 à sept stories, une de plus que la borne de six ; à arbitrer par le Project Lead.
  Statut `drafted`, en attente d'une validation P1 complète.
- 2026-12-03 — validation P1 (Opus) 0/2/5/10, remédiée ; décision (b) du Project Lead (DP16). Rapport :
  `kesh-gate-logs/701/70-1b-1-validation-P1.md`. **H1 et H2** réglés par DP16 : un 409 abandonne toute la saisie
  (formulaire, prix compris, et section Prix), remplacée par l'article relu ; E6, la justification d'E7, AC-6 (trois
  cas : prix non touché, TVA non touchée, saisie touchée) et AC-17 réécrits ; tout ce qui gardait la saisie retiré ;
  mutations N16b et N16c (« un champ de l'ancienne saisie survit au 409 », « le 409 adopte la `version` sans relire
  les champs »). Q9 sans objet. **M1** : recalage avant tout `PUT`, prix touché ou non, sur la `priceDate` tenue ou le
  prix du jour (E7, AC-7, N19b), (alors la question Q10, acceptée ensuite : DP17) ; fenêtre résiduelle écrite en angle mort. **M2** : jeton de
  dialogue pour toute écriture et sa suite, « Annuler » pendant le recalage, recalage sous `formSubmitting` (E5, E7,
  AC-7, AC-8, N19c à N19e, N20e). **M3** : règles du prix du jour réécrites depuis la règle du prix à une date (E4,
  E8, AC-8, AC-17). **M4** : une mutation par garde citée (N16d, N16e, N20d, N25 à N31). **M5** : repli de TVA tracé
  par #1854 (P2), comportement existant gardé (E5, Hors périmètre). **L1 à L10** appliqués : option « type non
  reconnu » jamais envoyée (E1, AC-2, N29) ; relecture archivée et confirmation fermée (E6, E9) ; assertions de
  l'AC-7 ; quatre règles ajoutées à l'AC-17 ; contrôle de forme de T8 ; repli de l'export dans la garde de l'AC-12 ;
  exercice retiré de l'AC-11 ; « compris » ; tests du client API propres à la 70-1b-1 (AC-1) ; `VALIDATION_ERROR`
  nommé (E10). Étiquettes de findings : H1-H2, M1-M5, L1-L10 de ce rapport. Passe suivante requise.
- 2026-12-03 — validation P2 (Sonnet) 0/0/3/7, remédiée. Rapport : `kesh-gate-logs/701/70-1b-1-validation-P2.md`.
  **M1** : une `version` relue différente au recalage applique E6 ; le message du jour est réservé à la `version`
  identique (E6, E7, AC-7, N18). **M2** : drapeau d'écriture unique `ecriture` (`aucune`, `recalage`, `envoi`) qui
  neutralise les quatre boutons d'écriture (E5, AC-7, N32, N32b). **M3** : AC-13 et T6 nomment
  `SITES_GABARIT_ATTENDUS`, le titre du test (11 préfixes, 13 sites) et `sitesGabarit` ; résolution par gabarit
  `product-type-${code}`. **L1** : Q10 devient DP17, réserves retirées. **L2** : E9 limité au corps valide, 400 par
  E10. **L3** : « Annuler » et Échap inactifs pendant l'envoi (E5, E7, AC-7, N33). **L4** : mutations N34 à N37 et
  test du jeton de la relecture d'un 409 (AC-6, AC-2). **L5, L6** : AC-17 et AC-16 complétés. **L7** : commande de
  comptage des mots écrite en T8, occurrences du grep relues à la main. Étiquettes de findings : M1-M3, L1-L7 de ce
  rapport. Passe suivante requise.
- 2026-12-10 — **réécriture sur `main` v0.26.0** (Sonnet 5.5 ; le Project Lead l'avait décidée le 2026-12-03, après la v0.23.1).
  **La validation repart de P1** (boucle neuve : le contenu change). Les étiquettes E1 à E12, AC-1 à AC-19, M1 à M37 sont
  **neuves** et ne renvoient pas à celles des rapports du 2026-12-03 (`kesh-gate-logs/701/70-1b-1-validation-P1.md`, `-P2.md`,
  qui restent des relevés datés). **Ce qui change** :
  1. **Deux dialogues séparés** (décision du 2026-12-03) : « Modifier le produit » sans champ prix, prix en vigueur en lecture
     seule (E3) ; « Prix » (`ProductPricesDialog`, E8) ; **retirés** : le champ prix en modification, `base` et le « prix
     touché », le recalage de DP17 (E7), le drapeau d'écriture à trois états, la fusion des états de jeton ; #881 disparaît avec
     le champ (E12), `unitPriceFieldValue` n'est plus employé.
  2. **Base `main` v0.26.0** : `openEdit` ne remplace plus le taux par `vatOptions[0]` (89-7 : champ vidé, avis, choix
     obligatoire, marque de la liste) et la règle `accountsLoaded` de la 89-8 bloque l'enregistrement : **gardées avec leurs
     tests**, jugées sur l'article **relu** (E4). L'encadré d'en-tête et les mentions « dépassé » de #1854 sont retirés.
  3. **Droits de la 70-1c (DP18 à DP23)** : « Retirer » réservé à l'administrateur ; le comptable ajoute une date d'aujourd'hui ou
     future et **ne peut pas ajouter une date passée** (bouton inactif et motif, `PRODUCT_PRICE_PAST_FORBIDDEN` en filet) ;
     `PRODUCT_PRICE_TODAY_LOCKED` reçoit son **message propre à l'écran** (E6) ; le tableau de matrice de la 70-1c est la
     référence (E8, E9, AC-7, AC-8).
  4. **Socle de l'interface (Epic 98)** : `PageHeader` (la page sort de `H1_A_LA_MAIN`), `StatusBadge` (« Taux désactivé »,
     « En vigueur »), `Amount` et `formatExactAmount` pour les montants (un prix à quatre décimales ne s'arrondit plus à
     l'affichage), jetons de couleur seulement (E1).
  5. **Recoupements avec l'Epic 100** : 98-5 (champs à la main, sous la forme que `FormField` reprendra ; ligne de la page à 2 dans
     l'inventaire des `<select>` bruts), 98-7 (les erreurs d'un dialogue s'écrivent **dans** le dialogue ; les `notifyError`
     qui doublaient le pied sont retirés), 98-4 (table des prix selon l'ordre d'entrée) ; Epic 99 (conflit de texte dans
     `carnet-d-adresses.tex`) : tableau « Recoupements ».
  6. **Confirmation du retrait** : un panneau dans le dialogue, non un dialogue imbriqué (le comportement d'Échap de deux
     dialogues `bits-ui` n'avait jamais été éprouvé, DP13 reste satisfaite).
  7. **Manuel** : Q8 levée (la 77-0 et la 77-1a sont dans `main`) ; le texte s'écrit dans `carnet-d-adresses.tex` ; le
     paragraphe « Qui peut modifier les prix » de la 70-1c se réconcilie avec l'écran ; la rubrique « Création d'un produit »
     (Nom, Description, Prix unitaire…) est reprise telle qu'elle est ; **le nombre de tables de l'export n'est plus écrit au
     chapitre réécrit** : seul le texte de la page d'export se corrige (AC-13), le manuel est à vérifier par `grep`.
  8. **Sites relus** : tous les numéros de ligne de « Le code actuel » sont ceux de `3c74e1dd0` ; `sitesTotal` 4114 → **4314**,
     `sitesGabarit` 12, 10 préfixes dynamiques (comptes vérifiés au code le 2026-12-10).
  9. **Deux conséquences à arbitrer**, signalées et non traitées (CLAUDE.md : signaler n'est pas traiter) : **Q1** (le `PUT` exige
     un prix : le jour qui change sous une fiche ouverte, voir E6) et **Q2** (plus de correction du prix du jour de création par
     un comptable à l'écran).
  Statut `ready-for-dev` à `sprint-status.yaml` ; **validation P1 à lancer** (première passe jamais ciblée, jamais Haiku ; le prompt
  nomme le manuel, PDF aplati compris, et exige les axes exercés et non exercés).

- 2026-12-10 — validation P1 (Opus) 0/1/2/9, remédiée. Rapport : `kesh-gate-logs/e70/70-1b-1/validation-p1.md`. **H1** : Q1
  tranchée par l'orchestrateur, option (a) : relecture minimale d'*Enregistrer* avant le `PUT` (E6, AC-6, M38 à M40, T4,
  manuel, note de version) ; le prix relu différent ne part pas, le formulaire se recharge comme sur un 409 ; `PRODUCT_PRICE_TODAY_LOCKED`
  devient le filet de la fenêtre de quelques millisecondes ; l'« angle mort » de Q1 est remplacé par cette seule fenêtre.
  **M1** : `formatPrice` ne « délègue » pas : E1 le dit au futur, repli brut gardé (le test l. 33 ne change pas), tâche T3,
  AC-3, mutation MU41, doc-comment à réécrire ; l'affichage à quatre décimales est un changement visible, dit en note de
  version. **M2** : la table des prix s'écrit avec `ui/table` (98-4 close le 2026-12-09) ; ligne du tableau « Recoupements »
  réécrite. **L1** `pastilles-inventory.test.ts` ; **L2** trois sites de `i18n-keys.test.ts` ; **L3** G29 et `chapitres.txt`
  au lieu de la garde « structure » ; **L4** mutations MU42 à MU46 ; **L5** `proposedVatRate` nullable ; **L6** #881 sans
  milestone : proposé au Project Lead (Q2), rien écrit sur GitHub ; **L7** E2E : changer le type et enregistrer ; **L8** bloc
  1.2340 de `montants-ambigus.spec.ts` reconverti ; **L9** règle de l'ancien taux écrite à l'AC-18. Q2 reste ouverte (deux
  branches écrites). Étiquettes de findings : P1-H1, P1-M1-M2, P1-L1-L9 de ce rapport. Passe suivante requise (Sonnet).
- 2026-12-10 — validation P2 (Sonnet) 0/0/2/7, remédiation. Rapport : `kesh-gate-logs/e70/70-1b-1/validation-p2.md`.
  **P2-M1** : « Modifier » se verrouille pendant la relecture et le `PUT` comme le dialogue « Prix » (`onOpenChange` ignoré tant
  que `formSubmitting` : Échap, croix, clic extérieur, « Annuler » ; l'erreur s'écrit dans le dialogue) ; angle mort corrigé
  (E6, E8, AC-6, MU47 à MU49). **P2-M2** : recoupement 98-6 (`DateInput` absent de `main` et de `epic/100`) : `<input type="date">`
  gardé, la 98-6 le reprend et l'inscrit à sa garde (E8, Recoupements). **P2-L1** angle mort à deux causes ; **L2** `formatPrice`
  en E12, import de `hasSubCentime` nommé ; **L3** mutations renommées MU1 à MU49 (les findings gardent M/L, préfixés P1-/P2-
  quand ils se croisent) ; **L4** `ui/table` inchangé dans `main`, import exact ; **L5** inventaire des `<select>` « à créer par la
  98-5 » ; **L6** validation du prix à la création seulement, gardes avant relecture, archivé prime (E6, AC-6) ; **L7** deux
  captures ajoutées (AC-17). Étiquettes de findings : P2-M1-M2, P2-L1-L7 de ce rapport. Passe suivante requise (Opus).
- 2026-12-10 — validation P3 (Opus) 0/0/1/5, remédiation ; **recyclage déclaré (M1 né du correctif P2)**. Rapport :
  `kesh-gate-logs/e70/70-1b-1/validation-p3.md`. **M1** : le verrou de fermeture ne repose plus sur `onOpenChange` (une
  notification, non un veto) mais sur le patron du dépôt : `Dialog.Root bind:open` et, sur `Dialog.Content`,
  `escapeKeydownBehavior` / `interactOutsideBehavior` à `'ignore'`, `showCloseButton={false}` pendant l'envoi, « Annuler » /
  « Fermer » `disabled` (réf. `DeleteBankImportAction.svelte` l. 122-133, `WriteOffDialog`) ; E6, E8, AC-6, AC-9, AC-18, MU28, MU48.
  **L1** : angle mort réduit à la seule cause « minuit » (l'ajout concurrent est fermé par la `version`). **L2** : les entrées
  passées du Change Log retrouvent leur texte d'origine (M1 à M37, M38 à M40) ; **correspondance** : les étiquettes de mutation
  **M1 à M49 des entrées antérieures au 2026-12-10 (P2) valent MU1 à MU49** dans le corps et dans cette entrée vivante. **L3** : refus
  du montant négatif nommé (E8 (b), AC-8), clés `products-prices-amount-negative` / `-amount-invalid` (AC-14) sous le préfixe
  autorisé à `features/products/`. **L4** : en-tête de statut. **L5** : l'ouverture d'un autre dialogue avance le jeton de « Modifier »
  (E4). Étiquettes de findings : P3-M1, P3-L1 à L5 de ce rapport. Passe suivante requise (Sonnet).
- **2026-12-10 — validation close (boucle neuve ouverte par la réécriture sur main v0.26.0).** Tendance : P1 Opus 0/1/2/9 → P2 Sonnet 0/0/2/7 → P3 Opus 0/0/1/5 → P4 ciblée Haiku (commit d04abbc8b) 0/0/0/0. Recyclage déclaré au Project Lead en P3 (M1, mécanisme de verrou né du correctif P2), corrigé par le patron existant du dépôt. Axes non exercés de P4 repris par l'orchestrateur (bits-ui, manuel) : sans finding. Q2 reste ouverte au Project Lead (le développement suit la branche (i) tant qu'elle n'est pas tranchée).
- 2026-12-10 — développement (Opus 5.5) : rouge puis vert, 21 mutations rouges, contrôles locaux verts ; gate complet et E2E complet à l'orchestrateur ; statut `review`. Voir le Dev Agent Record.
- 2026-12-10 — revue P2 (Sonnet) 0/0/1/4, remédiation (texte et tests seulement) : manuel § « Qui peut modifier les prix » et § « Refus et échecs », fiche (E8, Q2), commentaire de `sitesTotal`, test de la relecture de liste au 409, `mutations.log` (MU32 rejouée).
- 2026-12-10 — revue P1 (Opus) 0/0/3/7, remédiation ; M1 : texte corrigé, choix de produit posé au Project Lead. M2 : le refus serveur du dialogue « Prix » s'efface à la saisie. M3 : tests du 409 (trois cas) et du clic extérieur. L1, L2, L3, L4, L5, L6 corrigés ; L7 (vocabulaire et mise en page, cosmétique) reste, voir le rapport.
