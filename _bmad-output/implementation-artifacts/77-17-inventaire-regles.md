# 77-17 : inventaire des règles des chapitres « Prérequis système » et « Installation »

Relevé de développement, 2026-12-08. Une ligne par règle. Type **possédée** : la règle a son marqueur `% R###` au chapitre ; **renvoi** : elle vit
dans un autre chapitre, sans marqueur ; **✘** : retirée, avec son motif. R001 à R062 reprennent les R01 à R62 de la fiche ;
R063 et suivantes sont des règles de l'ancien texte que le relevé de la fiche ne séparait pas, ou constatées à l'étape 0.
Les épreuves sont numérotées au Dev Agent Record de la fiche.

**Décompte** (recompté par script depuis les deux chapitres) : 100 lignes, 90 possédées (90 marqueurs distincts), 6 renvois, 4 retirées.

| R | Type | Section | Règle | Preuve |
|---|---|---|---|---|
| R001 | possédée | S1 | L'image de Kesh n'existe que pour les processeurs x86-64 (linux/amd64). Aucune image ARM n'est publiée. | `release.yml:69` |
| R002 | possédée | S1 | macOS ne sert qu'au développement de Kesh. Windows, avec WSL2, n'est pas testé. | `ci.yml:31, 57, 94` (Ubuntu seule) ; #1910 |
| R003 | possédée | S2 | Il faut le plugin Compose, celui de la commande docker compose. Les fichiers fournis emploient cette commande. | `docker-compose.yml` (plugin v2) |
| R004 | possédée | S2 | Le fichier docker-compose.yml fournit la base, MariaDB 10.11. Sur un NAS Synology, vous fournissez la vôtre, en version 10.11 ou plus récente (§`sec:synology`). | `docker-compose.yml:4` ; `.env.example:43` |
| R005 | possédée | S2 | En production, il faut un proxy HTTPS, comme Nginx ou Caddy (§`sec:servir-https`). | `config.rs`, `KESH_COOKIE_SECURE` ; épreuve 5 |
| R006 | possédée | S3 | Le fichier prévu pour un NAS Synology limite le conteneur de Kesh à 1 Go de mémoire (mem_limit). L'autre fichier ne pose aucune limite. | `docker-compose.prod.yml:221` |
| R007 | ✘ | — | Chiffres de ressources | aucune preuve dans le dépôt (F5) |
| R008 | possédée | S4 | Avec sa ligne "80:80", docker-compose.yml ouvre Kesh à toutes les interfaces de l'hôte, dès le premier démarrage. | `docker-compose.yml:163` |
| R009 | possédée | S4 | Ne publiez pas le port 3306. Kesh joint la base par le réseau interne de Docker. Vous la joignez par docker compose exec mariadb. | `docker-compose.yml:16-19` |
| R010 | possédée | S4 | Un port publié par Docker contourne le pare-feu de l'hôte. Une règle de pare-feu ne le ferme donc pas (§`sec:firewall`). | `docker-compose.yml:16-18` (commentaire) ; `securite.tex:175` |
| R011 | possédée | S4 | Avec docker-compose.prod.yml, la base est la vôtre. Réservez son port à l'hôte ou au réseau privé. | `docker-compose.prod.yml` (service `kesh-api` seul) |
| R012 | possédée | S5 | KESH_PORT vaut 80 par défaut. Avec 0 ou une valeur invalide, Kesh prend le port 80 et l'écrit au journal. | `config.rs`, `KESH_PORT` |
| R013 | possédée | S5 | KESH_HOST vaut 127.0.0.1 par défaut : Kesh ne répond qu'à l'hôte. Les fichiers Compose posent 0.0.0.0. | `config.rs`, `KESH_HOST` ; `docker-compose.yml:70` |
| R014 | possédée | S5 | Sous Linux, seul root ouvre un port inférieur à 1024, par défaut. Posez par exemple KESH_PORT=3000. | `.env.example:82-87` |
| R015 | possédée | S5 | Posez KESH_ADMIN_BACKUP_DIR sur un dossier où Kesh peut écrire. Sinon il refuse l'import et l'export d'une installation, et la sauvegarde automatique échoue. | `.env.example:88-91` ; `routes/admin.rs:145, 425` |
| R016 | possédée | S6 | Sans exercice multi-devises ouvert, Kesh n'appelle jamais la source de lui-même. Un utilisateur peut encore la demander pour un exercice multi-devises clôturé, à l'écran Cours de change. | `exchange_rates/mod.rs`, `un_tour` (liste vide : aucun appel) |
| R017 | possédée | S6 | PayPal et Stripe ne sont appelés que si leurs identifiants sont posés (§`sec:paypal-api`, §`sec:stripe-api`). Kesh ne les appelle jamais de lui-même. | `provider_env.rs:142` ; `stripe/mod.rs:112` ; téléchargement lancé par une route seulement |
| R018 | possédée | S6 | Poser HTTPS_PROXY dans .env ne suffit pas : les fichiers fournis ne la transmettent pas à Kesh. NO_PROXY, ajoutée au même endroit, exclut des adresses. | `docker-compose.yml:59-63`, `HTTPS_PROXY` absente ; `http_client.rs` ne désactive pas le mandataire d'environnement de `reqwest` (lu, non éprouvé) |
| R019 | possédée | S8 | L'adresse porte la version que décrit ce manuel, v\keshVersion. Pour une autre version, changez ce numéro. N'employez pas la branche main : elle peut être en avance sur l'image publiée. | garde G19 |
| R020 | possédée | S7 | docker compose up -d télécharge l'image publiée si elle manque sur la machine. Il ne construit rien depuis les sources. | `docker-compose.yml:41-46` ; épreuve 1 |
| R021 | possédée | S10 | Si le numéro n'existe pas, docker compose up -d tente une construction. Il échoue avec failed to read dockerfile. Corrigez le numéro. | épreuve 1 bis (tag inexistant) |
| R022 | possédée | S10 | Le numéro s'écrit sans le v de la version publiée sur GitHub. Une version candidate ne déplace pas latest. | `release.yml:42-47, 73-75` |
| R023 | renvoi | — | Règles de `KESH_JWT_SECRET` | `sec:env-vars`, 77-18 |
| R024 | possédée | S11 | un mot de passe de moins de 12 caractères ; il se devine trop facilement ; générez-en un par la commande ci-dessus | `config.rs`, `WeakAdminPassword` ; épreuve 6 |
| R025 | possédée | S9 | Sans l'un des deux mots de passe de la base, Compose refuse de démarrer et nomme la variable. Une ligne sans valeur est refusée de même. | `docker-compose.yml:12, 15` ; épreuve 3 |
| R026 | possédée | S9 | MariaDB ne lit ces deux mots de passe qu'à la création de la base. Si vous les changez ensuite dans .env, Kesh ne se connecte plus (erreur 1045). Suivez le §`sec:mariadb-mdp`. | `docker-compose.yml:8-11` ; épreuve 4 (1045) |
| R027 | possédée | S9 | Compose et MariaDB acceptent une valeur entre chevrons recopiée d'un exemple. Kesh l'écrit au journal pour MARIADB_PASSWORD. Rien ne la signale pour MARIADB_ROOT_PASSWORD : relisez cette ligne. | `config.rs`, `avertir_mot_de_passe_base` |
| R028 | possédée | S9 | docker-compose.yml compose DATABASE_URL lui-même. Il ignore cette ligne de .env, qui sert à docker-compose.prod.yml. | `docker-compose.yml:66` ; `docker-compose.prod.yml` |
| R029 | renvoi | — | Mot de passe hexadécimal | `sec:env-vars`, 77-18 |
| R030 | renvoi | — | Valeur contenant `$` | `sec:env-vars`, 77-18 |
| R031 | possédée | S9 | Ne placez jamais .env dans un dépôt Git : il contient vos secrets. | `.gitignore:17` |
| R032 | possédée | S11 | Une modification de .env s'applique par docker compose up -d. docker compose restart ne relit pas ce fichier. | `docker-compose.yml:62-63` ; épreuve 5 |
| R033 | renvoi | — | Seules les variables listées atteignent Kesh | `sec:env-vars`, 77-18 |
| R034 | possédée | S11 | Si la base ne répond pas, /health rend le code 503, avec "status":"degraded" et "db":false. | `routes/health.rs` ; épreuve 2 |
| R035 | possédée | S11 | Le mot de passe dans .env est facultatif : rien n'arrête un démarrage sans lui. L'écran /setup est alors ouvert à toute machine qui atteint le port. | `docker-compose.yml:72-75` ; `bootstrap.rs:20-30`, cas 1 ; `routes/setup.rs` ; épreuve 5 |
| R036 | possédée | S11 | Par défaut, cinq échecs en quinze minutes bloquent pour trente minutes /setup et la connexion, par adresse. Ce frein ne remplace pas la protection du premier accès. | `routes/setup.rs:79-87` ; `middleware/rate_limit.rs` ; `.env.example:166-170` |
| R037 | possédée | S12 | une valeur de KESH_COOKIE_SECURE autre que true, 1, false ou 0 ; vous pourriez croire la protection active, ou inactive, à tort ; écrivez l'une des quatre valeurs, en minuscules | `config.rs`, `InvalidCookieSecureValue` ; épreuve 5 |
| R038 | possédée | S12 | À une adresse en http://, la connexion échoue, même avec le bon mot de passe. Kesh affiche « Votre session a expiré. Veuillez vous reconnecter. » | épreuve 5 |
| R039 | possédée | S12 | Kesh compte les échecs de connexion par adresse. Derrière un proxy, tous les utilisateurs ont la même. Par défaut, cinq échecs en quinze minutes bloquent donc la connexion de tous pendant trente minutes. | `routes/auth.rs:237` (`ConnectInfo`) ; épreuve 7 (429, bon mot de passe compris) |
| R040 | possédée | S12 | Kesh ne lit jamais X-Real-IP ni X-Forwarded-Proto. Il ne lit X-Forwarded-For que pour le serveur MCP, venant d'un mandataire déclaré (§`sec:mcp-filtre`). | `mcp/reseau.rs:8, 76, 196, 202` |
| R041 | possédée | S12 | Les 2048 Mio sont la valeur par défaut de KESH_ADMIN_IMPORT_MAX_MB. Elle va de 1 à 10240. Si vous la changez, changez aussi la taille admise par le proxy. | `config.rs`, `KESH_ADMIN_IMPORT_MAX_MB` |
| R042 | possédée | S13 | Cet exemple et celui de Caddy sont à adapter. Les essais automatiques de Kesh ne couvrent aucun proxy. | aucune occurrence dans `scripts/`, `.github/`, `crates/*/tests` hors textes ; épreuve 7 |
| R043 | ✘ | — | Un `location` Nginx n'hérite pas d'un autre | sans objet : l'exemple pose les en-têtes au niveau `server`, dont les deux blocs héritent (conseil d'un produit tiers) |
| R044 | ✘ | — | Traefik : débit, en-têtes, port | exemple retiré (décision de Guy du 2026-12-08) |
| R045 | possédée | S15 | Sans le réseau frontend, Compose refuse de démarrer : declared as external, but could not be found. | `docker-compose.prod.yml:11-14, 223-225` ; épreuve 10 |
| R046 | possédée | S4 | Un proxy placé sur l'hôte a besoin du port 80. Si Kesh l'occupe déjà, même sur 127.0.0.1, le proxy ne démarre pas. C'est pourquoi Kesh passe sur le port 8080. | épreuve 8 (conflit de port) ; épreuve 7 (montage) |
| R047 | possédée | S15 | Le NAS doit avoir un processeur x86-64. L'image de Kesh ne fonctionne pas sur un modèle ARM. | `release.yml:69` |
| R048 | possédée | S11 | Quand la machine redémarre, Docker redémarre aussi Kesh, sauf si vous l'aviez arrêté vous-même. | `docker-compose.yml:51`, `restart: unless-stopped` |
| R049 | possédée | S9 | Compose ne nomme qu'une variable à la fois. Posez les deux avant de relancer. | épreuve 3 |
| R050 | possédée | S9 | Une base déjà créée garde son mot de passe d'origine, même si c'est kesh_dev ou un texte entre chevrons. Écrivez cette valeur dans .env, jamais une neuve. | `docker-compose.yml:8-11` ; `MOTS_DE_PASSE_PUBLIES` |
| R051 | renvoi | — | `KESH_PUBLIC_BASE_URL` | `sec:env-vars` et `sec:recovery-smtp`, 77-18 et 77-19 |
| R052 | possédée | S11 | Au premier démarrage, Kesh prépare seul sa base. Il fait de même à chaque mise à jour qui la modifie. | `main.rs` ; journal de l'épreuve 1 |
| R053 | possédée | S6 | Ni le démarrage ni la connexion n'attendent la source. Si l'accès est bloqué, l'écran Cours de change affiche le motif. Vous saisissez alors les cours à la main. | `exchange_rates/mod.rs`, tâches détachées |
| R054 | possédée | S15 | DSM peut occuper le port 80 du NAS. Le port 8080 évite ce conflit. S'il est pris, choisissez-en un autre, aussi dans le proxy. | `.env.example:62-64` ; « peut », faute de réponse à Q5 |
| R055 | renvoi | — | `SAUVEGARDE_RESEAU` | `sec:backup-dsm`, 77-20 |
| R056 | possédée | S15 | Appliquez toute modification de .env ou de docker-compose.yml par SSH, avec sudo docker compose up -d. Le geste équivalent de Container Manager n'est pas décrit ici. | `docker-compose.prod.yml:33-35` |
| R057 | ✘ | — | Traefik : `acme.json`, socket, tableau de bord | exemple retiré (même décision) |
| R058 | possédée | S16 | Avec un certificat auto-signé, curl refuse la connexion. Ajoutez l'option -k pour ce seul contrôle. | option de `curl` ; épreuve 7 (certificat auto-signé) |
| R059 | possédée | S11 | Dès qu'un utilisateur existe, /setup ne crée plus de compte, et Kesh n'en crée plus d'après .env. | `routes/setup.rs` (410) ; `bootstrap.rs`, cas 3 à 6 ; épreuve 6 |
| R060 | possédée | S15 | DATABASE_URL ne désigne jamais localhost ni 127.0.0.1 : ces noms désignent le conteneur de Kesh, non le NAS. | `.env.example:43-48` ; épreuve 10 |
| R061 | possédée | S11 | Sans port lié ni mot de passe posé, ne démarrez pas Kesh, même sur un réseau local. Un pare-feu sur l'hôte ne suffit pas (§`sec:ports-exposition`). | `docker-compose.yml:163` ; `main.rs:280, 565` |
| R062 | possédée | S12 | Kesh n'exige du proxy ni limite de débit ni en-tête de sécurité. Il pose lui-même Content-Security-Policy sur ses pages. Les autres en-têtes des exemples sont à la charge du proxy. | `middleware/csp.rs` ; aucun autre en-tête dans `crates/kesh-api/src` ; épreuve 2 |
| R063 | possédée | S3 | Chaque sauvegarde automatique contient la base et toutes les pièces. Kesh en garde sept par défaut : comptez leur place sur le disque (§`sec:sauvegarde-automatique`). | `20261024000001_backup_schedule.sql:42` (7 par défaut) ; `sauvegarde-et-restauration.tex`, `sec:sauvegarde-automatique` |
| R064 | possédée | S5 | Avec Docker, ne changez pas KESH_PORT. Le contrôle de santé du conteneur interroge toujours le port 80 : Docker afficherait Kesh comme unhealthy. | épreuve 9 ; `docker-compose.yml:195` |
| R065 | possédée | S5 | Un conteneur peut avoir sa propre adresse IP, sur un réseau Docker de type macvlan. Kesh répond alors sur le port 80 de cette adresse, à toutes les machines du réseau. Aucune ligne ports: ne le limite : créez l'administrateur par la première voie du §`sec:fermer-acces`. | `.env.example:77-80` |
| R066 | possédée | S7 | Une installation sans Docker est possible depuis les sources. Ce manuel n'en décrit pas la procédure. Ses réglages propres sont au §`sec:changer-port`. | `.env.example:82-91` ; #1907 laissée |
| R067 | possédée | S10 | Avec latest, docker compose pull suivi de docker compose up -d change de version sans que vous ayez choisi laquelle. Or une nouvelle version peut modifier la base. | `release.yml:75` ; `main.rs` (migrations au démarrage) |
| R068 | possédée | S10 | La version et la ligne ports: sont vos adaptations. Si vous téléchargez de nouveau docker-compose.yml, reportez-les (§`sec:mise-a-jour`). | `mise-a-jour-de-kesh.tex:699` |
| R069 | possédée | S11 | Sans KESH_ADMIN_USERNAME, l'identifiant est admin. Sans KESH_ADMIN_PASSWORD, Kesh ne crée aucun compte, même si l'identifiant est posé. | `docker-compose.yml:74` ; `bootstrap.rs`, `has_admin_env` ; épreuve 6 |
| R070 | possédée | S12 | Si la taille admise est trop petite, le proxy refuse l'envoi, en général avec le code 413. | épreuve 7 (Nginx, 413) |
| R071 | possédée | S12 | Si la durée est trop courte, le proxy annonce une erreur alors que l'envoi des rappels continue. Vérifiez les rappels envoyés avant de relancer un lot. | `mail/echeance.rs:27, 31` (60 s + 45 s) ; `configuration.tex:152` ; 300 s : `INBOX_IMPORT_TIMEOUT_MS` |
| R072 | possédée | S12 | Le mot de passe oublié a son propre compte, où chaque demande compte, même réussie. Cinq demandes en quinze minutes le bloquent pour tous pendant trente minutes. | `routes/auth.rs`, `enforce_recovery_rate_limit` |
| R073 | possédée | S16 | Vérifiez la taille et la durée que votre version de DSM admet (§`sec:servir-https`). Ces limites ne sont pas connues de ce manuel. | aucun document du dépôt (`configuration.tex:281`) |
| R074 | possédée | S6 | L'envoi d'e-mails joint aussi votre serveur SMTP, sur le port que vous réglez (§`sec:recovery-smtp`). | `premier-demarrage.tex`, `sec:recovery-smtp` ; `KESH_SMTP_PORT` |
| R075 | possédée | S4 | Faites suivre le proxy vers 127.0.0.1:8080, non vers localhost. Ce nom peut aussi désigner l'adresse IPv6 de l'hôte, où Kesh n'écoute pas. | publication sur `127.0.0.1` seul (IPv4), épreuve 2 |
| R076 | possédée | S4 | Pour un dépannage, docker-compose.yml porte en commentaire une ligne qui ouvre le port 3306 à l'hôte seul. Remettez-la en commentaire ensuite. | `docker-compose.yml:20-23` |
| R077 | possédée | S5 | Avec "8080:80", Kesh reste ouvert à toutes les interfaces de l'hôte. Créez d'abord l'administrateur (§`sec:fermer-acces`). | publication sans adresse, même règle que `docker-compose.yml:163` |
| R078 | possédée | S6 | Kesh ne suit aucune redirection vers une autre adresse. | `http_client.rs:36` |
| R079 | possédée | S6 | KESH_PAYPAL_BASE_URL et KESH_STRIPE_BASE_URL changent leur adresse. Pour un essai, PayPal répond à api-m.sandbox.paypal.com. | `provider_env.rs` ; `.env.example` |
| R080 | possédée | S6 | Kesh appelle la source une minute après son démarrage, si un cours utile manque. Il recommence chaque jour à minuit, heure suisse, tant que le cours du mois courant ou du mois suivant manque. | `exchange_rates/mod.rs:15-18, 59` |
| R081 | possédée | S6 | Une fois le mois suivant obtenu, Kesh fait une pause. Elle dure 24 jours, sans dépasser le 25 du mois obtenu ni finir avant son premier jour. | `exchange_rates/mod.rs`, `prochain_reveil` |
| R082 | possédée | S6 | À la connexion d'un utilisateur, Kesh appelle la source si un cours utile manque, au plus une fois par quart d'heure. Le cours du mois suivant, s'il manque seul, n'y suffit pas. | `exchange_rates/mod.rs`, `declencher_a_la_connexion`, `:72` |
| R083 | possédée | S6 | Un appel automatique revérifie aussi le cours du mois courant. Quand rien ne manque, Kesh n'appelle pas. | `exchange_rates/mod.rs`, `un_tour` (`reverifiee`) |
| R084 | possédée | S6 | À l'écran Cours de change, Récupérer les cours manquants et Revérifier les cours publiés appellent la source à la demande. | `messages.ftl:4465-4466` |
| R085 | possédée | S8 | La deuxième commande curl remplace un fichier .env déjà présent. Ne la relancez pas sur une installation en service. | `curl -o` écrase |
| R086 | possédée | S8 | Lancez les commandes docker compose depuis ce dossier. | fonctionnement de Compose ; `sec:maj-0-13` |
| R087 | possédée | S10 | Depuis un clone du dépôt, l'option \texttt{--build} construit l'image et lui donne le nom écrit dans le fichier. Les démarrages suivants emploient cette image. docker compose pull kesh-api reprend l'image publiée. | `docker-compose.yml:41-45` (lu, non éprouvé) |
| R088 | possédée | S11 | Retirez le mot de passe de .env après la première connexion. Sinon, si vous le changez dans Kesh, le démarrage suivant remet celui de .env et révoque les sessions. | `bootstrap.rs`, cas 5 ; épreuve 6 |
| R089 | possédée | S11 | Juste après le démarrage, /health peut être refusé : attendre et relancer. Si le refus dure, docker compose logs kesh-api affiche le motif. | épreuves 5 et 6 (motif au journal) |
| R090 | possédée | S11 | changeme, ou un texte resté entre chevrons ; cette valeur est publiée, donc connue ; remplacez-la par un mot de passe généré | `config.rs`, `InsecureAdminPassword` ; épreuve 6 |
| R091 | possédée | S12 | De même, l'écran /setup crée bien le compte, puis la connexion échoue. Ne recommencez pas la création : servez Kesh en HTTPS, puis connectez-vous. | épreuve 5 (200, puis 410 au second essai) |
| R092 | possédée | S12 | Depuis la machine elle-même, http://localhost fait exception, selon le navigateur. Si la connexion y échoue, servez Kesh en HTTPS. | épreuve 5 (un seul navigateur, Chrome) |
| R093 | possédée | S12 | Sur un réseau local de confiance sans HTTPS, posez KESH_COOKIE_SECURE=false dans .env. Les sessions circulent alors en clair : ne le faites jamais si Kesh est joignable depuis Internet (§`sec:lan-http-only`). | `config.rs` ; épreuve 5 |
| R094 | possédée | S12 | Un relevé bancaire importé peut peser jusqu'à KESH_BANK_IMPORT_MAX_MB, soit 10 Mio par défaut et 100 au plus. | `config.rs`, `KESH_BANK_IMPORT_MAX_MB` |
| R095 | possédée | S13 | Le bloc location /api/v1/admin/ relève la taille et la durée pour les seules sauvegardes. Le bloc général les refuserait ou les couperait (§`sec:servir-https`). | épreuve 7 (110 Mo : 413 au bloc général, admis par l'autre) |
| R096 | possédée | S13 | Les dossiers sites-available et sites-enabled sont ceux de Debian et d'Ubuntu. Ils peuvent différer ailleurs. | usage de ces distributions (conseil) |
| R097 | possédée | S14 | L'exemple ne règle ni taille ni durée. Vérifiez que votre version de Caddy admet les valeurs du §`sec:servir-https`. | configuration de l'épreuve 7, sans réglage de taille |
| R098 | possédée | S15 | Le journal se lit par sudo docker compose logs kesh-api. | `docker-compose.prod.yml` |
| R099 | possédée | S16 | Kesh n'a besoin d'aucun en-tête personnalisé. Ce que le filtre du serveur MCP voit derrière ce proxy se lit au journal (§`sec:mcp-journal-filtre`). | R040 |
| R100 | possédée | S12 | Gardez le proxy sur la machine de Kesh : depuis une autre, il n'atteint pas un port lié à 127.0.0.1. | épreuve 2 (port lié injoignable depuis une autre adresse) |

## Règles entrées par une fusion (2026-12-29, hors du décompte ci-dessus)

R039, R072 et R040 sont récrites : elles valent pour un proxy non déclaré (R039, R072), et `X-Forwarded-For` se lit aussi hors du serveur MCP (R040).

| R | Règle | Preuve | Sort |
|---|---|---|---|
| R4708 | `KESH_TRUSTED_PROXIES` nomme le proxy ; Kesh compte alors par client la connexion, le premier compte, le mot de passe oublié et le changement de mot de passe par l'API | `middleware/adresse_client.rs` ; `routes/auth.rs`, `routes/setup.rs` | écrite, S12 ; rappelée à `configuration.tex`, `depannage.tex` |
| R4709 | Une adresse IPv6 compte par réseau `/64`, avec ou sans proxy ; le journal montre l'adresse entière | `middleware/adresse_client.rs` | écrite, S12 ; rappelée à `configuration.tex` |
| R4710 | Proxy sur la machine de Kesh : lier d'abord le port à `127.0.0.1` | recette du 2026-12-29 | écrite, S12 |
| R4711 | Un avertissement, une fois par démarrage, nomme l'émetteur non déclaré d'un `X-Forwarded-For` ; c'est en général la passerelle de Docker pour un proxy de l'hôte | `middleware/adresse_client.rs` ; recette | écrite, S12 ; rappelée à `configuration.tex` |
| R4712 | La ligne de démarrage et `ip=` disent si le réglage agit | `config.rs` ; recette | écrite, S12 |
| R4713 | Lecture de droite à gauche jusqu'au premier non-proxy ; le proxy ajoute à droite ou remplace | `middleware/adresse_client.rs` ; recette (Nginx, Caddy) | écrite, S12 |
| R4714 | Sans client trouvé, Kesh compte la dernière adresse de proxy lue ; une adresse suivie d'un port est illisible | `middleware/adresse_client.rs` | écrite, S12 |
| R4715 | Ne jamais déclarer le réseau des utilisateurs, ni tout un réseau Docker | conséquence de R4713 | écrite, S12 |
| R4716 | L'adresse du proxy peut changer quand Docker recrée un réseau ou un conteneur | fonctionnement de Docker | écrite, S12 |
| R4717 | Le serveur MCP a son propre réglage, par société | `mcp/reseau.rs` | écrite, S12 ; rappelée à `le-serveur-mcp.tex` |
| R4718 | NAS Synology : on ne sait pas si DSM pose `X-Forwarded-For` ; suivre toutes les étapes, contrôle compris | non éprouvé sur DSM | écrite, S16 |
| R4719 | Quatre causes de refus au démarrage pour une entrée fausse | `config.rs`, `InvalidTrustedProxies` | écrite, `configuration.tex`, `sec:refus-demarrage` |
| R4720 | Ne déclarer qu'un proxy qui pose lui-même `X-Forwarded-For` ; un essai avec une adresse inventée le contrôle ; s'il échoue, retirer la variable | recette du 2026-12-29 (Nginx sans l'en-tête : `ip=192.0.2.1`) | écrite, S12 |
| R4721 | La ligne de démarrage et `ip=` demandent le niveau `info` | `main.rs`, `routes/auth.rs` | écrite, S12 |
