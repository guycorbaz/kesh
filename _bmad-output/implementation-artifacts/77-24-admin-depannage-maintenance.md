# Story 77-24 : Manuel d'administration, « Dépannage » et « Maintenance » (#1507)

Status: drafted

*Fiche rédigée le 2026-12-09 (Opus 5.5), selon le gabarit des fiches 77-13, 77-17 et 77-23, dans le worktree `kesh-77-24`, branche
`story/77-24-admin-depannage-maintenance` (partie de `origin/main` à `60e5e665a`, v0.25.1, 77-16 et 77-23 fusionnées ; `main` reprise en `17c19f68a`, v0.26.0, le 2026-12-10). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de
production, aucun changement d'API.** Aucune compilation, aucun gate et aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture
seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-24-inventaire-regles.md`. Clé de `sprint-status.yaml` : `77-24-admin-depannage-maintenance`.*

## Story

En tant qu'administrateur dont Kesh ne démarre plus, dont la session est refusée ou dont les données semblent atteintes, je veux savoir quoi lire, quoi faire et dans quel ordre, afin de
ne rien écraser avant d'avoir sauvegardé.

En tant qu'administrateur, je veux savoir quelles tâches d'entretien Kesh demande vraiment et ce qui s'accumule sur le disque, afin de ne pas lancer sur ma base de production une
commande que rien n'établit.

En tant que relecteur, je veux que chaque commande et chaque affirmation des deux chapitres soit prouvée au code ou retirée, afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Deux chapitres du manuel d'administration, **entiers**, et eux seuls (A13 et A14 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Étiquettes à conserver |
|---|---|---|
| `depannage.tex` | 101 | `sec:admin-reset` (cité par `administration/annexes.tex:18`) |
| `maintenance.tex` | 60 | aucune |

Plus : l'annexe « Ce qui a changé, version par version » (`sec:evolutions-par-version`, `utilisateur/annexes.tex:74`, seulement si une mention retirée tombe dans sa fenêtre, F8) ;
**une ligne** dans la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`) ; `77-24-inventaire-regles.md`.

**Hors périmètre** : la procédure complète du break-glass, la matrice du démarrage et le recovery par e-mail (*Premier démarrage*, 77-19, sauf Q1) ; le script de sauvegarde, le test de
restauration et la restauration Synology (*Sauvegarde et restauration*, 77-20) ; le retour à la version précédente et les montées (*Mise à jour*, 77-21) ; la configuration de MariaDB et les
variables de journalisation (*Configuration*, 77-18) ; la lecture du journal et `/health` (*Monitoring et logs*, fusionné) ; `securite.tex` (Epic 96 : **jamais modifié ici**).

## Contexte relevé (mesures refaites le 2026-12-10 à `04ebb2a73`, `main` reprise après la 0.26.0)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-999`) :

  | Fichier | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure |
  |---|---|---|---|---|---|---|
  | `depannage.tex` | 46 | 6 | 41 mots (l. 38) | 1 | 0 | 16 |
  | `maintenance.tex` | 19 | 0 | 13 mots | 0 | 0 | 3 |

- **Structure actuelle** : dépannage, six `\subsection` sans aucune des trois parties ; maintenance, trois `\subsection` sans partie.
- **Mentions de version, d'issue et de loi dans le corps** (recomptées le 2026-12-09, `grep -noE`) : version, trois (`0.13.0` l. 17, `0.17.4` et `v0.1` l. 38 ; recomptées le 2026-12-10 ; `11.5`, `depannage.tex:60`, est une version de MariaDB retirée par P3, hors ce décompte : le motif d'AC2 en trouve quatre) ; issue, une (`\#54`, l. 38) ; loi, trois
  (`OLICo` : `depannage.tex:95`, `maintenance.tex:36, 38`). Tout sort du corps (guide, point 13 ; décision de la 77-23, F3).
- **Bilan de l'inventaire** : **70 lignes** (55 pour le dépannage, 15 pour la maintenance), dont 18 règles omises (66 lignes à la validation P1, 4 de plus le 2026-12-10 pour le texte neuf de `depannage.tex:92`, D52 à D55 ; 61 et 13 à la rédaction, avant la validation P1). Voir la section « Règles omises » de l'inventaire.

## Faussetés et promesses trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| P1 | « Conserver une copie de l'état actuel : `tar czf … /opt/kesh` » (D42) | **fausse** : la base vit dans le volume nommé `kesh-mariadb-data` (`docker-compose.yml:25, 201`), hors du dossier du compose ; l'archive ne la contient pas, alors que la consigne suit « arrêter l'instance » et précède « restaurer » (qui écrase) | **la plus grave**, **corrigée en partie** par la 0.26.0 (`depannage.tex:92` demande désormais un dump de la base ; **le `tar` reste et ne contient pas la base** ; S6 le retire, décision de Guy du 2026-12-10) : l'administrateur peut croire que l'archive suffit et écraser la base |
| P2 | DB pas prête : « ajouter un `depends_on … service_healthy` dans `docker-compose.yml` » (D06) | **fausse** : `docker-compose.yml:55-57` le porte déjà ; le compose Synology n'a pas de service MariaDB | fait chercher le défaut au mauvais endroit |
| P3 | « Purge binlog : auto via `expire_logs_days`, quotidienne » (M09) | **fausse par défaut** : aucun compose n'active le journal binaire (`docker-compose.yml:33-37`) | sans effet, mais promet une purge qui n'existe pas |
| P4 | « Configurer logrotate » (M01) | **fausse** : l'extrait règle le pilote `json-file` de Docker, pas `logrotate` | confusion |
| P5 | `sudo systemctl restart docker`, sans avertissement ; écrasement possible d'un `daemon.json` existant (M02, M03) | **non établie** et dangereuse : coupe Kesh ; écrase sans copie préalable | interruption de service et perte de réglages |
| P6 | Seuils « plus de 30 secondes sur plus de 50'000 écritures » ; « migrer vers MariaDB 11.5+ » ; « surveiller `slow.log` » (D27, D31, D32) | **promesses non tenues** : aucune mesure, version non prise en charge (10.11 livrée et testée), journal des requêtes lentes inactif par défaut | fait changer de version de base sur une promesse |
| P7 | Tâches `OPTIMIZE TABLE` trimestrielle, `ANALYZE TABLE` et `mariadb-check` mensuelles (M06 à M08) | **non établies** : Kesh n'en lance aucune, aucune fréquence n'a de source ; `OPTIMIZE TABLE` réécrit une table de production | commande lancée sans sauvegarde |
| P8 | Script d'intégrité : fausse alerte « INTEGRITE COMPROMISE » quand aucun fichier ne correspond ; `cd` non testé ; noms de tiers (Slack, PagerDuty) (M11, M12) | défauts de script et point 14 du guide | alarme à tort |
| P9 | « Documenter l'incident pour l'audit OLICo » ; « implications légales sévères » ; « OLICo Art. 10 » (D45, D46, M10) | citation de loi et avis juridique ; même retrait que la 77-23 (F3) | aucun |
| P10 | « cf. KF #54 … fermée en v0.1 » (D23) ; « depuis la 0.13.0 » ; « 0.17.4 » (D03, D22) | numéro d'issue et versions dans le corps (point 13) | aucun |

Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve).

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan du chapitre « Dépannage »** : six sections, trois parties chacune (le concept, comment faire, règles et limites). Marqueurs `% R###` : `R700` à `R799`.

  | # | Section | Contenu |
  |---|---|---|
  | S1 | Kesh ne démarre pas (`R700`-`R719`) | symptôme (le conteneur sort, `Restarting` : `restart: unless-stopped`) ; **première consigne : `docker compose stop kesh-api`**, car le conteneur réessaie en boucle ; lire le journal (renvoi *Monitoring et logs*) ; **tableau `keshrefus` « ce que dit le journal / cause / remède »** : variable de mot de passe manquante (renvoi *Installation*), 1045 et son indice (**deux remèdes** : en standard, `MARIADB_PASSWORD` ; sur Synology, `MARIADB_PASSWORD` n'existe pas, la cause est `DATABASE_URL` face au compte du paquet MariaDB de DSM, conteneur séparé ou base gérée : `sauvegarde-et-restauration.tex:491`), base injoignable (message exact), format de `DATABASE_URL` (Synology), `KESH_JWT_SECRET` (court, placeholder, absent), mot de passe d'administrateur du `.env` refusé s'il est un placeholder ou a moins de 12 caractères (renvoi) ; **vide, il est ignoré, non refusé**, recovery par e-mail sans SMTP complet (renvoi), « FATAL : La base a été migrée par Kesh… » (renvoi *Mise à jour*), « FATAL : mise à jour refusée… » (renvoi *Sauvegarde*), « Vérification de version DB échouée » (copier d'abord, aucun SQL à la main ; si la ligne de version est absente : restaurer la sauvegarde d'avant ou demander de l'aide, **jamais l'`INSERT` ni le `DELETE` que le message propose** (`kesh-db/src/version.rs:46`)), « Échec du bootstrap admin », « Échec du chargement i18n », échec du mailer SMTP, « Impossible de bind » (renvoi `sec:changer-port`), refus d'une variable booléenne ou PayPal/Stripe, « Backfill client_number_canonical refusé », **« Échec des migrations » en trois lignes** : (a) « previously applied but is missing in the resolved migrations » : le binaire est plus ancien que la base, remettre l'image la plus récente, **ne rien restaurer** ; (b) « partially applied » : arrêter `kesh-api`, **ne pas toucher à `_sqlx_migrations`**, copier (**geste défini en F4**), puis `sec:revenir-version-precedente`, dont la procédure est dite **non éprouvée** « sur la machine même » et « sur Synology » (`mise-a-jour-de-kesh.tex:904`) : S1 le répète tel quel et renvoie aussi à la demande d'aide de S6 ; (c) autre message : arrêter, copier (F4), lire la cause ; (d) « previously applied but has been modified » (`VersionMismatch`) : l'image ou une migration a changé, ne rien toucher, demander de l'aide ; **lire le premier message** (après `stop`, `docker compose logs kesh-api | head -50` : un `tail` montrerait les tours suivants, « partially applied ») : la cause est dans la première ligne (« while executing migration N »), les tours suivants affichent « partially applied », (c) et (b) se succèdent donc souvent (`sqlx-mysql-0.8.6/src/migrate.rs:187-205`) ; **deux cas pour `pre-upgrade/`** (`pre_upgrade_backup.rs:228-230`) : tant que la migration n'a laissé aucune trace dans `_sqlx_migrations`, chaque tour écrit un fichier (renvoi à `sauvegarde-et-restauration.tex:953-955`, « Chaque tentative écrit son fichier ») ; **une fois la migration marquée inachevée (`success = 0`, cas (b)), plus aucun fichier ne s'écrit** (`Plan::Interrompue`, `main.rs` ~215) : le seul fichier est celui du **premier** tour, d'avant la migration, non de l'état à moitié migré ; **ne le supprimez pas** ; ne pas laisser Docker boucler (#921, ouverte, jamais au manuel) ; **dernière ligne générique « Erreur de configuration: le message nomme la variable » (sans espace avant les deux-points, comme le code, `main.rs:90`)** ; **règle : Kesh sort tant que la base ne répond pas, Docker le relance** (D06 remplacée) ; **avant toute restauration, la sauvegarde de l'état actuel** |
  | S2 | La réparation de l'installation échoue (`R720`-`R727`) | symptôme, message exact, démarrage poursuivi sur l'installation inchangée, exporter puis `docker compose restart kesh-api`, société provisoire conservée, signalement par le suivi public de l'annexe (`administration/annexes.tex:74`) **en retirant du journal noms, montants et secrets** (Q4 de la P1 supprimée), renvois `sec:reparation-installation` et `sec:revenir-version-precedente` |
  | S3 | La session ou la connexion est refusée (`R730`-`R739`) | `401` : session fermée par inactivité (renvoi `sec:duree-inactivite`), jeton de renouvellement à sa durée maximale ou révoqué (renvoi `sec:auth-jwt`), reconnexion après une mise à jour qui le dit (renvoi `sec:maj-0-17-4`, **sans la version**), horloge (tolérance de 60 secondes **sur l'expiration du jeton seulement**, `auth/jwt.rs:149-156`), **connexion bloquée `429`** (les chiffres du blocage (cinq, quinze, trente, « par adresse ») appartiennent à R036 et R039 (`installation.tex:237, 311`) : **renvoi seulement** ; en propre : ce qui compte comme échec (un mot de passe faux, un utilisateur inconnu ou désactivé) ; Q4 pour « redémarrer lève le blocage ») |
  | S4 | Kesh est lent (`R740`-`R749`) | symptôme en mots (aucun seuil), **nombre d'écritures** (commande corrigée, `SELECT COUNT(*) FROM kesh.journal_entries`, sans `GROUP BY company_id` : le texte ne suppose pas plusieurs sociétés, garde G18 ; lecture seule, compose standard seulement ; Synology : client MariaDB), renvoi à *Configuration* (« Configuration MariaDB ») sans promesse d'effet, **aucune** promesse de gain, aucune version de MariaDB conseillée (10.11 livrée et testée) |
  | S5 | Le mot de passe administrateur est perdu (`R750`-`R759`, `sec:admin-reset`) | selon Q1 : **par défaut**, quand l'employer, ce qu'il ne fait pas (compte désactivé non réactivé ; aucun utilisateur de ce nom : « no user matches » ; hash identique : rien), ses effets (sessions révoquées, entrée `admin_break_glass_reset` au journal d'audit ; **le rôle ne change pas** : la recherche se fait par nom sans condition de rôle, `bootstrap.rs:273`, et seul `password_hash` change, `:318-320` : un nom qui désigne un comptable ne donne pas un administrateur), et le renvoi à la procédure de *Premier démarrage* **par le titre de sa section** (**à dire à la fiche de la 77-19 : poser une étiquette**, le renvoi par le titre cassera sans erreur de compilation si la section est renommée ; `premier-demarrage.tex:372` demande `stop` avant le reset, que le dépannage ne dit pas : Q1) (« J'ai oublié mon mot de passe administrateur »), cette section n'ayant pas d'étiquette |
  | S6 | Les données semblent corrompues (`R760`-`R763` : quatre marqueurs, un par geste (arrêter, copier d'abord, suspendre ensuite, demander de l'aide) ; la ligne D41 reste seule « garde ») | **mesures conservatoires seulement** (décision de Guy du 2026-12-10, qui remplace Q5 : aucun diagnostic, aucun critère de restauration) : si vous soupçonnez des données abîmées, (1) arrêtez Kesh (`docker compose stop kesh-api`) ; (2) ne restaurez ni n'effacez rien ; (3) **copiez d'abord** ailleurs les sauvegardes existantes (dump, `.keshbackup`, `backup/pre-upgrade/`) ; (4) **puis seulement**, suspendez ce qui les écrase ou les purge : la tâche planifiée de sauvegarde (cron ou Planificateur de tâches), le script de sauvegarde, la rotation des sauvegardes et des instantanés du NAS (**sans nommer de produit** : G16 (e), `configuration_transmise.rs:3996-4017`, interdit « Hyper Backup » hors des sections Synology ; au besoin renvoi à `sec:backup-dsm`) ; (5) demandez de l'aide (suivi public de l'annexe, `administration/annexes.tex:74`, ou la personne qui a installé Kesh), **en retirant d'abord noms, montants et secrets** de ce que vous joignez, comme S2. La rétention de `backup/auto/` ne tourne plus tant que `kesh-api` est arrêté, mais reprend à son redémarrage. Ordre : arrêter, copier, suspendre, demander. **La restauration reste au chapitre Sauvegarde et restauration** : le Dépannage ne dit pas quand la déclencher et renvoie seulement à ce chapitre. Plus de `tar`, de copie ni de `kesh-dump.sh` dans S6 |

- **F2 — Plan du chapitre « Maintenance »** : quatre sections ; `R800` à `R849`.

  | # | Section | Contenu |
  |---|---|---|
  | T1 | Borner le journal de Docker (`R800`-`R805`) | le journal de Docker n'est pas borné par `docker-compose.yml`, il l'est par `docker-compose.prod.yml` (renvoi `R009`) ; **variante retenue par défaut** : le bloc `logging:` du compose (`docker-compose.prod.yml:216-220`), **sur `kesh-api` et, en standard, sur `mariadb`** (aucun des deux n'est borné par `docker-compose.yml`) ; le `daemon.json` n'est plus l'unique voie (Q2) ; recréer le conteneur pour l'appliquer (**effet de la recréation** : le journal gardé par Docker pour l'ancien conteneur disparaît avec lui ; à éprouver) ; le fichier de Kesh a sa propre rotation (renvoi `sec:logs-fichier`) ; « logrotate » retiré |
  | T2 | Entretien de MariaDB (`R810`-`R815`) | **par défaut** (Q2) : Kesh ne demande aucune tâche d'entretien de la base et n'en lance aucune ; la seule tâche périodique que le manuel établit est la sauvegarde (renvoi) ; si Guy garde les trois commandes : « facultatives », lancées après la sauvegarde, dans le conteneur, essayées d'abord sur une installation jetable |
  | T3 | Ce qui s'accumule sur le disque (`R820`-`R827`) | **ajout proposé** (Q3) : un tableau `où / qui nettoie / renvoi` : journal de Kesh (`./log`, sept fichiers par défaut), journal de Docker, `./backup/auto` (rétention réglée à l'écran), `./backup/pre-upgrade` (Kesh n'en supprime aucune), sauvegarde de sécurité d'avant un import (« à purger par l'exploitant »), **Synology : `dump/` (un seul fichier, réécrit) et `avant-restauration/` (un dossier par restauration, jamais purgé)**, **standard : `/var/backups/kesh` (purge à 30 jours par le script de référence)** |
  | T4 | Contrôler l'empreinte des sauvegardes (`R830`-`R839`) | ce que le script contrôle (l'empreinte des `kesh_*.sql.gz` du script de sauvegarde Docker) et ce qu'il ne contrôle pas (la restauration : renvoi `sec:test-restauration` ; les `.keshbackup`, que Kesh contrôle seul) ; script **corrigé** (motif sans correspondance, `cd` testé, journal dans un dossier de l'administrateur) ; Synology (`dump/kesh_pre_backup.sql.gz`) ; aucune citation de loi, aucun nom de tiers pour l'alerte |

- **F3 — Aucune citation de loi, aucune version, aucun numéro d'issue.** Décision de la 77-23 (F3, Q2 retenue) appliquée telle quelle : `OLICo` sort des deux chapitres. Les mentions des autres
  chapitres restent à leurs stories (voir *Recoupements*).
- **F4 — Une sauvegarde précède un changement d'image et toute commande qui écrase ou efface.** La sauvegarde exigée comprend **la base ET le dossier des documents**, jamais la seule archive du dossier du compose
  (P1). Elle précède, dans le texte : la restauration (S1 ; S6 n'en décrit aucune), un changement d'image, `OPTIMIZE TABLE` si elle est gardée (T2), la modification du `daemon.json`, le redémarrage de Docker et la recréation d'un
  conteneur (T1), toute commande qui écrit sur la base ou sur `_sqlx_migrations`. **Le geste « copier »** (S1 : D09 b et c, D47, D48, restauration) : copier le fichier ou le dossier **ailleurs, hors du dossier que la sauvegarde planifiée réécrit** (standard : hors de `/var/backups/kesh` ; Synology : hors de `dump/`) ; le script de sauvegarde n'est pas ce geste sur Synology, car `kesh-dump.sh` remplace toujours le même fichier (`kesh-dump.sh:60-68`) ; la copie comprend le dossier des documents. **Procédure de retour** : non éprouvée, dite telle quelle (AC4 la vérifie). **`docker compose stop` seul n'écrit rien. `restart` et `up -d` rejouent le démarrage, qui peut écrire** (réparation de
  l'installation, mot de passe du `.env`, migrations si l'image a changé ; `restart` ne change jamais l'image du conteneur, seul `up -d` peut en tirer une neuve) : sur la même image, ils n'exigent pas de sauvegarde, mais le chapitre ne les dit jamais « sans écriture ».
- **F5 — Les messages cités se lisent mot pour mot au code** : « Base de données indisponible au démarrage » (`main.rs:131`), l'indice 1045 (`config.rs:1551`), « Erreur de configuration » (`main.rs:89-91`),
  « KESH_JWT_SECRET trop court : N bytes, minimum 32 » (`config.rs:89-91`), « FATAL : La base a été migrée… » (`version.rs:33-35`), « FATAL : mise à jour refusée… » (`pre_upgrade_backup.rs:392-402`),
  « Échec des migrations » (`main.rs:238`), « Backfill client_number_canonical refusé » (`main.rs:258`), « réparation de l'installation au démarrage : … » (`bootstrap.rs:441-444`). La première moitié du message
  de Compose (variable manquante) ne vient pas du dépôt (étape 0) ; la seconde y est : `docker-compose.yml:12, 15, 66`.
- **F6 — Titres sans jargon** : « Erreurs 401 en cascade côté frontend » devient « La session ou la connexion est refusée » ; « Performance lente sur de gros datasets » devient « Kesh est lent ».
- **F7 — Marqueurs** : une règle possédée porte `% R###` dans les plages ci-dessus (libres : `grep -rhoE "\bR[0-9]{3,4}\b"` ne trouve pas `R700` à `R899` ; plus grand employé dans `docs/manual` : `R468`, recontrôlé le 2026-12-10). Une règle de renvoi n'a pas de marqueur.
  `structure` compte les marqueurs ; ils égalent les lignes « garde » possédées de l'inventaire.
- **F8 — Annexe** : fenêtre des quinze dernières versions lue à l'étape 0. Les versions `0.13.0` et `0.17.4` y reçoivent une entrée seulement si elles s'y trouvent ; sinon elles sortent sans entrée.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-17 / 77-19** (blocage de connexion) | `premier-demarrage.tex:139` cite l'issue `#173` (adresse du proxy) ; `installation.tex:237, 311` | renvoi ; le numéro d'issue de `premier-demarrage.tex` est à la 77-19 |
| **77-19** (A6 Premier démarrage) | `premier-demarrage.tex:368-412` porte la **procédure complète** du break-glass, la matrice des six cas, le renvoi aux sessions révoquées ; elle cite `v0.1.2`, `#542`, `#528` et une « conservation 10 ans » | doublon d'emploi : Q1 ; la 77-24 ne recopie pas la matrice ; la fiche de la 77-19 reçoit la liste de ses mentions |
| **77-20** (A7 Sauvegarde) | `sauvegarde-et-restauration.tex:653` (`docker compose stop kesh-api` dans la procédure Synology) ; **la 77-24 ne lègue rien à la 77-20** (S6 ne décrit plus ni copie ni restauration) ; `sec:script-sauvegarde`, `sec:test-restauration` (titre « OLICo Art. 10 al. 1 »), `sec:backup-dsm-recovery`, `sec:sauvegarde-avant-maj` ; script de référence `kesh-backup.sh` | renvois seulement ; **S6 renvoie à la restauration sans la redéfinir ni dire quand la déclencher** ; la citation de loi du titre est à la 77-20 |
| **77-21** (A8 Mise à jour) | `sec:maj-0-13`, `sec:maj-0-17-4`, `sec:revenir-version-precedente`, `sec:reparation-installation`, `sec:mariadb-mdp` ; « Si une migration échoue au milieu » | renvois ; les étiquettes à numéro de version **gardent leur nom** (la 77-21 peut les renommer : la fiche suit) |
| **77-18** (A5 Configuration) | `sec:logs-fichier`, « Configuration MariaDB » (`configuration.tex:337-381`), réglages du blocage de connexion (`:77-79`) | renvois ; le fichier `99-kesh.cnf` n'est monté par aucun compose : **à signaler à la 77-18** |
| **77-17** (A3, A4, fusionnée) | `installation.tex:102` (R025, mots de passe MariaDB), `:236-245` (R088, R036, R032, mot de passe d'administrateur), `:311-312` | renvois par texte ou par `\ref` ; **aucun marqueur de la 77-17 n'est recopié** |
| **77-23** (A11, A12, fusionnée) | R009 (journal de Docker non borné), R016 à R020 (`/health`, `unhealthy`), journal du serveur | renvois |
| **77-25** (annexes) | `administration/annexes.tex:10-18` cite `sec:admin-reset` ; le glossaire et ses liens vers la loi | **ne pas perdre l'étiquette** ; noté pour la 77-25 |
| **77-18** (A5, PayPal et Stripe) | `configuration.tex:479` et `:548` (« Refus de démarrage » de PayPal et de Stripe) | D50 y renvoie (`sec:paypal-api`, `sec:stripe-api`) |
| **#1448** (ouverte) | « migration *dirty* » du manuel contre le vrai message, `mise-a-jour-de-kesh.tex:275` | voisine de S1 (b) ; la 77-21 la traite, S1 cite le vrai message (« partially applied ») |
| **77-17** (R068) | `installation.tex:142` : reporter ses adaptations quand on retélécharge le compose | vaut pour le bloc `logging:` de T1 : renvoi |
| **Epic 96** | `securite.tex` | **non modifié** ; la 77-24 ne le lit que pour `sec:duree-inactivite` et `sec:auth-jwt` |
| **Epics 81 à 88, 94 à 98** | fichiers d'epic absents de cette branche pour la plupart | à l'étape 0, lire ceux de `main` ; aucune règle de ces chapitres ne touche la TVA |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à l'inventaire, avec son fichier et sa ligne ; le nombre de marqueurs `% R###` égale celui des lignes « garde » possédées (`structure`). Les dix
  faussetés P1 à P10 n'existent plus : `grep -niE "logrotate|expire_logs|slow\.log|11\.5|OPTIMIZE|depends_on|garanti|obligatoire|recommand|intégralement|Slack|PagerDuty"` sur les deux chapitres ne rend que des usages
  justifiés par écrit.
- **AC2 — Aucune loi, aucune version, aucun numéro d'issue.** `grep -nE "OLICo|Art\.|LSCSE|LTVA|LPD|CO "` : zéro ; `grep -nE "v?[0-9]+\.[0-9]+(\.[0-9]+)?|#[0-9]{2,4}|\\\\#"` (le motif à trois nombres seul ne voit pas `v0.1`) : seulement des adresses d'exemple et des
  chiffres d'un message cité. Une entrée d'annexe pour toute mention retirée dans la fenêtre (F8).
- **AC3 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter ; `structure` :
  aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Mesures avant et après au Dev Agent Record.
- **AC4 — Une sauvegarde précède un changement d'image et toute commande qui écrase ou efface (F4).** Elle comprend la base et les documents. Un simple redémarrage sur la même image n'en exige pas, mais aucun texte
  ne dit qu'il est « sans écriture ». Le geste « copier » (F4) et la réserve « procédure de retour non éprouvée » y sont vérifiés. Relecture ligne à ligne au Dev Agent Record, avec la liste des commandes des deux chapitres et, pour chacune, sa sauvegarde.
- **AC5 — Toute règle visible s'écrit.** Chaque sortie d'échec du démarrage de `main.rs` (`grep -n "process::exit(1)" crates/kesh-api/src/main.rs` : chacune est au tableau ou couverte par sa ligne générique « Erreur de configuration »), les sorties de `main.rs:266` et `:597` comprises, chaque variant de `ConfigError` (ceux sans ligne propre sont couverts par D49 à D51) et chaque cause citée à S1 figure au tableau `keshrefus` avec son message cité mot pour mot, sa cause et son remède ; chaque effet visible (le conteneur
  qui redémarre seul, le démarrage poursuivi en mode dégradé, le `429` et sa durée, la tolérance de 60 secondes de l'expiration du jeton, les effets du break-glass) est en partie (c).
- **AC6 — Les faits cités se relisent.** Chaque message cité est égal à sa source (F5), espaces compris : `Erreur de configuration: {}` (`main.rs:90`) et `Variable d'environnement manquante: {}` (`config.rs:84`) s'écrivent sans espace avant les deux-points ; chaque commande du chapitre a servi à l'étape 0 sur l'installation jetable, ou est écrite « non éprouvée » dans la fiche, pas dans le manuel.
- **AC7 — Les étiquettes.** `sec:admin-reset` résout ; aucune étiquette du manuel ne casse (`administration/annexes.tex:18`) ; tout `\ref` vise une étiquette qui existe ; **aucun `\ref` ne vise le manuel utilisateur**
  (on écrit « manuel utilisateur, chapitre … »).
- **AC8 — Pas de doublon.** Chaque règle possédée ailleurs (R009, R016-R020, R025, R032, R036, R039, R088 : **le numéro ne suffit pas, il se cite avec son fichier**, car R009 est à `a-propos:89` et `monitoring:43`, R025 à `installation:102` et `monitoring:136` ; le break-glass selon Q1 ; le script de sauvegarde) est un renvoi ; `grep -c` sur la valeur le prouve
  (`pre-upgrade`, `kesh_\*\.sql\.gz`, `admin_break_glass_reset`).
- **AC9 — Les gardes.** `textes_coherents` vert : G19 (URL au tag), G26 (noms de tiers : aucun nouveau), G29 (liste fermée des chapitres inchangée), G18 (`MULTI_SOCIETE` : aucune supposition de plusieurs sociétés par installation, `textes_coherents.rs:1640-1662`), G25 (« projet » à compte exact : aucun « projet Compose » ajouté, `:2992-3060`) ; `configuration_transmise` G14 et G15 (les services et volumes cités existent ; aucun `docker compose exec` dans les sections `sec:synology` et `sec:backup-dsm`) ; `configuration_transmise` (borne Synology : le mot « Hyper Backup » ne s'ajoute pas).
- **AC10 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC11 — Le manuel, PDF compris.** Le manuel d'administration, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus `tar … /opt/kesh` comme copie de l'état, ni « Purge binlog », ni
  « MariaDB 11.5 » ; aucun autre chapitre ne conseille `depends_on` pour une base pas prête.
- **AC12 — La note.** La note « chapitres réécrits » liste les deux chapitres.
- **AC13 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire l'inventaire contre le code à la tête de la branche (`main` est reprise après la 0.26.0, P1 et D42 reclassées le 2026-12-10) ; relever à l'exécution le message de Compose d'une variable manquante (sa seconde moitié vient du dépôt : `docker-compose.yml:12, 15, 66`) ; fixer la fenêtre de l'annexe (F8) ; lire les kickoffs des Epics 81 à 88 et
  94 à 98 de `main` ; relire `D12` au code (cause des collisions de numéros de client, geste du rapport d'erreur, `kesh_db::backfill`) ; **épreuves sur une installation jetable** (jamais sur la base du NAS) : sortie de
  `docker compose up` sans `MARIADB_PASSWORD` ; indice 1045 ; `Restarting` ; l'effet d'un bloc `logging:` et d'un `daemon.json` sur un conteneur déjà créé ; `mariadb-check` présent dans l'image ; `OPTIMIZE TABLE` sur une base de démonstration
  (si Q2 la garde) ; mot de passe à caractères spéciaux dans `DATABASE_URL` ; script d'intégrité sans fichier correspondant ; redémarrage et blocage `429` (Q4) ; effet de la recréation d'un conteneur sur son journal ; `SHOW INDEX FROM journal_entries`.
- [ ] T0 — Recompter l'inventaire par script (lignes `D`, `M`, ventilation par classe) et le consigner au Dev Agent Record.
- [ ] T1 — Réécrire `depannage.tex` : S1 à S3 ; `\keshdebuttroisparties` en tête, `\keshfintroisparties` en queue ; mesurer ; commit.
- [ ] T2 — S4 à S6 (`sec:admin-reset` selon Q1) ; commit.
- [ ] T3 — Réécrire `maintenance.tex` : T1 à T4 ; commit.
- [ ] T4 — La note « chapitres réécrits », l'annexe si F8, l'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [ ] T5 — **Manuel** : relever dans les autres chapitres les règles redites que S1, S5 et T1 possèdent désormais, et les mentions de loi, de version et d'issue des chapitres voisins
  (`premier-demarrage.tex:368-412`, `sauvegarde-et-restauration.tex:126`, `configuration.tex:337-381`) pour les fiches des 77-18, 77-19, 77-20, 77-21 et 77-25 ; aucune modification de leur texte ; commit.
- [ ] T6 — Gardes ciblées, compilation, mesure après, relecture du PDF aplati (AC11). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ;
`make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Revue : `bmad-code-review`,
règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper. Prompt de la validation P1 :
`77-24-validate-prompt-p1.md`.

## Angles morts assumés

- **Les mots de passe à caractères spéciaux dans `DATABASE_URL`** : si l'épreuve de l'étape 0 ne les tranche pas, une phrase d'avertissement, pas une recette.
- **Le texte exact des messages de Compose** : la partie « à poser dans .env. Installation existante… » vient du dépôt (`docker-compose.yml:12, 15, 66`) ; la phrase de Compose qui l'entoure, lue à l'étape 0 ; une mise à jour de Compose peut les reformuler.
- **Les chemins de Docker sur Synology** (`daemon.json`) : non établis par le dépôt ; le chapitre donne la voie par le compose, que le dépôt établit.
- **Les cas rares qui ne faussent ni comptes ni données** (CLAUDE.md, 2026-12-04) : un conteneur arrêté à l'instant d'une réparation, un horodatage de copie qui tombe dans la même seconde : une phrase au plus, pas de recette.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « Dépannage » et « Maintenance » sont réécrits en langage clair, section par section.
- Le dépannage ne décrit plus de copie ni de restauration en cas de données soupçonnées abîmées : il dit d'arrêter Kesh, de ne rien restaurer ni effacer, de mettre de côté les sauvegardes et de suspendre leur rotation (NAS compris), puis de demander de l'aide ; la restauration reste au chapitre Sauvegarde et restauration.
- Le dépannage dit quoi faire pour chaque message d'arrêt du démarrage, dont les trois formes de « Échec des migrations ».
- Les promesses sans appui sont retirées : seuils de lenteur, changement de version de MariaDB, purge automatique du journal binaire, citation de loi.
- La maintenance borne le journal de Docker par le compose et dit ce que Kesh nettoie lui-même sur le disque.

## Questions pour le Project Lead (aucune ne bloque la rédaction ; la fiche avance sur la réponse par défaut)

- **Q1 — Qui possède la procédure du break-glass ?** Elle est écrite deux fois : `depannage.tex:63-85` (courte) et `premier-demarrage.tex:368-412` (complète, avec la matrice et les sessions). *Défaut* : le
  *Premier démarrage* la possède (77-19), le dépannage garde la section `sec:admin-reset` (cité par `annexes.tex:18`) en entrée de symptôme : quand l'employer, ce qu'elle ne fait pas, ses effets, renvoi. Variante :
  l'inverse, le dépannage la possède et la 77-19 renvoie. Dans les deux cas, la fiche de la 77-19 en est avertie.
- **Q2 — Que garder de l'entretien de MariaDB (T2) et de la rotation par `daemon.json` (T1) ?** Rien dans le dépôt ne fonde les fréquences, ni `OPTIMIZE TABLE`, ni `mariadb-check`, ni la purge des journaux binaires.
  *Défaut* : T2 dit que Kesh ne demande aucune tâche d'entretien de la base et renvoie à la sauvegarde ; T1 retient le bloc `logging:` du compose. Variante : garder les trois commandes en « facultatives », éprouvées
  d'abord sur une installation jetable ; garder aussi le `daemon.json`, avec copie préalable et avertissement de coupure.
- **Q3 — Ajouter la section T3 « Ce qui s'accumule sur le disque » ?** Elle ne dit que des règles prouvées (`docker-compose.yml:100-101, 166-191`, `sauvegarde-et-restauration.tex:955`), mais ajoute une section au
  chapitre. *Défaut* : oui. Variante : un renvoi d'une phrase vers *Sauvegarde et restauration*.
- **Q4 — Écrire que redémarrer Kesh lève le blocage de connexion ?** C'est une conséquence du compteur tenu en mémoire (`middleware/rate_limit.rs`), vraie, et un administrateur bloqué à tort doit la connaître ;
  elle ouvre cependant la porte à contourner le frein pour qui a accès au serveur. *Défaut* : **l'écrire** (une phrase, avec « attendez sinon la fin du blocage »), **avec la commande `docker compose restart kesh-api`** et non `up -d`, qui recrée le conteneur et prend une image tirée entre-temps (F4). La décision reste au Project Lead.
- **Q5 — Tranchée par Guy le 2026-12-10, puis réduite le même jour** (S6 : mesures conservatoires et demande d'aide, sans diagnostic ni critère de restauration ; la restauration reste au chapitre *Sauvegarde et restauration*).

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `depannage.tex`, `maintenance.tex`, la note de `a-propos-de-ce-manuel.tex` (une ligne), `utilisateur/annexes.tex` (l'annexe, si F8), `77-24-inventaire-regles.md`.
**Dix sections pour deux chapitres**, dont six de dépannage à l'impact de production élevé : si la validation recycle ses défauts (N+1 de sévérité égale), signaler et scinder au chapitre : 77-24a (dépannage,
S1 à S6, la plus lourde : la validation P1 y a trouvé les deux HIGH) et 77-24b (maintenance). **Coupe proposée, non appliquée** : le Project Lead la décide. **S1 porte deux concepts** (configuration et base ; « Kesh refuse de migrer » : version, sauvegarde avant mise à jour, migrations (a) à (d)) : à scinder en deux sections, toutes deux dans `R700`-`R719`, si T3 est gardée (dix sections au plus).

### Ce qui doit rester vrai

- L'étiquette `sec:admin-reset` ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Aucun numéro d'issue, aucune mention de version, aucune citation de loi dans le corps.
- `securite.tex` n'est pas modifié ; aucun chapitre voisin n'est modifié (T5 : relevé seulement).
- **Aucune commande n'est lancée sur la base du NAS** (`~/kesh/` en lecture seule) ; les épreuves de l'étape 0 se jouent sur une installation jetable.

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `utilisateur/facturation.tex` (modèle), `77-17-admin-prerequis-installation.md`, `77-23-admin-monitoring-conformite.md` et son
inventaire (fiches modèles), `crates/kesh-api/src/{main.rs,config.rs,auth/bootstrap.rs,auth/jwt.rs,pre_upgrade_backup.rs,middleware/rate_limit.rs,routes/auth.rs}`,
`crates/kesh-db/src/version.rs`, `docker-compose.yml`, `docker-compose.prod.yml`, `scripts/synology/kesh-dump.sh`, `.env.example`.

## Change Log

- 2026-12-10 — validation P4 (Sonnet) 0/0/4/9 ; remédiée. M1 (S6 sans « Hyper Backup », G16 (e) `configuration_transmise.rs:3996-4017`), M3 (ordre de S6 : arrêter, copier d'abord, suspendre ensuite, demander de l'aide ; quatre marqueurs `R760`-`R763`), M2 (S1 : `pre_upgrade_backup.rs:228-230`, aucune sauvegarde une fois la migration marquée inachevée), M4 (geste « copier » défini en F4 ; « procédure non éprouvée » reprise du chapitre cible, `mise-a-jour-de-kesh.tex:904`) ; L1 (`DELETE` de `RowMissing`, `version.rs:46`), L2 (`head -50`), L3 (coupe de S1 proposée), L4 (sorts de D40 à D43, D52 à D55), L5 (S6 : retirer noms et secrets), L6 (étiquette demandée à la 77-19), L7 (`11.5` ; D38 à `lib.rs:1659-1662`), L8 (cas (d) `VersionMismatch`), L9 (`restart` et `up -d`).
- 2026-12-10 — décision de Guy sur S6 (mesures conservatoires et demande d'aide, sans critère de restauration) : S6 se réduit à arrêter Kesh, ne rien restaurer ni effacer, mettre de côté les sauvegardes et suspendre leur rotation (NAS compris), demander de l'aide ; plus de `tar`, de copie ni de `kesh-dump.sh`. Ferme le HIGH, M2, M4 et les LOW de S6 de la P3 ; M3 tombe avec la phrase `KESH_DOCUMENTS_HOST_DIR`, qui sort. Inventaire : D40 à D43 et D52 à D55 reclassées ; marqueurs de S6 : `R760` à `R769`, réduits à **quatre** (arrêter, copier d'abord, suspendre ensuite, demander de l'aide ; `R760` à `R763`), dont la ligne D41 « arrêter », seule règle de S6 reprise de l'ancien texte ; à réduire à ce que la section possède.
- 2026-12-09 : fiche rédigée (Opus 5.5), inventaire de 61 lignes (46 + 15), dont 13 règles omises, porté à 66 par la P1 ; dix faussetés ou promesses retirées, la plus grave la copie `tar` qui ne contient pas la base (P1) ;
  questions Q1 à Q4 (aucune ne bloque). Validation non commencée.
- 2026-12-09 : validation P1 (Opus) 0/2/5/6, remédiée en un lot (Opus 5.5) après relecture des prémisses au code : H1 (S6 : suspendre la sauvegarde, `kesh-dump.sh` réécrit toujours le même fichier, procédure Synology et standard), H2 (S1 : « Échec des migrations » en trois lignes, `stop` d'abord ; messages sqlx lus dans `sqlx-core`), M1 (`1130a96a1` : étape 0 « reprendre `main` »), M2 (sauvegarde = base et documents, seulement avant ce qui écrase), M3 (volume copié par conteneur temporaire, jamais `down -v`, à éprouver), M4 (sorties de `main.rs` omises, D47 à D51 ; inventaire de 66 lignes), M5 (Q4 supprimée : l'adresse existe, `annexes.tex:74`), L1 à L6 appliqués ; ancienne Q5 devient Q4, recommandation inversée. Passe complète P2 (Sonnet) : `77-24-validate-prompt-p2.md`.
- 2026-12-09 : validation P2 (Sonnet) 0/0/4/6 : les quatre MEDIUM naissent de la remédiation de la P1 (recyclage, règle de splitting préventif). **Variante simple** (Q5) appliquée sans P3 : S6 ne décrit plus de procédure, elle ordonne les gestes et renvoie au chapitre Sauvegarde ; la copie du volume Docker sort de la fiche. M1 (`restart` et `up -d` rejouent le démarrage, F4 et AC4), M3 (`KESH_ADMIN_PASSWORD` vide ignoré), L1 à L6 appliqués. Pas de nouveau prompt ; la story attend la réponse du Project Lead et la reprise de `main` après la 0.26.0.
- 2026-12-10 — Q5 tranchée par Guy (procédure simple avec renvois) ; reprise de main après la 0.26.0
- 2026-12-10 — validation P3 (Opus) 0/1/4/10 ; M1, M3 et LOW hors S6 remédiés ; S6 réglé par la décision de Guy, ci-dessus. Détail : M1 (P1 et D42 reclassées « corrigée en partie », D52 à D55 inventoriées, mesure refaite à `04ebb2a73` : 46 phrases et 6 au-dessus du seuil pour `depannage.tex`, 19 et 0 pour `maintenance.tex`, plus grand marqueur `R468`, ancres de `mise-a-jour-de-kesh.tex` recomptées depuis la source, inventaire de 70 lignes dont 18 omises) ; M3 (`./documents` sur Synology, `docker-compose.prod.yml:198` : la désignation par `KESH_DOCUMENTS_HOST_DIR` seul n'existe que dans S6 et D42, donc non modifiée) ; L1 à L10 appliqués (L1 message de Compose, L2 espaces des messages, L3 `v0.1`, L4 gardes G18, G25, G14, G15, L5 lire le premier message, L6 rôle du break-glass, L7 recoupements, L8 renvois R036 et R039 et numéros avec fichier, L9 commande Q4, L10 suivi et Synology), sauf ceux de S6, tranchés ensuite par Guy.
