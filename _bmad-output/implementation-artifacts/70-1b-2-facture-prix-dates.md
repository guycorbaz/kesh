# Story 70-1b-2 : la facture prend le prix à sa date — sélecteur d'articles

Status: done

> **Variante A, décision de Guy du 2026-12-10** (premier recyclage, CLAUDE.md § *Les cas rares s'écrivent, ils ne se codent
> pas*). Cette story ne livre que **le choix de l'article au prix valable à la date de la facture** (E1). Le bouton
> « Prix du catalogue à cette date », sa lecture bloquante et le gel qui l'accompagne **sortent dans la story 70-1b-3**
> (`70-1b-3-bouton-prix-catalogue.md`), qui dépend de celle-ci ; l'Epic 70 compte donc six stories. Pour recalculer
> une ligne à une autre date, le geste explicite existe déjà : la retirer et la reprendre au catalogue. Le détail est au
> Change Log (entrée du 2026-12-10, variante A).

*(Née le 2026-12-03 du découpage de la 70-1b, `70-1b-prix-dates-ecrans.md`, qui garde son historique de validation.
Validations P1 à P6 faites le 2026-12-03 sur la fiche d'avant la variante A (voir le Change Log) ; la boucle recommence à P1 sur la fiche réduite.)*

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — **D5**. Issues : **#1832**, au service de
**#223** (Epic 80). **Dépend de la 70-1a** (règle du prix à une date, routes) **et de la 70-1b-1** (close le 2026-12-10 :
elle a posé `ProductResponse.priceDate`, `getProduct(id, priceDate?)` et leurs tests ; cette fiche les **réemploie** et
n'ajoute que `priceDate` à la **liste**). **La 70-1b-3 dépend de celle-ci**, non l'inverse. Q8 (ordre avec l'Epic 77) est
**levée** : la 77-0 (un fichier par chapitre) et la 77-1a (chapitre *Facturation* réécrit) sont dans `main`.

## Story

En tant que comptable,
je veux que la ligne de facture reprise du catalogue prenne **le prix en vigueur à la date de la facture**,
afin de préparer en décembre une facture de janvier au bon prix, sans retoucher les factures déjà émises.

## Modules touchés (règle de splitting préventif)

**Trois** (production) : `kesh-i18n` (une clé, quatre locales ; seuls les catalogues `messages.ftl` changent), le domaine
des factures du frontend (`lib/components/invoices/ProductPicker.svelte` et `InvoiceForm.svelte`, qui lui passe la date),
et `frontend/src/lib/features/products` pour le seul client API (`products.api.ts`, `products.types.ts` : `priceDate` de la
**liste**, rien d'autre). Les tests, la fiche, le manuel FR (`docs/manual/fr/chapitres/utilisateur/facturation.tex`) et les
helpers E2E ne comptent pas comme modules (CLAUDE.md § *La passe ciblée*). Borne de cinq respectée ; la story ne touche ni
`kesh-api` ni `kesh-db`.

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
  recopie nom, prix (`unitPriceFieldValue`), taux, compte dans une **ligne neuve** ; le sélecteur s'ouvre par « Depuis
  catalogue » (l. 1379, déjà gelé par la 75-2) et se rend l. 1439.
- **Dates** : `estDateStockable` (`shared/utils/date-filtre.ts` l. 19-25 : format, année ≥ 1000, date réelle) ;
  `formatSwissDate` (`shared/utils/swiss-date.ts`).
- **Tests Vitest** `InvoiceForm.test.ts` (2633 lignes) : le mock de `products.api` (l. 55-57) n'exporte que
  `listProducts` ; `notifyError` et `notifySuccess` sont mockés (l. 62) ; `pinClock()` (`shared/utils/pin-clock.test-helper.ts`)
  fige l'horloge à `2026-11-04T23:30:00Z`, soit le **2026-11-05 à Zurich**.
- **i18n** : `i18n-keys.test.ts` — `sitesTotal: 4359` (l. 1492), `sitesNonResolus: 31` (l. 1493), `sitesGabarit: 13`
  (l. 1501) à `075201d27` ; la clé `invoice-product-price-date` est libre dans les catalogues et dans `frontend/src`
  (relevé du 2026-12-10). `npm run lint-i18n-ownership` : les composants de `lib/components` n'ont pas de feature, donc
  une clé `invoice-…` y passe.
- **Manuel FR** (chapitre réécrit de la 77-1a, un fichier par chapitre depuis la 77-0)
  `docs/manual/fr/chapitres/utilisateur/facturation.tex` : `\subsection{Le prix et le taux de TVA d'une ligne}`
  (l. 163, `\label{sec:prix-taux-ligne}`), `\subsection{Le compte de produit d'une ligne}` (l. 191) dont la règle
  R047 « La copie a lieu une fois~: la ligne ne reste pas liée à l'article. » (l. 206, **reste vraie** : cette fiche n'y
  change rien) ; `\subsection{Créer une facture}` (l. 56). Chaque `\subsection` suit `\keshconcept`, `\keshmiseenoeuvre`,
  `\keshregles` (`python3 -I scripts/langage-clair.py structure`). Les règles reportées d'un epic portent
  `% report epic N` (77-0 ; **aucun script ni test ne lit ce marqueur** : `git grep -e 'report epic'` hors manuel et fiches est vide). Le chapitre `carnet-d-adresses.tex` (l. 123-175, « Les prix datés d'un
  produit », 70-1b-1) dit déjà qu'« une facture déjà émise ne change jamais quand le prix de l'article change » : la
  nouvelle section s'y accorde. 
- **Rappel** (pour la règle que la fiche écrit au manuel) : un rappel reprend les lignes **enregistrées** de la facture
  d'origine, jamais le catalogue. `InvoiceLine.unit_price` est une colonne de `invoice_lines`
  (`crates/kesh-db/migrations/20260416000001_invoices.sql` l. 47, `DECIMAL(19,4) NOT NULL` ; entité
  `crates/kesh-db/src/entities/invoice.rs` l. 84, qui n'a **aucun** `product_id` ; l. 3-5 : « modifier un produit catalogue ne
  doit PAS altérer une facture existante ») ; `build_qrbill_inputs(invoice, lines: &[InvoiceLine], …, document: PdfDocument, …)`
  (`crates/kesh-api/src/routes/invoice_pdf_service.rs` l. 401-411) construit le PDF **d'une facture et d'un rappel** par le
  même chemin : `lignes_pdf(lines)` (l. 103-117, `l.unit_price`, `l.description`, `l.vat_rate`, `l.line_total`, appelée
  l. 517), le rappel ne différant que par `reminder` (bras `PdfDocument::Reminder` du `match`, l. 489-500, et `reminder,` l. 560 : montants dus et frais).
- **E2E** : `frontend/tests/e2e/invoices.spec.ts` (l. 798 : « Depuis catalogue ») ; `product-dated-prices.spec.ts` (70-1b-1)
  crée ses articles et ses prix **par l'API, en ligne** (`ctx.post('/api/v1/products')`, `…/prices`) : **aucun helper
  partagé** (`createProductViaApi`, `addPriceViaApi` absents d'`helpers/api-fixtures.ts`) ;
  `createFiscalYearViaApi(page)` (`api-fixtures.ts` l. 535) ne crée que l'exercice de **l'année du jour** ;
  `todayInZurich()` (l. 527) ; `ajouterJoursIso` (`helpers/dates.ts` l. 31).

## Recoupements avec les epics en cours (relevé du 2026-12-10)

- **Epic 100** (`origin/epic/100-socle-interface-suite`, suite de l'Epic 98) :
  - **garde `ui/tableaux-inventory.test.ts` (98-4)** : elle fixe **`InvoiceForm.svelte: 1`** `<table>`. Cette fiche
    **n'ajoute ni ne retire aucun `<table>`** : la garde reste verte. À la fusion de l'epic dans `main`, **relire
    l'inventaire** (le fichier n'est pas encore dans `epic/70`) ;
  - **98-5 (`FormField`)** : le formulaire de facture est **écarté** du socle ; aucun `FormField` ici ;
  - **98-6 (`DateInput`)** : une garde des `type="date"` restants y listera `InvoiceForm` (`invoice-date` et
    `invoice-due-date`, l. 1042 et 1046). Cette fiche **n'ajoute aucun champ de date** ; elle lit `date` en `AAAA-MM-JJ`.
    **Si #1897 déploie `DateInput` sur `invoice-date`**, l'état `date` doit rester `AAAA-MM-JJ` (c'est ce qu'`estDateStockable`
    et `getProduct` consomment) et les tests qui posent la date (`fireEvent.input` sur `#invoice-date`) se reprennent.
- **Socle de l'interface de l'Epic 98 (`main` v0.26.0)** : `PageHeader`, `StatusBadge`, `ui/table` ne servent pas ici.
  `Amount` s'emploie « pour tout montant d'une colonne ou d'un total » : la ligne du sélecteur n'est ni l'un ni l'autre, le
  montant garde donc `formatInvoiceTotal` en texte (arbitrage de la fiche, Q10-13). `gabarit-inventory.test.ts` (98-3) :
  aucun `<h1>` ajouté.
- **75-2 (`main` v0.23.1)** : aucun changement ici ; ses tests restent verts.
- **70-1b-3** (le bouton) : se bâtit sur cette fiche ; elle réemploie le gel de la 75-2 (voir sa fiche).
- **Epic 77** : les règles s'écrivent dans le chapitre réécrit (AC-10). **Epic 80** (factures récurrentes) : la colonne
  `invoice_lines.product_id` y reste « à étudier » (DP11) ; aucun recoupement de fichier.
- **70-1b-1** : close ; la fusion d'`epic/70` dans la branche de la story a **déjà** `getProduct(id, priceDate?)` ; les
  catalogues, `i18n-keys.test.ts` (`sitesTotal`) et le manuel sont ceux de `075201d27`.

## Décisions de la fiche

- **E1 — la date de la facture fixe le prix au choix de l'article.** Le sélecteur reçoit la date de la facture et
  appelle `listProducts({ …, priceDate: date })` ; la ligne reprend le prix **rendu pour cette date**. La liste du
  sélecteur affiche le prix **à cette date** et l'étiquette « prix au <date> », **par ligne, sous le prix** (lue de `p.priceDate` de chaque ligne ; `data-testid="product-picker-price-date"` ; date par `formatSwissDate`, texte par
  `i18nMsg`, clé `invoice-…`). La date n'est envoyée que si elle est **stockable** au sens d'`estDateStockable`,
  jamais par une expression réécrite à la main ; vide ou incomplète, le paramètre est **omis**, le serveur prend le
  jour de Zurich. **Source unique de l'étiquette** : elle lit **toujours** la `priceDate` **de la réponse** ; absente,
  pas d'étiquette ; jamais la date de la facture ni `todayLocal()`. Avant le premier prix d'un article, le serveur rend
  le premier prix (DP4) : l'écran recopie ce qu'il reçoit. **Aucune règle de prix à une date n'est réécrite côté
  écran** : `product-prices.ts` (70-1b-1, `entreeEnVigueur`) sert à l'historique d'**un** article ; ici le prix vient
  toujours du serveur.
- **E2 — changer la date ne change aucun prix.** Aucune lecture, aucun message, aucune minuterie : **aucun
  gestionnaire n'est attaché au champ date** pour cette story, et aucun `$effect` sur `date`. Les lignes gardent leur prix.
  Pour recalculer une ligne à une nouvelle date, le geste est explicite et existe déjà : **retirer la ligne et la
  reprendre au catalogue** (le sélecteur lit alors la date affichée). Le bouton « Prix du catalogue à cette date » qui
  le ferait d'un clic est la story **70-1b-3** (DP17 y est reprise). Les lignes d'un brouillon rouvert gardent leur prix
  enregistré (la ligne ne garde pas l'article côté serveur, 70-1a F6, F8).
- Une facture validée n'est pas éditable (le formulaire ne sert qu'aux brouillons, `invoices/[id]/edit/+page.svelte`)
  et l'avoir n'a pas de sélecteur d'articles : le sélecteur datant ne les concerne pas.
- **E3 — la ligne reprise est une copie.** Une ligne de facture garde son `unit_price` (colonne de `invoice_lines`) :
  un changement de prix de l'article n'y change rien, ni dans la facture, ni dans le PDF, ni dans un **rappel**, qui
  reprend les lignes enregistrées de la facture d'origine (`lignes_pdf`, voir *Le code actuel*). Rien à coder : la règle
  s'écrit au manuel (AC-10) et se **prouve au code** par la citation ci-dessus.

## Critères d'acceptation

1. **Client API** : `ProductResponse.priceDate` et `getProduct(id, priceDate?)` **existent** (70-1b-1, avec leurs
   tests) : cette fiche **n'y touche pas**. Elle ajoute `priceDate?` à `ListProductsQuery` et à `buildQueryString`
   (par `params.set('priceDate', …)` dans `buildQueryString`, qui emploie `URLSearchParams`), et **un test** à `products.api.test.ts` (présent : chaîne de
   requête avec `priceDate=2027-01-15` ; absent : pas de `priceDate`). La garde « omis s'il est incomplet »
   appartient à l'**appelant** (`ProductPicker`), non au client API, qui envoie ce qu'on lui donne.
   **Mocks des tests neufs** (`describe` à part en fin d'`InvoiceForm.test.ts`, sous `pinClock()` : jour de Zurich
   simulé = 2026-11-05). Le mock de `products.api` est étendu (`getProduct`). Deux articles factices :
   **A** (id 501, « Loyer, objet A ») : 1000.00 dès le 2026-11-01 (son premier prix), 1100.00 dès le 2027-01-01 ;
   **B** (id 502, « Loyer, objet B ») : 500.00 dès le 2026-11-01, 550.00 dès le 2027-01-01. Les prix sont rendus à
   quatre décimales (« 1100.0000 »), comme le serveur. Le mock de `listProducts` **applique la
   règle du prix à une date** (celui de `getProduct` n'est qu'un espion, asserté non appelé : sa règle datée est écrite par la 70-1b-3 ;
   l'article B n'est posé ici que pour tenir A parmi deux articles) :
   - `priceDate` fourni → le prix en vigueur à cette date (avant le 2026-11-01, le premier prix : DP4) et
     `priceDate` = la date fournie ;
   - `priceDate` absent → la règle appliquée au **2026-11-06**, jour du serveur simulé, distinct du jour client
     simulé (2026-11-05), et `priceDate: '2026-11-06'` ; sans quoi une étiquette lue de `todayLocal()` passerait.
   Les mocks existants de `listProducts` d'`InvoiceForm.test.ts` restent tels quels (articles **sans** `priceDate`).
   **Aide de test** : l'aide qui choisit un article au sélecteur est `pickFirstProduct` (`InvoiceForm.test.ts` l. 629, locale au
   `describe` « pré-remplissage depuis le catalogue (Story 16-2b, AC-B3) », l. 601) ; elle **prend la première entrée** du
   sélecteur. Elle se **remonte au niveau du fichier** (son corps ne change pas, les tests de la 16-2b restent verts) et
   gagne un **paramètre facultatif de nom** (`name?: string`) : absent, elle prend la première entrée comme avant ; donné
   (« Loyer, objet A »), elle clique l'entrée dont le nom (`div.font-medium`) est ce nom. Les tests neufs choisissent ainsi A parmi A et B.
   (`choisir`, l. 2350, choisit un **contact** : sans rapport.)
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
3. **Changer la date ne change aucun prix (E2)**, Vitest, dans le `describe` neuf : deux lignes prises au catalogue le
   2026-12-20 (A, puis A de nouveau) à `1000.00`, puis la date changée au 2027-01-15.
   - (a) après le changement (événements `input` et `change`) et le rendu, **`listProductsMock` n'a pas été rappelé depuis
     son dernier état** (nombre d'appels relevé avant le changement), `getProduct` n'est pas appelé, les deux lignes
     restent à `1000.00` ;
   - (b) dans un brouillon ouvert (`invoice` fourni, lignes enregistrées), le changement de date ne lit rien et ne change
     aucune ligne ;
   - (c) **témoin du geste explicite** : après (a), une ligne retirée puis reprise au catalogue prend `1100.00` (le
     sélecteur lit la date affichée) ; l'autre ligne reste à `1000.00`.
4. **Une facture émise ne change jamais**, vu de l'écran, E2E. **Dates relatives au jour** J = `todayInZurich()`
   (`tests/e2e/helpers/api-fixtures.ts`), décalées par `ajouterJoursIso` (`tests/e2e/helpers/dates.ts`), jamais
   `new Date()` : D = J+20 (date des factures), V = J+10 (date du prix ajouté après coup). V ≠ J, puisque le premier
   prix de l'article est daté du jour de sa création (`add_price` refuse une date déjà prise, 409), et V ≤ D. Le test
   crée l'exercice de l'année de D s'il en a besoin (helper à paramètre d'année, voir plus bas).
   - Un article à 1000.00 créé par l'API ; une facture validée et un brouillon, datés de D, montés depuis cet article
     **avant** l'ajout du prix (lignes à 1000.00), **par l'écran** (formulaire de facture, article choisi au sélecteur, le
     prix de D étant alors 1000.00), dans `frontend/tests/e2e/invoice-dated-prices.spec.ts` (le même fichier qu'AC-5). Les
     helpers existants ne conviennent pas (`createAndValidateInvoiceViaApi` : ligne fixe à 200.00, date du jour). La
     validation exige un contact à adresse (`createContactWithAddressViaApi`) et un compte bancaire principal
     (`ensurePrimaryBankAccountViaApi`) : à poser avant.
   - Un prix de 1200.00 ajouté à V **par l'API** (`POST …/prices`, indépendant de l'écran de la 70-1b-1 ; il exige la
     `version` de l'article, relue après chaque ajout ; **session administrateur**).
   - **Non-vacuité** : avant de rouvrir les factures, le test asserte que `GET /products/{id}?priceDate=D` rend 1200.00.
   - La facture validée et le brouillon rouverts montrent le prix 1000.00 : « 1’000.00 » (`formatInvoiceTotal`, apostrophe U+2019) dans la cellule du prix de la ligne de la fiche validée (locator de cellule, non `getByText` global : ce montant y figure aussi aux totaux) ; `1000.00` dans le champ du brouillon.
   - **Observateur réseau** : `page.on('request')` relève toute requête dont l'URL contient `/api/v1/products`, **posé
     après le chargement du brouillon** (réseau au repos). Dans le brouillon rouvert, la date passe à D+1 ; après une
     attente d'**une seconde** (seule elle compte : `waitForLoadState('networkidle')` sur un réseau déjà au repos se
     résout aussitôt) puis le réseau au repos, aucune requête relevée, la ligne reste à 1000.00.
   - **Témoin positif**, dans le même brouillon : le relevé est vidé, une ligne est ajoutée depuis le catalogue ; le
     sélecteur émet **une** requête de liste portant `priceDate=<D+1>`, la ligne prend 1200.00 ; l'étiquette « prix au <D+1> » (au format suisse `JJ.MM.AAAA`) se lit **sélecteur ouvert,
     avant le clic** (le sélecteur se ferme au choix) ; la ligne enregistrée reste à 1000.00.
   - **Helpers à écrire dans `helpers/api-fixtures.ts`** (aucun n'existe ; `product-dated-prices.spec.ts` les écrit en
     ligne) : `createProductViaApi`, `addPriceViaApi` (relit la `version`), et un
     **paramètre d'année** à `createFiscalYearViaApi(page, year?)` (défaut : l'année du jour ; **tolère un exercice déjà
     présent**) : D et D_tard tombent dès décembre dans l'année suivante. AC-4 et AC-5 partagent ces helpers ; `product-dated-prices.spec.ts` n'est pas reprise (`archiveProductViaApi`, dont n'a besoin que le bouton, est écrit par la 70-1b-3).
5. **E2E** `frontend/tests/e2e/invoice-dated-prices.spec.ts` (neuf) : parcours « préparer en décembre la facture de
   janvier », en dates relatives (mêmes helpers qu'AC-4) : article « Loyer, objet A » créé par l'API à 1000.00
   (premier prix daté de J), puis 1100.00 ajouté à V = J+30 (montants factices, **aucune donnée réelle**) ; D_tôt =
   J+10, D_tard = J+40 ; exercice de l'année de D_tard créé s'il le faut.
   - Une facture datée de D_tard, ligne prise au catalogue : 1100.00, étiquette « prix au <D_tard> ».
   - Une autre datée de D_tôt : 1000.00. Dans celle-ci, la date passe à D_tard : la ligne **reste** à 1000.00 ; la ligne
     retirée puis reprise au catalogue : 1100.00.
   Les deux cas se lisent aussi à `axe` (pas de violation sur le sélecteur ouvert ni sur le formulaire), comme le fait
   `product-dated-prices.spec.ts` pour le dialogue des prix.
6. **Texte** : la clé `invoice-product-price-date` (étiquette du sélecteur, « prix au { $date } ») dans les **quatre**
   catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), lue par `i18nMsg`, avec un repli qui porte `{ $date }` et un site qui passe `{ date }` : la garde `i18n-entrees-a-variables.test.ts` (site, repli, quatre locales) s'applique. `npm run lint-i18n-ownership`
   vert ; `sitesGabarit`, `sitesNonResolus` et `sitesTotal` (13, 31 et 4359 à `075201d27`) **recomptés depuis la source**
   après l'ajout, puis à la fusion de l'epic dans `main` (l'Epic 100 porte sa propre valeur : 4317 à sa tête). Date
   affichée par `formatSwissDate` (`local-date-guard.test.ts`).
7. **Test rouge d'abord** : AC-2 (a) rouge au premier commit, hash et sortie au Dev Agent Record.
8. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré puis touché). Chaque mutation nomme le
   test qui la tue :
   - N1 le sélecteur n'envoie pas `priceDate` → AC-2 (a) (assertion sur l'appel) ;
   - N2 le sélecteur reçoit `todayLocal()` au lieu de la date de la facture → AC-2 (a) (jour simulé 2026-11-05 :
     ligne à 1000.00 et appel avec `2026-11-05`) ;
   - N3 la garde `estDateStockable` retirée du sélecteur → AC-2 (c) (`priceDate: '0202-…'` présent dans l'appel) ;
   - N4 l'étiquette lue de `todayLocal()` au lieu de la `priceDate` de la réponse → AC-2 (d) (date vide : « 05.11.2026 ») ;
   - N5 l'étiquette lue de la date de la facture en repli quand la réponse n'a pas de `priceDate` → AC-2 (e) ;
   - N52 `buildQueryString` n'écrit pas `priceDate` → test d'AC-1 (`products.api.test.ts`, cas « présent ») ;
   - N6 un gestionnaire `onchange` (ou un `$effect`) sur `date` qui déclenche une relecture des prix → AC-3 (a) ;
   - AC-3 (b) et (c) sont des **témoins, sans mutation propre** ; les deux E2E (AC-4, AC-5) ne nomment pas de mutation en plus des unitaires (N1 ferait rougir AC-5) ;
   - *Numéros retirés ou sortis, non réutilisés* : N7 à N51 sont retirés de cette fiche (ceux qui restent valables sont à la 70-1b-3, le bouton) ; N21, N22, N28, N29 et
     N32 portaient sur des états supprimés ; N33 à N37 étaient équivalentes.
9. **Recette visuelle** (thème clair, base de démonstration, captures dans `kesh-gate-logs/`, jointes au Dev Agent
   Record et au prompt de la revue de code) : sélecteur d'articles montrant « prix au <date> » ; ligne de facture
   reprise au prix de la date. Les captures **du manuel** ne se font pas à la main (D11 de l'Epic 77) : `facture-nouvelle.png`
   reste sous `% TODO capture` dans `facturation.tex` tant que la 77-1b ne l'a pas produite ; aucune capture du manuel
   n'est ajoutée ici.
10. **Manuel FR**, dans le chapitre réécrit `docs/manual/fr/chapitres/utilisateur/facturation.tex`, au style du guide de
    rédaction (`docs/manual/guide-de-redaction.md`) : **une `\subsection` neuve**, *Le prix d'un article à la date de la
    facture*, placée après *Le prix et le taux de TVA d'une ligne*, avec `\keshconcept`, `\keshmiseenoeuvre`,
    `\keshregles` dans cet ordre et sans `\subsubsection` ni `\paragraph` ; ses règles portent
    **seulement** `% report epic 70` (comme celles de la 75-2, `facturation.tex` l. 91-107, qui n'ont pas de `% R###`) ;
    aucun script ni test ne lit ce marqueur (grep vide) : il ne sert que de repère. La sous-section porte
    `\label{sec:prix-date-facture}` (sur la ligne qui suit `\subsection`, comme `sec:prix-taux-ligne`), pour que
    `langage-clair.py mesure --label` la mesure seule. **Forme** (D17 de l'Epic 77) : phrases de
    **25 mots au plus**, étapes de 20 ; **aucune mention de version, de numéro d'issue ni de décision** dans le corps.
    **Règles visibles à écrire** (règle du Project Lead du 2026-12-01), chacune écrite au manuel :
    - le prix repris à la **date de la facture** au choix de l'article ; l'étiquette « prix au <date> » du
      sélecteur ; une date vide ou incomplète donne le prix du jour (Zurich) ; avant le premier prix d'un article, le
      premier prix ;
    - changer ensuite la date ne change aucun prix ; pour recalculer une ligne à une autre date, retirez-la et reprenez
      l'article au catalogue ;
    - les lignes déjà enregistrées d'un brouillon rouvert gardent leur prix ; une facture émise, comme un brouillon,
      garde ses prix ;
    - un article archivé n'est pas proposé par le sélecteur (règle existante, écrite ici parce que la sous-section décrit le
      sélecteur) ;
    - **un rappel reprend les lignes de la facture d'origine telles qu'elles sont enregistrées ; un changement de prix de
      l'article ensuite n'y change rien** (décision de Guy du 2026-12-10 ; vrai au code, voir *Le code actuel*, « Rappel »). La
      formule est « **telles qu'enregistrées** », non « telles qu'émises » : une facture validée se dévalide, se modifie et se
      revalide (`facturation.tex` l. 16, 242 ; R216), et le rappel reprend alors les lignes modifiées. La règle s'écrit dans
      la sous-section neuve **et** dans `sec:rappel-reclame` (*Ce que réclame un rappel*, l. 970 : une puce ou un
      `\S\ref{sec:prix-date-facture}`), puisque R341 y dit « sur les données du moment » et que le lecteur d'un rappel ne
      lit pas la sous-section neuve.
    **Texte périmé** : la règle R047 (« La copie a lieu une fois~: la ligne ne reste pas liée à l'article ») reste vraie
    et n'est pas touchée. Une phrase de *Créer une facture* ou de *Les lignes de facture* qui dit « Depuis catalogue »
    sans la date est relue (PDF aplati compris : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`). Captures : AC-9. PDF non
    commités. **Seul le manuel FR** (DP9).
11. **Gates** : frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`), Rust (`cargo test -p
    kesh-i18n`, gate complet au push), **E2E complet** en local avant tout push de code et au dernier commit de code.
    Gardes du socle à relire au développement : `tableaux-inventory` (`InvoiceForm.svelte: 1`, Epic 100, si l'epic est
    entré), `gabarit-inventory`, `local-date-guard`.

## Tâches / sous-tâches

- [x] **T0 — reprise.** La 70-1a, la 70-1c et la 70-1b-1 sont fusionnées dans `epic/70-factures-recurrentes` (tête
      `075201d27`) ; `main` v0.26.0, la 75-2 et la 77-1a y sont. **Base de départ** : la branche de l'epic telle qu'elle
      est. **Étape 0** : relire chaque ligne citée de *Le code actuel* (dont la citation du rappel) ; `git diff --name-only
      origin/main origin/epic/100-socle-interface-suite` et les autres epics ouverts sur `InvoiceForm.svelte`,
      `ProductPicker.svelte`, `facturation.tex`. **Partage avec la 70-1b-1 (close)** : `getProduct(id, priceDate?)`,
      `ProductResponse.priceDate` et leurs tests existent ; la fiche n'ajoute que `priceDate` à la liste.
- [x] T1 — test rouge (AC-7).
- [x] T2 — client API de la liste, mocks, remontée de l'aide de test (AC-1).
- [x] T3 — sélecteur et formulaire de facture (AC-2, AC-3).
- [x] T4 — texte et catalogues (AC-6).
- [x] T5 — helpers E2E, E2E (AC-4, AC-5) ; mutations (AC-8).
- [x] T6 — recette visuelle (AC-9) ; manuel (AC-10) ; notes de version. **Contrôle de forme avant la revue**, sur
      `docs/manual/fr/chapitres/utilisateur/facturation.tex` **privé de ses commentaires** (le contrôle des motifs interdits, dont `\b[Ee]pic\b`, se fait sans eux ) **et** sur le PDF aplati : `python3 -I
      scripts/langage-clair.py mesure … --label sec:prix-date-facture --detail` (mesure de la **sous-section neuve seule**,
      comme `sec:prix-taux-ligne` : phrases au-dessus de 25 mots, étapes au-dessus de 20 ; `exit=0`), `… glossaire …` et
      `… structure …` ; **l'extraction de la section est non vide** : le contrôle affiche un **nombre de phrases lues**
      non nul, et **une sonde positive** (une phrase de 26 mots ajoutée un instant à la sous-section doit passer le
      contrôle à `exit=1`) prouve qu'il voit la section. La mesure de `--label sec:facturation` (tout le chapitre) sort
      déjà en 1 à la base (8 phrases au-dessus de 25 mots) : elle ne sert qu'à contrôler que le chapitre n'en gagne
      **aucune de plus**. Motifs interdits sur le
      texte neuf ou retouché **et** le PDF aplati :
      `grep -nE '#[0-9]{3,}|\b[Vv]ersion|DP[0-9]|[Dd]écision|\bv?[0-9]+\.[0-9]+(\.[0-9]+)?\b|\bD[0-9]+\b|\b[Ee]pic\b|\b[Ss]tory\b'`
      vide (`\b` écarte « conversion » ; le motif des nombres pointés attrape « v0.24.0 » et « 0.24 », mais aussi un
      montant d'exemple « 1100.00 » : les résultats se lisent un à un). Les PDF ne sont pas commités.
- [~] T7 — gates (AC-11) : gate ciblé fait ; gate complet et E2E complet **laissés à l'orchestrateur** (idefix).

## Dev Notes

### Ressources

Worktree propre à la story, à côté du dépôt principal ; si une autre story se développe en même temps, des ressources
distinctes (port, bases `kesh_<clé>`) : par exemple **port 3702**, bases **`kesh_702`** et **`kesh_e2e_702`**. Montage
Playwright : `docs/testing.md` § *Prérequis Playwright local* (`KESH_COOKIE_SECURE=false`, `KESH_TEST_MODE=true` des
deux côtés, `LANG=fr_CH.UTF-8` installée). Voies de verrou : `docs/agents-orchestration.md` § 5.1.

### Hors périmètre

- La fiche de l'article (type, section Prix, droits, concurrence) : 70-1b-1, close.
- **Le bouton « Prix du catalogue à cette date »**, sa lecture bloquante, le gel, `_productId` et `_pickedPrice` : 70-1b-3.
- Le contrat récurrent et la date de **période** (Epic 80 : la période facturée, non la date de la facture, y fixe
  le prix) ; le prix propre au contrat (D7).
- Le lien persistant d'une ligne de facture à son article (colonne `invoice_lines.product_id`) : à étudier avec l'Epic 80
  (DP11).
- Le champ de date suisse (`DateInput`, Epic 100 / #1897), les gabarits de formulaire (98-5) et les tableaux (98-4).
- Les manuels DE, IT, EN (DP9).

### References

- [Source: _bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md] (F1 à F8)
- [Source: _bmad-output/implementation-artifacts/70-1b-1-fiche-article-prix-dates.md] (client API, `product-prices.ts`)
- [Source: _bmad-output/implementation-artifacts/70-1b-3-bouton-prix-catalogue.md] (le bouton, sorti de cette fiche)
- [Source: frontend/src/lib/components/invoices/ProductPicker.svelte]
- [Source: frontend/src/lib/components/invoices/InvoiceForm.svelte#onProductSelect]
- [Source: crates/kesh-api/src/routes/invoice_pdf_service.rs#lignes_pdf] (le rappel reprend les lignes enregistrées)
- [Source: docs/manual/fr/chapitres/utilisateur/facturation.tex#Le prix et le taux de TVA d'une ligne]
- [Source: docs/manual/guide-de-redaction.md]

## Questions au Project Lead

- **Q8 — levée le 2026-12-10.** Elle portait sur l'ordre avec l'Epic 77. La 77-0 et la 77-1a sont dans `main` ; AC-10
  s'écrit dans ce chapitre, captures du manuel comprises (D11 : jamais à la main).
- **Q9 — sans objet depuis DP17 (2026-12-03).**
- **Q10-13 — un choix de produit que la fiche a tranché seule, à confirmer (ouverte, sans bloquer le travail).** Les douze
  autres choix de l'ancienne Q10 (Q10-1 à Q10-12) concernaient le bouton : ils sont **à la 70-1b-3**, encore ouverts. Reste ici :
  **la ligne du sélecteur garde un montant en texte** (`formatInvoiceTotal`), sans le composant `Amount`, la ligne n'étant
  ni une colonne ni un total. Recommandation de l'orchestrateur : le garder.

## Décisions du Project Lead

Inscrites telles quelles depuis la fiche mère (numérotation de la fiche mère conservée) :

- **DP4 (2026-12-02)** — Une facture datée avant le premier prix reçoit ce premier prix.
- **DP6 (2026-12-02)** — **Remplacée par DP17 le 2026-12-03.** *Texte d'origine :* Changer la date d'une facture en
  brouillon ne réécrit pas ses lignes, mais un avis propose de reprendre les prix en vigueur à la nouvelle date. C'est
  la règle « propose, ne crée jamais ».
- **DP9 (2026-12-02)** — Seul le manuel FR se met à jour dans ces stories.
- **DP11 (2026-12-02)** — Option (a) : la limite de l'avis de DP6 s'écrit au manuel ; une ligne déjà enregistrée ne
  garde pas son article. L'option (c), la colonne `invoice_lines.product_id`, est à étudier avec la 70-2.
- **2026-12-03** — Découper la 70-1b ; la facture forme une story indépendante de la fiche de l'article.
- **DP17 (2026-12-03) — partie qui reste ici** : le sélecteur d'article prend le prix à la date de la facture, avec
  l'étiquette « prix au <date> » (E1) ; changer la date ne déclenche rien (E2). **Le reste de DP17 (le bouton) et DP17-bis
  (la lecture bloquante) sont à la 70-1b-3**, qui les reprend dans leur texte intégral.
- **2026-12-10 — variante A (Guy), premier recyclage.** Cette story ne livre que le choix de l'article au prix de la date
  de la facture ; le bouton « Prix du catalogue à cette date » sort dans la 70-1b-3 (Epic 70 : six stories). **Question de
  Guy du même jour, écrite au manuel par cette story** : un rappel reprend les lignes de la facture d'origine telles
  qu'elles sont enregistrées ; un changement de prix de l'article ensuite n'y change rien (AC-10 ; vérifié au code).

## Notes de version

- Une ligne de facture reprise du catalogue prend **le prix en vigueur à la date de la facture** ; le sélecteur
  d'articles le dit (« prix au <date> »).
- Changer la date d'un brouillon ne modifie aucun prix ; pour recalculer une ligne, retirez-la et reprenez l'article au
  catalogue.
- Les factures émises et les brouillons gardent leurs prix ; un rappel reprend les lignes de la facture telles qu'elles sont
  enregistrées.

## Change Log

- 2026-12-10 — revue de code P1 (Opus) 0/0/1/5 ; remédiée (#2047 ouverte pour l'accessibilité des lignes). M1 : issue #2047 citée au commentaire de la spec E2E (exclusion du tableau des lignes et `withTags`) et au Dev Agent Record ; défaut non corrigé (hors périmètre). L1 : ligne de `sprint-status.yaml` nettoyée. L2 : Change Log remis en ordre. L3 : écart de N6 déclaré au Dev Agent Record. L4 : `createFiscalYearViaApi` garde son comportement d'origine, la tolérance devient l'option `{ tolerateExisting: true }`, passée par la seule spec de la story. L5 : dépendance de l'`$effect` du sélecteur à `priceDate` écrite en commentaire (aucun changement de code exécutable, donc pas de test).
- 2026-12-10 — développement (Opus 5.5) : E1, E2 et E3 livrés (sélecteur au prix de la date de la facture, étiquette « prix au <date> », aucune relecture au changement de date, règle du rappel au manuel). Écarts à la fiche déclarés au Dev Agent Record (axe du formulaire borné hors tableau des lignes, sélecteurs E2E sans libellé traduit). Statut `review`.
- 2026-12-10 — validation v2-P3, passe ciblée (Haiku, commit `1a9e168fc` seul) : 0/0/0/4, LOW de texte corrigés par l'orchestrateur (accord de « sa règle datée », reste « `% report epic 70` » retiré de T6, bras `Reminder` cité l. 489-500, redite de la 70-1b-3), vérifiés par `grep`, sans passe de plus. **Boucle de validation close** : v2-P1 Opus 0/0/2/14, v2-P2 Sonnet 0/0/0/8, v2-P3 ciblée Haiku 0/0/0/4. Statut `ready-for-dev`.
- **2026-12-10 — validation v2-P2 (Sonnet) 0/0/0/8 ; LOW corrigés en un lot, passe ciblée à suivre.** Rapport : `kesh-gate-logs/e70/70-1b-2/validation-v2-P2.md`. Prémisses relues au code. L1 : AC-4 écrit « 1’000.00 » (fiche validée, cellule) et `1000.00` (champ). L2 : T6 contrôle les motifs interdits sur le `.tex` sans commentaires. L3 : `lignes_pdf` l. 103-117, `match` l. 487-501. L4 : `product-dated-prices.spec.ts` non reprise. L5 : B posé pour tenir A seulement (aligné dans la 70-1b-3). L6 : entrée par `div.font-medium`, étiquette par ligne, `data-testid`. L7 : (b) et (c) témoins. L8 : ligne de `sprint-status.yaml` raccourcie.
- **2026-12-10 — validation v2-P1 (Opus) 0/0/2/14 ; remédiée.** Rapport : `kesh-gate-logs/e70/70-1b-2/validation-v2-P1.md`. Prémisses relues au code. M1 : AC-1 nomme `pickFirstProduct` (`InvoiceForm.test.ts` l. 629, première entrée) et lui donne un paramètre facultatif de nom pour choisir A parmi A et B ; `choisir` (contact) retiré. M2 : `\label{sec:prix-date-facture}` posé à AC-10, T6 mesure cette étiquette (la mesure du chapitre sort déjà en 1 à la base : 8 phrases). L1 et L2 : `archiveProductViaApi`, la règle datée de `getProduct` et B sortis vers la 70-1b-3. L3 : `% report epic 70` seul, sans `% Rnnn` ; dit qu'aucun script ne le lit (grep vide). L4 et L5 : « telles qu'enregistrées » (dévalidation relue : `facturation.tex` l. 16, 242), aussi dans `sec:rappel-reclame`. L6 : l. 401-412 et 102. L7 à L10, L12 à L14 : textes d'AC corrigés (N52 pour L8, une puce « article archivé » pour L13). L11 : Q10-13 partout.

> **Variante A appliquée le 2026-12-10** (décision de Guy ; voir la dernière entrée). Le signal de recyclage déclaré
> plus haut dans l'historique (variantes A et B proposées) est tranché : A. Les entrées ci-dessous sont des relevés
> datés d'une fiche qui portait encore le bouton ; ils ne se réécrivent pas.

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
- 2026-12-10 — décision de Guy : variante A ; bouton sorti en 70-1b-3 ; phrase du rappel ajoutée ; boucle de validation neuve à P1.
  - **retiré de la fiche** (et reporté dans `70-1b-3-bouton-prix-catalogue.md`) : le bouton, E2 (éligibilité, lecture,
    tout ou rien, message), `saisieGelee` et DP17-bis, `_productId` et `_pickedPrice` (`invoice-lines.ts` sort des modules
    touchés), six des sept clés (il reste `invoice-product-price-date`), AC-3 (devenu : changer la date ne change aucun
    prix), les mutations N7 à N51, les captures du bouton, la charge des lectures, douze des treize choix de Q10, les
    règles du bouton au manuel, la nuance de R047 (devenue sans objet : elle reste vraie) ;
  - **gardé** : E1 (sélecteur et étiquette), client API de la liste (AC-1, AC-2), E2E de la facture émise et du parcours de
    janvier (réduits : sans bouton, avec le geste « retirer et reprendre » en témoin), helpers E2E, manuel (sous-section
    des prix datés), Q10-13 (`Amount`), N1 à N6 ;
  - **ajouté** : E3 et la règle du rappel. Question de Guy : un rappel reprend les lignes de la facture d'origine telles
    qu'elles ont été émises. **Vérifié au code** : `InvoiceLine.unit_price` est une colonne de `invoice_lines`
    (`crates/kesh-db/migrations/20260416000001_invoices.sql` l. 47 ; `crates/kesh-db/src/entities/invoice.rs` l. 84, sans
    `product_id`) ; `build_qrbill_inputs` (`crates/kesh-api/src/routes/invoice_pdf_service.rs` l. 401-412) sert la facture et le
    rappel (`document: PdfDocument`) avec les mêmes `lines: &[InvoiceLine]` par `lignes_pdf` (l. 102-116 et 517) ; le rappel
    n'ajoute que `reminder` (l. 487-496, 560). Phrase ajoutée à AC-10 avec un marqueur `% Rnnn` à créer ;
  - **modules** : trois, comme avant (`invoice-lines.ts` en moins) ; l'Epic 70 passe à **six** stories, la borne.
  Statut `drafted`, en attente de la validation P1 de la boucle neuve (modèle différent de celui de la rédaction : Opus d'abord).

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (développement, 2026-12-10).

### Debug Log References

Journaux dans `kesh-gate-logs/e70/70-1b-2/` : `mutations.log` (N1 à N6, N52), `unit-full2.log` (Vitest complet), `e2e-story.log` et `e2e-spec.log` (E2E), `nextest-cible.log`, `make-user.log`, `captures/` (recette visuelle).

### Completion Notes List

- **Étape 0 (T0)** : base `075201d27` contenue dans `HEAD` (`git merge-base --is-ancestor`). Les lignes citées de *Le code actuel* relues : `ProductPicker.svelte` (125 lignes, `listProducts` sans date, `pick` rend le `ProductResponse`), `InvoiceForm.svelte` (`date` l. 198, `ProductPicker` rendu sans date), `products.api.ts` / `products.types.ts` (`getProduct(id, priceDate?)` présent, `ListProductsQuery` sans `priceDate`), `i18n-keys.test.ts` (`sitesTotal` 4359), clé `invoice-product-price-date` libre. `lignes_pdf` et la colonne `invoice_lines.unit_price` : citation du rappel non rejouée (aucun code touché côté serveur).
- **Test rouge (AC-7)** : commit `2e2220db1`, `npx vitest run` sur `InvoiceForm.test.ts` et `products.api.test.ts` : **5 échecs** (AC-2 (a), (b), (d) ; AC-3 (c) ; AC-1 « présent »), 131 verts. AC-2 (c) et (e), AC-3 (a) et (b) étaient verts avant le correctif : ils ne se prouvent que par leurs mutations (N3, N5, N6), jouées plus bas.
- **Code** : `ListProductsQuery.priceDate` et `buildQueryString` (`products.types.ts`, `products.api.ts`) ; `ProductPicker.svelte` reçoit `priceDate`, ne l'envoie que s'il passe `estDateStockable`, affiche `data-testid="product-picker-price-date"` lue de la `priceDate` de **la réponse** (`i18nMsg('invoice-product-price-date', …)`, date par `formatSwissDate`), absente : pas d'étiquette ; `InvoiceForm.svelte` passe `priceDate={date}` (aucun gestionnaire ni `$effect` sur `date` dans le formulaire ; l'effet du sélecteur ne lit `priceDate` que sélecteur ouvert). Clé `invoice-product-price-date` dans les quatre `messages.ftl` ; `sitesTotal` 4359 -> **4360** lu à la garde (`sitesNonResolus` 31 et `sitesGabarit` 13 inchangés, garde verte).
- **Aide de test** : `pickFirstProduct` remontée au niveau du fichier, paramètre facultatif `name` ; les tests de la 16-2b restent verts (129 tests du fichier verts).
- **Mutations (AC-8)**, `npm run build` après chaque mutation et après chaque restauration (fichier restauré par `git checkout -- f` puis `touch f`, `git diff --stat -- frontend/src` vide contrôlé) ; `mutations.log` : N1 : 4 échecs (AC-2 (a), (b), (d), AC-3 (c)) ; N2 : 5 ; N3 : 2 (AC-2 (c), (d)) ; N4 : 1 (AC-2 (d)) ; N5 : 1 (AC-2 (e)) ; N52 : 1 (`products.api.test.ts`, cas « présent ») ; N6 (`$effect` sur `priceDate` dans le sélecteur) : 3 (dont AC-3 (a)). **Écart à AC-8** : N6 est jouée dans le sélecteur et non dans le formulaire ; la revue P1 a rejoué la variante côté formulaire (`$effect` sur `date` appelant `listProducts`) : 3 rouges, dont AC-3 (a) et (b). Toutes mortes par le test que la fiche nomme. Pendant la campagne j'ai lancé un `git stash` puis `git stash pop` (mesure du chapitre sans ma modification) : les mutations N4 à N6 tournaient alors ; chacune a bien été constatée rouge, et l'arbre est revenu propre.
- **E2E** : `invoice-dated-prices.spec.ts` (2 tests, AC-4 et AC-5), helpers `createProductViaApi`, `addPriceViaApi`, `createFiscalYearViaApi(page, year?)` (option `{ tolerateExisting: true }`, seule la spec de la story la passe : le seed `with-company` porte un exercice de 2020 à 2030 ; sans l'option, comportement d'origine pour `homepage-charts` et `exchange-rates`). Montage de la recette (`docs/testing.md`), base `kesh_e2e_701b2`, port 3731, `LANG=fr_CH.UTF-8` : `invoice-dated-prices.spec.ts` seul **2 passés** ; avec `invoices.spec.ts`, `product-dated-prices.spec.ts`, `invoice-line-reorder.spec.ts` : **32 passés** (avant la correction des gardes de sélecteurs, voir plus bas ; le fichier de la story a été rejoué seul après, 2 passés). **Écarts à la fiche** : (1) l'axe du formulaire est borné aux règles WCAG A et AA et exclut le tableau des lignes : le formulaire de facture porte, avant cette story, des champs de ligne sans étiquette accessible (règle `label`, critique) ; la règle de bonne pratique `heading-order` (ordre des titres) signale le `h3` « Lignes » (#2048), d'où `withTags`, à retirer à la fermeture de #2048 ; le sélecteur ouvert est contrôlé en entier. Défaut voisin : tracé par l'issue **#2047** (champs de ligne de facture sans nom accessible), citée au commentaire de la spec ; non corrigé ici (hors périmètre). (2) Les gardes `e2e-selecteurs-traduits` et `local-date-guard` ont obligé à écrire les boutons « supprimer la ligne » et « créer la facture » sans libellé traduit (`create-invoice-button`, dernier bouton de la rangée). (3) AC-4 : la requête de liste du témoin positif est comptée sans taper de recherche (une seule requête, `priceDate=<D+1>`), l'article y figure parce que la base du fichier ne porte que ses propres articles.
- **Recette visuelle (AC-9)** : `captures/01-selecteur-prix-au-date-facture.png`, `02-ligne-reprise-au-prix-de-la-date.png`, `03-selecteur-date-vide-prix-du-jour.png` (thème clair, base E2E de démonstration inventée « Loyer, objet A/B », « Locataire Exemple »), lues à l'écran : étiquette « prix au 19.01.2027 » sous chaque article ; ligne reprise à 1100.00 ; date vidée, « prix au » du jour du serveur. Aucune capture du manuel (D11).
- **Manuel (AC-10)** : sous-section `\subsection{Le prix d'un article à la date de la facture}` (`\label{sec:prix-date-facture}`, après le prix et le taux) et une puce renvoyant à elle dans `sec:rappel-reclame`, marqueur `% report epic 70` seul. `scripts/langage-clair.py` : `mesure --label sec:prix-date-facture --detail` : 20 phrases lues, 0 au-dessus de 25 mots, `exit=0` ; **sonde positive** (phrase de 26 mots ajoutée un instant, puis ôtée) : `exit=1`, la phrase relevée ; `glossaire` : 0 terme à éviter ; `structure` : 0 erreur (39 sous-sections) ; `mesure --label sec:facturation` : 8 phrases au-dessus de 25 mots avant comme après (959 phrases lues contre 937). Motifs interdits sur le `.tex` sans commentaires et sur le PDF aplati (`make user`, `pdftotext … | tr`) : seuls les montants d'exemple (1'000.00, 1'100.00) ressortent, lus un à un. Le PDF régénéré n'est pas commité (restauré par `git checkout`). Phrases de *Créer une facture* et *Les lignes de facture* relues : aucune ne dit « Depuis catalogue » en promettant un prix sans date.
- **Gates ciblés** : `npm run check` 0 erreur (30 avertissements d'avant, aucun sur les fichiers touchés) ; `lint-i18n-ownership` vert ; `npm run test:unit` **427 fichiers, 7530 tests verts** (avant la correction des deux gardes d'E2E : 2 rouges, corrigés) ; `npm run build` vert ; `cargo test -p kesh-i18n` 43 verts ; `cargo fmt --all -- --check` vert. `cargo clippy` non relancé (aucune ligne de Rust modifiée, seuls les `messages.ftl`). `cargo nextest run -E 'binary(textes_coherents) | binary(i18n_e2e) | binary(mcp_matrice_manuel) | package(kesh-i18n)'` : **101 verts**.
- **Non fait, laissé à l'orchestrateur** : gate complet (`scripts/gate-ci.sh`), E2E complet, `tableaux-inventory` (hors `epic/70`, Epic 100).

### File List

- `frontend/src/lib/components/invoices/ProductPicker.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.test.ts`
- `frontend/src/lib/features/products/products.api.ts`
- `frontend/src/lib/features/products/products.types.ts`
- `frontend/src/lib/features/products/products.api.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/invoice-dated-prices.spec.ts` (neuf)
- `frontend/tests/e2e/helpers/api-fixtures.ts`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `_bmad-output/implementation-artifacts/70-1b-2-facture-prix-dates.md`, `sprint-status.yaml`
- 2026-12-10 — revue de code P2, passe ciblée (Haiku, commit `e2f8872f8`) : 0/0/1/3. M1 (le commentaire de la spec disait #2047 traçant l'ordre des titres) corrigé par l'orchestrateur : #2047 ne trace que les étiquettes ; `withTags` borne l'analyse aux règles WCAG A et AA, sans prétendre un défaut tracé. L1 à L3 notés (ordre du Change Log, précision d'un commentaire, appelants par défaut non rejoués, sans défaut à la lecture). Passe ciblée à suivre.
- 2026-12-10 — revue de code P3, passe ciblée (Sonnet) 0/0/1/1 ; remédiée sur preuve (axe sans withtags joué) : l'analyse du formulaire sans `withTags` rend 1 violation, `heading-order` (best-practice, 1 nœud, `h3` « Lignes »), seule règle écartée ; `withTags` conservé, commentaire de la spec corrigé, « onze specs » retiré ; défaut tracé par l'issue #2048 (ouverte par l'orchestrateur).
- 2026-12-10 — revue de code P4, passe ciblée (Haiku, commits `359bd6be6` et `b1fa472d1`) : 0/0/1/3. M1 (Dev Agent Record : « règles WCAG A et AA retenues par le projet », que le PRD ne dit pas) et L1, L3 corrigés par l'orchestrateur (phrase rattachée à #2048 ; « dans le formulaire » ; chemin du journal hors dépôt retiré de la spec). L2 : la phrase du Dev Agent Record citée par l'entrée P2 a été réécrite par les remédiations de P3 et P4 ; cette entrée-ci en tient lieu d'annotation datée. Passe ciblée à suivre.
- 2026-12-10 — revue de code P5, passe ciblée (Sonnet, commit `79af8aaa9`) : 0/0/0/1, LOW de texte corrigé et vérifié par grep, sans passe de plus. **Boucle de revue close** : P1 Opus 0/0/1/5 ; P2 ciblée Haiku 0/0/1/3 ; P3 ciblée Sonnet 0/0/1/1 ; P4 ciblée Haiku 0/0/1/3 ; P5 ciblée Sonnet 0/0/0/1. Issues ouvertes : #2047, #2048. Gate complet et E2E complet lancés sur idefix.
- 2026-12-10 — **story close** : gate complet vert sur idefix (gate-ci 7648 passés, 0 échoué ; E2E 693 passés, 23 ignorés, 7 échecs, tous de la KF-029 #97 au tableau de `docs/testing.md`), tête `380bfc3c7`.
