# Story 70-1a : prix datés et type de produit — la migration, la règle et le serveur

Status: done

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
- **Export global** : `TABLES_EXPORTEES` / `TABLES_HORS_EXPORT` (`crates/kesh-api/src/exports/global.rs`, l. 118 et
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
  (sous-requête sur `product_prices`, forme fixée à l'AC-8, repli DP4 compris), pour que la liste trie sur ce qu'elle
  affiche. Le snapshot d'audit d'un produit (`repositories/products.rs` l. 44, `"unitPrice"`) porte le **prix en
  vigueur au jour de l'écriture**, non le miroir (AC-8). **Aucun code ne lit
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
  entrée n'est écrite (le no-op KF-004 compare le prix **en vigueur aujourd'hui**, non le miroir, et compte
  `productType` quand le corps le porte : un `PUT` qui ne change que le type écrit et fait monter la `version`) ; si
  un autre champ change (nom, compte, type), le produit est écrit **sans** recopier `unitPrice` dans `products.unit_price` : le miroir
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
     NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` ; `CONSTRAINT uq_product_prices_product_date UNIQUE (product_id,
     valid_from)` — **nommée**, et traduite en `PRODUCT_PRICE_DATE_TAKEN` (409) par `errors.rs` sur le patron de
     `uq_journal_entries_reverses` (l. 5402-5440) : deux ajouts concurrents à la même date ne tombent pas sur le
     `RESOURCE_CONFLICT` générique ; `CONSTRAINT chk_product_prices_unit_price_range CHECK (unit_price >= 0 AND
     unit_price <= 1000000000)` (les bornes de `products`) ; `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
     COLLATE=utf8mb4_unicode_ci` (obligatoire, cf. en-tête de `20260415000001`) ;
   - `ALTER TABLE products ADD COLUMN product_type VARCHAR(32) NOT NULL DEFAULT 'other'` et la contrainte **nommée**
     `CONSTRAINT chk_products_product_type_not_empty CHECK (CHAR_LENGTH(TRIM(product_type)) > 0)` — **aucun `ENUM`,
     aucun `CHECK` de liste** (F7) ;
   - la reprise, **gardée dans la migration elle-même** : `INSERT INTO product_prices (product_id, valid_from,
     unit_price) SELECT p.id, DATE(p.created_at), p.unit_price FROM products p WHERE NOT EXISTS (SELECT 1 FROM
     product_prices pp WHERE pp.product_id = p.id);` (F3). Sur la table neuve la garde est sans effet ; elle est là
     parce que le SQL rejoué après import (AC-4) doit être un **sous-texte verbatim** de la migration
     (`extract_statements_are_verbatim_substrings_of_source_migration`, `post_restore.rs` l. 1304), et elle rend la
     reprise rejouable après un échec de l'`INSERT`. **Aucun commentaire `--` à l'intérieur de l'`INSERT`** : la garde
     verbatim compare le SQL brut de la migration au statement décommenté de l'extrait (`post_restore.rs`
     l. 1313-1315).
   - **Ni `CREATE TABLE IF NOT EXISTS` ni `ADD COLUMN IF NOT EXISTS`** : `absences_admises_epic_37_sont_gardees`
     (`backup.rs`) cherche `CREATE TABLE PRODUCT_PRICES`, et le verdict `tracked-by-sqlx` d'AC-2 suppose ces formes
     sans garde. (`adds_column` de `post_restore.rs` ne sert plus qu'aux entrées de classe B : P3-L3.)
   En-tête (immuable une fois appliqué, P8) : objet, F1/F3/F7 en une phrase chacune, verdict **non breaking** sur la
   formule du précédent (ligne de `20261120000003` à `docs/migrations-idempotence-audit.md`) — ajouts seuls, aucune
   colonne lue retirée ni retypée ; comme toute migration, elle empêche le binaire antérieur de **démarrer** (sqlx
   refuse une migration inconnue), et ce binaire **refuse** une sauvegarde qui porte la table
   (`INVALID_BACKUP_STRUCTURE`) ; le retour passe par la sauvegarde d'avant la mise à jour ou par le SQL ci-dessous —,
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
   message l. 49-51, le doc-comment l. 68-69 et les commentaires l. 154-164 portent aussi 65, 99 et **98** (l. 154 et
   164, périmés depuis la 47-1 : les ramener à 100 avec le reste, P3-L2)), `crates/kesh-api/tests/sauvegarde_avant_migration.rs`
   (l. 28, 43), `crates/kesh-api/src/pre_upgrade_backup/tests.rs` (l. 187, 194, 509), et les tests de backfill de
   `crates/kesh-db/tests/` qui passent par `migrations_before(…)` (résolus par version, sans effet). **Bases
   partielles** : un test qui monte une base partielle puis lit `products` par les listes de colonnes du dépôt
   **avant** `MIGRATOR.run()` rougirait (`Unknown column product_type`) : inventaire refait au T0, chaque site résolu.
   `migrations_upgrade_path.rs` est **étendu** : des produits semés avant la migration (dont un modifié, version 2),
   **avec un `created_at` explicite et ancien** (par exemple `2026-03-15 23:59:30`, près de minuit pour sonder #669 —
   sans quoi la mutation M6, `CURDATE()`, rendrait le même jour qu'un `created_at` par défaut et ne mordrait pas),
   ressortent avec `product_type = 'other'` et **une** entrée chacun, au prix courant, datée de `DATE(created_at)`.
4. **P7** — la migration écrit des données : entrée au registre **`POST_RESTORE_BACKFILLS`**, **classe A**
   (`BackfillTrigger::Unconditional`, `post_restore.rs` l. 128 ; précédents l. 301 et 377), remédiation P2-M7 : la
   classe B (sentinelle `products.product_type`) rendait `Skipped` sur un manifeste « colonne présente, table
   absente » — celui que fabrique le test d'import 0.17.6 d'`admin_full_import_e2e.rs` (l. 5952-5969), et que rien
   ne refuse, l'absence de table étant admise sans condition —, et laissait des produits **sans historique**, la
   violation d'invariant de F2. **Justification écrite de la classe A** (à l'entrée du registre ; jamais déduite du
   texte, CLAUDE.md P7) : l'unique instruction est un `INSERT` qui n'écrit que pour un produit **sans aucune entrée**,
   état que l'invariant de F2 interdit sur toute base cohérente ; elle ne modifie ni ne supprime aucune ligne, donc
   n'écrase jamais une valeur de l'utilisateur, et son rejeu après chaque import est sans effet sur une sauvegarde
   complète. Le SQL rejoué,
   `crates/kesh-db/src/post_restore/<version>_product_prices.sql`, recopie **à l'identique** l'`INSERT` gardé de la
   migration (AC-1), qui ne crée que les entrées **manquantes** ; `extract_statements_are_verbatim_substrings_of_source_migration`
   et `extract_carries_every_write_statement_of_its_source_migration` verts. Pour
   que l'entrée soit **dans la fenêtre d'import** (`registry_entries_are_within_import_window`), la table neuve est
   inscrite aux **absences admises** (AC-5) — sans quoi elle refermerait la fenêtre et le registre devrait sortir aussi
   `20261106000001`. `every_data_backfill_migration_is_triaged` vert.

   **Tests de la machinerie de classe A (P3-M1)** : cette entrée est la **première de classe A du registre de
   production** (la seule entrée actuelle, `20261106000001`, est de classe B). Elle entre donc, **sans qu'on l'y
   inscrive**, dans `class_a_entries()` de `crates/kesh-db/tests/post_restore_class_a.rs` (registre de production
   chaîné aux entrées retirées), dont les deux tests bouclent sur chaque entrée. Sans remédiation,
   `class_a_entries_are_not_vacuous_on_a_pre_migration_base` rougit (« n'a touché AUCUNE ligne » : sa base ne porte
   aucun article sans historique ; `seed_accounting_company` n'en sème pas). Sont donc **étendus** :
   - `class_a_entries_are_not_vacuous_on_a_pre_migration_base` sème, en SQL brut, **deux articles sans aucune
     entrée** (l'état d'avant la migration ; `created_at` explicite et ancien, AC-3) et vérifie après le rejeu
     **une** entrée par article, à son prix, datée de `DATE(created_at)` ; la boucle `rows > 0` reste vraie pour
     l'entrée neuve ;
   - `class_a_entries_are_no_ops_on_a_nominal_up_to_date_base` sème un article **avec** un historique de deux entrées
     (dont une datée d'un autre jour que `DATE(created_at)`) et vérifie `rows_affected == 0` **et** les deux entrées
     intactes (`CLIENT_FOUND_ROWS` : un rejeu sans la garde `NOT EXISTS` y échouerait sur la contrainte d'unicité) ;
   - `full_import_report_mirrors_the_production_registry` (`admin_full_import_e2e.rs`, l. 1563) reste vrai : il
     attend `REPLAYED_UNCONDITIONAL` et `rows_affected == 0` de chaque entrée de classe A sur une base à jour ;
     contrôle au T0 qu'aucun semis ne crée d'article sans entrée : `admin_full_import_e2e.rs` ne mentionne ni `products` ni `product_prices` (vérifié en P4 : `seed_business` et `validated_invoice` n'en créent aucun) ; un futur semis d'article passe par le chemin qui écrit son entrée (AC-8) ;
   - **greper le symptôme** « le registre ne porte plus de classe A » (commentaires de `post_restore.rs` l. 213-217
     et de `post_restore_class_a.rs` l. 81-84) et les corriger dans le même patch.
5. **Une sauvegarde de la v0.22.0 reste importable** (production : Guy garde ses `.keshbackup`). `product_prices` entre
   dans `TABLES_TO_TRUNCATE` **avant `products`** (enfant, `RESTRICT`), avec son commentaire ; elle est vidée à la
   remise à zéro (absente de `RESET_PRESERVED_TABLES` ; `reset_partition_is_guarded_by_the_schema` vert). Les
   absences admises gagnent **`Absence::Table("product_prices")` seulement**, avec son champ `migration:` égal à
   l'horodatage de la migration d'AC-1 (la garde `absences_admises_epic_37_sont_gardees` le retrouve au `MIGRATOR`,
   exige qu'il soit ≥ `PREMIERE_MIGRATION_EPIC_37` et que son SQL contienne `CREATE TABLE PRODUCT_PRICES`) (le nom
   `ABSENCES_ADMISES_EPIC_37` est gardé, un commentaire « Story 70-1a » ouvre le bloc ; renommer est hors périmètre). **Pas d'`Absence::Colonne`
   pour `products.product_type`** : une colonne `NOT NULL DEFAULT` n'est pas requise dans la source
   (`ColumnConstraint::is_required`, `backup.rs` l. 767), la règle générique tolère déjà son absence (précédent de la
   47-1), et l'entrée ne joue pas sur la fenêtre d'import (seules les tables comptent). La sauvegarde gagne un
   fichier de données : `admin_full_export_e2e.rs` l. 281-282 (`data_count, 45` — les fichiers du `.keshbackup`, non
   ceux de l'export global) et son message se recomptent depuis la source. Test
   d'intégration (`crates/kesh-api/tests/admin_full_import_e2e.rs` ou
   voisin) : une sauvegarde **sans** la table ni la colonne, portant deux produits **à `created_at` explicites et
   anciens** (comme AC-3), s'importe ; après l'import, chaque
   produit a `product_type = 'other'` et **exactement une** entrée, à son prix, datée de son `created_at` ; une
   sauvegarde **avec la colonne mais sans la table** (le manifeste du test 0.17.6, l. 5952-5969) s'importe de même,
   chaque produit recevant **une** entrée ; une sauvegarde **avec** la colonne et un historique de deux entrées
   s'importe **sans entrée de plus** (classe A : `ReplayedUnconditional`, l'`INSERT` ne trouvant aucun produit sans
   entrée). Le compteur `retirees` (l. 5968) reste **13** (aucune colonne ajoutée aux absences admises) ; son
   message est relu.
6. **Squash de test régénéré** (`scripts/regen-test-schema.sh`), jamais édité ; `test_schema_guard` vert.
7. **Règle du prix à une date (F2), dans `kesh-core`** (zéro I/O) : un module `products` (ou `pricing`) expose
   `ProductType` (F7 : `code()`, `from_code()`, `ALL`, `proposed_vat_rate()`) et une fonction pure
   `price_at(history: &[DatedPrice], date: NaiveDate) -> Option<Decimal>` — `None` pour un historique vide seulement ;
   l'ordre de l'entrée n'importe pas. Tests unitaires : date avant la première entrée (premier prix), date égale à la
   **seconde** entrée (cette entrée ; sur la première, le repli DP4 rendrait le même prix et M1 ne mordrait pas), date
   entre deux entrées (la précédente), date après la dernière (la dernière), entrées
   données dans le désordre, historique vide (`None`). **Garde du miroir, structurelle** : le champ de l'entité
   `Product` est **renommé** (`unit_price_mirror`, `#[sqlx(rename = "unit_price")]`), pour que le compilateur désigne
   chaque lecteur — sites connus à la validation P1 : `exports/csv_tables.rs` (l. 538), `routes/products.rs`
   (`ProductResponse::from`, qui passe au prix lu à la date), `repositories/products.rs` (dont le snapshot d'audit,
   l. 44) ; lus à la validation P2 et touchés par le changement de signature de `create` et `update` :
   `test_fixtures.rs` (l. 560, écriture), `kf005_fulltext_index_e2e.rs` (l. 122), `account_currency_repository.rs`
   (l. 1203-1257) ; chacun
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
     pour une page de liste (pas de N+1) ; `list_all_prices_by_company` pour l'export global, **scopée par jointure**
     sur `products` (`product_prices` n'a pas de `company_id`) ;
   - **tri `sortBy=UnitPrice`** (F1) : la clé de tri est, en SQL, `COALESCE((SELECT pp.unit_price FROM
     product_prices pp WHERE pp.product_id = p.id AND pp.valid_from <= ? ORDER BY pp.valid_from DESC LIMIT 1),
     (SELECT pp.unit_price FROM product_prices pp WHERE pp.product_id = p.id ORDER BY pp.valid_from ASC LIMIT 1))` —
     seconde écriture de F2, **assumée** (le tri d'une page se fait en base) et tenue égale à `price_at` par un test :
     `tri_unit_price_au_prix_en_vigueur`, trois produits dont le miroir (prix futur) **inverse** l'ordre et un dont la
     première entrée est postérieure à `priceDate` (repli DP4) ; l'ordre rendu est celui des `unitPrice` affichés
     (mutations M14, M14b) ;
   - `update(…, today: NaiveDate)` (F5, DP5) : `today` passé par l'appelant (`state.horloge.aujourd_hui()`) ; entrée
     du jour si le prix diffère du prix en vigueur `today` ; l'`UPDATE products` (l. 371-387, qui écrit aujourd'hui
     `unit_price = ?` depuis `changes.unit_price`) **n'écrit plus le corps de la requête dans `unit_price`** : le
     miroir est recalculé depuis l'historique après l'écriture éventuelle. Test nommé
     `update_garde_le_miroir_sur_le_prix_futur` : un prix futur existe, un `PUT` qui ne change que le nom laisse le
     miroir au prix futur (mutation M12) ;
   - **no-op KF-004** (`is_no_op_change`, l. 292-298, qui compare aujourd'hui `before.unit_price` au corps et ignore
     tout type) : compare `price_at(today)` — non le miroir — et `product_type` quand le corps le porte. Deux tests à
     `kf004_no_op_e2e.rs` : `PUT` identique au `GET` d'un produit qui a un prix futur → `version` inchangée, aucune
     entrée écrite ; `PUT` du seul `productType` → écrit, `version` + 1 (mutations M15, M15b) ;
   - **audit du `PUT`** : le snapshot (`"unitPrice"`, l. 44) porte le prix en vigueur `today` avant et après ; le
     détail de `product.updated` nomme l'entrée datée écrite ou remplacée (`{ validFrom, unitPrice }`). Test
     `update_audit_montre_le_prix_du_jour` : prix futur à 120.00, `PUT` du prix de 100.00 à 110.00 → l'audit montre
     100.00 → 110.00, non 120.00 → 120.00 (mutation M16) ;
   - **aucun** `CURDATE(`, `DATE(NOW(`, ni `.date()` dans le dépôt des produits (garde `date_du_jour_garde.rs`) ;
   - `cleanup_test_products` (`repositories/products.rs`, l. 558, `DELETE FROM products … .ok()`) supprime d'abord les
     prix du produit : sinon la FK `RESTRICT` le fait échouer **en silence** et pollue les tests suivants
     (`UNIQUE (company_id, name)`) ; même contrôle pour tout nettoyage de test qui supprime des `products` ;
   - `test_fixtures.rs` (l. 560) et tout semis de production qui écrit `products` en SQL brut écrivent aussi la
     première entrée, datée d'une **date littérale** (sans effet sur le prix, DP4) — jamais `CURDATE(` ni `DATE(`, que
     `date_du_jour_garde.rs` (l. 8-12, 23-26) compte en liste close dans `crates/*/src` ; les tests qui semment des produits en SQL brut (`exports_global_e2e.rs`,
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
      `validFrom` en `deserialize_with = "dates_recues::date"` — hors plage : 422 —, prix validé par une fonction
      `validate_unit_price` **extraite** de `validate_common` (l. 175-220, qui exige aussi un nom) et appelée par les
      deux, mêmes bornes) → 201 avec le produit relu au jour ; `DELETE /api/v1/products/{id}/prices/{priceId}?version=` →
      200 avec le produit relu au jour ; `priceId` d'un autre produit de la société, ou inexistant → 404 ;
    - `dates_recues_garde.rs` vert ; un test par champ daté neuf à `dates_bornes_e2e.rs` (les valeurs `HORS_PLAGE` et
      un témoin dans la plage) ;
    - `GET /api/v1/product-types` → `[{ code, proposedVatRate }]`, dans l'ordre de `ProductType::ALL` ;
    - `POST` et `PUT /api/v1/products` gagnent `productType` **facultatif** (défaut `other` à la création ; absent au
      `PUT` = inchangé, pour ne pas rompre un client v1 qui ne le connaît pas) ; code inconnu → 400
      `PRODUCT_TYPE_UNKNOWN` ;
    - produit d'une autre société → 404 sur chaque route (IDOR, ajouté à `idor_multi_tenant_e2e.rs`) ; produit archivé →
      409 `ILLEGAL_STATE_TRANSITION` (code existant) sur ajout et retrait de prix ; `version` périmée → 409
      `OPTIMISTIC_LOCK_CONFLICT` ; `version` absente : **422** pour le `POST` (corps `Json` d'axum, précédent
      `invoice_settlement_response_e2e.rs` l. 697), **400** pour le `DELETE` (`Query`) — les deux testés et écrits à
      `api-external.md` ;
    - `sortBy=UnitPrice` trie sur le prix en vigueur à `priceDate` (F1, forme SQL et test à l'AC-8) ;
    - les nouvelles routes d'écriture inscrites à `audit_route_registry.rs` ; **compteurs à recompter depuis la
      source** (valeurs lues à la validation P1) : `LIB_ROUTES.len()` 167 (l. 1212) et le registre 171 (l. 1324),
      chacun + 2, avec la généalogie de leurs messages ; la partition du registre ; et la phrase du manuel
      d'administration FR que `le_manuel_dit_le_compte_du_registre` relit (`admin-manual.tex` l. 3699 : « 159 des 167
      routes à verbe mutant » et « 159 + 4 + 4 = 167 ») ;
    - export global : `product_prices` à `TABLES_EXPORTEES`, sérialiseur `product_prices.csv`, `product_type` **ajoutée
      en fin** de `products.csv` (pas au milieu, pour ne pas décaler les colonnes d'un client) ; `TABLES_EXPORTEES`
      est à la l. 118 ; `product_prices.csv` est **scopé par jointure** (AC-8) et testé avec deux sociétés dans
      `exports_global_e2e.rs`, au patron d'`export_global_zip_onze_tables_neuves_sortent_et_sont_scopees` (l. 1933-1940 :
      « le genre de scoping qu'on oublie »), mutation M10c ; compteur à recompter : le doc-comment de
      `exports/global.rs` (l. 172, « les 45 tables ») ;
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
    - M4 le dépôt n'écrit pas le miroir à l'ajout d'un prix → `add_price_recalcule_le_miroir` (tests du dépôt, qui
      ajoute une entrée **postérieure** à toutes les autres, sans quoi le miroir ne change pas) rouge ;
    - M5 le retrait de la dernière entrée est permis → `remove_price_refuse_la_derniere_entree` (dépôt) et le cas 409
      `PRODUCT_PRICE_LAST_ENTRY` de `products_dated_prices_e2e.rs` rouges ;
    - M6 la reprise date les entrées de `CURDATE()` → `migrations_upgrade_path` rouge ;
    - M7 l'entrée du registre `POST_RESTORE_BACKFILLS` retirée → test d'import d'AC-5 rouge (et
      `every_data_backfill_migration_is_triaged`) ; M7b la garde `NOT EXISTS` retirée de l'`INSERT` rejoué **et** de
      sa source (copie de travail de la migration, jamais commitée : P8) → le no-op d'AC-4 rouge dans son cas
      « historique de deux entrées » (contrainte d'unicité `uq_product_prices_product_date`, ou écart de
      `rows_affected`) ;
    - M8 un code de type ajouté à `ProductType::ALL` sans libellé → garde d'AC-11 rouge ;
    - M9 une écriture de prix qui réécrit les `invoice_lines` des brouillons du produit (par le nom) → AC-9 rouge ;
    - M10 le filtre `company_id` retiré de la garde principale d'appartenance des routes de prix (`bump_version_in_tx` en est une seconde, d'où le 409 sous M10) — le développeur la
      nomme au Dev Agent Record : la résolution du produit (`find_by_id` scopé, patron de `get_product`,
      `routes/products.rs` l. 297-299) si le handler la fait d'abord, sinon la requête de prix — → cas des prix de
      `idor_multi_tenant_e2e.rs` rouge (une mutation d'une requête doublée par une garde amont ne mordrait pas) ;
      M10b le retrait sans filtre `pp.product_id` → cas « `priceId` d'un autre produit de la société » (404) de
      `products_dated_prices_e2e.rs` rouge ; M10c l'export des prix sans la jointure sur `products` → test à deux
      sociétés d'`exports_global_e2e.rs` rouge ;
    - M11 F5 : l'entrée du `PUT` datée de `created_at` au lieu d'aujourd'hui (horloge fixe, `KESH_TEST_INSTANT`
      réglé sur un jour **différent** du jour réel, `created_at` étant posé par la base) →
      `put_prix_vaut_a_partir_d_aujourd_hui` (`products_dated_prices_e2e.rs`) rouge ;
    - M12 `update` recopie `changes.unit_price` dans `products.unit_price` → `update_garde_le_miroir_sur_le_prix_futur`
      rouge ;
    - M13 la liste ignore `priceDate` (prix du jour) → le cas d'API d'AC-12 (`priceDate=2027-03-01`) rouge ;
    - M14 le tri sur la colonne miroir → `tri_unit_price_au_prix_en_vigueur` rouge ; M14b la clé de tri sans le repli
      DP4 (premier `SELECT` seul) → même test rouge ;
    - M15 `is_no_op_change` compare le miroir → test KF-004 « `PUT` identique au `GET` avec prix futur » rouge ; M15b
      `product_type` absent de la comparaison → test « `PUT` du seul type » rouge ;
    - M16 le snapshot d'audit relit le miroir → `update_audit_montre_le_prix_du_jour` rouge.
14. **Documentation** : `docs/api-external.md` (routes neuves, `priceDate` par élément, `productType`, sens du `PUT`
    sur `unitPrice` — F5, DP5 —, la plage des années 1000 à 9999 de `priceDate` et `validFrom`, le tri
    `sortBy=UnitPrice` au prix en vigueur, les codes d'erreur et leurs statuts — `PRODUCT_PRICE_DATE_TAKEN`,
    `PRODUCT_PRICE_LAST_ENTRY`, `PRODUCT_TYPE_UNKNOWN`, `ILLEGAL_STATE_TRANSITION` d'un produit archivé —, l'export
    global : `product_prices.csv` neuf et `product_type` ajoutée en fin de `products.csv`, dont la colonne `unit_price`
    est le dernier prix daté, éventuellement futur ; modèle de l'avertissement : `api-external.md` l. 1387) ; manuel
    d'administration FR (`docs/manual/fr/admin-manual.tex`) : section des sauvegardes — une sauvegarde antérieure
    s'importe, chaque article y reçoit son prix comme premier prix daté et le type « autre » ; la phrase
    « Compatibilité » (l. 2565 environ, « les mêmes tables ») cite `product_prices` parmi les absences admises, comme
    `exchange_rates`, et dit que la version antérieure **refuse** une sauvegarde qui porte la table, avec
    `INVALID_BACKUP_STRUCTURE` (non `IMPORT_SCHEMA_MISMATCH`) ; le numéro de la release y reste provisoire jusqu'au
    tag, et la phrase existante « La 0.23.0 n'ajoute aucune table » (même ligne, écrite pour une autre release) est
    **réconciliée à l'intégration** : elle doit rester vraie pour la release qui porte cette migration ; la phrase du compte des routes auditées (l. 3699, AC-10) ; le nombre de migrations s'il y
    figure — ; **toute règle visible de l'intégrateur est écrite** (règle du Project Lead du 2026-12-01 : F2 et la
    règle d'avant la première entrée — DP4 —, F4 et ses refus, F5 — DP5 —, le no-op du `PUT` au prix du jour, le
    `PUT` qui cesse d'être un remplacement complet pour `productType` (absent = inchangé), `version` absente : 422 au
    `POST` et 400 au `DELETE`, F7 ; **un code de type inconnu lu par `GET` (F7) est refusé s'il est renvoyé tel quel
    au `PUT`** — 400 `PRODUCT_TYPE_UNKNOWN` : un client qui relit puis réécrit l'omet, comme le fait l'écran, P3-L5). Les paragraphes de release (« Une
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
- [ ] T4 — sauvegarde et rejeu (AC-4, AC-5), tests de la machinerie de classe A étendus (AC-4, P3-M1).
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
| intégration DB | `kesh-db/src/repositories/products.rs` (tests du module) | F1, F4, F5, miroir, tri, audit, refus, M4, M5, M12, M14, M16 |
| no-op | `kesh-api/tests/kf004_no_op_e2e.rs` | F5, M15, M15b |
| export | `kesh-api/tests/exports_global_e2e.rs` | AC-10, M10c |
| migration | `kesh-db/tests/migrations_upgrade_path.rs` | AC-1, AC-3, M6 |
| rejeu | `kesh-db/src/post_restore.rs` (gardes) + `kesh-api/tests/admin_full_import_e2e.rs` | AC-4, AC-5, M7, M7b |
| machinerie de classe A | `kesh-db/tests/post_restore_class_a.rs` (étendu), `admin_full_import_e2e.rs` (`full_import_report_mirrors_the_production_registry`) | AC-4 (P3-M1), M7b |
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
- 2026-12-02 — validation P2 (Opus, contexte frais, adversariale) : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 9 LOW ; tous
  remédiés dans la fiche (§ Validation P2) ; reclassement : le backfill passe de la classe B à la **classe A**
  (P2-M7). Statut maintenu `drafted` : des MEDIUM ont été corrigés, une passe P3 complète est requise (Sonnet).
- 2026-12-02 — validation P3 (Sonnet, contexte frais, adversariale) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW ; tous
  remédiés dans la fiche (§ Validation P3). Le MEDIUM naît de la remédiation P2-M7 (classe B → classe A) : à déclarer
  au Project Lead comme signal de recyclage faible. Statut maintenu `drafted` : une passe P4 est requise (Opus).
- 2026-12-02 — validation P4 (Haiku, ciblée sur `c682998f7`, lentille « sauvegarde et rejeu ») : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW, tous de texte, remédiés dans la fiche (§ Validation P4). Statut passé à `ready-for-dev`.
- 2026-12-02 — **T0 du développement** (Opus 5.5, worktree `kesh-70-1`, voie 2), sur `8403d83ec` (`origin/main` =
  `34e48cb25`, ancêtre de la branche). **Horodatage** : `git diff --name-only origin/main...origin/<b>` sur toutes les
  branches `origin/epic/*` et `origin/release/*` : aucune migration postérieure à `20261120000003` (seules des
  migrations déjà sur `main` apparaissent, dans les branches de releases passées) ; `20261202000001` retenu.
  **P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`) : `migrations_upgrade_path.rs` (positionnel,
  gardé par `total == 100` et `total - 66`, frontière 34) ; `sauvegarde_avant_migration.rs` l. 28/43 et
  `pre_upgrade_backup/tests.rs` l. 187/194/509 (résolus par version, `migrations_before(20261027000001,
  "mcp_prompts")`) ; `grouped_settlements.rs` l. 1304 et les tests de backfill de `kesh-db/tests/`
  (`migrations_before(…)`, résolus par version) ; `common/mod.rs` (l'aide elle-même). **Bases partielles** : aucune
  ne lit `products` par les listes de colonnes du dépôt avant `MIGRATOR.run()` (les bases partielles s'arrêtent
  toutes avant `20261202000001` et n'appellent pas `repositories::products`). **Semis SQL de `products`**
  (`grep -rn "INTO products" crates/ scripts/ frontend/tests`) : `test_fixtures.rs` l. 560 (complété : première
  entrée à date littérale) ; `exports_global_e2e.rs` l. 409, 1508, 1701, `accounts_parent_guard_e2e.rs` l. 296,
  `currency_settings_repository.rs` l. 274, `account_currency_repository.rs` l. 583 : aucune lecture de prix
  ensuite (export par `list_all_by_company`, gardes de compte) — laissés tels quels ; `repositories/products.rs`
  l. 1200 (test du `CHECK`, insertion refusée). Aucun semis dans `scripts/` ni `frontend/tests`.
- 2026-12-02 — **développement** (Opus 5.5, voie 2) : `9f4ac9bc4` (rouge, rejoué : `rouge.log`), `14123b6f9`
  (migration et code), `976e847c4` (registre des routes), commit de clôture (deux gardes de tests, Dev Agent
  Record). P5 (100 : 14 + 86 + 0), P6 (100, `total - 66`), P7 (classe A, absence admise), P8 (démarrage sur
  `kesh_701` peuplée en 0.22.0) ; vingt mutations sur vingt et une mordent (M3 non jouée, écrit aux écarts) ;
  gate complet voie 2 : 6385/6388, les 3 rouges corrigés et leurs tests rejoués. **Annotation au T0** : une base
  partielle lisait bien la table — la sauvegarde d'avant mise à jour de `pre_upgrade_backup/tests.rs` (base
  arrêtée avant `20261027000001`) ; `product_prices` ajoutée à `TABLES_EN_ATTENTE`. `gate-ci.sh` et E2E non
  lancés (orchestrateur, clôture). Statut passé à `review`.
- 2026-12-02 — **remédiation de la revue de code P1** (0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW), en un lot :
  MEDIUM-1 manuel de l'utilisateur, § export global (trente-deux tables, comptées dans `TABLES_EXPORTEES` : 32 ;
  `product_prices.csv` listé ; `unit_price` de `products.csv` = dernier prix daté, éventuellement futur, historique
  dans `product_prices.csv`) ; MEDIUM-2 manuel d'administration (paragraphe ouvert sur la règle, sans mention de
  version ni de numéro de release ; `git diff 95ac8d2bc~1..HEAD -- docs/manual` : aucune autre mention de version
  ajoutée hors du paragraphe de compatibilité des sauvegardes, où elle est permise) ; LOW-1 sans changement : la
  ligne 2565 de `admin-manual.tex` (« numéro de release se confirme au tag ») est à résoudre à l'intégration ;
  LOW-2 SQL d'annulation (c) de la migration rendu conditionnel (`IF EXISTS`), migration non publiée donc P8
  permet encore la modification, empreinte de `migrations.sha384` mise à jour (`sha384sum`, `a4e544f9…`), le
  squash de test ne porte pas le texte de la migration (pas de régénération) ; **`kesh_701` a enregistré
  l'ancienne empreinte : à recréer par l'orchestrateur** ; LOW-3 phrase « seule garde d'appartenance » réécrite
  (AC-13 et Dev Agent Record) ; LOW-4 doc-comment du module `products.rs` ; LOW-5 `npm run test:unit` 364 fichiers / 6485 tests verts (`rem2-vitest.log`), `lint-i18n-ownership` PASS
  (`rem-i18n.log`), aucun compteur à recompter. M3 jouée (tableau des mutations) : rouge sur `avant_la_premiere_entree_le_premier_prix` et
  `entrees_dans_le_desordre`, restaurée par Edit puis `touch`. **Gate ciblé** (`cedd66be7`, voie 2, `kesh_701`) : fmt et clippy `-D warnings` verts
  (`rem-fmt.log`, `rem-clippy.log`) ; nextest `kesh-core` + `migrations_upgrade_path`, `test_schema_guard`, `post_restore*`,
  `textes_coherents`, tests `products` : 578/578 (`rem3-nextest.log`). Un premier essai sur la base `kesh` de la voie 1,
  non migrée, a rougi `add_price_recalcule_le_miroir` (table absente : environnement, `rem2-nextest.log`). Gate complet et
  E2E à la clôture.
- 2026-12-02 — **passe P2** (Sonnet, contexte frais) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW. LOW 1 à 3 corrigés en un lot,
  texte seul : doc-comment d'en-tête de `products.rs` (rollbacks explicites sur échec d'audit et `ProductPriceLastEntry`),
  « n'écrit aucune entrée de prix » et règles des prix datés au manuel d'administration, colonnes de `products.csv` et
  `product_prices.csv` au manuel de l'utilisateur. LOW 4 noté pour l'intégration : substituts de numéro au tag, bases
  persistantes à recréer pour l'empreinte, recomptes après la reprise de `main`.

- 2026-12-24 — **migration redatée** `20261202000001_product_prices.sql` → `20261224000001_product_prices.sql`
  (décision du Project Lead du 2026-12-24 : non publiée, elle était antérieure à des migrations déjà publiées des
  v0.27.0 à v0.29.0), contenu inchangé à l'octet, à la reprise de `main` (v0.29.0) dans l'epic. L'extrait de
  rejeu (`post_restore/20261224000001_product_prices.sql`), le registre `POST_RESTORE_BACKFILLS`, les absences admises,
  `migrations.sha384`, l'audit d'idempotence et les tests suivent. Les mentions de `20261202000001` plus haut sont
  historiques. ⚠️ Le commentaire de retour en arrière de la migration (ligne 35) nomme encore l'ancienne version.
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

## Validation P2

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Opus** (la P1 était de Sonnet), sur
`377f25873` (décisions DP10 à DP14 inscrites). Lecture seule ; aucun `cargo`, `sqlx`, `npm`, `docker`, `make` ni
script du dépôt. Axes de la P1 non exercés repris en priorité. Prémisses des MEDIUM contrôlées au code par l'agent de
la story avant remédiation : `repositories/products.rs` l. 44 (snapshot `"unitPrice": p.unit_price`) et l. 292-298
(`is_no_op_change` sans type, sur le miroir) ; `admin_full_import_e2e.rs` l. 5950-5970 (le test 0.17.6 retire les
tables admises mais seulement les colonnes inscrites) ; `invoice_settlement_response_e2e.rs` l. 697 (422 sur un
corps sans `version`) ; `exports_global_e2e.rs` l. 1933-1940 (scoping par jointure) ; `post_restore.rs` l. 128, 301,
377 (`BackfillTrigger::Unconditional`).*

**Décompte** : CRITICAL 0 · HIGH 0 · MEDIUM 7 · LOW 9 (16 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| P2-M1 | MEDIUM | le snapshot d'audit écrit le miroir : avec un prix futur, `product.updated` montrait 120 → 120 pour un prix du jour passé de 100 à 110 (piste de contrôle muette) | F1, AC-8 (snapshot au prix du jour, détail de l'entrée écrite), test `update_audit_montre_le_prix_du_jour`, M16 |
| P2-M2 | MEDIUM | tri `sortBy=UnitPrice` : seconde écriture de F2 en SQL, sans forme fixée, sans repli DP4, sans test ni mutation | AC-8 (forme `COALESCE` fixée, duplication assumée et tenue par test), AC-10, M14, M14b |
| P2-M3 | MEDIUM | no-op KF-004 : comparaison au miroir et `product_type` absent — un `PUT` identique au `GET` ferait monter la `version`, un `PUT` du seul type serait avalé | F5, AC-8 (`price_at(today)` et type), deux tests à `kf004_no_op_e2e.rs`, M15, M15b |
| P2-M4 | MEDIUM | `product_prices.csv` de l'export global sans `company_id` : jointure non exigée ni testée | AC-8 (`list_all_prices_by_company` par jointure), AC-10 (test à deux sociétés), M10c |
| P2-M5 | MEDIUM | M10 pouvait ne pas mordre si une garde amont (`find_by_id` scopé) double la requête de prix | AC-13 : M10 vise la **seule** garde, nommée au Dev Agent Record |
| P2-M6 | MEDIUM | « `version` absente → 400 » faux pour le `POST` (corps `Json` : 422) | AC-10 (422 au `POST`, 400 au `DELETE`), AC-14 |
| P2-M7 | MEDIUM | classe B : un manifeste « colonne présente, table absente » (test 0.17.6, ou sauvegarde trafiquée, rien ne le refusant) rendait `Skipped` et laissait des produits sans historique (violation d'invariant de F2) | AC-4 : **classe A** (`Unconditional`), justification écrite ; AC-5 : import de ce manifeste testé, `retirees` reste 13 ; fichier d'epic aligné |
| P2-L1-L9 | LOW | M1 ne mordait que sur la seconde entrée ; M11 (instant ≠ jour réel) et M4 (entrée postérieure) ; en-tête de migration (formule du précédent, P8) ; références (`UPDATE` l. 371-387, `TABLES_EXPORTEES` l. 118, `test_endpoints.rs` → `test_fixtures.rs`, `kf005_fulltext_index_e2e.rs`, `account_currency_repository.rs` ; `data_count, 45` compte le `.keshbackup`) ; date littérale des semis SQL ; contrainte `UNIQUE` sans nom (409 générique sous concurrence) ; phrase « Compatibilité » (`INVALID_BACKUP_STRUCTURE`, numéro provisoire, « La 0.23.0 n'ajoute aucune table ») et `PUT` non full-replace pour `productType` ; aucun `--` dans l'`INSERT` ; `validate_unit_price` extraite | tous corrigés dans la fiche (même lot) : AC-1, AC-5, AC-7, AC-8, AC-10, AC-13, AC-14 |

**Axes exercés** (au code) : les cinq axes prioritaires — (1) garde `NOT EXISTS` identique dans la migration et le SQL
rejoué, gardes verbatim (`post_restore.rs` l. 1305-1322) et de cardinalité (l. 1341-1376), `adds_column`
(l. 1575-1594), fenêtre d'import (`creates_application_table` écarte les absences admises, l. 1005-1011),
`absences_admises_epic_37_sont_gardees` (`backup.rs` l. 1149-1201), `restore_body` sur une table absente (`backup.rs`
l. 906-932), sauvegarde avant mise à jour (`backup.rs` l. 599-700) ; (2) bornes de dates, `dates_recues::date` et
`date_opt` (`dates_recues.rs` l. 43-52 ; 400 sur un `Query`, 422 sur un corps), `dates_bornes_e2e.rs` l. 562-563 ;
(3) le `PUT` (`update`, `is_no_op_change`, l'`UPDATE products`, l. 292-423) ; (4) la réponse après ajout ou retrait
(`ProductResponse` porte `version` et `unitPrice`, `routes/products.rs` l. 117-132 : l'écran continue sans 409) ;
(5) aucun masquage du prix dans la 70-1a, F5 cohérente avec la 70-1b E3. Puis : P1 à P8 (horodatage
`20261202000001` libre ; P5 recompté : 99 et 99, partition 14 + 85 + 0 ; P6 : sites de l'AC-3 confirmés, plus
`grouped_settlements.rs` l. 1304, résolu par version) ; routes, rôles, IDOR (`lib.rs` l. 750-757, 1310-1311) ;
compteurs du registre (l. 1212, 1324) et phrase du manuel (l. 3699 du `.tex`, « 159 des 167 » dans le PDF aplati) ;
export ; mutations M1 à M13 une à une ; manuel d'administration (`.tex` l. 2565, 2830-2965, 3699, et PDF aplati) ;
`api-external.md` (l. 236, 1387) ; diff de la branche (documentation seule) ; borne de modules (4) ; données réelles et
noms de logiciels tiers (aucun).

**Axes non exercés, ou exercés en partie** : rien n'a été **exécuté** (aucune base, aucun test) : l'import, les
extracteurs d'axum (400 contre 422) et les gardes sont déduits du code et des précédents ; i18n : la règle de préfixe
de `lint-i18n-ownership` et G9 de `textes_coherents.rs` non relues ; `dates_recues_garde.rs` : en-tête seul, non ses
listes d'exceptions ; manuel : les règles des articles absentes du `.tex` n'ont pas été cherchées dans le PDF ; la
70-1b lue pour la cohérence seulement ; recette visuelle sans objet. À reprendre par la passe P3.

**Suite** : des MEDIUM ont été rendus et corrigés : une passe **P3 complète** est requise (CLAUDE.md, Review Iteration
Rule), en contexte frais, modèle **Sonnet** (alternance) — non ciblée, la remédiation touchant plusieurs modules
(`kesh-db`, `kesh-api`) et une règle de rejeu (classe A). Statut maintenu **`drafted`**.

## Validation P3

*2026-12-02 — passe complète, adversariale, en contexte frais ; modèle **Sonnet** (la P2 était d'Opus), sur
`a47e5e00d`. Lecture seule ; aucun `cargo`, `sqlx`, `npm`, `docker` ni script du dépôt. Prémisse du MEDIUM
contrôlée au code (Haiku-specific guardrails) : `post_restore_class_a.rs` l. 87-92 (`class_a_entries()` chaîne
`POST_RESTORE_BACKFILLS` aux entrées retirées), l. 385-470 (boucle `rows > 0` sur une base sans article) ;
`post_restore.rs` l. 213-217 et 301, 377 (la seule entrée de production est de classe B) ; `admin_full_import_e2e.rs`
l. 1561-1625.*

**Décompte** : CRITICAL 0 · HIGH 0 · MEDIUM 1 · LOW 5 (6 findings).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| P3-M1 | MEDIUM | la classe A de P2-M7 fait entrer l'entrée dans `class_a_entries()` : `class_a_entries_are_not_vacuous_on_a_pre_migration_base` rougit (aucun article sans historique en base), les tests de la machinerie et `full_import_report_mirrors_the_production_registry` ne sont nommés nulle part | AC-4 (paragraphe « Tests de la machinerie de classe A »), stratégie de tests, T4 |
| P3-L1 | LOW | l'`AbsenceAdmise` porte un champ `migration:` (gardé par `absences_admises_epic_37_sont_gardees`) que l'AC-5 ne nommait pas | AC-5 |
| P3-L2 | LOW | `total == 98` périmé aux l. 154 et 164 de `migrations_upgrade_path.rs` (le grep de la valeur n'en listait que 99 et 65) | AC-3 |
| P3-L3 | LOW | justification de « ni `IF NOT EXISTS` » par `adds_column`, qui ne sert plus qu'à la classe B | AC-1 |
| P3-L4 | LOW | aucune mutation sur la garde `NOT EXISTS` du rejeu de classe A | AC-13 (M7b) |
| P3-L5 | LOW | un `GET` puis `PUT` d'un type inconnu est refusé (400) : non écrit à l'API | AC-14 |

**Points vérifiés et justes** (au code) : le rejeu de classe A est **gardé** au sens de P7 (un seul `INSERT`, jamais
d'`UPDATE` ni de `DELETE` ; il n'écrit que pour un article sans aucune entrée, que `remove_price` interdit de
produire) ; le SQL rejoué est le texte de l'`INSERT` de la migration (garde verbatim, `post_restore.rs` l. 1300-1320 ;
aucun DDL dans l'entrée, l. 1395 ; aucun `--` ni `;` en littéral, l. 1448) ; la fenêtre d'import reste ouverte
(`registry_entries_are_within_import_window`, l. 940 : l'entrée est postérieure à la dernière création de table non
admise, la table neuve étant inscrite aux absences admises) ; `registry_entries_match_a_real_migration` ; une
sauvegarde de la 0.22.0 (table et colonne absentes) reçoit une entrée par article ; une sauvegarde prise après la
migration (table présente) rejoue l'`INSERT` sans effet ; `truncate_all` et la remise à zéro suivent
`TABLES_TO_TRUNCATE` (FK `RESTRICT` : `product_prices` avant `products`) ; aucun autre lecteur SQL de
`products.unit_price` hors du dépôt des produits (`grep` de `FROM products` dans `crates/*/src`) ; compteurs : 99
migrations et 99 lignes d'audit, `data_count, 45`, `LIB_ROUTES` ; phrase « La 0.23.0 n'ajoute aucune table »
(`admin-manual.tex` l. 2565) à réconcilier à l'intégration, déjà écrit ; pas d'OpenAPI au dépôt.

**Axes exercés** (au code) : (1) classe A, garde contre l'écrasement, identité du SQL rejoué à la migration,
sauvegardes de la 0.22.0 et d'après la migration, manifeste « colonne présente, table absente » ; (2) F5 contre
`update` et `is_no_op_change` (`products.rs` l. 286-423 : garde d'archivage avant `version`, no-op avant écriture) ;
(3) toutes les gardes de `post_restore.rs` bouclant sur le registre (l. 893-1560) et les tests de classe A
(`post_restore_class_a.rs`) ; (4) `backup.rs` : absences admises, `TABLES_TO_TRUNCATE`, `truncate_all` ; (5) P1 à P8,
P6 (`migrations_upgrade_path.rs`) ; (6) `date_du_jour_garde.rs` (ne balaie que les `.rs` : le SQL rejoué et la
migration portent `DATE(` sans effet sur ses listes) ; (7) manuel d'administration FR (`.tex` l. 2565, 3699) ;
(8) borne de modules (4) ; (9) données réelles et noms de tiers (aucun) ; (10) récidive : P3-M1 naît d'un correctif
de P2 (voir Suite).

**Axes non exercés, ou exercés en partie** : rien n'a été **exécuté** (le rouge de `class_a_entries_are_not_vacuous…`
est établi par lecture du code, non par un lancement) ; le PDF du manuel n'a pas été aplati (aucune règle de la
70-1a ne change un écran, et le `.tex` est cité) ; `i18n` (règle de préfixe, G9) et `dates_recues_garde.rs` (listes
d'exceptions) non relus ; routes, rôles et IDOR relus à la P2 seulement.

**Suite** : un MEDIUM a été rendu et corrigé : une passe **P4** est requise (Opus, alternance), **ciblée** possible
sur la seule remédiation (AC-4, tests de la machinerie de classe A, M7b) — elle ne touche qu'un module de
production de test (`kesh-db`). **Recyclage** : P3-M1 naît du correctif de P2 (P2-M7), et P2 comme P3 plafonnent à
MEDIUM ; le signal du splitting préventif est donc **faible mais réel** pour la partie « sauvegarde et rejeu ». Il est
à déclarer au Project Lead ; si la P4 rend encore un MEDIUM dans cette zone, extraire la migration, l'import et le rejeu
en une story zéro. Statut maintenu **`drafted`**.

## Validation P4

*2026-12-02 — passe **ciblée** (une lentille : « la zone sauvegarde et rejeu est-elle complète ? »), en contexte
frais, modèle **Haiku** (passe ciblée, après la P3 de Sonnet), sur le seul commit `c682998f7` (remédiation P3).
Lecture seule au code ; aucun `cargo`, `sqlx`, `npm`, `docker` ni script du dépôt. Remédiation de la P3 contrôlée
au texte : P3-M1 (tests de la machinerie de classe A), M7b (mutation), `full_import_report…`.*

**Décompte** : CRITICAL 0 · HIGH 0 · MEDIUM 0 · LOW 3 (3 findings, tous de texte).

| Id | Sév. | Finding | Remédiation (où) |
|---|---|---|---|
| P4-L1 | LOW | citation `admin_full_import_e2e.rs` l. 1561 : la fonction `full_import_report_mirrors_the_production_registry` est à l. 1563 (attribut `#[sqlx::test]` l. 1562) | Tests de la machinerie de classe A, puce 3 |
| P4-L2 | LOW | M7b attribue « le cas historique de deux entrées » à AC-5 : ce cas est dans le no-op de `post_restore_class_a.rs` (AC-4, puce 2) | Validation P3, M7b |
| P4-L3 | LOW | « sinon, l'inscrire à AC-8 » : formule obscure ; vérifié, `seed_business` et `validated_invoice` ne créent aucun produit, donc la base est « à jour » au sens du test | Tests de la machinerie de classe A, puce 3 |

**Réponses à la lentille** (au code, `grep -nF` cité) :

1. *Entrée dans `class_a_entries()`* : la fiche le dit (« entre donc, sans qu'on l'y inscrive, dans
   `class_a_entries()` ») ; le chaînage est au code, `post_restore_class_a.rs` l. 87-94 (`POST_RESTORE_BACKFILLS`
   `.chain(RETIRED_BACKFILLS)`, filtre `Unconditional`). *Base sans article sans historique* : le test ne la
   **trouve** pas, il la **sème** (deux articles en SQL brut, `created_at` ancien, AC-3) ; la fiche le dit. Le
   test existant (l. 386-442) ne sème pas d'article : sans l'extension, `rows > 0` rougit pour l'entrée neuve,
   comme la fiche l'annonce. Vérifié.
2. *`full_import_report_mirrors_the_production_registry`* (l. 1563-1618) : la fiche dit ce qui change — rien
   d'écrit en dur, l'entrée neuve entre dans `attendues` et s'attend en `REPLAYED_UNCONDITIONAL`, `rows_affected == 0`
   sur une base à jour ; le contrôle T0 est désormais vérifié (`grep -nF products` et `product_prices` sur le
   fichier : aucune occurrence). **Point à ne pas confondre** : ce test suit le registre, il ne détecte donc pas le
   retrait d'une entrée (M7 se voit ailleurs, non relu en P4).
3. *M7b* : le no-op d'AC-4 (l. 473-) sème un article avec deux entrées dont une sur `DATE(created_at)` (fiche
   l. 222-224). Sans la garde `NOT EXISTS`, l'`INSERT` rejoué heurte `uq_product_prices_product_date` (erreur, rejeu
   en `.expect`, test rouge) ; si l'entrée n'est pas sur ce jour, il compte une ligne (`rows_affected == 0` rouge).
   **Rougit dans les deux cas** ; établi par lecture, non exécuté.
4. *Autres énumérations du registre* (`grep -rnF` sur `crates/`) : `post_restore.rs` l. 893-1560 (triage, fenêtre,
   verbatim, DDL, classe B), `admin_full_import_e2e.rs` l. 1573 et 1601 (couvert), `post_restore_class_a.rs` (couvert).
   `post_restore_transactionality.rs` et `grouped_settlements.rs` n'énumèrent pas le registre (fixtures propres,
   `RETIRED_BACKFILLS` seul pour M1) : rien à ajouter. **Aucun oubli** dans la fiche sur ce point.

**Axes exercés** : (1) chaînage `class_a_entries()` et sa non-vacuité ; (2) `full_import_report…` et le T0 de
semis ; (3) M7b contre le no-op d'AC-4 ; (4) énumérations de `POST_RESTORE_BACKFILLS`, `RETIRED_BACKFILLS`,
`Unconditional` dans `crates/` ; (5) symptôme « le registre ne porte plus de classe A » (`post_restore.rs` l. 213-217,
`post_restore_class_a.rs` l. 81-84 : les deux sites sont dans la fiche ; aucun autre trouvé) ; (6) citations de
lignes de la fiche.

**Axes non exercés** : aucune exécution (ni `cargo test`, ni gate) ; le corps de `replay_class_a` (l. 347-360 de
`post_restore_class_a.rs`) n'est pas relu ; les tests de `post_restore.rs` l. 893-1560 ne sont pas lus un à un (seulement
repérés) ; le test qui doit rougir au retrait d'une entrée (M7, « test d'import d'AC-5 ») n'est pas identifié ; la
garde verbatim (`extract_statements_are_verbatim_substrings_of_source_migration`) n'est pas relue ; le manuel, l'i18n
et le 70-1b ne sont pas dans la lentille.

**Suite** : aucun MEDIUM dans la zone « sauvegarde et rejeu » : **pas de signal de recyclage** pour cette zone à
cette passe. Statut passé à **`ready-for-dev`** (fiche et `sprint-status.yaml`). La passe P4 du commit `c682998f7`
ne déclenche pas de passe de plus : les LOW sont de texte et corrigés sans passe (règle de clôture de boucle).

## Dev Agent Record

### Agent Model Used

Opus 5.5 (Claude Code), 2026-12-02, worktree `kesh-70-1`, voie 2 (`kesh-mariadb-dev2`, bases `kesh_701` et
`kesh_e2e_701`), port 3701 réservé (servi pour P8 seulement).

### Debug Log References

Journaux sous `kesh-gate-logs/701/` : `rouge.log` (AC-12), `p8.log` (P8), `regen.log` (squash), `cible2.log`,
`cible3.log`, `registre.log` (gates ciblés), `mut-B1.log` à `mut-B5.log` (mutations), `complet-*.log` (nextest
complet de `kesh-core`, `kesh-db`, `kesh-api`).

### Completion Notes List

**Commits** : `9f4ac9bc4` (tests rouges) ; `14123b6f9` (migration et code) ; `976e847c4` (total du registre des
routes, 171 → 173) ; plus le commit de clôture de cette fiche.

**AC-12 — rouge d'abord.** Commit `9f4ac9bc4`, rejoué sur une copie `git archive` (cible cargo du worktree) :
`kesh-gate-logs/701/rouge.log`. Rouges à l'exécution : les cinq tests de `price_at` qui attendent un prix
(`left: None`, squelette) et `liste_au_prix_de_price_date` (`left: 405, right: 201` : la route des prix
n'existait pas) ; verts : `historique_vide_none`, les codes et le taux proposé.

**Gates** (tous sur la voie 2) :
- ciblé, après le code (`cible3.log`, `14123b6f9` + arbre) : fmt, clippy `-D warnings` verts ; nextest 358 tests,
  357 verts, 1 rouge (`the_replay_partition_is_what_the_story_declares`, total 171 → 173 oublié) — corrigé par
  `976e847c4`, `binary(audit_route_registry)` 14/14 (`registre.log`) ;
- complet `kesh-core` + `kesh-db` + `kesh-api` : voir « Gate complet » ci-dessous ;
- **non lancés** : `scripts/gate-ci.sh` (voie 1, à l'orchestrateur sur idefix), le frontend (aucun fichier du
  frontend ne change) et l'E2E Playwright (aucun écran ne change ; à la clôture).

**P5** — ligne `20261202000001_product_prices.sql` au tableau, verdict `tracked-by-sqlx` ; recompté depuis la
source : `ls crates/kesh-db/migrations/*.sql | wc -l` = 100, `grep -c '^| \`20'` = 100, partition 14 `yes` + 86
`tracked-by-sqlx` + 0 `no` = 100 ; en-tête et ligne `Total` à 100.

**P6** — `migrations_upgrade_path.rs` : `total == 100`, `total - 66`, frontière 34 ; messages, doc-comment et
commentaires ramenés (65 → 66, 99/98 → 100), généalogie complétée ; le test sème deux articles d'avant la
migration (`created_at` 2026-03-15 23:59:30 et 2026-05-02 10:00:00, l'un en version 2) et vérifie `other` et une
entrée chacun, au prix, datée de `DATE(created_at)`. Autres sites : résolus par version (T0, Change Log).

**P7** — entrée de **classe A** à `POST_RESTORE_BACKFILLS` (justification écrite à l'entrée), SQL rejoué
`post_restore/20261202000001_product_prices.sql` (l'`INSERT` gardé, recopié à l'identique) ; `Absence::Table
("product_prices")` aux absences admises (`migration: 20261202000001`) ; `product_prices` à `TABLES_TO_TRUNCATE`
avant `products`. `post_restore_class_a.rs` étendu (deux articles sans historique sur la base d'avant ; un
article à deux entrées sur la base à jour, historique intact) ; symptôme « le registre ne porte plus de classe
A » corrigé dans `post_restore.rs` et `post_restore_class_a.rs`. Test d'import d'AC-5 :
`full_import_of_a_backup_without_product_prices_gives_each_product_one_price` (forme 0.22.0, colonne sans table,
sauvegarde complète ; `REPLAYED_UNCONDITIONAL`, `rows_affected == 0`). `retirees` reste 13.

**P8** — `kesh-gate-logs/701/p8.log` : base persistante `kesh_701` montée par les 99 migrations de la v0.22.0,
deux articles posés en SQL (`created_at` anciens, l'un en version 2) ; démarrage de `target/debug/kesh-api`
(branche) : sauvegarde d'avant mise à jour écrite (`backup/pre-upgrade/…-to-0.22.0.keshbackup`), migration
`20261202000001` appliquée (`success = 1`, 100 lignes), `/health` vert ; après : `product_type = other`, une entrée
par article au prix courant, datée du jour de création ; backend arrêté par son PID. Le checksum de la migration
est inscrit à `migrations.sha384` (`e0b1a28c…`), recontrôlé après chaque mutation de la migration (M6, M7b).

**Squash** — `scripts/regen-test-schema.sh` sur la voie 2 (`regen.log` : 51 tables, rejeu vérifié) ;
`test_schema_guard` vert. Les tests neufs de `kesh-api` montent le squash (un premier jet en `MIGRATOR` réel a
été refusé par `every_sqlx_test_attribute_is_accounted_for`).

**Mutations** (Edit, chaque fichier restauré puis touché ; lots aux cibles disjointes, cible rouge par
l'assertion attendue, relevée au journal) :

| Mut. | Geste | Cible rouge (assertion) | Lot |
|---|---|---|---|
| M1 | `<=` → `<` dans `price_at` | `date_egale_a_la_seconde_entree_cette_entree` (100 au lieu de 200) | B1 |
| M2 | `price_at` rend la dernière entrée | `date_entre_deux_entrees_la_precedente` (300 au lieu de 200) | B2 |
| M3 | repli DP4 retiré de `price_at` (`let retenue = en_vigueur;`) | `avant_la_premiere_entree_le_premier_prix` et `entrees_dans_le_desordre` (`None` au lieu de `Some(100)`) ; jouée à la remédiation P1, `kesh-gate-logs/70-1a/mut-M3.log` | remédiation |
| M4 | `add_price` n'écrit pas le miroir | `add_price_recalcule_le_miroir` (100 au lieu de 130) | B4 |
| M5 | `count <= 1` → `count < 1` | `remove_price_refuse_la_derniere_entree` ; API `refus_date_portee_et_derniere_entree` (500 au lieu de 409) | B1 |
| M6 | reprise `CURDATE()` | `upgrade_path_preserves_data` (2026-12-02 au lieu de 2026-03-15) | B2 |
| M7 | entrée retirée du registre | `full_import_…_gives_each_product_one_price` (historique vide) ; `every_data_backfill_migration_is_triaged` | B3 |
| M7b | `NOT EXISTS` retiré du SQL rejoué et de la migration (copie de travail) | `class_a_entries_are_no_ops_on_a_nominal_up_to_date_base` (`Duplicate entry … uq_product_prices_product_date`) | B4 |
| M8 | type `lease` ajouté à `ALL` sans libellé | `chaque_type_a_son_libelle_dans_chaque_locale` (et `type_de_produit`) | B1 |
| M9 | `add_price` réécrit les lignes des brouillons par le nom | `facture_emise_et_brouillon_ne_changent_jamais` (« brouillon inchangé ») | B2 |
| M10 | filtre `company_id` retiré de `lock_product_for_price_in_tx` | `idor_products_cross_company_returns_404` (409 au lieu de 404 au `POST`) | B2 |
| M10b | `pp.product_id = ?` retiré du retrait | `price_id_d_un_autre_produit_404` (200 au lieu de 404) | B4 |
| M10c | export des prix sans la jointure | `export_global_zip_product_prices_sont_scopes` (4 lignes au lieu de 2) | B1 |
| M11 | entrée du `PUT` datée de `created_at` | `put_prix_vaut_a_partir_d_aujourd_hui` (prix du jour 100 au lieu de 110) | B1 |
| M12 | `update` recopie le corps dans le miroir | `update_garde_le_miroir_sur_le_prix_futur` (100 au lieu de 120) | B5 |
| M13 | la liste ignore `priceDate` | `liste_au_prix_de_price_date` (« prix daté du 2027-02-01 », 100 au lieu de 200) | B1 |
| M14 | tri sur `p.unit_price` | `tri_unit_price_au_prix_en_vigueur` (B, C, A) | B3 |
| M14b | clé de tri sans le repli DP4 | même test (C en tête : clé NULL) | B4 |
| M15 | no-op au miroir | `put_product_identical_to_get_with_future_price_is_no_op` (version 3 au lieu de 2) | B3 |
| M15b | type absent du no-op | `put_product_only_type_is_written` (`other` au lieu de `service`) | B4 |
| M16 | snapshot d'audit au miroir | `update_audit_montre_le_prix_du_jour` (`120.0000` au lieu de `100.0000`) | B5 |

**La garde principale d'appartenance des routes de prix** (M10 ; `bump_version_in_tx` en est une seconde, d'où le 409 sous M10) : `lock_product_for_price_in_tx` (`WHERE id = ? AND
company_id = ?`, `FOR UPDATE`) pour l'ajout et le retrait ; la lecture de l'historique (`GET …/prices`) est gardée
par la jointure de `products::list_prices` (liste vide → 404). Sous M10, le `POST` d'une autre société rend 409 et
non 201 : `bump_version_in_tx`, verrou optimiste, porte aussi `company_id` — la mutation mord (404 attendu), rien
n'est écrit (transaction annulée).

**Inventaire des sites non résolus du miroir (AC-7)** — le champ renommé `unit_price_mirror` ; lecteurs relevés
par le compilateur : `exports/csv_tables.rs` (colonne `unit_price` de `products.csv`, voulu),
`repositories/products.rs` (tests), `routes/products.rs` (`ProductResponse::from` lit désormais le prix à la
date). Garde SQL : `crates/kesh-db/tests/products_mirror_garde.rs`, détecteur parti du symptôme
(`FROM|JOIN|UPDATE|INTO products` dont la requête nomme `unit_price`), sonde positive sur le dépôt, deux sites
admis avec motif (`test_fixtures.rs`, écriture ; SQL rejoué de la reprise, F3), angles morts écrits en tête du
test.

**Choix** :
- `PricedProduct` (article + prix à la date + date) rendu par le dépôt et se déréférençant en `Product` ;
  `create`, `update`, `archive`, `add_price`, `remove_price` prennent `today` de l'appelant (en plus de la
  signature de la fiche pour les deux derniers : relecture au jour, F8).
- `PRODUCT_PRICE_DATE_TAKEN` porté par la contrainte seule (`uq_product_prices_product_date`, traduite dans
  `errors.rs`), sans pré-contrôle : une seule voie, concurrence comprise.
- `product.updated` porte `priceEntry: { validFrom, unitPrice }` quand le `PUT` écrit l'entrée du jour ; les
  snapshots portent aussi `productType`.
- `GET …/prices` d'un article sans historique (invariant violé) rendrait 404, non 500 : la liste vide ne
  distingue pas ce cas d'un article absent ; les autres lectures rendent 500 (`DbError::Invariant`, tracé).
- AC-9 : l'exercice 2020-2030 de `seed_accounting_company` couvre 2027 ; le test n'en crée pas.

**Écarts à la fiche** :
- **M3** n'a pas été jouée : avec le repli DP4 écrit par `or_else`, « rendre `None` avant la première entrée »
  revient à retirer ce repli ; le test « date avant » l'a vu sous le squelette (`left: None`, `rouge.log`), et
  M14b éprouve le repli côté SQL. À jouer si la revue l'exige.
- Les mutations ont été jouées **par lots** (B1 à B5, cibles disjointes) et non une à une, faute de places sur la
  station (plus de trois heures d'attente pour la première compilation) ; M15b, masquée par M15 dans B3, a été
  rejouée seule dans B4. Chaque cible a rougi sur l'assertion qui nomme sa mutation (tableau).
- Les tests neufs du dépôt nettoient leurs seuls articles (`TestPrix …`, `TestTri …`) : la base de test est
  partagée entre processus.
- Manuel FR : la phrase « La 0.23.0 n'ajoute aucune table » est laissée, la nouvelle phrase (numéro de release
  provisoire) la suit ; la réconciliation reste à l'intégration (AC-14). Les paragraphes de release (« Une
  migration », « Le retour… », « Pour les intégrations ») restent à l'intégration (D11). Aucun PDF régénéré ni
  commité.
- Un arrêt par `systemd-oomd` (pression mémoire de toute la station, 18:16, `mem-guard --status`) a coupé le
  premier lancement de B1 ; relancé tel quel.

**Gate complet** (voie 2, `kesh_701` remise à neuf : DROP/CREATE, 100 migrations, seed ; `976e847c4`) :
`complet-fmt.log` et `complet-clippy.log` verts ; `complet-nextest.log` (`kesh-core`, `kesh-db`, `kesh-api`) :
6388 tests, 6385 verts, 15 ignorés, **3 rouges**, tous de la story, corrigés dans le commit de clôture :
- `audit_acteur_garde::chaque_acteur_sans_cle_de_la_production_est_inventorie_site_par_site` — `add_price` et
  `remove_price` passent un `user_id` nu, comme leurs voisins du dépôt : inscrits à la table `SITES` en
  `AConvertir`, avec leur route (convertir à `Acteur` tout le dépôt des produits sort du périmètre) ;
- `pre_upgrade_backup::tests::t1_sauvegarde_ecrite_puis_migration` et `t1_ter_importable_par_la_version_de_depart`
  — la base partielle (avant `20261027000001`) n'a pas `product_prices` : ajoutée à `TABLES_EN_ATTENTE`, comme
  `exchange_rates`.

Après correctif : gate ciblé `binary(audit_acteur_garde) | (binary_id(kesh-api) & test(pre_upgrade_backup::))`
34/34 (`mut-fix1.log`), fmt et clippy `-D warnings` verts (`fix1-lint.log`). Le nextest complet n'a pas été
rejoué après ces deux correctifs de tests (aucun code de production touché) : à reprendre par le gate complet de
l'orchestrateur.

### File List

- `crates/kesh-core/src/lib.rs`, `crates/kesh-core/src/products.rs` (neuf)
- `crates/kesh-db/migrations/20261202000001_product_prices.sql` (neuf), `crates/kesh-db/migrations.sha384`
- `crates/kesh-db/src/entities/{mod.rs,product.rs,product_price.rs (neuf)}`
- `crates/kesh-db/src/repositories/products.rs`, `crates/kesh-db/src/errors.rs`, `crates/kesh-db/src/backup.rs`,
  `crates/kesh-db/src/post_restore.rs`, `crates/kesh-db/src/post_restore/20261202000001_product_prices.sql`
  (neuf), `crates/kesh-db/src/test_fixtures.rs`, `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-db/tests/{migrations_upgrade_path.rs,post_restore_class_a.rs,kf005_fulltext_index_e2e.rs,
  account_currency_repository.rs,products_mirror_garde.rs (neuf)}`
- `crates/kesh-api/src/{lib.rs,errors.rs,audit_labels.rs,routes/products.rs,exports/global.rs,
  exports/csv_tables.rs}`
- `crates/kesh-api/tests/{products_dated_prices_e2e.rs (neuf),product_type_labels.rs (neuf),kf004_no_op_e2e.rs,
  idor_multi_tenant_e2e.rs,dates_bornes_e2e.rs,dates_recues_garde.rs,exports_global_e2e.rs,admin_full_import_e2e.rs,
  admin_full_export_e2e.rs,audit_route_registry.rs}`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/api-external.md`, `docs/manual/fr/admin-manual.tex`, `docs/migrations-idempotence-audit.md`
- `_bmad-output/implementation-artifacts/70-1a-prix-dates-serveur.md`, `…/sprint-status.yaml`
- 2026-12-03 : story close. Gate complet sur idefix vert sur `56c5b679d` (run 20261202-221652 : gate-ci 7316 passés, 0 échoué ; E2E 622 passés, 7 échecs, tous de la KF-029). Release visée : v0.24.0 (migration).
