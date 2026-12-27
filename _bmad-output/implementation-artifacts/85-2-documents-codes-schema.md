# Story 85-2 : Documents codés — schéma et persistance

Status: done

Epic 85 « Les documents codés » (TVA-5). **La migration unique de l'epic** (registre C-0-2). Aucune route, aucun
écran, **aucun comportement neuf** : les valeurs par défaut gardent le comportement actuel ; les règles viennent avec
85-3 à 85-7a.

## Story

En tant que **développeur de l'epic**,
je veux **les colonnes des documents codés posées en une seule migration, lues et écrites par les dépôts**,
afin que **les stories suivantes s'appuient sur un schéma stable, sans migration de plus (ni pour l'Epic 85, ni pour
la story 8.3 de l'Epic 88)**.

## Contexte

- Conception § 1.6 et § 9.1 (TVA-5.2, 5.3, 5.5) ; principe 7 (toutes les valeurs d'énumération dès la première
  migration) ; décision du 2026-12-06 (type de prix par article et par ligne) ; plan des factures, points 1, 2, 9, 10,
  13 ; note internationale § 5.2 (`products.vat_code_id` = défaut suisse).
- Dernière migration de la branche : `20261211000001_vat_returns.sql` ; audit à **107** (`docs/migrations-idempotence-audit.md:17`,
  `:133`). Celle-ci est la **108ᵉ**.
- Précédents : `20261204000001_journal_lines_vat.sql` (colonne `vat_code_id` et FK vers `vat_codes`),
  `20261211000001_vat_returns.sql` et la fiche `84-1-schema-persistance.md` (squash, `migrations.sha384`, audit,
  absences admises).
- Sauvegarde : une colonne ajoutée avec un défaut n'est pas « obligatoire » (`ColumnConstraint::is_required`,
  `backup.rs:865`) et une sauvegarde antérieure qui ne la porte pas s'importe en la prenant à son défaut ; les colonnes
  s'inscrivent néanmoins à `ABSENCES_ADMISES_EPIC_37` (`backup.rs:179`), qui les **garde** (test : la colonne existe,
  n'est pas obligatoire, la migration la crée).
- **Ordre des migrations voisines** : TVA-4b pose `20261215000001_vat_return_payment.sql` (renumérotée, C-0-12 de son
  registre), l'Epic 86 `20261218000001` ; celle-ci porte `20261216000001` et passe donc **après** la première, publiée
  par la v0.27.0, et **avant** la seconde (renommée de `20261214000001` en `20261216000001` le 2026-12-18, décision du
  coordinateur, avant publication : sous l'ancien nom elle aurait été appliquée hors d'ordre en production). Le 108 de cette
  fiche vaut pour cette branche seule : à l'intégration d'une migration voisine (TVA-4b, 86), les compteurs de
  l'audit (`:17`, `:133`, partition) et de `migrations_upgrade_path.rs` (total asserté, fenêtre `total - N`)
  **se recomptent depuis la source**, la ligne de l'audit restant à sa place triée (entre `20261211000001` et la
  suivante).
- Epic 70 du mainteneur (`origin/epic/70-factures-recurrentes`) : sa migration `20261202000001_product_prices.sql`
  ajoute `products.product_type` et la table `product_prices`. Horodatage antérieur au nôtre : à l'intégration, elle
  passe avant ; aucune colonne commune ; le squash et les compteurs se recomptent après fusion.

## Acceptance Criteria

### La migration

1. **AC-1** — `crates/kesh-db/migrations/20261216000001_vat_documents.sql`, **DDL seul**, crée exactement :

   | Table | Colonne | Type et contrainte |
   |---|---|---|
   | `products` | `vat_code_id` | `BIGINT NULL`, FK `fk_products_vat_code` → `vat_codes(id)` `ON DELETE RESTRICT` (le patron de `journal_entry_lines`, `20261204000001`) |
   | `products` | `price_type` | `VARCHAR(8) NOT NULL DEFAULT 'net'`, `CONSTRAINT chk_products_price_type CHECK (BINARY price_type IN (BINARY 'net', BINARY 'gross'))` |
   | `invoice_lines` | `vat_code_id`, `price_type` | idem (FK `fk_invoice_lines_vat_code` `ON DELETE RESTRICT`, `CHECK` `chk_invoice_lines_price_type`) ; ligne non chiffrée : `vat_code_id` NULL exigé par une **nouvelle** contrainte `chk_invoice_lines_unpriced_no_vat_code CHECK (line_type = 'priced' OR vat_code_id IS NULL)`, à côté de `chk_invoice_lines_unpriced_neutral` qui ne se modifie pas (P8) |
   | `credit_note_lines` | `vat_code_id`, `price_type` | idem (`fk_credit_note_lines_vat_code`, `chk_credit_note_lines_price_type`, `chk_credit_note_lines_unpriced_no_vat_code`, même forme) |
   | `invoices` | `vat_rounding` | `VARCHAR(10) NOT NULL DEFAULT 'per_line'`, `chk_invoices_vat_rounding CHECK (BINARY vat_rounding IN (BINARY 'per_line', BINARY 'per_rate'))` |
   | `invoices` | `supply_country` | `CHAR(2) NULL`, `chk_invoices_supply_country CHECK (supply_country IS NULL OR BINARY supply_country REGEXP '^[A-Z]{2}$')` — **`BINARY` obligatoire** : sous `utf8mb4_unicode_ci`, la forme sans `BINARY` de `companies.country` (`20260418000001`) laisse passer `ch` (`20261205000002`, en-tête § 1) |
   | `invoices` | `customer_vat_number` | `VARCHAR(32) NULL` |
   | `credit_notes` | `vat_rounding` | comme `invoices` (`chk_credit_notes_vat_rounding`) |
   | `supplier_invoices` | `prices_include_vat` | `TINYINT(1) NOT NULL DEFAULT 0` (sans `CHECK`, comme les autres booléens de la table) |
   | `supplier_invoice_lines` | `vat_code_id` | `BIGINT NULL`, FK `fk_supplier_invoice_lines_vat_code` → `vat_codes(id)` `ON DELETE RESTRICT` |
   | `supplier_invoice_lines` | `vat_amount` | `DECIMAL(19,4) NULL`, `chk_supplier_invoice_lines_vat_amount CHECK (vat_amount IS NULL OR vat_amount >= 0)` |
   | `supplier_invoice_lines` | `declared_base_amount` | `DECIMAL(19,4) NULL`, `chk_supplier_invoice_lines_declared_base CHECK (declared_base_amount IS NULL OR declared_base_amount > 0)` ; aucun `CHECK` croisé avec `vat_amount` (le Rust contrôle, C-2-4) |
   | `contacts` | `vat_number` | `VARCHAR(32) NULL` |
   | `company_invoice_settings` | `default_product_price_type` | `VARCHAR(8) NOT NULL DEFAULT 'net'`, `chk_cis_default_product_price_type`, même forme que `price_type` |
   | `company_invoice_settings` | `price_display` | `VARCHAR(8) NOT NULL DEFAULT 'net'`, `CONSTRAINT chk_cis_price_display CHECK (BINARY price_display IN (BINARY 'net', BINARY 'gross'))` — affichage HT ou TTC à l'écran et sur les factures (plan, point 13, seconde moitié). **Colonne de la story 8.3 de l'Epic 88, posée ici** (C-0-8 du registre du reste de l'Epic 88, cité par sa fiche 88-3a ; nom et contrainte repris de son AC-13, qui ne pose pas de migration si elle la trouve) : **aucun comportement en 85** (ni route, ni écran, ni lecture par une règle), la valeur `gross` est admise par le `CHECK` dès maintenant (principe 7) |

   Index : `(vat_code_id)` est créé par chaque FK (InnoDB) ; aucun autre index n'est requis par l'epic (les lectures
   se font par document). Aucune donnée écrite (aucun `UPDATE`/`INSERT`).
   **Forme du fichier** : un seul `ALTER TABLE` par table, colonnes en `ADD COLUMN <nom> …` (mot-clé `ADD COLUMN`
   suivi d'un espace, pour la garde des absences admises, AC-7), contraintes et FK dans le même `ALTER` ; le SQL qui
   défait la migration en tête du fichier, en commentaire (patron de `20261204000001` et `20261211000001`). Le DDL
   n'étant pas transactionnel, un échec au milieu laisse les premières tables posées (re-exécution : 1060) : la
   ligne d'audit le dit (AC-3). Pas de `IF NOT EXISTS` (patron des migrations récentes, `tracked-by-sqlx`).
   Aucun dépôt ne contrôle que le code TVA appartient à la société de la pièce (la FK ne peut pas l'exprimer) :
   aucune route n'expose `vat_code_id` avant 85-4a et 85-7a, qui portent `VAT_CODE_NOT_FOUND` (multi-société).
   ⚠️ **Ligne de TVA seule** (TVA d'importation, 85-7a) — **confirmé au code, rien à attendre de 85-7a** :
   `supplier_invoice_lines` impose `quantity > 0`, `unit_price > 0`, `line_total > 0` et `vat_rate` entre 0 et 100
   (`20260628000001_supplier_invoices.sql:96-99`), et `purchase_line_total` (`purchase.rs:60`) est la seule
   définition de `line_total = quantity × unit_price`. Une ligne de TVA seule est donc : `quantity = 1`,
   `unit_price = line_total = montant de la TVA` (strictement positif : une TVA nulle ne s'écrit pas),
   `vat_rate = 0` (la ligne n'a pas de TVA propre), `declared_base_amount` = la base déclarée. Aucune contrainte
   existante ne s'y oppose et aucune n'est modifiée (C-2-4).
2. **AC-2** — **P1–P4** : aucune opération de la liste P3 (`DROP`, `RENAME`, `MODIFY`, `CHANGE`) ; colonnes nullables
   ou à défaut, contraintes neuves sur colonnes neuves : **non breaking**, `kesh_version_min_required` inchangé (aucun
   `UPDATE _kesh_version`). Une contrainte `CHECK` neuve sur une table existante ne rejette aucune ligne existante
   (valeurs par défaut conformes) : à prouver par un test sur une base peuplée (AC-8).
3. **AC-3** — **P5** : ligne de la migration dans `docs/migrations-idempotence-audit.md`, verdict `tracked-by-sqlx`
   avec justification (1060 pour une colonne déjà présente, DDL non transactionnel, SQL de retour en tête du
   fichier, *DDL seul ⇒ ni registre ni exemption*, absences admises, non breaking) ; en-tête `(108 migrations)`
   (`:17`) et ligne `Total` (`:133`) portés à 108 et la ventilation complétée (`+ 1 Story 85-2`) ; compteurs de
   partition **recomptés depuis le tableau** (`grep -c '^| \`20'`, `ls … | wc -l`) : `tracked-by-sqlx` 93 → 94,
   `yes` 14, `no` 0 (somme = 108).
4. **AC-4** — **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` ; chaque site inspecté
   (`migrations_upgrade_path.rs` : compte asserté `107` → `108` (`:157`, message `:158`, commentaires `:51`, `:171`,
   `:181`) ; fenêtre positionnelle `total - 73` → `total - 74` (`:49`, `:68`, `:274`, message `:277`) et ses mots « 73 » des commentaires (`:69` « les **73** », `:163` « les 73 dernières », `:178` « les 73 restantes ») → 74, la frontière
   restant à 34 (`108 - 74`), avec sa ligne de commentaire datée « Story 85-2 : 73 → 74 »). Liste au Dev Agent
   Record. Si l'Epic 70 ou un autre epic à migration entre dans la branche avant, ces deux nombres se recomptent à
   l'intégration.
5. **AC-5** — **P7** : migration DDL seul, donc non détectée par `every_data_backfill_migration_is_triaged` ; le
   vérifier (le test passe sans entrée). Aucune entrée au registre de rejeu.
6. **AC-6** — **P8** : le fichier ne se modifie plus après sa fusion dans la branche d'epic ; `migrations.sha384`
   reçoit sa ligne (`version empreinte`) ; le squash `crates/kesh-db/test-schema/0001_schema_squash.sql` **se régénère**
   (`scripts/regen-test-schema.sh`, il ne s'édite jamais : `test-schema/README.md`) et `test_schema_guard.rs` reste
   vert (le squash égale le schéma réel).

### Sauvegarde et import

7. **AC-7** — Les **dix-sept** colonnes du tableau de l'AC-1 (`price_display` comprise) s’inscrivent à `ABSENCES_ADMISES_EPIC_37` (`Absence::Colonne`, migration
   `20261216000001`) : la garde existante vérifie qu'elles existent, ne sont pas obligatoires et sont créées par la
   migration. Une sauvegarde de la version précédente (sans ces colonnes) s'importe ; les colonnes y prennent leur
   défaut (`net`, `per_line`, `0`, NULL ; `price_display` : `net`) — c'est exactement le comportement des pièces existantes (C-0-6). Test
   d'import d'une sauvegarde sans les colonnes. **Export d'installation** (`.keshbackup`, `backup::export_table`) : générique, colonnes lues à
   `information_schema` — rien à écrire ; une ligne de test d'aller-retour des colonnes neuves suffit. **Export de
   souveraineté** (CSV global, `kesh-api/src/exports/`) : **il n'est PAS générique** — chacune des neuf tables est
   dans `TABLES_EXPORTEES` (`global.rs:126-170`) avec un sérialiseur à en-tête explicite (`serialize_products_csv`,
   `serialize_invoices_csv`, …, `csv_tables.rs`) et la garde de colonnes de `csv_tables.rs`
   (`chaque_colonne_du_schema_est_exportee_ou_ecartee`, `:3309`, relevé des manques `:3471-3487`) **rougit tant
   qu'un en-tête ne porte pas une colonne neuve de la base**. Donc, dans cette story : chaque sérialiseur des neuf
   tables ajoute ses colonnes neuves **en fin de ligne** (les colonnes d'avant ne bougent pas, patron de 81-1c
   AC-15), `fmt_opt_i64`/`fmt_opt_str`/`fmt_bool`/`fmt_opt_decimal_scale` selon le type ; le test d'en-tête
   exhaustif (`serialize_invoices_csv_header_exhaustif`, `:2614`, le seul de ce nom) et `exports_global_e2e.rs` —
   qui exige `line_type` en dernière colonne de `invoice_lines.csv` et `credit_note_lines.csv` (`:680-689`) : la
   dernière colonne devient la dernière colonne neuve, `created_at`/`line_type` restant à leur place relative — /
   `admin_full_export_e2e.rs` suivent ; `docs/api-external.md` décrit l'ordre des colonnes du CSV (une phrase par
   table). Les CSV sont des données de l'utilisateur (conservation) : un code TVA de ligne absent de l'export serait
   une pièce incomplète.

### Entités et dépôts (persistance seule)

8. **AC-8** — Entités (`crates/kesh-db/src/entities/`) : champs neufs typés — `price_type: PriceType` (enum Rust
   `Net`/`Gross`, `as_str`/`FromStr`, toutes les valeurs), `vat_rounding: VatRounding` (`PerLine`/`PerRate`),
   `vat_code_id: Option<i64>`, `vat_amount`/`declared_base_amount: Option<Decimal>`, `supply_country:
   Option<String>`, `customer_vat_number`/`vat_number: Option<String>`, `prices_include_vat: bool`,
   `default_product_price_type: PriceType`, `price_display: PriceDisplay` (`Net`/`Gross`, C-2-9) ; les deux derniers
   sur `CompanyInvoiceSettings` et sur `CompanyInvoiceSettingsUpdate`. Les enums vivent dans `kesh-core` (types purs, sans I/O, donc sans
   `sqlx`), à côté des types TVA existants (`accounting/vat_codes.rs`), et sont réutilisés par 85-3 (pied) et 85-4a.
   Lecture en base : `#[sqlx(try_from = "String")]` sur le champ de l'entité (`TryFrom<String>` = `FromStr`, refus
   d'une valeur inconnue en `DbError`), écriture par `.bind(x.as_str())`. Test unitaire par enum : toutes les
   valeurs, aller-retour `as_str`/`FromStr`, valeur inconnue refusée.
9. **AC-9** — Dépôts : les listes de colonnes partagées (`invoices::LINE_COLUMNS`, colonnes des articles, des
   avoirs, des factures fournisseur et de leurs lignes, des contacts, des réglages) lisent les colonnes neuves ; les
   `INSERT` écrivent les colonnes neuves avec la valeur portée par les structures `New…` (défauts : NULL, `net`,
   `per_line`, `false`). **Aucune règle** : pas de proposition de code, pas de contrôle (85-4a, 85-5, 85-7a). Les sites
   qui construisent ces structures (routes, tests, seed `kesh-seed`) passent les défauts.
   **Qui écrit quoi** (C-2-6 — sans cette règle, un `PUT` de brouillon remettrait à leur défaut des valeurs posées
   ailleurs) :
   - `invoices.vat_rounding`, `credit_notes.vat_rounding` : écrits par l'`INSERT` seulement, **jamais** par
     l'`UPDATE` générique d'un brouillon (`InvoiceUpdate` n'a pas ce champ ; un avoir n'a pas de brouillon modifiable) ;
   - `supplier_invoices.prices_include_vat` : convention de saisie **modifiable sur le brouillon** (85-7a AC-1) ;
     l'`INSERT` et l'`UPDATE` du brouillon (`supplier_invoices.rs:1159`, alimenté par la même `NewSupplierInvoice`)
     l'écrivent tous deux ; les routes passent `false` tant que 85-7a ne l'expose pas (aucune route ne pose `true`
     avant elle : rien ne se perd) ;
   - `invoices.supply_country` et `customer_vat_number` : posés par la validation, effacés par la dévalidation
     (85-4a) ; **ni `InvoiceUpdate` ni l'`INSERT` des brouillons ne les portent** (colonnes lues, `NULL` à la création :
     seule exception à la phrase « les `INSERT` écrivent les colonnes neuves » ci-dessus) ;
   - lignes (`invoice_lines`, `credit_note_lines`, `supplier_invoice_lines`) : réécrites en entier avec leur
     `vat_code_id`, `price_type` (et `vat_amount`, `declared_base_amount`) à chaque enregistrement ;
   - `products`, `contacts`, `company_invoice_settings` : `ProductUpdate`, `ContactUpdate`,
     `CompanyInvoiceSettingsUpdate` portent les champs neufs (remplacement complet, lecture-puis-écriture par la route,
     version optimiste inchangée) ; les `UPDATE` partiels des réglages (comptes désignés, numérotation) ne les touchent pas.
   **Instantanés d'audit** (écrits à la main, `json!`, pas par sérialisation de l'entité) : `product_snapshot_json`
   (`products.rs:38`), `contact_snapshot_json` (`contacts.rs:48`), `invoice_snapshot_json` (`invoices.rs:107`),
   `credit_note_snapshot_json` (`credit_notes.rs:56`), `snapshot_json` (`supplier_invoices.rs:98`),
   `settings_snapshot_json` (`company_invoice_settings.rs:188`) portent les colonnes neuves (clés camelCase, lignes
   comprises) : la piste de contrôle suit la persistance ; 85-4a et 85-7a s'y appuient et ne les réécrivent pas.
   Un test par instantané. **Réglages** : `settings_snapshot_json` porte `defaultProductPriceType` et `priceDisplay` ;
   `CompanyInvoiceSettingsUpdate` (`entities/company_invoice_settings.rs:85`) porte `default_product_price_type` et
   `price_display`, écrits par l'`UPDATE` complet (`company_invoice_settings.rs:623`) ; ⚠️ **`is_no_op_change`
   (`company_invoice_settings.rs:406`) compare chaque champ de l'`Update` à l'état avant** : sans les deux champs neufs,
   un `PUT` qui ne change que le type de prix par défaut ou l'affichage serait jugé « sans changement » (rien d'écrit,
   version non incrémentée, aucune entrée d'audit) — comme le plafond du règlement groupé avant sa ligne
   (`:427-429`). Les deux champs s'y ajoutent, avec un test par champ. `is_blank` (`:1537`) ne change pas (il ne
   regarde que les comptes). **Copies d'identité** (aucune règle, mêmes valeurs) : `create_credit_note`
   (`credit_notes.rs:396`, `INSERT` de l'avoir `:828`, des lignes `:860`) recopie `vat_code_id` et `price_type` de la ligne de facture et `vat_rounding` de la facture
   (une contre-passation annule exactement, C-0-6 ; 85-5 y bâtit la règle et ses tests). **Aucune duplication ni
   conversion de facture n'existe dans le code** (relevé au `grep`, comme 85-3 AC-9 et C-3-2) : rien à recopier
   ailleurs ; une création future passe par `invoices::create` et reçoit la règle de 85-3.
10. **AC-10** — Inventaire clos des chemins d'écriture de ces tables (`grep -rn "INSERT INTO \(products\|invoice_lines\|credit_note_lines\|invoices\|credit_notes\|supplier_invoices\|supplier_invoice_lines\|contacts\|company_invoice_settings\)"`
    et `UPDATE …`) : chaque site écrit les colonnes neuves ou est justifié (un `UPDATE` partiel qui ne les touche pas
    n'a pas à les écrire, AC-9) ; liste au Dev Agent Record. Import de pièces (factures fournisseur importées),
    création d'avoir, seed de démonstration (`kesh-seed/src/pieges.rs`, `insert_with_defaults_in_tx`) compris. **Inventaire clos des
    lectures** : toute liste de colonnes qui alimente un `FromRow` des neuf entités (`LINE_COLUMNS`, `INVOICE_COLUMNS`,
    `FIND_INVOICE_SCOPED_SQL`, `FIND_SCOPED_SQL` et `SUPPLIER_INVOICE_COLUMNS_SI` des factures fournisseur, `COLUMNS`
    des articles, contacts, réglages, avoirs et leurs lignes, jointures à alias `cnl.`/`si.`/`i.`) est relevée par
    `grep -rn "FROM \(products\|invoice_lines\|credit_note_lines\|invoices\|credit_notes\|supplier_invoices\|supplier_invoice_lines\|contacts\|company_invoice_settings\)"`
    et chaque site lit les colonnes neuves ou est justifié : une liste oubliée ne rougit qu'à l'exécution (« no column
    found »). **Volume** : environ 440 littéraux `New… {` et 490 avec les `…Update {`, dans une centaine de fichiers
    (dont ~50 de `crates/kesh-api/tests/`), relevés par `grep -rnoE "\b(NewProduct|NewInvoice|…) \{" crates`, construisent ces structures. **Les littéraux d'entité** (`kesh_db::entities::Invoice {`, `Contact {`, `CreditNote {`,
    `InvoiceLine {`…) ne sont pas dans ce décompte : la forme `New…` ne les couvre pas, et un champ ajouté à l'entité
    casse leur compilation. Ils s'inventorient à part, au même titre que les autres sites (AC-10) : au moins dix-huit
    relevés, `kesh-api` (`exports/csv_tables.rs:2444`, `routes/invoice_pdf_service.rs:1352, 1383, 1450, 1603`,
    `routes/invoice_email.rs:1659, 1688, 1753`, `routes/credit_notes.rs:444, 475, 509`) et `kesh-db`
    (`repositories/invoices.rs:3304`, `repositories/credit_notes.rs:1194`), **plus deux déstructurations exhaustives
    sans `..`** (`let Invoice { … } = fiche.facture;`, `services/factures.rs:402`, et `let Contact { … } = c;`,
    `mcp/outils/contacts.rs:144`), **plus trois littéraux des tests des crates `kesh-reconciliation`
    (`matching.rs:333, 362`) et `kesh-db` (`repositories/reconciliation.rs:1610`)** : un champ ajouté à l'entité les
    casse aussi, et la compilation oblige à décider si la nouvelle colonne est exposée (type de sortie de l'agent,
    `ContactSortie` et `FicheFactureSansFichier`) ou écartée par `_` ; liste à reprendre par la commande de
    relevé des entités (`grep -rnE "(entities::)?(Invoice|InvoiceLine|CreditNote|Contact|Product|CompanyInvoiceSettings) \{"`,
    hors `struct`, `enum` et variantes, y compris les formes `let Entité { … } =`). La mise à jour est mécanique et se mesure par la compilation, sans
    changement de comportement (C-2-7).

### Tests (AC-11)

- `migration_vat_documents_colonnes_et_contraintes` — (squash, patron de `vat_returns_schema.rs`) `information_schema` : colonnes, types, défauts, FK,
  `CHECK` (valeur hors liste refusée : `price_type = 'brut'`, `vat_rounding = 'x'`, `supply_country = 'ch'`,
  `vat_amount = -1`, `price_display = 'brut'`, `default_product_price_type = 'x'`).
- `migration_vat_documents_base_peuplee` — (vrai `MIGRATOR` : dans `migrations_upgrade_path.rs`, déjà inscrit à
  `ALLOWED_REAL_MIGRATOR_FILES`, sinon le fichier s'y inscrit) base peuplée par les migrations précédentes (articles, factures validées,
  avoirs, factures fournisseur, contacts) : la migration passe, chaque ligne prend son défaut, aucun total ne change
  (`INVOICE_TTC_DERIVED_SQL` identique avant et après).
- `ligne_non_chiffree_sans_code` — ligne de commentaire avec `vat_code_id` : refusée par la contrainte neuve.
- Aller-retour de chaque dépôt (créer, lire, mettre à jour) avec les colonnes neuves ; `PUT` des réglages qui ne change
  que `default_product_price_type` ou que `price_display` : écrit, version incrémentée, audit (`is_no_op_change`, AC-9).
- `import_sauvegarde_sans_colonnes_tva_documents` (AC-7) ; en-têtes du CSV global et garde de colonnes (AC-7) ;
  un test par instantané d'audit et par règle « qui écrit quoi » (un `PUT` de brouillon `per_rate` garde `per_rate`).
- `migrations_upgrade_path` (108), `test_schema_guard`, `every_data_backfill_migration_is_triaged`,
  la garde de `ABSENCES_ADMISES_EPIC_37`.

**Mutations** : (M1) retirer une valeur d'un `CHECK` → le test de contraintes rougit ; (M2) omettre une colonne d'une
liste partagée → l'aller-retour rougit ; (M3) laisser `InvoiceUpdate` écrire `vat_rounding` → le test « qui écrit quoi »
rougit ; (M4) retirer `BINARY` de `supply_country` → `'ch'` est accepté et le test de contraintes rougit ; (M5) ne pas ajouter `price_display` à `is_no_op_change` → le test du `PUT` à champ seul rougit.

## Tâches

- [x] T1 — Tests (AC-11) d'abord.
- [x] T2 — Migration, squash, `migrations.sha384`, audit (compteurs recomptés).
- [x] T3 — Enums `kesh-core`, entités, dépôts, sites de construction, seed.
- [x] T4 — Sauvegarde (absences admises), export de souveraineté (neuf sérialiseurs, en-têtes, garde, `docs/api-external.md`), instantanés d'audit, inventaires clos (écritures et lectures).

## Dépendances

- **Epic 84 terminé** dans la branche (migration `20261211000001` présente ; C-0-1).
- Attendu par **85-3** (enums `PriceType`, `VatRounding`), **85-4a** (colonnes des articles, lignes, factures,
  contacts, réglages), **85-5** (lignes d'avoir, `credit_notes.vat_rounding`), **85-7a** (colonnes fournisseur),
  **8.3 de l'Epic 88** (aucune migration : `price_type` à deux valeurs, `vat_rounding`, `default_product_price_type`,
  `price_display`).

## Dev Notes

- Modules : `kesh-db` (migration, squash, entités, dépôts, `backup.rs`, tests), `kesh-core` (deux enums), `kesh-seed`
  (défauts), `kesh-api` (export CSV de souveraineté, sites de construction des structures, tests),
  `docs/migrations-idempotence-audit.md`, `docs/api-external.md` (ordre des colonnes du CSV). Les routes de `kesh-api`
  ne changent que là où elles construisent les structures (défauts) ; **aucune forme de réponse JSON d'une route ne
  change** (les réponses sont des DTO propres, `ProductResponse`, `InvoiceResponse`…, non les entités).
- Un contrôle visible ? Aucun : ni captures, ni i18n, ni manuel (le manuel d'administration n'est touché que par les
  notes de version, à la release).

### Dérogation à la règle de splitting (C-2-7)

Cinq modules sont touchés (`kesh-db`, `kesh-core`, `kesh-seed`, `kesh-api`, documentation) et une centaine de fichiers, mais **un
seul changement** : poser des colonnes et les faire lire et écrire partout, sans règle. La scinder (migration d'un
côté, dépôts de l'autre) laisserait la branche d'epic sans base verte entre les deux : un squash régénéré sans
sérialiseurs à jour rougit `chaque_colonne_du_schema_est_exportee_ou_ecartee` (`csv_tables.rs:3309`, qui lit le
squash), et les sérialiseurs lisent les champs des entités ; des entités qui lisent des colonnes sans migration
rougissent toute la suite à l'exécution (`test_schema_guard` ne dépend pas des entités : il compare le squash au
schéma réel). L'epic est déjà à dix stories (borne). Risque accepté : la story est **mécanique** (aucune règle à
juger), son effort est l'inventaire des sites ; la revue relit les inventaires (AC-10), non une logique. Si la fiche
se découpait malgré tout, la seule coupe verte est : 85-2a migration + squash + audit + absences admises + enums +
champs des entités, leurs littéraux de construction (les dix-huit relevés à l'AC-10, déstructurations et tests comprises) et lectures (`FromRow`, listes de colonnes) + export CSV ; 85-2b écritures (`New…`/`…Update`,
`INSERT`/`UPDATE`, ~440 sites de construction), instantanés d'audit, copie de l'avoir.
- Patron des `CHECK` : `BINARY … IN` (`vat_settings.sql`, `20261211000001_vat_returns.sql`) ; `BINARY … REGEXP
  '^[A-Z]{2}$'` (`20261205000002_vat_jurisdiction.sql`, `jurisdiction`) — **pas** `companies.country`, sans `BINARY`
  (AC-1).
- Interdit (P8) : ne jamais retoucher une migration appliquée ; ne pas modifier `chk_*_unpriced_neutral` (nouvelle
  contrainte à côté).

## Choix autonomes et questions produit

- **C-2-1** — `price_type` en `VARCHAR` vérifié par `CHECK` à deux valeurs plutôt qu'un booléen : un troisième type
  (listes de prix, plan point 15) s'ajouterait par une migration qui élargit le `CHECK` (breaking à la lettre) ; un
  booléen aurait le même défaut. Les deux valeurs couvrent la décision du 2026-12-06 ; les listes de prix sont
  reportées et iront dans une table à part (pas un troisième type de ligne).
- **C-2-2** — `vat_rounding` figé par pièce (registre C-0-6), défaut `per_line` pour toutes les lignes existantes.
- **C-2-3** — `contacts.vat_number` et `invoices.customer_vat_number` en `VARCHAR(32)` sans `CHECK` de forme : la
  forme dépend du pays (contrôle en Rust, 85-4a, seulement pour un numéro suisse ; C-0-11).
- **C-2-4** — `supplier_invoice_lines.declared_base_amount` pour la ligne de TVA seule (TVA d'importation, plan
  point 9), au lieu d'une ligne de base fictive : même sens que `journal_entry_lines.vat_base_amount`. **Forme de la
  ligne de TVA seule fixée ici** (une migration appliquée ne se modifie plus, P8 : on ne laisse pas à 85-7a une
  condition que seul le code tranche) : `quantity = 1`, `unit_price = line_total = TVA` (> 0), `vat_rate = 0`,
  `declared_base_amount` = base ; les contraintes `> 0` existantes la tiennent, rien n'est assoupli. Alternatives
  écartées : assouplir `chk_supplier_invoice_lines_line_total_positive` (un `MODIFY` du patron P3, et une ligne à
  zéro sans sens) ; `CHECK` croisé `declared_base_amount ⇒ vat_amount` (figerait un choix d'écran de 85-7b).
  Réversibilité : une colonne de plus par migration, jamais un retrait.
- **C-2-5** — `invoices.prices_include_vat` non créée (registre C-0-5).
- **C-2-6** — **Qui écrit quoi** (AC-9) : les colonnes « figées sur la pièce » (`vat_rounding`, `supply_country`,
  `customer_vat_number`) ne sont écrites que par l'`INSERT` ou par la transition qui les pose, jamais par l'`UPDATE`
  générique d'un brouillon. `prices_include_vat` n'en est pas : convention de saisie, modifiable sur le brouillon
  (85-7a AC-1), écrite par l'`INSERT` et l'`UPDATE` du brouillon (même structure `NewSupplierInvoice`). *Révisé à la
  validation P2* : la P1 l'avait rangée parmi les colonnes figées, contre 85-7a. Motif : `InvoiceUpdate` (`entities/invoice.rs:152`) alimente
  l'`UPDATE` de `invoices.rs:1419` ; s'il portait `vat_rounding`, chaque `PUT` d'un brouillon `per_rate` le
  remettrait à `per_line`, en silence. Alternative écartée : champ `Option` « inchangé » dans `InvoiceUpdate`
  (deux sémantiques par champ). Réversible tant que 85-3 n'est pas développée.
- **C-2-7** — Dérogation à la règle de splitting (Dev Notes) et volume mécanique des sites de construction.
- **C-2-8** — Export de souveraineté et instantanés d'audit **dans 85-2**, non dans 85-4a/85-7a : la garde de
  colonnes du CSV (`chaque_colonne_du_schema_est_exportee_ou_ecartee`, `csv_tables.rs:3309`) rougit dès la
  migration (`backup_inventory_matches_schema`, `backup.rs:1322`, ne compare que les **tables** : aucune table neuve,
  il reste vert), et la piste de contrôle doit suivre la persistance (même transaction, mêmes dépôts). 85-4a (AC-2 : « l'entrée d'audit porte les champs neufs »)
  et 85-7a s'y appuient.
- **C-2-9** — `price_display` (demande de l'Epic 88, story 8.3) posée dans **cette** migration plutôt que dans une
  migration de 88-3a : une seule migration pour l'Epic 85 (C-0-2) et aucune pour 8.3 (la fiche 88-3a la prévoit
  conditionnelle). Type `VARCHAR(8)` à `CHECK` `net`/`gross` (comme `price_type`, C-2-1), défaut `net` = comportement
  actuel ; ni route ni écran ici (le `GET`/`PUT` des réglages l'exposera en 8.3, patron « absent du corps : préservé »
  de 85-4a AC-13). **Enum distinct** `PriceDisplay` (`Net`/`Gross`) dans `kesh-core`, à côté de `PriceType` : ce
  n'est pas le même concept (type de prix d'une ligne ou d'un article, contre affichage d'une société), et les deux
  évolueront séparément. Alternative écartée : réutiliser `PriceType`. Réversibilité : la colonne est posée avec ses
  deux valeurs ; une valeur de plus passerait par une migration.
- **Q-2-1** — **`vatCodeSource` n'est pas persisté** (85-4a AC-4 : `entered`, `article`, `account`, `equivalence`).
  Décision : aucune colonne ; la provenance se rend dans la réponse de l'enregistrement et de la proposition, non à la
  relecture d'un brouillon (une provenance relue serait fausse dès que l'article ou le compte change, principe 1).
  Si 85-4b veut la montrer à la réouverture, elle doit le dire **avant** la fusion de 85-2 (P8) : ce serait une
  colonne `vat_code_source VARCHAR(16) NULL` sur `invoice_lines`, à ajouter à la migration tant qu'elle n'est pas
  fusionnée. Tranché sans attendre, comme le dirait la conception (le code est copié, sa provenance est de la
  présentation).
- **C-2-10** (développement) — `products::is_no_op_change` compare aussi `vat_code_id` et `price_type`. Contexte :
  `ProductUpdate` porte les deux champs et l'`UPDATE` les écrit ; sans la comparaison, un `PUT` qui ne changerait
  qu'eux serait jugé « sans changement » (même défaut que celui que l'AC-9 corrige pour les réglages). La fiche
  laissait `vat_code_id` à 85-4a et `price_type` à 88-3a2 (issues à transmettre) : la comparaison posée ici ne les
  gêne pas (elles la trouvent faite). Même geste pour `contacts::is_no_op_change` (`vat_number`) et pour
  l'égalité des lignes d'un brouillon de facture (`vat_code_id`, `price_type`). Réversible (une ligne chacune).
- **C-2-11** (développement) — Routes : la création (`POST` article, contact, facture, facture fournisseur) passe les
  défauts ; le `PUT` (article, contact, réglages) passe la **valeur lue** pour les champs neufs (remplacement
  complet sans exposition : rien ne s'efface avant 85-4a et l'Epic 88). Exception écrite par la fiche : le brouillon
  fournisseur passe `prices_include_vat = false` à la création comme à la modification (aucune route ne pose
  `true` avant 85-7a).
- **C-2-12** (développement) — Agent MCP : les deux déstructurations exhaustives (`FicheFactureSansFichier`,
  `ContactSortie`) **écartent** les colonnes neuves par `_` ; leur exposition à l'agent se décide avec la story qui
  les sert (85-4a). Aucune forme de sortie ne change. Alternative écartée : les exposer dès maintenant (champ
  toujours à son défaut, sans règle).
- **C-2-13** (développement) — Les trois énumérations vivent dans `kesh-core/src/accounting/vat_documents.rs`,
  déclarées par une seule macro (`as_str`, `Display`, `FromStr`, `TryFrom<String>`, `ALL`, défaut = défaut de la
  colonne), avec l'erreur `UnknownVatDocumentValue` qui nomme le type. Les champs neufs des entités et des
  structures `New…` portent `#[serde(default)]` (désérialisation JSON d'avant, tests compris). Les sites de
  construction écrivent `Default::default()` pour les énumérations (aucun import ajouté dans une centaine de
  fichiers).
- **C-2-14** (développement) — Les quatre clés neuves vers `vat_codes` (`products`, `invoice_lines`,
  `credit_note_lines`, `supplier_invoice_lines`) sont inscrites à `vat_codes::EMPLOIS` (et non aux clés « qui ne
  sont pas des emplois ») : un code porté par un article ou par une ligne de document est employé, comme le code
  par défaut d'un compte et la ligne d'écriture. Exigé par la garde `toute_cle_vers_vat_codes_est_triee`. Sans effet
  avant 85-4a (aucune route ne pose ces codes). Alternative écartée : ranger le code d'article parmi les non-emplois
  (un code proposé qu'on supprimerait laisserait des articles sans code, en silence). À confirmer par 85-4a.

## Notes de version

- ⚠️ Migration : **sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents). Non
  breaking, `kesh_version_min_required` inchangé ; le retour à la version précédente passe par la sauvegarde.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff). Statut `drafted`.
- 2026-12-10 — Validation P1 : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW avant remédiation ; passe complète, modèle A.
  Remédié dans la fiche : export CSV de souveraineté non générique (neuf sérialiseurs, garde de colonnes, AC-7, C-2-8) ;
  `supply_country` sans `BINARY` laissait passer `ch` contre son propre test (AC-1) ; l'`UPDATE` générique d'un
  brouillon aurait remis `vat_rounding` à son défaut (AC-9, C-2-6) ; condition de 85-7a sur la ligne de TVA seule
  tranchée au code, forme fixée (AC-1, C-2-4, P8) ; instantanés d'audit et inventaire des lectures `FromRow` absents
  (AC-9, AC-10) ; volume (~340 littéraux, ~120 fichiers) sans dérogation de splitting (Dev Notes, C-2-7). LOW :
  noms des contraintes et FK, SQL de retour, forme `ADD COLUMN` de la garde des absences, squash régénéré et non
  édité, nombres de P6 (`107`→`108`, `total - 73`→`74`), test sur base peuplée au vrai `MIGRATOR`, copies d'identité
  (avoir, duplication), décodage des enums, provenance du code non persistée (Q-2-1). Statut laissé `drafted`
  (passe suivante requise : MEDIUM remédiés).
- 2026-12-10 — Validation P2 (ciblée sur la P1) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW avant remédiation ; passe
  ciblée, modèle B. MEDIUM : `prices_include_vat` rangée par la P1 parmi les colonnes figées, contre 85-7a AC-1
  (modifiable sur le brouillon ; l'`UPDATE` du brouillon, `supplier_invoices.rs:1159`, prend la même
  `NewSupplierInvoice`) — AC-9, C-2-6 ; copie « à la duplication d'une facture » prescrite pour un chemin qui
  n'existe pas (85-3 AC-9, C-3-2) — AC-9, AC-10 ; motif de la dérogation de splitting faux (`test_schema_guard` ne
  dépend pas des entités) et coupe de repli non verte (sérialiseurs sans entités), `backup_inventory_matches_schema`
  invoqué à tort (tables seules, `backup.rs:1322`) — Dev Notes, C-2-8. LOW : garde CSV citée à la mauvaise ligne
  (`:3309`), « tests d'en-tête et leurs sœurs » (un seul, plus l'E2E qui fixe `line_type` en dernier), ligne de
  `create_credit_note` (`:396`), patron `companies.country` resté aux Dev Notes, volume recompté (~440/~490, une
  centaine de fichiers), exception `supply_country` à la phrase générale des `INSERT`. Tous remédiés dans la fiche.
  Statut laissé `drafted` (passe suivante requise : MEDIUM remédiés).
- 2026-12-10 — Validation P3 (ciblée sur la P2, passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW ; le
  MEDIUM, remédié : la coupe de repli de la dérogation (« seule coupe verte », Dev Notes) comptait les « champs des
  entités » en 85-2a sans leurs littéraux de construction, qui ne figuraient à aucun inventaire (AC-10 ne comptait que
  `New…`/`…Update`) ; un champ ajouté à l'entité casse leur compilation (`kesh-api` : `exports/csv_tables.rs:2444`,
  `routes/invoice_pdf_service.rs:1352, 1383, 1450, 1603`, `routes/invoice_email.rs:1659, 1688, 1753`,
  `routes/credit_notes.rs:444, 475, 509` ; `kesh-db` : `repositories/invoices.rs:3304`,
  `repositories/credit_notes.rs:1194`). Ajoutés à AC-10 (volume) et à la coupe. Vérifié juste, aucun finding : les
  huit remédiations de la P2 (`supplier_invoices.rs:1159`, `update_draft_in_tx` prend `NewSupplierInvoice` ; avoir
  `credit_notes.rs:396/828/860` ; `csv_tables.rs:3309` et `:3471-3487` ; `serialize_invoices_csv_header_exhaustif`
  unique à `:2614` ; `exports_global_e2e.rs:680-689` ; `backup.rs:1322` ne compare que les tables ;
  `test_schema_guard` ne lit pas les entités ; `companies.country` sans `BINARY` ; `jurisdiction` avec `BINARY` ;
  aucune duplication de facture ; 85-7a AC-1 « modifiable sur le brouillon » ; 443 `New… {` dans 100 fichiers). Hors
  fiche, à reprendre ailleurs : `85-4a` cite encore « duplication » (l. 358 ; P2 l. 163) ; `epic-85` l. 75 ne dit pas
  que `prices_include_vat` est modifiable sur le brouillon. Statut laissé `drafted` (passe suivante requise : MEDIUM remédié).
- 2026-12-10 — Validation P4 (ciblée sur la P3, passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 0 LOW ; le
  MEDIUM, remédié : l'inventaire des littéraux d'entité de la P3 (treize sites, tous justes aux lignes citées) omettait
  deux déstructurations exhaustives sans `..` (`services/factures.rs:402`, `let Invoice { … } = fiche.facture` ;
  `mcp/outils/contacts.rs:144`, `let Contact { … } = c`) que l'ajout d'un champ d'entité casse à la compilation ;
  ajoutées à AC-10 (quinze relevés) et à la coupe de repli (valeur « treize » grepée : deux sites, tous traités).
  Statut laissé `drafted` (passe suivante requise : MEDIUM remédié).
- 2026-12-10 — Validation P5 (ciblée sur la P4, passe ciblée, modèle C) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, tous
  remédiés dans la fiche. Vérifiés justes : les deux déstructurations exhaustives (aucun `..` avant `} =`, types
  `kesh_db` importés), les dix-huit lignes citées par grep. LOW : l'AC-10 omettait trois littéraux d'entité des tests
  de `kesh-reconciliation` (`matching.rs:333, 362`) et de `kesh-db` (`repositories/reconciliation.rs:1610`), que la
  commande de relevé prescrite trouve — ajoutés, décompte passé à dix-huit (AC-10, coupe de repli) ; la parenthèse
  « sortie de l'agent, fiche sans fichier » nommait mal les types, désignés maintenant (`ContactSortie`,
  `FicheFactureSansFichier`). Statut passé à `ready-for-dev`.
- 2026-12-10 — Validation P6 (intégration de la reprise, passe d'intégration, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  2 LOW avant remédiation. Points intégrés : (4) colonne `company_invoice_settings.price_display` (AC-1, AC-7 — dix-sept
  colonnes —, AC-8, AC-9, tests, M5, C-2-9, dépendances) ; (5) ordre des migrations voisines (`20261214000001` avant
  `20261215000001` de TVA-4b et `20261218000001` de l'Epic 86 ; compteurs à recompter à leur intégration, Contexte).
  MEDIUM, remédié : `is_no_op_change` des réglages (`company_invoice_settings.rs:406`) compare champ à champ ; sans
  les champs neufs un `PUT` qui ne change que `default_product_price_type` ou `price_display` n'écrirait rien (AC-9,
  test, M5). LOW : instantané d'audit des réglages sans les deux clés neuves (AC-9) ; type Rust de `price_display`
  non dit (enum distinct `PriceDisplay`, C-2-9). Statut `drafted` (une passe ciblée suivra).
- 2026-12-10 — Validation P7 (ciblée sur la P6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, tous remédiés dans la fiche ;
  passe ciblée, modèle C. Vérifiés justes au code et aux branches : `is_no_op_change` (`company_invoice_settings.rs:406`,
  comparaison champ à champ), `settings_snapshot_json` (`:188`), `CompanyInvoiceSettingsUpdate` (entité `:85`), `UPDATE`
  complet (`:615`, colonnes jusqu'à `:625`), les deux `UPDATE` partiels (`:1926`, `:2136`) ; `ABSENCES_ADMISES_EPIC_37`
  (`backup.rs:179`), `is_required` (`:865`) ; `migrations_upgrade_path.rs` (`:51`, `:157`, `:158`, `:171`, `:181`,
  `total - 73` à `:274`) ; neuves `20261215000001` (TVA-4b, branche `epic/tva-4b-comptabiliser`) et `20261218000001`
  (Epic 86, branche `epic/tva-6-tdfn`) ; `chk_cis_price_display` et la colonne reprises de l'AC-13 de la fiche 88-3a
  (branche `epic/tva-8-reste`) ; export de souveraineté (`serialize_company_invoice_settings_csv`, `global.rs:146`,
  TABLES_EXPORTEES) ; point 13 du plan (affichage HT ou TTC). LOW, remédiés : AC-7 disait « les seize du tableau plus
  `price_display` » alors que le tableau porte dix-sept lignes, `price_display` comprise ; la ligne `price_display` du
  tableau de l'AC-1 n'était pas indentée et sortait de la liste ; « C-0-8 de l'Epic 88 » nommait un registre qui ne le
  porte pas (la référence est au registre du reste, fiche 88-3a) ; `is_blank` à `:1537` (non `:1535`, ligne de doc),
  plafond de `is_no_op_change` à `:427-429` (non `:428-430`) ; AC-4 omettait les trois mots « 73 » des commentaires
  (`:69`, `:163`, `:178`) que le passage à 74 rendrait faux. Statut passé à `ready-for-dev`.
- 2026-12-11 — Développement (agent de développement, mode non interactif). **Étape 0** : la fiche ne renvoie aucun
  point « au T0 / à l'étape 0 » et ne porte pas de section « Recontrôle à l'étape 0 » (relu : Change Log P1 à P7) ;
  `issues-a-ouvrir.md`, section « À transmettre » : une seule entrée touche 85-2 indirectement — « 85-4a corrige
  `products::is_no_op_change` pour `vat_code_id` et laisse `price_type` à 88-3a2 » ; décision : la comparaison des
  deux champs est posée ici (C-2-10), puisque `ProductUpdate` les écrit dès 85-2 ; à transmettre à 85-4a et 88-3a2
  (elles la trouvent faite). Fichier d'epic relu (noms partagés l. 64-78 : colonnes, types et défauts repris tels
  quels ; règle « une seule migration »). Registre : aucune décision C-0-* contredite. Développement : voir le Dev
  Agent Record. Statut `review`.
- 2026-12-11 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW. Remédiation :
  - **M-1 (mutations M1-M5 non jouées)** — jouées, chacune appliquée par l'outil d'édition, run ciblé
    `binary(vat_documents_schema) | binary(vat_documents_repositories)` sous `place.sh 2`, puis défaite (aucune
    n'est commitée ; `git status` propre après). Lot 1 (`e852/mut-lot1.log`, 7 exécutés, 4 échecs) : **M1** (`'gross'`
    retiré de `chk_products_price_type` au squash) → `migration_vat_documents_colonnes_et_contraintes` rouge
    (« products.price_type = 'gross' : attendu admis, reçu … chk_products_price_type ») et `articles_aller_retour`
    rouge ; **M3** (l'`UPDATE` du brouillon écrit `vat_rounding = 'per_line'`) →
    `factures_et_avoirs_aller_retour_et_qui_ecrit_quoi` rouge (`PerLine` ≠ `PerRate`) ; **M5** (`price_display` retiré
    d'`is_no_op_change`) → `reglages_put_d_un_seul_champ_neuf` rouge (version 2 au lieu de 3). Lot 2
    (`e852/mut-lot2.log`, 7 exécutés, 2 échecs) : **M2** (`price_type` retiré de `invoice_line_columns!`) →
    `factures_et_avoirs…` rouge (`ColumnNotFound("price_type")`) ; **M4** (`BINARY` retiré de
    `chk_invoices_supply_country` au squash) → `migration_vat_documents_colonnes_et_contraintes` rouge
    (« 'ch' : attendu le refus »). Chaque test rougit sur sa mutation ; les autres restent verts.
  - **L-1** — `docs/api-external.md` : la définition d'un code employé (`inUse`) et la ligne `VAT_CODE_IN_USE`
    citent les emplois de l'Epic 85 (article, lignes de facture, d'avoir, de facture fournisseur ; C-2-14).
  - **L-2** — manuel FR `exports-de-souverainete.tex` (rubrique « Les colonnes de TVA ») : un `\item` nomme les
    colonnes ajoutées aux neuf CSV (`.tex` seul, aucun PDF).
  - **L-3** — C-2-14 (code d'article ou de ligne « employé ») : **renvoyé à 85-4a pour confirmation** (question
    transmise ; rien ne change d'ici là, aucune route ne pose ces codes).
  - **L-4** — sans action (écart déclaré, contenu juste).
  - **L-5 (forme du squash)** — prémisse vérifiée : la forme normale du dépôt est celle de
    `scripts/normaliser-dump-schema.sh` (appelé par `regen-test-schema.sh`, présent sur cette branche ;
    `origin/main` porte la même forme `/*!50503 …*/`). C'est le squash de `epic/tva-5-documents` (régénéré par 84-1)
    qui est hors de cette forme. Vérifié : le squash de la branche d'epic passé par `normaliser-dump-schema.sh`, comparé
    au squash de 85-2 sans ses lignes de commentaire, ne diffère que par le DDL de 85-2 (colonnes, contraintes et clés
    neuves, et la virgule qu'elles ajoutent à la contrainte qui les précède) — `e852/squash-diff-normalise.txt`, 51
    lignes. Aucune régénération de plus : produire l'ancienne forme demanderait de contourner le normaliseur.
  - **L-6** — sans action (`gate-ci.sh` en fin d'epic).
  Gates de la remédiation : voir le Dev Agent Record (« Revue de code P1 »).
- 2026-12-18 — **Migration renommée `20261216000001_vat_documents.sql`** (décision du coordinateur, avant la reprise de
  `main` v0.27.0, qui a publié `20261215000001_vat_return_payment.sql` : sous son ancien nom `20261214000001`, cette
  migration aurait été appliquée hors d'ordre en production). Permis par P8 : elle n'est dans aucune version publiée,
  seules les bases de développement de l'Epic 85 l'ont appliquée (supprimées le même jour). Contenu gardé à l'octet,
  checksum inchangé ; nom reporté dans `migrations.sha384`, les absences admises de `backup.rs`,
  `migrations_upgrade_path.rs` (résolu par version, aucun montage positionnel déplacé), la ligne d'audit, le manuel
  d'administration et les phrases vivantes de cette fiche. Les entrées passées de ce Change Log gardent l'ancien nom.
  Le SQL de retour en tête de la migration cite encore `20261214000001` dans son `DELETE FROM _sqlx_migrations` (contenu
  gardé à l'octet) : la ligne d'audit le signale.
- 2026-12-18 — Annotation (décision du coordinateur, P8 : migration non publiée, bases `kesh_e85*` supprimées) : le
  SQL de retour en tête de la migration est corrigé (`DELETE FROM _sqlx_migrations WHERE version = 20261216000001`),
  rien d'autre au fichier ; empreinte reportée dans `migrations.sha384` ; le squash de test ne porte pas ce commentaire.

## Dev Agent Record

### Fichiers

- Neufs : `crates/kesh-db/migrations/20261216000001_vat_documents.sql` (livrée sous le nom `20261214000001`, renommée le
  2026-12-18) ; `crates/kesh-core/src/accounting/vat_documents.rs`
  (`PriceType`, `VatRounding`, `PriceDisplay`, `UnknownVatDocumentValue`) ; `crates/kesh-db/tests/vat_documents_schema.rs` ;
  `crates/kesh-db/tests/vat_documents_repositories.rs`.
- Schéma et registres : `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré par `scripts/regen-test-schema.sh`,
  108 migrations, 57 tables, rejeu vérifié) ; `crates/kesh-db/migrations.sha384` (+1 ligne, `sha384sum` du fichier) ;
  `docs/migrations-idempotence-audit.md` (ligne, en-tête et `Total` 108, `tracked-by-sqlx` 94, `yes` 14, `no` 0 —
  recompté : `ls …/*.sql | wc -l` = `grep -c '^| \`20'` = 108) ; `docs/api-external.md` (colonnes du CSV de
  souveraineté).
- Entités : `product.rs`, `invoice.rs`, `credit_note.rs`, `supplier_invoice.rs`, `contact.rs`,
  `company_invoice_settings.rs`. Dépôts : `products.rs`, `contacts.rs`, `invoices.rs`, `credit_notes.rs`,
  `supplier_invoices.rs`, `company_invoice_settings.rs`, `vat_codes.rs` (quatre emplois), `backup.rs` (dix-sept
  absences admises). `kesh-api` : routes `products`, `contacts`, `invoices`, `supplier_invoices`,
  `company_invoice_settings` ; `exports/csv_tables.rs` (neuf sérialiseurs, en fin de ligne) ; `services/factures.rs`
  et `mcp/outils/contacts.rs` (déstructurations, C-2-12) ; littéraux d'entité des tests unitaires
  (`invoice_pdf_service.rs`, `invoice_email.rs`, `credit_notes.rs`). `kesh-reconciliation/src/matching.rs`,
  `kesh-seed/src/pieges.rs`, `kesh-report/tests/aged_receivables.rs`, `kesh-db/tests/common/mod.rs`
  (`COLONNES_DOCUMENTS_CODES`, posées avec les autres colonnes le temps d'un semis d'avant la migration), et environ
  quatre-vingt-dix fichiers de tests (sites de construction aux défauts). Décompte : `git diff --stat` de la base
  au dernier commit de code, cf. rapport.

### Inventaires clos (AC-10)

- **Écritures** (`INSERT INTO`/`UPDATE` des neuf tables, hors tests) : `products.rs` `create` et `update` (champs
  neufs écrits) ; `contacts.rs` `create` et `update` (écrits) ; `invoices.rs` `INSERT invoices` (écrit
  `vat_rounding` seul — `supply_country`, `customer_vat_number` NULL, C-2-6), `insert_lines` (écrit), `UPDATE
  invoices` du brouillon (ne touche pas `vat_rounding`, C-2-6), autres `UPDATE invoices` partiels (statut, PDF,
  rappels, envoi, paiement : n'ont pas à les écrire) ; `credit_notes.rs` `INSERT credit_notes` (recopie
  `vat_rounding`), `INSERT credit_note_lines` (recopie code et type), `UPDATE invoices … cancelled` (partiel) ;
  `supplier_invoices.rs` `INSERT supplier_invoices` et `UPDATE` du brouillon (écrivent `prices_include_vat`),
  `insert_lines` (écrit les trois colonnes), validation (relit les lignes et les recopie à l'identique), autres
  `UPDATE` partiels (statut, règlement) ; `company_invoice_settings.rs` `UPDATE` complet (écrit les deux champs),
  `INSERT IGNORE … (company_id)` (défauts de la colonne), deux `UPDATE` partiels (comptes désignés, numérotation :
  n'y touchent pas) ; `test_fixtures.rs`, `routes/onboarding.rs`, `journal_entries.rs` (tests), `pre_upgrade_backup`
  (tests) : `INSERT` à colonnes nommées, défauts de la base. Import de pièces fournisseur : passe par
  `create_draft_in_tx` (même `INSERT`). Seed `kesh-seed` : passe par les dépôts.
- **Lectures** (listes de colonnes alimentant un `FromRow`) : `products` `COLUMNS` et `FIND_BY_ID_SCOPED_SQL` ;
  `contacts` `COLUMNS` (réemployée par `reconciliation.rs`) et `FIND_BY_ID_SQL` ; `invoices`
  `invoice_columns!`/`INVOICE_COLUMNS`/`FIND_INVOICE_SCOPED_SQL` (réemployés par `reconciliation.rs`,
  `credit_notes.rs`) et `invoice_line_columns!` (`LINE_COLUMNS`, forme `il.` de l'export) ; `credit_notes`
  `LIST_CREDIT_NOTES_SQL`, `FIND_CREDIT_NOTE_SCOPED_SQL`, `list_all_by_company`, `credit_note_line_columns!` ;
  `supplier_invoices` `FIND_SCOPED_SQL`, `SUPPLIER_INVOICE_COLUMNS_SI` (réconciliation), `LINE_COLUMNS`,
  **`list_all_by_company` et `list_all_lines_by_company`** (deux listes de l'export de souveraineté écrites en dur,
  hors des constantes — trouvées au relevé et corrigées) ; `company_invoice_settings` `COLUMNS` ; liste en dur
  d'un test (`company_invoice_settings_repository.rs:2470`). Les autres `SELECT` des neuf tables lisent des
  colonnes nommées dans des tuples ou des structures propres (`InvoiceListItem`, `SupplierInvoiceListItem`…).
- **Littéraux et déstructurations d'entité** : les dix-huit sites de la fiche, plus `credit_notes.rs:1071` (test),
  plus `matching.rs:787` (`SupplierInvoice`).
- **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` — onze fichiers ; tous résolvent par
  version (`migrations_before`, `position(|m| m.version == …)`) sauf `migrations_upgrade_path.rs`
  `upgrade_path_preserves_data`, couplage assumé : `total == 108`, fenêtre `total - 74`, frontière 34, commentaires
  `:49`, `:51`, `:68-69`, `:163`, `:171`, `:178`, `:180-181` portés, ligne « Story 85-2 : 73 → 74 ».
- **P7** : migration DDL seul ; `every_data_backfill_migration_is_triaged` passe sans entrée.

### Écarts à la fiche

- **Tests d'abord** : écrits avant le code de chaque partie (schéma et base peuplée avant la régénération du
  squash ; dépôts avant les listes de colonnes), mais **leur état rouge n'a pas été constaté par une exécution
  séparée** : le verrou lourd partagé (Epics 84, 84b, 85-1) tenait la file pendant plus d'une heure ; les
  mutations M1-M5 n'ont pas été jouées. Le premier run a montré les échecs attendus d'un code incomplet (listes
  de colonnes et montages d'avant la migration).
- **Emplois de codes TVA** : `vat_codes::EMPLOIS` reçoit les quatre clés neuves (C-2-14) — exigé par la garde
  `toute_cle_vers_vat_codes_est_triee` ; non prévu par la fiche. Un code porté par un article ou une ligne devient
  « employé » (non supprimable, attributs figés) — sans effet avant 85-4a (aucune route ne pose de code).
- Deux tests existants adaptés : `full_import_keeps_vat_codes_on_lines…` (la garde vise désormais
  `table.colonne`) et `full_import_of_a_0_17_6_backup…` (31 colonnes retirées au lieu de 14).
- Un fichier source (`kesh-core/src/accounting/mod.rs`, deux lignes `pub mod`/`pub use`) a été édité par un court
  script et non par l'outil d'édition, contre la consigne (relevé honnêtement ; contenu vérifié par la compilation).
- Cible cargo partagée : relevé et contournement en `ALERTE-cible-partagee-85-2.md` (dossier de l'epic) ; les gates
  de 85-2 commencent par `cargo clean -p` des crates du workspace (`e852/gate.sh`).

### Choix

C-2-10 à C-2-14 ci-dessus (C-2-14 : les quatre clés vers `vat_codes` sont des **emplois**).

### Gates réellement exécutés

Journaux sous `kesh-gate-logs/epic-tva/epic-85/e852/`. Au dernier commit de code `b498423fb` (121 fichiers, +3537 −143
depuis `4fde5602a`) :

- `cargo fmt --all -- --check` : vert.
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`final-clippy.log`, après `cargo clean -p` des crates du
  workspace, cf. alerte cible partagée).
- **nextest complète** (profil ci, place 2, base remise à zéro) : **8835 exécutés, 8835 passés (7 lents), 28 ignorés**
  (`final.log`, 1350 s). Avant correction (`full3.log`, au commit `ab8f4e251` + correctif d'attribut) : 8835, 8821
  passés, 14 échecs — gardes et montages d'avant la migration, tous traités par `b498423fb` ; ciblé ensuite
  (`cible1.log`, dix binaires) : 267 passés, 1 ignoré.
- Squash : `scripts/regen-test-schema.sh` sous place 2 (`regen.log`) : 108 migrations, 57 tables, rejeu vérifié ;
  `test_schema_guard` vert dans la nextest complète ; `published_migrations_keep_their_checksums` vert.
- P5 recompté (108 = 108 lignes ; 94 + 14 + 0) ; P6 (liste ci-dessus) ; P7 (`every_data_backfill_migration_is_triaged`
  vert).
- **E2E partiel** (`e2e-final/e2e.log`, port 3852, `fr_CH`) : aucune spec touchée ni neuve (aucun fichier `frontend/`) ;
  joués pour la persistance par l'API : `products.spec.ts`, `contacts.spec.ts`, `invoices.spec.ts`,
  `export-global.spec.ts` — **53 passés, 2 ignorés**, 0 échec.
- **Gate frontend** (`front.sh 2 final`) : check vert, lint-i18n-ownership vert, test:unit **507 fichiers, 8925 tests
  verts**, build vert (`e852/final/`).
- Non joués : mutations M1-M5 ; `scripts/gate-ci.sh` (fin d'epic). Aucune capture d'écran (aucun contrôle visible),
  aucune clé i18n, aucun manuel (la fiche n'en prescrit pas : aucun écran ni comportement neuf).

### Revue de code P1 — gates de la remédiation

Remédiation sans code de production (documentation, manuel `.tex`, fiche) ; mutations jouées puis défaites.
- Mutations M1-M5 : `e852/mut-lot1.log` (M1, M3, M5 : 4 échecs attendus sur 7) et `e852/mut-lot2.log` (M2, M4 :
  2 échecs attendus sur 7) ; détail au Change Log.
- `cargo fmt --check` vert ; clippy `-D warnings` vert (`e852/review-p1-clippy.log`).
- **nextest complète** (`place.sh 2 nextest.sh 2 review-p1`, scripts à `cible_propre`) : **8835 exécutés, 8835 passés
  (8 lents), 28 ignorés** (`e852/review-p1.log`).
- Front, E2E : non relancés (aucun fichier `frontend/` touché).
