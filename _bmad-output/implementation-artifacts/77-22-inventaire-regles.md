# 77-22a, 77-22b, 77-22c : inventaire commun des chapitres « Sécurité » et « Le serveur MCP »

**Inventaire commun aux trois fiches issues de la scission de la 77-22** (décision de Guy du 2026-12-19, Q1). Chaque ligne appartient à **une seule** fiche, par la
section de ce fichier qui la porte : `## 77-22a` (`77-22a-admin-securite.md`, lignes `S01`-`S73`), `## 77-22b` (`77-22b-admin-mcp-serveur-outils.md`, lignes `M01`-`M39`,
`M41`, `M84`, `M85`), `## 77-22c` (`77-22c-admin-mcp-envois-pas-a-pas.md`, lignes `M40`, `M42`-`M83`, `M86`). Les lignes, leurs preuves, leurs classes et leurs sorts sont reprises
de l'inventaire d'origine sans changement, sauf : `S08` (réduite au comportement observable, règle de Guy du 2026-12-19 sur la sécurité) et les sorts que les
décisions Q2 à Q9 tranchent (dits « décision de Guy du 2026-12-19 »). La preuve de couverture (159 lignes, sans perte ni doublon) est au § *Décompte*. **Ajouts de la validation P1 du 2026-12-19** : `M85` et `M86` (refus et bornes omis
de la création d'une clé et des prompts) ; `S50` (cible de renvoi), `M09`, `M13`, `M36`, `M55`, `M65` et `M83` corrigées. **Remédiations de H2 (décision de Guy du 2026-12-19)** :
`M08`, `M30`, `M31`, `M33`, `M51`, `M64` et `S72` réécrites (limites de conception en comportement et geste ; défauts retirés du manuel). **Validation P2** : `S47` (même sort
que `S72`), `M08` et `M51` (gestes), `M30` et `M33` (retraits sans description), `M85` (la version invalide est un refus de la révocation et du changement de politique,
non de la création) et `M86` (le nom réservé reste à `M54`) corrigées.

Relevé de rédaction de la fiche d'origine, 2026-12-19, à `8a53d2e04` (`origin/main`, v0.27.0 et les Epics 84 et 104 fusionnés). Chaque ligne abrège une affirmation de
`securite.tex` (237 lignes, lignes `Snn`) ou de `le-serveur-mcp.tex` (312 lignes, lignes `Mnn`), contrôlée au code, à la configuration ou au manuel (fichier et ligne ;
une fonction ou une constante nommée quand la ligne bouge). Chemins relatifs à `crates/kesh-api/src/` sauf mention contraire. Aucun chapitre n'est encore réécrit. Aucune
installation jetable n'a été montée : rien ici n'est « éprouvé », tout est lu. Ce qui n'a pas été relu porte « à relire (étape 0) ».

**Classes** : *vraie* (le code ou le compose la tient) ; *fausse* (le code dit le contraire) ; *inexacte* (vraie en partie) ; *périmée* (vraie autrefois) ; *promesse non tenue*
(ni le code ni une mesure ne la fondent) ; *doublon* (vraie, mais déjà écrite ailleurs : le chapitre renvoie) ; *non établie* (le dépôt ne la prouve pas) ; *hors manuel*
(version, issue, loi, nom de tiers, date de recette : guide, points 13 et 14). **Sort** : *garde* (réécrite dans la section nommée, avec un marqueur), *garde (marqueur
conservé)* (règle déjà marquée par une story livrée), *renvoi* (une phrase et un `\ref`, ou une mention textuelle d'un chapitre du manuel utilisateur), *retire* (sans
issue), *déménage* (va dans un autre chapitre, nommé), *étape* (geste sans marqueur). Les règles **omises** (que le code porte et que le chapitre ne dit pas) commencent
par *(omise)*.

Sections visées : `A1`…`A13` pour *Sécurité* (77-22a), `B1`…`B9b` (77-22b) et `B10`…`B17` (77-22c) pour *Le serveur MCP* (plans des trois fiches). **Marqueurs** :
`R4600`-`R4707` (77-22a), `R1900`-`R1999` (77-22b), `R2000`-`R2099` (77-22c) ; les marqueurs déjà posés (`R1270`-`R1277`, `R1272b`, `R1280`, `R1284`, `R1511`-`R1514`, `R1861`, `R1864`, `R1877`-`R1881`) sont conservés. La table des marqueurs se
dresse au développement (T0), comme pour la 77-19a : la fiche n'attribue pas de numéro ligne à ligne.

## 77-22a — Sécurité (`securite.tex`)

| N | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| S01 | Kesh « doit » être servi en HTTPS ; le HTTP est réservé « strictement au développement local » (l. 6) | **inexacte** | `config.rs:1101` (`KESH_COOKIE_SECURE`) ; `sec:servir-https` (`installation.tex:254`) ; `sec:lan-http-only` (`premier-demarrage.tex:352`) | renvoi, A1 : HTTPS hors réseau de confiance, `sec:servir-https` ; HTTP seul : `sec:lan-http-only` |
| S02 | TLS 1.2 minimum, 1.3 préféré ; suites modernes « cf. Mozilla SSL Config Generator » ; HSTS `max-age=31536000; includeSubDomains` ; certificats « Let's Encrypt (Certbot ou Caddy intégré) » (l. 11-14) | hors manuel / doublon | recette du proxy : `installation.tex:319` (`sec:reverse-proxy`), `:339` ; `docker-compose.yml:162-163` | retire les noms ; renvoi, A1, à la recette du proxy (`sec:reverse-proxy`, 77-17) |
| S03 | En-têtes `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin` « recommandés » (l. 15) | doublon / **inexacte** | `installation.tex:339-342` (Nginx, les quatre en-têtes) ; `:406-410` (Caddy, sans `Referrer-Policy`) | renvoi, A1, à la recette ; l'exemple Caddy sans `Referrer-Policy` relevé (T5) |
| S04 | *(omise)* Kesh envoie une politique de contenu (`Content-Security-Policy`) avec ses pages, et aucun autre site ne peut les afficher dans un cadre | doublon | `middleware/csp.rs:33-45, 58` ; `installation.tex:315` (R062) | renvoi, A1 ; une phrase : aucun autre site ne peut afficher les pages de Kesh dans un cadre |
| S05 | « Jamais committer `.env` dans Git ; l'ajouter à `.gitignore` » (l. 21) | vraie (conseil) | `.env` porte les secrets (`.env.example`) | garde, A2, une phrase |
| S06 | Utiliser un gestionnaire de secrets (quatre produits nommés, ou `systemd-creds`) « pour les déploiements multi-instances » (l. 22) | **promesse non tenue** / hors manuel | Kesh ne lit ses secrets que dans l'environnement (`config.rs`, `env_nonempty`) : aucune lecture de fichier secret ; « multi-instances » : une installation, une société (*Configuration*, « Une installation, une société ») ; noms de tiers | retire |
| S07 | `chmod 600 .env` (l. 23) | doublon | `installation.tex:90` ; cité par *Premier démarrage* (`sec:break-glass`, renvoi) | renvoi, A2 |
| S08 | Changer `KESH_JWT_SECRET` « tous les 6 à 12 mois » ; « une rotation invalide tous les tokens, forçant les utilisateurs à se reconnecter » (l. 24) | **fausse** (seconde moitié) / non établie (cadence) | comportement observable : après un changement du secret, **les sessions en cours reprennent au renouvellement suivant** ; lu au code, à éprouver à l'étape 0 sur une installation jetable ; le détail est versé par l'orchestrateur au dossier local de l'audit de sécurité, hors du dépôt (règle de Guy du 2026-12-19) ; aucune cadence n'a de source | garde, A2 (corrigée) : le manuel écrit le comportement (« les sessions en cours reprennent au renouvellement suivant »), rien de plus ; la cadence sort |
| S09 | *(omise)* ce qui ferme les sessions : d'un compte (changement ou réinitialisation du mot de passe, désactivation, remise par `.env`, rejeu d'un jeton, déconnexion avec un jeton déjà renouvelé) ; « rester connecté » (coupure) ; **toutes** (restauration complète) | règle omise | `routes/auth.rs:554, 786, 1202, 1841` ; `routes/users.rs:362, 437, 487` ; `auth/bootstrap.rs:361` ; `routes/admin.rs:609` ; `session_settings.rs` ; `sauvegarde-et-restauration.tex` (R2483) | garde, A3 : la liste ; Kesh n'a pas de commande dédiée, seule une restauration complète ferme toutes les sessions (renvoi) ; les clés d'API et les clés du serveur MCP ne sont pas des sessions (S81) |
| S10 | Jeton d'accès court, 15 min par défaut, en cookie `HttpOnly`, `Secure` (sauf `KESH_COOKIE_SECURE=false`), `SameSite=Strict` ; porte l'échéance d'inactivité ou l'échéance absolue (l. 32) | vraie / doublon (durée) | `routes/auth.rs:109-145` | garde, A3 ; la durée en renvoi à R910 |
| S11 | *(omise)* le cookie de renouvellement n'est envoyé qu'aux routes `/api/v1/auth` | règle omise | `routes/auth.rs:129` | **retire** (décision de Guy du 2026-12-19, Q4, recommandation acceptée : détail que l'administrateur ne voit ni ne règle) |
| S12 | Jeton de renouvellement jamais en clair (empreinte SHA-256) ; une lecture de la base ou d'une sauvegarde ne reprend pas une session ; « voir `sec:maj-0-17-4` pour un retour à la 0.17.3 » ; 30 jours = durée du cookie (l. 33) | vraie / hors manuel (version) / doublon (30 jours) | `refresh_tokens.rs:7, 30` ; `configuration.tex:275` (R911) ; `mise-a-jour-de-kesh.tex:868-889` (retour de version, déjà écrit) | garde, A3 : une lecture de la **base** ne permet pas de reprendre une session ; pour les sauvegardes anciennes, renvoi à *Sauvegarde et restauration* (R2447) ; renvoi à R911 ; la mention de version sort, sans rien déplacer |
| S13 | Rotation à chaque renouvellement ; rejeu tracé ; la rotation n'a lieu qu'à l'échéance du jeton d'accès et ne prolonge pas la session ; rejeu dans les 30 s (deux onglets) refusé sans révoquer les autres sessions (l. 34) | vraie | `routes/auth.rs:676` (`ROTATION_GRACE_SECS`), `:831` (`refresh`), `:1025` | garde, A3 |
| S14 | La déconnexion révoque le jeton de renouvellement (l. 35) | vraie | `routes/auth.rs:584` | garde, A3 : la déconnexion ferme la session ; avec un jeton déjà renouvelé, elle ferme toutes les sessions du compte |
| S15 | *(omise)* les mots de passe sont gardés en empreinte Argon2id, jamais en clair ; un utilisateur inconnu ou désactivé reçoit la même réponse qu'un mauvais mot de passe | règle omise | `auth/password.rs:1-4` ; `routes/auth.rs:433` | garde, A3 |
| S16 | *(omise)* le nom d'utilisateur se compare sans les espaces de bord et sans tenir compte de la casse ; un mot de passe vide ou fait d'espaces est refusé avant tout contrôle | règle omise | `routes/auth.rs:405-416` | garde, A3 (une puce : elle explique un refus de connexion ; décision de Guy du 2026-12-19, Q4, recommandation acceptée) |
| S17 | *(omise)* **le blocage après des échecs de connexion** : par adresse IP du pair TCP, au seuil réglé dans la fenêtre, pour la durée réglée ; un nom inconnu ou un compte désactivé compte comme un échec ; une connexion réussie efface les échecs de ce compte depuis cette adresse ; le changement de mot de passe par l'API a sa propre limite, par utilisateur et par adresse ; réponse `429` avec `Retry-After` | doublon | `routes/auth.rs` (`login`, `change_password`) ; `middleware/rate_limit.rs` ; `installation.tex` (R039) ; `configuration.tex` (R1011, R4595 à R4597) ; `depannage.tex` (R733, R734) | A4 : tout en renvoi ; ce qui compte comme un échec à *Dépannage* (R733), ce qui l'efface et la limite du changement de mot de passe à *Configuration* (R4595, R4597) |
| S18 | *(omise)* **derrière un proxy, tous les clients ont l'adresse du proxy** : quelques échecs de n'importe qui bloquent la connexion de tous pour la durée du blocage | doublon | `routes/auth.rs:386-395` ; `installation.tex:312` ; `configuration.tex:289` (R1011) | renvoi, A4 |
| S19 | *(omise)* mot de passe oublié et sa réinitialisation : un second compteur, fixe (5 demandes en 15 minutes, blocage de 30 minutes), par adresse | doublon | `lib.rs:245-251` ; `routes/auth.rs:1555, 1773` (l'emploi du lien consomme aussi une demande) ; `installation.tex:313` ; `configuration.tex:290` | renvoi, A4 |
| S20 | Durée d'inactivité : *Administration → Paramètres*, section *Session*, Administrateur seul, refusée aux clés ; 1 à 1440 min, 60 par défaut ; tracée (*Paramètres de session modifiés*, avant et après) ; propre à l'installation, une restauration ne la rend pas (l. 41) | vraie / doublon (configuration.tex:285 renvoie ici) | `installation_settings.rs:29-33` ; `session_settings.rs:102-111` ; `backup.rs:38` | garde, A5 |
| S21 | Session fermée à la dernière activité + la durée, à la seconde, sauf quatre écarts (15 s de battement ; onglet en arrière-plan ; changement du réglage ; écarts sous la seconde) ; au-delà, refus quelle que soit la durée du jeton (l. 45) | vraie | `session-idle.svelte.ts:76` ; `middleware/auth.rs:156-165` | garde, A5 ; **le paragraphe de 165 mots se coupe en une puce par écart** (`keshrefus` non : ce ne sont pas des refus) |
| S22 | Ce qui compte comme activité ; ce qui ne compte pas ; l'avertissement une minute avant (30 s pour une durée d'une minute), bouton *Continuer ma session* (l. 49) | vraie / doublon | `session-idle.svelte.ts:86` | garde la liste courte, A5 ; renvoi textuel au manuel utilisateur pour l'avertissement (une seule mention) |
| S23 | À l'échéance : déconnexion (attente jusqu'à 2 s), message « Session fermée après N minutes d'inactivité » ; sans `localStorage`, c'est le serveur qui ferme (l. 53) | vraie | `session-idle.svelte.ts:78` | garde, A5 |
| S24 | « Mise à jour » : 0.17.4, 0.17.3, ancienne variable de durée, `KESH_JWT_EXPIRY_MINUTES=480`, recharger chaque onglet (l. 57) | hors manuel / périmée | `mise-a-jour-de-kesh.tex:829-832, 866-868` (déjà en tableau), `:81` (recharger les onglets) | **périmée** : retire ; rien ne se déplace |
| S25 | Clients hors navigateur : la session ne se prolonge pas sans le battement ; « rester connecté » possible par l'API ; sinon demande ignorée sans erreur (l. 61, `R1277`) | vraie | `routes/auth.rs:1308` (`activity`) | garde (`R1277`, `R1877`), A5 |
| S26 | « Rester connecté » : échéance absolue, renouvellement qui la recopie, battement sans effet, changement de mot de passe qui la ferme ; la case à l'écran de connexion (l. 67-68, `R1271`, `R1280`, `R1284`) | vraie | `routes/auth.rs:303-349` ; `R1280`, `R1284` figurent aussi au manuel utilisateur (`premiers-pas.tex:48, 52`) | garde (marqueurs conservés), A6 |
| S27 | Réglage : interrupteur activé par défaut, durée 1 à 30 jours, 30 par défaut, hors bornes refusée, conflit de version, propre à l'installation (l. 72, `R1272`) | vraie | `installation_settings.rs:35-38` ; `session_settings.rs:120` | garde (marqueur conservé), A6 |
| S28 | Couper la fonction ferme les sessions marquées, celle de l'administrateur comprise ; jeton d'accès valable jusqu'à son terme ; réactiver ne rouvre rien ; journal (l. 76, `R1273`) ; course à la coupure (l. 88, `R1272b`) | vraie | `session_settings.rs:102` | garde (marqueurs conservés), A6 ; `R1272b` : suffixe hors du format `R###` du guide (Dc6) |
| S29 | Sans HTTPS, le jeton circule en clair (l. 80, `R1274`) ; perte ou vol d'un appareil, trois parades (l. 84, `R1275`) ; `/health` et `auth.remember_device_login` (l. 92, `R1276`) | vraie | `routes/health.rs:50-82` ; `routes/auth.rs:1046, 1060` | garde (marqueurs conservés), A6 |
| S30 | Clés d'API : pour des intégrations ; en-tête `Authorization: Bearer kesh_pat_…` sur les routes `/api/v1/*` (l. 97) | vraie | `auth/api_key.rs:32` | garde, A7 ; « IA, scripts, ETL, dashboards BI, ERP » se réduit (glossaire) |
| S31 | Gestion par *Paramètres → Clés API*, Comptable et Administrateur ; impossible par l'API (une clé ne crée pas de clé) (l. 100) | doublon | `lib.rs:1564` (`require_comptable_role`) ; `routes/api_keys.rs:98-103` | renvoi textuel, A7, au manuel utilisateur, *Gestion de votre compte* (R017 à R026) |
| S32 | *(omise)* le nom d'une clé compte 255 caractères au plus et ne peut être vide | doublon | `routes/api_keys.rs:126-135` | renvoi textuel, A7, au manuel utilisateur, *Gestion de votre compte* (R017 à R026) ; non redit |
| S33 | « Administration » : aucune route réservée à l'Administrateur n'est atteignable par une clé, quel que soit son créateur ; **liste de dix-sept familles de routes**, versions v0.10.0, v0.20.1, v0.22.0, v0.27.0 ; réponse `403 API_KEY_ADMIN_FORBIDDEN` ; passer par une session (l. 101) | vraie (règle) / hors manuel (versions) / **non établie** (liste close) | `lib.rs:339-756` (`admin_routes`, `require_admin_role` puis `require_not_pat`) | garde (`R1864`), A7 : la règle générale et un renvoi au tableau des rôles, sans liste |
| S34 | Journal d'audit fermé aux clés, lecture comprise, code `403 API_KEY_MANAGEMENT_FORBIDDEN` (« pour des raisons historiques ») ; export de souveraineté fermé (`API_KEY_OPERATION_FORBIDDEN`) ; clé d'un créateur devenu Consultation : `403 FORBIDDEN` (l. 102) | vraie | `routes/audit_log.rs:318, 455, 486` ; `routes/exports.rs:50` | garde, A7 : **un tableau `keshrefus`** des opérations fermées aux clés (S34 à S39), une ligne chacune |
| S35 | Suppression d'un import bancaire fermée aux clés ; `read` arrêtée avant en `API_KEY_READ_ONLY` ; « depuis la v0.13.2 » (l. 103) | vraie / hors manuel | `routes/bank_imports.rs:1701` | garde, A7 (tableau) |
| S36 | Création de groupes du plan fermée aux clés ; « depuis la v0.20.0 » (l. 104) | vraie / hors manuel | `routes/accounts.rs:859` (`apply_groups_checked`) | garde, A7 (tableau) |
| S37 | Pose en lot des codes TVA par défaut fermée ; lecture des propositions ouverte (l. 105) | vraie | `routes/accounts.rs:1518` (`apply_vat_defaults`) | garde, A7 (tableau) |
| S38 | Changement de mot de passe fermé aux clés ; « depuis la v0.17.5 » ; « l'interface n'a pas encore d'écran de changement de mot de passe » (l. 106) | vraie / hors manuel / **inexacte** (fin) | `routes/auth.rs:1122` | garde (`R1879`), A7 (tableau) ; l'absence d'écran se dit avec le geste : l'administrateur, à *Utilisateurs* |
| S39 | Téléchargement par l'API des deux prestataires fermé aux clés ; « depuis la v0.20.0 » (l. 107) | vraie / hors manuel | `routes/paypal_downloads.rs:83, 178` ; `routes/stripe_downloads.rs:102, 199` | garde, A7 (tableau) ; les noms des prestataires : ceux de l'interface et du chapitre `sec:paypal-api` (renvoi), non repris ailleurs |
| S40 | Une clé `read-write` peut dévalider une facture (donc supprimer son écriture), sous les neuf refus, « par un choix délibéré, aligné sur les API de facturation comparables » ; versions v0.12.1, v0.17.0, v0.17.2, v0.20.0 ; facture fournisseur repassée en brouillon, annulée comprise, doublon (l. 108) | fausse sans réserve | `lib.rs:1083, 1167` | garde, A7 : ce que fait le Comptable, **sauf les opérations du tableau** (dont gestion des clés `routes/api_keys.rs:98`, battement `routes/auth.rs:1315`, accusé en période figée `routes/invoices.rs:2035`, `journal_entries.rs:2242`) ; refus en renvoi ; « comparables » sort |
| S41 | Une clé `read-write` peut modifier ou supprimer une écriture saisie à la main, sous les mêmes gardes qu'à l'écran ; trace au nom de la clé ; « depuis la v0.13.0 » (l. 109) | vraie / doublon (gardes) | `lib.rs:845-847` | garde, A7 (avec S40) ; gardes en renvoi |
| S42 | Portée `read` (GET/HEAD/OPTIONS) ou `read-write` ; quatre choses s'écrivent malgré une lecture (rapports, dernière utilisation, PDF figé au premier téléchargement, fichier d'un lot figé) ; permission = portée ∩ rôle du créateur, administration exclue (l. 110) | vraie | `middleware/auth.rs:150` ; `auth/api_key.rs:216` | garde, A7 ; **la phrase de 140 mots se coupe** : une puce par trace |
| S43 | Une clé = une société, agit au nom de son créateur, rôle relu à chaque requête ; désactiver le créateur coupe ses clés aussitôt (l. 111) | doublon | `auth/api_key.rs:191` | renvoi textuel, A7, au manuel utilisateur, *Gestion de votre compte* (R017 à R026) ; désactivation : `sec:premier-demarrage` (R1523) |
| S44 | Seul un condensé SHA-256 est gardé ; le secret ne s'affiche qu'une fois (l. 112) | doublon | `routes/api_keys.rs:163` (`generate_pat`) | renvoi textuel, A7, au manuel utilisateur, *Gestion de votre compte* (R017 à R026) ; l'empreinte se dit en une phrase |
| S45 | Expiration facultative ; révocation immédiate ; clé « révoquée par Kesh » à la réparation d'une installation touchée par #528 (l. 113) | doublon | `repositories/companies.rs:400-450` ; `auth/bootstrap.rs:411` ; manuel utilisateur, *Gestion de votre compte* (R017 à R026) | renvoi textuel, A7 |
| S46 | Attribution au journal : une partie des gestes faits par clé s'inscrit au nom de l'utilisateur ; liste de gestes, versions v0.17.7, v0.17.8, v0.20.0 ; « Correction suivie à l'issue #431 » (l. 114) | vraie à `8a53d2e04` / hors manuel / **en cours de correction** | `utilisateur` (*Reconnaître l'auteur d'une opération*) ; CHANGELOG 0.28.0 (#431) | garde, A7 : la marque « clé API » et le renvoi ; la version sort (annexe 0.28.0) |
| S47 | « Moindre privilège » : une clé d'Administrateur n'hérite pas de l'administration ; révoquer suffit ; préférer `read` et un créateur Comptable ; dernière phrase du point (l. 118, avec une mention de version) | vraie / hors manuel (version) | S33 | garde, A7 : la révocation coupe aussitôt cet accès, sans défaire ce que la clé a écrit (contrôler le journal) ; une restauration peut la réactiver (R2485, renvoi) ; dernière phrase retirée (décision du 2026-12-19) |
| S48 | Encadré « Dans quelle version ? Depuis la v0.10.0 » : jusqu'à la v0.9.0, une clé d'Administrateur atteignait l'administration ; KF-036, #167 (l. 121-123), encadré imbriqué dans un autre | **périmée** / hors manuel | #167 fermée ; seule la dernière version est corrigée et la montée directe vaut six mois (CLAUDE.md) ; la v0.10.0 est hors de toute fenêtre | retire (aucune entrée d'annexe : hors fenêtre) |
| S49 | Guide d'intégration « fourni dans le dépôt à `docs/api-external.md` » (l. 126) | vraie / **inexacte pour le lecteur** | `docs/api-external.md` ; jumeaux : `migrer-depuis-un-autre-logiciel.tex:55`, `gestion-de-votre-compte.tex:108` | garde, A7 : renvoi au guide de l'API par son adresse publique au tag de la release (G19) (décision de Guy du 2026-12-19, Q5, recommandation acceptée) |
| S50 | Le serveur MCP ne passe pas par l'API ; une clé d'API donnée à un agent lit sans validation ni journal MCP ; les clés MCP sont un autre type (l. 126-128) | vraie / doublon | `le-serveur-mcp.tex:71` (`sec:mcp-garanties`) | renvoi, A7, une phrase vers `sec:mcp-garanties` (posée par la 77-22b) |
| S51 | RBAC par route « via un middleware Tower (Axum) » ; « pas de rôles custom dynamiques v0.1 » (l. 132) | vraie / hors manuel (version, noms techniques) | `middleware/auth.rs:176` (rôle lu au jeton) ; `routes/users.rs:360` ; `premier-demarrage.tex:447` (R1516) | garde, A8 : trois rôles fixes ; en session, un changement de rôle prend effet au renouvellement (renvoi R1516) ; pour une clé, à chaque requête |
| S52 | Tableau résumé des rôles (l. 134-146, `R1511`-`R1514`) | vraie (77-19a) | `lib.rs:339, 762, 1568` | garde (marqueurs `R1511`-`R1514`), A8 ; la TVA en détail va en A10 |
| S53 | Journal d'audit : « 187 des 195 routes à verbe mutant », exemples, réparation hors route ; trois exemptions, cinq routes sans écriture, « 187 + 3 + 5 = 195 » ; connexion « rester connecté » seule ; mot de passe changé ; rejeu ; export distinct ; limite #538 ; versions v0.13.0 ; issues #528, #542, #538 (l. 152, `R1270`) | vraie / hors manuel | `audit_route_registry.rs:1630-1668` ; `securite.tex:155` | garde (`R1270`), A9 ; **deux motifs gardés, chacun une seule fois** : « 202 des 210 routes à verbe mutant » et « 202 + 3 + 5 = 210 » ; versions et issues sortent |
| S54 | Contrainte « insert-only » : aucune route ne modifie, ne supprime ni ne vide la table sur une installation finalisée ; « La formulation antérieure… » (l. 156) | vraie / hors manuel (historique) | `lib.rs:1545-1552` (lecture seule) ; `kesh-seed/src/lib.rs:590-640` | garde, A9 ; la phrase sur la formulation antérieure sort |
| S55 | Champs de la table (onze noms de colonnes) ; consultation par l'API (liste, vocabulaire, CSV) et par l'écran *Administration → Journal d'audit*, Comptable et Administrateur, refusée aux clés, ne filtre que votre société, ne s'inscrit pas (l. 157) | vraie / doublon (écran) | `lib.rs` (`comptable_routes` : `/audit-log*`) ; `routes/audit_log.rs:318, 455, 486` ; écran et filtres : manuel utilisateur, *Traçabilité et journal d'audit* | garde, A9 : qui consulte, refus des clés ; les noms de colonnes **sortent** (décision de Guy du 2026-12-19, Q4, recommandation acceptée) ; l'écran en renvoi textuel |
| S56 | Décomptes de TVA : qui lit, qui crée, dépose, supprime un brouillon, rouvre (Administrateur, motif), rectificatif, concordance annuelle, pièces (aucune suppression), écriture de décompte, référence de paiement, paiement rapproché ; actions d'audit ; « art. 70 LTVA » (l. 158, 1 phrase de plusieurs centaines de mots) | vraie à `8a53d2e04` / hors manuel (loi) / doublon partiel (manuel utilisateur, chapitre de la TVA) | `lib.rs` (`comptable_routes` : `/vat-returns*`, `POST /vat-returns/{id}/settlement`, `PUT …/payment`) ; `lib.rs` (`admin_routes` : réouverture) ; `audit_labels.rs` | garde, A10 en tableau (Q3) ; la loi sort ; les gestes entrés avec la 0.32.0 en S80 |
| S57 | Kesh ne purge jamais une entrée ; la conservation reste à votre charge (`sec:conserver-livres`) ; import bancaire supprimable sans transaction rapprochée, trace `bank_import.deleted` ; « depuis la v0.13.2 » (l. 159) | vraie / doublon | `conformite-legale-suisse.tex:51` (`sec:conserver-livres`) | renvoi, A9, à `sec:conserver-livres` ; une phrase |
| S58 | Titre « Intégrité des supports modifiables (OLICo Art. 9) » ; « au regard de ce que l'OLICo Art. 9 al. 1.b attend » (l. 162-165) | hors manuel (loi) | décision Q2 de la 77-23 (aucune citation de loi au manuel d'administration) | retire les citations ; titre neuf « Ce qui protège les écritures » ; étiquette `sec:supports-modifiables` conservée |
| S59 | Verrou de période : arrête toute écriture datée de la période, suppression et modification comprises ; déverrouillage Administrateur seul, motif, journal ; remède de l'annulation d'un lettrage figé, ordre des exercices, TVA, versions v0.13.0, v0.21.0 ; `books.restored` (l. 168) | vraie / doublon (détail) / hors manuel | `lib.rs:638` (déverrouillage, Administrateur), `:947` (pose, Comptable et clé `read-write`) | garde, A11 : qui pose, qui déverrouille, motif, trace ; le détail en renvoi |
| S60 | Gel de compte : deux bornes, pose par Admin, Comptable et clés `read-write`, levée Administrateur seul avec motif, traces `account.frozen`, `account.unfrozen`, `account.freeze_restored` (l. 169) | vraie / doublon | manuel utilisateur, *Geler un compte* ; `lib.rs:645, 798` (levée et pose) | garde, A11 : qui pose, qui lève ; renvoi pour le reste |
| S61 | Décompte de TVA déposé : fige ce qu'il compte (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN`), Administrateur compris ; seule la réouverture lève le gel (l. 171) | vraie / doublon | manuel utilisateur, chapitre de la TVA ; `errors.rs:3964` | renvoi, A11 (une phrase) |
| S62 | Une écriture se modifie tant que l'exercice est ouvert, sous conditions ; chaque modification tracée avant et après ; « CO Art. 958f » ; suppression dans le même cadre ; numéro jamais réattribué (l. 172) ; deux voies de disparition d'une écriture (l. 174) | vraie / hors manuel (loi) / doublon | `conformite-legale-suisse.tex:29, 51` ; manuel utilisateur, *Écritures comptables* | renvoi, A11, à C2 et C3 ; la loi sort |
| S63 | `audit_log` alimenté à chaque écriture « (condition 1) » ; SHA-256 par fichier dans `metadata.json` de l'export « (condition 1 renforcée) » ; `created_at` « (condition 2) » ; « documentation des procédures dans ce manuel et dans le journal de bord (conditions 3 et 4) » (l. 175-178) | vraie (faits) / **promesse non tenue** (conditions) / **non établie** (« journal de bord ») | `exports/metadata.rs:16` (empreinte par CSV) ; même retrait que la 77-23 (P3, « conditions 1-4 satisfaites ») ; aucun « journal de bord » n'est fourni par Kesh | garde, A11 : l'empreinte des fichiers de l'export ; **retire** les « conditions » et le journal de bord |
| S64 | Réserve 1 : journal inaltérable sur une installation en service ; l'import d'une sauvegarde **fusionne** les entrées ; n'importer que ses propres sauvegardes ; coïncidence d'identifiants (#541), v0.17.2 (l. 182-190) | vraie à `8a53d2e04` / hors manuel / **en cours** | `backup.rs:1315-1345` ; `repositories/journal_entries.rs:1830` (lecture du journal, #541) | garde, A9 (réserves) : l'import fusionne sans doubler les entrées identiques ; sans issue ni version |
| S65 | Réserve 1 (suite) : la réinitialisation de démonstration efface la table et inscrit `installation.reset` ; refusée sur une installation finalisée ; « garantie portée par l'application, non par le SGBD » ; points d'entrée de test sous `KESH_TEST_MODE` (l. 191-197) | vraie / doublon | `kesh-seed/src/lib.rs:596-603` ; `premier-demarrage.tex:382` (R1211) ; `configuration.tex:501` (`sec:sortir-demonstration`) | garde, A9 : la table effacée et sa trace ; le reste en renvoi ; « SGBD » devient « la base » |
| S66 | Réserve 2 : l'empreinte SHA-256 est calculée et conservée par vous ; « bonne pratique, supérieure à beaucoup de pratiques courantes » ; compléter par un archivage tiers ou un horodatage qualifié (l. 200-205) | vraie (principe) / **non établie** (comparatif) | aucune source pour « supérieure à » | garde, A11, sans le comparatif |
| S67 | La signature électronique qualifiée « LSCSE (QES) » n'est pas requise par l'OLICo (« interprétation p. ex. du législateur ») ; Kesh ne signe pas ses exports (l. 209) | hors manuel (loi, avis juridique) / doublon | `conformite-legale-suisse.tex:22` (« Kesh ne signe pas ses exports ») | retire l'avis ; renvoi à C1 |
| S68 | Pare-feu minimal, six commandes d'un outil nommé (SSH, 80 « redirect to HTTPS », 443) (l. 214-223) | hors manuel (outil tiers) / non établie (la redirection 80 → 443 dépend du proxy) | guide, point 14 ; décision Q6 | garde, A12 : le principe (n'ouvrir que l'accès d'administration et le port du proxy) ; les commandes et le nom de l'outil **sortent** (décision de Guy du 2026-12-19, Q6) |
| S69 | Un pare-feu de l'hôte ne filtre pas un port publié par Docker ; les compose ne publient que le port de l'application ; ne jamais publier 3306 (l. 226) | vraie | `docker-compose.yml:162-163` ; `docker-compose.prod.yml:183-186` ; (`docker-compose.dev.yml:62` publie la base en boucle locale) | garde, A12 : « les compose **d'installation** ne publient que le port de l'application » ; renvoi à *Installation* |
| S70 | Mises à jour automatiques de l'hôte (outil nommé) ; surveiller les failles de Docker et de MariaDB (l. 232-234) | vraie (conseil) / hors manuel (outil) | guide, point 14 | garde, A13, sans nom d'outil (décision de Guy du 2026-12-19, Q6) |
| S71 | « Souscrire aux annonces de sécurité Kesh (label `security` sur les issues GitHub) » (l. 235) | **promesse non tenue** | relevé du 2026-12-19 (`gh label list`, sans étiquette `security`) ; aucun `SECURITY.md` à `079a2c095` | retire ; A13 renvoie aux notes de version de chaque release (renvoi à *Mise à jour*, sans URL nouvelle) |
| S72 | *(omise)* une requête refusée met quand même à jour la dernière utilisation de la clé | règle omise (déjà dans S42) | S42 | garde, A7 (fusion avec S42) ; l'autre moitié de la règle d'origine : **retirée du manuel, renvoyée à l'audit de sécurité (décision de Guy du 2026-12-19)**, comme S47 |
| S73 | Les variables de sécurité, citées çà et là (`KESH_JWT_SECRET`, `KESH_COOKIE_SECURE`, `KESH_JWT_EXPIRY_MINUTES`, `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS`, `KESH_RATE_LIMIT_*`, `KESH_PASSWORD_MIN_LENGTH`, `KESH_PUBLIC_BASE_URL`) | doublon | *Configuration* : `configuration.tex:96` (R909), `:141-187`, `:214-222`, `:273-283` | renvoi, A2 à A4 : **aucune valeur ni borne redite** (AC5) |
| S74 | *(omise)* le changement de son mot de passe se fait d'un bloc (mot de passe, journal, fermeture des sessions, session neuve) ; en cas d'échec, rien ne change (l. 36, `R1878`) | vraie (neuve) | `routes/auth.rs:1114-1200` ; CHANGELOG 0.30.0 (#958) | garde (marqueur conservé), A3 |
| S75 | *(omise)* désactiver un compte ou réinitialiser son mot de passe ferme ses sessions dans le même geste ; le jeton d'accès émis vit jusqu'à son échéance ; un compte désactivé ne change plus son mot de passe (l. 37, `R1881`) | doublon en partie | `routes/users.rs` ; `routes/auth.rs:1114-1200, 1767` ; CHANGELOG 0.30.0 | garde (marqueur conservé), A3 ; les gestes de l'administrateur en renvoi (R1521, R1523) |
| S76 | *(omise)* le jeton de renouvellement ne voyage que par le cookie ; un client hors navigateur le renvoie par `Cookie` ou dans le corps (l. 66, `R1877`) | vraie (neuve) | `routes/auth.rs:109-135` ; CHANGELOG 0.29.0 (#2070) | garde (marqueur conservé), A5 |
| S77 | *(omise)* la réutilisation d'un jeton ferme les sessions et s'inscrit ; Kesh observe un rejeu, non un vol (l. 155, `R1880`) | vraie (neuve) | `routes/auth.rs:1025` ; CHANGELOG 0.30.0 | garde (marqueur conservé), A3 ; l'action d'audit en A9 |
| S78 | *(omise)* une clé `read-write` joint, rattache et efface les pièces d'une écriture, sous les refus de l'écran ; une clé `read` les lit (l. 111) | vraie (neuve) | `lib.rs:861, 870, 874` ; lectures `:1609-1618` | garde, A7 ; refus en renvoi **textuel** au manuel utilisateur (*Pièces justificatives*) |
| S79 | *(omise)* seul l'administrateur mène l'assistant de configuration (`403`) ; fermé aux clés (`R1861`, `R1864`) | vraie (neuve) | `lib.rs:322-366` de `admin_routes` ; CHANGELOG 0.29.0 (#2072) | garde (marqueurs conservés), A8 |
| S80 | *(omise)* les autres gestes de TVA. Codes TVA (créer, modifier, supprimer, installer le jeu suisse) : Administrateur, fermé aux clés ; `vat_code.created`, `.updated`, `.deleted`, `.swiss_set_installed`. Réglages d'assujettissement : Administrateur ; `vat_settings.changed`. Activités et taux : Administrateur ; `vat_activity.created`, `.updated`, `.deleted`, `vat_net_rate.set`, `.deleted`. Acomptes : Administrateur ou Comptable, clé `read-write` ; `vat_instalment.created`, `.updated`, `.deleted`, et au rapprochement `.paid`, `.payment_cancelled`. Taux de TVA (créer, modifier, désactiver) : Administrateur ; `vat_rate.created`, `.updated`, `.deactivated` (ajout du développement, 2026-12-29). Codes d'une activité, créés avec leurs équivalences : Administrateur ; `vat_code.created`, et `.updated` pour un code existant qui reçoit une équivalence (`routes/vat_activities.rs`, `confirm_activity_codes` ; revues P1 et P2). Changement de mode : mêmes rôles ; `vat_transition.posted`. Recodage, appariement, code TVA d'une ligne : mêmes rôles ; `journal_entry.line_attributes_changed`. Lecture du recodage fermée à la Consultation | règle omise (activités, acomptes, changement de mode : neufs en 0.32.0) | `lib.rs:370-416, 853, 921-927, 960, 967-981` ; `routes/vat_codes.rs:1048, 1140, 1203` ; `repositories/vat_codes.rs:815` ; `routes/vat_settings.rs:537` ; `routes/vat_activities.rs:821-1099` ; `routes/vat_instalments.rs:296-504` ; `repositories/vat_mode_transitions.rs:2259` ; `repositories/line_attributes.rs:807` | garde, A10, une ligne par geste ; le refus de recoder une écriture figée est au manuel utilisateur : renvoi textuel (*Recoder la TVA des écritures existantes*), non redit |
| S81 | *(omise)* changer ou réinitialiser un mot de passe ne révoque ni les clés d'API ni les clés du serveur MCP du compte. Révoquez-les. Désactiver le compte les suspend seulement : elles reprennent s'il est réactivé | règle omise | `routes/users.rs:362-487`, `routes/auth.rs:1202, 1841` (sessions seules) ; `auth/api_key.rs:191` ; `services/cles_mcp.rs:95` ; `le-serveur-mcp.tex:243-244` (R2318, R2319) | garde, A3, une puce ; clés MCP en renvoi à `sec:mcp-cles` ; réactivation d'une clé par restauration en renvoi (R2485) |

**Relecture du 2026-12-29** (à `070d5d0ec`, la 0.32.0 en préparation). Les numéros de ligne de la colonne « Affirmation » sont ceux du chapitre du 2026-12-19 ;
ceux des lignes `S74`-`S80` et de la fiche sont ceux d'aujourd'hui. La colonne « Preuve » est relue (les lignes dont la preuve est un renvoi au manuel ou au guide gardent ce renvoi) ; les mentions « à relire (étape 0) » sont levées. Les messages cités et les épreuves restent à faire à l'étape 0 du développement.
Après la validation P1, la colonne « Sort » et la fiche font foi pour les doublons. Changées (16) : S01, S03, S04, S09, S12, S14, S25, S33, S38, S46, S52, S53, S56, S64, S65, S71. Périmées (2) : S24, S48. Gardées (55) : les autres de S01 à S73.
Neuves (8) : S74 à S81.

## 77-22b — Le serveur MCP, du serveur aux outils (`le-serveur-mcp.tex`, sections B1 à B9b)

| N | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| M01 | « Depuis la 0.16.0 », un serveur MCP ; un agent lit les livres d'une société avec une clé ; aucun outil n'écrit dans les livres ; seules écritures : trace, envoi, proposition de prompt ; désactivé par défaut ; écran *Administration → Serveur MCP*, Administrateur seul ; deux écrans voisins (l. 4) | vraie / hors manuel (version) | `kesh-db/src/entities/mcp_server_settings.rs:19` (`DEFAULT_ENABLED = false`) ; `lib.rs:472-540` (routes MCP dans `admin_routes`) ; menu : `nav-admin-mcp`, `nav-admin-mcp-sends`, `nav-admin-mcp-prompts` (fr-CH) | garde, B1 ; la version sort (0.16.0 hors fenêtre) ; « un client MCP » suivi du nom d'un client (l. 4) : le nom sort (décision de Guy du 2026-12-19, Q2) |
| M02 | Ce qu'est MCP ; JSON-RPC 2.0 sur HTTP, `POST /mcp`, un seul objet JSON, jamais de flux ; révisions `2025-11-25` servie, `2025-06-18` acceptée ; `initialize` répond `2025-11-25` à une autre demande ; sans session (aucun `Mcp-Session-Id`) (l. 8) | vraie | `mcp/mod.rs:100` (`VERSIONS_SERVIES`) ; `mcp/repartiteur.rs:181-190` | garde, B1 ; l'exemple d'un client nommé (l. 8) sort (décision de Guy du 2026-12-19, Q2) |
| M03 | « Un test de Kesh, exécuté à chaque modification du code, compare ses réponses aux exigences écrites de cette révision » (l. 8) ; de même « un test de Kesh la compare… » (l. 141) | vraie / **sans utilité pour l'administrateur** | tests `crates/kesh-api/tests/mcp_*` (à relire étape 0) | retire (ce n'est pas une règle visible ; le guide, point 15, proscrit ce qui ne sert pas le lecteur) |
| M04 | Les `instructions` remises à `initialize` (contenu résumé) (l. 8) | vraie | `mcp/textes.rs:154` (`INSTRUCTIONS`) | garde, B1, résumé en une phrase |
| M05 | Le parcours d'une requête, douze contrôles dans l'ordre, chacun avec sa réponse (l. 10-24) | vraie | `mcp/transport.rs:77-199` (étapes 1 à 10, même ordre) ; `mcp/mod.rs:93` (1 Mio), `:97` (30 s) | garde, B2 ; **la liste reste ordonnée** ; les réponses HTTP se regroupent dans le tableau de B15 (renvoi) |
| M06 | Clé : absente, inconnue, révoquée, expirée, société non servie, créateur inactif ou non Administrateur, origine refusée par sa société : même `401`, corps JSON-RPC `-32001` « Non authentifié. », `id` nul ; contrôle avant la lecture du corps (l. 17) | vraie | `mcp/textes.rs:84` ; `services/cles_mcp.rs:83-99` (`creator_active`, `ROLE_CLE_MCP`) ; `mcp/transport.rs:130-163` | garde, B2 |
| M07 | Les portées, les prompts, la validation (paragraphes d'annonce, l. 26-30) | doublon interne | B5, B6, B11, B12 | retire les annonces (guide, point 15 : aucune phrase d'annonce) ; garde la phrase « deux outils n'y passent pas » en B6 |
| M08 | Ce que Kesh garantit et ne garantit pas : pas de garantie générale de lecture seule ; connexion `READ ONLY` posée par l'application, même utilisateur de base ; `proposer_prompt` seul outil qui écrit ; un appel écrit en base ; filtre non pare-feu ; clé dispensée ; enveloppe non fiable qui aide sans empêcher ; ce qui part chez le fournisseur du modèle ; limites connues (l. 32-42) | vraie / hors manuel (issue) | `services/poignees.rs:17` ; `mcp/mod.rs:90` (`MCP_POOL_CONNEXIONS = 3`) | garde, B3, sans numéro d'issue, **en comportement et geste protecteur seuls** (limite de conception : enveloppe qui aide sans empêcher, sans scénario) ; limite gardée : « trois connexions, un appel peut attendre » seulement (Q-b), **avec son geste** (révoquer la clé d'un agent dont les appels s'accumulent ; la révocation est immédiate : M19, `crates/kesh-db/src/repositories/mcp_keys.rs:259`, la clé non révoquée est testée à chaque appel) ; second point de la rubrique : **retiré du manuel, renvoyé à l'audit de sécurité (décision de Guy du 2026-12-19)** ; « Il n'y a pas de garantie générale de lecture seule » et « aucun outil de lecture n'écrit » se réconcilient en une phrase |
| M09 | Écran : case *Serveur activé*, case *Filtre d'adresse activé*, trois listes ; enregistrement qui remplace tout ; forme canonique (`/32`, zéros, doublons) ; entrée invalide refusée et nommée ; conflit de version (l. 46) | vraie | `routes/mcp_server_settings.rs:58-61` ; à relire (étape 0) : canonisation ; **la 110-7 modifie cette ligne** (`origin/story/110-7-societe-et-reglages`) : `git diff --stat origin/main...origin/epic/110-corrections-0271` touche `McpSettingsSection.svelte` (+17) et ajoute `mcp-server-state-pending-on` et `-off` au catalogue fr-CH ; **règle visible neuve** : sous la case *Serveur activé*, l'état enregistré, puis « Modification non enregistrée … » tant que la case cochée en diffère (phrase du manuel de l'Epic 110, l. 46) | garde, B4, selon `main` à l'étape 0 (Dc5) ; **inscrire l'avis d'état enregistré / non enregistré** (texte cité mot pour mot au catalogue) |
| M10 | *(omise)* le filtre d'adresse est **activé par défaut** | règle omise | `mcp_server_settings.rs:22` (`DEFAULT_ADDRESS_FILTER_ENABLED = true`) | garde, B4 ou B7 |
| M11 | Désactivé : `/mcp` répond comme une route absente ; activation par société ; clé d'une société non activée : `401` ; adresse exacte `/mcp`, sans barre finale (`/mcp/` : page de l'application ou `405`) ; l'écran affiche l'adresse vue du navigateur (l. 49-51) | vraie | `lib.rs:1960` (`route_service("/mcp")`) ; `mcp/transport.rs:94, 143-149` ; à relire (étape 0) : `/mcp/` | garde, B4 |
| M12 | Restauration : réglages de la sauvegarde ; réinitialisation : réglages effacés, clés gardées, renvoi à `sec:onboarding-config` (l. 52) | vraie / **boucle de renvois** | `premier-demarrage.tex:383` renvoie ici (S10 de la 77-19a) ; la 77-19a demande que la 77-22 réécrive `:52` en renvoi à `sec:sortir-demonstration` | garde la règle MCP, B4 ; le renvoi vise `sec:sortir-demonstration` (Recoupements) |
| M13 | Ligne de réglages illisible ou posée hors de l'écran : serveur désactivé, écran en erreur ; version `0` : conflit permanent ; ni l'écran ni la réinitialisation ne réparent ; supprimer la ligne par SQL ; en dernier recours, restaurer (refusée pour « la 0.15.0 et d'avant ») ; commande SQL (l. 55-64) | vraie / hors manuel (version) | à relire (étape 0) : `services/serveur_mcp.rs` (lecture), `routes/mcp_server_settings.rs` (version) | garde, B4b (section « Réparer une ligne de réglages ») ; « 0.15.0 » devient « une sauvegarde d'une version qui ne porte pas ces tables » ; **à l'étape 0, s'aligner sur `epic/80-baux-loyers`** (l. 55 du chapitre, portée par la 77-22b : une table manquante ou inconnue de la version est refusée, avec renvoi au paragraphe *Compatibilité* de `sec:backup-ui-keshbackup`) ; **geste qui écrit en base** : sauvegarde d'abord (Dc8) |
| M14 | Entrée refusée par l'écran mais posée hors de l'écran (bits d'hôte, entrée invalide, plus de 64 entrées, plus de 255 caractères) : bloque tout enregistrement, désactivation comprise (l. 66) | vraie | `routes/mcp_server_settings.rs:58` (`LIST_MAX_ENTRIES = 64`), `:61` (`ENTRY_MAX_CHARS = 255`) | garde, B4b ; bornes en tableau |
| M15 | Création d'une clé : Administrateur seul ; nom, portées (aucune d'office), politique, expiration (fin du jour, heure du poste) ; secret `kesh_mcp_…` affiché une fois, condensat seul ; vider le presse-papiers (l. 70) | vraie | `auth/api_key.rs:118` (`MCP_PREFIX`) ; `frontend/src/lib/features/mcp-server/mcp-time.ts:43-44` (fin de journée locale) ; `routes/mcp_keys.rs:55` | garde, B5 |
| M16 | *(omise)* le nom d'une clé MCP compte 255 caractères au plus | règle omise | `routes/mcp_keys.rs:55` (`NAME_MAX_CHARS = 255`) | garde, B5 |
| M17 | Tableau des cinq portées et de ce qu'elles ouvrent, bloc `% mcp-portees` (l. 77-83) | vraie | `kesh-db/src/entities/mcp_key.rs:48` (`McpScope::ALL`) ; garde **G23 (b)** (`textes_coherents.rs`, `le_serveur_mcp_dit_vrai`) | garde, B5 ; **bloc et ordre conservés** (Dc7) |
| M18 | Aucune portée n'écrit dans les livres ni n'administre (l. 87) ; clé MCP n'ouvre pas `/api/v1` (`401`) ; `/mcp` ne lit ni clé d'API ni session (l. 90) | vraie | `services/cles_mcp.rs:83-85` (préfixe) ; `middleware/auth.rs` (à relire étape 0 : préfixe `kesh_mcp_` refusé) | garde, B5 |
| M19 | Révocation immédiate et définitive, offerte pour une clé expirée ; *Dernière utilisation* posée dès que la clé est reconnue, même si l'appel est refusé ensuite (l. 91-92) | vraie | `services/cles_mcp.rs:101` (`touch_last_used` après les contrôles du créateur) | garde, B5 ; préciser « reconnue » (un créateur inactif n'écrit pas la date) |
| M20 | Clé valable tant que son créateur est actif et Administrateur ; le couper ne révoque pas la clé, l'écran la montre active ; rendre l'état rouvre ; l'écran n'affiche pas le créateur (l. 93) | vraie | `services/cles_mcp.rs:94-99` | garde, B5 |
| M21 | Portée inconnue de cette version : « inconnue de cette version — jamais accordée » ; une clé sans portée connue n'ouvre rien (l. 94) | vraie | à relire (étape 0) : message fr-CH, `mcp_key.rs` | garde, B5 |
| M22 | Au journal, un appel paraît au nom du créateur, sans marque « clé API » (l. 95) | vraie / doublon | M80 | renvoi interne à B14 |
| M23 | Restauration : clés de la sauvegarde, une clé révoquée depuis redevient active ; réinitialisation : clés gardées ; réparation #528 : clés de la société effacée révoquées (l. 96) | vraie / hors manuel (issue) | `sec:reparation-installation` | garde, B5, sans numéro |
| M24 | Politique *requise* (défaut) : chaque réponse portant des données attend la validation ; échéance 24 h ; 20 envois en attente par clé ; réponse sans données part ; *dispensée* : confirmée, retour sans confirmation ; tout appel journalisé (l. 101-105) | vraie / doublon (24 h, 20) | `services/envois_mcp.rs:62, 65` | garde, B6 ; 24 h et 20 en renvoi à B11 (une seule mention, AC5) |
| M25 | Filtre : porte sur le pair TCP ; `X-Forwarded-For` lu seulement d'un mandataire déclaré, de droite à gauche ; ignoré sinon ; `Forwarded` et `X-Real-IP` jamais lus (l. 109) | vraie | `mcp/reseau.rs:8, 76, 117-160` | garde, B7 |
| M26 | Refusé : route absente ; filtre activé et liste vide : personne ; désactivé : tous (l. 112-113) | vraie | `mcp/transport.rs:94-96` ; `mcp/reseau.rs` (`decider`) | garde, B7 |
| M27 | Entrée invalide : ignorée en plage, coupe le serveur en mandataire (filtre activé ou non), l'écran le montre activé ; « Sur une installation à plusieurs sociétés, la clé d'une société ainsi coupée… » (l. 114) | vraie | `mcp/reseau.rs:117-125` (`analyser_reseau` des mandataires) ; garde **G18** (fragments « Sur une installation à plusieurs sociétés, la clé d'une société ainsi coupée » et « quand elle vient d'une adresse qu'une autre société servie admet », `textes_coherents.rs:1929-1936`) | garde, B7 ; **les deux fragments gardés mot pour mot** (Dc7) |
| M28 | Plages par défaut, bloc `% mcp-reseaux-defaut` ; `100.64.0.0/10` « celle des VPN de type Tailscale » non admise (l. 115-119) | vraie / hors manuel (nom de tiers) | `mcp_server_settings.rs:26` (sept réseaux) ; garde **G23 (a)** (bloc exact, `100.64.0.0/10` hors bloc dans `sec:mcp-filtre`) | garde, B7 ; bloc conservé ; « Tailscale » devient « un réseau privé virtuel qui emploie cette plage » |
| M29 | `0.0.0.0/0` et `::/0` ; mandataire `/0` ; adresse mappée IPv6 lue en IPv4, gardée telle quelle à l'écran ; réseau mappé de préfixe ≥ 96 ; avertissement d'une entrée qui admet une famille entière (l. 120) | vraie | `mcp/reseau.rs` (`analyser_reseau`, `to_canonical`) ; avertissement : à relire (étape 0), écran `McpServer…svelte` | garde, B7 ; la phrase de plus de 60 mots se coupe en puces |
| M30 | Passages retirés, voir le dossier local | hors manuel | dossier local | passages retirés, voir le dossier local (T5b, AC12) |
| M31 | « Ce que le filtre ne garantit pas » : derrière un mandataire, Kesh voit le mandataire ; passerelle `172.17.0.1` ; adresses privées admises par défaut ; ne filtre que si le mandataire est déclaré et pose `X-Forwarded-For` ; Nginx le pose, « Traefik » (deux fois) et le proxy de DSM non éprouvés ; adresse de conteneur non fixe ; ne jamais déclarer la passerelle (l. 125) | vraie / hors manuel (Traefik retiré du manuel d'administration, décision de Guy du 2026-12-08, 77-17 F10) | recette Nginx : `installation.tex` (`sec:reverse-proxy`) ; `sec:synology-proxy` | garde, B7 (`keshwarning`), **sans Traefik**, limite de conception en comportement et geste protecteur seuls (déclarer le mandataire, jamais la passerelle) ; le catalogue de l'écran (`mcp-server-guarantee-proxy`) nomme encore Traefik, gardé par G23 (c) : relevé, non modifié (T5) |
| M32 | Le filtre ne remplace ni pare-feu ni VPN ; **ne pas activer le serveur sur une installation exposée à Internet** (l. 127) | vraie (consigne) | `/mcp` sur le même port (`lib.rs:1960`) | garde, B7 |
| M33 | `Origin` : concerne les requêtes venues d'un navigateur ; un client sans `Origin` n'est pas concerné, « le client nommé n'en envoie pas (observé avec ce client, sa version) » ; origines propres (`KESH_PUBLIC_BASE_URL`, sous-chemin retiré, valeur invalide retirée en silence ; `localhost`, `127.0.0.1`, `[::1]` au port de Kesh) ; *Origines admises* ; pas de CORS, `OPTIONS` → `405` (l. 132) | vraie / hors manuel (client nommé, version du client) | `mcp/reseau.rs` (`origine_admise`) ; `mcp/transport.rs:99-112` | garde, B8, sans nom ni version de client (décision de Guy du 2026-12-19, Q2), sans nom de scénario d'attaque (H2) ; passages retirés, voir le dossier local (T5b, AC12) |
| M34 | Origine refusée par toutes : `403` avant la clé ; `Origin` répété : `403` ; origine refusée par la seule société de la clé : `401` d'une clé inconnue (« admise par une autre société servie --- reçoit le 401 ») (l. 135-136) | vraie | `mcp/transport.rs:105-112, 151-163` ; garde **G18** (fragment « admise par une autre société servie --- reçoit le 401 ») | garde, B8 ; **fragment gardé mot pour mot** |
| M35 | « Depuis la 0.16.0 », outils de lecture et `proposer_prompt` ; portées ; outil hors portée = outil inconnu (l. 141) | vraie / hors manuel | `mcp/registre.rs` | garde, B9, sans version |
| M36 | Tableau des vingt et un outils (19 outils du registre, `mcp/registre.rs:63`, plus `kesh_lire_envoi` et `proposer_prompt` : 21 rangées du bloc), bloc `% matrice-mcp` (l. 148-170) | vraie | garde `mcp_matrice_manuel` (`crates/kesh-api/tests/mcp_matrice_manuel.rs:37-41`) | garde, B9 ; **bloc conservé tel quel** (Dc7) ; les cellules longues (`kesh_bilan`, `kesh_balance`) peuvent se raccourcir si la garde le permet (à relire, étape 0) |
| M37 | Ce que Kesh rend : en-tête fixe puis JSON ; textes propres de `kesh_lire_envoi`, `proposer_prompt`, erreurs ; « depuis la 0.17.0 », aucun contenu structuré (#811), « à confirmer avec le client nommé sur la 0.17.0 » ; montants en chaîne décimale (#812) ; `delaiInstructionS` ; enveloppe `nonFiable` ; invisibles codés ; plafond 24 Kio (l. 174) | vraie / hors manuel (versions, issues, client) / **non établie** (« à confirmer ») | `mcp/textes.rs:167, 171` ; #811 et #812 fermées ; `services/envois_mcp.rs:55` | garde, B9 ; le « à confirmer » sort (ni promesse ni règle) ; paragraphe coupé en puces |
| M38 | Masquage sans `contacts:read` : IBAN et QR-IBAN du créancier, adresse d'envoi ; texte « (masqué : portée contacts:read requise) » ; noms des tiers non masqués (libellés écrits par Kesh) ; IBAN pas une donnée du contact ; champs libres non masqués ; la séparation n'est pas une protection des données au sens large (l. 176) | vraie | `mcp/textes.rs:179` ; `mcp/sortie.rs:349` (`PORTEE_DES_TIERS`) | garde, B9b (« Ce qui est masqué ») ; « encaissement » devient « règlement » (glossaire) |
| M39 | Contacts : champs servis, rien de masqué ; pièces : métadonnées seulement, ni fichier ni QR ; « leur contenu viendra dans une version ultérieure » ; IBAN, référence et montant recopiés dans la facture fournisseur créée (l. 178) | vraie / **promesse non tenue** (« viendra ») | `mcp/outils/` (à relire étape 0 : `kesh_pieces`) | garde, B9b ; « viendra dans une version ultérieure » **retire** |
| M41 | Ce qui n'est pas servi (décompte de TVA, rapports des journaux et analytiques, règlements, exports) ; grand livre compte par compte ; tranches ; bilan et compte de résultat refusés au-delà d'environ 60 comptes (l. 182) | vraie | `mcp/registre.rs` (liste fermée) ; seuil : à relire (étape 0) | garde, B9 |
| M84 | *(omise)* un Comptable ne voit pas l'entrée de menu *Serveur MCP* ni celle des envois | à relire | la règle est dite pour les prompts (M56) ; « un rôle ne voit pas ce qu'il ne peut faire » (décision de Guy du 2026-12-15) | à relire (étape 0) ; garde, B1 si vraie |
| M85 | *(omise)* refus de la création d'une clé MCP : nom requis ; nom de plus de 255 caractères ; aucune portée ; portée inconnue (liste des portées admises) ; expiration pas dans le futur ; expiration au-delà du 9999-12-31 (UTC) ; politique de validation inconnue (« required » ou « exempt » attendu) ; **et, à la révocation et au changement de politique seulement** : version invalide (entier au moins égal à 1) | règle omise | `routes/mcp_keys.rs:139-207, 265-281` (`validate_name`, portées, `expiration_stockable`, politique, à la création) ; `routes/mcp_keys.rs:215-220` (`validate_version`), appelée l. 333 (`revoke_mcp_key`) et l. 370 (`set_mcp_key_send_validation`), non à la création ; catalogue fr-CH, `messages.ftl:2725-2732` (`admin-mcp-keys-error-*`) ; `grep -c "futur" le-serveur-mcp.tex` rend 0 | garde, B5 (en liste ou en tableau : refus et cause ; la version invalide à la révocation et au changement de politique, non parmi les refus de création) ; messages cités mot pour mot ; M16 (255 caractères) s'y fond à l'écriture |

## 77-22c — Le serveur MCP, des envois au pas à pas (`le-serveur-mcp.tex`, sections B10 à B17)

`M40` (l. 180, dans la section actuelle des outils) appartient à cette fiche : sa règle va au journal (B14).

| N | Affirmation actuelle (abrégée) | Classe | Preuve | Sort |
|---|---|---|---|---|
| M40 | Lecture seule ; consultation d'un rapport inscrite au journal, même en attente de validation ; « à partir de la 0.17.5 », `channel` et `mcp_key_id` ; lignes antérieures sans ces clés (l. 180) | vraie / hors manuel | à relire (étape 0) : `services/rapports.rs` (trace) | garde, B14 (journal) ; « lignes antérieures » s'écrit par ce que l'on voit (guide, point 13) |
| M42 | Envois : « Depuis la 0.16.0 » ; sous `requise`, rien ne part sans accord ; accusé ; relecture par `kesh_lire_envoi` (`{"envoi": n}`), mêmes octets jusqu'à l'échéance, chaque relecture journalisée ; texte de l'envoi en attente cité ; refusé, échu, inconnu : erreur (l. 186) | vraie / hors manuel (version) | `mcp/textes.rs:195-201` ; à relire (étape 0) : le texte cité contre `mcp/textes.rs` | garde, B10 |
| M43 | Écran des envois : chemin, Administrateur seul ; colonnes ; cinq états ; au plus 200 envois, sans le dire, ordre ; un envoi au-delà s'ouvre par son adresse (#773) (l. 188) | vraie / hors manuel (issue) | `kesh-db/src/repositories/mcp_sends.rs:33` (`LISTE_MAX = 200`) ; #773 ouverte | garde, B10, sans numéro |
| M44 | Détail : avis permanent ; résumé non envoyé ; texte exact et taille « N octets sur 24 576 » ; « que ce texte atteigne l'agent est à confirmer… en 0.16.0, #811 » (l. 189-193) | vraie / hors manuel / non établie | `services/envois_mcp.rs:55` | garde, B10 ; la réserve sort |
| M45 | Trois gestes : tel quel (refus si changé, *Recharger*, réponse perdue), modifier (valeur envoyée telle quelle, *Rétablir*, phrase « modifié »), refuser (contenu effacé, définitif) ; une `500` dit « annulée » sauf panne à la validation (l. 196-201) | vraie | à relire (étape 0) : `routes/mcp_envois.rs`, écran | garde, B10 ; **un tableau des trois gestes** |
| M46 | États affichés après décision ; audit `mcp_send.approved` / `refused`, jamais le contenu (l. 202) | vraie / doublon | B14 | garde, B10 ; l'action d'audit en renvoi à B14 |
| M47 | Échéance 24 h après la demande, horloge de la base ; contenu échu effacé au dépôt suivant ; 20 en attente, limite souple ; 24 Kio (24 576 octets), résumé 1 Kio ; version modifiée comptée en octets UTF-8 (l. 206-208) | vraie | `services/envois_mcp.rs:55-65` | garde, B11 (« Les limites d'un envoi »), en tableau |
| M48 | Caractères invisibles remplacés par leur code dans ce qu'on voit et ce qui part ; données ordinaires codées (sélecteur de variante, liants) ; version modifiée avec invisible refusée (l. 211) | vraie | à relire (étape 0) : `mcp/sortie.rs` (rendu), `services/envois_mcp.rs` (refus) | garde, B11 |
| M49 | Qui valide : Administrateur par sa session ; Comptable `403` ; aucune clé (clé d'API `403`, clé MCP `401`) (l. 213) | vraie | `lib.rs:503-511` (`admin_routes`, `require_not_pat`) | garde, B10 |
| M50 | Ce qui part sans validation : issues d'un outil (introuvable, erreur, délai, trop volumineux, trop d'envois), chacune dit un fait ; « il est assumé » (l. 215) | vraie | `mcp/textes.rs:135-149` | garde, B11 |
| M51 | Ce que la validation ne couvre pas : clé dispensée ; clé d'API ; agent qui pilote le navigateur ; validation humaine, caractère visible trompeur (l. 218-223) | vraie (consignes) | M08 | garde, B11, limites de conception en comportement et geste protecteur seuls, sans scénario (H2), **chacune avec son geste** (dispenser en connaissance de cause ; ne pas donner une clé d'API au même agent ; ne pas confier une session d'Administrateur à un agent ; lire le texte montré et refuser l'envoi qui paraît étrange : AC15 de la 77-22c) ; la clé d'API qui contourne la validation s'écrit **une fois**, en B3 (77-22b) ; B11 y renvoie (Dc3 ; choix de la scission, qui suit l'ordre d'écriture b puis c) |
| M52 | Envois dans la sauvegarde complète (le fichier est un secret), restaurés avec leurs clés ; hors de l'export global ; réinitialisation : effacés (l. 225) | vraie | `kesh-db/src/backup.rs` (table `mcp_sends`, à relire étape 0) | garde, B10 ; cité par *Premier démarrage* (`sec:mcp-envois`) |
| M53 | Prompts : « Depuis la 0.16.0 » ; consigne choisie par l'utilisateur ; `prompts/list`, `prompts/get` ; n'ouvre aucun droit ; servis à toute clé `books:read` (l. 229) | vraie / hors manuel | `mcp/prompts.rs:51, 102` | garde, B12 |
| M54 | Deux prompts standard, `kesh-developpement` et `kesh-assistant` ; suivent les versions tant que non personnalisés ; *Personnalisé* ; « Diffère du standard… » ; nom commençant par `kesh` réservé (l. 231) | vraie | `kesh-db/src/entities/mcp_prompt_standards.rs:24, 52, 72` ; `mcp_prompt.rs:415-416` (`nom_reserve` : `starts_with("kesh")`) | garde, B12 |
| M55 | *(omise)* nom d'un prompt : 1 à 64 caractères, minuscules, chiffres, `_` et `-` ; description 500 caractères au plus ; texte 16 000 au plus | règle omise | `kesh-db/src/entities/mcp_prompt.rs:38-44, 406-411` ; `mcp/textes.rs:43` (motif du schéma) | garde, B12 (tableau des bornes) ; les autres refus (nom déjà pris, description ou texte vide) sont à M86 |
| M56 | Écran des prompts : chemin, Administrateur seul (Comptable sans menu ni contenu, `403` ; clé d'API `403` ; clé MCP `401`) ; liste ; *Nouveau prompt* ; détail, bloc « Texte servi par Kesh », raisons de non-service (l. 233) | vraie | `lib.rs:520-540` | garde, B12 |
| M57 | Historique : chaque modification crée une version, rien d'effacé ; version en vigueur = dernière approuvée ; version d'administrateur approuvée à l'enregistrement ; retrait ; *Reprendre cette version* (l. 235) | vraie | à relire (étape 0) : `services/prompts_mcp.rs` | garde, B12 |
| M58 | Propositions d'un agent : `prompts:write`, `proposer_prompt`, jamais sur un nom `kesh` ; à valider, jamais servie avant ; aucune clé n'approuve ; vingt propositions par société au plus (l. 237) | vraie | `mcp_prompt.rs:50` (`PLAFOND_A_VALIDER = 20`) ; `services/prompts_mcp.rs:577` | garde, B13 (« Les propositions d'un agent ») |
| M59 | Approuver (dernière version seulement, dialogue, version lue, *Recharger*) et refuser (définitif) (l. 239) | vraie | à relire (étape 0) : `routes/mcp_prompts.rs` | garde, B13 |
| M60 | Recharger après un conflit : rien renvoyé d'office ; saisie gardée après un enregistrement refusé, perdue après un autre geste ; rechargement qui échoue ; geste écrit mais relecture échouée (l. 241) | vraie | à relire (étape 0) : écran des prompts | garde, B13 ; **cas rare** (CLAUDE.md, 2026-12-04) : une phrase par cas, pas de recette |
| M61 | La marque d'une version d'agent, texte cité ; reprendre le texte d'un agent ôte la marque (l. 243) | vraie | à relire (étape 0) : texte de la marque dans `mcp/prompts.rs` ou `services/prompts_mcp.rs` | garde, B13 ; texte cité mot pour mot |
| M62 | Invisibles refusés à l'écriture ; version qui en porte non servie, signalée ; affichage par code ; trois angles morts (l. 245) | vraie | à relire (étape 0) | garde, B12 |
| M63 | Revenir au texte standard : dialogue qui montre d'abord le texte, version *Standard* ajoutée, rien d'effacé (l. 247) | vraie | à relire (étape 0) : `routes/mcp_prompts.rs` (`/standard`, `lib.rs:540`) | garde, B12 |
| M64 | Version approuvée par mégarde : ne se défait pas ; trois parades ; audit des gestes, jamais le texte ; chaque `prompts/get` inscrit (l. 249) | vraie / doublon (audit) | B14 | garde, B13, comportement et parades seuls, sans scénario (H2) ; l'audit en renvoi à B14 |
| M65 | Prompts dans la sauvegarde complète ; standard repris au démarrage suivant ; réinitialisation : effacés, standards réinstallés, « voir le paragraphe de la réinitialisation, dans la configuration de la société (`sec:configuration`) » (l. 251) | vraie / **renvoi inexact** | le renvoi vise le chapitre *Configuration* entier ; la règle est à `sec:sortir-demonstration` (R1063 à R1069) | garde, B12 ; **seul le renvoi de la procédure change** (vers `sec:sortir-demonstration`, dont R1063 à R1069 décrivent la procédure : `configuration.tex` ne contient aucun « MCP ») ; les effets de la réinitialisation sur les prompts restent écrits en B12 |
| M66 | Ce qui est journalisé : gestes de l'écran (quatre actions) ; chaque appel d'outil (`mcp.tool_called`, champs, jamais les arguments ni les données) ; prompt servi ; décisions ; gestes des prompts ; rapport (« à partir de la 0.17.5 ») (l. 255-262) | vraie / hors manuel | `crates/kesh-api/src/audit_labels.rs` (à relire étape 0, actions `mcp*`) | garde, B14, en tableau (action, quand, ce qu'elle porte) |
| M67 | Entrée d'appel ou de prompt non écrite : rien ne part ; trace de rapport au mieux ; ce qui ne s'écrit pas (`initialize`, `ping`, listes, notifications, refus du transport) ; un appel écrit en base (l. 264) | vraie / doublon (dernière phrase = M08) | à relire (étape 0) : `mcp/repartiteur.rs` | garde, B14 ; la dernière phrase en renvoi à B3 |
| M68 | Client mal configuré : `POST` seul (`405`), `Content-Type` (`415`), 1 Mio (`413`), JSON sans flux ; `MCP-Protocol-Version` (`400`) ; en-tête répété refusé (quatre cas) ; même `401` ; notification `202`, réponse `400`, `id` ; 30 s ; « chaque emprunt ouvre une connexion MariaDB neuve » (l. 268-275) | vraie / doublon (M05) / à relire (dernier point) | `mcp/transport.rs:24-36` (`unique`), `:99-163` ; `mcp/mod.rs:93, 97` | garde, B15 : **un tableau `keshrefus`** (ce que le client reçoit, pourquoi, que faire) ; B2 y renvoie |
| M69 | Configurer un client : « Ce que la recette du 28 octobre 2026 a établi » (le client nommé et sa version, portée `local`, Kesh 0.16.0, « derrière un mandataire Traefik ») ; le reste vient de la documentation du client, non observé (l. 279) | hors manuel (date de recette, client et versions nommés, Traefik) | guide, points 13 et 14 ; décision de Guy du 2026-12-08 (Traefik) | retire le récit de recette ; aucun client nommé (décision de Guy du 2026-12-19, Q2) |
| M70 | Commande `claude mcp add --transport http --scope local kesh https://…/mcp --header "Authorization: Bearer <clé>"` (l. 281-286) | non établie / hors manuel (client nommé) | documentation d'un tiers, non relue | **retire la commande** ; B16 dit ce qu'un client doit envoyer (adresse exacte, en-tête `Authorization: Bearer`, transport HTTP), sans client nommé (décision de Guy du 2026-12-19, Q2) |
| M71 | Portée `local` écrit la clé en clair dans `~/.claude.json` ; jamais `--scope project` (fichier `.mcp.json` versionné) sauf expansion de variable ; limite de 25 000 jetons (`MAX_MCP_OUTPUT_TOKENS`) (l. 288-290) | non établie (« non observées », l. 279) / hors manuel | le chapitre le dit lui-même : « n'ont pas été observées » | une règle générale (« ne versionnez jamais la clé ; protégez le fichier où le client la garde ») ; le reste sort (décision de Guy du 2026-12-19, Q2). **Le message de l'écran** `mcp-server-secret-client` (fr-CH `messages.ftl:4491`, quatre langues) cite « § Configurer un client » et `.mcp.json` : le titre de la section **ne change pas** (Dc7), le texte de l'écran est relevé (T5) |
| M72 | Geste du shell : espace en tête sous `HISTCONTROL=ignorespace`, ou `read -rs` (l. 292) | vraie / hors manuel (outil nommé) | — | garde, B16, sans nom de shell : « que la clé ne reste pas dans l'historique de votre terminal » (décision de Guy du 2026-12-19, Q2) |
| M73 | Pas à pas : « joué » sur une démonstration « vers la 0.16.0 (le binaire annonçait 0.15.0) », le 27 octobre 2026 ; un client HTTP à la place du client ; ce qui est éprouvé ou non ; observations du 28 octobre (l. 296) | hors manuel (récit, dates, versions) | guide, points 13 et 15 | retire le récit ; B17 garde les étapes, qui décrivent l'écran actuel (Dc9) |
| M74 | Étape 1, activer : textes sous la case avant et après l'enregistrement, cités ; plages par défaut (l. 299) | vraie / doublon (plages) | à relire (étape 0) : clés fr-CH de l'écran ; plages en renvoi à B7 | étape, B17 ; textes cités relus |
| M75 | Étape 2, créer la clé : `books:read` seule, *Requise*, sans expiration ; message de création cité (il nomme « § Configurer un client ») ; *Copier*, *Fermer* (l. 300) | vraie | `messages.ftl:4491` (`mcp-server-secret-client`) | étape, B17 ; message cité mot pour mot |
| M76 | Étape 3, brancher le client : sonde en révision `2026-07-28` refusée par un `400` en texte, puis `initialize` (observé avec le client) ; `/mcp` du client non éprouvé ; onze outils sous `books:read` (l. 301) | vraie (serveur) / hors manuel (client) | `mcp/transport.rs:119-127` ; matrice : onze lignes `books:read`, `kesh_lire_envoi` compris (l. 149-168) | étape, B17 ; ce que **le serveur** répond seulement (décision de Guy du 2026-12-19, Q2) |
| M77 | Étape 4, personnaliser un prompt ; présentation dans le menu du client, commande `/mcp__<serveur>__…` (observé) (l. 302) | vraie (serveur) / hors manuel (client) | M57 | étape, B17 ; la présentation du client sort (décision de Guy du 2026-12-19, Q2) |
| M78 | Étape 5, demander une donnée : accusé cité ; « observé avec le client nommé, sa version, sur la 0.16.0… vraisemblablement… à confirmer » (l. 303) | vraie (accusé) / non établie (réserve) | accusé : à relire (étape 0) contre `mcp/textes.rs` | étape, B17 ; la réserve sort |
| M79 | Étapes 6 et 7, valider et relire : textes cités ; réserve #811 (l. 304-305) | vraie / hors manuel | à relire (étape 0) | étapes, B17 ; réserve sort |
| M80 | Étape 8, relire la trace : libellés du journal ; « les dates filtrent sur des jours de Zurich depuis la 0.18.0 » ; ligne `debug` du filtre (l. 306) | vraie / hors manuel (version) | `audit_labels.rs` ; `monitoring-et-logs.tex` (`sec:mcp-journal-filtre`) | étape, B17 ; libellés en renvoi à B14 ; « jours de Zurich » sans version (ou renvoi au manuel utilisateur, *Traçabilité*) |
| M81 | Étape 9, sauvegarder : ce que le fichier emporte (l. 307) | vraie / doublon | `sauvegarde-et-restauration.tex:792, 799` | étape, B17, renvoi |
| M82 | Étape 10, révoquer : confirmation citée ; « Révoquée le … » ; `401` sans `WWW-Authenticate` ; réaction du client non éprouvée (l. 308) | vraie / hors manuel (client) | à relire (étape 0) : message fr-CH | étape, B17 |
| M83 | Après une restauration : serveur, clés (une clé révoquée redevient active), prompts, envois ; « au parcours… non éprouvée » ; même clé, adresse qui peut changer ; tables compatibles (l. 311) | vraie / doublon (M12, M23, M52, M65) | — | renvoi, B17 : une phrase vers B4, B5, B10, B12 ; le récit sort ; `\paragraph` supprimé (structure) ; **à l'étape 0, « tables compatibles » s'aligne sur `epic/80-baux-loyers`** (l. 311 du chapitre, portée par la 77-22c : table manquante ou inconnue, renvoi au paragraphe *Compatibilité*) |
| M86 | *(omise)* refus de l'écriture d'un prompt : nom déjà pris (« Un prompt de ce nom existe déjà ») ; description vide ; texte vide (une chaîne de blancs est vide) ; version invalide | règle omise | `kesh-db/src/entities/mcp_prompt.rs:424-436` (`contenu_dans_les_bornes` : description et texte portant un caractère qui n'est pas un blanc) ; `routes/mcp_prompts.rs:343, 356, 416` ; catalogue fr-CH, `messages.ftl:2738-2748` (`mcp-prompt-*`) | garde, B12 (dans le tableau des bornes de M55, avec leur cause) ; messages cités mot pour mot ; le refus du nom réservé (commençant par `kesh`) est porté par M54, **non répété ici** (une règle, une ligne) |

## Décompte (recompté par `grep -cE '^\| [SM][0-9]{2} '` et `grep -cE '^\| [SM][0-9]{2} \| \*\(omise\)'` sur ce fichier, 2026-12-19)

- **77-22a, Sécurité** : **73 lignes** (`S01`-`S73`), dont **10 règles omises** (S04, S09, S11, S15, S16, S17, S18, S19, S32, S72 ; S11 sort par Q4).
- **77-22a, recompté le 2026-12-29** : **81 lignes** (`S01`-`S81`), dont **18 omises** ; total du fichier **167 lignes**, **24 omises**. Les chiffres qui suivent sont ceux du 2026-12-19.
- **77-22b, Le serveur MCP du serveur aux outils** : **42 lignes** (`M01`-`M39`, `M41`, `M84`, `M85`), dont **4 règles omises** (M10, M16, M85 ; M84 à relire, retirée si fausse).
- **77-22c, Le serveur MCP des envois au pas à pas** : **44 lignes** (`M40`, `M42`-`M83`, `M86`), dont **2 règles omises** (M55, M86).
- **Total** : **159 lignes** (73 + 42 + 44), **16 règles omises** (10 + 4 + 2). Recompté le 2026-12-19 après la validation P1 (qui ajoute `M85` et `M86`).
- **Règles retirées** (décision de Guy du 2026-12-19) : passages retirés, voir le dossier local. Elles restent comptées dans l'inventaire (159 lignes inchangées). **Hors des 159 lignes** : le marqueur `R053` de `monitoring-et-logs.tex`, non réattribué ; les cinq autres sites de `R053` restent (`import-bancaire`, `comptabilite-analytique`, `facturation`, `presentation-de-kesh`, `prerequis-systeme`), la numérotation n'étant pas unique dans le manuel.
- **Preuve de couverture de la scission** (2026-12-19, rejouée après H2 ; dossier `$D` = `kesh-gate-logs/e77/77-22/tmp`, hors dépôt) : l'extraction lit les seules lignes de tableau
  `^\| [SM][0-9]{2} \|` sous chaque titre `## 77-22<x> `, jamais la prose :
  ```sh
  f=77-22-inventaire-regles.md
  for s in a b c; do awk -v s="$s" '/^## /{cur=($0 ~ "^## 77-22" s " ")} cur && /^\| [SM][0-9]{2} \|/{print $2}' $f > $D/inv-$s.txt; done
  cat $D/inv-a.txt $D/inv-b.txt $D/inv-c.txt | sort > $D/inv-abc.txt
  { for i in $(seq -w 1 73); do echo S$i; done; for i in $(seq -w 1 86); do echo M$i; done; } | sort > $D/attendu.txt
  diff $D/attendu.txt $D/inv-abc.txt      # vide
  uniq -d $D/inv-abc.txt                   # vide
  grep -cE '^\| [SM][0-9]{2} \|' $f        # 159
  ```
  `wc -l` rend 73, 42 et 44 (159 au total) ; `diff` est vide (aucune ligne perdue) ; `uniq -d` est vide (aucun doublon) ; le décompte brut du fichier rend 159 (aucune
  ligne hors des trois sections). L'ensemble attendu sort de `seq`, non de l'inventaire : l'assertion n'est pas vraie par construction.
- **Faussetés, inexactitudes, promesses non tenues et réserves sans objet** (liste P1 à P16 de la fiche d'origine, répartie : P1 à P13 à la 77-22a, P14 et P16 (M37) à la 77-22b, P15 et P16 (M44, M78, M79) à la 77-22c) : S01, S03, S06, S08, S33 (liste lue comme close), S38, S40 (« comparables »), S48, S49, S63, S66, S67, S71, M39 (« viendra »), M65 (renvoi), et les réserves « à confirmer » (M37, M44, M78, M79).
- **Hors manuel** (relevé `grep -oE` du 2026-12-19, journal `kesh-gate-logs/e77/77-22/`) : `securite.tex`, 44 mentions de version, 8 d'issue (`\#167` deux fois, `\#431`, `\#528` deux fois, `\#538`, `\#541`, `\#542`), 6 citations de loi (OLICo trois fois, CO Art. 958f, LSCSE, LTVA), 13 noms de tiers distincts (dont l'outil de pare-feu, huit fois) ; `le-serveur-mcp.tex`, **23** mentions de version de Kesh (0.16.0 douze fois, 0.17.0 six fois, 0.17.5 deux fois, 0.15.0 deux fois, 0.18.0 une fois ; les autres jetons du relevé sont des adresses `0.0.0.0` et des montants), plus **8** mentions de la version du client et la révision refusée `2026-07-28`, 9 d'issue (`\#811` cinq fois, `\#528`, `\#759`, `\#773`, `\#812`), **28** mentions du client MCP nommé, 4 de Traefik, 1 d'un VPN nommé, 4 dates de recette.

## Relecture au code et marqueurs (développement, 2026-12-28, à `2e3df367f`, v0.31.0)

**Toutes les lignes M ont été relues au code de la v0.31.0** ; les mentions « à relire (étape 0) » des tableaux ci-dessus sont levées. Ce que la relecture change :

- **M84** : vraie (`+layout.svelte`, groupe `adminOnly` rendu si `isAdmin`) ; gardée en B1.
- **M09** : l'avis « Modification non enregistrée » est dans `main` (`mcp-server-state-pending-on`, `-off`) ; cité.
- **M13, M83** : les versions sortent ; renvoi au paragraphe *Compatibilité* de *Sauvegarde et restauration*.
- **M25** : règle omise ajoutée, une entrée de `X-Forwarded-For` qui n'est pas une adresse IP fait refuser le client (`mcp/reseau.rs`, `client`).
- **M41** : « le bilan n'a pas d'autre recours » est **périmée** ; un niveau de détail plus bas (`detailLevel`) réduit la réponse.
- **M42** : règle omise ajoutée, seule la clé qui a demandé un envoi le relit.
- **M45** : la nuance sur l'erreur `500` se réduit au geste : recharger, lire l'état, puis refaire au besoin.
- **M58** : règle omise ajoutée, un agent peut proposer sur un prompt écrit par l'administrateur ou retiré.
- **M64, M66** : inexactes ; une proposition d'agent s'inscrit comme appel de `proposer_prompt`, et le refus d'un prompt jamais approuvé ne porte pas son nom (`routes/mcp_prompts.rs`, détail d'audit d'un refus). Les deux s'écrivent en B14.
- **M68** : règles omises ajoutées, `500` quand la base cesse de répondre pendant le contrôle de la clé, et route absente quand les réglages ne se lisent pas (`mcp/transport.rs`).
- **M80, M81** : étapes de B17 en renvoi ; le jour de Zurich est au manuel utilisateur (*Traçabilité*).
- **Revue P1** : M11 et M68, un serveur désactivé, un filtre qui refuse ou une base muette rendent `405` à un `POST` (`ServeDir`) ; M41, l'agent lit le montant réglé, le reste dû et la date de paiement ; M08, une clé d'API `read-write` modifie les livres ; M13, relevé avant suppression et base externe ; M39, M40, M66 complétées.
- Sans marqueur, retirées ou réduites à une étape : M03, M30, M69, M70, M73, M77, M80, M81.

**Marqueurs** : la plage `R1900`-`R2099` n'étant plus libre, le chapitre emploie **`R2300`-`R2378`** (79 marqueurs : 41 pour la 77-22b, 38 pour la 77-22c). Un marqueur couvre une ligne d'inventaire dans une section et peut se répéter.

### Marqueurs de la 77-22b

| Marqueur | Ligne | Section |
|---|---|---|
| `R2300` | M01 | B1 |
| `R2301` | M84 | B1 |
| `R2302` | M02 | B1 |
| `R2303` | M04 | B1 |
| `R2304` | M05 | B2 |
| `R2305` | M06 | B2 |
| `R2306` | M08 | B3 |
| `R2307` | M09 | B4 |
| `R2308` | M10 | B4 |
| `R2309` | M11 | B4 |
| `R2310` | M12 | B4 |
| `R2311` | M14 | B4 |
| `R2312` | M13 | B4b |
| `R2313` | M14 | B4b |
| `R2314` | M17 | B5 |
| `R2315` | M18 | B5 |
| `R2316` | M15 | B5 |
| `R2317` | M19 | B5 |
| `R2318` | M20 | B5 |
| `R2319` | M21 | B5 |
| `R2320` | M23 | B5 |
| `R2321` | M85 | B5 |
| `R2322` | M16 | B5 |
| `R2323` | M24 | B6 |
| `R2324` | M07 | B6 |
| `R2325` | M26 | B7 |
| `R2326` | M25 | B7 |
| `R2327` | M28 | B7 |
| `R2328` | M29 | B7 |
| `R2329` | M31 | B7 |
| `R2330` | M27 | B7 |
| `R2331` | M32 | B7 |
| `R2332` | M33 | B8 |
| `R2333` | M34 | B8 |
| `R2334` | M36 | B9 |
| `R2335` | M35 | B9 |
| `R2336` | M41 | B9 |
| `R2337` | M37 | B9 |
| `R2338` | M38 | B9b |
| `R2339` | M39 | B9b |
| `R2367` | M22 | B14 |

### Marqueurs de la 77-22c

| Marqueur | Ligne | Section |
|---|---|---|
| `R2340` | M45 | B10 |
| `R2341` | M49 | B10 |
| `R2342` | M44 | B10 |
| `R2343` | M42 | B10 |
| `R2344` | M43 | B10 |
| `R2345` | M46 | B10 |
| `R2346` | M52 | B10 |
| `R2347` | M47 | B11 |
| `R2348` | M48 | B11 |
| `R2349` | M50 | B11 |
| `R2350` | M51 | B11 |
| `R2351` | M53 | B12 |
| `R2352` | M56 | B12 |
| `R2353` | M57 | B12 |
| `R2354` | M54 | B12 |
| `R2355` | M63 | B12 |
| `R2356` | M65 | B12 |
| `R2357` | M55 | B12 |
| `R2358` | M86 | B12 |
| `R2359` | M62 | B12 |
| `R2360` | M58 | B13 |
| `R2361` | M59 | B13 |
| `R2362` | M64 | B13 |
| `R2363` | M61 | B13 |
| `R2364` | M60 | B13 |
| `R2365` | M66 | B14 |
| `R2366` | M40 | B14 |
| `R2368` | M67 | B14 |
| `R2369` | M68 | B15 |
| `R2370` | M82 | B15 |
| `R2371` | M71 | B16 |
| `R2372` | M72 | B16 |
| `R2373` | M74 | B17 |
| `R2374` | M75 | B17 |
| `R2375` | M76 | B17 |
| `R2376` | M78 | B17 |
| `R2377` | M79 | B17 |
| `R2378` | M83 | B17 |

## Marqueurs de la 77-22a (développement, 2026-12-29)

`securite.tex` emploie **105** marqueurs neufs, `R4600` à `R4707` sauf `R4618` (retiré à la revue P1), `R4700` et `R4701` (retirés à la revue P2), et garde ses **22** marqueurs antérieurs sur leur règle (`R1270` à `R1277`, `R1272b`, `R1280`,
`R1284`, `R1511` à `R1514`, `R1861`, `R1864`, `R1877` à `R1881`), soit **127** marqueurs distincts (`langage-clair.py structure`). Un marqueur peut se répéter.

| Marqueur | Ligne | Section |
|---|---|---|
| `R4600` | S01 | A1 |
| `R4601` | S04 | A1 |
| `R4602` | S05 | A2 |
| `R4603` | S08 | A2 |
| `R4604` | S10 | A3 |
| `R4605` | S12 | A3 |
| `R4606` | S13 | A3 |
| `R4607` | S13 | A3 |
| `R4608` | S14 | A3 |
| `R4609` | S09 | A3 |
| `R4610` | S09 | A3 |
| `R4611` | S75 | A3 |
| `R4612` | S81 | A3 |
| `R4613` | S81 | A3 |
| `R4614` | S15 | A3 |
| `R4615` | S15 | A3 |
| `R4616` | S16 | A3 |
| `R4617` | S16 | A3 |
| `R4619` à `R4622` | S20 | A5 |
| `R4623` à `R4627` | S21 | A5 |
| `R4628` à `R4629` | S23 | A5 |
| `R4630` | S30 | A7 |
| `R4631` | S49 | A7 |
| `R4632` | S42 | A7 |
| `R4633` | S40 | A7 |
| `R4634` | S40, S41 | A7 |
| `R4635` | S78 | A7 |
| `R4636` | S40, S41 | A7 |
| `R4637` | S44 | A7 |
| `R4638` | S34 | A7 |
| `R4639` | S31 | A7 |
| `R4640` | S40 | A7 |
| `R4641` | S34 | A7 |
| `R4642` | S35 | A7 |
| `R4643` | S36 | A7 |
| `R4644` | S37 | A7 |
| `R4645` | S39 | A7 |
| `R4646` | S40 | A7 |
| `R4647` | S35 | A7 |
| `R4648` | S34 | A7 |
| `R4649` | S42, S72 | A7 |
| `R4650` à `R4653` | S42 | A7 |
| `R4654` à `R4655` | S47 | A7 |
| `R4656` | S46 | A7 |
| `R4657` | S51 | A8 |
| `R4658` | S54 | A9 |
| `R4659` à `R4660` | S65 | A9 |
| `R4661` à `R4663` | S64 | A9 |
| `R4664` à `R4665` | S56, S80 | A10 |
| `R4666` à `R4669` | S80 | A10 |
| `R4670` à `R4679` | S56 | A10 |
| `R4680` à `R4683` | S80 | A10 |
| `R4684` à `R4689` | S56 | A10 |
| `R4690` | S59 | A11 |
| `R4691` | S60 | A11 |
| `R4692` | S61 | A11 |
| `R4693` à `R4695` | S59, S60 | A11 |
| `R4696` | S63 | A11 |
| `R4697` | S66 | A11 |
| `R4698` | S69 | A12 |
| `R4699` | S71 | A13 |
| `R4702` | S53 | A9 |
| `R4703` | S80 | A10 |
| `R4704` à `R4706` | S56 | A10 |
| `R4707` | S59 | A11 |

- **Par un marqueur antérieur** : S25 et S76 (`R1277`, `R1877`), S26 à S29 (`R1271` à `R1276`, `R1272b`, `R1280`, `R1284`), S33 (`R1864`), S38 (`R1879`), S52
  (`R1511` à `R1514`), S53 et S57 (`R1270` ; la purge en renvoi), S74 (`R1878`), S75 (`R1881`), S77 (`R1880`), S79 (`R1861`, `R1864`).
- **En renvoi ou en conseil, sans marqueur** : S02, S03, S07, S17, S18, S19, S22, S32, S43, S45, S50, S55, S62, S68, S70, S73.
- **Retirées** : S06, S11, S24, S48, S58, S67. S63 et S71 le sont en partie : les « conditions » et l'étiquette d'annonce sortent.
- **Corrigées** : S01, S03, S08, S33, S38, S40, S49, S66 (comparatif retiré).
- **Précisions sorties, sans sort écrit jusqu'ici** (comparaison paragraphe par paragraphe avec l'ancien chapitre, revue P2) : le signal d'activité qui croise un
  renouvellement (S21, cas rare) ; le message affiché quand le navigateur refuse le stockage local (S23) ; `/health` qui répond encore `200` si le réglage ne se lit pas
  (S29) ; le conseil d'un créateur Comptable (S47, sans effet : l'administration est fermée à toute clé) ; le détail des entrées de la configuration initiale (S53) ;
  la consultation du journal, qui ne s'y inscrit pas (S55). Rétablies au chapitre : le jeton `accessToken` d'un programme (S33) et l'entrée du PDF figé (S42).
