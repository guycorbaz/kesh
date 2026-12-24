# Story 85-7a : Factures fournisseur codées — serveur

Status: done

Epic 85 « Les documents codés » (TVA-5, story 5.5 de la conception, côté serveur). **closes #396** (a : taux contrôlé à
la date ; b, c : TVA facturée saisie — l'assistant de l'Epic 82 les sert déjà pour l'écriture manuelle, cette story
les sert pour la facture fournisseur). Aucune migration (colonnes de 85-2). L'écran est 85-7b.

## Story

En tant que **comptable d'une société assujettie**,
je veux **saisir sur chaque ligne d'une facture fournisseur son code TVA et la TVA facturée, en HT ou en TTC selon la
convention de la pièce, et que la validation écrive des lignes codées**,
afin que **l'impôt préalable déduit soit celui qui est facturé (art. 28 LTVA), compté au bon chiffre (400, 405, part
non déductible, acquisitions), et que le décompte le reprenne sans recodage**.

## Contexte

- Conception § 1.6 (`supplier_invoice_lines.vat_code_id`, `vat_amount` — TVA **facturée**, saisie, #396 c ;
  `supplier_invoices.prices_include_vat` recopiée de l'année ; « le taux est contrôlé à la date du document »), § 1.3
  (contrôles ; l'écart TVA ↔ base × taux de plus d'un centime **avertit** : Kesh ne recalcule pas), § 3.1
  (déductibilité, #393 : part non déductible portée à la charge), § 9.2 (⚠️ taux contrôlé contre la liste datée,
  400 neuf ; `vatAmount` facultatif). Plan des factures, points 8 (prestations acquises à l'étranger : impôt sur les
  acquisitions, art. 45 LTVA), 9 (TVA d'importation : pièce à part au montant de TVA seul, base déclarée), 10 (numéro
  TVA du fournisseur).
- Existant (lignes lues à la validation P1) : `purchase_lines_form` (`supplier_invoices.rs:395` : positivité, centime,
  bornes 0-100 du taux — **aucun contrôle à la date**) ; `generate_purchase_journal_lines` (`:147` : débit de charge
  par ligne HT, débit de l'impôt préalable **agrégé** sur le compte des réglages, crédit des créanciers en **dernière**
  ligne ; `vat: None` à chaque ligne) ; `kesh_core::accounting::purchase_invoice_totals` (`purchase.rs:96`, TVA
  calculée par ligne, appelle `invoice_total_ttc`) ; brouillon et validation (`create_draft_in_tx` `:907`,
  `update_draft_in_tx` `:1085`, `validate_in_tx` `:2075`, `create_validated_in_tx` `:716`, `check_draft_input_in_tx`
  `:753` — **le** site de contrôle commun à la création et au `PUT`, que la complétion appelle aussi) ; complétion d'une
  pièce importée (`routes/imported_supplier_invoices.rs`, `POST …/{id}/complete`, contrôle `AMOUNT_MISMATCH` `:374`).
  Tests : `crates/kesh-api/tests/vat_rate_at_date_e2e.rs:7` (en-tête) et `:659-661` (« aucun contrôle de taux côté
  serveur avant TVA-5.5, #396 a »).
- **Ce que fait aujourd'hui une facture fournisseur selon l'année** (lu au code, `supplier_invoices.rs:147-205`,
  `:2075-2330`) : l'écriture ne lit **ni la méthode, ni l'assujettissement, ni le code** — elle débite le compte
  d'impôt préalable des réglages pour toute TVA > 0, en TDFN, en taux forfaitaire, en mode reçu et hors
  assujettissement comme en méthode effective. C'est le comportement des « années non servies » (AC-10) : il est
  **gardé tel quel**, sans régression ; il n'est pas juste en TDFN (aucun impôt préalable ne se déduit, art. 37
  LTVA, `droit-tva.md` § 1) — constat remis à l'Epic 86 (« à reprendre ailleurs »), non corrigé ici : 86-4a (AC-16 à AC-18) l'écrit au taux net, par
  la variante `ServiAuTauxNet` du verdict de `service_documents_codes` (AC-10) — en mode convenu seulement : une année
  TDFN ou au taux forfaitaire **en reçu** reste `NonServi(Received { au_taux_net: true })`, donc l'écriture actuelle,
  jusqu'à l'Epic 87.
- Symétriques à réutiliser (DRY) — **ce qui se réutilise, et ce qui ne se réutilise pas** :
  - se réutilisent : `ModeMontant`, `CompteTva`, `MotifCompteTva` (`vat_assistant.rs`), `vat::vat_from_gross` et
    `vat::line_vat_amount`, `vat_lines::scinder_tva` (`:863`), `tva_attendue` (`:879`), `tolerance_tva` (`:895`),
    `proposer_code` (`:247`), les contrôles `controler_lignes` (appelés par `journal_entries::create_in_tx`, étape
    2-ter) ;
  - **ne se réutilise pas** : `vat_assistant::proposer_lignes` (`:248`), mono-ligne (groupe 1 en dur), qui porte la
    contrepartie, refuse la TVA facturée hors méthode effective (`NoTaxLine`) et ne sert pas le genre `acquisition` ;
    une facture fournisseur a N lignes, des groupes par code, et garde l'écriture actuelle hors méthode effective.
    L'assembleur est donc **propre aux achats**, dans `kesh-core` (AC-15), et suit les **mêmes règles** que
    l'assistant : part non déductible = **ligne ordinaire sans attribut `vat`** (C-4-18 de 81-4b,
    `vat_assistant.rs:391`), part déductible = ligne `tax`, jamais recalculée.
  - `planifier_codage` refuse le genre `acquisition` (« non automatisé », `RefusPlan::GenreNonAutomatise`,
    C-82-5-8) : sans objet ici, l'assembleur d'achat écrit les acquisitions lui-même (AC-8).
- Codes d'acquisition (`codes-tva-final.md` : APSETRM…, dette au 38x « à confirmer », déduction 400 ou 405 selon la
  famille) ; le formulaire de l'Epic 83 les lit (`vat_form.rs:1774-1830` (et `:1352`) : base au 38x, ligne `tax` côté TVA due → 38x,
  côté impôt préalable → 400 ou 405 par `chiffre_de_deduction`, **le côté se lit par le rôle du compte**
  (`est_cote_impot_prealable`), base déclarée ignorée quand le groupe porte une base).

## Acceptance Criteria

### Saisie

1. **AC-1** — Les lignes de `POST`/`PUT /api/v1/supplier-invoices` (brouillon, création validée) et de la complétion
   d'une pièce importée acceptent `vatCodeId`, `vatAmount` (≥ 0, au centime), `declaredBaseAmount` (> 0, au centime) ;
   la pièce accepte `pricesIncludeVat` (défaut : `vat_years.prices_include_vat` de l'année de la date de la pièce
   (`vat_settings::status_at_on`), sinon `false`, recopié **à la création** ; modifiable sur le brouillon, **sans être
   recalculé** si la date change d'année). `vatRate` reste requis par la requête ; pour une ligne codée il est
   remplacé selon l'AC-4. Les champs entrent par la conversion commune `to_new_supplier_invoice`
   (`routes/supplier_invoices.rs:547`) : POST, PUT et complétion n'ont qu'un chemin. Le brouillon relu rend, par ligne,
   `vatCodeId`, `vatAmount`, `declaredBaseAmount`, et, pour la pièce, `pricesIncludeVat`. **Un `PUT` sans
   `pricesIncludeVat` garde la valeur du brouillon** (jamais recopiée de nouveau de l'année).
   **Le code se lit dans la société, dès l'enregistrement** (POST, `PUT`, complétion) : un `vatCodeId` inconnu ou d'une
   autre société → `400 VAT_CODE_NOT_FOUND` (ligne nommée par sa position, sans fuite : les deux cas sont
   indistinguables), **avant** toute lecture de sa catégorie ou de son taux — sans quoi le brouillon garderait une
   référence d'une autre société (la FK vers `vat_codes` ne porte pas la société) et l'avertissement
   `VAT_RATE_FROM_CODE` (`applied`) rendrait le taux de la catégorie d'une autre société. Même règle que 85-4a (« code
   d'une autre société refusé au brouillon »). Le reste des contrôles de code est jugé à la validation (AC-6).
2. **AC-2** — **Sens de la ligne** : `pricesIncludeVat = false` → `line_total` est le **net** (comportement actuel) ;
   `true` → `line_total` est le **brut**, et le net = brut − TVA de la ligne. La TVA de la ligne est `vatAmount` s'il
   est fourni, sinon la TVA attendue (net × taux en HT par `line_vat_amount`, `vat_from_gross` en TTC). **Trois
   formes de ligne**, reconnues par ce qu'elles portent : *ordinaire* ; *de TVA seule* (`declaredBaseAmount`
   présent, AC-9) : (net 0, TVA = `line_total`, brut = `line_total`), quelle que soit la convention ; *d'acquisition*
   (code de genre `acquisition`, AC-8) : (net = `line_total`, **TVA 0**, brut = `line_total`) — le fournisseur ne
   facture aucune TVA, la dette envers lui est le montant facturé. La fonction pure des totaux devient
   `purchase_invoice_totals(prices_include_vat, lignes) -> Totaux { lignes: [(net, tva, brut)], net, tva, brut }`,
   **seule définition** (brouillon, validation, complétion, miroir de l'écran 85-7b) ; elle ne dépend plus de
   `invoice_total_ttc` (la TVA se somme **par ligne**, comme aujourd'hui : TVA saisie, jamais regroupée par taux —
   C-3-5 de 85-3). Précondition, tenue par `purchase_lines_form` : en TTC, TVA de la ligne < brut, sinon refus
   `400 SUPPLIER_LINE_VAT_NOT_BELOW_GROSS` (code propre à la facture fournisseur, nommant la ligne — les codes
   `VAT_ASSISTANT_*` sont ceux de la route de l'assistant).
3. **AC-3** — **Proposition** (ligne **sans** `vatCodeId`) : `proposer_code` (`article = None`, `defaut` = code par
   défaut du compte de charge de la ligne, équivalence pour la méthode, statut et méthode **à la date de la pièce**).
   Elle s'exécute **à l'enregistrement du brouillon** (`POST`, `PUT`, complétion), jamais d'office ailleurs : le code
   proposé est **écrit sur la ligne et rendu** (`vatCodeId`, `vatCodeSource` : `entered`, `account`, `equivalence` ou
   absent ; la source n'est **pas** relue au `GET`, elle n'est pas persistée). La proposition d'**acquisition**
   (`Proposition::acquisition`, la famille du code d'achat proposé) est **rendue seulement** (`acquisitionCodeId`) :
   elle n'est jamais posée sur la ligne ni sélectionnée d'office — c'est l'utilisateur qui bascule la ligne en
   acquisition (« un appariement propose, il ne crée jamais »). La **validation ne propose rien** : une ligne chiffrée
   encore sans code, en année servie, est refusée (AC-6), avec le code que la proposition donnerait dans `details`,
   pour qu'un brouillon antérieur à cette version s'ouvre, se corrige et se valide.
   **Filtre de genre d'un document d'achat** (le symétrique de C-4a-19 de 85-4a, que 85-4a
   renvoie ici) : le champ `genre_de_document: Option<GenreDeDocument>` que 85-4a pose sur `EntreeProposition`
   (`GenreDeDocument::Vente` chez elle) reçoit ici **la variante `Achat`** — **un seul champ, aucun second booléen**,
   si bien qu'aucun état « vente et achat » n'est représentable (aucune assertion à écrire) ; **les sites qui construisent
   la structure** — ceux que 85-4a relève (`kesh-db vat_lines.rs:287`, `vat_recoding.rs:894`, les littéraux de
   `vat_lines_tests.rs` et `vat_recoding_tests.rs`) et l'appel de vente que 85-4a ajoute — gardent la valeur que
   85-4a leur donne (`None`, ou `Some(Vente)`) ; seuls la route de proposition et l'enregistrement d'une facture
   fournisseur passent `Some(Achat)`. Relu au `grep -rn EntreeProposition` à l'étape 0. La règle saute, aux rangs « compte »
   et « équivalence » (la facture fournisseur n'a pas de rang « article »), tout code qui n'est pas **une ligne
   ordinaire admise** : genre `purchase` et juridiction `CH` seulement — un code de vente, hors champ, de correction,
   **d'acquisition** ou étranger est sauté comme un code inactif (rang suivant, sinon aucune proposition). Le code
   d'acquisition, que l'AC-6 **admet** quand l'utilisateur l'a choisi, n'est jamais posé par une proposition : seule
   `acquisitionCodeId` le rend (ci-dessus). Motif : le défaut d'un compte de charge peut être un code que
   l'enregistrement poserait et que la validation refuserait (`SUPPLIER_LINE_VAT_CODE_KIND`), ou un code
   d'acquisition qui changerait l'écriture sans décision de l'utilisateur ; même motif que C-4a-9. **Une seule
   définition du genre admis**, dans `kesh-core` : une fonction qui rend la **forme admise** d'un code sur une pièce
   fournisseur (`Ordinaire` pour `purchase`, `Acquisition` pour `acquisition`, juridiction `CH` ; refus sinon),
   appelée par le contrôle de l'AC-6 (les deux formes admises) **et** par la règle de proposition (`Ordinaire`
   seulement). `GET /vat-codes/proposal`
   reçoit la valeur **`context=purchase_document`** (variante `Achat` de `GenreDeDocument` ; `context` est
   l'énumération fermée `ContexteDeProposition` de 85-4a, à laquelle cette story ajoute cette valeur, sans second
   paramètre de genre ; une valeur inconnue reste `400 VALIDATION_ERROR` ; filtre de genre ; `accountId` reste requis, la ligne ayant
   toujours un compte de charge ; `productId` refusé, `400 VALIDATION_ERROR`, comme hors `sale_document`) : l'écran
   85-7b l'appelle, pour que sa proposition soit celle de l'enregistrement.
   **Proposition compatible avec le taux envoyé** (C-4a-17 de 85-4a) : un code **proposé** (non saisi) n'est posé sur
   la ligne que si `taux_du_code` (AC-4) à la date de la pièce rend la valeur du `vatRate` envoyé (`Taux(R)` avec `R`
   égal, ou `SansCategorie` avec un taux envoyé nul) ou `SansTaux` (rien à comparer : le taux envoyé reste). Sinon la
   proposition **n'est pas posée** : la ligne reste sans code, son taux et son montant restent ceux envoyés (le
   contrôle contre la liste datée de l'AC-4 s'applique), et la réponse porte l'avertissement
   `VAT_CODE_PROPOSAL_NOT_APPLIED` (`line`, `details: { proposedVatCodeId, source, sent, codeRate }`, la forme de
   85-4a). Motif : sans cela, l'AC-4 remplacerait le taux — donc la TVA ou le net, donc le total — d'une pièce dont le
   taux a été saisi, par une décision de Kesh que l'utilisateur n'a pas prise ; la **TVA facturée** est un fait de la
   pièce. La validation refuse alors la ligne (`VAT_CODE_REQUIRED`, proposition dans `details`) ; l'écran la montre et
   renvoie à la modification de la facture, **sans application en un clic** (85-7b C-7b-9, comme 85-4b C-4b-8 : la
   fiche est en lecture seule). **Une ligne de TVA seule n'est jamais proposée** (son taux est 0 par construction : la
   compatibilité la refuserait chaque fois, avec un avertissement parasite) ; elle reçoit son code de l'utilisateur,
   et sans code la validation la refuse avec `proposedVatCodeId: null` (C-7a-15).
4. **AC-4** — **Taux, sur tous les chemins.** Le taux porté par la ligne (`vat_rate`, instantané lisible) se règle
   ainsi, à la date de la pièce :
   - ligne **codée**, code de genre `purchase` : le taux du code se lit par **le helper unique `taux_du_code`** de
     85-4a (AC-5, C-4a-18 : `Taux(R)`, `SansCategorie`, `SansTaux` ; exécuteur générique, appelé ici dans la
     transaction, juridiction du code, **à la date de la pièce**) — aucune seconde lecture du taux d'un code.
     `Taux(R)` : `R` **remplace** un `vatRate` contraire avec l'avertissement `VAT_RATE_FROM_CODE` (comme 85-4a
     AC-5, `{ sent, applied, vatCodeId }`) ; `SansCategorie` (code d'achat sans catégorie) : 0, de même ;
   - ligne d'**acquisition** et ligne de **TVA seule** : `vat_rate = 0` (aucune TVA facturée par le fournisseur ; le
     taux de l'impôt sur les acquisitions se lit au code à l'écriture, AC-8) ; un `vatRate` ≠ 0 envoyé sur une ligne
     d'acquisition est remplacé par 0 avec `VAT_RATE_FROM_CODE` (`applied: 0`) ; sur une ligne de TVA seule il est
     refusé (AC-5) ;
   - ligne **sans code**, ou code qui rend `SansTaux` (catégorie sans taux actif à la date ; ce dernier cas avec
     l'avertissement existant `VAT_RATE_MISSING_AT_DATE`, forme `{ code, line, category }` sans `group` de 85-4a AC-5,
     C-4a-6) : le `vatRate` envoyé est conservé et
     **contrôlé contre la liste datée** (`vat_rates::ensure_rates_valid`, `VatRateBasis::DocumentDate`) →
     `400 VAT_RATE_NOT_VALID_AT_DATE` (#396 a). Le 0 % est jugé comme tout taux (comportement des factures client,
     assumé : une société sans taux 0 à la date refuse un taux 0).
   Le réglage du taux (remplacement compris) vit **dans `check_draft_input_in_tx`** (création, `PUT`, **et**
   complétion qui passe par `create_draft_in_tx_with_policy`). **La validation ne remplace jamais un taux** (comme
   C-4a-8 de 85-4a) : `validate_in_tx` récrit `total_amount` (`supplier_invoices.rs:2333`), et un remplacement à ce
   moment changerait en silence le total que le brouillon affichait, et l'égalité au montant du QR d'une pièce
   complétée. Seul le **contrôle contre la liste datée** est rejoué à la validation (`validate_in_tx`, comme
   `validate_invoice`, `kesh-db/src/repositories/invoices.rs:2380`), sur les taux **enregistrés** des lignes que la troisième puce désigne (sans
   code, ou code qui rend `SansTaux`, relu par `taux_du_code`) : un brouillon enregistré avant cette version, ou dont la liste des taux a changé
   depuis, est refusé à sa validation (⚠️ à dire aux notes de version). Une ligne codée dont le taux enregistré
   diffère désormais du taux du code à la date (liste changée entre le brouillon et la validation) n'est ni remplacée
   ni refusée : l'écriture porte le taux enregistré et l'avertissement de groupe base × taux le signale ;
   l'utilisateur ré-enregistre le brouillon pour reprendre le taux du code (C-7a-12). Le test `vat_rate_at_date_e2e.rs:661` est réécrit pour
   rougir sur l'ancien comportement ; l'en-tête `:7` suit.
5. **AC-5** — **TVA facturée** : sur une ligne ordinaire, un écart `|vatAmount − tva_attendue| > tolerance_tva(1)` (un
   centime par ligne ; en TTC, l'attendue est `vat_from_gross(brut, taux)`) **avertit** (`VAT_AMOUNT_DEVIATION`, ligne
   nommée), ne refuse jamais (conception § 11, risque 9 : un écart volontaire reste possible). Cet avertissement de
   **ligne** est le seul que la facture fournisseur forme elle-même ; l'avertissement de **groupe** de
   `controler_lignes` (même code, nommant une ligne d'écriture) se rend tel quel à la validation, sans être fondu
   dans le premier. `vatAmount` **refusé** (`400 SUPPLIER_LINE_VAT_NOT_ALLOWED`, ligne nommée) sur une ligne
   d'acquisition (contradiction certaine : le code dit que rien n'est facturé) et sur une ligne de TVA seule (la
   ligne *est* la TVA) ; une `vatRate` ≠ 0 sur une ligne de TVA seule est refusée de même (`400 VALIDATION_ERROR`,
   ligne nommée). **`vatAmount` = 0 saisi est une TVA facturée nulle ; absent, la TVA retenue est l'attendue**
   (C-7a-19) : sur une ligne ordinaire codée à un taux non nul, un 0 saisi s'écrit comme tel (aucune déduction, net =
   brut en TTC) et l'écart avec l'attendue avertit (`VAT_AMOUNT_DEVIATION`) ; sur une ligne d'acquisition ou de TVA
   seule, un 0 est admis et sans effet (rien n'est facturé ; seul un montant > 0 est refusé ci-dessus).

**Canal des avertissements** (tous ceux de cette fiche : `VAT_RATE_FROM_CODE`, `VAT_RATE_MISSING_AT_DATE`,
`VAT_AMOUNT_DEVIATION` de ligne et de groupe, `VAT_DOCUMENT_NOT_CODED`) : le champ additif **`warnings`** de la réponse
de la facture fournisseur (nom partagé du fichier d'epic, forme `{ code, line?, details }` de 85-4a), sur `POST`,
`PUT`, complétion et validation ; ceux de la **validation** sont aussi portés par l'entrée d'audit
`supplier_invoice.validated` (`vatWarnings`, comme C-4a-12 de 85-4a ; `VAT_DOCUMENT_NOT_CODED` compris, comme
85-4a AC-9). Aucune action d'audit neuve. Les avertissements ne sont pas persistés sur la pièce (un `GET` ne les
rend pas).

### Validation

6. **AC-6** — Contrôles à la date de la pièce, **jugés à la validation** (le brouillon reste libre, hors existence du
   code dans la société, AC-1), par les contrôles de l'Epic 81 réutilisés, **comme 85-4a AC-7** : une **pré-passe**
   `controler_tva_in_tx` (`repositories/vat_lines.rs:176`) sur une `LigneACoder` « base » par ligne de la pièce
   (**rang = position** de la ligne de la pièce, débit, rôle et type du compte de charge), **avant** l'assembleur —
   pour que `details.line` d'un refus soit la **position de la ligne de la pièce**, que l'écran 85-7b sait montrer, et
   non l'indice d'une ligne d'écriture générée : code de la société (`VAT_CODE_NOT_FOUND`, sans fuite), actif, valide
   pour la méthode, impôt préalable seulement sur une date assujettie (`VAT_CODE_NOT_REGISTERED`), code de vente
   refusé sur une ligne de charge. L'écriture repasse ensuite par `create_in_tx` (mêmes contrôles, filet) ; un refus
   de cette seconde passe est un défaut structurel (`500`, `tracing::error!`), comme en 85-4a. **Ces contrôles de code
   valent en toute année** (C-4a-11 de 85-4a ; registre C-0-4 : « les codes imposables y sont refusés » à une date non
   assujettie) : un code posé doit être sain pour les Epics 86 et 87. **S'y ajoute**, avant la pré-passe, le
   **genre et la juridiction** : un code de genre
   `purchase` ou `acquisition` et de juridiction `CH` seulement ; un code de genre `sale`, `outside` ou `correction`,
   ou d'une autre juridiction, est refusé (`400 SUPPLIER_LINE_VAT_CODE_KIND`, `details { line, kind, jurisdiction }`) —
   une correction ou un code hors champ n'a pas de sens sur une pièce fournisseur (les corrections 410, 415, 420 se
   passent par écriture manuelle). `400 VAT_CODE_REQUIRED` en **année servie en documents codés** — le prédicat partagé
   **`kesh_core::accounting::vat_lines::service_documents_codes`** défini par 85-4a (AC-8, C-4a-20 ; rend
   `ServiceDocumentsCodes::{ NonAssujetti, Servi, NonServi(RaisonNonServi) }`), appelé ici sur le statut lu par
   `vat_settings::status_at_on` à la date de la pièce, et non recopié (C-7a-16) : `VAT_CODE_REQUIRED` si et seulement
   s'il rend `Servi` (le seul verdict qui l'exige : **un achat au taux net n'exige aucun code** — aucun impôt préalable
   à compter —, ce que 86-4a rend par sa variante `ServiAuTauxNet`, AC-17 de 86-4a ; **le site est un `match` exhaustif
   sur le verdict, sans bras `_`** — et non `est_servi()`, qui reste vrai pour `ServiAuTauxNet` (86-4a AC-2) et
   exigerait un code au taux net sans rougir —, pour que la variante neuve rougisse à la compilation et reçoive là son bras
   « aucune exigence », C-7a-21) — pour une ligne chiffrée sans code (registre C-0-8 ; `details.lines: [ { position,
   proposedVatCodeId, proposedSource } ]`, **la forme de 85-4a** — même code, même forme —, la proposition du moment,
   `null` s'il n'y en a pas, jamais appliquée par le serveur) ; un `vatRate` à 0 sans code est le cas ambigu (#394),
   traité de même. En **année non servie ou date non assujettie** (le même prédicat, AC-10) : **aucune exigence de code**
   (`VAT_CODE_REQUIRED` borné aux années servies), mais un code posé est jugé comme ci-dessus (genre, juridiction,
   pré-passe) ; l'écriture, elle, reste l'écriture actuelle sans attribut `vat`.
   **Ordre des refus de la validation** (à copier au Dev Agent Record, relu au code) : refus existants de forme et de
   configuration (`supplier_invoices.rs`, brouillon, projet, comptes désignés) → taux contre la liste datée (AC-4) →
   genre et juridiction de toutes les lignes codées (une ligne de TVA seule n'admet que la forme `Ordinaire`, AC-9), dans l'ordre des positions → pré-passe (rangs de
   `controler_lignes`, ligne par ligne puis groupe par groupe) → `VAT_CODE_REQUIRED` → refus de comptes de TVA
   (AC-17) et de taux d'acquisition (AC-8) à l'assemblage → exercice, numéro, écriture (`create_in_tx` : gels,
   `PERIOD_LOCKED`). Un refus annule la transaction : rien n'est persisté, aucun numéro n'est consommé.
7. **AC-7** — **Écriture codée** (`service_documents_codes` rend `Servi` : le prédicat de 85-4a, C-7a-16), par `create_in_tx` (gels et contrôles). Par
   ligne ordinaire : la charge au débit sur le compte de la ligne, **base nette** (`vat_role = 'base'`, code, groupe)
   — **jamais augmentée de la part non déductible** — ; par code, **un seul groupe** (`vat_group`, numéro du groupe
   du code dans l'écriture) et **une ligne `tax` au débit** du compte d'impôt préalable (`default_vat_recoverable_account_id`,
   juridiction du code) pour la somme des parts **déductibles** ; la **part non déductible** de chaque ligne
   (`scinder_tva(TVA de la ligne, deductible_pct)`) est une **ligne ordinaire, sans attribut `vat`**, au débit du compte
   de charge de **sa** ligne (C-4-18 de 81-4b, comme l'assistant : écrire la part non déductible dans la base ferait
   attendre au contrôle base × taux une TVA que la ligne `tax` ne porte pas — avertissement de groupe parasite — et
   fausserait la base) ; part déductible nulle : pas de ligne `tax`, ligne non déductible seule ; **une part nulle
   n'est jamais écrite** (ni ligne `tax` ni ligne non déductible à 0 : `chk_jel_debit_credit_exclusive`,
   `20260412000001_journal_entries.sql:46`, comme l'omission actuelle `supplier_invoices.rs:178`) — une ligne à TVA
   nulle (code à 0 %, ou `vatAmount` 0 saisi, AC-5) n'écrit que sa base ; créanciers au crédit
   (brut), **première ligne au crédit de l'écriture** (AC-16). La ligne `tax` et les lignes de base d'un code partagent
   le groupe ; un code = un groupe. La TVA d'une ligne est celle de l'AC-2 (facturée si fournie). Arrondis : par
   ligne, jamais regroupés par taux.
8. **AC-8** — **Impôt sur les acquisitions** (code de genre `acquisition`, plan point 8, art. 45 LTVA ; assujetti : pas
   de seuil). Par ligne : la charge au débit = **base** (montant facturé, sans TVA), `vat_role = 'base'`, code, groupe ;
   `due_i` = `line_vat_amount(base, taux du code à la date)` ; **par code**, deux lignes `tax` dans son groupe :
   **au crédit du compte de TVA due** (`default_vat_payable_account_id`, rôle `VatPayable`) pour Σ `due_i`, et **au
   débit de l'impôt préalable** pour Σ part déductible de `due_i` (`scinder_tva(due_i, deductible_pct)`) ; la part non
   déductible de chaque ligne est, comme à l'AC-7, une **ligne ordinaire** au débit de la charge de sa ligne
   (l'écriture reste équilibrée : débits = base + `due`, crédits = dette fournisseur + `due`). La dette envers le
   fournisseur reste le montant facturé (AC-2). Aucune `vat_base_amount` (le groupe porte sa base). Le formulaire
   compte 38x (dette) et 400/405 (déduction, par la famille du code) : test d'intégration avec `calculer_formulaire`.
   Taux du code lu par `taux_du_code` à la date de la pièce ; `SansCategorie` ou `SansTaux` → **`400
   VAT_ACQUISITION_RATE_MISSING`** (`details { line, vatCodeId, date }`, ligne nommée par sa position) : il n'y a pas
   de taux faux à nommer, `VAT_RATE_NOT_VALID_AT_DATE` aurait une liste de taux vide (C-7a-17). Le refus
   `GenreNonAutomatise` de `planifier_codage` ne s'applique pas ici (assembleur propre, AC-15). Les comptes désignés
   écrits suivent l'AC-17.
9. **AC-9** — **Ligne de TVA seule** (TVA d'importation facturée par le transporteur ou la douane, plan point 9). Forme
   **fixée par 85-2 (C-2-4) et confirmée au code** (`20260628000001_supplier_invoices.sql:96-99` : quantité, prix et
   total > 0, taux 0-100) : `quantity = 1`, `unit_price = line_total` = montant de la TVA (> 0), `vat_rate = 0`,
   `declaredBaseAmount` = valeur déclarée. **La ligne est de TVA seule si et seulement si `declaredBaseAmount` est
   présent** — aucune autre colonne ne la marque (85-2) : le serveur n'a donc **pas** de refus « sans base déclarée »
   (une telle ligne est une ligne ordinaire) ; ce garde est de l'écran (85-7b AC-9). Contrôles de l'écriture : code
   de **forme `Ordinaire`** (la fonction de forme admise de l'AC-3 et de l'AC-6 ; un code d'acquisition, ou un autre
   genre, est refusé par `SUPPLIER_LINE_VAT_CODE_KIND` au rang des genres de l'AC-6, avant tout refus de l'AC-8),
   `quantity = 1` et
   `unit_price = line_total` exigés (`400 VALIDATION_ERROR`, ligne nommée), pas de `vatAmount` (AC-5). Écriture : une
   ligne `tax` **au débit** de l'impôt préalable (part déductible), `vat_base_amount = declaredBaseAmount`, **sans
   ligne de base** (contrôle de l'Epic 81 « ligne `tax` sans base sauf `vat_base_amount` » respecté), dans le groupe
   de son code ; part non déductible = ligne ordinaire au débit du compte de charge de la ligne ; créanciers au crédit
   (= `line_total`). ⚠️ Le compte de charge de la ligne reste **obligatoire** (colonne `NOT NULL`, type charge,
   imputable) alors qu'il ne reçoit que la part non déductible : le manuel le dit (compte de frais de douane ou de
   transport). La déduction repose sur la **décision de taxation** au nom de la société (art. 28 al. 1 let. c LTVA) :
   Kesh ne la porte pas ; le manuel le dit, et la référence se saisit dans la description de la ligne (Q-7a-2).
10. **AC-10** — **Années non servies** (C-0-4) : `service_documents_codes` (85-4a AC-8, C-7a-16) rend
    `NonServi(raison)` — aujourd'hui TDFN, taux forfaitaire, contre-prestations reçues ; **aucune comparaison de
    méthode ni de mode n'est écrite dans cette story** (ni `VatMethod::NetTaxRate`, `VatMethod::FlatRate`, ni
    `VatConsideration::Agreed` ou `VatConsideration::Received`) : le prédicat rend la raison (`raison.code()` donne
    `details.reason`), et c'est lui que l'Epic 86 branche sur `VatMethod::impot_au_decompte` et l'Epic 87 (87-1a) étend au
    reçu, en un seul endroit. **Interface que 86-4a reprend** (lue à sa fiche, AC-2, C-4a-1, C-4a-7) : 86-4a ajoute au
    verdict la variante `ServiAuTauxNet` (TDFN ou taux forfaitaire en convenu), range TDFN et taux forfaitaire **en reçu**
    sous `NonServi(Received { au_taux_net })` (même `code()` : `"received"`) et retire `NetTaxRate` et `FlatRate` de
    `RaisonNonServi` ; cette story s'y prête ainsi : **(i)** chaque site écrit un `match` exhaustif sur le verdict, sans
    bras `_` (`VAT_CODE_REQUIRED`, AC-6 ; forme d'écriture, AC-15 ; avertissement, ci-dessous) ; **(ii)** la raison n'est
    **jamais ouverte** : elle ne se motifie pas (`NonServi(RaisonNonServi::…)`), elle se lit par `raison.code()` et se
    transmet telle quelle à l'assembleur, de sorte que sa forme (variante à champ, valeurs retirées) change sans toucher
    ce code ; **(iii)** l'écriture « actuelle » de cette branche est celle que 86-4a remplace pour `ServiAuTauxNet`
    (charge au brut, sans impôt préalable ; AC-16 à AC-18 de 86-4a, ci-dessous) : l'assembleur la tient comme **une
    forme parmi d'autres** (AC-15), non comme un défaut du verdict. Après 86-4a, `details.reason` d'un achat ne vaut plus
    que `received` (et la priorité « méthode avant reçu », écrite ici d'après 85-4a, devient sans objet : le reçu l'est
    quelle que soit la méthode) → **l'écriture actuelle, inchangée** (lue au Contexte : impôt préalable agrégé sans code pour toute TVA > 0, créanciers au brut ;
    un `vatAmount` saisi y est la TVA de la ligne, les totaux de l'AC-2 valent) et l'avertissement
    `VAT_DOCUMENT_NOT_CODED` (`details: { reason: "net_tax_rate" | "flat_rate" | "received" }`, comme 85-4a **AC-9** ;
    la raison est celle du prédicat, et la **méthode prime** sur le reçu quand les deux se cumulent, priorité écrite
    par 85-4a AC-9 ; la raison `received` est retirée par 87-1a, qui range alors l'année en reçu en méthode effective
    parmi les années servies, `VAT_CODE_REQUIRED` compris) ; date non assujettie → écriture actuelle sans
    avertissement (`NonAssujetti`). Les codes saisis restent sur les lignes (Epics 86 et
    87). **Une ligne d'acquisition ou de TVA seule dans ces années** est écrite comme une ligne ordinaire (charge au
    montant facturé, rien d'autre : pas de TVA due ni de déduction) et l'avertissement le dit — l'impôt sur les
    acquisitions dû en TDFN reste à servir par l'Epic 86. **Forme** : le même avertissement `VAT_DOCUMENT_NOT_CODED`,
    une fois par pièce, avec la clé additive `details.uncountedLines: [ { position, form: "acquisition" | "vat_only" } ]`
    (positions des lignes de la pièce, présente seulement s'il y en a ; `reason` inchangée) — aucun code neuf, la forme
    de 85-4a reste lisible telle quelle. ⚠️ **Ce qui change sous l'Epic 86** (86-4a AC-16 à AC-18,
    lu à sa fiche) : en TDFN et en taux forfaitaire, la facture fournisseur écrit la charge au **brut**, sans
    impôt préalable, un code posé en rôle `base`, la TVA seule en charge ; le test « octet pour octet » de ces deux
    années est alors **réécrit par l'Epic 86**, non par cette story (qui garde l'écriture actuelle, fausse en TDFN,
    constat du Contexte) — l'assembleur (AC-15) leur laisse la place sans cinquième générateur. L'année se lit par `vat_settings::status_at_on` (méthode,
    `consideration`).
11. **AC-11** — Gel, **sur chaque geste qui écrit ou supprime l'écriture d'achat** : la validation passe par
    `journal_entries::create_in_tx` → `409 VAT_PERIOD_FILED` pour une ligne codée d'une période déposée ; la
    **dévalidation** (`unvalidate_in_tx` → `delete_in_tx`, étape 3-ter-tva, `journal_entries.rs:3312` : jugée même
    avec `enforce_ownership = false`) → `409 VAT_RETURN_FROZEN` ; l'**annulation** (`cancel_in_tx` → `reverse_owned_in_tx`,
    `supplier_invoices.rs:3226`, contre-passation à la date de l'origine, qui recopie les attributs `vat` —
    `reverse_in_tx_inner`, `journal_entries.rs:4752` — sans contrôle de fond mais sous le gel, par
    `create_in_tx_inner`) → le refus du gel. Un test par geste ; aucun chemin d'écriture neuf n'est ajouté.
12. **AC-12** — Règlement, lot de paiement, règlement groupé, lettrage : ils lisent **la valeur écrite**
    (`total_amount` à la validation ; ligne créancier de l'écriture d'achat par `purchase_payable_line`), non la
    fonction des totaux ; le total écrit est le **brut** de l'AC-2. Aucune régression (tests existants verts, attentes
    inchangées pour `pricesIncludeVat = false` sans `vatAmount` ni code). Pour une pièce à acquisition, voir AC-16.

### Fournisseur, contrat, manuel

13. **AC-13** — Le numéro TVA du fournisseur est le `vatNumber` du contact (85-4a) ; `GET /supplier-invoices/{id}`
    rend `supplierVatNumber` — et toute réponse mise en forme comme lui (`POST`, `PUT`, complétion, validation,
    dévalidation) — (lu au contact **à la lecture**, absent s'il n'en a pas — piste d'audit, plan point 10) ;
    rien n'est figé sur la pièce. Aucun avertissement sur l'absence du numéro (Q-7a-3).
14. **AC-14** — `docs/api-external.md` (factures fournisseur, complétion) : champs, refus, avertissements, ⚠️ taux
    contrôlé à la date (400 neuf, y compris à la validation d'un brouillon antérieur), `lineTotal` = montant saisi
    (net ou brut selon `pricesIncludeVat`), écriture codée. **Manuel FR** : *chapitre TVA* (le droit et l'écriture :
    impôt préalable, part non déductible, acquisitions, TVA d'importation et décision de taxation) — **cette story
    seule** ; l'usage de l'écran et ses captures sont à 85-7b (pas de double rédaction). i18n quatre locales des refus
    et avertissements neufs ; `sitesTotal` non touché (aucun écran). **Écriture des taux** (règle du fichier d'epic,
    2026-12-10) : tout message de cette fiche qui nomme un taux (`VAT_RATE_FROM_CODE`, `VAT_RATE_MISSING_AT_DATE`,
    `VAT_AMOUNT_DEVIATION`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, les refus de taux neufs de cette fiche) l'écrit comme l'écran
    (alignement sur la release des Epics 81 à 83) : **`8,1 %`** en français, **`8.1 %`** en allemand (espace ordinaire),
    **`8.1%`** en italien et en anglais, par **la
    fonction de formatage d'un taux par locale que pose 85-4a** (AC-6, C-4a-23) :
    `kesh_core::accounting::vat_lines::format_vat_rate(rate: &Decimal, langue: LangueTaux) -> String` (emplacement
    déplacé par la P7 de 85-4a, Q-4a-p7-1), réemployée ici (relue à
    l'étape 0) ; cette story n'en définit aucune autre (C-7a-18). Les `details` de la forme de 85-4a
    (`VAT_RATE_FROM_CODE` : `sent`, `applied` ; `VAT_CODE_PROPOSAL_NOT_APPLIED` : `sent`, `codeRate`) portent les taux
    **en nombres décimaux, jamais en texte**, comme 85-4a (même code, même forme) ; seul le contrat existant de
    `VAT_RATE_NOT_VALID_AT_DATE` (`details.rates`, chaînes de `taux_affiche`, `kesh-db errors.rs:35`) reste tel quel,
    **message compris** (taux écrits par `taux_affiche`, `{ $rates } %`, réponse partagée avec la facture client,
    `kesh-api errors.rs:3355` de la release) : cette fiche ne le réécrit pas (85-4b AC-18).
    Test par locale, et test de forme des `details` (nombres).
15. **AC-15** — **Assembleur pur et vecteurs.** `kesh-core` (`purchase.rs`) porte : `purchase_invoice_totals` (AC-2) et
    `assembler_ecriture_achat(entree) -> Result<Assemblage, RefusAchat>` — lignes d'écriture codées (AC-7 à AC-9)
    **et** l'écriture actuelle des années non servies (AC-10, prise sur le net et la TVA de l'AC-2 : en TTC, le débit de
    charge est le net, non le brut) ; il **absorbe** `generate_purchase_journal_lines` (`supplier_invoices.rs:147`) :
    un seul écrivain de l'écriture d'achat, qui rend aussi les comptes de réglage écrits (pour `check_written`) ; à
    partir des lignes (forme, net, TVA, code lu, taux du code), du statut TVA et des comptes (`CompteTva`,
    `MotifCompteTva` : compte de TVA absent ou sans le rôle → refus nommé AC-17). La forme de l'écriture est une
    **entrée de l'assembleur** (`Codee` pour `Servi`, `Actuelle(raison)` pour `NonServi(raison)`, `Actuelle` sans
    avertissement pour `NonAssujetti`), déduite de `service_documents_codes` (85-4a AC-8) par un `match` exhaustif sans bras `_` (AC-10) : une troisième forme (`AuTauxNet`, que 86-4a branche sur `ServiAuTauxNet` ; différée, 87-1a) s'y ajoute sans cinquième générateur, et l'assembleur reçoit la raison sans l'ouvrir (AC-10).
    **Aucune lecture, aucune I/O.**
    `kesh-db` n'a que les lectures et l'appel (DRY : la seule définition du partage déductible / non déductible, de
    la dette et de la déduction d'une acquisition). **Table de vecteurs** `crates/kesh-core/tests/fixtures/achat-vecteurs.json`
    (HT et TTC, avec et sans `vatAmount`, `vatAmount` 0 saisi, code à 50 %, acquisition, TVA seule, ligne à TVA nulle),
    lue par les tests Rust **et** par le miroir Vitest de 85-7b (qui la consomme sans la réécrire). **Schéma** : par
    vecteur, `pricesIncludeVat`, `lines[]` en entrée (`form` : `ordinary` | `acquisition` | `vat_only`, `lineTotal`,
    `vatRate`, `vatAmount` facultatif, `codeRate` et `deductiblePct` du code) et, attendus par ligne, `net`, `vat`,
    `gross`, **`deductibleVat`, `nonDeductibleVat`, `acquisitionTax`** (les noms de la réponse de l'AC-16), plus les Σ
    `net`, `vat`, `gross` ; les parts se vérifient en Rust par l'assembleur (la même valeur que la réponse), au moins
    dix vecteurs, chaque forme et les deux conventions présentes.
16. **AC-16** — **La dette se lit sur une ligne qui n'est plus forcément la seule au crédit.** `purchase_payable_line`
    (`supplier_invoices.rs:2432`) rend « la première ligne au crédit » de l'écriture d'achat (`ORDER BY jel.id LIMIT
    1`) ; avec une acquisition, la ligne `tax` de TVA due est aussi au crédit. Deux gestes : (a) l'assembleur écrit
    le **créancier en première ligne au crédit** ; (b) le lecteur est **durci** : `AND jel.vat_code_id IS NULL` (la
    ligne de dette n'a jamais d'attribut `vat`) — qui sert `pay_in_tx_as` (`:2549`), la création d'un lot
    (`payment_batches.rs:664`), le règlement groupé (`grouped_settlements.rs:2624`) et le lettrage (`letterings.rs:2092`,
    dont l'ancre `:2111-2114` se lit sur le compte de la dette). Test : règlement, lot, règlement groupé et lettrage d'une
    pièce à acquisition (le compte et le montant réglés sont ceux du créancier).
    **Autres consommateurs de `line_total` et de la fonction des totaux** (inventaire clos à `grep -rn
    "purchase_invoice_totals\|line_total" crates/`) : `draft_total` (`:827`), `generate_purchase_journal_lines`
    (`:161`), le contrôle `AMOUNT_MISMATCH` de la complétion **et du `PUT` d'un brouillon né de la complétion**
    (`imported_supplier_invoices.rs:356-374`, dans `new_from_document`, fonction **pure** appelée avant toute lecture :
    elle ne connaît ni le genre du code — une acquisition est à TVA 0 —, ni le taux du code qui remplace `vatRate`,
    ni le défaut de `pricesIncludeVat` lu à l'année). Le contrôle **sort de `new_from_document`** et se fait **après**
    la résolution des lignes (code lu, taux réglé, forme, convention) dans la transaction, **avant** l'`INSERT` ou
    l'`UPDATE`, sur le Σ **brut** de l'AC-2 — la même valeur que `draft_total` écrit — comparé au montant du QR, à
    l'égalité exacte (l'invariant actuel « `total_amount` = montant du QR = `expected_payment_amount` par
    construction » tient) ; l'ordre des refus devise → IBAN → conversion → forme reste, `AMOUNT_MISMATCH` venant
    après les refus de code de l'AC-1 et du taux de l'AC-4 (C-7a-13) ; test : complétion d'une pièce à QR dont une
    ligne d'acquisition est envoyée avec `vatRate` 8,1 (total = montant facturé, admis), et d'une pièce en TTC sans
    `pricesIncludeVat` dans le corps, année en TTC ; la réponse JSON de la facture (`SupplierInvoiceLineResponse`) qui rend, en plus
    de `lineTotal`, `lineNet`, `lineVat`, `lineGross`, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` par ligne
    (par l'assembleur), l'outil MCP des factures fournisseur (`mcp/outils/factures_fournisseur.rs:255`, total par
    ligne : il rend le **net**), l'export CSV `serialize_supplier_invoice_lines_csv` (`lineTotal` brut : colonnes de
    85-2) et le snapshot d'audit (85-2).
17. **AC-17** — **Comptes désignés écrits.** La garde à l'usage de 15-5d (`DesignatedRole::PURCHASE` =
    `[Payable, VatRecoverable]`, `company_invoice_settings.rs:1004`, verrou partagé puis `check_written`) couvre aussi
    le compte de **TVA due** quand une acquisition l'écrit : un rôle `PURCHASE_ACQUISITION` (ou l'ajout conditionnel du
    rôle `VatPayable`) fait entrer son compte dans `lock_designated_accounts_in_tx` et dans `check_written` (type
    attendu : `VAT_SETTING_ACCOUNT_TYPES.payable`). Un compte de TVA **absent** → `400 CONFIGURATION_REQUIRED` existant
    (`DbError::ConfigurationRequired`, comme aujourd'hui `supplier_invoices.rs:180` ; le champ manquant est nommé au
    journal, `errors.rs:8821`, la réponse ne porte pas de `details`) ;
    **présent sans le rôle de compte attendu** (`VatRecoverable` à l'achat, `VatPayable` à l'acquisition : sans lui le
    rang 6 de `controler_lignes` refuserait `TaxLineNotOnVatAccount`) → **`400 SUPPLIER_VAT_ACCOUNT_INVALID`**,
    `details { role: "VatRecoverable" | "VatPayable", setting: "vatRecoverable" | "vatPayable", reason: "wrong_role" }`
    — `role` en valeur d'API d'`AccountRole` (`entities/account.rs:90`, la valeur que rend déjà
    `ACCOUNT_ROLE_ALREADY_ASSIGNED`), `setting` en code stable de `DESIGNATED_ACCOUNT_COLUMNS`
    (`company_invoice_settings.rs:88`, celui de `DESIGNATED_ACCOUNT_WRONG_TYPE`) : aucun troisième vocabulaire
    (C-7a-20) ; le motif `MauvaisRole` de `MotifCompteTva` ; `NonConfigure` reste rendu par `CONFIGURATION_REQUIRED`,
    si bien que `not_configured` n'est jamais rendu par ce refus —, **avant** l'écriture.

### Tests prescrits (AC-18)

- Taux sans code hors liste à la date : brouillon, `PUT`, création validée, complétion, **validation d'un brouillon
  enregistré avant** → 400 (et le test `:661` réécrit) ; code sans taux à la date ; 0 %.
- HT et TTC, avec et sans `vatAmount` : totaux, écriture, écart averti à 2 centimes, admis ; TTC avec TVA ≥ brut refusé.
- `vatAmount` 0 saisi sur un code à 8,1 % (et à 50 %) : aucune ligne `tax` ni ligne non déductible à 0, base seule,
  `VAT_AMOUNT_DEVIATION` de ligne ; absent : TVA attendue retenue ; 0 admis sur acquisition et TVA seule (C-7a-19).
- Part non déductible (code à 50 %) : scission, ligne ordinaire sur le compte de charge de sa ligne, **base inchangée**,
  aucun `VAT_AMOUNT_DEVIATION` de groupe ; part déductible nulle.
- Acquisition : trois lignes de groupe (base, `tax` crédit TVA due, `tax` débit préalable), créancier = montant
  facturé, `vatAmount` refusé, famille 400 et famille 405, code à 50 % ; formulaire 38x et 400/405
  (`calculer_formulaire`) ; règlement, lot, groupé, lettrage (AC-16).
- TVA d'importation : ligne `tax` à base déclarée sans ligne de base, formulaire 400, `unit_price ≠ line_total`
  refusé, `vatAmount` refusé, code d'acquisition refusé.
- Genre et juridiction : code de vente, hors champ, correction, étranger refusés.
- Années non servies (TDFN, forfait, reçu, non assujetti) : écriture actuelle inchangée (octet pour octet avec un
  instantané de l'écriture d'avant), avertissement ; acquisition en TDFN écrite en ligne ordinaire, nommée dans
  `details.uncountedLines` (absent quand la pièce n'en a pas).
- `VAT_CODE_REQUIRED` : année effective convenue ; non exigé en reçu, TDFN, non assujetti (le non-exigé au taux net convenu
  est testé par 86-4a, qui crée `ServiAuTauxNet` ; ici, le `match` du verdict est exhaustif sans bras `_`, relu à la revue
  et rougi par le compilateur à l'ajout de la variante) ;
  `details.lines[].proposedVatCodeId` et `proposedSource` (forme de 85-4a).
- Code d'une autre société au brouillon (`POST`, `PUT`, complétion) → `VAT_CODE_NOT_FOUND`, rien d'écrit, aucun taux
  rendu ; refus de code d'une validation : `details.line` = position de la ligne de la pièce (pièce à trois lignes,
  la deuxième fautive) ; code d'impôt préalable à une date non assujettie et code invalide pour la méthode en TDFN
  refusés (pré-passe en toute année).
- Validation après un changement de la liste des taux : aucun taux remplacé, `total_amount` égal au total du
  brouillon ; avertissements dans `warnings` et dans `vatWarnings` de l'audit.
- Proposition (C-4a-17, C-4a-19) : code proposé incompatible avec le `vatRate` envoyé non posé, ligne sans code,
  `VAT_CODE_PROPOSAL_NOT_APPLIED`, total inchangé ; proposition compatible (ou `SansTaux`) posée ; code **saisi**
  contraire : taux remplacé (`VAT_RATE_FROM_CODE`) ; défaut d'un compte de charge de genre `acquisition`, `sale`,
  `correction` ou étranger sauté (équivalence ensuite, sinon rien), le même code d'acquisition **saisi** admis par
  l'AC-6 (une seule fonction de forme admise, deux usages) ; route `context=purchase_document` égale à
  l'enregistrement ; ligne de TVA seule jamais proposée ; `taux_du_code` : trois résultats.
- Prédicat : garde de source — aucune comparaison de méthode ou de mode (`VatMethod::NetTaxRate`,
  `VatMethod::FlatRate`, `VatConsideration::Agreed`, `VatConsideration::Received` ; les variantes de
  `RaisonNonServi` ne sont pas visées) dans `supplier_invoices.rs`, `imported_supplier_invoices.rs` ni `purchase.rs`
  — aucun site n'en porte aujourd'hui (grep du 2026-12-10) — ; `service_documents_codes` appelé ; raison
  `VAT_DOCUMENT_NOT_CODED` rendue par lui, méthode avant reçu (cas réécrit par l'Epic 86 : après 86-4a, la raison
  d'une année TDFN ou au taux forfaitaire en reçu est `received`, AC-10) ; acquisition sans taux : `VAT_ACQUISITION_RATE_MISSING`.
- Taux écrit `8,1 %` (fr), `8.1 %` (de), `8.1%` (it, en) dans les avertissements et refus neufs, par la
  fonction de 85-4a (table de cas commune) ; `details.sent`, `applied`, `codeRate` en nombres.
- Gel : validation, dévalidation, annulation sur période déposée.
- Compte de TVA absent (`CONFIGURATION_REQUIRED`) / sans rôle (`SUPPLIER_VAT_ACCOUNT_INVALID`, `details.role`,
  `setting`, `reason`) ; verrou des comptes désignés (acquisition).
- Multi-société : code d'une autre société refusé (`VAT_CODE_NOT_FOUND`, sans fuite).
- Vecteurs communs lus par Rust (et par Vitest en 85-7b).
- **Mutations** : (M1) recalculer la TVA au lieu de garder `vatAmount` ; (M2) refuser l'écart au lieu d'avertir ;
  (M3) ne pas contrôler le taux à la complétion **ni à la validation** ; (M3b) remplacer le taux à la validation (le
  total change) ; (M3c) laisser `AMOUNT_MISMATCH` dans `new_from_document` (la complétion d'une acquisition rougit) ; (M4) écrire l'acquisition en une seule ligne ;
  (M5) retirer `vat_code_id IS NULL` de `purchase_payable_line` (le règlement d'une acquisition rougit) ; (M6) ajouter
  la part non déductible à la base (avertissement de groupe parasite) ; (M7) laisser le taux du code sur une ligne
  d'acquisition (le créancier gagne la TVA) ; (M8) proposer à la validation (une ligne sans code passe) ; (M9) poser une proposition incompatible avec le taux
  envoyé (le total change) ; (M10) recopier la condition « année servie » au lieu d'appeler le prédicat (la garde
  de source rougit).

## Tâches

- [x] T1 — Tests d'abord (dont les vecteurs).
- [x] T2 — Fonction pure des totaux (HT, TTC, TVA facturée, formes de ligne), `purchase_lines_form` étendu, champs de
      requête et de réponse.
- [x] T3 — Proposition (à l'enregistrement, compatible avec le taux envoyé, filtre de genre d'achat, route
      `purchase_document`), taux (AC-4, `taux_du_code`, trois sites), genre et juridiction, `VAT_CODE_REQUIRED` par le
      prédicat `service_documents_codes` de 85-4a.
- [x] T4 — Assembleur pur (AC-15), écriture codée (AC-7), années non servies (AC-10), gel (AC-11), comptes désignés
      (AC-17).
- [x] T4b — **Couture de découpage** : acquisitions (AC-8) et ligne de TVA seule (AC-9), avec leurs tests, `purchase_payable_line`
      (AC-16) : un bloc qui peut partir seul si la revue de code l'exige.
- [x] T5 — Complétion des pièces importées, consommateurs (AC-16), `docs/api-external.md`, manuel (chapitre TVA), i18n.

## Dépendances

- **85-2** (colonnes, `prices_include_vat`, forme de la ligne de TVA seule), **85-4a** (`vatNumber` du contact ;
  avertissements `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, refus `VAT_CODE_REQUIRED`, avertissement
  `VAT_DOCUMENT_NOT_CODED` : mêmes codes ; `taux_du_code` ; **prédicat `service_documents_codes`** (AC-8, C-4a-20) ;
  **fonction `kesh_core::accounting::vat_lines::format_vat_rate`** (AC-6, C-4a-23) ; énumération `GenreDeDocument` (champ `genre_de_document`) de la règle de
  proposition et valeur de `context` de la route : cette story y ajoute l'achat),
  **85-3** (ordre : `invoice_total_ttc`, retiré de `purchase.rs` ici). Epic 81 (contrôles, scission), Epic 82
  (règles de l'assistant), Epic 83 (chiffres 38x, 400, 405), Epic 84 (gel).
- Attendu par **85-7b** (champs, refus, avertissements, vecteurs `achat-vecteurs.json`, réponse par ligne de l'AC-16).

## Inventaire des chemins qui créent ou valident une facture fournisseur

Clos à la validation P1 (`grep -rn "create_validated\|create_draft\|update_draft\|validate_in_tx\|supplier_invoices::validate"
crates/`, hors tests) : `POST /supplier-invoices` (`create_supplier_invoice`), `PUT` (`update_supplier_invoice`),
`POST …/validate` (`validate_supplier_invoice`), la complétion `POST /imported-supplier-invoices/{id}/complete`
(`create_draft_in_tx_with_policy`), et `create_validated` (seeds, tests : `kesh-seed`, pas de route). **Les Epics 38 à 40
et la réconciliation ne créent aucune facture fournisseur** (ils règlent seulement : `accept_one_supplier_invoice`) ;
l'import de fichiers (`inbox_import.rs`) ne crée que la pièce à compléter. À rejouer au développement : si un chemin
neuf est apparu entre-temps, il passe par la même forme et la même écriture, ou s'écrit comme angle mort avec issue.
Les seeds et fixtures qui créent des factures fournisseur datées d'une année assujettie en méthode effective sans code
(`VAT_CODE_REQUIRED`) ou à un taux absent de la liste (`VAT_RATE_NOT_VALID_AT_DATE`) se corrigent au développement.
**E2E existants qui créent et valident une facture fournisseur** (relevés à la validation P2, `grep -ln
"supplier-invoices" frontend/tests/e2e/*.ts | xargs grep -ln validate`) : `annulations-datees-origine`,
`supplier-invoice-draft-cycle`, `montants-ambigus`, `supplier-invoices`, `payment-batches`,
`supplier-invoice-duplicate`, `supplier-internal-number`, `supplier-invoice-unknown-outcome`, `v0174-correctifs`,
`supplier-documents` ; s'y ajoutent `inbox-import`, `supplier-invoice-scan` et `reconciliation-supplier` (complétion,
règlement). Ils restent verts sans changement tant que la société de la base E2E n'est pas assujettie à leur date et
que leurs taux sont dans la liste datée (le seed CI pose 8,1 % pour 2024 et après) ; un spec de TVA qui laisserait une
inscription derrière lui les ferait rougir en `VAT_CODE_REQUIRED` — `vat-settings.spec.ts` nettoie la sienne. À
rejouer au développement (E2E complet au dernier commit de code).

## Dev Notes

- Modules : `kesh-core` (`purchase.rs`, assembleur et totaux), `kesh-db` (`supplier_invoices.rs`,
  `company_invoice_settings.rs` pour le rôle désigné), `kesh-api` (routes `supplier_invoices` et
  `imported_supplier_invoices`, `errors.rs`, MCP), `kesh-i18n`, `docs/`. Cinq modules.
- Aucun nom de code du jeu suisse en dur : genre (`purchase`, `acquisition`), chiffre, catégorie, juridiction,
  famille par `chiffre_de_deduction`.

### Dérogation à la règle de splitting

Cinq modules autour d'une seule pièce ; l'écran est déjà séparé (85-7b) ; l'epic est à sa borne de dix stories.
Jugement de la validation P1 : **la dérogation tient**, parce que tout le code d'écriture passe par **un** assembleur et
**une** fonction des totaux et que les acquisitions et la TVA seule n'en sont que deux formes de ligne (AC-2). Mais la
story est la plus chargée de l'epic : la **couture** est écrite (tâche T4b : AC-8, AC-9, AC-16 et leurs tests M4, M5,
M7), pour qu'une revue de code qui ne converge pas (signal de la règle de splitting : sévérité égale ou supérieure
d'une passe à l'autre) sorte ce bloc sans refaire la fiche. Signal à l'orchestrateur, sans découpage d'office.

## Choix autonomes et questions produit

- **C-7a-1** — `pricesIncludeVat` par pièce, recopié de l'année à la création (conception § 1.6) ; aucune convention
  par ligne pour les fournisseurs (pas d'article).
- **C-7a-2** — `vatAmount` facultatif : à défaut, la TVA attendue ; avec, gardée telle quelle et l'écart averti.
- **C-7a-3** — Ligne de TVA seule à base déclarée (85-2, C-2-4), reconnue par la **seule présence** de
  `declaredBaseAmount` ; pas de refus serveur « sans base » (inatteignable sans marqueur) — le garde est à l'écran.
  Alternative écartée : un champ de requête `vatOnly` non persisté (un nom de plus hors du contrat de l'epic, perdu
  au `PUT`). Réversible : une colonne de plus par migration.
- **C-7a-4** — Acquisitions : deux lignes `tax` dans le même groupe (dette au crédit du compte de TVA due, déduction
  au débit de l'impôt préalable), compte d'impôt préalable et compte de TVA due des réglages ; base = la charge.
- **C-7a-5** — Le taux porté par la ligne (`vat_rate`) est la TVA **facturée par le fournisseur** : 0 pour une
  acquisition et une TVA seule (le taux du code sert à l'impôt sur les acquisitions, lu à l'écriture). Motif : la
  fonction des totaux et la dette n'ont pas à connaître le genre du code ; alternative écartée : stocker le taux du
  code et corriger les totaux par genre (le créancier gagnerait la TVA à la première omission).
- **C-7a-6** — Part non déductible : ligne ordinaire au débit du compte de charge **de sa ligne** (C-4-18), jamais
  dans la base ; partage **par ligne** (`scinder_tva` de la TVA de chaque ligne), ligne `tax` **par code** pour la
  somme des parts déductibles. Alternative écartée : une ligne ordinaire par code (perd le compte de chaque ligne).
- **C-7a-7** — Arrondi : par ligne, jamais par taux (la TVA est facturée et saisie ; C-3-5 de 85-3). La dette d'une
  acquisition : Σ de `line_vat_amount` par ligne.
- **C-7a-8** — La validation **ne propose pas** : elle refuse (`VAT_CODE_REQUIRED`) en nommant le code que la
  proposition donnerait. Motif : appliquer à la validation un code que l'utilisateur n'a jamais vu serait décider à sa
  place. Réversible (une ligne de plus à la validation).
- **C-7a-9** — `lineTotal` garde sa valeur écrite (net ou brut selon la pièce) ; la réponse ajoute `lineNet`,
  `lineVat`, `lineGross`… (AC-16) ; le MCP rend le net. Alternative écartée : changer le sens de `lineTotal`
  (rupture silencieuse pour les clients de l'API).
- **C-7a-10** — Genre et juridiction du code d'une ligne fournisseur : `purchase` et `acquisition`, `CH` seulement,
  `400 SUPPLIER_LINE_VAT_CODE_KIND`. Un code `correction` ou `outside` n'a pas de sens sur une pièce fournisseur.
- **C-7a-11** — Rôle de réglage de la TVA due pour les acquisitions : ajouté à la garde à l'usage (AC-17), non lu
  hors garde.
- **C-7a-12** — La validation ne remplace jamais un taux (alignée sur C-4a-8 de 85-4a) ; elle rejoue seulement le
  contrôle contre la liste datée des taux enregistrés. Motif : le total validé est celui du brouillon et du QR.
  Alternative écartée : refuser une ligne codée dont le taux enregistré n'est plus celui du code (bloquerait une
  pièce juste, la TVA étant facturée). Réversible.
- **C-7a-13** — `AMOUNT_MISMATCH` se juge après la résolution des lignes (code, taux, forme, convention), dans la
  transaction, et non plus dans `new_from_document`. Motif : le Σ brut de l'AC-2 dépend de lectures. Ordre : les
  refus de code et de taux précèdent l'écart au QR (une ligne au code invalide se nomme, au lieu d'un écart qu'elle
  rendrait inexplicable — même motif que la passe de forme avant l'écart, v017-3b). Réversible.
- **C-7a-14** — Contrôles de code en pré-passe par position et en toute année, refus `VAT_CODE_REQUIRED` à la forme de
  85-4a, avertissements dans `warnings` et `vatWarnings` : alignement sur 85-4a (C-4a-11, C-4a-12) — une facture
  client et une facture fournisseur parlent le même contrat.
- **C-7a-15** — Une proposition de code n'est posée sur une ligne fournisseur que si elle est compatible avec le taux
  envoyé (C-4a-17), le filtre de genre de la proposition s'étend à l'achat (C-4a-19, `GenreDeDocument::Achat`,
  `context=purchase_document`), et une ligne de TVA seule n'est jamais proposée. Motif : la TVA facturée est un fait de
  la pièce, qu'une proposition ne remplace pas ; un défaut de compte de charge ne doit pas poser un code que la
  validation refuserait. Alternative écartée : poser la proposition et remplacer le taux (le total d'une pièce
  changerait en silence). Réversible : une condition.
- **C-7a-16** — La condition « année servie en documents codés » est **le prédicat `service_documents_codes` de 85-4a**
  (AC-8, C-4a-20), appelé aux trois
  sites de cette story (`VAT_CODE_REQUIRED`, écriture codée, branche non servie) ; une garde de source en interdit la
  copie. Motif : l'Epic 86 y branche `VatMethod::impot_au_decompte`, l'Epic 87 y retire la raison `received`
  (87-1a, C-1a-16), chacun en un seul endroit. Réversible.
- **C-7a-17** — Une acquisition dont le code n'a pas de taux à la date est refusée par `400
  VAT_ACQUISITION_RATE_MISSING`, et non par `VAT_RATE_NOT_VALID_AT_DATE` (il n'y a aucun taux saisi à nommer ni liste à
  citer). Réversible : un code d'erreur.
- **C-7a-18** — Écriture des taux (`8,1 %` en français, `8.1 %` en allemand, `8.1%` en italien et en anglais) : la fonction `kesh_core::accounting::vat_lines::format_vat_rate` de 85-4a (C-4a-23), réemployée, aucune
  autre ; les `details` de l'API portent les taux en nombres, comme 85-4a. Décision du mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83, appliquée ici aux seuls messages de la fiche.
- **C-7a-19** *(validation P7)* — `vatAmount` = 0 saisi est une TVA facturée nulle, absent vaut l'attendue. Motif :
  la déduction est l'impôt facturé (art. 28 LTVA) ; lire un 0 comme absent retiendrait en silence une TVA que la
  pièce ne porte pas (déduction fausse et muette), alors qu'un 0 retenu est signalé par `VAT_AMOUNT_DEVIATION`.
  Alternative écartée : 0 vaut absent (choix antérieur, que 85-7b AC-6, AC-10 et Q-7b-2 reprennent : aligné depuis
  par la fiche de 85-7b, AC-6, AC-10 et Q-7b-2). Réversible : une condition.
- **C-7a-20** *(validation P7)* — Avertissement des lignes d'acquisition et de TVA seule d'une année non servie :
  `VAT_DOCUMENT_NOT_CODED` avec la clé additive `details.uncountedLines` (AC-10) ; refus du compte de TVA de mauvais
  rôle : `SUPPLIER_VAT_ACCOUNT_INVALID` (AC-17), `details.role` en valeur d'`AccountRole` (`VatRecoverable`,
  `VatPayable`) et `details.setting` en code de réglage (`vatRecoverable`, `vatPayable`) — les vocabulaires existants de
  l'API, non une graphie neuve (validation P8). `VAT_RATE_NOT_VALID_AT_DATE` ne reçoit **pas** de clé `details.lines`
  (proposition facultative de la P1 de 85-7b) : son contrat est partagé avec les factures client (`DbError::VatRatesNotValidAtDate`,
  `kesh-db errors.rs`), l'écran déduit les lignes de `details.rates`. Réversible : une clé additive.
- **C-7a-21** *(validation P9, points E86-20 et E86-22 de l'Epic 86)* — Le verdict de `service_documents_codes` se lit
  par un `match` exhaustif sans bras `_`, la raison ne s'ouvre jamais ; un achat au taux net n'exige aucun code. Contexte :
  86-4a ajoute `ServiAuTauxNet` et change la forme de `RaisonNonServi` ; un bras `_` ou un motif sur la raison aurait fait
  tomber la variante neuve dans « exiger un code » ou dans l'écriture actuelle sans signe, et rendu le code de cette
  story dépendant d'une forme qui change. Alternative écartée : écrire dès maintenant le bras `ServiAuTauxNet` (la
  variante n'existe pas avant 86-4a). Réversible : une règle d'écriture.
- **Q-7a-1** — Chiffre 38x des acquisitions « à confirmer » (`codes-tva-final.md`) : constante de l'Epic 83, sans
  changement ici.
- **Q-7a-2** — La TVA d'importation se déduit sur la **décision de taxation** (art. 28 al. 1 let. c LTVA), non sur la
  facture du transporteur : Kesh ne la porte pas. Tranché : aucun champ neuf ; le manuel le dit, la référence se saisit
  dans la description de la ligne. À reprendre si l'utilisateur veut un contrôle (champ de pièce justificative).
- **Q-7a-3** — Un avertissement quand un code d'impôt préalable est posé sur la pièce d'un fournisseur sans numéro TVA
  (art. 26 al. 2 et 28 al. 1 let. a LTVA : la facture doit le porter) ? Tranché : **non pour l'instant** — aucun
  contact n'a de `vatNumber` au premier jour, chaque ligne avertirait ; à reprendre quand les contacts le portent.
- **Q-7a-4** — La déduction naît, selon la loi (art. 40 al. 1 let. a LTVA en contre-prestations convenues — et non
  l'art. 29, qui exclut la déduction ; article cité par la conception § 1.5, non relu dans `droit-tva.md`), à la
  réception de la facture ; Kesh date l'écriture à la **date de la pièce** (inchangé, aussi pour le taux et les gels).
  Tranché : inchangé ; le manuel conseille de dater la pièce à sa réception si celle-ci tombe dans une autre période.

## Recontrôle à l'étape 0 du développement

La validation s'est close au plafond de huit passes sur un MEDIUM corrigé en P8 sans passe de plus (règle du
CLAUDE.md, § *Review Iteration Rule*). À l'étape 0, le développement relit et déclare au Change Log, ligne lue citée :

- **AC-17, `details` de `SUPPLIER_VAT_ACCOUNT_INVALID`** (M13 de la P8) : `role` dans la valeur d'API d'`AccountRole`
  (`grep -n "pub enum AccountRole" crates/kesh-db/src/entities/account.rs`, sérialisation par défaut `VatRecoverable`,
  `VatPayable`) et `setting` dans les codes de `DESIGNATED_ACCOUNT_COLUMNS` (`company_invoice_settings.rs:88`) ; que
  `docs/api-external.md` les écrive ainsi ; qu'aucun `"vat_recoverable"` ni `"vat_payable"` ne soit rendu.
- **AC-7, part nulle non écrite** (LOW de la P8) : aucune ligne d'écriture à 0 (`chk_jel_debit_credit_exclusive`) pour
  une TVA nulle, saisie à 0 ou au code à 0 %.
- **AC-17, `CONFIGURATION_REQUIRED`** : la réponse ne porte pas le champ (`errors.rs`, branche
  `DbError::ConfigurationRequired`) ; l'écran 85-7b ne peut pas le lire.
- **AC-14, message de `VAT_RATE_NOT_VALID_AT_DATE`** (contrôle ciblé de l'alignement des taux) : le message garde
  les taux de `taux_affiche` (`grep -n "taux_affiche" crates/kesh-api/src/errors.rs`) ; aucun appel de
  `format_vat_rate` n'y est ajouté par cette story.

## Notes de version

- La facture fournisseur porte, par ligne, un code TVA et la TVA facturée ; sa convention HT ou TTC suit celle de
  l'année ; la validation écrit l'impôt préalable codé, la part non déductible, l'impôt sur les acquisitions et la TVA
  d'importation. ⚠️ Contrat : taux contrôlé à la date (`400 VAT_RATE_NOT_VALID_AT_DATE`) sur la saisie, la complétion
  d'une pièce importée **et la validation d'un brouillon enregistré avant** ; `VAT_CODE_REQUIRED` à la validation en
  année assujettie (#396) ; `lineTotal` est le montant saisi, net ou brut selon `pricesIncludeVat` ; avertissement neuf `VAT_CODE_PROPOSAL_NOT_APPLIED`
  (une proposition de code incompatible avec le taux saisi n'est pas posée) ; refus neuf `VAT_ACQUISITION_RATE_MISSING`.
- Le jeu suisse compte **trente** codes : `SANSIP`, « Achat sans impôt préalable » (genre `purchase`, ni chiffre ni
  catégorie), code une ligne d'achat sans TVA à déduire, sans ligne de TVA ni chiffre du décompte ; une société
  existante l'ajoute par *Installer le jeu suisse*. Avertissement neuf `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` (une telle
  ligne chez un fournisseur établi hors de Suisse et du Liechtenstein : vérifier l'impôt sur les acquisitions).
  ⚠️ Contrat : `POST /vat-codes` admet un code `purchase` sans `formBox` (catégorie alors interdite).
  *(Annoté le 2026-12-16, validation P1 de 85-8b : le jeu suisse compte aujourd'hui **trente et un** codes, `PSETRUE` compris ; « trente » valait à la date de cette note.)*
- Les factures fournisseur des années en TDFN, en taux forfaitaire ou en contre-prestations reçues ne sont pas encore
  codées (Epics 86 et 87).

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 3 HIGH, 10 MEDIUM, 6 LOW avant remédiation (décompte des findings de la passe, hors constats d'autres fiches).
  Remédié dans la fiche : la part non déductible redevient une ligne ordinaire hors base (H1, AC-7, C-7a-6) ; la ligne
  de dette n'est plus « la première au crédit » (H2, AC-16) ; le taux d'une acquisition et d'une TVA seule est 0 et la
  fonction des totaux sert trois formes de ligne (H3, AC-2, AC-4, C-7a-5) ; comptes désignés et rôle de TVA due (M1,
  AC-17) ; genre et juridiction du code (M2, AC-6, C-7a-10) ; contrôle du taux dans `check_draft_input_in_tx` et à la
  validation (M3, AC-4) ; moment de la proposition, acquisition proposée jamais posée (M4, AC-3, C-7a-8) ; consommateurs
  de la fonction des totaux et de `line_total` (M5, AC-12, AC-16) ; ligne de TVA seule reconnue par la seule présence
  de la base, forme de 85-2 reprise (M6, AC-9, C-7a-3) ; convenu et années non servies (M7, AC-6, AC-10) ; gel de la
  dévalidation et de l'annulation, avertissements de groupe (M8, AC-5, AC-11) ; acquisitions : part non déductible,
  arrondi, `vatAmount` refusé (M9, AC-8) ; assembleur pur et vecteurs de 85-7b, ce qui se réutilise de l'assistant
  (M10, AC-15, Contexte) ; couture de découpage (T4b, Dérogation) ; LOW : manuel scindé avec 85-7b (AC-14),
  références de lignes, TDFN (Contexte), art. 29, numéro TVA et décision de taxation (Q-7a-2 à Q-7a-4), compte de
  charge d'une TVA seule (AC-9), source de la proposition non relue (AC-3), dépendances (Dépendances). Statut laissé à `drafted` (MEDIUM remédiés : une passe de
  plus, modèle B).
- 2026-12-10 — **Validation P2** (passe complète, modèle B) : 0 CRITICAL, 2 HIGH, 4 MEDIUM, 8 LOW avant remédiation.
  Remédié dans la fiche : code d'une autre société refusé dès le brouillon, avant toute lecture de son taux (H1,
  AC-1) ; `AMOUNT_MISMATCH` sorti de `new_from_document` et jugé sur le brut résolu (H2, AC-16, C-7a-13) ; la
  validation ne remplace plus de taux (M1, AC-4, C-7a-12) ; contrôles de code en pré-passe par position et en toute
  année (M2, AC-6, C-7a-14) ; forme des `details` de `VAT_CODE_REQUIRED` alignée sur 85-4a (M3, AC-6, tests) ; canal
  des avertissements (`warnings`, `vatWarnings` à l'audit) (M4) ; LOW : annulation par `reverse_owned_in_tx` (AC-11),
  art. 40 et non 29 (Q-7a-4), `VAT_RATE_MISSING_AT_DATE` et `vatRate` d'une acquisition (AC-4), E2E existants
  inventoriés (Inventaire), un seul écrivain de l'écriture d'achat (AC-15), `PUT` sans `pricesIncludeVat` (AC-1),
  `supplierVatNumber` dans toutes les réponses (AC-13), ligne de l'ancre du lettrage (AC-16). Statut laissé à
  `drafted` (HIGH et MEDIUM remédiés : une passe de plus).
- 2026-12-10 — **Validation P3 (intégration de la reprise)** (passe d'intégration, modèle A) : 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 4 LOW avant remédiation (décompte de la passe, hors points reçus). Points intégrés : C-4a-17 (proposition
  non posée si incompatible avec le taux envoyé, AC-3, C-7a-15), C-4a-19 (filtre de genre côté achats, `context=
  purchase_document`, AC-3), C-4a-18 (`taux_du_code`, AC-4, AC-8, dépendances) ; renvoi à l'AC-9 de 85-4a pour
  `VAT_DOCUMENT_NOT_CODED` (AC-10) ; prédicat unique « année servie » (AC-6, AC-7, AC-10, C-7a-16, garde de source,
  M10), raison `received` laissée à 87-1a, prédicat de méthode laissé à l'Epic 86 ; écriture des taux `8,1 %`
  (AC-14, C-7a-18). Relecture de la remédiation de la P2 : juste sur le fond (code d'une autre société, `AMOUNT_MISMATCH`,
  taux non remplacé à la validation, pré-passe par position, canal des avertissements) ; une ligne citée fausse
  (`invoices.rs:2385`, c'est `:2380`, LOW). Findings remédiés : (M1) une proposition de code posée remplaçait le taux
  saisi et changeait le total (AC-3, C-7a-15) ; (M2) la condition « année servie » écrite à trois sites sans
  prédicat commun (AC-6, AC-7, AC-10, C-7a-16) ; (L1) ligne citée ; (L2) refus d'une acquisition sans taux au motif
  d'une liste vide (AC-8, C-7a-17) ; (L3) ordre des refus de la validation non écrit (AC-6) ; (L4) la TDFN et le taux
  forfaitaire de 86-4a (AC-10). Statut `drafted` (MEDIUM remédiés : une passe ciblée suivra).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 2 LOW
  avant remédiation. Remédiation de la P3 relue au code : `invoices.rs:2380` juste, `taux_du_code`, C-4a-17 et
  C-4a-19 conformes à 85-4a, `VAT_ACQUISITION_RATE_MISSING` et ordre des refus cohérents. Findings remédiés : (M1) le
  filtre de genre de la proposition disait sauter « ce que l'AC-6 refuserait » en y rangeant l'acquisition, que l'AC-6
  admet, avec « une seule définition » pour les deux — lu à la lettre, un défaut de compte d'acquisition aurait été
  posé d'office : une fonction de forme admise (`Ordinaire`, `Acquisition`), la proposition ne garde que `Ordinaire`
  (AC-3, Tests) ; (M2) le prédicat de 85-4a n'était pas nommé et la fonction d'écriture d'un taux pouvait être posée
  par cette story : `service_documents_codes` (AC-6, AC-7, AC-10, AC-15, C-7a-16, Dépendances) et la fonction de
  C-4a-23 réemployée, aucune autre (AC-14, C-7a-18) ; (M3) `details` des avertissements partagés annoncés en
  `taux_affiche` (texte) contre les nombres de 85-4a (AC-14, C-7a-18) ; (L1) garde de source sur des jetons
  (`NetTaxRate`, `Received`) homonymes des variantes de `RaisonNonServi`, et `est_recu` absent du code : visée
  `VatMethod::`, `VatConsideration::` (AC-10, Tests) ; (L2) `document_d_achat` « booléen ou enum » : booléen, sites
  de construction de `EntreeProposition` nommés (AC-3). Statut `drafted` (des MEDIUM rendus : une passe ciblée de
  plus, même si la remédiation ne touche que la fiche).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 1 LOW
  avant remédiation. Remédiation de la P4 relue au code (`grep -nF`, `grep -rn`) : `taux_affiche` à `kesh-db/src/errors.rs:35`
  (retourne une chaîne, M3 juste), `status_at_on` et `purchase_payable_line` (`:2432`), `controler_tva_in_tx` (`:176`),
  `PURCHASE` (`company_invoice_settings.rs:1004`), `to_new_supplier_invoice` (`:547`), les sites d'`EntreeProposition`
  (`vat_lines.rs:287`, `vat_recoding.rs:894`, tests `:190`, `:365`, `:232`, `:248`) : conformes. Garde de source (L1) :
  aucun `VatMethod::NetTaxRate|FlatRate`, `VatConsideration::Agreed|Received` ni `est_recu` dans `supplier_invoices.rs`,
  `imported_supplier_invoices.rs` (kesh-db et kesh-api) ni `purchase.rs`. Findings remédiés : (M4) la remédiation M1 a
  créé une seconde définition du genre pour la TVA seule (AC-9, `purchase` seul), hors de la fonction de forme admise et
  hors de l'ordre des refus de l'AC-6 — un code d'acquisition sur une ligne de TVA seule pouvait recevoir
  `VAT_ACQUISITION_RATE_MISSING` avant `SUPPLIER_LINE_VAT_CODE_KIND` : la TVA seule n'admet que la forme `Ordinaire`
  (AC-6, AC-9, ordre des refus) ; (M5) la remédiation M2 disait « sous le nom que 85-4a lui donne » : 85-4a (AC-6,
  C-4a-23) ne nomme pas la fonction de formatage des taux — référence à un nom inexistant ; le nom est reporté à 85-4a,
  et cette story n'en pose aucune (AC-14, C-7a-18) ; (L3) `invoices.rs:2380` désignait `routes/invoices.rs`, alors que
  l'appel à `ensure_rates_valid` est à `kesh-db/src/repositories/invoices.rs:2380` (AC-4). Statut `drafted` (des MEDIUM
  rendus : une passe ciblée de plus). Hors fiche, à reporter à la fiche 85-4a : nommer la fonction de formatage des taux
  (AC-6, C-4a-23) ; son registre ne porte pas C-4a-20 à C-4a-24.
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 0 LOW
  avant remédiation. Remédiation de la P5 relue au code : `ensure_rates_valid` à `kesh-db/src/repositories/invoices.rs:2380`
  (L3 juste), `taux_affiche` à `kesh-db/src/errors.rs:35` ; la forme `Ordinaire` seule pour la TVA seule (M4) est
  cohérente avec l'AC-6 et l'ordre des refus. Findings remédiés : (M6) la P4 (L2) avait fixé `document_d_achat: bool`,
  et l'AC-3, les dépendances et C-7a-15 le répétaient, alors que 85-4a (P5, `f782efbb4`, AC-4, C-4a-19) a fait du genre
  une énumération `GenreDeDocument` (champ `genre_de_document: Option<GenreDeDocument>`, `context` fermé
  `ContexteDeProposition`) et attend de cette story la variante `Achat` et la valeur `purchase_document`, sans second
  booléen : l'AC-3 ajoute `Achat`, les sites existants gardent la valeur de 85-4a ; (M7) la remédiation M5 de la P5 écrivait
  que 85-4a ne nomme pas la fonction de formatage des taux : elle la nomme désormais,
  `kesh_i18n::formatting::format_vat_rate(rate: &Decimal, locale: Locale) -> String` (C-4a-23) : AC-14, dépendances et
  C-7a-18 emploient ce nom. Valeurs grepées : `document_d_achat`, `document_de_vente`, « second booléen » (plus aucune
  occurrence hors des relevés datés des passes P4 et P5). Statut `drafted` (des MEDIUM rendus : une passe ciblée de plus).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 1 LOW
  avant remédiation. Remédiation de la P6 relue au code et à 85-4a : `EntreeProposition` (`kesh-core vat_lines.rs:210`),
  ses sites `kesh-db vat_lines.rs:287`, `kesh-db vat_recoding.rs:894`, `vat_lines_tests.rs:190`, `:365`,
  `vat_recoding_tests.rs:232`, `:248` (justes) ; `GenreDeDocument`, `ContexteDeProposition`, `accountId` requis hors
  `sale_document` : conformes à 85-4a AC-4 et C-4a-19. Findings remédiés : (M8) AC-3 « l'écran l'offre en un clic »
  contredisait 85-4b C-4b-8 et 85-7b C-7b-9 : renvoi à la modification de la facture ; (M9) AC-15 : schéma des
  vecteurs fixé, parts par ligne `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` comprises ; (M10) AC-5 :
  `vatAmount` = 0 saisi devient une TVA facturée nulle, absent vaut l'attendue (C-7a-19, art. 28 LTVA) ; (M11) AC-10 :
  forme de l'avertissement des lignes d'acquisition et de TVA seule d'une année non servie (`details.uncountedLines`),
  AC-17 : refus nommé `SUPPLIER_VAT_ACCOUNT_INVALID` (`reason: wrong_role`, absence laissée à
  `CONFIGURATION_REQUIRED`, `supplier_invoices.rs:180`) (C-7a-20) ; (M12) la P7 de 85-4a (`61657832a`, Q-4a-p7-1) a
  déplacé la fonction d'écriture des taux : `kesh_core::accounting::vat_lines::format_vat_rate(rate, langue:
  LangueTaux)` (AC-14, dépendances, C-7a-18). LOW : (L4) AC-9 renvoyait à « 85-7b AC-5 », devenu AC-9. Clé
  `details.lines` de `VAT_RATE_NOT_VALID_AT_DATE` déclinée (contrat partagé, C-7a-20). Valeurs grepées : « un clic »,
  « vaut absent », « 85-7b AC-5 », `not_configured`, `kesh_i18n::formatting::format_vat_rate` (restes : relevés datés
  des passes antérieures et motif écrit). Statut `drafted` (des MEDIUM rendus : une passe de plus, la dernière permise).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)** (passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW
  avant remédiation. Remédiation de la P7 relue : M8 (AC-3, renvoi à la modification de la facture) conforme à 85-7b
  C-7b-9 et 85-4b C-4b-8 ; M9 (schéma des vecteurs) cohérent avec les noms de l'AC-16 ; M10 (`vatAmount` 0 saisi)
  cohérent avec l'AC-1 (≥ 0), l'AC-2 et l'AC-10 ; M11 : `supplier_invoices.rs:180` (`DbError::ConfigurationRequired`)
  et `MotifCompteTva` (`vat_assistant.rs:188`) lus ; M12 : `format_vat_rate`, `LangueTaux` conformes à 85-4a l. 251
  et Q-4a-p7-1. Findings remédiés : (M13) AC-17 et C-7a-20 : `details.role` de `SUPPLIER_VAT_ACCOUNT_INVALID` en
  graphie neuve (`vat_recoverable`, `vat_payable`) là où l'API rend déjà `VatRecoverable`/`VatPayable` (`AccountRole`)
  et `vatRecoverable`/`vatPayable` (réglages, `DESIGNATED_ACCOUNT_COLUMNS`) : `role` en valeur d'`AccountRole`,
  `setting` ajouté. LOW : (L5) variante citée `NonDesigne` inexistante → `NonConfigure` ; (L6) « champ nommé » de
  `CONFIGURATION_REQUIRED` : nommé au journal seulement, la réponse ne porte pas de `details` ; (L7) AC-7 : une part
  nulle n'est jamais écrite (`chk_jel_debit_credit_exclusive`), le 0 saisi de la P7 n'écrivant que sa base ; (L8)
  tests de l'AC-18 : 0 saisi, `uncountedLines`, `SUPPLIER_VAT_ACCOUNT_INVALID` nommés. Valeurs grepées :
  `vat_recoverable` (reste : le nom de colonne `default_vat_recoverable_account_id`, légitime), `vat_payable`,
  `NonDesigne`, « champ nommé » (restes : la section de recontrôle et ce relevé). Plafond de huit passes atteint : statut `ready-for-dev` avec la réserve
  « Recontrôle à l'étape 0 du développement ».
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-14, tests, C-7a-18 : écriture des taux alignée (fr `8,1 %`, de `8.1 %`, it et en `8.1%`), espace insécable et « forme d'avant la v0.26.0 » retirés. Décompte : 3 sites réécrits, 0 finding au-dessus de LOW après revue. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — **Contrôle ciblé de l'alignement des taux** (passe ciblée, une lentille, sur les commits « écriture des taux alignée sur la release ») : AC-14 précisé — « les refus de taux » sont les refus neufs de la fiche ; le message de `VAT_RATE_NOT_VALID_AT_DATE` (release, `taux_affiche`, réponse partagée avec la facture client) reste tel quel, message compris, ce que 85-4b AC-18 attribuait à tort au formateur de 85-4a ; point ajouté au recontrôle de l'étape 0. Décompte de la passe : 0 CRITICAL, 0 HIGH, 2 MEDIUM (dont un qui touche cette fiche : propriétaire du message de `VAT_RATE_NOT_VALID_AT_DATE`), 2 LOW, sur les sept fiches ; MEDIUM remédiés dans les fiches, LOW consignés au rapport de la passe. Statut inchangé (MEDIUM remédié sans passe de plus : recontrôle à l'étape 0).
- 2026-12-10 — **Validation P9 (intégration de la reprise)** (passe d'intégration, modèle A ; hors plafond, la fiche ayant déjà eu huit passes, décision du coordinateur) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW avant remédiation. Points intégrés, lus à la fiche 86-4a (branche `epic/tva-6-tdfn`, AC-2, AC-16 à AC-18, C-4a-1, C-4a-7) et à 85-4a (AC-8, C-4a-20, C-4a-26) : (E86-22, M1) interface de l'AC-10 avec 86-4a — variante `ServiAuTauxNet`, `Received { au_taux_net }`, `NetTaxRate` et `FlatRate` retirés de `RaisonNonServi` : `match` exhaustif sans bras `_`, raison jamais ouverte (lue par `code()`, transmise telle quelle), écriture actuelle tenue comme une forme parmi d'autres, `details.reason` réduit à `received` après 86-4a (AC-10, AC-15, C-7a-21) ; (E86-20, M2) `VAT_CODE_REQUIRED` n'est pas exigé pour un achat au taux net : dit à l'AC-6, avec le test renvoyé à 86-4a (variante inexistante avant elle), garde par `match` exhaustif (AC-6, Tests, C-7a-21) ; (L1) C-7a-19, « à reprendre là-bas » retiré (85-7b est alignée : AC-6, AC-10, Q-7b-2, lignes lues) ; (L2) Contexte : le constat TDFN nomme 86-4a AC-16 à AC-18. Relu au code (`grep -nF`) : `validate_in_tx` `:2075`, `generate_purchase_journal_lines` `:147`, `purchase_payable_line` `:2432`, `check_draft_input_in_tx` `:753` justes ; aucune occurrence de `VatMethod::NetTaxRate|FlatRate` ni `VatConsideration` dans `supplier_invoices.rs` (kesh-db, kesh-api), `imported_supplier_invoices.rs`, `purchase.rs` ; `impot_au_decompte` encore absent du code de la branche (posé par 86-3). Valeurs grepées : `ServiAuTauxNet`, bras `_`, « à reprendre là-bas » (plus aucune occurrence hors du présent relevé). Décompte : 4 findings, 6 sites réécrits et un choix neuf (C-7a-21). Statut `drafted` (des MEDIUM remédiés : une passe ciblée suivra).
- 2026-12-10 — **Validation P10 (ciblée sur la P9)** (passe ciblée, modèle B ; une lentille, sur les commits « validation P9 ») : remédiations de la P9 relues à la fiche 86-4a (branche `epic/tva-6-tdfn`, AC-2, AC-16 à AC-18, tests 19 à 21) et à 85-4a (AC-8, C-4a-20, C-4a-26), au code (`grep -nF` : `validate_in_tx` `:2075`, `generate_purchase_journal_lines` `:147`, `purchase_payable_line` `:2432`, `check_draft_input_in_tx` `:753` justes ; aucune comparaison `VatMethod::NetTaxRate|FlatRate` ni `VatConsideration::` dans les fichiers de la garde de source ; `service_documents_codes`, `ServiAuTauxNet`, `impot_au_decompte` absents du code de la branche) : justes et cohérentes. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, remédiés dans la fiche : (L1) Contexte — 86-4a ne corrige la TDFN qu'en convenu, le reçu reste l'écriture actuelle jusqu'à l'Epic 87 ; (L2) AC-6 — le site de `VAT_CODE_REQUIRED` n'emploie pas `est_servi()`, vrai pour `ServiAuTauxNet` (86-4a AC-2 ; filet : test 20 de 86-4a, `achat_tdfn_sans_code_admis`) ; (L3) Tests — le cas « méthode avant reçu » est réécrit par l'Epic 86 (raison `received`). Valeurs grepées : `est_servi`, `méthode avant reçu`, `ServiAuTauxNet`. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-13 — **Développement** (agent de développement, `bmad-dev-story`, non interactif) : code, tests, i18n quatre
  locales, `docs/api-external.md`, manuel FR (`.tex`). Étape 0 et gates au Dev Agent Record ci-dessous. Statut `review`.
- 2026-12-13 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW. Prémisses relues
  au code (`supplier_invoices.rs:2632`/`:2664` exercice puis assembleur ; `invoices.rs:2871` rôle de TVA due avant
  l'exercice en 85-4a ; `messages.ftl:6321` impératif ; `lib.rs:350-353` réglages admin ; `textes_coherents.rs:6178` ;
  `supplier_documents_vat.rs` pré-passe recopiée ; `docs/api-external.md:1816`). **Corrigés** : (M1) taux d'acquisition
  et rôle des comptes de TVA écrits jugés **avant l'exercice** par une règle pure de `purchase.rs`
  (`controler_achat`, avec `comptes_de_tva_ecrits` que l'assembleur réemploie), l'absence d'un compte gardant sa
  place (`CONFIGURATION_REQUIRED`) ; doc-comment, `docs/api-external.md`, Dev Agent Record (E1 levé) ; tests
  `les_refus_neufs_precedent_l_exercice` (HTTP, exercice absent) et `les_refus_neufs_se_jugent_sans_ecrire` (pur) ;
  (M2) `SUPPLIER_VAT_ACCOUNT_INVALID` sur le patron #1924 : deux clés (`error-supplier-vat-account-invalid-recoverable`,
  `-payable`, quatre locales et repli), le compte nommé, l'administrateur et Administration → Facturation, sans
  impératif ; l'ancienne clé retirée ; garde `les_refus_de_role_du_compte_de_tva_d_achat_renvoient_a_l_administrateur`
  (patron commun extrait de la garde des six refus) ; (L1) tests HTTP du lot de paiement (création, confirmation), du
  règlement groupé (`supplier_invoice_group`) et du lettrage d'une pièce à acquisition (dette lettrée, TVA due
  jamais) — E4 levé ; (L2) code d'une autre société à la complétion, année au taux forfaitaire (avec une TVA seule),
  acquisition déductible à 50 % par HTTP, messages neufs dans les quatre locales avec leurs variables ; (L3) réemploi :
  `groupes_des_codes` (numérotation unique des groupes, `kesh-core`, lue par la vente, la pré-passe et l'achat),
  `vat_lines::pre_passe_par_positions` (pré-passe commune de 85-4a et 85-7a), `vat_lines::role_du_compte_de_reglage`
  (jugement commun du rôle d'un compte de réglage) ; la boucle `VAT_CODE_REQUIRED` reste propre à chaque document
  (proposition différente : article et compte de produit effectif contre compte de charge) ; (L4)
  `docs/api-external.md` (complétion) dit l'ordre neuf d'`AMOUNT_MISMATCH` ; (L5) les parts ne se lisent pas depuis
  l'écriture (la ligne `tax` agrège les parts déductibles par code, la part d'une ligne ne s'y retrouve pas) : dit à
  `docs/api-external.md` (« recalculées à chaque lecture … l'écriture fait foi »), issue à ouvrir par l'orchestrateur.
  **Non changé** : (M3) question produit portée au coordinateur. **Hors périmètre** : L6, L7 (notés par
  l'orchestrateur). Mutations des correctifs rouges : M1 (`controler_achat` ignoré → `FISCAL_YEAR_INVALID` au lieu de
  `SUPPLIER_VAT_ACCOUNT_INVALID`), M2 (ancien texte rendu au catalogue fr → garde rouge). Symptôme grepé :
  `error-supplier-vat-account-invalid` (aucune occurrence de l'ancienne clé), « désignez un compte de ce rôle »
  (aucune). Gates : fmt vert ; clippy `-D warnings` vert (`clippy-p1b.log`) ; nextest complète (place 2) **8962
  exécutés, 8962 passés, 29 ignorés** (`review-p1.log`) ; E2E partiel (14 specs fournisseur, port 3857) **73 passés**
  (`e2e-review-p1`) ; aucun fichier frontend touché (pas de `front.sh`). Fichiers de production touchés : oui
  (`purchase.rs`, `vat_lines_documents.rs`, `vat_lines.rs`, `sale_documents_vat.rs`, `supplier_documents_vat.rs`,
  `supplier_invoices.rs`, `kesh-db errors.rs`, `kesh-api errors.rs`, catalogues). Statut `review` (MEDIUM corrigés :
  une passe de plus).
- 2026-12-13 — **Revue de code P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, plus la
  décision M3 de la P1 (registre C-0-17, option a). Prémisses relues au code : `purchase.rs:467-477` (la boucle de
  `controler_achat` jugeait le rôle de la TVA due quand l'impôt préalable écrit était absent, alors que l'assembleur,
  `purchase.rs:588-600`, dit d'abord cette absence) ; `supplier_invoice_vat_codes_e2e.rs:1373` (seul l'impôt préalable
  testé avant l'exercice) ; `kesh-api errors.rs:2670` (`if *setting == "vatPayable"`) ; pour C-0-17,
  `vat_codes.rs:97` (`chiffre_facultatif` : `sale` seul, d'où `FormBoxRequired(Purchase)`),
  `20261203000001_vat_codes.sql:67-71` (contraintes qui admettent `form_box` et `rate_category` nuls),
  `vat_lines.rs:161` (`exige_l_assujettissement` vrai pour tout achat), `vat_form.rs:1754` (base d'achat sans
  contribution ; ligne de TVA sans chiffre « non résolue »). **C-0-17 fait** (commit `feat`) : code `SANSIP` au jeu
  (trente codes ; installation, assistant et démonstration par `install_swiss_set_in_tx`), `valider_code` et
  *(Annoté le 2026-12-16, validation P1 de 85-8b : le jeu suisse compte aujourd'hui **trente et un** codes, `PSETRUE` compris ; « trente » valait à la date de cette note.)*
  `categorie_exigee` admettent `(purchase, aucun chiffre)` à catégorie interdite, miroir `vat-codes.rules.ts` (G31) et
  libellé « aucun chiffre » à l'écran (`absentFormBoxLabel`) ; aucune migration (voie écrite au registre C-0-17) ;
  reconnu par ses attributs (`est_sans_impot_prealable`) ; pas d'exigence d'assujettissement (comme une vente sans
  catégorie) ; écriture sur la base seule, aucune ligne de TVA, aucun chiffre ; une ligne de TVA posée sur lui rend
  `VAT_TAX_ON_UNTAXED_CODE` au décompte ; proposition par le rang existant (défaut du compte, taux 0 compatible) ;
  avertissement `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` (pays de l'adresse connu, hors CH et LI) au brouillon et à la
  validation ; i18n quatre locales (libellé, description, « aucun chiffre ») ; `docs/api-external.md` ; manuel FR
  (`.tex`). **Corrigés** (commit `fix`) : (LOW-1) l'absence d'un compte écrit arrête `controler_achat` — elle garde la
  priorité de l'assembleur ; tests pur et HTTP ; (LOW-2) test HTTP du rôle de la TVA due d'une acquisition jugé avant
  l'exercice (année 2031 sans exercice), détails et message ; (LOW-3) `SupplierVatAccountInvalid { compte:
  CompteTvaAchat, … }`, rôle et réglage déduits par `role_et_reglage_du_compte_d_achat` (`match` exhaustif), clé du
  message choisie par `match` ; contrat de `details` inchangé. **Rejeté** : aucun. **Issue** : aucune. Mutations
  jouées, rouges puis rétablies : M-L1 (l'absence ne stoppe plus → `les_refus_neufs_se_jugent_sans_ecrire`), M-W
  (avertissement jamais levé → `l_achat_sans_impot_prealable`), M-F (branche du décompte retirée →
  `achat_sans_impot_prealable_hors_du_decompte`, `chiffre_fixe_etranger_au_genre_non_resolu`), M-R (`purchase` sans
  chiffre refusé → trois tests du jeu et de la règle). Symptôme grepé : `29` et « vingt-neuf » (comptes du jeu dans
  les tests Rust, l'E2E `vat-codes.spec.ts`, la doc, le manuel ; restent la fixture d'écran `jeu-suisse.test-helper.ts`
  et les en-têtes des catalogues, historiques) ; `"vatPayable"` : plus aucun choix de message sur cette chaîne (restent
  `DesignatedSetting::api_value`, la table des colonnes désignées et les assertions des tests). Gates : fmt vert ; clippy
  `-D warnings` vert (`clippy-p2.log`) ; nextest complète (place 2) **8966 exécutés, 8964 passés, 2 échecs, 29
  ignorés** (`review-p2.log`) — les deux échecs, `genres_a_chiffre_facultatif` et
  `chiffre_fixe_etranger_au_genre_non_resolu`, des tests de `kesh-core` dont l'attendu changeait avec la règle,
  corrigés puis `nextest -p kesh-core` **959/959** (`core-p2-final.log`, état final) ; `front.sh` vert après
  remise du relevé des libellés en dur (243 candidates, 216 conformes) : Vitest **508 fichiers, 8929 tests**, check,
  build (`review-p2b`) ; E2E partiel (14 specs fournisseur + `vat-codes`, `journal-entry-vat-codes`,
  `account-vat-defaults`, port 3857) **83 passés** (`e2e-review-p2`). Fichiers de production touchés : oui. Statut
  `review`.
- 2026-12-13 — **Revue de code P3** (passe complète, modèle A) : 0 CRITICAL, 1 HIGH, 1 MEDIUM, 4 LOW, tous dans le
  périmètre, prémisses confirmées au code : `supplier_documents_vat.rs` (TVA saisie seulement avertie sur une ligne
  ordinaire ; TVA seule refusée à la validation pour l'acquisition seule), `vat-proposal.ts:119-122`
  (`exigeLAssujettissement` resté « vente sans catégorie »), `vat_codes.rs:71`, `textes_coherents.rs:5248`,
  `kesh-db errors.rs:1649` (`refus_d_achat` ne lit pas `role_et_reglage_du_compte_d_achat`), `vat_lines.rs:162` et
  `vat_form.rs:1758` (prédicat recopié), `valider_code` (`RateCategoryForbidden` pour un chiffre oublié, part
  déductible admise sans TVA). **Corrigés** : (HIGH-1) `refuser_une_tva_sans_impot_prealable` — une ligne d'un code
  sans impôt préalable avec TVA saisie > 0, ou en TVA seule, rend `400 SUPPLIER_LINE_VAT_NOT_ALLOWED`
  (`details { line, field }`, `vatAmount` ou `vatCodeId`), message propre (`error-supplier-line-no-input-tax-carries-vat`,
  quatre locales, variante `SupplierLineNoInputTaxCarriesVat`) au brouillon (`preparer_lignes`) et à la validation
  (`controler_validation`, étape 3) ; la proposition n'est pas posée sur une ligne qui porte une TVA
  (`VAT_CODE_PROPOSAL_NOT_APPLIED`) ; test HTTP `l_achat_sans_impot_prealable_ne_porte_jamais_de_tva` (deux chemins
  au brouillon, deux à la validation d'un brouillon posé en base, proposition, pièce sans TVA : aucune ligne `tax`,
  décompte sans avertissement) ; doc et manuel ; (MEDIUM-1) écran : `HORS_ASSUJETTISSEMENT` (vente sans catégorie,
  achat ni catégorie ni chiffre, hors champ) et `exigeLAssujettissement` lu dessus ; garde **G31-bis** (le tableau
  égale `CodeLu::exige_l_assujettissement` pour chaque genre, catégorie et chiffre, absents ou posés) et son
  extracteur ; test Vitest ; (LOW-1) commentaires de `vat_codes.rs` et de G31 ; (LOW-2) doc de
  `role_et_reglage_du_compte_d_achat` rendue juste (la colonne reste choisie dans `refus_d_achat`) ; (LOW-3)
  `exige_l_assujettissement` et `vat_form.rs` passent par `est_sans_impot_prealable` (règle écrite une fois) ;
  (LOW-4) `valider_code` rend `FormBoxRequired` pour un chiffre oublié (catégorie posée sans chiffre, genre dont
  d'autres chiffres exigent la catégorie) et refuse une part déductible ≠ 100 sans catégorie exigée ; miroir de
  l'écran (`validateVatCodeForm`, `hasDeductible(kind, formBox)`, `deductiblePayload`), part masquée et envoyée à
  100 pour l'achat sans chiffre ; G31 juge la part déductible sur **une** règle au moins du genre. **Rejeté** : aucun.
  **Issue** : aucune. Mutations jouées, rouges puis rétablies : H1 (refus neutralisé →
  `l_achat_sans_impot_prealable_ne_porte_jamais_de_tva`), H2 (compatibilité de la proposition neutralisée → même test,
  brouillon refusé), M1 (ligne `purchase` retirée du tableau de l'écran → G31-bis et le test Vitest). Symptôme grepé :
  « la vente seule » (aucun reste) ; `exigeLAssujettissement` (un seul site) ; `SUPPLIER_LINE_VAT_NOT_ALLOWED` (doc
  à jour). Gates : fmt vert ; clippy `-D warnings` vert (`clippy-p3c.log`, après deux rouges corrigés : une liste de
  doc-comment, la taille d'un tableau de clés) ; nextest complète (place 2, `review-p3`) **8969 exécutés, 8967 passés,
  2 échecs, 29 ignorés** — G31-bis (déclaration du tableau sur plusieurs lignes, type nommé depuis) et l'attendu d'un
  avertissement d'écart légitime du test neuf ; puis nextest ciblée à l'état final (`review-p3c`,
  `textes_coherents`, `supplier_invoice_vat_codes_e2e`, `kesh-core`) **1052/1052** ; `front.sh` (`front-p3b`, état
  final) : check, lint, Vitest **508 fichiers, 8930 tests**, build ; E2E partiel (port 3857, `e2e-p3` : 14 specs
  fournisseur + `vat-codes`, `provider-vat-review`, `journal-entry-vat-codes`, `account-vat-defaults`) **88 passés**.
  Fichiers de production touchés : oui. Statut `review`.
- 2026-12-14 — **Revue de code P4** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, dans le
  périmètre, prémisses confirmées au code (`supplier_documents_vat.rs`, étape 5 de `controler_validation` : la
  proposition de `VAT_CODE_REQUIRED` ne regardait pas `vat_amount` ; G31 jugeait la part déductible par genre ;
  table d'en-tête de `textes_coherents.rs` sans G31-bis ; `+page.svelte:279` ; doc de `hasDeductible`).
  **Corrigés** : (MEDIUM-1) prédicat unique `proposable_avec_la_tva`, lu par la proposition du brouillon et par celle
  de `VAT_CODE_REQUIRED` : un code sans impôt préalable n'est pas proposé (`proposedVatCodeId` `null`) à une ligne
  qui porte une TVA ; test dans `l_achat_sans_impot_prealable_ne_porte_jamais_de_tva` ; `docs/api-external.md` ;
  (LOW-1) G31 compare la part déductible par (genre, chiffre), miroir de `hasDeductible(kind, formBox)` ; (LOW-2)
  ligne G31-bis à la table d'en-tête ; (LOW-3) espace après `?` et « P2-bis » → « P3 » ; (LOW-4) G31 compare aussi
  le « chiffre requis » d'un code sans chiffre à catégorie posée (`chiffreOublie` de l'écran contre `valider_code`).
  **Rejeté** : aucun. **Issue** : aucune. Mutations jouées, rouges puis rétablies : P4-M1 (proposition de l'étape 5
  toujours gardée → `proposedVatCodeId` 12 au lieu de `null`), P4-L1 (part ≠ 100 admise sans catégorie exigée → G31,
  part par chiffre). Gates : fmt vert ; clippy `-D warnings` vert (`clippy-p4`) ; nextest complète place 2 à l'état
  final (`review-p4`) **8969 exécutés, 8969 passés, 29 ignorés** ; `front.sh` (`front-p4`) : check (0 erreur), lint,
  Vitest **508 fichiers, 8930 tests**, build ; E2E partiel (port 3857, `e2e-p4` : `vat-codes`, `supplier-invoices`,
  `supplier-invoice-draft-cycle`, `provider-vat-review`) **23 passés**. Fichiers de production touchés : oui
  (`supplier_documents_vat.rs`, `+page.svelte` mise en forme, doc de `vat-codes.rules.ts`). Statut `review`.
- 2026-12-14 — **Revue de code P5** (passe ciblée sur `7aacaf155`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW du
  périmètre, tous deux de texte (rapport `85-7a-review-p5.md`). Corrigés par l'orchestrateur, sans code de
  production : LOW-1 — G31 juge un modèle Rust de la table des règles de l'écran, non le corps de `hasDeductible` ni
  de `chiffreOublie` (couverts par Vitest) : doc de `hasDeductible` et ligne G31 de la table d'en-tête reformulées
  (*annotation* : l'entrée P4 ci-dessus, « `chiffreOublie` de l'écran contre `valider_code` », en disait plus, et ne
  se réécrit pas) ; LOW-2 — `GET /vat-codes/proposal?context=purchase_document` ne connaît pas la TVA de la ligne et
  peut rendre le code sans impôt préalable : `docs/api-external.md` le dit ; transmis à 85-7b (l'écran ne l'applique
  pas à une ligne qui porte une TVA). **Boucle close.** Tendance : P1 0/0/3/7 (modèle A) → P2 0/0/0/3 (modèle B, complète) →
  P3 0/1/1/4 (modèle A, complète : SANSIP, décision M3 du décideur TVA) → P4 0/0/1/4 (modèle B, complète) → P5 0/0/0/2 (modèle A,
  ciblée). Gates au dernier commit de code `7aacaf155` : nextest complète 8969/8969 (29 ignorés), front 8930, E2E
  partiel 23 (fournisseur, 88 au lot P3) ; textes reformulés vérifiés par une nextest ciblée (`textes_coherents`,
  `reports_e2e`). Statut `done` après fusion (orchestrateur).

## Dev Agent Record

### Étape 0 — recontrôle (lignes lues)

- **AC-17, `details` de `SUPPLIER_VAT_ACCOUNT_INVALID`** : `pub enum AccountRole` (`kesh-db/src/entities/account.rs:90`,
  `Serialize` par défaut → `VatRecoverable`, `VatPayable`) ; `DESIGNATED_ACCOUNT_COLUMNS`
  (`company_invoice_settings.rs:88` : `("default_vat_payable_account_id", "vatPayable")`,
  `("default_vat_recoverable_account_id", "vatRecoverable")`). Le refus rend `role` et `setting` sous ces valeurs
  (`supplier_invoices.rs`, `refus_d_achat`) ; `docs/api-external.md` les écrit ainsi ; `grep -rn '"vat_recoverable"\|"vat_payable"' crates/kesh-api/src crates/kesh-db/src` : aucune occurrence.
- **AC-7, part nulle** : l'assembleur n'écrit aucune ligne à 0 (`assembler_ecriture_achat`, gardes `> Decimal::ZERO`) ;
  testé (`une_part_nulle_n_est_jamais_ecrite`, `un_zero_saisi_est_une_tva_nulle`, `le_taux_est_controle_a_la_date` 0 %).
- **AC-17, `CONFIGURATION_REQUIRED`** : `kesh-api/src/errors.rs:9267` — `DbError::ConfigurationRequired(field)` →
  `tracing::warn!` du champ, réponse sans `details`. Inchangé.
- **AC-14, message de `VAT_RATE_NOT_VALID_AT_DATE`** : `vat_rate_not_valid_at_date_response` (`errors.rs:3929`,
  `taux_affiche` pour `details.rates`, `taux_court` pour le message) : non touché, aucun appel de `format_vat_rate` ajouté.
- **`EntreeProposition`** (`grep -rn "EntreeProposition {" crates`) : `kesh-db vat_lines.rs:455` et `vat_recoding.rs:894`
  gardent leur valeur ; seuls `supplier_documents_vat::proposer_pour_une_ligne_d_achat` (enregistrement, validation,
  route `purchase_document`) passent `Some(GenreDeDocument::Achat)` par `proposer_code_du_defaut`.
- **C-7a-19 « à reprendre là-bas »** : seule occurrence restante dans le relevé daté de la P9 (historique, non réécrit).
- **`issues-a-ouvrir.md` « À transmettre »** : aucune entrée ne vise 85-7a ; le point 1 (TDFN, Epic 86) reste dehors
  (écriture actuelle gardée, C-0-4). **Registre** : aucune décision C-0-* contredite (C-0-4 années non servies, C-0-8
  `VAT_CODE_REQUIRED` à la validation, C-0-5 convention de l'année : suivies).
- **Inventaire des chemins** (`grep -rn "create_validated\|create_draft\|update_draft\|validate_in_tx" crates --include=*.rs`
  hors tests) : les quatre routes et `create_validated` (seed `pieges.rs`, date du jour, taux 0 hors assujettissement)
  passent par `check_draft_input_in_tx` et `validate_in_tx_avec_avertissements` ; aucun chemin neuf.

### Ordre des refus de la validation (relu au code, `validate_in_tx_avec_avertissements`)

statut, version → compte analytique (projet) → fournisseur → forme (`purchase_lines_form`) → réglages → comptes de charge
(inconnus/archivés/type, non imputables, devise) → **TVA** (`supplier_documents_vat::controler_validation` : taux
enregistrés contre la liste datée → genre et juridiction → pré-passe `controler_tva_in_tx` → `VAT_CODE_REQUIRED`) →
verrou des comptes désignés → exercice → compte créanciers → **assemblage** (compte d'impôt préalable puis de TVA due :
`CONFIGURATION_REQUIRED` / `SUPPLIER_VAT_ACCOUNT_INVALID` ; taux d'acquisition : `VAT_ACQUISITION_RATE_MISSING`) →
garde des comptes désignés écrits → numéro interne → écriture (`create_in_tx` : gels, `PERIOD_LOCKED`).

### Écarts à la fiche

- **E1 — exercice avant l'assemblage** : la fiche place les refus de comptes de TVA et de taux d'acquisition avant
  l'exercice ; le code garde l'exercice (3) avant l'assemblage (5), comme avant l'Epic 85, pour ne pas changer la
  précédence existante `FISCAL_YEAR_INVALID` / `CONFIGURATION_REQUIRED` (créanciers). Rien n'est écrit dans les deux cas.
  *Levé à la revue de code P1 (M1)* : taux d'acquisition et rôle des comptes de TVA écrits jugés avant l'exercice
  (`controler_achat`), comme 85-4a ; seule l'absence d'un compte de TVA reste après l'exercice. L'ordre relu au code
  ci-dessus vaut désormais : … comptes de charge → TVA des lignes → verrou des comptes désignés → **taux
  d'acquisition, rôle des comptes de TVA** → exercice → compte créanciers → assemblage (absence d'un compte de TVA) → …
- **E2 — `AMOUNT_MISMATCH`** : rendu par le dépôt (`RefusDocumentTva::AmountMismatch`, message traduit
  `error-supplier-amount-mismatch`) au lieu de `AppError::ImportCompletionRejected` ; code et `details { expected,
  actual }` inchangés ; il vient désormais après les refus de saisie (compte analytique, fournisseur, forme, comptes)
  et ceux du code et du taux.
- **E3 — `VAT_AMOUNT_DEVIATION` de ligne** : forme `{ code, line, details: { expected, found } }` (montants en chaînes à
  deux décimales, comme l'avertissement de groupe), non fixée par la fiche.
- **E4 — Règlement groupé, lot et lettrage d'une acquisition (AC-16)** : testés par le lecteur commun
  `purchase_payable_line` (qu'ils appellent tous, `payment_batches.rs:680`, `grouped_settlements.rs:2624`,
  `letterings.rs:2092`) et par le règlement (`pay`) d'une pièce à acquisition ; pas de test HTTP séparé pour le lot, le
  règlement groupé ni le lettrage d'une acquisition. *Levé à la revue de code P1 (L1)* :
  `l_acquisition_se_regle_en_lot_et_en_groupe` (lot créé et confirmé, règlement groupé `supplier_invoice_group`,
  lettrage de la dette et jamais de la TVA due).
- **E5 — Taux dans les messages (AC-14)** : aucun message neuf de cette fiche ne nomme un taux (les avertissements n'ont
  pas de message, leurs `details` portent les taux en nombres) ; `format_vat_rate` n'a donc aucun appel neuf.
  Test de forme des `details` (nombres) : `la_proposition_suit_le_taux_envoye_et_le_genre`,
  `l_acquisition_ecrit_la_dette_et_la_deduction`.
- **E6 — parts sans code** : une ligne sans code d'une pièce d'année servie (brouillon pas encore complet) rend ses parts
  comme dans l'écriture actuelle ; une pièce sans aucun code ne lit pas le statut TVA (lecture évitée).
- **E7 — Fixtures** (« seeds et fixtures se corrigent au développement ») : taux déclarés dans les montages qui créent
  une facture fournisseur à une date sans taux en vigueur (`ensure_custom_vat_rate`, nouvelle fixture idempotente) ;
  `vat_pairing_e2e` valide ses factures non codées en TDFN le temps de la validation (patron `valider_sans_codes`) ;
  `vat_documents_repositories` : la ligne de TVA seule sans `vatAmount` ; gardes de structure (`audit_acteur_garde`,
  `bank_account_closed_inventory`, `supplier_invoice_response_e2e`) mises aux noms des fonctions qui portent désormais
  le corps (`*_with_options`, `validate_in_tx_avec_avertissements`, `validate_avec_avertissements`) ;
  `supplier_invoice_response_e2e` compare la réponse au `GET` hors des champs d'écriture (`warnings`,
  `vatCodeSource`, `acquisitionCodeId`).

### Choix (sans effet de comportement décidé)

- **C-7a-d1** — Options d'enregistrement (`OptionsSaisie { prices_include_vat, montant_du_qr }`) et fonctions
  `create_draft_in_tx_with_options` / `update_draft_in_tx_with_options` / `validate_avec_avertissements` : les anciennes
  restent en enveloppe (aucun des ~45 constructeurs de `NewSupplierInvoice` touché). Réversible.
- **C-7a-d2** — Module `kesh-db/src/repositories/supplier_documents_vat.rs`, sœur de `sale_documents_vat.rs` (réemploie
  ses avertissements en JSON, `taux_du_code`, `proposer_code_du_defaut`). Réversible.
- **C-7a-d3** — La forme admise d'un code d'achat (`forme_admise_achat`) vit à côté de `code_de_vente_admis`
  (`vat_lines_documents.rs`), avec la variante `GenreDeDocument::Achat`.
- **C-7a-d4** — Le MCP rend le net sans lire le code (TVA seule par la base déclarée ; une acquisition, enregistrée à
  taux 0 sans TVA saisie, a le même net en forme ordinaire).
- Aucune question produit neuve.

### Mutations (rouges constatées, une par une, puis rétablies)

M1 (TVA recalculée) : `achat_vecteurs` rouge (vecteur « TVA saisie », `une_part_nulle…`) ; M2 (écart refusé) : e2e
`la_piece_ttc…` rouge ; M3 (taux non contrôlé) : `le_taux_est_controle_a_la_date`, `la_completion…`,
`vat_rate_at_date_e2e::la_facture_fournisseur_est_controlee` rouges ; M3b (taux remplacé à la validation) :
`la_validation_ne_remplace_aucun_taux` rouge (108,5 au lieu de 108,1) ; M3c (écart dans `new_from_document`) :
`la_completion…` rouge ; M4 (acquisition en une ligne) : trois tests de `achat_vecteurs` rouges ; M5 (lecteur sans
`vat_code_id IS NULL`) : `l_acquisition_ecrit…` rouge (test complété d'une écriture où la TVA due précède la dette) ;
M6 (part non déductible dans la base) : trois tests de `achat_vecteurs` rouges ; M7 (acquisition au taux du code) :
`l_acquisition_ecrit…` rouge ; M8 (proposition appliquée à la validation) : `un_code_est_exige_en_annee_servie` rouge ;
M9 (proposition incompatible posée) : `la_proposition_suit…` rouge ; M10 (condition recopiée) : garde de source rouge.
Journaux : `kesh-gate-logs/epic-tva/epic-85/e857a/mut-*.log`. ⚠️ Les tests neufs de `kesh-core` ont été écrits avec le
code (API neuve), non constatés rouges avant lui ; les tests HTTP ont été rougis par les mutations.

### Gates réellement exécutés (au dernier commit de code `02d666d01`)

- `cargo fmt --all -- --check` : vert ; clippy `--workspace --all-targets -D warnings` : vert (`clippy-final3.log`).
- nextest complète (place 2, dev4, profil ci) : **8955 exécutés, 8955 passés, 29 ignorés** (`final3.log`).
- gate frontend (`front.sh 7a final`, aucun fichier frontend touché par la story, commit `ca96a3989`) : check,
  lint-i18n-ownership, build verts ; Vitest **508 fichiers, 8928 tests** passés.
- E2E partiel (place 2, port 3857, fr_CH) des specs qui créent, valident, complètent ou règlent une facture
  fournisseur (14 specs : `annulations-datees-origine`, `inbox-import`, `montants-ambigus`, `payment-batches`,
  `reconciliation-supplier`, `supplier-documents`, `supplier-internal-number`, `supplier-invoice-draft-cycle`,
  `supplier-invoice-duplicate`, `supplier-invoice-edit-lost-reply`, `supplier-invoice-scan`,
  `supplier-invoice-unknown-outcome`, `supplier-invoices`, `v0174-correctifs`) : **73 passés** (`e2e-final3`).
  Aucune spec neuve (aucun écran : 85-7b). Pas de captures d'écran (aucun contrôle visible).
- Décomptes (de `a9ff19294` à `02d666d01`) : tests neufs — `kesh-core` 11 (`achat_vecteurs.rs` 10,
  `vat_lines_documents_tests.rs` 1), `kesh-db` 1 (`purchase_lines_form_judges_the_invoiced_vat`), `kesh-api` 20
  (`supplier_invoice_vat_codes_e2e.rs`) ; réécrit 1 (`vat_rate_at_date_e2e`). Vecteurs : 13. Clés i18n neuves : 7 par
  locale. `sitesTotal` non touché (aucun écran).

### Fichiers

Neufs : `crates/kesh-core/tests/achat_vecteurs.rs`, `crates/kesh-core/tests/fixtures/achat-vecteurs.json`,
`crates/kesh-db/src/repositories/supplier_documents_vat.rs`, `crates/kesh-api/tests/supplier_invoice_vat_codes_e2e.rs`.
Modifiés : `crates/kesh-core/src/accounting/{purchase.rs,vat_lines_documents.rs,vat_lines_documents_tests.rs}`,
`crates/kesh-db/src/{errors.rs,test_fixtures.rs}`,
`crates/kesh-db/src/repositories/{mod.rs,supplier_invoices.rs,company_invoice_settings.rs}`,
`crates/kesh-api/src/{errors.rs,mcp/outils/factures_fournisseur.rs}`,
`crates/kesh-api/src/routes/{supplier_invoices.rs,imported_supplier_invoices.rs,vat_codes.rs}`,
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, tests `crates/kesh-api/tests/{admin_full_import_e2e,audit_acteur_garde,bank_account_closed_inventory,inbox_import_e2e,services_rollout,supplier_invoice_draft_e2e,supplier_invoice_response_e2e,vat_pairing_e2e,vat_rate_at_date_e2e}.rs`,
`crates/kesh-db/tests/{grouped_settlements_supplier,migrations_upgrade_path,supplier_invoices_repository,vat_documents_repositories}.rs`,
`crates/kesh-db/tests/support/fournisseur_rapproche.rs`, `docs/api-external.md`,
`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (sans PDF), cette fiche.
