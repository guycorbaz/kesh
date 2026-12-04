# Rétrospective de la release v0.24.0

**Date : 2026-12-04, le soir du tag.** Rétrospective tenue en autonomie, selon le workflow `bmad-retrospective`. Rien n'y est
décidé à la place de Guy : ce qui lui revient est au § 8, avec une recommandation pour chaque point. Les actions A1 à A12 de la
rétrospective de la 0.23.1 (`release-0.23.1-retro-2026-12-04.md`, § 7) ne sont pas répétées ; celles de ce document se numérotent B1 à B9.

**Périmètre.** De `v0.23.1` (tag annoté du 2026-12-04 à 14:22:09 +01:00, squash `35f683ce2`) à `v0.24.0` (tag annoté du 2026-12-04
à 18:57:01 +01:00, squash `0f2eb04b5` de la PR #1870). Il couvre :

- l'Epic 67, réduit : les frais de rappel 67-1a et 67-1b (#401, P1) et le taux de TVA fournisseur 76-5 (#826), venue de l'Epic 76 ;
- l'Epic 74 du contributeur Beat, PR #1861 (comptes de prestataire sous garde, versements écrits une fois, rapports justes, bulle
  d'information des comptes) ;
- la 53-2 (TVA de l'avoir) sortie vers les epics TVA du contributeur, la 53-6b sortie vers un epic ultérieur.

Release `b` : **une migration** (`20261130000001_dunning_fee_collection`, 99 → 100), non breaking, `kesh_version_min_required` inchangé à
0.17.6. Image publiée à 19:10 ; les deux installations de production mises à jour par Guy à 19:37, après sauvegarde. 113 commits
entre `main` et la tête de `release/2026-12-05`, un seul sur `main` après le squash.

**Sources.** Fiches et Change Logs des 67-1a, 67-1b et 76-5 ; `planning-artifacts/epic-67-ecritures-justes-suite.md` ;
`sprint-status.yaml` (lignes de l'Epic 74, dont les chiffres de revue) ; PR #1870 et PR #1861 (`gh pr view`, lecture seule) ;
messages des commits de fusion `e79340523`, `43775e3db` et `5bca0f251` ; journal `kesh-gate-logs/nuit-2026-12-03/journal.md`
(entrées du 2026-12-04, 14:59 à 19:37) ; `kesh-gate-logs/rel1205/` (recette, crochet `verifs-0240`) ; journaux du gate
`kesh-gate-logs/idefix/20261204-151719-release_2026-12-05-tout/` et, pour la file, `…142918-story_70-1c-droits-prix-serveur-tout/` ;
extraction des issues `kesh-gate-logs/retro-0240/issues.json` (`gh issue list --state all`, lecture seule).

**Limites de cette rétrospective.** Le rapport de l'agent d'intégration cité par la PR n'est pas dans `kesh-gate-logs/` : les conflits
du § 3 sont reconstitués **depuis les messages de commit de fusion**, qui les listent. Le journal ne dit rien des cinq rattrapages
du § 4 : ils sont rapportés tels que l'orchestrateur les a transmis, et chaque fois qu'une trace existe dans les journaux elle est citée.

⛔ Aucune donnée des livres de Guy ni adresse d'installation n'est écrite ici : le dépôt est public.

---

## 1. Ce qui a été livré

**Onze stories `done` de plus qu'à la 0.23.1** (531 → 542, parseur YAML sur `sprint-status.yaml`) : 67-1a, 67-1b, 76-5, et les huit de l'Epic 74
(74-0 à 74-3, 74-4a, 74-4b, 74-5, 74-6).

| Bloc | Stories | Issues fermées par la PR #1870 | Remarque |
|---|---|---|---|
| Epic 67 réduit | 67-1a, 67-1b | #401 (P1) | une migration ; frais de rappel comptabilisés à l'encaissement (décision D27 de Guy du 2026-12-01) ; 67-1c retirée |
| 76-5 | 76-5 | #826 | refuse ce qui était accepté (taux à plus de deux décimales) : c'est elle qui rend la release `b` côté contrat |
| Epic 74 (Beat) | 74-1 à 74-6 | #1468, #1596, #1718, #1724, #1725, #1733, #1735, #1736, #1739, #1740, #1745, #1852, #1645 | #1827 et #1804 en `refs`, restent ouvertes |

**La PR #1870 ferme 15 issues** : #401, #826, #1468, #1596, #1645, #1718, #1724, #1725, #1733, #1735, #1736, #1739, #1740, #1745, #1852.
Le milestone v0.24.0 s'est clos avec ces 15 fermées. **Le P1 #401 est fermé à 17:56:54 UTC**, soit une release après avoir été nommé
« reste ouvert » dans la rétrospective de la 0.23.1 (action A11 tenue). Tout P1 ouvert du dépôt est maintenant traité : il n'y en a plus.

**Deux changements de contrat de l'API, annoncés ⚠️ en tête des notes** (corrections d'un comportement contraire au contrat documenté,
sans nouvelle version d'API : `409 BANK_ACCOUNT_IS_PROVIDER`, `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`, taux de TVA fournisseur
refusé en `400`, `422 REMINDER_SENT_BEFORE_LAST`, QR du rappel à reste dû plus frais non encaissés).

---

## 2. Le chiffre de chaque boucle de revue

Notation C/H/M/L ; « ciblée » = passe ciblée. Tendances lues aux fiches et à `sprint-status.yaml`.

| Story | Validation de la fiche | Revue de code |
|---|---|---|
| 67-1a | refonte D27 du 2026-12-01 : P1 0/1/4/6 (Sonnet) → P2 0/0/5/8 (Opus) → P3 0/0/1/5 (Sonnet) → P4 0/0/1/4 (Opus) → P5 0/0/1/4 (Sonnet) → P6 0/0/1/3 (Opus) → P7 0/0/0/3 (Sonnet) ; **trois MEDIUM de suite nés du correctif précédent** (M-P4-1, M-P5-1, M-P6-1), déclarés ; avant elle, sept passes sur la conception D24, retirée par la décision D27 | P1 Opus 0/0/2/9 → P2 Sonnet 0/0/1/8 → P3 ciblée Haiku 0/0/0/1 |
| 67-1b | P1 0/1/8/6 → P2 0/0/5/3 → P3 0/0/3/3 → P4 0/0/3/6 → P5 0/0/1/3 → P6 0/0/0/3 → P7 ciblée 0/0/1/3 → P8 ciblée 0/0/1/3 ; **close au plafond de huit passes** sur deux MEDIUM recontrôlés à l'étape 0, déclarés ; la classe recyclée (rafraîchissement de la facture après un geste) a été réglée par la D33 puis la D35 | P1 Opus 0/0/2/6 → P2 Sonnet 0/0/0/4 → P3 ciblée Haiku 0/0/0/2 ; puis la D36 de Guy (2026-12-02), sans finding au-dessus de LOW |
| 76-5 | P1 Sonnet 0/0/2/4 → P2 Opus 0/0/2/4 → P3 Sonnet 0/0/0/1 | P1 Opus 0/0/2/5 → P2 ciblée Haiku 0/0/0/1 |
| 74-1 à 74-6 (Beat) | tendances écrites à `sprint-status.yaml` : 74-1 revue P1 0/0/4/9 → P2 0/0/1/3 → ciblées 0/0/0/2 et 0/0/0/2 ; 74-4a (la plus lourde) P1 0/0/9/25 → … → P5 ciblée 0/0/0/2 ; 74-5 six passes | boucles closes, détail à ses fiches (non relu ici : l'epic n'est pas le nôtre) |

**Ce que disent ces chiffres.**

- **Aucun CRITICAL, aucun HIGH en revue de code sur les trois stories de l'Epic 67.** Les seuls HIGH sont des validations de fiche (67-1a P1
  et 67-1b P1), c'est-à-dire du papier avant le code. Le P1 de la comptabilité (#401) est sorti sans défaut de fond relevé en revue.
- **Le coût est dans la validation, pas dans le code.** Quinze passes de validation pour deux fiches (7 et 8), contre six passes de revue
  de code pour les deux (3 et 3). La 67-1b ferme à la huitième, au plafond. C'est le « premier recyclage » de la règle des cas rares : Guy a tranché par
  une variante simple chaque fois (D27 : frais à l'encaissement seulement, au lieu de la comptabilisation à l'envoi ; D34 puis D36). **Chaque
  tranchage a fait converger la boucle** ; chaque passe de plus, non.
- **La refonte D24 → D27 a jeté deux jours de travail de fiche** (7 passes de validation, les 30 novembre, d'une conception retirée). Elle est le bon arbitrage :
  la conception retirée portait une concurrence à trois chemins d'envoi que la D27 supprime tout entière.

---

## 3. La voie rapide

### 3.1 Ce qui a été décidé

Le 2026-12-04, Guy a choisi (b) : une release v0.24.0 « voie rapide », réunissant l'Epic 67 (le P1) et la PR #1861 de Beat, **sans gate de
story, sans gate d'epic, avec un seul gate, celui de la release**. Les revues de code des stories sont closes ; seul le gate est reporté.
Entrée du journal, 14:59 : `release/2026-12-05` créée, base de #1861 changée, agent d'intégration Opus lancé.

### 3.2 Chronologie (heure locale, 2026-12-04)

| Heure | Jalon |
|---|---|
| 14:59 | décision de Guy ; branche de release créée |
| 15:01 à 15:02 | 67-1b fusionnée dans l'Epic 67 ; fiches closes ; epic `ready-for-release` |
| 15:06 | Epic 67 fusionné dans la branche de release (`e79340523`) |
| 15:08 | PR #1861 fusionnée dans la branche de release (`43775e3db`), commit de fusion, commits du contributeur gardés |
| 15:14 | versions, documentation, schéma de test, revue d'intégration (`5bca0f251`) ; poussée à 15:18 |
| 15:17 à 18:55 | gate idefix : 51 min d'attente du verrou Rust (derrière la 70-1c) ; `gate-ci` 15:08Z→16:36Z (**7426 passés, 0 échec**) ; front vert ; E2E 16:50Z→17:55Z (**640 passés, 22 ignorés, 7 échecs, exactement les sept de la KF-029**) |
| 17:03 à 17:09 | `prepare-release.sh`, PDF régénérés, recette de montée |
| 17:39 | PR #1870 ouverte ; CI verte à 18:33 (54 min) |
| 18:56 | squash `0f2eb04b5` ; 18:57 tag ; 19:10 image publiée, `/health` 0.24.0, trois PDF joints |
| 19:37 | production mise à jour par Guy |

**De la décision à l'image : environ 4 h 10.** Le même jour que la 0.23.1 (image à 15:15) : deux releases en un jour.

### 3.3 Ce qu'elle a rapporté

- **Un P1 de comptabilité corrigé le jour même de la décision**, au lieu d'attendre le gate d'epic (environ 2 h) puis la release suivante.
- **Des gates évités** par rapport à la voie normale : les gates de story des 67-1a et 67-1b et les gates d'epic des Epics 67 et 74 (celui de
  la 76-5 avait déjà tourné à `d486352eb`), chacun d'au moins un `gate-ci` et, pour les epics, un E2E complet : plusieurs heures de file sur
  idefix, déjà chargée par la 70-1c. Le décompte exact n'est pas consigné (B1 le demande).
- **Un seul E2E complet, un seul gate-ci**, sur la tête réelle de la release : ce qui est testé est ce qui part.
- **Une montée de version éprouvée sur la base réelle de la précédente** (§ 4) avant tout tag.

### 3.4 Ce qu'elle a coûté

1. **Les conflits d'intégration ont été réels** (d'après les messages des commits de fusion ; le rapport de l'agent n'a pas été retrouvé).

   *Fusion de l'Epic 67 (`e79340523`)* : sur la base de `main` à v0.23.1.
   - `sprint-status.yaml` : en-têtes `last_updated` des deux côtés, blocs des Epics 73, 75, 76 de `main`, la clé 76-5 du bloc de l'Epic 76
     devenue un commentaire (sa ligne d'état vit dans l'Epic 67).
   - `epic-76-nettoyage-jeudi.md` : ajout/ajout identique à une ligne près, version de `main` gardée.
   - Catalogues i18n des quatre locales : ajouts des deux côtés (75-2 et 67-1b), 4489 clés par locale, aucun doublon.
   - Gardes chiffrées : `i18n-keys.test.ts` sitesTotal 4159 + 48 = 4207 ; `i18n-libelle-en-dur.test.ts` 182 + 3 = 185.
   - Manuel d'administration : section « Passer à la 0.24.0 » placée avant celle de la 0.23.1.
   - **Manuel utilisateur : le plus lourd.** Le chapitre Facturation avait été réécrit en langage clair par la 0.23.1 (77-1a), alors que la 67-1b
     avait modifié l'ancien texte. Il a fallu **reporter les règles de la 67-1b dans la forme nouvelle** : R250, R251, R270, R352, R353
     modifiées ; R358 et R359 retirées (devenues fausses) ; R423 à R446 ajoutées ; sections `sec:frais-de-rappel` et `sec:historique-rappels` ;
     contrôle par `langage-clair.py` (structure, mesure, glossaire), inventaire 77-1a complété.

   *Fusion de la PR #1861 (`43775e3db`)* : 145 fichiers, +15 055 / −321 ; la PR avait changé de base (§ 4) et était « en conflit ».
   - `sprint-status.yaml` : bloc de l'Epic 74 inséré après les blocs 73, 76, 77, 78, 75.
   - Catalogues i18n : blocs 67-1b/75-2 et 74 gardés, 4513 clés par locale.
   - `InvoiceForm.svelte` : **interaction réelle**, l'enveloppe de la bulle « i » du compte (74-4b) avec le gel du choix de compte sous une
     issue inconnue (75-2, D2), résolue en gardant les deux.
   - `failed-proposal-label.ts` et son test : **52 codes** (39 littéraux de `reconciliation.rs` : 36 à la 0.23.0, + 2 de la 67-1a, + 1 de la 74-2 ; + 3 sans
     littéral, + 2 du groupe, + 8 de `fx_failed_proposal`), tests des deux côtés.
   - Gardes chiffrées : sitesTotal 4207 + 26 = 4233 ; libellés en dur 185 + 1 = 186 (conforme 165, écartée 21) ; **trois gardes confirmées par un
     Vitest ciblé** (3 fichiers, 179 tests verts).

   **Constat** : sur deux fusions, quatre natures de conflit (compteurs d'i18n ; blocs de `sprint-status.yaml` ; manuel ; code). Seul le code
   de `InvoiceForm.svelte` et le manuel appellent du jugement ; le reste est mécanique et se règle en comptant depuis la source, comme le veut
   la règle des compteurs.

2. **L'interaction non textuelle a été trouvée par la revue d'intégration, non par un gate** (`5bca0f251`) : les marques de version de
   l'Epic 67, écrites pour une 0.23.0 partie sans lui, passent à 0.24.0 au guide de l'API (onze lignes) et au commentaire de
   `kesh-qrbill/src/types.rs` ; au manuel, cinq « depuis la version 0.23.0 » sont retirés (le corps décrit la dernière version, règle du
   2026-12-03). Un gate ne voit pas cela.
3. **Un seul gate, donc une seule chance.** Le gate de la release a démarré **derrière la 70-1c**, hors périmètre : 51 minutes d'attente.
   Il était vert du premier coup, mais un rouge aurait coûté un second tour de 3 h 38 (14:17 à 17:55 UTC) sans marge de coupure.
4. **Le gate a été joué sur `5bca0f251`, la tête avant `prepare-release` et les PDF.** Les deux commits suivants (datation du CHANGELOG,
   PDF) ne changent aucun code exécutable ; la PR le dit. Raisonnable, mais c'est un écart assumé à la règle « dernier commit de code ».
5. **Le chiffre qui a manqué : aucun gate de story n'a vu la 67-1b sur l'arbre de la 0.23.1.** Les specs E2E de la 67-1b ont été écrites
   et jouées sur sa branche, partie de `main` avant la 0.23.0 et la 0.23.1. Elles ne se sont jouées sur le chapitre et les écrans de la 0.23.1
   qu'au gate de release : c'est le risque que la rétrospective de la 0.23.1 avait nommé (action A5) ; il ne s'est pas réalisé cette fois.

### 3.5 Ce que retient la rétrospective comme règle

La voie rapide est un bon arbitrage **quand son gain est un P1 corrigé** et que le périmètre est étroit. Les conditions qui l'ont rendue
sûre sont à écrire, parce que sans elles elle devient un raccourci :

1. **Des revues de code closes, jamais reportées** : seul le gate est repoussé, pas la revue. Le comptage de ce qui est sauté se déclare à la PR.
2. **Un seul gate, sur la tête réelle, après toutes les fusions** (jamais sur une tête qui précède une fusion) et **toujours avec** `gate-ci`, front
   et E2E complets.
3. **La recette de montée avec son crochet de version** (`verifs-<version>`) **est obligatoire dès qu'il y a une migration**, et jouée sur la dernière image
   publiée : c'est elle qui remplace le garde-fou des gates de story pour le schéma et les données.
4. **Les specs E2E de chaque epic fusionné se rejouent sur l'arbre fusionné avant le gate complet** (action A5 de la 0.23.1, à tenir : le
   gate complet de 3 h 38 est trop long pour y découvrir un sélecteur).
5. **Au plus deux epics et une migration.** Au-delà, les fusions se multiplient et la revue d'intégration n'y suffit plus.
6. **Annoncée aux contributeurs** et décidée par Guy, avec la liste de ce qui est sauté.

---

## 4. Ce qui a été rattrapé en route

Six constats (les cinq rapportés par l'orchestrateur, plus le premier essai de recette, qu'un journal atteste), tous rattrapés avant le tag ; aucun n'a touché la production. Chacun a une cause évitable par une vérification d'une ligne.

| # | Incident | Détection | Cause | Remède |
|---|---|---|---|---|
| 1 | `gh pr edit --base release/2026-12-05` sur la PR #1861 **a échoué en silence** : la commande a rendu un avertissement GraphQL, non une erreur | la base n'avait pas changé | cause probable : `gh pr edit` passe par GraphQL, qui peut refuser sans code de sortie non nul (la PR était en conflit) ; non vérifiée | changement refait par l'API REST (`gh api -X PATCH repos/<dépôt>/pulls/1861 -f base=…`) ; la PR s'est fusionnée dans la branche de release à 15:16 (`state: MERGED`, base `release/2026-12-05`) |
| 2 | Surveillance de la CI de la PR #1870 écrite **avec une option `gh` inexistante** | rapporté par l'orchestrateur, sans trace au journal (la CI de la PR a été verte à 18:33) | option non éprouvée avant d'être armée | à tester sur une PR existante avant de l'armer ; `gh pr checks --watch` ou `gh run watch` |
| 3 | **Recette de montée jouée d'abord sans crochet** | `recette-montee.log` (17:07) finit sur « crochet : NON JOUÉ » ; `recette-montee-2.log` (17:09) sur « crochet : joué en phases 2 et 5 » | le crochet `verifs-0240.sh` existait ; la première recette ne l'a pas joué ; une recette sans crochet est verte à vide sur ce qui compte (les règlements) | recette rejouée avec le crochet : règlements inchangés à l'octet, `fee_amount` 0.00 ; **le script rend « vert » en disant « crochet : NON JOUÉ »**, ce qui est trop doux |
| 4 | Un **premier essai de la recette** s'arrête en phase 2 sur un écart hors de `--diff-attendu` : « api » (`recette-montee-1-echec-api.log`, code 12) | le script lui-même | `--diff-attendu` ne déclarait pas le changement d'API : c'est l'attendu de cette release (deux codes 409, un 400, un 422), non un défaut | `--diff-attendu migrations,invoice_settlements,api` ; l'écart est bien déclaré : la recette remplit son rôle |
| 5 | **La date du CHANGELOG corrigée à la main après `prepare-release.sh`** | relecture du commit `7ede0b25c` | le message du commit `7ede0b25c` dit « datation du CHANGELOG (2026-12-05) », le nom de la branche, et non le jour du tag (2026-12-04) | voir Q2 : **`main` porte encore « 2026-12-05 »** au CHANGELOG et à `\keshReleaseDate` (relu sur `origin/main`), alors que l'image est du 04 |
| 6 | **Deux E2E en parallèle sur les deux voies d'idefix, pris à tort pour une file** | le journal de run montre l'E2E de la 70-1c (voie 1, 13:29Z→17:22Z) et celui de la release (voie 2, 16:50Z→17:55Z) en même temps | les deux « voies » d'idefix sont indépendantes (deux worktrees, deux cibles, deux ports, deux bases) ; seul le **verrou Rust** est exclusif ; l'orchestrateur a attendu une file qui n'existait pas pour l'E2E | l'attente du gate de la release n'a été longue que par le verrou Rust (51 min), non par l'E2E ; à écrire à `docs/testing.md` |

Le point 5 a été relevé à la source : à `origin/main` (`CHANGELOG.md` ligne 11 : `## [0.24.0] — 2026-12-05` ; `kesh-style.sty` ligne 75 :
`\keshReleaseDate{2026-12-05}`), alors que le tag est du 2026-12-04 à 18:57 et la mise à jour du NAS du même soir. La correction à la main
mentionnée par l'orchestrateur ne se retrouve donc pas dans `main`. Cela se constate, cela ne se tranche pas ici (Q2).

**Ce que révèlent ces constats.** Quatre sur six sont des commandes dont le succès n'a pas été vérifié (1, 2, 3, 5). La règle est celle de la
sonde positive de la mémoire : **une commande qui écrit se contrôle par une lecture** (`gh pr view --json baseRefName`, la ligne
« crochet : joué »), jamais par l'absence d'erreur.

---

## 5. Ce qui a marché

- **Le crochet `verifs-0240`** (modèle `verifs-0200`) : éprouvé par un test (`verifs-0240.test.sh`) et ses mutations (`verifs-0240.mut.sh`),
  douze cas et huit mutations, il lit les règlements d'avant et d'après la migration à l'octet. C'est le bon outil pour une migration qui
  ajoute une colonne à une table de règlements réels.
- **Les décisions de Guy ont fait converger** là où les passes ne convergeaient pas : D27, D34, D36 (§ 2). La règle « proposer la variante
  simple au premier recyclage » (A9 de la 0.23.1) a été appliquée sur la 67-1a et la 67-1b.
- **La rétrospective de la 0.23.1 a servi** : A11 (jouer les gates du P1 dès que possible) est devenue la décision de Guy du jour même.
- **Un seul gate sur la tête réelle** : 7426 tests Rust verts, 640 E2E, exactement les sept échecs attendus de la KF-029 (liste nominative à
  `e2e-echecs.txt` : `mode-expert`, `onboarding-path-b`, `onboarding`).
- **La coupure a tenu sans retard de la file** : la PR a été ouverte à 17:39, mergeable à 18:33, publiée à 19:10.
- **Le contrat de l'API est annoncé** : cinq changements ⚠️ en tête des notes, avec les codes d'erreur et leur ordre.

---

## 6. Décomptes au tag

**Méthode.** Les trois premiers chiffres du tableau sont **relus à l'instant sur GitHub** avec les commandes de `CLAUDE.md` § *Priorités des
défauts* ; les autres sont reconstitués depuis `createdAt` et `closedAt` de toutes les issues (1372 issues, extraction du 2026-12-04 au soir),
avec la réserve habituelle : les étiquettes sont celles d'aujourd'hui.

| | Tag v0.23.1 (13:22Z) | **Juste avant la fusion de la PR #1870 (17:56Z)** | **Tag v0.24.0, fermetures de la PR faites** |
|---|---|---|---|
| Issues ouvertes | 764 | 770 | **755** |
| Bugs (`bug` ou `known-failure`) | 276 | 279 | **272** |
| P1 | 1 (#401) | 1 | **0** |
| P2 | 70 | 70 | **69** |
| P3 | 330 | 332 | **325** |
| P4 | 339 | 343 | **338** |
| Sans priorité | 24 | 24 | **23** (#1852, une enhancement) |

**Bugs par priorité au tag :** P1 0, P2 23, P3 118, P4 131. À la 0.23.1 : 1, 24, 119, 132. Les sommes tiennent : 0 + 69 + 325 + 338 + 23 = 755.

**Écart avec le tag précédent.** La base retenue est la 0.23.1 telle que la rétrospective précédente la compte : 764 issues et 276 bugs.

- **Issues ouvertes : 764 → 755, soit −9.** L'objectif « moins qu'au tag précédent » est atteint. Les flux se recoupent : 764 + 6 − 15 = 755
  (aucune autre fermeture entre les deux tags).
  - **+6 issues ouvertes** entre les deux tags, toutes le 2026-12-04 entre 14:35 et 14:39 heure locale : #1864 (« l'exercice » redoublé, P4,
    bug), #1865 (bulle « i » sur les autres sites, P3, enhancement), #1866 (classes Tailwind sans effet, P4, bug), #1867 (KF-068,
    `reports-balance-groupes.spec.ts:62`, P3, known-failure), #1868 (commentaires « projet analytique », P4, dette), #1869 (refuser le second côté d'un
    virement entre deux comptes de prestataire, P4, enhancement). Elles viennent des revues de l'Epic 74, non d'une régression de la release.
  - **−15 fermetures** de la PR #1870, dont 7 bugs (#401, #826, #1468, #1596, #1718, #1724, #1725), 8 sans étiquette `bug`.
- **Bugs : 276 → 272, soit −4.** Le premier engagement de l'epic est tenu : +3 (#1864, #1866, #1867) puis −7.
- **P1 : 1 → 0.** Le deuxième engagement (« tout P1 ouvert traité en priorité dans la release suivante ») est tenu.
- **Migrations : 99 → 100.**
- Les valeurs relues aujourd'hui sur GitHub (755, 272, 0 P1) sont celles d'après la PR : rien d'autre n'a été ouvert ni fermé depuis.
- **Une précision de méthode.** À l'instant exact du tag (18:57:01 +01:00), les fermetures de la PR étaient en cours (de 17:56:54Z à 17:57:24Z,
  une toutes les 2 s environ). Le tableau compare donc la tête avant et après ces fermetures, comme la rétrospective de la 0.23.1 l'avait fait.

---

## 7. Actions

Les actions A1 à A12 de la 0.23.1 restent valables ; B1 à B9 s'y ajoutent.

| # | Action | Propriétaire | Échéance |
|---|---|---|---|
| B1 | Écrire au `CLAUDE.md` la **voie rapide** et ses six conditions (§ 3.5), après l'accord de Guy (Q1) ; consigner dans la PR de la release suivante ce qui est sauté. | Orchestrateur ; décision : Guy | prochaine release |
| B2 | **Date de la release** : le CHANGELOG et `\keshReleaseDate` portent le jour du tag, jamais celui de la branche ; `prepare-release.sh` lit `date +%F` (ou un argument), et un contrôle au gate de release compare les deux. Corriger `main` (Q2). | Orchestrateur ; décision : Guy | prochaine release |
| B3 | Changer la base d'une PR **par l'API REST** et **relire** `baseRefName` ; jamais de confiance au code de sortie de `gh pr edit`. À écrire dans `docs/guide-developpeur.md` ou `docs/agents-orchestration.md`. | Orchestrateur | immédiat |
| B4 | Toute surveillance de CI (`gh`) se **teste à blanc** sur une exécution existante avant d'être armée ; modèle : `gh run watch <id> --exit-status`. | Orchestrateur | immédiat |
| B5 | Le crochet de version (`verifs-<version>.sh`) s'écrit **avant** la recette, et la **recette « crochet : NON JOUÉ » n'est pas un vert** : `scripts/recette-montee.sh` rend un code non nul si une release porte une migration et que le crochet manque (`--sans-crochet` explicite pour passer). | Orchestrateur | release suivante qui porte une migration |
| B6 | `docs/testing.md` dit que les deux **voies d'idefix** se jouent en parallèle (deux E2E à la fois) et que seul le **verrou Rust** fait la file. | Orchestrateur | prochaine session |
| B7 | **Reconstituer le rapport de l'agent d'intégration** de la fusion de #1861 sous `kesh-gate-logs/integration/` : la PR le cite, le dossier ne le porte pas. Chaque revue de fusion (règle « une revue indépendante à chaque fusion ») s'écrit sous un nom daté, avant la fusion. | Orchestrateur | immédiat |
| B8 | Après la release : **rejouer les specs E2E de la 67-1b contre l'image 0.24.0** sur une installation jetable (écrans des frais de rappel, règlement groupé, dialogue d'annulation d'un rappel), puisque la 67-1b n'a eu aucun gate de story. Le gate de release l'a couverte en E2E complet ; ce contrôle vise la **recette visuelle** (captures de chaque état, `kesh-gate-logs/`). | Orchestrateur | cette semaine |
| B9 | Dire à l'administrateur, au manuel d'administration, que **le compte de produit des frais de rappel doit être désigné** après la mise à jour (sinon un paiement qui porte des frais est refusé) : le texte existe (notes de version) ; vérifier qu'il figure aussi au § « Passer à la 0.24.0 » et au manuel utilisateur. | Orchestrateur | immédiat |

---

## 8. Questions au Project Lead

**Q1. Faut-il faire de la voie rapide une règle du `CLAUDE.md` ?**
*Recommandation : oui, avec les six conditions du § 3.5, comme voie facultative que vous déclenchez à chaque fois.* Elle a livré un P1 en
4 h 10 sans défaut relevé, mais elle repose sur la recette de montée et la revue d'intégration, qui sont des garde-fous manuels. La
laisser sans règle écrite, c'est la rejouer de mémoire. Elle ne vaut ni pour une release de plus de deux epics ni pour plus d'une migration.

**Q2. La date de la release : `main` dit 2026-12-05 (CHANGELOG, macro `\keshReleaseDate`, PDF joints à la release), la publication est du 2026-12-04. Que faire ?**
*Recommandation : corriger au 2026-12-04 dans la PR de la 0.24.1 ou de la release suivante, sans retirer le tag ni régénérer les PDF de la 0.24.0 ; et rendre B2 effective.* Le défaut ne fausse
ni les comptes ni les données : c'est un cas de P3 (manuel qui décrit autre chose). Les PDF joints à la release GitHub continueront à dire le 05 ;
une phrase d'errata aux notes de la release suffit. Si vous préférez la propreté absolue, c'est une release `c` de plus, ce qui coûte une
demi-journée pour une date.

**Q3. La PR #1861 de Beat est fusionnée dans la branche de release, mais le squash de la #1870 aplatit son commit `b54dc7725` dans `main`. Faut-il faire autre chose pour le créditer ?**
*Recommandation : non.* La PR est marquée `MERGED` sur GitHub, ce que la règle du `CLAUDE.md` demande (« elle se fusionne, elle ne se ferme pas »), et le corps de
la #1870 cite l'Epic 74. Le squash est la règle du dépôt ; le commit de Beat reste lisible sur la branche de release tant qu'elle n'est pas supprimée (elle se supprime après la release : à garder en tête si le crédit compte).

**Q4. La clôture de la 67-1b au plafond de huit passes appelle-t-elle une règle ?**
*Recommandation : pas de nouvelle règle.* La 67-1b est close au plafond de huit passes de validation, sur deux MEDIUM recontrôlés à l'étape 0 : c'est la dérogation de la décision du 2026-10-24. Le plafond a servi
exactement pour cela. À noter pour la prochaine rétrospective : la 67-1a (7 passes) et la 67-1b (8 passes) sont les deux fiches les plus longues de la période ; la règle de splitting
préventif (découper avant `bmad-create-story`) aurait dû les voir, mais le découpage D8/D15 a eu lieu à la P1, ce qui est la bonne place.

---

## 9. Ce qui suit

- **v0.25.0** (échéance 2026-12-11) : #1857, #1847, #1843 et #1832 sont rangées au milestone ; la 70-1c, la 77-0 (dans `main` juste après la v0.24.0, décision de
  Guy du 2026-12-04) et les epics TVA du contributeur (53-2 emportée avec sa migration probable) s'y ajoutent.
- **53-6b** (contre-passations d'un autre exercice) : à loger dans un epic ultérieur ; **#1580, #1590, #1591** (dette P3 de l'Epic 53) restent ouvertes.
- **67-1c retirée** : le paiement des seuls frais après le solde passe à l'Epic 72 (#1817).
- **Clôture** : `epic-67`, `epic-67-retrospective` et `epic-74` (rétrospective faite ici, avec la release) passent à `done` à `sprint-status.yaml`.
  L'Epic 74 est celui de Beat : il passe à `done` parce que sa release est publiée, sans que l'orchestrateur touche à son contenu.
- **Mise à jour du `CLAUDE.md`** (paragraphe « Dernière release », version en fonction) : dans la PR `chore/…` de l'après-release, selon la compétence.
