# Story tva1-1a : Codes TVA, côté serveur

Status: done

<!-- Fille de tva1-1 (découpe du 2026-12-03, règle de splitting préventif). Fiche autonome ; la mère
     `81-1-codes-tva.md` reste pour l'historique, statut `split`. -->

**Epic** : TVA-1 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1a-codes-tva-serveur`, partie de `epic/tva-1-codes`. **Issue** : closes #394 (porté par la PR de
l'epic, jamais par un commit ; l'écran de tva1-1b n'est pas nécessaire à ce que #394 constate). **Migration** : oui,
DDL seul, non breaking. **Dépend de** : rien. **Bloque** : tva1-1b, tva1-2, tva1-3, tva1-4.

**Modules touchés (cinq, borne respectée)** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-seed`, `kesh-i18n`
(les vingt-quatre clés de libellé du jeu — vingt et un codes, trois taux 2018-2023 — et les cinq libellés d'audit, AC-18, un bloc
propre). Hors code : `docs/api-external.md`, `docs/migrations-idempotence-audit.md`,
`docs/MULTI-TENANT-SCOPING-PATTERNS.md` (Pattern 5, AC-9). **Aucun frontend** (il va à tva1-1b) et **trois passages de manuel, qui disent ce que le code de cette story change** : `docs/manual/fr/admin-manual.tex` ligne 3703 dit le compte du registre d'audit, que la garde `le_manuel_dit_le_compte_du_registre` relit (AC-15), et `docs/manual/fr/user-manual.tex` ligne 5362 le nombre de tables de l'export global (31 → 33) et lignes 5378-5380 la liste de ses fichiers, qui gagne `vat_codes.csv` et `vat_code_equivalences.csv` (AC-14) ; le reste des manuels va à tva1-1b.

**Correspondance avec la fiche mère `81-1-codes-tva.md`** : AC-1 à AC-15 de la mère gardent leur numéro ici ;
AC-16 mère (écran) → tva1-1b AC-1 ; AC-17 mère (textes) → clés de libellé du jeu ici (AC-18), messages de l'écran en
tva1-1b AC-2 ; AC-18 mère (manuel et API) → volet `docs/api-external.md` ici (AC-17), manuels et test G1 en
tva1-1b AC-3 ; AC-19 mère → AC-16 ici ; AC-20 mère (tests, captures) → tva1-1b AC-4, la non-régression des E2E
`vat-rates*` en AC-19 ici.

## Story

En tant qu'**administrateur d'une société assujettie à la TVA**,
je veux **un jeu de codes TVA qui dit ce qu'est chaque opération pour le formulaire de l'AFC** — vente à un taux,
exportation, prestation exclue, hors champ, impôt préalable, acquisition, correction —, installé d'office pour une
société neuve et installable d'un geste (route d'API) pour une société existante, et que je peux compléter,
afin que **les trois régimes à 0 % (exonéré, exclu, hors champ) ne se confondent plus** (#394) et que les stories
suivantes puissent poser un code sur chaque ligne d'écriture.

**Ce que cette story ne fait pas** : aucun écran (tva1-1b) ; aucun code posé sur une ligne d'écriture, un compte
(tva1-4), un article ou un document (TVA-5) ; aucun réglage par année (tva1-3) ; pas de contrôle du taux à la date
(tva1-2). Elle crée le référentiel, son jeu suisse, sa sauvegarde et son API.

## Contexte

**Principe** (conception § 0, principe 2) : *un code n'est pas un taux*. Le code dit ce qu'est l'opération pour le
formulaire (`kind`, `form_box`) ; le taux en découle à la date de l'opération par la **catégorie** datée de
`vat_rates` (`rate_category`). **Principe 7** : toutes les valeurs d'énumération (genres de code, méthodes) sont
déclarées dès cette migration, pour qu'aucun epic ultérieur n'ait à élargir une contrainte `CHECK` (ce qui serait une
migration breaking à la lettre de P3).


## Acceptance Criteria

### Schéma

**AC-1 — Migration DDL seule.** Un fichier `crates/kesh-db/migrations/20261203000001_vat_codes.sql` (horodatage
postérieur à la dernière migration, `20261120000003_stripe_import.sql`) crée deux tables, en `CREATE TABLE` **sans**
`IF NOT EXISTS` (patron de `exchange_rates`, `20261114000002_exchange_rates.sql:111`) : le test de garde des
absences admises (`absences_admises_epic_37_sont_gardees`, `backup.rs:1148-1167`) exige que le SQL de la migration
contienne la chaîne `CREATE TABLE VAT_CODES` (une fois normalisé), que la forme `CREATE TABLE IF NOT EXISTS` ne
satisfait pas ; la migration n'écrit pas, et ne se rejoue pas hors de sqlx. Elle ne contient **aucune instruction** `INSERT`, `UPDATE`, `REPLACE` ni `DELETE` (hors commentaires : l'en-tête
cite la ligne de `_sqlx_migrations` à retirer ; et `ON UPDATE CURRENT_TIMESTAMP(3)` des colonnes `updated_at` est du DDL,
comme au triage P7), ne relève pas
`kesh_version_min_required` et n'impose aucun bump Cargo (P1, P2, P2-bis). Son en-tête porte le SQL qui la défait
(`DROP TABLE vat_code_equivalences; DROP TABLE vat_codes;` puis la ligne de `_sqlx_migrations`, en commentaire), comme les
migrations des Epics 38 et 40.

**AC-2 — Table `vat_codes`.** Colonnes et contraintes, au minimum :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `code` | `VARCHAR(16) NOT NULL` | `UNIQUE (company_id, code)` ; `CHECK (CHAR_LENGTH(TRIM(code)) > 0)` |
| `label` | `VARCHAR(128) NOT NULL` | `CHECK (CHAR_LENGTH(TRIM(label)) > 0)` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN (BINARY 'sale', BINARY 'purchase', BINARY 'acquisition', BINARY 'outside', BINARY 'correction'))` — les cinq valeurs, liste close (forme de `chk_users_role`, `20260404000001_initial_schema.sql:34`) |
| `form_box` | `SMALLINT NULL` | `CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999)` — **pas** de liste en base (C-1-3) |
| `rate_category` | `VARCHAR(32) NULL` | `CHECK (rate_category IS NULL OR CHAR_LENGTH(TRIM(rate_category)) > 0)` — **pas** de liste en base (C-1-3) |
| `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate` | `BOOLEAN NOT NULL DEFAULT FALSE` | `CHECK (valid_effective OR valid_net_tax_rate OR valid_flat_rate)` — l'ensemble `methods`, non vide (C-1-1) |
| `deductible_pct` | `DECIMAL(5,2) NOT NULL DEFAULT 100.00` | `CHECK (deductible_pct >= 0 AND deductible_pct <= 100)` |
| `active` | `BOOLEAN NOT NULL DEFAULT TRUE` | — |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste (patron `vat_rates`, Story 11-1) |
| `created_at`, `updated_at` | `DATETIME(3)` | patron `vat_rates` |

Index `(company_id, active)`. **Collation** : les tables sont en `utf8mb4_unicode_ci` (comme `vat_rates`) et `code`
**n'est pas** mise en collation binaire (sqlx refuse de décoder en `String` une colonne que le serveur marque `BINARY`,
cf. C-37-1-1) : `UNIQUE (company_id, code)` est donc **insensible à la casse et aux accents, et au remplissage par
espaces** — `vn` et `VN ` heurtent `VN`. Conséquences écrites : le code est **rogné** (`trim`) par l'API avant tout
contrôle ; l'existence d'un code se décide **par la base** (`WHERE company_id = ? AND code = ?`), jamais par une
comparaison de chaînes en Rust (AC-8) ; le tri de l'AC-10 se fait en Rust, octet par octet, non par `ORDER BY code`.
**Pas** de colonne `activity_id` : elle naît en TVA-6.1 avec `vat_activities`, par un
`ADD COLUMN` nullable, non breaking (C-1-2).

**AC-3 — Table `vat_code_equivalences`.** `id`, `code_id` (FK `vat_codes(id)` `ON DELETE CASCADE`), `method`
(`VARCHAR(16) NOT NULL`, `CHECK (BINARY method IN (BINARY 'effective', BINARY 'net_tax_rate', BINARY 'flat_rate'))`), `equivalent_code_id`
(FK `vat_codes(id)` `ON DELETE RESTRICT`), `UNIQUE (code_id, method)`, `CHECK (code_id <> equivalent_code_id)`. ⚠️ Si MariaDB refuse ce `CHECK` parce que `code_id` porte une action
référentielle (`ON DELETE CASCADE`), la règle passe à `kesh-core` et à l'API (refus `400`) et le test SQL de
l'équivalence vers soi-même devient un test de l'API ; le constat se fait à T2, test rouge d'abord, et s'écrit au Dev
Agent Record.
Un test SQL direct (`#[sqlx::test]` sur le squash) établit, pour chaque contrainte des AC-2 et AC-3, qu'une ligne qui
la viole est refusée (genre inconnu, aucune méthode, `deductible_pct` à 100.01, code en double dans une société — **y compris à la casse et au remplissage près** (`vn` contre `VN`) — et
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

et : `form_box` `NULL` n'est admis que pour `sale` (première ligne du tableau) ; le chiffre `383` des acquisitions
n'est pas dans la liste de `form_box` de la conception (§ 1.1, où les 38x se déduisent du taux) : il est fixé ici parce
que le portail ne garde qu'une ligne 383 (conception § 5), lecture à confirmer (Q-1-2) ; `deductible_pct` différent
de 100 n'est admis que pour `purchase` et `acquisition` ; la catégorie `exempt` est
**refusée** comme `rate_category` (un régime à 0 % se dit par le genre et le chiffre, jamais par une catégorie de taux
nulle : C-1-4, #394). Tests unitaires purs, un par ligne du tableau et par refus.

**AC-5 — Entités et dépôt (`kesh-db`).** `crates/kesh-db/src/entities/vat_code.rs` (`VatCode`, `VatCodeEquivalence`,
sans `Serialize`, comme `VatRate`, `entities/vat_rate.rs:22-28`) et `crates/kesh-db/src/repositories/vat_codes.rs` :
`list_by_company` (actifs seuls ou tous), `find_by_id_for_company`, `create_in_tx`, `update_in_tx` (verrou optimiste
→ `DbError::OptimisticLockConflict`), `delete_in_tx`, `replace_equivalences_in_tx`, `references_of_in_tx` (les
emplois d'un code), toutes scopées `company_id`. **Garde de l'inventaire des emplois** : un test lit
`information_schema.KEY_COLUMN_USAGE` (toutes les clés étrangères dont `REFERENCED_TABLE_NAME = 'vat_codes'`, **avec
`TABLE_SCHEMA = DATABASE()`** comme `backup.rs:669` : le serveur de test porte les bases éphémères d'autres stories,
dont celles de tva1-4 qui ajoutent des clés vers `vat_codes`) et
exige que chacune figure soit dans la liste close que lit `references_of_in_tx` — aujourd'hui la seule
`vat_code_equivalences.equivalent_code_id` —, soit dans une seconde liste close, écrite à la main, des clés qui ne
sont pas des emplois — aujourd'hui la seule `vat_code_equivalences.code_id` (source, en `CASCADE`) ; une clé neuve
qui ne figure dans aucune des deux fait rougir le test. Les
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
| `205` | sale | 205 | normal | les trois | prestation exclue pour laquelle il a été opté (option, art. 22 LTVA), imposée au taux normal (catégorie à confirmer, C-1-27) |
| `221` | sale | 221 | — | les trois | prestation fournie à l'étranger (`suppliesAbroad`, `droit-tva.md` § 9.2 ; base légale à confirmer, C-1-27) |
| `225` | sale | 225 | — | les trois | transfert selon la procédure de déclaration (`transferNotificationProcedure`, `droit-tva.md` § 9.2 ; base légale à confirmer, C-1-27) |
| `280` | sale | 280 | — | les trois | divers (`variousDeduction`, `droit-tva.md` § 9.2 ; contenu à confirmer, C-1-27) |
| `900` | outside | 900 | — | les trois | subventions et autres contributions des pouvoirs publics |
| `910` | outside | 910 | — | les trois | dons, dividendes, dédommagements et autres hors champ |
| `400N`, `400R`, `400S` | purchase | 400 | normal / reduced / special | effective | impôt préalable sur le matériel et les prestations |
| `405N`, `405R`, `405S` | purchase | 405 | normal / reduced / special | effective | impôt préalable sur les investissements et autres charges d'exploitation |
| `383` | acquisition | 383 | normal | les trois | impôt sur les acquisitions (art. 45 LTVA) |
| `410` | correction | 410 | — | effective | dégrèvement ultérieur de l'impôt préalable |
| `415` | correction | 415 | — | les trois | corrections de l'impôt préalable (double affectation, part privée) |
| `420` | correction | 420 | — | effective | réductions de la déduction de l'impôt préalable (subventions, art. 33) |

Vingt et un codes, `deductible_pct` 100, aucune équivalence (les équivalences vers les codes d'activité TDFN naissent en
TVA-6). Les méthodes marquées « les trois » relèvent d'une lecture du droit à confirmer (Question produit Q-1-2) : elles
sont des données, modifiables par l'utilisateur, et non une contrainte du schéma. **Couverture du formulaire** (C-1-27) :
la conception étant générique, le jeu porte au moins un code pour **chaque** chiffre de `form_box` qu'énumère son § 1.1
— 205, 220, 221, 225, 230, 280, 400, 405, 410, 415, 420, 900, 910 —, à l'exception de 200, total du chiffre d'affaires
que le rapport calcule (conception § 3.1) et qu'aucune ligne ne porte ; s'y ajoute 383 (AC-4). Un test de `kesh-core`
le constate : l'ensemble des `form_box` de `JEU_SUISSE` égale cette liste écrite (treize chiffres et 383), dans les deux
sens. Les libellés et les genres des codes `205`, `221`, `225` et `280` suivent l'objet des chiffres de l'eCH-0217
(`droit-tva.md` § 9.2) ; ce que ce relevé ne dit pas (base légale, catégorie du `205`) est marqué « à confirmer ».

**AC-7 — Taux 2018-2023.** Le jeu installe aussi, en catégories datées, les taux du 2018-01-01 (inclus) au
2024-01-01 (exclu), **dans cet ordre** (celui de `DEFAULT_SWISS_RATES`, `vat_rates.rs:281-286`) : `normal` 7.70,
`special` 3.70, `reduced` 2.50 et `exempt` 0.00. **Libellés** : trois clés **neuves**, `product-vat-normal-2018`,
`product-vat-special-2018`, `product-vat-reduced-2018` (texte fr-CH « 7,70 % — Taux normal (2018-2023) »,
« 3,70 % — Hébergement (2018-2023) », « 2,50 % — Taux réduit (2018-2023) », et leurs traductions), et
`product-vat-exempt` pour le 0 % (son texte, « 0,00 % — Exonéré », ne porte que le taux, juste à toute date) ; **pas**
les clés des taux 2024 : leur texte porte le taux en vigueur (`product-vat-normal = 8,10 % — Taux normal`,
`fr-CH/messages.ftl:600`), si bien qu'un taux de 7.70 s'afficherait « 8,10 % » dans l'écran des taux (vue historique,
`settings/vat-rates/+page.svelte:63`, qui traduit `label`) et, dès tva1-2 (`?date=`), dans les listes de taux des
documents datés d'avant 2024 (C-1-23). Les
quatre taux sont une **constante de `kesh-core`**, `TAUX_SUISSES_2018_2023` (à côté de `JEU_SUISSE`, module
`accounting/vat_codes.rs` : catégorie, clé de libellé, taux en centièmes de pour-cent, `valid_from`, `valid_to`), que
lisent l'installation et le test G1 adapté par tva1-1b (`vat_rates.rs:387-421`, `kesh-db`, qui dépend de `kesh-core`).
`exempt` 0.00 est installé aussi (C-1-16) : les documents choisissent encore un taux jusqu'à TVA-5, et la catégorie
`exempt` n'est aujourd'hui valide que dès le 2024-01-01 (`seed_default_swiss_rates_in_tx`, `vat_rates.rs:310`) ;
sans elle, une fois le taux contrôlé à la date du document (tva1-2), toute facture, tout avoir à 0 % daté de 2018 à
2023 serait refusé. Un taux n'est pas inséré
si un taux **actif** de sa catégorie chevauche déjà la période (`has_overlap_in_category`, `vat_rates.rs:140`, sous le
verrou de société) ou si la clé `(company_id, rate, valid_from)` existe : il est alors **signalé** dans le compte
rendu, jamais modifié.

**AC-8 — Installation idempotente.** `vat_codes::install_swiss_set_in_tx(tx, company_id)` prend **lui-même** le
verrou de société (`acquire_company_sentinel_lock`, sans effet s'il est déjà tenu dans la transaction), lit les taux
existants de la société, puis insère par un `INSERT` **simple** les codes absents — l'absence d'un code se décide **par
la base** (`SELECT 1 … WHERE company_id = ? AND code = ?`, donc selon la collation de l'AC-2 : un code `vn` saisi par
l'utilisateur compte comme `VN` présent et le jeu ne le réinsère pas ; un `INSERT` qui se heurterait à la clé unique
ferait échouer l'installation entière) — et les taux de l'AC-7 absents — **pas** d'`INSERT IGNORE`, qui, sous MariaDB, change aussi un refus de `CHECK` ou de
clé étrangère en avertissement et sauterait la ligne en silence ; une erreur remonte et annule la transaction. Il **ne modifie aucun code ni taux existant** (un code
`VN` modifié par l'utilisateur reste tel quel), et rend un compte rendu **détaillé**, qu'affiche l'écran de tva1-1b (« ignorés et pourquoi ») :
`{ codesInstalled: [code], codesSkipped: [code], ratesInstalled: [{ category, validFrom }], ratesSkipped: [{ category,
validFrom, reason }] }`, `reason` valant `exists` (la clé `(company_id, rate, valid_from)` est prise — c'est le cas
d'un taux du jeu déjà installé, contrôlé **en premier**) ou, à défaut, `overlap` (un taux actif de la catégorie
chevauche la période) ; ni `companyId` ni identifiant interne. Un second appel n'insère rien (les
listes d'installés sont vides, celles d'ignorés disent tout, les taux en `exists`). Tests : base vide ; second appel ; code `VN`
préexistant modifié (libellé et catégorie gardés) ; code `vn` préexistant (compté présent, aucune erreur, `VN` non
réinsérée) ; taux `normal` personnalisé qui chevauche 2020 (taux 2018 non
inséré, signalé `overlap`, aucun chevauchement créé).

**AC-9 — À l'onboarding.** La finalisation de l'onboarding (chemin B, `routes/onboarding.rs:1195-1212`, après
`seed_default_swiss_rates_in_tx` et **avant** `audit_finalize_seed`, `:1212`, pour que la séquence des verrous dite
ci-dessous — `vat_codes` avant `audit_log` — soit la réelle) et la société de démonstration (chemin A, `kesh-seed`, `lib.rs:429`, juste après
`seed_default_swiss_rates_in_tx`) installent le jeu dans **la même transaction** ; un échec annule tout (rollback,
patron existant). Les deux chemins écrivent, dans cette transaction, **une** entrée d'audit
`vat_code.swiss_set_installed` (entité `vat_code`, `entity_id` « aucun » comme `installation.demo_seeded`) qui porte
le compte rendu, **en clés snake_case** (`codes_installed`, `codes_skipped`, `rates_installed`, `rates_skipped`,
convention des entrées neuves, `onboarding.rs:1440`), non en camelCase comme la réponse de la route ; les taux 2018-2023 insérés y figurent (aucune entrée `vat_rate.created` de plus, choix C-1-13).
**Quand l'entrée s'écrit** (C-1-19) : seulement si le compte rendu porte au moins un code ou un taux **installé**
(patron de `vat_rate.created`, que `finalize` n'écrit que pour un taux réellement inséré, `onboarding.rs:1201`) :
un second `finalize`, ou un second appel de la route de l'AC-10, n'écrit rien à l'audit. **Un seul écrivain** : la
fonction `vat_codes::trace_swiss_set_in_tx(tx, user_id, api_key_id, &compte_rendu)` (`kesh-db`), qui compose l'entrée par
`NewAuditLogEntry::for_actor` (attribution juste à la clé d'API, #431) et que les trois sites appellent (`finalize`,
`seed_demo`, la route) ; l'action n'est ainsi écrite qu'une fois en littéral, ce que lit `audit_label_registry.rs`.
**Ordre des verrous** : dans `install_swiss_set_in_tx`, `vat_codes` puis `vat_rates`, après les verrous existants de chaque chemin (la société est
déjà tenue : `finalize` la verrouille, `seed_demo` la modifie par `clear_stub_in_tx`) ; la séquence **réelle** de `finalize` et de
`seed_demo` est donc `… → vat_rates` (les quatre taux de 2024, déjà insérés) `→ vat_codes → vat_rates` (2018-2023) `→ audit_log`, et c'est elle que
disent le Pattern 5 et le doc-comment ; l'interblocage entre chemins est exclu par le verrou de société que chacun tient jusqu'à la fin de sa transaction (C-1-26) ; elle est écrite au
Pattern 5 de `docs/MULTI-TENANT-SCOPING-PATTERNS.md` (lignes de `POST /onboarding/finalize`, `:334` — qui ne nomme
aujourd'hui ni `vat_rates` ni `audit_log` et finit par `→ bank_accounts → fiscal_years` : la séquence
`→ vat_rates → vat_codes → vat_rates → audit_log` s'y insère entre `bank_accounts` et `fiscal_years` —, et de
`kesh_seed::seed_demo`, `:342`, où `vat_codes → vat_rates` s'insère entre `vat_rates` et `audit_log`, plus une ligne neuve pour les mutations de `/vat-codes` : `companies` → `vat_codes` →
`vat_code_equivalences` → `vat_rates` → `audit_log`) et au doc-comment de `final_body` (`kesh-seed/src/lib.rs:381-386`).
Ordre de l'audit : au chemin B, juste après les entrées de `audit_finalize_seed` (`onboarding.rs:1414`, donc avant `fiscal_year.created`) ; au chemin A, juste
avant `installation.demo_seeded` (`kesh-seed/src/lib.rs:437`), dont le détail `vat_rates_created` reste celui de
`seed_default_swiss_rates_in_tx` (4). **Le test de la finalisation `production_path`** (`onboarding_audit_e2e.rs:431-435`) compare les détails des `vat_rate.created` (quatre) à `vat_rate_rows_json`, qui relit **toutes** les lignes de `vat_rates` de la société (`ORDER BY id`, `:483-497`) : avec les taux 2018-2023 la base en porte huit, et `assert_eq!(rates, vat_rate_rows_json(…))` rougit — le montage de `vat_rate_rows_json` se borne aux quatre premières lignes (`ORDER BY id LIMIT 4`, les taux de 2024, que seul le seed de 2024 trace) ou compare aux huit en ajoutant les quatre de 2018-2023 à la liste attendue ; le choix se déclare au Dev Agent Record. Le test d'annulation de la dernière transaction (`assert_last_transaction_wrote_nothing`, `:1608-1620`) gagne `count_for_company(pool, "vat_codes", company_id) == 0`, de même que le test d'atomicité de la dernière transaction de la démonstration (`seed_demo_last_transaction_is_atomic`, `:1422-1460`, assertion `vat_rates` à 0 de `:1456`) ; ce test gagne une troisième variante dont le déclencheur sélectif (`selective_trigger`, `:1408`) fait échouer `vat_code.swiss_set_installed` (aucun code, aucun taux 2018-2023, aucune entrée), et le doc-comment de sa variante `installation.demo_seeded` (`:1491-1492`, « la PREMIÈRE écriture ») se corrige : l'entrée de l'installation la précède désormais. Les séquences d'audit attendues des tests d'onboarding sont mises à jour **d'abord**
(rouge constaté), **site par site** : `crates/kesh-api/tests/onboarding_audit_e2e.rs` — la séquence de finalisation
`expected_path` (`:279-282`, l'entrée suit les quatre `vat_rate.created`, avant `fiscal_year.created`), **le test 4
`finalize_traces_only_what_it_inserted`** (`:574-580`, où deux `vat_rate.created` précèdent l'entrée, puis
`fiscal_year.created`), et, côté démonstration, `seed_demo_writes_its_synthesis_then_the_step` (`:1339`), le rejeu sur interblocage `seed_demo_last_transaction_is_replayed_on_deadlock` (`:1759`, `expected = before + [demo_seeded, step_completed]` : l'entrée `vat_code.swiss_set_installed` s'insère avant `installation.demo_seeded` ; le déclencheur du test ne vise que cette dernière action, le rejeu reste prouvé) et sa variante
par clé d'API (`:1522`), où `vat_code.swiss_set_installed` **précède** `installation.demo_seeded` — dans cette
variante, le décompte des entrées après le marqueur, `assert_eq!(rows.len(), 2)` (`:1533`), passe à **3**, chacune
attribuée à la clé (`actor_type = 'api_key'`, ce que la composition par `for_actor` garantit) ; `expected_demo_details`
reste inchangée (`vat_rates_created` ne compte que les taux de 2024, 4) — **et**
`crates/kesh-api/tests/onboarding_path_b_e2e.rs` (séquences `:495-498` et `:866-869`, où `vat_code.swiss_set_installed`
suit les quatre `vat_rate.created` ; la fenêtre `&actions[actions.len() - 7..]` de `:863` passe à `- 8`, son tableau de
sept actions à huit). `grep -rn 'actions_after\|audit_sequence\|"vat_rate.created"' crates/kesh-api/tests` repère les
sites, chacun est trié et le tri déclaré au Dev Agent Record. La fixture du serveur MCP (`kesh-seed/src/pieges.rs:409`, `societe_complete`) n'est
**pas** une démonstration et n'installe pas le jeu (C-1-12, précisé). Les tests qui comptent ou énumèrent les taux d'une société
passée par `finalize` ou `seed_demo` passent de 4 à 8 et comptent les codes (21) :
`crates/kesh-api/tests/onboarding_audit_e2e.rs:1399` et `:1765` ; `fiscal_years_e2e.rs:1472` (`COUNT(*) FROM vat_rates`,
4 → 8 ; la liste `GET /vat-rates` du même test, `:1485`, **reste à 4** : les taux 2018-2023 sont échus, AC-12) ;
`onboarding_path_b_e2e.rs:420-442` (catégories lues `ORDER BY id` : les quatre de 2024, puis les quatre de 2018-2023).
⚠️ Le `grep -rn '"vat_rates", 4'` ne trouve **pas** ces trois derniers sites (SQL en ligne, tableaux de catégories) : le
repérage se fait par `grep -rn 'FROM vat_rates\|vat_rate.created\|"vat_rates"' crates/*/tests` et chaque occurrence est
triée — société venue de `finalize`/`seed_demo` (à mettre à jour) ou de `seed_accounting_company` / `seed_default_swiss_rates`
seuls (inchangée, ex. `vat_rates_e2e.rs:128-240`) — et le tri est déclaré au Dev Agent Record. ⚠️ Les
préréglages de test (`kesh-api/src/routes/test_endpoints.rs:205-232`, donc les E2E) et 129 fichiers de tests
montent leur société par `kesh_db::test_fixtures::seed_accounting_company` (`test_fixtures.rs:103`, taux en SQL direct
`:203` et `:357`), qui **n'installe pas** le jeu (C-1-18) : `test_endpoints_e2e.rs:206` et `:310` et
`exports_global_e2e.rs:1094` restent à 4 ; un test (ou l'E2E de tva1-1b) qui veut des codes appelle l'installation. **Aucune migration n'installe le
jeu** pour les sociétés existantes : elles passent par l'action de l'AC-10.

### API

**AC-10 — Routes `/api/v1/vat-codes`.**

| Route | Rôle | Effet |
|---|---|---|
| `GET /vat-codes` | tout rôle authentifié, clés d'API comprises | codes actifs ; `?includeInactive=true` : tous. Tri par genre dans l'ordre de déclaration de `VatCodeKind` (`sale`, `purchase`, `acquisition`, `outside`, `correction`), puis par `code` (ordre des octets, **en Rust** : l'`ORDER BY` de la base suit la collation insensible à la casse, AC-2). Chaque code porte ses `equivalences` |
| `POST /vat-codes` | Administrateur | crée ; `201` |
| `PUT /vat-codes/{id}` | Administrateur | remplace `code`, `label`, `kind`, `formBox`, `rateCategory`, `methods`, `deductiblePct`, `active`, `equivalences`, avec `version` |
| `DELETE /vat-codes/{id}` | Administrateur | supprime un code **sans emploi** ; corps `{ version }` ; `204` (patron de `delete_dunning_level` pour le statut et le corps ; son `Json<…>` nu non : extracteur de l'AC-11) |
| `POST /vat-codes/swiss-set` | Administrateur | installe le jeu suisse (AC-8) ; `200` et le compte rendu |

Représentation JSON en camelCase : `id`, `code`, `label`, `kind`, `formBox`, `rateCategory`, `methods` (tableau de
chaînes, non vide), `deductiblePct` (chaîne décimale), `active`, `version`, `inUse` (booléen), `equivalences`
(`[{ method, equivalentCodeId }]`) ; jamais `companyId`. Les mutations sont montées dans `admin_routes`
(`lib.rs:332-361`, à côté de `/vat-rates`), donc fermées aux clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`) ; le `GET`
avec les lectures (`lib.rs:1314`). Toute mutation exige l'onboarding terminé (`assert_onboarding_complete`,
`routes/vat.rs:199-204`, fonction privée, déjà copiée dans `bank_accounts.rs:377` : la rendre `pub(crate)` et l'appeler,
plutôt qu'en écrire une troisième copie — DRY ; la copie de `bank_accounts.rs` reste, hors périmètre), prend le verrou de société (`acquire_company_sentinel_lock`) et écrit son audit dans la même
transaction : `vat_code.created`, `vat_code.updated` (avant / après), `vat_code.deleted`,
`vat_code.swiss_set_installed` (par la fonction commune de l'AC-9, et seulement si le compte rendu porte un code ou un
taux installé : un second appel rend son compte rendu et n'écrit rien).

**AC-11 — Refus.** `400 VALIDATION_ERROR` qui nomme le champ : code vide (après `trim`, AC-2) ou de plus de 16 caractères, libellé vide ou
de plus de 128, genre inconnu, `methods` vide ou valeur inconnue, toute règle de `valider_code` (AC-4), catégorie
`rateCategory` qu'aucun taux de la société ne porte (`vat_rates`, actif ou non), `deductiblePct` hors de 0 à 100 ou à
plus de deux décimales. **Extracteur** (C-1-25) : les corps de `POST`, `PUT` et `DELETE` se lisent par un extracteur
déclaré par `impl_validation_extractor!` (`crates/kesh-api/src/extractors.rs:18`, patron
`routes/exchange_rates.rs:96`), **non** par un `Json<…>` nu comme `routes/vat.rs:296` : celui-ci rend le `422` d'Axum
en texte sur un corps illisible, un champ manquant ou d'un autre type. Et pour que le `400` **nomme le champ**, `kind`,
chaque valeur de `methods`, `equivalences[].method` et `deductiblePct` se reçoivent en **chaîne** (`String`) et
s'analysent dans le handler (`FromStr` de l'AC-4, analyse décimale) : un `VatCodeKind` ou un `Decimal` désérialisé par
serde ne rendrait, même par l'extracteur, que le message générique « corps JSON malformé ». Tests : genre inconnu,
méthode inconnue, `deductiblePct` illisible → `400 VALIDATION_ERROR` en JSON, message qui nomme le champ ; corps
illisible et `DELETE` sans corps → `400 VALIDATION_ERROR`. `409 VAT_CODE_DUPLICATE` : code déjà pris dans la société. `409 OPTIMISTIC_LOCK_CONFLICT`
(code existant de l'API) sur `version` périmée. **Règle des codes employés** (conception § 1.1 : « un code employé ne
se supprime pas ; il se désactive ») : `DELETE` d'un code employé → `409 VAT_CODE_IN_USE` ; `PUT` qui change `kind`,
`formBox`, `rateCategory` ou `methods` d'un code employé → `409 VAT_CODE_IN_USE` (le code, le libellé, `deductiblePct`,
`active` et les équivalences restent modifiables). À ce stade, le seul emploi possible est d'être la **cible d'une
équivalence** ; la règle et ses tests sont posés maintenant, et l'AC-5 fait rougir la garde dès qu'un emploi neuf
apparaît. **Équivalences** : une par méthode au plus ; une équivalence pour une méthode où le code est déjà valide est
refusée ; le code cible doit être de la même société, actif, et valide pour cette méthode ; refus en `400` qui nomme
l'entrée. Désactiver un code cible d'une équivalence active est admis (l'équivalence reste ; la proposition de tva1-4
l'ignorera, à écrire dans sa fiche). `methods` qui répète une valeur → `400`. **Multi-société** : `PUT` et `DELETE`
d'un code d'une autre société → `404` (comme un id inexistant), sans rien modifier ni tracer ; `GET` ne rend jamais
le code d'une autre société ; une équivalence vers le code d'une autre société → `400` ; `POST /vat-codes/swiss-set`
n'écrit que dans la société de l'appelant. Tests à deux sociétés dans `vat_codes_e2e.rs` (patron
`idor_multi_tenant_e2e.rs`).

**AC-12 — `GET /vat-rates` : sans taux échu par défaut, à une date sur demande.** Sans paramètre, la liste exclut
les taux dont `valid_to` est passée (`valid_to <= aujourd'hui`, horloge de Zurich, `state.horloge.aujourd_hui()`) ;
**`?date=AAAA-MM-JJ`** (neuf, additif) rend les taux actifs valides à cette date
(`valid_from <= date < valid_to`, prédicat de `find_for_category_at_date`, `vat_rates.rs:89-108`) ; `?history=true`
est inchangé ; `date` avec `history=true` → `400` (`history=false` est sans effet, comme aujourd'hui). Le champ
`date` de `ListVatRatesQuery` (`routes/vat.rs:41`) est un `Option<NaiveDate>` **borné** comme toute date reçue :
`#[serde(default, deserialize_with = "crate::dates_recues::date_opt")]` (classe C d'un `Query`, 400 en texte,
`dates_recues.rs`), sans quoi la garde `crates/kesh-api/tests/dates_recues_garde.rs` rougit ; et une ligne
`champ_requete!(q_taux_tva_date, "/api/v1/vat-rates", "date", CRequete, …)` s'ajoute à
`crates/kesh-api/tests/dates_bornes_e2e.rs` (patron `:667-809`, les quatre années hors plage refusées, témoin valide
admis). Sans le filtre par défaut, les taux 2018-2023 de l'AC-7
paraîtraient dans toutes les listes déroulantes de taux (factures, articles, factures fournisseur, assistant d'achat :
`list_active_for_company`, `vat_rates.rs:49-60`, et `distinctVatRates`).
⚠️ **Ce que le filtre casse, et qui le répare** : un document daté d'avant le 2024-01-01 (facture, avoir, facture
fournisseur, écriture de l'assistant d'achat) ne trouve plus son taux dans la liste ; l'écran de facture refuse même
un brouillon qui le porte (« taux désactivé », `frontend/src/lib/components/invoices/InvoiceForm.svelte:265-274`,
`:710-720`). Une société qui a déjà saisi ses taux
7.7 / 2.5 / 3.7 avec une date de fin les perd des listes de la même façon. Les formulaires doivent donc demander les
taux **à la date du document** (`?date=`) : c'est le complément frontend du contrôle à la date, confié à **tva1-2**
(C-1-17, à recopier dans sa fiche) ; les articles, sans date, gardent la liste par défaut. Tests : par défaut, un
taux échu absent et un taux futur présent ; `?date=2023-06-30` rend 7.70, 2.50, 3.70 et 0.00 et non 8.10 ;
`?date=` mal formé ou hors de 1000 à 9999 → `400`. ⚠️ Changement de contrat de l'API, écrit aux notes de version (Question produit Q-1-3).
La **validation** d'une facture à 7.7 % datée de 2026 reste acceptée par `verify_vat_rates_against_db`
(`routes/vat.rs:79`, sans date) jusqu'à tva1-2 (#395), qui part dans la même release : **tva1-1 ne se publie pas sans
tva1-2**.


### Sauvegarde, export, garde-fous de migration

**AC-13 — Inventaire du `.keshbackup`.** `vat_code_equivalences` puis `vat_codes` entrent dans `TABLES_TO_TRUNCATE`
(`crates/kesh-db/src/backup.rs:46-134`), juste avant `vat_rates` (`:125`), enfants de `companies` ;
`backup_inventory_matches_schema` reste vert. Les deux tables entrent dans `ABSENCES_ADMISES_EPIC_37`
(`backup.rs:170-234`) avec la version de la migration : une sauvegarde 0.23.0, qui ne les porte pas, **se réimporte**
et laisse les deux tables vides (C-1-7) ; `post_restore::creates_application_table`
(`post_restore.rs:992-1012`) les ignore donc et la fenêtre d'import ne bouge pas. La remise à zéro les vide
(dérivé, `reset_cleared_tables`) ; le test de la remise à zéro d'une démonstration
(`onboarding_audit_e2e.rs:2068-2135`) tient une **liste close** des tables vides avant la remise à zéro
(`EMPTY_BEFORE_RESET`) et une liste des tables qui doivent être peuplées (`:2101-2118`) : `vat_codes` entre à la seconde (le
seed de démonstration la peuple, AC-9), `vat_code_equivalences` à la première (le jeu n'a aucune équivalence), sauf si
le montage en pose une — rouge constaté d'abord. Le commentaire de `global.rs:172` (« les 45 tables ») se recompte, et **le compte codé en dur de l'export
d'installation** aussi : `crates/kesh-api/tests/admin_full_export_e2e.rs:280-283`
(`assert_eq!(data_count, 45, "45 fichiers data/<table>.ndjson …")`) passe à **47**, son message nommant les deux tables
qui entrent (`+vat_codes`, `+vat_code_equivalences`) ; le total de `TABLES_TO_TRUNCATE` est de 45 aujourd'hui
(recompté à la source). Le repérage se fait par `grep -rnE '\b45\b' crates/kesh-api/tests/admin_full_*.rs` et chaque
occurrence est triée.
La liste littérale `TABLES_EN_ATTENTE` de `crates/kesh-api/src/pre_upgrade_backup/tests.rs:53` (les tables
applicatives absentes de la base partielle, montée jusqu'à `20261027000001` exclue, d'où l'inventaire de départ
`inventaire_de_depart`) reçoit `vat_code_equivalences` et `vat_codes` (précédent : `exchange_rates`, Story 37-2) ;
sans elles, l'inventaire de départ les attend dans une base qui ne les porte pas, et les tests de la sauvegarde
d'avant migration rougissent. Tests : aller-retour export → import d'une société portant codes et équivalence,
identiques ; import d'une sauvegarde sans les deux tables, accepté, tables vides. Rien ne réinstalle le jeu après un
tel import : la société le réinstalle par `POST /vat-codes/swiss-set` (écrit aux notes de version).

**AC-14 — Export CSV global.** `vat_codes` et `vat_code_equivalences` entrent dans la liste des tables exportées
(`TABLES_EXPORTEES`, `crates/kesh-api/src/exports/global.rs:118-159`), scopées à la société (les équivalences par
jointure sur leur code), avec leur lecture et leurs entrées de fichier dans `build_global_export` (`global.rs:404`, `:557`, patron `exchange_rates`) et leurs sérialiseurs dans `exports/csv_tables.rs` (patron `serialize_vat_rates_csv`,
`:880-918`, et le tableau d'en-têtes du test de colonnes, `:2849-2918`, que la garde contre le registre oblige à compléter) : ce sont des données comptables qu'un autre logiciel doit relire avec les lignes
codées (C-1-8). Tests touchés, à mettre à jour d'abord : la liste des fichiers et les décomptes de
`crates/kesh-api/tests/exports_global_e2e.rs` (`:1094` et voisins : 0 code pour une société de
`seed_accounting_company`, C-1-18), et `export_global_chaque_colonne_decimal_a_l_echelle_du_schema` (`:2461`), qui
rougit sur la colonne `DECIMAL` neuve `deductible_pct` : une ligne `vat_codes` y est posée (genre `purchase`,
`deductible_pct` à la valeur `v2`, `1.12`, sans quoi la garde « aucune ligne ne porte la valeur posée » rougit), et ses
décomptes écrits à la main sont **recomptés** aux trois sites — le n-uplet `(38, 25, 10, 3)` (`:2738`) passe à
`(39, 25, 11, 3)`, `assert_eq!(verifiees, 38)` (`:2806`) à 39, et le doc-comment (`:2445`, « 38 colonnes : 25 à quatre
décimales, 10 à deux, 3 à dix »). **En-têtes CSV** : la garde de colonnes de `csv_tables.rs` (`:2802-2813`) lit les
colonnes du squash et exige que chacune figure à l'en-tête sous **son nom de colonne** (ou à `COLONNES_HORS_EXPORT`,
avec un motif) : `vat_codes.csv` porte donc les trois booléens `valid_effective`, `valid_net_tax_rate`,
`valid_flat_rate` (non un champ `methods`), `company_id`, `form_box`, `rate_category`, `deductible_pct`, etc. ;
`vat_code_equivalences.csv` porte `id`, `code_id`, `method`, `equivalent_code_id`.
**Manuel** : la liste des fichiers de l'export global du manuel utilisateur (`docs/manual/fr/user-manual.tex:5378-5380`,
item *Paramètres et traçabilité*, qui nomme `vat_rates.csv` et `exchange_rates.csv`) nomme les deux fichiers neufs,
dans le `.tex` seul (aucune garde ne relie cette liste à `TABLES_EXPORTEES` : la relecture se fait à la revue, au PDF
régénéré à la release, `pdftotext … | tr '\n' ' '`). **Le nombre de tables de l'export global** est écrit à
cinq endroits qui passent de **31 à 33** (recompté à la source : `TABLES_EXPORTEES` porte 31 noms, `global.rs:118-159`) :
le manuel utilisateur (`user-manual.tex:5362`, « Les trente et une tables » → « Les trente-trois tables », même
fichier que la liste ci-dessus) et la clé `export-global-content-includes` des **quatre** catalogues
(`fr-CH/messages.ftl:2733`, `de-CH`, `it-CH` et `en-CH` `:2639`, « 31 tables » / « 31 Tabellen » / « 31 tabelle »), dont
l'énumération gagne « codes TVA » (et leurs équivalences) à côté de « taux de TVA » ; précédent : Story 37-2, qui a porté
30 à 31 aux mêmes sites (rétrospective de l'Epic 37, relevé 3). Le **repli Svelte** de cette clé
(`frontend/src/routes/(app)/export/+page.svelte:76`, même texte) est un fichier du frontend : il va à **tva1-1b**
(AC-2), qui touche déjà ce module (C-1-28) ; aucun test ne relit ce nombre (`grep` du jeton `31 tables`, constaté à la
validation P8), `grep -rnE '\b31 (tables|tabelle|Tabellen)|trente et une tables'` le repère. Un `31` qui subsisterait
après la story est un défaut.

**AC-15 — Garde-fous P5 à P8 et schéma de test.**
- P5 : ligne au tableau de `docs/migrations-idempotence-audit.md` (verdict `tracked-by-sqlx` : deux `CREATE TABLE` sans
  `IF NOT EXISTS`, une re-exécution hors sqlx échouerait en erreur 1050 ; patron de la ligne `exchange_rates`),
  compteurs **recomptés** : en-tête `## Table d'audit (100 migrations)` et ligne `Total` (99 → 100, « + 1 Story
  tva1-1a »), partition recomptée depuis le tableau ;
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté, chaque site inspecté et déclaré au Dev
  Agent Record (à la fiche : `kesh-api/tests/sauvegarde_avant_migration.rs:28,43`,
  `kesh-api/src/pre_upgrade_backup/tests.rs:187,194,509`, `kesh-db/tests/grouped_settlements.rs:1304` et les tests
  `kesh-db/tests/*_backfill.rs`, résolus par version via `migrations_before`) ; **et surtout**
  `kesh-db/tests/migrations_upgrade_path.rs`, couplage positionnel assumé : `assert_eq!(total, 99)` (`:140-144`)
  passe à 100 avec sa ligne de généalogie (`:139`), et la fenêtre `total - 65` (`:238`, `:245-248`) passe à 66 pour
  garder la frontière à la 35ᵉ migration (100 − 66 = 34), commentaires compris — **tous** les sites qui écrivent ces
  nombres : le message de `apply_migrations_up_to` (`:49-54`, « `total - 65` », « `total == 99` »), son doc-comment
  (`:68-69`, « `total - 65` », « les **65** dernières »), les commentaires de l'étape 1 (`:146`, `:161`) et la
  généalogie de la fenêtre (ligne neuve après `:238`, « Story tva1-1a : 65 → 66 ») ; repérage `grep -nE '\b(65|99)\b'` sur le
  fichier, chaque occurrence triée (les généalogies historiques restent) ; les autres montages du fichier
  (`:660`, `:740`, `:921`, `:1194`, `:1209`, `:1387`, `:1805`, `:1811`, `:1835`, `:1877`, `:2175` et suivants) sont
  résolus par version (`migrations_before`) ; `kesh-api/src/pre_upgrade_backup/tests.rs` porte en outre la liste
  littérale `TABLES_EN_ATTENTE` (`:53`), à compléter (AC-13). tva1-3 et tva1-4 ajoutant chacune
  une migration, ces nombres se **recomptent** à chaque fusion dans l'epic ;
- P7 : la migration n'écrit aucune donnée ; `every_data_backfill_migration_is_triaged` reste vert **sans** entrée au
  registre ni à `EXEMPT_MIGRATIONS` ;
- P8 : la migration ne change plus après son premier passage dans une base persistante d'un autre agent ;
- schéma de test : `crates/kesh-db/test-schema/0001_schema_squash.sql` **régénéré par `scripts/regen-test-schema.sh`** (fichier généré, jamais édité à la main ; son en-tête « Équivalent des 99 migrations » passe à 100 par la régénération), `test_schema_guard.rs` vert ;
  la liste `expected` de `crates/kesh-db/tests/migrations_fresh_install.rs` (`:36-56`) reçoit les deux tables ;
- `crates/kesh-api/tests/audit_route_registry.rs` (à côté des lignes `:504-506`) et
  `crates/kesh-api/tests/admin_pat_denied_e2e.rs` (à côté des lignes `:71-73`) inscrivent les quatre routes
  mutantes (`Traced`, `SansEcritureAuJournal`), leurs compteurs recomptés — dont les assertions de partition de
  `the_registry_partition_is_what_the_story_declares` (167 routes de `lib.rs`, `:1210-1212`, et 171 au registre,
  `:1318-1324`, aujourd'hui ; +4 chacune, avec leur généalogie, et la ventilation `Traced` qu'il recompte) et
  `the_replay_partition_is_what_the_story_declares` (`:1718`, 33 `Rejouee` et 3 `Exemptee`, inchangés ;
  `sans_ecriture`, 135 à `:1739`, passe à **139** avec sa généalogie — les quatre routes neuves sont
  `SansEcritureAuJournal` —, l'égalité de `:1755` recomptant le total), et
  le nombre de constructeurs de méthode, 57 aujourd'hui, **61** avec les quatre, écrit en
  commentaire du bloc `admin_routes` (`lib.rs:328-329`) et au doc-comment de `admin_pat_denied_e2e.rs:46`, aux AC et au
  titre de `:808`, à greper (`\b57\b`) et à tenir égal au test (la liste `ADMIN_COUPLES` porte les couples) ;
- **manuel d'administration** : le test `le_manuel_dit_le_compte_du_registre` (`audit_route_registry.rs:1335-1370`) lit `docs/manual/fr/admin-manual.tex` (ligne 3703) et exige « *N* des *M* routes à verbe mutant » avec *N* = routes `Traced` et *M* = `LIB_ROUTES.len()`, puis « *N* + 4 + 4 = *M* » : « 159 des 167 » devient « **163 des 171** » et « 159 + 4 + 4 = 167 » « **163 + 4 + 4 = 171** » (les quatre routes neuves sont `Traced`), chacune exactement une fois. **tva1-1a met ces deux nombres à jour**, dans le `.tex` seul (aucun PDF commité, régénéré à la release) ; les nombres se **recomptent** à chaque fusion d'une story qui ajoute une route (tva1-3, tva1-4) ;


### #394, documentation de l'API, libellés du jeu

**AC-16 — Ce qui ferme #394.** #394 constate qu'une seule catégorie `exempt 0.00` recouvre l'exonéré (art. 23, droit
à déduction), l'exclu (art. 21, sans droit, correction art. 30) et le hors champ. Après cette story, les trois
régimes ont chacun leur code, distinct par le **genre** et le **chiffre** (`220`, `230`, `900`/`910`), et aucun code
ne peut se fonder sur la catégorie `exempt` (AC-4, AC-11). Un test d'intégration le constate sur une société neuve :
les trois codes existent, portent `rate_category` `NULL`, des chiffres distincts, et `POST /vat-codes` avec
`rateCategory: "exempt"` est refusé. ⚠️ **Limite écrite** : les documents (factures, articles, avoirs) choisissent
encore un **taux** et non un code jusqu'à TVA-5 (`400 VAT_CODE_REQUIRED` sur un 0 % sans code, conception § 9.2) ;
la catégorie `exempt` des taux reste en place pour eux. La PR de l'epic porte `closes #394` conformément à la
conception (§ 12) ; le commentaire de clôture dit cette limite (Question produit Q1).


**AC-17 — Documentation de l'API.** `docs/api-external.md` : ligne *Codes TVA* au tableau du § 7 (`:241`), note des
mutations réservées (patron de la note ¹, `:1587`), les codes TVA ajoutés à la liste des opérations d'administration
fermées aux clés du § 4 (`:82`, « création et modification des taux de TVA »), refus et codes d'erreur neufs
(`VAT_CODE_DUPLICATE`, `VAT_CODE_IN_USE`) au § 10, et `GET /vat-rates` : le filtre par défaut et le paramètre `date`
(AC-12) ; **l'export global** (`GET /exports/global.zip`, § 7 de la même page, ligne qui annonce `exchange_rates.csv`
`:1387`) gagne deux fichiers, `vat_codes.csv` et `vat_code_equivalences.csv` (AC-14). *(Volet API de l'AC-18 de la mère ; le test G1 et les manuels vont à tva1-1b : G1 ne lit
que les manuels, ce que tva1-1a ne modifie pas, donc il reste vert ici — à constater à l'étape 0.)*

**AC-18 — Libellés du jeu.** Les vingt et un codes du jeu (AC-6) portent un libellé en clé i18n `vat-code-std-…`
(C-1-5), et les trois taux non nuls de 2018-2023 les clés `product-vat-{normal,special,reduced}-2018` (AC-7, C-1-23) ;
ces vingt-quatre clés existent dans les quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
dans un bloc propre à la story (un bloc par epic, conflit résolu en gardant les deux côtés). Un test de `kesh-api`
(qui dépend de `kesh-core` et de `kesh-i18n` ; ni l'une ni l'autre ne dépend de l'autre, aucune dépendance neuve)
établit que chaque clé de libellé de `JEU_SUISSE` et de `TAUX_SUISSES_2018_2023` existe dans les quatre locales, et que
le texte de chaque clé de taux porte **son** taux, **dans la graphie de sa locale** — virgule en `fr-CH` et `it-CH`
(`7,70`, `3,70`, `2,50`, `0,00`), point en `de-CH` et `en-CH` (`7.70`, `3.70`, `2.50`, `0.00`), comme le font déjà les
clés des taux 2024 (`product-vat-normal = 8.10 % — Normalsatz`, `8.10% — Standard rate`, `de-CH/messages.ftl:606`,
`en-CH/messages.ftl:606`) ; le test tient donc une table `(locale, graphie)` et non une seule forme — ce qui refuse la
réutilisation d'une clé des taux 2024, dont le texte porte 8.10, 3.80 ou 2.60.
**Libellés d'audit** : l'entité `vat_code` et les quatre actions (`vat_code.created`, `vat_code.updated`,
`vat_code.deleted`, `vat_code.swiss_set_installed`) entrent dans `ENTITY_TYPES` et `ACTIONS`
(`crates/kesh-api/src/audit_labels.rs:24`, `:71`, listes triées), avec leurs clés `audit-log-entity-vat-code` et
`audit-log-action-vat-code-…` dans les quatre catalogues (patron `audit-log-action-vat-rate-created`,
`fr-CH/messages.ftl:3825`) ; la garde `crates/kesh-api/tests/audit_label_registry.rs` reste verte (elle rougit sinon,
dans les deux sens).
`npm run lint-i18n-ownership` reste vert ; si `sitesTotal` de `i18n-keys.test.ts` doit bouger, il est **recompté**
depuis la source (les messages de l'écran sont à tva1-1b).

**AC-19 — Non-régression des écrans de taux.** Les specs E2E existantes `vat-rates.spec.ts` et
`vat-rates-form.spec.ts` restent vertes (AC-12 : `GET /vat-rates` sans `history` ne rend plus les taux échus) ; c'est le
seul E2E de cette story, aucune spec neuve (l'écran et son E2E sont à tva1-1b). L'accès aux codes se vérifie par les
tests d'intégration de l'API (`vat_codes_e2e.rs`).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : relire au code chaque ligne citée par cette fiche (elles valent à `fb291efc2`) ; écart déclaré
  au Change Log, ligne lue citée.
- [x] **T1 — Domaine** (AC-4, AC-6) : tests de `valider_code`, du catalogue et de sa couverture des chiffres du formulaire, puis `kesh-core/src/accounting/vat_codes.rs`.
- [x] **T2 — Migration et schéma** (AC-1 à AC-3, AC-15) : tests de contraintes sur le squash (rouges : tables
  absentes), puis migration, squash, `migrations_fresh_install`, ligne d'audit et compteurs recomptés, P6 inspecté.
- [x] **T3 — Dépôt** (AC-5, AC-7, AC-8) : tests du dépôt, de la garde d'inventaire des emplois et de l'installation,
  puis `entities/vat_code.rs`, `repositories/vat_codes.rs`.
- [x] **T4 — Onboarding et démonstration** (AC-9) : tests de comptage et d'audit mis à jour d'abord, puis l'appel dans
  `finalize` et `kesh-seed`.
- [x] **T5 — API** (AC-10, AC-11, AC-12, AC-16) : tests d'intégration `crates/kesh-api/tests/vat_codes_e2e.rs` (CRUD,
  refus — en `400` JSON qui nomme le champ, par l'extracteur de l'AC-11 —, codes employés, équivalences, RBAC, clé d'API, multi-société, audit, idempotence de l'installation, #394,
  `GET /vat-rates` par défaut et `?date=`) et la ligne de `dates_bornes_e2e.rs` (rouges d'abord), puis
  `routes/vat_codes.rs`, montage dans `lib.rs`, registre d'audit et `admin_pat_denied_e2e`.
- [x] **T6 — Sauvegarde et export** (AC-13, AC-14) : tests d'aller-retour et d'import ancien, puis inventaire,
  absences admises, `TABLES_EN_ATTENTE` de la sauvegarde d'avant migration, export CSV.
- [x] **T7 — Libellés, documentation de l'API et manuels (compte du registre, fichiers de l'export)** (AC-17, AC-18) : test des clés ×4 et garde d'audit d'abord, puis
  le bloc de clés (jeu, taux 2018-2023 et audit), `audit_labels.rs`, `docs/api-external.md` et le Pattern 5 de
  `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, les deux nombres de `admin-manual.tex:3703` (AC-15), le nombre de tables
  (`:5362`) et les deux fichiers de l'export global à `user-manual.tex:5378-5380` (AC-14), et le texte
  `export-global-content-includes` des quatre catalogues (31 → 33, AC-14) ; `cargo nextest run -E
  'binary(textes_coherents)' -E 'binary(audit_route_registry)'` à la fin de la tâche : les gardes G4-bis, G4-ter (numéros de compte cités en exemple) et
  G26 (noms tiers) lisent les catalogues et `docs/api-external.md`, que la tâche modifie.
- [x] **T8 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), gate frontend
  (`lint-i18n-ownership`, tests, build — le frontend n'est pas modifié mais le catalogue l'est), E2E partiel des
  specs `vat-rates*` (AC-19) ; ne déclarer que ce qui a tourné, avec ses chiffres.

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
  (fichier neuf, pour ne pas alourdir `vat.rs` que tva1-2 modifie en parallèle), **sauf ses extracteurs** :
  `Json<CreateVatRateBody>` nu (`:296`, `:379`, `:466`) rend `422` sur un corps illisible ; les corps de
  `/vat-codes` passent par `impl_validation_extractor!` (AC-11, C-1-25).
- **Montage** : `crates/kesh-api/src/lib.rs:332-361` (bloc `admin_routes`, borné et compté par
  `admin_pat_denied_e2e`), `:1314` (lecture).
- **Onboarding** : `crates/kesh-api/src/routes/onboarding.rs:1195-1212` (taux dans la transaction de `finalize`),
  `audit_finalize_seed` (`:1414`).
- **Démonstration** : `crates/kesh-seed/src/lib.rs:429` (audit `installation.demo_seeded`, `:437`). La fixture MCP
  `crates/kesh-seed/src/pieges.rs:409` n'est pas une démonstration (AC-9).
- **Fixtures de test** : `crates/kesh-db/src/test_fixtures.rs:103` (`seed_accounting_company`, taux en SQL direct
  `:203`, `:357`), employée par `routes/test_endpoints.rs:205-232` et 129 fichiers de tests ; inchangée (C-1-18).
- **Sauvegarde** : `crates/kesh-db/src/backup.rs` — `TABLES_TO_TRUNCATE` (`:46-134`), `ABSENCES_ADMISES_EPIC_37`
  (`:170-234`, test de garde `absences_admises_epic_37_sont_gardees` `:1148-1200` : chaque entrée vient d'une migration ≥ `20261114000001` et la crée),
  `RESET_PRESERVED_TABLES` ; `post_restore.rs:992-1012` (`creates_application_table`).
- **Export global** : `crates/kesh-api/src/exports/global.rs:118-159` (`TABLES_EXPORTEES`), `TABLES_HORS_EXPORT` (`:175`).
- **Audit** : `crates/kesh-api/src/audit_labels.rs` (`ENTITY_TYPES` `:24`, `ACTIONS` `:71`), garde
  `crates/kesh-api/tests/audit_label_registry.rs`.
- **Patron de table de société récente avec CRUD** : `exchange_rates` (Story 37-2,
  `20261114000002_exchange_rates.sql`), inscrite partout où cette story inscrit ses tables (`grep -rn exchange_rates
  crates/kesh-db/src/backup.rs crates/kesh-api/src/exports/global.rs`).

### Décisions de conception propres à la story

Consignées au registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, entrées C-1-1 à C-1-14 (C-1-15 : la découpe ; C-1-16 à C-1-18 : validation P1 ; C-1-19 à C-1-22 : validation P2 ; C-1-23 : validation P3,
libellés propres aux taux 2018-2023 ; C-1-24 : validation P4, graphies par locale, audit en snake_case, `204` ; C-1-25 :
validation P5, extracteur des corps et champs reçus en chaîne ; C-1-26 : validation P6, séquence réelle des verrous de l'installation ; C-1-27 : validation P7, vingt et un codes au jeu, un par chiffre de `form_box` de la conception ; C-1-28 : validation P8, nombre de tables de l'export global, 31 → 33, repli Svelte à tva1-1b).
L'essentiel (validation P2 : audit de l'installation écrit seulement si quelque chose est installé et par un seul écrivain, C-1-19 ; collation de `code`, C-1-20 ; compte rendu détaillé, C-1-21) : méthodes en trois booléens (C-1-1) ; pas d'`activity_id` avant TVA-6 (C-1-2) ; ni `form_box` ni
`rate_category` en liste fermée de base, les règles vivant dans `kesh-core` (C-1-3) ; `exempt` refusée comme catégorie
d'un code (C-1-4) ; libellés du jeu en clés i18n (C-1-5).

### Pièges

- **Le test G1** (`vat_rates.rs:387`) ne lit que les manuels ; cette fiche n'y touche pas, il reste vert (son adaptation est à tva1-1b).
- **Les comptes de taux à 4** des tests d'onboarding (`finalize`, `seed_demo`) passent à 8 ; ceux des préréglages de
  test (`seed_accounting_company`) restent à 4 (AC-9, C-1-18).
- **`ABSENCES_ADMISES_EPIC_37`** porte un nom propre à l'Epic 37 : on y ajoute les deux tables, avec un commentaire ;
  le renommage est laissé à une story de dette (C-1-7).
- **Le verrou de société** est pris par `install_swiss_set_in_tx` lui-même, avant le contrôle de chevauchement des
  taux 2018-2023 (AC-7, AC-8), comme dans `create_vat_rate`.
- **`migrations_upgrade_path.rs`** : `total` et le soustracteur de la fenêtre bougent du même pas (AC-15, P6).
- **Fichiers communs** avec tva1-2 (`vat_rates.rs`, `routes/vat.rs` : `ListVatRatesQuery` gagne `date`, AC-12) et tva1-3 (catalogues i18n,
  migrations) : un bloc propre par story ; compteurs recomptés à la fusion.

### Project Structure Notes

Fichiers neufs : `crates/kesh-core/src/accounting/vat_codes.rs`, `crates/kesh-db/migrations/20261203000001_vat_codes.sql`,
`crates/kesh-db/src/entities/vat_code.rs`, `crates/kesh-db/src/repositories/vat_codes.rs`,
`crates/kesh-api/src/routes/vat_codes.rs`, `crates/kesh-api/tests/vat_codes_e2e.rs`. Modifiés : ceux cités ci-dessus
(dont les catalogues i18n, bloc propre). Le frontend n'est pas touché.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 0 (principes 2 et 7), § 1.1, § 9.1, § 9.2, § 12 (TVA-1,
  ligne 1.1).
- `_bmad-output/planning-artifacts/epic-81-codes-tva.md`, fiche mère `81-1-codes-tva.md`.
- Issue #394 (relue dans le relevé des issues TVA, hors dépôt).
- `CLAUDE.md` : *Migration breaking policy* (P1 à P8), *Review Iteration Rule*.

## Notes de version

- ⚠️ **Sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des documents) : la release porte des
  migrations, non breaking.
- **Codes TVA, côté serveur** : un jeu de codes qui dit ce qu'est chaque opération pour le décompte — ventes à chaque
  taux, exportation, prestations exclues, prestations exclues avec option, prestations fournies à l'étranger,
  procédure de déclaration, divers, hors champ, impôt préalable sur le matériel et sur les investissements,
  acquisitions, corrections. Une société neuve le reçoit ; une société existante l'installe par la route
  `POST /api/v1/vat-codes/swiss-set` (et par l'écran, tva1-1b), qui n'ajoute que ce qui manque et ne modifie rien. Les
  taux 2018-2023 (7,7 / 2,5 / 3,7 %, et 0 % exonéré) s'installent avec lui. Après l'import d'une sauvegarde antérieure,
  la société n'a aucun code : elle réinstalle le jeu par la même route.
- L'exonéré (exportation), l'exclu et le hors champ ont chacun leur code (#394).
- ⚠️ **API** : routes neuves `/api/v1/vat-codes` (lecture pour toute clé, écriture réservée à l'Administrateur) ;
  `GET /api/v1/vat-rates` sans paramètre ne rend plus les taux échus ; `?date=AAAA-MM-JJ` rend ceux d'une date.

## Questions produit

Reportées au registre `epic-81-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-1-1** — #394 se ferme-t-elle à cette story (conception § 12), alors que les documents choisissent encore un taux
  jusqu'à TVA-5 ? *Proposition* : oui, avec la limite dite au commentaire de clôture.
- **Q-1-2** — Méthodes de validité des codes du jeu (export, exclus, option, prestations à l'étranger, procédure de
  déclaration, divers, hors champ, acquisitions et 415 valides en TDFN et taux forfaitaire ; 410 et 420 en effective
  seulement) et chiffre 383 unique pour les acquisitions : lecture du
  droit et du formulaire à confirmer (conception § 11, risque 3). *Proposition* : telles qu'à l'AC-6, modifiables par
  l'utilisateur.
- **Q-1-3** — `GET /vat-rates` sans paramètre cesse de rendre les taux échus (AC-12), pour que les taux 2018-2023 ne
  paraissent pas dans les listes ; `?date=` rend ceux d'une date, et les formulaires de documents l'emploient dès
  tva1-2 (C-1-17). *Proposition* : oui, dans la release de TVA-1, à côté du changement de contrat de tva1-2.

- **Q-1-5** — *Fermée en validation P7 (choix C-1-27)* : le jeu suisse porte aussi les codes `205`, `221`, `225` et
  `280` (AC-6), la conception étant générique ; leur base légale et la catégorie du `205` restent à confirmer avec la
  lecture du formulaire (Q-1-2). *(Proposition d'origine, remplacée : le jeu restait à dix-sept codes et l'utilisateur
  créait le 221.)*

## Dev Agent Record

### Agent Model Used

L'agent de développement (skill `bmad-dev-story`, mode non interactif).

### Debug Log References

Journaux hors dépôt, sous le dossier des gates de l'epic (`tva11/`) : `t1-rouge.log` / `t1-vert.log` (T1),
`t2-rouge.log` (T2, tables absentes), `regen-squash.log` (squash), `t3-cible.log` (gate ciblé kesh-db),
`full-1.log` (nextest complète intermédiaire), `front-1/` (gate frontend intermédiaire), `cible-2.log`,
`final.log` (nextest complète au dernier commit de code), `final/` (gate frontend final), `e2e-final/` (E2E partiel).

### Completion Notes List

**Commits** : `724150101` (code et tests, dernier commit de code), `e7abb60c3` (documentation), puis ce compte rendu.

**Étape 0** — voir l'entrée du Change Log (« Développement »), lignes lues citées ; un écart trouvé (C-1a-dev-1).

**Gates réellement exécutés au dernier commit de code `724150101`** (l'arbre de `e7abb60c3` ne diffère que par
`docs/`) :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert, 0 avertissement
  (journal `final-lint.log`, à `e7abb60c3`).
- nextest **complète**, profil `ci`, place 1, base remise à zéro : **7346 exécutés, 7346 passés (5 lents), 20 ignorés**
  (`final.log`, 1344,7 s). Le gate complet intermédiaire (`full-1.log`, avant les trois correctifs ci-dessous) :
  7346 exécutés, 7343 passés, 3 échecs, 20 ignorés.
- gate frontend (`front.sh`) : `check` 0 erreur (30 avertissements, préexistants), `lint-i18n-ownership` PASS,
  `test:unit` **6570 passés (371 fichiers)**, `build` vert (`final/`). `sitesTotal` de `i18n-keys.test.ts` : inchangé,
  vert sans recompte (aucun appel `i18nMsg` neuf).
- E2E partiel, place 1, port 3461 : `vat-rates.spec.ts` et `vat-rates-form.spec.ts`, **4 passés** (AC-19)
  (`e2e-final/`).
- Non exécutés : `scripts/gate-ci.sh`, E2E complet (gates de fin d'epic).

**Tests d'abord, ce qui a été constaté rouge** (ne déclarer que ce qui a tourné) :
- T1 : les 17 tests de `kesh-core` écrits avec une règle `valider_code` neutralisée (toujours `Ok`) → **12 rouges,
  5 verts** (les tests de constantes passent sans la règle), puis 17 verts une fois la règle rétablie.
- T2 : les 4 tests SQL de `vat_codes_schema.rs` sur le squash d'avant → **4 rouges** (`Table … vat_codes doesn't
  exist`), puis verts après migration et squash.
- T3 à T7 : tests et code écrits dans la même étape ; leur rouge n'a **pas** été constaté séparément (les tests du
  dépôt et de l'API ne compilent pas sans le code). Les sites d'onboarding (séquences, comptes) ont été mis à jour
  avant le premier passage de la suite, mais après l'appel dans `finalize`/`seed_demo` : aucun rouge constaté.
  Trois rouges sont venus du gate complet intermédiaire (`full-1`) et ont été corrigés : la répartition
  `(15, 42) → (15, 46)` d'`admin_pat_denied_e2e` (couples read-only), le décompte `COMPTE_CHAMPS` 74 → 75 de
  `dates_recues_garde.rs` (le champ `date` de `ListVatRatesQuery`), et un montage faux de mon test
  `vat_rates_sans_taux_echu_et_a_une_date` (taux « échu » qui couvrait 2023). Le gate frontend intermédiaire a
  rougi sur `vocabulaire-analytique.test.ts` (espace après « 33 tables : » perdue par l'édition) : corrigé.

**Tests ajoutés** (de `b338ff9e8` à `724150101`, recomptés par `grep -cE '#\[(test|sqlx::test)'`) : 44 —
`kesh-core` `accounting/vat_codes.rs` 17 ; `kesh-db/tests/vat_codes_schema.rs` 4 ; `vat_codes_repository.rs` 7 ;
`kesh-api/tests/vat_codes_e2e.rs` 7 ; `vat_codes_libelles.rs` 3 ; `routes/vat_codes.rs` (unitaires) 2 ;
`admin_full_import_e2e.rs` 92 → 94 ; `onboarding_audit_e2e.rs` 50 → 51 ; `dates_bornes_e2e.rs` +1
(`q_taux_tva_date`, par macro).

**AC-3, `CHECK (code_id <> equivalent_code_id)` avec `ON DELETE CASCADE`** : MariaDB **l'accepte** (la contrainte est au
squash régénéré, `chk_vat_code_equivalences_not_self`) et refuse la ligne vers soi-même
(`chaque_contrainte_des_equivalences_refuse`) ; le repli prévu par l'AC n'a pas servi. L'API refuse aussi l'équivalence
vers soi en `400` qui nomme l'entrée.

**P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` exécuté. `migrations_upgrade_path.rs` : couplage
positionnel assumé, `total` 99 → 100 et fenêtre `total - 65` → `total - 66` (frontière 34), aux sites `:49-51`,
`:68-69`, `:140-144`, `:147`, `:162`, `:247-250`, généalogie ajoutée (`:240`) ; les autres sites du fichier et
`sauvegarde_avant_migration.rs:28,43`, `pre_upgrade_backup/tests.rs:187,194,509`, `grouped_settlements.rs:1304`,
les `*_backfill.rs`, `journal_entry_number_sequences_bootstrap.rs` sont résolus par version (`migrations_before`) ;
`sauvegarde_avant_migration.rs:43` compare à `MIGRATOR.migrations.len()` sans position. **P7** : aucune entrée au
registre ni à `EXEMPT_MIGRATIONS` ; `every_data_backfill_migration_is_triaged` vert au gate complet. **P5** : ligne au
tableau, `ls …/*.sql | wc -l` = 100 = `grep -c '^| \`20'` = en-tête = `Total` ; partition 14 `yes` + 86
`tracked-by-sqlx` + 0 `no` = 100. **P8** : ligne ajoutée au registre `migrations.sha384` (C-1a-dev-8).

**Tri des sites de comptage et de séquence d'audit (AC-9)** — `grep -rn 'actions_after\|audit_sequence\|"vat_rate.created"\|FROM vat_rates\|"vat_rates"' crates/*/tests` :
mis à jour (société venue de `finalize` ou `seed_demo`) : `onboarding_audit_e2e.rs` `expected_path`, test 4
`finalize_traces_only_what_it_inserted`, `vat_rate_rows_json` (`LIMIT 4`, C-1a-dev-3), `seed_demo_writes_its_synthesis_then_the_step`,
le test des taux préexistants (`vat_rates` 4 → 8, `vat_codes` 21), `seed_demo_last_transaction_is_atomic` (`vat_codes` à 0) et sa
variante neuve `seed_demo_is_atomic_with_its_swiss_set_entry`, le doc-comment de la variante `installation.demo_seeded`,
`seed_demo_by_api_key_is_attributed_to_the_key` (2 → 3 entrées, toutes `api_key`), `assert_last_transaction_wrote_nothing`
(`vat_codes` à 0), `seed_demo_last_transaction_is_replayed_on_deadlock` (séquence, 8 taux, 21 codes), `EMPTY_BEFORE_RESET`
(+ `vat_code_equivalences`) et la liste des tables peuplées (+ `vat_codes`) ; `onboarding_path_b_e2e.rs` (catégories ×8,
21 codes, séquences `:495`, fenêtre `- 7` → `- 8`) ; `fiscal_years_e2e.rs:1472` (4 → 8, la liste REST reste à 4).
Inchangés (société de `seed_accounting_company` ou montage propre) : `test_endpoints_e2e.rs:206,310`,
`exports_global_e2e.rs` (décomptes, + deux fichiers à 0), `vat_rates_e2e.rs`, `admin_backup_e2e.rs`,
`fiscal_years_e2e.rs:1291-1434` (séquences d'audit hors onboarding), les autres `actions_after` (étapes sans
finalisation).

**Écarts à la fiche** :
- Repli Svelte de `export-global-content-includes` changé ici (C-1a-dev-1, garde `vocabulaire-analytique.test.ts`) :
  une ligne du frontend ; tva1-1b n'a plus à le faire.
- `GET /vat-rates` filtré dans le handler, sans fonction de dépôt neuve (C-1a-dev-2).
- `docs/api-external.md` date les nouveautés « depuis la release de l'Epic 81 » (C-1a-dev-7), à remplacer par le
  numéro à la préparation de la release.
- Squash régénéré par le client `mariadb-dump` de la station : en-têtes conditionnels différents sur tout le fichier
  (C-1a-dev-6).
- Captures d'écran : **aucune**, la story n'ajoute ni ne modifie aucun contrôle visible (le seul texte visible changé
  est la phrase « 33 tables » de l'écran d'export, dans le catalogue).

**Choix** : C-1a-dev-1 à C-1a-dev-8 au registre `epic-81-choix-autonomes.md` (par union).

### File List

Neufs :
- `crates/kesh-core/src/accounting/vat_codes.rs`
- `crates/kesh-db/migrations/20261203000001_vat_codes.sql`
- `crates/kesh-db/src/entities/vat_code.rs`
- `crates/kesh-db/src/repositories/vat_codes.rs`
- `crates/kesh-db/tests/vat_codes_schema.rs`
- `crates/kesh-db/tests/vat_codes_repository.rs`
- `crates/kesh-api/src/routes/vat_codes.rs`
- `crates/kesh-api/tests/vat_codes_e2e.rs`
- `crates/kesh-api/tests/vat_codes_libelles.rs`

Modifiés :
- `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-db/migrations.sha384`, `crates/kesh-db/src/backup.rs`, `crates/kesh-db/src/entities/mod.rs`,
  `crates/kesh-db/src/repositories/mod.rs`, `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré),
  `crates/kesh-db/tests/migrations_fresh_install.rs`, `crates/kesh-db/tests/migrations_upgrade_path.rs`
- `crates/kesh-seed/src/lib.rs`
- `crates/kesh-api/src/audit_labels.rs`, `errors.rs`, `exports/csv_tables.rs`, `exports/global.rs`, `lib.rs`,
  `pre_upgrade_backup/tests.rs`, `routes/mod.rs`, `routes/onboarding.rs`, `routes/vat.rs`
- `crates/kesh-api/tests/admin_full_export_e2e.rs`, `admin_full_import_e2e.rs`, `admin_pat_denied_e2e.rs`,
  `audit_route_registry.rs`, `dates_bornes_e2e.rs`, `dates_recues_garde.rs`, `exports_global_e2e.rs`,
  `fiscal_years_e2e.rs`, `onboarding_audit_e2e.rs`, `onboarding_path_b_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/routes/(app)/export/+page.svelte` (repli, une ligne)
- `docs/migrations-idempotence-audit.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, `docs/api-external.md`,
  `docs/manual/fr/admin-manual.tex`, `docs/manual/fr/user-manual.tex`
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, `sprint-status.yaml`, cette fiche

## Change Log

- 2026-12-03 — Fiche fille issue de la découpe de `81-1-codes-tva.md` (règle de splitting préventif, six modules) ;
  AC de la mère renumérotés (correspondance en tête) ; statut `drafted`, validation à lancer.
- 2026-12-03 — **Validation P1** (revue adversariale complète, contexte frais, passe P1 (modèle B)). Décompte avant
  remédiation : **0 CRITICAL, 1 HIGH, 7 MEDIUM, 13 LOW**. Remédiés dans la fiche : H-1 (AC-12 : le filtre des taux
  échus ôtait leur taux aux documents datés d'avant 2024 ; `?date=` ajouté, passage des formulaires à tva1-2, C-1-17) ;
  M-1 (`exempt` 0.00 2018-2023 au jeu, AC-7, C-1-16 ; comptes 4 → 8) ; M-2 (libellés d'audit : entité et quatre
  actions dans `audit_labels.rs` et les quatre catalogues, garde `audit_label_registry.rs`, AC-18) ; M-3 (P6 :
  `migrations_upgrade_path.rs` `total == 99` et fenêtre `total - 65`, `grouped_settlements.rs:1304`, AC-15) ; M-4
  (multi-société : refus et tests à deux sociétés, AC-11) ; M-5 (paragraphe de périmètre en double qui annonçait
  « son écran », retiré) ; M-6 (AC-9 : audit et ordre au chemin de démonstration, séquences d'audit des tests,
  `pieges.rs` n'est pas la démonstration) ; M-7 (AC-9 : `test_endpoints_e2e.rs:206,310` et `exports_global_e2e.rs:1094`
  viennent de `test_fixtures::seed_accounting_company`, non de `finalize` ; fixture inchangée, C-1-18). LOW remédiés :
  références de lignes (`csv_tables.rs:880-918`, `global.rs:118-159`), test d'échelle `DECIMAL` de l'export, `INSERT`
  simple sous verrou au lieu d'`INSERT IGNORE` (AC-8), § 4 de `docs/api-external.md` (AC-17), forme `BINARY` des
  `CHECK`, seconde liste close de la garde des emplois (AC-5), test des clés dans `kesh-api` (AC-18), « Story tva1-1a »
  au total d'audit, chiffre 383 hors liste § 1.1 dit (AC-4), ordre de tri défini (AC-10), `assert_onboarding_complete`
  partagé (DRY, AC-10), doublon dans `methods` refusé, réinstallation après import d'une sauvegarde antérieure (notes de
  version). Symptômes grepés dans la fiche et le registre (« 4 à 7 », `pieges`, `INSERT IGNORE`, « son écran »,
  `124-158`, `900-917`, « tva1-1 » du total). Registre : C-1-16 à C-1-18, C-1-12 précisé, Q-1-3 précisée. Rapport
  hors dépôt. Une passe P2 est requise (findings au-dessus de LOW).
- 2026-12-03 — **Validation P2** (revue adversariale complète, contexte frais, passe P2 (modèle C)). Décompte avant
  remédiation : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 7 LOW**. Remédiés dans la fiche : H-1 (AC-1 imposait
  `CREATE TABLE IF NOT EXISTS`, que le test de garde `absences_admises_epic_37_sont_gardees` ne reconnaît pas — il cherche
  `CREATE TABLE VAT_CODES` — et que l'AC-13 rendait obligatoire : `CREATE TABLE` simple, verdict P5 `tracked-by-sqlx`) ;
  M-1 (collation `utf8mb4_unicode_ci` : `UNIQUE (company_id, code)` insensible à la casse, l'installation d'un jeu
  devant un code `vn` aurait échoué sur la clé unique ; existence décidée par la base, code rogné, tri en Rust, AC-2, AC-3,
  AC-8, AC-10, AC-11, C-1-20) ; M-2 (sites de comptage et de séquence d'audit oubliés : `fiscal_years_e2e.rs:1472`,
  `onboarding_path_b_e2e.rs:420-442`, `:495-498`, `:866-869`, `onboarding_audit_e2e.rs:279-280`, et repérage par grep
  corrigé, AC-9) ; M-3 (AC-9, AC-10 : l'entrée `vat_code.swiss_set_installed` s'écrit seulement si quelque chose est
  installé, par un écrivain unique `trace_swiss_set_in_tx`, C-1-19) ; M-4 (compte rendu de l'installation en compteurs,
  contre « ignorés et pourquoi » de tva1-1b : listes détaillées avec `reason`, AC-8, C-1-21) ; M-5 (la constante des taux
  2018-2023 que cite le G1 de tva1-1b n'avait pas de nom : `TAUX_SUISSES_2018_2023`, `kesh-core`, AC-7) ; M-6 (le test de
  remise à zéro, `EMPTY_BEFORE_RESET`, `onboarding_audit_e2e.rs:2068`, rougit sur `vat_code_equivalences`, AC-13). LOW remédiés : références de
  lignes (`backup.rs`, `vat.rs:199-204`, `migrations_fresh_install.rs`, `csv_tables.rs:2849-2918`), `build_global_export`
  (`global.rs:404`, `:557`) à l'AC-14, nombre de routes d'administration 57 → 61 (`lib.rs:328`, `admin_pat_denied_e2e.rs:46`,
  `:808`), `date` avec `history=true` seulement, repli si MariaDB refuse le `CHECK` avec `ON DELETE CASCADE`,
  `textes_coherents` rejoué à T7, copie de `assert_onboarding_complete` de `bank_accounts.rs` déclarée. Symptômes grepés
  dans la fiche et le registre (`IF NOT EXISTS`, `verdict \`yes\``, `ordre binaire`, `4 à 8`, `57`, `compteurs`). Registre :
  C-1-19 à C-1-22 (C-1-22 : H-1). Rapport hors dépôt. Une passe P3 est requise (findings au-dessus de LOW).
- 2026-12-03 — **Validation P3** (revue adversariale complète, contexte frais, passe P3 (modèle A)). Décompte avant
  remédiation : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 8 LOW**. Remédiés : H-1 (AC-7 donnait aux taux 2018-2023 les clés de
  libellé des taux 2024, dont le texte porte le taux en vigueur — `product-vat-normal = 8,10 % — Taux normal` — : un
  7.70 se serait affiché « 8,10 % » ; trois clés neuves `product-vat-{normal,special,reduced}-2018`, test du texte,
  AC-7, AC-18, C-1-23) ; M-1 (AC-12 : `?date=` borné par `dates_recues::date_opt`, sans quoi `dates_recues_garde.rs`
  rougit, et ligne `champ_requete!` à `dates_bornes_e2e.rs`) ; M-2 (AC-13, AC-15 : la liste littérale
  `TABLES_EN_ATTENTE` de `pre_upgrade_backup/tests.rs:53` reçoit les deux tables, sinon les tests de la sauvegarde
  d'avant migration rougissent) ; M-3 (fiche sœur tva1-1b, AC-4 : « la société du seed CI porte le jeu » contredisait
  C-1-18 — le préréglage des E2E n'installe pas le jeu ; corrigé dans tva1-1b). LOW remédiés : préséance des raisons
  (`exists` puis `overlap`, AC-8) ; ordre de `TAUX_SUISSES_2018_2023` fixé (celui de `DEFAULT_SWISS_RATES`, que lit le
  test `ORDER BY id` de `onboarding_path_b_e2e.rs`) ; Pattern 5 de `docs/MULTI-TENANT-SCOPING-PATTERNS.md` et
  doc-comment de `final_body` (ordre des verrous, AC-9) ; assertions de partition d'`audit_route_registry.rs` nommées
  (AC-15) ; garde d'inventaire des emplois bornée à `TABLE_SCHEMA = DATABASE()` (AC-5) ; montages de
  `migrations_upgrade_path.rs` complétés (AC-15) ; chemin d'`InvoiceForm.svelte` (AC-12) ; tva1-1b : constante du G1
  nommée, raisons du compte rendu, pas d'aperçu avant installation. Symptômes grepés dans la fiche, la fiche sœur et le
  registre (`product-vat-normal`, `dix-sept`, `seed CI`, `TABLES_EN_ATTENTE`, `constante de l'AC-7`). Rapport hors
  dépôt. Une passe P4 est requise (findings au-dessus de LOW).
- 2026-12-03 — **Validation P4** (revue adversariale complète, contexte frais, passe P4 (modèle B)). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW**. Les prémisses de la P3 relues au code, ligne citée :
  `product-vat-normal` = « 8,10 % » (`fr-CH/messages.ftl:600`), `DEFAULT_SWISS_RATES` dans l'ordre normal, special,
  reduced, exempt (`vat_rates.rs:281-286`), `date_opt` + `default` (`dates_recues.rs:48`), macro `champ_requete!` à cinq
  arguments (`dates_bornes_e2e.rs:645`), `TABLES_EN_ATTENTE` (`pre_upgrade_backup/tests.rs:53`), garde
  `absences_admises_epic_37_sont_gardees` (`backup.rs:1148`), partition de remise à zéro lue dans le schéma
  (`backup.rs:1300`) : justes. Remédiés : M-1 (AC-13 : le compte codé en dur de l'export d'installation,
  `admin_full_export_e2e.rs:280-283`, 45 → 47, oublié) ; M-2 (AC-9 : sites de séquence d'audit non nommés — test 4
  `finalize_traces_only_what_it_inserted` `:574-580`, démonstration `:1339` et `:1522`, fenêtre `len() - 7` de
  `onboarding_path_b_e2e.rs:863`) ; M-3 (AC-18 : le test du texte des clés de taux exigeait la virgule dans les quatre
  locales, or `de-CH` et `en-CH` écrivent le point — table `(locale, graphie)`). LOW remédiés : « aucun `INSERT`… »
  de l'AC-1 précisé hors commentaires et `ON UPDATE` ; clés de l'audit de l'installation en snake_case (AC-9) ; `204` du
  `DELETE` (AC-10) ; fichiers de l'export global au § 7 de `docs/api-external.md` (AC-17). Symptômes grepés dans la
  fiche (`\b45\b`, `7,70`, `len() - 7`, `aucun \`INSERT\``). Rapport hors dépôt. Une passe P5 est requise (findings au-dessus
  de LOW).
- 2026-12-03 — **Validation P5** (revue adversariale complète, contexte frais, passe P5 (modèle A)). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW**. Changements de la P4 relus au code, ligne citée :
  `assert_eq!(data_count, 45, …)` (`admin_full_export_e2e.rs:281`) et 45 entrées à `TABLES_TO_TRUNCATE`
  (`backup.rs:46-134`), d'où 47 ; séquences d'audit `:279-282`, `:574-580`, `:1339`, `:1522` et fenêtre
  `&actions[actions.len() - 7..]` (`onboarding_path_b_e2e.rs:863`) ; graphies `8,10 %` (`fr-CH:600`, `it-CH:606`),
  `8.10 %` / `8.10%` (`de-CH:606`, `en-CH:606`) ; `delete_dunning_level` rend `StatusCode` (`dunning_levels.rs:221`) ;
  justes. Remédiés : M-1 (AC-11 promettait des `400 VALIDATION_ERROR` qui nomment le champ, que le patron désigné —
  `Json<…>` nu de `routes/vat.rs:296` — ne tient pas : `422` d'Axum sur corps illisible ou énumération inconnue ;
  extracteur `impl_validation_extractor!`, champs énumérés et `deductiblePct` reçus en chaîne, tests, C-1-25). LOW
  remédiés : décompte `rows.len() == 2 → 3` de la variante par clé d'API (`onboarding_audit_e2e.rs:1533`, AC-9) ; test
  d'échelle `DECIMAL` : trois sites (`:2738`, `:2806`, `:2445`) et valeur `1.12` de la ligne posée (AC-14) ; en-têtes CSV
  aux noms de colonnes du schéma, trois booléens compris (garde `csv_tables.rs:2802-2813`, AC-14) ; sites de `65`/`99`
  de `migrations_upgrade_path.rs` hors des lignes citées (`:49-54`, `:68-69`, `:146`, `:161`, AC-15) ; C-1-24 absent des
  Dev Notes ; `delete_dunning_level` patron du statut seulement (AC-10). Symptômes grepés dans la fiche et le registre
  (`Json<`, `422`, `patron`, `\b38\b`, `total - 65`, `rows.len`). Axe signalé par la passe de la fiche sœur tva1-3 (refus
  `?date=` d'un `Query` en texte, classe C) : conforme à l'AC-12, aucune exception à `dates_recues_garde.rs`. Rapport
  hors dépôt. Une passe P6 est requise (un finding au-dessus de LOW).
- 2026-12-03 — **Validation P6** (revue adversariale complète, contexte frais, passe P6 (modèle C)). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**. Changements de la P5 relus au code, ligne citée :
  `impl_validation_extractor!` (`extractors.rs:18`, message générique pour un corps illisible, `Content-Type` absent rendu en `400`) ;
  `delete_dunning_level` (`Json<…>` nu, `:216`) ; `ListVatRatesQuery { history }` (`vat.rs:41`) ; tuple `(38, 25, 10, 3)`
  (`exports_global_e2e.rs:2738`), `verifiees, 38` (`:2806`), requête sans filtre de société sur la table (une société au montage) ;
  garde de colonnes de `csv_tables.rs:2793-2813` ; `total - 65` / `total, 99` de `migrations_upgrade_path.rs` (`:49`, `:68`,
  `:139-146`, `:161`, `:238`, `:245`) ; justes. Axes jamais exercés relus : catalogue AC-6 contre `droit-tva.md` § 9.2 et la conception
  § 1.1 et § 3.1 ; `post_restore.rs:992-1012` ; `pre_upgrade_backup/tests.rs:53` ; `test_fixtures.rs:971` ; `fiscal_years_e2e.rs:1472` ;
  lignes de `docs/api-external.md` (`:82`, `:241`, `:1587`, `:1387`) : justes. Remédiés : M-1 (le test
  `le_manuel_dit_le_compte_du_registre` lit `docs/manual/fr/admin-manual.tex:3703` et rougit sur les quatre routes neuves, alors que la fiche
  disait « aucun manuel » : « 163 des 171 », « 163 + 4 + 4 = 171 », AC-15, T7, en-tête ; signalé par la passe de la fiche sœur tva1-3) ;
  M-2 (`onboarding_audit_e2e.rs:431-435` compare quatre `vat_rate.created` à toutes les lignes de `vat_rates`, huit après la story ;
  `:1759`, séquence du rejeu sur interblocage, non nommée ; AC-9). LOW remédiés : séquence réelle des verrous de `finalize` et de `seed_demo`
  (`vat_rates → vat_codes → vat_rates`), interblocage exclu par le verrou de société (AC-9, C-1-26) ; squash régénéré par
  `scripts/regen-test-schema.sh`, en-tête « 99 migrations » (AC-15) ; absence d'un code 221 au jeu, question Q-1-5 ; test d'annulation de la
  dernière transaction de la démonstration : `vat_codes` à 0 (AC-9). Symptômes grepés dans la fiche et le registre (`aucun manuel`,
  `vat_rate_rows_json`, `167`, `171`, `resynchronisé`, `vat_codes puis`). Rapport hors dépôt. Une passe P7 est requise (findings
  au-dessus de LOW).
- 2026-12-03 — **Validation P7** (revue adversariale complète, contexte frais, passe P7 (modèle A)). Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW**. Changements de la P6 relus au code, ligne citée :
  `admin-manual.tex:3703` (« 159 des 167 », « 159 + 4 + 4 = 167 », une fois chacune), garde
  `le_manuel_dit_le_compte_du_registre` (`audit_route_registry.rs:1335-1370`), d'où « 163 des 171 » et
  « 163 + 4 + 4 = 171 » ; `onboarding_audit_e2e.rs:431-436` et `vat_rate_rows_json` (`:483-497`, `ORDER BY id`) ;
  `:1759-1765` (séquence du rejeu, `vat_rates` à 4) ; `:1611` (`vat_rates` à 0) ; séquence de `finalize`
  (`onboarding.rs:1201`, `:1212`, `:1231`) et de `final_body` (`kesh-seed/src/lib.rs:429`) ; en-tête du squash
  (« Équivalent des 99 migrations ») et `scripts/regen-test-schema.sh` ; justes. **Décision de l'orchestrateur appliquée**
  (Q-1-5 fermée, C-1-27) : le jeu porte vingt et un codes, `205`, `221`, `225` et `280` ajoutés (AC-6), avec un test de
  couverture des chiffres de `form_box` du § 1.1 de la conception ; comptes « dix-sept » / 17 / « vingt clés » repris
  (en-tête, AC-6, AC-9, AC-18, Q-1-2, Q-1-5, notes de version, T1). Remédiés : M-1 (la liste des fichiers de l'export
  global du manuel utilisateur, `user-manual.tex:5378-5380`, devenait fausse sans qu'aucune des deux fiches ne la nomme :
  à tva1-1a, AC-14, T7, en-tête) ; L-1 (place de l'installation dans `finalize`, avant `audit_finalize_seed`, AC-9) ;
  L-2 (la ligne `finalize` du Pattern 5 ne nomme ni `vat_rates` ni `audit_log` : point d'insertion dit, AC-9) ; L-3
  (compteur `sans_ecriture` 135 → 139 de `the_replay_partition_is_what_the_story_declares` nommé, AC-15) ; L-4 (le test
  d'atomicité de la démonstration, `onboarding_audit_e2e.rs:1422-1460`, n'était pas nommé : `vat_codes` à 0, variante
  qui fait échouer `vat_code.swiss_set_installed`, doc-comment « PREMIÈRE écriture » de `:1491` corrigé, AC-9). **Non
  remédié, hors du périmètre d'écriture de la passe** : M-2, la fiche sœur `81-1b-codes-tva-ecran.md:91` attend
  « dix-sept codes » au compte rendu de l'E2E — à propager par l'orchestrateur. Axes exercés sans finding : partition
  d'`audit_route_registry.rs` (`traced` 159, `exempt` 4, `no_matter` 4, registre 171 ; `Rejouee` 33), `textes_coherents`
  (G4-bis, G9, G25, G26 : aucun nombre de quatre chiffres hors années dans les libellés prévus), serveur MCP (aucun outil
  ne lit `vat_rates` ni ne liste les tables ; `sommes_de_controle` lit le schéma), `company_referencing_columns` (lue
  dans le schéma). Symptômes grepés dans la fiche et le registre (`dix-sept`, `\b17\b`, `vingt`, `Q-1-5`, `\b135\b`,
  `exchange_rates.csv`). Rapport hors dépôt. Une passe P8 est requise (findings au-dessus de LOW).
- 2026-12-03 — **Validation P8** (revue adversariale complète, contexte frais, huitième et dernière passe (modèle B)).
  Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW**. Changements de la P7 relus au code, ligne citée :
  `admin-manual.tex:3703` (« 159 des 167 »), `audit_route_registry.rs:1269` (`traced, 159`), `:1212` (167), `:1324` (171),
  `:1739` (`sans_ecriture, 135`), `admin_pat_denied_e2e.rs:46` (57 constructeurs), `lib.rs:328` ; `user-manual.tex:5378-5380`
  (liste des fichiers de l'export) ; `fr-CH/messages.ftl:597-600` (`product-vat-exempt` existante, taux 2024 à 8,10) ;
  catalogue AC-6 contre `droit-tva.md` § 9.2 (205 `opted`, 220, 221, 225, 230, 280 ; 289 hors 205 selon la conception § 3.1)
  et conception § 1.1 (treize chiffres plus 383, vingt et un codes recomptés : 3 + 6 + 2 + 3 + 3 + 1 + 3 ; vingt-quatre clés
  avec les trois taux) : justes. Propagation de 17 → 21 grepée (`\b17\b`, `dix-sept`, `vingt`, `\b20\b`) dans la fiche, la fiche
  sœur et le registre : plus aucune valeur périmée hors historique (C-1-6, Q-1-5, Change Log P7). Remédiés : M-1 (le nombre de
  tables de l'export global, 31, est écrit au manuel utilisateur `:5362`, dans `export-global-content-includes` des quatre
  catalogues et dans son repli Svelte `export/+page.svelte:76`, que les deux tables neuves rendent faux ; AC-14, en-tête, T7,
  C-1-28 ; repli Svelte à tva1-1b AC-2) ; L-1 (fiche sœur tva1-1b AC-4 : « dix-sept codes » → « vingt et un codes »,
  propagation laissée par la P7). Symptômes grepés (`\b31 (tables|tabelle|Tabellen)`, `trente et une`, `export-global-content-includes`)
  dans tout le dépôt hors historiques d'epics : cinq sites, tous nommés. Axes non exercés : exécution de quoi que ce soit
  (aucun gate, aucune compilation) ; compte de 61 constructeurs et 163/171 pris des P6/P7, non recomptés au détail du `lib.rs`.
  Rapport hors dépôt. **Boucle au plafond de huit passes** : le MEDIUM remédié ci-dessus est recontrôlé à l'étape 0.
  **À recontrôler au T0 (ligne et prémisse)** : (1) `exports/global.rs:118-159`, `TABLES_EXPORTEES` porte 31 noms avant
  la story, 33 après ; (2) `user-manual.tex:5362` dit « trente et une tables » ; (3) `export-global-content-includes` dit
  31 aux quatre catalogues (`fr-CH:2733`, `de-CH`, `it-CH`, `en-CH` `:2639`) et au repli `export/+page.svelte:76` ; (4)
  aucun test ne lit le jeton `31 tables` ni la clé (`grep -rn` dans `crates/*/tests`, `frontend/src/**/*.test.ts`) ;
  (5) la clé figure à `vocabulaire-analytique.test.ts:52` (liste de vocabulaire, non de nombre) : vérifier que le texte
  modifié n'enfreint pas ce test ; (6) propagation 17 → 21 : `grep -nE '\b17\b|dix-sept'` sur les deux fiches ne rend que
  des historiques ; (7) tout compte que la P6 et la P7 ont posé (163/171, 61, 139, 47) se recompte à la source.
- 2026-12-03 — **Développement** (skill `bmad-dev-story`, l'agent de développement). Statut `ready-for-dev` puis
  `in-progress`, puis `review`. **Étape 0** : base du worktree `b338ff9e8` ; `git diff --stat fb291efc2 HEAD -- crates
  frontend docs` vide, les lignes citées par la fiche valent donc à la base. Recontrôle des sept points de la P8, ligne
  lue citée : (1) `exports/global.rs:118-159`, `TABLES_EXPORTEES` porte **31** noms (`sed -n 118,160p … | grep -c '^\s*"'`),
  33 après la story — juste ; (2) `user-manual.tex:5362` « Les trente et une tables » — juste ; (3)
  `export-global-content-includes` dit « 31 » à `fr-CH/messages.ftl:2733` et à `de-CH`, `it-CH`, `en-CH` `:2639`, et le repli
  `export/+page.svelte:76` « L'export contient 31 tables : … » — juste ; (4) `grep -rn "31 tables\|31 Tabellen\|31 tabelle\|export-global-content-includes" crates/*/tests frontend/src`
  ne rend que `frontend/src/lib/shared/vocabulaire-analytique.test.ts:52` — aucun test ne lit le nombre — juste ; (5)
  **écart** : ce test n'est pas une simple liste de vocabulaire, son en-tête (`:11-12`) dit « Le repli littéral de chaque
  clé du vocabulaire (les 49 de la fiche, § 1) égale sa valeur fr-CH » : changer le catalogue sans le repli Svelte le fait
  rougir ; le repli change donc dans tva1-1a (C-1a-dev-1, la fiche le mettait à tva1-1b) ; (6) `grep -nE '\b17\b|dix-sept'`
  sur les deux fiches : seulement des historiques (tva1-1a `:617`, `:747`, `:756`, `:760`, `:769`, `:773` ; tva1-1b `:191`)
  — juste ; (7) recomptés à la source avant le code : `admin-manual.tex:3703` « 159 des 167 » et « 159 + 4 + 4 = 167 » (une
  fois chacune) ; `audit_route_registry.rs:1212` `167`, `:1269` `traced, 159`, `:1325` `171`, `:1748` `sans_ecriture, 135` ;
  `admin_pat_denied_e2e.rs:46` « 57 constructeurs » et `lib.rs:328` « exactement 57 » ; `TABLES_TO_TRUNCATE`
  (`backup.rs:46-134`) **45** entrées, `admin_full_export_e2e.rs:281` `data_count, 45` — d'où 163/171, 61, 139 et 47,
  confirmés par le gate complet vert ; s'y ajoutent deux comptes que la fiche ne nommait pas, révélés par le gate :
  la répartition read-only `(15, 42) → (15, 46)` d'`admin_pat_denied_e2e.rs` et `COMPTE_CHAMPS` 74 → 75 de
  `dates_recues_garde.rs`, plus le total du registre `175` (`audit_route_registry.rs`, `LIB_ROUTES + TEST_ENDPOINT_ROUTES`,
  171 → 175) et la ligne de `migrations.sha384`. Développement : T1 à T8 (Dev Agent Record), choix C-1a-dev-1 à
  C-1a-dev-8 au registre, commits `724150101` (code) et `e7abb60c3` (docs). G1 (`vat_rates.rs:387`) inchangé et vert au
  gate complet (aucun manuel lu par G1 touché hors des deux nombres et de la liste de l'export).
- 2026-12-03 — **Revue de code P1** (passe complète, trois lentilles, contexte frais (modèle A) ; remédiation par
  l'agent). Décompte : **0 CRITICAL, 1 HIGH, 1 MEDIUM, 6 LOW**. Prémisses relues au code avant tout correctif.
  **Corrigés** : H-1 (la catégorie `exempt` passait par `"Exempt"`, `"EXEMPT"` ou `"exémpt"` : `valider_code` comparait à
  l'octet, `controler_en_base` vérifiait l'existence en collation `utf8mb4_unicode_ci` et `analyser` gardait la graphie
  saisie) — `controler_en_base` relit la graphie **canonique** dans `vat_rates` (`SELECT category … ORDER BY id LIMIT 1`),
  la substitue à la saisie et y applique le refus ; `kesh-core` refuse en plus sans casse ASCII
  (`est_categorie_refusee`) ; tests `la_categorie_se_compare_comme_en_base` (`POST` des quatre graphies → `400
  rateCategory`, `"NORMAL"` → `201` et `normal` en base, `PUT` en `"Normal"` → `200`, en `"Exempt"` → `400`) et variantes de
  casse de `categorie_exempt_refusee` (C-1a-rp1-2). M-1 (le `PUT` d'une source dont la cible a été désactivée était
  refusé, `equivalences[0] : le code équivalent est inactif`) — une équivalence déjà portée par le code (même méthode,
  même cible) se garde sans le contrôle `active`, une neuve vers un code inactif reste refusée ; test dans
  `equivalences_et_codes_employes` (`PUT` libellé neuf → `200`, équivalence conservée ; ajout d'une équivalence vers la
  cible inactive → `400 equivalences[1]`) (C-1a-rp1-3). L-1 (squash régénéré par un autre client, en-têtes changés sur
  tout le fichier) — décision de l'orchestrateur : squash minimal, fichier de la branche de l'epic plus l'en-tête 99 →
  100 et les deux `CREATE TABLE` à leur place alphabétique, dans la forme `/*!50503 …*/` d'origine (diff : 1 ligne
  changée, 51 ajoutées ; C-1a-rp1-1). L-2 (`docs/api-external.md` : la phrase des deux fichiers neufs sortie du paragraphe
  multi-devises, en paragraphe propre après l'avertissement). L-3 (`?includeInactive=abc` rendait le 400 texte d'Axum) —
  reçu en chaîne, `true`/`false` seuls, autre valeur → `400 VALIDATION_ERROR` qui nomme `includeInactive` ; test
  `include_inactive_mal_forme_rend_un_400_json`. L-4 (tests faibles) — onboarding inachevé : `412
  ONBOARDING_NOT_COMPLETE` attendu au lieu de `assert_ne!(st, 200)` ; Comptable refusé en `403` sur `PUT`, `DELETE` et
  `POST /swiss-set`, code inchangé et jeu non installé ; clé `read` sur `GET /vat-codes` → `200` ; export global à deux
  sociétés ayant chacune deux codes et une équivalence (`export_global_zip_codes_tva_et_equivalences_scopes`) : l'export
  de A ne porte que ses deux codes et son équivalence. L-6 (ordre des refus non écrit) — note ¹ᶜ de
  `docs/api-external.md` : forme, existence et `version`, catégorie et équivalences, doublon ; elle dit aussi la graphie
  canonique, la règle de l'équivalence gardée et `includeInactive`. **Renvoyé en issue** (texte au rapport, aucune issue
  ouverte) : L-5 (troisième copie de `begin`/`commit` dans `routes/vat_codes.rs`, après `mcp_prompts.rs` et
  `mcp_keys.rs`). **Rejeté** : aucun. Valeurs grepées dans le dépôt : `CATEGORIE_REFUSEE` / `== "exempt"` (aucun autre
  comparateur), `le code équivalent est inactif` (un site), `includeInactive` (route et `api-external.md`), « fichiers
  neufs » / `vat_code_equivalences.csv` (aucun test ne lit la phrase déplacée) ; manuels FR sans détail d'API touché.
  **Rougissement sans correctif, exécuté** : route remise à `HEAD` le temps d'un run de `binary(vat_codes_e2e)` (`kesh-core`
  corrigé) : 3 échecs sur 9 — `la_categorie_se_compare_comme_en_base` (`exémpt` créé en `201`),
  `include_inactive_mal_forme_rend_un_400_json`, `equivalences_et_codes_employes` (`400 equivalences[0]`) — puis fichier
  restauré à l'identique (`cmp`). Le rougissement des variantes de casse de `kesh-core` est établi par lecture
  (comparaison à l'octet avant le correctif), non exécuté. **Gates** : `cargo fmt --all` (appliqué) et `cargo clippy
  --workspace --all-targets -D warnings` verts ; `kesh-db` touché (squash) ⇒ nextest **complète**, place 1 :
  **7349 exécutés, 7349 passés, 20 ignorés**, 1 flaky passé au second essai hors périmètre
  (`mcp_transport_e2e abandon_au_delai_le_permis_reste_pris`), `test_schema_guard` vert (sept tests, dont
  `squash_matches_real_schema_structure`). Frontend non touché (pas de `front.sh`) ; aucun écran changé (pas d'E2E).
  Fichiers de production touchés : `kesh-core/src/accounting/vat_codes.rs`, `kesh-api/src/routes/vat_codes.rs`.
- **Lot des LOW de la revue P2** (L-1) — `GET /vat-codes?includeInactive=true&includeInactive=false` (clé répétée) était
  rejeté en texte par Axum avant `include_inactive()` ; même patron sur `GET /vat-rates` (`history`, `date`, typés).
  Prémisse vérifiée par le test, rouge sans le correctif (`include_inactive_repete_rend_un_400_json`, nextest ciblée,
  `FAIL`, 1 échec sur 8 exécutés, fail-fast). Correctif : l'extracteur des deux handlers est un
  `Result<Query<_>, QueryRejection>` converti par `vat::requete` en `400 VALIDATION_ERROR` JSON dont le message reprend
  le détail de serde (qui nomme le champ pour une clé répétée). Les valeurs mal formées de `includeInactive` gardent
  leur refus nommé. `vat-rates` aligné (même helper) ; test `vat_rates_requete_mal_formee_rend_un_400_json`
  (`date` répétée ou mal formée, `history` répété ou mal formé). **Gates** : fmt et clippy workspace verts ; nextest
  ciblée `vat_codes_e2e | vat_rates_e2e | dates_recues_garde`, place 1 : **40 exécutés, 40 passés** ; `kesh-db` non
  touché. Production touchée : `kesh-api/src/routes/vat.rs`, `vat_codes.rs`. Passe ciblée à suivre sur ce seul lot.
- **Revue de code P3** (passe ciblée sur `e6e302c5e`, modèle C) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. Le MEDIUM est
  **hors périmètre et antérieur à la story** (aucun `GET` du dépôt ne refuse un paramètre de requête inconnu :
  `includeinactive=true` ou `dte=…` sont ignorés en silence) ; le refuser changerait le contrat de toutes les routes :
  renvoyé en issue (dette documentée, hors story). LOW du périmètre corrigés en un lot par l'orchestrateur :
  L-1, le message du 400 ne laisse plus passer le texte anglais de serde (`message_requete_invalide` :
  « paramètre « x » répété », « paramètre « x » invalide », repli générique ; test unitaire en fin de `vat.rs`, la
  garde `dates_recues_garde.rs:345` coupant la source au premier `#[cfg(test)]\nmod`) ; L-2, `docs/api-external.md`
  ¹ᵇ et ¹ᶜ décrivent ces 400 ; L-3, les tests comparent la phrase exacte. **Gates** : fmt et clippy workspace verts ;
  nextest ciblée `vat_codes_e2e | vat_rates_e2e | dates_recues_garde | lib kesh-api`, place 1 : **930 exécutés, 930
  passés** (un premier passage a rougi sur `dates_recues_garde`, le module de test ayant été posé au milieu de
  `vat.rs` : déplacé en fin de fichier). Passe ciblée P4 à suivre.
- **Revue de code P4** (passe ciblée sur `b2e894b57`, modèle C) : 0 CRITICAL, 0 HIGH, **0 MEDIUM**, 2 LOW — boucle
  close. LOW-1 corrigé (test seul : `include_inactive_mal_forme_rend_un_400_json` compare la phrase exacte ; nextest
  ciblée `binary(vat_codes_e2e)` place 1 : 11/11) ; LOW-2 sans remède (repli générique atteint par le seul test
  unitaire). Tendance de la revue : P1 complète 0/1/1/6 → P2 ciblée 0/0/0/2 → P3 ciblée 0/0/1 (hors périmètre, en
  issue)/3 → P4 ciblée 0/0/0/2. Statut `done` (2026-12-04).
