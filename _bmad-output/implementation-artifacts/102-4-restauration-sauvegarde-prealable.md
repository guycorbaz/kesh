# Story 102.4 : la procédure de restauration du manuel d'administration fait sauvegarder l'état présent d'abord (#2045)

Status: ready-for-dev

*Epic 102 (correctifs v0.26.1), quatrième story ; issue [#2045](https://github.com/guycorbaz/kesh/issues/2045), **P1** (perte de données possible), milestone v0.26.1, décision de Guy du 2026-12-10. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-4-restauration-sauvegarde-prealable`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration, aucun code, aucun test Rust : correctif du manuel seulement.** Validation à lancer par l'orchestrateur ; la ligne `102-4-… : ready-for-dev` de `sprint-status.yaml` s'ajoute après elle (laissée `backlog` ici).*

## Story

En tant qu'administrateur qui doit recharger une sauvegarde dans l'installation de ma société,
je veux que la procédure du manuel me fasse d'abord sauvegarder l'état présent, et le copier ailleurs,
afin qu'une erreur de fichier ou une restauration interrompue ne fasse pas perdre ce que j'ai saisi depuis la dernière sauvegarde.

## Le défaut, au code et au manuel (lus à `9eba79416`)

1. **La procédure** : `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, sous-section « Restauration depuis sauvegarde » (l. 98-124). Un seul `lstlisting` numéroté de 1 à 6 : (1) vérifier le SHA-256 du dump, (2) `docker compose stop kesh-api`, (3) `zcat … | docker compose exec -T mariadb … mariadb -u root`, (4) `rsync -a` du dossier des documents, (5) redémarrer, (6) `curl /health`. **Aucune étape ne sauvegarde l'état présent.**
2. **Pourquoi c'est une perte de données.** Le dump est écrit avec `--add-drop-database --databases kesh` (script de référence, l. 62) : le recharger **supprime la base `kesh` et la recrée**. Si le fichier est le mauvais (un dump plus ancien que prévu), ou si le rechargement s'interrompt à mi-chemin, tout ce qui a été saisi depuis ce dump est perdu, et rien ne permet de revenir. L'étape 4 (`rsync -a`) remplace de même, par nom, les fichiers du dossier des documents.
3. **Kesh ne le fait pas seul pour ce geste** (vérifié au code, `crates/kesh-api/src/`) :
   - le rechargement par `mariadb` passe **hors de Kesh** : aucun code de Kesh n'y intervient ;
   - la sauvegarde `backup/pre-upgrade/` (`pre_upgrade_backup.rs`, #847) n'est écrite qu'**au démarrage d'une version qui doit migrer la base** (manuel l. 947-955 : « il n'y a pas de sauvegarde quand aucune migration n'est à appliquer ») ; elle ne couvre pas une restauration ;
   - la sauvegarde automatique (`auto_backup.rs`, `backup/auto/`) est périodique, sur le même disque, et rien ne garantit qu'elle date d'avant la saisie à protéger ;
   - **l'import d'un `.keshbackup` par l'écran** (`routes/admin.rs`, `write_pre_import_backup`, l. 397 et 724-760) **écrit d'abord une sauvegarde de sécurité** (`kesh-pre-import-…keshbackup`, pièces comprises) et **refuse d'importer si elle échoue** (`AppError::AdminPreImportBackupFailed`, « jamais d'import sans backup réussi ») ; le manuel le dit déjà (l. 812, 866-876). C'est donc le **seul** chemin où Kesh sauvegarde avant d'écraser, et il ne concerne pas la procédure de la l. 98 ;
   - sur Synology, `kesh-restore.sh` prend **un dump de la base** dans `avant-restauration/` avant de recharger (manuel l. 642-708) ; il **ne copie pas** le dossier `documents/`.
4. **Les autres lieux, au grep** (`grep -rn -i "restaur\|keshbackup\|zcat" docs/manual/fr/chapitres --include=*.tex`, sur l'administration et l'utilisateur) : un seul autre texte décrit une restauration à étapes, et il porte déjà le geste. `mise-a-jour-de-kesh.tex:882-915` (« Revenir à la version précédente ») : l'étape 3 de la liste exige « d'abord un vidage de sécurité de la base actuelle » ; son bloc de commandes renvoie à « (cf. section Restauration) », qui portera désormais l'étape de la présente story : **rien à changer là**. `depannage.tex:92-93` demande une copie de l'état actuel avant toute restauration ; il est réécrit par la story 77-24 (voir plus bas). Le manuel utilisateur (`conseils-d-utilisation-au-quotidien.tex:62, 69`, `exports-de-souverainete.tex:76`, `annexes.tex:168`) parle d'essai de restauration sur une installation de test et renvoie à l'administration : **rien à changer**. Les passages de `le-serveur-mcp.tex` décrivent l'effet d'une restauration sur les données, non la procédure : **rien à changer**.

## Décision de conception

**Une étape « 0 » en tête, au plus simple, en langage clair, dans la procédure standard.** Elle précède l'arrêt de Kesh : l'export `.keshbackup` passe par l'écran, qui exige Kesh en marche. Elle ne promet que ce que le code fait : elle dit que **Kesh ne le fait pas seul pour ce rechargement**.

**Texte proposé** (à ajuster pour la langue, pas pour le fond), placé juste avant le `lstlisting`, sous la forme d'un avertissement `keshwarning`, et une ligne `# 0.` au début du `lstlisting` qui y renvoie :

> **Avant de remplacer la base, sauvegardez ce qui s'y trouve maintenant, et copiez-le sur un autre support** (un disque externe ou un autre ordinateur, pas le serveur de Kesh). Le fichier que vous allez recharger supprime la base actuelle et la recrée : si vous vous êtes trompé de fichier, ou si le rechargement s'interrompt, ce que vous avez saisi depuis cette sauvegarde est perdu, et rien ne le ramène. Kesh ne fait pas cette sauvegarde pour vous lors de ce rechargement. Faites, Kesh en marche :
> 1. **la base** : lancez le script de sauvegarde (§ *Script de sauvegarde mariadb-dump*) ; il écrit un nouveau fichier daté, sans toucher aux anciens ;
> 2. **le fichier d'installation** : *Administration → Sauvegarde complète*, puis téléchargez le `.keshbackup` ;
> 3. **le dossier des documents** : copiez-le tel quel.

Liste de commandes de l'étape 3 : la même copie que celle du manuel pour le dossier des documents (un `cp -a` du dossier désigné par `KESH_DOCUMENTS_DIR`, vers un dossier daté d'un autre support) ; la copie se fait **avant** le `docker compose stop` du listing. Le Dev Agent relit la sous-section « Script de sauvegarde » pour ne pas inventer de variable (`BACKUP_DIR`, `COMPOSE_DIR`) ni de chemin.

**Synology (une phrase, une seule)** : l'issue demande « le même geste dans la section Synology ». Le script `kesh-restore.sh` sauvegarde déjà la base ; il ne copie pas `documents/`, et « Écraser le dossier original » remplace aussi le dossier `docker` entier. Ajouter **une phrase** au paragraphe *Recovery depuis Snapshot* (l. 642-648) : copier d'abord le dossier `documents/` actuel sur un autre support, parce que le script ne sauvegarde que la base. Rien de plus (la recommandation « restaurer dans un nouveau dossier » reste telle quelle). *Variante écartée* : réécrire le paragraphe en une étape « 0 » numérotée : la liste est numérotée de 1 à 8 et le texte qui suit en cite les étapes (« étape 5 », « étape 6 »), on ne la renumérote pas.

**Ce que la story ne fait pas** : pas de script, pas de changement de `kesh-restore.sh` ni de la route d'import (la sauvegarde avant écrasement d'un dump rechargé à la main est un choix de procédure, pas un manque de Kesh), pas de réécriture du chapitre (c'est la 77-20), pas de nouvelle section, pas de « Depuis la version X ».

## Critères d'acceptation

1. **L'étape est en tête.** La procédure de « Restauration depuis sauvegarde » (l. 98-124) s'ouvre sur l'avis de sauvegarde de l'état présent (base, `.keshbackup`, dossier des documents), à copier sur un autre support, **avant** le premier `docker compose stop` ; le `lstlisting` porte sa ligne `# 0.`.
2. **Rien de faux.** Le texte dit que Kesh ne fait pas cette sauvegarde lors de ce rechargement ; il ne dit pas que `backup/pre-upgrade/` ou `backup/auto/` la remplacent ; il ne contredit pas l. 812 et 866-876 (l'import par l'écran, lui, sauvegarde seul).
3. **Synology.** Une phrase dit de copier d'abord `documents/` : le script ne sauvegarde que la base.
4. **Aucun autre texte à changer**, et le dire : `mise-a-jour-de-kesh.tex`, le manuel utilisateur et `le-serveur-mcp.tex` restent intacts, vérifiés au grep (voir « Le défaut », point 4).
5. **Manuel PDF** : vérifié à la release, **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), sur l'une des phrases de l'étape ; PDF non commités ici.
6. **Marqueurs** : `% R1215` en fin de ligne de l'avis, `% R1216` à la phrase Synology (bloc R1215 à R1219 de l'Epic 102 ; 102-3 a pris R1210 à R1214).

## Tâches

- [ ] **T0 — Recontrôles** : relire sur la tête de la branche `sauvegarde-et-restauration.tex:39-64, 98-124, 642-648, 812, 866-876, 947-955`, et le code cité (`routes/admin.rs:397, 724-760`) ; refaire le grep « Le défaut », point 4, sur `docs/manual/{fr,de,it,en}/` pour dire si les trois autres langues existent et portent la procédure (le manuel n'est tenu qu'en français : les traductions viendront plus tard, CLAUDE.md § 4-ter) ; vérifier que la 77-20 n'a pas été fusionnée (`git log origin/main -- docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`) ; **sinon**, appliquer la fiche à son texte.
- [ ] **T1 — Étape 0** : `sauvegarde-et-restauration.tex`, avis `keshwarning` avant le `lstlisting` de l. 98-124, ligne `# 0.` au début du listing, marqueur `% R1215` ; phrase du dossier des documents d'après la sous-section « Stratégie recommandée » (l. 17), sans variable ni chemin neufs.
- [ ] **T2 — Synology** : une phrase au paragraphe *Recovery depuis Snapshot*, marqueur `% R1216`.
- [ ] **T3 — Contrôle de cohérence** : `grep -n "avant la restauration\|sauvegarde de l'état\|avant-restauration" docs/manual/fr/chapitres/administration/*.tex` ; relire `depannage.tex:92-93` pour que les deux textes ne se contredisent pas (aucune modification de ce fichier : il est à la 77-24) ; le contrôle PDF est à la release.
- [ ] **T4 — Notes de version** : l'entrée de la fiche (ci-dessous) ; le `CHANGELOG.md` s'assemble à l'intégration, non ici.
- [ ] **T5 — Gate** : documentation seule, **aucun code** : ni `cargo`, ni `npm`, ni E2E. Contrôle = `grep` et relecture ; PDF régénéré à la release (`make fr`).

## Conflit possible avec la story 77-24, et avec la 77-20

- **77-24** (`origin/story/77-24-admin-depannage-maintenance`, fiche seulement : aucun `.tex` modifié à ce jour) réécrit `depannage.tex`. Elle ne touche **pas** `sauvegarde-et-restauration.tex` : sa table des renvois (« 77-20 (A7 Sauvegarde) ») lui laisse `:98-124`. **Aucun conflit de texte.** Elle ne pose **pas** la phrase de la présente story : elle demande, dans `depannage.tex`, « copier » avant de restaurer (S1, S6) et **renvoie** à « Sauvegarde et restauration » pour la procédure, qu'elle ne redéfinit pas. La phrase de la 102-4 est **dans `sauvegarde-et-restauration.tex`, portée par la 102-4**.
- **77-20** (`backlog`, pas commencée) réécrit tout le chapitre, ce passage compris. Sa fiche, ou son dev, doit **reprendre l'étape 0 de la 102-4 telle qu'elle est entrée dans `main`** (la 77-24 le note déjà : « legs à la 77-20 », qui y trouvera #2045 résolue) : c'est un message à l'orchestrateur, à passer à la 77-20 au moment où elle est rédigée. **La 102-4 est au passage dans la v0.26.1 : à la fusion de la 77-20, la phrase est déjà là.**

## Version, migration, contrat de l'API

- **Migration : aucune.** Release `c` (v0.26.1). **Contrat de l'API : inchangé.**

## Modules (règle de splitting)

Un fichier de manuel, aucun module de production. Règle non atteinte.

## Dev Notes

- **P1 et fiche** : #2045 est un P1 par la règle « perte de données » ; le correctif est une phrase. Ne pas l'élargir : un correctif du script ou de Kesh serait une autre story.
- **Pourquoi avant le `stop`** : l'export `.keshbackup` se prend par l'écran (Kesh en marche), et le script de sauvegarde lit la base par le conteneur MariaDB, qui reste en marche à l'étape 2 (seul `kesh-api` s'arrête).
- **Angle mort assumé** : le script de sauvegarde du manuel purge ses fichiers de plus de 30 jours (`find … -mtime +30 -delete`) ; le fichier qu'il écrit à l'étape 0 est neuf, il n'est pas purgé par ce passage. Un administrateur qui lance la restauration depuis un dump de plus de 30 jours trouve le sien déjà purgé : cas hors périmètre, écrit, non codé.
- **Rappel** : jamais de `mkdir`/copie sur `~/kesh/` ; la recette, s'il y en a une, se joue sur une installation jetable.

## Notes de version

*Corrigé* : le manuel d'administration, procédure « Restauration depuis sauvegarde », fait sauvegarder l'état présent (base, fichier d'installation, dossier des documents) et le copier sur un autre support avant de recharger un dump ; une restauration ratée ne perd plus ce qui avait été saisi depuis. *(refs #2045)*

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur (la ligne de `sprint-status.yaml` s'ajoute ensuite, `ready-for-dev`).
