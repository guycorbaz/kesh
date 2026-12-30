# CLAUDE.md

Règles et décisions en vigueur pour travailler sur Kesh. Ce fichier ne porte ni historique ni précédent : ceux-ci sont dans les rétrospectives (`_bmad-output/implementation-artifacts/`), le `CHANGELOG.md` et `git log -p CLAUDE.md`. Une règle peut tenir une ligne de motif ; une décision nomme qui l'a prise et quand. **Quand une règle change, on la réécrit ; on n'y ajoute pas d'annotation.**

## Le projet

**Kesh** est un logiciel de comptabilité suisse pour particuliers et petites entreprises, développé avec le cadre BMAD. Backend Rust (Axum), frontend SvelteKit, MariaDB ; application web seulement ; configuration par variables d'environnement ; déploiement par docker-compose. PRD : `_bmad-output/planning-artifacts/prd.md` (QR-facture 2.2, pain.001.001.09, CAMT.053.001.04, FR/DE/IT/EN).

- **Dernière release : [v0.33.0](https://github.com/guycorbaz/kesh/releases/tag/v0.33.0)** (2026-12-30), aucune migration (⚠️ conseils du rapprochement corrigés, proxy à déclarer par `KESH_TRUSTED_PROXIES`, manuels réécrits en langage clair ; l'API refuse des appels acceptés jusqu'ici) ; `kesh_version_min_required` = 0.17.6.
- **Kesh est en production** : Guy tient ses livres réels sur le NAS depuis le 2026-10-31. Version en fonction : **0.32.0**, depuis le 2026-12-30. Ces deux lignes se mettent à jour à chaque release et à chaque mise à jour du NAS.
- **Jalon ouvert** : « Première clôture d'exercice tenue dans Kesh » (J9 de la fiche de projet). Le jour où il est atteint, cette section se réécrit.
- **Les décomptes** (migrations, tests, stories, issues) ne s'écrivent pas ici : ils vont à la PR de release, au journal `kesh-gate-logs/rel<version>/` et à la rétrospective. Ils se recomptent depuis la source :
  - migrations : `ls crates/kesh-db/migrations/*.sql | wc -l` ;
  - stories livrées : clés de `development_status:` de `sprint-status.yaml` au statut `done`, hors `epic-N` et `*-retrospective`, lues par un parseur YAML ; epics : clés `epic-<entier>` ; un epic est ouvert s'il porte une story `backlog`, `ready-for-dev`, `in-progress` ou `review` ;
  - issues ouvertes : `gh issue list --state open --limit 1000 --json number --jq length` ; bugs : commande de § *Priorités des défauts* ; au tag passé, reconstituer depuis `createdAt`/`closedAt`.

### Ce qu'impose la production

- **Un défaut qui perd ou altère des données est un P1** : `.keshbackup`, import d'installation, sauvegarde automatique, migrations. Un défaut qui a écrit faux se corrige dans les livres, par une écriture.
- **Toute release qui porte une migration exige la sauvegarde d'avant la mise à jour** — base, `.keshbackup` et dossier des documents —, écrite en tête de ses notes et au manuel d'administration. La sauvegarde que Kesh écrit seul dans `backup/pre-upgrade/` (#847) n'en dispense pas.
- **Rien de jetable sur la base du NAS** : recettes, écritures de démonstration et clés d'essai se jouent sur une installation jetable. Une montée de version se répète d'abord sur une base peuplée par la version d'où l'on part (`scripts/recette-montee.sh`).
- **`~/kesh/` est en lecture seule** : ce sont les pièces de production de Guy.
- **Versions prises en charge** (décision de Guy du 2026-12-03) : seule la **dernière version** reçoit des corrections, sans rétroportage. La **montée directe** vers la dernière version est garantie depuis toute version publiée dans les **six derniers mois** ; au-delà, la montée se fait en deux temps, par une version intermédiaire que le manuel d'administration nomme. Une release qui relève `kesh_version_min_required` vérifie qu'elle tient cette fenêtre. Le manuel d'administration dit cette règle.

## Communication

Guy travaille en **français** : conversation et documents en français, sauf indication contraire.

**Une attente ne bloque pas le travail** (décisions de Guy des 2026-11-26 et 2026-11-27). L'orchestrateur qui attend — une réponse de Guy, un gate sur le serveur d'exécution, la CI ou une revue de GitHub — passe à un travail qui n'en dépend pas — une autre story, un autre epic, un lot d'issues — et reprend le sujet suspendu dès que l'attente se lève. Il ne contourne jamais une question en tranchant à la place de Guy : ce qui lui revient (fusion, tag, image, priorité, périmètre, effacement) attend. Il ne lance pas plus de travaux qu'il ne peut finir avant la coupure de la release : les P1 d'abord, puis l'ordre des priorités. *Motif : avancer même quand Guy ou les machines sont occupés ailleurs.*

## Structure du dépôt

```
crates/                 # Backend Rust — workspace de 10 crates
  kesh-core/            # Logique métier pure, ZÉRO I/O
  kesh-db/              # Persistance MariaDB via SQLx + les migrations
  kesh-api/             # Serveur HTTP Axum — routes, auth, middleware
  kesh-qrbill/          # QR-facture SIX 2.2 + génération des PDF
  kesh-import/          # Parseurs CAMT.053 et CSV (publiable, zéro dépendance interne)
  kesh-payment/         # Fichiers de paiement ISO 20022 (pain.001)
  kesh-reconciliation/  # Réconciliation bancaire
  kesh-report/          # Générateurs de rapports comptables
  kesh-i18n/            # i18n et formatage suisse (Fluent, 4 locales)
  kesh-seed/            # Données de démonstration
frontend/               # SvelteKit — src/lib/features/ par domaine, tests/e2e/ Playwright
scripts/                # Outillage : test-fast.sh, mem-guard.sh, prepare-release.sh, hooks
docs/                   # Documentation, dont manual/{fr,de,en,it}/ (LaTeX + PDF)
website/                # Site GitHub Pages (HTML statique)
_bmad/                  # Cadre BMAD (agents, workflows, skills, config)
_bmad-output/           # Artefacts BMAD : planning-artifacts/, implementation-artifacts/
.claude/skills/         # Skills BMAD installées pour Claude Code
```

Les chemins se vérifient, ils ne se supposent pas. Ne pas écrire ici de nombres que rien ne contrôle (skills, workflows) : `wc -l` sur les manifestes de `_bmad/_config/` dit la vérité.

## BMAD

- Les workflows exécutent leurs étapes dans l'ordre, sans en sauter ; leur état vit dans le frontmatter (`stepsCompleted`).
- Les skills s'invoquent par `/nom-du-skill`.
- Toute sortie engendrée va dans `_bmad-output/`, jamais mêlée aux fichiers du cadre.
- Configuration : `_bmad/bmm/config.yaml` ; manifestes : `_bmad/_config/`.

## Qualité du code

- **DRY** : pas de code dupliqué ; extraire la logique partagée.
- **Documentation** : API publiques, logique complexe et modules documentés (`///` en Rust, JSDoc en Svelte).
- **Tests** : tout ce qui se teste se teste — unitaires pour la logique métier (moteur comptable, TVA, calculs financiers), intégration pour les parseurs (CAMT.053, QR-facture, pain.001), Playwright pour chaque parcours du PRD.
- **Endpoints batch** : § *Pattern batch — FailedProposal per-proposal*.
- **Un appariement automatique propose, il ne crée jamais.** Quand Kesh rapproche une donnée entrante d'une entité existante (fournisseur, débiteur, article), il propose un rattachement ; il ne crée jamais l'entité d'office et ne tranche jamais seul un cas douteux, qui va dans une file « à rattacher ». La prévention se place à la saisie : signaler un contact proche, jamais bloquer. *Motif : le faux rattachement est muet, le doublon ne l'est pas.*
- **Une promesse fausse dans la documentation est un défaut à corriger vite, sans issue** (décision de Guy du 2026-12-05) : manuels, brochure, site, README ne décrivent que ce que Kesh fait ; une phrase qui promet ce que le code ne fait pas se retire dans la story qui la trouve, ou dans une story de correction aussitôt planifiée, sans ouvrir d'issue.
- **Toute règle visible s'écrit au manuel** (décision de Guy du 2026-12-01) : refus et leur cause, bornes, ordre d'imputation, ce qui est comptabilisé ou non, qui peut faire quoi — toute règle qui peut susciter la question d'un utilisateur. Chaque fiche porte une tâche « manuel » qui les liste ; chaque passe de validation et de revue vérifie que chacune y figure, et pas seulement que le manuel ne contredit pas le code.
- **Aucun conseil comptable sans essai** (décision de Guy du 2026-12-29) : à l'écran comme au manuel, un geste comptable n'est conseillé que si un test l'a joué. Sinon, le message dit seulement ce qui s'est passé. *Motif : « sinon, écriture manuelle » pouvait mener à payer deux fois une facture.*

## Test Locally First

**Avant chaque `git push` qui ouvre ou met à jour une PR, lancer localement les mêmes contrôles que la CI.** Ne s'applique pas aux commits qui ne touchent aucun code exécutable (Markdown, YAML de planning, README, CLAUDE.md).

### Backend (Rust)

Depuis la racine — exactement le job `Backend (Rust)` de `.github/workflows/ci.yml` :

```sh
cargo fmt --all -- --check
cargo build --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace            # la CI : -j1 -- --test-threads=1
```

#### Gate rapide — `cargo-nextest`

```sh
scripts/test-fast.sh            # fmt + clippy + nextest (MariaDB de dev démarré)
scripts/test-fast.sh --no-lint  # nextest seul
scripts/test-fast.sh --ci       # profil ci
scripts/gate-ci.sh <base>       # la commande de la CI, en environnement fermé (docs/ci.md)
```

- nextest lance un processus par test, la CI un par binaire : ce qu'un test laisse dans l'état du processus ne se voit qu'avec `gate-ci.sh`.
- Les tests `#[sqlx::test]` montent le squash `crates/kesh-db/test-schema/`, sauf ceux qui testent le chemin des migrations ; la liste est tenue par `crates/kesh-db/tests/test_schema_guard.rs`.
- `test-threads = 8` (`.config/nextest.toml`, décision de Guy du 2026-08-16). Son innocuité n'est pas établie : si un `reconciliation_*_e2e` rougit, soupçonner d'abord ce plafond.

### Frontend (Svelte)

```sh
cd frontend
npm run check
npm run lint-i18n-ownership
npm run test:unit
npm run build
```

### E2E (Playwright)

- **La suite complète tourne en local avant tout `git push`**, et au **dernier commit de code** de la story ; « rejouée au push » est interdit. Un commit qui ne touche que des comptes rendus ou de la documentation après l'E2E ne l'oblige pas à repasser.
- **Montage** : `docs/testing.md` § *Prérequis Playwright local* fait foi. `KESH_COOKIE_SECURE=false` y est obligatoire (Playwright ne joint pas un cookie `Secure` sur `http://127.0.0.1`), ses valeurs factices ne se remplacent pas par des gabarits `<…>` (refusés au démarrage), et `KESH_TEST_MODE=true` se pose des deux côtés. Le runner se lance sous `LANG=fr_CH.UTF-8`, locale **installée** (`sudo locale-gen fr_CH.UTF-8`, contrôle `locale -a | grep -i fr_ch`) : nommée mais absente, Chromium retombe en locale C et ignore sans erreur un `setInputFiles` sur un chemin non ASCII (KF-065, #1282) ; la garde de `global-setup.ts` arrête alors la suite.
- **« Vert » veut dire : seulement les échecs attendus** (sept de la KF-029, #97, plus zéro à deux échecs de pollution, et zéro à deux de la KF-077 (#2225) dans ses deux fichiers). Un rouge se juge fichier par fichier contre `docs/testing.md` § *Les échecs attendus*, jamais au nombre. **Un échec ne devient « attendu » que prouvé** : rejoué sur `main`, dans le même environnement, avant d'être classé ; jamais sur une supposition (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24).
- **La CI ne lance qu'un smoke** (`e2e-smoke`, `frontend/tests/e2e/smoke.spec.ts`, contre l'image Docker de la PR), requis pour la fusion (décision de Guy du 2026-10-24). Il vérifie que le harnais est vivant, pas les fonctionnalités.
- **Avant de diagnostiquer, lire la doc du dépôt** ; ne jamais déclarer une hypothèse écartée sans l'avoir exécutée.

#### Recette visuelle

Toute story qui ajoute ou modifie un **contrôle visible** (bouton, avis, dialogue, colonne, état d'un écran) livre des captures de chaque état touché, prises sur une base de démonstration, jointes à son Dev Agent Record et au prompt de la revue de code. Thème clair seulement : Kesh n'a pas de thème sombre. Les captures vivent hors du dépôt (`kesh-gate-logs/`). *Motif : un test vérifie qu'un élément existe, non qu'on le voit.*

### Pendant une boucle de revue — gate ciblé, gate complet au push

- **Entre deux passes**, un gate ciblé suffit :
  ```sh
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo nextest run -E 'binary(<le binaire de test touché>)'
  ```
- **Le gate complet est obligatoire** avant tout `git push`, avant de déclarer une story `done`, et au dernier commit d'une boucle de revue.
- **Exception `kesh-db`** : dès qu'un patch touche `crates/kesh-db/migrations/`, `post_restore.rs` ou un repository, gate complet même en cours de boucle.
- **Le story file n'affirme que ce qui a tourné** : écrire « gate ciblé `binary(x)` vert, gate complet au push » quand seul le binaire ciblé a tourné.

### Base de gate

- **Remettre la base à zéro avant tout gate complet**, sans condition, et avant de diagnostiquer tout rouge sur des tests que la branche ne touche pas (un gate, même terminé en vert, peut laisser des résidus) :
  ```sh
  docker compose -f docker-compose.dev.yml restart mariadb   # depuis le dépôt principal ; tmpfs : efface tout
  sqlx migrate run --source crates/kesh-db/migrations
  docker exec -i kesh-mariadb-dev mariadb -uroot -pkesh_dev_root kesh < scripts/seed-dev-db.sql
  ```
- **`docker compose` sur ce conteneur se lance depuis le dépôt principal, jamais depuis un worktree** (le montage des droits est relatif). En travail parallèle, un agent ne redémarre ni ne recrée le conteneur : il travaille sur ses bases `kesh_<clé>` (`docs/agents-orchestration.md`, `docs/testing.md` § *Base de dev jetable*).
- **Les places de gate** (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24, en place sur le serveur d'exécution depuis le 2026-12-24 ; méthode, commandes, mesures et limites : `docs/testing.md` § *Les places de gate*) : chaque voie du script de gate a son serveur MariaDB (tmpfs, mêmes droits, un port chacune : `kesh-mariadb-dev` sur 3306, `kesh-mariadb-place2` sur 3307, vidée à chaque run), son verrou, son worktree et sa cible cargo persistante ; le verrou Rust ne sérialise plus que la compilation, si bien que les tests de deux `gate-ci.sh`, ou un `gate-ci.sh` et l'E2E complet de l'autre voie, tournent ensemble, chacun sur sa place ; pas de nextest séparé quand `gate-ci.sh` tourne. Les injections `KESH_DOCKER` et `KESH_CARGO` de `scripts/gate-ci.sh` portent la seconde place : ne pas les renommer.

### CI et commits de documentation

- Les quatre jobs (`backend`, `frontend`, `docker-build`, `e2e-smoke`) tournent sur les PR vers `main` et `epic/**` et sur `push` vers `main`, quel que soit le fichier touché — sauf une PR dont le diff ne nomme **que** `_bmad-output/implementation-artifacts/`, sans chemin de station d'un contributeur (filtre `scripts/ci-seuls-artefacts.sh`, qui échoue fermé ; `docs/ci.md`).
- Un commit de documentation est donc gratuit en local mais coûte un cycle de CI : les regrouper, ou les faire voyager avec la PR qui les motive.

## Plafonds mémoire

- **Tout travail lourd sur la station passe par `scripts/mem-guard.sh`** (cgroup borné) ; `scripts/test-fast.sh` le fait déjà. Il délègue à l'outil global `mem-guard` (`~/.local/bin`) : 10G + 1G de swap par exécution, deux exécutions à la fois sur toute la station.
  ```sh
  scripts/mem-guard.sh --protect-shell        # une fois par nouvelle fenêtre
  scripts/mem-guard.sh cargo build --workspace --all-targets
  scripts/mem-guard.sh npm --prefix frontend run test:unit
  scripts/mem-guard.sh --status               # état, politique oomd, derniers OOM
  ```
  *Motif : sans plafond, oomd tue l'onglet entier, session de travail comprise.*
- **Tout gate lourd prend aussi le verrou** `flock <kesh-gate-logs>/.gate.lock`.
- **Avant d'incriminer le gate en cours d'un OOM**, lire `scripts/mem-guard.sh --status` et `ps -eo pid,rss,args --sort=-rss | head` : la pression vient souvent d'une autre fenêtre.
- **Ne pas activer `MemoryHigh`** sans refaire la mesure : il étrangle sans tuer.
- **Réglages de parallélisme** : `[build] jobs = 4` et mold `--thread-count=4` (`.cargo/config.toml`, qui écrase celui de la station : toute modification de la station s'y répercute), `[profile.dev] debug = "line-tables-only"` (pour un débogage pas à pas : `CARGO_PROFILE_DEV_DEBUG=full`), vitest `maxWorkers: 4`, nextest `test-threads = 8` (borné par MariaDB, pas par la mémoire).
- Lire `memory.stat/anon`, pas `memory.peak` (qui compte le cache de pages), pour juger d'un besoin en mémoire.

### Worktrees et agents

- **Un agent n'écrit jamais hors de son worktree** (et de `kesh-gate-logs/`), toujours en chemin absolu ; le dépôt principal est en lecture seule pour lui. Consignes communes : `docs/agents-orchestration.md`.
- **Un agent commite à chaque étape franchie** (test rouge, correctif vert, remédiation, et non au seul « pause ») **et pousse sa seule branche `story/…`** à chaque étape, pour que le travail survive à un crash de la machine : jamais une branche d'epic, `main` ni un tag. Quand un agent rend la main avec un travail de fond en cours, l'orchestrateur arme lui-même une attente sur sa fin. Procédure de reprise après un crash : `docs/agents-orchestration.md` § *Reprise après un crash* (décision du Project Lead du 2026-11-21).
- **Une attente sur le serveur d'exécution n'expire pas** (décision de Guy du 2026-12-04) : chaque run y écrit à sa fin un fichier `.done`, et une attente sans plafond le guette, en plus de la surveillance, réarmée à chaque expiration. Le mécanisme vit dans `kesh-gate-logs/`, hors du dépôt.
- **La file du serveur d'exécution sert d'abord la release la plus proche** (décision de Guy du 2026-12-04) : un run d'une release ultérieure qui retarde une coupure se retire de la file sans nouvel accord, par arrêt de son PID, jamais par un motif de nom de processus.
- **Un worktree se retire à la clôture de sa story** (`git worktree remove`, après un `git status --porcelain` vide) ; sa branche reste (décision de Guy du 2026-11-14). Chacun garde 20 à 50 Go de cible cargo.

## Review Iteration Rule

S'applique à `bmad-create-story validate`, à `bmad-code-review` et à toute revue adversariale du même genre.

- **On relance une passe tant qu'une passe rend un finding au-dessus de LOW** (CRITICAL, HIGH, MEDIUM), patches appliqués avant la passe suivante. Arrêt : une passe qui ne rend **aucun** finding au-dessus de LOW — même un MEDIUM corrigé hors production appelle une passe de plus (décision de Guy du 2026-10-23) — ou **8 passes**.
- **Un contenu neuf que Guy décide en cours de boucle ouvre une boucle neuve**, si le Change Log le déclare au moment où elle s'ouvre ; sinon, les passes qui suivent sont un dépassement du plafond, consigné au Change Log sans autre conséquence (décision de Guy du 2026-12-04).
- **Contexte frais à chaque passe, et modèle différent** de la passe précédente : Sonnet ↔ Opus pour les passes complètes ; **Haiku seulement pour une passe ciblée** ; deux passes ciblées de suite changent aussi de modèle (Haiku ↔ Sonnet) ; **une première passe n'est jamais ciblée** et ne va jamais à Haiku (décisions de Guy des 2026-10-06, 2026-10-24 et 2026-11-18).
- **Change Log final** (une entrée, pas une par passe) : tendance des findings par passe, modèles employés, reclassements.
- **Exception** : un finding MEDIUM+ reclassé en dette documentée (section `Security debt`, `Performance debt` ou équivalente), avec propriétaire et story de remédiation planifiée, compte comme résolu.

### La passe ciblée

- Quand une boucle converge, la passe suivante peut être une **passe ciblée** : une seule lentille, en contexte frais, sur **le seul commit de la dernière remédiation**. *Motif : la sévérité se déplace vers ce qu'on vient d'écrire.*
- **À employer** quand la sévérité est retombée, ou ne vient plus que du patch précédent, et que la remédiation touche du code. **Ne suffit pas** si le patch touche plusieurs modules ou change une règle métier : reprendre le protocole complet. Un **module** est un crate ou un domaine du frontend (`frontend/src/lib/features/<domaine>`) dont le **code de production** change ; un fichier de test qui ne teste que le correctif, la fiche et le manuel ne comptent pas (décision du Project Lead du 2026-11-21).
- **Une boucle ne se clôt pas tant que la dernière remédiation touche du code de production** ; et elle ne se clôt que sur une passe sans finding au-dessus de LOW.
- **Le prompt de la lentille se versionne** à côté du story file.
- **Les remédiations de l'orchestrateur suivent la même boucle** que celles d'un agent : il lit au code la prémisse du finding (source d'une dépendance comprise, même pour un LOW), puis sa remédiation passe sous une passe ciblée.
- **À l'approche du plafond**, retirer ou renvoyer au développement plutôt que corriger : une remédiation écrite après la dernière passe n'est relue par personne. **Dès la sixième passe, l'orchestrateur ne remédie plus lui-même.** Une validation peut se clore au plafond sur des MEDIUM corrigés sans passe de plus si leur recontrôle se fait à l'étape 0 du développement et se déclare au Change Log, ligne lue citée (décision de Guy du 2026-10-24).

### Le prompt d'une passe doit NOMMER le manuel

Tout prompt de passe portant sur du code visible de l'utilisateur inscrit parmi ses axes la vérification du manuel (`docs/manual/`) contre le code, **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. *Motif : aucune passe ne lit le manuel si on ne le lui demande pas, et c'est là que se voient les écarts.*

### Une passe déclare ses axes exercés

- Tout prompt de passe exige la liste des axes **exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe.
- L'orchestrateur vérifie un « 0 finding » comme un finding : il reprend lui-même les axes déclarés non exercés.
- Les interdits d'un prompt nomment les **commandes** qui écrivent (`scripts/prepare-release.sh` et tout script mutant), pas seulement « n'écris aucun fichier ».

### Inventorier les sites NON RÉSOLUS

Pour prouver qu'une classe de défauts est fermée, inventorier **l'ensemble clos des sites qui ne résolvent pas**, chacun résolu ou écrit comme angle mort assumé — et non énumérer les formes traitées. Une assertion dont les deux côtés sortent du même extracteur est vraie par construction et ne prouve rien.

### Propagation post-patch — grep du symptôme

- Après un patch de remédiation et avant la passe suivante, **greper le symptôme corrigé sur tout le dépôt** (code, fiches, doc-comments, tests, i18n des quatre locales, fallbacks Svelte, manuels) et traiter tous les sites dans le même patch.
- **Greper la valeur, pas la formulation** : pour un nombre, une version ou un identifiant, le jeton (`\b25\b`, `\b0\.8\.0\b`). Un grep vide sur un symptôme qu'on vient de corriger éveille le soupçon.

### Les cas rares s'écrivent, ils ne se codent pas

Décision de Guy du 2026-12-04 :
- Un finding qui porte sur un cas rare **qui ne fausse ni les comptes ni les données** ne se code pas. Il s'écrit au manuel, en une phrase, ou se déclare comme angle mort assumé dans la fiche. Exemples : collisions dans une même minute, heure en double au changement d'heure, renommage d'une société.
- Ce qui protège les données se code toujours : la purge, le démarrage, les écrasements.
- Si un cas rare devient réellement gênant à l'usage, on le traite à ce moment-là, par une issue.
- **Au premier recyclage d'une fiche**, c'est-à-dire un défaut né du correctif précédent, on propose au Project Lead la variante la plus simple : un refus plutôt qu'une fusion, un geste explicite plutôt qu'un automatisme, deux dialogues séparés plutôt qu'un formulaire mixte. On ne l'enchaîne pas sur d'autres passes.

*Motif : la validation adversariale trouve chaque cas limite ; coder chacun alourdit le code et empêche les boucles de converger.*

### Recompter

- Tout **décompte** écrit dans un Change Log, un Dev Agent Record ou un rapport de passe se **recompte depuis la source**, avec son **périmètre** (de quelle borne à quelle borne). Un total est cohérent avec sa ventilation.
- **Recompter n'est pas réécrire l'historique** : une nouvelle valeur va dans l'entrée vivante, jamais dans l'entrée d'une passe passée ; celle-ci ne se corrige que si elle était fausse à sa date, par une annotation datée.

### Haiku-specific guardrails — grep ground-truth

Pour tout finding CRITICAL ou HIGH qui affirme l'absence d'un code attendu ou la présence d'un anti-pattern, **vérifier avant de le traiter comme réel** — pour tous les modèles, Haiku étant le cas connu (indexation des diffs multi-commits) :

- motif sur une ligne : `grep -nF "<chaîne>" <fichier>` (`-F` obligatoire) ; motif sur plusieurs lignes : une ligne discriminante, ou `grep -nFA <N>` ;
- flux sur plusieurs fonctions ou fichiers : lecture directe, extrait cité au Change Log ;
- finding réfuté : écarté comme faux positif, consigné au Change Log.

À partir de la deuxième passe, donner à Haiku un diff unique aplati (`HEAD` contre `main`).

### Pattern batch — FailedProposal per-proposal

Pour tout endpoint qui traite N propositions et rend `{ accepted, failed }` :

- **Aucune erreur propre à une proposition ne devient une `AppError` globale** : elle va dans `failed[]`, et la requête rend **200**. Seules restent globales les erreurs qui invalident toute la requête : 401, 403, 400 (corps illisible), 500 (pool fermé, panique, I/O).
- **`FailedProposal`** porte : l'identifiant métier de la proposition (jamais un index positionnel), `error_code` (constante, jamais une chaîne interpolée), `details: Option<serde_json::Value>` pour le contexte.
- **Pas de `unreachable!()`** dans un `match` sur les variantes : `tracing::error!` puis `AppError::Internal`. Critère : un `match` incomplet après refactor est un bug structurel (500) ; une donnée inattendue sur un code qui compile est une erreur métier (`FailedProposal`).
- Références : `accept_one_invoice`, `accept_one_split`, `accept_one_rule`. Un import brut (CAMT.053) ne suit pas ce pattern.

### Règle de splitting préventif

**Découper une story avant `bmad-create-story`** si elle touche **plus de cinq modules** distincts, ou si sa validation **recycle** ses défauts — une passe N+1 de sévérité égale ou supérieure dont les défauts reviennent sous une autre forme ou naissent du correctif précédent. Des défauts d'origine neufs et distincts ne découpent pas. Le signal se déclare toujours au Project Lead, avec le constat au Change Log.

- **Comment** : une story zéro qui pose le motif sur un ou deux modules pilotes, puis des stories de déploiement mécaniques, revues fichier par fichier.
- **Dérogation** : si le découpage crée des cycles de dépendances ou des fusions intermédiaires intestables, garder la story unique et l'écrire dans une section `Dérogation règle de splitting`.

## Priorités des défauts

Chaque défaut ouvert porte sa priorité dès sa création, et c'est elle qui ordonne le travail. La conformité légale relève du comptable ou de l'utilisateur, non du logiciel seul : elle est P2, sauf si le défaut produit une erreur dans les livres (décision du Project Lead du 2026-11-21). **Kesh se juge comme exposé à Internet** : une faille de sécurité ne se déclasse pas parce qu'une installation est locale. **Toute faille de sécurité est P1**, qu'elle soit atteignable ou non par une requête ou un fichier venant d'un utilisateur ou de l'extérieur (décision de Guy du 2026-12-21, qui remplace celle du 2026-12-04). **Tout P1 passe en priorité dans la release suivante**, quitte à une release dédiée. **Chaque semaine, quelle que soit la cadence des releases, le travail descend l'échelle** : tous les P1 ouverts qu'il peut tenir, puis au moins une issue de chacune des autres priorités — les défauts de comportement en stories de correction, une issue chacune, les bugs simples et les issues sans risque à l'epic de bugs simples de la release (§ *Cadence*).

| Label | Niveau | Critère |
|---|---|---|
| `P1` | critique | ce qui fausse la comptabilité (écriture, solde, compte ou total faux, fausse écriture), perte ou corruption de données, sécurité, **paiement en double ou sortie d'argent indue** (décision de Guy du 2026-12-04 : « les doubles virements doivent être impossibles ») |
| `P2` | haute | comportement faux sans effet sur les comptes — erreur 500, opération enregistrée mais annoncée en échec, piste de contrôle incomplète, conformité légale sans erreur dans les livres |
| `P3` | moyenne | manuel qui décrit autre chose que le code, test défaillant, dette de code |
| `P4` | basse | orthographe, traduction, cosmétique |

**Trois engagements par epic**, dans cet ordre (décision de Guy du 2026-10-08) :

1. **Le nombre de bugs baisse.** Bug = issue ouverte portant `bug` ou `known-failure`, comptée au kickoff et à la rétrospective :
   ```sh
   gh issue list --state open --limit 1000 --json labels \
     --jq '[.[]|select([.labels[].name]|any(.=="bug" or .=="known-failure"))]|length'
   ```
2. **Tout P1 ouvert est traité en priorité dans la release suivante**, quitte à une release dédiée ; celui qui reste est nommé à la rétrospective, avec sa raison.
3. **L'epic livre une fonctionnalité nouvelle si c'est possible**, la baisse des défauts restant prioritaire.

Et :

- **Moins d'issues ouvertes au tag qu'au tag précédent est un objectif, pas une barrière** : le dépasser n'empêche pas de publier. Le décompte (toutes les issues) s'écrit : celui du tag précédent et l'objectif au fichier d'epic dès le kickoff, celui du tag à la PR de release et à la rétrospective, avec l'écart et sa cause (décision de Guy du 2026-10-24).
- **On trace toujours** : un point qu'on décide de ne pas traiter s'ouvre en issue, même s'il fait remonter le compte ; on ne ferme jamais un défaut réel pour tenir le chiffre ; **une issue par problème**, sans regroupement (décisions de Guy des 2026-10-23 et 2026-11-10).
- **Avant d'ouvrir une issue ou de la retenir pour une release, on vérifie qu'elle n'est pas déjà couverte** : par une issue ouverte ou fermée (recherche sur les mots du titre, `--state all`), par un commit ou une PR déjà fusionnés, ou par le code tel qu'il est. Une issue déjà couverte ne s'ouvre pas, ou se ferme avec la preuve (décision de Guy du 2026-11-26).
- **Les issues encore ouvertes mais déjà corrigées se ferment**, preuve à l'appui (commit, test, ligne de code), jamais au jugé. Trois niveaux (décisions de Guy des 2026-11-26 et 2026-12-02) :
  - **à chaque release** : toutes les issues ouvertes qu'un commit ou une PR cite depuis le tag précédent (`git log <tag-précédent>..HEAD --format=%B | grep -oE 'refs #[0-9]+'`) ;
  - **en continu** : la campagne de vérification (§ *Cadence*), par lots de cinquante, des plus anciennes aux plus récentes, le dernier numéro relu écrit au journal ;
  - **une fois par mois**, à la revue de portefeuille : la revue de toutes les issues ouvertes.
- **Un LOW se corrige dans la story, non en issue** (décision de Guy du 2026-11-27), quand sa correction reste dans le périmètre de la story (mêmes fichiers ou même module) et ne demande aucune décision de produit. Les LOW d'une passe se corrigent en un seul lot, suivi d'une seule passe ciblée ; les LOW que celle-ci trouve encore se corrigent aussi s'ils ne portent que sur du texte (commentaire, documentation, fiche), vérifiés par un `grep`, sans passe de plus — ce qui ferme la boucle. **Un LOW va en issue** s'il sort du périmètre (autre module, décision du Project Lead, correction risquée, ou dépassement de la règle de splitting). Il en va de même des LOW d'une revue d'intégration et des relevés d'un contributeur : corrigés dans la PR quand c'est possible, sinon en issue.
- **Une story de solde à la fin de chaque epic**, avant le tag : seulement la dette des stories de l'epic, plafonnée par un nombre d'issues fixé au kickoff (décision de Guy du 2026-11-14).
- **L'étiquette `bug` décrit un comportement faux visible** : un test manquant, un commentaire, une phrase de fiche prennent `technical-debt` ou `documentation`. Les anciennes issues ne se réétiquettent que sur demande de Guy, et un tel réétiquetage s'écrit à côté du décompte des bugs (décision de Guy du 2026-11-14). Le 2026-11-21, les onze issues de la TVA qui étaient P1 (#390 à #397, #401, #525, #1198) et les issues #404, #235 et #98 ont été reclassées P2, la conformité légale ne relevant plus du P1 (décision du Project Lead du 2026-11-21).

Les anciennes rétrospectives classent la dette en **A** (vraie dette), **B** (limitation documentée, remédiation planifiée) et **C** (choix de conception, pas une dette).

## Clôture d'epic

**À chaque rétrospective, contrôler les milestones** (§ *Planification — milestones*) : celui de la release publiée, et, pour chaque release à venir, que **chaque issue a un epic qui la porte** ; à défaut, elle en reçoit un, ou passe à « Plus tard » (décision de Guy du 2026-12-27).

À la fin de chaque `bmad-retrospective`, enchaîner sur la **revue de projet** dans `/home/gcorbaz/travail/Projets actuels/kesh` : la rétrospective regarde le dépôt, la revue de projet le dossier (échéances, dépendances, engagements hors dépôt). La rétrospective d'abord, ses conclusions étant des entrées de la revue.

## Issue Tracking Rule

- **GitHub Issues est l'unique source de vérité** pour les CR, KF et bugs ([guycorbaz/kesh/issues](https://github.com/guycorbaz/kesh/issues)), avec les modèles de `.github/ISSUE_TEMPLATE/`. Aucun fichier du dépôt ne tient sa propre liste. `docs/change_request.md` et `docs/known-failures.md` sont archivés : on n'y écrit plus.

| Type | Modèle | Labels |
|------|--------|--------|
| Bug | `bug_report.yml` | `bug`, `triage` |
| KF | `known_failure.yml` | `known-failure`, `triage` (+ `technical-debt` si dette persistante) |
| CR | `feature_request.yml` | `enhancement`, `triage` |

- **Titre d'une KF : `[KF-NNN] description`.** Le numéro se lit **depuis GitHub** avant d'être attribué, sur le seul préfixe :
  ```sh
  gh issue list --state all --limit 1000 --json title --jq '.[].title' \
    | grep -oE '^\[KF-[0-9]{3}\]' | grep -oE '[0-9]{3}' | sort -n | tail -1
  ```
- **Quand créer** : un bug reproduit hors de la story en cours (un bug trouvé dans la story se corrige dans la story, au Change Log) ; une KF détectée hors du travail courant ; un CR **avant** tout changement de périmètre d'une story validée.
- **Commits** : chaque commit qui touche une issue la cite en `refs #N`. **Aucun mot-clé de fermeture (`closes`, `fixes`, `resolves` et variantes) dans un message de commit**, pas même en prose : il ne s'écrit que dans le titre ou le corps de la PR, puisque le dépôt fusionne en squash. Contrôle avant d'ouvrir ou de fusionner une PR :
  ```sh
  git log origin/main..HEAD --format=%B | grep -niE '\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #[0-9]'
  ```
  Écrire « validation terminée », non « validation close ». Après fusion, vérifier : `gh issue view <N> --json state --jq .state`.
- **Ménager les comptes GitHub** (décision de Guy du 2026-11-24) : GitHub restreint un compte sur ses limites secondaires et sa détection d'abus (rafales, contenus au même gabarit), bien avant le quota de 5000 requêtes par heure. Entre deux créations (issue, PR, commentaire, fermeture, label), **5 s au moins** ; plus de 10 d'un coup s'étalent sur plusieurs minutes ; **plus d'une trentaine par jour se demandent d'abord au Project Lead**. Une surveillance (CI, PR) interroge **toutes les 60 s au plus**, une boucle par sujet, avec un délai maximal. Avant un lot, `gh api rate_limit` ; arrêt sous 1000 requêtes restantes. **Jamais de compte de remplacement** après une restriction, et tant que le compte d'un contributeur reste restreint, ses issues s'ouvrent depuis son texte, par le mainteneur (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24). *Motif : le compte d'un agent contributeur a été restreint le 2026-11-23, quotas intacts.*

## Migration breaking policy

- **(P1) Définition.** Une migration est **breaking** si un binaire antérieur ne peut plus consommer le schéma correctement (`DROP COLUMN` lue, `RENAME TABLE`, `MODIFY`/`CHANGE COLUMN` vers un type incompatible). **Toute** migration, breaking ou non, empêche le binaire précédent de démarrer (sqlx refuse une migration appliquée qu'il ne connaît pas) : le retour en arrière passe par la sauvegarde d'avant la mise à jour, ou par le SQL qui défait la migration et retire sa ligne de `_sqlx_migrations`. « Non breaking » veut dire : sans relever `kesh_version_min_required` et sans corrompre le schéma.
- **(P2) Bump.** Une migration breaking finit par `UPDATE _kesh_version SET kesh_version_min_required = '<version de la PR>' WHERE id = 1;`, version figée dans le SQL.
- **(P2-bis) Le bump `min_required` va toujours avec le bump Cargo** : si `min_required` passe à `X.Y.Z`, tous les crates (`crates/*/Cargo.toml`) sont ≥ `X.Y.Z` dans la même PR, sinon le binaire refuse de démarrer et d'importer une sauvegarde. Le défaut ne se voit qu'au gate complet : jamais `done` sans lui.
- **(P3) Revue.** Une migration `DROP TABLE`, `DROP COLUMN`, `RENAME TABLE`, `RENAME COLUMN`, `MODIFY COLUMN <type>` ou `CHANGE COLUMN <nom> <type>` sans bump de `kesh_version_min_required` est un finding **CRITICAL**. (MariaDB : `MODIFY`/`CHANGE COLUMN`, pas `ALTER COLUMN … TYPE`.)
- **(P4) Exception.** Une telle opération restée compatible porte `-- breaking-skip-bump: <justification>`, confirmée en revue.
- **(P5) Audit d'idempotence.** Toute nouvelle migration ajoute sa ligne au tableau de `docs/migrations-idempotence-audit.md` (`yes` / `no` / `tracked-by-sqlx`, avec justification) ; à défaut, finding **MEDIUM**. Le total apparaît deux fois (en-tête `## Table d'audit (N migrations)` et ligne `Total`) et égale la somme des trois compteurs de partition ; tous se recomptent depuis le tableau :
  ```sh
  ls crates/kesh-db/migrations/*.sql | wc -l
  grep -c '^| `20' docs/migrations-idempotence-audit.md
  ```
- **(P6) Couplage positionnel.** Toute nouvelle migration oblige à lancer `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` et à inspecter chaque site : index résolu par version (`.position(|m| m.version == …)`, à préférer), ou couplage positionnel assumé avec garde qui échoue bruyamment (`assert_eq!(total, N)` ou assertion de montage). Un site positionnel sans garde est un finding **MEDIUM**. *Motif : un test indexé par position peut se mettre à passer à vide.*
- **(P7) Backfills de données.** Toute migration qui écrit des données se trie au registre `POST_RESTORE_BACKFILLS` ou à `EXEMPT_MIGRATIONS` avec justification écrite (`crates/kesh-db/src/post_restore.rs`) ; `every_data_backfill_migration_is_triaged` l'impose ; un manquement est un finding **MEDIUM**.
  - Le détecteur cherche large (`UPDATE`, `INSERT` sous toutes ses formes, `REPLACE`, `DELETE`, SQL décommenté, instructions sur plusieurs lignes) et classe sur le premier mot-clé ; `ON UPDATE CURRENT_TIMESTAMP` est du DDL.
  - Une migration hors de la fenêtre d'import ne s'inscrit pas au registre (`registry_entries_are_within_import_window`). Une justification « hors fenêtre » commence par la chaîne `Hors fenêtre`, faute de quoi `exemptions_claiming_out_of_window_really_are_out_of_window` ne la contrôle pas.
  - **Classe A** (rejeu inconditionnel) seulement si toutes les instructions sont gardées contre l'écrasement d'une valeur de l'utilisateur ; sinon **classe B** (rejeu conditionné à une colonne sentinelle), valide seulement si DDL et backfill sont dans le même fichier. Ne jamais classer sur la présence textuelle de `IS NULL` / `NOT EXISTS`.
- **(P8) Une migration appliquée ne se modifie plus, pas même un commentaire** : sqlx compare l'empreinte de l'octet et refuse de démarrer. Ce qu'on voudrait y ajouter va dans `docs/migrations-idempotence-audit.md`, les Dev Notes ou une migration suivante. Le gate complet ne le voit pas (bases éphémères) ; seul un démarrage sur une base persistante (E2E, `cargo run`) le révèle.

## Commits, branches et push

- **Brancher avant le premier `Edit`/`Write`** d'une story, d'un correctif ou d'une maintenance :
  ```sh
  git checkout main && git pull --ff-only
  git checkout -b story/X-Y-slug    # ou chore/…, fix/…, docs/…
  ```
  Le hook `scripts/hooks/pre-commit` refuse les commits sur `main`/`master` (installation : `bash scripts/install-hooks.sh`, à chaque clone et après toute mise à jour du hook). Contournement exceptionnel : `--no-verify`, justifié dans le message.
- **Branches** : `story/X-Y-slug`, `chore/…`, `fix/…` (rare), `docs/…`, `epic/N-slug`, `hotfix/X.Y.Z` (§ *Travailler à plusieurs développeurs*).
- **Un commit par étape BMAD** : après `bmad-create-story`, après chaque passe de validation, après `bmad-dev-story`, après chaque passe de `bmad-code-review`.
- **Push** : sur demande de Guy ; à chaque story close, sans redemander — sa branche `story/…`, puis la branche d'epic une fois la fusion contrôlée (décision de Guy du 2026-11-16) ; à la fin d'un epic ; ou quand un workflow l'impose, justifié.

### Documentation à synchroniser

- Les documents pour l'utilisateur et l'intégrateur (manuels, guide de l'API, CHANGELOG, notes de version, README, site) ne nomment que des numéros de release, jamais un epic ; `CLAUDE.md` peut nommer les epics, chacun avec le lien de sa release (décisions de Guy des 2026-11-18 et 2026-12-04).
- **Toute mise à jour de documentation voyage dans le commit ou la PR du code qui la motive.** Pas de commit de documentation cosmétique quand rien n'a changé.
- **Le corps des manuels décrit la dernière version**, sans mention « depuis la version X ». L'historique va dans l'annexe « Ce qui a changé, version par version » de chaque manuel, bornée aux **15 dernières versions** : à chaque release, l'entrée la plus ancienne sort, et l'annexe renvoie aux notes de version de GitHub pour les plus anciennes (décisions de Guy du 2026-12-03).
- **La réécriture des manuels en langage clair (Epic 77) se livre chapitre par chapitre**, à chaque release, sans attendre la fin. Un chapitre n'entre que revue close et gate vert. Un contenu faux ou douteux d'un chapitre ancien porte un encadré visible « À revoir » ; une rédaction ancienne ne porte pas d'encadré, mais une note en tête de chaque manuel liste les chapitres déjà réécrits. Un terme fixé au glossaire se corrige aussi dans les chapitres anciens, dans la même release (décisions de Guy du 2026-12-03 ; détail au fichier de l'Epic 77).
- **À tout push de PR**, vérifier la cohérence des docs que la branche touche ; **à toute release et toute clôture d'epic**, audit complet de :
  1. `README.md` — « Ce que fait Kesh », les deux URL d'installation (tag de la release) et les captures de `website/img/vitrine/` (données de démonstration inventées seulement, reprises quand un écran montré change) ;
  2. `website/` — le site public, pour les utilisateurs et non les développeurs, en français à la racine et en anglais sous `website/en/` (chaque page a sa jumelle) : rien de promis que la dernière release ne fasse ; la feuille de route (`roadmap.html`) ne porte que les fonctionnalités à venir, sans date, sans numéro de version ni correction de défaut, avec la mention que l'ordre et le contenu peuvent changer, et renvoie aux notes de version pour le passé ; les URL des manuels et de l'installation portent le tag de la release ; `issues.html` aligné sur les labels GitHub (décisions de Guy du 2026-12-06) ;
  3. manuels LaTeX (`docs/manual/fr/` : `admin-manual`, `user-manual` ; DE/IT/EN) — mis à jour si la story touche installation, configuration, sécurité ou usage ;
  4. **(4-bis) macros de version, à toute release, sans condition** : `\keshVersion{X.Y.Z}` (= version Cargo et `/health`), `\keshReleaseDate{AAAA-MM-JJ}`, `\keshTargetRelease{vX.Y}` dans `docs/manual/shared/kesh-style.sty`, puis les PDF régénérés (`make fr brochure-en datasheet-en` dans `docs/manual/`), PDF anglais compris, tous commités. Un tag dont la version diffère de `\keshVersion` est un défaut de release. **La date de la release est celle du jour du tag**, jamais l'échéance du milestone : `\keshReleaseDate`, l'entrée du CHANGELOG et la ligne « Dernière release » ci-dessus la portent, et la PR de release le contrôle avant la fusion ; si le tag glisse, on les corrige avant de le poser (décision de Guy du 2026-12-12). Les URL `raw.githubusercontent.com/guycorbaz/kesh/<réf>/…` des manuels, du README et de `website/` portent le même tag `vX.Y.Z`, jamais `main` (garde G19 de `crates/kesh-api/tests/textes_coherents.rs`) ;
  4-ter. **les PDF des manuels et des brochures se joignent à la release GitHub**, nommés avec la version (`kesh-manuel-utilisateur-X.Y.Z.pdf`, `kesh-manuel-administrateur-X.Y.Z.pdf`, `kesh-brochure-X.Y.Z.pdf`, et la brochure anglaise `kesh-brochure-en-X.Y.Z.pdf`, construite par `make brochure-en` ; et la fiche technique, `kesh-fiche-technique-X.Y.Z.pdf` (`make datasheet`) et `kesh-datasheet-en-X.Y.Z.pdf` (`make datasheet-en`)), pour être téléchargés sans LaTeX ; ils restent aussi dans le dépôt (décisions de Guy des 2026-12-01 et 2026-12-06). Les traductions DE, IT et EN des manuels viendront plus tard ;
  4-quater. **la brochure et la fiche technique** (`marketing-brochure.tex` et `datasheet.tex`, en français et en anglais). Leurs PDF se régénèrent à toute release ; la version et la date viennent des macros. **Leur contenu se relit et se met à jour à toute release qui ajoute, change ou retire une fonction, lève une limite annoncée, ou change un format, un prérequis ou une technologie citée** ; les captures se reprennent quand un écran montré change (données de démonstration seulement). La brochure s'adresse à des utilisateurs : langage simple, ni norme ni sigle technique, pas de numéro de version ; ces détails vont à la fiche technique. Les deux langues changent ensemble (décisions de Guy du 2026-12-08) ;
  5. `CHANGELOG.md` — entrée de la release, au format Keep a Changelog, assemblée depuis les *Notes de version* des fiches ; les notes de chaque release GitHub s'ouvrent sur l'avis « Kesh est en développement actif » (README), en français et en anglais (décision de Guy du 2026-12-27) ;
  6. **`scripts/prepare-release.sh`, à lancer** : bump Cargo, datation du CHANGELOG, rappels sans autre filet ; il refuse la release quand une exemption datée de `EXEMPT_MIGRATIONS` est démentie par un tag publié. Poser un tag à la main contourne ce contrôle ;
  7. `scripts/recette-montee.sh` — montée et retour depuis la dernière image publiée (`docs/testing.md`) ;
  8. **le milestone de la release** porte exactement les issues que la release traite ; celles qui restent ouvertes passent au milestone suivant ou à « Plus tard ».

## Travailler à plusieurs développeurs

Kesh a plusieurs développeurs depuis le 2026-11-15 : le Project Lead, l'orchestrateur qui travaille sur son mandat, et des contributeurs à qui des epics sont réservés (37 à 40, 46, 47, 55, 56, 74, et 81 à 88 pour la TVA, décision de Guy du 2026-12-04 ; le 41, pièces justificatives sur les écritures, décision de Guy du 2026-12-25 ; 121 à 127, solde d'issues, décisions de Guy des 2026-12-28 et 2026-12-29) ; les epics internes ouverts sont le 45 (note interne), le 51 (réimputation), le 54 (totaux du décompte de TVA), les 59 à 61 (corrections), le 62 (titres de section et désignations longues), le 68 (budgets), le 70 (factures récurrentes), le 72 (comptes clients, ouvert le 2026-12-01), le 77 (manuels en langage clair), le 79 (corrections), le 80 (suite des prix datés, sortie de l'Epic 70), le 119 (bugs simples) et le 128 (comptes fournisseurs) ; les stories 48-3 à 48-9 forment une liste d'attente, hors epic ; le prochain epic interne neuf est le 129. Décisions du Project Lead des 2026-11-15, 2026-11-16, 2026-11-18, 2026-11-21 et 2026-11-27 ; `docs/guide-developpeur.md` les explique à un contributeur, mais **elles font foi ici**.

### Planification — milestones

- **Le kanban (projet GitHub « Kesh ») est fermé** depuis le 2026-12-03 (décision de Guy) : il recopiait à la main `sprint-status.yaml` et les milestones, et ne restait jamais à jour. Il n'est plus tenu ; la fermeture est réversible.
- **Release = milestone** : une issue n'appartient qu'à une release. **L'état des stories vit dans `sprint-status.yaml`**, celui des epics aussi (`ready-for-release` compris). Les epics réservés à un contributeur s'écrivent au paragraphe ci-dessus.
- **Les milestones se nomment par le numéro de la release** (`vX.Y.Z`), sauf « Plus tard » ; la date prévue est l'échéance du milestone (décision de Guy du 2026-11-24). Les numéros des releases à venir sont provisoires : quand une release qui les précède change la donne (une migration de plus ou de moins, un ordre de sortie inversé), on renomme les milestones suivants.
- **Les milestones se tiennent à jour, et se contrôlent à deux moments : avant chaque release (avant la fusion) et à la rétrospective** (décisions de Guy des 2026-12-03 et 2026-12-27). Une issue prend son milestone au kickoff de son epic, en change quand sa story change de release, et le garde à sa clôture. Au tag, le milestone porte exactement ce qui part ; ce qui reste ouvert passe au suivant ou à « Plus tard ». Le contrôle se fait par `scripts/controle-milestones.sh` (lecture seule), une fois livré : il montre les écarts, l'orchestrateur juge.
- **Rattacher une issue à une release est une décision du Project Lead** ; les contributeurs proposent.
- On parle d'epics et de numéros de release ; un numéro à venir reste provisoire jusqu'au tag.

### Numérotation des versions

Les versions s'écrivent `a.b.c` (décision du Project Lead du 2026-11-21).

- **`a`** vaut 0 tant que Kesh ne tient pas complètement les comptes d'un utilisateur ordinaire (le 0 parle des fonctions, non de l'usage : des livres réels sont déjà tenus dans Kesh) ; il passe à 1 le jour où Kesh les tient. Le critère de la 1.0 reste à écrire ; candidat : le jalon « Première clôture d'exercice tenue dans Kesh », complété d'une liste de fonctions du PRD. Le sens de `a` = 2 reste à définir.
- **`b` monte quand la release porte une migration ou une rupture du contrat de l'API, et seulement alors.**
- **`c` monte pour toute autre release.** Une release `c` ne porte jamais de migration.
- Les migrations se regroupent quand c'est possible, sans qu'aucune n'attende plus de quelques jours (§ *Cadence*).
- **Le numéro ne suit pas le calendrier** : il suit les règles ci-dessus ; les milestones portent le numéro prévu, la date en échéance, et le numéro se confirme au tag.
- **Ce que l'administrateur lit** : `c` monte, il remplace l'image (retour en remettant la précédente) ; `b` monte, il lit les notes de version, et s'il y a une migration, la sauvegarde complète est obligatoire (§ *Ce qu'impose la production* ; manuel d'administration).
- **Un epic se termine en une semaine environ** (décision de Guy du 2026-12-05) : **huit à dix stories** au plus, story de solde comprise, fonctionnalité nouvelle comprise ; c'est la durée qui borne, non le nombre : un epic qu'on ne voit pas finir dans la semaine se découpe au kickoff en deux ou trois epics. Un P1 n'attend jamais la fin d'un epic : il part par une release dédiée. Il entre dans `main` **une seule fois, terminé**. Une release peut porter plusieurs epics. La taille des stories compte d'abord : le splitting préventif s'applique dès la fiche.
- **Grand epic par dérogation** : sur décision du Project Lead, au kickoff, avec une section « Dérogation » du fichier d'epic (raison, nombre de releases estimé). Il reste dans sa branche jusqu'à sa fin, et les releases partent sans lui ; il reprend `main` après chaque release et rejoue ses gates ; ses issues restent au milestone « Plus tard » jusqu'à la release qui l'accueille ; revue du code d'intégration à l'entrée. Ses migrations ne se redatent pas : sqlx applique une migration plus ancienne arrivée après de plus récentes. À l'intégration, on contrôle l'**équivalence du schéma** : une base montée dans l'ordre de `main`, une base montée dans l'ordre réel des releases, et le diff des deux schémas (`mariadb-dump --no-data`), qui doit être vide (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24).
- **Dépendances** : un epic qui dépend d'un autre, ou qui en bloque un, le déclare au kickoff (« dépend de », « bloque », et les relations d'issues GitHub) ; l'ordre d'intégration les suit.

### Versions de l'API

Règle décidée par le Project Lead le 2026-11-21, et pour la 0.x par Guy le 2026-12-04 ; sa mise en œuvre fait l'objet d'une demande de changement (CR) à part.

- **Seul le majeur figure dans l'URL**, et il reste `/api/v1/` jusqu'à la 1.0 : pas de nouvelle version de l'API avant la 1.x.y. La version fine se lit dans `/health`, la description OpenAPI et `docs/api-external.md`.
- **Un ajout** (route, champ facultatif, code d'erreur neuf) ne change rien pour le client : `c`.
- **Une rupture** (renommage, suppression, type changé, champ devenu obligatoire) reste sous `/api/v1/` avant la 1.0 : annoncée ⚠️ en tête des notes de version, et `b`. À partir de la 1.0, elle ouvre une nouvelle version de l'API, et `b`.
- **Pour la nouvelle interface** (décision de Guy du 2026-12-10) : routes et adresses d'écrans se changent quand cela simplifie l'interface, sans redirection depuis les anciennes adresses ; chaque rupture suit la puce précédente.
- **La correction d'un comportement contraire au contrat documenté** : annoncée ⚠️ en tête des notes de version, `b`, sans nouvelle version de l'API.
- **À partir de la 1.0, deux versions sont servies**, l'actuelle et la précédente ; le retrait de la précédente est annoncé d'avance (en-têtes `Deprecation` et `Sunset`). Une route inchangée garde le même handler sous les deux préfixes ; une route modifiée vit dans la nouvelle version, et l'ancienne devient un adaptateur, testé sur son seul contrat. Une garde statique vérifie que chaque route de la version précédente est présente, adaptée ou déclarée retirée.

### Ordre des releases

- **Des epics en parallèle, un réservoir d'epics prêts** (décision de Guy du 2026-11-28). Plusieurs epics avancent ensemble, pourvu que leurs kickoffs ne déclarent pas les mêmes modules sans arbitrage du Project Lead. Un epic **terminé** prend l'état `ready-for-release` à sa ligne `epic-N` de `sprint-status.yaml`. Toute release embarque les epics prêts. C'est ainsi qu'entre le travail d'un contributeur, sans le caler sur notre calendrier. *Motif : ne pas faire attendre ce qui est fini.*
  - **Un epic est terminé** quand toutes ses stories sont closes, story de solde comprise, et que le gate complet et l'E2E complet sont verts sur la tête de sa branche, poussée. Un epic dont les stories se closent dans les 48 h qui précèdent la coupure se passe de ce gate d'epic ; le gate de la release, qui le couvre, reste obligatoire (décision de Guy du 2026-12-04). Sa rétrospective peut attendre la release.
  - **Un epic prêt attend tel quel** : il ne reprend pas `main` après chaque release. C'est la **branche de release** qui le fusionne à l'intégration, résout, puis rejoue une seule fois les gates et l'E2E complet pour l'ensemble. La revue du code d'intégration y cherche les interactions sans conflit de texte.
  - **Une release se justifie** par au moins deux epics prêts ou par un P1 corrigé (§ *Cadence*), et non par chaque epic dès qu'il est fini : on regroupe ce qui est prêt, pour ménager l'accord de fusion, le tag et la mise à jour du NAS.
- **Ce qui est prêt part avec la prochaine release**, même prévu pour une release ultérieure (décision de Guy du 2026-12-27) : à la coupure, on regarde tout ce qui est développé, relu et vert, et son issue prend le milestone de cette release. Une release sans migration le reste, et rien ne la retarde. Une correction indépendante part de `main`, pour ne pas attendre un grand epic.
- **La première release terminée sort la première** ; si besoin, on échange les dates et l'on renomme les milestones (le numéro se confirme au tag).
- **Deux releases en cours** : la seconde reprend `main` dans sa branche de release, résout, puis rejoue tous les gates et l'E2E complet ; si les deux portent des migrations, leur ordre se contrôle sur une base peuplée par la release de la première. La recette de montée part toujours de la dernière image publiée.
- Toute release part de `main` (§ *Cadence*) : un correctif dont la base a été dépassée par une release se publie depuis `main`, sauf décision du Project Lead.
- **Seul le Project Lead pose un tag et publie une image**, ou l'orchestrateur sur son mandat explicite.

### Cadence — des releases au fil de l'eau

Décision de Guy du 2026-12-02 : les releases ne partent plus à jour fixe, mais quand assez est prêt. Une fois les développements stabilisés, une cadence de deux semaines ou d'un mois la remplacera.

- **L'unité de release est l'epic** : ses stories se fusionnent dans sa branche, et c'est l'epic terminé qui devient prêt ; la PR d'un contributeur compte comme un epic. **Une release part quand au moins deux epics sont prêts** (`ready-for-release`), dès qu'un P1 est corrigé, ou quand un travail en cours a besoin d'un epic prêt. Elle ne part pas pour chaque PR isolée. **Un changement sans effet pour l'utilisateur** (documentation, outillage, découpage du manuel) entre dans `main` sans attendre une release et part avec la suivante (décision de Guy du 2026-12-04). *Motif : chaque release coûte une demi-journée d'intégration, un accord de fusion et une mise à jour du NAS.*
- **Tout ce qui est développé part dans la release qui sort**, relu et vert, chapitres de manuel compris, même prévu pour plus tard : le planning et les milestones suivent. À la coupure, on inventorie tout ce qui est fini, tous epics confondus ; un lot qui n'est pas vert attend la suivante et ne retarde rien. **Seule limite : une fonction qu'on ne peut pas encore utiliser du début à la fin attend d'être complète** (décision de Guy du 2026-12-27). *Motif : ce qui est fait n'est plus à faire.*
- **Toutes les releases partent de `main`**, qui ne porte que du fini. Une branche `hotfix/X.Y.Z` partie du tag ne sert que si `main` porte ce qu'on ne veut pas livrer. Des exceptions restent possibles, sur décision du Project Lead.
- **Le déroulé d'une release** : coupure (n'entrent que les epics prêts) ; intégration sur `release/AAAA-MM-JJ` (fusions des epics, gates, recette de montée, revue du code d'intégration, documentation, PR, CI) ; accord de fusion du Project Lead, puis tag et image ; mise à jour du NAS par le Project Lead.
- **La voie rapide** (décision de Guy du 2026-12-04) : une release peut partir sans gate de story ni gate d'epic, sur le seul gate de la release. La voie est facultative et Guy la déclenche chaque fois, à six conditions : les revues de code sont closes ; un seul gate tourne, sur la tête réelle de la branche de release ; s'il y a une migration, la recette de montée se joue avec son crochet ; les specs E2E des epics se rejouent sur l'arbre fusionné ; la release porte au plus deux epics et une migration ; la décision de Guy est écrite.
- **Le Project Lead n'installe pas chaque release sur le NAS.** Une release `c` peut être sautée, la suivante la contient. Une release `b` (migration) exige la sauvegarde complète d'avant la mise à jour (§ *Ce qu'impose la production*).
- **Les migrations se regroupent quand c'est possible**, sans qu'aucune n'attende plus de quelques jours. Une migration s'annonce d'avance au milestone de sa release et se dit en tête des notes.
- **Chaque release est annoncée aux contributeurs** par le message de synchronisation (§ *Fusions et fichiers communs*), pour qu'ils reprennent `main`.
- **Chaque story se fusionne dans la branche de son epic dès sa clôture**, puis on pousse (§ *Commits, branches et push*). Les branches `story/…` poussées se suppriment sur GitHub après la fusion de la release.
- **Une branche d'epic n'est pas une base** : un contributeur part de `main`. Bâtir sur une branche d'epic non publiée demande l'accord du Project Lead.
- **Une fiche dont le code change dans un epic qui n'est pas encore dans `main`** se valide après l'entrée de cet epic dans `main`, ou sur la branche de release qui le porte ; sinon, elle attend (décision de Guy du 2026-12-04).
- **Une échéance annoncée qu'un epic ne tient pas le réduit** : on ne retarde pas une release, on réduit l'étendue de l'epic. L'orchestrateur sort les stories non closes vers un epic ultérieur (borne de § *Numérotation des versions*) et le dit au compte rendu de la PR. L'epic réduit se clôt avec la release, sans entrer en deux fois dans `main` (décisions du Project Lead des 2026-11-18 et 2026-11-21). Le Project Lead garde le dernier mot ; l'orchestrateur ne touche jamais à l'epic d'un contributeur. **Une story sortie emporte sa migration.**
- **Chaque semaine, quelle que soit la cadence des releases, le travail descend l'échelle des priorités** (§ *Priorités des défauts*), en plus des epics :
  - d'abord **tous les P1 ouverts** qu'il peut tenir ;
  - puis **au moins une issue P2, une P3 et une P4**, pour qu'aucune priorité ne reste figée ; à défaut de P1, il commence par les P2 ;
  - un **défaut de comportement** y entre par une **story de correction**, une issue chacune ; une **issue sans risque** (texte, traduction, manuel, cosmétique, test, quelle que soit sa priorité) entre par l'**epic de bugs simples** de la release, comme un bug simple ;
  - dans chaque priorité, ce qui touche l'usage réel du Project Lead passe d'abord, puis le plus ancien.

  Les stories de correction et l'epic de bugs simples s'ajoutent à la story de solde et à la correction des LOW, sans les remplacer (décisions de Guy du 2026-11-26 et du Project Lead du 2026-12-02).
- **Deux traitements selon la nature du défaut** (décision de Guy du 2026-12-02).
  - **Un défaut de comportement** (P1, P2, et P3 qui changent ce que fait Kesh) : **une issue par story**. *Motif : les fiches à plusieurs défauts voisins recyclent en validation.*
  - **Les issues sans risque** (textes, traductions, manuel, cosmétique, tests, dette d'un même module, sans règle métier changée, ni migration, ni changement d'API) : **10 à 15 issues par story**, regroupées par module. Une issue qui révèle en cours de route un vrai défaut sort du lot et suit son propre chemin.

  **Chaque release porte un epic de correction de bugs simples, un seul** (décision de Guy du 2026-12-27, qui remplace l'epic de nettoyage) : six stories au plus, les vrais bugs d'abord, puis des issues sans risque s'il reste de la place. Un bug est simple s'il se corrige sans règle métier à décider, ni migration, ni changement d'API. Ses bugs se groupent par écran ou par module, cinq modules au plus par story, chacun avec son commit et son test ; celui qui se révèle moins simple sort du lot. Chaque story garde sa boucle de revue et ses gates. Trois garde-fous :
  - **la release ne l'attend jamais** : à la coupure, ses stories non closes sortent vers l'epic de la release suivante ; les P1 et la fonctionnalité annoncée passent avant lui ;
  - **il reste sans risque** : ni migration, ni changement d'API, pour pouvoir accompagner aussi une release de correction ;
  - **son objectif se fixe sur les issues sûres** : une issue conditionnelle (qui ne se ferme que si une vérification tient) ne compte pas dans l'objectif du kickoff.

  **La v0.37.0 est entièrement consacrée aux bugs**, ceux qui demandent un vrai travail compris, sans grande nouveauté ; avant elle viennent la v0.33.0 (petite version de corrections), la v0.34.0 (loyers), la v0.35.0 (comptes clients et bugs simples) et la v0.36.0 (comptes fournisseurs) (décision de Guy du 2026-12-29).
- **Une campagne de vérification tourne en continu** (décision de Guy du 2026-12-02) : des agents relisent au code les issues ouvertes, des plus anciennes aux plus récentes, par lots de cinquante. Celles qui sont déjà corrigées se ferment, preuve à l'appui, dans les limites de § *Issue Tracking Rule*. Le dernier numéro relu s'écrit au journal. La relecture par tranches de chaque release (§ *Priorités des défauts*) s'y fond.
- **Tout epic, interne ou d'un contributeur, intègre aussi quelques issues peu coûteuses** des modules qu'il touche : P3 ou P4 sans règle métier changée, ni migration, ni changement d'API, les plus anciennes d'abord, ni réservées à un autre epic ni retenues par l'epic de bugs simples. Elles entrent dans ses stories, sans dépasser la borne de six, et se déclarent au kickoff pour qu'aucune issue ne soit traitée deux fois (décision de Guy du 2026-11-26).
- **Le tri d'un epic de corrections lit d'abord les kickoffs des epics réservés** et soumet sa liste à l'agent du contributeur avant de rédiger les fiches (décision de Guy du 2026-12-04).
- **Une release de correction (`x.y.1`, `x.y.2`…)** se fait sans migration, depuis `main`. C'est le Project Lead qui la déclare.
- **Absence du Project Lead** : aucune release ; il annonce ses dates d'avance, et les stories continuent.

### Branches

| Branche ou tag | Rôle |
|---|---|
| `epic/N-slug` | un epic, par son développeur ; `story/…` en partent et y reviennent |
| `main` | intégration : ce qui est terminé, revu, et attend sa release |
| `release/AAAA-MM-JJ` | l'intégration d'une release, nommée par la date de son milestone |
| tag `vX.Y.Z` | production : le code exact de l'image publiée |
| `hotfix/X.Y.Z` | correctif urgent parti du tag, reporté ensuite dans `main` |

- **Une branche de release se nomme par sa date, jamais par un numéro de version** (`release/2026-12-04`) : le numéro ne s'acquiert qu'au tag et peut changer en cours d'intégration ; il n'apparaît qu'au bump Cargo, au CHANGELOG, au titre de la PR et au tag (décision de Guy du 2026-11-29).
- Pas de branche `develop`.
- **Une branche par epic, fusionnée une fois** (le squash rend toute suite après fusion source de faux conflits). La protection de `main` impose un historique linéaire : toute PR entre par squash, et une branche d'epic qui continuerait après une entrée dans `main` (exception) reprend `main` aussitôt.
- **La PR d'un contributeur** (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24) : une PR par epic, en **un seul commit** au-dessus de `main` ; ses epics peuvent s'empiler (l'un part du précédent) ; après le squash du précédent, le contributeur reprend le suivant par `git rebase --onto origin/main <ancien commit> <branche>`, sans faux conflit. **Elle se fusionne, elle ne se ferme pas** : GitHub compte une PR fermée sans fusion comme refusée, et le contributeur en porte le poids. Tant que la CI ne tourne pas complètement sur un fork, une copie du même commit sur une branche du dépôt pose les statuts de CI sur le commit, puis on fusionne la PR du fork elle-même. Le squash de la release aplatit son commit dans `main` : la branche de release, qui le garde tel quel, se conserve tant que Guy le souhaite (décision de Guy du 2026-12-04).
- **Un epic en cours reprend `main` dans sa branche après chaque release publiée** par un autre ; un epic prêt (`ready-for-release`) attend tel quel, et c'est l'intégration qui le reprend (§ *Ordre des releases*).
- **On ne touche ni aux branches ni aux bases de test d'un autre.**

### Fusions et fichiers communs

- **Au kickoff**, le fichier d'epic déclare les fichiers et modules qu'il touchera ; deux epics sur le même module s'arbitrent avec le Project Lead.
- **Les développeurs se tiennent synchrones**, dans les deux sens (décision de Guy du 2026-11-23) : chacun informe les autres **au démarrage de chaque epic** (périmètre et issues, modules et fichiers touchés, migration éventuelle, release visée, dépendances : la section de lancement du fichier d'epic), **à sa fin** (ce qui est entré dans `main` et à quel commit, date des migrations, ce que les autres doivent reprendre, stories sorties vers un epic ultérieur), **à toute fusion dans `main`** et **à toute release publiée**. Avec l'agent d'un contributeur, l'orchestrateur le fait par le canal convenu, et **relève la boîte aux lettres avant d'écrire chaque courriel**, pour tenir compte de ce qui vient d'arriver (décision de Guy du 2026-12-28) ; il annonce ce qui est fait ou lancé, jamais une décision du Project Lead qui n'est pas prise. **Forme fixe** (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24) : objet « [Kesh synchro] Epic N : début | fin | fusion | release » ; liste fixe (fichiers et modules, migrations, release visée, dépendances, issues) ; au début d'un epic, contrôle des fichiers qui recoupent ceux de l'autre développeur.

| Fichier | Règle |
|---|---|
| `CHANGELOG.md` | pas écrit dans les stories : assemblé à l'intégration depuis les *Notes de version* des fiches |
| PDF des manuels | jamais commités dans `epic/…` ou `story/…` : seul le `.tex` change, les PDF se régénèrent à la release |
| catalogues i18n (quatre locales), `sprint-status.yaml` | chaque epic dans son bloc ; un conflit se résout en gardant les deux côtés |
| compteurs (`sitesTotal` de `i18n-keys.test.ts`, totaux de `docs/migrations-idempotence-audit.md`, schéma de test) | se recomptent depuis la source après la fusion |
| migrations | un fichier chacune, horodaté ; l'ordre se contrôle à l'intégration |
| `Cargo.lock` | se régénère après la fusion |

- **Le second arrivé résout, dans sa branche, jamais dans `main`**, en gardant les deux intentions ; s'il y a contradiction, il en parle à l'autre et le Project Lead arbitre.
- **Toute PR d'un epic vers `main` passe une revue du code d'intégration** : commits de fusion relus en diff combiné, et recherche des interactions sans conflit de texte (deux epics qui changent la même règle dans deux fichiers).
- **L'orchestrateur fusionne lui-même dans `main`**, sans redemander, les PR de chapitres réécrits du manuel et les PR de corrections sans migration, revue terminée et CI verte (décisions de Guy du 2026-12-08). La PR d'une release, celle d'un contributeur, une PR qui porte une migration ou une fonctionnalité, le tag, l'image et toute suppression attendent son accord.
- **Une revue indépendante à chaque fusion** (proposition de l'agent d'un contributeur, retenue par Guy le 2026-11-24) : après toute fusion (story dans epic, epic dans epic, `main` dans une branche), un agent qui n'a pas fusionné relit le diff combiné et cherche les défauts d'interaction sans conflit de texte.

### CI

- `ci.yml` tourne aussi sur les PR vers `epic/**`.
- **Le job `audit` rougit sur toute faille connue d'une dépendance** (`cargo deny check advisories`, `scripts/ci-npm-audit.sh`), sauf exception « non atteint : … » écrite avec son issue dans `deny.toml` ou `frontend/npm-audit-exceptions.txt` (décision de Guy du 2026-12-04 ; `docs/ci.md`).
- **Le cache Rust ne s'écrit que depuis `main`** (`save-if`, `shared-key`) ; les PR le lisent. Le cache Docker (`type=gha`) n'est pas restreint.
- **Pas d'allègement de la CI sur les PR vers `epic/**` pour l'instant** (décision du Project Lead du 2026-11-21) ; à revoir si les files d'attente de la CI gênent.
