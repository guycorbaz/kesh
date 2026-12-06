# Story 70-1b-1 : la fiche d'un article — type, prix datés, droits

Status: drafted (à réécrire)

> **⚠️ La 89-7 (P1, #1854 et #1933, Epic 89, v0.25.0) change `openEdit` et la liste des articles** — à reprendre à la
> réécriture de cette fiche, sur `main` une fois l'Epic 89 entré (annoté le 2026-12-06, revue de code P1 de la 89-7,
> M-1). Le repli `vatOptions[0]` **n'existe plus** : un article dont le taux n'est porté par aucun taux actif s'ouvre,
> les taux actifs chargés, avec le champ *Taux TVA* **vide**, un avis nommant l'ancien taux et un **choix
> obligatoire** (*Enregistrer* désactivé tant que le champ est vide ; aucune option « (désactivé) » ; rien avant
> l'arrivée des taux, et la valeur enregistrée jamais écrasée sans geste de l'utilisateur). La **liste** marque
> « Taux désactivé » chaque article actif dans ce cas. L'écran *Taux de TVA* vide le cache des taux en tête de son
> `load()`. Le serveur est inchangé (un taux désactivé reste refusé au `PUT`). Fiche de référence :
> `89-7-article-taux-tva-inactif.md` (AC1 à AC4, AC7, AC10). Toute réécriture de `openEdit` ici **garde ces règles** et
> leurs tests.

## Décision du Project Lead du 2026-12-03 : à réécrire après la v0.23.1

- **Deux dialogues séparés.**
  - « **Modifier l'article** » porte le nom, la description, le type, la TVA et le compte, et affiche **en lecture
    seule** le prix en vigueur, **sans champ prix**.
  - « **Prix** » porte l'historique, l'ajout, et le retrait pour l'administrateur.
- **La relecture avant chaque enregistrement (DP17 de cette fiche, E7) devient sans objet**, puisque l'article ne porte
  plus de prix.
- **La fiche sera réécrite sur `main` après la v0.23.1**, une fois la 75-2 et le chapitre réécrit de la 77-1a fusionnés,
  puis **revalidée depuis P1**. Le texte ci-dessous est l'état d'avant cette décision et ne se développe pas tel quel.


*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
Validations P1 et P2 remédiées le 2026-12-03 ; en attente de la passe suivante.)*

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
  400 `PRODUCT_TYPE_UNKNOWN`). L'option « Autre (type non reconnu) » **n'est jamais envoyée**, même si l'on touche le
  sélecteur puis qu'on y revient : elle est toujours omise du corps.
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
  - **Règle du prix à une date** (70-1a, DP4), dont dérivent toutes les règles de l'écran : le prix à la date *d* est
    celui de l'entrée la plus récente dont `validFrom ≤ d` ; s'il n'en existe aucune, celui de la plus ancienne entrée.
    Le prix du jour est le prix à la `priceDate`.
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
  - **Garde de séquence** : chaque ouverture porte le jeton de dialogue (voir plus bas) ; une réponse dont le jeton
    n'est plus le dernier est ignorée. L'article et son historique viennent de la **même** ouverture : deux clics rapides sur « Modifier » de
    deux lignes n'ouvrent que la seconde, jamais un mélange.
  - `getProduct` en échec : le dialogue ne s'ouvre pas, un message le dit ; rien n'est rempli depuis une donnée
    possiblement périmée. Article relu **archivé** (`active = false`) : le dialogue s'ouvre dans l'état « archivé »
    (E9). `listProductPrices` en échec : E10.
  - **`base`** : le prix de l'article **relu**, sous la forme `unitPriceFieldValue`, sert de référence au jugement
    « touché ». Il vient de l'article relu, non du formulaire : le repli de TVA d'`openEdit` (`vatOptions[0]`) ne s'y
    recopie pas. Ce repli, qui change le taux sans signe à l'enregistrement, est antérieur à la story et hors de son
    périmètre : il est tracé par l'issue **#1854** (P2), et la story **garde le comportement existant**. *(Dépassé le 2026-12-06 : la 89-7 a remplacé ce repli ; voir l'encadré en tête.)*
  - **Jeton de dialogue** (M2) : un seul compteur, avancé à chaque ouverture **et** à chaque fermeture du dialogue
    (« Annuler », Échap, enregistrement réussi). Toute opération asynchrone du dialogue — ouverture, recalage (E7),
    `PUT`, ajout, retrait, relectures qui les suivent — capte le jeton à son départ ; **à sa résolution, un jeton
    changé la fait abandonner sans toucher à l'état du dialogue** (ni article tenu, ni champs, ni message, ni
    fermeture). Une écriture déjà partie ne s'annule pas côté serveur : si elle réussit alors que le jeton a changé, la
    seule suite permise est de remplacer, **par son `id`**, l'élément de `products` et de recharger la liste. Les
    boutons « Annuler » et Échap étant inactifs pendant l'envoi (voir le drapeau d'écriture), ce cas ne se produit plus
    par un geste de l'utilisateur ; le jeton reste la garde de toute autre fermeture du dialogue.
  - **Drapeau d'écriture** : **un seul** état, `ecriture`, à trois valeurs (`aucune`, `recalage`, `envoi`), remplace
    `formSubmitting`. Il passe à `recalage` au clic sur « Enregistrer » (relecture d'E7), à `envoi` dès qu'une requête
    d'écriture part (`PUT`, ajout, retrait par le bouton de la confirmation) et jusqu'à la fin de la relecture qui la
    suit (E6, E8), puis revient à `aucune`. Tant qu'il n'est pas à `aucune`, « Enregistrer », « Ajouter un prix »,
    « Retirer » et le bouton de la confirmation sont **inactifs** : un double clic ne part qu'une fois. En `envoi`,
    « Annuler » et Échap sont **aussi inactifs** ; en `recalage`, ils restent actifs et changent le jeton (E7).
  - **Touché** : le prix est touché quand `normalizePriceInput(champ)`, comparé en `Big`, diffère de `base`.
    `1'250.00` ou `1250,00` retapés pour un `base` de `1250.00` ne sont pas touchés ; un texte illisible ou ambigu
    l'est. Ce n'est pas un drapeau de geste : un prix retapé puis remis n'est pas touché.
- **E6 — un 409 `OPTIMISTIC_LOCK_CONFLICT` abandonne la saisie (DP15, DP16, #1371).** Aucune fusion automatique, et
  **aucune saisie gardée** : ni le prix touché, ni un champ non touché de l'ancien formulaire ne survit au 409. Sur un
  tel 409 d'un **enregistrement**, d'un **ajout** ou d'un **retrait** de prix, **et quand le recalage d'E7 relit une
`version` différente de la `version` tenue** :
  - l'action est refusée, le dialogue **reste ouvert** ;
  - l'article et son historique sont relus (`getProduct`, `listProductPrices`), sous le jeton de dialogue d'E5 ;
  - la relecture **remplace tout** : **tout le formulaire de l'article, prix compris** (nom, description, prix, TVA,
    compte, sélecteur de type revenu au type relu, donc de nouveau « non touché »), et **la saisie de la section
    Prix** (la date revient à la `priceDate` relue, le montant se vide). La `version` relue devient la `version`
    tenue ; `base` prend le prix relu, dont le champ prix reprend la forme `unitPriceFieldValue` ; la section Prix, sa
    marque et l'élément de `products` suivent la relecture. Aucun champ ne garde l'ancienne saisie ;
  - un message dit « L'article a été modifié entre-temps ; vos modifications n'ont pas été enregistrées.
    Vérifiez-le, puis ressaisissez-les. », dans une région vive `role="status"` présente dès l'ouverture et vide
    jusque-là ;
  - **jamais** de message de succès, **jamais** de fermeture ;
  - toute **confirmation de retrait ouverte se ferme** : l'entrée visée a pu disparaître ;
  - un article relu **archivé** (`active = false`) passe à l'état « archivé » (E9).
  Si la relecture échoue (réseau, ou 404), le dialogue reste ouvert, **rien n'est remplacé**, un message « Impossible
  de relire l'article ; réessayez » paraît et la `version` tenue reste **inchangée** : l'essai suivant repart en 409,
  puis relit. Le dialogue « Conflit de version » reste pour l'archivage, hors de #1371.
- **E7 — recalage avant tout enregistrement (DP17).** Un dialogue ouvert à cheval sur minuit enverrait
  son prix après qu'un prix annoncé est entré en vigueur ; l'entrée du jour du `PUT` (70-1a F5) l'écraserait sans
  signe, **qu'il soit touché ou non** : un prix touché écrit à la date du jour, et remplace l'entrée annoncée pour ce
  jour. La `priceDate` **tenue** est celle de la dernière lecture (ouverture, recalage, relecture d'un 409, article
  rendu par un ajout ou un retrait).
  - À « Enregistrer », **avant tout `PUT`, prix touché ou non**, l'écran relit l'article (`getProduct`, sans
    `priceDate`), sous le jeton de dialogue et sous le drapeau d'écriture (`recalage` : « Enregistrer » et les autres
    boutons d'écriture inactifs pendant la relecture).
  - **Si la `version` relue diffère de la `version` tenue**, un collègue a écrit entre-temps : **E6 s'applique
    aussitôt**, sans `PUT` (remplacement de tout, `version` relue adoptée, message « modifié entre-temps »). Le message
    « le jour ou le prix du jour a changé » n'est **jamais** employé dans ce cas : il promettrait une saisie gardée
    que le `PUT` suivant détruirait par un 409.
  - **Si la `version` relue est identique** et que la `priceDate` relue diffère de la `priceDate` tenue (le jour a
    changé), **ou** que le prix du jour relu diffère de `base`, **l'enregistrement s'arrête** : `base` et la
    `priceDate` tenue prennent les valeurs relues, la section Prix et sa marque sont rechargées, et un message dit
    « Le jour ou le prix du jour a changé pendant votre saisie (prix du jour : <prix formaté>) ; vérifiez et
    enregistrez de nouveau ». Un prix **non touché** prend le prix relu dans le champ ; un prix **touché** garde sa
    saisie (geste explicite, à partir d'aujourd'hui, DP5), et le message la désigne comme à revoir. L'utilisateur
    réenregistre. La `version` tenue ne change pas, puisqu'elle est identique.
  - Si la `version`, le jour et le prix du jour relus sont ceux d'avant, le `PUT` part avec la `version` tenue.
  - Si la relecture **échoue**, l'enregistrement est refusé avec « Impossible de vérifier le prix du jour ;
    réessayez » : aucun écrasement possible faute de lecture.
  - Article relu archivé : état « archivé » (E9).
  - « Annuler » (ou Échap) **pendant le recalage** change le jeton : le `PUT` ne part pas. Dès que le `PUT` est parti
    (`envoi`), « Annuler » et Échap sont inactifs jusqu'à la fin de l'écriture et de sa relecture : l'utilisateur ne
    ferme jamais le dialogue sans savoir si son enregistrement a eu lieu.
  - **Angle mort assumé** : l'intervalle entre la réponse de `getProduct` et l'arrivée du `PUT` (quelques
    millisecondes) n'est pas couvert ; un passage de minuit exactement dans cet intervalle écrit le prix à la
    nouvelle date. Seul un paramètre de date côté serveur le fermerait ; hors périmètre de la 70-1b.
- **E8 — après un ajout ou un retrait réussi**, l'écran remplace l'article tenu par le dialogue **et l'élément de
  `products`** par l'article rendu (nouvelle `version`, prix du jour) et recharge la section. Sans quoi le `PUT`
  suivant partirait en 409, et un « Archiver » après « Annuler » aussi. La `priceDate` tenue prend celle de l'article
  rendu. Si le prix n'est pas touché, le champ prend le `unitPrice` rendu : sinon l'enregistrement écrirait l'ancien
  prix à la date du jour et remplacerait celui qu'on vient d'ajouter (70-1a F5). S'il est touché, la saisie est
  gardée et, **si le prix du jour rendu diffère de l'ancien `base`**, un avis dit « Votre prix sera enregistré à
  partir d'aujourd'hui ; le catalogue donne <prix formaté par `formatPrice`> ». Le prix du jour rendu suit la règle
  du prix à une date (E4) : un prix annoncé à une date **future** ne le change pas, sauf quand **toutes** les entrées
  sont futures et que la nouvelle date précède toutes les autres ; un retrait le change quand l'entrée retirée est
  celle en vigueur (le prix devient celui de la précédente, ou, faute de précédente, de la plus ancienne restante).
  L'avis compare `base` au prix rendu, quelle qu'en soit la cause. Dans tous les cas `base` prend le prix rendu. Sous
  le jeton de dialogue (E5) : une réponse arrivée après fermeture ou changement d'article ne remplace **jamais**
  l'article tenu par le dialogue.
- **E9 — un article archivé entre-temps.** Pour un **corps valide**, le `PUT`, l'ajout et le retrait rendent 409
  `ILLEGAL_STATE_TRANSITION` (garde d'archivage avant la `version`), non `OPTIMISTIC_LOCK_CONFLICT`. Le `PUT` et
  l'ajout valident leur corps **avant** cette garde : un corps invalide reçoit son 400, traité par le message du
  serveur (E10), même sur un article archivé. L'écran le traite à part : dialogue ouvert,
  message « Cet article a été archivé ; il ne se modifie plus », saisie visible, « Enregistrer », « Ajouter un prix »
  et « Retirer » neutralisés, liste rechargée (`loadProducts`). Même état à l'ouverture (E5), au recalage (E7) et à la relecture d'un 409 (E6). Un
  article archivé n'offre pas « Modifier » : son historique n'est pas visible à l'écran (dit au manuel).
- **E10 — refus et échecs, par `err.code`.**
  - `PRODUCT_PRICE_DATE_TAKEN` et `PRODUCT_PRICE_LAST_ENTRY` : message du serveur sous le champ (ou sous la ligne),
    saisie de la section gardée, aucune relecture.
  - Refus 400 `VALIDATION_ERROR` (`AppError::Validation`) sur le prix (borne, décimales) : sous le champ du montant,
    saisie gardée. C'est le **seul 400 joignable depuis l'ajout** ; `PRODUCT_TYPE_UNKNOWN` ne l'est pas, l'option
    « Autre (type non reconnu) » n'étant jamais envoyée (E1).
  - Un 400 du `PUT` (corps invalide) se traite **comme aujourd'hui** : message du serveur, saisie gardée.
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
   (`priceDate` présent, absent) : **la 70-1b-1 en est seule propriétaire**, la 70-1b-2 ne les réécrit pas. Le mock de `products.api` de `products-page.test.ts` est étendu (`getProduct`,
   `listProductTypes`, `listProductPrices`, `addProductPrice`, `removeProductPrice`). Partage avec la 70-1b-2 : T0.
2. **Type (E1)**, Vitest : liste lue du serveur ; code inconnu affiché « Autre (type non reconnu) » et **absent du
   corps du `PUT`** tant que le sélecteur n'est pas touché ; sélecteur touché → le code choisi part ; sélecteur touché
   puis remis sur « Autre (type non reconnu) » → le code inconnu **n'est toujours pas** envoyé ; **création** : le code
   du type choisi part dans `createProduct` (`productType`).
3. **Champ prix et #881 (E2, E3)**, Vitest :
   - prix modifié → `updateProduct` reçoit le nouveau `unitPrice` ; inchangé → la même valeur ; aide « vaut à partir
     d'aujourd'hui » présente ;
   - un article à deux prix futurs affiche « nouveau prix le <date> » du **plus proche** ; sans prix futur, aucun
     rappel ;
   - `openEdit` d'un article à `0.1250` → champ `0.125` ; `1000.1230` → `1000.123` ; `100.0000` → `100.00` ;
     `33.3330` → `33.3330` (et non `33.333`, ambigu), et l'enregistrement sans retouche part sans refus du champ.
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
   - `getProduct` en échec → dialogue **non ouvert**, message ; `getProduct` rend `active = false` → état
     « archivé » ;
   - « touché » : `1'250.00` ou `1250,00` retapés pour un `base` de `1250.00` → non touché ; retapé puis remis → non
     touché.
6. **Un 409 abandonne la saisie (E6, DP16)**, Vitest. Mock : le serveur relu rend un article dont nom, description,
   TVA, compte et prix (B) diffèrent de ceux de l'ouverture.
   - **enregistrement**, trois cas, chacun avec `updateProduct` rejetant `OPTIMISTIC_LOCK_CONFLICT` :
     - **prix non touché** ; **TVA non touchée** ; **saisie touchée** (nom retapé, prix retapé) ;
     - dans les trois : dialogue ouvert, `getProduct` et `listProductPrices` rappelés, **tous les champs du formulaire
       prennent la valeur relue, prix compris** (aucun champ ne garde l'ancienne saisie), le message « vos
       modifications n'ont pas été enregistrées » est présent, aucun message de succès ; l'enregistrement suivant
       envoie **les champs relus** et la `version` relue — **rien de l'ancienne saisie ne part** — après le
       recalage d'E7 ; le dialogue « Conflit de version » ne s'ouvre pas ;
   - **ajout** : `addProductPrice` rejette `OPTIMISTIC_LOCK_CONFLICT` → le dialogue **ne se ferme jamais**, **aucun
     message de succès** n'est émis (ni toast ni texte de réussite), la date et le montant de la section sont
     **remplacés** (date = `priceDate` relue, montant vide), l'historique est relu, le message est présent, et le
     `addProductPrice` suivant envoie la `version` relue ; **même cas** lorsque l'article relu porte exactement les
     valeurs du formulaire : rien d'autre ne change, toujours ni fermeture ni succès ;
   - **retrait** : `removeProductPrice` rejette `OPTIMISTIC_LOCK_CONFLICT` → même traitement ; l'entrée n'est pas
     retirée de la liste sans relecture ; **la confirmation de retrait ouverte se ferme** ;
   - **jeton** (promesses différées) : 409 d'un ajout sur l'article 1, dialogue fermé par la fonction de fermeture de
     la page (« Annuler » étant inactif pendant l'envoi), article 2 ouvert, la relecture du 409 arrive après → le
     dialogue garde l'article 2 (champs et `version`) ;
   - **article relu archivé** après un 409 → état « archivé » (E9) ;
   - **relecture en échec** après le 409 → dialogue ouvert, **rien n'est remplacé**, message « réessayez », **aucun
     succès**, et la `version` tenue est **inchangée** : l'enregistrement suivant envoie l'ancienne `version`.
7. **Recalage avant tout enregistrement (E7, DP17)**, Vitest :
   - dialogue ouvert avec A, `getProduct` rend B **à la même `version`** à l'enregistrement, prix non touché →
     **aucun `updateProduct`** ; le champ porte B, le message « le jour ou le prix du jour a changé » paraît avec B
     formaté, la section Prix est rechargée et la marque suit la `priceDate` relue ; « Enregistrer » de nouveau →
     `updateProduct` reçoit B et la `version` tenue ;
   - même cas, `getProduct` rend aussi `version` + 1 → **E6 s'applique** : aucun `updateProduct`, **tous les champs
     prennent la valeur relue**, le message « modifié entre-temps » paraît et **non** celui du jour ; le second
     enregistrement envoie la `version` relue ; même résultat avec un prix **touché** (la saisie est abandonnée) ;
   - **prix touché** (C), `getProduct` rend à la même `version` une `priceDate` **postérieure** à celle tenue (minuit
     passé) → **aucun `updateProduct`**, la saisie C reste, le message paraît, la `priceDate` tenue et la marque sont
     celles relues ; « Enregistrer » de nouveau → `updateProduct` reçoit C ;
   - **prix touché**, `version`, jour et prix du jour inchangés → relecture faite, puis `updateProduct` reçoit C ;
   - `getProduct` en échec à l'enregistrement, prix touché ou non → **aucun `updateProduct`**, message « réessayez »,
     **dialogue ouvert et aucun succès annoncé** ;
   - article relu archivé au recalage → état « archivé », **aucun `updateProduct`** ;
   - **jeton** (promesses différées) : « Annuler » pendant la relecture du recalage → **aucun `updateProduct`** ;
     double clic sur « Enregistrer » pendant le recalage → **une seule** relecture et un seul `updateProduct`
     (drapeau d'écriture) ;
   - **exclusion mutuelle** (promesses différées) : double clic sur « Ajouter » → **un seul** `addProductPrice` ;
     pendant un ajout ou un retrait en vol, « Enregistrer », « Ajouter un prix », « Retirer » et le bouton de la
     confirmation sont inactifs ; pendant l'envoi, « Annuler » et Échap sont inactifs et le dialogue reste ouvert ;
     pendant le recalage seul, « Annuler » reste actif.
8. **Après un ajout ou un retrait (E8)**, Vitest : le `PUT` suivant envoie la nouvelle `version` (après un ajout comme
   après un retrait) ; un prix du jour ajouté puis le formulaire enregistré sans toucher au prix renvoie le prix
   ajouté ; prix touché puis ajout d'un prix du jour → saisie gardée et avis, montant formaté par `formatPrice` ; prix
   touché puis ajout d'un prix futur → aucun avis ; **toutes les entrées futures**, prix touché, ajout d'une date
   antérieure à toutes → avis (le prix du jour rendu change), et ajout d'une date postérieure → aucun avis ; retrait
   de l'entrée en vigueur avec une précédente → le prix du jour devient celui de la précédente ; retrait de la plus
   ancienne entrée en vigueur (suivie d'entrées futures seulement) → le prix du jour devient celui de la plus
   ancienne restante ; ajout, « Annuler », puis « Archiver » de la même ligne → aucun 409, tableau au prix du jour ;
   **jeton** (promesses différées) : un ajout lancé sur l'article 1, dialogue fermé par la fonction de fermeture de la page (« Annuler » étant inactif
   pendant l'envoi), article 2 ouvert, la réponse de
   l'ajout arrive après → le dialogue garde l'article 2 (champs et `version`), et l'enregistrement suivant envoie
   les champs et la `version` de l'article 2 sur `PUT /products/2`.
9. **Refus et échecs (E9, E10)**, Vitest, un test par code : `PRODUCT_PRICE_LAST_ENTRY` (défensif) et
   `PRODUCT_PRICE_DATE_TAKEN` → message du serveur, saisie gardée, **aucun `getProduct`** ; refus 400
   `VALIDATION_ERROR` du prix → sous le champ du montant, dialogue ouvert, saisie gardée ; `ILLEGAL_STATE_TRANSITION` sur `updateProduct`, `addProductPrice` ou `removeProductPrice` →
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
    aucun exercice à créer : un prix daté ne dépend d'aucun exercice.
12. **Page d'export : « 32 tables »** : le texte cite **32 tables** et énumère les prix des articles
    (`product_prices`) dans les **quatre** catalogues ; le **repli** de `routes/(app)/export/+page.svelte` (l. 76)
    est **identique au texte fr-CH** ; `vocabulaire-analytique.test.ts` reste vert. **Garde** : un test de
    `crates/kesh-api/tests/` compare le nombre écrit dans les quatre catalogues **et dans le repli** de
    `routes/(app)/export/+page.svelte` (lu comme fichier) à `TABLES_EXPORTEES.len()`, avec une **sonde positive** (un
    nombre faussé dans un catalogue, ou dans le repli, fait rougir le test). Texte seul.
13. **Textes** : chaque texte neuf a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`) ;
    `npm run lint-i18n-ownership` vert : dans `lib/features/products/*`, des clés `products-…`, ou les libellés
    `product-type-<code>` de la 70-1a résolus dans la page (`routes/`). **Résolution par gabarit** :
    `product-type-${code}` dans `routes/(app)/products/+page.svelte` (la page ne résout aucun type aujourd'hui ; le
    gabarit est le choix de la fiche, et non une table de données). `i18n-keys.test.ts`, **cinq points** :
    - le préfixe `'product-type-'` ajouté à `MOTIFS_DYNAMIQUES` avec ses six codes et à `CARDINALITES`
      (`'product-type-': 6`) ;
    - la ligne `'routes/(app)/products/+page.svelte  product-type-'` ajoutée à `SITES_GABARIT_ATTENDUS` (le test
      confronte l'ensemble relevé à cette liste) ;
    - le titre du test « les 10 préfixes dynamiques sont déclarés, et leurs 12 sites confrontés » (et le doc-comment
      « Les 10 préfixes dynamiques ») passe à **11 préfixes et 13 sites**, le test comparant aussi les préfixes vus
      aux clés de `MOTIFS_DYNAMIQUES` ;
    - `sitesGabarit` passe de 12 à 13 ;
    - `sitesNonResolus` et `sitesTotal` (4114 à `e23c3e9ad`) **recomptés depuis la source** après les ajouts, puis à
      la fusion de la branche de release.
    Dates affichées par `formatSwissDate`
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
    - N16b **un champ de l'ancienne saisie survit au 409** (le prix, ou un champ non touché, gardé au lieu du relu) →
      AC-6 (trois cas de l'enregistrement) rouge ;
    - N16c **le 409 adopte la `version` sans relire les champs** → AC-6 (champs relus) rouge ;
    - N16d le 409 d'un retrait retire l'entrée de la liste sans relecture, ou laisse la confirmation ouverte → AC-6
      (retrait) rouge ;
    - N16e la relecture en échec après le 409 fait avancer la `version` ou remplace des champs → AC-6 (« réessayez »)
      rouge ;
    - N17 le recalage retiré (le `PUT` part avec A) → AC-7 rouge ;
    - N18 **la `version` relue différente n'est pas traitée comme un 409** (le recalage garde la `version` tenue,
      emploie le message du jour ou garde une saisie) → AC-7 (`version` + 1) rouge ;
    - N19 la relecture d'enregistrement en échec laisse partir le `PUT` → AC-7 (« réessayez ») rouge ;
    - N19b le recalage ignore la `priceDate` (prix touché, jour changé : le `PUT` part) → AC-7 (prix touché, jour
      postérieur) rouge ;
    - N19c le recalage ne tourne pas sous le drapeau d'écriture (double clic : deux relectures) → AC-7 (double clic)
      rouge ;
    - N19d « Annuler » pendant le recalage ne change pas le jeton (le `PUT` part) → AC-7 (« Annuler ») rouge ;
    - N19e l'article relu archivé au recalage est ignoré → AC-7 (archivé) rouge ;
    - N20 l'article tenu n'est pas remplacé après un ajout → AC-8 (`version`) rouge ; N20b de même après un retrait ;
      N20c l'élément de `products` n'est pas remplacé → AC-8 (« Annuler » puis « Archiver ») rouge ;
      N20d le champ non touché ne prend pas le `unitPrice` rendu après un ajout (chemin 70-1a F5) → AC-8 rouge ;
      N20e le jeton retiré des écritures (la réponse d'un ajout de l'article 1 remplace l'article tenu du dialogue de
      l'article 2) → AC-8 (jeton) rouge ;
    - N21 `PRODUCT_PRICE_DATE_TAKEN` traité comme un conflit (relecture) → AC-9 (aucun `getProduct`) rouge ;
    - N22 `ILLEGAL_STATE_TRANSITION` traité comme une erreur quelconque → AC-9 rouge ;
    - N23 à la création, « Loyer » écrase un taux déjà choisi (`vatTouched` ignoré) → AC-10 rouge ;
    - N24 la proposition du loyer joue aussi en modification → AC-10 rouge ;
    - N25 `vatTouched` n'est pas remis à `false` à `openCreate` → AC-10 (deux créations de suite) rouge ;
    - N26 `33.3330` rendu sous la forme courte `33.333` (la garde d'ambiguïté d'E3 retirée) → AC-3 (`33.3330`) rouge ;
    - N27 `getProduct` en échec à l'ouverture, le dialogue s'ouvre quand même depuis `products` → AC-5 rouge ;
    - N28 l'article relu archivé à l'ouverture est ignoré (dialogue normal) → AC-5 (archivé) rouge ;
    - N29 l'option « Autre (type non reconnu) », revenue après un geste, envoie le code inconnu → AC-2 rouge ;
    - N30 un 400 `VALIDATION_ERROR` de l'ajout ferme le dialogue ou vide la saisie → AC-9 rouge ;
    - N31 la relecture d'un 409 rend un article archivé et le dialogue reste normal → AC-6 (archivé) rouge ;
    - N32 le drapeau d'écriture ne neutralise pas « Ajouter un prix » (double clic : deux `addProductPrice`) → AC-7
      (exclusion mutuelle) rouge ; N32b de même pour « Retirer » ou le bouton de la confirmation, ou pour
      « Enregistrer » pendant un ajout en vol ;
    - N33 « Annuler » ou Échap actifs pendant l'envoi → AC-7 (exclusion mutuelle) rouge ;
    - N34 le recalage d'un prix touché écrase la saisie par le prix relu → AC-7 (prix touché, jour postérieur) rouge ;
    - N35 E12 propose un taux quand aucun taux à 0 % n'est actif (le premier taux, ou un taux arbitraire) → AC-10
      rouge ;
    - N36 la relecture d'un 409 n'est pas sous le jeton (la réponse remplace l'article tenu par le dialogue de
      l'article 2) → AC-6 (jeton) rouge ;
    - N37 la création n'envoie pas `productType` → AC-2 (création) rouge.
16. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
    Record et au prompt de la revue de code) : catalogue avec colonne Type ; fiche avec historique et prix en vigueur
    marqué ; article dont tous les prix sont futurs ; prix futur rappelé sous le champ ; champ prix et son aide ;
    dialogue d'ajout ; « Ajouter » inactif sur une date `0202` et sur un montant `1.250` ; « Retirer » désactivé sur
    la dernière entrée et son motif ; refus de la date déjà portée ; confirmation du retrait ; fiche vue en
    `Consultation` ; proposition de TVA du loyer à la création ; prix `0.1250` rouvert en `0.125` ; message du 409
    (« modifié entre-temps »), dialogue ouvert, formulaire et section Prix remplacés par l'article relu ; message
    « le jour ou le prix du jour a changé » du recalage ;
    message « réessayez » d'une relecture en échec ; section Prix en échec de lecture ; message d'échec de
    `getProduct` à l'ouverture ; avis « votre prix sera enregistré à partir d'aujourd'hui » ; article archivé pendant
    sa modification ; option « Autre (type non reconnu) » ; sélecteur réduit au type courant après l'échec de
    `listProductTypes` ; refus 400 du montant sous le champ ; message d'erreur générique de la section Prix (échec
    d'un ajout ou d'un retrait, historique relu) ; boutons « Ajouter un prix », « Retirer », « Enregistrer » et
    « Annuler » inactifs pendant une écriture ; message « modifié entre-temps » rendu par le recalage (`version`
    relue différente).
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
      premier prix ; le premier prix d'un article neuf vaut dès sa création, et avant ; le prix du jour est le prix en
      vigueur aujourd'hui ;
    - le prix modifié dans la fiche vaut à partir d'aujourd'hui ; un prix futur ou passé passe par la section Prix ;
      un prix changé deux fois le même jour par la fiche remplace l'entrée du jour ; un prix futur déjà annoncé survit
      à l'enregistrement de la fiche ;
    - la marque « en vigueur », placée sur la plus ancienne entrée quand toutes sont futures ; le prochain prix
      annoncé rappelé sur la fiche seulement, non dans la liste ;
    - l'ajout d'un prix : la date proposée est celle du jour **relue par la fiche** (un dialogue resté ouvert au
      passage de minuit peut encore proposer la veille) ; une date déjà portée est refusée ; années 1000 à 9999 ;
      montant au plus égal à 1 000 000 000, **jamais négatif** (refusé) ; lecture du montant (virgule et apostrophe
      admises, `1.250` refusé comme ambigu, quatre décimales au plus) ;
    - quand un ajout change le prix du jour : une date postérieure à l'entrée en vigueur et au plus égale à aujourd'hui
      le change ; une date future ne le change pas ; si toutes les entrées sont futures, une date antérieure à toutes
      le change ;
    - le retrait : confirmation demandée ; la dernière entrée ne se retire pas ; retirer l'entrée en vigueur donne le
      prix de la précédente, ou, faute de précédente, celui de la plus ancienne entrée restante ; corriger une entrée,
      c'est la retirer puis en ajouter une ;
    - les droits : ni « Ajouter un prix » ni « Retirer » pour un utilisateur en lecture seule ;
    - quand la lecture des prix échoue, la fiche l'écrit et n'offre ni « Ajouter un prix » ni « Retirer » ; quand la
      lecture des types échoue, le sélecteur ne propose que le type courant ; dans les deux cas l'enregistrement
      reste possible ;
    - « Modifier » relit l'article : la fiche montre le prix du jour, même si la liste date de la veille ;
    - un article modifié entre-temps par quelqu'un d'autre : l'enregistrement, l'ajout ou le retrait est refusé, et
      **la saisie est abandonnée** : le formulaire entier, prix compris, et la saisie de la section Prix sont
      remplacés par l'article relu ; rien de ce qui avait été tapé n'est enregistré ; vérifier l'article, puis
      ressaisir ; un prix refusé ainsi n'est pas ajouté ; la confirmation de retrait ouverte se ferme ; si la relecture
      échoue, la saisie reste, le message le dit, et l'on réessaie ;
    - le jour ou le prix du jour changé pendant la saisie, prix touché ou non : l'enregistrement s'arrête ; un prix non
      retouché prend le nouveau prix, un prix retapé reste à revoir ; enregistrer de nouveau ; si la vérification
      échoue, l'enregistrement est refusé et l'on réessaie ; si quelqu'un a aussi modifié l'article, la saisie est
      abandonnée comme pour un article modifié entre-temps ;
    - pendant une écriture, les boutons d'écriture sont inactifs, et « Annuler » comme Échap ne ferment pas le
      dialogue avant la fin ; « Échap » ne ferme que la confirmation d'un retrait quand elle est ouverte ;
    - si la fiche ne peut pas lire l'article, elle ne s'ouvre pas et le dit ;
    - une autre erreur d'un ajout ou d'un retrait de prix s'écrit dans la section, la saisie reste et l'historique est
      relu ;
    - un type non reconnu reste inchangé à l'enregistrement tant que le sélecteur n'est pas touché ;
    - un prix retapé dans la fiche gagne à partir d'aujourd'hui ; après l'ajout d'un prix qui change le prix du jour,
      un avis le rappelle ;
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
      les réécrire. **Les tests du client API (chaîne de requête de `priceDate`) appartiennent à la seule 70-1b-1**
      (AC-1) ; la 70-1b-2 ne les écrit pas. Les deux touchent aussi les quatre catalogues et `i18n-keys.test.ts` (`sitesTotal`, chacune dans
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
- [ ] T6 — textes et catalogues (AC-13 : `MOTIFS_DYNAMIQUES`, `CARDINALITES`, `SITES_GABARIT_ATTENDUS`, titre du
      test à 11 préfixes et 13 sites, `sitesGabarit`, `sitesNonResolus`, `sitesTotal`) ; « 32 tables » et sa garde
      (AC-12).
- [ ] T7 — E2E (AC-11) ; mutations (AC-15).
- [ ] T8 — recette visuelle (AC-16) ; manuel (AC-17) ; notes de version. **Contrôle de forme avant la revue** : sur
      le `.tex` neuf et sur le PDF aplati, aucune phrase de plus de 25 mots. Commande, sur le PDF aplati :
      `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed 's/\([.!?;:]\) /\1\n/g' | awk 'NF>25 {print NF": "$0}'` (sa
      sortie, restreinte aux phrases neuves ou retouchées, doit être vide) ; sur le `.tex`, les phrases neuves se
      relisent dans la diff. Et `grep -nEi '#[0-9]{3,}|\bversions?\b|\bDP?[0-9]+\b|décision|story|epic'` sur le texte
      neuf ou retouché : **chaque occurrence se lit à la main** ; une occurrence n'est tolérée que si le mot est pris
      dans son sens courant, sans désigner une version de Kesh ; le résultat se consigne au Dev Agent Record.
- [ ] T9 — gates (AC-18).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal, **port 3701**, bases **`kesh_701`** et **`kesh_e2e_701`** (si
la 70-1b-2 se développe en même temps, elle prend d'autres ressources : port 3702, bases `kesh_702`).
Montage Playwright : `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`,
`KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Angles morts assumés

- **Fenêtre du recalage (E7, DP17)** : quelques millisecondes entre la réponse de `getProduct` et l'arrivée du `PUT`.
  Un passage de minuit exactement là écrit le prix à la nouvelle date. Seul un paramètre de date côté serveur la
  fermerait ; la fiche ne l'affirme pas fermée.
- **Écriture déjà partie, dialogue fermé (E5, jeton)** : l'écriture n'est pas annulée côté serveur ; seule sa suite
  dans le dialogue l'est.

### Hors périmètre

- **Le verrou d'édition** d'un article : renvoyé à plus tard, issue **#1821** (milestone « Plus tard »).
- **La fusion automatique** des saisies après un 409 (le patron `companyEditConflict` de la société et des comptes
  bancaires) : écartée par DP15.
- **Le repli de TVA** d'`openEdit` (`vatOptions[0]` pour un taux inactif) : antérieur à la story, tracé par l'issue
  **#1854** (P2, ouverte le 2026-12-03) ; la story **garde le comportement existant** (E5). *(Dépassé le 2026-12-06 : #1854 est corrigée par la 89-7, P1 ; la story garde désormais les règles de la 89-7, voir l'encadré en tête.)*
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
  prix : l'action est refusée et le dialogue reste ouvert ; l'article et son historique sont relus ; *(la saisie
  gardée et le message d'origine sont remplacés par DP16)* ; la
  `version` tenue devient celle de la relecture ; jamais de message de succès, jamais de fermeture. Le verrou
  d'édition est renvoyé à plus tard (**#1821**). La relecture à l'ouverture de « Modifier » est gardée. Le recalage à
  l'enregistrement devient simple : si la relecture montre que le prix du jour a changé, l'enregistrement s'arrête,
  les champs sont mis à jour et un message le dit ; l'utilisateur réenregistre ; si la relecture échoue,
  l'enregistrement est refusé avec « réessayez ».
- **DP16 (2026-12-03, option b, numérotée par la fiche)** — **La saisie est abandonnée après un 409.** Sur un 409
  `OPTIMISTIC_LOCK_CONFLICT` d'un enregistrement, d'un ajout ou d'un retrait : tout le formulaire, prix compris, et la
  saisie de la section Prix sont remplacés par l'article et l'historique relus, la `version` relue devenant celle du
  dialogue ; le dialogue reste ouvert, aucun succès n'est annoncé ; le message dit « L'article a été modifié
  entre-temps ; vos modifications n'ont pas été enregistrées. Vérifiez-le, puis ressaisissez-les. » ; si la relecture
  échoue, le dialogue reste ouvert avec un message « réessayez » et la `version` inchangée ; toute confirmation de
  retrait ouverte se ferme. Cette décision règle H1 et H2 de la validation P1 (prix non touché devenu « touché » ;
  valeurs du collègue rétablies en silence).
- **DP17 (2026-12-03, ex-Q10)** — **Relecture avant chaque enregistrement.** Avant tout enregistrement, l'écran relit
  l'article, que le prix ait été touché ou non ; l'enregistrement s'arrête, avec un message, si le jour ou le prix du
  jour a changé depuis l'ouverture (E7). *Motif* : un prix touché, enregistré après minuit, écrirait au jour suivant et
  remplacerait l'entrée annoncée pour ce jour. Fenêtre résiduelle de quelques millisecondes : angle mort assumé.

## Notes de version

- La fiche d'un article montre son **type** et ses **prix datés** ; on y annonce un nouveau prix à une date future,
  rappelé sous le champ prix.
- Le prix modifié dans la fiche vaut à partir d'aujourd'hui ; un prix futur ou passé se saisit dans la section des
  prix datés. Retirer un prix demande une confirmation ; un utilisateur en lecture seule ne voit ni « Ajouter un
  prix » ni « Retirer ».
- Le catalogue montre le type de chaque article ; la colonne Prix est le prix d'aujourd'hui.
- Choisir le type « Loyer » à la création d'un article propose la TVA à 0 %.
- « Modifier » relit l'article : un prix annoncé entré en vigueur depuis le chargement de la liste n'est plus écrasé.
  Si le jour ou le prix du jour change pendant la saisie, l'enregistrement s'arrête et le dit.
- La page d'export annonce 32 tables, les prix des articles compris.
- Corrigé : le prix d'un article se rouvre sous sa forme la plus courte (`0.1250` → `0.125`), sauf s'il se lirait
  ambigu (#881) ; un article modifié entre-temps par quelqu'un d'autre ne ferme plus le formulaire : l'enregistrement
  est refusé, l'article relu remplace la saisie, et l'on vérifie puis ressaisit (#1371).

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
