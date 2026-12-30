# fix-173 : compter les essais par personne, aussi derrière un proxy

Status: review

Issue : #173 (publique, P1, milestone « Plus tard »). Ni migration, ni rupture de l'API, ni clé i18n, ni écran.

**En tant que** personne qui installe Kesh derrière un proxy, **je veux** que Kesh compte les essais par utilisateur réel, **afin que** les erreurs de l'un ne bloquent pas la connexion de tous.

## Décisions déjà prises

Guy, commentaire de #173 du 2026-11-19 :
- une variable `KESH_TRUSTED_PROXIES`, liste d'adresses ou de réseaux, désactivée par défaut ;
- l'en-tête `X-Forwarded-For` n'est lu que d'un proxy de confiance ; Kesh retient la première adresse qui n'en est pas un ;
- un avertissement unique si l'en-tête arrive sans proxy déclaré ;
- une ligne au démarrage qui dit l'état du réglage ;
- une section du manuel. Elle existe depuis (`sec:servir-https`, `installation.tex:254`) : on la complète.

Deux points ne tiennent plus tels quels :
- **la valeur « posée d'emblée » dans le compose pour le réseau de Traefik** : aucun compose fourni n'a de proxy, leur réseau n'a pas d'adresse fixe, et `docker-compose.yml` ouvre le port à tous. La variable y est transmise **vide**, avec un exemple commenté dans `.env.example`. Écart à porter à Guy (Q1) ;
- **l'exemple Traefik au manuel** : retiré depuis, par décision de Guy du 2026-12-08 (`77-17-inventaire-regles.md:55`). Les exemples sont Nginx, Caddy et DSM.

## Prémisses vérifiées

Chemins relatifs à `crates/kesh-api/src/`, sauf mention.

| Prémisse | Verdict | Preuve |
|---|---|---|
| Les limiteurs prennent l'adresse de la connexion TCP | **vrai** | `routes/auth.rs:393, 1132, 1579, 1797` ; `routes/setup.rs:82` |
| Derrière un proxy, tous partagent la même | **vrai**, déjà au manuel | `docs/manual/fr/chapitres/administration/installation.tex:312-313`, `configuration.tex:291` |
| La fonction du serveur MCP peut servir telle quelle | **faux** | `mcp/reseau.rs:75-82` analyse **toute** la chaîne avant de la parcourir : une seule entrée illisible, même tout à gauche, rend `None`. Un client choisirait ainsi d'être compté sous l'adresse du proxy |
| Il faut une dépendance | **faux** | la bibliothèque standard n'a pas de type « réseau » ; `ipnet` est déjà une dépendance directe (`crates/kesh-api/Cargo.toml:116`) |
| Kesh reçoit des connexions IPv6 directes | **rare** | l'écoute par défaut est `127.0.0.1` (`config.rs:669`) ; `0.0.0.0` avec les compose (`docker-compose.yml:70`, `docker-compose.prod.yml:81`). Il faut poser soi-même un `KESH_HOST` en IPv6 |
| Le serveur MCP a déjà ses proxys de confiance | **vrai**, mais **par société, en base** | `mcp/reseau.rs:117-131` ; `routes/mcp_server_settings.rs:72` |
| Une variable ajoutée au seul code atteint Kesh | **faux** | les compose listent chaque variable (`docker-compose.yml:59-61`) ; la garde `tests/configuration_transmise.rs` l'impose |
| Un compose fourni contient Traefik | **faux** | aucun service de proxy ; `docker-compose.yml` publie `80:80`, `docker-compose.prod.yml:186` publie `127.0.0.1:80:80` ; aucun sous-réseau fixe |

## Inventaire clos : qui lit l'adresse du client

`grep -rnE "ConnectInfo|IpAddr|SocketAddr|forwarded" crates/*/src`, plus `\bip\b` dans `kesh-api`.

| Lieu | Usage | Sort |
|---|---|---|
| `routes/auth.rs:389` `login` | limiteur de connexion (`:420, 462, 492`), traces (`:421, 441, 463`) | adresse du client |
| `routes/auth.rs:1120` `change_password` | limiteur par utilisateur et adresse (`:1149`), trace (`:1154`) | adresse du client |
| `routes/auth.rs:1576` `forgot_password`, `:1794` `reset_password` | limiteur de récupération (`:1553`), trace (`:1554`) | adresse du client |
| `routes/setup.rs:77` `create_admin` | limiteur de connexion (`:83` à `:314`), trace (`:84`), **journal d'audit** (`:263`, champ `ip`) | adresse du client |
| `routes/mcp.rs:21`, `mcp/transport.rs:74-81`, `mcp/reseau.rs:117` | filtre d'adresse et sa trace | **inchangé** : réglage propre à chaque société |
| `main.rs:604` | fournit l'adresse de la connexion | inchangé |
| `config.rs:1649` | adresse d'écoute | sans rapport |
| `routes/email_test.rs:267`, `routes/invoice_email.rs:550, 862, 1551` | limiteurs par société et utilisateur | sans rapport |

Rien d'autre : aucune trace d'accès HTTP (`TraceLayer` absent), aucune adresse en base hors de cette entrée d'audit.

## Variantes

| | A. `KESH_TRUSTED_PROXIES`, liste | B. Un oui/non, ou un nombre de relais |
|---|---|---|
| Réglage | l'adresse sous laquelle Kesh voit le proxy | plus court |
| Port de Kesh joint sans passer par le proxy | l'en-tête est ignoré | l'en-tête est cru : la limite ne vaut plus rien |
| Code | une lecture courte ; l'analyse des réseaux existe déjà | plus court |

**Retenue : A**, déjà choisie par Guy. **Écartés aussi** :
- reprendre la liste du serveur MCP : elle est par société, et l'écran de connexion n'en connaît aucune ;
- remplacer l'adresse pour toute l'application, par une couche commune : le serveur MCP perdrait l'adresse du proxy, dont son filtre a besoin.

## La règle

1. **Une seule lecture.** Un extracteur neuf, `AdresseClient { adresse, cle }`, dans `middleware/adresse_client.rs`, implémente `FromRequestParts<AppState>`. Il lit `ConnectInfo<SocketAddr>` (même rejet qu'aujourd'hui s'il manque), les en-têtes et `state.config.trusted_proxies`.
   - `adresse` : l'adresse entière, pour les traces et l'audit ;
   - `cle` : ce que comptent les limiteurs (point 6), d'un **type propre**, `CleAdresse`. Son champ `IpAddr` est privé, et seul ce module la construit. Elle est `Copy`, `Eq`, `Hash` et `Debug`, **sans `Display`**. Les limiteurs d'adresse n'acceptent qu'elle : `RateLimiter<CleAdresse>`, et `RateLimiter<(i64, CleAdresse)>` au changement de mot de passe. Confondre clé et adresse ne compile donc pas, ni dans un limiteur, ni dans une trace `%cle`, ni à l'audit. (`?cle` compile, la clé étant `Debug` : seuls les tests de trace le tiennent.)
2. **Pas de proxy déclaré, ou connexion qui n'en vient pas** : l'adresse est celle de la connexion. L'en-tête n'est pas lu.
3. **La connexion vient d'un proxy déclaré** : les lignes `X-Forwarded-For` se réunissent dans l'ordre. Kesh les lit **de droite à gauche**, une entrée à la fois, et **s'arrête à la première adresse qui n'est pas un proxy déclaré** : c'est le client. Ce qui est plus à gauche ne se lit pas, valide ou non.
4. **Le parcours finit sans client** : Kesh retient **le dernier proxy déclaré qu'il a atteint**. Ce n'est jamais un refus. Trois cas, une règle :
   - en-tête absent : l'adresse de la connexion ;
   - entrée illisible **atteinte** (`unknown`, adresse avec port, entrée vide, texte non ASCII) : le proxy lu juste avant, à sa droite ; à défaut, l'adresse de la connexion ;
   - chaîne faite seulement de proxys déclarés : l'entrée la plus à gauche.
5. **IPv4 mappée** (`::ffff:a.b.c.d`) : elle vaut l'IPv4, dans la connexion, la chaîne et le réglage (`to_canonical`, `reseau_canonique`).
6. **Ce qui se compte** : une IPv4 par adresse ; **toute IPv6 par réseau `/64`**, directe ou transmise, proxy compris. Une seule machine dispose d'un `/64` entier. La réduction suit le point 5 : une IPv4 mappée n'est jamais réduite. Le journal et l'audit gardent l'adresse entière.
7. **`Forwarded` et `X-Real-IP`** ne sont jamais lus, comme au serveur MCP.

**Pourquoi une fonction à part de celle du serveur MCP.** Le filtre MCP **refuse** un client dès qu'une entrée est illisible, où qu'elle soit : règle écrite au manuel (`le-serveur-mcp.tex:323`) et testée (`mcp/reseau.rs:391-399`). Avec la lecture ci-dessus, « `unknown`, adresse admise » passerait. Ici, au contraire, refuser fermerait la connexion à un utilisateur légitime. Seule l'analyse d'un réseau se partage : `analyser_reseau`. `mcp/reseau.rs` ne change pas ; le doc-comment du fichier neuf dit cette différence.

### Le réglage

- `KESH_TRUSTED_PROXIES` : adresses ou réseaux, séparés par des virgules, espaces ignorés. Lu par `env_nonempty` (`config.rs:1460`) : absent, vide ou blanc vaut « aucun ».
- Champ `trusted_proxies: Vec<IpNet>` de `Config`. Lecture par `mcp::reseau::analyser_reseau`, qui normalise.
- **Refus au démarrage**, par une variante neuve `ConfigError::InvalidTrustedProxies { entry, reason }`. Une liste fausse ignorée en silence laisserait croire que le réglage agit. Le message nomme la variable, l'entrée et la correction. Quatre causes :
  - entrée qui n'est ni une adresse ni un réseau : nom d'hôte, port, zone `%eth0` ;
  - entrée vide entre deux virgules, ou virgule finale ;
  - réseau qui porte des bits d'hôte (`172.18.0.1/16`), contrôlé **avant** la normalisation : celle-ci les effacerait d'un réseau IPv4 écrit en IPv6, comme `::ffff:172.18.0.1/112` (`mcp/reseau.rs:41-50`). Le message donne la forme attendue, comme l'écran du serveur MCP (`routes/mcp_server_settings.rs:128-136`) ;
  - réseau de toutes les adresses (`/0`), contrôlé **après** la normalisation (`::ffff:0:0/96`) : n'importe qui choisirait alors son adresse.

### Au journal

- **Au démarrage**, une ligne `info` : « Proxys de confiance : aucun » ou « Proxys de confiance : 172.18.0.1/32 ».
- **Réglage oublié ou faux** : une demande lue par l'extracteur porte `X-Forwarded-For`, mais sa connexion ne vient pas d'un proxy déclaré. Une ligne `warn`, **une seule fois par démarrage** : « une demande porte X-Forwarded-For, mais son émetteur (172.18.0.1) n'est pas dans KESH_TRUSTED_PROXIES. Si c'est votre proxy, déclarez-le ; sinon, ne changez rien. » Aucune valeur d'en-tête n'est écrite.
- La décision d'avertir est une fonction pure. Le « une fois » est un petit type à `AtomicBool`, avec une instance statique. Pas de champ de plus dans `AppState`.

**Si le réglage manque derrière un proxy** : le blocage reste commun, comme aujourd'hui. L'avertissement le signale, et le manuel le dit.

**Si le proxy déclaré n'envoie pas l'en-tête, ou y met une entrée illisible** : aucun avertissement. Le signe est au journal : après un échec de connexion, `ip=` reste l'adresse du proxy. Le manuel le dit.

## Critères d'acceptation

1. Réglage absent, vide ou blanc : l'adresse retenue est celle de la connexion, quel que soit l'en-tête.
2. Proxy déclaré : cinq échecs du client A bloquent A (`429`). B, par le même proxy, se connecte.
3. Connexion depuis une adresse non déclarée, avec l'en-tête : l'en-tête est ignoré. Changer sa valeur ne donne aucun essai de plus.
4. Proxy déclaré, chaîne « valeur inventée, adresse réelle » : l'adresse réelle compte et s'écrit au journal, que la valeur inventée soit une adresse, `unknown`, vide ou non ASCII. La changer ne donne aucun essai de plus.
5. Deux proxys déclarés en chaîne : le client est la première adresse, depuis la droite, qui n'en est pas un. Deux lignes d'en-tête valent une seule ligne réunie.
6. Entrée illisible atteinte : le dernier proxy atteint compte. En-tête absent : l'adresse de la connexion. La réponse n'est ni `400` ni `500`.
7. Chaîne entièrement de proxys déclarés : l'entrée la plus à gauche compte.
8. IPv4 mappée : même compteur que l'IPv4. Deux IPv6 du même `/64` : même compteur, qu'elles soient directes ou transmises. Deux `/64` : deux compteurs.
9. Les cinq routes suivent la règle : connexion, changement de mot de passe, demande de lien, nouveau mot de passe, premier compte.
10. L'entrée d'audit de `/setup` et les traces des limiteurs portent l'adresse entière, IPv6 comprise.
11. Chaque valeur fausse des quatre causes empêche le démarrage ; le message nomme `KESH_TRUSTED_PROXIES` et l'entrée.
12. La ligne de démarrage dit l'état. L'avertissement paraît une fois sur dix demandes, et jamais sans en-tête ni depuis un proxy déclaré.
13. Le serveur MCP ne change pas : aucune ligne de production modifiée sous `mcp/`, ses tests passent tels quels.
14. Les deux compose transmettent la variable, sans valeur par défaut.

## Tâches

1. **`config.rs`** : champ, lecture, variante d'erreur et message, `Debug` (`:376`), défaut vide dans `from_fields_for_test` (`:469`) et dans le constructeur des tests (`:1685`), `reset_env` (`:1843`).
2. **`middleware/adresse_client.rs`**, neuf, déclaré dans `middleware/mod.rs` : l'extracteur, le parcours, `CleAdresse`, l'avertissement.
3. **`lib.rs`** (`:76, 79, 86, 177, 249`) : `CleAdresse` dans le type des trois limiteurs d'adresse. Le défaut `K = IpAddr` de `RateLimiter` reste, pour les tests unitaires. **`routes/auth.rs`** (`:389, 1120, 1576, 1794`) et **`routes/setup.rs`** (`:77`) : la signature ; `cle` aux limiteurs, `adresse` aux traces et à l'audit. `change_password_with` et `enforce_recovery_rate_limit` (`:1138, 1552`) reçoivent l'`AdresseClient` ; la variable locale `cle` de la première (`:1149`) se renomme `cle_essais`.
4. **`main.rs`** : la ligne de démarrage, dont le texte vient d'une fonction pure de `config.rs`.
5. **`docker-compose.yml`, `docker-compose.prod.yml`** : `KESH_TRUSTED_PROXIES: ${KESH_TRUSTED_PROXIES:-}` ; **`.env.example`**, après `:172` : une ligne d'affectation vide, précédée d'un exemple en commentaire, `192.168.1.5`, un proxy sur **une autre machine** du réseau local. C'est le cas qui convient à `docker-compose.yml` tel qu'il est fourni, port ouvert à tous (`80:80`) ; le commentaire le dit : « proxy sur une autre machine ; sur la machine de Kesh, lisez l'adresse au journal, voir le manuel ». La mise en garde suit : la passerelle de Docker ne se déclare que si le port est lié à `127.0.0.1` ; le commentaire « comptés par adresse IP » (`:165-166`) complété (proxy, IPv6 par `/64`) ; **`tests/configuration_transmise.rs:1393-1399`** : le décompte des lectures de `Config::from_env` par `env_nonempty` passe de 31 à 32, avec sa ligne de motif.
6. **Garde lexicale** : hors des lignes de commentaire, `ConnectInfo` n'apparaît, dans `crates/kesh-api/src`, que dans `middleware/adresse_client.rs`, `routes/mcp.rs` et `mcp/transport.rs`. (`mcp/mod.rs:14` ne le cite qu'en commentaire.) Une future route ne peut pas reprendre l'adresse brute sans le dire.
7. **Doc-comments** : `middleware/rate_limit.rs:7-22`, `routes/auth.rs:363` et `:1551`, `lib.rs:77-86`.
8. **Manuel et autres textes** : ci-dessous.

### Tâche « manuel »

Dossier `docs/manual/fr/chapitres/administration/`. Une règle s'écrit une fois ; les autres lieux y renvoient. Le mot est « proxy ».

**`installation.tex`, « Ce que Kesh voit derrière un proxy » (`:308-316`)** — le lieu des règles :
- Sans réglage, Kesh voit tous les utilisateurs sous l'adresse du proxy : cinq échecs bloquent tout le monde (R039 et R072, à nuancer).
- `KESH_TRUSTED_PROXIES` nomme le proxy. Kesh compte alors les essais par utilisateur réel : connexion, premier compte, mot de passe oublié, changement de mot de passe par l'API.
- Déclarez l'adresse **sous laquelle Kesh voit le proxy**, et non tout un réseau Docker. Marche à suivre, dans cet ordre :
  1. si le proxy est sur la machine de Kesh, liez d'abord le port de Kesh à `127.0.0.1` : l'adresse lue sera souvent la passerelle de Docker, et sans ce lien une connexion directe pourrait passer pour le proxy ⚠️ ;
  2. essayez une connexion fausse par le proxy, puis lisez l'adresse au journal, dans l'avertissement ou après `ip=` ;
  3. déclarez-la, appliquez, et refaites l'essai.
- Contrôlez le résultat. La ligne de démarrage nomme le proxy ; sinon, votre fichier Compose ne transmet pas la variable. Après l'essai, `ip=` doit être l'adresse de votre poste, ou l'adresse publique de votre accès si vous passez par Internet. Sinon :
  - `ip=` est encore l'adresse du proxy : il n'envoie pas `X-Forwarded-For`, ou y met une entrée illisible ;
  - `ip=` est une autre adresse, la même pour tous : le proxy est lui-même dans un conteneur et ne voit que la passerelle de Docker. Le compteur reste commun ; réglez le proxy pour qu'il voie ses clients.
- Kesh ne lit que `X-Forwarded-For`, de droite à gauche, et retient la première adresse qui n'est pas un proxy déclaré. Il ne lit ni `Forwarded`, ni `X-Real-IP`, ni `X-Forwarded-Proto` (R040, à réécrire).
- Le proxy doit **ajouter** l'adresse du client à droite, ou remplacer l'en-tête. L'exemple Nginx le fait (`:347`).
- Ce qui est à gauche de cette adresse n'est pas lu. Sans client trouvé (en-tête absent, entrée illisible comme une adresse suivie d'un port, chaîne faite de proxys déclarés), Kesh compte la dernière adresse de proxy lue.
- ⚠️ Ne déclarez jamais le réseau de vos utilisateurs : chacun pourrait alors choisir l'adresse que Kesh retient.
- L'adresse du proxy peut changer quand Docker recrée le réseau ou un conteneur. L'avertissement du journal le signale, s'il n'a pas déjà paru depuis le démarrage ; `ip=` le montre toujours.
- Kesh compte une adresse IPv6 par réseau `/64`, avec ou sans proxy : les postes d'un même réseau local IPv6 partagent leurs essais. Le journal montre l'adresse entière.
- Le serveur MCP a son propre réglage (`sec:mcp-filtre`). L'un ne vaut pas pour l'autre.
- **Les réglages qui vont ensemble**, en une liste de renvois : port lié à `127.0.0.1` (`sec:ports-exposition`), `KESH_COOKIE_SECURE` à son défaut, `KESH_TRUSTED_PROXIES`, et `KESH_PUBLIC_BASE_URL` si le mot de passe oublié est activé (`sec:recovery-smtp`).

**Étapes** : `sec:servir-https` (`:262-267`), une étape « déclarez le proxy » ; `sec:synology-proxy` (`:546`, R099), même contrôle au journal.

**`configuration.tex`** :
- la variable au tableau de `sec:session-tentatives-mots-de-passe` (`:272-285`) : défaut vide, forme, même exemple que `.env.example`, avec la même demi-phrase (autre machine ; sinon, lire l'adresse au journal) ; « Six variables » (`:264`) devient « Sept » ; une modification s'applique par `docker compose up -d` ;
- R1011 (`:291`) : « Derrière un proxy non déclaré… », avec renvoi ;
- `sec:refus-demarrage` : les quatre causes au tableau (`:140-169`) et le message mot pour mot (`:173-186`) ;
- la ligne de démarrage et l'avertissement ;
- « par adresse IP » (`:279-281`) : une IPv6 compte par `/64`, renvoi.

**Renvois à nuancer** : `securite.tex:119, 130` ; `installation.tex:238` (R036, « par adresse ») ; `depannage.tex:150-152` (déclarer le proxy si le blocage touche tout le monde) ; `premier-demarrage.tex:83` ; `docs/manual/fr/chapitres/utilisateur/premiers-pas.tex:45, 87` (« même adresse » : ajouter le cas du proxy non déclaré). La reprise du fichier Compose est déjà au chapitre de mise à jour (`mise-a-jour-de-kesh.tex:101`) : les notes de version suffisent. `monitoring-et-logs.tex:198-203` ne change pas : il décrit le seul `/mcp`.

**`le-serveur-mcp.tex:326` (R2329)** dit de ne « jamais » déclarer la passerelle de Docker. Avec le port lié à `127.0.0.1`, ce serait pourtant la seule adresse que Kesh voit (à confirmer par la recette, **jouée avant** d'écrire cette phrase et celle d'`installation.tex`). Aligner la phrase sur la règle ci-dessus, sans quoi les deux chapitres se contredisent.

**Hors manuel** : `crates/kesh-api/README.md:41-43` (tableau des variables) ; `docs/api-external.md:5471`, une phrase : « Derrière un proxy déclaré (`KESH_TRUSTED_PROXIES`), l'adresse est celle du client. » Les PDF se régénèrent à la release. `website/installer.html` et sa jumelle : rien à changer, elles ne parlent pas des essais et renvoient au manuel.

## Tests

| Fichier | Tests | Critères |
|---|---|---|
| `config.rs` | `proxys_de_confiance_absents_ou_vides_valent_aucun`, `proxys_de_confiance_adresses_et_reseaux`, `proxys_de_confiance_ipv4_mappee_normalisee`, `proxys_de_confiance_valeur_fausse_refuse_le_demarrage` (une ligne par cause, message compris, `::ffff:172.18.0.1/112` et `::ffff:0:0/96` compris), `la_ligne_de_demarrage_dit_les_proxys` | 1, 8, 11, 12 |
| `middleware/adresse_client.rs` | `sans_proxy_declare_l_en_tete_est_ignore`, `un_proxy_declare_donne_le_client`, `deux_proxys_en_chaine_rendent_le_client` (sur une ligne, puis sur deux), `ce_qui_est_a_gauche_du_client_ne_se_lit_pas` (adresse, `unknown`, vide, non ASCII ; même ligne et ligne à part), `une_entree_illisible_atteinte_rend_le_dernier_proxy`, `une_chaine_de_proxys_rend_le_plus_a_gauche`, `une_ipv6_se_compte_par_reseau_64` (directe, transmise, IPv4 mappée non réduite), `l_avertissement_ne_part_qu_une_fois`, `pas_d_avertissement_sans_en_tete_ni_depuis_un_proxy_declare`, `l_avertissement_ne_cite_aucune_valeur_recue` | 1, 3 à 8, 12 |
| `tests/auth_e2e.rs` | `derriere_un_proxy_declare_la_limite_est_par_client` (valeur inventée illisible comprise), `un_emetteur_non_declare_ne_choisit_pas_son_adresse`, `le_changement_de_mot_de_passe_compte_le_client_reel`, `deux_ipv6_d_un_reseau_partagent_la_limite`, `la_trace_du_limiteur_porte_l_adresse_entiere`, `une_entree_illisible_a_droite_compte_le_proxy`, `la_trace_porte_l_adresse_reelle_non_l_inventee` | 2, 3, 4, 6, 8, 9, 10 |
| `tests/demarrage_binaire_numeros_client.rs` | `le_binaire_dit_les_proxys_de_confiance` | 12 |
| `tests/password_recovery_e2e.rs` | `derriere_un_proxy_declare_la_recuperation_est_par_client` (les deux routes, IPv6 comprise) | 8, 9 |
| `tests/setup_admin_e2e.rs` | `le_premier_compte_compte_et_note_le_client` (limite par `/64`, audit en adresse entière) | 8, 9, 10 |
| `tests/adresse_client_avertissement.rs`, binaire neuf à un seul test, par `tests/common/capture_trace.rs` | `dix_demandes_un_seul_avertissement` : par `oneshot` sur une route réelle, la capture étant par fil | 12 |
| `tests/mcp_reseau_e2e.rs`, tests de `mcp/reseau.rs` | existants, inchangés | 13 |
| `tests/configuration_transmise.rs` | existants ; garde de la tâche 6 dans `tests/textes_coherents.rs` | 9, 14 |

En HTTP, le proxy est `127.0.0.1`. L'émetteur non déclaré est `client_depuis("127.0.0.2")` (`tests/auth_e2e.rs:2274`). Les IPv6 viennent par l'en-tête ; l'IPv6 directe se prouve par test unitaire.

| Mutation | Doit rougir |
|---|---|
| lire l'en-tête sans contrôler l'émetteur | 3 |
| prendre l'entrée la plus à gauche | 4 |
| analyser toute la chaîne avant de la parcourir | 4 (valeur illisible à gauche) |
| ne lire que la première ligne d'en-tête | 5 |
| refuser la demande, ou sauter l'entrée illisible atteinte | 6 |
| rendre l'adresse de la connexion quand la chaîne n'a que des proxys | 7 |
| retirer la réduction au `/64`, ou réduire avant de normaliser | 8 |
| garder `ConnectInfo` pour la trace ou l'audit dans une des cinq routes (vers un limiteur, elle ne compile pas) | 10 et la garde |
| ignorer une entrée fausse au lieu de refuser ; accepter `/0` | 11 |
| avertir à chaque demande, ou ne jamais appeler l'avertissement dans l'extracteur | 12 |

Deux confusions ne sont pas au tableau, car **le compilateur les refuse** : une adresse donnée à un limiteur, une clé écrite à l'audit ou à la trace par `%cle`. (`?cle` compile : le critère 10 le tient.)

**Recette** : une fois, **avant d'écrire le manuel**, sur une installation jetable avec un vrai proxy et le port lié à `127.0.0.1`. Lire la ligne de démarrage, sans puis avec le réglage (son appel dans `main.rs` est aussi tenu, depuis la passe 1, par `le_binaire_dit_les_proxys_de_confiance`). Relever l'adresse que Kesh voit, la déclarer, puis bloquer un poste pendant qu'un second se connecte. La recette confirme ou corrige ce que le manuel dira de la passerelle de Docker, qui **n'est pas vérifié** à ce stade.

## Notes de version (texte neutre)

> **Essais de connexion derrière un proxy.** Une nouvelle variable, facultative, `KESH_TRUSTED_PROXIES`, nomme votre proxy. Kesh compte alors les essais de mot de passe par adresse d'utilisateur, et non plus pour tous ensemble (#173). Si votre proxy sert Kesh à plusieurs personnes, posez-la : le manuel d'administration dit comment trouver la valeur. Ajoutez aussi à votre fichier Compose la ligne qui la transmet à Kesh, sans remplacer le fichier.
>
> **Adresses IPv6.** Les postes d'un même réseau local IPv6 partagent leurs essais de mot de passe.

## Angles morts

- Un proxy oublié garde le blocage commun. Kesh avertit, il ne règle rien seul.
- L'avertissement est unique par démarrage, et ne paraît que sur les cinq routes. Un tiers qui envoie l'en-tête en direct peut le déclencher avec sa propre adresse, d'où le « si c'est votre proxy ». Il ne reparaîtra pas si le vrai proxy change ensuite d'adresse ; `ip=` le montre.
- Un proxy qui transmet l'en-tête reçu sans y ajouter l'adresse du client laisse celui-ci la choisir. Kesh ne peut pas le voir. La recette l'a montré avec un Nginx sans la ligne de l'en-tête : la valeur inventée est crue, et la limite ne protège plus. Le manuel fait contrôler ce cas avant et après la déclaration. Caddy 2, par défaut, remplace l'en-tête ; DSM n'est pas éprouvé.
- Le port lié à `127.0.0.1` n'écarte pas les programmes de la machine de Kesh. Le manuel le dit.
- Un utilisateur dont l'adresse est dans un réseau déclaré est sauté : ce qu'il écrit à gauche peut être retenu. C'est le mauvais réglage que le manuel interdit.
- Un réseau déclaré trop large, sans être `/0`, est accepté. Le manuel met en garde.
- Une personne qui dispose de plusieurs réseaux IPv6, ou de plusieurs adresses, garde plusieurs compteurs.
- Un proxy qui met une entrée illisible à droite, une adresse avec port par exemple, garde un compteur commun à tous ses clients.
- Une installation jointe directement en IPv6 voit son réseau local partager un compteur, ce qui n'était pas le cas. Les compose fournis n'écoutent qu'en IPv4.
- Des clients IPv4 traduits en IPv6 par `64:ff9b::/96` partagent un même `/64`, donc un compteur.
- Les compteurs vivent en mémoire jusqu'à leur échéance ; le réglage en tient un par client au lieu d'un pour le proxy.
- Les utilisateurs d'un même accès Internet IPv4 partagent toujours une adresse.
- Les compteurs vivent en mémoire : un redémarrage les vide.

## Taille et modules

**S à M.** Environ 200 lignes de production, 350 de tests, une dizaine de textes. Le manuel est la plus grosse part.
**Un seul crate change**, `kesh-api` (configuration, middleware, deux fichiers de routes, démarrage) ; s'y ajoutent les compose, `.env.example` et le manuel. Pas de découpage. Release `c`.

## Questions pour le Project Lead

- **Q1. Ne pas poser de valeur dans les compose**, contre la décision du 2026-11-19 (motifs en tête de fiche). *Recommandation : oui, variable vide et exemple commenté.* La fiche est écrite ainsi.
- **Q2. Rattacher #173 à une release.** Elle est P1, mais au milestone « Plus tard ».

## Dev Agent Record

**Tests**, base de dev `kesh_173`, poste de développement.
- Rouge, avant le code : 53 tests ciblés, 38 verts, 15 rouges, tous attendus.
- Vert ciblé : 64 tests, 64 verts.
- Contrôles finals : `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` sans erreur ; `cargo nextest run -p kesh-api` : 6060 tests, 6053 verts, 7 rouges, 25 ignorés. Les sept rouges sont dans `date_du_jour_garde` et viennent de la branche de départ : la garde n'inventorie pas deux dates de `gestes_de_rapprochement_e2e.rs`, fichiers que la story ne touche pas. Lu dans leurs messages, non rejoué sur la branche de départ. Une première exécution avait 12 rouges : quatre dus à la story, corrigés, et `abandon_par_deconnexion_le_permis_reste_pris`, vert à la seconde, qui dépend d'une attente d'une seconde. Verts : `textes_coherents` (88), `mcp_matrice_manuel` (2), `configuration_transmise` (35), `audit_route_registry` (15).
- Non joués : la suite des autres crates, `gate-ci.sh`, le frontend et l'E2E. Ils reviennent au gate de la release.

**Mutations** : 15 jouées, 15 rouges sur les tests attendus.
- Lecture : en-tête lu d'un inconnu (2 rouges), entrée la plus à gauche (4), chaîne entière analysée avant (2), première ligne seule (1), entrée illisible sautée (1), chaîne de proxys rendue à la connexion (2), sans `/64` (1), IPv4 mappée non normalisée (2).
- Trace de `login` prise à la connexion (test et garde G39), ou écrite par `?cle` (1). Les quatre autres routes n'ont pas été mutées : la garde G39 et leurs tests les tiennent.
- Réglage : entrée fausse ignorée, `/0` accepté, bits d'hôte jugés après la normalisation (1 chacune).
- Avertissement : à chaque demande (2), jamais appelé (1).

**Recette**, jouée avant le manuel, sur des conteneurs jetables, en HTTP, avec le binaire de debug et les images Caddy 2 et Nginx déjà présentes.
1. Port lié à `127.0.0.1`, proxy sur l'hôte, sans réglage : « Proxys de confiance : aucun ». Cinq échecs d'un client bloquent l'autre (`429`). Un seul avertissement ; il nomme la passerelle du réseau Docker de Kesh.
2. Passerelle déclarée : la ligne de démarrage la nomme. Le client fautif est bloqué, même avec un en-tête inventé ; l'autre se connecte. Même résultat par Caddy et par Nginx.
3. Connexion directe au port, passerelle déclarée : l'en-tête inventé est cru. Le lien à `127.0.0.1` est donc nécessaire.
4. Proxy dans un conteneur : Kesh voit l'adresse du conteneur. Une fois déclarée, deux clients de l'hôte gardent la même adresse, la passerelle : le proxy ne voit pas ses clients.
5. `172.18.0.1/16` : Kesh refuse de démarrer, avec le message attendu.

6. (Après la passe 1.) Nginx sans la ligne de l'en-tête, passerelle non déclarée : aucun avertissement. Passerelle déclarée à tort : `ip=192.0.2.1`, la valeur inventée est crue.

Hors recette : HTTPS, DSM, un accès depuis une autre machine.

**Écarts à la fiche**
- La garde `mcp_gardes_lexicales` admet une ligne de plus : `config.rs` emploie `analyser_reseau`, du serveur MCP.
- L'adresse se déstructure dans le corps des fonctions, non dans leur signature, que la garde `audit_acteur_garde` ne savait pas lire.
- `/0` se contrôle avant les bits d'hôte : `10.0.0.1/0` reçoit ainsi la bonne cause.
- L'étape 2 du manuel fait lire l'adresse dans l'avertissement ; `ip=` sert au contrôle final.
- `premiers-pas.tex` : le cas du proxy non déclaré se dit sans le mot, « selon l'installation », avec renvoi au manuel d'administration.
- Règles R4708 à R4719 ajoutées à `77-17-inventaire-regles.md`.
- `sprint-status.yaml` n'est pas touché. Aucun PDF commité ; les deux manuels se compilent, sans référence indéfinie au manuel d'administration.

## Change Log

- **2026-12-29, revue de code, passe 3, ciblée** (Sonnet ; 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW) : revue terminée. Les cinq LOW, au texte du manuel, corrigés par l'orchestrateur et contrôlés par `textes_coherents` et une compilation hors dépôt. Tendance de la revue : 2, 1, 0 constats au-dessus de LOW (Sonnet, Opus, Sonnet).
- **2026-12-29, remédiation de la revue de code, passe 2, ciblée** (0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW). Texte seul : ni code de production, ni test. Prémisses relues au code (`errors.rs`, `client()`, les deux Compose) ; aucun constat réfuté. M1 et L1 à L6 corrigés, et la marche à suivre raccourcie, à la demande du coordinateur.
  - M1 : l'essai par `curl` part de la machine de Kesh ; la réponse doit contenir `INVALID_CREDENTIALS`, et la nouvelle ligne `ip=` ne pas donner l'adresse inventée. Le critère ne dépend plus de l'adresse d'où part l'essai.
  - L1, L2 : contrôle de la ligne de démarrage dès l'application ; avertissement écrit depuis le redémarrage. L3, L4 : une phrase pour le conteneur et l'autre machine, jamais la passerelle ; `sudo` sur Synology. L5 : `configuration.tex` renvoie à la marche à suivre. L6 : répétition retirée du README de `kesh-api`.
  - Une seule issue pour tout échec : ne rien déclarer, ou retirer la variable ; la limite reste commune, mais elle protège. Le tableau à trois colonnes devient une liste de causes.
  - Contrôles : `textes_coherents`, `configuration_transmise` et `mcp_matrice_manuel` verts (125 tests) ; manuel d'administration compilé hors dépôt, sans renvoi indéfini, pages relues à l'image.
- **2026-12-29, remédiation de la revue de code, passe 1** (0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW), en un lot. Branche rebasée sur la base du jour, où les sept rouges de `date_du_jour_garde` sont corrigés. Chaque prémisse relue au code ; aucun constat réfuté. Aucune règle changée, rien sous `mcp/`.

  | Constat | Sort |
  |---|---|
  | M1, proxy qui ne pose pas l'en-tête | corrigé : le manuel fait vérifier que le proxy le pose, contrôler par une adresse inventée, et retirer la variable si le contrôle échoue ; le chapitre de DSM y renvoie. Reproduit en recette (point 6) |
  | M2, adresse de l'avertissement tenue pour sûre | corrigé : redémarrer, comparer l'adresse à celle du proxy, issue écrite quand l'avertissement manque. Écart avec la correction proposée : sans avertissement, on ne déclare rien, car le proxy ne pose pas l'en-tête |
  | L1, programmes de la machine de Kesh | corrigé au chapitre du serveur MCP et à celui de l'installation |
  | L2, port lié et proxy sur une autre machine | corrigé : la liste ne vaut que sur la même machine ; ce qu'il faudrait ouvrir sinon est dit |
  | L3, « son réseau » | corrigé : message de refus, `.env.example`, manuel, README de `kesh-api`. Le motif des bits d'hôte propose d'abord l'adresse seule |
  | L4, portée de l'avertissement | corrigé, `configuration.tex` |
  | L5, niveau du journal | corrigé, règle R4721 |
  | L6, `/64` | corrigé, `securite.tex` |
  | L7, couverture | trois tests : `une_entree_illisible_a_droite_compte_le_proxy`, `la_trace_porte_l_adresse_reelle_non_l_inventee`, `le_binaire_dit_les_proxys_de_confiance`. `l_avertissement_ne_cite_aucune_valeur_recue` reste tel quel : la preuve est `dix_demandes_un_seul_avertissement` |

  Contrôles : `cargo fmt` et clippy sur tout le workspace sans erreur ; 443 tests ciblés de `kesh-api`, tous verts, gardes comprises ; trois mutations, chacune rouge (entrée illisible sautée, entrée la plus à gauche, appel retiré de `main.rs`) ; manuel d'administration compilé hors dépôt, sans renvoi indéfini. Suite complète non rejouée depuis.
- **2026-12-29, développement** : voir Dev Agent Record. À relire en revue de code.
- **2026-12-29, quatre LOW de la passe 3** (Sonnet ; 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW), corrigés dans le texte : portée de « le compilateur les refuse » ; mutation des cinq routes ; exemple `192.168.1.5` situé ; angle mort de la mémoire. Validation terminée.
- **2026-12-29, remédiation de la passe 2** (Opus ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW) : aucun constat réfuté.
  - M1 : type `CleAdresse`, seul accepté par les limiteurs d'adresse ; deux mutations retirées, refusées par le compilateur.
  - L1 : test de l'avertissement par une route réelle, dans son binaire ; ligne de démarrage confiée à la recette. L2 : `deux_proxys_en_chaine_rendent_le_client`. L3 : bits d'hôte contrôlés avant la normalisation, `/0` après. L4 : exemple `192.168.1.5`, au lieu de la passerelle. L5, L6, L7 : marche à suivre, diagnostic et lieux du manuel. L8, L9 : angles morts écrits, sans code ; recette avant le manuel.
- **2026-12-29, remédiation de la passe 1** (Sonnet ; 0 CRITICAL, 1 HIGH, 2 MEDIUM, 10 LOW) : chaque prémisse relue au code, aucun constat réfuté.
  - H1 : lecture de droite à gauche, arrêtée au premier client ; fonction à part de celle du serveur MCP, motif écrit (points 3 et 4, critère 4).
  - M1 : une seule règle, le `/64` pour toute IPv6 comptée (choix du coordinateur) ; manuel et notes.
  - M2 : chaîne entière de proxys, critère 7, test, mutation et phrase du manuel.
  - LOW : adresse écrite et clé de comptage séparées (L4) ; garde lexicale (L2) et décompte 31 → 32 (L8) corrigés ; second écart avec la décision du 2026-11-19 (L3) ; tests nommés (L5) ; manuel complété (L1, L6) ; `.env.example`, site écarté (L7) ; publication (L9). Retirés (L10) : une phrase du guide de l'API, une mutation et un test du serveur MCP.
- **2026-12-29** : fiche écrite.
