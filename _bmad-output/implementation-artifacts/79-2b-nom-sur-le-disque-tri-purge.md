# Story 79-2b-nom-sur-le-disque-tri-purge : Le nom sur le disque porte la société ; un renommage unique au démarrage ; le tri et la purge se font par l'instant du nom (#1847)

Status: drafted (validation depuis P1)

## Story

En tant qu'**administrateur** qui tient plusieurs instances de Kesh,
je veux que les sauvegardes automatiques, d'avant import et d'avant mise à jour **portent le nom de leur société sur le disque**, sous **une seule forme**,
et que **la liste et la purge se règlent sur la date lue dans le nom**,
afin de ne jamais confondre deux instances, et que la purge ne supprime jamais une sauvegarde plus récente qu'une sauvegarde conservée.

- Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3, `enhancement`). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Fille de la 79-2** (statut `split`), avec la **79-2a** (nom au téléchargement). **Les deux filles sortent dans la même release** (décision du Project Lead du 2026-12-03). **Dépend de la 79-2a**, qui pose `jeton_de_societe` et `instant_du_nom_sauvegarde` ; la 79-2b s'écrit après elle, sur sa branche. Deux points de la 79-2a s'alignent sur cette fiche (§ *La société de l'installation* et § *Ce que la 79-2b réécrit de la 79-2a*).
- **Domaine des sauvegardes : tout défaut de purge, de reconnaissance ou de renommage est un P1** (CLAUDE.md, § *Ce qu'impose la production*). **Gate complet obligatoire**, y compris en cours de boucle de revue.
- **Aucune migration** : `last_success_file` et `last_complete_file` sont en `varchar(255)`, le plus long nom d'une sauvegarde d'avant mise à jour fait au plus 153 caractères. `kesh_version_min_required` ne bouge pas.
- **Modules touchés** : `kesh-api` (`main.rs`, `auto_backup.rs`, `pre_upgrade_backup.rs`, `routes/admin.rs`, `routes/backup_schedule.rs`, `util.rs`), `kesh-db` (une fonction du dépôt `backup_schedule`, sans migration) et le **frontend** (`features/admin-backup`, affichage de `takenAt`). Trois modules, sous la borne de cinq.

## Décisions du Project Lead qui fondent cette fiche

**2026-12-03**
- Le nom de la société entre dans le nom sur le disque des sauvegardes automatiques, d'avant import et d'avant mise à jour. Le téléchargement garde le nom lisible de la 79-2a.
- Tri et purge par l'instant lu dans le nom, jamais par l'ordre alphabétique ; la plus récente est en haut de la liste.
- Un dossier de sauvegardes par instance : le manuel le demande ; la purge compte ensemble toutes les sauvegardes du dossier.

**2026-12-04 : renommage unique au démarrage** (remplace la reconnaissance des deux formes, ses règles R1, R2, R7 et la transition de six mois)
- Au démarrage, Kesh **renomme une fois** chaque sauvegarde de **l'ancienne forme, sans société**, dans `auto/`, à la **racine de `KESH_ADMIN_BACKUP_DIR`** (là où s'écrivent les sauvegardes d'avant import : il n'existe pas de dossier `pre-import/`) et dans `pre-upgrade/` vers la nouvelle, avec la société de l'instance. `rename` est atomique ; un échec est journalisé et laisse le fichier tel quel. **Le démarrage ne peut jamais échouer pour cette raison.**
- Ensuite, Kesh **ne reconnaît qu'une seule forme, avec la société de cette instance**. Un fichier qui porte un autre jeton est ignoré et jamais purgé : la promesse du manuel tient.
- La liste affiche la **date inscrite dans le nom**, non la date de modification ; la plus récente est en haut.
- L'issue #1859 (retrait de la transition) devient sans objet : elle sera fermée par l'orchestrateur, avec la preuve.
- La recette de montée dépose d'anciennes sauvegardes, puis vérifie leur renommage, leur liste et leur purge.

**2026-12-04 : changement de nom de la société (Q1)**, application de la règle « les cas rares s'écrivent, ils ne se codent pas »
- Le démarrage ne renomme **que l'ancienne forme, sans société**. **Aucun renommage quand le nom de la société change** : les sauvegardes qui portent l'ancien nom sont ignorées et ne sont jamais purgées.
- Un fichier qui porte un autre jeton n'est jamais touché ; la promesse « jamais un fichier déposé à la main » tient sans exception.
- Le manuel le dit en une phrase : « Après un changement de nom de la société, les anciennes sauvegardes gardent leur nom ; elles n'apparaissent plus dans la liste et Kesh ne les purge plus : effacez-les à la main. »

**Décision de l'orchestrateur, à confirmer par le Project Lead (M3 de la validation P1 Opus de la réécriture)** : **le renommeur ne fait rien quand la société est absente ou provisoire**, comme sur une erreur de lecture (l'ancienne forme reste telle quelle, ignorée) ; elle est renommée au premier démarrage qui suit la mise en service. *Motif : renommer vers `installation` cacherait ces sauvegardes pour toujours après la mise en service, sur le chemin d'une reprise après sinistre.*

## La forme unique

| Type | Dossier | Forme (seule reconnue) |
|---|---|---|
| automatique | `auto/` | `kesh-auto-<société>-<AAAAMMJJTHHMMSSmmm>Z.keshbackup` |
| d'avant import | **racine** de `KESH_ADMIN_BACKUP_DIR` | `kesh-pre-import-<société>-<AAAAMMJJTHHMMSSmmm>-<pid>-<n>.keshbackup` |
| d'avant mise à jour | `pre-upgrade/` | `kesh-pre-upgrade-<société>-<AAAAMMJJTHHMMSSmmm>Z-<de>-to-<vers>.keshbackup` |

- **`<société>`** : le jeton de `jeton_de_societe` (79-2a : minuscules, `[a-z0-9-]`, 20 caractères au plus, sans tiret initial ni final, repli `installation`). L'instant est **en UTC à la milliseconde**.
- **Forme de jeton** (sous-expression `JETON`) : `[a-z0-9]` puis au plus 18 caractères de `[a-z0-9-]` finissant par `[a-z0-9]` (un caractère s'il est seul). Refus d'un jeton vide, d'un tiret initial ou final, de capitales, du `.partial`, de chiffres pleine chasse. Le jeton est en minuscules, alors que `T` et `Z` sont des capitales : l'instant se lit sans ambiguïté. `a--b` est accepté (l'écrivain n'en produit jamais) ; le test 12 le dit.
- **Une fonction unique de reconnaissance**, `nom_reconnu(nom, type) -> Option<NomReconnu { jeton, instant: Option<DateTime<Utc>> }>`, bâtie sur trois expressions à **captures** (jeton et instant), pour la forme avec société seule. `NOM_AUTO`, `NOM_PRE_IMPORT` et `NOM_PRE_UPGRADE` deviennent cette forme : plus aucune expression d'ancienne forme dans la liste, la purge, le téléchargement ni le seuil d'espace. `NOM_PRE_UPGRADE` passe en `pub(crate)` pour être partagé.
- **L'ancienne forme n'est lue que par le renommeur** (§ suivant), par trois expressions dédiées, commentées « permanente : un fichier d'avant cette version peut se trouver dans un dossier restauré ». Ne jamais les retirer.
- **`instant_du_nom_sauvegarde(nom) -> Option<DateTime<Utc>>`** : **la 79-2b la redéfinit** (celle de la 79-2a lit l'ancienne forme et se déclare transitoire ; elle lit ici la forme avec société, **pour l'automatique et l'avant import**). Elle repose sur `nom_reconnu` : elle en rend le champ `instant` (`NomReconnu.instant` est la lecture primaire, `instant_du_nom_sauvegarde` son enveloppe publique). C'est la seule lecture de l'instant, partagée par la liste, la purge, le téléchargement et le champ `takenAt`. `plus_grande_sauvegarde` ne lit que des tailles et reconnaît les trois formes par `nom_reconnu`.
- **`run_once` lit le jeton une seule fois** (`jeton_de_l_installation`) et s'en sert pour le nom écrit et pour la rétention du même tour.

## Ce que la 79-2b réécrit de la 79-2a (M4)

La 79-2a se développe la première ; la 79-2b **réécrit** ensuite, sur sa branche, ce qui suit (l'orchestrateur aligne la fiche 79-2a de son côté : elle est en validation et n'est pas touchée ici) :
- la **voie `company_id`** : `nom_de_la_societe(pool, company_id)` (lecture typée par `find_by_id`) est remplacée par `nom_de_la_societe_de_l_installation` (requête brute), pour l'export et pour le téléchargement ;
- les **tests de la 79-2a** qui reposent sur cette voie : le test 7 (d) (jeton forgé) et le test 7 (f), à réécrire sur la société de l'installation ;
- les **mutations de la 79-2a** MUT-13 et MUT-13b, à rejouer sur la nouvelle voie ;
- **`instant_du_nom_sauvegarde`**, redéfinie ici (§ précédent), avec ses tests de lecture de l'instant.

## La société de l'installation (P1-M2)

- **Une seule fonction**, `nom_de_la_societe_de_l_installation(pool: &MySqlPool) -> Result<Option<String>, sqlx::Error>`, **requête brute** `SELECT name FROM companies ORDER BY id LIMIT 1`, jamais le `Company` typé de `kesh-db`, qui peut nommer des colonnes encore absentes avant les migrations. Une **aide** `jeton_de_l_installation(pool) -> String` la compose avec `jeton_de_societe` : erreur ou ligne absente donnent `installation`, avec un `tracing::warn!` ; **elle n'échoue jamais** et ne rend jamais un `Refus`.
- **Elle est partagée par tous les écrivains** : le renommeur, `run_once`, `write_pre_import_backup`, la sauvegarde d'avant mise à jour, et, par alignement de la 79-2a (à reporter dans sa fiche par l'orchestrateur), le téléchargement et l'export, qui remplacent `nom_de_la_societe(pool, company_id)`. Chaque société a sa propre instance (décision du 2026-12-03) : la base n'en porte qu'une. Une base de test à deux sociétés prend la première, partout.
- Le renommeur **ne fait rien** dans trois cas, sans le moindre renommage : **erreur de lecture** (`warn!`), **société absente** et **société provisoire** (« (en cours de configuration) ») ; les deux derniers sans message d'alarme. Le repli `installation` ne sert qu'aux **écrivains** (jamais au renommeur). Décision de l'orchestrateur, à confirmer par le Project Lead (§ *Décisions*).
- **Installation neuve** (`FreshInstall` : la table `companies` n'existe pas encore) : le renommeur est sauté **sans message**, pas de `warn!` à chaque installation neuve.

## Le renommage au démarrage

**Où.** Dans `main.rs`, **après** le pool (étape 3) et le contrôle de version, **avant** la sauvegarde d'avant mise à jour (3c) et **avant** les migrations (4) : la lecture de la société se fait donc sur le schéma de la version de départ (requête brute), et la sauvegarde d'avant mise à jour, comme `plus_grande_sauvegarde`, ne voit déjà qu'une seule forme. Il passe aussi **avant** la boucle de fond (`auto_backup::spawn`, l. 547), donc avant la première sauvegarde automatique. La suppression des `.partial` (étape 2-bis, avant le pool) précède le renommeur : plus aucun `.partial` n'existe à ce moment ; le renommeur **ne touche d'ailleurs jamais un nom qui finit par `.partial`** (le test 5 le prouve sur un fichier déposé juste avant).

**Quoi.** `renommer_les_sauvegardes(pool, dossier_de_sauvegarde: &Path, jeton: &str, renommer: impl Fn(&Path, &Path) -> io::Result<()>) -> Renommage` (`auto_backup.rs`, appelée de `main.rs` avec `config.admin_backup_dir` et `std::fs::rename` ; **la fonction de renommage est injectée**, pour que le test 2 provoque un échec même sous root), pour chacun des trois dossiers (`auto/`, **la racine du dossier de sauvegarde** pour l'avant import, `pre-upgrade/`) :
1. liste les fichiers **réguliers** (`fichiers_reguliers`, lien jamais suivi ; à la racine, les sous-dossiers `auto/` et `pre-upgrade/` ne sont pas des fichiers réguliers et sont donc écartés) ;
2. pour chaque nom de **l'ancienne forme, sans société**, calcule le nom cible : le préfixe de type, le jeton courant, puis le reste du nom **inchangé** (instant, pid, compteur, versions) ; **planifie** (§ *Les noms gardés en base*) ;
3. après l'`UPDATE` en base, renomme par la fonction injectée (`std::fs::rename`), **dans le même dossier** (même système de fichiers : atomique) ;
4. ne touche à rien d'autre : un nom qui ne suit aucune forme, un `.partial`, un répertoire, **un nom de la nouvelle forme, quel que soit son jeton**.

**Collision.** Si le fichier cible existe déjà, le renommeur **n'écrase jamais** : `rename` n'est pas appelé (contrôle `symlink_metadata` du cible, puis `rename` ; la fenêtre de concurrence est nulle au démarrage, rien ne tourne encore) ; le fichier source reste tel quel, `tracing::warn!`, et il est **ignoré** ensuite (ancienne forme : ni listé, ni purgé).

**Échec.** Une erreur de `rename` (droits, disque en lecture seule) donne un `tracing::warn!` (nom, cause) et le fichier **reste tel quel** ; le renommeur continue avec les suivants et **rend un compte** `{ renommes, collisions, echecs }`, journalisé en `info` quand il n'est pas nul. Un dossier absent ou illisible compte pour zéro, journalisé. Aucune erreur ne remonte à `main` : **jamais un refus de démarrer**. La lecture de la société en erreur, société absente ou provisoire, ou `FreshInstall` : le renommeur n'est pas appelé (`warn!` seulement sur l'erreur), démarrage normal. **Base en erreur à l'`UPDATE`** : aucun `rename` (§ *Les noms gardés en base*).

**Les noms gardés en base, et l'ordre en trois temps (H2).** Un nom renommé qui est `last_success_file` ou `last_complete_file` de `_kesh_backup_schedule` se renomme **aussi en base**, sinon la protection par nom de la rétention (égalité exacte) se perd. L'ordre est **toujours** :
1. **planifier** les renommages (liste des paires ancien nom, nouveau nom), collisions écartées (cible existante : source laissée, journal) ;
2. **`UPDATE` en base** pour les paires planifiées : une fonction du dépôt `kesh-db` (`backup_schedule::renommer_les_fichiers`) applique **deux requêtes** (une par colonne : `UPDATE _kesh_backup_schedule SET last_success_file = <nouveau> WHERE last_success_file = <ancien>`, idem `last_complete_file`), sans toucher `version` ;
3. **ensuite seulement, les `rename`** des fichiers.

- **Base en erreur** (journal `warn!`) : **aucun fichier n'est renommé**. L'ancienne forme est ignorée, donc jamais purgée, et la protection par nom de `last_complete_file` reste vraie ; le démarrage suivant recommence.
- **`rename` en échec après l'`UPDATE`** : la base nomme un fichier absent ; l'écran affiche « introuvable » (sans danger) et le démarrage suivant achève le renommage (l'`UPDATE … WHERE <ancien>` ne trouve alors plus rien, le `rename` repart).
- Un fichier en échec ou en collision **n'entre pas dans la planification des noms en base** quand le refus est connu avant l'`UPDATE` (collision) ; un échec de `rename` n'est connu qu'après : cas ci-dessus.
- *Motif : l'ordre inverse laissait `last_complete_file` sur l'ancien nom pour toujours, et la purge pouvait effacer la seule sauvegarde complète.*

**Changement de nom de la société : angle mort assumé, écrit au manuel, non codé** (décision du 2026-12-04). Le renommeur ne touche pas aux fichiers d'un autre jeton, au démarrage comme en cours d'exécution : les sauvegardes de l'ancien nom sont **ignorées** (ni listées, ni comptées, ni purgées) ; l'administrateur les efface à la main. Aucun code ne lit, ne compare ni ne suit l'ancien nom.

**Idempotence.** Un second démarrage ne trouve rien à renommer : compte nul, aucune écriture.

## Règles de la purge, du tri et de la liste (domaine P1)

- **R1 — tri et liste par l'instant du nom.** `appliquer_la_retention` et `lister_les_sauvegardes` ne trient jamais par ordre alphabétique ni par date de modification. **Ordre : l'instant lu dans le nom.** La plus récente est en tête de la liste, pour l'automatique comme pour l'avant import. **Angle mort assumé** : deux noms de même instant à la milliseconde (cas qui ne fausse ni les comptes ni les données) ont un ordre non spécifié entre eux, sans test ; la purge ne supprime jamais un fichier d'instant strictement plus récent qu'un fichier conservé.
- **R2 — une seule forme, le jeton courant.** La rétention et la liste ne comptent que les noms de la forme unique **avec le jeton courant**. Un fichier d'un autre jeton (changement de nom de société, copie ou autre instance), ou de l'ancienne forme restée telle quelle après un échec ou une collision de renommage, est ignoré, jamais purgé ; le disque peut le garder, c'est le coût d'un renommage en échec, journalisé, ou d'un changement de nom, écrit au manuel. **Ignoré veut dire, pour l'utilisateur** : absent de la liste, non téléchargeable par l'écran, et, s'il est cité par `last_complete_file`, affiché « (introuvable sur le serveur) ». **Angle mort assumé (cas rare)** : un fichier de l'ancienne forme venu d'une **autre instance** prend le jeton de celle-ci au renommage (il est mal étiqueté) ; écrit au manuel (R3), non codé.
- **R3 — un dossier par instance.** La purge compte toutes les sauvegardes de la forme unique du dossier ; deux instances sur un même `auto/` se purgeraient l'une l'autre si elles portaient le même jeton. Le manuel le dit (AC-7).
- **R4 — un nom à date impossible** (`20251399T256199999Z`) satisfait la forme mais n'est **ni compté ni supprimé** (« en garder plus, jamais moins », C-31-1-88) ; la liste le met **en dernier**, sans `takenAt`. Son téléchargement relève de la 79-2a.
- **R5 — la protection par nom** (`last_complete_file`, `last_success_file`, le fichier qui vient d'être écrit) reste l'**égalité exacte du nom** ; **aucun nom n'est normalisé**. Le surplus se calcule sur tous les fichiers reconnus à date valide (`n − garder`) ; un fichier protégé est **sauté sans remplacement** : on en garde un de plus, jamais un plus récent n'est supprimé à sa place. Le test existant `partial_protege_la_derniere_complete` (« 2 conservées + la complète protégée » : `len == 3`) en est la garde de non-régression.
- **R6 — la lecture de la société ne fait jamais échouer une sauvegarde ni le démarrage** : `jeton_de_l_installation` rend `installation` sur toute erreur (§ *La société de l'installation*). Angle mort assumé : le cas « erreur SQL à la lecture de la société, sauvegarde par ailleurs réussie » ne se provoque pas (`build_keshbackup` lit aussi `companies`) ; le repli se prouve par une table `companies` vide, un nom provisoire et un pool fermé.
- **R7 — l'horloge qui recule** fait purger les sauvegardes les plus neuves (leur instant est plus ancien que d'autres) et garder celles datées du futur : comportement déjà actuel, angle mort assumé, écrit à côté du Dev Agent Record.

## Constat, à relire à l'étape 0 sur `origin/main` (fb291efc2)

**Écrivains** : `nom_de_sauvegarde` (`auto_backup.rs:627`, appelé l. 738 par `run_once`) ; `write_pre_import_backup` (`admin.rs:712`, nom l. 722-727, exemption `admin.rs = 1` de `date_du_jour_garde.rs`, à recompter si l'écriture change) ; `nom_de_fichier` (`pre_upgrade_backup.rs:342`, appelé l. 291).

**Lecteurs par expression** : `NOM_AUTO` (l. 69), lu par `nom_valide` (l. 300), `lister_les_sauvegardes` (l. 379-410), `download_backup` (`backup_schedule.rs:250-298`, l. 263), `appliquer_la_retention` (l. 571-595, `noms.sort()` l. 580) et `plus_grande_sauvegarde` (`pre_upgrade_backup.rs:248-256`) ; `NOM_PRE_IMPORT` (l. 75, `nom_valide` l. 301) ; `NOM_PRE_UPGRADE` (`pre_upgrade_backup.rs:67-71`, `plus_grande_sauvegarde` l. 251). Tests : `pre_upgrade_backup/tests.rs` (l. 421, 956-970) ; `nom_a_la_milliseconde_et_conforme` (`auto_backup.rs:1122`) ; la l. 1127 teste des chiffres pleine chasse (`２０`).

**Lecteurs par préfixe** (à garder, un test chacun) : `supprimer_les_partiels_au_demarrage` (l. 474-482), `ecrire` (l. 660), `admin.rs:274` (partiels d'avant import).

**Noms en base** : `run_once` (l. 797) via `record_success`, `backup_schedule.rs:93, 97, 187` ; dépôt `kesh-db` `backup_schedule.rs:261-273`.

**Appels** : la boucle de fond appelle `run_once` à la l. 871 (`un_tour`), `run_backup_now` aussi.

**Frontend** : `AutoBackupSection.svelte:535` affiche `formatBackupDate(backup.modifiedAt)` ; `ServerBackupItem` (`backup_schedule.rs:200`) porte `name`, `kind`, `sizeBytes`, `modifiedAt`.

**Manuel d'administration FR** (`docs/manual/fr/admin-manual.tex`) : l. 2623 (d'avant import), l. 2678 (rétention : « jamais un fichier déposé à la main »), l. 2692 (liste, « leur date »), l. 2704 (d'avant mise à jour), l. 3072 et l. 3589 (`kesh-pre-upgrade-…-<de>-to-<vers>`, à relire et à mettre à jour).

## Critères d'acceptation

- **AC-1** — **Cinq écrivains de noms, une seule fonction de jeton** : `jeton_de_societe` de la 79-2a, appelée sur la société de `nom_de_la_societe_de_l_installation`. Les trois écrivains sur disque (`run_once`, `write_pre_import_backup`, `nom_de_fichier`) posent la **forme unique** ; l'export et le téléchargement (79-2a) portent le même jeton. Chaque écrivain tire son nom d'**un seul instant**.
- **AC-2** — **Le renommage au démarrage** s'exécute à l'endroit décrit (après le pool, avant la sauvegarde d'avant mise à jour, les migrations et la boucle de fond) sur `auto/`, **la racine du dossier de sauvegarde** (avant import) et `pre-upgrade/` ; **ne fait rien** quand la société est absente, provisoire ou illisible ; **ordre : planifier, `UPDATE` en base, puis `rename`** (base en erreur : aucun fichier renommé) ; renomme **la seule ancienne forme** ; ne touche jamais un fichier d'un autre jeton ; **n'écrase jamais** (collision : journal, fichier laissé) ; sur échec : journal, fichier laissé, démarrage normal ; ignore les `.partial` ; renomme en base `last_success_file` et `last_complete_file` quand ils désignent un fichier renommé ; est idempotent.
- **AC-3** — **Une seule forme reconnue**, avec le jeton courant : `nom_reconnu` refuse l'ancienne forme, un autre jeton, un jeton vide, un tiret initial ou final, des capitales, un `.partial` et des chiffres pleine chasse. `plus_grande_sauvegarde` voit la forme unique des trois types.
- **AC-4** — `appliquer_la_retention` trie par l'instant du nom (R1), ne compte que le jeton courant (R2), respecte R4 et R5 ; elle ne supprime jamais un fichier plus récent qu'un fichier conservé (hors fichiers protégés).
- **AC-5** — `lister_les_sauvegardes` rend **la plus récente en tête** par l'instant du nom, pour l'automatique et l'avant import ; un nom à date impossible vient en dernier (R4).
- **AC-6** — **`takenAt`** : `ServerBackupItem` gagne un champ **facultatif** `taken_at: Option<DateTime<Utc>>` (JSON `takenAt`, RFC 3339 UTC), tiré de `instant_du_nom_sauvegarde`, absent d'un nom à date impossible. **Ajout non cassant** : aucun champ retiré, `modifiedAt` reste. Le frontend (`AutoBackupSection.svelte`, `backup-schedule.api.ts`, type TypeScript) **affiche `takenAt`**, avec repli sur `modifiedAt` quand il manque ; le tri suit l'ordre du serveur. `docs/api-external.md` : relire (la page ne documente pas `/admin/backups` ; sinon, rien).
- **AC-7** — **Manuel d'administration FR** (`docs/manual/fr/admin-manual.tex`), phrases de **25 mots au plus** (à recompter sur le fichier), sans « depuis la version X » ; chaque règle visible s'y écrit (CLAUDE.md, décision du 2026-12-01) :
  - **l. 2678 (rétention)** : la forme exacte `kesh-auto-<société>-AAAAMMJJTHHMMSSmmmZ` ; **une seule forme est reconnue** ; au démarrage, Kesh **renomme une fois** les anciens noms, sans société, vers la société actuelle, **une fois la société configurée** (tant qu'elle est absente ou provisoire, rien n'est renommé) ; un fichier qui ne peut pas être renommé reste tel quel, est ignoré et n'est jamais purgé ; **un fichier ignoré n'apparaît plus dans la liste et ne se télécharge plus par l'écran** ; **après un changement de nom de la société, les anciennes sauvegardes gardent leur nom ; elles n'apparaissent plus dans la liste et Kesh ne les purge plus : effacez-les à la main** ; **un ancien fichier venu d'une autre instance prend, au renommage, le nom de la société de celle-ci** ; le tri et la purge se règlent sur **la date lue dans le nom** ; un fichier dont la date du nom est impossible n'est ni compté ni supprimé ; la promesse « jamais un fichier déposé à la main » **se réécrit** : un nom qui ne suit pas la forme **avec la société actuelle** est épargné, un nom qui la suit est une sauvegarde de Kesh et se purge ;
  - **« Horloge du serveur déréglée » (l. 2694, « qui trie par nom »)** : réécrite, la purge trie par la date lue dans le nom ;
  - **« Revenir à la version précédente » (l. 3570)** : une phrase : le binaire précédent ignore les fichiers renommés, qu'il ne liste plus et ne purge plus ;
  - **un dossier de sauvegardes par instance** : ne jamais partager `backup/` entre deux instances (R3) ;
  - **liste (l. 2692)** : la sauvegarde la plus récente est en haut ; **la date affichée est celle inscrite dans le nom**, non celle du fichier ;
  - **le mot `installation`** remplace le nom de la société dans le fichier **que Kesh écrit** quand la société est illisible, encore « (en cours de configuration) », ou ne laisse **ni lettre de a à z ni chiffre** (79-2a) ; le renommage des anciens noms, lui, attend la société configurée ;
  - **l. 2623 (d'avant import), l. 2704 (d'avant mise à jour), l. 3072 et l. 3589** : la forme avec la société ; ces sauvegardes ne se purgent jamais.
  Le **PDF** ne se commite pas dans une branche de story ; le prompt de chaque passe nomme le manuel, PDF compris et aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
- **AC-8** — **Recette de montée** (`scripts/recette-montee.sh`, `docs/testing.md`) : le renommeur ne tourne **qu'au démarrage**, et le crochet `--apres` se joue **après** le démarrage du binaire neuf (et aussi en phase 5, sur la base de l'import) ; déposer les fichiers avant le démarrage ferait échouer le contrôle `NB_PRE -eq 0`. Le crochet, sous `PHASE_APRES=2`, fait donc **dans l'ordre** :
  1. `arreter_binaire` ;
  2. dépose d'anciennes sauvegardes (ancienne forme) dans `auto/`, **à la racine du dossier de sauvegarde** (avant import) et dans `pre-upgrade/` ;
  3. pose `last_complete_file` par SQL sur l'une d'elles ;
  4. `lancer_binaire …` puis `attendre_sante` ;
  5. vérifie : elles sont renommées vers la forme unique, `last_complete_file` suit, la liste (API) les montre dans l'ordre des dates inscrites, la plus récente en haut ; **« Sauvegarder maintenant » par l'API** déclenche la rétention, qui purge les plus anciennes dans l'ordre ;
  6. **redémarre une seconde fois** : rien n'est renommé (idempotence).
  À écrire aussi dans `docs/testing.md`. Journal dans `kesh-gate-logs/`. **Angle mort assumé** : la release sans migration n'écrit pas de sauvegarde d'avant mise à jour (`Plan::AJour`, `recette-montee.sh:823-827` exige un `pre-upgrade/` vide) ; la lecture de la société avant les migrations ne se recette de bout en bout qu'à la prochaine release à migration, et se prouve ici par le test 10.

## Tests à écrire en rouge d'abord

Les tests dont le comportement existe déjà sur `origin/main` sont des **gardes de non-régression, vertes d'emblée** : ils sont marqués (G).

1. **Renommage, succès** (`auto_backup.rs`, dossier temporaire) : dans les trois emplacements (`auto/`, **la racine du dossier** pour l'avant import, `pre-upgrade/` ; aucun `pre-import/` dans le test), des fichiers de l'ancienne forme, et un fichier d'un autre jeton ; après `renommer_les_sauvegardes`, ceux de l'ancienne forme portent le jeton courant, le reste du nom est inchangé, compte `{ renommes: n, 0, 0 }` ; **le fichier d'un autre jeton est intact** (nom et contenu).
2. **Renommage, échec** : un `rename` impossible, **par la fonction de renommage injectée** (un dossier en lecture seule n'empêche pas `rename` sous root) : journal, fichier laissé tel quel, autres fichiers renommés, aucune erreur rendue.
3. **Renommage, collision** : le nom cible existe déjà : jamais écrasé (contenu du cible intact), source intacte, compte `collisions = 1`.
4. **Idempotence** : deuxième appel, compte nul, dossier identique.
5. **`.partial`** : un `kesh-auto-<instant>Z.keshbackup.partial` (ancienne forme et nouvelle, **cette dernière avec un jeton qui commence par une lettre**, pour que `kesh-auto-2` ne le reconnaisse pas par hasard) n'est jamais renommé (G pour le nettoyage au démarrage par préfixe, `supprimer_les_partiels*`).
6. **Colonnes en base** (`#[sqlx::test(migrations = "../kesh-db/test-schema")]`, dépôt `kesh-db`) : `last_success_file` et `last_complete_file` renommés à l'ancienne forme → nouvelle forme ; un nom non renommé (échec ou collision) reste ; `version` inchangée. **Ordre (H2)** : pool fermé (base en erreur) : **aucun fichier renommé**, ancienne forme intacte ; `UPDATE` réussi puis `rename` injecté en échec : la base porte le nouveau nom, le fichier l'ancien, et un second appel achève le renommage. **Société absente ou provisoire** : le renommeur ne renomme rien. `FreshInstall` : sauté sans message.
7. **Purge par instant, jeu mêlé** (`appliquer_la_retention`) : jetons courants dont `2024-immo` et chiffres seuls, instants entrelacés, `garder = 4` ; **un fichier à date impossible, placé de façon à être purgé s'il était compté, est conservé (R4, MUT-8)** ; chaque instant supprimé est inférieur à chaque instant conservé ; un fichier d'un autre jeton et un fichier de l'ancienne forme sont ignorés et jamais supprimés.
8. **Protection** : un `last_complete_file` le plus ancien de tous est gardé, **sans remplacement** (on en garde un de plus) ; le surplus se prend parmi les suivants dans l'ordre des instants ; `partial_protege_la_derniere_complete` rejoué (G).
9. **Liste** (`GET /admin/backups`) : fichiers dont le mtime est l'inverse de l'instant du nom (`File::set_modified`) : ordre = instant du nom décroissant, pour `auto` et `pre-import` ; chaque élément porte `takenAt` ; un nom à date impossible vient en dernier, **sans `takenAt`**, listé, jamais compté ni supprimé. Vitest : `takenAt` affiché, repli sur `modifiedAt` quand il manque.
10. **Société de l'installation et repli** (R6) : `nom_de_la_societe_de_l_installation` sur une base à deux sociétés rend la première ; table `companies` vide → `installation` ; nom provisoire → `installation` ; **pool fermé** → `Err`, et `jeton_de_l_installation` rend `installation` ; `run_once` et l'écrivain d'avant import écrivent leur sauvegarde avec ce repli ; `sauvegarder_avant_migration` sur un plan *à appliquer* (`#[sqlx::test]`) écrit un nom avec jeton sur le schéma de départ, repli compris, **sans `Refus`**.
11. **Un seul jeton pour tous les écrivains** : pour une même société, l'export, le téléchargement, `run_once`, l'avant import et l'avant mise à jour portent le même jeton.
12. **Reconnaissance** (`nom_reconnu`, trois types) : acceptés : jeton de 20 caractères, avec chiffres et tirets, fait de chiffres, `a--b`, versions avec tirets (`0.17.0-rc1`) ; refusés : ancienne forme, jeton vide, tiret initial ou final, capitales, `.partial`, chiffres pleine chasse, jeton de plus de 20 caractères.
13. **Aller-retour entre l'écriture et la lecture** (M8) : sur le corpus de noms de société de la 79-2a (accents, `ß`, écriture non latine, signe initial, plus de 20 caractères, nom provisoire, `None`) et pour chacun des trois écrivains : l'expression accepte le nom écrit et `instant_du_nom_sauvegarde(nom) == Some(now)` (pour l'automatique et l'avant import), équivalent de `nom_a_la_milliseconde_et_conforme` pour la forme unique.
14. **Changement de nom de société**, en E2E : `run_once`, renommage de la société, `run_once` ; **redémarrage simulé** (`renommer_les_sauvegardes` avec le nouveau jeton) : les sauvegardes de l'ancien nom restent **intactes et ignorées** (ni listées, ni comptées, ni supprimées par la rétention), celles du nouveau jeton sont comptées seules.
15. **Téléchargement** (79-2a étendu) : automatique et d'avant import, forme unique → `kesh-installation-<société>-<date>-<HHMM>-<type>`, heure de Zurich tirée du nom ; l'audit garde le nom du disque.
16. **Seuil d'espace** : `plus_grande_sauvegarde` voit la forme unique des trois types (G sur le seuil existant, rejoué avec les nouveaux noms).
17. **Placement dans `main.rs`** (lecture de la source, comme `lancement_par_main_seulement`) : l'appel du renommeur se trouve **entre `check_downgrade_protection` et `sauvegarder_avant_migration`**, avant `auto_backup::spawn`, et le bloc ne contient ni `exit`, ni `?`, ni `expect`.

## Mutations à jouer

- ~~MUT-1~~ : **retirée, mutation équivalente** (trier la rétention par ordre alphabétique) : à jeton égal et à largeur fixe, l'ordre alphabétique des noms `kesh-auto-<J>-<AAAAMMJJ>T…Z` est l'ordre chronologique, et R4 exclut les dates impossibles ; aucun test ne peut la tuer. Le numéro n'est pas réutilisé. MUT-2 (la liste) reste valable.
- MUT-2 : trier la liste par mtime : le test 9 rouge.
- MUT-3 : le renommeur écrase un fichier cible : le test 3 rouge.
- MUT-4 : propager l'échec d'un `rename` (panique) : le test 2 rouge ; sous la forme « refus de démarrer » (`exit`, `?`, `expect` dans le bloc de `main.rs`) : le test 17 rouge.
- MUT-5 : renommer un `.partial` : le test 5 rouge.
- MUT-6 : ne pas renommer `last_complete_file` en base, ou toucher `version` : le test 6 rouge.
- MUT-7 : renommer deux fois (compte non nul au second appel, ou nom doublé de jeton) : le test 4 rouge.
- MUT-8 : compter ou supprimer un nom à date impossible : le test 7 rouge (fichier à date impossible placé pour être purgé s'il était compté) ; le test 9 pour l'ordre de la liste.
- MUT-19 : le renommeur renomme un fichier d'un autre jeton : le test 1 rouge.
- MUT-9 : normaliser le nom protégé, ou remplacer un fichier protégé par un plus récent : le test 8 rouge.
- MUT-10 : accepter un jeton vide, un tiret initial, ou l'ancienne forme, dans `nom_reconnu` : le test 12 rouge.
- MUT-11 : lire l'instant d'une forme avec société comme celui de l'ancienne (décalage de lecture) : les tests 7, 13 et 15 rouges.
- MUT-12 : propager l'erreur de lecture de la société dans `run_once`, dans l'écrivain d'avant import ou en `Refus` dans la sauvegarde d'avant mise à jour : le test 10 rouge.
- MUT-13 : le renommeur passe après la sauvegarde d'avant mise à jour ou après `spawn` : le test 17 rouge (placement dans `main.rs`).
- MUT-14 : calculer le jeton autrement dans un seul écrivain : le test 11 rouge.
- MUT-15 : `plus_grande_sauvegarde` ne reconnaît plus la forme unique : le test 16 rouge.
- MUT-16 : un écrivain produit un nom que l'expression refuse : le test 13 rouge.
- MUT-17 : un préfixe `kesh-auto-2` dans `ecrire` ou le nettoyage de partiels qui ne reconnaît plus la nouvelle forme : le test 5 rouge (jeton commençant par une lettre).
- MUT-18 : `takenAt` tiré du mtime : le test 9 rouge.
- MUT-20 : le renommeur lit `pre-import/` au lieu de la racine du dossier de sauvegarde : le test 1 rouge (H1).
- MUT-21 : ordre inverse (les `rename` avant l'`UPDATE` en base, ou `UPDATE` malgré une base en erreur) : le test 6 rouge (H2).

## Manuel, API, captures, notes de version

- **Manuel** : AC-7. **`docs/api-external.md`** : à relire (AC-6).
- **Captures** : la liste *Sauvegardes sur le serveur* (nouveaux noms, `takenAt` affiché, la plus récente en haut), sur une base de démonstration, thème clair, dans `kesh-gate-logs/`, jointes au Dev Agent Record et au prompt de la revue de code.
- **Notes de version** : « Au démarrage, Kesh renomme une fois les anciennes sauvegardes automatiques, d'avant import et d'avant mise à jour : elles portent désormais le nom de la société. La liste affiche la date inscrite dans le nom ; la purge se règle sur cette date. Gardez **un dossier de sauvegardes par instance**. Un fichier qui ne peut pas être renommé reste tel quel et n'est jamais purgé. Après un changement de nom de la société, les anciennes sauvegardes gardent leur nom ; Kesh ne les purge plus : effacez-les à la main. »

## Fichiers touchés

`crates/kesh-api/src/main.rs` (appel du renommeur), `crates/kesh-api/src/auto_backup.rs`, `crates/kesh-api/src/pre_upgrade_backup.rs` (et `pre_upgrade_backup/tests.rs`), `crates/kesh-api/src/routes/admin.rs` (l. 712-727), `crates/kesh-api/src/routes/backup_schedule.rs` (`takenAt`, téléchargement), `crates/kesh-api/src/util.rs`, `crates/kesh-db/src/repositories/backup_schedule.rs` (`renommer_les_fichiers`), `crates/kesh-api/tests/{admin_auto_backup_e2e,date_du_jour_garde}.rs`, `frontend/src/lib/features/admin-backup/*` (`AutoBackupSection.svelte`, `backup-schedule.api.ts` et leurs tests), `scripts/recette-montee.sh`, `docs/testing.md` (recette), `docs/manual/fr/admin-manual.tex`.

## Hors périmètre

Le nom téléchargé et le nom de l'export manuel (79-2a), hormis l'alignement sur la société de l'installation. Une purge automatique des sauvegardes d'avant import et d'avant mise à jour (aucune n'existe). Le retrait de l'ancienne forme : sans objet (le renommeur reste, #1859 à fermer).

## Change Log

- 2026-12-03 : fiche issue du découpage de la 79-2 (décision du Project Lead du 2026-12-03 au soir), à partir du complément P3 « Q3 révisée » et de la fiche mère.
- 2026-12-04 : P1 (Opus) 0/0/8/9 ; refonte selon la décision du Project Lead du 2026-12-04 (renommage unique au démarrage, forme unique, `takenAt`). Retirés comme sans objet : M1 (délai de six mois), M3 (R4 : un nom de la forme et d'un autre jeton n'est plus purgé tel quel, la promesse du manuel tient), M5 (le tri alphabétique ne compte plus plusieurs jetons), R7 (reconnaissance permanente des deux formes), la transition. Gardés : M2 (société de l'installation par requête brute partagée), M4 (surplus sans remplacement, R5), M6 (repli testé, test 10), M7 (recette, AC-8), M8 (test 13), L2 à L9. Ajoutés par la refonte : le renommeur et ses tests 1 à 6, `takenAt` (frontend entre dans les modules), Q1. Passe P1 suivante complète, par un modèle autre qu'Opus.
- 2026-12-04 : Q1 tranchée ; règle des cas rares appliquée. Retirés : le renommage d'un fichier d'un autre jeton (démarrage et changement de nom de société), la Q1 ouverte et sa recommandation, le tri à instant égal par le nom (devenu angle mort déclaré), le téléchargement d'un nom à date impossible (test 9, relève de la 79-2a), le « redémarrage renomme tout » du test 14 (devenu : l'ancien nom reste intact et ignoré). Ajoutés : la phrase du manuel sur le changement de nom (AC-7, notes de version), le test d'intégrité d'un autre jeton (test 1) et MUT-19. Gardés : purge sans suppression d'une plus récente, démarrage jamais bloqué, absence d'écrasement, renommage des colonnes `last_*_file`. Tests 1 à 16 inchangés en numérotation (aucun retiré, deux réécrits) ; mutations MUT-1 à MUT-18 inchangées, MUT-19 ajoutée. Passe P1 suivante complète, par un modèle autre qu'Opus.
- 2026-12-04 : validation P1 (Opus) 0/2/4/12 de la fiche réécrite, remédiée en un lot ; jouée par Opus après une première P1 Opus sur l'ancienne version (la règle d'alternance n'a donc pas été tenue ; la passe suivante sera **Sonnet**). HIGH : H1 (les sauvegardes d'avant import sont à la racine de `KESH_ADMIN_BACKUP_DIR`, pas dans `pre-import/` : sites, test 1, AC-2, AC-8 corrigés, MUT-20 ajoutée) ; H2 (ordre en trois temps : planifier, `UPDATE` en base, puis `rename` ; test 6 étendu, MUT-21 ajoutée). MEDIUM : M1 (MUT-1 retirée, déclarée équivalente) ; M2 (recette rejouée dans le crochet après arrêt et redémarrage du binaire, AC-8) ; M3 (phrases du manuel complétées ; **décision de l'orchestrateur, à confirmer par le Project Lead** : le renommeur ne fait rien quand la société est absente ou provisoire) ; M4 (§ *Ce que la 79-2b réécrit de la 79-2a* ; `instant_du_nom_sauvegarde` redéfinie ; la fiche 79-2a, en validation, n'est pas touchée : l'orchestrateur l'alignera). LOW L1 à L12 traités : chemin `admin-backup` ; MUT-8 vers le test 7 ; test 17 (placement, MUT-4 et MUT-13) ; jeton du test 5 commençant par une lettre ; fonction de renommage injectée (test 2) ; `FreshInstall` sauté sans message ; deux paragraphes du manuel ajoutés à AC-7 ; deux requêtes et non une ; commentaire de `sprint-status.yaml` ; L10 (fichier d'une autre instance) en angle mort écrit (R2, manuel) ; jeton lu une fois par `run_once` ; `NomReconnu.instant` et `instant_du_nom_sauvegarde` articulées. Décomptes recomptés sur la fiche : 17 tests, 20 mutations actives (MUT-2 à MUT-21, MUT-1 retirée). Passe P1 suivante complète, par **Sonnet**.
