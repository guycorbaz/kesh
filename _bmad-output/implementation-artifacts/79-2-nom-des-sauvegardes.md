# Story 79-2-nom-des-sauvegardes : Le nom de la sauvegarde complète porte la société, la date et l'heure (#1847)

Status: drafted (2026-12-03 ; validation P2 remédiée, passe P3 (Opus) à venir ; trois points **sous réserve** du Project Lead, § *Questions au Project Lead*)

## Story

En tant qu'**administrateur** qui tient plusieurs installations ou sauvegarde plusieurs fois par jour,
je veux que **le fichier téléchargé dise de quelle société il vient et à quelle heure il a été pris**,
afin qu'aucun téléchargement n'en renomme ou n'en écrase un autre (y compris le téléchargement d'une sauvegarde automatique ou pré-import, § *Sauvegardes téléchargées*).

- Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3, `enhancement` ; proposition retenue par le Project Lead le 2026-12-02). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Aucune migration**, aucun changement de contrat (le nom vit dans `Content-Disposition`), aucune clé i18n.
- **Modules touchés** : `kesh-api` seul en production (`routes/admin.rs`, `util.rs`, `routes/backup_schedule.rs`, `auto_backup.rs`) ; `kesh-core` n'est que lu (`heure_suisse`) ; le frontend n'y gagne qu'un test (`admin-backup`, code de production inchangé hormis un commentaire). Deux modules, sous la borne de cinq.

## Format

`kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, par exemple `kesh-installation-exemple-sa-2026-12-02-1530.keshbackup`.

- **`<société>`** : `crate::util::slugify(&company.name, "installation")` (`crates/kesh-api/src/util.rs:39`) : minuscules, diacritiques retirés, tout hors `[a-z0-9-]` devenu `-`, tirets fusionnés, coupé à 20 caractères sans tiret final, repli `installation` si le résultat est vide. Même jeton que `kesh-export-<société>-…zip` (`exports.rs:126`, repli `company`) ; un nom tout en caractères non latins rend le repli. Longueur maximale du nom : 18 + 20 + 1 + 10 + 1 + 4 + 11 = 65 caractères.
- **Tiret initial** : `slugify` retire le tiret final mais garde le tiret initial (`util.rs:53-91`) ; un nom comme `(en cours de configuration)` ou `« Exemple » SA` donnerait `kesh-installation--…`. La **nouvelle fonction pure** retire aussi les tirets initiaux du jeton (`trim_start_matches('-')`) **avant** de tester le repli ; `slugify` n'est **pas** modifié, pour que les noms de `kesh-export-…` ne changent pas. Un jeton vide après ce retrait rend le repli `installation`.
- **Société provisoire** (sous réserve, Q1) : si `company.name == STUB_COMPANY_NAME` (`companies.rs:162`, « (en cours de configuration) »), le jeton prend directement le repli `installation`, sans passer par `slugify`.
- **Société de l'administrateur** (sous réserve, Q2) : la société est celle de l'administrateur qui exporte (`current_user.company_id`), alors que la sauvegarde contient toute l'installation.
- **Date et heure** : celles de Zurich, tirées d'**un seul instant** `state.horloge.maintenant()` : `kesh_core::horloge::heure_suisse(instant)` (`crates/kesh-core/src/horloge.rs:75`), formats `%Y-%m-%d` et `%H%M`. Deux appels séparés (date puis heure) peuvent tomber de part et d'autre de minuit : interdit. **La garde `crates/kesh-api/tests/date_du_jour_garde.rs`** (liste `FORMES` : `.date_naive(`, `.naive_local(`, `.naive_utc().date(`, `Utc::now().format(`, plus la famille des `.date()` dans `crates/*/src`) fonctionne en liste close par fichier ; l'unique exemption de `admin.rs` (`EXEMPTIONS`) vise `Utc::now().format(` du nom pré-import (`admin.rs:724`), non la route d'export. La fonction pure formate `heure_suisse(instant).format("%Y-%m-%d")` et `.format("%H%M")` ; `instant_du_nom_sauvegarde` n'emploie **aucune** de ces formes (ni `NaiveDateTime::parse_from_str` suivi d'une conversion locale) : le nom se lit avec `.and_utc()`.
- **En-tête** : toujours par `build_content_disposition` (`admin.rs:103`).
- **Repli** : si `find_by_id` échoue ou ne rend rien, le jeton est `installation` et un `tracing::warn!` le consigne (le téléchargement n'échoue jamais : l'archive est déjà construite). Cette lecture, son repli et le `warn!` vivent dans **une seule fonction partagée** `jeton_societe(state, company_id) -> String` (`util.rs`), appelée par la route `full-export` et par la route de téléchargement automatique (DRY).

## Sauvegardes téléchargées : automatiques et pré-import (sous réserve, Q3)

Le nom **sur le disque** ne change pas (`kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup`, `kesh-pre-upgrade-…`, `kesh-pre-import-<AAAAMMJJTHHMMSSmmm>-<pid>-<n>.keshbackup`) : ce sont des noms de serveur, triés pour la rétention et reconnus par expression régulière (`auto_backup.rs:70`, `:76`, `pre_upgrade_backup.rs:69`) ; y insérer la société casserait le tri, la purge et la détection de l'existant (d'anciens fichiers échapperaient à la rétention).

**Au téléchargement** d'une sauvegarde **automatique** ou **pré-import** (`backup_schedule.rs:290` ; ce sont les deux seuls types téléchargeables : `BackupKind` ne compte que `Auto` et `PreImport`, `pre-upgrade` rend 404 et se rapatrie par SSH), le `Content-Disposition` pose `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, à l'heure de Zurich, tirée de l'**horodatage UTC du nom du fichier** (converti par `heure_suisse`) et non de l'horloge du jour. La société est celle de l'administrateur qui télécharge (`jeton_societe`). Le nom sur le disque et celui de l'audit (`admin.backup_downloaded`, champ `name`) restent ceux du disque. La fonction pure du format est **partagée** avec l'export manuel (DRY) ; la fonction pure `instant_du_nom_sauvegarde(nom) -> Option<DateTime<Utc>>` (dans `auto_backup.rs`, à côté de `nom_de_sauvegarde`, l. 627) lit l'horodatage de `kesh-auto-<…>Z` comme de `kesh-pre-import-<…>-<pid>-<n>` (même suite `AAAAMMJJTHHMMSSmmm`, en UTC, que `Utc::now().format("%Y%m%dT%H%M%S%3f")` écrit à `admin.rs:724`) ; elle ne s'applique qu'à un nom déjà reconnu par `NOM_AUTO` ou `NOM_PRE_IMPORT`. **Si le nom ne s'analyse pas** (l'expression régulière admet par exemple `kesh-auto-20251399T256199999Z.keshbackup`, date impossible), le `Content-Disposition` garde le nom du disque et la réponse reste 200, sans panique ni erreur. La lecture de l'instant dans le nom ne pose pas de fragilité (forme garantie par l'expression régulière) ; à défaut de nom analysable, on garde le nom du disque, sans lire la date du fichier (qui varie à la copie).

## Constat, vérifié au code de `origin/main` (fb291efc2)

- `crates/kesh-api/src/routes/admin.rs:97-102` : `format!("kesh-installation-{}.keshbackup", state.horloge.aujourd_hui().format("%Y-%m-%d"))`. Le handler `full_export` (l. 60) reçoit `current_user` ; la société se lit par `kesh_db::repositories::companies::find_by_id(&state.pool, current_user.company_id)` (même appel que `exports.rs:50-51`). Un nom introuvable ou une société absente : repli `installation`, jamais un échec du téléchargement (l'archive est déjà construite).
- `crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1425-1442` (`ac4_les_noms_de_fichiers_la_nuit_du_nouvel_an`) : attend `filename="kesh-installation-2026-01-01.keshbackup"` ; l'instant fixé `NUIT_DU_NOUVEL_AN` = `2025-12-31T23:30:00Z` (l. 49) est 00 h 30 à Zurich : le nom attendu devient `kesh-installation-<société>-2026-01-01-0030.keshbackup`, et la société de ce montage se lit dans `monter` (à lire à l'étape 0).
- **Les autres noms de sauvegarde** ne changent pas, choix motivé : ce sont des noms de **serveur**, triés par nom pour la rétention et reconnus par expression régulière : `auto/kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup` (`auto_backup.rs:627-629`, motif l. 70), `pre-upgrade/kesh-pre-upgrade-<horodatage>Z-<de>-to-<vers>.keshbackup` (`pre_upgrade_backup.rs:340-348`, motif l. 69) et `kesh-pre-import-…` (`admin.rs:723`, `auto_backup.rs:76`). Y insérer la société casserait le tri chronologique, la purge et la détection de l'existant. Le téléchargement d'une sauvegarde automatique sert aujourd'hui son nom de serveur tel quel (`backup_schedule.rs:290`), sans société et à l'heure UTC : c'est ce que corrige § *Sauvegardes téléchargées* (le nom pré-import fait de même, `admin.rs:723`).
- **L'import n'impose aucun nom** : le handler ne lit que le nom du champ, non le nom de fichier envoyé (`admin.rs:318`), et le frontend ne filtre que l'extension (`AdminRestorePanel.svelte:148`). Un ancien `kesh-installation-AAAA-MM-JJ.keshbackup` reste importable (garde de non-régression, AC-4).
- **Le frontend** lit le nom dans `Content-Disposition` (`frontend/src/lib/features/admin-backup/`) ; `admin-backup.api.test.ts` n'emploie que des littéraux, couvre déjà `filename*=UTF-8''` (l. 29) et n'est pas touché par le format du serveur (un cas avec le nouveau format s'y ajoute, AC-5, comme garde de non-régression). Aucun E2E Playwright n'attend le nom (`grep kesh-installation frontend/tests` vide).

## Critères d'acceptation

- **AC-1** — Le nom suit le format ci-dessus ; `<société>` = `slugify(nom, "installation")`.
- **AC-2** — La date et l'heure sont celles de Zurich d'un même instant : à `2025-12-31T23:30:00Z`, le nom porte `2026-01-01-0030`.
- **AC-3** — Deux exports d'une même minute portent le même nom (limite assumée du format HHMM, écrite au manuel) ; deux exports de minutes différentes portent deux noms différents, **sauf** le dernier dimanche d'octobre, où l'heure de 02:00 à 02:59 revient deux fois à Zurich (deux exports à une heure d'écart portent le même nom `…-0230`) : exception écrite à la fiche **et** au manuel (AC-6, phrase de 25 mots au plus). La fiche n'affirme rien du comportement du navigateur (l'issue parle de « renomme ou écrase »).
- **AC-4** — Un fichier nommé à l'ancien format `kesh-installation-AAAA-MM-JJ.keshbackup` s'importe encore (test existant de l'import, rejoué sous ce nom).
- **AC-5** — Le frontend extrait correctement le nom au nouveau format, y compris la variante `filename*=UTF-8''…` (cas ajouté à `admin-backup.api.test.ts`, garde de non-régression : il est vert d'emblée). Le commentaire périmé de `frontend/src/lib/features/admin-backup/admin-backup.api.ts:5` est mis à jour.
- **AC-6** — **Manuel d'administration FR seul** (`docs/manual/fr/admin-manual.tex`) : `docs/manual/{de,it,en}/` ne contient qu'un `README.md` annonçant des traductions « non encore créées » et aucun `keshbackup` ; rien à y corriger. Trois sites du `.tex`, chaque phrase de **25 mots au plus** (à recompter sur le fichier), sans « depuis la version X » :
  1. **l. 2505** (export manuel). Première phrase : « Le navigateur télécharge `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup` : le nom de la société, puis la date et l'heure de Zurich. » (16 mots). Puis des phrases courtes : la société figure sans accents ni espaces, coupée à 20 caractères ; deux exports d'une même minute portent le même nom ; **le dernier dimanche d'octobre, l'heure de 02 h à 02 h 59 revient deux fois : deux exports à une heure d'écart portent le même nom** (25 mots au plus) ; le mot « installation » remplace la société quand elle est encore « (en cours de configuration) » (Q1) ou n'a aucune lettre latine ; le nom porte la société de l'administrateur qui exporte, même si la sauvegarde contient toute l'installation (Q2).
  2. **Paragraphe « Les sauvegardes du serveur »** (~l. 2692, bouton « Télécharger ») : le nom téléchargé d'une sauvegarde automatique ou pré-import suit ce même format (Q3) et peut donc différer du nom affiché dans la liste *Sauvegardes sur le serveur* (fuseau de Zurich au lieu d'UTC, société ajoutée) ; le fichier garde son nom d'origine sur le disque du serveur ; `pre-upgrade/` ne se télécharge pas.
  3. **Paragraphe « Journal d'audit »** (~l. 2700) : l'audit `admin.backup_downloaded` consigne le nom du fichier **sur le disque**, non le nom téléchargé.
  Le **PDF** ne se commite pas dans une branche de story (il porte l'ancien nom jusqu'à la release, attendu) : la passe contrôle le `.tex`, le PDF se régénère à la release ; le prompt de chaque passe nomme le manuel, PDF compris et aplati. **Écart avec CLAUDE.md** : aucun ; la règle « toute règle visible s'écrit au manuel » n'admet pas d'exception, d'où l'exception DST au manuel.
- **AC-7** — (sous réserve, Q3) Le `Content-Disposition` du téléchargement d'une sauvegarde automatique **ou pré-import** (`backup_schedule.rs`) porte `kesh-installation-<société>-<AAAA-MM-JJ>-<HHMM>.keshbackup`, date et heure de Zurich tirées de l'horodatage UTC du nom du fichier ; le nom sur disque, la liste et l'audit sont inchangés ; un nom de fichier qui ne s'analyse pas (y compris celui que l'expression régulière admet mais dont la date est impossible) garde son nom du disque, réponse 200 ; la société se lit par `jeton_societe`, repli `installation` si `find_by_id` échoue ou ne rend rien.

## Tests, à écrire en rouge d'abord

1. **Unitaire** (`util.rs`, fonction pure extraite `nom_de_la_sauvegarde_complete(societe: &str, instant: DateTime<Utc>) -> String`, DRY) : société ordinaire ; accents (`Müller & Fils SA` → `muller-fils-sa`) ; nom vide, tout en espaces et tout non latin (→ repli `installation`) ; **nom à signe initial** (`« Exemple » SA` → `exemple-sa`, sans double tiret) ; **société provisoire** `(en cours de configuration)` → `installation` (Q1) ; nom de plus de 20 caractères (coupé, sans tiret final) ; instant d'hiver (UTC+1) et d'été (UTC+2) ; passage de minuit de Zurich (AC-2 : `2025-12-31T23:30:00Z` → `2026-01-01-0030`) ; **fin d'heure d'été** (les deux `02:30` du dernier dimanche d'octobre donnent le même nom, AC-3). Plus `instant_du_nom_sauvegarde` : nom `kesh-auto-…Z` valide, nom `kesh-pre-import-…-<pid>-<n>` valide, nom invalide, date impossible (`20251399T256199999Z` → `None`), millisecondes.
2. **E2E Rust** : `jour_suisse_nuit_e2e.rs:1438` réécrit pour le nom complet, **déjà connu** : la fixture `seed_accounting_company` (`test_fixtures.rs:111`) crée « CI Test Company », d'où `kesh-installation-ci-test-company-2026-01-01-0030.keshbackup` (à relire à l'étape 0) ; rouge d'abord, car l'ancien nom est encore produit.
3. **Test de route** (`admin_full_export_e2e.rs`, qui n'asserte aujourd'hui (l. 213-221) que `attachment` et `.keshbackup`) : l'instant est **fixé** par `common::horloge::avec_horloge` pour affirmer un nom exact ; l'en-tête `Content-Disposition` porte le nom attendu pour une société de démonstration, et le jeton `filename*` s'accorde. Ce test **s'ajoute** au test 2 (autre fichier, autre société).
4. **Import** (AC-4) : garde de non-régression, **verte d'emblée** (l'import ignore le nom de fichier), à ne pas présenter comme une preuve rouge.
5. **Vitest** (AC-5) : garde de non-régression, verte d'emblée (le parseur ignore le format).
6. **Téléchargement** (AC-7) : tests de route de `backup_schedule` (le test existant `admin_auto_backup_e2e.rs:1375` n'asserte aujourd'hui que le 200) : (a) `kesh-auto-20251231T233000000Z.keshbackup` → `kesh-installation-<société>-2026-01-01-0030.keshbackup` ; (b) un `kesh-pre-import-20251231T233000000-<pid>-<n>.keshbackup` → même format (sous réserve, Q3) ; (c) un fichier `kesh-auto-20251399T256199999Z.keshbackup` (date impossible) garde son nom du disque, réponse 200 ; (d) société introuvable : jeton `installation`, réponse 200 ; (e) le nom de l'audit reste celui du disque. (`pre-upgrade` n'est pas téléchargeable : 404, déjà couvert, non retouché.)
7. **Horloge de test à deux appels** (MUT-4) : `avec_horloge` ne fixe qu'un instant ; il faut un `impl Horloge` **à compteur** (premier appel `23:59:59.999` Zurich, second `00:00`), posé dans `AppState.horloge` (champ `pub`) et joué sur la route `full-export`, où seule `admin.rs:101` lit l'horloge. Le test unitaire de la fonction pure ne tue pas MUT-4. Cet angle (deux appels d'horloge) est un **angle mort assumé** de la garde `date_du_jour_garde.rs` (famille 2), que seul ce test couvre.

## Mutations à jouer

- MUT-1 : retirer le slug (nom brut) : le test à accents rouge.
- MUT-2 : retirer le repli : le test du nom vide rouge.
- MUT-3 : lire la date en UTC et l'heure de Zurich : le test de minuit rouge (`2025-12-31-0030` au lieu de `2026-01-01-0030`). La garde `date_du_jour_garde.rs` interdit déjà `.date_naive()`.
- MUT-4 : deux appels d'horloge pour date et heure : **détectable** par l'horloge à compteur du test 7 (la fonction pure à un seul instant le prévient aussi).
- MUT-5 : `%H:%M` au lieu de `%H%M` : le test du nom rouge (deux-points interdits dans un nom de fichier sous Windows).
- MUT-6 : omettre `build_content_disposition` : le test de route (`filename*`) rouge.
- MUT-7 : retirer le retrait du tiret initial : le test `« Exemple » SA` rouge.
- MUT-8 : servir la sauvegarde automatique sous son nom du disque : le test 6 (a) rouge.
- MUT-9 : lire l'instant du téléchargement sur l'horloge au lieu du nom du fichier : le test 6 (a), qui fixe un instant différent de celui du nom, rouge.
- MUT-10 : lire l'horodatage du nom comme heure de Zurich (sans passer de l'UTC à Zurich), ou l'inverse : le test 6 (a) et le test unitaire d'été et d'hiver rouges.
- MUT-11 : retirer le cas de la société provisoire (Q1) : le test unitaire du nom `(en cours de configuration)` rouge.
- MUT-12 : paniquer ou propager l'erreur sur un nom illisible : le test 6 (c) rouge.
- MUT-13 : retirer le repli de `jeton_societe` : le test 6 (d) rouge.
- MUT-14 : servir la pré-import sous son nom du disque : le test 6 (b) rouge (sous réserve, Q3).

## Manuel, API, captures, notes de version

- **Manuel** : AC-6 (trois sites du `.tex`). **`docs/api-external.md`** : vérifié, la page ne nomme pas `full-export`, rien à changer.
- **Captures** : aucun contrôle visible ne change ; une capture du nom téléchargé dans le navigateur (dossier de téléchargements) peut accompagner la revue, `kesh-gate-logs/`.
- **Notes de version** : « La sauvegarde complète se télécharge sous un nom qui porte la société, la date et l'heure de Zurich. »

## Fichiers touchés

`crates/kesh-api/src/util.rs` (fonction pure et `jeton_societe`), `crates/kesh-api/src/auto_backup.rs` (`instant_du_nom_sauvegarde`, à côté de `nom_de_sauvegarde`), `crates/kesh-api/src/routes/admin.rs` (handler et le commentaire des l. 97-98, devenu périmé), `crates/kesh-api/src/routes/backup_schedule.rs` (Q3), `crates/kesh-api/tests/{jour_suisse_nuit_e2e,admin_full_export_e2e,admin_full_import_e2e}.rs` et le test de route de `backup_schedule`, `frontend/src/lib/features/admin-backup/admin-backup.api.ts` (commentaire l. 5) et `admin-backup.api.test.ts`, `docs/manual/fr/admin-manual.tex`.

## Questions au Project Lead

Chacune porte la recommandation de l'orchestrateur ; la fiche est rédigée **selon elle, sous réserve**.

1. **Société provisoire.** Si la société s'appelle encore « (en cours de configuration) », le nom prend-il le repli `installation` (`kesh-installation-installation-…`) ? *Recommandation : oui, c'est le repli.*
2. **Plusieurs sociétés.** Le nom porte la société de l'administrateur qui exporte, alors que la sauvegarde contient toute l'installation (`AdminBackupPanel.svelte:69`). *Recommandation : l'accepter comme limite, écrite au manuel ; l'interface ne gère aujourd'hui qu'une société par installation.*
3. **Sauvegardes téléchargées (automatiques et pré-import).** Le nom sur le disque reste inchangé (tri, purge) ; au téléchargement, le `Content-Disposition` pose `kesh-installation-<société>-<date>-<HHMM>` à l'heure de Zurich, tiré de l'horodatage du fichier. *Recommandation : oui, dans la même story, pour répondre au motif de l'issue ; le module `backup_schedule` s'ajoute au périmètre (reste sous la borne de cinq).* Alternative écartée sous réserve : ne rien changer au téléchargement (nom UTC, sans société). **Point annexe, ajouté par la validation P2** : les sauvegardes **pré-import** téléchargées (`kesh-pre-import-…`) gardaient jusqu'ici leur nom de serveur, asymétrie non motivée (une pré-import est aussi une installation complète). *Recommandation de l'orchestrateur : aligner aussi la pré-import* sur `kesh-installation-<société>-<date>-<HHMM>` au téléchargement, l'instant étant lu dans son nom (même suite `AAAAMMJJTHHMMSSmmm` en UTC, sans `Z`) ; la fiche est rédigée ainsi, **sous réserve**. Alternative : garder le nom du serveur (la lecture de l'instant ne pose pas de fragilité, l'expression régulière `NOM_PRE_IMPORT` garantit la forme). `pre-upgrade` n'est pas téléchargeable et n'est pas concerné.

## Hors périmètre

Les noms **sur le disque** de `auto/`, `pre-upgrade/` et `pre-import` (voir plus haut) ; le nom des exports globaux, des rapports et du journal d'audit.

## Change Log

- 2026-12-03 : validation P1 (Opus) 0/0/5/8, remédiée. M1 (manuel FR seul, AC-6), M2 (tiret initial retiré dans la fonction pure, `slugify` intact, tests ajoutés), M3 (seconde phrase du manuel, affirmation sur le navigateur retirée), huit LOW appliqués ; M2 (société provisoire), M4 (plusieurs sociétés) et M5 (sauvegardes automatiques téléchargées) rédigés sous réserve, § *Questions au Project Lead*. Passe complète suivante par un autre modèle (Sonnet).
- 2026-12-03 : validation P2 (Sonnet) 0/0/3/5, remédiée. M1 (seuls `auto` et `pre-import` se téléchargent, `pre-upgrade` rend 404 ; test 6 réécrit), M2 (AC-6 : trois sites du manuel, règles 1 à 5 dont l'exception DST, désormais au manuel faute d'exception à CLAUDE.md), M3 (AC-7 : repli sur date impossible et société introuvable, `jeton_societe` partagée, mutations MUT-9 à MUT-14), LOW L1 à L5 appliqués (DRY, description exacte de la garde, horloge à compteur du test 7, instant fixé du test 3, mutations préfixées `MUT-` et ordonnées, `auto_backup.rs` ajouté aux fichiers). Décision annexe de la validation : pré-import alignée au téléchargement, **sous réserve** (Q3). Passe P3 suivante par un autre modèle (Opus).

## Décisions du Project Lead (2026-12-03)

Ces décisions lèvent les réserves de la section « Questions au Project Lead ».

- **Q1, société provisoire** : accord. Le nom prend `installation`, et le manuel d'administration écrit ce comportement.
- **Q2, plusieurs sociétés** : sans objet. Chaque société a sa propre instance de Kesh, et il n'y aura pas d'installation à plusieurs sociétés. Le manuel ne décrit donc aucune « limite » : il dit que le nom porte la société de l'installation.
- **Q3, sauvegardes téléchargées** : accord. Les sauvegardes automatiques et celles d'avant un import se téléchargent sous le nom `kesh-installation-<société>-<date>-<HHMM>`, à l'heure de Zurich. Leur nom sur le disque ne change pas.

### Q3 révisée par le Project Lead (2026-12-03, plus tard le même jour)

Cette révision **remplace** la Q3 ci-dessus, qui gardait le nom sur le disque.

- **Uniformité** : le nom de la société entre aussi dans le nom **sur le disque** des sauvegardes automatiques, d'avant import et d'avant mise à jour. Motif : avec plusieurs instances, éviter de confondre les fichiers. La forme proposée est `kesh-auto-<société>-AAAAMMJJTHHMMSSmmmZ.keshbackup` : l'instant reste en UTC à la milliseconde. Le téléchargement garde le nom lisible `kesh-installation-<société>-<date>-<HHMM>`, à l'heure de Zurich.
- **Les deux formes de nom sont reconnues**, l'ancienne et la nouvelle : liste, téléchargement et purge. Aucun effacement manuel : la règle de conservation purge les anciens fichiers à mesure que les nouveaux arrivent, et les deux formes se comptent ensemble.
- **Tri et purge par l'instant lu dans le nom**, jamais par l'ordre alphabétique. Le changement de nom de la société ne doit rien déranger. **La sauvegarde la plus récente est en haut de la liste.**
- **Tests exigés**, domaine des sauvegardes (P1 en cas de défaut) :
  - la purge ne supprime jamais un fichier plus récent qu'un fichier conservé ;
  - elle compte ensemble les deux formes de nom ;
  - un changement de nom de la société ne change ni l'ordre ni la purge ;
  - le plus récent est en tête de la liste.
