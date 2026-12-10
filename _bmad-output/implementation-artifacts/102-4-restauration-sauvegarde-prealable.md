# Story 102.4 : la procédure de restauration du manuel d'administration fait sauvegarder l'état présent d'abord (#2045)

Status: ready-for-dev

*Epic 102 (correctifs v0.26.1), quatrième story ; issue [#2045](https://github.com/guycorbaz/kesh/issues/2045), **P1** (perte de données possible), milestone v0.26.1, décision de Guy du 2026-12-10. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-4-restauration-sauvegarde-prealable`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration, aucun code, aucun test Rust : correctif du manuel seulement.** Validation à lancer par l'orchestrateur ; la ligne `102-4-…` de `sprint-status.yaml` (ajoutée en `backlog` après la validation P1) passe à `ready-for-dev` à la fin de la boucle ; la story figure aussi au fichier d'epic.*

## Story

En tant qu'administrateur qui doit recharger une sauvegarde dans l'installation de ma société,
je veux que la procédure du manuel me fasse d'abord sauvegarder l'état présent, et le copier ailleurs,
afin qu'une erreur de fichier ou une restauration interrompue me laisse un moyen de retrouver ce que j'avais saisi depuis la dernière sauvegarde.

## Le défaut, au code et au manuel (lus à `9eba79416`)

1. **La procédure** : `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, sous-section « Restauration depuis sauvegarde » (l. 98-124). Un seul `lstlisting` numéroté de 1 à 6 : (1) vérifier le SHA-256 du dump, (2) `docker compose stop kesh-api`, (3) `zcat … | docker compose exec -T mariadb … mariadb -u root`, (4) `rsync -a` du dossier des documents, (5) redémarrer, (6) `curl /health`. **Aucune étape ne sauvegarde l'état présent.**
2. **Pourquoi c'est une perte de données.** Le dump est écrit avec `--add-drop-database --databases kesh` (script de référence, l. 62) : le recharger **supprime la base `kesh` et la recrée**. Si le fichier est le mauvais (un dump plus ancien que prévu), ou si le rechargement s'interrompt à mi-chemin, tout ce qui a été saisi depuis ce dump est perdu, et rien ne permet de revenir. L'étape 4 (`rsync -a`) remplace de même, par nom, les fichiers du dossier des documents.
3. **Kesh ne le fait pas seul pour ce geste** (vérifié au code, `crates/kesh-api/src/`) :
   - le rechargement par `mariadb` passe **hors de Kesh** : aucun code de Kesh n'y intervient ;
   - la sauvegarde `backup/pre-upgrade/` (`pre_upgrade_backup.rs`, #847) n'est écrite qu'**au démarrage d'une version qui doit migrer la base** (manuel l. 947-955 : « il n'y a pas de sauvegarde quand aucune migration n'est à appliquer ») ; elle ne couvre pas une restauration ;
   - la sauvegarde automatique (`auto_backup.rs`, `backup/auto/`) est périodique, sur le même disque, et rien ne garantit qu'elle date d'avant la saisie à protéger ;
   - **l'import d'un `.keshbackup` par l'écran** (`routes/admin.rs`, `write_pre_import_backup`, l. 397 et 724-760) **écrit d'abord une sauvegarde de sécurité** (`kesh-pre-import-…keshbackup`, pièces comprises) et **refuse d'importer si elle échoue** (`AppError::AdminPreImportBackupFailed`, « jamais d'import sans backup réussi ») ; le manuel le dit déjà (l. 812, 866-876). C'est donc le **seul** chemin où Kesh sauvegarde avant d'écraser, et il ne concerne pas la procédure de la l. 98 ;
   - sur Synology, `kesh-restore.sh` prend **un dump de la base** dans `avant-restauration/` avant de recharger (manuel l. 642-708) ; il **ne copie pas** le dossier `documents/`.
4. **Inventaire clos des procédures de restauration** (`grep -n -i "restaur\|zcat\|recharg" ` sur `sauvegarde-et-restauration.tex`, puis sur les autres chapitres d'administration et d'utilisation ; le manuel n'est tenu qu'en français, `de/it/en` ne portent aucune procédure : `grep zcat` vide). Une procédure **écrase l'installation sans que Kesh sauvegarde d'abord** : elle reçoit l'étape 0 ou un renvoi à elle. Les autres sont **sans objet**, dit ici.

   | # | Procédure | Écrase l'état présent ? | Traitement |
   |---|---|---|---|
   | 1 | `sauvegarde-et-restauration.tex` § *Restauration depuis sauvegarde* (l. 98-124, `zcat` + `rsync`) | oui, hors Kesh | **étape 0** (R1215, R1218) |
   | 2 | même chapitre, § *Recovery depuis Snapshot* (l. 642-707, `kesh-restore.sh`, « Écraser le dossier original ») | oui : le script prend un dump de la base, sur le même NAS, **sans `documents/`** | **renvoi à l'étape 0** (R1216) |
   | 3 | même chapitre, restauration du dossier du compose par **Hyper Backup** (l. 720) | oui : remplace `documents/` **avant** que l'on atteigne la procédure 2 | **renvoi à l'étape 0** (R1217) |
   | 4 | même chapitre, § *Importer (restaurer la même installation)* (l. 805-812) et *Restaurer depuis elle* (l. 866-876) | oui, mais **Kesh écrit seul** `kesh-pre-import-…` et refuse d'importer s'il échoue (`admin.rs:182`, `:724-760`) | sans objet |
   | 5 | même chapitre, § *Restaurer sur une nouvelle machine* (l. 957-985) | non : cible neuve ou presque vide, et l'import écrit sa sauvegarde de sécurité (l. 984) | sans objet |
   | 6 | même chapitre, § *Test de restauration périodique* (l. 126-165) et *Répétition de clôture* (l. 173-381) | non : instance de test, copie isolée | sans objet |
   | 7 | `mise-a-jour-de-kesh.tex:882-915` (« Revenir à la version précédente ») | oui, mais l'étape 3 exige déjà « d'abord un vidage de sécurité de la base actuelle » et renvoie à *Restauration* | **rien à changer** (hérite de l'étape 0 par le renvoi) |
   | 8 | `mise-a-jour-de-kesh.tex:46, 687`, `depannage.tex:22, 92-93` (renvois à « restaurer depuis sauvegarde ») | renvois, pas de procédure ; `depannage.tex:92-93` est réécrit par la 77-24 | **rien à changer** ici |

   Le manuel utilisateur (`conseils-d-utilisation-au-quotidien.tex:62, 69`, `exports-de-souverainete.tex:76`, `annexes.tex:168`) parle d'essai de restauration sur une installation de test : sans objet. `le-serveur-mcp.tex` décrit l'effet d'une restauration, non la procédure : sans objet. **Huit entrées, trois reçoivent un texte** (1, 2, 3).

## Décision de conception

**Variante la plus simple** (règle « les cas rares s'écrivent, ils ne se codent pas » ; décisions de Guy du 2026-12-10 : les procédures de copie sont à la 77-20, la situation grave se traite en arrêtant Kesh, sans rien toucher, et en demandant de l'aide). La fiche ne décrit **aucune commande de copie** (ni `cp -a`, ni `sudo`, ni variable d'hôte) : elle emploie le bouton qui existe déjà, et pour le reste elle écrit une règle.

**Étape 0, Kesh en marche** : *Administration → Sauvegarde complète* (entrée de menu `nav-admin-backup`, `messages.ftl:2504`), bouton **« Exporter toute l'installation »** (`AdminBackupPanel.svelte:125`) ; il écrit un `.keshbackup` qui emporte **la base et les pièces justificatives** (`routes/admin.rs`, `write_keshbackup(&export, &documents, …)`, l. 78-81 ; description de l'écran : « la société, les utilisateurs, les données système et les pièces justificatives »). Le fichier se range **hors du dossier des sauvegardes** (celui que le script purge à 30 jours) **et hors du serveur de Kesh** (autre disque ou autre ordinateur). Un `.keshbackup` est un secret (manuel, l. 182).

**Kesh ne fonctionne plus, ou ne démarre plus** (corruption, `depannage.tex:91-92` : « Arrêter immédiatement l'instance ») : **on ne relance pas Kesh pour exporter**, et la fiche **n'improvise aucune copie**. La procédure de copie complète vit à la 77-20 (`sprint-status.yaml:1529`, `backlog`) : **elle n'est pas dans `main`**, donc rien à citer. Règle écrite à la place : **« Ne restaurez pas à la main sans une copie complète de l'installation (base et dossier des documents). Si vous ne savez pas la faire, arrêtez, ne touchez à rien et demandez de l'aide. »** *Retenu parce que* : la copie des documents dépend de l'hôte (`KESH_DOCUMENTS_DIR` vaut `/data/documents` dans le conteneur, `./documents` ou `KESH_DOCUMENTS_HOST_DIR` sur l'hôte ; fichiers de `root`), qu'aucune commande ne l'est au manuel et que l'inventer sans l'éprouver sur une installation jetable serait une promesse non vérifiée ; la 77-20 la porte (décision de Guy du 2026-12-10, citée par la 77-24, fiche l. 110 : « la 77-20 possède aussi toutes les procédures de copie des sauvegardes »). **Message à la 77-20** : reprendre l'étape 0 telle qu'entrée dans `main`, y ajouter la procédure de copie quand Kesh est arrêté, et lever alors la règle de renvoi.

**M3 sans objet.** Aucun dump n'est plus écrit par l'étape 0 : le script de sauvegarde n'est pas relancé, donc **rien n'écrit dans `/var/backups/kesh`** et la purge à 30 jours (`find … -mtime +30 -delete`, script l. 76-77) ne frappe ni le dump à recharger, ni la copie de l'étape 0 (rangée ailleurs par consigne). L'ancien « angle mort » des Dev Notes est retiré.

**Texte proposé** (à ajuster pour la langue, pas pour le fond), en `keshwarning` juste avant le `lstlisting` de la procédure 1, ligne `# 0.` au début du listing (R1218) :

> **Avant de remplacer la base, sauvegardez ce qui s'y trouve maintenant.** Le fichier que vous allez recharger supprime la base actuelle et la recrée : si vous vous êtes trompé de fichier, ou si le rechargement s'interrompt, ce que vous avez saisi depuis cette sauvegarde est perdu, et rien ne le ramène. Kesh ne fait pas cette sauvegarde pour vous lors de ce rechargement.
> - **Kesh fonctionne** : *Administration → Sauvegarde complète*, bouton **« Exporter toute l'installation »** (la base et les pièces justificatives). Rangez le fichier **hors du dossier des sauvegardes et hors du serveur de Kesh** (un disque externe, un autre ordinateur) : c'est un secret. Ne relancez jamais Kesh seulement pour faire cet export.
> - **Kesh ne fonctionne plus ou ne démarre plus** : ne restaurez pas à la main sans une copie complète de l'installation (la base et le dossier des documents). Si vous ne savez pas la faire, arrêtez, ne touchez à rien et demandez de l'aide.

**Procédure 2 (Synology, R1216), une phrase** au paragraphe *Recovery depuis Snapshot* (l. 642-648) : *si Kesh fonctionne encore, faites d'abord l'étape 0 de « Restauration depuis sauvegarde » (le script ne sauvegarde que la base, dans `avant-restauration/` **sur le même NAS**, et jamais `documents/`) ; sinon, la même règle.* **Écart avec l'issue #2045**, qui demande « le même geste dans la section Synology » (copie sur un autre support) : le dump de `avant-restauration/` reste sur le NAS, il ne le remplace pas, d'où le renvoi à l'export rangé ailleurs ; la fiche le dit en une ligne. **Procédure 3 (Hyper Backup, R1217)** : la phrase de la l. 720 reçoit le même renvoi, **avant** « arrêt de kesh-api » : restaurer le dossier du compose remplace aussi `documents/`.

**Variante écartée** : une étape « 0 » numérotée dans la liste des huit points de *Recovery* : le texte qui suit en cite les étapes (« étape 6 » l. 644 ; « étape 4 » l. 720 ; « étape 5/6 » l. 673 renvoient à la liste du script `kesh-restore.sh`, non aux huit points) ; on ne renumérote pas.

**Ce que la story ne fait pas** : pas de script, pas de changement de `kesh-restore.sh` ni de la route d'import, pas de commande de copie des documents, pas de réécriture du chapitre (77-20), pas de « Depuis la version X ».

## Critères d'acceptation

1. **L'étape est en tête.** La procédure 1 s'ouvre sur l'avis ci-dessus (les deux cas : Kesh fonctionne, Kesh ne fonctionne plus), **avant** le premier `docker compose stop` ; le `lstlisting` porte `# 0.`.
2. **Rien de faux.** Le texte dit que Kesh ne fait pas cette sauvegarde lors de ce rechargement ; il ne dit pas que `backup/pre-upgrade/` ou `backup/auto/` la remplacent ; il ne contredit ni `depannage.tex:92-93`, ni les l. 812 et 866-876 ; il ne donne aucune commande de copie ; il ne promet pas que rien ne se perd.
3. **Synology et Hyper Backup.** La phrase de la procédure 2 et celle de la l. 720 renvoient à l'étape 0, et la première dit que le dump de `avant-restauration/` est sur le même NAS et sans `documents/`.
4. **Inventaire clos** (huit entrées de « Le défaut », point 4) : chaque entrée est traitée ou dite sans objet ; `mise-a-jour-de-kesh.tex`, le manuel utilisateur et `le-serveur-mcp.tex` restent intacts, vérifié au `grep`.
5. **Manuel PDF** : vérifié à la release, **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), sur l'une des phrases de l'étape ; PDF non commités ici.
6. **Marqueurs** : bloc **R1215 à R1219** (fichier d'epic ; la 102-3 garde R1210 à R1214 ; aucune des branches `origin/story/102-*` n'emploie plus de R1211) : `% R1215` à l'avis, `% R1216` à la phrase Synology, `% R1217` à la phrase Hyper Backup, `% R1218` à la ligne `# 0.` du listing ; R1219 en réserve.

## Tâches

- [ ] **T0 — Recontrôles** : relire sur la tête de la branche `sauvegarde-et-restauration.tex:39-64, 98-124, 642-648, 720, 812, 866-876, 947-955`, et le code cité (`routes/admin.rs:78-81, 182, 397, 724-760`, `AdminBackupPanel.svelte:125`, `messages.ftl:2504`) ; refaire l'inventaire (point 4) ; vérifier que la 77-20 n'est pas fusionnée (`git log origin/main -- docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`) : **si elle l'est**, renvoyer à sa procédure de copie au lieu de la règle d'arrêt ; sinon, appliquer la fiche.
- [ ] **T1 — Étape 0** : avis `keshwarning` avant le `lstlisting`, ligne `# 0.`, marqueurs R1215 et R1218.
- [ ] **T2 — Synology et Hyper Backup** : une phrase chacune, R1216 et R1217.
- [ ] **T3 — Contrôle de cohérence** : `grep -n "avant la restauration\|avant-restauration\|Exporter toute" docs/manual/fr/chapitres/administration/*.tex` ; relire `depannage.tex:91-93` (aucune modification : 77-24) ; PDF à la release.
- [ ] **T4 — Notes de version** : l'entrée ci-dessous ; le `CHANGELOG.md` s'assemble à l'intégration.
- [ ] **T5 — Gate** : documentation seule, ni `cargo`, ni `npm`, ni E2E.

## Conflit possible avec la story 77-24, et avec la 77-20

- **77-24** (`origin/story/77-24-admin-depannage-maintenance`, fiche seulement) réécrit `depannage.tex`, pas `sauvegarde-et-restauration.tex` : aucun conflit de texte. Elle demande « copier » avant de restaurer et renvoie à « Sauvegarde et restauration » pour la procédure ; la règle de la 102-4 (Kesh arrêté : pas d'improvisation) va dans le même sens que sa S1.
- **77-20** (`backlog`) réécrit tout le chapitre : elle reprend l'étape 0 de la 102-4 telle qu'entrée dans `main` et y ajoute la procédure de copie (message de l'orchestrateur à passer à sa rédaction).

## Version, migration, contrat de l'API

- **Migration : aucune.** Release `c` (v0.26.1). **Contrat de l'API : inchangé.**

## Modules (règle de splitting)

Un fichier de manuel, aucun module de production. Règle non atteinte.

## Dev Notes

- **P1 et fiche** : #2045 est un P1 (perte de données) ; le correctif est une phrase et un renvoi. Ne pas l'élargir.
- **Pourquoi Kesh en marche** : l'export passe par l'écran ; si Kesh est arrêté, on ne le relance pas (règle d'arrêt).
- **Cas rare écrit, non codé** : un `.keshbackup` exporté est restauré par l'écran d'import, non par la procédure 1 ; il sert ici de copie de sécurité, la relecture du dump rechargé restant à l'administrateur.
- **Rappel** : jamais de copie ni d'écriture sur `~/kesh/` ; toute recette se joue sur une installation jetable.

## Notes de version

*Corrigé* : le manuel d'administration, procédure « Restauration depuis sauvegarde » (et ses renvois Synology et Hyper Backup), demande désormais d'exporter d'abord l'installation (« Exporter toute l'installation ») et de ranger le fichier hors du serveur ; si Kesh ne fonctionne plus, il dit de ne pas restaurer à la main sans copie complète et de demander de l'aide. Cette copie permet de retrouver ce qui avait été saisi depuis la dernière sauvegarde. *(refs #2045)*

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur.
- 2026-12-10 — validation P1 (Opus) 0/0/4/5 ; remédiée (variante simple : étape 0 = bouton « Exporter toute l'installation » rangé hors du dossier des sauvegardes ; Kesh arrêté = règle « pas de restauration à la main sans copie complète, sinon demander de l'aide », copie renvoyée à la 77-20 non encore fusionnée ; M2 et M3 sans objet, plus aucune commande de copie ni dump de l'étape 0 ; M4 : inventaire clos de huit procédures, trois traitées ; L1 : 102-4 ajoutée à l'epic et à `sprint-status.yaml`, marqueurs R1215-R1219 ; L2 note de version ; L3 citations (`admin.rs:182`, « étape 5/6 » = script) ; L4 écart Synology et 77-20 justifiés ; L5 bouton nommé).
