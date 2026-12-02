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
  `list_by_company_paginated` (l. 247), `update` (l. 302, verrou optimiste, no-op KF-004 l. 292), `archive` (l. 427),
  `list_all_by_company` (l. 511, pour l'export). Listes de colonnes explicites (`COLUMNS` l. 22,
  `FIND_BY_ID_SCOPED_SQL` l. 32 ; `is_no_op_change` l. 292), aucun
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

## Décisions de la fiche (confirmées par DP4 à DP9 ; remédiées à la validation P1 du 2026-12-02)

- **F1 — l'historique fait foi, `products.unit_price` devient un miroir.** Le prix d'un produit à une date se lit
  **toujours** dans `product_prices`, par la règle de `kesh-core` (F2). La colonne `products.unit_price` **reste**
  (DP7) — la retirer serait une migration breaking (P1, P3), tracée par **#1833** — et le dépôt la tient, dans la même
  transaction que toute écriture de l'historique, égale au **prix de l'entrée la plus récemment datée** (grand
  `valid_from`), **recalculée depuis l'historique** après chaque écriture, jamais recopiée d'un corps de requête (AC-8).
  Elle ne sert plus qu'à l'export CSV de `products` (colonne `unit_price` = dernier prix daté, éventuellement futur ;
  écrit à `docs/api-external.md`) ; le tri `sortBy=UnitPrice` se fait sur le **prix en vigueur à `priceDate`**
  (sous-requête sur `product_prices`), pour que la liste trie sur ce qu'elle affiche. **Aucun code ne lit
  `products.unit_price` pour fixer un prix** (garde d'AC-7). Un binaire antérieur ne la relit pas après une
  restauration : il refuse la base (migration inconnue de sqlx) et un `.keshbackup` qui porte `product_prices`.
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
  réécrire le passé (DP5 ; un prix futur ou passé passe par la section des prix datés, F4). S'il est égal, aucune
  entrée n'est écrite (le no-op KF-004 compare le prix **en vigueur aujourd'hui**, non le miroir) ; si un autre champ
  change (nom, compte, type), le produit est écrit **sans** recopier `unitPrice` dans `products.unit_price` : le miroir
  est recalculé depuis l'historique et reste, par exemple, le prix futur déjà annoncé (AC-8, M12). « Aujourd'hui » est
  passé par l'appelant (`Horloge::aujourd_hui`), jamais lu en SQL (`CURDATE`, `DATE(NOW())`) ni par `.date()` (garde
  `date_du_jour_garde.rs`). Écrit à `docs/api-external.md` et au manuel d'administration FR.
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
  formulaire de **création** d'un article seulement (70-1b, DP14), jamais une valeur imposée ni recopiée d'office ; le
  serveur ne l'applique jamais lui-même (ni à la création, ni au `PUT` qui change le type). **Aucun compte de produits n'est proposé selon le
  type** (DP8).
- **F8 — la liste des produits dit le prix à une date.** `GET /api/v1/products` gagne le paramètre facultatif
  `priceDate=AAAA-MM-JJ` : chaque `unitPrice` y est le prix **en vigueur à cette date** (F2) ; sans lui, à la date du
  jour. Chaque élément (`ProductResponse`) gagne `priceDate` (la date **demandée**, ou le jour de Zurich sans
  paramètre — jamais le `valid_from` de l'entrée retenue) et `productType` — **par élément**,
  l'enveloppe générique `ListResponse<T>` reste inchangée — et rien d'autre ne change : un ajout, sans rupture.
  `GET /api/v1/products/{id}` fait de même. Les réponses des écritures (`POST`, `PUT`, archivage, ajout et retrait d'un
  prix) rendent le produit relu **au jour** (`Horloge::aujourd_hui`). `priceDate` et `validFrom` sont **bornés aux
  années 1000 à 9999** par `dates_recues::date_opt` / `dates_recues::date` (garde `dates_recues_garde.rs`), comme
  toute date reçue. **Pour l'avis de DP6** (70-1b), l'écran lit le prix d'un article à la nouvelle date par
  `GET /api/v1/products/{id}?priceDate=`, un appel par article distinct ; la 70-1a ne persiste **pas** l'article dans
  la ligne de facture (aucune colonne `invoice_lines.product_id`, F6) : l'avis porte sur les lignes dont l'écran
  connaît l'article (fiche 70-1b, E2) ; limite assumée et écrite au manuel de l'utilisateur (DP11, option (a)), la
  colonne étant à étudier avec la 70-2. L'historique se lit par `GET /api/v1/products/{id}/prices`
  (trié par date croissante ; chaque entrée `{ id, validFrom, unitPrice }`, l'`id` servant au retrait). Les types se lisent par `GET /api/v1/product-types` (code et TVA proposée), pour que le
  frontend n'en tienne pas une seconde liste.

## Critères d'acceptation

1. **Migration** `crates/kesh-db/migrations/<horodatage>_product_prices.sql`, horodatage **strictement postérieur à
   toute migration de `main` et des branches d'epic ouvertes** à la reprise qui précède le développement (proposé :
   `20261202000001` ; la plus récente de `main` est la `20261120000003` ; contrôle au T0, résultat au
   Change Log). Contenu, dans cet ordre :
   - `CREATE TABLE product_prices` : `id BIGINT AUTO_INCREMENT`, `product_id BIGINT NOT NULL` (FK vers `products(id)`
     `ON DELETE RESTRICT`), `valid_from DATE NOT NULL`, `unit_price DECIMAL(19,4) NOT NULL`, `created_at DATETIME(3)
     NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` ; `UNIQUE (product_id, valid_from)` ; `CHECK (unit_price >= 0)`,
     `CHECK (unit_price <= 1000000000)` (les bornes de `products`) ; `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
     COLLATE=utf8mb4_unicode_ci` (obligatoire, cf. en-tête de `20260415000001`) ;
   - `ALTER TABLE products ADD COLUMN product_type VARCHAR(32) NOT NULL DEFAULT 'other'` et la contrainte **nommée**
     `CONSTRAINT chk_products_product_type_not_empty CHECK (CHAR_LENGTH(TRIM(product_type)) > 0)` — **aucun `ENUM`,
     aucun `CHECK` de liste** (F7) ;
   - la reprise, **gardée dans la migration elle-même** : `INSERT INTO product_prices (product_id, valid_from,
     unit_price) SELECT p.id, DATE(p.created_at), p.unit_price FROM products p WHERE NOT EXISTS (SELECT 1 FROM
     product_prices pp WHERE pp.product_id = p.id);` (F3). Sur la table neuve la garde est sans effet ; elle est là
     parce que le SQL rejoué après import (AC-4) doit être un **sous-texte verbatim** de la migration
     (`extract_statements_are_verbatim_substrings_of_source_migration`, `post_restore.rs` l. 1304), et elle rend la
     reprise rejouable après un échec de l'`INSERT`.
   - **Ni `CREATE TABLE IF NOT EXISTS` ni `ADD COLUMN IF NOT EXISTS`** : `adds_column` (`post_restore.rs`) lit le jeton
     qui suit `ADD COLUMN `, et `absences_admises_epic_37_sont_gardees` (`backup.rs`) cherche `CREATE TABLE
     PRODUCT_PRICES`.
   En-tête : objet, F1/F3/F7 en une phrase chacune, verdict **non breaking** (P1 : ajouts seuls, aucune colonne lue
   retirée ni retypée ; un binaire antérieur lit et écrit `products` comme avant, `product_type` prenant son défaut),
   donc **pas de bump** de `kesh_version_min_required` (reste 0.17.6) ni de bump Cargo lié (P2, P2-bis) ; P3 sans
   objet (aucun `DROP`, `RENAME`, `MODIFY`, `CHANGE`) ; le triage P7 (AC-4) ; et **le SQL qui défait la migration**
   (`DROP TABLE product_prices;`, `ALTER TABLE products DROP CONSTRAINT chk_products_product_type_not_empty, DROP
   COLUMN product_type;`, `DELETE FROM _sqlx_migrations
   WHERE version = …;`), sur le patron de `20261118000002_invoice_line_types.sql`. Rappel de l'en-tête : DDL non
   transactionnel sous MariaDB — si l'`INSERT` échoue après le DDL, la reprise se fait par ce SQL, puis un nouveau
   démarrage.
2. **P5** — ligne de la migration à `docs/migrations-idempotence-audit.md`, verdict **`tracked-by-sqlx`** (le `CREATE
   TABLE` et l'`ADD COLUMN`, sans `IF NOT EXISTS` — AC-1 —, échouent au rejeu : seule la table de suivi de sqlx les
   protège ; l'`INSERT`, lui, est gardé par son `NOT EXISTS`), justification écrite ; l'en-tête `## Table d'audit (N
   migrations)`, la ligne `Total` et les trois compteurs de partition **recomptés depuis la source** (`ls
   crates/kesh-db/migrations/*.sql | wc -l` ; `grep -c '^| \`20' docs/migrations-idempotence-audit.md`) — à la
   validation P1 : 99 et 99, partition 14 `yes` + 85 `tracked-by-sqlx` + 0 `no` ; attendu **100** (14 + 86 + 0) si
   aucune autre migration n'entre avant.
3. **P6** — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` lancé, chaque site inspecté et listé au
   Change Log. Sites connus à `9beced673` : `crates/kesh-db/tests/migrations_upgrade_path.rs` (compte en dur
   `total == 99` l. 142 et fenêtre `total - 65` l. 245, frontière figée à **34** : passent à **100** et **`total -
   66`** du même pas (100 − 66 = 34), une ligne de plus à la généalogie du commentaire ; **greper la valeur** : le
   message l. 49-51, le doc-comment l. 68-69 et les commentaires l. 154-163 portent aussi 65 et 99), `crates/kesh-api/tests/sauvegarde_avant_migration.rs`
   (l. 28, 43), `crates/kesh-api/src/pre_upgrade_backup/tests.rs` (l. 187, 194, 509), et les tests de backfill de
   `crates/kesh-db/tests/` qui passent par `migrations_before(…)` (résolus par version, sans effet). **Bases
   partielles** : un test qui monte une base partielle puis lit `products` par les listes de colonnes du dépôt
   **avant** `MIGRATOR.run()` rougirait (`Unknown column product_type`) : inventaire refait au T0, chaque site résolu.
   `migrations_upgrade_path.rs` est **étendu** : des produits semés avant la migration (dont un modifié, version 2),
   **avec un `created_at` explicite et ancien** (par exemple `2026-03-15 23:59:30`, près de minuit pour sonder #669 —
   sans quoi la mutation M6, `CURDATE()`, rendrait le même jour qu'un `created_at` par défaut et ne mordrait pas),
   ressortent avec `product_type = 'other'` et **une** entrée chacun, au prix courant, datée de `DATE(created_at)`.
4. **P7** — la migration écrit des données : entrée au registre **`POST_RESTORE_BACKFILLS`**, **classe B**, sentinelle
   `("products", "product_type")` — valide parce que la colonne est ajoutée **par le même fichier** que l'`INSERT`
   (`class_b_sentinel_column_is_added_by_its_own_migration` vert). Le SQL rejoué,
   `crates/kesh-db/src/post_restore/<version>_product_prices.sql`, recopie **à l'identique** l'`INSERT` gardé de la
   migration (AC-1), qui ne crée que les entrées **manquantes** ; `extract_statements_are_verbatim_substrings_of_source_migration`
   et `extract_carries_every_write_statement_of_its_source_migration` verts ; la
   classe B est **déclarée** par la justification écrite à l'entrée, non déduite du `NOT EXISTS` (CLAUDE.md, P7). Pour
   que l'entrée soit **dans la fenêtre d'import** (`registry_entries_are_within_import_window`), la table neuve est
   inscrite aux **absences admises** (AC-5) — sans quoi elle refermerait la fenêtre et le registre devrait sortir aussi
   `20261106000001`. `every_data_backfill_migration_is_triaged` vert.
5. **Une sauvegarde de la v0.22.0 reste importable** (production : Guy garde ses `.keshbackup`). `product_prices` entre
   dans `TABLES_TO_TRUNCATE` **avant `products`** (enfant, `RESTRICT`), avec son commentaire ; elle est vidée à la
   remise à zéro (absente de `RESET_PRESERVED_TABLES` ; `reset_partition_is_guarded_by_the_schema` vert). Les
   absences admises gagnent **`Absence::Table("product_prices")` seulement** (le nom `ABSENCES_ADMISES_EPIC_37` est
   gardé, un commentaire « Story 70-1a » ouvre le bloc ; renommer est hors périmètre). **Pas d'`Absence::Colonne`
   pour `products.product_type`** : une colonne `NOT NULL DEFAULT` n'est pas requise dans la source
   (`ColumnConstraint::is_required`, `backup.rs` l. 767), la règle générique tolère déjà son absence (précédent de la
   47-1), et l'entrée ne joue pas sur la fenêtre d'import (seules les tables comptent) ; le compteur `retirees`
   d'`admin_full_import_e2e.rs` (l. 5968, 13) se recompte depuis la source après l'ajout de l'entrée de table. Test
   d'intégration (`crates/kesh-api/tests/admin_full_import_e2e.rs` ou
   voisin) : une sauvegarde **sans** la table ni la colonne, portant deux produits **à `created_at` explicites et
   anciens** (comme AC-3), s'importe ; après l'import, chaque
   produit a `product_type = 'other'` et **exactement une** entrée, à son prix, datée de son `created_at` ; une
   sauvegarde **avec** la colonne et un historique de deux entrées s'importe sans entrée de plus (classe B :
   `Skipped`).
6. **Squash de test régénéré** (`scripts/regen-test-schema.sh`), jamais édité ; `test_schema_guard` vert.
7. **Règle du prix à une date (F2), dans `kesh-core`** (zéro I/O) : un module `products` (ou `pricing`) expose
   `ProductType` (F7 : `code()`, `from_code()`, `ALL`, `proposed_vat_rate()`) et une fonction pure
   `price_at(history: &[DatedPrice], date: NaiveDate) -> Option<Decimal>` — `None` pour un historique vide seulement ;
   l'ordre de l'entrée n'importe pas. Tests unitaires : date avant la première entrée (premier prix), date égale à une
   entrée (cette entrée), date entre deux entrées (la précédente), date après la dernière (la dernière), entrées
   données dans le désordre, historique vide (`None`). **Garde du miroir, structurelle** : le champ de l'entité
   `Product` est **renommé** (`unit_price_mirror`, `#[sqlx(rename = "unit_price")]`), pour que le compilateur désigne
   chaque lecteur — sites connus à la validation P1 : `exports/csv_tables.rs` (l. 538), `routes/products.rs`
   (`ProductResponse::from`, qui passe au prix lu à la date), `repositories/products.rs`, `test_endpoints.rs` ; chacun
   résolu ou autorisé, **inventaire des sites non résolus** au Change Log (CLAUDE.md, § Inventorier les sites NON
   RÉSOLUS). Un `grep` dans un test (`kesh-db` ou `kesh-api`) ne garde plus que le **SQL** de production : aucune
   requête hors du dépôt des produits et de l'export ne lit `unit_price` depuis `products` (un `grep` sur
   `.unit_price` seul confondrait `InvoiceLine.unit_price`).
8. **Dépôt** (`repositories/products.rs`, nouvelle entité `entities/product_price.rs`) :
   - `create` écrit le produit, puis sa première entrée datée du jour passé par l'appelant (l'API passe
     `Horloge::aujourd_hui`), dans la même transaction, et le miroir ;
   - `add_price(pool, user_id, company_id, product_id, version, valid_from, unit_price)` et
     `remove_price(pool, user_id, company_id, product_id, version, price_id)` : verrou optimiste sur le produit,
     produit actif exigé, `version` du produit + 1, miroir recalculé (F1), audit atomique (`product.price_added`,
     `product.price_removed`, détails `{ validFrom, unitPrice }`, libellés ajoutés à `audit_labels.rs` et aux quatre
     catalogues) ; dernière entrée non retirable ; date déjà portée refusée ; toute requête **scopée par
     `company_id`** (jointure sur `products`) **et**, pour le retrait, par le produit de la route : `WHERE pp.id = ? AND
     pp.product_id = ? AND p.company_id = ?` — un `priceId` d'un **autre** produit de la même société rend 404 ;
   - `list_prices(pool, company_id, product_id)` ; `prices_for(pool, company_id, &[product_id])` en **une** requête
     pour une page de liste (pas de N+1) ;
   - `update(…, today: NaiveDate)` (F5, DP5) : `today` passé par l'appelant (`state.horloge.aujourd_hui()`) ; entrée
     du jour si le prix diffère du prix en vigueur `today` ; no-op KF-004 sur ce même prix ; l'`UPDATE products` (l.
     330-345 environ, qui écrit aujourd'hui `unit_price = changes.unit_price`) **n'écrit plus le corps de la requête
     dans `unit_price`** : le miroir est recalculé depuis l'historique après l'écriture éventuelle. Test nommé
     `update_garde_le_miroir_sur_le_prix_futur` : un prix futur existe, un `PUT` qui ne change que le nom laisse le
     miroir au prix futur (mutation M12) ;
   - **aucun** `CURDATE(`, `DATE(NOW(`, ni `.date()` dans le dépôt des produits (garde `date_du_jour_garde.rs`) ;
   - `cleanup_test_products` (`repositories/products.rs`, l. 558, `DELETE FROM products … .ok()`) supprime d'abord les
     prix du produit : sinon la FK `RESTRICT` le fait échouer **en silence** et pollue les tests suivants
     (`UNIQUE (company_id, name)`) ; même contrôle pour tout nettoyage de test qui supprime des `products` ;
   - `test_fixtures.rs` (l. 560) et tout semis de production qui écrit `products` en SQL brut écrivent aussi la
     première entrée ; les tests qui semment des produits en SQL brut (`exports_global_e2e.rs`,
     `accounts_parent_guard_e2e.rs`, `currency_settings_repository.rs`, `account_currency_repository.rs`, et ceux
     que le T0 trouvera) sont inventoriés : ceux qui passent ensuite par une lecture de prix sont complétés.
9. **Une facture émise ne change jamais (F6) — test de non-régression** (`crates/kesh-api/tests/products_dated_prices_e2e.rs`) :
   un produit à 100.00 ; une facture **validée** et un **brouillon**, chacun avec une ligne à 100.00 datée du
   2027-01-15 ; puis un prix de 200.00 daté du 2027-01-01 (rétroactif) et un autre au 2027-02-01. Relus : lignes,
   totaux, écriture comptable et PDF figé (`issued_invoice_pdf`, octets identiques) de la facture validée **inchangés** ;
   lignes du brouillon **inchangées**. Le PDF n'est figé qu'au **premier** téléchargement (`routes/issued_invoice_pdf.rs`,
   `get_or_freeze`) : le test le télécharge **avant** les prix datés et **après**, et compare les octets. La ligne du
   brouillon porte pour description le **nom** du produit (sans quoi M9, qui réécrit « par le nom », ne mordrait
   pas). Les dates de 2027 supposent un exercice 2027 ouvert pour la validation : le test le crée. Ce test est **vert
   dès l'origine** (la propriété est structurelle) : il est écrit comme garde, et sa mutation (AC-13, M9) prouve
   qu'il mord.
10. **Routes** (`routes/products.rs`, `lib.rs`), sous les mêmes gardes de rôle que leurs voisines (écritures sous
    `comptable_routes` avant son `route_layer` ; lectures sous les routes authentifiées) :
    - `GET /api/v1/products?priceDate=` et `GET /api/v1/products/{id}?priceDate=` (F8) ; `priceDate` en
      `deserialize_with = "dates_recues::date_opt"` avec `default` ; illisible ou hors des années 1000 à 9999 → 400
      (message nommant le paramètre) ;
    - `GET /api/v1/products/{id}/prices` ; `POST /api/v1/products/{id}/prices` (`{ validFrom, unitPrice, version }`,
      `validFrom` en `deserialize_with = "dates_recues::date"` — hors plage : 422 —, prix validé par `validate_common`,
      mêmes bornes) → 201 avec le produit relu au jour ; `DELETE /api/v1/products/{id}/prices/{priceId}?version=` →
      200 avec le produit relu au jour ; `priceId` d'un autre produit de la société, ou inexistant → 404 ;
    - `dates_recues_garde.rs` vert ; un test par champ daté neuf à `dates_bornes_e2e.rs` (les valeurs `HORS_PLAGE` et
      un témoin dans la plage) ;
    - `GET /api/v1/product-types` → `[{ code, proposedVatRate }]`, dans l'ordre de `ProductType::ALL` ;
    - `POST` et `PUT /api/v1/products` gagnent `productType` **facultatif** (défaut `other` à la création ; absent au
      `PUT` = inchangé, pour ne pas rompre un client v1 qui ne le connaît pas) ; code inconnu → 400
      `PRODUCT_TYPE_UNKNOWN` ;
    - produit d'une autre société → 404 sur chaque route (IDOR, ajouté à `idor_multi_tenant_e2e.rs`) ; produit archivé →
      409 `ILLEGAL_STATE_TRANSITION` (code existant) sur ajout et retrait de prix ; `version` périmée → 409
      `OPTIMISTIC_LOCK_CONFLICT` ; `version` absente → 400 ;
    - `sortBy=UnitPrice` trie sur le prix en vigueur à `priceDate` (F1) ;
    - les nouvelles routes d'écriture inscrites à `audit_route_registry.rs` ; **compteurs à recompter depuis la
      source** (valeurs lues à la validation P1) : `LIB_ROUTES.len()` 167 (l. 1212) et le registre 171 (l. 1324),
      chacun + 2, avec la généalogie de leurs messages ; la partition du registre ; et la phrase du manuel
      d'administration FR que `le_manuel_dit_le_compte_du_registre` relit (`admin-manual.tex` l. 3699 : « 159 des 167
      routes à verbe mutant » et « 159 + 4 + 4 = 167 ») ;
    - export global : `product_prices` à `TABLES_EXPORTEES`, sérialiseur `product_prices.csv`, `product_type` **ajoutée
      en fin** de `products.csv` (pas au milieu, pour ne pas décaler les colonnes d'un client) ; compteurs à recompter :
      `admin_full_export_e2e.rs` l. 281-282 (`data_count, 45`, et son message) et le doc-comment de `exports/global.rs`
      (l. 172, « les 45 tables ») ;
    - codes d'erreur neufs (`PRODUCT_PRICE_DATE_TAKEN`, `PRODUCT_PRICE_LAST_ENTRY`, `PRODUCT_TYPE_UNKNOWN`) dans
      `errors.rs`, chacun avec son message dans les **quatre** catalogues.
11. **Libellés des types dans les quatre locales** : clés `product-type-<code>` dans `crates/kesh-i18n/locales/{fr-CH,
    de-CH,it-CH,en-CH}/messages.ftl` ; **garde** (test) : chaque code de `ProductType::ALL` a sa clé dans chaque locale
    — elle rougit pour un type ajouté sans libellé (mutation M8). Les replis Rust des messages neufs égalent la valeur
    fr-CH (G9 de `crates/kesh-api/tests/textes_coherents.rs`) ; les clés suivent la règle de préfixe de
    `npm run lint-i18n-ownership`.
12. **Test rouge d'abord** : le premier commit de développement porte, **rouge à l'exécution** (non à la compilation,
    qui casserait tout le workspace), les tests de `price_at` (AC-7) contre un **squelette** qui rend `None`, et le cas
    d'API « `GET /products?priceDate=2027-03-01` rend le prix daté du 2027-02-01 » (AC-10) ;
    le hash du commit rouge et la sortie de l'échec au Dev Agent Record.
13. **Mutations** (chacune appliquée, test rouge constaté, fichier restauré **puis touché** — le binaire muté reste
    sinon en cache —, résultat au Dev Agent Record) :
    - M1 `price_at` : `<=` devient `<` (une entrée datée du jour même ignorée) → test « date égale » rouge ;
    - M2 `price_at` rend la dernière entrée quelle que soit la date (lecture du miroir) → test « date entre deux » rouge ;
    - M3 `price_at` rend `None` avant la première entrée → test « date avant » rouge ;
    - M4 le dépôt n'écrit pas le miroir à l'ajout d'un prix → `add_price_recalcule_le_miroir` (tests du dépôt) rouge ;
    - M5 le retrait de la dernière entrée est permis → `remove_price_refuse_la_derniere_entree` (dépôt) et le cas 409
      `PRODUCT_PRICE_LAST_ENTRY` de `products_dated_prices_e2e.rs` rouges ;
    - M6 la reprise date les entrées de `CURDATE()` → `migrations_upgrade_path` rouge ;
    - M7 l'entrée du registre `POST_RESTORE_BACKFILLS` retirée → test d'import d'AC-5 rouge (et
      `every_data_backfill_migration_is_triaged`) ;
    - M8 un code de type ajouté à `ProductType::ALL` sans libellé → garde d'AC-11 rouge ;
    - M9 une écriture de prix qui réécrit les `invoice_lines` des brouillons du produit (par le nom) → AC-9 rouge ;
    - M10 la requête de prix sans filtre `company_id` → cas des prix de `idor_multi_tenant_e2e.rs` rouge ; M10b le
      retrait sans filtre `pp.product_id` → cas « `priceId` d'un autre produit de la société » (404) de
      `products_dated_prices_e2e.rs` rouge ;
    - M11 F5 : l'entrée du `PUT` datée de `created_at` au lieu d'aujourd'hui (horloge fixe, `KESH_TEST_INSTANT`) →
      `put_prix_vaut_a_partir_d_aujourd_hui` (`products_dated_prices_e2e.rs`) rouge ;
    - M12 `update` recopie `changes.unit_price` dans `products.unit_price` → `update_garde_le_miroir_sur_le_prix_futur`
      rouge ;
    - M13 la liste ignore `priceDate` (prix du jour) → le cas d'API d'AC-12 (`priceDate=2027-03-01`) rouge.
14. **Documentation** : `docs/api-external.md` (routes neuves, `priceDate` par élément, `productType`, sens du `PUT`
    sur `unitPrice` — F5, DP5 —, la plage des années 1000 à 9999 de `priceDate` et `validFrom`, le tri
    `sortBy=UnitPrice` au prix en vigueur, les codes d'erreur et leurs statuts — `PRODUCT_PRICE_DATE_TAKEN`,
    `PRODUCT_PRICE_LAST_ENTRY`, `PRODUCT_TYPE_UNKNOWN`, `ILLEGAL_STATE_TRANSITION` d'un produit archivé —, l'export
    global : `product_prices.csv` neuf et `product_type` ajoutée en fin de `products.csv`, dont la colonne `unit_price`
    est le dernier prix daté, éventuellement futur ; modèle de l'avertissement : `api-external.md` l. 1387) ; manuel
    d'administration FR (`docs/manual/fr/admin-manual.tex`) : section des sauvegardes — une sauvegarde antérieure
    s'importe, chaque article y reçoit son prix comme premier prix daté et le type « autre » ; la phrase
    « Compatibilité » (l. 2565 environ, « les mêmes tables ») cite `product_prices` parmi les absences admises, comme
    `exchange_rates` ; la phrase du compte des routes auditées (l. 3699, AC-10) ; le nombre de migrations s'il y
    figure — ; **toute règle visible de l'intégrateur est écrite** (règle du Project Lead du 2026-12-01 : F2 et la
    règle d'avant la première entrée — DP4 —, F4 et ses refus, F5 — DP5 —, F7). Les paragraphes de release (« Une
    migration », « Le retour à la version précédente », « Pour les intégrations », modèle l. 2837-2840 environ) sont
    renvoyés **explicitement** à l'intégration de la release, qui regroupe les deux migrations de l'epic (D11) : la
    fiche les fournit en § Notes de version. Le manuel de l'utilisateur est à la 70-1b. Les PDF ne se commitent pas
    (CLAUDE.md, § Fusions et fichiers communs). **Seul le manuel FR** (DP9) ; DE, IT, EN plus tard.
15. **Gates** : complet (`scripts/test-fast.sh` puis `scripts/gate-ci.sh`) vert au dernier commit de code ; exception
    `kesh-db` : tout patch de migration, de `post_restore.rs` ou du dépôt passe le gate complet même en cours de
    boucle ; frontend (`npm run check`, `test:unit`, `build`) vert — aucun fichier du frontend ne change (les types
    de `products.types.ts` sont écrits à la main et ne s'enrichissent qu'à la 70-1b) ; E2E complet en local avant tout `git push` de code (« vert » = les seuls échecs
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

- Worktree de la story (`kesh-70-1`, à côté du dépôt principal), branche `story/70-1-produits-types-et-prix-dates` (partie de
  `epic/70-factures-recurrentes`).
- **Port 3701** ; bases **`kesh_701`** (dev, nextest) et **`kesh_e2e_701`** (E2E). L'agent ne redémarre ni ne recrée le
  conteneur MariaDB ; il remet **ses** bases à zéro (`docs/testing.md` § *Base de dev jetable*).
- Gates lourds sous `scripts/mem-guard.sh` et `flock <kesh-gate-logs>/.gate.lock`.

### Stratégie de tests

| Niveau | Fichier | Couvre |
|---|---|---|
| unitaire | `kesh-core` (module des produits) | F2, F7 |
| intégration DB | `kesh-db/src/repositories/products.rs` (tests du module) | F1, F4, F5, miroir, refus, M4, M5, M12 |
| migration | `kesh-db/tests/migrations_upgrade_path.rs` | AC-1, AC-3, M6 |
| rejeu | `kesh-db/src/post_restore.rs` (gardes) + `kesh-api/tests/admin_full_import_e2e.rs` | AC-4, AC-5, M7 |
| API | `kesh-api/tests/products_dated_prices_e2e.rs` (neuf), `idor_multi_tenant_e2e.rs`, `dates_bornes_e2e.rs` | AC-9, AC-10, M9, M10, M10b, M11, M13 |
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
  migration au 2026-12-02 (contrôle `git diff --name-only origin/main...origin/epic/<n>`), à refaire au T0. Mais
  `epic/71-corrections-0204` modifie aussi `errors.rs`, `lib.rs`, les quatre catalogues, `docs/api-external.md` et
  `admin-manual.tex`, et `epic/73-corrections-suite` les quatre catalogues : conflits de texte et compteurs d'AC-10
  (routes, registre, phrase du manuel) à reprendre à l'intégration, en recomptant depuis la source.

### Hors périmètre

- Les écrans (70-1b) ; le contrat et sa date de période (70-2) ; le prix propre au contrat (D7, 70-2).
- Le taux de TVA daté : un produit garde un taux, non un historique de taux ; les taux eux-mêmes portent déjà leurs
  dates (`vat_rates.valid_from`, `valid_to`).
- Le retrait de `products.unit_price` (migration breaking, plus tard : DP7, #1833).
- Un compte de produits proposé selon le type (DP8).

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
  70-1a fournit `GET /api/v1/products/{id}?priceDate=` ; la ligne de facture ne garde pas l'article : voir F8 et la
  fiche 70-1b, E2.)
- **DP7 — La colonne `products.unit_price` reste.** Son retrait, une migration breaking, est tracé par l'issue
  **#1833**. (F1, Q2.)
- **DP8 — Aucun compte de produits n'est proposé selon le type de produit.** (F7, Q3 ; D6 du fichier d'epic mise en
  accord le 2026-12-02.)
- **DP9 — Seul le manuel FR se met à jour dans ces stories** ; les traductions DE, IT et EN viennent plus tard. (Q4.)

Décisions du Project Lead du **2026-12-02** sur les questions Q3 à Q7 de la validation P1 de la **70-1b** (texte
entier à la fiche 70-1b, DP10 à DP14) ; celles qui touchent cette fiche :

- **DP11 (Q4) — Option (a)** : la ligne de facture ne garde pas son article ; la limite de l'avis de DP6 s'écrit au
  manuel de l'utilisateur (70-1b). La 70-1a ne crée **pas** `invoice_lines.product_id` (option (c), à étudier avec la
  70-2, noté au fichier d'epic). F6 et F8 inchangés.
- **DP13 (Q6)** — « Ajouter un prix » et « Retirer » masqués à l'écran pour un utilisateur en lecture seule ; côté
  serveur, rien de neuf : les routes d'écriture des prix sont sous `comptable_routes` (AC-10), qui refusent déjà le
  rôle `Consultation`.
- **DP14 (Q7)** — la proposition de TVA à 0 % du loyer ne se fait qu'à la **création** d'un article (F7) ;
  `GET /api/v1/product-types` rend toujours `proposedVatRate`, c'est l'écran qui la limite.
- DP10 (#881, #1371) et DP12 (marque du prochain prix sur la fiche seule) ne concernent que les écrans (70-1b) ; la
  liste de la 70-1a ne gagne aucun champ de prochain prix.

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
  champs `productType` et `priceDate` sur chaque article. Un prix modifié par `PUT /api/v1/products/{id}` vaut à
  partir du jour même. `priceDate` et `validFrom` acceptent les années 1000 à 9999.
- Export global : nouveau fichier `product_prices.csv` ; `products.csv` gagne la colonne `product_type` en fin de
  ligne, et sa colonne `unit_price` donne le dernier prix daté (éventuellement futur).
- Une sauvegarde faite avec une version antérieure reste importable.
- Pour l'intégration de la release : paragraphes « Une migration », « Le retour à la version précédente » et « Pour les
  intégrations » du manuel d'administration, à écrire une fois pour les deux migrations de l'epic (D11).
- Les factures déjà émises, et les brouillons, ne changent pas.

## Change Log

- 2026-12-02 — fiche rédigée (Opus 5.5), statut `drafted`, sur `9beced673` (epic reprise sur `main` à `34e48cb25`).
  Découpage de la 70-1 en 70-1a et 70-1b (six modules). Validation à venir (P1 complète, jamais ciblée).
- 2026-12-02 — décisions du Project Lead DP4 à DP9 inscrites (commit `4094c6309`).
- 2026-12-02 — validation P1 (Sonnet, contexte frais, adversariale) : 0 CRITICAL, 3 HIGH, 9 MEDIUM, 12 LOW ; tous
  remédiés dans la fiche (§ Validation P1). Statut maintenu `drafted` : une passe P2 complète est requise (Opus).
- 2026-12-02 — suite de la validation P1 de la 70-1b (H3, M2) : F8 précise le sens de `priceDate` (date demandée) et
  la forme d'une entrée de l'historique (`{ id, validFrom, unitPrice }`).
- 2026-12-02 — décisions du Project Lead sur les questions de la 70-1b inscrites (DP11, DP13, DP14 pour cette fiche) :
  F7 (proposition du loyer à la création seule), F8 (limite de DP6 au manuel), DP8 (D6 de l'epic mise en accord).

## Validation P1

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Sonnet** (la rédaction était d'Opus).
Lecture seule ; aucun `cargo`, `sqlx`, `docker` ni script du dépôt. Les trois HIGH ont été contrôlés au code par
l'orchestrateur avant remédiation (Haiku-specific guardrails) : `post_restore.rs` l. 1304-1320 (garde verbatim),
`dates_recues_garde.rs` l. 1-10 et `dates_recues.rs` (plage 1000-9999), `grep -rn product_id crates/kesh-db/migrations/`
(aucune colonne de ligne de facture) ; et `repositories/products.rs` l. 325-348, `audit_route_registry.rs` l. 1212,
`admin_full_export_e2e.rs` l. 281, `admin-manual.tex` l. 3699, `admin_full_import_e2e.rs` l. 5968, `backup.rs`
l. 760-772.*

**Décompte** : CRITICAL 0 · HIGH 3 · MEDIUM 9 · LOW 12 (24 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| H1 | HIGH | le SQL rejoué (`NOT EXISTS`) n'était pas un sous-texte verbatim de l'`INSERT` de la migration : `extract_statements_are_verbatim_substrings_of_source_migration` aurait rougi | `INSERT` gardé dans la migration même, recopié à l'identique (AC-1, AC-2, AC-4) |
| H2 | HIGH | `priceDate` et `validFrom` non bornés : `dates_recues_garde.rs` aurait rougi, une année < 1000 atteignait la base | `dates_recues::date_opt` / `date`, tests à `dates_bornes_e2e.rs`, plage au manuel et à l'API (F8, AC-10, AC-14) |
| H3 | HIGH | DP6 : « les routes suffisent » était faux — une ligne de facture ne garde pas l'article | F8 et DP6 corrigés : la 70-1a fournit `GET /{id}?priceDate=` ; l'avis porte sur les lignes dont l'écran connaît l'article (70-1b, E2) |
| M1 | MEDIUM | compteurs codés en dur non listés (export 45, routes 167/171, phrase du manuel 159/167, messages de `migrations_upgrade_path`) | AC-3, AC-10, AC-14 |
| M2 | MEDIUM | `Absence::Colonne("products","product_type")` superflue (colonne `NOT NULL DEFAULT`) et cassait `retirees == 13` | retirée d'AC-5 |
| M3 | MEDIUM | le `PUT` recopiait `unitPrice` dans le miroir et effaçait un prix futur | F1, F5, AC-8 ; test `update_garde_le_miroir_sur_le_prix_futur`, mutation M12 |
| M4 | MEDIUM | « aujourd'hui » de `update` non passé par l'appelant (`date_du_jour_garde.rs`) | F5, AC-8 (`update(…, today)`) |
| M5 | MEDIUM | M6 ne mordait pas avec un `created_at` par défaut | `created_at` explicite et ancien (AC-3, AC-5) |
| M6 | MEDIUM | tri sur le miroir (prix futur) contre affichage au prix en vigueur ; `priceDate` dans l'enveloppe ou par élément non fixé ; date des réponses d'écriture non fixée | F1 (tri au prix en vigueur), F8 (par élément, réponses au jour), AC-10 |
| M7 | MEDIUM | garde du miroir textuelle, confondue par `InvoiceLine.unit_price` | champ renommé `unit_price_mirror` (AC-7), `grep` réduit au SQL |
| M8 | MEDIUM | retrait d'un prix non scopé par le produit de la route | AC-8 (`pp.product_id`), AC-10 (404), mutation M10b ; code du 409 archivé nommé |
| M9 | MEDIUM | règles visibles de l'intégrateur et paragraphes de release absents d'AC-14 | AC-14, notes de version |
| L1-L12 | LOW | questions tranchées encore citées (F7, F1, hors périmètre, AC-14) ; numéros de ligne (`COLUMNS` 22, `FIND_BY_ID_SCOPED_SQL` 32, `is_no_op_change` 292, `total == 99` 142) ; `CHECK` sans nom ; F1 « binaire antérieur » faux ; `cleanup_test_products` et la FK ; PDF figé au premier téléchargement, M9 par le nom, exercice 2027 ; tests des mutations sans nom ; rouge de compilation ; « types générés » ; replis Rust et préfixe i18n ; recouvrement des fichiers communs avec les Epics 71 et 73 ; chemin de la station dans la fiche | tous corrigés dans la fiche (même lot) |

**Axes exercés** (au code) : A1 migration contre P1 à P8 et import d'une sauvegarde 0.22.0 ; A2 règle du prix à une
date (D5, DP4, DP5) ; A3 garde « une facture émise ne change jamais » et M9 ; A4 suffisance pour DP6 ; A5 AC,
mutations, routes, garde du miroir, pattern batch (sans objet, vérifié) ; A6 manuel FR (`.tex` et PDF aplatis) ; A7
recette visuelle (aucun écran ne change : sans objet) ; A8 borne de modules (4 : `kesh-core`, `kesh-db`, `kesh-api`,
`kesh-i18n`) ; A9 recoupements (Epics 71, 73, story 75-2 ; horodatage `20261202000001` libre) ; A10 données réelles
et noms de tiers (aucun).

**Axes non exercés, ou exercés en partie** : A1 non **exécuté** (aucune base) — le comportement de
`restore_tables_in_tx` sur une table absente admise est déduit des précédents (`exchange_rates`), non rejoué ; A6 : le
PDF n'a été grepé que sur quelques motifs ; A9 : la branche de la story elle-même n'a pas été diffée (documentation
seule). À reprendre par la passe P2.

**Suite** : une passe P2 **complète** (findings MEDIUM+ à la P1, remédiations de fiche touchant plusieurs modules),
en contexte frais, modèle **Opus**.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
