# Story 70-1b-1 : la fiche d'un article — type, prix datés, droits

Status: drafted

*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
En attente d'une validation P1 complète.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**, **D6**, **D8**. Issues : **#1832**,
au service de **#223** ; **#881** et **#1371** retenues (DP10). **Dépend de la 70-1a** (migration, règle du prix à une
date, routes), close et fusionnée dans `epic/70-factures-recurrentes`. **Indépendante de la 70-1b-2** (la facture) :
les deux partagent le client API des articles (T0). **Dépend aussi, pour son manuel, de l'Epic 77** (Q8, **sous
réserve de l'arbitrage du Project Lead**) : elle se développe **après** l'entrée de la 77-1a et de la 77-0.

## Story

En tant que comptable,
je veux voir et tenir sur la fiche d'un article son **type** et ses **prix datés**,
afin d'annoncer en décembre le loyer de janvier sans toucher aux prix déjà en vigueur.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes de l'écran, quatre locales ; seuls les catalogues `.ftl` changent),
`frontend/src/lib/features/products` avec `routes/(app)/products` (le domaine des articles), et, pour le seul texte
« 32 tables » (AC-12), `routes/(app)/export`. La garde de l'AC-12 est un test de `kesh-api`, sans code de production.
Borne de cinq respectée.

## Le code actuel (lu à `epic/70-factures-recurrentes` = `e23c3e9ad` — v0.23.0 et 70-1a)

*Les numéros de ligne sont ceux de cette base ; ils se relisent au développement (les désignations par titre ou par
nom de fonction font foi).*

- **Écran du catalogue** `frontend/src/routes/(app)/products/+page.svelte` (865 lignes) : tableau (nom, description,
  prix, TVA, actions ; l. 579-608), dialogue de création et de modification (l. 674 et suivantes) avec nom,
  description (`maxlength={1000}`, l. 707), prix, TVA, compte de produit ; `openEdit` (l. 303) remplit le formulaire
  depuis l'élément de `products` chargé avec la liste, remet le prix à deux décimales par
  `fixed.replace(/(\.\d{2})0+$/, '$1')` (l. 312, **#881**) et remplace un taux de TVA absent des options actives par
  `vatOptions[0]` (l. 317-319) ; le `PUT` envoie `version: editing.version` (l. 439) ; sur 409
  `OPTIMISTIC_LOCK_CONFLICT`, le formulaire se ferme et la saisie est perdue (l. 451-456, **#1371**) ; « Modifier »
  n'est offert qu'aux articles actifs (l. 631, `{#if p.active}`) ; la page ne lit aucun rôle (`authState` absent) ;
  confirmation d'archivage de premier niveau (l. 819) ; dialogue « Conflit de version » de l'archivage (l. 494-497).
- **Client API et types** : `frontend/src/lib/features/products/products.api.ts`, `products.types.ts`
  (`ProductResponse`, `ListProductsQuery`, `CreateProductRequest` et `UpdateProductRequest` l. 39-64 — sans date ni
  type), `product-helpers.ts` (`formatPrice`).
- **Serveur (70-1a)** : `repositories/products.rs`, fonction `update` (l. 641-650) : la garde d'archivage passe
  **avant** la `version` (409 `ILLEGAL_STATE_TRANSITION`) ; l'entrée du jour n'est écrite que si le prix diffère de
  celui du jour (l. 703-713, `ON DUPLICATE KEY UPDATE`) ; `lock_product_for_price_in_tx` vérifie l'archivage, puis la
  `version`, puis le décompte des entrées ; `FIND_BY_ID_SCOPED_SQL` (l. 59) ne filtre pas `active` (`getProduct` d'un
  article archivé rend 200). Un 422 sur une date (`dates_recues.rs`) est rendu en texte : `parseErrorResponse` en
  fait `UNKNOWN_ERROR`.
- **Tests Vitest** : le mock de `products.api` de `products-page.test.ts` (l. 49-54) n'exporte que `listProducts`,
  create, update et archive ; l. 284-296 éditent le prix d'un article existant (`#form-price`).
- **Lecture des montants** : `classifyPriceInput` et `normalizePriceInput` (déjà employés par la page) ;
  `unitPriceFieldValue` (`features/invoices/unit-price.ts`) ; `isAmbiguousThousands`
  (`shared/utils/amount-ambiguity.ts` l. 38-43). **Dates** : `estDateStockable` (`shared/utils/date-filtre.ts`
  l. 19-25 : format, année ≥ 1000, date réelle). **Droits** : patron `canWrite` d'`OpenItemsScreen.svelte`
  (l. 107-108, `authState.currentUser?.role`).
- **i18n** : `i18n-keys.test.ts` (`frontend/src/lib/shared/`) : `sitesTotal: 4114` (l. 1376), `MOTIFS_DYNAMIQUES`,
  `CARDINALITES` (l. 1500), `sitesGabarit` ; `frontend/scripts/lint-i18n-ownership.js` (`keyBelongsToFeature`,
  l. 184) : dans `features/products`, une clé `product-…` n'appartient pas à la feature `products`.
- **Page d'export** : le texte dit « 31 tables » dans les quatre catalogues (`fr-CH` l. 2743, `it-CH` l. 2649, et la
  même clé en `de-CH` et `en-CH`) et dans le repli de `routes/(app)/export/+page.svelte` (l. 76) ; la clé est lue par
  `vocabulaire-analytique.test.ts` (l. 52) ; l'export global compte 32 tables depuis la 70-1a (`TABLES_EXPORTEES`,
  public).
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Catalogue produits*, *Création d'un produit*. **Avant l'Epic
  77** : la 77-1a réécrit `\section{Facturation QR Bill}` et la 77-0 découpe le manuel par chapitre (Q8). Les sections
  se désignent **par leur titre**, jamais par une ligne.
- **E2E** : `frontend/tests/e2e/products.spec.ts`, `product-revenue-account.spec.ts`.

## Décisions de la fiche

- **E1 — le type.** Dans le dialogue, une liste lue par `GET /api/v1/product-types`, libellés i18n
  `product-type-<code>`. Un code inconnu (écrit par une version plus récente) s'affiche par une option propre,
  « Autre (type non reconnu) », pour ne pas se confondre avec le vrai « Autre ». Tant que l'utilisateur ne touche pas
  le sélecteur, `productType` est **omis** du `PUT` (absent = inchangé, 70-1a AC-10 ; renvoyer le code serait refusé,
  400 `PRODUCT_TYPE_UNKNOWN`).
- **E2 — le champ prix reste en modification (DP5).** Pré-rempli du prix en vigueur aujourd'hui, avec l'aide « vaut
  à partir d'aujourd'hui ; pour une autre date, utilisez la section Prix ». Un prix déjà annoncé à une date future
  est rappelé sous le champ : « nouveau prix le <date> », le **plus proche** des prix futurs (DP12) ; sans prix futur,
  aucun rappel.
- **E3 — #881 (DP10).** La valeur du serveur (`DECIMAL(19,4)`) entre dans le champ par `unitPriceFieldValue` au lieu
  de `fixed.replace(/(\.\d{2})0+$/, '$1')` : la forme la plus courte, deux décimales au moins (`0.1250` → `0.125`,
  `1000.1230` → `1000.123`, `100.0000` → `100.00`), **sauf** si cette forme serait refusée comme ambiguë par
  `classifyPriceInput` : `33.3330` garde alors ses quatre décimales, sans quoi l'article ne se réenregistrerait pas.
  Les montants **affichés** (tableau, section Prix, messages) gardent `formatPrice` ; `unitPriceFieldValue` ne sert
  qu'au **champ**.
- **E4 — la section Prix.**
  - Tableau des prix datés (date de validité, montant). Le prix **en vigueur aujourd'hui** est marqué, aujourd'hui
    étant la `priceDate` rendue par le serveur ; si toutes les entrées sont futures, la marque est sur la plus
    ancienne (DP4).
  - **Ajouter un prix** : date et montant. La date proposée est la **`priceDate` de la dernière relecture** de
    l'article (le jour de Zurich), jamais `todayLocal()` ; ce choix par défaut est celui de la fiche. « Ajouter » est
    **inactif** tant que `validFrom` n'est pas stockable (`estDateStockable` : vide, incomplète comme `0202`, hors
    des années 1000 à 9999), le motif dit sous le champ.
  - **Le montant de l'ajout se lit comme le champ prix** : `classifyPriceInput` et `normalizePriceInput` (DRY), le
    même message sous le champ. `1.250` est refusé comme ambigu ; `1'250` et la virgule sont admis ; quatre décimales
    au plus. « Ajouter » reste inactif tant que le montant est vide, illisible ou ambigu ; ce qui part au serveur est
    la valeur normalisée, jamais la saisie brute.
  - **Retirer**, par ligne, désactivé sur la dernière entrée, son motif dit par un texte relié en `aria-describedby`
    (non une infobulle). Le serveur vérifie la `version` avant le décompte : `PRODUCT_PRICE_LAST_ENTRY` n'est **pas
    joignable depuis l'écran** ; son traitement reste défensif.
  - **Confirmation avant « Retirer » (DP13)** : un dialogue **imbriqué** dans celui de l'article nomme l'entrée
    (date formatée par `formatSwissDate`, montant par `formatPrice`). « Annuler » et Échap ne ferment **que** la
    confirmation ; seul « Retirer » du dialogue appelle `removeProductPrice`.
  - **Droits (DP13)** : « Ajouter un prix » et « Retirer » sont **absents du DOM** pour le rôle `Consultation` ;
    affichés pour `Admin` et `Comptable`, selon le patron `canWrite`. Le tableau des prix reste lisible. Le serveur
    refuse déjà ces écritures (`comptable_routes`, 70-1a AC-10).
- **E5 — ouvrir « Modifier » relit l'article.** `openEdit` ne remplit pas le dialogue depuis l'élément de
  `products`, chargé une seule fois et possiblement périmé (un onglet resté ouvert la veille d'un prix annoncé).
  - Il relit l'article (`getProduct(id)`, sans `priceDate` : le jour de Zurich) **et** son historique
    (`listProductPrices`) avant d'ouvrir. Le prix du champ, la `version` tenue et la `priceDate` de la marque « en
    vigueur » viennent de cette lecture ; l'élément de `products` est remplacé par l'article relu.
  - **Garde de séquence** : chaque ouverture porte un jeton ; une réponse dont le jeton n'est plus le dernier est
    ignorée. L'article et son historique viennent de la **même** ouverture : deux clics rapides sur « Modifier » de
    deux lignes n'ouvrent que la seconde, jamais un mélange.
  - `getProduct` en échec : le dialogue ne s'ouvre pas, un message le dit ; rien n'est rempli depuis une donnée
    possiblement périmée. Article relu **archivé** (`active = false`) : le dialogue s'ouvre dans l'état « archivé »
    (E9). `listProductPrices` en échec : E10.
  - **`base`** : le prix de l'article **relu**, sous la forme `unitPriceFieldValue`, sert de référence au jugement
    « touché ». Il vient de l'article relu, non du formulaire : le repli de TVA d'`openEdit` (`vatOptions[0]`) ne s'y
    recopie pas. Ce repli, qui change le taux sans signe à l'enregistrement, est antérieur à la story et hors de son
    périmètre : **issue P3 à proposer** au Project Lead (non ouverte par la fiche).
  - **Touché** : le prix est touché quand `normalizePriceInput(champ)`, comparé en `Big`, diffère de `base`.
    `1'250.00` ou `1250,00` retapés pour un `base` de `1250.00` ne sont pas touchés ; un texte illisible ou ambigu
    l'est. Ce n'est pas un drapeau de geste : un prix retapé puis remis n'est pas touché.
- **E6 — un 409 `OPTIMISTIC_LOCK_CONFLICT` est refusé simplement (DP15, #1371).** Aucune fusion automatique. Sur un
  tel 409 d'un **enregistrement**, d'un **ajout** ou d'un **retrait** de prix :
  - l'action est refusée, le dialogue **reste ouvert** ;
  - l'article et son historique sont relus (`getProduct`, `listProductPrices`), avec la garde de séquence d'E5 ;
  - la saisie est **gardée** dans les champs : ceux du formulaire de l'article et ceux de la section (date et
    montant) ;
  - un message dit « L'article a été modifié entre-temps ; vérifiez et recommencez », dans une région vive
    `role="status"` présente dès l'ouverture et vide jusque-là ;
  - la `version` tenue devient celle de la relecture ; `base` prend le prix relu ; la section Prix et sa marque
    suivent la relecture ; l'élément de `products` est remplacé ;
  - **jamais** de message de succès, **jamais** de fermeture.
  Si la relecture échoue (réseau, ou 404), le dialogue reste ouvert avec la saisie et le message « réessayez » ; la
  `version` n'avance pas, et l'essai suivant repart en 409 puis relit. Le dialogue « Conflit de version » reste pour
  l'archivage, hors de #1371. Le champ prix gardé peut différer du prix relu : il compte alors comme touché, et
  l'enregistrement suivant l'écrit à partir d'aujourd'hui ; c'est pourquoi le message demande de vérifier.
- **E7 — recalage à l'enregistrement.** Un dialogue ouvert à cheval sur minuit enverrait l'ancien prix après qu'un
  prix annoncé est entré en vigueur ; l'entrée du jour du `PUT` (70-1a F5) l'écraserait sans signe.
  - À « Enregistrer », **si le prix n'est pas touché**, l'écran relit l'article (`getProduct`) avant le `PUT`.
  - Si le prix du jour relu diffère de `base`, **l'enregistrement s'arrête** : le champ prix et `base` prennent le
    prix relu, la section Prix et sa marque sont rechargées, et un message dit « Le prix du jour a changé pendant
    votre saisie (<prix formaté>) ; vérifiez et enregistrez de nouveau ». La `version` tenue **ne change pas** : si un
    collègue a aussi changé le nom ou la TVA, l'enregistrement suivant part en 409 (E6), au lieu de rétablir en
    silence les anciennes valeurs.
  - Si le prix relu est égal à `base`, le `PUT` part avec la `version` tenue.
  - Si la relecture **échoue**, l'enregistrement est **refusé** avec « Impossible de vérifier le prix du jour ;
    réessayez » : aucun écrasement possible faute de lecture.
  - Article relu archivé : état « archivé » (E9).
  - Si le prix est touché, la saisie part telle quelle, sans relecture : c'est un geste de l'utilisateur, à partir
    d'aujourd'hui (DP5).
- **E8 — après un ajout ou un retrait réussi**, l'écran remplace l'article tenu par le dialogue **et l'élément de
  `products`** par l'article rendu (nouvelle `version`, prix du jour) et recharge la section. Sans quoi le `PUT`
  suivant partirait en 409, et un « Archiver » après « Annuler » aussi. Si le prix n'est pas touché, le champ prend
  le `unitPrice` rendu : sinon l'enregistrement écrirait l'ancien prix à la date du jour et remplacerait celui qu'on
  vient d'ajouter (70-1a F5). S'il est touché, la saisie est gardée et, **si le prix du jour rendu diffère de
  l'ancien `base`**, un avis dit « Votre prix sera enregistré à partir d'aujourd'hui ; le catalogue donne <prix
  formaté par `formatPrice`> ». Un prix annoncé à une date future ne change pas le prix du jour et n'appelle aucun
  avis. Dans tous les cas `base` prend le prix rendu.
- **E9 — un article archivé entre-temps.** Le `PUT`, l'ajout et le retrait rendent 409 `ILLEGAL_STATE_TRANSITION`
  (garde d'archivage avant la `version`), non `OPTIMISTIC_LOCK_CONFLICT`. L'écran le traite à part : dialogue ouvert,
  message « Cet article a été archivé ; il ne se modifie plus », saisie visible, « Enregistrer », « Ajouter un prix »
  et « Retirer » neutralisés, liste rechargée (`loadProducts`). Même état à l'ouverture (E5) et au recalage (E7). Un
  article archivé n'offre pas « Modifier » : son historique n'est pas visible à l'écran (dit au manuel).
- **E10 — refus et échecs, par `err.code`.**
  - `PRODUCT_PRICE_DATE_TAKEN` et `PRODUCT_PRICE_LAST_ENTRY` : message du serveur sous le champ (ou sous la ligne),
    saisie de la section gardée, aucune relecture.
  - Refus 400 sur le prix (borne, décimales) : sous le champ du montant, saisie gardée.
  - `OPTIMISTIC_LOCK_CONFLICT` : E6. `ILLEGAL_STATE_TRANSITION` : E9.
  - **Toute autre erreur** de l'ajout ou du retrait (`UNKNOWN_ERROR`, dont le 422 rendu en texte ; 404 d'un article
    ou d'une entrée introuvable ; réseau) : message dans la section, saisie gardée, historique relu
    (`listProductPrices`) ; ni fermeture ni succès.
  - `listProductPrices` en échec à l'ouverture : message dans la section, sans « Ajouter un prix » ni « Retirer » ;
    le reste du dialogue reste utilisable. `listProductTypes` en échec : le sélecteur ne propose que le type courant
    (ou « Autre » à la création, le serveur prenant `other` par défaut). Aucun des deux n'empêche d'enregistrer.
- **E11 — le tableau du catalogue** gagne la colonne **Type** (les `colspan="5"` des lignes vide et de chargement,
  l. 613 et 616, passent à 6) ; la colonne **Prix** est le prix en vigueur aujourd'hui. Le rappel du prix à venir est
  **sur la fiche seulement** (DP12) : la liste de la 70-1a ne rend pas le prochain prix, et un `GET …/prices` par
  ligne serait un N+1.
- **E12 — la proposition du type, à la création seulement (DP14).** Dans le dialogue de **création**, choisir
  « Loyer » **propose** le taux rendu par `GET /api/v1/product-types` (`proposedVatRate`), retrouvé parmi les taux
  **actifs** en `Big`, si l'utilisateur n'a pas déjà choisi un taux dans ce dialogue (drapeau `vatTouched`). Un avis
  le dit (« proposé pour un loyer : TVA exclue, art. 21 LTVA, sauf option ») ; le champ reste modifiable. Aucun taux
  à 0 % actif : rien n'est proposé, pas d'avis. `vatTouched` est remis à `false` à chaque `openCreate` (les `$state` de
  la page survivent à la fermeture du dialogue, l. 285-300). Repasser à un autre type ne remet pas l'ancien taux.
  **En modification**, changer le type ne touche jamais au taux et n'affiche pas l'avis. **Aucun compte de produits
  n'est proposé selon le type** (DP8).

## Critères d'acceptation

1. **Types et client API** : `ProductResponse` gagne `productType` et `priceDate` (la date **demandée**, 70-1a F8) ;
   `getProduct` gagne `priceDate?` ; nouvelles fonctions `listProductPrices` (réponse `[{ id, validFrom, unitPrice
   }]`), `addProductPrice`, `removeProductPrice`, `listProductTypes` ; `CreateProductRequest` et
   `UpdateProductRequest` gagnent `productType?`, **facultatif** contre la convention du fichier, justifié en
   doc-comment (absent = inchangé ; le code inconnu doit pouvoir être omis). Tests Vitest de la chaîne de requête
   (`priceDate` présent, absent). Le mock de `products.api` de `products-page.test.ts` est étendu (`getProduct`,
   `listProductTypes`, `listProductPrices`, `addProductPrice`, `removeProductPrice`). Partage avec la 70-1b-2 : T0.
2. **Type (E1)**, Vitest : liste lue du serveur ; code inconnu affiché « Autre (type non reconnu) » et **absent du
   corps du `PUT`** tant que le sélecteur n'est pas touché ; sélecteur touché → le code choisi part.
3. **Champ prix et #881 (E2, E3)**, Vitest :
   - prix modifié → `updateProduct` reçoit le nouveau `unitPrice` ; inchangé → la même valeur ; aide « vaut à partir
     d'aujourd'hui » présente ;
   - un article à deux prix futurs affiche « nouveau prix le <date> » du **plus proche** ; sans prix futur, aucun
     rappel ;
   - `openEdit` d'un article à `0.1250` → champ `0.125` ; `1000.1230` → `1000.123` ; `100.0000` → `100.00` ;
     `33.3330` → `33.3330`, et l'enregistrement sans retouche part sans refus du champ.
4. **Section Prix (E4)**, Vitest :
   - marque du prix en vigueur à la `priceDate` du serveur ; toutes futures → marque sur la plus ancienne ;
   - « Ajouter un prix » propose la `priceDate` relue (mock rendant une date distincte du jour de l'horloge simulée,
     pour que `todayLocal()` ne passe pas) ;
   - `validFrom` vide ou `0202` → « Ajouter » inactif, motif sous le champ, aucun appel ;
   - montant `1.250` → inactif, message d'ambiguïté, aucun appel ; `1'250` et `1250,50` → `addProductPrice` reçoit
     `1250` et `1250.50` ; cinq décimales ou texte illisible → inactif ;
   - « Retirer » désactivé sur la dernière entrée, motif relié par `aria-describedby` ;
   - confirmation : « Retirer » ouvre le dialogue qui nomme l'entrée ; « Annuler » → `removeProductPrice` jamais
     appelé ; Échap ferme la seule confirmation (le dialogue de l'article reste ouvert) ; confirmer → appelé une fois,
     avec l'`id` de l'entrée et la `version` tenue ;
   - droits : `authState` mocké en `Consultation` → ni « Ajouter un prix » ni « Retirer » dans le DOM, tableau des
     prix présent ; en `Comptable` et en `Admin` → présents.
5. **Ouverture (E5)**, Vitest :
   - **article lu la veille** : liste chargée avec le prix A ; le serveur rend B ; « Modifier » appelle `getProduct`
     et `listProductPrices`, le champ porte B ; « Enregistrer » sans toucher au prix envoie B et la `version` relue ;
   - **réponses inversées** : « Modifier » sur l'article 1 puis sur l'article 2, les réponses du premier résolues
     **après** celles du second (promesses différées) → le dialogue montre l'article 2 et son historique, jamais
     ceux de l'article 1 ;
   - `getProduct` en échec → dialogue fermé, message ; `getProduct` rend `active = false` → état « archivé » ;
   - « touché » : `1'250.00` ou `1250,00` retapés pour un `base` de `1250.00` → non touché ; retapé puis remis → non
     touché.
6. **Refus simple d'un 409 (E6)**, Vitest :
   - **enregistrement** : `updateProduct` rejette `OPTIMISTIC_LOCK_CONFLICT` → dialogue ouvert, `getProduct` et
     `listProductPrices` rappelés, champs du formulaire gardés tels que saisis, message « modifié entre-temps »
     présent, aucun message de succès ; l'enregistrement suivant envoie la `version` relue ; le dialogue « Conflit de
     version » ne s'ouvre pas ;
   - **ajout** : `addProductPrice` rejette `OPTIMISTIC_LOCK_CONFLICT` → le dialogue **ne se ferme jamais**, **aucun
     message de succès** n'est émis (ni toast ni texte de réussite), la date et le montant saisis restent dans les
     champs, l'historique est relu, le message est présent, et le `addProductPrice` suivant envoie la `version`
     relue ; **même cas** lorsque l'article relu porte exactement les valeurs du formulaire (la situation qui, dans
     une fusion, se lirait « déjà enregistré ») : rien ne change, toujours ni fermeture ni succès ;
   - **retrait** : `removeProductPrice` rejette `OPTIMISTIC_LOCK_CONFLICT` → même traitement, l'entrée n'est pas
     retirée de la liste sans relecture ;
   - relecture en échec après le 409 → dialogue ouvert, saisie gardée, message « réessayez ».
7. **Recalage à l'enregistrement (E7)**, Vitest :
   - dialogue ouvert avec A, `getProduct` rend B à l'enregistrement, prix non touché → **aucun `updateProduct`** ;
     le champ porte B, le message « le prix du jour a changé » paraît avec B formaté, la section Prix est rechargée et
     la marque suit la `priceDate` relue ; « Enregistrer » de nouveau → `updateProduct` reçoit B ;
   - même cas, `getProduct` rend aussi `version` + 1 → le second enregistrement envoie la **`version` tenue par le
     dialogue**, non celle de la relecture ;
   - `getProduct` en échec à l'enregistrement, prix non touché → **aucun `updateProduct`**, message « réessayez » ;
   - prix **touché** → aucune relecture, la saisie part telle quelle.
8. **Après un ajout ou un retrait (E8)**, Vitest : le `PUT` suivant envoie la nouvelle `version` (après un ajout comme
   après un retrait) ; un prix du jour ajouté puis le formulaire enregistré sans toucher au prix renvoie le prix
   ajouté ; prix touché puis ajout d'un prix du jour → saisie gardée et avis, montant formaté par `formatPrice` ; prix
   touché puis ajout d'un prix futur → aucun avis ; ajout, « Annuler », puis « Archiver » de la même ligne → aucun
   409, tableau au prix du jour.
9. **Refus et échecs (E9, E10)**, Vitest, un test par code : `PRODUCT_PRICE_LAST_ENTRY` (défensif) et
   `PRODUCT_PRICE_DATE_TAKEN` → message du serveur, saisie gardée, **aucun `getProduct`** ; refus 400 du prix → sous
   le champ du montant ; `ILLEGAL_STATE_TRANSITION` sur `updateProduct`, `addProductPrice` ou `removeProductPrice` →
   dialogue ouvert, message, trois boutons neutralisés, `listProducts` rappelé ; `UNKNOWN_ERROR` et 404 de l'ajout ou
   du retrait → message dans la section, saisie gardée, `listProductPrices` rappelé, ni fermeture ni succès ;
   `listProductPrices` rejeté à l'ouverture → message dans la section, ni « Ajouter un prix » ni « Retirer » ;
   `listProductTypes` rejeté → sélecteur réduit au type courant ; dans les deux cas « Enregistrer » reste actif.
10. **Catalogue et proposition du loyer (E11, E12)**, Vitest : colonne Type (libellé ; code inconnu « Autre (type non
    reconnu) »), prix d'aujourd'hui, **aucune** marque de prix à venir dans le tableau ; à la création, « Loyer »
    choisi sans taux touché → taux à 0 % et avis ; taux déjà choisi → inchangé ; aucun taux à 0 % actif → rien, pas
    d'avis ; deux créations de suite, un taux choisi à la première → la seconde propose de nouveau ; en modification,
    un article à 8.1 % passé à « Loyer » garde 8.1 %, sans avis, et le `PUT` envoie 8.1.
11. **E2E** `frontend/tests/e2e/product-dated-prices.spec.ts` (neuf) : créer l'article « Loyer, objet A » de type
    Loyer (montants factices, **aucune donnée réelle**), constater la TVA proposée ; ajouter un prix au 1er janvier
    suivant ; la section montre les deux entrées, le prix du jour marqué, le rappel « nouveau prix le » ; retirer
    l'entrée de janvier par la confirmation. Dates relatives au jour par `todayInZurich()`
    (`tests/e2e/helpers/api-fixtures.ts`) et `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais `new Date()` ;
    l'exercice de l'année suivante créé si besoin.
12. **Page d'export : « 32 tables »** : le texte cite **32 tables** et énumère les prix des articles
    (`product_prices`) dans les **quatre** catalogues ; le **repli** de `routes/(app)/export/+page.svelte` (l. 76)
    est **identique au texte fr-CH** ; `vocabulaire-analytique.test.ts` reste vert. **Garde** : un test de
    `crates/kesh-api/tests/` compare le nombre écrit dans les quatre catalogues à `TABLES_EXPORTEES.len()`, avec une
    **sonde positive** (un nombre faussé dans un catalogue fait rougir le test). Texte seul.
13. **Textes** : chaque texte neuf a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`) ;
    `npm run lint-i18n-ownership` vert : dans `lib/features/products/*`, des clés `products-…`, ou les libellés
    `product-type-<code>` de la 70-1a résolus dans la page (`routes/`). `i18n-keys.test.ts` : le préfixe
    `'product-type-'` ajouté à `MOTIFS_DYNAMIQUES` avec ses six codes et à `CARDINALITES` (`'product-type-': 6`) ;
    `sitesGabarit`, `sitesNonResolus` et `sitesTotal` (4114 à `e23c3e9ad`) **recomptés depuis la source** après les
    ajouts, puis à la fusion de la branche de release. Dates affichées par `formatSwissDate`
    (`local-date-guard.test.ts`).
14. **Test rouge d'abord** : AC-5 (article lu la veille, champ à B) et AC-6 (409 d'un ajout : ni fermeture ni succès)
    rouges au premier commit, hash et sortie au Dev Agent Record.
15. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché) :
    - N1 « Retirer » actif sur la dernière entrée → AC-4 rouge ;
    - N2 la confirmation retirée (« Retirer » appelle directement `removeProductPrice`) → AC-4 (« Annuler ») rouge ;
    - N3 « Ajouter un prix » et « Retirer » affichés quel que soit le rôle → AC-4 (`Consultation`) rouge ;
    - N4 la garde `estDateStockable` retirée de `validFrom` → AC-4 (`0202`, appel parti) rouge ;
    - N5 le lecteur du montant retiré (saisie brute envoyée) → AC-4 (`1.250` inactif, `1'250` normalisé) rouge ;
    - N6 la date proposée lue de `todayLocal()` → AC-4 (date proposée) rouge ;
    - N7 le rappel prend le plus lointain des prix futurs, ou s'affiche sans prix futur → AC-3 rouge ;
    - N8 le champ prix masqué en modification → AC-3 rouge ;
    - N9 `openEdit` remis à `fixed.replace(/(\.\d{2})0+$/, '$1')` → AC-3 (`0.1250`) rouge ;
    - N10 le `PUT` renvoie le code de type inconnu → AC-2 rouge ;
    - N11 la relecture retirée à l'ouverture (formulaire rempli depuis `products`) → AC-5 (champ à B) rouge ;
    - N12 la garde de séquence de l'ouverture retirée → AC-5 (réponses inversées) rouge ;
    - N13 « touché » redevenu un drapeau de geste → AC-5 (retapé puis remis) rouge ;
    - N14 le 409 du `PUT` referme le dialogue → AC-6 (enregistrement) rouge ;
    - N15 le 409 d'un ajout ferme le dialogue sur un message de succès → AC-6 (ajout) rouge ;
    - N16 la `version` relue n'est pas adoptée après le 409 → AC-6 (`version` relue) rouge ;
    - N17 le recalage retiré (le `PUT` part avec A) → AC-7 rouge ;
    - N18 le recalage adopte la `version` de sa relecture → AC-7 (`version` tenue) rouge ;
    - N19 la relecture d'enregistrement en échec laisse partir le `PUT` → AC-7 (« réessayez ») rouge ;
    - N20 l'article tenu n'est pas remplacé après un ajout → AC-8 (`version`) rouge ; N20b de même après un retrait ;
      N20c l'élément de `products` n'est pas remplacé → AC-8 (« Annuler » puis « Archiver ») rouge ;
    - N21 `PRODUCT_PRICE_DATE_TAKEN` traité comme un conflit (relecture) → AC-9 (aucun `getProduct`) rouge ;
    - N22 `ILLEGAL_STATE_TRANSITION` traité comme une erreur quelconque → AC-9 rouge ;
    - N23 à la création, « Loyer » écrase un taux déjà choisi (`vatTouched` ignoré) → AC-10 rouge ;
    - N24 la proposition du loyer joue aussi en modification → AC-10 rouge.
16. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
    Record et au prompt de la revue de code) : catalogue avec colonne Type ; fiche avec historique et prix en vigueur
    marqué ; article dont tous les prix sont futurs ; prix futur rappelé sous le champ ; champ prix et son aide ;
    dialogue d'ajout ; « Ajouter » inactif sur une date `0202` et sur un montant `1.250` ; « Retirer » désactivé sur
    la dernière entrée et son motif ; refus de la date déjà portée ; confirmation du retrait ; fiche vue en
    `Consultation` ; proposition de TVA du loyer à la création ; prix `0.1250` rouvert en `0.125` ; message du 409
    (« modifié entre-temps »), dialogue ouvert et saisie gardée ; message « le prix du jour a changé » du recalage ;
    message « réessayez » d'une relecture en échec ; section Prix en échec de lecture ; message d'échec de
    `getProduct` à l'ouverture ; avis « votre prix sera enregistré à partir d'aujourd'hui » ; article archivé pendant
    sa modification ; option « Autre (type non reconnu) ».
    *Sous réserve de l'arbitrage de Q8* : les captures du **manuel** ne se font plus à la main (D11 de l'Epic 77) ;
    `produit-nouveau.png` n'existe pas dans `docs/manual/fr/screenshots/`. Elles passent par le mécanisme de la 77-1b
    une fois livré ; d'ici là, le manuel garde leur ligne sous `% TODO capture`.
17. **Manuel FR** — *sous réserve de l'arbitrage de Q8* : écrit **après** l'entrée de la 77-1a et de la 77-0, **dans
    le chapitre réécrit**, au style du guide de rédaction de l'Epic 77, sections *Catalogue produits*, *Création d'un
    produit* et une sous-section neuve *Modification d'un produit*, désignées par leur titre. **Forme** (D17 de
    l'Epic 77) : phrases de **25 mots au plus** pour tout texte neuf ou retouché ; **aucune mention de version, de
    numéro d'issue ni de décision** dans le corps ; la reprise à la mise à jour s'écrit comme une règle sans date (« un
    article d'avant les prix datés porte un seul prix, daté de sa création, et le type Autre »). **Règles visibles à
    écrire** (règle du Project Lead du 2026-12-01) :
    - le type et sa liste ; un type inconnu se lit « Autre (type non reconnu) » ; la colonne Type ; la colonne Prix est
      le prix d'aujourd'hui ;
    - le prix en vigueur à une date : l'entrée la plus récente au plus tard à cette date ; avant le premier prix, le
      premier prix ; le premier prix d'un article neuf vaut dès sa création, et avant ;
    - le prix modifié dans la fiche vaut à partir d'aujourd'hui ; un prix futur ou passé passe par la section Prix ;
      un prix changé deux fois le même jour par la fiche remplace l'entrée du jour ; un prix futur déjà annoncé survit
      à l'enregistrement de la fiche ;
    - la marque « en vigueur », placée sur la plus ancienne entrée quand toutes sont futures ; le prochain prix
      annoncé rappelé sur la fiche seulement, non dans la liste ;
    - l'ajout d'un prix : la date proposée est celle du jour ; une date déjà portée est refusée ; années 1000 à 9999 ;
      montant au plus égal à 1 000 000 000 ; lecture du montant (virgule et apostrophe admises, `1.250` refusé comme
      ambigu, quatre décimales au plus) ; ajouter un prix daté d'aujourd'hui change le prix du jour ;
    - le retrait : confirmation demandée ; la dernière entrée ne se retire pas ; retirer l'entrée en vigueur fait
      revenir le prix du jour à la précédente ; corriger une entrée, c'est la retirer puis en ajouter une ;
    - les droits : ni « Ajouter un prix » ni « Retirer » pour un utilisateur en lecture seule ;
    - « Modifier » relit l'article : la fiche montre le prix du jour, même si la liste date de la veille ;
    - un article modifié entre-temps par quelqu'un d'autre : l'enregistrement, l'ajout ou le retrait est refusé, la
      saisie reste dans les champs, l'article est relu ; vérifier, puis recommencer ; un prix refusé ainsi n'est pas
      ajouté ;
    - le prix du jour changé pendant la saisie, prix non retouché : l'enregistrement s'arrête et le champ prend le
      nouveau prix ; enregistrer de nouveau ; si la vérification échoue, réessayer ;
    - un prix retapé dans la fiche gagne à partir d'aujourd'hui, même si le prix du jour a changé ; après l'ajout d'un
      prix, un avis le rappelle ;
    - un article archivé pendant sa modification ne s'enregistre plus, le message le dit ; un article archivé n'offre
      pas « Modifier », et son historique n'est pas visible ;
    - la proposition de TVA du loyer : à la création seulement, seulement si aucun taux n'a été choisi dans le
      dialogue, et seulement si un taux à 0 % est actif ; changer le type d'un article existant ne touche pas à son
      taux ; aucun compte proposé selon le type ;
    - le prix rouvert dans la fiche sous sa forme la plus courte, sauf s'il se lirait ambigu (`33.3330`) ;
    - la page d'export compte 32 tables, dont les prix des articles (si le manuel d'administration énumère les
      tables, la même phrase s'y corrige).
    **Texte périmé corrigé dans la même passe** (mêmes sections, PDF aplati compris :
    `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : « Code interne » et « Unité », absents du formulaire, retirés ;
    « Désignation » devient « Nom », et le champ « Description » est ajouté. Captures : AC-16. PDF non commités. **Seul le manuel FR** (DP9).
18. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p
    kesh-i18n`, le test de l'AC-12, gate complet au push), **E2E complet** en local avant tout push de code et au
    dernier commit de code.

## Tâches / sous-tâches

- [ ] **T0 — reprise.** La 70-1a est fusionnée dans l'epic. **Base de départ** : la branche de l'epic telle qu'elle
      est (v0.23.0 et 70-1a), non `main` après l'Epic 73 ni la story 75-2. **Partage avec la 70-1b-2** : les deux
      étendent `products.types.ts` et `products.api.ts` (`ProductResponse.priceDate`, `getProduct(id, priceDate?)`) ;
      la première fusionnée dans l'epic écrit ces ajouts, la seconde les reprend après avoir repris l'epic (DRY), sans
      les réécrire. Les deux touchent aussi les quatre catalogues et `i18n-keys.test.ts` (`sitesTotal`, chacune dans
      son bloc, recompté après la fusion) et le même chapitre du manuel. **Epic 77 (Q8, sous réserve de
      l'arbitrage)** : la story se développe après l'entrée de la 77-1a et de la 77-0 ; captures et manuel suivent
      AC-16 et AC-17. Recouvrements relevés :
      - **Epic 77** : 77-1a réécrit `\section{Facturation QR Bill}` ; 77-1b génère les captures du manuel ; 77-0
        découpe le manuel ;
      - **Epic 78, story 78-5** : touche les quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`) et
        `user-manual.tex` ;
      - **Epic 74, story 74-4 (#1852, Beat)** : pose une bulle « partout où un compte s'affiche », dont le compte du
        dialogue de l'article ; aucune branche visible sur `origin` au découpage ;
      - `origin/epic/73-corrections-suite` et les stories 75-3 et 75-4 touchent `user-manual.tex` hors des sections
        du catalogue ;
      - tests neufs dans des `describe` à part, en fin de fichier.
- [ ] T1 — test rouge (AC-14).
- [ ] T2 — types et client API (AC-1).
- [ ] T3 — type, champ prix, #881, section Prix, droits, confirmation (AC-2 à AC-4).
- [ ] T4 — ouverture, refus d'un 409, recalage, après un ajout, refus et échecs (AC-5 à AC-9).
- [ ] T5 — catalogue et proposition du loyer (AC-10).
- [ ] T6 — textes et catalogues (AC-13) ; « 32 tables » et sa garde (AC-12).
- [ ] T7 — E2E (AC-11) ; mutations (AC-15).
- [ ] T8 — recette visuelle (AC-16) ; manuel (AC-17) ; notes de version. **Contrôle de forme avant la revue** : sur
      le `.tex` neuf et sur le PDF aplati, aucune phrase de plus de 25 mots, et `grep -nE '#[0-9]{3,}|[Vv]ersion|DP[0-9]'`
      vide sur le texte neuf ou retouché.
- [ ] T9 — gates (AC-18).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal, **port 3701**, bases **`kesh_701`** et **`kesh_e2e_701`** (si
la 70-1b-2 se développe en même temps, elle prend d'autres ressources : port 3702, bases `kesh_702`).
Montage Playwright : `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`,
`KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Hors périmètre

- **Le verrou d'édition** d'un article : renvoyé à plus tard, issue **#1821** (milestone « Plus tard »).
- **La fusion automatique** des saisies après un 409 (le patron `companyEditConflict` de la société et des comptes
  bancaires) : écartée par DP15.
- **Le repli de TVA** d'`openEdit` (`vatOptions[0]` pour un taux inactif) : antérieur, issue P3 à proposer (E5).
- La facture : le sélecteur d'articles et l'avis au changement de date (70-1b-2).
- Le contrat récurrent et la date de période (70-2, 70-3) ; le prix propre au contrat (D7) ; un compte de produits
  proposé selon le type (DP8) ; les manuels DE, IT, EN (DP9).
- **#1340** (champs coupés par `maxlength`) : non retenue (DP10) ; le `maxlength={1000}` de la description reste.
- Les droits des autres gestes de la page (« Nouveau produit », « Modifier », « Archiver ») : DP13 ne vise que les
  deux boutons de la section Prix.

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1b-prix-dates-ecrans.md] (fiche mère, découpée)
- [Source: frontend/src/routes/(app)/products/+page.svelte]
- [Source: docs/manual/fr/user-manual.tex#Catalogue produits]

## Questions au Project Lead

- **Q8 — recouvrement avec l'Epic 77, ordre de développement, à arbitrer (ouverte).** La 77-1a (statut `review`)
  réécrit tout `\section{Facturation QR Bill}`, dont les sections que modifie AC-17 ; D11 (2026-12-02) veut des
  captures du manuel **générées, jamais faites à la main** (la 77-1b les génère) ; D17 retire des manuels les numéros
  d'issue et les mentions de version ; la 77-0 découpera le manuel en un fichier par chapitre. **Recommandation de
  l'orchestrateur** (la fiche est écrite ainsi, **sous réserve de l'arbitrage**) :
  - la story se développe **après** l'entrée de la 77-1a et de la 77-0 ;
  - son texte s'écrit dans le chapitre réécrit, au style du guide de rédaction (25 mots au plus, ni version ni
    issue), sections désignées par leur titre ;
  - ses captures de recette restent dans `kesh-gate-logs/` ; celles du manuel passent par la 77-1b, ou restent en
    `% TODO capture`.
  Alternative : développer sur la forme actuelle du manuel et laisser l'Epic 77 reprendre ses sections (coût : un
  second passage de réécriture ; captures à la main interdites par D11).

## Décisions du Project Lead

Inscrites telles quelles depuis la fiche mère (numérotation de la fiche mère conservée) :

- **DP4 (2026-12-02)** — Une facture datée avant le premier prix reçoit ce premier prix.
- **DP5 (2026-12-02)** — Un prix modifié dans la fiche du produit (`PUT /products/{id}`) vaut à partir d'aujourd'hui.
  Un prix futur ou passé se saisit dans la section des prix datés.
- **DP7 (2026-12-02)** — La colonne `products.unit_price` reste ; son retrait est tracé par **#1833**.
- **DP8 (2026-12-02)** — Aucun compte de produits n'est proposé selon le type de produit.
- **DP9 (2026-12-02)** — Seul le manuel FR se met à jour dans ces stories.
- **DP10 (2026-12-02)** — La 70-1b retient **#881** et **#1371** ; **#1340** n'est pas retenue.
- **DP12 (2026-12-02)** — La marque « nouveau prix le <date> » figure sur la fiche de l'article seulement.
- **DP13 (2026-12-02)** — « Ajouter un prix » et « Retirer » sont masqués pour un utilisateur en lecture seule, et une
  confirmation est demandée avant « Retirer ».
- **DP14 (2026-12-02)** — La proposition d'un taux de 0 % pour « Loyer » ne se fait qu'à la création d'un article.
- **DP15 (2026-12-03, numérotée par la fiche à la suite)** — **Simplifier et découper.** Pas de fusion automatique
  sur la fiche de l'article. Sur un 409 `OPTIMISTIC_LOCK_CONFLICT` d'un enregistrement, d'un ajout ou d'un retrait de
  prix : l'action est refusée et le dialogue reste ouvert ; l'article et son historique sont relus ; la saisie est
  gardée dans les champs ; un message dit « l'article a été modifié entre-temps ; vérifiez et recommencez » ; la
  `version` tenue devient celle de la relecture ; jamais de message de succès, jamais de fermeture. Le verrou
  d'édition est renvoyé à plus tard (**#1821**). La relecture à l'ouverture de « Modifier » est gardée. Le recalage à
  l'enregistrement devient simple : si la relecture montre que le prix du jour a changé, l'enregistrement s'arrête,
  les champs sont mis à jour et un message le dit ; l'utilisateur réenregistre ; si la relecture échoue,
  l'enregistrement est refusé avec « réessayez ».

## Notes de version

- La fiche d'un article montre son **type** et ses **prix datés** ; on y annonce un nouveau prix à une date future,
  rappelé sous le champ prix.
- Le prix modifié dans la fiche vaut à partir d'aujourd'hui ; un prix futur ou passé se saisit dans la section des
  prix datés. Retirer un prix demande une confirmation ; un utilisateur en lecture seule ne voit ni « Ajouter un
  prix » ni « Retirer ».
- Le catalogue montre le type de chaque article ; la colonne Prix est le prix d'aujourd'hui.
- Choisir le type « Loyer » à la création d'un article propose la TVA à 0 %.
- « Modifier » relit l'article : un prix annoncé entré en vigueur depuis le chargement de la liste n'est plus écrasé.
  Si le prix du jour change pendant la saisie, l'enregistrement s'arrête et le dit.
- La page d'export annonce 32 tables, les prix des articles comprises.
- Corrigé : le prix d'un article se rouvre sous sa forme la plus courte (`0.1250` → `0.125`), sauf s'il se lirait
  ambigu (#881) ; un article modifié entre-temps par quelqu'un d'autre ne ferme plus le formulaire et ne perd plus la
  saisie : l'enregistrement est refusé, l'article relu, et l'on recommence (#1371).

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
