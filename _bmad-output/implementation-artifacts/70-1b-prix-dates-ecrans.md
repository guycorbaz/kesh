# Story 70-1b : prix datés et type de produit — l'écran du catalogue et la saisie d'une facture

Status: drafted

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**, **D6**, **D8**. Issues : **#1832**,
au service de **#223**. **Dépend de la 70-1a** (migration, règle du prix à une date, routes) : elle ne se développe
qu'une fois la 70-1a close et fusionnée dans `epic/70-factures-recurrentes`. Seconde moitié du découpage de la 70-1
(2026-12-02, six modules).

## Story

En tant que comptable,
je veux voir et tenir sur la fiche d'un article son **type** et ses **prix datés**, et que la ligne de facture reprise
du catalogue prenne **le prix en vigueur à la date de la facture**,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** : `kesh-i18n` (textes de l'écran, quatre locales), `frontend/src/lib/features/products` avec
`routes/(app)/products` (le domaine des articles), le domaine des factures du frontend
(`lib/components/invoices/ProductPicker.svelte`, `InvoiceForm.svelte`, `lib/features/invoices/invoice-lines.ts`).
Aucun crate serveur (`kesh-i18n` ne change que par ses catalogues `.ftl`). Borne de cinq respectée.

## Le code actuel (lu à `main` = `34e48cb25` ; relu à la validation P1 du 2026-12-02)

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
- **Formulaire de facture** `frontend/src/lib/components/invoices/InvoiceForm.svelte` : `date` (l. 192, `todayLocal()`
  par défaut), `onProductSelect` (l. 525) recopie nom, prix (`unitPriceFieldValue`), taux, compte dans une **ligne
  neuve**. La ligne ne garde pas le produit : une fois saisie, elle est à l'utilisateur. `LigneFormulaire`
  (`features/invoices/invoice-lines.ts` l. 31-43) n'a pas de champ d'article ; `initLines` et `reloadFromServer`
  (l. 868, `date = fresh.date`) passent par `ligneDepuisReponse`.
- **Tests Vitest** : les mocks de `products.api` de `InvoiceForm.test.ts` (l. 55-57) et de `products-page.test.ts`
  (l. 49-54) n'exportent que `listProducts` (et create/update/archive pour le second) ; `products-page.test.ts`
  l. 284-296 éditent le prix d'un article existant (`#form-price`, 48-10).
- **i18n** : `i18n-keys.test.ts` (`frontend/src/lib/shared/`) : `sitesTotal: 4090` (l. 1365), `MOTIFS_DYNAMIQUES` et
  `sitesGabarit` ; `frontend/scripts/lint-i18n-ownership.js` (`keyBelongsToFeature`, l. 184) : dans
  `features/products`, une clé `product-…` n'appartient pas à la feature `products`.
- **Manuel FR** `docs/manual/fr/user-manual.tex` : § *Catalogue produits* (l. 1690), *Création d'un produit*
  (l. 1694, prix l. 1703), *Création d'une facture* (l. 1724, bouton *Depuis catalogue* l. 1735).
- **E2E** : `frontend/tests/e2e/products.spec.ts`, `product-revenue-account.spec.ts`, `invoices.spec.ts`,
  `invoice-line-reorder.spec.ts` (créent des articles par l'API).

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend ce prix. La liste du sélecteur affiche le prix **à
  cette date** et dit « prix au <date> » (date formatée par `formatSwissDate`, texte par `i18nMsg`, clé `invoice-…` :
  `ProductPicker.svelte` n'a aujourd'hui aucun texte traduit). La date n'est envoyée que si elle est complète
  (`^\d{4}-\d{2}-\d{2}$`) et dans les années 1000 à 9999 (borne du serveur, 70-1a F8) ; vide ou incomplète, le
  paramètre est **omis** et le serveur prend le jour de Zurich, que l'étiquette reprend de `priceDate` dans la réponse
  (jamais `todayLocal()`). Avant le premier prix d'un article, le premier prix (DP4).
- **E2 — changer la date d'un brouillon ne réécrit aucune ligne ; un avis propose (DP6).** Une ligne saisie appartient
  à l'utilisateur ; Kesh ne la touche pas sans geste.
  - **Lien ligne → article, à l'écran seulement** : `LigneFormulaire` (`features/invoices/invoice-lines.ts`) gagne
    `_productId?: number` et `_pickedPrice?: string`, jamais envoyés au serveur (comme `_uiKey`) ; `onProductSelect`
    les pose ; `addFreeLine`, `addCommentLine` et `ligneDepuisReponse` ne les posent pas. La ligne de facture ne garde
    pas l'article côté serveur (70-1a F6, F8) : **un brouillon enregistré puis rouvert n'a plus de lien**, et l'avis
    ne vaut que pour les lignes prises au catalogue **dans la même saisie** (limite remontée au Project Lead, Q4).
  - **Ligne éligible** : chiffrée, `_productId` posé, prix inchangé depuis le choix (`unitPrice` égal à `_pickedPrice`,
    comparé en `Big`). Une ligne dont le prix a été retapé sort de l'avis ; la description ne compte pas.
  - **Déclencheur** : le seul geste sur le champ date (`onchange`), après la garde de format d'E1, un délai de 300 ms
    et une garde de séquence contre les réponses tardives ; **jamais** un `$effect` sur `date` (l'ouverture d'un
    brouillon et `reloadFromServer`, qui écrit `date = fresh.date`, ne doivent rien proposer).
  - **Calcul** : un `GET /api/v1/products/{id}?priceDate=<nouvelle date>` par article distinct des lignes éligibles ;
    avis pour les seules lignes dont le prix rendu diffère ; aucun avis sinon ; un échec de lecture n'affiche pas
    d'avis et ne bloque jamais l'enregistrement.
  - **Contenu** : bandeau `role="status"` sous la date : « Au <date>, le catalogue donne d'autres prix » et la liste
    (ligne, description, prix actuel → prix du catalogue) ; boutons **Reprendre ces prix** (en bloc : n'écrit que
    `unitPrice` et `_pickedPrice` des lignes listées, jamais description, taux ni compte) et **Garder les prix
    actuels** (écarte l'avis jusqu'au prochain changement de date). Rien sans geste.
  - Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons) et l'avoir n'a pas de sélecteur
    d'articles (`ProductPicker` n'a pas d'autre usage) : l'avis ne les concerne pas.
- **E3 — la fiche d'un article montre son historique.** Dans le dialogue de modification :
  - le **type** (liste lue par `GET /api/v1/product-types`, libellés i18n) ; un code inconnu (écrit par une version
    plus récente) s'affiche « Autre » par une option propre et, tant que l'utilisateur ne touche pas le sélecteur,
    `productType` est **omis** du `PUT` (absent = inchangé, 70-1a AC-10 ; renvoyer le code serait refusé, 400
    `PRODUCT_TYPE_UNKNOWN`) ;
  - le **champ prix reste** en modification (DP5), pré-rempli du prix en vigueur aujourd'hui, avec l'aide « vaut à
    partir d'aujourd'hui ; pour une autre date, utilisez la section Prix » ; un prix déjà annoncé à une date future est
    rappelé sous le champ (« nouveau prix le <date> ») ;
  - une section **Prix** : tableau des prix datés (date de validité, montant ; le prix **en vigueur aujourd'hui**
    marqué, aujourd'hui étant la `priceDate` rendue par le serveur ; si toutes les entrées sont futures, la marque est
    sur la plus ancienne, DP4), bouton **Ajouter un prix** (date et montant ; date du jour proposée) et un bouton
    **Retirer** par ligne, désactivé sur la dernière, son motif dit par un texte relié en `aria-describedby` (non une
    simple infobulle) ;
  - **après chaque ajout ou retrait**, l'écran remplace l'article tenu par le dialogue par l'article rendu (nouvelle
    `version` : le `PUT` suivant ne part pas en 409) et recharge la section ; si l'utilisateur n'a pas touché le champ
    prix (drapeau `priceTouched`), le champ est recalé sur le `unitPrice` rendu — sans quoi l'enregistrement du
    formulaire écrirait l'ancien prix à la date du jour et remplacerait celui qu'on vient d'ajouter (70-1a F5) ; s'il
    l'a touché, sa saisie est gardée et un avis le dit ;
  - un article **archivé** n'offre pas « Modifier » (`+page.svelte` l. 631, `{#if p.active}`) : son historique n'est
    pas visible à l'écran, et le refus « archivé » n'est atteignable que par l'API ; dit au manuel.
- **E4 — le tableau du catalogue** gagne la colonne **Type** ; la colonne **Prix** est le prix en vigueur aujourd'hui.
  La marque « nouveau prix le <date> » d'un prix **à venir** est **réservée à la fiche de l'article** (E3) : la liste
  de la 70-1a ne rend pas le prochain prix, et un `GET …/prices` par ligne serait un N+1 (variante au tableau : Q5).
- **E5 — la proposition du type (D6).** À la **création** comme à la modification, choisir « Loyer » **propose** le taux
  à 0 % s'il est actif et si l'utilisateur n'a pas déjà choisi un taux dans ce dialogue (drapeau `vatTouched`) — un avis
  le dit (« proposé pour un loyer : TVA exclue, art. 21 LTVA, sauf option ») ; le champ reste modifiable ; le taux
  enregistré d'un article existant n'est pas remplacé à l'ouverture du dialogue, seulement au changement de type, et
  l'avis le montre (taux proposé comparé en `Big`, non en chaîne). **Aucun compte de produits n'est proposé selon le
  type** (DP8).

## Critères d'acceptation

1. **Types et client API** : `ProductResponse` gagne `productType` et `priceDate` (la date **demandée**, 70-1a F8) ;
   `ListProductsQuery` et `getProduct` gagnent `priceDate` ; nouvelles fonctions `listProductPrices` (réponse
   `[{ id, validFrom, unitPrice }]`, 70-1a F8), `addProductPrice`, `removeProductPrice`, `listProductTypes` ; tests
   Vitest de la chaîne de requête (`priceDate` présent, absent, omis s'il est incomplet). Les mocks de `products.api`
   d'`InvoiceForm.test.ts` (l. 55-57) et de `products-page.test.ts` (l. 49-54) sont étendus (`getProduct`,
   `listProductTypes`, `listProductPrices`, `addProductPrice`, `removeProductPrice`) ; le mock de `listProducts` et
   de `getProduct` **applique la règle du prix à une date** sur `priceDate` (DP4 compris), sans quoi N1 ne mordrait
   pas.
2. **Sélecteur et formulaire de facture (E1)** : `ProductPicker` reçoit `priceDate` du formulaire ; la ligne reprend le
   prix à cette date. Vitest (`describe` à part, en fin d'`InvoiceForm.test.ts`) : facture datée du 2027-01-15, article
   à 1000.00 dès sa création et 1100.00 au 2027-01-01 → la ligne porte 1100.00 **et**
   `listProductsMock.mock.calls[…][0].priceDate === '2027-01-15'` ; datée du 2026-12-20 → 1000.00 ; datée d'avant le
   premier prix → le premier prix (DP4) ; date incomplète (année 0202) → paramètre omis, aucun toast d'erreur.
2b. **L'avis de DP6 (E2)**, Vitest :
   - (a) deux lignes prises au catalogue (1000.00 ; article à 1100.00 au 2027-01-01), puis date changée au 2027-01-15 :
     l'avis liste les deux lignes, **les lignes restent à 1000.00** ;
   - (b) « Reprendre ces prix » met 1100.00 dans `unitPrice` seulement (description, taux et compte inchangés) ; un
     nouveau changement de date propose de nouveau ;
   - (c) une ligne dont le prix a été retapé n'est pas listée ; (d) une ligne libre ou de commentaire non plus ;
   - (e) un brouillon ouvert (`invoice` fourni) n'affiche **aucun** avis et n'appelle **aucun** `getProduct`, ni à
     l'ouverture ni après `reloadFromServer` ;
   - (f) date vide ou incomplète : aucun appel ; (g) deux changements de date rapides : seul le dernier avis
     s'affiche ; (h) « Garder les prix actuels » écarte l'avis ; (i) échec du `GET` : pas d'avis, enregistrement
     possible ;
   - (j) si la story 75-2 est dans la base de départ : l'avis et « Reprendre » sont inactifs quand l'issue de
     l'enregistrement est inconnue (`unknownOutcome`), comme les autres gestes de saisie qu'elle gèle.
3. **Fiche de l'article (E3, E5)**, Vitest pour chaque état : type (liste lue du serveur ; code inconnu affiché
   « Autre » et **absent du corps du `PUT`** tant que le sélecteur n'est pas touché) ; champ prix en modification
   (DP5 : prix modifié → `updateProduct` reçoit le nouveau `unitPrice` ; prix inchangé → la même valeur ; aide « vaut à
   partir d'aujourd'hui ») ; section des prix (marque du prix en vigueur à la `priceDate` du serveur ; toutes futures →
   marque sur la plus ancienne) ; ajout, retrait ; refus de la dernière entrée et de la date déjà portée (message du
   serveur sous le champ, **saisie de la section gardée**, y compris sur un 409 de l'ajout ou du retrait) ; **après un
   ajout, le `PUT` suivant envoie la nouvelle `version`**, et un prix du jour ajouté puis le formulaire enregistré sans
   toucher au prix renvoie le prix ajouté ; proposition de TVA du loyer (`vatTouched`). Le conflit 409 du **`PUT`**
   (**#1371** : saisie gardée, avis de conflit) n'entre que si le Project Lead retient #1371 (Q3) ; sinon, le
   comportement actuel (fermeture) reste et `products-page.test.ts` le garde.
4. **Catalogue (E4)** : colonne Type (libellé ; code inconnu « Autre »), prix d'aujourd'hui ; la marque du prix à venir
   est dans la fiche (AC-3) ; Vitest.
5. **Une facture émise ne change jamais**, vu de l'écran : E2E — facture validée et brouillon montés depuis un article,
   puis un prix rétroactif ajouté sur la fiche → la facture validée et le brouillon rouverts montrent leurs prix
   d'origine, et le brouillon rouvert n'affiche **aucun avis** (E2). Les dates restent dans un exercice ouvert (le
   test crée l'exercice 2027 s'il date en 2027) ; dates du jour par `todayInZurich()` / `ajouterJoursIso`
   (`tests/e2e/helpers/dates.ts`), jamais `new Date()`.
6. **E2E** `frontend/tests/e2e/product-dated-prices.spec.ts` (neuf) : parcours « annoncer en décembre le loyer de
   janvier » — créer l'article « Loyer, objet A » de type Loyer (montants factices, **aucune donnée réelle**), ajouter un
   prix au 1er janvier, saisir une facture datée de janvier depuis le catalogue (prix de janvier), une autre datée de
   décembre (prix de décembre) ; puis, dans la saisie de décembre, changer la date en janvier : l'avis propose le prix
   de janvier, « Reprendre ces prix » l'applique. Dates relatives au jour par `tests/e2e/helpers/dates.ts`.
7. **Textes** : chaque texte neuf de l'écran a sa clé dans les **quatre** catalogues (`crates/kesh-i18n/locales/*/messages.ftl`),
   `npm run lint-i18n-ownership` vert : dans `lib/features/products/*`, des clés `products-…` (une clé `product-…`
   n'appartient pas à la feature `products`), ou les libellés `product-type-<code>` de la 70-1a résolus dans la page
   (`routes/`), comme le fait déjà `+page.svelte` ; textes de `ProductPicker.svelte` et de l'avis en `invoice-…` par
   `i18nMsg`. `i18n-keys.test.ts` : le préfixe `'product-type-'` ajouté à `MOTIFS_DYNAMIQUES` avec ses six codes ;
   `sitesGabarit`, `sitesNonResolus` et `sitesTotal` (4090 à `34e48cb25`) **recomptés depuis la source après la
   reprise** des Epics 71 et 73 et de la story 75-2. Les dates affichées passent par `formatSwissDate`
   (`local-date-guard.test.ts`).
8. **Test rouge d'abord** : AC-2 (la ligne à 1100.00) et AC-2b (a) rouges au premier commit, hash et sortie au Dev
   Agent Record.
9. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché) :
   - N1 le sélecteur n'envoie pas `priceDate` → AC-2 rouge (assertion sur l'appel) ;
   - N2 le sélecteur reçoit `todayLocal()` au lieu de la date de la facture → AC-2 rouge ;
   - N3 le changement de date réécrit les lignes sans geste → AC-2b (a) rouge ;
   - N4 le bouton Retirer actif sur la dernière entrée → AC-3 rouge ;
   - N5 le type Loyer écrase un taux déjà choisi → AC-3 rouge ;
   - N6 l'avis calculé par un `$effect` sur `date` → AC-2b (e) rouge ;
   - N7 les lignes à prix retapé ne sont pas exclues → AC-2b (c) rouge ;
   - N8 pas de garde de séquence → AC-2b (g) rouge ;
   - N9 « Reprendre » réécrit aussi la description → AC-2b (b) rouge ;
   - N10 le champ prix masqué en modification → AC-3 (DP5) rouge ;
   - N11 l'article tenu par le dialogue n'est pas remplacé après un ajout → AC-3 (`version`) rouge ;
   - N12 le `PUT` renvoie le code de type inconnu → AC-3 rouge.
10. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
    Record et au prompt de la revue de code) : catalogue avec colonne Type ; fiche d'un article avec historique et
    prix en vigueur marqué ; prix annoncé à une date future rappelé sous le champ prix ; champ prix en modification et
    son aide « vaut à partir d'aujourd'hui » (DP5) ; dialogue d'ajout ; refus de la dernière entrée ; refus de la date
    déjà portée ; article dont tous les prix sont futurs ; type inconnu affiché « Autre » ; proposition de TVA du
    loyer ; sélecteur d'articles montrant « prix au <date> » ; ligne de facture reprise au prix de la date ; **avis de
    DP6** affiché, puis après « Reprendre ces prix », puis écarté ; l'état 409 avec saisie gardée si #1371 est retenu.
    Les captures de la fiche et de la facture remplacent les `\keshscreenshot` périmés du manuel.
11. **Manuel FR** (`docs/manual/fr/user-manual.tex`, § *Catalogue produits* l. 1690, *Création d'un produit* l. 1694,
    *Création d'une facture* l. 1724) — **toute règle visible écrite** (règle du Project Lead du 2026-12-01) : le type
    et sa liste ; un type inconnu lu « Autre » ; le prix en vigueur à une date (l'entrée la plus récente au plus tard à
    cette date ; avant le premier prix, le premier prix — DP4) ; le prix modifié dans la fiche vaut à partir
    d'aujourd'hui, un prix futur ou passé passe par la section Prix (DP5) ; le prix repris à la **date de la facture**
    au choix de l'article ; changer ensuite la date ne réécrit rien, **un avis propose** de reprendre les prix (DP6),
    et ses limites : seules les lignes prises au catalogue dans la même saisie et dont le prix n'a pas été retapé, pas
    à l'ouverture d'un brouillon enregistré, rien sans geste ; l'ajout et le retrait d'un prix, leurs refus (dernière
    entrée, date déjà portée, article archivé — non modifiable à l'écran —, années 1000 à 9999) ; la proposition de
    TVA du loyer ; « une facture émise, comme un brouillon, garde ses prix » ; la reprise à la mise à jour (prix daté
    de la création de l'article, type « autre »). Texte périmé corrigé dans la même passe : l. 1735 (« la ligne ne
    reste pas liée à lui », à nuancer pour l'avis) ; l. 1698-1704 citent « Code interne » et « Unité », absents du
    formulaire : corrigés ici (même section). Captures `\keshscreenshot` à jour. PDF non commités. **Seul le manuel
    FR** (DP9) ; DE, IT, EN plus tard.
12. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (les catalogues
    `kesh-i18n` changent : `cargo test -p kesh-i18n` et le gate complet au push), **E2E complet** en local avant tout
    push de code et au dernier commit de code.

## Tâches / sous-tâches

- [ ] **T0 — reprise** : la 70-1a fusionnée dans l'epic ; **base de départ** : `main` après l'Epic 71 (0.23.0), l'Epic
      73 et la story 75-2, ou reprise de `main` dans la branche de l'epic avant le développement. Recoupements relevés à
      la validation P1 (2026-12-02) :
      - `origin/epic/71-corrections-0204` modifie `InvoiceForm.svelte` (+28/−5 : bandeau D4 vers l. 189,
        `clientErrorShown`/`showClientError` et son `$effect` vers l. 724-745, `onSubmit`, libellé Contact
        `id="invoice-contact"` vers l. 952, à dix lignes du champ date) et `InvoiceForm.test.ts` (+82 en fin de
        fichier), `invoices.spec.ts` et `invoice-line-reorder.spec.ts` ; ni `date`, ni `onProductSelect`, ni l'ajout de
        ligne, ni le chargement d'un brouillon ;
      - `origin/story/75-2-facture-reponse-perdue` n'a encore que des tests (`InvoiceForm.test.ts` +306/−1), mais sa
        fiche annonce dans `InvoiceForm.svelte` un `<fieldset disabled={unknownOutcome}>` autour des champs (date
        comprise), des gardes dans `onProductSelect` et le bouton « Depuis catalogue », un `catch` borné autour de
        `createInvoice` : l'avis de DP6 se place hors du `fieldset` ou y est gardé explicitement (AC-2b (j)) ;
      - `origin/epic/73-corrections-suite` et les stories 75-3 et 75-4 touchent `user-manual.tex` hors des sections du
        catalogue (l. 1690-1735) ;
      - tests neufs dans des `describe` à part, en fin de fichier ; `sitesTotal` recompté après la reprise ;
      P3/P4 retenues par le Project Lead (Q3 : #881, #1371, #1340 pour le seul site des articles) ; Change Log.
- [ ] T1 — test rouge (AC-8).
- [ ] T2 — types et client API (AC-1).
- [ ] T3 — sélecteur et formulaire de facture, avis de DP6 (AC-2, AC-2b).
- [ ] T4 — fiche de l'article et catalogue (AC-3, AC-4).
- [ ] T5 — textes et catalogues (AC-7).
- [ ] T6 — E2E (AC-5, AC-6) ; mutations (AC-9).
- [ ] T7 — recette visuelle (AC-10) ; manuel (AC-11) ; notes de version.
- [ ] T8 — gates (AC-12).

## Dev Notes

### Ressources

Worktree de la story (`kesh-70-1`, à côté du dépôt principal ; ou un worktree propre à la 70-1b si la 70-1a y est encore ouverte), **port
3701**, bases **`kesh_701`** et **`kesh_e2e_701`**. Montage Playwright : `docs/testing.md` § *Prérequis Playwright
local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` installée).

### Hors périmètre

Le contrat récurrent et la date de **période** (70-2, 70-3 : la période facturée, non la date de la facture, y fixe le
prix). Le prix propre au contrat (D7). Le lien persistant d'une ligne de facture à son article (colonne
`invoice_lines.product_id`), qui étendrait l'avis de DP6 aux brouillons rouverts (Q4). Un compte de produits proposé
selon le type (DP8). Les manuels DE, IT, EN (DP9).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: frontend/src/routes/(app)/products/+page.svelte] ; [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: docs/manual/fr/user-manual.tex#Catalogue produits]

## Questions au Project Lead

- **Q1** — changer la date d'une facture après avoir choisi des articles : rien ne bouge (E2). Voulez-vous un avis qui
  propose de reprendre les prix du catalogue à la nouvelle date ? Il demande de garder dans la ligne, à l'écran
  seulement, l'article d'origine. → **tranchée : DP6** (un avis propose).
- **Q2** — le prix ne se modifie plus dans le formulaire d'un article existant, seulement par la section des prix
  (E3). D'accord ? → **tranchée : DP5** (le prix de la fiche reste modifiable et vaut à partir d'aujourd'hui ; un prix
  futur ou passé passe par la section des prix datés).
- **Q3** — P3/P4 du même écran à retenir : #881, #1371, et le site des articles de #1340 (à scinder d'abord). →
  **ouverte** (non tranchée le 2026-12-02).
- **Q4 (validation P1)** — **limite de DP6** : la ligne de facture ne garde pas l'article côté serveur ; l'avis ne vaut
  donc que pour les lignes prises au catalogue dans la même saisie. Le cas d'usage « préparer en décembre la facture
  de janvier » passe souvent par un brouillon enregistré, rouvert, puis redaté : l'avis n'y apparaît pas. Options :
  (a) l'assumer et l'écrire au manuel (retenu par la fiche en attendant) ; (b) retrouver l'article à la réouverture
  par la description égale au nom, unique dans la société — fragile ; (c) persister `invoice_lines.product_id`
  (migration additive, à rapprocher de celle de la 70-2, D11). Recommandation : (a) ici, (c) à étudier avec la 70-2.
- **Q5 (validation P1)** — la marque « nouveau prix le <date> » au **tableau** du catalogue demanderait un champ
  `nextPriceDate` / `nextUnitPrice` dans la liste de la 70-1a ; la fiche la réserve à la fiche de l'article (E4).
  La voulez-vous au tableau ?
- **Q6 (validation P1)** — **droits** : la page des articles ne lit aucun rôle ; faut-il masquer « Ajouter un prix » et
  « Retirer » à un Lecteur (le serveur refuse déjà) ? Et une **confirmation** avant « Retirer » ?
- **Q7 (validation P1)** — **E5 sur un article existant** : choisir « Loyer » propose 0 % même si l'article portait un
  autre taux enregistré (le changement de type est un geste, l'avis le montre). Ou la proposition se limite-t-elle à
  la création ?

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

## Notes de version

- La fiche d'un article montre son **type** et ses **prix datés** ; on y annonce un nouveau prix à une date future.
- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; changer la date
  ensuite ne modifie pas les lignes déjà saisies, mais un avis propose de reprendre les prix du catalogue à la
  nouvelle date (pour les lignes prises au catalogue pendant la même saisie).
- Le prix modifié dans la fiche d'un article vaut à partir d'aujourd'hui ; un prix futur ou passé se saisit dans la
  section des prix datés.
- Les factures émises et les brouillons gardent leurs prix.

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted`, sur `9beced673`. Seconde moitié du découpage de la 70-1.
  Validation à venir (P1 complète).
- 2026-12-02 — décisions du Project Lead DP4 à DP9 inscrites (commit `4094c6309`).
- 2026-12-02 — validation P1 (Sonnet, contexte frais, adversariale) : 0 CRITICAL, 4 HIGH, 9 MEDIUM, 5 LOW ; tous
  remédiés dans la fiche (§ Validation P1) ; quatre questions neuves au Project Lead (Q4 à Q7) ; Q3 reste ouverte.
  Statut maintenu `drafted` : une passe P2 complète est requise (Opus), et AC-3 dépend de Q3.

## Validation P1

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

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
