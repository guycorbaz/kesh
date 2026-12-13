# Correctif : le fichier de la sauvegarde complète porte l'entreprise, la date et l'heure (#1847)

Status: done

*Fiche rédigée le 2026-12-12, branche `fix/1847-nom-sauvegarde`, partie de `origin/main` (v0.26.1, `550077842`).
Correctif hors epic, **non urgent** : il ne passe pas par `hotfix/` et va à la prochaine release planifiée
(v0.27.0). **Aucune migration.** Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847), P3 (changement de
comportement visible, sans effet sur les comptes). Défaut constaté en production par Guy le 2026-12-12 : ses deux
installations produisent le même nom de fichier le même jour.*

## Intention

La sauvegarde complète téléchargée (`GET /api/v1/admin/full-export`, bouton « Exporter toute l'installation ») se
nomme `kesh-installation-AAAA-MM-JJ.keshbackup`. Deux installations, ou deux sauvegardes le même jour, donnent le
même nom : le navigateur renomme (« (1) ») et rien ne dit de quelle entreprise vient l'archive.

**Décision du Project Lead (Guy), du 2026-12-02, confirmée le 2026-12-12** : le nom devient

`kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`

- `<société>` : le nom de la société de l'installation (Kesh est mono-société, voir Q1) réduit à un jeton sûr pour
  un nom de fichier (lettres a à z minuscules, chiffres et tirets), repli sur `installation` si le nom est vide,
  inutilisable ou illisible ;
- date et heure **de Zurich**, comme la date actuelle (#929) ;
- `Content-Disposition` toujours construit par `build_content_disposition`.

**Cette décision remplace celle du 2026-10-31** (heure en temps universel suffixée `Z`, compacte, à la manière des
sauvegardes automatiques : `kesh-installation-20261031T140532Z.keshbackup`), citée dans un commentaire de #1847 et
dans #848 (fermée en doublon). Elle est postérieure, et le Project Lead l'a reconfirmée : il n'y a **pas** de format
à concilier, `HHMM` de Zurich l'emporte. Le manuel et les tests ne doivent donc plus mentionner le format `…Z`
pour ce fichier.

## Prémisses vérifiées au code (`origin/main` `550077842`)

- **Le site du nom** : `crates/kesh-api/src/routes/admin.rs:97-101`, dans `full_export` :
  `format!("kesh-installation-{}.keshbackup", state.horloge.aujourd_hui().format("%Y-%m-%d"))`, puis
  `crate::util::build_content_disposition(&filename, "fr-CH")` (`:102`).
- **L'horloge** : `state.horloge` est un `Arc<dyn Horloge>` ; `Horloge::maintenant()` rend un `DateTime<Utc>`
  (`crates/kesh-core/src/horloge.rs:35`), `aujourd_hui()` le jour de Zurich. **`kesh_core::horloge::heure_suisse(instant)`**
  (`horloge.rs:75`) rend l'heure de Zurich avec son décalage, et `heure_suisse(t).date_naive() == jour_suisse(t)` :
  date et heure se lisent d'**un seul instant**, sans risque qu'un changement de minute ou de jour tombe entre deux
  lectures. À employer : `heure_suisse(state.horloge.maintenant())`, formaté `%Y-%m-%d-%H%M`.
- **La réduction en jeton existe déjà** : `crate::util::slugify(input, fallback)` (`crates/kesh-api/src/util.rs:39`,
  `pub(crate)`, = `slugify_max(input, fallback, 20)`), utilisée par les exports de rapports, l'export global
  (`exports.rs:137`) et le journal d'audit (`audit_log.rs:426`). Pipeline lu au code (`util.rs:59-107`) : minuscules ;
  une **liste fermée** d'accents usuels ramenés à leur lettre (`strip_diacritics_char` : à á â ã ä å, ç, è é ê ë,
  ì í î ï, ñ, ò ó ô õ ö, ù ú û ü, ý ÿ) ; tout autre caractère hors `[a-z0-9-]` devient `-` (donc `ß`, `æ`, `œ`, `ø`
  aussi : « Großmann » → `gro-mann`, « Œuvre » → `-uvre`) ; tirets répétés fusionnés ; **coupé à 20 caractères** ;
  tirets finaux retirés (jamais le tiret initial) ; `fallback` si le résultat est vide (un nom fait de chiffres seuls
  n'est donc **pas** remplacé : « 2024 » → `2024`). **À réutiliser** (DRY), appelée avec le repli `"installation"`. Aucune nouvelle fonction de slug, aucun déplacement vers
  `kesh-core`.
- **L'encodage du nom** : `build_content_disposition` (`util.rs:120`) écrit `filename="…"` (repli ASCII) et
  `filename*=UTF-8'fr-CH'…` (RFC 5987, `percent_encode_filename`). Le nom nouveau est **entièrement ASCII**
  (`[a-z0-9-.]`) : il traverse l'encodage sans transformation. `build_content_disposition` ne refuse aucun nom de cette forme : son seul
  échec possible est un caractère de contrôle (`HeaderValue::from_str`, `util.rs:129-130`), absent d'un nom
  `[a-z0-9-.]` ; son repli ASCII remplace par `_` le non-ASCII, `"` et `\` (`ascii_fallback_filename`, `util.rs:134-145`), ce que le nom neuf
  n'a pas à subir.
- **D'où vient le nom de l'entreprise** : table `companies`, colonne `name`. **Kesh est mono-société** (glossaire du
  manuel utilisateur, `annexes.tex:35` : « Un Kesh et sa base de données, qui portent une seule société » ; aucune route
  ne crée de seconde société, `companies::create` n'étant appelé que par `kesh-seed/src/pieges.rs:362` ; les sociétés réelles naissent de
  `companies::insert_stub` (`onboarding.rs:1691`, `bootstrap.rs:450`, `kesh-seed/src/lib.rs:605`) puis de
  l'assistant : un seul stub, rattaché par `reattach_orphan_principals`). Le nom est
  celui de la société de l'installation, lue par `companies::find_by_id(&state.pool, current_user.company_id)`
  (`company_id` du jeton, comme `exports.rs:61`). `full_export` ne lit aujourd'hui aucune société : c'est une lecture
  **nouvelle**, une requête sur la clé primaire. **Elle ne passe pas par `get_company_for`**
  (`helpers.rs:104-124`), qui lève `AppError::Internal` quand le `company_id` du jeton est orphelin (cas #528) :
  voir la décision 3.
- **Les tests qui attendent le nom actuel** : côté Rust,
  `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1466` (`filename="kesh-installation-2026-01-01.keshbackup"`, à
  00 h 30 le 1er janvier de Zurich : ce test **distingue Zurich d'UTC**, qui donnerait `2025-12-31-2330`), et
  `crates/kesh-api/tests/admin_full_export_e2e.rs:213-221`, qui lit le `Content-Disposition` de `full-export` mais
  n'asserte que `cd.contains(".keshbackup")` (site 14) ; côté
  frontend, `admin-backup.api.test.ts:40` (un en-tête simulé : la fonction `parseContentDispositionFilename` rend ce
  qu'on lui donne, sans dépendre du format).
- **L'import n'impose aucun nom** : `AdminRestorePanel.svelte:152` ne contrôle que l'extension `.keshbackup` ; un
  fichier à l'ancien nom reste importable.
- **Aucun site hors `full_export` ne fabrique ce nom** (inventaire ci-dessous).

### Inventaire clos des sites qui nomment une sauvegarde (16 sites : 5 changent, 11 ne changent pas)

Relevé par `grep -rnF` de `kesh-installation`, `.keshbackup`, `kesh-auto`, `kesh-pre-` sur le dépôt hors `target`,
`node_modules`, `CHANGELOG.md` et `_bmad-output/` (fiches historiques, qui ne se réécrivent pas). Le grep rend bien
plus de lignes : l'inventaire n'en retient que les **sites qui forment, lisent ou attendent un nom de fichier** ; les
autres (mentions de l'extension dans un texte, appels qui ne lisent pas le nom) sont regroupés au site 15 ou ne
nomment rien. Les numéros de ligne sont ceux de `origin/main` au 2026-12-12 et se recontrôlent à l'étape 0.

| # | Site | Verdict |
|---|---|---|
| 1 | `crates/kesh-api/src/routes/admin.rs:99-101` (nom du téléchargement) | **change** : le correctif |
| 2 | `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1466` (attend l'ancien nom) | **change** : attend le nom neuf |
| 3 | `frontend/src/lib/features/admin-backup/admin-backup.api.ts:5` (commentaire du format) | **change** : commentaire seul (`kesh-installation-<société>-{AAAA-MM-JJ}-{HHMM}.keshbackup`) |
| 4 | `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex:741` (« kesh-installation-AAAA-MM-JJ.keshbackup ») | **change** : la règle visible, voir « Tâche manuel » |
| 5 | `admin-backup.api.ts:17` et `:48`, `FALLBACK_FILENAME = 'kesh-installation.keshbackup'` | ne change pas : repli du **navigateur** quand l'en-tête manque ou est illisible ; il ne fabrique pas le nom servi, et un nom sans société est exact quand le serveur n'en donne pas |
| 6 | `admin-backup.api.test.ts:40, 64, 102` | ne change pas : en-têtes simulés ; le test vérifie l'extraction du nom, pas son format (`:40` peut prendre le nom neuf par cohérence, au choix du développement, sans effet) |
| 7 | `auto_backup.rs:628` (`kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup`, dossier `auto/`) | ne change pas : fichier **du serveur**, jamais téléchargé sous ce nom par un geste de l'utilisateur ; nom UTC trié, retrouvé par expression régulière (`NOM_AUTO`, `:70`) pour la rétention et le contrôle ; changer le format casserait la rétention. Sa **liste** se télécharge via `backup_schedule.rs:290`, qui sert le nom du fichier tel quel |
| 8 | `backup_schedule.rs:290` (téléchargement d'une sauvegarde automatique, `sauvegarde.name`) | ne change pas : sert le nom du fichier du disque (site 7) |
| 9 | `pre_upgrade_backup.rs:344` (`kesh-pre-upgrade-<…>Z-<de>-to-<vers>.keshbackup`, `backup/pre-upgrade/`) | ne change pas : fichier du serveur, écrit avant une migration, nom porteur des versions ; l'ordre se lit au nom et une expression régulière (`:69`) le contrôle |
| 10 | `routes/admin.rs:735` (`kesh-pre-import-<…>.keshbackup`, sauvegarde de sécurité d'avant restauration) | ne change pas : fichier du serveur, jamais téléchargé ; nom retrouvé par `NOM_PRE_IMPORT` (`auto_backup.rs:76`) pour la purge |
| 11 | `scripts/recette-montee.sh:793` (`-o "$D/avant.keshbackup"`), `scripts/tests/recette-montee.test.sh` | ne change pas : le script choisit lui-même son nom de sortie (`curl -o`), indifférent au nom servi |
| 12 | Frontend E2E `backup-restore-new-install.spec.ts` (`exportByScreen`, `:103-111`, et `:330`) et `backup-schedule.spec.ts` | ne change pas : `exportByScreen` enregistre un **vrai téléchargement** de `full-export` mais sous un nom que le test choisit (`testInfo.outputPath(\`installation-${token()}.keshbackup\`)`, `download.saveAs`) ; aucun n'attend le nom servi. *Facultatif : une assertion `download.suggestedFilename()` y doublerait, par l'écran, le test du site 14* |
| 13 | Export de souveraineté `exports.rs:136` (`kesh-export-<société>-<date>.zip`) et journal d'audit (`kesh-journal-audit-…csv`) | ne change pas : autres fichiers (zip, CSV), qui portent déjà la société et la date ; hors du périmètre (la décision vise la sauvegarde complète). **Aucun autre site à suivre pour la cohérence** : le format d'export souverain n'est pas la sauvegarde complète et n'a pas de collision (l'heure n'est demandée que pour la sauvegarde). *Décision de Guy du 2026-12-12 (Q2) : ces exports gardent leur nom.* |
| 14 | `crates/kesh-api/tests/admin_full_export_e2e.rs:213-221` (lit le `Content-Disposition` de `full-export`, n'asserte que `.keshbackup`) | **change** : reçoit le test de bout en bout du nom entier (AC-10, M2) |
| 15 | `admin_backup_e2e.rs` (278, 755, 912, 971), `admin_full_import_e2e.rs:209`, `bank_imports_e2e.rs:4694`, `payment_batches_telechargement_e2e.rs` (1847, 1933) | ne change pas : appellent `full-export` mais re-téléversent l'archive sous `file_name("installation.keshbackup")` et ne lisent jamais `Content-Disposition` (aucune occurrence de « disposition » dans ces fichiers) |
| 16 | `crates/kesh-api/tests/date_du_jour_garde.rs:145-156, 185-203` (exemption de `admin.rs`, « l'horodatage du nom de sauvegarde », comptée à **1**) | ne change pas, **mais contraint le code** : voir Dev Notes (aucun `.date_naive(` ni `HorlogeFixe` ajouté dans `admin.rs`) |

*Sites sans changement, mais qui citent le mot « `.keshbackup` » sans nom de fichier* (README, site, manuels
d'installation, notes) : aucun format de nom n'y figure, aucun ne change (`grep -rnF kesh-installation` n'en rend pas
d'autre que les sites 1 à 6 ci-dessus, vérifié par la passe de validation P1 ; manuels DE/IT/EN : aucun fichier ne le cite).

## Décision

1. **Le nom** : `kesh-installation-<jeton>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, où `<jeton>` =
   `slugify(&societe.name, "installation")` et `AAAA-MM-JJ-HHMM` = `heure_suisse(maintenant())` formaté `%Y-%m-%d-%H%M`.
2. **Source unique, testable** : une fonction pure `nom_de_la_sauvegarde(nom_societe: &str, instant: DateTime<Utc>)
   -> String` dans `routes/admin.rs` (même place que `build_global_filename` dans `exports.rs`), appelée par
   `full_export` avec `state.horloge.maintenant()`. Elle ne lit ni l'horloge ni la base.
3. **La société, et une sauvegarde qui n'échoue jamais pour son nom** (ce qui protège les données se code ; même
   principe que l'audit best-effort de `full_export`, `admin.rs:93-96`) :
   - la société est celle de l'installation, lue par `companies::find_by_id(&state.pool, current_user.company_id)` ;
     **pas** `get_company_for`, qui lève `AppError::Internal` sur un `company_id` orphelin (`helpers.rs:104-124`,
     cas #528) ;
   - **société introuvable ou lecture en erreur** : repli sur le jeton `installation` et `tracing::warn!` (identifiant
     de la société et erreur) ; **l'export réussit**, comme aujourd'hui où il ne lit aucune société. La lecture du nom
     ne crée donc **aucun nouvel échec** ;
   - **place de la lecture par rapport à `backup_lock`** (lu au code) : `full_export` prend le garde
     (`state.backup_lock.clone().lock_owned().await`, `admin.rs:77`) avant de lire la base ; `restore` le prend aussi
     (`admin.rs:233`, après la réception et la vérification de l'archive) et le tient jusqu'à la fin de la
     restauration. La lecture du nom se place **juste après la prise du garde, avant son déplacement dans la
     fermeture `remplir`** : aucune restauration ne peut alors tourner, le nom lu est celui de l'archive produite
     (société présente et nom d'avant l'import), et le coût est une requête sur clé primaire dans la section
     critique. Même si la lecture échouait malgré cela, le repli ci-dessus la rend sans effet sur l'export. Elle ne
     se place **ni avant** la prise du garde (une restauration en cours pourrait vider la société ou renommer, d'où un
     nom d'une autre société ou un repli à tort), **ni après** l'assemblage (le garde est alors rendu : même fenêtre).
4. **Longueur** : le jeton est coupé à 20 caractères par `slugify` (même plafond que les autres exports ; nom
   complet de 65 caractères au plus : `kesh-installation-` 18 + 20 + `-AAAA-MM-JJ-HHMM` 16 + `.keshbackup` 11 = 65).
   Aucune longueur nouvelle à décider.
5. **Caractères hors de la liste** (« 北京公司 », mais aussi `ß`, `æ`, `œ`, `ø`) : chacun devient `-` ; un nom qui n'en
   garde aucune lettre ni chiffre rend le repli ; le nom est alors
   `kesh-installation-installation-<date>-<heure>.keshbackup`. Redondant mais sûr et inoffensif ; **non codé
   autrement** (voir « Angles morts »).
6. **Contrat de l'API** (**décision de Guy du 2026-12-12, Q3** : le nom n'est pas dans le contrat de l'API) :
   le nom voyage dans l'en-tête `Content-Disposition`, et `docs/api-external.md` **ne le documente pas** (aucun renvoi
   à `full-export`, au nom du fichier ni à son format ; `:82` range l'export d'installation parmi ce qui se fait dans
   l'interface web ; route réservée à l'administrateur, interdite aux clés d'API : `ensure_not_pat`). Le contrat de
   `full-export` est « un fichier `.keshbackup` (`application/octet-stream`) avec ses en-têtes `x-kesh-backup-*` »,
   que rien ne change. Release `c`, **sans ⚠️**. Un script qui lirait le nom en est averti par une ligne aux notes de
   version, sans ⚠️.
7. **Aucune migration, aucune dépendance neuve, aucun changement de format du `.keshbackup`** (le manifeste et le
   contenu gardent leurs horodatages UTC, #669).

## Critères d'acceptation

1. **AC-1** — Une société nommée « Exemple SA » exportée le 2026-12-02 à 15 h 30 de Zurich donne l'en-tête
   `filename="kesh-installation-exemple-sa-2026-12-02-1530.keshbackup"` (repli ASCII) et le même nom dans
   `filename*`.
2. **AC-2** — **Zurich, non UTC** : à 00 h 30 le 1er janvier 2026 de Zurich (= 23 h 30 UTC le 31 décembre),
   `jour_suisse_nuit_e2e` obtient `…-2026-01-01-0030.keshbackup`, jamais `…-2025-12-31-2330…`. En été (UTC+2) :
   un instant `2026-07-15T13:05Z` donne `…-2026-07-15-1505`.
3. **AC-3** — Jeton (exemples **déroulés à la main sur `slugify`**, `util.rs:59-96`) : minuscules, accents de la liste
   retirés, tout autre caractère devient `-`, tirets fusionnés, jeton coupé à 20 caractères sans tiret final :
   - « Müller & Söhne » → minuscules `müller & söhne` → accents `muller & sohne` → `&` et espaces en `-` :
     `muller---sohne` → fusion : `muller-sohne` (12) ;
   - « Société Générale Sàrl » → `societe-generale-sarl` (21 caractères) → **coupé à 20** : `societe-generale-sar`
     (cas « coupe à 20 ») ;
   - « Boulangerie Martins X » → `boulangerie-martins-x` (21) → coupé à 20 : `boulangerie-martins-` → tiret final
     retiré : `boulangerie-martins` (cas « coupure sur un tiret ») ;
   - « Großmann » → `gro-mann` (`ß` hors de la liste : `-`).
4. **AC-4** — Nom vide, blanc ou sans aucune lettre ni chiffre (« 北京公司 », « --- », « » ) : jeton `installation`
   (`kesh-installation-installation-AAAA-MM-JJ-HHMM.keshbackup`). Déroulé : « 北京公司 » → quatre `-` → fusion `-` →
   tiret final retiré → vide → repli ; « --- » → `-` → vide → repli ; un blanc → `-` → vide → repli. Un nom de chiffres
   seuls (« 2024 ») garde `2024`.
5. **AC-5** — **Deux sauvegardes à des minutes différentes du même jour portent des noms différents**, hors de
   l'heure qui se répète au changement d'heure d'automne (angle mort écrit) ; deux
   sociétés dont les jetons diffèrent (cf. l'angle mort de la coupure à 20 caractères), au même instant, portent des
   noms différents.
6. **AC-6** — `build_content_disposition` reste l'unique constructeur de l'en-tête ; le nom ne contient que
   `[a-z0-9.-]` (aucun `%`, `"`, `\`, espace ni non-ASCII), donc `filename` = `filename*` décodé.
7. **AC-7** — Un fichier produit sous l'ancien nom (`kesh-installation-2026-06-09.keshbackup`) reste importable : le
   contrôle d'import ne dépend que de l'extension (test existant du panneau d'import, non modifié, joué).
8. **AC-8** — Le contenu de l'archive, le manifeste, les en-têtes `x-kesh-backup-*`, l'audit
   `admin.full_export` et le comportement du verrou `backup_lock` sont **inchangés** ; aucun autre fichier de
   sauvegarde (auto, pré-mise-à-jour, pré-import) ne change de nom.
9. **AC-9** — Le manuel d'administration FR dit chaque règle visible (format, jeton, repli, heure de Zurich, société
   introuvable) ; la fiche en liste les marqueurs.
10. **AC-10** — **De bout en bout, par la route** (`admin_full_export_e2e.rs`, site 14) : la société de l'installation
    renommée (`UPDATE companies SET name = 'Société Exemple'` sur la base du test), `GET /api/v1/admin/full-export`
    rend un `Content-Disposition` dont `filename` **et** `filename*=UTF-8'fr-CH'…` portent le même nom, de la
    forme entière `kesh-installation-societe-exemple-AAAA-MM-JJ-HHMM.keshbackup`, **asserté par expression
    régulière** (crate `regex`, déjà dépendance de `kesh-api` : `^kesh-installation-societe-exemple-\d{4}-\d{2}-\d{2}-\d{4}\.keshbackup$`)
    — preuve que l'en-tête vient de `build_content_disposition` et de la société du jeton. **Choix justifié** :
    `admin_full_export_e2e.rs` monte son état par `AppState::new_for_tests` (`spawn_app_with`), sans `mod common;` ni
    `avec_horloge` : l'horloge y est réelle (sauf si `KESH_TEST_INSTANT` est posée, ce que ce fichier ne fait pas :
    `new_for_tests` → `horloge_de_test`), un nom exact serait instable à la minute, et le calculer par
    `Utc::now().format(` ferait rougir `date_du_jour_garde` (`:145-156`, `:185-203`, 0 admis dans `tests/`). Le motif
    n'emploie ni `Utc::now`, ni `.date_naive(`, ni `HorlogeFixe` : la garde reste verte. **L'instant exact** (date et
    heure de Zurich) est tenu par AC-1 et AC-2 (fonction pure) et par `jour_suisse_nuit_e2e.rs` (horloge arrêtée).
11. **AC-11** — **Une sauvegarde n'échoue jamais pour son nom** : si la société du jeton est introuvable (jeton au
    `company_id` orphelin, cas #528), `full-export` rend **200**, le fichier se nomme
    `kesh-installation-installation-AAAA-MM-JJ-HHMM.keshbackup` et un `tracing::warn!` consigne le repli. Même
    comportement si la lecture de la société échoue.

## Tâches

- [x] **Tests d'abord (rouges)** : tests unitaires de `nom_de_la_sauvegarde` (AC-1 à AC-4, AC-6), dans `admin.rs` :
      cas Exemple SA ; accents ; nom de plus de 20 caractères ; coupure qui tombe sur un tiret ; vide ; blanc ;
      sans caractère latin ; instant d'hiver, instant d'été, instant à minuit de Zurich (`23:30Z` la veille) ;
      nom sans caractère hors `[a-z0-9.-]` ; passage dans `build_content_disposition` (`filename` ASCII =
      `filename*` décodé). Mettre à jour `jour_suisse_nuit_e2e.rs:1466` (AC-2) : rouge sur l'ancien code.
      Instants de test construits par `Utc.with_ymd_and_hms` ou RFC 3339 (contrainte de la garde, Dev Notes).
- [x] **Tests de bout en bout de la route** (`admin_full_export_e2e.rs:213-221`, sites 14) : AC-10 (société renommée,
      nom entier par expression régulière, `filename` et `filename*`, sans horloge ni `Utc::now`) et AC-11 (société introuvable : 200, repli `installation`). Le test AC-11 fabrique le
      cas par un jeton dont le `company_id` n'existe pas (ou la société supprimée sur la base du test), selon ce que le
      montage de ce fichier permet ; s'il ne le permet pas, le dire au Dev Agent Record et poser le test dans
      `jour_suisse_nuit_e2e.rs`. Facultatif : assertion `download.suggestedFilename()` dans `exportByScreen` (site 12).
- [x] `nom_de_la_sauvegarde` (fonction pure, doc `///` qui cite #1847, #929 et la décision du 2026-12-02) ; câblage
      dans `full_export` : lecture de la société (`companies::find_by_id`, **repli `installation` + `tracing::warn!`**,
      jamais `get_company_for`) **juste après la prise de `backup_lock`**, avant son déplacement dans `remplir`
      (décision 3) ; instant pris **une fois** à la fin de l'assemblage (`state.horloge.maintenant()`, au même endroit
      que l'ancienne date, pour que l'heure du nom soit celle de la fin de l'export et non de son début).
- [x] **Étendre `gardes_possedes`** (`auto_backup.rs:1314-1390`) d'une assertion d'ordre : `prise < lecture < ouverture`,
      `lecture` = première occurrence de `find_by_id(` dans le corps de `full_export`.
- [x] Commentaire de `admin-backup.api.ts:5` (format neuf) ; `admin-backup.api.test.ts:40` repris au nom neuf si le
      développement le juge utile (sans autre effet).
- [x] Remplacer, dans le commentaire du site (« Le nom porte la date du jour de Zurich… »), la phrase par la règle
      neuve ; **greper le symptôme** sur tout le dépôt (`kesh-installation`, `AAAA-MM-JJ`, `\b2026-01-01\b` de
      `jour_suisse_nuit_e2e`) et traiter tous les sites dans le même patch.
- [x] **Manuel** (voir ci-dessous), français ; les DE/IT/EN ne citent pas le nom (aucun fichier à tenir).
- [x] Notes de version (ci-dessous). `CHANGELOG.md` n'est pas écrit dans la story (assemblé à l'intégration).
- [x] Mutations (voir ci-dessous). Gate ciblé en cours de boucle ; gate complet (`scripts/test-fast.sh`, E2E complet,
      `scripts/gate-ci.sh`) au dernier commit de code, base remise à zéro avant.
- [x] **Captures** (recette visuelle, § CLAUDE.md) : aucun contrôle visible ne change (le nom ne s'affiche que dans la
      fenêtre « Enregistrer sous » du navigateur et le dossier des téléchargements) ; on joint à la place la ligne
      d'en-tête réelle, relevée par `curl -D -` sur une installation jetable (jamais sur le NAS), au Dev Agent Record.

## Tests et mutations prévues

Mutations à jouer (restaurer, puis **toucher le fichier** pour que cargo reconstruise) ; chacune doit faire rougir au moins un test nommé :

| Mutation | Test qui la tue |
|---|---|
| `heure_suisse(instant)` remplacé par `instant` en UTC | le cas minuit de Zurich, AC-2, `jour_suisse_nuit_e2e` |
| `Europe::Zurich` → `Europe::Paris` | **équivalente** après 1981 (cf. commentaire de `jour_suisse`) : ne se tue pas, et n'est pas un trou |
| `%H%M` → `%H:%M` ou `%I%M` (12 h) | AC-1 (15 h 30) et AC-2 (instant `13:05Z` = 15 h 05 à Zurich : `%I%M` donnerait `0305`) |
| `slugify(…, "installation")` → `slugify(…, "company")` ou sans repli | cas vide, AC-4 |
| société lue hors de la requête (nom en dur dans la route, ou autre source que `company_id` du jeton) | **AC-10**, de bout en bout (société renommée, nom entier attendu) ; AC-5 sur la fonction pure ne la tue **pas** |
| `HHMM` omis (retour à la date seule) | AC-1, AC-5 |
| `build_content_disposition` contourné (en-tête construit à la main, sans `filename*`) | **AC-10** (exige `filename*=UTF-8'fr-CH'…`) ; AC-6 ne teste que la fonction elle-même |
| repli supprimé : `?`/`find_by_id(...).await?` ou `get_company_for` à la place du repli | **AC-11** (société introuvable : 200 attendu, 500 obtenu) |
| repli sans `tracing::warn!` | non tuée par un test (journal) : relevée en revue de code |
| lecture de la société déplacée **avant** la prise de `backup_lock` | tuée par la garde **lexicale** `gardes_possedes` (`auto_backup.rs:1314-1390`), **étendue d'une ligne** : `let lecture = export.find("find_by_id(")` puis `prise < lecture && lecture < ouverture` (lu au code : `admin.rs` ne contient aucun `find_by_id` aujourd'hui, la première occurrence du corps de `full_export` sera la lecture neuve). Le test existant reste vert avec l'insertion prévue (la lecture tombe entre `prise` et `ouverture`). La course elle-même n'est pas testable de façon stable ; l'ordre est cité au doc-comment de `full_export` |
| séparateur `-` entre date et heure supprimé | AC-1 |

## Tâche « manuel » (règles visibles à écrire)

Fichier : `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, au paragraphe de l'export
(`:741`, qui dit aujourd'hui « kesh-installation-AAAA-MM-JJ.keshbackup »). Chaque règle porte un marqueur `% R…`
libre. Marqueurs relevés **sur toutes les branches distantes** (`git for-each-ref refs/remotes`, `git grep`) : le
plus haut employé est `R1262` ; la fiche réserve **R1263 à R1268**, à **recontrôler au développement** (un autre epic a
pu en prendre depuis).

| Marqueur | Règle visible à écrire |
|---|---|
| `% R1263` | Le fichier de la sauvegarde complète se nomme `kesh-installation-<entreprise>-AAAA-MM-JJ-HHMM.keshbackup` (exemple `kesh-installation-exemple-sa-2026-12-02-1530.keshbackup`). |
| `% R1264` | `<entreprise>` : le nom de la société de l'installation, réduit aux lettres a à z (minuscules) et aux chiffres ; les accents usuels (é, è, à, ü, ö, ç…) sont retirés ; tout autre caractère (espace, `&`, `ß`, caractères non latins…) devient un tiret, les tirets répétés se fondent en un, le nom est coupé à 20 caractères ; nom sans lettre ni chiffre : le mot `installation`. |
| `% R1265` | La date et l'heure sont celles de **Zurich** (celles de la fin de l'export), alors que le contenu garde ses horodatages en temps universel. |
| `% R1266` | **Deux sauvegardes de la même minute portent le même nom** (cas rare, écrit au lieu d'être codé) : le navigateur les traite comme tout fichier de même nom. À des minutes différentes, les noms diffèrent, sauf pendant l'heure qui se répète au changement d'heure d'automne. |
| `% R1267` | Les fichiers de l'ancien nom (`kesh-installation-AAAA-MM-JJ.keshbackup`) se réimportent comme avant : l'import ne regarde que l'extension. |
| `% R1268` | **La sauvegarde ne dépend pas de son nom** : si Kesh ne retrouve pas la société pour nommer le fichier, la sauvegarde réussit quand même, sous le mot `installation` à la place du nom de l'entreprise (`kesh-installation-installation-AAAA-MM-JJ-HHMM.keshbackup`), et le journal du serveur en garde une trace. |

Les sauvegardes que Kesh écrit seul (`kesh-auto-…Z`, `kesh-pre-upgrade-…Z`, `kesh-pre-import-…`) gardent leur nom en
temps universel : **une phrase** le dit, pour qu'on ne les confonde pas avec le téléchargement. La validation et la
revue vérifient que chacune des six règles **figure** au manuel (CLAUDE.md : pas seulement l'absence de
contradiction), PDF compris, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper. Le PDF ne se commite pas
(régénéré à la release) ; l'annexe « Ce qui a changé » de la version se tient à la release.

## Notes de version

- **Changed** — Le fichier de la sauvegarde complète porte le nom de l'entreprise, la date et l'heure :
  `kesh-installation-<entreprise>-AAAA-MM-JJ-HHMM.keshbackup`, à l'heure de Zurich. Le nom de
  l'entreprise distingue les installations, et l'heure deux sauvegardes du même jour, sauf dans les rares cas que le
  manuel dit (noms d'entreprise identiques sur leurs vingt premiers caractères, même minute, heure répétée du
  changement d'heure d'automne) ([#1847](https://github.com/guycorbaz/kesh/issues/1847)).
  Les sauvegardes que Kesh écrit seul gardent leur nom en temps universel ; les anciens fichiers se réimportent
  comme avant. Un script qui lirait le nom de la sauvegarde téléchargée doit en tenir compte (le contenu et les
  en-têtes `x-kesh-backup-*` ne changent pas).

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- **Même minute** : deux sauvegardes de la même entreprise dans la même minute portent le même nom (le navigateur
  les traite comme tout fichier de même nom : il renomme, demande ou écrase selon ses réglages). L'archive n'est pas
  faussée ; dit au manuel (`R1266`).
- **Changement d'heure d'automne** : l'heure de 02 h à 03 h se vit deux fois ; deux sauvegardes à la même heure
  locale, à une heure d'écart, portent le même nom. Cas rare, qui ne fausse ni les comptes ni les données ; non codé
  (un suffixe `+0100`/`+0200` aurait alourdi le nom sans besoin).
- **Nom de l'entreprise sans lettre ni chiffre** : repli `installation`, qui rend `installation-installation` ; sûr,
  laid, non traité.
- **Tiret en tête** : `slugify` ne retire pas un tiret initial (« (SA) Exemple » → `-sa-exemple`, d'où `--sa-exemple`
  dans le nom). Le corriger toucherait aussi les cinq autres appelants de `slugify` (`audit_log.rs:426`,
  `exports.rs:137`, `reports.rs:651, 851, 1212`) : **hors périmètre, non traité ici ; tracé en
  [#2068](https://github.com/guycorbaz/kesh/issues/2068)** (ouverte, P4, jalon « Plus tard »).
- **Société provisoire** : tant que l'assistant n'est pas terminé (ou après une remise à zéro), la société porte
  `STUB_COMPANY_NAME = "(en cours de configuration)"` (`companies.rs:162`) ; `slugify` le rend
  `-en-cours-de-configu` (20 caractères, tiret initial, cf. #2068), d'où `kesh-installation--en-cours-de-configu-…`. Cas rare, sans effet sur
  les données : écrit, non codé (une phrase au manuel est facultative).
- **Coupure à 20 caractères** : deux entreprises qui ne diffèrent qu'après le vingtième caractère partagent le même
  jeton ; l'heure et le contenu les distinguent seuls. Même plafond que les exports de rapports ; non élargi.
- **Renommage de l'entreprise** : le nom change au prochain export ; sans effet sur l'import.

## Questions au Project Lead

Réponses de Guy (Project Lead) du **2026-12-12** ; plus aucune question ouverte.

- **Q1 — Quelle société nomme le fichier ?** **Sans objet** : Kesh est mono-société (glossaire du manuel utilisateur,
  `annexes.tex:35` : « Un Kesh et sa base de données, qui portent une seule société » ; aucune route ne crée de
  seconde société). Le nom est celui de la société de l'installation.
- **Q2 — Aligner les autres exports ?** **Non** : `kesh-export-<société>-<date>.zip` et
  `kesh-journal-audit-<société>-<date>.csv` gardent leur nom (site 13).
- **Q3 — Le nom est-il dans le contrat de l'API ?** **Non** : le nom n'est pas dans le contrat ; release `c`, sans ⚠️
  (décision 6).

## Dev Notes

- **Fichiers touchés (modules : 1, `kesh-api`, plus le frontend en commentaire et le manuel)** :
  `crates/kesh-api/src/routes/admin.rs`, `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs`,
  `crates/kesh-api/tests/admin_full_export_e2e.rs`,
  `frontend/src/lib/features/admin-backup/admin-backup.api.ts` (commentaire), optionnellement `…api.test.ts`,
  `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`. Pas de découpage préventif (≤ 5 modules).
- **État actuel de `full_export`** (lu en entier) : `ensure_not_pat`, `ensure_backup_dir`, garde `backup_lock`
  pris **avant** la lecture de la base et déplacé dans `remplir` (la lecture du nom de la société se glisse entre la
  prise du garde et ce déplacement : décision 3), `build_keshbackup`, audit best-effort
  (`emit_full_export_audit`), nom, `build_content_disposition`, corps (`corps_de_l_archive`), en-têtes
  `x-kesh-backup-*`. **À préserver** : l'ordre (garde avant la lecture), l'audit best-effort, l'avertissement du
  plafond d'import ; l'instant du nom se prend **après** l'audit, au même endroit que l'ancienne date.
- **Règle de l'horloge** : jamais `Utc::now()` dans la route (`jour_suisse_nuit_e2e` fige l'instant par
  `common::horloge::avec_horloge`, `jour_suisse_nuit_e2e.rs:128` ; l'horloge de test n'est lue que par `horloge_de_test`, jamais par `main.rs`).
- **Import** : `AdminRestorePanel.svelte:152` ; aucun code à toucher.
- **Frontend** : `parseContentDispositionFilename` préfère `filename*` ; rien à changer.
- **Aucune requête SQL neuve** hors `companies::find_by_id`, la requête que `get_company_for` emploie déjà, appelée
  directement pour pouvoir replier au lieu d'échouer.
- **Garde `date_du_jour_garde.rs`** (`:145-156`, `:185-203`) : elle compte à égalité stricte les formes de `FORMES`
  (dont `\.date_naive\s*\(`, `\bUtc::now()…format(`) dans `admin.rs`, module de tests compris, exemption fixée à **1**
  (`Utc::now().format(` du nom de la sauvegarde pré-import, `admin.rs:735`) ; la famille 2 n'admet `HorlogeFixe`
  qu'aux endroits prévus. **Donc** dans `admin.rs` et ses tests : aucun `.date_naive(`, aucun `HorlogeFixe` neuf ; la
  fonction pure reçoit un `DateTime<Utc>`, les tests le construisent par `Utc.with_ymd_and_hms` ou RFC 3339, et le
  formatage passe par `heure_suisse(instant).format(...)`. Le compte de l'exemption ne change pas.
- **Gate** : base remise à zéro avant le gate complet ; E2E complet au dernier commit de code ;
  `KESH_COOKIE_SECURE=false` (docs/testing.md).
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplati
  avant de greper) et exige la liste des axes exercés / non exercés.

## Dev Agent Record

*Développement du 2026-12-12 (Claude Opus 5.5), `bmad-dev-story`. Ne dit que ce qui a tourné ; journaux dans
`kesh-gate-logs/fix1847/` (`mutations.log`, `final-cible.log`).*

### Implémentation

- `routes/admin.rs` : `nom_de_la_sauvegarde(nom_societe, instant)` (fonction pure, `slugify(…, "installation")` +
  `heure_suisse(instant).format("%Y-%m-%d-%H%M")`) ; `full_export` lit la société par `companies::find_by_id`
  juste après la prise de `backup_lock`, avant `remplir` ; société introuvable ou lecture en erreur : `tracing::warn!`
  et chaîne vide (jeton `installation`), l'export réussit ; instant pris après l'audit par `state.horloge.maintenant()`.
- Tests : 7 tests unitaires `nom_sauvegarde_*` (AC-1 à AC-6) ; `jour_suisse_nuit_e2e.rs` (AC-2, `…-2026-01-01-0030`) ;
  `admin_full_export_e2e.rs` : `full_export_nom_porte_la_societe_renommee` (AC-10) et
  `full_export_societe_introuvable_replie_sur_installation` (AC-11, jeton au `company_id` inexistant : le montage le permet) ;
  `gardes_possedes` étendue (`prise < lecture < ouverture`).
- Frontend : commentaire de `admin-backup.api.ts:5` seul. `admin-backup.api.test.ts` inchangé.
- Manuel FR (`sauvegarde-et-restauration.tex`) : marqueurs **R1263 à R1268** posés ; recontrôlés libres avant écriture
  (`git fetch`, puis `git grep` des `R12[6-9]x` sur les 189 refs distantes : plus haut employé `R1262`).
- Aucune migration, aucun PDF commité, `CHANGELOG.md` non touché.

### Ce qui a tourné

- Rouge : stub à l'ancien format, `cargo nextest run -p kesh-api -E 'test(nom_sauvegarde)'` : 6 échecs sur 7 (le 7e,
  `nom_sauvegarde_ascii_sans_transformation`, ne porte que sur l'alphabet et passe sur le stub : attendu). Le rouge de
  `jour_suisse_nuit_e2e` sur l'ancien code n'a **pas** été rejoué (assertion modifiée après coup) ; la mutation M1 couvre la propriété.
- Vert : `cargo fmt --all -- --check` OK ; `cargo clippy --workspace --all-targets -- -D warnings` OK ;
  `cargo nextest run -p kesh-api -E 'binary(admin_full_export_e2e) | binary(jour_suisse_nuit_e2e) | binary(date_du_jour_garde) | binary(admin_auto_backup_e2e) | (binary(kesh_api) & test(/auto_backup|routes::admin|util::/))'` : **163 passés, 0 échec** (sur la tête restaurée).
- **Non fait** (serveur d'exécution) : gate complet, E2E Playwright, `gate-ci.sh`, tests vitest du frontend, compilation LaTeX
  et PDF du manuel (déclarée non faite), ligne d'en-tête réelle par `curl -D -` (captures : aucun contrôle visible ne change).

### Mutations (9 jouées, 9 rouges ; journal `mutations.log`, fichier touché après chaque restauration)

| # | Mutation | Test rouge |
|---|---|---|
| M1 | `heure_suisse(instant)` → `instant` | 5 des 7 `nom_sauvegarde_*` |
| M2a | `%H%M` → `%I%M` | 5 des 7 `nom_sauvegarde_*` |
| M3 | repli `installation` → `company` | `nom_sauvegarde_repli_installation` |
| M4 | nom de société en dur dans la route | `full_export_nom_porte_la_societe_renommee`, `full_export_societe_introuvable_replie_sur_installation` |
| M5 | `HHMM` omis | 6 des 7 |
| M6 | `build_content_disposition` contourné | `full_export_nom_porte_la_societe_renommee` |
| M7 | repli supprimé (introuvable → erreur) | `full_export_societe_introuvable_replie_sur_installation` |
| M8 | lecture de la société avant `backup_lock` | `auto_backup::tests::gardes_possedes` |
| M9 | séparateur date-heure supprimé | 5 des 7 |

Non jouées : `%H:%M` (variante de M2a, même tueur), `Paris` (équivalente, prévue ainsi), repli sans `tracing::warn!`
(relevé en revue, prévu ainsi).

### File List

`crates/kesh-api/src/routes/admin.rs`, `crates/kesh-api/src/auto_backup.rs`, `crates/kesh-api/tests/admin_full_export_e2e.rs`,
`crates/kesh-api/tests/jour_suisse_nuit_e2e.rs`, `frontend/src/lib/features/admin-backup/admin-backup.api.ts`,
`docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`,
`_bmad-output/implementation-artifacts/fix-1847-nom-sauvegarde.md`, `_bmad-output/implementation-artifacts/sprint-status.yaml`.

### Remédiation de la revue P1 (2026-12-12)

- `routes/admin.rs` : `nom_societe_ou_repli(lecture, company_id)` reçoit `Result<Option<String>, DbError>` et rend le
  nom ou une chaîne vide (`warn!` dans les deux cas de repli) ; `full_export` n'a plus de `match`. Test unitaire
  `nom_societe_ou_repli_trois_issues`, mutation M10 rouge (`mutations.log`). Ciblé : `fmt --check` propre,
  `nextest -E 'test(nom_societe_ou_repli) | test(nom_sauvegarde)'` 8/8 selon l'agent, sortie non conservée (revue P2, L1) : le gate complet sur la tête finale fait foi. R1264 complétée (L2).

### Écarts à la fiche

Aucun de fond. Précisions : `%I%M` seul joué pour M2 ; le test d'`AC-6` vérifie `filename` et la fin de `filename*`
dans l'en-tête réel de `build_content_disposition` ; `jour_suisse_nuit_e2e` asserte les fragments `…-2026-01-01-0030.keshbackup"`
et l'absence de `2025-12-31` (la société du montage n'est pas figée par la fiche).

## Change Log

- 2026-12-12 — Développement (`bmad-dev-story`, Opus 5.5) : nom `kesh-installation-<société>-AAAA-MM-JJ-HHMM.keshbackup`,
  lecture de la société sous `backup_lock` avec repli, 9 mutations rouges, manuel R1263 à R1268 ; statut `review`.
- 2026-12-12 — Fiche rédigée (`bmad-create-story`), statut `drafted`. Trois questions au Project Lead (Q1 à Q3).
- 2026-12-12 — Validation P1 (Opus, contexte frais ; 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW) ; rapport
  `kesh-gate-logs/fix1847/validation-P1.md`. **Réponses de Guy (Project Lead), même jour** : Q1 sans objet (Kesh est
  mono-société, `annexes.tex:35` ; toute formulation multi-sociétés retirée de la fiche) ; Q2 non (les exports CSV et
  zip gardent leur nom) ; Q3 non (le nom n'est pas dans le contrat de l'API, release `c`, sans ⚠️). Aucune question
  ouverte. **Remédiation de la passe P1** :
  - M1 : exemple de l'AC-3 corrigé (`societe-generale-sar`, coupe à 20) ; chaque exemple de la fiche déroulé à la
    main sur `slugify` (`util.rs:59-107`), résultat cité à l'AC-3 et à l'AC-4.
  - M2 : AC-10, test de bout en bout de la route (société renommée, nom entier et `filename*`), avec sa mutation
    (table des mutations).
  - M3 : décision 3 réécrite : lecture par `companies::find_by_id`, repli `installation` + `tracing::warn!`, jamais
    d'échec pour le nom ; lecture placée juste après la prise de `backup_lock` (`admin.rs:77`), avant son déplacement
    dans `remplir`, pour ne pas croiser `restore` (`admin.rs:233`) ; AC-11, tâche de test, mutation, règle R1268 au
    manuel.
  - L1 : inventaire à 15 sites (5 changent), `admin_full_export_e2e.rs` et `date_du_jour_garde.rs` ajoutés. L2 :
    contrainte de la garde aux Dev Notes. L3 : description exacte de `slugify` et R1264 réécrite. L4 : tiret initial
    écrit hors périmètre, « issue P4 à ouvrir par l'orchestrateur ». L5 : R1266 sans promesse sur le navigateur.
    L6 : site 12 rejustifié. L7 : l'AC-10 exige `filename*` (mutation `build_content_disposition` contournée).
    L8 : formule « réponse par défaut appliquée faute de réponse » retirée, les réponses étant données.
  - Une passe complète P2, sur un autre modèle (Sonnet), en contexte frais, reste à lancer (Review Iteration Rule).
- 2026-12-12 — Validation P2 (Sonnet ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW ; rapport `kesh-gate-logs/fix1847/validation-P2.md`) ;
  remédiation, fiche seule : AC-10 par expression régulière dans `admin_full_export_e2e.rs` (horloge réelle, garde
  `date_du_jour_garde` respectée), instant exact tenu par AC-1, AC-2 et `jour_suisse_nuit_e2e` (M-P2-1) ; #2068
  citée (L-P2-1) ; société provisoire en angle mort et prémisse `insert_stub` corrigée (L-P2-2) ; mutation « lecture
  avant `backup_lock` » tuée par extension de `gardes_possedes` (L-P2-3) ; notes de version sans promesse fausse
  (L-P2-4) ; site 15 ajouté à l'inventaire, 16 sites (L-P2-5) ; « caractère refusé » corrigé (L-P2-6) ; libellé du
  cas horaire (L-P2-7). Passe ciblée à suivre.
- 2026-12-12 — Validation P3 **ciblée** (Haiku, contexte frais, diff `08f91f8cd..2619138f1` ; 0 CRITICAL, 0 HIGH,
  2 MEDIUM, 5 LOW ; rapport `kesh-gate-logs/fix1847/validation-P3.md`). Prémisses relues au code par l'orchestrateur
  avant remédiation (`util.rs:120-131`, `jour_suisse_nuit_e2e.rs:128`, `horloge.rs` `horloge_de_test`, slug du stub
  déroulé : `(` → `-`, aucun retrait du tiret initial) : toutes confirmées. Remédiation de l'orchestrateur, texte
  seul : promesse « minutes différentes → noms distincts » bornée par l'heure répétée d'automne (AC-5, R1266, notes
  de version) et AC-5 bornée par la coupure à 20 caractères (M1) ; instant de `jour_suisse_nuit_e2e` figé par
  `avec_horloge`, non par `KESH_TEST_INSTANT` (M2) ; jeton du stub `-en-cours-de-configu` (L) ; seul échec possible
  de `build_content_disposition` nommé (L) ; inventaire dit sélection, lignes à recontrôler à l'étape 0 (L).
  Passe ciblée P4 (Sonnet) à suivre.
- 2026-12-12 — Validation P4 **ciblée** (Sonnet, contexte frais, diff `2619138f1..3f50c217c` ; 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 1 LOW ; rapport `kesh-gate-logs/fix1847/validation-P4.md`) : aucune affirmation fausse. Le LOW (notes de
  version sans la borne des 20 caractères) est du texte : corrigé par l'orchestrateur, vérifié par grep, sans passe
  de plus. **Validation terminée.** Tendance : P1 Opus 0/0/3/8 → P2 Sonnet 0/0/1/7 → P3 Haiku ciblée 0/0/2/5 → P4
  Sonnet ciblée 0/0/0/1. Statut `ready-for-dev`.
- 2026-12-12 — Revue de code P1 (Opus 5.5 ; 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW) ; rapport
  `kesh-gate-logs/fix1847/review-P1.md`. **Remédiation (les deux LOW, en un lot)** : L1 : le choix du nom
  est extrait en `nom_societe_ou_repli` (`admin.rs`, comportement inchangé), testée en unitaire
  (`nom_societe_ou_repli_trois_issues` : société lue, introuvable, lecture en erreur, nom sans lettre -> repli) ;
  mutation M10 (la branche `Err` fait échouer) rouge, journal `mutations.log`. L2 : R1264 dit que les tirets
  finaux sont retirés et qu'un nom qui commence par autre chose qu'une lettre ou un chiffre laisse un tiret de plus
  (#2068). Gate ciblé seulement ; gate complet au push.
- 2026-12-12 — **Revue de code terminée en 2 passes** (Change Log final). P1 Opus complète 0/0/0/2 (L1 test de la branche d'erreur, L2 R1264) → remédiation `ac05f2594`/`cdead5876` → **P2 Haiku ciblée** (prompt `fix-1847-review-prompt-p2-ciblee.md`, rapport `kesh-gate-logs/fix1847/review-P2.md`) **0/0/0/2**, deux LOW de texte corrigés par l'orchestrateur et vérifiés par grep, sans passe de plus : R1264 nomme `ø` et `æ` parmi les caractères changés en tiret (ils sont hors de la table de repli) ; le « 8/8 » sans journal est qualifié. Aucun recyclage. Reste : gate complet et E2E sur la tête finale.
- 2026-12-12 — **Close.** Gate complet sur `6fea1da14` (idefix, run 20261212-162745) : gate-ci 7594 passés, 0 échec ;
  frontend vert ; E2E troublé par une contention de base (61 « pool timed out », 86 rouges, voie 2 chargée), donc
  rejoué seul (run 20261212-210229) : 687 passés, 9 échecs = les sept de la KF-029 plus
  `reports-balance-groupes.spec.ts:62` et `theme-couleurs.spec.ts:162`. Ces deux-là sont comptés dans les « 0 à 2 de
  pollution » de `docs/testing.md` : ils lisent une grille encore vide (attente de rendu), ne touchent ni la
  sauvegarde ni l'administration, et le gate précédent (`0ad094472`, même code de production hors nom de fichier)
  n'avait que les sept KF-029. ⚠️ Non établi : ils n'ont pas été rejoués seuls (le serveur d'exécution ne filtre pas
  par spec). Statut `done`.
