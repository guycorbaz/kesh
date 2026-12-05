# Story 93-1-zip-2-vers-9 : la bibliothèque zip passe de la 2.6.1 à la 9.9 (#790)

Status: done

## Story

En tant qu'**administrateur** d'une installation Kesh qui tient des livres réels,
je veux que **Kesh lise et écrive ses archives (sauvegardes `.keshbackup`, export de souveraineté, zip de Wise) avec
une version de la bibliothèque `zip` sans faille connue**,
afin que **l'installation, que le Project Lead juge exposée à Internet, ne porte plus six avis de sécurité en
exception** — sans qu'une seule sauvegarde déjà écrite cesse de s'importer.

- Issue : [#790](https://github.com/guycorbaz/kesh/issues/790) (`bug`, P3, milestone v0.25.0) ; revue de
  [#1488](https://github.com/guycorbaz/kesh/issues/1488) (KF-064). **Epic 93**
  (`_bmad-output/planning-artifacts/epic-93-dependances-2027.md`), branche `story/93-1-zip-9`, partie de
  `origin/epic/93-dependances-2027` à `f768da275`, puis reprise de l'epic à `53d3730a2` (qui porte `main` à v0.24.1,
  `fd5834709`, avec `deny.toml`). Clé du registre : `93-1-zip-2-vers-9` (celle du kickoff ; la branche
  porte le nom court demandé par l'orchestrateur).
- **Priorité P3, domaine P1** : la story touche la sauvegarde. Un défaut qui perd ou altère une sauvegarde est un P1
  (CLAUDE.md, *Ce qu'impose la production*). Le gate vert ne suffit pas : les preuves des AC 3 à 6 sont exigées.
- **Pourquoi maintenant** : aucun des avis n'est atteint dans Kesh (commentaire de #790 du 2026-12-04). La montée est
  une mesure de prudence, décidée par le Project Lead le 2026-12-04 (« Kesh se juge comme exposé à Internet »).
- **Aucune migration, aucun changement du contrat de l'API, aucune clé i18n neuve, aucun écran touché.**
- Modules de production touchés : **un**, `kesh-api` (`zip_read.rs`, `admin_backup/import.rs`), plus `Cargo.toml`,
  `Cargo.lock` et `deny.toml`. Tests : `kesh-api` (unitaires et intégration). Documentation : `docs/api-external.md`
  (deux phrases au plus, AC 8). Sous la borne de la règle de splitting préventif.

## Constat au code (2026-12-05, `f768da275`)

### Ce que Kesh fait avec `zip`

| Usage | Fichier | Lecture ou écriture | API employée |
|---|---|---|---|
| Écriture du `.keshbackup` (manuel, automatique, avant mise à jour) | `admin_backup/export.rs:253-256`, `:393-396` | écriture | `ZipWriter`, `SimpleFileOptions` (Deflated `0o644` pour les tables et le manifeste ; Stored `0o644` + `large_file(byte_size >= u32::MAX)` pour les pièces), `add_directory`, `abort_file`, `finish` |
| Import du `.keshbackup` | `admin_backup/import.rs:185-332`, `:421-427`, `:519-528` | lecture | `ZipArchive::new`, `by_name`, `file_names()` (l. 211), `ZipError::FileNotFound` ; lecture bornée par `zip_read::read_bounded` |
| Export de souveraineté | `exports/global.rs:252-270` | écriture | `ZipWriter`, Deflated `0o644` |
| Relecture de la sauvegarde automatique | `auto_backup.rs:599` (`relire`) | lecture | `ZipArchive::new`, `by_name("manifest.json")`, `take(64 Mio).read_to_end` sur l'archive qu'on vient d'écrire. Ne touche pas `name()` : ce n'est pas un des huit sites de compilation, mais un site de lecture que `admin_auto_backup_e2e` exerce (AC 3) |
| Zip de Wise | `zip_read.rs:146-205` | lecture | `ZipArchive::new`, `len()`, `by_index_raw` (métadonnées seules), `name()` (l. 166), `enclosed_name()`, `is_dir()`, `encrypted()`, `compression()`, `by_index` |
| Tests | `auto_backup.rs`, `pre_upgrade_backup/tests.rs`, `tests/admin_*_e2e.rs`, `tests/exports_global_e2e.rs`, `tests/wise_import_e2e.rs`, `tests/supplier_invoice_draft_e2e.rs` | les deux | dont `central_directory_start()` (`admin_auto_backup_e2e.rs:806`) |

Déclaration : `crates/kesh-api/Cargo.toml:66`, `zip = { version = "2", default-features = false, features = ["deflate"] }` ;
`Cargo.lock` : `zip 2.6.1`.

**Aucun appel** à `extract()`, `ZipStreamReader`, `by_name_decrypt` ni aux fonctions de liens symboliques : c'est ce
qui rendait les avis non atteints.

### Les empreintes : rien ne compare les octets d'une archive

Vérifié par `grep -rn -i 'sha256\|empreinte'` sur `auto_backup.rs`, `pre_upgrade_backup/`, `admin_backup/export.rs`,
`exports/global.rs`, `exports/metadata.rs` :
- le `.keshbackup` porte une empreinte SHA-256 **par table** (sur le NDJSON décompressé, `import.rs:296-301`) et **par
  pièce** (sur le contenu, `verifier_piece`) ;
- l'export de souveraineté porte une empreinte **par CSV**, sur les octets décompressés (`exports/metadata.rs:22`) ;
- **aucune** empreinte de l'archive elle-même n'est écrite ni contrôlée, en production ou en test.

Les octets compressés peuvent donc changer sans casser un contrôle. L'AC 7 le confirme par un grep, au cas où un test
l'aurait échappé.

### Essai de compilation (2026-12-05, copie jetable `kesh-gate-logs/e93/zip9-essai/`)

`cargo update -p zip` résout **zip 9.9.0** (publiée le 2026-11-27). Le verrou change ainsi :
`zip 2.6.1 → 9.9.0`, plus `constant_time_eq 0.6.2`, `nix 0.32.0` (cible BSD et macOS seulement), `typed-path 0.13.0`,
`zeroize_derive 1.5.0` ; moins `derive_arbitrary 1.5.0`. La fonction `deflate` existe toujours sous ce nom.

`cargo check -p kesh-api --all-targets --keep-going` (sous `mem-guard`, `CARGO_BUILD_JOBS=2`) : **huit sites**, tous
de même nature (`name()` et `file_names()` rendent désormais `ZipResult<Cow<'_, str>>`) :

| Site | Nature |
|---|---|
| `src/zip_read.rs:166` | **production** (Wise) |
| `src/admin_backup/import.rs:211` | **production** (sauvegarde) |
| `src/exports/global.rs:628` | test unitaire (`#[cfg(test)]`, pas de la production, contrairement au kickoff) |
| `tests/admin_full_export_e2e.rs:251`, `:717` | test |
| `tests/admin_full_import_e2e.rs:245`, `:3712` | test (`:3712` : `.name().strip_prefix(...)`) |
| `tests/exports_global_e2e.rs:445` | test |

Une fois ces huit sites adaptés dans la copie, la bibliothèque et ses tests unitaires compilent ; l'écriture
(`ZipWriter`, `SimpleFileOptions`, `large_file`, `unix_permissions`, `add_directory`, `abort_file`) compile telle
quelle. **Clippy n'a pas tourné** : à faire dans la story.

`cargo-deny 0.19.8 check advisories` sur la copie, avec le `deny.toml` de la v0.24.1 : les six exceptions
zip sortent en `warning[advisory-not-detected]` (RUSTSEC-2026-0367, -0368, -0369, -0429, -0545, -0548). Aucun avis
neuf sur zip 9.9.0 ni sur ses nouvelles dépendances. Les seules erreurs de la copie portent sur `lettre`, que corrige
la v0.24.1, absente de cette base.

### Ce qui change dans zip 9 et touche Kesh (lu dans `zip-9.9.0/src` et son CHANGELOG)

1. **`name()` peut échouer.** Mais le décodage (`types.rs:143-152`) essaie l'UTF-8, puis retombe sur CP437, qui
   décode tout octet. L'erreur n'est donc **pratiquement jamais rendue**. On la traite sans plus (D3).
2. **Le décodage des noms ne suit plus le drapeau UTF-8.** zip 2.6.1 décodait selon le drapeau (UTF-8 avec perte s'il
   était posé, CP437 sinon). zip 9 essaie l'UTF-8 d'abord, quel que soit le drapeau. Effet : un nom non ASCII écrit
   **sans** le drapeau mais en UTF-8 valide (certains outils de compression) se lit désormais juste, au lieu d'être
   déformé. Les noms que Kesh écrit sont ASCII (`data/<table>.ndjson`, `files/<sha256>.<ext>`, `manifest.json`, noms
   des CSV de l'export). Seuls les noms des CSV d'un zip de Wise peuvent être concernés, et la lecture n'en devient que
   plus juste (D4).
3. **`enclosed_name()` ne refuse plus un chemin absolu** (exécuté sur 2.6.1 et 9.9.0 côte à côte ; `zip-9.9.0/src/
   path.rs:235-262` : `RootDir` et `Prefix` ne refusent plus qu'à `depth > 0`). `"/x.csv"` rend `Some("x.csv")` et
   `"//x.csv"` rend `Some("")`, là où la 2.6.1 rendait `None`. **La garde de `zip_read.rs:167` ne reste donc pas fermée
   pour ce cas** : un nom absolu cesserait d'être un refus `UNSAFE_PATH` pour devenir une entrée *ignorée* (`name.
   contains('/')` la sort des retenues), et `les_chemins_dangereux_refusent_l_archive` (liste `"/x.csv"`) rougirait.
   Sans danger pour les données (rien ne s'extrait sur disque), mais c'est un contrat de refus documenté : on le code
   (D13). Les autres noms du test (`../x.csv`, `../a.pdf`, `a\x.csv`, `C:x.csv`, `C:/x.csv`) restent refusés (`..` par
   `enclosed_name()`, `\` et `:` par les gardes de Kesh). `enclosed_name()` rend aussi `None` si `name()` échoue
   (`read/zipfile.rs:129-131`) et, depuis la 9, refuse un séparateur caché dans un composant (#1066 amont).
4. **`by_name`** cherche d'abord les octets bruts du nom, puis le nom décodé (`read/zip_archive.rs:709-760`). Les
   noms cherchés par Kesh sont ASCII : rien ne change.
5. **Les noms en double** (octets de nom identiques, contenus éventuellement différents) : comme dans la 2.6.1 (`IndexMap::insert`, `read.rs:75` de la 2.6.1,
   `read/zip_archive.rs:377` de la 9.9.0), l'entrée garde la **place de la première** et le **contenu de la
   dernière**. `len()` compte les noms uniques. La 9 ajoute `has_duplicate_names()`, que Kesh n'emploie pas (D10).
6. **Lecture au-delà de la taille déclarée** : la 9 échoue sur une lecture qui dépasse la taille décompressée déclarée
   (#1022 amont). Une archive dont l'en-tête ment est donc refusée `UNREADABLE`, et non plus forcément `TOO_LARGE`.
   Le test `une_bombe_est_refusee_sur_les_octets_produits` admet déjà les deux (`zip_read.rs:427-438`), mais
   `docs/api-external.md:1249` ne le dit pas (AC 8).
7. **Le moteur de compression change.** Dans la 2.6.1, `deflate` = `flate2/rust_backend` + zopfli (miniz_oxide). Dans
   la 9.9.0, `deflate` = `deflate-zopfli` + `deflate-flate2-zlib-rs` (zlib-rs). Les octets compressés diffèrent, le
   format est le même. Aucun contrôle ne porte sur ces octets (voir plus haut).
8. **Horodatage des entrées** : sans la fonction `time`, l'écrivain pose toujours `DateTime::default_for_write()`,
   soit 1980-01-01 (`write/options.rs:841-847`), comme la 2.6.1. Aucun champ annexe d'horodatage étendu n'est écrit
   sans option explicite.
9. **Zip64** : la 9 refuse d'écrire une entrée de 4 Gio ou plus sans `large_file(true)` (#839 amont). Les pièces le
   posent (`export.rs:396`). Une table NDJSON de 4 Gio ne le pose pas, mais l'import refuse déjà plus de 1 Gio pour
   l'ensemble des tables (`TABLES_MAX_BYTES`, `import.rs:56`) : c'est un cas rare, qu'on écrit sans le coder (D11).
10. **La panique de la KF-064** : le `debug_assert!(file_end >= self.stats.start)` de `zip-2.6.1/src/write.rs:1078`
    existe à l'identique dans `zip-9.9.0/src/write.rs:959`. **La montée seule ne le retire pas** (AC 6).

### La KF-064 (#1488) : ce qu'on sait déjà

- C'est un `debug_assert!`. **L'image de production est compilée en `--release`** (`Dockerfile:13`), où il n'est pas
  compilé. Un disque réellement saturé ne fait donc pas paniquer la tâche en production. Cela répond à la question
  posée dans l'issue (« un disque réellement saturé pourrait-il faire paniquer la tâche ? »). La soustraction qui suit
  peut déborder en silence, mais seulement sur une archive dont l'écriture a déjà échoué et dont le `.partial` est
  supprimé.
- La KF-063 (#1261, fermée) avait la même panique, provoquée par l'ancien modèle de disque plein du test
  (`Ecrivain::AncienCumul`). La story 48-14 l'a corrigée avec l'écrivain de D6, entré dans `main` par la v0.19.1
  (`fe84ff9ce`, 2026-11-21). La KF-064 a été ouverte le 2026-11-23, sur les gates de branches de contributeur
  (38-11d, 39-11a, 40-7a, 47-3). **Hypothèse à établir** : ces branches partaient d'une base antérieure à
  `fe84ff9ce`. Si c'est prouvé, la KF-064 est déjà résolue.
- ⚠️ `docs/testing.md:266` attribue aussi le numéro « KF-064 » à #1278 (locale `fr_CH`). Deux défauts portent le
  même numéro. Hors périmètre : on le signale à l'orchestrateur, sans le corriger ici.

### `deny.toml` est sur cette base

Le contrôle `cargo deny check advisories` (job `audit` de `ci.yml`) et `deny.toml` sont entrés par la PR #1911, dans la
v0.24.1 (PR #1912, `main` à `fd5834709`). L'epic 93 a repris `main` à `53d3730a2` et la story a repris l'epic : le
préalable de D8 est **levé**. `deny.toml` n'a que la section `advisories`, et la CI ne lance que
`cargo deny check advisories` : les licences et les bans ne sont pas à passer. Les six exceptions zip y sont aux lignes
`# zip 2.6.1 — #790`, identifiants exactement ceux de D8. Voir D8 et AC 9.

`main` a changé `Cargo.lock` (34 lignes, `lettre`) et `crates/kesh-api/Cargo.toml` depuis `f768da275` : d'où l'ordre de
T0 (reprise de `main` d'abord, `cargo update -p zip` ensuite).

## Décisions

- **D1 — La version.** `zip = { version = "9.9", default-features = false, features = ["deflate"] }`, verrou à
  `9.9.0`. Ce plancher garantit le correctif « Zip Cloaking » (9.0.5) et ceux des avis RustSec. `cargo update -p zip`
  seul, sans autre montée dans le même commit : le diff du verrou doit se limiter à la liste de l'essai.
- **D2 — Les fonctions.** On garde `default-features = false, features = ["deflate"]`. On n'ajoute **ni**
  `aes-crypto` (la garde « entrée chiffrée » de `zip_read.rs` et le refus de RUSTSEC-2026-0545 en dépendent), **ni**
  `time`, **ni** les autres méthodes (bzip2, zstd, lzma, xz, ppmd, deflate64). Le changement de moteur deflate
  (miniz_oxide → zlib-rs) est accepté : le format est le même. La story relève `cargo tree -e features -i flate2` au
  Dev Agent Record.
- **D3 — L'adaptation des huit sites.**
  - `zip_read.rs:166` : `entry.name()` en erreur → `ZipRefusal::new(Unreadable, None)`, soit l'archive refusée
    `UNREADABLE`. On ne choisit pas `UnsafePath` : le nom n'est pas dangereux, il est illisible. Ensuite
    `.into_owned()`.
  - `admin_backup/import.rs:211` : `file_names()` collecté en `Result<Vec<String>, _>` ; une erreur →
    `invalide(format!("nom d'entrée illisible : {e}"))`, soit `400 INVALID_BACKUP_STRUCTURE`, le refus d'une
    structure fautive qui existe déjà. Rien ne change du contrat.
  - les six sites de test : `.unwrap()` ou `.expect("nom")` puis `.into_owned()`, ou `as_ref()` pour
    `strip_prefix`.
  - **Aucun `unwrap()` en production.** Pas de code neuf au-delà de ces mappages.
- **D4 — Décodage des noms (changement 2).** On l'accepte sans le coder ni le signaler à l'écran. C'est un cas rare,
  qui ne fausse ni les comptes ni les données (CLAUDE.md, *Les cas rares s'écrivent*). On l'écrit dans les Notes de
  version (« un nom de fichier non ASCII d'un zip de Wise se lit désormais juste même sans le drapeau UTF-8 »), sans
  phrase au manuel, qui ne promet rien sur ce point. Aucun refus ne change : les octets ASCII `\`, `:` et `/` sont
  identiques en CP437 et en UTF-8, donc aucun nom ne passe de refusé à accepté. Effets résiduels, assumés : l'ordre de
  `kept.sort()` et la coupe à `FILENAME_MAX_BYTES` d'un nom non ASCII plus court en UTF-8 ; `bank_imports.filename` ne
  sert qu'à l'affichage (la déduplication se fait par empreinte).
- **D5 — La sauvegarde de référence de la 0.24.0.** Elle est **produite par l'image publiée `gcorbaz/kesh:0.24.0`**,
  sur l'installation jetable de `scripts/recette-montee.sh` (jamais sur la base du NAS, jamais avec `~/kesh/`). Elle
  est versionnée telle quelle en `crates/kesh-api/tests/fixtures/keshbackup-0.24.0-format2.keshbackup`, **jamais
  régénérée**, avec son empreinte SHA-256 au Dev Agent Record. C'est le précédent de
  `keshbackup-0.14.0-format1.keshbackup` (story 31-1a, `admin_full_export_e2e.rs:510-535`). Elle doit être de
  **format 2, avec au moins une pièce dans `files/`** : le peuplement de la recette fige quatre PDF, ce qui le permet.
  Son contenu doit être **entièrement synthétique** : la story vérifie, avant le commit, que la fixture ne porte que
  des données du peuplement et des mots de passe factices de la recette (`unzip -l`, puis lecture de `manifest.json`
  et des tables `users`, `api_keys`, `mcp_sends`, `mcp_prompt_versions`, `mcp_prompts`, `mcp_keys` et `mcp_server_settings`, `crates/kesh-db/src/backup.rs`). Plafond de taille : **2 Mio**. Au-delà, on retire de la copie les
  pièces en trop. Si cela ne suffit pas, on remonte au Project Lead, sans décider seul de générer la fixture par le
  test.
- **D6 — Deux tests sur cette fixture.**
  - **(a) Le test durable**, unitaire, au module de tests de `admin_backup/import.rs` ou de `pre_upgrade_backup/` :
    `parse_and_verify_avec_inventaire(Cursor::new(FIXTURE_0_24_0), &ReadLimits::production(), &INVENTAIRE_0_24_0)`,
    avec `INVENTAIRE_0_24_0` **écrit en littéral**. C'est le précédent `inventaire_de_depart()` de
    `pre_upgrade_backup/tests.rs:55-57` (C-v0174m-17 (c)) : la liste ne doit pas sortir du manifeste de la fixture
    lu à l'exécution, sinon l'assertion serait vraie par construction. Le test prouve la lecture par zip 9 de chaque
    entrée, les empreintes des tables et des pièces, et l'analyse du NDJSON. Il reste vrai quand l'inventaire de
    Kesh change.
  - **(b) L'import par HTTP**, dans `tests/admin_full_import_e2e.rs` : `POST /api/v1/admin/full-import` de la
    fixture → `200`, tables restaurées, pièces écrites dans le dossier des documents. Le doc-comment écrit que ce
    test deviendra un refus le jour où une migration ajoutera une table à l'inventaire, comme
    `ac10_la_sauvegarde_de_la_0_14_0_est_refusee` (`admin_full_import_e2e.rs:3960-3974`). Le test (a) gardera alors
    la preuve. **À l'intégration de la v0.25.0** : si un autre epic de la release ajoute une table, (b) se convertit
    sur le modèle d'`ac10`. On l'écrit dans les Notes d'intégration ci-dessous.
- **D7 — Le retour arrière (zip 9 → zip 2).** Le retour arrière documenté passe par la sauvegarde d'avant la mise à
  jour, **écrite par l'ancienne version** (CLAUDE.md ; manuel d'administration). Un `.keshbackup` écrit par la
  v0.25.0 puis importé dans une 0.24.x n'est donc pas le chemin du retour. Le cas reste possible (une restauration
  « à l'envers »), et il ne coûte qu'une étape sur l'installation jetable déjà montée. On le prouve **une fois, à la
  main** (AC 5), sans test automatique : lier zip 2 en dépendance de développement remettrait les six avis dans le
  verrou, et `cargo deny` les compte.
- **D8 — `deny.toml`.** Les six exceptions zip sortent **dans cette story**, avec la ligne de commentaire
  `# zip 2.6.1 — #790` : 0367, 0368, 0369, 0429, 0545 et 0548. **Préalable levé** : `main` (v0.24.1, `fd5834709`) a été
  repris dans `epic/93-dependances-2027` à `53d3730a2`, et la story a repris l'epic ; `deny.toml` est sur la branche.
  L'AC 9 n'attend plus rien. Le retrait des six exceptions se fait **après** `cargo update -p zip` (sans quoi
  `cargo deny` rougirait). L'agent ne crée jamais de `deny.toml`.
- **D9 — KF-064.** La story **établit** la cause et ne touche pas au code de la sauvegarde automatique : (i) la base
  des quatre gates de branche cités par #1488, comparée à `fe84ff9ce` ; (ii) vingt passages de
  `disque_sature_pendant_l_ecriture` et `disque_sature_a_la_fermeture` sous `cargo test` (un processus par binaire,
  comme la CI) avec zip 9 ; (iii) `kf063_reproduction_deterministe` (`--ignored --nocapture`) avec zip 9, pour savoir
  si la panique se reproduit encore avec `AncienCumul`, et à quelle ligne. Le verdict va au Dev Agent Record.
  **La fermeture de #1488**, avec la preuve, se **propose** à l'orchestrateur : l'agent n'écrit rien sur GitHub. Les
  commentaires qui citent `zip-2.6.1/src/write.rs:1078` (`admin_auto_backup_e2e.rs:63`, `:906`) restent un historique
  juste. On y ajoute l'équivalent de zip 9 (`write.rs:959`) seulement si (iii) le confirme.
- **D10 — Les noms en double.** Le comportement ne change pas pour deux entrées dont les octets de nom sont identiques (contenus éventuellement différents)
  (changement 5). On ne code **pas** de refus sur
  `has_duplicate_names()` : ce serait une règle neuve, pour un cas que Wise ne produit pas et que l'empreinte de chaque
  table et de chaque pièce couvre déjà pour une sauvegarde. Un test fige l'entrée retenue sous zip 9 (AC 4). **D10 est
  confirmée** par l'essai de la validation (archive forgée, zip 9.9.0 et 2.6.1 donnent le même résultat) : `len() == 1`,
  `has_duplicate_names() == true`, et `by_name` comme `by_index(0)` rendent le contenu de la **seconde** entrée. « La
  seconde est ignorée » est donc faux : c'est le contenu de la dernière qui est lu. On corrige la phrase de
  `docs/api-external.md:1249` (« deux entrées de même nom : la seconde est ignorée, sans avertissement »), par
  exemple « deux entrées dont les octets de nom sont identiques (contenus éventuellement différents) : seule la dernière est lue, sans avertissement » : c'est une
  correction de texte dans le périmètre. Le manuel (« Kesh n'en lit qu'une, sans le signaler »,
  `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex:477`) reste juste.
- **D11 — Les cas rares écrits, non codés** (angles morts assumés, au Dev Agent Record) : la table NDJSON de 4 Gio ou
  plus sans `large_file` (changement 9) ; l'erreur de `name()`, inaccessible tant que le repli CP437 existe
  (changement 1) ; **les noms codés différemment** (zip 2.6.1 indexe les entrées par nom décodé, zip 9 par octets
  bruts) : deux entrées de même nom décodé, l'une en CP437 sans drapeau et l'autre en UTF-8 avec drapeau, restent deux
  entrées sous zip 9 (une seule sous zip 2.6.1). Effet : deux CSV de même devise font `WISE_DUPLICATE_CURRENCY_FILE`,
  deux devises différentes s'importent toutes les deux. Wise n'en produit pas et les comptes ne sont pas touchés ;
  le manuel reste en l'état : sa phrase « Kesh n'en lit qu'une, sans le signaler » (`import-bancaire.tex:477`)
  est inexacte pour ce seul cas, angle mort assumé (§ *Les cas rares s'écrivent*). **Lecture zip64** : les pièces de 4 Gio ou plus
  (`large_file(true)`, `export.rs:396`) ne sont lues sous zip 9 par aucune fixture ni aucun test ; cas irréaliste pour
  des PDF, angle mort assumé.
- **D12 — Les commentaires qui nomment zip 2.** On les met à jour dans le même patch :
  `exports/global.rs:98` (« default `SimpleFileOptions` zip 2.x »), `:646`, `:654`, et
  `tests/exports_global_e2e.rs:1298`. `docs/agents-orchestration.md:129` (`zip-2.4.2`) est un historique : on le
  laisse. **Le doc-comment de `extract_csv_entries` (`zip_read.rs:135-138`)** est faux sous zip 9 et se met à jour
  (voir D13) : il dit que `enclosed_name()` refuse un nom absolu et le deux-points d'une lettre de lecteur.
- **D13 — Le chemin absolu reste un refus (constat 3).** La garde de `zip_read.rs:167` devient
  `entry.enclosed_name().is_none() || name.contains('\\') || name.contains(':') || name.starts_with('/')`. Le test
  `les_chemins_dangereux_refusent_l_archive` reçoit `"//x.csv"` en plus de `"/x.csv"`, sans qu'aucune assertion existante
  change : la garde est élargie, non l'assertion modifiée. Cet écart de zip 9 (qui accepte `/x.csv`) est **consigné au
  Dev Agent Record** avec l'essai qui l'établit. `docs/api-external.md:1250` (« un nom absolu … refuse l'archive ») et
  la phrase du manuel (« chemin absolu », `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex:476`) restent
  vraies ; le dev les relit et ne les change que si elles divergent du code. **Le doc-comment de
  `zip_read.rs:135-138` se met à jour** : « nom absolu (commençant par `/`, que zip 9 n'écarte plus), sortant de la
  racine (`enclosed_name()` à `None`), barre oblique inverse, deux-points » ; `enclosed_name()` n'écarte plus un nom
  absolu, et n'écarte `C:x.csv` sur aucun système (`Prefix` admis à la profondeur 0, `path.rs:235-244`).
  *Motif : un contrat de refus documenté se code ; § Les cas rares ne vise que ce qui ne change aucun contrat.*

## Acceptance Criteria

1. **Montée.** `crates/kesh-api/Cargo.toml` déclare `zip = { version = "9.9", default-features = false,
   features = ["deflate"] }`. `Cargo.lock` porte `zip 9.9.0` (ou une 9.x plus récente, si elle est publiée au moment
   du développement, notée au Dev Agent Record). Le diff du verrou se limite à zip et à ses dépendances directes
   (liste au Dev Agent Record). `cargo tree -e features -i zip` ne montre ni `aes-crypto`, ni `time`, ni d'autre
   méthode que deflate.
2. **Compilation sans affaiblir le code.** Les huit sites du constat sont adaptés selon D3. Il n'y a aucun `unwrap()`,
   `expect()` ni `unreachable!()` neuf en production (`grep -n 'unwrap()\|expect(' ` sur le diff de `src/`, hors
   `#[cfg(test)]`). `cargo fmt`, `cargo build --workspace --all-targets` et
   `cargo clippy --workspace --all-targets -- -D warnings` sont verts.
3. **Sauvegarde : l'aller-retour courant.** `admin_backup_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`,
   `admin_auto_backup_e2e` (qui exerce aussi `relire`, `auto_backup.rs:599`) et les tests de `pre_upgrade_backup` sont
   verts sans qu'une assertion soit changée, hors les six sites de compilation. Toute assertion modifiée est nommée au Dev Agent Record, avec sa raison.
4. **Wise : comportement inchangé, prouvé.** Les tests de `zip_read.rs` et `wise_import_e2e` sont verts **sans
   changement d'assertion**. Les refus `UNSAFE_PATH`, `ENCRYPTED`, `UNSUPPORTED_COMPRESSION`, `TOO_MANY_ENTRIES`,
   `TOO_LARGE`, `NO_CSV`, `UNREADABLE`, la lecture bornée, l'ordre des contrôles et le partage du budget sont ceux
   d'aujourd'hui, **chemin absolu compris** (D13 : garde élargie par `name.starts_with('/')`, `"//x.csv"` ajouté au
   test des chemins dangereux). Deux tests neufs dans `zip_read.rs` :
   - (a) **noms en double** : `ZipWriter` refuse un doublon à l'écriture (`InvalidArchive("Duplicate filename")`), la
     fixture se **forge** : écrire `a.csv` et `b.csv` de même longueur, puis remplacer les octets `b.csv` par `a.csv`
     dans tous les en-têtes, local et central (même technique que l'helper `patch()` du module). Résultat attendu,
     mesuré à la validation : `len() == 1`, `has_duplicate_names() == true`, et la lecture rend le contenu de la
     **seconde** entrée. Le test fige ce contenu retenu et `ignored` (D10) ;
   - (b) **nom non ASCII** : une entrée `relevé_é.csv` est retenue sous son nom exact, **en deux variantes** : avec le
     drapeau UTF-8, et avec le drapeau effacé (`patch_u16(6, 8, 0)` aux offsets des drapeaux, local et central). Seule
     la seconde établit le changement annoncé aux Notes de version (D4) : en 2.6.1, la première se lisait déjà juste.

   Le cas de l'en-tête menteur (changement 6) est relevé au Dev Agent Record : la raison obtenue sous zip 9.
5. **Compatibilité des sauvegardes déjà écrites (domaine P1).**
   - (a) `scripts/recette-montee.sh --image gcorbaz/kesh:0.24.0 --binaire <binaire de la story> --static
     frontend/build --migrations-attendues 0 --import --port-api <port> --port-base <port>` est **vert**, phases 1 à
     6. `--port-api` et `--port-base` sont **obligatoires** (`recette-montee.sh:142-146`, sinon code 2) ; `--import`
     consomme aussi `--port-base + 1`, à garder libre ; `--diff-attendu` est facultatif et sans objet avec 0
     migration. Le `.keshbackup` écrit par la 0.24.0 (zip 2.6.1) s'importe dans le binaire de la story (zip 9),
     pièces comprises (phase 5). Le verdict final et le dossier `/tmp/…` vont au Dev Agent Record, avec le journal
     sous `kesh-gate-logs/e93/`. Le binaire est celui de dev, alors que la production est `--release`
     (`Dockerfile:13`) : le format ne diffère pas, et le Dev Agent Record l'écrit en une ligne (ou la phase 5 se
     rejoue une fois avec un binaire `--release`).
   - (b) La fixture de D5 est versionnée, avec son empreinte au Dev Agent Record. Les tests D6 (a) et (b) sont verts.
     **Mutation** : un octet altéré dans une pièce de la fixture (copie en mémoire, dans le test) fait rougir (a) ;
     une seconde mutation, dans une **table NDJSON** (entrée *Deflated*, qui exerce le chemin d'inflation de zip 9),
     le fait aussi rougir (la pièce est *Stored* : sa mutation ne prouve que CRC et SHA). Sans ces preuves, le test
     pourrait passer à vide. `ac10_la_sauvegarde_de_la_0_14_0_est_refusee` reste intact : on n'y vérifie aucun
     message, car la fixture 0.24.0 (D6 a et b) prouve déjà que zip 9 lit une archive écrite par zip 2.6.1, et une
     archive de zip 2.4.2 vient de la 0.14.0, hors de la fenêtre de montée. Le Dev Agent Record écrit que **tous les
     tags de v0.17.6 à v0.24.0** (fenêtre des six derniers mois) portent zip 2.6.1 (relevé sur le `Cargo.lock` de
     chaque tag), donc que la fixture 0.24.0 représente le parc. `ac10` ne distingue pas un refus de structure d'un
     conteneur illisible (`import.rs:191`, même code) : perte de témoin assumée, consignée au Dev Agent Record.
   - (c) **Retour arrière** (D7), à la main, sur la même installation jetable : un `.keshbackup` exporté par le
     binaire de la story (zip 9) est importé par `POST /api/v1/admin/full-import` dans une installation **neuve** de
     l'image `gcorbaz/kesh:0.24.0` → `200`. Les commandes et le résultat vont au Dev Agent Record.
6. **KF-064 revue** (D9). Les trois relevés (i), (ii) et (iii) sont au Dev Agent Record, avec un verdict : résolue
   (cause et preuve), ou toujours ouverte (cause connue ou non). La proposition de commentaire ou de fermeture de
   #1488 est rédigée pour l'orchestrateur.
7. **Aucun contrôle sur les octets des archives.** Le grep
   `grep -rnE 'sha256|Sha256|digest' crates/kesh-api/src crates/kesh-api/tests | grep -iE 'zip|keshbackup|archive'`
   est relu ligne à ligne. Chaque site est classé « porte sur un contenu décompressé » ou « porte sur les octets de
   l'archive ». Tout site de la seconde sorte est révisé ou justifié au Dev Agent Record. L'**export de
   souveraineté** reste lisible par `unzip` et `jq`, comme le décrit le manuel d'administration
   (`admin-manual.tex:1959-1966`). La preuve : le test unitaire de `build_zip` et le parcours E2E
   `export-global.spec.ts`, plus un `unzip -t` d'un export réel de l'installation jetable, au Dev Agent Record.
8. **Documentation.** `docs/api-external.md:1249` : une phrase si le changement 6 se confirme (un en-tête qui
   annonce une taille fausse peut être refusé `UNREADABLE`), et la correction de « la seconde est ignorée » en
   « seule la dernière est lue », pour deux entrées dont les octets de nom sont identiques (contenus éventuellement différents) (D10, confirmée : l'AC 4 (a) la
   dément). `docs/api-external.md:1250` (nom absolu refusé) est relue contre le code après D13 et reste juste. Il n'y a **aucun changement au manuel** (aucune règle visible ne change ; vérifié par
   `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | grep -o '.\{80\}même nom.\{120\}'` et par la
   même recherche sur `admin-manual`). Les commentaires de D12 sont à jour. La section **Notes de version** de cette
   fiche est remplie.
9. **`deny.toml`** (D8, préalable levé : v0.24.1 dans la base, après `cargo update -p zip`). Les six exceptions zip et leur commentaire sont retirés.
   `cargo-deny --locked check advisories` ne rend aucun `advisory-not-detected` pour zip et aucune erreur sur zip ni
   sur ses dépendances. La sortie est au Dev Agent Record, avec la version de cargo-deny : la CI emploie la 0.22.0,
   la station avait la 0.19.8 le 2026-12-05.
10. **Gates.** Avant le push final : le **gate complet** (base remise à zéro d'abord ; `scripts/gate-ci.sh` ou les
    quatre commandes de la CI) et l'**E2E complet** au dernier commit de code, avec le montage de
    `docs/testing.md`. « Vert » signifie : seulement les échecs attendus, jugés fichier par fichier. Doivent être
    **verts, nommément** : `backup-restore-new-install.spec.ts` (export puis import sur une installation neuve),
    `backup-schedule.spec.ts`, `export-global.spec.ts`, `wise-import.spec.ts`. Le gate ciblé entre deux passes de
    revue suit CLAUDE.md, mais **un patch de `admin_backup/` ou de `zip_read.rs` appelle le gate complet** : c'est le
    domaine P1, comme l'exception `kesh-db`.

## Tasks / Subtasks

- [x] **T0 — Préalables** (AC 9, 10)
  - [x] T0.1 Relire #790, #1488, le fichier d'epic et cette fiche. **Ordre** : la reprise de `main` (v0.24.1) par
        l'epic est **faite** (`53d3730a2`) et la story l'a reprise ; seulement ensuite `cargo update -p zip` (T1.1),
        l'AC 1 se mesurerait sinon contre une base sans les 34 lignes de `lettre`. Le noter.
  - [x] T0.2 Ouvrir `kesh-gate-logs/e93/93-1/` pour les journaux. La copie d'essai `kesh-gate-logs/e93/zip9-essai/`
        peut servir de référence ; elle **n'est pas** la base du travail.
- [x] **T1 — Montée et compilation** (AC 1, 2)
  - [x] T1.1 `Cargo.toml` (D1), `cargo update -p zip`, relevé du diff du verrou et de `cargo tree -e features -i zip`
        et `-i flate2`. Commit.
  - [x] T1.2 Les huit sites (D3) et les commentaires (D12) ; fmt, build, clippy. Commit.
- [x] **T2 — Wise** (AC 4)
  - [x] T2.0 D13 : `|| name.starts_with('/')` à la garde de `zip_read.rs:167`, `"//x.csv"` au test des chemins
        dangereux ; doc-comment de `zip_read.rs:135-138` mis à jour (D12, D13) ; l'écart de zip 9 au Dev Agent
        Record.
  - [x] T2.1 Tests neufs (a) noms en double (archive forgée, D10) et (b) nom non ASCII (deux variantes, drapeau posé
        et effacé) dans `zip_read.rs` ; relevé de l'en-tête menteur.
  - [x] T2.2 `cargo nextest run -E 'binary(kesh_api) | binary(wise_import_e2e)'` ; commit.
- [x] **T3 — Sauvegarde courante** (AC 3, 7)
  - [x] T3.1 Les binaires `admin_backup_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`,
        `admin_auto_backup_e2e`, `exports_global_e2e` et les tests de `pre_upgrade_backup`.
  - [x] T3.2 Le grep de l'AC 7, classé au Dev Agent Record. Commit.
- [x] **T4 — Sauvegarde de la 0.24.0** (AC 5)
  - [x] T4.1 `cargo build -p kesh-api` et `npm --prefix frontend run build`, puis la recette de l'AC 5 (a) sous
        `scripts/mem-guard.sh` et le verrou de gate. Journal sous `kesh-gate-logs/e93/93-1/`.
  - [x] T4.2 Prendre le `.keshbackup` de la phase 1 dans le dossier `/tmp/…` de la recette. Contrôle du contenu
        synthétique et de la taille (D5), empreinte, copie en fixture. Commit.
  - [x] T4.3 Tests D6 (a), avec sa mutation, et (b). Commit.
  - [x] T4.4 Retour arrière, à la main (AC 5 (c)). Arrêt et retrait des conteneurs jetables ensuite.
- [x] **T5 — KF-064** (AC 6) : les relevés (i), (ii), (iii) ; le verdict ; la proposition pour #1488.
- [x] **T6 — `deny.toml`** (AC 9) : préalable levé ; après T1.1, retirer les six exceptions. Commit.
- [x] **T7 — Documentation** (AC 8) : `docs/api-external.md:1249` (« seule la dernière est lue », octets de nom identiques (contenus éventuellement différents) ;
      en-tête menteur), relecture de `:1250` et de la phrase du manuel (D13), les Notes de version. Commit.
- [ ] **T8 — Gates** (AC 10) : base remise à zéro, gate complet, E2E complet ; résultats au Dev Agent Record ;
      commit ; push de `story/93-1-zip-9`.

## Dev Notes

### Ce qui doit rester vrai

- **L'import valide tout avant d'écrire** (`import.rs:1-23`) : manifeste borné, inventaire des noms, empreintes,
  pièces, cohérence. L'ordre ne change pas. Le nouveau refus « nom d'entrée illisible » prend place à l'étape (2),
  avant toute lecture de table.
- **La lecture bornée** (`zip_read::read_bounded`, `take(max + 1)`) reste la seule voie de lecture d'une entrée, pour
  la sauvegarde comme pour Wise. Ne pas la remplacer par une API de zip 9, même bornée par la taille déclarée
  (`ExtractOptions::with_size_limit` porte sur la taille **déclarée**, ce que la story 39-11e refuse).
- **`by_index_raw` avant `by_index`** dans `zip_read.rs` : métadonnées sans décompression, pour dire `ENCRYPTED` ou
  `UNSUPPORTED_COMPRESSION` et non « illisible ». À garder : zip 9 permet en plus `get_metadata()` sur une méthode non
  gérée, mais on n'en a pas besoin.
- **L'écriture atomique** de la sauvegarde automatique (`.partial`, `disk_full`, rétention) n'est pas touchée.
- **`ZipArchive` sur `Cursor<&[u8]>`** (Wise) et sur `R: Read + Seek` (sauvegarde) : rien à changer.

### Pièges

- **Ne pas changer les fonctions de zip** pour « faire compiler » : `aes-crypto` réactiverait le code visé par
  RUSTSEC-2026-0545 et changerait le sens de `encrypted()`.
- **Mutation restaurée, binaire périmé** : après une mutation de test faite par `cp` ou `mv`, toucher le fichier
  avant de relancer, sinon cargo garde le binaire muté.
- **La recette de montée** écrit sous `/tmp` et ne l'efface pas : relever le dossier, puis le retirer à la fin de la
  story (rien de réel n'y est).
- **Ne jamais employer** les sauvegardes réelles de `~/kesh/` ni celles du NAS, pas même en lecture, pour ces preuves.
  La fixture vient de l'installation jetable seulement.
- **Le `.keshbackup` est un secret** (`import.rs:25`) : ne jamais journaliser son contenu. La fixture versionnée est
  synthétique (D5).

### Testing

- Gate ciblé : `cargo nextest run -E 'binary(kesh_api) | binary(admin_backup_e2e) | binary(admin_full_import_e2e) |
  binary(admin_full_export_e2e) | binary(admin_auto_backup_e2e) | binary(exports_global_e2e) |
  binary(wise_import_e2e)'`.
- KF-064 (ii) : `cargo test -p kesh-api --test admin_auto_backup_e2e -- --test-threads=1 disque_sature` en boucle
  (vingt fois), sous `mem-guard`.
- Gate complet et E2E complet : AC 10. Seul le gate complet voit le défaut de `Cargo.lock` mal régénéré.

### Notes d'intégration (pour la release v0.25.0)

- `Cargo.lock` se régénère après la fusion. Vérifier ensuite que `zip` y reste en 9.x et qu'aucun autre crate ne
  ramène zip 2.
- Si un autre epic de la v0.25.0 ajoute une table à l'inventaire, le test D6 (b) se convertit sur le modèle
  d'`ac10_la_sauvegarde_de_la_0_14_0_est_refusee`. Le test D6 (a) reste tel quel.
- La v0.24.1 est reprise par l'epic (`53d3730a2`) : les six exceptions zip de `deny.toml` sortent dans la story (D8,
  AC 9), non à l'intégration.

### Recoupements

- Epic 79 (79-2a, 79-2b) : `routes/{admin,backup_schedule}.rs` et le manuel d'administration. Même domaine, autres
  fichiers. Le second arrivé résout.
- Epic 93-2 (montées semver) : `Cargo.lock` commun. 93-1 et 93-2 ne doivent pas faire leur `cargo update` dans le
  même commit.

### References

- `crates/kesh-api/src/zip_read.rs` (story 39-11e) ; `crates/kesh-api/src/admin_backup/{export,import}.rs`
  (stories 17-3a, 17-3c, 31-1a) ; `crates/kesh-api/src/exports/global.rs` (story 9-2b) ;
  `crates/kesh-api/src/pre_upgrade_backup/tests.rs` (`inventaire_de_depart`, C-v0174m-17).
- `crates/kesh-api/tests/admin_full_export_e2e.rs:510-535` et `admin_full_import_e2e.rs:3689-3692`, `:3960-4005`
  (précédent de la fixture 0.14.0) ; `admin_auto_backup_e2e.rs:55-70`, `:755-817`, `:900-930` (KF-063 et KF-064).
- `scripts/recette-montee.sh` (phases 1 à 6, `--import`) ; `docs/testing.md` ; `docs/ci.md` § *Audit des
  dépendances* (sur `main`, v0.24.1).
- Amont : `~/.cargo/registry/src/*/zip-9.9.0/` (`CHANGELOG.md`, `src/types.rs:143`, `src/read/zipfile.rs:97-131`,
  `src/read/zip_archive.rs:377`, `:553`, `:709-760`, `src/write.rs:959`, `src/write/options.rs:841`).
- Essai : `kesh-gate-logs/e93/zip9-check.txt`, `zip9-check-2.txt`, `zip9-check-3.txt`, `zip9-deny.txt`.

## Notes de version

**Sécurité.** La bibliothèque qui lit et écrit les archives (sauvegardes
`.keshbackup`, export de souveraineté, zip des relevés Wise) passe à sa version 9.9, qui n'est plus visée par
les six avis de sécurité de l'ancienne version. Les sauvegardes écrites par
les versions de 0.17.6 à 0.24.x s'importent comme avant (toutes écrites par la même version de zip ; attesté par
une sauvegarde de la 0.24.0). Un zip de Wise dont l'en-tête annonce une taille trop petite
est désormais refusé `UNREADABLE` et non plus `TOO_LARGE` (même refus `422 WISE_ZIP_INVALID`, autre `reason`). Un nom de fichier accentué dans un zip de Wise se lit désormais
juste, même quand l'outil de compression n'a pas posé le drapeau UTF-8.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (`bmad-dev-story`, 2026-12-05), worktree `kesh-93-1`, branche `story/93-1-zip-9`.

### Debug Log References

Journaux sous `kesh-gate-logs/e93/93-1/` (hors dépôt) : `t1-cargo-update.txt`, `t1-cargo-tree.txt`,
`t1-build-clippy.txt`, `t2-0-rouge.txt`, `t2-0-vert.txt`, `t2-1.txt`, `t2-1-mutation-a.txt`, `sonde-zip/resultat.txt`,
`t2-2.txt`, `t3-1.txt`, `t3-2-grep-ac7.txt`, `t4-1-recette.txt`, `t4-tags-zip.txt`, `t4-3-a.txt`, `t4-3-b.txt`,
`t4-3-mutations.txt`, `t4-3-causes-1.txt`, `t4-4-retour.txt` (script `retour/retour.sh`), `t6-deny.txt`,
`kf064-i-relevé.md`, `kf064-ii.txt`, `kf064-iii.txt`, `t8-clippy-final.txt`.

### Completion Notes List

**T0.** La base porte la v0.24.1 (`git merge-base --is-ancestor fd5834709 HEAD` vrai) avant `cargo update -p zip`.
`deny.toml` présent.

**AC 1 — Montée.** `zip = { version = "9.9", default-features = false, features = ["deflate"] }`. Verrou : `zip 2.6.1 →
9.9.0`, plus `constant_time_eq 0.6.2`, `nix 0.32.0`, `typed-path 0.13.0`, `zeroize_derive 1.5.0`, moins
`derive_arbitrary 1.5.0` : la liste de l'essai (`git diff Cargo.lock`, 52 + / 20 −), plus deux réaffectations d'arêtes sans changement de version :
`tempfile 3.27.0` passe de `getrandom 0.3.4` à `getrandom 0.4.3` (dépendance de production de `kesh-api`) et
`winapi-util` de `windows-sys 0.48.0` à `0.61.2` (cible Windows seulement) ; raison probable : cargo unifie les versions
dès qu'une nouvelle version entre au verrou. Inoffensif, consigné ici faute d'être dans l'essai. Pas de 9.x plus récente
que 9.9.0 au moment du développement. `cargo tree -e features -i zip` : `deflate`, `_deflate-any`, `deflate-flate2`,
`deflate-flate2-zlib-rs`, `deflate-zopfli`, `flate2` ; ni `aes-crypto`, ni `time`, ni autre méthode.
`cargo tree -e features -i flate2` : `flate2 1.1.10` reçoit `zlib-rs` de zip et `rust_backend` (miniz_oxide) de
`lopdf`/`printpdf` ; les deux fonctions coexistent dans le crate unifié. Le niveau Deflate par défaut reste 6
(`zip-9.9.0/src/write.rs:2365-2382` : `flate2::Compression::default()`).

**AC 2 — Compilation.** Les huit sites adaptés selon D3 (`b3bf18650`). Production : `zip_read.rs` (`name()` en erreur →
`UNREADABLE`, puis `into_owned()`), `admin_backup/import.rs` (`file_names()` collecté en `Result`, erreur →
`invalide("nom d'entrée illisible : …")`, soit `400 INVALID_BACKUP_STRUCTURE`). `grep` des `unwrap()`/`expect(`/
`unreachable!` ajoutés dans `src/` : un seul, `exports/global.rs` dans le module `#[cfg(test)]`. Commentaires de D12 à
jour (`global.rs` l. 98, 649, 657 ; `exports_global_e2e.rs:1298`). `cargo fmt --check`, `cargo build --workspace
--all-targets` et `cargo clippy --workspace --all-targets -- -D warnings` verts (T1.2, `CARGO_BUILD_JOBS=2`, sous
`mem-guard`) ; clippy rejoué à la fin (`t8-clippy-final.txt`).

**AC 3 — Sauvegarde courante.** `admin_backup_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`,
`admin_auto_backup_e2e`, `exports_global_e2e` : **165 passés, 3 ignorés** (le générateur de la fixture 0.14.0, le
diagnostic KF-063, le test de performance de l'export global) ; `pre_upgrade_backup::tests` sont dans `binary(kesh_api)`
(AC 4 ci-dessous, vert). Aucune assertion changée hors les six sites de compilation (`expect("nom")` +
`into_owned()`/`as_ref()`).

**AC 4 — Wise.** D13 en deux temps : test rouge d'abord (`448c50453`) — sous zip 9 sans la garde, l'archive
`bon.csv` + `/x.csv` est acceptée, `/x.csv` rangé dans `ignored` (`unwrap_err() on an Ok value: ExtractedCsv { csvs:
[bon.csv], ignored: ["/x.csv"] }`, `t2-0-rouge.txt`) ; puis la garde `|| name.starts_with('/')` (`ff718a787`), le test
vert sans qu'aucune assertion existante change (`"//x.csv"` ajouté). Écart de zip 9 établi : `enclosed_name()` rend
`Some` pour un nom absolu, comme la validation l'avait mesuré. Doc-comment de `extract_csv_entries` mis à jour.
Tests neufs (`16a924a36`) :
- (a) `deux_entrees_de_meme_nom_seule_la_derniere_est_lue` : archive forgée (`b.csv` → `a.csv`, deux occurrences,
  locale et centrale), `len() == 1`, `has_duplicate_names()`, contenu retenu `second`, `ignored` vide. **Mutation tuée**
  (forge vers `c.csv`, donc pas de doublon) : `left: 2` (`t2-1-mutation-a.txt`).
- (b) `un_nom_non_ascii_est_retenu_avec_ou_sans_drapeau_utf8` : drapeau `0x0800` posé par l'écrivain, puis effacé ;
  `relevé_é.csv` retenu sous son nom exact dans les deux cas. **Preuve qu'il discrimine** : la même archive sans drapeau,
  lue par zip 2.6.1 dans un crate jetable (`sonde-zip/`), donne `relev├⌐_├⌐.csv` ; zip 9.9.0 donne `Ok("relevé_é.csv")`.
- **En-tête menteur** (changement 6) : sous zip 9, la lecture bornée échoue (`File is larger than its declared
  uncompressed size`, 0 octet rendu), donc `UNREADABLE` ; sous zip 2.6.1 elle rendait `max + 1` octets, donc
  `TOO_LARGE` (`sonde-zip/resultat.txt`). Le test existant admet les deux.
Gate ciblé `binary(kesh_api) | binary(wise_import_e2e)` : **908 passés, 6 ignorés** (`t2-2.txt`).

**AC 5 (a) — Recette de montée.** `scripts/recette-montee.sh --image gcorbaz/kesh:0.24.0 --binaire target/debug/kesh-api
--static frontend/build --migrations-attendues 0 --import --port-api 3291 --port-base 3492` (sous `flock` station et
gate, `mem-guard`) : **vert**, code 0 ; phases 1, 2, 4, 5, 6 jouées, phase 3 sautée (aucune migration), import joué,
5 paires de rendus « même dessin ». Dossier `/tmp/kesh-recette.iawIBY` (journal `t4-1-recette.txt`). Le binaire est
celui de dev (la production est `--release`, `Dockerfile:13`) : le format d'archive ne dépend pas du profil.

**AC 5 (b) — Fixture et tests D6.** `crates/kesh-api/tests/fixtures/keshbackup-0.24.0-format2.keshbackup`, écrite par
l'image publiée 0.24.0 en phase 1 de la recette : **65 457 octets**, SHA-256
`146aa65dc4acd6929ebd452eef70b340268fd25579753393bee073d821c2a652`, format 2, 45 tables, 4 pièces (`files/`), 191
lignes. Contenu contrôlé avant le commit (`unzip -l`, manifeste, `users`, `api_keys`, `mcp_sends`,
`mcp_prompt_versions`, `mcp_prompts`, `mcp_keys`, `mcp_server_settings`, `refresh_tokens`, `companies`,
`bank_accounts`, `contacts`) : société « CI Test Company », contacts « Synthetique », IBAN d'exemple déjà présents
dans `scripts/recette-montee.sh`, deux utilisateurs aux mots de passe factices de la recette, jetons de session
expirés, tables de clés vides. L'inventaire littéral, `tests/fixtures/keshbackup-0.24.0-inventaire.txt` (45 lignes,
lu par `include_str!`), est recopié de `TABLES_TO_TRUNCATE` au tag `v0.24.0` (identique au manifeste, et inchangé
depuis) ; il vit hors de `src/` depuis `6d2ecf0d5` (voir AC 10).
- (a) `la_sauvegarde_de_la_0_24_0_se_lit_sous_zip_9` (`import.rs`) : format 2, version 0.24.0, 45 tables, comptes de
  lignes littéraux (total 191), quatre pièces lues, vérifiées puis écrites. `la_sauvegarde_de_la_0_24_0_alteree_est_refusee`
  porte les deux altérations en test. **Mutations tuées** sur le test (a) lui-même (entrée remplacée par la copie
  altérée, `t4-3-mutations.txt`) : table `data/audit_log.ndjson` (*Deflated*) → `lecture data/audit_log.ndjson :
  Invalid checksum` ; pièce `files/3f1e….pdf` (*Stored*) → `Invalid checksum`.
- (b) `la_sauvegarde_de_la_0_24_0_s_importe` (`admin_full_import_e2e.rs`) : `200`, `filesRestored = 4`,
  `filesMissing = 0`, société, 8 factures, 44 lignes d'écriture, quatre PDF sous leur empreinte et leur taille.
- Tous les tags de v0.17.6 à v0.24.0 (treize) portent zip 2.6.1 (`t4-tags-zip.txt`) : la fixture représente le parc.
- `ac10_la_sauvegarde_de_la_0_14_0_est_refusee` intact. Perte de témoin assumée : il ne distingue pas un refus de
  structure d'un conteneur illisible (même code, `import.rs:191`).

**AC 5 (c) — Retour arrière, à la main** (`retour/retour.sh`, installations jetables, `t4-4-retour.txt`) : binaire de la
story sur une base jetable, import de la fixture 0.24.0 (`200`, 4 pièces), export `.keshbackup` par zip 9 (65 707
octets, `unzip -t` sans erreur), puis image `gcorbaz/kesh:0.24.0` (`/health` : `0.24.0`) sur une base **neuve** :
`POST /api/v1/admin/full-import` de cet export → **`200`**, `filesRestored: 4`, `filesMissing: 0`,
`sourceVersion: "0.24.1"`. Conteneurs arrêtés, aucun résidu. (Le mot de passe de l'administrateur restauré est
`admin123`, celui que la recette essaie en second.)

**AC 6 — KF-064** (`kf064-*.txt`).
- (i) Les gates rouges cités par #1488 tournaient tous **sans** l'écrivain de D6 : 38-11d au commit `10277d0e`
  (2026-11-20) et 47-3 à `50a8c906` (2026-11-21 01:34Z) portent l'ancien `Ecrivain::PleinApres` (« `StorageFull` dès que
  plus de n octets ont été écrits », le modèle au cumul de la KF-063), lu dans `admin_auto_backup_e2e.rs` à ces
  commits par l'API GitHub ; `compare fe84ff9ce...` les dit « diverged » (ni l'un ni l'autre ne contient la v0.19.1).
  39-11a et 40-7a sont des gates du 2026-11-20, antérieurs à `fe84ff9ce` (2026-11-21). L'hypothèse de la fiche est
  établie.
- (ii) 20 passages de `cargo test -p kesh-api --test admin_auto_backup_e2e -- --test-threads=1 disque_sature` sous
  zip 9 : **20 sur 20 verts**, aucune panique (`disque_sature_pendant_l_ecriture` et `disque_sature_a_la_fermeture`).
- (iii) `kf063_reproduction_deterministe --ignored --nocapture` sous zip 9 : avec l'ancien écrivain, la panique se
  reproduit à **`zip-9.9.0/src/write.rs:959`** (`assertion failed: file_end >= self.stats.start`) pour les quatre
  limites, `Failed` ; avec l'écrivain de D6, `DiskFull` aux deux limites. Commentaires `admin_auto_backup_e2e.rs:63` et
  `:906` complétés (`aa8b882e1`).
- **Verdict : cause établie par lecture de code (bases antérieures à la v0.19.1, ancien écrivain `PleinApres`), non
  rejouée sur les anciens commits ; 20/20 verts avec l'écrivain actuel ne prouve pas l'absence d'intermittence.**
  Cause : l'ancien modèle de disque plein des branches de contributeur, antérieures à la v0.19.1 ; (i) la lit, (ii) ne
  la prouve pas. En production (`--release`), le `debug_assert!` n'est pas compilé.
- Proposition pour #1488 (à poster par l'orchestrateur, puis fermer) : « Revue faite par la story 93-1 (zip 9.9).
  Les quatre gates rouges tournaient sur des bases qui ne contiennent pas la v0.19.1 (`fe84ff9ce`) : pour 38-11d
  (`10277d0e`) et 47-3 (`50a8c906`, daté d'avant elle), par l'API GitHub (`compare`, résultat « diverged » ; commits de
  contributeur absents du dépôt local) ; seulement daté (2026-11-20, avant `fe84ff9ce`) pour 39-11a et 40-7a : leur `admin_auto_backup_e2e.rs` portait l'ancien modèle de disque
  plein au cumul, celui de la KF-063 (#1261), que la story 48-14 a remplacé. Avec l'écrivain actuel, 20 passages sous
  `cargo test` (un processus par binaire) sont verts, ce qui n'exclut pas une intermittence. La panique ne se reproduit qu'avec l'ancien modèle
  (`kf063_reproduction_deterministe`), à `zip-9.9.0/src/write.rs:959` comme à `zip-2.6.1/src/write.rs:1078`. En
  production, l'image est compilée en `--release`, où ce `debug_assert!` n'existe pas : un disque réellement saturé
  rend un refus, non une panique. Réserve : cause établie par lecture de code (bases antérieures à la v0.19.1, ancien
  écrivain `PleinApres`), non rejouée sur les anciens commits ; 20/20 verts avec l'écrivain actuel ne prouve pas
  l'absence d'intermittence. Fermeture proposée avec cette réserve ; à rouvrir si un gate rougit de nouveau. »
- Remarque : sous zip 9, le `Drop` d'un `ZipWriter` dont la finalisation échoue écrit
  `ZipWriter::drop: failed to finalize archive: Io(Kind(StorageFull))` sur stderr (vu dans (ii)) ; sans effet sur le
  résultat, il apparaîtrait au journal du conteneur sur un disque plein.

**AC 7 — Octets des archives.** Le grep rend 7 sites, tous « porte sur un contenu décompressé » ou hors zip :
`util.rs:210` et `exports/mod.rs:9` (SHA-256 par CSV, décompressé) ; `exports_global_e2e.rs:1018` (compare le SHA du
manifeste au CSV relu) ; `admin_full_import_e2e.rs:5558` (empreinte d'un jeton lu dans le NDJSON) ;
`invoice_frozen_pdf_e2e.rs:1142`, `:1150` (octets d'un PDF figé) ; `configuration_transmise.rs:3477` (`sha256sum -c`
d'un dump gzip, hors zip). Aucun ne porte sur les octets d'une archive. Export de souveraineté : test unitaire de
`build_zip` vert (dans `binary(kesh_api)`), `unzip -t` d'un export réel du binaire de la story sans erreur et
manifeste lu par `jq` (`t4-4-retour.txt`). `export-global.spec.ts` : **non joué en local**, il tourne dans l'E2E
complet d'idefix (AC 10).

**AC 8 — Documentation.** `docs/api-external.md:1249` : « deux entrées dont les octets de nom sont identiques (contenus éventuellement différents) : seule la dernière
est lue », et l'en-tête menteur refusable `UNREADABLE` (`3ee952586`). `:1250` relue : le nom absolu refuse l'archive,
vrai après D13. Manuel : aucun changement ; `pdftotext` des deux manuels : « Kesh n'en lit qu'une, sans le signaler »
et « chemin absolu … est refusé » restent vrais (le zip démesuré reste refusé, sous un autre code pour l'en-tête
menteur, ce que le manuel ne détaille pas). Grep du symptôme `seconde est ignorée` : aucun site restant hors PDF.

**AC 9 — `deny.toml`.** Les six exceptions zip et leur commentaire retirés (`98dbb5100`). `cargo-deny 0.19.8 --locked
check advisories` : `advisories ok`, aucun `advisory-not-detected`, aucune erreur sur zip ni ses dépendances
(`t6-deny.txt`). La CI emploie la 0.22.0 : à lire au job `audit` de la PR. Un `warning[yanked]` sur
`pin-project-lite 0.2.17` existait avant la story (version inchangée dans le verrou), niveau `warn`.

**AC 10 — Gates.** Local, gates ciblés seulement (consigne de l'orchestrateur : pas de gate complet local) : voir
ci-dessus ; base jetable `kesh_93_1`, jamais le conteneur redémarré.
- **Premier run idefix** `20261205-071714-story_93-1-zip-9-tout` (tête `9b3504b64`) : **gate-ci rouge**, 2609 passés,
  1 échec (relevé transmis par l'orchestrateur) : `mcp_gardes_lexicales::envois_lus_par_leurs_lieux`
  (`tests/mcp_gardes_lexicales.rs:2105`, « le nom de la table hors de l'entrée de TABLES_HORS_EXPORT »). Cause :
  l'inventaire littéral de D6 (a), écrit dans `src/admin_backup/import.rs` (`2ca025994`), portait le nom
  `mcp_sends`, que la garde réserve à `exports/global.rs`. Front et E2E de ce run laissés à leur terme.
- **Correctif** `6d2ecf0d5` (proposé par l'orchestrateur, option 1) : l'inventaire passe dans
  `tests/fixtures/keshbackup-0.24.0-inventaire.txt`, une table par ligne, lu par `include_str!` ; toujours littéral et
  figé, la garde inchangée. Le test vérifie en plus ses 45 lignes. Gate ciblé `binary(mcp_gardes_lexicales) |
  (binary(kesh_api) & test(0_24_0))` : **26 passés** (`t9-garde.txt`) ; mutation de la table rejouée sur D6 (a) :
  rouge, `Invalid checksum` (`t9-mutation.txt`) ; `fmt --check` et `clippy --workspace --all-targets -D warnings` verts
  (`t9-clippy.txt`).
- **Second run idefix** : `20261205-082127-story_93-1-zip-9-tout`, lancé par
  `kesh-gate-logs/serveur/gate-distant.sh story/93-1-zip-9 tout` sur la tête `cc58bf367` (dernier code :
  `6d2ecf0d5`) ; **résultat non connu au passage en `review`**, journaux dans
  `kesh-gate-logs/idefix/20261205-082127-story_93-1-zip-9-tout/`. À juger par l'orchestrateur, l'E2E fichier par
  fichier, dont nommément `backup-restore-new-install.spec.ts`, `backup-schedule.spec.ts`, `export-global.spec.ts`
  et `wise-import.spec.ts`.

**Angles morts assumés (D11).** Table NDJSON de 4 Gio ou plus sans `large_file` (refusée d'avance par
`TABLES_MAX_BYTES`) ; erreur de `name()`, inaccessible tant que le repli CP437 existe ; noms codés différemment (CP437
sans drapeau et UTF-8 avec drapeau, même nom décodé) : deux entrées sous zip 9 ; lecture zip64 des pièces de 4 Gio ou plus (écrites avec
`large_file(true)`, `export.rs:396`), sans fixture ni test sous zip 9.

**Doc-comment périmé, laissé.** Doc-comment de `ac10` (l. 3972) périmé : message réel `mcp_sends` ; hors lot texte, laissé.

**Écart de procédure, déclaré.** En T4.3, une restauration de mutation par `git checkout` a effacé les tests D6 (a)
encore non commités ; ils ont été réécrits à l'identique, commités, puis les mutations rejouées (`2ca025994`).

**Signalé, hors périmètre.** `docs/testing.md` attribue aussi « KF-064 » à #1278 (locale `fr_CH`) : deux défauts
portent le même numéro.

### File List

- `Cargo.lock`, `crates/kesh-api/Cargo.toml`, `deny.toml`
- `crates/kesh-api/src/zip_read.rs`, `crates/kesh-api/src/admin_backup/import.rs`, `crates/kesh-api/src/exports/global.rs`
- `crates/kesh-api/tests/admin_full_export_e2e.rs`, `crates/kesh-api/tests/admin_full_import_e2e.rs`,
  `crates/kesh-api/tests/exports_global_e2e.rs`, `crates/kesh-api/tests/admin_auto_backup_e2e.rs`
- `crates/kesh-api/tests/fixtures/keshbackup-0.24.0-format2.keshbackup` (neuf)
- `crates/kesh-api/tests/fixtures/keshbackup-0.24.0-inventaire.txt` (neuf)
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/93-1-zip-2-vers-9.md`

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`), statut `drafted`. Essai de compilation et `cargo deny` sur une copie
  jetable. Validation à faire.
- 2026-12-05 — Validation P1 (Sonnet) 0/1/2/6, remédiée : 1 HIGH, 2 MEDIUM, 6 LOW. HIGH-1 : zip 9 accepte `/x.csv`,
  garde élargie (D13, constat 3 corrigé). MEDIUM-1 : doublons à forger, D10 confirmée (`api-external.md` à corriger).
  MEDIUM-2 : préalable de D8 levé, ordre de T0 écrit. LOW-1 à LOW-6 : site `relire`, message de `ac10`, mutation
  *Deflated*, variante sans drapeau UTF-8, ports de la recette, binaire de dev. Passe 2 à faire.
- 2026-12-05 — P2 (Opus) 0/0/1/3, MEDIUM né de P1 : variante simple (exigence retirée). Le message de `ac10` ne
  se vérifie plus (AC 5 (b)) ; LOW-1 à LOW-3 : doc-comment de `zip_read.rs`, « mêmes octets » et angle mort des
  noms codés différemment (D11), références mises à jour. Passe 3 à faire.
- 2026-12-05 — `bmad-dev-story` (Opus 5.5) : T0 à T7 faits, statut `review`. zip 9.9.0 ; huit sites (D3) ; D13 en test
  rouge puis vert ; deux tests neufs de `zip_read` (mutation tuée, sonde zip 2.6.1) ; fixture 0.24.0 et tests D6 (a)
  (deux mutations tuées) et (b) ; recette de montée verte ; retour arrière à la main vert ; KF-064 : cause établie par
  lecture de code (bases antérieures à la v0.19.1), non rejouée, fermeture proposée avec réserve ; six exceptions de `deny.toml` retirées ; `api-external.md` corrigé. Gates locaux
  ciblés seulement ; gate complet et E2E complet sur idefix (T8).
- 2026-12-05 — Gate-ci du run idefix `20261205-071714` rouge sur `mcp_gardes_lexicales::envois_lus_par_leurs_lieux`
  (le nom `mcp_sends` dans l'inventaire littéral de D6 (a), sous `src/`). Correctif `6d2ecf0d5` : inventaire sorti vers
  `tests/fixtures/keshbackup-0.24.0-inventaire.txt`, garde inchangée ; gate ciblé vert, mutation rejouée rouge.
  Gate distant relancé.
- 2026-12-05 — Revue P1 (Sonnet) 0/0/1/6, remédiée (texte seul).

### Validation — synthèse (2026-12-05)

Tendance par passe (CRITICAL/HIGH/MEDIUM/LOW) : P1 Sonnet 0/1/2/6 → P2 Opus 0/0/1/3 → P3 ciblée Haiku (commit `6b533c79c`) 0/0/0/4. Le MEDIUM de P2 naissait de P1 (premier recyclage) : variante simple retenue par l'orchestrateur (exigence sur `ac10` retirée). Les quatre LOW de P3, purement textuels (D5, forme « mêmes octets », D11 et la phrase du manuel, perte de témoin de `ac10`), sont corrigés par l'orchestrateur et vérifiés par grep, sans passe de plus (règle des LOW textuels). Rapports : `kesh-gate-logs/e93/93-1-validation-P1.md`, `-P2.md`, lentille `93-1-lentille-P3.md`.

- Passe ciblée de revue (Haiku, `576a75dd8`) 0/0/2/2, corrigée par l'orchestrateur (texte seul) : refus Wise `422 WISE_ZIP_INVALID` et non 400 ; plus d'affirmation de non-atteinte des avis sans preuve au code (la note dit seulement que zip 9.9 n'est plus visé) ; « comme avant » attesté ; base des gates 39-11a et 40-7a seulement datée. Passe ciblée suivante (Sonnet).
- Passe ciblée suivante (Sonnet, `87812fe5f`) 0/0/0/2, LOW de texte corrigés par l'orchestrateur sans passe de plus (« ne contiennent pas » au lieu d'« antérieures », source GitHub citée). **Revue close.**

### Clôture (2026-12-05)

Gate complet sur idefix, run `20261205-082127-story_93-1-zip-9-tout`, tête `cc58bf367` (dernier code `6d2ecf0d5`) : gate-ci **7435 passés, 0 échec** ; front vert ; E2E **640 passés, 7 échecs = exactement les sept de la KF-029**. Les commits suivants (`576a75dd8`, `87812fe5f`, `d9e66afe7`) ne touchent que la fiche et `docs/api-external.md` ; `binary(textes_coherents)` vert (44/44) sur `576a75dd8`. Revue de code close (P1 Sonnet 0/0/1/6 → ciblée Haiku 0/0/2/2 → ciblée Sonnet 0/0/0/2, LOW de texte corrigés).
