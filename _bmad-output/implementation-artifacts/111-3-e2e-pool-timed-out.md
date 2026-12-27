# Story 111-3-e2e-pool-timed-out : enquête sur les « pool timed out » en cascade de l'E2E complet

Status: done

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

- **2026-12-22 — Revue P1 (Opus) : 0/0/4/5, remédiée** : R1 (`RUST_LOG=info,sqlx::pool=debug`), R2 (doc sans script ni recette hors dépôt), R3 (`DB` et `HOST` dans `processlist`), R4 (test des vraies commandes `docker`/`mariadb`, mutations prouvées), R5 à R9 en un lot (`timeout` et message, phrase de garantie, en-tête du script et `--connect-timeout=5`, `in-progress` annoté, H4 « non observée »). Statut : review.
- **2026-12-22 — Revue P2 (Sonnet) : 0/0/2/4, remédiée** : R2-1 (fiche alignée sur le script et la doc : SIGTERM seul garanti, 11 cas, compte root non en lecture seule, `VEILLE=1`/`RUST_LOG_E2E` = outillage du serveur hors dépôt) ; R2-2 (chaque appel client sous `timeout 10`, borne `KESH_VEILLE_BORNE` pour le test ; cas 9 : client qui dort 30 s, ERREUR consignée, arrêt en moins de 3 s ; mutation = retrait du `timeout` : 5 vérifications rougissent, restauré) ; LOW en un lot : `docker exec` sans `-i`, en-tête du test, cas 4/5 (chemin ERREUR sans secret), cas 8 indépendant, doc `testing.md` sur l'enquête. Statut : review.
- **2026-12-22 — Trois passages joués (orchestrateur) ; sortie B retenue.** Voir Dev Agent Record § Trois passages. Statut : review.

## Dev Agent Record

*Développement du 2026-12-22 (Sonnet 5.5). Statut alors `in-progress` (aujourd'hui `review`) : les trois passages (tâche 3) et les bisections (tâche 5) se jouent sur le serveur d'exécution, hors de cette session ; recette : `kesh-gate-logs/e111/111-3-passages.md`. Aucun code de production touché.*

### Étape 0.2 — prémisses relues contre l'arbre fusionné (`0a7c2e470`)

`main.rs:112` `.max_connections(5)` et `:113` `.acquire_timeout(config.db_connect_timeout)` ; `config.rs:709` `Duration::from_secs(10)` ; `kesh-db/src/pool.rs` : `after_release` posé par `avec_remise_a_zero_de_session` (`DO RELEASE_ALL_LOCKS()` puis `SET SESSION foreign_key_checks = 1`, rend `Ok(true)`) ; `test_fixtures.rs:492-493` `truncate_all`, `pool.acquire()` ; `provider_download.rs:447` `JoinSet::new()`, `:456` `join_next().await`, `:770-771` `spawn` imbriqué ; `playwright.config.ts:53` `workers: 1`. **Rien n'a bougé** qui change la fiche. Un fait de plus, lu au code : `auto_backup.rs:62` `CADENCE = 5 min`, tâche lancée en `tokio::spawn` (`:833`, tour dans un `spawn` interne `:844`) : déjà dans l'inventaire H1 (`auto_backup.rs:833-844`), sa cadence compte dans l'analyse des pièces ci-dessous.

### Tâche 4 — sqlx-core 0.8.6 (`Cargo.lock`), source `~/.cargo/registry/src/index.crates.io-*/sqlx-core-0.8.6/src/pool/`

- **Valeurs par défaut** : `options.rs:161` `idle_timeout: Some(Duration::from_secs(10 * 60))`, `:162` `max_lifetime: Some(Duration::from_secs(30 * 60))` (le contributeur avait raison : 10 min et 30 min) ; `:160` `acquire_timeout` par défaut 30 s (Kesh le ramène à 10 s) ; `:148` `after_release: None`.
- **Ces délais ne touchent que les connexions libres** : le nettoyeur (`inner.rs:~508-552`, `spawn_maintenance_tasks`) n'itère que sur `pool.num_idle()` et `pool.try_acquire()` : une connexion **empruntée** n'est jamais fermée par `idle_timeout` ni par `max_lifetime`. `max_lifetime` n'est testé qu'à la **restitution** (`connection.rs:284`, `is_beyond_max_lifetime`) et à l'acquisition d'une connexion libre. Une session `Sleep` de 61 minutes au `processlist` du contributeur est donc bien une connexion **non restituée** (ou restitution jamais terminée), non une connexion « vieille mais libre ».
- **Abandon de la future qui tient la connexion** : `PoolConnection::drop` (`connection.rs:200-210`) **ne ferme ni n'attend** : il lance `crate::rt::spawn(self.return_to_pool())` dans une **tâche détachée** (`:208`). La restitution (`return_to_pool`, `:275-315`) tourne donc indépendamment de la future abandonnée : ferme si le pool est fermé (`:277`) ou si `max_lifetime` est dépassé (`:284`), appelle `after_release` (`:289`), puis **`ping()`** (`:310`), puis `release()` (`:313`). `Ok(false)` ferme la connexion (`:293`), une erreur d'`after_release` la ferme « en dur » (`:298-301`).
- **Conséquence pour H3/H5** : l'abandon d'une requête (client déconnecté) n'interrompt pas `after_release` ; en revanche **`after_release` et `ping()` n'ont aucun délai propre** dans sqlx : si `DO RELEASE_ALL_LOCKS()` attend un verrou de métadonnées (cas de #1021, 61,6 s relevés), la connexion reste hors du pool, et **le pool ne la compte pas libre**, pendant toute cette attente. C'est un fait de lecture, pas une cause établie : H3 reste à mesurer (tâche 3).
- **Si le runtime est en cours d'arrêt**, la tâche de restitution peut ne jamais s'exécuter (commentaire `connection.rs:136`, `:159`) : sans objet en E2E (le backend reste vivant).

### Tâche 2 — la veille

`scripts/e2e-veille-pool.sh` (relevé par seconde de `processlist` filtré sur l'utilisateur des sessions, `innodb_trx`, `Threads_connected`, dans le fichier donné par `--sortie`, jamais écrasé ; arrêt sur SIGTERM (seul garanti ; SIGINT et SIGHUP sont piégés mais SIGINT hérité ignoré d'un shell non interactif) ou fin du `--pid`, avec une ligne finale qui dit lequel ; mot de passe pris dans `MYSQL_PWD`, absent de l'argv comme du relevé ; chaque source interrogée à part). Test : `scripts/tests/e2e-veille-pool.test.sh` (client SQL factice ; 11 cas : arguments refusés, relevé des trois sources, fin sur PID, fin sur signal, mot de passe absent des traces, erreur du client consignée, écrasement refusé, `innodb_trx` refusé sans PROCESS sans masquer les deux autres, requête `processlist` (`DB`, `HOST`), client bloqué tué par `timeout`, la veille continuant (l'arrêt attend la fin du tour : jusqu'à trois fois la borne), vraies commandes `docker exec` et `mariadb` sans mot de passe en argv) : **vert**. `shellcheck --severity=warning` sur ces deux fichiers : vert (`bash scripts/shellcheck-scripts.sh` au seuil `warning` rend 12 avertissements **antérieurs**, dans `manuel-identite.sh`, `recette-montee.sh`, `regen-test-schema.sh`, `tests/recette-montee.test.sh`, `synology/recette.sh`, aucun dans les fichiers de la story : le dépôt ne tient pas encore le seuil `warning`).

**Essai réel** contre ma base `kesh_111_3` (conteneur de dev, backend `RUST_LOG=info,sqlx=debug,sqlx::pool=debug`, port 3111) : veille en `kesh` d'abord — **premier constat : `innodb_trx` exige le privilège PROCESS, que `kesh` n'a pas** (erreur 1227) ; le script a été corrigé pour interroger chaque source à part et la recette (§ 2) impose `root` de la base de dev (le compte n'est pas en lecture seule ; ce sont les requêtes du script qui ne font que lire) — puis veille en `root` pendant `paypal-import`, `onboarding-fin`, `smoke` : 16 passés (32 s), aucun `pool timed out`, relevé de 207 lignes (143 `processlist`, 31 `threads_connected`, 30 `vide`, 1 transaction vue). Un essai antérieur (`mode-expert`, `onboarding-fin`, `paypal-import`, `smoke`, veille en `kesh`) : 16 passés, 2 échecs (`mode-expert.spec.ts:26` et `:41`, deux des sept échecs attendus de la KF-029). Relevés : `kesh-gate-logs/e111/111-3-veille/` (`veille-court.tsv`, `essai1-kesh-sans-process.tsv`, `backend-court.log`, `e2e-court.log`). **Trop court pour dire quoi que ce soit des hypothèses** : il prouve seulement que la veille tourne et se range.

### Analyse des pièces du 21.12 (`kesh-gate-logs/e111/111-3-pieces/`, sans rejeu)

*Cascade du 21.12 (story 112-5a, serveur d'exécution), `e2e-112-5a.log` et `backend-e2e-112-5a.log`.* **Recomptés** : 893 tests ; **100 échecs** (non « ~110 »), 28 non exécutés par le projet (skipped), 20 non lancés, **745 passés** en 1,1 h ; **94** lignes « pool timed out » au total dans le journal du backend, dont **75 ERROR** `sqlx: pool timed out…` (de 22:23:27 à 22:53:xx UTC) et **19 WARN** `db connection unavailable: pool timed out…` (503) ; aucune ligne `test_fixtures truncate_all … pool timed out` ; aucune panique.
- **Premier échec : `mode-expert.spec.ts:26` (n° 463, 30,2 s, `page.click('button:has-text("Mode")')` en délai)**, puis `:41`, puis `onboarding-path-b:65` et `:92`, `onboarding:57`, `:77`, `:150` : les sept échecs de la KF-029, dans l'ordre. `paypal-import.spec.ts:190` n'est ici que le **n° 531**, plus loin dans la cascade (non l'ouverture, contrairement aux quatre runs de la fiche).
- **Première ligne `pool timed out` : 22:23:27,83**, onze secondes après le dernier `login success` (22:23:16,34) : cohérent avec l'`acquire_timeout` de 10 s ; **rien n'est journalisé entre les deux** (au niveau `info`, `sqlx::pool=debug` absent).
- **La cascade n'est pas continue** : de la spec 463 à la dernière (893), **100 échecs et 302 passés** ; les échecs se groupent en paquets (465-486, 496-507, 513-527… puis 810-890 presque tous rouges) entrecoupés de specs vertes. Environ **4 à 5 messages par minute** de 22:24 à 22:40, puis un creux (1 par minute de 22:42 à 22:48), puis une reprise (22:49-22:53, jusqu'à 8 par minute).
- **Avertissements d'acquisition lente** (`sqlx::pool::acquire`, seuil 2 s) : 22:28:49 (6,95 s), 22:33:49 (6,88 s), 22:38:45 (3,72 s), 22:48:27 (3 s ×3), 22:48:49 (6,75 s), 22:53:45 (3,02 s). **Quatre d'entre eux tombent à environ 5 minutes d'intervalle** (:28:49, :33:49, :38:45, :48:49) ; la cadence de `auto_backup` est de 5 minutes (`auto_backup.rs:62`). **Corrélation observée, non vérifiée** : la tâche d'`auto_backup` n'est pas nommée comme emprunteuse par aucune pièce ; la veille du prochain passage tranche (§ 4 de la recette). Les `TRUNCATE` lents (`sqlx::query`, 1,00 s chacun : `products`, `journal_entries`, `contacts`) existent aussi **avant** la cascade (dès 21:58) : une seconde de plus que le seuil, sans suite visible.
- **Ce que les pièces ne donnent pas** : ni `processlist`, ni taille du pool, ni journal `sqlx::pool=debug` complet, ni charge de la machine pendant le run.

**Fait neuf à verser à H6 (consigné sans conclure)** : le **même arbre** (story 112-5a, tête `1222139c9`) rejoué le **22.12 sur le serveur d'exécution** a donné **858 passés, aucun « pool timed out »** ; la cascade du 21.12 tombait **pendant que l'autre voie du serveur jouait un gate Rust lourd**. Ce que cela montre : la cascade n'est pas portée par le code de cet arbre seul. Ce que cela ne montre pas : que la charge de l'autre voie en soit la cause (un seul rejeu vert ; #1666 note déjà des runs verts et des runs en cascade au même commit).

**Autre fait (112-5b, 22.12)** : l'E2E de la 112-5b a eu **5 échecs isolés** dans ses dix dernières minutes (connexion renvoyée à `/login`, éléments non trouvés ; `kesh-gate-logs/e112/112-5b-e2e-echecs-run1.txt` : `theme-couleurs:80`, `vat-assistant:290`, `vat-return-correction:113`, `vat-return-documents:135`, `wise-import:270`, en plus des sept de la KF-029), **pendant la compilation d'un autre gate sur l'autre voie**, **sans « pool timed out »**, et rien au rejeu ; l'E2E de la **112-4**, joué lui aussi pendant une compilation, était **vert**. Les trois faits (21.12 cascade avec gate lourd ; 22.12 112-5a vert ; 22.12 112-5b cinq échecs sans timeout ; 112-4 vert sous compilation) **ne s'ordonnent pas en une cause unique** : la charge n'est ni nécessaire ni suffisante d'après eux seuls.

### Reste à jouer (hors cette session) — *historique, voir « Trois passages » ci-dessous*

Tâche 3 (trois passages complets, base neuve), tâche 5 (H2 à 10 connexions ; H5 specs seules), tâche 6 (rapport, sortie A ou B), tâche 1 déjà consignée. Tâche 7 : rien (sortie B) ; tâche 8 : `docs/testing.md` § *Une cascade de « pool timed out »* écrite (AC5), à compléter des résultats établis. Fichiers touchés : `scripts/e2e-veille-pool.sh`, `scripts/tests/e2e-veille-pool.test.sh`, `docs/testing.md`, cette fiche, `sprint-status.yaml` (ligne 111-3 : `in-progress` à l'époque, `review` aujourd'hui).

### Trois passages (2026-12-22, serveur d'exécution, voie 2, port 3001, commit `c711a0897`) — tâche 3

*Joués par l'orchestrateur, base E2E neuve à chaque passage, veille active (`scripts/e2e-veille-pool.sh`, `root`, sessions `kesh`), `RUST_LOG=info,sqlx::pool=debug` (et non `sqlx=debug` : journal plus court ; les requêtes lentes `sqlx::query` restent journalisées, les requêtes ordinaires non). Relevés : `kesh-gate-logs/e111/111-3-passages/passage-{1,2,3}/`. Chiffres recomptés depuis ces fichiers.*

| Passage | Cascade | « pool timed out » | Échecs (hors KF-029) | Bilan | Autre voie |
|---|---|---|---|---|---|
| 1, 10:30-11:33 UTC | non | 0 | `vat-assistant.spec.ts:240` | 859 passés, 8 échecs, 28 skipped, 59,4 min | gate complet de la 112-1 (Rust, frontend, E2E port 3000) |
| 2, 11:33-12:30 | non | 0 | `vat-return-documents.spec.ts:135` | 854 passés, 8 échecs, 5 « did not run », 28 skipped, 55,8 min | idem |
| 3, 12:31-13:32 | non | 0 | `dunning-roundtrip.spec.ts:46` | 859 passés, 8 échecs, 28 skipped, 53,9 min | attente puis début du gate de la 113-2 (journaux de la voie 1 non en ma possession : non détaillé) |

Les sept échecs de la KF-029 (`mode-expert:26` et `:41`, `onboarding-path-b:65` et `:92`, `onboarding:57`, `:77`, `:150`) sont présents dans les trois passages, **sans aucun `pool timed out` ni acquisition lente** : ils échouent donc sans cascade de pool, ce qui **contredit l'hypothèse du contributeur** (KF-029 = cascade) pour ces trois passages ; ce n'est pas une preuve générale (les runs en cascade du 21.12 et du 14.12 les avaient aussi en tête).

**Veille** (`veille.tsv`, awk sur `processlist`, `threads_connected`, `innodb_trx`) :

| | Sessions `kesh` simultanées (max) | Plus longue `Sleep` vue (TIME) | `Threads_connected` max | Transactions > 10 s |
|---|---|---|---|---|
| p1 | 10 (1420 s de relevé à 10) | 1842 s (session 1351042) | 12 | 1 : session 1348484, 18,1 s, `SELECT id FROM supplier_invoices … FOR UPDATE`, vue 10:45:55-10:46:13 |
| p2 | 10 (1315 s) | 3011 s (1357827) ; 1610 s (1360908) ; 910 s (1355851) | 12 | 0 (maximum 1,4 s sur 88 transactions) |
| p3 | 10 (1 s seulement) | 2927 s (1367713) | 11 | 0 (maximum 3,6 s sur 211 transactions) |

Lecture, sans conclure plus loin que les pièces :
- Le `processlist` est filtré par **utilisateur** (`kesh`), non par base : les 10 sessions maximales ne sont pas toutes celles du pool de l'E2E (le pool est de 5 ; le serveur de base est partagé avec l'autre voie, qui se connecte avec le même compte). **Je ne sais pas attribuer** une session à un processus sans la colonne `db`/l'hôte du client.
- **Des sessions `Sleep` de 30 à 50 minutes existent dans les trois passages**, ce qui est la forme de l'observation du contributeur (deux sessions `Sleep` de 61 et 50 minutes). Elles n'ont **pas** produit de cascade : le pool n'a jamais manqué de connexion. D'après sqlx 0.8.6 (tâche 4), une connexion libre du pool est fermée après 10 minutes d'inactivité ; une session inerte de 50 minutes n'est donc **pas** une connexion libre de ce pool : soit une connexion empruntée et non rendue (H1), soit une session d'un autre processus de la voie voisine. **Non tranché.** (1357827 en p2 a un identifiant voisin de ceux du backend de p2, mais l'identifiant seul ne l'attribue pas.)
- Une seule transaction dépasse 10 s (p1, 18 s, `FOR UPDATE` sur `supplier_invoices`, session qui repasse en `Sleep`) : transaction longue sans lien établi avec une acquisition lente (aucun `sqlx::pool::acquire` ni `pool timed out` dans le journal du passage). Les relevés `innodb_trx` ne portent pas de `TRUNCATE` en attente de verrou de métadonnées.

**Les trois échecs isolés** (messages lus dans `e2e.log`) :
- p1, `vat-assistant.spec.ts:240` : `page.goto: net::ERR_ABORTED at http://127.0.0.1:3001/login` (navigation avortée au `login()`, côté navigateur) ; aucun lien établi avec le pool (0 timeout, 0 erreur 5xx relevée dans le journal du backend à ce stade).
- p2, `vat-return-documents.spec.ts:135` : `[data-sonner-toast]` « Pièce jointe. » non visible en 5 s après le clic de dépôt ; pas de timeout de pool dans le journal ; un délai d'interface ou un envoi lent, **non établi** (même spec que l'un des cinq échecs isolés de la 112-5b du 22.12).
- p3, `dunning-roundtrip.spec.ts:46` : `getByTestId('reminder-send-to')` introuvable en 5 s après l'ouverture du dialogue d'envoi ; pas de timeout de pool. Les trois sont des échecs d'attente côté page, **sans lien visible avec le pool**, et les trois étaient **différents** d'un passage à l'autre (échecs isolés non reproduits : non rejoués isolément ici, **non classés « attendus »**).

**Corrélation des 5 minutes (`auto_backup`, `CADENCE = 5 min`, `auto_backup.rs:62`)** : **non retrouvée**. Les trois journaux ne portent **aucun** avertissement `sqlx::pool::acquire` (acquisition lente) ; leurs seuls `slow statement` sont des `TRUNCATE` à 1,00 s de la remise à zéro (p1 : 10:42:09, 10:47:16, 11:22:40, `contacts` ; p2 : 11:51:01, 12:06:42, `products` ; p3 : 12:39:19 `journal_entries`, 12:44:01 un `SELECT pdf_storage_path…`, 12:47:24, 13:06:42, 13:09:21 `products`), à des intervalles quelconques (p1 : 5 min 7 s puis 35 min ; p3 : 4 min 41 s, 3 min 23 s, 19 min, 2 min 39 s). `auto_backup` n'écrit que 2 lignes par passage (10:39:11 puis 10:40:12 en p1 : `trigger=Schedule` puis `Manual`), aucune en cadence de 5 min. La coïncidence observée le 21.12 (quatre avertissements espacés d'environ 5 min) **n'a pas de contrepartie ici** ; elle reste une observation sans cause.

### Conclusion — sortie B (cause non établie), H2 non jouée

**La cascade ne s'est pas reproduite en trois passages complets sous charge** (0 « pool timed out » sur 859, 854, 859 specs passées), alors que l'autre voie jouait un gate lourd pendant les passages 1 et 2. La bisection H2 (recette § 5) **n'est donc pas informative** (il n'y a pas de cascade à 5 à faire disparaître à 10) : **non jouée**, par la règle même de la recette. La bisection H5 (specs seules, § 6) n'a pas été jouée non plus (rien à départager : ni `paypal-import:190` ni `onboarding-fin:99` n'ont échoué).

Résultat par hypothèse (AC2, mesure à l'appui) :
- **H1** (connexion non rendue) : **non tranchée**. Pour : des sessions `Sleep` de 30 à 50 min dans les trois passages (forme du relevé du contributeur). Contre : aucun timeout, et le relevé ne permet pas d'attribuer ces sessions au pool de l'E2E (filtre par utilisateur).
- **H2** (pool de 5 trop juste) : **non tranchée, non jouée** (aucune cascade à bisecter).
- **H3** (crochet `after_release`) : **non tranchée** ; aucune restitution lente observée dans les journaux (pas de `acquire` lent), mais le crochet n'est pas chronométré par le journal de `sqlx::pool`.
- **H4** (verrou de métadonnées sur `TRUNCATE`) : **non observée** (aucune cascade sur ces trois passages, donc rien à expliquer) : aucun `TRUNCATE` ne dépasse 1,01 s et le `processlist` ne porte aucun état `metadata lock` (0 ligne sur les trois relevés) ; ni confirmée ni écartée comme cause d'une cascade (#1021).
- **H5** (futures abandonnées) : **non tranchée, non jouée**.
- **H6** (charge de l'autre voie) : **non confirmée** : deux passages sur trois ont eu un gate complet voisin et aucun n'a cascadé ; avec le 22.12 de la 112-5a (vert) et la 112-4 (vert sous compilation), la charge n'est ni nécessaire ni suffisante d'après ces seuls faits.
Nombre de passages joués : **3** (AC1) ; non-déterminisme (angle mort de la fiche) : trois passages verts **ne prouvent pas** l'absence de la cascade. L'hypothèse « KF-029 = cascade » est affaiblie pour ces trois passages (sept échecs sans timeout), non réfutée.

**Propositions pour l'orchestrateur** (il ouvre les issues ; je n'en ouvre aucune) :
1. **#1666 reste ouverte** avec le rapport (cette section) en commentaire, milestone « Plus tard », étiquettes `technical-debt` ; condition de rouverture : prochaine cascade, relever `processlist` et `veille.tsv` au premier `pool timed out` (`docs/testing.md`).
2. **Veille gardée en place** sur chaque E2E complet du serveur (`VEILLE=1` de `gate-branche.sh`, outillage du serveur hors dépôt), jusqu'à la prochaine cascade ; bisection H2 à rejouer alors, avec au moins deux passages à 5 en cascade avant ceux à 10.
3. Renvoi aux voisines #2006 et #1021 ; les trois échecs isolés (`vat-assistant:240`, `vat-return-documents:135`, `dunning-roundtrip:46`) à rejouer isolément avant toute issue (règle « un échec ne devient attendu que prouvé »), `vat-return-documents:135` étant récurrent avec la 112-5b.

### Remédiation de la revue P1

Prémisses relues au code : `logging.rs:104-105` (`EnvFilter::new(raw)`, base `sqlx=warn` seulement), script ancien l.61-67 et l.71 (ni `DB` ni `HOST`, branches `docker`/`mariadb` jamais exécutées par le test). R1-111-3-1 : `docs/testing.md` prescrit `RUST_LOG=info,sqlx::pool=debug`. R1-111-3-2 : la doc ne décrit plus `gate-branche.sh` ni la recette (hors dépôt) ; elle dit comment lancer la veille autour d'un E2E (arrière-plan, `kill -TERM`, ou `--pid`). R1-111-3-3 : `processlist` relève `DB` et `HOST` (en-tête du script, doc, cas 8 du test) ; la proposition d'issue P3 est retirée (sans objet). R1-111-3-4 : cas 9 et 10 avec faux `docker` et `mariadb` en tête du `PATH` ; mutations `-e MYSQL_PWD="$MYSQL_PWD"` (docker) et `-p"$MYSQL_PWD"` (mariadb) : chacune rougit 2 vérifications, restaurées. LOW : -5 `timeout` autour des exécutions, message `--sortie est obligatoire` vérifié ; le test n'est **pas** lancé par `ci.yml` (je n'y touche pas) ; -6 phrase de la doc corrigée ; -7 en-tête (nom du relevé au choix de l'appelant, compte non en lecture seule, SIGTERM seul garanti, aide jusqu'à la ligne du mot de passe, `--connect-timeout=5` ajouté aux deux commandes : l'option existe pour `mariadb`) ; -8 `in-progress` annoté ; -9 H4 « non observée ».

### Fichiers touchés (récapitulatif)

`scripts/e2e-veille-pool.sh`, `scripts/tests/e2e-veille-pool.test.sh`, `docs/testing.md` (§ *Une cascade de « pool timed out »* : comment lancer la veille autour d'un E2E, limite du filtre par utilisateur ; `VEILLE=1` et `RUST_LOG_E2E` sont l'outillage du serveur hors dépôt, que l'orchestrateur a employé pour les passages, non du contenu de la doc), cette fiche, `sprint-status.yaml` (ligne 111-3 : `review`). Aucun code de production. Contrôles de cette session : lecture des relevés, awk et python (`-I`) sur `veille.tsv` ; aucun gate (l'orchestrateur a joué les passages).
- 2026-12-22 — **Revue P3 ciblée (Haiku) sur cbf53073b : 0/0/1/3.** Premier recyclage (le MEDIUM naît du correctif de la P2) : variante la plus simple retenue par l'orchestrateur, sans code — l'outil ne touche ni les comptes ni les données, la règle des cas rares s'applique. **R3-111-3-1** : la promesse « arrêt au plus 10 s » était fausse (le signal ne coupe pas le tour, les trois sources restent interrogées : jusqu'à 30 s si le serveur ne répond plus) ; l'en-tête du script, `docs/testing.md` et la tâche 2 disent désormais la vraie borne. **Angles morts assumés** : R3-111-3-2 (le cas 9 tient `DUREE ≤ 3` par phase plutôt que par construction, pire cas 4 s : le test peut rougir à tort sur une machine très chargée) ; R3-111-3-3 (`KESH_VEILLE_BORNE` non validée, variable de test, 0 désactive la borne : écrit à l'en-tête) ; R3-111-3-4 (les cas 10 et 11 vérifient les commandes construites, pas que `timeout` tuant `docker exec` arrête le client dans le conteneur : non vérifiable sans docker sur la station de test). Remédiation de texte seulement, vérifiée par grep : pas de passe de plus. **Revue terminée** : P1 Opus 0/0/4/5, P2 Sonnet 0/0/2/4, P3 Haiku ciblée 0/0/1/3 (MEDIUM résolu au texte).

### Clôture (2026-12-22)

Gate complet sur le serveur d'exécution, run 111-3, tête 55e5c19b4, voie 2, veille du pool active : gate-ci 9611 passés, 0 échec ; frontend vert ; E2E 860 passés, 7 échecs = les sept de la KF-029 exactement ; 0 « pool timed out ». La cascade ne s'est pas reproduite (quatrième passage sous charge). Sortie B maintenue : cause non établie, la veille reste disponible (`VEILLE=1`) pour la prochaine occurrence. Statut `done`.

### Revue de la fusion dans l'Epic 111 (2026-12-22, Haiku)

Fusion caad5c1dd : 0/0/1/4 (rapport `kesh-gate-logs/e111/revue-fusion-111-3.md`). Corrigés au texte par l'orchestrateur (documentation seule, sans passe de plus) : F1 (MEDIUM) la phrase sur les specs de la KF-029 contredisait la table des échecs attendus — elle dit désormais que seul un run en cascade se rejoue en entier, la table s'appliquant hors cascade ; F4 la valeur de `RUST_LOG` est une consigne d'enquête, le harnais ne la pose pas ; F5 le conteneur est celui de la place de gate employée. Angles morts assumés : F2 le test du script n'est branché ni à la CI ni au gate rapide (script d'enquête lancé à la main) ; F3 la borne de durée du test (3 s) dépend de la granularité de `SECONDS`, non observée en échec.
