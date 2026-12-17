# Story tva1-4 : Ligne d'écriture codée, côté serveur

Status: split

<!-- 2026-12-04 : découpée en tva1-4a (partie A, schéma et transport) et tva1-4b (partie B, proposition et contrôles)
     par le découpage décidé par l'orchestrateur, sept modules ; les deux filles reprennent les AC, renumérotés pour tva1-4b.
     Fiche conservée pour la trace, non développée. -->
<!-- Fiche écrite le 2026-12-04 par l'agent de fiche (bmad-create-story, mode non interactif), sur la branche de
     l'epic après la fusion de tva1-1a (commit 0b1a1bf75). Statut `drafted` jusqu'à la clôture de la boucle de
     validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-4-ligne-codee-serveur`, partie de
`epic/tva-1-codes` (tva1-1a fusionnée). **Issue** : refs #396 (aucune fermeture : #396 se ferme en TVA-5.5 ; commits
et PR en `refs #396`). **Migration** : oui, DDL seul, non breaking. **Dépend de** : tva1-1a (codes, équivalences,
`VatMethod`, `MethodSet`, `EMPLOIS`) ; **tva1-3** (réglage en vigueur à une date : `vat_settings::status_at`, migration
`20261203000003`) — le développement ne commence qu'après la fusion de tva1-3 dans la branche de l'epic ; tva1-2a pour
l'accès daté aux taux (`find_for_category_at_date` et le prédicat daté unique) — si tva1-2a n'est pas fusionnée au
démarrage, voir T0. **Bloque** : tva1-5 (le formulaire d'écriture, la liste des rôles de compte à l'écran).

**Modules touchés (signal de splitting, choix C-0-2 : crates Rust et paquets npm seuls)** : `kesh-core` (rôles,
fonctions pures de proposition, de contrôle et de scission), `kesh-db` (migration, entités, dépôt, sauvegarde),
`kesh-api` (routes, erreurs, export), `kesh-i18n` (messages serveur), et, **par le seul déploiement mécanique** du
champ neuf de `NewJournalEntryLine` (`vat: None`), `kesh-reconciliation` (4 sites), `kesh-seed` (2 sites) et
`kesh-report` (23 sites de test) : **sept modules, au-delà de la borne de cinq.** ⚠️ **Signal de splitting levé** ;
la découpe proposée (appliquée le 2026-12-04, cf. Change Log) est écrite au § *Découpe proposée*, et les AC sont
groupés en deux parties qui s'y prêtent : **partie A** (schéma, transport, inventaire) et **partie B** (proposition,
contrôles, scission, avertissements). Le frontend n'est pas touché (tva1-5).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe ses
écritures par l'API),
je veux **qu'une ligne d'écriture puisse porter un code TVA, son rôle (base ou TVA), le groupe qui lie la TVA à sa
base et, au besoin, la base déclarée**, que chaque compte puisse proposer un code par défaut, et que Kesh refuse à
l'enregistrement les codages impossibles selon le réglage TVA de la date de l'écriture et m'avertisse quand la TVA
s'écarte de base × taux,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1) et que
les écritures déjà passées — sans code — restent exactement ce qu'elles sont.

## Contexte

Conception finale de la TVA opposable (hors dépôt, cité « conception ») :

- **§ 1.2** — `accounts.default_vat_code_id` (nullable) **propose**, ne s'impose pas ; un compte de TVA (rôles
  `VatPayable`, `VatRecoverable` et leurs variantes différées) n'a **jamais** de défaut.
- **§ 1.3** — `journal_entry_lines` : `vat_code_id`, `vat_role` (`base`, `tax`, `base_deferred`, `tax_deferred`, ou
  NULL), `vat_group` (petit entier propre à l'écriture, lie une ligne de TVA à **sa** base ; deux bases au même code
  partagent une ligne de TVA, deux codes en ont deux), `vat_base_amount` (base déclarée d'une ligne de TVA sans base
  dans l'écriture : importation, transfert en reçu, acquisitions). **Ordre de proposition** : code saisi, code de
  l'article (documents), défaut du compte ; si ce défaut n'est pas valide pour la méthode en vigueur à la date,
  son équivalent pour cette méthode ; à défaut, aucun. **Contrôles** à l'enregistrement, avec la date de la ligne et
  les réglages de l'année : refus (code inactif ou non valide pour la méthode ; code imposable ou d'impôt préalable
  hors assujettissement ; ligne de TVA hors compte de TVA ou base sur un compte de TVA ; ligne de TVA en TDFN ou taux
  forfaitaire ; code de vente au débit d'une charge ; ligne `tax` sans base sauf `vat_base_amount` ; groupe à deux
  codes) et **avertissement** (TVA écartée de base × taux de plus d'un centime par ligne de base ; Kesh ne recalcule
  pas : la TVA déductible est celle qui a été facturée, art. 28 al. 1 LTVA, #396 c). **Gel par écriture** : le `PUT`
  remplace toutes les lignes (`journal_entries.rs:2224`) ; rien n'est encore gelé, mais les attributs de TVA doivent
  **traverser** le `PUT`.
- **§ 1.5** — rôles de compte `VatPayableDeferred` et `VatRecoverableDeferred` **déclarés dès TVA-1** ; leur emploi
  (mode reçu) vient en TVA-7.
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas au
  compte d'impôt préalable : la ligne de TVA se scinde en une part déductible (compte de TVA) et une part non
  déductible, portée au compte de la charge.
- **§ 9.1, ligne TVA-1.4**, et son ⚠️ : la liste des rôles de compte s'élargit ; vérifier si c'est une contrainte
  `CHECK` ou une énumération stricte, et P3. **§ 9.2, ligne TVA-1** : champs facultatifs de TVA sur les lignes
  d'écriture, `defaultVatCodeId` sur les comptes ; **refus neufs limités aux champs neufs**. **§ 11, risque 5** :
  énumérer tous les chemins d'écriture sur `journal_entry_lines`. **§ 12, ligne 1.4**.

Principe d'ensemble de la story : **une écriture sans attribut de TVA se comporte exactement comme avant** — mêmes
refus, même JSON, même audit à l'octet, aucune lecture neuve en base. Aucune donnée n'est migrée ; aucun chemin
automatique (factures, règlements, prestataires…) ne code encore ses lignes (TVA-5, TVA-7).

## Acceptance Criteria

### Partie A — Schéma, transport, inventaire

**AC-1 — Migration DDL seule.** Un fichier `crates/kesh-db/migrations/20261204000001_journal_lines_vat.sql`
(horodatage postérieur à `20261203000003` de tva1-3, choix C-4-1) — aucun `INSERT`, `UPDATE`, `REPLACE` ni `DELETE` ;
`kesh_version_min_required` inchangé, aucun bump Cargo (P1, P2, P2-bis). Son en-tête porte le SQL qui la défait
(`DROP` des contraintes, index et colonnes, remise de l'ancien `chk_accounts_role`, puis la ligne de
`_sqlx_migrations`), patron de `20261203000001_vat_codes.sql`. Contenu :

| Table | Ajout |
|---|---|
| `accounts` | `default_vat_code_id BIGINT NULL`, `CONSTRAINT fk_accounts_default_vat_code FOREIGN KEY … REFERENCES vat_codes(id) ON DELETE RESTRICT` |
| `journal_entry_lines` | `vat_code_id BIGINT NULL` (`fk_jel_vat_code` → `vat_codes(id)` `ON DELETE RESTRICT`) ; `vat_role VARCHAR(16) NULL` ; `vat_group SMALLINT NULL` ; `vat_base_amount DECIMAL(19,4) NULL` (type de `debit`, `20260412000001_journal_entries.sql:42`) |
| `journal_entry_lines` | `chk_jel_vat_role` : `vat_role IS NULL OR BINARY vat_role IN (BINARY 'base', BINARY 'tax', BINARY 'base_deferred', BINARY 'tax_deferred')` — **les quatre valeurs** (principe 7) |
| `journal_entry_lines` | `chk_jel_vat_all_or_none` : soit les quatre colonnes `NULL`, soit `vat_code_id`, `vat_role` et `vat_group` tous non `NULL` (patron `chk_jel_fx_all_or_none`, `20261114000003_journal_lines_foreign_currency.sql:36-50`) |
| `journal_entry_lines` | `chk_jel_vat_group` : `vat_group IS NULL OR vat_group BETWEEN 1 AND 999` |
| `journal_entry_lines` | `chk_jel_vat_base_amount` : `vat_base_amount IS NULL OR (vat_base_amount > 0 AND BINARY vat_role IN (BINARY 'tax', BINARY 'tax_deferred'))` — positive, le sens vient du côté de la ligne (C-4-4) |
| `journal_entry_lines` | index `idx_jel_vat_code (vat_code_id, entry_id)` (C-4-3) |
| `accounts` | `chk_accounts_role` **supprimée puis recréée** avec douze valeurs : les dix de `20260722000001_accounts_role_postable.sql:79-92` plus `VatPayableDeferred` et `VatRecoverableDeferred` ; `singleton_role` **inchangée** (C-4-5) |

Une ligne dont les quatre colonnes sont `NULL` — toutes les lignes existantes, et celles d'une sauvegarde antérieure —
passe chaque contrainte. **P3** : la migration n'emploie ni `DROP TABLE`, ni `DROP COLUMN`, ni `RENAME`, ni
`MODIFY COLUMN`, ni `CHANGE COLUMN` ; la suppression-recréation d'un `CHECK` qui **élargit** une liste n'est pas dans
la liste de P3 et n'est pas breaking à la lettre ; un commentaire SQL le dit, avec le fait qu'un binaire antérieur ne
démarre de toute façon pas sur une base migrée (C-4-6). Pas de marqueur `-- breaking-skip-bump:` (il vise les
opérations de P3). La forme exacte de la suppression-recréation (deux instructions `ALTER TABLE` ou une seule) se
vérifie sur le serveur de dev au rejeu de la migration (MariaDB) et au squash.

Test SQL direct (`#[sqlx::test]` sur le squash) : pour chaque contrainte neuve, une ligne qui la viole est refusée
(rôle `Tax` — `BINARY` —, rôle inconnu, code sans rôle, rôle sans groupe, groupe 0 et 1000, `vat_base_amount` sur une
ligne `base`, `vat_base_amount` à 0, `vat_code_id` inexistant — clé étrangère) ; une ligne sans attribut passe ; un compte de
rôle `VatPayableDeferred` s'insère ; un rôle `VatSomething` est refusé.

**AC-2 — Rôles de compte, deux copies.** `VatPayableDeferred` et `VatRecoverableDeferred` s'ajoutent à
`AccountRole` dans `crates/kesh-db/src/entities/account.rs:90-168` **et** `crates/kesh-core/src/chart_of_accounts/mod.rs:51-161`
(`ALL` de 10 → 12, `as_str`, `FromStr` s'il existe, `is_singleton` → `false` pour les deux, `accepts_account_type` :
`VatPayableDeferred` → passif, `VatRecoverableDeferred` → actif, comme leurs variantes ordinaires). Le test
`singleton_list_matches_sql_generation_expression` (`crates/kesh-db/src/repositories/accounts.rs:6634-6735`, dont la
comparaison au `CHECK_CLAUSE` de `chk_accounts_role`, `:6700-6733`) reste vert sur douze rôles ; les commentaires
« 10 rôles » / « 9 autres » (`account.rs:116`, `chart_of_accounts/mod.rs:148`, `:862`) sont recomptés (grep
`\b(9|10)\b` sur ces fichiers, chaque occurrence triée). `crates/kesh-report/src/balance_sheet.rs:152-160` (match à
`_ => None`) : les deux rôles différés restent au passif et à l'actif, comme leurs variantes ; test ajouté. Les
plans comptables (`assets/charts/*.json`) ne changent pas (rôles non singletons : la garde de
`chart_of_accounts/mod.rs:787` ne les exige pas). L'écran des comptes (`ACCOUNT_ROLES`, `ROLE_FALLBACK`, clés
`account-role-*`) est laissé à **tva1-5** (C-4-7).

**AC-3 — Entités et transport dans le dépôt.**
- `kesh-db` déclare `LineVat { code_id: i64, role: VatLineRole, group: i16, base_amount: Option<Decimal> }` et
  l'énumération `VatLineRole` (quatre variantes, `as_str` / `FromStr`, patron `entities/line_type.rs:19-80`) ; la
  fonction pure de forme et les règles vivent dans `kesh-core` (AC-9) — l'énumération y est déclarée et `kesh-db` la
  réutilise si le graphe des dépendances le permet (patron `VatMethod` de tva1-1a), sinon une copie gardée par un test
  d'égalité des listes (patron `AccountRole`).
- `NewJournalEntryLine` (`entities/journal_entry.rs:251`) gagne **un** champ `vat: Option<LineVat>` (C-4-2), sans
  `Default` (le principe du type : « chaque site de construction dit ce qu'il pose ») ; **tous** les sites de
  construction reçoivent `vat: None`, sauf la contre-passation (AC-6) et la saisie (AC-5). Recensés à la fiche : 49
  en production (dont `invoice_settlements.rs` 7, `grouped_settlements.rs` 5, `supplier_invoices.rs` 5, `invoices.rs`
  4, `credit_notes.rs` 4, `fx_revaluation.rs` 2, `journal_entry_conversions.rs` 2, `opening_complement.rs` 1,
  `journal_entries.rs:3800` 1, `routes/journal_entries.rs` 1, `opening_balances.rs` 1, `provider_accept.rs` 1,
  `wise.rs` 1, `kesh-reconciliation` `manual.rs` 2 et `split.rs` 2, `kesh-seed/src/pieges.rs` 2,
  `test_fixtures::chf_line` 1), environ 58 dans les `mod tests` et environ 158 dans les dossiers `tests/` (les sites en
  `..chf_line(..)` ne cassent pas). Le compilateur fait l'inventaire ; le Dev Agent Record **recompte** les sites
  touchés par `grep -rn 'NewJournalEntryLine {' crates/` aux deux bornes.
- `JournalEntryLine` (`:152`) gagne les quatre colonnes (et une méthode `vat() -> Option<LineVat>`, patron
  `foreign()`) ; `LINE_COLUMNS` (`repositories/journal_entries.rs:108-110`) et la copie de
  `list_all_lines_by_company` (`:2599-2611`) les lisent.
- `insert_lines` (`:162`, les deux `INSERT` `:174` et `:196`) écrit les quatre colonnes ; ce reste le **seul** site
  d'`INSERT` de production.
- `is_no_op_change` (`:1846`) compare aussi les attributs de TVA : un `PUT` qui ne change qu'un code n'est **pas** un
  no-op.
- `line_snapshot_json` (`:1532`) ajoute `"vat": { "codeId", "role", "group", "baseAmount"? }` **seulement si** la ligne
  en porte (patron `foreign`) : l'audit d'une écriture sans TVA reste identique à l'octet (test d'égalité sur une
  écriture CHF existante).
- Garde `crates/kesh-db/tests/journal_entries_modification.rs:113-135` (`COLONNES_DES_LIGNES`, liste close comparée au
  schéma `:196-210`) : les quatre colonnes y entrent ; test neuf : un `PUT` qui reprend une ligne codée la rend
  codée à l'identique (les attributs **traversent** le `PUT`, `:2224` puis `:2242`).

**AC-4 — Comptes : `defaultVatCodeId`.**
- `accounts` : `Account`, `NewAccount`, `AccountUpdate` (`entities/account.rs:222`, `:447`, `:512`) et `COLUMNS` /
  `FIND_BY_ID_SQL` (`repositories/accounts.rs:51`, `:59`) portent `default_vat_code_id` (sites de construction de
  `NewAccount` et `AccountUpdate` : `None` ou valeur reprise, recomptés au Dev Agent Record).
- API (`routes/accounts.rs`) : `CreateAccountRequest` (`:40`) accepte `defaultVatCodeId` facultatif ;
  `UpdateAccountRequest` (`:224`) l'accepte en `Option<Option<i64>>` : **absent = inchangé** (pas d'exigence neuve
  pour les clients existants, à la différence de `role`, `:577`), `null` = retiré, entier = posé ; `AccountResponse`
  (`:385`) le rend **toujours** (`null` compris).
- Refus, tous limités au champ neuf ou à sa combinaison avec un rôle de TVA : code inconnu ou d'une autre société →
  `400 VALIDATION_ERROR` nommant `defaultVatCodeId` ; code inactif → refusé, **sauf** s'il est déjà le défaut du
  compte (patron C-1a-rp1-3) ; défaut sur un compte de rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred` ou
  `VatRecoverableDeferred` (conception § 1.2), y compris quand c'est le rôle qui change sur un compte qui porte un
  défaut → `400 VAT_DEFAULT_ON_VAT_ACCOUNT` (variante dédiée, message i18n, `details.accountId`). L'archivage et la
  réactivation ne touchent pas le défaut. Changer le défaut ne touche **aucune** ligne (test : une ligne codée d'après
  l'ancien défaut garde son code).
- Audit : `account.created` / `account.updated` portent la valeur, selon la forme existante de leurs détails (à lire
  à T0, `accounts.rs:415`, `:1581`).

**AC-5 — API des écritures : champs facultatifs.**
- `CreateJournalEntryLineRequest` (`routes/journal_entries.rs:71`, partagé par `POST` et `PUT`, `:163`) gagne
  `vat: Option<VatLineRequest>` (`#[serde(default)]`), `VatLineRequest { codeId, role, group, baseAmount? }` ;
  `role` et `baseAmount` reçus en **chaîne** (patron `ForeignLineRequest`, `:98-103` : un mauvais type rend `400` et
  non le `422` d'Axum), `codeId` et `group` en entiers.
- `JournalEntryLineResponse` (`:173`) gagne `vat` **omis** quand la ligne n'en porte pas (patron `foreign`), si bien
  que le JSON d'une écriture sans TVA ne change pas ; `impl From<JournalEntryLine>` (`:299-322`) le remplit.
- Contrôles de **forme** (sans base, avant toute lecture, dans `parse_entry_body`, `:667`) : `role` hors des quatre
  valeurs, `group` hors 1-999, `baseAmount` non décimal, nul, négatif ou de plus de quatre décimales, `baseAmount` sur
  un rôle autre que `tax` → `400 VALIDATION_ERROR` avec `details.line` (variante `ValidationAtLine`, `errors.rs:662`),
  message nommant le champ (`lines[i].vat.role`…). Rôles différés : `base_deferred` et `tax_deferred` sont
  **refusés par l'API** jusqu'à TVA-7 → `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED` (C-4-8).
- Le contrôle des doublons du `POST` (`JOURNAL_ENTRY_PROBABLE_DUPLICATE`) **ignore** les attributs de TVA (C-4-9) :
  deux écritures identiques qui ne diffèrent que par le code restent des doublons probables. Test.
- Une ligne en devise peut être codée ; `vat_base_amount` est en CHF.

**AC-6 — Inventaire des chemins d'écriture sur `journal_entry_lines`, et leur traitement des colonnes neuves.**
Un tableau au Dev Agent Record, **ensemble clos** relu au code à T0 (règle « inventorier les sites non résolus ») ;
celui de la fiche, lu au code de la branche de l'epic :

| Chemin | Site | Colonnes neuves |
|---|---|---|
| Saisie `POST /journal-entries` | `routes/journal_entries.rs:912` → `create_with_policy` (`journal_entries.rs:384`) → `create_in_tx_inner` (`:579`) → `insert_lines` (`:864`) | portées depuis la requête ; contrôlées (partie B) |
| Modification `PUT /journal-entries/{id}` | `routes/journal_entries.rs:1179` → `update` (`:1997`) → `update_in_tx` (`:2020`), `DELETE` `:2224`, `insert_lines` `:2242` | portées depuis la requête ; contrôlées ; traversent le remplacement |
| Contre-passations (`reverse_in_tx` `:3137`, `reverse_owned_in_tx` `:3212`, `reverse_at_next_fiscal_year_start_in_tx` `:3508`, toutes par `reverse_in_tx_inner` `:3646`) | lecture des lignes `:3761`, reconstruction `:3800` | **recopiées** de l'origine (débit et crédit permutés, même code, rôle, groupe, base) ; **non contrôlées** (C-4-10) — une contre-passation de 2025 datée en 2026 sur une année non assujettie reste possible |
| Factures (`invoices.rs:2552`), avoirs (`credit_notes.rs:753`), règlements et soldes (`invoice_settlements_write.rs:363`, `:744`), règlements groupés et lots (`grouped_settlements.rs:1179`), factures fournisseur et paiements (`supplier_invoices.rs:2304`, `:2715`), rapprochements (`routes/reconciliation.rs:3054`, `:4076`, `:4555`, `:5444`, `:5920`), prestataires (`provider_accept.rs:1616`), Wise (`wise.rs:1159`), conversions (`journal_entry_conversions.rs:615`, `:625`, `:747`), réévaluation (`fx_revaluation.rs:940`), soldes de départ (`opening_balances.rs:504`) et leur complément (`opening_complement.rs:741`), démonstration (`kesh-seed/src/pieges.rs:527`) | `create_in_tx*` | `vat: None` : colonnes `NULL` ; aucun codage automatique avant TVA-5 et TVA-7 |
| Suppressions (`delete_in_tx` `:2417`, `unvalidate` des factures et des factures fournisseur) | `DELETE FROM journal_entries`, cascade | sans objet |
| Lettrage (`letterings.rs:1204`, `:1409`), réimputation analytique (`project_reassignment.rs:369`) | `UPDATE` de colonnes nommées | ne touchent pas les colonnes neuves (vérifié par lecture de leur `SET`) |
| Restauration d'une sauvegarde (`backup.rs:896`, `restore_body`) et remise à zéro de la démonstration (`kesh-seed/src/lib.rs:635`) | génériques (colonnes lues de `information_schema` / `DELETE` de table) | colonnes copiées telles quelles ; `NULL` depuis une sauvegarde antérieure (AC-7) |
| Rejeux `post_restore` | aucun n'écrit la table (`20261010000001` retiré, `20261010000002` exempté) | sans objet |
| Serveur MCP | lecture seule ; sorties explicites (`mcp/outils/ecritures.rs:124-155`) | non exposées (aucun champ neuf aux outils) |

Un chemin trouvé à T0 hors de ce tableau s'y ajoute avec son traitement, ou s'écrit comme angle mort assumé.
⚠️ Le gel par écriture (conception § 1.3) n'existe pas encore : aucune garde neuve dans `modification_guard`
(`:1629`).

**AC-7 — `.keshbackup`, export global, garde-fous de migration.**
- **`.keshbackup`** : l'export et la restauration sont génériques (`backup.rs:357`, `:896`) ; les colonnes neuves
  sont nullables, donc tolérées absentes par `missing_required_columns` (`backup.rs:782`,
  `admin_backup/import.rs:595-648`). Elles **n'entrent pas** à `ABSENCES_ADMISES_EPIC_37` (précédent de la Story 47-1,
  `accounts.mirror_account_id`, dont `admin_full_import_e2e.rs:7290-7298` affirme l'absence ; C-4-11). Tests :
  aller-retour d'une société portant une ligne codée (`base` et `tax` d'un même groupe, une `tax` avec
  `vat_base_amount`) et un compte avec défaut, identité **colonne par colonne** ; import d'une sauvegarde privée des
  cinq colonnes neuves (patron `full_import_of_a_0_19_1_backup_without_any_new_column`, `:7327-7360`), accepté,
  colonnes `NULL`. L'ordre de `TABLES_TO_TRUNCATE` convient (`journal_entry_lines` `:67` et `accounts` `:120` avant
  `vat_codes` `:126`) ; `orphelins` (`backup.rs:1984`) voit les deux clés neuves sans changement.
- **Emplois des codes** : `vat_codes::EMPLOIS` (`repositories/vat_codes.rs:43`) reçoit `("journal_entry_lines",
  "vat_code_id")` et `("accounts", "default_vat_code_id")` (C-4-12) ; la garde `toute_cle_vers_vat_codes_est_triee`
  (`crates/kesh-db/tests/vat_codes_repository.rs:58-91`) reste verte ; tests : `DELETE /vat-codes/{id}` d'un code porté
  par une ligne ou par un défaut → `409 VAT_CODE_IN_USE` ; `inUse` de `GET /vat-codes` vrai ; champs structurants figés.
- **Export CSV global** : `accounts.csv` gagne `default_vat_code_id` et `journal_entry_lines.csv` les quatre colonnes,
  **en fin d'en-tête** (`exports/csv_tables.rs:312-355` et `:411-458`) ; la garde de colonnes de `csv_tables.rs` reste
  verte ; tests à épingle mis à jour d'abord (`:2348-2359` « 16 colonnes depuis la Story 47-1 » → 17, `:2385`
  `header.last()`, `:2645-2725` lignes exactes) ; `export_global_chaque_colonne_decimal_a_l_echelle_du_schema`
  (`crates/kesh-api/tests/exports_global_e2e.rs:2555-2910`) : une ligne de montage porte `vat_base_amount` à la valeur
  posée, et les décomptes passent de `(39, 25, 11, 3)` (`:2842`) à `(40, 26, 11, 3)` et `verifiees` (`:2910`) de 39 à
  40, doc-comment compris — **recomptés** à la source au développement, après la fusion de tva1-3.
- **P5** : ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict `tracked-by-sqlx` : `ADD COLUMN` sans
  `IF NOT EXISTS`, une re-exécution échouerait) ; en-tête `## Table d'audit (N migrations)`, ligne `Total` (« + 1 Story
  tva1-4 ») et partition **recomptés** depuis le tableau (`ls crates/kesh-db/migrations/*.sql | wc -l` et
  `grep -c '^| \`20'`).
- **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté, chaque site déclaré ;
  `migrations_upgrade_path.rs` (couplage positionnel assumé) : `assert_eq!(total, …)` (`:143`) et la fenêtre
  `total - …` (`:247`) avancent **ensemble** d'un cran pour garder la frontière à la 35ᵉ migration, généalogies et
  textes compris (`:49`, `:68`, `:140`, `:239`, `:250`) — valeurs de départ relues **après** la fusion de tva1-3 (100 et
  66 à la fiche, avant tva1-3), repérage `grep -nE '\b(<total>|<fenêtre>)\b'`. Les montages des bases antérieures qui
  posent et retirent des colonnes lues par le dépôt (`crates/kesh-db/tests/common/mod.rs:84-158`,
  `COLONNES_LIGNES_EN_DEVISE`, `COLONNES_MULTI_DEVISES`, `COLONNES_MIROIR`, et leurs appelants
  `migrations_upgrade_path.rs`, `grouped_settlements.rs:1324-1398`, `lettering_documents_backfill.rs:192,261`)
  reçoivent les colonnes neuves de `journal_entry_lines` et d'`accounts` (liste neuve ou existante), sans quoi le dépôt
  lit une colonne absente.
- **P7** : aucune écriture de données ; `every_data_backfill_migration_is_triaged` vert sans entrée.
- **P8** : la migration ne change plus après son premier passage dans une base persistante d'un autre agent ; ligne
  ajoutée à `crates/kesh-db/migrations.sha384` (garde `published_migrations_keep_their_checksums`).
- **Schéma de test** : `crates/kesh-db/test-schema/0001_schema_squash.sql` mis à jour en forme **minimale** (C-1a-rp1-1 :
  compte de migrations de l'en-tête, colonnes, contraintes et index neufs à leur place, `chk_accounts_role`
  `:146`), `test_schema_guard.rs` vert.
- Gardes **non** touchées (vérifié à la fiche, à revérifier à T0) : `dates_recues_garde.rs` (`COMPTE_CHAMPS`, champs de
  date seulement), `account_columns_inventory.rs` (colonnes `*_account_id`), `admin_full_export_e2e.rs:281` et
  `migrations_fresh_install.rs` (tables), `pre_upgrade_backup/tests.rs:55`, `backup_inventory_matches_schema`. Les
  registres de routes (`audit_route_registry.rs`, `admin_pat_denied_e2e.rs`) ne bougent que par la route de l'AC-10,
  une lecture (à vérifier à T0 : un registre des lectures, s'il en est un, la reçoit).

### Partie B — Proposition, contrôles, scission, avertissements

**AC-8 — Le réglage de la date.** Les contrôles et la proposition lisent `vat_settings::status_at(executor,
company_id, date)` de tva1-3 (AC-9 de sa fiche), **dans la transaction** de l'écriture, à la date de l'écriture
(`journal_entries.entry_date`, la seule date ; les lignes n'en ont pas). `StatutTva::NonAssujetti` ou
`Assujetti { reglage.method, … }`. Rien n'est lu en base si aucune ligne de l'écriture ne porte d'attribut de TVA.

**AC-9 — Fonctions pures (`kesh-core`).** Un module `crates/kesh-core/src/accounting/vat_lines.rs` :
- `proposer_code(entree: EntreeProposition) -> Proposition` : `entree` = code saisi, code de l'article (toujours
  `None` dans cette story : **hors périmètre jusqu'à TVA-5**, le paramètre existe pour l'ordre), défaut du compte
  (`id`, `actif`, `methods`), équivalences du défaut (méthode → code, avec `actif` et `methods` du code cible), statut
  de la date ; `Proposition { code_id: Option<i64>, source: Option<SourceProposition> }`, `SourceProposition` ∈
  `Saisi`, `Article`, `Compte`, `Equivalence`. Règles : le saisi l'emporte ; sinon l'article ; sinon le défaut **s'il
  est actif et valide pour la méthode** ; sinon son équivalent actif et valide pour la méthode ; sinon rien. Société
  **non assujettie** à la date : aucun code proposé hors saisi (un défaut imposable y serait refusé, AC-11). Tests : chaque branche, défaut inactif, équivalent inactif, équivalent non valide, aucune équivalence pour
  la méthode, non assujettie.
- `controler_lignes(lignes: &[LigneACoder], statut, codes: &HashMap<i64, CodeLu>, taux: &HashMap<i64, Option<Decimal>>)
  -> Result<Vec<AvertissementTva>, RefusTva>` : l'ordre des refus de l'AC-11 ; `RefusTva { ligne: usize, motif }`.
- `scinder_tva(montant: Decimal, deductible_pct: Decimal) -> (Decimal, Decimal)` : part déductible =
  `arrondi_centime(montant × pct / 100)` (arrondi de `line_vat_amount`, `accounting/vat.rs:40`), non déductible =
  `montant − déductible` ; somme exacte ; tests à 100, 0, 50, 33,33 et sur des montants à demi-centime.

**AC-10 — Proposition, route de lecture.** `GET /api/v1/vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` (tout rôle
authentifié, clés d'API comprises, patron des lectures de `routes/vat_codes.rs`) rend `{ "vatCodeId": n|null,
"source": "account"|"equivalence"|null, "method": "effective"|"net_tax_rate"|"flat_rate"|null }` (`method` `null` hors
assujettissement) ; `accountId` d'une autre société → `404` ; paramètres absents ou mal formés → `400
VALIDATION_ERROR` nommant le paramètre (`date` analysé à la main, patron du `GET /vat-settings/status` de tva1-3).
C'est la source unique de la proposition pour tva1-5 (C-4-13). **Le serveur ne recopie jamais d'office** le défaut sur
une ligne reçue sans `vat` : le contrat des clients existants ne change pas (C-4-14, Q-4-4).

**AC-11 — Contrôles à l'enregistrement, refus.** Pour toute écriture dont une ligne porte `vat`, au `POST` et au `PUT`,
dans la transaction, **après** le contrôle des comptes (`validate_lines_accounts_in_tx`, `journal_entries.rs:269`,
étendu pour lire `role`, `account_type` et `default_vat_code_id`) et le contrôle des devises (`:2166` au `PUT`, son
pendant au `POST`), **avant** `PERIOD_LOCKED` (`:2185`) ; l'ordre se documente au doc-comment d'`update_in_tx`
(`:1979-1995`) et de son pendant. Le premier refus rencontré, ligne par ligne dans l'ordre de la requête puis groupe
par groupe, est rendu en **`400`** par une variante dédiée d'`AppError` (patron `VatCodeDuplicate`, `errors.rs:1026`,
`:4092`) avec `details: { "line": n }` (1-based, comme `ValidationAtLine`) et, pour les refus de groupe, `"group": g` ;
message i18n `error-vat-line-<motif>` dans les **quatre** catalogues. Codes :

| Ordre | Code | Condition |
|---|---|---|
| 1 | `VAT_CODE_NOT_FOUND` | `codeId` inconnu ou d'une autre société |
| 2 | `VAT_CODE_INACTIVE` | code inactif — **sauf**, au `PUT`, s'il était déjà porté par une ligne de l'écriture avant la modification (C-4-15) |
| 3 | `VAT_CODE_NOT_REGISTERED` | date hors assujettissement (`NonAssujetti`) et code imposable ou d'impôt préalable : genre `sale` avec `rate_category` non nulle, `purchase`, `acquisition`, `correction` (C-4-16) |
| 4 | `VAT_CODE_NOT_VALID_FOR_METHOD` | assujettie et code non valide pour la méthode de l'année (`MethodSet::contains`) |
| 5 | `VAT_TAX_LINE_NOT_ALLOWED` | rôle `tax` et méthode `net_tax_rate` ou `flat_rate` (conception § 1.4) |
| 6 | `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` | rôle `tax` sur un compte dont le rôle n'est ni `VatPayable` ni `VatRecoverable` (C-4-17) |
| 7 | `VAT_BASE_LINE_ON_VAT_ACCOUNT` | rôle `base` sur un compte de rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred` ou `VatRecoverableDeferred` |
| 8 | `VAT_SALE_CODE_ON_EXPENSE_DEBIT` | code de genre `sale`, ligne au débit, compte de type `Expense` |
| 9 | `VAT_GROUP_MIXED_CODES` | deux codes différents dans un même groupe (par groupe) |
| 10 | `VAT_TAX_LINE_WITHOUT_BASE` | ligne `tax` sans `baseAmount` dans un groupe qui n'a aucune ligne `base` (par groupe) |

Les refus de forme de l'AC-5 et le refus des rôles différés passent avant. Rien n'est écrit en cas de refus.
Tests : un test par code (au `POST` et, pour 2, au `PUT`), un test d'ordre (deux refus sur une écriture, le premier
rendu), un test « écriture sans TVA » où aucune de ces lectures n'a lieu (comportement et audit identiques), isolation
entre deux sociétés, un test par statut (non assujettie, effective, TDFN).

**AC-12 — Avertissement base × taux, et scission.** Pour chaque ligne `tax` d'un groupe dont le code a une
`rate_category` : taux = `vat_rates` de cette catégorie **à la date de l'écriture** par l'accès daté de tva1-2a
(`find_for_category_at_date`, en version générique sur l'exécuteur) ; base `B` = `baseAmount` de la ligne s'il est
posé, sinon la somme des lignes `base` du groupe (crédit moins débit en valeur absolue, sens de la ligne `tax`
ignoré) ; attendu = `line_vat_amount(B, taux)` ; si la ligne est sur un compte `VatRecoverable` et que
`deductible_pct` < 100, attendu = part déductible de `scinder_tva(attendu, pct)`. Écart > 0,01 × max(1, nombre de
lignes `base` du groupe) → avertissement `{ "code": "VAT_AMOUNT_DEVIATION", "line": n, "group": g, "expected":
"…", "found": "…" }`. Aucun taux à la date pour la catégorie → avertissement `VAT_RATE_MISSING_AT_DATE` (`line`,
`group`, `category`), sans refus (le refus d'un taux absent est l'affaire de tva1-2a pour les documents). Kesh **ne
recalcule rien** et n'écrit aucune ligne de lui-même.
- **Scission** (conception § 3.1) : la part non déductible se porte au compte de la charge par une **ligne ordinaire,
  sans attribut de TVA** (C-4-18, Q-4-1) ; la part déductible est la ligne `tax` sur le compte d'impôt préalable. Le
  serveur la **contrôle** par l'avertissement ci-dessus ; la saisie qui la produit est celle de tva1-5, avec
  `scinder_tva` (exposée par une table de vecteurs de test partagée, à recopier dans le test TypeScript de tva1-5).
- **Réponse** : `POST` et `PUT` portent `warnings: [ … ]` **omis** quand il est vide (le JSON d'une écriture sans
  avertissement ne change pas) ; `JournalEntryResponse` (`:210`).
- **Audit** (principe 5 de la conception) : les détails de `journal_entry.created` (`:904-915`) et de
  `journal_entry.updated` (`:2276-2286`) portent `vatWarnings` quand il en est — absent sinon (octets inchangés).
- Tests : TVA exacte, à un centime (pas d'avertissement), à deux centimes (avertissement), deux bases dans un groupe
  (tolérance 0,02), `baseAmount`, déductible à 50 %, catégorie sans taux à la date, taux 2023 (7,7) pour une écriture
  de 2023 et 8,1 pour 2024.

### Documentation

**AC-13 — `docs/api-external.md` et i18n.**
- `docs/api-external.md` : § « Saisir une écriture » / « Modifier une écriture » : l'objet `vat` des lignes
  (requête, réponse, omis quand absent), les refus neufs (tableau de l'AC-11 et de l'AC-5), `warnings`, la
  contre-passation qui recopie les codes ; § des comptes : `defaultVatCodeId`, `VAT_DEFAULT_ON_VAT_ACCOUNT`, les deux
  rôles de compte neufs (liste des rôles et colonnes de `accounts.csv` de `:1468`, « seize colonnes » → dix-sept) ;
  colonnes de `journal_entry_lines.csv` (`:1388`) ; la route de proposition ; « *depuis la release de l'Epic 81* »
  (C-1a-dev-7). Tableau des codes d'erreur (§ 10) complété.
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : `error-vat-line-*` (dix motifs de
  l'AC-11), `error-vat-role-deferred-not-supported`, `error-vat-default-on-vat-account`, dans un **bloc propre** à la
  story ; les garde-fous i18n du dépôt (propriété des clés, `sitesTotal` si une clé serveur y est comptée) relus à T0
  et recomptés.
- Manuel utilisateur : **rien dans cette story** (aucun contrôle visible avant tva1-5, qui documente la saisie) ; le
  manuel d'administration ne change pas.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [ ] **T0 — Relectures** (AC-6, AC-7) : fusions de tva1-3 et de tva1-2a dans la branche de l'epic constatées
  (`status_at`, accès daté générique ; à défaut de tva1-2a, rendre `find_for_category_at_date` générique sur
  l'exécuteur dans cette story et le dire au Change Log) ; recompter les totaux de migrations et de colonnes
  décimales ; relire l'inventaire de l'AC-6 au code (grep `journal_entry_lines` et les appelants de
  `create_in_tx*`) ; forme des détails d'audit des comptes.
- [ ] **T1 — Migration et schéma** (AC-1, AC-7) : tests SQL des contraintes (rouges), migration, squash minimal,
  `migrations.sha384`, audit d'idempotence, P6 (`migrations_upgrade_path.rs`, `common/mod.rs`).
- [ ] **T2 — Rôles** (AC-2) : tests de l'énumération et du `CHECK` (rouges), deux copies, bilan.
- [ ] **T3 — Transport** (AC-3, AC-5, AC-6) : test du `PUT` qui garde les codes, test de contre-passation qui les
  recopie, test d'audit inchangé, tests de forme ; `LineVat`, `vat: None` partout, `insert_lines`, `LINE_COLUMNS`,
  `is_no_op_change`, `line_snapshot_json`, DTO.
- [ ] **T4 — Comptes** (AC-4) : tests des refus et de l'absence = inchangé ; entité, dépôt, route.
- [ ] **T5 — Fonctions pures** (AC-9) : tests unitaires de `proposer_code`, `controler_lignes`, `scinder_tva`.
- [ ] **T6 — Contrôles et avertissements** (AC-8, AC-11, AC-12) : tests e2e par code et par statut (montage de
  `vat_settings` par le dépôt de tva1-3), puis le branchement dans `create_in_tx_inner` et `update_in_tx`.
- [ ] **T7 — Proposition** (AC-10) : tests de la route, puis la route.
- [ ] **T8 — Sauvegarde, export, emplois** (AC-7) : tests d'aller-retour, d'import antérieur, d'emploi, d'export ;
  puis `EMPLOIS`, CSV.
- [ ] **T9 — Documentation et i18n** (AC-13).
- [ ] **T10 — Gates** : nextest **complète** (la story touche `kesh-db`), gate frontend (aucun fichier frontend touché :
  non-régression), E2E partiel des specs touchant les écritures et les comptes (`journal-entries*.spec.ts`,
  `vat-purchase-assistant.spec.ts`, `accounts*.spec.ts`), au dernier commit de code ; ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `0b1a1bf75`)

- **Lignes** : `NewJournalEntryLine` (`crates/kesh-db/src/entities/journal_entry.rs:251` : `account_id`, `debit`,
  `credit`, `project_id`, `foreign`), sans `Default` voulu ; `JournalEntryLine` (`:152`). Seul `INSERT` de production :
  `insert_lines` (`repositories/journal_entries.rs:162`, variantes `:174` CHF et `:196` devise), appelé par
  `create_in_tx_inner` (`:864`) et `update_in_tx` (`:2242`). Précédent du champ neuf : `foreign` (Story 37-3a), même
  forme de déploiement.
- **`PUT`** : `modification_guard` (`:2118`), `has_revaluation_line`, comptes (`:2151`), devises (`:2166`), verrou de
  période (`:2185`), lettrage (`:2201`), no-op (`:2214`), `DELETE` (`:2224`), en-tête (`:2229-2241`), `insert_lines`
  (`:2242`), équilibre (`:2245`), audit (`:2276`).
- **API** : `routes/journal_entries.rs` — DTO `:71`, `:103`, `:131`, `:150`, `:163`, `:173`, `:210` ;
  `prepare_new_journal_entry` (`:645`), `parse_entry_body` (`:667`), `draft_to_new_entry` (`:720`),
  `parse_line_amounts` (`:769`). Erreurs : `AppError::Validation` (`errors.rs:195`, français littéral),
  `ValidationAtLine` (`:662`), variantes i18n par `t_args` (`:78`) — patron `VatCodeDuplicate` (`:1026`, `:4092`).
  Avertissements non bloquants : aucun sur les écritures ; précédents `provider_imports.rs:192` (`ImportWarning`),
  `bank_statements_manual.rs:79`.
- **Rôles de compte** : colonne `accounts.role` + `CHECK` `chk_accounts_role` et colonne générée `singleton_role`
  (`20260722000001_accounts_role_postable.sql:74-105`) ; énumération double (`entities/account.rs:90`,
  `chart_of_accounts/mod.rs:51`) ; désignations parallèles des comptes de TVA dans `company_invoice_settings`
  (`default_vat_payable_account_id`…, `repositories/company_invoice_settings.rs:88`, `:104`, `:2028`) — **non**
  employées par cette story (C-4-17).
- **Codes** : `VatCode` (`entities/vat_code.rs:22`, `kind()`, `methods()`), `VatCodeEquivalence` (`:64`) ;
  `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`, transaction), `equivalences_of_in_tx`
  (`:124`), `EMPLOIS` (`:43`) et sa garde.
- **Taux** : `vat_rates::find_for_category_at_date(pool, company_id, category, date)` (`repositories/vat_rates.rs:89`,
  pool seulement à la fiche ; tva1-2a en fait l'accès daté unique) ; `line_vat_amount` (`kesh-core/src/accounting/vat.rs:40`).
- **Réglages** : `vat_settings::status_at` de tva1-3 (fiche `81-3-reglages-tva-par-annee.md`, AC-9), générique en
  exécuteur, deux requêtes indexées.
- **Index** : `journal_entry_lines` n'a pas de date ; `idx_journal_entries_company_date (company_id, entry_date)`
  (`20260412000001_journal_entries.sql:33`) sert le filtre par période ; `idx_jel_vat_code (vat_code_id, entry_id)`
  sert la clé étrangère, les emplois et la jointure du formulaire de TVA-3 (mesure de performance : TVA-3, risque 11).
- **Assistant d'achat** : `frontend/src/lib/features/journal-entries/vat-purchase.ts` calcule côté client et poste des
  lignes ordinaires ; aucun calcul de TVA côté serveur sur les écritures saisies (inchangé ici).

### Découpe proposée (signal de splitting, non appliquée)

- **tva1-4a — Ligne codée : schéma, transport, inventaire** (partie A, AC-1 à AC-7, AC-13 pour sa part) :
  migration, rôles, `LineVat` et son déploiement mécanique, comptes, API de forme, contre-passation, sauvegarde,
  export, emplois, gardes. Sept modules, dont trois par le seul `vat: None` — dérogation à écrire (« rollout
  mécanique », règle de splitting § *Comment splitter*), ou découpe plus fine si l'orchestrateur la préfère.
- **tva1-4b — Ligne codée : proposition, contrôles, scission** (partie B, AC-8 à AC-12, AC-13 pour sa part) :
  `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` — quatre modules. Dépend de tva1-4a et de tva1-3.

### Pièges

- **Rien ne change pour une écriture sans TVA** : ni lecture neuve, ni champ neuf au JSON, ni octet neuf à l'audit.
  C'est ce qui rend le contrat additif (conception § 9.2) ; un test le constate sur une écriture existante.
- **`registered_to` inclusif, `valid_to` exclusif** (tva1-3, Pièges) : ne pas recopier un prédicat.
- **Le jour** : la date de l'écriture, jamais `state.horloge` ; aucune forme interdite par `date_du_jour_garde.rs`.
- **Ne pas classer « compte de TVA » par numéro** (1170/1171, 2200/2201 : l'impôt anticipé n'est pas la TVA, Story
  18-1) : par le rôle seulement.
- **Ne pas élargir `singleton_role`** : ce serait un `MODIFY COLUMN` (P3).
- **Le `CHECK` doit admettre les lignes tout `NULL`** : sinon l'import d'une sauvegarde antérieure échoue.
- **Propagation** : après tout correctif de revue, greper le symptôme (`vat_role`, `VatLineRole`, les codes d'erreur)
  sur code, fiche, `docs/api-external.md` et les quatre catalogues.

### Project Structure Notes

Fichiers neufs : `crates/kesh-db/migrations/20261204000001_journal_lines_vat.sql`,
`crates/kesh-core/src/accounting/vat_lines.rs`, `crates/kesh-api/tests/journal_entries_vat_e2e.rs` (nom libre).
Modifiés : ceux cités aux AC. Aucun fichier du frontend.

### References

- Conception finale (hors dépôt) : § 0 (principes 1, 3, 5, 7), § 1.2, § 1.3, § 1.5, § 3.1 (déductibilité), § 9.1
  (TVA-1.4 et son ⚠️), § 9.2 (TVA-1), § 11 (risques 5 et 11), § 12 (ligne 1.4).
- Fiches `81-1a-codes-tva-serveur.md` (C-1-9, C-1-25, C-1a-rp1-1, C-1a-rp1-3), `81-3-reglages-tva-par-annee.md`
  (AC-1, AC-9), `81-2a-taux-a-la-date-serveur.md` (AC-1).
- `CLAUDE.md` : *Migration breaking policy* (P1-P8), *Règle de splitting préventif*, *Review Iteration Rule*,
  *Inventorier les sites non résolus*.

## Notes de version

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents) : migration non
  breaking.
- **Lignes d'écriture codées (API)** : une ligne peut porter un code TVA, son rôle (base ou TVA), le groupe qui lie
  la TVA à sa base et une base déclarée (`vat`). Kesh refuse les codages impossibles selon le réglage TVA de l'année
  (société non assujettie, méthode, ligne de TVA hors compte de TVA…) et avertit quand la TVA s'écarte de base × taux.
  Les écritures existantes, sans code, ne changent pas ; une contre-passation recopie les codes de l'écriture
  d'origine. La saisie à l'écran vient avec la story suivante.
- **Comptes** : un code TVA par défaut (`defaultVatCodeId`) se propose à la saisie ; un compte de TVA n'en porte pas.
  Deux rôles de compte neufs, *TVA due sur créances ouvertes* et *impôt préalable sur dettes ouvertes*, préparent le
  mode « contre-prestations reçues ».
- **Export global** : `accounts.csv` gagne `default_vat_code_id`, `journal_entry_lines.csv` `vat_code_id`, `vat_role`,
  `vat_group`, `vat_base_amount` (en fin de ligne).
- **Sauvegarde antérieure** : se réimporte ; ses lignes restent sans code.

## Questions produit

Reportées au registre `epic-81-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-4-1** — Part non déductible : ligne ordinaire, sans code, sur le compte de la charge (proposition), ou ligne
  codée (même code, rôle `base`) ? La seconde garde la trace du code mais fausserait la somme des bases du groupe.
- **Q-4-2** — « Compte de TVA » : par le rôle du compte seul (proposition), ou aussi par les désignations des
  paramètres de facturation ?
- **Q-4-3** — Rôles différés non singletons dès maintenant (proposition) ; en faire des singletons plus tard serait un
  `MODIFY COLUMN` de `singleton_role`, breaking à la lettre de P3. D'accord ?
- **Q-4-4** — Le serveur ne recopie pas d'office le défaut du compte sur une ligne reçue sans code (proposition :
  contrat inchangé pour les intégrations ; la concordance de TVA-3 signalera les lignes de TVA sans code).
- **Q-4-5** — Codes refusés hors assujettissement : `sale` imposables, `purchase`, `acquisition`, `correction`
  (proposition) ; `outside` et les ventes sans catégorie (220, 230…) restent admis.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-04 — Fiche créée (agent de fiche, mode non interactif). Choix C-4-1 à C-4-18, questions Q-4-1 à Q-4-5.
  Signal de splitting levé (sept modules), découpe proposée non appliquée.
- 2026-12-04 — **Découpage (2026-12-04)** : fiche passée en statut `split` ; découpée en `81-4a-ligne-codee-schema.md`
  (AC-1 à AC-7, plus la part A de l'AC-13) et `81-4b-ligne-codee-controles.md` (AC-8 à AC-12, plus la part B de l'AC-13).
  Choix C-4-19, question Q-4-6.
