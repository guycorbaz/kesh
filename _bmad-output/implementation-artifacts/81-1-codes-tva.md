# Story tva1-1 : Codes TVA

Status: split

> **Découpée le 2026-12-03** en `81-1a-codes-tva-serveur.md` et `81-1b-codes-tva-ecran.md` (règle de splitting
> préventif, six modules). Cette fiche reste pour l'historique ; ce sont les filles qui font foi pour le
> développement (correspondance des AC en tête de chacune).

<!-- Fiche écrite le 2026-12-03 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-1-codes-tva`, partie de
`epic/tva-1-codes`. **Issue** : closes #394 (porté par la PR de l'epic, jamais par un commit). **Migration** : oui,
DDL seul, non breaking. **Dépend de** : rien. **Bloque** : tva1-2, tva1-3, tva1-4.

⚠️ **Signal de splitting préventif** (§ *Règle de splitting préventif* de `CLAUDE.md`) : la story touche **six**
crates ou paquets (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-seed`, `kesh-i18n`, `frontend`), plus les manuels et
`docs/api-external.md` — au-delà du seuil de cinq. **Découpe proposée, non appliquée** (la décision revient au
mainteneur ou à l'orchestrateur, à la validation) :

- **tva1-1a — Codes TVA : modèle, jeu suisse, API** : AC-1 à AC-15, AC-19, et le volet `docs/api-external.md` de
  l'AC-18 (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-seed`) ;
- **tva1-1b — Codes TVA : écran, textes, manuel** : AC-16, AC-17, le volet manuel de l'AC-18 (test G1 compris) et
  AC-20 (frontend, `kesh-i18n`, manuels, captures, E2E) ; dépend de tva1-1a.

La numérotation des AC est faite pour survivre à cette découpe.

## Story

En tant qu'**administrateur d'une société assujettie à la TVA**,
je veux **un jeu de codes TVA qui dit ce qu'est chaque opération pour le formulaire de l'AFC** — vente à un taux,
exportation, prestation exclue, hors champ, impôt préalable, acquisition, correction —, installé d'office pour une
société neuve et installable d'un geste pour une société existante, et que je peux compléter,
afin que **les trois régimes à 0 % (exonéré, exclu, hors champ) ne se confondent plus** (#394) et que les stories
suivantes puissent poser un code sur chaque ligne d'écriture.

## Contexte

**Principe** (conception § 0, principe 2) : *un code n'est pas un taux*. Le code dit ce qu'est l'opération pour le
formulaire (`kind`, `form_box`) ; le taux en découle à la date de l'opération par la **catégorie** datée de
`vat_rates` (`rate_category`). **Principe 7** : toutes les valeurs d'énumération (genres de code, méthodes) sont
déclarées dès cette migration, pour qu'aucun epic ultérieur n'ait à élargir une contrainte `CHECK` (ce qui serait une
migration breaking à la lettre de P3).

**Ce que cette story ne fait pas** : aucun code n'est encore posé sur une ligne d'écriture (tva1-4), un compte
(tva1-4), un article ou un document (TVA-5) ; aucun réglage par année (tva1-3) ; le contrôle du taux à la date
(tva1-2). Elle crée le référentiel, son jeu suisse, son API et son écran.

## Acceptance Criteria

### Schéma

**AC-1 — Migration DDL seule.** Un fichier `crates/kesh-db/migrations/20261203000001_vat_codes.sql` (horodatage
postérieur à la dernière migration, `20261120000003_stripe_import.sql`) crée deux tables, en formes
`CREATE TABLE IF NOT EXISTS` ; il ne contient **aucun** `INSERT`, `UPDATE`, `REPLACE` ni `DELETE`, ne relève pas
`kesh_version_min_required` et n'impose aucun bump Cargo (P1, P2, P2-bis). Son en-tête porte le SQL qui la défait
(`DROP TABLE vat_code_equivalences; DROP TABLE vat_codes;` puis la ligne de `_sqlx_migrations`), comme les
migrations des Epics 38 et 40.

**AC-2 — Table `vat_codes`.** Colonnes et contraintes, au minimum :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `code` | `VARCHAR(16) NOT NULL` | `UNIQUE (company_id, code)` ; `CHECK (CHAR_LENGTH(TRIM(code)) > 0)` |
| `label` | `VARCHAR(128) NOT NULL` | `CHECK (CHAR_LENGTH(TRIM(label)) > 0)` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN ('sale','purchase','acquisition','outside','correction'))` — les cinq valeurs, liste close |
| `form_box` | `SMALLINT NULL` | `CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999)` — **pas** de liste en base (C-1-3) |
| `rate_category` | `VARCHAR(32) NULL` | `CHECK (rate_category IS NULL OR CHAR_LENGTH(TRIM(rate_category)) > 0)` — **pas** de liste en base (C-1-3) |
| `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate` | `BOOLEAN NOT NULL DEFAULT FALSE` | `CHECK (valid_effective OR valid_net_tax_rate OR valid_flat_rate)` — l'ensemble `methods`, non vide (C-1-1) |
| `deductible_pct` | `DECIMAL(5,2) NOT NULL DEFAULT 100.00` | `CHECK (deductible_pct >= 0 AND deductible_pct <= 100)` |
| `active` | `BOOLEAN NOT NULL DEFAULT TRUE` | — |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste (patron `vat_rates`, Story 11-1) |
| `created_at`, `updated_at` | `DATETIME(3)` | patron `vat_rates` |

Index `(company_id, active)`. **Pas** de colonne `activity_id` : elle naît en TVA-6.1 avec `vat_activities`, par un
`ADD COLUMN` nullable, non breaking (C-1-2).

**AC-3 — Table `vat_code_equivalences`.** `id`, `code_id` (FK `vat_codes(id)` `ON DELETE CASCADE`), `method`
(`VARCHAR(16) NOT NULL`, `CHECK (BINARY method IN ('effective','net_tax_rate','flat_rate'))`), `equivalent_code_id`
(FK `vat_codes(id)` `ON DELETE RESTRICT`), `UNIQUE (code_id, method)`, `CHECK (code_id <> equivalent_code_id)`.
Un test SQL direct (`#[sqlx::test]` sur le squash) établit, pour chaque contrainte des AC-2 et AC-3, qu'une ligne qui
la viole est refusée (genre inconnu, aucune méthode, `deductible_pct` à 100.01, code en double dans une société et
admis dans une autre, méthode d'équivalence inconnue, équivalence vers soi-même, doublon `(code_id, method)`).

### Domaine et dépôt

**AC-4 — Types du domaine (`kesh-core`).** Un module `crates/kesh-core/src/accounting/vat_codes.rs` déclare
`VatCodeKind` (cinq variantes) et `VatMethod` (trois variantes), avec `as_str` / `FromStr` (patron
`crates/kesh-db/src/entities/line_type.rs:19-80`), la liste des chiffres de formulaire admis par genre, et la règle de
cohérence d'un code (`valider_code`) :

| `kind` | `form_box` admis | `rate_category` |
|---|---|---|
| `sale` | aucun (vente imposable : le chiffre 3xx se déduit du taux à la date, § 3.1) | **obligatoire** |
| `sale` | 205 (option, art. 22) | **obligatoire** |
| `sale` | 200, 220, 221, 225, 230, 280 | **interdite** |
| `purchase` | 400, 405 | **obligatoire** |
| `acquisition` | 383 | **obligatoire** |
| `outside` | 900, 910 | **interdite** |
| `correction` | 410, 415, 420 | **interdite** |

et : `deductible_pct` différent de 100 n'est admis que pour `purchase` et `acquisition` ; la catégorie `exempt` est
**refusée** comme `rate_category` (un régime à 0 % se dit par le genre et le chiffre, jamais par une catégorie de taux
nulle : C-1-4, #394). Tests unitaires purs, un par ligne du tableau et par refus.

**AC-5 — Entités et dépôt (`kesh-db`).** `crates/kesh-db/src/entities/vat_code.rs` (`VatCode`, `VatCodeEquivalence`,
sans `Serialize`, comme `VatRate`, `entities/vat_rate.rs:22-28`) et `crates/kesh-db/src/repositories/vat_codes.rs` :
`list_by_company` (actifs seuls ou tous), `find_by_id_for_company`, `create_in_tx`, `update_in_tx` (verrou optimiste
→ `DbError::OptimisticLockConflict`), `delete_in_tx`, `replace_equivalences_in_tx`, `references_of_in_tx` (les
emplois d'un code), toutes scopées `company_id`. **Garde de l'inventaire des emplois** : un test lit
`information_schema.KEY_COLUMN_USAGE` (toutes les clés étrangères dont `REFERENCED_TABLE_NAME = 'vat_codes'`) et
exige que chacune figure dans la liste close que lit `references_of_in_tx` — aujourd'hui la seule
`vat_code_equivalences.equivalent_code_id` (le `code_id` source est en `CASCADE`, il n'est pas un emploi). Les
stories tva1-4 et TVA-5, qui ajoutent `accounts.default_vat_code_id`, `journal_entry_lines.vat_code_id`, etc., feront
rougir ce test tant qu'elles n'y inscrivent pas leur colonne (inventaire des sites non résolus, § *Review Iteration
Rule*).

### Jeu suisse

**AC-6 — Catalogue.** Le jeu suisse est une constante de `kesh-core` (`JEU_SUISSE`), chaque code y passant
`valider_code` (test). Codes courts et contenu (C-1-6 ; libellés en clés i18n, C-1-5) :

| Code | `kind` | `form_box` | `rate_category` | Méthodes | Sens |
|---|---|---|---|---|---|
| `VN` | sale | — | normal | effective | vente au taux normal |
| `VR` | sale | — | reduced | effective | vente au taux réduit |
| `VS` | sale | — | special | effective | vente au taux spécial (hébergement) |
| `220` | sale | 220 | — | les trois | exportation, prestation exonérée (art. 23 LTVA) |
| `230` | sale | 230 | — | les trois | prestation exclue (art. 21 LTVA) |
| `900` | outside | 900 | — | les trois | subventions et autres contributions des pouvoirs publics |
| `910` | outside | 910 | — | les trois | dons, dividendes, dédommagements et autres hors champ |
| `400N`, `400R`, `400S` | purchase | 400 | normal / reduced / special | effective | impôt préalable sur le matériel et les prestations |
| `405N`, `405R`, `405S` | purchase | 405 | normal / reduced / special | effective | impôt préalable sur les investissements et autres charges d'exploitation |
| `383` | acquisition | 383 | normal | les trois | impôt sur les acquisitions (art. 45 LTVA) |
| `410` | correction | 410 | — | effective | dégrèvement ultérieur de l'impôt préalable |
| `415` | correction | 415 | — | les trois | corrections de l'impôt préalable (double affectation, part privée) |
| `420` | correction | 420 | — | effective | réductions de la déduction de l'impôt préalable (subventions, art. 33) |

Dix-sept codes, `deductible_pct` 100, aucune équivalence (les équivalences vers les codes d'activité TDFN naissent en
TVA-6). Les méthodes marquées « les trois » relèvent d'une lecture du droit à confirmer (Question produit Q2) : elles
sont des données, modifiables par l'utilisateur, et non une contrainte du schéma.

**AC-7 — Taux 2018-2023.** Le jeu installe aussi, en catégories datées, les taux du 2018-01-01 (inclus) au
2024-01-01 (exclu) : `normal` 7.70, `reduced` 2.50, `special` 3.70, libellés `product-vat-normal`,
`product-vat-reduced`, `product-vat-special` (ceux des taux 2024, `vat_rates.rs:281-286`). Un taux n'est pas inséré
si un taux **actif** de sa catégorie chevauche déjà la période (`has_overlap_in_category`, `vat_rates.rs:140`, sous le
verrou de société) ou si la clé `(company_id, rate, valid_from)` existe : il est alors **signalé** dans le compte
rendu, jamais modifié.

**AC-8 — Installation idempotente.** `vat_codes::install_swiss_set_in_tx(tx, company_id)` insère les codes absents
(`INSERT IGNORE` sur `(company_id, code)`) et les taux de l'AC-7, **ne modifie aucun code ni taux existant** (un code
`VN` modifié par l'utilisateur reste tel quel), et rend un compte rendu `{ codesInstalled, codesSkipped,
ratesInstalled, ratesSkipped }`. Un second appel n'insère rien. Tests : base vide ; second appel ; code `VN`
préexistant modifié (libellé et catégorie gardés) ; taux `normal` personnalisé qui chevauche 2020 (taux 2018 non
inséré, signalé, aucun chevauchement créé).

**AC-9 — À l'onboarding.** La finalisation de l'onboarding (chemin B, `routes/onboarding.rs:1195-1212`, après
`seed_default_swiss_rates_in_tx`) et la société de démonstration (chemin A, `kesh-seed`, `lib.rs:429` et
`pieges.rs:409`) installent le jeu dans **la même transaction** ; un échec annule tout (rollback, patron existant).
Une entrée d'audit `vat_code.swiss_set_installed` porte le compte rendu ; les taux 2018-2023 insérés y figurent
(aucune entrée `vat_rate.created` de plus, choix C-1-13). Les tests qui comptent les taux d'une société neuve passent
de 4 à 7 (`crates/kesh-api/tests/test_endpoints_e2e.rs:206` et `:310`,
`crates/kesh-api/tests/onboarding_audit_e2e.rs:1399` et `:1765`, à recenser par
`grep -rn '"vat_rates", 4\|vat_rates.*, 4)' crates/`) et comptent les codes (17). **Aucune migration n'installe le
jeu** pour les sociétés existantes : elles passent par l'action de l'AC-10.

### API

**AC-10 — Routes `/api/v1/vat-codes`.**

| Route | Rôle | Effet |
|---|---|---|
| `GET /vat-codes` | tout rôle authentifié, clés d'API comprises | codes actifs ; `?includeInactive=true` : tous. Tri `kind`, puis `code`. Chaque code porte ses `equivalences` |
| `POST /vat-codes` | Administrateur | crée ; `201` |
| `PUT /vat-codes/{id}` | Administrateur | remplace `code`, `label`, `kind`, `formBox`, `rateCategory`, `methods`, `deductiblePct`, `active`, `equivalences`, avec `version` |
| `DELETE /vat-codes/{id}` | Administrateur | supprime un code **sans emploi** ; corps `{ version }` |
| `POST /vat-codes/swiss-set` | Administrateur | installe le jeu suisse (AC-8) ; `200` et le compte rendu |

Représentation JSON en camelCase : `id`, `code`, `label`, `kind`, `formBox`, `rateCategory`, `methods` (tableau de
chaînes, non vide), `deductiblePct` (chaîne décimale), `active`, `version`, `inUse` (booléen), `equivalences`
(`[{ method, equivalentCodeId }]`) ; jamais `companyId`. Les mutations sont montées dans `admin_routes`
(`lib.rs:332-361`, à côté de `/vat-rates`), donc fermées aux clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`) ; le `GET`
avec les lectures (`lib.rs:1314`). Toute mutation exige l'onboarding terminé (`assert_onboarding_complete`,
`routes/vat.rs:197-202`), prend le verrou de société (`acquire_company_sentinel_lock`) et écrit son audit dans la même
transaction : `vat_code.created`, `vat_code.updated` (avant / après), `vat_code.deleted`,
`vat_code.swiss_set_installed`.

**AC-11 — Refus.** `400 VALIDATION_ERROR` qui nomme le champ : code vide ou de plus de 16 caractères, libellé vide ou
de plus de 128, genre inconnu, `methods` vide ou valeur inconnue, toute règle de `valider_code` (AC-4), catégorie
`rateCategory` qu'aucun taux de la société ne porte (`vat_rates`, actif ou non), `deductiblePct` hors de 0 à 100 ou à
plus de deux décimales. `409 VAT_CODE_DUPLICATE` : code déjà pris dans la société. `409 OPTIMISTIC_LOCK_CONFLICT`
(code existant de l'API) sur `version` périmée. **Règle des codes employés** (conception § 1.1 : « un code employé ne
se supprime pas ; il se désactive ») : `DELETE` d'un code employé → `409 VAT_CODE_IN_USE` ; `PUT` qui change `kind`,
`formBox`, `rateCategory` ou `methods` d'un code employé → `409 VAT_CODE_IN_USE` (le code, le libellé, `deductiblePct`,
`active` et les équivalences restent modifiables). À ce stade, le seul emploi possible est d'être la **cible d'une
équivalence** ; la règle et ses tests sont posés maintenant, et l'AC-5 fait rougir la garde dès qu'un emploi neuf
apparaît. **Équivalences** : une par méthode au plus ; une équivalence pour une méthode où le code est déjà valide est
refusée ; le code cible doit être de la même société, actif, et valide pour cette méthode ; refus en `400` qui nomme
l'entrée. Désactiver un code cible d'une équivalence active est admis (l'équivalence reste ; la proposition de tva1-4
l'ignorera, à écrire dans sa fiche).

**AC-12 — `GET /vat-rates` ne propose plus de taux échu.** Sans `history`, la liste exclut les taux dont `valid_to`
est passée (`valid_to <= aujourd'hui`, horloge de Zurich, `state.horloge.aujourd_hui()`) ; `?history=true` est
inchangé. Sans cela, les taux 2018-2023 de l'AC-7 paraîtraient dans toutes les listes déroulantes de taux (factures,
articles, factures fournisseur, assistant d'achat : `list_active_for_company`, `vat_rates.rs:49-60`, et
`distinctVatRates`). ⚠️ Changement de contrat de l'API, écrit aux notes de version (Question produit Q3). La
**validation** d'une facture à 7.7 % datée de 2026 reste acceptée par `verify_vat_rates_against_db`
(`routes/vat.rs:79`, sans date) jusqu'à tva1-2 (#395), qui part dans la même release : **tva1-1 ne se publie pas sans
tva1-2**.

### Sauvegarde, export, garde-fous de migration

**AC-13 — Inventaire du `.keshbackup`.** `vat_code_equivalences` puis `vat_codes` entrent dans `TABLES_TO_TRUNCATE`
(`crates/kesh-db/src/backup.rs:44-145`), juste avant `vat_rates` (`:125`), enfants de `companies` ;
`backup_inventory_matches_schema` reste vert. Les deux tables entrent dans `ABSENCES_ADMISES_EPIC_37`
(`backup.rs:155-226`) avec la version de la migration : une sauvegarde 0.23.0, qui ne les porte pas, **se réimporte**
et laisse les deux tables vides (C-1-7) ; `post_restore::creates_application_table`
(`post_restore.rs:992-1012`) les ignore donc et la fenêtre d'import ne bouge pas. La remise à zéro les vide
(dérivé, `reset_cleared_tables`). Tests : aller-retour export → import d'une société portant codes et équivalence,
identiques ; import d'une sauvegarde sans les deux tables, accepté, tables vides.

**AC-14 — Export CSV global.** `vat_codes` et `vat_code_equivalences` entrent dans la liste des tables exportées
(`crates/kesh-api/src/exports/global.rs:124-158`), scopées à la société (les équivalences par jointure sur leur code),
avec leurs sérialiseurs dans `exports/csv_tables.rs` (patron `serialize_vat_rates_csv`, `:900-917`, et l'entête
`:2849`) : ce sont des données comptables qu'un autre logiciel doit relire avec les lignes codées (C-1-8).

**AC-15 — Garde-fous P5 à P8 et schéma de test.**
- P5 : ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict `yes` : `CREATE TABLE IF NOT EXISTS`),
  compteurs **recomptés** : en-tête `## Table d'audit (100 migrations)` et ligne `Total` (99 → 100, « + 1 Story
  tva1-1 »), partition recomptée depuis le tableau ;
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté, chaque site inspecté et déclaré au Dev
  Agent Record (à la fiche : `kesh-api/tests/sauvegarde_avant_migration.rs:28,43`,
  `kesh-api/src/pre_upgrade_backup/tests.rs:187,194,509`, et les tests `kesh-db/tests/*_backfill.rs` résolus par
  version via `migrations_before`) ;
- P7 : la migration n'écrit aucune donnée ; `every_data_backfill_migration_is_triaged` reste vert **sans** entrée au
  registre ni à `EXEMPT_MIGRATIONS` ;
- P8 : la migration ne change plus après son premier passage dans une base persistante d'un autre agent ;
- schéma de test : `crates/kesh-db/test-schema/0001_schema_squash.sql` resynchronisé, `test_schema_guard.rs` vert ;
  `crates/kesh-db/tests/migrations_fresh_install.rs:56` liste les deux tables ;
- `crates/kesh-api/tests/audit_route_registry.rs` (à côté des lignes `:504-506`) et
  `crates/kesh-api/tests/admin_pat_denied_e2e.rs` (à côté des lignes `:71-73`) inscrivent les quatre routes
  mutantes (`Traced`, `SansEcritureAuJournal`), leurs compteurs recomptés.

### Écran, textes, manuel

**AC-16 — Écran *Paramètres → Codes TVA*.** Route `frontend/src/routes/(app)/settings/vat-codes/`, réservée à
l'Administrateur (patron `settings/vat-rates/+page.ts`), feature `frontend/src/lib/features/vat-codes/` (types,
client API, validation). La page *Paramètres* porte une carte « Codes TVA » avec *Gérer*, à côté de la carte « Taux de
TVA » (`settings/+page.svelte:1266-1270`). L'écran :
- liste les codes groupés par genre (Ventes, Impôt préalable, Acquisitions, Hors champ, Corrections) : code, libellé
  (clé i18n résolue, texte libre sinon), chiffre du formulaire (ou « selon le taux »), catégorie de taux, méthodes,
  part déductible, état ; case *Afficher les codes inactifs* ;
- crée et modifie un code dans un dialogue (genre, chiffre, catégorie proposés selon le genre, conformément à l'AC-4 ;
  méthodes en cases à cocher ; équivalences par méthode non couverte) ; les champs figés d'un code employé sont en
  lecture seule, avec la raison ;
- désactive et réactive ; supprime un code sans emploi, après confirmation ; le bouton *Supprimer* n'est pas offert
  pour un code employé ;
- offre *Installer le jeu suisse* : un dialogue dit ce qui sera ajouté sans rien modifier, puis le compte rendu
  (codes et taux ajoutés, ignorés et pourquoi) ;
- montre le message du serveur à chaque refus (400, 409), et recharge au conflit de version.

**AC-17 — Textes.** Clés i18n dans les quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
dans un bloc propre à la story : libellés des dix-sept codes du jeu (`vat-code-std-…`), genres, méthodes, chiffres,
messages de l'écran. `npm run lint-i18n-ownership` vert ; `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis
la source.

**AC-18 — Manuel et API.**
- `docs/manual/fr/user-manual.tex` : une section *Codes TVA* (ce qu'est un code, différence avec un taux, les trois
  régimes à 0 % et leur code, le jeu suisse et son installation, la règle des codes employés), et la mention des taux
  2018-2023 installés avec le jeu ; renvoi depuis la ligne `\textbf{Taux TVA}` (`:1704`) ;
- `docs/manual/fr/admin-manual.tex` : le paragraphe de mise à jour de la release dit que les sociétés existantes
  installent le jeu par l'action explicite, et que la mise à jour exige la sauvegarde complète (migration) ;
- le test **G1** `le_manuel_cite_les_taux_poses_par_kesh` (`vat_rates.rs:387-421`), qui refuse aujourd'hui toute
  mention de 2.5 / 3.7 / 7.7 dans un manuel (`:406`), est adapté : il admet ces taux sur les seules lignes du passage
  qui les présente comme taux 2018-2023 (repère textuel nommé dans le test) et exige que ce passage cite les trois
  taux de la constante de l'AC-7 ; toute autre occurrence reste refusée ;
- `docs/api-external.md` : ligne *Codes TVA* au tableau du § 7 (`:241`), note des mutations réservées (patron de la
  note ¹, `:1587`), refus et codes d'erreur neufs au § 10, et la phrase sur `GET /vat-rates` (AC-12) ;
- **aucun PDF** commité (régénérés à la release).

### Issue #394 et recette

**AC-19 — Ce qui ferme #394.** #394 constate qu'une seule catégorie `exempt 0.00` recouvre l'exonéré (art. 23, droit
à déduction), l'exclu (art. 21, sans droit, correction art. 30) et le hors champ. Après cette story, les trois
régimes ont chacun leur code, distinct par le **genre** et le **chiffre** (`220`, `230`, `900`/`910`), et aucun code
ne peut se fonder sur la catégorie `exempt` (AC-4, AC-11). Un test d'intégration le constate sur une société neuve :
les trois codes existent, portent `rate_category` `NULL`, des chiffres distincts, et `POST /vat-codes` avec
`rateCategory: "exempt"` est refusé. ⚠️ **Limite écrite** : les documents (factures, articles, avoirs) choisissent
encore un **taux** et non un code jusqu'à TVA-5 (`400 VAT_CODE_REQUIRED` sur un 0 % sans code, conception § 9.2) ;
la catégorie `exempt` des taux reste en place pour eux. La PR de l'epic porte `closes #394` conformément à la
conception (§ 12) ; le commentaire de clôture dit cette limite (Question produit Q1).

**AC-20 — Tests et recette visuelle.**
- E2E Playwright neuve `frontend/tests/e2e/vat-codes.spec.ts` : la société du seed CI porte le jeu ; l'écran le
  liste ; créer un code, le modifier, le désactiver, le supprimer ; un refus (code en double) affiché ; *Installer le
  jeu suisse* sur une société où un code a été supprimé : il revient, les autres sont « déjà présents » ; un
  Comptable est redirigé. Les specs `vat-rates.spec.ts` et `vat-rates-form.spec.ts` restent vertes (AC-12).
- Vitest : client API, validation du formulaire (règles de l'AC-4 côté écran), page.
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva11/captures/`) : la carte de *Paramètres* ; la liste
  (actifs, puis inactifs affichés) ; le dialogue de création, genre `sale` puis `purchase` ; un refus ; le dialogue
  d'un code employé (champs figés) ; la confirmation de suppression ; le dialogue *Installer le jeu suisse* et son
  compte rendu.

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : relire au code chaque ligne citée par cette fiche (elles valent à `fb291efc2`) ; écart déclaré
  au Change Log, ligne lue citée.
- [ ] **T1 — Domaine** (AC-4, AC-6) : tests de `valider_code` et du catalogue, puis `kesh-core/src/accounting/vat_codes.rs`.
- [ ] **T2 — Migration et schéma** (AC-1 à AC-3, AC-15) : tests de contraintes sur le squash (rouges : tables
  absentes), puis migration, squash, `migrations_fresh_install`, ligne d'audit et compteurs recomptés, P6 inspecté.
- [ ] **T3 — Dépôt** (AC-5, AC-7, AC-8) : tests du dépôt, de la garde d'inventaire des emplois et de l'installation,
  puis `entities/vat_code.rs`, `repositories/vat_codes.rs`.
- [ ] **T4 — Onboarding et démonstration** (AC-9) : tests de comptage et d'audit mis à jour d'abord, puis l'appel dans
  `finalize` et `kesh-seed`.
- [ ] **T5 — API** (AC-10, AC-11, AC-12, AC-19) : tests d'intégration `crates/kesh-api/tests/vat_codes_e2e.rs` (CRUD,
  refus, codes employés, équivalences, RBAC, clé d'API, audit, idempotence de l'installation, #394), puis
  `routes/vat_codes.rs`, montage dans `lib.rs`, registre d'audit et `admin_pat_denied_e2e`.
- [ ] **T6 — Sauvegarde et export** (AC-13, AC-14) : tests d'aller-retour et d'import ancien, puis inventaire,
  absences admises, export CSV.
- [ ] **T7 — Écran** (AC-16, AC-17) : Vitest, puis feature et route, carte de *Paramètres*, clés i18n ×4, `sitesTotal`.
- [ ] **T8 — Manuel et API** (AC-18) : test G1 adapté (rouge sur le manuel actuel modifié), puis manuels et
  `docs/api-external.md`.
- [ ] **T9 — E2E et captures** (AC-20).
- [ ] **T10 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), gate frontend, E2E
  partiel des specs touchées et neuves ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

- **`vat_rates`** : table `20260428000001_vat_rates.sql` (UNIQUE `(company_id, rate, valid_from)`, `valid_to`
  exclusif), `category VARCHAR(32)` **sans liste fermée** par décision de la Story 11-1
  (`20260613000001_vat_rates_crud.sql`, en-tête). Dépôt `crates/kesh-db/src/repositories/vat_rates.rs` :
  `list_all_by_company` (`:32`), `list_active_for_company` (`:49`, actifs, sans date — AC-12),
  `find_active_by_rate` (`:65`, sans date — #395, tva1-2), `find_for_category_at_date` (`:89`, appelé en tests
  seulement), `has_overlap_in_category` (`:140`, sous verrou), `create_for_company` (`:168`),
  `DEFAULT_SWISS_RATES` (`:281-286`), `seed_default_swiss_rates_in_tx` (`:302`, `INSERT IGNORE`, assertion `count < 4`
  inchangée par cette story), test G1 (`:387`).
- **Routes TVA** : `crates/kesh-api/src/routes/vat.rs` — lecture `list_vat_rates` (`:160`), CRUD admin
  (`:293`, `:375`, `:462`), garde `assert_onboarding_complete` (`:197`), validations en messages français littéraux
  (pas d'i18n côté serveur), audit dans la transaction (`:354`). **Patron à suivre** pour `routes/vat_codes.rs`
  (fichier neuf, pour ne pas alourdir `vat.rs` que tva1-2 modifie en parallèle).
- **Montage** : `crates/kesh-api/src/lib.rs:332-361` (bloc `admin_routes`, borné et compté par
  `admin_pat_denied_e2e`), `:1314` (lecture).
- **Onboarding** : `crates/kesh-api/src/routes/onboarding.rs:1195-1212` (taux dans la transaction de `finalize`),
  `audit_finalize_seed` (`:1414`).
- **Démonstration** : `crates/kesh-seed/src/lib.rs:429`, `crates/kesh-seed/src/pieges.rs:409`.
- **Sauvegarde** : `crates/kesh-db/src/backup.rs` — `TABLES_TO_TRUNCATE` (`:44-145`), `ABSENCES_ADMISES_EPIC_37`
  (`:155-226`, test de garde : chaque entrée vient d'une migration ≥ `20261114000001` et la crée),
  `RESET_PRESERVED_TABLES` ; `post_restore.rs:992-1012` (`creates_application_table`).
- **Export global** : `crates/kesh-api/src/exports/global.rs:124-158`, `TABLES_HORS_EXPORT` (`:175`).
- **Écran des taux** : `frontend/src/routes/(app)/settings/vat-rates/` (`+page.ts` : redirection d'un non-administrateur ;
  `+page.svelte`, 456 lignes, patron du CRUD groupé par catégorie), feature `frontend/src/lib/features/vat-rates/`.
- **Patron de table de société récente avec CRUD** : `exchange_rates` (Story 37-2,
  `20261114000002_exchange_rates.sql`), inscrite partout où cette story inscrit ses tables (`grep -rn exchange_rates
  crates/kesh-db/src/backup.rs crates/kesh-api/src/exports/global.rs`).

### Décisions de conception propres à la story

Consignées au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, entrées C-1-1 à C-1-14.
L'essentiel : méthodes en trois booléens (C-1-1) ; pas d'`activity_id` avant TVA-6 (C-1-2) ; ni `form_box` ni
`rate_category` en liste fermée de base, les règles vivant dans `kesh-core` (C-1-3) ; `exempt` refusée comme catégorie
d'un code (C-1-4) ; libellés du jeu en clés i18n (C-1-5).

### Pièges

- **Le test G1** rougira dès que le manuel cite 7.7 % : l'adapter (AC-18), ne pas éviter de documenter.
- **Les comptes de taux à 4** dans les tests d'onboarding et d'endpoints de test passent à 7.
- **`ABSENCES_ADMISES_EPIC_37`** porte un nom propre à l'Epic 37 : on y ajoute les deux tables, avec un commentaire ;
  le renommage est laissé à une story de dette (C-1-7).
- **Le verrou de société** doit être pris avant le contrôle de chevauchement des taux 2018-2023 (AC-7), comme dans
  `create_vat_rate`.
- **Fichiers communs** avec tva1-2 (`vat_rates.rs`, `routes/vat.rs`) et tva1-3 (`settings/`, catalogues i18n,
  migrations) : un bloc propre par story ; compteurs recomptés à la fusion.

### Project Structure Notes

Fichiers neufs : `crates/kesh-core/src/accounting/vat_codes.rs`, `crates/kesh-db/migrations/20261203000001_vat_codes.sql`,
`crates/kesh-db/src/entities/vat_code.rs`, `crates/kesh-db/src/repositories/vat_codes.rs`,
`crates/kesh-api/src/routes/vat_codes.rs`, `crates/kesh-api/tests/vat_codes_e2e.rs`,
`frontend/src/lib/features/vat-codes/`, `frontend/src/routes/(app)/settings/vat-codes/`,
`frontend/tests/e2e/vat-codes.spec.ts`. Modifiés : ceux cités ci-dessus.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 0 (principes 2 et 7), § 1.1, § 9.1, § 9.2, § 12 (TVA-1,
  ligne 1.1).
- `_bmad-output/planning-artifacts/epic-81-codes-tva.md`.
- Issue #394 (relue dans le relevé des issues TVA, hors dépôt).
- `CLAUDE.md` : *Migration breaking policy* (P1 à P8), *Review Iteration Rule*, *Recette visuelle*.

## Notes de version

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents) : la release porte des
  migrations, non breaking.
- **Codes TVA** : *Paramètres → Codes TVA* liste les codes qui disent ce qu'est chaque opération pour le décompte —
  ventes à chaque taux, exportation, prestations exclues, hors champ, impôt préalable sur le matériel et sur les
  investissements, acquisitions, corrections. Une société neuve reçoit le jeu suisse ; une société existante
  l'installe par *Installer le jeu suisse*, qui n'ajoute que ce qui manque et ne modifie rien. Les taux 2018-2023
  (7,7 / 2,5 / 3,7 %) s'installent avec lui.
- L'exonéré (exportation), l'exclu et le hors champ ont chacun leur code (#394).
- ⚠️ **API** : routes neuves `/api/v1/vat-codes` (lecture pour toute clé, écriture réservée à l'Administrateur dans
  l'interface) ; `GET /api/v1/vat-rates` sans `history` ne rend plus les taux échus.

## Questions produit

Reportées au registre `epic-81-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-1-1** — #394 se ferme-t-elle à cette story (conception § 12), alors que les documents choisissent encore un taux
  jusqu'à TVA-5 ? *Proposition* : oui, avec la limite dite au commentaire de clôture.
- **Q-1-2** — Méthodes de validité des codes du jeu (export, exclus, hors champ, acquisitions et 415 valides en
  TDFN et taux forfaitaire ; 410 et 420 en effective seulement) et chiffre 383 unique pour les acquisitions : lecture du
  droit et du formulaire à confirmer (conception § 11, risque 3). *Proposition* : telles qu'à l'AC-6, modifiables par
  l'utilisateur.
- **Q-1-3** — `GET /vat-rates` sans `history` cesse de rendre les taux échus (AC-12), pour que les taux 2018-2023 ne
  paraissent pas dans les listes. *Proposition* : oui, dans la release de TVA-1, à côté du changement de contrat de
  tva1-2.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-03 — Fiche écrite (agent de fiche, `bmad-create-story`, mode non interactif) : 20 AC, 11 tâches ; signal de
  splitting préventif déclaré (six crates ou paquets), découpe tva1-1a / tva1-1b proposée ; choix C-1-1 à C-1-14 et
  questions Q-1-1 à Q-1-3 au registre. Statut `drafted`.
