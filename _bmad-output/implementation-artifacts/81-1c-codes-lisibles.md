# Story 81-1c : Codes lisibles, chiffres datés et juridiction — serveur

Status: done

<!-- Fiche reprise le 2026-12-05, en mode non interactif, sur la conception ARRÊTÉE (hors dépôt) : la liste arrêtée
     des codes suisses, la note sur la TVA étrangère (§ 5.1 et § 5.2, en ce qu'ils visent TVA-1.1 à TVA-1.4),
     l'addendum du 2026-12-05 de la conception de la TVA opposable et la décision de conception 81-1c (§ 1 à 3 ; son
     § 4, le sélecteur, va à 81-1d). Le brouillon du même jour (suspendu, C-0-9) est remplacé ; ce qui en reste juste
     est repris ici. Découpée par la règle de splitting préventif (C-0-10) : 81-1c = serveur, codes et juridiction ;
     81-1d = sélecteur de code. Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 81 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1c-codes-lisibles`, partie de `epic/tva-1-codes`. **Issue** : refs #394 (le `closes` est porté par la PR
de l'epic). **Migration** : **une**, DDL seul, non breaking — `20261205000001_vat_jurisdiction.sql` (AC-1, C-1c-8).

**Ordre (C-0-10)** : 81-4b et 81-5b **fusionnées dans l'epic avant le début du développement** de cette story, puis
81-1c, 81-1d, 81-5a, le solde. Cette fiche cite les sites de 81-4b et de 81-5b **tels qu'ils sont sur leurs branches**
(`story/tva1-4b-ligne-codee-controles` au commit `8f1db4da1`, `story/tva1-5b-ligne-codee-comptes-rapports` au commit
`f7e566cf8`) : T0 les relit après leur fusion.

**Dépend de** : 81-1a (jeu suisse, `valider_code`, routes `/vat-codes`, installation), 81-1b (écran des codes, gardes
G31 et G32), 81-2a (`find_for_category_at_date`, `?date=`, garde `vat_rates_acces_garde.rs`), 81-3 (inscriptions,
`status_at`), 81-4a (rôles de compte, `chk_accounts_role` à douze valeurs, `is_vat_account`), **81-4b** (contrôles de fond
d'une ligne codée, AC-7), **81-5b** (rôles à l'écran des comptes, `isVatAccountRole`, AC-6). **Bloque** : 81-1d (le
sélecteur lit `atDate` et les libellés), 81-5a, l'Epic 82.

**Modules touchés : cinq** — `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend` (écran des codes réduit à ce
que G31/G32 et les règles imposent, rôles de l'écran des comptes) ; plus `docs/` (manuel `.tex`, `api-external.md`,
audit des migrations), qui ne compte pas (C-0-2). `kesh-report` n'est pas touché (test du bilan non exhaustif, AC-6) ni
`kesh-seed` (même fonction d'installation, AC-11). À la borne de cinq : pas de signal. Le sélecteur, qui portait le
brouillon au-delà, est sorti en 81-1d.

## Story

En tant qu'**utilisateur d'une société assujettie** (et d'intégrateur qui lit les codes par l'API),
je veux **des codes TVA lisibles et stables** (`TVA`, `IPI`, `EXPORT`…) dont le **chiffre du formulaire suit la version
du formulaire** (302 avant 2024, 303 depuis) et un modèle qui sait à quelle **juridiction** appartient un code, un taux,
une inscription et un compte de TVA,
afin de **ne plus lire la numérotation de l'AFC dans le nom d'un code**, et que la TVA étrangère, le jour où Kesh la
tiendra, **s'ajoute sans élargir une contrainte, changer le sens d'une clé ni défaire une signature** (note sur la TVA
étrangère, § 5.2, critères (a) à (d)).

**Ce que cette story ne fait pas** : le sélecteur de code (81-1d) ; aucun code, taux ni inscription **étrangers** ne se
crée par l'API ou par l'écran (C-1c-13 ; ils n'existent que dans les fixtures de test) ; aucun décompte étranger, aucune
classe fiscale d'article, aucun pays de consommation (note, § 5.2, « Ce qui attend ») ; aucun rapport par chiffre (le
filtre `jurisdiction = 'CH'` du calcul du formulaire est de TVA-3.1) ; aucun code TDFN (Epic 86).

## Contexte

1. **Codes lisibles** (décision 81-1c § 1, liste arrêtée) : le jeu de 81-1a nomme ses codes par le chiffre (`VN`, `220`,
   `400N`, `383`), qui change avec le formulaire. Vingt-sept codes lisibles le remplacent.
2. **Chiffre daté** (décision § 2) : une table « genre et catégorie → chiffre » par version du formulaire de l'AFC, tenue
   par Kesh ; les points à confirmer restent des constantes nommées ; le taux reste lu à la date (81-2a).
3. **Juridiction, structure seulement** (addendum ; note § 5.1 et § 5.2, lignes TVA-1.1 à TVA-1.4) : `jurisdiction` sur
   les codes, les taux et les inscriptions ; `scheme` sur les inscriptions ; `rate_category` sans liste fermée ; accès aux
   taux par `(juridiction, catégorie, date)` partout ; `form_box` = « chiffre du décompte suisse » ; format `CHE-…-TVA`
   contrôlé pour `CH` seulement ; `vat_years` = réglage du décompte suisse ; rôles `ForeignVatPayable` et
   `ForeignVatRecoverable` ; contrôle de la ligne `tax` par juridiction ; en TDFN, refus de la ligne de TVA pour les codes
   `CH` seulement (note § 5.3, dernier point).
4. **Rien n'est publié**, mais `20261203000001_vat_codes.sql`, `20261203000003_vat_settings.sql` et
   `20261204000001_journal_lines_vat.sql` ont pu passer sur des bases persistantes (Epic 82 empilé) : **P8, on ne les
   modifie pas** ; une migration DDL neuve porte la juridiction (décision § 3). Aucune migration n'écrit de données.
5. **L'ancien jeu (`VN`, `220`, `400N`, `383`…) n'est pas renommé** (C-0-11) : aucune version publiée de Kesh ne l'a
   livré ; il n'existe que sur des bases de développement ou de démonstration, qui **se recréent**. *Installer le jeu
   suisse* n'installe que le jeu définitif et ignore un code déjà présent (AC-11).

## Le jeu suisse — vingt-sept codes (liste arrêtée)

Libellé (« nom clair ») : clé `vat-code-std-<code en minuscules>` ; description : clé
`vat-code-std-<code en minuscules>-description` (C-1c-19). Textes français ci-dessous, traduits dans les trois autres
locales ; **les codes restent en français** dans les quatre. Chiffre : **fixe** (`form_box` posé) ou **dérivé**
(`form_box` vide, chiffre lu dans la table datée de l'AC-9). `EFF` = méthode effective seule ; `TOUTES` = effective, TDFN,
taux forfaitaire (lecture de Q-1-2, inchangée). Part déductible 100 pour tous. Juridiction `CH` pour tous.

| # | Code | Genre | Chiffre | Catégorie | Méthodes | Nom clair (fr-CH) | Description (fr-CH) | Ancien nom (81-1a, informatif : aucun renommage, C-0-11) |
|---|---|---|---|---|---|---|---|---|
| 1 | `TVA` | sale | dérivé (302 / 303) | normal | EFF | Ventes au taux normal | Livraisons et prestations au taux normal | `VN` |
| 2 | `TVARED` | sale | dérivé (312 / 313) | reduced | EFF | Ventes au taux réduit | Livraisons et prestations au taux réduit | `VR` |
| 3 | `TVAHEB` | sale | dérivé (342 / 343) | special | EFF | Ventes au taux spécial (hébergement) | Hébergement (taux spécial) | `VS` |
| 4 | `OPTION` | sale | 205 | normal | TOUTES | Prestation exclue imposée par option | Prestation exclue imposée par option (art. 22 LTVA) | `205` |
| 5 | `DIMCP` | sale | 235 | normal | EFF | Diminution de la contre-prestation, taux normal | Rabais, escompte, perte sur ventes, taux normal | *(neuf)* |
| 6 | `DIMCPRED` | sale | 235 | reduced | EFF | Diminution de la contre-prestation, taux réduit | Rabais, escompte, perte sur ventes, taux réduit | *(neuf)* |
| 7 | `DIMCPHEB` | sale | 235 | special | EFF | Diminution de la contre-prestation, taux spécial | Rabais, escompte, perte sur ventes, taux spécial | *(neuf)* |
| 8 | `EXPORT` | sale | 220 | — | TOUTES | Exportation de biens | Exportation de biens (art. 23 LTVA) | `220` |
| 9 | `EXONERE` | sale | 220 | — | TOUTES | Autre prestation exonérée | Autres prestations exonérées (art. 23, 107 LTVA) | *(neuf)* |
| 10 | `PSETR` | sale | 221 | — | TOUTES | Prestation fournie à l'étranger | Prestations fournies à l'étranger | `221` |
| 11 | `TRANSF` | sale | 225 | — | TOUTES | Transfert par procédure de déclaration | Transfert selon la procédure de déclaration (art. 38 LTVA) | `225` |
| 12 | `EXCLU` | sale | 230 | — | TOUTES | Prestation exclue sans option | Prestations exclues sans option (art. 21 LTVA) | `230` |
| 13 | `DIVERS` | sale | 280 | — | TOUTES | Autres déductions du chiffre d'affaires | Autres déductions du chiffre d'affaires | `280` |
| 14 | `APSETR` | acquisition | dérivé (382 / 383, à confirmer) | normal | TOUTES | Impôt sur les acquisitions, taux normal | Acquisition de prestations à l'étranger (art. 45 LTVA), taux normal | `383` |
| 15 | `APSETRRED` | acquisition | dérivé (382 / 383, à confirmer) | reduced | TOUTES | Impôt sur les acquisitions, taux réduit | Acquisition de prestations à l'étranger (art. 45 LTVA), taux réduit | *(neuf)* |
| 16 | `IPM` | purchase | 400 | normal | EFF | Impôt préalable — matériel et prestations | Matériel et prestations, taux normal | `400N` |
| 17 | `IPMRED` | purchase | 400 | reduced | EFF | Impôt préalable — matériel et prestations (taux réduit) | Matériel et prestations, taux réduit | `400R` |
| 18 | `IPMHEB` | purchase | 400 | special | EFF | Impôt préalable — matériel et prestations (taux spécial) | Matériel et prestations, taux spécial | `400S` |
| 19 | `IPI` | purchase | 405 | normal | EFF | Impôt préalable — investissements et charges | Investissements et autres charges d'exploitation, taux normal | `405N` |
| 20 | `IPIRED` | purchase | 405 | reduced | EFF | Impôt préalable — investissements et charges (taux réduit) | Investissements et autres charges d'exploitation, taux réduit | `405R` |
| 21 | `IPIHEB` | purchase | 405 | special | EFF | Impôt préalable — investissements et charges (taux spécial) | Investissements et autres charges d'exploitation, taux spécial | `405S` |
| 22 | `DEGR` | correction | 410 | — | EFF | Dégrèvement ultérieur de l'impôt préalable | Dégrèvement ultérieur (art. 32 LTVA) | `410` |
| 23 | `COR` | correction | 415 | normal | TOUTES | Correction de l'impôt préalable, taux normal | Double affectation, prestations à soi-même, part privée (art. 30 LTVA), taux normal | `415` |
| 24 | `CORRED` | correction | 415 | reduced | TOUTES | Correction de l'impôt préalable, taux réduit | Double affectation, prestations à soi-même, part privée (art. 30 LTVA), taux réduit | *(neuf)* |
| 25 | `REDDED` | correction | 420 | — | EFF | Réduction de la déduction de l'impôt préalable | Réduction de la déduction (subventions, art. 33 LTVA) | `420` |
| 26 | `SUBV` | outside | 900 | — | TOUTES | Subventions et taxes de séjour | Subventions, taxes de séjour et similaires (art. 18 al. 2 let. a à c LTVA) | `900` |
| 27 | `DONS` | outside | 910 | — | TOUTES | Dons, dividendes, dédommagements | Dons, dividendes, dédommagements et autres (art. 18 al. 2 let. d à l LTVA) | `910` |

Écarts et choix, tous au registre : chiffre **dérivé** pour `TVA*` et `APSETR*` (C-1c-17, C-1c-21) ; `DIMCP*` en méthode
effective seule, catégorie exigée (C-1c-2, Q-1c-2) ; `COR` et `CORRED` **avec catégorie** (la liste arrêtée les distingue
par le taux), ce qui change la règle du 415 (AC-10, C-1c-17, Q-1c-6) ; `EXPORT` et `EXONERE` distincts au même chiffre ;
noms clairs des codes normaux d'impôt préalable sans « taux normal » (forme de l'exemple de la décision : « Impôt
préalable — investissements et charges, 8,1 % (IPI · 405) », C-1c-6) ; les « Idem » de la liste arrêtée sont écrits en
toutes lettres dans les descriptions (`TVARED`, `DIMCPRED`, `DIMCPHEB`, `APSETRRED`, `IPMRED`, `IPMHEB`, `IPIRED`,
`IPIHEB`, `CORRED`). Les **groupes** de la liste arrêtée (ventes imposables ; diminutions de la contre-prestation ; ventes
non soumises ; impôt sur les acquisitions ; impôt préalable ; corrections de l'impôt préalable ; hors contre-prestation)
ne sont pas une donnée du code : le manuel (AC-16) les reprend tels quels, le sélecteur (81-1d) groupe par genre.

## Acceptance Criteria

**AC-1 — La migration de juridiction, DDL seul, non breaking.** `crates/kesh-db/migrations/20261205000001_vat_jurisdiction.sql`
(horodatage postérieur à `20261204000001`), chaque `ALTER TABLE` dans son instruction :

1. `vat_codes` : `ADD COLUMN jurisdiction CHAR(2) NOT NULL DEFAULT 'CH' COMMENT 'Juridiction du code (ISO 3166-1
   alpha-2) : CH = décompte suisse'`, `ADD CONSTRAINT chk_vat_codes_jurisdiction CHECK (BINARY jurisdiction REGEXP
   '^[A-Z]{2}$')` (C-1c-9 : forme `BINARY` des migrations récentes, non celle de `companies.country`, AC-1.6).
   `uq_vat_codes_company_code` **inchangée** (C-1c-12).
2. `vat_rates` : même colonne et `chk_vat_rates_jurisdiction` ; puis, dans deux instructions distinctes et dans cet
   ordre, `ADD CONSTRAINT uq_vat_rates_company_jurisdiction_rate_valid_from UNIQUE (company_id, jurisdiction, rate,
   valid_from)` **puis** `DROP INDEX uq_vat_rates_company_rate_valid_from` (l'ajout d'abord : aucune fenêtre sans clé ; la
   clé étrangère `fk_vat_rates_company` reste servie par `idx_vat_rates_company_active`, à vérifier en T0 par
   `SHOW INDEX FROM vat_rates`).
3. `vat_registrations` : `ADD COLUMN jurisdiction CHAR(2) NOT NULL DEFAULT 'CH'` et `chk_vat_registrations_jurisdiction` ;
   `ADD COLUMN scheme VARCHAR(20) NOT NULL DEFAULT 'domestic' COMMENT 'Régime : domestic, oss_union, oss_non_union, ioss,
   foreign_domestic'` et `chk_vat_registrations_scheme CHECK (BINARY scheme REGEXP '^[a-z][a-z_]{0,19}$')` — **forme
   seulement, aucune liste fermée** (C-1c-10) ; `MODIFY COLUMN vat_number VARCHAR(20) NOT NULL COMMENT 'Numéro TVA
   normalisé : CHE + 9 chiffres pour CH'` (C-1c-11) ; `DROP CONSTRAINT chk_vat_registrations_vat_number` puis, dans
   l'instruction suivante, `ADD CONSTRAINT chk_vat_registrations_vat_number CHECK ((BINARY jurisdiction = BINARY 'CH' AND
   BINARY vat_number REGEXP '^CHE[0-9]{9}$') OR (BINARY jurisdiction <> BINARY 'CH' AND BINARY vat_number REGEXP
   '^[A-Z0-9]{2,20}$'))` — le format `CHE` reste un filet pour `CH`, jamais une contrainte à élargir.
4. `accounts` : `DROP CONSTRAINT chk_accounts_role` puis `ADD CONSTRAINT chk_accounts_role` à **quatorze** valeurs, les
   douze de `20261204000001` plus `ForeignVatPayable` et `ForeignVatRecoverable`, en `BINARY` ; `singleton_role`
   **inchangée** (les deux rôles neufs ne sont pas des singletons ; l'élargir serait un `MODIFY COLUMN`, P3). La note
   sur la TVA étrangère (TVA-1.4) demandait **le même** élargissement que les rôles différés ; `20261204000001` étant
   passée sur des bases persistantes (P8), c'en est un second, par la même suppression-repose — écart écrit dans
   l'en-tête de la migration (validation P3).
5. **P1/P3, écrit en tête du fichier** : `ADD COLUMN` avec défaut, `ADD CONSTRAINT`, élargissement de deux `CHECK` par
   suppression-repose (précédent : `20261204000001`) et remplacement d'une clé unique **par une clé plus large**
   (`DROP INDEX` n'est pas une opération de P3 : **non breaking à la lettre** ; et au fond : tout ce que l'ancienne clé
   admettait, la nouvelle l'admet, `jurisdiction` valant `CH` partout). Le **seul** cas de P3 à la lettre est le `MODIFY
   COLUMN vat_number` : il porte `-- breaking-skip-bump: VARCHAR(12) élargi à VARCHAR(20), même type, NOT NULL et
   valeurs inchangés ; un binaire antérieur lit et écrit les mêmes numéros (et ne démarre de toute façon pas sur une base
   migrée, migration inconnue de sqlx)`, que la revue de code confirme (P4). `kesh_version_min_required` inchangé, aucun
   bump Cargo (P2, P2-bis). Le SQL qui défait la migration est en tête (suppression des colonnes et contraintes neuves,
   repose de l'ancienne clé, de l'ancien `CHECK` du numéro après retour de `vat_number` à `VARCHAR(12)` — seulement si
   aucune ligne étrangère n'existe —, de `chk_accounts_role` à douze valeurs si aucun compte ne porte un rôle étranger,
   `DELETE FROM _sqlx_migrations WHERE version = 20261205000001`).
6. **Forme de `companies.country`** (`20260418000001_country_code.sql:25-27`) : `CHECK (country REGEXP '^[A-Z]{2}$')`
   **sans** `BINARY` ; sous `utf8mb4_unicode_ci`, `REGEXP` suit la collation et laisse passer `ch` (note de
   `20261114000001_multi_currency_settings.sql:23-29`, C-37-1-1). La migration retient la forme `BINARY` ; le défaut de
   `companies.country` (et de `contacts.country`) est **hors périmètre** et s'ouvre en issue au développement (« on trace
   toujours »), numéro au Change Log.
7. **P5** : ligne `20261205000001_vat_jurisdiction.sql` au tableau de `docs/migrations-idempotence-audit.md` (verdict
   `tracked-by-sqlx` : re-exécution hors sqlx → 1060), en-tête `## Table d'audit (104 migrations)`, ligne `Total`
   (« + 1 Story 81-1c »), partition **recomptée** (`ls crates/kesh-db/migrations/*.sql | wc -l` = `grep -c '^| \`20'
   docs/migrations-idempotence-audit.md` = 104). **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`
   rend, au 2026-12-05, **onze fichiers** (recompté en validation P3 par `grep -rln` sur la branche de l'epic et sur
   celles de 81-4b et 81-5b ; la P1 en annonçait treize pour la même liste de onze noms) :
   `kesh-api/tests/sauvegarde_avant_migration.rs`,
   `kesh-api/src/pre_upgrade_backup/tests.rs`, et dans `kesh-db/tests/` : `migrations_upgrade_path.rs` (une
   quarantaine de lignes), `journal_entry_number_sequences_bootstrap.rs`, `audit_log_company_id_backfill.rs`,
   `accounts_role_backfill.rs`, `lettering_documents_backfill.rs`, `invoice_lines_revenue_account_backfill.rs`,
   `grouped_settlements.rs`, `closing_accounts_backfill.rs`, `common/mod.rs` (l'helper `apply_migrations_up_to`
   lui-même) ; **chaque site** est inspecté à T1 (résolution par version, ou garde-fou `assert_eq!` / assertion de
   montage) et déclaré au Change Log, la liste étant recomptée par la même commande. **Bases d'avant la migration
   peuplées par le dépôt courant** : un test qui monte un schéma antérieur à `20261205000001` puis passe par le dépôt
   d'aujourd'hui (précédent : `grouped_settlements.rs:254`, `invoices::create` puis validation, qui lit `vat_rates` par
   `ensure_rates_valid` ; le dépôt filtrera `jurisdiction = ?`) rend `1054 Unknown column` : `vat_rates.jurisdiction`
   (et, si un tel test lit les codes ou les inscriptions, `vat_codes.jurisdiction`, `vat_registrations.jurisdiction`,
   `scheme`) rejoint les colonnes posées le temps du semis puis retirées avant la montée (`COLONNES_TVA` de
   `kesh-db/tests/common/mod.rs:154`, patron de la tva1-4a AC-7 P6 et de la 47-1 ; même geste dans les helpers propres
   de `migrations_upgrade_path.rs`). Seule la nextest complète le révèle (exception `kesh-db`). **P7** : DDL seul,
   le test `every_data_backfill_migration_is_triaged` passe sans entrée (le détecteur classe sur le premier mot-clé :
   `ALTER`) ; à confirmer en le lançant. **Schéma de test** : `crates/kesh-db/test-schema/0001_schema_squash.sql`
   resynchronisé par `scripts/regen-test-schema.sh`, `crates/kesh-db/migrations.sha384` : **la ligne de la migration neuve y est
   requise** (`published_migrations_keep_their_checksums` rougit sur une migration absente du registre — le geste qui la
   déclare publiée, usage de l'epic pour les trois migrations TVA encore non publiées), et **se met à jour avec elle** tant
   que le fichier change avant la fusion (une ligne périmée rougit le même test) ; `test_schema_guard.rs` vert.

Tests (d'abord, `kesh-db/tests/vat_jurisdiction_schema.rs`, base au vrai `MIGRATOR` si la garde du squash l'exige, sinon
au squash) : un code, un taux, une inscription sans `jurisdiction` prennent `CH`, une inscription prend `domestic` ;
`'ch'`, `'C'`, `'C1'` refusés (4025, nom de la contrainte), `'CHE'` refusé par la longueur de `CHAR(2)` (1406 en mode
strict, non par la contrainte) ; deux taux de même `(company_id, rate, valid_from)` et de
juridictions différentes acceptés, de même juridiction refusés (1062, nom de la clé neuve) ; `scheme = 'Oss'` refusé,
`'oss_union'` et `'futur_regime'` acceptés (forme seule) ; inscription `CH` à numéro `DE123456789` refusée, inscription
`DE` à `DE123456789` acceptée, numéro de 20 caractères accepté ; un compte `ForeignVatPayable` et deux comptes actifs
`ForeignVatRecoverable` acceptés (non singleton) ; le test de `chk_accounts_role` de `journal_lines_vat_schema.rs:202-207`
suit (quatorze rôles). Le test de cohérence des singletons (`singleton_list_matches_sql_generation_expression`) reste vert.

**AC-2 — La juridiction et le régime en Rust (`kesh-core`).** Un module neuf `kesh-core/src/accounting/juridiction.rs`,
sans I/O : `Juridiction` (deux lettres ASCII majuscules, `Copy`), `Juridiction::CH`, `FromStr` (refus de toute autre
forme), `as_str`, `est_suisse()`. Dans `vat_settings.rs` : `VatScheme { Domestic, OssUnion, OssNonUnion, Ioss,
ForeignDomestic }` (**les cinq déclarées**, `ALL`, `as_str` = `domestic`, `oss_union`, `oss_non_union`, `ioss`,
`foreign_domestic`, `FromStr`) et `regime_admis(Juridiction, VatScheme) -> bool` : `CH` n'admet que `Domestic` ; une
autre juridiction admet les quatre autres. `valider_champs_inscription` (`vat_settings.rs:794`) prend la juridiction :
`CH` → `CheNumber` comme aujourd'hui ; autre → numéro rogné, majuscules, `^[A-Z0-9]{2,20}$` (champ `vatNumber`). La doc
de `ReglageAnnee`, de l'entité `VatYear` et de la table (dans l'en-tête de la migration neuve) dit que **`vat_years` est le
réglage du décompte suisse** ; la périodicité du guichet unique et de l'IOSS, fixée par la loi, n'y vit pas. Tests :
formes de `Juridiction` (`CH`, `DE` ; `ch`, `C`, `CHE`, `C1` refusés), table de vérité de `regime_admis` (2 × 5),
numéro étranger accepté et refusé, numéro suisse inchangé.

**AC-3 — L'accès aux taux par `(juridiction, catégorie, date)`, partout.** Dans `kesh-db/src/repositories/vat_rates.rs`,
**toute** lecture qui choisit, contrôle ou compare un taux prend une `Juridiction` et filtre `jurisdiction = ?` :
`find_for_category_at_date(executor, company_id, jurisdiction, category, date)` (la forme générique sur l'exécuteur de
81-4b est gardée ; **le seul accès** à un taux de catégorie, #395), `list_valid_for_company`, `rates_not_valid`,
`ensure_rates_valid`, `key_exists_in_tx` (clé `(company_id, jurisdiction, rate, valid_from)`),
`canonical_category_in_tx`, `has_overlap_in_category` (le non-chevauchement se juge **par juridiction et par
catégorie**). `list_all_by_company` (historique, export) et `find_by_id_for_company` restent sans filtre et rendent la
colonne. L'entité `VatRate` et `VAT_RATE_COLS` gagnent `jurisdiction` ; `NewVatRate` aussi, posée à `CH` par la route
`POST /vat-rates` et par l'installation (C-1c-13) ; `seed_default_swiss_rates_in_tx` écrit `jurisdiction = 'CH'` en
toutes lettres. **Tous les appelants actuels passent `Juridiction::CH`** : `routes/vat.rs:173`, `:319`, `:408` ;
`routes/products.rs:41` ; `routes/invoices.rs:678` ; `repositories/credit_notes.rs:482` ; `repositories/invoices.rs:2369` ;
`repositories/vat_codes.rs:472`, `:476` ; et, après la fusion de 81-4b, son appel de `repositories/vat_lines.rs` (AC-7),
qui passe la juridiction **du code**. La doc du module (`vat_rates.rs:15-35`) le dit. `GET /vat-rates` (liste datée) ne
rend donc que les taux `CH` ; `?history=true` les rend tous ; chaque taux porte `jurisdiction` (C-1c-14). **Les routes
suisses ne modifient qu'un taux suisse** : `PUT /vat-rates/{id}` et `DELETE /vat-rates/{id}` (`routes/vat.rs:391`, lecture
par `find_by_id_for_company`, sans filtre) rendent `404` pour un taux non `CH` — la route le décide sur
`existing.jurisdiction` juste après cette lecture, et `update_for_company` / `deactivate_for_company`
(`vat_rates.rs:377`, `:420`, qui relisent par le même `find_by_id_for_company`) rendent `NotFound` pour un taux non `CH`,
le dépôt se gardant lui-même comme pour les inscriptions (AC-5, C-1c-23) ; sans
cela, le contrôle de chevauchement du `PUT` (`:408`) jugerait un taux `DE` contre les taux suisses. La garde
`crates/kesh-api/tests/vat_rates_acces_garde.rs` gagne une assertion : toute requête `FROM vat_rates` de ce fichier, hors
`list_all_by_company` et `find_by_id_for_company`, porte `jurisdiction = ?` — le décompte de contrôle du seed
(`vat_rates.rs:515`) compte lui aussi les seuls taux `CH` actifs, sans quoi un taux étranger masquerait l'échec du seed suisse
(sonde
négative : une copie du fichier sans la clause la fait rougir, testée sur la fonction pure de la garde). Tests
(`kesh-db/tests/vat_rates_repository.rs`, `vat_rates_at_date.rs`) : un taux `DE` `normal` à 19 % en fixture ne sort ni de
`find_for_category_at_date(CH, "normal", …)` ni de `GET /vat-rates`, n'accepte pas une facture à 19 % (`rates_not_valid`
le refuse) et ne chevauche pas le `normal` suisse ; un taux `DE` à 8,10 % du 2024-01-01 coexiste avec le suisse (clé) ;
`PUT` et `DELETE /vat-rates/{id DE}` → `404` (`kesh-api/tests`, e2e des taux).

**AC-4 — La catégorie et le chiffre d'un code, par juridiction.** `rate_category` reste **sans liste fermée** (aucun
`CHECK` neuf ; celui de `20261203000001` ne contrôle que la non-vacuité) ; à l'enregistrement d'un code, la catégorie
est contrôlée contre les catégories des taux **de la juridiction du code** (`routes/vat_codes.rs:346`, appel de
`canonical_category_in_tx` avec `code.jurisdiction`, `CH` pour tout code créé par l'API). `form_box` est **documenté
comme « chiffre du décompte suisse »**, pour tout code, quelle que soit sa juridiction : doc de `VatCodeKind::form_boxes`
(`vat_codes.rs:65-77`), de `VatCodeRules`, de l'entité `kesh-db/src/entities/vat_code.rs`, en-tête de la migration neuve
(le `COMMENT` de `20261203000001` n'est pas modifié, P8) et `docs/api-external.md` ; la liste fermée des chiffres
(200 à 910) ne s'élargit jamais. `VatCodeResponse` (`routes/vat_codes.rs:84-127`) gagne `jurisdiction` (toujours rendu) ;
l'entité `VatCode` et ses colonnes aussi. Le corps de `POST` et `PUT /vat-codes` **ne l'accepte pas** (un champ inconnu
suit la règle actuelle de l'extracteur) ; `PUT` garde la juridiction du code. **Asymétrie voulue** avec les taux et les
inscriptions (`404` pour un objet non `CH`, AC-3, AC-5) : un code étranger reste modifiable et supprimable par les routes
des codes, parce que ses contrôles en base lisent **sa** juridiction (catégorie) et que `form_box` est, pour tout code,
le chiffre du décompte suisse (`valider_code` s'y applique sans contresens) ; les règles propres d'un code étranger
viendront avec l'epic qui les crée (C-1c-13) (validation P3). Tests : réponse `jurisdiction: "CH"` ; un
code `DE` de fixture garde `DE` après un `PUT` qui change son libellé ; un code dont la catégorie n'existe qu'en `DE`
(fixture `DE`, catégorie `standard`) est refusé pour un code `CH` (`rateCategory`).

**AC-5 — Les inscriptions : juridiction, régime, et le statut suisse seul.** L'entité `VatRegistration` et
`REGISTRATION_COLS` (`repositories/vat_settings.rs:22-23`) gagnent `jurisdiction` et `scheme`. **Les lectures du réglage
suisse ne voient que les inscriptions `CH` / `domestic`** : `load_for_company_on` (`:44-63`), `status_at_on` (`:82-121`)
et `find_registration_for_company` (`:151`) filtrent `jurisdiction = 'CH' AND scheme = 'domestic'` (deux constantes
liées, non écrites dans le SQL) — sans quoi une inscription au guichet unique rendrait la société « assujettie » en
Suisse (hypothèse muette, critère (d)). `create_registration_in_tx` (`:167`) écrit `CH` et `domestic` en toutes lettres ;
`update`/`delete` d'une inscription étrangère par les routes suisses → `404` (lue par `find_registration_for_company`).
`GET /vat-settings` ne rend que les inscriptions suisses, **réponse inchangée** (C-1c-15) ; `docs/api-external.md` le dit
(« inscriptions au registre suisse des assujettis »). **L'export global n'est pas une lecture du réglage suisse** : il lit
aujourd'hui les inscriptions par `load_for_company` (`kesh-api/src/exports/global.rs:438`), que ce filtre priverait des
inscriptions étrangères alors que `vat_registrations.csv` gagne `jurisdiction` et `scheme` (AC-15) ; il passe donc par une
lecture **non filtrée** du dépôt (`list_all_registrations_by_company` : toutes les inscriptions de la société, comme
`list_all_by_company` pour les taux ; les années, réglage suisse, restent lues par `load_for_company`), et `load_for_company`
ne garde que ses appelants du réglage (C-1c-23). **Le dépôt se garde lui-même** : l'`UPDATE` et le `DELETE` d'une
inscription (`update_registration_in_tx`, `delete_registration_in_tx`) portent la même condition `CH` / `domestic`, la route
n'étant pas la seule barrière (`routes/vat_settings.rs:729` et `:797` lisent d'abord par le chargeur filtré). Les contrôles de chevauchement et de couverture (`controler_inscription`,
`couverture`) ne voient donc qu'elles. Tests (`kesh-db/tests/vat_settings_repository.rs`, `kesh-api/tests/…vat_settings…`) :
société avec la seule inscription `DE`/`oss_union` en fixture → `status_at` `NonAssujetti` ; inscription `CH` et `DE`
chevauchantes → aucun refus de chevauchement ; `DELETE /vat-settings/registrations/{id DE}` → `404` ; numéro `CH` toujours
contrôlé (modulo 11) ; l'inscription `DE` figure à `vat_registrations.csv` de l'export global (AC-15).

**AC-6 — Les rôles de compte de TVA étrangère.** `ForeignVatPayable` (« TVA étrangère due ») et `ForeignVatRecoverable`
(« TVA étrangère récupérable ») ajoutés à `AccountRole` dans `kesh-core/src/chart_of_accounts/mod.rs:51-115` et
`kesh-db/src/entities/account.rs:95-215` (`ALL` à quatorze, `as_str`, `FromStr`) : **non singletons** (les trois sites de
`is_singleton`, liste commentée `:122-150`) ; un compte d'actif ou de passif (règle bilan/résultat inchangée) ;
`is_vat_account` (`account.rs:158`) **vrai** pour eux (un compte de TVA étrangère ne porte jamais de code par défaut :
`repositories/accounts.rs:895`, refus `VAT_DEFAULT_ON_VAT_ACCOUNT`). `accepts_account_type`
(`kesh-core/src/chart_of_accounts/mod.rs:175`) les admet à l'actif et au passif, comme les rôles différés, **sans
changement de code** (bras `_` ; seule sa doc, « les 11 autres sont des postes de bilan », passe à treize ; test
`role_accepts_only_the_right_side_of_the_chart` étendu). Le test du bilan (`kesh-report/src/balance_sheet.rs:491-517`)
n'est **pas** exhaustif à la compilation (liste littérale, `equity_role_rank` a un bras `_`) : **`kesh-report` n'est pas
touché** (lu le 2026-12-05, validation P1). Le commentaire « 12 rôles » du test de cohérence du `CHECK`
(`kesh-db/src/repositories/accounts.rs:6838`) passe à quatorze ; le test, qui compare à `AccountRole::ALL`, suit seul.
Frontend, sur les sites de 81-5b : `ACCOUNT_ROLES` et le type `AccountRole` (`features/accounts/accounts.types.ts`),
`ROLE_FALLBACK` de `routes/(app)/accounts/+page.svelte` (`:68-79` sur l'epic, `:80-93` sur la branche de 81-5b),
`VAT_ACCOUNT_ROLES` de
`features/journal-entries/vat-lines.ts:13` (`isVatAccountRole`) ; clés `account-role-foreign-vat-payable` et
`account-role-foreign-vat-recoverable` dans les quatre catalogues (C-1c-20). Tests : `kesh-core` (`ALL`, singletons),
`kesh-db` (deux comptes `ForeignVatRecoverable` actifs ; défaut de code refusé sur un compte `ForeignVatPayable`),
`kesh-api` (`POST /accounts` avec le rôle ; refus du défaut), Vitest (`accounts.test.ts`, `vat-lines.test.ts`,
libellé à l'écran).

**AC-7 — Le contrôle des lignes de TVA par juridiction (reprise de 81-4b).** Sites de 81-4b (branche, `vat_lines.rs`
de `kesh-core`, lignes citées au commit `8f1db4da1`) — **aucun AC de 81-4b ne change d'objet** ; ses refus s'étendent :

1. `CodeLu` (`:118`) gagne `jurisdiction: Juridiction` ; `kesh-db/src/repositories/vat_lines.rs` `code_lu` (`:43-54`)
   la lit ; les fixtures de `vat_lines_tests.rs` (`fn code`, `:54`) la posent à `CH`.
2. `CodeLu::exige_l_assujettissement` (`:136`) rend **faux** pour un code non `CH` : l'assujettissement **suisse** ne
   juge pas un code étranger (rang 3, et la proposition qui l'emploie). Q-1c-5.
3. Rang 4 (`NotValidForMethod`) : inchangé, pour tous les codes (un code étranger de fixture est valide pour les trois
   méthodes).
4. Rang 5 (`TaxLineNotAllowed`, `:430`) : **seulement pour un code `CH`** — en TDFN ou en taux forfaitaire, la ligne de
   TVA d'un code étranger est admise (note § 5.3).
5. Rang 6 (`TaxLineNotOnVatAccount`, `:432-440`) : une ligne `tax` d'un code `CH` va sur `VatPayable` ou
   `VatRecoverable` (les rôles différés restant à TVA-7, comme aujourd'hui), celle d'un code étranger sur
   `ForeignVatPayable` ou `ForeignVatRecoverable` ; une ligne `tax` sur un compte **d'aucun** de ces rôles rend le rang 6
   tel quel. Le « (ou différé) » de l'addendum et de la note (TVA-1.4) vise les lignes différées du mode « contre-
   prestations reçues », que TVA-7 ouvre : 81-1c garde, pour un code `CH`, la règle de 81-4b (une ligne `tax` d'un code
   `CH` sur un compte différé rend le rang 6), sans l'étendre ni la restreindre.
6. **Rang 6 bis, neuf** : une ligne `tax` sur un compte de TVA **de l'autre juridiction** (code `CH` sur un compte
   `Foreign*`, code étranger sur un compte de TVA suisse ou différé) → `CodeRefusTva::TaxLineJurisdictionMismatch`,
   `VAT_TAX_LINE_JURISDICTION_MISMATCH` (`400`, par ligne, `details.line`), placé entre les rangs 6 et 7 dans
   `CodeRefusTva` (`:252`, ordre dérivé `PartialOrd`) et dans `controler_lignes` ; message
   `error-vat-line-tax-line-jurisdiction-mismatch` dans les quatre catalogues (patron de
   `error-vat-line-tax-line-not-on-vat-account`, `fr-CH/messages.ftl:4967` de la branche) ; traduction dans
   `kesh-api/src/errors.rs` (patron `C::TaxLineNotOnVatAccount => par_ligne(`, `:2039` de la branche) ; table des
   erreurs de `docs/api-external.md` (C-1c-16).
7. Rang 7 (`est_compte_de_tva`, `:382`) : les rôles `Foreign*` comptent comme comptes de TVA (une ligne de base n'y va
   pas).
8. Avertissements : la table des taux de `controler_lignes` (`taux: HashMap<String, Option<Decimal>>`, et sa
   construction `vat_lines.rs` de `kesh-db`, `:89-98`) est **clée par `(Juridiction, String)`** ; le taux d'un code se lit
   par `find_for_category_at_date(…, code.jurisdiction, catégorie, date)` ; la part déductible (`:495`,
   `sur_impot_prealable`) vaut aussi pour `ForeignVatRecoverable`.
9. **Conséquence du `415` à catégorie (AC-10), dite et non subie** : `avertissements_du_groupe` (`:451`, sortie en `:458-460` de la
   branche) ne s'arrête que pour un code **sans** catégorie ; `COR` et `CORRED`, qui en portent une, entrent donc dans
   l'avertissement base × taux et dans « TVA oubliée » (groupe sans ligne de TVA en effective), que l'ancien `415` ne
   déclenchait jamais. C'est voulu — la liste arrêtée distingue `COR` et `CORRED` **par le taux**, donc la correction se
   calcule base × taux comme un impôt préalable —, sans nouveau code : un groupe `COR` (base 100,00, ligne de TVA 8,10)
   ne rend aucun avertissement, une ligne de TVA de 5,00 rend `AMOUNT_DEVIATION`. Si le mainteneur lit autrement le
   chiffre 415 (un montant d'impôt, non une base), la parade est d'une condition (`c.kind == Correction` rend `Vec::new()`) :
   Q-1c-8.
10. **Rang 8 (`SaleCodeOnExpenseDebit`, `:444` de la branche) inchangé, `DIMCP*` compris** : `DIMCP`, `DIMCPRED`, `DIMCPHEB`
    sont les premiers codes de vente qui se passent **au débit** (rabais, escompte, perte sur ventes) ; ils se passent
    sur un compte de produit (ou de déduction de produit), jamais sur une charge, et le rang 8 refuse un code de vente au
    débit d'un compte de type charge : un plan qui porte les pertes sur clients en charge doit les passer sans code de
    vente (le sens du rang 8 ne change pas). Test : `DIMCP` au débit d'un compte de produit accepté, au débit d'une
    charge → `VAT_SALE_CODE_ON_EXPENSE_DEBIT`.

Tests d'abord (`vat_lines_tests.rs` et `kesh-api/tests/journal_entries_vat_e2e.rs` de 81-4b, helper SQL `code(…)` étendu
d'une juridiction) : code `DE` de fixture et comptes `Foreign*` — en effective, `tax` `DE` sur `ForeignVatPayable`
accepté ; en TDFN, accepté, et `tax` `CH` toujours refusé `VAT_TAX_LINE_NOT_ALLOWED` ; société non assujettie en Suisse,
ligne `DE` acceptée (rang 3 muet) ; `tax` `CH` sur `ForeignVatRecoverable` et `tax` `DE` sur `VatPayable` →
`VAT_TAX_LINE_JURISDICTION_MISMATCH` ; `tax` `DE` sur un compte de charge → `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` ; ligne de
base `DE` sur `ForeignVatPayable` → `VAT_BASE_LINE_ON_VAT_ACCOUNT` ; avertissement base × taux d'un groupe `DE` lu au taux
`DE` (fixture 19 %), non au taux suisse ; groupe `COR` (catégorie `normal`) : base 100,00 et TVA 8,10 sans avertissement,
TVA 5,00 → `AMOUNT_DEVIATION` (point 9) ; un test de rang qui place 6 bis entre 6 et 7.

**AC-8 — Le jeu suisse définitif.** `JEU_SUISSE` (`kesh-core/src/accounting/vat_codes.rs:392`) compte les
**vingt-sept** codes du tableau, dans cet ordre, chacun valide par `valider_code`, codes et clés uniques sans casse,
chaque code ≤ 16 caractères, **lettres majuscules ASCII seulement** (le nom ne porte plus de chiffre). `CodeDuJeu`
gagne `description_key`. Tests : `jeu_suisse_vingt_sept_codes_valides_et_uniques` remplace
`jeu_suisse_vingt_et_un_codes_…` (`:795`) ; `jeu_suisse_aucun_code_ne_porte_de_chiffre` (`^[A-Z]+$`) ; chaque code a ses
deux clés ; `CHIFFRES_COUVERTS` (`:509`) devient la liste des chiffres **fixes** du jeu (205, 220, 221, 225, 230, 235, 280,
400, 405, 410, 415, 420, 900, 910) et un test neuf vérifie que le jeu couvre aussi, à toute date d'une version, chacun des
chiffres dérivés de cette version (AC-9).

**AC-9 — Le chiffre daté.** Un module neuf `kesh-core/src/accounting/vat_chiffres.rs`, sans I/O :

- `VERSIONS_DES_CHIFFRES` : les versions du formulaire, chacune avec sa date de début (incluse) et de fin (exclue, `None`
  pour la courante), et sa table « genre et catégorie → chiffre » :

  | Version | Du | Au | sale `normal` | sale `reduced` | sale `special` | acquisition (toute catégorie) |
  |---|---|---|---|---|---|---|
  | 2018 | 2018-01-01 | 2024-01-01 | 302 | 312 | 342 | 382 |
  | 2024 | 2024-01-01 | — | 303 | 313 | 343 | 383 |

  chaque nombre étant une **constante nommée** (`CHIFFRE_VENTE_NORMAL_2024`, `CHIFFRE_ACQUISITION_2018` …) dont le
  commentaire dit qu'elle est **à confirmer** (Q-1c-1 ; l'acquisition agrégée en une ligne : C-1c-21) ;
- `chiffre_du_code(kind, form_box, rate_category, date) -> Option<u16>` : le `form_box` s'il est posé (chiffre fixe) ;
  sinon, pour `sale`, le chiffre de la catégorie dans la version qui couvre `date`, et pour `acquisition` le chiffre de
  la version **quelle que soit la catégorie** (C-1c-21) ; `None` pour une date antérieure à la première version, une
  vente d'une catégorie absente de la table (catégorie propre à la société), un autre genre ;
- la version se choisit par la **date de l'opération** (celle du taux), non par la période déclarée (C-1c-4, Q-1c-3).

Tests d'abord : bornes (2017-12-31 → `None`, 2018-01-01 → 302, 2023-12-31 → 302, 2024-01-01 → 303), chaque catégorie,
l'acquisition aux deux catégories et à une catégorie propre à la société (chiffre de la version), un chiffre fixe rendu
tel quel à toute date, vente de catégorie inconnue → `None` ; versions
sans trou ni chevauchement ; aucun chiffre dérivé n'appartient à `form_boxes()`.

**AC-10 — `valider_code` suit le jeu.** Dans `valider_code` (`vat_codes.rs:298`), `form_boxes()` (`:67-77`) et
`categorie_exigee` (`:274-283`) :

- `sale` admet **235**, catégorie **exigée** (comme 205) ;
- `acquisition` n'a **plus de chiffre fixe** : `form_boxes()` rend `&[]`, l'absence de chiffre est admise (dérivé), la
  catégorie reste exigée ; un chiffre posé est refusé par un refus neuf `FormBoxDerived(kind)` (« le chiffre de ce genre
  se déduit du taux à la date : n'en posez pas », champ `formBox`) ;
- `correction` **415** : catégorie **exigée** (410 et 420 : interdite) ;
- une fonction publique `chiffre_facultatif(kind) -> bool` (`sale`, `acquisition`) dit quels genres admettent l'absence
  de chiffre ; `valider_code` et la garde G31 (AC-13) la lisent ;
- la doc de `valider_code` (tableau au-dessus de `:298`) et du genre `Acquisition` (`:37`) suivent ;
- **Aucune règle d'antériorité** (C-0-11 retire C-1c-22, C-1c-25 et C-1c-27 ; C-1c-24, l'ordre lecture puis règle, reste pour l'exception seule) :
  `valider_code` s'applique tel quel au `POST` **et** au `PUT`. **Une seule exception, testée** : un `PUT` de
  **désactivation** — corps égal au code lu, `active` à `false` — (désactiver un code employé qui ne suit plus les
  règles, par exemple un code d'une base de développement créé avant 81-1c) reste possible sans revalider les règles de
  `valider_code` ; la **réactivation** d'un code hors des règles reste refusée (`400`), un code inactif qui ne les suit
  pas ne revenant pas à l'emploi sans être rendu conforme (C-1c-28, validation P5). Lu au code (2026-12-05,
  validation P4) : il ne l'est **pas** aujourd'hui — `analyser` (`routes/vat_codes.rs:208`, appelée en `:506` avant toute
  lecture) rappelle `valider_code` sur le corps entier, et le `PUT` remplace le code entier. Réalisation : `analyser`,
  pour le `PUT`, ne garde que la **forme** (analyse des champs, longueurs, méthodes, équivalences) et rend le refus de
  règle de `valider_code` **sans le lever** ; le handler lit le code et contrôle la version (`:511-516`), puis lève ce
  refus **sauf si** la fonction pure `ne_fait_que_desactiver(&code_lu, &équivalences_lues, &corps_analysé)` (module de
  la route, testée seule) rend vrai : `active` du corps à `false`, et code, libellé, genre, chiffre, catégorie, méthodes,
  part déductible et équivalences **égaux** à ceux du code lu (`active` et `version` exceptés ; les équivalences
  comparées comme **ensembles** de couples méthode-cible, l'ordre du corps n'y comptant pas ; comparaison **stricte** des valeurs, le code et la catégorie en octets : le client renvoie ce qu'il a lu, une autre graphie (`tva` pour `TVA`) rend le refus de règle, sans danger) ; la fonction est évaluée **après** `controler_en_base`, qui ramène la catégorie à sa graphie canonique (`:339`) ; un `PUT` de désactivation d'un code déjà inactif est admis (sans effet) ; les autres contrôles du `PUT` (`controler_en_base`,
  doublon, gel d'un code employé) s'appliquent dans tous les cas. Le `POST` appelle `valider_code` comme aujourd'hui.
  **Conséquence visible, dite** : l'ordre d'avant (règle puis lecture) devient lecture puis règle — un `PUT` dont le
  corps viole une règle de fond sur un code absent rend `404`, sur une version périmée `409` (et non `400`), une erreur de
  **forme** restant `400` avant tout `404` ou `409` ; dit au Change Log du développement et à `docs/api-external.md`
  (AC-16). L'écran n'offre pas l'exception (le dialogue envoie le code entier et valide côté client) : elle sert l'API
  et les intégrateurs, une base de développement se recrée (C-0-11).

Tests : `vente_235_exige_une_categorie`, `acquisition_sans_chiffre_admise`, `acquisition_chiffre_pose_refuse` (383 et 382
refusés, `FormBoxDerived`, champ `formBox`), `correction_415_exige_une_categorie`, `correction_410_420_sans_categorie` ;
réécrits : `acquisition_383_exige_une_categorie` (`:664`), `chiffre_hors_de_son_genre_refuse` (`:698`) ; exception de
l'état (`kesh-api/tests/vat_codes_e2e.rs`, code posé par SQL à un chiffre ou une catégorie hors des règles neuves, par
exemple une acquisition à 383) : `PUT` de désactivation (corps égal, `active: false`) → `200` et le code est inactif ;
le même `PUT` qui change aussi le libellé → `400` (règle de fond) ; le même code, inactif, réactivé par un `PUT` qui ne
change que `active` (`true`) → `400` (règle de fond) ; un `POST` d'acquisition à 383 → `400` `FormBoxDerived` ; erreur de forme
sur un code absent → `400`, erreur de règle sur un code absent → `404`, sur une version périmée → `409` ; la fonction
`ne_fait_que_desactiver` (vrai : corps égal, `active` à `false`, équivalences dans un autre ordre comprises ; faux : un
champ ou une équivalence diffère, ou `active` à `true`). Le refus neuf a
son texte `#[error]` français comme les autres variantes de `VatCodeRuleError` : le serveur ne les traduit pas
(`champ(e.champ(), e)`, `routes/vat_codes.rs:197-199`) et **aucune clé neuve** n'est due pour lui — le dialogue ne propose aucun
chiffre pour un genre à chiffre dérivé (`vat-codes.rules.ts`), si bien que `FormBoxDerived` n'est atteignable que par l'API.

**AC-11 — L'installation du jeu définitif, sans renommage (C-0-11).** Aucune migration n'écrit de données. L'action
explicite *Installer le jeu suisse* (`POST /api/v1/vat-codes/swiss-set`, `routes/vat_codes.rs:644` ;
`install_swiss_set_in_tx`, `repositories/vat_codes.rs:441-506`) n'installe que le jeu définitif de l'AC-8 : un code déjà
présent (comparaison par la base : `tva` compte comme `TVA`) est **ignoré** et listé dans `codes_skipped`, **comme en
81-1a** (cette liste ne porte pas de raison ; la raison `exists` est celle des taux, `RateSkipReason::Exists`, inchangée).
**Rien n'est renommé, fusionné ni supprimé** : le compte rendu `SwissSetReport`, son JSON, `installed_anything()`, l'entrée
d'audit `vat_code.swiss_set_installed`, l'ordre des verrous (`companies → vat_codes → vat_rates`) et la doc de la route
(« n'ajoute que ce qui manque, ne modifie rien ») **ne changent pas** ; la route, l'onboarding (`onboarding.rs:1216`) et la
démonstration (`kesh-seed`) appellent toujours la même fonction. `JEU_SUISSE` change de contenu (AC-8), la fonction non.
- **Une base qui porte l'ancien jeu** (posé par 81-1a : `VN`, `220`, `400N`, `383`…) n'est pas migrée : l'installation y
  ajoute les vingt-sept codes **à côté** des anciens, qu'elle ne touche pas. Aucune version publiée ne l'a livré : de telles
  bases sont de développement ou de démonstration et **se recréent** (note aux Dev Notes et aux notes de version, **sans
  mention au manuel utilisateur**).
- Les anciennes clés `vat-code-std-vn` … `vat-code-std-420` sont **retirées** des quatre catalogues (C-1c-5, sa
  partie maintenue par C-0-11) ; un ancien code laissé en base affiche donc la clé brute.

Tests (`kesh-db/tests/vat_codes_repository.rs`) : société neuve → vingt-sept installations, aucune ignorée ; un code
déjà présent (`TVA`, et `tva` écrit en minuscules par SQL) → ignoré, les vingt-six autres installés, la ligne présente
intacte (`id`, `version`, libellé) ; base portant l'ancien jeu (posé par SQL) → les vingt-sept codes installés, anciens
codes intacts ; seconde installation → rien (aucune entrée d'audit).

**AC-12 — Le chiffre et le taux à la date, par l'API.** `GET /api/v1/vat-codes` accepte un paramètre facultatif
`date=AAAA-MM-JJ` (même analyse et même refus que le `?date=` de 81-2a : `400 VALIDATION_ERROR` qui nomme `date`, bornes
de date stockable, `dates_recues::borner`). Avec lui, chaque code porte `atDate: { date, rate, formBox }` : `rate`, le
taux de sa catégorie **dans sa juridiction** à cette date (`find_for_category_at_date`), chaîne décimale comme
`VatRateResponse`, `null` sans catégorie ou sans taux ; `formBox`, `chiffre_du_code` (AC-9). Sans `date`, aucun `atDate`.
Le champ `formBox` existant reste le chiffre **posé** (`null` pour un chiffre dérivé). Les taux des catégories se lisent
**une fois par (juridiction, catégorie)**, non par code. Ajout au contrat, non breaking. Tests
(`kesh-api/tests/vat_codes_e2e.rs`) : `TVA` à 2023-06-30 → `7.70` et 302, à 2024-01-01 → `8.10` et 303 ; `APSETR` → 382 /
383 ; `EXPORT` → `rate: null`, 220 ; `date` invalide ou hors bornes → 400 ; sans `date`, clés égales à celles d'avant plus
`jurisdiction`.

**AC-13 — L'écran des codes : ce que G31, G32 et les règles imposent.** (`frontend/src/lib/features/vat-codes/`)

- `vat-codes.rules.ts` (`VAT_CODE_RULES`) : `{ kind: 'sale', formBox: 235, category: 'required' }` ajoutée ;
  `{ kind: 'acquisition', formBox: 383, … }` remplacée par `{ kind: 'acquisition', formBox: null, category: 'required' }` ;
  `{ kind: 'correction', formBox: 415, category: 'required' }`. G31 (`crates/kesh-api/tests/textes_coherents.rs:4837`,
  `:4980` et suivantes) reste verte ; si sa lecture du serveur suppose que seul `sale` admet l'absence de chiffre, elle
  lit `chiffre_facultatif` (AC-10), avec un test de sa fonction pure.
- `vat-codes-labels.ts` (`VAT_CODE_FORM_BOX_LABELS`, `:39-55`) : 235 ajouté (« Diminutions de la contre-prestation »),
  383 retiré ; G32 verte ; quatre catalogues : `vat-codes-box-235` ajoutée, `vat-codes-box-383` retirée ;
  `MOTIFS_DYNAMIQUES` de `i18n-keys.test.ts` suit.
- Le dialogue (`VatCodeDialog.svelte`) propose « chiffre déduit du taux à la date » pour `sale` **et** `acquisition`
  sans chiffre ; il ne propose aucun chiffre pour `acquisition` (les règles de l'écran suivent celles du serveur, G31).
  Aucun traitement d'un code antérieur hors des règles (C-0-11 : de tels codes n'existent que sur des bases de
  développement, qui se recréent) ; le chiffre `383`, dont la clé `vat-codes-box-383` est retirée, s'afficherait par le
  repli de `formBoxLabel` (le chiffre seul). La liste de l'écran montre pour un chiffre dérivé « déduit du taux (303
  aujourd'hui) » (lu par `GET /vat-codes?date=<aujourd'hui de Zurich>`, AC-12) et, sous le nom clair, la **description** du
  code du jeu (`codeDescription`, à côté de `codeLabel`, `vat-codes-labels.ts:85` ; un texte libre n'a pas de description).
  Le compte rendu de l'installation (page `routes/(app)/settings/vat-codes/`) **ne change pas** (AC-11).
- Les trois `<select>` d'équivalence (`VatCodeDialog.svelte:428-440`) **ne changent pas** ici (81-1d).
- **Angle mort assumé, tracé** : une équivalence de méthode, ou le code par défaut d'un compte, qui désignerait un code d'une
  **autre juridiction** n'est contrôlé nulle part en 81-1c (`controler_en_base`, `repositories/accounts.rs:885-895`) ; aucun code
  étranger ne se crée par l'API ni par l'écran (C-1c-13), si bien que le cas n'est atteignable que par les fixtures. Une issue
  s'ouvre au développement (« on trace toujours », numéro au Change Log) ; la règle (même juridiction) viendra avec l'epic qui
  crée le premier code étranger.

- `codeDescription` est un **second site non résolu** (clé composée depuis `vat_codes.label`) : il rejoint l'inventaire des
  sites non résolus de `i18n-keys.test.ts`, à côté de `ANGLE_MORT_LIBELLE_DE_CODE` (`:1624`, qui cite `vat-codes-labels.ts:86`
  en dur et suit le déplacement de la ligne).

Tests Vitest : `vat-codes.rules.test.ts` (acquisition sans chiffre, 235, 415 à catégorie), `vat-codes-labels.test.ts`,
`vat-codes.validate.test.ts` (acquisition sans chiffre admise, catégorie exigée ; 415 sans catégorie refusé),
`VatCodeDialog.test.ts` (acquisition : aucun chiffre proposé, catégorie montrée), `vat-codes-page.test.ts` (liste avec
chiffre déduit et description).

**AC-14 — Textes, quatre locales.** Les vingt-sept noms clairs et vingt-sept descriptions du jeu, `vat-codes-box-235`, le
refus `VAT_TAX_LINE_JURISDICTION_MISMATCH` (message d'API traduit, patron des refus de 81-4b ; `FormBoxDerived` n'en a pas, AC-10), les deux rôles et le chiffre déduit, dans `fr-CH`, `de-CH`, `it-CH`, `en-CH`, **codes non
traduits**. Gardes : `vat_codes_libelles.rs` (libellés **et descriptions** du jeu dans les quatre locales), G31, G32,
`sitesTotal` de `i18n-keys.test.ts` (`:1474`) **recompté** après coup, `npm run lint-i18n-ownership`, garde des libellés
en dur. Aucun nom de logiciel tiers dans les textes.

**AC-15 — Sauvegarde et export.** Les quatre colonnes neuves (`vat_codes.jurisdiction`, `vat_rates.jurisdiction`,
`vat_registrations.jurisdiction`, `vat_registrations.scheme`) sont inscrites à `ABSENCES_ADMISES_EPIC_37`
(`kesh-db/src/backup.rs:176`, `Absence::Colonne`, migration `20261205000001`) : une sauvegarde antérieure se réimporte,
colonnes à leur défaut (`CH`, `domestic`) ; le test de la liste (colonne présente au schéma, non obligatoire, créée par le
SQL de la migration) passe. L'export global (`kesh-api/src/exports/csv_tables.rs`) ajoute `jurisdiction` **en fin de
ligne** de `vat_codes.csv` et `vat_rates.csv`, `jurisdiction` puis `scheme` en fin de `vat_registrations.csv` ; les
colonnes d'avant ne bougent pas ; `docs/api-external.md` décrit l'ordre. Tests : `admin_full_import_e2e.rs` (aller-retour
avec un code, un taux et une inscription `DE` de fixture ; import d'une sauvegarde sans les colonnes),
`exports_global_e2e.rs` (en-têtes), et la garde de colonnes de `csv_tables.rs` (test sur `TABLES_EXPORTEES`, `:3100` et suivantes),
qui rougit tant qu'un en-tête ne porte pas une colonne neuve de la base.

**AC-16 — Documentation.** `docs/api-external.md` : `jurisdiction` des codes et des taux (réponses et export),
`jurisdiction` et `scheme` des inscriptions (export seulement : `GET /vat-settings` inchangé, AC-5) ; `PUT` et `DELETE`
d'un taux non suisse → `404` (AC-3) ; l'exception du `PUT` de désactivation (corps égal, `active: false`) et l'ordre lecture-puis-règle du `PUT` (AC-10) ; `form_box` =
chiffre du décompte suisse ; `GET /vat-codes?date=` et `atDate` ; codes lisibles et `swiss-set` (n'installe que le jeu définitif, ignore un code présent) ; `FormBoxDerived` ; `VAT_TAX_LINE_JURISDICTION_MISMATCH` ; rôles
`ForeignVatPayable`, `ForeignVatRecoverable` (export des comptes, `VAT_DEFAULT_ON_VAT_ACCOUNT`) ; `GET /vat-rates` limité
aux taux suisses, l'historique à tous ; `vat_years` réglage du décompte suisse. Manuel FR
(`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, section *Codes TVA*, `:571-650`, jeu énuméré par ses
anciens codes `:623-627`, méthodes `:644-645`) : les vingt-sept codes par groupe (les sept groupes de la liste arrêtée), le chiffre déduit du taux à la date
(302 avant 2024, 303 depuis), **aucune mention** de l'ancien jeu ni de son renommage (C-0-11) ; `administration/premier-demarrage.tex:472` (« n'ajoute que ce qui manque et ne modifie rien ») reste **exact** ; le chapitre
du plan comptable (`plan-comptable.tex`, rôles, tel que 81-5b l'a laissé) nomme les deux rôles étrangers. Garde G1 du
manuel verte, contrôle du PDF régénéré localement (`pdftotext … | tr '\n' ' '`) ; **aucun PDF commité**.

**AC-17 — E2E.** `frontend/tests/e2e/vat-codes.spec.ts` : installation sur une société neuve → vingt-sept codes, rangés
dans l'ordre du serveur (genre dans l'ordre de déclaration, puis code octet par octet, `routes/vat_codes.rs:442-446`,
que l'écran ne retrie pas : les ventes s'ouvrent donc sur `DIMCP`, non sur `TVA`), la ligne `TVA` portant le chiffre
« déduit du taux (303 aujourd'hui) » et sa description ; un compte créé avec le rôle
`ForeignVatPayable` à l'écran des comptes (spec de 81-5b ou `accounts`). Captures (thème clair, hors dépôt,
`kesh-gate-logs/`) : liste des codes, dialogue d'un code d'acquisition (aucun chiffre proposé), compte rendu d'une installation sur société neuve.

**AC-18 — Aucune régression.** Les tests qui citent les anciens codes sont réécrits avec les nouveaux, sans en retirer
d'assertion : `kesh-core/src/accounting/vat_codes.rs` (tests), `kesh-db/tests/vat_codes_repository.rs`,
`vat_codes_schema.rs`, `kesh-api/tests/vat_codes_e2e.rs`, `admin_full_import_e2e.rs`, `exports_global_e2e.rs`, et côté
frontend `vat-codes.api.test.ts`, `vat-codes-page.test.ts`, `VatCodeDialog.test.ts`, `vat-codes.rules.test.ts`,
`vat-codes.validate.test.ts`, `i18n-keys.test.ts`, `tests/e2e/vat-codes.spec.ts` — inventaire à T0 par
`grep -rnE "\b(VN|VR|VS|400N|400R|400S|405N|405R|405S|383)\b" crates frontend/src frontend/tests`, en écartant
`kesh-qrbill/src/validation.rs`, hors sujet ; le chiffre `383` légitime (table datée, refus `FormBoxDerived`) reste. Les
doc-comments que cet inventaire rend aussi suivent : `kesh-db/src/repositories/vat_codes.rs:14` et `:430` (exemple
« `vn` heurte `VN` », écrit avec un code du jeu définitif), et la clé des taux `(company_id, rate, valid_from)` de la
doc d'`install_swiss_set_in_tx` (`:436`), qui devient `(company_id, jurisdiction, rate, valid_from)` (AC-3). Les
tests de 81-4b et de 81-5b fusionnés (`journal_entries_vat_e2e.rs`, `account-vat-default-reports.spec.ts`) installent le
jeu par la route ou posent leurs codes par SQL : relus à T0, ils ne citent aucun ancien code (vérifié le 2026-12-05 sur
leurs branches).

## Tasks / Subtasks

- [x] **T0 — Relecture** après la fusion de 81-4b et 81-5b dans l'epic : chaque ligne citée (Dev Notes) ; `SHOW INDEX
  FROM vat_rates` sur une base de dev à jour (clé étrangère servie) ; la lecture du serveur par G31 ; l'inventaire P6 (AC-1.7) ; l'inventaire des anciens codes (AC-18).
- [x] **T1 — Tests de la migration d'abord** (AC-1), puis la migration, P5 (compteurs recomptés), P6 (sites inspectés),
  P7 (test lancé), squash, `migrations.sha384`. ⚠️ nextest **complète** dès ce commit (règle de l'epic : tout patch de
  `kesh-db`).
- [x] **T2 — `kesh-core`, tests d'abord** (AC-2, AC-6, AC-8 à AC-10, AC-7 côté pur) : `juridiction.rs`, `VatScheme`,
  `regime_admis`, rôles, `vat_chiffres.rs`, jeu, règles, `CodeLu` et rangs.
- [x] **T3 — `kesh-db`** (AC-3, AC-5, AC-7, AC-11, AC-15) : tests du dépôt d'abord ; accès aux taux, inscriptions, rôles,
  `code_lu` et table des taux, installation du jeu définitif (AC-11), absences admises.
- [x] **T4 — `kesh-api`** (AC-4, AC-7, AC-12, AC-15) : tests e2e d'abord ; `jurisdiction` en réponse, `?date=` et
  `atDate`, refus neuf, export, garde des taux ; `api-external.md` (AC-16).
- [x] **T5 — i18n** (AC-14) : quatre catalogues, anciennes clés retirées, gardes.
- [x] **T6 — Frontend** (AC-6, AC-13) : tests Vitest d'abord ; règles, libellés, dialogue, liste, rôles.
- [x] **T7 — Manuel** (AC-16) ; **T8 — E2E et captures** (AC-17) ; **T9 — réécriture des tests** (AC-18) ; issue
  `companies.country` ouverte (AC-1.6). *(Texte de l'issue rédigé — `issues-a-ouvrir.md`, entrée 26 — l'agent n'ouvrant
  pas d'issue : numéro à reporter à l'ouverture.)*
- [x] **T10 — Gates** au dernier commit de code : nextest complète, `front.sh`, E2E partiel (`vat-codes.spec.ts`,
  `vat-rate-at-date.spec.ts`, la spec de 81-5b, celle des réglages TVA).

## Dev Notes

### État actuel (lu le 2026-12-05 dans la branche de l'epic, à relire à T0)

- Migrations : `20261203000001_vat_codes.sql` (`vat_codes`, `rate_category` sans liste, `form_box` 100-999,
  `uq_vat_codes_company_code`) ; `20261203000003_vat_settings.sql:33-52` (`vat_number VARCHAR(12)`,
  `chk_vat_registrations_vat_number` en `BINARY … REGEXP '^CHE[0-9]{9}$'`) ; `20261204000001_journal_lines_vat.sql:116-136`
  (`chk_accounts_role` à douze valeurs, supprimée puis reposée) ; `20260428000001_vat_rates.sql:26`
  (`uq_vat_rates_company_rate_valid_from`) ; `20260613000001_vat_rates_crud.sql:31-45` (`category` non vide, index
  `(company_id, category, active)`). Le squash : `test-schema/0001_schema_squash.sql:153` (rôles), `:1503`, `:1531`,
  `:1556-1557`.
- `kesh-db/src/repositories/vat_rates.rs` : prédicat daté unique (`PorteeTaux`, `:47-82`), lectures `:93-340`, seed
  `:466-540` ; garde `kesh-api/tests/vat_rates_acces_garde.rs` (seul fichier qui lit `vat_rates`).
- `kesh-db/src/repositories/vat_settings.rs:22-121` (colonnes, chargeur, statut), `:151-260` (inscriptions) ;
  `kesh-core/src/accounting/vat_settings.rs:794-808` (`valider_champs_inscription`, `CheNumber`).
- `kesh-core/src/accounting/vat_codes.rs` : `form_boxes()` `:67-77`, `categorie_exigee` `:274-283`, `valider_code`
  `:298-334`, `JEU_SUISSE` `:392-505` (21 codes), `CHIFFRES_COUVERTS` `:509-511`, `TAUX_SUISSES_2018_2023`.
- `kesh-db/src/repositories/vat_codes.rs:340-510` (compte rendu, `install_swiss_set_in_tx`, `trace_swiss_set_in_tx`) ;
  `kesh-api/src/routes/vat_codes.rs:52-70` (`ListVatCodesQuery`), `:84-127` (réponse), `:346` (catégorie canonique),
  `:430-458` (liste), `:500-555` (`PUT`, gel `:523-532`), `:644` (`swiss-set`) ; `exports/global.rs:438`
  (inscriptions de l'export).
- `kesh-db/src/backup.rs:176-263` (`ABSENCES_ADMISES_EPIC_37`) ; `kesh-api/src/exports/csv_tables.rs:1013-1032`
  (`vat_codes.csv`, `form_box` tel que posé : le chiffre dérivé n'est pas une donnée).
- Rôles : `kesh-core/src/chart_of_accounts/mod.rs:51-150`, `kesh-db/src/entities/account.rs:95-215`,
  `kesh-db/src/repositories/accounts.rs:895` et `:6838` (test du `CHECK`), `kesh-report/src/balance_sheet.rs:491-517`
  (test non exhaustif : non touché).
- Frontend : `vat-codes.rules.ts:29-46`, `vat-codes-labels.ts:39-55`, `:85` (`codeLabel`), `VatCodeDialog.svelte:338-440`,
  `features/accounts/accounts.types.ts:10-34` (sur l'epic ; 81-5b y ajoute les rôles différés),
  `routes/(app)/accounts/+page.svelte:68-79`.

### Sites de 81-4b que 81-1c retouche (branche `story/tva1-4b-ligne-codee-controles`, commit `8f1db4da1`)

| Fichier | Site | Ce que 81-1c y change |
|---|---|---|
| `kesh-core/src/accounting/vat_lines.rs` | `CodeLu` `:118` | champ `jurisdiction` |
| idem | `exige_l_assujettissement` `:136` | faux pour un code non `CH` |
| idem | `CodeRefusTva` `:252`, `as_str` `:284` | variante `TaxLineJurisdictionMismatch` entre les rangs 6 et 7 |
| idem | `est_compte_de_tva` `:382` | rôles `Foreign*` |
| idem | `refus_de_ligne` `:395-447` (rangs 5 `:430`, 6 `:439`, 7 `:442`) | rang 5 pour `CH` seul ; rang 6 par juridiction ; rang 6 bis |
| idem | `avertissements_du_groupe` `:495` ; signature de `controler_lignes` `:562` | part déductible sur `ForeignVatRecoverable` ; taux clés par `(Juridiction, String)` |
| `kesh-core/src/accounting/vat_lines_tests.rs` | `fn code` `:54`, `fn taux_normal` `:141` | juridiction ; clé de taux |
| `kesh-db/src/repositories/vat_lines.rs` | `code_lu` `:43-54`, table des taux `:89-98` | juridiction du code ; `find_for_category_at_date(…, jurisdiction, …)` |
| `kesh-db/src/repositories/vat_rates.rs` | `find_for_category_at_date` (générique, ajouté par 81-4b) | paramètre `jurisdiction` |
| `kesh-api/src/errors.rs` | traduction des refus `:2039` | `VAT_TAX_LINE_JURISDICTION_MISMATCH` |
| `kesh-api/tests/journal_entries_vat_e2e.rs` | helper `code(…)` `:194-210` | juridiction en paramètre ; tests de l'AC-7 |
| `kesh-i18n/locales/*/messages.ftl` | `error-vat-line-…` (`fr-CH:4967`) | un message neuf |
| `docs/api-external.md` | table des refus de fond | une ligne |

`proposer_code`, `scinder_tva`, `tva_attendue`, `controle_tva_requis` et la route de proposition ne changent pas
(au-delà de `exige_l_assujettissement`). Le choix C-0-6 (fonctions réemployables) est respecté : les signatures
publiques gagnent un champ ou un paramètre, aucune ne disparaît.

### Sites de 81-5b que 81-1c retouche (branche `story/tva1-5b-ligne-codee-comptes-rapports`, commit `f7e566cf8`)

`features/accounts/accounts.types.ts` (type et `ACCOUNT_ROLES`, qui y gagnent les rôles différés), `ROLE_FALLBACK` de
`routes/(app)/accounts/+page.svelte`, `features/journal-entries/vat-lines.ts:13-25` (`VAT_ACCOUNT_ROLES`,
`isVatAccountRole`) et leurs tests, clés `account-role-…` des catalogues, `plan-comptable.tex`. `AccountVatDefaultField`
n'est pas touché ici (81-1d le change).

### Pièges

- **P8** : ne pas toucher `20261203000001`, `20261203000003`, `20261204000001` (ni leur `COMMENT`). Avant la fusion dans
  l'epic, `20261205000001` peut encore changer, **sa ligne de `migrations.sha384` changeant avec elle** ; après, non.
- **MariaDB** : un `CHECK` ne se modifie pas en place, et dans un même `ALTER` la repose ne repose rien (Story 38-11b) :
  une instruction par suppression, une par ajout. `ADD COLUMN … NOT NULL DEFAULT 'CH'` remplit les lignes existantes sans
  `UPDATE` (rien à trier en P7).
- **Le rang 5 en TDFN** : sans le filtre `CH`, le premier code étranger serait refusé en TDFN sans que rien ne rougisse
  (note § 5.3) — le test de l'AC-7 le tient.
- **`status_at` sans filtre** : une inscription étrangère rendrait la société assujettie en Suisse ; le test de l'AC-5 le
  tient.
- Le chiffre dérivé ne se **stocke** jamais : `form_box` reste vide pour `TVA*` et `APSETR*`, exports compris.
- **L'ancien jeu de 81-1a ne se renomme pas (C-0-11)** : une clé `vat-code-std-…` retirée laisse s'afficher la clé brute
  d'un ancien code resté en base ; sans effet hors des bases de développement et de démonstration (rien n'est publié),
  qui **se recréent**. Note à reprendre aux notes de version, jamais au manuel utilisateur.
- **Lignes déplacées par 81-4b** (lu le 2026-12-05) : sur sa branche, l'appel de `canonical_category_in_tx` de
  `routes/vat_codes.rs` est en `:353` (et non `:346`) ; T0 relit toutes les lignes citées après les fusions.

### Notes de version

- **Modifié** — Codes TVA du jeu suisse : des noms lisibles (`TVA`, `IPI`, `EXPORT`…) au lieu des numéros du formulaire,
  avec un nom clair et une description dans votre langue ; le chiffre du formulaire des ventes imposables et de l'impôt
  sur les acquisitions se déduit du taux à la date (302 avant 2024, 303 depuis). *Installer le jeu suisse* installe le jeu
  définitif et ignore un code déjà présent. **Base de développement ou de démonstration portant l'ancien jeu** (codes
  `VN`, `220`, `400N`, `383`…, jamais livrés dans une version publiée) : recréez la base ; l'ancien jeu n'est pas renommé.
- **Ajouté** — Deux rôles de compte, *TVA étrangère due* et *TVA étrangère récupérable*, qui préparent la TVA due à
  l'étranger.
- **API** — `jurisdiction` sur les codes, les taux et l'export ; `GET /vat-codes?date=` : `atDate` (taux et chiffre à la
  date) ; refus `FormBoxDerived` d'un chiffre posé sur un code d'acquisition ; `415` exige une catégorie ; un `PUT` de désactivation seule reste possible sur un code hors des règles (sa réactivation, non) ; refus `VAT_TAX_LINE_JURISDICTION_MISMATCH` ; rôles
  `ForeignVatPayable`, `ForeignVatRecoverable`.
- **Mise à jour** — Une migration, non breaking (colonnes avec défaut) ; comme toute migration, le retour à la version
  précédente passe par la sauvegarde d'avant la mise à jour.

### Références

- Liste arrêtée des codes suisses (2026-12-05) ; note sur la TVA étrangère § 5.1, § 5.2 (lignes TVA-1.1 à TVA-1.4),
  § 5.3 ; addendum du 2026-12-05 de la conception de la TVA opposable ; décision 81-1c § 1 à 3 ; note de droit § 9.2.
- Fiches 81-1a (AC-4, AC-6, AC-8), 81-1b (AC-1, AC-2, G31, G32), 81-2a (AC-1), 81-3 (statut), 81-4a, 81-4b (AC-2, AC-4,
  AC-5), 81-5b (AC-1).

## Questions produit

- **Q-1c-1** — Chiffres 3xx et 38x par version du formulaire (302/312/342 et 382 en 2018-2023, 303/313/343 et 383 depuis
  2024 ; les acquisitions aux deux taux agrégées en une ligne). *Proposition* : la table de l'AC-9, constantes nommées « à
  confirmer ».
- **Q-1c-2** — Le chiffre 235 existe-t-il en TDFN depuis 2025 ? *Proposition* : `DIMCP*` en méthode effective seule.
- **Q-1c-3** — Version des chiffres par date d'opération ou par période déclarée ? *Proposition* : date d'opération.
- **Q-1c-4** — *(Passée à 81-1d, Q-1d-1.)*
- **Q-1c-5** — Un code étranger se juge-t-il par l'assujettissement suisse (rang 3) ? *Proposition* : non ; son
  inscription étrangère le jugera quand les codes étrangers existeront.
- **Q-1c-6** — `COR` et `CORRED` valides pour les trois méthodes (comme l'ancien `415`) ? *Proposition* : oui, données
  modifiables.
- **Q-1c-7** — *(Retirée par C-0-11 : plus de renommage de l'ancien jeu.)*
- **Q-1c-8** — Le chiffre 415 se calcule-t-il base × taux (`COR`, `CORRED` par le taux, les avertissements de 81-4b
  s'appliquent : AC-7.9) ou est-il un montant d'impôt saisi tel quel (avertissements coupés pour le genre `correction`) ?
  *Proposition* : base × taux, comme la liste arrêtée le dit en distinguant les deux codes par le taux.

## Dev Agent Record

### Agent Model Used

Agent de développement (mode non interactif), skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva11c/` : `n1.log` (nextest complète intermédiaire, 5 rouges du
code neuf corrigés), `t1.log` (ciblée après correction), `final.log` (nextest complète finale), `final/` (front),
`e2e-final/` (1 rouge, voir écarts), `e2e-final3/` (E2E partiel final). Captures :
`kesh-gate-logs/epic-tva/tva1/81-1c/captures/` (`01-liste-des-codes`, `02-dialogue-acquisition`,
`03-compte-rendu-installation`, `04-compte-role-tva-etrangere`, thème clair ; la spec de 81-5b y a réécrit ses deux
premières captures).

### Completion Notes List

**T0 (relecture après la fusion de 81-4b et 81-5b, `git merge epic/tva-1-codes`, sans conflit).** Lignes relues :
`kesh-core/src/accounting/vat_lines.rs` — `CodeLu` `:118` et `exige_l_assujettissement` `:136` inchangés,
`CodeRefusTva` `:254` (fiche `:252`), `est_compte_de_tva` `:384` (`:382`), `refus_de_ligne` `:412-465` (rang 5
`:446`, rang 6 `:450`, rang 7 `:458`), `avertissements_du_groupe` `:468` (côté par côté, C-4b-rp1-1, `:551-574`),
part déductible `:512` (`:495`), `controler_lignes` `:591` (`:562`) ; `proposer_code` (rangs 1 à 4, C-4b-v1-3)
emploie `exige_l_assujettissement`, donc un code étranger y suit le rang 3 muet, sans autre changement ;
`kesh-db/src/repositories/vat_lines.rs` `code_lu` `:43-54`, table des taux `:88-98` ; `kesh-api/src/errors.rs`
`C::TaxLineNotOnVatAccount` `:2039` ; `fr-CH/messages.ftl` `error-vat-line-tax-line-not-on-vat-account` `:4963` ;
`routes/vat_codes.rs` `analyser` `:215` (la fiche citait `:208`, la structure `Analyse`), `PUT` `:573`, lecture et
version `:584-589`, catégorie canonique `:353` ; 81-5b : `accounts.types.ts` `ACCOUNT_ROLES` `:29-42`,
`ROLE_FALLBACK` `:80-93`, `vat-lines.ts` `:13-18`. `SHOW INDEX FROM vat_rates` (base migrée sur le serveur de la
place 2) : la clé étrangère reste servie par `idx_vat_rates_company_active` et par la clé neuve, qui commence par
`company_id`. G31 lisait les couples admis comme `form_boxes()` plus « vente, aucun chiffre » : elle lit désormais
`chiffre_facultatif`. P6 : `grep -rln "migrations.len()\|apply_migrations_up_to" crates/` rend **onze** fichiers ;
tous résolvent par version (`migrations_before`) sauf `migrations_upgrade_path.rs`, garde `total == 104` et fenêtre
`total - 70` (frontière 34) mis à jour. Inventaire AC-18 (`grep -rnE "\b(VN|VR|…|383)\b"`) : réécrits.

**Réalisé** : AC-1 à AC-18 (voir File List). Migration `20261205000001_vat_jurisdiction` (quinze `ALTER TABLE`),
P1–P8 : audit 104 (en-tête, Total, partition 14 / 90 / 0 recomptés), `migrations.sha384`, squash minimal (C-1c-dev-1),
P7 (le test de triage passe sans entrée : premier mot-clé `ALTER`). AC-1.6 et AC-13 : textes d'issues rédigés
(`issues-a-ouvrir.md`, entrées 26 et 27), numéros à reporter.

**Tests d'abord** : les tests de chaque AC ont été écrits avec ou juste avant le code, dans les mêmes fichiers ; leur
état rouge n'a pas été relevé à part pour chacun (le code et ses tests ont été compilés ensemble). Rouges constatés :
la nextest intermédiaire (`n1.log`, 7722/7727) a fait rougir cinq tests neufs ou touchés — trois par conflit avec les
taux 2024 du semis (fixtures corrigées), un par une clé de réponse oubliée (`active`), et la garde
`dates_recues_garde::l_inventaire_n_est_pas_vide` (champ daté neuf `ListVatCodesQuery::date`, compte 79 → 80) ;
Vitest : `i18n-keys` (4414 → 4416 sites, 32 → 33 non résolus) et `i18n-libelle-en-dur` (204 → 205 candidates).

**Gates réellement exécutés** (au dernier commit de code `0a9be409f` pour la nextest et le front ; le commit
`738d0df0b` ne touche qu'une spec E2E) :
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` : verts ;
- nextest complète (`place.sh 2 nextest.sh 1c final`) : **7727 exécutés, 7727 passés**, 20 ignorés ;
- front (`front.sh 1c final`) : `check` 0 erreur (30 avertissements préexistants), `lint-i18n-ownership` vert,
  Vitest **7169 passés (410 fichiers)**, `build` vert ;
- E2E partiel (`place.sh 2 e2e.sh 1c e2e-final3 3467`, au commit `738d0df0b`) : `vat-codes.spec.ts`,
  `vat-rate-at-date.spec.ts`, `account-vat-default-reports.spec.ts`, `vat-settings.spec.ts`, `vat-rates.spec.ts`,
  `accounts.spec.ts` — **25 passés** ;
- manuel FR : `make user` local, PDF contrôlé (`pdftotext … | tr '\n' ' '` : « vingt-sept codes du jeu », « déduit
  du taux à la date », « TVA étrangère due », `APSETRRED`, plus aucun `VN` ni `400N`), PDF non commité.

**Écarts à la fiche** :
- E2E de 81-5b (`account-vat-default-reports.spec.ts`) : rouge au premier passage (`e2e-final`) —
  `VAT_CODE_NOT_REGISTERED` / `year_not_set` : la spec inscrit la société sans régler l'année, ce que les contrôles de
  fond de 81-4b refusent pour un code imposable ; interaction des deux stories fusionnées (le premier code de vente,
  `205` avant, `DIMCP` aujourd'hui, porte une catégorie). Corrigé dans la spec (l'année du jour de l'écriture se
  règle), commit `738d0df0b`.
- `scripts/regen-test-schema.sh` non lancé (client TLS de la station) : squash édité à la main, blocs comparés à la
  sortie de `mariadb-dump` du serveur (C-1c-dev-1).
- Le compte au rôle étranger se crée dans `vat-codes.spec.ts` (C-1c-dev-9).
- Les issues de l'AC-1.6 et de l'AC-13 ne sont pas ouvertes (l'agent n'appelle pas GitHub) : textes prêts.

**Choix** : C-1c-dev-1 à C-1c-dev-9 au registre. **Questions produit** : aucune neuve ; Q-1c-1, Q-1c-2, Q-1c-3,
Q-1c-5, Q-1c-6, Q-1c-8 ouvertes, propositions suivies.

### File List

Ajoutés : `crates/kesh-core/src/accounting/juridiction.rs`, `crates/kesh-core/src/accounting/vat_chiffres.rs`,
`crates/kesh-db/migrations/20261205000001_vat_jurisdiction.sql`, `crates/kesh-db/tests/vat_jurisdiction_schema.rs`.

Modifiés : `crates/kesh-core/src/accounting/{mod.rs, vat_codes.rs, vat_lines.rs, vat_lines_tests.rs,
vat_settings.rs, vat_settings_tests.rs}`, `crates/kesh-core/src/chart_of_accounts/mod.rs` ;
`crates/kesh-db/{migrations.sha384, test-schema/0001_schema_squash.sql}`, `crates/kesh-db/src/backup.rs`,
`crates/kesh-db/src/entities/{account.rs, vat_code.rs, vat_rate.rs, vat_settings.rs}`,
`crates/kesh-db/src/repositories/{accounts.rs, credit_notes.rs, invoices.rs, vat_codes.rs, vat_lines.rs,
vat_rates.rs, vat_settings.rs}`, `crates/kesh-db/tests/{common/mod.rs, journal_lines_vat_repository.rs,
migrations_upgrade_path.rs, vat_codes_repository.rs, vat_codes_schema.rs, vat_rates_at_date.rs,
vat_rates_repository.rs, vat_settings_repository.rs}` ; `crates/kesh-api/src/errors.rs`,
`crates/kesh-api/src/exports/{csv_tables.rs, global.rs}`, `crates/kesh-api/src/routes/{invoices.rs, products.rs,
vat.rs, vat_codes.rs, vat_settings.rs}`, `crates/kesh-api/tests/{admin_full_import_e2e.rs, dates_recues_garde.rs,
exports_global_e2e.rs, journal_entries_vat_e2e.rs, journal_lines_vat_e2e.rs, onboarding_audit_e2e.rs,
onboarding_path_b_e2e.rs, textes_coherents.rs, vat_codes_e2e.rs, vat_codes_libelles.rs, vat_rates_acces_garde.rs,
vat_rates_e2e.rs}` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
`frontend/src/lib/features/accounts/{accounts.types.ts, accounts.test.ts}`,
`frontend/src/lib/features/journal-entries/{vat-lines.ts, vat-lines.test.ts}`,
`frontend/src/lib/features/vat-codes/{VatCodeDialog.svelte, VatCodeDialog.test.ts, vat-codes-labels.ts,
vat-codes-labels.test.ts, vat-codes.api.ts, vat-codes.api.test.ts, vat-codes.rules.ts, vat-codes.rules.test.ts,
vat-codes.types.ts, vat-codes.validate.test.ts}`, `frontend/src/lib/shared/{i18n-keys.test.ts,
i18n-libelle-en-dur.test.ts}`, `frontend/src/routes/(app)/accounts/+page.svelte`,
`frontend/src/routes/(app)/settings/vat-codes/{+page.svelte, vat-codes-page.test.ts}`,
`frontend/tests/e2e/{vat-codes.spec.ts, account-vat-default-reports.spec.ts}` ; `docs/api-external.md`,
`docs/migrations-idempotence-audit.md`, `docs/manual/fr/chapitres/utilisateur/{rapports-comptables.tex,
plan-comptable.tex}` ; `_bmad-output/implementation-artifacts/{81-1c-codes-lisibles.md, epic-81-choix-autonomes.md,
sprint-status.yaml}`.

## Change Log

- 2026-12-05 — Fiche écrite (brouillon, **suspendue — conception à arrêter**) : 12 AC, choix C-1c-1 à C-1c-7, questions
  Q-1c-1 à Q-1c-4 ; aucune migration ; signal de splitting levé (cinq modules, découpe 81-1c / 81-1d proposée, non
  appliquée). Validation non lancée.
- 2026-12-05 — **Reprise (2026-12-05) : conception arrêtée.** Fiche réécrite sur la liste arrêtée des vingt-sept codes, la
  note sur la TVA étrangère (§ 5.2, TVA-1.1 à TVA-1.4) et l'addendum de la conception ; découpée (C-0-10) : le sélecteur
  (ancien AC-7, AC-8, AC-11 en partie) passe à la fiche neuve `81-1d-selecteur-de-code.md`. Changements : **une migration
  DDL** (`20261205000001_vat_jurisdiction.sql`, C-1c-8, remplace C-1c-3) ; juridiction des codes, taux, inscriptions,
  régime, rôles étrangers, accès aux taux par juridiction ; contrôle des lignes de TVA par juridiction et filtre `CH` en
  TDFN, **repris de 81-4b** (sites listés) ; jeu de vingt-sept codes (`TRANSF`, `APSETRRED`, `CORRED`, `REDDED`, `SUBV`,
  `DONS`), `415` à catégorie exigée ; renommage avec la raison `in_use`. 18 AC ; choix C-1c-8 à C-1c-21 (C-1c-2, C-1c-4,
  C-1c-5, C-1c-6 gardés, C-1c-1, C-1c-3, C-1c-7 remplacés) ; questions Q-1c-5 à Q-1c-7. Cinq modules. Validation à lancer.
- 2026-12-05 — **Validation P1** (revue adversariale complète, contexte frais) : **0 CRITICAL, 1 HIGH, 5 MEDIUM, 12 LOW**.
  HIGH — un ancien `383` ou `415` laissé en place (`in_use`), et tout code antérieur hors des règles neuves, ne pouvait
  plus être ni modifié ni désactivé (`PUT` revalide le code entier, gel des champs) : règle d'antériorité à l'AC-10,
  dialogue (AC-13), tests (C-1c-22). MEDIUM — export global privé des inscriptions étrangères par le filtre du réglage
  (AC-5, lecture non filtrée, C-1c-23) ; `PUT`/`DELETE` d'un taux étranger non spécifiés (`404`, AC-3, C-1c-23) ;
  inventaire P6 incomplet (7 sites déclarés, treize fichiers réels) et bases antérieures peuplées par le dépôt courant
  (colonne `jurisdiction` à poser, AC-1.7) ; test `'CHE'` attendu en 4025 alors que `CHAR(2)` rend 1406 (AC-1) ;
  `chiffre_du_code` contradictoire pour une acquisition de catégorie propre (AC-9). LOW remédiés : description de
  `CORRED` et des « Idem », groupes de la liste ; test du bilan tranché (non exhaustif, `kesh-report` non touché) ;
  commentaire « 12 rôles » de `accounts.rs:6838` ; `accepts_account_type` ; second site non résolu `codeDescription` ;
  doc de la route `swiss-set` ; AC-16 précisée (inscriptions : export seulement) ; « (ou différé) » de l'addendum situé
  (TVA-7) ; clés brutes des anciens codes laissés en place ; lignes citées (`:346` déplacée par 81-4b, gel en `:523-532`).
  LOW non remédiés (rapport) : le fichier d'epic ne nomme ni 81-1c ni sa migration (hors du périmètre d'écriture) ; taille
  de la story (dix-huit AC, à la borne de cinq modules), recommandation de découpe laissée à l'orchestrateur. Choix
  C-1c-22, C-1c-23 au registre. Rapport hors dépôt.
- 2026-12-05 — **Validation P2** (revue adversariale complète, contexte frais, relecture de ce que la P1 a changé puis de
  toute la fiche contre le code, la liste arrêtée et la note de droit) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 12 LOW** avant
  remédiation. MEDIUM — l'E2E de l'AC-17 attendait `TVA` en tête des ventes alors que le serveur trie genre puis code
  octet par octet (`DIMCP` d'abord) ; `REMPLACEMENTS_JEU_1A` ne portait que des noms, alors que « porte encore sa
  définition d'origine » exige les vingt et un anciens `CodeDuJeu` (AC-11, C-1c-25) ; `COR`/`CORRED`, à catégorie,
  entrent dans les avertissements base × taux de 81-4b sans que la fiche le dise (AC-7.9, C-1c-26, Q-1c-8) ; la règle
  d'antériorité de la P1 (C-1c-22) n'était pas réalisable telle que dessinée, `analyser` validant avant de lire
  l'antérieur (AC-10, C-1c-24) — **ce MEDIUM vient d'une remédiation de la P1**, les trois autres de la réécriture
  d'origine. LOW remédiés : rang 8 et `DIMCP*` (AC-7.10) ; ligne de `migrations.sha384` requise et mise à jour avec la
  migration, `scripts/regen-test-schema.sh` nommé (AC-1.7, Pièges) ; lecture non filtrée de l'export nommée et gardes du
  dépôt sur l'`UPDATE`/`DELETE` d'une inscription (AC-5) ; équivalence et défaut de compte entre juridictions, angle mort
  tracé (AC-13) ; décompte du seed filtré `CH` (AC-3) ; ordre des raisons d'ignorance et état `active` d'un code renommé
  (AC-11) ; `FormBoxDerived` sans clé de catalogue (AC-10, AC-14) ; paragraphe *Les codes employés* du manuel (AC-16) ;
  garde de colonnes de `csv_tables.rs` (AC-15). LOW non remédiés (rapport) : le fichier d'epic ne nomme toujours pas 81-1c
  ni sa migration (hors du périmètre d'écriture) ; l'AC-11 (renommage) ne sert que des bases de développement non
  publiées, coupe naturelle si la taille de la story pèse. Choix C-1c-24 à C-1c-26 et question Q-1c-8 au registre.
  Rapport hors dépôt.
- 2026-12-05 — **Validation P3** (revue adversariale complète, contexte frais, relecture contre le code de l'epic et des
  branches de 81-4b `fd64c553a` et 81-5b `f7022ad7e`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW** avant remédiation.
  MEDIUM — la règle d'antériorité, telle qu'écrite (« rend `valider_code` sauf pour les deux refus gelés »), sautait les
  contrôles qui suivent le premier refus, `valider_code` s'arrêtant au premier `Err` : fonction interne à gel, tests
  (AC-10, C-1c-27) ; le dialogue de l'écran contredisait l'AC-13 sur trois sites non nommés (`validateVatCodeForm`,
  `showCategory`, la catégorie vidée par `save`) : un ancien `383` non employé n'aurait pu être renommé (AC-13,
  C-1c-27) ; inventaire P6 annoncé à treize fichiers pour onze réels (AC-1.7). **Les trois MEDIUM viennent des
  remédiations** — les deux premiers de la règle d'antériorité de la P1 (C-1c-22), déjà reprise en P2 (C-1c-24), le
  troisième du décompte de la P1 : recyclage confirmé sur l'axe de l'antériorité, découpe proposée au rapport. LOW
  remédiés : second élargissement de `chk_accounts_role` écrit comme écart à TVA-1.4 (AC-1.4) ; `404` d'un taux étranger
  localisé, dépôt gardé (AC-3) ; asymétrie codes / taux et inscriptions dite voulue (AC-4) ; `accepts_account_type` sans
  changement de code (AC-6) ; ligne de `ROLE_FALLBACK` sur la branche de 81-5b (AC-6). LOW non remédiés (rapport) : le
  test du bilan « et rien d'autre » ne couvrira pas les rôles étrangers (`kesh-report` non touché, décision de la P1).
  Le LOW des P1 et P2 sur le fichier d'epic est levé : la branche de l'epic (`4102279e1`) nomme 81-1c et sa migration.
  Choix C-1c-27 au registre. Rapport hors dépôt.
- 2026-12-05 — **Validation P4** (revue adversariale complète, contexte frais, plus la décision C-0-11 de
  l'orchestrateur) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation. MEDIUM — la règle d'antériorité et le
  renommage de l'ancien jeu (C-1c-18, C-1c-22, C-1c-24, C-1c-25, C-1c-27), recyclés sur trois passes (P1 HIGH, P2 MEDIUM,
  P3 3 MEDIUM) pour des bases non publiées : **retirés** (C-0-11) ; plus de `REMPLACEMENTS_JEU_1A`, de `codesRenamed`,
  de `renamesSkipped`, de raisons `modified`/`target_exists`/`in_use`, de `valider_code_modifie`, de gel miroir du
  dialogue ; l'AC-11 devient « installation du jeu définitif, un code présent est ignoré » ; l'AC-10 garde **une seule
  exception testée** — le `PUT` qui ne change que `active` — vérifiée au code comme **non déjà possible** (`analyser`
  revalide le corps entier) et réalisée par `ne_change_que_l_etat` après lecture du code ; Q-1c-7 retirée ; l'ancien jeu
  se recrée (Dev Notes, notes de version, sans manuel utilisateur). LOW remédiés : l'AC-11 parlait d'une raison `exists`
  pour les codes alors que `codes_skipped` n'en porte pas (celle des taux, inchangée) ; la colonne « Remplace » du jeu
  devient « Ancien nom, informatif » ; `premier-demarrage.tex:472` reste exact (plus de modification du manuel). LOW non
  remédié (rapport) : l'écran n'offre pas l'exception du `PUT` (le dialogue valide côté client). Découpe juridiction /
  jeu : avis au rapport, non appliqué. Choix C-0-11 au registre. Rapport hors dépôt.
- 2026-12-05 — **Validation P5** (revue adversariale complète, contexte frais ; relecture de ce que la P4 a changé contre
  le code de l'epic — `routes/vat_codes.rs:208`, `:497-555`, `controler_en_base` `:339` — puis cohérence interne, contre
  la liste arrêtée et l'addendum, et sur les branches de 81-4b `fd64c553a` et 81-5b `884e0ecb8`) : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 6 LOW** avant remédiation. MEDIUM — l'exception de l'AC-10 (« ne change que `active` ») admettait aussi la
  **réactivation** d'un code hors des règles (et un `PUT` sans changement), contre l'objet de C-0-11 (désactiver) :
  restreinte au `PUT` de désactivation (`ne_fait_que_desactiver`, `active` à `false`), réactivation refusée et testée
  (AC-10, AC-16, notes de version, C-1c-28). Ce MEDIUM vient de la remédiation de la P4. LOW remédiés : équivalences
  comparées comme ensembles (AC-10) ; registre — C-0-11 citait C-1c-24 parmi les retraits alors qu'il est maintenu
  (annoté), C-1c-5 sans mention du retrait du renommage (annoté), annotation de C-1c-27 placée sous le titre des
  questions produit (replacée) ; « C-1c-5, première moitié » désignait la mauvaise moitié (AC-11) ; `COLONNES_TVA` en
  `common/mod.rs:154`, non `:147` (AC-1.7) ; doc-comments de `repositories/vat_codes.rs` (`:14`, `:430` anciens codes,
  `:436` clé des taux sans juridiction) ajoutés à l'AC-18. Aucune mention résiduelle du renommage ni de la règle
  d'antériorité hors des entrées historiques du Change Log et des annotations de retrait. Choix C-1c-28 au registre.
  Rapport hors dépôt.
- 2026-12-05 — **Validation P6** (passe ciblée sur la remédiation de la P5, `git diff e3e081351 c734e6ee0` ; lignes citées relues au code : `routes/vat_codes.rs:208`, `:339`, `:506`, `:511-516`, `repositories/vat_codes.rs:14`, `:430`, `:436`, `common/mod.rs:154`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** avant remédiation. LOW remédié — l'AC-10 ne disait ni où `ne_fait_que_desactiver` s'évalue par rapport à `controler_en_base` (qui canonise la catégorie), ni la comparaison du code et de la catégorie, ni le cas d'un code déjà inactif : ordre, comparaison stricte et cas dits. Aucune copie de `ne_change_que` hors des entrées historiques ; AC-10, AC-16, notes de version et registre cohérents. Rapport hors dépôt.
- 2026-12-05 — **Développement** (commits `0a9be409f` code, `3c056c98e` docs, `738d0df0b` spec E2E). Reprise de
  l'epic (81-4b et 81-5b fusionnées) sans conflit ; T0 : lignes relues (déplacements : `CodeRefusTva` `:254`,
  `est_compte_de_tva` `:384`, rangs 5 et 6 `:446`, `:450`, part déductible `:512`, `controler_lignes` `:591`,
  `analyser` `:215`, `PUT` `:573`), `SHOW INDEX FROM vat_rates` (clé étrangère servie), G31 (lecture par
  `chiffre_facultatif`), P6 (onze fichiers). Migration `20261205000001_vat_jurisdiction` (quinze `ALTER TABLE`, un
  `breaking-skip-bump`), audit 104, squash minimal, `migrations.sha384`. AC-1 à AC-18 réalisés ; écart : la spec E2E de
  81-5b règle l'année de l'écriture (interaction 81-4b × 81-5b révélée par l'E2E). Gates : nextest complète
  7727/7727, front (Vitest 7169, `check` 0 erreur, build), E2E partiel 25/25. Choix C-1c-dev-1 à C-1c-dev-9 ; issues
  de l'AC-1.6 et de l'AC-13 rédigées, non ouvertes. Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A ; lentilles Blind Hunter, Edge Case Hunter, Acceptance
  Auditor) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 10 LOW**. Chaque prémisse relue au code avant remède. **Corrigés** —
  M-1 : la note du manuel (`rapports-comptables.tex`, « À confirmer avec votre fiduciaire ») rangeait les chiffres
  déduits du taux parmi les réglages que l'administrateur modifie ; ils sont des constantes de `kesh-core`
  (`vat_chiffres.rs`), la phrase les sort de l'énumération et dit qu'ils sont tenus par Kesh, à confirmer contre le
  formulaire de l'administration fédérale (Q-1c-1). LOW du périmètre, en un lot : L-1 test d'API
  `une_inscription_etrangere_est_invisible_des_routes_suisses` (`PUT` et `DELETE` d'une inscription `DE` → 404, ligne
  intacte, liste suisse vide, inscription `CH` chevauchante → 201) ; L-2 doc de `VatYear` (« réglage du décompte
  suisse ») ; L-3 « douze » → « quatorze » à `kesh-db/src/errors.rs`, `journal_lines_vat_schema.rs` (en-tête), et
  « 12 » → « 14 » au titre de `accounts.test.ts` (grep de la valeur sur `crates`, `frontend/src`, `docs` : les autres
  occurrences sont historiques — migrations, fiche, audit — ou sans rapport) ; L-4 message du rang 6 « … de la
  juridiction de son code » (`kesh-api/src/errors.rs` et quatre catalogues) ; L-5 doc-comment de
  `est_cote_impot_prealable` ; L-6 `docs/api-external.md` (côtés de l'avertissement, rôles étrangers) ; L-7 libellé du
  chiffre 220 (`vat-codes-box-220`, quatre locales, et `VAT_CODE_FORM_BOX_LABELS`) : « art. 23 et 107, exportations
  comprises » ; L-8 commentaire de `common/mod.rs`. **Rejetés** : aucun. **Renvoyés en issue** : L-9, l'avertissement
  « TVA oubliée » d'un code étranger lit la méthode suisse de l'année (sans effet tant qu'aucun code étranger ne se
  crée ; à trancher avec l'epic qui créera le premier) — texte d'issue au rapport de remédiation ; L-10, issues des
  entrées 26 et 27 de `issues-a-ouvrir.md` : à ouvrir par le coordinateur, numéros à reporter ici. Production touchée :
  oui (message d'erreur et doc-comments, aucun comportement de calcul). Gates (kesh-db touché, donc nextest complète) : `cargo fmt --check` et `clippy --workspace --all-targets -D warnings` verts ; nextest complète 7728/7728 passés (un test neuf, `kesh-api::vat_settings_e2e`), 20 ignorés ; front : `check`, `lint-i18n-ownership` 0 erreur, Vitest 7169/7169 (410 fichiers), `build` verts ; E2E partiel `vat-codes.spec.ts` 7/7 ; manuel utilisateur FR recompilé hors dépôt (PDF non commité), phrase du M-1 contrôlée sur le texte aplati. Le test neuf de L-1 consigne un comportement déjà tenu par construction : il ne rougit pas sans correctif de production (aucun n'en demandait) ; M-1 et les autres LOW sont des textes.

### Clôture de la revue de code (2026-12-05)

P1 complète (modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM (manuel : chiffres déduits présentés comme réglables), 10 LOW ; tout le périmètre remédié en un lot (`8162480a1`), l'avertissement d'un code étranger porté en issue. P2 ciblée sur ce lot : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW de rédaction (rôle différé inatteignable dans `api-external.md`, phrase coupée d'un doc-comment, motif du commentaire de `common/mod.rs`, liste des chiffres déduits du manuel), corrigés par l'orchestrateur dans la documentation et des commentaires seulement. Boucle close. Issues 26, 27 et 28 de la liste de l'epic à ouvrir par le coordinateur. Statut `done`.
