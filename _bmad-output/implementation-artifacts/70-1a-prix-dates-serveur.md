# Story 70-1a : prix datés et type de produit — la migration, la règle et le serveur

Status: drafted

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md` — décisions **D5** (prix datés, prix de la
période facturée, pour tout produit), **D6** (type de produit, code texte, jamais un `ENUM`), **D8** (changement de
montant daté). Issues : **#1832** (historique daté des prix et type de produit), au service de **#223**.

**Découpage** (2026-12-02, règle de splitting préventif) : la 70-1 touchait six modules ; elle se scinde en
**70-1a** (cette fiche : schéma, règle, dépôt, import d'une sauvegarde, routes) et **70-1b** (écran du catalogue, prix
repris à la date de la facture, manuel de l'utilisateur, recette visuelle, E2E de l'écran). La 70-1a ne change aucun
écran.

## Story

En tant que comptable qui facture des loyers et des prestations dont le prix change à date fixe,
je veux que chaque produit porte un **historique de prix datés** et un **type**, et que Kesh sache dire le prix
**en vigueur à une date**,
afin que la facture d'une période reçoive le prix de cette période — et qu'une facture déjà émise ne change jamais.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core` (type de produit, règle du prix à une date), `kesh-db` (migration, entité, dépôt, sauvegarde,
rejeu après import, squash de test), `kesh-api` (routes, export global, erreurs), `kesh-i18n` (libellés des types,
messages d'erreur, libellés d'audit, dans les quatre locales). Aucun domaine du frontend.

## Le code actuel (lu à `9beced673`, `main` = `34e48cb25`)

- **Table `products`** (`20260415000001_products.sql`) : `unit_price DECIMAL(19,4) NOT NULL` (0 ≤ prix ≤ 1e9),
  `vat_rate DECIMAL(5,2)`, `active`, `version` (verrou optimiste), `UNIQUE (company_id, name)` ; puis
  `default_revenue_account_id` (`20260804000001`, DDL seul). Aucun type, aucune date de prix.
- **Entité** `crates/kesh-db/src/entities/product.rs` : `Product`, `NewProduct`, `ProductUpdate` (PUT
  **full-replace**, D5 de la 16-2a).
- **Dépôt** `crates/kesh-db/src/repositories/products.rs` (1553 lignes) : `create` (l. 172), `find_by_id` (l. 233),
  `list_by_company_paginated` (l. 247), `update` (l. 302, verrou optimiste, no-op KF-004 l. 291), `archive` (l. 427),
  `list_all_by_company` (l. 511, pour l'export). Listes de colonnes explicites (`COLUMNS`, l. 23 et 33), aucun
  `SELECT *`. Audit atomique (`audit_log::insert_in_tx`, entité `product`, actions `product.created`,
  `product.updated`, `product.archived`).
- **Routes** `crates/kesh-api/src/routes/products.rs` (647 lignes) : `list_products` (l. 235, `ListProductsQuery`
  l. 48 : `search`, `includeArchived`, `sortBy` dont `UnitPrice`, `sortDirection`, `limit`, `offset`), `get_product`
  (l. 291), `create_product` (l. 380), `update_product` (l. 408), `archive_product` (l. 507) ; `validate_common`
  borne le prix (≥ 0, quatre décimales, ≤ 1e9). Enregistrées dans `crates/kesh-api/src/lib.rs` : mutations sous
  `comptable_routes` (l. 750 à 757), lectures sous les routes authentifiées (l. 1310-1311).
- **Une ligne de facture ne référence pas le produit** : `invoice_lines` (`20260416000001_invoices.sql`) porte sa
  propre copie `unit_price DECIMAL(19,4)`, `vat_rate`, `revenue_account_id`, **sans colonne `product_id`**. Le
  frontend recopie l'article dans la ligne au choix (`InvoiceForm.svelte`, `onProductSelect`, l. 525). C'est ce qui
  garantit déjà qu'**une facture émise ne change pas** quand le catalogue change ; cette story le **verrouille par un
  test**, elle ne le crée pas.
- **Sauvegarde** : `products` est dans `TABLES_TO_TRUNCATE` (`crates/kesh-db/src/backup.rs`, l. 121) ; l'import exige
  l'égalité des inventaires de tables, sauf les absences admises `ABSENCES_ADMISES_EPIC_37` (l. 170 ;
  `table_absente_admise`, l. 243 ; appliquée par `kesh-api/src/admin_backup/import.rs`, l. 251).
- **Rejeu après import** : `POST_RESTORE_BACKFILLS` et `EXEMPT_MIGRATIONS` (`crates/kesh-db/src/post_restore.rs`,
  l. 210 et 425) ; gardes `every_data_backfill_migration_is_triaged`, `registry_entries_are_within_import_window`,
  `class_b_sentinel_column_is_added_by_its_own_migration`.
- **Export global** : `TABLES_EXPORTEES` / `TABLES_HORS_EXPORT` (`crates/kesh-api/src/exports/global.rs`, l. 122 et
  175, garde `export_couvre_toutes_les_tables`) ; `serialize_products_csv` (`exports/csv_tables.rs`, l. 538).
- **Horloge** : `kesh_core::horloge::Horloge::aujourd_hui` (jour civil à Zurich, `KESH_TEST_INSTANT` pour les tests) ;
  côté API, `crates/kesh-api/src/horloge.rs`.
- **Registre des routes auditées** : `crates/kesh-api/tests/audit_route_registry.rs` (l. 613-615 pour les produits).
- **TVA** : le taux 0,00 (`product-vat-exempt`) est semé pour chaque société par `20260428000001_vat_rates.sql`.

## Décisions de la fiche (à confirmer en validation ; questions au § Questions)

- **F1 — l'historique fait foi, `products.unit_price` devient un miroir.** Le prix d'un produit à une date se lit
  **toujours** dans `product_prices`, par la règle de `kesh-core` (F2). La colonne `products.unit_price` **reste** —
  la retirer serait une migration breaking (P1, P3) — et le dépôt la tient, dans la même transaction que toute
  écriture de l'historique, égale au **prix de l'entrée la plus récemment datée** (grand `valid_from`). Elle ne sert
  plus qu'au tri `sortBy=UnitPrice`, à l'export CSV de `products` et à un binaire antérieur remis en place après une
  restauration. **Aucun code ne lit `products.unit_price` pour fixer un prix** (garde d'AC-7). Son retrait est une
  migration breaking à planifier plus tard (issue à ouvrir à la clôture, Q2).
- **F2 — la règle du prix en vigueur (D5).** Le prix à la date *d* est celui de l'entrée dont la date de validité est
  **la plus grande parmi celles ≤ *d*** (une entrée datée de *d* s'applique dès *d*). **Avant la première entrée**, le
  premier prix s'applique (Q1) : un produit a toujours un prix, et une facture rattrapée, datée d'avant la création de
  l'article, en reçoit un. Un historique vide est une **violation d'invariant** (500, `tracing::error!`), jamais un
  prix nul.
- **F3 — la date de la reprise.** La migration date la première entrée de chaque produit existant du **jour de sa
  création** (`DATE(created_at)`) ; par F2, cette date ne change aucun prix (le premier prix vaut aussi avant). Un
  produit dont le prix a été modifié avant la migration n'a pas d'historique antérieur : seul le prix courant est repris
  (les factures passées gardent leurs propres prix, F6).
- **F4 — écrire un prix daté.** Trois gestes, tous sous verrou optimiste du **produit** (`version` du produit, qui monte
  d'un) et audités (entité `product`) :
  - **créer un produit** : sa première entrée est datée du **jour de la création** (`Horloge::aujourd_hui`) ;
  - **ajouter un prix daté** (`POST /api/v1/products/{id}/prices`) : date et montant ; une date déjà portée est
    refusée (409, `PRODUCT_PRICE_DATE_TAKEN`) — pour corriger, on retire puis on ajoute ;
  - **retirer un prix daté** (`DELETE /api/v1/products/{id}/prices/{priceId}`) : refusé pour la **dernière entrée**
    (409, `PRODUCT_PRICE_LAST_ENTRY`).
  Un produit **archivé** refuse les deux derniers gestes (comme `update`, qui exige `active = TRUE`). Les dates sont
  libres, passées comme futures : annoncer une hausse au 1er avril se fait en décembre.
- **F5 — le `PUT` d'un produit garde son contrat.** `unitPrice` y reste obligatoire (aucune rupture de l'API v1). S'il
  diffère du prix en vigueur **aujourd'hui**, le dépôt écrit une entrée **datée d'aujourd'hui** (ou remplace celle du
  jour, s'il y en a une) : c'est le sens qu'avait déjà le geste — « le prix change à partir de maintenant » —, sans
  réécrire le passé. S'il est égal, rien ne change (le no-op KF-004 compare le prix **en vigueur aujourd'hui**, non le
  miroir). Écrit à `docs/api-external.md`.
- **F6 — une facture émise ne change jamais.** Aucune ligne de facture, d'avoir ou de rappel ne référence le produit
  (constat ci-dessus) ; aucun geste de cette story ne relit un produit pour une facture existante. Les **brouillons**
  non plus ne changent pas : le prix est recopié à la saisie de la ligne (70-1b). Verrouillé par l'AC-9.
- **F7 — le type de produit (D6).** Liste **fixe, tenue dans le code** (`kesh-core`, `ProductType`) : `goods`
  (marchandise), `service`, `rent` (loyer), `subscription` (abonnement), `membership` (cotisation), `other` (autre).
  Stocké en `VARCHAR(32)` **sans `ENUM` ni `CHECK` de liste** : un type neuf est une release `c`, sans migration. Les
  produits existants migrent en `other`, sans deviner. Kesh refuse à l'écriture un code inconnu (400,
  `PRODUCT_TYPE_UNKNOWN`) ; **à la lecture**, un code inconnu (écrit par une version plus récente, puis retour en
  arrière) passe **tel quel**, sans erreur, et se lit « autre » à l'écran (70-1b). Valeur proposée portée par le type
  dans cette story : la **TVA à 0 %** pour `rent` (art. 21 LTVA, loyer exclu sauf option) — une **proposition** au
  formulaire (70-1b), jamais une valeur imposée ni recopiée d'office. Le compte de produit proposé par type attend Q3.
- **F8 — la liste des produits dit le prix à une date.** `GET /api/v1/products` gagne le paramètre facultatif
  `priceDate=AAAA-MM-JJ` : chaque `unitPrice` y est le prix **en vigueur à cette date** (F2) ; sans lui, à la date du
  jour. La réponse gagne `priceDate` (la date appliquée), `productType`, et ne change rien d'autre : un ajout, sans
  rupture. `GET /api/v1/products/{id}` fait de même. L'historique se lit par `GET /api/v1/products/{id}/prices`
  (trié par date croissante). Les types se lisent par `GET /api/v1/product-types` (code et TVA proposée), pour que le
  frontend n'en tienne pas une seconde liste.

## Critères d'acceptation

1. **Migration** `crates/kesh-db/migrations/<horodatage>_product_prices.sql`, horodatage **strictement postérieur à
   toute migration de `main` et des branches d'epic ouvertes** à la reprise qui précède le développement (proposé :
   `20261202000001` ; la plus récente de `main` est `20261120000003_stripe_import.sql` ; contrôle au T0, résultat au
   Change Log). Contenu, dans cet ordre :
   - `CREATE TABLE product_prices` : `id BIGINT AUTO_INCREMENT`, `product_id BIGINT NOT NULL` (FK vers `products(id)`
     `ON DELETE RESTRICT`), `valid_from DATE NOT NULL`, `unit_price DECIMAL(19,4) NOT NULL`, `created_at DATETIME(3)
     NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` ; `UNIQUE (product_id, valid_from)` ; `CHECK (unit_price >= 0)`,
     `CHECK (unit_price <= 1000000000)` (les bornes de `products`) ; `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
     COLLATE=utf8mb4_unicode_ci` (obligatoire, cf. en-tête de `20260415000001`) ;
   - `ALTER TABLE products ADD COLUMN product_type VARCHAR(32) NOT NULL DEFAULT 'other'` et
     `CHECK (CHAR_LENGTH(TRIM(product_type)) > 0)` — **aucun `ENUM`, aucun `CHECK` de liste** (F7) ;
   - la reprise : `INSERT INTO product_prices (product_id, valid_from, unit_price) SELECT id, DATE(created_at),
     unit_price FROM products;` (F3).
   En-tête : objet, F1/F3/F7 en une phrase chacune, verdict **non breaking** (P1 : ajouts seuls, aucune colonne lue
   retirée ni retypée ; un binaire antérieur lit et écrit `products` comme avant, `product_type` prenant son défaut),
   donc **pas de bump** de `kesh_version_min_required` (reste 0.17.6) ni de bump Cargo lié (P2, P2-bis) ; P3 sans
   objet (aucun `DROP`, `RENAME`, `MODIFY`, `CHANGE`) ; le triage P7 (AC-4) ; et **le SQL qui défait la migration**
   (`DROP TABLE product_prices;`, retrait du `CHECK` et de la colonne `product_type`, `DELETE FROM _sqlx_migrations
   WHERE version = …;`), sur le patron de `20261118000002_invoice_line_types.sql`. Rappel de l'en-tête : DDL non
   transactionnel sous MariaDB — si l'`INSERT` échoue après le DDL, la reprise se fait par ce SQL, puis un nouveau
   démarrage.
2. **P5** — ligne de la migration à `docs/migrations-idempotence-audit.md`, verdict **`tracked-by-sqlx`** (un `CREATE
   TABLE` sans `IF NOT EXISTS` et un `INSERT … SELECT` ne se rejouent pas sans dommage : seule la table de suivi de
   sqlx les protège), justification écrite ; l'en-tête `## Table d'audit (N migrations)`, la ligne `Total` et les
   trois compteurs de partition **recomptés depuis la source** (`ls crates/kesh-db/migrations/*.sql | wc -l` ;
   `grep -c '^| \`20' docs/migrations-idempotence-audit.md`) — 100 si aucune autre migration n'entre avant.
3. **P6** — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` lancé, chaque site inspecté et listé au
   Change Log. Sites connus à `9beced673` : `crates/kesh-db/tests/migrations_upgrade_path.rs` (compte en dur
   `total == 99` l. 143 et fenêtre `total - 65` l. 245, frontière figée à **34** : passent à **100** et **`total -
   66`** du même pas, une ligne de plus à la généalogie du commentaire), `crates/kesh-api/tests/sauvegarde_avant_migration.rs`
   (l. 28, 43), `crates/kesh-api/src/pre_upgrade_backup/tests.rs` (l. 187, 194, 509), et les tests de backfill de
   `crates/kesh-db/tests/` qui passent par `migrations_before(…)` (résolus par version, sans effet). **Bases
   partielles** : un test qui monte une base partielle puis lit `products` par les listes de colonnes du dépôt
   **avant** `MIGRATOR.run()` rougirait (`Unknown column product_type`) : inventaire refait au T0, chaque site résolu.
   `migrations_upgrade_path.rs` est **étendu** : des produits semés avant la migration (dont un modifié, version 2)
   ressortent avec `product_type = 'other'` et **une** entrée chacun, au prix courant, datée de `DATE(created_at)`.
4. **P7** — la migration écrit des données : entrée au registre **`POST_RESTORE_BACKFILLS`**, **classe B**, sentinelle
   `("products", "product_type")` — valide parce que la colonne est ajoutée **par le même fichier** que l'`INSERT`
   (`class_b_sentinel_column_is_added_by_its_own_migration` vert). Le SQL rejoué,
   `crates/kesh-db/src/post_restore/<version>_product_prices.sql`, ne crée que les entrées **manquantes** (`INSERT …
   SELECT … FROM products p WHERE NOT EXISTS (SELECT 1 FROM product_prices pp WHERE pp.product_id = p.id)`) ; la
   classe B est **déclarée** par la justification écrite à l'entrée, non déduite du `NOT EXISTS` (CLAUDE.md, P7). Pour
   que l'entrée soit **dans la fenêtre d'import** (`registry_entries_are_within_import_window`), la table neuve est
   inscrite aux **absences admises** (AC-5) — sans quoi elle refermerait la fenêtre et le registre devrait sortir aussi
   `20261106000001`. `every_data_backfill_migration_is_triaged` vert.
5. **Une sauvegarde de la v0.22.0 reste importable** (production : Guy garde ses `.keshbackup`). `product_prices` entre
   dans `TABLES_TO_TRUNCATE` **avant `products`** (enfant, `RESTRICT`), avec son commentaire ; elle est vidée à la
   remise à zéro (absente de `RESET_PRESERVED_TABLES` ; `reset_partition_is_guarded_by_the_schema` vert). Les
   absences admises gagnent `Absence::Table("product_prices")` et `Absence::Colonne("products", "product_type")`
   (migration de cette story ; le nom `ABSENCES_ADMISES_EPIC_37` est gardé, un commentaire « Story 70-1a » ouvre le
   bloc ; renommer est hors périmètre). Test d'intégration (`crates/kesh-api/tests/admin_full_import_e2e.rs` ou
   voisin) : une sauvegarde **sans** la table ni la colonne, portant deux produits, s'importe ; après l'import, chaque
   produit a `product_type = 'other'` et **exactement une** entrée, à son prix, datée de son `created_at` ; une
   sauvegarde **avec** la colonne et un historique de deux entrées s'importe sans entrée de plus (classe B :
   `Skipped`).
6. **Squash de test régénéré** (`scripts/regen-test-schema.sh`), jamais édité ; `test_schema_guard` vert.
7. **Règle du prix à une date (F2), dans `kesh-core`** (zéro I/O) : un module `products` (ou `pricing`) expose
   `ProductType` (F7 : `code()`, `from_code()`, `ALL`, `proposed_vat_rate()`) et une fonction pure
   `price_at(history: &[DatedPrice], date: NaiveDate) -> Option<Decimal>` — `None` pour un historique vide seulement ;
   l'ordre de l'entrée n'importe pas. Tests unitaires : date avant la première entrée (premier prix), date égale à une
   entrée (cette entrée), date entre deux entrées (la précédente), date après la dernière (la dernière), entrées
   données dans le désordre, historique vide (`None`). **Garde du miroir** : un `grep` dans un test (`kesh-db` ou
   `kesh-api`) échoue si un fichier de production hors du dépôt des produits et de l'export lit `products.unit_price`
   ou `p.unit_price` d'un `Product` pour fixer un prix — liste des sites autorisés écrite dans le test, **inventaire
   des sites non résolus** au Change Log (CLAUDE.md, § Inventorier les sites NON RÉSOLUS).
8. **Dépôt** (`repositories/products.rs`, nouvelle entité `entities/product_price.rs`) :
   - `create` écrit le produit, puis sa première entrée datée du jour passé par l'appelant (l'API passe
     `Horloge::aujourd_hui`), dans la même transaction, et le miroir ;
   - `add_price(pool, user_id, company_id, product_id, version, valid_from, unit_price)` et
     `remove_price(pool, user_id, company_id, product_id, version, price_id)` : verrou optimiste sur le produit,
     produit actif exigé, `version` du produit + 1, miroir recalculé (F1), audit atomique (`product.price_added`,
     `product.price_removed`, détails `{ validFrom, unitPrice }`, libellés ajoutés à `audit_labels.rs` et aux quatre
     catalogues) ; dernière entrée non retirable ; date déjà portée refusée ; toute requête **scopée par
     `company_id`** (jointure sur `products`) ;
   - `list_prices(pool, company_id, product_id)` ; `prices_for(pool, company_id, &[product_id])` en **une** requête
     pour une page de liste (pas de N+1) ;
   - `update` (F5) : entrée du jour si le prix diffère du prix en vigueur aujourd'hui ; no-op KF-004 sur ce même prix ;
   - `test_fixtures.rs` (l. 560) et tout semis de production qui écrit `products` en SQL brut écrivent aussi la
     première entrée ; les tests qui semment des produits en SQL brut (`exports_global_e2e.rs`,
     `accounts_parent_guard_e2e.rs`, `currency_settings_repository.rs`, `account_currency_repository.rs`, et ceux
     que le T0 trouvera) sont inventoriés : ceux qui passent ensuite par une lecture de prix sont complétés.
9. **Une facture émise ne change jamais (F6) — test de non-régression** (`crates/kesh-api/tests/products_dated_prices_e2e.rs`) :
   un produit à 100.00 ; une facture **validée** et un **brouillon**, chacun avec une ligne à 100.00 datée du
   2027-01-15 ; puis un prix de 200.00 daté du 2027-01-01 (rétroactif) et un autre au 2027-02-01. Relus : lignes,
   totaux, écriture comptable et PDF figé (`issued_invoice_pdf`, octets identiques) de la facture validée **inchangés** ;
   lignes du brouillon **inchangées**. Ce test est **vert dès l'origine** (la propriété est structurelle) : il est
   écrit comme garde, et sa mutation (AC-12, M9) prouve qu'il mord.
10. **Routes** (`routes/products.rs`, `lib.rs`), sous les mêmes gardes de rôle que leurs voisines (écritures sous
    `comptable_routes` avant son `route_layer` ; lectures sous les routes authentifiées) :
    - `GET /api/v1/products?priceDate=` et `GET /api/v1/products/{id}?priceDate=` (F8) ; `priceDate` illisible → 400
      (`VALIDATION_ERROR`, message nommant le paramètre) ;
    - `GET /api/v1/products/{id}/prices` ; `POST /api/v1/products/{id}/prices` (`{ validFrom, unitPrice, version }`,
      prix validé par `validate_common`, mêmes bornes) → 201 avec le produit relu ; `DELETE
      /api/v1/products/{id}/prices/{priceId}?version=` → 200 avec le produit relu ;
    - `GET /api/v1/product-types` → `[{ code, proposedVatRate }]`, dans l'ordre de `ProductType::ALL` ;
    - `POST` et `PUT /api/v1/products` gagnent `productType` **facultatif** (défaut `other` à la création ; absent au
      `PUT` = inchangé, pour ne pas rompre un client v1 qui ne le connaît pas) ; code inconnu → 400
      `PRODUCT_TYPE_UNKNOWN` ;
    - produit d'une autre société → 404 sur chaque route (IDOR, ajouté à `idor_multi_tenant_e2e.rs`) ; produit archivé →
      409 sur ajout et retrait de prix ; `version` périmée → 409 `OPTIMISTIC_LOCK_CONFLICT` ;
    - les nouvelles routes d'écriture inscrites à `audit_route_registry.rs` (`Traced`, `SansEcritureAuJournal`) ;
    - codes d'erreur neufs (`PRODUCT_PRICE_DATE_TAKEN`, `PRODUCT_PRICE_LAST_ENTRY`, `PRODUCT_TYPE_UNKNOWN`) dans
      `errors.rs`, chacun avec son message dans les **quatre** catalogues.
11. **Libellés des types dans les quatre locales** : clés `product-type-<code>` dans `crates/kesh-i18n/locales/{fr-CH,
    de-CH,it-CH,en-CH}/messages.ftl` ; **garde** (test) : chaque code de `ProductType::ALL` a sa clé dans chaque locale
    — elle rougit pour un type ajouté sans libellé (mutation M8).
12. **Test rouge d'abord** : le premier commit de développement porte, **rouge**, `price_at` (AC-7, appel d'une
    fonction absente) et le cas d'API « `GET /products?priceDate=2027-03-01` rend le prix daté du 2027-02-01 » (AC-10) ;
    le hash du commit rouge et la sortie de l'échec au Dev Agent Record.
13. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré **puis touché** — le binaire muté reste
    sinon en cache —, résultat au Dev Agent Record) :
    - M1 `price_at` : `<=` devient `<` (une entrée datée du jour même ignorée) → test « date égale » rouge ;
    - M2 `price_at` rend la dernière entrée quelle que soit la date (lecture du miroir) → test « date entre deux » rouge ;
    - M3 `price_at` rend `None` avant la première entrée → test « date avant » rouge ;
    - M4 le dépôt n'écrit pas le miroir à l'ajout d'un prix → test du miroir rouge ;
    - M5 le retrait de la dernière entrée est permis → test 409 rouge ;
    - M6 la reprise date les entrées de `CURDATE()` → `migrations_upgrade_path` rouge ;
    - M7 l'entrée du registre `POST_RESTORE_BACKFILLS` retirée → test d'import d'AC-5 rouge (et
      `every_data_backfill_migration_is_triaged`) ;
    - M8 un code de type ajouté à `ProductType::ALL` sans libellé → garde d'AC-11 rouge ;
    - M9 une écriture de prix qui réécrit les `invoice_lines` des brouillons du produit (par le nom) → AC-9 rouge ;
    - M10 la requête de prix sans filtre `company_id` → test IDOR rouge ;
    - M11 F5 : l'entrée du `PUT` datée de `created_at` au lieu d'aujourd'hui (horloge fixe) → test rouge.
14. **Documentation** : `docs/api-external.md` (routes neuves, `priceDate`, `productType`, sens du `PUT` sur
    `unitPrice` — F5 —, codes d'erreur) ; manuel d'administration FR (`docs/manual/fr/admin-manual.tex`, section des
    sauvegardes) : une sauvegarde antérieure s'importe, chaque article y reçoit son prix comme premier prix daté et le
    type « autre » ; **toute règle visible de l'intégrateur est écrite** (règle du Project Lead du 2026-12-01 : F2 et
    la règle d'avant la première entrée, F4 et ses deux refus, F5, F7). Le manuel de l'utilisateur est à la 70-1b.
    Les PDF ne se commitent pas (CLAUDE.md, § Fusions et fichiers communs). DE, IT, EN : à la story de solde ou sur
    décision (Q4).
15. **Gates** : complet (`scripts/test-fast.sh` puis `scripts/gate-ci.sh`) vert au dernier commit de code ; exception
    `kesh-db` : tout patch de migration, de `post_restore.rs` ou du dépôt passe le gate complet même en cours de
    boucle ; frontend (`npm run check`, `test:unit`, `build`) vert — aucun fichier du frontend ne change, mais les types
    de réponse s'enrichissent ; E2E complet en local avant tout `git push` de code (« vert » = les seuls échecs
    attendus, jugés fichier par fichier). **Démarrage sur une base persistante** peuplée par la v0.22.0
    (`scripts/recette-montee.sh`, ou au moins `cargo run` sur `kesh_701` montée par la v0.22.0) : seul ce démarrage
    révèle une migration réécrite (P8).

## Tâches / sous-tâches

- [ ] **T0 — reprise** : `git fetch` ; contrôle de l'horodatage (AC-1) contre `origin/main` et `origin/epic/*` ;
      inventaire P6 et bases partielles (AC-3) ; inventaire des semis SQL de `products` (AC-8) ; Change Log.
- [ ] T1 — tests rouges (AC-12), commit et push de la branche.
- [ ] T2 — `kesh-core` : `ProductType`, `DatedPrice`, `price_at` (AC-7, AC-11 côté codes).
- [ ] T3 — migration, audit P5, P6, squash, `migrations_upgrade_path` (AC-1 à AC-3, AC-6).
- [ ] T4 — sauvegarde et rejeu (AC-4, AC-5).
- [ ] T5 — entité, dépôt, miroir, `update` (AC-8), garde du miroir (AC-7).
- [ ] T6 — routes, erreurs, IDOR, registre d'audit, export global (`product_prices` à `TABLES_EXPORTEES`, sérialiseur
      `product_prices.csv` ; `product_type` dans `products.csv`) (AC-10).
- [ ] T7 — catalogues i18n et garde (AC-11).
- [ ] T8 — test de non-régression des factures émises (AC-9).
- [ ] T9 — mutations (AC-13).
- [ ] T10 — documentation (AC-14), notes de version.
- [ ] T11 — gates, démarrage sur base persistante, E2E (AC-15).

## Dev Notes

### Ressources de la story (travail parallèle, `docs/agents-orchestration.md`)

- Worktree `/home/gcorbaz/devel/kesh-70-1`, branche `story/70-1-produits-types-et-prix-dates` (partie de
  `epic/70-factures-recurrentes`).
- **Port 3701** ; bases **`kesh_701`** (dev, nextest) et **`kesh_e2e_701`** (E2E). L'agent ne redémarre ni ne recrée le
  conteneur MariaDB ; il remet **ses** bases à zéro (`docs/testing.md` § *Base de dev jetable*).
- Gates lourds sous `scripts/mem-guard.sh` et `flock <kesh-gate-logs>/.gate.lock`.

### Stratégie de tests

| Niveau | Fichier | Couvre |
|---|---|---|
| unitaire | `kesh-core` (module des produits) | F2, F7 |
| intégration DB | `kesh-db/src/repositories/products.rs` (tests du module) | F1, F4, F5, miroir, refus |
| migration | `kesh-db/tests/migrations_upgrade_path.rs` | AC-1, AC-3, M6 |
| rejeu | `kesh-db/src/post_restore.rs` (gardes) + `kesh-api/tests/admin_full_import_e2e.rs` | AC-4, AC-5, M7 |
| API | `kesh-api/tests/products_dated_prices_e2e.rs` (neuf), `idor_multi_tenant_e2e.rs` | AC-9, AC-10, M9, M10 |
| i18n | garde des libellés de types | AC-11, M8 |

Pas de Playwright neuf ici (aucun écran) ; l'E2E complet tourne quand même avant chaque push de code.

### Risques

- **Fenêtre d'import** : oublier l'absence admise ferme la fenêtre ; `registry_entries_are_within_import_window`
  rougit alors sur `20261106000001` — c'est le signal, pas un test à « corriger » en déplaçant l'entrée.
- **Deux migrations dans la release** (70-2) : la seconde crée aussi des tables ; même traitement (absences admises)
  ou fenêtre refermée, à décider à sa fiche.
- **Fuseau** : `DATE(created_at)` lit l'heure enregistrée ; #669 (session sans `time_zone`) peut décaler d'un jour une
  création faite près de minuit. Sans effet sur le prix (F2 : le premier prix vaut aussi avant) ; à dire au Change Log.
- **Recouvrement** : l'Epic 71 ne touche ni `products` ni `backup.rs` ; aucune autre branche d'epic ne porte de
  migration au 2026-12-02 (contrôle `git diff --name-only origin/main...origin/epic/<n>`), à refaire au T0.

### Hors périmètre

- Les écrans (70-1b) ; le contrat et sa date de période (70-2) ; le prix propre au contrat (D7, 70-2).
- Le taux de TVA daté : un produit garde un taux, non un historique de taux ; les taux eux-mêmes portent déjà leurs
  dates (`vat_rates.valid_from`, `valid_to`).
- Le retrait de `products.unit_price` (migration breaking, plus tard : Q2).

### References

- [Source: _bmad-output/planning-artifacts/epic-70-factures-recurrentes.md#Décisions du Project Lead (2026-11-29)]
- [Source: crates/kesh-db/migrations/20260415000001_products.sql] ; [Source: crates/kesh-db/migrations/20260804000001_products_default_revenue_account.sql]
- [Source: crates/kesh-db/src/repositories/products.rs] ; [Source: crates/kesh-api/src/routes/products.rs]
- [Source: crates/kesh-db/src/backup.rs#TABLES_TO_TRUNCATE, ABSENCES_ADMISES_EPIC_37]
- [Source: crates/kesh-db/src/post_restore.rs#POST_RESTORE_BACKFILLS, EXEMPT_MIGRATIONS]
- [Source: crates/kesh-db/migrations/20260416000001_invoices.sql] (lignes sans `product_id`)
- [Source: CLAUDE.md#Migration breaking policy] ; [Source: docs/migrations-idempotence-audit.md]

## Questions au Project Lead

*Toutes tranchées le 2026-12-02 : § Décisions du Project Lead (2026-12-02) ci-dessous.*

- **Q1 — avant la première date.** Une facture datée **avant** le premier prix d'un article reçoit ce premier prix
  (F2). Autre choix : la refuser ou laisser le prix vide. Proposition : le premier prix, écrit au manuel. → **DP4**.
- **Q2 — `products.unit_price`.** Gardée comme miroir (F1) pour rester non breaking ; son retrait est une migration
  breaking d'une release ultérieure. Faut-il ouvrir l'issue dès maintenant ? → **DP7** (#1833).
- **Q3 — compte de produit proposé par type (D6).** Les plans comptables diffèrent d'une société à l'autre ; proposer un
  compte par numéro fixe serait fragile. Proposition : pas de compte proposé par type dans la 70-1 (le compte reste
  celui de l'article, ou le défaut de la société) ; à reprendre avec la 70-2 si le contrat en a besoin. → **DP8**.
- **Q4 — manuels DE, IT, EN** : dans cette story, ou à la story de solde ? → **DP9**.
- **Q5 — `PUT` et prix (F5)** : un prix changé par le formulaire ordinaire vaut « à partir d'aujourd'hui ». Le
  confirmez-vous, ou le `PUT` doit-il refuser un prix différent et renvoyer à l'historique ? → **DP5**.

## Décisions du Project Lead (2026-12-02)

Inscrites telles quelles ; numérotées comme dans la consigne du Project Lead (les décisions 1 à 3 sont au fichier
d'epic, D9 à D11).

- **DP4 — Une facture datée avant le premier prix reçoit ce premier prix.** (F2, Q1.)
- **DP5 — Un prix modifié dans la fiche du produit (`PUT /products/{id}`) vaut à partir d'aujourd'hui. Un prix futur ou
  passé se saisit dans la section des prix datés.** (F5, Q5.)
- **DP6 — Changer la date d'une facture en brouillon ne réécrit pas ses lignes, mais un avis propose de reprendre les
  prix en vigueur à la nouvelle date.** C'est la règle « propose, ne crée jamais ». (Écran : 70-1b ; côté serveur, la
  70-1a fournit `GET /api/v1/products?priceDate=` et `GET /api/v1/products/{id}?priceDate=`, qui suffisent.)
- **DP7 — La colonne `products.unit_price` reste.** Son retrait, une migration breaking, est tracé par l'issue
  **#1833**. (F1, Q2.)
- **DP8 — Aucun compte de produits n'est proposé selon le type de produit.** (F7, Q3 ; la mention « compte de produit »
  de D6 au fichier d'epic ne vaut plus.)
- **DP9 — Seul le manuel FR se met à jour dans ces stories** ; les traductions DE, IT et EN viennent plus tard. (Q4.)

## Notes de version

*(À reprendre au CHANGELOG à l'intégration — section « Ajouté » et « Migration ».)*

- ⚠️ **Migration** : cette version ajoute l'historique des prix des articles. **Faites la sauvegarde complète d'avant
  la mise à jour** (base, `.keshbackup`, dossier des documents). Non breaking ; le retour à la version précédente passe
  par cette sauvegarde.
- Chaque article porte désormais un **historique de prix datés** et un **type** (marchandise, service, loyer,
  abonnement, cotisation, autre). À la mise à jour, chaque article garde son prix, daté de sa création, et prend le
  type « autre ».
- API : `GET /api/v1/products?priceDate=AAAA-MM-JJ` rend le prix en vigueur à cette date ; nouvelles routes
  `GET|POST /api/v1/products/{id}/prices`, `DELETE /api/v1/products/{id}/prices/{priceId}`, `GET /api/v1/product-types` ;
  champ `productType`. Un prix modifié par `PUT /api/v1/products/{id}` vaut à partir du jour même.
- Une sauvegarde faite avec une version antérieure reste importable.
- Les factures déjà émises, et les brouillons, ne changent pas.

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted`, sur `9beced673` (epic reprise sur `main` à `34e48cb25`).
  Découpage de la 70-1 en 70-1a et 70-1b (six modules). Validation à venir (P1 complète, jamais ciblée).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
