# Epic 85 — Les documents codés

*Kickoff du 2026-12-10.* Ex-TVA-5 de la conception de la TVA opposable. Branche `epic/tva-5-documents`, partie de la
tête de `epic/tva-4-depots` (`75f6a73c5` : Epics 81 à 83, partie « gels » de l'Epic 88, v0.26.0, Epic 84 en cours —
84-1 à 84-5 fusionnées, 84-6a, 84-6b et 84-7 restantes). **Fiches seulement à ce stade** : le développement commence
une fois l'Epic 84 terminé (une seule charge lourde sur la station). La branche reprend la tête de `epic/tva-4-depots`
avant le premier développement. L'epic n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0 (principes), § 1.3 (ligne codée,
ordre de proposition, contrôles), **§ 1.6** (documents), § 3.1 (chiffres, diminutions au 235), § 4 (ajustements de
contre-prestation), § 9.1 et § 9.2 (migrations, contrat de l'API ligne TVA-5), § 12 section *TVA-5*, l'addendum du
2026-12-05 (codes lisibles, juridiction) ; ses annexes : la liste arrêtée des codes suisses, les notes de droit
(art. 26, 28, 41, 45 LTVA), la note sur la TVA internationale (§ 5.2 : `products.vat_code_id` reste le défaut
suisse ; § 7 : le code de la ligne est la classification suisse, les composantes étrangères iront dans une table
séparée), et le **plan « Factures clients et fournisseurs : ce que la TVA exige »** (points 1 à 15, dont le type de
prix HT ou TTC par article décidé le 2026-12-06). Les fiches recopient ce qu'elles en retiennent : elles font foi pour
le développement.

**Type de release** : `b` — **deux migrations** (`20261216000001_vat_documents`, DDL seul, et `20261217000001_invoice_reverse_charge` ; non breaking, `kesh_version_min_required` inchangé)
et ⚠️ **des changements de contrat de l'API** (§ *Contrat de l'API* ci-dessous). L'epic sort après l'Epic 84, ou avec
lui.

## Principes retenus de la conception et des décisions

1. **Le code TVA est copié sur la ligne du document**, comme sur la ligne d'écriture : il se propose dans l'ordre
   code saisi → code de l'article → code par défaut du compte de produit (ou de charge), avec l'équivalent pour la
   méthode en vigueur à la date du document (conception § 1.3). Changer le code d'un article ou d'un compte ne touche
   aucun document existant.
2. **La validation écrit des lignes codées** : une base par (compte, code), une ligne de TVA par code, liée à sa base
   par `vat_group`, sur le compte de TVA de la juridiction du code. Le taux est celui de la catégorie du code **à la
   date du document** ; la colonne `vat_rate` des lignes reste un instantané lisible, recalculé depuis le code.
3. **Une diminution hérite du code de la ligne diminuée** (avoir, escompte, perte, rabais) : une remise sur une
   exportation est une exportation négative (200 et 220), jamais 235 ; le code de diminution est réservé aux ventes
   imposables. **Une contre-passation reprend le taux et le code de l'écriture qu'elle annule.** Le formulaire de
   l'Epic 83 tient déjà ces règles (C-1-4, C-1a-15 de l'Epic 83).
4. **La TVA d'un avoir ou d'un solde revient sur le compte de la vente** (#525, #1198) : elle se relit sur l'écriture
   de la facture, comme la créance et l'arrondi (#473, #523), jamais dans les réglages du moment. 85-1 corrige le
   compte sans coder ; le codage de l'avoir et du solde est à 85-5.
5. **Type de prix HT ou TTC par article** (décision du 2026-12-06) : la ligne de facture garde le type saisi ; au
   pied, la TVA est ajoutée (ligne HT) ou extraite (ligne TTC) ; le pied montre le net, la TVA par taux et le brut ;
   arrondi au centime **par taux**, puis aux 5 centimes sur le total à payer ; le type de l'article décide seul qui
   supporte un changement de taux ; les listes de prix (plusieurs types par article) sont reportées. **L'arrondi des
   prix TTC est porté par la story 8.3 de l'Epic 88** : l'Epic 85 n'en duplique rien et déclare l'interface
   (§ *Interface avec l'Epic 88, story 8.3*).
6. **La facture fournisseur porte la TVA facturée** (`vat_amount`, saisie : art. 28 al. 1 LTVA, #396 c) ; Kesh ne la
   recalcule pas, il **avertit** au-delà d'un centime d'écart par ligne. Le taux est contrôlé à la date de la pièce
   (#396 a), aussi pour les pièces importées.
7. **Générique** : toutes les méthodes, périodicités et modes. L'epic code les documents des années en méthode
   effective et en contre-prestations convenues ; une année en TDFN ou en taux forfaitaire (Epic 86, story 6.2) et une
   année en contre-prestations reçues (Epic 87, story 7.1) gardent l'écriture actuelle des documents, sans code, avec
   un avertissement (C-0-4) : aucune régression, et le formulaire montre ce qui reste à coder (concordance). Aucun nom
   de code du jeu suisse en dur dans le code de production : on passe par le genre, le chiffre, la catégorie et la
   juridiction.
8. **Signaler, jamais bloquer, sauf certitude** : refus là où la ligne ne pourrait pas être comptée juste (ligne
   sans code à une date assujettie, taux hors de la liste datée, code invalide pour la méthode) ; avertissements
   ailleurs (code d'exportation pour un client suisse, TVA facturée qui s'écarte, client étranger assujetti avec TVA
   suisse).
9. **Le gel tient** : la validation d'un document, d'un avoir ou d'un solde passe par `journal_entries::create_in_tx`,
   donc par les gels de l'Epic 88 et de l'Epic 84 (`409 VAT_PERIOD_FILED` sur une ligne codée datée d'une période
   déposée). Aucune story n'ajoute de chemin d'écriture qui les contourne.

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Migration** (85-2, une seule) : `crates/kesh-db/migrations/20261216000001_vat_documents.sql`. DDL seul, toutes les
valeurs d'énumération déclarées dès elle (principe 7 de la conception), aucune donnée écrite (rien au registre de
rejeu, P7 : exemption justifiée « DDL seul »). **Seconde migration, ajoutée le 2026-12-16** (85-6b, décision du décideur TVA) :
une colonne « autoliquidation par le preneur » sur la facture (et l'attribut du code TVA si nécessaire), non breaking,
**après** `20261216000001` ; triage P5, P6, P7 complet, ligne d'audit d'idempotence, schéma de test et empreinte.

| Table | Colonnes ajoutées | Usage |
|---|---|---|
| `products` | `vat_code_id BIGINT NULL` (FK `vat_codes`), `price_type VARCHAR(8) NOT NULL DEFAULT 'net'` (`net`, `gross`) | code proposé (défaut suisse, note internationale § 5.2) ; type de prix de l'article |
| `invoice_lines` | `vat_code_id BIGINT NULL`, `price_type VARCHAR(8) NOT NULL DEFAULT 'net'` | code et type copiés sur la ligne |
| `credit_note_lines` | `vat_code_id BIGINT NULL`, `price_type VARCHAR(8) NOT NULL DEFAULT 'net'` | hérités de la ligne de facture diminuée |
| `invoices` | `vat_rounding VARCHAR(10) NOT NULL DEFAULT 'per_line'` (`per_line`, `per_rate`) ; `supply_country CHAR(2) NULL` ; `customer_vat_number VARCHAR(32) NULL` | règle d'arrondi de la TVA **figée sur la pièce** (les pièces existantes gardent `per_line`, C-0-6) ; pays du client ou de consommation et numéro TVA du client figés à la validation, comme preuve (plan, points 1 et 2) |
| `credit_notes` | `vat_rounding VARCHAR(10) NOT NULL DEFAULT 'per_line'` | reprise de la facture |
| `supplier_invoices` | `prices_include_vat TINYINT(1) NOT NULL DEFAULT 0` | convention de saisie de la pièce, recopiée de l’année (`vat_years.prices_include_vat`) à la création, modifiable sur le brouillon |
| `supplier_invoice_lines` | `vat_code_id BIGINT NULL`, `vat_amount DECIMAL(19,4) NULL`, `declared_base_amount DECIMAL(19,4) NULL` | code, TVA facturée saisie, base déclarée d'une ligne de TVA seule (TVA d'importation, plan point 9) |
| `contacts` | `vat_number VARCHAR(32) NULL` | numéro TVA d'un client ou d'un fournisseur (UE ou autre ; le numéro IDE suisse reste `ide_number`) |
| `company_invoice_settings` | `default_product_price_type VARCHAR(8) NOT NULL DEFAULT 'net'` | type par défaut des articles neufs (plan, point 13) |
| `company_invoice_settings` | `price_display VARCHAR(8) NOT NULL DEFAULT 'net'` (`net`, `gross`) | affichage HT ou TTC à l'écran et sur les factures (plan, point 13, seconde moitié) : colonne posée ici, **comportement porté par la story 8.3 de l'Epic 88** (demande de l'Epic 88, C-0-8 de son reste) |

`invoice_settlements.write_off_vat` (JSON) passe d'une ventilation par taux à une ventilation **par code** (85-5) sans
DDL : les lignes existantes, par taux, restent lisibles.

`invoices.prices_include_vat` de la conception (§ 1.6, § 9.1) **n'est pas créée** : la décision du 2026-12-06 porte le
type sur chaque ligne (C-0-5).

**Refus neufs** (codes stables) : `400 VAT_CODE_REQUIRED` (ligne chiffrée sans code à une date où la société est
assujettie en méthode effective et en contre-prestations convenues ; `details.lines[] = { position, proposedVatCodeId,
proposedSource }`), `400 PRICE_TYPE_NOT_SERVED` (type `gross` refusé jusqu'à la story 8.3 de l'Epic 88,
C-0-7), `409 SALE_VAT_NOT_FOUND` (la TVA de la vente ne se retrouve pas sur l'écriture de la
facture, avoir ou solde, 85-1). Réemployés : `VAT_RATE_NOT_VALID_AT_DATE` (désormais aussi pour les
factures fournisseur, #396 a), `VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_CODE_NOT_REGISTERED`,
`VAT_SALE_CODE_ON_EXPENSE_DEBIT`. Également neufs (85-4a) : `400 VAT_SALE_CODE_EXPECTED` (code d'achat ou de diminution sur un article ou une ligne de vente), `400 CONTACT_VAT_NUMBER_INVALID` (numéro TVA suisse mal formé), `400 INVOICE_LINE_PRODUCT_NOT_FOUND` (`productId` inconnu, `details.line`). Facture fournisseur (85-7a) : `SUPPLIER_VAT_ACCOUNT_INVALID` (compte d'impôt préalable de mauvais rôle ; absent : `CONFIGURATION_REQUIRED`), `details.uncountedLines` de l'avertissement d'une acquisition ou d'une TVA seule en année non servie ; `vatAmount` saisi à 0 vaut une TVA facturée nulle, absent vaut l'attendue. **Avertissements** neufs : `VAT_AMOUNT_DEVIATION` (réemployé, TVA facturée),
`VAT_CODE_COUNTRY_MISMATCH` (plan, point 4), `VAT_DOCUMENT_NOT_CODED` (raisons : année non servie, C-0-4 ; et, pour l'avoir et le solde, `origin_not_coded`, `code_unusable`, `untaxed_part`, 85-5).

**Champs d'API** (camelCase) : `vatCodeId`, `priceType` sur les lignes de facture, d'avoir, de facture fournisseur
(sans `priceType`) et sur l'article ; `vatAmount`, `declaredBaseAmount` sur la ligne de facture fournisseur ;
`pricesIncludeVat` sur la facture fournisseur ; `vatRounding`, `supplyCountry`, `customerVatNumber` sur la facture
(lecture) ; `vatNumber` sur le contact ; `defaultProductPriceType` aux réglages de facturation ; `footer` (pied de
document : `net`, `vatByRate[]`, `gross`, `rounding`, `total`) et `vatRounding` en lecture sur la facture et l'avoir. Également : `warnings` (avertissements non bloquants des réponses de facture, d'avoir, de solde et de facture fournisseur ; `vatWarnings` à l'audit), `productId` **transitoire** sur la ligne envoyée (jamais persisté : la ligne ne garde pas son article) et sur `GET /vat-codes/proposal`. Paramètre `context=sale_document` de `GET /vat-codes/proposal` (`accountId` facultatif dans ce contexte) ; avertissement `VAT_CODE_PROPOSAL_NOT_APPLIED` (proposition non posée car incompatible avec le taux envoyé). Écran (85-4b) : constante `TYPES_DE_PRIX_SERVIS` (le choix TTC caché tant que 8.3 n'est pas livrée), composants `VatCodeLabel` (libellé d'un code) et `DocumentFooter` (pied), mécanisme d'avertissements `invoice-warnings`, réutilisés par 85-5 et 85-7b. Pour l'achat (85-7b) : `codesDAchat(codes, { tvaSeule })`, clé d'avertissements `supplier-invoice:<id>`, contexte `purchase_document` passé par le même paramètre de contexte que la vente. Constante `TERRITOIRE_SUISSE` (Suisse et Liechtenstein) pour les avertissements de pays.

**Audit** : les entrées existantes des documents portent les champs neufs (`vatCodeId`, `priceType`…) ; aucune action
d'audit neuve n'est attendue, sauf si une fiche en motive une.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 85-1 — Avoir et solde : la TVA revient sur le compte de la vente | l'avoir relit le compte de TVA due sur l'écriture de vente, comme la créance et l'arrondi, sans écrire d'attribut de TVA (codage à 85-5) ; même règle pour la correction de TVA d'un escompte ou d'une perte ; refus si la TVA de la vente est introuvable ; tests sur un compte de TVA changé entre la facture et l'avoir | closes #525, closes #1198 | non | — (peut partir la première) |
| 85-2 — Documents codés : schéma et persistance | la migration (toutes les colonnes ci-dessus, toutes les valeurs) ; entités et dépôts (lecture et écriture des colonnes, aucun comportement neuf) ; squash, `migrations.sha384`, audit des migrations (107 → 108), triage P7, inventaire du `.keshbackup` (colonnes) ; aucune route | — | **oui** | Epic 84 terminé |
| 85-3 — Le pied de document : calcul | fonction pure unique (`kesh-core`) du pied : net, TVA par taux, brut, arrondi aux 5 centimes ; règle `per_rate` pour les pièces neuves, `per_line` gardée pour les pièces existantes (montants inchangés) ; expression SQL miroir des totaux branchée sur la règle, parité testée ; branche `gross` déclarée, servie par la story 8.3 de l'Epic 88 | — | non | 85-2 |
| 85-4a — Articles et factures client codés : serveur | `vatCodeId` et `priceType` sur l'article et la ligne ; ordre de proposition ; taux recalculé depuis le code à la date ; contrôles (code, méthode, assujettissement, `VAT_CODE_REQUIRED`) ; la validation écrit des lignes codées (base par compte et code, TVA par code, `vat_group`) ; pays et numéro TVA du client figés ; avertissement pays et code (plan point 4) ; `vatNumber` du contact ; réglage du type par défaut ; années non servies (C-0-4) ; `docs/api-external.md` | refs #396 | non | 85-2, 85-3 |
| 85-4b — Articles, factures client et contacts : l'écran | sélecteur de code (composant unique de l'Epic 81) sur l'article et la ligne de facture, proposition visible, type de prix de l'article ; pied net, TVA par taux, brut ; avertissements ; champ `vatNumber` du contact ; réglage du type par défaut ; manuel ; captures ; E2E | — | non | 85-4a |
| 85-5 — Diminutions codées : avoirs et soldes | lignes d'avoir héritant du code, du taux, du type et de la règle d'arrondi de la ligne de facture ; contre-passation codée datée de l'avoir (235 ou chiffre de la ligne) ; ventilation des soldes (`write_off_vat`) par code au lieu du taux, anciennes lignes lisibles ; code montré dans le dialogue de l'avoir et du solde | refs #391 | non | 85-1, 85-4a |
| 85-6 — Factures et avoirs imprimés : pied et mentions | PDF : pied net, TVA par taux, brut (art. 26 LTVA) ; mentions légales générées par le genre et le chiffre du code (exportation, prestation à l'étranger, exclue, exonérée ; autoliquidation pour un client assujetti de l'UE, mention marquée « à confirmer ») ; numéro TVA du client et pays ; langue du document (C-0-9) ; capacité du PDF (mise en page compacte, décision du décideur TVA du 2026-12-16 ; *remplacée le 2026-12-18 par la pagination de `main` et le pied complet, C-REPRISE-3, story 85-11*) ; **la mention d'autoliquidation n'est plus déclenchée d'office** (renvoyée à 85-6b) | — | non | 85-3, 85-4a |
| 85-6b — **découpée le 2026-12-16 en 85-6b1 (serveur et rendu, migration : oui) et 85-6b2 (écran, migration : non, dépend de 85-6b1)** — Mention d'autoliquidation (ajoutée le 2026-12-16, décision du décideur TVA (a)+(b), recherche `recherche-autoliquidation.md`) | (a) attribut du code TVA « autoliquidation par le preneur », porté par un **code dédié** du jeu suisse « services à un assujetti de l'UE (art. 44/196 de la directive) », au chiffre 221 à côté du 221 générique, seul proposable d'office ; (b) **case par facture** « autoliquidation par le preneur », proposée cochée quand une ligne porte ce code et que le client est dans l'UE avec un numéro TVA, modifiable dans les deux sens, **figée à la validation**, héritée par l'avoir ; trois avertissements non bloquants (case cochée sans client UE ou sans numéro TVA ; code dédié et case décochée ; case cochée sur une ligne à TVA suisse — fiche 85-6b1) ; rendu de la mention si et seulement si la case est cochée, dans la langue du document (textes de la recherche), code de rendu de 85-6 réemployé ; API, écran de saisie, fiche, export, sauvegarde (rejeu) ; manuel : quand cocher, territoires exclus et options de l'art. 194 hors périmètre | — | **oui** (colonne de la facture, attribut du code si nécessaire ; non breaking ; après `20261216000001`) | 85-6 |
| 85-7a — Factures fournisseur codées : serveur | code par ligne, TVA facturée saisie (`vatAmount`, écart averti), convention de prix de la pièce (`pricesIncludeVat`, recopiée de l'année), taux contrôlé à la date (aussi pour la complétion d'une pièce importée), part non déductible (scission de l'Epic 81), impôt sur les acquisitions (codes `acquisition` : dette et impôt préalable, art. 45 LTVA), ligne de TVA seule à base déclarée (TVA d'importation) ; `docs/api-external.md` | closes #396 | non | 85-2, 85-3, 85-4a |
| 85-7b — Factures fournisseur codées : l'écran | formulaire de la facture fournisseur et complétion d'une pièce importée : code par ligne, convention HT ou TTC, TVA facturée, écart averti, part non déductible montrée, ligne de TVA d'importation ; manuel ; captures ; E2E | — | non | 85-7a |
| 85-8a1 — Un code d'achat sur une vente (**priorité**, découpée de 85-8 le 2026-12-16) | avertissement `VAT_PURCHASE_CODE_ON_REVENUE` d'une ligne de produit codée d'achat, à la saisie, à l'audit et au décompte, avec son effet dit en clair (« cette vente ne sera pas comptée au chiffre 200 » ; *texte rendu neutre le 2026-12-16, revue de code P1 de 85-8a1 : « ce montant ne sera pas pris en compte au chiffre 200 », au débit comme au crédit*) ; l'avoir et le solde ne recopient plus un code d'achat (repli signalé) ; M-2 renvoyé à une issue | — | non | 85-5, 85-7a |
| 85-8a2 — Le rappel et la règle de méthode (découpée de 85-8 le 2026-12-16) | le rappel d'une facture validée ne se refuse jamais faute de place quand sa facture se rend (repli ordonné du bloc, garde de ce qui ne disparaît jamais ; *précisé par 85-8b : le refus reste au-delà de neuf lignes et pour une pièce validée avant la v0.20.0*) ; `offert_a_la_methode` pour toute proposition à une date assujettie ; sans écran | — | non | 85-6, 85-7b |
| 85-8b — Solde (découpée de 85-8 le 2026-12-16) | dette des stories de l'epic (plafond ci-dessous) ; tests de l'avoir et du solde (SANSIP) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes, dont 85-8a1 et 85-8a2 |
| 85-9 — Une espace avant « % » dans les taux (correction de fin d'epic, 2026-12-17) | formateur unique des taux et ses clés (quatre locales), sites de `main`, PDF (espace 0x20, C-9-ORCH-1), manuel à la forme de l'Epic 104 ; décision du mainteneur #2053 | refs #2053 | non | 85-4b, 85-6 |
| 85-10 — La période déposée au refus d'annuler un rapprochement (**superseded** le 2026-12-17) | arrêtée : les refus des périodes déposées deviennent des avertissements (epic de suite) ; branche gardée pour son inventaire | — | non | — |
| 85-11 — Le pied codé dans la pagination de `main` (2026-12-18, reprise de `main` v0.27.0) | pied complet, mentions, autoliquidation, numéros TVA de l'en-tête et taux de 85-9 portés dans la pagination de `main` (fix-1374, 106-2) ; jamais sur la section de paiement de la QR-facture (exigence du décideur TVA) ; refus de capacité et repli du rappel retirés ; `CONTACT_CONFLICT_FIELDS` + numéro TVA | — | non | la reprise de `main` |

**Dix stories** au kickoff, solde compris (borne du `CLAUDE.md` : huit à dix) ; **douze** depuis le 2026-12-16, avec
85-6b1 et 85-6b2 (autoliquidation, décision du décideur TVA en cours d'epic) — dépassement assumé, l'epic étant une
fonctionnalité nouvelle (§ *Travailler à plusieurs développeurs* : « un epic de fonctionnalité nouvelle peut dépasser,
à condition de le dire ») ; **quatorze** depuis le 2026-12-16 (85-8 découpée en 85-8a1, 85-8a2 et 85-8b, décision du coordinateur : un code d'achat sur une vente, le rappel et la règle de méthode, le solde) ; **dix-sept** depuis le 2026-12-18 (corrections de fin d'epic 85-9 et 85-10 — celle-ci `superseded` —, et 85-11 née de la reprise de `main` v0.27.0, décisions du coordinateur). Le découpage préventif est fait au kickoff
(serveur puis écran pour les articles et factures, pour les factures fournisseur ; calcul du pied à part ; impression
à part). Aucune fiche ne se découpe davantage sans accord de l'orchestrateur ; une fiche qui dépasse cinq modules
écrit sa dérogation motivée.

**Ordre de développement** (après l'Epic 84) : 85-1, 85-2, 85-3, 85-4a, 85-7a, 85-4b, 85-5, 85-7b, 85-6, 85-6b1, 85-6b2, 85-8a1, 85-8a2, 85-8b. Les
fiches se valident en parallèle.

**Hors de l'epic** :

- les documents en **TDFN** et en **taux forfaitaire** (Epic 86, story 6.2) et en **contre-prestations reçues**
  (Epic 87, stories 7.1 et 7.2) : l'epic leur laisse l'écriture actuelle (C-0-4) ;
- l'**arrondi des prix TTC** et l'affichage HT ou TTC à l'écran et sur les factures (Epic 88, story 8.3, préparée à
  part) ;
- les **factures importées par l'API de ventes externes** (plan, points 6 et 7 : epic à venir) — l'interface est
  posée : le code par ligne, le pays et le numéro TVA du client ;
- les **listes de prix** et plusieurs types de prix par article (plan, point 15 : reportés) ;
- la vérification **VIES** du numéro TVA (plan, point 2 : plus tard), les codes et taux étrangers, la classe fiscale
  des articles (plan, point 11).

## Interface avec l'Epic 88, story 8.3 (prix saisis TTC)

La story 8.3 est préparée à part ; ni l'une ni l'autre ne duplique ce que porte l'autre.

| L'Epic 85 livre | La story 8.3 livre |
|---|---|
| les colonnes `price_type` (article, ligne de facture, ligne d'avoir), `vat_rounding` (facture, avoir) et `default_product_price_type`, avec toutes leurs valeurs (aucune migration en 8.3) | le **calcul de la base depuis le TTC** : TVA extraite par taux (brut × taux ÷ (100 + taux)) et sa répartition sur les bases par (compte, code), avec son arrondi |
| le type copié de l'article sur la ligne, et gardé par la ligne | l'acceptation de `gross` : levée du refus `PRICE_TYPE_NOT_SERVED`, sélecteur du type montré |
| la fonction pure du pied (`kesh-core`), sa signature, ses types et la branche `net` ; la branche `gross` est une fonction déclarée, appelée par le pied, que 8.3 implémente ; chaque ligne porte son compte (`compte_id`) ; la branche TTC reçoit la règle d'arrondi (`pied_des_lignes_ttc(lignes, regle)`) ; dans un même taux, les sous-groupes HT et TTC sont arrondis chacun au centime puis additionnés ; répartition au plus fort reste générique `repartir_au_plus_fort_reste` (85-3 AC-4), réemployée par 8.3 et 86-4a | l'affichage HT ou TTC à l'écran et sur les factures (réglage de la société, plan point 13, seconde moitié ; colonne `price_display` posée par 85-2) |
| la règle d'arrondi `per_rate` des pièces neuves (centime par taux, puis 5 centimes), la règle `per_line` des pièces existantes, le miroir SQL des totaux, et les écritures — codées ou non — dont la créance égale le brut du pied | les avoirs d'une ligne TTC (reprise du type par la diminution, déjà portée par 85-5) |
| le refus `400 PRICE_TYPE_NOT_SERVED` tant que 8.3 n'est pas livrée | — |

La fiche 85-3 écrit la signature exacte ; la fiche 8.3 la reprend telle quelle. Si la story 8.3 se développe avant
l'Epic 85, l'interface vaut dans l'autre sens : la première arrivée pose la signature, la seconde la reprend.

**Signature livrée par 85-3** (`crates/kesh-core/src/accounting/pied.rs`) :
`pied(lignes: &[LignePied], regle: VatRounding, arrondi_5ct: ArrondiPied) -> Result<Pied, RefusPied>` ;
`pied_des_lignes_ttc(lignes: &[LignePied], regle: VatRounding) -> Result<Vec<TauxPied>, RefusPied>` (rend
`RefusPied::TypeNonServi` jusqu'à 8.3) ; `repartir_au_plus_fort_reste<K: Ord + Clone>(total: Decimal,
parts_exactes: &[(K, Decimal)]) -> Result<Vec<(K, Decimal)>, RefusPied>`, clé de code `CleCode(Option<i64>)`
(`None` en dernier). Types : `LignePied { montant, taux, code_id, compte_id, type_prix }`,
`TauxPied { taux, net, tva, brut, par_code }` (`par_code` : une part par couple (compte, code), triée par compte
puis code, `None` en dernier ; `pied` fusionne les deux sous-groupes d'un taux sur ce couple — C-3-29),
`CodePied { compte_id: Option<i64>, code_id: Option<i64>, net, tva }`, clé de part `ClePart = (CleCode, CleCode)`,
`Pied { net, par_taux, brut, arrondi, total }` (méthodes `taux_positifs`, `tva_attendue_par_taux`, `avec_arrondi`),
`ArrondiPied::{Calcule { actif }, Fige(Decimal)}`, `RefusPied::{TypeNonServi, RepartitionIncoherente}` ; constante
`VatRounding::POUR_UNE_PIECE_NEUVE`. Miroir SQL : le prédicat de type s'insère dans `meme_groupe_tva_sql!`
(`kesh-db/src/repositories/invoices.rs`), seul point d'insertion pour 8.3 ; vecteurs communs
`crates/kesh-core/tests/fixtures/pied-vecteurs.json` (`type_prix`, `compte_id` par ligne).

## Règles transversales reçues pendant la préparation

- **Prédicat unique « année servie en documents codés »** (demande de l'Epic 87) : une seule fonction, définie par
  85-4a, que 85-5 et 85-7a appellent ; l'Epic 87 (87-1a) en retire le mode reçu en un seul endroit. Aucune copie de la
  condition dans une autre story.
- **Écriture des taux** (décision du mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83, commit
  `a7f177a2f` de `release/tva-81-83`) : le **nombre** s'écrit par la fonction suisse commune du frontend
  `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) — sans zéro final, virgule en
  fr-CH, point en de-CH, it-CH et en-CH ; le **« % » est posé par le gabarit** de chaque locale, tel que la release
  l'écrit (`vat-codes-select-option*`) : `8,1 %` en français, `8.1 %` en allemand, en italien et en anglais (espace
  ordinaire avant « % » dans les quatre langues : décision du mainteneur sur #2053, appliquée par la story 85-9 le
  2026-12-17 ; la forme d'origine collait le signe en italien et en anglais, `8.1%`). **Aucun `formatVatRate` frontend** : les fiches réemploient `formatSwissRate` (DRY). Au
  serveur et au PDF, `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) rend **les mêmes chaînes** que le
  frontend pour une même locale (nombre et gabarit), table de cas commune. Ce qui précède remplace la forme
  « espace insécable, 8.1% partout hors français » écrite pendant la préparation (Q-4b-2), non alignée sur la release.
  Un PDF figé n’est jamais réécrit (85-6) ; une pièce re-rendue prend l’écriture des taux de sa langue.
- **Règle d'interface du 2026-12-10** (mainteneur) : un formulaire de quatre champs ou plus s'ouvre dans un **panneau
  de la page**, non dans une fenêtre ; une fiche à historique a sa **page entière** ; une fenêtre de création rapide
  reste permise, réduite aux champs indispensables. S'applique à 85-4b, 85-5 (dialogues de l'avoir et du solde) et
  85-7b.
- **Partage avec l'Epic 86** (registre de l'Epic 86, C-0-3) : l'Epic 85 code les documents en méthode effective ; les
  dates d'une année en TDFN ou en taux forfaitaire sont traitées par 86-4a (base TVA comprise contre le code d'activité,
  aucune ligne de TVA ; facture fournisseur sans impôt préalable), qui ajoute aux raisons de `VAT_DOCUMENT_NOT_CODED`
  `sale_method_differs` et `expense_nature_account`. Le prédicat de méthode est `VatMethod::impot_au_decompte` (posé par l’Epic 86, story 86-3, C-3-23 de son registre),
  auquel le prédicat unique « année servie » se branche. La répartition au plus fort reste de 85-3 est une fonction
  générique réemployée par 86-4a et 88-3a. Après les Epics 86 et 87, `VAT_DOCUMENT_NOT_CODED` ne garde que les cas que
  ni l'un ni l'autre ne servent.
- **Migrations voisines** : TVA-4b a renuméroté la sienne en `20261215000001`, publiée par la v0.27.0 ;
  l'Epic 85 a renommé la sienne de `20261214000001` en `20261216000001` le 2026-12-18 (décision du coordinateur, avant
  publication), pour qu'elle passe après ; l'Epic 87 a pris `20261219000001`, l'Epic 86 `20261218000001`.

## Contrat de l'API

- ⚠️ lignes de facture, d'article, d'avoir et de facture fournisseur : champ `vatCodeId` ; une ligne chiffrée sans
  code est refusée à la **validation** d'un document daté d'une année assujettie en méthode effective
  (`400 VAT_CODE_REQUIRED`) — un taux à 0 % sans code est ambigu (#394), et une ligne sans code ne compterait pas au
  décompte ; le brouillon reste libre et reçoit le code proposé ;
- ⚠️ facture fournisseur : taux contrôlé contre la liste datée (`400 VAT_RATE_NOT_VALID_AT_DATE`, neuf sur cette
  route et sur la complétion d'une pièce importée, #396 a) ; `vatAmount` facultatif ;
- ⚠️ l'avoir et le solde d'une facture contre-passent la TVA sur le compte de la vente : un refus neuf si elle est
  introuvable, `409 SALE_VAT_NOT_FOUND` (85-1) ; le solde ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE` ni `CONFIGURATION_REQUIRED` pour la TVA
  due, et l'avoir n'exige plus de réglage de TVA due ;
- ⚠️ les écritures des documents validés portent des lignes codées (attributs `vat` des lignes, une ligne de TVA par
  code au lieu d'une par taux) ;
- ⚠️ les totaux des pièces **neuves** arrondissent la TVA au centime par taux (`vatRounding = per_rate`) : un total
  peut différer d'un centime de l'ancienne règle ; les pièces existantes ne changent pas ;
- ⚠️ la ventilation figée d'un solde (colonne `write_off_vat`, export CSV) reçoit une clé additive `vatCodeId` par part ; champ neuf `vatShares` et avertissements `warnings` sur le règlement et l'avoir (85-5 ; `vatWarnings` est la clé de l'audit) ; les soldes existants restent par taux ;
- `priceType` (valeur `gross` refusée, `400 PRICE_TYPE_NOT_SERVED`, jusqu'à la story 8.3), `vatNumber`,
  `supplyCountry`, `customerVatNumber`, `vatRounding`, `footer`, `defaultProductPriceType`, `pricesIncludeVat`,
  `declaredBaseAmount` : ajouts.

*Complété par la story 85-8b (relecture d'un tenant, à l'état du code de la fin de l'epic) :*

- ⚠️ **85-5** — `409 VAT_PERIOD_FILED` pour un avoir ou un solde codé daté d'une période de TVA déposée, et pour
  l'**annulation** d'une écriture codée qui y tombe (règlement ou solde d'une facture client, dé-rapprochement,
  paiement ou facture fournisseur) ; les lectures l'annoncent par la valeur neuve `cancelBlockedBy = "VAT_PERIOD_FILED"`
  (champs `cancellable`, `cancelBlockedBy`, `cancelBlockedLabel` existants) ;
- ⚠️ **85-6** — capacité du PDF d'une facture codée plus étroite (pied complet, mentions, conditions sur la ligne du
  total) : `400 INVOICE_LINES_DO_NOT_FIT_PDF` à la validation d'une facture codée que l'ancienne mise en page aurait
  acceptée ;
- ⚠️ **85-4a, 85-7a** — refus neufs `INVOICE_LINE_PRODUCT_NOT_FOUND`, `CONTACT_VAT_NUMBER_INVALID`,
  `SUPPLIER_LINE_VAT_NOT_ALLOWED`, `SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `SUPPLIER_LINE_VAT_CODE_KIND`,
  `VAT_ACQUISITION_RATE_MISSING` ; `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE` et `VAT_CODE_IN_USE` étendus aux factures et
  articles (et lignes d'avoir et de facture fournisseur pour le dernier) ; à la validation d'une facture codée qui porte
  de la TVA, `400 DESIGNATED_ACCOUNT_WRONG_TYPE` si le compte de TVA due ne porte pas le rôle `VatPayable`
  (`expectedRole`, `actualRole`, facultatifs), dont le message conseille de désigner un compte de passif qui porte ce
  rôle ;
- ⚠️ **85-4a** (suite, revue de code P1 de 85-8b) — `400 VAT_SALE_CODE_EXPECTED` à la création, à la modification et à
  la validation d'une facture et à la création et à la modification d'un article : le code n'est pas un code de vente ou
  hors champ suisse (`details { line?, vatCodeId }`) ; le **taux** d'une ligne codée et d'un article codé est recalculé
  depuis le code (avertissement `VAT_RATE_FROM_CODE`, `details { sent, applied, vatCodeId }`) ; `PUT /products/{id}`
  **sans `vatCodeId` efface le code** (remplacement complet) ; un `PUT` de brouillon qui ne change que le code ou le
  type de prix d'une ligne est désormais **enregistré** (il rendait `200` sans rien écrire) ; `GET /vat-codes/proposal`
  accepte `context=sale_document` et `productId` (85-4a), ainsi que `context=purchase_document` (85-7a : proposition
  d'une ligne de facture fournisseur, `vatCodeId: null` quand rien n'est proposé) ; `400
  VALIDATION_ERROR` pour un `context` inconnu, pour un `productId` hors de `context=sale_document` (sans `context` ou
  avec `context=purchase_document`), et pour un `accountId` absent avec `context=purchase_document` (requis, comme il l'était déjà sans `context`) ;
  sans `context`,
  la route rend ce qu'elle rendait ; `warnings` des factures (création,
  modification, validation ; `vatWarnings` à l'audit) : `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`
  (`details { proposedVatCodeId, source, sent, codeRate }`), `VAT_CODE_COUNTRY_MISMATCH` (`details.case` :
  `domestic_customer`, `foreign_customer_with_vat_number`), `VAT_DOCUMENT_NOT_CODED` (`details.reason` :
  `net_tax_rate`, `flat_rate`, `received`) ;
- ⚠️ **85-5** (suite) — l'avoir et le solde codés rendent `VAT_DOCUMENT_NOT_CODED` quand ils se replient, raisons
  `origin_not_coded`, `net_tax_rate`, `flat_rate`, `received`, `code_unusable` (`details.refusal`) et, pour le solde
  seulement, `untaxed_part` (`details.codeIds`) ;
- ⚠️ **85-7a** (suite) — `lineTotal` d'une ligne de facture fournisseur est le **montant saisi** : net quand
  `pricesIncludeVat` vaut `false` (comme avant), brut quand il vaut `true` ; `AMOUNT_MISMATCH` de la complétion se juge
  sur le total des lignes résolues ; `POST /vat-codes` et `PUT /vat-codes/{id}` admettent un code `purchase` **sans `formBox`** (achat sans impôt
  préalable, catégorie alors interdite) ; `warnings` des factures fournisseur (`vatWarnings` à l'audit de la
  validation) : `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX` (`line`,
  sans `details`), `VAT_DOCUMENT_NOT_CODED` (`details.reason`, `details.uncountedLines`) ;
- ⚠️ **85-6b1** — `reverseCharge` et `reverseChargeProposed` sur les factures, `reverseCharge` sur les codes TVA (refus
  d'un code imposable), colonne `reverse_charge` des exports CSV `invoices` et `vat_codes` ; trois avertissements
  `REVERSE_CHARGE_CODE_UNCHECKED`, `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`, `REVERSE_CHARGE_WITH_SWISS_VAT` ;
- ⚠️ **85-8a1** — avertissements `VAT_PURCHASE_CODE_ON_REVENUE` (écritures, `vatWarnings` à l'audit) et
  `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (formulaire) ; l'avoir et le solde ne recopient plus un code d'achat ou
  d'acquisition (`VAT_DOCUMENT_NOT_CODED`, raison neuve `purchase_code_on_sale`) ;
- ⚠️ **85-8a2** — `GET /vat-codes/proposal` (sans contexte) et `POST /journal-entries/vat-assistant` rendent `null` au
  lieu du code sans impôt préalable au taux de la dette fiscale nette et au taux forfaitaire ; le rappel d'une facture
  validée dont la facture se rend ne rend plus `400 INVOICE_TOO_MANY_LINES_FOR_PDF` faute de place (refus gardé au-delà
  de neuf lignes, pour une pièce validée avant la v0.20.0 ou modifiée entre le contrôle et la validation ;
  `INVOICE_PDF_HEADER_OVERFLOW` inchangé) ;
- **85-8b** — aucun changement de contrat (la phrase d'action du refus de rôle, neuf dans l'epic, est décrite à 85-4a).

*Complété à la revue d'intégration de 85-8b (inventaire mécanique des codes, routes et champs neufs ou étendus depuis
le kickoff) :*

- ⚠️ **85-4a, 85-7a** — à la **validation** d'une facture et d'une facture fournisseur, les codes des lignes se
  contrôlent comme ceux d'une écriture, sur les positions (`details.line`) : `400 VAT_CODE_NOT_REGISTERED`, `400
  VAT_CODE_NOT_VALID_FOR_METHOD` et `400 VAT_BASE_LINE_ON_VAT_ACCOUNT` (ligne de base sur un compte de TVA) y sont
  neufs ; `VAT_CODE_NOT_FOUND` (dès l'enregistrement) et `VAT_CODE_INACTIVE` (à la validation) valent aussi pour les
  factures fournisseur ;
- ⚠️ **85-7a** — `400 SUPPLIER_VAT_ACCOUNT_INVALID` à la validation d'une facture fournisseur codée : le compte
  d'impôt préalable (ou de TVA due, pour une acquisition) que l'écriture écrira n'a pas le rôle attendu (`details {
  role, setting, reason: "wrong_role" }`), avant l'exercice ; l'**absence** du compte de TVA due pour une acquisition
  rend `400 CONFIGURATION_REQUIRED` (`default_vat_payable_account_id`), chemin neuf ;
- ⚠️ **85-4a, 85-7a** — `400 VALIDATION_ERROR`, `details { line, field }`, pour un champ de codage (`vatCodeId`,
  `productId`) sur une ligne de facture non chiffrée, et pour un champ de ligne de facture fournisseur hors de sa forme
  (`vatAmount`, `declaredBaseAmount`, `vatRate`, `quantity` d'une ligne de TVA seule) ;
- **85-4a, 85-7a** — avertissements des documents (`warnings`, `vatWarnings` à l'audit) : `VAT_RATE_MISSING_AT_DATE`
  (`{ code, line, category }` : catégorie du code sans taux à la date, le taux envoyé reste) sur les factures, les
  articles et les factures fournisseur, et `VAT_AMOUNT_DEVIATION` (existant pour les écritures ; TVA facturée d'une
  ligne fournisseur, `details { expected, found }`, et avertissements de groupe de l'écriture codée) ;
- **85-4a, 85-7a** — champs neufs rendus : `vatCodeSource` par ligne (réponses de `POST`, `PUT` et de la complétion
  des factures et des factures fournisseur ; absent de `GET`), `acquisitionCodeId` par ligne de facture fournisseur
  (rendu, jamais posé), `lineNet`, `lineVat`, `lineGross`, `deductibleVat`, `nonDeductibleVat`, `acquisitionTax` par
  ligne et `supplierVatNumber` (lu à la lecture) sur la facture fournisseur ;
- ⚠️ **85-1** (suite) — le solde ne rend plus `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`role: vat_payable`) ; un
  compte de TVA de la vente archivé ou introuvable y rend `400 INACTIVE_OR_INVALID_ACCOUNTS`.

`docs/api-external.md` suit chaque story qui change le contrat.

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff : pas d'accès à GitHub pour ce travail. Demandée au mainteneur dans le message de
début ; si elle arrive, 85-8 en prend une ou deux parmi les P3 et P4 des factures, des avoirs, des articles et des
factures fournisseur.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md` | 85-2, **85-6b** (seconde migration, après `20261216000001`) | tout epic à migration (84 ; 86, 87, 88 à venir ; Epic 70 du mainteneur : `20261202000001_product_prices`) ; compteurs recomptés après fusion |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements_write}.rs` | 85-1, 85-2, 85-3, 85-4a, 85-5 | 87 (reçu) ; Epic 101 du mainteneur (101-6, #431 : acteur des clés d'API dans ces dépôts) ; epic des ventes externes par API |
| `crates/kesh-db/src/repositories/{products,contacts,company_invoice_settings}.rs`, `routes/products.rs`, `routes/contacts.rs` | 85-2, 85-4a | **Epic 70 du mainteneur** (prix datés, `product_type`, `product_prices`) ; 89-7 (#1854, taux d'un article inactif) ; Epic 99 (listes et contacts) ; 101-6 |
| `crates/kesh-db/src/repositories/{supplier_invoices,imported_supplier_invoices}.rs`, `routes/supplier_invoices.rs`, `routes/imported_supplier_invoices.rs`, `kesh-core/src/accounting/purchase.rs` | 85-2, 85-7a | 87 ; 101-6 |
| `crates/kesh-core/src/accounting/vat.rs` (pied, ventilation des soldes), `vat_lines.rs` | 85-3, 85-4a, 85-5 | 88 (8.3) |
| `crates/kesh-report/src/aged_receivables.rs` (`vat_report.rs` retiré par la story 83-6) ; générateurs d'écriture de `invoices.rs` et `credit_notes.rs` | 85-3 | 83 ; **Epic 70** (sa branche emploie les helpers de TVA que 85-3 retire — `invoice_total_ttc` et voisins — et devra passer par `pied` avec `VatRounding::POUR_UNE_PIECE_NEUVE` : le second arrivé résout) |
| `crates/kesh-qrbill/src/pdf.rs`, `routes/invoice_pdf*.rs`, `issued_invoice_pdf.rs` | 85-6 | 49 (types de lignes) ; #957 |
| `crates/kesh-api/src/errors.rs`, `audit_labels.rs`, `docs/api-external.md` | toutes | 84, 86, 101 |
| `frontend/src/lib/features/vat-codes/` (règles, fixture `jeu-suisse.test-helper.ts`), `crates/kesh-api/tests/textes_coherents.rs` (garde G31) | 85-7a, 85-7b, 85-6b1 (fixture, `reverse_charge: false` aux constructions de `VatCodeRules`), 85-6b2 (G31 étendue, miroir des règles) | 86, 87 (codes TVA) |
| `crates/kesh-db/src/backup.rs` (colonnes, aucune table neuve) | 85-2, 85-6b1 | 84 ; 101-5 (#1964) ; Epic 70 (`product_prices`) |
| `frontend/…/features/{products,invoices,credit-notes,contacts,supplier-invoices,imported-supplier-invoices,invoicing}/`, `components/invoices/InvoiceForm.svelte`, `routes/(app)/products/+page.svelte`, `routes/(app)/invoices/[id]/+page.svelte` | 85-4b, 85-5, 85-7b, 85-6b2 | **Epic 70** (`products/+page.svelte`, `InvoiceForm.svelte` : diff de 674 lignes sur `origin/epic/70-factures-recurrentes`, relevé le 2026-12-16) ; **Epic 101** (101-4, #1990 : dialogues de `invoices/[id]/+page.svelte` ; 101-2, 101-3 : liste) ; 88 (8.3) ; 99 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/…` (facturation, factures fournisseur, TVA), `docs/api-external.md` | toutes | 84, 86, 101 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Recoupements avec les epics du mainteneur (à tenir compte)

- **Epic 70 (prix datés et types de produit, `epic/70-factures-recurrentes`, release visée le 18 décembre)** : sa
  migration ajoute `products.product_type` et la table `product_prices` ; son type propose une TVA « exclu » pour un
  loyer (D6) ; ses stories réécrivent `products/+page.svelte` et `InvoiceForm.svelte`. L'Epic 85 ajoute
  `products.vat_code_id` et `price_type` : le type de prix vaut pour **tous les prix datés** de l'article ; la
  proposition « exclu » du type de produit deviendra la proposition d'un **code** (genre et chiffre de l'exclusion,
  jamais un nom de code en dur) ; le prix retenu à la date de la facture (70-1b) se copie avec le type de l'article.
  Si l'Epic 70 entre dans `main` avant l'Epic 85, 85-2 et 85-4a/b reprennent `main` et s'y appuient ; sinon le second
  arrivé résout.
- **Epic 101 (corrections, release du 18 décembre)** : 101-4 (#1990) efface les messages des dialogues de la fiche
  d'une facture, que 85-4b et 85-5 touchent aussi (pied, code des lignes, dialogue de l'avoir) ; 101-6 (#431) convertit
  l'acteur d'audit des dépôts des factures, articles et factures fournisseur, où l'Epic 85 écrit aussi ; 101-5 touche
  `backup.rs`. Pas de conflit de logique attendu ; le second arrivé résout et garde les deux intentions.
- **#1854 (89-7, taux d'un article inactif)** : le code de l'article remplace à terme son taux comme source ; la
  fiche 85-4a lit l'état de la 89-7 au code avant de prescrire.
- **État à la fin de l'epic (85-8b, `date +%F` = 2026-12-17)** : ni l'Epic 70 ni l'Epic 101 ne sont dans `main`
  (`origin/main` = `9d8340f3d`, aucune migration `product_prices` ; `git merge-base --is-ancestor origin/main HEAD`
  faux : la branche n'a pas repris `main` depuis la 85-4a). **Le second arrivé contrôle** : (a) la proposition « exclu »
  du type de produit devenue proposition d'un code (genre et chiffre, jamais un nom, Q-4a-1) ; (b) le type de prix
  valant pour tous les prix datés d'un article, et le prix retenu à la date de la facture copié avec le type de
  l'article (`products.price_type`, 85-2) ; (c) les dialogues de la fiche d'une facture (101-4, #1990) qui effacent leur
  message à l'ouverture avec les champs de code et la case d'autoliquidation (`routes/(app)/invoices/[id]/+page.svelte`) ;
  (d) l'acteur des clés d'API (101-6, #431) sur les sites d'écriture neufs de l'epic (`audit_acteur_garde.rs`,
  `audit_label_registry.rs`) ; (e) 101-5 (#1964) et les dix-neuf colonnes du `.keshbackup` (`backup.rs`,
  `AbsenceAdmise` de 85-2 et 85-6b1) ; (f) #1854 (89-7) et le code de l'article comme source du taux ; (g) la table
  `product_prices` de l'Epic 70 ajoutée à la liste des tables de `backup.rs` sans contredire `products.vat_code_id` et
  `products.price_type` ; et, à la reprise de `main`, le test « Consultation » de la case d'autoliquidation (101-2,
  REPRISE § Fin d'epic).

## Reprises pour l'epic d'écran (charte d'interface, PR #2081 de main)

*Écarts à la charte relevés par les stories d'écran de l'Epic 85 et laissés en l'état, sur décision du coordinateur
(2026-12-13) : ils vont à l'epic qui appliquera la charte aux écrans existants, non en issues.*

- **85-4b — `PagePanel` absent de `/design-system`** (charte P2) : le panneau commun des formulaires d'article et de
  contact n'est pas montré sur la page du système de design, et aucune garde d'inventaire ne le relève.
- **85-4b — écarts laissés sur les écrans touchés** (contacts et articles) : fiche en page entière (TE2), tableaux
  (TA1), dates natives (FO6, cf. #1897), boutons de consultation (NA4).
- **85-7b — écarts laissés sur la saisie et la fiche des factures fournisseur** : pas d'« Annuler » en pied (BO1),
  dates natives (FO6, cf. #1897), tableau de la fiche fait main (TA1).
- **85-7b — le sélecteur de code TVA (`VatCodeSelect`, commun) sur une ligne** : son champ fermé tient sur une ligne ;
  à 1280 px, un libellé long (« Impôt préalable — investissements et charges, 8,1 % (IPI · 405) ») perd son code et son
  chiffre, lisibles seulement en bulle (`title`) ou liste ouverte (revue de code P2 de 85-7b, L4 ; colonne déjà élargie
  dans la story, le passage à la ligne touche le composant commun).
- **85-5 — écarts laissés sur les écrans touchés** (fiche de l'avoir, liste des règlements de la fiche d'une facture,
  dialogues de l'avoir et du solde) : tableaux faits main (TA1 : lignes de l'avoir, règlements), bandeau des
  avertissements par `InvoiceWarnings` de 85-4b et non `Notice` (ME4, composant à créer), date native du dialogue du
  solde (FO6, cf. #1897), en-tête de fiche sans `DetailHeader` (TE3). Aucun n'est corrigeable sans composant commun.
- **Hors epic — la facture sur plusieurs pages (#1374)** (85-6, revue de code P1, M-1 ; décision du décideur TVA
  du 2026-12-16) : la mise en page compacte de 85-6 (conditions de paiement sur la ligne du total, mentions en petit corps)
  ramène le cas courant à quatre lignes logées, mais une facture codée à deux taux, arrondie, avec deux mentions n'en
  loge que deux. Le remède durable est un PDF sur plusieurs pages, chantier de mise en page et de capacité (rendu,
  contrôle de la validation, QR sur la dernière page) trop large pour un epic de documents codés : **un epic séparé**,
  non une reprise de charte.

## Notes de version

*Assemblées par la story 85-8b depuis les « Notes de version » des quatorze fiches (85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5,
85-6, 85-6b1, 85-6b2, 85-7a, 85-7b, 85-8a1, 85-8a2, 85-8b), dédoublonnées ; le `CHANGELOG.md` s'en écrit à la release.
La formule « la release de l'Epic 85 » se remplace au tag par son numéro.*

**⚠️ Avant la mise à jour**

- ⚠️ **Sauvegarde complète avant la mise à jour** — la base, un `.keshbackup` et le dossier des documents. La release
  porte **deux migrations**, de structure seule, non breaking : `20261216000001_vat_documents` (dix-sept colonnes :
  codes et types de prix des articles et des lignes, arrondi, pays et numéro TVA du client des factures, convention de
  prix et TVA facturée des factures fournisseur, numéro TVA des contacts, réglages de facturation) et
  `20261217000001_invoice_reverse_charge` (case d'autoliquidation des factures, attribut des codes) ; aucune ligne
  réécrite ; `kesh_version_min_required` inchangé (`0.17.6`). L'image précédente ne démarre pas sur une base migrée : le
  retour passe par cette sauvegarde. Une sauvegarde d'avant la mise à jour s'importe, chaque colonne neuve à son défaut.
  Relancer *Installer le jeu suisse* (*Codes TVA*) pour recevoir `SANSIP` et `PSETRUE`.
- ⚠️ **Changements de contrat de l'API** (sous `/api/v1`, sans nouvelle version ; détail dans `docs/api-external.md`) :
  - *Ajouts* : `vatCodeId` sur les lignes de facture, d'avoir, de facture fournisseur et sur l'article ; `priceType`,
    `vatNumber` (contact), `supplyCountry`, `customerVatNumber`, `vatRounding`, `footer`, `defaultProductPriceType`,
    `pricesIncludeVat`, `vatAmount`, `declaredBaseAmount`, `vatShares`, `warnings` (factures, avoirs, soldes),
    `reverseCharge` et `reverseChargeProposed` (factures), `reverseCharge` (codes TVA), `vatCodeSource` par ligne
    (factures, factures fournisseur), `acquisitionCodeId`, `lineNet`, `lineVat`, `lineGross`, `deductibleVat`,
    `nonDeductibleVat`, `acquisitionTax` par ligne et `supplierVatNumber` (factures fournisseur) ; clé `vatCodeId` dans la colonne
    `write_off_vat` et colonne `reverse_charge` des exports CSV `invoices` et `vat_codes` ; `GET /vat-codes/proposal`
    accepte `context=sale_document`, `context=purchase_document` et `productId` ; `POST /vat-codes` admet un code `purchase` sans `formBox` ;
    avertissements `VAT_RATE_FROM_CODE`, `VAT_CODE_PROPOSAL_NOT_APPLIED`, `VAT_CODE_COUNTRY_MISMATCH`,
    `VAT_AMOUNT_DEVIATION` (existant pour les écritures, désormais aussi sur les documents codés),
    `VAT_RATE_MISSING_AT_DATE` (existant pour les écritures, désormais aussi sur les factures, les articles et les
    factures fournisseur), `VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX`, `REVERSE_CHARGE_CODE_UNCHECKED`,
    `REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT`, `REVERSE_CHARGE_WITH_SWISS_VAT`, `VAT_PURCHASE_CODE_ON_REVENUE` (écritures,
    `vatWarnings` à l'audit) et `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (formulaire), `VAT_DOCUMENT_NOT_CODED` et ses
    raisons ; champs facultatifs `expectedRole` et `actualRole` de `details.rejected` ; valeur neuve
    `cancelBlockedBy = "VAT_PERIOD_FILED"` (les champs `cancellable`, `cancelBlockedBy`, `cancelBlockedLabel` existaient).
  - *Ruptures, ou corrections d'un comportement contraire au contrat* : `400 VAT_CODE_REQUIRED` à la validation d'une
    ligne sans code (année assujettie en méthode effective ; factures et factures fournisseur) ; `400
    VAT_SALE_CODE_EXPECTED` ; `400 PRICE_TYPE_NOT_SERVED` (`gross`) ; taux d'une ligne codée recalculé depuis le code ;
    `PUT /products` sans `vatCodeId` efface le code, et un `PUT` de brouillon ou d'article qui ne change que le code ou le
    type de prix est désormais enregistré (il rendait `200` sans rien écrire) ; refus neufs `400
    INVOICE_LINE_PRODUCT_NOT_FOUND`, `400 CONTACT_VAT_NUMBER_INVALID`, `400 SUPPLIER_LINE_VAT_NOT_ALLOWED`, `400
    SUPPLIER_LINE_VAT_NOT_BELOW_GROSS`, `400 SUPPLIER_LINE_VAT_CODE_KIND`, `400 VAT_ACQUISITION_RATE_MISSING`, `400
    SUPPLIER_VAT_ACCOUNT_INVALID` (compte d'impôt préalable, ou de TVA due pour une acquisition, sans le rôle attendu,
    à la validation d'une facture fournisseur ; son absence pour une acquisition rend `400 CONFIGURATION_REQUIRED`) ;
    à la validation d'une facture et d'une facture fournisseur, `400 VAT_CODE_NOT_REGISTERED`, `400
    VAT_CODE_NOT_VALID_FOR_METHOD` et `400 VAT_BASE_LINE_ON_VAT_ACCOUNT` sur les lignes codées ; `400
    VALIDATION_ERROR` (`details { line, field }`) pour un champ de codage sur une ligne non chiffrée ou un champ de
    ligne fournisseur hors de sa forme ;
    `VAT_CODE_NOT_FOUND` et `VAT_CODE_INACTIVE` aussi sur les factures, les articles et les factures fournisseur, `409 VAT_CODE_IN_USE` aussi pour
    un code posé sur un article ou une ligne de facture, d'avoir ou de facture fournisseur ; facture fournisseur : taux
    contrôlé à la date (`400 VAT_RATE_NOT_VALID_AT_DATE`) à la saisie, à la complétion d'une pièce importée et à la
    validation d'un brouillon, `lineTotal` net ou brut selon `pricesIncludeVat`, `AMOUNT_MISMATCH` de la complétion
    jugé sur le brut des lignes résolues ; à la validation d'une facture codée
    qui porte de la TVA, `400 DESIGNATED_ACCOUNT_WRONG_TYPE` si le compte de TVA due ne porte pas le rôle `VatPayable`
    (`expectedRole`, `actualRole` ; le message conseille de désigner un compte de passif qui porte ce rôle ou de lui
    rendre ce rôle), et `400 INVOICE_LINES_DO_NOT_FIT_PDF` pour une facture codée que l'ancienne mise en
    page aurait acceptée (pied complet, mentions) ; totaux des pièces neuves arrondis par taux (un centime d'écart
    possible) ; une ligne de TVA par code dans l'écriture ; avoir et solde : TVA corrigée sur le compte de la vente
    (`409 SALE_VAT_NOT_FOUND`), le solde ne rend plus `DESIGNATED_ACCOUNT_WRONG_TYPE`, `CONFIGURATION_REQUIRED` pour la
    TVA due ni `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`role: vat_payable`), un compte de TVA de la vente archivé y
    rend `INACTIVE_OR_INVALID_ACCOUNTS`, l'avoir n'exige plus de réglage *TVA due* ; `409 VAT_PERIOD_FILED` pour un avoir
    ou un solde codé d'une période déposée et pour l'annulation d'une écriture codée qui y tombe (règlement ou solde
    d'une facture client, dé-rapprochement, paiement ou facture fournisseur) ; l'avoir et le solde d'une vente portant
    un code d'achat ou d'acquisition ne le recopient plus et s'écrivent sans code (`VAT_DOCUMENT_NOT_CODED`, raison
    `purchase_code_on_sale`) ; `GET /vat-codes/proposal` (sans contexte) et `POST /journal-entries/vat-assistant`
    rendent `null` au lieu du code sans impôt préalable au taux de la dette fiscale nette et au taux forfaitaire ; le
    rappel d'une facture validée dont la facture se rend ne rend plus `400 INVOICE_TOO_MANY_LINES_FOR_PDF` faute de
    place — ce refus reste rendu au-delà de neuf lignes, pour une pièce validée avant la v0.20.0 ou modifiée entre le
    contrôle et la validation, et `INVOICE_PDF_HEADER_OVERFLOW` vaut encore pour le rappel.
- **Limites** : les documents des années au taux de la dette fiscale nette, au taux forfaitaire ou aux contre-prestations
  reçues ne sont pas encore codés (Epics 86 et 87) : ils s'écrivent comme avant ; les prix se saisissent hors taxe, les
  prix TTC (`gross`) viendront (Epic 88, story 8.3) ; à confirmer : le texte et la langue des mentions de TVA du PDF,
  le Liechtenstein compté comme la Suisse pour l'avertissement du pays, le chiffre 38x des acquisitions.

**Ajouté**

- Les **articles et les lignes de facture** portent un code TVA, proposé par l'article ou le compte, jamais imposé
  (une proposition incompatible avec le taux saisi n'est pas posée) ; la validation écrit des lignes codées que le
  décompte compte directement (#396). Le contact porte un numéro TVA ; la facture fige le pays et le numéro TVA du
  client. À l'écran, le code se choisit sur l'article et sur chaque ligne ; une société non assujettie ne voit pas le
  champ.
- Le **pied** d'une facture ou d'un avoir — au formulaire, à la fiche et au PDF — montre le net, la TVA par taux avec
  sa base et le brut ; les pièces neuves arrondissent la TVA au centime par taux, puis aux 5 centimes.
- Les **avoirs et les soldes** (escompte, perte) d'une facture codée écrivent des lignes codées qui héritent du code et
  du taux de la vente — jamais d'un code d'achat ou d'acquisition — et comptent au décompte de leur période (235, ou le
  chiffre de la vente pour une exportation : 200 et 220). Quand le code ne peut plus être posé (année non servie, code
  désactivé, vente d'avant le codage, code d'achat retouché sur la vente), l'avoir ou le solde s'écrit sans code et
  Kesh le signale. Limite : le solde d'une part sans TVA sur un compte de nature de charge n'est pas reporté
  (avertissement `untaxed_part`).
- Le **PDF** d'une facture et d'un avoir imprime la mention d'exonération, de prestation à l'étranger, d'exclusion ou
  de procédure de déclaration qu'appelle le code d'une ligne (société assujettie à la date), en petit corps sous le
  total, le numéro TVA du client (et son pays s'il est étranger) et celui de la société ; les taux s'écrivent comme à
  l'écran (`8,1 %` en français, `8.1 %` dans les trois autres langues, #2053, 85-9) ; les conditions de paiement s'impriment sur la ligne du total ; une pièce sans
  taux de TVA positif titre son total « Total ». Les PDF figés ne changent pas ; une facture validée jamais
  téléchargée, un rappel et un avoir prennent le format neuf ; une pièce ancienne qui ne tiendrait pas au format neuf
  se rend avec l'ancien récapitulatif.
- **Autoliquidation par le preneur** : un code `PSETRUE` (services à un assujetti de l'UE, chiffre 221) et une case
  sur chaque facture, toujours présente, même pour une société non inscrite, à côté des conditions de paiement. Kesh
  la propose cochée (note « proposée d'après le code et le client ») quand une ligne porte ce code et que le client est
  dans l'Union européenne (ou à Monaco) avec un numéro TVA ; vous la cochez ou la décochez, « Revenir à la proposition »
  la rétablit. Elle est figée à la validation, gardée à la dévalidation, reprise par l'avoir ; cochée, la facture, le
  rappel et l'avoir imprimés portent la mention dans la langue du document. Trois avertissements signalent une case
  cochée pour un client hors de l'UE ou sans numéro, une case décochée malgré le code, une case cochée sur une ligne à
  TVA suisse. Le dialogue d'un code TVA porte l'attribut, actif seulement pour un code de vente sans taux aux chiffres
  220 ou 221.
- Les **factures fournisseur** portent, par ligne, un code TVA et la TVA facturée (écart averti) ; leur convention HT ou
  TTC suit celle de l'année, modifiable sur la pièce ; la validation écrit l'impôt préalable codé, la part non
  déductible, l'impôt sur les acquisitions et la TVA d'importation (#396). La fiche montre net, TVA et brut par ligne et
  le numéro TVA du fournisseur.
- Le jeu suisse compte **trente et un** codes, dont `SANSIP` (achat sans impôt préalable : ni ligne de TVA ni chiffre du
  décompte ; avertissement chez un fournisseur établi hors de Suisse et du Liechtenstein) et `PSETRUE`.
- Un **code d'achat ou d'acquisition sur un compte de produit** est signalé, jamais refusé, à la saisie (écriture,
  assistant, attributs de ligne, recodage, rapprochement), à l'audit et au décompte : ce montant ne sera pas pris en
  compte au chiffre 200, et un code d'acquisition modifie en outre la base des acquisitions (chiffres 382/383).

**Modifié**

- La TVA d'un avoir, d'un escompte ou d'une perte sur débiteur se corrige sur le compte de TVA de **la facture**, même
  si le réglage a changé depuis (#525, #1198).
- Le **rappel** d'une facture validée se rend dès que la facture se rend, même quand elle remplit sa page ; faute de
  place, Kesh resserre le bloc du rappel (déjà réglé, note des frais, conditions à une ligne, puis reste à payer et
  frais à gauche du total) ; le montant dû, l'échéance, les frais et la section de paiement restent toujours. Une pièce
  validée avant la v0.20.0, ou modifiée entre le contrôle et la validation, qui ne tient plus reste refusée, facture
  comme rappel ; le refus vaut aussi au-delà de neuf lignes.
- Le code « sans impôt préalable » n'est plus proposé dans une année au taux de la dette fiscale nette ou au taux
  forfaitaire (saisie, assistant TVA, rapprochement, frais de prestataire, recodage) ; hors inscription, il reste
  proposé.

**Corrigé** — aucune correction d'un comportement publié (le refus d'un compte de TVA due sans le rôle « TVA due »,
neuf dans l'epic, est aux *Ruptures* ci-dessus).

**Sécurité** — aucun changement.

## Décisions du décideur TVA et du mainteneur (rappel, à ne pas reposer)

- Le code TVA est copié sur la ligne ; une diminution hérite du code de la ligne diminuée ; l'ancien chiffre du
  formulaire reste en usage tant qu'il existe ; une contre-passation reprend le taux et le code de l'écriture qu'elle
  annule ; le PDF est dans la langue de la comptabilité (portée : C-0-9).
- Type de prix HT ou TTC par article (2026-12-06), tel que résumé au principe 5 ; l'arrondi des prix TTC est porté
  par la story 8.3 de l'Epic 88.
- Conception générique ; signaler, jamais bloquer, sauf certitude.
- #391 est fermée par l'Epic 83 (décision du mainteneur du 2026-12-06) : l'Epic 85 la cite (`refs`) sans la fermer.

## Choix du kickoff (orchestrateur)

Reportés au registre `_bmad-output/implementation-artifacts/epic-85-choix-autonomes.md` : C-0-1 à C-0-12.
