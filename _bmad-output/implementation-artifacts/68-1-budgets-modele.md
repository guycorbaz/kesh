# Story 68.1 : Budgets — modèle, migration, repository et routes REST

Status: ready-for-dev

<!-- Validation non lancée : elle se fait dans une autre passe. -->

## Story

En tant que Comptable ou Administrateur,
je veux que Kesh garde, par exercice, des budgets en plusieurs versions, faits de lignes libellées imputées à des comptes de charges ou de produits, avec douze montants mensuels,
afin que les écrans de saisie (68-2) et le rapport budget contre réalisé (68-3) aient un socle serveur sûr (FR57, FR58 ; #403).

## Périmètre

**Dans la 68-1 (serveur seulement)** : une migration (tables neuves), les entités, le repository, les routes REST, les rôles, le verrouillage optimiste, la piste d'audit, les tests, la doc d'API.

**Hors de la 68-1** : la grille de saisie à l'écran et le préremplissage depuis le réalisé (68-2) ; le rapport, les écarts, le PDF et le CSV (68-3) ; la comparaison de deux versions et tout geste de version plus riche que ceux ci-dessous (68-4). Le budget pluriannuel, le widget d'accueil (#197) et les comptes d'immobilisation restent hors de l'epic (R4 précisée : issue à ouvrir par l'orchestrateur, pas ici).

**Décisions du Project Lead qui font foi** (epic-68-budgets.md, § *Réponses*) : R1 révisée (mensuel seulement, plusieurs lignes libellées par compte, ligne = compte + libellé + 12 montants + marque récurrente/unique) ; R2 (la marque récurrente/unique sert au préremplissage de la 68-2 : la 68-1 ne fait que la porter) ; R3 (versions dès le départ) ; R4 (charges et produits seulement) ; R6 (projet facultatif par ligne) ; R5 (release du 2026-12-11).

## Acceptance Criteria

1. **Tables.** `budgets` : un budget = une version nommée d'un exercice d'une société (`company_id`, `fiscal_year_id`, `name`, `is_reference`, `version`, horodatages). `name` unique par (société, exercice). **Au plus une version « de référence » par exercice**, garantie par la base (colonne générée `reference_key = IF(is_reference, fiscal_year_id, NULL)` sous `UNIQUE` : MariaDB admet plusieurs NULL), non par le seul handler.
2. **Lignes.** `budget_lines` : `budget_id`, `label` (non vide, borné), `account_id`, `project_id` NULL, `recurrence` (`Recurring`|`OneOff`, CHECK `BINARY`, comme `chk_accounts_type`), douze colonnes `m01` à `m12` `DECIMAL(19,4) NOT NULL DEFAULT 0` (type des montants de `journal_entry_lines` : `20260412000001_journal_entries.sql:42`), `sort_order`, `version`, horodatages. **Plusieurs lignes par compte** : aucun UNIQUE sur (budget, compte).
3. **Comptes budgétables (R4).** Création et mise à jour d'une ligne refusent (400, code d'erreur constant) un compte dont `account_type` n'est ni `Revenue` ni `Expense`, un compte archivé ou inactif si le modèle le distingue (à vérifier), et un compte d'une autre société. Un CHECK SQL ne peut pas porter ce contrôle (autre table) : il est en handler, sous le verrou sentinelle.
4. **Projet (R6).** `project_id` facultatif ; s'il est donné, il appartient à la même société (sinon 400 ; un projet archivé est refusé à la création d'une ligne, toléré à la relecture).
5. **Montants.** Chacun des douze est un décimal à 4 décimales au plus ; **le signe est libre** (un produit exceptionnel négatif, une correction) ; un montant illisible est un 400 de validation, jamais un 500.
6. **Exercice.** Le budget se rattache à un exercice de la société, ouvert ou clos (un budget d'une année close se consulte ; sa création sur un exercice clos est **permise**, pour reconstituer un « Budget AG » passé : à confirmer au Change Log). Un exercice d'une autre société : 404.
7. **Versions (FR58, R3).** Routes : créer un budget vide ; **copier une version** (`POST …/{id}/copy` avec le nom neuf : copie le budget et toutes ses lignes en une transaction, la copie n'est jamais « de référence ») ; **marquer une version « de référence »** (`POST …/{id}/set-reference` : retire la marque à l'ancienne dans la même transaction, un seul `UPDATE` ordonné pour ne jamais violer l'unicité) ; renommer ; supprimer.
8. **Suppression.** Une version se supprime physiquement avec ses lignes (`ON DELETE CASCADE` sur `budget_lines.budget_id`, ou suppression explicite en transaction), **sauf** la version de référence tant qu'elle est la seule du budget de l'exercice ? — **décision à prendre en validation** : à défaut, la référence ne se supprime pas (409) ; il faut en désigner une autre. Un budget n'est pas une écriture comptable : pas d'archivage, pas de piste légale de conservation.
9. **Rôles.** Lecture : tous les rôles authentifiés (Consultation compris) ; écriture (création, modification, copie, référence, suppression, CRUD des lignes) : Comptable et Administrateur, par `require_comptable_role` (`crates/kesh-api/src/middleware/rbac.rs:37`). Même découpage que les projets : mutations dans le routeur Comptable (`crates/kesh-api/src/lib.rs:1190-1191`), lectures dans le routeur authentifié (`lib.rs:1464-1466`).
10. **Verrouillage optimiste.** `version INT` sur `budgets` et sur `budget_lines`, contrôlé à l'update ; conflit = 409 `OPTIMISTIC_LOCK_CONFLICT` (même code que les autres entités ; à vérifier au code des projets, `routes/projects.rs:267`).
11. **Multi-tenant.** Toute fonction du repository est scopée `company_id` (règle de `repositories/projects.rs:1-3`) ; les lignes se scopent par jointure sur `budgets.company_id`, jamais par `find_by_id(id)` global. Un identifiant d'une autre société rend 404.
12. **Lignes en lot.** Un endpoint `PUT …/{budget_id}/lines` qui remplace ou met à jour **plusieurs lignes à la fois** est ce dont la grille de la 68-2 aura besoin : **hors 68-1** (la 68-2 le demandera). Si le développeur l'ajoute, il suit le pattern batch (CLAUDE.md § *Pattern batch*) : erreurs de ligne dans `failed[]`, 200. La 68-1 livre le CRUD unitaire.
13. **Piste d'audit.** Chaque mutation écrit `audit_log::insert_in_tx` dans la même transaction (précédent : `routes/projects.rs:246`, `:300`, `:362`), avec les valeurs avant/après utiles (nom, référence ; pour une ligne, compte, libellé, total annuel).
14. **Migration.** Voir *Migration*. Schéma de test régénéré ; `test_schema_guard` vert.
15. **Tests.** Répertoire `crates/kesh-db/tests/` : repository (CRUD, copie transactionnelle, unicité de la référence sous concurrence de deux `set-reference`, cascade, scoping société, verrou optimiste). `crates/kesh-api/tests/` : rôles (Consultation lit, n'écrit pas ; Comptable écrit), comptes de bilan refusés, projet d'une autre société refusé, exercice d'une autre société 404, conflit de version 409, copie. Un test qui vérifie qu'**aucune route budget n'est ouverte à un jeton d'API (PAT)** si la politique des autres routes de la même famille l'exige (à vérifier : les projets n'ont pas de garde `require_not_pat`).
16. **Documentation d'API** : `docs/api-external.md` si les routes sont exposées aux jetons (à trancher avec l'API publique ; sinon, la fiche le dit) ; le manuel d'administration et le manuel d'utilisation ne bougent pas (aucun contrôle visible : la saisie est la 68-2) — à dire au Change Log.

## Migration

- **Fichier** : `crates/kesh-db/migrations/20261129000001_budgets.sql` (la dernière migration de `main` est `20261120000003_stripe_import.sql`). ⚠️ **À redater après la migration de l'Epic 47**, dont l'intégration est prévue le 2026-12-04 : l'ordre des migrations se contrôle à l'intégration (CLAUDE.md § *Fusions*) ; la version de la migration doit rester supérieure à la dernière publiée au moment du tag, et le compteur total se recompte alors.
- **P1/P2/P3 — non breaking** : deux tables neuves, aucun `DROP`/`RENAME`/`MODIFY`/`CHANGE`. `kesh_version_min_required` **ne bouge pas** (reste 0.17.6), pas de bump Cargo. En tête du fichier : le SQL qui défait la migration (`DROP TABLE IF EXISTS budget_lines; DROP TABLE IF EXISTS budgets;` puis `DELETE FROM _sqlx_migrations WHERE version = …`) et la phrase de P1 sur ce que voit le binaire précédent (il refuse de démarrer sur une base migrée). **La release qui l'emporte fait monter `b` et exige la sauvegarde complète d'avant la mise à jour** (CLAUDE.md § *Ce qu'impose la production*) : à écrire en tête des notes de version de la release, pas dans cette fiche seule.
- **P5 — audit d'idempotence** : une ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict attendu `yes` : `CREATE TABLE IF NOT EXISTS`, à constater sur MariaDB 10.11), **à l'intérieur du tableau** (`:135`), puis recompte du total (en-tête `## Table d'audit (98 migrations)` `:17`, ligne `Total` `:124`, compteurs de partition) depuis `ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| \`20' …` : **99** si la 47 n'est pas encore entrée, davantage sinon.
- **P6 — couplage positionnel** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` donne onze fichiers. Un seul fait une assertion de total : `crates/kesh-db/tests/migrations_upgrade_path.rs:139-143` (`assert_eq!(total, 98, …)` avec sa chronologie en commentaire `:135-138`) : **passer à 99**, commentaire et message compris. Les autres sites par index (`pre_upgrade_backup/tests.rs:187-194`, `sauvegarde_avant_migration.rs:28-43`, `common/mod.rs`) se vérifient un à un à la fiche de développement : index résolu par version, ou garde bruyante ; un site positionnel sans garde est un MEDIUM.
- **P7 — backfill** : **aucune donnée écrite** (DDL seul) ⇒ ni `POST_RESTORE_BACKFILLS` ni `EXEMPT_MIGRATIONS` (`crates/kesh-db/src/post_restore.rs:210`) ; le détecteur `every_data_backfill_migration_is_triaged` ne doit rien voir. **Attention** : la restauration (`.keshbackup`) doit connaître les deux tables neuves, dans l'ordre des clés étrangères (`budget_lines` avant `budgets` au vidage) : vérifier le code d'export/import (`crates/kesh-api/src/routes/admin.rs`, `full_import`, et la liste des tables de la sauvegarde) et ajouter les tables, faute de quoi **un budget saisi serait perdu à la restauration** — c'est un P1 (§ *Ce qu'impose la production*). Un test de tour aller-retour export/import avec un budget en base est obligatoire.
- **P8** : aucune migration appliquée n'est touchée ; la nouvelle ne se modifie plus une fois appliquée sur une base persistante.
- **Schéma de test** : `scripts/regen-test-schema.sh` ; le squash ne s'édite jamais (`crates/kesh-db/test-schema/README.md`). La liste des tests qui restent sur le vrai `MIGRATOR` est tenue par `test_schema_guard.rs`.

## Ce qui est vérifié au code (dépôt à `287deea33`)

- Types de compte : `AccountType::{Asset, Liability, Revenue, Expense}`, `crates/kesh-db/src/entities/account.rs:12-17` ; colonne `accounts.account_type` + CHECK `BINARY` : `migrations/20260411000001_accounts.sql:11,20`. Charges = `Expense`, produits = `Revenue`.
- Projets : table `projects`, clé `(company_id, code)`, `version INT`, `archived` (`migrations/20260702000001_projects_analytics.sql:15-35`) ; repository scopé société, verrou optimiste, jamais de hard-delete (`repositories/projects.rs:1-9`, `PROJECT_COLS` `:15`) ; routes `routes/projects.rs` (`create_project` `:215`, `update_project` `:267`) ; câblage `lib.rs:1190-1202` et `:1465-1466`. **Ce patron est celui à suivre** ; l'exception : les budgets se suppriment physiquement (voir AC 8).
- Exercices : table `fiscal_years` (`id`, `company_id`, `name`, `start_date`, `end_date`, `status` `Open|Closed`), `migrations/20260404000001_initial_schema.sql:39-52` ; repository `repositories/fiscal_years.rs`. Pas de colonne `version` : la clé étrangère `budgets.fiscal_year_id` → `fiscal_years(id)` se pose en `RESTRICT`.
- Rôles : `require_comptable_role` (`middleware/rbac.rs:37`), `require_admin_role` (`:31`), `require_not_pat` (`:58`).
- Sentinelle : `bank_accounts::acquire_company_sentinel_lock` sert aux mutations de projets (`routes/projects.rs:225` environ) : la reprendre pour le contrôle compte/projet + écriture.
- `ReportPeriod` borne un rapport à un exercice (`kesh-report/src/period.rs`, utilisé `vat_report.rs:37`) : sans effet sur la 68-1, déterminant pour la 68-3.
- **Ligne vide d'une grille** : `kesh-core` n'a pas à intervenir (le calcul des écarts est de la 68-3).

## Tasks / Subtasks

- [ ] T0 — Brancher, relire CLAUDE.md § migrations ; vérifier au code les « à vérifier » ci-dessus (compte actif/archivé, code 409, PAT) et les consigner. (AC 3, 10, 15)
- [ ] T1 — Migration `20261129000001_budgets.sql` : `budgets` (colonne générée `reference_key` + UNIQUE), `budget_lines`, FK (`company_id` RESTRICT, `fiscal_year_id` RESTRICT, `account_id` RESTRICT, `project_id` RESTRICT, `budget_id` CASCADE), CHECK `BINARY` sur `recurrence`, index (`budget_lines(budget_id, sort_order)`), SQL de retour en tête. (AC 1, 2, 14)
- [ ] T2 — P5/P6/P7 : ligne d'audit + recomptes, `migrations_upgrade_path.rs` passé à 99, sites positionnels inspectés, détecteur de backfill vert ; `scripts/regen-test-schema.sh`. (AC 14)
- [ ] T3 — Sauvegarde/restauration : tables ajoutées à l'export et à l'import ; test aller-retour. (§ Migration, P7)
- [ ] T4 — Entités `Budget`, `NewBudget`, `UpdateBudget`, `BudgetLine`, `NewBudgetLine`, `UpdateBudgetLine`, enum `BudgetRecurrence` sur le modèle de `entities/account.rs:12-70` ; `entities/mod.rs`. (AC 1, 2)
- [ ] T5 — Repository `repositories/budgets.rs` (+ `mod.rs`) : liste par exercice, lecture, création, renommage, copie transactionnelle, `set_reference`, suppression ; lignes : liste, création, update versionné, suppression. Tout scopé société. (AC 7, 8, 10, 11)
- [ ] T6 — Routes `routes/budgets.rs` : validations (libellé, montants, compte `Revenue|Expense`, projet de la société), audit, codes d'erreur constants ; câblage `lib.rs` (mutations Comptable, lectures authentifiées). (AC 3-9, 13)
- [ ] T7 — Tests du repository et de l'API (AC 15) ; doc d'API (AC 16).
- [ ] T8 — Gate : `scripts/test-fast.sh` ; gate complet obligatoire (migration, repository : exception `kesh-db`). Pas d'E2E nécessaire (aucun contrôle visible) ; le dire au Dev Agent Record.

## Dev Notes

- **Splitting (règle de CLAUDE.md)** : modules touchés = `kesh-db` (migration, entités, repository, `test-schema`), `kesh-api` (routes, câblage, sauvegarde/restauration) = **deux crates**, plus la documentation (audit des migrations, API). Bien en deçà de cinq : **pas de découpage proposé**. Si la validation recycle ses défauts, couper la copie/référence (AC 7) dans la 68-4, qui est prévue pour les recevoir.
- **Un appariement automatique propose** : sans objet ici (aucun rapprochement de données entrantes) ; le préremplissage de la 68-2 proposera, ne créera pas.
- **Pattern batch** : sans objet pour le CRUD unitaire ; applicable à l'endpoint de lot de la 68-2 (AC 12).
- Pas de `unreachable!()` sur le `match` de `BudgetRecurrence` : `tracing::error!` puis `AppError::Internal`.
- Les montants sont `rust_decimal::Decimal` (`entities/journal_entry.rs:157`), sérialisés en chaîne côté API comme les autres montants : reprendre la convention de `routes/journal_entries.rs`.
- **Note de version à fournir** (assemblée au CHANGELOG à l'intégration) : « Budgets : modèle et API (version et lignes) ; **migration** — sauvegarde complète d'avant la mise à jour obligatoire. »
- Données de test : fictives ; jamais de chiffres du relevé réel de Guy.

### Project Structure Notes

Nouveaux fichiers : `crates/kesh-db/migrations/20261129000001_budgets.sql`, `crates/kesh-db/src/entities/budget.rs`, `crates/kesh-db/src/repositories/budgets.rs`, `crates/kesh-api/src/routes/budgets.rs`, tests associés. Fichiers communs touchés : `entities/mod.rs`, `repositories/mod.rs`, `routes/mod.rs`, `lib.rs`, `docs/migrations-idempotence-audit.md`, `test-schema/0001_schema_squash.sql` (régénéré), `migrations_upgrade_path.rs`. Ni catalogue i18n ni frontend (aucun texte visible).

### References

- `_bmad-output/planning-artifacts/epic-68-budgets.md` (objet, stories, R1-R6) ; PRD `prd.md:457-461` (FR57-FR59), parcours de Marc (`:110`, `:118`) et de Sophie (`:130`, « Budget AG » : version de référence) ; CLAUDE.md § *Migration breaking policy* (P1-P8), § *Règle de splitting préventif*, § *Pattern batch*.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-11-29 : fiche créée (bmad-create-story), non validée.

## Validation P1

Passe 1 (2026-11-29), contexte frais, Sonnet. Dépôt lu au worktree (`287deea33`). **Décompte : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 3 LOW.** Fiche non corrigée par cette passe : les findings sont à traiter avant la passe 2 (modèle différent : Opus).

**Axes exercés** : 1 (R1 à R6, 68-2, 68-3), 2 (P1 à P8, sauvegarde et restauration, registre `post_restore`, schéma de test), 3 (règles de comptes, projets, montants, exercices), 4 (AC 6, 8, 15), 5 (tests, découpage). **Non exercés** : manuel PDF aplati (la fiche ne touche aucun contrôle visible, et le manuel ne parle pas des budgets : non vérifié par `pdftotext`) ; aucun build ni test lancé.

### HIGH

- **H1 — La migration referme la fenêtre d'importabilité : toute sauvegarde 0.20.x devient non restaurable, y compris la sauvegarde d'avant mise à jour.** La fiche (§ Migration, P7) envoie chercher l'export/import dans `routes/admin.rs` et croit qu'il suffit d'« ajouter les tables ». Au code : l'inventaire est `kesh_db::backup::TABLES_TO_TRUNCATE` (`crates/kesh-db/src/backup.rs:46`), et l'export en dérive tout seul (`tests/admin_full_export_e2e.rs:262-266`). Mais `parse_and_verify` refuse tout manifeste auquel manque une table de l'inventaire, sauf `table_absente_admise` (`crates/kesh-api/src/admin_backup/import.rs:250-253` ; `backup.rs:243-247`) ; l'en-tête de `post_restore.rs:19-30` le dit : « un backup n'est importable que s'il provient d'un binaire postérieur ou égal à la dernière migration créatrice de table ». Dès que `budgets` et `budget_lines` sont dans l'inventaire sans être admises absentes, la sauvegarde exigée par CLAUDE.md avant la mise à jour est refusée en 400 (`table 'budgets' absente du manifeste`) par le binaire neuf. Seule précédente : `exchange_rates` (`backup.rs:216`), admise par `ABSENCES_ADMISES_EPIC_37`. Les migrations depuis `20261114000002` ne créent aucune autre table applicative, donc la 68-1 est la première à refermer la fenêtre depuis lors. **À écrire dans la fiche** : (a) les deux tables entrent dans `TABLES_TO_TRUNCATE`, `budget_lines` avant `projects` (elle référence `accounts` et `projects`), `budgets` avant `fiscal_years` (elle référence aussi `companies`), ordre FK-safe commenté ; (b) décision explicite : admettre les deux tables absentes (`Absence::Table`, version de la migration ; la liste et sa constante portent « EPIC_37 » dans leur nom, le garde `backup.rs:1163-1211` exige une migration ≥ `20261114000001`, satisfaite) afin qu'une sauvegarde 0.20.x reste importable (budgets vides) ; sinon, dire en tête des notes que la restauration d'une sauvegarde d'avant doit se faire avec le binaire d'avant ; (c) test : import d'une sauvegarde sans budgets (manifeste à 0.20.1) accepté, budgets vides ; et, dans le sens inverse, tour aller-retour avec un budget **de référence** en base (la colonne générée `reference_key` est exclue à l'import par `non_generated_columns`, `backup.rs:307-318` : vérifié, mais seul le test le prouve) ; (d) `registry_entries_are_within_import_window` (`post_restore.rs:942`) et `backup_inventory_matches_schema` (`backup.rs:1224`) se rejouent ; recompter les décomptes de tables écrits en dur dans `admin_full_export_e2e.rs`, `admin_backup_e2e.rs`, `exports_global_e2e.rs`. Si le test de partition de remise à zéro (`reset_partition_is_guarded_by_the_schema`) rougit, les tables, filles de `companies` seulement, sont vidées par la remise à zéro : c'est voulu, le dire.
- **H2 — P6 : le site `total - 64` de `migrations_upgrade_path.rs` est oublié.** La fiche ne cite que `assert_eq!(total, 98)` (`:139-143`). Or le commentaire `:152-160` et la ligne `:243` (`let n_before_upgrade_window = total - 64;`) imposent d'incrémenter **N du même pas** (65), sous peine de rétrécir en silence la fenêtre d'upgrade (le test passe et teste moins). À ajouter à T2, avec la phrase de chronologie `:135-138`, le message de l'assert et `:49`, `:68`, `:246`, `:163-164` (« 64 restantes », « frontière 34 » ; 99 − 65 = 34).

### MEDIUM

- **M1 — Comptes : le modèle distingue bien `active` (`entities/account.rs:229`, colonne `accounts.active`) et `postable`** (`repositories/journal_entries.rs:219-238` les contrôle ensemble à l'écriture). AC 3 hésite (« si le modèle le distingue ») : trancher. Proposition : refuser `active = FALSE` en écriture, tolérer à la relecture ; **refuser aussi `postable = FALSE`** (compte de groupe : le réalisé n'y est jamais imputé directement ; le budget d'un groupe se calcule par agrégation en 68-3), ou dire pourquoi on l'admet. Code d'erreur constant par cas.
- **M2 — Convention de signe non écrite.** AC 5 laisse le signe libre sans dire à quoi il se rapporte. 68-3 compare à un réalisé calculé depuis débit/crédit (`journal_entry_lines`, `20260412000001_journal_entries.sql:42-43`). Fixer en 68-1, au doc-comment de l'entité et à `api-external` : montant budgété **dans le sens naturel du compte** (charge : dépense attendue positive ; produit : recette attendue positive ; un négatif est une correction), faute de quoi la 68-3 devra le deviner ou imposer une migration.
- **M3 — Douze colonnes mensuelles contre un exercice de durée libre.** `fiscal_years` n'impose que `end_date > start_date` (`20260404000001_initial_schema.sql:51`) : un premier exercice de 6 ou de 18 mois, ou débutant en juillet, existe. Définir : `m01` = mois de `start_date` (non janvier), mois au-delà de `end_date` à 0 imposé (400 sinon), et exercice de plus de douze mois refusé à la création d'un budget (400 constant). Utile à la 68-2 (douze derniers mois glissants, par mois civil) : sans cette règle le préremplissage et le rapport ne partagent pas la même carte mois-colonne.
- **M4 — Planifier 2027 avant de créer l'exercice.** Le modèle l'exige : `budgets.fiscal_year_id` RESTRICT, et aucun exercice sans création. C'est possible aujourd'hui : `fiscal_years::create` (`repositories/fiscal_years.rs:339-380`) ne contrôle que le chevauchement et le nom, donc un exercice futur vide se crée d'avance. Ajouter à la fiche : cette réponse au Project Lead (« créer l'exercice 2027, vide, puis le budget »), un test d'API qui crée un budget et ses lignes sur un exercice futur sans écriture, et dire que 68-2 propose ce chemin quand l'exercice manque. Ne pas ajouter de budget « sans exercice » (une table de plus, une migration de plus).
- **M5 — Montants hors plage.** `DECIMAL(19,4)` : un montant au-delà de 15 chiffres entiers ou à plus de 4 décimales donne sans garde une erreur SQL en mode strict (500). AC 5 dit « 400, jamais 500 » mais ne borne pas l'entier : fixer la borne (par exemple |x| < 10^13) et le test.

### LOW (corriger dans la story)

- L1 — AC 9 cite `lib.rs:1190-1191` : les mutations de projets sont aux `:1190-1196` et les lectures à `:1464-1466` ; recoller les numéros à la relecture.
- L2 — AC 7, `set-reference` : « un seul `UPDATE` ordonné » ne se prouve pas sous deux transactions concurrentes ; dire que le verrou sentinelle (`routes/projects.rs:228`, repris) les sérialise, et que l'UNIQUE n'est que le filet (409, pas 500, s'il se déclenche).
- L3 — Fiche : « Statut : ready-for-dev » et commentaire « Validation non lancée » à retirer à la clôture de la boucle ; Change Log à compléter (une entrée).

### Réponses aux axes

1. **R1 à R6 / 68-2 / 68-3.** Ligne = compte + libellé + 12 montants + `recurrence` + `project_id` : couvre R1 révisée, R2 (le drapeau est porté), R3 (versions), R4, R6. 68-2 (préremplissage depuis douze mois glissants) ne demande rien de plus au modèle, sous réserve de M3 ; 68-3 (par compte, par projet) lit `budget_lines.project_id` et le réalisé par `journal_entry_lines.project_id` (`20260702000001_projects_analytics.sql:39-41`) : suffisant. Sous réserve de M2, pas de migration supplémentaire prévisible. Le seul risque de seconde migration est la convention de signe, d'où M2 ici.
2. **Migration.** P1 à P3, P5, P7 (aucune donnée écrite) et P8 : conformes. P6 : H2. Sauvegarde : trou **P1 si oublié** au sens où l'inventaire rougit déjà tout seul (`backup_inventory_matches_schema`) ; le trou silencieux est H1, que ce test ne voit pas.
3. **Règles.** Types réels `Asset|Liability|Revenue|Expense` (`entities/account.rs:12-17`) : exact. Groupes, comptes inactifs : M1. Projet d'une autre société, société étrangère : bien traités (AC 4, 11). Exercice clos : AC 6. Exercice futur : M4. Négatifs : M2.
4. **Trois points à vérifier.**
   - **AC 6** : permettre la création et la modification sur exercice clos. Un budget n'a aucun effet comptable ; l'interdire empêcherait de reconstituer le « Budget AG » passé (parcours de Sophie, PRD `:130`) et de comparer. Contre : une année close figée devrait peut-être l'être. Garde-fou possible : permis, audité, sans règle de plus. Arbitrage du Project Lead.
   - **AC 8** : plutôt refuser (409, code constant) la suppression de la version de référence tant qu'une autre existe, et la permettre quand elle est la seule version (aucune « référence » ne reste alors orpheline, et on ne force pas à désigner une version qu'on ne veut pas). Variante plus simple : refus total, désigner une autre d'abord. L'une et l'autre évitent le budget voté qui disparaît par un clic ; l'arbitrage revient au Project Lead.
   - **AC 15 (PAT)** : `require_not_pat` n'est posé que sur les routes d'administration (`lib.rs:589`, `middleware/rbac.rs:58`) ; les projets, eux, sont servis aux jetons d'API (`docs/api-external.md:16`). Suivre la famille : budgets ouverts aux PAT selon le rôle de la clé, lecture seule ou lecture-écriture, donc **aucun test de refus PAT** ; en revanche un test de non-régression de la garde de rôle de clé en écriture, et une ligne à `api-external.md` (AC 16) ou la mention « non exposé » si l'on veut garder les budgets hors de l'API publique. Décision de produit : à demander.
5. **Tests et découpage.** Deux crates et la documentation : sous le plafond de cinq, pas de découpage. Tests à ajouter à AC 15 : H1 (c), M3, M4, M5 ; mutations à prévoir : retirer le contrôle `Revenue|Expense` (un test d'API rouge), retirer l'UNIQUE `reference_key` (le test de concurrence rouge), retirer le scoping société de la lecture des lignes (le test 404 rouge), retirer la table de `TABLES_TO_TRUNCATE` (le garde d'inventaire rouge). La fiche ne liste aucune mutation : à ajouter à T7.
