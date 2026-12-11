# Story 77-17 : Manuel d'administration, prérequis système et installation (#1507)

Status: done

*Fiche rédigée le 2026-12-05 (Opus 5.5) selon le gabarit de `bmad-create-story`, worktree `kesh-77-17`, branche
`story/77-17-admin-installation` partie de `origin/main` à `a3edf190c` (qui contient la 77-0). Epic 77, grand epic par
dérogation, livré chapitre par chapitre (`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`).
Modèle : la fiche de la 77-1a (`77-1a-guide-gabarit-glossaire-pilote.md`) et son chapitre pilote Facturation
(`docs/manual/fr/chapitres/utilisateur/facturation.tex`). **Aucune migration, aucun code de production, aucun changement
d'API.** Aucune compilation ni aucun gate lancé pour écrire la fiche ; les mesures citées sont celles de
`scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code citées avec leur ligne, à `a3edf190c`.*

*Mise à jour du 2026-12-08 selon deux décisions de Guy (voir « Décisions de Guy du 2026-12-08 ») : l'exemple Traefik sort du
manuel d'administration, et le fichier d'installation publié ne change pas dans cette story.*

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
| `docs/manual/fr/chapitres/administration/installation.tex` | 499 | `sec:reverse-proxy` (configuration, serveur MCP, mise à jour, sauvegarde), `sec:synology` (monitoring, serveur MCP, sauvegarde, mise à jour). **`sec:traefik` est supprimée** (F10) |

Plus :

- l'annexe « Ce qui a changé, version par version » (`sec:evolutions-par-version`, dans
  `docs/manual/fr/chapitres/utilisateur/annexes.tex`, qui couvre les deux manuels : `mise-a-jour-de-kesh.tex:24`) ;
- **une ligne** dans la note « chapitres réécrits », tenue par la 77-16 au chapitre « À propos de ce manuel » (voir F11) ;
- trois lignes de `premier-demarrage.tex` (chapitre de la 77-19), sans autre changement de ce fichier (F8) : l'étiquette
  `\label{sec:lan-http-only}`, et les deux phrases de sécurité des lignes 23 et 39, qui contrediraient le nouveau chapitre
  (validation P4, L5) ;
- **trois lignes d'autres chapitres, qui citent Traefik** (F10) : `le-serveur-mcp.tex:125` (le renvoi `\S\ref{sec:traefik}` sort),
  `sauvegarde-et-restauration.tex:596` (la phrase sur le réseau de la « recette Traefik » se corrige) et
  `a-propos-de-ce-manuel.tex:25` (« Nginx, Traefik ou équivalent » devient « Nginx, Caddy ou équivalent ») ; ces trois chapitres
  relèvent des 77-22, 77-20 et 77-16, qui reçoivent la note ; seules ces lignes changent ;
- **la ligne « Port 80 : localhost uniquement » de `docs/manual/fr/chapitres/administration/annexes.tex:36`**, corrigée
  ici ; ce fichier relève de la **77-25** (A15), mais la 77-17 corrige cette ligne, comme décidé, et le dit à la 77-25 ;
  seule cette ligne de ce fichier change ;
- **le site** : `website/installer.html` et sa jumelle `website/en/install.html` : quatre passages déjà corrigés, deux à
  aligner au développement, lignes 85 et 100 (F17).

**Hors périmètre, pour ne pas chevaucher** :

- **77-18 (`configuration.tex`)** : les variables d'environnement, les logs, MariaDB, PayPal et Stripe (création de
  l'application, pose des identifiants), le multi-société. La 77-17 ne garde de PayPal et de Stripe que l'**accès
  sortant** (hôte, port, déclencheur) et renvoie à `sec:paypal-api` et `sec:stripe-api`.
- **77-19 (`premier-demarrage.tex`)** : la création de l'administrateur à `/setup` et par `.env`, le SMTP, les modèles
  d'e-mail, le recovery, la procédure détaillée du déploiement HTTP seul (valeurs acceptées, avertissement au journal),
  l'onboarding. La 77-17 dit **la règle du piège** et renvoie au détail (F8).
- **77-20, 77-21** : sauvegarde, mise à jour. Le geste de **changer** de version, une fois l'image fixée, revient à la
  **77-21** ; la 77-17 renvoie à `sec:mise-a-jour` (F3, M1).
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
  0.15.0 » (`installation.tex:165`), « depuis la 0.13.0 » du port 3306. Les URL `…/v0.25.1/…` (`installation.tex` l. 23, 34 et 370) ne sont pas des mentions de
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
- **Ce que `main` v0.25.0 et v0.25.1 changent pour ces deux chapitres** (relu le 2026-12-08, à `4110a6b2e`) : `docker-compose.yml`,
  `docker-compose.prod.yml`, `.env.example`, `release.yml`, `config.rs`, `routes/setup.rs`, `routes/health.rs`, `auth/bootstrap.rs`,
  `main.rs` et `mcp/reseau.rs` sont **inchangés** depuis `a3edf190c` : les preuves du relevé tiennent, aux lignes près citées
  ici. Changent seulement : `lib.rs` (+12 lignes à partir de la ligne 593 : la route `/api/v1/setup/admin` est à la ligne
  1643), `ci.yml` (+41 lignes, un job d'audit : `platforms: linux/amd64` aux lignes 423 et 515), les URL `v0.25.1` d'`installation.tex`
  (les trois listings `curl` : G19 les impose), `mise-a-jour-de-kesh.tex` (+31 lignes : la « voie recommandée » passe à la ligne 699)
  et `sauvegarde-et-restauration.tex` (+13 lignes à partir de la ligne 822 : le renvoi au proxy est à la ligne 937).
  La migration de la 0.25.0 (structure seule, `mise-a-jour-de-kesh.tex` l. 91), la sauvegarde d'avant la mise à jour qu'elle
  exige, les lots de paiement (rôles : libération d'une facture et annulation d'un lot téléchargé réservées à l'administrateur
  en session), les lots « inconnus » à l'import d'une sauvegarde (`routes/admin.rs`) et le refus d'un niveau de rappel à frais sans
  compte **ne tombent dans aucune des seize sections** : le premier point se dit par renvoi en S10 (F3), les autres relèvent des
  77-19, 77-20 et 77-21, à qui la note de T5 les signale.
- **Issues de documentation du même chapitre** (relevé `gh issue list`, lecture seule, 2026-12-05), ouvertes, P3, toutes
  `documentation` :
  - **#1908** : écrire le geste de fixer la version de l'image Docker, aux chapitres « Installation **et Mise à jour** » ;
    **traitée pour moitié par cette story** : la 77-17 écrit le geste de **fixer** (S10), la 77-21 celui de **changer** le
    numéro fixé ; l'issue ne se ferme qu'à la 77-21 (règle « une issue, une release » : pas de scission de l'issue) ;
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
  | S4 | Ports et exposition au réseau | tableau corrigé ; port 80 publié sur toutes les interfaces avec `docker-compose.yml` ; avec un proxy sur l'hôte, publication sur `127.0.0.1:8080` (F6) ; 3306 non publié. **S4 possède la valeur `127.0.0.1:8080`** : les autres sections y renvoient ou la citent (M-B) |
  | S5 | Changer le port d'écoute | les options de `.env.example` qui relèvent de l'administrateur (F6 bis) |
  | S6 | Accès sortant | cours de change, PayPal, Stripe, mandataire ; les trois étiquettes `sec:acces-sortant-cours`, `-paypal` et `-stripe` se posent dans S6, **hors titre** (AC6 interdit tout `\paragraph`) : un `\label` hors titre prend le numéro du dernier objet numéroté, donc **les trois renvoient à S6**. C'est acceptable ; les renvois de `configuration.tex:492, 556`, de `mise-a-jour-de-kesh` et de `sauvegarde-et-restauration` pointent donc tous sur S6 (L-5) |
  | S7 | Choisir la méthode d'installation | Docker en premier ; sources en une phrase (F2) |
  | S8 | Installer avec Docker Compose | dossier, compose au tag, `.env` ; **le démarrage n'est pas ici** : il vient en S11, une fois les secrets (S9), la version (S10) et la voie de fermeture de `/setup` posés (F8 bis) |
  | S9 | Poser les secrets du fichier `.env` | **le geste** : générer, coller, vérifier ; les règles (valeurs, apostrophes, longueur, hexadécimal, variables transmises) restent à `sec:env-vars` (77-18), où S9 renvoie (F16) |
  | S10 | Fixer la version de l'image | `gcorbaz/kesh:X.Y.Z` (F3) |
  | S11 | Fermer l'accès, puis démarrer | piège de `/setup` (F8) ; **l'unique premier `docker compose up -d`** et la vérification de `/health` (F7, F8 bis) |
  | S12 | Servir Kesh en HTTPS | ce que Kesh exige du proxy, cookie `Secure`, taille et durée, limiteur de tentatives (F8, F9) |
  | S13 | Exemple : Nginx | `sec:reverse-proxy`, qui reste sur cet exemple ; les renvois qui citent « le proxy » en général (`configuration.tex:152`, `sauvegarde-et-restauration.tex:797, 937`) visent S12 : leur correction est notée pour les 77-18 et 77-20 (L12) |
  | S14 | Exemple : Caddy | |
  | S15 | Installer sur un NAS Synology | prérequis, dossiers, compose, réseau `frontend`, **base et compte à créer d'abord, `DATABASE_URL` vers l'IP du NAS (F15 bis)**, Container Manager, un seul premier démarrage (F8 bis), vérification, limites (`sec:synology`) |
  | S16 | Proxy inversé et certificat de DSM | Portail de connexion, en-têtes, Let's Encrypt ; le proxy de DSM suit vers `http://127.0.0.1:8080` (F6) ; **ouvert seulement après la création de l'administrateur (F8 bis)** |

  **La scission de S15 est déconseillée** (L-4). Une seconde moitié sortirait de la section bornée par G14 à G16 :
  G16(e) rougirait sur « Hyper Backup, Snapshot Replication » (`installation.tex:496`), absent de
  `HYPER_BACKUP_HORS_SYNOLOGY`. S15 doit aussi contenir « Container Manager » (`parts[0].contains`) et ne pas citer
  `MARIADB_ROOT_PASSWORD` (G16(a)). Si S15 dépasse 25 règles, on la garde entière ; une scission exige de n'y déplacer
  aucun de ces trois sujets. **Les
  gardes G14, G15 et G16 de `configuration_transmise` bornent la « section Synology » de `sec:synology` au `\subsection`
  suivant** (`tests/common/manuel.rs:216-243`) : l'étiquette `sec:synology` **reste sur la ligne même du `\subsection`**
  de S15 (`section()` panique sinon), et tout texte de DSM qui passe en S16 ou dans une sous-section sortie de S15 est
  relu comme hors Synology (AC10).
  `le-serveur-mcp.tex:125` cite `sec:synology` pour le proxy de DSM, qui passe en S16 : renvoi à corriger par la 77-22 (qui
  possède ce chapitre, epic ligne 77-22) ou à noter pour elle (L12).
- **F2 — Docker d'abord ; l'installation depuis les sources dite en une phrase.** S7 présente Docker Compose comme la
  manière la plus simple (le compose télécharge l'image publiée : aucune construction : `docker-compose.yml:44-45`). Elle
  dit ensuite en une phrase que l'installation sans Docker est possible depuis les sources, que cette procédure n'est pas
  décrite ici, et renvoie aux options hors Docker de S5. **Aucune promesse de procédure** : #1907 reste ouverte et vise
  une story à part (elle exige de bâtir et d'essayer l'installation sur une machine jetable). Cette phrase est vraie :
  `.env.example` décrit le mode `cargo run` natif (option d de S5) et exige `KESH_HOST` explicite, `KESH_PORT` ≥ 1024 hors
  root et `KESH_ADMIN_BACKUP_DIR` inscriptible.
- **F3 — Fixer la version de l'image (#1908).** S10 dit : préférez `gcorbaz/kesh:X.Y.Z` (sans le `v`) à `latest`.
  - Le **geste** : dans `docker-compose.yml`, remplacer la ligne `image: gcorbaz/kesh:latest` du service `kesh-api` par
    `image: gcorbaz/kesh:X.Y.Z` **avant le premier démarrage** (F8 bis) ; sur une installation déjà démarrée, `docker compose up -d` applique le changement. Le listing met `X.Y.Z`, jamais un numéro écrit en dur (une
    garde ou la 77-1c lirait un numéro périmé) ; la phrase renvoie au numéro de ce manuel (`\keshVersion`).
  - **Preuves** : le tag de l'image est le tag Git sans le `v` (`release.yml:47`, `VERSION="${GITHUB_REF_NAME#v}"`, tags
    construits aux lignes 73-75) ; `latest` désigne la dernière version non pré-version (`release.yml:75` ; une pré-version
    `X.Y.Z-rcN` ne déplace pas `latest`, `release.yml:42-45`) ; les deux compose fournis portent `gcorbaz/kesh:latest`
    (`docker-compose.yml:46`, `docker-compose.prod.yml:62`) ; **`docker-compose.yml:41-46`** avertit qu'un
    `docker compose up -d --build` depuis un clone **étiquette le build local `gcorbaz/kesh:latest`**, que les `up -d`
    suivants emploient sans tirer : règle à écrire en partie (c). Le service porte `build:` : avec une version fixée,
    un `--build` étiquette le build local `gcorbaz/kesh:X.Y.Z`.
  - **Épreuve** (étape 0, sur une installation jetable, non sur le NAS de production) : avec la ligne fixée, `docker
    compose pull` puis `up -d` tirent bien `gcorbaz/kesh:X.Y.Z` ; `/health` rend la même version. **Épreuve du tag
    inexistant** : Compose, à cause de `build:`, retombe sur une construction avec un message confus ; le message se
    **capture** et s'écrit comme refus (AC7). La fiche n'écrit rien que l'épreuve n'ait confirmé.
  - **#1908 n'est pas fermée par cette seule story (M1).** L'issue demande le geste aux chapitres « Installation **et Mise
    à jour** ». La 77-17 écrit le geste de **fixer** ; **le geste de changer le numéro fixé revient à la 77-21**, et la
    77-17 y renvoie par `\ref{sec:mise-a-jour}` sans rien redire. Or `sec:mise-a-jour` dit aujourd'hui seulement « `docker
    compose pull kesh-api` » (`mise-a-jour-de-kesh.tex:39-40`), qui ne change pas de version avec une image fixée, et sa
    « voie recommandée » (`:699`) fait re-télécharger le compose, ce qui remet `latest` et `"80:80"` et **défait S10 et le
    montage de F6**. **Note à reporter dans la fiche de la 77-21** : écrire le geste de changer le numéro fixé ; dire que
    le re-téléchargement du compose écrase les deux adaptations locales (la version de l'image, la publication du port) ;
    éprouver la piste d'un **`docker-compose.override.yml`** qui porte ces adaptations et survit au re-téléchargement.
    En partie (c) de S10, la 77-17 dit que ces lignes sont des **adaptations locales à reporter** après tout
    re-téléchargement du compose, et renvoie à la 77-21.
  - **Motif à écrire** (une phrase) : avec `latest`, un `docker compose pull` suivi d'un `up -d` change de version sans
    que vous l'ayez choisi, migration comprise (une version qui migre exige la sauvegarde d'avant la mise à jour : la base, un `.keshbackup` et le dossier
    des documents ; la 0.25.0 en est un exemple, une migration de structure seule, `mise-a-jour-de-kesh.tex` l. 91). S10 n'écrit aucun
    numéro de version : elle renvoie à `\ref{sec:sauvegarde-avant-maj}` et à `\ref{sec:mise-a-jour}`.
- **F4 — macOS (#1910).** Le chapitre ne dit plus « officiellement supporté ». S1 dit : Kesh est pris en charge sur
  **Linux** ; macOS ne sert qu'au développement (« évaluation » sort : l'image n'existe qu'en `linux/amd64`, donc émulée sur
  Apple Silicon, sans preuve) ; Windows avec WSL2 n'est pas testé. Preuve de la
  réserve : l'image est publiée pour `linux/amd64` seulement (`release.yml:69`, `ci.yml:423, 515`), et la CI ne tourne que
  sur Ubuntu (`ci.yml:31, 57, 94`, `runs-on: ubuntu-24.04`) : aucune preuve d'un essai sur macOS ni sur Windows. La liste de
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
  - **Compose 2.24** : `sauvegarde-et-restauration.tex:191` exige « Compose 2.24 ou plus » pour sa procédure et `:472` cite
    un essai en 2.40. S2 **renvoie à ce chapitre** (77-20) pour ce prérequis, sans écrire de numéro ; la recherche de F5 ne
    couvrait que `docs/*.md` et le README.
  - **Linux « SSD recommandé »** : conseil, non promesse ; retrait si rien ne le prouve.
  - **Port 5173** (serveur de développement SvelteKit) : relève du développeur, non de l'administrateur ; retrait du
    tableau (il reste « dev seul » pour qui lit `docker-compose.dev.yml`).
  - **Durée des migrations « 10 à 30 secondes »** (`installation.tex:93`) : aucune preuve ; retrait.
- **F6 — Le tableau des ports se corrige** (R09 à R11). Avec `docker-compose.yml`, Kesh écoute sur **toutes** les
  interfaces de l'hôte (`"80:80"`). **Un proxy sur la même machine dispute le port 80 de l'hôte** : l'exemple Nginx écoute
  aussi sur 80 (redirection vers HTTPS), Caddy aussi, et le nginx de DSM occupe 80 et 443 ; sous Linux, une écoute sur
  `0.0.0.0:80` est refusée quand `127.0.0.1:80` est déjà pris. **Le montage retenu** : quand un proxy est sur l'hôte,
  l'administrateur remplace `"80:80"` par **`"127.0.0.1:8080:80"`** et le proxy suit vers **`http://127.0.0.1:8080`** (jamais
  `localhost`, qui peut d'abord se résoudre en `::1`) ; `"80:80"` ne reste que sans proxy sur l'hôte. Cela vaut pour S4, S11,
  S13, S14 et S16 (qui remplace `127.0.0.1:80:80` et `localhost:80`). **S4 possède la valeur `127.0.0.1:8080`** et la dit
  en partie (c) ; S11, S13, S14 et S16 y renvoient ou la citent (M-B). **Nom du fichier sur DSM** (L-7) : le chapitre
  actuel télécharge `docker-compose.prod.yml` sous le nom `docker-compose.yml` (`installation.tex:~371`,
  `mise-a-jour-de-kesh.tex:699`) ; sur le NAS, la ligne à remplacer est donc `"127.0.0.1:80:80"`, dans un fichier nommé
  `docker-compose.yml`. S15 et S16 nomment le fichier tel qu'il est sur le NAS et cette ligne exacte ; S4 et S10 disent
  `"80:80"` pour le compose standard. Sans proxy sur l'hôte, on revient à `"80:80"`. Un
  port publié par Docker contourne le pare-feu de l'hôte (`docker-compose.yml:16-18`, citée au compose) : le dire une seule
  fois, en S4, et renvoyer à `sec:firewall`. **Épreuve à l'étape 0** : monter Kesh en `127.0.0.1:8080:80` avec un proxy
  (Nginx, puis Caddy) sur la même machine, qui écoute sur 80 et suit vers `http://127.0.0.1:8080` ; constater que tout
  démarre et que `/health` répond par le proxy. Pour DSM, la publication réelle du port se relève à Q5 ; **le chapitre
  actuel se contredit** (`prerequis-systeme.tex:98-100` dit que le conteneur ne démarre pas sur DSM sans passer au port
  8080 ; `installation.tex:446` envoie vers `localhost:80` ; R46 garde `127.0.0.1:80:80`) : la réécriture tranche.
- **F6 bis — Changer le port d'écoute (S5)** (M5). Seules les options qui relèvent de l'administrateur s'écrivent. (a)
  changer la **publication** du compose, à écrire sur `docker-compose.yml` (jamais sur le compose de développement, qui
  relève du développeur) ; (b) **changer `KESH_PORT` pour Docker se retire** : le contrôle de santé des compose reste `curl
  -f http://localhost/health` sur le port 80 (`docker-compose.yml:195`, idem en prod), le conteneur devient « unhealthy » ;
  sinon la fiche ajoute la correction du contrôle de santé, **à éprouver à l'étape 0** ; (c) et (d) tels qu'ils sont dans
  `.env.example`. **(c) n'est pas « hors Docker »** : c'est un conteneur sur un réseau macvlan, joignable directement sur
  son IP:80, donc `/setup` aussi (F8). `.env.example:72-75` propose toujours l'option (b) que S5 retire, et `:80` renvoie au
  manuel pour (c) : désaccord de `.env.example`, angle mort assumé comme celui de `/setup` (F8, décision de Guy du 2026-12-08).
- **F7 — `/health`** : l'exemple de S11 porte les cinq champs (`status`, `db`, `version`, `forgotPasswordEnabled`,
  `smtpConfigured`) et dit que Kesh rend **503** avec `"status":"degraded"` quand la base ne répond pas
  (`health.rs:50-60`). La vérification de S11 est une étape (`keshetapes`), l'exemple un listing.
- **F8 — Les trois pièges du premier accès s'écrivent dans la 77-17, une fois ; la 77-19 renvoie.**
  1. **Accès réseau à fermer avant `/setup`** (S11) : `POST /api/v1/setup/admin` est une route **publique**, sans
     authentification, ouverte tant qu'aucun utilisateur n'existe ; la première personne qui l'atteint devient
     administrateur (`routes/setup.rs:1-7`, route déclarée `lib.rs:1643`). Elle se ferme d'elle-même après le premier
     succès (410, `setup.rs:4-5`). Conséquence : entre `docker compose up -d` et la création de l'administrateur, aucune
     autre machine ne doit pouvoir créer l'administrateur à votre place. **Deux voies, dans cet ordre** (H1) :
     - **première voie** : poser `KESH_ADMIN_PASSWORD` (et, au besoin, `KESH_ADMIN_USERNAME`) dans `.env` ; Kesh crée
       l'administrateur **avant l'ouverture du port** (`main.rs:280` crée l'administrateur, `:565` ouvre le port) ; la
       fenêtre ne s'ouvre jamais (renvoi à la 77-19 pour le détail). **Seul le mot de passe est nécessaire : l'identifiant
       vaut `admin` si on ne le pose pas** (`docker-compose.yml:74`) ; sans mot de passe, il n'y a pas de création (cas 1
       de `bootstrap.rs`) et `/setup` reste ouvert (L-2). **Deux phrases en S11, règle R59 (M-A)** : (1) `/setup` est fermé
       quand la base a déjà un administrateur (réponse 410) ; (2) retirer `KESH_ADMIN_USERNAME` et `KESH_ADMIN_PASSWORD`
       de `.env` après la première connexion : si vous changez ensuite le mot de passe dans Kesh, le redémarrage suivant
       remet celui de `.env` et révoque les sessions. Preuve : les six cas de `bootstrap.rs:20-30` (cas 4 : même mot de
       passe, rien ne change ; cas 5 : mot de passe différent, réécrit et sessions révoquées) ; renvoi à la 77-19 pour le détail ;
     - **seconde voie** : lier le port à `127.0.0.1` (`"127.0.0.1:8080:80"`, valeur possédée par S4) et créer
       l'administrateur par un **tunnel SSH** (`ssh -L 8080:127.0.0.1:8080 …`, il vise la publication retenue, non le
       port 80) depuis le poste de l'administrateur ; le tunnel s'éprouve à l'étape 0. Sans proxy sur l'hôte, on revient
       ensuite à `"80:80"` (L-1).
     **« Pare-feu » et « réseau privé » ne s'écrivent pas** : le pare-feu de l'hôte ne ferme pas un port publié par Docker
     (R10), et un réseau privé laisse `/setup` ouvert à toutes les machines du réseau local ; lier le port à `127.0.0.1` seul
     rend `/setup` injoignable depuis un serveur sans écran. Kesh limite la route à 5 **échecs** en 15 minutes par adresse,
     remis à zéro au succès (`routes/setup.rs:79-87`, `rate_limit.rs`, quota partagé avec la connexion) : cela ne ferme pas
     l'accès.
     **Décision de Guy du 2026-12-08 : le compose publié ne change pas dans cette story** (« ce n'est pas urgent pour
     l'instant : je propose d'attendre »), aucune issue ne s'ouvre. Le chapitre décrit donc le comportement **actuel**, relu au
     code : `docker-compose.yml:72-75` laisse `KESH_ADMIN_PASSWORD` vide par défaut (`${KESH_ADMIN_PASSWORD:-}`) ; sans mot de
     passe, `bootstrap.rs` ne crée aucun administrateur (cas 1) et `/setup` reste ouvert dès que le port est publié
     (`docker-compose.yml:163`, toutes les interfaces), à toute machine qui atteint ce port. **Le geste que S11 dit à
     l'administrateur** : *définir l'administrateur dans `.env` avant le premier démarrage* (première voie), ou, à défaut,
     *créer le compte aussitôt, avant d'exposer Kesh au réseau* (seconde voie : port lié à `127.0.0.1`, tunnel SSH). La phrase de
     tête de S11 dit la règle et sa cause en termes d'usage (« tant qu'aucun administrateur n'existe, la première personne qui
     atteint l'écran de création en devient l'administrateur ») et le remède. **Pas de mode d'emploi pour qui voudrait en
     abuser** : S11 nomme l'écran `/setup` et jamais la route de l'API, son corps de requête ni une commande qui la joint ;
     les lignes de la fiche qui citent `POST /api/v1/setup/admin` sont des preuves de relecteur, non du texte du manuel.
     Les désaccords de `.env.example` (`:~100-110` qualifie `/setup` de « Recommandé pour installations interactives » ;
     `:72-75` propose l'option (b) de S5, retirée) ne se corrigent pas ici : **angle mort assumé**, sans issue (même décision).
     **`premier-demarrage.tex:23` et `:39` se corrigent ici** (validation P4, L5) : la ligne 23 conseille un « LAN privé via
     reverse proxy » et nomme la route de l'API, la ligne 39 dit `/setup` « préférable » à `.env`. Ces deux seuls passages
     changent, sans réécrire le chapitre, qui reste à la 77-19.
  2. **Cookie `Secure` en HTTP** (S12) : `KESH_COOKIE_SECURE` vaut `true` par défaut (`config.rs:1101-1106`,
     `docker-compose.yml:85`). Sur une adresse en `http://` sans HTTPS, le navigateur refuse le cookie et **la connexion
     échoue sans message utile** (`docker-compose.yml:81-84`) ; **`/setup` crée le compte même quand le cookie est refusé** :
     un second essai rend 410 (à éprouver) ; le cas `http://localhost` (tunnel de la seconde voie ci-dessus) s'éprouve à
     l'étape 0 (le comportement du navigateur n'est pas affirmé avant l'épreuve). Remède : servir en HTTPS ; à défaut, `KESH_COOKIE_SECURE=false`
     (`true`, `1`, `false`, `0` seuls ; toute autre valeur refuse le démarrage, `config.rs:1105`), avec son risque. Le détail
     (procédure, avertissement au journal, tableau de décision) reste à `premier-demarrage.tex`, section
     « Déploiement LAN HTTP seul » ; la 77-17 y renvoie par `\ref{sec:lan-http-only}`, étiquette posée par la 77-17 sur la
     ligne de titre de cette sous-section. **La 77-19 gardera ce label** et ne redira pas la
     règle du piège (note à reporter dans sa fiche).
  3. **Le proxy HTTPS** (S12) : en production, Kesh se sert derrière un proxy qui termine TLS (le manuel le déclare déjà ;
     F9 dit ce que Kesh en exige).
- **F8 bis — Ordre du premier démarrage (M1).** Un seul premier `docker compose up -d`, et il vient **après** : les
  secrets (S9), la version de l'image (S10) et la voie de fermeture de `/setup` (F8). Avec `docker-compose.yml`, le port 80 est
  publié sur toutes les interfaces dès ce démarrage (`:163`) ; la première voie veut `KESH_ADMIN_PASSWORD` posé avant lui, la
  seconde veut `"127.0.0.1:8080:80"` posé avant lui. Même règle pour le NAS (S15, S16) et pour tout proxy (S13, S14) :
  l'administrateur est créé **avant** d'ouvrir le proxy. Le démarrage s'écrit donc une fois, en S11 (et en S15 pour le NAS),
  jamais en S8. Preuve de l'ordre : `website/installer.html` pose secrets et version avant son unique `up -d`. Écrit en AC4.
- **F9 — Ce que Kesh exige du proxy, et ce qu'il n'exige pas** (S12, partie c ; chaque ligne prouvée, voir le relevé) :
  - **Exigé par la taille** : `KESH_ADMIN_IMPORT_MAX_MB` (défaut 2048, bornes 1 à 10240, `config.rs:261-264, 970`) ; le proxy
    admet au moins cette taille et un délai de plusieurs minutes sur `/api/v1/admin/` (import et export d'une sauvegarde) ;
    le bloc général de l'exemple Nginx (50M) est sous la borne de `KESH_BANK_IMPORT_MAX_MB`, qui monte jusqu'à 100
    (`config.rs:917`) : cas rare, une phrase suffit (L11) ;
  - **Exigé par la durée d'un envoi de rappels** : le proxy attend environ **105 secondes** la réponse d'un envoi de rappels
    par lot (`configuration.tex:152`) ; sinon il rend une erreur pendant que Kesh continue d'envoyer, ce qui peut doubler
    des rappels (M2) ; **l'import de documents attend jusqu'à 300 secondes** (`configuration.tex:279-281`) : une phrase de plus en S12 (L4) ;
  - **Limiteur de tentatives** : Kesh le compte par adresse du socket TCP ; derrière un proxy, tous les utilisateurs
    partagent l'adresse du proxy, et 5 échecs en 15 minutes bloquent **tout le monde** 30 minutes (`.env.example`
    `KESH_RATE_LIMIT_*` ; limite connue, déjà écrite à `premier-demarrage.tex:138`, à vérifier au code à l'étape 0 : les
    limiteurs lisent `ConnectInfo<SocketAddr>`). Écrite **ici**, une fois, en S12 ; `premier-demarrage.tex` la garde dans sa
    propre fiche (77-19) en renvoyant à S12 ; **le limiteur du mot de passe oublié compte chaque demande, même réussie**
    (`routes/auth.rs:992-993`, `check_and_record`, #173) : derrière un proxy, cinq demandes légitimes le bloquent pour
    toute l'installation (M2). **Décision de propriété** : la 77-17 possède cette règle, en S12, avec celle de la
    connexion ; la 77-19 renvoie à S12 (note à reporter dans sa fiche) ;
  - **Non exigé** : `X-Forwarded-Proto` ne sert pas à Kesh ; `X-Real-IP` n'est **jamais lu** (`mcp/reseau.rs:8`, seule sa
    présence est notée à `:202`) ; `X-Forwarded-For` ne l'est que dans le filtre de `/mcp`, et seulement venant d'un
    mandataire déclaré (R40). Les exemples Nginx et Caddy gardent ces lignes comme usage courant du proxy, **sans dire que Kesh les exige** ;
  - **En-têtes de sécurité** : Kesh pose une `Content-Security-Policy` avec `frame-ancestors 'none'` sur les pages HTML
    (`middleware/csp.rs:34-45`, `lib.rs:1717`) ; **on n'écrit pas « Kesh n'en pose aucun »**. Pour HSTS, `X-Frame-Options`
    et `X-Content-Type-Options`, les exemples les posent au proxy (R62) ; à reconfirmer à l'étape 0 (lire `lib.rs` autour des
    couches) avant d'écrire que Kesh ne les pose pas ;
  - **Limite de débit générale** : Kesh n'en exige aucune au proxy ; sa seule limite est celle des tentatives (ci-dessus). Les
    exemples Nginx et Caddy n'en posent pas (`grep -n "limit_req" installation.tex` : vide) ; la phrase le dit, sans promettre de
    protection contre le trafic (R62) ;
  - **Aucun test de Kesh ne couvre Nginx ni Caddy** (aucune occurrence dans `scripts/`, `.github/`, `crates/*/tests`) :
    chaque exemple est dit « exemple à adapter » ; le chapitre ne promet pas qu'il fonctionne avec toute version.
- **F10 — Traefik : l'exemple sort du manuel d'administration** (décision de Guy du 2026-12-08). Le chapitre ne garde que
  Nginx (S13) et Caddy (S14) ; S15 de l'ancien plan disparaît, S16 et S17 deviennent S15 et S16 ; les deux chapitres
  comptent **seize sections**. Motif : l'exemple ne fonctionnait pas tel quel (preuve 1 : l'exemple est un
  `docker-compose.override.yml`, Compose additionne les listes `ports`, donc le `"80:80"` de `kesh-api` reste publié et
  dispute le port 80 à Traefik, `installation.tex:201, 227, 237` ; preuve 2 : `networks: kesh-internal` seul, `:240-241`,
  coupe Kesh de `mariadb`, qui n'est que sur `kesh-network`, `docker-compose.yml:26-27` ; lecture et règle de fusion de Compose,
  non exécuté). **L'étiquette `sec:traefik` est supprimée** ; les extensions tierces (CrowdSec, Coraza, ModSecurity,
  `docker-socket-proxy`) sortent avec lui. R44 et R57 se retirent du relevé avec ce motif (✘). L'épreuve de Traefik à
  l'étape 0 ne se joue plus.
  - **Ce qui cite l'exemple Traefik** (relu au `.tex` le 2026-12-08) : **trois renvois** à `sec:traefik` (points 1 et 2, et
    `installation.tex:473` au point 3) et **deux phrases** sans renvoi (`installation.tex:437` et `:413`) :
    1. `le-serveur-mcp.tex:125` cite « Traefik (`\S\ref{sec:traefik}`), Nginx (`sec:reverse-proxy`), le proxy inversé de DSM
       (`sec:synology`) » : le renvoi à Traefik sort, la phrase pointe désormais vers **Nginx (S13)** et **DSM (S15, étiquette
       `sec:synology` ; le proxy de DSM lui-même est en S16, renvoi à corriger par la 77-22, L12)**. Le reste de la ligne nomme encore Traefik dans la prose (« derrière Traefik sur le réseau Docker »,
       « que Traefik ou le proxy inversé de DSM le posent n'est pas éprouvé ») : la 77-17 ne retire que le renvoi ; **la prose est
       notée pour la 77-22**, qui réécrit le chapitre ;
    2. `sauvegarde-et-restauration.tex:596` : « `<projet>_kesh-internal` pour la recette Traefik de ce manuel » ; il ne
       reste aucun réseau `kesh-internal` au manuel (`grep -rn "kesh-internal" docs/manual/fr` : seul l'ancien exemple Traefik, qui
       sort). La phrase pointe désormais vers le **compose livré** : `<projet>_kesh-network`, réseau déclaré non `external`
       (`docker-compose.yml:209-210`), sans renvoi d'étiquette ; la 77-20 reprend le chapitre ;
    3. `installation.tex:437, 473` (dans le chapitre réécrit) : la comparaison « Nginx/Caddy/Traefik » et la note « préférer
       Traefik en sidecar pour Internet » sortent ; S16 (proxy de DSM) dit que le Portail de DSM sert un usage simple, sans
       recommander un autre proxy (aucune preuve du contraire) et renvoie à S12 pour ce que Kesh exige d'un proxy ;
    4. `installation.tex:413` (« et `traefik` si vous l'avez ajouté ») sort avec la section.
  - **La règle utile à tout proxy reste écrite, en S12 (partie c)**, et non à Traefik : (i) **limite de débit** : Kesh limite
    lui-même les tentatives de connexion, de `/setup` et de mot de passe oublié ; derrière un proxy, ce limiteur compte
    l'adresse du proxy (R39) ; Kesh n'exige aucun limiteur de débit général au proxy (R62) ; (ii) **en-têtes** : Kesh pose
    sa `Content-Security-Policy` ; HSTS et les autres sont à la charge du proxy, non exigés (R62) ; (iii) **adresse réelle du
    client** : Kesh ne lit `X-Forwarded-For` que dans le filtre de `/mcp`, et jamais `X-Real-IP` (R40).
  - **Autres sites « traefik » du dépôt** (`grep -rli traefik`, hors `_bmad-output` et PDF, relevé le 2026-12-08 ; chacun
    traité ou déclaré) :
    - **traités par cette story** : `installation.tex` (S15 de l'ancien plan et sa comparaison, réécrits) ; `prerequis-systeme.tex:22`
      (S2 ne nomme que Nginx et Caddy) ; `a-propos-de-ce-manuel.tex:25` ; les deux lignes de renvoi 1 et 2 ci-dessus ;
    - **notés pour la 77-19** (T5) : `premier-demarrage.tex:415, 425, 427` (« Let's Encrypt automatique via Traefik / Caddy / Synology
      DSM » et « mkcert + Traefik file provider ») ;
    - **notés pour la 77-23** : `monitoring-et-logs.tex:70` (« par exemple un Traefik non déclaré ») ;
    - **notés pour la 77-22** : la prose de `le-serveur-mcp.tex:125` (ci-dessus) ;
    - **déclarés, hors de cette story** (code et interface, aucune écriture hors de la fiche, de ses prompts et de
      `sprint-status.yaml` en dehors des lignes de manuel ci-dessus) : `.env.example:144` (commentaire sur le cookie), `config.rs:326`
      et `routes/auth.rs:79` (commentaires de code), `McpSettingsSection.svelte:123`, son test `McpSettingsSection.test.ts:281`, et `messages.ftl` des quatre locales
      (`mcp-server-guarantee-proxy` cite « Traefik, Nginx, le proxy inversé du… » dans l'interface, et la garde G23 de
      `textes_coherents.rs:2586-2658` **exige** `Traefik` dans ce texte) : cela ne relève pas du manuel d'administration et change
      du code, de l'i18n et une garde ; **à signaler à Guy** ; aucune issue ne s'ouvre ici ;
    - **historique, inchangé** : `CHANGELOG.md:1886, 2017-2018`, `docs/kesh-specifications.txt:750, 2347, 3158` (spécification
      d'origine : « nginx/Traefik/Caddy »), les fiches et rétrospectives de `_bmad-output/` ; **noté pour la 77-33** :
      `77-33-readme.md:95` (« Synology, Caddy et Traefik sont des variantes du même chemin ») prévoit une phrase que cette
      décision rend fausse, à ramener à « Synology et Caddy » ;
    - **sans site** : `README.md`, `website/` (français et anglais), `docs/manual/{de,en,it}/` : aucune occurrence (ces
      dossiers ne portent ni chapitre d'installation ni manuel ; `docs/manual/en/` ne contient que la brochure et la fiche
      technique).
- **F11 — La note « chapitres réécrits » en tête du manuel d'administration.** `CLAUDE.md` (§ *Documentation à
  synchroniser*) veut « une note en tête de chaque manuel » qui liste les chapitres déjà réécrits. **Le manuel
  d'administration n'en porte pas encore** (`grep -rn "réécrit" docs/manual/fr/user-manual.tex docs/manual/fr/admin-manual.tex` : vide).
  **La note est tenue par la 77-16**, dans le chapitre « À propos de ce manuel » (`a-propos-de-ce-manuel.tex:38` porte déjà
  un `keshnote`), non dans `admin-manual.tex` : chaque story 77-16 à 77-25 la modifierait, d'où conflits ou oublis (L-8).
  **La 77-17 y ajoute sa ligne** (ou pose la note si la 77-16 n'est pas fusionnée, voir plus bas) : « Déjà réécrits : … *Prérequis système*, *Installation* ». Texte de la note :
  « Ce manuel est réécrit chapitre par chapitre en langage clair. Déjà réécrits : … Les autres chapitres gardent leur
  rédaction ancienne. » La note du manuel utilisateur existe depuis la 77-2
  (`bienvenue-dans-kesh.tex`, *Lire ce manuel*). **Si la 77-16 n'est pas fusionnée
  quand la 77-17 se développe** (`grep -n "réécrit" docs/manual/fr/chapitres/administration/a-propos-de-ce-manuel.tex` vide à
  `4110a6b2e`), la 77-17 **pose la note** dans le `keshnote` de `a-propos-de-ce-manuel.tex` (l. 38), sur le modèle de celle du
  manuel utilisateur, avec ses deux chapitres ; la 77-16 la complète à la fusion (second arrivé, il garde les deux côtés).
- **F12 — L'annexe « Ce qui a changé »** ne couvre que les **quinze dernières versions** ; d'après le CHANGELOG, la plus
  ancienne de la fenêtre est la 0.17.7 (v0.25.1 à v0.17.7, `git tag --sort=-v:refname | head -15`). Les changements d'installation que le corps mentionnait (le refus de démarrer avec
  un placeholder de gabarit, les deux mots de passe MariaDB obligatoires, le port 3306 non publié, la sauvegarde
  `.keshbackup` qui emporte les pièces) datent de la 0.13.0 et de la 0.15.0 : **ils sont hors fenêtre et ne reçoivent aucune
  entrée**. Les règles anciennes s'écrivent par **ce que l'utilisateur voit** (guide, point 13), sans numéro de version. À
  l'étape 0, l'agent cherche au CHANGELOG une mention de version ≥ 0.17.7 qui touche l'installation ; **seule une telle
  mention reçoit une entrée**, vérifiée au `CHANGELOG.md` (fichier et ligne au Dev Agent Record) ; la version se lit au
  CHANGELOG, pas à la mémoire. **La fenêtre se décale à la prochaine release** (la plus ancienne devient la 0.17.8) : la
  recherche de l'étape 0 se fait au **numéro de la release d'intégration**, non à celui de la rédaction (L-8).
- **F17 — Le site (`website/installer.html` et `website/en/install.html`).** Le site garde ce que F5 retire : « Docker 24 ou
  plus récent, Compose 2.20 » et « 1 Go au minimum, 4 Go recommandés » (l. 52-53 des deux pages), « comptez 10 à 30 secondes »
  (l. 82), et renvoie à la section « Alternative : déploiement sur Synology DSM » (`installer.html:104`), que S15 renomme.
  **Déjà corrigé, avec sa jumelle anglaise, à la remédiation de la validation P3** : les trois chiffres sortent (« Docker avec
  le plugin Compose »), le renvoi dit « la section sur l'installation sur un NAS Synology ». Le développement ne le refait pas ;
  il contrôle seulement que ce renvoi dit le titre définitif de S15 (`grep -n "Synology" website/installer.html`).
  **Reste à aligner au développement, dans les deux pages** (validation P4, L1) : la ligne 85 ne connaît que `/setup` et
  ignore la première voie de F8 (`KESH_ADMIN_PASSWORD` dans `.env` avant le premier démarrage) ; la ligne 100 fait pointer le
  proxy sur `localhost:8080`, contre F6 (`http://127.0.0.1:8080`).
- **F16 — S9 garde le geste, `sec:env-vars` garde les règles (M6).** `configuration.tex` porte déjà : seules les variables
  listées sous `environment:` atteignent Kesh (`:9`) ; une valeur avec `$` se met entre apostrophes (`:13`) ; JWT d'au moins
  32 octets (`:30`) ; mot de passe en hexadécimal (`:43`). Selon le guide (point 15), une règle s'écrit une fois : S9 dit le
  **geste** (générer, coller, vérifier) et **renvoie à `\ref{sec:env-vars}`** (77-18) pour ces règles. R23, R29, R30 et R33
  passent donc au renvoi (leur ligne du relevé dit « renvoi à la 77-18 » et garde sa preuve).
- **F13 — Les noms de tiers.** Le guide (point 14) interdit tout nom de logiciel ou d'entreprise tiers. Un manuel
  d'administration ne peut pas se passer de **Docker**, **Docker Compose** et **MariaDB** (le compose les nomme), ni du
  proxy qu'il décrit. **La fiche propose** de garder : Docker, Docker Compose, MariaDB, Nginx, Caddy, Synology DSM,
  Container Manager, Let's Encrypt ; de retirer : Traefik (décision de Guy du 2026-12-08), CrowdSec, Coraza, ModSecurity, `docker-socket-proxy`, les noms de
  modèles de NAS, les services PayPal et Stripe **dans les phrases de description** (ils restent dans les noms de
  variables et d'hôtes, qui sont des valeurs techniques) et le nom de l'office fédéral des cours de change (« les cours
  officiels de la Confédération »). La garde G26 compare des empreintes qui ne nomment personne : elle dira quels noms
  passent ; **question Q1**.
- **F14 — Aucune capture** : ce chapitre décrit des commandes et des fichiers ; la partie (b) est une suite de commandes,
  chacune dans un listing, avec ce qu'elle affiche (guide point 5). Les écrans de Container Manager et du Portail DSM se
  décrivent par leurs libellés ; aucun n'est capturé (l'outil de la 77-1b ne porte que le manuel utilisateur).
- **F15 bis — La base du NAS (M3).** `docker-compose.prod.yml` n'a pas de MariaDB (R11) : S15 le dit et pose une règle
  possédée. **Créer d'abord la base et le compte** (renvoi à `\ref{sec:init-db-manuelle}`, `configuration.tex:383`), puis
  poser `DATABASE_URL`. Deux cas, tous deux de `.env.example:43-48` : (1) MariaDB en conteneur sur le réseau Docker externe
  `frontend` : le nom de ce conteneur, port 3306 ; (2) paquet MariaDB de DSM (Centre de paquets), sur aucun réseau Docker :
  l'IP LAN du NAS et le port du paquet, 3307 par défaut selon la documentation Synology, jamais `localhost` ni `127.0.0.1`
  (ils désigneraient le conteneur). Le passage d'`installation.tex:393` ne garde que `SAUVEGARDE_RESEAU` (R55, renvoi 77-20).
- **F15 — Les gestes de DSM ne se promettent pas.** Le chapitre garde ce qui se vérifie : le dossier, `docker-compose.prod.yml`,
  le réseau `frontend` à créer (`docker-compose.prod.yml:11-14, 224-226`, `external: true`), la base hors compose
  (`docker-compose.prod.yml` ne porte que `kesh-api`), la publication du port (`:186`, voir F6). **Les libellés de menus de
  DSM** (« Portail de connexion → Avancé → Proxy inversé », etc.) **ne se relisent pas par un agent** (interface
  graphique) : le chapitre s'en remet à la question Q5 et à la formule « selon votre version de DSM ». Les prérequis de DSM (« DSM ≥ 7.2 », modèles x86-64, ≥ 2 Gio de RAM, ≥ 10 Gio libres)
  n'ont aucune preuve dans le dépôt : seul « x86-64 » est établi (R01). **Question Q5.**

## Critères d'acceptation

- **AC1 — Docker d'abord.** S7 présente Docker Compose comme la manière la plus simple d'installer Kesh ; l'installation
  depuis les sources est dite en une phrase, sans procédure ni promesse (F2).
- **AC2 — Version de l'image fixée (#1908, moitié).** S10 dit de préférer `gcorbaz/kesh:X.Y.Z` à `latest`, avec le geste de
  **fixer**, le motif, la règle du `--build`, le refus du tag inexistant et les « adaptations locales à reporter » (F3) ;
  l'épreuve sur installation jetable est au Dev Agent Record. Le geste de **changer** le numéro fixé revient à la 77-21 :
  S10 y renvoie, et **#1908 reste ouverte** jusque-là.
- **AC3 — macOS (#1910).** Aucune phrase du chapitre ne dit « officiellement supporté » ; S1 dit Linux pris en charge,
  macOS réservé au développement, Windows non testé (F4) ; le chapitre est cohérent de bout en bout (`grep -n
  "support" prerequis-systeme.tex installation.tex` au Dev Agent Record).
- **AC4 — Les trois pièges.** S11 (accès à fermer avant `/setup`), S12 (cookie `Secure` en HTTP, proxy HTTPS, limiteur
  partagé) disent chacun la règle, sa cause et son remède, une seule fois **dans les deux chapitres de la story** (F8) ;
  `\ref{sec:lan-http-only}` résout. **Un seul premier `docker compose up -d`, écrit en S11 (et S15 pour le NAS), après les
  secrets (S9), la version (S10) et la voie de fermeture de `/setup` ; aucun démarrage en S8 ; sur le NAS et derrière un
  proxy (S13, S14, S16), l'administrateur est créé avant l'ouverture du proxy** (F8 bis). Contrôle borné aux
  lignes de commande : `grep -nE '^(sudo )?docker compose up -d' installation.tex` ne rend que S11 et S15 ; les mentions en
  prose (appliquer un changement sur une installation déjà démarrée) sont admises. Les redites des autres chapitres (`premier-demarrage.tex:413-444`,
  `configuration.tex:81`, `sauvegarde-et-restauration.tex:270`) sont **notées pour leurs stories** (T5), non corrigées ici.
- **AC5 — Aucune promesse sans preuve.** Chaque règle du chapitre figure au relevé `77-17-inventaire-regles.md` (créé par
  la story, une ligne par marqueur `% R###`, avec fichier et ligne de sa preuve) ; le total des marqueurs du chapitre
  (`structure`) égale le total du relevé **hors lignes ✘ et hors lignes de renvoi** (qui n'ont pas de marqueur ; la
  colonne « type » du relevé les distingue : possédée, renvoi, ✘). Les chiffres de F5 sont prouvés ou absents.
- **AC6 — Les trois parties, le langage clair.** Sur chaque fichier : `mesure` ne rend aucune phrase au-dessus de 25 mots
  (20 dans une étape) ni aucun paragraphe de plus de cinq phrases ; `glossaire` aucun terme à éviter ; `structure` aucune
  partie manquante, aucun `\subsubsection` ni `\paragraph` restant. Les mesures avant et après (tableau du Contexte)
  sont au Dev Agent Record, avec la commande.
- **AC7 — Toute règle visible s'écrit.** Chaque refus **que la 77-17 possède** (démarrage refusé : valeur
  `KESH_COOKIE_SECURE` ; `413` du proxy ; Compose qui refuse sans mot de passe MariaDB), chaque borne qu'elle possède
  (`KESH_PORT`, plafond d'import) et chaque effet visible (cookie, 503 de `/health`) est en partie (c) d'une section, en
  liste ou en tableau `keshrefus` (guide point 15). **Les refus et bornes de R23, R29, R30 et R33** (JWT de 32 octets,
  hexadécimal, `$`, variables transmises) passent au renvoi à `sec:env-vars` (F16) : ils ne figurent pas ici. **Le refus du
  mot de passe administrateur trop faible (R24) reste possédé, en S11**, puisque la première voie le fait poser.
- **AC8 — Les étiquettes se conservent.** Les cinq étiquettes de la table du Périmètre résolvent (`make -C docs/manual
  admin` sans `undefined reference`), plus `sec:lan-http-only` ; aucune autre étiquette du manuel ne casse (compilation
  des deux manuels).
- **AC9 — Pas de version ni d'issue dans le corps.** `grep -nE '[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}'` sur les deux fichiers
  ne rend que les URL `raw.githubusercontent.com/.../v<\keshVersion>/...`, les exemples d'adresse (listings) et les
  **adresses IP** du corps du texte (`127.0.0.1`, par exemple : l'expression les attrape, on les admet) ; les mentions
  retirées s'écrivent par ce que l'utilisateur voit ; seule une mention ≥ 0.17.7 (au numéro de la release d'intégration)
  trouvée à l'étape 0 reçoit une entrée d'annexe (F12).
- **AC10 — Les gardes.** `textes_coherents` vert : **G29** (liste fermée : aucun chapitre ni `\input` ajouté ou retiré ;
  `docs/manual/chapitres.txt` inchangé), **G19** (toute URL `raw.githubusercontent.com` pointe sur le tag `v<\keshVersion>`,
  jamais `main`), G2 (« Réglages »), G25 (« projet »), G26 (noms de tiers), G4/G5/G20, et les gardes **G14, G15 et G16** de
  `configuration_transmise`, qui lisent le manuel d'administration et bornent la « section Synology » (F1). **Sonde
  positive discriminante** (L-3) : `docker compose logs mariadb` (service du compose standard) placée en S16 doit rester
  verte, et la même ligne placée en S15 doit rougir ; elle prouve où finit `sec:synology`. Le repli « une étiquette
  Synology de plus » est inapplicable (`LABELS_SYNOLOGY` est une constante de `tests/common/manuel.rs`, et la story ne
  touche aucun code). **La sonde se retire avant le commit.** Toute mention « Hyper Backup » hors de la liste fermée (`installation.tex:496`) rougit G16(e).
  La garde de la 77-1c n'existe pas encore (D16) : le
  chapitre ne s'inscrit pas à la liste CI.
- **AC11 — Compilation.** `make -C docs/manual admin` et `user` compilent sans erreur ni `Overfull \hbox` nouveau
  (`\sloppy` conservé là où il l'est, `\keshdebuttroisparties`/`\keshfintroisparties` posés), sur une copie de travail ;
  PDF non commités (les PDF se régénèrent à la release).
- **AC12 — La note et l'annexe.** La note « chapitres réécrits » (tenue par la 77-16, F11) liste les deux chapitres :
  la 77-17 y ajoute sa ligne, ou pose la note si la 77-16 n'est pas fusionnée (F11). **Aucune
  entrée d'annexe n'est attendue**, sauf une mention de version ≥ 0.17.7 trouvée à l'étape 0 (F12) ; les règles anciennes
  s'écrivent par ce que l'utilisateur voit.
- **AC13 — Le manuel, PDF compris.** Le manuel d'administration lu **aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`)
  ne contredit plus le code sur les trois affirmations fausses du Contexte (dont « Port 80 : localhost uniquement » de
  `administration/annexes.tex:36`, corrigée ici), et, **dans les deux chapitres de la story**, ne répète aucune règle des
  sections de F8 hors de S11 et S12 : « COOKIE\_SECURE » et « 2048 » ne se trouvent qu'en S12, **listings
  exclus** (le listing Nginx de S13 porte `2048M`). **« setup/admin » : zéro occurrence dans les deux chapitres, listings
  compris** (`grep -c "setup/admin"` sur les deux fichiers). **La valeur `127.0.0.1:8080` est possédée par S4** ; S11, S13, S14 et
  S16 y renvoient ou la citent, en prose comme en listing (M-B). Les redites des autres chapitres sont notées, non corrigées (T5).
- **AC14 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ne se lancent (décision du Project Lead) ; seuls
  les gardes de texte et `make fr` (ici `make -C docs/manual admin user`) tournent.

## Tâches

- [x] **Étape 0** : relire la fiche contre le code à la base de la branche ; relever la preuve de chaque chiffre de F5 ;
  contrôler les deux affirmations de F9 notées « à reconfirmer » (en-têtes de sécurité, limiteur par adresse du socket) ;
  rechercher les issues ouvertes du chapitre (lecture seule) ; **épreuves** sur une installation jetable : F3 (version fixée, tag inexistant), F6 (montage `127.0.0.1:8080:80` derrière Nginx puis Caddy), le tunnel SSH et `/setup` sous `http://localhost` (F8), `KESH_PORT` et contrôle de santé (F6 bis) ; **repli : une épreuve non jouée ou ratée, la phrase qu'elle fonde ne s'écrit pas** ; mesurer
  avant ; créer `77-17-inventaire-regles.md` (tableau du relevé ci-dessous, complété).
- [x] T1 — Réécrire `prerequis-systeme.tex` (S1 à S6), une section à la fois ; `\keshdebuttroisparties` en tête,
  `\keshfintroisparties` en queue ; mesurer ; commit.
- [x] T2 — Réécrire `installation.tex`, S7 à S12 (Docker, secrets, version, pièges) ; commit.
- [x] T3 — S13 à S16 (exemples de proxy Nginx et Caddy, Synology) ; commit.
- [x] T4 — Poser `\label{sec:lan-http-only}` dans `premier-demarrage.tex` et corriger ses lignes 23 et 39 (F8, L5) ; aligner les deux pages du site, lignes 85 et 100 (F17, L1) ; corriger la ligne « Port 80 : localhost
  uniquement » de `administration/annexes.tex:36` ; la ligne des deux chapitres dans la note de la 77-16, ou la note elle-même si la 77-16 n'est pas fusionnée (F11) ; les trois lignes qui citent Traefik : `a-propos-de-ce-manuel.tex:25`, `le-serveur-mcp.tex:125` (le renvoi seul), `sauvegarde-et-restauration.tex:596` (F10) ; l'annexe (F12, seulement si l'étape 0 a trouvé
  une mention de version ≥ 0.17.7) ; le renvoi du site au titre de S15 (F17) ; commit.
- [x] T5 — **Manuel** : relever dans les autres chapitres (`grep -rn` sur la valeur) toute règle redite que S4, S11, S12
  possèdent désormais (`premier-demarrage.tex:138`, `securite.tex`), et les noter pour la 77-19 et la 77-22
  (**aucune modification de leur texte** hors la ligne `\label` et les lignes 23 et 39 de `premier-demarrage.tex`, la ligne d'`annexes.tex` et les trois lignes de Traefik de T4) ; noter aussi, pour la 77-19, `premier-demarrage.tex:415, 425, 427` (Traefik), pour la 77-22 la prose de `le-serveur-mcp.tex:125`, pour la 77-23 `monitoring-et-logs.tex:70`, pour la 77-33 `77-33-readme.md:95` (F10) ; y ajouter les renvois
  d'étiquettes à corriger (L12) et les notes pour les fiches des 77-18, 77-19, 77-20 et 77-21 (M1, M2, F16) ; commit.
- [x] T6 — Gardes ciblées, compilation, mesure après ; recette de relecture du PDF aplati (AC13). Poussée de la branche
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
| R01 | L'image n'est publiée que pour `linux/amd64` (S1, S15) | ✔ `.github/workflows/release.yml:69` |
| R02 | macOS : développement seulement ; Windows (WSL2) non testé (S1) | ✔ `ci.yml:31, 57, 94` (Ubuntu seule) ; décision du Project Lead (#1910) |
| R03 | Docker avec le plugin Compose, commande `docker compose` (S2) | ✔ compose ; numéros de version ✘ (F5) |
| R04 | Le compose fournit MariaDB 10.11 (S2, S8) | ✔ `docker-compose.yml:4` (`mariadb:10.11`), `.env.example` (« MariaDB 10.11+ ») |
| R05 | Un proxy HTTPS est nécessaire en production (S2, S12) | ✔ `.env.example` (cookie `Secure`), `config.rs:1101-1106` |
| R06 | Le conteneur du compose Synology est limité à 1 Go (S3) | ✔ `docker-compose.prod.yml:221` |
| R07 | Chiffres de ressources (S3) | ✘ F5 |
| R08 | `docker-compose.yml` publie le port 80 sur toutes les interfaces (S4, S11) | ✔ `docker-compose.yml:163` ; prod `:186` et dev `:15` en `127.0.0.1` |
| R09 | Le port 3306 n'est pas publié (S4) | ✔ `docker-compose.yml:16-23` ; dépannage en loopback seulement |
| R10 | Un port publié par Docker contourne le pare-feu de l'hôte (S4) | ✔ commentaire `docker-compose.yml:16-18` |
| R11 | Avec `docker-compose.prod.yml`, la base n'est pas dans le compose (S4, S15) | ✔ `docker-compose.prod.yml` (service `kesh-api` seul) |
| R12 | `KESH_PORT` : défaut 80 ; 0 ou valeur invalide : 80, avec avertissement (S5) | ✔ `config.rs:648-657` |
| R13 | `KESH_HOST` : défaut `127.0.0.1` hors Docker ; `0.0.0.0` dans les compose (S5, S7) | ✔ `config.rs:669` ; `docker-compose.yml:70` |
| R14 | Sous Linux, un utilisateur non root ne lie pas un port < 1024 (S5) | ✔ `.env.example` (option d) |
| R15 | Hors Docker, `KESH_ADMIN_BACKUP_DIR` doit être inscriptible, sinon import et export sont refusés (S5) | ✔ `.env.example` ; refus : E0 (`routes/admin.rs`) |
| R16 | Cours de change : hôte, HTTPS, pas de redirection ; sans exercice multi-devises ouvert, aucun appel automatique ; calendrier des appels (S6) | E0 : code du récupérateur de cours (`kesh-api`, `kesh-core`) ; le calendrier de `prerequis-systeme.tex:67-69` se relit ligne à ligne |
| R17 | PayPal et Stripe : appel seulement au téléchargement lancé par un utilisateur (S6) | E0 : `routes/paypal_imports.rs`, `stripe_imports.rs` ; hôtes ✔ `.env.example` |
| R18 | Le mandataire sortant se règle par `HTTPS_PROXY` ; il faut l'ajouter sous `environment:` du compose (S6) | ✔ `docker-compose.yml:59-63` (seules les variables listées passent) ; `HTTPS_PROXY` absent des compose ; lu par la bibliothèque HTTP : E0 |
| R19 | Le compose se télécharge au tag de la version du manuel, jamais à `main` (S8) | ✔ garde G19 |
| R20 | `docker compose up -d` tire l'image publiée ; aucune construction (S7, S11) | ✔ `docker-compose.yml:39-46` |
| R21 | `up -d --build` depuis un clone étiquette le build `gcorbaz/kesh:latest` (avec une version fixée : `gcorbaz/kesh:X.Y.Z`) ; un tag inexistant retombe sur une construction (S10) | ✔ `docker-compose.yml:41-46` ; tag inexistant : E0 (épreuve de F3) |
| R22 | Le tag d'image est le numéro de version sans `v` ; `latest` ne bouge pas pour une pré-version (S10) | ✔ `release.yml:47, 42-45, 73-75` |
| R23 | `KESH_JWT_SECRET` : obligatoire, 32 octets au moins ; refus s'il contient `change-me`, `GENERATE_ME` ou est de la forme `<…>` (S9 : renvoi à `sec:env-vars`, 77-18) | ✔ `config.rs:727-733` |
| R24 | `KESH_ADMIN_PASSWORD`, s'il est posé : 12 caractères au moins, ni `changeme`, ni placeholder ; sinon `/setup` crée l'administrateur (S9, S11) | ✔ `config.rs:695-710` (`InsecureAdminPassword`, puis `WeakAdminPassword`, `config.rs:47-48, 200-201`) |
| R25 | Avec `docker-compose.yml`, `MARIADB_ROOT_PASSWORD` et `MARIADB_PASSWORD` sont obligatoires : Compose refuse de démarrer en nommant la variable (S9) | ✔ `docker-compose.yml:12, 15` (`${…:?…}`) |
| R26 | MariaDB ne lit ces mots de passe qu'à la création de la base ; les changer ensuite dans `.env` ne les change pas (erreur 1045) (S9) | ✔ commentaire `docker-compose.yml:6-10` ; 1045 : E0 (`sec:mariadb-mdp`) |
| R27 | Kesh avertit au démarrage d'un mot de passe applicatif recopié du gabarit ; rien ne signale le mot de passe root resté au gabarit (S9) | E0 : `config.rs` (avertissement), `.env.example:443-446` |
| R28 | `DATABASE_URL` est composée par `docker-compose.yml` ; la ligne du `.env` n'y sert pas, elle sert à `docker-compose.prod.yml` (S9, S15) | ✔ `docker-compose.yml:66` ; `docker-compose.prod.yml` (`${DATABASE_URL}`) |
| R29 | Mot de passe en hexadécimal : un `/` de base64 casse l'URL (S9 : renvoi à `sec:env-vars`) | ✔ `.env.example` |
| R30 | Une valeur contenant `$` se met entre apostrophes simples (S9 : renvoi à `sec:env-vars`) | ✔ `.env.example` |
| R31 | `.env` n'entre pas dans Git et se protège (`chmod 600`) (S9) | ✔ `.gitignore:17` ; `.env.example` |
| R32 | `docker compose up -d` relit `.env` ; `restart` non (S10, S11) | ✔ commentaire `docker-compose.yml:59-63` |
| R33 | Seules les variables listées sous `environment:` du compose atteignent Kesh (S9 : renvoi à `sec:env-vars`) | ✔ commentaire du compose ; test `configuration_transmise` |
| R34 | `/health` : cinq champs ; 503 `degraded` si la base ne répond pas (S11) | ✔ `routes/health.rs:42-60` |
| R35 | L'écran `/setup` (route publique `POST /api/v1/setup/admin`, qui ne s'écrit pas au manuel) est ouvert tant qu'aucun utilisateur n'existe ; la première personne qui l'atteint devient administrateur ; il se ferme (410) au premier succès ; **le compose publié ne rend pas le mot de passe obligatoire** (`docker-compose.yml:72-75`, décision de Guy du 2026-12-08) : sans mot de passe dans `.env`, `/setup` est ouvert dès le démarrage, et S11 dit le geste qui protège ; deux voies pour fermer la fenêtre : `KESH_ADMIN_PASSWORD` seul suffit, l'identifiant vaut `admin` par défaut (administrateur créé avant l'ouverture du port), ou port lié à `127.0.0.1:8080` et tunnel SSH vers `127.0.0.1:8080` (S11) | ✔ `routes/setup.rs:1-7, 80` ; `lib.rs:1643` ; `main.rs:280, 565` ; tunnel : E0 |
| R36 | `/setup` : 5 **échecs** en 15 minutes par adresse, remis à zéro au succès, quota partagé avec la connexion (S11) | ✔ `routes/setup.rs:79-87`, `rate_limit.rs` |
| R37 | `KESH_COOKIE_SECURE` : `true` par défaut ; seules `true`, `1`, `false`, `0` sont admises ; autre valeur : démarrage refusé (S12) | ✔ `config.rs:1101-1106` |
| R38 | Sur une adresse `http://`, le navigateur refuse le cookie `Secure` : la connexion échoue (S12) | ✔ commentaire `docker-compose.yml:81-84` ; essai (`http://localhost` compris ; `/setup` crée le compte, un second essai rend 410) : E0 |
| R39 | Derrière un proxy, tous les utilisateurs partagent l'adresse du proxy pour le limiteur ; 5 échecs de connexion en 15 minutes bloquent tout le monde 30 minutes ; le limiteur du mot de passe oublié compte **chaque** demande, même réussie : cinq demandes légitimes le bloquent pour toute l'installation (S12) | E0 : `ConnectInfo<SocketAddr>` dans `routes/auth.rs` ; ✔ `routes/auth.rs:992-993` (`check_and_record`) ; `.env.example` `KESH_RATE_LIMIT_*` ; #173 |
| R40 | `X-Real-IP` n'est jamais lu ; `X-Forwarded-For` ne l'est que dans le filtre d'adresse de `/mcp`, venant d'un mandataire déclaré (S12) | ✔ `mcp/reseau.rs:8, 76, 196, 202` ; aucune autre occurrence dans `crates/kesh-api/src` |
| R41 | `KESH_ADMIN_IMPORT_MAX_MB` : défaut 2048, bornes 1 à 10240 ; le proxy admet au moins cette taille sur `/api/v1/admin/` (S12, S13, S14) | ✔ `config.rs:261-264, 970` |
| R42 | Les exemples Nginx et Caddy ne sont pas testés par Kesh (S13, S14) | ✔ aucune occurrence hors `docs/` |
| R43 | Un `location` Nginx n'hérite pas des directives `proxy_*` d'un autre (S13) | E0 : documentation du produit tiers (non prouvable au dépôt : écrire comme conseil, ou retirer) |
| R44 | Traefik : limiteur de débit, en-têtes ; ne pas publier le port 80 de `kesh-api` derrière lui | **✘ retirée** : exemple Traefik retiré du manuel (décision de Guy du 2026-12-08, F10) |
| R45 | Avec `docker-compose.prod.yml`, le réseau Docker externe `frontend` se crée avant le premier démarrage (S15) | ✔ `docker-compose.prod.yml:11-14, 224-226` |
| R46 | `docker-compose.prod.yml` lie le port 80 à `127.0.0.1` ; un proxy sur l'hôte dispute le port 80, d'où `127.0.0.1:8080:80` et un suivi vers `http://127.0.0.1:8080` (S4, S13, S14, S15, S16) | ✔ `docker-compose.prod.yml:186` ; conflit de port et montage : E0 (épreuve de F6) ; publication réelle sur DSM : Q5 |
| R47 | Prérequis de DSM (version, modèles, RAM, disque) (S15) | R01 pour « x86-64 » ✔ ; le reste ✘ ou E0 (Q5) |
| R48 | Container Manager redémarre les conteneurs au démarrage de DSM (S15) | ✔ `restart: unless-stopped` du compose ; comportement de DSM : E0 / ✘ |

**Règles du chapitre actuel ajoutées au relevé (M4)** : chacune se trie à l'étape 0 : **garder**, **renvoyer** à un autre
chapitre, ou **retirer avec motif**.

| R | Règle (source dans le chapitre actuel) | Tri proposé | Preuve |
|---|---|---|---|
| R49 | Une ligne de `.env` décommentée sans valeur fait refuser Compose ; Compose ne nomme qu'une variable manquante à la fois (`installation.tex:44`) | garder (S9, refus) | E0 : compose, essai |
| R50 | Une base créée avec le mot de passe du gabarit ou avec `kesh_dev_root`/`kesh_dev` garde ce mot de passe (`installation.tex:46`) | garder, écrit « par ce que l'on voit » (point 13 du guide) | E0 : commentaire `docker-compose.yml:6-10` |
| R51 | `KESH_PUBLIC_BASE_URL` n'est requise que pour le mot de passe oublié (`installation.tex:70-74`) | renvoyer à la 77-18 ou à la 77-19 | E0 : `config.rs` |
| R52 | Kesh applique ses migrations seul au démarrage (`installation.tex:93`) | garder (S11) | E0 : `main.rs` |
| R53 | Cours de change : le démarrage et la connexion n'attendent jamais la source ; un accès bloqué se signale à l'écran *Cours de change* et les cours se saisissent à la main ; `NO_PROXY` exclut des hôtes (`prerequis-systeme.tex:71`) | garder (S6) | E0 : code du récupérateur de cours |
| R54 | Web Station de DSM occupe le port 80 (`prerequis-systeme.tex:98-100`) | trancher avec F6 et Q5 | E0 / Q5 |
| R55 | `SAUVEGARDE_RESEAU` des conteneurs de sauvegarde (`installation.tex:393`) ; la base et l'IP LAN du NAS sont à R60 | renvoyer à la 77-20 | E0 : compose de sauvegarde |
| R56 | Sur DSM, une modification du `.env` s'applique par SSH ; l'interface de Container Manager ne met pas Kesh à jour (`installation.tex:418, 495`) | garder (S15) ou ✘ (« selon votre version de DSM ») | Q5 |
| R57 | Traefik : `acme.json` contient la clé privée TLS et doit être sauvegardé ; socket Docker en lecture seule ; tableau de bord désactivé (`installation.tex:325-328`) | **retirer** : exemple Traefik retiré du manuel (décision de Guy du 2026-12-08, F10) | ✘ |
| R58 | `curl -k` pour un certificat auto-signé (`installation.tex:482`) | garder (S15, vérification) | E0 |

**Règles ajoutées par les validations P2 (M-A) et P3 (R60, R61), puis R62 (2026-12-08) :**

| R | Règle (section) | Preuve |
|---|---|---|
| R59 | Quand la base a déjà un administrateur, `/setup` est fermé (410) et les variables `KESH_ADMIN_*` ne créent rien ; retirer `KESH_ADMIN_USERNAME` et `KESH_ADMIN_PASSWORD` de `.env` après la première connexion : si vous changez ensuite le mot de passe dans Kesh, le redémarrage suivant remet celui de `.env` et révoque les sessions (S11, deux phrases ; détail à la 77-19) | ✔ `bootstrap.rs:20-30`, cas 4 (même mot de passe : rien), cas 5 (mot de passe différent : réécrit, sessions révoquées), cas 6 (aucun utilisateur ne correspond : rien) ; `routes/setup.rs` (410) ; `.env.example:100-110` |
| R60 | Avec `docker-compose.prod.yml`, créer d'abord la base et le compte (`sec:init-db-manuelle`) ; `DATABASE_URL` : nom du conteneur MariaDB sur le réseau `frontend` (port 3306), ou, avec le paquet MariaDB de DSM, l'IP LAN du NAS et le port du paquet (3307 par défaut), jamais `localhost` (S15) | ✔ `.env.example:43-48` ; `docker-compose.prod.yml` (`${DATABASE_URL}`) ; port 3307 : documentation Synology citée par `.env.example` |
| R61 | Premier démarrage : un seul `docker compose up -d`, après les secrets, la version et la voie de fermeture de `/setup` ; sur le NAS, administrateur créé avant d'ouvrir le proxy de DSM (S11, S15, S16) | ✔ `docker-compose.yml:163` (`"80:80"` dès le démarrage) ; `main.rs:280, 565` ; `website/installer.html` (ordre) |
| R62 | Kesh n'exige du proxy ni limiteur de débit général ni en-têtes de sécurité propres ; il pose sa `Content-Security-Policy` ; HSTS et les autres en-têtes que les exemples posent sont à la charge du proxy (S12 ; règle utile à tout proxy, qui n'est plus portée par l'exemple Traefik) | E0 : `middleware/csp.rs:34-45`, `lib.rs:1717` et les couches de `lib.rs` ; `grep -n "limit_req" installation.tex` (exemple Nginx) |

**Colonne « type » du relevé (M-D).** Le fichier `77-17-inventaire-regles.md` porte une colonne « type » par ligne :
**possédée** (règle écrite par la 77-17, marqueur obligatoire), **renvoi** (la règle vit dans un autre chapitre, la
77-17 renvoie sans la redire : pas de marqueur) ou **✘** (retirée : pas de marqueur). Lignes de renvoi : R23, R29, R30,
R33 (`sec:env-vars`, 77-18), R51 (77-18 ou 77-19), R55 (77-20). Lignes ✘ : R07, R44, R57 (Traefik) et la part non prouvée de R47. Toutes les
autres sont **possédées**, R59 à R62 comprises (la ligne R54 prend son type après arbitrage F6 et Q5).
**Décompte recompté le 2026-12-08, depuis ce tableau** (R01 à R62, soit 62 lignes) : ✘ 3 (R07, R44, R57) ; renvoi 6 (R23, R29, R30, R33, R51, R55) ; possédées 53, R54 comprise (**53 marqueurs `% R###` attendus au plus** : R54 passe en renvoi ou ✘ si F6 et Q5 le décident). R47 reste possédée pour sa part prouvée (« x86-64 »).

Les marqueurs `% R###` du chapitre prennent ces numéros ; la validation vérifie que chaque marqueur a sa ligne **possédée**
et chaque ligne possédée son marqueur (les lignes ✘ et les lignes de renvoi n'ont pas de marqueur).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « Prérequis système » et « Installation » sont réécrits en langage clair,
  section par section (ce que c'est, comment faire, règles et limites). Docker est présenté en premier.
- Le manuel dit de fixer la version de l'image (`gcorbaz/kesh:X.Y.Z`) plutôt que `latest`.
- macOS n'est plus dit « officiellement supporté » : Kesh est pris en charge sur Linux, macOS sert au développement.
- Le manuel dit les trois pièges du premier accès : l'accès réseau à fermer avant la création de l'administrateur, le
  cookie `Secure` en HTTP, le proxy HTTPS.
- Le tableau des ports est corrigé : `docker-compose.yml` publie le port 80 sur toutes les interfaces.
- L'exemple Traefik est retiré du manuel d'administration ; les exemples Nginx et Caddy restent.

## Décisions du Project Lead (2026-12-05, à reprendre à la validation)

- Docker est la manière la plus simple d'installer Kesh et se présente en premier.
- L'installation sans Docker est « possible depuis les sources » ; son écriture au manuel est l'issue #1907, **laissée** (F2).
- Fixer la version de l'image est préférable à `latest` (#1908, **traitée**, F3).
- macOS : « officiellement supporté » puis « développement » se corrige (#1910, **traitée**, F4).
- Aucune promesse sans preuve ; chaque règle se vérifie au code, au compose et à `.env.example` (F5, relevé).
- Le chapitre dit les trois pièges : cookie `Secure` en HTTP, proxy HTTPS, accès réseau à fermer avant `/setup` (F8).
- Toute règle visible s'écrit au manuel ; pas d'E2E ; le chapitre entre dans `main` dès sa revue close.

## Décisions de Guy du 2026-12-08

- **L'exemple Traefik se retire du manuel d'administration** ; Nginx et Caddy restent (F10 : sites traités, renvois, règles
  conservées ailleurs).
- **L'administrateur obligatoire dans le `docker-compose.yml` publié** : « ce n'est pas urgent pour l'instant : je propose
  d'attendre ». Le fichier d'installation ne change pas dans cette story, aucune issue ne s'ouvre ; le chapitre décrit le
  comportement actuel et dit le geste qui protège (F8, point 1). Le sujet reste ouvert chez Guy, non réglé.

## Questions pour le Project Lead

- **Q1 — Noms de tiers (F13).** Le guide (point 14) interdit tout nom de logiciel tiers, mais un manuel d'administration
  nomme Docker, MariaDB et le proxy. Proposition : autoriser dans ce manuel les produits que l'administrateur installe ou
  configure (Docker, Compose, MariaDB, Nginx, Caddy, Synology DSM, Container Manager, Let's Encrypt), et retirer
  les autres (Traefik compris, F10). Une phrase de plus au guide ? **Ne bloque pas la rédaction** : la story avance sur cette
  proposition, sans modifier le guide.
- **Q3 — #1907 (F2).** Laisser l'installation depuis les sources à une story à part (proposé), ou la traiter ici ? La
  traiter exige une machine d'essai et allongerait le chapitre d'au moins une section. **Ne bloque pas la rédaction** : #1907 reste laissée.
- **Q5 — Synology (F15).** Quelle version de DSM et quel modèle tiennent les livres de production, et le manuel peut-il
  les nommer comme « version essayée » ? Quelle publication du port 80 porte le compose réel de DSM (F6) ? Sans réponse,
  la fiche écrit « selon votre version de DSM » et ne cite aucun prérequis de DSM hors « x86-64 ». **Ne bloque pas la rédaction**, qui écrit sans cette réponse ; elle bloque seulement R47, R54 et R56 si l'on veut plus que « selon votre version de DSM ».
*Questions tranchées le 2026-12-08, retirées de cette liste : Q2 (Traefik) et Q6 (administrateur obligatoire) ; voir ci-dessus. Q4 était déjà retirée ; il reste Q1, Q3 et Q5, aucune ne bloque la rédaction.*

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `prerequis-systeme.tex`, `installation.tex`, trois lignes dans `premier-demarrage.tex`,
`a-propos-de-ce-manuel.tex` (une ligne de la note, tenue par la 77-16, ou la note si la 77-16 n'est pas fusionnée), `website/installer.html` et `website/en/install.html` (F17), `utilisateur/annexes.tex` (l'annexe, seulement si F12 trouve une entrée),
`administration/annexes.tex` (une ligne, `:36`), `le-serveur-mcp.tex:125` et `sauvegarde-et-restauration.tex:596` (un renvoi chacun, F10), `77-17-inventaire-regles.md`. **Seize sections pour
deux chapitres** : la règle de splitting compte les modules, pas les sections ; si la validation recycle
ses défauts (une passe N+1 de sévérité égale), signaler le signal au Project Lead et scinder au chapitre : 77-17a
(prérequis, S1 à S6) et 77-17b (installation, S7 à S16).

### Ce qui doit rester vrai

- Les étiquettes de la table du Périmètre ne changent pas de nom ; seule `sec:traefik` disparaît, avec son exemple (F10).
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

Opus 5.5, 2026-12-08, branche `story/77-17-admin-installation`.

### Completion Notes List

**Épreuves de l'étape 0.** Projets Compose jetables, ports liés à `127.0.0.1`, mots de passe inventés ; projets, volumes et
réseaux retirés ensuite. Docker Compose 2.40.3, `gcorbaz/kesh:0.25.1`, `mariadb:10.11`, `nginx:stable`, `caddy:2` (les
images tirées restent sur la machine d'essai).

1. *Version fixée (F3)* : `/health` rend `0.25.1` ; la base se prépare seule. *1 bis, tag inexistant* : `pull` échoue, `up -d`
   tente une construction et échoue (`failed to read dockerfile`).
2. *Port lié à `127.0.0.1`* : injoignable par l'adresse du réseau local. Base arrêtée : 503, `degraded`, `"db":false`. En-têtes :
   `Content-Security-Policy` posée par Kesh, aucun autre en-tête de sécurité.
3. *Mots de passe MariaDB absents ou vides* : Compose refuse, une variable à la fois.
4. *`MARIADB_PASSWORD` changé après la création* : erreur 1045 ; `restart` ne relit pas `.env`, `up -d` si.
5. *Cookie `Secure` en `http://adresse`* (Chrome) : `/setup` crée le compte, la session échoue (« Votre session a expiré. Veuillez
   vous reconnecter. »), second essai 410. `http://localhost` et `http://127.0.0.1` : connexion réussie. `KESH_COOKIE_SECURE=false` :
   connexion réussie par l'adresse ; `no` : démarrage refusé.
6. *Compte dans `.env`* : `KESH_ADMIN_PASSWORD` seul crée `admin` avant l'ouverture du port, `/setup` rend 410 ; mot de passe
   changé dans `.env` : remis au démarrage, sessions révoquées ; trop court ou gabarit : démarrage refusé.
7. *Nginx et Caddy devant le port lié (F6)* : `/health` en HTTPS (certificat auto-signé), redirection du port 80. Nginx : 110 Mo
   refusés par 413 au bloc général, admis par `/api/v1/admin/`. Limiteur : cinq échecs aux `X-Forwarded-For` différents bloquent
   tout le monde.
8. *Conflit de port* : écouter `0.0.0.0:P` échoue si `127.0.0.1:P` est pris.
9. *`KESH_PORT=3000` sous Docker (F6 bis)* : Kesh répond, le conteneur devient `unhealthy`.
10. *`docker-compose.prod.yml`* : sans réseau `frontend`, refus ; base créée d'abord et nom du conteneur : démarre et crée
    l'administrateur ; `localhost` dans `DATABASE_URL` : ne démarre pas. (Un premier essai était faussé par une `DATABASE_URL` du
    terminal, qui prime sur `.env` ; rejoué sans elle.)

**Non éprouvé, donc écrit avec réserve ou non écrit** : tunnel SSH (pas de serveur SSH sur la machine d'essai : la phrase ne
s'écrit pas, S11 demande un navigateur sur l'hôte) ; DSM, ses écrans, son port 80 et son proxy (« selon votre version de
DSM », « peut ») ; Firefox et Safari sur `http://localhost` (« selon le navigateur ») ; certificat Let's Encrypt réel ; limites
de taille et de durée de Caddy (« Vérifiez ») ; `HTTPS_PROXY` et `--build` (lus au code et au compose, **non éprouvés** : aucune épreuve ne les a exécutés).

**Écarts à la fiche.**
- S15 ne décrit plus les écrans de Container Manager (création du projet) : tout se fait par SSH, la seule voie éprouvée (F14
  les aurait décrits par leurs libellés). Trois exceptions de la garde G25 n'excusaient plus rien et une quatrième passe de deux
  lignes à une : `textes_coherents.rs` les retire. La fiche disait « aucun code » ; seul ce fichier de test change.
- R43 est retirée : les `proxy_set_header` de l'exemple passent au niveau `server`, les deux blocs en héritent.
- Relevé : R063 à R100 s'ajoutent aux R001 à R062 (règles que le relevé de la fiche ne séparait pas, ou constatées à l'étape 0).
- `le-serveur-mcp.tex:125` : outre le renvoi à `sec:traefik`, le mot « Traefik » de la même parenthèse et le renvoi à DSM
  (`sec:synology-proxy`) changent.
- Site : « Créer l'administrateur, sans attendre » devient « Se connecter », la voie `KESH_ADMIN_PASSWORD` passant à l'étape 2.

**Erreurs trouvées dans l'ancien texte.** Port 80 dit « localhost uniquement » ; consigne de port nommant
`docker-compose.{prod,dev}.yml` au lieu de `docker-compose.yml` ; exemples Nginx et Caddy vers `http://localhost`, sur le port
que le proxy occupe lui-même ; `KESH_PORT` proposé sous Docker alors qu'il rend le conteneur `unhealthy` ; réponse de
`/health` sans `smtpConfigured` ; en-têtes `X-*` présentés comme utiles à Kesh ; macOS « officiellement supporté » ; ressources,
durées, versions de Docker et modèles de NAS chiffrés sans preuve ; port de DSM contradictoire.

**Issues.** #1910, #1939 et #1940 sont couvertes (les deux dernières n'étaient pas à la fiche) ; #1908 l'est pour moitié (le
geste de changer le numéro revient à la 77-21) ; #1907 est laissée. Aucune n'a été fermée ni commentée.

**Mesures** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999` ; mots : `wc -w`).

| | Avant | Après |
|---|---|---|
| *Prérequis système* : phrases au-dessus du seuil ; erreurs de structure ; termes à éviter | 12 ; 8 ; 0 | 0 ; 0 ; 0 |
| *Installation* : phrases au-dessus du seuil ; erreurs de structure ; termes à éviter | 24 ; 27 ; 0 | 0 ; 0 ; 0 |
| Plus longue phrase, après (*Prérequis* ; *Installation*) | — | 21 ; 25 mots |
| Marqueurs (*Prérequis* ; *Installation*) | 0 ; 0 | 33 ; 57 |
| Mots du fichier (*Prérequis* ; *Installation*) | 1167 ; 3172 | 1394 ; 3037 |

Inventaire : 100 lignes, 90 possédées (90 marqueurs), 6 renvois, 4 retirées (R007, R043, R044, R057).

**Contrôles des AC.** AC3 : `grep -n "support"` vide sur les deux fichiers. AC4 : le seul `docker compose up -d` en ligne de
commande est en S11, et `sudo docker compose up -d` en S15. AC9 : hors adresses IP, seules les deux URL au tag `v0.25.1` ; aucune
mention ≥ 0.17.7 au CHANGELOG, donc aucune entrée d'annexe. AC12 : la 77-16 n'étant pas fusionnée, la note est posée dans
`a-propos-de-ce-manuel.tex`. AC13 : `setup/admin` zéro fois ; `KESH_COOKIE_SECURE` et 2048 en prose en S12 seulement.

**Gardes (AC10)**, `cargo nextest run -p kesh-api --test textes_coherents --test configuration_transmise --no-fail-fast`, sur
`22dacecf4` : 79 tests, 79 verts. Deux essais avant celui-là ont échoué : le premier, 78 sur 79 (G25, exceptions périmées) ; le
second n'a pas compilé (longueur de la liste de G25 non ajustée : les commits `194f5bc5d` et `c93cbb0e0` portent ce défaut,
corrigé par `22dacecf4`). **Sonde** : `docker compose logs mariadb` en S16, 79 verts ; en S15, rouge ; retirée, arbre propre.
`cargo fmt --all -- --check` vert.

**Compilation (AC8, AC11)**, `make admin user` sur une copie de `docs/manual` : les deux PDF générés, zéro référence indéfinie,
zéro débordement (`Overfull`) dans les deux chapitres. Pages 7 à 25 regardées en image ; un premier tirage montrait des
débordements et deux intertitres collés, corrigés. Texte aplati : « localhost uniquement » et « officiellement supporté » à
zéro. Le retrait de « ou macOS » dans `a-propos-de-ce-manuel.tex` est postérieur à cette compilation. Aucun PDF commité.

**Non lancés** : clippy, gate complet, E2E (AC14 ; le gate complet revient à l'orchestrateur).

**Notes pour les autres stories (T5), textes non touchés.**
- **77-18** (*Configuration*) : `configuration.tex:152` et `:281` renvoient à `sec:reverse-proxy` pour « le proxy en général » :
  viser `sec:servir-https`. `sec:env-vars` doit garder les règles R023, R029, R030, R033 et R051, que l'installation lui laisse ;
  `configuration.tex:81` redit le cookie.
- **77-19** (*Premier démarrage*) : `premier-demarrage.tex:6-19` conseille encore de démarrer sans `KESH_ADMIN_*`, sans dire de lier
  le port : à aligner sur S11. `:138` redit le limiteur partagé derrière un proxy (S12) ; `:413-444` redit le cookie ; `:415`, `:425` et `:427` nomment Traefik.
- **77-20** (*Sauvegarde*) : `sauvegarde-et-restauration.tex:797`, `:912`, `:937` et `:970` visent `sec:reverse-proxy` : viser
  `sec:servir-https` quand le propos n'est pas Nginx. R055 (`SAUVEGARDE_RESEAU`) y vit. `:270` pose
  `KESH_COOKIE_SECURE=false` sur la copie d'essai : à garder.
- **77-21** (*Mise à jour*) : écrire le geste de **changer** le numéro fixé (#1908) ; un nouveau téléchargement de
  `docker-compose.yml` écrase la version et la ligne `ports:` ; piste : `docker-compose.override.yml`, non éprouvée.
  `mise-a-jour-de-kesh.tex:514` vise `sec:reverse-proxy`.
- **77-22** (*Serveur MCP*, *Sécurité*) : prose de `le-serveur-mcp.tex:125` et `:279` ; `securite.tex` redit les ports.
- **77-23** (*Monitoring*) : `monitoring-et-logs.tex:70` nomme Traefik.
- **77-33** (*README*) : `README.md:116` fait créer l'administrateur à l'écran sans protéger le premier accès ; `77-33-readme.md:95`
  cite Traefik.
- Hors manuel : l'écran des réglages MCP nomme Traefik, et la garde G23 l'exige ; décision de produit, non prise ici.

### File List

- `docs/manual/fr/chapitres/administration/prerequis-systeme.tex`, `installation.tex` (réécrits)
- `docs/manual/fr/chapitres/administration/premier-demarrage.tex`, `annexes.tex`, `a-propos-de-ce-manuel.tex`,
  `le-serveur-mcp.tex`, `sauvegarde-et-restauration.tex` (lignes voisines)
- `website/installer.html`, `website/en/install.html`
- `crates/kesh-api/tests/textes_coherents.rs` (exceptions de G25)
- `_bmad-output/implementation-artifacts/` : cette fiche, `77-17-inventaire-regles.md`, `77-17-review-prompt-p1.md`,
  `sprint-status.yaml`

## Change Log

- 2026-12-05 : fiche rédigée (Opus 5.5). Validation non commencée.
- 2026-12-05 : validation P2 (Sonnet) 0/0/4/9, remédiée. MEDIUM : M-A (règle R59 et deux phrases en S11 : `/setup`
  fermé, `KESH_ADMIN_*` à retirer de `.env`), M-B (`127.0.0.1:8080` possédé par S4, AC13 borné), M-C (clause de l'AC9
  réécrite), M-D (AC5, AC7 bornés aux règles possédées, colonne « type » du relevé). LOW : L-1 à L-9 appliqués (tunnel
  vers `127.0.0.1:8080`, mot de passe seul, sonde discriminante retirée avant le commit, scission de S16 déconseillée,
  étiquettes de S6, « 32 octets », fichier DSM, note tenue par la 77-16 et ligne d'`annexes.tex` relevant de la 77-25,
  désaccord de `.env.example` écrit à Q6). Les quatre MEDIUM naissaient de la remédiation P1 (recyclage) ; ils se
  règlent en alignant les AC sur F6, F12 et F16, sans signal de splitting (sévérité en baisse). Une passe P3 reste
  nécessaire.
- 2026-12-05 : validation P1 (Opus) 0/2/8/13, remédiée en un lot. HIGH : H1 (les deux voies de fermeture de `/setup`,
  « pare-feu » et « réseau privé » retirés), H2 (`127.0.0.1:8080:80` et proxy vers `http://127.0.0.1:8080`, épreuve à
  l'étape 0). MEDIUM : M1 (#1908 reste ouverte, geste de changer revenu à la 77-21, piste `docker-compose.override.yml`),
  M2 (105 secondes, limiteur du mot de passe oublié), M3 (G14 à G16, étiquette `sec:synology`), M4 (R49 à R58), M5
  (F6 bis), M6 (F16, renvoi à `sec:env-vars`), M7 (annexe sans entrée attendue), M8 (AC4 et AC13 bornés, `annexes.tex:36`
  corrigée ici). LOW : L1 à L13 appliqués (L13 : Q5 et « selon votre version de DSM »). Question Q6 ajoutée (compose
  publié). Une passe P2 reste nécessaire.
- 2026-12-08 : mise à jour après la fusion de `epic/77-documentation-langage-clair` à `4110a6b2e` (main v0.25.1), sans conflit
  (Opus 5.5). Prémisses relues contre le code et les chapitres fusionnés : seuls les numéros de ligne et les URL bougent (voir
  le Contexte, « Ce que `main` v0.25.0 et v0.25.1 changent ») : `lib.rs:1631` devient 1643 ; `ci.yml:382, 474` deviennent 423 et
  515 ; `mise-a-jour-de-kesh.tex:668` devient 699 ; `sauvegarde-et-restauration.tex:924` devient 937 ; `premier-demarrage.tex:409-440`
  devient 413-444 ; les URL du corps passent de `v0.24.0` à `v0.25.1`. Fenêtre de l'annexe : v0.25.1 à v0.17.7 (non plus
  0.17.4 à 0.24.1) : F12, AC9, AC12 et T4 portent `≥ 0.17.7` ; aucune mention ≥ 0.17.7 ne touche l'installation au
  CHANGELOG (relevé : la 0.19.0 décrit l'accès sortant du cours de change, matière du chapitre de la comptabilité
  multi-devises). F3 : la sauvegarde d'avant la mise à jour se nomme (base, `.keshbackup`, dossier des documents) et la 0.25.0
  sert d'exemple de migration. F11 et Q4 : la note du manuel utilisateur existe, la 77-17 pose la note de l'administration si
  la 77-16 n'est pas fusionnée. Issues #1907, #1908 et #1910 : ouvertes, milestone v0.26.0 (lecture seule). Passe P3
  (Opus) à lancer : `77-17-validate-prompt-p3.md`.
- 2026-12-08 : validation P3 (Opus) 0/0/4/9, remédiée (Opus 5.5). MEDIUM : M1 (un seul premier `up -d`, après secrets, version
  et voie de fermeture de `/setup`, en S11 et S16 ; F8 bis, R61, AC4), M2 (R59 et F8 réécrites sur les six cas de
  `bootstrap.rs:20-30`), M3 (F15 bis, R60 : base à créer, `DATABASE_URL` vers le conteneur ou l'IP LAN du NAS, les deux cas de
  `.env.example:43-48`), M4 (Traefik : F10, S15 et Q2 disent que l'exemple ne fonctionne pas tel quel, avec les deux
  preuves, et proposent le retrait de S15 ; **attend Guy, non tranché**). LOW : L1 (F11, AC12, T4, Q4 retirée), L2 (R24 reste
  en S11), L3 (site corrigé avec sa jumelle anglaise, F17), L4 (300 s), L5 (option (c) conteneur, désaccord à Q6), L6 (renvoi
  du chapitre MCP à la 77-22), L7 (épreuves de l'étape 0 et repli), L8 (Compose 2.24 de la sauvegarde), L9 (`premier-demarrage.tex:39`).
  **Recyclage déclaré (CLAUDE.md, § *Les cas rares*)** : M2 est un défaut né de la remédiation P2 (R59 écrite d'après les cas 4
  à 6 sans les distinguer). Variante simple proposée au Project Lead : R59 se borne aux six cas de la matrice, sans règle
  nouvelle ; et, pour M4, retirer S15 plutôt que le réparer. La tendance reste à 0/0/4/9 : le recyclage n'appelle pas la
  coupe 77-17a/77-17b tant que S15 sort. Une passe P4 (Sonnet, complète) reste nécessaire : `77-17-validate-prompt-p4.md`.
- 2026-12-08 : mise à jour selon deux décisions de Guy (Opus 5.5), sur la tête fusionnée avec `epic/77-documentation-langage-clair`.
  (1) **Traefik sort du manuel d'administration** : S15 de l'ancien plan, F10 (réécrite), Q1 et F13, R42, R44 et R57 (✘),
  T0 et T3, AC8 (cinq étiquettes, `sec:traefik` supprimée), notes de version ; les trois lignes d'autres chapitres qui le citent
  (`le-serveur-mcp.tex:125`, `sauvegarde-et-restauration.tex:596`, `a-propos-de-ce-manuel.tex:25`) entrent au Périmètre et à T4 ;
  les autres sites du dépôt sont traités ou déclarés en F10 ; la règle utile à tout proxy (limite de débit, en-têtes, adresse
  du client) reste en S12 (R39, R40, R62 neuve). Les deux chapitres passent de dix-sept à **seize sections** (S16 et S17
  deviennent S15 et S16). (2) **L'administrateur obligatoire dans le compose publié attend** : le fichier d'installation ne
  change pas, aucune issue ne s'ouvre ; F8 décrit le comportement actuel et le geste qui protège, sans mode d'emploi d'abus ; R35
  réécrite ; Q6 retirée. Questions restantes : Q1, Q3, Q5, aucune ne bloque la rédaction (Q2 et Q6 tranchées). Relevé recompté : 62
  lignes (R01 à R62), 3 ✘, 6 renvois, 53 marqueurs attendus au plus. Passe P4 (Sonnet ou Opus, contexte frais) à lancer :
  `77-17-validate-prompt-p4.md` mis à jour. Les entrées précédentes gardent leur numérotation d'origine (S16, S17, Q2, Q6).
- 2026-12-08 : validation P4 (Sonnet, sur `b30e68059`) 0/0/0/5 : **validation terminée**. Les cinq LOW sont corrigés en un lot, sur
  du seul texte, prémisses relues : L1 (`website/installer.html` et `website/en/install.html`, lignes 85 et 100 : la voie
  `KESH_ADMIN_PASSWORD` manque, `localhost:8080` contredit F6 ; F17, T4), L2 (`McpSettingsSection.test.ts:281` ajouté aux sites
  déclarés de F10), L3 (trois renvois à `sec:traefik` et deux phrases, non quatre renvois), L4 (greps des AC4 et AC13 bornés ;
  « setup/admin » attendu à zéro dans les deux chapitres), L5 (`premier-demarrage.tex:23` et `:39` se corrigent ici, ces deux seuls
  passages). Tendance des validations : P1 (Opus) 0/2/8/13, P2 (Sonnet) 0/0/4/9, P3 (Opus) 0/0/4/9, P4 (Sonnet) 0/0/0/5.
  Développement commencé (Opus 5.5).
- 2026-12-08 : développement (Opus 5.5), étape 0 et T1 à T6. Les deux chapitres sont réécrits en seize sections ; inventaire de 100
  lignes ; garde G25 adaptée ; #1939 et #1940, trouvées à l'étape 0, sont couvertes. Épreuves, écarts et contrôles au Dev Agent
  Record. Statut `review` ; prompt de la première passe de revue : `77-17-review-prompt-p1.md` (complète, Sonnet).
- 2026-12-08 : revue de code P1 (Sonnet, tête `928aea090`) 0/0/2/4, remédiée en un lot (Opus 5.5), sur du texte seul (aucun
  code de production). MEDIUM : M1 (`README.md`, voie rapide : l'étape 2 pose aussi `KESH_ADMIN_PASSWORD`, engendré par
  `openssl rand -base64 24` comme dans `.env.example:121` ; l'étape 5 se connecte avec `admin` et retire la variable ; une phrase
  renvoie au manuel pour la voie `/setup` ; les deux pages du site disaient déjà ce geste, mais `website/index.html` et
  `website/en/index.html` listaient encore « Créer l'administrateur dans le navigateur » et « trois secrets » : alignés, ainsi que
  les titres d'étape et les descriptions de `installer.html` et `install.html`), M2 (`installation.tex`, S11 et S15 : `/health`
  peut être refusé juste après le premier `up -d` ; attendre, relancer, puis lire `docker compose logs kesh-api`). LOW : L1
  (`premier-demarrage.tex`, étape 1 : renvoi à `sec:fermer-acces`), L2 (S11 : adresse à employer et risque de la création sans
  connexion, `sec:servir-https`, aux deux voies), L3 (R069 : l'identifiant `admin` vient des fichiers Compose
  (`docker-compose.yml:74`, `docker-compose.prod.yml:86`), non du code ; sans Docker, `config.rs:684` donne `None`), L4 (déclaré
  ci-dessus : `HTTPS_PROXY` et `--build` lus, non éprouvés). Prémisses relues : `config.rs:97-145`, `.env.example:113-121`,
  `bootstrap.rs:20-30`. Contrôles : manuel d'administration compilé sur une copie hors dépôt (3 passes, 0 référence indéfinie),
  pages 18, 24 et 25 regardées, PDF aplati relu ; `langage-clair.py` mesure, glossaire et structure sans erreur sur les deux chapitres ;
  gardes `textes_coherents` (44) et `configuration_transmise` (35) vertes. Non exercé : E2E, gate complet (aucun code).
  Passe suivante, ciblée (Opus) : `77-17-review-prompt-p2-ciblee.md`.
- 2026-12-08 : revue P2 ciblée (Opus, `be712ef07`) 0/0/2/3, remédiée par l'orchestrateur. M1 : les deux pages du site font générer le mot de passe de
  l'administrateur par `openssl rand -base64 24` (un `$` saisi librement serait tronqué par Compose, `.env.example:31-34`). M2 :
  `premier-demarrage.tex`, compte créé à `http://localhost:8080`, proxy ouvert ensuite seulement. L1 : `chmod 600 .env` au README. L2 : noter le mot
  de passe avant de l'effacer (README, site, manuel). L3 : phrase de S15 remise devant son bloc ; R089 porte l'attente après le démarrage. Passe
  ciblée P3 (Sonnet, `752ca3f72`) : 0/0/0/3, revue terminée ; trois LOW de texte corrigés (noter le mot de passe dès qu'il est posé, attente dite à côté
  de `/health`, mot de passe généré aussi dans « Mise à jour »).
- 2026-12-08 : **story terminée**. Gate station sur `7fa136563` (commande de la CI et frontend) : 7479 tests Rust passés, 0 échec, 24 ignorés ; 7022 tests
  Vitest. E2E complet non lancé : aucun code de production ne change. Revue : P1 (Sonnet) 0/0/2/4, P2 ciblée (Opus) 0/0/2/3, P3 ciblée (Sonnet) 0/0/0/3.
