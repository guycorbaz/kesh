# Story 94-7 : outillage, CI, scripts

Status: drafted

*Fiche rédigée le 2026-12-08 (Sonnet 5.5), workflow `bmad-create-story`, sur `epic/94-nettoyage-issues-simples` à `cb1fed9eb` (`origin/main` à `94e3c5b51`, v0.25.1 : aucun écart sur `scripts/`, `.github/`, `docs/ci.md`, `docs/testing.md`, `docker-compose.dev.yml`, `crates/kesh-db/test-schema/`). Étape 0 faite : les quinze issues du fichier d'epic relues (`gh issue view`, lecture seule, trois secondes entre deux), leur symptôme cherché au code de la branche et de `origin/main`. Rien n'a été compilé ni exécuté pour cette fiche, `shellcheck` n'étant pas installé à la station : aucun test ci-dessous n'a encore été vu rouge. Story d'un **epic de nettoyage** (§ *Cadence*) : outillage seulement, **aucun code de l'application, aucune migration, aucun changement de contrat de l'API, aucune règle métier changée**.*

## Story

En tant que mainteneur de Kesh,
je veux que les scripts de recette et de CI, leurs tests et leurs gardes disent vrai — Node épinglé, runners à jour, filtre de CI gardé pour chaque job, script de tirage borné dans le temps, tests qui rougissent quand ils doivent —,
afin que la CI et les gates ne changent plus de résultat sans qu'une PR le dise, et que la base de dev ne se sature plus d'un gate à l'autre.

## Ce qui se lit au code (`cb1fed9eb`)

Quinze issues au fichier d'epic. **Treize sont retenues**, **deux sortent du lot** (#1112, #1506), **une est corrigée pour un quart** (#960, point 1). Aucune ne révèle un défaut de comportement de l'application, une règle métier, une migration ou un changement d'API ; #1602 est un défaut de comportement **d'un script de CI** (voir D6).

| Issue | Prio | Site au code | État | Décision |
|---|---|---|---|---|
| #960 | P4 | quatre limites de la 33-10 : (1) documents, (2) `image-avant.log` jamais relu, (3) `tee` écrase le journal, (4) test d'`EnvGuard` | **(1) déjà corrigé**, preuve : `scripts/recette-montee.sh:13` et `:25` (dossier des documents de l'image copié par `docker cp`, `:796-:806`), `:49` (PDF archivés comparés à l'octet), `:921-:922` (dossier des documents neuf à l'import). (2) vrai : `recette-montee.sh:600` nomme le journal sans le lire. (3) vrai : `gate-ci.sh:118`, `tee "$JOURNAL"` tronque un fichier ordinaire existant (`:66-:72` refuse seulement un non-ordinaire). (4) vrai : `crates/kesh-api/src/config.rs:1786-1810` retire `PATH` et **pose** une `KESH_*` sans jamais en **effacer** une ; M7 de la 33-10 n'est jouée que par `realpath -s` | **retenue** : D1 |
| #961 | P4 | `scripts/tests/ci-seuls-artefacts.test.sh:224-:234` exige les conditions de `backend`, `frontend`, `docker-build`, `e2e-smoke` par leur **nom** ; `ci.yml` porte six jobs (`changes`, `audit`, `backend`, `frontend`, `docker-build`, `e2e-smoke`) : un septième, sans condition, passerait la garde | vrai (`audit`, ajouté depuis, est le premier job hors de la liste, sans `needs:` **par décision** : `ci.yml:48-55`) | **retenue** : D2 |
| #1055 | P3 | `ubuntu-24.04` épinglé : `ci.yml:31, :57, :94, :310, :356, :454` et `release.yml:18` ; le client `mariadb` de `ci.yml:274, :280, :291` (et `mysqladmin ping`, `release.yml:85-87`) et `npx playwright install --with-deps chromium` (`ci.yml:562`) | vrai | **retenue pour `ci.yml`** ; `release.yml` : question Q1 ; D3 |
| #1112 | P3 | `recette-montee.test.sh:388-395` (`port_libre 23310`, `23410`), crochet sur `PB + 1` | vrai, **même défaut que #1499** (« deux exécutions simultanées prennent les mêmes ports ») : la conception du remède (verrou `flock`) est dans `49-5-lot-c-reporte-1499.md`, **retirée de la 49-5 le 2026-11-24 par le signal de recyclage** | **sort du lot** (D7) |
| #1146 | P3 | `ci.yml:320` et `:552` : `node-version: 22` (poste : v22.22.1) ; `release.yml` n'installe pas Node | vrai | **retenue** : D4 |
| #1471 | P4 | `scripts/regen-test-schema.sh:259-:261` (normalisation `sed … \| grep -vE '^--' \| cat -s`) ne retire ni `/*M!999999\- enable the sandbox mode */` ni `NOTE_VERBOSITY` ; `test_schema_guard.rs` compare le **schéma**, non l'en-tête | vrai (non reproductible à la station standard) | **retenue** : D5 |
| #1500 | P4 | `which shellcheck` ne rend rien ; `grep -rn shellcheck .github scripts docs` ne rend que quatre `# shellcheck disable=` ; 5 500 lignes de shell non analysées | vrai | **retenue, bornée** : D8 |
| #1547 | P3 | `scripts/tests/recette-montee.test.sh:589, :755, :858, :875` : `D=$(… grep -oE 'dossier .*$' … \| tail -1 \| sed …)` sous `set -euo pipefail` (`:11`) | vrai | **retenue** : D9 |
| #1556 | P3 | (1) `mutations.py` **hors dépôt** (`kesh-gate-logs/`) : la branche `[ "$IMPORT" != 1 ] \|\| CROCHET_DIT="joué en phases 2 et 5"` est à `recette-montee.sh:993`, asserté par S17a (`recette-montee.test.sh:754-757`) ; (2) S18 (`:758-761`) lit le `$D` que S17a a posé (`:755`) | (2) vrai ; (1) **ne se corrige pas au dépôt** | **retenue** pour (2) ; (1) écrit comme angle mort hors dépôt ; Q2 |
| #1599 | P3 | `ci-mariadb-fork.sh:57` (« Tirage refusé : … ») ; `grep -n "Tirage" scripts/tests/ci-mariadb-fork.test.sh` ne rend rien | vrai | **retenue** : D6 |
| #1601 | P3 | `ci-mariadb-fork.test.sh:78-:85` (`case "$run" in *"$attendu"*`) | vrai | **retenue** : D6 |
| #1602 | P3 | `ci-mariadb-fork.sh:47` : `$DOCKER pull --quiet "$miroir"` sans délai maximal | vrai | **retenue** : D6 |
| #1710 | P4 | `sprint-status.yaml:1370` : la ligne `epic-46` finit par « (ancien commentaire : kickoff 2026-11-18 ; … » | vrai (confirmé par le fichier d'epic) | **retenue** : D10 |
| #1457 | P3 | `docker-compose.dev.yml` : `command:` sans option d'annulation ; tmpfs de 8 Go ; `docs/testing.md:18` | vrai | **retenue pour le fichier et les docs**, l'exécution revient à Guy : D11, Q3 |
| #1506 | P3 | `recette-montee.sh:429` (`TABLES`, 17 tables), `:470-:471` (lectures `api`), `:846`, `:924` (PDF figés) | vrai, mais **plus qu'un lot** : une garde « toute table qui porte une donnée de pièce » demande de **définir** cette classe, puis un scénario par table, par lecture et par pièce, et la correspondance site-mutation vit dans un classeur hors dépôt | **sort du lot** (D7) |

## Décisions

- **D1 — #960 : une limite corrigée, deux écrites, une testée.** (1) déjà corrigé : preuve ci-dessus, **aucune tâche** ; le commentaire de l'issue le dit à la fermeture. (2) et (3) sont des **limites**, non des défauts qui touchent des données : `image-avant.log` se garde sous `$L/` (la recette écrit son dossier, le nomme et l'échec le cite) ; le journal donné à `gate-ci.sh` est un fichier que l'appelant a choisi. Elles s'**écrivent** en deux phrases à `docs/ci.md` (§ de la recette de montée et de `gate-ci.sh`) : « le journal donné est tronqué, non ajouté » ; « le journal de l'image avant la montée n'est lu que si l'on ouvre le dossier de la recette » (§ *Les cas rares s'écrivent*). (4) un cas **ajouté** au test d'`EnvGuard` : une `KESH_*` posée **avant** le garde, effacée sous le garde, revient ; mutation : `Drop` qui ne restitue pas les noms en `KESH_` → rouge. **M7** (« lien symbolique admis », jouée par `realpath -s` seulement) : angle mort nommé, la campagne de mutations vit hors dépôt.
- **D2 — #961 : la garde énumère les jobs.** À côté des assertions par nom, une assertion sur **l'ensemble** des clés de job de `ci.yml` (lues par le même `bloc`-lecteur, `ci-seuls-artefacts.test.sh:210`) : chaque job est soit **requis** (`backend`, `frontend`, `docker-build`, `e2e-smoke` : `needs` et condition exigés, comme aujourd'hui), soit **exempté nommément avec sa raison** (`changes` : il porte la décision ; `audit` : sans `needs:` ni condition, décision de Guy du 2026-12-04, `ci.yml:48-55`). Un job hors de ces deux listes fait **rougir** la garde en le nommant. Sonde négative : un `ci.yml` de test (variable `CI_YML_POUR_TEST`, déjà prévue) porte un septième job sans condition → rouge ; un septième job **exempté** par erreur de nom → rouge.
- **D3 — #1055 : `ci.yml` seulement, par une PR dont la CI est la preuve.** Deux causes connues (le client `mariadb` de l'image 26.04 exige TLS, le service `mariadb:10.11` n'en sert pas ; Playwright 1.59 ne prend pas Ubuntu 26.04 en charge) et leurs remèdes : `--skip-ssl` aux trois appels `mariadb` de `ci.yml:274, :280, :291`, et `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64` aux deux étapes Playwright (`:562` et son lancement ; c'est le réglage déjà tenu à la station, `docs/testing.md:222`). Puis les six `runs-on` passent à `ubuntu-26.04`. **Rien de cela ne se vérifie hors de la CI** : la tâche se joue sur la PR de l'epic ; **arrêt** si la CI rougit pour une cause **autre** que ces deux-là : l'épinglage revient, l'issue reste ouverte avec le constat (commentaire par l'orchestrateur), la story ne perd pas ses autres issues. Une garde (D2, même fichier) exige **un seul** `runs-on` dans `ci.yml`, et refuse `ubuntu-latest`. `release.yml` : voir Q1.
- **D4 — #1146 : un Node exact, aligné sur le poste.** `node-version: 22.22.1` aux deux sites de `ci.yml` (`:320`, `:552`), version du poste de développement (`node --version`, relevée à l'étape 0). Garde (D2, même fichier) : chaque `node-version:` de `ci.yml` est de la forme `X.Y.Z` ; sonde : `22` seul → rouge. `docs/ci.md` écrit la règle : **la version de Node ne monte que par une PR dédiée**, avec le poste. **Angle mort** : le `Dockerfile` tire `node:22-bookworm-slim` (il **construit** le frontend, il n'exécute aucun test : l'ICU n'y change aucun résultat de test) ; hors de cette issue.
- **D5 — #1471 : l'en-tête se normalise, dans un filtre testé.** La normalisation (`sed -E 's/ AUTO_INCREMENT=[0-9]+//g' | grep -vE '^--' | cat -s`) sort dans **un petit script** `scripts/normaliser-dump-schema.sh` (entrée standard vers sortie standard), appelé par `regen-test-schema.sh` ; il retire en plus **les lignes d'en-tête propres à un client enveloppé**, **celles que l'étape 0 relève** (la fiche ne les devine pas : le tracé de l'issue nomme `/*M!999999\- enable the sandbox mode */`, une variante de `character_set_client` et `NOTE_VERBOSITY`). Test `scripts/tests/normaliser-dump-schema.test.sh` : deux entrées de dump (en-tête de la station, en-tête d'un client enveloppé) rendent la **même** sortie ; l'en-tête de la station est conservé tel quel (les directives `/*!40101 … */` d'en-tête et de pied sont **voulues** : commentaire de `regen-test-schema.sh`, § 6). Le squash versionné **ne change pas** (`git diff --stat` vide après une régénération à la station : preuve consignée). Le test est lancé par `crates/kesh-db/tests/` comme `recette_montee_script.rs` **ou** par la CI à côté des autres : au choix du développeur, à écrire au Dev Agent Record (D12).
- **D6 — #1599, #1601, #1602 : le script de tirage et son test, ensemble.**
  - **#1599** : au cas « reprise sur le même miroir » (`ci-mariadb-fork.test.sh`, section « reprise sur le même miroir »), affirmer que la sortie contient **exactement** `Tirage refusé : public.ecr.aws/docker/library/mariadb:10.11 (essai 1 sur 3)` ; mutation : retirer l'`echo` de `ci-mariadb-fork.sh:57` → rouge.
  - **#1601** : la ligne `docker run` se **découpe en mots** et chaque option attendue se compare **mot à mot** (`-p 3306:3306` est deux mots, `-p` puis `3306:3306`) ; le nombre d'occurrences d'une option est **un** ; l'absence de l'image de Docker Hub se compare au **dernier mot**. Sondes : `-p 13306:3306` seul, `--health-retries=100`, une option dupliquée → chacune rougit.
  - **#1602** : `timeout "$DELAI" $DOCKER pull …` (`DELAI` = `KESH_CI_MARIADB_DELAI_TIRAGE`, 120 s par défaut), un délai dépassé (code 124) comptant comme un **refus** (reprise, puis miroir suivant) ; le faux `docker` de l'essai reste **muet** (`sleep`) sur un miroir et le test lui donne un délai d'une à deux secondes. **Cas rare écrit** : un tirage légitime de plus de 120 s est coupé puis repris, deux fois, avant le miroir suivant : la limite se règle par la variable et se dit à `docs/ci.md`. C'est le seul point de la story qui **change un comportement** (celui d'un script de CI, jamais celui de l'application) ; il tient en une ligne et son test.
- **D7 — deux issues sortent du lot.** **#1112** est le jumeau de **#1499** (même cause, observée une autre fois) : le remède conçu (un verrou `flock` par port pris dans le shell principal) est celui que la 49-5 a retiré pour **recyclage** de sa validation ; il ne se fait pas en passant. Proposition : **une story à elle** pour #1499, #1112 et #1547 (la fragilité voisine, ici traitée à part par D9, qui ne dépend pas de #1499), et la fermeture de #1112 comme doublon de #1499 **si Guy l'accepte** (Q4 ; `CLAUDE.md` : une issue par problème, jamais fermée au jugé). **#1506** n'est pas un nettoyage : elle exige de décider **quelles tables « portent une donnée de pièce »** (une règle), puis un scénario de variation par table (14 sur 17 n'en ont pas), par lecture `api` (`:470`, `:471`) et par pièce figée (F7), et un classeur hors dépôt ; proposition : la même story de la recette de montée, avec #1446 et #1447 (déjà en réserve de l'epic). La story passe à **treize issues**.
- **D8 — #1500 : shellcheck en CI, d'abord à un seuil que le dépôt tient.** Prérequis : `shellcheck` installé à la station (Q5 ; la CI : `apt-get install -y shellcheck` si l'image du runner ne le porte pas, **relevé à l'étape 0**). Étape 0 : lancer `shellcheck` sur `scripts/*.sh`, `scripts/tests/*.sh`, `scripts/hooks/pre-commit`, `scripts/synology/*.sh` et **compter** les constats par sévérité. **Si le dépôt les tient à `--severity=warning`** (ou après un lot de corrections de moins de trente lignes, sans changer le comportement d'un script), le seuil est `warning` ; sinon **`--severity=error`** seulement, et le reste devient **une issue** (pas d'enchaînement sur d'autres passes). Une étape de la CI (job `backend`, à côté des tests de scripts, `ci.yml:~173`) lance `shellcheck` sur les mêmes fichiers ; `docs/testing.md` § prérequis du poste en dit l'installation ; `scripts/test-fast.sh` **ne** l'appelle **pas** (la CI suffit, sans coût de poste). Sonde : un script de test (fichier jetable sous `mktemp`) porte une faute connue (`SC2086`) et la commande le refuse.
- **D9 — #1547 : la lecture du dossier ne tue plus le test.** Une fonction `dossier_de_la_sortie` (`recette-montee.test.sh`) qui lit `$FX/sortie` **sans tube sous `set -e`** (`grep … || true`), rend vide si le script a refusé avant d'écrire « dossier », et **fait échouer l'assertion qui suit** (`fail`), avec la **dernière ligne** de la sortie du script ; les quatre sites (`:589, :755, :858, :875`) l'emploient. Test rouge d'abord : un cas où le script sous test refuse (option inconnue) **atteint le résumé** (« N assertion(s) en échec ») au lieu de s'arrêter sans lui ; mutation : remettre le `D=$(…)` d'origine sur un site → le test s'arrête sans résumé.
- **D10 — #1710 : la parenthèse « ancien commentaire » se retire.** `sprint-status.yaml:1370` : `(ancien commentaire : kickoff 2026-11-18 ; … )` est retiré ; le reste de la ligne (« 2026-11-26 terminé (revue d'intégration de la PR #1600, M-2) : dix stories done… ») est conservé. **Relu par un parseur YAML** (`yaml.safe_load`, valeur de `epic-46` inchangée hors le commentaire) ; la ligne ne devient pas plus longue.
- **D11 — #1457 : l'historique d'annulation hors d'`ibdata1`.** `docker-compose.dev.yml` : `command:` reçoit `--innodb-undo-tablespaces=4`, `--innodb-undo-log-truncate=ON`, `--innodb-max-undo-log-size=256M` (proposition de l'issue, relevée chez un contributeur qui la pratique) ; le bloc de commentaire « ⚠️ Et le tmpfs se remplit AUSSI d'un gate VERT » est réécrit au présent ; `docs/testing.md:18` suit. **Ce que la story ne fait pas** : recréer le conteneur (`docker compose` se lance du dépôt principal, jamais d'un worktree ; un agent ne recrée pas le conteneur, `CLAUDE.md` § *Base de gate*), mesurer une journée de gates, réduire le tmpfs de 8 Go (décision de Guy du 2026-10-09 : elle revient à Guy). Ces trois gestes sont **la dernière tâche, à Guy** (Q3) ; la story reste ouverte sur elle jusqu'à la mesure, ou se clôt sans elle si Guy le décide, l'issue restant ouverte (une issue ne se résout pas par morceaux). Aucun test ne prouve l'option : seule la mesure le fera (angle mort écrit).
- **D12 — pas de code de l'application.** Seuls `scripts/`, `.github/workflows/ci.yml` (et `release.yml` si Q1), `docs/ci.md`, `docs/testing.md`, `docker-compose.dev.yml`, `sprint-status.yaml` et un cas de test de `kesh-api/src/config.rs` (`#[cfg(test)]` seul) changent ; **aucun code de production**.

## Critères d'acceptation

1. **AC-1 (#960).** Les deux limites sont écrites à `docs/ci.md` ; le cas `KESH_*` du test d'`EnvGuard` rougit sous la mutation de D1 et passe sinon ; M7 est nommée comme angle mort ; la fermeture dit que le point 1 était déjà corrigé (preuve de la fiche).
2. **AC-2 (#961).** La garde de `ci.yml` rougit en nommant un septième job sans condition ; `audit` et `changes` sont exemptés **nommément avec leur raison** ; ses trois sondes (D2) sont vertes ; `docs/ci.md` (« 4 jobs ») dit la liste vraie.
3. **AC-3 (#1055).** `ci.yml` n'a **aucun** `ubuntu-24.04` et **un seul** `runs-on` ; `--skip-ssl` aux trois appels `mariadb` ; le réglage de Playwright aux deux étapes ; **la CI de la PR de l'epic est verte sur `ubuntu-26.04`** (preuve : lien du run au Dev Agent Record) ; sinon D3 (arrêt, épinglage rétabli, constat).
4. **AC-4 (#1146).** `node-version: 22.22.1` aux deux sites ; la garde le tient (sonde `22` → rouge) ; `docs/ci.md` écrit la règle de la PR dédiée.
5. **AC-5 (#1471).** Les deux dumps de D5 rendent la même sortie ; le squash ne change pas (`git diff --stat` vide après régénération) ; le test est branché (D5).
6. **AC-6 (#1500).** Le seuil de D8 est écrit avec son **décompte** (constats par sévérité, avant/après) ; l'étape de la CI est verte au seuil ; la sonde rougit ; `docs/testing.md` dit l'installation ; au-delà du seuil, une issue par famille de constats **n'est pas** ouverte en rafale (§ *Ménager les comptes GitHub* : l'orchestrateur étale).
7. **AC-7 (#1547).** Le cas « refus avant `dossier` » atteint le résumé ; la mutation de D9 fait perdre le résumé ; les quatre sites emploient la fonction (`grep -c "dossier_de_la_sortie" scripts/tests/recette-montee.test.sh` : 4 appels, une définition).
8. **AC-8 (#1556).** S18 pose **son propre** `$D` (le scénario qui le consomme le relit de sa propre sortie) ; **mutation de contrôle** : S17a retiré ou échouant avant son `D=` → S18 échoue **en le disant**, sans lire un chemin vide ; le point 1 est écrit : « la branche `phases 2 et 5` n'a pas de mutation ; la campagne vit hors dépôt (`kesh-gate-logs/`) » (Q2).
9. **AC-9 (#1599, #1601, #1602).** Les sondes de D6 rougissent et passent ; la mutation « `echo` retiré » rougit ; le délai se règle par `KESH_CI_MARIADB_DELAI_TIRAGE` (documenté à l'en-tête du script et à `docs/ci.md`).
10. **AC-10 (#1710).** `grep -n "ancien commentaire" _bmad-output/implementation-artifacts/sprint-status.yaml` ne rend rien ; la valeur de `epic-46` est `done`, relue par un parseur YAML.
11. **AC-11 (#1457).** Le fichier et les docs sont en place, **non appliqués** ; la dernière tâche (recréation, mesure, tmpfs) est posée à Guy et reste ouverte tant qu'il ne l'a pas faite.
12. **AC-12 (manuel, règle du 2026-12-01).** Tâche 11 : **aucune règle visible de l'utilisateur** ; vérification faite (grep ci-dessous).
13. **AC-13 (gates).** Voir tâche 12. Le story file n'affirme que ce qui a tourné.

## Tâches

- [ ] **0. Étape 0 et mise en place.** Reprendre `main` dans la branche d'epic ; relire si l'Epic 93 (actions de CI : #1698, #1699), les Epics 91, 95, 96 et la 94-6 ont touché `.github/workflows/ci.yml` ou `scripts/` ; relever `node --version` (D4) ; **compter** les constats de `shellcheck` par sévérité (D8) ; relever l'écart exact d'en-tête de D5 (régénération avec le client de la station, le fichier restauré par `git checkout` ensuite) ; relire chaque ligne citée (les numéros bougent) ; confirmer que le runner `ubuntu-24.04` porte `shellcheck`. Brancher `story/94-7-outillage-ci-scripts` avant le premier `Edit`.
- [ ] **1. Tests rouges d'abord.** D2 (la garde de `ci.yml`, sondes comprises), D4 (sonde `22`), D5 (test du filtre, avec son script vide d'abord), D6 (les trois : « Tirage refusé », découpe en mots, faux `docker` muet), D9 (cas du refus), D1 (cas `KESH_*`), #1556 (S18 sans S17a) : chaque test **vu rouge** sur l'état actuel, avec la mutation nommée.
- [ ] **2. Scripts de CI (D6).** `ci-mariadb-fork.sh` (`timeout`, variable, en-tête) puis ses tests ; `bash scripts/tests/ci-mariadb-fork.test.sh`.
- [ ] **3. Tests de recette (D9, #1556).** `recette-montee.test.sh` ; le gate ciblé `binary(recette_montee_script)` (l'enveloppe Rust, 600 s, 4 Go de mémoire virtuelle).
- [ ] **4. Garde de `ci.yml` (D2) et épinglages (D4).** `ci-seuls-artefacts.test.sh`, puis `ci.yml` : `node-version`.
- [ ] **5. Schéma de test (D5).** `scripts/normaliser-dump-schema.sh`, son test, `regen-test-schema.sh` ; une régénération à la station (MariaDB de dev démarré) : le squash **ne change pas**.
- [ ] **6. `EnvGuard` (D1, point 4).** `config.rs` (test seul) ; gate ciblé `binary` du crate `kesh-api` pour `config`.
- [ ] **7. Runners (D3).** `ci.yml`, **dernier commit de code de la story** ; push de la branche d'epic ; CI lue (toutes les 60 s au plus) ; arrêt de D3 si une cause inconnue.
- [ ] **8. shellcheck (D8).** Étape de la CI, `docs/testing.md`.
- [ ] **9. Docs (D1, D3, D4, D6, D11).** `docs/ci.md` (limites de `gate-ci.sh` et de la recette, règle de Node, `KESH_CI_MARIADB_DELAI_TIRAGE`, liste des jobs, runner), `docs/testing.md` (shellcheck, annulation hors d'`ibdata1`), commentaire de `docker-compose.dev.yml`.
- [ ] **10. `sprint-status.yaml` (D10) et `docker-compose.dev.yml` (D11).** Un commit chacun ; parseur YAML.
- [ ] **11. Manuel (AC-12).** Voir ci-dessous.
- [ ] **12. Gates.** Gate complet Rust (le seul fichier Rust est `config.rs`, mais `recette_montee_script` lance le test shell : gate complet) ; frontend **seulement s'il a changé** (il ne change pas : déclaré) ; **`scripts/gate-ci.sh`** une fois (un test de script laisse un état de processus) ; E2E complet **n'a pas à tourner** : aucun écran ne change (règle du `CLAUDE.md` : « tout ce qui est exécutable » : le dire au compte rendu) ; recette visuelle : **aucune** (aucun contrôle visible).
- [ ] **13. Dernière tâche, à Guy (D11, Q3).** Recréer le conteneur de dev depuis le dépôt principal, mesurer une journée de gates, décider du tmpfs.

**Manuel (règles visibles).** Aucune règle visible : tout le périmètre est de l'outillage de développement, que le manuel ne décrit pas. **Vérification faite** : `grep -rniE "ubuntu|shellcheck|node\.js|nodejs|tmpfs|undo|recette-montee|ci-mariadb|gate-ci|sprint-status" docs/manual/fr/chapitres docs/manual/shared` ne rend rien d'autre que les réglages de **production** `innodb_*` de `chapitres/administration/configuration.tex:354-366`, sans rapport avec le conteneur de dev (`innodb_undo_tablespaces` n'y figure pas) ; `pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` et celui du manuel utilisateur : à rejouer à la validation. **Aucun PDF commité.**

## Grep du symptôme (étape 0, 2026-12-08)

- `grep -rn "ubuntu-24.04" .github` : `ci.yml:31, :57, :94, :310, :356, :454` et `release.yml:18` ; `grep -rn "ubuntu-latest" .github` : commentaire `ci.yml:187` seul.
- `grep -n "node-version" .github/workflows/*.yml` : `ci.yml:320` et `:552`, `22`.
- `grep -rn "shellcheck" .github scripts docs CLAUDE.md` : quatre `# shellcheck disable=` seuls.
- `grep -nF "Tirage" scripts/tests/ci-mariadb-fork.test.sh` : vide ; `grep -n "docker pull" scripts/ci-mariadb-fork.sh` : `:47`, sans `timeout`.
- `grep -n "dossier \.\*" scripts/tests/recette-montee.test.sh` : `:589, :755, :858, :875`.
- `grep -n "ancien commentaire" _bmad-output/implementation-artifacts/sprint-status.yaml` : `:1370`.
- `grep -rn "undo" docker-compose.dev.yml` : le commentaire seul, aucune option.

## Dev Notes

- **Modules de production touchés : aucun** (un cas de test dans un `#[cfg(test)]` de `kesh-api/src/config.rs`) ; la borne de cinq n'est pas en jeu. Treize issues, dans la fourchette de dix à quinze de l'epic de nettoyage.
- **Fichiers touchés** : `scripts/{ci-mariadb-fork.sh,regen-test-schema.sh,normaliser-dump-schema.sh}` (le dernier, neuf), `scripts/tests/{ci-mariadb-fork,ci-seuls-artefacts,recette-montee,normaliser-dump-schema}.test.sh` (le dernier, neuf), `.github/workflows/ci.yml` (et `release.yml` si Q1), `docs/{ci,testing}.md`, `docker-compose.dev.yml`, `_bmad-output/implementation-artifacts/sprint-status.yaml`, `crates/kesh-api/src/config.rs` (test seul), `crates/kesh-db/test-schema/` (**inchangé**, vérifié).
- **Recoupements** (contrôle du 2026-12-08) : **Epic 93** (`Cargo.lock`, dépendances, versions d'actions : #1698 et #1699 lui restent ; il ne touche pas aux `runs-on` ni à `node-version`, **à relire à l'étape 0** : `ci.yml` est un fichier commun) ; **94-5** (gardes de `crates/kesh-api/tests/textes_coherents.rs`, qui lit aussi des fichiers de `scripts/tests/`, `:4150`) ; **94-6** (close) ; **contributeur, Epics 38 à 40** (la chaîne de miroirs de `ci-mariadb-fork.sh` vient de sa PR #1563 : l'orchestrateur informe son agent de la modification par le message de synchro, sans décision en son nom) ; `sprint-status.yaml` : chaque epic dans son bloc.
- **Gates** (`CLAUDE.md` § *Test Locally First*, § *Base de gate* : base remise à zéro avant le gate complet, `docker compose` du dépôt principal) ; **le story file n'affirme que ce qui a tourné** : la CI de `ubuntu-26.04` ne se prouve qu'au run de la PR.
- **Mutation de contrôle** : après `cp`/`mv` d'une mutation, **toucher le fichier**.
- **Pas d'issue ouverte en rafale** : les constats de D8 au-delà du seuil, les cas rares écrits, passent par l'orchestrateur, cinq secondes au moins entre deux créations.

### Angles morts assumés (les cas rares s'écrivent)

- La **campagne de mutations** de la recette (`mutations.py`, #1556 point 1 ; M7 de #960) vit hors dépôt : non corrigeable ici.
- Un tirage Docker légitime de plus de 120 s est coupé puis repris (D6).
- `Dockerfile` : `node:22-bookworm-slim` non épinglé, sans effet sur un test (D4).
- Le gain de D11 ne se prouve que par une mesure de plusieurs heures, à la station.
- `gate-ci.sh` tronque un journal existant ; la recette ne relit pas `image-avant.log` (D1).

### Notes de version (pour le CHANGELOG, assemblé à la release)

Aucune : outillage de développement et de CI, sans effet pour l'utilisateur ni pour l'administrateur. À mentionner **seulement** si `release.yml` change (Q1).

### References

- `_bmad-output/planning-artifacts/epic-94-nettoyage-issues-simples.md` § 94-7, *Lancement (synchro)* et *Réserve*.
- `_bmad-output/implementation-artifacts/49-5-lot-c-reporte-1499.md` (le remède de #1499 / #1112, retiré pour recyclage), `33-10-outillage-release.md` (#925, #960), `33-11-*` (#928, #961).
- `CLAUDE.md` : § *Cadence*, § *Test Locally First*, § *Base de gate*, § *Les cas rares s'écrivent*, § *Inventorier les sites NON RÉSOLUS*, § *Ménager les comptes GitHub*, § *Toute règle visible s'écrit au manuel*.

## Questions au Project Lead

**Réglé par l'orchestrateur le 2026-12-08**, en application des règles du dépôt (les questions d'origine suivent, pour mémoire) :

- **Q1** : `release.yml` n'est pas touché dans cette story.
- **Q1, Q2 et Q3, issues traitées en partie** (#1055, #1556, #1457) : une issue ne se résout pas par morceaux sur plusieurs releases. À la clôture, ce qui reste part dans une issue neuve par reste, après recherche d'un doublon, et l'issue d'origine se ferme avec la part livrée. La story n'attend ni la mesure du tmpfs ni la recréation du conteneur, qui reviennent au Project Lead.
- **Q4** : #1112 se ferme comme doublon de #1499 si la lecture des deux issues le confirme (règle du 2026-11-26), preuve au commentaire.
- **Q5** : l'installation de `shellcheck` sur la station est demandée au Project Lead. Sans elle, la tâche attend ou se joue en CI.


- **Q1 — `release.yml` et #1055.** Le même passage à `ubuntu-26.04` toucherait `release.yml` (`runs-on` et `mysqladmin ping` qui exigera aussi `--skip-ssl`), **qu'aucune PR ne rejoue** : il ne tourne qu'au tag. Recommandation : **ne pas le toucher** dans cette story (le changement de `ci.yml` prouve les deux causes ; `release.yml` suit par une PR de la release suivante, relue en lisant le premier tag) ; #1055 reste alors ouverte avec un commentaire de l'orchestrateur. Variante : le changer ici, sans preuve avant la release.
- **Q2 — #1556.** Le point 1 (une mutation à ajouter) vit dans un classeur hors dépôt : l'issue ne peut se fermer entière au dépôt. Recommandation : traiter le point 2 (S18), écrire le point 1 comme angle mort, et fermer l'issue avec ce constat. À toi de dire si l'issue se ferme ou reste pour le classeur.
- **Q3 — #1457.** Recréer le conteneur de dev, mesurer une journée de gates et décider du tmpfs de 8 Go te reviennent (décision du 2026-10-09). Recommandation : la story livre le fichier et les docs, et **se clôt sans attendre la mesure** ; l'issue reste ouverte jusqu'à elle.
- **Q4 — #1112 et #1499.** Même défaut. Recommandation : une story à elle pour #1499 (avec #1547 s'il en reste, et #1506, #1446, #1447), et la fermeture de #1112 comme doublon de #1499 **quand tu l'auras dit**.
- **Q5 — `shellcheck`.** L'installer à la station (`apt`, droits à toi) ; sans lui, D8 se joue à l'aveugle sur la CI, un tour de push par réglage.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-08 | Fiche rédigée (Sonnet 5.5) : quinze issues relues au code. **#960 : le point 1 est déjà corrigé** (preuve : `recette-montee.sh:13, :25, :796-:806, :921-:922`) ; les points 2 et 3 s'écrivent, le point 4 se teste. **#1112 sort du lot** (jumeau de #1499, remède retiré de la 49-5 pour recyclage) ; **#1506 sort du lot** (une règle à définir, un scénario par table). #1556 : un point sur deux se corrige au dépôt. #1055 : `ci.yml` seulement (Q1). #1457 : fichier et docs, exécution à Guy (Q3). Treize issues retenues ; aucun module de production touché. Cinq questions à Guy. Statut `drafted` ; validation à lancer (prompt P1 versionné à côté). |
| 2026-12-08 | Questions Q1 à Q4 réglées par l'orchestrateur selon les règles du dépôt ; Q5 (`shellcheck`) soumise au Project Lead. Validation P1 lancée (Opus). |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
