# Prompt de la passe de validation P8 — fiche 77-24 (Dépannage, Maintenance)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** (P1 Opus 0/2/5/6, P2 Sonnet 0/0/4/6, P3 Opus 0/1/4/10, P4 Sonnet 0/0/4/9, P5 Opus 0/2/4/9 (variante simple imposée : définition unique de « copier » en F4, sauvegarde avant restauration en S6, legs à la 77-20 par l'issue #2045 et à la 77-21) ; décision de Guy du 2026-12-10 : S6 réduit aux mesures conservatoires et à la demande d'aide, sans critère de restauration ; rapports P3 et P4 dans `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/`). La P1 a été remédiée en un lot (commit « remédiation de la validation P1 ») : **tout se cherche encore**, et en plus tu **contrôles la remédiation**. P6 Sonnet 0/1/5/7, P7 Opus 0/1/4/11, remédiée par un agent (commit f93e6255e) sous les décisions de Guy du 2026-12-10 : Q6 consigne seule (#2049) ; tout refus de démarrage et toute anomalie de la base ramenés à S6 (arrêter, ne rien toucher, demander de l'aide) avec renvoi à `sec:refus-demarrage` de la 77-18 (dépendance déclarée) ; phrase des tâches du NAS à S6. **Dernière passe permise (8/8)** : ce qu'elle trouve sera recontrôlé à l'étape 0 du développement. Ne propose pas de réintroduire une procédure (copie, restauration, SQL) : c'est le périmètre écarté par Guy.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-24-admin-depannage-maintenance.md` et son inventaire `77-24-inventaire-regles.md` (branche
`story/77-24-admin-depannage-maintenance`, partie de `origin/main` à `60e5e665a`, v0.25.1). Elle prépare la réécriture en langage clair des chapitres *Dépannage* et *Maintenance* du manuel d'administration
(`docs/manual/fr/chapitres/administration/depannage.tex` et `maintenance.tex`). **Rien ne se réécrit** : tu juges la fiche, tu ne touches à aucun fichier de production ni à aucun chapitre.

**Ce que ces chapitres ont de particulier** : un lecteur qui dépanne agit sur une production réelle, sous pression. Une commande fausse ou sans sauvegarde préalable écrase ou perd des données.
Un finding qui montre qu'une consigne de la fiche, ou du chapitre qu'elle prépare, ferait perdre ou écraser des données est un **HIGH au moins**.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation à synchroniser*, § *Ce qu'impose la production*),
`docs/manual/guide-de-redaction.md`, le fichier d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-24), les fiches modèles `77-23-admin-monitoring-conformite.md`
(avec `77-23-inventaire-regles.md`) et `77-17-admin-prerequis-installation.md`, puis la fiche à valider, son inventaire et les deux chapitres actuels.

## La remédiation de la P1 (à contrôler d'abord)

Relis `git log -p` du commit de remédiation, puis juge, au code et au manuel, chaque point (le défaut né d'un correctif compte comme un finding) :
H1 (S6 : tâche de sauvegarde suspendue ; Synology : copie du dossier `dump/` sans lancer `kesh-dump.sh`, `kesh-restore.sh` et `avant-restauration/` ; standard : dump hors de `/var/backups/kesh`, `umask 077`,
`pipefail`, « -- Dump completed » ; base illisible : copie du volume par conteneur temporaire, jamais `down -v`) ; H2 (S1 : « Échec des migrations » en trois lignes, `stop` d'abord ; relis les messages dans
`~/.cargo/registry/src/*/sqlx-core-0.8.6/src/migrate/error.rs`) ; M1 (`1130a96a1` sur `release/2026-12-11` : l'étape 0 et P1) ; M2 (sauvegarde = base et documents, seulement avant ce qui écrase) ; M3 ; M4
(D47 à D51, AC5 : chaque `exit(1)` de `main.rs` est-il au tableau ou couvert ? `grep -n "process::exit(1)" crates/kesh-api/src/main.rs`) ; M5 (Q4 supprimée : `administration/annexes.tex:74`) ; L1 à L6.
Les préconisations de S6 peuvent-elles elles-mêmes écraser ou perdre des données (un dump qui échoue sans erreur, un nom de fichier réutilisé, un volume copié pendant que MariaDB écrit, `umask`) ?
Recompte : 51 + 15 = 66 lignes ; 18 règles omises (D08, D10 à D13, D24, D25, D39, D47 à D51, M04, M05, M13 à M15) ; quatre questions Q1 à Q4.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends chaque ligne D01-D51 et M01-M15 : ouvre le fichier et la ligne cités, juge la classe (vraie, fausse, périmée, promesse non tenue, doublon, non établie, règle omise) et le
   sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding. Recompte : 51 + 15 = 66 ; 18 règles omises. Une ligne marquée « vraie » que le code dément
   est un finding HIGH.
2. **Règles omises.** Cherche au code les règles visibles que ni le texte actuel ni l'inventaire n'écrivent : les sorties `exit(1)` du démarrage de `crates/kesh-api/src/main.rs` (liste complète : en manque-t-il une ?),
   `config.rs` (`ConfigError`, tous ses variants et messages), `kesh-db/src/version.rs`, `pre_upgrade_backup.rs`, `auth/bootstrap.rs` (les six cas), `middleware/rate_limit.rs`, `routes/auth.rs`, `docker-compose.yml`,
   `docker-compose.prod.yml`, `scripts/synology/*.sh`. Une cause de non-démarrage que le tableau de S1 omet est un finding.
3. **Sécurité de la production (axe prioritaire).** Passe en revue **chaque commande** que les deux chapitres actuels contiennent et que la fiche garde ou ajoute (`tar`, `docker compose stop|restart|up`, `mariadb`,
   `OPTIMIZE`, `ANALYZE`, `mariadb-check`, `systemctl restart docker`, `daemon.json`, le script d'intégrité, la restauration, le reset du mot de passe) : écrit-elle, efface-t-elle, écrase-t-elle, arrête-t-elle le
   service ? La fiche (F4, AC4) impose-t-elle la sauvegarde **de la base** avant ? Les remèdes proposés (S6 : copie, dump, `chmod 600`, restauration ; T1 : bloc `logging:` et recréation du conteneur ; T2 par
   défaut) peuvent-ils eux-mêmes perdre des données ? La fausseté P1 (`tar` du dossier du compose) est-elle bien établie (`docker-compose.yml:25, 201`), et le remède suffit-il sur Synology, où la base est hors Docker ?
4. **Promesses.** Rejoue P1 à P10 sur les deux chapitres (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre promesse, « garanti », « obligatoire », « recommandé », « automatique », version,
   numéro d'issue ou d'epic, jargon, nom de tiers, citation de loi. Les dix sont-elles vraiment fausses ou non établies, ou la fiche en retire-t-elle une vraie (une règle visible vraie ne se retire jamais) ?
5. **Plan.** Six et quatre sections, gabarit en trois parties, un concept par section (S1 mêle-t-elle plus d'un concept : un tableau de causes de démarrage et des règles de mise à jour ? S5 et Q1 : la répartition
   avec *Premier démarrage* est-elle tenable ?), étiquettes (`sec:admin-reset` cité par `annexes.tex:18`), ce qui déménage, les renvois (un `\ref` vise-t-il une étiquette qui existe ? une étiquette citée existe-t-elle
   ailleurs ? aucun `\ref` vers le manuel utilisateur). Marqueurs : plages `R700`-`R799` et `R800`-`R849` **libres** (`grep -rhoE "\bR[0-9]{3,4}\b" _bmad-output docs crates`, et `git grep` sur les autres branches
   `story/77-*`) et cohérentes avec l'inventaire.
6. **Recoupements.** Le tableau de la fiche est-il complet et juste ? Relis `premier-demarrage.tex:45-145, 368-412`, `sauvegarde-et-restauration.tex` (script, test de restauration, DSM, sauvegarde avant mise à jour),
   `mise-a-jour-de-kesh.tex` (étiquettes citées, « Si une migration échoue au milieu »), `configuration.tex:311-381`, `installation.tex:100-110, 230-245, 305-315`, `monitoring-et-logs.tex`, `administration/annexes.tex:10-65`,
   `a-propos-de-ce-manuel.tex:60-80`. Y a-t-il un doublon ou une contradiction oubliés ? **La fiche ne modifie pas `securite.tex` (Epic 96) ni aucun chapitre voisin** : vérifie qu'aucune tâche ne l'y oblige.
   Lis `sprint-status.yaml` et les fichiers d'epic de `main` pour les Epics 81 à 88 et 94 à 98 : un recoupement manque-t-il ?
7. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` (G19, G25, G26, G29 ; tout garde qui lit les chapitres d'administration), `tests/configuration_transmise*` (borne Synology) : le plan et les règles
   respectent-ils chacune ? Une garde omise est un finding. Ne lance **pas** `cargo` : lis les gardes.
8. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : dépannage, démarrage, migration, break-glass, blocage de connexion, journal, backfill, numéro de client, MariaDB) : une issue ouverte couvre-t-elle
   une règle de la fiche ? Une promesse retirée a-t-elle une issue qui l'attendait ? D12 (collision de numéros de client) a-t-elle une issue ?
9. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper. Cherche
   les autres chapitres qui disent autre chose que la fiche sur le démarrage, le break-glass, la copie avant restauration, la rotation des journaux, `depends_on`, la version de MariaDB.
10. **Langage clair et mesure.** Rejoue `python3 -I scripts/langage-clair.py mesure|glossaire|structure` sur les deux chapitres (`--lignes 1-999`) et compare aux chiffres de la fiche (43 phrases, 5 au-dessus du seuil, plus
    longue 41 mots, 1 paragraphe de plus de 5 phrases, 16 erreurs de structure ; 19 phrases, 0 au-dessus, 3 erreurs). Un plan qui ne pourra pas tenir 25 mots par phrase (le tableau de S1) est-il signalé ?
11. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande ? Recompte tout décompte de la fiche (66, 51/15, 18, trois mentions de loi, une d'issue, deux de version, dix faussetés, dix sections)
    depuis la source, avec son périmètre. L'étape 0 liste-t-elle toute épreuve nécessaire, sur une installation **jetable** (jamais la base du NAS, `~/kesh/` en lecture seule) ?
12. **Questions.** Q1 à Q4 : la réponse par défaut est-elle sûre ? Une décision que la fiche prend seule revient-elle au Project Lead ? Q4 (écrire que redémarrer lève le blocage, recommandation inversée par la P1) est-elle sûre ?

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit (`scripts/synology/*.sh`, `scripts/recette-montee.sh`
compris, `docker`, `git commit`) ; **aucune** écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`) ; pas de sous-agent ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`,
`python3 -I scripts/langage-clair.py`. **Aucune commande des chapitres ne se rejoue sur une base** : tu les juges à la lecture.

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche, preuve citée (extrait du code), correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes
exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Tu relis tes propres « 0 » : un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.

## Rapport

Écris le rapport dans `/home/gcorbaz/devel/kesh-gate-logs/e77/77-24/validation-P8.md` (seul fichier écrit) : décompte C/H/M/L, findings avec preuve et remède, puis **axes exercés et non exercés**. Vérifie en particulier S6 réduit (décision de Guy) : plus aucun critère de restauration, mesures conservatoires justes pour une installation Docker standard et pour Synology (Hyper Backup, instantanés).
