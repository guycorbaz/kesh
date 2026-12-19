# Story 77-22 : Manuel d'administration, « Sécurité » et « Le serveur MCP » (#1507)

Status: superseded

**Fiche remplacée le 2026-12-19** (décisions de Guy du 2026-12-19, courriel de 13 h 58, « D'accord avec tes recommandations » : Q1 à Q9 ci-dessous) : la story est
scindée en `77-22a-admin-securite.md` (*Sécurité*, A1 à A12 et A9b, lignes `S01`-`S73`, `R1800`-`R1899`, validée après l'entrée de l'Epic 110 dans `main`, avec la
v0.27.1), `77-22b-admin-mcp-serveur-outils.md` (*Le serveur MCP*, B1 à B9b, `M01`-`M39`, `M41`, `M84`, `R1900`-`R1999`) et `77-22c-admin-mcp-envois-pas-a-pas.md`
(*Le serveur MCP*, B10 à B17, `M40`, `M42`-`M83`, `R2000`-`R2099`). L'inventaire `77-22-inventaire-regles.md` devient l'inventaire commun des trois fiches, en trois
sections nommées ; la preuve de couverture (157 lignes, `diff` vide) est à son § *Décompte*. Ce fichier est conservé pour mémoire et ne se développe plus.

*Fiche rédigée le 2026-12-19 (Opus 5.5) selon le gabarit des fiches 77-19a, 77-23 et 77-24, dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp`
(partie de `origin/main` à `8a53d2e04` : v0.27.0, puis les Epics 84 et 104). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production,
aucun changement d'API.** Aucune compilation, aucun gate, aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py`
(lecture seule, journaux dans `kesh-gate-logs/e77/77-22/`) et les preuves sont des lectures de code, citées avec leur ligne dans `77-22-inventaire-regles.md` ;
ce qui n'a pas été relu est dit « à l'étape 0 ». Clé de `sprint-status.yaml` : `77-22-admin-securite-mcp`. **La fiche propose sa propre scission (Q1)** : elle
couvre les deux chapitres pour que le Project Lead tranche sur pièce ; si la scission est retenue, elle se découpe en 77-22a, 77-22b et 77-22c sans réécrire
l'inventaire (chaque ligne porte déjà sa section).*

## Story

En tant qu'administrateur qui expose Kesh à son réseau ou à Internet, je veux savoir ce que Kesh protège lui-même (sessions, mots de passe, blocage des connexions,
clés d'API, droits des rôles, journal d'audit) et ce qui reste à ma charge (HTTPS, secrets, pare-feu, mises à jour de l'hôte), afin de ne compter sur aucune
protection que Kesh n'offre pas.

En tant qu'administrateur qui branche un agent IA, je veux comprendre ce que le serveur MCP laisse lire, à qui, depuis où, et ce que je valide avant que les données
partent, afin de ne rien laisser sortir de mes livres sans le vouloir.

En tant que relecteur, je veux que chaque règle des deux chapitres soit prouvée au code ou retirée, et que chaque refus, borne et droit visible s'écrive une fois,
afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Deux chapitres du manuel d'administration, **entiers**, et eux seuls (A9 et A10 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Octets | Étiquettes à conserver (citées ailleurs, relevé du 2026-12-19) |
|---|---|---|---|
| `securite.tex` | 237 | 56 987 | `sec:auth-jwt` (`depannage.tex:139`, `mise-a-jour-de-kesh.tex:434`), `sec:duree-inactivite` (`configuration.tex:285`, `depannage.tex:137`, `mise-a-jour-de-kesh.tex:437, 460, 476`, `sauvegarde-et-restauration.tex:874`), `sec:rester-connecte` (`configuration.tex:272, 285`, `mise-a-jour-de-kesh.tex:92`), `sec:api-keys` (`premier-demarrage.tex:418, 447, 474`, `mise-a-jour-de-kesh.tex:343, 358, 674`), `sec:rbac-permissions` (`premier-demarrage.tex:429`), `sec:conformite-audit` (`conformite-legale-suisse.tex:37, 47`, `administration/annexes.tex:48`), `sec:supports-modifiables` (`mise-a-jour-de-kesh.tex:356`, `sauvegarde-et-restauration.tex:821`), `sec:firewall` (`prerequis-systeme.tex:115`) |
| `le-serveur-mcp.tex` | 312 | 72 430 | `sec:mcp` (`mise-a-jour-de-kesh.tex:542`), `sec:mcp-activer`, `sec:mcp-cles`, `sec:mcp-envois`, `sec:mcp-prompts` (`premier-demarrage.tex:383`, `sauvegarde-et-restauration.tex:792, 799`, `mise-a-jour-de-kesh.tex:55, 60`), `sec:mcp-filtre` (`installation.tex:314`, `monitoring-et-logs.tex:199`), `sec:mcp-outils` (`mise-a-jour-de-kesh.tex:507`) ; et les étiquettes internes `sec:mcp-fonctionnement`, `sec:mcp-validation`, `sec:mcp-origin`, `sec:mcp-journal`, `sec:mcp-erreurs`, `sec:mcp-client`, `sec:mcp-brancher` |

**Titres cités hors du manuel, à garder mot pour mot** : « Le serveur MCP », « Comment fonctionne le serveur MCP », « Les outils du serveur MCP et leurs portées »
(manuel utilisateur, `l-agent-ia-et-le-serveur-mcp.tex:10, 15-16, 56-57`, cité par son texte, sans `\ref`) ; « Configurer un client » (message de l'écran
`mcp-server-secret-client`, `crates/kesh-i18n/locales/fr-CH/messages.ftl:4491`, et ses trois sœurs). Changer un de ces titres obligerait à toucher le manuel
utilisateur ou quatre catalogues : hors périmètre (Dc7).

**Étiquettes à poser** : `sec:securite` sur le `\section` de *Sécurité* (pour la note « chapitres réécrits ») ; une par section nouvelle citée par un `\ref`
(`sec:blocage-connexion`, `sec:mcp-reparer-reglages`, `sec:mcp-masquage`, `sec:mcp-propositions`, `sec:tva-droits` ; libres sur `docs/manual` de `HEAD`, relevé du
2026-12-19). `sec:mcp` reste sur le `\section` de *Le serveur MCP*.

**Plus** : une ligne de la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`) ; les entrées de l'annexe « Ce qui a changé, version par version »
(`utilisateur/annexes.tex`, `sec:evolutions-par-version`) pour les mentions retirées qui tombent dans la fenêtre (Dc10) ; `77-22-inventaire-regles.md`.

**Hors périmètre** : les variables `KESH_*` et leurs bornes (*Configuration*, R909 à R916, R982 à R1000, 77-18) ; la recette du proxy et ses en-têtes
(*Installation*, `sec:reverse-proxy`, `sec:servir-https`, 77-17) ; la trace du filtre d'adresse (*Monitoring et logs*, `sec:mcp-journal-filtre`, R001 à R054,
77-23) ; la conformité, la conservation et les deux voies de disparition d'une écriture (*Conformité légale suisse*, C1 à C3, R201 à R259, 77-23) ; la
procédure du mot de passe perdu et la gestion des utilisateurs (*Premier démarrage*, `sec:break-glass`, `sec:gerer-utilisateurs`, 77-19a) ; la restauration
(77-20) ; les consignes de montée (*Mise à jour de Kesh*, `sec:maj-0-17-4`, 77-21) ; le manuel utilisateur (aucun `\ref` vers lui, on écrit « manuel
utilisateur, chapitre … ») ; le code et les catalogues de l'écran.

**Marqueurs `% R…`** : **`R1800`-`R1899`** pour *Sécurité*, **`R1900`-`R2099`** pour *Le serveur MCP*. Relevé du 2026-12-19 :
- le plus grand marqueur de `main` est **`R1748`** (`grep -rhoE "% R[0-9]+" docs/manual/fr | sort -t R -k2 -n | tail -3` : R1746, R1747, R1748) ;
- réservés en plus, et évités : **`R1756`-`R1770`** (consigne de l'orchestrateur) ; les fiches de l'Epic 110 (`origin/epic/110-corrections-0271`) annoncent
  `R1743`, `R1748`-`R1751` (110-7), `R1758`-`R1770` (110-4, 110-6), `R1280` et `R1758` (110-8) ; les fiches 110-1, 110-2, 110-3, 110-5 et 110-9 n'en annoncent aucune ;
- sur toutes les refs distantes (`git grep` de `docs/manual` et des fiches 77-* et 110-* sur chaque `refs/remotes/origin/*`), aucun `R1771` ou au-delà, aucun
  `R18xx`, `R19xx` ni `R2xxx` (journal `kesh-gate-logs/e77/77-22/marqueurs-refs.log`).
- **Marqueurs déjà posés, conservés tels quels** : `R1270`-`R1277`, `R1272b`, `R1280`, `R1284` (stories 2067a et 2067b, sessions et « rester connecté », v0.27.0) et
  `R1511`-`R1514` (tableau des rôles, 77-19a). `R1280` et `R1284` figurent aussi au manuel utilisateur (`premiers-pas.tex:45, 49`) : règle écrite une fois par manuel,
  pour deux lecteurs (même cas que `R1211`, Dc10 de la 77-19a).
- **Si la scission (Q1) est retenue** : 77-22a `R1800`-`R1899`, 77-22b `R1900`-`R1999`, 77-22c `R2000`-`R2099`.

## Contexte relevé (à `8a53d2e04`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999`) :

  | Fichier | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure | `\paragraph` | Sous-sections | Marqueurs |
  |---|---|---|---|---|---|---|---|---|---|
  | `securite.tex` | 260 | 98 | 165 mots (l. 45) | 10 | 1 (« relance », l. 101) | 11 | 0 | 11 | 3 distincts relevés par l'outil (15 posés) |
  | `le-serveur-mcp.tex` | 418 | 144 | 93 mots (l. 296) | 6 | 1 (« encaissement », l. 176) | 41 | 28 | 13 | 0 |

  Pour mémoire, la 77-19a portait 188 phrases et 33 au-dessus du seuil, et a demandé cinq passes de validation : ces deux chapitres en portent **678 et 242**.
- **Mentions hors manuel** (détail au décompte de l'inventaire) : 44 versions, 8 issues, 6 citations de loi et 13 noms de tiers dans `securite.tex` ; 23 versions
  de Kesh, 8 versions du client, 9 issues, 28 mentions du client MCP nommé, 4 de Traefik et 4 dates de recette dans `le-serveur-mcp.tex`. Tout sort du corps
  (guide, points 13 et 14 ; décision Q2 de la 77-23 pour les lois).
- **Bilan de l'inventaire** : **157 lignes** (73 `S`, 84 `M`), dont **14 règles omises** ; seize faussetés, inexactitudes, promesses non tenues ou réserves sans
  objet (tableau suivant). Recompté par `grep -cE` (décompte en fin d'inventaire).
- **Ce que les deux chapitres mélangent** : *Sécurité* tient à la fois des conseils d'hôte sans lien avec Kesh (gestionnaires de secrets, outil de pare-feu), des
  règles de droit (rôles, clés), des règles de traçabilité qui appartiennent au manuel utilisateur (verrou de période, gel de compte, TVA déposée) et des consignes de
  montée (0.17.3, 0.17.4) ; ses paragraphes portent jusqu'à 165 mots par phrase. *Le serveur MCP* est exact et gardé par trois tests, mais il raconte deux recettes
  datées, nomme son client vingt-huit fois et réserve « à confirmer » ce que nul ne confirmera.

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| P1 | « Une rotation [de `KESH_JWT_SECRET`] invalide tous les tokens existants, forçant les utilisateurs à se reconnecter » (S08, l. 24) | **fausse** : les sessions en cours reprennent au renouvellement suivant (comportement observable ; détail versé au dossier local de l'audit de sécurité, règle de Guy du 2026-12-19) | corrigée dans la 77-22a |
| P2 | « Souscrire aux annonces de sécurité Kesh (label `security` sur les issues GitHub) » (S71, l. 235) | **promesse non tenue** : aucune étiquette `security` (`gh label list`, 2026-12-19), aucun `SECURITY.md`, aucun canal d'annonce | moyenne : l'administrateur attend des alertes qui ne viendront pas |
| P3 | Utiliser un gestionnaire de secrets « pour les déploiements multi-instances » (S06, l. 22) | **promesse non tenue** : Kesh ne lit ses secrets que dans l'environnement ; une installation porte une société ; quatre noms de tiers | faible |
| P4 | « Le mode HTTP plain doit être réservé strictement au développement local » (S01, l. 6) | **inexacte** : le HTTP sur un réseau de confiance est une voie documentée (`sec:lan-http-only`, R093) | faible : contradiction entre chapitres |
| P5 | `Referrer-Policy` « recommandé », absent de la recette du proxy (S03, l. 15) | **inexacte** : le chapitre recommande ce que la recette qu'il cite ne pose pas | faible |
| P6 | « L'interface n'a pas encore d'écran de changement de mot de passe » (S38, l. 106) | **inexacte** : l'administrateur change le sien depuis sa ligne d'*Administration → Utilisateurs* (77-19a, R1309) | faible |
| P7 | Liste de dix-sept familles de routes d'administration fermées aux clés (S33, l. 101) | **non établie comme liste close** : elle omet la durée de session, le serveur MCP, les sauvegardes ; la règle tient pour **toute** route d'administration (`lib.rs:677-685`) | moyenne : un lecteur peut croire qu'une route non citée est ouverte |
| P8 | « Par un choix délibéré, aligné sur les API de facturation comparables » (S40, l. 108) | **non établie** : comparaison sans source | aucune |
| P9 | Encadré « Dans quelle version ? Depuis la v0.10.0 » (S48, l. 121-123) | **périmée** : vaut jusqu'à la v0.9.0, hors de toute version prise en charge | aucune |
| P10 | Guide d'intégration « fourni dans le dépôt à `docs/api-external.md` » (S49, l. 126) | **inexacte pour le lecteur** : un administrateur Docker n'a pas le dépôt (77-23, P4) | faible |
| P11 | « (condition 1) », « (condition 2) », « (conditions 3 et 4) » ; « documentation des procédures… dans le journal de bord » (S63, l. 175-178) | **promesse non tenue** : correspondance avec la loi sans code (même retrait que la 77-23, P3) ; Kesh ne fournit aucun « journal de bord » | moyenne : affirmation de conformité |
| P12 | « Bonne pratique… supérieure à beaucoup de pratiques courantes » (S66, l. 202) | **non établie** | aucune |
| P13 | La signature qualifiée « n'est pas requise par l'OLICo… (interprétation « p. ex. » du législateur) » (S67, l. 209) | **avis juridique** : retiré comme à la 77-23 (F3) ; « Kesh ne signe pas ses exports » est à C1 | faible |
| P14 | `kesh_pieces` : « leur contenu viendra dans une version ultérieure » (M39, l. 178) | **promesse non tenue** : aucune story planifiée ne le porte dans ce chapitre (le manuel ne décrit que la dernière version) | aucune |
| P15 | « La réinitialisation… voir le paragraphe de la réinitialisation, dans la configuration de la société (`sec:configuration`) » (M65, l. 251) | **renvoi inexact** : il vise le chapitre entier ; la règle est à `sec:sortir-demonstration` | aucune |
| P16 | Réserves « à confirmer avec Claude Code sur la 0.17.0 », « vraisemblablement », « non éprouvé » (M37, M44, M78, M79, et l. 279-308) | **sans objet** : ni règle ni promesse ; #811 est fermée ; le manuel décrit ce que fait Kesh, non ce qu'un client tiers fait ou ferait | aucune |

Retirées aussi, sans être fausses : les citations de loi (OLICo, CO, LSCSE, LTVA : S56, S58, S62, S67), les versions et numéros d'issue du corps, les noms de tiers
(gestionnaires de secrets, outil de pare-feu, outil de mises à jour, fournisseur de certificats, générateur de configuration TLS, Traefik, le VPN nommé), les deux
récits de recette datés (M69, M73). Ni issue ni ligne de dette : règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve).

## Décisions de la fiche (à confirmer par la validation)

- **Dc1 — Plan de *Sécurité*** : douze sections (plus A9b), trois parties chacune (le concept, comment faire, règles et limites) ; un concept par section (guide § 5).

  | # | Section | Contenu | Lignes de l'inventaire |
  |---|---|---|---|
  | A1 | Servir Kesh en HTTPS | ce que Kesh fait (politique de contenu de ses pages, refus d'être encadré) et ce que fait le proxy (TLS, certificat, HSTS, autres en-têtes) : **renvoi** à `sec:servir-https` et `sec:reverse-proxy` ; HTTP seul sur un réseau de confiance : renvoi à `sec:lan-http-only` | S01-S04 |
  | A2 | Protéger les secrets | `.env` hors du dépôt, `chmod 600` en renvoi ; changer le secret des sessions **coupe les jetons d'accès, pas les sessions** (P1) ; ce qui ferme les sessions d'un compte, et l'absence d'un geste qui les ferme toutes (S09, angle mort) ; variables en renvoi à *Configuration* | S05-S09, S73 |
  | A3 | Les sessions (`sec:auth-jwt`) | jeton d'accès, cookie, renouvellement, rejeu, déconnexion ; mots de passe en empreinte ; la connexion d'un compte inconnu ou désactivé répond comme un mauvais mot de passe | S10-S16 |
  | A4 | Le blocage après des échecs de connexion (`sec:blocage-connexion`, **neuve**) | règle omise : par adresse, compteur en mémoire, `429` ; **derrière un proxy, un blocage touche tout le monde** ; le second compteur, fixe, du mot de passe oublié ; valeurs en renvoi à R912 à R914 | S17-S19 |
  | A5 | La durée d'inactivité (`sec:duree-inactivite`) | réglage, exactitude (les quatre écarts **en puces**), ce qui compte, l'échéance, clients hors navigateur (`R1277`) ; **le paragraphe « Mise à jour » déménage** à *Mise à jour de Kesh* (S24) | S20-S25 |
  | A6 | Les sessions prolongées (`sec:rester-connecte`) | `R1271` à `R1277`, `R1272b`, `R1280`, `R1284` conservés, texte réécrit en langage clair sans changer la règle | S26-S29 |
  | A7 | Les clés d'API (`sec:api-keys`) | créer, portée, périmètre, stockage, expiration ; **la règle générale « aucune route d'administration »** et un renvoi au tableau des rôles (P7) ; **un tableau `keshrefus`** des opérations fermées aux clés (S34 à S39) ; ce que fait une clé `read-write` en une phrase, les refus en renvoi ; les traces qu'une lecture écrit, en puces ; aucune limite de débit ; l'attribution au journal selon `main` à l'étape 0 (Dc5) ; le guide de l'API (Q5) | S30-S50, S72 |
  | A8 | Les rôles (`sec:rbac-permissions`) | phrase d'ouverture réécrite (« trois rôles fixes, contrôlés à chaque requête ») ; tableau `R1511`-`R1514` conservé, relu contre les routes entrées depuis (Epics 70, 80, 84, 104 selon `main`) | S51-S52 |
  | A9 | Le journal d'audit (`sec:conformite-audit`) | ce qui s'inscrit (`R1270`, **phrase gardée par `audit_route_registry`**), ce qui ne s'inscrit pas, insert-only, qui consulte, les deux réserves (import qui fusionne, réinitialisation qui vide), conservation en renvoi | S53-S55, S57, S64, S65 |
  | A9b | Les décomptes de TVA : droits et traces (`sec:tva-droits`, **neuve**) | le paragraphe de la l. 158, en **tableau** (geste, rôles, clés, action d'audit), sans loi (Q3) | S56 |
  | A10 | Ce qui protège les écritures (`sec:supports-modifiables`) | qui lève un verrou de période et un gel de compte (Administrateur, motif, trace), qui pose un gel ; empreinte des fichiers de l'export, à conserver par vous ; tout le reste en renvoi (manuel utilisateur ; *Conformité légale suisse*, C2 et C3) | S58-S63, S66, S67 |
  | A11 | Le pare-feu de l'hôte (`sec:firewall`) | n'ouvrir que l'accès d'administration et le port du proxy ; **un pare-feu de l'hôte ne filtre pas un port publié par Docker** ; MariaDB jamais publiée ; les deux compose en renvoi (Q6) | S68-S69 |
  | A12 | Tenir l'hôte et Kesh à jour | système, Docker, MariaDB ; les notes de version de chaque release, en renvoi à *Mise à jour de Kesh* (P2) | S70-S71 |

- **Dc2 — Plan de *Le serveur MCP*** : dix-sept sections, trois parties chacune ; les `\paragraph` disparaissent (28) ; les blocs gardés restent (Dc7).

  | # | Section | Contenu | Lignes |
  |---|---|---|---|
  | B1 | Le serveur MCP (`sec:mcp`) et son fonctionnement (`sec:mcp-fonctionnement`) | ce qu'est MCP, le protocole, sans session, les instructions remises ; désactivé par défaut ; les trois écrans, Administrateur seul | M01-M04, M84 |
  | B2 | Le parcours d'une requête | la liste ordonnée des contrôles (`transport.rs:77-199`) ; les réponses HTTP en renvoi au tableau de B15 | M05-M06 |
  | B3 | Ce que Kesh garantit, et ce qu'il ne garantit pas | lecture seule par la connexion, ce qu'un appel écrit, ce qui part chez le fournisseur du modèle, l'enveloppe qui aide sans empêcher, limites connues **sans numéro** | M07-M08 |
  | B4 | Activer le serveur (`sec:mcp-activer`) | l'écran, la forme canonique, le filtre activé par défaut (règle omise), l'adresse exacte, restauration et réinitialisation (renvoi corrigé vers `sec:sortir-demonstration`) | M09-M12 |
  | B4b | Réparer une ligne de réglages (`sec:mcp-reparer-reglages`, **neuve**) | ligne illisible ou de version 0, entrée refusée posée hors de l'écran, bornes en tableau, la commande SQL ; **sauvegarde d'abord** (Dc8) | M13-M14 |
  | B5 | Les clés du serveur MCP (`sec:mcp-cles`) | créer (nom de 255 caractères au plus : omise), portées (**bloc `% mcp-portees` conservé**), révoquer, dernière utilisation, créateur actif et Administrateur, portée inconnue, restauration | M15-M23 |
  | B6 | La politique de validation (`sec:mcp-validation`) | requise ou dispensée ; ce qui passe outre (deux outils) ; les bornes en renvoi à B11 | M24, M07 |
  | B7 | Le filtre d'adresse (`sec:mcp-filtre`) | pair TCP, mandataires déclarés, en-têtes jamais lus ; plages par défaut (**bloc `% mcp-reseaux-defaut` conservé**, `100.64.0.0/10` hors bloc, sans nom de VPN) ; familles entières ; aucune limite de débit ; l'avertissement « ce que le filtre ne garantit pas », **sans Traefik** ; jamais exposé à Internet ; **fragments G18 gardés** | M25-M32 |
  | B8 | L'en-tête Origin (`sec:mcp-origin`) | ce qu'il protège, origines propres, origines admises, `403` ou `401` selon l'étape (**fragment G18 gardé**), sans client nommé | M33-M34 |
  | B9 | Les outils et leurs portées (`sec:mcp-outils`) | **bloc `% matrice-mcp` conservé** ; ce que Kesh rend, en puces ; ce qui n'est pas servi | M35-M37, M41 |
  | B9b | Ce qui est masqué (`sec:mcp-masquage`, **neuve**) | masquage sans `contacts:read`, ce qui ne l'est pas, contacts et pièces, sans promesse de version future (P14) | M38-M39 |
  | B10 | Valider un envoi (`sec:mcp-envois`) | l'accusé, l'écran, **un tableau des trois gestes**, qui valide, sauvegarde et réinitialisation | M42-M46, M49, M52 |
  | B11 | Les limites d'un envoi | échéance, nombre en attente, tailles (tableau), caractères invisibles, ce qui part sans validation, ce que la validation ne couvre pas | M47-M48, M50-M51 |
  | B12 | Les prompts (`sec:mcp-prompts`) | standards, bornes du nom, de la description et du texte (omises), l'écran, l'historique, invisibles, revenir au standard, sauvegarde (renvoi corrigé, P15) | M53-M57, M62-M63, M65 |
  | B13 | Les propositions d'un agent (`sec:mcp-propositions`, **neuve**) | proposer, approuver, refuser, recharger (cas rares en une phrase chacun), la marque, l'approbation par mégarde | M58-M61, M64 |
  | B14 | Ce qui est journalisé (`sec:mcp-journal`) | **tableau** action, quand, ce qu'elle porte ; ce qui ne s'écrit pas ; une entrée non écrite arrête la réponse | M40, M66-M67 |
  | B15 | Ce que voit un client mal configuré (`sec:mcp-erreurs`) | **tableau `keshrefus`** (réponse, pourquoi, que faire) | M68 |
  | B16 | Configurer un client (`sec:mcp-client`, **titre conservé**) | ce qu'un client doit envoyer ; ne jamais versionner la clé ; protéger le fichier où le client la garde ; historique du terminal (Q2) | M69-M72 |
  | B17 | Brancher un agent, pas à pas (`sec:mcp-brancher`) | les dix étapes, sans récit de recette ni observation d'un client ; « Après une restauration » en une phrase de renvoi | M73-M83 |

- **Dc3 — Une règle s'écrit une fois** (guide, point 15 ; décision de Guy du 2026-12-15). Ce que *Configuration*, *Installation*, *Premier démarrage*, *Monitoring et logs*,
  *Conformité légale suisse* ou le manuel utilisateur écrivent déjà devient un renvoi d'une phrase, jamais une copie. Dans le chapitre MCP, une règle redite d'une
  section à l'autre (la clé d'API qui contourne la validation : l. 38, 126 de *Sécurité*, 220 ; « un appel écrit en base » : l. 36, 264 ; les bornes 24 h et 20 :
  l. 103, 206-207) s'écrit **à une seule section**, les autres y renvoient. **Relevé fermé des lignes « garde »** (méthode de la 77-19a, Dc13, adoptée par Guy le
  2026-12-12) : à l'étape 0, pour chaque ligne « garde », un jeton et son `grep -rniE` sur `docs/manual/fr/` hors de ces deux fichiers ; une valeur déjà écrite
  ailleurs devient un renvoi ou se justifie par écrit.
- **Dc4 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers, aucune date de recette** dans le corps (guide, points 13 et 14 ; Q2 de la
  77-23). Docker, Compose, MariaDB, Nginx, Caddy et le proxy de DSM restent nommés comme dans *Installation* (décision de Guy du 2026-12-08, 77-17) ; le client MCP
  nommé suit Q2. Une limite connue citée par son issue reste une règle, sans le numéro (guide, point 13).
- **Dc5 — L'Epic 110 réécrit trois passages de ces chapitres** : la 110-2 (#431, attribution des gestes faits par clé, code compris : 128 fichiers `crates/` changés)
  réécrit S46 (l. 114) ; la 110-1 (#1964, doublons du journal à la restauration) touche la réserve de S64 ; la 110-7 réécrit M09 (l. 46 de *Le serveur MCP*).
  **Règle de CLAUDE.md** (*Cadence*, décision de Guy du 2026-12-04) : une fiche dont le code change dans un epic qui n'est pas encore dans `main` se valide après
  l'entrée de cet epic dans `main`, ou sur la branche de release qui le porte. **Conséquence** : la partie *Sécurité* se valide après l'entrée de l'Epic 110 dans
  `main` (Q7) ; la partie MCP n'en dépend que pour une ligne d'écran (M09), sans code MCP, et peut avancer, la 110-7 étant reprise à l'étape 0.
- **Dc6 — Marqueurs.** Une règle possédée porte `% R1800`…`% R1899` ou `% R1900`…`% R2099` ; une règle de renvoi n'en a pas ; les marqueurs conservés restent sur
  leur règle. **`R1272b`** (posé par la 2067b) sort du format `R###` du guide : un `grep -oE '\bR[0-9]+\b'` le lit `R1272` ou ne le lit pas selon le motif ; il
  **reste tel quel** (il appartient à une story livrée) et les contrôles de l'AC1 l'énumèrent à part. Le contrôle compare deux ensembles (marqueurs du chapitre,
  table des marqueurs de l'inventaire), jamais deux nombres.
- **Dc7 — Ce que des gardes de texte exigent, mot pour mot** (relevé du 2026-12-19, `crates/kesh-api/tests/`) :
  - **`audit_route_registry`** (`audit_route_registry.rs:1560-1568`) : la phrase « N des M routes à verbe mutant » une seule fois dans le manuel assemblé, et la
    somme des exemptions ; A9 la garde ;
  - **`mcp_matrice_manuel`** : le bloc `% matrice-mcp:debut` … `% matrice-mcp:fin`, une rangée par outil ; B9 le garde tel quel ;
  - **G23** (`le_serveur_mcp_dit_vrai`) : (a) le bloc `% mcp-reseaux-defaut` égal aux sept réseaux par défaut et `100.64.0.0/10` dans `sec:mcp-filtre` hors du bloc ;
    (b) le bloc `% mcp-portees`, les cinq portées dans l'ordre ; B5 et B7 les gardent, et `sec:mcp-filtre` reste une sous-section (la garde lit `sous_section`) ;
  - **G18** (`MULTI_SOCIETE_ASSUME`, `textes_coherents.rs:1929-1940`) : les fragments « Sur une installation à plusieurs sociétés, la clé d'une société ainsi
    coupée », « quand elle vient d'une adresse qu'une autre société servie admet » (B7) et « admise par une autre société servie --- reçoit le 401 » (B8), une fois
    chacun ; aucune autre tournure de `MULTI_SOCIETE` dans les sections réécrites ;
  - **G26** (noms de tiers) : aucun nom nouveau ; **G19** (URL au tag) si Q5 ajoute une adresse du dépôt ; **G29** (liste des chapitres inchangée).
  - **Les titres cités hors du manuel** (§ *Périmètre exact*) restent mot pour mot.
- **Dc8 — Un geste qui écrit en base se précède d'une sauvegarde** : la suppression d'une ligne `mcp_server_settings` par SQL (B4b) ; une phrase, renvoi à
  *Sauvegarde et restauration*. Aucune commande n'est jouée sur la base du NAS.
- **Dc9 — Le pas à pas (B17) décrit l'écran actuel** : chaque texte cité se relit au catalogue fr-CH par clé, mot pour mot, à l'étape 0 ; ce que fait un client tiers
  ne s'écrit pas (Q2). Une épreuve sur installation jetable est souhaitable (AC7) ; à défaut, la fiche dit « non éprouvé », le manuel ne le dit pas.
- **Dc10 — Annexe** : la fenêtre des quinze dernières versions publiées va de **0.27.0 à 0.19.0** (`git tag --sort=-v:refname`, 2026-12-19). Mentions retirées dans la
  fenêtre (à relire à l'étape 0 contre les entrées existantes de `utilisateur/annexes.tex:84-143`) : *Sécurité*, v0.27.0 (TVA fermée aux clés), v0.22.0 (e-mail
  d'essai), v0.21.0 (verrou et annulation), v0.20.1 (mode d'interface), v0.20.0 (groupes du plan, téléchargements, doublon) ; *Le serveur MCP*, aucune (0.15.0 à 0.18.0
  hors fenêtre). Une mention dont l'entrée existe déjà n'en reçoit pas une seconde.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-18** (*Configuration*, livrée) | variables de sécurité R909 à R916, R982 à R1000 ; `configuration.tex:272, 285` renvoient à `sec:rester-connecte` et `sec:duree-inactivite` | renvois, avec le numéro et le fichier ; aucune valeur redite (AC5) |
| **77-17** (*Installation*, livrée) | en-têtes et TLS dans la recette du proxy (`installation.tex:339-341, 407-409`) ; `chmod 600` (`:90`) ; `sec:lan-http-only` ; Traefik retiré par décision de Guy du 2026-12-08 ; `installation.tex:314` renvoie à `sec:mcp-filtre` | renvois ; **`Referrer-Policy` absent de la recette** : relevé pour la fiche qui reprendra *Installation* (T5), non modifié |
| **77-19a** (*Premier démarrage*, livrée) | tableau des rôles posé ici (`R1511`-`R1514`) ; `premier-demarrage.tex:383` renvoie à quatre sections MCP ; `:418, 447, 474` à `sec:api-keys`, points « Administration » et « Périmètre » ; la 77-19a demande que la l. 52 de *Le serveur MCP* renvoie à `sec:sortir-demonstration` (boucle de renvois) | étiquettes conservées ; **si un point de `sec:api-keys` change de nom, les trois renvois de *Premier démarrage* suivent dans la même story** (une ligne chacun, autorisée, T4) ; la boucle se ferme (M12) |
| **77-19b** (*Premier démarrage*, e-mail, livrée) | mot de passe oublié et sa réinitialisation (S4 de la 77-19b) | A4 renvoie à la 77-19b pour le geste, ne garde que le second compteur |
| **77-23** (*Monitoring*, *Conformité*, livrées) | `sec:mcp-journal-filtre` (R001-R054) ; C1 (Kesh ne signe pas), C2 (qui modifie, supprime, dévalide), C3 (Kesh ne supprime jamais de lui-même ; conservation à votre charge) ; Q2 (aucune citation de loi) | renvois ; la liste des mentions de loi de `securite.tex`, que la 77-23 a léguée ici, est traitée (S56, S58, S62, S67) |
| **77-20** (*Sauvegarde et restauration*, à venir) | `sauvegarde-et-restauration.tex:792, 799, 821, 874` citent ces chapitres ; restauration du journal (fusion) | étiquettes conservées ; la réserve de la fusion (S64) reste ici, la procédure là |
| **77-21** (*Mise à jour*, à venir) | `sec:maj-0-17-4` ; le paragraphe « Mise à jour » de `sec:duree-inactivite` (S24) et le retour à la 0.17.3 (S12) **déménagent** vers ce chapitre ; `mise-a-jour-de-kesh.tex:55, 60, 92, 343, 356, 358, 434, 437, 460, 476, 507, 542, 674` citent ces chapitres | **le texte déménagé s'ajoute à `sec:maj-0-17-4`** (une écriture permise dans ce fichier, sans réécriture du chapitre, T4) ou, si le Project Lead préfère, est confié à la 77-21 par la synchronisation (Q8) |
| **77-15** (manuel utilisateur, *L'agent IA et le serveur MCP*, à venir) | cite trois titres de ce chapitre par leur texte | titres conservés (§ *Périmètre exact*) |
| **77-25** (annexes) | glossaire (« PAT », « RBAC », « JWT », « refresh token », « middleware ») ; `administration/annexes.tex:48` cite `sec:conformite-audit` | à signaler (termes) ; étiquette conservée |
| **Epic 110** (en cours, `origin/epic/110-corrections-0271`) | 110-2 (#431) réécrit S46 ; 110-1 (#1964) touche S64 ; 110-7 réécrit M09 | Dc5 et Q7 ; à l'étape 0, `git diff main..origin/epic/110-corrections-0271 -- <les deux fichiers>` (lecture seule) |
| **Epics 70 et 80** (sur leurs branches) | `epic/70` modifie `securite.tex` (6 lignes : point « Administration », prix datés) ; `epic/80` modifie `securite.tex` (1 ligne) et `le-serveur-mcp.tex` (2 lignes) | décision de Guy du 2026-12-12 (Q9 de la 77-19a) : on n'attend pas ; **à leur entrée dans `main`, l'intégrateur reporte leurs lignes dans le texte réécrit** (A7, A8, B9) ; un conflit se résout en gardant les deux intentions ; à annoncer par la synchronisation (T6) |
| **Epics 81 à 88** (TVA, contributeur) et **Epics 84, 104** (dans `main`) | S56 (droits des décomptes de TVA), S61 (décompte qui fige) | A9b réécrit l'état de `main` en tableau (Q3) ; **annonce à l'agent du contributeur avant la rédaction** de A9b (CLAUDE.md, *Fusions et fichiers communs*) |
| **Écran du serveur MCP** (code) | `mcp-server-secret-client` (quatre catalogues) cite « § Configurer un client » et `.mcp.json` ; `mcp-server-guarantee-proxy` nomme Traefik (garde G23 c) | le titre B16 ne change pas ; les textes de l'écran sont relevés pour une issue (T5), **non modifiés** (aucun code) |
| **Issues ouvertes nommées par le texte** | #173 (blocage derrière un proxy, P2), #431 (attribution, P2, 110-2), #538 (P3), #541 (P3), #759 (P3), #773 (P3), #1964 (P2, 110-1) | chacune devient une règle sans numéro (guide, point 13) ; aucune issue n'est ouverte ni fermée ici |
| **Issues fermées nommées par le texte** | #167, #528, #811, #812 | leurs phrases sortent ou deviennent une règle sans numéro |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à `77-22-inventaire-regles.md` avec son fichier et sa ligne. Les marqueurs se comparent
  comme deux ensembles : `grep -oE '%.*' <fichier> | grep -oE '\bR(1[89][0-9]{2}|20[0-9]{2}|127[0-7]|1280|1284|151[1-4])b?\b' | sort -u` sur chaque fichier
  donne exactement la table des marqueurs de l'inventaire, plages développées, `R1272b` compris (Dc6). Les promesses P1 à P16 n'existent plus :
  `grep -niE "forçant|reconnecter|\\{security\\}|multi-instances|strictement au développement|n'a pas encore d'écran|comparables|Dans quelle version|api-external|condition [1-4]|journal de bord|supérieure à|p\\. ex|viendra|à confirmer|vraisemblablement|non éprouvé|observé"`
  sur les deux fichiers ne rend que des usages justifiés par écrit (**sonde positive** : sur les fichiers d'avant la réécriture, le motif rend au moins les lignes
  6, 22, 24, 101, 106, 108, 122, 126, 175 à 178, 202, 209, 235 de *Sécurité* et 132, 174, 178, 192, 279, 296, 301 à 303, 305, 308, 311 de *Le serveur MCP* ;
  relevé du 2026-12-19, `kesh-gate-logs/e77/77-22/sonde-ac1-avant.log`).
- **AC2 — Aucune loi, aucune version, aucune issue, aucun tiers, aucune date de recette.** `grep -nE "OLICo|LSCSE|LTVA|958f|957a|CO Art|art\\. [0-9]"` : zéro ;
  `grep -nE "\\bv?0\\.[0-9]+\\.[0-9]+\\b|\\\\#[0-9]{2,4}|octobre 2026|2\\.1\\.312"` : seulement les adresses d'exemple (`0.0.0.0/0`) et les montants d'exemple (`0.00`) ;
  `grep -niE "Claude|Traefik|Tailscale|Let's Encrypt|Certbot|Mozilla|Vault|AWS|Doppler|systemd|ufw|unattended|Axum|Tower"` : zéro, sauf ce que Q2 autorise par écrit.
- **AC3 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ;
  `glossaire` : aucun terme à éviter ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Mesures avant (tableau ci-dessus) et après
  au Dev Agent Record. L'outil `glossaire` ne lit que l'annexe du manuel utilisateur : un `grep -niE "\\bPAT\\b|RBAC|JWT|refresh|middleware|endpoint|token|SGBD|firewall|plain"`
  explicite complète l'AC sur le texte réécrit (hors identifiants entre `\texttt{}` : `kesh_pat_`, en-têtes HTTP, noms de variables).
- **AC4 — Les étiquettes.** Celles de § *Périmètre exact* résolvent (`grep -c 'label{<étiquette>}'` = 1 chacune) ; les nouvelles existent ; tout `\ref` des deux
  chapitres vise une étiquette qui existe ; aucun `\ref` ne vise le manuel utilisateur ; les trois titres cités par le manuel utilisateur et le titre cité par l'écran
  sont présents mot pour mot (`grep -cF "\\subsection{Configurer un client}"` = 1, de même pour les autres).
- **AC5 — Pas de doublon.** Chaque règle possédée ailleurs est un renvoi, le numéro cité avec son fichier. Contrôle chiffré, **après `sed 's/\\_/_/g'`** (la forme `\_`
  rend un `grep` brut aveugle) : `KESH_RATE_LIMIT`, `KESH_PASSWORD_MIN_LENGTH`, `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` : aucune borne ni valeur par défaut dans
  `securite.tex` ; `1440` une seule fois (durée d'inactivité, A5) ; `24` heures et `20` envois une fois chacun dans `le-serveur-mcp.tex` (B11) ; « clé d'API » qui
  contourne la validation une fois (B11 ou B3). Relevé fermé (Dc3) : chaque jeton rend, hors des deux fichiers, le nombre écrit à l'inventaire ; un jeton à `n` > 0
  dont le verdict est « renvoi » ne rend plus, dans le chapitre, que la phrase de renvoi.
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne et droit classé « garde » ou « omise » figure aux sections : le blocage des connexions et son effet
  derrière un proxy (S17, S18), le second compteur (S19), le nom de clé de 255 caractères (S32, M16), les opérations fermées aux clés (tableau, S34 à S39), le filtre
  activé par défaut (M10), les bornes des prompts (M55), les bornes des réglages (M14), les réponses du transport (tableau, M68). Les lignes « à relire » sont
  relues à l'étape 0 ; une règle non prouvée se retire.
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé, `mcp/textes.rs`), espaces et accents compris ; chaque
  commande a servi à l'étape 0 sur une installation jetable (jamais la base du NAS), ou est écrite « non éprouvée » dans la fiche, non dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G18 avec ses trois fragments, G19, G23 a et b, G25, G26, G29) ; `mcp_matrice_manuel` vert ;
  `audit_route_registry` vert (la phrase « N des M routes à verbe mutant », une fois) ; `configuration_transmise` vert (services et volumes cités existent).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ;
  **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit
  plus « forçant les utilisateurs à se reconnecter », « label security », « Claude Code 2.1.312 », « Traefik », « OLICo » ; il dit que changer le secret des
  sessions ne ferme pas les sessions, et que derrière un proxy un blocage touche tous les utilisateurs. Base « avant » : le PDF du dépôt, aplati (sondes
  positives à consigner).
- **AC11 — Le cadre et la note.** `\keshdebuttroisparties` suit chaque `\section` et `\keshfintroisparties` précède la fin de chaque chapitre, une fois chacun ;
  la note « chapitres réécrits » liste *Sécurité* (`\S\ref{sec:securite}`) et *Le serveur MCP* (`\S\ref{sec:mcp}`). Les entrées d'annexe de Dc10 existent, sans
  doublon.
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code les lignes « à relire » de l'inventaire (S19, S21, S23, S28, S36, S37, S39, S41, S42, S45, S52, S54, M09, M11, M13, M18, M21, M29,
  M36, M39, M40, M41, M42, M45, M48, M52, M57 à M63, M66 à M68, M74, M78, M79, M82, M84) ; lire `git diff main..origin/epic/110-corrections-0271`,
  `origin/epic/70-factures-recurrentes`, `origin/epic/80-baux-loyers` contre les deux fichiers ; relire `sprint-status.yaml` (Epic 110 entré dans `main` ? Q7) ;
  dresser le relevé fermé des lignes « garde » (Dc3) ; fixer l'annexe (Dc10) ; **épreuves sur une installation jetable** : connexion bloquée puis débloquée (A4) ;
  changement de `KESH_JWT_SECRET` puis retour sur un onglet ouvert (la session reprend : P1) ; le pas à pas MCP avec un client HTTP (B17).
- [ ] T0 — Recompter l'inventaire par script (157 lignes, 14 omises) et dresser la table des marqueurs.
- [ ] T1 — *Sécurité*, A1 à A6 ; `\keshdebuttroisparties` après le `\section`, `sec:securite` ; mesurer ; commit.
- [ ] T2 — *Sécurité*, A7 à A12 et A9b ; `\keshfintroisparties` ; commit.
- [ ] T3 — *Le serveur MCP*, B1 à B9b ; commit. — T3b — B10 à B17 ; commit.
- [ ] T4 — Renvois hors des deux chapitres, une ligne chacun : les trois renvois de *Premier démarrage* si un point de `sec:api-keys` change de nom ; le texte déménagé
  vers `sec:maj-0-17-4` (selon Q8) ; la note « chapitres réécrits » ; les entrées d'annexe (Dc10) ; l'inventaire final ; commit.
- [ ] T5 — **Manuel et écran, relevé seulement** : `Referrer-Policy` absent de la recette du proxy (*Installation*) ; textes de l'écran MCP (`mcp-server-secret-client`,
  `mcp-server-guarantee-proxy`) qui nomment un client ou Traefik ; termes pour le glossaire (77-25) ; une issue par sujet si le Project Lead le veut (aucune ouverte
  par la fiche) ; commit.
- [ ] T6 — Synchronisation : annoncer à l'agent du contributeur la réécriture de A9b (décomptes de TVA) avant de l'écrire, et aux Epics 70, 80 et 110 la règle
  d'intégration de leurs lignes.
- [ ] T7 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes
`cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry) | binary(mcp_matrice_manuel)'` ;
`make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit
que ce qui a tourné. Revue : `bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant
`docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper. Prompt de la validation P1 :
`77-22-validate-prompt-p1.md`.

## Angles morts assumés

- **Aucun geste ne ferme toutes les sessions d'un coup** (S09) : le manuel dit ce qui ferme les sessions d'un compte et celles du mode « rester connecté » ; un geste
  global : renvoyé à l'audit de sécurité (Q9).
- **Le blocage des connexions derrière un proxy** (S18) : défaut du logiciel connu, #173 (P2, ouverte) ; le manuel décrit l'effet, sans numéro.
- **Le comportement d'un client MCP tiers** : non décrit (Q2) ; le manuel décrit ce que le serveur attend et répond.
- **Les cas rares des écrans MCP** (rechargement après un conflit, panne à l'instant d'une validation, course à la coupure de « rester connecté ») : une phrase
  chacun (CLAUDE.md, 2026-12-04).
- **Les noms techniques des cookies et des colonnes** : ce que l'administrateur ne règle ni ne lit sort, sauf décision contraire (Q4).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « Sécurité » et « Le serveur MCP » sont réécrits en langage clair, section par section.
- « Sécurité » corrige une erreur : changer le secret des sessions ne déconnecte pas les utilisateurs ; il dit ce qui ferme les sessions d'un compte.
- « Sécurité » décrit le blocage après des échecs de connexion, et ce qu'il devient derrière un proxy.
- « Sécurité » ne cite plus d'article de loi, ne promet plus d'annonces de sécurité par une étiquette qui n'existe pas, et ne recommande plus de logiciels tiers.
- « Le serveur MCP » ne raconte plus ses recettes et ne réserve plus ce qu'un client tiers ferait ; il dit les bornes des prompts et que le filtre d'adresse est
  activé par défaut.

## Questions pour le Project Lead

- **Q1 — Scinder la story ?** Les deux chapitres portent 678 phrases (dont 242 au-dessus du seuil) et 157 lignes d'inventaire, contre 188 phrases et 75 lignes pour la
  77-19a, qui a demandé cinq passes de validation. Le travail dépasse largement huit à dix heures. *Recommandation* : **trois stories**, la fiche et l'inventaire
  servant tels quels : **77-22a** *Sécurité* (A1 à A12, `R1800`-`R1899`), **77-22b** *Le serveur MCP*, du serveur aux outils (B1 à B9b, `R1900`-`R1999`), **77-22c**
  *Le serveur MCP*, des envois au pas à pas (B10 à B17, `R2000`-`R2099`) ; 77-22b et 77-22c dans le même fichier, en commits séparés, comme les 77-19a et 77-19b.
  *Variante* : deux stories, une par chapitre.
- **Q2 — Le client MCP nommé.** Le chapitre nomme son client vingt-huit fois, cite ses commandes, ses fichiers et sa version ; le guide (point 14) exclut tout nom de
  tiers, et la moitié de ces faits sont écrits « non observés ». *Recommandation* : **ne plus nommer de client** ; B16 dit ce qu'un client doit envoyer (adresse
  exacte, transport HTTP, en-tête `Authorization: Bearer`) et la règle de prudence (ne jamais versionner la clé, protéger le fichier où le client la garde) ; le titre
  « Configurer un client » reste (l'écran le cite). *Variante* : une exception écrite au guide pour un client de référence, avec un seul exemple de commande, éprouvé
  à l'étape 0. Dans les deux cas, le texte de l'écran (`mcp-server-secret-client`) qui parle de « portée locale ou utilisateur » et de `.mcp.json` est à revoir par
  une issue (code, hors de cette story).
- **Q3 — Les décomptes de TVA (S56).** La l. 158 tient en une phrase de plusieurs centaines de mots les droits et les traces de dix gestes de TVA. *Recommandation* :
  **une section propre de *Sécurité*, en tableau** (geste, rôles, clés d'API, action d'audit), annoncée d'abord à l'agent du contributeur (Epics 81 à 88).
  *Variante* : renvoyer au manuel utilisateur, chapitre de la TVA, ce qui suppose qu'il porte ces droits (non relu par la fiche).
- **Q4 — Le détail technique.** Chemin du cookie de renouvellement (S11), colonnes de la table d'audit (S55), comparaison du nom sans casse (S16). *Recommandation* :
  garder ce que l'administrateur voit ou règle (S16, qui explique un refus de connexion), retirer le reste (S11, colonnes).
- **Q5 — Le guide de l'API** (S49). *Recommandation* : un renvoi au guide par son adresse publique **au tag de la release** (la garde G19 tient les adresses au tag),
  au lieu de « fourni dans le dépôt ». *Variante* : le nommer sans adresse.
- **Q6 — Le pare-feu et les mises à jour de l'hôte** (S68, S70). *Recommandation* : retirer les commandes et les noms d'outils tiers, garder les principes (quels ports
  ouvrir ; Docker contourne le pare-feu de l'hôte ; MariaDB jamais publiée ; tenir l'hôte à jour). *Variante* : garder une recette d'outil comme exception écrite au
  guide, à la manière de la recette Nginx.
- **Q7 — L'ordre avec l'Epic 110.** La 110-2 change le code de l'attribution par clé et réécrit S46 ; la 110-1 touche la réserve du journal ; la 110-7 une ligne de
  *Le serveur MCP*. *Recommandation* (règle de CLAUDE.md, *Cadence*) : **valider la partie *Sécurité* après l'entrée de l'Epic 110 dans `main`** ; avancer la partie
  MCP sans attendre (aucun code MCP dans l'Epic 110), la ligne de la 110-7 reprise à l'étape 0.
- **Q8 — Le texte de montée qui quitte *Sécurité*** (S12, S24 : 0.17.3, 0.17.4). *Recommandation* : l'ajouter tel quel à `sec:maj-0-17-4` dans cette story (une
  écriture bornée de *Mise à jour de Kesh*), pour qu'aucune consigne ne se perde avant la 77-21. *Variante* : le confier à la 77-21 par la synchronisation, au risque
  d'un trou entre les deux livraisons.
- **Q9 — Un geste « fermer toutes les sessions » ?** *Recommandation* : écrire l'angle mort (ce qui ferme les sessions d'un compte) ; le geste : renvoyé à
  l'audit de sécurité.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `securite.tex`, `le-serveur-mcp.tex`, au plus trois lignes de `premier-demarrage.tex` (T4), au plus une section de
`mise-a-jour-de-kesh.tex` (Q8), une ligne de `a-propos-de-ce-manuel.tex`, `utilisateur/annexes.tex` (Dc10), `77-22-inventaire-regles.md`. La règle de splitting
préventif (plus de cinq modules) n'est pas atteinte ; **c'est la durée qui borne** (Q1).

### Ce qui doit rester vrai

- Les étiquettes et les titres de § *Périmètre exact* ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Les blocs `% mcp-portees`, `% mcp-reseaux-defaut`, `% matrice-mcp` et leurs marques de début et de fin, la phrase « N des M routes à verbe mutant », les trois
  fragments de G18.
- Aucun numéro d'issue, aucune mention de version, aucune citation de loi, aucun nom de tiers, aucune date de recette dans le corps.
- Les marqueurs conservés restent sur leur règle (Dc6).
- **Aucune commande n'est lancée sur la base du NAS** (`~/kesh/` en lecture seule) ; les épreuves se jouent sur une installation jetable.

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, fiches modèles `77-19a-admin-premier-acces.md`, `77-23-admin-monitoring-conformite.md`,
`77-24-admin-depannage-maintenance.md` ; code : `crates/kesh-api/src/{routes/auth.rs, middleware/{csp.rs,rate_limit.rs,rbac.rs,auth.rs}, auth/{api_key.rs,password.rs},
routes/{api_keys.rs,session_settings.rs,health.rs,mcp*.rs}, mcp/*, services/{cles_mcp.rs,envois_mcp.rs,prompts_mcp.rs}, lib.rs, errors.rs}`,
`crates/kesh-db/src/{repositories/{refresh_tokens.rs,installation_settings.rs,mcp_sends.rs,mcp_keys.rs}, entities/{mcp_server_settings.rs,mcp_prompt.rs,mcp_key.rs}, backup.rs}`,
`docker-compose.yml`, `docker-compose.prod.yml` ; gardes : `crates/kesh-api/tests/{textes_coherents.rs,audit_route_registry.rs,mcp_matrice_manuel.rs,configuration_transmise.rs}`.

## Change Log

- 2026-12-19 : fiche rédigée (Opus 5.5), inventaire de 157 lignes (73 + 84), 14 règles omises, seize faussetés ou promesses à retirer (dont P1 : la rotation du secret
  ne ferme pas les sessions), plage de marqueurs `R1800`-`R2099` ; scission en trois stories proposée (Q1). Validation non commencée.
- 2026-12-19 : **superseded** (Opus 5.5) : décisions de Guy du 2026-12-19 (Q1 à Q9, recommandations acceptées) ; scission en 77-22a, 77-22b, 77-22c ; P1 et Q9
  réduits au comportement observable (règle de Guy du 2026-12-19 sur la sécurité : les failles restent hors du dépôt public).

## Dev Agent Record

*(vide : développement non commencé)*
