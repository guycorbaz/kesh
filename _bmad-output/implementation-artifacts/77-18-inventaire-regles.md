# 77-18 : inventaire des variables et des règles du chapitre « Configuration »

Relevé de rédaction de la fiche, 2026-12-09, à `60e5e665a` (`main` v0.25.1 plus les chapitres déjà réécrits des 77-16, 77-17 et 77-23). Chaque ligne est contrôlée au code, aux compose ou à
`.env.example` de ce worktree (fichier et ligne ; une fonction nommée quand la ligne bouge). Aucun `.env` réel n'a été lu. Le chapitre actuel est `docs/manual/fr/chapitres/administration/configuration.tex`
(557 lignes, rien n'est encore réécrit).

**Numéros** : R900 à R1112 (R900 à R1099 vérifiés libres, puis R1100 à R1112 vérifiés libres de même sur ce worktree, sur l'epic et sur toutes les branches `story/77-*` et `docs/77-*` locales et distantes ; la 77-24 prend R700 à R899). R900 à R958 : les variables ;
R960 à R1112 : les autres règles.

**Classes** : *vraie* (le code la tient) ; *fausse* (le code dit le contraire) ; *périmée* (vraie autrefois) ; *promesse non tenue* (ni le code ni un avis ne la fondent) ; *doublon* (vraie, déjà écrite ailleurs : le chapitre
renvoie) ; *manquante* (une règle visible que le texte actuel n'écrit pas). **Sort** : *garde* (réécrite dans la section nommée), *renvoi* (une phrase et un `\ref`), *retire* (sans issue), *déménage*.
Les sections visées sont celles du plan de la fiche : S1 *Lire et poser la configuration* (`sec:env-vars`) ; S2 *Les deux variables obligatoires* ; S3 *Quand Kesh refuse de démarrer* ; S4 *Réseau, port et cookies de
session* ; S5 *Le compte administrateur par l'environnement* ; S6 *Session, tentatives de connexion et mots de passe* ; S7 *Le journal* (`sec:logs-fichier`) ; S8 *Les dossiers de Kesh* ; S9 *Les limites de taille
des fichiers* ; S10 *Les e-mails sortants* ; S11 *Les documents à traiter* (`sec:inbox-import`) ; S12 *Sortir d'une démonstration* ; S13 *PayPal* (`sec:paypal-api`) ; S14 *Stripe* (`sec:stripe-api`) ; S15 *Créer la
base MariaDB à la main* (`sec:init-db-manuelle`) ; S16 *Une installation, une société* ; S17 *Options de dépannage et de développement*.

Abréviations des colonnes de présence : **c** = `docker-compose.yml`, **p** = `docker-compose.prod.yml`, **e** = `.env.example` (ligne ou ligne commentée), **m** = manuel actuel (`configuration.tex`).

## A. Les variables lues par le binaire (R900 à R949)

Source de l'ensemble : tous les lecteurs de production passent par `env_nonempty` (`config.rs:1460`), seule fonction qui lit l'environnement (garde `configuration_transmise`, famille (L)), plus les noms construits
de `provider_env.rs:409` (PayPal, Stripe). Une variable vide ou faite d'espaces vaut absente ; la valeur lue est rognée (`config.rs:1460-1467`).

| R | Variable | Défaut du code | Bornes ou valeurs | Hors borne ou invalide | c / p / e / m | Constat | Section |
|---|---|---|---|---|---|---|---|
| R900 | `DATABASE_URL` | aucun | URL `mysql://utilisateur:motdepasse@hôte:port/base` | absente ou vide : **refus** « Variable d'environnement manquante: DATABASE_URL » (`config.rs:639-640`) | c oui (composée) / p `${DATABASE_URL}` / e oui / m oui | le mot de passe publié ou de gabarit n'est qu'un avertissement (R975) ; le conseil d'un mot de passe hexadécimal manque au manuel (R974) | S2 |
| R901 | `KESH_HOST` | `127.0.0.1` (`config.rs:669`) | un nom ou une adresse | aucune borne | c `${KESH_HOST:-0.0.0.0}` / p **fixe `0.0.0.0`** (`prod.yml:81`) / e commentaire / m oui | manuel : « 0.0.0.0 en Docker » ; **omis** : avec le compose du NAS, `KESH_HOST` du `.env` n'est pas transmise | S4 |
| R902 | `KESH_PORT` | `80` (`config.rs:648-667`) | 1 à 65535 | 0 ou illisible : **avertissement**, port 80 | c / p `${KESH_PORT:-80}` / e oui / m oui | le mapping des ports du compose ne suit pas : renvoi à `sec:changer-port` | S4 |
| R903 | `KESH_STATIC_DIR` | `frontend/build` (`main.rs:363-364`) | un dossier | — | c non / p non (fixée `ENV` de l'image, `Dockerfile:52`) / e commentaire / m oui | vraie | S17 |
| R904 | `KESH_LOCALES_DIR` | `crates/kesh-i18n/locales` s'il existe, sinon `locales` (`main.rs:334-343`) | un dossier | traductions illisibles : **arrêt**, code 1 (`main.rs:350-358`) | c non / p non (image, `Dockerfile:53`) / e commentaire / m « embarqué » | **fausse** : aucun repli embarqué, le défaut est un chemin relatif | S17 |
| R905 | `KESH_LANG` | `fr` (`config.rs:883`) | `fr`, `de`, `it`, `en`, avec ou sans `-CH`, sans casse (`kesh-i18n/src/lib.rs:49-62`) | inconnue : **avertissement**, `fr` | c / p oui / e oui / m oui | effet : langue de l'interface, des messages d'erreur, du journal d'audit à l'écran, des e-mails (`routes/i18n.rs:4, 23` ; `audit_labels.rs:13`) ; le manuel dit « langue de l'interface » : vraie | S4 |
| R906 | `KESH_ADMIN_USERNAME` | aucun (`None`) | un nom, rogné | — | c / p `${…:-admin}` / e commentaire / m « vide » | **fausse en Docker** : les deux compose posent `admin` à défaut ; sans mot de passe, il ne sert à rien (R1008) | S5 |
| R907 | `KESH_ADMIN_PASSWORD` | aucun (`None`) | 12 caractères au moins ; pas `changeme` (sans casse), pas `GENERATE_ME` (sans casse), pas `<…>` | **refus** (R985, R986) | c / p `${…:-}` / e commentaire / m oui | vraie | S5 |
| R908 | `KESH_PRODUCTION_RESET` | absent = refusé (`onboarding.rs:82-87`) | `1`, `true`, `yes`, `on`, sans casse | toute autre valeur : refusée, sans erreur de démarrage | c / p `${…:-}` / e commentaire / m oui | vraie ; **omis** : la réinitialisation garde les utilisateurs et les clés d'API (R1067) | S12 |
| R909 | `KESH_JWT_SECRET` | aucun | 32 octets au moins ; ni `change-me` (sans casse), ni `GENERATE_ME`, ni `<…>` | absent ou vide : **refus** ; court, gabarit : **refus** (R983, R984) | c défaut `change-me-…` (donc refusé) / p `${KESH_JWT_SECRET}` / e oui / m oui | vraie | S2 |
| R910 | `KESH_JWT_EXPIRY_MINUTES` | `15` (`config.rs:740-761`) | 1 à 1440 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie | S6 |
| R911 | `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` | `30` (`config.rs:763-790`) | 1 à 365 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie | S6 |
| R912 | `KESH_RATE_LIMIT_WINDOW_MINUTES` | `15` (`config.rs:792-812`) | 1 à 1440 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie | S6 |
| R913 | `KESH_RATE_LIMIT_MAX_ATTEMPTS` | `5` (`config.rs:814-833`) | 1 à 100 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie | S6 |
| R914 | `KESH_RATE_LIMIT_BLOCK_MINUTES` | `30` (`config.rs:835-856`) | 1 à 1440 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie | S6 |
| R915 | `KESH_PASSWORD_MIN_LENGTH` | `12` (`config.rs:858-879`) | 8 à 128 | **avertissement**, défaut | c / p oui / e oui / m oui | vraie ; **omis** : elle ne s'applique pas à `KESH_ADMIN_PASSWORD` (12 fixe) | S6 |
| R916 | `KESH_COOKIE_SECURE` | `true` (`config.rs:1101-1106`) | `true`, `1`, `false`, `0` | toute autre valeur : **refus** (`InvalidCookieSecureValue`) ; `false` : avertissement au démarrage | c oui / p `${…:-}` / e oui / m oui | manuel : « `true`/`false` » : `1` et `0` omis, **refus omis** | S4 |
| R917 | `RUST_LOG` | `info` (`logging.rs:131`) | directives `tracing` | — ; `sqlx=warn` ajouté sauf directive `sqlx` (`logging.rs:96-120`) | c / p `${RUST_LOG:-info}` / e oui / m oui | vraie | S7 |
| R918 | `KESH_LOG_FILE_PATH` | aucun : pas de fichier (`config.rs:1439`) | chemin du fichier | chemin terminé par `/` ou dossier impossible à ouvrir : **pas de fichier**, Kesh démarre, message sur `stderr` (`logging.rs:23-35, 150-153`) | c / p `${…-/var/log/kesh/kesh.log}` (tiret sans deux-points) / e oui / m oui, deux fois | vraie ; **omis** : l'échec d'ouverture n'arrête pas Kesh (R1022) | S7 |
| R919 | `KESH_LOG_FILE_ROTATION` | `daily` (`config.rs:1400-1425`) | `daily`, `hourly`, `never`, sans casse | **avertissement** rejoué après l'initialisation, `daily` (`config.rs:1303-1311`) | c / p oui / e oui / m oui | « valeur inconnue : défaut » omis | S7 |
| R920 | `KESH_LOG_FILE_MAX_FILES` | `7` (`config.rs:1324`) | un entier de 1 à l'infini (aucun plafond) | 0 ou illisible : **avertissement**, 7 (`config.rs:1341-1356`) ; ignorée si `never` (`logging.rs:79-85`) | c / p oui / e oui / m oui | vraie | S7 |
| R921 | `KESH_LOG_FILE_FORMAT` | `pretty` (`config.rs:1400-1425`) | `pretty`, `json`, sans casse | **avertissement**, `pretty` (`config.rs:1326-1337`) | c / p oui / e oui / m oui | vraie | S7 |
| R922 | `KESH_BANK_IMPORT_MAX_MB` | `10` (`config.rs:915-936`) | 1 à 100 (Mio) | **avertissement**, défaut | c `${…:-}` / p `${…:-10}` / e oui / m oui | portée : relevés bancaires, PayPal, Wise, Stripe (`lib.rs:1003-1046`) ; le manuel dit « CAMT.053/CSV » seulement | S9 |
| R923 | `KESH_ADMIN_EXPORT_INMEM_MB` | `50` (`config.rs:940-971`) | 1 à 2048 | **avertissement**, défaut ; avertissement aussi au-delà de 500 | c / p oui / e commentaire / m oui | vraie | S9 |
| R924 | `KESH_ADMIN_IMPORT_MAX_MB` | `2048` (`config.rs:973-1002`) | 1 à 10240 | **avertissement**, défaut | c / p oui / e commentaire / m oui | vraie | S9 |
| R925 | `KESH_ADMIN_BACKUP_DIR` | `/data/backup` (`config.rs:1006-1007`) | un dossier inscriptible (créé en `0700` s'il manque, `routes/admin.rs:144-150`) | aucune borne | c / p `${…:-}` / e commentaire / m oui | vraie ; le manuel date des sous-dossiers (« depuis la 0.15.0 », « depuis la 0.17.4 ») : mentions de version à sortir | S8 |
| R926 | `KESH_SKIP_PRE_UPGRADE_BACKUP` | aucun (`config.rs:1013`) | la version **exacte** du binaire | toute autre valeur : ignorée, le journal le dit (`pre_upgrade_backup.rs:416`) | c / p `${…:-}` / e commentaire / m oui | vraie ; la règle appartient au chapitre de la mise à jour (`sec:sauvegarde-avant-maj`) | S17 |
| R927 | `KESH_DOCUMENTS_DIR` | `/data/documents` (`config.rs:1018`) | un dossier | aucune borne | c / p oui / e commentaire / m oui | vraie | S8 |
| R928 | `KESH_INBOX_DIR` | `/data/inbox` (`config.rs:1022`) | un dossier | aucune borne | c / p oui / e commentaire / m oui | vraie | S8 |
| R929 | `KESH_INBOX_MAX_FILE_BYTES` | `26214400` (`config.rs:1029-1051`) | 1 à 524288000 (octets) | **avertissement**, défaut | c / p oui / e commentaire / m oui | vraie | S11 |
| R930 | `KESH_INBOX_MAX_FILES_PER_RUN` | `200` (`config.rs:1053-1074`) | 1 à 10000 | **avertissement**, défaut | c / p oui / e commentaire / m oui | vraie | S11 |
| R931 | `KESH_INBOX_MAX_PDF_PAGES` | `20` (`config.rs:1076-1093`) | 1 à 500 | **avertissement**, défaut | c / p oui / e commentaire / m oui | vraie | S11 |
| R932 | `KESH_FEATURE_FORGOT_PASSWORD` | `false` (`config.rs:1164`) | `true`, `1`, `false`, `0` | autre valeur : **refus** (`InvalidBoolValue`) ; `true` avec la configuration incomplète : **refus** (R990) | c / p `${…:-}` / e commentaire / m oui | le refus d'une valeur comme `True` manque | S10 |
| R933 | `KESH_SMTP_HOST` | aucun | un nom d'hôte, sans port | avec le mot de passe oublié activé, un `:` hors adresse IPv6 : **refus** (`config.rs:1205-1220`) | c / p oui / e commentaire / m oui | « sans port » vraie ; le refus manque | S10 |
| R934 | `KESH_SMTP_PORT` | `587` (`config.rs:1143-1160`) | 1 à 65535 | 0 ou illisible : **avertissement**, 587 | c / p oui / e commentaire / m oui | manuel : « 587 = STARTTLS » : vraie ; port 465 non pris en charge, voir R1061 | S10 |
| R935 | `KESH_SMTP_USER` | aucun | texte | — | c / p oui / e commentaire / m oui | vraie | S10 |
| R936 | `KESH_SMTP_PASSWORD` | aucun | texte ; jamais affiché (`Debug` masque, `config.rs:344-348`) | — | c / p oui / e commentaire / m oui | vraie | S10 |
| R937 | `KESH_SMTP_FROM` | aucun | une adresse e-mail simple, sans nom (« Nom <adresse> » refusé) | invalide : l'envoi des factures est indisponible, sans refus ; avec le mot de passe oublié activé : **refus** (`config.rs:1196-1203`) | c / p oui / e commentaire / m oui | « email valide » vraie ; la nuance du refus manque | S10 |
| R938 | `KESH_SMTP_TLS` | `true` (`config.rs:1162`) | `true`, `1`, `false`, `0` | autre valeur : **refus** ; `false` : avertissement (`main.rs:420-426`) | c / p `${…:-}` / e commentaire / m oui | manuel : « STARTTLS sur la connexion » : vraie ; le refus manque | S10 |
| R939 | `KESH_PUBLIC_BASE_URL` | aucun | une URL ; les `/` finaux sont retirés (`config.rs:1135-1138`) | absente avec le mot de passe oublié activé : **refus** | c / p oui / e commentaire / m oui | « base publique du lien de reset » vraie | S10 |
| R940 | `KESH_TEST_MODE` | `false` (`config.rs:894-899`) | `true` ou `1` | autre valeur : **refus** ; avec un `KESH_HOST` hors bouclage (`0.0.0.0` compris) : **refus** (`config.rs:902-904`) | c non / p non / e **absente exprès** (`.env.example:244-249`) / m oui | manuel : « bind loopback obligatoire » : vraie | S17 |
| R941 | `KESH_PAYPAL_<n>_ACCOUNT` | aucun | `n` de 1 à 9 ; le libellé du compte PayPal de Kesh | série incomplète, libellé en double, numéro hors de 1 à 9, gabarit `<…>` : **refus** (R1082) | c / p séries 1 à 3 / e séries 1 à 3 / m oui | vraie ; les séries 4 à 9 s'ajoutent à la main aussi au compose | S13 |
| R942 | `KESH_PAYPAL_<n>_CLIENT_ID` | aucun | texte (secret) | idem | c / p séries 1 à 3 / e idem / m oui | vraie | S13 |
| R943 | `KESH_PAYPAL_<n>_SECRET` | aucun | texte (secret) | idem | c / p séries 1 à 3 / e idem / m oui | vraie | S13 |
| R944 | `KESH_PAYPAL_BASE_URL` | `https://api-m.paypal.com` (`provider_env.rs:355`) | `https://…`, ou `http://` vers `127.0.0.1` ou `localhost` | **refus** « URL refusée : https, ou http vers 127.0.0.1 ou localhost seulement » (`provider_env.rs:576-578`) | c / p / e oui / m oui | vraie | S13 |
| R945 | `KESH_PAYPAL_PARALLEL` | `1` (`provider_env.rs:583-589`) | 1 à 6, chiffres seuls | **refus** « entier de 1 à 6 attendu » | c / p / e oui / m oui | vraie | S13 |
| R946 | `KESH_STRIPE_<n>_ACCOUNT` | aucun | `n` de 1 à 9 | série incomplète, double, hors de 1 à 9, gabarit : **refus** | c / p séries 1 à 3 / e idem / m oui | vraie | S14 |
| R947 | `KESH_STRIPE_<n>_KEY` | aucun | `rk_live_…` ou `rk_test_…` (secret) | `sk_…` : **refus** ; autre forme : **refus** (`stripe/mod.rs:100-103`) | c / p séries 1 à 3 / e idem / m oui | vraie | S14 |
| R948 | `KESH_STRIPE_BASE_URL` | `https://api.stripe.com` | idem PayPal | **refus** | c / p / e oui / m oui | vraie | S14 |
| R949 | `KESH_STRIPE_PARALLEL` | `1` | 1 à 6 | **refus** | c / p / e oui / m oui | vraie | S14 |

**Décompte des variables lues par le binaire** : 50 lignes (R900 à R949) = 41 variables à nom fixe (37 lues dans `config.rs`, `RUST_LOG` dans `logging.rs`, `KESH_STATIC_DIR` et
`KESH_LOCALES_DIR` dans `main.rs`, `KESH_PRODUCTION_RESET` dans `routes/onboarding.rs`) et 9 de familles (cinq PayPal, quatre Stripe). **Aucune variable du code ne manque au manuel actuel.** Deux y sont
**mal décrites** (R904, R906) ; douze y sont **incomplètes** (R901, R908, R915, R916, R918, R919, R922, R932, R933, R934, R937, R938).

## B. Variables du compose seul et variables des tests (R950 à R958)

| R | Variable | Qui la lit | Constat | Sort |
|---|---|---|---|---|
| R950 | `MARIADB_ROOT_PASSWORD` | le conteneur MariaDB de `docker-compose.yml`, seulement à la création de la base ; obligatoire (`:?`, `docker-compose.yml:12`) | vraie, au manuel (note) ; `prod.yml` ne la lit pas | S2, partie (c) |
| R951 | `MARIADB_PASSWORD` | idem (`docker-compose.yml:15, 66`) ; compose la DATABASE_URL | vraie | S2 |
| R952 | `MARIADB_DATABASE` | idem, défaut `kesh` (`docker-compose.yml:13`) | vraie | S2 |
| R953 | `MARIADB_USER` | idem, défaut `kesh` (`docker-compose.yml:14`) | vraie | S2 |
| R954 | `KESH_INBOX_HOST_DIR` | `docker-compose.yml:180`, montage `./inbox` par défaut ; **sans effet** avec `prod.yml` (montages fixes `prod.yml:192-208`) | vraie | S8 |
| R955 | `KESH_DOCUMENTS_HOST_DIR` | `docker-compose.yml:181`, idem | vraie | S8 |
| R956 | `KESH_LOG_HOST_DIR` | `docker-compose.yml:168`, idem | vraie | S8 |
| R957 | `KESH_TEST_INSTANT` | **aucun binaire servi** : `horloge.rs:1-9` interdit à `main.rs` de la lire (`tests/date_du_jour_garde.rs`) ; fixe l'heure d'un test | hors manuel (jamais lue en production) | retire de toute mention |
| R958 | `KESH_REFERENCES` | tests de capture du rendu (`kesh-qrbill/src/empreinte.rs:339-345`), jamais lue par le serveur | hors manuel | retire de toute mention |

Variables que lit une **dépendance** sans jeton dans le dépôt et qui n'entrent pas au manuel : `NO_COLOR` (couleurs de `tracing-subscriber`), `HTTPS_PROXY` et `NO_PROXY` (client HTTP ; règle déjà posée par la 77-17,
R018 de son inventaire), `TZ`. Angle mort assumé (garde `configuration_transmise`, § « Ce qu'elle n'établit PAS »).

## C. Les autres règles du chapitre (R960 à R1112)

### C1. Lire et poser la configuration (S1)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R960 | « Toute la configuration passe par des variables d'environnement, conformément à la philosophie Twelve-Factor App » (lien externe) | vraie ; nom de tiers et lien sans usage | `config.rs:635-1230` ; guide point 14 | retire le lien et le nom ; garde la phrase |
| R961 | Seules les variables listées sous `environment:` du service `kesh-api` atteignent Kesh ; Compose lit `.env` pour les `${…}` et ne le transmet pas | vraie | `docker-compose.yml:59-63`, `docker-compose.prod.yml:69-73` ; garde (T) | garde, S1 |
| R962 | Les compose listent toutes les variables, sauf `KESH_STATIC_DIR`, `KESH_LOCALES_DIR` et `KESH_TEST_MODE` | vraie, incomplète | recomptée au script de l'étape 0 (50 variables, 47 aux deux compose) ; **les séries PayPal et Stripe 4 à 9 n'y sont pas non plus** | garde, S1 ; ajoute les séries 4 à 9 |
| R963 | Une modification de `.env` s'applique par `docker compose up -d`, pas par `restart` | vraie | `docker-compose.yml:62-63`, `docker-compose.prod.yml:72-73` | garde, S1 (étape) |
| R964 | Une variable facultative que `.env` ne pose pas, ou laisse vide, prend son défaut, sans avertissement | vraie | `config.rs:1460-1467` ; compose `${NOM:-}` | garde, S1 |
| R965 | Exception sous Docker : `KESH_LOG_FILE_PATH` vide coupe le fichier ; absente laisse le défaut du compose ; hors Docker, vide et absente le coupent | vraie | `docker-compose.yml:99`, `docker-compose.prod.yml:121` (tiret sans deux-points) ; `.env.example` § Logs | garde, S7 (règle du journal) ; S1 y renvoie |
| R966 | Les espaces de tête et de fin d'une valeur sont ignorés | vraie | `config.rs:1460-1467` | garde, S1 |
| R967 | Une valeur qui contient `$` se met entre apostrophes simples, sinon Compose la tronque | vraie (comportement de Compose) ; reprise de `.env.example` | `.env.example:25-28` ; non rejouée ici | garde, S1 (partie c) ; épreuve à l'étape 0 |
| R968 | `$$` n'échappe que pour Compose ; `cargo run` lit `pa$$word` comme `pa` | vraie (Compose et `dotenvy`), non rejouée | comportement des deux outils ; la 77-17 renvoie ici pour « l'écriture d'une valeur » | une phrase si l'étape 0 la rejoue, sinon retire |
| R969 | `docker compose config` réaffiche tout `$` en `$$` | vraie (Compose) | comportement de Compose, non rejoué | retire (cas rare qui ne fausse rien : une phrase au plus) |
| R970 | Hors Docker, Kesh lit lui-même un fichier `.env`, cherché dans le dossier courant puis dans ses dossiers parents ; une variable déjà posée dans l'environnement l'emporte | manquante | `main.rs:55-60` (`dotenvy::dotenv()`, qui remonte les dossiers parents, « n'écrase pas les vars déjà définies ») ; `config.rs:636-637` | garde, S1 |
| R971 | « Une valeur hors borne ou invalide déclenche un warning au démarrage et retombe sur le défaut » | **fausse en partie** | vrai des bornes numériques (R902, R910 à R915, R922 à R924, R929 à R931, R934) ; **faux** de `KESH_COOKIE_SECURE`, `KESH_TEST_MODE`, `KESH_SMTP_TLS`, `KESH_FEATURE_FORGOT_PASSWORD` et des variables PayPal et Stripe, qui refusent le démarrage | corrige : le tableau de S3 distingue « avertit et prend le défaut » et « refuse » |
| R972 | « Les variables obligatoires font échouer le démarrage si absentes ou vides » | vraie | `config.rs:639-640, 715-716` | garde, S2 |
| R973 | Renvoi à `crates/kesh-api/src/config.rs` et `main.rs` comme référence | renvoi mort (fichiers du dépôt de développement, absents d'une installation) | — | retire |

### C2. Les deux variables obligatoires (S2)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R974 | Le mot de passe de la base se génère en hexadécimal (`openssl rand -hex 32`) : une sortie base64 peut contenir `/`, `?` ou `#`, qui tronquent l'URL | manquante au chapitre (écrite à `.env.example:54-58`) ; la 77-17 renvoie ici | `config.rs:1510-1518` (« mot de passe contenant `/`, `?` ou `#` non encodés : l'autorité est tronquée ») | garde, S2 |
| R975 | Un mot de passe de base publié par Kesh (`kesh_dev`, `kesh_dev_root`) ou un gabarit `<…>` : Kesh avertit, démarre | manquante | `config.rs:1486, 1535-1545` ; l'avertissement n'empêche jamais le démarrage (`config.rs:1531-1534`) | garde, S2 (c) |
| R976 | Base injoignable : Kesh écrit « Base de données indisponible au démarrage… Arrêt » et s'arrête ; MariaDB refuse l'identifiant (1045) : un indice rappelle que `MARIADB_PASSWORD` n'est lu qu'à la création | manquante | `main.rs:112-135` ; `config.rs:1550-1571` ; délai de connexion 10 s (`config.rs:707`) | garde, S2 (c) |
| R977 | `KESH_JWT_SECRET` : 32 octets au moins ; générer par `openssl rand -hex 32` ; les espaces de bord ne comptent pas | vraie | `config.rs:715-737` | garde, S2 |
| R978 | Rejeté s'il contient `change-me` ou `GENERATE_ME` (sans casse) ou s'il est entre chevrons | vraie | `config.rs:726-731, 1592-1599` | garde, S2 (c) |
| R979 | `MARIADB_ROOT_PASSWORD`, `MARIADB_USER`, `MARIADB_PASSWORD`, `MARIADB_DATABASE` ne sont pas lues par Kesh : elles configurent le conteneur MariaDB, qui en compose `DATABASE_URL` | vraie | `docker-compose.yml:7-15, 66` | garde, S2 |
| R980 | Les deux mots de passe sont obligatoires pour Compose, et lus par MariaDB seulement à la création de la base ; `docker-compose.prod.yml` ne les lit pas (`DATABASE_URL` vient de `.env`) | vraie | `docker-compose.yml:8-15` ; `docker-compose.prod.yml:76` | garde, S2 (c) ; renvoi `sec:mariadb-mdp` |

### C3. Quand Kesh refuse de démarrer (S3)

Messages relevés à `ConfigError::fmt` (`config.rs:109-171`) ; chacun s'écrit mot pour mot au chapitre.

| R | Affirmation | Classe | Preuve | Sort |
|---|---|---|---|---|
| R981 | Une erreur de configuration s'écrit au journal (« Erreur de configuration: … ») et arrête Kesh avec le code 1 ; Docker le relance (`restart: unless-stopped`) | manquante | `main.rs:94-100` ; `docker-compose.yml:51`, `docker-compose.prod.yml:64` | garde, S3 (a) ; lecture : `docker compose logs kesh-api` |
| R982 | `DATABASE_URL` absente ou vide : « Variable d'environnement manquante: DATABASE_URL » **hors Docker et avec `docker-compose.prod.yml`** (`${DATABASE_URL}` vide) ; avec `docker-compose.yml`, c'est Compose qui refuse avant Kesh si `MARIADB_PASSWORD` manque (`:?`, `docker-compose.yml:66`). `KESH_JWT_SECRET` absente ou vide : même message **hors Docker et avec `prod.yml`** ; avec `docker-compose.yml`, un secret absent prend le défaut `change-me-…` et Kesh refuse « contient un placeholder » (R984), **jamais** « manquante » | manquante (le message et ses trois cas) | `config.rs:109-113, 639-640, 715-716` ; `docker-compose.yml:66, 78` ; `docker-compose.prod.yml:76, 92` | garde, S3 : le tableau distingue `docker-compose.yml`, `docker-compose.prod.yml` et hors Docker |
| R983 | Secret trop court, message complet : « KESH_JWT_SECRET trop court : N bytes, minimum 32. Générer un secret via : openssl rand -hex 32 » | manquante | `config.rs:114-121` | garde, S3 |
| R984 | Secret de gabarit, message complet : « KESH_JWT_SECRET contient un placeholder ('change-me', 'GENERATE_ME', ou valeur entre chevrons <…>). Générer un vrai secret via : openssl rand -hex 32 » ; c'est le message que reçoit une installation `docker-compose.yml` dont `.env` ne pose pas `KESH_JWT_SECRET` | manquante | `config.rs:121-128` ; `docker-compose.yml:78` | garde, S3 |
| R985 | Mot de passe administrateur de gabarit, message complet : « KESH_ADMIN_PASSWORD est un placeholder ('changeme', contient 'GENERATE_ME' — sans égard à la casse —, ou valeur entre chevrons <…>). Choisir un vrai mot de passe (≥ 12 caractères), ou retirer la ligne de .env pour créer l'administrateur à l'écran /setup. » | manquante | `config.rs:129-136` | garde, S3 |
| R986 | Mot de passe administrateur trop court : « KESH_ADMIN_PASSWORD trop court : N chars, minimum 12. ». `EmptyAdminPassword` (« … vide ou composé uniquement de whitespace ») **n'est jamais construit** : une valeur vide vaut absente (`env_nonempty`) ; son message ne s'écrit pas | manquante | `config.rs:137-143` ; `grep -n EmptyAdminPassword` (définition et `Display` seulement) | garde, S3 |
| R987 | `KESH_COOKIE_SECURE` illisible, message complet : « KESH_COOKIE_SECURE='<valeur>' non reconnu — valeurs acceptées : 'true'/'1' (cookies Secure activés, HTTPS requis client-side — défaut) ou 'false'/'0' (cookies sans Secure, HTTP-only LAN strict — ⚠️ cookies sniffables, ne jamais activer en prod Internet sans HTTPS). » | manquante | `config.rs:144-153` | garde, S3 ; le glyphe « ⚠️ » est à éprouver à l'étape 0 (LaTeX), sinon écrit « Attention : » |
| R988 | `KESH_SMTP_TLS` ou `KESH_FEATURE_FORGOT_PASSWORD` illisible, message complet : « <nom>='<valeur>' non reconnu — valeurs acceptées : 'true'/'1' (actif), 'false'/'0' (inactif), ou vide/absente (défaut). 'True', 'yes', 'on', etc. sont refusés pour éviter les ambiguïtés. » | manquante | `config.rs:154-162` | garde, S3 |
| R989 | `KESH_TEST_MODE` illisible : « KESH_TEST_MODE='<valeur>' non reconnu — valeurs acceptées : 'true', '1' (actif), ou vide/absente (inactif). 'True', 'TRUE', 'yes', 'on', etc. sont explicitement refusés pour éviter les ambiguïtés de configuration. » ; posée avec un hôte hors bouclage : « KESH_TEST_MODE=true incompatible avec KESH_HOST='<hôte>' — l'endpoint /api/v1/_test/* ne doit jamais être exposé publiquement. Utiliser KESH_HOST=127.0.0.1 (ou ::1, localhost). 0.0.0.0 est rejeté (Docker -p expose au réseau hôte). » | manquante | `config.rs:98-120` | garde, S3 ; la variable elle-même, S17 |
| R990 | Mot de passe oublié activé et configuration incomplète, message complet : « KESH_FEATURE_FORGOT_PASSWORD=true mais la configuration SMTP/recovery est incomplète : <détail>. Renseigner toutes les vars (KESH_SMTP_HOST, KESH_SMTP_USER, KESH_SMTP_PASSWORD, KESH_SMTP_FROM, KESH_PUBLIC_BASE_URL) ou désactiver le recovery par email (KESH_FEATURE_FORGOT_PASSWORD=false ; le break-glass KESH_ADMIN_USERNAME/KESH_ADMIN_PASSWORD reste disponible). » ; le détail liste les variables absentes, ou nomme `KESH_SMTP_FROM` invalide, ou `KESH_SMTP_HOST` avec un port | doublon (déjà écrit : premier-demarrage.tex:71) | `config.rs:164-172, 1181-1220` | garde, S10 (c) ; S3 renvoie ; **renvoi pour l'explication** (77-19) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R991 | Une variable PayPal ou Stripe refusée : « <variable> refusée : <motif>. » ; le message nomme la variable, jamais sa valeur | vraie | `config.rs:163-165` ; `provider_env.rs:493-590` | garde, S13 et S14 ; S3 renvoie |
| R992 | Une variable numérique hors borne, ou qui n'est pas un nombre, n'arrête pas Kesh : avertissement, valeur par défaut | manquante, ou fausse (R971) | `config.rs:740-1093` | garde, S3 (a) |

### C4. Réseau, port et cookies de session (S4)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R993 | `KESH_HOST` : `127.0.0.1` par défaut, `0.0.0.0` en Docker, « reverse proxy en frontal » | doublon (déjà écrit : prerequis-systeme.tex:157) | `config.rs:669` ; `docker-compose.yml:70` ; `docker-compose.prod.yml:81` (valeur fixe) | garde, S4 ; la valeur fixe de `prod.yml` s'écrit ; **renvoi pour l'explication** (77-17) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R994 | Avec `docker-compose.prod.yml`, `KESH_HOST` du `.env` est sans effet | manquante | `docker-compose.prod.yml:81` | garde, S4 (c) |
| R995 | `KESH_PORT` : 0 ou invalide → 80 | vraie | `config.rs:648-667` | garde, S4 |
| R996 | Changer `KESH_PORT` ne change pas la publication du port du compose ; le contrôle de santé de Docker interroge le port 80 | vraie (déjà écrite) | `docker-compose.yml:163, 195`, `docker-compose.prod.yml:186, 212` ; `sec:changer-port` (77-17) | renvoi, S4 |
| R997 | Hors Docker, un port inférieur à 1024 exige root sous Linux | doublon | `.env.example:82-87` ; déjà `prerequis-systeme.tex` (77-17, R014) | renvoi, S4 |
| R998 | `KESH_COOKIE_SECURE` : `false` seulement en réseau local en HTTP strict ; `true` exige HTTPS | doublon (déjà écrit : installation.tex:279) | `config.rs:1101-1122` | garde, S4 ; **renvoi pour l'explication** (77-17) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R999 | Valeurs de `KESH_COOKIE_SECURE` : `true`, `1`, `false`, `0` ; une autre valeur refuse le démarrage | doublon (déjà écrit : premier-demarrage.tex:457) | `config.rs:1101-1106` | garde, S4 (c) ; **renvoi pour l'explication** (77-19) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R1000 | Avec `false`, Kesh avertit au démarrage que les cookies de session sont sans `Secure` | manquante | `config.rs:1111-1119` | garde, S4 (c) |
| R1001 | `KESH_LANG` : langue de l'installation ; `fr`, `de`, `it`, `en` ; une autre valeur donne `fr` avec un avertissement | vraie, incomplète | `kesh-i18n/src/lib.rs:49-62` | garde, S4 |

### C5. Le compte administrateur par l'environnement (S5)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1002 | « Admin bootstrap (base vide) ou recovery break-glass. Vide → onboarding `/setup` » | vraie, imprécise | `auth/bootstrap.rs:19-27` (matrice) ; le compte ne naît de l'environnement que si **les deux** variables sont posées | garde corrigée, S5 |
| R1003 | Base sans utilisateur, deux variables posées : Kesh crée l'administrateur | vraie | `bootstrap.rs:129-190` (cas 2) | garde, S5 (a) ; la procédure complète : chapitre *Premier démarrage* (77-19) |
| R1004 | Base avec utilisateurs, deux variables posées, mot de passe **différent** de l'enregistré : Kesh **remplace** le mot de passe de l'utilisateur de ce nom, révoque ses jetons de session et écrit `admin_break_glass_reset` au journal d'audit | manquante au chapitre (écrite à `.env.example:110-115`) | `bootstrap.rs:300-380` (cas 5) | garde, S5 (c) |
| R1005 | Mot de passe identique : rien ne change, avertissement « retirer les vars » ; nom inconnu : rien, avertissement | manquante | `bootstrap.rs:279-299` (cas 4 et 6) | garde, S5 (c) |
| R1006 | Retirer les deux variables du `.env` après usage | vraie | `bootstrap.rs:296, 372-375` (messages) | garde, S5 (b) |
| R1007 | `KESH_ADMIN_PASSWORD` : 12 caractères au moins, pas `changeme`, pas de gabarit ; ces contrôles ne valent que si la variable est posée | vraie | `config.rs:690-707` | garde, S5 (c) |
| R1008 | Le défaut `admin` de `KESH_ADMIN_USERNAME` dans les compose ; sans `KESH_ADMIN_PASSWORD`, aucun compte n'est créé | doublon (déjà écrit : installation.tex:234) | `docker-compose.yml:74-75`, `docker-compose.prod.yml:86-87` ; `bootstrap.rs:96-104` (`has_admin_env`) | garde corrigée, S5 ; **renvoi pour l'explication** (77-17) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |

### C6. Session, tentatives de connexion et mots de passe (S6)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1009 | `KESH_JWT_EXPIRY_MINUTES` : durée du jeton d'accès, rythme des renouvellements, ne fixe pas la fin de session | vraie | `config.rs:740-761` ; la durée d'inactivité vit en base (`sec:duree-inactivite`) | garde, S6 |
| R1010 | `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` : durée de vie du cookie de renouvellement, reposé à chaque renouvellement ; aucune durée absolue | vraie | `config.rs:763-790` | garde, S6 |
| R1011 | Rate limit : fenêtre, essais par IP, durée de blocage, et leurs bornes | doublon (déjà écrit : installation.tex:311 (mise en garde du proxy : tous les utilisateurs ont la même adresse ; la ligne omet cette mise en garde, à renvoyer)) | `config.rs:792-856` | garde, S6 ; la table des bornes ; **renvoi pour l'explication** (77-17) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R1012 | Le limiteur de la récupération de mot de passe est fixe : 5 essais, 15 minutes, 30 minutes ; il ne se règle pas | doublon (déjà écrit : installation.tex:312 et premier-demarrage.tex:114, 139) | `lib.rs:238-244` (`build_recovery_rate_limiter`) | garde, S6 (c) ; **renvoi pour l'explication** (77-17) ; la ligne de table de la variable (nom, défaut, bornes) **reste** au chapitre |
| R1013 | `KESH_PASSWORD_MIN_LENGTH` : s'applique à la création d'un utilisateur, au changement et à la réinitialisation, et à l'écran `/setup` | vraie (portée omise) | `routes/users.rs:197, 462` ; `routes/auth.rs:659, 1259` ; `routes/setup.rs:108` | garde, S6 |
| R1014 | « Depuis la 0.17.3, l'ancienne variable de durée d'inactivité n'est plus lue » ; « si vous aviez posé `KESH_JWT_EXPIRY_MINUTES=480` pour contourner #876, retirez-le » | périmée (mention de version, numéro d'issue) | `config.rs:775-780` (commentaire) ; guide point 13 | retire du corps ; entrée d'annexe (F9 de la fiche) ; renvoi à `sec:duree-inactivite` |

### C7. Le journal (S7)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1015 | `RUST_LOG` : niveau ou directives ; le SQL (`sqlx`) reste à `warn` même en `debug`, sauf directive explicite sur `sqlx` | vraie | `logging.rs:96-120` | garde, S7 |
| R1016 | Avec `RUST_LOG=debug,sqlx=debug`, le SQL entre au journal avec ses valeurs | manquante (écrite à `.env.example`) | `logging.rs:96-103` | garde, S7 (c), avec la mise en garde |
| R1017 | `KESH_LOG_FILE_PATH` : dossier, préfixe et suffixe ; la rotation `daily` ou `hourly` insère la date entre le préfixe et le suffixe ; `never` laisse le nom ; sans suffixe, le nom reçoit la date seule | vraie | `logging.rs:27-52, 75-93` ; `config.rs:1360-1368` | garde, S7 |
| R1018 | `KESH_LOG_FILE_ROTATION` : `daily`, `hourly`, `never` ; valeur inconnue : `daily` | vraie | `config.rs:1303-1311` | garde, S7 |
| R1019 | `KESH_LOG_FILE_MAX_FILES` : 7 par défaut ; ignorée avec `never` ; 0 ou illisible : 7 | vraie | `config.rs:1341-1356` ; `logging.rs:79-85` | garde, S7 |
| R1020 | `KESH_LOG_FILE_FORMAT` : `pretty` ou `json` ; autre valeur : `pretty` | vraie | `config.rs:1326-1337` | garde, S7 |
| R1021 | Avec les compose fournis, le fichier est actif par défaut, dans `./log` de l'hôte | vraie ; doublon de la 77-23 (R001) | `docker-compose.yml:99, 168` ; `docker-compose.prod.yml:121, 192` | renvoi |
| R1022 | Chemin terminé par `/`, ou dossier impossible à ouvrir : Kesh démarre sans fichier et écrit l'erreur sur la sortie d'erreur | manquante | `logging.rs:23-35, 150-153` | garde, S7 (c) |
| R1023 | Le conteneur tourne en `root` ; `./log` appartient à `root:root` ; lecture : `sudo tail -F ./log/kesh.$(date -u +%F).log` ; `-F` attend le fichier d'un nouveau jour | vraie ; **doublon** de la 77-23 (R006) | `Dockerfile` (aucun `USER`) ; `monitoring-et-logs.tex` | renvoi |
| R1024 | Hyper Backup, qui tourne en root, sauvegarde `./log` sans problème | vraie sur DSM, non éprouvée par Kesh ; nom d'un produit déjà admis dans le chapitre de la sauvegarde | `docker-compose.prod.yml:113-117` (commentaire) | retire du chapitre (la 77-20 écrit la sauvegarde) |
| R1025 | Tableau des quatre variables du journal, répété deux fois (`sec:env-vars` et `sec:logs-fichier`) | doublon interne | `configuration.tex:89-100, 317-326` | un seul tableau, S7 |
| R1026 | Désactiver le fichier : `KESH_LOG_FILE_PATH=` vide dans `.env` | vraie | `docker-compose.yml:94-99` | garde, S7 (b) |

### C8. Les dossiers de Kesh et les limites (S8, S9)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1027 | `KESH_DOCUMENTS_DIR` : archive des documents fournisseur importés et des PDF des factures émises (`{sha256}.{ext}`), hors de la base ; à sauvegarder | vraie | `config.rs:1015-1018` ; `document_storage.rs` | garde, S8 ; renvoi `sec:pdf-factures-sauvegarde` |
| R1028 | `KESH_INBOX_DIR` : dossier scruté à l'import | vraie | `config.rs:1020-1022` | garde, S8 |
| R1029 | `KESH_ADMIN_BACKUP_DIR` : sauvegarde de sécurité d'avant import, sauvegardes automatiques (`auto/`), sauvegardes d'avant mise à jour (`pre-upgrade/`), temporaires de l'export et de l'import ; monté sur `./backup` | vraie | `config.rs:262-278` ; `auto_backup.rs:59` ; `pre_upgrade_backup.rs:58` ; `docker-compose.yml:191` | garde, S8 ; renvoi chapitre de la sauvegarde |
| R1030 | Hors Docker, `KESH_ADMIN_BACKUP_DIR` doit être un dossier inscriptible, sinon tout import et tout export sont refusés ; si la sauvegarde d'avant mise à jour est refusée (dossier `pre-upgrade/` non créable, espace insuffisant, lecture ou écriture en échec), Kesh **s'arrête avant les migrations** (`message_de_refus`, code 1) | vraie | `.env.example:88-91` ; `config.rs:272-276` ; `main.rs:198-216` | garde, S8 (c) |
| R1031 | Sous Docker, tout dossier de données hors des montages est effacé à la recréation du conteneur (non au redémarrage) : laisser les trois variables à leur défaut ; hors Docker, pas de `/tmp` | vraie (corrigée P1 : recréation, non redémarrage) | `config.rs:1015-1022` (commentaires) | garde, S8 (c) |
| R1032 | `./backup` est monté sur `/data/backup` par les deux compose, sans variable d'hôte | vraie | `docker-compose.yml:191` ; `docker-compose.prod.yml:208` | garde, S8 |
| R1033 | « (une version configurable est suivie par l'issue #558) » | numéro d'issue | guide point 13 | retire le numéro, garde la limite |
| R1034 | `KESH_BANK_IMPORT_MAX_MB` : taille maximale d'un fichier d'import bancaire, PayPal, Wise ou Stripe ; 10 par défaut ; 1 à 100 | vraie, portée incomplète | `lib.rs:1003-1046` | garde, S9 |
| R1035 | `KESH_ADMIN_EXPORT_INMEM_MB` : plafond en mémoire de l'export ; au-delà, l'archive déborde dans un temporaire de `KESH_ADMIN_BACKUP_DIR` ; 50 ; 1 à 2048 ; avertissement au-delà de 500 | vraie | `config.rs:940-971` ; `routes/admin.rs:71` | garde, S9 |
| R1036 | `KESH_ADMIN_IMPORT_MAX_MB` : taille maximale du `.keshbackup` à l'import ; 2048 ; 1 à 10240 ; à relever avec le proxy | vraie | `config.rs:973-1002` ; `lib.rs:402-408` | garde, S9 |

### C9. Les documents à traiter (S11)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1037 | Kesh importe les documents fournisseur (PDF, PNG, JPEG) du dossier, cherche un code QR côté serveur, place chaque document dans la liste *Documents à traiter* | vraie | `inbox_import.rs:1-35` | garde, S11 (a) |
| R1038 | Tout document entre, avec ou sans QR ; sans QR lisible, l'IBAN et la référence se saisissent à la main | vraie ; mention de version (« depuis la 0.14.0 ») | `inbox_import.rs:83` (`qrError`) | garde, S11 ; mention retirée |
| R1039 | Refusés (sous-dossier `failed/`) : type hors PDF, PNG ou JPEG ou contenu qui ne correspond pas à l'extension ; image illisible ; fichier trop gros ; lien symbolique ; doublon ; erreur de lecture ; **un fichier encore en cours d'écriture** (taille ou date changée pendant le délai de stabilité) n'est **pas** refusé : laissé en place, signalé « en cours d'écriture — ignoré ce tour, relancez l'import » (R1111) | vraie | `inbox_import.rs:18-22, 453-470` | garde, S11 (c) |
| R1040 | Le rapport nomme chaque fichier ; pour un doublon, le document déjà importé | vraie ; mention de version (« depuis la 0.17.6 ») | `inbox_import.rs:29-32, 246-264` | garde, S11 (c), version retirée |
| R1041 | À l'import réussi, le fichier d'origine est supprimé de l'inbox ; la copie archivée fait foi | vraie | `inbox_import.rs:1-8` ; `.env.example` | garde, S11 (c) |
| R1042 | Les fichiers en échec vont dans `failed/`, renommés `{nom}_{8 caractères}.{ext}` ; Kesh ne vide jamais ce sous-dossier ; il n'est pas dans le `.keshbackup` | vraie | `inbox_import.rs:29, 374-376` (`move_to_failed`) | garde, S11 (c) |
| R1043 | Un lien symbolique est refusé ; les dossiers du compose peuvent être des liens (DSM) : Kesh canonicalise ses propres dossiers au démarrage de l'import | vraie | `inbox_import.rs:354-358, 453-457` | garde, S11 (c) |
| R1044 | Deux imports à la fois : le second reçoit « Un import est déjà en cours » (409) | vraie | `inbox_import.rs:322-332` | garde, S11 (c) |
| R1045 | L'import d'un dossier est **une seule requête** ; l'écran l'attend jusqu'à 300 s ; l'exemple nginx attend aussi 300 s | vraie | `imported-supplier-invoices.api.ts:33` ; `installation.tex:352` | garde, S11 (c) ; renvoi `sec:reverse-proxy` |
| R1046 | Si la requête est abandonnée, l'import s'arrête au fichier en cours ; les documents déjà traités sont dans la liste ; les autres restent dans le dossier | vraie | `inbox_import.rs:106-125` ; le verrou se libère à la fermeture de la connexion | garde, S11 (c) |
| R1047 | Fichiers par passage : au-delà de `KESH_INBOX_MAX_FILES_PER_RUN`, le rapport en dit le nombre ignoré (`truncatedAt`) ; les autres se traitent au passage suivant | vraie | `inbox_import.rs:23` (`truncatedAt`) | garde, S11 (c) |
| R1048 | `KESH_INBOX_MAX_PDF_PAGES` : pages rendues par PDF pour chercher le QR ; 20 ; 1 à 500 ; un document sans QR lisible coûte **deux rendus** par page : 72 dpi, puis la plus haute résolution que permet la borne de 2000 pixels par côté, 300 dpi au plus | vraie | `qr_decode.rs:66, 100-123, 155` | garde, S11 (c) |
| R1049 | Un seul document de quelques dizaines de pages scannées peut dépasser le délai de l'écran | vraie par construction (R1045, R1048), non mesurée | — | une phrase de prudence |
| R1050 | La bibliothèque de rendu des PDF (pdfium) n'est pas isolée : un PDF gravement malformé peut faire planter le processus ; le conteneur redémarre ; limitez l'inbox aux fichiers de confiance | vraie (limite connue) | `qr_decode.rs` (pdfium natif) ; `restart: unless-stopped` | garde, S11 (c), sans le nom de la bibliothèque si le glossaire l'exige |
| R1051 | Sur Synology, monter un dossier partagé sur `./inbox` pour y glisser les factures par File Station | vraie (usage du NAS) | `docker-compose.prod.yml:195-197` | garde, S11 (b) |
| R1052 | « Rapport » : l'import est lancé à la demande depuis l'écran ; aucun balayage automatique du dossier | vraie | `.env.example` (« se lance à la demande ») ; `routes/imported_supplier_invoices.rs` | garde, S11 (a) |

### C10. Les e-mails sortants (S10)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1053 | Deux fonctions indépendantes : l'envoi des factures et des rappels par e-mail, et la récupération du mot de passe | vraie ; mention de version (« v0.6 ») | `main.rs:384-455` ; `config.rs:306-312` | garde, S10 (a) |
| R1054 | L'envoi s'active dès que `KESH_SMTP_HOST`, `_USER`, `_PASSWORD`, `_FROM` sont posées (adresse valide) ; sinon le bouton est grisé, jamais un refus de démarrage | vraie | `config.rs:365-378` ; `/health` (`smtpConfigured`, `health.rs:34, 43`) ; 412 `SMTP_NOT_CONFIGURED` | garde, S10 |
| R1055 | La récupération du mot de passe exige en plus `KESH_FEATURE_FORGOT_PASSWORD=true` et `KESH_PUBLIC_BASE_URL` ; le flag actif rend la configuration complète obligatoire | vraie | `config.rs:1164-1220` | garde, S10 (c) |
| R1056 | Le lien de réinitialisation vaut 30 minutes, un seul usage | vraie | `mail/mod.rs:36` (30 min) ; `.env.example` (usage unique) | garde, S10 (c) |
| R1057 | `KESH_SMTP_TLS=false` : les identifiants SMTP et le lien secret passent en clair ; réservé à un relais de confiance | vraie | `main.rs:420-426` (avertissement) | garde, S10 (c) |
| R1058 | Tout envoi qui dure plus de **45 secondes** est abandonné et annoncé en échec ; l'e-mail peut être parti ; vérifier avant de renvoyer | vraie | `mail/echeance.rs:27` | garde, S10 (c) |
| R1059 | Un envoi par lot de rappels s'arrête au bout de **60 secondes** ou à la première échéance atteinte ; le reste n'est pas tenté | vraie | `mail/echeance.rs:31` | garde, S10 (c) |
| R1060 | La réponse d'un lot peut durer environ 105 secondes : un proxy inversé attend au moins autant ; le délai du portail de DSM n'est pas documenté | vraie (45 + 60) ; délai de DSM : limite d'un produit tiers | `mail/echeance.rs:27-31` | garde, S10 (c) |
| R1061 | Port 587 avec STARTTLS ; SMTP sans chiffrement avec `KESH_SMTP_TLS=false` ; **le TLS implicite du port 465 n'est pas pris en charge** | manquante, déduite du transport (`starttls_relay` ou `builder_dangerous`) | `mail/smtp.rs:53-62` | **à confirmer à l'étape 0** (épreuve sur un faux serveur) avant de l'écrire ; sinon non écrite |
| R1062 | `KESH_SMTP_PASSWORD` : jamais journalisé ; valeur avec `$` entre apostrophes simples | vraie | `config.rs:344-348` ; R967 | garde, S10 ; renvoi S1 |

### C11. Sortir d'une démonstration (S12)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1063 | `KESH_PRODUCTION_RESET` autorise la réinitialisation d'une démonstration au-delà de l'étape 2 : donc **toute** sortie de la démonstration (qui est à l'étape 3) | vraie | `routes/onboarding.rs:310-313, 324` | garde, S12 |
| R1064 | Une installation de production n'est jamais réinitialisée au-delà de l'étape 2, drapeau posé ou non | vraie | `routes/onboarding.rs:310-313` (`kesh_seed::reset_demo`) | garde, S12 (c) |
| R1065 | Poser la variable le temps de la réinitialisation, la retirer ensuite ; chaque fois `docker compose up -d` | vraie | `.env.example:252-257` | garde, S12 (b) |
| R1066 | La réinitialisation vide **toutes** les données de la société | vraie | `routes/onboarding.rs:299-301` | garde, S12 (c) |
| R1067 | La réinitialisation **conserve** les utilisateurs et les clés d'API | manquante | `.env.example:254-257` ; `routes/onboarding.rs:299-303` (rattache les principaux orphelins) | garde, S12 (c) |
| R1068 | Valeurs : `1`, `true`, `yes`, `on`, sans casse ; toute autre valeur est refusée | vraie | `routes/onboarding.rs:82-87` | garde, S12 (c) |
| R1069 | La route est réservée aux administrateurs, refusée aux clés d'API | manquante | `routes/onboarding.rs:318-319` (« inaccessible aux jetons d'API ») | garde, S12 (c) |

### C12. PayPal (S13)

| R | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1070 | Sans identifiants, le bouton *Télécharger depuis PayPal* n'apparaît pas ; la page affiche « Téléchargement depuis PayPal non configuré pour ce compte » | vraie | `frontend/…/reconciliation/paypal/+page.svelte:173` ; `messages.ftl:2295` | garde, S13 (a) |
| R1071 | Il faut une application PayPal de type **Live** (une application *Sandbox* ne lit que le bac à sable), avec la seule fonction de recherche des transactions | vraie du côté de Kesh ; noms d'écran chez PayPal non vérifiés | `provider_env.rs:165-171` | garde, S13 (b), avec une phrase de prudence |
| R1072 | « À vérifier dans l'interface de PayPal, non confirmé par Kesh » : nom de la fonction, conditions d'accès, hôte réel testé | promesse non vérifiable | aucune épreuve dans le dépôt | retire l'encadré ; une phrase : « Kesh ne connaît pas les écrans de PayPal » |
| R1073 | Si PayPal refuse : `PROVIDER_PERMISSION_DENIED` (fonction manquante) ou `PROVIDER_AUTH_FAILED` (identifiants refusés) ; rien n'est écrit | vraie | `errors.rs:1163-1167, 4391` ; tâche sans écriture | garde, S13 (c) |
| R1074 | L'application ne fait jamais qu'une lecture : jeton et pages de transactions ; aucun paiement, remboursement ni modification | vraie | `paypal_api/` (requêtes en lecture) | garde, S13 (c) |
| R1075 | Le libellé est identique à celui des comptes bancaires de Kesh ; la casse et les accents ne comptent pas (la phrase « deux sociétés … même compte » de S14 est retirée : une installation, une société) | vraie | `provider_env.rs:45-52` (`account_label_key`) | garde, S13 (c) |
| R1076 | `KESH_PAYPAL_BASE_URL` : `https://api-m.sandbox.paypal.com` pour un essai ; la page signale « bac à sable » ; seul `https` est admis (`http` vers `127.0.0.1` ou `localhost` pour les tests) | vraie | `provider_env.rs:476-499` ; `messages.ftl:2294` | garde, S13 |
| R1077 | `KESH_PAYPAL_PARALLEL` : 1 par défaut, 6 au plus ; au-delà, PayPal limite le débit ; Kesh fait une pause et reprend la même requête, six essais au plus | vraie | `provider_download.rs:237, 243-251` | garde, S13 (c) |
| R1078 | Les compose transmettent les séries 1 à 3 ; au-delà, ajouter les lignes aussi sous `environment:` du compose | vraie | `docker-compose.yml:141-151` ; `provider_env.rs:77-79` (`SERIES_IN_TEMPLATES`) | garde, S13 (b) |
| R1079 | Les identifiants ne sont ni en base, ni dans la sauvegarde, ni dans un journal, une réponse de l'API ou une trace d'audit ; après une restauration sur un autre serveur, les reposer | vraie | `provider_env.rs:7-12, 20-22` | garde, S13 (c) |
| R1080 | Les routes du téléchargement sont réservées aux sessions : une clé d'API reçoit `403 API_KEY_OPERATION_FORBIDDEN` ; elles sont ouvertes au Comptable et à l'Administrateur | vraie | `paypal_downloads.rs:13` ; `stripe_downloads.rs:101-102` ; `lib.rs:1046-1048` | garde, S13 (c) |
| R1081 | Rotation : changer le secret chez PayPal, puis `KESH_PAYPAL_<n>_SECRET`, puis redémarrer ; un téléchargement lancé entre les deux échoue en `PROVIDER_AUTH_FAILED` sans rien écrire | vraie | `provider_env.rs:15-17` ; R1073 | garde, S13 (b) |
| R1082 | Refus de démarrage : « série incomplète : variable absente ou vide », « libellé déjà porté par une autre série », « numéro de série hors de 1 à 9 », « champ inconnu », « valeur de gabarit <…> », « URL refusée… », « entier de 1 à 6 attendu » | vraie | `provider_env.rs:493-590` | garde, S13 (c), tableau `keshrefus` |

### C13. Stripe, MariaDB à la main et société (S14 à S16)

| N | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1083 | Une clé **restreinte** en lecture par compte Stripe : droit *Lecture* sur les versements et les transactions de solde, *Aucun* sur le reste ; `rk_live_…` (réel) ou `rk_test_…` (essai) | vraie du côté de Kesh ; noms d'écran chez Stripe non vérifiés | `stripe/mod.rs:100-103, 151-163` | garde, S14 ; prudence sur les noms d'écran |
| R1084 | Une clé secrète `sk_…` **refuse le démarrage** | vraie | `stripe/mod.rs:100` | garde, S14 (c) |
| R1085 | Le mode se lit à la clé, non à l'hôte : une clé `rk_test_` fait montrer « bac à sable » | vraie | `stripe/mod.rs:151-163` | garde, S14 (c) |
| R1086 | Kesh n'envoie que des requêtes `GET` : la liste des versements payés de la période, puis les transactions de solde de chaque versement automatique | vraie | `stripe/mod.rs`, `stripe/rows.rs` | garde, S14 (c) |
| R1087 | Les tâches de téléchargement vivent en mémoire : perdues au redémarrage ; rien n'est écrit avant la fin ; relancer la même période est sans risque | vraie | `provider_download.rs:17` | garde, S14 (c) ; vaut aussi pour PayPal (S13) |
| R1088 | Refus propres à Stripe : « clé secrète refusée : utilisez une clé restreinte en lecture (rk_live_… ou rk_test_…) » ; « clé restreinte attendue : préfixe rk_live_ ou rk_test_, suivi de lettres, chiffres ou _ » | vraie | `stripe/mod.rs:100-103` | garde, S14 (c) |
| R1089 | Droit manquant : `PROVIDER_PERMISSION_DENIED` ou `PROVIDER_API_ERROR` ; clé refusée : `PROVIDER_AUTH_FAILED` ; vérifier d'abord les droits de la clé | vraie (les codes) ; le statut que Stripe rend n'est pas éprouvé | `errors.rs:1163-1194` | garde les codes ; retire l'avertissement « non confirmé » |
| R1090 | « Configuration MariaDB, paramètres recommandés » : `character-set-server`, `collation-server`, `transaction-isolation`, mode SQL strict, `innodb_buffer_pool_size`, `innodb_log_file_size`, journal des requêtes lentes, journal binaire, `expire_logs_days` | **promesse non éprouvée** pour les réglages de performance, le journal lent et le binlog : aucun test de Kesh ne les pose ni ne les exige. **Le mode SQL strict, lui, vient du serveur** : `create_pool` (`kesh-db/src/pool.rs:31-50`, qui pose `sql_mode` par connexion) n'a **aucun appelant de production** (#669) ; `main.rs:111` construit le pool par `avec_remise_a_zero_de_session` sans `after_connect` | retire les réglages de performance, le journal lent et le binlog ; **garde le mode strict de MariaDB, actif par défaut, et le niveau d'isolation par défaut (REPEATABLE READ), dont le code dépend** (`kesh-db/src/repositories/onboarding.rs:39`, `opening_complement.rs:33, 482`), et `utf8mb4` / `utf8mb4_unicode_ci` (migrations, `20260404000001_initial_schema.sql:22`) : Q1 |
| R1091 | « Kesh protège ses opérations critiques par des verrous de ligne et des verrous nommés, et relance une opération interrompue par un interblocage, jusqu'à trois tentatives » ; `innodb_deadlock_detect` laissé à `ON` | vraie | `kesh-db/src/retry.rs:36, 65-72` | garde, S15 (c), en une phrase |
| R1092 | Création manuelle : `CREATE DATABASE kesh CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci`, `CREATE USER 'kesh'@'%' IDENTIFIED BY …`, `GRANT ALL PRIVILEGES ON kesh.* TO 'kesh'@'%'` | vraie (la forme) ; `'%'` ouvre le compte à tout hôte : choix du manuel | `docker-compose.yml:13-15` (même base et même utilisateur) | garde, S15 (b) ; Q2 sur le `'%'` |
| R1093 | Une installation porte une société ; l'interface ne crée pas de seconde société ni ne permet d'en changer | vraie ; doublon | `bienvenue-dans-kesh.tex:30, 38` (R002, R007 de la 77-2) | renvoi, S16 |
| R1094 | « Une langue et **timezone** par défaut » comme attribut d'une société | **fausse** | `kesh-db/src/entities/company.rs` : aucun champ de fuseau ; deux langues (`accounting_language`, `instance_language`) | retire |
| R1095 | « Toutes les requêtes API et toutes les requêtes SQL sont filtrées par `company_id` ; un utilisateur de la company A ne peut en aucun cas accéder aux données de la B, même via une URL forgée » | promesse non tenue (une garantie universelle sans preuve) | des gardes existent par route (`users.rs:260, 388`), aucun contrôle ne couvre « toutes » | retire ; renvoi au chapitre utilisateur sur l'isolation |
| R1096 | « Monitoring » : pas de Prometheus ni de Sentry en v0.x ; le contrôle passe par `/health` et les journaux | doublon (écrit à la 77-23, section *Contrôler que Kesh fonctionne*) | `monitoring-et-logs.tex` | retire, renvoi |

### C14. Règles relevées à la passe P1 (chapitre actuel ou code, sans ligne jusque-là)

| R | Affirmation | Classe | Preuve | Sort |
|---|---|---|---|---|
| R1097 | « Mesuré : environ 0,1 s par page scannée…, 0,4 s pour une page de douze QR » | promesse non éprouvée | aucune preuve au dépôt | retire les chiffres ; garde « le temps croît avec la borne et le nombre de pages » (S11) |
| R1098 | Une valeur de variable qui n'est pas de l'UTF-8 est ignorée avec un avertissement | angle mort assumé (cas rare, aucun effet sur les comptes ni les données) | `config.rs:1470-1478` | non écrit |
| R1099 | Droits d'accès des dossiers montés (`./log`, `./inbox`, `./documents`, `./backup`) : créés par Docker, aucune règle écrite par Kesh | angle mort assumé | `docker-compose.yml:168-191` | non écrit |
| R1100 | L'inbox est un dossier unique par installation | vraie | `config.rs:1020-1022` | garde, S11 (c) |
| R1101 | Quand une requête d'import est abandonnée, le fichier en cours peut déjà être dans la liste ; à l'import suivant il revient en échec comme doublon (`failed/`) | vraie (texte du chapitre actuel) | `inbox_import.rs:104-125` (rapport, `failed`) ; texte du chapitre actuel, à rejouer à l'étape 0 | garde, S11 (c) |
| R1102 | La base créée à la main, vide, n'a pas besoin de dump de sécurité avant un rechargement ; le script de rechargement le constate | vraie (texte actuel) | `sauvegarde-et-restauration.tex` (`sec:backup-dsm-recovery`) | une phrase et un renvoi, S15 |
| R1103 | Cas fiduciaire : une instance par dossier client ; un utilisateur créé reçoit la société de celui qui le crée ; aucun écran ne change de société | vraie | `routes/users.rs:210` ; `bienvenue-dans-kesh.tex:30, 38` | garde en trois phrases, S16 (garde G18 : « une instance par dossier ») |
| R1104 | Reprise après limitation de débit (PayPal et Stripe) : pause de la durée du `Retry-After` si le fournisseur la donne, bornée à 120 s, sinon 5, 10, 20, 40 puis 60 s ; six essais au plus | vraie | `provider_download.rs:237-244` (`MAX_ATTEMPTS`, `RETRY_AFTER_CAP`) | garde, S13 (c) ; S14 renvoie |
| R1105 | Sans clé Stripe posée pour un compte, le bouton de téléchargement n'apparaît pas ; la page affiche « Téléchargement depuis Stripe non configuré pour ce compte » ; l'import du CSV reste disponible | vraie | `frontend/…/reconciliation/stripe/+page.svelte` ; `messages.ftl` | garde, S14 (a) |
| R1106 | Révocation et rotation de la clé Stripe : révoquer chez Stripe (la clé cesse aussitôt de servir), en créer une avec les mêmes droits, la poser, redémarrer ; un téléchargement lancé entre les deux échoue en `PROVIDER_AUTH_FAILED`, sans rien écrire | vraie | `provider_env.rs:15-17` ; `errors.rs:1163-1194` | garde, S14 (b) |
| R1107 | La clé Stripe n'est ni en base, ni dans le `.keshbackup`, ni dans un journal, une réponse de l'API ou une trace d'audit ; après une restauration sur un autre serveur, la reposer ; sans elle, l'import du CSV continue | vraie | `provider_env.rs:7-12, 20-22` | garde, S14 (c) |
| R1108 | Port déjà pris ou adresse inutilisable au démarrage : « Impossible de bind sur <adresse> : <erreur> », arrêt, code 1 (hors configuration) | manquante | `main.rs:560-570` | garde, S3 (tableau des arrêts) |
| R1109 | `KESH_FEATURE_FORGOT_PASSWORD=true` et le client d'e-mail ne se construit pas : « KESH_FEATURE_FORGOT_PASSWORD=true mais le build du mailer SMTP a échoué (<détail>) — abandon. », arrêt, code 1 ; sans le drapeau, « Config SMTP présente mais build du mailer échoué (…) — envoi d'e-mails indisponible », Kesh démarre | manquante | `main.rs:384-455` | garde, S3 et S10 (c) |
| R1110 | Autres arrêts du démarrage, hors configuration : version de la base trop récente (`FATAL`), refus de la sauvegarde d'avant mise à jour, échec des migrations, échec du bootstrap de l'administrateur, échec du chargement des traductions (« Échec du chargement i18n : … », voir R904) | manquante ; règle des chapitres de la mise à jour | `main.rs:161-169, 211, 238, 283` ; `main.rs:354-355` | renvoi seulement (`sec:mise-a-jour`, `sec:sauvegarde-avant-maj`), S3 |
| R1111 | Fichier encore en cours d'écriture à l'import (taille ou date changée pendant le délai de stabilité de 25 ms) : laissé en place, repris au passage suivant ; le rapport dit « Fichier « … » en cours d'écriture — ignoré ce tour, relancez l'import. » ; fichier disparu pendant le traitement : « … disparu pendant le traitement (race) — ignoré ce tour. » | manquante | `inbox_import.rs:135-143, 220-229, 482-500` | garde, S11 (c) |
| R1112 | Un document déjà importé puis **retiré de la liste** (statut abandonné) qu'on redépose n'est pas refusé comme doublon : il est **réactivé** dans la liste, sans nouvel archivage ; une ligne sans données QR est relue | manquante | `inbox_import.rs:595-613` | garde, S11 (c) |

## E. Faussetés, manques et redondances : décompte

Recompté par script depuis les tableaux C1 à C14 (colonne « Classe », premier mot) ; **l'inventaire fait foi**. **153 règles** (R960 à R1112), dont : 104 vraie; 28 manquante; 10 doublon; 1 renvoi mort; 4 promesse; 2 fausse; 2 angle mort; 1 périmée; 1 numéro d'issue.

- **Fausses** (2) : R971, R1094.
- **Promesses non tenues ou non éprouvées** (4) : R1072, R1090, R1095, R1097.
- **Périmées** (1) : R1014.
- **Manquantes** (28) : R970, R974, R975, R976, R981, R982, R983, R984, R985, R986, R987, R988, R989, R992, R994, R1000, R1004, R1005, R1016, R1022, R1061, R1067, R1069, R1108, R1109, R1110, R1111, R1112.
- **Doublons ou renvois** (11) : R973, R990, R993, R997, R998, R999, R1008, R1011, R1012, R1025, R1096.
- **Angles morts assumés** (2) : R1098, R1099.
- **Autres** (1) : R1033.
- Faussetés de la section A : R904, R906.
- Les lignes classées « vraie » portent aussi, pour beaucoup, une mention de version ou un numéro d'issue à retirer (colonne « Sort »).

## F. État final au développement (2026-12-09)

Recompté depuis `configuration.tex` (`% R###`) et les tableaux ci-dessus.

- **Marqueurs** : 201 identifiants R distincts figurent en marqueurs `% R###` du chapitre (sur 212 lignes, R900 à R958 et R960 à R1112). Les 11 sans marqueur sont tous « retire », « hors manuel », « doublon interne » ou « angle mort » : R957 et R958 (jamais lues en production), R969, R973, R1014, R1024, R1033 (retirés), R1025 (tableau du journal fondu en un seul), R1096 (« Monitoring » retiré, doublon de la 77-23), R1098 et R1099 (angles morts assumés).
- **Variables** : les 50 variables R900 à R949 et les 7 variables du compose seul (R950 à R956) figurent au chapitre, vérifiées par `grep -cF` du nom sous sa forme `\_`.
- **Corrections de l'inventaire faites à l'écriture, preuve au code ou à l'écran** :
  - R1047 : le rapport ne donne pas « le nombre de fichiers ignorés » ; il écrit « Limite de N fichiers par import atteinte — relancez l'import pour traiter le reste. » (`inbox_import.rs:238-241`) ;
  - R1044 : le message de l'écran est « Un import est déjà en cours. Réessayez dans quelques instants. » (`messages.ftl:3273`) ;
  - R1070 et R1105 : le message de l'écran se termine par « : voir le manuel d'administration. » (`messages.ftl:2298`, `4767`) ;
  - R1061 : écrit. L'épreuve du faux serveur n'est pas jouée (non éprouvée), mais l'application dit elle-même, au catalogue fr-CH (`messages.ftl:4957`), que le port 465 n'est pas pris en charge : le chapitre le redit, sans promettre davantage.
- **Questions** : Q1 à Q4, recommandation acceptée par Guy le 2026-12-09 ; Q3 : écrit parce que le catalogue le dit (voir R1061), non parce que l'épreuve l'a confirmé.
- **Messages de refus** : recopiés de `ConfigError::Display`. Le glyphe « ⚠️ » du message de `KESH_COOKIE_SECURE` s'écrit par la macro `\keshAttention` (triangle d'avertissement) : le PDF imprime un point d'exclamation dans un triangle, non l'emoji. Le PDF remplace aussi l'apostrophe droite par l'apostrophe typographique.

## G. Règles entrées par une fusion (2026-12-29, hors du décompte ci-dessus)

| R | Règle | Preuve | Sort |
|---|---|---|---|
| R4595 | Une connexion réussie efface les échecs de ce compte depuis cette adresse ; les autres restent comptés jusqu'à la fin de la fenêtre | `routes/auth.rs` (`login`) ; `middleware/rate_limit.rs` | écrite, S6 ; rappelée au manuel utilisateur, `premiers-pas.tex` |
| R4596 | Plusieurs connexions au même instant peuvent dépasser la limite : Kesh demande de réessayer, sans bloquer l'adresse | `middleware/rate_limit.rs` (`enter`) | écrite, S6 ; rappelée au manuel utilisateur, `premiers-pas.tex` |
| R4597 | Les mêmes réglages valent pour le changement de mot de passe par l'API, compté par utilisateur et par adresse ; cette limite n'empêche pas de se connecter | `routes/auth.rs` (`change_password`) | écrite, S6 |
