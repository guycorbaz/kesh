# Story 79-2a-nom-au-telechargement : Le nom téléchargé d'une sauvegarde porte la société, la date et l'heure (#1847)

Status: drafted (2026-12-03 ; fille de la 79-2, découpée le 2026-12-03 au soir ; validation P1 à venir, complète, jamais ciblée)

## Story

En tant qu'**administrateur** qui tient plusieurs instances ou sauvegarde plusieurs fois par jour,
je veux que **le fichier téléchargé dise de quelle société il vient et à quelle heure il a été pris**,
afin qu'aucun téléchargement n'en renomme ou n'en écrase un autre.

- Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3, `enhancement` ; proposition retenue par le Project Lead le 2026-12-02). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Fille de la 79-2** (statut `split`), avec la **79-2b** (nom sur le disque, tri et purge). **Les deux filles sortent dans la même release** (décision du Project Lead du 2026-12-03) ; la 79-2a se développe **la première** : elle pose les fonctions pures que la 79-2b étend.
- **Aucune migration**, aucun changement de contrat (le nom vit dans `Content-Disposition`), aucune clé i18n.
- **Modules touchés** : `kesh-api` seul en production (`routes/admin.rs`, `util.rs`, `routes/backup_schedule.rs`, `auto_backup.rs`) ; `kesh-core` n'est que lu (`heure_suisse`) ; le frontend n'y gagne qu'un test (`admin-backup`, code de production inchangé hormis un commentaire). Deux modules, sous la borne de cinq.
- **Ce que cette fiche ne change pas** : les noms **sur le disque** (`kesh-auto-<AAAAMMJJTHHMMSSmmm>Z`, `kesh-pre-import-…`, `kesh-pre-upgrade-…`), le tri, la purge : tout cela est la 79-2b. Ici, le nom téléchargé se tire du nom du disque **tel qu'il est aujourd'hui** (ancienne forme, sans société).

## Format

`kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, par exemple `kesh-installation-exemple-sa-2026-12-02-1530.keshbackup`.

- **`<société>`**, par **un seul point de repli** : la fonction pure `jeton_de_societe(nom: Option<&str>) -> String` (`util.rs`) porte **toute** la règle, dans cet ordre :
  1. `None` (société illisible ou absente) → `installation` ;
  2. `Some(nom)` égal à `STUB_COMPANY_NAME` (`companies.rs:162`, « (en cours de configuration) ») → `installation` ;
  3. sinon `slugify(nom, "")` (`util.rs:39` : minuscules, diacritiques courants retirés, tout hors `[a-z0-9-]` devenu `-`, tirets fusionnés, coupé à 20 caractères sans tiret final), puis **retrait des tirets initiaux** (`trim_start_matches('-')`) ;
  4. si le résultat est vide → `installation`. **C'est l'unique repli du slug** : `slugify` reçoit le repli vide pour qu'aucun second repli ne masque la mutation MUT-2.
  `slugify` n'est **pas** modifié (`kesh-export-<société>-…zip`, `exports.rs:126`, garde ses noms, et son repli `company`). Ce jeton diffère de celui de l'export global : mêmes slug et coupe à 20 caractères, plus le tiret initial retiré, la société provisoire et le repli `installation`. `slugify` retire le tiret final mais garde le tiret initial (`util.rs:53-91`) : un nom comme `« Exemple » SA` donnerait sinon `kesh-installation--…`.
  Longueur maximale du nom : 18 + 20 + 1 + 10 + 1 + 4 + 11 = 65 caractères.
- **Lecture de la société** : `nom_de_la_societe(state, company_id) -> Option<String>` (`util.rs`) lit `kesh_db::repositories::companies::find_by_id(&state.pool, company_id)` (même appel que `exports.rs:50-51`) ; sur échec ou société absente, elle rend `None` et écrit un `tracing::warn!` (le téléchargement n'échoue jamais : l'archive est déjà construite). Elle est partagée par la route `full-export` et par la route de téléchargement des sauvegardes (DRY). `company_id` est celui de l'administrateur connecté (`current_user.company_id`) : **c'est la société de l'installation**, puisque chaque société a sa propre instance (décision du Project Lead du 2026-12-03).
- **Date et heure** : celles de Zurich, tirées d'**un seul instant** : `kesh_core::horloge::heure_suisse(instant)` (`crates/kesh-core/src/horloge.rs:75`), formats `%Y-%m-%d` et `%H%M`, dans la fonction pure `nom_de_la_sauvegarde_complete(societe: Option<&str>, instant: DateTime<Utc>) -> String` (`util.rs`), qui appelle `jeton_de_societe`. Deux appels séparés (date puis heure) peuvent tomber de part et d'autre de minuit : interdit. **La garde `crates/kesh-api/tests/date_du_jour_garde.rs`** (liste `FORMES` : `.date_naive(`, `.naive_local(`, `.naive_utc().date(`, `Utc::now().format(`, plus la famille des `.date()` dans `crates/*/src`) fonctionne en liste close par fichier ; l'unique exemption de `admin.rs` (`EXEMPTIONS`) vise `Utc::now().format(` du nom pré-import (`admin.rs:724`), non la route d'export. Les deux appels d'horloge de l'export relèvent **d'aucune des quatre familles** de la garde : c'est un angle mort assumé, que seul le test 6 couvre. `instant_du_nom_sauvegarde` n'emploie aucune des formes de `FORMES` (ni `NaiveDateTime::parse_from_str` suivi d'une conversion locale) : le nom se lit avec `.and_utc()`.
- **Instant de l'export manuel** : `state.horloge.maintenant()` est lu **une seule fois, au début du handler** `full_export`, avant l'attente éventuelle de `backup_lock` et avant la construction de l'archive (qui peut durer plusieurs minutes) ; le nom porte donc l'instant de la **demande**, comme la sauvegarde automatique est nommée à son début. Le manuel le dit (AC-5).
- **En-tête** : toujours par `build_content_disposition` (`admin.rs:103`).

## Le nom téléchargé d'une sauvegarde automatique ou d'avant import

Au **téléchargement** d'une sauvegarde **automatique** ou **d'avant import** (`backup_schedule.rs:290` ; ce sont les deux seuls types téléchargeables : `BackupKind` ne compte que `Auto` et `PreImport` ; `pre-upgrade` rend 404 et se rapatrie par SSH), le `Content-Disposition` pose `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, à l'heure de Zurich, tirée de l'**horodatage UTC du nom du fichier** (converti par `heure_suisse`) et non de l'horloge du jour. Le nom **sur le disque** et celui de l'audit (`admin.backup_downloaded`, champ `name`) restent ceux du disque.

- `instant_du_nom_sauvegarde(nom) -> Option<DateTime<Utc>>` (`auto_backup.rs`, à côté de `nom_de_sauvegarde`, l. 627) lit l'horodatage de `kesh-auto-<…>Z` comme de `kesh-pre-import-<…>-<pid>-<n>` (même suite `AAAAMMJJTHHMMSSmmm`, en UTC, que `Utc::now().format("%Y%m%dT%H%M%S%3f")` écrit à `admin.rs:724`) ; elle ne s'applique qu'à un nom déjà reconnu par `NOM_AUTO` ou `NOM_PRE_IMPORT`. **La 79-2b l'étend** aux formes avec société.
- **Si le nom ne s'analyse pas** (l'expression régulière admet par exemple `kesh-auto-20251399T256199999Z.keshbackup`, date impossible), le `Content-Disposition` garde le nom du disque et la réponse reste 200, sans panique ni erreur. On ne lit jamais la date du fichier (qui varie à la copie).
- La fonction pure du format est **partagée** avec l'export manuel (DRY).

## Constat, vérifié au code de `origin/main` (fb291efc2)

- `crates/kesh-api/src/routes/admin.rs:97-102` : `format!("kesh-installation-{}.keshbackup", state.horloge.aujourd_hui().format("%Y-%m-%d"))`. Le handler `full_export` (l. 60) reçoit `current_user`.
- `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1425-1442` (`ac4_les_noms_de_fichiers_la_nuit_du_nouvel_an`) : attend `filename="kesh-installation-2026-01-01.keshbackup"` ; l'instant fixé `NUIT_DU_NOUVEL_AN` = `2025-12-31T23:30:00Z` (l. 49) est 00 h 30 à Zurich : le nom attendu devient `kesh-installation-<société>-2026-01-01-0030.keshbackup`.
- Le téléchargement d'une sauvegarde automatique sert aujourd'hui son nom de serveur tel quel (`backup_schedule.rs:290`), sans société et à l'heure UTC ; le nom d'avant import fait de même (`admin.rs:723`).
- **L'import n'impose aucun nom** : le handler ne lit que le nom du champ, non le nom de fichier envoyé (`admin.rs:318`), et le frontend ne filtre que l'extension (`AdminRestorePanel.svelte:148`). Un ancien `kesh-installation-AAAA-MM-JJ.keshbackup` reste importable (garde de non-régression, AC-4).
- **Le frontend** nomme le fichier par `Content-Disposition`, avec repli sur `backup.name` (`backup-schedule.api.ts:114-127`) ; `admin-backup.api.test.ts` n'emploie que des littéraux et couvre déjà `filename*=UTF-8''` (l. 29). Aucun E2E Playwright n'attend le nom (`grep kesh-installation frontend/tests` vide).

## Critères d'acceptation

- **AC-1** — Le nom suit le format ci-dessus ; `<société>` est celui de `jeton_de_societe` (règle complète de § *Format*, non le seul `slugify`).
- **AC-2** — La date et l'heure sont celles de Zurich d'un même instant : à `2025-12-31T23:30:00Z`, le nom porte `2026-01-01-0030`.
- **AC-3** — Deux exports d'une même minute portent le même nom (limite assumée du format HHMM, écrite au manuel) ; deux exports de minutes différentes portent deux noms différents, **sauf** le dernier dimanche d'octobre, où l'heure de 02:00 à 02:59 revient deux fois à Zurich (deux exports à une heure d'écart portent le même nom `…-0230`) : exception écrite à la fiche **et** au manuel (AC-5, phrase de 25 mots au plus). La fiche n'affirme rien du comportement du navigateur.
- **AC-4** — Un fichier nommé à l'ancien format `kesh-installation-AAAA-MM-JJ.keshbackup` s'importe encore (test existant de l'import, rejoué sous ce nom).
- **AC-5** — **Manuel d'administration FR seul** (`docs/manual/fr/admin-manual.tex`) : `docs/manual/{de,it,en}/` ne contient qu'un `README.md` annonçant des traductions « non encore créées » et aucun `keshbackup`. Trois sites du `.tex`, chaque phrase de **25 mots au plus** (à recompter sur le fichier), sans « depuis la version X » :
  1. **l. 2505** (export manuel). Première phrase : « Le navigateur télécharge `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup` : le nom de la société, puis la date et l'heure de Zurich. » (16 mots). Puis des phrases courtes : la société figure sans accents ni espaces, coupée à 20 caractères ; **l'heure est celle de la demande d'export, non de la fin de la construction** (L10) ; deux exports d'une même minute portent le même nom ; **le dernier dimanche d'octobre, l'heure de 02 h à 02 h 59 revient deux fois : deux exports à une heure d'écart portent le même nom** ; le mot « installation » remplace la société quand elle est encore « (en cours de configuration) », quand son nom ne laisse **ni lettre de a à z ni chiffre** une fois les accents courants ôtés (`ß`, `æ`, `ø`, `œ`, `ł` ne sont pas traduits et deviennent un tiret), ou quand Kesh ne peut pas la lire ; le nom porte la société de l'installation (une instance par société).
  2. **Paragraphe « Les sauvegardes du serveur »** (~l. 2692, bouton « Télécharger ») : le nom téléchargé d'une sauvegarde automatique ou d'avant import suit ce même format et peut donc différer du nom affiché dans la liste *Sauvegardes sur le serveur* (fuseau de Zurich au lieu d'UTC, société ajoutée) ; **la date et l'heure sont celles de la sauvegarde, non celles du téléchargement** (M4) ; le fichier garde son nom d'origine sur le disque du serveur ; `pre-upgrade/` ne se télécharge pas.
  3. **Paragraphe « Journal d'audit »** (~l. 2700) : l'audit `admin.backup_downloaded` consigne le nom du fichier **sur le disque**, non le nom téléchargé.
  Le **PDF** ne se commite pas dans une branche de story (il porte l'ancien nom jusqu'à la release, attendu) : la passe contrôle le `.tex`, le PDF se régénère à la release ; le prompt de chaque passe nomme le manuel, PDF compris et aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`). **Écart avec CLAUDE.md** : aucun ; la règle « toute règle visible s'écrit au manuel » n'admet pas d'exception, d'où l'exception du changement d'heure au manuel.
- **AC-6** — Le `Content-Disposition` du téléchargement d'une sauvegarde automatique **ou d'avant import** (`backup_schedule.rs`) porte `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, date et heure de Zurich tirées de l'horodatage UTC du nom du fichier ; le nom sur disque, la liste et l'audit sont inchangés ; un nom de fichier qui ne s'analyse pas (y compris celui que l'expression régulière admet mais dont la date est impossible) garde son nom du disque, réponse 200 ; la société se lit par `nom_de_la_societe`, repli `installation` si la lecture échoue ou ne rend rien.
- **AC-7** — Frontend : le nom au nouveau format s'extrait correctement, y compris la variante `filename*=UTF-8''…` (cas ajouté à `admin-backup.api.test.ts`, garde de non-régression, verte d'emblée). Le commentaire périmé de `frontend/src/lib/features/admin-backup/admin-backup.api.ts:5` est mis à jour.

## Tests, à écrire en rouge d'abord

1. **Unitaire** (`util.rs`) : `jeton_de_societe` et `nom_de_la_sauvegarde_complete` : société ordinaire ; accents (`Müller & Fils SA` → `muller-fils-sa`) ; nom vide, tout en espaces, tout non latin, et `ß` seul (→ repli `installation`) ; chiffres seuls conservés (`株式会社 2024` → `2024`) ; **nom à signe initial** (`« Exemple » SA` → `exemple-sa`, sans double tiret) ; **société provisoire** (→ `installation`) ; `None` (→ `installation`) ; nom de plus de 20 caractères (coupé, sans tiret final) ; instant d'hiver (UTC+1) et d'été (UTC+2) ; passage de minuit de Zurich (AC-2 : `2025-12-31T23:30:00Z` → `2026-01-01-0030`) ; **fin d'heure d'été** (les deux `02:30` du dernier dimanche d'octobre donnent le même nom, AC-3). Plus `instant_du_nom_sauvegarde` : nom `kesh-auto-…Z` valide, nom `kesh-pre-import-…-<pid>-<n>` valide, nom invalide, date impossible (`20251399T256199999Z` → `None`), millisecondes.
2. **E2E Rust** : `jour_suisse_nuit_e2e.rs:1438` réécrit pour le nom complet, **déjà connu** : la fixture `seed_accounting_company` (`test_fixtures.rs:111`) crée « CI Test Company », d'où `kesh-installation-ci-test-company-2026-01-01-0030.keshbackup` (à relire à l'étape 0) ; rouge d'abord, car l'ancien nom est encore produit.
3. **Test de route** (`admin_full_export_e2e.rs`, qui n'asserte aujourd'hui (l. 213-221) que `attachment` et `.keshbackup`) : l'instant est **fixé** par `common::horloge::avec_horloge` pour affirmer un nom exact ; l'en-tête `Content-Disposition` porte le nom attendu pour une société de démonstration, et le jeton `filename*` s'accorde. Ce test **s'ajoute** au test 2 (autre fichier, autre société).
4. **Import** (AC-4) : garde de non-régression, **verte d'emblée** (l'import ignore le nom de fichier), à ne pas présenter comme une preuve rouge (`admin_full_import_e2e.rs`, à relire à l'étape 0).
5. **Vitest** (AC-7) : garde de non-régression, verte d'emblée.
6. **Horloge de test à deux appels** (MUT-4) : `avec_horloge` ne fixe qu'un instant ; il faut un `impl Horloge` **à compteur** (premier appel `23:59:59.999` Zurich, second `00:00`), posé dans `AppState.horloge` (champ `pub`, `lib.rs:128`) et joué sur la route `full-export`, où seule la lecture de `admin.rs` lit l'horloge. Le test unitaire de la fonction pure ne tue pas MUT-4. (Fichier : `admin_full_export_e2e.rs`.)
7. **Téléchargement** (AC-6), tests de route de `backup_schedule` (`admin_auto_backup_e2e.rs`, dont le test existant `:1375` n'asserte aujourd'hui que le 200) ; **l'horloge y est fixée par `avec_horloge` à un instant dont le nom de Zurich diffère de celui du fichier** (condition de MUT-9) : (a) `kesh-auto-20251231T233000000Z.keshbackup` → `kesh-installation-<société>-2026-01-01-0030.keshbackup` ; (b) un `kesh-pre-import-20251231T233000000-<pid>-<n>.keshbackup` → même format ; (c) un fichier `kesh-auto-20251399T256199999Z.keshbackup` (date impossible) garde son nom du disque, réponse 200 ; (d) **société introuvable** : jeton forgé portant un `company_id` absent de la base (`company_id` vient des claims du JWT, `auth.rs:177` ; `fk_users_company` est `ON DELETE CASCADE`, la société ne se supprime pas sans l'utilisateur), ou `#[sqlx::test]` dans le `mod tests` de `util.rs` pour `nom_de_la_societe` (`pub(crate)`) : jeton `installation`, réponse 200 ; (e) le nom de l'audit reste celui du disque. (`pre-upgrade` n'est pas téléchargeable : 404, déjà couvert, non retouché.)

## Mutations à jouer

- MUT-1 : retirer le slug (nom brut) : le test unitaire à accents rouge.
- MUT-2 : retirer l'**unique** repli de `jeton_de_societe` (étape 4) : le test du nom vide rouge.
- MUT-3 : lire la date en UTC et l'heure de Zurich : le test de minuit rouge (`2025-12-31-0030` au lieu de `2026-01-01-0030`). La garde `date_du_jour_garde.rs` interdit déjà `.date_naive()`.
- MUT-4 : deux appels d'horloge pour date et heure : rouge par l'horloge à compteur (test 6).
- MUT-5 : `%H:%M` au lieu de `%H%M` : le test du nom rouge (deux-points interdits dans un nom de fichier sous Windows).
- MUT-6 : omettre `build_content_disposition` : le test de route (`filename*`) rouge.
- MUT-7 : retirer le retrait du tiret initial : le test `« Exemple » SA` rouge.
- MUT-8 : servir la sauvegarde automatique sous son nom du disque : le test 7 (a) rouge.
- MUT-9 : lire l'instant du téléchargement sur l'horloge au lieu du nom du fichier : le test 7 (a) rouge (horloge fixée à un autre instant).
- MUT-10 : lire l'horodatage du nom comme heure de Zurich (sans passer de l'UTC à Zurich), ou l'inverse : les tests 7 (a) et le test unitaire d'été et d'hiver rouges.
- MUT-11 : retirer le cas de la société provisoire : le test unitaire du nom `(en cours de configuration)` rouge.
- MUT-12 : paniquer ou propager l'erreur sur un nom illisible : le test 7 (c) rouge.
- MUT-13 : retirer le repli de `nom_de_la_societe` (`None` sur échec) : le test 7 (d) rouge.
- MUT-14 : servir la sauvegarde d'avant import sous son nom du disque : le test 7 (b) rouge.

## Manuel, API, captures, notes de version

- **Manuel** : AC-5 (trois sites du `.tex`). **`docs/api-external.md`** : vérifié, la page ne nomme pas `full-export`, rien à changer.
- **Captures** : aucun contrôle visible ne change ; une capture du nom téléchargé dans le navigateur (dossier de téléchargements) peut accompagner la revue, `kesh-gate-logs/`.
- **Notes de version** (à reprendre avec la 79-2b) : « La sauvegarde complète se télécharge sous un nom qui porte la société, la date et l'heure de Zurich ; il en va de même du téléchargement des sauvegardes automatiques et d'avant import. »

## Fichiers touchés

`crates/kesh-api/src/util.rs` (`jeton_de_societe`, `nom_de_la_societe`, `nom_de_la_sauvegarde_complete`), `crates/kesh-api/src/auto_backup.rs` (`instant_du_nom_sauvegarde`, à côté de `nom_de_sauvegarde`), `crates/kesh-api/src/routes/admin.rs` (handler et le commentaire des l. 97-98, devenu périmé), `crates/kesh-api/src/routes/backup_schedule.rs`, `crates/kesh-api/tests/{jour_suisse_nuit_e2e,admin_full_export_e2e,admin_full_import_e2e,admin_auto_backup_e2e}.rs` (le test 6, à horloge à compteur, vit dans `admin_full_export_e2e.rs`), `frontend/src/lib/features/admin-backup/admin-backup.api.ts` (commentaire l. 5) et `admin-backup.api.test.ts`, `docs/manual/fr/admin-manual.tex`.

## Hors périmètre

- Les noms **sur le disque**, le tri et la purge : **79-2b**. Le nom des exports globaux, des rapports et du journal d'audit.
- **Deux défauts voisins, à ouvrir en issues par l'orchestrateur** (après contrôle des doublons ; non traités ici) : le manuel l. 2497 (« la rapatrier demande un accès SSH », contredit par les l. 2625 et 2692 : le téléchargement par l'écran est la voie normale) ; la clé i18n `admin-backup-page-description` (« toutes les sociétés », `AdminBackupPanel.svelte:69`), contraire à la décision d'une société par instance, dans les quatre locales.

## Change Log

- 2026-12-03 : fiche issue du découpage de la 79-2 (décision du Project Lead du 2026-12-03 au soir), à partir de la fiche mère validée en P1 à P3. Les trois points rédigés « sous réserve » (Q1, Q2, Q3) sont tranchés (voir la fiche mère, § *Décisions du Project Lead*) ; les findings de la P3 sont appliqués : M1 (société de l'installation, plus de « limite »), M2 (un seul point de repli, MUT-2), M3 (`nom_de_la_societe` + `jeton_de_societe`), M4 (date de la sauvegarde au manuel), L1 à L7, L9 (notes de version) et L10 (instant lu au début du handler). L8 (annotation du Change Log) est portée par la fiche mère. Passe P1 suivante complète, par un modèle autre que celui de la rédaction (Sonnet).
