# Story 41-3 : la table des pièces, et sa sauvegarde

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235. **Une
migration**, non breaking. Aucune route neuve. Dépend de 41-1 (`FILE_REFERENCES`). Code lu sur `f2859c9e2`. Commits
`refs #235`. La version 4 du modèle est acceptée par le mainteneur.*

## Story

En tant qu'utilisateur, je veux que les pièces de mes écritures soient dans mes sauvegardes, et qu'elles survivent à
l'écriture qu'elles justifiaient, afin de ne jamais perdre une preuve.

Cette story crée la table et la fait entrer partout où Kesh recopie ses données. Rien n'y écrit encore en production :
les routes viennent en 41-4a.

## La table

`crates/kesh-db/migrations/20261225000001_journal_entry_documents.sql`, un seul `CREATE TABLE` :

| Colonne | Type |
|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT`, clé primaire |
| `company_id` | `BIGINT NOT NULL` → `companies`, `RESTRICT` |
| `journal_entry_id` | `BIGINT NULL` → `journal_entries`, **`ON DELETE SET NULL`** |
| `storage_path` | `VARCHAR(512) NOT NULL` |
| `original_filename` | `VARCHAR(255) NOT NULL` |
| `size_bytes` | `BIGINT NOT NULL` |
| `sha256` | `CHAR(64) NOT NULL` |
| `uploaded_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` |
| `uploaded_by` | `BIGINT NOT NULL` → `users`, `RESTRICT` |
| `former_entry_number`, `former_entry_date`, `former_entry_description` | `BIGINT NULL`, `DATE NULL`, `VARCHAR(500) NULL` |

`UNIQUE (journal_entry_id, sha256)`, et quatre `CHECK` : chemin non blanc, nom non blanc, `size_bytes > 0`,
**`BINARY sha256 REGEXP '^[0-9a-f]{64}$'`**. Contraintes nommées, `utf8mb4_unicode_ci`, InnoDB, comme
`20261211000001_vat_returns.sql:175-205`.

- Aucun `CHECK` ne lie `journal_entry_id` et les colonnes `former_…` : c'est la clé étrangère qui met la première à `NULL`,
  et la compatibilité d'un `CHECK` avec cette action n'a pas été vérifiée. Le dépôt tient la règle.
- Pas de colonne du type servi : il se déduit de l'extension du chemin (41-4a). Pas de colonne d'exercice.
- L'en-tête porte le SQL de retour : `DROP TABLE journal_entry_documents;` puis
  `DELETE FROM _sqlx_migrations WHERE version = 20261225000001;`, et ce qu'on y perd : les références, non les fichiers.

## Prémisses vérifiées au code

1. **Un seul chemin de production supprime une écriture** : `delete_in_tx` (`repositories/journal_entries.rs:3266-3455`),
   appelé par la suppression d'une écriture (`:3155`), la dévalidation d'une facture client (`invoices.rs:2139`) et celle
   d'une facture fournisseur, qui supprime aussi la contre-passation d'une facture annulée
   (`supplier_invoices.rs:2333-2335`). L'écriture y est relue en entier (`before_entry`, étape 4), juste avant l'audit
   puis le `DELETE` (étape 6).
2. Aucune pièce ne peut arriver entre l'`UPDATE` et le `DELETE` : joindre verrouillera l'écriture d'abord (41-4a), et
   `delete_in_tx` la tient déjà.
3. `TABLES_TO_TRUNCATE` (`kesh-db/src/backup.rs:46` et suivantes) est l'inventaire de la sauvegarde, des enfants vers les
   parents ; `backup_inventory_matches_schema` (`:1550`) le compare au schéma. Une table neuve ferait refuser les archives
   antérieures, sauf inscription à `ABSENCES_ADMISES_EPIC_37` (`:180`, précédents `:293-312`).
4. La remise à zéro d'une démonstration vide tout ce qui n'est pas dans `RESET_PRESERVED_TABLES` (`:429`) : rien à ajouter.
5. **Trois listes de test se tiennent à la main** : `EMPTY_BEFORE_RESET` (`kesh-api/tests/onboarding_audit_e2e.rs:2127`),
   `TABLES_EN_ATTENTE` (`src/pre_upgrade_backup/tests.rs:58`), et l'inventaire des références vers `journal_entries`
   (`kesh-db/tests/journal_entries_modification.rs:50-105`).
6. L'export CSV a son registre, `TABLES_EXPORTEES` (`exports/global.rs:149`), 39 tables, que la garde de colonnes doit
   couvrir exactement (`csv_tables.rs:3654-3667`). Aucun texte n'annonce aujourd'hui un nombre de tables : **G37**
   (`tests/textes_coherents.rs:7090-7151`) n'a rien à faire corriger, et suit le registre.
7. Un commentaire dit que la sauvegarde porte 53 tables (`global.rs:220`) et un test le compte
   (`tests/admin_full_export_e2e.rs:349`).
8. `migrations_upgrade_path.rs` code en dur le total (`:200-205`, 112) et la fenêtre (`total - 78`) : les deux montent du
   même pas, la frontière reste à 34. Les autres sites de P6 trouvent leur migration par sa version.
9. `kesh-db/migrations.sha384` est le registre des empreintes : une ligne s'y **ajoute**, à la main ;
   `scripts/regen-test-schema.sh` n'y touche pas.

## Critères d'acceptation

- **AC1 — La table** ci-dessus existe. Chaque contrainte refuse sa ligne : doublon sur une même écriture, empreinte **en
  majuscules** ou de 63 caractères, taille nulle ou négative, nom ou chemin blanc. Le même fichier sur deux écritures est
  admis ; deux pièces à rattacher de même contenu aussi (`NULL` n'est pas unique).
- **AC2 — Détachement.** Quand une écriture disparaît par `delete_in_tx`, ses pièces restent, `journal_entry_id` à `NULL`,
  avec le numéro, la date et le libellé qu'elle avait **à cet instant**, non ceux du jour où la pièce a été jointe. Vrai
  par chacun des trois appelants. Une suppression refusée ne change aucune pièce.
- **AC3** — L'écriture sans pièce se supprime comme avant ; requêtes, réponses, codes, refus et audit inchangés.
- **AC4 — Sauvegarde et restauration.** Une archive porte la table et ses fichiers, pièces à rattacher comprises. Restaurée,
  les fichiers absents du disque, elle rend les mêmes lignes et les mêmes octets, pour un `.pdf` et un `.bin`. Le format reste 2.
- **AC5 — Archive antérieure.** Une archive sans la table s'importe, et laisse la table **vide**, même si la base en
  portait. Celle de la dernière version publiée que porte le dépôt, `keshbackup-0.28.0-format2.keshbackup`, aussi : son
  test annonçait un refus à la première table neuve ; l'inscription aux absences admises garde le `200`.
- **AC6 — Avant migration.** La sauvegarde que Kesh écrit seul avant de migrer réussit sur une base qui n'a pas la table.
- **AC7 — CSV.** `journal_entry_documents.csv` donne toutes les colonnes, triées par `id`, pour la seule société de
  l'appelant ; dates et textes par les mêmes fonctions que ses voisines. Il ne porte pas les fichiers.
- **AC8 — Politique des migrations** : P5 à P8, tâche T5.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche. Contrôler que `20261225000001` est postérieure à toute
  migration de `main` et de la branche de base ; sinon, prendre un horodatage plus récent, partout. Relever les nombres
  de départ (112, 98, 53, 39, 78) **à la source** : une autre branche a pu les changer.
- [x] **T1 — Tests rouges** (tableau ci-dessous).
- [x] **T2 — Migration**, puis `scripts/regen-test-schema.sh` pour le squash, et une ligne à `migrations.sha384`.
- [x] **T3 — Dépôt** `repositories/journal_entry_documents.rs` et son entité : `insert_in_tx` (`uploaded_at` passé par
  l'appelant, comme `vat_return_documents.rs:50-78`), `detach_in_tx` (`pub` :
  une course de 41-4a l'appelle), `list_all_by_company_on` pour le CSV. **Rien de
  plus** : chercher, compter, rattacher et effacer viennent en 41-4a, avec leur usage. `delete_in_tx` appelle
  `detach_in_tx` avec `before_entry`, entre l'audit et le `DELETE`, et son doc-comment le dit.
- [x] **T4 — Sauvegarde et CSV** : `TABLES_TO_TRUNCATE`, avant `journal_entries` ; `ABSENCES_ADMISES_EPIC_37` ; une entrée
  de `FILE_REFERENCES` ; `TABLES_EXPORTEES`, lecture, sérialiseur, garde de colonnes ; les trois listes de la prémisse 5 ;
  la troisième demande une raison : « pièce jointe : ne possède pas l'écriture, n'empêche ni sa modification ni sa
  suppression ; détachée par `ON DELETE SET NULL`, son contexte recopié ». Son commentaire ne connaît que deux catégories,
  il en reçoit une troisième. **Ne pas** en faire un motif de `reversal_blockers`.
  Puis `CLES_NON_CONTROLEES` pour `uploaded_by` (`exports_global_e2e.rs:3666`) et la ligne à zéro de `:1130` ; les nombres de la
  prémisse 7 ; le commentaire « Avenir » de la fixture 0.28.0 (`admin_full_import_e2e.rs:4179-4183`).
- [x] **T5 — Politique des migrations.** **P5** : une ligne **dans** le tableau de `docs/migrations-idempotence-audit.md`,
  `tracked-by-sqlx`, puis recompter l'en-tête, le total et les compteurs :
  `ls crates/kesh-db/migrations/*.sql | wc -l` et `` grep -c '^| `20' docs/migrations-idempotence-audit.md `` ; la somme
  des compteurs est le total. **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`, relire chaque site ;
  monter ensemble le total et la fenêtre, commentaires et messages compris. **P7** : la migration n'écrit aucune donnée,
  `every_data_backfill_migration_is_triaged` reste vert sans ligne neuve. **P8** : ne plus toucher au fichier une fois
  appliqué hors du poste de développement. La table entre aussi dans `migrations_fresh_install.rs:30-69`.
- [x] **T6 — Documentation** : `docs/api-external.md`, un paragraphe après ceux qui finissent par la v0.29.0 (`:2838-2861` et la suite) ; manuel
  utilisateur, `exports-de-souverainete.tex:37`, un nom de fichier de plus aux écritures, et `:71`, la colonne
  `storage_path` de ce fichier ; manuel d'administration,
  `mise-a-jour-de-kesh.tex`, un paragraphe sur la migration, sur le modèle de `:113`, à la section de la release. PDF à la
  release.
- [x] **T7 — Gates**.

## Tests et mutations

| Test | Où | Mutation qui doit le faire rougir |
|---|---|---|
| Chaque contrainte refuse sa ligne ; doublons admis | **neuf**, `kesh-db/tests/journal_entry_documents_schema.rs`, sur le modèle de `vat_returns_schema.rs:449-515` | **M1** retirer `BINARY` ; **M2** `UNIQUE (company_id, sha256)` |
| Détachement par la suppression d'une écriture dont le libellé et la date ont changé depuis que la pièce est jointe | **neuf**, `kesh-db/tests/journal_entry_documents_detach.rs` | **M3** retirer l'appel à `detach_in_tx` |
| Une écriture effacée hors du dépôt laisse sa pièce, sans écriture (ajouté au développement) | `journal_entry_documents_schema.rs` | **M4** `ON DELETE CASCADE` |
| Le même, par la dévalidation d'une facture client, et d'une facture fournisseur **annulée**, une pièce sur l'achat et une sur sa contre-passation : chacune garde le contexte de la sienne | même fichier | **M5** détacher dans `delete_by_id` au lieu de `delete_in_tx` |
| Une seconde écriture garde sa pièce et reste sans contexte ; une suppression refusée (exercice clos) ne change rien | même fichier | **M6** `detach_in_tx` filtre sur la société seule, non sur l'écriture |
| Aller-retour : une pièce attachée en `.pdf`, une à rattacher en `.bin` ; **les deux fichiers retirés du disque avant l'import** ; lignes et octets identiques, aucun fichier manquant | **neuf**, `admin_full_import_e2e.rs`, sur le modèle de `:6913` | **M7** retirer l'entrée de `FILE_REFERENCES` |
| Archive sans la table : `200`, table vide, alors que la base en portait | **neuf**, même fichier, sur le modèle de `:7032` | **M8** retirer l'inscription à `ABSENCES_ADMISES_EPIC_37` |
| Archive 0.28.0 : `200`, et la table vide | `admin_full_import_e2e.rs:4193` (existant), une assertion de plus | M8 aussi |
| Sauvegarde d'avant migration | `pre_upgrade_backup/tests.rs`, `t1_sauvegarde_ecrite_puis_migration` (existant) | — |
| CSV : en-tête, une pièce attachée et une à rattacher, un nom de fichier qui commence par `=` neutralisé, une seule société | `exports_global_e2e.rs`, à côté de `:1331` | **M9** retirer le filtre de société |
| Colonnes couvertes, registre complet, CSV et sauvegarde comparés au schéma | gardes existantes (prémisses 3 et 6) | — |

- **M1, M2 et M4 se jouent dans `test-schema/0001_schema_squash.sql`**, que montent les tests, non dans la migration, dont
  seules les gardes de schéma verraient le changement. C'est le test nommé qui doit rougir.
- Aucune mutation ne vise « une suppression refusée ne change rien » : la transaction annulée l'assure. L'archive 0.28.0
  s'importe sur une base sans pièce : seul son `200` prouve quelque chose, « table vide » est tenu par la ligne au-dessus.

Contenus fictifs seulement.

## Gates ciblés

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings`.
- **La story touche les migrations et un dépôt : pas de gate ciblé** (règle du projet). Gate complet à chaque passe de
  revue qui touche ces fichiers, sur une base remise à zéro ; E2E complet à la clôture.
- **Démarrage réel** sur une base **persistante** et peuplée de la version précédente : la suite de tests crée des bases
  neuves et ne le verrait pas.

## Captures

Aucune : aucun écran ne change.

## Limites

- Entre cette story et 41-4a, la table reste vide en production. Les deux sortent dans la même release.
- La migration empêche la version précédente de démarrer, comme toute migration : le retour passe par la sauvegarde
  d'avant la mise à jour. `kesh_version_min_required` ne bouge pas.
- `delete_all_by_company`, réservée aux tests, ne recopie pas le contexte : la pièce reste, sans numéro ni date.
- Le poids des pièces dans chaque sauvegarde se mesure en 41-6.
- La liste des tables comparées par `scripts/recette-montee.sh:429` (copie à `docs/testing.md:801`) ne reçoit pas encore
  la table : vide, elle arrêterait la recette de la release suivante. Elle y entre en 41-6, avec une pièce jointe par la
  route.
- Le texte de l'écran d'export (`export-global-content-includes`) énumère après « notamment » : il reste vrai sans changer.

## Fichiers

`kesh-db` : la migration, `migrations.sha384`, `test-schema/`, `src/backup.rs`, `src/entities/`,
`src/repositories/journal_entry_documents.rs` (neuf), `mod.rs`, `journal_entries.rs` (un appel), tests cités. `kesh-api` :
`src/exports/{global,csv_tables}.rs`, `src/pre_upgrade_backup/tests.rs`, tests cités.
`docs/migrations-idempotence-audit.md`, `docs/api-external.md`, deux chapitres du manuel.

*Croisement* : la 114-1 de la 0.29.1 modifie aussi `docs/api-external.md`. Les Epics 86 et 87 touchent les mêmes inventaires et les mêmes nombres. Le second arrivé garde les deux
côtés et **recompte**.

## Notes de version

⚠️ **Une migration.** Faites avant la mise à jour la sauvegarde complète : la base, un `.keshbackup` et le dossier des
documents. La sauvegarde complète et l'export CSV portent les pièces jointes aux écritures.

## Compte rendu du développement (2026-12-26)

Code au commit `5e099a220`, documentation au commit `98607a18d`, où les gates ont tourné.

**T0** — Relevé à la source, conforme à la fiche : 112 migrations, dont 98 `tracked-by-sqlx`, 53 tables sauvegardées, 39
exportées, fenêtre 78. `20261225000001` est postérieure aux migrations de `main` et des branches connues. Après la story :
113 migrations (99 `tracked-by-sqlx`, 14 `yes`, 0 `no`), 54 tables sauvegardées, 40 exportées, fenêtre 79, frontière 34.

**Écarts à la fiche**

- **M4 visait un test qui ne pouvait pas la voir.** `detach_in_tx` met `journal_entry_id` à `NULL` avant le `DELETE` : la
  clé étrangère n'a plus rien à faire quand l'écriture disparaît par `delete_in_tx`. Un test direct de la clé étrangère est
  ajouté à `journal_entry_documents_schema.rs`, et M4 s'y joue. Aucune règle du produit ne change.
- **T1, tests rouges d'abord** : le code et les tests ont été écrits ensemble, les tests du dépôt ne compilant pas sans
  lui. Les tests neufs ont rougi une fois faute de table (squash pas encore régénéré) ; la preuve par test est celle des mutations.
- **Manuel d'administration** : la section « Passer à la 0.30.0 » n'existait pas, elle est créée ; et trois phrases de
  `sauvegarde-et-restauration.tex`, hors de la fiche, nomment les pièces des écritures, sans quoi le chapitre serait devenu
  incomplet. La section parle d'**une** migration : à recompter si d'autres epics en apportent à la même release.

**Gates** (commit `98607a18d`)

| Gate | Résultat |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` | verts |
| Mutations M1 à M9 | neuf rouges sur le test nommé, témoin vert (9 tests) |
| nextest complet, profil `ci`, base remise à zéro | **9947 exécutés, 9947 passés**, 39 ignorés |
| Démarrage réel, `scripts/recette-montee.sh` depuis l'image publiée 0.29.0 peuplée | vert : 1 migration, seul écart d'empreinte `migrations`, refus de la 0.29.0 sur la base migrée, retour par le dump, import du `.keshbackup` 0.29.0 dans une base neuve, 5 PDF au même dessin |

Tests ajoutés, de `c324ae52e` à `98607a18d` : **8** (deux de schéma, trois de détachement, deux d'import, un d'export), et une
assertion au test de l'archive 0.28.0.

**Non joué** : `scripts/gate-ci.sh` et l'E2E complet, à la fin de l'epic ; gates du frontend, qui n'est pas touché ; PDF
des manuels, non régénérés ; la recette ne porte aucune pièce jointe, puisqu'aucune route n'en écrit (41-6).

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25, validation P1** (complète) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW : **validation terminée**. Les LOW sont
  corrigés dans le texte : raison à écrire à l'inventaire des références, endroit où jouer trois mutations, fichiers à
  retirer avant l'import, facture fournisseur annulée, deux endroits du manuel et du guide, liste de la recette de montée
  confiée à 41-6, preuves déclarées telles quelles.
- **2026-12-25, après validation** — `detach_in_tx` est `pub` : une course de 41-4a l'appelle.
- **2026-12-26, développement** — Table, dépôt, détachement, sauvegarde, export CSV et documentation ; neuf mutations
  rouges, nextest complet 9947 passés, recette de montée depuis la 0.29.0 verte. Statut `review`, revue de code à lancer.
- **2026-12-26, revue de code P1** (complète) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW : **revue terminée**, statut `done`.
  - L1, L5 : la stratégie de sauvegarde, la table des variables et le commentaire d'`admin_backup` nomment les pièces des
    écritures.
  - L3 : un test du tri par `id`, sur une table rangée par empreinte ; **M10** (`ORDER BY id` retiré) le fait rougir.
  - L4 : migration inchangée. `vat_return_documents` a les mêmes `CHECK` (`20261211000001_vat_returns.sql:199-202`) ;
    `imported_supplier_invoices` n'en a aucun sur ces colonnes. La règle du nom se tient en 41-4a.
  - L2, L6 : écrits dans la fiche 41-4a (T2).
  - Joués au commit `cbbb095d8` : fmt, clippy workspace, 86 tests ciblés passés, M10 rouge. Aucune ligne de production
    changée, hors un commentaire ; le nextest complet n'a pas été rejoué. Avec ce test, la story en ajoute **9**.
