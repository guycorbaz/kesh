# Story 70-1b : prix datés et type de produit — l'écran du catalogue et la saisie d'une facture

Status: split

> **Découpée le 2026-12-03** (signal de splitting de la validation P3 du 2026-12-03, déclaré au Project Lead ;
> décision du Project Lead : simplifier et découper — pas de fusion automatique sur la fiche de l'article, verrou
> d'édition renvoyé à #1821). Cette fiche ne se développe pas ; elle garde son historique de validation. Elle est
> remplacée par :
> - **`70-1b-1-fiche-article-prix-dates.md`** — la fiche de l'article : type, section Prix, droits, confirmation,
>   #881, colonne Type, « 32 tables », relecture à l'ouverture, refus simple d'un 409 (#1371), recalage simple ;
> - **`70-1b-2-facture-prix-dates.md`** — la facture : sélecteur et étiquette « prix au <date> », avis au changement
>   de date (DP6).
>
> La validation P3 du 2026-12-03 (Opus, 0/0/1/11, rapport `kesh-gate-logs/701/70-1b-validation-P3.md`) n'est pas
> remédiée ici : ses correctifs qui tiennent encore sont repris par les deux fiches filles.

*(Historique : statut ramené à `drafted` le 2026-12-03 après les validations P1 (2 HIGH, 3 MEDIUM) et P2 (2 MEDIUM,
9 LOW) de cette date, remédiées.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**, **D6**, **D8**. Issues : **#1832**,
au service de **#223**. **Dépend de la 70-1a** (migration, règle du prix à une date, routes) : elle ne se développe
qu'une fois la 70-1a close et fusionnée dans `epic/70-factures-recurrentes`. Seconde moitié du découpage de la 70-1
(2026-12-02, six modules). **Dépend aussi, pour son manuel, de l'Epic 77** (Q8, sous réserve de l'arbitrage du Project
Lead) : elle se développe, **sous réserve de l'arbitrage (Q8)**, **après** l'entrée de la 77-1a et de la 77-0.

## Story

En tant que comptable,
je veux voir et tenir sur la fiche d'un article son **type** et ses **prix datés**, et que la ligne de facture reprise
du catalogue prenne **le prix en vigueur à la date de la facture**,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-i18n` (textes de l'écran, quatre locales), `frontend/src/lib/features/products` avec
`routes/(app)/products` (le domaine des articles), le domaine des factures du frontend
(`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`, `lib/features/invoices/invoice-lines.ts`), et,
pour le seul texte « 32 tables » (AC-13), `routes/(app)/export`. Aucun crate serveur de production (`kesh-i18n` ne
change que par ses catalogues `.ftl` ; la garde de l'AC-13 est un test de `kesh-api`). Borne de cinq respectée.

## Le code actuel (lu à `epic/70-factures-recurrentes` = `e23c3e9ad` — v0.23.0 et 70-1a —, relu à la validation P1 du 2026-12-03)

*Les numéros de ligne ci-dessous sont ceux de cette base ; ils se relisent au développement (les désignations par titre
ou par nom de fonction font foi).*

- **Écran du catalogue** `frontend/src/routes/(app)/products/+page.svelte` (865 lignes) : tableau (nom, description,
  prix, TVA, actions ; l. 579-608), dialogue de création et de modification (l. 674 et suivantes) avec nom,
  description (`maxlength={1000}`, l. 707), prix, TVA, compte de produit ; `openEdit` (l. 303) remet le prix à deux
  décimales par `fixed.replace(/(\.\d{2})0+$/, '$1')` (l. 312, **#881**) ; le `PUT` envoie `version: editing.version`
  (l. 439) ; sur 409 `OPTIMISTIC_LOCK_CONFLICT`, le formulaire se ferme (l. 451-456, **#1371**) ; « Modifier » n'est
  offert qu'aux articles actifs (l. 631) ; la page ne lit aucun rôle (`authState` absent).
- **Client API et types** : `frontend/src/lib/features/products/products.api.ts`, `products.types.ts`
  (`ProductResponse`, `ListProductsQuery` — sans date ni type), `product-helpers.ts`.
- **Sélecteur d'articles** `frontend/src/lib/components/invoices/ProductPicker.svelte` (125 lignes) : `listProducts({
  search, includeArchived: false, limit: 50 })` (l. 48), sans date ; `onSelect(p)` rend l'article.
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` : `date` (l. 193, `todayLocal()`
  par défaut), `onProductSelect` (l. 526) recopie nom, prix (`unitPriceFieldValue`), taux, compte dans une **ligne
  neuve**. La ligne ne garde pas le produit : une fois saisie, elle est à l'utilisateur. `LigneFormulaire`
  (`features/invoices/invoice-lines.ts` l. 31-43) n'a pas de champ d'article ; `initLines` et `reloadFromServer`
  (l. 871-890, `date = fresh.date`) passent par `ligneDepuisReponse`.
- **Tests Vitest** : les mocks de `products.api` de `InvoiceForm.test.ts` (l. 55-57) et de `products-page.test.ts`
  (l. 49-54) n'exportent que `listProducts` (et create/update/archive pour le second) ; `products-page.test.ts`
  l. 284-296 éditent le prix d'un article existant (`#form-price`, 48-10).
- **i18n** : `i18n-keys.test.ts` (`frontend/src/lib/shared/`) : `sitesTotal: 4114` (l. 1376), `MOTIFS_DYNAMIQUES` et
  `sitesGabarit` ; `frontend/scripts/lint-i18n-ownership.js` (`keyBelongsToFeature`, l. 184) : dans
  `features/products`, une clé `product-…` n'appartient pas à la feature `products`.
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Catalogue produits* (l. 1690), *Création d'un produit*
  (l. 1694, prix l. 1703), *Création d'une facture* (l. 1724, bouton *Depuis catalogue* l. 1735 ; « la ligne ne
  reste pas liée à lui » l. 1736). **Ces lignes sont celles d'avant l'Epic 77** : la 77-1a réécrit tout
  `\section{Facturation QR Bill}` et la 77-0 découpe le manuel en un fichier par chapitre (Q8). La story désigne les
  sections **par leur titre**, jamais par une ligne.
- **E2E** : `frontend/tests/e2e/products.spec.ts`, `product-revenue-account.spec.ts`, `invoices.spec.ts`,
  `invoice-line-reorder.spec.ts` (créent des articles par l'API).

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend ce prix. La liste du sélecteur affiche le prix **à
  cette date** et dit « prix au <date> » (date formatée par `formatSwissDate`, texte par `i18nMsg`, clé `invoice-…` :
  `ProductPicker.svelte` n'a aujourd'hui aucun texte traduit). La date n'est envoyée que si elle est **stockable** au
  sens du garde partagé `estDateStockable` (`shared/utils/date-filtre.ts` l. 19-25 : format, année ≥ 1000, date
  réelle ; borne du serveur, 70-1a F8), jamais par une expression réécrite à la main ; vide ou incomplète, le
  paramètre est **omis** et le serveur prend le jour de Zurich, que l'étiquette reprend de `priceDate` dans la réponse
  (jamais `todayLocal()`). Avant le premier prix d'un article, le premier prix (DP4).
- **E2 — changer la date d'un brouillon ne réécrit aucune ligne ; un avis propose (DP6).** Une ligne saisie appartient
  à l'utilisateur ; Kesh ne la touche pas sans geste.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` (`features/invoices/invoice-lines.ts`) gagne
    `_productId?: number` et `_pickedPrice?: string`, jamais envoyés au serveur (comme `_uiKey`) ; `onProductSelect`
    les pose ; `addFreeLine`, `addCommentLine` et `ligneDepuisReponse` ne les posent pas. La ligne de facture ne garde
    pas l'article côté serveur (70-1a F6, F8) : **un brouillon enregistré puis rouvert n'a plus de lien**, et l'avis
    ne vaut que pour les lignes prises au catalogue **dans la même saisie**. Limite **assumée et écrite au manuel**
    (DP11, option (a)) ; la colonne `invoice_lines.product_id`, qui la lèverait, est à étudier avec la 70-2 (fichier
    d'epic).
  - **Ligne éligible** : chiffrée, `_productId` posé, prix inchangé depuis le choix (`unitPrice` égal à `_pickedPrice`,
    comparé en `Big`). Une ligne dont le prix a été retapé sort de l'avis ; la description ne compte pas. Un
    `unitPrice` illisible pour `Big` ne lève pas d'exception : la ligne est inéligible.
  - **Déclencheur** : le seul geste sur le champ date (`onchange`), après la garde d'E1 (`estDateStockable`), un délai
    de 300 ms et une garde de séquence contre les réponses tardives ; **jamais** un `$effect` sur `date` (l'ouverture
    d'un brouillon et `reloadFromServer`, qui écrit `date = fresh.date`, ne doivent rien proposer). `reloadFromServer`
    (l. 871-890, qui remplace `lines`) **efface** l'avis affiché.
  - **Calcul** : un `GET /api/v1/products/{id}?priceDate=<nouvelle date>` par article distinct des lignes éligibles ;
    avis pour les seules lignes dont le prix rendu diffère ; aucun avis sinon ; un échec de lecture n'affiche pas
    d'avis et ne bloque jamais l'enregistrement.
  - **Contenu** : bandeau `role="status"` sous la date : « Au <date>, le catalogue donne d'autres prix » et la liste
    (ligne, description, prix actuel → prix du catalogue) ; boutons **Reprendre ces prix** (en bloc : n'écrit que
    `unitPrice` et `_pickedPrice` des lignes listées, jamais description, taux ni compte) et **Garder les prix
    actuels** (écarte l'avis jusqu'au prochain changement de date). Rien sans geste.
  - **Reprendre, au clic** : les lignes listées se retrouvent par leur `_uiKey` (jamais par leur rang : les lignes se
    déplacent par ↑/↓) ; seules celles **encore présentes et encore éligibles** (`unitPrice` toujours égal à
    `_pickedPrice`) sont réécrites — une ligne retapée, supprimée ou déplacée depuis l'avis n'est ni écrasée ni
    confondue avec une autre ; la valeur écrite dans `unitPrice` et `_pickedPrice` est
    `unitPriceFieldValue(<prix rendu>)` (la forme d'`onProductSelect`, l. 531). Le geste est refusé, comme
    `removeLine` (l. 551-552), pendant `submitting`, `conflictOpen` ou `reloading`.
  - Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons) et l'avoir n'a pas de sélecteur
    d'articles (`ProductPicker` n'a pas d'autre usage) : l'avis ne les concerne pas.
- **E3 — la fiche d'un article montre son historique.** Dans le dialogue de modification :
  - le **type** (liste lue par `GET /api/v1/product-types`, libellés i18n) ; un code inconnu (écrit par une version
    plus récente) s'affiche par une option propre, libellée « Autre (type non reconnu) » pour ne pas se confondre avec
    le vrai « Autre », et, tant que l'utilisateur ne touche pas le sélecteur,
    `productType` est **omis** du `PUT` (absent = inchangé, 70-1a AC-10 ; renvoyer le code serait refusé, 400
    `PRODUCT_TYPE_UNKNOWN`) ;
  - le **champ prix reste** en modification (DP5), pré-rempli du prix en vigueur aujourd'hui, avec l'aide « vaut à
    partir d'aujourd'hui ; pour une autre date, utilisez la section Prix » ; un prix déjà annoncé à une date future est
    rappelé sous le champ (« nouveau prix le <date> » : le plus proche des prix futurs, DP12) ;
  - **#881 (DP10)** : la valeur du serveur (`DECIMAL(19,4)`) entre dans le champ par `unitPriceFieldValue`
    (`features/invoices/unit-price.ts`, celle des lignes de facture, 36-3b) au lieu de
    `fixed.replace(/(\.\d{2})0+$/, '$1')` (`openEdit`, l. 312) : la forme la plus courte, deux décimales au moins
    (`0.1250` → `0.125`, `1000.1230` → `1000.123`, `100.0000` → `100.00`), **sauf** si cette forme serait refusée comme
    ambiguë par la lecture du champ (`classifyPriceInput`, 48-10, #1173) : `33.3330` garde alors ses quatre décimales,
    sans quoi l'article ne se réenregistrerait pas. Les montants **affichés** (tableau du catalogue, section **Prix**)
    gardent `formatPrice` (`product-helpers.ts`, l. 628 de la page) ; `unitPriceFieldValue` ne sert qu'au **champ** prix de
    l'article ;
  - une section **Prix** : tableau des prix datés (date de validité, montant ; le prix **en vigueur aujourd'hui**
    marqué, aujourd'hui étant la `priceDate` rendue par le serveur ; si toutes les entrées sont futures, la marque est
    sur la plus ancienne, DP4), bouton **Ajouter un prix** (date et montant ; date du jour proposée ; « Ajouter » du
    dialogue **inactif** tant que `validFrom` n'est pas stockable — `estDateStockable` : vide, incomplète comme
    `0202`, hors des années 1000 à 9999 —, le motif dit sous le champ ; un 422 du serveur s'affiche de même sous le
    champ) et un bouton
    **Retirer** par ligne, désactivé sur la dernière, son motif dit par un texte relié en `aria-describedby` (non une
    simple infobulle). Le serveur vérifie la `version` avant le décompte des entrées : `PRODUCT_PRICE_LAST_ENTRY` n'est
    donc **pas joignable depuis l'écran** (le bouton désactivé l'empêche) ; son traitement reste défensif (L3) ;
  - **le montant de l'ajout se lit comme le champ prix de l'article (P1-M1)** : le même lecteur —
    `classifyPriceInput` et `normalizePriceInput`, déjà employés par la page (DRY) —, le même message sous le champ.
    `1.250` est refusé comme ambigu ; `1'250` et la virgule sont admis ; quatre décimales au plus. « Ajouter » reste
    **inactif** tant que le montant est vide, illisible ou ambigu, et ce qui part au serveur est la valeur normalisée,
    jamais la saisie brute. Un refus 400 du serveur sur le prix (borne, décimales) s'affiche sous le champ du montant,
    comme le 422 sous la date ;
  - **droits (DP13)** : « Ajouter un prix » et « Retirer » sont **masqués** (absents du DOM, non désactivés) pour un
    utilisateur en lecture seule — rôle `Consultation` ; affichés pour `Admin` et `Comptable`, selon le patron `canWrite`
    d'`OpenItemsScreen.svelte` (l. 107-108, `authState.currentUser?.role`) ; le tableau des prix reste lisible.
    Le serveur refuse déjà ces écritures au rôle `Consultation` (`comptable_routes`, 70-1a AC-10) ;
  - **confirmation avant « Retirer » (DP13)** : un dialogue **imbriqué** dans celui de l'article (le patron de la
    confirmation d'archivage, `+page.svelte` l. 819, est de premier niveau) nomme l'entrée retirée (date formatée,
    montant) ; « Annuler » et Échap ne ferment **que** la confirmation, sans rien toucher ; seul « Retirer » du
    dialogue appelle `removeProductPrice` ;
  - **ouverture : l'article se relit (P1-H1, 2026-12-03)** : `openEdit` n'ouvre pas le dialogue depuis l'élément de
    `products`, chargé une seule fois et possiblement périmé (un onglet resté ouvert la veille d'un prix annoncé). Il
    relit l'article (`getProduct(id)`, sans `priceDate` : le jour de Zurich) **et** son historique
    (`listProductPrices`) **avant** de remplir `base` et le formulaire : le prix du champ, la `version` tenue et la
    `priceDate` qui sert de marque « en vigueur » viennent de cette lecture, et l'élément de `products` est remplacé par
    l'article relu (le tableau montre le prix du jour). Si `getProduct` échoue, le dialogue ne s'ouvre pas et un message
    le dit (rien n'est rempli depuis une donnée possiblement périmée) ; si l'article relu est **archivé** (`active =
    false`, `getProduct` rend 200), le dialogue s'ouvre directement dans l'état « archivé » de l'article archivé
    entre-temps (ci-dessous) : champs visibles, « Enregistrer », « Ajouter un prix » et « Retirer » neutralisés,
    message, liste rechargée ; l'échec de `listProductPrices` suit P3-L4 ;
  - **la base du dialogue** : à `openEdit`, l'écran garde une copie `base` des valeurs du formulaire telles que
    posées (nom, description, prix — forme `unitPriceFieldValue` —, TVA, compte, type ; code inconnu compris), puis
    la remplace à chaque **recalage** (après un ajout, un retrait ou une relecture). Un champ est **touché** quand sa
    valeur diffère de `base` (le prix : `normalizePriceInput(champ)` comparé en `Big` à `base.prix` — `1'250.00` ou `1250,00`
    retapés à l'identique de `1250.00` ne sont **pas** touchés ; seul un texte illisible ou ambigu est tenu pour
    touché) — non un drapeau de geste : un prix retapé
    puis remis à sa valeur n'est pas touché. `vatTouched` (E5) est remis à `false` par `openCreate`, les `$state` de
    la page survivant à la fermeture du dialogue (`+page.svelte` l. 285-300) ;
  - **après chaque ajout ou retrait**, l'écran remplace l'article tenu par le dialogue **et l'élément de `products`**
    par l'article rendu (nouvelle `version` et prix du jour : le `PUT` suivant, comme un « Modifier » rouvert après
    « Annuler » ou un « Archiver », ne part pas en 409, et le tableau montre le prix du jour) et recharge la section ;
    si le champ prix n'est pas touché, il est recalé sur le `unitPrice` rendu — sans quoi l'enregistrement du
    formulaire écrirait l'ancien prix à la date du jour et remplacerait celui qu'on vient d'ajouter (70-1a F5) ; s'il
    l'est, la saisie est gardée et, **si le prix rendu diffère de l'ancien `base.prix`** (l'ajout ou le retrait a
    changé le prix du jour), un avis le dit (« votre prix sera enregistré à partir d'aujourd'hui ; le catalogue
    donne <prix rendu> ») — un prix annoncé à une date future ne change pas le prix du jour et n'appelle aucun avis
    (P3-L5) ; dans les deux cas `base.prix` prend le prix rendu ;
  - **lectures qui échouent** (P3-L4) : si `listProductPrices` échoue à l'ouverture, la section Prix montre un
    message d'erreur, sans « Ajouter un prix » ni « Retirer », et le reste du dialogue reste utilisable ; si
    `listProductTypes` échoue, le sélecteur ne propose que le type courant (ou « Autre » à la création, le serveur
    prenant `other` par défaut) ; aucun des deux n'empêche d'enregistrer ;
  - **recalage du prix à l'enregistrement, dialogue ouvert à cheval sur minuit** (P1-H1, qui remplace l'angle mort de
    P3-L6) : le champ prix, rempli du prix en vigueur à l'ouverture, partirait avec l'ancien prix après qu'un prix
    annoncé est entré en vigueur, et l'entrée du jour du `PUT` (70-1a F5) l'écraserait **sans aucun signe** (le tableau
    afficherait la valeur réécrite). Parade : à « Enregistrer », **si le champ prix n'est pas touché**, l'écran relit
    l'article (`getProduct`) ; si le prix du jour rendu diffère de `base.prix`, le prix envoyé est le **prix rendu**
    (le champ et `base.prix` sont recalés) et un avis le dit (« le prix du jour a changé pendant votre saisie ; il est
    conservé »). **La `version` envoyée avec ce `PUT` reste celle tenue par le dialogue, jamais celle de la relecture
    d'enregistrement** : si la relecture rend une autre `version` (un collègue a modifié le nom ou la TVA entre-temps),
    le 409 qui suit ouvre la fusion de #1371, et le `PUT` ne rétablit pas en silence les anciens champs de `base`.
    Le recalage recharge aussi la section Prix et la `priceDate` qui marque « en vigueur » (la marque n'est plus celle
    de l'ouverture). Si le prix est touché, la saisie part telle quelle : c'est un geste de l'utilisateur, à partir
    d'aujourd'hui (DP5). Une relecture qui échoue n'empêche pas l'enregistrement. Aucune issue à ouvrir : le cas est
    couvert ici, et aucune décision du Project Lead n'a classé ce point hors périmètre ;
  - **refus de l'ajout ou du retrait, par `err.code`** : `PRODUCT_PRICE_DATE_TAKEN` et `PRODUCT_PRICE_LAST_ENTRY` →
    message du serveur sous le champ, saisie de la section gardée, aucune relecture ; `OPTIMISTIC_LOCK_CONFLICT` →
    relecture de l'article et **fusion à trois voies complète de #1371 ci-dessous** (sur `base`, l'article relu et la
    saisie du formulaire de l'article), saisie de la section (date et montant) gardée ; `ILLEGAL_STATE_TRANSITION` →
    traitement de l'article archivé (ci-dessous) ;
  - **#1371 (DP10) — un conflit 409 du `PUT` ne ferme plus le formulaire** : aujourd'hui, `OPTIMISTIC_LOCK_CONFLICT`
    remet `editing = null`, ferme le dialogue et ouvre « Conflit de version » (`+page.svelte` l. 451-456), et la
    saisie est perdue. Désormais le dialogue **reste ouvert** ; l'écran relit l'article (`getProduct`) et applique la
    **fusion à trois voies** déjà en place sur `main`, `companyEditConflict`
    (`features/settings/company-conflict.ts` l. 17-27 et 80 ; étendue aux comptes bancaires par l'Epic 73,
    `bank-account-conflict.ts`), réutilisée telle quelle (DRY) sur `base`, l'article relu et la saisie : un champ
    **non touché** prend la valeur relue (`merged` : aucun travail perdu, et le `PUT` suivant ne rétablit pas
    l'ancienne valeur sur l'écriture d'un collègue — pour le prix, il n'écrit pas une entrée du jour qui remplacerait
    celle qu'un collègue vient d'ajouter) ; un champ **modifié des deux côtés** à des valeurs différentes (`changed`)
    est montré dans un avis du dialogue (valeur enregistrée ailleurs, saisie gardée) ; `already-saved` : le dialogue
    **se ferme**, un message de succès le dit (« Ces valeurs étaient déjà enregistrées »), l'élément de `products` est
    remplacé par l'article relu et rien n'est renvoyé (usage de la 73-1a, `bank-accounts/+page.svelte`).
    Normalisateurs : prix en `Big`, TVA en `Big`, type (un code inconnu relu reste omis du `PUT` tant que le
    sélecteur n'est pas touché) ; **valeurs ramenées à la forme canonique de chaîne** que `companyEditConflict`
    compare (`CompanyFieldValue`), pour `base`, l'article relu et la saisie à l'identique — l'identifiant du compte
    (nombre ou `null`) en décimal, vide pour `null` —, sur le patron de `bankAccountConflictValues`
    (`features/bank-accounts/bank-account-conflict.ts`, Epic 73) ; **l'affichage** de ces champs ne passe jamais par
    cette forme. **Avis** (DRY, P3-L1) : la fonction `conflictNotice` et, **par champ**, le composant
    `CompanyConflictNotice` (`features/settings/`, avec `field` et un `testid`, comme la page des comptes bancaires de
    la 73-1a) sont réutilisés ; son avis **de bloc** (sans `field`) dit « la société » et ne sert pas : l'avis de bloc
    du dialogue est propre à la page (clés `products-…`, région vive `role="status"` présente dès l'ouverture, vide
    jusqu'au conflit — la règle de la revue P2 de la 34-6 —, non un `role="alert"` créé avec son texte). L'article relu remplace l'article tenu par le dialogue et
    l'élément de `products` (nouvelle `version`), `base` prend ses valeurs, la section des prix se recharge ;
    l'utilisateur enregistre de nouveau ou annule. Si la relecture échoue (réseau, ou 404 d'un article devenu
    introuvable), le dialogue reste ouvert avec la saisie et un message ; rien n'est enregistré. Le dialogue
    « Conflit de version » reste pour l'archivage (l. 494-497), hors de #1371 ;
  - **un article archivé entre-temps** (un autre onglet ou un collègue) : le `PUT`, l'ajout et le retrait d'un prix
    rendent 409 `ILLEGAL_STATE_TRANSITION` — la garde d'archivage du dépôt passe **avant** la `version`
    (`repositories/products.rs`, fonction `update`, l. 641-650) — et non `OPTIMISTIC_LOCK_CONFLICT` ; `getProduct` d'un
    article archivé rend 200 (`FIND_BY_ID_SCOPED_SQL`, l. 59, ne filtre pas `active`). L'écran traite ce code à
    part : le dialogue reste ouvert avec un message (« cet article a été archivé ; il ne se modifie plus »), la saisie
    visible, « Enregistrer », « Ajouter un prix » et « Retirer » neutralisés, la liste rechargée (`loadProducts`) ;
  - un article **archivé** n'offre pas « Modifier » (`+page.svelte` l. 631, `{#if p.active}`) : son historique n'est
    pas visible à l'écran ; dit au manuel, avec le refus d'un article archivé pendant sa modification.
- **E4 — le tableau du catalogue** gagne la colonne **Type** (les `colspan="5"` des lignes vide et de chargement,
  l. 613 et 616, passent à 6) ; la colonne **Prix** est le prix en vigueur aujourd'hui.
  La marque « nouveau prix le <date> » d'un prix **à venir** figure **sur la fiche de l'article seulement** (E3, DP12),
  **pas dans le tableau du catalogue** : la liste de la 70-1a ne rend pas le prochain prix, et un `GET …/prices` par
  ligne serait un N+1.
- **E5 — la proposition du type (D6), à la création seulement (DP14).** Dans le dialogue de **création**, choisir
  « Loyer » **propose** le taux à 0 % (le taux rendu par `GET /api/v1/product-types`, `proposedVatRate`, retrouvé parmi
  les taux **actifs** en `Big`, non en chaîne) si l'utilisateur n'a pas déjà choisi un taux dans ce dialogue (drapeau
  `vatTouched`) — un avis le dit (« proposé pour un loyer : TVA exclue, art. 21 LTVA, sauf option ») ; le champ reste
  modifiable ; aucun taux à 0 % actif : rien n'est proposé, et l'avis ne paraît pas ; `vatTouched` est remis à
  `false` à chaque `openCreate`. Repasser à un autre type ne
  remet pas l'ancien taux. **En modification d'un article existant, changer le type ne touche jamais au taux** et
  n'affiche pas l'avis. **Aucun compte de produits n'est proposé selon le type** (DP8).

## Critères d'acceptation

1. **Types et client API** : `ProductResponse` gagne `productType` et `priceDate` (la date **demandée**, 70-1a F8) ;
   `ListProductsQuery` et `getProduct` gagnent `priceDate` ; nouvelles fonctions `listProductPrices` (réponse
   `[{ id, validFrom, unitPrice }]`, 70-1a F8), `addProductPrice`, `removeProductPrice`, `listProductTypes` ;
   `CreateProductRequest` et `UpdateProductRequest` (`products.types.ts` l. 39-64) gagnent `productType?` —
   **facultatif**, contre la convention « non optionnel » du fichier, justifié en doc-comment (absent = inchangé au
   `PUT`, 70-1a AC-10 ; le code inconnu doit pouvoir être omis) ; tests
   Vitest de la chaîne de requête (`priceDate` présent, absent) ; la garde « omis s'il est incomplet »
   (`estDateStockable`) appartient à l'**appelant** (le sélecteur, AC-2), non au client API, qui envoie ce qu'on lui
   donne. Les mocks de `products.api`
   d'`InvoiceForm.test.ts` (l. 55-57) et de `products-page.test.ts` (l. 49-54) sont étendus (`getProduct`,
   `listProductTypes`, `listProductPrices`, `addProductPrice`, `removeProductPrice`) ; le mock de `listProducts` et
   de `getProduct` **applique la règle du prix à une date** sur `priceDate` (DP4 compris), sans quoi N1 ne mordrait
   pas.
2. **Sélecteur et formulaire de facture (E1)** : `ProductPicker` reçoit `priceDate` du formulaire ; la ligne reprend le
   prix à cette date. Vitest (`describe` à part, en fin d'`InvoiceForm.test.ts`) : facture datée du 2027-01-15, article
   à 1000.00 dès sa création et 1100.00 au 2027-01-01 → la ligne porte 1100.00 **et**
   `listProductsMock.mock.calls[…][0].priceDate === '2027-01-15'` ; datée du 2026-12-20 → 1000.00 ; datée d'avant le
   premier prix → le premier prix (DP4) ; date incomplète (année 0202) → paramètre omis, aucun toast d'erreur ; **étiquette « prix au
   <date> » (M2 de la P2)** : facture à date valide → l'étiquette porte cette date, formatée par `formatSwissDate` ;
   date vide ou incomplète → l'étiquette porte la `priceDate` **de la réponse** du serveur (mock rendant une date
   distincte du jour de l'horloge simulée, pour que `todayLocal()` ne passe pas).
2b. **L'avis de DP6 (E2)**, Vitest :
   - (a) deux lignes prises au catalogue (1000.00 ; article à 1100.00 au 2027-01-01), puis date changée au 2027-01-15 :
     l'avis liste les deux lignes, **les lignes restent à 1000.00** ;
   - (b) « Reprendre ces prix » met 1100.00 dans `unitPrice` seulement (description, taux et compte inchangés) ; un
     nouveau changement de date propose de nouveau ;
   - (c) une ligne dont le prix a été retapé n'est pas listée ; (d) une ligne libre ou de commentaire non plus ;
   - (e) un brouillon ouvert (`invoice` fourni) n'affiche **aucun** avis et n'appelle **aucun** `getProduct`, ni à
     l'ouverture ni après `reloadFromServer` ;
   - (f) date vide ou incomplète (`0202`) : aucun appel ; (g) deux changements de date **espacés de plus de 300 ms**
     (minuteries simulées), la réponse du premier résolue **après** celle du second (promesses différées) : seul
     l'avis du second s'affiche ; (h) « Garder les prix actuels » écarte l'avis ; (i) échec du `GET` : pas d'avis,
     enregistrement possible ;
   - (k) prix d'une ligne listée retapé **après** l'affichage de l'avis, puis « Reprendre » : cette ligne n'est pas
     réécrite, les autres le sont ; (l) une ligne listée supprimée, une autre déplacée par ↑/↓, puis « Reprendre » :
     seules les lignes encore présentes, retrouvées par `_uiKey`, sont réécrites ; (m) `reloadFromServer` efface
     l'avis ; « Reprendre » refusé pendant `submitting` ;
   - (j) **renvoyé à la revue du code d'intégration** (la 75-2 n'est pas dans la base de départ, T0) ; si la story 75-2
     y est : l'avis et « Reprendre » sont inactifs quand l'issue de
     l'enregistrement est inconnue (`unknownOutcome`), comme les autres gestes de saisie qu'elle gèle.
3. **Fiche de l'article (E3, E5)**, Vitest pour chaque état : type (liste lue du serveur ; code inconnu affiché
   « Autre (type non reconnu) » et **absent du corps du `PUT`** tant que le sélecteur n'est pas touché) ; champ prix en modification
   (DP5 : prix modifié → `updateProduct` reçoit le nouveau `unitPrice` ; prix inchangé → la même valeur ; aide « vaut à
   partir d'aujourd'hui ») ; **rappel du prix futur (M2 de la P2, DP12)** : un article à deux prix futurs affiche
   « nouveau prix le <date> » du **plus proche** ; sans prix futur, aucun rappel ; le tableau du catalogue n'en porte
   pas (AC-4) ; section des prix (marque du prix en vigueur à la `priceDate` du serveur ; toutes futures →
   marque sur la plus ancienne) ; ajout, retrait ; un test par code de refus : `PRODUCT_PRICE_LAST_ENTRY` et
   `PRODUCT_PRICE_DATE_TAKEN` (message du serveur sous le champ, **saisie de la section gardée**, aucun `getProduct`),
   `OPTIMISTIC_LOCK_CONFLICT` (relecture), `ILLEGAL_STATE_TRANSITION` (ci-dessous) ; `validFrom` vide ou `0202` →
   « Ajouter » inactif, motif sous le champ, aucun appel ; **après un ajout comme après un retrait, le `PUT` suivant
   envoie la nouvelle `version`**, et un prix du jour ajouté puis le formulaire enregistré sans toucher au prix
   renvoie le prix ajouté ; prix **touché** puis ajout → saisie gardée et avis ; prix retapé puis remis à sa valeur,
   puis ajout → non touché, recalé ; ajout, « Annuler », puis « Archiver » ou « Modifier » de la même ligne → aucun
   409 (élément de `products` remplacé), tableau au prix du jour ; et encore :
   - **article lu la veille (P1-H1)** : la liste a été chargée avec un prix A ; le serveur rend maintenant B (un prix
     annoncé est entré en vigueur) ; « Modifier » appelle `getProduct` et `listProductPrices`, le champ porte B, et
     « Enregistrer » sans toucher au prix envoie `unitPrice` B et la `version` relue (jamais A) ; **à cheval sur
     minuit** : dialogue ouvert avec A, puis `getProduct` rend B à l'enregistrement, prix non touché → le `PUT` porte B
     et l'avis « le prix du jour a changé » paraît ; prix **touché** → la saisie part telle quelle, sans relecture
     imposée ; `getProduct` en échec à l'ouverture → dialogue fermé, message ; en échec à l'enregistrement → le `PUT`
     part quand même ;
   - **montant de l'ajout (P1-M1)** : `1.250` → « Ajouter » inactif, message d'ambiguïté sous le champ, aucun appel ;
     `1'250` et `1250,50` → admis, `addProductPrice` reçoit `1250` et `1250.50` (valeur normalisée) ; cinq décimales ou
     texte illisible → inactif ; refus 400 du serveur sur le prix → message sous le champ du montant, saisie gardée ;
   - **`Retirer` sur la dernière entrée (L3)** : le bouton est désactivé et son motif est relié par `aria-describedby` ;
     le test d'un `PRODUCT_PRICE_LAST_ENTRY` rendu par le serveur est **défensif** (message sous la ligne, aucune
     relecture), non un parcours de l'écran ;
   - **`version` au recalage d'enregistrement (M1 de la P2)** : prix non touché, `getProduct` rend le prix B et la
     `version` +1 ; `updateProduct` est appelé avec **la `version` tenue par le dialogue** (non celle de la relecture)
     et le prix B ; un 409 simulé de ce `PUT` ouvre la fusion de #1371 (dialogue ouvert, `getProduct` rappelé) ;
   - **article archivé à l'ouverture (L1 de la P2)** : `getProduct` rend `active = false` → dialogue ouvert dans l'état
     « archivé » (message, « Enregistrer », « Ajouter un prix » et « Retirer » neutralisés) ;
   - **recalage à cheval sur minuit (L2)** : après le recalage, la section Prix est rechargée et la marque « en
     vigueur » suit la `priceDate` de la relecture ;
   - **« touché » et formes du montant (L4)** : `1'250.00` ou `1250,00` retapés pour un `base.prix` de `1250.00` → non
     touché, recalage joué ;
   - **409 d'un ajout ou d'un retrait (L5)** : `OPTIMISTIC_LOCK_CONFLICT` → `getProduct` rappelé, fusion complète sur
     `base`, article relu et saisie ; le montant et la date saisis dans la section sont gardés ;
   - **proposition de TVA du loyer (E5, DP14)** : à la création, « Loyer » choisi sans taux touché → taux à 0 % et
     avis ; taux déjà choisi (`vatTouched`) → inchangé ; aucun taux à 0 % actif → rien ; deux créations de suite, un
     taux choisi à la première → la seconde propose de nouveau (`vatTouched` remis à zéro) ; **en modification**, un
     article à 8.1 % passé à « Loyer » garde 8.1 %, sans avis, et le `PUT` envoie 8.1 ;
   - **droits (DP13)** : `authState` mocké en `Consultation` → ni « Ajouter un prix » ni « Retirer » dans le DOM, le
     tableau des prix présent ; en `Comptable` et en `Admin` → présents ;
   - **confirmation (DP13)** : « Retirer » ouvre le dialogue qui nomme l'entrée ; « Annuler » → `removeProductPrice`
     jamais appelé ; Échap ferme la seule confirmation (le dialogue de l'article reste ouvert) ; confirmer → appelé
     une fois, avec l'`id` de l'entrée et la `version` tenue ;
   - **#881 (DP10)** : `openEdit` d'un article à `0.1250` → champ `0.125` ; `1000.1230` → `1000.123` ; `100.0000` →
     `100.00` ; `33.3330` → `33.3330` (forme courte ambiguë), et l'enregistrement sans retouche part sans refus du champ ;
   - **lectures en échec** : `listProductPrices` rejeté → message dans la section, ni « Ajouter un prix » ni
     « Retirer » ; `listProductTypes` rejeté → sélecteur réduit au type courant ; dans les deux cas « Enregistrer »
     reste actif ;
   - **#1371 (DP10)** : `updateProduct` rejette `OPTIMISTIC_LOCK_CONFLICT` → le dialogue reste ouvert, `getProduct`
     est appelé ; un champ **non touché** que le collègue a changé (dont le prix) prend la valeur relue, et le `PUT`
     suivant l'envoie ; un champ touché que le collègue n'a pas changé garde la saisie ; un champ changé des deux
     côtés garde la saisie et l'avis montre la valeur concurrente ; saisie égale à l'article relu → `already-saved` :
     dialogue fermé, message de succès, rien n'est renvoyé, élément de `products` remplacé ; l'enregistrement suivant envoie la `version` relue ; relecture en échec → dialogue
     ouvert, saisie gardée, message ; le dialogue « Conflit de version » ne s'ouvre pas sur un 409 du `PUT` ;
   - **article archivé entre-temps** : `updateProduct`, `addProductPrice` ou `removeProductPrice` rejette
     `ILLEGAL_STATE_TRANSITION` → dialogue ouvert, message, « Enregistrer », « Ajouter un prix » et « Retirer »
     neutralisés, `listProducts` rappelé.
4. **Catalogue (E4)** : colonne Type (libellé ; code inconnu « Autre (type non reconnu) »), prix d'aujourd'hui ; **aucune** marque de
   prix à venir dans le tableau (DP12 : elle est sur la fiche, AC-3) ; Vitest.
5. **Une facture émise ne change jamais**, vu de l'écran : E2E — facture validée et brouillon montés depuis un article,
   puis un prix rétroactif ajouté sur la fiche → la facture validée et le brouillon rouverts montrent leurs prix
   d'origine, et le brouillon rouvert n'affiche **aucun avis** (E2). Les dates restent dans un exercice ouvert (le
   test crée l'exercice 2027 s'il date en 2027) ; dates du jour par `todayInZurich()`
   (`tests/e2e/helpers/api-fixtures.ts`) et `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais `new Date()`.
6. **E2E** `frontend/tests/e2e/product-dated-prices.spec.ts` (neuf) : parcours « annoncer en décembre le loyer de
   janvier » — créer l'article « Loyer, objet A » de type Loyer (montants factices, **aucune donnée réelle**), ajouter un
   prix au 1er janvier, saisir une facture datée de janvier depuis le catalogue (prix de janvier), une autre datée de
   décembre (prix de décembre) ; puis, dans la saisie de décembre, changer la date en janvier : l'avis propose le prix
   de janvier, « Reprendre ces prix » l'applique. Dates relatives au jour par les mêmes helpers (AC-5).
7. **Textes** : chaque texte neuf de l'écran a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`),
   `npm run lint-i18n-ownership` vert : dans `lib/features/products/*`, des clés `products-…` (une clé `product-…`
   n'appartient pas à la feature `products`), ou les libellés `product-type-<code>` de la 70-1a résolus dans la page
   (`routes/`), comme le fait déjà `+page.svelte` ; textes de `ProductPicker.svelte` et de l'avis en `invoice-…` par
   `i18nMsg`. `i18n-keys.test.ts` : le préfixe `'product-type-'` ajouté à `MOTIFS_DYNAMIQUES` avec ses six codes, et
   à `CARDINALITES` (`'product-type-': 6`, l. 1500 ; le test voisin exige les mêmes clés que `MOTIFS_DYNAMIQUES`) ;
   `sitesGabarit`, `sitesNonResolus` et `sitesTotal` (4114 à `e23c3e9ad`) **recomptés depuis la source** après les
   ajouts de la story, puis **à la fusion de la branche de release** (M3 de la validation P1 du 2026-12-03). Les dates affichées passent par `formatSwissDate`
   (`local-date-guard.test.ts`).
8. **Test rouge d'abord** : AC-2 (la ligne à 1100.00) et AC-2b (a) rouges au premier commit, hash et sortie au Dev
   Agent Record.
9. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché) :
   - N1 le sélecteur n'envoie pas `priceDate` → AC-2 rouge (assertion sur l'appel) ;
   - N2 le sélecteur reçoit `todayLocal()` au lieu de la date de la facture → AC-2 rouge ;
   - N3 le changement de date réécrit les lignes sans geste → AC-2b (a) rouge ;
   - N4 le bouton Retirer actif sur la dernière entrée → AC-3 rouge ;
   - N5 à la création, le type Loyer écrase un taux déjà choisi (`vatTouched` ignoré) → AC-3 rouge ;
   - N6 — **retirée à la validation P2** : un `$effect` sur `date` ne serait pas observable, aucune ligne d'un
     brouillon ouvert ou relu n'ayant de `_productId` (l. 868-875) ; la propriété « rien à l'ouverture » est
     structurelle et AC-2b (e) la garde comme témoin ;
   - N7 les lignes à prix retapé ne sont pas exclues → AC-2b (c) rouge ;
   - N8 pas de garde de séquence → AC-2b (g) rouge (deux appels espacés de plus de 300 ms, réponses inversées) ;
   - N9 « Reprendre » réécrit aussi la description → AC-2b (b) rouge ;
   - N10 le champ prix masqué en modification → AC-3 (DP5) rouge ;
   - N11 l'article tenu par le dialogue n'est pas remplacé après un ajout → AC-3 (`version`) rouge ; N11b de même
     après un retrait → AC-3 rouge ; N11c l'élément de `products` n'est pas remplacé → AC-3 (« Annuler » puis
     « Archiver ») rouge ;
   - N12 le `PUT` renvoie le code de type inconnu → AC-3 rouge ;
   - N13 la proposition du loyer joue aussi en modification (garde « création seulement » retirée) → AC-3 (DP14) rouge ;
   - N14 « Ajouter un prix » et « Retirer » affichés quel que soit le rôle → AC-3 (DP13, `Consultation`) rouge ;
   - N15 « Retirer » appelle `removeProductPrice` sans confirmation → AC-3 (« Annuler ») rouge ;
   - N16 `openEdit` remis à `fixed.replace(/(\.\d{2})0+$/, '$1')` → AC-3 (#881, `0.1250`) rouge ;
   - N17 le 409 du `PUT` referme le dialogue (`formOpen = false`) → AC-3 (#1371) rouge ;
   - N18 fusion retirée (la saisie entière gardée, sans `merged`) → AC-3 (#1371, champ non touché) rouge ;
   - N19 « touché » redevenu un drapeau de geste → AC-3 (prix retapé puis remis) rouge ;
   - N20 la garde `estDateStockable` retirée de `validFrom` → AC-3 (`0202`, appel parti) rouge ; de `priceDate` →
     AC-2 et AC-2b (f) rouges ;
   - N21 « Reprendre » ne revérifie pas l'éligibilité au clic → AC-2b (k) rouge ;
   - N22 `ILLEGAL_STATE_TRANSITION` traité comme une erreur quelconque → AC-3 (article archivé) rouge ;
   - N23 `DATE_TAKEN` traité comme un conflit (relecture) → AC-3 (aucun `getProduct`) rouge ;
   - N24 (P1-H1) la relecture de l'article retirée à l'ouverture de « Modifier » (le formulaire se remplit de l'élément
     de `products`) → AC-3 (« article lu la veille », champ à B) rouge ;
   - N24a le recalage retiré à l'enregistrement → AC-3 (« à cheval sur minuit ») rouge ;
   - N24b (P2-M1) le recalage adopte la `version` de la relecture d'enregistrement au lieu de celle du dialogue →
     AC-3 (« `version` au recalage d'enregistrement ») rouge ;
   - N25 (P1-M1) le lecteur du montant de l'ajout retiré (saisie brute envoyée) → AC-3 (`1.250` inactif, `1'250`
     normalisé) rouge ;
   - N26 (P2-M2) l'étiquette « prix au <date> » lue depuis `todayLocal()` au lieu de la date de la facture ou de la
     `priceDate` de la réponse → AC-2 (étiquette) rouge ;
   - N27 (P2-M2) le rappel du prix futur prend le plus lointain des prix futurs, ou s'affiche sans prix futur →
     AC-3 (rappel du prix futur) rouge.
10. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
    Record et au prompt de la revue de code) : catalogue avec colonne Type ; fiche d'un article avec historique et
    prix en vigueur marqué ; prix annoncé à une date future rappelé sous le champ prix ; champ prix en modification et
    son aide « vaut à partir d'aujourd'hui » (DP5) ; dialogue d'ajout ; refus de la dernière entrée ; refus de la date
    déjà portée ; dialogue de confirmation du retrait (DP13) ; fiche vue par un utilisateur `Consultation`, sans
    « Ajouter un prix » ni « Retirer » (DP13) ; article dont tous les prix sont futurs ; proposition de TVA du loyer à la création (DP14) ; prix `0.1250` rouvert en `0.125` (#881) ;
    sélecteur d'articles montrant « prix au <date> » ; ligne de facture reprise au prix de la date ; **avis de DP6**
    affiché, puis après « Reprendre ces prix », puis écarté ; le conflit 409 du `PUT`, dialogue ouvert, champ non
    touché repris et valeur concurrente montrée (#1371) ; l'avis « votre prix sera enregistré à partir
    d'aujourd'hui » après un ajout, prix touché ; « Ajouter » inactif sur une date `0202` ; l'article archivé
    pendant sa modification ; l'option « Autre (type non reconnu) ».
    Les captures de **recette** vivent **toutes dans `kesh-gate-logs/`**, hors du dépôt. **Précision (L3)** : la capture
    « refus de la dernière entrée » montre le **bouton « Retirer » désactivé et son motif** (le refus du serveur n'est
    pas joignable depuis l'écran) ; une capture de l'ajout d'un montant ambigu (`1.250`) s'y ajoute (P1-M1).
    *Sous réserve de l'arbitrage de Q8* : les captures du **manuel** ne se font plus à la main
    (décision D11 de l'Epic 77) ; `produit-nouveau.png` et `facture-nouvelle.png` n'existent pas dans
    `docs/manual/fr/screenshots/` (P3-L7). Elles passent par le mécanisme de captures de la 77-1b une fois livrée ;
    tant qu'elle ne l'est pas, le manuel garde leur ligne sous `% TODO capture`.
11. **Manuel FR** — *sous réserve de l'arbitrage de Q8* : la story s'écrit **après** l'entrée de la 77-1a (chapitre
    pilote *Facturation QR Bill* réécrit) et de la 77-0 (un fichier par chapitre). Le texte s'écrit **dans le chapitre
    réécrit**, au style du guide de rédaction de l'Epic 77, dans les sections *Catalogue produits*, *Création d'un
    produit* et *Création d'une facture*, **désignées par leur titre, jamais par un numéro de ligne**. **Contraintes de
    forme** (D17 de l'Epic 77, P1-M2) : phrases de **25 mots au plus** pour tout texte neuf ou retouché ; **aucune
    mention de version** (« depuis la version… ») **ni de numéro d'issue ou de décision** (#881, #1371, DP…) dans le
    corps ; la reprise à la mise à jour s'écrit comme une règle sans date (« un article d'avant les prix datés porte un
    seul prix, daté de sa création, et le type Autre »), le reste va aux notes de version et au manuel
    d'administration. — **toute règle visible écrite** (règle du Project Lead du 2026-12-01), **dont celles que les
    premières validations avaient omises (P1-M2)** : un prix changé **deux fois le même jour par la fiche remplace**
    l'entrée du jour, alors que « Ajouter un prix » à une date déjà portée est refusé ; un **prix futur déjà annoncé
    survit** à l'enregistrement de la fiche ; le **premier prix d'un article neuf vaut dès le jour de sa création, et
    avant lui aussi** (DP4) ; **corriger une entrée, c'est la retirer puis en ajouter une** ; les **règles de lecture
    du montant** (virgule et apostrophe admises, `1.250` refusé comme ambigu, quatre décimales au plus) ; l'étiquette
    « prix au <date> » du sélecteur ; la marque « en vigueur » placée sur la plus ancienne entrée quand toutes sont
    futures ; l'**article relu à l'ouverture** de « Modifier » et le prix du jour conservé si un prix annoncé est entré
    en vigueur pendant la saisie (P1-H1) ; le type
    et sa liste ; le prix en vigueur à une date (l'entrée la plus récente au plus tard à
    cette date ; avant le premier prix, le premier prix — DP4) ; le prix modifié dans la fiche vaut à partir
    d'aujourd'hui, un prix futur ou passé passe par la section Prix (DP5) ; le prix repris à la **date de la facture**
    au choix de l'article ; changer ensuite la date ne réécrit rien, **un avis propose** de reprendre les prix (DP6),
    et ses limites (DP11, option (a)) : seules les lignes prises au catalogue dans la même saisie et dont le prix n'a
    pas été retapé ; **une ligne déjà enregistrée ne garde pas son article** : un brouillon enregistré puis rouvert
    n'offre pas l'avis, et ses prix se reprennent ligne par ligne ; rien sans geste ; l'ajout et le retrait d'un prix,
    leurs refus (dernière entrée, date déjà portée, article archivé — non modifiable à l'écran —, années 1000 à
    9999 ; montant au plus égal à 1 000 000 000) ; **retirer l'entrée en vigueur fait revenir le prix du jour à la
    précédente, et ajouter un prix daté d'aujourd'hui change le prix du jour** ; « Garder les prix actuels » écarte
    l'avis **jusqu'au prochain changement de date** ; une **date de facture vide ou incomplète** donne au sélecteur le
    prix du jour (Zurich) ; la **colonne Type** du catalogue ; **la saisie du prix dans la fiche remplace le prix du
    jour même si celui-ci a changé depuis l'ouverture** (c'est un geste de l'utilisateur, DP5 ; seul un prix non touché
    est recalé) ; la **confirmation** demandée avant de retirer un prix, et l'absence d'« Ajouter un prix » et de « Retirer »
    pour un utilisateur en lecture seule (rôle Consultation, DP13) ; le prochain prix annoncé rappelé **sur la fiche**
    seulement, non dans la liste (DP12) ; la proposition de TVA du loyer, **à la création seulement** — changer le type
    d'un article existant ne touche pas à son taux (DP14) ; le prix rouvert dans la fiche sous sa forme la plus courte,
    sauf s'il se lirait ambigu (`33.3330` ; même phrase que pour la ligne de facture) ; un conflit de
    modification garde ce que l'utilisateur a changé, reprend ce que le collègue a changé et qu'il n'a pas touché,
    montre les champs changés des deux côtés et laisse choisir ; un article archivé pendant sa modification
    ne s'enregistre plus, le message le dit ; un prix retapé dans la fiche puis un prix ajouté : la saisie gagne à
    partir d'aujourd'hui, un avis le dit ; la colonne Prix de la liste est le prix d'aujourd'hui ; un type inconnu
    se lit « Autre (type non reconnu) » ; une sous-section *Modification d'un produit* (DP5, section Prix) ;
    « Reprendre ces prix » ne réécrit que les lignes encore inchangées ; « une facture émise, comme un brouillon,
    garde ses prix » ; la reprise à la mise à jour, **sans mention de version** (voir plus haut). Texte
    périmé corrigé dans la même passe (mêmes sections, **PDF aplati** compris, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) :
    la phrase « la ligne ne reste pas liée à lui » du paragraphe des lignes (à nuancer pour l'avis) ; « Code interne » et
    « Unité », absents du formulaire, retirés ; « Désignation » devient « Nom », et le champ « Description » est
    ajouté. Les étiquettes `(DP4)`, `(DP5)`, `(P1-H1)` et les numéros d'issue de cet AC sont destinés au développeur :
    **elles ne se recopient pas dans le manuel**. Captures : voir AC-10 (mécanisme de la 77-1b, ou `% TODO capture`). PDF non commités. **Seul le manuel
    FR** (DP9) ; DE, IT, EN plus tard.
12. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (les catalogues
    `kesh-i18n` changent : `cargo test -p kesh-i18n` et le gate complet au push), **E2E complet** en local avant tout
    push de code et au dernier commit de code.
13. **Page d'export : « 32 tables » (ajout de la revue d'intégration du 2026-12-03, L2)** : le texte de la page
    d'export cite **32 tables** et énumère les prix des articles (`product_prices`) dans les **quatre** catalogues
    (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) ; le **repli** de
    `routes/(app)/export/+page.svelte` (l. 76) est **identique au texte fr-CH** (garde « un repli par clé »). La clé est
    aussi lue par `vocabulaire-analytique.test.ts` (l. 52) : le test reste vert. **Garde** : un test de
    `crates/kesh-api/tests/` compare le nombre écrit dans les quatre catalogues à `TABLES_EXPORTEES.len()`, avec une
    **sonde positive** (un nombre faussé dans un catalogue fait rougir le test). Texte seul, sans effet sur les livres.

## Tâches / sous-tâches

- [ ] **T0 — reprise** : la 70-1a fusionnée dans l'epic ; **base de départ (P1-M3)** : la **branche de l'epic telle
      qu'elle est** (v0.23.0 et 70-1a), **non** `main` après l'Epic 73 ni la story 75-2 : l'Epic 73 (`ready-for-release`)
      et la 75-2 ne sont pas dans `main` (`unknownOutcome` est absent d'`InvoiceForm.svelte`,
      `features/bank-accounts/bank-account-conflict.ts` n'existe pas sur la branche), et une branche d'epic n'est pas
      une base. Les normalisateurs de #1371 s'écrivent donc **sur le modèle de** `bankAccountConflictValues`, lu sur
      `origin/epic/73-corrections-suite` ; la branche de release les rapprochera. **AC-2b (j)** et la place de l'avis
      par rapport au `fieldset` de la 75-2 sont **renvoyés à la revue du code d'intégration** ; `sitesTotal` se recompte
      à la fusion. **Dépendance de l'Epic 77 (Q8, sous réserve de l'arbitrage)** : la story se développe, **sous
      réserve de l'arbitrage (Q8)**, **après** l'entrée de la 77-1a et de la 77-0 (l'ordre se coordonne avec la date de
      janvier, cas d'usage de l'Epic 70 : le Project Lead le sait par Q8) ; ses captures et son texte du manuel suivent AC-10 et AC-11. Recoupements
      relevés à la validation P1 (2026-12-02), complétés le 2026-12-03 :
      - **Epic 77** : 77-1a réécrit `\section{Facturation QR Bill}` (dont *Création d'une facture* et le paragraphe des
        lignes) ; 77-1b génère les captures du manuel (`facture-nouvelle.png`) ; 77-0 découpe le manuel ;
      - **Epic 78, story 78-5** : touche les quatre catalogues, `i18n-keys.test.ts` (`sitesTotal`) et `user-manual.tex` ;
      - **Epic 74, story 74-4 (#1852, Beat)** : pose une bulle « partout où un compte s'affiche », dont les lignes
        d'`InvoiceForm` et le compte du dialogue de l'article ; aucune branche visible sur `origin` à la validation ; les
        compteurs se recomptent à l'intégration ;
      - `origin/epic/71-corrections-0204` modifie `InvoiceForm.svelte` (+28/−5 : bandeau D4 vers l. 189,
        `clientErrorShown`/`showClientError` et son `$effect` vers l. 724-745, `onSubmit`, libellé Contact
        `id="invoice-contact"` vers l. 952, à dix lignes du champ date) et `InvoiceForm.test.ts` (+82 en fin de
        fichier), `invoices.spec.ts` et `invoice-line-reorder.spec.ts` ; ni `date`, ni `onProductSelect`, ni l'ajout de
        ligne, ni le chargement d'un brouillon ;
      - `origin/story/75-2-facture-reponse-perdue` (tête `7cad1b23e` à la validation P2) modifie désormais
        `InvoiceForm.svelte` (+134 : `unknownOutcome`, `<fieldset disabled={unknownOutcome}>` autour des champs, date
        comprise, gardes dans `onProductSelect` et le bouton « Depuis catalogue », `catch` borné autour de
        `createInvoice`) en plus de ses tests : l'avis de DP6 se place hors du `fieldset` ou y est gardé explicitement
        (AC-2b (j)) ;
      - `origin/epic/73-corrections-suite` et les stories 75-3 et 75-4 touchent `user-manual.tex` hors des sections du
        catalogue (l. 1690-1736) ;
      - tests neufs dans des `describe` à part, en fin de fichier ; `sitesTotal` recompté après la reprise ;
      P3/P4 retenues par le Project Lead (DP10 : **#881** et **#1371** ; #1340 non retenue) ; Change Log.
- [ ] T1 — test rouge (AC-8).
- [ ] T2 — types et client API (AC-1).
- [ ] T3 — sélecteur et formulaire de facture, avis de DP6 (AC-2, AC-2b).
- [ ] T4 — fiche de l'article et catalogue (AC-3, AC-4).
- [ ] T5 — textes et catalogues (AC-7) ; texte « 32 tables » et sa garde (AC-13).
- [ ] T6 — E2E (AC-5, AC-6) ; mutations (AC-9).
- [ ] T7 — recette visuelle (AC-10) ; manuel (AC-11) ; notes de version. **Contrôle de forme avant la revue (L7)** : sur
      le `.tex` neuf et sur le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), aucune phrase de plus de 25
      mots, et `grep -nE '#[0-9]{3,}|[Vv]ersion|DP[0-9]'` vide sur le texte neuf ou retouché.
- [ ] T8 — gates (AC-12).

## Dev Notes

### Ressources

Worktree de la story (`kesh-70-1`, à côté du dépôt principal ; ou un worktree propre à la 70-1b si la 70-1a y est encore ouverte), **port
3701**, bases **`kesh_701`** et **`kesh_e2e_701`**. Montage Playwright : `docs/testing.md` § *Prérequis Playwright
local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Hors périmètre

Le contrat récurrent et la date de **période** (70-2, 70-3 : la période facturée, non la date de la facture, y fixe le
prix). Le prix propre au contrat (D7). Le lien persistant d'une ligne de facture à son article (colonne
`invoice_lines.product_id`), qui étendrait l'avis de DP6 aux brouillons rouverts : à étudier avec la 70-2 (DP11). Un
compte de produits proposé selon le type (DP8). Les manuels DE, IT, EN (DP9). **#1340** (champs coupés en silence par
`maxlength`, dont la description d'un article) : non retenue (DP10), elle couvre plusieurs écrans et se scindera plus
tard ; le `maxlength={1000}` de la description (l. 707) reste tel quel. Les droits des autres gestes de la page
(« Nouveau produit », « Modifier », « Archiver », offerts aujourd'hui à tout rôle, le serveur refusant) : DP13 ne vise
que les deux boutons de la section des prix.

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: frontend/src/routes/(app)/products/+page.svelte] ; [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: docs/manual/fr/user-manual.tex#Catalogue produits]

## Questions au Project Lead

*Q1 à Q7 tranchées le 2026-12-02 : § Décisions du Project Lead (2026-12-02) ci-dessous. **Q8 est ouverte** (validation
P1 du 2026-12-03).*

- **Q8 (validation P1 du 2026-12-03, H2) — recouvrement avec l'Epic 77, à arbitrer.** L'Epic 77 couvre le même terrain
  que le manuel de la 70-1b : la 77-1a (statut `review`) réécrit tout `\section{Facturation QR Bill}`, dont les lignes
  que modifie AC-11 ; la décision D11 (2026-12-02) veut des captures du manuel **générées, jamais faites à la main**
  (la 77-1b les génère), alors que l'AC-10 fait créer deux images à la main ; D17 retire des manuels les numéros
  d'issue et les « depuis la version X » ; la 77-0 découpera le manuel en un fichier par chapitre, et les numéros de
  ligne de l'AC-11 ne vaudront plus. **Recommandation de l'orchestrateur** (la fiche est écrite ainsi, **sous réserve
  de l'arbitrage**) :
  - la 70-1b se développe **après** l'entrée du chapitre pilote 77-1a (release de ce soir) et de la 77-0 (découpage du
    manuel en un fichier par chapitre, juste après la release) ;
  - son texte du manuel s'écrit dans le chapitre réécrit, au style du guide de rédaction : phrases de 25 mots au plus,
    aucune mention de version ni d'issue ;
  - les sections sont désignées par leur titre, non par leur numéro de ligne ;
  - ses captures de recette restent dans `kesh-gate-logs/` ;
  - les captures du manuel passent par le mécanisme de la 77-1b, ou restent en `% TODO capture` tant que la 77-1b n'est
    pas livrée.
  Alternative, si le Project Lead préfère ne pas attendre : développer la 70-1b sur la forme actuelle du manuel et laisser
  l'Epic 77 reprendre ses sections (coût : un second passage de réécriture, captures à la main interdites par D11).

- **Q1** — changer la date d'une facture après avoir choisi des articles : rien ne bouge (E2). Voulez-vous un avis qui
  propose de reprendre les prix du catalogue à la nouvelle date ? Il demande de garder dans la ligne, à l'écran
  seulement, l'article d'origine. → **tranchée : DP6** (un avis propose).
- **Q2** — le prix ne se modifie plus dans le formulaire d'un article existant, seulement par la section des prix
  (E3). D'accord ? → **tranchée : DP5** (le prix de la fiche reste modifiable et vaut à partir d'aujourd'hui ; un prix
  futur ou passé passe par la section des prix datés).
- **Q3** — P3/P4 du même écran à retenir : #881, #1371, et le site des articles de #1340 (à scinder d'abord). →
  **tranchée : DP10** (#881 et #1371 retenues ; #1340 non).
- **Q4 (validation P1)** — **limite de DP6** : la ligne de facture ne garde pas l'article côté serveur ; l'avis ne vaut
  donc que pour les lignes prises au catalogue dans la même saisie. Le cas d'usage « préparer en décembre la facture
  de janvier » passe souvent par un brouillon enregistré, rouvert, puis redaté : l'avis n'y apparaît pas. Options :
  (a) l'assumer et l'écrire au manuel (retenu par la fiche en attendant) ; (b) retrouver l'article à la réouverture
  par la description égale au nom, unique dans la société — fragile ; (c) persister `invoice_lines.product_id`
  (migration additive, à rapprocher de celle de la 70-2, D11). Recommandation : (a) ici, (c) à étudier avec la 70-2.
  → **tranchée : DP11** (option (a)).
- **Q5 (validation P1)** — la marque « nouveau prix le <date> » au **tableau** du catalogue demanderait un champ
  `nextPriceDate` / `nextUnitPrice` dans la liste de la 70-1a ; la fiche la réserve à la fiche de l'article (E4).
  La voulez-vous au tableau ? → **tranchée : DP12** (fiche de l'article seulement).
- **Q6 (validation P1)** — **droits** : la page des articles ne lit aucun rôle ; faut-il masquer « Ajouter un prix » et
  « Retirer » à un utilisateur en lecture seule (le serveur refuse déjà) ? Et une **confirmation** avant « Retirer » ?
  → **tranchée : DP13** (masqués ; confirmation).
- **Q7 (validation P1)** — **E5 sur un article existant** : choisir « Loyer » propose 0 % même si l'article portait un
  autre taux enregistré (le changement de type est un geste, l'avis le montre). Ou la proposition se limite-t-elle à
  la création ? → **tranchée : DP14** (création seulement).

## Décisions du Project Lead (2026-12-02)

Inscrites telles quelles ; numérotées comme dans la consigne du Project Lead (les décisions 1 à 3 sont au fichier
d'epic, D9 à D11). Les mêmes figurent à la fiche 70-1a.

- **DP4 — Une facture datée avant le premier prix reçoit ce premier prix.**
- **DP5 — Un prix modifié dans la fiche du produit (`PUT /products/{id}`) vaut à partir d'aujourd'hui. Un prix futur ou
  passé se saisit dans la section des prix datés.**
- **DP6 — Changer la date d'une facture en brouillon ne réécrit pas ses lignes, mais un avis propose de reprendre les
  prix en vigueur à la nouvelle date.** C'est la règle « propose, ne crée jamais ».
- **DP7 — La colonne `products.unit_price` reste.** Son retrait, une migration breaking, est tracé par l'issue
  **#1833**.
- **DP8 — Aucun compte de produits n'est proposé selon le type de produit.**
- **DP9 — Seul le manuel FR se met à jour dans ces stories** ; les traductions DE, IT et EN viennent plus tard.

Décisions du Project Lead du **2026-12-02** sur les questions Q3 à Q7 de la validation P1, inscrites telles quelles
(numérotées DP10 à DP14 à la suite) :

- **DP10 (Q3) — La 70-1b retient #881** (le prix d'un article qui perd ses zéros de fin) **et #1371** (un conflit 409
  qui ferme le formulaire de l'article et perd la saisie). **#1340 n'est pas retenue** : elle couvre plusieurs écrans
  et se scindera plus tard. (E3, AC-3.)
- **DP11 (Q4) — Option (a).** La limite de l'avis de DP6 s'écrit au manuel : une ligne déjà enregistrée ne garde pas
  son article. L'option (c), la colonne `invoice_lines.product_id`, est à étudier avec la 70-2 (noté au fichier
  d'epic). (E2, AC-11.)
- **DP12 (Q5) — La marque « nouveau prix le <date> » figure sur la fiche de l'article seulement**, pas dans le tableau
  du catalogue. (E3, E4, AC-4.)
- **DP13 (Q6) — « Ajouter un prix » et « Retirer » sont masqués pour un utilisateur en lecture seule**, et une
  **confirmation** est demandée avant « Retirer ». (E3, AC-3.)
- **DP14 (Q7) — La proposition d'un taux de 0 % pour « Loyer » ne se fait qu'à la création d'un article.** Sur un
  article existant, changer le type ne touche pas au taux. (E5, AC-3.)

## Notes de version

- La fiche d'un article montre son **type** et ses **prix datés** ; on y annonce un nouveau prix à une date future.
- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; changer la date
  ensuite ne modifie pas les lignes déjà saisies, mais un avis propose de reprendre les prix du catalogue à la
  nouvelle date (pour les lignes prises au catalogue pendant la même saisie ; un brouillon enregistré puis rouvert ne
  le propose pas).
- Le prix modifié dans la fiche d'un article vaut à partir d'aujourd'hui ; un prix futur ou passé se saisit dans la
  section des prix datés. Retirer un prix demande une confirmation ; un utilisateur en lecture seule ne voit ni
  « Ajouter un prix » ni « Retirer ».
- Choisir le type « Loyer » à la création d'un article propose la TVA à 0 %.
- Les factures émises et les brouillons gardent leurs prix.
- « Modifier » relit l'article : un prix annoncé entré en vigueur depuis le chargement de la liste n'est plus écrasé
  par l'ancien prix. Le montant d'un prix ajouté se lit comme le champ prix de l'article.
- La page d'export annonce 32 tables, les prix des articles comprises.
- Corrigé : le prix d'un article se rouvre sous sa forme la plus courte (`0.1250` → `0.125`), sauf s'il se lirait
  ambigu (#881) ; un conflit de modification d'un article ne ferme plus le formulaire et ne perd plus la saisie
  (#1371).

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted`, sur `9beced673`. Seconde moitié du découpage de la 70-1.
  Validation à venir (P1 complète).
- 2026-12-02 — décisions du Project Lead DP4 à DP9 inscrites (commit `4094c6309`).
- 2026-12-02 — validation P1 (Sonnet, contexte frais, adversariale) : 0 CRITICAL, 4 HIGH, 9 MEDIUM, 5 LOW ; tous
  remédiés dans la fiche (§ Validation P1) ; quatre questions neuves au Project Lead (Q4 à Q7) ; Q3 reste ouverte.
  Statut maintenu `drafted` : une passe P2 complète est requise (Opus), et AC-3 dépend de Q3.
- 2026-12-02 — décisions du Project Lead sur Q3 à Q7 inscrites (DP10 à DP14) : #881 et #1371 retenues, #1340 non
  (DP10) ; limite de DP6 au manuel (DP11) ; marque du prochain prix sur la fiche seule (DP12) ; boutons des prix
  masqués en lecture seule et confirmation du retrait (DP13) ; proposition du loyer à la création seule (DP14).
  Réécrits : E2, E3, E4, E5, AC-3, AC-4, AC-9 (N5 ; N13 à N17 neuves), AC-10, AC-11, T0, hors périmètre, notes de
  version.
- 2026-12-02 — validation P2 (Opus, contexte frais, adversariale) : 0 CRITICAL, 0 HIGH, 8 MEDIUM, 12 LOW ; tous
  remédiés dans la fiche (§ Validation P2). Reclassement : la mutation N6 est retirée, non observable (P2-M6). La
  conception de #1371 passe d'une comparaison à deux voies à la fusion à trois voies de `companyEditConflict` (P2-M1).
  Statut maintenu `drafted` : des MEDIUM ont été corrigés, une passe P3 complète est requise (Sonnet).
- 2026-12-02 — validation P3 (Sonnet, contexte frais, adversariale) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW ; tous
  remédiés dans la fiche (§ Validation P3), textes seulement, vérifiés par `grep`. Aucun finding au-dessus de LOW :
  statut **`ready-for-dev`**, la boucle se clôt sur cette passe.
- 2026-12-03 — validation P1 (Opus) 0/2/3/4, remédiée : 0 CRITICAL, 2 HIGH, 3 MEDIUM, 4 LOW (§ Validation P1 du
  2026-12-03). H1 : l'article se relit à l'ouverture de « Modifier » et le prix se recale à l'enregistrement (E3, AC-3,
  N24) ; la mention « décision du Project Lead » d'E3 est retirée, aucune décision ne l'appuyant. H2 : recouvrement avec
  l'Epic 77 écrit en **Q8** (ouverte), fiche rédigée selon la recommandation de l'orchestrateur **sous réserve de
  l'arbitrage** (AC-10, AC-11, T0). M1 : lecture du montant de l'ajout (E3, AC-3, N25). M2 : AC-11 complété (règles
  visibles, 25 mots, pas de mention de version). M3 : base de départ = la branche de l'epic (T0). L1 : références
  relues à `e23c3e9ad`. L2 : AC-13. L3 : « Retirer » sur la dernière entrée (E3, AC-3, AC-10). L4 : recoupements des
  Epics 74 et 78 en T0. Statut ramené à `drafted` : une passe P2 complète, sur un autre modèle (Sonnet), est requise.
- 2026-12-03 — validation P2 (Sonnet) 0/0/2/9, remédiée (rapport `kesh-gate-logs/701/70-1b-validation-P2.md`). M1 : la
  `version` du `PUT` après le recalage d'enregistrement reste celle du dialogue (E3, AC-3, N24 scindée en N24, N24a,
  N24b). M2 : tests et mutations du rappel du prix futur et de l'étiquette « prix au <date> » (AC-2, AC-3, N26, N27).
  L1 : article archivé à l'ouverture (E3, AC-3). L2 : recalage et section Prix à minuit (E3, AC-3). L3 : limite du prix
  touché (AC-11). L4 : définition de « touché » par `normalizePriceInput` (E3, AC-3). L5 : 409 d'un ajout ou retrait =
  fusion complète (E3, AC-3). L6 : AC-11 complété. L7 : contrôle de forme du manuel (T7, AC-11). L8 : AC-1, AC-7, N24.
  L9 : « sous réserve de l'arbitrage (Q8) » à l'en-tête et à T0. Statut maintenu `drafted` : des MEDIUM ont été
  corrigés, une passe P3 complète (Opus) est requise.
- 2026-12-03 — validation P3 (Opus) 0/0/1/11 (rapport `kesh-gate-logs/701/70-1b-validation-P3.md`) : le MEDIUM naît de
  la remédiation de la P2 dans la zone de la concurrence, qui recycle à chaque passe ; **signal de splitting**
  déclaré au Project Lead. Décision du Project Lead du 2026-12-03 : simplifier (pas de fusion automatique ; refus
  simple d'un 409 ; verrou renvoyé à #1821 ; relecture à l'ouverture gardée ; recalage simple) et découper. Fiche
  **`split`** en `70-1b-1-fiche-article-prix-dates.md` et `70-1b-2-facture-prix-dates.md`, chacune `drafted`, en
  attente d'une validation P1.

## Validation P1 du 2026-12-03

*Passe complète, adversariale, contexte frais, modèle **Opus**, sur `e23c3e9ad`. Lecture seule. Rapport :
`kesh-gate-logs/701/70-1b-validation-P1.md`.*

**Décompte** : CRITICAL 0 · HIGH 2 · MEDIUM 3 · LOW 4 (9 findings), tous remédiés dans la fiche (même lot), sauf H2
qui attend l'arbitrage de Q8.

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| H1 | HIGH | un article lu la veille fait écraser en silence un prix annoncé (`openEdit` depuis `products`, `PUT` à l'ancien prix) ; angle mort de P3-L6 faux ; décision attribuée sans trace | E3 (relecture à l'ouverture, recalage à l'enregistrement), AC-3, N24 ; mention retirée |
| H2 | HIGH | recouvrement avec l'Epic 77 (77-1a, 77-1b, 77-0 ; D11, D17) | Q8, AC-10, AC-11, T0 (sous réserve) |
| M1 | MEDIUM | le montant de « Ajouter un prix » sans règle de lecture | E3, AC-3, N25 |
| M2 | MEDIUM | AC-11 incomplet (règles visibles, 25 mots, mentions de version) | AC-11 |
| M3 | MEDIUM | T0 prenait pour base des branches non fusionnées | T0 |
| L1-L4 | LOW | références périmées ; « 32 tables » sans AC ; `PRODUCT_PRICE_LAST_ENTRY` injoignable ; recoupements Epics 74 et 78 | en-tête du code actuel, AC-13, E3/AC-3/AC-10, T0 |

## Validation P1 (2026-12-02)

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Sonnet** (la rédaction était d'Opus), après
la remédiation P1 de la 70-1a. Lecture seule ; aucun `npm`, `cargo` ni script du dépôt. Contrôlés au code par
l'orchestrateur avant remédiation : `+page.svelte` l. 439 (`version: editing.version`), `lint-i18n-ownership.js`
l. 184 (`keyBelongsToFeature`), `i18n-keys.test.ts` l. 1365 (`sitesTotal: 4090`) ; H1 et H2 se lisent dans la fiche
même (E3 et E2 contre DP5 et DP6) ; H3 contre la 70-1a F8 (aucun champ de prochain prix).*

**Décompte** : CRITICAL 0 · HIGH 4 · MEDIUM 9 · LOW 5 (18 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| H1 | HIGH | E3 masquait le champ prix en modification, contre DP5 ; aurait cassé `products-page.test.ts` l. 284-296 et `products.spec.ts` | E3 (champ gardé, aide « à partir d'aujourd'hui »), AC-3, N10, manuel |
| H2 | HIGH | DP6 absent du corps (E2, AC-2, N3, hors périmètre, notes) ; la 70-1a renvoyait à un E2 qui ne le définissait pas | E2 réécrit (lien à l'écran, éligibilité, déclencheur, calcul, contenu), AC-2b (a)-(j), N6-N9, recette, manuel, notes ; limite en Q4 |
| H3 | HIGH | E4 « nouveau prix le <date> » au tableau sans source de données (N+1) | marque réservée à la fiche (E3, E4) ; variante en Q5 ; sens de `priceDate` fixé à la 70-1a F8 |
| H4 | HIGH | après un ajout ou un retrait, `version` et prix du dialogue périmés : 409 garanti, ou prix ajouté écrasé par le `PUT` (70-1a F5) | E3 (article rendu repris, `priceTouched`), AC-3, N11 |
| M1 | MEDIUM | type inconnu « reste tel quel » contre le refus 400 du serveur | E3 (option « Autre », `productType` omis du `PUT`), AC-3, N12 |
| M2 | MEDIUM | forme de la réponse des prix, marque « en vigueur » et DP4 non spécifiées à l'écran | AC-1 (`[{ id, validFrom, unitPrice }]`, 70-1a F8), E3 (`priceDate` du serveur, toutes futures), AC-2, AC-3 |
| M3 | MEDIUM | N2 irréalisable ; N1 sans mock fidèle ; mocks des tests à étendre | AC-1 (mocks), AC-2 (assertion sur l'appel), N1, N2 reformulée |
| M4 | MEDIUM | pièges i18n : `MOTIFS_DYNAMIQUES`, règle de préfixe de `lint-i18n-ownership`, `ProductPicker` sans `i18nMsg` | AC-7, E1 |
| M5 | MEDIUM | dates incomplètes (années 0202…), date vide, fuseau, déclencheur de l'avis, format d'affichage | E1, E2, AC-2, AC-2b (e)-(g), AC-7 (`formatSwissDate`) |
| M6 | MEDIUM | AC-5 : pas d'avis à l'ouverture ; exercice 2027 ; dates E2E | AC-5, AC-6 |
| M7 | MEDIUM | T0 et recoupements (Epics 71 et 73, story 75-2 et son `fieldset`) | T0, AC-2b (j) |
| M8 | MEDIUM | manuel : DP5, DP6 et ses limites, bornes, type inconnu, archivé, textes périmés (l. 1735, « Code interne », « Unité ») ; DE/IT/EN contre DP9 | AC-11 |
| M9 | MEDIUM | recette visuelle : états manquants ; #1371 conditionnel | AC-10 ; AC-3 en deux branches selon Q3 |
| L1-L5 | LOW | numéros de ligne (`openEdit` 303, `replace` 312, 409 l. 451) et base « lu à `9beced673` » ; Change Log sans entrée de validation ; article archivé sans « Modifier » ; infobulle sur bouton désactivé ; décompte des modules | tous corrigés (même lot) ; droits et confirmation en Q6 |

**Axes exercés** (au code) : B1 conformité à DP4, DP5, DP6, DP8, DP9 ; B2 l'avis de DP6 (lien, brouillon rouvert,
prix retapé, facture validée, avoir) ; B3 prix à une date à l'écran ; B4 AC, mutations, états de la fiche, lignes
citées, mocks ; B5 garde « une facture émise ne change jamais » à l'écran ; B6 manuel FR (`.tex` et PDF aplati) ; B7
recette visuelle ; B8 borne de modules (3) ; B9 recoupements (`origin/epic/71-corrections-0204`,
`origin/story/75-2-facture-reponse-perdue`, `origin/epic/73-corrections-suite`, stories 75-3 et 75-4) ; B10 i18n et
E2E existants ; B11 données réelles et noms de tiers (aucun).

**Axes non exercés, ou exercés en partie** : aucun lancement (`npm run lint-i18n-ownership`, `check`, Vitest, E2E),
interdit à la passe : l'effet sur `sitesTotal` est raisonné, non mesuré ; les branches `story/*` déjà fusionnées en
squash ont été écartées comme bruit. À reprendre par la passe P2.

**Suite** : une passe P2 **complète** (MEDIUM+ à la P1, plusieurs modules), en contexte frais, modèle **Opus** ; puis
`ready-for-dev` si elle ne rend rien au-dessus de LOW et si Q3 est tranchée (AC-3).

## Validation P2

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Opus** (la P1 était de Sonnet), sur
`59e547af6` (décisions DP10 à DP14 inscrites, 70-1a remédiée de sa P2). Lecture seule ; aucun `npm`, `cargo`,
`docker` ni script du dépôt. Code relu à `origin/main` = `34e48cb25` ; recoupements à `origin/epic/71-corrections-0204`
(`9cc4da96b`), `origin/story/75-2-facture-reponse-perdue` (`7cad1b23e`), `origin/epic/73-corrections-suite`
(`3168f8c49`). Prémisses des MEDIUM contrôlées au code par l'agent de la story avant remédiation :
`company-conflict.ts` l. 15-27 et 80 (fusion à trois voies `merged` / `changed` / `already-saved`) ;
`repositories/products.rs` l. 341-347 (refus d'un article archivé **avant** la `version`) ; `date-filtre.ts` l. 17-25
(`estDateStockable`) ; `tests/e2e/helpers/api-fixtures.ts` (`todayInZurich`).*

**Décompte** : CRITICAL 0 · HIGH 0 · MEDIUM 8 · LOW 12 (20 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| P2-M1 | MEDIUM | #1371 inventait une comparaison à deux voies, contre `companyEditConflict` (34-6, étendue par l'Epic 73) : un champ non touché, gardé après le 409, écrasait l'écriture du collègue — pour le prix, une entrée du jour qui remplaçait la sienne (70-1a F5) ; entorse à DRY | E3 (base, fusion à trois voies réutilisée, normalisateurs), AC-3, N18, manuel |
| P2-M2 | MEDIUM | après un ajout ou un retrait, seul `editing` était remplacé : `products[]` gardait l'ancienne `version` (409 après « Annuler » puis « Modifier » ou « Archiver ») et l'ancien prix au tableau | E3 (élément de `products` remplacé), AC-3, N11c |
| P2-M3 | MEDIUM | article archivé entre-temps : 409 `ILLEGAL_STATE_TRANSITION` (garde d'archivage avant la `version`), et `getProduct` rend 200, non 404 ; « atteignable que par l'API » faux | E3 (traitement propre), AC-3, N22, manuel |
| P2-M4 | MEDIUM | « même traitement pour un 409 d'ajout ou de retrait » ambigu : `DATE_TAKEN`, `LAST_ENTRY` et `ILLEGAL_STATE_TRANSITION` sont aussi des 409 | E3 (par `err.code`), AC-3 (un test par code), N23 |
| P2-M5 | MEDIUM | « Reprendre ces prix » : lignes retrouvées comment, éligibilité au clic, gestes concurrents (↑/↓, suppression, `reloadFromServer`, `submitting`) | E2 (`_uiKey`, revérification, gardes de `removeLine`, avis effacé), AC-2b (k)-(m), N21 |
| P2-M6 | MEDIUM | N6 et N8 ne mordaient pas : `$effect` sans ligne éligible à l'ouverture ; deux changements « rapides » fusionnés par le délai | N6 retirée (propriété structurelle, AC-2b (e) témoin) ; AC-2b (g) et N8 avec minuteries simulées et réponses inversées |
| P2-M7 | MEDIUM | `priceTouched` : drapeau de geste (prix retapé puis remis = touché), remise à zéro non dite, branche « touché » sans test, capture ni manuel ; N11 sur l'ajout seul | E3 (« touché » = différent de `base`, comparé en `Big`), AC-3, N11b, N19, recette, manuel |
| P2-M8 | MEDIUM | bornes de dates réécrites à la main au lieu d'`estDateStockable` ; `validFrom` sans garde à l'écran, 422 sans place | E1, E2, E3 (`estDateStockable`, « Ajouter » inactif, motif et 422 sous le champ), AC-3, N20 |
| P2-L1-L12 | LOW | T0 périmé (75-2 modifie maintenant `InvoiceForm.svelte`, +134) ; numéros du manuel (l. 1736, 1701-1705 ; « Désignation », « Description ») ; `todayInZurich` dans `api-fixtures.ts` ; `CARDINALITES` ; `productType?` des requêtes ; deux options « Autre » ; `vatTouched` à `openCreate` ; forme écrite par « Reprendre » et `Big` illisible ; colonne Prix et sous-section *Modification* au manuel, `colspan` ; confirmation imbriquée et Échap ; « DE/IT/EN : à arbitrer » au fichier d'epic ; place de la ligne « Toutes tranchées » | tous corrigés dans la fiche (même lot) ; le fichier d'epic sur sa branche |

**Points vérifiés et justes** (au code) : #881 — `unitPriceFieldValue` donne `0.125`, `1000.123`, `100.00` et garde
`33.3330` (`isAmbiguousThousands`, `shared/utils/amount-ambiguity.ts` l. 38-43, même prédicat que
`classifyPriceInput` ; repli de `readableUnambiguousAmount`, `supplier-invoice-form.ts` l. 274-278) ; N16 mord ;
le cas nominal de l'axe « `version` et prix après un ajout » ; les numéros de ligne cités de `+page.svelte`,
`OpenItemsScreen.svelte`, `InvoiceForm.svelte`, `invoice-lines.ts`, `lint-i18n-ownership.js`, `i18n-keys.test.ts`,
`user-manual.tex` et des mocks ; aucune trace du masquage du prix contraire à DP5 (seules Q2 et la ligne H1 de la P1,
historiques) ; borne de modules : 3 (#881 et la fusion de #1371 importent sans modifier les domaines des factures et
des réglages).

**Axes exercés** (au code) : `version` et prix après un ajout ou un retrait, `priceTouched` ; absence du masquage du
prix (fiche, 70-1a, fichier d'epic) ; bornes de `priceDate` et de `validFrom` (E1, `date-filtre.ts`,
`dates_recues.rs`) ; #881, #1371 (y compris le chemin du dépôt pour un article archivé), droits (`canWrite`,
`authState`), confirmation, DP14 en création et en modification ; avis de DP6 (déclencheur, délai, séquence,
brouillon rouvert, `reloadFromServer`, 75-2), chaque mutation N1-N17 confrontée à son test ; i18n (règle de préfixe,
`MOTIFS_DYNAMIQUES`, `CARDINALITES`, `sitesTotal`) ; mocks Vitest ; E2E existants et helpers de dates ; recette
visuelle état par état ; manuel FR (`.tex` et PDF aplati) ; borne de modules ; recoupements avec les trois
branches ; données réelles et noms de logiciels tiers (aucun).

**Axes non exercés, ou exercés en partie** : rien n'a été lancé (lint i18n, `check`, Vitest, E2E) : les effets sur
`sitesTotal` et `CARDINALITES` et la morsure des mutations sont raisonnés, non mesurés ; branche 75-2 : seuls les
ajouts liés à `unknownOutcome`, `fieldset` et `onProductSelect` lus ; catalogues `messages.ftl` non relus clé par clé ;
mise en page des dialogues (largeur avec la section Prix) non évaluable sans rendu (recette visuelle) ; existence des
images `produit-nouveau.png` et `facture-nouvelle.png` non vérifiée. À reprendre par la passe P3.

**Suite** : des MEDIUM ont été rendus et corrigés : une passe **P3 complète** est requise (CLAUDE.md, Review Iteration
Rule), en contexte frais, modèle **Sonnet** (alternance) — non ciblée, la remédiation changeant la conception de #1371
et de l'avis. Statut maintenu **`drafted`**.

## Validation P3

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Sonnet** (la P2 était d'Opus), sur
`59e547af6` puis `a47e5e00d` + la remédiation P3 de la 70-1a. Lecture seule ; aucun `npm`, `cargo`, `docker` ni
script du dépôt. Code relu à `main` = `34e48cb25` ; la 73-1a lue à `origin/epic/73-corrections-suite`.*

**Décompte** : CRITICAL 0 · HIGH 0 · MEDIUM 0 · LOW 7 (7 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| P3-L1 | LOW | #1371 : l'affichage du conflit n'était pas rattaché au précédent (`conflictNotice`, `CompanyConflictNotice` par champ ; l'avis de bloc du composant dit « la société ») ; `role="alert"` contre la région vive `status` de la 34-6 | E3 |
| P3-L2 | LOW | `companyEditConflict` compare des chaînes : le compte (nombre ou `null`) n'avait pas sa forme canonique (patron `bankAccountConflictValues`, 73-1a) | E3 |
| P3-L3 | LOW | `already-saved` : le sort du dialogue n'était pas dit (précédent : fermeture et message de succès) | E3, AC-3 |
| P3-L4 | LOW | échec de `listProductPrices` ou de `listProductTypes` non spécifié | E3, AC-3 |
| P3-L5 | LOW | l'avis « votre prix sera enregistré… » paraîtrait aussi après l'ajout d'un prix futur, qui ne change pas le prix du jour | E3 |
| P3-L6 | LOW | dialogue ouvert à cheval sur minuit : un prix entré en vigueur est écrasé par le `PUT` (F5 de la 70-1a) | E3 (angle mort assumé, à tracer en issue) |
| P3-L7 | LOW | `produit-nouveau.png` et `facture-nouvelle.png` n'existent pas : « remplacent les périmés » était inexact | AC-10 |

**Points vérifiés et justes** (au code) : `companyEditConflict` **existe** à `main` sous ce nom
(`features/settings/company-conflict.ts`, générique sur `K extends string`, `normalizers` par champ) et **convient
aux articles** pour la fusion à trois voies (`merged`, `changed`, `already-saved`) ; elle est déjà réutilisée hors de
la société par la 73-1a (`bank-account-conflict.ts`, `bank-accounts/+page.svelte`, **seulement sur la branche
d'epic**, non à `main`) ; `unitPriceFieldValue` donne `0.125`, `1000.123`, `100.00` et garde `33.3330`
(`isAmbiguousThousands`, `amount-ambiguity.ts` : partie entière nulle ou de quatre chiffres non ambiguë, `33.333`
ambigu, repli `toFixed(4)` de `readableUnambiguousAmount`) ; `estDateStockable` (`date-filtre.ts`) : format, année
≥ 1000, date réelle, quatre chiffres donc ≤ 9999 — borne du serveur ; l'article archivé : le dépôt refuse `update`
avant la `version` (`products.rs` l. 341-347 : 409 `ILLEGAL_STATE_TRANSITION`) ; « Reprendre ces prix » : lignes
retrouvées par `_uiKey`, éligibilité revérifiée au clic, gardes de `removeLine` (`InvoiceForm.svelte` l. 545) ;
`onProductSelect` recopie bien nom, prix, taux, compte (l. 525-546) et `reloadFromServer` passe par
`ligneDepuisReponse` (l. 868-875) ; `ProductPicker` n'a aucun texte traduit ni date (l. 48) ; l'ajout d'un prix avec
une `version` périmée rend 409 : aucun écrasement silencieux d'un champ d'un collègue ; borne de modules : 3.

**Axes exercés** (au code) : #1371 (fusion, normalisateurs, `already-saved`, affichage) contre `company-conflict.ts`
et la 73-1a ; #881 ; `estDateStockable` ; l'article archivé entre-temps ; « Reprendre ces prix » et l'avis de DP6 ;
le sélecteur (`ProductPicker.svelte`) ; droits (`canWrite`) ; manuel FR (`user-manual.tex` l. 1690-1740 : « Code
interne », « Unité », « Désignation », `produit-nouveau.png` absente) ; textes, i18n et borne de modules ; données
réelles et noms de tiers (aucun) ; récidive (voir Suite).

**Axes non exercés, ou exercés en partie** : rien n'a été lancé (Vitest, `check`, lint i18n, E2E) : la morsure des
mutations N1 à N23 reste raisonnée (relue à la P2, non reprise une à une) ; le PDF du manuel n'a pas été aplati
(seul le `.tex` l. 1690-1740 est confronté) ; `messages.ftl` non relus clé par clé ; rendu des dialogues non évalué
(recette visuelle) ; la branche 75-2 n'a pas été relue ; le comportement de `bits-ui` pour deux dialogues imbriqués
(Échap) n'est pas éprouvé.

**Suite** : aucun finding au-dessus de LOW ; les LOW sont des textes, corrigés en un lot et vérifiés par `grep`
(`conflictNotice`, `already-saved`, `P3-L`), ce qui ferme la boucle (CLAUDE.md, § Priorités des défauts, LOW).
**Recyclage** : P2 (8 MEDIUM) et P3 (0) baissent ; les LOW de P3 touchent la zone de #1371, objet de P2-M1, mais
comme précisions d'affichage, non comme défauts d'origine commune : pas de signal de découpage pour la 70-1b.
**Dépendance** : la 70-1b ne se développe qu'une fois la 70-1a close ; la 70-1a reste `drafted` (P4). Statut :
**`ready-for-dev`**.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Ajout du 2026-12-03 (revue d'intégration de l'Epic 70)

- **La page d'export dit encore « 31 tables »** alors que l'export global en compte 32 depuis la 70-1a (`product_prices`). Sites : `crates/kesh-i18n/locales/fr-CH/messages.ftl:2743` et la même clé dans `en-CH`, `de-CH`, `it-CH` (l. 2649), plus le repli de `frontend/src/routes/(app)/export/+page.svelte:76`. L'énumération des tables doit citer les prix des articles. Aucune garde ne couvre ce compte : en ajouter une (le texte suit `TABLES_EXPORTEES`) ou le dire au Dev Agent Record. Texte seul, sans effet sur les livres. **Rattaché à l'AC-13, à la tâche T5 et au module `routes/(app)/export` (validation P1 du 2026-12-03, L2).**
