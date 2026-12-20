# Story 85-7b : Factures fournisseur codées — l'écran

Status: done

Epic 85 « Les documents codés » (TVA-5, story 5.5 de la conception, côté écran). Aucune migration, aucune règle
serveur neuve : l'écran montre et envoie ce que 85-7a sert.

## Story

En tant que **comptable**,
je veux **saisir une facture fournisseur ligne par ligne avec son code TVA, en HT ou en TTC selon la convention de la
pièce, et la TVA écrite sur la pièce, en voyant tout de suite la part déductible et les écarts**,
afin que **l'impôt préalable que je déduis soit celui de la pièce, et que je sache ce que la validation écrira**.

## Contexte

- **Serveur (85-7a, relu aux validations P3 et P4 de cette fiche, état après sa P8 : `ebf3c803e`)** :
  - requête (lignes) : `vatCodeId`, `vatAmount` (≥ 0, au centime),
    `declaredBaseAmount` (> 0) ; **absent, la TVA retenue est l'attendue ; 0 saisi, c'est une TVA facturée nulle**
    (85-7a AC-5, C-7a-19) ; `vatRate` reste **requis** ; pièce : `pricesIncludeVat` (absent à la création :
    convention de l'année de la date ; absent au `PUT` : valeur du brouillon gardée, jamais recopiée de l'année — 85-7a
    AC-1) ;
  - réponse : par ligne `vatCodeId`, `vatAmount`, `declaredBaseAmount`, `lineTotal` (montant saisi, net ou brut),
    `lineNet`, `lineVat`, `lineGross`, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` (85-7a AC-16) ; sur les
    réponses d'écriture seulement, `vatCodeSource` et `acquisitionCodeId` (proposition d'acquisition, **jamais posée** :
    85-7a AC-3) ; pièce : `pricesIncludeVat`, `supplierVatNumber` (lu au contact à la lecture, absent sinon : 85-7a
    AC-13) ; `warnings` (`{ code, line?, details }`) sur `POST`, `PUT`, complétion et validation — **aucun `GET` ne les
    rend** ;
  - **trois formes de ligne** (85-7a AC-2) : *ordinaire* ; *d'acquisition* (code de genre `acquisition` : TVA 0,
    brut = montant facturé, `vat_rate = 0`) ; *de TVA seule* (reconnue **par la seule présence** de
    `declaredBaseAmount` : `quantity = 1`, `unitPrice = lineTotal` = montant de la TVA, `vatRate = 0`, sans
    `vatAmount`, code de genre `purchase`) ;
  - proposition (85-7a AC-3, C-7a-15) : à l'enregistrement, pour une ligne sans code ; route
    `GET /vat-codes/proposal?context=purchase_document&accountId=&date=` **égale à l'enregistrement** (filtre de genre :
    seules les lignes ordinaires admises, genre `purchase`, juridiction `CH` ; un défaut de compte d'acquisition, de
    vente, de correction ou étranger est sauté) ; une proposition **incompatible avec le taux envoyé n'est pas posée**
    (avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED`, `details { proposedVatCodeId, source, sent, codeRate }`) ; une ligne
    de TVA seule n'est **jamais** proposée ;
  - refus à l'**enregistrement** (`POST`, `PUT`, complétion) : `VAT_CODE_NOT_FOUND` (`details.line`, position),
    `VAT_RATE_NOT_VALID_AT_DATE` (ligne sans code, ou code sans taux à la date ; `details { date, rates, basis }` —
    **sans numéro de ligne**, `crates/kesh-api/src/errors.rs:3604-3661`), `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`,
    `SUPPLIER_LINE_VAT_NOT_ALLOWED` (`vatAmount` sur une acquisition ou une TVA seule), `VALIDATION_ERROR` (TVA seule à
    `vatRate` ≠ 0, à `quantity` ≠ 1 ou à `unitPrice` ≠ `lineTotal`), `AMOUNT_MISMATCH` (complétion, jugé **après** les
    refus de code et de taux, sur le Σ brut : 85-7a C-7a-13) ;
  - refus à la **validation** (fiche) : `VAT_CODE_REQUIRED` (`details.lines[] = { position, proposedVatCodeId,
    proposedSource }`, forme de 85-4a), `SUPPLIER_LINE_VAT_CODE_KIND` (`details { line, kind, jurisdiction }`),
    `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`
    (`details.line` = position de la ligne de la pièce, 85-7a AC-6), `VAT_RATE_NOT_VALID_AT_DATE` (brouillon antérieur),
    `VAT_ACQUISITION_RATE_MISSING` (`details { line, vatCodeId, date }`, 85-7a AC-8), refus du compte de TVA de mauvais
    rôle (`400 SUPPLIER_VAT_ACCOUNT_INVALID`, `details { role: "VatRecoverable" | "VatPayable", setting: "vatRecoverable" | "vatPayable", reason: "wrong_role" }`,
    valeurs d'`AccountRole` et codes de réglage, 85-7a P8) ou absent (`400 CONFIGURATION_REQUIRED`, existant, **sans
    `details`** : la réponse ne nomme pas le compte manquant) (85-7a AC-17, C-7a-20), `409 VAT_PERIOD_FILED` ; dévalidation : `409
    VAT_RETURN_FROZEN` ;
  - avertissements : `VAT_AMOUNT_DEVIATION` (de ligne, et de groupe à la validation), `VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_DOCUMENT_NOT_CODED` (`reason`, rendue par le
    prédicat unique de 85-4a ; **avec `details.uncountedLines: [ { position, form: "acquisition" | "vat_only" } ]`**
    quand la pièce porte une telle ligne en année non servie : 85-7a AC-10, C-7a-20) ;
  - **le serveur n'a pas de refus « ligne de TVA seule sans valeur déclarée »** : le refus
    `SUPPLIER_LINE_DECLARED_BASE_REQUIRED` a été retiré de 85-7a (C-7a-3) — sans `declaredBaseAmount`, la ligne est
    une ligne ordinaire. **Le garde est de cet écran** (AC-9).
- **Écrans, relevés au code** :
  - **un seul formulaire**, `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte` (1498 lignes),
    employé par la **création** et la **complétion d'une pièce importée** (`routes/(app)/supplier-invoices/new/+page.svelte`,
    `?document=<id>` : `save` l. 176-180 appelle `completeImport` ou `createSupplierInvoice`, puis
    `goto('/supplier-invoices/{id}')`) et par l'**édition d'un brouillon** (`[id]/edit/+page.svelte`, `PUT`, puis
    `goto` l. 168). `features/imported-supplier-invoices/` ne porte **aucun formulaire** (liste des documents, aperçu,
    client d'API) : la complétion a déjà son composant commun (30-2b, C-30-2-11). **Relevé de P7 (point reçu des
    Epics 87 et 85-4b)** : la page d'import ne fait que lier (`supplier-invoices/import/+page.svelte:585`,
    `href=/supplier-invoices/new?document=<id>`) ; `new/+page.svelte` monte `SupplierInvoiceForm` deux fois, avec
    `document={doc}` (l. 278-283) ou `document={null}` (l. 292-297) ; `SupplierInvoiceForm` n'est importé que par
    `new` et `[id]/edit` : **tout ce que cette story ajoute au formulaire vaut donc, sans second site, pour la
    complétion** (AC-15) ; 87-1b y monte son avis (« reçu », au niveau du champ de date) et reçoit le statut à la date
    que 85-4b expose en prop, sans que cette story l'expose elle-même (C-7b-12) ;
  - lignes : grille de douze colonnes par ligne (`SupplierInvoiceForm.svelte:1186-1297`), indexées **par rang**
    (`{#each fLines as line, idx (idx)}`) ; taux par un `<select>` (options `0%`, taux hors date marqués, `{r.rate}%`,
    l. 1219-1235) ; `emptyLine()` pose `vatRate: '0'` (`supplier-invoice-form.ts:38`) ; erreur serveur d'une ligne par
    `lineServerError` (`index = e.line − 1`, l. 678) ;
  - total vivant : `sumTtc` (`supplier-invoice-form.ts:93`, Σ `line_total + line_vat_amount`) et `amountMismatch`
    (l. 118 : comparaison au montant du QR) ; **ce n'est pas `SupplierInvoiceTotal.svelte`**, qui est un composant de
    la **fiche** (TTC exact et avertissement sous le centime, `[id]/+page.svelte:912`) ;
  - fiche `routes/(app)/supplier-invoices/[id]/+page.svelte` : tableau des lignes (l. 1155-1188, colonnes « HT »,
    « TVA » `{line.vatRate}%`, « Total HT » = `lineTotal`) ; validation par le dialogue `confirmValidate` (l. 537-560 :
    un refus n'y affiche que `err.message`) ;
  - sélecteur unique `features/vat-codes/VatCodeSelect.svelte` (81-1d) : il **groupe** par genre sans filtrer
    (`GENRES_PAR_TYPE_DE_COMPTE`, `vat-code-select.ts:25` : `Expense` → `purchase`, `acquisition`, **`correction`** en
    tête ; les autres sous « Autres codes… ») ; `acquisitionEnTete` (83-4a) ; `ProvenanceDuCode` ;
  - orchestration TVA d'un formulaire : `journal-entries/vat-entry.svelte.ts` (`VatEntry` : statut de la date par
    `getVatStatus` — dont `setting.pricesIncludeVat` —, codes à la date `CodesALaDate`, propositions par
    `propose(uid, accountId, date, apply)` rendant `acquisitionCodeId`, séquences, `track`/`inflight`) ; prédicat
    d'affichage du champ de code `showVatCodeField` (`vat-codes/vat-code-visibility.ts:36`) ; client
    `proposeVatCode(accountId, date)` (`vat-codes/vat-codes.api.ts:39`), que 85-4b AC-2 (c) étend pour la vente ;
  - miroirs déjà écrits, **à réutiliser** : `lineVatAmount` (`journal-entries/vat-amount.ts:26`), `scinderTva` et
    `tvaAttendue` (`journal-entries/vat-lines.ts:304`, `:313`, parité avec `scinder_tva` et `tva_attendue`),
    `isPartlyDeductible` (`:89`) ; **aucun** miroir de `vat_from_gross` (`kesh-core/src/accounting/vat.rs:83`) n'existe
    à l'écran ;
  - de 85-4b : `codesDeVente` et la constante de juridiction (AC-1), `VatCodeLabel.svelte` (AC-10), table des
    avertissements `features/invoices/invoice-warnings.ts` et mécanisme `invoice-warnings.svelte.ts`
    (`retenir`/`prendre` par clé de pièce) avec `InvoiceWarnings.svelte` (AC-8), `formatVatNumber` (AC-11), **écriture
    des taux** (AC-18, C-4b-12 : `formatSwissRate(rate, locale)` de la release et la clé `common-vat-rate` ; fichier
    d'epic, § « Écriture des taux » ; aucun `formatVatRate` frontend).
- Recoupement : Epic 101 (101-3, liste des factures fournisseur : état d'erreur) — fichier différent de ce que cette
  story touche ; le second arrivé résout et garde les deux intentions.

## Acceptance Criteria

### Convention, champ visible

1. **AC-1** — **Prix de la pièce : HT / TTC**, en tête du formulaire, avec une phrase d'aide qui dit le sens des
   montants de ligne (« montants hors taxe, la TVA s'ajoute » / « montants TVA comprise, la TVA est extraite »).
   **Ce qui s'affiche est ce qui part** (C-7b-4) : le formulaire envoie **toujours** `pricesIncludeVat`, création,
   complétion et édition. Valeur affichée : **création et complétion** — la convention de l'année de la date de la
   pièce, lue par le statut de `VatEntry` (`status.setting.pricesIncludeVat` ; `false` sans réglage ou hors
   assujettissement), **suivie au changement de date tant que l'utilisateur n'a pas touché la bascule** ; statut en vol :
   l'envoi l'attend (`inflight`, comme les propositions) ; statut en échec : HT, avec la phrase « convention de l'année
   non lue : vérifiez » sous la bascule ; **édition** — la valeur du brouillon relu, **jamais** recopiée de l'année,
   même si la date change d'année (85-7a AC-1). Les libellés suivent la bascule (« Prix HT » / « Prix TTC »,
   placeholder du prix compris). Une pièce sans date encore saisie (complétion d'un QR) montre HT, marqué « selon la
   date », et se relit dès la date saisie.
2. **AC-2** — **Champ de code visible** : la colonne *Code* suit `showVatCodeField` (inscription de la date de la pièce
   par `VatEntry.registration`, codes par `VatEntry.codes`, chargés à la date de la pièce — **une instance de
   `VatEntry` par formulaire**, réemployée, non recopiée) : jamais pour une société non inscrite à la date sans code
   porté ; toujours si une ligne porte un code. Une société non assujettie voit le formulaire d'avant, plus la bascule
   et la *TVA facturée*. **L'écran ne recalcule pas le prédicat « année servie »** (85-4a, une seule définition, au
   serveur ; règle transversale du fichier d'epic) : une année non servie se dit par `VAT_DOCUMENT_NOT_CODED`, rendu par
   la réponse et montré par l'AC-12 (C-7b-8) ; les explications de l'acquisition et de la TVA seule (AC-8, AC-9) le
   rappellent en une phrase (« si l'année n'est pas comptée par ce décompte, la ligne s'écrit comme une charge
   ordinaire : l'avertissement le dira, en nommant la ligne » : `details.uncountedLines`, AC-12).

### Les lignes

3. **AC-3** — **Codes offerts** : une fonction unique `codesDAchat(codes)` dans `features/vat-codes/vat-code-select.ts`,
   **à côté de `codesDeVente`** (85-4b AC-1), testée : genre `purchase` ou `acquisition`, juridiction suisse par **la
   même constante** que `codesDeVente` (aucun littéral `'CH'` de plus), **sans filtre d'activité ni de méthode** (le
   sélecteur le fait ; une valeur portée inactive doit rester dans la liste reçue, comme 85-4b AC-1). Seule liste passée
   à `VatCodeSelect` par les lignes ; une ligne de **TVA seule** reçoit la même fonction avec son paramètre de forme
   (`codesDAchat(codes, { tvaSeule: true })` : genre `purchase` seul, comme la forme `Ordinaire` du serveur) — pas une
   seconde fonction de filtre.
   Raison : `GENRES_PAR_TYPE_DE_COMPTE.Expense` met `correction` en tête, et le serveur refuse tout autre genre ou
   juridiction (`SUPPLIER_LINE_VAT_CODE_KIND`, 85-7a AC-6, C-7a-10). Aucun nom de code du jeu suisse : genre et
   juridiction seulement.
4. **AC-4** — **Proposition visible, avant l'enregistrement** (patron de 85-4b AC-4). Chaque ligne reçoit un
   **identifiant d'écran stable** (`_uid`, nombre, jamais envoyé) : les propositions se rangent par `_uid`, jamais par
   rang (une ligne supprimée décale les rangs). À l'ajout d'une ligne ordinaire, au choix ou au changement de son
   compte de charge, au changement de date de la pièce, et à l'ouverture d'un brouillon pour ses lignes ordinaires
   **sans code**, l'écran appelle `VatEntry.propose` avec la requête **`context=purchase_document`** (une extension
   rétrocompatible de `proposeVatCode` et de `VatEntry.propose`, **dans le même troisième paramètre que celui de 85-4b
   AC-2 (c)** — depuis sa validation P8 (C-4b-15), un **contexte de document discriminé** par `context`, dont 85-4b ne déclare que la
   variante de vente `{ context: 'sale_document', productId? }` : cette story y ajoute
   `| { context: 'purchase_document' }`, sans second paramètre ni changement de signature ; à l'étape 0, relire son état
   (si 85-4b est développée sous l'ancienne forme `venteDe`, la convertir comme le dit C-4b-15, tests de 85-4b adaptés
   à la forme et verts) ; `purchase_document` : `accountId`
   requis, jamais `productId` ; sans contexte, la requête actuelle inchangée) — pour que la proposition montrée soit celle de
   l'enregistrement (85-7a AC-3) ; sans compte ou sans date, rien ; **jamais pour une ligne de TVA seule** (85-7a
   C-7a-15). Le code rendu se place avec sa **provenance** (`account`, `equivalence`) **à la condition du serveur**
   (C-7a-15, C-4b-11) : le taux du code à la date (`atDate.rate`, 0 sans catégorie) égale le taux de la ligne, ou la
   catégorie du code n'a aucun taux à la date ; sinon « Proposé : { $label } — non appliqué : le taux de la ligne
   diffère » et un bouton **Appliquer** (le code devient choisi, le taux suit l'AC-5). `acquisitionCodeId` est passé à
   `acquisitionEnTete` du sélecteur : en tête de son groupe, **jamais choisi d'office** (« un appariement propose, il
   ne crée jamais »). Un code **choisi** n'est jamais remplacé ; un code proposé et non choisi se re-propose quand le
   compte ou la date changent ; échec ou absence : champ vide, sans message. **Ce qui part** : le code affiché (proposé
   et placé, ou choisi) part en `vatCodeId` ; une colonne vide part en `null` (le serveur propose selon la même règle
   et le dit par `VAT_CODE_PROPOSAL_NOT_APPLIED`, AC-12). L'envoi attend les propositions en vol.
5. **AC-5** — **Taux et ce qui part, par forme de ligne** (la règle de 85-7a AC-4, que l'écran applique pour ne pas
   provoquer d'avertissement parasite) :
   - ligne **ordinaire codée** : taux du code à la date (`atDate.rate`, 0 sans catégorie), **en lecture seule**, envoyé
     tel quel ; **exception** : catégorie du code sans taux à la date (`rateCategory` posée, `atDate.rate` nul) → le
     `<select>` actuel reste saisissable et `VAT_RATE_MISSING_AT_DATE` viendra du serveur ; liste des codes non chargée :
     taux de la ligne gardé, en lecture seule ;
   - ligne **sans code** : le `<select>` actuel, avec la marque des taux hors date (tva1-2b) ; le serveur juge le taux
     contre la liste datée (`VAT_RATE_NOT_VALID_AT_DATE`, AC-14) ;
   - ligne **d'acquisition** : `vatRate` envoyé **`0`** ; l'écran montre le taux du code à la date comme « taux de
     l'impôt sur les acquisitions » (lecture seule) ; code sans taux à la date : la ligne le signale (la validation
     refusera `VAT_ACQUISITION_RATE_MISSING`) ; ce taux et ce signal, qui n'ont de sens qu'en année effective, sont dans
     un élément à `data-testid="supplier-line-acquisition-rate"` (inventaire de C-7b-13, validation P11) ;
   - ligne **de TVA seule** : `vatRate` envoyé `0`, aucun champ de taux.
   Les taux affichés (options du `<select>`, `0%` compris) passent par `formatSwissRate` et le gabarit `common-vat-rate` (AC-13).
6. **AC-6** — **TVA facturée** (ligne ordinaire seulement ; C-7b-1). Champ facultatif : **vide**, il montre la TVA
   attendue en indication (« attendue : … », par le miroir : `lineVatAmount(net, taux)` en HT, `vatFromGross(brut,
   taux)` en TTC) et **n'envoie rien** (`vatAmount` absent : le serveur retient l'attendue, 85-7a C-7a-2) ; **saisi**,
   il part en `vatAmount` (lu et refusé comme le prix : `amountEntryProblem`, au centime). **Vide et 0 sont deux
   choses** (85-7a AC-5, C-7a-19) : un champ vide ne part pas (la TVA attendue est retenue) ; un **0 saisi part en
   `vatAmount: "0"`** — une TVA facturée nulle : la pièce ne porte pas de TVA, aucune déduction, net = brut en TTC —
   et le miroir retient 0 comme le serveur (Q-7b-2) ; aucun test de vérité sur la chaîne (« 0 » n'est pas « absent »).
   Un écart de plus d'un centime avec l'attendue (`|saisie − attendue| > 0,01`, miroir de `tolerance_tva(1)`), le 0
   saisi sur une ligne à taux non nul compris, est **signalé sous la ligne**, jamais bloquant (« TVA saisie 0,00,
   attendue 8,10 : juste si la pièce n'a pas de TVA, sinon corrigez »). En TTC, une TVA saisie ≥ brut est signalée sous la ligne et bloque l'envoi
   (le serveur refuserait `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`). Ligne d'acquisition ou de TVA seule : **aucun champ**,
   et une valeur saisie avant le changement de code est retirée de l'envoi (le serveur refuserait
   `SUPPLIER_LINE_VAT_NOT_ALLOWED` pour un montant > 0 ; un 0 y est admis et sans effet).
7. **AC-7** — **Part non déductible** : pour un code à `deductiblePct` < 100 (`isPartlyDeductible`), la ligne montre la
   part **déductible** et la part **portée à la charge** (`scinderTva(TVA de la ligne, deductiblePct)`, réemployé), sur
   la TVA retenue (saisie, sinon attendue). **Ne vaut que pour l'année servie en méthode effective** (E86-19) :
   en année au taux net, 86-4a écrit la pièce en charge au brut, sans impôt préalable ni part scindée, et 86-4b AC-7
   **masque** ces deux parts (et celles de l'AC-8 et de l'AC-10) à la date où son prédicat `auTauxNet` est vrai ;
   cette story ne calcule pas ce prédicat (C-7b-8) et n'écrit pas ce masque (C-7b-13) : elle pose les parts dans
   des éléments à `data-testid` propre (`supplier-line-deductible`, `supplier-line-non-deductible`), qu'il retire.
8. **AC-8** — **Acquisition** : pour un code de genre `acquisition`, la ligne explique « impôt sur les acquisitions :
   dû et déduit, aucune TVA payée au fournisseur ; la dette envers lui est le montant facturé » et montre la TVA due
   (`lineVatAmount(montant, taux du code)`) et sa part déductible (`scinderTva` ; dans l'élément
   `supplier-line-deductible` de l'AC-7, et la part portée à la charge d'un code partiellement déductible dans
   `supplier-line-non-deductible` : aucun élément de plus, validation P11), avec la phrase de l'AC-2 sur les
   années non comptées (dans le même élément `supplier-line-acquisition-note` que la phrase « dû et déduit », validation P12). **Ces deux montants et la phrase « dû et déduit » ne valent que pour l'année effective**
   (E86-19, C-7b-13) : 86-4b les remplace en année au taux net par « acquisition à l'étranger : aucune écriture de
   TVA dans cette méthode » ; la phrase porte `data-testid="supplier-line-acquisition-note"`, que 86-4b réécrit, et le montant de TVA due son `data-testid="supplier-line-acquisition-tax"` (validation P10 : sans lui, le masque de C-7b-13 ne visait pas ce montant au formulaire, alors que la fiche l'a depuis la P9).
9. **AC-9** — **Ligne de TVA d'importation** : une action *Ajouter une ligne de TVA d'importation* ajoute **dans la
   page**, sous les lignes, une ligne de forme *TVA seule* (aucune fenêtre : règle d'interface du 2026-12-10, C-7b-7) :
   *Description* (aide : « référence de la décision de taxation »), *Montant de la TVA*, **Valeur déclarée**, *Code*
   (`codesDAchat` genre `purchase`, aucune proposition), *Compte de charge* (obligatoire ; aide : « compte de frais de
   douane ou de transport : il ne reçoit que la part non déductible », 85-7a AC-9 ; cette aide, vraie en année
   effective seulement, et la phrase de l'AC-2 sur les années non comptées, que la ligne de TVA seule porte comme
   l'acquisition, sont **dans un seul élément** `data-testid="supplier-line-vat-only-note"`, placé sous le champ du
   compte de charge, que 86-4b réécrit en entier en « La TVA d'importation payée entre dans la charge » : inventaire de
   C-7b-13, validations P11 et P12). Envoi : `quantity: '1'`,
   `unitPrice` = montant de la TVA, `vatRate: '0'`, `declaredBaseAmount` = valeur déclarée, sans `vatAmount`. **Garde
   de l'écran** (le serveur n'en a pas, Contexte) : une ligne de TVA seule sans valeur déclarée lisible et > 0 **bloque
   l'envoi**, message sous le champ (`aria-describedby`), focus sur le champ ; sans ce garde, la ligne partirait comme
   une ligne ordinaire (la TVA passée en charge, rien de déduit). **La forme est un état d'écran**
   (`_kind: 'ordinary' | 'vat_only'`, jamais envoyé) : la ligne ajoutée par l'action est de TVA seule dès sa création,
   valeur déclarée encore vide — c'est ce qui permet au garde de la refuser ; l'acquisition se lit au genre du code.
   Une ligne relue d'un brouillon est de TVA seule **si et seulement si** `declaredBaseAmount` est posé (85-7a C-7a-3).

### Totaux

10. **AC-10** — **Total vivant du formulaire, par le miroir** de `purchase_invoice_totals(prices_include_vat, lignes)`
    (85-7a AC-2) : `features/supplier-invoices/purchase-totals.ts`, pur, en `big.js`, qui **remplace** le calcul de
    `sumTtc` (et donc `amountMismatch`, comparaison au QR) : trois formes de ligne, `vatAmount` absent = attendue, **0 = TVA nulle** (C-7a-19), net / TVA /
    brut par ligne et Σ ; la TVA se somme par ligne (jamais regroupée par taux). Il réemploie `lineVatAmount`,
    `scinderTva` et un **`vatFromGross`** neuf placé à côté de `lineVatAmount` (`journal-entries/vat-amount.ts`, miroir
    de `vat_from_gross`), sans recopie ; le montant de ligne (quantité × prix lus) reste celui de `quantityOf` et `unitPriceOf`
    (aujourd'hui privées, `supplier-invoice-form.ts:73`, `:82`, typées sur la requête : exportées et typées sur les seuls
    champs `quantity` et `unitPrice`, communs au type d'écran de l'AC-15, aucune seconde lecture ; `sumTtc` et ses tests sont réécrits sur le miroir,
    `formatLiveTotal` garde son rôle). Le formulaire montre : *Net*, *TVA* (dont déductible, non déductible), *Impôt
    sur les acquisitions* (s'il y en a), *Brut* (le détail déductible / non déductible et l'impôt sur les
    acquisitions, valables en année effective seulement, sont masqués par 86-4b en année au taux net ; Net, TVA
    facturée et Brut restent : C-7b-13). **Chacune de ces trois parts** porte son `data-testid` de total :
    `supplier-total-deductible`, `supplier-total-non-deductible`, `supplier-total-acquisition-tax` (relevé de P8 :
    sans eux, le masque de 86-4b AC-7 ne pourrait viser que les lignes, non le total). Le formulaire compare aussi le brut au montant du QR. **Table de vecteurs commune** :
    `crates/kesh-core/tests/fixtures/achat-vecteurs.json` (écrite par 85-7a AC-15 : cette story **ne la crée pas** ;
    absente à l'ouverture du développement, elle s'arrête et le dit), lue par un test Vitest (chemin résolu depuis
    `import.meta.url`) qui compare, par vecteur, le net, la TVA, le brut, **`deductibleVat`, `nonDeductibleVat` et `acquisitionTax`** par ligne (le schéma
    fixé par 85-7a AC-15 : `pricesIncludeVat`, `lines[]` en entrée — `form` `ordinary | acquisition | vat_only`,
    `lineTotal`, `vatRate`, `vatAmount` facultatif, `codeRate`, `deductiblePct` — et attendus par ligne) et les Σ `net`,
    `vat`, `gross` ; le test traduit une ligne d'écran vers ce schéma, sans table propre ; **garde anti-silence** :
    au moins dix vecteurs lus, chaque forme de ligne et les deux conventions présentes, un fichier vide ou absent rougit.
11. **AC-11** — **Fiche** (`[id]/+page.svelte`) : par ligne, *Code* (`VatCodeLabel`, « — » sans code ; colonne affichée
    si une ligne porte un code ou par `showVatCodeField`), *Net*, *TVA* (et, si non nulle, la part non déductible),
    *Brut*, taux par `formatSwissRate` et `common-vat-rate` (AC-13) ; une ligne d'acquisition montre son impôt (`acquisitionTax`), une ligne de TVA
    seule sa valeur déclarée. **Montants lus au serveur** (`lineNet`, `lineVat`, `lineGross`, `deductibleVat`,
    `nonDeductibleVat`, `acquisitionTax`, 85-7a AC-16), jamais par le miroir (aucun troisième calcul) ; **la part non déductible et l'impôt sur les acquisitions ne sont
    montrés qu'en année effective** (86-4b AC-7 masque les éléments en année au taux net, C-7b-13) ; totaux de la
    fiche = Σ de ces champs, le brut restant `totalAmount` (`SupplierInvoiceTotal.svelte`, inchangé) ; la fiche porte les
    mêmes trois `data-testid` de total que le formulaire (AC-10), la part non déductible d'une ligne son
    `supplier-line-non-deductible`, et l'impôt sur les acquisitions d'une ligne son `supplier-line-acquisition-tax`
    (relevé de P9 : sans identifiant, le masque de 86-4b AC-7 ne pouvait pas viser cet élément de la fiche). Les en-têtes
    « HT » et « Total HT » (`lineTotal`), faux pour une pièce en TTC, sont remplacés (clés retirées sans orpheline : `supplier-invoices-line-total` ; `supplier-invoices-line-ht` aussi, son autre site
    étant le placeholder du formulaire que l'AC-1 renomme ; tests de la page réécrits, **et la garde « les deux
    totaux restent DEUX clés » de `i18n-un-repli-par-cle.test.ts:372-375`**, qui attend le repli « Total HT » : réécrite
    sur les clés neuves, sans fusion de `-col-total` et de la colonne de brut). La convention de la pièce s'affiche (« Prix saisis HT » / « TTC »). **Numéro TVA du
    fournisseur** : `supplierVatNumber` de la réponse, par `formatVatNumber` (85-4b AC-11), absent s'il n'existe pas.

### Avertissements, refus

12. **AC-12** — **Avertissements** (`warnings` des réponses d'écriture ; aucun `GET` ne les rend) : le texte vient de
    **la table de 85-4b** (`features/invoices/invoice-warnings.ts`), que cette story complète des cas de la facture
    fournisseur s'il en manque (`VAT_AMOUNT_DEVIATION` de ligne et de groupe, `VAT_RATE_FROM_CODE`,
    `VAT_RATE_MISSING_AT_DATE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_DOCUMENT_NOT_CODED` et ses raisons, le cas
    acquisition ou TVA seule en année non servie : une phrase par `details.uncountedLines[]`, qui nomme la position, la
    forme et dit « écrite comme une charge ordinaire, sans impôt sur les acquisitions ni déduction ») — aucune seconde table ; la ligne nommée est la **position de la
    ligne de la pièce**. Le formulaire **retient** les `warnings` de sa réponse par le mécanisme de 85-4b sous la clé
    **`supplier-invoice:<id>`** **avant** le `goto` vers la fiche (création, complétion : `new/+page.svelte:179` ;
    édition : `[id]/edit/+page.svelte:168`) ; la fiche les **prend** et les montre en bandeau (`InvoiceWarnings.svelte`) ;
    le geste de validation montre ceux de sa propre réponse. Un rechargement les efface (limite de 85-4b, C-4b-5).
13. **AC-13** — **Écriture des taux** (règle transversale du 2026-12-10, alignée sur la release des Epics 81 à 83) : tout
    taux des écrans de cette story (options du `<select>`, taux en lecture, taux d'acquisition, fiche) s'écrit par
    **`formatSwissRate(rate, locale)`** (`shared/utils/amount-format.ts`, virgule en français, point ailleurs, zéros de fin
    retirés) et le « % » du gabarit de la locale, la clé **`common-vat-rate`** de 85-4b (AC-18) : français `8,1 %`,
    allemand `8.1 %` (espace ordinaire), italien et anglais `8.1%` — aucun second formateur, et aucun `formatVatRate` ;
    absents à l'ouverture du développement (`formatSwissRate`, clé), la story s'arrête et le dit. Les sites relevés `0%`
    et `{r.rate}%` (`SupplierInvoiceForm.svelte:1225`, `:1233`) et `{line.vatRate}%` (`[id]/+page.svelte:1182`)
    disparaissent (remplacés par `common-vat-rate`), ainsi que l'enveloppe `readableAmount` des deux appels de
    `libelleTauxHorsDate(readableAmount(…, 2), …)` du formulaire (option hors date et phrase sous le champ) : ces appels
    restent, et **85-4b AC-18 retire déjà l'enveloppe** — le taux passe **brut**, `libelleTauxHorsDate` l'écrivant
    elle-même par `formatSwissRate` (gabarit `common-vat-rate-option-not-valid-at-date` : `{ $rate } %` en fr et de,
    `{ $rate }%` en it et en) ; cette story ne les reconvertit pas et ne leur passe jamais un taux déjà formaté (« 8,1 % »
    repassé à `formatSwissRate` lèverait, comme `new Big` sur une chaîne illisible) ; à l'étape 0, relire leur état et le
    dire. Test : « 8,1 % » en `fr-CH`, « 8.1 % » en `de-CH` et « 8.1% » en `it-CH` et `en-CH` sur le formulaire et la
    fiche. **Un seul formateur à l'écran** (E86-24, relevé de P7) : `formatVatRate` (`features/products/product-helpers.ts:43`,
    encore présent à ce jour, rendu « 8.10% ») est retiré par 85-4b AC-18 ; cette story ne l'importe pas et n'en
    écrit aucun autre — un test d'inventaire lit les sources de `features/supplier-invoices` et de
    `routes/(app)/supplier-invoices` et rougit sur toute occurrence de `formatVatRate` ; le `format_vat_rate` du
    serveur (85-4a) n'est pas appelé de l'écran. Les fiches de l'Epic 86 qui parlent de `formatVatRate` se lisent
    `formatSwissRate` (E86-28).
14. **AC-14** — **Refus.** *Dans le formulaire* (enregistrement) : un refus portant `details.line`
    (`VAT_CODE_NOT_FOUND`, `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `VALIDATION_ERROR` d'une
    TVA seule) s'affiche sous la ligne (`lineServerError`, `index = line − 1`) et place le focus sur le champ en cause
    (code, TVA facturée, montant) ; `VAT_RATE_NOT_VALID_AT_DATE` n'a pas de numéro de ligne : l'écran **marque les lignes
    sans code dont le taux figure dans `details.rates`** (comparaison **par valeur décimale** : le serveur écrit les taux
    en chaînes normalisées à deux décimales au moins, `8.10`, `2.60`, `taux_affiche` de `kesh-db errors.rs:35`, alors que la ligne porte `8.1` : une
    égalité de chaînes ne marquerait rien) et place le focus sur la première ; message du serveur en tête.
    *Sur la fiche* (validation : la fiche est en lecture seule, aucun focus de champ). **Le dialogue de validation reste
    ouvert et montre le refus** pour les refus dont l'écran lit les détails — `VAT_CODE_REQUIRED`, `VAT_RATE_NOT_VALID_AT_DATE`
    et les refus à ligne nommée ci-dessous (`SUPPLIER_LINE_VAT_CODE_KIND` à `VAT_ACQUISITION_RATE_MISSING`) ;
    `confirmValidate` le ferme aujourd'hui avant de lire l'erreur (`+page.svelte:551`). Pour **tous les autres** refus,
    il se ferme comme aujourd'hui et le message va au bandeau de la page (`validateError`, `+page.svelte:1022`) ; une
    issue inconnue (`rereadAfterUnknownOutcome`) et un refus de version périmée (`reloadAfterStaleRefusal`) gardent leur
    traitement actuel, dialogue fermé. Ainsi : `VAT_CODE_REQUIRED` → le dialogue
    de validation liste les lignes de `details.lines[].position` (numéro, description, libellé du code proposé quand
    `proposedVatCodeId` est posé) et offre **Modifier la facture** (aucun « appliquer en un clic », comme 85-4b C-4b-8 ;
    écart avec 85-7a signalé, C-7b-9) ; `SUPPLIER_LINE_VAT_CODE_KIND`, `VAT_CODE_INACTIVE`,
    `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_FOUND`, `VAT_ACQUISITION_RATE_MISSING` →
    message du serveur et ligne nommée (position, description) ; `VAT_RATE_NOT_VALID_AT_DATE` → message du serveur et
    liste des lignes dont `vatRate` figure, par valeur décimale, dans `details.rates` (position, description, taux) : à la validation, la ligne
    porte un code dont le taux n'est pas valable à la date, et la règle « sans code » du formulaire ne s'applique pas
    (aucune marque sur la fiche sans cette liste) ; refus du compte de TVA (`SUPPLIER_VAT_ACCOUNT_INVALID`,
    `CONFIGURATION_REQUIRED`), `VAT_PERIOD_FILED`, `VAT_RETURN_FROZEN` → message du
    serveur (comportement actuel). Les dialogues restent des fenêtres sans champ (règle d'interface du 2026-12-10 : aucun
    champ n'y est ajouté).

### Composant, i18n, manuel, captures, tests

15. **AC-15** — **Composant commun** : création, complétion et édition passent déjà par `SupplierInvoiceForm` ; la
    ligne enrichie s'extrait dans **un** composant `SupplierInvoiceLine.svelte` (ligne ordinaire, d'acquisition et de
    TVA seule), employé par le formulaire seul ; conversions `formLineFromResponse` / `linesForServer` étendues, **seules**
    conversions (pas de copie) ; `CreateSupplierInvoiceLineRequest` gagne `vatCodeId: number | null`, `vatAmount?`,
    `declaredBaseAmount?` ; `CreateSupplierInvoiceRequest` gagne `pricesIncludeVat: boolean` (toujours présent) ;
    `SupplierInvoiceLineResponse` et `SupplierInvoiceResponse` gagnent les champs de 85-7a ; `_uid` et la provenance
    ne partent jamais. **Type d'écran distinct de la requête** : la saisie d'une ligne (`SupplierFormLine`) porte `_uid`,
    `_kind` (AC-9), la provenance et les champs en chaîne tels que saisis (`vatAmountInput`, `declaredBaseInput`) ;
    `linesForServer` en est le seul pont vers `CreateSupplierInvoiceLineRequest` (un 0 saisi part, un champ vide non).
    La liste des lignes se clé par `_uid` (`{#each fLines as line (line._uid)}`, aujourd'hui par rang,
    `SupplierInvoiceForm.svelte:1187`) : sans cela une ligne supprimée décalerait l'état du composant de ligne. **Complétion d'une pièce importée**
    (`new?document=<id>`, point 14 des Epics 87 et 88) : même composant, même `save` ; `completeImport(doc.id, req)`
    reçoit **la même requête** que `createSupplierInvoice(req)` (codes, convention, TVA facturée, ligne de TVA
    seule) — aucun formulaire parallèle ; si une date est lue du QR, la convention suit l'AC-1.
16. **AC-16** — i18n quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), préfixes de
    `lint-i18n-ownership` : `supplier-invoices-…` dans `features/supplier-invoices`, `vat-codes-…` dans
    `features/vat-codes`, `invoices-…` pour les entrées ajoutées à la table de 85-4b ; `sitesTotal` de
    `frontend/src/lib/shared/i18n-keys.test.ts` **recompté depuis la source** (5173 au relevé : valeur périmée dès la
    première fusion) ; aucune clé orpheline après le retrait des en-têtes de la fiche.
17. **AC-17** — **Manuel FR** (`.tex`, aucun PDF commité) :
    `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` — **l'usage de l'écran** : bascule
    HT/TTC et sa valeur par défaut, code proposé et sa provenance, *TVA facturée* (vide = attendue, 0 = TVA nulle, écart
    signalé), part non déductible, ligne d'acquisition, ligne de TVA d'importation (valeur déclarée, compte de charge,
    référence de la décision de taxation), refus de validation et *Modifier la facture* ; le droit (impôt préalable,
    acquisitions, décision de taxation) est au chapitre TVA de 85-7a (AC-14 de 85-7a : pas de double rédaction).
    Figures produites par les captures de l'E2E (`KESH_E2E_CAPTURES_DIR`, données synthétiques).
18. **AC-18** — **Captures** (thème clair, hors dépôt `kesh-gate-logs/epic-tva/epic-85/e857b/`) : pièce en TTC avec TVA
    facturée ; écart signalé ; part non déductible ; acquisition ; TVA d'importation (garde de la valeur déclarée
    compris) ; refus de taux à la date ; dialogue `VAT_CODE_REQUIRED` de la fiche ; complétion d'une pièce importée ;
    fiche d'une pièce validée (colonnes, convention, numéro TVA du fournisseur) ; société non assujettie (sans colonne
    *Code*).
19. **AC-19** — **Tests.** *Vitest* : miroir sur la table commune et sa garde (AC-10) ; `vatFromGross` ; `codesDAchat`
    (un code de vente, de correction, hors champ ou d'une autre juridiction exclu ; un code d'achat inactif gardé ;
    mutation : ne pas filtrer le genre → rouge) ; requête de proposition `context=purchase_document` (URL construite ;
    sans contexte, inchangée) ; `linesForServer` envoie `vatCodeId`, `vatAmount` (seulement saisi — **« 0 » part en `"0"`, un champ vide ne part pas** —,
    jamais pour une acquisition ou une TVA seule), `declaredBaseAmount`, `vatRate` par forme (AC-5), et la requête `pricesIncludeVat`
    toujours ; jamais `_uid` ; bascule suivant la date tant que non touchée, figée à l'édition ; proposition périmée
    ignorée par `_uid` (ligne supprimée), non placée si le taux diffère, `acquisitionCodeId` jamais posé, aucune pour
    une TVA seule ; écart > 1 centime signalé, **0 saisi = TVA nulle et signalé si l'attendue diffère, vide = attendue** ; garde de la valeur déclarée ; lignes marquées par
    `details.rates` (ligne sans code à `8.1`, `details.rates` `["8.10"]` : marquée ; mutation — comparer les chaînes → rouge) ; dialogue de validation de la fiche resté ouvert sur `VAT_CODE_REQUIRED` (lignes listées) et
    fermé sur `VAT_PERIOD_FILED` (message au bandeau) ; sur la fiche, `VAT_RATE_NOT_VALID_AT_DATE` liste les lignes dont
    `vatRate` figure dans `details.rates` (ligne à `8.1`, détails `["8.10"]` : marquée ; mutation — comparer les chaînes → rouge) ; la forme de la locale (« 8,1 % » en français), aussi pour l'option hors date (`libelleTauxHorsDate`
    reçoit le taux brut : mutation — lui passer le taux formaté → rouge). **Complétion** : `completeImport` reçoit la même requête que `createSupplierInvoice` pour une saisie donnée
    (mutation — omettre `vatCodeId` ou `pricesIncludeVat` dans la branche `document` → rouge) ; **année au taux net** :
    `supplier-line-deductible`, `supplier-line-non-deductible` (lignes ordinaire et d'acquisition), `supplier-line-acquisition-note`, `supplier-line-acquisition-tax`, `supplier-line-acquisition-rate` et `supplier-line-vat-only-note` (formulaire), `supplier-line-non-deductible` et
    `supplier-line-acquisition-tax` (fiche), et les trois `supplier-total-*` du formulaire comme de la fiche, portent leur `data-testid` (le masque est testé par 86-4b) ; **inventaire** : aucune occurrence de `formatVatRate` sous
    `features/supplier-invoices` ni `routes/(app)/supplier-invoices`. *E2E Playwright* `supplier-invoice-vat-codes.spec.ts`, sur le **montage de
    `journal-entry-vat-codes.spec.ts`** (préréglage `with-company`, jeu suisse `POST /vat-codes/swiss-set`, comptes de
    rôle et inscription par l'API, helpers `tests/e2e/helpers/vat-form-fixtures.ts` et `vat-settings.ts`), **codes
    trouvés par genre, chiffre et catégorie, jamais par leur nom** ; un code d'achat à 50 % créé par l'API si le jeu
    n'en porte pas : (1) année en TTC → pièce à deux codes dont un choisi différent de la proposition, TVA facturée sur
    l'une, un 0 saisi sur l'autre (aucune déduction pour elle) → enregistrement → fiche → validation → écriture codée au journal (deux groupes) ; (2) ligne d'acquisition →
    validation → trois lignes de groupe, créancier = montant facturé ; (3) ligne de TVA d'importation sans valeur
    déclarée → envoi bloqué, message ; avec → ligne `tax` à base déclarée au journal ; (4) taux sans code hors liste →
    refus, ligne marquée ; (5) ligne sans code ni proposition en année effective → validation refusée, dialogue,
    *Modifier la facture*. Les E2E existants des factures fournisseur (inventaire de 85-7a) restent verts.
    **Mutations** : ne pas envoyer `vatCodeId` → E2E (1) rouge (le code choisi est perdu) ; ne pas envoyer
    `pricesIncludeVat` ou l'envoyer à `false` → E2E (1) rouge (net et TVA de l'écriture) ; ne pas envoyer
    `declaredBaseAmount` → E2E (3) rouge (aucune ligne `tax`) ; envoyer `vatAmount` sur une acquisition → E2E (2)
    rouge ; envoyer le 0 saisi comme absent (ou un vide comme 0) → E2E (1) rouge et test de `linesForServer` ; ne pas
    nommer les lignes de `uncountedLines` → test de la table des avertissements ; calcul hors miroir → vecteurs rouges.

## Tâches

- [x] T1 — Tests d'abord (Vitest, vecteurs, E2E).
- [x] T2 — `VatEntry` dans le formulaire, bascule HT/TTC, `codesDAchat`, proposition `purchase_document` par `_uid`
      (AC-1 à AC-4).
- [x] T3 — `SupplierInvoiceLine.svelte` : taux par forme, TVA facturée, part non déductible, acquisition, TVA seule,
      conversions (AC-5 à AC-9, AC-15), avec les `data-testid` de l'inventaire de C-7b-13.
- [x] T4 — Miroir des totaux, `vatFromGross`, total vivant et QR (AC-10), avec les trois `supplier-total-*`.
- [x] T5 — Fiche, avertissements retenus, refus (AC-11 à AC-14), avec les `data-testid` de la fiche (inventaire de C-7b-13).
- [x] T6 — i18n, manuel, captures (AC-16 à AC-18) — deux captures manquent (écarts, Dev Agent Record).

## Dépendances

- **85-7a** (champs, refus, avertissements, formes de ligne, proposition `purchase_document`, réponse par ligne,
  fonction des totaux et sa table de vecteurs `crates/kesh-core/tests/fixtures/achat-vecteurs.json` : 85-7a l'écrit,
  cette story la lit). **85-4b** (`codesDeVente` et sa constante de juridiction, extension de `proposeVatCode` et de
  `VatEntry.propose`, `VatCodeLabel`, table et mécanisme des avertissements, `formatVatNumber`, la clé
  `common-vat-rate` ; `formatSwissRate` vient de la release, C-0-1). **85-4a** (prédicat unique « année servie », lu au serveur seulement). Epic 81 (`VatCodeSelect`,
  `VatEntry`, `showVatCodeField`, `scinderTva`).

## Dev Notes

- Modules : `features/supplier-invoices` (formulaire, ligne, miroir), `routes/(app)/supplier-invoices` (`new`, `[id]`,
  `[id]/edit`), `features/vat-codes` (`codesDAchat`, contexte d'achat du client de proposition),
  `features/journal-entries` (`vatFromGross`, contexte d'achat de `VatEntry.propose`), `features/invoices` (entrées de
  la table des avertissements), i18n, manuel. Frontend seul ; aucune route ni règle serveur.
- RBAC : le formulaire reste Comptable et Administrateur (`canWrite` des pages) ; la fiche est lue par tous les rôles ;
  les lectures neuves (`/vat-settings/status`, `/vat-codes`, `/vat-codes/proposal`) sont scopées par la société au
  serveur.
- Après chaque patch d'une revue : greper la **valeur** (`5173`, `sumTtc`, `'CH'`, `{r.rate}%`).

### Dérogation à la règle de splitting

Sept modules du frontend, aucun serveur. `features/journal-entries` (une fonction de miroir, un contexte de requête) et
`features/invoices` (entrées d'une table) n'y reçoivent que des ajouts ; le cœur est la ligne de la facture
fournisseur. Risque accepté : l'epic est à sa borne de dix stories. **Coupure prête** : T2 + T3 + T4 (saisie) d'un côté,
T5 (fiche, avertissements, refus) de l'autre, chacune avec ses tests ; si une passe de revue de code ne converge pas
(sévérité égale ou supérieure, défauts recyclés), la coupure se fait là, avec l'orchestrateur, et se déclare au Project
Lead.

## Choix autonomes et questions produit

- **C-7b-1** *(revu à la validation P1)* — *TVA facturée* **vide par défaut, l'attendue en indication** (et non
  préremplie et envoyée) : un préremplissage envoyé se périmerait au changement du prix ou du code et ferait naître un
  écart fantôme ; vide, le serveur retient l'attendue (85-7a C-7a-2), et seule une saisie part. Le geste courant (pièce
  juste) ne coûte toujours rien. Réversible.
- **C-7b-2** *(revu à la validation P1)* — Le composant commun existe déjà (`SupplierInvoiceForm` : création,
  complétion, édition) ; la story extrait la ligne en `SupplierInvoiceLine.svelte` (le formulaire compte 1498 lignes)
  plutôt que d'y ajouter trois formes en place.
- **C-7b-3** — Totaux par miroir tenu par vecteurs communs (même choix que C-4b-1) ; la fiche lit le serveur.
- **C-7b-4** *(validation P1)* — **La convention part toujours** : l'écran lit la convention de l'année par le statut
  de la date et envoie `pricesIncludeVat`. Alternative écartée : l'omettre à la création (le serveur recopie l'année) —
  l'écran calculerait sans connaître le sens des montants, et une valeur affichée différente de celle écrite fausserait
  la saisie en silence. Réversible.
- **C-7b-5** *(validation P1)* — `codesDAchat` à côté de `codesDeVente`, plutôt qu'un paramètre de filtre sur
  `VatCodeSelect` que quatre autres écrans n'emploieraient pas (même motif que C-4b-9).
- **C-7b-6** *(validation P1)* — La proposition se montre avant l'enregistrement par la route `purchase_document`, avec
  la règle de compatibilité des taux du serveur (C-7a-15, C-4b-11) : une proposition ne change jamais d'elle-même le
  montant d'une ligne ni l'égalité au QR. Alternative écartée : laisser le serveur proposer seul à l'enregistrement
  (réponse perdue par le `goto`, `vatCodeSource` non relu par un `GET`).
- **C-7b-7** *(validation P1)* — La ligne de TVA d'importation s'ajoute **dans la page**, non dans une fenêtre (cinq
  champs : règle d'interface du 2026-12-10).
- **C-7b-8** *(validation P1)* — L'écran ne recalcule pas l'« année servie » : il s'en remet à `VAT_DOCUMENT_NOT_CODED`
  (règle transversale du prédicat unique). Coût : avant l'enregistrement, une ligne d'acquisition d'une année en TDFN
  montre les montants d'une année servie, avec la phrase qui prévient. Alternative écartée : une copie du prédicat
  côté écran (deux définitions, que l'Epic 86 et 87-1a devraient toutes deux changer).
- **C-7b-9** *(validation P1)* — `VAT_CODE_REQUIRED` sur la fiche : *Modifier la facture*, **sans** application en un
  clic des codes proposés (comme C-4b-8 : la fiche est en lecture seule, le geste serait une écriture de brouillon
  cachée dans le dialogue de validation). 85-7a (AC-3) écrit « l'écran l'offre en un clic » : écart signalé pour reprise
  de sa phrase ; le contrat (`details.lines[].proposedVatCodeId`) est lu tel quel.
- **Q-7b-1** *(validation P1)* — Une société non assujettie voit-elle la bascule HT/TTC ? Tranché : **oui** — la
  convention sert aux totaux en toute année (85-7a AC-2, AC-10) ; sans réglage d'année, elle vaut HT par défaut.
- **Q-7b-2** *(validation P1, revue à la P2)* — Un 0 saisi en *TVA facturée* : la P1 le lisait comme absent (85-7a AC-5
  d'alors) ; 85-7a (P7, C-7a-19) en fait **une TVA facturée nulle**, l'absence valant l'attendue. Tranché : l'écran
  suit — vide ne part pas, « 0 » part en `"0"`, le miroir retient 0, et l'écart avec l'attendue est signalé (AC-6) ;
  l'avis « choisissez un code sans TVA » de la P1 disparaît, un 0 étant désormais juste pour une pièce sans TVA.
- **C-7b-10** *(validation P2)* — La forme d'une ligne de TVA seule est un **état d'écran** (`_kind`), non déduite de la
  valeur déclarée : sans lui, la ligne neuve (valeur vide) serait indiscernable d'une ligne ordinaire et le garde de
  l'AC-9 ne pourrait pas la refuser. Alternative écartée : la reconnaître à la présence de la valeur (c'est la règle du
  serveur, qui relit un brouillon, non celle d'une saisie en cours). Réversible.
- **C-7b-11** *(validation P2)* — Le contexte de proposition d'achat s'ajoute au **même paramètre** que celui de la vente
  de 85-4b (contexte discriminé), non à un paramètre voisin : deux paramètres facultatifs permettraient « vente et
  achat » à la fois (même motif que le champ unique `genre_de_document` de 85-4a). Réversible.

- **C-7b-12** *(validation P7, point 14 des Epics 87 et 88)* — La complétion d'une pièce importée passe par
  `SupplierInvoiceForm` (relevé au code, Contexte) : aucun écran propre à la complétion ; 85-4b expose le statut à la
  date en prop et 87-1b monte son avis dans ce formulaire. Alternative écartée : un formulaire de complétion distinct
  (deux définitions, comme avant 30-2b). Réversible.
- **C-7b-13** *(validation P7, E86-19)* — Les parts déductible et non déductible, l'impôt « dû et déduit » d'une
  acquisition et sa phrase ne valent que pour l'année effective ; l'écran n'écrit pas le masque de l'année au taux net
  (86-4b AC-7, prédicat `auTauxNet`) : il ne copie pas le prédicat (C-7b-8) et nomme les éléments à masquer (lignes et totaux, formulaire et fiche) par un
  `data-testid`. Coût : sans 86-4b, une année au taux net montrerait ces parts. Alternative écartée : masquer ici sur
  `VAT_DOCUMENT_NOT_CODED` (le serveur ne le rend pas pour le taux net). Réversible.
  **Inventaire clos** *(validation P11)* — tout montant ou mention de cette story qui n'a de sens qu'en année effective,
  et l'élément qui le porte (chacun listé à l'AC-19) ; la phrase de l'AC-2 sur les années non comptées n'y entre pas
  pour elle-même : elle suit l'élément qui la porte (`supplier-line-acquisition-note`, `supplier-line-vat-only-note`),
  qu'86-4b réécrit en entier, sans perte (au taux net, la ligne entre de toute façon en charge ; validation P13) :

  | Écran | Portée | Montant ou mention | `data-testid` |
  |---|---|---|---|
  | formulaire | ligne ordinaire ou d'acquisition | part déductible (AC-7, AC-8) | `supplier-line-deductible` |
  | formulaire | ligne ordinaire ou d'acquisition | part portée à la charge (AC-7, AC-8) | `supplier-line-non-deductible` |
  | formulaire | ligne d'acquisition | phrase « dû et déduit », avec celle de l'AC-2 (AC-8) | `supplier-line-acquisition-note` |
  | formulaire | ligne d'acquisition | TVA due (AC-8) | `supplier-line-acquisition-tax` |
  | formulaire | ligne d'acquisition | taux de l'impôt sur les acquisitions et signal « sans taux » (AC-5) | `supplier-line-acquisition-rate` |
  | formulaire | ligne de TVA seule | aide « il ne reçoit que la part non déductible » et phrase de l'AC-2, en un seul élément (AC-9, AC-2) | `supplier-line-vat-only-note` |
  | formulaire | totaux | déductible, non déductible, impôt sur les acquisitions (AC-10) | `supplier-total-deductible`, `supplier-total-non-deductible`, `supplier-total-acquisition-tax` |
  | fiche | ligne | part non déductible (AC-11) | `supplier-line-non-deductible` |
  | fiche | ligne d'acquisition | impôt sur les acquisitions (AC-11) | `supplier-line-acquisition-tax` |
  | fiche | totaux | les trois parts (AC-11) | les trois `supplier-total-*` |

  Restent hors masque, valables en toute méthode : net, TVA facturée (et son attendue, son écart, AC-6), brut, valeur
  déclarée d'une TVA seule (fiche), convention, numéro TVA, avertissements du serveur (AC-12). La fiche ne montre ni part
  déductible de ligne ni explication d'acquisition. Un montant ou une mention de ce genre ajouté plus tard entre dans ce
  tableau et à l'AC-19, ou la fiche est fausse.

*Choix du développement (2026-12-14) :*

- **C-7b-14** *(développement)* — **Ligne codée « sans impôt préalable » : pas de champ *TVA facturée***, et aucune TVA
  saisie n'en part (comme une acquisition) ; le code reconnu par ses attributs (genre `purchase`, ni catégorie ni
  chiffre, suisse : `codeSansImpotPrealable`, miroir d'`est_sans_impot_prealable`), jamais par son nom. Et la proposition
  d'un tel code n'est **pas placée** sur une ligne qui porte une TVA saisie > 0 (85-7a P5 LOW-2 ; une saisie illisible
  compte comme portée). Raison : le serveur refuse `SUPPLIER_LINE_VAT_NOT_ALLOWED` pour un montant > 0 (C-0-17) ; offrir
  le champ inviterait l'erreur. Alternative écartée : laisser le champ et compter sur le refus. Réversible.
- **C-7b-15** *(développement)* — **Les composants de 85-4b par fusion de sa branche** : `story/85-4b-…` (tête
  `97be374c8`, avant sa remédiation P1) fusionnée dans `story/85-7b-…` au départ (`cf476eed7`, conflit des catalogues
  résolu en gardant les deux blocs) — `codesDeVente` et `JURIDICTION_SUISSE`, `ContexteDeDocument`, `VatCodeLabel`,
  table et mécanisme des avertissements (`invoice-warnings*.ts`, `InvoiceWarnings.svelte`), `formatVatNumber`, la clé
  `common-vat-rate` et `libelleTaux`. Alternative écartée : les recopier (deux définitions). **Composants de 85-4b que
  sa P1 retouche** (consigne de l'orchestrateur) : `DocumentFooter` et `PagePanel` ne sont **pas** employés ; le bouton
  *Appliquer* est écrit **en ligne** dans `SupplierInvoiceLine.svelte` au patron de la ligne de facture (aucun composant
  commun créé). À reprendre à la fusion de la tête de l'epic : rien d'autre que ces emplois.
- **C-7b-16** *(développement)* — **Avertissements de groupe de la validation** (`VAT_AMOUNT_DEVIATION` portant
  `group`) : rendus par l'entrée existante de 85-4b (« Ligne N : … », N = rang de la ligne d'écriture), sans variante de
  groupe — une variante essayée changeait le texte que 85-4b teste pour la facture client ; elle est retirée.
  L'avertissement **de ligne** de 85-7a, qui porte ses montants dans `details`, est lu (`details.found`,
  `details.expected`). Réversible.
- **C-7b-17** *(développement)* — **Le total vivant garde la pleine précision** (net et brut non arrondis au centime
  dans `purchase-totals.ts`) : une ligne qui n'est pas au centime se lit `99.9999` comme avant (#835), et non `100.00` ;
  la TVA reste au centime, comme le serveur.
- **C-7b-18** *(développement)* — **L'envoi attend les lectures en vol** (statut de la date, codes, propositions) en
  état E2 (formulaire figé, aucun second envoi) ; une proposition qui arrive pendant cette attente se place encore.
- **C-7b-19** *(développement)* — **`supplierInvoiceDifferences`** (relecture après un refus de version, 73-1c) compare
  aussi la convention (`pricesIncludeVat`, champ nommé « Prix de la pièce ») et, par ligne, le code, la TVA facturée
  (absente ≠ « 0 ») et la valeur déclarée : sans cela, une saisie qui ne changeait qu'un code aurait été dite « déjà
  enregistrée ».
- **C-7b-20** *(développement)* — **Fixture du jeu suisse** (`jeu-suisse.test-helper.ts`) : `SANSIP` ajouté **en
  dernier** (identifiant 30), les vingt-neuf codes d'avant gardant leurs identifiants ; deux attentes de
  `vat-code-select.test.ts` comptent désormais `SANSIP` parmi les achats offerts (toutes méthodes).
- **Q-7b-3** *(développement, tranchée)* — Une ligne **neuve** porte le taux 0 % (`emptyLine`) : la proposition d'un code
  d'impôt préalable (8,1 %) s'y montre donc « non appliquée », et *Appliquer* la pose. Tranché : on garde la règle de
  compatibilité des taux (C-7a-15, C-4b-11) telle quelle — la proposition ne change jamais d'elle-même le taux ni le
  montant d'une ligne. À reconsidérer en revue si l'usage le demande (taux de la ligne neuve pris au code proposé).
  *Révisée à la revue de code P1 (M3, défaut confirmé par le coordinateur) : tant que l'utilisateur n'a pas touché le
  taux d'une ligne neuve (`_rateTouched`), la proposition se place avec le taux de son code ; un taux choisi garde la
  règle de compatibilité.*

## Notes de version

- La saisie d'une facture fournisseur suit la convention HT ou TTC de l'année (modifiable sur la pièce), propose le
  code TVA de chaque ligne et montre la TVA facturée, la part déductible et l'écart ; elle sait écrire une acquisition
  à l'étranger et une TVA d'importation ; la fiche montre net, TVA et brut par ligne et le numéro TVA du fournisseur.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle B) : 0 CRITICAL, 2 HIGH, 14 MEDIUM, 4 LOW avant remédiation.
  85-7a relue dans son état après sa P4 (proposition `purchase_document`, compatibilité des taux, `VAT_ACQUISITION_RATE_MISSING`)
  et 85-4b après sa P3 (`formatVatRate(d, locale)`). Remédié dans la fiche : garde de la ligne de TVA seule, le refus
  serveur `SUPPLIER_LINE_DECLARED_BASE_REQUIRED` n'existant plus, et forme de la ligne (H1, AC-9, C-7b-7) ; convention
  lue au statut de l'année et toujours envoyée (H2, AC-1, C-7b-4) ; Contexte réaligné sur 85-7a (formes, refus,
  avertissements, réponse par ligne) et sur le code (complétion et édition par `SupplierInvoiceForm`,
  `SupplierInvoiceTotal` composant de la fiche) (M1, M11) ; `codesDAchat` (M2, AC-3, C-7b-5) ; taux et `vatRate`
  envoyés par forme de ligne (M3, AC-5) ; proposition avant l'enregistrement par `_uid`, route `purchase_document`,
  compatibilité des taux, acquisition jamais posée, aucune pour une TVA seule (M4, AC-4, C-7b-6) ; avertissements
  retenus sous `supplier-invoice:<id>` (M5, AC-12) ; refus de validation listés sur la fiche, `VAT_RATE_NOT_VALID_AT_DATE`
  sans ligne, *Modifier la facture* (M6, AC-14, C-7b-9) ; miroir du total vivant et du QR, vecteurs, garde,
  `vatFromGross` (M7, AC-10) ; TVA facturée vide par défaut, 0 = attendue (M8, AC-6, C-7b-1, Q-7b-2) ; fiche lue au
  serveur, en-têtes HT faux en TTC, `supplierVatNumber` (M9, AC-11) ; règle d'interface et écriture des taux (M10, AC-9,
  AC-13, AC-14) ; champ visible, année non servie sans copie du prédicat (M12, AC-2, C-7b-8) ; E2E, codes par genre,
  mutations (M13, AC-19) ; dérogation au splitting (M14) ; LOW : préfixes i18n et `sitesTotal`, fichier du manuel et
  partage avec 85-7a, dépendances, RBAC. Les AC passent de 12 à 19 (seule 85-7a cite un AC de cette fiche, « 85-7b
  AC-5 » pour le garde de la TVA seule, devenu AC-9 : signalé). Statut laissé `drafted` (HIGH et MEDIUM remédiés : une
  passe de plus).
- 2026-12-10 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 1 HIGH, 7 MEDIUM, 3 LOW avant remédiation.
  Remédié dans la fiche : reprise de 85-7a après sa P7 — un 0 saisi est une TVA facturée nulle, vide vaut l'attendue
  (H1, AC-6, AC-10, Q-7b-2, AC-19), refus de compte de TVA `SUPPLIER_VAT_ACCOUNT_INVALID` / `CONFIGURATION_REQUIRED`
  (M1, Contexte, AC-14), `details.uncountedLines` (M2, Contexte, AC-2, AC-12), schéma des vecteurs et parts par ligne
  (M3, AC-10) ; forme de la ligne de TVA seule comme état d'écran, sans quoi le garde ne peut pas la refuser (M4, AC-9,
  C-7b-10) ; contexte de proposition d'achat dans le paramètre de 85-4b (M5, AC-4, C-7b-11) ; dialogue de validation
  fermé avant la lecture du refus (M6, AC-14) ; garde i18n « deux totaux » et clés `-line-ht` (M7, AC-11) ; LOW : type
  d'écran et clé par `_uid` (AC-15), `codesDAchat` à paramètre de forme (AC-3), appels de `libelleTauxHorsDate` (AC-13),
  lecture de la quantité et du prix réemployée (AC-10). Statut `drafted` (HIGH et MEDIUM remédiés : une passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW
  avant remédiation. Remédiation de la P2 relue au code : `[id]/+page.svelte:551` (`validateOpen = false` dans le
  `catch`), `:1022` (`validateError`), `i18n-un-repli-par-cle.test.ts:372-375`, `SupplierInvoiceForm.svelte:1210`
  (placeholder `-line-ht`), `:1225`, `:1233`, `:1230`, `:1244`, `new/+page.svelte:179`, `[id]/edit/+page.svelte:168`,
  `supplier-invoice-form.ts:73`, `:82` ; 85-7a après sa P8 (`ebf3c803e`) : AC-5 (0 saisi = TVA nulle), AC-7 (part
  nulle jamais écrite), AC-10 (`uncountedLines`), AC-15 (schéma des vecteurs), AC-17 (`SUPPLIER_VAT_ACCOUNT_INVALID`,
  `CONFIGURATION_REQUIRED` sans `details`) ; fichier d'epic (`026610615`, noms partagés de l'achat). Findings remédiés :
  (M1) AC-13 : les deux appels de `libelleTauxHorsDate` recevaient un taux « déjà formaté » alors que 85-4b AC-18 les
  convertit et fait passer le taux **brut**, la fonction formatant elle-même — double formatage ; réaligné, test et
  mutation à l'AC-19 ; (M2) AC-14 : « ne se ferme plus sur ce refus » sans référent — les refus qui gardent le
  dialogue ouvert sont nommés, les autres et l'issue inconnue gardent le traitement actuel, test à l'AC-19. LOW :
  Contexte, `details` de `SUPPLIER_VAT_ACCOUNT_INVALID` complétés (`role` en valeur d'`AccountRole`, `setting`) et
  `CONFIGURATION_REQUIRED` sans `details` ; AC-15, `:1186` → `:1187` ; AC-10, `quantityOf`/`unitPriceOf` privées
  aujourd'hui et typées sur la requête ; AC-6, phrase de l'écart (« attendue 8,10 », non un taux). Valeurs grepées :
  « vaut absent », `not_configured`, `wrong_role` (reste : `reason: "wrong_role"`, la valeur que rend 85-7a), « 0 =
  attendue » (reste : relevé daté de la P1), `:1186` (reste : l'étendue `1186-1297` du Contexte, juste), « déjà
  formaté » (reste : l'interdit écrit à l'AC-13), « dans le dialogue ». Statut `drafted` (des MEDIUM remédiés : une passe
  de plus).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW
  avant remédiation. Remédiation de la P3 relue au code : `[id]/+page.svelte:543` et `:551` (`validateOpen = false`
  avant `rereadAfterUnknownOutcome` et `validateError`), `:1022`, `:1182`, `:1187`, `SupplierInvoiceForm.svelte:1210`,
  `:1225`, `:1230`, `:1233`, `:1244`, `new/+page.svelte:179`, `[id]/edit/+page.svelte:168`, `supplier-invoice-form.ts:73`,
  `:82` (privées), `i18n-un-repli-par-cle.test.ts:368-375` (assertions `:372-375`) ; 85-4b AC-18 (`HEAD`, l. 366-400)
  et 85-7a AC-17 et C-7a-20 après P8 (`details.role`, `details.setting`, `CONFIGURATION_REQUIRED` sans `details`).
  Sens de `details.rates` vérifié au code : les taux **hors vigueur** à la date (`errors.rs`, « Taux de TVA hors
  vigueur »), donc la marque par `details.rates` est juste. Findings remédiés : (M1, introduit par la P3) AC-14 : la
  remédiation de la P3 a retiré « (dans le dialogue) » sans dire où la fiche marque les lignes de
  `VAT_RATE_NOT_VALID_AT_DATE` ; la règle « lignes sans code » du formulaire n'y marque aucune ligne (à la validation,
  la ligne porte un code) — la fiche liste désormais les lignes dont `vatRate` figure dans `details.rates`, test à
  l'AC-19 ; LOW : Contexte, 85-7a relu « aux validations P3 et P4, état après sa P8 (`ebf3c803e`) » (était P2, P7) ;
  AC-13, « disparaissent » ne vaut que pour les sites `0%`, `{r.rate}%`, `{line.vatRate}%`, les deux appels de
  `libelleTauxHorsDate` restent (seule l'enveloppe `readableAmount` part) ; AC-11, garde i18n `:372-375` (la ligne
  `:372` porte `colTotal`). Valeurs grepées : `libelleTauxHorsDate`, `readableAmount`, `1186`, `1187`, `373-375`,
  `formatVatRate`, `vaut absent`, `sumTtc`, `{r.rate}%`, « dans le dialogue » (restent : relevés datés et interdits
  écrits). Hors fiche, signalé : `85-7a` C-7a-19 parle encore de « 85-7b AC-6, AC-10 et Q-7b-2 … à reprendre là-bas »,
  repris ici ; registre `epic-85-choix-autonomes.md` ne porte que C-7b-1 à C-7b-3 (C-7b-4 à C-7b-11 à reporter par
  l'orchestrateur). Statut `drafted` (un MEDIUM remédié : une passe de plus).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation. Remédiation de la P4 relue (AC-14, AC-13, AC-11, Contexte, AC-19) ; sens de `details.rates` relu au code :
  chaînes de `taux_affiche` (`kesh-db errors.rs:35`, `normalize` puis deux décimales au moins). Findings remédiés :
  (M1, introduit par la P4) AC-14 : la liste des lignes « dont `vatRate` figure dans `details.rates` » ne disait pas la
  comparaison, or `details.rates` porte des chaînes à deux décimales (`8.10`) et la ligne `8.1` — une égalité de chaînes
  ne marque rien ; comparaison par valeur décimale écrite aux deux sites (AC-14, refus au formulaire et à la fiche), test
  à l'AC-19 avec mutation ; (LOW) AC-4 : la phrase conditionnelle « que 85-4b nomme `venteDe` » était périmée depuis la
  P8 de 85-4b (`aefc19dfb`, C-4b-15 : contexte de document discriminé, variante de vente seule) — elle renvoie à C-4b-15 ;
  le grep de la valeur `venteDe` ne laisse que la mention de l'ancienne forme à convertir. Lignes lues citées dans le
  rapport de passe. Statut `drafted` (un MEDIUM remédié : une passe de plus).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW avant
  remédiation. Remédiation de la P5 relue : AC-14 (comparaison par valeur décimale aux deux sites) et `taux_affiche`
  (`kesh-db errors.rs:35` : `normalize` puis deux décimales au moins, `8.1` → `8.10`) ; `details.rates` construit au
  serveur par `taux_affiche` (`kesh-api errors.rs:3619` et `:3657`) ; AC-4 renvoyant à C-4b-15 (85-4b, `aefc19dfb`,
  contexte de document discriminé à `ligne 569-574` de sa fiche, relu). Finding remédié : (LOW) AC-19, la marque par
  `details.rates` du formulaire n'avait ni le cas `8.1` / `["8.10"]` ni sa mutation, seulement la fiche ; cas et mutation
  ajoutés au formulaire. Valeurs grepées : `details.rates`, `venteDe` (reste : la seule mention de conversion, AC-4),
  `8.10`, `purchase_document`, `taux_affiche`. Statut `ready-for-dev` (0 finding au-dessus de LOW).
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-13, AC-5, AC-11, dépendances, test des refus : `formatVatRate(d, locale)` remplacé par `formatSwissRate` et la clé `common-vat-rate` de 85-4b ; espace insécable retiré ; test par locale (fr, de, it, en). Décompte : 6 sites réécrits, 0 finding au-dessus de LOW après revue. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — **Validation P7 (intégration de la reprise)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW avant remédiation.
  Passe d'intégration, modèle A ; hors plafond si la fiche a déjà eu huit passes (décision du coordinateur). Points
  intégrés : (87, n° 14) complétion par `SupplierInvoiceForm` sur `supplier-invoices/new?document=`, vérifiée au code
  (`import/+page.svelte:585`, `new/+page.svelte:278-297`) : Contexte, AC-15, AC-19, C-7b-12 ; (E86-19) AC-7, AC-8, AC-10,
  AC-11 bornés à l'année effective, `data-testid` des éléments que 86-4b masque, test, C-7b-13 ; (E86-24, E86-28) aucun
  `formatVatRate` frontend (encore présent à `product-helpers.ts:43`, retiré par 85-4b), test d'inventaire (AC-13,
  AC-19). LOW remédiés : formateur unique sans garde mécanique (inventaire ajouté) ; AC-10 ne disait pas ce que le
  masque laisse (Net, TVA facturée, Brut). Valeurs grepées : `formatVatRate`, `supplier-line-`, `completeImport`.
  Statut `drafted` (une passe ciblée suivra).
- 2026-12-10 — **Validation P8 (ciblée sur la P7, passe ciblée, modèle C)** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 0 LOW dans la
  fiche ; MEDIUM remédiés. Lentille unique : les remédiations de la P7, relues au code et aux fiches sœurs. Vérifié
  juste au code : `import/+page.svelte:585` (lien `new?document=`), `new/+page.svelte:177` (`completeImport(doc.id, req)`
  avec la même `req` que `createSupplierInvoice`), `new/+page.svelte:278-297` (deux montages de `SupplierInvoiceForm`),
  `SupplierInvoiceForm` importé seulement par `new` et `[id]/edit`, `formatVatRate` défini à `products/product-helpers.ts:43`.
  MEDIUM 1 (introduit par la P7) : le Contexte disait que 87-1b lit « le statut à la date que cette story expose
  (C-7b-12) », contradictoire avec C-7b-12 (c'est 85-4b qui l'expose en prop) — remédié au Contexte. MEDIUM 2 (lacune
  de la P7) : les `data-testid` ne couvraient que les lignes ; le masque de 86-4b AC-7 vise aussi les totaux (form
  AC-10, fiche AC-11), qui n'en avaient pas — remédié : `supplier-total-deductible`, `supplier-total-non-deductible`,
  `supplier-total-acquisition-tax` (AC-10, AC-11, AC-19). Valeurs grepées : `supplier-line-`, `supplier-total-`,
  `completeImport`, `formatVatRate`, `auTauxNet`. Axes exercés : code des montages et de la complétion, fiches 86-4b,
  87-1b, 85-4b, 86-4a (`VAT_DOCUMENT_NOT_CODED`), reprise `a-reprendre-epic-85.md` (E86-19, E86-24, E86-28, point 14).
  Axes non exercés : les AC non touchés par la P7 (relecture complète), 85-7a, le test d'inventaire (non écrit).
  Incohérences d'autres fiches, signalées et non remédiées ici : 86-4b AC-7 ne nomme aucun `data-testid` (il masque
  « les éléments » sans identifiant) ; 86-4b et `a-reprendre-epic-85.md` (E86-19) citent « 85-7b AC-3 à AC-6 » / « AC-3,
  AC-4 » pour ce qui est AC-7 et AC-8 de cette fiche.
  Statut `drafted` (des MEDIUM remédiés : une passe de plus).
- 2026-12-10 — **Validation P9 (ciblée sur la P8)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant remédiation ; tous remédiés
  dans la fiche. Lentille unique : les remédiations de la P8 (`git show 55fd8fb8d`). Contexte et C-7b-12 désormais
  concordants (85-4b expose le statut en prop, `85-4b` Contexte l. 119-122 relu). MEDIUM : l'impôt sur les acquisitions d'une
  ligne de la fiche (AC-11) n'avait aucun `data-testid`, alors que 86-4b AC-7 le masque — même défaut que celui remédié en
  P8 pour les totaux ; `supplier-line-acquisition-tax` posé (AC-11, AC-19). LOW : AC-10, la phrase « et compare le brut au
  montant du QR » se rattachait par erreur aux `data-testid` (reformulée) ; C-7b-13 ne nommait que des lignes (lignes et
  totaux, formulaire et fiche). Valeurs grepées : `supplier-line-`, `supplier-total-`, `acquisition-note`, `C-7b-12`.
  Passe ciblée, modèle B. Statut `drafted` (un MEDIUM remédié : une passe de plus).
- 2026-12-10 — **Validation P10 (ciblée sur la P9)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation ; tous remédiés
  dans la fiche. Lentille unique : les remédiations de la P9 (`git show 19152e374`), relues au code et aux fiches sœurs.
  MEDIUM (même classe que la P9, côté formulaire) : AC-8 montre le montant de TVA due d'une acquisition sans `data-testid`,
  alors que C-7b-13 et 86-4b AC-7 veulent masquer ce montant en année au taux net ; la fiche l'a depuis la P9, le formulaire
  non — `supplier-line-acquisition-tax` posé au formulaire (AC-8, AC-19). LOW : AC-19, énumération des `data-testid` de
  formulaire mal ponctuée (virgule et « et » mêlés) — reprise. Valeurs grepées : `acquisition-tax`, `acquisition-note`,
  `supplier-line-`, `C-7b-13`. Passe ciblée, modèle C. Statut `drafted` (un MEDIUM remédié : une passe de plus).
- 2026-12-10 — **Validation P11 (ciblée sur la P10)** : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 0 LOW avant remédiation ; tous
  remédiés dans la fiche. Lentille unique : la remédiation de la P10 (`git show 4cfa55227`), juste (AC-8 et AC-19
  portent `supplier-line-acquisition-tax` au formulaire, AC-19 correctement ponctuée) ; puis l'inventaire clos des
  montants et mentions valables en année effective seulement, formulaire et fiche, lignes et totaux, écrit à C-7b-13.
  Trois éléments de la même classe sans `data-testid` : (M1) la part déductible d'une acquisition (AC-8) — rattachée aux
  éléments de l'AC-7 ; (M2) l'aide du compte de charge d'une TVA seule (AC-9), que 86-4b AC-7 réécrit —
  `supplier-line-vat-only-note` ; (M3) le taux de l'impôt sur les acquisitions et son signal (AC-5) —
  `supplier-line-acquisition-rate`. AC-19 étendue. Valeurs grepées : `supplier-line-`, `supplier-total-`,
  `acquisition-rate`, `vat-only-note`, `C-7b-13`. Passe ciblée, modèle B. Statut `drafted` (des MEDIUM remédiés : une
  passe de plus).
- 2026-12-10 — **Validation P12 (ciblée sur la P11)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation ; tous
  remédiés dans la fiche. Lentille unique : la remédiation de la P11 (`git show 1934ee8d3`), juste pour les trois éléments
  posés (`supplier-line-acquisition-rate`, `supplier-line-vat-only-note`, rattachement de la part déductible d'une
  acquisition), AC-19 cohérente avec le tableau de C-7b-13. MEDIUM : l'inventaire se disait clos, mais la phrase de
  l'AC-2 (« année non comptée ») que AC-2 promet aux explications de l'acquisition et de la TVA seule n'avait d'élément
  que pour l'acquisition ; l'AC-9 n'en disait rien pour la TVA seule, et l'aide du compte de charge, seul élément
  désigné, ne porte pas ce que 86-4b réécrit (« la ligne de TVA d'importation dit ») — un seul élément
  `supplier-line-vat-only-note` pour l'aide et la phrase (AC-9, AC-8, tableau). LOW : T3 à T5 sans renvoi aux
  `data-testid` — repris. Valeurs grepées : `supplier-line-`, `supplier-total-`, `vat-only-note`, `acquisition-note`,
  `C-7b-13`. Passe ciblée, modèle C. Statut `drafted` (un MEDIUM remédié : une passe de plus).
- 2026-12-10 — **Validation P13 (ciblée sur la P12)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW avant remédiation ;
  remédié dans la fiche. Lentille unique : la remédiation de la P12 (`git show 09d2a81e5`), juste — AC-8 place la phrase
  de l'AC-2 dans `supplier-line-acquisition-note` (déjà ainsi au tableau depuis la P11), AC-9 réunit l'aide du compte de
  charge et cette phrase dans `supplier-line-vat-only-note`, tableau de C-7b-13, AC-19 et T3 à T5 concordants ; le
  réécrit d'86-4b ne perd rien (au taux net, la ligne entre en charge, ce que la phrase de l'AC-2 dit d'une année non
  comptée). LOW : l'en-tête de l'inventaire de C-7b-13 ne nommait que des mentions « d'année effective », alors que la
  phrase de l'AC-2 y entre par l'élément qui la porte — précisé. Valeurs grepées : `vat-only-note`, `acquisition-note`,
  `non comptée`, `uncountedLines`, `C-7b-13`. À reprendre ailleurs (déjà signalé en P12) : la fiche 86-4b ne nomme aucun
  de ces `data-testid` et cite encore « 85-7b AC-3, AC-4 » et « AC-5 ». Passe ciblée, modèle B. Statut `ready-for-dev`
  (0 finding au-dessus de LOW).
- 2026-12-14 — **Développement** (agent de développement, non interactif). Étape 0, lignes lues et ce qui en est fait :
  - fichier `issues-a-ouvrir.md`, « Pour 85-7b (coordinateur, 2026-12-13) : la fixture d'écran jeu-suisse.test-helper.ts
    (29 codes) à mettre à jour avec SANSIP ; l'écran propose « sans TVA » / « acquisition » et affiche l'avertissement
    fournisseur étranger » → fixture à 30 codes (C-7b-20), `SANSIP` offert par `codesDAchat`, avertissement
    `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` dans la table (AC-12) ;
  - même fichier, « Pour 85-7b (85-7a P5 LOW-2) : GET /vat-codes/proposal?context=purchase_document ne connaît pas la TVA
    de la ligne et peut rendre SANSIP ; l'écran ne doit pas l'appliquer à une ligne qui porte une TVA » → C-7b-14 ;
  - même fichier, « 85-7a P1 : L6 (release) — une année réglée en TTC ferait lire comme bruts les nets envoyés par
    l'écran actuel : 85-7a ne sort pas sans 85-7b » → tenu : la convention part toujours (AC-1) ;
  - registre `epic-85-choix-autonomes.md`, C-0-17 (SANSIP, aucune exemption des lignes à taux 0, avertissement fournisseur
    étranger) → appliqué ; aucune contradiction fiche / registre relevée ;
  - Contexte de la fiche relu au code de 85-7a fusionnée (`12220b6b8`) : `docs/api-external.md` § « Les factures
    fournisseur codées » (requête, réponse, refus, avertissements, `details.uncountedLines`), `SupplierInvoiceResponse`
    (`warnings` absent du `GET`, décimaux en chaînes), `avertissement_ecart_de_ligne` (montants dans `details`) ;
  - AC-13 : `formatSwissRate` présent (`shared/utils/amount-format.ts:76`) ; la clé `common-vat-rate` et `libelleTaux`
    venaient de 85-4b (non fusionnée à l'ouverture) → C-7b-15 ; les deux appels de `libelleTauxHorsDate` passent le taux
    **brut** (relevé : déjà ainsi après 85-4b) ;
  - AC-10 : `crates/kesh-core/tests/fixtures/achat-vecteurs.json` présent (13 vecteurs, trois formes, deux conventions) ;
  - charte d'interface (`origin/main`, PR #2081) et ses écarts : l'écran suit FO1 (libellé au-dessus des champs neufs),
    FO2 (« (facultatif) »), FO4 (refus sous le champ, message serveur en tête), BO1/BO2 (un seul bouton plein), TE8 (page
    de saisie), aucun champ ajouté à un dialogue ; écarts existants laissés (pas d'« Annuler » en pied, dates natives
    FO6, tableau de la fiche fait main TA1) — ils sont au fichier des écarts (`/supplier-invoices/new`,
    `/supplier-invoices/[id]`), aucun composant commun touché.
  Reprise de la tête de l'epic (85-4b remédiée, `ad7b04a40`) fusionnée (`fbd396e60`, catalogues : les deux blocs gardés ;
  `i18n-keys.test.ts` : les deux intentions, `sitesTotal` recompté par la garde) ; « Appliquer » repris en `Button`
  variante lien et nom seul du code proposé (`f06b2e988`) ; `DocumentFooter` et `PagePanel` non employés.
  Statut `review`.
- 2026-12-14 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 7 LOW. Prémisses relues
  au code ; tout est corrigé dans la story (aucun rejet) :
  - **M1** (`vat-assistant.ts:213-233`, `vat-code-select.ts` `optionsDuSelecteur`, relus) : un seul prédicat d'écran
    `codeSansImpotPrealable`, déplacé dans `features/vat-codes/vat-code-select.ts` (réexporté par
    `supplier-invoice-form.ts`) ; en méthode connue autre qu'effective, le code sans impôt préalable n'est ni offert
    ni compté par `optionsDuSelecteur` (donc ni par le sélecteur ni par `codeSelectorShown` de l'assistant de
    l'écriture) *(annoté le 2026-12-14, revue de code P3 : ce correctif ne couvrait que le sélecteur — la proposition
    du défaut du compte posait encore ce code en TDFN et au forfait ; MEDIUM-1 de la P3)* ; les trois tests de l'Epic 82 rendus à `jeuSuisse()` (30 codes) et l'option `sansImpotPrealable` de la
    fixture retirée, avec son commentaire (L7) ; `VatProposalLine.test.ts` réécrit sur le jeu réel (SANSIP offert sous
    « Autres codes… » d'une société non inscrite, voulu par 85-7a) ; l'attente de `vat-code-select.test.ts:118` et la
    table type × méthode suivent la règle ; test « SANSIP seul n'ouvre le sélecteur d'un achat qu'en méthode effective ».
  - **M2** (`vat-code-select.ts:128`, relu) : `codesDAchat({ tvaSeule })` exclut le code sans impôt préalable ; test.
  - **M3** (Q-7b-3, confirmée comme défaut par le coordinateur) : état d'écran `_rateTouched` (jamais envoyé) — une ligne
    neuve au taux non touché reçoit la proposition placée, au taux de son code ; dès qu'un taux est choisi, règle de
    compatibilité (« non appliqué ») ; ligne relue = touchée ; tests (placée au taux 8,10 ; taux choisi 2,60 → non
    appliquée) ; Q-7b-3 révisée en conséquence (voir ci-dessus) ; E2E (1) et (7) le constatent.
  - **M4** : captures — « société non assujettie » prise avant l'envoi (distincte du refus de taux), « fiche validée »
    après la disparition des notifications ; ajoutées : complétion d'une pièce importée, ligne « sans impôt préalable »,
    fiche au numéro TVA du fournisseur avec l'avertissement « fournisseur étranger » (E2E (6) et (7)) ; compte rendu
    corrigé (L6).
  - **M5** : les parts déductible / non déductible (et l'impôt sur les acquisitions) ne se montrent qu'avec la colonne
    *Code*, formulaire et fiche ; tests (formulaire et fiche d'une société non inscrite).
  - **M6** : sur la fiche d'une facture fournisseur, un avertissement de groupe se dit « Écriture d'achat, groupe de TVA
    N : … » (contexte `piece: 'supplier-invoice'`, deux entrées `/group`, quatre locales ; le texte de 85-4b est
    inchangé, testé) ; **base du serveur vérifiée, juste** : `tva_attendue` (`kesh-core/src/accounting/vat_lines.rs:912`)
    = `scinder_tva(line_vat_amount(base, taux), pct).0` sur la base nette du groupe ; pour la ligne de la capture (TTC
    50.00, code à 8,1 % déductible à 50 %, TVA facturée « 0 »), net = brut = 50.00, attendue 50 × 8,1 % = 4.05, part
    déductible `lineVatAmount(4.05, 50)` = 2.03, trouvée 0.00 : l'avertissement est vrai ; sans saisie, net 46.25, TVA
    3.75, part 1.88 = l'attendue, aucun avertissement. Aucune issue serveur.
  - **LOW** : L1 test « SANSIP placé sans TVA saisie » (aucun champ *TVA facturée*, aucun `vatAmount`) ; L2 un seul
    prédicat et une garde de parité avec la ligne `purchase / none / none` de `HORS_ASSUJETTISSEMENT`
    (`exigeLAssujettissement`) ; L3 `Amount` pour les montants neufs de la fiche, total en `Amount strong` et
    `font-semibold`, champs *TVA facturée* et *Valeur déclarée* alignés à droite ; L4 `SUPPLIER_LINE_VAT_NOT_ALLOWED`
    nommé dans le dialogue de validation ; L5 manuel (proposition sur ligne neuve, « sans impôt préalable » ou
    « acquisition », avertissement fournisseur étranger, pas de SANSIP au taux net) ; L6 compte rendu ; L7 fixture.
  Mutations jouées (`vitest-p1-mutations`, 19 rouges dans 5 fichiers, annulées) : filtre « hors effective » retiré ;
  exclusion de la TVA seule retirée ; placement au taux non touché retiré ; parts montrées sans colonne ; texte de groupe
  retiré. Gates au `9d755884b` (dernier commit de code) : Vitest ciblé `vitest-p1` (69 fichiers, puis la table type ×
  méthode corrigée), svelte-check 0 erreur ; `front.sh review-p1` vert (523 fichiers, **9240 tests**, check 0 erreur,
  lint, build) ; E2E partiel `e2e-review-p1` (14 specs, dont `vat-assistant` et `journal-entry-line-attributes`)
  **65 passés** ; nextest ciblée (catalogues : `kesh-i18n`, `textes_coherents`, `i18n_e2e`, `vat_codes_libelles`)
  **121/121** ; aucun fichier Rust touché (cargo fmt et clippy sans objet).
- 2026-12-14 — **Revue de code P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, tous du périmètre,
  corrigés en un lot (prémisses relues au code) :
  - **L1** (`SupplierInvoiceLine.svelte:192`) : *Prix HT/TTC* aligné à droite (FO7), comme la TVA facturée et la valeur
    déclarée.
  - **L2** (`[id]/+page.svelte:1362-1364`) : `<tfoot>` réindenté, `colspan={8}` (la ligne n'existe qu'avec la colonne).
  - **L3** : l'avertissement de groupe de la fiche fournisseur nomme le **code** du groupe (« Écriture d'achat, code TVA
    <libellé du code, taux et chiffre> : … ») — `groupesDesCodes` (`supplier-invoice-detail-vat.ts`) : l'écriture numérote
    les codes de la pièce dans l'ordre de leurs identifiants (85-7a, `docs/api-external.md`), le groupe N est le N-ième
    code distinct des lignes ; quatre locales ; tests (table, fiche, fonction).
  - **L4** : captures sans l'en-tête collant (`.sticky` figé le temps de la capture ; formulaire capturé seul sur les
    pages de saisie) ; complétion illustrée sur un cas juste (92.51 HT + 7.49 = 100.00, montant du QR, aucun écart) ;
    colonne *Code TVA* élargie (quatre colonnes de la grille, description réduite à trois). Reste : le champ fermé du
    sélecteur commun tient sur une ligne et perd le code d'un libellé long à 1280 px — écart écrit au fichier d'epic,
    § *Reprises pour l'epic d'écran* (composant commun).
  - **L5** : tests de `_rateTouched` — ligne relue d'un brouillon (taux 0) = touchée (proposition non appliquée, taux
    gardé, rien d'envoyé de plus) ; compte changé après le choix d'un taux (nouvelle proposition non appliquée, taux
    choisi gardé). Mutation `_rateTouched: true → false` dans `formLineFromResponse` jouée : rouge (`vitest-p2-mutation`,
    1 test), annulée.
  Gates au `2e1ef0cda` (dernier commit de code ; le commit suivant ne touche que l'E2E) : `front.sh review-p2` vert
  (523 fichiers, **9243 tests**, check 0 erreur, lint, build) ; E2E partiel `e2e-review-p2` (4 specs) **27 passés**, puis
  `e2e-review-p2b` (spec neuve, captures reprises) **7 passés** ; nextest ciblée des catalogues **121/121**.
- 2026-12-14 — **Revue de code P3** (passe ciblée sur la remédiation P2, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  1 LOW, du périmètre, corrigés. Prémisses relues au code avant tout : `SANSIP` valable en toutes méthodes
  (`vat_codes.rs:443`, `:670-671`) ; défaut du compte posé sans contrôle de méthode (`accounts.rs`
  `check_default_vat_code_in_tx`) ; `proposer_code` (`kesh-core`, `vat_lines.rs:322`) retenait le défaut si
  `methods.contains(methode) && admis(defaut)` ; l'écran plaçait la proposition (`onProposal`, `codesDAchat` non
  filtrés par méthode). Année non servie (`service_documents_codes` : `NonServi` en TDFN et au forfait) :
  `preparer_lignes` ne lit pas le service, la proposition était donc **posée et écrite** sur la ligne de la pièce
  (`vat_code_id`) ; l'écriture comptable de l'année, non codée, n'en dépendait pas.
  - **MEDIUM-1** : une seule règle, `offert_a_la_methode` (`kesh-core`, `vat_lines_documents.rs`), lue par
    `GenreDeDocument::admet_a_la_methode` dans `proposer_code` (rangs « compte » et « équivalence » à une date
    assujettie) : sert la route `GET /vat-codes/proposal?context=purchase_document`, le brouillon et la proposition de
    `VAT_CODE_REQUIRED` (tous par `proposer_pour_une_ligne_d_achat`) ; non assujetti inchangé (85-7a), écriture
    manuelle (genre absent) inchangée. Écran : `codeOffertALaMethode` (`vat-code-select.ts`), lu par
    `optionsDuSelecteur` et par `onProposal` (méthode de la réponse). Tests : `kesh-core` (`l_achat_sans_impot_prealable`),
    e2e TDFN 2025, forfait 2024 et effective 2026 (`les_annees_non_servies_gardent_l_ecriture_actuelle` : brouillon et
    route), Vitest `onProposal` en `net_tax_rate` et `flat_rate`. Manuel FR et `docs/api-external.md` : « ni offert ni
    proposé ». Mutations jouées puis annulées : règle de méthode ignorée côté serveur (`nextest-p3-mutation` : 2 rouges,
    le test `kesh-core` et l'e2e) ; méthode de la réponse ignorée côté écran (`vitest-p3-mutation-methode` : 1 rouge).
  - **LOW-1** : mutation du `onchange` qui pose `_rateTouched` (`SupplierInvoiceLine.svelte:285`, `true → false`) :
    rouge (`vitest-p3-mutation-onchange` : 2 tests, dont « compte changé après le choix d'un taux »), annulée.
  Gates : `cargo fmt` et `clippy -D warnings` verts ; nextest complète (profil ci, `review-p3-nextest`) **8971 passés**,
  29 ignorés ; `front.sh review-p3` vert (523 fichiers, **9244 tests**, check, lint, build) ; E2E partiel
  `e2e-review-p3` (4 specs) **27 passés**.
- 2026-12-14 — **Revue de code P4** (passe ciblée sur `3be637b0a`, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW
  (rapport `85-7b-review-p4.md`). Tous les appelants de `proposer_code` relus : seul le genre Achat est touché, aucun
  genre ne perd de proposition légitime. **LOW-1** (périmètre, texte) corrigé par l'orchestrateur, sans code de
  production : `rapports-comptables.tex` dit l'exception (une facture fournisseur ne propose pas SANSIP dans une année
  au taux de la dette fiscale nette ou au taux forfaitaire), phrase propre, mesure de langage clair inchangée.
  **LOW-2** (hors périmètre) : les chemins sans genre (route de proposition sans contexte, écriture manuelle,
  assistant, fournisseur de paiement) proposent encore SANSIP en TDFN et au forfait côté serveur, le sélecteur commun
  ne l'offrant pas ; aucun effet comptable établi — porté à 85-8 par l'orchestrateur. **Boucle close.** Tendance :
  P1 0/0/6/7 (modèle A) → P2 0/0/0/5 (modèle B, complète) → P3 0/0/1/1 (modèle C, ciblée, axe TDFN) → P4 0/0/0/2 (modèle B,
  ciblée). Gates au dernier commit de code `3be637b0a` : nextest complète 8971, front 9244, E2E partiel 27. Statut
  `done` après fusion (orchestrateur).

## Dev Agent Record

**Fichiers** (de `12220b6b8` à la tête, hors fusions) : `features/supplier-invoices/` — `SupplierInvoiceLine.svelte`
(neuf), `purchase-totals.ts` (neuf, miroir), `supplier-invoice-detail-vat.ts` (neuf, fiche), `SupplierInvoiceForm.svelte`,
`supplier-invoice-form.ts`, `supplier-invoices.types.ts` ; `routes/(app)/supplier-invoices/` — `new/+page.svelte`,
`[id]/+page.svelte`, `[id]/edit/+page.svelte` ; `features/vat-codes/` — `vat-code-select.ts` (`codesDAchat`),
`vat-codes.types.ts` (contexte `purchase_document`), `jeu-suisse.test-helper.ts` ; `features/journal-entries/vat-amount.ts`
(`vatFromGross`) ; `features/invoices/invoice-warnings.ts` (fournisseur étranger, lignes non comptées, montants dans
`details`) ; catalogues des quatre locales ; manuel FR `factures-fournisseurs-et-paiements.tex` (§ *Le code TVA des
lignes*, aucun PDF) ; tests : `purchase-totals.test.ts`, `supplier-invoice-detail-vat.test.ts`,
`SupplierInvoiceForm.vat.test.ts`, `[id]/supplier-invoice-vat-page.test.ts` (neufs), et les fichiers de test existants
adaptés (formulaire, pages, gardes i18n et d'inventaire) ; E2E `tests/e2e/supplier-invoice-vat-codes.spec.ts` (neuf).

**Gates réellement exécutés** (journaux `kesh-gate-logs/epic-tva/epic-85/e857b/`) :
- rouge constaté avant le code (`vitest-rouge`) : 29 tests rouges et 2 fichiers en échec de chargement ;
- Vitest ciblés : `vitest-1` (97 rouges, corrigés), `vitest-2` (4 rouges, corrigés), `vitest-3` 625/625 ;
- mutations jouées ensemble, chacune sur un test distinct (`vitest-mutations`, 17 rouges dans 8 fichiers), annulées :
  filtre de genre de `codesDAchat` retiré ; `ratesMatch` par égalité de chaînes ; « 0 » saisi envoyé comme absent ;
  `uncountedLines` non nommées ; calcul hors miroir (attendue HT en TTC) ; `libelleTauxHorsDate` recevant le taux
  formaté ; `vatCodeId` omis dans la branche `document` de la complétion ;
- **au dernier commit de code `f06b2e988`** (après la fusion de l'epic) : `front.sh final3` — check 0 erreur
  (31 avertissements existants), lint-i18n-ownership vert, test:unit **523 fichiers, 9231 tests**, build vert ;
  E2E partiel `e2e-final3` (12 specs : la neuve, les neuf des factures fournisseur, `journal-entry-vat-codes`,
  `invoice-vat-codes`) **52 passés** ; nextest complète `final3` **8971/8971 passés, 29 ignorés** ;
- après, commit de test seul `c41a4d8b8` : Vitest ciblé `vat-code-select.test.ts` 68/68.
Mutations E2E (vatCodeId, pricesIncludeVat, declaredBaseAmount, vatAmount sur acquisition) **non jouées** au niveau E2E :
leurs équivalents Vitest le sont (ci-dessus).

**Écarts à la fiche** :
- captures (AC-18) sous `kesh-gate-logs/epic-tva/epic-85/85-7b/captures/` : pièce TTC (TVA facturée, écart), part non
  déductible, acquisition, TVA d'importation (garde), refus de taux à la date, dialogue `VAT_CODE_REQUIRED`, fiche
  validée, société non assujettie ; **manquent** la complétion d'une pièce importée (même composant, aucun état propre)
  et une fiche portant un numéro TVA de fournisseur (testé en Vitest) ; aucune figure ajoutée au manuel (aucun PNG
  commité) ; *(annoté à la revue P1, L6 : « société non assujettie » et « refus de taux » étaient alors le même écran ;
  depuis la remédiation P1, onze captures distinctes, complétion, ligne « sans impôt préalable » et fiche au numéro TVA
  du fournisseur comprises)* ;
- `docs/api-external.md` inchangé : aucun contrat neuf (l'écran emploie celui de 85-7a) ;
- E2E (4) : le taux hors liste est obtenu par l'écran (date de 2023, taux 7,7 %, date ramenée en 2026), sans montage API ;
- inventaire `formatVatRate` (AC-13, AC-19) : tenu par la garde existante `shared/ecriture-des-taux.test.ts`, qui lit
  tout `frontend/src` (le test d'inventaire propre d'abord écrit la doublait et en portait la chaîne : retiré) ;
- trois fichiers de test de l'Epic 82 (`vat-assistant.test.ts`, `VatAssistant.test.ts`, `VatProposalLine.test.ts`)
  emploient le jeu d'avant `SANSIP` (`jeuSuisse({ sansImpotPrealable: false })`) : avec `SANSIP`, leur règle
  « sélecteur masqué hors assujettissement » ne tient plus — issue proposée au rapport.

**Choix** : C-7b-14 à C-7b-20, Q-7b-3 (ci-dessus).
