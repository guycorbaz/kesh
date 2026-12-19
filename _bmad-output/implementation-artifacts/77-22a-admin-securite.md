# Story 77-22a : Manuel d'administration, « Sécurité » (#1507)

Status: drafted

> **Validation après la v0.27.1.** Cette fiche ne se valide qu'après l'entrée de l'Epic 110 dans `main`, avec la v0.27.1 (décision de Guy du 2026-12-19, Q7,
> recommandation acceptée) : les stories 110-1 (#1964, doublons du journal à la restauration) et 110-2 (#431, attribution des gestes faits par clé) changent des
> règles que ce chapitre décrit (S64, S46). Règle de CLAUDE.md, § *Cadence* : une fiche dont le code change dans un epic qui n'est pas encore dans `main` se valide
> après l'entrée de cet epic dans `main`. Aucun prompt de validation n'est écrit tant que la v0.27.1 n'est pas publiée.

*Fiche issue de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le 2026-12-19 (courriel de 13 h 58, « D'accord avec tes
recommandations », Q1). Rédigée le 2026-12-19 (Opus 5.5) dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp` (partie de `origin/main` à
`8a53d2e04` : v0.27.0, puis les Epics 84 et 104). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.**
Inventaire : section `## 77-22a — Sécurité` de `77-22-inventaire-regles.md` (lignes `S01`-`S73`). Clé de `sprint-status.yaml` : `77-22a-admin-securite`.
Sœurs : `77-22b-admin-mcp-serveur-outils.md` et `77-22c-admin-mcp-envois-pas-a-pas.md` (*Le serveur MCP*).*

## Story

En tant qu'administrateur qui expose Kesh à son réseau ou à Internet, je veux savoir ce que Kesh protège lui-même (sessions, mots de passe, blocage des connexions,
clés d'API, droits des rôles, journal d'audit) et ce qui reste à ma charge (HTTPS, secrets, pare-feu, mises à jour de l'hôte), afin de ne compter sur aucune
protection que Kesh n'offre pas.

En tant que relecteur, je veux que chaque règle du chapitre soit prouvée au code ou retirée, et que chaque refus, borne et droit visible s'écrive une fois, afin que
le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Le chapitre *Sécurité* du manuel d'administration, **entier** (A9 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Octets | Étiquettes à conserver (citées ailleurs, relevé du 2026-12-19) |
|---|---|---|---|
| `securite.tex` | 237 | 56 987 | `sec:auth-jwt` (`depannage.tex:139`, `mise-a-jour-de-kesh.tex:434`), `sec:duree-inactivite` (`configuration.tex:285`, `depannage.tex:137`, `mise-a-jour-de-kesh.tex:437, 460, 476`, `sauvegarde-et-restauration.tex:874`), `sec:rester-connecte` (`configuration.tex:272, 285`, `mise-a-jour-de-kesh.tex:92`), `sec:api-keys` (`premier-demarrage.tex:418, 447, 474`, `mise-a-jour-de-kesh.tex:343, 358, 674`), `sec:rbac-permissions` (`premier-demarrage.tex:429`), `sec:conformite-audit` (`conformite-legale-suisse.tex:37, 47`, `administration/annexes.tex:48`), `sec:supports-modifiables` (`mise-a-jour-de-kesh.tex:356`, `sauvegarde-et-restauration.tex:821`), `sec:firewall` (`prerequis-systeme.tex:115`) |

**Étiquettes à poser** (libres sur `docs/manual` de `HEAD`, relevé du 2026-12-19) : `sec:securite` sur le `\section` (note « chapitres réécrits ») ;
`sec:blocage-connexion` (A4) ; `sec:tva-droits` (A9b).

**Plus** :
- **le texte de montée 0.17.3 et 0.17.4** (S12, S24) **ajouté tel quel à `sec:maj-0-17-4`** (`mise-a-jour-de-kesh.tex:411`), sans réécriture de ce chapitre
  (décision de Guy du 2026-12-19, Q8, recommandation acceptée) ;
- les trois renvois de *Premier démarrage* (`premier-demarrage.tex:418, 447, 474`) si un point de `sec:api-keys` change de nom, une ligne chacun ;
- une ligne de la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`) ;
- les entrées de l'annexe « Ce qui a changé, version par version » (`utilisateur/annexes.tex`, `sec:evolutions-par-version`) pour les mentions retirées dans la
  fenêtre (Dc10) ;
- la section `## 77-22a` de l'inventaire commun.

**Hors périmètre** : *Le serveur MCP* (77-22b, 77-22c) ; les variables `KESH_*` et leurs bornes (*Configuration*, R909 à R916, R982 à R1000, 77-18) ; la recette du
proxy et ses en-têtes (*Installation*, `sec:reverse-proxy`, `sec:servir-https`, 77-17) ; la conformité, la conservation et les deux voies de disparition d'une
écriture (*Conformité légale suisse*, C1 à C3, 77-23) ; le mot de passe perdu et la gestion des utilisateurs (*Premier démarrage*, 77-19a, 77-19b) ; la restauration
(77-20) ; le reste du chapitre *Mise à jour de Kesh* (77-21) ; le manuel utilisateur ; le code et les catalogues.

**Marqueurs `% R…`** : **`R1800`-`R1899`** (plage d'accord des trois fiches : 77-22a `R1800`-`R1899`, 77-22b `R1900`-`R1999`, 77-22c `R2000`-`R2099`). Relevé du
2026-12-19 : le plus grand marqueur de `main` est `R1748` ; réservés et évités : `R1756`-`R1770` (consigne de l'orchestrateur) et les plages des fiches de l'Epic 110
(`R1743`, `R1748`-`R1751`, `R1758`-`R1770`, `R1280`) ; aucun `R18xx` sur les refs distantes (`kesh-gate-logs/e77/77-22/marqueurs-refs.log`). **À relever de nouveau à
l'étape 0**, après l'entrée de l'Epic 110 dans `main`. **Marqueurs déjà posés, conservés tels quels** : `R1270`-`R1277`, `R1272b`, `R1280`, `R1284` (sessions et
« rester connecté », v0.27.0) et `R1511`-`R1514` (tableau des rôles, 77-19a).

## Contexte relevé (à `8a53d2e04`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure securite.tex --lignes 1-9999`) : **260 phrases**, 98 au-dessus du seuil, la plus
  longue de 165 mots (l. 45), 10 paragraphes de plus de cinq phrases, 1 terme à éviter (« relance », l. 101), 11 erreurs de structure, 11 sous-sections, aucun
  `\paragraph`. **Taille** : 73 lignes d'inventaire, environ 260 phrases à reprendre.
- **Mentions hors manuel** : 44 versions, 8 issues, 6 citations de loi, 13 noms de tiers.
- **Ce que le chapitre mélange** : conseils d'hôte sans lien avec Kesh (gestionnaires de secrets, outil de pare-feu), règles de droit (rôles, clés), règles de
  traçabilité du manuel utilisateur (verrou de période, gel de compte, TVA déposée), consignes de montée (0.17.3, 0.17.4).

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P1 | « Une rotation [de `KESH_JWT_SECRET`] invalide tous les tokens existants, forçant les utilisateurs à se reconnecter » (S08, l. 24) | **fausse** : les sessions en cours reprennent au renouvellement suivant. Le manuel écrit ce comportement, rien de plus (règle de Guy du 2026-12-19 sur la sécurité : le détail est versé par l'orchestrateur au dossier local de l'audit de sécurité, hors du dépôt) |
| P2 | « Souscrire aux annonces de sécurité Kesh (label `security` sur les issues GitHub) » (S71, l. 235) | **promesse non tenue** : aucune étiquette `security`, aucun canal d'annonce |
| P3 | Un gestionnaire de secrets « pour les déploiements multi-instances » (S06, l. 22) | **promesse non tenue** : Kesh ne lit ses secrets que dans l'environnement ; quatre noms de tiers |
| P4 | « Le mode HTTP plain doit être réservé strictement au développement local » (S01, l. 6) | **inexacte** : le HTTP sur un réseau de confiance est une voie documentée (`sec:lan-http-only`) |
| P5 | `Referrer-Policy` « recommandé », absent de la recette du proxy (S03, l. 15) | **inexacte** |
| P6 | « L'interface n'a pas encore d'écran de changement de mot de passe » (S38, l. 106) | **inexacte** (77-19a, R1309) |
| P7 | Liste de dix-sept familles de routes d'administration fermées aux clés (S33, l. 101) | **non établie comme liste close** : la règle tient pour toute route d'administration |
| P8 | « Par un choix délibéré, aligné sur les API de facturation comparables » (S40, l. 108) | **non établie** |
| P9 | Encadré « Dans quelle version ? Depuis la v0.10.0 » (S48, l. 121-123) | **périmée** |
| P10 | Guide d'intégration « fourni dans le dépôt à `docs/api-external.md` » (S49, l. 126) | **inexacte pour le lecteur** |
| P11 | « (condition 1) » … « (conditions 3 et 4) » ; « journal de bord » (S63, l. 175-178) | **promesse non tenue** |
| P12 | « Bonne pratique… supérieure à beaucoup de pratiques courantes » (S66, l. 202) | **non établie** |
| P13 | La signature qualifiée « n'est pas requise par l'OLICo… » (S67, l. 209) | **avis juridique** (77-23, F3) |

Retirées aussi, sans être fausses : les citations de loi (S56, S58, S62, S67), les versions et numéros d'issue du corps, les noms de tiers. Ni issue ni ligne de
dette (règle du 2026-12-05).

## Décisions de Guy du 2026-12-19 appliquées à cette fiche

- **Q3** (recommandation acceptée) : les droits sur les décomptes de TVA ont **leur propre section, en tableau** (A9b). L'orchestrateur l'annonce d'abord à l'agent
  du contributeur (Epics 81 à 88) : tâche T6, rien n'est envoyé par la fiche.
- **Q4** (décision de Guy du 2026-12-19, recommandation acceptée) : garder ce que l'administrateur voit ou règle (S16, qui explique un refus de connexion) ;
  retirer le chemin du cookie de renouvellement (S11) et les noms de colonnes de la table d'audit (S55).
- **Q5** (décision de Guy du 2026-12-19, recommandation acceptée) : le guide de l'API se cite par son adresse publique **au tag de la release** (garde G19), et non
  « fourni dans le dépôt ».
- **Q6** : les commandes de pare-feu et les noms d'outils tiers sortent ; restent les principes (ports à ouvrir ; Docker contourne le pare-feu de l'hôte ; MariaDB
  jamais publiée ; tenir l'hôte à jour).
- **Q7** : validation après l'entrée de l'Epic 110 dans `main`, avec la v0.27.1 (en tête de fiche).
- **Q8** : le texte de montée 0.17.3 et 0.17.4 (S12, S24) va à `sec:maj-0-17-4` **dans cette story**, tel quel.
- **Q9** (décision de Guy du 2026-12-19, recommandation acceptée) : le manuel écrit ce qui ferme les sessions d'un compte et l'angle mort ; le geste « fermer
  toutes les sessions » est renvoyé à l'audit de sécurité.

## Décisions de la fiche (à confirmer par la validation)

- **Dc1 — Plan** : douze sections (plus A9b), trois parties chacune (le concept, comment faire, règles et limites) ; un concept par section (guide § 5).

  | # | Section | Contenu | Lignes de l'inventaire |
  |---|---|---|---|
  | A1 | Servir Kesh en HTTPS | ce que Kesh fait (politique de contenu de ses pages, refus d'être encadré) et ce que fait le proxy : **renvoi** à `sec:servir-https` et `sec:reverse-proxy` ; HTTP seul sur un réseau de confiance : renvoi à `sec:lan-http-only` | S01-S04 |
  | A2 | Protéger les secrets | `.env` hors du dépôt, `chmod 600` en renvoi ; changer le secret des sessions : **les sessions en cours reprennent au renouvellement suivant** (P1) ; ce qui ferme les sessions d'un compte (S09) ; variables en renvoi à *Configuration* | S05-S09, S73 |
  | A3 | Les sessions (`sec:auth-jwt`) | jeton d'accès, cookie, renouvellement, rejeu, déconnexion ; mots de passe en empreinte ; compte inconnu ou désactivé traité comme un mauvais mot de passe ; le nom comparé sans casse (S16) ; sans le chemin du cookie (Q4) | S10-S16 |
  | A4 | Le blocage après des échecs de connexion (`sec:blocage-connexion`, **neuve**) | par adresse, compteur en mémoire, `429` ; derrière un proxy, un blocage touche tout le monde ; le second compteur, fixe, du mot de passe oublié ; valeurs en renvoi à R912 à R914 | S17-S19 |
  | A5 | La durée d'inactivité (`sec:duree-inactivite`) | réglage, exactitude (les quatre écarts **en puces**), ce qui compte, l'échéance, clients hors navigateur (`R1277`) ; le paragraphe « Mise à jour » déménage (Q8) | S20-S25 |
  | A6 | Les sessions prolongées (`sec:rester-connecte`) | `R1271` à `R1277`, `R1272b`, `R1280`, `R1284` conservés, texte réécrit sans changer la règle | S26-S29 |
  | A7 | Les clés d'API (`sec:api-keys`) | créer, portée, périmètre, stockage, expiration ; **la règle générale « aucune route d'administration »** et un renvoi au tableau des rôles (P7) ; **un tableau `keshrefus`** des opérations fermées aux clés (S34 à S39) ; ce que fait une clé `read-write` en une phrase ; les traces qu'une lecture écrit, en puces ; **la dernière phrase du point « Moindre privilège » (S47) est retirée** (retiré du manuel, renvoyé à l'audit de sécurité, décision de Guy du 2026-12-19 ; T3b, AC14) ; l'attribution au journal selon `main` à l'étape 0 (Dc5) ; le guide de l'API au tag (Q5) ; le serveur MCP en renvoi à `sec:mcp` (S50) | S30-S50, S72 |
  | A8 | Les rôles (`sec:rbac-permissions`) | « trois rôles fixes, contrôlés à chaque requête » ; tableau `R1511`-`R1514` conservé, relu contre les routes entrées depuis | S51-S52 |
  | A9 | Le journal d'audit (`sec:conformite-audit`) | ce qui s'inscrit (`R1270`, **phrase gardée par `audit_route_registry`**), ce qui ne s'inscrit pas, insert-only, qui consulte (sans noms de colonnes, Q4), les deux réserves (import qui fusionne, réinitialisation qui vide), conservation en renvoi | S53-S55, S57, S64, S65 |
  | A9b | Les décomptes de TVA : droits et traces (`sec:tva-droits`, **neuve**) | **tableau** (geste, rôles, clés d'API, action d'audit), sans loi (Q3) | S56 |
  | A10 | Ce qui protège les écritures (`sec:supports-modifiables`) | qui lève un verrou de période et un gel de compte, qui pose un gel ; empreinte des fichiers de l'export, à conserver par vous ; le reste en renvoi | S58-S63, S66, S67 |
  | A11 | Le pare-feu de l'hôte (`sec:firewall`) | n'ouvrir que l'accès d'administration et le port du proxy ; un pare-feu de l'hôte ne filtre pas un port publié par Docker ; MariaDB jamais publiée ; **ni commande ni outil nommé** (Q6) | S68-S69 |
  | A12 | Tenir l'hôte et Kesh à jour | système, Docker, MariaDB, sans outil nommé (Q6) ; les notes de version, en renvoi à *Mise à jour de Kesh* (P2) | S70-S71 |

- **Dc3 — Une règle s'écrit une fois** (guide, point 15 ; décision de Guy du 2026-12-15). Ce que d'autres chapitres écrivent devient un renvoi d'une phrase.
  **Relevé fermé des lignes « garde »** (méthode de la 77-19a, Dc13) : à l'étape 0, pour chaque ligne « garde », un jeton et son `grep -rniE` sur `docs/manual/fr/`
  hors de `securite.tex` ; une valeur déjà écrite ailleurs devient un renvoi ou se justifie par écrit.
- **Dc4 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps (guide, points 13 et 14). Docker, Compose, MariaDB, Nginx,
  Caddy et le proxy de DSM restent nommés comme dans *Installation*. Une limite connue citée par son issue reste une règle, sans le numéro.
- **Dc5 — L'Epic 110** : la 110-2 réécrit S46 (l. 114), la 110-1 touche la réserve de S64. La fiche se valide après leur entrée dans `main` (Q7) ; à l'étape 0, les
  lignes S46 et S64 se relisent contre `main`.
- **Dc6 — Marqueurs.** Une règle possédée porte `% R1800`…`% R1899` ; une règle de renvoi n'en a pas ; les marqueurs conservés restent sur leur règle. **`R1272b`**
  reste tel quel et l'AC1 l'énumère à part. Le contrôle compare deux ensembles, jamais deux nombres.
- **Dc7 — Gardes de texte** : **`audit_route_registry`** (la phrase « N des M routes à verbe mutant » une fois dans le manuel assemblé, et la somme des exemptions ;
  A9 la garde) ; **G26** (aucun nom de tiers nouveau) ; **G19** (l'adresse du guide de l'API, Q5, porte le tag) ; **G29** (liste des chapitres inchangée).
- **Dc10 — Annexe** : la fenêtre des quinze dernières versions publiées est **à refixer à l'étape 0** (au 2026-12-19 : 0.27.0 à 0.19.0 ; la v0.27.1 la décale).
  Mentions retirées dans la fenêtre, à relire contre `utilisateur/annexes.tex` : v0.27.0 (TVA fermée aux clés), v0.22.0 (e-mail d'essai), v0.21.0 (verrou et
  annulation), v0.20.1 (mode d'interface), v0.20.0 (groupes du plan, téléchargements, doublon). Une mention dont l'entrée existe déjà n'en reçoit pas une seconde.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22b, 77-22c** (*Le serveur MCP*) | S50 (le serveur MCP ne passe pas par l'API) ; la clé d'API qui contourne la validation s'écrit en B3 (77-22b) | A7 renvoie à `sec:mcp` en une phrase ; aucune règle MCP redite ici |
| **77-18** (*Configuration*, livrée) | variables R909 à R916, R982 à R1000 ; `configuration.tex:272, 285` renvoient à `sec:rester-connecte` et `sec:duree-inactivite` | renvois, aucune valeur redite (AC5) |
| **77-17** (*Installation*, livrée) | en-têtes et TLS de la recette du proxy ; `chmod 600` (`:90`) ; `sec:lan-http-only` | renvois ; `Referrer-Policy` absent de la recette : relevé (T5), non modifié |
| **77-19a** (*Premier démarrage*, livrée) | tableau des rôles (`R1511`-`R1514`) ; `premier-demarrage.tex:418, 447, 474` renvoient à `sec:api-keys` | étiquettes conservées ; si un point de `sec:api-keys` change de nom, les trois renvois suivent (T4) |
| **77-19b** (livrée) | mot de passe oublié | A4 renvoie pour le geste, garde le second compteur |
| **77-23** (*Conformité*, livrée) | C1, C2, C3 ; aucune citation de loi | renvois ; S56, S58, S62, S67 traités |
| **77-20** (*Sauvegarde et restauration*, à venir) | `sauvegarde-et-restauration.tex:821, 874` citent ce chapitre | étiquettes conservées ; la réserve de la fusion (S64) reste ici |
| **77-21** (*Mise à jour*, à venir) | `sec:maj-0-17-4` reçoit S12 et S24 (Q8) ; `mise-a-jour-de-kesh.tex:92, 343, 356, 358, 434, 437, 460, 476, 674` citent ce chapitre | ajout tel quel à `sec:maj-0-17-4` (T4) ; la 77-21 le réécrira avec son chapitre ; annoncé par la synchronisation |
| **77-25** (annexes) | glossaire (« PAT », « RBAC », « JWT », « refresh token », « middleware ») ; `administration/annexes.tex:48` cite `sec:conformite-audit` | termes signalés (T5) ; étiquette conservée |
| **Epic 110** (avant la v0.27.1) | 110-2 réécrit S46 ; 110-1 touche S64 | Dc5 et Q7 |
| **Epics 70 et 80** (sur leurs branches) | `epic/70` modifie `securite.tex` (6 lignes) ; `epic/80` (1 ligne) | décision de Guy du 2026-12-12 : à leur entrée dans `main`, l'intégrateur reporte leurs lignes dans le texte réécrit (A7, A8) |
| **Epics 81 à 88** (TVA, contributeur) et **84, 104** (dans `main`) | S56, S61 | A9b réécrit l'état de `main` en tableau (Q3), annoncé d'abord à l'agent du contributeur (T6) |
| **Issues ouvertes nommées par le texte** | #173 (P2), #431 (P2, 110-2), #538 (P3), #541 (P3), #1964 (P2, 110-1) | règles sans numéro ; aucune issue ouverte ni fermée ici |
| **Issues fermées nommées par le texte** | #167, #528 | leurs phrases sortent ou deviennent une règle sans numéro |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à la section `## 77-22a` de l'inventaire avec son fichier et sa ligne. Les marqueurs se
  comparent comme deux ensembles : `grep -oE '%.*' securite.tex | grep -oE '\bR(18[0-9]{2}|127[0-7]|1280|1284|151[1-4])b?\b' | sort -u` donne exactement la
  table des marqueurs de l'inventaire, `R1272b` compris (Dc6). Les promesses P1 à P13 n'existent plus :
  `grep -niE "forçant|reconnecter|\\{security\\}|multi-instances|strictement au développement|n'a pas encore d'écran|comparables|Dans quelle version|api-external|condition [1-4]|journal de bord|supérieure à|p\\. ex"`
  ne rend que des usages justifiés par écrit (**sonde positive** : sur le fichier d'avant, le motif rend au moins les lignes 6, 22, 24, 101, 106, 108, 122, 126,
  175 à 178, 202, 209, 235 ; `kesh-gate-logs/e77/77-22/sonde-ac1-avant.log`).
- **AC2 — Aucune loi, aucune version, aucune issue, aucun tiers.** `grep -nE "OLICo|LSCSE|LTVA|958f|957a|CO Art|art\\. [0-9]"` : zéro ;
  `grep -nE "\\bv?0\\.[0-9]+\\.[0-9]+\\b|\\\\#[0-9]{2,4}"` : zéro ;
  `grep -niE "Let's Encrypt|Certbot|Mozilla|Vault|AWS|Doppler|systemd|ufw|unattended|Axum|Tower|Traefik|Tailscale"` : zéro.
- **AC3 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ;
  `glossaire` : aucun terme à éviter ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Complément explicite :
  `grep -niE "\\bPAT\\b|RBAC|JWT|refresh|middleware|endpoint|token|SGBD|firewall|plain"` sur le texte réécrit (hors identifiants entre `\texttt{}`).
- **AC4 — Les étiquettes.** Celles de § *Périmètre exact* résolvent (`grep -c 'label{<étiquette>}'` = 1 chacune) ; `sec:securite`, `sec:blocage-connexion` et
  `sec:tva-droits` existent ; tout `\ref` du chapitre vise une étiquette qui existe ; aucun `\ref` ne vise le manuel utilisateur.
- **AC5 — Pas de doublon.** Après `sed 's/\\_/_/g'` : `KESH_RATE_LIMIT`, `KESH_PASSWORD_MIN_LENGTH`, `KESH_REFRESH_TOKEN_MAX_LIFETIME_DAYS` : aucune borne ni
  valeur par défaut dans `securite.tex` ; `1440` une seule fois (A5). Relevé fermé (Dc3) : chaque jeton rend, hors du fichier, le nombre écrit à l'inventaire.
- **AC6 — Toute règle visible s'écrit.** Le blocage et son effet derrière un proxy (S17, S18), le second compteur (S19), le nom de clé de 255 caractères (S32), les
  opérations fermées aux clés (tableau, S34 à S39), ce qui ferme les sessions d'un compte (S09), les droits des décomptes de TVA (tableau, S56).
- **AC7 — Le comportement du secret des sessions.** Le chapitre dit que changer `KESH_JWT_SECRET` laisse les sessions en cours reprendre au renouvellement suivant,
  et ce qui ferme les sessions d'un compte. **Il n'écrit rien d'autre sur ce point** (règle de Guy du 2026-12-19 sur la sécurité).
- **AC8 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé) ; chaque commande a servi à l'étape 0 sur une
  installation jetable (jamais la base du NAS), ou est écrite « non éprouvée » dans la fiche, non dans le manuel.
- **AC9 — Les gardes.** `textes_coherents` vert (G19, G26, G29) ; `audit_route_registry` vert ; `configuration_transmise` vert.
- **AC10 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC11 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus
  « forçant les utilisateurs à se reconnecter », « label security », « OLICo » ; il dit que derrière un proxy un blocage touche tous les utilisateurs. Base « avant » :
  le PDF du dépôt, aplati (sondes positives consignées).
- **AC12 — Le cadre, la note, l'annexe, la montée.** `\keshdebuttroisparties` suit le `\section` et `\keshfintroisparties` précède la fin du chapitre, une fois
  chacun ; la note « chapitres réécrits » liste *Sécurité* (`\S\ref{sec:securite}`) ; les entrées d'annexe de Dc10 existent, sans doublon ; `sec:maj-0-17-4` porte le
  texte de S12 et S24 et `securite.tex` n'en garde rien (`grep -nE "0\\.17\\.[34]|KESH_JWT_EXPIRY_MINUTES=480" securite.tex` : zéro).
- **AC14 — Le retrait de S47 et de S72** (décision de Guy du 2026-12-19, arbitrage de l'orchestrateur, validation P2) : `grep -ciE "limit(e|ation) de d[ée]bit|rate-limiting" securite.tex`
  rend 0 après réécriture (**1 avant**, l. 118) ; la phrase gardée de la l. 118 ne dit plus « La v0.2 » (`grep -c "La v0.2" securite.tex` : 0, 1 avant) et garde le conseil
  d'expiration et de révocation ; le point « Moindre privilège » reste (`grep -c "Moindre privilège" securite.tex` rend 1).
- **AC13 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** (après la v0.27.1) : relire `main` (Epic 110 entré) contre S46 et S64 ; relever de nouveau les marqueurs (plage `R1800`-`R1899`) et la fenêtre
  de l'annexe ; relire au code les lignes « à relire » (S19, S21, S23, S28, S36, S37, S39, S41, S42, S45, S52, S54) ; dresser le relevé fermé des lignes « garde »
  (Dc3) ; **épreuves sur une installation jetable** : connexion bloquée puis débloquée (A4) ; changement de `KESH_JWT_SECRET` puis retour sur un onglet ouvert (la
  session reprend : P1).
- [ ] T0 — Recompter la section `## 77-22a` de l'inventaire (73 lignes, 10 omises) et dresser la table des marqueurs.
- [ ] T1 — A1 à A6 ; `\keshdebuttroisparties` après le `\section`, `sec:securite` ; mesurer ; commit.
- [ ] T2 — A7 à A12 et A9b ; `\keshfintroisparties` ; commit.
- [ ] T3 — **Manuel** (CLAUDE.md, *Toute règle visible s'écrit au manuel*) : les règles visibles de l'AC6 figurent au chapitre, chacune une fois.
- [ ] T3b — **Retrait de S47** : retirer de `securite.tex` (l. 118, point « Moindre privilège ») la phrase qui annonce l'absence d'une limitation par clé, et la mention de version ; garder le conseil d'expiration et de révocation (AC14) ; commit. S72 suit le même sort (inventaire).
- [ ] T4 — Hors du chapitre, une écriture bornée chacune : le texte de S12 et S24 ajouté tel quel à `sec:maj-0-17-4` (Q8) ; les trois renvois de *Premier démarrage*
  si un point de `sec:api-keys` change de nom ; la note « chapitres réécrits » ; les entrées d'annexe (Dc10) ; l'inventaire final ; commit.
- [ ] T5 — **Relevé seulement** : `Referrer-Policy` absent de la recette du proxy (*Installation*) ; termes pour le glossaire (77-25) ; une issue par sujet si le
  Project Lead le veut (aucune ouverte par la fiche) ; commit.
- [ ] T6 — **Tâche de l'orchestrateur, avant la rédaction de A9b** : annoncer à l'agent du contributeur (Epics 81 à 88) la section propre des droits sur les
  décomptes de TVA, en tableau (Q3). La fiche n'envoie rien. Annoncer aussi aux Epics 70 et 80 la règle d'intégration de leurs lignes, et à la 77-21 l'ajout à
  `sec:maj-0-17-4`.
- [ ] T7 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC11). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : entre deux étapes
`cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry)'` ; `make -C docs/manual admin user` sur une copie
de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Validation : après la
v0.27.1, prompt à écrire alors (`77-22a-validate-prompt-p1.md`), Sonnet, axes exercés et non exercés exigés, manuel nommé **PDF compris**, aplati avant de greper.

## Angles morts assumés

- **Aucun geste ne ferme toutes les sessions d'un coup** (S09) : le manuel dit ce qui ferme les sessions d'un compte et celles du mode « rester connecté » ; le geste
  global est renvoyé à l'audit de sécurité (Q9).
- **Le blocage des connexions derrière un proxy** (S18) : défaut connu, #173 (P2, ouverte) ; le manuel décrit l'effet, sans numéro.
- **Les noms techniques des cookies et des colonnes** : retirés (Q4).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : le chapitre « Sécurité » est réécrit en langage clair, section par section.
- « Sécurité » corrige une erreur : après un changement du secret des sessions, les sessions en cours reprennent au renouvellement suivant ; il dit ce qui ferme les
  sessions d'un compte.
- « Sécurité » décrit le blocage après des échecs de connexion, et ce qu'il devient derrière un proxy ; les droits sur les décomptes de TVA ont leur tableau.
- « Sécurité » ne cite plus d'article de loi, ne promet plus d'annonces de sécurité par une étiquette qui n'existe pas, et ne recommande plus de logiciels tiers.
- Les consignes de passage à la 0.17.3 et à la 0.17.4 sont regroupées dans « Mise à jour de Kesh ».

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `securite.tex`, au plus trois lignes de `premier-demarrage.tex`, l'ajout à `sec:maj-0-17-4` dans `mise-a-jour-de-kesh.tex`,
une ligne de `a-propos-de-ce-manuel.tex`, `utilisateur/annexes.tex`, l'inventaire commun.

### Ce qui doit rester vrai

- Les étiquettes de § *Périmètre exact* ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- La phrase « N des M routes à verbe mutant » ; les marqueurs conservés sur leur règle (Dc6).
- Aucune commande sur la base du NAS (`~/kesh/` en lecture seule).
- **Aucune analyse d'exploitation, aucun scénario d'attaque, aucune recommandation de durcissement** dans la fiche, l'inventaire, le manuel ou un commit (règle de
  Guy du 2026-12-19 : les failles restent hors du dépôt public ; l'orchestrateur tient le dossier local de l'audit de sécurité).

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, fiches modèles `77-19a-admin-premier-acces.md`, `77-23-admin-monitoring-conformite.md` ;
code : `crates/kesh-api/src/{routes/auth.rs, middleware/{csp.rs,rate_limit.rs,rbac.rs,auth.rs}, auth/{api_key.rs,password.rs}, routes/{api_keys.rs,session_settings.rs,health.rs}, lib.rs, errors.rs}`,
`crates/kesh-db/src/{repositories/installation_settings.rs, backup.rs}`, `docker-compose.yml`, `docker-compose.prod.yml` ; gardes :
`crates/kesh-api/tests/{textes_coherents.rs,audit_route_registry.rs,configuration_transmise.rs}`.

## Change Log

- 2026-12-19 : fiche issue de la scission de la 77-22 (Opus 5.5), décisions de Guy du 2026-12-19 (Q1 à Q9, recommandations acceptées) ; 73 lignes d'inventaire
  (`S01`-`S73`), 10 omises, environ 260 phrases ; marqueurs `R1800`-`R1899` ; P1 réduite au comportement observable (règle de Guy du 2026-12-19 sur la sécurité) ;
  validation après la v0.27.1 (Q7). Validation non commencée.
- 2026-12-19 : **MEDIUM signalé par la validation P2 des fiches 77-22b et 77-22c (Opus), remédié ; passe P3 (Sonnet) à suivre pour ces deux fiches.** S47 (`securite.tex:118`) a la
  même preuve que S72, déjà renvoyée à l'audit de sécurité : **même traitement** (arbitrage de l'orchestrateur, décision de Guy du 2026-12-19). Tâche T3b, AC14 et ligne A7 ajoutées ;
  inventaire : S47 et S72 réécrites (retiré du manuel, renvoyé à l'audit de sécurité). Les 73 lignes restent 73 (preuve de couverture rejouée : `diff` vide, `uniq -d` vide).

## Dev Agent Record

*(vide : développement non commencé)*
