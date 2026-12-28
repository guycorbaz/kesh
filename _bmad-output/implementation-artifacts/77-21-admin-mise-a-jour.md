# Story 77-21 : chapitre « Mise à jour de Kesh » en langage clair (#1507)

Status: done

*Fiche courte, branche `docs/77-21-mise-a-jour`, partie de `007283108`, `origin/main` (v0.31.0) fusionnée le 2026-12-28. Aucun code de
production, aucune migration, aucune clé i18n, aucun E2E. Un fichier de test change (garde G18). Marqueurs : R2550 à R2699.*

## Motif

L'ancien chapitre (992 lignes) mêlait la procédure, trente-sept sections « Passer à la… » et des comptes rendus de migration. Il commençait à la
0.13.0 : rien n'y disait ce que demande une montée depuis la 0.4.0 à la 0.12.1, pourtant garantie. « Appliquez d'abord les sections
suivantes » se lisait comme une suite d'installations.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` | réécrit : douze sous-sections en trois parties |
| `docs/manual/fr/chapitres/administration/a-propos-de-ce-manuel.tex` | une ligne de plus à la note des chapitres réécrits |
| `crates/kesh-api/tests/textes_coherents.rs` | garde G18 : l'exemption de la route de l'adresse de la société, que le chapitre ne cite plus, est retirée ; total 17 → 16 (même geste que la 77-7) |

**Étiquettes gardées** : toutes celles que cite un autre chapitre, et celles des quinze sections. `sec:maj-0-17-0`, `0-17-4`, `0-17-5`, `0-17-6`, `0-19-0`
et `0-20-0` mènent désormais à « Depuis une version antérieure à la 0.21.0 ». **Disparues, citées par personne** : `sec:maj-0-13-1` à
`0-13-4`, `0-14-0`, `0-15-0`, `0-16-0`, `0-17-1` à `0-17-3`, `0-17-7`, `0-17-8`, `0-18-0`, `0-19-1`, `0-20-1`, et les étiquettes
`-retour` et `-sans-retour`. Titres cités par le code, gardés : « Passer à la 0.13.0 », « Changer un mot de passe MariaDB ».

**Écarts de structure déclarés** : le contrôle `structure` compte 18 écarts, soit les quinze `\subsubsection` « Passer à la… » et les trois
`\paragraph` des sections 0.31.0 et 0.30.0. Ces deux sections sont recopiées telles quelles, comme demandé ; elles portent aussi les huit
phrases au-dessus du seuil et les deux paragraphes trop longs qui restent.

## Recoupements

- **Branches qui ajoutent une section « Passer à la… »** (TVA, loyers) : le conflit tombera **juste avant `\subsubsection{Passer à la 0.31.0}`**.
  Garder les deux côtés, la plus récente en tête.
- **À chaque release** : la règle des quinze versions fait sortir la section la plus ancienne. Ses gestes encore utiles passent alors dans les deux
  tableaux de `sec:versions-anciennes`, dont le titre change de numéro. Relire aussi R2620 (« aucune version ci-dessous ne modifie une facture
  validée ») et R2619.
- `MULTI_SOCIETE_TOTAL` (`textes_coherents.rs`) : à recompter après la fusion si une autre branche le change aussi.
- La note d'`a-propos-de-ce-manuel.tex` : garder les lignes des deux côtés.

## Montée directe : preuve, version par version

Fenêtre de six mois au 2026-12-28 : depuis la v0.4.0 (2026-07-05). La v0.3.1 et la v0.3.2 (2026-06-27) sont à la borne.

Ce qui vaut pour toutes : les migrations de tous les tags, de v0.1.0 à v0.31.0, sont identiques dans `main` (comparaison des fichiers, aucune
différence, aucune disparue), donc sqlx applique seulement celles qui manquent. `check_downgrade_protection` ne refuse qu'un binaire **plus
ancien** que la base (`main.rs:158-183`) : elle n'empêche aucune montée. Les compose fournis sont identiques de la 0.23.0 à la 0.31.0.
C'est une preuve par lecture : aucune montée réelle n'a été jouée pour cette fiche.

| Départ | Migrations au départ (112 à l'arrivée) | Gestes, tous dans le chapitre |
|---|---|---|
| 0.4.0 | 43 | tableaux « avant » et « après » entiers, `sec:maj-0-13`, quinze sections |
| 0.5.x, 0.6.0, 0.7.0 | 46, 50, 54 | les mêmes, sans l'adresse détaillée (0.5.0) |
| 0.8.0 | 55 | les mêmes, sans les rôles des comptes (0.8.0) |
| 0.9.0 | 60 | les mêmes, sans l'avoir sur une ancienne écriture (0.9.0) |
| 0.10.0 à 0.12.1 | 61, 69, 75 | les mêmes, sans les numéros de client (0.10.0) |
| 0.13.0 | 78 | sans `sec:maj-0-13` ; profils CSV, `kesh-restore.sh` |
| 0.13.1 à 0.14.0 | 80, 81, 82 | colonne Devise (avant 0.13.2), place du disque, proxy |
| 0.15.0 à 0.17.0 | 83, 86, 88 | QR à relire (avant 0.17.1), variables de session |
| 0.17.1 à 0.17.4 | 88, 89 | session, reconnexion, pays, règles d'affectation, MariaDB 10.7 |
| 0.17.5 à 0.19.0 | 90, 91, 95 | comptes désignés (avant 0.17.7), montants ambigus (avant 0.19.1) |
| 0.19.1 à 0.20.1 | 95, 98 | compose PayPal et Stripe (avant 0.20.0), intégrations |
| 0.21.0 à 0.30.0 | 98 à 112 | les sections « Passer à la… » qui suivent la version de départ |

## Relevé des règles

« main » : `crates/kesh-api/src/main.rs`. « ancien » : le chapitre avant réécriture (`git show cb65f13bd:…`), dont la règle a été reprise.

| Règle | Contenu | Preuve |
|---|---|---|
| R1216, R1217 | Lire l'avis avant un retour ou une restauration | gardées |
| R2550, R2551 | Lire les notes, relever les gestes ; une seule installation | migrations identiques (ci-dessus) |
| R2552, R2553, R2557, R2558 | Sauvegarde complète, obligatoire avant une migration | CLAUDE.md § *Ce qu'impose la production* ; `docker-compose.yml` (volume) |
| R2554 | « Kesh démarré sur » | main:575 |
| R2555, R2556 | Onglets à recharger, nouvelle sauvegarde, anciens fichiers | ancien ; `sauvegarde-et-restauration.tex:811` |
| R2559, R2560 | Migrations en un démarrage, serveur muet pendant ce temps | main:205-249 |
| R2561 à R2563 | Image `latest`, report des adaptations, montage oublié | ancien |
| R2564 | « FATAL : mise à jour refusée » | `pre_upgrade_backup.rs:392` |
| R2565, R2566 | Migration interrompue, autre refus | main:250 ; ancien |
| R2567 à R2570 | Base changée ou non, retour, `up -d` et non `start` | main:158-183, 205-246 ; comportement de Compose |
| R2569 | Synology : copie `dump-avant-X.Y.Z-AAAAMMJJ/` ; pas de vidage de plus au retour | `kesh-dump.sh`, deux derniers `mv` (nom fixe) ; `kesh-restore.sh:124` (exige l'empreinte), `:138-143` (prend le dump de sécurité) |
| R2683 | Relevé en devise refusé | `crates/kesh-core/src/bank_imports.rs:691-693` |
| R2571, R2574 à R2578 | Fichier de `pre-upgrade/` | `pre_upgrade_backup.rs:69` (nom) ; v0.15.0 : lien *Restaurer une sauvegarde* présent |
| R2572, R2573 | Saisies perdues, e-banking | ancien ; avis de `sauvegarde-et-restauration.tex` |
| R2579, R2602 à R2609 | Réparation de l'installation | `companies.rs:645-697` (doc de la fonction) ; ftl:4387 |
| R2580 à R2584 | Numéro de version | CLAUDE.md § *Numérotation* ; migrations des 0.13.1, 0.13.3, 0.17.3, 0.17.5, 0.17.6 |
| R2585 à R2588 | Versions prises en charge | CLAUDE.md, décision du 2026-12-03 |
| R2589 à R2592 | Images, avis, PDF, candidates | ancien |
| R2593, R2594 | Copie d'essai à part, sans e-mail | `docker-compose.yml:5, 50, 163` (noms, port) |
| R2595 à R2601 | Arrêt | `arret.rs:23` ; main:78-107, 532-556, 590-643 |
| R2610 à R2618 | Mots de passe MariaDB | ancien, commandes recopiées mot pour mot |
| R2619 à R2621 | Règles communes aux quinze versions | ancien ; compose comparés |
| R2622 à R2666 | Quinze versions | ancien, `CHANGELOG.md`, migrations des tags |
| R2667 à R2695 | Versions d'avant la 0.21.0 | ancien ; `CHANGELOG.md` pour les versions d'avant la 0.13.0 ; main:255-282 (numéros de client : bandeau, non refus) |
| R2696 à R2699 | Compose et `.env` de la 0.13.0 | ancien ; `docker-compose.yml:12-66` ; `config.rs:1490-1551` |

## Retiré ou corrigé

| Ancien | Sort |
|---|---|
| Sections de la 0.13.1 à la 0.20.1 | retirées : leurs gestes encore utiles vont aux deux tableaux |
| Retours d'une ancienne version à la précédente (0.13.1 à 0.20.0) | retirés : une montée directe ne passe pas par elles, le retour se fait par la sauvegarde. Gardé : 0.17.4 vers 0.17.3 (R2695), que cite `securite.tex` |
| Noms, nombres de colonnes et tables des migrations | retirés : sans geste pour l'administrateur ; `docs/migrations-idempotence-audit.md` les porte |
| Détail des appels d'API par version | retiré : `docs/api-external.md` et `CHANGELOG.md` ; chaque section garde une ou deux phrases |
| Voie « garder son compose » et ses listes de lignes à ajouter | retirée : liste devenue incomplète ; remplacée par `diff` avec le compose fourni |
| Contrôle de fin de mise à jour | fondu dans « Changer un mot de passe MariaDB » |
| Cinq refus de démarrage liés à `.env` (0.13.0) | renvoyés à `sec:refus-demarrage`, qui les donne |
| Limites de l'import CAMT.053 de la 0.17.4 | retirées : levées ou réduites en 0.17.5 |
| Date du jour de Zurich, PDF sur plusieurs lignes, libellés, écrans nouveaux | retirés : sans geste, décrits au manuel utilisateur |
| Réglages facultatifs de la 0.19.0 | retirés : décrits aux chapitres des réglages |
| Départ des candidates 0.16.1-rc1 et 0.17.0-rc1 | retiré : les candidates ne servent pas aux livres ; sqlx applique les migrations qui manquent |
| Doublons d'un CAMT.053 réimporté après un retour à la 0.17.3 | retiré : retour vers une version qui n'est plus prise en charge |
| « paraît de préférence un vendredi » | retiré : les releases ne suivent plus de jour fixe |
| Comptes rendus de mesures et numéros d'issue | retirés, sauf dans les sections 0.31.0 et 0.30.0 |
| « Le manuel nomme la version intermédiaire » | le texte garde « que nomment les notes » : aucune n'est désignée (question ci-dessous) |

## Ajouté

- Le piège de `docker compose start` après un rechargement (R2570).
- Les gestes des versions 0.4.0 à 0.12.1.
- Le choix du bon fichier de `pre-upgrade/` et sa limite aux versions 0.15.0 et suivantes (R2571, R2575).
- La copie d'essai ne se monte pas sur la machine de production et n'envoie pas d'e-mail (R2593, R2594).

## Constats hors périmètre

- `sauvegarde-et-restauration.tex:124` et `:673` redémarrent par `docker compose start` ; « (v0.15.0 ici) » contredit l'adresse. Pour la 77-20.
- `docker-compose.yml` et `config.rs` renvoient à « Passer à la 0.13.0 », section qui sortira après le 2027-04-07.

Textes d'issue prêts dans le dossier des journaux de l'epic (`e77/77-21-admin-mise-a-jour/`).

## Question pour le Project Lead

CLAUDE.md dit que le manuel d'administration nomme la version intermédiaire d'une montée en deux temps. Aucune n'est désignée, et l'identité des
migrations laisse penser qu'une montée directe marcherait aussi plus loin. Faut-il en nommer une (la 0.12.1, par exemple) ?

## Notes de version

Manuel d'administration : le chapitre « Mise à jour de Kesh » est réécrit en langage clair. Une seule procédure vaut pour toutes les versions, et les
gestes demandés par une montée depuis une version ancienne tiennent en deux tableaux.

## Dev Agent Record

| Mesure (`langage-clair.py`) | Avant (après fusion de la 0.31.0) | Après |
|---|---|---|
| Phrases | 891 | 582 |
| Mots par phrase, moyenne | 26,5 | 9,8 |
| Plus longue | 160 | 57 (section 0.31.0) |
| Au-dessus du seuil | 372 | 8 (sections 0.31.0 et 0.30.0) |
| Paragraphes de plus de 5 phrases | 41 | 2 (les mêmes sections) |

- Composition LaTeX hors du dépôt : aucune référence manquante ni double, aucun débordement dans le chapitre, pages relues à l'image.
- Termes à éviter : 0. Les deux lignes `<projet>` du chapitre sont gardées (garde G25).
- Tests : passage groupé (`textes_coherents`, `le_manuel`, `lexique_sondes`, `configuration_transmise`, `mcp_matrice_manuel`) : 130 joués,
  129 verts, un rouge (`une_installation_une_societe`, garde G18, exemption devenue morte). Garde corrigée, puis `textes_coherents` seul
  rejoué : 82 sur 82. Clippy non lancé sur ce fichier de test ; `rustfmt --check` vert.
- Après la remédiation P1 : composition et mesures refaites ; tests de texte confiés au serveur (`poste-77-21-a`), résultat non relevé dans ce
  commit.
- Non joués : gate complet et E2E (aucun code) ; aucune montée réelle ; les procédures n'ont pas été exécutées.

## Change Log

- 2026-12-27 : fiche ouverte, lecture faite.
- 2026-12-28 : `origin/main` (v0.31.0) fusionnée ; chapitre réécrit ; fiche complétée.
- 2026-12-28 : **revue P1 (Opus) : 0/1/4/8**, tout remédié en texte. H1 : sur Synology, copie `dump-avant-X.Y.Z/` dès la sauvegarde, retour depuis
  elle, sans vidage de plus. M1 : relevé en devise séparé du paiement en monnaie étrangère. M2 : la section de la 0.13.0 sort du tableau « avant »
  et remplace la partie *Mettre à jour*. M3 : commande de téléchargement du seul compose, copie de `.env`. M4 : retour par `pre-upgrade/` sur une
  autre machine, dit en tête. L1 à L8 traités ; deux pertes du L4 déclarées à l'inventaire, les deux autres reprises. Passe suivante attendue.
- 2026-12-28 : **revue P2 ciblée (Sonnet) : 0/1/0/5**, tout remédié en texte. H1 : `cp -a` rangeait la copie dans un dossier déjà présent ;
  remplacé par `mkdir … && cp -a dump/. …`, qui refuse. Commandes jouées dans un dossier temporaire (dossier absent, puis présent ; empreinte
  contrôlée après copie), sans `sudo` ni DSM. L2 : `cp -n` pour `docker-compose.ancien.yml` et `.env.ancien`. L1, L3, L4, L5 traités.
- 2026-12-28 : **revue P3 ciblée (Opus) : 0/0/1/4**, tout remédié en texte. M1 : copie datée ; au retour, `ls -d` et la règle « dernière copie prise
  pendant que l'ancienne version était en service ». L1, L2, L4 : `cp -n` remplacé par un dossier daté unique pour le compose et `.env`, créé par
  `mkdir … &&` (ni avertissement, ni copie périmée, ni original écrasé si l'étape est rejouée), à supprimer après les contrôles. L3 couvert par M1.
  Commandes jouées dans un dossier temporaire, sans `sudo` ni DSM.
- 2026-12-28 : **revue P4 ciblée (Sonnet) : 0/0/1/2**. Troisième recyclage de la copie locale du passage à la 0.13.0 : **copie retirée**. La section
  renvoie à celle de *Sauvegarder*, et le `diff` porte sur elle. M1 et L1 tombent ; L2 : rien à faire.
- 2026-12-28 : **revue P5 ciblée (Opus) : 0/0/0/2, revue close**. L1 : la phrase du `diff` dit où rapporter l'ancien compose. L2, angle mort assumé : refaire *Sauvegarder* après l'étape 2 vers le même emplacement remplace l'ancien compose par le nouveau ; aucune donnée perdue. Tendance des passes 1 à 5 : 0/1/4/8, 0/1/0/5, 0/0/1/4, 0/0/1/2, 0/0/0/2 ; modèles : Opus, Sonnet, Opus, Sonnet, Opus.
