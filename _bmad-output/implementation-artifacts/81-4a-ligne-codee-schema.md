# Story tva1-4a : Ligne d'écriture codée, schéma et transport

Status: done

<!-- Fille de tva1-4 (découpée le 2026-12-04, règle de splitting préventif : sept modules). Partie A de la fiche mère
     `81-4-ligne-codee-serveur.md` (statut `split`). Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`).
**Branche** : `story/tva1-4a-ligne-codee-schema`, partie de `epic/tva-1-codes` (tva1-1a fusionnée). **Issue** : refs #396
(aucune fermeture : #396 se ferme en TVA-5.5 ; commits et PR en `refs #396`). **Migration** : oui, DDL seul, non breaking.
**Dépend de** : tva1-1a (codes, `EMPLOIS`). **Ne dépend pas** de tva1-3 (réglages, qui ne concerne que tva1-4b) :
l'horodatage choisi (`20261204000001`) est postérieur à celui de tva1-3 (`20261203000003`) quel que soit l'ordre des
fusions ; le développement peut commencer avant sa fusion, et les **compteurs** qu'elle touche aussi (total de
migrations, colonnes décimales, squash, fenêtre de `migrations_upgrade_path.rs`) se **recomptent** à la source par le
second arrivé, après la fusion de l'autre dans la branche de l'epic (`CLAUDE.md` § *Fusions et fichiers communs*).
*(Validation P1 : la fiche exigeait d'attendre la fusion de tva1-3, sans autre motif que ces compteurs.)* **Bloque** :
tva1-4b (contrôles et proposition) et tva1-5 (le formulaire d'écriture, la liste des rôles de compte à l'écran).
⛔ **tva1-4a ne se publie pas sans tva1-4b** (un epic = une release) : entre les deux fusions, la branche de l'epic
transporte des codes **non contrôlés** (limite écrite à l'AC-5).

**Modules touchés (règle de splitting, choix C-0-2 : crates Rust et paquets npm seuls) : sept** — `kesh-core` (les deux
rôles de compte, `VatLineRole` et `LineVat`, le champ `vat` du brouillon `JournalEntryLineDraft`), `kesh-db` (migration, entités, dépôt, sauvegarde), `kesh-api` (routes,
erreurs, export), `kesh-i18n` (messages serveur), et, **par le seul déploiement mécanique** du champ neuf
`vat: None` de `NewJournalEntryLine`, `kesh-reconciliation` (4 sites), `kesh-seed` (2 sites) et `kesh-report` (17 sites
de test). Le frontend n'est pas touché (tva1-5).

## Dérogation à la règle de splitting

La story dépasse la borne de cinq modules (sept). Dérogation écrite, justifiée par la nature de l'excédent :

- **Trois des sept modules** (`kesh-reconciliation`, `kesh-seed`, `kesh-report`) ne reçoivent **aucune règle** :
  seulement l'ajout de `vat: None` aux constructions de `NewJournalEntryLine` (4, 2 et 17 sites ; le compilateur fait
  l'inventaire, et le Dev Agent Record le recompte). C'est le « rollout strictement mécanique » que la règle de
  splitting préventif (§ *Comment splitter*) traite par revue fichier par fichier et non par passes adversariales
  globales. Précédent de même forme : le champ `foreign` (Story 37-3a).
- Les quatre autres modules portent un seul sujet cohérent (une colonne de lignes et son transport) ; les règles
  (proposition, contrôles, scission, avertissements) sont **hors de cette story**, dans tva1-4b (quatre modules).
- **Risque accepté** : une passe de revue peut ne pas relire les 23 sites mécaniques un à un. Parade : le compilateur
  refuse tout site oublié (pas de `Default`), et le Dev Agent Record recompte `grep -rn 'NewJournalEntryLine {' crates/`
  aux deux bornes.
- **Limiter les sites touchés (choix du développement, non imposé), dans les tests seulement** : le patron
  `..chf_line(..)` (déjà employé, ses sites ne cassent pas) ou un assistant de test réduirait les sites à modifier dans
  les `tests/` et `mod tests`. **En production, chaque site écrit `vat: None` en toutes lettres** : aucun constructeur
  du genre `NewJournalEntryLine::sans_tva(…)` hors des tests — c'est le principe du type (« chaque site de construction
  dit ce qu'il pose ») que garde déjà `crates/kesh-db/tests/chf_line_lexical.rs` pour `chf_line`.

## Story

En tant qu'**intégrateur qui passe ses écritures par l'API** (et, par la story suivante, utilisateur qui tient les livres
d'une société assujettie à la TVA),
je veux **qu'une ligne d'écriture puisse porter un code TVA, son rôle (base ou TVA), le groupe qui lie la TVA à sa base
et, au besoin, la base déclarée**, et que chaque compte puisse proposer un code par défaut,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1) et que les
écritures déjà passées — sans code — restent exactement ce qu'elles sont.

## Contexte

Conception finale de la TVA opposable (hors dépôt, cité « conception ») :

- **§ 1.2** — `accounts.default_vat_code_id` (nullable) **propose**, ne s'impose pas ; un compte de TVA (rôles
  `VatPayable`, `VatRecoverable` et leurs variantes différées) n'a **jamais** de défaut.
- **§ 1.3** — `journal_entry_lines` : `vat_code_id`, `vat_role` (`base`, `tax`, `base_deferred`, `tax_deferred`, ou
  NULL), `vat_group` (petit entier propre à l'écriture, lie une ligne de TVA à **sa** base), `vat_base_amount` (base
  déclarée d'une ligne de TVA sans base dans l'écriture). **Gel par écriture** : le `PUT` remplace toutes les lignes
  (`journal_entries.rs:2224`) ; rien n'est encore gelé, mais les attributs de TVA doivent **traverser** le `PUT`.
  Les contrôles et la proposition sont l'objet de tva1-4b.
- **§ 1.5** — rôles de compte `VatPayableDeferred` et `VatRecoverableDeferred` **déclarés dès TVA-1** ; leur emploi
  (mode reçu) vient en TVA-7.
- **§ 9.1, ligne TVA-1.4**, et son ⚠️ : la liste des rôles de compte s'élargit ; vérifier si c'est une contrainte
  `CHECK` ou une énumération stricte, et P3. **§ 9.2, ligne TVA-1** : champs facultatifs de TVA sur les lignes
  d'écriture, `defaultVatCodeId` sur les comptes. **§ 11, risque 5** : énumérer tous les chemins d'écriture sur
  `journal_entry_lines`. **§ 12, ligne 1.4**.

Principe d'ensemble : **une écriture sans attribut de TVA se comporte exactement comme avant** — mêmes refus, même JSON,
même audit à l'octet, aucune lecture neuve en base. Aucune donnée n'est migrée ; aucun chemin automatique (factures,
règlements, prestataires…) ne code encore ses lignes (TVA-5, TVA-7). **Cette story ne contrôle rien de la TVA** : elle
transporte et stocke ; les refus et avertissements de TVA sont ceux de tva1-4b.

## Découpage (2026-12-04) — correspondance avec la fiche mère

Les AC AC-1 à AC-7 de la fiche mère `81-4-ligne-codee-serveur.md` gardent leur numéro ; l'AC-13 de la mère (part qui
concerne cette story) devient l'AC-8. Les AC-8 à AC-12 de la mère sont dans tva1-4b.

| Cette fiche | Fiche mère |
|---|---|
| AC-1 à AC-7 | AC-1 à AC-7 (identiques) |
| AC-8 | AC-13 (part A : API des comptes et des lignes, colonnes des CSV, messages i18n de forme) |

## Acceptance Criteria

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
opérations de P3). Précédents de même forme, sans marqueur ni bump : `20261001000004_invoice_settlements_write_off.sql:26`
(« `DROP CONSTRAINT` n'est pas une opération listée en P3 ») et `20261120000001_paypal_import.sql:84`. La forme exacte
de la suppression-recréation (deux instructions `ALTER TABLE` ou une seule) se vérifie sur le serveur de dev au rejeu
de la migration (MariaDB) et au squash ; ⚠️ dans un même `ALTER TABLE`, la repose ne prend **pas** `IF NOT EXISTS`
(`DROP CONSTRAINT IF EXISTS x, ADD CONSTRAINT IF NOT EXISTS x` retire la contrainte sans la reposer, constaté à la Story
38-11b, `docs/migrations-idempotence-audit.md`, ligne de `20261120000001`).

Test SQL direct (`#[sqlx::test]` sur le squash) : pour chaque contrainte neuve, une ligne qui la viole est refusée
(rôle `Tax` — `BINARY` —, rôle inconnu, code sans rôle, rôle sans groupe, groupe 0 et 1000, `vat_base_amount` sur une
ligne `base`, `vat_base_amount` à 0, `vat_code_id` inexistant — clé étrangère) ; une ligne sans attribut passe ; un compte de
rôle `VatPayableDeferred` s'insère ; un rôle `VatSomething` est refusé.

**AC-2 — Rôles de compte, deux copies.** `VatPayableDeferred` et `VatRecoverableDeferred` s'ajoutent à
`AccountRole` dans `crates/kesh-db/src/entities/account.rs:90-168` **et** `crates/kesh-core/src/chart_of_accounts/mod.rs:51-161`
(`ALL` de 10 → 12, `as_str`, `FromStr` — présent dans les deux copies —, `is_singleton` → `false` pour les deux ;
`accepts_account_type`, qui n'existe que dans la copie de `kesh-core` (`chart_of_accounts/mod.rs:161`), **ne change
pas** : son bras `_` accepte déjà `Asset` et `Liability` pour tout rôle autre que `DefaultRevenue` (contrainte
volontairement lâche, décision D1 de la 14-3a : le côté du bilan n'est jamais imposé, l'impôt préalable est un actif et
la TVA due un passif) ; les deux rôles différés en héritent, et `check_role_account_type`
(`repositories/accounts.rs:104-131`) les retrouve dans `ALL` par `as_str`, d'où la nécessité des douze valeurs dans les
**deux** copies (sinon `DbError::Invariant`). Le test `role_accepts_only_the_right_side_of_the_chart`
(`chart_of_accounts/mod.rs:857`) gagne deux lignes : chaque rôle différé accepte `Asset` et `Liability`, refuse
`Revenue` et `Expense` (C-4a-p2-1). *(Validation P2 : la fiche prescrivait un côté fixe par rôle différé, contraire à D1.)*
Le test
`singleton_list_matches_sql_generation_expression` (`crates/kesh-db/src/repositories/accounts.rs:6634-6735`, dont la
comparaison au `CHECK_CLAUSE` de `chk_accounts_role`, `:6700-6733`) reste vert sur douze rôles ; les commentaires
« 10 rôles » / « 9 autres » (`account.rs:115-116`, `chart_of_accounts/mod.rs:79-80`, `:147`, `:863`, et
`repositories/accounts.rs:6701` « la liste FERMÉE des 10 rôles du CHECK : un 11ᵉ rôle… ») sont recomptés (grep
`\b(9|10|11)\b|11ᵉ` sur ces trois fichiers — `\b11\b` seul ne voit pas « 11ᵉ » —, chaque occurrence triée). `crates/kesh-report/src/balance_sheet.rs:152-160` (match à
`_ => None`) : la partition se fait par le **type** du compte, et `equity_role_rank` ne reconnaît que les quatre rôles
de fonds propres ; les deux rôles différés tombent dans `_ => None`, donc restent au passif réel (ou à l'actif), comme
`VatPayable` ; la liste des rôles non equity du test existant (`balance_sheet.rs:503-510`) gagne les deux rôles
différés, plutôt qu'un test neuf (validation P3). Les
plans comptables (`assets/charts/*.json`) ne changent pas (rôles non singletons : la garde de
`chart_of_accounts/mod.rs:787` ne les exige pas). L'écran des comptes (`ACCOUNT_ROLES`, `ROLE_FALLBACK`, clés
`account-role-*`) est laissé à **tva1-5** (C-4-7), avec le test miroir
`frontend/src/lib/features/accounts/accounts.test.ts:61` (« Miroir de `AccountRole::ALL` », liste écrite en dur, qui
reste à dix rôles et vert jusque-là : il ne lit pas le serveur).

**AC-3 — Entités et transport dans le dépôt.**
- `kesh-core` déclare, dans un module neuf `crates/kesh-core/src/accounting/vat_lines.rs` (que tva1-4b complète de ses
  fonctions pures), l'énumération `VatLineRole` (quatre variantes, `as_str` / `FromStr`, patron
  `kesh-db/src/entities/line_type.rs:19-80` pour `as_str` / `FromStr` **seulement** : ses `impl` sqlx `Type` /
  `Encode` / `Decode` n'ont pas cours dans `kesh-core`, sans I/O, et `kesh-db` ne peut pas les poser sur un type
  étranger — la colonne `vat_role` se lit en `Option<String>` et se lie par `as_str()`) et la donnée `LineVat { code_id: i64, role: VatLineRole, group: i16,
  base_amount: Option<Decimal> }` (données pures, sans I/O) ; `LineVat` dérive `Debug, Clone, PartialEq, Eq, Serialize,
  Deserialize` et `VatLineRole` en plus `Copy` — `JournalEntryLineDraft`, qui portera le champ, dérive `Eq`, `Serialize`
  et `Deserialize` (`balance.rs:87`), comme `ForeignAmount` (`fx.rs:86`) ; `accounting/mod.rs` déclare
  `pub mod vat_lines;` (à côté de `vat_codes`, `:24`) et ré-exporte les deux types (C-4a-p2-5). `kesh-db` les **réutilise** sans copie — il dépend déjà de
  `kesh-core` (`crates/kesh-db/Cargo.toml:8`), patron `VatMethod` de tva1-1a (`entities/vat_code.rs:14`) — et les
  ré-exporte depuis `entities`. *(Validation P1 : la fiche déclarait `VatLineRole` dans les deux crates à la fois, sous
  une condition de graphe déjà remplie.)*
- **Transport de la requête au dépôt, par le brouillon de `kesh-core`.** La saisie ne construit pas
  `NewJournalEntryLine` directement : `parse_entry_body` (`routes/journal_entries.rs:667`) bâtit un
  `JournalEntryLineDraft` (`crates/kesh-core/src/accounting/balance.rs:88`), que `accounting::validate` rend par
  `BalancedEntry::into_draft` (`:150`), puis `draft_to_new_entry` (`routes/journal_entries.rs:720`) le convertit.
  `JournalEntryLineDraft` gagne donc `vat: Option<LineVat>`, **opaque** pour `validate` (il le laisse passer tel quel,
  comme `project_id`, `balance.rs:97-102`), et `draft_to_new_entry` le recopie. Sites de construction de
  `JournalEntryLineDraft` en production, qui reçoivent `vat` : `routes/journal_entries.rs:700` (la valeur analysée),
  `routes/opening_balances.rs:418`, `repositories/opening_complement.rs:682` et `:699` (`vat: None`),
  `repositories/journal_entry_conversions.rs:288` (recopie de `l.vat`, `None` en pratique, AC-6) ; plus les assistants de
  test de `balance.rs:254`, `:268`.
- `NewJournalEntryLine` (`entities/journal_entry.rs:251`) gagne **un** champ `vat: Option<LineVat>` (C-4-2), sans
  `Default` (le principe du type : « chaque site de construction dit ce qu'il pose ») ; **tous** les sites de
  construction reçoivent `vat: None`, sauf la contre-passation (AC-6) et la saisie (AC-5). Recensés à la fiche : 42
  en production, hors `mod tests` (dont `invoice_settlements.rs` 7, `grouped_settlements.rs` 5, `supplier_invoices.rs` 5, `invoices.rs`
  4, `credit_notes.rs` 4, `fx_revaluation.rs` 2, `journal_entry_conversions.rs` 2, `opening_complement.rs` 1,
  `journal_entries.rs:3800` 1, `routes/journal_entries.rs` 1, `opening_balances.rs` 1, `provider_accept.rs` 1,
  `wise.rs` 1, `kesh-reconciliation` `manual.rs` 2 et `split.rs` 2, `kesh-seed/src/pieges.rs` 2,
  `test_fixtures::chf_line` 1), environ 58 dans les `mod tests` et environ 158 dans les dossiers `tests/` (les sites en
  `..chf_line(..)` ne cassent pas). Le compilateur fait l'inventaire ; le Dev Agent Record **recompte** les sites
  touchés par `grep -rn 'NewJournalEntryLine {' crates/` aux deux bornes, **moins** les signatures que ce motif attrape
  aussi (`-> NewJournalEntryLine {`, ex. `routes/wise.rs:848`, `test_fixtures.rs:93` ; 280 occurrences brutes à
  `3b78ce8e4`, dont 175 dans les dossiers `tests/`).
- `JournalEntryLine` (`:152`) gagne les quatre colonnes (`vat_code_id: Option<i64>`, `vat_role: Option<String>`,
  `vat_group: Option<i16>` — `SMALLINT` signé —, `vat_base_amount: Option<Decimal>`) (et une méthode `vat() -> Option<LineVat>`, patron
  `foreign()`, qui lit le rôle par `FromStr` ; `is_no_op_change` compare les **colonnes**, non `vat()`, pour qu'un rôle
  illisible ne se confonde pas avec « sans TVA ») ; les littéraux `JournalEntryLine { … }` reçoivent les quatre champs :
  `exports/csv_tables.rs:2072`, `routes/journal_entries.rs:1324`, `:1350` et `:1385` (tests unitaires) et ceux des dossiers
  `tests/` (le compilateur les donne ; recomptés au Dev Agent Record) ; aucun chemin ne sérialise `JournalEntryLine` tel
  quel (les réponses passent par `JournalEntryLineResponse`, le MCP par `ecriture`, l'audit par `line_snapshot_json`,
  vérifié à la validation P2) ; `LINE_COLUMNS` (`repositories/journal_entries.rs:108-110`) et la copie de
  `list_all_lines_by_company` (`:2599-2611`) les lisent.
- `insert_lines` (`:162`, les deux `INSERT` `:174` et `:196`) écrit les quatre colonnes (NULL liés pour une ligne sans
  `vat`, dans **les deux** `INSERT`, l'ordre des colonnes de la ligne en devise gardé ; le doc-comment `:155-161`, qui
  dit qu'une ligne CHF ne nomme pas les colonnes de devise pour rester valide sur un schéma de test antérieur, est
  amendé : les montages antérieurs reçoivent les colonnes neuves, AC-7 P6) ; ce reste le **seul** site d'`INSERT` de
  production (C-4a-p2-6).
- `is_no_op_change` (`:1846`) compare aussi les attributs de TVA : un `PUT` qui ne change qu'un code n'est **pas** un
  no-op.
- `line_snapshot_json` (`:1532`) ajoute `"vat": { "codeId", "role", "group", "baseAmount"? }` **seulement si** la ligne
  en porte (patron `foreign`) : l'audit d'une écriture sans TVA reste identique à l'octet (test d'égalité sur une
  écriture CHF existante).
- Garde `crates/kesh-db/tests/journal_entries_modification.rs:113-135` (`COLONNES_DES_LIGNES`, liste close comparée au
  schéma `:196-210`) : les quatre colonnes y entrent ; test neuf : un `PUT` qui reprend une ligne codée la rend
  codée à l'identique (les attributs **traversent** le `PUT`, `:2224` puis `:2242`).
- **Un `PUT` dont une ligne n'a pas `vat` écrit cette ligne sans code** (C-4a-p3-2) : le `PUT` remplace toutes les
  lignes (`:2224`) et elles n'ont pas d'identifiant, si bien que le serveur ne peut pas reprendre le code d'une ligne
  « inchangée ». C'est la sémantique de remplacement déjà écrite pour `projectId` (`docs/api-external.md` § 8 bis,
  `:1660`) : un client qui ne connaît pas `vat` **retire les codes** en modifiant une écriture codée. Écrit à
  `docs/api-external.md` (AC-8) avec la consigne « relire l'écriture et renvoyer `vat` » ; test : une écriture codée,
  modifiée par un `PUT` dont les lignes omettent `vat`, ressort sans code, audit `before` / `after` montrant le retrait.
  Conséquence pour **tva1-5** (registre C-4a-p3-2) : le formulaire de modification relit et renvoie `vat` de chaque
  ligne ; jusqu'à sa fusion, modifier à l'écran une écriture codée par l'API en retire les codes (branche de l'epic
  seulement, non publiée).

**AC-4 — Comptes : `defaultVatCodeId`.**
- `accounts` : `Account`, `NewAccount`, `AccountUpdate` (`entities/account.rs:222`, `:447`, `:512`) et `columns!()`
  (`repositories/accounts.rs:42-47`, d'où `COLUMNS` `:51`, `FIND_BY_ID_SQL` `:59` et `FIND_BY_ID_FOR_UPDATE_SQL` `:63`)
  portent `default_vat_code_id` ; `Account` et `NewAccount` en `Option<i64>`, **`AccountUpdate` par un type à trois
  états `DefaultVatCodeChange` (`Unchanged`, `Clear`, `Set(i64)`)**, patron `MirrorChange` / `CurrencyChange` /
  `ParentChange` : `AccountUpdate` est full-replace (`entities/account.rs:503-508`), et un `Option<i64>` ne distinguerait
  pas « absent = inchangé » de « `null` = retiré » ; la route le construit depuis `Option<Option<i64>>`
  (`None` → `Unchanged`, `Some(None)` → `Clear`, `Some(Some(id))` → `Set(id)`), `Unchanged` à tous les autres sites de
  construction d'`AccountUpdate` (C-4a-p2-2) ; l'`INSERT` de création (`:338`) et l'`UPDATE` de modification (`:1479`) l'écrivent ;
  l'insertion du plan livré (`bulk_create_from_chart`, `:2589`) et les tests le laissent `NULL` (colonne nullable, non
  citée) ; `bulk_create` (`:2431`, `INSERT` `:2447`), qui reçoit des `NewAccount`, **lie** le champ comme la devise —
  son commentaire (Story 37-1) le veut : « un `INSERT` qui les ignorerait les perdrait en silence » — même sans
  appelant de production aujourd'hui (validation P3) ; il **ne juge pas** les refus ci-dessous (ni société ni état
  du code) : son doc-comment le dit, et tout appelant futur les juge avant lui (validation P7). Sites
  de construction de `NewAccount` et `AccountUpdate` : `None` ou valeur reprise, recomptés au Dev Agent Record.
- API (`routes/accounts.rs`) : `CreateAccountRequest` (`:40`) accepte `defaultVatCodeId` facultatif ;
  `UpdateAccountRequest` (`:224`) l'accepte en `Option<Option<i64>>` (désérialiseur `present_or_null`, `:207`, celui de
  `role`) : **absent = inchangé** (pas d'exigence neuve pour les clients existants, à la différence de `role`, `:577`),
  `null` = retiré, entier = posé ; `AccountResponse` (`:385`) le rend **seulement s'il est posé**
  (`skip_serializing_if = "Option::is_none"`, patron `currency` et `mirror_account_id`, `:403-404` et `:420-421`, C-37-9) : le JSON
  d'un compte sans défaut ne change pas (C-4a-v1-4). *(Validation P1 : la fiche le rendait toujours, `null` compris,
  contre la convention des champs neufs du compte.)*
- Refus, tous limités au champ neuf ou à sa combinaison avec un rôle de TVA, **jugés dans la transaction du dépôt**
  (la ligne `accounts` est déjà prise `FOR UPDATE` par `update`, `:1353`), après les refus existants de la création
  et de la modification et avant l'écriture — code lu par la fonction existante, **non verrouillante**,
  `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`), aucune lecture verrouillante neuve (C-0-4 ;
  la transaction d'un compte tient déjà `companies`, `accounts.rs:233`, `:1348`, que le `PUT` et le `DELETE` d'un code
  prennent `FOR UPDATE`, `routes/vat_codes.rs:518`, `:577` : les deux gestes s'excluent déjà), seulement quand le corps
  pose un code (`Set`, ou création avec un code), rôle effectif = celui du corps (il est exigé au `PUT` comme à la
  création) — et non en pré-vol par le pool : code inconnu ou d'une autre société →
  `400 VALIDATION_ERROR` nommant `defaultVatCodeId`, message `error-vat-code-reference-unknown` (argument `field`) ;
  code inactif → `400 VALIDATION_ERROR` nommant `defaultVatCodeId`, message `error-vat-code-reference-inactive`
  (argument `field`), **sauf** si ce code est déjà le défaut du compte (patron C-1a-rp1-3) ; défaut sur un compte de
  rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred` ou `VatRecoverableDeferred` (conception § 1.2), y
  compris quand c'est le rôle qui change sur un compte qui porte un défaut → `400 VAT_DEFAULT_ON_VAT_ACCOUNT`
  (message i18n `error-vat-default-on-vat-account`, sans argument ; `details.accountId` **à la modification
  seulement** — à la création, le refus précède l'`INSERT` et le compte n'a pas encore d'identifiant : `details`
  absent, C-4a-p7-1). Les trois refus se jugent dans cet ordre : code inconnu ou d'une autre société, code inactif,
  compte de TVA (un rôle de TVA avec un code inconnu rend donc le premier). Ces refus étant jugés dans le dépôt, qui
  rend des `DbError`, ils sont portés par **deux variantes neuves de `DbError`** (`kesh-db/src/errors.rs`) :
  `VatCodeReferenceRefused { field, reason }` (`reason` : inconnu ou d'une autre société, inactif ; le **même**
  constructeur de réponse sert la traduction des 1452 de l'AC-7, avec `reason` inconnu) et
  `VatDefaultOnVatAccount { account_id: Option<i64> }`, traduites par la traduction globale de `kesh-api/src/errors.rs`
  (C-4a-p6-2, C-4a-p7-1) et nommées au `match` exhaustif de `DbError::error_code` (`kesh-db/src/errors.rs:3015`, patron
  `FxAccountInvalid` `:3023`) ; un test unitaire de `errors.rs` par code (statut, code d'erreur, `details.accountId`
  posé avec `Some`, `details` absent avec `None`, message non vide en quatre locales), et un test de route par
  chemin (création : sans `details` ; modification : `details.accountId` du compte). Un code supprimé entre la lecture et l'écriture ne peut pas se produire pour un
  compte — la transaction du compte tient `companies` en partage et le `DELETE` d'un code le demande `FOR UPDATE` —,
  et la traduction de la 1452 de `fk_accounts_default_vat_code` (AC-7) n'est qu'un filet, éprouvé au dépôt et à la
  traduction, non par la route. L'archivage et la réactivation ne touchent pas le défaut. Changer le défaut ne touche **aucune** ligne (test : une ligne codée d'après
  l'ancien défaut garde son code).
- Audit : `account_snapshot_json` (`repositories/accounts.rs:74`) gagne `"defaultVatCodeId"`, **`null` compris**
  (forme existante : chaque champ du compte y figure toujours, patron `mirrorAccountId`, Story 47-1, sans quoi le diff
  `before` / `after` d'un changement de défaut serait vide). L'instantané est partagé : `account.created` (`:397`),
  `account.updated` / `account.retyped` (`:1535-1536`), l'archivage (`:2139`) et la réactivation (`:2411`) gagnent
  tous la clé ; les tests qui comparent ces détails à l'identique se mettent à jour (recensés au Dev Agent Record).

**AC-5 — API des écritures : champs facultatifs.**
- `CreateJournalEntryLineRequest` (`routes/journal_entries.rs:71`, partagé par `POST` et `PUT`, `:163`) gagne
  `vat: Option<VatLineRequest>` (`#[serde(default)]`), `VatLineRequest { codeId, role, group, baseAmount? }` ;
  `role` et `baseAmount` reçus en **chaîne** (patron `ForeignLineRequest`, `:98-103` : un mauvais type rend `400` et
  non le `422` d'Axum), `codeId` et `group` en entiers **`i64`** : toute valeur entière JSON se désérialise, et
  `group` hors 1-999 (0, 1000, 40000, −1) rend le `400` de forme ci-dessous, et non un `422` de dépassement d'`i16` ;
  la conversion en `i16` se fait après le contrôle. Un `codeId` ou un `group` qui n'est **pas** un entier JSON (chaîne,
  décimal) rend le `422` d'Axum sur le `POST` et le `PUT`, comme `accountId` aujourd'hui (ils lisent le corps par
  `Json`, `routes/journal_entries.rs:915`, `:1183`) ; **la conversion, elle, le lit par l'extracteur `ConversionBody`
  (`:1002`, `:1093`, macro de `extractors.rs:20-60`), qui rend `400 VALIDATION_ERROR`** (« corps JSON malformé… ») pour
  tout `JsonDataError` — y compris un `vat.codeId` ou un `vat.group` non entier, et un `vat` de mauvaise forme —, sans
  `details.entry` ni `details.line` — comportement écrit à `docs/api-external.md` et testé (C-4a-v1-3, C-4a-p2-3).
  *(Validation P2 : la fiche annonçait le `422` pour toute route.)*
  *(Validation P1 : la fiche promettait un `400` pour tout `group` hors bornes, ce qu'un `i16` ne tient pas.)*
  **Champ absent** (C-4a-p3-3) : les quatre champs de `VatLineRequest` sont des `Option` avec `#[serde(default)]`
  (patron `ForeignLineRequest`), si bien qu'un `codeId`, un `role` ou un `group` **absent** (ou `null`) rend le `400`
  de forme ci-dessous nommant le champ (`lines[i].vat.codeId`…), et non le `422` « missing field » d'Axum ; `vat`
  absent ou `null` = ligne sans TVA.
- `JournalEntryLineResponse` (`:173`) gagne `vat` **omis** quand la ligne n'en porte pas (patron `foreign`), si bien
  que le JSON d'une écriture sans TVA ne change pas ; `impl From<JournalEntryLine>` (`:299-322`) le remplit :
  `{ codeId, role, group, baseAmount? }`, `baseAmount` en chaîne à la forme de `debit` (`to_string()` du `DECIMAL`),
  omis sans base.
- Contrôles de **forme** (sans base, avant toute lecture, dans `parse_entry_body`, `:667`, pour chaque ligne **après**
  `parse_line_amounts`, dans l'ordre des lignes, un seul refus) : `role` hors des quatre
  valeurs, `group` hors 1-999, `baseAmount` non décimal, nul, négatif, de plus de quatre décimales ou hors de
  `DECIMAL(19,4)` (plus de quinze chiffres entiers : sans ce contrôle, MariaDB refuserait l'`INSERT` en 1264),
  `baseAmount` sur un rôle autre que `tax` → `400 VALIDATION_ERROR` avec `details.line` (variante `ValidationAtLine`,
  `errors.rs:662`, construite directement par la route avec un message en français littéral comme les refus de
  `parse_line_amounts` — son seul constructeur actuel est `conversion_error`, `:1030` —, rang 1-based ; le doc-comment
  du champ `message` de la variante, « Message traduit » (`errors.rs:663`), est amendé : « traduit, ou littéral en
  français pour un refus de forme de la route, comme `AppError::Validation` »), message nommant
  le champ (`lines[i].vat.role`…), champ absent compris. Rôles différés : `base_deferred` et `tax_deferred` sont
  **refusés par l'API** jusqu'à TVA-7 → `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED` (C-4-8), variante dédiée
  `AppError::VatRoleDeferredNotSupported { line }` (rang 1-based), réponse `details: { line }`, message
  `error-vat-role-deferred-not-supported` sans argument ; contrôlé dans `parse_entry_body` **juste après** celui de
  « `role` hors des quatre valeurs » et avant celui de `group` (un rôle inconnu reste le `VALIDATION_ERROR` de
  forme) ; test par rôle différé, `POST` et `PUT` (C-4a-p6-3).
- Le contrôle des doublons du `POST` (`JOURNAL_ENTRY_PROBABLE_DUPLICATE`) **ignore** les attributs de TVA (C-4-9) :
  deux écritures identiques qui ne diffèrent que par le code restent des doublons probables. Test.
- Une ligne en devise peut être codée ; `vat_base_amount` est en CHF.
- **Conversion entre devises** (`POST /journal-entries/conversions`, `create_conversion`, `routes/journal_entries.rs:1090`) :
  elle lit ses deux écritures au format de `POST /journal-entries` et passe par le même `parse_entry_body` (`:1111`) et
  `draft_to_new_entry` (`:1118`) — l'objet `vat` y deviendrait donc recevable sans que rien ne l'ait voulu. **Refus** :
  une ligne d'une écriture de conversion qui porte `vat` → `400 VALIDATION_ERROR` (`ValidationAtLine`, message nommant
  `lines[i].vat`), `details.entry` posé par le mécanisme commun de la conversion (`conversion_refusal`), avant la
  transaction (C-4a-v1-1). Le refus se lit sur les **lignes de la requête** (`e.lines`, `vat.is_some()`), dans la boucle
  de `create_conversion` et **avant** `parse_entry_body` (`:1111`) : ainsi aucun contrôle de forme de `vat` (rôle,
  groupe, base) ne précède le refus, et le message est le même quel que soit le contenu de l'objet ; il enveloppe
  l'erreur par `tag` (`AppError::ConversionEntry`), comme les autres refus de forme de la conversion (C-4a-p2-3). Test : une conversion dont une ligne porte `vat` est refusée et n'écrit rien ; la même sans
  `vat` passe, JSON de réponse inchangé. *(Validation P1 : chemin d'écriture absent de l'inventaire, où la conversion
  figurait en `vat: None`.)*
- **Limite assumée jusqu'à tva1-4b** : cette story ne lit pas le code reçu. Un `codeId` inexistant échoue à la clé
  étrangère (MariaDB 1452), que la traduction de l'AC-7 rend en `400 VALIDATION_ERROR` nommant `lines[].vat.codeId`,
  **sans** `details.line` (le message de MariaDB ne dit pas quelle ligne) ; un `codeId` d'une **autre société**
  s'enregistrerait (aucune clé étrangère ne porte la société). tva1-4b remplace les deux par `400 VAT_CODE_NOT_FOUND`
  (son rang 1, lu avant l'écriture) ; la traduction de la 1452 reste alors le filet d'un code supprimé entre cette
  lecture et l'`INSERT` (C-0-4). En conséquence : la branche de l'epic ne se publie pas sans tva1-4b (en-tête), et
  **aucun test de route de cette story ne fige** ces deux comportements (les tests de transport emploient des codes
  de la société ; la traduction se teste sur l'erreur, AC-7) (C-4a-v1-2, précisé en validation P5).

**AC-6 — Inventaire des chemins d'écriture sur `journal_entry_lines`, et leur traitement des colonnes neuves.**
Un tableau au Dev Agent Record, **ensemble clos** relu au code à T0 (règle « inventorier les sites non résolus ») ;
celui de la fiche, lu au code de la branche de l'epic :

| Chemin | Site | Colonnes neuves |
|---|---|---|
| Saisie `POST /journal-entries` | `routes/journal_entries.rs:912` → `create_with_policy` (`journal_entries.rs:384`) → `create_in_tx_inner` (`:579`) → `insert_lines` (`:864`) | portées depuis la requête ; contrôlées par tva1-4b |
| Modification `PUT /journal-entries/{id}` | `routes/journal_entries.rs:1179` → `update` (`:1997`) → `update_in_tx` (`:2020`), `DELETE` `:2224`, `insert_lines` `:2242` | portées depuis la requête ; contrôlées par tva1-4b ; traversent le remplacement |
| Conversion entre devises saisie (`POST /journal-entries/conversions`, `routes/journal_entries.rs:1090`, `parse_entry_body` `:1111`) | `create_conversion_with_policy` → `create_in_tx_with_policy` (`journal_entry_conversions.rs:615`) | **refusées** à la forme si la requête porte `vat` (AC-5, C-4a-v1-1, avant `parse_entry_body` ; un `vat` de mauvais type rend le `400` de `ConversionBody`, C-4a-p2-3) ; sinon `NULL` |
| Contre-passations (`reverse_in_tx` `:3137`, `reverse_owned_in_tx` `:3212`, `reverse_at_next_fiscal_year_start_in_tx` `:3508`, toutes par `reverse_in_tx_inner` `:3646` ; appelants : routes `:580`, `:619`, annulations `invoice_settlements_write.rs:1138`, `reconciliation_cancel.rs:973`, `supplier_invoices.rs:3223`, `:3547`, `grouped_settlements.rs:1844`, `:2033`) | lecture des lignes `:3758-3761` (le `SELECT` et le tuple `OriginLine` gagnent les quatre colonnes), reconstruction `:3800` | **recopiées** de l'origine (débit et crédit permutés, même code, rôle, groupe, base) ; **non contrôlées** (C-4-10) — une contre-passation de 2025 datée en 2026 sur une année non assujettie reste possible |
| Factures (`invoices.rs:2552`), avoirs (`credit_notes.rs:753`), règlements et soldes (`invoice_settlements_write.rs:363`, `:744`), règlements groupés et lots (`grouped_settlements.rs:1179`), factures fournisseur et paiements (`supplier_invoices.rs:2304`, `:2715`), rapprochements (`routes/reconciliation.rs:3054`, `:4076`, `:4555`, `:5444`, `:5920`), prestataires (`provider_accept.rs:1616`), Wise (`wise.rs:1159`), conversions hors saisie (`journal_entry_conversions.rs:625`, branche sans politique du cœur ; `:747`, conversion de prestataire) et ligne de différence de change (`:981`), réévaluation (`fx_revaluation.rs:940`), soldes de départ (`opening_balances.rs:504`) et leur complément (`opening_complement.rs:741`), démonstration (`kesh-seed/src/pieges.rs:527`) | `create_in_tx`, `create_in_tx_with_policy`, `create`, `create_copying_projects_in_tx` (règlements groupés, `journal_entries.rs:528`), `create_opening_entry` / `create_opening_in_tx` (soldes de départ et complément, `:1140`, `:490`) — toutes par `create_in_tx_inner` (`:579`) | `vat: None` : colonnes `NULL` ; aucun codage automatique avant TVA-5 et TVA-7 |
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
  sont nullables, donc tolérées absentes par la règle générique (`ColumnConstraint::is_required`, `backup.rs:781` — le doc-comment
  `:166` l'appelle `missing_required_columns`, nom d'aucune fonction —, appliquée par `check_schema_compat`,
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
- **Intégrité des emplois, sans verrou neuf** (C-0-4, qui remplace le dispositif de verrous des validations P1 à P4 :
  C-4a-v1-5, C-4a-p2-4, C-4a-p3-1 pour sa part « lecture verrouillante », C-4a-p4-1 à C-4a-p4-3 ; **un seul rejeu**,
  celui du `DELETE` d'un code, C-4a-p6-1). Aucune lecture verrouillante neuve, aucune fonction `*_locked` ni
  `*_for_update` dans `vat_codes` : le `PUT` et le `DELETE` d'un code gardent leurs lectures non verrouillantes
  (`find_by_id_for_company`, `:108` ; `references_of_in_tx`, `:303`), sous la sentinelle qu'ils prennent déjà
  (`routes/vat_codes.rs:518`, `:577`). L'intégrité repose sur les clés étrangères `RESTRICT` de l'AC-1 :
  - **`DELETE` d'un code employé entre le décompte et la suppression** (une ligne validée après l'instantané du
    décompte, ou en cours d'écriture : le contrôle de clé étrangère du `DELETE` est une lecture courante, qui attend la
    ligne non validée) → MariaDB 1451, traduite **dans la route** `delete_vat_code` (`routes/vat_codes.rs:568`) autour
    de `vat_codes::delete_in_tx` (`:591`) : `DbError::ForeignKeyViolation(m)` dont le message commence par
    `Cannot delete or update a parent row` → `409 VAT_CODE_IN_USE` (`details.id`, l'identifiant du chemin ; le message
    de MariaDB ne porte pas celui du parent, d'où la route plutôt que la traduction globale). Toute 1451 sur ce `DELETE`
    est un emploi : les clés vers `vat_codes` sont triées par `toute_cle_vers_vat_codes_est_triee`, et la seule qui
    n'est pas un emploi (`vat_code_equivalences.code_id`) est `ON DELETE CASCADE` (`20261203000001_vat_codes.sql:86-87`).
    Le doc-comment de `delete_in_tx` (« L'appelant a vérifié qu'il n'est pas employé », `repositories/vat_codes.rs:245`)
    est amendé en conséquence.
  - **Ligne ou compte qui vise un code supprimé entre-temps** (ou inexistant, AC-5) → MariaDB 1452, traduite dans la
    traduction **globale** de `DbError::ForeignKeyViolation` (`kesh-api/src/errors.rs:5749`, patron de #184 `:5759` :
    nom de contrainte **et** préfixe du message, `Cannot add or update a child row`, pour ne pas confondre 1451 et
    1452, qui partagent la variante — `DbError` ne garde pas le numéro, `kesh-db/src/errors.rs:3175-3176`) :
    `fk_jel_vat_code` → `400 VALIDATION_ERROR` nommant `lines[].vat.codeId` (sans `details.line`) ;
    `fk_accounts_default_vat_code` → `400 VALIDATION_ERROR` nommant `defaultVatCodeId`. Message i18n
    `error-vat-code-reference-unknown` (argument `field`, AC-8). Le générique `FOREIGN_KEY_VIOLATION` reste pour toute
    autre contrainte.
  - Tests, sans concurrence (déterministes) : (1) dépôt — `vat_codes::delete_in_tx` appelé **directement** (sans le
    décompte de la route) sur un code porté par une ligne, puis par un défaut, rend `DbError::ForeignKeyViolation` dont
    le message porte `Cannot delete or update a parent row` et le nom de la contrainte ; un `INSERT` de ligne, puis un
    `UPDATE` de compte, vers un code inexistant rend le message `Cannot add or update a child row` et le nom de la
    contrainte (ces deux tests figent la forme du message dont dépend la traduction) ; (2) traduction — tests
    unitaires de `errors.rs` (patron `db_fk_violation_journal_entry_linked_to_invoice_maps_to_409_actionable`,
    `:8539`) : les deux 1452 rendent leur `400` nommant le champ, une 1451 sur `fk_jel_vat_code` hors de la route du
    `DELETE` reste le générique ; (3) route — la fonction de traduction du `DELETE`, isolée, rend
    `VatCodeInUse { id }` pour une 1451 et rend **inchangée** (même variante `AppError::Database`, même `DbError`)
    toute autre erreur — en particulier un interblocage (1213), que le rejeu ci-dessous doit pouvoir reconnaître
    (`crate::retry::is_app_deadlock` vrai avant et après la traduction) ; (4) route — `delete_vat_code` passe par
    le rejeu : test de forme du module `routes/vat_codes.rs` (`mod tests`, lecture de son propre source par
    `include_str!`, **code de production seul** — coupé avant `#[cfg(test)]`, lignes de commentaire `//` écartées,
    patron `code_de_production` de `routes/admin.rs:1142` —, sans quoi les textes fabriqués des sondes, qui portent
    les mêmes chaînes, seraient lus comme le corps réel) qui isole le corps de `delete_vat_code` et exige, dans
    l'ordre, `retry_app_on_deadlock("vat_codes::delete"` puis `delete_in_tx` ; la fonction de contrôle est pure et se
    teste sur des textes fabriqués (sondes anti-test-muet : un corps sans le rejeu, et un corps où `delete_in_tx`
    précède le rejeu, sont refusés) — aucun test à deux connexions.
  - **`DELETE` d'un code rejoué sur interblocage** (C-4a-p6-1, décision de l'orchestrateur, qui remplace la limite (b)
    de la P5) : la tentative — `assert_onboarding_complete` restant en amont —, c'est-à-dire l'ouverture de la
    transaction, la sentinelle, les lectures, `delete_in_tx`, l'audit et le commit de `delete_vat_code`
    (`routes/vat_codes.rs:568`), est enveloppée dans `crate::retry::retry_app_on_deadlock` (`crate::retry`, `retry.rs:40` :
    l'enveloppe **`AppError`** — la tentative ouvre sa transaction dans le handler et rend `AppError` ; ce n'est
    **pas** l'enveloppe `kesh_db::retry::retry_on_deadlock` de `update_journal_entry`,
    `routes/journal_entries.rs:1195`, dont la tentative est une seule fonction de dépôt rendant `DbError` ; les deux
    reposent sur le même `retry_with`, `kesh-db/src/retry.rs:198`) ; patrons de l'enveloppe `AppError` :
    `accounts::create` (`routes/accounts.rs:534`), `journal_entries::conversion` (`routes/journal_entries.rs:1126`).
    La fermeture est `Fn` et reconstruit tout par tentative (copie de `company_id`, `id`, `version`, de
    l'identifiant d'utilisateur et de clé ; `state.pool.clone()`) ; la traduction de la 1451 se fait **dans** la
    tentative, sur le résultat de `delete_in_tx` seul. Au second passage, le décompte voit les lignes que le `PUT`
    d'écriture vient de valider et rend `409 VAT_CODE_IN_USE`. Aucune lecture verrouillante n'est ajoutée ; le
    `PUT` d'un code n'est pas rejoué (il n'entre dans aucun cycle : il ne tient que `companies` et la ligne du code).
  - **Limite écrite** (fiche, `docs/api-external.md` § des codes TVA, AC-8) : **gel des champs structurants sans
    verrou** — un `PUT` qui change le genre, le chiffre, la catégorie ou les méthodes d'un code pendant qu'une
    écriture le pose pour la première fois peut passer (son décompte, non verrouillant, ne voit pas la ligne non encore
    validée) : la ligne porte alors un code dont les champs structurants ont changé après son emploi ; fenêtre de
    l'ordre de la transaction d'écriture, sur un geste d'administration. Défaut tracé : **issue à ouvrir par
    le mainteneur** (numéro à reporter ici et à la phrase « ⚠️ Limite » de `docs/api-external.md`, qui porte « issue à ouvrir (numéro à
    reporter) » d'ici là). *(L'ancienne limite
    (b), l'interblocage `DELETE` d'un code ↔ `PUT` d'une écriture qui le garde — le contrôle de clé étrangère du
    `DELETE` attend les lignes supprimées par le `PUT`, `:2224`, qui attendent le code pour leur réinsertion, `:2242`,
    InnoDB rompt le cycle en 1213, `errors.rs:7226` le rendant en `500` — est levée par le rejeu ci-dessus : après
    épuisement des tentatives, le `500` d'un interblocage persistant reste celui de toute route rejouée.)*
- **Export CSV global** : `accounts.csv` gagne `default_vat_code_id` et `journal_entry_lines.csv` les quatre colonnes,
  **en fin d'en-tête** (`exports/csv_tables.rs:312-355` et `:411-458`) ; la garde de colonnes de `csv_tables.rs` reste
  verte ; tests à épingle mis à jour d'abord (`:2348-2359` « 16 colonnes depuis la Story 47-1 » → 17, `:2385`
  `header.last()`, `:2645-2725` lignes exactes) ; `export_global_chaque_colonne_decimal_a_l_echelle_du_schema`
  (`crates/kesh-api/tests/exports_global_e2e.rs:2555-2910`) : une ligne de montage porte `vat_base_amount` à la valeur
  posée (avec un code de la société, `vat_role = 'tax'` et un groupe : les contraintes de l'AC-1 refusent une base
  seule), et les décomptes passent de `(39, 25, 11, 3)` (`:2842`) à `(40, 26, 11, 3)` et `verifiees` (`:2910`) de 39 à
  40, doc-comment compris — **recomptés** à la source au développement, et de nouveau après la fusion de tva1-3 par le
  second arrivé (en-tête).
- **P5** : ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict `tracked-by-sqlx` : `ADD COLUMN` sans
  `IF NOT EXISTS`, une re-exécution échouerait) ; en-tête `## Table d'audit (N migrations)`, ligne `Total` (« + 1 Story
  tva1-4a ») et partition **recomptés** depuis le tableau (`ls crates/kesh-db/migrations/*.sql | wc -l` et
  `grep -c '^| \`20'`) ; la ligne d'audit nomme la story `tva1-4a`.
- **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté, chaque site déclaré ;
  `migrations_upgrade_path.rs` (couplage positionnel assumé) : `assert_eq!(total, …)` (`:143`) et la fenêtre
  `total - …` (`:247`) avancent **ensemble** d'un cran pour garder la frontière à la 35ᵉ migration, généalogies et
  textes compris (`:49`, `:68`, `:140`, `:239`, `:250`) — valeurs de départ relues à la source au développement et
  de nouveau après la fusion de tva1-3 (100 et 66 à la fiche, avant tva1-3), repérage `grep -nE '\b(<total>|<fenêtre>)\b'`. Les montages des bases antérieures qui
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
  registres de routes (`audit_route_registry.rs`, `admin_pat_denied_e2e.rs`) ne bougent pas dans cette story (aucune route neuve ; la route de proposition est celle de tva1-4b).


**AC-8 — `docs/api-external.md` et i18n (part de la story).** *(Correspond à l'AC-13 de la fiche mère, part A.)*
- `docs/api-external.md` : § « Saisir une écriture » / « Modifier une écriture » : l'objet `vat` des lignes (requête,
  réponse, omis quand absent), les refus de forme de l'AC-5 et `VAT_ROLE_DEFERRED_NOT_SUPPORTED`, la contre-passation
  qui recopie les codes ; § des comptes : `defaultVatCodeId` (absent = inchangé, `null` = retiré), ses refus —
  code inconnu ou d'une autre société, code inactif (sauf s'il est déjà le défaut du compte), dans cet ordre, en
  `400 VALIDATION_ERROR` nommant `defaultVatCodeId` —, `VAT_DEFAULT_ON_VAT_ACCOUNT` (`details.accountId` à la
  modification seulement, C-4a-p7-1), les deux rôles de compte
  neufs (liste des rôles et colonnes de `accounts.csv` de `:1468`, « seize colonnes » → dix-sept) ; colonnes de
  `journal_entry_lines.csv` ; et le paragraphe de `:1390` (« L'export global et les codes TVA »), dont la phrase
  « aucun fichier existant ne change de colonnes » devient fausse : elle nomme désormais les colonnes ajoutées à
  `accounts.csv` et à `journal_entry_lines.csv` (en fin de ligne) ; le `422` d'un `codeId` ou `group` non entier (`POST`, `PUT`) et le `400` de la conversion
  (AC-5) ; le `400` d'un champ de `vat` absent (AC-5, C-4a-p3-3) ; le refus de `vat` dans une conversion (AC-5) ;
  « *depuis la release de l'Epic 81* » (C-1a-dev-7) ; ⚠️ la garde G25 de `textes_coherents.rs` lit
  `docs/api-external.md` : l'axe analytique s'y nomme « compte analytique » (`projectId` ne s'écrit que comme nom de
  champ). § 8 bis (sémantique de remplacement du `PUT`, `:1660`) :
  un `PUT` dont une ligne omet `vat` l'écrit sans code — relire l'écriture et renvoyer `vat` (AC-3, C-4a-p3-2).
  § des codes TVA (`:1617-1627`) et ligne `VAT_CODE_IN_USE` du tableau (`:1728`) : un code est **employé** s'il est
  l'équivalent d'un autre code, s'il est posé sur une ligne d'écriture ou s'il est le défaut d'un compte (`inUse`
  compris) ; la **limite** de l'AC-7 (gel des champs structurants sans verrou ; C-0-4) ; le `409 VAT_CODE_IN_USE` d'un
  `DELETE` qui rencontre un emploi en course (1451, traduite, rejeu sur interblocage ; C-4a-p6-1) ; le `400 VALIDATION_ERROR` d'un
  code inexistant ou supprimé entre-temps (`lines[].vat.codeId`, `defaultVatCodeId`). Tableau des codes d'erreur
  (§ 10) : les deux codes de cette story ; ceux des contrôles sont ajoutés par tva1-4b.
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` :
  `error-vat-role-deferred-not-supported`, `error-vat-default-on-vat-account`, `error-vat-code-reference-unknown`
  (argument `field` : le code inconnu du défaut d'un compte et la traduction des 1452 de l'AC-7, C-0-4) et
  `error-vat-code-reference-inactive` (argument `field` : le code inactif du défaut d'un compte, AC-4), dans un
  **bloc propre** à la story
  (après celui des clés `error-vat-code-*` de tva1-1a, `fr-CH` `:4892-4893`). Gardes concernées : celles du serveur (parité des
  quatre locales et syntaxe, `crates/kesh-api/tests/textes_coherents.rs`, et les tests de `kesh-i18n`), relues à T0.
  **Non concernés** : `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (il compte les sites d'appel du
  frontend, `:1652-1674`) et `npm run lint-i18n-ownership` (clés employées par `frontend/src/lib/features`), aucun
  fichier du frontend n'étant touché.
- Manuel utilisateur : **rien dans cette story** (aucun contrôle visible avant tva1-5, qui documente la saisie) ; le
  manuel d'administration ne change pas.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [x] **T0 — Relectures** (AC-6, AC-7) : état de tva1-3 constaté (fusionnée ou non dans la branche de l'epic ; si elle
  l'est après, les compteurs se recomptent de nouveau, en-tête) ; recompter les totaux de
  migrations et de colonnes décimales ; relire l'inventaire de l'AC-6 au code (grep `journal_entry_lines` et les
  appelants de `create_in_tx*`) ; forme des détails d'audit des comptes.
- [x] **T1 — Migration et schéma** (AC-1, AC-7) : tests SQL des contraintes (rouges), migration, squash minimal,
  `migrations.sha384`, audit d'idempotence, P6 (`migrations_upgrade_path.rs`, `common/mod.rs`).
- [x] **T2 — Rôles** (AC-2) : tests de l'énumération et du `CHECK` (rouges), deux copies, bilan.
- [x] **T3 — Transport** (AC-3, AC-5, AC-6) : test du `PUT` qui garde les codes, test de contre-passation qui les
  recopie, test d'audit inchangé, tests de forme (dont `group` 40000 → `400`, `group` chaîne → `422` au `POST` et au `PUT`, `400` à la conversion),
  `baseAmount` hors `DECIMAL(19,4)` → `400`, champ de `vat` absent → `400`, rôle différé →
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` (`POST` et `PUT`), `PUT` sans `vat` qui retire le code,
  test de la conversion qui refuse `vat` ; `vat_lines.rs` (`VatLineRole`, `LineVat`), `JournalEntryLineDraft.vat`, `vat: None`
  partout, `insert_lines`, `LINE_COLUMNS`, `is_no_op_change`, `line_snapshot_json`, lecture `OriginLine` de la
  contre-passation, DTO.
- [x] **T4 — Comptes** (AC-4) : tests des refus (ordre compris, `details` à la création et à la modification), de
  l'absence = inchangé et de l'audit (`defaultVatCodeId` dans l'instantané), tests unitaires de traduction des deux
  variantes `DbError` neuves ; lecture du code par `find_by_id_for_company` (non verrouillante, C-0-4) ; entité,
  dépôt (`bulk_create` compris), variantes `VatCodeReferenceRefused` et `VatDefaultOnVatAccount`, route.
- [x] **T5 — Sauvegarde, export, emplois** (AC-7) : tests d'aller-retour, d'import antérieur, d'emploi, d'export, et
  tests de la traduction des 1451 / 1452 (AC-7, « Intégrité des emplois, sans verrou neuf ») ; puis `EMPLOIS`,
  traduction 1451 dans `delete_vat_code`, traductions 1452 dans la traduction globale, CSV. Aucune lecture
  verrouillante ; un seul rejeu, celui du `DELETE` d'un code (C-0-4, C-4a-p6-1), et son test de forme (AC-7).
- [x] **T6 — Documentation et i18n** (AC-8).
- [x] **T7 — Gates** : nextest **complète** (la story touche `kesh-db`), gate frontend (aucun fichier frontend touché :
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
- **Rôles de compte** : colonne `accounts.role` + `CHECK` `chk_accounts_role` et colonne générée `singleton_role`
  (`20260722000001_accounts_role_postable.sql:74-105`) ; énumération double (`entities/account.rs:90`,
  `chart_of_accounts/mod.rs:51`) ; désignations parallèles des comptes de TVA dans `company_invoice_settings`
  (`default_vat_payable_account_id`…, `repositories/company_invoice_settings.rs:88`, `:104`, `:2028`) — **non**
  employées par cette story.
- **Codes** : `VatCode` (`entities/vat_code.rs:22`), `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`,
  transaction), `EMPLOIS` (`:43`) et sa garde.
- **Index** : `journal_entry_lines` n'a pas de date ; `idx_jel_vat_code (vat_code_id, entry_id)` sert la clé étrangère,
  les emplois et la jointure du formulaire de TVA-3 (mesure de performance : TVA-3, risque 11).

### Pièges

- **Rien ne change pour une écriture sans TVA** : ni lecture neuve, ni champ neuf au JSON, ni octet neuf à l'audit.
  C'est ce qui rend le contrat additif (conception § 9.2) ; un test le constate sur une écriture existante.
- **Ne pas classer « compte de TVA » par numéro** (1170/1171, 2200/2201 : l'impôt anticipé n'est pas la TVA, Story
  18-1) : par le rôle seulement.
- **Ne pas élargir `singleton_role`** : ce serait un `MODIFY COLUMN` (P3).
- **Le `CHECK` doit admettre les lignes tout `NULL`** : sinon l'import d'une sauvegarde antérieure échoue.
- **`references_of_in_tx` compte** (`COUNT(*)`, `repositories/vat_codes.rs:303`) et la liste `GET /vat-codes` l'appelle
  par code : avec `journal_entry_lines` aux emplois, le coût suit le nombre de lignes du code (parcours de
  `idx_jel_vat_code`, index couvrant). Gardé tel quel — les tests de dépôt (`vat_codes_repository.rs:148`, `:168`,
  `:173`) lisent les nombres, et aucune route n'en a besoin que de la nullité ; la mesure est celle de TVA-3
  (risque 11).
- **Propagation** : après tout correctif de revue, greper le symptôme (`vat_role`, `VatLineRole`, les codes d'erreur)
  sur code, fiche, `docs/api-external.md` et les quatre catalogues.

### Choix et questions de cette fiche (registre `epic-81-choix-autonomes.md`)

Choix **C-4-1 à C-4-12** (migration et horodatage, champ `vat` unique, index, `vat_base_amount`, rôles différés non
singletons, recréation du `CHECK`, écran des comptes laissé à tva1-5, rôles différés refusés par l'API, doublons,
contre-passation, colonnes hors `ABSENCES_ADMISES_EPIC_37`, emplois) ; **C-4-19** (le découpage) ; **C-4a-v1-1 à
C-4a-v1-5** (validation P1 : `vat` refusé dans une conversion, limite des codes non lus jusqu'à tva1-4b, `codeId` et
`group` en `i64`, `defaultVatCodeId` omis quand absent, lectures verrouillantes des emplois) ; **C-4a-p2-1 à
C-4a-p2-6** (validation P2 : `accepts_account_type` inchangé, `DefaultVatCodeChange` à trois états, refus de `vat` de
la conversion avant l'analyse et `400` de `ConversionBody`, fonctions verrouillantes neuves, dérivations de
`LineVat`, forme de l'`INSERT` des lignes) ; **C-4a-p3-1 à C-4a-p3-3** (validation P3 : lecture partagée du code
— défaut d'un compte ici, code de chaque ligne en tva1-4b —, `PUT` sans `vat` qui retire le code, champs de `vat`
absents en `400`) ; **C-4a-p4-1 à C-4a-p4-3** (validation P4 : `PUT` / `DELETE` d'un code rejoués sur interblocage,
ordre `companies` → code et obligation de tva1-4b, tests de concurrence qui exercent le verrou). ⚠️ **Retirés en
validation P5 par C-0-4** (décision de l'orchestrateur) : C-4a-v1-5, C-4a-p2-4, la part « lecture verrouillante » de
C-4a-p3-1 et C-4a-p4-1 à C-4a-p4-3 — l'intégrité repose sur les clés étrangères `RESTRICT`, 1451 et 1452 traduites,
limite écrite (AC-7) ; **C-4a-p5-1** (traductions 1451 / 1452 : lieu, critère du message, tests sans concurrence) ;
**C-4a-p6-1 à C-4a-p6-3** (validation P6 : rejeu du seul `DELETE` d'un code par l'enveloppe `AppError`, refus du
défaut d'un compte rendus par des variantes `DbError` et message du code inactif, forme de
`VAT_ROLE_DEFERRED_NOT_SUPPORTED`) ; **C-4a-p7-1** (validation P7 : `details.accountId` de
`VAT_DEFAULT_ON_VAT_ACCOUNT` à la modification seulement, ordre des refus du défaut).
Question **Q-4-3**
(rôles différés non singletons) ; **Q-4-6** (dérogation : l'epic compte neuf stories).

### Project Structure Notes

Fichiers neufs : `crates/kesh-db/migrations/20261204000001_journal_lines_vat.sql`,
`crates/kesh-core/src/accounting/vat_lines.rs` (types seuls ; tva1-4b y ajoute ses fonctions, sans le recréer), un test d'API pour les champs de
forme et le transport (nom libre). Modifiés : ceux cités aux AC. Aucun fichier du frontend.

### References

- Conception finale (hors dépôt) : § 0 (principes 1, 3, 5, 7), § 1.2, § 1.3, § 1.5, § 9.1 (TVA-1.4 et son ⚠️), § 9.2
  (TVA-1), § 11 (risques 5 et 11), § 12 (ligne 1.4).
- Fiches `81-1a-codes-tva-serveur.md` (C-1-9, C-1-25, C-1a-rp1-1, C-1a-rp1-3), `81-3-reglages-tva-par-annee.md`
  (AC-1), fiche mère `81-4-ligne-codee-serveur.md` (`split`).
- `CLAUDE.md` : *Migration breaking policy* (P1-P8), *Règle de splitting préventif*, *Review Iteration Rule*,
  *Inventorier les sites non résolus*.

## Notes de version

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents) : migration non
  breaking.
- **Lignes d'écriture codées (API)** : une ligne peut porter un code TVA, son rôle (base ou TVA), le groupe qui lie la
  TVA à sa base et une base déclarée (`vat`). Les écritures existantes, sans code, ne changent pas ; une contre-passation
  recopie les codes de l'écriture d'origine. ⚠️ Comme `projectId`, une modification (`PUT`) dont une ligne omet `vat`
  l'écrit sans code : relire l'écriture et renvoyer `vat`. La saisie à l'écran vient avec la story suivante.
- **Comptes** : un code TVA par défaut (`defaultVatCodeId`) se propose à la saisie ; un compte de TVA n'en porte pas.
  Deux rôles de compte neufs, *TVA due sur créances ouvertes* et *impôt préalable sur dettes ouvertes*, préparent le
  mode « contre-prestations reçues ».
- **Export global** : `accounts.csv` gagne `default_vat_code_id`, `journal_entry_lines.csv` `vat_code_id`, `vat_role`,
  `vat_group`, `vat_base_amount` (en fin de ligne).
- **Sauvegarde antérieure** : se réimporte ; ses lignes restent sans code.

## Questions produit

Reportées au registre `epic-81-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-4-3** — Rôles différés non singletons dès maintenant (proposition) ; en faire des singletons plus tard serait un
  `MODIFY COLUMN` de `singleton_role`, breaking à la lettre de P3. D'accord ?
- **Q-4-6** — Dérogation à la borne de six stories de l'epic (neuf stories, par les découpages de tva1-1, tva1-2 et
  tva1-4). *Proposition suivie* : oui, la découpe n'ajoute rien au périmètre.

## Dev Agent Record

### Agent Model Used

L'agent de développement (modèle A), en mode non interactif ; skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva14/` : `cible1.log` (ciblé, arrêté au premier échec : décodage
`details_json` en `String` refusé, corrigé par `CAST(… AS CHAR)`), `cible2.log` (ciblé, vert), `final.log` (nextest
complète), `front-final/` (gate frontend), `e2e-final/` (E2E partiel).

### Gates réellement exécutés (au dernier commit de code `00605f738`)

- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (sous mem-guard).
- nextest ciblée `cible2` (place 1, dev2) : 2053 exécutés, 2053 passés.
- nextest **complète** `final` (place 1, dev2, base remise à zéro, profil ci) : **7523 exécutés, 7523 passés**
  (5 lents), 20 ignorés.
- gate frontend `front.sh 4 front-final` : `check`, `lint-i18n-ownership`, `test:unit` (Vitest **6946** tests, 389
  fichiers), `build` — tous rc=0 (aucun fichier du frontend touché : non-régression).
- E2E partiel `e2e-final` (place 1, port 3464) : `journal-entries.spec.ts`, `accounts.spec.ts`,
  `accounts-groups.spec.ts`, `accounts-mirror.spec.ts`, `vat-purchase-assistant.spec.ts` — **45 passés, 6 ignorés,
  0 échec**.

### Étape 0 — recontrôle des points renvoyés « à l'étape 0 » (validation P8)

- (a) Sites de production de `NewJournalEntryLine` : `grep -rn 'NewJournalEntryLine {' crates/` à la base
  `1979c04fe` rend 291 occurrences brutes, dont 184 dans les dossiers `tests/` (280 et 175 à `3b78ce8e4` : la reprise de
  `main` v0.24.0 en a ajouté). Hors `tests/` et hors signatures, avant la première ligne `#[cfg(test)]` de chaque fichier :
  46 occurrences, dont des doc-comments (`test_fixtures.rs:84`, `entities/journal_entry.rs:251` — la déclaration) et
  des fonctions de test placées avant un `#[cfg(test)]` tardif ; le compte « 42 » de la fiche est cohérent à ces écarts
  près, et le compilateur a fait l'inventaire exact (tout site oublié refuse de compiler, pas de `Default`).
- (b) `DbError::error_code` : le `match` exhaustif est à `kesh-db/src/errors.rs:3114` (et non `:3015`, décalage de la
  reprise de `main`) ; les deux variantes neuves y sont nommées (`VALIDATION_ERROR`, `VAT_DEFAULT_ON_VAT_ACCOUNT`).
- (c) Littéral `JournalEntryLine {` de `routes/journal_entries.rs:1324` : lu (`let resp = JournalEntryLineResponse::from(
  JournalEntryLine {`), complété avec `:1350` et `:1385` ; `exports/csv_tables.rs:2080` aussi.
- tva1-3 : **non fusionnée** dans la branche de l'epic au développement (`git merge-base --is-ancestor` faux) ; les
  compteurs ci-dessous (102 migrations, fenêtre 68, squash, `COMPTE_CHAMPS` non touché, décimales 41) valent sans elle et
  se recomptent à la reprise de l'epic.
- Inventaire de l'AC-6 relu au code : `INSERT INTO journal_entry_lines` seulement dans `insert_lines`
  (`repositories/journal_entries.rs:185`, `:212`) ; `UPDATE journal_entry_lines` seulement aux sites nommés (lettrage
  `letterings.rs:1204`, `:1409` ; réimputation `project_reassignment.rs:369`), qui ne posent pas les colonnes neuves ;
  `DELETE` : `update_in_tx` (`:2281`), `delete_in_tx` (`:2614`), remise à zéro et tests. Aucun chemin hors tableau.

### Completion Notes List

- **Migration** `20261204000001_journal_lines_vat.sql` : DDL seul, trois `ALTER TABLE` (colonnes, index, clé étrangère et
  quatre `CHECK` de `journal_entry_lines` ; défaut et clé étrangère d'`accounts` ; `chk_accounts_role` supprimée puis
  reposée à douze rôles, en deux instructions — C-4a-dev-1). Rejouée sur une base jetable du serveur de dev (place 1) :
  appliquée sans erreur ; `SHOW CREATE TABLE` a servi au squash **minimal** (en-tête 101 → 102, colonnes, index,
  contraintes à leur place). P3 : aucune opération listée, commentaire SQL ; P5 : ligne d'audit, compteurs recomptés
  (102 lignes, 88 `tracked-by-sqlx` + 14 `yes`) ; P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` —
  sites inchangés hors `migrations_upgrade_path.rs` (`total` 101 → 102, fenêtre 67 → 68, frontière 34, généalogies et
  messages) ; montages antérieurs : `COLONNES_TVA` (C-4a-dev-6) ; P7 : rien à trier ; P8 : `migrations.sha384` + 1 ligne.
- **Rôles** : `VatPayableDeferred`, `VatRecoverableDeferred` dans les deux copies (`ALL` à 12, non singletons) ;
  `AccountRole::is_vat_account` (kesh-db) ; test du bilan étendu ; commentaires « 10 rôles » recomptés.
- **Transport** : `kesh-core/src/accounting/vat_lines.rs` (`VatLineRole`, `LineVat`), champ `vat` du brouillon (opaque pour
  `validate`, test) et de `NewJournalEntryLine` ; `JournalEntryLine` à quatre colonnes et `vat()` ; `insert_lines` lie
  toujours les quatre colonnes (les deux `INSERT`) ; `LINE_COLUMNS` et `list_all_lines_by_company` ; no-op par les colonnes ;
  audit `vat` seulement sur ligne codée ; contre-passation (`OriginLine` à 13 colonnes) qui recopie les codes.
- **API des écritures** : `VatLineRequest` (`Option` partout), `VatLineResponse` omis sans TVA, `parse_vat_line` après
  les montants (forme, `VAT_ROLE_DEFERRED_NOT_SUPPORTED`), refus de `vat` dans une conversion avant `parse_entry_body`.
- **Comptes** : `DefaultVatCodeChange`, `default_vat_code_id` d'`Account` / `NewAccount`, `check_default_vat_code_in_tx`
  (lecture non verrouillante, trois refus dans l'ordre), `INSERT` / `UPDATE` / `bulk_create`, instantané d'audit ; route
  (`present_or_null`, `skip_serializing_if`) ; variantes `DbError::VatCodeReferenceRefused` et `VatDefaultOnVatAccount`.
- **Emplois et intégrité** : `EMPLOIS` + 2 ; `delete_vat_code` rejoué (`retry_app_on_deadlock("vat_codes::delete"`),
  1451 traduite (`delete_fk_to_in_use`) ; 1452 traduites dans la traduction globale (nom de contrainte et préfixe).
- **Export CSV** : `default_vat_code_id` (17 colonnes) et les quatre colonnes des lignes, en fin d'en-tête.
- **i18n** : quatre clés, bloc propre dans les quatre catalogues. `sitesTotal` et `lint-i18n-ownership` non concernés.
- **Documentation** : `docs/api-external.md` (section des lignes codées, section `defaultVatCodeId`, codes TVA employés et
  limite, § 8 bis, export global, tableau des erreurs). Manuel : rien (fiche, AC-8). Aucune capture : aucun contrôle visible.
- **Sites mécaniques** : `vat: None` ajouté en `kesh-reconciliation` 4, `kesh-seed` 2, `kesh-report` 17 (décompte
  `git diff 1979c04fe` des lignes `+… vat: None`, conforme à la fiche) ; 266 ajouts `vat: None` au total, tests compris.
  Motif `NewJournalEntryLine {` : 291 → 293 brutes (+2 : l'assistant `ligne` et sa signature dans
  `journal_lines_vat_repository.rs`), 184 → 186 dans `tests/`.
- **Tests neufs** : `kesh-db/tests/journal_lines_vat_schema.rs` (2 : contraintes AC-1), `kesh-db/tests/journal_lines_vat_repository.rs`
  (7 : transport, `PUT`, audit, contre-passation, défaut et refus, emplois, messages 1451 / 1452),
  `kesh-api/tests/journal_lines_vat_e2e.rs` (6 : saisie et relecture, refus de forme et 422, rôles différés `POST` / `PUT`,
  doublon, conversion, comptes, emplois), `admin_full_import_e2e.rs` (+1 : aller-retour et sauvegarde sans les colonnes),
  unitaires `kesh-core` (+3), `routes/journal_entries.rs` (+2), `routes/vat_codes.rs` (+3), `errors.rs` (+3),
  `csv_tables.rs` (+2) ; tests à épingle mis à jour (`csv_tables.rs`, `exports_global_e2e.rs` 41/26/12/3,
  `journal_entries_modification.rs` `COLONNES_DES_LIGNES`, `migrations_upgrade_path.rs`).

### Écarts à la fiche

- **Tests d'abord** : les tests ont été écrits en même temps que le code, non constatés rouges un à un avant lui ; le rouge
  constaté est celui de la compilation (champs `vat`, `default_vat_code_id` absents) et du premier ciblé (`cible1`).
- **AC-7 (3)** : l'interblocage 1213 n'est pas fabriqué (C-4a-dev-5).
- **AC-5, conversion** : « la même sans `vat` passe, JSON inchangé » est prouvé par le passage du contrôle de `vat` (le
  même corps sans `vat` est refusé plus loin pour un autre motif) et par les tests de conversion existants
  (`fx_recette_api_e2e`, inchangés, dans la nextest complète) ; aucune conversion multi-devises complète n'est montée dans
  le test neuf.
- **Issue de la limite (gel sans verrou)** : non ouverte (aucun accès à GitHub) ; inscrite à la liste des issues à ouvrir
  par le mainteneur ; son numéro est à reporter à l'AC-7 (« Limite écrite »), à cet écart et à la phrase « ⚠️ Limite » de
  `docs/api-external.md`, qui porte « issue à ouvrir (numéro à reporter) » d'ici là.

### File List

- `crates/kesh-db/migrations/20261204000001_journal_lines_vat.sql` (neuf)
- `crates/kesh-db/migrations.sha384`, `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-core/src/accounting/vat_lines.rs` (neuf), `accounting/mod.rs`, `accounting/balance.rs`,
  `crates/kesh-core/src/chart_of_accounts/mod.rs`
- `crates/kesh-db/src/entities/{account,journal_entry,mod}.rs`, `crates/kesh-db/src/errors.rs`,
  `crates/kesh-db/src/test_fixtures.rs`, `crates/kesh-db/src/repositories/{accounts,journal_entries,vat_codes,
  credit_notes,fx_revaluation,grouped_settlements,invoice_settlements,invoices,journal_entry_conversions,
  opening_complement,supplier_invoices}.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/exports/csv_tables.rs`,
  `crates/kesh-api/src/routes/{accounts,journal_entries,opening_balances,provider_accept,vat_codes,wise}.rs`
- `crates/kesh-reconciliation/src/{manual,split}.rs`, `crates/kesh-seed/src/pieges.rs`,
  `crates/kesh-report/src/balance_sheet.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- Tests neufs : `crates/kesh-db/tests/journal_lines_vat_schema.rs`, `crates/kesh-db/tests/journal_lines_vat_repository.rs`,
  `crates/kesh-api/tests/journal_lines_vat_e2e.rs`
- Tests modifiés (champs neufs, épingles, montages) : `crates/kesh-db/tests/common/mod.rs`, `migrations_upgrade_path.rs`,
  `journal_entries_modification.rs` et 27 autres fichiers de `crates/kesh-db/tests/` (30 modifiés), 34 de
  `crates/kesh-api/tests/` (dont `admin_full_import_e2e.rs`, `exports_global_e2e.rs`), 8 de `crates/kesh-report/tests/`
  (décompte `git diff 1979c04fe --name-only`)
- `docs/migrations-idempotence-audit.md`, `docs/api-external.md`
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` (C-4a-dev-1 à 6),
  `_bmad-output/implementation-artifacts/sprint-status.yaml`, cette fiche

## Change Log

- 2026-12-04 — **Découpage (2026-12-04)** : fille de tva1-4 (partie A de la fiche mère, AC-1 à AC-7, plus la part A de
  l'AC-13 devenue AC-8), sept modules, dérogation écrite § *Dérogation à la règle de splitting* (choix C-4-19, question
  Q-4-6). Reprend les choix C-4-1 à C-4-12 de la mère. Signal de splitting de la mère : traité par ce découpage.
- 2026-12-04 — **Validation P1** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 1 HIGH, 4 MEDIUM, 14 LOW**. HIGH : la conversion entre devises
  (`POST /journal-entries/conversions`) partage `parse_entry_body` et la ligne de requête de la saisie, absente de
  l'inventaire de l'AC-6 où elle figurait en `vat: None` → refus de `vat` dans une conversion (AC-5, ligne neuve de
  l'AC-6, C-4a-v1-1). MEDIUM : (1) transport par le brouillon `JournalEntryLineDraft` de `kesh-core` non décrit →
  `LineVat` et `VatLineRole` déclarés une fois dans `kesh-core/src/accounting/vat_lines.rs`, champ `vat` du brouillon,
  sites de construction nommés (AC-3) ; (2) concurrence des emplois (lectures non verrouillantes du `PUT` / `DELETE`
  d'un code, alors que lignes et comptes s'écrivent sans le verrou sentinelle) → lectures verrouillantes (AC-7,
  C-4a-v1-5) ; (3) `group` en `i16` contredisait le `400` promis pour tout `group` hors bornes → `i64`, `422` d'Axum
  écrit pour un type non entier (AC-5, C-4a-v1-3) ; (4) code inconnu ou d'une autre société non lu jusqu'à tva1-4b,
  sans limite écrite → limite écrite, non publiable sans tva1-4b, aucun test ne la fige (AC-5, en-tête, C-4a-v1-2).
  LOW remédiés : chemins d'audit (`repositories/accounts.rs`), `accepts_account_type` propre à `kesh-core` et commentaire
  « 10 rôles » de `accounts.rs:6713`, sites SQL `INSERT`/`UPDATE` des comptes, `defaultVatCodeId` omis quand absent
  (C-4a-v1-4), phrase « aucun fichier existant ne change de colonnes » de `docs/api-external.md:1388`, précédents de
  `DROP CONSTRAINT` et piège `IF NOT EXISTS`, dépendance à tva1-3 levée (compteurs recomptés par le second arrivé),
  pas de constructeur sans TVA en production, motif de recompte qui attrape des signatures, lecture `OriginLine` de la
  contre-passation, libellé `tva1-4a` du total d'audit, emplacement contradictoire de `VatLineRole`. LOW non remédiés
  ici (hors des fichiers de cette passe) : le fichier d'epic dit encore « huit stories » (Q-4-6 en compte neuf) ; la
  fiche tva1-4b déclare `vat_lines.rs` fichier neuf, que tva1-4a crée désormais. Symptômes grepés dans la fiche et le
  registre après chaque patch.
- 2026-12-04 — **Validation P2** (revue adversariale complète, contexte frais, modèle différent de la P1 ; rapport hors
  dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 8 LOW**. Prémisses de la P1 relues au code et
  confirmées : la conversion partage `parse_entry_body` et `draft_to_new_entry` (`:1111`, `:1118`) ; le brouillon
  `JournalEntryLineDraft` traverse `validate` tel quel et a cinq sites de construction ; `POST` et `PUT` lisent le corps
  par `Json` (422) ; les lectures du `PUT` et du `DELETE` d'un code sont non verrouillantes, l'instantané naissant à la
  première lecture ordinaire après le verrou de société ; l'inventaire des `INSERT` / `UPDATE` de `journal_entry_lines`
  est complet (aucun chemin manquant). MEDIUM : (1) AC-2 prescrivait un côté du bilan fixe pour les rôles différés,
  contraire à la contrainte lâche D1 de `accepts_account_type` (bras `_`) → inchangé, test de deux lignes, bilan par type
  (C-4a-p2-1) ; (2) `AccountUpdate` est full-replace : « absent = inchangé » exige un type à trois états
  `DefaultVatCodeChange`, et les refus se jugent dans la transaction du dépôt, non en pré-vol (C-4a-p2-2) ; (3) la
  conversion lit son corps par `ConversionBody` : un `vat` de mauvais type y rend `400` et non `422`, et le refus de
  `vat` se place avant `parse_entry_body` (C-4a-p2-3) ; (4) les lectures verrouillantes de la concurrence des emplois
  s'écrivaient sur les fonctions partagées `find_by_id_for_company` et `references_of_in_tx`, que tva1-4b lira à chaque
  écriture → deux fonctions neuves, les anciennes restent non verrouillantes (C-4a-p2-4) ; (5) `baseAmount` sans borne
  de `DECIMAL(19,4)` : `INSERT` refusé en 1264 → refus de forme. LOW remédiés : dérivations serde et déclaration du
  module `vat_lines` (C-4a-p2-5), forme de l'`INSERT` des lignes et doc-comment `:155-161` (C-4a-p2-6), littéraux de
  `JournalEntryLine` et comparaison du no-op par les colonnes, forme de `baseAmount` en réponse, constructeur de
  `ValidationAtLine`, ordre des contrôles de forme dans `parse_entry_body`, 422 / 400 écrits à `docs/api-external.md`.
  Non remédié ici (hors des fichiers de cette passe) : le fichier d'epic dit encore « huit stories ». La fiche sœur
  tva1-4b est corrigée (entrée datée à son Change Log). Symptômes grepés (`422`, `passif`, `find_by_id_for_company`,
  `references_of_in_tx`, `vat_lines`) dans la fiche et le registre après chaque patch.
- 2026-12-04 — **Validation P3** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW**. Remédiations de la P2 relues au code et confirmées :
  `accepts_account_type` (`chart_of_accounts/mod.rs:161-166`, bras `_`), `AccountUpdate` full-replace à champs à trois
  états (`entities/account.rs:503-530`), `ConversionBody` (`extractors.rs:18-60`, tout `JsonDataError` en `400`),
  fonctions de `vat_codes` (`:108`, `:303`) et appelants (`routes/vat_codes.rs:375`, `:433`, `:519`, `:578`),
  `DECIMAL(19,4)` de `debit`. MEDIUM : (1) *recyclage partiel* (C-4a-v1-5, motif de C-4a-p2-4) — la lecture du code du
  défaut d'un compte restait non verrouillante (fenêtre avec un `PUT` ou un `DELETE` de code : état ancien ou `1452`
  au lieu du refus de forme), et le motif « une lecture verrouillante sérialiserait la saisie » est faux pour une
  lecture partagée → `find_by_id_for_company_locked` (modes partagé / exclusif), mode partagé pour le défaut, obligation
  consignée pour tva1-4b (AC-4, AC-7, C-4a-p3-1) ; (2) *neuf* — un `PUT` dont une ligne omet `vat` retire le code, sans
  contrat écrit ni test → sémantique de remplacement écrite (AC-3, AC-8 § 8 bis, notes de version), obligation pour le
  formulaire de tva1-5 (C-4a-p3-2). LOW remédiés : champs absents de `VatLineRequest` (`Option`, `400`, C-4a-p3-3) ;
  doc-comment « Message traduit » de `ValidationAtLine` ; types des colonnes de `JournalEntryLine` et patron
  `line_type.rs` limité à `as_str` / `FromStr` (pas d'`impl` sqlx dans `kesh-core`) ; `bulk_create` qui lie le champ ;
  instantané d'audit `account_snapshot_json` partagé par quatre actions ; définition d'un code « employé » à
  `docs/api-external.md` ; gardes i18n réellement concernées (`sitesTotal` et `lint-i18n-ownership` hors sujet) ;
  `missing_required_columns` nommé d'après la vraie fonction ; test miroir des rôles du frontend nommé ; numéros de
  ligne (`:857`, `:79-80`, `:147`, `:863`, `:6701`, « 11ᵉ » hors de `\b11\b`, `balance.rs:87`, `fx.rs:86`,
  `vat_codes.rs:108`) et test du bilan étendu plutôt que neuf. Symptômes grepés (`find_by_id_for_company_for_update`,
  `missing_required_columns`, `:6713`, `:856`, `:107`, `sitesTotal`) dans la fiche et le registre après chaque patch.
- 2026-12-04 — **Validation P4** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. Dispositif de concurrence relu ligne à ligne contre le code :
  sentinelle (`bank_accounts.rs:2070`), `PUT` et `DELETE` d'un code (`routes/vat_codes.rs:518`, `:577`), lectures non
  verrouillantes de `vat_codes.rs:108` et `:303`, création et modification de compte (`accounts.rs:233`, `:1348`,
  `companies` d'abord), ordre de la création d'écriture (`journal_entries.rs:743`, en-tête `:818` / `:835`, lignes
  `:864`) et de la modification (`:2224`, `:2242`), sondes `attendre_une_requete_en_cours` et `sonde_verrou_nowait`
  (`test_fixtures.rs:593`, `:660`). MEDIUM : (1) *neuf* — cycle `PUT` d'un code ↔ `PUT` d'une écriture (lignes supprimées
  portant le code, puis réinsertion) ; les routes des codes ne sont pas rejouées → enveloppe `retry_app_on_deadlock`
  (C-4a-p4-1) ; (2) *recyclage de la P3* — « ordre des verrous inchangé » (C-4a-p3-1) est faux pour la création
  d'écriture : une lecture du code avant l'en-tête prend le code puis `companies`, la sentinelle du `PUT` du code le
  contraire → obligation écrite pour tva1-4b (`companies` en partage avant la première lecture, à la création seulement),
  fiche sœur alignée (C-4a-p4-2) ; (3) tests de concurrence prescrits **muets** — la création tient `companies` en partage
  et un compte le prend d'abord, la sentinelle de B bloque avant le verrou du code → le test passe sans l'exercer ; A
  doit être une modification d'écriture, le test du compte affirme l'attente sur `companies`, mutation constatée
  (C-4a-p4-3). LOW remédiés : prémisse fausse « un compte s'écrit sans le verrou sentinelle » ; nom trompeur
  `references_of_for_update_in_tx` → `references_of_locked_in_tx` ; verrous d'intervalle du décompte verrouillant
  écrits. Second MEDIUM de la P3 (`PUT` sans `vat` qui retire le code) et LOW de la P3 relus au code (`:2224`, `:2242`,
  `docs/api-external.md:1660`, lignes d'`accounts.rs`, `errors.rs:662`, `balance.rs:87`) : confirmés, rien à reprendre.
  Symptômes grepés (`references_of_for_update`, `sans\*\* lui`, `ordre des verrous inchangé`) dans la fiche, la fiche
  sœur et le registre après chaque patch.
- 2026-12-04 — **Validation P5** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. Décision de l'orchestrateur appliquée (C-0-4, registre) : le
  dispositif de verrous des codes TVA, qui recyclait des défauts de la P1 à la P4, est remplacé par les clés étrangères
  `RESTRICT`. MEDIUM : (1) *recyclage* — dispositif retiré (lectures verrouillantes, `find_by_id_for_company_locked`,
  `references_of_locked_in_tx`, ordre `companies` → code, rejeu des routes des codes, tests à deux connexions,
  obligations de tva1-4b) ; AC-4, AC-7, T4, T5, Dev Notes, fiche sœur tva1-4b (entrée datée) ; (2) la traduction des
  1451 / 1452 n'existait pas et ne peut pas se faire là où on l'attendrait — `DbError::ForeignKeyViolation` ne garde
  que le message (`kesh-db/src/errors.rs:3175-3176`), et le message d'une 1451 ne porte pas l'identifiant du code →
  1451 traduite dans `delete_vat_code` sur le préfixe du message, 1452 dans la traduction globale (nom de contrainte
  et préfixe, patron #184), clé i18n `error-vat-code-reference-unknown`, tests sans concurrence (C-4a-p5-1) ; (3) sans
  le rejeu retiré, le cycle **né des clés étrangères** `DELETE` d'un code ↔ `PUT` d'une écriture qui le garde reste
  possible et rendrait `500` → limite écrite avec celle du gel des champs structurants, issues à ouvrir par
  l'orchestrateur (AC-7, AC-8). LOW remédiés : limite de l'AC-5 (le `FOREIGN_KEY_VIOLATION` générique devient le `400`
  nommant `lines[].vat.codeId`) ; colonne « Site » de l'AC-6 qui ne nommait pas `create_copying_projects_in_tx` ni
  `create_opening_entry` / `create_opening_in_tx` ; ligne de montage de la garde des décimales qui doit porter code,
  rôle `tax` et groupe. Axes relus en entier, sans autre finding : AC-1 (migration, P3, `chk_accounts_role` posé une
  seule fois, squash), AC-6 (inventaire recompté au `grep` des `INSERT` / `UPDATE` / `DELETE` de `journal_entry_lines`,
  des appelants de `create_*` et des `DELETE FROM journal_entries`), AC-7 hors concurrence (sauvegarde sous
  `FOREIGN_KEY_CHECKS = 0`, remise à zéro de la démonstration, ordre de `TABLES_TO_TRUNCATE`, CSV, P5, P6, P8).
  Symptômes grepés (`_locked`, `LOCK IN SHARE`, `retry_app`, `Partage`, `Exclusif`, `FOREIGN_KEY_VIOLATION`,
  `C-4a-p3-1`, `C-4a-p4`) dans la fiche, la fiche sœur et le registre après chaque patch ; restent les entrées passées
  du Change Log et du registre, annotées.
- 2026-12-04 — **Validation P6** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**. Décision de l'orchestrateur sur la P5-3 appliquée (C-4a-p6-1) :
  la limite (b) (interblocage `DELETE` d'un code ↔ `PUT` d'une écriture) est retirée de l'AC-7 et de l'AC-8 ; le
  `DELETE` d'un code est rejoué par l'enveloppe **`AppError`** `crate::retry::retry_app_on_deadlock` (`retry.rs:40`) —
  l'enveloppe `kesh_db::retry::retry_on_deadlock` de `update_journal_entry` (`routes/journal_entries.rs:1195`) ne convient
  pas : la tentative ouvre sa transaction dans le handler et rend `AppError` —, la traduction de la 1451 se faisant dans
  la tentative et laissant passer le 1213 inchangé ; test de forme, pas de test à deux connexions. Prémisses de la P5
  relues au code et confirmées : `1451 | 1452` sans numéro (`kesh-db/src/errors.rs:3175-3176`), traduction globale et
  #184 (`kesh-api/src/errors.rs:5749-5773`), `VatCodeInUse { id }` (`:1032`, `:4105`), 1213 → 500 (`:7226`), clés vers
  `vat_codes` (`EMPLOIS`, `CLES_QUI_NE_SONT_PAS_DES_EMPLOIS`, `repositories/vat_codes.rs:43-48` ; `ON DELETE CASCADE`,
  `20261203000001_vat_codes.sql:86-87`), sentinelle et lectures du `PUT` et du `DELETE` (`routes/vat_codes.rs:518`, `:536`,
  `:577`, `:584`, `:591`), `companies` en partage d'un compte (`accounts.rs:233`, `:1348`, `LOCK IN SHARE MODE`
  `:3025`), `update_in_tx` sans verrou de `companies` (cycle possible). MEDIUM : (1) *neuf* — les refus du défaut d'un
  compte étant jugés dans le dépôt, ils exigent des variantes `DbError` que la fiche ne nommait pas, et le refus d'un
  code **inactif** n'avait ni code d'erreur ni message ni clé i18n → deux variantes (`VatCodeReferenceRefused`,
  `VatDefaultOnVatAccount`), clé `error-vat-code-reference-inactive`, tests par code (AC-4, AC-8, C-4a-p6-2). LOW
  remédiés : forme de `VAT_ROLE_DEFERRED_NOT_SUPPORTED` indéfinie (variante, `details.line`, place du contrôle,
  C-4a-p6-3) ; l'AC-4 disait qu'un code supprimé entre-temps échouerait en 1452 pour un compte, alors que
  `companies` en partage l'exclut (la traduction n'est qu'un filet) ; décompte `kesh-report` : 20 occurrences du motif
  à `e8cfd9909`, dont trois en `..chf_line(..)` qui ne cassent pas, soit **17** sites et non 23 (et 23 sites
  mécaniques au total, non 29) ; garde G25 qui lit `docs/api-external.md` (« compte analytique ») ; coût de
  `COUNT(*)` de `references_of_in_tx` avec `journal_entry_lines` aux emplois, noté aux Dev Notes. Axes relus sans autre
  finding : AC-2 (deux copies, `accepts_account_type`, `check_role_account_type`, test de cohérence du `CHECK`, bilan),
  AC-3 (sites du brouillon, `OriginLine` à 13 colonnes, `LINE_COLUMNS`, `is_no_op_change`), AC-5 (conversion,
  `ConversionBody`), AC-7 hors rejeu, i18n (parité, gardes), RBAC (aucune route neuve). Symptômes grepés (`deux
  limites`, `limite (b)`, `rejeu neuf`, `aucun rejeu`, `23 sites`, `29`, `reference-unknown`) dans la fiche et le
  registre après chaque patch ; restent les entrées passées du Change Log et du registre, annotées.
- 2026-12-04 — **Validation P7** (revue adversariale complète, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW**. Remédiations de la P6 relues au code et confirmées :
  enveloppe `AppError` `retry_app_on_deadlock` et `is_app_deadlock` (`kesh-api/src/retry.rs:29`, `:40`), corps de
  `delete_vat_code` (`routes/vat_codes.rs:568-604` : onboarding en amont, sentinelle, lectures, `delete_in_tx`,
  audit, commit), patrons `accounts::create` (`routes/accounts.rs:534`) et `update_journal_entry` (`:1195`), `retry_with`
  partagé, 1451 / 1452 sans numéro (`kesh-db/src/errors.rs:3175-3176`), traduction globale et #184
  (`kesh-api/src/errors.rs:5749`), 1213 → 500 (`:7226`), précédent de variante `DbError` métier (`FxAccountInvalid`,
  `field` / `reason`), `role` exigé au `PUT` d'un compte (`routes/accounts.rs:577`), décompte `kesh-report` (20
  constructions hors trois signatures, dont trois en `..chf_line(..)` : 17). MEDIUM : (1) *neuf, né de la P6* —
  `VatDefaultOnVatAccount { account_id }` et `details.accountId` étaient prescrits aussi pour la **création**, où le
  refus précède l'`INSERT` et le compte n'a pas d'identifiant → `account_id: Option<i64>`, `details` absent à la
  création, test par chemin (AC-4, AC-8, T4, C-4a-p7-1). LOW remédiés : ordre des trois refus du défaut non écrit ;
  test de forme du rejeu qui lirait aussi les textes fabriqués de ses sondes (code de production seul, patron
  `code_de_production`, `routes/admin.rs:1142`) ; refus du code inactif de `defaultVatCodeId` absent de l'AC-8
  (`docs/api-external.md`) ; `docs/api-external.md:1388` → `:1390` ; T3 et T4 sans les tests de
  `VAT_ROLE_DEFERRED_NOT_SUPPORTED` et des variantes `DbError` ; `bulk_create` qui ne juge pas les refus (dit). Axes
  relus sans autre finding : concurrence du `DELETE` rejoué (ordres de verrous `companies` → code au compte et à la
  création d'écriture, cycle avec le `PUT` d'écriture seul), fiche sœur tva1-4b (AC-4 : lecture non verrouillante,
  1452 filet), registre (C-4a-p6-1 à C-4a-p6-3), i18n (bloc après `fr-CH:4893`). Symptômes grepés (`account_id }`,
  `details.accountId`, `:1388`, `audit_route_registry`) dans la fiche, la fiche sœur, le fichier d'epic et le
  registre ; restent les entrées passées du Change Log et du registre, annotées.
- 2026-12-04 — **Validation P8** (huitième et dernière passe permise ; revue adversariale complète, contexte frais ;
  rapport hors dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**. Remédiations de la P7 relues
  au code et confirmées : `delete_vat_code` (`routes/vat_codes.rs:568-604` : onboarding en amont, sentinelle, lecture,
  `references_of_in_tx`, `delete_in_tx` `:591`, audit, commit), enveloppe `retry_app_on_deadlock` (`retry.rs:40`) et
  patrons (`routes/accounts.rs:534`, `journal_entries.rs:1126`), patron `code_de_production` (`routes/admin.rs:1142`),
  `find_by_id_for_company` non verrouillante (`repositories/vat_codes.rs:108`), `acquire_company_sentinel_lock`
  (`bank_accounts.rs:2070`, `companies … FOR UPDATE`), 1451 / 1452 sans numéro (`kesh-db/src/errors.rs:3175-3176`),
  traduction #184 (`kesh-api/src/errors.rs:5749`), `role` exigé au `PUT` (`routes/accounts.rs:577`), `Account` jamais
  sérialisé tel quel (seuls `routes/accounts.rs` et `exports/csv_tables.rs` portent `mirror_account_id`),
  `docs/api-external.md:1390`. LOW remédiés : (1) « 49 » sites de construction de `NewJournalEntryLine` en production,
  incohérent avec sa propre ventilation (somme 42, recomptée au source : 40 hors `mod tests` plus `journal_entries.rs:3800`
  et `test_fixtures::chf_line`) → 42 ; (2) littéral `JournalEntryLine { … }` de `routes/journal_entries.rs:1324`
  absent de la liste → ajouté ; (3) `DbError::error_code` (`match` exhaustif, `errors.rs:3015`) non nommé pour les deux
  variantes neuves → nommé à l'AC-4. Non remédiable ici (fichier hors périmètre) : le fichier d'epic dit encore « huit
  stories ». **À recontrôler à l'étape 0 du développement** (aucun MEDIUM remédié en P8 ; liste des seules prémisses
  neuves de cette passe) : (a) 42 sites de production de `NewJournalEntryLine` — `grep -rn 'NewJournalEntryLine {' crates/`
  hors `tests/`, `mod tests` et signatures ; (b) arms de `DbError::error_code` (`kesh-db/src/errors.rs:3015`) ; (c) littéral
  `JournalEntryLine {` de `routes/journal_entries.rs:1324`. Symptômes grepés (`\b49\b`, `:1350`, `error_code`) dans la
  fiche et le registre.
- 2026-12-05 — **Développement** (code `00605f738`, documentation `23a8ebebb`) : migration `20261204000001`, rôles
  différés, transport de `vat`, défaut des comptes, emplois et traductions 1451 / 1452, export, i18n, API externe ;
  choix C-4a-dev-1 à C-4a-dev-6 ; étape 0 recontrôlée (lignes citées au Dev Agent Record) ; gates : nextest complète
  7523/7523, Vitest 6946, E2E partiel 45/45 (6 ignorés). Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A, contexte frais ; rapport hors dépôt). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**. Prémisses relues au code avant tout correctif (greps cités au
  rapport). **Corrigés** : M1 (`docs/api-external.md`, paragraphe de l'export global : « seize colonnes » et « dix-sept
  colonnes » dans la même phrase → « dix-sept colonnes depuis la release de l'Epic 81 (seize avant, depuis la Story
  47-1) », mention finale retirée) ; L1 (doc-comment de `VatLineRequest` et phrase du `422` de `docs/api-external.md` :
  un `role` ou un `baseAmount` en nombre JSON, ou un `vat` qui n'est pas un objet, rend `422` ; cas ajoutés au test
  `les_refus_de_forme_de_vat`, qui pose le comportement) ; L3 (`common::colonnes_tva`, sans appelant, retirée ;
  `grep -rn "colonnes_tva\b"` : la seule autre occurrence est une fonction locale d'un autre fichier de tests) ; L4 (test
  de dépôt neuf `une_ligne_en_devise_codee_s_ecrit_se_relit_et_se_contre_passe` : ligne USD codée, relue par `vat()` et
  `foreign()`, contre-passée) ; L5 (assertion de plus au test `un_code_porte_par_une_ligne_ou_un_defaut_est_employe` :
  un `PUT` du chiffre du formulaire d'un code employé rend `409 VAT_CODE_IN_USE`) ; L6 (un seul nom d'epic, « Epic 81 »
  (C-1a-dev-7), aux dix occurrences de « l'Epic TVA-1 » de `docs/api-external.md` ; `Story 81-4a` à la ligne `Total` de
  `docs/migrations-idempotence-audit.md`, comme `81-1a`). **M2** (limite sans issue) : aucune issue ne peut être ouverte
  par l'agent ni par l'orchestrateur ; inscrite à la liste des issues à ouvrir par le mainteneur, et la fiche (AC-7,
  écarts) comme `docs/api-external.md` portent « issue à ouvrir (numéro à reporter) » pour que le report soit mécanique.
  **Renvoyé en issue** : L2 (hors périmètre, déjà à la liste des issues : `Decimal::from_str` admet le séparateur `_`,
  d'où `baseAmount` `"1_000"` lu 1000, comme `debit` et `credit` ; remède : un analyseur décimal strict partagé).
  **Rejeté** : aucun. Aucune ligne de code de production touchée (un doc-comment de `kesh-api` seulement). Symptômes
  grepés (`seize`, `dix-sept`, `Epic TVA-1`, `tva1-4a` dans l'audit, `colonnes_tva`, `422`) dans le dépôt. **Gates** :
  `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` verts ; nextest **complète**
  (un fichier de `crates/kesh-db/tests/` touché ; place 1, base remise à zéro, profil ci) : 7524 exécutés, 7523 passés, 1
  échec — mon propre ajout L5, qui changeait la catégorie de taux (refusée en `400`, avant le `409`) ; remplacé par le
  chiffre du formulaire, puis nextest ciblée `binary(journal_lines_vat_e2e) | binary(journal_lines_vat_repository)` :
  **15 passés**, 0 échec ; la complète n'a pas été rejouée après ce dernier changement de test. Gate frontend et E2E non
  rejoués : aucun fichier du frontend ni écran touché.
- 2026-12-05 — **Reprise de l'epic** (après la passe P2 ciblée de la revue de code : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4
  LOW ; rapport hors dépôt). **L-2 corrigé** (commit `f6d9baf64`) : le test
  `une_ligne_en_devise_codee_s_ecrit_se_relit_et_se_contre_passe` relit aussi la provenance du cours
  (`f.source == RateProvenance::Manual`, colonne `rate_source`). **M1 de la P2** (complète non rejouée) : levé par la
  nextest complète ci-dessous. L-1, L-3, L-4 : inchangés (report du numéro d'issue par le mainteneur, nom d'epic hors
  périmètre, numéro de release au gate de release). **Fusion de `epic/tva-1-codes`** (commit `bc3f77e65` : 81-3,
  `main` v0.24.1) ; conflits résolus en gardant les deux intentions : `kesh-core/src/accounting/mod.rs` (modules
  `vat_lines` et `vat_settings`), `kesh-api/src/errors.rs` (variantes et rendus des deux stories),
  `migrations.sha384` (deux lignes, triées : `20261203000003` puis `20261204000001`),
  `migrations_upgrade_path.rs`, `docs/migrations-idempotence-audit.md` (deux lignes au tableau, dans l'ordre),
  `docs/api-external.md` (sections de la 81-3 et lignes de cette story ; « Epic TVA-1 » de la 81-3 ramené à « Epic
  81 », C-1a-dev-7), registre et `sprint-status.yaml` par union (81-3 `done`, 81-4a `review`). Aucun `.tex` en conflit.
  **Compteurs recomptés depuis la source** : `ls crates/kesh-db/migrations/*.sql | wc -l` **103** ; lignes du tableau
  d'audit 103, en-tête « (103 migrations) », `Total` 103 (« + 1 Story 81-3 + 1 Story 81-4a ») ; partition `yes` 14 +
  `tracked-by-sqlx` 89 + `no` 0 = 103 ; `migrations.sha384` 103 entrées (hors 15 lignes de commentaire), triées, égales aux fichiers ; en-tête du squash de test 103 (seul
  changement : les tables de la 81-3 et les colonnes de cette story y étaient déjà, fusionnées sans conflit) ;
  `migrations_upgrade_path.rs` : `total` 103, fenêtre `total - 69`, frontière 34, commentaires du même pas. Inchangés,
  vérifiés : `COMPTE_CHAMPS` 79 (cette story n'ajoute aucun champ de date), colonnes décimales de l'export (41, la 81-3
  n'en ajoute pas), `TABLES_EN_ATTENTE`, `EMPTY_BEFORE_RESET` et compte de fichiers de l'export (49 : tables de la 81-3,
  cette story n'ajoute que des colonnes), `COLONNES_TVA`, gardes G28 à G30 de `textes_coherents.rs` (non touchées par
  cette story). P6 : sites `migrations.len()` / `apply_migrations_up_to` inspectés, tous résolus par version hormis la
  fenêtre ci-dessus. **Gates** (au commit de fusion `bc3f77e65`) : `cargo fmt --all -- --check` et `cargo clippy
  --workspace --all-targets -- -D warnings` verts ; nextest **complète** (place 1, base remise à zéro, profil ci) :
  **7622 exécutés, 7622 passés**, 20 ignorés ; gate frontend : check (0 erreur), lint-i18n-ownership, Vitest **6969**
  (393 fichiers), build, verts ; E2E partiel (`journal-entries`, `accounts`, `accounts-groups`, `accounts-mirror`,
  `vat-purchase-assistant`, `vat-settings`, port 3464) : **47 passés**, 0 échec, 6 ignorés.
- **Revue de code P3** (passe ciblée sur la reprise de l'epic, `bc3f77e65` et `f6d9baf64`, modèle A) : 0 CRITICAL, 0 HIGH,
  **0 MEDIUM**, 2 LOW — boucle close. L-1 corrigé par l'orchestrateur (commentaire de `vat_codes` dans
  `TABLES_TO_TRUNCATE`, `backup.rs:129` : référencée aussi par `journal_entry_lines` et `accounts`) ; L-2 hors périmètre
  (numéro d'issue à reporter par le mainteneur). Tendance : P1 complète 0/0/2/6 → P2 ciblée 0/0/1/4 → P3 ciblée 0/0/0/2.
  Statut `done` (2026-12-05) ; gates complets rejoués à la reprise de l'epic suivante avant fusion.
