# Story 111-3-e2e-pool-timed-out : enquête sur les « pool timed out » en cascade de l'E2E complet

Status: ready-for-dev

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, sans développement. Code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0) ; journaux lus sous `kesh-gate-logs/idefix/`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-111-corrections-bugs.md`. Branche de développement prévue : `story/111-3-e2e-pool-timed-out`, partie de `main` après l'entrée de la 0.28.0. Issue : **#1666** (P2, `bug`, `technical-debt`), avec l'enquête de l'agent du contributeur en commentaire (2026-12-14). Voisines : **#2006** (P3 → reclassement P2 proposé au Project Lead : `span.enter()` tenu à travers des `.await`, panique de `tracing-subscriber` en E2E) et **#1021** (KF-059, P3 : verrou tenu deux minutes après `export-global.spec.ts`). **Story d'enquête** : sans migration, aucun comportement de production changé avant que la cause soit établie.*

## Story

En tant que mainteneur, je veux **nommer** ce qui garde ou affame les connexions du pool dans l'E2E complet (et, si c'est le même mécanisme, en production), afin que le gate complet redevienne fiable — ou, si la cause ne s'établit pas, que l'enquête se clôture par un rapport qui dit ce qui est écarté, ce qui reste, et comment le revoir.

## Règle de la fiche

**Aucune hypothèse ci-dessous n'est établie.** Chacune a un site au code, une mesure qui la confirme et une mesure qui l'écarte. Le développement lance les mesures dans l'ordre du § 3 et n'écrit une correction que pour une cause **mesurée** ; il ne code pas une hypothèse parce qu'elle est plausible.

## 1. Ce qui se lit (faits, pas causes)

**Le pool.** `main.rs:111-114` : `MySqlPoolOptions` avec `.max_connections(5)` et `.acquire_timeout(config.db_connect_timeout)` ; **ni `idle_timeout` ni `max_lifetime` posés** (valeurs par défaut de sqlx, que l'enquête du contributeur cite à 10 min et 30 min pour sqlx-core 0.8.6 : **non relues ici**, à vérifier dans la source de la dépendance au développement). `db_connect_timeout` = 10 s, codé en dur (`config.rs:709`). Le pool de l'API passe par `avec_remise_a_zero_de_session` (`kesh-db/src/pool.rs:77-85`) : à chaque restitution, `DO RELEASE_ALL_LOCKS()` puis `SET SESSION foreign_key_checks = 1`, la connexion ne retournant au pool qu'après.

**Le harnais.** `frontend/playwright.config.ts:53` : `workers: 1`, une base partagée. Chaque spec appelle `seedTestState` (`tests/e2e/helpers/test-state.ts:79`), qui frappe la route de test `seed_handler` (`routes/test_endpoints.rs:172`) ; celle-ci appelle `truncate_all` (`kesh-db/src/test_fixtures.rs:492-523`) : **une** connexion prise par `pool.acquire()` (`:493`), `SET FOREIGN_KEY_CHECKS = 0`, un `TRUNCATE TABLE` par table de `TABLES_TO_TRUNCATE`, puis rétablissement. `reset_handler` (`test_endpoints.rs:324`) en fait autant.

**Ce que disent les journaux** (`kesh-gate-logs/idefix/`, `backend-e2e.log` et `e2e.log` de chaque run « tout » ou « e2e » ; comptes recomptés par `grep -c "pool timed out"`) :

| Run (dossier) | « pool timed out » (backend) | Premiers échecs hors KF-029 (e2e.log) | Bilan Playwright |
|---|---|---|---|
| `20261211-205919-story_100-1-…-tout` | 76 | `paypal-import.spec.ts:190` (n° 452), puis `project-reassignment.spec.ts:298` | 616 passés |
| `20261212-162745-fix_1847-nom-sauvegarde-tout` | 76 | `paypal-import.spec.ts:190` (n° 446), puis `project-reassignment:298` | 593 passés, 17 non lancés |
| `20261213-231210-fix_2082-modele-rappel-409-tout` | 108 | `onboarding-fin.spec.ts:99` (n° 400), `seedTestState(fresh)` en 500 | 382 passés, 230 non lancés |
| `20261214-063543-story_72-1-fiche-compte-client-tout` | 76 | `fx-entries.spec.ts:457` (n° 227, 30 s), puis `paypal-import:190` | 591 passés, 18 non lancés |
| `20261215-223148-epic_101-corrections-0270-tout` | 114 | `onboarding-fin.spec.ts:99` (n° 442) | 423 passés, 267 non lancés |
| `20261218-170357-story_108-5-…-fronte2e` | 117 | `paypal-import:190` (n° 523), puis `project-reassignment:298` | 605 passés, 133 non lancés |

À lire de ces lignes, **et seulement de celles-ci** :
- Le premier échec n'est pas au hasard : `paypal-import.spec.ts:190` (« import par l'écran, compte rendu », échec en ~7 s, `paypal-import-report` jamais visible) ouvre la cascade dans quatre runs sur six ; `onboarding-fin.spec.ts:99` (« finalisation retenue, interrompue, puis Réessayer ») dans deux ; `fx-entries.spec.ts:457` une fois. La numérotation varie avec les specs de la branche, la **spec déclenchante** non.
- Deux formes du message coexistent : `sqlx: pool timed out…` (ERROR, route de production : premières lignes de `fix_1847` à 17:49:04, soit environ 11 s après un `login success`, d'où l'`acquire_timeout` de 10 s) et `test_fixtures truncate_all: … pool timed out` (ERROR, `fix_2082` ligne 1338 ; `epic_101` ligne 1498). Dans le second cas c'est **l'`acquire()` de `truncate_all` (`:493`) qui échoue** : le pool était déjà vide quand la route de remise à zéro est arrivée. La remise à zéro est donc une **victime**, non la source, du moins pour ces runs.
- Les 76 messages de trois runs ne sont pas un total au hasard : même nombre dans `story_100-1`, `fix_1847` et `story_72-1` (à rapprocher du constat suivant ; **ne prouve rien seul**).
- À l'issue #1666 : cascade au test 299 (`mode-expert.spec.ts:26`), 87 messages, 75 échecs ; second passage sur base neuve vert (534 passés). Le commentaire du contributeur (commit `4420890a6`, sa branche) : rejeu au même commit vert (738 passés, 0 `pool timed out`) ; `information_schema.processlist` relevé toutes les 5 s : **deux connexions du pool en `Sleep` pendant 61 et 50 minutes**, sans transaction ouverte — plus que `idle_timeout`/`max_lifetime`, donc **empruntées et jamais rendues**. Ce relevé n'est pas dans le dépôt (« sur demande chez le contributeur ») : **à demander** (tâche 0).
- Les runs ne sont **pas déterministes** : mêmes specs, ordre identique, une fois cascade, une fois non (#1666, contributeur). La cause dépend d'un état du backend ou du poste, non du seul code de la spec.

## 2. Hypothèses (aucune établie)

**H1 — une connexion empruntée jamais rendue, par une tâche détachée.** *(l'hypothèse du contributeur)* Sites candidats, tous les `tokio::spawn` qui touchent la base : `routes/auth.rs:1200` (`forgot_password`, `process_forgot_password_request`), `provider_download.rs:770-771` (`spawn_job`, tâche imbriquée), `exchange_rates/mod.rs:327` et `:381`, `auto_backup.rs:833-844`, `routes/exchange_rates.rs:260` (cours de change), `routes/backup_schedule.rs:160`, `routes/admin.rs:281`, `routes/email_test.rs:286`, `mcp/repartiteur.rs:307` et `:551`. **Autre forme de lancement**, hors `tokio::spawn` : `provider_download.rs:447-454` (`JoinSet::spawn`, `set.join_next()` attendu dans la même fonction : tâches **attendues**, non détachées, et abandonnées avec le `JoinSet` si la future est lâchée ; candidat de rang faible, à lire quand même au développement). L'inventaire part du **symptôme** (une tâche lancée qui tient une connexion), non d'une forme de code : relever aussi `spawn_blocking`, `JoinSet` et `spawn_local` (`git grep -nE "JoinSet|spawn_blocking|spawn_local|\.spawn\("`). La spec déclenchante `paypal-import:190` pose une question à part : l'import par l'écran passe par `routes/provider_imports.rs` (`begin()` `:523` et `:637`, `with_account_locks` `:528`, « connexion dédiée » en tête de fichier `:13`) — **sans `tokio::spawn` dans ce fichier** (`grep -n spawn` vide) : si H1 est la cause, l'emprunteur n'est pas là mais dans une tâche lancée plus tôt.
  - *Confirme* : journal `RUST_LOG=sqlx::pool=debug` (ou compteur posé à l'acquisition et au retour, voir tâche 3) montrant une connexion acquise dont le retour ne vient jamais ; `processlist` à 5 s avec des `Sleep` plus longs que 30 min ; `SELECT … FROM information_schema.innodb_trx` vide pour ces sessions.
  - *Écarte* : sur un run en cascade, `pool.size()` revient à `num_idle()` = 5 entre deux specs (toutes les connexions rendues), ou aucune session `Sleep` plus vieille que `max_lifetime`.

**H2 — le pool de 5 suffit à peine à une route qui en prend deux.** Sites : saisie d'un relevé (`GET_LOCK` plus transaction, `kesh-reconciliation/src/mutex.rs:76-92`, verrou 5 s `routes/reconciliation.rs:100`) ; import du dossier de dépôt (`inbox_import.rs:296` — connexion de verrou dédiée **fermée à sa restitution** — puis `pool.begin()` `:758-763`, dont le commentaire dit que « le pool est à 5 connexions ») ; import d'un prestataire (`provider_imports.rs:523-528`). Avec des requêtes concurrentes (la page émet plusieurs appels, plus les tâches de fond), quatre connexions occupées par des tâches lentes empêchent toute route à deux connexions d'aboutir : verrou mutuel d'allocation, sans fuite.
  - *Confirme* : au moment du premier `pool timed out`, `num_idle() = 0` et `size() = 5` avec cinq emprunteurs **identifiés** et vivants, dont au moins un qui attend une seconde connexion. Rejouer avec `KESH_DB_MAX_CONNECTIONS` (variable à créer pour la mesure, ou `max_connections(10)` temporaire) : la cascade disparaît.
  - *Écarte* : la cascade subsiste avec 10 ou 20 connexions (cela renvoie à H1), ou le premier timeout survient avec des connexions libres.

**H3 — le crochet `after_release` retient la connexion.** `pool.rs:77-85` exécute deux instructions avant de rendre la connexion au pool, et une connexion « en cours de restitution » ne compte plus comme libre. #1021 (KF-059) relève dans `backend-e2e-r1.log` de la 34-2 (journal chez le contributeur ou archivé, **non relu ici**) un `DO RELEASE_ALL_LOCKS()` qui attend 61,6 s, après `TRUNCATE TABLE credit_note_lines` en attente de 30,2 s (×3) et un `1205 Lock wait timeout exceeded` : un verrou de métadonnées tenu par une transaction que personne n'a identifiée.
  - *Confirme* : un chronométrage du crochet (durée par restitution, journalisée au-delà d'une seconde) montre des restitutions de plusieurs secondes juste avant la cascade ; la corrélation avec `information_schema.metadata_lock_info` (si le plugin est chargé) ou `SHOW ENGINE INNODB STATUS` nomme le détenteur.
  - *Écarte* : toutes les restitutions durent quelques millisecondes pendant la cascade.

**H4 — une transaction ou un verrou de métadonnées tenu bloque `TRUNCATE` de la remise à zéro, qui garde sa connexion.** Site : `truncate_all` tient **une** connexion pendant toute la série de `TRUNCATE` (`test_fixtures.rs:496-515`) ; un `TRUNCATE` attend le verrou exclusif de métadonnées tant qu'une transaction a touché la table (`FOR UPDATE` sur `companies` attendu 30,1 s dans #1021). Pendant ce temps, chaque `seedTestState` suivant (le test attend, le suivant ne part pas : `workers: 1`) ne prend pas de connexion de plus — **donc H4 seule n'épuise pas le pool** ; elle l'épuise **avec** un détenteur qui ne rend pas (H1), ou avec les requêtes de la page en cours d'abandon. À mesurer comme **amplificateur**, non comme origine.
  - *Confirme* : `SHOW FULL PROCESSLIST` pendant un `truncate_all` lent : un `TRUNCATE` en « Waiting for table metadata lock » et la session qui le bloque (jointure `information_schema.innodb_trx`).
  - *Écarte* : aucun `TRUNCATE` ne dépasse la seconde en dehors de #1021.

**H5 — des requêtes abandonnées par le client (E2E) laissent des futures tenant une connexion.** Les specs `paypal-import:190` et `onboarding-fin:99` (« interrompue ») font fermer ou changer de page pendant un appel : Axum abandonne la future du gestionnaire (la doc de `pool.rs:55-76` décrit le cas pour `GET_LOCK`). Une future abandonnée libère normalement sa connexion (`Drop` de `PoolConnection`) ; **sauf** là où l'on a pris la connexion hors de ce mécanisme (`detach`, `into_inner`, `mem::forget`) : `grep -rn "mem::forget\|ManuallyDrop\|detach()" crates/kesh-api/src crates/kesh-db/src` ne rend **aucun site** (relevé fait ; le grep `into_inner` ne rend que des tampons mémoire). H5 reste donc possible seulement par une future abandonnée **pendant** `after_release` (H3) ou pendant un `TRUNCATE`.
  - *Confirme/écarte* : rejouer `paypal-import.spec.ts` et `onboarding-fin.spec.ts` **seuls** contre un backend neuf, puis précédés de leurs 5 à 10 specs voisines, `processlist` toutes les secondes : la spec seule ne met rien en défaut ⇒ l'état vient d'avant (H1) ; la spec seule suffit ⇒ H5 ou H2 sur cette route.

**H6 — l'environnement du poste (deux gates qui se chevauchent).** Le contributeur écrit que les effondrements arrivent « quand deux gates se chevauchent sur le serveur d'exécution » (CLAUDE.md : une seule base de gate par place, redémarrage obligatoire avant chaque gate complet). Une MariaDB lente ou partagée allonge chaque instruction, donc le temps d'emprunt, et fait franchir le seuil de H2 sans fuite.
  - *Confirme* : même run rejoué seul sur la machine, mesure `Threads_connected` et la latence moyenne d'une instruction (`Slow_queries`, `Uptime`) ; cascade corrélée à la charge.
  - *Écarte* : cascade reproduite sur un poste isolé, base neuve.

## 3. Plan de mesure (ordre)

0. **Récupérer le relevé** du contributeur (`processlist`, `innodb_trx`, `RUST_LOG=sqlx::pool::acquire=debug` s'il en a) : un message à son agent par le canal convenu, l'orchestrateur le fait ; la fiche n'attend pas la réponse pour poser les tâches 1 à 3.
1. **Instrumenter, hors production** : un fichier de journal d'E2E (`kesh-gate-logs/e111/`), sans changer le code de production : relevé `information_schema.processlist` et `innodb_trx` toutes les secondes (script du gate, côté serveur d'exécution), `RUST_LOG=sqlx=debug,sqlx::pool=debug` sur le backend de test, la sortie jointe à l'`e2e.log`.
2. **Reproduire** : rejeu de la suite complète au même commit, base neuve, **trois passages** au moins (le premier est celui qui, selon #1666, échoue). Consigner pour chaque passage : cascade oui/non, spec déclenchante, `size/idle` au premier timeout.
3. **Si la cascade apparaît, nommer l'emprunteur** : cinq connexions du pool vues au `processlist` au premier timeout ; pour chacune, requête en cours (`INFO`), `TIME`, et la route ou la tâche qui l'a ouverte (corrélation par horodatage avec `RUST_LOG`). Un compteur temporaire (non commité en production ; ou commit **d'enquête** isolé, marqué comme tel) à l'acquisition et au retour peut aider : à écrire seulement si le journal de `sqlx::pool` ne suffit pas.
4. **Bisecter H2** : même suite avec `max_connections(10)` (temporaire) ; cascade disparue ⇒ H2 (ou H1 retardée) ; subsistante ⇒ H1/H3/H4.
5. **Bisecter la spec** (H5) : `paypal-import.spec.ts` et `onboarding-fin.spec.ts` seuls, puis avec leurs voisines.
6. **Écrire le rapport** (§ 4) quand une cause est nommée, ou à l'épuisement du plan.

## 4. Issues de la story (deux sorties, décidées par les mesures)

- **Sortie A — cause établie.** Le correctif se fait dans la story, sous la forme de son remède (rendre la connexion : `Drop` garanti ou emprunt borné dans la tâche détachée ; ou pool dimensionné et `KESH_DB_MAX_CONNECTIONS` réglable, **question de produit, voir § Questions**). **Un test de régression** prouve le remède (compteur de connexions rendues après l'appel fautif, sur la route ou la tâche nommée). Si le remède touche du code de production sur plusieurs modules : règle de splitting, la story se scinde (`111-3b`), la fiche d'enquête se clôt par son rapport.
- **Sortie B — cause non établie.** La story **se clôt par un rapport** (`kesh-gate-logs/e111/rapport-1666.md`, résumé reporté en commentaire de #1666 par l'orchestrateur) : chaque hypothèse avec le résultat de sa mesure (écartée, confirmée, non tranchée), le nombre de passages joués, la **veille laissée en place** (journal `sqlx::pool`, relevé `processlist` conservés dans le script du gate, activables par une variable) et la **condition de rouverture** (prochaine cascade : relever `processlist` au premier `pool timed out`). L'issue **reste ouverte**, #1666 avec le rapport ; elle ne se ferme pas « faute de preuve ». Les issues voisines (#2006, #1021) reçoivent le renvoi.

## Critères d'acceptation

- **AC1** — Le rapport (sortie A ou B) existe, chiffré : au moins **trois passages** complets de l'E2E, base neuve, avec pour chacun cascade oui/non et, le cas échéant, spec déclenchante et état du pool.
- **AC2** — Chacune des hypothèses H1 à H6 porte au rapport son résultat (confirmée, écartée, non tranchée) **avec la mesure qui l'a produit** ; aucune n'est déclarée établie sans mesure de confirmation **et** sans la mesure d'écartement de la plus proche rivale.
- **AC3** — Sortie A : l'emprunteur est nommé au fichier et à la ligne ; un test rouge puis vert prouve le remède ; l'E2E complet rejoué sans cascade, trois passages consécutifs.
- **AC4** — Sortie B : la veille (journal du pool, relevé `processlist`) est **commitée dans le dépôt**, sous `scripts/` (outillage du gate), pas dans le code de production, ou derrière une variable désactivée par défaut et décrite dans `docs/testing.md` § *Les échecs attendus* ; #1666 reste ouverte avec le rapport en commentaire.
- **AC5** — `docs/testing.md` dit, pour un cas de cascade : comment la reconnaître (premier échec, deux formes du message), quoi relever (`processlist`), et que **la fusion attend un rejeu isolé** (règle « un échec ne devient attendu que prouvé ») ; la liste des échecs attendus ne grossit pas de `paypal-import:190` ni d'`onboarding-fin:99` sans preuve.
- **AC6** — Aucune donnée réelle ni IBAN dans les rapports (relevés de base de test seulement).

## Tâches

1. Demander au contributeur son relevé (§ 3, 0) — orchestrateur ; consigner la réponse.
2. Script de relevé (`processlist`, `innodb_trx`, `Threads_connected`) lancé avec l'E2E, sous `scripts/` (sortie B : la veille doit être commitée, AC4) ; les **relevés** produits vont à `kesh-gate-logs/e111/` (hors dépôt) ; **sans toucher au code de production** ; testé sur un passage court.
3. Trois passages complets, base neuve (rappel : `docker compose` depuis le dépôt principal ; place de gate dédiée ; une seule exécution lourde à la fois, verrou `.gate.lock`). Consigner.
4. Relire dans la source de la dépendance (sqlx-core de `Cargo.lock`) les valeurs par défaut d'`idle_timeout` et de `max_lifetime` et le comportement d'`after_release` à l'abandon d'une future (pas pris pour acquis ici).
5. Bisections H2 (pool à 10) et H5 (specs seules/voisines).
6. Rapport (sortie A ou B) ; si A : test de régression d'abord, remède, gate complet, **E2E complet trois fois**.
7. **Manuel** : voir ci-dessous.
8. Reporter dans `docs/testing.md` ce qui est établi.

## Mutations (production, **sortie A seulement**)

- **M1** — défaire le remède (ré-introduire l'emprunt non rendu sur la route ou la tâche nommée) : le test de régression rougit.
- **M2** — remettre `max_connections(5)` après un remède par dimensionnement : le test de charge (N requêtes à deux connexions simultanées) rougit.
Sortie B : aucun code de production, aucune mutation.

## Modules touchés

Enquête : outillage du gate et `docs/testing.md`, aucun module de production. Sortie A : probablement `kesh-api` (une tâche ou une route) et peut-être `kesh-db` (`pool.rs`, `test_fixtures.rs`) ; **deux crates au plus**, sous la règle de splitting. Pas de frontend sauf si la spec déclenchante est en cause (`frontend/tests/e2e/`).

## Manuel

**Aucune règle visible de l'utilisateur** pour la sortie B (outillage de test). Pour la sortie A : si la taille du pool devient réglable (`KESH_DB_MAX_CONNECTIONS`), la variable s'écrit au **manuel d'administration** (`docs/manual/fr/chapitres/administration/`, chapitre de configuration, une ligne : nom, valeur par défaut, borne, effet : « trop de connexions simultanées demandées → refus après 10 s, voir les journaux ») ; le symptôme de production (« la base est indisponible » après des jours d'usage) s'écrit au chapitre de dépannage, **une fois**. Tâche reportée à la décision de § Questions.

## Notes de version (pour le CHANGELOG)

- Sortie A : à écrire **selon la cause établie**, sans affirmer de symptôme en production : la fiche ne relève de cascade qu'en E2E (aucun constat en production n'y figure) ; un symptôme de production ne s'écrit que s'il est établi par la mesure. Sortie B : aucune note.

## Angles morts assumés

- **Non-déterminisme** : une cascade qui ne se reproduit pas en trois passages ne prouve pas son absence ; le rapport l'écrit.
- Les `tokio::spawn` listés ne sont qu'un **inventaire de candidats** (H1), issu de `grep -rn "tokio::spawn" crates/kesh-api/src` ; aucun n'est déclaré fautif. Les emprunts **sans** `spawn` (route attendue qui tient deux connexions) sont H2.
- #2006 (panique de `tracing-subscriber`) peut produire des connexions qui se coupent (`socket hang up`) : si une panique de tâche laisse une connexion non rendue, les deux se confondraient. À vérifier en tâche 5 : cascade dans un run **sans** panique du journal.

## Questions pour Guy

1. **Rendre la taille du pool réglable (`KESH_DB_MAX_CONNECTIONS`, aujourd'hui `5` en dur, `main.rs:112`)** et décider d'une valeur par défaut (la production tient 5 depuis des mois, selon l'usage connu) : produit/administration. **Recommandation** : l'ajouter **seulement** si l'enquête confirme H2 ; pas avant (une variable de plus au manuel pour une cause non établie).
2. **Reclasser #2006 en P2** (proposition en attente au Project Lead, voir son commentaire du 2026-12-20) : hors périmètre de cette fiche, **recommandation** : oui, c'est une intermittence réelle des exports.
3. **Fermeture sur rapport** : si la sortie B est atteinte, accepte-t-on de laisser #1666 ouverte avec le rapport (plutôt que de la fermer) ? **Recommandation** : laisser ouverte, étiquette `needs-info`/`technical-debt` conservée, milestone « Plus tard ».

## Dépendances

Dépend de la 0.28.0 dans `main`. **Epic 112** : 112-4 (specs E2E) recoupe cette fiche par `frontend/tests/e2e/` ; le second arrivé résout. Les gates de l'Epic 111 tournent sur la même place : la story d'enquête **prend le verrou `.gate.lock`** pour ses trois passages.

## Change Log

*(à tenir par le développement et les passes de revue)*

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW (V1-111-3-1 à V1-111-3-3) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `provider_download.rs:447-454` (`JoinSet::spawn`, `join_next` attendu, relu). Corrigé : site `JoinSet` ajouté à l'inventaire H1 (statut attendue) avec l'inventaire reparti du symptôme ; T2 et AC4 d'accord (veille sous `scripts/`, relevés hors dépôt) ; note de version de la sortie A sans symptôme de production affirmé.
- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche.** **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding au-dessus de LOW). Statut : ready-for-dev.
- **2026-12-21 — Tâche 1 (orchestrateur)** : relevé demandé à l'agent du contributeur par courriel (2026-12-21 vers 3 h) ; réponse à consigner ici. Le développement de la story attend une voie libre du serveur d'exécution (trois E2E complets, base neuve) : il se joue là, non sur la station.
- **2026-12-21 — Réponse du contributeur (tâche 1)** : un relevé, E2E complet fr_CH du 14.12 (branche de son Epic 84, base de main v0.26.x, tmpfs, deux gates lourds possibles en parallèle sur sa station). 81 lignes « pool timed out while waiting for an open connection », la première onze secondes après un login réussi, puis par paquets ; ni `sqlx::pool=debug`, ni processlist. **Premiers rouges : `mode-expert.spec.ts:26` et `:41`, `onboarding-path-b.spec.ts:65` et `:92`, `onboarding.spec.ts:57` — cinq des sept échecs « attendus » de KF-029 (#97)**, qui passaient rejoués isolés. Hypothèse neuve à mettre à l'épreuve dans le plan de mesure : une partie de KF-029 serait la même cascade de pool (consigner, pour chaque passage, si les échecs KF-029 coïncident avec le premier timeout). Le contributeur relèvera son prochain E2E complet avec `RUST_LOG=sqlx::pool=debug` et processlist.
