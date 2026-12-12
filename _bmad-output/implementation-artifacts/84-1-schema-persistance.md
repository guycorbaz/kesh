# Story 84-1 : Décomptes déposés — schéma et persistance

Status: review

<!-- Fiche écrite le 2026-12-07 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 84 — Les décomptes TVA déposés (TVA-4 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-84-decomptes-deposes.md`). **Branche** : `story/84-1-schema-persistance`, partie de
`epic/tva-4-depots` (Epics 81, 82, 88-gels et une partie de l'Epic 83 fusionnés). **Issue** : aucune. **Migration** :
**oui**, la seule de l'epic, DDL seul, non breaking. **Dépend de** : Epic 83, story 83-1a (`FormulaireTva`, présent sur
la branche) et 83-1b (lectures `vat_form`, présentes). **Bloque** : 84-2, 84-3a, 84-4a, 84-5, 84-6a.

**Splitting** (§ *Règle de splitting préventif*) : trois crates touchées — `kesh-core` (types purs et conversion),
`kesh-db` (migration, entités, dépôt, sauvegarde), `kesh-api` (export de souveraineté, lecture des pièces à l'import,
bras du mappeur d'erreurs du refus typé, tests de la sauvegarde ; aucune route) — plus `docs/`. Sous le seuil de cinq modules : **pas de découpage**, ni dérogation à écrire. La story est déjà
découpée au kickoff (C-0-6).

## Story

En tant que **comptable d'une société assujettie à la TVA**,
je veux que **Kesh puisse garder, pour chaque période, un décompte figé par valeur — ses chiffres, ses lignes comptées,
ses réglages, puis son statut de dépôt et ses versions successives —**,
afin que **le dépôt (84-3a), le gel (84-2), le rectificatif (84-4a), la concordance (84-5) et les pièces (84-6a)
s'appuient sur un seul stockage, qui ne se réécrit jamais après le dépôt** (art. 70 LTVA : conservation, reproductibilité
du décompte depuis les livres).

## Contexte

**Ce que dit la conception** (§ 6.1, § 6.2, § 9.1 ; principes 1, 7 de la conception et principes 1, 6, 7 du fichier
d'epic) :

- `vat_returns` porte une ligne par dépôt ou brouillon, **jamais réécrite après le dépôt** (seule exception : les colonnes
  de réouverture d'une version `filed` regelée, remplacées par une nouvelle réouverture, inventaire du doc-comment de
  l'AC-7 et AC-12.4 bis) ; une correction crée une version nouvelle de la période entière, l'ancienne
  passe `superseded` et reste lisible ;
- `vat_return_lines` est un **instantané par valeur** de chaque ligne comptée (sans clé étrangère vers les lignes
  d'écriture : une ligne réécrite après une réouverture n'emporte pas l'instantané d'une version passée) ;
- `vat_return_documents` garde les pièces du dépôt ; **aucune suppression** (art. 70 al. 2-3 LTVA : 10 ans, 20 pour les
  immeubles) ;
- **toutes les valeurs d'énumération** (`kind`, `status`, `method`, `periodicity`, `consideration`, `kind` des pièces)
  sont déclarées dès cette migration : un epic ultérieur n'aura pas à élargir une contrainte `CHECK` (ce serait une
  migration breaking à la lettre de P3) ;
- une seule migration pour les trois tables (C-0-2) ; `revision` est le numéro de version d'un décompte, `version` le
  verrou optimiste (C-0-4) ; `settlement_entry_id` est déclaré, écrit par une story hors de l'epic (C-0-3).

**Ce que fait cette story** : la migration, ses gardes (squash, audit, `sha384`, P6, P7, inventaire de la sauvegarde,
absences admises de l'import, export de souveraineté), les types purs de `kesh-core` (genres, statuts, transitions,
instantané avec l'en-tête figé du XML, conversion depuis le formulaire et retour), les entités et le dépôt `kesh-db`
(verrouiller dans l'ordre unique C-0-8 et C-0-13, créer un brouillon avec son instantané, le supprimer, le verrouiller pour le
dépôt, le marquer déposé, le rouvrir, regeler au dépôt d'une concordance les versions encore rouvertes de l'année
(C-0-16), lire, lister, lire les lignes ; les **index** des lectures du gel, que 84-2
écrit), la lecture des pièces par la sauvegarde (garde `colonnes_storage_path_inventaire_clos`), et le **branchement du
point d'accroche**
`vat_settings::year_has_filed_period` (garde `l_accroche_des_depots_est_branchee_quand_vat_returns_existe`, qui rougit
dès que la table existe).

**Ce qu'elle ne fait pas** : aucune route, aucun écran, aucune trace d'audit (les gestes tracés sont ceux des routes :
84-3a, 84-4a, 84-6a) ; aucun gel (84-2 : faits `GelFacts.vat_returns_filed`, lectures `filed_freeze_facts_in_tx` et
`counted_line_in_rate_range_in_tx` écrites par 84-2 dans le module de cette story, `modification_guard`, taux figés) ;
aucun calcul de XML ni d'en-tête (84-3a, par `vers_vat_return` de 83-5b ; l'en-tête est seulement **stocké** ici) ; pas
l'écriture des pièces (84-6a ; leurs fichiers sont lus par la sauvegarde dès cette story, AC-9.7, parce que la garde
de la sauvegarde l'exige) ; pas la référence RF ni le montant confirmé (sortis de l'epic, C-0-11 : story « Comptabiliser et payer », hors de
l'epic ; les colonnes sont déclarées ici, `NULL`, et aucune fonction de cet epic ne les écrit).

**Le droit** (`droit-tva.md`) : art. 70 LTVA (al. 1 : le décompte se reproduit depuis les livres ; al. 2-3 :
conservation 10 / 20 ans) ; art. 72 LTVA et art. 129 OTVA (correction d'un décompte déposé par une version complète
qui se substitue à la précédente ; concordance annuelle) ; eCH-0217 TVA-0002 (pas de changement de méthode dans une
année déposée : c'est le refus `VAT_YEAR_FILED` de l'Epic 81, que le branchement de l'AC-11 rend effectif).

## Acceptance Criteria

### A. Schéma

**AC-1 — Migration unique, DDL seul.** Un fichier `crates/kesh-db/migrations/20261211000001_vat_returns.sql`
(horodatage postérieur à `20261210000001_account_freezes.sql`, dernière migration de la branche ; à recontrôler à
l'étape 0 contre `epic/tva-3-xml` et `main` : s'il en est apparu une plus récente, prendre l'horodatage suivant et le
dire au Change Log — P8 ne s'applique qu'après la fusion de 84-1) crée **trois** tables, dans cet ordre, par
`CREATE TABLE <nom> (` **sans** `IF NOT EXISTS` (forme qu'exige `absences_admises_epic_37_sont_gardees`,
`crates/kesh-db/src/backup.rs` ; C-3-20 de l'Epic 81) : `vat_returns`, `vat_return_lines`, `vat_return_documents`.
Aucun `INSERT`, `UPDATE`, `REPLACE` ni `DELETE` ; aucune modification d'une table existante ; `kesh_version_min_required`
inchangé, aucun bump Cargo (P1, P2, P2-bis, P3 : aucune opération de la liste). L'en-tête, sur le modèle de
`20261210000001_account_freezes.sql` et `20261203000003_vat_settings.sql`, dit : (a) non breaking et pourquoi ; (b) P7 :
DDL seul, rien à trier ; (c) **le SQL qui la défait** :
`DROP TABLE vat_return_documents; DROP TABLE vat_return_lines; DROP TABLE vat_returns;
DELETE FROM _sqlx_migrations WHERE version = 20261211000001;` ; (d) l'absence admise à l'import (AC-9) ; (e) le DDL
n'étant pas transactionnel sous MariaDB, un échec de la deuxième ou de la troisième instruction laisse les premières
posées (retour par le SQL ci-dessus ou la sauvegarde d'avant la mise à jour) ; (f) **l'étape T0** (AC-1 bis).

**AC-1 bis — T0 : la migration jouée avant tout code.** Avant d'écrire une ligne de Rust, la migration est appliquée sur
une base jetable de la place assignée (dev4, base `kesh_84_1_t0`, jamais 3306 ni les instances 8888/8889) : chaque
contrainte prescrite ci-dessous est acceptée par MariaDB 10.11. Une contrainte refusée (précédent : ERROR 1901 de la
47-1, colonne `AUTO_INCREMENT` interdite dans un `CHECK`) est **retirée**, sa règle tenue par le code (dépôt ou
`kesh-core`) avec un test, et l'écart est écrit au Change Log (« écart constaté au T0 ») et dans la fiche (AC
concerné). Rien n'est écrit dans la migration qui n'ait passé le T0.

**AC-2 — Table `vat_returns`.** Colonnes (noms partagés du fichier d'epic), `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4
COLLATE=utf8mb4_unicode_ci` :

| Colonne | Type | Contrainte / sens |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `year` | `SMALLINT NOT NULL` | année de TVA (civile) ; `CHECK (year BETWEEN 1000 AND 9999)` (comme `vat_years`) |
| `period` | `SMALLINT NOT NULL` | numéro de la période dans l'année selon la périodicité (comme `…/vat-periods/:year/:period`) ; `0` = concordance annuelle ; `CHECK (period BETWEEN 0 AND 12)` |
| `period_start`, `period_end` | `DATE NOT NULL` | bornes **calendaires** de la période (C-1-6) ; `CHECK (period_end >= period_start)` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN (BINARY 'initial', BINARY 'correction', BINARY 'annual'))` |
| `revision` | `INT NOT NULL` | `CHECK (revision >= 1)` |
| `status` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY status IN (BINARY 'draft', BINARY 'filed', BINARY 'reopened', BINARY 'superseded'))` |
| `method` | `VARCHAR(16) NOT NULL` | mêmes trois valeurs et même écriture que `chk_vat_years_method` |
| `periodicity` | `VARCHAR(16) NOT NULL` | mêmes quatre valeurs que `chk_vat_years_periodicity` |
| `consideration` | `VARCHAR(16) NOT NULL` | mêmes deux valeurs que `chk_vat_years_consideration` |
| `figures` | `JSON NOT NULL` | l'instantané des chiffres (AC-5), validé par MariaDB (`json_valid`, posé par l'alias `JSON`) |
| `rounding_5ct` | `BOOLEAN NOT NULL` | arrondi aux 5 centimes de l'instantané |
| `xml_sha256` | `CHAR(64) NULL` | `CHECK (xml_sha256 IS NULL OR BINARY xml_sha256 REGEXP '^[0-9a-f]{64}$')` ; posé au dépôt (84-3a) |
| `rf_reference` | `VARCHAR(25) NULL` | référence SCOR normalisée, sans blanc : `CHECK (rf_reference IS NULL OR BINARY rf_reference REGEXP '^RF[0-9]{2}[0-9A-Z]{1,21}$')` ; écrite hors de l'epic (C-0-11) ; le chiffre de contrôle sera du code de cette story-là ; `NULL` dans tout l'epic |
| `amount_due` | `DECIMAL(19,4) NULL` | montant **confirmé** par l'utilisateur, écrit hors de l'epic (C-0-11), signé : dû à l'AFC positif, remboursement négatif ; `NULL` tant que non confirmé, soit dans tout l'epic (C-1-8) |
| `filed_at` | `DATETIME(3) NULL` | |
| `filed_by` | `BIGINT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `supersedes_id` | `BIGINT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` ; `UNIQUE (supersedes_id)` (une version n'est remplacée que par une seule) |
| `settlement_entry_id` | `BIGINT NULL` | FK `journal_entries(id)` `ON DELETE RESTRICT` (écrit hors de l'epic, C-0-3) |
| `reopened_at` | `DATETIME(3) NULL` | |
| `reopened_by` | `BIGINT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `reopen_reason` | `VARCHAR(500) NULL` | `CHECK (reopen_reason IS NULL OR CHAR_LENGTH(TRIM(reopen_reason)) > 0)` |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste (convention de `vat_years`) |
| `created_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | |
| `created_by` | `BIGINT NOT NULL` | FK `users(id)` `ON DELETE RESTRICT` |
| `updated_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)` | |
| `current_slot` | `VARCHAR(8) GENERATED ALWAYS AS (CASE WHEN status IN ('filed','reopened') THEN 'current' WHEN status = 'draft' THEN 'draft' ELSE NULL END) VIRTUAL` | colonne synthétique de l'unicité partielle (C-1-3) |

Contraintes croisées (table-level), **volontairement lâches** pour ne jamais devoir les élargir (C-1-4) :

- `chk_vat_returns_annual` : `(BINARY kind = BINARY 'annual') = (period = 0)` ;
- `chk_vat_returns_initial` : `BINARY kind <> BINARY 'initial' OR (supersedes_id IS NULL AND revision = 1)` ;
- `chk_vat_returns_filed` : `BINARY status = BINARY 'draft'` ⇒ `filed_at IS NULL AND filed_by IS NULL` ; sinon
  `filed_at IS NOT NULL AND filed_by IS NOT NULL` ;
- `chk_vat_returns_reopened` : `BINARY status <> BINARY 'reopened' OR (reopened_at IS NOT NULL AND reopened_by IS NOT
  NULL AND reopen_reason IS NOT NULL)`.

**Unicité « au plus une version déposée et non remplacée par période »** (et au plus un brouillon) :
`UNIQUE uq_vat_returns_slot (company_id, year, period, current_slot)` — patron de `active_uniq`,
`20260513000001_reconciliation_rules.sql:54,68` (UNIQUE sur colonne `VIRTUAL`, MariaDB ≥ 10.6, compose épinglé en
10.11) ; `NULL` (statut `superseded`) n'entre pas dans l'unicité. La clé ne porte **pas** `kind` (C-1-3) : `initial` et
`correction` sont deux versions du décompte d'une même période, `annual` se distingue par `period = 0`
(`chk_vat_returns_annual`). Index : `idx_vat_returns_company_status_period (company_id, status, period_start,
period_end)` (lecture « déposés couvrant une date » de 84-2, portée b — **les quatre colonnes** qu'attend 84-2,
Dépendances 2 : la migration ne se modifie plus après la fusion, P8) ; la clé unique sert la lecture par société,
année, période.

Pas de `CHECK supersedes_id <> id` (colonne `AUTO_INCREMENT` interdite, ERROR 1901) : la règle est du dépôt (AC-7).

**AC-3 — Table `vat_return_lines`.** Une ligne par **(ligne d'écriture comptée, chiffre, taux)** (C-1-1) :

| Colonne | Type | Contrainte / sens |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `vat_return_id` | `BIGINT NOT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` (C-1-9) |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` ; égale à celle du décompte (gardé par le dépôt, AC-7) |
| `journal_entry_id` | `BIGINT NOT NULL` | **sans** clé étrangère (C-1-2) |
| `journal_entry_line_id` | `BIGINT NOT NULL` | **sans** clé étrangère (nom partagé) ; **informatif** : il peut désigner une ligne remplacée par un `PUT` d'attributs permis ou réécrite après une réouverture — le gel lit `journal_entry_id` (84-2, Dépendances 3 ; documenté au doc-comment de l'entité) |
| `entry_number` | `BIGINT NOT NULL` | numéro de l'écriture, par valeur — **colonne ajoutée** aux noms partagés (C-1-1) |
| `entry_date` | `DATE NOT NULL` | |
| `account_id` | `BIGINT NOT NULL` | sans clé étrangère (C-1-2) |
| `account_number` | `VARCHAR(32) NOT NULL` | par valeur (C-1-10) |
| `vat_code_id` | `BIGINT NOT NULL` | sans clé étrangère (C-1-2) |
| `vat_code` | `VARCHAR(32) NOT NULL` | par valeur |
| `rate_category` | `VARCHAR(32) NULL` | catégorie de taux du code, par valeur — **colonne ajoutée** (C-1-1 : pour `VAT_RATE_FROZEN`, 84-2) |
| `vat_role` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY vat_role IN (BINARY 'base', BINARY 'tax', BINARY 'base_deferred', BINARY 'tax_deferred'))` (les quatre valeurs de `chk_jel_vat_role`, principe 7) |
| `line_amount` | `DECIMAL(19,4) NOT NULL` | montant signé de la ligne, débit − crédit — **colonne ajoutée** (C-1-1) |
| `form_box` | `SMALLINT NULL` | chiffre du décompte suisse ; `NULL` = ligne comptée **sans contribution** ; `CHECK (form_box IS NULL OR form_box BETWEEN 100 AND 999)` (comme `chk_vat_codes_form_box`) |
| `rate` | `DECIMAL(5,2) NULL` | taux de la contribution (ventes imposables et acquisitions), sinon `NULL` |
| `amount` | `DECIMAL(19,4) NOT NULL` | somme des contributions **impôt** de la ligne à (chiffre, taux) |
| `base_amount` | `DECIMAL(19,4) NOT NULL` | somme des contributions **base** de la ligne à (chiffre, taux) |

`CHECK (form_box IS NOT NULL OR (rate IS NULL AND amount = 0 AND base_amount = 0))`. Index :
`idx_vat_return_lines_company_entry (company_id, journal_entry_id)` (écritures comptées, 84-2, portée a) et
`idx_vat_return_lines_company_category_date (company_id, rate_category, entry_date)` (taux figés, 84-2 : la catégorie
**par valeur**, juridiction suisse par construction — l'instantané ne porte que des lignes de codes `CH`, la lecture
du formulaire filtrant à la source ; à 84-2 de la lire plutôt que de joindre `vat_codes`, « À reprendre » du rapport
de validation P1) ; la FK pose l'index de `vat_return_id`.

**AC-4 — Table `vat_return_documents`.** Schéma posé ici (P8 : il ne bougera plus), écrit par 84-6a :

| Colonne | Type | Contrainte |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | clé primaire |
| `vat_return_id` | `BIGINT NOT NULL` | FK `vat_returns(id)` `ON DELETE RESTRICT` |
| `company_id` | `BIGINT NOT NULL` | FK `companies(id)` `ON DELETE RESTRICT` |
| `kind` | `VARCHAR(16) NOT NULL` | `CHECK (BINARY kind IN (BINARY 'xml_sent', BINARY 'portal_pdf', BINARY 'other'))` |
| `storage_path` | `VARCHAR(512) NOT NULL` | chemin relatif au dossier des documents (patron `imported_supplier_invoices.storage_path`) ; `CHECK (CHAR_LENGTH(TRIM(storage_path)) > 0)` |
| `original_filename` | `VARCHAR(255) NOT NULL` | `CHECK (CHAR_LENGTH(TRIM(original_filename)) > 0)` |
| `mime_type` | `VARCHAR(100) NOT NULL` | |
| `size_bytes` | `BIGINT NOT NULL` | `CHECK (size_bytes >= 0)` |
| `sha256` | `CHAR(64) NOT NULL` | `CHECK (BINARY sha256 REGEXP '^[0-9a-f]{64}$')` ; `UNIQUE (vat_return_id, sha256)` (C-1-11) |
| `uploaded_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | |
| `uploaded_by` | `BIGINT NOT NULL` | FK `users(id)` `ON DELETE RESTRICT` |

**Aucune suppression** : ni fonction de dépôt, ni route (84-6a), et la FK `RESTRICT` empêche de supprimer un décompte
qui porte une pièce. `company_id` égale celle du décompte (gardé par le dépôt de 84-6a, comme pour les lignes) ;
`storage_path` suit la forme `<sha256>.<ext>` qu'exige la sauvegarde (`classer_les_pieces`,
`kesh-api/src/admin_backup/export.rs:208` : un préfixe qui n'est pas l'empreinte est une anomalie) — règle du code de
84-6a, sans `CHECK` (patron `imported_supplier_invoices`).

**Test SQL direct** (`crates/kesh-db/tests/vat_returns_schema.rs`, `#[sqlx::test(migrations = "./test-schema")]`, patron
`vat_settings_schema.rs`) : pour **chaque** contrainte des AC-2 à AC-4, une ligne qui la viole est refusée (valeur
d'énumération inconnue, casse comprise — `'Filed'` : `BINARY` —, année 999 et 10000, période 13 et −1, `period_end`
avant `period_start`, `annual` en période 3 et `initial` en période 0, `initial` à la révision 2 ou avec
`supersedes_id`, `filed` sans `filed_at`, `draft` avec `filed_at`, `reopened` sans motif, motif blanc, `xml_sha256` en
majuscules ou de 63 caractères, `rf_reference` avec un blanc ou en minuscules, JSON invalide, `vat_role` inconnu,
`form_box` 99 et 1000, ligne sans chiffre portant un montant, pièce de genre inconnu, `sha256` invalide, taille
négative, doublon `(vat_return_id, sha256)`) ; et l'**unicité partielle** : deux `filed` de la même période refusés ;
`filed` + `reopened` refusés ; `reopened` + `draft` admis ; deux `draft` refusés ; `filed` + `superseded` × 2 admis ; la
même période dans une **autre société** ou une **autre année** admise ; `annual` (période 0) et `initial` période 1 de
la même année admis ensemble ; deux pointeurs `supersedes_id` vers la même version refusés.

### B. Domaine pur (`kesh-core`)

**AC-5 — Module `crates/kesh-core/src/accounting/vat_returns.rs`** (tests dans `vat_returns_tests.rs`, patron
`vat_form.rs` / `vat_form_tests.rs`), déclaré dans `accounting/mod.rs` :

1. `VatReturnKind { Initial, Correction, Annual }` et `VatReturnStatus { Draft, Filed, Reopened, Superseded }`, avec
   `ALL`, `as_str`, `FromStr` (patron `VatPeriodicity`, `vat_settings.rs:46-80`) ; jetons identiques à ceux des `CHECK`
   (un test lit le texte de la migration et vérifie que chaque `as_str` de `ALL` y figure entre quotes, et réciproquement
   que les `CHECK` de `kind` et `status` ne portent pas d'autre valeur — garde d'alignement Rust ↔ SQL).
2. **Transitions** : `VatReturnStatus::peut_passer_a(self, vers) -> bool`, vrai pour **exactement** quatre couples :
   `Draft → Filed`, `Filed → Reopened`, `Reopened → Superseded`, et `Reopened → Filed` — cette dernière **seulement au
   dépôt d'une concordance annuelle**, qui regèle les versions encore rouvertes de l'année (C-0-16 ; écrite par la seule
   `mark_reopened_refiled_in_tx`, AC-7). Test exhaustif des seize couples : quatre vrais, douze faux (dont `Filed →
   Draft`, `Superseded → Filed`, `Superseded → Reopened` et les quatre couples d'un statut vers lui-même). La suppression
   n'est pas une transition : `est_supprimable(self) -> bool` vrai pour `Draft` seul.
3. **Règles de création d'un brouillon**, fonction pure `controler_creation(demande, existants) -> Result<i32, RefusDecompte>`
   qui rend la `revision` à poser : `demande` = genre, année, période, et, pour une correction, la version remplacée
   (`id`, statut, genre, année, période, révision) ; `existants` = les versions de la même société, année et période
   (`VersionExistante { id, status, revision }`). **Refus typés** (enum `RefusDecompte`, données comprises, `as_str`
   stable = le code ; C-1-17), contrôlés **dans cet ordre** (le premier qui s'applique), pour que les routes rendent
   les codes et les `details` que leurs fiches fixent (84-3a C-3a-4/C-3a-5, 84-4a AC-8 étapes 3-4) :

   | Ordre | Cas | Refus | Code |
   |---|---|---|---|
   | 1 | `Annual` hors période 0, ou `Initial`/`Correction` en période 0 | `GenreIncompatible` | `VAT_RETURN_KIND_MISMATCH` |
   | 2 | `Initial` alors qu'une version a déjà été déposée (`filed`, `reopened` ou `superseded`) ; `Annual` alors qu'une concordance de l'année a déjà été déposée | `DejaDepose { existing_id, status, revision }` (la version non brouillon de plus haute révision) | `VAT_RETURN_ALREADY_FILED` |
   | 3 | `Correction` sans version remplacée, ou version remplacée non `reopened` | `NonCorrigeable { status, kind, revision }` | `VAT_RETURN_NOT_CORRECTABLE` (le code de 84-4a, AC-8 étape 3 ; `VAT_RETURN_NOT_REOPENABLE` reste celui de la **réouverture**, item 3 bis) |
   | 4 | `Correction` dont la version remplacée est d'une autre année ou période, ou de genre `annual` | `PeriodeDifferente` | `VAT_RETURN_PERIOD_MISMATCH` (défense : inatteignable par la route de 84-4a, qui part de la version rouverte) |
   | 5 | un brouillon existe déjà pour la période (tout genre) | `BrouillonExistant { existing_id }` | `VAT_RETURN_DRAFT_EXISTS` (C-1-12, C-3a-4) |

   Révision rendue : 1 pour `Initial` et `Annual`, révision remplacée + 1 pour `Correction`. **Hors de cette fonction, qui ne voit que la période** : le refus d'une concordance tant qu'un brouillon attend dans une
   période de l'année (C-0-14) est de 84-5, qui lit `list_by_year` ; et aucun refus ne dépend d'une concordance déjà déposée
   (C-0-12 : une période reste rouvrable et rectifiable après elle ; seule la concordance ne se corrige plus). Une table de cas par refus,
   un cas admis par genre, et un cas par paire de refus simultanés qui vérifie l'ordre (ex. `Initial` sur une période
   qui a une version `reopened` **et** un brouillon rectificatif → `DejaDepose`, comme le veut 84-4a).

3 bis. **Refus des transitions** (même enum, mêmes règles) : `Immuable { status }` → `VAT_RETURN_IMMUTABLE`
   (suppression d'un non-brouillon) ; `DejaDepose` → `VAT_RETURN_ALREADY_FILED` (dépôt d'un non-brouillon ;
   `existing_id` = l'id visé, avec son `status` et sa `revision`) ;
   `NonRouvrable { status, kind }` → `VAT_RETURN_NOT_REOPENABLE` (réouverture d'un non-`filed`, **ou d'un `annual`** :
   une concordance annuelle ne se corrige plus — conception § 4, art. 72 LTVA ; 84-4a AC-3 `annual_not_correctable`) ;
   le refus ne porte **pas** de `reason` : 84-4a démêle `NonRouvrable` et `NonCorrigeable` avant le bras générique et
   calcule `details.reason` à partir du statut et du genre portés par le refus ;
   `MotifRequis` → `VAT_RETURN_REOPEN_REASON_REQUIRED`. Fonction pure `controler_reouverture(status, kind) ->
   Result<(), RefusDecompte>` (testée sur les douze couples statut × genre).
4. **Instantané** : `InstantaneDecompte` (persisté dans `vat_returns.figures`) et `LigneInstantanee` (persistée dans
   `vat_return_lines`), `Serialize + Deserialize`, **formats propres, découplés de la sérialisation d'API de
   `FormulaireTva`** (C-1-5) : clé `format` (entier, `1`), puis période (`year`, `number`, `periodicity`, bornes
   calendaires, bornes assujetties, `provisional`), `method`, `consideration`, `roundPayableTo5ct`, `figures`
   (chiffre → montant), `suppliesPerRate`, `acquisitions`, `totals` (`taxDue`, `inputTax`, `payable`, `payableRounded`,
   `acquisitionBase`, `acquisitionTax`), `warnings` (`code`, `lineId`, `category`, `date`, `box`, `expected`, `found`,
   `blocking`), `corrections`, `nonDeductible`, et **`header`** — l'en-tête figé du XML (`EnteteFige { uid, organisationName,
   generationTime, productVersion, text280 }` : UID tel qu'écrit dans le XML, nom de la société, instant de génération
   en secondes Unix UTC, version du binaire, texte du chiffre 280 facultatif), que 84-3a calcule à la création du
   brouillon et que 84-1 **stocke seulement** (C-3a-1 de 84-3a, AC-8 de 84-4a : le XML de l'instantané est déterministe,
   aucune autre colonne ne peut le porter) ; si 84-3a lui ajoute un champ avant sa fusion, le `format` reste `1` (aucun
   décompte n'est encore publié) — tous montants en **chaînes décimales** (feature `serde-str` de `rust_decimal`,
   `kesh-core/Cargo.toml:21`). La lecture d'un `format` inconnu est une erreur (jamais un défaut). Les structures ne portent **pas** `deny_unknown_fields`, et tout champ que 84-3a ou 84-5 ajoute avant la fusion (84-5 : `annual`) est une `Option` à `#[serde(default)]`, afin qu'un instantané du `format` 1 écrit sans lui se relise (le champ obligatoire `header` est la seule exception, posé ici). `InstantaneDecompte`
   et `LigneInstantanee` dérivent `PartialEq, Eq` (comparaison du brouillon périmé, 84-3a C-3a-6).
5. **Conversion aller** `instantane_du_formulaire(f: &FormulaireTva, codes: &HashMap<i64, CodeDuFormulaire>, header:
   EnteteFige) -> Result<(InstantaneDecompte, Vec<LigneInstantanee>), ErreurInstantane>`, pure : elle **déstructure `FormulaireTva`
   et `LigneDuFormulaire` sans `..`** (un champ ajouté par une story de l'Epic 83 casse la compilation : il faut le persister ou
le déclarer écarté, C-1-5 ; **écartés d'emblée** pour `LigneDuFormulaire` : `journal`, `description`, `account_name`,
`vat_group`, `declared_base` — affichage et contrôle de saisie, que le grand livre redonne, hors de la reproductibilité
de l'art. 70 al. 1) ; chaque `LigneDuFormulaire` donne une `LigneInstantanee` par couple (chiffre, taux) de ses
   contributions, dans l'ordre (chiffre croissant, taux décroissant, `None` en dernier), `amount` = Σ des parts `Tax`,
   `base_amount` = Σ des parts `Base` ; une ligne sans contribution donne **une** ligne `form_box = None`, montants nuls ;
   `line_amount = debit − credit` (répété sur chaque ligne d'instantané d'une même ligne d'écriture : **il ne se somme pas** ; la reproductibilité se lit sur `amount` et `base_amount`) ; `rate_category` lu de `codes[vat_code_id].lu.rate_category` (`None` si le code est
   absent de la table : la ligne est alors gardée, `vat_code` vide comme dans le formulaire). Erreur si un montant porte
   plus de quatre décimales ou sort de `DECIMAL(19,4)`, si un taux sort de `DECIMAL(5,2)` (jamais d'arrondi muet en
   base), ou si un code dépasse 32 caractères.
6. **Conversion retour** `formulaire_de_l_instantane(i: &InstantaneDecompte) -> FormulaireTva` (lignes vides ; le `code` d'un avertissement se relit par une recherche dans `CodeAvertissementFormulaire::ALL` sur `as_str()` — cette énumération n'a pas de `FromStr`, et `vat_form.rs` ne se modifie pas — ; un code inconnu est une `ErreurInstantane`, jamais un défaut ; test : les neuf codes font l'aller-retour) : la forme
   que lit `vers_vat_return` de 83-5b, pour que 84-3a écrive le XML **de l'instantané** sans recalcul et par un seul
   chemin (DRY) ; l'en-tête se lit à `i.header`. 84-3a compare les lignes d'un recalcul par la même conversion aller
   (jamais une seconde).
7. **Tests de fidélité** (`vat_returns_tests.rs`, avec le générateur `vat_form_generateur`, feature `test-support`) :
   (a) aller-retour : `formulaire_de_l_instantane(instantane_du_formulaire(f, codes, h).0) == f` lignes retirées, et
   l'en-tête relu égal à `h`, sur le générateur et sur trois cas écrits ; (b) JSON : sérialiser puis relire rend l'égalité, et un montant
   `0.0001`/`12345678901234.5678` survit sans perte ; (c) **reproductibilité** : pour chaque chiffre fixe (sans taux) du
   formulaire autre que les chiffres dérivés (289, 299, 500, 510), Σ(`amount` + `base_amount`) des lignes de ce chiffre
   et sans taux égale `figures[chiffre]` ; pour chaque (chiffre, taux, catégorie) — la clé de `suppliesPerRate` et
   d'`acquisitions`, `vat_form.rs:1033`, catégorie `rate_category` de la ligne, `""` si absente —, Σ `base_amount` et
   Σ `amount` égalent la ligne de `suppliesPerRate` ou la somme des lignes d'`acquisitions` de cette clé ; (d) une base portant **deux lignes de TVA** de
   taux différents dans le même groupe donne les bonnes lignes ; (e) une ligne sans contribution (base d'achat,
   `SANS_CONTRIBUTION_ADMISE`) donne sa ligne `form_box = None` ; (f) chaque erreur de l'item 5 provoquée.

### C. Persistance (`kesh-db`)

**AC-6 — Entités.** `crates/kesh-db/src/entities/vat_return.rs` (déclaré dans `entities/mod.rs`) :
`VatReturnRecord`, `VatReturnLineRecord`, `VatReturnDocumentRecord` (`sqlx::FromRow`, chaînes pour les énumérations,
accesseurs `kind()`, `status()`, `method()`, `periodicity()`, `consideration()`, `instantane()` qui rendent les types de
`kesh-core` ou `DbError::Invariant` sur une valeur inconnue — patron `VatYear::reglage()`,
`entities/vat_settings.rs`), et `VatReturnLineRecord::ligne() -> Result<LigneInstantanee, DbError>` (comparaison du
brouillon périmé par 84-3a). Suffixe `Record` (C-1-7) : `kesh_vat::model::VatReturn` existe et 84-3a importe les deux.
`current_slot` n'est pas lu. `figures` se lit en texte (`CAST(figures AS CHAR) AS figures_json`, patron `bank_profiles.rs:22` : MariaDB sert `JSON` comme du texte) et se désérialise dans l'accesseur ; chaque `SELECT` du dépôt nomme ses colonnes.

**AC-7 — Dépôt `crates/kesh-db/src/repositories/vat_returns.rs`** (déclaré dans `repositories/mod.rs`). Toutes les
fonctions exigent `company_id` ; une ligne d'une autre société est **indiscernable** d'une ligne absente
(`NotFound` / `None` ; la route le rend `404 VAT_RETURN_NOT_FOUND`, C-0-10 : Kesh a des codes `*_NOT_FOUND` dédiés,
`INVOICE_NOT_FOUND` et une dizaine d'autres dans `kesh-api/src`). Refus de règle : **variant typé neuf**
`DbError::VatReturnRefused(RefusDecompte)` (C-1-17), jamais `IllegalStateTransition(String)` — dont le `Display` est
« log-only » (`errors.rs:1576-1586`) et que le mappeur rend en `409 ILLEGAL_STATE_TRANSITION` générique
(`kesh-api/src/errors.rs:7992`) : un code stable passé en chaîne serait perdu à la première route qui oublie de le
démêler. Cette story ajoute au mappeur de `kesh-api/src/errors.rs` le bras de ce variant : `409`, `code` =
`refus.as_str()`, `details` tirés des données du refus (`existingId`, `status`, `kind`, `revision` en camelCase),
message par la clé **existante** `error-illegal-state` (aucune clé neuve ; 84-3a et 84-4a posent les messages
propres et leurs `details` complémentaires) ; le bras s'écrit comme une **table** (fonction `vat_return_db_refusal`,
patron `vat_recoding_db_refusal`, `kesh-api/src/errors.rs:2146`, une seule source pour le code et les `details`), et le
variant s'inscrit aussi dans le `match` exhaustif de `DbError::error_code()` (`kesh-db/src/errors.rs`, ~l. 3365 :
`Self::VatReturnRefused(r) => r.as_str()`), faute de quoi la compilation échoue ; test du bras par refus. Version périmée : `OptimisticLockConflict`.

**Horloge** : aucun horodatage d'une transition ne vient du serveur SQL. `created_at`, `filed_at` et `reopened_at`
sont passés par l'appelant (horloge injectable de l'API, `kesh-api/src/horloge.rs:21`, convertie en `NaiveDateTime`
UTC) — 84-3a C-3a-7, 84-4a AC-4 « jamais l'heure système » ; les `DEFAULT CURRENT_TIMESTAMP(3)` de la migration ne
servent qu'aux insertions SQL directes des tests ; `updated_at` reste celui du serveur (technique).

**Ordre unique des verrous (C-0-8, précisé par C-0-13)**, pris **par le dépôt lui-même** (prendre deux fois la sentinelle
dans une transaction est sans effet, si bien qu'une route qui l'a déjà prise reste juste) : **rang 1** ligne `companies` de la
société, `FOR UPDATE` (`bank_accounts::acquire_company_sentinel_lock`, `bank_accounts.rs:2165`) ; **rang 2** ligne `vat_years
(company_id, year)`, `FOR UPDATE` (aucune ligne : verrou d'intervalle, sans effet utile ni nuisible) ; **rang 3** **pour le dépôt
seulement**, les exercices qui chevauchent `[period_start, period_end]`, `FOR UPDATE`, par `start_date` croissant (ordre de
la clôture ; 84-2, Dépendances 5), **avant** `vat_returns` (C-0-13) : un écrivain du journal tient l'exercice puis lit
`vat_returns` en partagé ; un dépôt qui tiendrait la ligne du brouillon avant d'attendre l'exercice ferait avec lui un
cycle certain, au lieu de simplement attendre que l'écrivain ait fini ; **rang 4** **toutes** les versions `vat_returns
(company_id, year, period)`, `FOR UPDATE` — **pour le dépôt d'une concordance `annual`, toutes les versions de l'année
`(company_id, year)`**, périodes 1 à 12 comprises (C-0-16 : la regel des périodes rouvertes, `mark_reopened_refiled_in_tx`,
les écrit sans verrou neuf, si bien que l'ordre reste une sous-suite — versions des autres périodes avant les écritures) — (dans l'ordre de l'index, sans exigence d'ordre entre elles : tout geste qui
change un statut tient déjà la sentinelle, et les écrivains du journal ne lisent ces lignes qu'en partagé) ; **rang 5** pour le
dépôt seulement, les écritures comptées (`journal_entries`, `FOR UPDATE`, par `id` croissant, lues par paquets bornés
dans l'ordre). **Un geste saute les rangs qui ne le concernent pas, il ne les inverse jamais** (C-0-13 : sous-suite du
même ordre) : seul le dépôt prend les rangs 3 et 5. **Aucune lecture consistante (sans verrou) avant la fin de ces
verrous** : sous REPEATABLE READ, la vue de la transaction naît à la première lecture sans verrou ; une lecture ordinaire
faite avant d'attendre figerait une vue antérieure aux commits de l'attente, et le recalcul de 84-3a ne verrait pas une
écriture commitée pendant l'attente. Cela vaut aussi pour les lignes du brouillon qui donnent les écritures à verrouiller
(rang 5) : lues en `LOCK IN SHARE MODE`, jamais par un `SELECT` ordinaire ni par une sous-requête sans clause de verrou
(une sous-requête d'un `SELECT … FOR UPDATE` se lit sans verrou). Les fonctions qui reçoivent un `id` (et non l'année)
localisent `(year, period, period_start, period_end)` par une lecture **verrouillante** (`LOCK IN SHARE MODE`, qui ne crée
pas de vue) de la ligne `id`, prise **juste après** la sentinelle : seul écart à l'ordre littéral de C-0-8 (un verrou
partagé sur cette ligne avant `vat_years`), sans cycle possible, puisque tout geste qui change un statut tient déjà la
sentinelle et que les écrivains du journal (84-2) ne lisent `vat_returns` qu'en partagé, sans jamais demander `vat_years`
ni la sentinelle d'un geste de statut ; les bornes ne changent jamais après la création, la relecture sous verrou ne
fait que figer la ligne. Un helper interne unique pose les rangs 1, 2, (3) et 4 pour tous les gestes (DRY). Fonctions :

| Fonction | Contrat |
|---|---|
| `lock_for_update_in_tx(tx, company_id, id) -> VatReturnRecord` | rangs 1, 2 et 4 de l'ordre ci-dessus ; elle prend **elle-même** la sentinelle (rang 1) : 84-6a et les autres appelants ne l'appellent pas séparément (localisation de `(year, period)` par lecture verrouillante après la sentinelle), rend la ligne `id` verrouillée ; `NotFound` pour un `id` absent ou d'une autre société (la sentinelle prise, rien d'autre). Le nom qu'attend 84-6a (Dépendances) ; employé par toutes les transitions ci-dessous et par les routes qui contrôlent une version sur la ligne verrouillée (84-4a AC-8 étape 5) |
| `create_draft_in_tx(tx, company_id, user_id, created_at, kind, supersedes_id, &InstantaneDecompte, &[LigneInstantanee]) -> VatReturnRecord` | rangs 1, 2 et 4 (année et période **tirées de l'instantané**) ; version remplacée d'une autre société ou d'une autre période → `NotFound` (elle n'est pas parmi les versions verrouillées de la période, qui seules sont lues) ; `controler_creation` (AC-5.3) ; insère la ligne (année, période, bornes, réglages et arrondi **tirés de l'instantané**, jamais d'un second argument ; `created_at` de l'appelant) puis ses lignes, `company_id` de chaque ligne = celui du décompte ; l'unicité partielle reste une défense (`UniqueConstraintViolation`, inatteignable sous la sentinelle) |
| `delete_draft_in_tx(tx, company_id, id, expected_version)` | `lock_for_update_in_tx` ; brouillon seulement (`Immuable`, `VAT_RETURN_IMMUTABLE`, sinon) ; version ; supprime ses lignes **puis** la ligne (FK `RESTRICT`, C-1-9) ; un brouillon portant une pièce est refusé par la FK (`ForeignKeyViolation`, 84-6a décide de l'en garder). *(84-3a, revue de code P1, L6 : rend désormais le brouillon supprimé, `Result<VatReturnRecord, DbError>`, lu sous verrou, pour l'audit de l'appelant sans second verrou.)* |
| `lock_for_filing_in_tx(tx, company_id, id, expected_version) -> VatReturnRecord` | rangs 1 à 5 : d'abord les rangs 1 à 4 (sentinelle, `vat_years`, **exercices chevauchant `[period_start, period_end]`** puis versions de la période — **toutes les versions de l'année `(company_id, year)` pour un décompte `annual`**, C-0-16 —, dans cet ordre) ; contrôle statut `draft` (`DejaDepose { existing_id = l'id visé, status, revision }`, `VAT_RETURN_ALREADY_FILED`, sinon) et version ; puis rang 5 : écritures comptées (`journal_entries` des lignes du brouillon, lues en `LOCK IN SHARE MODE`, puis `FOR UPDATE`, `id` croissant). **Toutes ses lectures sont verrouillantes** : l'appelant (84-3a) l'appelle avant toute lecture ordinaire de la transaction, puis recalcule le formulaire sur la même transaction — une création codée concurrente, qui tient l'exercice de sa date, est soit commitée avant (vue par le recalcul), soit après (elle lit alors `filed` et refuse, 84-2). Ordre documenté au doc-comment (C-0-8 et C-0-13, qui remplacent C-1-13) |
| `mark_filed_in_tx(tx, company_id, id, user_id, filed_at: NaiveDateTime, xml_sha256: Option<&str>)` | à appeler après `lock_for_filing_in_tx` dans la même transaction, **sans s'y fier** : elle relit la ligne `FOR UPDATE` et ne pose le statut que par un `UPDATE … WHERE status = 'draft'` dont le nombre de lignes touchées est vérifié (un appel hors dépôt verrouillé ou rejoué rend `DejaDepose`, jamais un second dépôt) ; transition `Draft → Filed` par `peut_passer_a` ; si `supersedes_id` : la version remplacée passe **d'abord** `Reopened → Superseded` (même société, année, période ; sinon `NonCorrigeable`), **puis** le brouillon `Filed` (l'ordre tient l'unicité partielle) ; `filed_at` de l'appelant (horloge injectable, C-1-14), `filed_by`, `xml_sha256`, `version + 1` |
| `mark_reopened_in_tx(tx, company_id, id, expected_version, user_id, reopened_at: NaiveDateTime, reason)` | `lock_for_update_in_tx` ; `controler_reouverture` (AC-5.3 bis : `filed` de genre `initial` ou `correction` seulement, `NonRouvrable` sinon) ; version ; motif non blanc (`MotifRequis` sinon ; la route le refuse avant en `400`, 84-4a AC-2) ; `reopened_at` de l'appelant, `reopened_by`, `reopen_reason`, `version + 1` (pour 84-4a ; le rôle Administrateur est de la route). Sur une version `filed` **regelée par une concordance** (C-0-16, C-0-12 : une période regelée se rouvre de nouveau), elle **remplace** les trois colonnes de réouverture que la regel avait laissées : la première réouverture reste à l'audit (`vat_return.reopened`, 84-4a), et le `reopened_at` neuf dépasse le `filed_at` de la concordance, d'où l'exception du gel (84-2) |
| `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id) -> Vec<VatReturnRecord>` | transition `Reopened → Filed` (C-0-16), appelée par 84-5 seule, au dépôt d'une concordance : **après** `lock_for_filing_in_tx` de ce décompte `annual` (dont le rang 4 a verrouillé toutes les versions de l'année) et `mark_filed_in_tx`, dans la même transaction, **sans verrou neuf** ; vérifie d'abord que `annual_id` désigne un décompte `filed` de genre `annual` de la même société et de la même année (relu `FOR UPDATE`, comme `mark_filed_in_tx`, et non par une lecture ordinaire), sinon refus typé (`NotFound` pour un `id` absent ou d'une autre société ; `DbError::VatReturnRefused` — `GenreIncompatible` pour un genre autre qu'`annual` ou une autre année, `Immuable { status }` pour une concordance non `filed`) ; puis lit les identifiants des versions `reopened` de l'année (`SELECT id … WHERE company_id = ? AND year = ? AND period >= 1 AND status = 'reopened' FOR UPDATE` : déjà tenues, le rang 4 les a verrouillées ; cette lecture **précède** l'`UPDATE`, qui ôte le statut qui les désigne) et les passe par `UPDATE vat_returns SET status = 'filed', version = version + 1 WHERE company_id = ? AND year = ? AND period >= 1 AND status = 'reopened'` (nombre de lignes touchées égal au nombre lu ; statuts par `VatReturnStatus::…as_str()`, jamais un littéral) ; `reopened_at`, `reopened_by`, `reopen_reason`, `filed_at`, `filed_by` **inchangés** (historique ; la borne `reopened_at > filed_at` du gel de 84-2) ; rend les versions regelées (vide si aucune), relues par identifiant, `FOR UPDATE`, après l'`UPDATE`. Une version `filed` d'une autre période, une `superseded`, un brouillon et toute version d'une autre année ou société restent intacts |
| `find_by_id(acq, company_id, id) -> Option<VatReturnRecord>` | |
| `list_by_year(acq, company_id, year) -> Vec<VatReturnRecord>` | triée par `period`, puis `revision`, puis `id` |
| `find_current_for_period(acq, company_id, year, period) -> Option<VatReturnRecord>` | la version `filed` ou `reopened` (au plus une, AC-2) |
| `list_lines(acq, company_id, vat_return_id) -> Vec<VatReturnLineRecord>` | triée par `entry_date`, `entry_number`, `journal_entry_line_id`, `form_box` (`NULL` en dernier), `rate` décroissant ; vide pour un décompte d'une autre société |
| `list_all_by_company`, `list_all_lines_by_company`, `list_all_documents_by_company` (pool) | lectures de l'export de souveraineté (AC-10), triées par `id` |

Le module porte un doc-comment de tête (multi-société, ordre des verrous, et l'**inventaire clos des écritures
d'une ligne non brouillon**, C-1-18) : « un décompte déposé ne se réécrit jamais » veut dire qu'aucune fonction ne
modifie, sur une ligne `filed`, `reopened` ou `superseded`, ni l'instantané (`figures`, `rounding_5ct`, `method`,
`periodicity`, `consideration`, lignes), ni la période (`year`, `period`, bornes), ni le dépôt (`kind`, `revision`,
`supersedes_id`, `filed_at`, `filed_by`, `xml_sha256`, `created_*`), ni la réouverture une fois posée, **tant que la version n'est pas rouverte de nouveau** (seule `mark_reopened_in_tx` la remplace, sur une version `filed` regelée ; l'instant et le motif remplacés doivent être consignés à l'audit `vat_return.reopened` par 84-4a : la ligne ne les garde plus) ; **seules**
écritures admises après le dépôt : les trois transitions (`filed → reopened`, `reopened → superseded`, et
`reopened → filed` au dépôt d'une concordance annuelle, C-0-16 ; colonnes de statut, de réouverture — posées par la
première (remplacées si la version regelée est rouverte de nouveau), laissées telles par la troisième — et `version`), et les colonnes `rf_reference`, `amount_due` et `settlement_entry_id`, écrites par la
story « Comptabiliser et payer » (hors de l'epic, C-0-3, C-0-11 ; aucune fonction de cet epic n'y touche). Toute fonction
neuve qui écrit `vat_returns` s'inscrit à cet inventaire. Aucune ligne de `vat_return_lines` d'un non-brouillon ne
s'écrit ni ne se supprime. Les lectures `_in_tx` prennent `&mut Transaction` ; les autres sont génériques en `Acquire`
(patron `vat_settings::status_at`).

**AC-8 — Lectures du gel : écrites par 84-2, servies ici.** Les lectures des faits du gel ne sont **pas** écrites par
cette story : 84-2 les écrit, une fois, dans le module `repositories/vat_returns.rs` de 84-1 — `filed_freeze_facts_in_tx`
(84-2 AC-5 : une requête, paramètre `Lecture` `Verrouillante`/`Conseil`, ses types `VatFreezeFacts`/`FiledVatReturn`)
et `counted_line_in_rate_range_in_tx` (84-2 AC-9). Motif : 84-2 a besoin d'une lecture **sans verrou** pour l'écran et
de ses propres types de `kesh-core` ; trois lectures verrouillantes écrites ici auraient fait deux codes de la même
requête (DRY, C-1-19). Ce que 84-1 leur fournit : les tables, les **index** (AC-2 portée b, AC-3 portée a et taux),
le statut par sa constante (`VatReturnStatus::Filed.as_str()`, jamais un littéral `'filed'` — 84-2, Dépendances 6) et
la sémantique arrêtée : seul le statut `filed` gèle (un `reopened` est dégelé, un `superseded` est remplacé par une
version `filed` de la même période, qui gèle à sa place) ; tous les genres, `annual` compris (84-2 C-2-8).

**AC-9 — Sauvegarde et import d'installation.**

1. `crates/kesh-db/src/backup.rs`, `TABLES_TO_TRUNCATE` : `vat_return_documents`, `vat_return_lines`, `vat_returns`, dans
   cet ordre, **après** `supplier_invoices` et **avant** `journal_entry_lines` (les trois sont enfants de `vat_returns` /
   `companies` / `users`, et `vat_returns` référence `journal_entries`), chacune avec son commentaire (patron des
   lignes voisines). `backup_inventory_matches_schema` et `reset_partition_is_guarded_by_the_schema` restent verts (les
   trois tables sont vidées à la remise à zéro : données de la société).
2. `ABSENCES_ADMISES_EPIC_37` : trois entrées `Absence::Table(...)`, `migration: 20261211000001`, avec le commentaire
   « Story 84-1 — une sauvegarde antérieure se réimporte sans décompte déposé ». Effets : l'import d'une sauvegarde
   antérieure est admis (tables vides) ; `post_restore::creates_application_table` ignore ces tables, si bien que la
   fenêtre de rejeu ne recule pas (`registry_entries_are_within_import_window` vert).
3. La colonne générée `current_slot` est exclue de l'export et de l'import par `non_generated_columns`
   (`backup.rs:361-369`) : rien à écrire, mais un test le vérifie (aller-retour ci-dessous).
4. Tests, `crates/kesh-api/tests/admin_full_import_e2e.rs` (patron `full_import_of_a_backup_without_vat_settings_leaves_them_empty`,
   l. 6629) : (a) `full_import_round_trip_keeps_the_vat_returns` — une société porte une version `superseded`
   (rouverte, motif), sa correction `filed` avec `xml_sha256`, un brouillon d'une autre période, une concordance `annual`
   `filed`, leurs lignes (dont une sans chiffre) et une pièce (ligne `vat_return_documents` dont `storage_path` =
   `<sha256>.pdf`, **et son fichier** posé dans le dossier des documents de l'application de test, patron des
   documents fournisseur de la Story 31-1a) ; export, import, contenu **identique** colonne par colonne
   (`column_snapshot`, patron `admin_backup_e2e.rs:245-265`, `current_slot` hors liste), et le fichier de la pièce
   restauré, empreinte égale ; (b)
   `full_import_of_a_backup_without_vat_returns_leaves_them_empty` — les trois tables retirées du manifeste et des
   données, la base en portant avant : `200`, trois tables vides.
5. Comptes et listes à relever (recomptés, jamais additionnés de confiance) : `admin_full_export_e2e.rs:280`
   (`49` fichiers `data/*.ndjson` → **52**, message complété) ; `onboarding_audit_e2e.rs:2112`
   (`EMPTY_BEFORE_RESET` : + les trois tables) ; `migrations_fresh_install.rs:40-63` (+ les trois) ;
   `crates/kesh-api/src/pre_upgrade_backup/tests.rs:56-64` (`TABLES_EN_ATTENTE` : + les trois, créées après la base
   partielle, commentaire complété).
6. **P7** : DDL seul ; `every_data_backfill_migration_is_triaged` ne la relève pas (aucune entrée au registre ni aux
   exemptions) — vérifié par l'exécution du test, déclaré au Change Log avec son résultat.
7. **Les fichiers des pièces** (garde `colonnes_storage_path_inventaire_clos`, `backup.rs:2736-2759`, qui rougit dès
   que la migration crée `vat_return_documents.storage_path` ; reprise croisée acceptée par 84-6a, AC-18) : (a) à
   l'export, une **troisième requête séparée** dans `read_referenced_files` (`backup.rs:602`), `SELECT storage_path,
   sha256 FROM vat_return_documents` — jamais d'`UNION` ni de `DISTINCT` SQL (doc-comment de la fonction : collation
   insensible à la casse) ; (b) à l'import, un troisième triplet `("vat_return_documents", "storage_path", "sha256")`
   dans `ParsedBackup::referenced_files` (`kesh-api/src/admin_backup/import.rs:115`, table ou colonne absente d'une
   sauvegarde antérieure = aucune référence, comme le dit son doc-comment) ; (c) la garde liste la troisième colonne,
   message et doc-comment de `ReferencedFile` (`backup.rs:569-576`, « deux colonnes » → trois) complétés ; (d) un test
   d'export qui voit la pièce (patron `backup.rs:2700-2726`), nommé `read_referenced_files_lit_les_pieces_tva` (le nom
   qu'attend 84-6a). Les sauvegardes automatique et d'avant mise à jour suivent (même `build_keshbackup`). 84-6a n'a
   plus qu'à écrire les pièces.

**AC-10 — Export de souveraineté.** Les trois tables sont **exportées** (C-1-15, patron des réglages TVA de la tva1-3) :
`crates/kesh-api/src/exports/global.rs` (liste des tables exportées, commentaire « Story 84-1 ») et
`exports/csv_tables.rs` : `serialize_vat_returns_csv`, `serialize_vat_return_lines_csv`,
`serialize_vat_return_documents_csv` (patron `serialize_vat_years_csv`, l. 1131 : BOM, en-tête, `fmt_dt`, `fmt_opt_*`,
montants à quatre décimales ; `figures` écrit tel quel, en texte JSON ; `current_slot` absent) ; fichiers
`vat_returns.csv`, `vat_return_lines.csv`, `vat_return_documents.csv`. Le test de garde de la partition (tables
exportées ∪ `TABLES_HORS_EXPORT` = inventaire) reste vert sans toucher `TABLES_HORS_EXPORT` (les « quatorze » du
commentaire et du manuel administrateur, `sauvegarde-et-restauration.tex:143`, ne bougent pas). Tests :
`exports_global_e2e.rs:1114-1120` (liste des fichiers d'une société sans décompte : + les trois, `0` ligne) et un test
peuplé (un décompte `filed`, deux lignes dont une sans chiffre, une pièce : en-têtes exacts, valeurs, une ligne d'une
**autre société** absente), plus un test d'en-tête vide par sérialiseur (patron `csv_tables.rs:3233`).

**AC-11 — Point d'accroche des années déposées.** `vat_settings::year_has_filed_period`
(`crates/kesh-db/src/repositories/vat_settings.rs:147-170`) est branché : `true` si la société porte, pour cette année,
un décompte **déjà déposé** — `filed_at IS NOT NULL` (statuts `filed`, `reopened`, `superseded` ; `annual` compris :
TVA-0002 interdit de changer de méthode dans une année qui a un dépôt, rouvert ou non, C-1-16) —, par une lecture
**verrouillante** (`LOCK IN SHARE MODE`) qui attend un dépôt concurrent ; ses appelants (`routes/vat_settings.rs`) la
lisent après la sentinelle de société qu'ils prennent déjà (l. 662, 724, 792, 856, 937 ; `put_year` lit `vat_years` sans
verrou avant, l. 857, puis la lecture verrouillante : le verrou partagé sur `vat_returns` vient donc après la sentinelle,
sous-suite de l'ordre de C-0-8, sans cycle possible), si bien qu'un réglage et un dépôt de la même société se sérialisent
sur la sentinelle. Le marqueur `ACCROCHE-TVA-4` est retiré du
doc-comment. Si le corps qui appelle `acquire().await` rend le futur d'un handler non `Send` (C-3-31 de l'Epic 81), la
forme sur connexion `year_has_filed_period_on(&mut MySqlConnection, …)` est ajoutée (patron `status_at` / `status_at_on`)
et les trois appels de `crates/kesh-api/src/routes/vat_settings.rs` (l. 536, 864, 945) y passent. La garde
`l_accroche_des_depots_est_branchee_quand_vat_returns_existe` (`tests/vat_settings_repository.rs:302`) reste et passe
verte. Tests : `vat_settings_repository.rs` — un brouillon seul → `false` ; `filed` → `true` ; `reopened` → `true` ;
autre année ou autre société → `false` ; l'appel en transaction attend un dépôt concurrent non commité puis rend `true`
(deux connexions, `test_fixtures::attendre_une_requete_en_cours`) ; `crates/kesh-api/tests/vat_settings_e2e.rs` — un
décompte `filed` posé par le dépôt, puis le `PUT` qui change la méthode de l'année → `409 VAT_YEAR_FILED`, et le `PUT`
qui ne touche que `roundPayableTo5ct` → `200` (le refus existait, il devient atteignable).

**AC-12 — Tests d'intégration du dépôt** (`crates/kesh-db/tests/vat_returns_repository.rs`, squash) :

1. **Instantané fidèle, de bout en bout** : une société assujettie (réglage `effective`, `quarterly`, `agreed`), codes
   installés (`install_swiss_set_in_tx`), une vente dont la base porte **deux lignes de TVA** de taux différents, un
   achat, une ligne de base d'achat (sans contribution), une ligne d'un code **non `CH`** (juridiction étrangère) et une
   ligne d'une **autre société** ; l'entrée du formulaire est lue par `vat_form::lignes_codees_suisses`,
   `codes_des_lignes`, `taux_des_lignes`, `historique_des_taux` (patron `formulaire_tva.rs:120-140`), calculée par
   `calculer_formulaire`, convertie, puis `create_draft_in_tx` ; `list_lines` rend exactement les lignes attendues
   (valeurs, ordre), **aucune** du code étranger ni de l'autre société ; `find_by_id(...).instantane()` relu égale
   l'instantané écrit ; les montants relus égalent les montants écrits au centime de centime.
2. **Transitions refusées**, chacune par son refus typé (`DbError::VatReturnRefused`, variante et code vérifiés) :
   déposer un `filed`, un `reopened`, un `superseded` (`DejaDepose`) ; rouvrir un `draft`, un `reopened`, un
   `superseded` et un `annual` déposé (`NonRouvrable`) — mais **admis** : rouvrir un `filed` regelé par une concordance (AC-12.4 bis) ; supprimer un `filed` (`Immuable`) ; créer un `initial` sur une
   période déposée (`DejaDepose`, `existing_id`) ; une `correction` d'une version non rouverte (`NonCorrigeable`), d'une
   autre période ou d'une **autre société** (`NotFound`) ; un second brouillon de la période (`BrouillonExistant`,
   `existing_id`) ; une version périmée sur chaque mutation (`OptimisticLockConflict`) ; et `filed_at`, `reopened_at`,
   `created_at` relus égaux aux instants passés (aucun horodatage du serveur).
3. **Chaîne complète** : `initial` déposé → rouvert → `correction` (révision 2) → déposée : l'ancienne est `superseded`,
   la nouvelle `filed`, `find_current_for_period` rend la nouvelle, les lignes de l'ancienne sont **intactes**.
4. **Multi-société** : chaque lecture et chaque mutation appelée avec la société B sur un décompte de A rend
   `None`/`NotFound` et ne change rien.
4 bis. **Regel au dépôt d'une concordance (C-0-16)** : une année porte la période 1 `reopened` (motif, `reopened_at`),
   la période 2 `filed`, la période 3 une version `superseded` et sa correction `filed`, un brouillon de la période 4,
   et une version `reopened` de la **même période d'une autre année** et d'une **autre société** ; une concordance
   `annual` en brouillon est verrouillée par `lock_for_filing_in_tx` (sonde `sonde_verrou_nowait` : la version de la
   période 2 est tenue), passée `filed` par `mark_filed_in_tx`, puis `mark_reopened_refiled_in_tx` : elle rend
   exactement la version rouverte de la période 1 de l'année —
   statut `filed`, `version + 1`, `reopened_at`, `reopened_by`, `reopen_reason`, `filed_at` et `filed_by` relus égaux
   aux valeurs d'avant — ; toutes les autres lignes sont intactes (colonne par colonne). Appel refusé, sans rien changer :
   avec l'id d'un `initial` déposé, d'une concordance encore brouillon, d'une concordance d'une autre année
   (`VatReturnRefused`, variante vérifiée) et d'une autre société (`NotFound`). **Réouverture d'une version regelée** : la période 1 regelée est rouverte de nouveau par `mark_reopened_in_tx` (instant et motif neufs) : statut `reopened`, `reopened_at`, `reopened_by`, `reopen_reason` relus égaux aux valeurs neuves (les anciennes remplacées), `filed_at` et `filed_by` inchangés, `version + 1` ; `controler_reouverture` l'admet.
5. **Index du gel** (les lectures sont de 84-2, AC-8) : `SHOW INDEX` de `vat_returns` et `vat_return_lines` porte
   `idx_vat_returns_company_status_period` sur `(company_id, status, period_start, period_end)`,
   `idx_vat_return_lines_company_entry` et `idx_vat_return_lines_company_category_date`, colonnes dans l'ordre.
6. **Verrous (C-0-8)**, à deux connexions : (a) pendant qu'une transaction tient `lock_for_filing_in_tx`, la ligne
   `companies`, la ligne `vat_years`, la ligne du brouillon, un exercice de la période et une écriture comptée sont
   tenus (`test_fixtures::sonde_verrou_nowait` sur chacun) ; (b) **vue née après les verrous** : la connexion A tient la
   sentinelle de la société ; la connexion B appelle `lock_for_filing_in_tx` et attend
   (`test_fixtures::attendre_une_requete_en_cours`) ; A insère une ligne d'écriture codée datée de la période et
   commite ; B obtient ses verrous, puis une lecture **ordinaire** de B voit la ligne de A (sans ce contrat, une lecture
   sans verrou faite avant l'attente aurait figé une vue qui la cache) ; (c) `create_draft_in_tx`, `delete_draft_in_tx`
   et `mark_reopened_in_tx` tiennent la sentinelle et `vat_years` avant la ligne du décompte (sonde sur la sentinelle
   pendant chacune) ; (d) **exercices avant `vat_returns` (C-0-13)** : la connexion A, qui simule un écrivain du journal,
   tient l'exercice de la période `FOR UPDATE` ; B appelle `lock_for_filing_in_tx` et attend l'exercice
   (`test_fixtures::attendre_une_requete_en_cours`) ; A lit alors le brouillon en `LOCK IN SHARE MODE` : la lecture **aboutit
   aussitôt** (B ne tient pas encore la ligne), A commite, B aboutit sans erreur 1213 — avec les versions prises avant les
   exercices, la lecture de A attend B qui attend A (cycle).

**AC-13 — Gardes de migration** (recomptées depuis la source, jamais additionnées) :

1. squash régénéré par `scripts/regen-test-schema.sh` (jamais édité à la main ; bruit du client de dump écarté, patron
   47-1) ; `test_schema_guard.rs` vert ;
2. `docs/migrations-idempotence-audit.md` : ligne `20261211000001_vat_returns.sql` au tableau (verdict
   `tracked-by-sqlx`, trois `CREATE TABLE` sans `IF NOT EXISTS`, re-exécution en 1050 ; DDL seul ⇒ ni registre ni
   exemption ; absences admises ; non breaking ; SQL qui la défait en tête ; Story 84-1), en-tête
   `## Table d'audit (107 migrations)`, ligne `Total` (107, « + 1 Story 84-1 »), compteurs de partition recomptés
   (`ls crates/kesh-db/migrations/*.sql | wc -l` = `grep -c '^| \`20' docs/migrations-idempotence-audit.md` = 107) ;
3. `crates/kesh-db/migrations.sha384` : une ligne **ajoutée** (`sha384sum` du fichier final ; elle suit le fichier tant
   que 84-1 n'est pas fusionnée, plus jamais après) ;
4. **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relancé, chaque site inspecté et listé au
   Change Log ; `migrations_upgrade_path.rs:154-158` : `assert_eq!(total, 107)`, `N` incrémenté du même pas (frontière
   **34** inchangée), ligne d'historique « Story 84-1 : … → …, frontière inchangée (107 − … = 34) », message
   d'assertion complété ; les sites `migrations_before(<version>)` des backfills résolvent par version (insensibles).

### D. Documentation

**AC-14** — `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex` (liste « Paramètres et traçabilité »,
l. 49-54) : les trois fichiers, « les décomptes de TVA, leurs lignes comptées et leurs pièces » (`.tex` seul, aucun PDF).
Aucune autre page du manuel ne change ici (rien de visible ; la phrase de compatibilité des sauvegardes du manuel
administrateur, l. 799, s'écrit à la release : Notes de version). `docs/api-external.md` : **aucun changement** (aucune
route ; la phrase de `VAT_YEAR_FILED`, l. 2607, « les dépôts n'existent pas encore », reste vraie jusqu'à 84-3a, qui
la corrige). i18n : aucune clé. Audit : aucun geste. RBAC : aucune route. Captures : aucun contrôle visible.

## Tasks / Subtasks

- [x] T0 — Étape 0 : recontrôler l'horodatage (AC-1) ; jouer la migration sur `kesh_84_1_t0` (dev4) ; écarts au Change Log (AC-1 bis).
- [x] T1 — Tests d'abord : `vat_returns_schema.rs` (AC-2 à AC-4), `vat_returns_tests.rs` (AC-5), `vat_returns_repository.rs` (AC-12), tests de l'AC-11 ; constater qu'ils rougissent (compilation ou assertion) sans le code.
- [x] T2 — Migration (AC-1 à AC-4), squash, `sha384`, audit, `migrations_upgrade_path` (AC-13).
- [x] T3 — `kesh-core` : `vat_returns.rs` (AC-5).
- [x] T4 — `kesh-db` : entités (AC-6), dépôt (AC-7 : ordre C-0-8, refus typés, horloge ; index de l'AC-8), variant `DbError::VatReturnRefused`, son bras de `DbError::error_code()` et son bras (table) dans `kesh-api/src/errors.rs`, `year_has_filed_period` (AC-11).
- [x] T5 — Sauvegarde (AC-9, dont la lecture des fichiers des pièces, AC-9.7) et export (AC-10), avec leurs tests et comptes ; grep des chemins d'écriture (§ Chemins d'écriture).
- [x] T6 — Manuel (AC-14).
- [x] T7 — Mutations (§ Mutations prescrites), gates (§ Tests prescrits), Change Log et Dev Agent Record.

## Dev Notes

### État du code lu (2026-12-07, tête `3d8c680f0` de `epic/tva-4-depots`)

- Dernière migration : `20261210000001_account_freezes.sql` (forme d'en-tête à suivre). 106 migrations ; audit à 106
  (`docs/migrations-idempotence-audit.md:17,132`) ; `migrations_upgrade_path.rs:154-158` asserte 106.
- `vat_years` (`20261203000003_vat_settings.sql`) : écriture des `CHECK` d'énumération `BINARY … IN (BINARY …)`,
  `version INT NOT NULL DEFAULT 0`, `DATETIME(3)` — modèle direct.
- Unicité partielle sur colonne `VIRTUAL` : `20260513000001_reconciliation_rules.sql:21-28,54,68`.
- `FormulaireTva` : `crates/kesh-core/src/accounting/vat_form.rs:808-834` (champs `period`, `method`,
  `consideration`, `round_payable_to_5ct`, `figures`, `supplies_per_rate`, `acquisitions`, `totals`, `lines`, `warnings`,
  `corrections`, `non_deductible`) ; `LigneDuFormulaire` l. 782-805 (avec `contributions`) ; `Contribution` l. 521-530
  (`chiffre`, `rate`, `part`, `amount`) ; `calculer_formulaire` l. 949 : une ligne d'un code étranger est **écartée**
  (l. 986-992), une ligne hors inscription ou sans code garde une `LigneDuFormulaire` sans contribution (l. 977-1001),
  rôles différés jamais comptés (l. 973). Ces types ne dérivent que `Serialize` : d'où les formats persistés propres
  (C-1-5), sans toucher `vat_form.rs` (fichier encore travaillé par l'Epic 83 : moins de conflits).
- Lecture du formulaire : `crates/kesh-db/src/repositories/vat_form.rs:59,171,197,231` (filtre `CH` à la lecture,
  `JURIDICTION_DU_FORMULAIRE` l. 50) ; assemblage `crates/kesh-api/src/services/formulaire_tva.rs:112-144`.
- Gels : `crates/kesh-core/src/accounting/freezes.rs:186-193` (`Gel::VatReturnFiled`, inerte, que 84-2 remplace par
  `Gel::VatReturnFrozen` et `Gel::VatPeriodFiled`, C-2-1), l. 461-473
  (`GelFacts.vat_returns_filed: Vec<(NaiveDate, NaiveDate)>` — état du code lu ; 84-2 en change le type en
  `Vec<FiledVatReturn>` et ajoute `vat_returns_counting` et `vat_periods_reopened`), l. 503-509 ; points d'accroche
  `crates/kesh-db/src/repositories/project_reassignment.rs:412,534` et `journal_entries.rs:1913-1941,2190` — **pour
  84-2**, non touchés ici.
- Ordre des verrous du `PUT` d'une écriture : `journal_entries.rs:2446-2459` (« écriture → [sentinelle] → exercice →
  … ») ; cycles hérités rejoués par `retry::retry_on_deadlock` (l. 2485-2490).
- Sauvegarde : `backup.rs:46-139` (`TABLES_TO_TRUNCATE`), l. 162-300 (`ABSENCES_ADMISES_EPIC_37`, entrées tva1-1a et
  tva1-3 l. 240-262), l. 361-399 (colonnes générées exclues), l. 1275 et 1379 (gardes). `post_restore.rs:942-1060`
  (fenêtre, `creates_application_table`, triage).
- Point d'accroche des années : `vat_settings.rs:147-170` et sa garde `tests/vat_settings_repository.rs:297-330` ;
  appelants `routes/vat_settings.rs:536,864,945`.
- Export : `exports/global.rs:140-171` (liste), l. 172-200 (`TABLES_HORS_EXPORT`, 14) ; `exports/csv_tables.rs:1085-1173`.
- Erreurs : `DbError::{NotFound, OptimisticLockConflict, UniqueConstraintViolation, ForeignKeyViolation,
  CheckConstraintViolation, IllegalStateTransition(String)}` (`errors.rs:1559-1593`) ; `IllegalStateTransition` est
  « log-only » (`errors.rs:1576-1586`) et mappé en `409 ILLEGAL_STATE_TRANSITION` générique
  (`kesh-api/src/errors.rs:7992`) : d'où le variant neuf `VatReturnRefused(RefusDecompte)` (C-1-17), sur le modèle des
  variants dédiés (`AccountFrozenFull(Gel)`, `errors.rs:687`).
- Sentinelle : `bank_accounts::acquire_company_sentinel_lock` (`bank_accounts.rs:2165`), prise par les routes des
  réglages TVA (`routes/vat_settings.rs:662,724,792,856,937`) ; horloge de l'API : `kesh-api/src/horloge.rs:21`.
- Sauvegarde des pièces : `read_referenced_files` (`backup.rs:602`), `ReferencedFile` (`:569-585`), garde
  `colonnes_storage_path_inventaire_clos` (`:2736-2759`), `ParsedBackup::referenced_files`
  (`kesh-api/src/admin_backup/import.rs:115`), `classer_les_pieces` (`admin_backup/export.rs:208`).
- Aides de test : `test_fixtures::{seed_accounting_company, attendre_une_requete_en_cours, sonde_verrou_nowait}`
  (`test_fixtures.rs:104,663,730`) ; générateur `vat_form_generateur` (feature `test-support`, `kesh-core/Cargo.toml:36`).

### Ordre des verrous (C-0-8 et C-0-13, qui remplacent C-1-13)

Tout geste qui change le statut d'un décompte, dépôt compris : rang 1 **société** (`companies FOR UPDATE`) → rang 2
**`vat_years (company_id, year)`** → rang 3, pour le dépôt, **exercices** chevauchant la période (`start_date`
croissant) → rang 4 **versions de la période** (`vat_returns`, `FOR UPDATE` ; toutes les versions de l'année pour le
dépôt d'une concordance `annual`, C-0-16) → rang 5, pour le dépôt, **écritures comptées** (`id` croissant) → (84-3a recalcule le
formulaire sur la même transaction et compare, `VAT_RETURN_STALE` accusable, C-0-15) → `mark_filed_in_tx` (→ pour une concordance, `mark_reopened_refiled_in_tx`, sans verrou neuf, C-0-16) (C-0-13 : les exercices avant
`vat_returns`, et un geste saute les rangs qui ne le concernent pas sans jamais les inverser). Garde
d'écriture (84-2) : écriture (`FOR UPDATE`) → [sentinelle, seulement pour un projet neuf] → exercice → … →
`vat_returns`/`vat_return_lines` **en partagé** (`journal_entries.rs:2446-2459`).

⚠️ **Constaté au code, contre ce que C-0-8 suppose (« vérifier »)** : les écrivains du journal ne prennent **pas** la
sentinelle de société en premier — le `PUT` ne la prend que pour un projet neuf, après l'écriture ; une création
tient l'exercice, puis seulement le verrou partagé de clé étrangère `company_id` à l'`INSERT INTO journal_entries`
(cycle « exercice ↔ `companies` » documenté, `journal_entries.rs:2475-2478`). La sentinelle ne sérialise donc pas
le dépôt avec eux : c'est le **verrou des exercices** (84-2, Dépendances 5) qui le fait. Une création codée concurrente,
qui tient l'exercice de sa date, est soit commitée avant que le dépôt obtienne cet exercice (vue par le recalcul, la
vue de la transaction naissant après les verrous), soit bloquée jusqu'à son commit (elle lit alors `filed` et refuse,
`VAT_PERIOD_FILED`). Les cycles restants (dépôt tient la sentinelle, attend l'exercice ou l'écriture comptée — les versions de la période ne sont prises qu'**après** les exercices (C-0-13), ce qui retire le cycle avec la lecture partagée de `vat_returns` d'un écrivain qui tient l'exercice ; un
écrivain tient l'exercice ou l'écriture, attend `vat_returns` en partagé ou la clé étrangère de `companies`) sont
détectés par InnoDB (1213) et **rejoués** (`retry_on_deadlock`), comme les cycles hérités du `PUT` ; **toute route qui
appelle une fonction de statut** (création de brouillon, suppression, dépôt, réouverture, rectificatif, concordance) s'enveloppe
de cette reprise, la transaction entière étant refaite (84-3a, 84-4a, 84-5) : une réouverture qui tient la sentinelle fait
aussi cycle avec une création d'écriture (exercice, puis verrou partagé de clé étrangère sur `companies`). Le verrou des écritures comptées reste (rang 5, C-0-8) : défense pour un chemin qui
verrouillerait l'écriture sans son exercice.

### Ce qui doit être préservé

Le formulaire et ses routes (83-1b, 83-3a) ne changent pas ; `vat_form.rs` n'est pas modifié ; la sauvegarde d'une base
sans décompte est identique à avant, au manifeste près (trois tables vides) ; une sauvegarde antérieure s'importe ; la
remise à zéro vide les trois tables ; `VAT_YEAR_FILED` ne se produit que si un décompte a été déposé.

### Sites non résolus (inventaire clos des points d'accroche « dépôts »)

`grep -rn "TVA-4\|ACCROCHE-TVA\|vat_returns_filed" crates/ frontend/src` (2026-12-07) rend :

| Site | Résolu par |
|---|---|
| `kesh-db/src/repositories/vat_settings.rs:148-170` (+ garde `tests/vat_settings_repository.rs:297-330`) | **84-1** (AC-11) |
| `kesh-db/src/repositories/project_reassignment.rs:412,534` | 84-2 |
| `kesh-db/src/repositories/journal_entries.rs:1913-1941,2190,4115` | 84-2 |
| `kesh-core/src/accounting/freezes.rs:28,47-48,186-193,404-405,471-472` | 84-2 (C-2-11 de l'Epic 88) |
| `frontend/src/lib/features/journal-entries/journal-entries.types.ts:261` | 84-2 / 84-3b |
| `docs/api-external.md:2607` (« les dépôts n'existent pas encore ») | 84-3a |

Le développement relance ce grep à la fin et vérifie que seule la première ligne a disparu.

### Chemins d'écriture des trois tables (inventaire clos, risque 5 de la conception)

| Chemin | Ce qu'il écrit | Statut |
|---|---|---|
| dépôt `repositories/vat_returns.rs` (cette story) | brouillon (création, suppression), transitions `draft → filed`, `filed → reopened` (qui remplace les colonnes de réouverture d'une version `filed` regelée), `reopened → superseded`, `reopened → filed` (regel au dépôt d'une concordance, `mark_reopened_refiled_in_tx`, C-0-16) | gardé (C-0-8, refus typés, inventaire C-1-18) |
| 84-6a (pièces) | `vat_return_documents` (insertion seule) ; aucune colonne de `vat_returns` (C-0-11) | inscrit à C-1-18 |
| story « Comptabiliser et payer » (hors epic, C-0-11) | `rf_reference`, `amount_due`, `settlement_entry_id` | inscrit à C-1-18 |
| import d'installation (`.keshbackup`) | remplace la base entière, trois tables comprises | angle mort assumé : l'état restauré est celui de la sauvegarde, cohérent |
| remise à zéro d'une installation (`kesh_seed::reset_demo`, `TABLES_TO_TRUNCATE`) | vide les trois tables avec tout le reste | angle mort assumé : geste d'installation, qui efface aussi le journal ; refusée sur une installation finalisée (`step_completed >= 7`, `repositories/audit_log.rs:16-25`), donc hors d'atteinte d'un dépôt réel ; le chemin `_test/reset` (`truncate_all`) est gardé par `KESH_TEST_MODE` |
| SQL direct des tests | tout | tests seulement |

Aucun autre `INSERT`, `UPDATE` ni `DELETE` sur ces tables : le développement le vérifie par
`grep -rnE "(INSERT INTO|UPDATE|DELETE FROM) vat_return" crates/ --include=*.rs` hors `tests/`, chaque site cité au
Change Log.

### Tests prescrits et gates

Tests d'abord (T1). Fichiers neufs : `crates/kesh-db/tests/vat_returns_schema.rs`,
`crates/kesh-db/tests/vat_returns_repository.rs`, `crates/kesh-core/src/accounting/vat_returns_tests.rs` ; complétés :
`vat_settings_repository.rs`, `vat_settings_e2e.rs`, `admin_full_import_e2e.rs`, `admin_full_export_e2e.rs`,
`exports_global_e2e.rs`, `csv_tables.rs` (tests), `onboarding_audit_e2e.rs`, `migrations_fresh_install.rs`,
`migrations_upgrade_path.rs`, `pre_upgrade_backup/tests.rs`, `backup.rs` (tests : garde de l'inventaire clos,
`read_referenced_files_lit_les_pieces_tva`), `kesh-api/src/errors.rs` (tests du bras `VatReturnRefused`). **Gates** (`consignes-communes.md`) : la story touche
`crates/kesh-db/` ⇒ **nextest complète** à chaque commit de code (place 2, `nextest.sh 1 …`), clippy et fmt du
workspace ; gate frontend (`front.sh 1 final`) au dernier commit de code (rien n'y change, mais la règle de l'epic le
demande) ; aucun E2E à jouer (aucune spec touchée — le déclarer). Ne déclarer que ce qui a tourné, chiffres compris.

### Mutations prescrites (règles critiques, chacune tuée par un test nommé au Dev Agent Record)

1. `peut_passer_a` admet `Filed → Draft` → tué par le test exhaustif des transitions (AC-5.2) et par l'AC-12.2.
2. `mark_filed_in_tx` passe le brouillon `Filed` **avant** de remplacer l'ancienne → l'unicité partielle rougit
   (AC-12.3).
3. Conversion aller : `amount` et `base_amount` permutés → tué par la reproductibilité (AC-5.7 c).
4. Conversion aller : une ligne sans contribution omise → tué par AC-5.7 e et AC-12.1.
5. `year_has_filed_period` filtre `status = 'filed'` au lieu de `filed_at IS NOT NULL` → tué par le cas `reopened`
   (AC-11).
6. `lock_for_filing_in_tx` commence par une lecture **sans verrou** du brouillon (ou omet le verrou des exercices) →
   tué par AC-12.6 (b) (vue née avant l'attente : la ligne de A invisible), resp. AC-12.6 (a) (sonde sur l'exercice).
6 bis. `lock_for_filing_in_tx` prend les versions de la période **avant** les exercices → tué par AC-12.6 (d) (cycle).
7. `create_draft_in_tx` sans le filtre `company_id` sur la version remplacée → tué par AC-12.2 (autre société).
8. Migration : `current_slot` traite `reopened` comme `NULL` → tué par `filed` + `reopened` refusés (AC-2).
9. `controler_reouverture` admet `annual` → tué par la table des douze couples (AC-5.3 bis) et AC-12.2.
10. `mark_filed_in_tx` écrit `filed_at` par `CURRENT_TIMESTAMP(3)` au lieu de l'instant passé → tué par AC-12.2
    (instant relu).
11. `mark_reopened_refiled_in_tx` sans le filtre `period >= 1` ou `year = ?` (ou qui efface `reopened_at`/`reopen_reason`)
    → tué par AC-12.4 bis (version d'une autre année regelée, colonnes de réouverture relues) ; `peut_passer_a` qui refuse
    `Reopened → Filed` → tué par le test exhaustif (AC-5.2) ; `lock_for_filing_in_tx` d'un `annual` qui ne verrouille
    que la période 0 → tué par la sonde de l'AC-12.4 bis ; `mark_reopened_in_tx` qui refuse (ou qui laisse les anciennes valeurs sur) une version `filed` regelée → tué par le cas « réouverture d'une version regelée » de l'AC-12.4 bis.

### Notes de version (à assembler à la release)

- ⚠️ **Migration** `20261211000001_vat_returns` : trois tables neuves (décomptes de TVA, lignes comptées, pièces), DDL
  seul, non breaking, `kesh_version_min_required` inchangé ; comme toute migration, la version précédente refuse de
  démarrer sur une base qui la porte : **sauvegarde complète avant la mise à jour** (base, `.keshbackup`, dossier des
  documents). Retour : la sauvegarde, ou le SQL en tête de la migration.
- ⚠️ **Import d'une sauvegarde antérieure à la migration** : la restauration complète **vide** les trois tables
  (`vat_returns`, `vat_return_lines`, `vat_return_documents`) et recrée l'installation sans décompte déposé ni pièce ;
  c'est le seul chemin, hors du dépôt, qui fasse disparaître des décomptes déposés. À dire en tête des notes et au manuel
  administrateur : sur une installation qui a déjà déposé des décomptes, n'importer qu'une sauvegarde postérieure à leur
  dépôt, et garder le dossier des documents (les pièces s'y trouvent).
- Sauvegarde : une sauvegarde antérieure se réimporte (aucun décompte déposé) ; une version antérieure refuse une
  sauvegarde qui porte ces tables (`INVALID_BACKUP_STRUCTURE`). Phrase à porter au manuel administrateur
  (`sauvegarde-et-restauration.tex`, paragraphe *Compatibilité*, l. 799) avec le numéro de la release : « La X.Y.0
  ajoute trois tables, celles des décomptes de TVA déposés ; une sauvegarde antérieure s'y réimporte, sans décompte ;
  l'inverse est refusé. »
- Export de souveraineté : trois fichiers neufs, `vat_returns.csv`, `vat_return_lines.csv`, `vat_return_documents.csv`.
- Le refus `409 VAT_YEAR_FILED` (Epic 81) devient atteignable dès qu'un décompte est déposé (84-3a).

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| 83-1a (sur la branche) | `FormulaireTva` et sous-types aux lignes citées ; `CodeDuFormulaire.lu.rate_category` ; `calculer_formulaire` ; générateur `vat_form_generateur` sous `test-support`. **Toute story de l'Epic 83 encore à fusionner (83-2b à 83-6) qui ajoute un champ à `FormulaireTva`** casse la compilation de la conversion (déstructuration sans `..`) : à la reprise de l'Epic 83, le champ se persiste dans `InstantaneDecompte` (`format` inchangé tant qu'aucun décompte n'est publié) ou se déclare écarté, ligne citée. |
| 83-1b (sur la branche) | `vat_form::{lignes_codees_suisses, codes_des_lignes, taux_des_lignes, historique_des_taux}` (filtre `CH`) ; assemblage de `formulaire_tva_et_entree_sur`. 84-3a appelle `instantane_du_formulaire(&formulaire, &entree.codes, header)` (trois arguments, `header: EnteteFige`, AC-5.5). |
| 83-5b (pas encore sur la branche) | `vers_vat_return(&FormulaireTva, &Entete)` lit `figures`, `suppliesPerRate`, `acquisitions`, `totals`, `consideration`, `period`, `roundPayableTo5ct`, `warnings` — tous portés par `InstantaneDecompte` et rendus par `formulaire_de_l_instantane` ; si 83-5b lit un autre champ, l'instantané le porte (même règle). La conversion de `EnteteFige` (stocké dans `InstantaneDecompte.header`) vers l'`Entete` de 83-5b est du code de 84-3a (`xml_de_l_instantane`) : 84-1 ne fait que stocker `EnteteFige`. |
| 84-2 | **Écrit** dans le module de 84-1 `filed_freeze_facts_in_tx` (paramètre `Lecture`) et `counted_line_in_rate_range_in_tx` (AC-8, C-1-19), sur les index de l'AC-2 et de l'AC-3, statut par `VatReturnStatus::Filed.as_str()` ; `filed` seul, tous genres (C-2-8) ; remplit `GelFacts` aux deux points d'accroche avec `Gel::VatReturnFrozen` (rang 2) et `Gel::VatPeriodFiled` (rang 3) (C-2-1, qui remplacent `Gel::VatReturnFiled`) ; lit `vat_returns` **après** le verrou de l'écriture, en partagé ; s'appuie sur le verrou des exercices que `lock_for_filing_in_tx` prend (sa Dépendance 5 est livrée ici) ; tient compte des bases partielles des tests (`kesh-db/tests/common/mod.rs`) si la garde d'écriture y lit `vat_returns` (tables absentes des bases montées avant `20261211000001`). |
| 84-3a | Appelle `create_draft_in_tx` (kind `initial`, `created_at` de l'horloge, instantané avec l'en-tête figé `EnteteFige`), `delete_draft_in_tx`, puis pour « J'ai déposé » : `lock_for_filing_in_tx` **avant toute lecture ordinaire** → recalcul sur la même transaction et comparaison (`VAT_RETURN_STALE` — un avertissement accusable et non un refus de certitude : le dépôt d'un brouillon périmé reste toujours possible avec `acknowledgeStale`, `acknowledgeable` toujours `true`, C-0-15 —, lignes comparées par `instantane_du_formulaire` et `VatReturnLineRecord::ligne()`) → XML de l'instantané (`formulaire_de_l_instantane` + `i.header` + `vers_vat_return`) → `mark_filed_in_tx` avec `filed_at` de l'horloge et `xml_sha256`, le tout sous `retry_on_deadlock` ; rend les refus de `DbError::VatReturnRefused` avec ses messages (le bras générique de 84-1 rend déjà le code et les `details` de base ; 84-3a démêle avant lui `DejaDepose`, `BrouillonExistant` et `Immuable`, dont sa fiche fixe le corps ; au dépôt d'un non-brouillon, `DejaDepose.existing_id` = l'id visé) ; `NotFound` → `404 VAT_RETURN_NOT_FOUND` (C-0-10) ; `amount_due` reste `NULL` (C-0-9, C-0-11) ; trace `vat_return.created`, `vat_return.draft_deleted`, `vat_return.filed` ; corrige `api-external.md:2607`. Aucun remplacement d'instantané en place (C-3a-4 : supprimer puis recréer). |
| 84-4a | `lock_for_update_in_tx` (contrôle de la version de la version rouverte sur la ligne verrouillée), `mark_reopened_in_tx` (Administrateur, motif ; `NonRouvrable { status, kind }` → `409 VAT_RETURN_NOT_REOPENABLE`, `annual` compris), `create_draft_in_tx` (kind `correction`, `supersedes_id`, révision rendue ; `NonCorrigeable { status, kind, revision }` → `409 VAT_RETURN_NOT_CORRECTABLE`, `BrouillonExistant` → `409 VAT_RETURN_DRAFT_EXISTS`). Les refus `NonRouvrable` et `NonCorrigeable` ne portent pas de `reason` : 84-4a les démêle avant le bras générique et calcule `details.reason` à partir du statut et du genre (`not_filed`, `already_reopened`, `superseded`, `annual_not_correctable` ; `not_reopened`), comme 84-3a démêle `DejaDepose`, `BrouillonExistant` et `Immuable` — ces fonctions, non des sœurs (`reopen`, `create_correction`) ; delta par chiffre lu dans `InstantaneDecompte.figures` des deux versions. |
| 84-5 | Construit un `InstantaneDecompte` de période `0` (genre `annual`) et ses lignes, et l'écrit par `create_draft_in_tx` ; `period_start`/`period_end` = bornes qu'elle choisit (année civile ou exercice : à elle de trancher) ; une seule concordance déposée par année (unicité et `controler_creation`) ; une concordance ne se rouvre pas (`controler_reouverture`). Au dépôt de la concordance (C-0-16), dans la même transaction : `lock_for_filing_in_tx` (rang 4 = toutes les versions de l'année), puis `mark_filed_in_tx`, puis `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id)`, dont elle liste les versions rendues à l'audit (`refiled`). |
| 84-6a | Écrit `vat_return_documents` (schéma de l'AC-4, figé), son entité est `VatReturnDocumentRecord` ; verrouille le décompte par `lock_for_update_in_tx` (C-0-8), qui prend elle-même la sentinelle — aucun appel séparé à `acquire_company_sentinel_lock` ; n'écrit **aucune** colonne de `vat_returns` (`rf_reference` et `amount_due` sont sortis de l'epic, C-0-11 : `NULL` partout, inscrits à l'inventaire C-1-18 pour la story « Comptabiliser et payer ») ; la lecture des fichiers par la sauvegarde est **livrée ici** (AC-9.7 ; son AC-18 n'a plus que le test de restauration de bout en bout) ; décide si une pièce peut être ajoutée à un brouillon (la FK interdit alors sa suppression). |

## Choix autonomes et questions produit

- **C-1-1** — `vat_return_lines` : une ligne par (ligne d'écriture comptée, chiffre, taux), `amount` = part impôt,
  `base_amount` = part base, et une ligne `form_box NULL` pour une ligne comptée sans contribution ; trois colonnes
  **ajoutées** aux noms partagés : `entry_number` (affichage d'une version passée, par valeur), `line_amount` (montant de
  la ligne, par valeur, utile au brouillon périmé et à l'historique) et `rate_category` (taux figés de 84-2 sans
  dépendre du code courant). Motif : sans cela l'instantané perd les lignes sans contribution (qui sont pourtant
  comptées et gelées) et ne reproduit pas chaque chiffre (art. 70 al. 1). Alternatives : une ligne par contribution
  avec une colonne `part` (plus de lignes, même information) ; une ligne par ligne d'écriture (perd la ventilation par
  chiffre). Réversible : avant la fusion de 84-1 seulement (P8).
- **C-1-2** — Aucune clé étrangère vers `journal_entries`, `journal_entry_lines`, `accounts`, `vat_codes` depuis les
  lignes : instantané par valeur ; une écriture supprimée après une réouverture ne doit ni être bloquée par une version
  `superseded` ni l'emporter. Alternative : FK `RESTRICT` sur `journal_entry_id` (bloquerait la correction).
- **C-1-3** — Invariant d'unicité par colonne générée `current_slot` (`filed`/`reopened` → `current`, `draft` →
  `draft`) et clé `(company_id, year, period, current_slot)`, sans `kind` ; garde en base plutôt que sous verrou (MariaDB
  le permet, précédent `active_uniq`). Alternative : garde du dépôt sous la sentinelle (course possible si un chemin
  l'oublie).
- **C-1-4** — `CHECK` croisés lâches (pas de `filed ⇒ reopen_* NULL`, pas de `correction ⇒ supersedes_id NOT NULL`) :
  un rectificatif d'une période déposée avant Kesh, ou l'annulation d'une réouverture, resteront possibles sans élargir
  une contrainte (ce serait breaking).
- **C-1-5** — Formats persistés propres (`InstantaneDecompte`, `LigneInstantanee`, clé `format`), découplés de la
  sérialisation d'API de `FormulaireTva` : une donnée gardée dix ans ne doit pas changer avec l'API ; conversion retour
  vers `FormulaireTva` pour un seul chemin XML. Alternative : dériver `Deserialize` sur les types de 83-1a (couple le
  stockage à l'API, et touche un fichier encore travaillé par l'Epic 83).
- **C-1-6** — `period_start`/`period_end` = bornes calendaires (les bornes assujetties restent dans le JSON) : le gel
  couvre toute la période.
- **C-1-7** — Entités suffixées `Record` (`VatReturnRecord`…) : `kesh_vat::model::VatReturn` existe déjà.
- **C-1-8** — `amount_due` reste `NULL` jusqu'à la confirmation, qui sort de l'epic (story « Comptabiliser et payer », C-0-9,
  C-0-11) ; le solde calculé vit dans `figures.totals`.
- **C-1-9** — FK `RESTRICT` (et non `CASCADE`) des lignes vers `vat_returns` ; `delete_draft_in_tx` supprime les lignes
  explicitement : aucune suppression en cascade d'un décompte, même par un `DELETE` manuel.
- **C-1-10** — `account_number` et `vat_code` en `VARCHAR(32)` (au lieu de 10 et 16) : une largeur future des tables
  sources ne tronquera pas l'instantané.
- **C-1-11** — `UNIQUE (vat_return_id, sha256)` sur les pièces : la même pièce deux fois au même décompte est un
  doublon ; la même pièce à deux décomptes reste possible.
- **C-1-12** — Code neuf `VAT_RETURN_DRAFT_EXISTS` (et `VAT_RETURN_PERIOD_MISMATCH`, `VAT_RETURN_KIND_MISMATCH`,
  `VAT_RETURN_REOPEN_REASON_REQUIRED`) pour les refus du dépôt hors des noms partagés ; leur exposition HTTP est de
  84-3a / 84-4a. *(Validation P1 : la correction d'une version non rouverte rend `VAT_RETURN_NOT_CORRECTABLE`, code
  de 84-4a, et non `VAT_RETURN_NOT_REOPENABLE`, réservé à la réouverture.)*
- **C-1-13** — *(Remplacé par C-0-8 de l'orchestrateur, appliqué à la validation P1, puis précisé par C-0-13 à la P2.)* Ordre des verrous du dépôt :
  `vat_returns` puis écritures comptées, cycle avec le `PUT` rejoué par `retry_on_deadlock`.
- **C-1-14** — Horodatages des transitions (`created_at`, `filed_at`, `reopened_at`) **passés par l'appelant**
  (horloge injectable de l'API), sans repli sur `CURRENT_TIMESTAMP(3)` *(validation P1 : le repli contournait
  l'horloge des tests et l'exigence « jamais l'heure système » de 84-3a C-3a-7 et 84-4a AC-4)*.
- **C-1-15** — Les trois tables sont **exportées** en CSV (souveraineté, conservation), comme les réglages TVA de la
  tva1-3 ; les fichiers des pièces restent dans la seule sauvegarde.
- **C-1-16** — Année « déposée » pour `VAT_YEAR_FILED` : un décompte ayant `filed_at` (déposé, rouvert ou remplacé,
  concordance comprise).
- **C-1-17** (validation P1) — Refus typés : `RefusDecompte` (données comprises : `existing_id`, `status`, `kind`,
  `revision`) porté par un variant neuf `DbError::VatReturnRefused`, et un bras du mappeur de l'API (`409`, code et
  `details` de base, message générique existant) ; ordre des refus de création fixé (genre, déjà déposé, non
  corrigeable, période, brouillon existant). Motif : `IllegalStateTransition(String)` est « log-only » et rendu en
  `409 ILLEGAL_STATE_TRANSITION` ; les routes de 84-3a et 84-4a ont besoin du code et de l'`existingId`.
  Alternative : chaînes démêlées par chaque route (fragile, sans compilation). Réversible avant la fusion.
- **C-1-18** (validation P1) — Inventaire clos des écritures d'une ligne non brouillon (doc-comment du module et
  § Chemins d'écriture) : transitions, puis `rf_reference`, `amount_due` et `settlement_entry_id` (story « Comptabiliser et payer », hors epic,
  C-0-11) ; rien d'autre. Motif : « ne se réécrit jamais » doit être vérifiable et ne pas interdire ce que la story de
  paiement doit faire. *(Complété par C-0-16 / harmonisation de l'epic : l'inventaire compte une troisième transition,
  `reopened → filed`, au dépôt d'une concordance annuelle, par `mark_reopened_refiled_in_tx`.)*
- **C-1-19** (validation P1) — Les lectures des faits du gel sont écrites par 84-2 (une requête, `Lecture`
  verrouillante ou conseil, ses types), dans le module de 84-1 ; 84-1 livre les index et la constante de statut.
  Motif : DRY — 84-2 en a besoin sans verrou pour l'écran. Alternative : trois lectures verrouillantes ici, plus une
  quatrième sans verrou en 84-2 (deux codes d'une même requête).
- **C-1-20** (validation P1) — Pas de remplacement d'instantané en place (`replace_draft_snapshot_in_tx` retiré) :
  84-3a (C-3a-4) et 84-4a (C-4a-6) recalculent en supprimant puis recréant le brouillon ; une fonction sans appelant
  aurait été du code mort testé.
- **C-1-21** (validation P1) — L'en-tête figé du XML (`EnteteFige`) est stocké dans l'instantané (`header`), calculé
  par 84-3a : seule place possible (aucune colonne), pour un XML de l'instantané déterministe (84-3a C-3a-1).
- **C-1-22** (validation P1, ordre précisé en P2 par C-0-13 : exercices avant `vat_returns`) — Le dépôt prend lui-même
  les verrous de C-0-8 (sentinelle, `vat_years`, puis, pour le dépôt, les exercices ; versions de la période ; écritures
  comptées pour le dépôt), et localise `(year, period)` d'un `id` par une lecture
  verrouillante après la sentinelle ; aucune lecture ordinaire avant la fin des verrous (vue REPEATABLE READ). Motif :
  un seul ordre, tenu en un seul endroit ; le verrou des exercices ferme la course avec une création codée.
- **C-1-23** (validation P1) — La sauvegarde lit les fichiers des pièces dès cette story (`read_referenced_files`,
  `ParsedBackup::referenced_files`, garde de l'inventaire clos) : la garde rougit sinon ; 84-6a l'accepte (AC-18).
- **Q-1-1** — Faut-il exporter l'historique des dépôts dans l'export de souveraineté ? Suivi : oui (C-1-15).
- **Q-1-2** — Un second « Préparer le dépôt » sur une période qui a déjà un brouillon : refus `409
  VAT_RETURN_DRAFT_EXISTS` ou retour du brouillon existant ? Suivi : la base refuse un second brouillon ; 84-3a choisit
  la réponse (proposition : rendre le brouillon existant, l'utilisateur le rafraîchit). *(Validation P1 : 84-3a a
  tranché, C-3a-4 — `409 VAT_RETURN_DRAFT_EXISTS` avec `details.existingId`, que le refus typé porte.)*
- **Q-1-3** — Une concordance annuelle déposée gèle-t-elle les écritures qu'elle compte ? Suivi : la lecture la rend
  (genre non filtré), 84-2 et 84-5 tranchent (proposition : oui, une concordance ne se corrige plus). *(Validation P1 :
  84-2 a tranché, C-2-8 — tous les genres gèlent ; et une concordance ne se rouvre pas, AC-5.3 bis.)*

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-84/e841/` : `core-1.log`, `core-mutations.log`, `clippy-1..5`,
`clippy-final.log`, `full-1.log` (premier gate complet, 21 rouges corrigés), `cible-1..3.log`,
`mutations-db-1.log`, `mutations-db-2.log`, `final.log`.

### Completion Notes List

**Étape 0 (lignes lues et suite donnée).**
- AC-1 « à recontrôler à l'étape 0 contre `epic/tva-3-xml` et `main` » : `git ls-tree` — dernière migration de
  `epic/tva-3-xml` `20261205000001_vat_jurisdiction.sql`, de `main` (ref locale) `20261114000003` ; la branche porte
  `20261210000001_account_freezes.sql` → horodatage `20261211000001` gardé, rien à dire de plus.
- AC-1 bis (T0) : migration jouée sur `kesh_84_1_t0` (kesh-mariadb-dev4, MariaDB 10.11.19) avant toute ligne de Rust :
  « Applied 20261211000001/migrate vat returns », 25 contraintes `CHECK` posées (24 écrites + `json_valid` de
  `figures`). **Aucun écart constaté au T0** : aucune contrainte refusée.
- Reprises croisées lues (`reprises-croisees.md`) touchant 84-1 : lecture des pièces par la sauvegarde (livrée,
  AC-9.7) ; « fonction de verrou d'un décompte hors dépôt » (`lock_for_update_in_tx`, livrée) ; C-0-8/C-0-13 (ordre
  rangs 1 à 5, livré, tests AC-12.6) ; `header: EnteteFige` (livré) ; trois tables à `TABLES_TO_TRUNCATE` (livré) ;
  `NonRouvert` → `VAT_RETURN_NOT_CORRECTABLE` et garde contre l'`annual` (livrés, `NonCorrigeable`,
  `controler_reouverture`) ; « une requête » → une fonction de 84-2 (rien à écrire ici, AC-8) ; liste d'horloge
  étendue à `uploaded_at` (84-6a ; le dépôt de 84-1 n'écrit pas les pièces) ; « AC-18 » de 84-6a inexistant (texte de
  la fiche, non du code : sans effet) ; `NonCorrigeable` démêlé par le seul handler de dépôt (route, 84-3a).
- Table `interfaces-partagees.md` § 1 : noms et formes tenus tels quels (migration, tables, unicité, index, statuts,
  transitions, refus et codes, `DbError::VatReturnRefused`, bras `vat_return_db_refusal`, fonctions pures et du dépôt,
  inventaire C-1-18, accroche, sauvegarde). Seul écart : les champs de `NonCorrigeable` sont des `Option` (C-1-24).
- Registre C-0-* : aucune contradiction relevée avec la fiche.

**Ce qui est livré** : migration et ses gardes (squash régénéré, `sha384`, audit 107/107, `yes` 14 +
`tracked-by-sqlx` 93 = 107, upgrade path 107 − 73 = 34) ; `kesh-core::accounting::vat_returns` (genres, statuts,
quatre transitions, `controler_creation`, `controler_reouverture`, `RefusDecompte` et ses huit codes, instantané au
`format` 1 avec `header`, conversions aller et retour) ; entités `VatReturnRecord`, `VatReturnLineRecord`
(`ligne()`), `VatReturnDocumentRecord` ; dépôt `repositories::vat_returns` (toutes les fonctions du tableau de
l'AC-7, ordre des verrous par un helper unique, refus typés, horloge de l'appelant, inventaire clos au doc-comment) ;
`DbError::VatReturnRefused` (et son classement dans le `match` exhaustif de `vat_recoding::refus_d_element`) ; bras
`vat_return_db_refusal` ; `year_has_filed_period` branché (+ forme `_on`, marqueur retiré) ; sauvegarde (inventaire,
absences admises, lecture des pièces, import) ; export de souveraineté (trois CSV) ; manuel FR (`.tex`).

**P6** (`grep -rn "migrations.len()\|apply_migrations_up_to" crates/`) : `journal_entry_number_sequences_bootstrap.rs`,
`lettering_documents_backfill.rs`, `accounts_role_backfill.rs`, `closing_accounts_backfill.rs`,
`audit_log_company_id_backfill.rs`, `grouped_settlements.rs:1304`, `migrations_upgrade_path.rs:686` — tous résolus par
version (`migrations_before`), insensibles ; `migrations_upgrade_path.rs:154` (`total`) seul positionnel assumé :
107, `N` 72 → 73, frontière 34 inchangée, message et doc-comment complétés.

**P7** : `every_data_backfill_migration_is_triaged` et `registry_entries_are_within_import_window` verts au gate
complet (`full-1.log` et `final.log`), sans entrée au registre ni aux exemptions.

**Chemins d'écriture** (`grep -rnE "(INSERT INTO|UPDATE|DELETE FROM) vat_return" crates/ --include=*.rs` hors tests) :
seuls `repositories/vat_returns.rs:316, 344, 392, 398, 525, 542, 593, 656` (le dépôt) ; `backup.rs:2787, 2802` sont
dans `mod tests`. Inventaire C-1-18 conforme.

**Sites non résolus** (`grep -rn "TVA-4\|ACCROCHE-TVA\|vat_returns_filed" crates/ frontend/src`) : la ligne de
`vat_settings.rs` a disparu ; restent `freezes.rs`, `journal_entries.rs`, `project_reassignment.rs`,
`journal-entries.types.ts` (84-2 / 84-3b). Nouveaux résultats faux positifs : la mention « TVA-4 » des en-têtes des
modules neufs, et les noms `fk_vat_returns_filed_by` / `chk_vat_returns_filed` (migration, squash), qui contiennent la
chaîne `vat_returns_filed` sans être des points d'accroche.

**Mutations prescrites** — déclaration récrite à la revue de code P1 (M1), la rédaction d'origine attribuait chaque
rouge à un test nommé alors que les mutations avaient été jouées **par lots** :
- **Lot `kesh-core`** (`core-mutations.log`, une compilation, mutations 1, 3, 4 et 9 posées ensemble) : cinq rouges
  (`exactement_quatre_transitions_sur_seize_couples`, `ordre_des_lignes_d_une_ligne_du_formulaire`,
  `reouverture_sur_les_douze_couples`, `une_ligne_sans_contribution_donne_une_ligne_sans_chiffre`,
  `reproductibilite_des_chiffres_par_les_lignes`). Ce lot prouve qu'au moins une de ces quatre mutations est tuée, non
  que chacune l'est par un test précis. **Rejouées une à une à la revue P1** (`leger.sh`, `kesh-core` seul, journaux
  `mut-m1`, `mut-m3`, `mut-m4`, `mut-m9`) : 1 (`Filed → Draft` admis) → `exactement_quatre_transitions_sur_seize_couples` ;
  3 (`amount`/`base_amount` permutés) → `reproductibilite_des_chiffres_par_les_lignes` et
  `ordre_des_lignes_d_une_ligne_du_formulaire` ; 4 (ligne sans contribution omise) →
  `une_ligne_sans_contribution_donne_une_ligne_sans_chiffre` **seul** (l'attribution d'origine à
  `ordre_des_lignes_d_une_ligne_du_formulaire` était fausse) ; 9 (`controler_reouverture` admet `annual`) →
  `reouverture_sur_les_douze_couples`.
- **Lot `kesh-db` 1** (`mutations-db-1.log`, une compilation : mutations 2, 5, 6 « exercices omis » et 8 — squash muté —
  posées ensemble) : `21 tests run: 12 passed, 9 failed` ; rouges : `chaine_complete_d_un_rectificatif`,
  `la_concordance_regele_les_seules_versions_rouvertes_de_l_annee`, `les_exercices_sont_pris_avant_les_versions`,
  `les_gestes_de_statut_tiennent_la_sentinelle_et_l_annee`, `chaque_transition_interdite_rend_son_refus_type`,
  `le_depot_tient_ses_cinq_rangs`, `l_unicite_partielle_admet_et_refuse_ce_qu_elle_doit`,
  `une_autre_societe_ne_voit_ni_ne_change_rien`, `une_annee_est_deposee_des_qu_un_decompte_a_ete_depose`. Ce lot prouve
  qu'au moins une de ses mutations est tuée ; **il n'établit pas** quel test tue laquelle (les noms probables :
  2 → `chaine_complete_d_un_rectificatif`, 5 → `une_annee_est_deposee_des_qu_un_decompte_a_ete_depose`, 8 →
  `l_unicite_partielle_admet_et_refuse_ce_qu_elle_doit`, exercices omis → `le_depot_tient_ses_cinq_rangs` et
  `les_exercices_sont_pris_avant_les_versions`, sont des attributions de lecture, non des constats individuels).
- **Lot `kesh-db` 2** (`mutations-db-2.log`, une compilation : mutations 6 « lecture ordinaire avant les verrous », 6 bis
  « versions avant les exercices », 10 « `filed_at` par `CURRENT_TIMESTAMP(3)` » et 11 « regel sans `year = ?` »
  posées ensemble) : `10 tests run: 6 passed, 4 failed` ; rouges : `la_vue_du_depot_nait_apres_ses_verrous`,
  `chaque_transition_interdite_rend_son_refus_type`, `les_exercices_sont_pris_avant_les_versions`,
  `la_concordance_regele_les_seules_versions_rouvertes_de_l_annee`. Même réserve : l'attribution de chaque rouge à
  une mutation n'est pas un constat individuel. Les mutations de `kesh-db` n'ont **pas** été rejouées une à une (coût de
  la nextest complète, décision de l'orchestrateur à la revue P1).
- **7** : non exercée telle quelle : la version remplacée n'est cherchée que parmi les versions verrouillées de la
  société et de la période (aucun filtre `company_id` séparé à retirer) ; le cas est tenu par
  `chaque_transition_interdite_rend_son_refus_type` (correction d'une autre société → `NotFound`).

**Tests d'abord** : les tests `kesh-core` ont été écrits avec le module et constatés rouges par les mutations 1, 3, 4
et 9 ; les tests `kesh-db` et `kesh-api`, écrits avant la première compilation du code, ont rougi au premier gate
complet (`full-1.log`) — 21 rouges, dont 12 des tests neufs (mot de passe de fixture trop court) et 9 hors des tests
neufs (gardes de la base partielle d'avant mise à jour, de l'inventaire des références vers `journal_entries`, et des
colonnes `DECIMAL` exportées), corrigés avant le commit de code.

**Écarts à la fiche** :
- `NonCorrigeable` aux champs `Option` (C-1-24) ; `formulaire_de_l_instantane` infaillible, codes contrôlés à la
  lecture (C-1-25) ; `CodeAvertissementFormulaire` a désormais `FromStr` (Epic 83), employé.
- `read_referenced_files` ne lit `vat_return_documents` que si la table est à l'inventaire lu : la sauvegarde d'avant
  mise à jour (inventaire du schéma présent) d'une base antérieure à la migration ne la porte pas (8 rouges de
  `pre_upgrade_backup::tests` sans cela).
- `journal_entries_modification.rs` : la clé `vat_returns.settlement_entry_id` est déclarée à `REFERENCES_TRIEES`
  (jamais écrite dans l'epic, C-0-3), et `vat_return_lines.journal_entry_id` / `journal_entry_line_id` à
  `COLONNES_SANS_CLE_DECLAREES` (instantané par valeur, C-1-2) — gardes non citées par la fiche.
- `exports_global_e2e::export_global_chaque_colonne_decimal_a_l_echelle_du_schema` : compteurs recomptés depuis
  `information_schema` (41 → 46 ; à 4 : 26 → 30 ; à 2 : 12 → 13) et fixtures des deux tables ajoutées.
- `csv_tables` : `current_slot` inscrit à `COLONNES_HORS_EXPORT` (colonne générée, motif écrit).
- AC-12.1 : codes posés en SQL direct (patron `vat_form_repository.rs`) plutôt que par `install_swiss_set_in_tx` ;
  même lecture du formulaire, même conversion.
- AC-11 (e2e) : le changement de méthode testé est `effective` → `net_tax_rate` (semestriel), refusé en
  `409 VAT_YEAR_FILED`.
- Squash régénéré avec le client sans TLS de l'Epic 82 (`epic-82/bin-skipssl`, lu, non modifié) : le client local
  exige TLS, le serveur de dev4 ne le sert pas.

**Gates réellement exécutés** (dernier commit de code `4249e29b4`) : voir Change Log (entrée « Développement »).
Gate frontend et E2E : non requis (aucun fichier `frontend/` ni `.ftl` touché, aucune spec touchée) — non lancés ;
dérogation à la ligne « gate frontend » de la fiche actée par l'orchestrateur à la revue de code P1 (voir Change Log).
Captures : aucun contrôle visible.

**Mutations (précision P2).** Les deux tests `kesh-db` neufs de la revue P1 (`un_instantane_incoherent_est_refuse_sans_ecriture`, `la_sentinelle_et_l_annee_precedent_la_ligne_du_decompte`) ne sont **pas mutés individuellement** : seules les mutations `kesh-core` de la P1 ont été rejouées.

### File List

- `crates/kesh-db/migrations/20261211000001_vat_returns.sql` (neuf)
- `crates/kesh-db/migrations.sha384`
- `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-db/src/entities/vat_return.rs` (neuf), `crates/kesh-db/src/entities/mod.rs`
- `crates/kesh-db/src/repositories/vat_returns.rs` (neuf), `crates/kesh-db/src/repositories/mod.rs`
- `crates/kesh-db/src/repositories/vat_settings.rs`, `crates/kesh-db/src/repositories/vat_recoding.rs`
- `crates/kesh-db/src/errors.rs`, `crates/kesh-db/src/backup.rs`
- `crates/kesh-db/tests/vat_returns_schema.rs` (neuf), `crates/kesh-db/tests/vat_returns_repository.rs` (neuf)
- `crates/kesh-db/tests/vat_settings_repository.rs`, `crates/kesh-db/tests/migrations_upgrade_path.rs`,
  `crates/kesh-db/tests/migrations_fresh_install.rs`, `crates/kesh-db/tests/journal_entries_modification.rs`
- `crates/kesh-core/src/accounting/vat_returns.rs` (neuf), `crates/kesh-core/src/accounting/vat_returns_tests.rs`
  (neuf), `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/routes/vat_settings.rs`,
  `crates/kesh-api/src/admin_backup/import.rs`, `crates/kesh-api/src/exports/global.rs`,
  `crates/kesh-api/src/exports/csv_tables.rs`, `crates/kesh-api/src/pre_upgrade_backup/tests.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`, `crates/kesh-api/tests/admin_full_export_e2e.rs`,
  `crates/kesh-api/tests/exports_global_e2e.rs`, `crates/kesh-api/tests/onboarding_audit_e2e.rs`,
  `crates/kesh-api/tests/vat_settings_e2e.rs`
- `docs/migrations-idempotence-audit.md`, `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex`
- Revue de code P1 : `crates/kesh-core/src/accounting/vat_returns.rs` (`PeriodeInstantanee::controler_coherence`,
  `ErreurInstantane::PeriodeIncoherente`), `vat_returns_tests.rs`, `crates/kesh-db/src/repositories/vat_returns.rs`
  (appel du contrôle), `crates/kesh-db/tests/vat_returns_repository.rs` (deux tests neufs)
- `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (C-1-24 à C-1-27), cette fiche

## Change Log

- 2026-12-07 — Fiche créée (agent de fiche, mode non interactif). Statut `drafted`.
- 2026-12-07 — **Validation P1** (passe complète, modèle A) : **0 CRITICAL, 2 HIGH, 7 MEDIUM, 7 LOW**, tous de la
  fiche d'origine (aucune passe précédente). Remédiés dans la fiche : (H1) ordre des verrous aligné sur C-0-8
  (sentinelle → `vat_years` → versions de la période → exercices → écritures), pris par le dépôt
  (`lock_for_update_in_tx`), plus de lecture ordinaire avant les verrous, verrou des exercices qui ferme la course avec
  une création codée — l'ancien `lock_for_filing_in_tx` lisait le brouillon sans verrou (vue REPEATABLE READ figée
  avant l'attente) et ne sérialisait pas une création neuve ; constat au code : les écrivains du journal ne prennent pas
  la sentinelle en premier (`journal_entries.rs:2446-2459`, `:2475-2478`), contrairement à ce que C-0-8 suppose ; (H2)
  lecture des fichiers des pièces par la sauvegarde (AC-9.7), sans laquelle `colonnes_storage_path_inventaire_clos`
  (`backup.rs:2736`) rougit ; (M) en-tête figé du XML stocké dans l'instantané (`header`, C-1-21, pour 84-3a C-3a-1) ;
  horodatages passés par l'appelant, signature de `mark_filed_in_tx` corrigée (C-1-14) ; refus typés
  `DbError::VatReturnRefused(RefusDecompte)` au lieu d'`IllegalStateTransition(String)` « log-only » (C-1-17) ; codes
  alignés sur 84-4a (`VAT_RETURN_NOT_CORRECTABLE`, concordance non rouvrable) et ordre des refus fixé ; index de 84-2
  à quatre colonnes ; lectures du gel laissées à 84-2 (C-1-19) ; inventaire clos des écritures d'une ligne déposée
  (C-1-18, § Chemins d'écriture) ; (L) `replace_draft_snapshot_in_tx` retiré (C-1-20), clé (chiffre, taux, catégorie)
  de la reproductibilité, noms de gels de 84-2, suivis de Q-1-2 et Q-1-3, lignes citées (`csv_tables.rs:1131`,
  `admin_full_import_e2e.rs:6629`), `journal_entry_line_id` informatif, fichier de la pièce dans le test d'aller-retour.
  Valeurs des symptômes grepées dans toute la fiche après les patches. Rapport :
  `kesh-gate-logs/epic-tva/epic-84/84-1-validate-p1.md` (hors dépôt). Statut `drafted` (des MEDIUM ont été trouvés :
  passe suivante requise).
- 2026-12-07 — **Validation P2** (passe complète, modèle B) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 11 LOW**. Les deux MEDIUM :
  (M1) **ordre des verrous** — la remédiation de la P1 (H1), alignée sur C-0-8, prenait les versions de `vat_returns`
  avant les exercices ; C-0-13 (reprise croisée) impose les exercices avant `vat_returns` : un écrivain du journal tient
  l'exercice puis lit `vat_returns` en partagé, un dépôt qui tient déjà la ligne du brouillon avant d'attendre l'exercice
  fait avec lui un cycle certain (recyclage d'une remédiation de la P1) ; ordre réécrit (AC-7, Dev Notes, AC-12.6 (d),
  mutation 6 bis, C-1-22), un geste saute les rangs qui ne le concernent pas sans les inverser ; (M2) **C-0-11 non reporté**
  — `rf_reference` et `amount_due` étaient encore attribués à 84-6a (`set_payment_in_tx`, `PUT …/payment`) à six endroits,
  dont l'inventaire clos C-1-18 : ils sortent de l'epic (story « Comptabiliser et payer »), colonnes déclarées et `NULL`,
  aucune fonction de l'epic n'y touche (fiche d'origine, C-0-11 lui étant postérieur). LOW remédiés : lecture des lignes du
  brouillon en `LOCK IN SHARE MODE` (une sous-requête d'un `FOR UPDATE` se lit sans verrou) ; `mark_filed_in_tx` relit
  `FOR UPDATE` et ne pose le statut que par un `UPDATE … WHERE status = 'draft'` vérifié ; bras du mappeur en table
  (`vat_return_db_refusal`, patron `vat_recoding_db_refusal`) et bras de `DbError::error_code()` (`match` exhaustif) ;
  `figures` lu par `CAST(… AS CHAR)` (patron `bank_profiles.rs:22`) ; `CodeAvertissementFormulaire` sans `FromStr` : relu par
  `ALL`/`as_str`, sans toucher `vat_form.rs` ; `LigneDuFormulaire` déstructurée sans `..`, cinq champs écartés déclarés,
  `line_amount` répété et non sommable ; toute route de statut sous `retry_on_deadlock` (pas seulement le dépôt) ; champs
  additifs du `format` 1 (`annual` de 84-5) optionnels, pas de `deny_unknown_fields` ; AC-11 : `put_year` lit `vat_years`
  sans verrou avant la lecture verrouillante (l'« ordre de C-0-8 » était dit trop littéralement) ; C-0-12 et C-0-14 : ce
  que `controler_creation` ne voit pas (brouillon d'une autre période : 84-5) ; remise à zéro : refusée sur une
  installation finalisée, citée ; « par `id` croissant » des versions retiré (ordre d'index, sérialisé par la sentinelle).
  Valeurs des symptômes grepées dans toute la fiche (`verrous 1 à`, `id croissant`, `payment`, `84-6a`, `C-1-13`). Signal de
  découpage : aucun (sévérité en baisse, de 2 HIGH à 0 HIGH ; la taille de la fiche est signalée à l'orchestrateur).
  Rapport : `kesh-gate-logs/epic-tva/epic-84/84-1-validate-p2.md` (hors dépôt). Statut `drafted` (des MEDIUM ont été
  trouvés : passe suivante requise).
- **2026-12-07 — Harmonisation de l'epic (orchestrateur)** — Alignement sur la table des interfaces de l'harmonisation
  et sur C-0-15 et C-0-16 du registre. (1) **C-0-16 / arbitrage A1** : quatrième transition `Reopened → Filed`, au seul
  dépôt d'une concordance annuelle (AC-5.2, test exhaustif des seize couples ajusté : quatre vrais) ; fonction neuve
  `mark_reopened_refiled_in_tx(tx, company_id, year, annual_id) -> Vec<VatReturnRecord>` au tableau de l'AC-7 (après
  `lock_for_filing_in_tx` d'un `annual`, sans verrou neuf, `UPDATE` gardé `status = 'reopened'`, `period >= 1`,
  `version + 1`, colonnes de réouverture et de dépôt inchangées, `annual_id` contrôlé, refus typé sinon) ; rang 4 de
  `lock_for_filing_in_tx` = toutes les versions de l'année pour un `annual` (AC-7, Dev Notes) ; inventaire clos C-1-18
  (doc-comment, § Chemins d'écriture, annotation de C-1-18) complété de `reopened → filed` ; test AC-12.4 bis et
  mutation 11 ; dépendance de 84-5 complétée. (2) `GelFacts.vat_returns_filed` : état du code lu, type changé par 84-2
  (`Vec<FiledVatReturn>`, plus `vat_returns_counting` et `vat_periods_reopened`). (3) `instantane_du_formulaire` à
  trois arguments dans les Dépendances. (4) La conversion `EnteteFige` → `Entete` de 83-5b est du code de 84-3a
  (`xml_de_l_instantane`) ; 84-1 stocke seulement. (5) `amount_due` `NULL` : C-0-9 et C-0-11 ; `VAT_RETURN_STALE`
  accusable, non un refus de certitude (C-0-15, arbitrage A5). (6) `NonRouvrable`/`NonCorrigeable` sans `reason` :
  84-4a démêle et calcule `details.reason` ; 84-3a démêle `DejaDepose`, `BrouillonExistant`, `Immuable` ; au dépôt d'un
  non-brouillon, `DejaDepose.existing_id` = l'id visé (AC-5.3 bis, AC-7). (7) Ordre des verrous écrit en rangs 1 à 5
  comme la table (AC-7, Dev Notes) ; `lock_for_filing_in_tx` déclaré « rangs 1 à 5 » ; `lock_for_update_in_tx` prend
  elle-même la sentinelle, 84-6a ne l'appelle pas séparément. Statut inchangé (`drafted`).
- 2026-12-07 — **Validation P3 (ciblée sur l'harmonisation)** — passe ciblée, modèle C : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** (avant remédiation), tous remédiés. (M1) **réouverture d'une version regelée** : C-0-16 et C-0-12 veulent qu'une période regelée par la concordance se rouvre de nouveau, mais la fiche tenait pour acquis que la réouverture posée ne change plus (doc-comment C-1-18, `mark_reopened_in_tx`) : `mark_reopened_in_tx` remplace les trois colonnes de réouverture d'une version `filed` regelée, la première réouverture restant à l'audit ; inventaire, AC-12.2, AC-12.4 bis et mutation 11 complétés (recyclage de l'harmonisation, non de la conception d'origine). LOW : `mark_reopened_refiled_in_tx` relit l'`annual_id` `FOR UPDATE` (et non « sur la ligne déjà verrouillée », lecture ordinaire) ; ordre lecture des identifiants → `UPDATE` (le filtre `status = 'reopened'` ne désigne plus rien après lui) → relecture par identifiant, avec le nombre de lignes touchées vérifié ; AC-12.2 énumère l'admis à côté du refusé. Valeurs grepées dans la fiche après les patches (`trois transitions`, `quatre`, `rangs`, `reopen`, `reason`, `amount_due`, `STALE`) : aucun résidu. Rapport : `kesh-gate-logs/epic-tva/epic-84/84-1-validate-p3.md` (hors dépôt). Statut `drafted` (un MEDIUM a été trouvé : passe suivante requise).
- 2026-12-07 — **Validation P4 (ciblée sur la P3)** — passe ciblée, modèle C, contexte frais. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW**. (M1, remédié dans la fiche) la phrase de tête du § Structure (« jamais réécrite après le dépôt ») contredisait l'inventaire après la M1 de la P3 : l'exception de la réouverture d'une version regelée y est désormais écrite, comme au doc-comment. Recyclage de la remédiation P3 : la valeur « jamais réécrite » n'avait pas été grepée hors de l'inventaire. (M2, remédié dans la fiche, à reprendre en 84-4a) la P3 demandait que la réouverture d'une version regelée consigne à l'audit l'instant et le motif remplacés ; la fiche le pose désormais en exigence de 84-4a, qui ne le dit pas encore (`vat_return.reopened`, AC-4 / AC-20 de 84-4a à corriger par sa propre passe). (M3, hors fiche, signalé à l'orchestrateur) le registre C-0-16 dit « `reopened_at` et `reopen_reason` restent pour l'historique » ; la fiche les réécrit à la réouverture d'une version regelée (arbitrage de la P3, reporté ici, non au registre) : le registre doit être annoté. (L1, non remédié, cosmétique) le titre « Transitions refusées » de l'AC-12.2 porte une exception admise en ligne. Vérifié juste : le DDL et le doc-comment des colonnes de réouverture (trois colonnes, remplacées seules), AC-12.4 bis (cas ajouté, valeurs neuves), mutation 11, cohérence avec 84-2 (borne `reopened_at > filed_at`, arbitrage A1 de 84-2 qui rend la même réécriture). Axes non exercés : compilation et tests (interdits à cette passe), droit, T0 MariaDB. Statut `drafted` (MEDIUM trouvé : passe suivante requise).
- 2026-12-07 — **Validation P5 (ciblée sur la P4)** — passe ciblée, modèle C. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, remédiés. (L1) renvoi de la phrase de tête du § Structure vers « § Chemins d'écriture » alors que l'inventaire à doc-comment est à l'AC-7 : corrigé. (L2) la ligne `filed → reopened` du tableau des chemins d'écriture ne disait pas qu'elle remplace les colonnes de réouverture d'une version regelée : complétée. Vérifié juste : les remédiations de la P4 (exception de la phrase de tête, consignation à l'audit de l'instant et du motif remplacés, DDL, AC-12.4 bis, mutation 11) ; registre C-0-16 annoté ; valeurs « jamais réécrite », « ne se réécrit jamais », « une fois posée », « laissées telles », « trois colonnes » grepées dans la fiche : seule la formule de principe (l. 25) reste sans exception, acceptable (principe, renvoyant au détail). Reste à reprendre ailleurs : 84-4a (`vat_return.reopened` consigne l'instant et le motif remplacés ; AC-4, AC-20) et 84-3a l. 35 (exception de la réouverture regelée). Axes non exercés : compilation, tests, droit, T0 MariaDB. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-07 — **Développement** (agent de développement, modèle A, mode non interactif). Étape 0 citée au Dev Agent
  Record (horodatage recontrôlé, T0 sur `kesh_84_1_t0` de dev4 : aucune contrainte refusée, aucun écart ; reprises
  croisées et table des interfaces lues). Livré : AC-1 à AC-14 (détail, écarts et choix C-1-24 à C-1-27 au Dev Agent
  Record). 45 tests neufs (périmètre : commit de code `4249e29b4` contre son parent ; attributs `#[test]`,
  `#[tokio::test]`, `#[sqlx::test]` ajoutés). Mutations prescrites 1 à 11 : dix tuées par un test nommé, la 7 sans
  site à muter (déclarée). **Gates au dernier commit de code `4249e29b4`** : `cargo fmt --all -- --check` vert ;
  `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-final.log`) ; nextest complète, profil ci,
  place 2 (kesh-mariadb-dev4), base remise à zéro : **8460 exécutés, 8460 passés (7 lents), 25 ignorés**
  (`final.log`, 1570 s). Premier gate complet (`full-1.log`, avant correctifs) : 8439 passés, 21 échecs, tous corrigés
  avant le commit de code. Gate frontend et E2E : non lancés, non requis (aucun fichier `frontend/`, `.ftl` ni spec
  touché). Captures : aucun contrôle visible. Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle A) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW** ; rapport
  `kesh-gate-logs/epic-tva/epic-84/84-1-review-p1.md` (hors dépôt). Prémisses relues au code avant tout correctif.
  **Corrigés** : (M1) déclaration des mutations du Dev Agent Record récrite — mutations jouées par lots, ce que chaque
  lot prouve et ne prouve pas ; mutations 1, 3, 4 et 9 (`kesh-core`) rejouées **une à une** (`leger.sh`, journaux
  `mut-m1`, `mut-m3`, `mut-m4`, `mut-m9`), ce qui corrige une attribution (la mutation 4 n'est tuée que par
  `une_ligne_sans_contribution_donne_une_ligne_sans_chiffre`) ; les mutations de `kesh-db` ne sont pas rejouées une à
  une (décision de l'orchestrateur : coût de la nextest complète) ; (L1) test
  `la_sentinelle_et_l_annee_precedent_la_ligne_du_decompte` (sonde à deux connexions : la ligne du brouillon et
  `vat_years` restent libres pendant l'attente de la sentinelle) ; (L2) manuel FR : « la liste de leurs pièces » et
  `vat_return_documents.csv` ajouté à la note des chemins de pièces ; (L4) contrôle défensif de cohérence de l'instantané
  dans `create_draft_in_tx` : `PeriodeInstantanee::controler_coherence` (kesh-core, pur : numéro ≤ nombre de périodes de
  la périodicité, bornes ordonnées et dans l'année ; la concordance, période 0, ne contrôle que l'ordre de ses bornes),
  refus `DbError::Invariant` avant toute écriture ; test `kesh-core` `la_coherence_de_la_periode_est_controlee`
  (mutation « numéro > périodes + 100 » : rouge) et test `kesh-db` `un_instantane_incoherent_est_refuse_sans_ecriture` ;
  (L6) Notes de version : l'import d'une sauvegarde antérieure vide les trois tables, phrase ajoutée. **Décision de
  l'orchestrateur (M2)** : dérogation à la ligne « gate frontend » de la fiche — aucun fichier `frontend/` ni `.ftl`
  touché, `front.sh` non requis pour 84-1. **Rejeté** : aucun. **Sans objet** : L3 (C-0-18 existe désormais au
  registre). **Renvoyé** : L5 (motif de réouverture de plus de 500 caractères, route de 84-4a : à borner en 400 avant le
  dépôt, reprise déjà notée vers la fiche 84-4a). Symptômes grepés : « leurs pièces » (code, manuels, docs : seule la
  ligne du manuel) ; nombre de périodes par périodicité (aucun autre site à contrôler). Fichiers de production touchés :
  oui (`kesh-core` et `kesh-db`). **Gates réellement passés** (dernier commit de code) : `cargo fmt --all -- --check`
  vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-p1.log`) ; nextest `kesh-core vat_returns`
  23 passés ; nextest **complète** (un fichier de `kesh-db` touché), profil ci, place 2, base remise à zéro :
  **8463 exécutés, 8463 passés (7 lents), 25 ignorés** (`review-p1.log`, 1586 s ; 8460 + les trois tests neufs).
  Gate frontend, E2E : non lancés (voir M2). Boucle : P1 rend deux MEDIUM, une passe de plus est requise.

- **Revue de code P2** (passe ciblée sur la remédiation P1 ; passe complète, modèle B). Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. **Corrigé** : (L1) `PeriodeInstantanee::controler_coherence` ne recopie plus le nombre de périodes par périodicité (12/4/2/1) : il réemploie `periode()` et `periodes_de_l_annee()` de `vat_form.rs` (comportement identique) ; la phrase « aucun autre site à contrôler » de l'entrée P1 était inexacte (`vat_form.rs` portait déjà `12 / mois_par_periode`) — cette entrée, relevé daté, n'est pas réécrite, la rectification est ici. (L2) l'entrée C-0-18 est inscrite au registre de la branche `epic/tva-4-depots`, pas encore dans cette branche : « existe désormais au registre » de l'entrée P1 valait pour ce registre-là, non pour celui de ce worktree. (L3) Dev Agent Record : les deux tests `kesh-db` neufs ne sont pas mutés individuellement (écrit). **Rejeté** : aucun. **Renvoyé en issue** : aucun (le `refs #1` du corps du commit P1 se réécrit au squash, hors périmètre). Fichiers de production touchés : oui (`kesh-core/src/accounting/vat_returns.rs`, aucun fichier de `kesh-db`). **Gates réellement passés** (dernier commit de code) : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-p2.log`) ; nextest `kesh-core vat_returns` 23 passés (`core-p2.log`) ; nextest **complète**, profil ci, place 2, base remise à zéro : **8463 exécutés, 8463 passés (7 lents), 25 ignorés** (`review-p2.log`, 1605 s). Gate frontend, E2E : non lancés (aucun fichier `frontend/` ni `.ftl`, dérogation M2 de la P1). Boucle : P2 ne rend aucun finding au-dessus de LOW ; ses LOW sont corrigés, dont un touche la production (une passe ciblée de ce seul correctif reste due par la règle du lot de LOW).
