# Story 85-4a : Articles et factures client codés — serveur

Status: done

Epic 85 « Les documents codés » (TVA-5, story 5.2 de la conception, côté serveur). **refs #396.** Aucune migration
(colonnes de 85-2). L'écran est 85-4b, l'impression 85-6.

## Story

En tant que **comptable d'une société assujettie**,
je veux **que chaque ligne de facture porte un code TVA proposé par l'article ou le compte de produit, et que la
validation écrive des lignes d'écriture codées**,
afin que **le décompte, tiré du grand livre par l'Epic 83, compte mes factures sans recodage**.

## Contexte

- Conception § 1.3 (ordre de proposition : saisi → article → défaut du compte, équivalent pour la méthode ; contrôles),
  § 1.6 (« la validation écrit des lignes codées, une ligne de TVA par code, liée à sa base ; le taux est contrôlé à la
  date du document » ; `vat_rate` instantané recalculé depuis le code), § 9.2 (ligne TVA-5 : `VAT_CODE_REQUIRED`).
- Plan des factures : point 1 (pays figé), 2 (numéro TVA du client sur le contact, repris sur la facture), 4
  (avertissement pays et code : signaler, jamais bloquer), 10 (numéro TVA du fournisseur sur le contact), 12-14 (type
  de prix de l'article, copié sur la ligne).
- Existant (lignes lues au développement de la fiche) :
  - proposition pure `kesh_core::accounting::vat_lines::proposer_code` (`vat_lines.rs:247`) : le code saisi, puis
    l'article, sont **rendus tels quels, sans aucun filtre** (l. 259-264) ; `EntreeProposition.article` est un simple
    `Option<i64>` « toujours `None` jusqu'à TVA-5 » (l. 212-214) ; le défaut du compte, lui, n'est proposé que s'il est
    actif et valide pour la méthode (ou admis hors assujettissement) ;
  - wrapper `kesh-db` `repositories::vat_lines::proposer_code` (`vat_lines.rs:218`, par `accountId`) et
    `proposer_code_du_defaut` (`:249`) : ce dernier **fixe `saisi: None, article: None`** dans l'`EntreeProposition`
    qu'il construit (l. 287-294) et ne reçoit que le défaut du compte ; appelants hors tests : la route
    `GET /vat-codes/proposal` (`vat_codes.rs:578`), `contrepartie_tva.rs:281`, `journal_entries.rs:1546` ;
  - contrôles `controler_lignes` (`kesh-core vat_lines.rs:805`, `kesh-db vat_lines.rs:131`) et `controler_tva_in_tx`
    (`kesh-db vat_lines.rs:176`, appelée par `journal_entries::create_in_tx` dès qu'une ligne porte `vat`), refus des
    rangs 1 à 10 (`CodeRefusTva`, l. 320-361) dont les `details.line` sont des **rangs de lignes d'écriture**
    (`errors.rs:2149-2158`), non des positions de lignes de facture ; plan de codage d'une ligne de contrepartie
    `planifier_codage` (`kesh-core vat_lines.rs:989`, Epic 82 — symétrique de ce qu'écrit la validation) ;
  - **aucun refus n'existe pour un code d'achat sur une ligne de produit** : le seul refus de genre est le rang 8
    (`SaleCodeOnExpenseDebit`, code de vente au **débit d'une charge**, `vat_lines.rs:586`) ; aucun code
    `VAT_SALE_CODE_EXPECTED` n'existe au dépôt (grep) ;
  - taux à la date : `vat_rates::ensure_rates_valid` (`vat_rates.rs:261`), appelé par `validate_invoice`
    (`invoices.rs:2380`, `VatRateBasis::DocumentDate`) et, pour les articles, par `controler_le_taux`
    (`routes/products.rs:36`, `PorteeTaux::NonEchuAu(aujourd'hui)`, `VatRateBasis::Today`) ;
  - écriture de vente : `generate_invoice_journal_lines` (`invoices.rs:1959`) agrège le produit par compte et la TVA
    par taux, sans attribut `vat` (`vat: None`) ; créance en **première** ligne au débit et arrondi en **dernière**
    ligne sont des invariants lus par le règlement, le solde, le rapprochement et l'avoir (doc-comment
    `invoices.rs:2085-2097`) ; `validate_invoice` (`invoices.rs:2223`), seul appelant de production dans les routes
    (`routes/invoices.rs:1032`) avec le seed (`kesh-seed/src/pieges.rs:592`) ; `unvalidate` (`invoices.rs:1647`,
    un seul `UPDATE`, l. 1791-1796, puis `journal_entries::delete_in_tx`) ;
  - **une ligne de facture ne garde pas son article** : `InvoiceLine` / `NewInvoiceLine` n'ont aucun `product_id`
    (`entities/invoice.rs:78-127`), `routes/invoices.rs` ne connaît pas `productId` (grep), et 85-2 n'en ajoute pas ;
    l'Epic 70 écrit la même chose (« la ligne ne garde pas l'article côté serveur », 70-1b-2, lien `_productId`
    à l'écran seulement) ;
  - **les types de ligne** (Story 49-1a) : `priced`, `comment`, `heading` ; un commentaire ou un titre porte des
    valeurs neutres (`line_type` de `InvoiceLine`, `is_priced()`), et `rates_of_priced_lines` (`vat_rates.rs:288`) ne
    contrôle que les lignes chiffrées ;
  - **contacts** : `address_country` (`CHAR(2) NULL`, pays de l'adresse structurée) est lu et écrit ; `contacts.country`
    (`NOT NULL DEFAULT 'CH'`, migration `20260418000001`) **n'est ni dans l'entité `Contact` ni écrit par aucune
    route : il vaut toujours `CH`** (`kesh-api/src/exports/csv_tables.rs:3564-3569`, défaut tracé par #466) ; l'IDE se contrôle par
    `kesh_core::types::CheNumber` (modulo 11, suffixe TVA/MWST/IVA/VAT accepté et retiré,
    `types/che_number.rs:13-20`), appelé par `validate_optional_ide` (`routes/contacts.rs:327`) ; le numéro TVA d'une
    inscription se normalise par `valider_champs_inscription` (`kesh-core vat_settings.rs:907`) : `CheNumber` pour `CH`, sinon
    2 à 20 lettres ASCII ou chiffres en majuscules (`NUMERO_ETRANGER_MAX_LEN`, l. 898) ; aucune adresse de livraison
    dans Kesh ;
  - réglages de facturation : `PUT /api/v1/company/invoice-settings` (`lib.rs:352`), fermé aux clés d'API, les champs
    facultatifs récents sont **préservés s'ils sont absents** (patron #216, `company_invoice_settings.rs:122-138`) ;
  - articles : `PUT /products/{id}` est un **remplacement complet** — omettre une clé facultative l'efface
    (D5, CR #278 différé, `routes/products.rs:120-127`) ; `vatRate` y est obligatoire (l. 119) ;
    `controler_le_taux` s'applique à chaque enregistrement (C-2-7 de la tva1-2a), et le test
    `products_revenue_account_e2e.rs:561` (**décision du mainteneur du 2026-12-06, story 89-7, #1854**) verrouille
    qu'un taux désactivé reste refusé au `PUT`, même renvoyé inchangé (`400 VAT_RATE_NOT_VALID_AT_DATE`,
    `basis = "today"`), contrairement au compte de produit (patron D4 : inchangé accepté).
- Epic 70 du mainteneur (`origin/epic/70-factures-recurrentes`, D5, D6) : prix datés (`product_prices`), type de
  produit avec une TVA « exclu » proposée pour un loyer à la création d'un article (voir Q-4a-1).

## Acceptance Criteria

### L'article

1. **AC-1** — `POST`/`PUT /api/v1/products` acceptent `vatCodeId` (facultatif) et `priceType` (`net` ; `gross` →
   `400 PRICE_TYPE_NOT_SERVED`, registre C-0-7, jusqu'à la story 8.3 de l'Epic 88) ; un article neuf sans `priceType`
   prend `defaultProductPriceType` des réglages (AC-13) ; au `PUT`, un `priceType` absent **conserve** le type de
   l'article (colonne `NOT NULL`, aucune raison de la remettre au défaut). **`vatCodeId` suit le remplacement complet du
   `PUT`** (D5) : l'omettre efface le code — écrit au contrat de `docs/api-external.md` (AC-14), comme l'est déjà
   `defaultRevenueAccountId`.
   **Contrôles du code** (un helper unique, partagé avec la ligne de facture AC-3, dans `kesh-db`) : existe dans la
   société (`400 VAT_CODE_NOT_FOUND`, même réponse pour un code d'une autre société : aucune fuite), actif
   (`400 VAT_CODE_INACTIVE`), **genre `sale` ou `outside`, non diminution, juridiction `CH`** — sinon
   `400 VAT_SALE_CODE_EXPECTED` (code **neuf**, aucun symétrique n'existe : cf. Contexte ; message i18n quatre locales,
   `details { vatCodeId }`). « Non diminution » se lit au chiffre : un code de genre `sale` dont `form_box` vaut
   `CHIFFRE_DIMINUTIONS` (`kesh-core vat_form.rs:74`, 235) est une diminution de la contre-prestation, réservée aux
   avoirs et aux soldes (conception § 3.1 ; `codes-tva-final.md`, règle du 2026-12-06) : jamais un code d'article ni de
   ligne de facture. Aucun nom de code (`DIMCP`…) en dur. Au `PUT`, le code n'est contrôlé que **s'il change** (patron
   D4 du compte de produit : un code déjà porté puis désactivé reste accepté ; l'ancien refus du rang 2 de l'Epic 81
   a la même exception, `codes_avant`). Le code n'est **pas** jugé à une date (un article n'a pas de date).
   **Le taux de l'article** (`vat_rate`, obligatoire au corps, contrat inchangé) **devient un instantané recalculé
   depuis le code quand un code est posé** — réconciliation avec la règle de la 89-7, lue au code. **Une seule règle,
   décidable** (passe P2 : la version précédente distinguait « plus de taux actif » et « aucun taux », que
   `find_for_category_at_date` ne distingue pas — elle ne lit que les taux actifs à la date, `vat_rates.rs:307-326`,
   et rend `None` dans les deux cas) : le taux du code se lit par **le helper unique `taux_du_code`** (AC-5, C-4a-18)
   au **jour de Zurich** (`state.horloge.aujourd_hui()`), dans la juridiction du code ; il rend `Taux(R)` (catégorie à
   taux actif à ce jour), `SansCategorie` (→ `0`) ou `SansTaux` (catégorie sans taux actif à ce jour).
   (a) `Taux(R)` ou `SansCategorie` : un `vatRate` envoyé qui diffère est **remplacé** par la valeur du code, avec
   l'avertissement `VAT_RATE_FROM_CODE` (AC-5, même forme) ; (b) `SansTaux` : le `vatRate` envoyé **reste**, avec
   `VAT_RATE_MISSING_AT_DATE` (avertissement existant de l'Epic 81, réemployé ; C-4a-6) ; (c) dans tous les cas,
   **`controler_le_taux` s'applique ensuite à la valeur enregistrée**, à chaque enregistrement, code inchangé ou non
   — **la règle de la 89-7 n'est pas assouplie** : un taux désactivé renvoyé (cas `SansTaux` d'une catégorie dont le
   seul taux a été désactivé) reste refusé en `400 VAT_RATE_NOT_VALID_AT_DATE` (`basis = "today"`) ; test de la 89-7
   inchangé et vert. Sans code, comportement actuel inchangé. `GET` rend `vatCodeId`, `priceType`.
   **Le comparateur du `PUT`** : `products::is_no_op_change` (`kesh-db products.rs:292-298`) compare nom, description,
   prix, taux et compte — **ni `vat_code_id` ni `price_type`** (points 13 et 18 de la reprise) : un `PUT` d'article qui ne
   change que le code serait rendu `200` sans rien écrire, sans audit. Cette story ajoute **`vat_code_id`** (son champ,
   posé ici) à ce comparateur ; **`price_type` de l'article est gardé par 88-3a2** (AC-13 de 88-3a2, qui le teste dès que
   `gross` est accepté — jusque-là l'article n'admet que `net`, le trou est muet), **non redoublé ici**. Les lignes de
   facture, elles, sont traitées à l'AC-3 (C-4a-21).
2. **AC-2** — Changer le code ou le type d'un article ne touche aucune facture existante (principe 1 : la ligne
   décide). Audit : l'entrée existante de modification d'un article porte les champs neufs (instantané posé par 85-2,
   C-2-8 : cette story ne le réécrit pas ; elle le teste de bout en bout).

### La ligne de facture

3. **AC-3** — Les lignes de `POST`/`PUT /api/v1/invoices` acceptent `vatCodeId`, `priceType` (même refus `gross`) et
   **`productId`** (facultatif, **transitoire : jamais persisté**, aucune colonne ; C-4a-15). `productId` sert à
   l'enregistrement seulement : il dit de quel article vient la ligne, pour **le rang « article » de la proposition**
   (AC-4) et pour le **type de prix** : un `priceType` envoyé l'emporte (la ligne garde le type saisi) ; absent, la
   ligne reçoit celui de l'article ; sans article, `net`. `productId` **ne fournit pas de compte** : le compte de produit
   d'une ligne est celui qu'elle porte (l'écran y recopie déjà le compte par défaut de l'article,
   `InvoiceForm.svelte:587`), sinon celui des réglages — le repli de la validation (C-4a-16). Un `productId` inconnu ou
   d'une autre société → **`400 INVOICE_LINE_PRODUCT_NOT_FOUND`** (code **neuf**, C-4a-22 ; `details { line, productId }`,
   `line` = position 1-based de la **première** ligne refusée dans l'ordre des positions ; message i18n quatre locales
   qui nomme la ligne), **même réponse dans les deux cas**, sans
   fuite — le patron d'un contact d'une autre société dans le corps (`ensure_contact_belongs_to_company`,
   `routes/invoices.rs:705-719`, `400`, non `404`) et, pour le code nommé, celui de `INVOICE_LINE_REVENUE_ACCOUNT_INVALID` (`errors.rs:8756`) — à la forme près :
   `details.line`, comme les autres refus de ligne de cette story, et non la liste `rejected[].lineNumber` de 16-1a ; un article archivé reste accepté (la ligne le recopie, ce que l'écran fait déjà).
   Une ligne `comment` ou `heading` ne porte **ni code, ni type, ni `productId`** : `vatCodeId` présent sur une telle
   ligne → `400` nommant la ligne (la contrainte `chk_invoice_lines_unpriced_no_vat_code` de 85-2 le refuserait sinon
   en 500 SQL) ; `productId` présent → `400` de même ; `priceType` absent ou `net` accepté (valeur neutre, la colonne
   est `NOT NULL DEFAULT 'net'`), `gross` refusé comme ailleurs ; la proposition ne s'y applique pas. Au brouillon, `vatCodeId` saisi est contrôlé comme AC-1 (existence dans la société,
   genre, non-diminution : `VAT_CODE_NOT_FOUND`, `VAT_SALE_CODE_EXPECTED`) — **la FK n'est pas un contrôle de
   société** : sans cela, un brouillon référencerait le code d'une autre société —, **mais ni l'activité, ni la
   méthode, ni l'assujettissement, qui se jugent à la validation** (AC-7). `details.line` de ces refus de brouillon =
   position de la ligne (1-based).
   **Un `PUT` qui ne change que le type de prix ou le code d'une ligne est une modification** (C-4a-21) :
   `is_no_op_change` (`kesh-db invoices.rs:1167-1196`, appelé l. 1352) compare aujourd'hui description, quantité, prix,
   taux, compte et type de ligne — **ni `price_type` ni `vat_code_id`** — et rendrait `200` **sans rien enregistrer** ;
   il compare désormais les deux, sur les lignes **telles qu'elles seraient écrites** (après proposition et
   remplacement du taux, AC-4, AC-5 : un `PUT` qui renvoie les mêmes lignes sans code, re-proposées au code déjà
   enregistré, reste un no-op). `productId`, transitoire, n'y entre pas. L'AC-13 de 88-3a2 (numérotée AC-19 dans la fiche 88-3a d'origine)
   porte le même défaut pour le seul `price_type` des lignes : une seule correction, ici ; 88-3a2 n'en garde que son test.
   **Définition de « ligne chiffrée »** (valable pour tout l'énoncé) : `line_type = priced` **et** `line_total > 0`
   — c'est la seule ligne qui écrit une base (`generate_invoice_journal_lines` ne pose aucune ligne pour un montant nul,
   `invoices.rs:2017-2018`) ; une ligne `priced` à total nul n'est pas « chiffrée » : elle ne compte pas pour
   `VAT_CODE_REQUIRED`, mais reçoit le code proposé comme les autres (elle le portera si on corrige son prix).
4. **AC-4** — **Proposition** à l'enregistrement d'un brouillon (`POST`, `PUT`) : une ligne chiffrée **sans**
   `vatCodeId` reçoit le code proposé par `proposer_code`, dont **l'entrée `article` est branchée pour de bon** :
   - **Signature** : `EntreeProposition.article` devient `Option<(i64, &CodeLu)>` (l'identifiant **et** ce qu'on en lit,
     comme `defaut`) et la structure gagne **`equivalences_article: &'a [(VatMethod, i64, CodeLu)]`** (les équivalences
     du code de l'article, comme `equivalences` porte celles du défaut du compte : C-4a-9 révisé, C-0-15) ;
     `proposer_code_du_defaut` (kesh-db) devient une fonction qui reçoit `saisi: Option<i64>`,
     `article: Option<i64>` (l'identifiant du **code** de l'article, `products.vat_code_id`, que l'appelant lit dans
     la société) et le défaut du compte, lit ce code (même lecture non verrouillante) **et, société assujettie, ses
     équivalences** — par **le même helper de lecture des équivalences** que celui du défaut du compte, un seul pour
     les deux rangs —, et remplit `saisi`, `article` et `equivalences_article` au lieu de les fixer à `None` / vide ; ses
     trois appelants existants passent `None, None` (comportement inchangé, tests de l'Epic 81 et 82 inchangés). `EntreeProposition` gagne aussi `genre_de_document: Option<GenreDeDocument>`
     (C-4a-19 ; `GenreDeDocument::Vente` ici, la variante `Achat` ajoutée par 85-7a : **un seul champ**, jamais deux
     booléens vrais ensemble). **Les sites qui construisent la structure** (relevé au `grep -rn EntreeProposition`, 2026-12-10)
     sont plus nombreux que les trois appelants du wrapper : le wrapper (`kesh-db vat_lines.rs:287`),
     `entree_du_compte` de l'Epic 82 (`kesh-db vat_recoding.rs:894`, `article: None`) et les littéraux de tests
     (`kesh-core vat_lines_tests.rs:190`, `:365`, `vat_recoding_tests.rs:232`, `:248`) : tous reçoivent
     `article: None`, `equivalences_article: &[]` et `genre_de_document: None`, comportement inchangé.
     `GET /vat-codes/proposal` reçoit deux paramètres facultatifs : `context=sale_document` (la proposition d'une ligne
     de facture client : filtre de genre ci-dessous, et **`accountId` devient facultatif** — absent, le compte de
     produit des réglages de facturation, `default_revenue_account_id`, le repli de la validation ; ni l'un ni l'autre
     → `vatCodeId` et `source` à `null`) et `productId` (seulement avec `context=sale_document`, sinon
     `400 VALIDATION_ERROR` ; `404` d'un article d'une autre société, comme `accountId`), et rend `source = "article"`
     quand l'article l'emporte — c'est le chemin que l'écran 85-4b appelle pour montrer la proposition avant
     l'enregistrement. Une seule séquence de lecture : l'enregistrement du brouillon et la route appellent la
     **même** fonction, avec **le même compte effectif** (un helper unique de résolution, ligne puis réglages) (DRY ;
     sans quoi l'écran montrerait une proposition et l'enregistrement en poserait une autre). Sans `context`, la route
     rend exactement ce qu'elle rend aujourd'hui (`accountId` requis). **`context` est lu en énumération fermée**
     (`ContexteDeProposition`, une valeur ici : `sale_document` → `GenreDeDocument::Vente`) ; 85-7a y ajoute
     `purchase_document` → `Achat` (C-7a-15 de 85-7a), même route, même paramètre, sans second paramètre de genre ;
     une valeur inconnue → `400 VALIDATION_ERROR`.
   - **Rang « article » filtré comme le défaut du compte, équivalence de méthode comprise** (C-4a-9 révisé, C-0-15) :
     le code de l'article n'est proposé que s'il est actif et, **société assujettie à la date, valide pour la
     méthode** ; **non assujettie, admis hors assujettissement** (`!exige_l_assujettissement()`) ; sinon, **société
     assujettie seulement**, il est **remplacé par son équivalent** pour la méthode de la date (`equivalences_article` :
     le premier équivalent actif et valide pour cette méthode, **par la même fonction de recherche** que le rang
     « équivalence » du compte, écrite une fois), avec la source **`article`** (le rang d'où il vient : l'écran dit
     « Selon l'article », 85-4b ; le code du rang « compte » traduit garde `equivalence`) ; sans équivalent valide, ou
     société non assujettie (jamais d'équivalent : la méthode n'existe pas), le rang est sauté et la proposition passe
     au défaut du compte. Motif : sans l'équivalence, un article au code réduit, en année TDFN ou au taux forfaitaire,
     tomberait sur le défaut du compte au **taux normal** — taux légal faux sur la facture remise au client, sans signe
     visible (86-4a, C-4a-2) ; l'effective n'est pas touchée (un code valide reste tel quel). Sans le filtre, un
     article codé à l'assujettissement proposerait un code que la validation refuserait (`NotRegistered` ou
     `NotValidForMethod`) sur toute facture d'une période non assujettie ou d'une année en autre méthode. Un article
     dont le code est **inactif** reçoit le même traitement que le défaut inactif du compte (équivalent s'il y en a un,
     sinon rang sauté : une seule règle pour les deux rangs). Le code **saisi** reste rendu tel quel (la validation le
     juge). Test de la règle pure (kesh-core) pour chaque cas, mutations M1, M15 et M16 comprises.
   - **Filtre de genre d'un document de vente** (`genre_de_document = Some(Vente)`, C-4a-19) : aux rangs « article » (code de l'article **et** son
     équivalent), « compte » et « équivalence », un code qui ne passerait pas le contrôle de genre d'AC-1 (genre `sale` ou `outside`, non
     diminution — `form_box` ≠ `CHIFFRE_DIMINUTIONS` —, juridiction suisse) est **sauté** comme un code inactif (rang
     suivant ; au rang « compte », l'équivalence ; sinon aucune proposition). Motif : le défaut d'un compte de produit
     peut être un code d'achat ou une diminution (un compte de déductions sur ventes porte naturellement le code de
     diminution) ; sans filtre, l'enregistrement poserait sur la ligne un code que le même enregistrement refuserait
     s'il était saisi (AC-3) et que la validation refuserait (`VAT_SALE_CODE_EXPECTED`) — contraire au principe de
     C-4a-9. La règle pure appelle **la même** fonction de genre que le helper d'AC-1 (une seule définition, en
     `kesh-core`). Un code d'article qui échoue au contrôle de genre est **sauté sans chercher d'équivalent** (le genre
     n'est pas une affaire de méthode). La famille d'acquisition (83-4a) ne vaut que pour un code d'achat : jamais rendue en
     `Vente`.
   - `defaut` = code par défaut du **compte de produit effectif** de la ligne : compte de la ligne, sinon compte des
     réglages — **exactement** le repli de la validation (`invoices.rs`, étapes 2 et 2 quater, `default_revenue_account_id`),
     qui ne connaît pas l'article ; `productId` n'y entre pas (C-4a-16) ; statut TVA et méthode **à la date de la
     facture**.
   - **Proposition compatible avec le taux envoyé** (C-4a-17) : un code **proposé** (non saisi) n'est posé sur la ligne
     que si `taux_du_code` (AC-5) à la date de la facture rend la valeur du `vatRate` envoyé (`Taux(R)` avec `R` égal au
     taux envoyé, ou `SansCategorie` avec un taux envoyé nul) ou `SansTaux` (rien à comparer : le taux envoyé reste,
     AC-5). Sinon la proposition **n'est pas posée** : la ligne reste sans code, son taux et son montant restent ceux
     envoyés, et la réponse porte l'avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED` (`line`, `details: { proposedVatCodeId,
     source, sent, codeRate }`). Motif : une proposition ne remplace jamais une saisie, et le taux envoyé en est une — un
     client de l'API qui n'envoie pas de code verrait sinon le montant de sa facture changer par une décision de Kesh ;
     la validation, elle, refuse la ligne (`VAT_CODE_REQUIRED`, AC-7, avec la proposition dans `details.lines`) et
     l'écran la **montre** (taux compris) sans l'appliquer d'un clic : 85-4b s'en tient au message du refus et à
     l'édition, qui re-propose à l'enregistrement (C-4b-8 de 85-4b ; le contrat serveur, `details.lines[].proposedVatCodeId`,
     ne change pas).
   - La réponse rend, par ligne, `vatCodeId` et `vatCodeSource` (`entered`, `article`, `account`, `equivalence`, ou
     absent), **non persisté** (Q-2-1 de 85-2) : présent dans la réponse de `POST`/`PUT`, absent de celle de `GET`.
   - **Aucune proposition ne remplace un code saisi.** Une ligne dont on efface le code se voit re-proposer un code à
     l'enregistrement suivant : le champ vide est l'absence de saisie, non un refus de code (écrit au manuel). Le rang
     « article » n'y joue que si la ligne arrive avec son `productId` — l'écran ne le connaît que pour une ligne ajoutée
     depuis un article pendant la saisie (il n'est pas persisté, C-4a-15) ; un brouillon rouvert repropose depuis le
     compte.
   - **La validation n'applique aucune proposition** (C-4a-7) : elle ne code jamais une ligne en silence (voir AC-7).
5. **AC-5** — **Taux recalculé depuis le code**, à l'enregistrement du brouillon : une ligne codée prend le taux de la
   catégorie du code à la date de la facture (`find_for_category_at_date`, juridiction du code) ; code sans catégorie
   (exportation, hors champ…) → taux 0. **Un seul helper** `taux_du_code(tx, company_id, code, date) → Taux(R) |
   SansCategorie | SansTaux` (`kesh-db`, exécuteur générique — pool ou transaction, comme
   `find_for_category_at_date` ; C-4a-18), appelé par l'article (AC-1, au jour de Zurich), la ligne de facture
   (à la date de la facture), la compatibilité d'une proposition (AC-4) et, à 85-7a, la ligne de facture fournisseur :
   une seule lecture du taux d'un code. Un `vatRate` envoyé qui diffère du taux du code à la date est **remplacé**, et
   la réponse porte un avertissement `VAT_RATE_FROM_CODE` (`{ code, line, details: { sent, applied, vatCodeId } }` ; la
   forme que reprend 85-7a). Catégorie sans aucun taux à la date : le taux envoyé reste, contrôlé à la date comme
   aujourd'hui (81-2), avec `VAT_RATE_MISSING_AT_DATE` (C-4a-6 ; à l'enregistrement d'un brouillon, forme `{ code, line, category }` sans
   `group`, aucun groupe n'existant encore ; celui de l'écriture réelle garde le sien). Ligne sans code : le taux envoyé reste, contrôlé à la
   date comme aujourd'hui (81-2). **La validation ne recalcule pas le taux** (C-4a-8) : le total que le client a vu ne
   bouge pas entre le brouillon et l'émission ; un écart de taux né entre-temps (liste de taux modifiée) se signale par
   l'avertissement `VAT_AMOUNT_DEVIATION` de l'écriture (AC-8) et par le contrôle de liste existant (`invoices.rs:2380`),
   jamais par un montant changé en silence.

### Le contrat des avertissements

6. **AC-6** — **Champ `warnings`** (aujourd'hui absent des réponses de facture : `routes/invoices.rs` ne porte aucun
   avertissement, grep) : `InvoiceResponse` gagne `warnings: [ { code, line?, … } ]`, **présent sur les réponses
   d'écriture** (`POST`, `PUT`, validation) et absent de `GET` (additif, tableau vide si rien). Chaque entrée porte
   `code`, `line` (position 1-based de la ligne de facture ; absent pour un avertissement de document) et, pour les
   codes neufs, `details` ; les avertissements des contrôles de l'Epic 81 (`VAT_AMOUNT_DEVIATION`,
   `VAT_RATE_MISSING_AT_DATE`) gardent leur forme d'`avertissement_json` (`kesh-db vat_lines.rs:306-326` : `code`,
   `line`, `group`, `expected`/`found` ou `category`) avec `line` **converti en position de ligne de facture** par une
   règle écrite : ces avertissements viennent de l'écriture réelle (AC-8), dont une ligne de base agrège plusieurs
   lignes de facture et dont la ligne de TVA porte un groupe — `line` = **la plus petite position des lignes de facture
   du code du groupe** (`group` → code → positions des lignes chiffrées, `line_total > 0`, qui écrivent une base),
   `group` gardé ; aucune autre conversion. Codes :
   `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED` (AC-4), `VAT_CODE_COUNTRY_MISMATCH` (AC-12),
   `VAT_DOCUMENT_NOT_CODED` (AC-9), plus ceux de l'écriture. **Audit** : l'entrée d'audit de la validation (et de
   l'enregistrement d'un brouillon) porte les avertissements en `vatWarnings`, comme l'écriture comptable
   (conception § 0, principe 5). Test : le tableau des réponses, l'audit, l'absence au `GET`.
   **Écriture des taux** (décision du mainteneur du 2026-12-10, C-4a-23, alignée sur la release des Epics 81 à 83 :
   `formatSwissRate` du commit `a7f177a2f` de `release/tva-81-83`, fichier d'epic § « Écriture des taux ») : les `details`
   des avertissements portent les taux **en nombres décimaux** (`sent`, `applied`, `codeRate`), jamais en texte ; tout
   **message** de cette story qui cite un taux (refus, libellé d'audit) le passe par **une seule fonction côté serveur**,
   posée ici :
   `kesh_core::accounting::vat_lines::format_vat_rate(rate: &Decimal, langue: LangueTaux) -> String` (fonction pure de
   `kesh-core`, non `kesh-i18n` : `kesh-qrbill`, qui rend le PDF, ne dépend que de `kesh-core` et n'a aucune dépendance
   directe sur `kesh-i18n` — `crates/kesh-qrbill/src/types.rs:231` ; l'enum `LangueTaux { Fr, De, It, En }` est dans le
   même module, l'appelant serveur le remplit depuis son `Locale` par **la conversion nommée** `langue_taux(locale: Locale) -> LangueTaux`
   (E86-26 ; `kesh-api`, qui connaît les deux crates : fonction libre, l'orphelin interdit un `From` hors de l'un d'eux ;
   `match` exhaustif sur les quatre `Locale`, sans bras `_`), **la seule** : tout appel serveur de `format_vat_rate`
   (messages, audit, 85-5, 85-7a) et le PDF de la facture (85-6) la réemploient, comme le PDF du formulaire TVA de
   86-5b, aucun ne réécrit la correspondance ; Q-4a-p7-1). Elle rend **exactement les chaînes que
   l'écran rend pour la même locale** : le **nombre** comme `formatSwissRate(rate, locale)`
   (`frontend/src/lib/shared/utils/amount-format.ts`, que la branche reprendra de la release avant le développement,
   C-0-1 ; zéros de fin retirés, **virgule en français, point en allemand, italien et anglais**), suivi du « % » tel que
   les gabarits de la release l'écrivent (`vat-codes-select-option*`) : français `8,1 %` et allemand `8.1 %` (**espace
   ordinaire** U+0020, non insécable), italien et anglais `8.1%` (collé) ; taux entier ou nul : `8 %`, `0 %` (fr, de),
   `8%`, `0%` (it, en). **Table de cas commune** — mêmes vecteurs que les tests de `formatSwissRate` (`8.10`, `2.60`,
   `3.75`, `0.00`, `100.00`) : `("8.10", Fr)` → `8,1 %`, `("8.10", De)` → `8.1 %`, `("2.60", It)` → `2.6%`,
   `("8.10", En)` → `8.1%`, `("3.75", Fr)` → `3,75 %`, `("0.00", Fr)` → `0 %`, `("100.00", De)` → `100 %` ; le test
   Vitest de 85-4b (AC-18) rend les mêmes vecteurs par le nombre de `formatSwissRate` et le gabarit de chaque locale. Les
   gabarits Fluent **du serveur** reçoivent `{ $rate }` **déjà formaté, `%` compris** (jamais `{ $rate } %`) : le serveur
   n'a pas le gabarit de l'écran, c'est la fonction qui porte le « % » de la locale. **Cette fiche en est propriétaire**
   (C-4a-23) : 85-5, 85-6 et 85-7a l'appellent (aucune seconde écriture ; la clause « si elle n'existe pas encore,
   cette story la pose » de C-7a-18 de 85-7a ne joue donc pas) ; 85-4b et 85-7b emploient `formatSwissRate`, aucun
   formateur d'écran de plus : **un seul formateur de chaque côté** — `formatSwissRate` à l'écran, `format_vat_rate` au
   serveur et au PDF — et aucune autre mention prescriptive d'un formateur de taux (E86-24 : les fiches de l'Epic 86
   appellent ces deux-là). Test par locale (table des cas) et de `langue_taux` (quatre `Locale` → quatre `LangueTaux`) ; mutation — espace insécable,
   ou virgule hors français → test rouge. **Aucune espace insécable n'est produite** (décision du mainteneur) : un appelant PDF
   n'a donc aucune substitution à faire ; si une insécable devait réapparaître, il substituerait U+00A0 par une espace
   ordinaire à l'impression (la police intégrée l'ôte : E86-27, E86-28), et mesurerait la forme imprimée.
7. **AC-7** — **Contrôles à la validation**, à la date de la facture, **sur les lignes de la facture** (et non sur les
   lignes d'écriture, que seul le dépôt voit) : le dépôt construit, pour chaque ligne chiffrée **codée**, une
   `LigneACoder` « base » (rang = **position** de la ligne de facture, crédit = `line_total`, rôle et type du compte
   de produit effectif) et appelle `controler_tva_in_tx` — **la** fonction de l'Epic 81 (aucune seconde table de règles) :
   `controler_lignes` rend alors des refus dont `details.line` **est** la position de la ligne de facture. **Ce
   pré-contrôle ne sert qu'aux refus : ses avertissements sont jetés** — il ne porte que des lignes de base, et
   `avertissements_du_groupe` signale en méthode effective, pour tout groupe imposable sans ligne de TVA, la « TVA
   oubliée » (`kesh-core vat_lines.rs:672-680` : attendu base × taux, trouvé 0) : les garder mettrait un faux
   `VAT_AMOUNT_DEVIATION` sur chaque facture codée et dans son audit. Les avertissements base × taux viennent de
   l'écriture réelle (AC-8). Les groupes du pré-contrôle sont ceux d'AC-8 (un par code, ordre des identifiants), pour
   que le rang 9 juge la même chose aux deux passes. Refus rendus tels quels (`VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`,
   `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`), **plus** le refus de
   genre `VAT_SALE_CODE_EXPECTED` (AC-1) qui ne se juge pas dans `controler_lignes` (un code d'achat au crédit d'un
   produit n'y est refusé par aucun rang : rang 8 seulement pour la vente au débit d'une charge) et que le dépôt applique
   par le helper d'AC-1, **avant** `controler_tva_in_tx`. L'écriture réelle repasse ensuite par `create_in_tx`
   (mêmes contrôles, filet) ; un refus de cette seconde passe est un défaut structurel (`500`, `tracing::error!`), car
   les lignes d'écriture sont déduites de celles qu'on vient de passer.
   **Ces contrôles de code valent toujours** (année servie ou non, C-4a-11) : un code posé doit être sain pour les
   Epics 86 et 87. **`400 VAT_CODE_REQUIRED` seulement** si **le prédicat partagé `service_documents_codes`** (AC-8,
   C-4a-20) rend « servi » — aujourd'hui : date assujettie, méthode effective, contre-prestations convenues ; **pour une vente,
   `Servi` et, une fois 86-4a livrée, `ServiAuTauxNet`** (la vente au taux net porte un code d'activité, exigé comme tout
   code de vente) ; **pour un achat, `Servi` seulement** (85-7a ; 86-4a AC-17) — et
   qu'une ligne chiffrée n'a pas de code (`details.lines: [ { position, proposedVatCodeId, proposedSource } ]`, la
   proposition du moment — `null` s'il n'y en a pas — que l'écran **montre** sans l'appliquer (85-4b, C-4b-8) ;
   jamais appliquée par le serveur, C-4a-7) ; brouillon libre (C-0-8). Pas d'exigence en année non servie (AC-9) ni à
   date non assujettie. *(Le refus est ici, à l'AC-7 — non à l'AC-6, qui ne porte que le contrat des avertissements.)*
   **Ordre des refus de la validation** (à copier au Dev Agent Record, relu au code) : refus existants de forme et de
   configuration (`invoices.rs`, étapes 1 à 2 ter : brouillon, projet, comptes désignés, total nul, montant minimum,
   taux de la liste datée, comptes de produit) → (2 quater) matérialisation du compte effectif → **(2 quinquies, neuf)
   statut TVA de la date, contrôle de genre de toutes les lignes codées dans l'ordre des positions, puis rangs 1 à 7 de
   `controler_lignes` (ligne par ligne, puis groupe par groupe), puis `VAT_CODE_REQUIRED`** → (3) exercice → numéro → écriture (`create_in_tx` : gels des Epics 88 et 84, `PERIOD_LOCKED`).
   Tout cela avant l'exercice et la numérotation : un refus annule la transaction — la matérialisation de l'étape
   2 quater, seule écriture déjà faite, est défaite avec elle —, rien n'est persisté, aucun numéro n'est consommé. Les lectures neuves
   (réglage, codes, taux) sont **non verrouillantes**, dans la transaction, après le verrou de la facture (limite
   écrite C-4b-p2-1 de l'Epic 81 : un réglage validé après l'instantané n'est pas vu ; ordre des verrous inchangé).

### L'écriture de la vente

8. **AC-8** — **Le prédicat partagé « année servie en documents codés »** (C-4a-20), **défini ici, une seule fois** :
   `kesh_core::accounting::vat_lines::service_documents_codes(statut: &StatutTva) -> ServiceDocumentsCodes`, fonction
   **pure** (aucun accès à la base ; l'appelant lit le statut par `vat_settings::status_at_on`, dans sa transaction,
   à la date du document), qui rend `ServiceDocumentsCodes::{ NonAssujetti, Servi, NonServi(RaisonNonServi) }`
   avec `RaisonNonServi::{ NetTaxRate, FlatRate, Received }` (**forme d'aujourd'hui** : 86-4a la remplace, voir
   *Extension prévue* ci-dessous) et `RaisonNonServi::code()` (`"net_tax_rate"`,
   `"flat_rate"`, `"received"`, les valeurs de `details.reason`, AC-9). Règle : date non assujettie → `NonAssujetti` ;
   sinon **la méthode décide d'abord** (TDFN → `NonServi(NetTaxRate)`, taux forfaitaire → `NonServi(FlatRate)`,
   par `VatMethod::impot_au_decompte` — le prédicat de méthode « impôt au décompte » posé par 86-3 (C-3-23), réemployé
   par 86-4a, jamais `matches!(…, NetTaxRate | FlatRate)` écrit à la main —, sinon par un `match` **dans cette seule
   fonction** tant que 86-3 n'est pas développée) ; puis le mode (convenu → `Servi`, reçu → `NonServi(Received)`). `ServiceDocumentsCodes::est_servi()` en dérive, **ainsi que
   `ServiceDocumentsCodes::est_assujetti_en_methode_effective()`** (C-4a-26) : vrai pour `Servi` (aucune forme au taux net
   dans cette story : `ServiAuTauxNet` n'existe qu'à 86-4a)
   et pour `NonServi(Received)`, faux pour `NonAssujetti`, `NonServi(NetTaxRate)` et `NonServi(FlatRate)` — la clause
   « assujetti en méthode effective » que 85-5 (AC-1, étape 1, repli d'une vente non codée) lit **sans la réécrire** ;
   86-4a la garde exacte en ajoutant la forme au taux net (faux pour `ServiAuTauxNet` et pour `NonServi(Received { au_taux_net: true })`, voir
   *Extension prévue*), 87-1a n'y change rien.
   **Tous** les
   sites qui jugent cette condition l'appellent et n'écrivent jamais le test à nouveau : `VAT_CODE_REQUIRED` (AC-7),
   le choix du générateur codé (le présent AC), l'avertissement d'AC-9, l'avoir et le solde (85-5), la facture
   fournisseur (85-7a). Aujourd'hui, **seul `Servi` est « méthode effective, convenu, assujetti »**. Les
   Epics 86 et 87 changent **le verdict dans cette fonction seule** : 87-1a fait passer `Received` (en méthode
   effective) à `Servi` (C-1a-16 de 87-1a) ; 86-4a fait passer TDFN et taux forfaitaire, **en convenu**, à « servi » —
   et, comme l'écriture n'y a pas la même forme (aucune ligne de TVA, base TVA comprise : fichier d'epic, *Partage avec
   l'Epic 86* ; 86-4a AC-3), **le verdict servi porte alors la forme d'écriture** : 86-4a ajoute **une variante distincte `ServiAuTauxNet`**
   (et non un champ de `Servi`, que tout site filtrant `Servi { .. }` prendrait pour l'effective sans rougir), lue par le
   générateur codé pour son paramètre : le générateur ne relit pas la méthode pour décider s'il code, il lit le verdict. Aucun site, dans l'Epic 85 ni ensuite, ne réécrit la condition
   (86-4a AC-2 comprise, à signaler). **Extension prévue** (E86-20, E86-25 ; 86-4a AC-2, C-4a-7 — rien de ceci n'est écrit ici, tout est **prévu** pour qu'une
   variante neuve rougisse à la compilation) : 86-4a (a) ajoute `ServiAuTauxNet` (date assujettie, `impot_au_decompte()`,
   convenu) et en retire `NonServi(NetTaxRate)` et `NonServi(FlatRate)` ; (b) range TDFN et taux forfaitaire **en reçu** sous
   `RaisonNonServi::Received { au_taux_net: bool }`, dont **`code()` reste `"received"`** (la valeur de `details.reason`
   ne change pas : AC-9) ; (c) garde `est_servi()` vrai pour `Servi` et `ServiAuTauxNet`, et
   `est_assujetti_en_methode_effective()` **faux** pour `ServiAuTauxNet`, pour `Received { au_taux_net: true }` et pour
   `NonAssujetti`. D'où trois obligations **dès ce développement** : **chaque site juge le verdict par un `match`
   exhaustif sans bras `_ =>`** (`VAT_CODE_REQUIRED`, générateur codé, avertissement d'AC-9 ; 85-5 et 85-7a de même),
   et **aucun** n'est écrit `Servi | NonServi(..)` à la main ni ne lit les variantes de `RaisonNonServi` ailleurs que par
   `code()` ; `ServiceDocumentsCodes` et `RaisonNonServi` ne portent **pas** `#[non_exhaustive]` (inutile dans le crate
   et inverse du but entre crates : il imposerait un bras `_`).
   Test pur : une ligne par (statut, méthode, mode), avec `est_servi()` et `est_assujetti_en_methode_effective()` pour chacune. Mutation (M11) : un site qui
   réécrit la condition ; contrôle au `grep -nE 'VatConsideration::(Agreed|Received)|VatMethod::(Effective|NetTaxRate|FlatRate)'`
   **sur les modules des documents** (`kesh-db` `repositories/invoices.rs`, `credit_notes.rs`, `supplier_invoices.rs`
   et le module de l'écriture codée ; `kesh-api` `routes/invoices.rs`, `credit_notes.rs`, `supplier_invoices.rs`) :
   zéro site hors du prédicat. Les autres sites de production qui lisent le mode ou la méthode pour un autre objet
   (formulaire `vat_form.rs:406`, réglages `vat_settings.rs:880`, XML `services/vat_xml.rs:686`, périodes
   `routes/vat_periods.rs:556`) n'entrent pas dans ce contrôle.
   Année **servie** à la date de la facture : la validation écrit, **dans cet ordre** (invariants lus par le
   règlement, le solde, le rapprochement et l'avoir : créance première au débit, arrondi dernier) :
   - la créance (débit) : **`Pied.total`** du pied 85-3 — brut **plus l'arrondi** (relu au code de l'écriture
     actuelle : `generate_invoice_journal_lines_rounded`, `invoices.rs:2077`, pose le débit au TTC brut, puis `lines[0].debit += arrondi`, l. 2091,
     soit brut + arrondi ; l'arrondi, au crédit s'il est positif, au débit s'il est négatif, reste la **dernière**
     ligne). Le générateur codé produit la créance à `Pied.brut` et passe par **la même fonction de pose de
     l'arrondi** que l'ancien, d'où `Pied.total` ; **l'écriture s'équilibre** : Σ bases + Σ TVA + arrondi = `Pied.total`
     (test) ;
   - une **base** au crédit par **(compte de produit, code)**, `vat_role = 'base'`, `vat_code_id`, triées par
     `(account_id, code_id)` croissants ; seules les lignes chiffrées (`line_total > 0`) en écrivent ; **exception de la
     règle `per_line`** (C-4a-25) : une pièce dont `vat_rounding = 'per_line'` (brouillon antérieur à 85-3, C-3-2 de
     85-3) écrit **une base par ligne chiffrée**, triées par `(account_id, code_id, position)` — sa TVA de code est la
     somme des TVA de ligne, qui peut s'écarter de `line_vat_amount(Σ bases, taux)` d'au plus 0,005 par ligne plus
     0,005 (relevé de 85-3, AC-4), alors que la tolérance des avertissements, `tolerance_base_par_taux`
     (`kesh-core vat_lines.rs:872`), vaut 0,01 **par ligne de base de l'écriture** (`unites_de_comparaison`, l. 781) :
     agrégées, vingt lignes d'un code n'auraient qu'un centime de tolérance pour jusqu'à dix centimes d'écart, et
     `create_in_tx` poserait un `VAT_AMOUNT_DEVIATION` sur une pièce juste, à la réponse et aux deux audits. Une base
     par ligne donne 0,01 × n ≥ 0,005 × (n + 1) pour tout n ≥ 1. Une pièce `per_rate` garde une base par (compte,
     code) : son écart est d'au plus un centime (propriété de 85-3, AC-4) ;
   - une ligne de **TVA** par code au taux non nul, `vat_role = 'tax'`, même `vat_group`, montant `par_code.tva` du pied
     (85-3), sur le compte de TVA due (réglage, comme aujourd'hui — c'est le compte de la vente que 85-1 relira), triées
     par groupe ; un code d'une autre juridiction n'existe pas sur une facture (refus AC-1/AC-7) ;
   - l'arrondi en dernière ligne, comme aujourd'hui.
   **`vat_group`** : numéroté de 1 à n **dans l'ordre croissant de l'identifiant du code**, un groupe par code (même
   groupe pour toutes les bases de ce code et pour sa ligne de TVA) — déterministe, testé. **Une ligne de TVA par
   (code, taux)** : un code n'a normalement qu'un taux (AC-5), mais si le taux d'une ligne a dérivé entre brouillon et
   validation (C-4a-8), deux taux sous un même code donnent deux lignes de TVA **dans le même groupe** (rang 9 ne
   refuse que deux codes) et l'avertissement base × taux le dit ; `par_code` de 85-3 est par (taux, code), ce qui le
   rend directement. Les lignes de base ne portent pas `base_amount` ; les lignes de TVA non plus (une base existe).
   Le projet analytique de la facture est posé sur toutes les lignes comme aujourd'hui. Le générateur codé s'écrit
   **à côté** de l'ancien, conservé pour les années non servies, et partage avec lui le calcul de la créance et la
   pose de l'arrondi (DRY : une seule fonction de pose de l'arrondi).
   L'écriture passe les contrôles de ligne codée de l'Epic 81 par `create_in_tx` (`controler_tva_in_tx`) : la validation
   n'écrit jamais une écriture que la saisie manuelle refuserait. Une base à 0 % (exportation…) n'a pas de ligne de TVA.
   Les avertissements base × taux de l'écriture réelle — `JournalEntryWithLines.vat_warnings`
   (`entities/journal_entry.rs:259`), que `create_in_tx` calcule et porte déjà à l'audit de l'**écriture**
   (`journal_entries.rs:1093`, rangs d'écriture) — sont repris dans `warnings` et dans l'audit de la **validation**,
   `line` converti par la règle d'AC-6.
9. **AC-9** — **Années non servies** (registre C-0-4) : quand `service_documents_codes` (AC-8) rend
   `NonServi(raison)` — méthode TDFN ou taux forfaitaire, ou contre-prestations reçues — → écriture actuelle (lignes
   sans code), et la réponse **et l'audit** de la validation portent l'avertissement `VAT_DOCUMENT_NOT_CODED`
   (`details: { reason: raison.code() }`, sans `line`) ; si la méthode est TDFN ou forfaitaire **et** le mode « reçu »,
   la raison est celle de la **méthode** (priorité écrite **dans le prédicat**, non à chaque site) ; `NonAssujetti` →
   écriture actuelle sans avertissement (les lignes peuvent porter un code non
   imposable, posé sans effet sur l'écriture). Les codes restent posés sur les lignes du document (pour les Epics 86 et
   87). **Liste des valeurs de `details.reason` de ce code d'avertissement dans l'epic** : `net_tax_rate`, `flat_rate`,
   `received` (la validation d'une facture, ici) ; `sale_method_differs` (avec `details.saleForm`) et
   `expense_nature_account` (avoir et solde, **posées par 86-4a**, à lire à l'étape 0 de cette dernière : cette story
   ne les écrit pas, et aucun contrôle de cette story ne limite `details.reason` aux trois valeurs ci-dessus). 86-4a retire
   `net_tax_rate` et `flat_rate` de ce qu'écrit la validation d'une facture et range TDFN et forfait en reçu sous
   `Received { au_taux_net }` (le **code** `received` ne change pas, AC-8 *Extension prévue*) ; 87-1a retire `received`
   (C-1a-16 de 87-1a) : **un seul endroit**, le prédicat. Une facture d'une année non servie ne se distingue d'une facture codée, pour l'avoir de 85-5, **que par
   l'écriture** (les lignes de la facture portent un code dans les deux cas) : 85-5 lit l'écriture, non les lignes.
10. **AC-10** — Gel : la validation écrit par `journal_entries::create_in_tx` ; une ligne codée datée d'une période
    déposée est refusée par le gel de l'Epic 84 (`409 VAT_PERIOD_FILED`) — test E2E. **La dévalidation** : son
    `journal_entries::delete_in_tx` (`invoices.rs`, étape 5 d'`unvalidate`) refuse une écriture codée **comptée dans un
    décompte déposé** (`409 VAT_RETURN_FROZEN`) — test E2E : une facture codée dont l'écriture est dans un décompte
    déposé ne se dévalide pas ; sa transaction est annulée et ni `supply_country` ni le numéro ne bougent.

### Le client

11. **AC-11** — `contacts.vat_number` : `POST`/`PUT /api/v1/contacts` acceptent `vatNumber` (facultatif ; `PUT` en
    remplacement complet comme les autres champs du contact) ; **une seule fonction pure** de normalisation et de
    contrôle dans `kesh-core` (DRY, à côté de `valider_champs_inscription`, dont elle partage la branche étrangère :
    **la même règle** que le numéro d'une inscription, aucune seconde expression régulière) : espaces, points et tirets
    retirés, majuscules — **pré-traitement propre au contact** ; la branche étrangère de `valider_champs_inscription`
    (aujourd'hui rognage et majuscules seulement, `kesh-core vat_settings.rs:924-937`) s'extrait en fonction partagée
    **sans changer ce qu'elle accepte pour une inscription** (test d'inscription existant vert) ; un numéro qui commence par `CHE` se contrôle par `CheNumber` (forme et modulo 11, suffixe
    `TVA`/`MWST`/`IVA`/`VAT` accepté puis retiré) et se **stocke en forme normalisée** `CHE` + 9 chiffres, comme
    `ide_number` — la forme d'affichage avec séparateurs et suffixe est celle de l'écran —, `400
    CONTACT_VAT_NUMBER_INVALID` si la forme ou le chiffre de contrôle est faux ; tout autre numéro : 2 à 20 lettres
    ASCII ou chiffres (`NUMERO_ETRANGER_MAX_LEN`, la colonne `VARCHAR(32)` laisse de la marge), libre sinon (C-0-11).
    `details { field: "vatNumber" }`. Audit des contacts : champ neuf (instantané de 85-2).
12. **AC-12** — **Pays et numéro figés** à la validation : `invoices.supply_country` = **`address_country` du contact,
    et `NULL` s'il n'en a pas** (jamais `contacts.country`, qui vaut toujours `CH` sans que personne l'ait saisi —
    Contexte, #466 ; **jamais un `CH` par défaut** : un pays inconnu est inconnu, C-4a-4) ; `invoices.customer_vat_number`
    = `vat_number` du contact (`NULL` s'il n'en a pas). Posés par un `UPDATE` de la transaction de validation, **figés** :
    une modification ultérieure du contact ne les change pas ; **le même `UPDATE` unique de `unvalidate`** (l. 1791-1796,
    un seul geste, jamais deux `UPDATE` successifs) les remet à `NULL` avec les autres valeurs posées à la validation.
    Les colonnes sont lues par le `GET` de la facture (`supplyCountry`, `customerVatNumber`).
    **Avertissement `VAT_CODE_COUNTRY_MISMATCH`** (non bloquant, `warnings` de l'enregistrement du brouillon et de la
    validation, `details.case` et `line`) : à l'enregistrement d'un brouillon, le pays se lit sur le contact du moment
    (rien n'est encore figé) ; à la validation, sur le pays figé. **Sans pays connu (`NULL`) : aucun avertissement**
    (signaler seulement ce dont on est sûr). Deux cas, lus par le **chiffre** et la **catégorie**, jamais par le nom du
    code, et par rapport au **territoire de la juridiction** du code, non à un `CH` littéral :
    (a) `case = "domestic_customer"` : une ligne au code de chiffre 220 ou 221 (`form_box`) pour un client du territoire
    suisse ; (b) `case = "foreign_customer_with_vat_number"` : une ligne imposable (code à `rate_category`) pour un client
    étranger **qui a** un numéro TVA. Le territoire suisse est la constante nommée `TERRITOIRE_SUISSE` de `kesh-core`
    (`CH` et `LI` : la Principauté de Liechtenstein est du territoire de la TVA suisse par le traité entre la Suisse et le
    Liechtenstein sur la TVA de 1994 — fondement non relu à la source, **à confirmer par le décideur TVA**, Q-4a-2) : une livraison à un client liechtensteinois n'est ni une exportation ni une vente à
    l'étranger. **Faux positif connu et assumé** (C-4a-13) : les codes d'exonération et d'exportation partagent le
    chiffre 220 — aucun attribut générique ne les sépare sans en lire le nom — ; une prestation exonérée à un client
    suisse (art. 23 LTVA) avertit donc à tort : l'avertissement est non bloquant, nomme la ligne, et le manuel le dit.

### Réglages, contrat, manuel

13. **AC-13** — `company_invoice_settings.default_product_price_type` : `GET`/`PUT /api/v1/company/invoice-settings`
    (`defaultProductPriceType`, Administrateur comme les autres réglages, route fermée aux clés d'API) ; **absent du
    corps : préservé** (patron #216) ; `gross` refusé (`400 PRICE_TYPE_NOT_SERVED`, C-0-7).
14. **AC-14** — `docs/api-external.md` : articles (dont le `PUT` en remplacement complet qui efface `vatCodeId`, et le
    taux recalculé), lignes de facture (`vatCodeId`, `priceType`, `productId` transitoire, `vatCodeSource` en réponse,
    proposition posée seulement si compatible avec le taux envoyé), contacts, réglages,
    `GET /vat-codes/proposal?context=sale_document&productId=` (`accountId` facultatif dans ce contexte), `warnings`, validation (lignes codées, refus et
    avertissements neufs, années non servies et leurs raisons, `VAT_CODE_REQUIRED` (AC-7) et son `details`, `INVOICE_LINE_PRODUCT_NOT_FOUND`) ; ⚠️ en tête de la section des
    factures.
15. **AC-15** — Manuel FR (chapitre facturation et chapitre TVA, `.tex` seulement) : code d'une ligne de facture, d'où
    il vient, champ vide re-proposé, ce que la validation écrit, années non servies, pays et numéro TVA figés (pays
    inconnu : rien n'est supposé), avertissements (dont le faux positif d'exonération) ; les captures sont de 85-4b.
16. **AC-16** — i18n quatre locales : refus neufs (`VAT_CODE_REQUIRED`, `VAT_SALE_CODE_EXPECTED`,
    `INVOICE_LINE_PRODUCT_NOT_FOUND`, `CONTACT_VAT_NUMBER_INVALID`, `PRICE_TYPE_NOT_SERVED` s'il n'existe pas encore) et avertissements neufs
    (`VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_CODE_COUNTRY_MISMATCH`, `VAT_DOCUMENT_NOT_CODED`) ;
    `sitesTotal` recompté si l'écran les consomme (85-4b) ; taux cités dans un message : fonction de formatage par locale
    (AC-6, C-4a-23).

### Tests prescrits (AC-17)

- **Proposition** (règle pure puis dépôt) : article codé l'emporte sur le compte ; article **non valide pour la méthode
  (société assujettie) → remplacé par son équivalent actif et valide, source `article`** (un article au code de vente
  réduit, date TDFN ou au taux forfaitaire : l'équivalent réduit, **jamais** le défaut du compte au taux normal) ; sans
  équivalent valide → sauté, le défaut du compte prend le relais ; **non admis hors assujettissement** (société non
  assujettie) → sauté, **jamais d'équivalent** ; inactif → équivalent s'il y en a un, sinon sauté (comme le défaut) ;
  article valide pour la méthode → rendu tel quel (l'effective n'est pas touchée) ; filtre de genre appliqué à
  l'équivalent de l'article ; compte seul ; équivalence de méthode du défaut du compte (source `equivalence`) ;
  **une seule fonction de recherche d'équivalence** pour les deux rangs (test : même résultat pour le même jeu) ; code saisi jamais remplacé ; `productId` d'une autre société refusé sans fuite, **même `400 INVOICE_LINE_PRODUCT_NOT_FOUND`** que l'inconnu, `details.line` juste ;
  **filtre de genre** : compte de produit dont le défaut est un code d'achat, puis un code de diminution → aucun code
  posé (ou l'équivalence), jamais le code refusé ; article idem ; **compte effectif** : ligne sans compte → défaut des
  réglages, à l'enregistrement **et** à la route (même code rendu) ; `productId` ne change pas le compte ;
  **compatibilité** : `vatRate` envoyé 8.1 sur un compte au défaut réduit → aucun code posé, taux et montant inchangés,
  `VAT_CODE_PROPOSAL_NOT_APPLIED`, puis validation refusée `VAT_CODE_REQUIRED` avec ce code proposé ; taux égal → code
  posé sans avertissement ; `GET /vat-codes/proposal?context=sale_document&productId=` rend `source = "article"`, sans
  `accountId` rend la proposition du compte des réglages ; sans `context`, réponses actuelles inchangées ; `productId`
  sans `context` → 400 ; appelants existants (`None, None`, `genre_de_document = None`) inchangés ; `context` inconnu → 400 ;
  aucune proposition → validation refusée `VAT_CODE_REQUIRED` (avec `details.lines` et `proposedVatCodeId`) en
  effective, acceptée en non assujetti ; **une ligne d'un brouillon ancien sans code n'est jamais codée par la
  validation**.
- **Prédicat partagé** (AC-8) : test pur de `service_documents_codes` par (statut non assujetti, effective ×
  convenu / reçu, TDFN × convenu / reçu, forfaitaire × convenu / reçu) : raisons et priorité de la méthode ; chaque site
  (`VAT_CODE_REQUIRED`, générateur, avertissement d'AC-9) rend le même verdict pour la même date (un test par site sur
  le même jeu de dates) ; le `grep` de M11 (AC-8), sur les modules des documents, ne rend aucun site hors du prédicat.
- **Pièce `per_line`** (C-4a-25) : brouillon `per_line` à vingt lignes d'un même code et d'un même compte, montants
  choisis pour que la somme des TVA de ligne s'écarte de `line_vat_amount(Σ bases, taux)` de plus d'un centime →
  validé, vingt bases, **aucun `VAT_AMOUNT_DEVIATION`** à la réponse, à l'audit de la validation ni à celui de
  l'écriture ; même facture en `per_rate` → une base, aucun avertissement.
- **Brouillon** : `PUT` qui ne change que `priceType` (puis que `vatCodeId`) d'une ligne → version incrémentée, valeur
  relue, **jamais** un `200` sans écriture (`is_no_op_change`, C-4a-21) ; `PUT` identique, lignes re-proposées au même
  code → no-op (version inchangée).
- **Article, comparateur** : `PUT` d'article qui ne change que `vatCodeId` (puis qui l'efface) → version incrémentée,
  audit écrit, valeur relue ; `PUT` identique → no-op (version inchangée). Le cas `priceType` seul est celui de 88-3a2
  (AC-13), non répété.
- **Lignes** : commentaire et titre avec `vatCodeId` refusés ; ligne chiffrée à zéro sans code non comptée dans
  `VAT_CODE_REQUIRED` ; code d'une autre société refusé au brouillon (`VAT_CODE_NOT_FOUND`) ; code d'achat et code de
  diminution refusés (`VAT_SALE_CODE_EXPECTED`) sur l'article **et** la ligne ; refus de code d'une validation :
  `details.line` = **position** de la ligne de facture (facture à trois lignes, la deuxième fautive) ; ordre des refus ;
  **aucun `VAT_AMOUNT_DEVIATION` sur une facture codée juste** (le pré-contrôle sans ligne de TVA ne fuit pas dans
  `warnings` ni dans l'audit) ; un avertissement de l'écriture porte la plus petite position du code de son groupe.
- **Taux depuis le code** : code au taux normal sur une facture de 2023 → taux de 2023 ; `vatRate` contraire remplacé
  avec `VAT_RATE_FROM_CODE` ; catégorie sans taux → `VAT_RATE_MISSING_AT_DATE`, taux envoyé gardé ; **article** : taux
  du jour, remplacé, refus de la 89-7 inchangé (test `products_revenue_account_e2e.rs:561` vert) ; catégorie du code
  dont le seul taux est désactivé (`SansTaux`) : taux désactivé renvoyé → `VAT_RATE_NOT_VALID_AT_DATE`, taux actif
  d'une autre catégorie renvoyé → accepté avec `VAT_RATE_MISSING_AT_DATE` ; `PUT` sans `vatCodeId` efface le code,
  sans `priceType` conserve le type. Ligne : `priceType` envoyé l'emporte sur celui de l'article.
- **Écriture** : facture à trois lignes (deux comptes, deux codes dont une exportation) → bases par (compte, code),
  une ligne de TVA, groupes justes (ordre des codes), créance première et arrondi dernier, `warnings` ; le formulaire
  de l'Epic 83 calculé sur la période compte 200, 220, 303 justes (test d'intégration avec `calculer_formulaire`) ;
  deux taux sous un même code (dérive) → deux lignes de TVA, même groupe, avertissement ; la facture validée **se
  règle, se solde, se rapproche et s'avoure** comme avant (régression : suites existantes vertes).
- **Années non servies** : TDFN, reçu, TDFN et reçu (raison de la méthode) → écriture sans code, avertissement à la
  réponse **et** à l'audit ; non assujetti → aucune exigence ; code sain exigé même en TDFN.
- **Gel** : période déposée → `409 VAT_PERIOD_FILED` ; dévalidation d'une écriture comptée dans un décompte déposé →
  `409 VAT_RETURN_FROZEN`, rien ne bouge.
- **Client** : `supply_country` (`address_country`, `NULL` sans) et `customer_vat_number` figés, inchangés après
  modification du contact, effacés à la dévalidation (même `UPDATE`) ; **contact sans pays d'adresse → `NULL`, aucun
  avertissement** ; avertissements (a) et (b), client liechtensteinois sans avertissement ; `vatNumber` suisse (forme,
  chiffre de contrôle, suffixe `MWST`, stockage `CHE…`) invalide refusé, étranger libre (2 à 20), au-delà refusé ;
  audit.
- `gross` refusé sur l'article, la ligne, les réglages ; réglage absent du corps préservé.
- **Multi-société** : code, article d'une autre société refusés (`VAT_CODE_NOT_FOUND` / `400` à l'enregistrement, `404` à la route de proposition), sans fuite ; RBAC des
  routes touchées inchangé (test existant par rôle).
- **Mutations** : (M1) ignorer le code de l'article dans la proposition ; (M15) sauter l'article non valide pour la méthode
sans chercher son équivalent (le défaut du compte au taux normal revient) ; (M16) chercher l'équivalent de l'article hors
assujettissement, ou lui donner la source `equivalence` ; (M17) retirer `vat_code_id` de `products::is_no_op_change` →
le `PUT` d'article qui ne change que le code est rendu sans écriture ; (M2) écrire la TVA par taux au lieu de par
  code ; (M3) ne pas refuser une ligne sans code en effective ; (M4) écrire des lignes codées en TDFN ; (M5) lire
  `contacts.country` au lieu de `address_country` ; (M6) numéroter les refus par rang d'écriture au lieu de position ;
  (M7) laisser passer un code de diminution sur une ligne ; (M8) proposer au rang « compte » sans filtre de genre ;
  (M9) garder les avertissements du pré-contrôle ; (M10) poser une proposition dont le taux diffère du taux envoyé ; (M11) réécrire dans un site la condition « année
servie » au lieu d'appeler le prédicat, ou poser un bras `_ =>` sur son verdict ; (M12) retirer `price_type` ou `vat_code_id` de `is_no_op_change` ; (M13) écrire
la créance à `Pied.brut` au lieu de `Pied.total` sur une facture arrondie (l'écriture ne s'équilibre plus) ; (M14)
agréger les bases d'une pièce `per_line` par (compte, code) → le test « pièce `per_line` » rougit.

## Tâches

- [x] T1 — Tests d'abord (AC-17).
- [x] T2 — Règle pure de proposition (article filtré **et traduit par l'équivalence**, une seule recherche d'équivalence
      pour les deux rangs, filtre de genre d'un document de vente), wrapper (équivalences de l'article), compte effectif
      partagé, route de proposition (`context`, `productId`, `accountId` facultatif), `taux_du_code`, **prédicat
      `service_documents_codes`** (AC-8, `match` exhaustifs sans bras `_`, extension de 86-4a prévue), conversion
      `langue_taux` et `format_vat_rate` (AC-6).
- [x] T3 — Articles (route, dépôt, contrôles, taux depuis le code, `is_no_op_change` d'article : `vat_code_id`), réglage du
      type par défaut.
- [x] T4 — Lignes de facture : `productId` transitoire (refus nommé), proposition (compatible avec le taux envoyé),
      taux depuis le code, type copié, `warnings`, `is_no_op_change` étendu (C-4a-21).
- [x] T5 — Validation : contrôles sur les positions, `VAT_CODE_REQUIRED`, générateur codé à côté de l'ancien, années
      non servies, gel, dévalidation.
- [x] T6 — Contacts (`vatNumber`, fonction pure partagée), pays et numéro figés, avertissements.
- [x] T7 — `docs/api-external.md`, manuel FR, i18n.

## Dépendances

- **85-2** : colonnes et enums. **85-3** : `pied` et `par_code` (montants de TVA par code, règle de la pièce).
- Epic 81 (proposition, contrôles, sélecteur), Epic 84 (gel `VAT_PERIOD_FILED`).
- Attendu par **85-4b** (champs, `warnings`, `productId`, route de proposition, refus), **85-5** (lignes de facture
  codées que l'avoir hérite ; générateur codé dont l'avoir contre-passe la forme), **85-6** (`supply_country`,
  `customer_vat_number`, codes des lignes), **85-7a** (`vatNumber` du fournisseur, forme de `VAT_RATE_FROM_CODE`, fonction
  pure du numéro TVA).

## Inventaire des chemins qui créent ou valident une facture

À clore au développement (`grep -rn "validate_invoice\|invoices::create\b\|INSERT INTO invoice_lines"`) : création par
l'écran et par l'API (`routes/invoices.rs`), `validate_invoice` (route `routes/invoices.rs:1032` ; **seed de
démonstration** `kesh-seed/src/pieges.rs:592`, dont les factures doivent rester validables : société non assujettie ou
lignes codées par le seed, à vérifier), sauvegarde et restauration (`backup.rs`, colonnes de 85-2) ; **`invoices::create` est
l'unique `INSERT INTO invoices` de production** (relevé de 85-3, AC-9 — à recontrôler au même `grep`), factures récurrentes (Epic 80, à venir : même proposition et même validation), import de ventes
externes (epic à venir : hors périmètre, l'interface est le champ `vatCodeId`). Chaque site passe par la même
proposition et la même validation, ou s'écrit comme angle mort.

## Dev Notes

- Modules : `kesh-core` (règle pure de proposition, fonction du numéro TVA, constante du territoire ; un assembleur pur
  des lignes codées de vente, à côté de `planifier_codage` ; `format_vat_rate` et `LangueTaux`, AC-6), `kesh-db` (`products.rs`, `invoices.rs`, `contacts.rs`,
  `company_invoice_settings.rs`, `vat_lines.rs`), `kesh-api` (routes `products`, `invoices`, `contacts`,
  `company_invoice_settings`, `vat_codes`, `errors.rs`), `kesh-i18n`, `docs/`. **Cinq modules** ; dérogation
  ci-dessous.
- Aucun nom de code en dur : chiffre (`form_box` 220, 221, 235 par constante), genre, catégorie, juridiction,
  territoire de la juridiction.
- Règle `ActivityRequired` de 86-1b (un code de vente imposable valide en TDFN ou au taux forfaitaire porte une
  activité) : **sans effet ici** — cette story ne crée ni ne modifie aucun code TVA, elle en pose sur des lignes et des
  articles ; les codes qu'elle propose sont ceux de la société, déjà passés par la route des codes.

### Dérogation à la règle de splitting

Cinq modules, mais les contacts et les réglages ne portent qu'un champ chacun, sans règle propre hors du contrôle de
forme ; les séparer en story coûterait une story au-delà de la borne de dix. **Mais le poids de la story n'est pas
là** : il est dans la proposition branchée (règle pure, wrapper, route), les contrôles par position et l'écriture
codée — trois sujets qui se testent ensemble (la validation consomme la proposition et les contrôles). Risque
accepté, avec **la coupe écrite d'avance** si la validation de la fiche ou la revue du développement ne converge
pas (sévérité égale ou supérieure d'une passe à l'autre) : **85-4a1** = articles, contacts, réglages, `productId`,
proposition, taux depuis le code, `warnings`, AC-1 à AC-6, AC-11, AC-13 et AC-14 à AC-16 ; **85-4a2** = validation (AC-7 à AC-10 et AC-12,
générateur codé, années non servies, gel), qui dépend de 85-4a1. La coupe coûte une story de plus : l'epic passerait à
onze, au-delà de la borne, et se déciderait alors avec l'orchestrateur.

## Choix autonomes et questions produit

- **C-4a-1** — Le taux d'une ligne codée est **remplacé** par celui du code à la date, avec avertissement, plutôt que
  refusé : le code décide (principe 1), le taux n'est qu'un instantané (conception § 1.6).
- **C-4a-2** — `VAT_CODE_REQUIRED` à la validation seulement (registre C-0-8).
- **C-4a-3** — Une base par (compte, code) et une TVA par code : la ventilation analytique par compte reste celle
  d'aujourd'hui ; le code ajoute une dimension.
- **C-4a-4** — **`supply_country` lu sur `address_country` du contact, `NULL` sans** (rédigé « sinon `country` » à la
  première version : faux, `contacts.country` n'est jamais écrit et vaut toujours `CH`). Contexte : aucune adresse de
  livraison dans Kesh ; quand elle existera, elle l'emportera (plan point 1). Alternative écartée : retomber sur le
  pays de la société (inventerait une preuve) ou sur `CH` (faux pour tout contact étranger sans adresse structurée).
  Réversible : une colonne lue, aucune écriture neuve.
- **C-4a-5** — Code d'un article : genres `sale` et `outside` seulement, hors diminutions, juridiction `CH`.
- **C-4a-6** — Catégorie du code **sans aucun taux** à la date : on ne remplace rien (le taux envoyé, contrôlé, reste),
  on avertit (`VAT_RATE_MISSING_AT_DATE`). Motif : signaler, jamais bloquer ; la liste de taux est celle de la société,
  le défaut n'est pas dans le document. Alternative écartée : refuser. Réversible.
- **C-4a-7** — **La validation n'applique aucune proposition.** Un brouillon d'avant l'epic (lignes sans code) est refusé
  `VAT_CODE_REQUIRED` avec le code proposé dans `details`, et se corrige en un enregistrement ; le serveur ne code pas
  en silence, au moment où le document devient opposable. Alternative écartée : coder à la validation (« après
  proposition »). Réversible (une branche de la validation).
- **C-4a-8** — La validation **ne recalcule pas** le taux d'une ligne : le total vu ne bouge pas ; la dérive éventuelle
  s'avertit. Conséquence : une ligne de TVA par (code, taux).
- **C-4a-9** *(révisé à la P9, C-0-15 ; E86-21, décision de l'orchestrateur)* — **Rang « article » filtré comme le défaut
  du compte, équivalence de méthode comprise** : la proposition ne propose jamais un code que les rangs 1 à 4 refuseraient
  (principe C-4b-v1-3 de l'Epic 81, étendu à l'article) ; un code d'article non valide pour la méthode est remplacé par
  son équivalent actif et valide (source `article`), sinon sauté. Contexte : la version d'origine sautait l'article sans
  équivalence (conception § 1.3 : « si **ce défaut** n'est pas valide… »), si bien qu'un article au code de vente
  réduit, en TDFN ou au taux forfaitaire, tombait sur le défaut du compte au taux normal — taux légal faux sans signe
  visible. Alternatives écartées : laisser 86-4a l'étendre (la règle est ici, une seule fonction de recherche, et 86-4a
  la réemploie sans la redéfinir) ; sauter sans équivalent (le défaut). Réversible : une branche de la règle pure.
- **C-4a-10** — `VAT_SALE_CODE_EXPECTED` : nom neuf, parce qu'aucun refus existant ne couvre un code d'achat, de
  correction ou d'acquisition sur un produit, ni une diminution sur une vente. Réversible avant la fusion (nom d'API).
- **C-4a-11** — Les contrôles de code d'une ligne valent **en toute année** ; seul `VAT_CODE_REQUIRED` est borné aux
  années servies.
- **C-4a-12** — `warnings` additif sur la réponse d'écriture d'une facture, `vatWarnings` à l'audit.
- **C-4a-13** — Le faux positif de l'avertissement (a) sur les exonérations (chiffre 220 partagé avec l'exportation) est
  **assumé** : seul un nom de code les distinguerait. Alternative écartée : ne tester que 221 (laisserait passer
  l'exportation à un client suisse, le cas du plan, point 4).
- **C-4a-14** — Numéro TVA du contact : **une** fonction pure, la règle des inscriptions ; forme stockée `CHE…` pour un
  numéro suisse (comme `ide_number`), jamais avec suffixe.
- **C-4a-15** — **`productId` transitoire sur la ligne**, jamais persisté : le lien ligne → article n'existe pas côté
  serveur (Contexte) et le créer exigerait une colonne de la migration de 85-2 (`invoice_lines.product_id`), hors
  décision ; la provenance de la proposition est de la présentation (Q-2-1 de 85-2). Alternative écartée : laisser
  l'écran copier le code de l'article dans `vatCodeId` (la source serait alors « saisi », jamais « article »). Si
  l'Epic 70 ou 80 ajoute `invoice_lines.product_id`, `productId` s'y branchera sans changer le contrat.
- **C-4a-16** — **`productId` ne fournit pas de compte de produit** : le compte effectif d'une ligne est celui de la
  validation (ligne, sinon réglages), à la proposition comme à l'écriture. Contexte : la version précédente ajoutait le
  compte par défaut de l'article entre les deux ; la validation ne le connaît pas (la ligne ne garde pas l'article), si
  bien que le code aurait été proposé d'après un compte où la ligne ne sera pas passée. L'écran recopie déjà le compte
  de l'article sur la ligne. Alternative écartée : persister le compte de l'article sur la ligne quand `productId`
  arrive (changement silencieux d'imputation pour un client de l'API). Réversible.
- **C-4a-17** — **Une proposition n'est posée que si elle est compatible avec le taux envoyé** ; sinon la ligne reste
  sans code et l'avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED` le dit (nom neuf, réversible avant la fusion). Contexte :
  AC-5 remplace le taux d'une ligne codée par celui du code ; appliqué à un code que l'utilisateur n'a pas choisi, il
  changerait le montant d'une facture d'un client de l'API qui n'envoie pas de code. Le code **saisi**, lui, décide
  (C-4a-1). Alternatives écartées : poser la proposition et remplacer le taux (la proposition l'emporterait sur une
  saisie) ; poser la proposition sans toucher au taux (ligne incohérente, écart averti à chaque validation).
- **C-4a-18** — **Un seul helper `taux_du_code`** (`Taux(R)`, `SansCategorie`, `SansTaux`), pour l'article, la ligne de
  facture, la compatibilité d'une proposition et la facture fournisseur (85-7a). Lève l'ambiguïté « plus de taux
  actif » / « aucun taux » de la version précédente d'AC-1, que la lecture des taux actifs ne distingue pas.
- **C-4a-19** — **Filtre de genre d'un document de vente dans la proposition** (`genre_de_document: Option<GenreDeDocument>`,
  paramètre de la règle pure ; `context=sale_document` à la route, lu en énumération fermée `ContexteDeProposition`) : aux rangs article, compte et équivalence, un code d'achat, de correction,
  d'acquisition, de diminution ou étranger est sauté. Étend C-4a-9 au contrôle de genre neuf. Les autres appelants
  (écritures, contrepartie, rapprochement) sont inchangés. Le symétrique pour la facture fournisseur est à 85-7a, qui ajoute la variante `Achat` et la valeur
  `purchase_document` (C-7a-15 de 85-7a) : un enum plutôt qu'un booléen par genre (validation P5), pour qu'aucun état
  « vente et achat » ne soit représentable. Réversible avant la fusion.
- **C-4a-20** — **Un seul prédicat « année servie en documents codés »**, `service_documents_codes` (AC-8), pur, en
  `kesh-core`, appelé par tous les sites de l'Epic 85 qui jugent la condition (85-4a AC-7, AC-8, AC-9 ; 85-5 ; 85-7a)
  et dont les Epics 86 (TDFN, forfaitaire) et 87 (reçu) modifient seuls le verdict (le verdict servi de 86-4a porte
  la forme d'écriture, AC-8). Contexte : points 1 et 7 de l'Epic 87 (87-1a,
  C-1a-16) et 12 de l'Epic 86 (86-4). Alternative écartée : un booléen `est_servi` : il perd la raison, que l'avertissement
  d'AC-9 exige, et obligerait à la relire ailleurs. Réversible : une fonction. Les raisons `sale_method_differs` et
  `expense_nature_account` ne sont pas des raisons de non-service du prédicat : elles se jugent sur l'écriture de la
  vente (avoir, solde ; 86-4a).
- **C-4a-21** — **`is_no_op_change` compare `price_type` et `vat_code_id`**, sur les lignes telles qu'elles seraient
  écrites. Contexte : sans cela, un `PUT` qui ne change que l'un des deux est rendu `200` sans rien enregistrer (même
  défaut que celui corrigé par 16-1a pour le compte et 49-1a pour le type de ligne). Une seule correction, ici ;
  88-3a2 (AC-13) la teste pour le type. Alternative écartée : laisser 88-3a corriger le seul `price_type`, deux
  correctifs sur la même fonction.
- **C-4a-22** — **`INVOICE_LINE_PRODUCT_NOT_FOUND`** : code neuf pour un `productId` inconnu ou d'une autre société
  (`details { line, productId }`), à la place du `400` sans code de la P3. Contexte : 85-4b ne pouvait que montrer
  le message ; un code lui permet de placer le focus sur la ligne. Réversible avant la fusion (nom d'API).
- **C-4a-23** — **Écriture des taux** : nombres dans les `details`, une fonction de formatage par locale pour les
  messages — décision du mainteneur du 2026-12-10, **alignée sur la release des Epics 81 à 83** (commit `a7f177a2f`,
  `formatSwissRate`) : nombre à la virgule en français et au point ailleurs, zéros de fin retirés ; « % » du gabarit de
  chaque locale (fr `8,1 %`, de `8.1 %` avec espace ordinaire, it et en `8.1%`). La fonction serveur,
  `kesh_core::accounting::vat_lines::format_vat_rate`, est **posée et possédée ici** (85-4a précède 85-5, 85-6
  et 85-7a, qui l'appellent) et rend les mêmes chaînes que l'écran, par une table de cas commune ; l'écran n'a **aucun**
  formateur propre : il réemploie `formatSwissRate` (85-4b, AC-18). Alternatives écartées : l'espace insécable et le
  « 8.1% » hors français de la préparation (non alignés sur la release) ; laisser 85-7a la poser (C-7a-18) — deux
  stories antérieures en auraient besoin. Réversible : une fonction.
- **C-4a-24** *(réécrit à la P9, C-0-15)* — **Le rang « article » traduit l'équivalence de méthode ici** (C-4a-9) ;
  86-4a (C-4-12, AC-9) **la réemploie** et n'a rien à ajouter à la règle pure : elle en adapte seulement l'affichage et
  les tests des méthodes qu'elle sert. Le test « article non valide pour la méthode » d'AC-17 est écrit ici dans sa
  forme finale (équivalent trouvé → code de l'équivalent, source `article` ; aucun équivalent → sauté).
- **C-4a-26** — **Accesseur `est_assujetti_en_methode_effective()` sur le verdict** (AC-8). Contexte : 85-5 (étape 1 de
  l'AC-1) doit savoir, pour avertir d'une vente non codée, que la société est assujettie en méthode effective, et sa
  fiche interdit de recopier la condition ; le verdict `Servi` ne le dit plus seul dès que 86-4a y range le taux net.
  Option retenue : un accesseur du verdict, seul endroit où la clause s'écrit. Alternatives écartées : un accesseur sur
  `StatutTva` (il relirait méthode et mode à côté du prédicat : deux écritures de la condition) ; laisser 85-5 lire
  `Servi | NonServi(Received)` (faux dès 86-4a). Réversible : une méthode.
- **Q-4a-p7-1** — **Emplacement de `format_vat_rate`** (AC-6, C-4a-23 ; passe P7 ciblée sur la P6). Contexte : la fonction
  était posée dans `kesh-i18n`, que `kesh-qrbill` (PDF, 85-6) ne peut pas appeler : il ne dépend que de `kesh-core` et
  déclare n'avoir aucune dépendance directe sur `kesh-i18n` (`crates/kesh-qrbill/src/types.rs:231`) ; `kesh-core` ne dépend
  pas de `kesh-i18n` et n'a pas à en dépendre (crate pure, sans I/O, quand `kesh-i18n` lit ses catalogues sur disque,
  `crates/kesh-i18n/src/loader.rs:49`) : il ne prend donc pas `Locale`. Option retenue : la fonction dans `kesh-core`, la langue en enum `LangueTaux` que
  l'appelant serveur remplit depuis `Locale`. Alternatives écartées : ajouter `kesh-i18n` aux dépendances de `kesh-qrbill`
  (contredit `types.rs:231`) ; faire recevoir au PDF le taux déjà formaté (la table vivrait alors hors du crate qui
  l'imprime). Réversible : un déplacement de module.
- **C-4a-25** — **Pièce `per_line` : une base par ligne chiffrée** (AC-8). Contexte : relevé de 85-3 (AC-4) et de sa
  passe P5 — la tolérance des avertissements de l'Epic 81 est d'un centime par ligne de base de l'écriture, et
  l'agrégation par (compte, code) la réduirait à un centime pour un écart qui croît avec le nombre de lignes.
  Alternatives écartées : filtrer `VAT_AMOUNT_DEVIATION` des seuls `warnings` du document (l'audit de l'écriture,
  écrit par `create_in_tx`, le garderait) ; passer une tolérance à `create_in_tx` (toucherait les contrôles de
  l'Epic 81 pour un cas transitoire) ; recalculer la TVA en `per_rate` (changerait le montant d'une pièce existante,
  contraire à 85-3). Coût : des écritures plus longues pour les seules pièces `per_line`, qui s'éteignent. 85-5
  (avoir d'une pièce `per_line`) contre-passe ligne par ligne et n'en dépend pas ; à lui signaler. Réversible.
- **Q-4a-1** — La proposition « exclu » du type *loyer* de l'Epic 70 doit-elle devenir une proposition de code ?
  Tranché : oui, par le chiffre de l'exclusion (230), à l'intégration avec l'Epic 70 si son type entre dans `main` ;
  sinon rien à faire ici (écrit au fichier d'epic, recoupements).
- **Q-4a-2** — Le Liechtenstein est-il du territoire suisse pour les avertissements pays (AC-12) ? Tranché : **oui**
  (traité de 1994 entre la Suisse et le Liechtenstein sur la TVA ; fondement non relu à la source), constante nommée `TERRITOIRE_SUISSE` ; **à faire confirmer par le décideur TVA** au
  rapport de l'epic. Réversible : une constante.

## Notes de version

- Les lignes de facture et les articles portent un **code TVA** ; la validation écrit des lignes codées, que le
  décompte compte directement. ⚠️ Contrat : `400 VAT_CODE_REQUIRED` à la validation d'une ligne sans code (année
  assujettie en méthode effective) ; `400 VAT_SALE_CODE_EXPECTED` ; taux d'une ligne codée recalculé depuis le code
  (avertissement `VAT_RATE_FROM_CODE`) ; `priceType` (`gross` refusé jusqu'à la prise en charge des prix TTC) ; une ligne
  de TVA par code dans l'écriture ; `warnings` sur les réponses d'écriture des factures ; `PUT /products` sans
  `vatCodeId` efface le code (remplacement complet).
- Le code proposé n'est posé sur une ligne que s'il s'accorde avec le taux envoyé (avertissement
  `VAT_CODE_PROPOSAL_NOT_APPLIED` sinon) ; `GET /vat-codes/proposal` accepte `context=sale_document` et `productId`.
- `400 INVOICE_LINE_PRODUCT_NOT_FOUND` pour un `productId` inconnu ; un `PUT` de brouillon qui ne change que le type de
  prix ou le code d'une ligne est désormais enregistré (il était rendu `200` sans rien écrire).
- Le contact porte un numéro TVA ; la facture fige le pays et le numéro TVA du client à la validation.
- Le code d'un article non valide pour la méthode de la date est remplacé, à la proposition, par son équivalent (comme
  le défaut du compte) ; un `PUT` d'article qui ne change que le code est désormais enregistré.
- Les factures des années en TDFN, en taux forfaitaire ou en contre-prestations reçues ne sont pas encore codées.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
- 2026-12-10 — Validation P1 (passe complète, modèle A) : 0 critique, 2 HIGH, 12 MEDIUM, 5 LOW avant remédiation. HIGH :
  rang « article » de la proposition sans entrée côté serveur (la ligne ne garde pas son article) → `productId`
  transitoire (AC-3, AC-4, C-4a-15) ; repli `supply_country` sur `contacts.country`, colonne jamais écrite qui vaut
  toujours `CH` → `address_country` sinon `NULL` (AC-12, C-4a-4). MEDIUM remédiés : signature du wrapper et filtre du
  rang article (AC-4, C-4a-9) ; refus par position de ligne de facture et ordre des refus écrit (AC-7) ; champ `warnings`
  et audit définis (AC-6) ; « ligne chiffrée » définie, lignes commentaire et titre (AC-3) ; refus de genre
  `VAT_SALE_CODE_EXPECTED` créé, diminutions exclues (AC-1, C-4a-10) ; réconciliation de la 89-7 faite, catégorie sans
  taux, sémantique du `PUT` (AC-1, C-4a-6) ; aucune proposition appliquée à la validation, contrôles en toute année
  (AC-7, C-4a-7, C-4a-11) ; avertissements pays : territoire de la juridiction, faux positif 220 assumé, Liechtenstein
  (AC-12, C-4a-13, Q-4a-2) ; `vatNumber` : `CheNumber` et règle des inscriptions réemployées, forme stockée (AC-11,
  C-4a-14) ; ordre des lignes d'écriture, `vat_group` déterministe, une TVA par (code, taux) (AC-8, C-4a-8) ; dévalidation
  (même `UPDATE`) et gel `VAT_RETURN_FROZEN` (AC-10, AC-12) ; coupe de la dérogation écrite (Dev Notes). LOW remédiés :
  priorité des raisons d'AC-9, seed de démonstration à l'inventaire, réglage absent préservé, tests prescrits complétés
  (M5 à M7), lien avec 85-5 (écriture, non lignes).
- 2026-12-10 — Validation P2 (passe complète, modèle B) : 0 critique, 1 HIGH, 6 MEDIUM, 9 LOW avant remédiation. HIGH :
  le pré-contrôle par positions (AC-7) ne porte que des lignes de base, et `avertissements_du_groupe` y signale en
  méthode effective la « TVA oubliée » de chaque groupe imposable → avertissements du pré-contrôle jetés, ceux de
  l'écriture réelle repris (AC-7, AC-8). MEDIUM remédiés : conversion de `line` des avertissements de l'écriture définie
  (AC-6) ; filtre de genre de la proposition d'un document de vente (AC-4, C-4a-19) ; route de proposition alignée sur
  l'enregistrement (`context=sale_document`, `accountId` facultatif, même compte effectif) (AC-4) ; compte de l'article
  retiré du repli, qui n'est pas celui de la validation (AC-3, AC-4, C-4a-16) ; règle du taux de l'article rendue
  décidable (`taux_du_code`, AC-1, AC-5, C-4a-18) ; proposition posée seulement si compatible avec le taux envoyé
  (AC-4, C-4a-17, `VAT_CODE_PROPOSAL_NOT_APPLIED`). LOW remédiés : nom de la contrainte de 85-2 et type d'une ligne non
  chiffrée ; lignes citées (`vat_rates.rs:288`, `vat_settings.rs:907`/`898`, chemin de `csv_tables.rs`) ; préséance du
  `priceType` ; re-proposition après effacement ; fondement du Liechtenstein ; inventaire (aucune duplication ni
  conversion) ; pré-traitement du numéro TVA du contact ; « rien n'est persisté » ; `productId` d'une autre société en
  `400` (patron du contact). Tests et mutations M8 à M10 ajoutés. Statut laissé `drafted`.
- 2026-12-10 — Validation P3 (ciblée sur la P2) : 0 critique, 0 HIGH, 0 MEDIUM, 6 LOW avant remédiation, tous remédiés ;
  passe ciblée, modèle C. Les six remédiations de la P2 (H1, M1 à M6) sont justes au code relu (`avertissements_du_groupe`
  l. 608-680, `proposer_code` l. 247, `find_for_category_at_date` l. 307, `journal_entries.rs:934`, `JournalEntryWithLines`
  rendu par `create_in_tx`) et cohérentes entre elles. LOW : sites de construction d'`EntreeProposition` sous-inventoriés
  (wrapper, `entree_du_compte` de l'Epic 82, quatre littéraux de tests) et `article` du wrapper précisé (identifiant du
  code) (AC-4) ; `taux_du_code` en exécuteur générique (AC-5) ; forme de `VAT_RATE_MISSING_AT_DATE` au brouillon, sans
  `group` (AC-5) ; refus d'un `productId` inconnu au patron « Ligne N : … », sans `details.line` inventé (AC-3) ; « ligne
  chiffrée à zéro » contradictoire avec sa définition (AC-3) ; ordre des refus de la validation (genre de toutes les
  lignes, puis rangs) et positions des lignes chiffrées pour la conversion de `line` (AC-6, AC-7). Statut `ready-for-dev`.
- 2026-12-10 — Validation P4 (intégration de la reprise ; passe d'intégration, modèle B) : 0 critique, 1 HIGH, 4 MEDIUM,
  4 LOW avant remédiation, tous remédiés (décompte recompté sur ce Change Log, périmètre : cette passe seule). HIGH :
  `is_no_op_change` ignore `price_type` et `vat_code_id` (point 9, 88-3a P1) → comparaison étendue, sur les lignes telles
  qu'écrites (AC-3, C-4a-21, M12). MEDIUM : (1) AC-8 écrivait la créance à `Pied.brut` alors que l'écriture actuelle la
  porte à brut + arrondi, soit `Pied.total` (relu à `invoices.rs:2077-2091`) → corrigé, équilibre testé (AC-8, M13) ;
  (2) condition « année servie » écrite à trois sites (AC-7, AC-8, AC-9) → un prédicat pur partagé
  `service_documents_codes` à `RaisonNonServi` (AC-8, AC-9, C-4a-20, M11), `VAT_CODE_REQUIRED` cité à l'AC-7 ; (3) « l'écran
  l'offre en un clic » (AC-4, AC-7) contraire à C-4b-8 de 85-4b → réécrit ; (4) refus d'un `productId` inconnu sans
  code nommé → `400 INVOICE_LINE_PRODUCT_NOT_FOUND` (AC-3, AC-14, AC-16, C-4a-22). LOW : liste des valeurs de
  `details.reason` complétée (`sale_method_differs`, `expense_nature_account`, posées par 86-4a ; AC-9) ; propriétaire
  du rang « article » à l'équivalence dit (86-4a, C-4a-24) ; mention « duplication » de l'inventaire retirée ;
  écriture des taux (AC-6, AC-16, C-4a-23). Statut `drafted` (un HIGH et des MEDIUM : une passe ciblée suivra).
- 2026-12-10 — Validation P5 (ciblée sur la P4 ; passe ciblée, modèle C) : 0 critique, 0 HIGH, 4 MEDIUM, 4 LOW avant
  remédiation, tous remédiés (décompte recompté sur cette entrée, périmètre : cette passe seule). Remédiations de la P4
  relues au code : `is_no_op_change` (`invoices.rs:1167`, appel l. 1352 ; ni `price_type` ni `vat_code_id`), pose de
  l'arrondi (`invoices.rs:2077`, `lines[0].debit += amount` l. 2091), `StatutTva` (`kesh-core vat_settings.rs:552`),
  `status_at_on` (`kesh-db vat_settings.rs:107`), `VatMethod` (`vat_codes.rs:120`), `INVOICE_LINE_REVENUE_ACCOUNT_INVALID`
  (`errors.rs:8756`) : justes. MEDIUM : (1) pièce `per_line` : bases agrégées par (compte, code) → tolérance d'un
  centime par ligne de base (`tolerance_base_par_taux`, `vat_lines.rs:872`, `unites_de_comparaison` l. 781) pour un
  écart de 0,005 par ligne de facture → `VAT_AMOUNT_DEVIATION` parasite sur une pièce juste (relevé de 85-3) → une
  base par ligne chiffrée pour une pièce `per_line` (AC-8, C-4a-25, test, M14) ; (2) le prédicat de la P4 faisait
  « retirer » TDFN et forfaitaire de `NonServi` par 86-4a sans dire comment le générateur saurait écrire au taux net
  (fichier d'epic, *Partage avec l'Epic 86* ; 86-4a AC-3) → le verdict servi porte la forme d'écriture, ajoutée par
  86-4a (AC-8, C-4a-20) ; (3) le contrôle de M11 (« grep `Agreed` hors de cette fonction : zéro site de production »)
  était faux au code (`vat_form.rs:406`, `vat_settings.rs:880`, `vat_xml.rs:686`, `vat_periods.rs:556`) → borné aux
  modules des documents, motif élargi à la méthode (AC-8, AC-17) ; (4) la fonction d'écriture d'un taux (C-4a-23) sans
  nom ni propriétaire, alors que 85-7a (C-7a-18) se proposait de la poser → `kesh_i18n::formatting::format_vat_rate`,
  posée et possédée ici, même table de cas que `formatVatRate(d, locale)` de 85-4b (AC-6, C-4a-23). LOW : paramètre de
  genre en énumération (`genre_de_document: Option<GenreDeDocument>`, `context` fermé) pour que 85-7a ajoute `Achat` et
  `purchase_document` sans second booléen (AC-4, C-4a-19) ; forme de `INVOICE_LINE_PRODUCT_NOT_FOUND` précisée (première
  ligne refusée, `details.line`, non `rejected[]`) (AC-3) ; règle `ActivityRequired` de 86-1b sans effet ici (Dev
  Notes) ; propriétaire de `VatMethod::impot_au_decompte` (86-4a AC-1, le fichier d'epic dit 86-3) (AC-8). Statut
  `drafted` (des MEDIUM : une passe ciblée suivra).
- 2026-12-10 — Validation P6 (ciblée sur la P5 ; passe ciblée, modèle B) : 0 critique, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation, tous deux remédiés (décompte recompté sur cette entrée, périmètre : cette passe seule). Remédiations de la
  P5 relues au code : `tolerance_base_par_taux` (`vat_lines.rs:872`, comparaison stricte `>` l. 661), tolérance posée à
  `bases.len()` (l. 781), `format_money` et la liste de `lib.rs:14` (`format_vat_rate` à ajouter à côté), forme de
  `INVOICE_LINE_REVENUE_ACCOUNT_INVALID` (`errors.rs:8756`) : justes ; calcul 0,01 × n ≥ 0,005 × (n + 1) juste pour
  n ≥ 1 ; `document_de_vente` : 0 résidu dans la fiche. MEDIUM : AC-8 n'offrait aucun accesseur de « assujetti en
  méthode effective » (clause lue par 85-5, AC-1 étape 1, qui l'a renvoyée ici) alors que `Servi` n'est plus cette
  clause dès que 86-4a y range le taux net → `ServiceDocumentsCodes::est_assujetti_en_methode_effective()` (AC-8,
  C-4a-26, test). LOW : `est_servi()` sans type porteur → écrit sur `ServiceDocumentsCodes`. Statut `drafted` (un MEDIUM remédié : une passe ciblée suivra).
- 2026-12-10 — Validation P7 (ciblée sur la P6 ; passe ciblée, modèle C) : 0 critique, 0 HIGH, 1 MEDIUM, 0 LOW avant
  remédiation (décompte recompté sur cette entrée, périmètre : cette passe seule). Remédiations de la P6 relues : le
  prédicat `ServiceDocumentsCodes::est_assujetti_en_methode_effective()` (AC-8, l. 305-308) est juste et tient C-4a-26 et
  l'AC-1 de 85-5 ; test par (statut, méthode, mode) l. 319 ; la clause n'est écrite qu'à un endroit. MEDIUM : la fonction
  `format_vat_rate` était posée dans `kesh-i18n` (AC-6, C-4a-23), alors que `kesh-qrbill`, qui rend le PDF (85-6, P2),
  n'en dépend pas et n'y a pas accès (`crates/kesh-qrbill/src/types.rs:231`) → déplacée dans `kesh-core` avec
  l'enum `LangueTaux` (Q-4a-p7-1), noms corrigés l. 251 et C-4a-23. Table de cas : les langues hors français passent à
  `8.1%` (Q-4b-2 de 85-4b, tranchée à la fiche de 85-4b l. 331 et 374 ; signalée par un message d'un autre agent, vérifiée
  au texte). Historique P5 et P6 non réécrit. Résidus hors de cette fiche, à reprendre : 85-5 AC-1 étape 1 (verdict
  « Servi ou NonServi(Received) » à remplacer par `est_assujetti_en_methode_effective()`) ; 85-7a l. 103 et 428
  (`document_d_achat: bool` / `document_de_vente`, à passer à `GenreDeDocument::Achat` / `purchase_document`) ; 85-6
  P2 (nom et emplacement de `format_vat_rate` à reprendre). Statut `drafted` (un MEDIUM remédié : une passe ciblée
  suivra). Axes exercés : diff P6 entier, `grep -nF` des symboles et de la valeur `format_vat_rate`/`formatting::`,
  `Cargo.toml` de kesh-qrbill, kesh-i18n et kesh-core, `types.rs:231`, 85-4b l. 331 et 374. Non exercés : compilation
  et tests (consignes communes) ; 85-5, 85-6, 85-7a au-delà des renvois.
- 2026-12-10 — Validation P8 (ciblée sur la P7 ; passe ciblée, modèle B) : 0 critique, 0 HIGH, 0 MEDIUM, 3 LOW avant
  remédiation (décompte recompté sur cette entrée, périmètre : cette passe seule). Remédiation de la P7 relue et juste
  au code : `kesh-qrbill` ne dépend que de `kesh-core` (`crates/kesh-qrbill/Cargo.toml`, `kesh-core = { path =
  "../kesh-core" }`) et déclare n'avoir aucune dépendance directe sur `kesh-i18n` (`types.rs:231`) ; `kesh-core` porte
  déjà `rust_decimal` ; `Locale { FrCh, DeCh, ItCh, EnCh }` (`kesh-i18n/src/lib.rs:21`) se convertit en `LangueTaux`
  sans perte ; aucun énum de langue préexistant dans `kesh-core`, `kesh-qrbill` ni `kesh-i18n` (pas de doublon) ;
  table hors français `8.1%` conforme à Q-4b-2 (85-4b l. 331 et 543-545) ; fichier d'epic (l. 163) et 85-7a (AC-14,
  C-7a-18) déjà au nouveau nom. Valeur `kesh_i18n::formatting::format_vat_rate` grepée : restes dans les seules entrées
  datées P5 et P7 (non réécrites). LOW : (1) Q-4a-p7-1 citait « son choix B-3 » de `kesh-qrbill`, alors que B-3
  (`types.rs:249`) ne vise que le chargeur de test `depuis_ftl` → renvoi à `types.rs:231` ; (2) « `kesh-core` ne peut pas
  prendre `Locale` » donné sans motif (aucun cycle : `kesh-i18n` ne dépend pas de `kesh-core`) → motif écrit (crate pure,
  `kesh-i18n` lit ses catalogues sur disque, `loader.rs:49`) ; (3) Dev Notes : `format_vat_rate` et `LangueTaux`
  absents de la liste du module `kesh-core` → ajoutés. Relevé hors de cette fiche, à reprendre : 85-6 (AC, l. 84,
  C-6-12) garde au PDF hors français l'écriture d'aujourd'hui (`8.0%`, `0.00%`) et n'appelle `format_vat_rate` que pour
  le français, ce qui contredit « une seule fonction par côté … aucune autre » du fichier d'epic (l. 163) et « que 85-5
  et 85-6 reprennent » de Q-4b-2 (85-4b l. 545) — à arbitrer par l'orchestrateur ; la phrase d'AC-6 « 85-6 l'appelle »
  reste vraie pour le français. Statut `ready-for-dev` (aucun finding au-dessus de LOW ; remédiations de rédaction,
  hors code de production). Axes exercés : diff P7 entier, `grep -nF` des noms, `Cargo.toml` de kesh-qrbill, kesh-core,
  kesh-i18n, `types.rs:231` et 249, `lib.rs:21`, `loader.rs:49`, 85-4b, 85-6, 85-7a, fichier d'epic. Non exercés :
  compilation et tests (consignes communes) ; registre `epic-85-choix-autonomes.md` (Q-4a-p7-1 à y reporter par
  l'orchestrateur).
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-6 et C-4a-23 : `format_vat_rate` rend les chaînes de l'écran pour la même locale — nombre de `formatSwissRate` (virgule en français, point ailleurs, zéros de fin retirés), « % » du gabarit de la locale (fr `8,1 %`, de `8.1 %` à espace ordinaire, it et en `8.1%`) ; espace insécable et `8.1%` hors français retirés ; table de cas commune de sept vecteurs écrite ; 85-4b n'a plus de formateur d'écran propre. Décompte : 2 sites réécrits (AC-6, C-4a-23), 0 finding au-dessus de LOW après revue. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — Validation P9 (intégration de la reprise ; passe d'intégration, modèle A ; hors plafond si la fiche a déjà eu huit passes (décision du coordinateur)) : 0 critique, 0 HIGH, 2 MEDIUM, 3 LOW avant remédiation, tous remédiés (décompte recompté sur cette entrée, périmètre : cette passe seule). Points intégrés, relus au code et aux fiches (`epic/tva-6-tdfn` : 86-4a ; `epic/tva-8-reste` : 88-3a2) : **E86-21** (C-0-15) : le rang « article » de `proposer_code` traduit l'équivalence de méthode (`vat_lines.rs:247` : rang article rendu tel quel, équivalences du seul défaut ; wrapper `vat_lines.rs:249`) → `EntreeProposition.equivalences_article`, une seule recherche d'équivalence pour les deux rangs, source `article`, jamais d'équivalent hors assujettissement, C-4a-9 révisé, C-4a-24 réécrit, AC-4, AC-17 (cas de l'article), mutations M15 et M16, T2 ; **E86-20, E86-25, E86-12** : AC-8 prévoit `ServiAuTauxNet` et `Received { au_taux_net }` (code `received` inchangé), `match` exhaustifs sans bras `_`, pas de `#[non_exhaustive]`, accesseur `est_assujetti_en_methode_effective()` faux pour le taux net, `VAT_CODE_REQUIRED` vente (`Servi` et `ServiAuTauxNet`) / achat (`Servi`) (AC-7), prédicat `VatMethod::impot_au_decompte` nommé, AC-9 (raisons), M11 étendue au bras `_` ; **E86-26** : conversion nommée `langue_taux(Locale) -> LangueTaux` (kesh-api, `match` exhaustif), seule et réemployée par 85-6 et 86-5b (AC-6, test) ; **E86-27, E86-28** : aucune insécable produite, substitution seulement si elle réapparaissait (AC-6) ; **E86-24** : un seul formateur de chaque côté (AC-6), aucune autre mention prescriptive (`formatVatRate` : restes dans les seules entrées datées P5 et P7) ; **87/88 n° 13 et 18** : `products::is_no_op_change` (`products.rs:292-298`) ne compare ni `vat_code_id` ni `price_type` — `price_type` gardé par 88-3a2 (AC-13), dit sans dupliquer (AC-1). MEDIUM : (1) le même comparateur d'article ignorait **`vat_code_id`, champ posé par cette story** : un `PUT` qui ne change que le code était rendu `200` sans écriture ni audit, et 88-3a2 AC-13 ne garde que `price_type` → `vat_code_id` ajouté au comparateur (AC-1, T3, test, M17) ; (2) AC-8 suggérait `Servi { au_taux_net: bool }` et son accesseur « faux pour `Servi { au_taux_net: true }` », alors que 86-4a retient une variante distincte (C-4a-7 de 86-4a) et que rien n'imposait le `match` exhaustif → réécrit (AC-8, *Extension prévue*). LOW : numérotation AC-19 de 88-3a devenue AC-13 de 88-3a2 (AC-3, C-4a-21) ; code d'article refusé au genre : sauté sans équivalent (AC-4) ; `code()` de la raison inchangé dit à l'AC-9. Statut `drafted` (des MEDIUM : une passe ciblée suivra). Axes exercés : `grep -nF` de `proposer_code`, `EntreeProposition`, `impot_au_decompte`, `LangueTaux`, `is_no_op_change`, `formatVatRate` ; `vat_lines.rs` du dépôt (l. 195-290, wrapper l. 215-300), `products.rs:285-298`, `kesh-api/Cargo.toml`, fiches 86-4a (AC-2, AC-9, C-4-12) et 88-3a2 (AC-13), fichier d'epic et registre (C-0-15), 85-4b, 85-5, 85-7a au-delà des renvois. Non exercés : compilation et tests (consignes communes) ; le fond des fiches 85-4b, 85-5, 85-6, 85-7a, 86-5b.
- 2026-12-10 — Validation P10 (ciblée sur la remédiation de la P9 ; passe ciblée, modèle B) : 0 critique, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation, le MEDIUM remédié dans la fiche, le LOW signalé hors fiche (décompte recompté sur cette entrée, périmètre : cette passe seule). MEDIUM : résidu de la remédiation P9 du verdict servi — AC-8 disait encore « vrai pour `Servi` sans forme au taux net », formule d'une forme `Servi { au_taux_net }` écartée à la P9 (`grep -nF` de la valeur : une occurrence, corrigée ; la variante `ServiAuTauxNet` n'existe qu'à 86-4a). Vérifié au code et aux fiches sœurs : `products::is_no_op_change` (`kesh-db products.rs:292-298`) ne compare ni `vat_code_id` ni `price_type`, comme dit AC-1 ; `EntreeProposition` (`kesh-core vat_lines.rs:210-223`) et ses six sites de construction (`kesh-db vat_lines.rs:287`, `vat_recoding.rs:894`, `vat_lines_tests.rs:190, :365`, `vat_recoding_tests.rs:232, :248`) sont ceux que cite AC-4 ; `proposer_code` à `vat_lines.rs:247` ; la citation de la conception (« si ce défaut n'est pas valide ») est exacte ; l'AC-19 de 88-3a est bien l'AC-13 de 88-3a2 ; 86-4a (`ServiAuTauxNet`, `Received { au_taux_net }`, `code()` inchangé, `est_assujetti_en_methode_effective`) concorde avec AC-8. LOW, hors fiche (à reprendre dans 88-3a2, non corrigé ici) : 88-3a2 AC-13 prévoit que 88-3a2 ajoute `type de ligne` au comparateur de facture « si le type n'y est pas », alors que la ligne 147 de cette fiche écrit « 88-3a2 n'en garde que son test » ; les deux fiches sont à aligner sur une même phrase. Axes exercés : grep de chaque symptôme corrigé en P9 (AC-19, `Servi { au_taux_net`, `vat_code_id` dans le comparateur, `ServiAuTauxNet`, `equivalences_article`, `langue_taux`, « sans forme »), lecture des passages P9 du diff, lecture croisée de 88-3a2 (AC-13), 86-4a (AC-2, C-4-12, AC-8) et du registre (C-0-15), vérification au code des lignes citées. Non exercés : compilation et tests (consignes communes) ; le fond de 85-4b, 85-5, 85-6, 85-7a, 86-5b, non relu. Statut `drafted` (un MEDIUM remédié : une passe de contrôle suit, Review Iteration Rule).
- 2026-12-10 — Validation P11 (ciblée sur la remédiation de la P10 ; passe ciblée, modèle C) : 0 critique, 0 HIGH, 0 MEDIUM, 1 LOW avant remédiation (décompte recompté sur cette entrée, périmètre : cette passe seule). La seule remédiation de la P10 (AC-8, verdict servi : « vrai pour `Servi` (aucune forme au taux net dans cette story : `ServiAuTauxNet` n'existe qu'à 86-4a) ») est juste : `grep -nF "sans forme au taux net"` ne rend plus aucun site dans 85-4a (les deux occurrences restantes sont dans l'entrée P9 et P10 du Change Log, relevés datés), `grep -nE "Servi \{ ?au_taux_net"` ne rend aucun site de production ; AC-8 (l. 347-351), *Extension prévue* (l. 360-368), AC-7 (l. 318) et la ligne 431 concordent avec 86-4a (`ServiAuTauxNet`, `Received { au_taux_net }`, `code()` inchangé). Le retour à la ligne de la l. 348 est sans effet de lecture. LOW, hors fiche (aucune correction) : 85-5 l. 549-550 écrit « vrai pour `Servi` (sans forme au taux net) », tournure exacte pour la forme d'aujourd'hui, à laisser ; le LOW de la P10 (88-3a2 AC-13 « si le type n'y est pas, 88-3a2 l'ajoute » contre l. 147 de cette fiche) reste à aligner dans 88-3a2 par son auteur. Axes exercés : `git show b15e00b26`, `grep -nF`/`-nE` des valeurs corrigées dans la fiche, 85-5 et le fichier d'epic, relecture AC-7, AC-8 et *Extension prévue*. Non exercés : compilation et tests (consignes communes) ; le fond de 85-4b, 85-5, 85-6, 85-7a, 86-5b. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-11 — **Développement** (agent de développement, skill `bmad-dev-story`, non interactif). Détail au Dev Agent
  Record ci-dessous. Statut `review`.
- 2026-12-12 — **Revue de code P1** (passe complète, modèle A) : 0 critique, 1 HIGH, 2 MEDIUM, 6 LOW (décompte du
  rapport `85-4a-review-p1.md`). Prémisses relues au code avant chaque correctif ; commit `ac6079093`.
  - **H1** (Q-4a-3, tranchée par le coordinateur) : prémisse juste (`validate_invoice`, seconde passe `VatLineRefused`
    → `Invariant`). Corrigé : étape (2 sexies) de `validate_invoice`, année servie qui écrit de la TVA →
    `sale_documents_vat::controler_le_role_de_la_tva_due`, `400 DESIGNATED_ACCOUNT_WRONG_TYPE` nommant le compte, avant
    l'exercice et la numérotation ; `WrongTypeDesignatedAccount.role` (`expectedRole`, `actualRole` aux `details`),
    message `error-designated-account-wrong-role` (quatre locales) ; test
    `un_compte_de_tva_due_sans_le_role_est_refuse_en_le_nommant` (sans rôle puis rôle étranger : 400, brouillon, aucun
    numéro). Contrat, manuel et Dev Agent Record (Q-4a-3 annotée, issues n° 1 et 2 retirées) alignés.
  - **M1** : prémisse juste (`args.set("reason", message)` avec le texte français de `kesh-core`). Corrigé : cause
    fermée `ContactVatNumberInvalid { suisse }`, deux messages traduits (`error-contact-vat-number-invalid-swiss`,
    `-foreign`, quatre locales ; l'ancienne clé à `{ $reason }` retirée), `details.reason` (`swiss_format`,
    `foreign_format`) ; test du message par le catalogue.
  - **M2** : prémisse juste (aucun test sur l'écriture codée). Ajouté
    `une_facture_codee_se_regle_se_solde_s_avoue_et_se_devalide` : règlement partiel puis solde du reste (escompte),
    avoir d'une facture à deux codes et d'une pièce `per_line`, règlement annulé puis dévalidation — vert sans
    changement de production.
  - **L1** : 85-3 P2-L4 tracé dans la fiche 85-5 (*Recontrôle à l'étape 0*, point 6) : c'est la fiche 85-5 qui le porte.
  - **L2** : lignes `VAT_CODE_NOT_FOUND` et `VAT_CODE_INACTIVE` de la table § 10 complétées (factures, validation,
    articles, `details`). **L3** : vérifié, la section « Les factures client codées » est la première des factures
    (avant le type de ligne) et porte le ⚠️ en tête : rien à changer. **L4** : conforme au précédent du taux (« avant le
    statut ») ; écrit au contrat. **L5** : manuel, refus d'un code imposable hors assujettissement (et du compte de TVA
    due sans rôle) ajoutés. **L6** : voir mutations.
  - **Mutations jouées une par une** (chacune rouge constatée, puis remise ; journaux `e854a/mut-*`) : M1, M2, M3, M4,
    M5, M6, M7, M8, M9, M10, M12, M13, M14, M15, M16, M17 — toutes rouges. M2 a **survécu** au premier jeu (une seule
    TVA de code par taux dans les tests) : test ajouté `deux_codes_au_meme_taux_donnent_deux_lignes_de_tva`, puis M2
    rouge. M9 jouée par un substitut observable (un avertissement du pré-contrôle rendu en refus) : rouge sur la facture
    codée juste — le pré-contrôle produit bien la « TVA oubliée » qu'il faut jeter. M11 : grep, zéro site.
  - **Gates** : fmt ; clippy `--workspace --all-targets -D warnings` vert ; nextest ciblée `p1-cible` (1096/1096) ;
    nextest **complète** `review-p1` (place 2) : **8917 exécutés, 8917 passés, 29 ignorés**. Frontend non touché, écran
    inchangé : pas de `front.sh` ni d'E2E.
  - Écart de méthode déclaré : une retouche du fichier de test `invoice_vat_codes_e2e.rs` (fermeture `regler`) a été
    faite par un petit script au lieu de l'outil d'édition (consignes communes) ; contenu relu et passé au gate.
- 2026-12-12 — **Revue de code P2** (passe complète, modèle B) : 0 critique, 0 HIGH, 2 MEDIUM, 4 LOW (rapport
  `85-4a-review-p2.md`). Prémisses relues au code ; code par l'outil d'édition seulement.
  - **M-1** : prémisse juste (le test de la facture codée ne lisait que des statuts). Corrigé : chaque écriture est lue et
    comparée en multiensemble (compte, débit, crédit, code, rôle, groupe) — vente (100 à 8,1 % : 1100 D 108.10, 3000 C
    100 base groupe 1, TVA due C 8.10 tax groupe 1), règlement (1000 D 90, 1100 C 90), solde du reste par escompte
    (4000 D 16.74, TVA due D 1.36, 1100 C 18.10), ventes à deux codes (groupes 1 et 2 dans l'ordre des codes) et
    `per_line` (trois bases), avoirs qui soldent la vente compte par compte, contre-passation du règlement, écriture
    supprimée à la dévalidation et code gardé sur la ligne.
  - **M-2** : prémisse juste. Test `le_controle_du_role_ne_joue_que_pour_une_tva_codee_ecrite` : compte de TVA due sans
    rôle, facture codée sans TVA (exportation) d'une année servie → 200 ; année non servie (TDFN) → 200 ; date non
    assujettie → 200 ; compte archivé → refus existant `INACTIVE_OR_INVALID_ACCOUNTS`. Mutations jouées une par une :
    **M18a** (« retirer `tva > 0` ») rouge, **M18b** (« retirer le `match` sur `service` ») rouge (`e854a/mut-M18a`,
    `mut-M18b`), code remis.
  - **L-1** : `kesh-core` rend la cause fermée (`NumeroTvaContactInvalide::{FormeSuisse, FormeEtrangere}`,
    `as_str` = `details.reason`) ; `contacts.rs` ne recopie plus le nettoyage ni le préfixe `CHE`. Tests du noyau adaptés
    (cause par cas, préfixe lu après nettoyage).
  - **L-2**, **L-3** : contrat — `expectedRole?` et `actualRole?` décrits comme champs facultatifs de
    `details.rejected[]` ; ordre du refus de rôle écrit (avant l'exercice, la numérotation et `ACCOUNT_NOT_POSTABLE`,
    `INACTIVE_OR_INVALID_ACCOUNTS` excepté).
  - **L-4** : la **vraie M9** est jouée (`e854a/mut-M9vrai`) : les avertissements du pré-contrôle rendus par
    `controler_validation` et repris dans `warnings` → test rouge, la réponse portant un faux
    `VAT_AMOUNT_DEVIATION` (attendu 12.15, trouvé 0.00) ; code remis.
  - **Gates** : fmt ; clippy `--workspace --all-targets -D warnings` vert ; `crates/kesh-db/` non touché → nextest
    ciblée `review-p2` (kesh-core entier, `invoice_vat_codes_e2e`, `textes_coherents`, lib kesh-api, binaires des
    contacts, `vat_settings_e2e`) : **2089 exécutés, 2089 passés, 5 ignorés**. Frontend non touché : pas de
    `front.sh` ni d'E2E.
- 2026-12-12 — **Revue de code P3** (passe complète, modèle A) : 0 critique, 0 HIGH, 0 MEDIUM, 4 LOW du périmètre
  (rapport `85-4a-review-p3.md`), corrigés en un lot.
  - **L-1** : `RefusDocumentTva::ContactVatNumberInvalid { cause: NumeroTvaContactInvalide }` porte l'énum de `kesh-core`
    jusqu'à `kesh-api/errors.rs`, qui rend `details.reason = cause.as_str()` : les valeurs `swiss_format` et
    `foreign_format` ne sont plus écrites qu'une fois (kesh-core) ; `contacts.rs` passe la cause telle quelle.
  - **L-2** : `actualRole` asserté présent (`get("actualRole") == Some(&null)`, non l'index qui rend `Null` pour une clé
    absente) ; `designated_account_type_e2e.rs` asserte l'**absence** de `expectedRole` et `actualRole` dans un refus de
    type (35-3).
  - **L-3** : (a) cas à deux codes posé dans l'ordre inverse des identifiants (exportation puis normal), groupes
    inchangés — le groupement par code est éprouvé ; (b) commentaire de renvoi à 85-5 sur la correction de TVA du solde
    « sans code » ; (c) cas TDFN : « aucune ligne codée » asserté.
  - **L-4** : relevé de l'entrée P2 corrigé ici, sans la réécrire : le journal `e854a/review-p2.log` ne porte plus la
    nextest ciblée déclarée (« 2089/2089 ») — l'étiquette a été réemployée par l'orchestrateur pour la **nextest
    complète** du commit `0774d3ef3`, dont le résultat est **8918 exécutés, 8918 passés, 29 ignorés** ; c'est ce
    relevé qui vaut pour la P2. Étiquette neuve pour ce lot : `review-p3`.
  - **Gates** : fmt ; clippy `--workspace --all-targets -D warnings` vert (`clippy-p3`) ; nextest **complète**
    `review-p3` (place 2) : **8918 exécutés, 8918 passés, 29 ignorés**. Frontend non touché : pas de `front.sh` ni
    d'E2E.
- 2026-12-12 — **Revue de code P4** (passe ciblée sur `61d3c8170`, modèle B) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW**
  (rapport `85-4a-review-p4.md`). Boucle close. Tendance : P1 0/1/2/6 (modèle A) → P2 0/0/2/4 (modèle B, complète bornée à
  la remédiation : règle métier neuve) → P3 0/0/0/4 (modèle A, ciblée ; LOW du périmètre corrigés en lot) → P4 0/0/0/0
  (modèle B, ciblée). Mutations M1 à M17 (M11 par grep), M18a, M18b et la vraie M9 jouées, toutes rouges. Gates au
  dernier commit de code `61d3c8170` : nextest complète 8918/8918 (29 ignorés) ; frontend complet vert après la P1
  (8925/8925, aucun fichier frontend touché depuis). Statut `done` après fusion dans l'epic (orchestrateur).

## Dev Agent Record

### Étape 0 — recontrôles (lignes lues, ce qui en est fait)

- Registre `epic-85-choix-autonomes.md`, C-0-4, C-0-7, C-0-8, C-0-11, C-0-13, C-0-14, C-0-15 : appliqués tels quels ;
  aucune contradiction avec la fiche.
- **C-2-14** (85-2, « les quatre clés neuves vers `vat_codes` sont des emplois », `vat_codes.rs:51-64`, `EMPLOIS`) :
  **confirmé** au code — un code porté par un article ou une ligne de document est employé (suppression refusée,
  `references_of_in_tx`) ; rien à changer. Manuel `rapports-comptables.tex:835` (« Les codes employés », LOW-3 de 85-2)
  complété : compte, ligne d'écriture, article, lignes de facture, d'avoir et de facture fournisseur.
- **L1 de l'intégration 85-1/85-2** (`routes/invoices.rs` ~l. 605/655, `vat_code_id: None`, `price_type` au défaut à
  chaque `PUT`) : corrigé — `validate_line` porte le code saisi, la préparation (`sale_documents_vat::preparer_brouillon`)
  pose code, type et taux depuis la requête, à la création comme au `PUT`.
- **C-3-27** (ligne `gross` sur tout chemin d'entrée) : couvert — ligne envoyée (`priceType`), type copié de l'article
  (`productId`), ligne non chiffrée, article (`POST`/`PUT /products`), réglage (`defaultProductPriceType`) → `400
  PRICE_TYPE_NOT_SERVED` ; aucun chemin de production n'écrit `gross`.
- **C-3-29** (`CodePied { compte_id, code_id, net, tva }`) : la validation crédite une base par (compte, code) depuis
  `TauxPied.par_code` (`assembler_vente_codee`, kesh-core).
- **85-3 P2-L4** (`ligne_pied_de_facture` porte le compte brut) : le générateur codé calcule le pied sur les lignes
  **matérialisées** (étape 2 quater, compte effectif posé avant le générateur) ; `ligne_pied_de_facture` reste inchangée
  (lecture des totaux d'un brouillon, où seul le montant compte). L'avoir (L-2 de 85-3) reste à 85-5.
- **Issues à ouvrir, n° 3** (`contacts.country` toujours `CH`, #466) : `supply_country` lit `address_country`, `NULL`
  sans (C-4a-4), test `pays_et_numero_figes_et_avertissements_pays`.
- **Transmission 88-3a2 AC-13** : `products::is_no_op_change` comparait déjà `vat_code_id` **et** `price_type`
  (posés par 85-2, `products.rs:303-304`) ; de même `invoices::is_no_op_change` (85-2) : rien à ajouter, test M17/M12
  écrit ici (PUT d'article qui ne change que le code, PUT de facture qui ne change que le code, PUT identique re-proposé).
- Fichier d'epic, noms partagés : `VAT_CODE_REQUIRED` (`details.lines[] = { position, proposedVatCodeId,
  proposedSource }`), `VAT_SALE_CODE_EXPECTED`, `CONTACT_VAT_NUMBER_INVALID`, `INVOICE_LINE_PRODUCT_NOT_FOUND`,
  `PRICE_TYPE_NOT_SERVED`, `warnings`/`vatWarnings`, `productId` transitoire : respectés.
- `VatMethod::impot_au_decompte` (86-3) n'existe pas au dépôt : la méthode se juge par un `match` dans
  `service_documents_codes` seulement, comme le prévoit AC-8.
- Seed de démonstration (`kesh-seed/src/pieges.rs:598`) : aucune inscription TVA → `NonAssujetti`, factures validables
  sans code (inchangé).

### Inventaire des chemins qui créent ou valident une facture (clos)

`grep -rn "INSERT INTO invoices\|INSERT INTO invoice_lines\|invoices::create\|validate_invoice"` : production —
`invoices::create` (seul `INSERT INTO invoices`), `insert_lines`, route `POST/PUT /invoices` (préparation codée),
`validate_invoice` (route ; seed `pieges.rs`, non assujetti), `backup.rs:2699` (restauration : lignes recopiées telles
quelles, colonnes de 85-2). Factures récurrentes et import de ventes externes : à venir (angle mort écrit, interface
`vatCodeId`).

### Ordre des refus de la validation (relu au code, `invoices.rs::validate_invoice`)

(1) brouillon → (1 bis) projet → (2) réglages → (2 bis) total nul → (2 bis') arrondi, montant minimum, compte
d'arrondi → comptes désignés (verrou) → (2 taux) taux de la liste datée → (2 ter) comptes de produit → (2 quater)
matérialisation → **(2 quinquies) statut TVA, genre de toutes les lignes codées (positions), rangs 1 à 7
(`controler_tva_in_tx`, avertissements jetés), `VAT_CODE_REQUIRED`** → (3) exercice → numéro → écriture
(`create_in_tx`, gels 88 et 84 ; un refus de codage de cette seconde passe → `Invariant` 500 + `tracing::error!`).

### Gates réellement exécutés (journaux `kesh-gate-logs/epic-tva/epic-85/e854a/`)

- `cargo fmt --all -- --check` vert ; `clippy --workspace --all-targets -D warnings` vert (`clippy-final`, au commit de
  code `2b8b8fc17`).
- nextest complète, place 2 (dev4), au commit `2b8b8fc17` (`final`) : **8914 exécutés, 8914 passés, 29 ignorés**.
  Runs précédents : `complet1` (15 échecs : gardes `audit_acteur_garde`, `services_motif`, `textes_coherents`,
  `lexique_sondes`, clés de ligne de `invoice_line_types_e2e`, quatre tests de l'Epic 81-83 qui validaient une vente non
  codée dans une société assujettie en effective, le rattrapage du lettrage sur un schéma antérieur, un test de 85-2 au
  code imposable hors assujettissement, deux de mes tests) ; `complet2` (1 échec : repli dupliqué de
  `textes_coherents`) — tous corrigés.
- `front.sh final` : check, lint-i18n-ownership, build verts ; test:unit **8923/8925** — deux échecs de la garde
  `vat-refusals.test.ts` (la § 10 de `docs/api-external.md` porte `VAT_CODE_REQUIRED` et `VAT_SALE_CODE_EXPECTED`) ;
  liste `AUTRES_CODES_VAT` complétée (commit de test `vat-refusals.test.ts`), Vitest ciblé rejoué : **4/4** (`vitest-refus2`).
- E2E partiel (port 3854, `e2e-final`) : `invoice-revenue-account`, `invoice-pied-par-taux`, `invoice-comment-lines`,
  `contacts`, `invoice-unvalidate` : **19 passés, 2 ignorés**. Aucune spec neuve ni touchée : la story est serveur
  (l'écran est 85-4b) ; aucune capture d'écran (aucun contrôle visible).

### Fichiers

kesh-core : `accounting/vat_lines.rs`, `vat_lines_documents.rs` (neuf), `vat_lines_documents_tests.rs` (neuf),
`vat_lines_tests.rs`, `vat_recoding_tests.rs`, `vat_settings.rs`, `vat_settings_tests.rs` ; kesh-db : `errors.rs`,
`repositories/{invoices,mod,products,vat_lines,vat_recoding}.rs`, `repositories/sale_documents_vat.rs` (neuf),
`tests/{lettering_documents_backfill,lexique_sondes,vat_documents_repositories}.rs` ; kesh-api : `errors.rs`,
`helpers.rs`, `routes/{company_invoice_settings,contacts,contrepartie_tva,invoices,products,vat_codes}.rs`,
`tests/invoice_vat_codes_e2e.rs` (neuf), `tests/common/tva.rs`, `tests/{audit_acteur_garde,invoice_line_types_e2e,
services_motif,vat_concordance_e2e,vat_form_e2e,vat_pairing_e2e,vat_recoding_e2e}.rs` ; kesh-i18n : quatre
`messages.ftl` ; frontend : `src/lib/features/journal-entries/vat-refusals.test.ts` ; docs : `api-external.md`,
manuel FR `facturation.tex`, `rapports-comptables.tex`.

### Écarts à la fiche

- **Tests « rouges d'abord »** : écrits avec le code, dans le même mouvement ; leur pouvoir de détection est porté par
  des assertions qui nomment chacune la mutation qu'elles attrapent (M1, M2, M3, M4, M5, M6, M7, M8, M9, M10, M12, M13,
  M14, M15, M16, M17), **mutations non jouées une à une** (file de verrou lourd saturée : chaque compilation attendait
  20 à 40 minutes). À jouer en revue.
- M11 (grep des conditions hors du prédicat) : `grep -nE 'VatConsideration::(Agreed|Received)|VatMethod::(Effective|
  NetTaxRate|FlatRate)'` sur `repositories/{invoices,credit_notes,supplier_invoices,sale_documents_vat}.rs` et
  `routes/{invoices,credit_notes,supplier_invoices}.rs` : **zéro site** (le seul est `service_documents_codes`,
  kesh-core). Les `match` sur le verdict (générateur, `VAT_CODE_REQUIRED`) sont exhaustifs, sans bras `_`.
- Test d'intégration du formulaire : par la route `GET /vat-periods/2025/1/form` (chiffres 200, 220, 299, 500) et non
  `calculer_formulaire` en direct (le chiffre 303 n'est pas une figure du formulaire : la base imposable par taux est au
  299 et la TVA au 500).
- Tests de l'Epic 81-83 qui validaient une vente non codée en méthode effective : ils portent désormais sur une vente
  « d'avant l'Epic 85 », validée par l'aide de test `common::tva::valider_sans_codes` (année passée le temps de la
  validation en TDFN, donc non servie) — comportement voulu : une vente sans code est refusée (`VAT_CODE_REQUIRED`).
- Pièce `per_line` : six lignes (capacité du PDF) au lieu de vingt ; l'écart reste au-delà d'un centime (0,03).
- Avertissements de l'article (`warnings` de `POST`/`PUT /products`) : sans `line` (un article n'a pas de ligne).

### Choix de développement (à reporter au registre)

- **C-4a-27** — Les refus d'un document de vente codé sont une variante `DbError::VatDocumentRefused(RefusDocumentTva)`,
  une table de réponse (`vat_document_refusal`) ; le message d'un refus de code **sur une ligne** réemploie celui des
  rangs 1 et 2 de l'Epic 81 (une seule écriture du texte). Réversible.
- **C-4a-28** — La préparation du brouillon (proposition, taux, avertissements) se fait dans une **transaction de
  lecture séparée**, avant la transaction d'écriture de `invoices::create`/`update` (qui gardent leur signature et
  reçoivent les avertissements par `create_avec_avertissements`/`update_avec_avertissements`) ; lectures non
  verrouillantes, même limite que C-4b-p2-1. Une lecture de proposition par (compte, code d'article) par
  enregistrement. Réversible.
- **C-4a-29** — Taux des `details` en nombres JSON (`8.1`, entiers sans décimale : `0`), C-4a-23.
- **C-4a-30** — Le pré-contrôle de genre de la validation passe les lignes dont le code est inconnu (le rang 1 de
  `controler_lignes` les refuse avec la même position).

### Questions produit

- **Q-4a-3** — Le compte de TVA due désigné **sans rôle `VatPayable`** : la seconde passe de `create_in_tx` refuse la
  ligne de TVA (rang 6) et la validation rend `500` (défaut structurel, AC-7). Tranché comme la fiche ; à reconsidérer
  (refus de configuration nommé) — issue proposée. *(Annoté à la revue de code P1 : tranchée par le coordinateur le
  2026-12-12 — `400 DESIGNATED_ACCOUNT_WRONG_TYPE` nommant le compte, avant l'exercice et la numérotation ; corrigée
  dans la story, test `un_compte_de_tva_due_sans_le_role_est_refuse_en_le_nommant`. L'issue n° 1 ci-dessous est
  retirée, la n° 2 aussi : les mutations sont jouées.)*

### Issues à ouvrir (texte proposé)

1. (P2, `bug`) « Validation d'une facture codée : compte de TVA due désigné sans rôle `VatPayable` → 500 » — en année
   servie, l'écriture codée pose la TVA sur le compte désigné ; s'il ne porte pas le rôle TVA due, le contrôle de
   l'Epic 81 refuse la ligne à la seconde passe et la validation rend une erreur interne au lieu d'un refus de
   configuration qui nomme le compte. Relevé : développement de 85-4a.
2. (P3, `technical-debt`) « Mutations de 85-4a à jouer » — M1 à M17 écrites dans les tests, non jouées une à une
   pendant le développement (file du verrou lourd).
