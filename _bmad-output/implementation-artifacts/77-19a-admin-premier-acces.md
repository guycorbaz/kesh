# Story 77-19a : Manuel d'administration, « Premier démarrage », premier accès (#1507)

Status: drafted

*Fiche issue de la scission de la story 77-19 (`77-19-admin-premier-demarrage.md`, `Status: superseded`) : décision de Guy du 2026-12-12 (Q1 de la fiche d'origine, acceptée). Rédigée le 2026-12-12 (Opus 5.5) selon le gabarit des fiches 77-18 et 77-24,
dans le worktree `kesh-77-19`, branche `story/77-19-admin-premier-demarrage` (partie de `origin/main` à `890ac04fe`, v0.26.0). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.**
Aucune compilation, aucun gate, aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-19a-inventaire-regles.md` ;
ce qui n'a pas été relu est dit « à l'étape 0 ». Clé de `sprint-status.yaml` : `77-19a-admin-premier-acces`. Sœur : `77-19b-admin-email-et-rappels.md` (la 77-19b peut précéder).*

## Story

En tant qu'administrateur qui installe Kesh, je veux créer le premier compte sans exposer l'installation, savoir ce que Kesh fait au démarrage selon l'état de la base, et retrouver l'accès quand le mot de passe est perdu, afin de ne jamais rester dehors ni laisser la porte ouverte.

En tant qu'administrateur, je veux sortir une installation de la démonstration, comprendre ce que le premier exercice et les trois rôles imposent, et savoir quand l'accès sans HTTPS se justifie, afin de ne rien vider ni exposer par méprise.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et que ce que Kesh refuse, borne ou laisse passer s'écrive au manuel, afin que le chapitre ne promette rien que Kesh ne tient pas.

## Périmètre exact

**Cette fiche ne touche que ses sections du chapitre et ne réécrit pas celles de la 77-19b** (S4 à S8b : récupération par e-mail, envoi des factures, e-mail d'essai, modèles, rappels) : elles restent telles quelles dans `premier-demarrage.tex` jusqu'à la livraison de la 77-19b. Les deux fiches se rédigent dans le **même fichier**, en commits séparés ; l'ordre de livraison est libre.

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes (à `890ac04fe`) | Sections de cette fiche |
|---|---|---|
| `premier-demarrage.tex` | `l.1-41` et `l.368-552` (de 552 au total) | **S1, S2, S3, S9, S10, S11, S12** (sept des douze sections du plan) ; sous-sections actuelles : 7 `\subsection` (l. 4, 368, 414, 459, 481, 501, 511) |

**Marqueurs `% R…`** : `R1300` à `R1359` (S1 à S3) et `R1475` à `R1549` (S9 à S12), pris sur le bloc `R1300`-`R1549` de la fiche d'origine ; la 77-19b prend `R1360`-`R1474`. Libre au 2026-12-11 : le plus grand marqueur trouvé dans `docs/manual` et `_bmad-output` de `main` et de toutes les branches distantes est `R1259` ; `R700`-`R899` : 77-24 ; `R900`-`R1112` : 77-18.

**Étiquettes à conserver** (citées ailleurs, vérifié le 2026-12-11) : `sec:lan-http-only` (`depannage.tex:143`, `installation.tex:279`, `configuration.tex`), `sec:onboarding-config` (`le-serveur-mcp.tex`, `mise-a-jour-de-kesh.tex`).
**Étiquette à poser** : `sec:break-glass` sur la section du mot de passe perdu (demande de la fiche 77-24, S5 : le renvoi de `depannage.tex:191` se fait aujourd'hui par le titre de la section et casserait sans erreur de compilation si elle était renommée) ;
**`depannage.tex:191` passe à ce `\ref`** (une ligne d'un chapitre déjà fusionné ; seule modification hors du chapitre, avec la note et l'annexe ci-dessous quand cette fiche est la seconde livrée).
Les étiquettes de la 77-19b (`sec:recovery-smtp`, `sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin`, `sec:dunning-settings-admin`) ne sont pas touchées ici.

**Éléments communs aux deux fiches** : la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`, une ligne : « Premier démarrage ») et l'annexe « Ce qui a changé, version par version » du manuel utilisateur (`sec:evolutions-par-version`, `utilisateur/annexes.tex:74`, Dc9 : entrées 0.22.0 et 0.23.0) **vont à celle des deux fiches qui se livre la seconde** ; la première le dit en une phrase à son Change Log. Quand cette fiche est la seconde, elle écrit la note et l'annexe (T4).

**Hors périmètre** : les sections S4 à S8b (77-19b) ; la protection du premier accès et les deux voies d'installation (*Installation*, `sec:fermer-acces`, R035, R059, R061, R069, 77-17) ; toutes les variables `KESH_*` et leurs refus (*Configuration*, `sec:refus-demarrage`, R906, R987 à R1013, 77-18) ;
le symptôme « la réparation de l'installation échoue » et la perte du mot de passe côté dépannage (*Dépannage*, `sec:admin-reset`, 77-24) ; la réparation et le retour de version (*Mise à jour*, `sec:reparation-installation`, 77-21) ; la restauration (`sec:restauration-machine-neuve`, 77-20) ;
le journal d'audit et le RBAC par route (`securite.tex`, Epic 96 : **jamais modifié ici**) ; la lecture de l'assistant, du plan comptable et des exercices par l'utilisateur (manuel utilisateur, chapitres *Onboarding*, *Plan comptable*, *Exercices comptables* : **aucun `\ref` vers le manuel utilisateur**, on écrit « manuel utilisateur, chapitre … »).

**Dépendance** : le seul code d'amorçage (`bootstrap.rs`, `setup.rs`, `onboarding.rs`, `fiscal_years.rs`, `user.rs`) ; aucune dépendance de rédaction vis-à-vis de *Configuration* ou de la 77-19b.

## Contexte relevé (mesures refaites le 2026-12-12 à `890ac04fe`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure premier-demarrage.tex --lignes 1-41` puis `--lignes 368-552`, additionnés) :

  | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure | Marqueurs | Sous-sections |
  |---|---|---|---|---|---|---|---|
  | 188 (26 + 162) | 32 (5 + 27) | 78 mots (l. 506) | 3 | 0 | 16 (3 + 13) | 0 | 7 (1 + 6) |

  Pour mémoire, le chapitre entier (fiche d'origine) : 339 phrases, 71 au-dessus du seuil, 6 paragraphes, 3 termes, 34 erreurs, 11 sous-sections ; la part de la 77-19b est de 151, 39, 3, 3, 18 et 4.
- **Mentions de version, d'issue, de loi et de tiers dans le corps**, périmètre `l.1-41` et `l.368-552`, recomptées le 2026-12-12 par `grep -noE "v?0\.[0-9]+(\.[0-9]+)?"` (hors adresses `127.0.0.1` et montants `0.00`) et `grep -noE '\\#[0-9]{2,4}|#[0-9]{2,4}'` :
  **19** mentions de version, **13** mentions d'issue (`\#528`, `\#534`, `\#542`, `\#1187`, `\#1200`), **1** citation de loi (« Swiss CO Art. 958f », l. 392) ; noms de tiers : Jellyfin, Bitwarden, Vaultwarden, « Let's Encrypt » (2), Traefik (3), Caddy, Synology DSM, Cloudflare, OVH, mkcert.
  Le motif de ce recomptage n'est pas celui de la fiche d'origine (26 versions pour tout le chapitre) : il fait foi pour cette fiche et pour la 77-19b (9 versions, 1 issue). Tout sort du corps (guide, points 13 et 14 ; décision de la 77-24, F3).
- **Bilan de l'inventaire** : **68 lignes** (62 `D`, 6 `O`), dont **10 règles omises** (`77-19a-inventaire-regles.md`) ; sept faussetés, inexactitudes ou promesses (F1 à F5, F8 et la partie a de F10).
- **Ce que cette partie du chapitre mélange** : sept concepts sous des titres de jargon. Les lignes 459 à 552 (assistant, plan comptable, exercices) répètent en grande partie le manuel utilisateur ; les lignes 414 à 457 répètent *Installation* et *Configuration* ; l'inventaire marque ces lignes « doublon » ou « renvoi ».

## Faussetés et promesses trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| F1 | « ouvrir `http://localhost:8080` » comme adresse du premier accès (D06) | **fausse par défaut** : le compose publie le port **80** (`docker-compose.yml:162-163`) ; 8080 n'existe qu'après la liaison que décrit *Installation* | fait chercher un port |
| F2 | Les deux lignes du journal du break-glass, « WARN bootstrap: Recovery break-glass declenche… / ERROR bootstrap: Recovery effectue… » (D88) | **inexacte** : les messages réels portent des accents et un emoji (`bootstrap.rs:304-308, 379`) | l'administrateur cherche une chaîne qui n'existe pas, dans la procédure de secours |
| F3 | « le reset de l'administrateur correspondant au username configuré » (D85) | **inexacte** : la recherche est par nom, sans condition de rôle, et seul le mot de passe change (`bootstrap.rs:273, 320-322`) : un compte désactivé le reste | moyenne : on croit réactiver un compte |
| F4 | « message qui accuse à tort le rôle (#534) » (D107) | le numéro est **faux** : #534 est une autre demande ; la bonne est #1961 (ouverte) | faible |
| F5 | « l'exercice du 1er janvier au 31 décembre est créé automatiquement » (D118) | **inexacte** : l'exercice se crée aux dates choisies dans l'assistant (`onboarding.rs:1211-1233`) | faible |
| F8 | « Let's Encrypt automatique via Traefik / Caddy / Synology DSM » ; « mkcert + Traefik file provider » (D100) | **non établies**, noms de tiers ; *Installation* décrit les proxys que Kesh documente | faible |
| F10 | « conservation 10 ans, Swiss CO Art. 958f » ; versions, numéros d'issue et noms de logiciels tiers du corps (D01, D13, D92, D99, D112) | citation de loi (décision de la 77-24, F3) ; guide, points 13 et 14 | aucun |

Les faussetés F6, F7, F9 (et la partie b de F10) sont à la 77-19b. Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve). **Le défaut visible de D107** (le refus d'un 403 accuse le rôle) a son issue, #1961, ouverte : le manuel le dit sans numéro, et la phrase se retire quand l'issue est corrigée.

## Décisions de la fiche (à confirmer par la validation)

- **Dc1 — Plan des sections de cette fiche** : sept sections, trois parties chacune (le concept, comment faire, règles et limites) ; une étiquette par section citée par un `\ref`. Marqueurs `% R…` : `R1300`-`R1359` et `R1475`-`R1549`.

  | # | Section | Contenu |
  |---|---|---|
  | S1 | Créer le premier administrateur à l'écran (`R1300`-`R1319`) | `/setup` en étapes : adresse selon la liaison choisie (F1), nom, mot de passe (minimum en renvoi), confirmation, e-mail facultatif mais recommandé (O03) ; ce que l'écran refuse (nom avec `@`, « changeme », nom vide, mot de passe trop court : O01, O02) ; chaque refus compte dans le blocage de connexion (renvoi R036) ; avant le premier compte le reste de Kesh répond « configuration initiale requise » (O05) ; une trace `user.created` au journal (D98) ; le lien « Restaurer une sauvegarde » (D11) ; **renvoi** à `sec:fermer-acces` pour la protection (D05, D10, D12, D18) et à *Configuration* pour la voie par `.env` (D13, D14, D16) |
  | S2 | Ce que Kesh fait au démarrage (`R1320`-`R1334`) | le **tableau à six lignes** (D96) ; société provisoire seulement sur base sans société (D03) ; admin déclaratif et rattachement (D15) ; la réparation avant les cas (D97) sans version ni issue, renvoi `sec:reparation-installation` ; chaque avertissement cité mot pour mot |
  | S3 | Le mot de passe administrateur est perdu (`R1335`-`R1359`, **`sec:break-glass`**) | quand l'employer, ce qu'il fait (mot de passe, sessions, trace `admin_break_glass_reset` dite en mots), ce qu'il **ne fait pas** (rôle inchangé, compte désactivé non réactivé, nom inconnu, mot de passe identique : D85, D93, D94) ; **étapes** (arrêter, poser les deux variables, appliquer, lire les deux messages **mot pour mot**, se connecter, retirer, réappliquer : D86 à D91) ; sécurité de `.env` (`chmod 600`, D92) ; un mot de passe changé dans Kesh est écrasé tant que la variable diffère (D95) ; complémentaire de la récupération par e-mail (D38, une phrase de renvoi vers `sec:recovery-smtp` de la 77-19b) |
  | S9 | Un réseau local sans HTTPS (`R1475`-`R1479`, `sec:lan-http-only`) | **réduite** : D99 à D103 sont à 80 % des doublons de *Installation* (R093) et de *Configuration* (R998 à R1000) ; reste : la règle (HTTPS par défaut ; `KESH_COOKIE_SECURE=false` seulement sur un réseau de confiance), le message du démarrage cité mot pour mot en prose, renvoi `sec:servir-https` ; **le tableau d'outils tiers sort** (F8) |
  | S10 | Sortir de la démonstration (`R1480`-`R1489`, `sec:onboarding-config`) | `KESH_PRODUCTION_RESET` : valeurs acceptées, `up -d`, retirer après (D106) ; refus sans elle (D107, sans numéro) ; une installation de production n'est jamais remise à zéro (D108) ; ce que la réinitialisation vide, garde et révoque, **liste à relire au code** (D109 à D111) ; l'assistant en une phrase et renvoi au manuel utilisateur (D104, D105, D113 à D115) ; la réparation renvoyée à `sec:reparation-installation` (D112) |
  | S11 | Plan comptable et exercices (`R1490`-`R1509`) | **renvois** au manuel utilisateur (D116, D119) ; en propre : l'exercice se crée aux dates de l'assistant (D118) ; la réouverture est réservée à l'administrateur, refusée aux clés d'API, motif obligatoire de 500 caractères au plus (D120) |
  | S12 | Utilisateurs et rôles (`R1510`-`R1539`) | trois rôles, une société par utilisateur (D121) ; **un tableau de permissions réduit à ce que le code prouve** (D122) ; noms des rôles dans les quatre langues (D124) ; effet d'un changement de rôle et durée du jeton, hors bornes = défaut 15 (D125, O13) ; où se crée un utilisateur (D126) ; **le journal d'audit des consultants part en renvoi** (D123) |

- **Dc2 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps (guide, points 13 et 14 ; F3 de la 77-24 appliquée telle quelle). Les noms de produit de l'interface (« Réinitialiser pour la production ») sont des libellés, non des tiers.
- **Dc3 — Un chapitre, ses doublons en renvois.** Ce que *Installation*, *Configuration*, *Dépannage* ou le manuel utilisateur écrivent déjà devient un renvoi d'une phrase, jamais une copie : `grep -c` sur la valeur le prouve (AC5). Cette fiche **possède** : la procédure du break-glass et la matrice (Q1 de la 77-24, défaut), `KESH_PRODUCTION_RESET` et le tableau des rôles.
- **Dc4 — Les messages cités se lisent mot pour mot au code** : `bootstrap.rs:296, 304-308, 379, 280` ; `config.rs:1113-1118` (message de `KESH_COOKIE_SECURE=false`) ; `messages.ftl:2797-2812` (écran `/setup`). Espaces compris.
- **Dc5 — Une sauvegarde précède un geste qui écrit** : la réinitialisation pour la production vide toutes les données (S10) : **sauvegarde d'abord**, une phrase, renvoi à *Sauvegarde et restauration*. Le break-glass ne touche que le mot de passe : pas de sauvegarde exigée, mais le texte ne dit jamais « sans écriture ». `restart` et `up -d` : mêmes règles que la 77-24 (F4).
- **Dc6 — La forme de l'arrêt** (Q4, retenue le 2026-12-12) : S3 écrit `docker compose stop kesh-api -t 120`, suivi de la même demi-phrase que la 77-24 (une migration ne se coupe pas) ; **une seule forme dans le manuel**, celle que lit la garde G14.
- **Dc7 — Titres sans jargon** : « Création du compte administrateur initial (onboarding self-service) » devient « Créer le premier administrateur à l'écran » ; « J'ai oublié mon mot de passe administrateur (recovery break-glass) » devient « Le mot de passe administrateur est perdu » ; « Déploiement LAN HTTP-only (sans HTTPS) — v0.1.3+ » devient « Un réseau local sans HTTPS » ; « Configuration de la company via l'onboarding » devient « Sortir de la démonstration » ; « company », « wizard », « fail-fast », « flow » sortent (glossaire).
- **Dc8 — Marqueurs** : une règle possédée porte `% R1300`…`% R1359` ou `% R1475`…`% R1549` ; une règle de renvoi n'en a pas ; `structure` compte les marqueurs, ils égalent les lignes « garde » possédées de `77-19a-inventaire-regles.md`.
- **Dc9 — Annexe** : voir § *Périmètre exact* (élément commun) ; les deux entrées (0.22.0 et 0.23.0) concernent des fonctions de la 77-19b, la fenêtre de l'annexe (`utilisateur/annexes.tex:74`, de 0.26.0 à 0.17.8) se fixe à l'étape 0 par celle des deux fiches qui les écrit. Les mentions de version retirées de cette fiche (`0.18.0` : assistant, déjà à l'annexe ; `0.13.0`, `0.16.0` et antérieures : hors fenêtre) ne créent aucune entrée de plus.
- **Questions Q3 (partie), Q4, Q5 retenues le 2026-12-12** : voir § *Questions*.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-19b** (sœur) | même fichier `premier-demarrage.tex` ; `sec:recovery-smtp` cité par S3 (D38) ; note « chapitres réécrits » et annexe communes | chaque fiche ne touche que ses lignes ; **commits séparés, rebase de la seconde sur la première** ; le renvoi de S3 vers `sec:recovery-smtp` ne casse rien (l'étiquette existe déjà dans le chapitre actuel) |
| **77-24** (A13, livrée) | `depannage.tex:183-191` (`sec:admin-reset`) renvoie au titre de la section ; la 77-24 demandait l'étiquette ; `depannage.tex:153` et `:143` renvoient à `sec:lan-http-only` | pose `sec:break-glass` ; **corrige `depannage.tex:191`** ; conserve `sec:lan-http-only` |
| **77-17** (A3, A4, livrée) | `installation.tex:146-238` : protection du premier accès (R035, R036, R059, R061, R069, R088, R032), `sec:servir-https`, R093 | renvois ; **aucun marqueur de la 77-17 n'est recopié** |
| **77-18** (A5, livrée) | `configuration.tex:227-245` (compte de l'environnement, R1002 à R1008), `:155-181` (refus), R998 à R1000 ; elle n'a **pas** `KESH_PRODUCTION_RESET` (absent de ses tableaux) | renvois ; `KESH_PRODUCTION_RESET` se décrit ici (Q5) |
| **77-21** (A8, à venir) | `sec:reparation-installation` (`mise-a-jour-de-kesh.tex:49`), `sec:maj-0-13`, « Revenir à l'image précédente » ; D112 (réparation, cinq mentions de version et d'issue) | renvoi seulement ; **leg à la 77-21** : cette fiche retire la description de la réparation de son chapitre et dit en une phrase où elle est |
| **77-22** (A9, Epic 96) | `securite.tex:100` : « les trois rôles standards (cf. section Premier démarrage) » ; `:112` : conservation 10 ans (citation de loi) | le tableau des rôles reste ici (D122) ; **leg à la 77-22 et à l'Epic 96** : la ligne « conservation 10 ans (CO Art. 958f) » de `securite.tex:112` est à eux ; ce chapitre n'y touche pas |
| **77-20** (A7, à venir) | `sauvegarde-et-restauration.tex:341, 971` : `/setup` et le lien « Restaurer une sauvegarde » ; `sec:restauration-machine-neuve` | renvoi ; cette fiche ne décrit pas la restauration |
| **77-25** (annexes) | glossaire : « company », « wizard », « break-glass », « fail-fast » ; `administration/annexes.tex:18` cite `sec:admin-reset` | à signaler à la 77-25 (termes et étiquette) |
| **Manuel utilisateur** | `onboarding.tex:65-74` renvoie à ce chapitre pour `KESH_PRODUCTION_RESET` ; `plan-comptable.tex`, `exercices-comptables.tex:20, 65-84`, `tracabilite-journal-d-audit.tex` | **ne pas casser** la phrase de `onboarding.tex:74` (le renvoi vise « manuel d'administration » sans `\ref`) ; les autres reçoivent les renvois de S10 à S12 |
| **#1961** (ouverte) | le refus de la réinitialisation accuse le rôle (D107) | décrit sans numéro ; la phrase se retire à la correction |
| **Epic 102 / Epic 101** | branches `story/102-*` : conflit de texte possible sur `premier-demarrage.tex` si une de leurs fiches l'a touché | à l'étape 0, `git diff main..<branche> -- docs/manual/fr/chapitres/administration/premier-demarrage.tex` pour chaque branche distante qui le porte (lecture seule) |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à `77-19a-inventaire-regles.md` avec fichier et ligne ; le nombre de marqueurs `% R…` de cette fiche égale celui des lignes « garde » possédées (`structure`). Les faussetés F1 à F5, F8 et F10 (partie a) n'existent plus dans les sections de la fiche :
  `sed 's/\\_/_/g' f | grep -niE "8080|declenche|Jellyfin|Bitwarden|Vaultwarden|Let's Encrypt|Traefik|Caddy|mkcert|Cloudflare|OVH|958f|Synology DSM"`
  (**sonde positive** : rejouée sur le chapitre d'avant, ce motif trouve aujourd'hui les lignes 6, 14, 383, 392, 416, 426, 427 et 428 (relevé du 2026-12-12) ; consigner le résultat au Dev Agent Record) ne rend que des usages justifiés par écrit.
- **AC2 — Aucune loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans ces sections. `grep -nE "OLICo|Art\.|LSCSE|LTVA|LPD|CO "` : zéro ; `grep -nE "v?[0-9]+\.[0-9]+(\.[0-9]+)?|\\\\#[0-9]{2,4}|#[0-9]{2,4}"` : seulement des adresses d'exemple, des montants et des chiffres d'un message cité ; `grep -nF "KESH_PRODUCTION_RESET"` : des mentions du nom de la variable seulement.
- **AC3 — Les trois parties, le langage clair.** `mesure` (`--lignes` de chaque section réécrite) : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph` ; mesures avant (tableau ci-dessus) et après au Dev Agent Record.
- **AC4 — Les étiquettes.** `sec:lan-http-only` et `sec:onboarding-config` résolvent ; `sec:break-glass` existe et `depannage.tex:191` y renvoie ; tout `\ref` des sections de cette fiche vise une étiquette qui existe ; **aucun `\ref` ne vise le manuel utilisateur**.
- **AC5 — Pas de doublon.** Chaque règle possédée ailleurs (R032, R035, R036, R059, R061, R088, R093, R906, R998 à R1000, R1002 à R1008 : **le numéro ne suffit pas, il se cite avec son fichier**) est un renvoi. `grep -c` sur les deux chapitres : `KESH_COOKIE_SECURE` : au plus 3 (relevé de départ : 2 dans le chapitre actuel, hors tableau de *Configuration*).
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne et effet de l'inventaire classé « garde » ou « omise » figure aux sections : `/setup` (O01 à O05), le break-glass (D85, D93 à D95), `KESH_PRODUCTION_RESET` (D106 à D111), l'exercice (D118, D120), les rôles (D122, D125, O13). Les règles marquées « à relire » (D109 à D111, D117, D122, D125) sont **relevées à l'étape 0** ; une règle non prouvée **se retire**.
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (Dc4), espaces et accents compris ; chaque commande des sections a servi à l'étape 0 sur l'installation jetable, ou est écrite « non éprouvée » dans la fiche, pas dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G19 URL au tag, G26 noms de tiers : aucun nouveau, G29 liste des chapitres inchangée, G18, G25) ; `configuration_transmise` vert (G14 : la forme `stop kesh-api -t 120`, G15 : services et volumes cités existent).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus `localhost:8080` comme adresse par défaut, ni « declenche » sans accent, ni « Traefik », « mkcert » ; les deux messages du break-glass y sont mot pour mot ; la matrice a six lignes.
- **AC11 — La note et l'annexe, si cette fiche est la seconde livrée.** La note « chapitres réécrits » liste « Premier démarrage » ; l'annexe du manuel utilisateur a une entrée 0.22.0 et une entrée 0.23.0 (Dc9), chacune d'une phrase. Si la 77-19b est la seconde, ce critère est à elle et se lit ici comme « sans objet ».
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code, avant d'écrire, **les règles « à relire »** de l'inventaire (D109 à D111 liste de ce que la réinitialisation efface et garde, D117 type d'organisation, D122 permissions route par route, D125 clé d'API suit le rôle de son créateur) ; **le chemin de menu** de D126 contre les captures de l'interface ;
  **relire les `messages.ftl` des quatre langues** pour D124 ; lire `git diff` des branches `story/102-*`, `epic/101-*` contre `premier-demarrage.tex` ; **épreuves sur une installation jetable** (jamais sur la base du NAS) : le break-glass bout en bout (les deux messages, mot pour mot ; un compte désactivé ; un nom inconnu), `/setup` (chaque refus de O01 à O03), `KESH_PRODUCTION_RESET` posé puis retiré (`up -d`, non `restart`).
- [ ] T0 — Recompter l'inventaire par script (lignes `D` et `O`, omises) et le consigner au Dev Agent Record : attendu 68 lignes (62 `D`, 6 `O`), 10 règles omises.
- [ ] T1 — Réécrire S1 à S3 (`R1300`-`R1359`) : `\keshdebuttroisparties` en tête et `\keshfintroisparties` en queue de chaque section (le cadre du chapitre est posé par la première des deux fiches livrée, l'autre n'y touche pas) ; mesurer ; commit.
- [ ] T2 — S9 à S12 (`R1475`-`R1539`, marqueurs jusqu'à `R1549` réservés) ; commit.
- [ ] T3 — `depannage.tex:191` (renvoi à `sec:break-glass`), l'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [ ] T4 — **Si cette fiche est la seconde livrée** : la note « chapitres réécrits » et l'annexe (deux entrées, vérifiées contre les notes de version de GitHub, lecture seule) ; sinon, le dire en une phrase au Change Log ; commit.
- [ ] T5 — **Manuel** : relever dans les autres chapitres les règles que cette fiche possède désormais (`securite.tex:100`, `sauvegarde-et-restauration.tex:341, 971`, `configuration.tex:227`) et leurs mentions de loi, de version ou d'issue, pour les fiches des 77-20, 77-21, 77-22 et 77-25 ; aucune modification de leur texte ; commit.
- [ ] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ; `make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné.
Revue : `bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper. Prompt de la validation P1 : à écrire à côté de la fiche (`77-19a-validate-prompt-p1.md`).

## Angles morts assumés

- **Les chemins de menu de DSM et de Docker** : hors dépôt, non décrits.
- **Les cas rares qui ne faussent ni comptes ni données** (CLAUDE.md, 2026-12-04) : une phrase au plus, pas de recette.
- **Le tableau des permissions par route** : réduit à ce que l'étape 0 prouve ; la liste complète des routes par rôle est l'affaire de `securite.tex` (Epic 96).
- **Le défaut visible du refus de la réinitialisation** (D107, #1961) : décrit sans numéro, jusqu'à sa correction.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les sections « premier accès » du chapitre « Premier démarrage » sont réécrites en langage clair (création du premier administrateur, démarrage, mot de passe perdu, réseau sans HTTPS, sortie de la démonstration, exercices, rôles).
- La procédure du mot de passe administrateur perdu cite les deux messages exacts du journal, dit qu'elle ne réactive pas un compte désactivé et qu'elle s'applique à tout nom de compte, et se renvoie par une étiquette.
- L'adresse du premier accès n'est plus donnée en `localhost:8080` par défaut : elle dépend de la liaison du port choisie à l'installation.
- Les promesses sans appui sont retirées : outils de certificat nommés, citation de loi.
- Les règles que Kesh applique et que le chapitre ne disait pas sont écrites : refus de l'écran de création du premier compte, effet exact de la réinitialisation pour la production, durée du changement de rôle.

## Questions pour le Project Lead

- **Q1 — Scinder la story ? Décidée le 2026-12-12 par Guy : acceptée.** Cette fiche est la 77-19a ; la 77-19b prend les sections S4 à S8b. Les deux se rédigent dans le même fichier `.tex`, en commits séparés ; la 77-19b peut précéder.
- **Q3 (partie a) — Retirer le tableau d'outils de certificat (Traefik, mkcert, DNS challenge) ?** *Retenue le 2026-12-12* : **le retirer** (F8) ; le manuel d'administration dit ce que Kesh fait, *Installation* dit quels proxys il documente. (La partie CGV est à la 77-19b.)
- **Q4 — La forme de l'arrêt dans le break-glass.** *Retenue le 2026-12-12* : **`docker compose stop kesh-api -t 120` partout**, une seule forme dans le manuel (la garde G14 la lit), et la demi-phrase de la 77-24 (une migration en cours ne se coupe pas).
- **Q5 — Où décrire `KESH_PRODUCTION_RESET` ?** *Retenue le 2026-12-12* : **ici**, en S10, avec ses valeurs (`1`, `true`, `yes`, `on`) et le geste (`up -d`, retirer ensuite) ; elle n'est dans aucun tableau de *Configuration* (livrée), et `utilisateur/onboarding.tex:74` renvoie au manuel d'administration pour elle.
- Ces trois réponses appliquent des règles déjà en vigueur : pas de produit nommé, le manuel ne décrit que ce que Kesh fait, une seule forme pour la garde G14. Q2 (messageries nommées) est à la 77-19b.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `premier-demarrage.tex` (sept sections) ; `depannage.tex` (une ligne, 191) ; `77-19a-inventaire-regles.md` ; et, si cette fiche est la seconde livrée, `a-propos-de-ce-manuel.tex` (une ligne) et `utilisateur/annexes.tex` (deux entrées).
Sept sections pour une fiche, contre douze avant la scission : la règle de splitting préventif est tenue. Si la validation recycle ses défauts (N+1 de sévérité égale), le signaler au Project Lead sans attendre et proposer la variante simple (CLAUDE.md, § *Les cas rares s'écrivent*) ; S3 (mot de passe perdu) et S10 (réinitialisation) sont les plus denses.

### Ce qui doit rester vrai

- Les étiquettes de § *Périmètre exact* ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Aucun numéro d'issue, aucune mention de version, aucune citation de loi, aucun nom de tiers dans le corps.
- `securite.tex` n'est pas modifié ; aucun autre fichier que `premier-demarrage.tex` (ses lignes), `depannage.tex:191` et, si cette fiche est la seconde, la note et l'annexe n'est modifié (T5 : relevé seulement) ; **les sections de la 77-19b ne sont pas réécrites ici**.
- **Aucune commande n'est lancée sur la base du NAS** (`~/kesh/` en lecture seule) ; les épreuves de l'étape 0 se jouent sur une installation jetable.
- **Le texte ne dit jamais « sans écriture »** d'un redémarrage ou d'un `up -d` (rejouent le démarrage, qui peut écrire).

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `77-18-admin-configuration.md` et `77-24-admin-depannage-maintenance.md` (fiches modèles) et leurs inventaires, `77-19-admin-premier-demarrage.md` (fiche d'origine, `superseded`),
`crates/kesh-api/src/{main.rs,config.rs,auth/bootstrap.rs,routes/setup.rs,routes/onboarding.rs,routes/fiscal_years.rs,lib.rs}`, `crates/kesh-db/src/entities/user.rs`, `crates/kesh-i18n/locales/*/messages.ftl`, `docker-compose.yml`.

## Dev Agent Record

À remplir au développement (mesures après, relevé de l'étape 0, sonde positive de l'AC1, garde de texte).

## Change Log

- 2026-12-12 : fiche issue de la scission de la 77-19 (décision de Guy, Q1 acceptée), rédigée (Opus 5.5). Périmètre : S1, S2, S3, S9 à S12 (`l.4-41` et `l.368-552` du chapitre), marqueurs `R1300`-`R1359` et `R1475`-`R1549`. Inventaire `77-19a-inventaire-regles.md` : **68 lignes** (62 `D`, 6 `O`), dont **10 règles omises**
  (recompté par `grep -c`, périmètre : le fichier, de l'en-tête au tableau des faussetés ; la 77-19b en porte 72, soit 140 au total comme l'inventaire d'origine). Sept faussetés ou promesses retirées. Réponses Q3 (partie a), Q4 et Q5 retenues le 2026-12-12 ; Q2 et la partie CGV de Q3 sont à la 77-19b. Validation non commencée.
