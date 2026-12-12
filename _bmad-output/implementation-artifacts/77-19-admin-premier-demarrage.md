# Story 77-19 : Manuel d'administration, « Premier démarrage » (#1507)

Status: superseded

**Fiche remplacée le 2026-12-12** (décision de Guy du 2026-12-12, Q1 ci-dessous) : la story est scindée en `77-19a-admin-premier-acces.md` (« premier accès » : S1, S2, S3, S9 à S12 ; `R1300`-`R1359` et `R1475`-`R1549`) et `77-19b-admin-email-et-rappels.md` (« e-mail et rappels » : S4 à S8b ; `R1360`-`R1474`). Ce fichier est conservé pour mémoire et ne se développe plus ; l'inventaire d'origine l'est de même (`77-19-inventaire-regles.md`, scindé en `77-19a-inventaire-regles.md` et `77-19b-inventaire-regles.md`).

*Fiche rédigée le 2026-12-11 (Opus 5.5), selon le gabarit des fiches 77-18 et 77-24, dans le worktree `kesh-77-19`, branche `story/77-19-admin-premier-demarrage`
(partie de `origin/main` à `890ac04fe`, v0.26.0 ; les fiches 77-18 et 77-24, livrées, y sont). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement
d'API.** Aucune compilation, aucun gate, aucune installation jetable pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture seule) et les preuves sont des
lectures de code, citées avec leur ligne dans `77-19-inventaire-regles.md` ; ce qui n'a pas été relu est dit « à l'étape 0 ». Clé de `sprint-status.yaml` : `77-19-admin-premier-demarrage`.*

## Story

En tant qu'administrateur qui installe Kesh, je veux créer le premier compte sans exposer l'installation, savoir ce que Kesh fait au démarrage selon l'état de la base, et retrouver
l'accès quand le mot de passe est perdu, afin de ne jamais rester dehors ni laisser la porte ouverte.

En tant qu'administrateur, je veux régler l'envoi des e-mails (récupération du mot de passe, factures, rappels), l'essayer et lire pourquoi il échoue, afin que les clients reçoivent ce que Kesh
dit avoir envoyé.

En tant que relecteur, je veux que chaque règle du chapitre soit prouvée au code ou retirée, et que ce que Kesh refuse, borne ou laisse passer s'écrive au manuel, afin que le chapitre ne promette
rien que Kesh ne tient pas.

## Périmètre exact

Un chapitre du manuel d'administration, **entier** (A6 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Sous-sections avant |
|---|---|---|
| `premier-demarrage.tex` | 552 | 11 `\subsection`, 17 `\subsubsection`, 4 `\paragraph`, aucune des trois parties |

**Étiquettes à conserver** (citées ailleurs, vérifié le 2026-12-11) : `sec:recovery-smtp` (`depannage.tex`, `configuration.tex:397`, `prerequis-systeme.tex:201`), `sec:lan-http-only`
(`depannage.tex:143`, `installation.tex:279`, `configuration.tex`), `sec:onboarding-config` (`le-serveur-mcp.tex`, `mise-a-jour-de-kesh.tex`), `sec:dunning-settings-admin`
(`mise-a-jour-de-kesh.tex`) ; `sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` (aucun renvoi externe, conservées par prudence). **Étiquette à poser** : `sec:break-glass`
sur la section du mot de passe perdu (demande de la fiche 77-24, S5 : le renvoi de `depannage.tex:191` se fait aujourd'hui par le titre de la section et casserait sans erreur de compilation si
elle était renommée) ; **`depannage.tex:191` passe à ce `\ref`** (une ligne d'un chapitre déjà fusionné : seule modification hors du chapitre, avec les trois suivantes).

Plus : **une ligne** dans la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`) ; l'annexe « Ce qui a changé, version par version » du manuel utilisateur
(`sec:evolutions-par-version`, `utilisateur/annexes.tex:74`, F9) ; `77-19-inventaire-regles.md` (140 lignes, fournie avec cette fiche).

**Hors périmètre** : la protection du premier accès et les deux voies d'installation (*Installation*, `sec:fermer-acces`, R035, R059, R061, R069, 77-17) ; toutes les variables `KESH_*` et leurs refus
(*Configuration*, `sec:smtp-variables`, `sec:refus-demarrage`, R906, R932 à R939, R987 à R1013, R1053 à R1062, 77-18) ; le symptôme « la réparation de l'installation échoue » et la
perte du mot de passe côté dépannage (*Dépannage*, `sec:admin-reset`, 77-24) ; la réparation et le retour de version (*Mise à jour*, `sec:reparation-installation`, 77-21) ; la restauration
(`sec:restauration-machine-neuve`, 77-20) ; le journal d'audit et le RBAC par route (`securite.tex`, Epic 96 : **jamais modifié ici**) ; la lecture de l'assistant, du plan comptable et des exercices
par l'utilisateur (manuel utilisateur, chapitres *Onboarding*, *Plan comptable*, *Exercices comptables* : **aucun `\ref` vers le manuel utilisateur**, on écrit « manuel utilisateur, chapitre … »).

## Contexte relevé (mesures refaites le 2026-12-11 à `890ac04fe`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure premier-demarrage.tex --lignes 1-999`) :

  | Phrases | Au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure | Marqueurs | Sous-sections |
  |---|---|---|---|---|---|---|---|
  | 339 | 71 | 78 mots (l. 506) | 6 | 3 (« relance » l. 334, « encaissement » l. 348 et 365) | 34 | 0 | 11 |

- **Mentions de version, d'issue, de loi et de tiers dans le corps** (recomptées le 2026-12-11 par `grep -noE`, périmètre : le fichier entier) : **26** mentions de version
  (`0.1.2` à `0.26`, sans compter `127.0.0.1` ni les montants `0.00`) ; **14** mentions d'issue (six numéros : `\#173`, `\#528`, `\#534`, `\#542`, `\#1187`, `\#1200`) ; **1** citation de loi
  (« Swiss CO Art. 958f », l. 392) ; noms de tiers : Jellyfin, Bitwarden, Vaultwarden, Gmail, Postfix, Synology (3), Traefik (3), Caddy, mkcert, Cloudflare, OVH, « Let's Encrypt » (2), SIX.
  Tout sort du corps (guide, points 13 et 14 ; décision de la 77-24, F3).
- **Bilan de l'inventaire** : **140 lignes** (126 `D`, 14 `O`), dont **20 règles omises** ; dix faussetés, inexactitudes ou promesses (F1 à F10 de l'inventaire). Voir sa section « Règles omises ».
- **Ce que le chapitre mélange** : douze concepts sous un seul titre « Premier démarrage ». Le chapitre fait 552 lignes, mais un tiers (l. 459 à 552 : assistant, plan comptable, exercices, rôles) répète le
  manuel utilisateur, et un quart (l. 43 à 146, tableau de variables, exemples de messagerie) répète *Configuration* ; l'inventaire marque ces lignes « doublon » ou « renvoi ».

## Faussetés et promesses trouvées (retirées sans issue)

| # | Texte | Pourquoi | Gravité pour la production |
|---|---|---|---|
| P1 | « ouvrir `http://localhost:8080` » comme adresse du premier accès (D06) | **fausse par défaut** : le compose publie le port **80** (`docker-compose.yml:162-163`) ; 8080 n'existe qu'après la liaison que décrit *Installation* | fait chercher un port |
| P2 | Les deux lignes du journal du break-glass, « WARN bootstrap: Recovery break-glass declenche… / ERROR bootstrap: Recovery effectue… » (D88) | **inexacte** : les messages réels portent des accents et un emoji (`bootstrap.rs:304-308, 379`) | l'administrateur cherche une chaîne qui n'existe pas, dans la procédure de secours |
| P3 | « le reset de l'administrateur correspondant au username configuré » (D85) | **inexacte** : la recherche est par nom, sans condition de rôle, et seul le mot de passe change (`bootstrap.rs:273, 320-322`) : un compte désactivé le reste | moyenne : on croit réactiver un compte |
| P4 | « message qui accuse à tort le rôle (#534) » (D107) | le numéro est **faux** : #534 est une autre demande ; la bonne est #1961 (ouverte) | faible |
| P5 | « l'exercice du 1er janvier au 31 décembre est créé automatiquement » (D118) | **inexacte** : l'exercice se crée aux dates choisies dans l'assistant (`onboarding.rs:1211-1233`) | faible |
| P6 | « après un changement de `KESH_SMTP_*`, redémarrez Kesh » (D55) | **fausse** : `restart` ne relit pas `.env` (R032), il faut `up -d` | moyenne : la nouvelle valeur ne prend pas |
| P7 | Exemples « Gmail (mot de passe d'application) » et « Synology Mail Server (compte dédié) » ; « USER, PASSWORD et FROM obligatoires même sans authentification » (D24) | **promesses non établies**, noms de tiers ; la dernière n'est vraie que pour la récupération activée | moyenne |
| P8 | « Let's Encrypt automatique via Traefik / Caddy / Synology DSM » ; « mkcert + Traefik file provider » (D100) | **non établies**, noms de tiers ; *Installation* décrit les proxys que Kesh documente | faible |
| P9 | « frais légalement exigibles si les CGV les prévoient et que le client les a acceptées » (D82) | avis de droit | faible |
| P10 | « conservation 10 ans, Swiss CO Art. 958f » ; versions, numéros d'issue et noms de logiciels tiers du corps (D01, D13, D92, D99, D112) | citation de loi (décision de la 77-24, F3) ; guide, points 13 et 14 | aucun |

Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve). **Le défaut visible de D107** (le refus d'un 403 accuse le rôle) a son issue,
#1961, ouverte : le manuel le dit sans numéro, et la phrase se retire quand l'issue est corrigée.

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan du chapitre** : douze sections, trois parties chacune (le concept, comment faire, règles et limites) ; une étiquette par section citée par un `\ref`. **Marqueurs `% R…` : bloc `R1300` à `R1549`**
  (libre le 2026-12-11 : le plus grand marqueur trouvé dans `docs/manual` et `_bmad-output` de `main` et de toutes les branches distantes est `R1259` ; `R700`-`R899` : 77-24 ; `R900`-`R1112` : 77-18).

  | # | Section | Contenu |
  |---|---|---|
  | S1 | Créer le premier administrateur à l'écran (`R1300`-`R1319`) | `/setup` en étapes : adresse selon la liaison choisie (P1), nom, mot de passe (minimum en renvoi), confirmation, e-mail facultatif mais recommandé (O03) ; ce que l'écran refuse (nom avec `@`, « changeme », nom vide, mot de passe trop court : O01, O02) ; chaque refus compte dans le blocage de connexion (renvoi R036) ; avant le premier compte le reste de Kesh répond « configuration initiale requise » (O05) ; une trace `user.created` au journal (D98) ; le lien « Restaurer une sauvegarde » (D11) ; **renvoi** à `sec:fermer-acces` pour la protection (D05, D10, D12, D18) et à *Configuration* pour la voie par `.env` (D13, D14, D16) |
  | S2 | Ce que Kesh fait au démarrage (`R1320`-`R1334`) | le **tableau à six lignes** (D96) ; société provisoire seulement sur base sans société (D03) ; admin déclaratif et rattachement (D15) ; la réparation avant les cas (D97) sans version ni issue, renvoi `sec:reparation-installation` ; chaque avertissement cité mot pour mot |
  | S3 | Le mot de passe administrateur est perdu (`R1335`-`R1359`, **`sec:break-glass`**) | quand l'employer, ce qu'il fait (mot de passe, sessions, trace `admin_break_glass_reset` dite en mots), ce qu'il **ne fait pas** (rôle inchangé, compte désactivé non réactivé, nom inconnu, mot de passe identique : D85, D93, D94) ; **étapes** (arrêter, poser les deux variables, appliquer, lire les deux messages **mot pour mot**, se connecter, retirer, réappliquer : D86 à D91) ; sécurité de `.env` (`chmod 600`, D92) ; un mot de passe changé dans Kesh est écrasé tant que la variable diffère (D95) ; complémentaire de S4 (D38) |
  | S4 | Récupération du mot de passe par e-mail (`R1360`-`R1389`, `sec:recovery-smtp`) | concept (D19) ; **renvoi** à `sec:smtp-variables` pour les variables (D21 à D23 : le tableau sort) ; ce que fait Kesh : même réponse que le compte existe ou non (D25), lien de 30 minutes à usage unique, empreinte seule stockée (D26), une nouvelle demande invalide la précédente (O06), nom ou e-mail, e-mail partagé et compte désactivé exclus (O07), langue de l'installation (O08), sessions révoquées (D27) ; limites : 5 par fenêtre de 15 minutes, 30 minutes de blocage, même compteur pour la demande et la confirmation (D29, O09), **par adresse TCP** derrière un proxy (D35, sans numéro) ; l'option coupée n'offre ni route ni lien (O10) ; **essai de bout en bout** en étapes (D30, D31) ; cas rare (D37) en une phrase |
  | S5 | Envoyer les factures par e-mail (`R1390`-`R1409`, `sec:invoice-email`) | concept (D39, D40) ; activation en renvoi (D41) ; identité d'expédition (D42) ; ce qui s'envoie et ce qui est refusé (O11) ; quota de 20 partagé avec les rappels (D44, O12) ; trace `invoice.emailed` (D46) ; renvoi autorisé (D47) ; « remis au serveur », pas accusé de réception (D48) ; une phrase de conseil sur l'adresse de l'expéditeur (D43) |
  | S6 | Vérifier l'envoi : l'e-mail d'essai (`R1410`-`R1429`, `sec:email-test`) | section récente et exacte (66-1a, 66-1b) : **gardée**, resserrée ; les sept messages en tableau `keshrefus` (D56) ; cadence, durées, `up -d` et non « redémarrez » (D55, P6) ; ce que l'essai ne fait pas (D51 à D53) ; protections (D57) |
  | S7 | Modèles d'e-mail (`R1430`-`R1444`, `sec:email-templates-admin`) | D58 à D65 ; la cascade en quatre étapes (D64) ; verrou de version et refus des champs vides (D65) |
  | S8 | Rappels : niveaux et période de grâce (`R1445`-`R1459`, `sec:dunning-settings-admin`) | D66 à D72, D81 ; **sans** « depuis la version… » |
  | S8b | Le compte de produit des frais de rappel (`R1460`-`R1474`) | D73 à D80, D82 (sans avis de droit), D83 en renvoi ; **à scinder en deux sections si la validation recycle** (voir Dev Notes) |
  | S9 | Un réseau local sans HTTPS (`R1475`-`R1479`, `sec:lan-http-only`) | **réduite** : D99 à D103 sont à 80 % des doublons de *Installation* (R093) et de *Configuration* (R998 à R1000) ; reste : la règle (HTTPS par défaut ; `KESH_COOKIE_SECURE=false` seulement sur un réseau de confiance), le message du démarrage cité mot pour mot en prose, renvoi `sec:servir-https` ; **le tableau d'outils tiers sort** (P8) |
  | S10 | Sortir de la démonstration (`R1480`-`R1489`, `sec:onboarding-config`) | `KESH_PRODUCTION_RESET` : valeurs acceptées, `up -d`, retirer après (D106) ; refus sans elle (D107, sans numéro) ; une installation de production n'est jamais remise à zéro (D108) ; ce que la réinitialisation vide, garde et révoque, **liste à relire au code** (D109 à D111) ; l'assistant en une phrase et renvoi au manuel utilisateur (D104, D105, D113 à D115) ; la réparation renvoyée à `sec:reparation-installation` (D112) |
  | S11 | Plan comptable et exercices (`R1490`-`R1509`) | **renvois** au manuel utilisateur (D116, D119) ; en propre : l'exercice se crée aux dates de l'assistant (D118) ; la réouverture est réservée à l'administrateur, refusée aux clés d'API, motif obligatoire de 500 caractères au plus (D120) |
  | S12 | Utilisateurs et rôles (`R1510`-`R1539`) | trois rôles, une société par utilisateur (D121) ; **un tableau de permissions réduit à ce que le code prouve** (D122) ; noms des rôles dans les quatre langues (D124) ; effet d'un changement de rôle et durée du jeton, hors bornes = défaut 15 (D125, O13) ; où se crée un utilisateur (D126) ; **le journal d'audit des consultants part en renvoi** (D123) |

- **F2 — Aucune citation de loi, aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps (guide, points 13 et 14 ; F3 de la 77-24 appliquée telle quelle). Les noms de produit
  de l'interface (« Mot de passe oublié ? », « Réinitialiser pour la production ») sont des libellés, non des tiers.
- **F3 — Un chapitre, ses doublons en renvois.** Ce que *Installation*, *Configuration*, *Dépannage* ou le manuel utilisateur écrivent déjà devient un renvoi d'une phrase, jamais une copie :
  `grep -c` sur la valeur le prouve (AC5). Ce chapitre **possède** : la procédure du break-glass et la matrice (Q1 de la 77-24, défaut), la récupération par e-mail, l'envoi et l'essai, les modèles,
  les réglages des rappels, `KESH_PRODUCTION_RESET` et le tableau des rôles.
- **F4 — Les messages cités se lisent mot pour mot au code** : `bootstrap.rs:296, 304-308, 379, 280` ; `messages.ftl:4956-4962` (les sept messages de l'essai, déjà exacts au manuel) ; `config.rs:1113-1118`
  (message de `KESH_COOKIE_SECURE=false`) ; `messages.ftl:2797-2812` (écran `/setup`). Espaces compris.
- **F5 — Une sauvegarde précède un geste qui écrit** : la réinitialisation pour la production vide toutes les données (S10) : **sauvegarde d'abord**, une phrase, renvoi à *Sauvegarde et restauration*.
  Le break-glass et la récupération ne touchent que le mot de passe : pas de sauvegarde exigée, mais le texte ne dit jamais « sans écriture ». `restart` et `up -d` : mêmes règles que la 77-24 (F4).
- **F6 — La forme de l'arrêt** : S3 écrit `docker compose stop kesh-api` suivi de la même demi-phrase que la 77-24 (une migration ne se coupe pas), **forme à trancher : Q4**.
- **F7 — Titres sans jargon** : « Création du compte administrateur initial (onboarding self-service) » devient « Créer le premier administrateur à l'écran » ; « J'ai oublié mon mot de passe administrateur
  (recovery break-glass) » devient « Le mot de passe administrateur est perdu » ; « Déploiement LAN HTTP-only (sans HTTPS) — v0.1.3+ » devient « Un réseau local sans HTTPS » ; « Configuration de la
  company via l'onboarding » devient « Sortir de la démonstration » ; « company », « wizard », « fail-fast », « flow » sortent (glossaire).
- **F8 — Marqueurs** : une règle possédée porte `% R1300`…`% R1549` ; une règle de renvoi n'en a pas ; `structure` compte les marqueurs, ils égalent les lignes « garde » possédées de l'inventaire.
- **F9 — Annexe** : la fenêtre des quinze dernières versions (`utilisateur/annexes.tex:74`) va de 0.26.0 à 0.17.8. Mentions de version retirées **dans la fenêtre** : `0.18.0` (assistant : déjà à l'annexe),
  `0.19.1` (montants ambigus : déjà à l'annexe), `0.22.0` (e-mail d'essai : **absente**), `0.23.0` (frais de rappel comptabilisés à l'encaissement et QR-facture du rappel : **absente** ; l'entrée
  existante de 0.23.0 ne parle que du titre d'un PDF) ; `0.13.0`, `0.16.0` et les versions antérieures sont hors fenêtre. **Deux entrées à écrire** (0.22.0 et 0.23.0), une phrase chacune,
  vérifiées à l'étape 0 contre les notes de version de GitHub (lecture seule).

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-24** (A13, livrée) | `depannage.tex:183-191` (`sec:admin-reset`) renvoie au titre de la section ; la 77-24 demandait l'étiquette ; `depannage.tex:153` et `:143` renvoient à `sec:lan-http-only` | pose `sec:break-glass` ; **corrige `depannage.tex:191`** ; conserve `sec:lan-http-only` |
| **77-17** (A3, A4, livrée) | `installation.tex:146-238` : protection du premier accès (R035, R036, R059, R061, R069, R088, R032), `sec:servir-https`, R093 | renvois ; **aucun marqueur de la 77-17 n'est recopié** |
| **77-18** (A5, livrée) | `configuration.tex:227-245` (compte de l'environnement, R1002 à R1008), `:397-440` (`sec:smtp-variables`, R932 à R939, R1053 à R1062), `:155-181` (refus) ; elle n'a **pas** `KESH_PRODUCTION_RESET` (absent de ses tableaux) | renvois ; `KESH_PRODUCTION_RESET` se décrit ici (Q5) |
| **77-21** (A8, à venir) | `sec:reparation-installation` (`mise-a-jour-de-kesh.tex:49`), `sec:maj-0-13`, « Revenir à l'image précédente » ; D112 (réparation, cinq mentions de version et d'issue) | renvoi seulement ; **leg à la 77-21** : la 77-19 retire la description de la réparation de son chapitre et dit en une phrase où elle est |
| **77-22** (A9, Epic 96) | `securite.tex:100` : « les trois rôles standards (cf. section Premier démarrage) » ; `:112` : conservation 10 ans (citation de loi) | le tableau des rôles reste ici (D122) ; **leg à la 77-22 et à l'Epic 96** : la ligne « conservation 10 ans (CO Art. 958f) » de `securite.tex:112` est à eux ; ce chapitre n'y touche pas |
| **77-20** (A7, à venir) | `sauvegarde-et-restauration.tex:341, 971` : `/setup` et le lien « Restaurer une sauvegarde » ; `sec:restauration-machine-neuve` | renvoi ; la 77-19 ne décrit pas la restauration |
| **77-25** (annexes) | glossaire : « company », « wizard », « break-glass », « fail-fast » ; `administration/annexes.tex:18` cite `sec:admin-reset` | à signaler à la 77-25 (termes et étiquette) |
| **Manuel utilisateur** | `onboarding.tex:65-74` renvoie à ce chapitre pour `KESH_PRODUCTION_RESET` ; `plan-comptable.tex`, `exercices-comptables.tex:20, 65-84`, `tracabilite-journal-d-audit.tex` | **ne pas casser** la phrase de `onboarding.tex:74` (le renvoi vise « manuel d'administration » sans `\ref`) ; les trois autres reçoivent les renvois de S10 à S12 |
| **#1961** (ouverte) | le refus de la réinitialisation accuse le rôle (D107) | décrit sans numéro ; la phrase se retire à la correction |
| **#173** (ouverte) | limitation par adresse derrière un proxy (D35) | décrite sans numéro |
| **Epic 102 / Epic 101** | branches `story/102-*` : conflit de texte possible sur `premier-demarrage.tex` si une de leurs fiches l'a touché | à l'étape 0, `git diff main..<branche> -- docs/manual/fr/chapitres/administration/premier-demarrage.tex` pour chaque branche distante qui le porte (lecture seule) |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à l'inventaire avec fichier et ligne ; le nombre de marqueurs `% R…` égale celui des lignes « garde » possédées (`structure`). Les dix faussetés P1 à P10 n'existent plus :
  `sed 's/\\_/_/g' f | grep -niE "8080|declenche|Gmail|Postfix|Synology|Traefik|Caddy|mkcert|Cloudflare|OVH|Let's Encrypt|Jellyfin|Bitwarden|Vaultwarden|légalement|958f|redémarrez"`
  (**sonde positive** : rejouée sur le chapitre d'avant, il trouve aujourd'hui les lignes 6, 14, 80, 81, 83, 85, 87, 98, 133, 253, 361, 383, 392, 416, 426, 427 et 428 (relevé du 2026-12-11) ; consigner le résultat au Dev Agent Record) ne rend que des usages justifiés par écrit.
- **AC2 — Aucune loi, aucune version, aucun numéro d'issue, aucun nom de tiers.** `grep -nE "OLICo|Art\.|LSCSE|LTVA|LPD|CO "` : zéro ; `grep -nE "v?[0-9]+\.[0-9]+(\.[0-9]+)?|\\\\#[0-9]{2,4}|#[0-9]{2,4}"` :
  seulement des adresses d'exemple, des montants (`0.00`, `1'250`) et des chiffres d'un message cité ; `grep -nF "KESH_PRODUCTION_RESET"` : des mentions du nom de la variable seulement.
- **AC3 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter
  (« relance », « encaissement » deviennent « rappel », « règlement ») ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph` ; mesures avant et après au Dev Agent Record.
- **AC4 — Les étiquettes.** `sec:recovery-smtp`, `sec:lan-http-only`, `sec:onboarding-config`, `sec:dunning-settings-admin`, `sec:invoice-email`, `sec:email-test`, `sec:email-templates-admin` résolvent ; `sec:break-glass` existe et
  `depannage.tex:191` y renvoie ; tout `\ref` du chapitre vise une étiquette qui existe ; **aucun `\ref` ne vise le manuel utilisateur**.
- **AC5 — Pas de doublon.** Chaque règle possédée ailleurs (R032, R035, R036, R059, R061, R088, R093, R906, R932 à R939, R998 à R1000, R1002 à R1008, R1053 à R1062 : **le numéro ne suffit pas, il se cite avec son fichier**)
  est un renvoi. `grep -c` sur les deux chapitres : `KESH_SMTP_HOST` : 1 au plus (dans l'étape d'essai), `smtp.gmail.com` : 0, tableau de variables SMTP : 0, `KESH_COOKIE_SECURE` : au plus 3.
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne et effet de l'inventaire classé « garde » ou « omise » figure au chapitre : `/setup` (O01 à O05), le break-glass (D85, D93 à D95), la récupération (O06 à O10),
  l'envoi (O11, O12), les modèles (D65), les rappels (D69, D72, D75 à D80), `KESH_PRODUCTION_RESET` (D106 à D111), les rôles (D122, D125, O13). Les règles marquées « à relire » à l'inventaire sont **relevées à l'étape 0** ; une règle non prouvée **se retire**.
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (F4), espaces et accents compris ; chaque commande du chapitre a servi à l'étape 0 sur l'installation jetable, ou est écrite « non éprouvée » dans la fiche, pas dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G19 URL au tag, G26 noms de tiers : aucun nouveau, G29 liste des chapitres inchangée, G18, G25) ; `configuration_transmise` vert (G14, G15 : services et volumes cités existent).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF du manuel d'administration compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus `localhost:8080` comme adresse par défaut, ni « declenche » sans accent, ni
  « Gmail », « Traefik », « mkcert » ; les sept messages de l'essai y sont mot pour mot ; la matrice a six lignes.
- **AC11 — La note et l'annexe.** La note « chapitres réécrits » liste « Premier démarrage » ; l'annexe du manuel utilisateur a une entrée 0.22.0 et une entrée 0.23.0 (F9), chacune d'une phrase.
- **AC12 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code, avant d'écrire, **les règles « à relire »** de l'inventaire (D34 horloge et fenêtre du lien, D47 écrasement de la date de renvoi, D69 champ vidé et valeur ancienne, D70 saisie d'un montant, D74
  condition « ≠ compte de créance », D76 et D77 grâce et archivage du compte, D80 cas après coup, D109 à D111 liste de ce que la réinitialisation efface et garde) ; **les chemins de menu** de D42, D49, D58, D66, D73, D126 contre les captures de l'interface ;
  relever `D29` (libellés d'audit) ; **relire les `messages.ftl` des quatre langues** pour D56 et D124 ; fixer la fenêtre de l'annexe (F9) contre les notes de version de GitHub (lecture seule) ; lire `git diff` des branches
  `story/102-*`, `epic/101-*` contre `premier-demarrage.tex` ; **épreuves sur une installation jetable** (jamais sur la base du NAS) : le break-glass bout en bout (les deux messages, mot pour mot ; un compte désactivé ; un nom inconnu),
  `/setup` (chaque refus de O01 à O03), `KESH_PRODUCTION_RESET` posé puis retiré (`up -d`, non `restart`), l'essai d'envoi avec un relais jetable, `up -d` après un changement de `KESH_SMTP_*`.
- [ ] T0 — Recompter l'inventaire par script (lignes `D` et `O`, omises) et le consigner au Dev Agent Record.
- [ ] T1 — Réécrire S1 à S3 (`R1300`-`R1359`) : `\keshdebuttroisparties` en tête, `\keshfintroisparties` en queue ; mesurer ; commit.
- [ ] T2 — S4 à S6 (`R1360`-`R1429`) ; commit.
- [ ] T3 — S7, S8, S8b (`R1430`-`R1474`) ; commit.
- [ ] T4 — S9 à S12 (`R1475`-`R1539`) ; commit.
- [ ] T5 — `depannage.tex:191`, la note « chapitres réécrits », l'annexe (deux entrées), l'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [ ] T6 — **Manuel** : relever dans les autres chapitres les règles que ce chapitre possède désormais (`securite.tex:100`, `sauvegarde-et-restauration.tex:341, 971`, `configuration.tex:227, 397`) et leurs mentions de loi, de version ou d'issue pour les fiches
  des 77-20, 77-21, 77-22 et 77-25 ; aucune modification de leur texte ; commit.
- [ ] T7 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise)'` ;
`make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Revue :
`bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper.
Prompt de la validation P1 : à écrire à côté de la fiche (`77-19-validate-prompt-p1.md`).

## Angles morts assumés

- **Les formes exactes des messages du serveur d'envoi** : le « Détail technique » est la réponse du serveur, non traduite ; Kesh n'en maîtrise pas le texte.
- **La délivrabilité** (SPF, DKIM, rebonds) : Kesh remet au serveur d'envoi et s'arrête là ; une phrase de conseil, aucune promesse.
- **Les chemins de menu de DSM et de Docker** : hors dépôt, non décrits.
- **Les cas rares qui ne faussent ni comptes ni données** (CLAUDE.md, 2026-12-04) : l'arrêt du serveur pendant l'envoi d'un lien (D37), le décalage d'horloge (D34, si non prouvé) : une phrase au plus, pas de recette.
- **Le tableau des permissions par route** : réduit à ce que l'étape 0 prouve ; la liste complète des routes par rôle est l'affaire de `securite.tex` (Epic 96).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : le chapitre « Premier démarrage » est réécrit en langage clair, section par section.
- La procédure du mot de passe administrateur perdu cite les deux messages exacts du journal, dit qu'elle ne réactive pas un compte désactivé et qu'elle s'applique à tout nom de compte, et se renvoie par une étiquette.
- L'adresse du premier accès n'est plus donnée en `localhost:8080` par défaut : elle dépend de la liaison du port choisie à l'installation.
- Les promesses sans appui sont retirées : exemples nommés de messagerie, outils de certificat, avis de droit sur les frais de rappel, citation de loi.
- Les règles que Kesh applique et que le chapitre ne disait pas sont écrites : refus de l'écran de création du premier compte, lien de récupération remplacé par le suivant, quota partagé entre factures et rappels.

## Questions pour le Project Lead (aucune ne bloque la rédaction ; la fiche avance sur la réponse par défaut)

- **Q1 — Scinder la story ?** Le chapitre porte douze sections, 140 lignes d'inventaire et 250 marqueurs réservés : au-delà de la limite de cinq modules de la règle de splitting préventif, et la 77-24 (deux chapitres de 160 lignes) a fermé
  sa validation au plafond de huit passes. *Recommandation* : **scinder au kickoff, sans condition** : **77-19a « premier accès »** (S1, S2, S3, S9, S10, S11, S12 : `R1300`-`R1359`, `R1475`-`R1549`, dépend du seul code d'amorçage) et
  **77-19b « e-mail et rappels »** (S4 à S8b : `R1360`-`R1474`, dépend de *Configuration*). Les deux se rédigent dans le même fichier `.tex` en deux commits ; la 77-19b peut précéder. *Variante* : une story unique, avec la coupe
  « 77-19a / 77-19b » proposée mais non appliquée (la forme de la 77-24).
- **Q2 — Retirer les exemples de messagerie nommés (Gmail, Postfix local, Synology Mail Server) et le conseil de délivrabilité par domaine ?** Aucun fichier du dépôt ne les établit (P7) ; *Configuration* porte déjà le tableau des variables. *Recommandation* :
  **les retirer**, garder un exemple générique avec des valeurs d'exemple et une phrase sur le port 587 et STARTTLS (R1061). *Variante* : les garder, avec la réserve « non éprouvé par Kesh ».
- **Q3 — Retirer l'avis de droit sur les frais de rappel (CGV) et le tableau d'outils de certificat (Traefik, mkcert, DNS challenge) ?** Ni l'un ni l'autre n'est établi par le code (P8, P9). *Recommandation* : **les retirer** ; le manuel
  d'administration dit ce que Kesh fait, *Installation* dit quels proxys il documente. *Variante* : garder la phrase sur les CGV, en la reformulant « votre contrat doit prévoir les frais ».
- **Q4 — La forme de l'arrêt dans le break-glass : `docker compose stop kesh-api` ou `docker compose stop kesh-api -t 120` ?** La 77-24 impose `-t 120` pour le conteneur qui sort ou boucle, avec la raison (une migration en cours ne se coupe pas). Ici le conteneur
  tourne normalement. *Recommandation* : **`-t 120` partout**, une seule forme dans le manuel (la garde G14 la lit), et la demi-phrase de la 77-24. *Variante* : `stop` simple, plus court, 10 secondes avant l'arrêt forcé.
- **Q5 — Où décrire `KESH_PRODUCTION_RESET` ?** Elle n'est dans aucun tableau de *Configuration* (livrée) ; `utilisateur/onboarding.tex:74` renvoie au manuel d'administration pour elle. *Recommandation* : **ici**, en S10, avec ses valeurs
  (`1`, `true`, `yes`, `on`) et le geste (`up -d`, retirer ensuite). *Variante* : ajouter une ligne au tableau de *Configuration* (réouverture d'un chapitre livré, garde `configuration_transmise` à relire) et renvoyer.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `premier-demarrage.tex` ; `depannage.tex` (une ligne, 191) ; `a-propos-de-ce-manuel.tex` (une ligne) ; `utilisateur/annexes.tex` (deux entrées) ; `77-19-inventaire-regles.md`.
**Douze sections pour un chapitre** : **Q1 propose de scinder au kickoff**. Si la validation recycle ses défauts (N+1 de sévérité égale), signaler et scinder au chapitre, sans attendre : 77-19a (S1 à S3, S9 à S12) et 77-19b
(S4 à S8b). **S8b** (compte de produit des frais) est la plus dense (D73 à D83, cinq règles à relire) : c'est la première candidate à une section à part.

### Ce qui doit rester vrai

- Les étiquettes de § *Périmètre exact* ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Aucun numéro d'issue, aucune mention de version, aucune citation de loi, aucun nom de tiers dans le corps.
- `securite.tex` n'est pas modifié ; aucun autre chapitre que `depannage.tex:191` (une ligne), `a-propos-de-ce-manuel.tex` et l'annexe n'est modifié (T6 : relevé seulement).
- **Aucune commande n'est lancée sur la base du NAS** (`~/kesh/` en lecture seule) ; les épreuves de l'étape 0 se jouent sur une installation jetable.
- **Le texte du chapitre ne dit jamais « sans écriture »** d'un redémarrage ou d'un `up -d` (rejouent le démarrage, qui peut écrire).

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `77-18-admin-configuration.md` et `77-24-admin-depannage-maintenance.md` (fiches modèles) et leurs inventaires,
`crates/kesh-api/src/{main.rs,config.rs,auth/bootstrap.rs,routes/setup.rs,routes/auth.rs,routes/onboarding.rs,routes/invoice_email.rs,routes/email_test.rs,routes/email_templates.rs,routes/dunning_levels.rs,routes/company_dunning_settings.rs,routes/fiscal_years.rs,lib.rs}`,
`crates/kesh-db/src/repositories/{company_dunning_settings.rs,dunning_eligibility.rs,email_templates.rs}`, `crates/kesh-db/src/entities/email_template.rs`, `crates/kesh-i18n/locales/*/messages.ftl`, `docker-compose.yml`.

## Dev Agent Record

À remplir au développement (mesures après, relevé de l'étape 0, sonde positive de l'AC1, garde de texte).

## Change Log

- 2026-12-11 : fiche rédigée (Opus 5.5) ; inventaire de 140 lignes (126 `D`, 14 `O`), dont 20 règles omises ; dix faussetés ou promesses retirées, les plus parlantes `localhost:8080` par défaut, le texte du journal du break-glass,
  « l'administrateur correspondant au username » ; bloc de marqueurs `R1300`-`R1549` ; questions Q1 à Q5 (aucune ne bloque ; Q1 propose la scission). Validation non commencée.
