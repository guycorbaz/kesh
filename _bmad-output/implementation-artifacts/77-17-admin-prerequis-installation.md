# Story 77-17 : Manuel d'administration, prérequis système et installation (#1507)

Status: drafted

*Fiche rédigée le 2026-12-05 (Opus 5.5) selon le gabarit de `bmad-create-story`, worktree `kesh-77-17`, branche
`story/77-17-admin-installation` partie de `origin/main` à `a3edf190c` (qui contient la 77-0). Epic 77, grand epic par
dérogation, livré chapitre par chapitre (`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`).
Modèle : la fiche de la 77-1a (`77-1a-guide-gabarit-glossaire-pilote.md`) et son chapitre pilote Facturation
(`docs/manual/fr/chapitres/utilisateur/facturation.tex`). **Aucune migration, aucun code de production, aucun changement
d'API.** Aucune compilation ni aucun gate lancé pour écrire la fiche ; les mesures citées sont celles de
`scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code citées avec leur ligne, à `a3edf190c`.*

*Clé de la story : celle de `sprint-status.yaml`, `77-17-admin-prerequis-installation` (la branche porte un nom plus court).*

## Story

En tant qu'administrateur qui installe Kesh sur une machine ou sur un NAS, je veux un chapitre qui dit d'abord la voie la
plus simple (Docker), la version de l'image à fixer, ce que Kesh exige de la machine, du réseau et du proxy HTTPS, et les
trois pièges du premier accès, afin d'installer sans lire trois fois une phrase de soixante mots et sans ouvrir Kesh à
tout le réseau.

En tant que relecteur, je veux que chaque affirmation du chapitre soit prouvée au code, à `docker-compose.yml` ou à
`.env.example`, afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Deux chapitres du manuel d'administration, **entiers**, et eux seuls (epic : A3 et A4) :

| Fichier | Lignes | Étiquettes à conserver (citées ailleurs) |
|---|---|---|
| `docs/manual/fr/chapitres/administration/prerequis-systeme.tex` | 101 | `sec:acces-sortant-cours` (mise à jour, sauvegarde), `sec:acces-sortant-paypal`, `sec:acces-sortant-stripe` (configuration) |
| `docs/manual/fr/chapitres/administration/installation.tex` | 499 | `sec:reverse-proxy` (configuration, serveur MCP, mise à jour, sauvegarde), `sec:traefik` (serveur MCP, sauvegarde), `sec:synology` (monitoring, serveur MCP, sauvegarde, mise à jour) |

Plus :

- l'annexe « Ce qui a changé, version par version » (`sec:evolutions-par-version`, dans
  `docs/manual/fr/chapitres/utilisateur/annexes.tex`, qui couvre les deux manuels : `mise-a-jour-de-kesh.tex:24`) ;
- la **liste des chapitres réécrits en tête du manuel d'administration** (voir F11) ;
- une seule ligne `\label{sec:lan-http-only}` posée dans `premier-demarrage.tex` (chapitre de la 77-19), sans autre
  changement de ce fichier (F8).

**Hors périmètre, pour ne pas chevaucher** :

- **77-18 (`configuration.tex`)** : les variables d'environnement, les logs, MariaDB, PayPal et Stripe (création de
  l'application, pose des identifiants), le multi-société. La 77-17 ne garde de PayPal et de Stripe que l'**accès
  sortant** (hôte, port, déclencheur) et renvoie à `sec:paypal-api` et `sec:stripe-api`.
- **77-19 (`premier-demarrage.tex`)** : la création de l'administrateur à `/setup` et par `.env`, le SMTP, les modèles
  d'e-mail, le recovery, la procédure détaillée du déploiement HTTP seul (valeurs acceptées, avertissement au journal),
  l'onboarding. La 77-17 dit **la règle du piège** et renvoie au détail (F8).
- **77-20, 77-21** : sauvegarde, mise à jour. La 77-17 renvoie à `sec:mise-a-jour` pour le geste de changer de version.
- **77-22** : sécurité, `sec:firewall` (renvoi seulement).

## Contexte relevé (à `a3edf190c`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999`) :

  | Fichier | Phrases au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure |
  |---|---|---|---|---|---|
  | `prerequis-systeme.tex` | 12 | 54 mots (ligne 67) | 0 | 0 | 8 |
  | `installation.tex` | 24 | 46 mots (ligne 44) | 0 | 0 | 27 |

  Le script ne voit ni les listings ni les citations : la relecture reste obligatoire. Les mesures **après** vont au Dev
  Agent Record, avec la commande.
- **Structure actuelle** : `prerequis-systeme.tex` a quatre `\subsection` (système, logiciels, ressources, ports) et des
  `\paragraph` et `\subsubsection` (accès sortant, changer le port). `installation.tex` a cinq `\subsection` (Docker
  Compose, reverse proxy Nginx, Caddy, Traefik, Synology) dont les étapes sont des `\subsubsection` « Étape N ».
- **Versions et issues dans le corps** (à sortir, guide point 13) : « depuis la 0.13.0 » (`installation.tex:40, 42, 44, 46`,
  `prerequis-systeme.tex:61`), « 0.13.0 à 0.13.2 » et « manuels antérieurs » (`installation.tex:46`), « Depuis la version
  0.15.0 » (`installation.tex:165`), « depuis la 0.13.0 » du port 3306. Les URL `…/v0.24.0/…` ne sont pas des mentions de
  version : elles suivent G19.
- **Trois affirmations fausses ou périmées déjà relevées** (la validation les contrôle) :
  1. le tableau des ports dit que le port 80 n'est joint que depuis `localhost`, mais `docker-compose.yml:163` publie
     `"80:80"` sur **toutes** les interfaces ; seuls `docker-compose.prod.yml:186` et `docker-compose.dev.yml:15` le lient à
     `127.0.0.1` ;
  2. l'exemple de `/health` (`installation.tex:101, 485`) n'a pas le champ `smtpConfigured` que le code rend
     (`crates/kesh-api/src/routes/health.rs:42`) ;
  3. les exemples Nginx, Caddy et Traefik posent `X-Forwarded-Proto` et `X-Real-IP` comme s'ils servaient à Kesh : le code
     ne lit `X-Forwarded-For` et `X-Real-IP` que dans le filtre d'adresse de `/mcp` (`mcp/reseau.rs:76, 196, 202`), jamais
     ailleurs.
- **Issues de documentation du même chapitre** (relevé `gh issue list`, lecture seule, 2026-12-05), ouvertes, P3, toutes
  `documentation` :
  - **#1908** : écrire le geste de fixer la version de l'image Docker ; **traitée par cette story** ;
  - **#1910** : macOS dit « officiellement supporté », puis réservé au développement ; **traitée par cette story** ;
  - **#1907** : décrire l'installation sans Docker, depuis les sources ; **laissée** (voir F2 et la question Q3).
  Aucune autre issue ouverte ne vise ces deux chapitres (recherches « installation », « Docker », « reverse proxy »,
  « Synology », « prérequis » à refaire à l'étape 0). #173 (limiteur de tentatives derrière un proxy) est une limite
  connue, non un défaut du manuel : elle s'écrit en partie (c) de S12, sans numéro.

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Découpage en sections** (un concept par `\subsection`, trois parties chacune ; guide points 5 et 15). Les
  `\subsubsection` et `\paragraph` actuels disparaissent ; les étiquettes de la table ci-dessus se gardent.

  | # | Section | Contenu |
  |---|---|---|
  | S1 | Systèmes pris en charge | Linux x86-64 ; macOS ; Windows (F4, F5) |
  | S2 | Logiciels requis | Docker, Compose, proxy HTTPS, sauvegarde (F5) |
  | S3 | Ressources de la machine | seulement ce qui est prouvé (F5) |
  | S4 | Ports et exposition au réseau | tableau corrigé ; port 80 publié sur toutes les interfaces avec `docker-compose.yml` ; 3306 non publié |
  | S5 | Changer le port d'écoute | les quatre options de `.env.example` |
  | S6 | Accès sortant | cours de change, PayPal, Stripe, mandataire (`sec:acces-sortant-*`) |
  | S7 | Choisir la méthode d'installation | Docker en premier ; sources en une phrase (F2) |
  | S8 | Installer avec Docker Compose | dossier, compose au tag, `.env`, démarrage, vérification |
  | S9 | Poser les secrets du fichier `.env` | JWT, mots de passe MariaDB, `DATABASE_URL`, placeholders |
  | S10 | Fixer la version de l'image | `gcorbaz/kesh:X.Y.Z` (F3) |
  | S11 | Fermer l'accès avant la création de l'administrateur | piège de `/setup` (F8) |
  | S12 | Servir Kesh en HTTPS | ce que Kesh exige du proxy, cookie `Secure`, taille et durée, limiteur de tentatives (F8, F9) |
  | S13 | Exemple : Nginx | `sec:reverse-proxy` |
  | S14 | Exemple : Caddy | |
  | S15 | Exemple : Traefik et pare-feu applicatif | `sec:traefik` (F10) |
  | S16 | Installer sur un NAS Synology | prérequis, dossiers, compose, réseau `frontend`, Container Manager, vérification, limites (`sec:synology`) |
  | S17 | Proxy inversé et certificat de DSM | Portail de connexion, en-têtes, Let's Encrypt |

  Si S16 passe 25 règles, elle se scinde en deux (installer ; limites de Container Manager) sans autre décision.
- **F2 — Docker d'abord ; l'installation depuis les sources dite en une phrase.** S7 présente Docker Compose comme la
  manière la plus simple (le compose télécharge l'image publiée : aucune construction : `docker-compose.yml:44-45`). Elle
  dit ensuite en une phrase que l'installation sans Docker est possible depuis les sources, que cette procédure n'est pas
  décrite ici, et renvoie aux options hors Docker de S5. **Aucune promesse de procédure** : #1907 reste ouverte et vise
  une story à part (elle exige de bâtir et d'essayer l'installation sur une machine jetable). Cette phrase est vraie :
  `.env.example` décrit le mode `cargo run` natif (option d de S5) et exige `KESH_HOST` explicite, `KESH_PORT` ≥ 1024 hors
  root et `KESH_ADMIN_BACKUP_DIR` inscriptible.
- **F3 — Fixer la version de l'image (#1908).** S10 dit : préférez `gcorbaz/kesh:X.Y.Z` (sans le `v`) à `latest`.
  - Le **geste** : dans `docker-compose.yml`, remplacer la ligne `image: gcorbaz/kesh:latest` du service `kesh-api` par
    `image: gcorbaz/kesh:X.Y.Z`, puis `docker compose up -d`. Le listing met `X.Y.Z`, jamais un numéro écrit en dur (une
    garde ou la 77-1c lirait un numéro périmé) ; la phrase renvoie au numéro de ce manuel (`\keshVersion`).
  - **Preuves** : le tag de l'image est le tag Git sans le `v` (`release.yml:47`, `VERSION="${GITHUB_REF_NAME#v}"`, tags
    construits aux lignes 73-75) ; `latest` désigne la dernière version non pré-version (`release.yml:75` ; une pré-version
    `X.Y.Z-rcN` ne déplace pas `latest`, `release.yml:42-45`) ; les deux compose fournis portent `gcorbaz/kesh:latest`
    (`docker-compose.yml:46`, `docker-compose.prod.yml:62`) ; **`docker-compose.yml:44-47`** avertit qu'un
    `docker compose up -d --build` depuis un clone **étiquette le build local `gcorbaz/kesh:latest`**, que les `up -d`
    suivants emploient sans tirer : règle à écrire en partie (c).
  - **Épreuve** (étape 0, sur une installation jetable, non sur le NAS de production) : avec la ligne fixée, `docker
    compose pull` puis `up -d` tirent bien `gcorbaz/kesh:X.Y.Z` ; `/health` rend la même version. La fiche n'écrit rien
    que l'épreuve n'ait confirmé. Le changement de version ensuite renvoie à `sec:mise-a-jour` (77-21), sans rien
    redire.
  - **Motif à écrire** (une phrase) : avec `latest`, un `docker compose pull` suivi d'un `up -d` change de version sans
    que vous l'ayez choisi, migration comprise (une version qui migre exige la sauvegarde d'avant la mise à jour).
- **F4 — macOS (#1910).** Le chapitre ne dit plus « officiellement supporté ». S1 dit : Kesh est pris en charge sur
  **Linux** ; macOS ne sert qu'au développement et à l'évaluation ; Windows avec WSL2 n'est pas testé. Preuve de la
  réserve : l'image est publiée pour `linux/amd64` seulement (`release.yml:69`, `ci.yml:382, 474`), et la CI ne tourne que
  sur Ubuntu (`ci.yml:31`, `runs-on: ubuntu-24.04`) : aucune preuve d'un essai sur macOS ni sur Windows. La liste de
  distributions (« Debian 12+, Ubuntu 22.04 LTS+, Fedora 38+, RHEL 9+, Arch Linux ») n'a **aucune preuve** dans le dépôt :
  elle sort, sauf preuve trouvée à l'étape 0 (F5).
- **F5 — Aucune promesse sans preuve : les chiffres sans source sortent.** Le chapitre garde ce qu'un fichier du dépôt
  établit et retire le reste, ou l'écrit comme estimation non mesurée par Kesh. À l'étape 0, l'agent cherche une preuve
  pour chacun, dans cet ordre (CI, `docs/`, compose, CHANGELOG, issues fermées) ; sans preuve, retrait :
  - **Docker ≥ 24.0 et Docker Compose ≥ 2.20** : aucune preuve trouvée à la rédaction de la fiche (`grep -rn "24\.0\|2\.20"
    docs/*.md README.md` : rien d'utile). Ce que le dépôt établit : les compose emploient le plugin Compose v2
    (`docker compose`, jamais `docker-compose`) et `init: true`, `depends_on.condition`, `${VAR:?message}`. Écriture
    proposée : « Docker avec le plugin Compose (commande `docker compose`) », sans numéro.
  - **Ressources** (1 vCPU, 1 Go de RAM, 5 Go, 50 Go « conservation 10 ans », « 50 à 200 Mo par exercice », « 1 à 3 Go »,
    réseau 1 Mbps) : aucune preuve. Établi : le compose pour Synology limite le conteneur à **1 Go** (`mem_limit: 1g`,
    `docker-compose.prod.yml:221`, « overkill pour usage solo » : `:39`) ; la sauvegarde complète charge les tables en
    mémoire (limite connue, à lire à l'étape 0 sur l'issue ouverte qui la porte). Les autres chiffres sortent, ou se
    disent « estimation » sans promesse.
  - **Linux « SSD recommandé »** : conseil, non promesse ; retrait si rien ne le prouve.
  - **Port 5173** (serveur de développement SvelteKit) : relève du développeur, non de l'administrateur ; retrait du
    tableau (il reste « dev seul » pour qui lit `docker-compose.dev.yml`).
  - **Durée des migrations « 10 à 30 secondes »** (`installation.tex:93`) : aucune preuve ; retrait.
- **F6 — Le tableau des ports se corrige** (R09 à R11). Avec `docker-compose.yml`, Kesh écoute sur **toutes** les
  interfaces de l'hôte ; l'administrateur qui place un proxy sur la même machine remplace `"80:80"` par
  `"127.0.0.1:80:80"`. Une phrase le dit en partie (c) de S4 et de S11. Un port publié par Docker contourne le pare-feu de
  l'hôte (`docker-compose.yml:16-18`, citée au compose) : le dire une seule fois, en S4, et renvoyer à `sec:firewall`.
- **F7 — `/health`** : l'exemple de S8 porte les cinq champs (`status`, `db`, `version`, `forgotPasswordEnabled`,
  `smtpConfigured`) et dit que Kesh rend **503** avec `"status":"degraded"` quand la base ne répond pas
  (`health.rs:50-60`). La vérification de S8 est une étape (`keshetapes`), l'exemple un listing.
- **F8 — Les trois pièges du premier accès s'écrivent dans la 77-17, une fois ; la 77-19 renvoie.**
  1. **Accès réseau à fermer avant `/setup`** (S11) : `POST /api/v1/setup/admin` est une route **publique**, sans
     authentification, ouverte tant qu'aucun utilisateur n'existe ; la première personne qui l'atteint devient
     administrateur (`routes/setup.rs:1-7`, route déclarée `lib.rs:1631`). Elle se ferme d'elle-même après le premier
     succès (410, `setup.rs:4-5`). Conséquence : entre `docker compose up -d` et la création de l'administrateur, aucune
     autre machine ne doit pouvoir joindre le port 80 (lier le port à `127.0.0.1`, ou pare-feu, ou réseau privé), ou
     l'administrateur se crée par `KESH_ADMIN_USERNAME` et `KESH_ADMIN_PASSWORD` (renvoi à la 77-19). Kesh limite la route à
     5 essais en 15 minutes par adresse (`routes/setup.rs:80-92`, quota partagé avec la connexion) : cela ne ferme pas l'accès.
  2. **Cookie `Secure` en HTTP** (S12) : `KESH_COOKIE_SECURE` vaut `true` par défaut (`config.rs:1101-1106`,
     `docker-compose.yml:85`). Sur une adresse en `http://` sans HTTPS, le navigateur refuse le cookie et **la connexion
     échoue sans message utile** (`docker-compose.yml:81-84`). Remède : servir en HTTPS ; à défaut, `KESH_COOKIE_SECURE=false`
     (`true`, `1`, `false`, `0` seuls ; toute autre valeur refuse le démarrage, `config.rs:1105`), avec son risque. Le détail
     (procédure, avertissement au journal, tableau de décision) reste à `premier-demarrage.tex`, section
     « Déploiement LAN HTTP seul » ; la 77-17 y renvoie par `\ref{sec:lan-http-only}`, étiquette posée par la 77-17 sur la
     ligne de titre de cette sous-section (seul changement de ce fichier). **La 77-19 gardera ce label** et ne redira pas la
     règle du piège (note à reporter dans sa fiche).
  3. **Le proxy HTTPS** (S12) : en production, Kesh se sert derrière un proxy qui termine TLS (le manuel le déclare déjà ;
     F9 dit ce que Kesh en exige).
- **F9 — Ce que Kesh exige du proxy, et ce qu'il n'exige pas** (S12, partie c ; chaque ligne prouvée, voir le relevé) :
  - **Exigé par la taille** : `KESH_ADMIN_IMPORT_MAX_MB` (défaut 2048, bornes 1 à 10240, `config.rs:261-264, 970`) ; le proxy
    admet au moins cette taille et un délai de plusieurs minutes sur `/api/v1/admin/` (import et export d'une sauvegarde) ;
  - **Limiteur de tentatives** : Kesh le compte par adresse du socket TCP ; derrière un proxy, tous les utilisateurs
    partagent l'adresse du proxy, et 5 échecs en 15 minutes bloquent **tout le monde** 30 minutes (`.env.example`
    `KESH_RATE_LIMIT_*` ; limite connue, déjà écrite à `premier-demarrage.tex:138`, à vérifier au code à l'étape 0 : les
    limiteurs lisent `ConnectInfo<SocketAddr>`). Écrite **ici**, une fois, en S12 ; `premier-demarrage.tex` la garde dans sa
    propre fiche (77-19) en renvoyant à S12 ;
  - **Non exigé** : `X-Forwarded-Proto` et `X-Real-IP` ne servent pas à Kesh en dehors du filtre de `/mcp` (R40). Les
    exemples gardent ces lignes comme usage courant du proxy, **sans dire que Kesh les exige** ;
  - **En-têtes de sécurité** (HSTS, `X-Frame-Options`, `X-Content-Type-Options`) : le code d'API n'en pose aucun (aucune
    occurrence dans `crates/kesh-api/src`) ; les exemples les posent au proxy. À reconfirmer à l'étape 0 (un ajout par
    `tower-http` ne se grep pas toujours : lire `lib.rs` autour des couches) avant d'écrire « Kesh n'en pose pas ».
  - **Aucun test de Kesh ne couvre Nginx, Caddy ni Traefik** (aucune occurrence dans `scripts/`, `.github/`, `crates/*/tests`) :
    chaque exemple est dit « exemple à adapter » ; le chapitre ne promet pas qu'il fonctionne avec toute version.
- **F10 — Traefik et ses extensions** : S15 garde le compose en sidecar, le limiteur de débit et les en-têtes (les
  lignes de configuration se copient du manuel actuel, sans changer de sens). Les **extensions tierces** (CrowdSec,
  Coraza, ModSecurity, `docker-socket-proxy`) sortent : Kesh ne les teste pas et le guide (point 14) interdit de nommer un
  logiciel tiers. À confirmer (Q1 et Q2).
- **F11 — La note « chapitres réécrits » en tête du manuel d'administration.** `CLAUDE.md` (§ *Documentation à
  synchroniser*) veut « une note en tête de chaque manuel » qui liste les chapitres déjà réécrits. **Aucun des deux
  manuels n'en porte encore** (`grep -rn "réécrit" docs/manual/fr/user-manual.tex docs/manual/fr/admin-manual.tex` : vide).
  La 77-17 pose celle du manuel d'administration : un encadré `keshnote` dans `admin-manual.tex`, entre
  `\tableofcontents` et `\clearpage` (la garde G29 d bis ne contrôle que l'espace après le premier `\input`), qui dit :
  « Ce manuel est réécrit chapitre par chapitre en langage clair. Déjà réécrits : *Prérequis système*, *Installation*. Les
  autres chapitres gardent leur rédaction ancienne. » La note du manuel utilisateur manque (Facturation en est le seul
  chapitre réécrit) : **question Q4**.
- **F12 — L'annexe « Ce qui a changé »** reçoit une entrée par mention de version sortie du corps (guide point 13), ici
  les changements qui touchent l'installation : le refus de démarrer avec un placeholder de gabarit (JWT, mot de passe
  administrateur), les deux mots de passe MariaDB obligatoires avec `docker-compose.yml`, le port 3306 non publié, la
  sauvegarde `.keshbackup` qui emporte les pièces (taille, durée, proxy). **Chaque entrée se vérifie au `CHANGELOG.md`**
  (fichier et ligne au Dev Agent Record) ; la version se lit au CHANGELOG, pas à la mémoire. Une version hors des quinze
  dernières n'a pas d'entrée (la fenêtre de l'annexe, texte d'ouverture de l'annexe).
- **F13 — Les noms de tiers.** Le guide (point 14) interdit tout nom de logiciel ou d'entreprise tiers. Un manuel
  d'administration ne peut pas se passer de **Docker**, **Docker Compose** et **MariaDB** (le compose les nomme), ni du
  proxy qu'il décrit. **La fiche propose** de garder : Docker, Docker Compose, MariaDB, Nginx, Caddy, Traefik, Synology DSM,
  Container Manager, Let's Encrypt ; de retirer : CrowdSec, Coraza, ModSecurity, `docker-socket-proxy`, les noms de
  modèles de NAS, les services PayPal et Stripe **dans les phrases de description** (ils restent dans les noms de
  variables et d'hôtes, qui sont des valeurs techniques) et le nom de l'office fédéral des cours de change (« les cours
  officiels de la Confédération »). La garde G26 compare des empreintes qui ne nomment personne : elle dira quels noms
  passent ; **question Q1**.
- **F14 — Aucune capture** : ce chapitre décrit des commandes et des fichiers ; la partie (b) est une suite de commandes,
  chacune dans un listing, avec ce qu'elle affiche (guide point 5). Les écrans de Container Manager et du Portail DSM se
  décrivent par leurs libellés ; aucun n'est capturé (l'outil de la 77-1b ne porte que le manuel utilisateur).
- **F15 — Les gestes de DSM ne se promettent pas.** Le chapitre garde ce qui se vérifie : le dossier, `docker-compose.prod.yml`,
  le réseau `frontend` à créer (`docker-compose.prod.yml:11-14, 224-226`, `external: true`), la base hors compose
  (`docker-compose.prod.yml` ne porte que `kesh-api`), `127.0.0.1:80:80` (`:186`). Les libellés de menus de DSM
  (« Portail de connexion → Avancé → Proxy inversé », etc.) viennent de l'installation de la production : à relire par
  l'agent contre le NAS de production **en lecture seule** (`~/kesh/` et l'API restent en lecture seule), ou marqués
  « selon votre version de DSM ». Les prérequis de DSM (« DSM ≥ 7.2 », modèles x86-64, ≥ 2 Gio de RAM, ≥ 10 Gio libres)
  n'ont aucune preuve dans le dépôt : seul « x86-64 » est établi (R01). **Question Q5.**

## Critères d'acceptation

- **AC1 — Docker d'abord.** S7 présente Docker Compose comme la manière la plus simple d'installer Kesh ; l'installation
  depuis les sources est dite en une phrase, sans procédure ni promesse (F2).
- **AC2 — Version de l'image fixée (#1908).** S10 dit de préférer `gcorbaz/kesh:X.Y.Z` à `latest`, avec le geste, le motif
  et la règle du `--build` (F3) ; l'épreuve sur installation jetable est au Dev Agent Record.
- **AC3 — macOS (#1910).** Aucune phrase du chapitre ne dit « officiellement supporté » ; S1 dit Linux pris en charge,
  macOS réservé au développement, Windows non testé (F4) ; le chapitre est cohérent de bout en bout (`grep -n
  "support" prerequis-systeme.tex installation.tex` au Dev Agent Record).
- **AC4 — Les trois pièges.** S11 (accès à fermer avant `/setup`), S12 (cookie `Secure` en HTTP, proxy HTTPS, limiteur
  partagé) disent chacun la règle, sa cause et son remède, une seule fois dans le manuel (F8) ; `\ref{sec:lan-http-only}`
  résout.
- **AC5 — Aucune promesse sans preuve.** Chaque règle du chapitre figure au relevé `77-17-inventaire-regles.md` (créé par
  la story, une ligne par marqueur `% R###`, avec fichier et ligne de sa preuve) ; le total des marqueurs du chapitre
  (`structure`) égale le total du relevé. Les chiffres de F5 sont prouvés ou absents.
- **AC6 — Les trois parties, le langage clair.** Sur chaque fichier : `mesure` ne rend aucune phrase au-dessus de 25 mots
  (20 dans une étape) ni aucun paragraphe de plus de cinq phrases ; `glossaire` aucun terme à éviter ; `structure` aucune
  partie manquante, aucun `\subsubsection` ni `\paragraph` restant. Les mesures avant et après (tableau du Contexte)
  sont au Dev Agent Record, avec la commande.
- **AC7 — Toute règle visible s'écrit.** Chaque refus (démarrage refusé : JWT, mot de passe administrateur, valeur
  `KESH_COOKIE_SECURE` ; `413` du proxy ; Compose qui refuse sans mot de passe MariaDB), chaque borne (JWT ≥ 32,
  administrateur ≥ 12, `KESH_PORT`, plafond d'import) et chaque effet visible (cookie, 503 de `/health`) est en partie (c)
  d'une section, en liste ou en tableau `keshrefus` (guide point 15).
- **AC8 — Les étiquettes se conservent.** Les neuf étiquettes de la table du Périmètre résolvent (`make -C docs/manual
  admin` sans `undefined reference`), plus `sec:lan-http-only` ; aucune autre étiquette du manuel ne casse (compilation
  des deux manuels).
- **AC9 — Pas de version ni d'issue dans le corps.** `grep -nE '[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}'` sur les deux fichiers
  ne rend que les URL `raw.githubusercontent.com/.../v<\keshVersion>/...` et les exemples d'adresse (listings) ; chaque
  mention de version retirée a son entrée dans l'annexe (F12).
- **AC10 — Les gardes.** `textes_coherents` vert : **G29** (liste fermée : aucun chapitre ni `\input` ajouté ou retiré ;
  `docs/manual/chapitres.txt` inchangé), **G19** (toute URL `raw.githubusercontent.com` pointe sur le tag `v<\keshVersion>`,
  jamais `main`), G2 (« Réglages »), G25 (« projet »), G26 (noms de tiers), G4/G5/G20, et la garde qui lit les compose
  (`configuration_transmise`) si le chapitre cite une variable. La garde de la 77-1c n'existe pas encore (D16) : le
  chapitre ne s'inscrit pas à la liste CI.
- **AC11 — Compilation.** `make -C docs/manual admin` et `user` compilent sans erreur ni `Overfull \hbox` nouveau
  (`\sloppy` conservé là où il l'est, `\keshdebuttroisparties`/`\keshfintroisparties` posés), sur une copie de travail ;
  PDF non commités (les PDF se régénèrent à la release).
- **AC12 — La note et l'annexe.** La note du manuel d'administration (F11) et les entrées de l'annexe (F12) existent ; la
  note liste les deux chapitres.
- **AC13 — Le manuel, PDF compris.** Le manuel d'administration lu **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`)
  ne contredit plus le code sur les trois affirmations fausses du Contexte, et ne répète aucune règle des sections de
  F8 hors de S11 et S12 (`grep` de la valeur : « 127.0.0.1:80 », « COOKIE_SECURE », « setup/admin », « 2048 »).
- **AC14 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ne se lancent (décision du Project Lead) ; seuls
  les gardes de texte et `make fr` (ici `make -C docs/manual admin user`) tournent.

## Tâches

- [ ] **Étape 0** : relire la fiche contre le code à la base de la branche ; relever la preuve de chaque chiffre de F5 ;
  contrôler les deux affirmations de F9 notées « à reconfirmer » (en-têtes de sécurité, limiteur par adresse du socket) ;
  rechercher les issues ouvertes du chapitre (lecture seule) ; **épreuve de F3** sur une installation jetable ; mesurer
  avant ; créer `77-17-inventaire-regles.md` (tableau du relevé ci-dessous, complété).
- [ ] T1 — Réécrire `prerequis-systeme.tex` (S1 à S6), une section à la fois ; `\keshdebuttroisparties` en tête,
  `\keshfintroisparties` en queue ; mesurer ; commit.
- [ ] T2 — Réécrire `installation.tex`, S7 à S12 (Docker, secrets, version, pièges) ; commit.
- [ ] T3 — S13 à S17 (exemples de proxy, Traefik, Synology) ; commit.
- [ ] T4 — Poser `\label{sec:lan-http-only}` dans `premier-demarrage.tex` ; la note de tête (F11) ; l'annexe (F12) ; commit.
- [ ] T5 — **Manuel** : relever dans les autres chapitres (`grep -rn` sur la valeur) toute règle redite que S4, S11, S12
  possèdent désormais (`premier-demarrage.tex:23, 138`, `securite.tex`), et les noter pour la 77-19 et la 77-22
  (**aucune modification de leur texte** hors la ligne `\label`) ; commit.
- [ ] T6 — Gardes ciblées, compilation, mesure après ; recette de relecture du PDF aplati (AC13). Poussée de la branche
  à chaque étape franchie.

## Gates

Story de documentation, aucun code : toute compilation et tout test passent par la place de la station et par
`scripts/mem-guard.sh` (même procédure que la 77-1a) :

- entre deux étapes : `station-place scripts/mem-guard.sh cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ;
- `station-place make -C docs/manual admin user` (copie de travail ; PDF non commités) ;
- au dernier commit : le même gate ciblé, vert sur la tête de la branche. **Ni E2E ni gate complet** (décision du Project
  Lead pour les stories de documentation). Le story file n'écrit que ce qui a tourné.
- Revue : `bmad-code-review` selon la règle d'itération (passes en contexte frais, modèles alternés, axes exercés et non
  exercés déclarés) ; le prompt de chaque passe cite `docs/manual/guide-de-redaction.md` et le manuel d'administration,
  **PDF compris**, aplati avant de greper. Le chapitre entre dans `main` dès que sa revue est close.

## Relevé des règles et de leurs preuves (point de départ du fichier `77-17-inventaire-regles.md`)

Légende : **✔** preuve lue à la rédaction de la fiche (ligne citée) ; **E0** à prouver à l'étape 0 (source nommée) ;
**✘** non prouvable, la règle sort ou devient une estimation déclarée. Les lignes sont celles de `a3edf190c`.

| R | Règle (section) | Preuve |
|---|---|---|
| R01 | L'image n'est publiée que pour `linux/amd64` (S1, S16) | ✔ `.github/workflows/release.yml:69` |
| R02 | macOS : développement et évaluation seulement ; Windows (WSL2) non testé (S1) | ✔ `ci.yml:31` (Ubuntu seule) ; décision du Project Lead (#1910) |
| R03 | Docker avec le plugin Compose, commande `docker compose` (S2) | ✔ compose ; numéros de version ✘ (F5) |
| R04 | Le compose fournit MariaDB 10.11 (S2, S8) | ✔ `docker-compose.yml:4` (`mariadb:10.11`), `.env.example` (« MariaDB 10.11+ ») |
| R05 | Un proxy HTTPS est nécessaire en production (S2, S12) | ✔ `.env.example` (cookie `Secure`), `config.rs:1101-1106` |
| R06 | Le conteneur du compose Synology est limité à 1 Go (S3) | ✔ `docker-compose.prod.yml:221` |
| R07 | Chiffres de ressources (S3) | ✘ F5 |
| R08 | `docker-compose.yml` publie le port 80 sur toutes les interfaces (S4, S11) | ✔ `docker-compose.yml:163` ; prod `:186` et dev `:15` en `127.0.0.1` |
| R09 | Le port 3306 n'est pas publié (S4) | ✔ `docker-compose.yml:16-23` ; dépannage en loopback seulement |
| R10 | Un port publié par Docker contourne le pare-feu de l'hôte (S4) | ✔ commentaire `docker-compose.yml:16-18` |
| R11 | Avec `docker-compose.prod.yml`, la base n'est pas dans le compose (S4, S16) | ✔ `docker-compose.prod.yml` (service `kesh-api` seul) |
| R12 | `KESH_PORT` : défaut 80 ; 0 ou valeur invalide : 80, avec avertissement (S5) | ✔ `config.rs:648-657` |
| R13 | `KESH_HOST` : défaut `127.0.0.1` hors Docker ; `0.0.0.0` dans les compose (S5, S7) | ✔ `config.rs:669` ; `docker-compose.yml:70` |
| R14 | Sous Linux, un utilisateur non root ne lie pas un port < 1024 (S5) | ✔ `.env.example` (option d) |
| R15 | Hors Docker, `KESH_ADMIN_BACKUP_DIR` doit être inscriptible, sinon import et export sont refusés (S5) | ✔ `.env.example` ; refus : E0 (`routes/admin.rs`) |
| R16 | Cours de change : hôte, HTTPS, pas de redirection ; sans exercice multi-devises ouvert, aucun appel automatique ; calendrier des appels (S6) | E0 : code du récupérateur de cours (`kesh-api`, `kesh-core`) ; le calendrier de `prerequis-systeme.tex:67-69` se relit ligne à ligne |
| R17 | PayPal et Stripe : appel seulement au téléchargement lancé par un utilisateur (S6) | E0 : `routes/paypal_imports.rs`, `stripe_imports.rs` ; hôtes ✔ `.env.example` |
| R18 | Le mandataire sortant se règle par `HTTPS_PROXY` ; il faut l'ajouter sous `environment:` du compose (S6) | ✔ `docker-compose.yml:59-63` (seules les variables listées passent) ; `HTTPS_PROXY` absent des compose ; lu par la bibliothèque HTTP : E0 |
| R19 | Le compose se télécharge au tag de la version du manuel, jamais à `main` (S8) | ✔ garde G19 |
| R20 | `docker compose up -d` tire l'image publiée ; aucune construction (S7, S8) | ✔ `docker-compose.yml:39-46` |
| R21 | `up -d --build` depuis un clone étiquette le build `gcorbaz/kesh:latest` (S10) | ✔ `docker-compose.yml:44-47` |
| R22 | Le tag d'image est le numéro de version sans `v` ; `latest` ne bouge pas pour une pré-version (S10) | ✔ `release.yml:47, 42-45, 73-75` |
| R23 | `KESH_JWT_SECRET` : obligatoire, 32 caractères au moins ; refus s'il contient `change-me`, `GENERATE_ME` ou est de la forme `<…>` (S9) | ✔ `config.rs:727-733` |
| R24 | `KESH_ADMIN_PASSWORD`, s'il est posé : 12 caractères au moins, ni `changeme`, ni placeholder ; sinon `/setup` crée l'administrateur (S9, S11) | ✔ `config.rs:695-710` (`InsecureAdminPassword`, puis `WeakAdminPassword`, `config.rs:47-48, 200-201`) |
| R25 | Avec `docker-compose.yml`, `MARIADB_ROOT_PASSWORD` et `MARIADB_PASSWORD` sont obligatoires : Compose refuse de démarrer en nommant la variable (S9) | ✔ `docker-compose.yml:12, 15` (`${…:?…}`) |
| R26 | MariaDB ne lit ces mots de passe qu'à la création de la base ; les changer ensuite dans `.env` ne les change pas (erreur 1045) (S9) | ✔ commentaire `docker-compose.yml:6-10` ; 1045 : E0 (`sec:mariadb-mdp`) |
| R27 | Kesh avertit au démarrage d'un mot de passe applicatif recopié du gabarit ; rien ne signale le mot de passe root resté au gabarit (S9) | E0 : `config.rs` (avertissement), `.env.example:443-446` |
| R28 | `DATABASE_URL` est composée par `docker-compose.yml` ; la ligne du `.env` n'y sert pas, elle sert à `docker-compose.prod.yml` (S9, S16) | ✔ `docker-compose.yml:66` ; `docker-compose.prod.yml` (`${DATABASE_URL}`) |
| R29 | Mot de passe en hexadécimal : un `/` de base64 casse l'URL (S9) | ✔ `.env.example` |
| R30 | Une valeur contenant `$` se met entre apostrophes simples (S9) | ✔ `.env.example` |
| R31 | `.env` n'entre pas dans Git et se protège (`chmod 600`) (S9) | ✔ `.gitignore:14` ; `.env.example` |
| R32 | `docker compose up -d` relit `.env` ; `restart` non (S8, S10) | ✔ commentaire `docker-compose.yml:59-63` |
| R33 | Seules les variables listées sous `environment:` du compose atteignent Kesh (S9) | ✔ commentaire du compose ; test `configuration_transmise` |
| R34 | `/health` : cinq champs ; 503 `degraded` si la base ne répond pas (S8) | ✔ `routes/health.rs:42-60` |
| R35 | `POST /api/v1/setup/admin` est public, ouvert tant qu'aucun utilisateur n'existe ; la première personne qui l'atteint devient administrateur ; il se ferme (410) au premier succès (S11) | ✔ `routes/setup.rs:1-7, 80` ; `lib.rs:1631` |
| R36 | `/setup` : 5 essais en 15 minutes par adresse, quota partagé avec la connexion (S11) | ✔ `routes/setup.rs` (étape 0) |
| R37 | `KESH_COOKIE_SECURE` : `true` par défaut ; seules `true`, `1`, `false`, `0` sont admises ; autre valeur : démarrage refusé (S12) | ✔ `config.rs:1101-1106` |
| R38 | Sur une adresse `http://`, le navigateur refuse le cookie `Secure` : la connexion échoue (S12) | ✔ commentaire `docker-compose.yml:81-84` ; essai : E0 |
| R39 | Derrière un proxy, tous les utilisateurs partagent l'adresse du proxy pour le limiteur ; 5 échecs en 15 minutes bloquent tout le monde 30 minutes (S12) | E0 : `ConnectInfo<SocketAddr>` dans `routes/auth.rs`, `.env.example` `KESH_RATE_LIMIT_*` ; issue ouverte qui la porte |
| R40 | Kesh ne lit `X-Forwarded-For` et `X-Real-IP` que dans le filtre d'adresse de `/mcp` (S12) | ✔ `mcp/reseau.rs:76, 196, 202` ; aucune autre occurrence dans `crates/kesh-api/src` |
| R41 | `KESH_ADMIN_IMPORT_MAX_MB` : défaut 2048, bornes 1 à 10240 ; le proxy admet au moins cette taille sur `/api/v1/admin/` (S12, S13, S14) | ✔ `config.rs:261-264, 970` |
| R42 | Les exemples Nginx, Caddy et Traefik ne sont pas testés par Kesh (S13 à S15) | ✔ aucune occurrence hors `docs/` |
| R43 | Un `location` Nginx n'hérite pas des directives `proxy_*` d'un autre (S13) | E0 : documentation du produit tiers (non prouvable au dépôt : écrire comme conseil, ou retirer) |
| R44 | Traefik : limiteur de débit, en-têtes ; ne pas publier le port 80 de `kesh-api` derrière lui (S15) | E0 : à essayer sur une installation jetable, sinon « exemple à adapter » |
| R45 | Avec `docker-compose.prod.yml`, le réseau Docker externe `frontend` se crée avant le premier démarrage (S16) | ✔ `docker-compose.prod.yml:11-14, 224-226` |
| R46 | `docker-compose.prod.yml` lie le port 80 à `127.0.0.1` (S16, S17) | ✔ `docker-compose.prod.yml:186` |
| R47 | Prérequis de DSM (version, modèles, RAM, disque) (S16) | R01 pour « x86-64 » ✔ ; le reste ✘ ou E0 (Q5) |
| R48 | Container Manager redémarre les conteneurs au démarrage de DSM (S16) | ✔ `restart: unless-stopped` du compose ; comportement de DSM : E0 / ✘ |

Les marqueurs `% R###` du chapitre prennent ces numéros ; la validation vérifie que chaque marqueur a sa ligne et chaque
ligne son marqueur (les lignes ✘ n'ont pas de marqueur : leur règle est retirée).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « Prérequis système » et « Installation » sont réécrits en langage clair,
  section par section (ce que c'est, comment faire, règles et limites). Docker est présenté en premier.
- Le manuel dit de fixer la version de l'image (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`.
- macOS n'est plus dit « officiellement supporté » : Kesh est pris en charge sur Linux, macOS sert au développement.
- Le manuel dit les trois pièges du premier accès : l'accès réseau à fermer avant la création de l'administrateur, le
  cookie `Secure` en HTTP, le proxy HTTPS.
- Le tableau des ports est corrigé : `docker-compose.yml` publie le port 80 sur toutes les interfaces.

## Décisions du Project Lead (2026-12-05, à reprendre à la validation)

- Docker est la manière la plus simple d'installer Kesh et se présente en premier.
- L'installation sans Docker est « possible depuis les sources » ; son écriture au manuel est l'issue #1907, **laissée** (F2).
- Fixer la version de l'image est préférable à `latest` (#1908, **traitée**, F3).
- macOS : « officiellement supporté » puis « développement » se corrige (#1910, **traitée**, F4).
- Aucune promesse sans preuve ; chaque règle se vérifie au code, au compose et à `.env.example` (F5, relevé).
- Le chapitre dit les trois pièges : cookie `Secure` en HTTP, proxy HTTPS, accès réseau à fermer avant `/setup` (F8).
- Toute règle visible s'écrit au manuel ; pas d'E2E ; le chapitre entre dans `main` dès sa revue close.

## Questions pour le Project Lead

- **Q1 — Noms de tiers (F13).** Le guide (point 14) interdit tout nom de logiciel tiers, mais un manuel d'administration
  nomme Docker, MariaDB et le proxy. Proposition : autoriser dans ce manuel les produits que l'administrateur installe ou
  configure (Docker, Compose, MariaDB, Nginx, Caddy, Traefik, Synology DSM, Container Manager, Let's Encrypt), et retirer
  les autres. Une phrase de plus au guide ? La story avance sur cette proposition, sans modifier le guide.
- **Q2 — Traefik (F10).** Garder S15 avec son limiteur de débit et ses en-têtes, sans les extensions tierces ? Alternative :
  retirer S15 et ne garder que Nginx et Caddy.
- **Q3 — #1907 (F2).** Laisser l'installation depuis les sources à une story à part (proposé), ou la traiter ici ? La
  traiter exige une machine d'essai et allongerait le chapitre d'au moins une section.
- **Q4 — Note des chapitres réécrits (F11).** Aucun manuel n'en porte. La 77-17 pose celle de l'administration ; faut-il
  que la 77-17 pose aussi celle du manuel utilisateur (Facturation), ou une story à part ?
- **Q5 — Synology (F15).** Quelle version de DSM et quel modèle tiennent les livres de production, et le manuel peut-il
  les nommer comme « version essayée » ? Sans réponse, la fiche écrit « selon votre version de DSM » et ne cite aucun
  prérequis de DSM hors « x86-64 ».

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `prerequis-systeme.tex`, `installation.tex`, une ligne dans `premier-demarrage.tex`,
`admin-manual.tex` (la note), `utilisateur/annexes.tex` (l'annexe), `77-17-inventaire-regles.md`. **Dix-sept sections pour
deux chapitres** : la règle de splitting compte les modules, pas les sections ; si la validation recycle
ses défauts (une passe N+1 de sévérité égale), signaler le signal au Project Lead et scinder au chapitre : 77-17a
(prérequis, S1 à S6) et 77-17b (installation, S7 à S17).

### Ce qui doit rester vrai

- Les étiquettes de la table du Périmètre ne changent pas de nom.
- `docs/manual/chapitres.txt` et les lignes `\input` de `admin-manual.tex` ne changent pas (G29).
- Les gestes de mise à jour, sauvegarde, sécurité restent aux chapitres qui les portent (renvois par `\ref`).
- Aucun numéro d'issue, aucune mention de version dans le corps.

### Prémisses à confirmer à l'étape 0

- Les lignes citées (elles sont celles de `a3edf190c`) ; la prémisse de F9 sur les en-têtes de sécurité ; la prémisse de
  R39 sur le limiteur ; les prémisses E0 du relevé.
- Que `make -C docs/manual admin` compile à `a3edf190c` avant tout changement (point de départ).

### Références

- `docs/manual/guide-de-redaction.md`, `docs/manual/README.md`, `docs/manual/chapitres.txt`, `docs/manual/shared/gabarit-section.tex`.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex` (modèle), `_bmad-output/implementation-artifacts/77-1a-inventaire-regles.md` (modèle du relevé).
- `docker-compose.yml`, `docker-compose.prod.yml`, `.env.example`, `.github/workflows/release.yml`,
  `crates/kesh-api/src/config.rs`, `routes/setup.rs`, `routes/health.rs`, `mcp/reseau.rs`.
- Issues : #1507 (epic), #1907, #1908, #1910, #173 (limite connue, non traitée).

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Completion Notes List

*(à remplir : mesures avant et après, épreuve de F3, preuves de l'étape 0, grep AC3 et AC9, entrées de l'annexe avec leur ligne de CHANGELOG)*

### File List

*(à remplir)*

## Change Log

- 2026-12-05 : fiche rédigée (Opus 5.5). Validation non commencée.
