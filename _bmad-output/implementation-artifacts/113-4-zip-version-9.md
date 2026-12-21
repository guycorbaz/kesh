# Story 113.4 : la dépendance `zip` passe à la version 9 (#790)

Status: drafted

*Epic 113 (sécurité, v0.29.0), story 113-4 ; issue [#790](https://github.com/guycorbaz/kesh/issues/790) (`bug`, **P1** depuis le 2026-12-21). **Sans migration, sans changement du contrat de l'API, sans changement visible.** Fiche rédigée le 2026-12-21 (Opus 5.5) ; code lu sur `epic/113-securite` à `b030868e3`, **dont les crates sont identiques au tag `v0.28.0`** (`git diff --stat v0.28.0 HEAD -- crates frontend Cargo.lock` vide). API de la bibliothèque lue dans la source de `zip-9.9.0` (registre cargo local) et son `CHANGELOG.md` ; avis lus dans la base RustSec locale (`~/.cargo/advisory-db/crates/zip/`). Motif repris : la fixture de sauvegarde figée de la Story **31-1a** (`keshbackup-0.14.0-format1.keshbackup`, générateur `#[ignore]` d'`admin_full_export_e2e.rs:572-`). Confidentialité (fichier d'epic) : la fiche ne dit rien de plus que l'issue et les avis publics.*

## Story

En tant qu'**administrateur d'une installation Kesh**,
je veux que **Kesh lise et écrive ses archives avec une version de `zip` sans avis de sécurité connu**,
afin de **ne plus dépendre d'exceptions « non atteint » dans `deny.toml`, tout en gardant l'import de chaque sauvegarde déjà écrite**.

## Prémisse vérifiée au code

- **Déclaration** : `crates/kesh-api/Cargo.toml:69`, `zip = { version = "2", default-features = false, features = ["deflate"] }` ; `Cargo.lock` : **zip 2.6.1** (l'issue disait 2.4.2, relevé du 2026-10-27). Aucun autre crate ne déclare `zip` (`grep -rn "zip =" crates/*/Cargo.toml`).
- **Exceptions de `deny.toml`** (`:20-26`) : **six** avis ignorés, tous rattachés à #790 — RUSTSEC-2026-0367, -0368, -0369 (ceux de l'issue), -0429, -0545, -0548. Correctifs d'après la base RustSec locale : **≥ 9.0.0** pour les cinq premiers, **≥ 9.0.5** pour -0548 ; deux avis de plus que la base connaît (RUSTSEC-2026-0546, -0547) touchent 7.2+ et 5.1+, non la 2.6.1, et sont corrigés en ≥ 9.0.0. **Version cible : `zip = "9.9"`** (9.9.0, la plus récente du registre local, 2026-11-27 ; MSRV 1.89, la chaîne du dépôt est 1.97.1).
- **Les sites qui emploient la bibliothèque** (`grep -rln "zip::" crates/kesh-api/src crates/kesh-api/tests`) :
  - **production** : `admin_backup/export.rs` (écriture de la sauvegarde ; `ZipWriter::new(w)` `:253`, `SimpleFileOptions` `Deflated` + `unix_permissions(0o644)` `:254-256`, pièces `Stored` + `large_file(...)` `:393-396`), `admin_backup/import.rs` (lecture ; `ZipArchive::new` `:193`, `by_name` `:196`, `:286`, `:428`, `:529`, `file_names()` `:213`, `ZipError::FileNotFound` `:198`, `:288`), `zip_read.rs` (lecture des relevés Wise en zip, **entrée venue de l'extérieur** ; `by_index_raw` `:164`, `name()` `:166`, `enclosed_name()` `:167`, `encrypted()`, `compression()`, `by_index` `:191`), `exports/global.rs` (export de souveraineté ; `ZipWriter::new(&mut cursor)` `:310`, `file_names()` `:992` en test), `auto_backup.rs` (`ZipError::Io` `:1107`, test) ; `pre_upgrade_backup/` n'emploie la bibliothèque que dans `tests.rs` ;
  - **tests** : `admin_auto_backup_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`, `exports_global_e2e`, `payment_batches_telechargement_e2e`, `supplier_invoice_draft_e2e`, `vat_return_documents_e2e`, `wise_import_e2e`.
  - **Kesh n'appelle ni `extract()` ni `ZipStreamReader`** (`grep -rn "extract(\|ZipStreamReader" crates/kesh-api/src` : aucun appel de la bibliothèque) — exposition actuelle nulle, comme l'issue le dit.
- **Ce qui change dans l'API de la bibliothèque, pour le code de Kesh** (lu dans `zip-9.9.0/src`) :
  1. **`ZipFile::name()` rend `ZipResult<Cow<'_, str>>`** (`src/read/zipfile.rs:97`), et non plus `&str` : `entry.name().to_string()` ne compile plus. Sites : `zip_read.rs:166` (production) ; tests `exports_global_e2e.rs:449`, `admin_full_export_e2e.rs:790`, `payment_batches_telechargement_e2e.rs:1740`, `vat_return_documents_e2e.rs:1014`, `admin_full_import_e2e.rs:246`, `:3855-3860` (`.name().strip_prefix(…)`), et tout autre que le compilateur signalera.
  2. **`ZipArchive::file_names()` rend un itérateur de `ZipResult<Cow<'_, str>>`** (`src/read/zip_archive.rs:553`) : `import.rs:213` (production), `exports/global.rs:992` et `admin_full_export_e2e.rs:315` (tests).
  3. **`CompressionMethod` est `#[non_exhaustive]`** (`src/compression.rs:24`) : le `matches!` de `zip_read.rs:178-181` reste valide ; un `match` exhaustif ailleurs ne le serait plus (le compilateur le dira).
  4. Inchangés, à confirmer par la compilation : `by_name`, `by_index`, `by_index_raw`, `enclosed_name`, `encrypted`, `compression`, `is_dir`, `len`, `SimpleFileOptions` (`src/write/options.rs:71`), `compression_method`, `unix_permissions`, `large_file` (`:446`, `:496`, `:517`), `ZipWriter::start_file` / `finish` (`src/write.rs:1126`, `:1534`), `ZipError::{Io, FileNotFound}` (`src/result.rs`).
  5. **Fonction `deflate`** : en 9.x elle tire `deflate-zopfli` et `deflate-flate2-zlib-rs` (`zip-9.9.0/Cargo.toml:129-132`), et non plus `flate2/rust_backend` (miniz) comme en 2.6.1. Le format écrit reste du *deflate* standard ; **les octets compressés peuvent différer** : un test qui comparerait l'empreinte d'une archive entière, et non de ses entrées, rougirait — à chercher (`grep -rn "sha256\|sha2" crates/kesh-api/tests/*export* crates/kesh-api/tests/admin_*`), à corriger sur les entrées décompressées. `default-features = false` se garde (pas d'`aes-crypto`, pas de `bzip2`, `lzma`…).
- **La sauvegarde** : format 2 (`admin_backup/manifest.rs`, `BACKUP_FORMAT_VERSION`), lu par `import.rs` avec `formatVersion ≤ 2` (`:204-210`). Une seule fixture figée aujourd'hui, de **format 1** (`tests/fixtures/keshbackup-0.14.0-format1.keshbackup`, `admin_full_import_e2e.rs:3838`, `:4141`) ; **aucune archive de format 2 écrite par une version publiée n'est figée.** Les aller-retours d'`admin_full_import_e2e` écrivent et relisent avec **la même** version de la bibliothèque : ils ne prouvent pas qu'une archive de la 0.28.0 se lit avec la 9.x. D'où AC3.

## Critères d'acceptation

1. **AC1 (version)** : `crates/kesh-api/Cargo.toml` déclare `zip = { version = "9.9", default-features = false, features = ["deflate"] }` ; `Cargo.lock` porte une `zip` ≥ 9.0.5 et **une seule** version de `zip` (`grep -c '^name = "zip"' Cargo.lock` = 1).
2. **AC2 (avis)** : les six exceptions #790 de `deny.toml` (`:20-26`, commentaire compris) sont **retirées** ; `cargo deny check advisories` (job `audit` de la CI, `docs/ci.md`) est vert sans elles ; aucun avis neuf n'est ignoré pour `zip` ni pour ses dépendances nouvelles (`zopfli`, `zlib-rs`, `typed-path`…). Si un avis neuf apparaît, la story s'arrête et le dit au Project Lead (pas d'exception improvisée).
3. **AC3 (non-régression des sauvegardes — P1)** : une **fixture de format 2 écrite par le code de la 0.28.0** est figée et s'importe après la montée :
   - `crates/kesh-api/tests/fixtures/keshbackup-0.28.0-format2.keshbackup`, produite **avant tout changement de `Cargo.toml`** par un générateur `#[ignore]` (patron `generate_fixture_0_14_0`, `admin_full_export_e2e.rs:572-`), sur l'arbre de la branche dont `git diff --stat v0.28.0 -- crates Cargo.lock` est vide (constat cité au Dev Agent Record), ou dans un worktree au tag `v0.28.0` ; empreinte SHA-256 au Dev Agent Record ;
   - contenu **entièrement synthétique** (`seed_accounting_company`, un client fictif, une facture validée dont le PDF est figé, un document fournisseur), **avec au moins une pièce dans `files/`** (c'est ce qui distingue le format 2) et une pièce au-delà de quelques kilo-octets (entrée `Stored`) ;
   - test neuf dans `admin_full_import_e2e.rs` : import de la fixture → `200`, nombre de lignes par table égal au manifeste, chaque pièce écrite dans le dossier des documents avec l'empreinte du manifeste ; **M1** : altérer un octet d'une pièce dans une copie de la fixture → l'import refuse (le test le prouve sur la copie, jamais en réécrivant la fixture) ;
   - le test de la fixture 0.14.0 (`:4141`) reste vert **sans assertion changée**.
4. **AC4 (aller-retour)** : `admin_backup_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`, `admin_auto_backup_e2e`, `exports_global_e2e`, `wise_import_e2e`, `payment_batches_telechargement_e2e`, `vat_return_documents_e2e`, `supplier_invoice_draft_e2e` et les tests unitaires de `zip_read.rs`, `admin_backup/import.rs`, `admin_backup/export.rs`, `auto_backup.rs`, `pre_upgrade_backup/tests.rs` sont verts ; **aucune assertion n'est affaiblie** (les seuls changements de test sont ceux de l'API : `name()`, `file_names()`).
5. **AC5 (noms d'entrées illisibles — entrée extérieure)** : là où `name()` ou `file_names()` rend désormais une erreur, le code de production la **refuse proprement**, sans `unwrap` ni panique :
   - `zip_read.rs` (relevés Wise) : une erreur de nom → `ZipRefusal::new(UnsafePath, None)` (ou `Unreadable`, au choix motivé au Dev Agent Record) — **une raison existante**, aucune valeur neuve de `WISE_ZIP_INVALID.details.reason` (le contrat de l'API ne change pas) ;
   - `admin_backup/import.rs:213` : une erreur de nom → le refus d'archive invalide déjà employé (`invalide(...)`) ;
   - un test unitaire par site, sur une archive au nom d'entrée non décodable (octets non UTF-8 avec le drapeau UTF-8 posé, fabriquée à la main dans le test), qui prouve le refus ; **M2** : remplacer la gestion d'erreur par `unwrap()` → le test panique (rouge).
6. **AC6 (recette de montée)** : `scripts/recette-montee.sh --import` (export d'un `.keshbackup` par la dernière image publiée, la 0.28.0, puis import dans le binaire neuf, base neuve) est joué sur une installation **jetable** ; son journal va à `kesh-gate-logs/e113/113-4/`. Jamais la base du NAS.
7. **AC7 (aucune migration, aucun contrat changé)** : `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé ; aucune route, aucun code d'erreur, aucun écran ne change ; `formatVersion` reste 2.

## Tâches

- [ ] **T0 — La fixture d'abord, sur le code de la 0.28.0** (avant de toucher `Cargo.toml`) : constater `git diff --stat v0.28.0 HEAD -- crates Cargo.lock` vide (ou travailler dans un worktree au tag) ; écrire le générateur `#[ignore = "générateur de fixture : à n'exécuter que sur le code de la v0.28.0 (Story 113-4)"]` dans `admin_full_export_e2e.rs`, à côté de `generate_fixture_0_14_0` ; l'exécuter une fois ; versionner la fixture ; empreinte au Dev Agent Record. Commit « fixture 0.28.0 », `refs #790`.
- [ ] **T1 — Test rouge** : le test d'import de la fixture (AC3) et les tests de nom illisible (AC5) ; ceux d'AC5 ne compilent qu'après T2 : les écrire avec T2, le rouge se prouve par M2. Commit, `refs #790`.
- [ ] **T2 — La montée** : `Cargo.toml` ; `cargo update -p zip` (le lock ne bouge que pour `zip` et ses dépendances ; relire le diff de `Cargo.lock` et le dire au Dev Agent Record) ; corriger **ce que le compilateur signale** (inventaire § *Prémisse*, point 1 à 3), production puis tests ; gestion d'erreur d'AC5.
- [ ] **T3 — `deny.toml`** : retirer les six lignes #790 et leur commentaire ; `cargo deny check advisories` vert.
- [ ] **T4 — Propagation** (grep du symptôme) : `grep -rn "#790\|zip 2\|zip-2\|2\.6\.1\|2\.4\.2" deny.toml docs crates scripts .github` — chaque site traité ou déclaré ; site connu, **historique et non à corriger** : `docs/agents-orchestration.md:129` (récit d'une passe passée qui cite `zip-2.4.2`).
- [ ] **T5 — Recette de montée** (AC6).
- [ ] **T6 — Gates** : **gate complet même en cours de boucle** (la story touche les sauvegardes, fichier d'epic § *Gates*), puis E2E complet au dernier commit de code (les parcours de sauvegarde et d'import Wise de Playwright en font partie). Cargo seulement dans la cible `/mnt/321aa18f-b3fd-467a-87ff-e792ae828c17/kesh-cargo/113-4` ; `scripts/mem-guard.sh` et le verrou `kesh-gate-logs/.gate.lock`.

## Manuel

**Aucune règle visible ne change** : ni refus, ni borne, ni format (`formatVersion` 2), ni écran. Rien à écrire au manuel ; aucun marqueur employé. Si le développeur découvre un changement visible (refus neuf d'une archive Wise ou d'une sauvegarde qui passait), il s'arrête et le dit : la règle s'écrirait alors avec les marqueurs **R1866 à R1869** (libres le 2026-12-21 : le plus haut relevé sur toutes les branches et worktrees est R1860 ; la plage R1835 prévue d'abord est prise par `story/112-1-manuels-et-site`). Contrôle par la passe de revue : le manuel d'administration (`sauvegarde-et-restauration.tex`, PDF aplati compris) ne dit rien de la bibliothèque ni d'une version de `zip` (`grep -n -i "zip" docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`).

## Questions pour Guy

1. **Aucune question bloquante.** Pour information : la story retire **six** exceptions de `deny.toml`, et non les trois de l'issue (trois avis sont venus s'ajouter depuis le 2026-10-27, tous corrigés en 9.x).

## Version, modules

Aucune migration, aucun changement du contrat : la story seule serait une release `c` ; elle part dans la v0.29.0 (`b` par la 113-2). **Modules** (code de production) : `kesh-api` seul (couche d'archive). `Cargo.lock` et `deny.toml` ne comptent pas.

## Recoupements

- `tests/admin_auto_backup_e2e.rs` : la 112-3 y ajoute un test (fichier d'epic) — le second arrivé adapte l'API de `zip` dans ce test.
- `admin_backup/`, `exports/global.rs` : les Epics 85-87 du contributeur ajoutent des tables à la **liste** des tables, non à la couche d'archive (réponse du 2026-12-19) ; question (1) du texte de synchronisation du kickoff.
- `Cargo.lock` : se régénère après toute fusion ; la 113-5 (jsonwebtoken) le change aussi.

## Notes de version

Dépendances : la bibliothèque d'archives passe à la version 9 ; les sauvegardes écrites par les versions précédentes s'importent comme avant. *(Le détail des avis se publie après la mise à jour du NAS.)*

## Dev Notes

- **Ne pas régénérer la fixture 0.14.0** ni, une fois versionnée, celle de la 0.28.0 : elles n'ont de valeur que produites par leur version.
- **`name()` faillible** : préférer un petit assistant local (`fn nom(entry) -> Result<String, …>`) par fichier plutôt qu'un `unwrap` réparti ; dans les tests, `entry.name().unwrap().to_string()` suffit.
- **`enclosed_name()`** reste la garde de chemin de `zip_read.rs:167` ; ne pas la remplacer par une analyse maison.
- **Les octets écrits changent peut-être** (zlib-rs au lieu de miniz) : sans effet sur le format ni sur l'import ; c'est pourquoi AC3 compare des contenus et des empreintes de pièces, jamais l'archive entière.
- **Lecture dans le temps** : `ZipArchive::new` décode tout le répertoire central (angle mort déjà écrit, `import.rs:27`, `zip_read.rs:18`) ; inchangé.

### References

- [Source: crates/kesh-api/Cargo.toml#69 ; Cargo.lock (zip 2.6.1) ; deny.toml#20-26]
- [Source: crates/kesh-api/src/zip_read.rs#150-200 ; src/admin_backup/import.rs#193-213, #286 ; src/admin_backup/export.rs#253-256, #393-397 ; src/exports/global.rs#310, #992]
- [Source: crates/kesh-api/tests/admin_full_export_e2e.rs#572-620 ; tests/admin_full_import_e2e.rs#3838, #4141]
- [Source: zip-9.9.0 (registre cargo local) : Cargo.toml#118-156, src/read/zipfile.rs#97, src/read/zip_archive.rs#553, src/compression.rs#24, CHANGELOG.md]
- [Source: ~/.cargo/advisory-db/crates/zip/RUSTSEC-2026-0367 … -0548]
- [Source: _bmad-output/planning-artifacts/epic-113-securite.md]

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-21 — Fiche rédigée (Opus 5.5), statut `drafted` : version cible 9.9 (≥ 9.0.5 exigé par RUSTSEC-2026-0548) ; six exceptions de `deny.toml` à retirer ; deux ruptures de l'API relevées dans la source (`name()`, `file_names()` faillibles), dont une sur une entrée venue de l'extérieur (relevés Wise) ; fixture de format 2 de la 0.28.0 à figer avant la montée ; aucun marqueur de manuel employé (R1866-R1869 réservés si besoin ; R1835 pris par la 112-1). Validation à lancer.
