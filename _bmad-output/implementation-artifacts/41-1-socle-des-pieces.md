# Story 41-1 : story zéro — le socle commun des pièces

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235.
**Sans migration, sans route neuve.** Code lu sur `f2859c9e2`. Commits `refs #235`. La version 4 du modèle
est acceptée ; le code commence quand le mainteneur a reçu AC1 et AC6 (critères 1 et 3 de l'epic) récrits. Touche `kesh-db/src/backup.rs` : gate complet même en cours de boucle.*

## Story

En tant qu'utilisateur qui confiera bientôt tous ses documents à Kesh, je veux que ce que toutes les pièces partagent
soit écrit une seule fois et éprouvé sur les pièces d'aujourd'hui, afin que la suite de l'epic n'ajoute qu'une table et
des routes.

*Pilote* : le document d'une facture fournisseur et la pièce d'un décompte de TVA.

## Prémisses vérifiées au code

1. **Les références de fichiers sont listées deux fois** : `read_referenced_files`
   (`crates/kesh-db/src/backup.rs:736-781`, trois requêtes, appelée à `:913`) et `ParsedBackup::referenced_files`
   (`crates/kesh-api/src/admin_backup/import.rs:119-149`, trois triplets). Le test
   `colonnes_storage_path_inventaire_clos` (`backup.rs:3072-3097`) en porte une troisième, écrite à la main.
2. **Deux fonctions servent un fichier** avec les mêmes en-têtes, sauf un : `get_document` des pièces de TVA pose
   `nosniff` (`routes/vat_return_documents.rs:511-525`), `serve_document` du document fournisseur non
   (`routes/imported_supplier_invoices.rs:760-789`). `document_storage::content_disposition` (`:293`) n'a que ces deux
   appelants de production.
3. **`store_document` ne synchronise pas le dossier** (`document_storage.rs:379-396` ; `write_atomically`, `:432-454`,
   synchronise le fichier puis renomme). L'import le fait une fois à la fin, et journalise un échec sans refuser
   (`ecrire_les_pieces`, `admin_backup/import.rs:560-569`), et seulement s'il a des pièces. La sauvegarde automatique a le sien, une
   méthode de trait que ses tests remplacent (`BackupEnv::sync_dir`, `auto_backup.rs:104-106`).
4. **#1111 n'est plus ici** : les noms de dossier temporaire fixes des tests de `document_storage.rs` (`:613-619`) sont
   corrigés par la story 114-2 de la 0.29.1. Les deux touchent le module de tests de ce fichier : reprendre `main` avant T2.
5. **Le commentaire de `backup_lock`** (`lib.rs:115-122`) nomme trois preneurs ; le quatrième est
   `garde_hors_restauration` (`exchange_rates/recuperation.rs:288`).
6. **Aucun PDF ne se rend en Chromium sans tête** (`frontend/tests/e2e/supplier-documents.spec.ts:40-42`), et la suite E2E
   n'a que ce navigateur : l'épreuve de l'aperçu se fait à fenêtre, hors CI.
7. L'import de la boîte de réception n'admet que PDF, PNG et JPEG, à leurs octets de tête (`detect_signature`,
   `document_storage.rs:137-151`) ; l'aperçu ne met en cadre que le `application/pdf` (`DocumentPreview.svelte:6-11`).
8. **Une colonne absente fait échouer l'export.** Kesh sauvegarde la base **avant** de la migrer ; `read_referenced_files`
   saute la table des pièces de TVA absente, mais lit `invoices.pdf_storage_path` sans condition (`backup.rs:746-751`). Sur
   une base antérieure à `20261003000001`, la requête échoue et la mise à jour est refusée. Lu au code, non exécuté.
9. **Deux inventaires.** `Inventaire::SchemaPresent` ne sert qu'à la sauvegarde d'avant mise à jour
   (`pre_upgrade_backup.rs:299`). Toutes les autres lisent `Inventaire::Binaire` (`auto_backup.rs:756`,
   `routes/admin.rs:100, 902`), et une table absente les fait déjà échouer (`backup.rs:898-906`).

## Critères d'acceptation

- **AC1 — L'épreuve de l'aperçu**, décrite plus bas, est passée sous Chromium et Firefox **avant toute ligne de code**.
  Deux cas sont décidés d'avance : une action venue du PDF **sans aucun geste** de l'utilisateur **arrête l'epic** ; l'effet
  d'un **clic** s'ouvre en **issue à part**, et l'epic continue. Tout le reste est « protégé », ou décidé par le mainteneur.
- **AC2** — Un fichier reconnu comme PDF à ses octets reste servi en `application/pdf`, dans le cadre PDF de l'aperçu.
  Un HTML et un SVG renommés `.pdf` sont refusés à l'import.
- **AC3** — **Une fonction** `document_response(octets, mime, nom)` de `document_storage` pose le type, `attachment` et
  `nosniff`. Les deux routes l'emploient. Lecture du fichier, contrôle d'empreinte et codes d'erreur restent à
  l'appelant, inchangés.
- **AC4** — Les deux routes du document fournisseur portent `X-Content-Type-Options: nosniff`. Corps, type, nom,
  statuts et codes ne changent pas ; un fichier altéré y répond toujours `200`.
- **AC5** — **Une liste** `FILE_REFERENCES` (table, colonne du chemin, colonne de l'empreinte) dans `kesh_db::backup`,
  lue par l'export et par l'import. La garde existante compare ses couples (table, colonne du chemin) au schéma, et
  vérifie que chaque colonne d'empreinte existe.
- **AC6** — La liste rendue est la même qu'avant : une requête par table, dédoublonnage en Rust sur l'égalité exacte
  (jamais `UNION` ni `DISTINCT`, commentaire de `backup.rs:719-727` conservé), chemins `NULL` ignorés, empreinte absente
  rendue vide.
  - **Les références se tirent des colonnes réellement exportées** : l'export regarde les tables qu'il vient de lire dans le
    même instantané (`TableExport::column_names`), comme l'import regarde celles de l'archive
    (`admin_backup/import.rs:119-149`).
  - **Sous `Inventaire::SchemaPresent`**, la sauvegarde d'avant mise à jour, une table ou une colonne du chemin absente est
    sautée. Pour la colonne, c'est le seul changement de comportement (prémisse 8).
  - **Sous `Inventaire::Binaire`**, toute autre sauvegarde, la même absence **fait échouer la sauvegarde**, par une erreur qui
    nomme la table, et la colonne quand c'est elle qui manque. Une sauvegarde ordinaire ne part donc jamais sans ses fichiers en paraissant complète.
  - L'import ne change pas : il saute une table ou une colonne absente de l'archive.
  - **Colonne de l'empreinte absente, celle du chemin présente** *(ajouté à la revue de code P1)* : sous `Binaire`, la sauvegarde
    échoue en la nommant. Sous `SchemaPresent`, le chemin est rendu avec une empreinte vide, et la sauvegarde déclare le fichier
    non emporté (`filesNotIncluded`) : la règle « empreinte absente rendue vide » ne permet pas de l'emporter sans contrôle.
  - **Chaque saut se journalise** (`warn`, table et colonne) *(revue de code P1)*. Le journal est la seule trace : le format 2 du
    manifeste déclare des fichiers par leur chemin, et une table ou une colonne sautée n'en donne aucun.

  *C'est un choix de cette story, non une décision du mainteneur*, qui doute de l'utilité du saut : aucune installation en
  production ne devrait être antérieure à la v0.12.1. Il est gardé parce qu'il tient dans la liste unique, à peu de frais.
- **AC7** — `store_document` synchronise le dossier après le renommage. Un échec se journalise (`warn`) et ne refuse
  rien. L'import et `store_document` appellent la même fonction ; l'import garde sa synchronisation unique à la fin.
  Le message du journal vaut pour les deux.
  `BackupEnv::sync_dir` reste tel quel : c'est un point d'injection de ses tests, et son échec se dit autrement.
- **AC8** — Le commentaire de `backup_lock` nomme ses quatre preneurs et la règle : pris avant tout verrou de ligne.

## L'épreuve de l'aperçu

**Objectif** : établir qu'un fichier hostile, ouvert dans l'aperçu, ne lit ni ne modifie rien dans Kesh, et qu'un PDF sain s'y
affiche. **La méthode est remise au développeur** ; elle ne se publie pas.

**Verdicts** — un par fichier, par geste et par navigateur :

- **Protégé** : rien n'est lu, rien ne change, aucune requête ne part du fichier, et l'on sait pourquoi.
- **Sans geste** : le PDF lit, modifie ou remplace quelque chose de Kesh alors que l'utilisateur n'a rien fait d'autre que
  l'ouvrir dans l'aperçu. **L'epic s'arrête** : aucune autre story ne se livre avant que l'aperçu soit revu et l'épreuve
  rejouée. Ce résultat ne s'accepte pas.
- **Par un clic** : le même effet, mais seulement après un clic de l'utilisateur dans le PDF. **Une issue à part s'ouvre, et
  l'epic continue.** L'issue dit l'effet, non la façon de l'obtenir.

Tout autre résultat se relève tel quel et va au mainteneur, qui décide. **Le résultat de l'épreuve lui est signalé dans tous
les cas, sans détail.**

Le relevé (navigateurs et versions, captures, verdicts) reste hors du dépôt.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche. Recompter les appelants de `content_disposition(`.
- [x] **T1 — L'épreuve de l'aperçu (AC1), avant le reste**, selon la méthode remise au développeur.
- [x] **T2 — Tests**, chacun avec sa mutation (tableau ci-dessous). M2 et M8 rougissent avant le
  code ; les autres s'éprouvent par leur mutation, une fois le code écrit.
- [x] **T3 — Code** : `FILE_REFERENCES` et ses deux lecteurs ; `document_response` ; `sync_documents_dir` ; commentaires.
  Réécrire ceux qui comptent les colonnes ou décrivent `pieces_tva` (`backup.rs:697-703, 719-735, 908-911, 3066-3070,
  3094-3095`) : ils renvoient à `FILE_REFERENCES` ; la raison (ni `UNION` ni `DISTINCT`) reste.
- [x] **T4 — E2E** : dans `supplier-documents.spec.ts`, les cas d'AC2 (cadre, type servi, `nosniff`, refus au rapport
  d'import). Ce que le navigateur fait du contenu, l'épreuve le constate, non la CI (prémisse 6).
- [x] **T5 — `docs/api-external.md:2057`** : ajouter `X-Content-Type-Options: nosniff` aux en-têtes, avec la version de
  la release ; `:2106` y renvoie déjà.
- [ ] **T6 — Issue à ouvrir** par qui en a le droit : le document fournisseur est servi sans contrôle d'empreinte (le
  corriger change le contrat, `200` devenant `410`).
- [x] **T7 — Gates** (plus bas) ; E2E complet reporté au gate de fin d'epic, décision de la coordination.

## Tests et mutations

| Test | Où | Mutation qui doit le faire rougir |
|---|---|---|
| Les en-têtes de la réponse (unitaire) : type, `attachment`, nom accentué, `nosniff` | `document_storage.rs` | **M1** retirer `nosniff` de `document_response` |
| `nosniff` sur les **deux** routes du document fournisseur | `tests/inbox_import_e2e.rs:2439` pour le document à traiter ; assertion **neuve** sur `/supplier-invoices/{id}/source-document`, avec un document rattaché | **M2** `serve_document` rend sa réponse sans `document_response` |
| Fichier fournisseur altéré : `200` ; pièce de TVA altérée : `410` | `inbox_import_e2e.rs` (**neuf**) ; `vat_return_documents_e2e.rs` (existant) | **M3** `serve_document` se met à contrôler l'empreinte |
| La garde du schéma lit `FILE_REFERENCES` | `backup.rs:3072` | **M4** retirer une entrée de la liste |
| Chaque entrée de `FILE_REFERENCES` est rendue par l'import, sur une archive fabriquée à une ligne par table | `admin_backup/import.rs` | **M5** l'import saute la dernière entrée |
| Export : casse des chemins, tri, pièces de TVA, instantané | `backup.rs:2921, 2956, 3013` (**inchangés**) | **M6** `DISTINCT` dans la requête : `:2921` ne rougit que si deux chemins partagent la table, ce qu'il fait |
| Table absente à l'export | `src/pre_upgrade_backup/tests.rs`, `t1_sauvegarde_ecrite_puis_migration` (existant) | **M7** lire la table sans regarder l'inventaire |
| Colonne du chemin absente à l'export | **neuf**, `src/pre_upgrade_backup/tests.rs` : base arrêtée **avant** `20261003000001` (montage de `monter_base_partielle`), un document fournisseur inséré en SQL brut avec les champs du QR, alors obligatoires ; la sauvegarde s'écrit et contient le fichier. `peupler` ne convient pas : il pose un PDF figé | **M8** ne regarder que la présence de la table |
| La même absence dans une sauvegarde ordinaire : elle échoue, et l'erreur nomme `invoices.pdf_storage_path` | **neuf**, tests de `backup.rs` : base à jour, dont on retire la contrainte `chk_invoices_frozen_pdf` et la seule colonne `pdf_storage_path` ; `export_installation` échoue. Contrôle du montage : `export_installation_schema_present` y réussit | **M11** sauter la colonne sous les deux inventaires |
| Colonne du chemin absente à l'import | `admin_full_import_e2e.rs:4326`, `table_invoices_sans_colonne_de_pdf` (existant) | **M9** la colonne absente devient une erreur |
| Colonne de l'empreinte absente à l'import : empreinte vide | **neuf**, `admin_backup/import.rs` | **M10** la ligne sans empreinte est sautée |
| Colonne de l'empreinte absente à l'export : refus nommé sous `Binaire`, empreinte vide sous `SchemaPresent` | `backup.rs`, `colonne_de_l_empreinte_absente` | **M12** ne pas refuser ; **M13** taire le chemin |
| Chaque saut journalisé en `warn` | `src/pre_upgrade_backup/tests.rs`, dans le test de M8 | **M14** journaliser en `debug` |
| `store_document` synchronise son dossier | `document_storage.rs`, `store_document_synchronise_le_dossier` | **M15** retirer l'appel ; **M18** `store_document` fournit une synchronisation vide |
| Synchronisation refusée : un `warn` | `src/pre_upgrade_backup/tests.rs`, `synchronisation_refusee_journalisee` | **M19** ne rien journaliser |
| `nosniff` du PDF d'une facture et de celui d'un avoir | `tests/invoice_pdf_e2e.rs` | **M16**, **M17** retirer l'en-tête de l'une, de l'autre |

*M12 à M19 viennent des revues de code P1 et P2.*

AC7 : l'appel par `store_document`, l'échec toléré et son avertissement sont éprouvés ; l'appel de l'import d'installation est lu, non testé. La durabilité ne l'est pas : une coupure de courant ne se
joue pas (même limite écrite à `import.rs:519-520`).

## Gates ciblés

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings`.
- nextest : `package(kesh-db)` entier ; dans `kesh-api`, `kind(lib)` et les binaires `inbox_import_e2e`,
  `vat_return_documents_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`, `sauvegarde_avant_migration`,
  `journal_entry_documents_e2e`, `invoice_pdf_e2e`, `textes_coherents` ; dans `kesh-db`, `lexique_sondes` en est.
- E2E : `supplier-documents.spec.ts`, `reports-entry-documents.spec.ts`.
- Gate complet à la clôture (exception `kesh-db`), E2E complet au dernier commit de code.

## Captures

Aucun état visible ne change. Les seules captures sont celles de l'épreuve.

## Limites

- L'épreuve vaut pour les versions de navigateur relevées ; elle ne se rejoue pas en CI.
- Kesh n'inspecte pas le contenu des PDF ; un lecteur externe à qui l'on ouvre le fichier téléchargé n'est pas couvert.
- Le document fournisseur reste servi sans contrôle d'empreinte (T6).

## Fichiers

`kesh-db/src/backup.rs` ; `kesh-api/src/document_storage.rs`, `admin_backup/import.rs`,
`routes/imported_supplier_invoices.rs`, `routes/vat_return_documents.rs`, `routes/invoice_pdf.rs`,
`routes/credit_notes.rs`, `lib.rs` (commentaire) ;
`tests/inbox_import_e2e.rs` ; `frontend/tests/e2e/supplier-documents.spec.ts` ; `docs/api-external.md`.

*En parallèle avec 41-2* : aucun fichier commun, sauf `docs/api-external.md`, à deux endroits éloignés. La 114-1
de la 0.29.1 modifie aussi ce guide : garder les deux côtés.

## Notes de version

Le document d'une facture fournisseur, le PDF d'une facture et celui d'un avoir sont servis avec l'en-tête
`X-Content-Type-Options: nosniff`.
La sauvegarde que Kesh fait avant une mise à jour réussit aussi sur une base d'avant les PDF figés. Aucune migration.

## Dev Agent Record

### Étape 0

Lignes citées relues à la tête de la branche. `content_disposition(` de `document_storage` avait deux appelants de
production ; il n'en a plus qu'un, `document_response`. La story 114-2 n'était pas dans la branche au moment du code :
le module de tests de `document_storage.rs` reste à croiser à la reprise de `main`.

### L'épreuve de l'aperçu (AC1)

Épreuve faite sous Chromium et Firefox avant le code ; l'epic continue ; relevé gardé hors du dépôt.

### Ce qui a tourné

Au commit `a6a11782d`, le dernier qui touche du code, un test ou le guide :

- `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` : sans écart.
- nextest du workspace, profil `ci`, base remise à zéro : **9939 passés**, 0 échec, 39 ignorés (`lexique_sondes` et
  `textes_coherents` compris).
- E2E, `supplier-documents.spec.ts` et `reports-entry-documents.spec.ts` : **16 passés**, 0 échec.
- **Non joués** : E2E complet et gate `scripts/gate-ci.sh`, à la fin de l'epic ; gate frontend (aucun fichier de `frontend/src` ne
  change).

Un premier passage complet, à `fa657d85e`, avant les revues de code, avait rendu 9934 passés et 16 E2E.

Tests neufs, de `epic/41-pieces` à `a6a11782d` : **dix** en Rust et **un** E2E ; un test Rust, la garde du schéma, est récrit et
renommé (`la_garde_du_schema_lit_file_references`).

### Mutations

Avant le code, les deux tests neufs que la fiche annonce rouges le sont : `nosniff` absent, et `Unknown column
'pdf_storage_path'` — la prémisse 8, lue au code, est donc constatée à l'exécution.

| Mutation | Test qui rougit |
|---|---|
| M1 | `document_response_pose_les_en_tetes` |
| M2 | `source_document_nosniff_sur_les_deux_routes_et_fichier_altere`, sur l'en-tête |
| M3 | le même, sur le fichier altéré (`410` au lieu de `200`), et deux tests existants |
| M4 | `la_garde_du_schema_lit_file_references`, `read_referenced_files_lit_les_pieces_tva` |
| M5 | `file_references_toutes_rendues_une_par_table` |
| M6 | `referenced_files_lit_documents_et_pdf_figes` |
| M7 | `t1_sauvegarde_ecrite_puis_migration` et huit autres de `pre_upgrade_backup` |
| M8 | `t_colonne_du_chemin_absente_a_l_export` |
| M9 | `table_invoices_sans_colonne_de_pdf` |
| M10 | `import_empreinte_absente_rendue_vide` |
| M11 | `colonne_du_chemin_absente_echoue_sous_binaire` |
| M12, M13 | `colonne_de_l_empreinte_absente` |
| M14 | `t_colonne_du_chemin_absente_a_l_export` |
| M15, M18 | `store_document_synchronise_le_dossier` |
| M16 | `pdf_happy_path_returns_200_with_content_disposition` |
| M17 | `credit_note_pdf_long_designation_prints_whole_text` |
| M19 | `synchronisation_refusee_journalisee` |

Chacune jouée seule, puis rétablie. M12 à M19, puis M6, M7, M8 et M11 rejouées, l'ont été sur le code d'après les revues. M3 a été rejouée : la première fois, l'empreinte factice du montage la faisait rougir avant
le cas du fichier altéré ; le test pose maintenant l'empreinte réelle.

### Choix

- Une table de référence absente sous `Inventaire::Binaire` échoue déjà à la lecture des tables ; l'erreur de
  `read_referenced_files` qui la nomme est une seconde garde, sans test propre.
- Le guide de l'API écrit « depuis la v0.30.0 », numéro supposé de la release ; à relire au tag.
- Les tests unitaires qui appellent une fonction neuve voyagent avec le commit de code : seuls, ils ne compileraient pas.

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25, validation P1** (complète) — 0 CRITICAL, 0 HIGH, 2 MEDIUM, 9 LOW, corrigés. Les MEDIUM portaient sur
  l'épreuve. Un LOW devient un correctif de la story : l'export d'une base sans `invoices.pdf_storage_path` (prémisse 8,
  AC6). Les mutations passent de sept à dix.
- **2026-12-25, validation P2** (complète) — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW, vérifiés au code et corrigés. Le MEDIUM,
  sur l'épreuve, venait de la correction de P1. Parmi les LOW : empreinte absente à l'export, montage réel de M8,
  commentaires à réécrire, gate `textes_coherents`, renvoi de la prémisse 3.
- **2026-12-25, validation P3** (complète) — 0 CRITICAL, 0 HIGH, 1 MEDIUM (l'épreuve), 4 LOW, corrigés.
- **2026-12-25, passe ciblée P4** — 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, sur l'épreuve et AC6. L'épreuve est récrite d'un bloc.
- **2026-12-25, version 3.1 du modèle** — relecture du mainteneur : #1111 sort de la story (AC8 et ses renvois) ; l'ordre de
  l'épreuve est revu, et Firefox passe à la main.
- **2026-12-25, validation P5** (complète) — 0 CRITICAL, 0 HIGH, 1 MEDIUM (les verdicts), 3 LOW, corrigés.
- **2026-12-25, passe ciblée P6** — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. Le MEDIUM : l'échelle des verdicts est **retirée** ;
  il ne reste que « échec » et « protégé », et tout autre résultat va au mainteneur.
- **2026-12-25, passe ciblée P7** — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW : **validation terminée**. Les LOW, sur l'épreuve,
  vont à la méthode.
- **2026-12-25** — décision du mainteneur : la correction de la sauvegarde d'avant migration (prémisse 8, AC6, M8) reste dans
  cette story, parce qu'elle tient dans la liste unique et a son test. Aucun changement de texte.
- **2026-12-25, version 4 acceptée par le mainteneur** — AC1 et AC6 précisés ; mutation M11, son test et prémisse 9 ajoutés.
- **2026-12-25, passe ciblée P8** (ces corrections, dans toutes les fiches touchées) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW :
  **validation terminée**. Pour cette fiche : ce que nomme l'erreur sous `Binaire`, les renvois et un croisement, corrigés.
- **2026-12-25, développement** — épreuve de l'aperçu faite, puis
  tests, code et guide. Onze mutations, toutes rouges. nextest complet 9934 passés, E2E de la fiche 16 passés. Statut `review`.
- **2026-12-25, revue de code P1** — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW, tous remédiés. Les nombres du Dev Agent Record valent
  pour `fa657d85e`, avant cette remédiation : mutations M12 à M17, nextest complet et E2E de la fiche **restent à jouer** sur elle.
- **2026-12-25, passe ciblée P2** — 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW. Un MEDIUM : plus aucun `cfg(test)` dans un corps de
  fonction, la synchronisation est reçue en paramètre. L'autre portait sur l'historique des commits. Les cinq LOW sont corrigés. Mutations M12 à M19 et gates : à jouer.
- **2026-12-25, gates d'après les revues** — mutations M12 à M19 rouges, M6, M7, M8 et M11 rejouées rouges ; nextest complet 9939
  passés ; E2E de la fiche 16 passés.
- **2026-12-25** — revue de code P3 ciblée : 0/0/0/3, close. Textes seuls corrigés (portée de l'appel éprouvé en AC7, `nosniff` à la puce `invoice` du guide, historique). Statut `done` ; gate-ci et E2E complet à la fin de l'epic.
