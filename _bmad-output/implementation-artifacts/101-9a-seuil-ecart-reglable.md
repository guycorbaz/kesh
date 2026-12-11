# Story 101.9a : le seuil du compte d'arrondi, réglage de la société (#2050)

Status: ready-for-dev

*Epic 101 (corrections de la v0.27.0), story 101-9a, née du découpage de la 101-9 décidé par Guy le 2026-12-11 (la 101-9 est remplacée par 101-9a et 101-9b) ; issue [#2050](https://github.com/guycorbaz/kesh/issues/2050), **P1**, milestone **v0.27.0**. **Avec migration** (une colonne de `company_invoice_settings`, non breaking). Fiche rédigée le 2026-12-11 (Opus 5.5) depuis la fiche 101-9 du même jour, sur `story/101-9-ecart-facture-seule`, partie de `origin/epic/101-corrections-0270` ; code lu à `608dc5f0c`. **Bloque la 101-9b**, qui lit le seuil ; les deux partent ensemble dans la v0.27.0, la 9a d'abord. Boucle de validation **neuve**, déclarée au Change Log ; première passe à lancer par l'orchestrateur (complète, jamais ciblée, jamais Haiku).*

## Story

En tant qu'Administrateur,
je veux régler le **seuil** qui sépare un écart d'arrondi d'un écart plus grand (0 à 1 CHF, 0.05 par défaut),
afin que le compte que Kesh propose pour l'écart d'un règlement convienne à ma façon de tenir les livres, sans redémarrer Kesh et sans toucher aux écritures passées.

Cette story livre **le réglage seul** : colonne, API, écran des réglages, sauvegarde, export, manuel d'administration. Son **consommateur** — le compte proposé dans la fenêtre *Régler des factures* — est la story 101-9b.

## L'état des lieux, au code (lu à `608dc5f0c`)

1. **Aucun seuil n'existe.** Chaque réglage de la société est une colonne de `company_invoice_settings` ; il n'y a pas de table de paramètres libres (vérifié au code le 2026-12-11). D'où une migration.
2. **Le réglage voisin, patron à suivre trait pour trait** : le plafond `group_settlement_max_difference` (Story 43-7, #823) — colonne `DECIMAL(19,4) NOT NULL DEFAULT 5.0000` avec `CHECK` (`20261118000001_grouped_settlements.sql:62-66`) ; entité (`crates/kesh-db/src/entities/company_invoice_settings.rs:74`, `:112`) ; `COLUMNS` (`crates/kesh-db/src/repositories/company_invoice_settings.rs:42-49`) ; instantané d'audit `settings_snapshot_json` (l. 188-211) ; `is_no_op_change` (l. 383-407 : sans la ligne du champ, un `PUT` qui ne change que lui est jugé « sans changement ») ; `update` (l. 481 ; `UPDATE` vers l. 602 ; audit `company_invoice_settings.updated` `{before, after}` avec l'acteur, l. 644-656) ; route (`crates/kesh-api/src/routes/company_invoice_settings.rs` : réponse l. 78 et 103-105, requête l. 165-168, `#[serde(default)]` absent = préservé, contrôle l. 525-543 contre la constante l. 177) ; export (`crates/kesh-api/src/exports/csv_tables.rs:1130`, `:1156`) ; tests `crates/kesh-api/tests/group_settlement_max_setting_e2e.rs` (défaut, `PUT` du seul champ, bornes, audit, Comptable 403) et `admin_full_import_e2e.rs:6568-6650` (sauvegarde sans la colonne → valeur par défaut) ; écran `frontend/src/routes/(app)/settings/invoicing/+page.svelte:99-118`, `:852-893`, lecteur `frontend/src/lib/features/invoices/group-settlement-max.ts` (`readGroupMax`, `groupMaxChanged`), types `frontend/src/lib/features/invoices/invoices.types.ts:185`, `:226`.
3. **Droits du réglage** : `PUT /api/v1/company/invoice-settings` est sous `admin_routes` (`crates/kesh-api/src/lib.rs:349-353`) : Administrateur seul ; Comptable et Consultation `403` ; toute clé d'API `403 API_KEY_ADMIN_FORBIDDEN` (`require_not_pat`, `crates/kesh-api/src/middleware/rbac.rs:58-67`). `GET` (`lib.rs:1433-1436`) est ouvert à tout rôle authentifié : le Comptable le lira dans la fenêtre du règlement (101-9b). L'écran *Administration → Facturation* montre aux autres rôles « Accès réservé aux administrateurs. » (`+page.svelte:454-457`).
4. **La sauvegarde `.keshbackup`** : une colonne `NOT NULL` **pourvue d'un `DEFAULT`** n'est pas exigée d'une sauvegarde (`crates/kesh-db/src/post_restore.rs:12-13` ; `crates/kesh-db/src/backup.rs:756-766`) : une sauvegarde d'avant la migration s'importe et la colonne reçoit son défaut. Précédent prouvé : `full_import_of_a_0_18_0_backup_resets_the_group_ceiling` (`admin_full_import_e2e.rs:6570`).
5. **Les comptes que le seuil départage sont déjà réglés** (aucun réglage neuf, vérifié au code le 2026-12-11) : compte de différences d'arrondi (`default_rounding_account_id`, migration `20260930000001`) ; compte des frais bancaires et **compte de pertes sur créances** (`default_bank_fees_account_id`, `default_bad_debt_account_id`, migration `20261001000003`, Story 25-4-d1, section *Solde du reste* d'*Administration → Facturation*, désignés d'office à la création de la société depuis le marqueur `writeOffNature` des plans livrés — `3805 Pertes sur créances` dans `crates/kesh-core/assets/charts/{pme,independant,association}.json`) ; compte de produit des frais de rappel (`company_dunning_settings.fee_income_account_id`, migration `20261130000001`, réglages des rappels). Tous figurent déjà dans `GET /company/invoice-settings` (`defaultRoundingAccountId`, `defaultBankFeesAccountId`, `defaultBadDebtAccountId`) ou `GET /company/dunning-settings` (`feeIncomeAccountId`). **La migration de cette story n'ajoute donc que le seuil.**

## Décision de conception

**Le seuil, réglage de la société.** Colonne `company_invoice_settings.difference_rounding_threshold DECIMAL(19,4) NOT NULL DEFAULT 0.0500`, `CHECK (… >= 0 AND … <= 1)` ; API `differenceRoundingThreshold`, chaîne à deux décimales (`"0.05"`) ; `PUT` facultatif (absent : préservé), de 0 à 1.00 inclus, au centime ; Administrateur seul (route existante) ; audit par l'instantané existant. Même patron que le plafond (état des lieux, point 2), **sans fonction de lecture côté serveur** (aucun consommateur Rust : la route `GET` lit `COLUMNS`). Les noms sont une proposition de la fiche ; le dev peut les changer s'il le dit au Dev Agent Record (la 101-9b suit).

**Le seuil ne joue qu'à l'écran** (101-9b) : le serveur ne choisit jamais le compte de l'écart ; il reçoit un compte choisi par l'utilisateur. Le seuil ne figure dans aucune écriture, aucun règlement, aucune trace du geste de règlement : **le changer ne touche aucune écriture passée**, par construction (AC4 le prouve).

**Le plafond et le seuil, deux réglages distincts.** Le plafond (`group_settlement_max_difference`, 5.00, 0 à 100) **borne** l'écart admis, côté serveur ; le seuil (0.05, 0 à 1) ne fait que **choisir le compte proposé**, côté écran. Un seuil supérieur au plafond (plafond réglé sous 1.00) est **sans effet nuisible** : tout écart admis est alors sous le seuil, et le compte d'arrondi est toujours proposé, modifiable. **Cas rare écrit au manuel, non codé** (règle du 2026-12-04) : aucun contrôle croisé entre les deux champs.

**Écartée** — appliquer le seuil côté serveur (choisir le compte sans l'utilisateur) : contraire à « rien n'est enregistré sans le geste de l'utilisateur » (décision de Guy du 2026-12-11).

## Critères d'acceptation

1. **Le réglage, à l'API.** `GET /api/v1/company/invoice-settings` rend `differenceRoundingThreshold` : `"0.05"` sur une société neuve ; une valeur posée par SQL à quatre décimales s'affiche arrondie au centime (patron de `group_max_for_display`). `PUT` : absent → préservé ; `"0"`, `"0.00"`, `"0.01"`, `"0.05"`, `"1"`, `"1.00"` acceptés (bornes **incluses**) ; `"1.01"`, `"-0.01"`, `"0.005"` (trois décimales) → `400 VALIDATION_ERROR` dont le `message` nomme le champ et les bornes ; `"abc"` (non numérique) et `null` : refusés ou préservés **comme le plafond** (le dev lit `trailing_zero_forms_and_negative_zero_are_accepted`, `an_absent_or_null_ceiling_leaves_a_four_decimal_value_intact` et `the_ceiling_bounds` de `group_settlement_max_setting_e2e.rs`, fait pareil et écrit le code rendu) ; dans tout refus, rien n'est écrit (valeur et `version` relues).
2. **Administrateur seul.** `PUT` portant le seul seuil : Administrateur → `200` ; Comptable → `403` ; Consultation → `403` ; clé d'API (créée par un Administrateur, en écriture) → `403 API_KEY_ADMIN_FORBIDDEN` ; dans les trois refus, valeur et `version` inchangées. Le `GET` reste ouvert à tout rôle : un Comptable lit `differenceRoundingThreshold` (`200`).
3. **Audit du changement.** Un `PUT` qui ne change **que** le seuil l'écrit (relu, `version` + 1) — c'est le test qui rougit si le champ manque à `is_no_op_change` — et inscrit `company_invoice_settings.updated` avec `details.before.differenceRoundingThreshold` = 0.05 et `details.after.differenceRoundingThreshold` = 0.25 (comparés en décimal, comme `groupSettlementMaxDifference` dans `group_settlement_max_setting_e2e.rs:230-240`), l'acteur étant l'utilisateur. Un `PUT` sans changement n'inscrit rien (comportement existant).
4. **Les écritures passées ne sont jamais touchées.** Un règlement groupé de **deux** factures fournisseur à écart 0.05 enregistré par l'API sur le compte d'arrondi (chemin existant, indépendant de la 101-9b) ; puis le seuil passe à 0 ; l'empreinte de l'écriture (lignes, comptes, montants), du règlement et de l'audit du geste est **identique** avant et après, lue en SQL ; la vue `GET …/transactions/{id}` rend le même `differenceAccount`.
5. **L'écran des réglages.** *Administration → Facturation*, dans la section du règlement de factures, sous le plafond : un champ « Seuil du compte d'arrondi » (texte de T7), prérempli de la valeur lue (`0.05` sur une société neuve), avec son aide dessous et son erreur **sous le champ** : `1.01` → « Le seuil va de 0 à 1.00. » ; `0.005` → « Le seuil se règle au centime : deux décimales au plus. » ; `abc` ou `1.250` → message commun des montants (`amountEntryMessage`) ; vide → texte `-required` de T7 ; *Enregistrer* grisé tant que la saisie est refusée. `0`, `1`, `1.00`, `0,25` acceptés ; un enregistrement qui ne change que le seuil l'envoie (`differenceRoundingThreshold`), sans renvoyer le plafond inchangé (patron `groupMaxChanged`) ; un enregistrement qui ne change pas le seuil ne l'envoie pas. Un rôle autre qu'Administrateur voit « Accès réservé aux administrateurs. » (existant). Après un `409`, la page relit les réglages (patron l. 428).
6. **Sauvegarde et export.** (a) Une sauvegarde `.keshbackup` d'avant la migration (colonne retirée du manifeste, patron `strip_column`) s'importe ; le seuil vaut 0.0500. (b) L'aller-retour d'une base au seuil 0.25 le restitue à 0.25. (c) `company_invoice_settings.csv` de l'export global porte la colonne `difference_rounding_threshold`, à l'échelle de la colonne (`DEC_19_4`).
7. **La migration.** Montée depuis la dernière migration du dépôt : colonne présente, `DEFAULT 0.0500`, `CHECK` qui refuse 1.0001 et −0.0001 à l'`UPDATE` direct ; installation fraîche idem ; `kesh_version_min_required` inchangé (non breaking : `ADD COLUMN` avec `DEFAULT`) ; `test_schema_guard` vert après régénération du squash ; un test compare la valeur d'une société neuve au `DEFAULT` de la colonne lu dans `information_schema` (patron `group_max_default_matches_the_column_default`, `crates/kesh-db/tests/grouped_settlements.rs:111`), pour que 0.05 n'ait qu'une source.
8. **Textes et manuel** : tâches T7 et T8 ; toute règle visible du réglage figure au manuel d'administration (R1229 à R1233).
9. **Parcours Playwright** : T9.

## Tâches

- [ ] **T0 — Recontrôles** (AC tous)
  - [ ] Relire les lignes citées à la tête de la branche ; les numéros qui ont bougé se corrigent au Dev Agent Record.
  - [ ] `git diff origin/main...origin/epic/<N> -- crates/kesh-db/src/repositories/company_invoice_settings.rs crates/kesh-db/src/entities/company_invoice_settings.rs crates/kesh-api/src/routes/company_invoice_settings.rs "frontend/src/routes/(app)/settings/invoicing/" frontend/src/lib/features/invoices/` pour les Epics 70, 80, 99, 100 et la PR #1997 (`refs/pull/1997/head`) : dire au Dev Agent Record si l'un touche `COLUMNS`, `is_no_op_change`, `settings_snapshot_json` ou la section du plafond. Constat du 2026-12-11 pour la PR #1997 : elle touche `company_invoice_settings.rs` (elle y ajoute `find_by_company`, qui lit `COLUMNS`), `csv_tables.rs`, `admin_full_import_e2e.rs`, les quatre catalogues, le squash et `migrations_upgrade_path.rs` : conflits de texte attendus à l'intégration, non ici.
- [ ] **T1 — Migration** (AC7 ; § *Migration breaking policy* du `CLAUDE.md`, P1 à P8)
  - [ ] Fichier `crates/kesh-db/migrations/<AAAAMMJJ>000001_difference_rounding_threshold.sql`, **daté du jour du développement et après `20261210000001`** (la dernière migration de la PR #1997 ; aucune migration `20261211…` ni plus récente n'existe sur les branches distantes au 2026-12-11) : `ALTER TABLE company_invoice_settings ADD COLUMN difference_rounding_threshold DECIMAL(19,4) NOT NULL DEFAULT 0.0500 COMMENT '…', ADD CONSTRAINT chk_company_invoice_settings_rounding_threshold CHECK (difference_rounding_threshold >= 0 AND difference_rounding_threshold <= 1);` En-tête : story 101-9a, décision de Guy du 2026-12-11, « DDL seul, aucune donnée écrite », non breaking, pas de bump, ligne d'audit P5. **Aucune autre colonne** : le compte de pertes existe déjà (état des lieux, point 5).
  - [ ] **P1 à P4** : non breaking (`ADD COLUMN` avec `DEFAULT`, ignoré d'un binaire 0.26.0 qui liste ses colonnes) ; aucun `DROP`/`RENAME`/`MODIFY` ; `kesh_version_min_required` reste `0.17.6`, aucun bump Cargo lié. Le binaire 0.26.0 refusera pourtant de démarrer sur la base migrée (sqlx) : retour par la sauvegarde d'avant la mise à jour, ou par le SQL inverse (`DROP CONSTRAINT`, `DROP COLUMN`, puis retrait de la ligne de `_sqlx_migrations`), écrit en commentaire de la migration (patron `20261120000001_paypal_import.sql:62-63`).
  - [ ] **P5** : ligne à sa place chronologique dans le tableau de `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx` si `ADD COLUMN` non gardé, `yes` si le dev choisit les formes `IF NOT EXISTS`) ; en-tête `## Table d'audit (N migrations)` et ligne `Total` (« + 1 Story 101-9a ») ; compteurs de partition recomptés depuis le tableau (`grep -c '^| \`20' docs/migrations-idempotence-audit.md` égale `ls crates/kesh-db/migrations/*.sql | wc -l`).
  - [ ] **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` — sites relevés le 2026-12-11 dans `crates/kesh-api/src/pre_upgrade_backup/tests.rs`, `crates/kesh-api/tests/sauvegarde_avant_migration.rs`, `crates/kesh-db/tests/{accounts_role_backfill,audit_log_company_id_backfill,closing_accounts_backfill,grouped_settlements,invoice_lines_revenue_account_backfill,journal_entry_number_sequences_bootstrap,lettering_documents_backfill,migrations_upgrade_path}.rs` et `crates/kesh-db/tests/common/mod.rs` ; chacun inspecté et dit au Dev Agent Record (résolu par version, ou positionnel gardé). Le positionnel connu : `migrations_upgrade_path.rs:143-147` (`total == 101` → **102**) et l. 251 (`total - 67` → **`total - 68`** : les deux nombres du même pas, frontière figée à 34, commentaire l. 240-250).
  - [ ] **P7** : la migration n'écrit aucune donnée (le `DEFAULT` d'un `ADD COLUMN` est du DDL) : aucune entrée à `POST_RESTORE_BACKFILLS` ni à `EXEMPT_MIGRATIONS` ; `every_data_backfill_migration_is_triaged` le confirme (à lancer). Aucune table créée : la fenêtre d'import ne bouge pas.
  - [ ] **P8** : une fois appliquée sur une base persistante (E2E), la migration ne se modifie plus.
  - [ ] Squash : `scripts/regen-test-schema.sh` (jamais d'édition à la main, `crates/kesh-db/test-schema/README.md`) ; `test_schema_guard` vert.
  - [ ] **Contrôle d'ordre à l'intégration de la v0.27.0** (à écrire au Dev Agent Record et à la PR de l'epic) : la PR #1997 apporte `20261203000001`, `20261203000003`, `20261204000001`, `20261205000002`, `20261210000001` ; l'Epic 70 (`20261202000001_product_prices`) et l'Epic 80 (`20261207000001_leases`), s'ils entrent dans la même release, sont aussi antérieurs. La migration de cette story est la **dernière** par sa date : (1) aucune autre ne touche `company_invoice_settings` (vérifié pour la PR #1997 le 2026-12-11) ; (2) `migrations_upgrade_path.rs` : `total` et le soustracteur se recomptent après la fusion (PR #1997 seule : 106 et `total - 72` ; avec cette story : **107** et **`total - 73`**, davantage si les Epics 70 ou 80 entrent) ; (3) l'audit P5 se recompte ; (4) le squash se régénère sur l'arbre fusionné ; (5) si une migration plus ancienne arrive après une plus récente, équivalence du schéma (`mariadb-dump --no-data`) entre une base montée dans l'ordre des fichiers et une base montée dans l'ordre réel des releases ; (6) recette de montée (`scripts/recette-montee.sh`) depuis la 0.26.0, base peuplée, avec la sauvegarde d'avant la mise à jour.
- [ ] **T2 — Tests rouges d'abord** (commit « test rouge », `refs #2050`)
  - [ ] API : fichier neuf `crates/kesh-api/tests/difference_rounding_threshold_setting_e2e.rs` sur le patron de `group_settlement_max_setting_e2e.rs` (montage, `settings_body`, `put_settings`, `stored`) : AC1, AC2 (Comptable, Consultation, clé d'API ; `GET` du Comptable), AC3, AC4 (le règlement de deux factures passe par l'API, l'empreinte se lit en SQL).
  - [ ] Dépôt : `crates/kesh-db/tests/company_invoice_settings_repository.rs` (le champ dans l'`UPDATE` et l'instantané) ; le test du défaut contre `information_schema` (AC7).
  - [ ] Sauvegarde : `crates/kesh-api/tests/admin_full_import_e2e.rs`, deux tests sur le patron de `full_import_of_a_0_18_0_backup_resets_the_group_ceiling` (l. 6570) et de l'aller-retour (AC6 a, b) ; export : `crates/kesh-api/tests/exports_global_e2e.rs`, colonne lue par son nom (`.position(|c| c == "difference_rounding_threshold")`, patron l. 2753) (AC6 c).
  - [ ] Écran : le lecteur généralisé (T6) et ses tests ; `settings-invoicing-page.test.ts` : AC5, sur le patron des l. 577-690.
- [ ] **T3 — Le dépôt** (`kesh-db`) : champ `difference_rounding_threshold: Decimal` dans `CompanyInvoiceSettings` et `CompanyInvoiceSettingsUpdate` (`entities/company_invoice_settings.rs`), doc-comment qui dit la règle et renvoie à la 101-9b ; `COLUMNS` ; `settings_snapshot_json` (`"differenceRoundingThreshold"`) ; `is_no_op_change` (une ligne, avec le commentaire du patron l. 404-405) ; l'`UPDATE` de `update` et son `bind`. Les littéraux `CompanyInvoiceSettingsUpdate {` suivent (`grep -rn "CompanyInvoiceSettingsUpdate {" crates` : 14 sites le 2026-12-11 — route 1, entité 1, `tests/grouped_settlements.rs` 1, `tests/company_invoice_settings_repository.rs` 9, `tests/account_currency_repository.rs` 2). Aucune fonction de lecture côté serveur.
- [ ] **T4 — L'API** (`kesh-api`)
  - [ ] Route `company_invoice_settings.rs` : réponse `difference_rounding_threshold: String` à deux décimales (même fonction d'affichage que le plafond, partagée et non copiée) ; requête `Option<Decimal>`, `#[serde(default)]`, absent = préservé ; contrôle 0 ≤ s ≤ 1 et `scale_within(…, 2)`, message « Seuil du compte d'arrondi : entre 0 et 1.00, au centime. » ; constante de borne à côté de `GROUP_SETTLEMENT_MAX_DIFFERENCE_CEILING` (l. 177).
  - [ ] Export : `csv_tables.rs`, colonne après `group_settlement_max_difference` (en-tête l. 1130, valeur l. 1156), `fmt_decimal_scale(…, DEC_19_4)`.
  - [ ] `docs/api-external.md` : le paragraphe des réglages (l. 1662-1668) dit `differenceRoundingThreshold` (chaîne à deux décimales, `"0.05"` par défaut, 0 à 1.00 au centime, facultatif au `PUT`, `400 VALIDATION_ERROR` qui nomme le champ ; `PUT` fermé aux clés, `GET` ouvert ; **il ne sert qu'à l'écran** : le serveur ne choisit jamais le compte de l'écart). Ajout au contrat : sans ⚠️.
- [ ] **T5 — Charte d'interface** : ce que la section *Charte d'interface* liste, rien de plus.
- [ ] **T6 — L'écran des réglages** (`frontend/src/routes/(app)/settings/invoicing/+page.svelte`, `frontend/src/lib/features/invoices/`)
  - [ ] Lecteur : `group-settlement-max.ts` généralisé en un lecteur de montant de réglage borné (`readCentimesSetting(raw, ceiling)` et `settingChanged(raw, stored, ceiling)`, ou équivalent), employé par le plafond (100) et le seuil (1) — pas de copie ; tests existants du plafond verts.
  - [ ] Types : `differenceRoundingThreshold: string` dans la réponse, `?: string` dans la requête (`invoices.types.ts:185`, `:226`).
  - [ ] Champ dans la section du plafond (l. 852-893), sous lui, même structure (libellé au-dessus, aide dessous, erreur sous le champ, `aria-invalid`, `aria-describedby` vers l'erreur et l'aide), `data-testid="settings-rounding-threshold"`, `-error`, `-hint` ; envoi seulement s'il change ; *Enregistrer* grisé si refusé (l. 903-911) ; relecture après `409` (patron l. 428).
- [ ] **T7 — Textes, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; le fr fait foi, de/it/en traduits ; replis Rust et Svelte égaux au fr)
  - [ ] **Clés réécrites** (fr, lignes au 2026-12-11) : `settings-invoicing-group-max-title` (l. 799) « Règlement de factures par le relevé » ; `-label` (l. 800) « Écart admis au règlement de factures (moins-payé ou trop-perçu) » ; `-hint` (l. 801) « 0 : aucun écart admis, seul l'arrondi sous le centime passe ; au plus 100.00. Au-delà de ce montant, Kesh refuse le règlement. » ; message du plafond (`company_invoice_settings.rs:536-538`) aligné.
  - [ ] **Clés neuves** (cinq ; `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source) : `settings-invoicing-rounding-threshold-label` « Seuil du compte d'arrondi » ; `-hint` « Jusqu'à ce montant, Kesh propose le compte de différences d'arrondi pour l'écart d'un règlement ; au-delà, un autre compte selon le cas, ou aucun (voir le manuel). Vous acceptez ou modifiez le compte proposé. De 0 à 1.00, au centime ; 0.05 par défaut. Le changer ne touche aucune écriture passée. » ; `-scale` « Le seuil se règle au centime : deux décimales au plus. » ; `-range` « Le seuil va de 0 à 1.00. » ; `-required` « Indiquez le seuil (0 : Kesh ne propose jamais le compte d'arrondi). ».
  - [ ] **Propagation** : `grep -rnE "Écart admis|group-max|groupMax|rounding-threshold|differenceRoundingThreshold" crates frontend/src frontend/tests docs/api-external.md docs/manual` après le patch ; chaque site traité ou dit au Dev Agent Record.
- [ ] **T8 — Manuel d'administration** (« toute règle visible s'écrit au manuel » ; marqueurs **R1229 à R1233**, libres sur toutes les branches distantes au 2026-12-11 : `git grep -hoE '% R12[0-9]{2}'` n'y trouve que R1200 à R1211 et R1215 à R1218)
  - [ ] `docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex`, § 8 `sec:ecart-admis-reglement-groupe` (l. 189-214) : nom de la section des réglages (l. 198, T7) ; titre et phrase d'introduction (l. 193) relus (la facture seule est dite par la 101-9b) ; puis, une règle par phrase :
    - **R1229** le seuil vaut 0.05 par défaut ; il va de 0 à 1.00, au centime ; l'écran refuse au-delà, avec le message ;
    - **R1230** seul un administrateur le règle, à *Administration → Facturation* ; Kesh trace le changement (ancienne et nouvelle valeur) ; il vaut dès l'enregistrement, sans redémarrage, pour les règlements suivants ;
    - **R1231** il ne fait que choisir le compte **proposé** ; il ne refuse rien et ne touche aucune écriture passée ;
    - **R1232** relation avec le plafond : le plafond borne l'écart admis, le seuil choisit le compte proposé ; un seuil plus haut que le plafond n'a pas d'effet nuisible (le compte d'arrondi est alors toujours proposé) ;
    - **R1233** les comptes proposés se désignent ailleurs : arrondi, frais bancaires et pertes sur créances sur cette page (section *Solde du reste* pour les deux derniers), produit des frais de rappel aux réglages des rappels ; un compte non désigné laisse le champ vide au règlement. La règle qui choisit entre eux est au manuel utilisateur (renvoi à `sec:reglement-groupe`, écrite par la 101-9b, R1223).
  - [ ] R254 (l. 211, « Le compte de l'écart se choisit à chaque règlement, non à cette page ») relu : il reste vrai (proposé, puis choisi) ; une demi-phrase renvoie à R1231.
  - [ ] **Pas d'écriture dans `annexes.tex`** (historique) ni dans `mise-a-jour-de-kesh.tex` : la section « Passer à la 0.27.0 » (migration, sauvegarde complète obligatoire, export qui gagne une colonne) s'écrit à l'intégration de la release, depuis les *Notes de version*.
  - [ ] **PDF non commités** ; vérifier le manuel **PDF compris**, aplati, après `make fr` local : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` (le seuil présent au § 8, « 0.05 », « de 0 à 1.00 »). DE, IT, EN plus tard.
- [ ] **T9 — Parcours Playwright** (spec du réglage existant, ou `frontend/tests/e2e/settings-invoicing.spec.ts` ; `finally` qui restaure le seuil) : l'administrateur ouvre *Administration → Facturation*, voit `0.05`, saisit `1.01` (erreur sous le champ, *Enregistrer* grisé), puis `0.50`, enregistre, recharge la page et relit `0.50`. Le spec se joue en entier ; puis l'E2E complet au dernier commit de code (règle du dépôt).
- [ ] **T10 — Recette visuelle** (base de démonstration, thème clair ; captures dans `kesh-gate-logs/101-9a/`, jointes au Dev Agent Record et au prompt de la revue de code) : *Administration → Facturation* : section renommée, champ du seuil à 0.05, erreur `1.01`, erreur `0.005`, enregistré à 0.50 ; la page vue par un Comptable (« Accès réservé aux administrateurs. »).
- [ ] **T11 — Mutations** (hors de l'arbre de travail, § 7 d'`agents-orchestration.md` ; restauration puis `touch`) : **M1** borne du seuil à 100 au lieu de 1 → `1.01` accepté, AC1 rouge ; **M2** ligne du seuil retirée de `is_no_op_change` → AC3 rouge ; **M3** clé retirée de `settings_snapshot_json` → audit d'AC3 rouge ; **M4** `DEFAULT` de la migration à 0.0600 (squash régénéré) → test du défaut d'AC7 rouge ; **M5** le seuil retiré de `COLUMNS` (ou de l'export) → AC1 ou AC6 c rouge ; **M6** l'écran envoie toujours le seuil (sans `settingChanged`) → AC5 rouge. Résultats au Dev Agent Record.
- [ ] **T12 — Gate** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` ; **exception `kesh-db`** (migration et repository) : **gate complet** même en cours de boucle (`scripts/test-fast.sh`, base remise à zéro d'abord) ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; E2E complet au dernier commit de code ; un démarrage sur base persistante (`cargo run` ou E2E) applique la migration (P8). Le story file n'affirme que ce qui a tourné.

## Version, migration, contrat de l'API

- **Migration : une** (`…_difference_rounding_threshold.sql`), non breaking, sans bump de `kesh_version_min_required` (reste `0.17.6`). La v0.27.0 en porte déjà cinq (PR #1997) : elle est `b` de toute façon ; cette migration figure aux notes et au manuel d'administration avec la sauvegarde complète obligatoire (base, `.keshbackup`, dossier des documents).
- **Contrat** : ajout seulement, sans ⚠️ — `differenceRoundingThreshold` à `GET`/`PUT /company/invoice-settings` (facultatif au `PUT`). **Export global** : `company_invoice_settings.csv` gagne une colonne **au milieu de la ligne** (avant `version`) — un lecteur par position se décale : à dire aux notes, « Pour les intégrations ».

## Modules (règle de splitting)

Code de production touché :

1. `kesh-db` — migration, entité, `company_invoice_settings.rs` ;
2. `kesh-api` — route des réglages, export CSV ;
3. `kesh-i18n` — trois clés réécrites, cinq neuves, quatre locales ;
4. frontend `features/invoices` — lecteur de montant de réglage, types ;
5. frontend `routes/(app)/settings/invoicing/+page.svelte` — le champ (rattaché à `features/invoices` dont il tire lecteur et types, ou compté à part).

**Cinq au plus** : sous la borne de la règle de splitting. La documentation (manuel, `docs/api-external.md`, audit des migrations) et les tests ne comptent pas.

## Charte d'interface

La charte (`_bmad-output/planning-artifacts/charte-interface.md`, branche `origin/docs/charte-interface`, décisions de Guy du 2026-12-10) s'applique à l'écran touché (§ 14, « Écran touché »). **Règles exercées** : FO1 (libellé au-dessus, aide dessous, erreur sous le champ, reliés au champ) ; FO4 (refus du serveur sous le champ quand il le vise) ; FO5 (le message dit quoi faire) ; VO3 (aucun jargon dans le libellé).

**Règle du panneau de page (TE5) : ne s'applique pas ici.** Le champ s'ajoute à une page de réglages existante (TE10), non à une fenêtre.

**Écarts laissés** (inventoriés à `charte-interface-ecarts.md` de la même branche) : `/settings/invoicing` — refus de format en toast (FO4, ligne 186, #1893), page ouverte à tous avec bandeau ambre (NA4, TE10, ligne 187, #1885) ; `FormField`, `Section` et `AmountInput` ne sont pas dans `main` (Epic 100, ou à créer) : le champ suit la structure faite main du plafond, comme ses voisins.

## Dev Notes

- **Le réglage suit le plafond trait pour trait** (état des lieux, point 2) ; DRY : l'affichage à deux décimales et le lecteur de l'écran se partagent, ils ne se copient pas.
- **Le seuil 0.05 n'a qu'une source** : le `DEFAULT` de la colonne ; l'écran ne porte pas de constante (le champ est prérempli de la valeur lue).
- **Aucune lecture du seuil côté serveur**, aucune ligne au chemin du règlement : c'est la 101-9b, côté écran. Toute envie d'en écrire une est un signal d'arrêt : la dire.
- **Exemples** : montants et comptes inventés, jamais de fournisseur, banque ni montant réels.
- **Cas rare écrit, non codé** (règle du 2026-12-04) : seuil plus haut que le plafond (R1232).

### Project Structure Notes

- Fichiers neufs : la migration ; `crates/kesh-api/tests/difference_rounding_threshold_setting_e2e.rs`. Tout le reste s'édite en place.
- Le squash se régénère, il ne s'édite pas.

### References

- Décisions de Guy du 2026-12-11 (fiche 101-9, section du même nom, et prompt de découpage du 2026-12-11) ; `CLAUDE.md` § *Migration breaking policy*, § *Les cas rares s'écrivent*, *Toute règle visible s'écrit au manuel*, § *Recette visuelle*.
- Patron du réglage : Story 43-7 (#823), `crates/kesh-api/tests/group_settlement_max_setting_e2e.rs`.
- Fiche remplacée : `_bmad-output/implementation-artifacts/101-9-ecart-facture-seule.md` (AC16 à AC19, AC23 à AC25 et T1, T4, T5, T7 de cette fiche, repris ici).

## Questions au Project Lead

Aucune propre à cette story. Les questions sur la règle du compte proposé sont à la 101-9b ; une réponse qui change le texte d'aide du seuil (`-hint`) ou R1233 se reporte ici à T0.

## Notes de version

⚠️ **Migration** : cette version ajoute une colonne aux paramètres de facturation (`difference_rounding_threshold`, 0.05 par défaut). **Faites une sauvegarde complète avant la mise à jour** — base, `.keshbackup` et dossier des documents. Aucune donnée existante n'est modifiée ; une sauvegarde d'une version antérieure s'importe et reçoit la valeur par défaut.

*Nouveau* : un **seuil** réglable par l'administrateur (*Administration → Facturation*, de 0 à 1.00, 0.05 par défaut) choisit le compte que Kesh propose pour l'écart d'un règlement de factures par le relevé ; changer le seuil ne touche aucune écriture passée. *(refs #2050 ; le compte proposé lui-même : voir 101-9b)*

*Pour les intégrations* : `GET`/`PUT /company/invoice-settings` portent `differenceRoundingThreshold` (facultatif au `PUT`) ; l'export global `company_invoice_settings.csv` gagne la colonne `difference_rounding_threshold` avant `version` (un lecteur par position se décale).

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-11 — **Fiche créée** (Opus 5.5) par le découpage de la 101-9, **contenu neuf décidé par Guy le 2026-12-11** (découpage en 101-9a « seuil d'écart réglable » et 101-9b « facture seule et compte proposé », sur le signal de splitting de la fiche 101-9). Reprend de la fiche 101-9 : AC16 à AC18 (ici AC1 à AC3), AC19 réécrit sur un règlement de deux factures pour ne pas dépendre de la 101-9b (AC4), AC23 à AC25 (AC5 à AC7) ; tâches T1, T4, T5 (réglage), T7, T9 (réglage), T10 (R1229 à R1233). Vérifié au code : le compte de pertes sur créances existe déjà (`default_bad_debt_account_id`, migration `20261001000003`) — **la migration n'ajoute que le seuil**. Textes d'aide du seuil réécrits pour la règle du compte proposé décidée le 2026-12-11 (au-delà du seuil : un autre compte selon le cas, ou aucun). Cinq modules au plus. Cette entrée ouvre une **boucle de validation neuve**, déclarée au moment où elle s'ouvre ; statut `ready-for-dev` ; **première passe à lancer** (complète, jamais ciblée ni Haiku).
