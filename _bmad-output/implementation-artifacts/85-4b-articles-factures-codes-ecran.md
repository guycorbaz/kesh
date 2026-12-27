# Story 85-4b : Articles, factures client et contacts — l'écran

Status: done

Epic 85 « Les documents codés » (TVA-5, story 5.2 de la conception, côté écran). Aucune migration, aucune règle neuve
côté serveur : l'écran montre et envoie ce que 85-4a et 85-3 servent.

## Story

En tant que **comptable**,
je veux **choisir et voir le code TVA de chaque article et de chaque ligne de facture, avec ce qui l'a proposé, et
lire au pied de la facture le net, la TVA par taux et le brut**,
afin que **je sache, avant de valider, ce que la facture déclarera, et que je corrige un code au lieu de le subir**.

## Contexte

- Serveur : 85-4a (champs `vatCodeId`, `vatCodeSource`, `priceType`, `productId` transitoire sur la ligne envoyée,
  `warnings`, `GET /vat-codes/proposal?context=sale_document&productId=` — **`productId` n'est admis qu'avec
  `context=sale_document`** (sinon `400 VALIDATION_ERROR`), contexte où `accountId` devient facultatif (absent : compte
  de produit des réglages) et où le filtre de genre d'un document de vente s'applique (85-4a AC-4, C-4a-19) —,
  l'avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED` (C-4a-17), refus et avertissements de son AC-4 à AC-7 et AC-12,
  `vatNumber` du contact, `supplyCountry`, `customerVatNumber`, `defaultProductPriceType`) ; 85-3 (`footer` en lecture :
  `net`, `vatByRate[{rate, net, vat, gross}]`, `gross`, `rounding`, `total`, `vatRounding`, sur `GET /invoices/{id}`
  seulement — **ni `warnings` ni `vatCodeSource` ne sont rendus par un `GET`**, 85-4a AC-4 et AC-6).
- Composant unique du sélecteur de code (Epic 81, 81-1d) : `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`
  (employé par `accounts/AccountVatDefaultField.svelte`, `journal-entries/VatAssistant.svelte`,
  `provider/VatProposalLine.svelte`, `vat-recoding/VatRecodingEntry.svelte`). **Relevé au code, et la fiche d'origine
  l'avait faux (« réutilisé tel quel »)** : (a) il ne **filtre** pas par genre, il **groupe** — `kind` et
  `GENRES_PAR_TYPE_DE_COMPTE` (`vat-code-select.ts:25`) choisissent les groupes « principaux », les autres codes valides
  restent offerts sous « Autres codes… » (`optionsDuSelecteur`, l. 121-168) : avec `accountType = 'Revenue'` il offre
  encore un code d'achat, un code d'une autre juridiction et le code de diminution (genre `sale`, chiffre 235), que le
  serveur refuse (`VAT_SALE_CODE_EXPECTED`, 85-4a AC-1) ; (b) `ProvenanceDuCode = 'account' | 'equivalence' | null`
  (`vat-code-select.ts:270`) : aucune provenance « article » ; (c) `proposeVatCode(accountId, date)`
  (`vat-codes.api.ts:39`) ne porte pas `productId` ; `VatCodeProposal.source` (`vat-codes.types.ts`) non plus.
  Quatre **extensions** minces et rétrocompatibles du composant, de son client et de `VatEntry`, décrites à l'AC-2.
- Prédicat d'affichage du champ de code : `showVatCodeField` (`vat-codes/vat-code-visibility.ts:36`), employé par
  `JournalEntryForm.svelte:451` et l'écran des comptes (81-5b) ; état de l'inscription par `registrationOfStatus` et
  `getVatStatus(date)` (`vat-settings.api.ts:34`) ; chargeur daté des codes `CodesALaDate`
  (`vat-codes/vat-codes-at-date.svelte.ts`) ; les deux sont déjà tenus ensemble par `VatEntry`
  (`journal-entries/vat-entry.svelte.ts:22-70`).
- Écrans : `frontend/src/routes/(app)/products/+page.svelte` (articles ; `createProduct` l. 512, `updateProduct`
  l. 509, `PUT` en remplacement complet), `frontend/src/lib/components/invoices/InvoiceForm.svelte` (formulaire :
  `onProductSelect` l. 570 recopie nom, prix, **taux** et compte de l'article ; compte de produit effectif d'une
  ligne par `effectiveRevenueAccountId` l. 339 (le sien, sinon le défaut des réglages — le repli de la validation) ; pied aujourd'hui = « Total HT »
  seul, l. 1382 ; `LINE_TABLE_COLUMNS = 7` l. 662 ; contrôle du taux contre la liste datée dans `validateClient`,
  l. 755-767 ; après l'enregistrement, `goto('/invoices/{id}')`, l. 932 — les réponses d'écriture ne sont donc plus
  lues), `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (fiche : colonnes l. 1625-1650, `COLONNES_LIGNES` ;
  **pied existant** l. 1673-1722 : « Sous-total HT », « TVA x% » par `vatBreakdown`, « Arrondi », « Total TTC » ;
  `confirmValidate` l. 600 relit la facture après la validation), `frontend/src/routes/(app)/contacts/+page.svelte`
  (`ideNumber` l. 457, 578 ; `updateContact` l. 595, remplacement complet),
  `frontend/src/routes/(app)/settings/invoicing/+page.svelte`. **Formulaires d'article et de contact aujourd'hui en
  fenêtre** : `Dialog.Root bind:open={formOpen}` à `products/+page.svelte:755` (`max-w-lg`, nom, description, prix,
  taux, compte, …) et à `contacts/+page.svelte:904-908` (`max-h-[90vh]`, de nombreux champs) — la règle d'interface du
  2026-12-10 les change (AC-19). Formateurs de taux : `formatVatRate` (`features/products/product-helpers.ts:43`,
  « 8.10% » dans toutes les langues, employé par la seule page des articles, **retiré par AC-18**) et `tauxCourt`
  (`vat-codes/vat-code-select.ts`, nombre seul ; **dans la release des Epics 81 à 83 il passe par
  `formatSwissRate(rate, locale)` de `shared/utils/amount-format.ts`**, que la branche reprend avant le développement,
  C-0-1) — l'écriture des taux se fixe à AC-18. Helpers : `features/invoices/invoice-lines.ts`
  (`LigneFormulaire`, `ligneDepuisReponse`, `ligneAEnvoyer`), `invoice-helpers.ts` (`computeLineTotal`, `formatInvoiceTotal`),
  `features/products/`, `features/contacts/`. `big.js` est déjà une dépendance (`package.json`).
- Recoupements, **lus aux branches du mainteneur** (`git show origin/epic/70-factures-recurrentes:…`) : l'Epic 70,
  fiche `70-1b-2-facture-prix-dates.md` (E2), ajoute à `LigneFormulaire` les champs d'écran **`_productId?: number`** et
  `_pickedPrice?: string`, « jamais envoyés au serveur », et prescrit un test (m) : `ligneAEnvoyer` d'une ligne qui les
  porte rend un objet **strictement égal** à celui d'une ligne sans eux ; sa fiche `70-1b-1` écrit des clés
  `product-type-…` dans `products/+page.svelte`. Epic 101 (101-4, #1990) efface les messages des dialogues de
  `invoices/[id]/+page.svelte`. Le second arrivé résout et garde les deux intentions (AC-14).
- Fiches sœurs qui comptent sur celle-ci : **85-5** (AC-11) attend un **composant d'affichage du libellé d'un code**
  (lecture seule) et un **mécanisme d'avertissements de l'écran** ; **85-7b** (AC-6) attend un miroir tenu par table de
  vecteurs « comme 85-4b » ; **85-8** (AC-3) relit la constante *TTC non servi*. Leurs noms sont fixés ici (AC-10, AC-8,
  AC-7, AC-12).

## Acceptance Criteria

### Le sélecteur de code, la proposition, le champ visible

1. **AC-1** — **Codes offerts** (une seule fonction, `codesDeVente(codes)`, dans `features/vat-codes/vat-code-select.ts`,
   testée) : les codes de genre `sale` ou `outside`, de juridiction `CH` (jugée par `juridictionDe`, aujourd'hui **privée** à `vat-code-select.ts:72` — à exporter, non à recopier —, qui lit
   une juridiction absente comme la Suisse ; la constante
   `ASSISTANT_JURISDICTION` de `journal-entries/vat-assistant.ts:42` : **la réutiliser ou la déplacer vers
   `features/vat-codes` en la renommant, n'écrire aucun littéral `'CH'` de plus** — il en existe déjà plusieurs :
   `SUISSE` de `vat-code-select.ts:19` et de `journal-entries/vat-lines.ts:387`, `"CH"` de `VatProposalLine.svelte:118`),
   **hors diminution** — un code dont
   `formBox === CHIFFRE_DIMINUTIONS` (constante nommée, 235, qui miroite `kesh-core vat_form.rs:74`, citée à son
   origine ; aucun nom de code en dur). **`codesDeVente` ne filtre ni l'activité ni la méthode** : le sélecteur le fait
   déjà (`offerts` d'`optionsDuSelecteur`, `vat-code-select.ts:126-133`), et la valeur gardée (`stored`, `value`) n'est
   retrouvée que si elle **figure dans la liste reçue** (`codes.find`, l. 150-153) — un code inactif retiré par
   `codesDeVente` s'afficherait « #id » (`texteDeValeur`, l. 293). Cette liste est la **seule** que passent à
   `VatCodeSelect` le champ de l'article et la colonne de la ligne ; `jurisdiction`, `accountType = 'Revenue'` et `method`
   du sélecteur restent posés comme ceux de l'écran d'écriture (81-5a). Un code **déjà porté** puis désactivé reste
   affiché et marqué par la valeur gardée du sélecteur (`stored`), jamais offert. *Tests : un code d'achat, un code de
   diminution et un code d'une autre juridiction ne figurent pas dans `codesDeVente` ; un code de vente inactif y
   figure, n'est offert dans aucun groupe (« Autres codes… » compris) et, porté par la ligne (`stored`), s'affiche par
   son libellé marqué, jamais « #id » ; mutations : ne pas filtrer le genre → rouge ; filtrer l'activité dans
   `codesDeVente` → le test du code porté inactif rougit.*
2. **AC-2** — **Quatre extensions rétrocompatibles** (aucun appelant existant ne change, leurs tests restent verts) :
   (a) `ProvenanceDuCode` gagne `'article'` et `texteDeValeur` le texte « Selon l'article : { $label } »
   (`vat-codes-select-by-article`) à côté de « Selon compte : … » et « Selon compte, équivalent pour la méthode : … »
   existants ; (b) `VatCodeProposal.source` gagne `'article'` ; (c) `proposeVatCode(accountId, date, contexte?)` — `contexte` absent :
   requête actuelle inchangée (`accountId` requis, nombre) ; `contexte` est un **contexte de document discriminé**
   par sa clé `context`, pendant écran de `GenreDeDocument` / `ContexteDeProposition` de 85-4a (C-4a-19) et de la valeur
   de la route : `type ContexteDeDocument = { context: 'sale_document'; productId?: number }` — **cette story ne déclare
   que la variante de vente**, comme 85-4a ne pose que `Vente` ; 85-7b y ajoute `| { context: 'purchase_document' }`
   (85-7b AC-4 : `accountId` requis, jamais `productId` ; renvoi par l'AC et non par numéro de ligne, qui dérive), **dans le même paramètre**, sans second
   paramètre ni changement de signature (C-4b-15). `context: 'sale_document'` : la requête porte `context=sale_document`,
   `accountId` **seulement s'il n'est pas `null`** (`accountId: number | null`, `null` admis avec un contexte de vente
   seulement ; absent : le serveur prend le compte des réglages, 85-4a AC-4) et `productId` seulement s'il est posé —
   jamais `productId` sans `context` (refusé en `400`) ; la valeur de `context` envoyée est celle du contexte, jamais
   une constante écrite à part (la variante d'achat la reprend sans toucher la construction de l'URL) ;
   (d) `VatEntry.propose` (`journal-entries/vat-entry.svelte.ts:86`) accepte le même contexte et une clé de ligne
   `number | string` (le formulaire de facture identifie ses lignes par `_uiKey`, chaîne), séquence et péremption
   inchangées pour l'écran d'écriture. Tests : `VatCodeSelect.test.ts`, `vat-code-select.test.ts`,
   `vat-codes.api.test.ts` (URL construite dans les trois cas : sans contexte, contexte de vente avec et sans `accountId` ou `productId` ; la valeur `context` lue du contexte) étendus, les cas existants intacts ; `VatEntry` n'a pas
   de test propre (`vat-entry.svelte.ts`, aucun `.test.ts` voisin) : sa séquence par clé chaîne se teste à son ajout.
3. **AC-3** — **Champ visible** : la colonne *Code* du formulaire de facture, le champ *Code TVA* de l'article et la
   colonne *Code* de la fiche suivent `showVatCodeField` (jamais pour une société non inscrite à la date de la facture
   sans code porté ; toujours si une ligne porte déjà un code). **Facture (formulaire et fiche)** : l'inscription se lit
   par `getVatStatus(date)` et `registrationOfStatus`, les codes par `CodesALaDate` à la date de la facture — **en
   instanciant ou en extrayant ce que `VatEntry` tient déjà, sans le recopier** (DRY ; l'extraction éventuelle ne change
   aucun test de l'écran d'écriture). **Le statut est exposé, passable à un composant** (C-4b-16 ; demande de 87-1b et de
   88-3b) : le formulaire de facture et la fiche tiennent chacun **une** instance de `VatEntry`, dont `status`
   (`VatStatusResponse | null`) et `statusState` (`LoadState`, `vat-entry.svelte.ts:28`, `:30`) sont **publics** et se passent
   tels quels en prop `status={vat.status}` — aucun composant n'appelle `getVatStatus` de son côté pour cette même date.
   `status.date` est la date **lue** (`{ ...r, date }`, l. 63) : pendant la lecture d'une date nouvelle, `status` garde la
   précédente, et un composant qui ne doit rien montrer d'une date périmée compare `status.date` à la date courante du champ
   (et lit `statusState` : après un échec, `status` reste celui de la date d'avant, l. 66-69).
   Date vide ou illisible : aucune lecture, `status` inchangé. **La garde est à l'appelant, non à `VatEntry`** :
   `loadStatus` lit toute chaîne qu'on lui passe (l. 55-58) ; l'écran d'écriture filtre par `lookupDateValid`
   (`JournalEntryForm.svelte:342`, fonction locale du composant, appelée l. 647, 660 et 667). Le formulaire de facture
   (`InvoiceForm.svelte`, `date` lié au champ `invoice-date` de type `date`, l. 188 et 1048 ; vide quand on l'efface, et
   **année à moitié tapée** — `0002-…`, `0020-…` — pendant la frappe) n'appelle `loadStatus` (ni `loadCodes`) que sur une
   date que le serveur accepte : la garde est **`estDateStockable`** (`shared/utils/date-filtre.ts:19`, déjà réemployée par
   `SupplierInvoiceForm.svelte:107` et `vat-rates-at-date.svelte.ts:36`, testée par `date-filtre.test.ts`), **non** le
   prédicat de forme de `lookupDateValid` (l. 343, `^\d{4}-\d{2}-\d{2}$`), qui laisserait passer `0002-03-04` (année refusée par
   le serveur, 1000 à 9999) : aucune fonction neuve, `JournalEntryForm.svelte` inchangé (DRY). Sur la fiche, le statut est lu **à la date de la facture** (`loadStatus(invoice.invoiceDate)`), une fois. **Article** (aucune date) : le patron de l'écran des comptes (81-5b) —
   `vatDefaultShown` et `registrationOf` (`features/accounts/vat-default.ts:50`, `:66` : inscription de toute période
   par `getVatSettings`, codes par `CodesALaDate` au jour de Zurich), réemployé, non recopié. Le **pied** (AC-6) et le type de prix (AC-12) ne dépendent pas de ce prédicat. Une société non
   assujettie voit donc le formulaire d'avant, plus le pied.
4. **AC-4** — **Proposition visible, avant l'enregistrement** (C-4b-4). À l'ajout d'une ligne chiffrée (depuis un
   article ou libre), au choix ou à l'effacement de son compte de produit, au changement de date de la facture, et à
   l'ouverture d'un brouillon pour ses lignes chiffrées **sans code**, l'écran appelle
   `GET /vat-codes/proposal?context=sale_document&accountId=&date=&productId=` (AC-2 (c), (d)) — `accountId` =
   `effectiveRevenueAccountId(ligne.revenueAccountId)` (`InvoiceForm.svelte:339`), **omis** s'il est `null` (le serveur
   prend alors le compte des réglages : 85-4a AC-4, le même compte effectif que la validation ; **jamais le compte de
   l'article**, que la validation ne connaît pas, C-4a-16 — `onProductSelect` l'a déjà recopié sur la ligne) ;
   `productId` = `_productId` s'il est posé. Les réponses passent par la séquence de `VatEntry` **par clé de ligne**
   (`_uiKey`) : une réponse périmée (date, compte ou article changés depuis, ligne supprimée, lignes remplacées après un
   conflit — `reset()`) est ignorée ; un choix de l'utilisateur périme la demande en vol de sa ligne (`cancel`) ;
   l'envoi attend les propositions en vol (patron `track`/`inflight` de l'écran d'écriture). **Colonne non rendue**
   (AC-3 : société non inscrite à la date, sans code porté ; lecture des codes ou de l'inscription en échec ou en vol) :
   **aucun appel** de proposition, aucun code placé, `vatCodeId` part avec la valeur de la ligne (`null` pour une ligne
   neuve) — un code invisible ne part jamais (C-4b-10) ; le serveur propose seul à l'enregistrement (85-4a AC-4), et la
   colonne, si elle apparaît ensuite (date changée), re-propose les lignes sans code. Le code rendu se place
   dans la colonne avec sa **provenance** (`article`, `account`, `equivalence`), comme l'écran d'écriture de l'Epic 81,
   **à une condition** (C-4b-11, symétrique de C-4a-17) : que le taux du code à la date de la facture (`atDate.rate`,
   `0` sans catégorie) **égale le taux de la ligne**, ou que la catégorie du code n'ait aucun taux à cette date ; sinon
   le champ reste vide et la ligne montre, sous elle, « Proposé : { $label } ({ $rate } %) — non appliqué : le taux
   de la ligne diffère » avec un bouton **« Appliquer »** qui pose le code comme **choisi** (le taux de la ligne devient
   alors celui du code, AC-5) : une proposition ne change jamais d'elle-même le montant saisi. Règles :
   un code **choisi** par l'utilisateur n'est jamais remplacé (changement de date ou de compte compris : seul le libellé
   se recalcule) ; un code **proposé** et non choisi se re-propose quand le compte, l'article ou la date changent ; un
   échec ou une absence de proposition laisse le champ vide, sans message (le serveur re-propose à l'enregistrement et
   le dit : AC-8). **Ce qui part** (C-4b-10) : le code affiché dans la colonne — proposé et placé, ou choisi — part en
   `vatCodeId` (ce que l'utilisateur voit est ce qui s'enregistre ; le serveur le contrôle comme un code saisi, 85-4a
   AC-3) ; une colonne vide part en `null`, avec `productId`, et le serveur propose selon la même règle
   (`VAT_CODE_PROPOSAL_NOT_APPLIED` s'il ne pose rien, AC-8). Limite écrite au manuel : un code proposé puis enregistré
   se relit sans provenance, comme un code choisi, et ne se re-propose plus au changement de date. **L'écran ne recopie jamais le code de l'article sur la ligne** : le rang « article » est filtré par
   le serveur (actif, valide pour la méthode, 85-4a AC-4, C-4a-9) **ou remplacé par son équivalent pour la méthode de la
   date** (85-4a C-4a-9 révisé, C-0-15 : société assujettie, code de l'article non valide pour la méthode, premier
   équivalent actif et valide) — rendu avec la source **`article`**, non `equivalence` : l'écran le place et l'affiche
   « Selon l'article : { $label } » avec le libellé **de l'équivalent** reçu, sans comparer au code de l'article ni
   chercher lui-même une équivalence, et la condition de taux de C-4b-11 vaut comme pour tout code proposé (test, AC-17) ;
   le copier le ferait passer pour un code saisi et la
   validation le refuserait. La ligne garde en mémoire d'écran **`_productId`** (le même champ que l'Epic 70, E2 de
   `70-1b-2`) ; `ligneAEnvoyer` l'envoie sous la clé **`productId`** (transitoire côté serveur), jamais `_productId`
   ni `_pickedPrice` ni `_provenance` ; une ligne relue d'un brouillon n'a pas d'article (limite écrite au manuel,
   comme 70-1b-2) et garde le code déjà enregistré.
5. **AC-5** — **Ligne chiffrée** : colonne *Code* (`VatCodeSelect`, offre d'AC-1, `idPrefix` unique par ligne) ; le
   **taux** d'une ligne codée est celui du code **à la date de la facture** (`code.atDate.rate`, liste chargée à la date ;
   un code sans catégorie, `rateCategory === null`, vaut 0), affiché **en lecture seule** et envoyé tel quel (le serveur
   le remplace de toute façon, 85-4a AC-5) ; **exception** : si la catégorie du code n'a **aucun taux** à cette date
   (`rateCategory` posée et `atDate.rate` nul), le champ de taux reste **saisissable** comme aujourd'hui et la ligne
   porte l'avertissement `VAT_RATE_MISSING_AT_DATE` à l'enregistrement. Liste des codes non chargée (échec, lecture en
   vol) : le taux d'une ligne codée reste celui de la ligne, en lecture seule, et part tel quel (le serveur le
   recalcule). Une ligne **sans code** garde le champ de taux actuel. `validateClient` (`InvoiceForm.svelte:755`) ne juge plus le taux d'une ligne codée contre la liste des taux
   (le serveur le fait, 85-4a AC-5 et AC-7) mais continue de juger celui d'une ligne sans code ; `LINE_TABLE_COLUMNS`
   passe de 7 à 8 **quand la colonne *Code* est rendue** — il devient dérivé (`$derived`) de la visibilité d'AC-3, non une
   constante — et chaque `colspan` du tableau le lit (comme `tableColCount`, `JournalEntryForm.svelte:455` ; le
   `colspan="5"` littéral de la ligne de pied, l. 1381, disparaît avec le pied actuel, AC-6) ; une
   ligne de commentaire ou de titre ne porte ni code ni type (`ligneAEnvoyer` n'en envoie aucun, 85-4a AC-3).
   **Un changement de date** de la facture qui change le taux du code d'une ligne **choisie** change son taux affiché et son
   montant (le serveur le fait de même à l'enregistrement, 85-4a AC-5) : le pied suit, sans message. `LigneFormulaire`
   gagne `vatCodeId: number | null`, `priceType`, `_productId?`, `_provenance?` (le type vient de l'article à
   `onProductSelect` — `p.priceType` —, `'net'` pour une ligne libre, celui de la réponse pour une ligne relue) ; `ligneDepuisReponse`
   et `ligneAEnvoyer` restent **les seules** conversions (49-1c) ; `InvoiceLineResponse`, `CreatePricedInvoiceLineRequest`
   gagnent `vatCodeId`, `priceType` (`'net' | 'gross'`) et, à l'envoi, `productId?`.

### Le pied

6. **AC-6** — **Pied**, un seul composant `features/invoices/DocumentFooter.svelte` (clés `invoices-footer-…`, préfixe
   du dossier : `lint-i18n-ownership`), employé par le formulaire **et par la fiche** (DRY ; 85-5 et 85-6 le
   reprendront pour l'avoir) : *Net*, une ligne *TVA x,x %* par taux **strictement positif** (net du taux et TVA —
   `par_taux` complet reste côté calcul, C-3-8 de 85-3), *Brut*, *Arrondi* (si non nul, « estimé » tant que la pièce
   n'est pas émise, comme l'écran actuel), *Total à payer*. **Sans aucun taux strictement positif et sans arrondi** (société non
   assujettie, ou facture à 0 %), le pied garde la **branche simple de la fiche d'aujourd'hui** (`+page.svelte:1710-1718`,
   « Total » seul) : Net, Brut et Total y seraient trois fois le même montant, du bruit sur chaque facture d'une société
   non assujettie (AC-15 : « rien ne change, sauf le pied » ne veut pas dire trois lignes pour un chiffre) ; le composant
   porte les deux présentations, la décision se lit sur les montants, jamais sur l'inscription. Le composant rend des
   **lignes de `<tfoot>`** et reçoit le nombre de colonnes à couvrir en prop (`colspanLibelle`, = `LINE_TABLE_COLUMNS - 1` au
   formulaire, `COLONNES_LIGNES - 1` à la fiche : les deux tableaux n'ont pas le même nombre de colonnes). **Les dix `colspan="5"` littéraux de la fiche**
   (`+page.svelte` l. 1675 à 1712, ceux du pied qui disparaît, **et** l. 1739 à 1807, ceux des lignes *Réglé*, *Reste dû*
   et suivantes, qui restent) **lisent tous `COLONNES_LIGNES - 1`** : avec la colonne *Code* (7 colonnes) un `5` laisserait
   ces lignes décalées d'une colonne ; `COLONNES_LIGNES`, comme `LINE_TABLE_COLUMNS`, est dérivé de la visibilité de
   la colonne (6 ou 7, AC-10), jamais une constante relevée à 7. Le taux de chaque ligne de TVA s'écrit par le formateur
   unique d'AC-18. **Il remplace le pied de la fiche** (`+page.svelte:1673-1722` :
   « Sous-total HT », « TVA x% », « Arrondi », « Total TTC », sa branche « Total » sans taxe, `hasRounding`,
   `roundingPreview`) : les `data-testid` existants (`invoice-detail-rounding`) et les clés `invoice-detail-*` retirées
   se traitent **dans cette story** — tests Vitest et E2E qui les lisent (`invoice-rounding-5-centimes.spec.ts`, tests
   de la page) réécrits, **aucune** clé orpheline (grep des clés retirées sur les quatre `.ftl` et le code). Sur la fiche,
   les montants sont ceux de `footer` ; **`vatBreakdown`, `totalTtc` et `roundingAmount` ne sont plus lus par l'écran**
   (ils restent au contrat de l'API, 85-3 AC-10).
7. **AC-7** — **Miroir frontal du pied** (C-4b-1), `features/invoices/document-footer.ts`, pur, en `big.js` : prend les
   lignes chiffrées (montant de ligne par `computeLineTotal`, **jamais recalculé à part** ; taux ; type de prix), la
   règle `vatRounding` et `roundTo5Centimes` (déjà lu par le formulaire, `getInvoiceSettings`) ; rend `net`,
   `vatByRate`, `brut`, `arrondi`, `total`. **Règle** : une facture **neuve** prend la constante
   `REGLE_D_ARRONDI_PIECE_NEUVE = 'per_rate'` (miroir de `VatRounding::POUR_UNE_PIECE_NEUVE`, 85-3 AC-9, citée à son
   origine) ; un brouillon relu prend `footer.vatRounding` de sa réponse (un brouillon d'avant l'epic reste `per_line`) ;
   le miroir implémente les deux règles et l'arrondi « demi vers le haut » (`Big.roundHalfUp`, déjà employé à
   `invoices/[id]/+page.svelte:832`). **Branche `gross` : non servie** — une ligne `gross` rend le refus déclaré, sans
   calcul (8.3). **Table de vecteurs commune** : le fichier de 85-3 `crates/kesh-core/tests/fixtures/pied-vecteurs.json`
   (85-3 AC-14 l'écrit, avant 85-4a et 85-4b : cette story **ne le crée pas** ; absent à l'ouverture du développement,
   elle s'arrête et le dit) est lu par un test Vitest (chemin résolu depuis `import.meta.url`, `fs.readFileSync`) qui
   compare, pour chaque vecteur `net`, `par_taux` filtré aux taux positifs, `brut`, `arrondi` et `total` (les
   répartitions `par_code` ne sont pas calculées à l'écran) ; **garde anti-silence** : au moins vingt vecteurs lus, un
   fichier vide ou absent rougit ; le refus d'une ligne `gross` se vérifie par un cas Vitest propre (la table de 85-3
   n'en prescrit pas : 85-3 AC-14), et par les vecteurs `gross` de la table **s'il y en a** ; un vecteur à arrondi figé
   (`Fige`) se compare de même, le miroir prenant alors l'arrondi donné. Pendant la saisie le pied
   suit le miroir ; **à la relecture d'une facture enregistrée il suit `footer`**, jamais le miroir (aucun troisième
   calcul).

### Avertissements, refus

8. **AC-8** — **Avertissements non bloquants** (`warnings` des réponses d'écriture, 85-4a AC-6 ; aucun `GET` ne les
   porte) : `VAT_CODE_COUNTRY_MISMATCH` (nomme la ligne, le cas `domestic_customer` ou
   `foreign_customer_with_vat_number` et le pays du client), `VAT_RATE_FROM_CODE` (taux envoyé, taux appliqué),
   `VAT_RATE_MISSING_AT_DATE`, `VAT_AMOUNT_DEVIATION`, `VAT_CODE_PROPOSAL_NOT_APPLIED` (85-4a AC-4, C-4a-17 : nomme
   la ligne, le libellé du code proposé, le taux envoyé et celui du code — `details.proposedVatCodeId`, `sent`,
   `codeRate` —, et dit que la ligne est restée sans code, à coder avant la validation), `VAT_DOCUMENT_NOT_CODED` (formulé pour l'utilisateur : « cette
   année n'est pas encore comptée par ce décompte — la facture s'écrit sans code », jamais un numéro d'epic ; raison
   `net_tax_rate`, `flat_rate` ou `received` dans une phrase de chaque — **les raisons que le serveur pose à la date de
   cette story** ; l'Epic 86 (86-4a) retire `net_tax_rate` et `flat_rate` de ce que la validation d'une facture écrit et
   l'Epic 87 (87-1a) retire `received`, sans que cette story le prévoie : la table reste indexée par raison, C-4b-17).
   **Les deux raisons que pose 86-4a**, `sale_method_differs` (avec `details.saleForm`, avoir ou solde d'une vente dont la
   forme n'est pas celle de l'année du document) et `expense_nature_account` (solde sur un compte de nature de charge),
   **ne sont pas écrites ici** : leurs phrases et leurs clés sont celles de 86-4b (AC-4 (ii), C-4b-4 de 86-4b), ajoutées à
   **cette même table** sans mécanisme neuf ; la liste complète des valeurs de `details.reason` est celle d'85-4a AC-9.
   Cette story garantit seulement que le **repli** vaut pour elles comme pour tout code inconnu (test, AC-17). Le texte vient d'**une** table
   `code → clé i18n + gabarit` (`features/invoices/invoice-warnings.ts`), un code inconnu s'affiche par son code et son
   `details` (jamais perdu), **et une raison inconnue d'un code connu** (`VAT_DOCUMENT_NOT_CODED` avec une `details.reason`
   absente de la table) **s'affiche par son jeton brut**, sans planter ni perdre `details`. **Mécanisme** (C-4b-5, le « mécanisme d'avertissements de l'écran » qu'attend 85-5) :
   `features/invoices/invoice-warnings.svelte.ts` retient les avertissements d'une écriture par **clé de pièce**
   (`retenir(cle, warnings)`, `prendre(cle)`, clé `invoice:<id>` ici ; 85-5 y retient l'avoir sous `credit-note:<id>`),
   le formulaire les retient avant `goto('/invoices/{id}')`, la fiche les
   affiche en bandeau (composant `InvoiceWarnings.svelte`) tant qu'on ne quitte pas la page, et le geste de
   **validation** les retient de sa propre réponse **avant** la relecture `getInvoice` de `confirmValidate`
   (`+page.svelte:605-610`, qui les perdrait). Un rechargement de la page les efface : ils sont une information du
   geste, non une donnée de la facture.
9. **AC-9** — **Refus** (corps d'erreur, `details` lus par l'écran, jamais le texte seul) : `VAT_CODE_REQUIRED` à la
   validation → le dialogue de validation de la fiche liste **les lignes** de `details.lines[].position` (numéro,
   description, et le libellé du code proposé quand `proposedVatCodeId` est posé) et offre **« Modifier la facture »**
   (la fiche est en lecture seule : le focus d'un champ n'y existe pas ; l'édition re-propose les codes manquants à
   l'enregistrement, 85-4a AC-4) ; **aucun** « appliquer en un clic » qui écrirait sur la fiche (C-4b-8) ; dans le
   formulaire, un refus d'**enregistrement** nommant une ligne (`details.line`, 1-based : `VAT_CODE_NOT_FOUND`,
   `VAT_SALE_CODE_EXPECTED`) place le focus sur le code de cette ligne ; refus de la validation nommant une ligne
   (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`) :
   message du serveur, ligne nommée dans le dialogue ; `PRICE_TYPE_NOT_SERVED` : message du serveur (atteignable par
   l'API seulement, jamais par l'écran) ; `CONTACT_VAT_NUMBER_INVALID` sous le champ du contact (`details.field`).

### Fiche, contact, article, réglage

10. **AC-10** — **Fiche de facture** : colonne *Code* en lecture seule par ligne (`COLONNES_LIGNES`,
    `+page.svelte:177`, passe de 6 à 7 quand elle est affichée : le `colspan` des lignes de texte le lit déjà, l. 1636), libellé par un composant
    **`VatCodeLabel.svelte`** (`features/vat-codes/`, lecture seule, qui rend `libelleOption` d'un code, « — » sans code ;
    **c'est lui** que 85-5 emploie pour la fiche de l'avoir) ; pour une facture **validée**, le **pays** (`supplyCountry`)
    et le **numéro TVA du client** (`customerVatNumber`) figés, s'ils existent, **absents sinon** (jamais « CH » par
    défaut : un pays inconnu est inconnu, 85-4a AC-12) ; le numéro s'affiche par la **même fonction** que le champ du
    contact (AC-11). Sur une facture non assujettie à la date, la colonne *Code* n'apparaît que si une ligne porte un code.
11. **AC-11** — **Contact** (client ou fournisseur : le même formulaire) : champ **Numéro TVA** à côté de l'IDE, aide
    « numéro d'un autre pays, ou numéro TVA suisse complet » ; envoyé en **remplacement complet** (`vatNumber` toujours
    présent dans `CreateContactRequest` et `UpdateContactRequest`, de type `string | null`, **non optionnel pour le
    compilateur** — sur le modèle de `defaultRevenueAccountId` de l'article (`products/products.types.ts:53`), et
    **non** sur celui d'`ideNumber`, qui est aujourd'hui facultatif (`contacts/contacts.types.ts:111`, `ideNumber?:`) ;
    l'omettre effacerait le numéro, 85-4a AC-11) ; la forme stockée `CHE…` est affichée avec séparateurs et suffixe par une fonction
    **unique** `formatVatNumber` (réutilisant `formatIdeNumber`, `features/contacts/contact-helpers.ts` ; un numéro
    étranger s'affiche tel quel) ; refus `CONTACT_VAT_NUMBER_INVALID` sous le champ. Le champ vide part en `null` (jamais `''`) ; le texte saisi part **tel quel**
    (le serveur retire espaces, points et tirets et normalise, 85-4a AC-11 : l'écran n'en recopie pas la règle). Le formulaire
    du contact s'ouvre dans un **panneau de la page** (AC-19), non plus dans une fenêtre.
12. **AC-12** — **Type de prix** (C-4b-3, registre C-0-7). Une constante unique `TYPES_DE_PRIX_SERVIS`
    (`features/products/price-type.ts`) vaut `['net']` ; **celle que la story 8.3 de l'Epic 88 retournera**
    (`['net', 'gross']`) ; `net` s'écrit *HT* et `gross` *TTC* (clés `products-price-type-net` et `products-price-type-gross` ; la seconde s'ajoute avec 8.3, non avant).
    **Interface avec 88-3b** (C-3b-9 de 88-3b : la constante est **retournée**, non retirée — une seule liste alimente les
    trois `<select>` : article, réglage, ligne) : `export const TYPES_DE_PRIX_SERVIS: readonly TypeDePrix[]` avec
    `type TypeDePrix = 'net' | 'gross'`, exportés de `features/products/price-type.ts` ; **la ligne de texte « Prix saisis hors
    taxe (HT) » porte la clé `products-price-type-net-only`** (quatre catalogues, repli Svelte), seule à disparaître quand
    88-3b ajoute `gross` ; ni ce texte ni `priceType: 'net'` n'est écrit en dur hors de la branche « un seul type »
    (`TYPES_DE_PRIX_SERVIS.length === 1`), et le test de la constante est écrit pour être **réécrit**, jamais supprimé, par 88-3b.
    **Tant que la constante
    ne compte qu'un type, aucun sélecteur n'est rendu** : la fiche et le formulaire de l'article montrent une ligne de
    texte « Prix saisis hors taxe (HT) » et envoient `priceType: 'net'` ; le sélecteur, le jour où la constante en compte
    deux, est un `<select>` de ses éléments. L'article porte aussi son **Code TVA** (`VatCodeSelect`, offre d'AC-1) :
    `vatCodeId` est **toujours présent** dans `CreateProductRequest` et `UpdateProductRequest` (`number | null`, non
    optionnel : le `PUT` remplace tout, 85-4a AC-1, sur le modèle de `defaultRevenueAccountId`, 16-2a D5). **Champ non
    rendu** (société non inscrite sans code porté, lecture des codes ou des réglages en échec ou en vol : AC-3) :
    `vatCodeId` part avec la **valeur enregistrée** de l'article (`editing.vatCodeId`, `null` à la création), jamais
    `null` par défaut — à l'inverse de l'écran des comptes, qui omet la clé (`vatDefaultFieldForUpdate`,
    `vat-default.ts:93`), ce que le remplacement complet de l'article interdit. La liste des articles montre le code
    (libellé, « — » sans code). Quand un code est posé sur l'article, le champ *Taux* de l'article passe en lecture
    et montre le taux du code **au jour de Zurich** (`atDate.rate` de la liste chargée à ce jour, `0` sans catégorie ;
    le serveur le recalcule de même, 85-4a AC-1) avec la phrase qui le dit ; **exception** (85-4a AC-1 (b)) : catégorie du
    code sans taux actif ce jour (`rateCategory` posée, `atDate.rate` nul) → le champ reste saisissable, et la garde
    de la 89-7 (`vatRateDisabled`, `vatChoiceMissing`, `products/+page.svelte:353-370` : un taux désactivé se vide,
    un taux actif est exigé) s'y applique inchangée ; elle ne s'applique pas à un champ en lecture, dont la valeur vient
    du code. Les avertissements de la réponse d'écriture de l'article (`VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`) s'affichent en notification par la table d'AC-8. Un article neuf reçoit le type par
    défaut des réglages. **Réglages de facturation** : *Type de prix des articles neufs* suit la même règle (texte seul
    tant qu'un type) ; `defaultProductPriceType` est lu et, **absent du corps, préservé** : l'écran ne l'envoie pas tant
    que le sélecteur n'existe pas ; il n'envoie pas non plus `priceDisplay`, que cette story ne lit ni n'écrit. Le formulaire
    de l'article s'ouvre dans un **panneau de la page** (AC-19), non plus dans une fenêtre.

### i18n, manuel, captures, tests

13. **AC-13** — i18n quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`) : libellés,
    sources de proposition, avertissements, refus, aides, pied ; préfixes imposés par `lint-i18n-ownership` (le nom du
    dossier : `vat-codes-…` dans `features/vat-codes`, `invoices-…` dans `features/invoices`, `products-…` dans
    `features/products`, `contacts-…` dans `features/contacts` — `contact-…` ou `product-…` y seraient refusés, la règle
    comparant le premier segment au dossier, `scripts/lint-i18n-ownership.js:156-179` ; les pages de `routes/` ne sont pas
    contrôlées ; une clé qui sert deux dossiers va dans un espace global, jamais en `KNOWN_VIOLATIONS`) ; `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté depuis la source** (le fichier est à `sitesTotal: 5173` en
    tête de branche au relevé de cette fiche, valeur périmée dès la première fusion : se recompte, ne se fusionne pas) ;
    `npm run lint-i18n-ownership` vert (au développement).
14. **AC-14** — Recoupements : à la reprise de `main` ou de l'Epic 70 (le second arrivé), `ligneAEnvoyer` garde **les deux
    intentions** — `_productId` et `_pickedPrice` ne partent jamais ; `productId` part, lui — et le test (m) de la
    70-1b-2 (égalité stricte avec une ligne sans ces champs) est **réécrit** pour dire exactement cela, jamais supprimé ;
    `products/+page.svelte` garde les clés `product-type-…` de l'Epic 70 et le champ *Code TVA* — **et le recoupement vaut
    aussi pour le conteneur** : l'Epic 70 écrit ses champs dans la fenêtre, cette story (AC-19) les met dans un panneau ; le
    second arrivé reporte les champs de l'autre dans le panneau, sans perdre aucun ; les dialogues de la
    fiche gardent l'effacement des messages de 101-4 à l'ouverture, champs de code compris.
15. **AC-15** — Manuel FR (`.tex`, jamais de PDF) : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (code d'une
    ligne, d'où il vient — article, compte, équivalence —, champ vide re-proposé, pied net / TVA par taux / brut,
    avertissements dont le faux positif d'exonération de 85-4a C-4a-13, refus `VAT_CODE_REQUIRED`, **limite : une ligne
    relue d'un brouillon n'a plus d'article**, société non assujettie : rien ne change, sauf le pied), `carnet-d-adresses.tex`
    (numéro TVA du contact ; **sous-section *Catalogue produits*, qui décrit l'article** : code TVA, taux en lecture quand un
    code est posé, type de prix *HT* seul pour l'instant, une phrase : les prix TTC viendront ; le texte dit « panneau »
    et non plus « fiche » ou « fenêtre », AC-19). ⚠️ Il n'existe **pas** de chapitre d'administration de la facturation :
    les réglages de facturation sont décrits dans `facturation.tex` (le type de prix des articles neufs s'y ajoute, près de
    *Le montant minimum d'une facture*) ; figures `docs/manual/fr/screenshots/` produites par les captures de l'E2E
    (variable `KESH_E2E_CAPTURES_DIR`, données synthétiques sans « E2E », comme `figure-tva-saisie-*`) et référencées ; **`contact-nouveau.png` et `produit-nouveau.png`**
    (référencées par `carnet-d-adresses.tex:10` et `:86`, mais **absentes** de `docs/manual/fr/screenshots/` : le manuel
    montre aujourd'hui `_placeholder`, `% TODO capture`) sont **produites**, panneau ouvert, et leur `% TODO` retiré.
16. **AC-16** — Captures (thème clair), hors dépôt sous `kesh-gate-logs/epic-tva/epic-85/e854b/` : article avec code (panneau ouvert, la liste visible) ;
    facture en saisie (proposition visible avec sa provenance, deux taux, pied) ; avertissement de pays ; refus
    `VAT_CODE_REQUIRED` (dialogue de la fiche) ; fiche d'une facture validée (pays, numéro TVA) ; contact avec numéro TVA
    (**panneau ouvert, la liste visible derrière**, comme l'article) ; réglage du type ; **société non assujettie** (formulaire sans colonne *Code*, pied réduit à « Total » ; et la même société avec une ligne à taux non nul : Net, TVA, Brut) ;
    **taux écrits** en français (« 8,1 % ») au pied et dans la ligne « Proposé : … — non appliqué ».
17. **AC-17** — Tests. **Vitest** : `codesDeVente` (AC-1) ; extensions du sélecteur (AC-2) ; miroir du pied sur la table
    de vecteurs commune et sa garde (AC-7) ; `ligneAEnvoyer` envoie `vatCodeId`, `priceType`, `productId`, jamais
    `_productId` ; `ligneDepuisReponse` relit `vatCodeId` et `priceType` ; ligne de texte sans code ; `UpdateProductRequest`
    et `UpdateContactRequest` portent toujours `vatCodeId` / `vatNumber` (test de type) ; constante `TYPES_DE_PRIX_SERVIS` ;
    table des avertissements, dont une raison inconnue de `VAT_DOCUMENT_NOT_CODED` rendue par son jeton brut avec `details`
    (AC-8) ; `VatEntry` : `status` et `statusState` lus par la page, `status.date` égal à la date lue et non à celle du champ
    en cours de lecture (AC-3) ; formulaire de facture : aucune lecture du statut ni des codes sur date vide ou incomplète
    (`getVatStatus` non appelé), y compris sur `0002-03-04` (AC-3) ; `price-type.ts` : le type `TypeDePrix`, la clé du texte seul (AC-12) ;
    `formatVatNumber` ; `showVatCodeField` appliqué (société non inscrite : pas de colonne) ;
    `_provenance` jamais envoyé ; proposition incompatible avec le taux de la ligne non placée, « Appliquer » la pose
    comme choisie (C-4b-11) ; proposition de source `article` portant l'équivalent du code de l'article (85-4a C-4a-9
    révisé) placée et libellée « Selon l'article » avec le libellé de l'équivalent (AC-4) ; réponse de proposition périmée ignorée (date changée, choix fait) ; requête de proposition
    avec `context=sale_document`, sans `accountId` quand le compte effectif est inconnu ; champ de code de l'article non
    rendu → `vatCodeId` envoyé = valeur enregistrée ; **colonne non rendue → aucun appel de proposition** et aucun code
    envoyé (AC-4) ; **pied sans taux positif ni arrondi → « Total » seul**, avec un taux positif → Net, TVA par taux, Brut
    (AC-6) ; `colspan` du pied et des lignes *Réglé* / *Reste dû* = `COLONNES_LIGNES - 1` ; **écriture des taux** (AC-18 ; `formatSwissRate` a ses propres
    tests dans la release, non refaits) : la **chaîne complète** rendue par chaque site de l'inventaire d'AC-18, par locale,
    sur les vecteurs de la table commune d'85-4a (AC-6) — `fr-CH` « 8,1 % », `de-CH` « 8.1 % » (espace ordinaire),
    `it-CH` et `en-CH` « 8.1% » (« 8.10 » en entrée), taux entier (« 8 % », « 8% » ; pas de « 8,0 % »), zéro ;
    `libelleTauxHorsDate` avec et sans date, un seul `%` (AC-18) ; une même liste de taux sans deux formes (option hors
    date et options de la date, `SupplierInvoiceForm` et `InvoiceForm`) et les options du taux de l'article, clé du
    catalogue et repli (AC-18) ; **gabarits des quatre catalogues** (contrôle sur les `.ftl`) : pour les clés de
    l'inventaire d'AC-18, `{ $rate } %` en fr et de, `{ $rate }%` en it et en, et **aucun taux écrit en dur** ;
    **aucun `formatVatRate` frontend** (le symbole n'existe plus sous `frontend/src`) ; `libelleOption` inchangé
    (il passe déjà par `tauxCourt`) ; `colspan` avec et
    sans colonne *Code* (6 et 7 à la fiche, 7 et 8 au formulaire) ; **panneaux** (AC-19) : le
    formulaire de l'article et celui du contact ne montent plus de `Dialog.Content`, s'ouvrent au clic *Nouveau* ou
    *Modifier*, se ferment par *Annuler* et par Échap, la liste reste montée, le focus va au premier champ.
    **E2E Playwright** `invoice-vat-codes.spec.ts`, sur le **montage de `journal-entry-vat-codes.spec.ts`** (préréglage
    `with-company`, jeu suisse `POST /vat-codes/swiss-set`, comptes de rôle et inscription par l'API, helpers
    `tests/e2e/helpers/vat-form-fixtures.ts` — `creerCompte`, `compteDeRole`, `codesDeRecette` — et `vat-settings.ts`) :
    (1) client à adresse étrangère sans numéro TVA (aucun avertissement de pays attendu) ; article codé au taux normal
    → ligne 1, provenance « Selon l'article » ; ligne 2 libre dont l'utilisateur **choisit** le code d'exportation (trouvé
    par genre et chiffre — 220, sans catégorie —, jamais par son nom, comme `codesDeRecette`), différent de ce que le
    compte proposerait → pied par taux → enregistrement → fiche → validation → écriture codée (deux codes) ; (2) **ligne
    sans proposition possible** (article sans code ; ni le compte de la ligne ni le compte de produit des réglages ne
    portent de code par défaut) en année effective → la validation est refusée, le dialogue nomme la ligne, « Modifier
    la facture » ouvre l'édition ; (3) contact à **pays d'adresse étranger** (`address_country` posé : sans pays, aucun
    avertissement, 85-4a AC-12) avec numéro TVA et ligne imposable → avertissement de pays après l'enregistrement, présent
    sur la fiche ; (4) société non inscrite → ni colonne ni code, pied présent. **Mutations** : retirer `vatCodeId` de la
    requête → E2E (1) rouge (le code **choisi** de la ligne 2 est perdu : le serveur proposerait celui du compte) ; calculer le pied hors du miroir → test des vecteurs rouge ; copier
    le code de l'article sans passer par la proposition → test d'`onProductSelect` rouge ; ne pas filtrer `codesDeVente` →
    AC-1 rouge ; laisser l'ancien pied de la fiche → E2E (1) rouge ; garder `Dialog.Content` pour l'article ou le contact → test de
    panneau rouge ; écrire la virgule hors français, ou rendre « 8.1% » en allemand (la release rend « 8.1 % »), → test de l'inventaire rouge ; restaurer `formatVatRate` ou un second formateur → test du symbole rouge ; garder un `colspan="5"` → test de la
    fiche rouge. **E2E existants à réécrire** (ils ouvrent le formulaire par `getByRole('dialog')`) : `products.spec.ts`,
    `contacts.spec.ts`, `products-vat-disabled.spec.ts`, `product-revenue-account.spec.ts`, `contact-client-number.spec.ts`,
    `montants-ambigus.spec.ts`, `account-field-load-failure.spec.ts` (liste relevée au `grep`, à refaire au développement ; `montants-ambigus.spec.ts` et `account-field-load-failure.spec.ts`
    n'ouvrent pas par `getByRole('dialog')` mais passent par le formulaire et sont à rejouer) ; **et
    `session-idle-warning.spec.ts` (c)** « au-dessus d'un dialogue ouvert » (`:102-120`), qui ouvre le formulaire du contact
    pour avoir une fenêtre modale à saisie : avec le panneau, il resterait vert **sans plus rien tester de ce qu'il dit**
    (test muet). Il se déplace sur une fenêtre qui reste modale et porte un champ (choisie au relevé de l'étape 0) ; à
    défaut, il garde le panneau pour la saisie **et** ajoute le cas d'une fenêtre modale sans champ (confirmation
    d'archivage) pour l'avertissement cliquable au-dessus d'elle ; mutation : avertissement rendu sous la fenêtre → rouge ;
    tests de page `products-page.test.ts` et `contacts-page.test.ts` (« dialogue non monté », « fermer le dialogue »).

### Règles transversales du 2026-12-10 (fichier d'epic, « Règles transversales »)

18. **AC-18** — **Écriture des taux** (décision du mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83,
    commit `a7f177a2f` de `release/tva-81-83` ; fichier d'epic, § « Écriture des taux »). **Aucun formateur neuf** : le
    **nombre** s'écrit par `formatSwissRate(rate, locale)` de `frontend/src/lib/shared/utils/amount-format.ts` (sans zéro
    final, **virgule en `fr-CH`, point en `de-CH`, `it-CH` et `en-CH`** ; `Big`, sans `Intl`), que la branche de l'epic
    reprend de la release avant le développement (C-0-1, étape 0) et que `tauxCourt` appelle déjà ; le « % » est **posé
    par le gabarit de chaque locale**, comme la release l'écrit (`vat-codes-select-option*`) : français « 8,1 % » et
    allemand « 8.1 % » (**espace ordinaire**, non insécable), italien et anglais « 8.1% » (collé) ; taux entier ou nul :
    « 8 % », « 8% », « 0 % ». Le serveur et le PDF, `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a, AC-6),
    rendent les **mêmes chaînes** pour la même locale, par une table de cas commune. **Aucun `formatVatRate` frontend** et
    aucun déplacement de fonction : le `formatVatRate` d'aujourd'hui (`features/products/product-helpers.ts:43`,
    « 8.10% » dans toutes les langues, `toFixed(2)`) est **supprimé**, avec son test de `product-helpers.test.ts` et la
    ligne de l'en-tête de `product-helpers.ts` (l. 6) ; son seul appelant, la page des articles (`products/+page.svelte:31`
    import, `:700` colonne du taux), passe par `formatSwissRate` et la clé `common-vat-rate` (ci-dessous). ⚠️ **Deux
    formes coexistaient** à la v0.25.0 (« 8.10% » à la liste des articles, « 8.1% » à la fiche d'une facture) : elles
    deviennent une seule, celle de la locale. **Contrat** : `formatSwissRate` lit par `Big` et **lève** sur une chaîne
    illisible, comme `new Big` ; les taux affichés viennent du serveur (décimaux), et un site qui peut n'avoir **aucun**
    taux le teste avant l'appel, comme `libelleOption` (`rate === null`) — aucune enveloppe de plus, donc aucun second
    formateur. Les écrans de cette story l'emploient tous : pied (une ligne par taux), ligne « Proposé : … — non
    appliqué », colonne du taux de l'article et de la fiche, avertissements (`VAT_RATE_FROM_CODE`,
    `VAT_CODE_PROPOSAL_NOT_APPLIED`), liste des articles, libellé des options du sélecteur de code (`libelleOption` :
    **déjà conforme**, rien à changer). Les gabarits **neufs et existants** de l'inventaire reçoivent `{ $rate }` écrit
    par `formatSwissRate` et **portent leur « % »** : `{ $rate } %` en français et en allemand, `{ $rate }%` en italien
    et en anglais — aucun taux n'est plus écrit en dur dans un catalogue. Une clé neuve **`common-vat-rate`** (quatre
    catalogues, ces deux formes) sert les sites qui montrent **le taux seul** (colonne de la liste des articles, branche
    sans date de `libelleTauxHorsDate`, options de taux de ligne) : `i18nMsg('common-vat-rate', '{ $rate } %', { rate:
    formatSwissRate(r.rate, locale) })`. **Inventaire des sites existants des écrans de cette story**, chacun converti :
    `vat-codes-select-option*` : **aucune conversion** (gabarits déjà `{ $rate } %` en fr et de, `{ $rate }%` en it et
    en, `tauxCourt` déjà `formatSwissRate` dans la release) ; `product-form-vat-disabled-help`
    (`products/+page.svelte:846`) : `({ $rate }%)` des quatre catalogues → `({ $rate } %)` en fr et de, appelé avec
    `formatSwissRate` ; `invoice-line-vat-rate-not-valid-at-date-error` (`InvoiceForm.svelte:762`) et
    `common-vat-rate-option-not-valid-at-date` (`vat-rates/vat-rates-at-date.svelte.ts:118`) : `{ $rate }%` → `{ $rate } %`
    en fr et de, `{ $rate }%` en it et en inchangé — `libelleTauxHorsDate` (l. 116-123) reçoit le taux **brut** et la
    locale, l'écrit par `formatSwissRate`, **branche sans date comprise** (`${taux}%`, l. 119 : elle passe par
    `common-vat-rate`) ; ses appelants passent le taux brut : `InvoiceForm.svelte:1276`, `:1288`, et
    `SupplierInvoiceForm.svelte:1230`, `:1244` (aujourd'hui `libelleTauxHorsDate(readableAmount(r, 2), …)` : l'enveloppe
    `readableAmount` est retirée), si bien que la facture fournisseur, écran hors de cette story, en suit la forme, relevé
    et tests compris — **avec l'option voisine du même `<select>`**, `{r.rate}%` (`SupplierInvoiceForm.svelte:1233`, taux
    de la liste de la date), passée par `common-vat-rate` elle aussi : sans quoi une même liste montrerait deux formes ;
    les **options du taux de l'article** (`products/+page.svelte:64-68`, rendues l. 836 par
    `i18nMsg(opt.labelKey, opt.fallback)`) : les clés `product-vat-*` (`exempt`, `reduced`, `special`, `normal` et leurs
    `-2018`, quatre catalogues, en fr `messages.ftl:681-684`, `:5110-5112`) écrivent le taux en dur (« 8,10 % — Taux
    normal ») et le repli l. 67 `${r.rate} % — …` : gabarits réduits à `{ $rate } % — <nom>` (fr, de) et
    `{ $rate }% — <nom>` (it, en), appelés avec `rate: formatSwissRate(r.rate, locale)`, repli de même (un taux créé par
    l'utilisateur, sans clé au catalogue, passe par le repli, au gabarit français) ; l'option `{v}%` du taux de ligne
    (`InvoiceForm.svelte:1270`, `common-vat-rate`). Le sélecteur de code et le chargeur des taux étant partagés, l'écran
    d'écriture (Epic 81) et le recodage (Epic 82) en suivent la forme, et leurs tests aussi : **fichiers à réécrire
    relevés par `grep -rln -e "8\.10 \?%" -e "8\.1 \?%" -e "8,10\? %" frontend/src frontend/tests/e2e crates/kesh-i18n/locales`**
    (les formes ancienne et nouvelle, le `%` compris : un grep de la seule nouvelle forme ne trouve pas les tests à
    réécrire, et un grep de `8\.10` seul rend une centaine de fichiers, des montants comme `108.10` pour la plupart). Il
    rend 34 fichiers au relevé de la passe P8, à trier : beaucoup sont des commentaires (« 4.5 × 200.00 à 8.1 % ») ou
    des écrans hors de cette story qui ont leur propre écriture (`VatReportView`, `VatAnnualReconciliation`,
    `VatReturnFileDialog`, `vat-rates-form.spec.ts` : le serveur y rend « 8.10 »), laissés tels quels. Relevé de la
    passe P8, à refaire au développement : ancienne forme dans `SupplierInvoiceForm.test.ts`, `InvoiceForm.test.ts`,
    `vat-rates-at-date.test.ts` (l. 178), `product-helpers.test.ts` (test de `formatVatRate`, supprimé),
    `products-page.test.ts` (l. 516, « 8.10 % — normal », repli des options du taux de l'article) ; formes « 8,1 % » de
    la release déjà dans `vat-code-select.test.ts`, `VatCodeSelect.test.ts`, `JournalEntryForm.vat.test.ts`,
    `jeu-suisse.test-helper.ts`, `journal-entry-vat-codes.spec.ts`, `fx-entries.spec.ts` (reprises avec la release, non
    réécrites) ; catalogues : les clés `product-vat-*` ; relevé refait au développement. Restent hors de l'epic, tels que la
    release les rend : les messages de `VAT_RATE_NOT_VALID_AT_DATE` (`error-vat-rate-not-valid-*`, `{ $rates } %`, taux
    écrits par `taux_affiche`, `kesh-db errors.rs:35`, « 8.10 % » dans les quatre langues) — ni 85-4a (qui ne formate
    que les messages neufs de sa fiche) ni 85-7a (AC-14) ne les réécrivent ; l'écart avec l'écriture de l'écran est à
    tracer en issue. La clé
    retirée `invoice-detail-vat-rate` (« TVA { $rate }% ») disparaît avec le pied (AC-6). 85-5 et 85-7b emploient
    `formatSwissRate` et ces gabarits, n'écrivent pas un second formateur (C-4b-12) ; **les fiches de l'Epic 86 et de
    l'Epic 88** qui écrivent `formatVatRate(d, locale)` se lisent « `formatSwissRate` à l'écran, `format_vat_rate` au serveur »
    (C-0-27 du registre de l'Epic 86, C-0-24 : aucun second formateur).
19. **AC-19** — **Règle d'interface** (mainteneur : un formulaire de quatre champs ou plus s'ouvre dans un **panneau de la
    page**, non dans une fenêtre ; une fiche à historique a sa **page entière** ; une fenêtre de création rapide reste
    permise, réduite aux champs indispensables). Application, relevée au code : (a) le **formulaire de l'article**
    (`products/+page.svelte:755-921`) et celui du **contact** (`contacts/+page.svelte:904-1245`) deviennent un **panneau
    de la page**, rendu au-dessus de la liste, qui reste montée ; même état `formOpen`, mêmes champs, mêmes gardes, mêmes
    `data-testid` internes (`product-form-*`, `contact-form-*`), plus `product-form-panel` et `contact-form-panel` ; le
    focus va au premier champ à l'ouverture, Échap et *Annuler* ferment, la page défile jusqu'au panneau ; l'archivage et le
    conflit de version restent des **fenêtres** (confirmations de moins de quatre champs). Le contenu du formulaire
    (`Dialog.Header`, `Dialog.Footer`) est repris tel quel, sans copie : si deux écrans partagent une structure, elle
    s'extrait (DRY). Patron de **placement** seulement : `features/supplier-invoices/SupplierCreatePanel.svelte` (panneau rendu dans la page).
    ⚠️ **Ne pas en reprendre les boutons `type="button"` ni le traitement d'Entrée** : ce panneau-là vit dans un autre
    formulaire, d'où son absence de `<form>` (`SupplierCreatePanel.svelte:12`) ; les formulaires de l'article et du contact
    ne sont imbriqués dans aucun autre, ils **gardent leur `<form>`, leur bouton `type="submit"` et leurs gardes d'Entrée**
    telles quelles — Entrée dans le compte de produit (36-1, `products-page.test.ts:134-193`), refus d'enregistrer quand la
    liste des comptes manque (`account-field-load-failure.spec.ts:140-150`), sélecteur structurel
    `form:has(#form-price) button[type="submit"]` de `montants-ambigus.spec.ts:483`, qui doivent rester verts sans réécriture
    de leur assertion. (b) **Le formulaire de facture** est déjà une page ; sa **fiche** a
    sa page entière ; **aucune fenêtre de création rapide** n'est ajoutée (créer un article ou un contact depuis la
    facture n'existe pas aujourd'hui, `InvoiceForm.svelte`). (c) Le dialogue de validation de la fiche (liste des lignes
    de `VAT_CODE_REQUIRED`, AC-9) est une **confirmation sans champ** : il reste une fenêtre. (d) Tests et manuel :
    AC-15, AC-16, AC-17.

## Tâches

- [x] T1 — Tests d'abord (Vitest ; table de vecteurs lue ; E2E, montage de `journal-entry-vat-codes.spec.ts`).
- [x] T2 — Sélecteur : `codesDeVente`, extensions, `VatCodeLabel`, **écriture des taux** (AC-1, AC-2, AC-10, AC-18 : clé `common-vat-rate`, suppression de
      `formatVatRate`) — posée avant T3 et T5, qui l'emploient.
- [x] T3 — Articles, contacts, réglages, constante des types de prix, **panneaux** (AC-11, AC-12, AC-19). **Livrable
      seul** (coupure possible, voir la dérogation).
- [x] T4 — Formulaire de facture : colonne, proposition, taux, `productId`, miroir (AC-3 à AC-7).
- [x] T5 — Pied commun et fiche : remplacement du pied existant, colonne, pays et numéro figés, avertissements, refus
      (AC-6, AC-8 à AC-10).
- [x] T6 — i18n, manuel, captures, relevé des recoupements (AC-13 à AC-16).

## Dépendances

- **85-4a** (champs, refus, avertissements, `productId`, route de proposition), **85-3** (`footer`, `vatRounding`,
  **table de vecteurs** `crates/kesh-core/tests/fixtures/pied-vecteurs.json`, qu'elle écrit : cette story la lit
  seulement), **Epic 81** (`VatCodeSelect`, `showVatCodeField`, `CodesALaDate`, `VatEntry`).
- Interface avec la story 8.3 de l'Epic 88 : la constante `TYPES_DE_PRIX_SERVIS` (AC-12) et la branche `gross` du miroir
  (AC-7) ; ni l'une ni l'autre ne calcule de TTC ici. Si 8.3 arrive avant, elle pose la constante à `['net', 'gross']`
  et le miroir de ses vecteurs `gross` ; cette story reprend (AC-14).
- **Ce que d'autres fiches attendent de celle-ci** (noms fixés ici) : 85-5 AC-11 — `VatCodeLabel` (AC-10), le mécanisme
  `invoice-warnings.svelte.ts` et `InvoiceWarnings.svelte` (AC-8, clés `invoice:<id>` et `credit-note:<id>`), la table des
  avertissements, **`formatSwissRate(rate, locale)`** (reprise de la release) et les gabarits de l'AC-18 ; 85-7b AC-6 — la table de vecteurs commune (AC-7) ; 85-8 AC-3 —
  `TYPES_DE_PRIX_SERVIS` (AC-12) ; **87-1b** AC-5 — `VatEntry.status` et `statusState` passables en prop (AC-3, C-4b-16) ;
**88-3b** — la constante retournée et la clé du texte seul (AC-12), le panneau de l'article (AC-19), `status.setting.pricesIncludeVat`
du statut exposé (AC-3), le chargeur Vitest des vecteurs (AC-7), `LINE_TABLE_COLUMNS` et `COLONNES_LIGNES` dérivés (AC-5, AC-6) ;
**86-4b** AC-4 — la table des avertissements, indexée par raison (AC-8, C-4b-17).

## Dev Notes

- Modules : `features/vat-codes` (sélecteur, `VatCodeLabel`), `features/products` + page, `components/invoices/InvoiceForm.svelte`
  + `features/invoices` (`DocumentFooter`, miroir, avertissements, lignes), `invoices/[id]`, `features/contacts` + page,
  `settings/invoicing` ; i18n ; manuel. Frontend seul (plus les catalogues `.ftl` de `kesh-i18n`). Aucune route
  neuve, aucune règle serveur.
- Le formulaire d'écriture de l'Epic 81 (81-5a, `JournalEntryForm.svelte`, `vat-entry.svelte.ts`) est le patron de la
  colonne de code, de la proposition avec provenance et du prédicat d'affichage : **le lire avant d'écrire**.
- RBAC : la colonne et le champ suivent les rôles du formulaire de facture et de l'écran des articles (écriture :
  Comptable, Administrateur ; lecture seule pour les autres) ; le réglage reste à l'Administrateur ; toute requête neuve
  est scopée par la société par le serveur (`GET /vat-codes`, `/proposal`).
- Après chaque patch d'une revue : greper la **valeur** (`5173`, `235`, `LINE_TABLE_COLUMNS`, `colspan="5"`, `invoice-detail-`,
  `formatVatRate` (zéro occurrence attendue), `getByRole('dialog')` sur les écrans d'article et de contact, `8.10%`,
  `{ $rate } %` et `{ $rate }%` dans les quatre `.ftl` (fr et de avec l'espace, it et en collé), `8,1 %` sur `src` et
  `tests/e2e`).
- **Prédicat « année servie »** (85-4a, appelé par 85-5 et 85-7a) : l'écran **n'en recopie pas la condition** ; il montre
  `VAT_DOCUMENT_NOT_CODED` quand le serveur le rend, et ne décide jamais lui-même qu'une année n'est pas servie.

### Dérogation à la règle de splitting

Sept modules du frontend (`vat-codes`, `products`, `invoices` formulaire et fiche, `contacts`, `settings/invoicing`, i18n,
manuel), aucun module serveur ; la règle d'interface du 2026-12-10 (AC-19) y ajoute la réécriture des deux écrans
d'article et de contact en panneaux, avec celle de leurs tests de page et de sept specs E2E — charge qui plaide pour la
coupure prête ci-dessous (T3 en porte l'essentiel). Les ajouts d'une relecture honnête (extension du sélecteur, pied commun, mécanisme
d'avertissements, proposition) font de cette story la plus large de l'epic ; le motif d'origine (« article et ligne se
testent ensemble ») ne vaut que pour l'E2E (1), non pour le contact, le réglage ni l'article, qui se livrent seuls.
**Risque accepté** parce que l'epic est à dix stories (borne du `CLAUDE.md`) et qu'un découpage demande l'accord de
l'orchestrateur ; **coupure prête** : T2 + T3 (sélecteur, article, contact, réglage) d'un côté, T4 + T5 (facture, pied,
fiche) de l'autre, chacune avec ses tests ; si le développement montre une passe de revue qui ne converge pas (règle
de splitting préventif, sévérité égale ou supérieure), la coupure se fait là et se déclare au Project Lead. La coupure
porterait l'epic à onze stories (douze si 85-4a se coupe aussi), au-delà de la borne : elle se décide alors avec
l'orchestrateur, comme celle de 85-4a.

## Choix autonomes et questions produit

- **C-4b-1** — Pied pendant la saisie par miroir frontal tenu par vecteurs communs, plutôt qu'un appel au serveur à
  chaque frappe : réactif, et l'égalité est testée. Alternative : route de prévisualisation (une requête par
  modification). Réversible : le composant du pied ne lit qu'une structure `Pied`.
- **C-4b-2** — Taux d'une ligne codée en lecture seule **quand le code le connaît** : le code décide (C-4a-1) ; changer
  de taux, c'est changer de code. Exception : catégorie sans taux à la date, le champ reste saisissable (85-4a C-4a-6).
- **C-4b-3** — Le choix *TTC* n'est **ni rendu ni grisé** tant que `TYPES_DE_PRIX_SERVIS` n'a qu'un élément (88-3b la retourne à `['net', 'gross']`, C-3b-9 : AC-12) ; une ligne
  de texte dit le type en vigueur, un contrôle visible mais inutilisable inviterait à chercher pourquoi, et un
  sélecteur à une seule option n'est pas un choix. Une phrase du manuel dit que les prix TTC viendront.
- **C-4b-4** — **La proposition se montre par la route de proposition, avant l'enregistrement**, et se place dans le champ
  avec sa provenance (patron de l'Epic 81). Alternatives écartées : (a) recopier le code de l'article sur la ligne
  (contourne le filtre serveur, produit un code « saisi » que la validation peut refuser) ; (b) laisser le champ vide et
  attendre la réponse de l'enregistrement (illisible : l'écran navigue vers la fiche et un `GET` ne rend pas
  `vatCodeSource`). Réversible sans effet sur le serveur.
- **C-4b-5** — Les avertissements d'une écriture se **retiennent** par clé de pièce (`invoice:<id>`, `credit-note:<id>`
  pour 85-5) dans un petit module, le temps du passage du formulaire à la fiche et de la validation, plutôt que d'ajouter un état de navigation (`goto`
  state, à typer dans `app.d.ts`) ou de les rendre par un `GET` (non voulu par 85-4a AC-6). Limite écrite : un
  rechargement les efface.
- **C-4b-6** — Un **composant de pied** commun au formulaire et à la fiche, qui **remplace** le pied existant de la
  fiche : deux pieds côte à côte (« Sous-total HT » et « Net ») seraient deux présentations du même calcul.
- **C-4b-7** — Le champ de code suit `showVatCodeField` (une société non inscrite ne le voit pas) : une colonne de codes
  sur chaque facture d'une société non assujettie serait du bruit, et l'Epic 81 a déjà tranché (C-5-27).
- **C-4b-8** — Le refus `VAT_CODE_REQUIRED` n'offre **pas** de bouton « appliquer les codes proposés » sur la fiche : elle
  est en lecture seule, le geste serait une écriture de brouillon cachée dans un dialogue de validation ; l'édition
  re-propose déjà les champs vides à l'enregistrement. Alternative : un bouton qui rejoue un `PUT` avec les codes
  proposés (version à gérer, lignes à renvoyer entières). ⚠️ 85-4a (AC-4, dernier alinéa de la compatibilité, et
  AC-7) écrit encore que « l'écran l'offre en un clic » : cette fiche s'en écarte, motif ci-dessus ; signalé pour
  reprise de la phrase de 85-4a (le contrat serveur, `details.lines[].proposedVatCodeId`, reste lu tel quel).
- **C-4b-9** — Une seule fonction `codesDeVente` filtre les codes offerts à l'article **et** à la ligne (le serveur
  applique le même contrôle aux deux, 85-4a AC-1), plutôt qu'un paramètre de plus sur `VatCodeSelect` que quatre autres
  écrans n'emploieraient pas.
- **C-4b-10** — **Ce qui s'affiche est ce qui part** : le code placé dans la colonne (proposé ou choisi) part en
  `vatCodeId`, plutôt que d'envoyer `null` pour un code proposé et de laisser le serveur re-proposer. Motif : le serveur
  pourrait proposer autre chose que ce que l'utilisateur a vu (réglage modifié entre-temps) ; un code venu de la route
  est déjà filtré (actif, méthode, genre : 85-4a AC-4), contrairement à une copie du code de l'article (C-4b-4 (a)).
  Conséquence écrite : le serveur le reçoit comme saisi, et un brouillon rouvert le relit sans provenance. Alternative
  écartée : `null` + `productId` pour tout code non choisi (provenance gardée côté serveur, mais divergence possible et
  réponse non lue, l'écran naviguant vers la fiche). Réversible sans effet sur le serveur.
- **C-4b-11** — **L'écran applique la règle de compatibilité du serveur** (C-4a-17) : une proposition dont le taux à la
  date diffère du taux de la ligne n'est pas placée ; elle s'affiche « non appliquée » avec « Appliquer ». Motif : une
  proposition ne remplace jamais une saisie (le taux tapé en est une) — placée, elle changerait le montant de la ligne
  par AC-5. Une ligne ajoutée depuis un article porte le taux de l'article, qui est celui de son code au jour : la
  proposition s'y place dans le cas courant. Alternative écartée : placer la proposition et remplacer le taux (le montant
  bougerait sans geste de l'utilisateur). Réversible.
- **C-4b-12** — **Aucun formateur de taux neuf : `formatSwissRate`**, le « % » du gabarit. Contexte : décision du
  mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83 (commit `a7f177a2f`, qui a ajouté
  `formatSwissRate(rate, locale)` à `shared/utils/amount-format.ts` et fait passer `tauxCourt` par elle ; gabarits
  `vat-codes-select-option*` : fr `8,1 %`, de `8.1 %`, it et en `8.1%`). Option retenue : réemployer cette fonction
  pour le nombre, laisser le « % » au gabarit de chaque locale, supprimer le `formatVatRate` de `products/`, ajouter
  la clé `common-vat-rate` pour le taux seul. Alternatives écartées : un `formatVatRate(d, locale)` déplacé dans
  `vat-code-select.ts` portant le `%` et l'espace insécable (deuxième écriture du séparateur à côté de
  `formatSwissRate`, et gabarits de la release à réécrire) ; garder `formatVatRate` pour la liste des articles
  (« 8.10% », une seconde forme). Le serveur tient les mêmes chaînes (85-4a, AC-6). Réversible : un appel et quatre
  gabarits.
- **C-4b-13** — **Panneau, non fenêtre**, pour l'article et le contact (règle du mainteneur, AC-19) : le contenu et l'état
  du formulaire ne changent pas, seul le conteneur. Alternative écartée : une page entière par article ou contact (la
  règle la réserve à une fiche à historique ; un article n'en a pas, un contact seulement ses personnes de contact,
  liées au même formulaire). Réversible.
- **C-4b-14** — **Le pied d'une facture sans taux positif ni arrondi se réduit à « Total »** (branche simple d'aujourd'hui) :
  trois lignes égales (Net, Brut, Total) n'apprennent rien. Alternative écartée : toujours Net, TVA, Brut, Total (une
  présentation unique, mais du bruit sur chaque facture d'une société non assujettie). Réversible, ne touche qu'une condition d'affichage.
- **C-4b-15** *(validation P8, décision de l'orchestrateur)* — Le troisième paramètre de `proposeVatCode` et de
  `VatEntry.propose` est un **contexte de document discriminé** (`{ context: 'sale_document'; productId? }`), et non
  `venteDe = { productId? }` : 85-7b y ajoute la variante `purchase_document` dans le même paramètre, sans second
  paramètre ni changement de signature (demande de la P2 de 85-7b, AC-4 de sa fiche), de même que 85-4a pose
  `GenreDeDocument::Vente` et 85-7a ajoute `Achat` (C-4a-19). Cette story ne déclare que la variante de vente : une
  variante d'achat posée ici précéderait la route qui l'admet (85-7a). Alternatives écartées : `venteDe` puis un second
  paramètre `achatDe` (deux états contradictoires possibles) ; un booléen par genre. Réversible : forme d'un paramètre
  frontal, aucun effet sur le serveur.
- **C-4b-16** *(validation P9, demande de 87-1b et de 88-3b)* — Le statut TVA à la date de la facture est **exposé par la
  page sous la forme de `VatEntry.status` / `statusState`**, passés en prop, plutôt que relus par chaque composant (une
  requête de plus par mention, et deux lectures d'une même date qui peuvent diverger) ou recopiés dans un état de page
  (copie périmable). Motif : DRY, et 87-1b (mention du reçu) comme 88-3b (type de prix d'une ligne libre,
  `pricesIncludeVat`) lisent la même valeur. Limite écrite : `status` est celui de la dernière date **reçue** ; le
  consommateur compare `status.date`. Alternative écartée : un magasin global du statut (la fiche et le formulaire n'ont
  pas la même date). Réversible : une propriété déjà publique.
- **C-4b-17** *(validation P9, demande de 86-4b et de 87-1b)* — La table des avertissements est **indexée par code puis, pour
  `VAT_DOCUMENT_NOT_CODED`, par `details.reason`**, et s'étend sans mécanisme neuf : 86-4b y ajoute ses deux raisons, 87-1b
  en retire `received`. Alternative écartée : écrire ici les cinq raisons (deux phrases d'un epic non encore livré, à
  contredire ensuite). Réversible : une table.
- **Q-4b-1** — Le **pied d'une société non assujettie** montre-t-il une ligne de TVA ? Tranché : **oui, comme la fiche
  d'aujourd'hui** (une facture d'un taux non nul affiche sa TVA, le prédicat du code n'y touche pas) ; seul le champ de
  code disparaît. Sans taux positif, ni TVA ni Net/Brut : « Total » seul (C-4b-14).
- **Q-4b-2** — **Quelle est la forme du taux dans les quatre langues**, quand la v0.25.0 en portait deux en allemand,
  italien et anglais (« 8.10% » à la liste des articles, « 8.1% » à la fiche d'une facture) ? Tranché (décision du
  mainteneur du 2026-12-10, qui remplace la réponse « 8.1% partout hors français, espace insécable en français » de la
  préparation) : **celle de la release des Epics 81 à 83** — nombre par `formatSwissRate` (virgule en français, point
  ailleurs, zéros de fin retirés), « % » du gabarit de chaque locale : fr « 8,1 % », de « 8.1 % » (espace ordinaire),
  it et en « 8.1% ». Aucune décision neuve sur l'espace. Conséquence : la liste des articles passe de « 8.10% » à la
  forme de sa locale ; le libellé du sélecteur de code ne change pas. Réversible : quatre gabarits.

### Choix du développement (2026-12-13)

- **C-4b-18** — **Composant `PagePanel`** (`components/ui/page-panel/`), commun à l'article et au contact (AC-19, DRY ;
  charte TE5, FO10, DE3) : dans le flux, sous l'en-tête, `max-w-3xl` (48 rem), `<h2>` du titre, focus au premier champ,
  défilement jusqu'au panneau, retour du focus au déclencheur, Échap ferme (sauf touche déjà consommée par un champ). Le
  `<form>`, ses boutons `type="submit"` et ses gardes d'Entrée restent ceux de la page. Alternative : un panneau écrit
  dans chaque page (copie). Réversible. Écart laissé : pas montré sur `/design-system`, sans garde d'inventaire (charte
  P2) — issue proposée.
- **C-4b-19** — **`libelleTaux(taux, locale)`** (`vat-rates-at-date.svelte.ts`), à côté de `libelleTauxHorsDate` : le
  taux seul par la clé `common-vat-rate`, nombre par `formatSwissRate`. Ce n'est pas un second formateur (il compose
  le gabarit) ; il évite de recopier l'appel `i18nMsg('common-vat-rate', …)` aux six sites (liste des articles,
  options de taux de la facture et de la facture fournisseur, fiche, colonne en lecture).
- **C-4b-20** — **Pied du formulaire** : `colspanLibelle = LINE_TABLE_COLUMNS - 2` et une cellule vide après le montant
  (`colonnesApres`), pour que le montant tombe sous la colonne *Total* (la colonne des actions suit). La fiche garde
  `COLONNES_LIGNES - 1` (sa dernière colonne est le total). Écart à la lettre d'AC-6 (« `LINE_TABLE_COLUMNS - 1` au
  formulaire »), motivé par l'alignement (#1553) ; réversible.
- **C-4b-21** — L'arrondi du pied reste **signé** (« +0.01 »), comme le pied d'avant (R077 du manuel) ; le montant
  s'aligne en `pr-2 font-mono`, comme la colonne *Total* (#1553). Une ligne d'arrondi nulle **au centime** ne s'écrit
  pas (0.0004).
- **C-4b-22** — **Colonne *Code* du formulaire** : `showVatCodeField` tel quel, sur la liste des codes **de la date**
  reçue, ou toujours si une ligne porte un code. Une lecture de l'inscription en échec (`unknown`) rend la colonne
  (règle du prédicat partagé : une saisie codée ne se perd pas sur un échec passager) ; la parenthèse d'AC-4
  (« lecture de l'inscription en échec : aucun appel ») n'est donc tenue que pour la lecture **en vol** et pour les
  codes en vol ou en échec. Écart assumé ; le serveur reste juge.
- **C-4b-23** — **Pays d'un avertissement de pays** : le serveur ne le porte pas (`details.case` seul). Le formulaire,
  qui connaît le contact, le pose sur l'avertissement retenu (`country`) ; la fiche prend sinon `supplyCountry`.
- **C-4b-24** — `session-idle-warning.spec.ts` (c) se déplace sur le **dialogue d'un code TVA** (*Paramètres → Codes
  TVA → Nouveau code*), fenêtre modale à champ (étape 0, AC-17).
- **C-4b-25** — `VatProposalProvenance` (écran d'écriture) admet `article`, pour suivre le type de la réponse de
  proposition ; l'écran d'écriture ne demande jamais le contexte de vente.
- **C-4b-26** — L'écran *Taux de TVA* (`settings/vat-rates`) passe le taux au gabarit `product-vat-*`, devenu
  `{ $rate } % — <nom>` : sans quoi il aurait affiché le placeholder.
- **C-4b-27** — Les tables des avertissements suivent la forme imposée par la garde i18n (`INVOICE_WARNING_LABELS`,
  `NOT_CODED_REASON_LABELS`, un site de gabarit chacune) ; les raisons ont leur préfixe propre, `invoices-not-coded-`,
  distinct de `invoices-warning-`.
- **C-4b-28** — Article : code posé mais **absent de la liste** (codes en vol ou en échec) → le taux de l'article reste,
  en lecture (`product-vat-code.ts`, état `inconnu`), et part tel quel ; le serveur le recalcule.
- **C-4b-29** — Les clés `product-vat-*` devenues gabarits (AC-18), le test Rust
  `kesh-api/tests/vat_codes_libelles.rs` (`chaque_cle_de_taux_porte_son_taux_dans_la_graphie_de_sa_locale`), qui
  exigeait le taux écrit en tête du texte, a rougi au nextest complet : il exige désormais le gabarit « % » de la
  locale et l'absence de tout taux écrit en dur (le défaut qu'il gardait — une clé de 2024 réutilisée pour 7.70 — ne
  peut plus venir du texte). Le serveur ne traduit pas ces clés (il les stocke et les exporte telles quelles).

## Recontrôle à l'étape 0 du développement

La validation s'est close au plafond de huit passes sur un MEDIUM corrigé sans passe de plus (règle du `CLAUDE.md`,
§ *Review Iteration Rule*). À l'étape 0 du développement, avant la première ligne de code, relire au code et déclarer
au Change Log, **ligne lue citée** :

1. **Contexte de document** (AC-2 (c), (d), C-4b-15) : `proposeVatCode` (`vat-codes/vat-codes.api.ts:39`) et
   `VatEntry.propose` (`journal-entries/vat-entry.svelte.ts:86`) dans leur état ; si 85-7b est déjà développée, la
   variante `purchase_document` est la sienne, à ne pas redéclarer ; la valeur `context` de l'URL lue du contexte.
2. **Inventaire des taux de l'AC-18**, remédié en P8 : la branche contient `formatSwissRate` (reprise de `release/tva-81-83`, C-0-1) et `tauxCourt` qui l'appelle ;
   l'option `{r.rate}%` de `SupplierInvoiceForm.svelte` (l. 1233 au relevé) passe par `common-vat-rate`, de sorte
   qu'aucune liste ne montre deux formes ; les options du taux de l'article (`products/+page.svelte:64-68`, rendu l. 836)
   et les clés `product-vat-*` des quatre catalogues réduites à `{ $rate } % — <nom>` (fr, de) ou `{ $rate }% — <nom>`
   (it, en) ; repli l. 67 de même ; `grep -rn formatVatRate frontend/src` : zéro. Relancer le grep de l'AC-18, trier ses 34 fichiers (relevé P8), et
   déclarer la liste retenue.

3. **Messages de `VAT_RATE_NOT_VALID_AT_DATE`** (contrôle ciblé de l'alignement des taux) : ils restent ceux de la
   release (`taux_affiche`, `{ $rates } %` des quatre catalogues) ; ni cette story ni 85-4a ne les réécrivent (AC-18) ;
   relever leur forme et dire si l'issue de l'écart est ouverte.

## Notes de version

- Le code TVA se choisit sur l'article et sur chaque ligne de facture (proposé par l'article ou le compte, jamais
  imposé) ; le pied de la facture, au formulaire comme à la fiche, montre le net, la TVA par taux et le brut ; le
  contact porte un numéro TVA ; une société non assujettie ne voit pas le champ de code. Les prix restent saisis hors
  taxe (HT) : les prix TTC viendront.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — Validation P1 : 0 CRITICAL, 2 HIGH, 8 MEDIUM, 5 LOW avant remédiation ; passe complète, modèle A.
  Remédié dans la fiche : copie du code de l'article sur la ligne remplacée par la proposition filtrée du serveur et
  `productId` transitoire, nom commun avec `_productId` de l'Epic 70 (AC-4, AC-14, C-4b-4) ; réponses d'écriture perdues
  par `goto` et par la relecture de `confirmValidate` : mécanisme d'avertissements retenus par facture (AC-8, C-4b-5) ;
  « réutilisé tel quel » faux : `codesDeVente`, trois extensions du sélecteur et du client de proposition, `VatCodeLabel`
  (AC-1, AC-2, AC-10) ; prédicat `showVatCodeField` oublié (AC-3, C-4b-7) ; pied existant de la fiche et ses
  `data-testid` et clés, pied commun, miroir précisé (règle, 5 centimes, `big.js`, `computeLineTotal`), table de vecteurs
  de 85-3 seulement lue, garde anti-silence (AC-6, AC-7, C-4b-6) ; avertissements et refus de 85-4a complétés, focus
  impossible sur la fiche (AC-8, AC-9, C-4b-8) ; source du taux d'une ligne codée, `validateClient`, `LINE_TABLE_COLUMNS`,
  remplacements complets du `PUT` article et contact (AC-5, AC-11, AC-12) ; type de prix : constante nommée, texte seul
  au lieu d'un sélecteur à une option (AC-12, C-4b-3) ; E2E sur le montage existant, quatre scénarios, mutations
  (AC-17) ; manuel : fichiers nommés, figures, limite du brouillon relu (AC-15) ; i18n : préfixes d'ownership et
  `sitesTotal` (AC-13) ; dérogation au splitting réécrite avec coupure prête. Les AC passent de 11 à 17 (aucune autre
  fiche ne les cite). Statut `drafted` (un HIGH et des MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P2 (passe complète, modèle B) : 0 CRITICAL, 1 HIGH, 10 MEDIUM, 9 LOW avant remédiation. HIGH :
  la route de proposition de 85-4a après sa P2 n'admet `productId` qu'avec `context=sale_document` (sinon `400`), seul
  contexte où s'appliquent le filtre de genre et le compte des réglages : l'appel prescrit aurait échoué, ou montré une
  autre proposition que celle de l'enregistrement → `proposeVatCode(accountId, date, venteDe?)` et `VatEntry.propose`
  étendus (AC-2 (c), (d), AC-4, Contexte). MEDIUM remédiés : compte effectif par `effectiveRevenueAccountId`, jamais le
  compte de l'article (C-4a-16), `accountId` omis s'il est inconnu (AC-4) ; `codesDeVente` ne filtre plus l'activité,
  sans quoi un code porté inactif s'afficherait « #id » (AC-1) ; proposition placée seulement si compatible avec le taux
  de la ligne, « Appliquer » sinon (AC-4, C-4b-11) ; ce qui part pour un code proposé (AC-4, C-4b-10) ; réponses
  périmées et propositions en vol par la séquence de `VatEntry` par `_uiKey` (AC-2 (d), AC-4) ;
  `VAT_CODE_PROPOSAL_NOT_APPLIED` ajouté à la table (AC-8) ; article : inscription selon le patron de l'écran des
  comptes, `vatCodeId` envoyé à sa valeur enregistrée quand le champ n'est pas rendu (AC-3, AC-12) ; article : taux du
  code au jour, exception `SansTaux` et garde de la 89-7 (AC-12) ; `ideNumber` n'est pas non optionnel, modèle
  `defaultRevenueAccountId` (AC-11) ; E2E : code choisi pour que la mutation de `vatCodeId` tue, aucun défaut sur le
  compte des réglages en (2), pays d'adresse en (3) (AC-17). LOW remédiés : renvois d'AC du Contexte ; littéraux `'CH'`
  existants ; chemins des locales et préfixes du lint (AC-13) ; vecteurs `gross` non prescrits par 85-3 (AC-7) ;
  `COLONNES_LIGNES` et `colspan` du pied (AC-5, AC-10) ; clé de pièce du mécanisme d'avertissements pour 85-5 (AC-8,
  C-4b-5) ; coupure à onze stories (dérogation) ; `_provenance` non envoyé, avertissements de l'article, liste non
  chargée (AC-4, AC-5, AC-12) ; déclencheurs ligne libre et brouillon rouvert (AC-4). Écart avec 85-4a (« l'écran
  l'offre en un clic ») écrit à C-4b-8 et signalé. Statut laissé `drafted` (un HIGH et des MEDIUM : une passe de plus
  est requise).
- 2026-12-10 — Validation P3 (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW avant remédiation. MEDIUM
  remédiés : règle d'interface du 2026-12-10 non appliquée, formulaires d'article et de contact en fenêtre
  (`products/+page.svelte:755`, `contacts/+page.svelte:904`) → panneaux, tests, sept specs E2E, figures (AC-19, C-4b-13) ;
  écriture des taux absente, et `formatVatRate` que 85-5 AC-11 attend adapté non spécifié → formateur unique `fr-CH`
  « 8,1 % » espace insécable, autres locales inchangées, gabarits de l'Epic 81 (AC-18, C-4b-12) ; pied remplaçant la
  branche « Total » seule : Net, Brut et Total identiques sur toute facture sans TVA, et dix `colspan="5"` littéraux de la
  fiche dont ceux des lignes *Réglé* / *Reste dû*, qui seraient décalés par la colonne *Code* → branche simple gardée,
  `colspanLibelle`, `COLONNES_LIGNES - 1` partout (AC-6, C-4b-14) ; proposition appelée colonne non rendue (société non
  inscrite), un code invisible serait parti → aucun appel, aucun code (AC-4) ; manuel : chapitre d'administration de la
  facturation inexistant, article décrit à `carnet-d-adresses.tex` (*Catalogue produits*), réglages à `facturation.tex`,
  figures `contact-nouveau.png` et `produit-nouveau.png` à refaire (AC-15). LOW remédiés : renvois `vat-code-visibility.ts:36`
  et `JournalEntryForm.svelte:451` ; `juridictionDe` privée à exporter (AC-1) ; source de `priceType` d'une ligne (AC-5) ;
  changement de date et taux d'une ligne choisie (AC-5) ; `vatNumber` vide en `null`, envoyé tel quel (AC-11) ; `priceDisplay`
  non envoyé (AC-12) ; prédicat d'année servie non recopié (Dev Notes) ; recoupement de conteneur avec l'Epic 70 (AC-14) ;
  attentes des fiches sœurs rassemblées (Dépendances). Cohérence avec 85-4a revérifiée (route de proposition en
  `context=sale_document`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `warnings`, `VAT_CODE_REQUIRED`) : aucun écart nouveau. Statut
  laissé `drafted` (cinq MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P4 (ciblée sur la P3), passe ciblée, modèle B : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW avant
  remédiation, tous venus de la remédiation de la P3 (AC-18, AC-19). MEDIUM remédiés : (1) les gabarits du sélecteur de
  code (`vat-codes-select-option*`, `{ $rate } %` / `{ $rate }%`) gardaient leur `%`, alimentés par `tauxCourt` —
  exactement les deux fonctions que C-4b-12 écarte, et deux écritures sur le même formulaire → gabarits réduits à
  `{ $rate }`, `libelleOption` par `formatVatRate`, inventaire des sites existants des écrans de la story (AC-18,
  C-4b-12) ; (2) « la forme d'avant la v0.26.0 » donnée pour « 8.10% » alors que la v0.25.0 en portait deux (« 8.1% » à
  la fiche d'une facture, `Number(vb.ratePercent)`) → Q-4b-2 tranchée « 8.1% », tests d'AC-17 ; (3) patron
  `SupplierCreatePanel` prescrivant boutons `type="button"` et Entrée traitée par le panneau, contraire aux gardes
  d'Entrée de 36-1 et au sélecteur `button[type="submit"]` de `montants-ambigus.spec.ts:483` → patron de placement
  seulement, `<form>` et gardes gardés (AC-19) ; (4) `session-idle-warning.spec.ts` (c) ouvre le formulaire du contact
  pour avoir une fenêtre modale : resté vert, il ne testerait plus rien (test muet) → déplacé sur une fenêtre modale,
  mutation (AC-17). LOW remédiés : `LINE_TABLE_COLUMNS` et `COLONNES_LIGNES` dérivés de la visibilité de la colonne
  (AC-5, AC-6) ; `contact-nouveau.png` et `produit-nouveau.png` absentes du dépôt (placeholder), à produire (AC-15) ;
  fichiers de tests touchés par l'espace insécable relevés par `grep "8,1 %"` (AC-18) ; motif de la liste E2E précisé
  (AC-17). Valeurs grepées dans la fiche : `8.10`, `inchang`, `type="button"`, `colspan="5"`, `fenêtres)`. Statut laissé
  `drafted` (quatre MEDIUM : une passe de plus est requise).
- 2026-12-10 — Validation P5 (ciblée sur la P4), passe ciblée, modèle C : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant
  remédiation, tous venus de la remédiation de la P4. MEDIUM remédié : `libelleOption` (`vat-codes/vat-code-select.ts`)
  devait appeler `formatVatRate`, laissé dans `products/product-helpers.ts`, qui réemploie `tauxCourt`
  (`vat-code-select.ts`) : cycle d'import entre `products` et `vat-codes` → `formatVatRate` déplacé près de `tauxCourt`,
  importeurs et test déplacés (AC-18, C-4b-12). LOW remédiés : contrat de `formatVatRate` (vide, `null`, illisible)
  perdu par la réécriture, `Intl` rendant « NaN » (AC-18, AC-17) ; `vat-codes-labels.test.ts` donné pour trouvé par
  `grep "8,1 %"` alors qu'il ne porte aucun taux (AC-18). Relu et juste au code : gabarits `.ftl` des quatre locales,
  `libelleOption`, `SupplierCreatePanel.svelte:12`, `products-page.test.ts:134`, `account-field-load-failure.spec.ts:140-150`,
  `montants-ambigus.spec.ts:483`, `session-idle-warning.spec.ts:102-120`, placeholders du manuel
  (`carnet-d-adresses.tex:10`, `:86`), `LINE_TABLE_COLUMNS = 7` (l. 662), `COLONNES_LIGNES = 6` (l. 177), dix `colspan="5"`.
  Valeurs grepées : `product-helpers`, `8.10`, `8,1 %`, `tauxCourt`. À reprendre ailleurs : 85-5 (l. 274, 542-543 :
  `formatVatRate` n'est plus dans `product-helpers.ts`) ; la page `credit-notes/[id]` porte le même couple
  `COLONNES_LIGNES = 6` / `colspan="5"` (85-5 : dérivation à reprendre). Statut laissé `drafted` (un MEDIUM : une passe de plus
  est requise).
- 2026-12-10 — Validation P6 (ciblée sur la P5), passe ciblée, modèle B : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW avant
  remédiation, tous venus de la remédiation de la P5. MEDIUM remédiés : (1) le test du formateur « passe à
  `vat-code-select.test.ts` » (AC-18) tandis que la même AC disait encore « test `product-helpers.test.ts` réécrit »
  (valeur `product-helpers` donnée pour grepée) → harmonisé ; (2) « `vat-rates-at-date` l'importe » sans dire que
  `libelleTauxHorsDate` (`vat-rates-at-date.svelte.ts:116-123`) formate elle-même, ni sa branche sans date `${taux}%`
  (l. 119, second `%`), ni son appelant `SupplierInvoiceForm.svelte:1230`, `:1244` (`readableAmount(r, 2)`), écran hors
  story qui en suit la forme → précisé (AC-18, cas ajouté à AC-17). LOW remédié : en-tête de `product-helpers.ts` (l. 6)
  qui liste `formatVatRate`. Relu et juste au code : `tauxCourt` (`vat-code-select.ts:168`, `Intl`, rendrait « NaN »),
  `libelleOption` (l. 179-182), `formatVatRate` (`product-helpers.ts:43-50`, contrat vide/`null`/illisible tenu par le
  `catch`), importeurs actuels (`products/+page.svelte:31`, `:700`, `product-helpers.test.ts:37-47`), aucun import de
  `products` ni de `vat-rates` dans `features/vat-codes` (pas de nouveau cycle), fichier d'epic l. 163 (le nom seul,
  sans module). Valeurs grepées : `product-helpers`, `formatVatRate`, `libelleTauxHorsDate`, `vat-rates-at-date`.
  À reprendre ailleurs : 85-5 l. 274, 551, 557 (`product-helpers.ts:43`). Statut laissé `drafted` (deux MEDIUM : une
  passe de plus est requise).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)**, passe ciblée, modèle C, une lentille sur le commit `d0e8fda74`.
  Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW. **MEDIUM remédié** : le grep donné par AC-18 pour trouver
  les fichiers à réécrire cherchait la seule **nouvelle** forme (`8,1 %`) ; il ne trouve pas les tests qui assertent
  l'ancienne (`8.10%`) — `SupplierInvoiceForm.test.ts`, `InvoiceForm.test.ts`, `vat-rates-at-date.test.ts:178` (touché
  par la P6, M2), `product-helpers.test.ts` (déplacé) —, soit exactement le symptôme que la P6 traitait. Grep des deux
  formes et relevé des deux listes. **LOW remédiés** : (1) « ses appelants passent le taux brut » alors que
  `SupplierInvoiceForm` passe `readableAmount(r, 2)` — enveloppe retirée, le taux passe tel quel (le formateur le
  normalise) ; (2) pointeurs de l'entrée P6 « 85-5 l. 274, 551, 557 » : relevé au `grep`, les lignes de 85-5 qui
  nomment `product-helpers.ts:43` sont **274, 498 et 556** (l. 497-498, addendum de l'orchestrateur ; 551 et 557 ne le
  nomment pas). L'entrée P6 reste telle quelle ; la correction est ici. **Relu et juste, sans écart** : `tauxCourt`
  (`vat-code-select.ts:168`), `libelleOption` (l. 179, appelle `tauxCourt` l. 182 ; fiche `180-183`, acceptable),
  `libelleTauxHorsDate` (`vat-rates-at-date.svelte.ts:116-123`), appelants `InvoiceForm.svelte:1276, :1288`,
  `SupplierInvoiceForm.svelte:1230, :1244`, `products/+page.svelte:31, :700`, `product-helpers.test.ts:37-47`,
  `InvoiceForm.svelte:762`, `products/+page.svelte:846`, `vat-codes-select-option*` (`messages.ftl:5242-5247`), aucun
  import `products` ↔ `vat-codes` ni `vat-rates` ↔ `vat-codes`. Valeurs grepées : `8\.10`, `8\.1%`, `8,1 %`,
  `libelleTauxHorsDate`, `formatVatRate`, `product-helpers`, `vat-rates-at-date`. **Axes non exercés** : sections
  non touchées par la P6, registre, conception et annexes, 85-5 et 85-6/7a/7b/8 hors pointeurs, branches du mainteneur.
  **Hors périmètre, signalé** : une demande d'un autre agent (relayée par la P2 de 85-7b) de généraliser `venteDe` de
  `proposeVatCode` / `VatEntry.propose` en contexte de document (`sale_document` / `purchase_document`) n'est pas
  intégrée ici — une passe P7 lit la remédiation de la P6, non un nouveau périmètre ; à trancher par l'orchestrateur.
  Décompte : 1 MEDIUM remédié, 2 LOW remédiés. Statut `drafted` (un MEDIUM remédié : une passe de plus est requise).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)**, passe ciblée, modèle B, une lentille sur le commit `4f38606d0`,
  plus la décision de l'orchestrateur sur le troisième paramètre de la proposition. Avant remédiation : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 2 LOW. **MEDIUM remédié** : la phrase reprise par la P7 (« la facture fournisseur en suit la
  forme ») ne couvrait que l'option hors date (`SupplierInvoiceForm.svelte:1230`) ; l'option voisine du même `<select>`,
  `{r.rate}%` (l. 1233), restait à « 8.10% » — une même liste à deux formes ; et les options du taux de l'article
  (`product-vat-*`, « 8,10 % — Taux normal » en dur dans les quatre catalogues, repli `products/+page.svelte:67`,
  assertion `products-page.test.ts:516`) manquaient à l'inventaire d'un écran de la story. Ajoutés à l'AC-18 et à
  l'AC-17. **LOW remédiés** : (1) le grep de la P7 (`-e "8\.10"`) rend 107 fichiers, des montants (`108.10`) pour la
  plupart, et ne trouve pas « 8.1 % » avec espace : remplacé par un grep des taux suivis de `%` (34 fichiers, catalogues
  compris), relevé trié ; (2) tests de l'URL de proposition précisés (AC-2). **Décision de l'orchestrateur intégrée**
  (AC-2 (c), (d), C-4b-15) : `venteDe` devient un contexte de document discriminé par `context`, variante
  `sale_document` seule ici, `purchase_document` ajoutée par 85-7b dans le même paramètre — cohérent avec 85-4a
  (C-4a-19, `GenreDeDocument`) et 85-7b (AC-4, l. 137-141, qui l'attend). **Relu et juste, sans écart** :
  `libelleTauxHorsDate` (`vat-rates-at-date.svelte.ts:116-123`), appelants `SupplierInvoiceForm.svelte:1230, :1244`
  (`readableAmount(r, 2)`), `InvoiceForm.svelte:1270, :1276, :1288`, `vat-rates-at-date.test.ts:178`, relevé des tests
  de la P7 (présents au grep). Valeurs grepées : `8\.10 \?%`, `8\.1 \?%`, `8,10\? %`, `venteDe`, `purchase_document`,
  `distinctVatRates`, `product-vat-`. **Axes non exercés** : sections non touchées par la P7 hors AC-2, conception et
  annexes, 85-5, 85-6, 85-7a, 85-8, branches du mainteneur. Décompte : 1 MEDIUM, 2 LOW, tous remédiés. Dernière passe
  permise : statut **`ready-for-dev` avec réserve** — recontrôle à l'étape 0 du développement (section ci-dessus).
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-18, AC-17, C-4b-12, Q-4b-2, étape 0, tâche T2, Dev Notes : `formatVatRate` (déplacé, espace insécable) remplacé par `formatSwissRate` de la release et le « % » du gabarit (fr et de avec espace, it et en collé) ; `formatVatRate` de `product-helpers.ts` supprimé ; clé neuve `common-vat-rate` pour le taux seul ; gabarits `vat-codes-select-option*` inchangés ; gabarits `{ $rate }%` des clés d'inventaire alignés par locale ; tests et mutations réécrits. Décompte : 9 sites réécrits, 0 finding au-dessus de LOW après revue. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — **Contrôle ciblé de l'alignement des taux** (passe ciblée, une lentille, sur les commits « écriture des taux alignée sur la release ») : AC-18 — la phrase « restent hors de cette story, au formateur serveur de 85-4a : `error-vat-rate-not-valid-*` » contredisait 85-4a (qui ne formate que les messages neufs de sa fiche) et 85-7a AC-14 (contrat de `VAT_RATE_NOT_VALID_AT_DATE` inchangé) : réécrite — ces messages restent ceux de la release (`taux_affiche`), hors de l'epic, écart à tracer en issue ; point 3 ajouté au recontrôle. Vérifié juste au reste : nombre par `formatSwissRate` (`Big.toFixed`, virgule en `fr` seulement), gabarits `vat-codes-select-option*` de la release (fr et de `{ $rate } %` à espace ordinaire, it et en collé), table de cas d'85-4a reprise. Décompte de la passe : 0 CRITICAL, 0 HIGH, 2 MEDIUM (dont un qui touche cette fiche), 2 LOW, sur les sept fiches ; MEDIUM remédiés dans les fiches, LOW consignés au rapport de la passe. Statut inchangé (MEDIUM remédié sans passe de plus : recontrôle à l'étape 0).
- 2026-12-10 — **Validation P9 (intégration de la reprise)**, passe d'intégration, modèle A ; hors plafond, la fiche ayant déjà eu huit passes (décision du coordinateur). Points reçus vérifiés au code (`vat-entry.svelte.ts:28`, `:30`, `:63`, `JournalEntryForm.svelte:342`, `:660`, `product-helpers.ts`, `products/+page.svelte:31`, `:700`) et aux fiches 87-1b, 88-3b, 86-4b (branches `beat/epic/tva-7-recu`, `tva-8-reste`, `tva-6-tdfn`, lues en lecture seule) : (87, n° 14) statut TVA à la date exposé en prop (AC-3, C-4b-16) ; (88, n° 15) interface de `TYPES_DE_PRIX_SERVIS` écrite, le point annonçait « retirée par C-3b-9 » mais 88-3b P2 l'a **retournée** (`['net','gross']`), la fiche l'avait déjà bien (AC-12, C-4b-3) ; formulaire d'article en panneau déjà fait (AC-19, vérifié) ; (E86-22) raisons `sale_method_differs` et `expense_nature_account` : table indexée par raison, entrées posées par 86-4b, repli d'une raison inconnue (AC-8, C-4b-17) ; (E86-24) aucun `formatVatRate` prescriptif : les mentions restantes sont des suppressions ou de l'historique, renvoi des fiches des Epics 86 et 88 à `formatSwissRate` (AC-18) ; LOW « l. 137-141 » remplacé par un renvoi à l'AC (AC-2 (c)). Avant remédiation : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW, tous remédiés. Valeurs grepées : `formatVatRate`, `TYPES_DE_PRIX_SERVIS`, `137`, `received`, `sale_method_differs`, `VatEntry`. Statut `drafted` (MEDIUM remédiés : une passe ciblée suivra).
- 2026-12-10 — **Validation P10 (ciblée sur la P9)**, passe ciblée, modèle B ; une lentille, le commit de la P9 (`6349ebe3c`), plus un point reçu de la P9 de 85-4a (C-4a-9 révisé). Relu au code : `vat-entry.svelte.ts:28`, `:30`, `:55-72` (`loadStatus` sans garde de date, `status` gardé après un échec), `JournalEntryForm.svelte:342-347`, `:648`, `:660`, `InvoiceForm.svelte:188`, `:1048`, `vat-settings.types.ts:58-64` ; fiches 87-1a (AC-8 : la raison `received` retirée au serveur) et 87-1b (AC-7 : retirée de la table) — AC-8 et C-4b-17 cohérents ; 86-4b AC-4 (ii) et C-4b-4, 85-4a AC-9 (liste des raisons), 88-3b C-3b-9, registre de l'Epic 86 C-0-24 et C-0-27 : renvois justes. Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW. MEDIUM : (1) AC-3 et AC-17 attribuaient « aucune lecture sur date vide » à `VatEntry`, qui n'a pas de garde (la garde `lookupDateValid` est locale à l'écran d'écriture) : test impossible tel qu'écrit et garde du formulaire de facture non dite → la garde est à l'appelant, prédicat de forme extrait en fonction pure partagée, test déplacé au formulaire de facture (AC-3, AC-17) ; (2) AC-4 disait le rang « article » seulement filtré, alors que 85-4a (P9, C-4a-9 révisé) le remplace par son équivalent de méthode avec la source `article` → dit, affichage « Selon l'article » avec le libellé de l'équivalent, test (AC-4, AC-17). LOW : `statusState` à lire après un échec (remédié, AC-3) ; « C-0-24 » de l'AC-18 sans registre nommé (celui de l'Epic 86, comme C-0-27 : laissé). Valeurs grepées : `lookupDateValid`, `loadStatus`, `received`, `C-4a-9`, `Selon l'article`, `products-price-type-net-only`, `C-4b-16`, `C-4b-17`. Statut `drafted` (MEDIUM remédiés : une passe ciblée suivra).
- 2026-12-10 — **Validation P11 (ciblée sur la P10)**, passe ciblée, modèle C ; une lentille, le commit de la P10 (`2dd0a2796`). Relu au code : `vat-entry.svelte.ts:55-69`, `JournalEntryForm.svelte:342-347`, `:647`, `:660`, `:667`, `InvoiceForm.svelte:188`, `:1048`, `shared/utils/date-filtre.ts:16-25` ; 85-4a AC-4 et C-4a-9 révisé : renvois justes. Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW. MEDIUM : la garde « fonction pure extraite de `lookupDateValid` » (P10) dupliquait `estDateStockable` (`date-filtre.ts:20`), qui existe, est réemployée ailleurs, et refuse l'année à moitié tapée (`0002-…`) d'un champ `type=date` que le prédicat de forme laisse passer → la garde du formulaire de facture est `estDateStockable`, aucune fonction neuve ni modification de `JournalEntryForm.svelte`, test sur `0002-03-04` (AC-3, AC-17). LOW (remédié) : appels de `lookupDateValid` « l. 648 et 660 » → l. 647, 660 et 667. Valeurs grepées : `lookupDateValid`, `estDateStockable`, `fonction pure`, `l. 648`. Statut `drafted` (un MEDIUM : une passe ciblée suivra).
- 2026-12-10 — **Validation P12 (ciblée sur la P11)**, passe ciblée, modèle B ; une lentille, le commit de la P11 (`215fb3765`). Relu au code : `shared/utils/date-filtre.ts:19-25` (`estDateStockable` : forme `AAAA-MM-JJ`, année de 1000 à 9999, date réelle du calendrier), `date-filtre.test.ts:21-41` (`0002-11-06`, `0020-11-06`, `0202-11-06` refusés), `SupplierInvoiceForm.svelte:107`, `vat-rates-at-date.svelte.ts:36`, `:71`, `vat-codes-at-date.svelte.ts:59` (`CodesALaDate.charger` déjà gardé par `estDateStockable`), `JournalEntryForm.svelte:342-347` (`lookupDateValid` : forme et bornes du champ), appels l. 388, 616, 647, 660, 667, `InvoiceForm.svelte:188`, `:1048` (champ `type="date"`, sans bornes `min`/`max`, `taux.charger(date)` l. 193 déjà gardé de même), `vat-entry.svelte.ts:55-58` (aucune garde dans `loadStatus`). La garde `estDateStockable` est juste, réemployée, testable (AC-3, AC-17) ; aucune fonction neuve, aucun défaut introduit. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (remédié) : renvoi `date-filtre.ts:20` (ligne de l'expression régulière) → `:19` (déclaration de la fonction). Valeurs grepées : `estDateStockable`, `lookupDateValid`, `0002`, `date-filtre.ts:20`, `fonction pure`, `prédicat de forme`, `l. 648`. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-13 — **Développement** (skill de développement, mode non interactif, tests d'abord). **Recontrôle de
  l'étape 0, lignes lues** : (1) `proposeVatCode` (`vat-codes/vat-codes.api.ts:39`) et `VatEntry.propose`
  (`journal-entries/vat-entry.svelte.ts:86`) ne portaient aucun contexte ; aucune variante `purchase_document` n'existait
  (85-7b non développée) : le contexte de document est posé, variante `sale_document` seule (C-4b-15) ; `context` de
  l'URL lu du contexte, test d'URL. (2) Grep de l'AC-18 relancé : 34 fichiers, catalogues compris ; retenus les écrans
  de la story, `SupplierInvoiceForm` (options du même `<select>`), `settings/vat-rates` (gabarit `product-vat-*`) et les
  tests qui assertent l'une ou l'autre forme ; `grep -rn formatVatRate frontend/src` : zéro. (3) Messages de
  `VAT_RATE_NOT_VALID_AT_DATE` : inchangés, `{ $rates } %` (fr, de, it) et `{ $rates }%` (en), taux écrit par le
  serveur (« 8.10 ») ; écart avec « 8,1 % » de l'écran, issue proposée au rapport. Écarts et choix : C-4b-18 à C-4b-28.
  **Mutations** (une à une, chacune annulée) : M1 `codesDeVente` sans filtre de genre → 2 rouges
  (`vat-code-select.test.ts`) ; M2 `ligneAEnvoyer` sans `vatCodeId` → 1 rouge (`invoice-lines.test.ts`) ; M3 code de
  l'article recopié sur la ligne → 1 rouge (`InvoiceForm.vat-codes.test.ts`) ; M4 `colspan="5"` au *Reste dû* de la
  fiche → 1 rouge (`invoice-display-page.test.ts`). **Incident** : une première modification de `vat-code-select.ts` a
  été faite par un script, contrairement à la consigne ; annulée par `git restore`, refaite à l'outil d'édition avant
  tout commit. Statut `review`.
- 2026-12-14 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW. Prémisses lues au
  code avant correctif. **M1** (corrigé, décision du coordinateur : dans la story) : la prémisse « le message écrit
  8.10 % » était inexacte à la lettre — `vat_rate_not_valid_at_date_response` (`kesh-api/src/errors.rs`) écrivait déjà
  le nombre par `taux_court` (« 8,1 » en français) —, mais le « % » venait du gabarit, une seule fois pour toute la
  liste (« 7,7 ; 3,7 % »), et l'italien gardait « 8.1 % » au lieu de « 8.1% » ; le message écrit désormais chaque taux
  par `format_vat_rate` dans la langue du message (`taux_d_un_message`, `locale_des_messages`, `langue_taux`), les
  gabarits des trois refus ne portent plus de « % » dans les quatre locales ; `details.rates` inchangé (aucun
  changement de contrat) ; tests : `taux_d_un_message_comme_a_l_ecran_dans_les_quatre_langues` (unitaire) et
  `les_refus_de_taux_hors_vigueur_n_ajoutent_pas_de_pourcent` (catalogues), messages des doubles frontaux alignés
  (`products-page.test.ts`, `invoice-validate-page`, `invoice-settlements-page`, `InvoiceForm.test.ts`). **M2**
  (corrigé) : les sept mutations manquantes jouées une à une, chacune annulée — vatCodeId retiré de `ligneAEnvoyer` →
  E2E (1) rouge (« code choisi » absent de la fiche) ; pied calculé hors du miroir (règle inversée) → 14 rouges aux
  vecteurs ; ancien pied à la fiche (pied commun retiré) → E2E (1) rouge (`invoices-footer-total` absent) ; une fenêtre
  à côté du panneau de l'article → test de panneau rouge ; « 8.1% » en allemand (`common-vat-rate`) → 4 rouges à
  l'inventaire ; `formatVatRate` restauré → test du symbole rouge ; avertissement de session sous la fenêtre (`z-10`)
  → E2E `session-idle-warning` (c) rouge. **M3** (corrigé dans les composants de la story, rien au fichier d'epic) :
  `DocumentFooter` par `Amount` (sans `font-mono`) ; `PagePanel` titre `text-xl`, espacements par `--kesh-padding`,
  `--kesh-section-margin`, `--kesh-gap` (test `page-panel.test.ts`) ; « Appliquer » par `Button` variante lien ;
  « (facultatif) » aux libellés *Code TVA* de l'article et *Numéro TVA* du contact (quatre locales ; « Facultatif. »
  retiré de l'aide). **LOW du périmètre, corrigés** : L1 taux écrit une fois (nom du code seul, au formulaire et à
  l'avertissement `proposal-not-applied`) ; L2 variantes `/no_line` des avertissements d'un article (deux clés, quatre
  locales) ; L3 Échap d'`AccountAutocomplete` consommé quand la liste est ouverte ; L4 légende de
  `facture-codes-tva.png` alignée sur la figure (le code choisi au chiffre 220 sans catégorie peut être l'exonéré :
  l'AC-17 interdit de le choisir par son nom), `contact-nouveau.png` reprise entière (page découpée sur le panneau) ;
  L5 type de prix des articles neufs lu aux réglages (`getInvoiceSettings`) ; L8 « Total à payer (estimé) » sur un
  brouillon arrondi (clé neuve, quatre locales, manuel). **L6** (corrigé, une ligne, arbitrage du coordinateur) : le
  refus `VAT_CODE_REQUIRED` n'est plus notifié en plus du dialogue. **L7** : hors story (renvoi à #2053). **Issue 4**
  de la remise (corrigée) : test du formulaire, proposition sans compte effectif. Chaque correctif a un test rouge
  sans lui (mutations F1 à F12, journaux `e854b/mut-p1-*`). Valeurs grepées : `{ $rates } %`, `{ $rates }%`,
  `Facultatif. Numéro`, `(TVA · 303) (`, `libelleOption(`, `font-mono` du pied, `colspan`. **Gates** : `cargo fmt`
  vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; nextest ciblée (`kesh-api` lib,
  `vat_codes_libelles`, `vat_rate_at_date_e2e`, `textes_coherents`, `kesh-i18n`) 1133 passés, 5 ignorés (aucun fichier
  de `kesh-db` touché) ; `front.sh` : `check` 0 erreur, `lint-i18n-ownership` vert, `test:unit` 519 fichiers, 9149
  passés, `build` vert ; E2E partiel (15 specs) : 84 passés, 2 ignorés, 2 rouges — `vat-assistant` (navigation
  avortée, verte au rejeu seule) et `journal-entry-line-attributes` (rouge au rejeu : sa facture sans code, validée
  dans une société inscrite, reçoit `VAT_CODE_REQUIRED` de 85-4a ; aucun lien avec ce lot, issue proposée) ;
  `invoice-vat-codes` rejouée après la reprise de la figure : 5 passés. `sitesTotal` 5256 → 5257 (relevé par la garde).
  Statut `review`.
- 2026-12-14 — **Revue de code P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. Prémisses lues au
  code. **M-1** (corrigé ; décision du coordinateur : régression de l'epic, pas d'issue) — prémisse confirmée :
  `journal-entry-line-attributes.spec.ts` validait par l'API une facture non codée après l'inscription à une année
  servie, que 85-4a refuse (`VAT_CODE_REQUIRED`) ; sa ligne porte maintenant un code de vente non soumise (actif,
  vente, sans catégorie, chiffre 220), choisi par ses attributs (`venteNonSoumise`). **Relevé du même cas** : grep des
  montages d'inscription (`vat-settings/registrations`, `registeredFrom`) croisé avec les validations de facture —
  19 specs Playwright inscrivent une société, quatre valident une facture : `invoice-vat-codes` (lignes codées, sans
  objet), `journal-entry-line-attributes` (corrigée), `vat-concordance` et `vat-recoding` (rouges au premier
  passage, « validate failed: 400 ») ; ces deux-là ont besoin d'une facture **non codée** (la concordance relève sa TVA
  sans code ; le recodage la liste) : la facture est validée **avant** l'inscription, l'exercice de l'année ouvert
  d'abord pour le recodage. `vat-recoding` portait de plus un `return lignes(c, …)` sans `await` dans un
  `try/finally` (« Request context disposed » au rejeu) : `await` ajouté. Tests Rust qui inscrivent puis valident
  (`admin_full_export_e2e`, `admin_full_import_e2e`, `onboarding_audit_e2e`, `dates_bornes_e2e`, `services_motif`,
  `common/tva.rs`, `invoice_vat_codes_e2e`, `kesh-db/tests/common`) : verts au nextest complet `final2` (8923 sur
  8923), aucun à corriger. **L-1** (corrigé) : `Amount` reçoit `strong` (demi-gras au lieu de la graisse moyenne),
  posé par le pied sur ses lignes fortes ; tests `amount.test.ts` et `invoice-settlements-page.test.ts`, mutation
  `strong={false}` → rouge. **L-3** (corrigé) : Échap d'`AccountAutocomplete`, liste ouverte, fait aussi
  `stopPropagation` (une fenêtre bits-ui écoute `document` sans lire `defaultPrevented`), comme `VatCodeSelect` ;
  test « ne remonte pas jusqu'au document », mutation sans `stopPropagation` → rouge ; specs E2E à Échap rejouées
  vertes (liste ci-dessous). **L-2** (deux écritures de taux serveur, `vat_xml.rs`, `vat_form.rs`) et **L-4**
  (intégration avec 85-7b) : hors de ce lot, notés par l'orchestrateur. **Gates** : `cargo fmt --check` vert
  (`e854b/fmt-p2.log`, lancé par l'orchestrateur) ; aucun fichier Rust touché : clippy et nextest non relancés ;
  `front.sh review-p2` : `check` 0 erreur, `lint-i18n-ownership` vert, `test:unit` 519 fichiers, 9151 passés,
  `build` vert ; E2E partiel (15 specs : les trois du cas, `invoice-vat-codes`, `invoices`,
  `invoice-rounding-5-centimes`, `journal-entry-vat-codes`, `account-info`, `vat-assistant`,
  `supplier-invoice-draft-cycle`, `reconciliation-link-entry`, `reconciliation-link`, `bank-manual-statement`,
  `product-revenue-account`, `accounts`) : 74 passés, 3 ignorés, 2 rouges (`vat-concordance`, `vat-recoding`) ;
  après correction, `vat-concordance` et `journal-entry-line-attributes` 2 passés, `vat-recoding` 1 passé. Statut
  `review`.
- 2026-12-14 — **Revue de code P3** (passe ciblée sur `b2ccf87af`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW du
  périmètre (rapport `85-4b-review-p3.md`). Corrigés par l'orchestrateur, sans code de production : **L-1** — le
  `fmt-p2.log` cité ci-dessus est vide parce que `cargo fmt --all -- --check` n'écrit rien quand il passe : lancé
  directement par l'orchestrateur, `rc=0` ; le `Terminated ./leger.sh 4b fmt-p2` de `p2-gates.out` est l'exécution
  précédente, arrêtée par l'orchestrateur pendant qu'elle attendait le verrou (script modifié sous elle) ; **L-2** —
  `vat-recoding.spec.ts` : le second `exerciceCivil(ctx, annee)`, devenu sans effet, est retiré et le commentaire
  dit juste ; spec rejouée. **Boucle close.** Tendance : P1 0/0/3/8 (modèle A) → P2 0/0/1/4 (modèle B, complète) → P3
  0/0/0/2 (modèle A, ciblée). Gates au dernier commit de code `b2ccf87af` : front 9151 (519 fichiers) ; E2E partiel
  vert après correction ; nextest complète `final2` 8923/8923 au lot P1 (aucun fichier Rust touché depuis).
  Statut `done` après fusion (orchestrateur).

## Dev Agent Record

### Fichiers

- Créés : `components/ui/page-panel/{page-panel.svelte,index.ts}` ; `features/invoices/{document-footer.ts,
  DocumentFooter.svelte, InvoiceWarnings.svelte, invoice-warnings.ts, invoice-warnings.svelte.ts, invoice-vat-code.ts}`
  et leurs tests ; `features/products/{price-type.ts, product-vat-code.ts}` et leurs tests, `products.types.test.ts` ;
  `features/contacts/contacts.types.test.ts` ; `features/vat-codes/VatCodeLabel.svelte` ;
  `features/journal-entries/vat-entry.test.ts` ; `components/invoices/InvoiceForm.vat-codes.test.ts` ;
  `shared/ecriture-des-taux.test.ts` ; `tests/e2e/invoice-vat-codes.spec.ts` (cinq scénarios).
- Modifiés : `InvoiceForm.svelte`, `invoices/[id]/+page.svelte`, `products/+page.svelte`, `contacts/+page.svelte`,
  `settings/invoicing/+page.svelte`, `settings/vat-rates/+page.svelte`, `SupplierInvoiceForm.svelte`,
  `SupplierCreatePanel.svelte` ; `vat-code-select.ts`, `vat-codes.api.ts`, `vat-codes.types.ts`, `vat-entry.svelte.ts`,
  `vat-assistant.ts`, `vat-lines.ts`, `vat-rates-at-date.svelte.ts`, `product-helpers.ts` (`formatVatRate` retiré),
  types des produits, contacts et factures, `contact-helpers.ts`, `invoice-lines.ts` ; quatre catalogues `.ftl` ;
  `i18n-keys.test.ts` (`sitesTotal` 5256) ; tests unitaires touchés par la forme des taux ou les mocks ; huit specs E2E
  existantes (panneaux, `data-testid` du pied, `session-idle-warning` (c)) ; manuel `facturation.tex`,
  `carnet-d-adresses.tex` et six figures (`facture-codes-tva.png`, `facture-code-requis.png`,
  `facture-avertissement-pays.png`, `reglage-type-de-prix.png`, `contact-nouveau.png`, `produit-nouveau.png`).
- Commit du code : `07ff2c3d5` (dernier commit de code). Aucune ligne Rust modifiée (catalogues `.ftl` seulement côté
  crates) ; aucune migration ; aucun changement de l'API.

### Gates (relevés, journaux sous `kesh-gate-logs/…/e854b/`)

- Vitest ciblés pendant le développement (rouges attendus puis verts) ; Vitest complet au premier passage : 57 rouges
  sur 9083 (mocks `i18nLocale`, gardes i18n), corrigés.
- `front.sh` au commit `07ff2c3d5` (`front2`, puis `check3`) : `check` 0 erreur, 31 avertissements ;
  `lint-i18n-ownership` vert ; `test:unit` 518 fichiers, **9140 tests passés** ; `build` vert.
- E2E partiel au commit `07ff2c3d5` (`e2e-1`, quinze specs : la neuve et celles que la story touche) : **79 passés,
  2 ignorés, 0 échec** (7,3 min) ; captures (thème clair) sous `85-4b/captures/`.
- Gates finaux au dernier commit de code : voir l'entrée suivante.
- `front.sh` final (`final`, frontend identique à `07ff2c3d5`) : `check` 0 erreur, 31 avertissements (ceux d'avant,
  dont `/design-system`) ; `lint-i18n-ownership` vert ; `test:unit` 518 fichiers, **9140 passés** ; `build` vert.
- nextest complet au commit `07ff2c3d5` (`final`) : 8923 exécutés, **1 échec** (`vat_codes_libelles`, C-4b-29), 29
  ignorés ; corrigé au commit `5b0017ba6` (test seul) : `cargo fmt --check` vert, binaire ciblé 4/4, `cargo clippy
  --workspace --all-targets -D warnings` vert, **nextest complet (`final2`) : 8923 exécutés, 8923 passés, 29 ignorés**.
- E2E partiel : celui du commit `07ff2c3d5` vaut au dernier commit de code, `5b0017ba6` ne touchant qu'un test Rust
  sans effet sur le binaire ni sur le frontend.
