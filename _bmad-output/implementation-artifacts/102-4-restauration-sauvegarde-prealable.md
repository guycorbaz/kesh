# Story 102.4 : la procédure de restauration du manuel d'administration fait sauvegarder l'état présent d'abord (#2045)

Status: done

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
4. **Pas d'inventaire par procédure** (décision de Guy du 2026-12-10, variante simple). Le chapitre *Sauvegarde et restauration* porte toutes les procédures qui écrasent l'installation (restauration depuis sauvegarde, *Recovery* Synology, Hyper Backup) : **un avis en tête du chapitre les couvre toutes**, et **un renvoi** depuis le chapitre *Mise à jour* couvre ses retours en arrière. Les procédures elles-mêmes ne changent pas.

## Décision de conception

**Variante simple** (décision de Guy du 2026-12-10, au premier recyclage de la fiche : la validation P1 puis P2 trouvaient chaque procédure à retoucher). **Un seul avis `keshwarning`, en tête de la section « Sauvegarde et restauration »** (`sauvegarde-et-restauration.tex`, juste sous `\section{…}`, avant « Importance de la sauvegarde »), **et un renvoi d'une ligne** depuis `mise-a-jour-de-kesh.tex`. Aucune commande de copie (la 77-20 les porte), aucune étape insérée dans une procédure.

**Texte de l'avis** (cinq phrases courtes, version courte proposée par la validation P4 ; à ajuster pour la langue, pas pour le fond), `% R1215` en fin de ligne, hors de tout `lstlisting` :

> Sur une installation qui contient déjà des données, restaurer les remplace. Si Kesh fonctionne, exportez d'abord toute l'installation (\emph{Administration → Sauvegarde complète}, « Exporter toute l'installation »), vérifiez que l'écran n'annonce aucune pièce que le fichier n'a pas pu inclure, puis copiez le fichier hors du serveur. Il se réimporte dans une version compatible (paragraphe \emph{Compatibilité}), par \emph{Administration → Restaurer / Importer} (\S\ref{sec:backup-ui-keshbackup}) ou, si Kesh ne démarre plus, par le lien « Restaurer une sauvegarde » de l'assistant (\S\ref{sec:restauration-machine-neuve}). Si Kesh ne fonctionne plus et que vous n'avez aucune copie de la base et du dossier des documents, ne restaurez pas seul : demandez de l'aide. Pour revenir à la version précédente, suivez d'abord le chapitre Mise à jour (\S\ref{sec:mise-a-jour}).

**Renvois** (`mise-a-jour-de-kesh.tex`, **deux sites**, une ligne chacun, hors de tout `lstlisting`) :
- `% R1216` **au début de `\subsection{Revenir à la version précédente}`** (l. 882), avant le `lstlisting` dont la première commande est l'arrêt de Kesh : « Avant d'arrêter Kesh, lisez l'avis en tête de la section \emph{Sauvegarde et restauration} (\S\ref{sec:sauvegarde-et-restauration}). » (M1 de la P3 : c'est la procédure vers laquelle renvoient les retours des l. 153, 228, 273, 347, 371.)
- `% R1217` **gardé** sous `\subsection{Procédure de mise à jour standard}`, avant le `\begin{enumerate}` (l. 33) : « Avant toute restauration ou tout retour en arrière, lisez l'avis en tête de la section \emph{Sauvegarde et restauration} (\S\ref{sec:sauvegarde-et-restauration}). » Lu au texte, l'étape 1 (l. 36) prescrit des retours par la sauvegarde pour les 0.13.0, 0.13.1 et 0.13.3, et les paragraphes 0.13.x (l. 588, 678) n'envoient pas à `sec:revenir-version-precedente` : ce site protège ces retours-là.
- `% R1218` **sur `depannage.tex:22`** (« Migrations DB échouées… restaurer depuis sauvegarde ») : « Avant de restaurer, lisez l'avis en tête de la section \emph{Sauvegarde et restauration} (\S\ref{sec:sauvegarde-et-restauration}). » (M3 de la P3.)

La section n'a pas de `\label` (grep vide à `9eba79416`) : T1 en pose un, après contrôle qu'aucun n'existe.

**Faits de l'avis, vérifiés au code** (lus à `9eba79416`) :
- **Bouton et chemin** : menu `nav-admin-backup = Sauvegarde complète` (`messages.ftl:2504`) ; bouton « Exporter toute l'installation » (`AdminBackupPanel.svelte:125`, clé `messages.ftl:2507`).
- **L'import ramène l'état** : `nav-admin-restore = Restaurer / Importer` (`messages.ftl:2756`, route `/admin/restore`) ; l'import « remplace l'intégralité des données » par celles du fichier, pièces comprises pour un format 2 (manuel l. 805-812, 957-985 ; `admin.rs:78-81`, `write_keshbackup(&export, &documents, …)`) ; Kesh écrit d'abord seul `kesh-pre-import-…` (`admin.rs:182, 397`).
- **`files_not_included`** : l'export peut écarter une pièce absente, altérée, illisible ou incohérente et l'annonce à l'écran (`messages.ftl:2563`, `AdminBackupPanel.svelte:81-84`) ; d'où la demi-phrase « vérifiez que l'écran n'annonce aucune pièce que le fichier n'a pas pu inclure ».

**Les findings de la validation P2, un par un** (`kesh-gate-logs/e102/102-4/validation-P2.md`) :
- **M1** (renvoi Hyper Backup après l'écrasement) : **tombe** ; plus de renvoi à la l. 720, l'avis est en tête du chapitre, avant tout geste.
- **M2** (comment s'en servir) : **retenu**, intégré : la phrase dit d'importer le fichier par *Restaurer / Importer*.
- **M3** (R1218 dans un `lstlisting`) : **tombe** ; plus de listing modifié, les marqueurs vont en fin de ligne de texte.
- **M4** (inventaire non clos) : **tombe** ; plus d'inventaire.
- **L1** (« hors du dossier des sauvegardes ») : **retenu** : « copiez le fichier téléchargé hors du serveur ».
- **L2** (« arrêtez quoi ? ») : **retenu** : « ne restaurez pas seul : arrêtez-vous là ».
- **L3** (`KESH_ADMIN_IMPORT_MAX_MB`) : **ne tient pas en demi-phrase** : l'écran d'export l'annonce lui-même (`AdminBackupPanel.svelte:91-101`, message `admin-backup-exceeds-import-limit`). Cas rare non codé, **angle mort assumé** : le manuel le dit déjà (l. 912 et 967).
- **L4** (base vide ou perdue, rien à protéger) : **angle mort assumé** ; l'avis renvoie à « demander de l'aide » un cas que la procédure 1 traite, ce qui est prudent et ne fausse rien.
- **L5** (pièces non incluses) : **retenu** : la demi-phrase « vérifiez que l'écran n'annonce aucune pièce que le fichier n'a pas pu inclure ».

**Ce que la story ne fait pas** : pas de script, pas de changement de `kesh-restore.sh` ni de la route d'import, pas de commande de copie, pas de réécriture du chapitre (77-20), pas de modification des procédures, pas de « Depuis la version X ». Écart avec l'issue #2045 (qui demande aussi le geste à la section Synology) : l'avis en tête du chapitre couvre la section Synology et Hyper Backup, qui en font partie.

## Critères d'acceptation

1. **L'avis est en tête du chapitre** : un `keshwarning` de cinq phrases courtes au plus, du sens ci-dessus, juste sous `\section{Sauvegarde et restauration}`, avant tout `lstlisting`.
2. **Rien de faux** : la copie est celle de l'installation dans son état présent, et il ne contredit pas la procédure de retour du chapitre Mise à jour (l. 903 : vidage de sécurité de la base actuelle d'abord ; l. 907 : le retour perd la saisie faite depuis la mise à jour) : il y renvoie sans dire que la sauvegarde d'avant la mise à jour tient lieu de copie ; il nomme le bouton et les deux écrans comme au code ; il ne dit pas que `backup/pre-upgrade/` ou `backup/auto/` remplacent l'export ; il ne donne aucune commande de copie ; il ne promet pas que rien ne se perd.
3. **Trois renvois d'une ligne** : R1216 au début de « Revenir à la version précédente » (avant l'arrêt de Kesh) et R1217 sous « Procédure de mise à jour standard », dans `mise-a-jour-de-kesh.tex` (`grep -c` vaut 1 pour chacun) ; R1218 dans `depannage.tex` (ligne 22).
4. **Procédures intactes** : `git diff --stat origin/epic/102-correctifs-0261 -- docs/` ne montre que `sauvegarde-et-restauration.tex` (avis et `\label`), `mise-a-jour-de-kesh.tex` (deux renvois) et `depannage.tex` (un renvoi) ; aucun `lstlisting` touché ; manuel utilisateur intact. (La story modifie aussi sa fiche et `sprint-status.yaml`, hors de ce périmètre.)
5. **Manuel PDF** : vérifié à la release, **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), sur « Sur une installation qui contient déjà des données, restaurer les remplace » ; PDF non commités ici.
6. **Marqueurs** : `% R1215` à l'avis, `% R1216`, `% R1217` et `% R1218` aux renvois, **en fin de ligne, hors de tout `lstlisting`** ; R1219 en réserve (les autres branches `origin/story/102-*` n'emploient pas R1215+).

## Tâches

- [x] **T0 — Recontrôles** : relire le code cité (`admin.rs:78-81, 182, 397`, `AdminBackupPanel.svelte:81-101, 125`, `messages.ftl:2504, 2507, 2563, 2756`) ; `grep -rn "label{sec:sauvegarde-et-restauration" docs/manual/fr` (vide attendu) ; vérifier que la 77-20 n'est pas fusionnée (`git log origin/main -- docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`) : si elle l'est, renvoyer à sa procédure de copie dans l'avis.
- [x] **T1 — L'avis** : `keshwarning` sous `\section`, `\label{sec:sauvegarde-et-restauration}`, `% R1215`.
- [x] **T2 — Les renvois** : `mise-a-jour-de-kesh.tex` (`% R1216` avant l'arrêt de Kesh de « Revenir à la version précédente », `% R1217` à la procédure standard) et `depannage.tex:22` (`% R1218`).
- [x] **T3 — Contrôle** : `grep -n "R121[5-8]" docs/manual/fr/chapitres/administration/*.tex` (une ligne chacun, hors `lstlisting`) ; `git diff --stat origin/epic/102-correctifs-0261 -- docs/` conforme à l'AC4 ; PDF à la release.
- [x] **T4 — Notes de version** ; le `CHANGELOG.md` s'assemble à l'intégration.
- [x] **T5 — Gate** : documentation seule, ni `cargo`, ni `npm`, ni E2E.

## Conflit possible avec les stories 77-24 et 77-20

- **77-24** réécrit `depannage.tex` (branche `origin/story/77-24-admin-depannage-maintenance`, lue, non modifiée) : **recoupement** sur la ligne 22 (« Migrations DB échouées… restaurer depuis sauvegarde »), où la 102-4 pose le renvoi R1218. **La 77-24 doit garder ce renvoi** d'une ligne vers l'avis (message de l'orchestrateur à sa rédaction ; conflit textuel trivial, résolu par la seconde arrivée). Lu sur sa fiche (S1b, S6) : elle ramène tout message touchant la base ou les migrations à « arrêter Kesh, ne rien toucher, demander de l'aide », sans restauration à la main ; l'avis dit « ne restaurez pas seul… demandez de l'aide » quand il n'y a pas de copie : aucune contradiction, le renvoi précise seulement ce qu'une restauration remplace.
- **77-20** (`backlog`) réécrit tout le chapitre : elle reprend l'avis tel qu'entré dans `main` et y ajoute la procédure de copie quand Kesh est arrêté (message de l'orchestrateur à passer à sa rédaction).

## Version, migration, contrat de l'API

- **Migration : aucune.** Release `c` (v0.26.1). **Contrat de l'API : inchangé.**

## Modules (règle de splitting)

Un fichier de manuel, aucun module de production. Règle non atteinte.

## Dev Notes

- **P1 et fiche** : #2045 est un P1 (perte de données) ; le correctif est un avis et un renvoi. Ne pas l'élargir.
- **Angles morts assumés** : base vide ou perdue (L4 de la P2), export plus gros que `KESH_ADMIN_IMPORT_MAX_MB` (l'écran le dit), import dans une version aux tables différentes (l'écran d'import le refuse) ; **P3 L2** : l'avis ne dit pas quoi faire d'une pièce annoncée non incluse (l'écran la nomme ; le chapitre décrit ce que l'export écarte) ; **P3 L3** : « Toute restauration » vaut aussi, au texte, pour une installation jetable (test de restauration, répétition), où l'export préalable est sans objet : sans conséquence sur les données, non codé.
- **Rappel** : jamais de copie ni d'écriture sur `~/kesh/` ; toute recette se joue sur une installation jetable.

## Notes de version

*Corrigé* : le manuel d'administration ouvre le chapitre « Sauvegarde et restauration » par un avis : restaurer remplace les données déjà en place ; si Kesh fonctionne, exportez d'abord toute l'installation et gardez le fichier hors du serveur, pour pouvoir le réimporter ; si Kesh ne fonctionne plus et qu'il n'y a aucune copie de la base et des documents, ne restaurez pas seul et demandez de l'aide ; pour revenir à la version précédente, suivre d'abord le chapitre « Mise à jour ». Le chapitre « Mise à jour » y renvoie. *(refs #2045)*

## Dev Agent Record

Développement le 2026-12-10 (Opus 5.5). T0 : 77-20 non fusionnée dans `main` (aucun commit à son nom sur le fichier), aucun `\label{sec:sauvegarde-et-restauration}` existant (posé en T1), paragraphe *Compatibilité* présent (l. 803). T1-T2 : avis `keshwarning` sous `\section`, R1215 ; R1216 et R1217 dans `mise-a-jour-de-kesh.tex`, R1218 à `depannage.tex:22`, tous en fin de ligne, hors `lstlisting`. PDF administrateur compilé dans une copie hors dépôt (3 passes, 0 erreur) ; aplati : l'avis est en tête du chapitre 7, renvois résolus (§7), aucun `??`, aucun marqueur R12xx imprimé ; journal `kesh-gate-logs/e102/102-4/pdf-controle.log`. Garde de texte : `cargo nextest run -p kesh-api --test textes_coherents` (équivalent de `binary(textes_coherents)`, le filtre complet ayant échoué disque plein à l’édition de liens) : 49 passés, 0 échec ; journal `kesh-gate-logs/e102/102-4/garde-texte.log`. Aucun PDF commité, aucun code.

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur.
- 2026-12-10 — validation P1 (Opus) 0/0/4/5 ; remédiée (variante simple : étape 0 = bouton « Exporter toute l'installation » rangé hors du dossier des sauvegardes ; Kesh arrêté = règle « pas de restauration à la main sans copie complète, sinon demander de l'aide », copie renvoyée à la 77-20 non encore fusionnée ; M2 et M3 sans objet, plus aucune commande de copie ni dump de l'étape 0 ; M4 : inventaire clos de huit procédures, trois traitées ; L1 : 102-4 ajoutée à l'epic et à `sprint-status.yaml`, marqueurs R1215-R1219 ; L2 note de version ; L3 citations (`admin.rs:182`, « étape 5/6 » = script) ; L4 écart Synology et 77-20 justifiés ; L5 bouton nommé).
- 2026-12-10 — validation P2 (Sonnet) 0/0/4/5, premier recyclage ; variante simple décidée par Guy (un avis en tête du chapitre, un renvoi depuis la mise à jour).
- 2026-12-10 — validation P3 (Opus) 0/0/3/4 ; remédiée (renvois placés avant l'arrêt, copie précisée, renvoi depuis le dépannage). M1 : R1216 au début de « Revenir à la version précédente », R1217 gardé à la procédure standard (protège les retours 0.13.x, qui n'y passent pas) ; M2 : phrase 3 précisée (état présent ; sauvegarde d'avant la mise à jour en tient lieu), l. 228-230 non contredites ; M3 : R1218 à `depannage.tex:22`, à garder par la 77-24 ; L1 « dans la même version de Kesh » (`IMPORT_SCHEMA_MISMATCH`, l. 228) ; L2 et L3 angles morts ; L4 AC4.
- 2026-12-10 — validation P4 (Sonnet) 0/0/2/5 ; remédiée (version courte de l'avis proposée par la passe, ajustée)
- 2026-12-10 — validation P5, passe ciblée (Haiku, commit `1d5eb33b1`) : 0/0/0/2 ; L1 (« dans la version qui l'a écrit » trop strict : l'import accepte une version aux mêmes tables et colonnes) corrigé par l'orchestrateur en « dans une version compatible (paragraphe Compatibilité) », vérifié par grep ; L2 (phrases 2 et 3 longues) accepté. **Validation close** : P1 Opus 0/0/4/5 ; P2 Sonnet 0/0/4/5 (premier recyclage, variante simple décidée par Guy : un seul avis en tête du chapitre, des renvois d'une ligne) ; P3 Opus 0/0/3/4 ; P4 Sonnet 0/0/2/5 (version courte de l'avis) ; P5 ciblée Haiku 0/0/0/2. Statut `ready-for-dev`.
- 2026-12-10 — Développement : avis, trois renvois, contrôle PDF et garde de texte verts ; statut `review`.
- 2026-12-10 — revue de code P1 (Opus) : 0/0/1/3. M1 (le lien « Restaurer une sauvegarde » de l'assistant n'existe que sur une installation neuve, `onboarding/+page.svelte:76-81`, prémisse lue) : l'avis dit « sur une installation neuve ». L3 : l'ancien `.env` nommé. L2 : « section Mise à jour de Kesh », sans « d'abord ». L1 : phrase de la tâche 5 alignée sur l'avis livré. Remédiation de l'orchestrateur, à passer en revue ciblée.
- 2026-12-10 — revue P2 ciblée (Haiku, commit `29026cd27`) : 0/0/0/0 ; PDF recompilé hors dépôt, aucun `??`. **Revue close** : P1 Opus 0/0/1/3 (remédiée par l'orchestrateur), P2 ciblée Haiku 0/0/0/0. Story manuel seulement : garde `textes_coherents` 49/49 ; ni gate Rust ni E2E (aucun code exécutable touché, CLAUDE.md § Test Locally First). Statut `done`.
