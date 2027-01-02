# Tests — patterns et fixtures

Ce document décrit les deux patterns de tests utilisés dans Kesh (Rust intégration et Playwright E2E), la plomberie des fixtures déterministes introduite par la Story 6.4, et les prérequis pour lancer chaque suite en local.

## Vue d'ensemble

| Niveau | Framework | Fixtures | Localisation |
|---|---|---|---|
| Unitaires Rust | `cargo test` | aucunes (logique pure) | `crates/*/src/**/tests` |
| Intégration Rust | `cargo test` + `sqlx::test` | `kesh_db::test_fixtures::seed_accounting_company` | `crates/kesh-api/tests/*_e2e.rs` |
| Unitaires frontend | Vitest | mocks | `frontend/tests/**/*.test.ts` |
| E2E Playwright | `@playwright/test` | endpoint `POST /api/v1/_test/seed` via `seedTestState` | `frontend/tests/e2e/*.spec.ts` |

La Story 6.4 a unifié deux patterns disparates (bypass SQL ad-hoc en Rust, absence totale de reset DB en Playwright) en une seule couche de fixtures partagée par les deux.

## Base de dev jetable — MariaDB en RAM

Depuis la Story 22-5 (issue #251), `docker-compose.dev.yml` monte `/var/lib/mysql` en **tmpfs de 8 Go** (4 Go jusqu'au 2026-10-09 : `ibdata1`, qui porte l'historique d'annulation d'InnoDB, grossit d'un gate à l'autre et ne rétrécit qu'au restart — cf. le commentaire du compose ; le compose sort désormais cet historique d'`ibdata1` par `--innodb-undo-tablespaces=4`, `--innodb-undo-log-truncate=ON` et `--innodb-max-undo-log-size=256M` (#1457), **mais l'effet ne vaut qu'après recréation du conteneur, depuis le dépôt principal, et son gain n'est pas mesuré**) et relâche la durabilité (`--innodb_flush_log_at_trx_commit=0 --sync_binlog=0 --innodb-doublewrite=0`). Les bases éphémères de `#[sqlx::test]` ne touchent donc plus le disque.

⚠️ **Rien ne survit au redémarrage du conteneur** — ni la base `kesh`, ni `kesh_e2e`, ni les tables système. C'est délibéré, et cela a trois conséquences qu'il vaut mieux connaître avant de les découvrir :

**1. Les droits et `kesh_e2e` se rejouent tout seuls — si le montage est le bon.** `scripts/mariadb-init/01-dev-grants.sql` est monté dans `/docker-entrypoint-initdb.d/`, que l'entrypoint MariaDB exécute dès que le datadir est vide — donc à chaque démarrage ici. Il donne à l'utilisateur `kesh` `ALL` sur deux espaces de noms, `\_sqlx\_test%`.* (les bases éphémères de `#[sqlx::test]`) et `kesh%`.* (`kesh`, `kesh_e2e`, les bases de gate) — **aucun droit global** —, et recrée `kesh_e2e`. Sans ce fichier, **toute** la suite d'intégration échouerait au premier `CREATE DATABASE`.

⚠️ **Le montage est relatif au répertoire d'où l'on lance `docker compose`** (`./scripts/mariadb-init`). Créé depuis un worktree, le conteneur garde le chemin de ce worktree ; une fois le worktree supprimé, Docker monte à la place un répertoire **vide**, et au démarrage suivant `kesh` n'a plus que `kesh`.*. C'est arrivé : du 2026-10-11 au 2026-10-23, le conteneur montait `kesh-chore-tmpfs/scripts/mariadb-init`, disparu — et des `GRANT` posés à la main ont masqué la panne. D'où la règle : **le conteneur de dev se crée DEPUIS LE DÉPÔT PRINCIPAL, jamais depuis un worktree** (prévention outillée : issue [#699](https://github.com/guycorbaz/kesh/issues/699), ouverte). Aucun `GRANT`/`REVOKE` à la main sur ce conteneur : un droit manquant se signale (cf. `docs/agents-orchestration.md` § 2).

**Le garde des droits — `scripts/check-dev-grants.sh`.** `scripts/test-fast.sh` le lance avant toute compilation, sous `--no-lint` comme sans ; il est utilisable seul. Il compare l'**ensemble** des droits réels de `kesh` sur `kesh-mariadb-dev` (`SHOW GRANTS`, par `docker exec`) à celui que décrit le fichier versionné (ses `GRANT`, plus `ALL` sur `kesh`.* et la ligne `USAGE` que crée l'entrypoint), et s'arrête sur tout droit en moins **ou en plus** — un droit global posé à la main, un `_` non échappé, un autre compte, un `WITH GRANT OPTION`. Il est **sauté, en le disant**, sans `docker` ou si le conteneur n'est pas en marche ; tout autre échec (démon arrêté, authentification refusée) est non nul. Toute ligne qu'il affiche — droit relevé ou attendu, instruction refusée — passe par un filtre **fail-closed** : à partir du premier mot `identified` ou `using`, quelle qu'en soit la casse et quels que soient les guillemets, plus rien n'est affiché (`<masqué>`) — un secret introduit par ces mots reste donc masqué, au prix d'une ligne tronquée ; **angle mort** : un secret écrit sans eux (`SET PASSWORD … = PASSWORD('…')` dans une instruction refusée) n'est pas reconnu, et un `#` dans une chaîne entre guillemets doubles échappe au contrôle de parité ; il coupe la trace (`set +x`) dès sa première ligne, si bien qu'un `bash -x` ne montre pas l'export du mot de passe. Il exige un fichier de droits écrit à la **forme canonique** que rend le serveur (`GRANT ALL PRIVILEGES ON …`, en majuscules) : une autre graphie donne un faux rouge, bruyant ; un `--`, `#` ou `/*` à l'intérieur d'une chaîne ou d'un identifiant fait **refuser** le fichier, bruyamment, quand il est visible sur sa ligne (un nombre impair d'apostrophes ou de backticks le précède) — une chaîne ouverte sur une ligne précédente échappe à ce contrôle. En cas d'écart, il affiche la remise en état — **sans jamais l'exécuter** :

> Si le conteneur vient de démarrer, attendre l'état `healthy` (`docker ps`) et relancer. Sinon, **depuis le dépôt principal** (jamais un worktree) : `docker compose -f docker-compose.dev.yml up -d --force-recreate mariadb`, puis `sqlx migrate run --source crates/kesh-db/migrations` et `scripts/seed-dev-db.sql`. ⚠️ Cela **efface les bases de tous les agents** (tmpfs) : à demander à l'orchestrateur, jamais d'initiative ; un simple `restart` ne répare pas un montage périmé.

Juste après un `restart`, le conteneur est « en marche » alors que `/docker-entrypoint-initdb.d` s'exécute encore : des droits partiels y sont un état transitoire, d'où le « attendre `healthy` ».

⚠️ **Ses trois angles morts** — le garde est plus faible qu'« écart corrigé » ne le laisse entendre : (i) les droits du rôle `PUBLIC` n'apparaissent pas dans `SHOW GRANTS` d'un utilisateur ; (ii) il lit les droits par le socket du conteneur, le gate se connecte en TCP (`kesh@%`) : un compte `'kesh'@'172.%'` posé à la main lui resterait invisible ; (iii) **il ne vérifie pas la règle « depuis le dépôt principal »** : un conteneur monté depuis un worktree encore présent, au fichier identique, passe — il rougit quand l'égalité des droits est rompue (typiquement après suppression du worktree et redémarrage), non au moment de la violation.

**Quand le garde rougit parce que la branche modifie `01-dev-grants.sql`** : c'est attendu (les droits du conteneur sont ceux du fichier de `main`) et rare. Ne pas contourner — aucune variable d'esquive n'existe, et ce serait un silence — : le signaler à l'orchestrateur, seul à recréer le conteneur. Le test du garde (`scripts/tests/check-dev-grants.test.sh`, lancé par `crates/kesh-db/tests/check_dev_grants_script.rs`) est hermétique : il ne lit pas le vrai fichier de droits et ne rougit pas, en local comme en CI.

**Les droits de `kesh` selon l'environnement** — un test ne doit dépendre d'aucun droit que la production n'a pas (`docs/agents-orchestration.md` § 6.1) :

| | Droits de `kesh` |
|---|---|
| Production (`docker-compose.yml` ; le manuel d'administration écrit `GRANT ALL PRIVILEGES ON kesh.*`) | `ALL` sur `kesh`.* (celui de `MARIADB_DATABASE`) |
| Dev (`01-dev-grants.sql`) | idem **+** `ALL` sur `\_sqlx\_test%`.* et `kesh%`.* — nécessaires à `#[sqlx::test]` et à `kesh_e2e` ; **aucun droit global** |
| CI, job `backend` | le **même fichier** appliqué en `root` au démarrage du job, puis `kesh` (Story 31-2 ; `root` auparavant, plus large que la production) |
| CI, job `e2e-smoke` et smoke de `release.yml` | `kesh` créé par le service MariaDB : `ALL` sur `kesh`.*, les droits de la production |

**2. Le seed de la base partagée, lui, se rejoue à la main.** Les 154 tests `kesh-db::repositories::*` travaillent sur la base `kesh` et attendent 1 société, 1 admin, 1 exercice ouvert et ≥ 2 comptes. Après un redémarrage :

```sh
export DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci'
sqlx migrate run --source crates/kesh-db/migrations
docker exec -i kesh-mariadb-dev mariadb -uroot -pkesh_dev_root kesh < scripts/seed-dev-db.sql
```

**La collation dans l'URL (#1385).** Kesh pose lui-même `utf8mb4_unicode_ci` sur ses connexions (`kesh_db::pool::options_de_connexion`) ; `#[sqlx::test]`, qui ouvre ses propres pools, ne le fait pas et prendrait celle du serveur. Sans `?collation=utf8mb4_unicode_ci`, les tests comparent et trient autrement que la production, ou rougissent sur « Illegal mix of collations ». La CI, `gate-ci.sh` et `test-fast.sh` la portent ; une `DATABASE_URL` posée à la main, ou dans un `.env`, doit la porter aussi.

Passer par `sqlx migrate run` et non par une boucle de `mariadb <` sur les fichiers : c'est ce qui remplit `_sqlx_migrations`, sans quoi un `cargo run -p kesh-api` sur cette base tenterait de tout ré-appliquer et refuserait de démarrer.

**L'oubli du seed est bruyant, pas silencieux** : les tests concernés s'ouvrent sur `expect("need at least one company in DB for tests")`. Aucun faux vert possible — c'est ce qui rend la procédure manuelle acceptable.

⚠️ **La base partagée doit être remise à zéro avant CHAQUE gate complet, pas seulement après un gate interrompu** — c'est la **KF-039 ([#310](https://github.com/guycorbaz/kesh/issues/310))**, et le `CLAUDE.md` § *« Un gate laisse la base piégée »* en porte la règle. Le cas du run tué en vol y était déjà décrit ; il en existe un second, plus discret : **un run qui se termine normalement laisse lui aussi la base inutilisable pour le suivant.** Les tests de dépôt y créent des factures liées à des écritures comptables, et le `delete_all_by_company` du montage de `journal_entries::tests` échoue alors sur `fk_invoices_journal_entry` — **34 tests tombent d'un coup**, en 7 ms chacun, sur un module que la branche en cours ne touche pas.

Le geste, avant tout gate complet — **depuis le dépôt principal**, comme toute commande `docker compose` sur ce conteneur (point 1), et **jamais par un agent** quand plusieurs travaillent en parallèle : le redémarrage efface les bases de tous (`docs/agents-orchestration.md` § 2) ; un agent emploie ses propres bases `kesh_<clé>` :

```sh
docker compose -f docker-compose.dev.yml restart mariadb   # depuis le dépôt principal ; le tmpfs efface tout
sqlx migrate run --source crates/kesh-db/migrations
docker exec -i kesh-mariadb-dev mariadb -uroot -pkesh_dev_root kesh < scripts/seed-dev-db.sql
```

Depuis le passage en tmpfs, ce cycle coûte une quinzaine de secondes — c'est ce qui le rend praticable systématiquement, là où il fallait auparavant vider les tables à la main.

⚠️ **Un exercice clos POSTÉRIEUR laissé dans la base partagée rend fatale toute écriture de la société** (Story 15-12b, #543). Depuis le filet sous un bilan clos, aucune écriture ne se crée ni ne se supprime dans un exercice suivi d'un exercice clos (`LATER_FISCAL_YEAR_CLOSED`). Un test interrompu après avoir posé un exercice postérieur clos sur la société du seed — c'est ce que font, par SQL, les tests des Stories 15-8a, 15-8b et 15-12b — fait donc échouer **toutes** les créations d'écriture du run suivant sur cette société, avec ce code et sans rapport avec la branche. `ensure_open_fiscal_year` (`journal_entries::tests`) ne répare que l'exercice qui **couvre** le jour : il ne voit pas ce résidu, et c'est délibéré — une réparation silencieuse masquerait le résidu au lieu de le signaler. Les tests qui posent un tel exercice le retirent en fin de test, ou travaillent dans une transaction annulée ; le filet de sûreté reste la remise à zéro inconditionnelle ci-dessus. *Symptôme typique : des dizaines de `LATER_FISCAL_YEAR_CLOSED` (ou `DbError::LaterFiscalYearClosed`) sur des tests qui n'ont rien à voir avec les exercices.*

Le seed est **idempotent** et se rejoue sans dommage. Il suppose en revanche qu'il possède la base : il cible sa propre société (« CI Seed Company ») par son nom, et **saute la création de l'`admin` si un utilisateur de ce nom existe déjà** ailleurs — `username` porte une contrainte d'unicité globale. Sur une base où vous avez saisi vos propres données, relisez `scripts/seed-dev-db.sql` avant de le lancer.

**3. Les bases éphémères orphelines s'effacent au redémarrage.** Un run interrompu (Ctrl-C, OOM, timeout) laisse derrière lui des `_sqlx_test_database_*` que sqlx n'a pas nettoyées — **et un test ROUGE aussi** : sqlx ne détruit la base que d'un test vert. Sur disque elles s'accumulaient ; en tmpfs, un `docker compose -f docker-compose.dev.yml restart mariadb` (depuis le dépôt principal, mêmes réserves qu'au point 2) les balaie toutes. Pour les compter sans redémarrer :

```sh
docker exec kesh-mariadb-dev mariadb -uroot -pkesh_dev_root \
  -e "SELECT COUNT(*) FROM information_schema.schemata WHERE schema_name LIKE '\_sqlx\_test%';"
```

C'est aussi le geste qui répond à la § *« Un gate laisse la base piégée — et pas seulement quand il est interrompu »* du `CLAUDE.md` : redémarrer le conteneur remet la base de gate à zéro, il ne reste qu'à rejouer migrations et seed.

**4. Un run massivement rouge peut SATURER le tmpfs.** À ~17 Mo la base éphémère et ~3,3 Go libres, il en tient environ **190**. Un squash cassé fait échouer les 1102 tests basculés d'un coup : passé la 190ᵉ base non détruite, MariaDB rend `table is full` sur toutes les suivantes. **Les premiers échecs portent la cause réelle, ceux d'après ne portent que la saturation** — c'est le début du rapport qu'il faut lire, pas la fin. La reprise est un `restart` du conteneur, puis la procédure du point 2.

**5. Le conteneur `kesh` ne survit pas utilement à un redémarrage de MariaDB.** `depends_on` ne gouverne que le démarrage : après un `restart` de `mariadb`, le service `kesh` — toujours vivant sous `restart: unless-stopped` — pointe sur une base repartie **vide**, et il n'applique ses migrations qu'au boot. Chaque requête échoue, et rien ne le rattrape. Redémarrez-le explicitement (`docker compose -f docker-compose.dev.yml restart kesh`, depuis le dépôt principal) après avoir rejoué migrations et seed. *(En développement quotidien la question ne se pose pas : le backend tourne en `cargo run`, pas dans ce conteneur.)*

**La production n'est pas concernée** : `docker-compose.yml` garde son volume persistant, sa durabilité par défaut, et ne monte pas `scripts/mariadb-init/`. *(`docker-compose.prod.yml`, lui, ne déclare aucun service MariaDB — il pointe une base externe.)*

## Les places de gate — deux gates avec base en même temps

Une **place** est un serveur MariaDB à elle, avec ses bases, sur lequel un seul gate tourne à la fois. Deux `cargo test` sur le même serveur se gênent : `#[sqlx::test]` nettoie au démarrage les bases éphémères `_sqlx_test%` qu'il croit orphelines, celles de l'autre run comprises, et les bases de gate partagent le même tmpfs. D'où un serveur par place (décision de Guy du 2026-11-24, en place depuis le 2026-12-24 sur le serveur d'exécution).

**Sur le serveur d'exécution**, le script de gate (`~/bin/gate-branche.sh <branche> <test-fast|gate-ci|front|e2e|fronte2e|tout> <id>`, hors dépôt) a deux voies, et chaque voie a sa place :

| Voie | Verrou (= verrou de place) | Place | Worktree, cible cargo | Port de l'E2E |
|---|---|---|---|---|
| 1 | `.gate.lock` | `kesh-mariadb-dev`, `127.0.0.1:3306` (le conteneur de `docker-compose.dev.yml`, que le script ne redémarre jamais) | `~/wt/courant`, `~/travail/cible` | 3000 |
| 2 | `.gate2.lock` | `kesh-mariadb-place2`, `127.0.0.1:3307`, **redémarré — donc vidé — au début de chaque run de la voie 2** | `~/wt/courant2`, `~/travail/cible2` | 3001 |

- **La place 2** est créée par `~/places/place2.sh` (même image `mariadb:10.11`, mêmes variables, tmpfs de 8 Go, mêmes options de `command:` que le service `mariadb` de `docker-compose.dev.yml`, droits rejoués à chaque démarrage depuis une copie de `scripts/mariadb-init/01-dev-grants.sql` prise hors du dépôt, dans `~/places/mariadb-init/`, pour ne pas dépendre de l'état du clone du serveur). `place2.sh` la crée si elle manque, la démarre si elle est arrêtée et attend `healthy` ; `place2.sh --recreer` la retire et la recrée (après une modification de `01-dev-grants.sql` sur `main`, recopier d'abord le fichier). Elle écoute sur `127.0.0.1` seulement.
- **Tout ce qu'une voie fait sur une base passe par sa place** : remise à zéro de sa base (`kesh`, `kesh2`), `test-fast` (`DATABASE_URL` posé sur la place), `gate-ci`, base de l'E2E (`kesh_e2e`, `kesh_e2e2`) et veille du pool (`--conteneur` de la place). L'E2E d'une voie tourne donc pendant le gate-ci de l'autre, chacun sur sa base.
- **`scripts/gate-ci.sh` n'a pas de paramètre de place** (conteneur `kesh-mariadb-dev`, port 3306 écrits en dur) : la voie 2 passe par ses deux injections. `KESH_DOCKER` désigne une enveloppe qui remplace le nom `kesh-mariadb-dev` par celui de la place ; `KESH_CARGO` désigne l'enveloppe `cargo-gate` du run, qui réécrit le port de `DATABASE_URL` vers celui de la place (précompilation comprise, pour que les empreintes de cargo restent les mêmes d'un run à l'autre) et **refuse (code 97) si l'URL ne désigne pas la place attendue**. Ces deux noms de variables sont donc un contrat entre `gate-ci.sh` et le serveur : les renommer casse la voie 2 (bruyamment, par le refus).
- **Le verrou Rust (`.rust.lock`) ne couvre plus que la compilation** : la précompilation du gate-ci (`cargo test --workspace --no-run`, `-j1` à `-j4` selon la mémoire libre au moment où le verrou est pris) et `test-fast` entier. Les **tests** du gate-ci (`cargo test -j1 -- --test-threads=1`, la commande de la CI) de deux voies tournent en même temps. Le verrou reste tenu pendant les tests si la précompilation a échoué (cargo recompilerait hors verrou) ou si le run est lancé avec `TESTS_EN_PARALLELE=0`, qui rétablit l'ancien comportement.
- **Contrat de run inchangé** : `~/travail/runs/<id>/` porte `run.log`, `gate-ci.log`, `tete.txt` et, à la fin, `code.txt` (aussi quand la place 2 est indisponible : code 12). La précédente version du script est gardée à côté (`gate-branche.sh.avant-places-20261224`).
- **Pas de nextest séparé pendant un gate-ci** : `test-fast` prend le verrou Rust entier, il attend donc la fin de la précompilation de l'autre voie mais pas celle de ses tests ; il n'a de sens que pour une remédiation, le gate-ci faisant foi.

**Mesures du 2026-12-24** (serveur de 8 cœurs et 15 Go, swap de 4 Go déjà plein avant l'essai ; mémoire `anon` des scopes `mem-guard` et `anon`+`shmem` des conteneurs, relevées toutes les 15 s, le cache de pages n'étant pas compté) :

| Ce qui tournait | Mémoire |
|---|---|
| une phase de tests du gate-ci (`-j1`, un binaire à la fois) | 0,1 à 0,5 Go |
| une précompilation complète à froid, `-j4` (21 min 48 s) | 5,2 Go au plus |
| `kesh-mariadb-dev` pendant les tests | 0,8 Go + 0,7 Go de tmpfs |
| `kesh-mariadb-place2` pendant les tests | 0,3 Go + 0,3 Go de tmpfs |
| **deux phases de tests et une précompilation `-j4` ensemble** | **5,7 Go encore disponibles au plus bas** |

**Essai de validation du 2026-12-24** : deux gate-ci de `main` (même tête) lancés à une minute d'écart, voie 1 et voie 2, cibles chaudes, pendant qu'une précompilation complète à froid tournait à côté pendant 22 min. Les deux sont **verts, 9946 passés, 0 échoué** chacun (le vert de référence, 9947, comptait aussi `recette_montee_script`, que le gate d'une branche ordinaire écarte), `code.txt` écrit pour chacun ; **1 h 42 et 1 h 44, soit 1 h 45 pour les deux**, contre 1 h 57 pour un seul gate-ci précompilation comprise, et près de 4 h pour deux à la suite sous l'ancien verrou. Les tests ralentissent à peine quand l'autre voie teste aussi : 1 h 40 à 1 h 42 de tests par voie, contre 1 h 36 pour le gate-ci seul de référence.

**Limites.**
- Deux voies, donc deux places : un troisième gate attend une voie. Une troisième place demanderait un troisième worktree et une troisième cible cargo (20 à 50 Go).
- La place 1 reste le conteneur de dev partagé : le script ne le redémarre pas, et ses bases (et l'historique d'annulation d'InnoDB) s'y accumulent comme avant ; la place 2 repart vide à chaque run.
- Deux précompilations à froid ne tournent jamais ensemble (verrou Rust) : quand les deux cibles sont froides, le second run attend la précompilation du premier (jusqu'à 35 min).
- Le tmpfs de chaque place est plafonné à 8 Go de `shmem`, non recyclable ; un run massivement rouge peut le saturer (§ *Base de dev jetable*, point 4) ; la place 2 se vide au run suivant, la place 1 par un `restart` depuis le clone du serveur.

## Pattern Rust : `seed_accounting_company`

Chaque test intégration backend démarre d'une DB éphémère (fournie par `#[sqlx::test(migrations = "../kesh-db/test-schema")]` — le **squash** du schéma, cf. Story 22-5 / issue #251 ; la graphie est `"./test-schema"` depuis `kesh-db` lui-même) puis seede l'état comptable via le helper :

```rust
use kesh_db::test_fixtures::seed_accounting_company;
use kesh_db::repositories::invoices;

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn my_invoice_flow(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    // seeded : company_id, fiscal_year_id, admin_user_id, changeme_user_id,
    //          accounts: HashMap<"1000"|"1100"|"2000"|"3000"|"4000", i64>

    let (invoice, _) = invoices::create(&pool, seeded.admin_user_id, ...).await.unwrap();
    // Valider via le flow normal (pas d'UPDATE SQL direct — KF-001 closed).
    invoices::validate_invoice(&pool, seeded.company_id, invoice.id, seeded.admin_user_id)
        .await.expect("validate");
}
```

**Ce que le helper crée** :

- 1 `companies` `'CI Test Company'`, org_type `Independant`, langues FR/FR, adresse 2 lignes (`'Test Address 1\n1000 Lausanne'` — QR Bill exige line1/line2).
- 2 `users` Admin actifs : `admin/admin123` et `changeme/changeme` (hashes Argon2id pré-calculés dans `ADMIN_PASSWORD_HASH` / `CHANGEME_PASSWORD_HASH`).
- 1 `fiscal_years` 2020-2030 `Open`.
- 5 `accounts` minimaux : 1000 Caisse (Asset), 1100 Banque (Asset), 2000 Capital (Liability), 3000 Ventes (Revenue), 4000 Charges (Expense).
- 1 `company_invoice_settings` avec `default_receivable_account_id` = 1100, `default_revenue_account_id` = 3000, `default_sales_journal` = `Ventes`.

Les helpers associés (`truncate_all`, `seed_changeme_user_only`, `mark_onboarding_complete`, `seed_contact_and_product`) exposent les briques utilisées par l'endpoint runtime ci-dessous.

**La date du jour des tests** (Story 35-5a0) : le serveur tire la date du jour de son horloge (`AppState.horloge`, et la `Lecture` des services et du MCP), et `kesh-db` et `kesh-seed` la reçoivent en paramètre — depuis la Story 35-5b, pour **tous** les sites de production (accueil, échéances, rappels, rapports, noms de fichiers, démonstration, MCP compris ; inventaire de la garde ci-dessous). Le banc MCP fixe son horloge par `banc_avec_horloge` (`tests/common/mcp_pieges.rs`). `KESH_TEST_INSTANT` (un instant RFC 3339, par exemple `2025-12-31T23:30:00Z`) est une variable **de tests** : lue à chaque appel par `horloge_de_test()` (`new_for_tests` et les états de test) et par les helpers `aujourd_hui_test()` (`tests/common/jour.rs`, `tests/support/jour.rs`), elle arrête l'horloge sur cet instant ; vide ou blanche, elle vaut absente ; invalide, elle arrête le test. **Depuis la Story 35-5c, la suite la suit** : les montages prennent leur jour d'`aujourd_hui_test()`, et la garde n'admet plus, hors de ses deux sites permanents, aucune forme qui tire le jour d'ailleurs. ⚠️ **Trois exceptions restent, à ne pas prendre pour un oubli de conversion** : (a) **un test que son objet attache au passé réel** (#1125) : dans `invoice_send_email_e2e`, `s671_a_manual_reminder_is_never_dated_before_the_last_of_its_level` date ses rappels des 9 au 11 janvier 2026 (heure d'hiver, `+01:00`, d'où ses mutations) et ne rougit que sous un instant dont le jour de Zurich précède le 2026-01-11 (le second que #1125 y rangeait, `s671_a_reissue_at_lower_fees_replaces_the_level`, suit l'horloge du serveur depuis #2052). Les dix autres tests à dates fixes de 2026 relevés par #1125 (Story 107-1 ; `admin_full_import_e2e::full_import_letters_a_reopened_historical_piece` et `validating_a_backdated_invoice_is_refused_by_the_period_lock`, `invoice_echeancier_e2e::settlement_cancel_blocked_by_closed_lettering`, `project_reports_e2e::project_expenses_cumulative_mode`, `reconciliation_e2e::unreconcile_of_a_closed_lettering_is_refused_in_its_family`, `services_rollout::ac11_a_les_services_lisent_en_lecture_seule`, `supplier_invoice_draft_e2e::the_open_items_document_carries_both_numbers`, `supplier_settlement_cancel_e2e::cancel_blocked_by_closed_lettering`, `kesh-db::supplier_invoices_draft::cancelled_invoice_returns_to_draft` et son jumeau `…_legacy_reversal_dated_today`) suivent maintenant le jour du test et sont verts sous `2026-03-10T23:30:00Z` (la fenêtre vaut pour un jour de Zurich de février 2026 ou après : leurs pièces se datent jusqu'à 55 jours avant le jour du test, et chaque test pose l'exercice qui couvre ses dates ou s'appuie sur celui du décor, 2020-2030) — ceux qui rougissaient **en 2027** sont corrigés depuis la Story 36-7a ; (b) le binaire `lib` de `kesh-db` ne lit pas la variable : le module de tests de `repositories/journal_entries.rs` prend le jour suisse **réel**, lu une seule fois par `setup()` et réemployé par ses tests ; (c) `test_state()`, dans le `mod tests` de `crates/kesh-api/src/middleware/auth.rs:302`, arrête son horloge sur l'heure **réelle** : un `mod tests` de `src` ne lit pas la variable, et ces tests ne datent rien au jour (choix de la Story 35-5a0). La garde « horloge réelle d'un test » de `date_du_jour_garde.rs` tient close la liste des lectures (b) et (c). **Côté specs E2E**, le jour se prend de `todayInZurich()` (`helpers/api-fixtures.ts`), un jour décalé d'`ajouterJoursIso` (`helpers/dates.ts`), sans relire l'horloge ; `src/lib/shared/utils/local-date-guard.test.ts` parcourt aussi `tests/e2e` et n'y admet que trois sites, nommés (la Story 36-10 a retiré le jour UTC d'`audit-log.spec.ts` ; le troisième, la sonde d'horloge `horloge-sonde.spec.ts`, vient de la Story 36-7a). **Depuis la Story 36-10, une famille de plus dans `date_du_jour_garde.rs`, « jour d'un instant enregistré »** : `DATE(` en SQL et `.date()` en Rust, sur `crates/*/src`, en liste close — le jour de Zurich d'un instant se prend par `jour_suisse`, et les instants qui bornent un jour de Zurich par `debut_du_jour_suisse` et `fin_du_jour_suisse` (`kesh-core/src/horloge.rs`). `KESH_TEST_INSTANT` est **sans effet sur le binaire servi** : `main.rs` construit l'horloge réelle et ne la lit jamais (garde `crates/kesh-api/tests/date_du_jour_garde.rs`). **Ce que la variable ne couvre pas** (Story 36-7a) : le binaire servi, le runner Playwright (`todayInZurich()` lit l'heure du processus Node), le navigateur, Vitest, et les deux modules de tests de `src` des exceptions (b) et (c) ; pour jouer ceux-là dans une autre année, voir § *Les tests dans une autre année* ci-dessous. Depuis la Story 35-5a, la date du jour de l'horloge est **le jour de Zurich** (`kesh_core::horloge::jour_suisse`) : `KESH_TEST_INSTANT="$(date -u +%F)T23:30:00Z"` reproduit de jour la nuit suisse (serveur et montages au lendemain ; MariaDB au jour UTC et le module de tests de `journal_entries.rs` au jour réel), ce qui fait rougir tout test qui mêle les deux jours.

**Angle mort assumé : le passage de minuit à Zurich** (#1140, #1141, #1205). Un test qui franchit minuit à Zurich pendant son déroulement — le 31 décembre pour l'année — peut mélanger deux jours : celui qu'il a lu pour son montage et celui que le serveur lit ensuite, ou deux lectures d'`aujourd_hui_test()` d'un même montage. La fenêtre vaut la durée du test qui la franchit, et la confusion d'années (#1205) n'existe que le 31 décembre ; rien n'y est faussé dans les comptes ni les données. Le franchissement se reproduit, mais pas avec `KESH_TEST_INSTANT`, qui fige l'instant : sous une horloge de processus qui avance (la recette `faketime` ci-dessous, partie quelques secondes avant minuit à Zurich), ou avec une horloge d'état qui avance entre deux lectures (`state.horloge`). Le remède — lire l'instant **une fois par test ou par montage** (`const jour = todayInZurich()` côté Playwright, une lecture d'`aujourd_hui_test()` côté Rust), déjà la pratique de certains tests — n'est pas appliqué **par décision** (« les cas rares s'écrivent, ils ne se codent pas »), non par impossibilité ; une mémoire **par binaire** serait fausse, un binaire `cargo test` tournant plusieurs minutes. Un rouge isolé à cette heure se rejoue.

**Les tests dans une autre année** (Story 36-7a, #1125). Un montage prend ses années du jour du test (N = l'année d'`aujourd_hui_test()`) : l'exercice couvre N-1 et N, les pièces passées se datent en N-1, l'opération du jour garde `aujourd_hui_test()` ; une date que borne un verrou glissant suit le jour (`jours_avant(k)`) ; une échéance témoin est postérieure au jour. Un montage qui suit cette règle reste juste jusqu'au 2029-12-31 (l'exercice de la base de dev court de 2020 à 2030) ; **la suite**, elle, n'a été relevée verte que sous les instants nommés ci-dessous (Story 36-7a : heure réelle du 2026-11-15 ; **rejouée le 2026-12-16 par la Story 107-1** : heure réelle, `2027-01-04T10:00:00Z`, `2026-12-31T23:30:00Z` et `2029-06-15T10:00:00Z`, 7673 tests Rust ; `2028-01-15T10:00:00Z` sur les neuf binaires que la story touche seulement, 411 tests ; plus Vitest sous `2027-01-04T10:00:00Z`, 428 fichiers et 7545 tests, avec le préchargement `scripts/date-decalee.mjs` dans sa forme livrée) — un autre jour, une fin de mois ou un 29 février, n'est pas établi. **Garde de la fin de l'exercice du décor** (#1197) : `kesh-db::test_fixtures::tests::l_exercice_du_decor_tient_encore_un_an` lit l'horloge **réelle** (`Utc::now()`, sans `KESH_TEST_INSTANT`, donc la recette de 2029 sous la variable passe) et rougit à partir du **2029-01-01**, un an avant la fin de l'exercice 2020-2030 du décor ; elle rougit aussi sous une recette `faketime` partie d'un instant de 2029 ou après. Marche à suivre : élargir l'exercice du décor (`test_fixtures.rs`, `scripts/seed-dev-db.sql`, les specs et tests qui citent 2020 ou 2030) et reculer sa date. C'est une lecture assumée de l'horloge réelle, que la famille 3 de `date_du_jour_garde.rs` ne voit pas (elle ne cible que `jour_suisse` et `HorlogeFixe`). Trois recettes, hors gate, à jouer avant chaque fin d'année N (instants relatifs à N ; ceux de 2026-2027 en exemple) :

- **nextest, sous `KESH_TEST_INSTANT`** — toute la suite Rust qui lit la variable : `KESH_TEST_INSTANT=<premier jour ouvré de N+1>T10:00:00Z scripts/test-fast.sh --ci` (exemple pour N = 2026 : `2027-01-04T10:00:00Z`), et de même sous la nuit du 1er janvier, `<N>-12-31T23:30:00Z` (jour suisse N+1, jour UTC N), sous une année plus lointaine (`2029-06-15T10:00:00Z`) et sous le mois de janvier d'une année suivante (`2028-01-15T10:00:00Z` : les pièces à 55 jours tombent alors en décembre N-1). Un instant **antérieur** au jour réel ne teste pas l'année suivante : il teste les dates fixes (exception (a)).
- **nextest et E2E, sous une horloge de processus** (libfaketime, paquet `faketime`) — pour ce que la variable ne couvre pas. Le verrou et `mem-guard` restent à l'heure réelle, `faketime` vient en dernier. ⛔ **Ni `cargo` ni `rustc` ne tournent sous faketime** : constaté le 2026-11-16, `cargo nextest run` lancé sous libfaketime appelle `rustc --print target-libdir` puis `rustc --version`, qui se bloquent sur un futex (0 % CPU) — un run a tenu ainsi le verrou de la voie de base sept heures. Les binaires de test s'archivent donc à l'heure réelle, et l'archive s'exécute sous faketime par `cargo-nextest` appelé **directement** (sans `cargo`), extraite hors de `/tmp` (le tmpfs refuse l'archive entière, « Disk quota exceeded »), `FAKETIME_SKIP_CMDS=rustc,cargo` en seconde défense, **borné par `timeout`** :

  ```sh
  cargo nextest archive --workspace --profile ci --archive-file target/annee.tar.zst   # à l'heure réelle
  flock <verrou> timeout 1800 env TZ=Europe/Zurich NO_FAKE_STAT=1 FAKETIME_SKIP_CMDS=rustc,cargo \
    faketime --exclude-monotonic -f '@2027-01-04 11:00:00' \
    cargo-nextest nextest run --archive-file target/annee.tar.zst \
      --extract-to target/annee-extract --extract-overwrite --workspace-remap "$PWD" --profile ci --no-fail-fast
  ```

  `-f '@…'` fait partir l'horloge de l'instant donné (exemple pour N = 2026), qui avance ; `TZ=Europe/Zurich` fixe le fuseau où il se lit ; `--exclude-monotonic` laisse réels les délais de tokio ; `NO_FAKE_STAT=1` laisse réelles les dates des fichiers. **Plus de rouge d'horloge sous cette recette pour les tests d'expiration** (Story 112-3, #1208, #1209, rejoués le 2026-12-21 à l'heure réelle, sous `KESH_TEST_INSTANT=2027-01-04T10:00:00Z` et sous la recette ci-dessus à `@2027-01-04 11:00:00`, 78 tests verts dans chacun des trois modes) : les cinq tests qui calculaient l'échéance par l'horloge du processus pendant que `NOW(3)` de MariaDB, restée à l'heure réelle, la jugeait (`refresh_tokens_repository` ×2, `password_reset_tokens_repository::expired_token_is_not_valid`, `password_recovery_e2e::expired_token_returns_generic_400`, `cles_mcp_e2e::cle_expiree_refusee`) posent maintenant leur échéance par la base (`test_fixtures::echeance_par_la_base`), et `admin_auto_backup_e2e::partiels_residuels_supprimes` date son `.partial` récent à l'horloge du processus, celle que compare `supprimer_les_partiels_ages`. **Inventaire des autres échéances passées** posées par l'horloge du processus (#1208), jugées par l'horloge Rust et non par `NOW(3)`, donc hors de la classe : `auth_e2e.rs` (`:1246`, `:1759`), `remember_device_e2e.rs` (`:350`, `:609`, `:885`), `session_idle_e2e.rs` (`:467`, `:549`), `refresh_tokens_repository.rs` (`:615`) ; la route de rafraîchissement passe par `find_by_token_include_revoked`, et `set_idle_deadline` et `revoke_remembered_in_tx` reçoivent l'instant en paramètre. D'après le relevé du 2026-12-16 (Story 107-1), **moins les six tests corrigés ici** — la suite entière n'a **pas** été rejouée sous `faketime` depuis, ni depuis l'entrée de la 0.27.0 (2026-12-18) et des epics de TVA (2026-12-19) —, un seul rouge Rust était attendu sous cette recette : `kesh-db::gate_ci_script::gate_ci_script_rejoue_la_commande_de_la_ci_dans_un_environnement_ferme`, dont les cas « journal plein » et `/dev/zero` n'obtiennent plus le message attendu sous libfaketime ; vert à l'heure réelle et sous `KESH_TEST_INSTANT` (rejeu isolé, deux fois dans chaque mode). Côté E2E, `audit-log.spec.ts:56` rougissait de même, l'entrée du journal d'audit étant datée par MariaDB (`created_at … DEFAULT CURRENT_TIMESTAMP(3)`) et la spec la filtrant au jour du runner décalé : elle filtre maintenant sur le jour de Zurich de l'entrée elle-même, lue à `GET /api/v1/audit-log` (Story 112-3, #1210) ; rejouée seule le 2026-12-21, runner sous `@2027-01-04 11:00:00` et backend à l'heure réelle, l'ancienne spec rougit et la nouvelle passe. Pour l'E2E, le binaire `kesh-api` et le frontend se construisent à l'heure réelle ; seuls le backend lancé (`target/debug/kesh-api`, montage de § *Prérequis Playwright local*) et le runner (`npx playwright test`, qui lance le navigateur) passent sous la même commande, chacun borné par `timeout` ; **la garde de locale de `global-setup.ts` lance `locale -a`, qui se bloque sous libfaketime** (futex, 0 % CPU, malgré `FAKETIME_SKIP_CMDS=…,locale`) : placer en tête du `PATH` du runner un script `locale` qui retire `LD_PRELOAD`, `FAKETIME` et `FAKETIME_SHARED` avant d'exécuter `/usr/bin/locale "$@"` ; **sous cette recette complète, seize specs diffèrent de l'heure réelle** (relevé du 2026-12-16, **avant** la correction de `audit-log.spec.ts:56` ci-dessus, qui en faisait partie et que ce relevé n'a pas rejouée : 52 min contre 32 à l'heure réelle ; quinze rougissent et une, `supplier-documents.spec.ts:413`, est sautée ; onze repassent seules sous faketime, dont `account-links.spec.ts:810` et `reports-navigation.spec.ts:247`, qui ont rougi à leur premier rejeu seul avant de repasser : instables sous faketime, pas seulement lentes ; trois — `account-links.spec.ts:1015`, `supplier-documents.spec.ts:378` et `:413` — rougissent aussi seules à l'heure réelle, par dépendance aux specs qui les précèdent ; une seule rougit à coup sûr sous faketime et jamais à l'heure réelle, `invoice-create-unknown-outcome.spec.ts:81`, qui rougit encore sous faketime au jour réel, mais avec une horloge de processus **30 minutes en avance** sur l'heure réelle et sur MariaDB : l'année n'y est pour rien, la cause n'est pas établie) ; jouer d'abord seule la sonde `tests/e2e/horloge-sonde.spec.ts`, **avec `KESH_SONDE_JOUR_ATTENDU=<jour suisse de l'instant>`** (`AAAA-MM-JJ`, le jour à Zurich, qui diffère du jour UTC pour un instant de nuit) dans l'environnement du runner : elle exige alors que serveur, runner et navigateur disent ce jour-là, et publie les trois jours (ligne `horloge-sonde : {…}` de la console). Sans la variable, elle ne vérifie que leur **accord** — que trois horloges restées au jour réel satisfont aussi : son vert seul ne prouve pas le décalage. ⚠️ MariaDB, en conteneur, reste à l'heure réelle (`NOW()`, `CURRENT_TIMESTAMP`, `UTC_TIMESTAMP()`) : un rouge ne s'y rattache que prouvé (la ligne SQL qui lit l'heure de la base, et un rejeu qui montre que le rouge tient à l'écart).
- **Vitest, sous un préchargement Node** qui décale `Date` (`NODE_OPTIONS="--import <fichier>"`, fichier : `scripts/date-decalee.mjs`, commande ci-dessous) : Vitest ne lit pas `KESH_TEST_INSTANT` ; un test qui arrête lui-même l'horloge (`vi.useFakeTimers()`, `vi.setSystemTime`, `pinClock`) n'en dépend pas.

Le préchargement de Vitest est outillé dans le dépôt, `scripts/date-decalee.mjs` (Story 107-1), et se joue ainsi, depuis `frontend/`, sous `mem-guard` :

```sh
KESH_TEST_INSTANT_JS=2027-01-04T10:00:00Z NODE_OPTIONS="--import $PWD/../scripts/date-decalee.mjs" npm run test:unit
```

(chemin **absolu** du fichier ; sans la variable, il ne fait rien). Avant de s'y fier, une sonde positive : un test jetable qui exige `new Date().getUTCFullYear()` rend 2027 avec la variable et 2026 sans. Les autres recettes (nextest sous faketime, E2E sous faketime) restent des commandes à écrire à la main d'après ce qui précède ; leurs scripts de relevé de la Story 107-1 vivent hors dépôt, sous `kesh-gate-logs/e1071/`.

Lancer la suite :

```bash
# DB MariaDB de dev démarrée (docker compose -f docker-compose.dev.yml up -d mariadb, depuis le dépôt principal)
# Utilisateur `kesh`, pas `root` : le test ne doit pas pouvoir dépendre d'un droit que la production n'a pas.
DATABASE_URL="mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci" cargo test -p kesh-api --tests
```

## Pattern Playwright : `seedTestState` via endpoint gated

Playwright partage une seule DB MariaDB entre toutes les specs — pas d'équivalent de `sqlx::test` éphémère per-test. La solution Story 6.4 : un endpoint **runtime** `POST /api/v1/_test/seed` qui truncate la DB puis re-seed, exposé **uniquement si `KESH_TEST_MODE=true`** dans l'env du backend.

```ts
// frontend/tests/e2e/homepage-settings.spec.ts
import { test, expect } from '@playwright/test';
import { seedTestState } from './helpers/test-state';

test.beforeAll(async () => {
  await seedTestState('with-company');
});

test('homepage affiche la company seedée', async ({ page }) => {
  await page.goto('/login');
  await page.fill('#username', 'admin');
  await page.fill('#password', 'admin123');
  await page.click('button[type="submit"]');
  await expect(page).toHaveURL('/');
});
```

### Les 4 presets

| Preset | Contenu | Usage typique |
|---|---|---|
| `fresh` | DB vidée, user `changeme/changeme` seul | `onboarding.spec.ts`, `onboarding-path-b.spec.ts`, `onboarding-motif.spec.ts` |
| `post-onboarding` | fresh + `admin/admin123` + company + fiscal_year + 5 accounts + company_invoice_settings + `onboarding_state.step_completed = 10` | alias sémantique de `with-company` |
| `with-company` | **identique** à `post-onboarding` (même code path) | toutes les specs admin (`auth`, `accounts`, `contacts`, `products`, `invoices`, `journal-entries`, `users`, `homepage-settings`, `mode-expert`) |
| `with-data` | `with-company` + 1 contact `'CI Contact SA'` + 1 product `'CI Product'` | `invoices_echeancier.spec.ts` (les factures sont créées dynamiquement par le spec — **pas de facture pré-seedée**) |

### Choix `beforeAll` vs `beforeEach`

| Cas | Hook | Raison |
|---|---|---|
| State singleton muté par chaque test (ex: `onboarding_state.step_completed`) | `beforeEach` | Chaque test doit re-partir de zéro, la mutation est irréversible dans le run. |
| Mutations scopées à des rows individuelles (contact, product, etc.) | `beforeAll` | Les tests utilisent des suffixes uniques (`Date.now()`) — pas de collision. |

## Prouver qu'un message n'a pas paru (#1989)

**Pour prouver qu'un message n'a pas paru, attendre l'événement qui devrait le produire, puis lire une seule fois** : `aucunToast` (toasts, éventuellement par `type` ou par `texte`) et `aucunElement` (tout autre locator, par exemple `getByRole('alert')`), de `frontend/tests/e2e/helpers/toasts.ts`. Modèle : `company-name-header.spec.ts` (#1588).

- **On attend la disparition** d'un toast qu'on a vu (`toHaveCount(0, { timeout })`) ; on ne **prouve pas son absence** d'un coup par un `toHaveCount(0)` nu : il réessaie jusqu'au délai de l'assertion (5 s) et se satisfait d'un toast passager (succès et information : 4 s, avertissement : 6 s ; l'erreur est durable, `notify.ts`). Une attente de disparition légitime porte, à la ligne qui précède, le commentaire `// attend la disparition d'un toast vu`.
- **Aucun `.catch` sur une assertion** : il avale l'échec, le contrôle ne rougit jamais.
- **À la revue de code**, d'une story qui touche `frontend/tests/e2e`, rejouer ces deux commandes, qui **listent** les sites touchant un toast (elles ne jugent pas) ; le relecteur lit chaque site et, quand le locator est tenu par une variable ou une constante, suit ses emplois jusqu'à l'`expect` :

  ```sh
  grep -rn "data-sonner-toast" frontend/tests/e2e
  grep -rnE "\b(TOAST|TOAST_ERREUR)\b" frontend/tests/e2e   # emplois des constantes de locator
  ```

  Angle mort : un toast désigné sans le jeton `data-sonner-toast` (rôle ARIA, classe CSS, `getByLabel(/Notifications/)`) n'est pas listé.

## Sécurité : le gate `KESH_TEST_MODE`

L'endpoint `/api/v1/_test/*` est une porte ouverte sur la DB complète (truncate + re-seed). Sa sécurité repose sur **trois couches** :

1. **Gate runtime dans `build_router`** : les routes ne sont montées que si `config.test_mode == true`. Une requête POST vers `/api/v1/_test/seed` avec `test_mode=false` retombe sur le fallback `ServeDir` → `404 Not Found` ou `405 Method Not Allowed` (jamais 200). Vérifié par les tests `test_endpoints_e2e::seed_endpoint_not_available_when_test_mode_off`.
2. **Refus de démarrage si bind non-loopback** : `Config::from_env()` retourne `ConfigError::TestModeWithPublicBind` si `KESH_TEST_MODE=true` **et** `KESH_HOST ∉ {127.0.0.1, ::1, localhost}`. Le binaire exit 1 avec un message explicite avant même d'écouter.
3. **`0.0.0.0` explicitement rejeté** : pas accepté comme alias loopback. Raison : en Docker avec `-p 80:80`, un container qui bind `0.0.0.0` en interne expose le port sur le réseau hôte — l'endpoint `/api/v1/_test/*` deviendrait accessible publiquement. La CI et `docker-compose.dev.yml` **doivent** utiliser `KESH_HOST=127.0.0.1` quand `KESH_TEST_MODE=true`.

Le défaut applicatif de `KESH_HOST` est passé de `0.0.0.0` à `127.0.0.1` (Story 6.4 T7.6) — sécurité par défaut, opt-in explicite pour bind public en prod.

## Prérequis Playwright local

⚠️ **`playwright.config.ts` n'a PAS de `webServer`** — rien n'est démarré automatiquement, ni le backend ni le frontend. Playwright tape directement le backend, qui sert la SPA buildée via `KESH_STATIC_DIR` ; `baseURL` vaut `process.env.KESH_BACKEND_URL ?? 'http://127.0.0.1'`.

*(Cette section décrivait jusqu'au 2026-08-12 un `webServer` lançant `npm run preview` sur `:4173`. Il n'existe pas — `grep -c webServer frontend/playwright.config.ts` rend **0**. Une recette fausse coûte plus cher qu'une recette absente : on la suit, elle échoue, et on cherche la panne ailleurs.)*

**Recette minimale** (deux terminaux) :

```bash
# Terminal 1 : DB + frontend buildé + backend qui sert les deux
docker compose -f docker-compose.dev.yml up -d mariadb   # depuis le dépôt principal, jamais un worktree
cd /path/to/kesh
(cd frontend && npm run build)          # KESH_STATIC_DIR pointe sur le résultat
mkdir -p /tmp/kesh-e2e/inbox /tmp/kesh-e2e/documents /tmp/kesh-e2e/backup
KESH_TEST_MODE=true KESH_HOST=127.0.0.1 KESH_COOKIE_SECURE=false \
  KESH_PORT=3000 KESH_STATIC_DIR="$PWD/frontend/build" \
  KESH_INBOX_DIR=/tmp/kesh-e2e/inbox KESH_DOCUMENTS_DIR=/tmp/kesh-e2e/documents \
  KESH_ADMIN_BACKUP_DIR=/tmp/kesh-e2e/backup \
  KESH_ADMIN_USERNAME=admin KESH_ADMIN_PASSWORD=e2e-admin-password-12chars \
  KESH_SMTP_HOST=smtp.invalid KESH_SMTP_USER=e2e \
  KESH_SMTP_PASSWORD=e2e KESH_SMTP_FROM=kesh@example.invalid \
  DATABASE_URL="mysql://kesh:kesh_dev@127.0.0.1:3306/kesh_e2e" \
  KESH_JWT_SECRET="dev-secret-at-least-32-bytes-long-for-testing" \
  cargo run -p kesh-api

# Terminal 2 : Playwright — la locale fr_CH.UTF-8 doit être INSTALLÉE (voir ci-dessous)
cd frontend
LANG=fr_CH.UTF-8 KESH_TEST_MODE=true PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64 \
  KESH_BACKEND_URL=http://127.0.0.1:3000 npm run test:e2e
```

⚠️ **Les deux ajouts ci-dessus manquaient à cette recette, et chacun produit des
échecs qui ne ressemblent pas à un défaut de montage.**

- **Les quatre `KESH_SMTP_*` côté backend** : sans elles, `/health.smtpConfigured`
  est `false`, `GET /_test/sent-emails` rend **400**, et les specs d'e-mail
  échouent — puis *entraînent* des cascades de timeouts sur la page de login qui
  n'ont plus rien à voir avec la cause. Mesuré le 2026-08-24 : **44 échecs sans
  ces variables, 16 avec**. Les valeurs sont factices ; en `KESH_TEST_MODE` le
  boot substitue un `MockMailer` capturant (aucun envoi réel).
- **`KESH_TEST_MODE=true` côté RUNNER** (et pas seulement côté backend) :
  `xss-token-protection.spec.ts` lit `process.env.KESH_TEST_MODE` **dans
  Playwright** pour savoir s'il doit exiger `Secure` sur le cookie d'accès. Sans
  la variable, il l'exige alors que `KESH_COOKIE_SECURE=false` — obligatoire en
  HTTP local — l'interdit. **Éprouvé par mutation** : sans elle `1 failed / 2
  passed`, avec elle `3 passed`.

⚠️ **`KESH_INBOX_DIR` et `KESH_DOCUMENTS_DIR` ne sont pas facultatifs non plus, et leur absence
ne ressemble PAS à un problème de configuration.** Leurs défauts sont `/data/inbox` et
`/data/documents` — des chemins de volume Docker, inaccessibles sur un poste de dev. Le backend
démarre quand même, `/health` répond `ok`, et l'échec ne se voit qu'à l'exécution :
`internal: inbox import: racine inbox: Permission denied (os error 13)` dans le log du backend, et
côté Playwright un simple `getByTestId('inbox-import-report')` introuvable. On cherche alors la panne
dans le frontend, qui n'y est pour rien.

Depuis la Story 25-6-b (#387), **tout téléchargement de PDF de facture écrit dans
`KESH_DOCUMENTS_DIR`** (le PDF y est figé au premier rendu) : sans un répertoire inscriptible, il
répond `500` et toutes les specs qui téléchargent un PDF de facture rougissent
(`invoice-frozen-pdf`, `invoices`, `invoice-send-email`). Les fichiers figés persistent d'une
exécution à l'autre : une spec qui en dépend crée sa propre facture.

Sans ces deux variables, `inbox-import.spec.ts` rend **1 échec et 2 tests skippés** ; avec elles,
**3 passés** — le round-trip complet de l'import de factures fournisseurs. Les deux se corrigent
ensemble : `documents` n'apparaît qu'une fois `inbox` réglé, chaque erreur masquant la suivante.

*(Relevé le 2026-08-20 au gate E2E de la story 23-3. La recette ci-dessus était incomplète depuis
qu'elle existe, et l'écart se lisait comme une régression de branche : 182 passés contre les 183
déclarés à l'implémentation.)*

⚠️ **La locale `fr_CH.UTF-8` doit être installée sur le poste, et son absence ne se signalait
pas.** Le runner se lance sous `LANG=fr_CH.UTF-8` : sous `C.UTF-8`, Chromium affiche les champs
de date en MM/JJ et `date-filtre-frappe.spec.ts` rougit (KF-064, #1278). Mais une `LANG` qui
nomme une locale **absente** est pire qu'aucune : la glibc retombe en locale C (ASCII), et
Chromium, qui en hérite, **ignore sans erreur** un `setInputFiles` dont le chemin n'est pas ASCII
— `input.files` reste vide, aucun évènement `change`. Les deux tests de
`backup-restore-new-install.spec.ts` qui déposent leur sauvegarde sous `testInfo.outputPath()`
(dossier nommé d'après le titre, « … après l’import », « … quitter l’écran ») attendaient alors
120 s un bouton d'import qui ne s'activait jamais (KF-065, #1282). Installer et contrôler
(Debian, Ubuntu) :

```sh
sudo locale-gen fr_CH.UTF-8
locale -a | grep -i fr_ch        # doit rendre fr_CH.utf8
```

**Garde** : `global-setup.ts` appelle `verifierLocaleInstallee()` (`tests/e2e/helpers/locale.ts`)
avant tout appel au backend. Si `LC_ALL`, `LC_CTYPE` ou `LANG` nomme une locale absente de
`locale -a`, la suite s'arrête avec la commande d'installation. Elle ne dit rien quand la variable
est absente ou vaut `C`, `POSIX` ou `C.UTF-8` (le cas de la CI, dont le job `e2e-smoke` ne fixe
aucune locale), ni quand `locale -a` n'existe pas (simple avertissement).

**Le runner lit ces deux dossiers lui-même, et ne saute plus rien** (Story 30-2a, #685).
`inbox-import.spec.ts` et `supplier-documents.spec.ts` déposent leurs fichiers dans le dossier
d'import et vérifient l'archivage : ils lisent `KESH_INBOX_DIR` et `KESH_DOCUMENTS_DIR` **dans
l'environnement du runner**, avec pour défauts **ceux de la recette ci-dessus**
(`/tmp/kesh-e2e/inbox`, `/tmp/kesh-e2e/documents` — module `tests/e2e/helpers/inbox.ts`). La
recette suivie à la lettre suffit donc, sans variable côté runner ; un backend lancé avec d'autres
dossiers (un worktree a les siens, `docs/agents-orchestration.md` § 4) exige de passer **les mêmes
valeurs** au runner. Les deux specs n'ont **aucun `test.skip`** — le fallback « skip » qui laissait
`inbox-import.spec.ts` se taire sans `KESH_INBOX_DIR` a disparu :

- un dossier absent ou non inscriptible fait **échouer** le `beforeAll`, message nommant la
  variable et le chemin ;
- une **poignée de main** dépose un fichier sonde, lance l'import, et échoue avec « le runner et
  le backend n'utilisent pas le même KESH_INBOX_DIR » si la sonde n'est pas dans `accepted[]`.

Les fixtures sont synthétiques (les deux PNG à QR de `fixtures/`, un PNG et un PDF minimaux en
constantes du module) ; chaque parcours dépose sa propre copie, rendue unique par un suffixe après
la fin logique du fichier. Le bloc de recette du `CLAUDE.md` n'a pas changé : la recette est la
même.

**Le build du frontend n'est pas facultatif** : sans lui, `KESH_STATIC_DIR` pointe sur un répertoire vide et chaque navigation rend un 404 que rien n'explique.

⚠️ **La suite E2E ne s'exécute QU'EN FRANÇAIS, et c'est un angle mort du dispositif.** Le seed
crée une société en `langues FR/FR` (cf. § *Seed CI* ci-dessus) et rien ne rejoue la suite dans une
autre locale. **Conséquence directe** : un sélecteur figé sur un libellé traduit reste vert tant
que le français ne change pas — et ne casse qu'en production, dans la langue de l'utilisateur.

Le cas s'est présenté, et il est instructif : `has-text("Administration")` (5 occurrences dans
3 fichiers) ciblait le groupe de navigation par son texte. Le libellé est **identique en français,
en allemand et en anglais** ; il ne diffère qu'en **italien** (`Amministrazione`). Ce sélecteur
serait donc resté vert dans trois langues sur quatre, et personne n'aurait rien vu. Il a été trouvé
par un **grep du symptôme**, pas par la suite — celle-ci en était structurellement incapable.

**Règle qui en découle** : un sélecteur E2E ne se fige jamais sur un libellé traduit, `data-testid`
sans exception. Ne pas compter sur la suite pour le rattraper : elle ne le peut pas.

✅ **Cette règle n'est plus une simple discipline : une garde la tient** —
`src/lib/shared/e2e-selecteurs-traduits.test.ts`, livrée le 2026-08-24 (option 2 de KF-043,
arbitrage du Project Lead). Elle lit `tests/e2e/**/*.spec.ts` et relève les sélecteurs qui
**localisent** par texte — `getByText`, `getByLabel`, `getByPlaceholder`, `has-text(…)`,
`getByRole(…, { name: '…' })` — quand la chaîne ressemble à du français.

⚠️ **Elle est née PLEINE, et c'est délibéré** : le relevé initial rend 101 occurrences, soit
**43 couples (fichier, libellé) distincts** sur 14 fichiers, tolérés nommément dans
`DETTE_CONNUE`. Sa fonction n'est pas de résorber cette dette mais **d'empêcher qu'elle
grossisse** — un sélecteur neuf figé sur du français rougit au gate. La liste est
**décroissante par construction** : une entrée qui ne correspond plus à aucun site fait échouer
la garde. **Ne jamais l'allonger pour faire passer un gate** — c'est le seul usage qu'elle ne
doit pas avoir.

⚠️ **Ce qu'elle NE prouve PAS** : que l'application soit juste en italien. Aucune analyse
statique ne le peut. Ce qu'elle rend vérifiable est que **la suite cesse de dépendre des
libellés**, condition préalable à tout rejeu dans une seconde locale (option 3, non retenue).
Les **assertions** de contenu (`toContainText`, `toHaveText`) sont délibérément hors périmètre :
vérifier ce qui s'affiche est l'objet même d'un test. Les sélecteurs par **regex** restent un
angle mort assumé.

*Historique de la décision* : **[KF-043 (#326)](https://github.com/guycorbaz/kesh/issues/326)**
tient le sujet ouvert et pose les trois options : ne rien faire, une **garde statique** qui refuse
un sélecteur français dans `tests/e2e/` (même patron que `i18n-libelle-en-dur.test.ts`, qui lit les
sources), ou un run dans une seconde locale. L'arbitrage revient au Project Lead.

*(Écrit le 2026-08-21, passe 3 de revue de la story 23-3b. ⚠️ Une passe antérieure avait neutralisé
ce constat en affirmant que « `CLAUDE.md` le documente comme un angle mort connu » — **il ne le
documentait pas**, et l'angle mort n'était écrit nulle part. Une réfutation qui s'appuie sur une
source inexistante enterre le finding qu'elle prétend traiter.)*

⚠️ **La suite locale n'est pas verte, et ce n'est pas une régression** : des tests échouent aussi sur `main`. **Mais leur nombre était très surestimé, et ça a coûté cher.** Ce paragraphe annonçait « une quarantaine » ; recompté le 2026-08-24 **avec le montage complet ci-dessus**, `main` en rend **15** — et v0.11.0, avant les correctifs de [#107], en rendait **32**. L'écart venait des variables manquantes de la recette : sans elles, on mesure **44**. ⚠️ **Un bruit de fond surestimé n'est pas un détail de documentation : il rend invisibles les défauts qu'il recouvre.** Les six échecs des KF-047 à KF-050 dormaient sous ce chiffre, dont une bannière de mode dégradé qui ne s'affiche peut-être plus quand la base tombe. **Seul le différentiel branche ↔ `main` se lit** — cf. la mémoire projet `comparer-suite-e2e-branche-vs-main` pour le montage à deux ports et deux bases.

> **`KESH_COOKIE_SECURE=false` est obligatoire en local HTTP** : depuis les
> tokens httpOnly (Story 10-5), les cookies d'auth sont `Secure` par défaut.
> Le navigateur Chromium tolère les cookies Secure sur `127.0.0.1` (loopback),
> mais le **request context** Playwright (`authedApiContext`) ne les envoie
> PAS sur `http://` → tous les tests utilisant l'API échouent en 401.

Le `globalSetup` Playwright (`tests/e2e/global-setup.ts`) appelle `seedTestState('with-company')` une seule fois avant tous les workers — si le backend est éteint ou `KESH_TEST_MODE=false`, il throw avec un message listant les 4 prérequis (backend up, `KESH_TEST_MODE`, `KESH_HOST` loopback, `KESH_BACKEND_URL`).

**Variante recovery de mot de passe** (spec `password-recovery.spec.ts`, Story 17-4e) : la spec comporte **5 scénarios E2E Playwright** et exige un backend **feature-on** — sinon ils sont *skipped* (comportement voulu, message explicite) ; et elle **échoue** franchement si le backend est injoignable (pas de faux vert). Recette :

```bash
KESH_TEST_MODE=true KESH_HOST=127.0.0.1 KESH_PORT=8181 \
  KESH_ADMIN_USERNAME=admin KESH_ADMIN_PASSWORD=e2e-admin-password-12chars \
  KESH_FEATURE_FORGOT_PASSWORD=true KESH_PUBLIC_BASE_URL=http://127.0.0.1:8181 \
  KESH_ADMIN_BACKUP_DIR=/tmp/kesh-e2e/backup \
  KESH_SMTP_HOST=127.0.0.1 KESH_SMTP_PORT=2525 KESH_SMTP_USER=e2e \
  KESH_SMTP_PASSWORD=e2e KESH_SMTP_FROM=kesh@example.invalid \
  DATABASE_URL="mysql://kesh:kesh_dev@127.0.0.1:3306/kesh" \
  KESH_JWT_SECRET="dev-secret-at-least-32-bytes-long-for-testing" \
  cargo run -p kesh-api
# puis : KESH_BACKEND_URL=http://127.0.0.1:8181 npm run test:e2e -- password-recovery
```

Pièges vérifiés sur pièces (17-4e) : la var est `KESH_SMTP_USER` (pas `USERNAME`) ; `KESH_ADMIN_PASSWORD` doit faire ≥ 12 caractères même en test-mode ; choisir un `KESH_PORT` libre (80 demande des privilèges, 8080 est souvent pris). Les valeurs SMTP sont **factices** : le fail-fast boot exige une config complète ; depuis la Story 20-4, en `KESH_TEST_MODE` + SMTP configuré le boot substitue un **MockMailer capturant** (aucun envoi réel, aucune erreur en tâche de fond) — le token de reset est **injecté** via l'endpoint test-mode `POST /api/v1/_test/password-reset-token` `{ "username": … }` → `{ "token": … }`, puis consommé en ouvrant `/reset-password?token=<valeur>` dans le navigateur (ou directement `POST /api/v1/auth/reset-password` `{ "token": …, "newPassword": … }`). Chaque `POST /_test/seed` purge aussi les rate-limiters (login + recovery + **send-email**, Story 20-4) et le **buffer de capture d'e-mails** pour éviter le 429 et les fuites d'état inter-specs. Côté backend Rust, les 14 tests d'intégration `password_recovery_e2e.rs` couvrent les flux complets avec `MockMailer` (aucun SMTP réel en CI).

**E2E envoi de factures par e-mail** (specs `invoice-send-email.spec.ts` + `invoice-send-email-nosmtp.spec.ts`, Story 20-4) : **deux runs séquentiels** avec deux configurations backend opposées.

*Run 1 — round-trip avec capture* (spec principal, 4 tests) : backend `KESH_TEST_MODE=true` **avec vars SMTP factices** → le boot substitue un `MockMailer` au transport réel (log `MockMailer actif`) et expose `GET /api/v1/_test/sent-emails` (non authentifié, comme les autres endpoints `_test`) qui renvoie `{ emails: [{ to, subject, body, fromDisplayName, replyTo, attachmentFilename, attachmentContentType, attachmentSize }] }` :

```bash
KESH_TEST_MODE=true KESH_HOST=127.0.0.1 KESH_PORT=8181 \
  KESH_ADMIN_USERNAME=admin KESH_ADMIN_PASSWORD=e2e-admin-password-12chars \
  KESH_SMTP_HOST=smtp.invalid KESH_SMTP_USER=e2e \
  KESH_SMTP_PASSWORD=e2e KESH_SMTP_FROM=kesh@example.invalid \
  KESH_STATIC_DIR=../frontend/build KESH_COOKIE_SECURE=false \
  KESH_ADMIN_BACKUP_DIR=/tmp/kesh-e2e/backup \
  DATABASE_URL="mysql://kesh:kesh_dev@127.0.0.1:3306/kesh_e2e" \
  KESH_JWT_SECRET="dev-secret-at-least-32-bytes-long-for-testing" \
  cargo run -p kesh-api
# puis : KESH_BACKEND_URL=http://127.0.0.1:8181 npm run test:e2e -- invoice-send-email.spec
```

*Run 2 — fallback zéro-config* (1 test, gaté `KESH_E2E_NO_SMTP=1` sinon *skipped*) : **même commande sans les 4 vars `KESH_SMTP_*`** (→ `/health.smtpConfigured=false`, bouton grisé + tooltip), puis :

```bash
KESH_BACKEND_URL=http://127.0.0.1:8181 KESH_E2E_NO_SMTP=1 \
  npm run test:e2e -- invoice-send-email-nosmtp.spec
```

Le test de fallback vérifie lui-même `/health` et échoue avec un diagnostic si le backend a été lancé avec SMTP (recette inversée) ; symétriquement, le spec principal échoue franchement sur `GET /_test/sent-emails` si le backend n'est pas en mode capture. Rappels : `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64` (Ubuntu 26.04+), DB `kesh_e2e`, et **jamais de pipe sur le runner** (`> log 2>&1; echo EXIT=$?` — un pipe masque l'exit code et tronque la liste des échecs).

Pour surcharger l'URL backend (ex: tests contre un kesh-api distant) :

```bash
KESH_BACKEND_URL=http://localhost:3001 npm run test:e2e
```

### Le serveur de prestataire simulé — `paypal-download.spec.ts` (Story 38-12b)

Le téléchargement par l'API d'un prestataire se joue contre un **serveur simulé commun**
(`frontend/tests/e2e/support/provider-mock.ts`) que la spec lance **dans le runner**, sur le
port de `KESH_E2E_PROVIDER_MOCK_PORT`. Les identifiants se lisant au démarrage, le backend
d'E2E reçoit en plus, au même port :

```bash
# Terminal 1, en plus de la recette ci-dessus (valeurs factices)
  KESH_PAYPAL_1_ACCOUNT='PayPal API E2E' \
  KESH_PAYPAL_1_CLIENT_ID=e2e-client-fictif KESH_PAYPAL_1_SECRET=e2e-secret-fictif \
  KESH_PAYPAL_BASE_URL=http://127.0.0.1:3901 \
# Terminal 2, en plus
  KESH_E2E_PROVIDER_MOCK_PORT=3901
```

`http` n'est admis que vers `127.0.0.1` ou `localhost` (38-12a, AC-1) ; aucun appel ne part
vers PayPal. Le libellé de la série doit être `PayPal API E2E` (ou celui de
`KESH_E2E_PAYPAL_ACCOUNT` côté runner) : la spec crée le compte PayPal de ce libellé, et un
second, `PayPal sans API`, sans série, dans le **même** démarrage. Wise et Stripe ajoutent
leurs routes au même serveur.

**Ignoré connu** : sans `KESH_E2E_PROVIDER_MOCK_PORT`, le test 3 de `paypal-download.spec.ts`
(le téléchargement) est **ignoré**, motif écrit — il ne compte jamais vert ; les tests 1 et 2
(préparation, compte sans identifiants) tournent. Dans une suite complète lancée sans ces
variables, il s'ajoute aux ignorés.

**Stripe — `stripe-download.spec.ts` (Story 40-8b)** : même serveur, routes `stripeMockRoutes`
(`GET /v1/payouts`, `GET /v1/balance_transactions`). Le backend d'E2E reçoit en plus une clé
restreinte **de test** factice (le mode « bac à sable » se lit à son préfixe) :

```bash
# Terminal 1, en plus (valeurs factices)
  KESH_STRIPE_1_ACCOUNT='Stripe API E2E' KESH_STRIPE_1_KEY=rk_test_e2efictif \
  KESH_STRIPE_BASE_URL=http://127.0.0.1:3901 \
```

La spec crée `Stripe API E2E` (ou `KESH_E2E_STRIPE_ACCOUNT`) et `Stripe sans API` ; la clé
attendue par le serveur simulé est `rk_test_e2efictif` (ou `KESH_E2E_STRIPE_KEY`). PayPal et
Stripe peuvent partager le même port : les chemins ne se recouvrent pas, mais **une spec à la
fois** lance le serveur (les deux specs ne tournent pas en parallèle sur le même port).
**Ignoré connu**, de même : sans `KESH_E2E_PROVIDER_MOCK_PORT`, son test 3 est ignoré.

## Les échecs attendus — la suite ne passe PAS au vert, et il faut le savoir

⚠️ **`npm run test:e2e` ne passe PAS au vert : le compte attendu est de 7 à 9 échecs, quelle que
soit l'heure**, plus zéro à deux de la KF-077 dans deux fichiers désignés (formule ci-dessous ; la dépendance à l'heure de la KF-051 a disparu le 2026-10-13,
Story 28-8 — cf. la note historique sous le tableau). Ces échecs sont ATTENDUS.
Sans cette liste, la règle du `CLAUDE.md` — « la suite complète tourne en local avant tout
`git push` » — est **invérifiable** : personne ne peut dire « c'est vert », et chacun doit
re-dériver à la main quels échecs sont connus. Le risque n'est pas le temps perdu, c'est
l'inverse : conclure « ce sont les échecs habituels » sans regarder, et laisser passer une vraie
régression au milieu.

⛔ **Une DOUZAINE d'échecs d'un coup, tous en `page.fill('#username')` : KF-053 ([#478]).**
Observé deux fois le 2026-09-27 (214 / 19, puis 214 / 20). `/login` rend la page SvelteKit
« Erreur 500 — Internal Error » au lieu du formulaire, le backend ne journalise rien, et le run
dure ~14,7 min au lieu de ~9. Les specs touchées changent d'un run à l'autre et **passent toutes
rejouées seules** ; une suite relancée sur base reconstruite revient à la baseline. **Ce n'est pas
une régression — mais cela ne se conclut qu'après le rejeu isolé, jamais au nombre.**

[#478]: https://github.com/guycorbaz/kesh/issues/478

⛔ **`backup-restore-new-install.spec.ts:262` et `:381` au délai de 120 s, bouton
`admin-restore-import-button` désactivé : ce n'est pas un échec attendu, c'est le poste.** La
locale du runner (`LANG`) n'y est pas installée (§ *Prérequis Playwright local*, KF-065, #1282) ;
la garde de `global-setup.ts` l'arrête désormais avant le premier test. Installée, les deux tests
passent.

**Relevé du 2026-08-26** (montage complet de la § précédente, base `kesh_e2e` reconstruite) :

| Test | Cause |
|---|---|
| `mode-expert.spec.ts:26` | KF-029 (#97) |
| `mode-expert.spec.ts:41` | KF-029 (#97) |
| `onboarding-path-b.spec.ts:65` | KF-029 (#97) |
| `onboarding-path-b.spec.ts:92` | KF-029 (#97) |
| `onboarding.spec.ts:57` | KF-029 (#97) |
| `onboarding.spec.ts:77` | KF-029 (#97) |
| `onboarding.spec.ts:150` | KF-029 (#97) |
| **un huitième, VARIABLE** | pollution d'état entre specs — voir ci-dessous |
| `diminutions-codees.spec.ts`, **test VARIABLE** (vu : `:277`) | KF-077 ([#2225]) — intermittente, voir ci-dessous |
| `supplier-invoice-vat-codes.spec.ts`, **test VARIABLE** (vus : `:239`, `:323`) | KF-077 ([#2225]) — intermittente, voir ci-dessous |

[#2225]: https://github.com/guycorbaz/kesh/issues/2225

*2026-10-13, Story 28-8 : malgré son intitulé, ce tableau est la liste **vivante** des échecs
attendus — il a reçu des lignes après le 2026-08-26 ; les deux lignes KF-051 (#421, ex-KF-045)
en sont retirées, le rappel de l'E2E étant daté d'une heure avant l'appel. 2026-11-07, Story 33-9 : la ligne `sidebar-navigation.spec.ts:75` (`:75` à l'époque, `:90` aujourd'hui ; KF-052, #424) en est retirée à son tour, le test attendant désormais l'écriture. 2026-12-24 : les deux lignes KF-077 (#2225) y entrent.*

⚠️ **La KF-077 ([#2225]) — `page.goto('/login')` interrompu, intermittent, cause non établie.**
Dans `diminutions-codees.spec.ts` et `supplier-invoice-vat-codes.spec.ts`, le `page.goto('/login')`
de la fonction `login` est par moments interrompu par une navigation vers
`/login?reason=session_expired`. Environ un test sur quarante dans ces deux fichiers, et le test
touché change d'un passage à l'autre (vus : `diminutions-codees.spec.ts:277`,
`supplier-invoice-vat-codes.spec.ts:239` et `:323`). **Prouvée sur `main`** (`c76a11939`) le
2026-12-24, par quatre rejeux isolés sur le serveur d'exécution : `main-rejeu-2specs`,
`main-rejeu-s1` et `main-rejeu-s2` verts, `main-rejeu-s3` rouge (`:323`) ; leurs journaux sont
hors du dépôt. **La cause n'est pas établie.** Un gate
peut donc porter **zéro à deux échecs de plus, dans ces deux seuls fichiers**, sur ce message ; un
rouge ailleurs, ou sur un autre message dans ces fichiers, n'est pas la KF-077.

⏰ **Note historique — la KF-051 (#421, ex-KF-045), corrigée.** Deux tests,
`invoices.spec.ts` « historique des rappels affiché » et « axe-core sans violations sur la fiche »,
ne rougissaient que le matin : le helper postait un rappel manuel daté de `${today}T12:00:00`, que
la route compare à `Utc::now().naive_utc()` (`dunning_reminders.rs:261`, garde « pas de date d'envoi
future »), si bien qu'avant **12:00 UTC** midi était futur et la route rendait **422**. Corrigée par
la Story 28-8 : le helper date le rappel d'une heure avant l'appel. **Un test qui dépend de l'heure
ne rougit que pour la moitié des gens qui le lancent.**

⏰ **Note historique — la KF-052 (#424), corrigée par la Story 33-9, le 2026-11-07.** Le test est à `sidebar-navigation.spec.ts:90` depuis cette story (`:81` avant elle). Reproduite : rouge dans l'un des deux tirages de suite relevés, ce qui n'est pas une fréquence, `Expected "true"`, `Received null`, et, par une sonde sur le chemin même du test, `null` puis `"true"` 4 à 6 ms plus tard, deux tirages sur cinq. `open` se pose au clic, `toggle` est une tâche, l'écriture la suit, et le test lisait une seule fois entre les deux : il attend désormais la valeur. **La « route d'atterrissage » ci-dessous est réfutée à l'exécution** (la route est `/` à chaque tirage), et le profil « déterministe, échoue seul » n'a pas été retrouvé (cent passages seul, sans rouge). La sonde a aussi montré un vrai défaut, corrigé avec lui : le dépliage automatique écrivait au stockage, contre son commentaire. ⚠️ **Ce qui n'est pas établi** : deux suites complètes après le correctif, sans autre échec que les sept attendus (et vingt passages de la spec seule) sont compatibles avec un défaut de même fréquence ; l'écart entre les deux tirages sur cinq de la sonde et les cent passages sans rouge n'est pas expliqué. La preuve est de forme : le test n'a plus de lecture unique, et sa mutation M1 montre que son attente n'est pas vide. Si ce test rougit de nouveau, ce n'est donc pas forcément une régression de la persistance. Les deux paragraphes suivants restent tels qu'écrits à leur date.

⚠️ **La KF-052 dépend de l'état, pas de l'heure** : le groupe « Administration » s'auto-ouvre
sans persister quand la route active y tombe, et le test suppose le groupe fermé. Elle a **passé
seule** le matin du 2026-08-30 puis **échoué seule** l'après-midi, sur un frontend `main`
inchangé — seule la base `kesh_e2e` avait été reconstruite entre les deux.

⚠️ **Et `sidebar-navigation.spec.ts:75` porte DEUX causes distinctes — seul le rejeu isolé les
sépare.** Il figure ici comme KF-052 *et* dans le relevé de pollution du 11:06 CEST ci-dessous.
La KF-052 est **déterministe** et **échoue rejouée seule** ; la pollution **passe rejouée seule**.
Relevé du 2026-09-11 à 16:23 UTC : le test échoue dans la suite et **passe seul en 828 ms** —
c'était donc la pollution, pas la KF-052. *Lire la liste nominative ne suffit pas à nommer la
cause : sur ce test, elle donne deux réponses, et c'est le rejeu qui tranche.*

⏰ **Note historique — la KF-056 (#931), corrigée par la Story 36-5, le 2026-11-14.** `backup-restore-new-install.spec.ts:140` (l'assistant) et `:262` (*Administration → Restaurer / Importer*) rougissaient parfois sur le compte rendu de l'import : l'import invalide la session au serveur, un battement d'activité parti avant la réponse rendait 401, le renouvellement échouait, et le client effaçait la session et menait à `/login?reason=session_expired` — un défaut du produit, non de la spec. Elle ne figurait dans aucune liste d'échecs attendus ; qu'elle ait été comptée dans les « 0 à 2 de pollution » ci-dessous est une inférence, que rien au dépôt ne confirme. **La preuve** : un test déterministe à la fin du fichier (« KF-056 », `:381`) retient la réponse de l'import dans la page jusqu'à ce qu'un battement forcé ait reçu son 401 — rouge 3 sur 3 avant le correctif (page partie pour `/login?reason=session_expired`), vert 10 sur 10 après ; journaux `kesh-gate-logs/e36-5/repetition-avant-d5-r3.log` et `repetition-apres-d5-r2.log`. Ce test ne passe **pas** par `page.route` + `route.fetch()` : rejouée par Playwright, la requête multipart de l'import arrive au serveur illisible (400) — les deux premières versions du test rougissaient pour cette raison-là, et non pour la KF-056. ⚠️ **Ce qui n'est pas établi** : la répétition de `:140` et `:262`, 30 passages chacun, n'a donné **aucun** rouge **avant** le correctif (`repetition-avant.log`), ni après (`repetition-apres.log`) : elle ne prouve rien par elle-même, et zéro rouge en trente passages est compatible avec un défaut plus rare. Si l'un de ces tests rougit de nouveau sur le compte rendu, ce n'est donc pas forcément la KF-056.

⇒ **Le compte attendu est `7 + 0 à 2 de pollution`**, soit **7 à 9** *(7 à 10 jusqu'au 2026-11-07, avec la KF-052 ; relevé daté : ce qui suit ne change pas)* — la borne basse est 7 parce qu'un run sans aucune pollution est observé (registre de
sprint, 28-4a : « E2E 273 + 7 KF-029 »). *Depuis le 2026-12-24, s'y ajoutent zéro à deux échecs de la KF-077 (#2225), dans `diminutions-codees.spec.ts` et `supplier-invoice-vat-codes.spec.ts` seulement.*

**Relevé du 2026-10-13** (Story 28-8, 22:33 UTC, après 12:00 UTC ; base `kesh_e2e_288` reconstruite) :
**277 passés / 7 échoués / 19 ignorés** — les sept KF-029 seuls, ni KF-052 ni pollution ; `invoices.spec.ts`
« historique des rappels » et « axe-core sur la fiche » passent. Un run après 12:00 UTC ne prouve pas la disparition
du défaut du matin ; la preuve est la mutation (rappel daté une heure **après** l'appel : les deux tests rougissent en
`manual reminder failed: 422`).

**Preuve directe de la KF-051, 2026-10-14** (Story 28-8) : lancement à **00:05:14 UTC** (avant 12:00 UTC ; base
`kesh_e2e_288` reconstruite), `invoices.spec.ts` seul : **23 passés / 0 échoué** (le motif inclut
`supplier-invoices.spec.ts`) ; `:418` « historique des rappels affiché » et `:442` « axe-core sans violations sur la
fiche » passent. Ils échouaient en `422` à cette heure avant la correction.

Deux relevés du 2026-08-30, base `kesh_e2e` reconstruite, tous deux **212 passés / 11 échoués** :

| run | les 7 fixes | KF-045 | pollution — **change d'identité** |
|---|---|---|---|
| 10:42 CEST | ✅ | ✅ | `reconciliation-rules.spec.ts:37`, `reports.spec.ts:306` |
| 11:06 CEST | ✅ | ✅ | `products.spec.ts:166`, `sidebar-navigation.spec.ts:75` |
| 16:13 CEST | ✅ | ❌ *(après 12:00 UTC)* | `reminders.spec.ts:146` — plus **KF-046** |

*KF-045 et KF-046 ont été renumérotées KF-051 et KF-052 le 2026-09-10 ; la première est corrigée par la Story 28-8.*

⚠️ **Les quatre passent rejouées seules.** La pollution n'a donc ni une identité fixe **ni même
un nombre fixe** — la première rédaction parlait d'« un huitième » au singulier, ce qui était
déjà trop précis. **Ne jamais juger un rouge au nombre : le juger fichier par fichier contre les
deux listes nominatives ci-dessus, puis rejouer seul ce qui reste.**

**Le huitième n'a pas d'identité fixe, et c'est l'information utile.** Deux runs complets à
un jour d'intervalle :

| run | le huitième |
|---|---|
| 2026-08-26 | `product-revenue-account.spec.ts:133` — « Votre session a expiré » |
| 2026-08-27 | `invoices_echeancier.spec.ts:100` — une ligne attendue absente du tableau |

**Les deux passent 100 % rejoués seuls.** Un huitième qui change d'identité d'un run à l'autre
n'est pas un défaut de la spec qui rougit : c'est de la **pollution d'état entre specs**, dette
acceptée et documentée en § *« Cleanup entre tests »* (`D-6-4-A` : aucun reset entre tests d'une
même spec). Les specs `onboarding*` y contribuent le plus — elles reseedent la base en
`fresh-install`, et l'ordre d'exécution de Playwright est **alphabétique**.

⚠️ **Une première rédaction de cette section nommait `product-revenue-account.spec.ts:133`
comme s'il s'agissait du huitième, toujours le même.** C'était trop précis, et donc trompeur :
un lecteur voyant rougir une autre spec en aurait conclu à une régression. Corrigé au run du
2026-08-27, qui a rendu un huitième différent.

⚠️ **Le 2026-10-03, l'un de ces « huitièmes » s'est révélé ne PAS être de la pollution.**
`product-revenue-account.spec.ts:133` relisait la liste des produits par l'API **sans attendre**
le POST de création qu'il venait de déclencher : sous la charge de la suite complète, la relecture
partait la première et rendait une liste vide (`Expected: 6, Received: undefined`). Prouvé en
injectant un délai de 1,5 s sur le POST : l'ancien test échoue avec ce message exact, le test
corrigé passe. Corrigé (`fillProductForm` attend la réponse du serveur). *Un test qui passe rejoué
seul n'est pas forcément pollué : il peut aussi être une course que la charge révèle.*

`products.spec.ts:166` (« doublon », bouton *Créer* resté désactivé 30 s — **KF-054, [#498]**), lui,
**n'a pas de cause établie** : ni reproduit en enchaînant les specs voisines, ni sous délai injecté des lectures ou de
la création. D'où, depuis cette date, **`trace: 'retain-on-failure'`** dans `playwright.config.ts`.

⛔ **Avant de rejouer seul un échec, mettre `frontend/test-results/` à l'abri** (`cp -r
frontend/test-results /quelque/part/`) : Playwright vide ce répertoire au lancement, et le rejeu
efface la trace et l'instantané du run qui a échoué — c'est exactement ce qui a privé
`products.spec.ts:166` de diagnostic.

[#498]: https://github.com/guycorbaz/kesh/issues/498

### Comment lire un rouge, dans l'ordre

1. **Comparer les fichiers en échec à la liste ci-dessus.** Un échec hors liste est une
   régression **jusqu'à preuve du contraire**.
2. Pour un échec de la liste, vérifier que la branche ne touche pas le fichier :
   `git log main..HEAD -- <fichier>` doit rendre zéro commit.
3. Pour **tout** huitième échec hors liste, **le rejouer seul** avant toute autre chose. Vert
   seul ⇒ pollution d'état, pas régression. Rouge seul ⇒ régression, et il faut chercher.

⚠️ **Ce tableau se recompte, il ne se recopie pas.** S'il rougit d'un test de plus, la question
n'est pas « faut-il ajuster le nombre ? » mais « **quel** test est apparu, et pourquoi ». Un
tableau ajusté sans être compris redevient exactement le silence qu'il sert à rompre — c'est le
mode d'échec que la § *« Recompter ses propres comptes rendus »* du `CLAUDE.md` décrit pour les
décomptes de story.

*(Consigné le 2026-08-26, au gate de la Story 24-1 : la liste existait dans la tête de qui
lançait la suite, nulle part ailleurs. La KF-029 est ouverte depuis avril ; la traiter reste
une décision distincte, à prendre en rétrospective.)*


### Une cascade de « pool timed out » — la reconnaître, la relever, ne pas la classer sans rejeu (#1666)

⚠️ **Ce paragraphe décrit un symptôme et la veille qui le relève.** Un mécanisme qui produit ce symptôme est établi et corrigé (#1666) : une requête abandonnée pendant la préparation de son instruction (le navigateur coupe la requête en vol, Axum lâche la future) laissait la réponse du serveur dans le flux ; le crochet de restitution du pool la lisait comme la sienne et n'en finissait plus, et la connexion n'était ni rendue ni fermée. Le crochet est borné (`kesh_db::pool::DELAI_REMISE_A_ZERO`) : la connexion est fermée puis remplacée, et le journal du backend porte alors un avertissement dont le message est, mot pour mot (sqlx-core 0.9.1, `pool/connection.rs`), ``error from `after_release` `` — accents graves compris —, suivi du texte de Kesh « remise à zéro de la session non terminée dans le délai : connexion fermée ». Pour le trouver : ``grep -F 'error from `after_release`' backend-e2e.log``, ou `grep -F 'remise à zéro de la session' backend-e2e.log`. Test : `crates/kesh-db/tests/pool_requete_abandonnee.rs`. **Que ce mécanisme soit la cause des cascades relevées, et a fortiori la seule, n'est pas prouvé par rejeu** : une cascade qui reviendrait se relève comme ci-dessous.

- **La reconnaître.** Une suite qui tombait presque entièrement au vert rougit d'un coup, par paquets, sur des specs sans rapport entre elles, et **rejouées seules elles passent**. Le **premier échec** est presque toujours un `page.click` ou une attente de formulaire au délai de 30 s, ou une remise à zéro d'état (`seedTestState`) en erreur 500 ; le premier rouge relevé tient dans le journal du backend **dix à onze secondes après la dernière ligne `login success`** (le délai d'acquisition du pool est de 10 s). Le journal du backend porte alors des `pool timed out while waiting for an open connection` **sous deux formes** : `sqlx: pool timed out…` (niveau ERROR, une route de production) et `db connection unavailable: pool timed out…` (niveau WARN, la même cause rendue en 503) ; une troisième forme, `test_fixtures truncate_all: … pool timed out`, dit que c'est la remise à zéro de l'état qui n'a pas trouvé de connexion. Comptage : `grep -c "pool timed out" backend-e2e.log`. Plusieurs specs de la KF-029 (`mode-expert`, `onboarding*`) ont été vues comme premiers échecs d'une telle cascade : **dans un run en cascade, même leur rouge ne se compte pas comme attendu** ; c'est le run entier qui se rejoue (dernier point ci-dessous). Hors cascade, la table des échecs attendus s'applique telle quelle.
- **Ce qu'il faut relever, pendant la suite et non après.** `scripts/e2e-veille-pool.sh` relève chaque seconde, dans un fichier au nom choisi par l'appelant (`--sortie`, jamais écrasé), `information_schema.processlist` (les sessions de l'utilisateur de la base de l'E2E ; colonnes : horodatage, `processlist`, ID, USER, DB, HOST, COMMAND, TIME, STATE, INFO), `information_schema.innodb_trx` et `Threads_connected`. Le mot de passe se pose dans `MYSQL_PWD` (jamais en argument). `innodb_trx` exige le privilège PROCESS, que `kesh` n'a pas : la veille se connecte en `root` de la base de dev (`--utilisateur root`, `--utilisateur-session kesh` pour les sessions à relever) ; ses requêtes sont des `SELECT`, mais le compte, lui, n'est pas en lecture seule. Lancement : en arrière-plan **avant** le runner Playwright (`MYSQL_PWD=… scripts/e2e-veille-pool.sh --sortie veille.tsv --conteneur kesh-mariadb-dev --utilisateur root --utilisateur-session kesh &`, avec le conteneur de la place de gate employée), puis arrêt par `kill -TERM` du PID de la veille une fois le runner fini ; ou, si l'on connaît le PID du runner, `--pid PID` : la veille s'arrête avec lui. Chaque appel du client SQL est borné à 10 s (`timeout`) : un client bloqué est consigné en `ERREUR` ; le tour en cours finit avant l'arrêt, qui peut donc attendre jusqu'à 30 s si le serveur ne répond plus. Seul `SIGTERM` est garanti (lancée par `&` depuis un shell non interactif, la veille hérite de `SIGINT` ignoré). Pour une enquête, lancer le backend de l'E2E avec `RUST_LOG=info,sqlx::pool=debug` (le harnais ne pose pas cette valeur de lui-même) : le niveau `info` garde les lignes `login success` et les avertissements de `kesh_api`, `sqlx::pool=debug` nomme les acquisitions lentes (une valeur sans niveau par défaut, comme `sqlx=debug,sqlx::pool=debug`, éteindrait le reste du journal). Au premier `pool timed out`, relever dans le fichier de veille, à la seconde du message : les cinq sessions du pool (`INFO`, `TIME`), une transaction ouverte, un `TRUNCATE` en attente de verrou de métadonnées (visible dans le `STATE` du `processlist` : `metadata lock`). Une session en `Sleep` ne suffit pas à elle seule : des `Sleep` de 30 à 50 minutes ont été relevés sans aucune cascade. Le `processlist` est filtré par utilisateur, non par base ; les colonnes `DB` et `HOST` servent à séparer les sessions de deux voies qui partagent le même compte sur un même serveur MariaDB.
- **Mot de passe et contenu du relevé** : la veille prend le mot de passe dans `MYSQL_PWD`, jamais en argument, et ne l'écrit pas au relevé. Le relevé contient en revanche le texte des requêtes en cours de **tout le serveur** visé (`innodb_trx` n'est pas filtré, `processlist` l'est par utilisateur seulement) : ne le lancer que contre la base de dev, et ne pas le publier tel quel.
- **La fusion attend un rejeu isolé.** Un run en cascade ne se compte ni comme « vert » ni comme « échecs attendus » : on le rejoue **au même commit, sur une base neuve, sur une place de gate sans autre exécution lourde**, et c'est ce rejeu qui fait foi. Les rouges de la cascade (`paypal-import.spec.ts:190`, `onboarding-fin.spec.ts:99` et les autres) **n'entrent pas** dans la liste des échecs attendus sans preuve par rejeu, et le relevé de la veille se joint au compte rendu du gate.

## Recette des scripts de sauvegarde Synology

`scripts/synology/kesh-dump.sh` et `scripts/synology/kesh-restore.sh` sont les scripts que le manuel d'administration
fait télécharger sur un NAS Synology (§ *Backup natif sur Synology DSM*). Ils ne tournent dans aucun test Rust ni
Playwright : la garde G16 (`crates/kesh-api/tests/configuration_transmise.rs`) lit leurs invariants, et **seule la
recette les exécute** :

```sh
bash scripts/synology/recette.sh        # depuis la racine du dépôt ; ≈ 2 min ; code 0 = « RECETTE VERTE »
```

Prérequis : `docker` avec le plugin `docker compose` v2, `sqlx` (migrations du dépôt), `python3`, `openssl`, les outils GNU usuels (`sha256sum`, `gzip`, `stat -c`, `od`) et l'image `mariadb:10.11` (tirée au besoin : réseau). Les comptes de départ viennent de `scripts/seed-dev-db.sql` : la recette compare des empreintes, non un nombre fixe. Elle monte un réseau, une MariaDB 10.11 et un projet
compose factice (`kesh-api` qui dort), tous nommés `kesh-recette-synology*`, et les **détruit** à la fin comme à
l'interruption — elle ne touche à aucun autre conteneur, jamais à `kesh-mariadb-dev`. Les comptes et le fichier
d'options sont ceux que le manuel écrit (extraits de ses listings), avec un mot de passe à `@ # ; " \ /` et espace.

Elle prouve, en comparant l'empreinte du **contenu** de la base (schéma et lignes de toutes les tables de base, par
un `mariadb-dump` trié par clé primaire et haché — non `CHECKSUM TABLE`, mesuré instable entre une table vivante et
la même table rechargée) et une ligne `Compte é € 😀` octet par octet :

- **dump** : empreinte, droits 700/600, aucun `.tmp`, toutes les tables ; `--defaults-extra-file` refusé hors de la
  première place ; dump raté (réseau, mot de passe), vide ou sous verrou refusé, sans perte du précédent ni fichier
  vide ;
- **garde de `kesh-restore.sh`** contre un faux `docker` (section 0, ci-dessous) ;
- **rechargement refusé avant toute écriture dans la base** : Kesh actif (en marche, en boucle de redémarrage
  `restarting`, en pause — chacun reconnu à son état dans le message), verrou déjà pris par une autre restauration, nom de base du dump ≠ `SAUVEGARDE_BASE`,
  empreinte fausse, archive tronquée, dossier inexistant, serveur injoignable ; refus `ERROR 1044` du compte de
  sauvegarde ; base avec tables mais illisible (vue invalide) → dump de sécurité impossible, base intacte ;
- **rechargement** par un chemin relatif (c'est le dump donné qui est rechargé, non le dump vivant), un dump nocturne
  lancé pendant ce temps étant refusé par le verrou ; interruption réelle (`SIGTERM`) → verrou libéré ; reprise
  « terminer » (même dossier) et « revenir » (dump de sécurité) ; deux passages qui échouent au rechargement (dump
  intègre qui casse au milieu) → le message du second liste le dossier de sécurité du **premier** avant le sien, et
  « revenir » ne désigne pas celui du passage en cours ; base absente ; base présente **vide** (rien à protéger) ; base illisible traitée par la commande `DROP DATABASE <base>` du manuel puis rechargée.

### Section 0 — la garde de `kesh-restore.sh` contre un faux `docker` (Story 26-3, #619)

```sh
RECETTE_SECTION=0 bash scripts/synology/recette.sh   # la section 0 seule, quelques secondes, sans Docker
```

La garde de `kesh-restore.sh` (étape 1) lit l'état Docker de **tout l'hôte** (`docker ps --all --format
'{{.State}}|{{.Image}}|{{.Label "com.docker.compose.service"}}|{{.Names}}'`), que la recette ne maîtrise pas. La
section 0 la fait donc tourner contre un **faux `docker`** : 23 cas, `S1`-`S23`, chacun une sortie de `docker ps`
fabriquée (service renommé, réglé ou non ; orphelin d'un ancien nom ; `created`, `restarting`, `paused`, `dead` ;
conteneur hors compose à étiquette vide ; ligne vide, incomplète ou à cinq champs ; deux projets ; image par
empreinte, par identifiant — l'angle mort assumé, S15 —, voisine non Kesh, nue ; démon injoignable). Chaque cas
exige le motif de **sa** classe de verdict (zéro conteneur du service, refus du service, refus du filet par l'image,
ligne illisible, garde franchie) et l'**absence** des motifs des autres, un code non nul, un journal du faux réduit
à **un** `ps --all` (un journal vide prouverait que le vrai `docker` a répondu), ni verrou ni `avant-restauration/`
laissés. Quand la garde passe, le script s'arrête de lui-même à l'étape 3 (`SAUVEGARDE_BASE=autre`, « le dump
recrée la base « kesh », non « autre » ») : aucune base n'est touchée, et tout autre appel du faux (`run`, `exec`…)
rend 97 avec `FAUX DOCKER : appel inattendu`.

- **Le faux est une fonction bash exportée, non un exécutable du `PATH`** : `kesh-restore.sh` réécrit son `PATH`
  (`/usr/local/bin:/usr/bin:/bin` en tête), qui masquerait un faux placé devant ; une fonction exportée est importée
  par le `bash` du script et précède toute recherche dans le `PATH`. Elle n'est définie et exportée **que dans le
  sous-shell de chaque cas**, avec ses variables `FAUX_*` ; les `SAUVEGARDE_*` du shell appelant y sont désarmées.
  Une assertion vérifie, après la section 0 et en tête de la section 1, que `docker` redevient le vrai
  (`type -t docker` = `file`).
- **Prérequis du mode 0** : `bash`, coreutils (`mktemp`, `mkdir`, `rm`, `rmdir`, `cat`, `dirname`, `sha256sum`,
  `wc`, `head`, `seq`, `tr`, `tail`, `cut`), `gzip`,
  `grep`, `awk` — ni `docker`, ni `openssl`, ni `sqlx`, ni `python3`, ni réseau. La recette pose d'abord une trap
  minimale qui n'efface que son dossier de travail ; `openssl` et la trap qui appelle `docker` (`nettoyer`) ne
  viennent qu'**après** la section 0.
- **Ce que la section 0 ne prouve pas** : le comportement du **vrai** `docker ps --format` (séparateur, étiquette
  absente d'un conteneur hors compose). Les sections 4 à 9, réelles, font tourner la garde nouvelle sur de vrais
  conteneurs — dont `kesh-recette-synology-db`, lancé hors compose, à étiquette de service vide.
- **Prérequis de la recette réelle (sections 4 à 9)** : la garde lit **tout l'hôte**. Elles refusent donc si l'hôte
  porte, hors du projet de recette, un conteneur **actif** (`running`, `restarting`, `paused`…) du service
  `kesh-api` — dépendance déjà vraie avec la garde d'origine — **ou**, dépendance neuve du filet, un conteneur actif
  d'image `gcorbaz/kesh`, quel que soit son service. Le message de la garde **nomme** le conteneur en cause : le rouge
  se diagnostique seul. Arrêtez ce conteneur, ou jouez la recette sur un autre hôte.
- Les preuves de mutation de la garde (garde d'origine, filet retiré, filet sans `case` d'état, sortie sur zéro
  retirée, contrôle « illisible » retiré, réglage ignoré, `dead` retiré, filet à étiquette obligatoire) se jouent en
  `RECETTE_SECTION=0` ; leurs cas rouges exacts sont à la fiche de la Story 26-3 (AC 6).

Elle ne rejoue pas DSM (Planificateur, Hyper Backup, Snapshot Replication, paquet MariaDB 10) ni root ; la fenêtre
entre la lecture du dump et la prise du verrou, que le script ferme en prenant le verrou d'abord, n'est pas
reproductible de façon déterministe.

**Quand la lancer** : à toute modification d'un des deux scripts, de la section Synology du manuel ou de l'image
`mariadb:10.11` qu'ils emploient — et citer sa sortie au Dev Agent Record. Elle n'est pas dans le gate : elle
exige Docker et des conteneurs, et elle ne dépend que de ces fichiers.

## Validation XSD du pain.001 — `xmllint`

`crates/kesh-payment/tests/pain001_xsd.rs` (Story 101-1, #1843) valide le XML que `generate_pain001` produit, et les deux fixtures, contre le XSD de SIX du dépôt (`docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd`), par `xmllint --noout --schema`. Il demande `xmllint` (`sudo apt install libxml2-utils` ; la CI l'installe dans le job `backend`, `docs/ci.md`) et **échoue** sans lui : une validation sautée ne prouverait rien. Le XSD ne protège pas les valeurs (`ClrSysId/Cd` et `MmbId` sont des textes libres) : `dbtr_agt_porte_l_iid_de_l_iban` (`kesh-payment/src/pain001/mod.rs`) les tient. La régénération des fixtures par `KESH_GOLDEN_REGEN` reste verrouillée à `quick-xml` 0.39 : sous 0.42, une fixture se corrige à la main, sur le seul bloc concerné, et `golden_file_matches` / `pain001_special_chars` en prouvent l'égalité avec la sortie du générateur.

## Analyse statique des scripts shell — `shellcheck`

La CI lance `shellcheck` au seuil `--severity=warning` (`scripts/shellcheck-scripts.sh`, `KESH_SHELLCHECK_SEVERITE=error` pour un seuil plus tolérant, qui ne retient que les erreurs) sur `scripts/*.sh`, `scripts/tests/*.sh`, `scripts/hooks/pre-commit` et `scripts/synology/*.sh` (étape du job `backend`, #1500 ; `scripts/tests/shellcheck-sonde.test.sh` vérifie d'abord qu'un `$@` sans guillemets est refusé aux deux seuils). À installer au poste pour la rejouer : `sudo apt install shellcheck`. `scripts/test-fast.sh` ne l'appelle pas. La version n'est pas figée : l'image du runner la choisit, un nouveau constat peut donc apparaître sans changement du dépôt.

## La recette de montée et de retour — `scripts/recette-montee.sh`

Story 33-10 (#925), complétée par la Story 49-1d (#1242). Elle joue, depuis l'image publiée précédente et sur des données synthétiques, ce qu'une release à migration doit éprouver : base peuplée de factures « comme les vraies », montée par le binaire neuf, refus de l'image précédente sur la base migrée, retour par le dump, et, avec `--import`, le `.keshbackup` dans le binaire neuf ; puis la comparaison des PDF rendus de nouveau. Six phases, chacune son code de sortie (11 à 16).

**Limite connue** : le journal de l'image avant la montée (`image-avant.log`) est écrit, jamais relu par la recette ; il ne se lit que si l'on ouvre le dossier de la recette.

```sh
flock /tmp/station-heavy.lock flock "$GATE_LOGS/.gate.lock" scripts/mem-guard.sh scripts/recette-montee.sh \
  --image gcorbaz/kesh:0.19.1 --binaire target/debug/kesh-api --static frontend/build \
  --port-api 3197 --port-base 3398 --migrations-attendues 1 \
  --diff-attendu migrations,invoice_lines,credit_note_lines,api \
  --apres ../kesh-gate-logs/rel0200/verifs-0200.sh --import --prefixe kesh-e491d
```

- **Le peuplement (phase 1, code 11)**, par l'API de l'image, sans un `INSERT`. Deux **préconditions** d'abord, relues en base : exactement un compte bancaire **principal**, lié au `1020` (sans lui, aucun PDF de facture ne se rend ; son IBAN est l'exemple ordinaire de SIX, `CH9300762011623852957`, car celui du relevé A, `CH4431999123000889012`, est un QR-IBAN qui ferait refuser tout PDF sans référence QRR) ; un compte de différences d'arrondi désigné aux réglages de facturation. Puis **huit factures client** — F1 validée, impayée, à la désignation de plus de 44 caractères, PDF **figé** ; F2 réglée par un règlement unitaire ; F3 brouillon ; F4 à trois lignes (8,10 %, 2,60 %, 0,00 %), arrondi à 5 centimes non nul, jamais téléchargée ; F5 et F6 **réglées ensemble** (relevé saisi à la main au jour de la recette, crédit égal à la somme de leurs TTC, proposition `invoice_group` acceptée), F5 figée ; F7 figée puis annulée par un **avoir** total (A1) ; F8 figée, dont le fichier est ensuite retiré pour le **regel** —, quatre factures fournisseur et le relevé CAMT A. Contrôles relus en base : statuts `validated,validated,draft,validated,validated,validated,cancelled,validated` côté client et `1:open,2:paid,3:cancelled,4:draft` côté fournisseur, trois règlements dont deux à ligne d'écriture désignée, un avoir, exactement F1, F5, F7, F8 figées, F4 à trois taux et à l'arrondi non nul, et les désignations de F2 à F8 et de l'avoir dans la forme que le rendu ne change pas (au plus 44 caractères et 87 mm à 9 pt, ASCII imprimable, espaces simples, aucune de bord). Chaque PDF **exigé** — ceux des pièces figées, à la phase 1, en phase 2 et à l'import, et celui du regel — doit rendre 200 et commencer par `%PDF-`, sinon la phase échoue ; un PDF **rendu** pour la phase 6 (F2, F4, F6, A1, aux phases 2 et 4) qui ne le fait pas n'arrête rien : il est signalé (`⚠️`), sa paire ne compte pas, et le décompte exact de 5 paires fait échouer la phase 6.
- **Le décompte de TVA du peuplement** (depuis la release 0.28.0) : quand l'image de départ a la table `vat_returns` (née à la 0.27.0), la phase 1 inscrit la société au registre pour la seule **année précédente**, passe une vente codée au 15 novembre, dépose le décompte du quatrième trimestre, le comptabilise, puis annule cette comptabilisation. Sans lui, `vat_returns` et `vat_return_settlement_cancellations` seraient vides avant la montée et la recette s'arrêterait au code 11 (« sa comparaison serait à vide »). L'année précédente est close quel que soit le jour de la recette, et les factures du jour restent hors assujettissement. Une image plus ancienne saute ce bloc. Scénarios S21a à S21d du test.
- **La pièce jointe du peuplement** (Epic 41, #235) : quand l'image de départ a la table `journal_entry_documents`, la phase 1 joint un petit PDF à la première écriture, par `POST /journal-entries/{id}/documents`. Sans lui, la table serait vide avant la montée et la recette s'arrêterait au code 11. Une image plus ancienne saute ce bloc : la table naît alors de la montée, et seule son apparition est contrôlée. Scénarios S22a à S22d du test, dans sa première partie.
- **Ce que l'empreinte couvre, exactement** : les tables `journal_entries`, `journal_entry_lines`, `invoices`, `invoice_lines`, `invoice_settlements`, `supplier_invoices`, `supplier_invoice_lines`, `bank_imports`, `bank_transactions`, `bank_accounts`, `contacts`, `accounts`, `companies`, `fiscal_years`, `company_invoice_settings`, `credit_notes`, `credit_note_lines`, `vat_returns`, `vat_return_settlement_cancellations` (décomptes de TVA, Epic 104, #397), `journal_entry_documents` (pièces jointes aux écritures, Epic 41, #235), `vat_years`, `vat_registrations`, `vat_codes`, `vat_rates`, `vat_return_lines` (réglages, codes, taux et lignes du décompte déposé du peuplement), `invoice_number_sequences`, `credit_note_number_sequences`, `journal_entry_number_sequences` (numérotations ; Story 87-6a1, AC-6), entières ; `users` sans son condensat, sa version ni ses dates (le binaire réinitialise le compte d'administration à chaque démarrage, avis `Recovery effectué`) ; `audit_log`, les entrées d'avant la montée seulement, comptées et non bornées par numéro, sans leur numéro (l'import d'une sauvegarde les ajoute, dans l'ordre, après celles de l'installation qui la reçoit ; une entrée écrite entre le relevé et la restauration ferait signaler un écart à tort) ; `_sqlx_migrations`, `_kesh_version` ; dans `api`, la réponse de chaque facture client et fournisseur et de chaque avoir peuplés. **L'ancien rapport par taux** (`GET /api/v1/reports/vat`) **n'y est plus** depuis la release des Epics 81 à 83, qui le retire (Story 83-6) : l'image de départ le sert, le binaire neuf non, la comparaison était impossible par construction ; c'était le seul lecteur filtré par le type de ligne de facture que la recette faisait tourner sur les données d'avant, et cette couverture est perdue — le décompte qui le remplace ne filtre plus par type de ligne de facture, il lit le grand livre codé. À sa place, une **sonde à sens unique**, après la montée : `GET /api/v1/vat-periods/<année du jour>` rend `200` (avec `.year`) ou `409 VAT_FORM_UNAVAILABLE`, lus dans le corps JSON — jamais `404`, `500`, ni la page de l'application en `200` (le repli du routeur, là où Kesh sert le frontend ; code 12). **Chaque table de la liste doit être peuplée** — une table vide des deux côtés serait égale à vide (code 11) —, **sauf une table absente de la base d'avant** (relevé dans `information_schema.TABLES`) : elle naît de la montée, son fichier d'empreinte porte un marqueur d'absence ; après la montée et après l'import, elle doit exister (sinon échec, code 12 ou 15, « toujours absente »), et sa différence avec l'avant compte comme l'ajout attendu, sans `--diff-attendu` ; au retour (image d'avant), le marqueur se compare au marqueur, à l'égalité stricte. ⚠️ Une telle table n'est donc comparée à rien d'avant : seule son apparition est contrôlée (pour la release de l'Epic 104, `vat_returns` et `vat_return_settlement_cancellations`, que l'image 0.26.1 ne porte pas). Une table présente avant et absente après rend le marqueur, que la comparaison voit comme tout écart (code 12). **Ne sont pas comparées** les autres tables — rappels, projets, règles, lots, pièces importées, acomptes de TVA (`vat_instalments`), documents d'un décompte, équivalences de codes, sessions, clés… ; #1444 — : la liste de chacune, avec sa raison (comparée à part, état de l'installation, non peuplée par la recette, peuplement non garanti), est écrite à côté de `TABLES` dans le script (Story 87-6a1, AC-6).
- **`--diff-attendu` n'admet qu'un ajout.** `migrations`, `min_required`, `users` et `audit_log` nommés peuvent différer librement. Une **table** nommée peut différer, mais sa projection sur les colonnes d'avant — relevées à l'empreinte `avant` dans `information_schema.COLUMNS`, par `ORDINAL_POSITION` — doit rester identique ; `api` nommé, chaque document réduit aux clés d'avant (récursivement, tableaux de même longueur, même type JSON) doit égaler celui d'avant. Sinon la phase échoue (code 12 à la montée, 15 à l'import), en nommant le fichier et en écrivant le diff de la projection au journal. Une colonne d'avant retirée ou renommée fait échouer la projection : voulu. Une release qui réécrirait une colonne existante devrait ajouter une option. Un écart causé par une autre story de la release ne se tolère pas en élargissant `--diff-attendu` : il revient à l'orchestrateur. La phase 4 reste à l'égalité **stricte** de tous les fichiers.
- **Les documents et les PDF.** À la fin de la phase 1, le dossier des documents de l'image est copié par `docker cp` (du seul conteneur qui porte le jeton du run, sans montage), puis le fichier de F8 en est retiré. Phase 2, après l'empreinte et le crochet : F1, F5, F7 servis par le binaire neuf **à l'octet** de la phase 1, SHA-256 égal à `pdf_sha256` ; F8 rend `410` au code `INVOICE_PDF_GONE` (un `410` d'une autre cause échoue), se regèle (`POST …/pdf/refreeze`, `200`), puis sert le PDF du regel à l'empreinte de son nouveau `pdf_sha256` ; F2, F4, F6 et A1 sont rendus et gardés. Phase 4, après son empreinte et avant l'arrêt de l'image : les mêmes quatre pièces rendues par l'image précédente, la **référence**. Phase 5 (`--import`) : dossier des documents **neuf**, si bien que F1, F5, F7 et F8 y sont servis à l'octet **de l'archive** ; aucun rendu n'y est refait. **Phase 6 « Rendus » (code 16)** : exactement **5 paires** (F2, F4, F6, A1, et le regel de F8 contre son PDF figé de la phase 1), avec ou sans `--import` ; une paire ne compte que si ses deux PDF sont valides, ont au moins une page et que leur texte contient le numéro de la pièce ; elle doit avoir le même nombre de pages, le même texte (`mutool draw -F txt`) et, page à page, la même trame à **300 points par pouce** (`mutool draw -r 300 -c rgb -F pnm`, empreinte MD5). ⚠️ **« Même trame » veut dire le même dessin au pixel près, avec ce `mutool`** (sa version s'écrit au journal) — textes, positions, traits, couleurs, QR-facture — **non le même fichier** : ni le dictionnaire `Info`, ni le `/ID` (que printpdf tire au hasard : deux rendus d'une même pièce diffèrent à l'octet), ni la structure des objets, ni un texte invisible, ni un décalage de moins d'un tiers de pixel (≈ 0,08 mm). Toute ligne de la sortie d'erreur de `mutool` fait échouer la phase 6 — erreurs, et avertissements par lesquels MuPDF signale ce qu'il répare —, hors le seul avis attendu de la station, `warning: ICC support is not available` : une dégradation pareille des deux côtés d'une paire ne passe pas. Dans le peuplement de la recette, une désignation de plus de 44 caractères n'est rendue de nouveau sur aucune pièce : F1, qui en porte une, est figée.
- **`--rendus-changes`** déclare que la release change à dessein le dessin des PDF. La phase 6 exige alors les mêmes pages, les mêmes mots et le même bulletin de versement au pixel près, sans comparer le reste de la trame, et le verdict nomme les pages qui diffèrent. Sans elle, la trame doit être identique. À n'employer que pour la release qui porte le changement, dont l'effet se prouve par ailleurs ; v0.32.0 : montants alignés à droite (#1423). Scénarios S23a à S23e.
- **`--apres`** est le crochet de la release, pour ce qui ne vaut que pour elle ; il est joué après l'empreinte de la montée (phase 2) et, avec `--import`, après celle de l'import (phase 5) ; il dispose de `SQL`, `api`, `L` et `PHASE_APRES` (2 ou 5), doit se trouver sous `../kesh-gate-logs/`, part de `$D/cwd` avec `HOME` sous `$D`, et tourne sous `set -e`, avec ses exceptions : un échec dans une condition (`if`, `&&`, `||`), dans une fonction appelée d'une condition ou dans un `local x=$(…)` ne l'arrête pas ; chaque contrôle s'écrit donc `[ … ] || exit 1`. ⚠️ **C'est du code de l'appelant, exécuté avec les droits du script** : rien ne l'empêche d'atteindre `docker`, le réseau ou un autre dossier. Il se relit avant la release, comme le reste du code. Pour la 0.20.0 : `kesh-gate-logs/rel0200/verifs-0200.sh` (la migration `20261118000002` achevée, toutes les lignes des deux tables `priced` à l'octet, leur nombre égal à celui d'avant et non nul, `COLUMN_DEFAULT` = `'priced'`), éprouvé par `verifs-0200.test.sh` et ses mutations, `verifs-0200.mut.sh`.
- **`--prefixe`** nomme les conteneurs (`kesh-recette` par défaut), base et image, tous au label `kesh.recette`. Un conteneur à ce label, d'un run tué ou d'un run en cours, fait refuser en donnant son nom : `docker stop <nom>` le retire, s'il s'agit bien d'un reste.
- **Outils exigés** : `jq`, `md5sum`, `sha256sum`, `awk`, `ss`, `realpath`, `join`, `diff`, `cmp`, `mutool`, `curl`, `docker` ; un outil manquant fait refuser (code 5) avant toute action.
- **Rien d'extérieur, pour le script lui-même** : il se relance par `env -i`, `HOME` neutralisé (aucune configuration de `docker`, `curl` ni `jq` n'est lue), il refuse tout démon Docker qui n'est pas un socket local (`docker context inspect`), sa base est un conteneur `mariadb:10.11` qu'il crée lui-même, il n'écrit que dans un dossier `mktemp -d` sous `/tmp`, qu'il nomme à sa dernière ligne et n'efface pas. **Sa ligne finale dit ce qui a été joué** — `vert ; phase 3 : jouée|SAUTÉE (aucune migration) ; import : joué|NON JOUÉ ; crochet : joué en phase(s) …|NON JOUÉ ; --diff-attendu : …` —, écrite aussi à `$L/verdict`. Le script complémentaire de la release exige ce verdict **en entier** : phase 3 jouée, import joué, crochet joué en phases 2 et 5, et le `--diff-attendu` de la release ; un rejeu partiel l'arrête. `$L/identite.txt` relève l'identifiant et les digests de l'image jouée (une image locale homonyme n'a pas le digest de la publiée) et l'empreinte SHA-256 du binaire, dont l'échec arrête la recette ; c'est un relevé, non un contrôle de l'identité. Il n'emploie pas le MariaDB de dev, aucune option ne désigne un hôte, une base ou une URL, et il n'arrête que les conteneurs qui portent le jeton de son run. `KESH_DOCKER`, `KESH_CURL` et `KESH_MUTOOL`, ses variables de test, traversent la relance et s'exécutent : qui les pose exécute déjà ce qu'il veut. ⚠️ **Conséquences de `HOME` neutralisé et de `PATH=/usr/bin:/bin`** : `docker` et `mutool` doivent se trouver dans l'un de ces deux dossiers (sinon « outil manquant », code 5) ; un Docker sans racine ou Docker Desktop, dont le contexte vit sous `~/.docker`, n'est pas joint (refus, code 5) ; et les tirages se font **sans les identifiants** de la station, donc anonymes et soumis à la limite de débit de Docker Hub : une station qui doit s'authentifier tire d'avance `mariadb:10.11` et l'image visée, que le script trouve alors sans tirer.
- **`releve-B.xml`** n'est lu par aucune phase : il reprend les lignes du relevé A et en ajoute une, pour le crochet d'une release qui toucherait à la reconnaissance des doublons.
- **Son test se joue en trois parties** ([#2152](https://github.com/guycorbaz/kesh/issues/2152)) : `recette-montee.test.sh 1`, `2` ou `3`, chacune lancée par son propre test Rust (`crates/kesh-db/tests/recette_montee_script.rs`) sous une enveloppe de 600 s ; sans argument, tout est joué. Un bloc nouveau se range dans la partie la plus courte, jamais hors d'une partie.
- **Son test** (`scripts/tests/recette-montee.test.sh`, factices seulement : `docker`, `curl`, `mutool` et le binaire ; scénarios S1 à S16 de la Story 49-1d et leurs compléments de revue ; S20a à S20d, la table absente de la base d'avant (Epic 104) ; S21a à S21d, le décompte de TVA du peuplement ; S22a à S22d, sa pièce jointe ; S23a à S23e, les rendus changés à dessein (Story 120-6b, #1423) ; S1, S3b et les nominaux sont des témoins ; les sorties d'échec du script ne sont pas toutes mutées : l'inventaire clos du Dev Agent Record de la Story 49-1d dit, site par site, lesquelles ont un scénario **et** une mutation tuée, lesquelles un scénario seul (gardes de la Story 33-10, et S3c), lesquelles sont des propagations, et lesquelles restent angles morts assumés, avec leur raison ; l'appartenance aux listes comparées (`TABLES`, lectures de `api`, pièces figées des boucles) n'y figure pas et n'est éprouvée par aucune mutation — dette documentée, #1506) pose `KESH_MUTOOL` à chaque lancement : le `mutool` de l'hôte n'est jamais atteint, et la CI, qui ne l'installe pas, le joue comme la station. Il prend **177 à 294 s** sous nextest à la station (deux tirages du seul binaire, le 2026-11-24, station partagée avec d'autres gates), 269 s dans un `test-fast --ci` complet et 176 s lancé seul, puis **337 s** sous nextest une fois complété des scénarios de la revue P1 (un tirage, le 2026-11-24) et **389 s** dans un `test-fast --ci` complet après ceux de la revue P2 (le 2026-11-24) — près des deux tiers de la borne de son enveloppe : un scénario de plus se pèse contre elle ; avant la Story 49-1d, qui lui a ajouté la sixième phase et ses scénarios, il prenait 99 à 104 s. Ses scénarios **réservent** leurs ports (`port_libre` : un verrou `flock` par port, pris dans le shell principal, sous `/tmp/kesh-recette-montee-test-<uid>/`) : deux copies lancées en même temps prennent des ports distincts, et une campagne de mutations peut en lancer plusieurs sans collision de ports. `KESH_RECETTE_TEST_VERROUS` nomme un autre dossier de verrous ; elle ne sert qu'aux cas « ports » du test (en affectation préfixée), ne s'exporte pas, et l'enveloppe Rust la retire. Un verrou peut survivre quelques secondes à la fin d'une copie (les écoutes de fond en héritent) : la copie suivante saute alors au port d'après, sans effet sur le verdict. Il exige `flock` (`util-linux`). Son enveloppe Rust le borne à 4 Go de mémoire virtuelle et 600 s.

**Le retour du manuel, à la release.** La phase 4 revient par le dump. La procédure du manuel d'administration — la sauvegarde de `pre-upgrade/` importée dans une installation neuve de la version d'avant — se joue par un script d'intégration hors dépôt, sur le dossier `$D` laissé par la recette : pour la 0.20.0, `kesh-gate-logs/rel0200/recette-complement-rel0200.sh <D>` (exactement une sauvegarde `kesh-pre-upgrade-*-0.19.1-to-*.keshbackup`, dont la version d'arrivée égale le `/health` du binaire neuf ; import par `POST /api/v1/admin/full-import` dans une 0.19.1 neuve ; empreinte stricte ; après un nouveau login, PDF figés servis à l'octet de la phase 1, F8 en `410 INVOICE_PDF_GONE`, son fichier ayant manqué quand la sauvegarde a été écrite). #920 reste ouverte pour un outillage du dépôt.

**Le rejeu de la release.** La recette est un gate de la **release**, non seulement de la story qui la change : l'intégration de la 0.20.0 rejoue la recette (vert, et le rouge `--diff-attendu migrations` seul, qui doit nommer `invoice_lines`, `credit_note_lines` et `api`) et le script complémentaire **au dernier commit de code**, toutes stories fusionnées, **après le bump** de `scripts/prepare-release.sh` (binaire reconstruit : c'est alors seulement que `/health` rend `0.20.0` et que la sauvegarde `pre-upgrade/` finit par `-0.19.1-to-0.20.0.keshbackup`), journaux sous `kesh-gate-logs/rel0200/`. Elle rejoue aussi, **dès la coupure du jeudi soir** et sans attendre le bump, le contrôle de la perte assumée (`kesh-gate-logs/rel0200/perte-assumee.sh <dépôt>` : aucune valeur attendue retirée, depuis le tag v0.19.1, des tests qui portent la parité des gestes sur des lignes chiffrées). Un écart de rendu, de rapport ou de réponse causé par une autre story revient à l'orchestrateur ; un rejeu non vert le vendredi à midi fait sortir la migration et l'Epic 49 de la release.

⚠️ **Ce que la recette ne prouve pas** (Story 49-1d, allègement décidé par Guy le 2026-11-20) : que les **gestes** rejoués après la montée sur les pièces d'avant — valider un brouillon, émettre un avoir, encaisser une facture — écrivent ce qu'écrivait la version d'avant (cette parité repose sur la suite de tests existante, passée inchangée, contrôlée au rejeu ; #1445) ; la **reprise d'une migration interrompue** avec le vrai binaire (#1446) ; la **réponse** de la version d'avant à une sauvegarde écrite par la neuve (elle se note à la main, § *Le sens inverse d'une sauvegarde*, #1447) ; le **rendu d'une désignation de plus de 44 caractères** sur une pièce non figée (preuve au niveau du code, Story 49-1b) ; les rappels et les séquences de numérotation (#1444). Ni, par construction du peuplement (revue P1 de la Story 49-1d) : le **binaire publié** — la recette joue `target/debug/kesh-api`, dont les PDF ne sont pas structurés comme ceux de l'image (flux non compressés : 73 142 octets contre 10 195 pour le rendu de F2 par l'image, cause non établie) ; le dessin comparé est égal, mais l'image de la release, compilée en mode release, n'est éprouvée que si le rejeu la reconstruit ou la joue ; une **pièce de plusieurs pages** — toutes les pièces peuplées tiennent sur une page (le peuplement ne crée aucune facture assez longue pour en demander deux) : la comparaison page à page n'est éprouvée que par le factice (scénario S6h : deux pages, la seconde diffère ; sa mutation, qui borne la boucle à la page 1, est tuée), jamais sur un vrai PDF ; une **QR-facture à QR-IBAN et référence QRR** — le compte principal porte un IBAN ordinaire, et seul ce bloc de paiement est dessiné et comparé.

⚠️ **Ne lancez pas la recette à cheval sur minuit** : `JOUR` est relevé en phase 1, les factures échoient ce jour-là, et la réponse de l'API porte `isOverdue`, qui bascule à minuit ; une recette qui franchit minuit rougit en phase 2 ou 5 en signalant « valeurs d'avant changées » sur `api`, ou en phase 4 par « empreinte retour différente : api », sans qu'aucune donnée ait bougé. Elle dure plusieurs minutes, davantage quand elle attend le verrou de la voie base : relancez-la si l'écart ne porte que sur `isOverdue`.

⚠️ **`scripts/gate-ci.sh`, l'autre script** : la suite backend telle que la CI la lance (`docs/ci.md`).

## Le sens inverse d'une sauvegarde — recette manuelle (Story 113-4, #790)

`scripts/recette-montee.sh` ne joue que le sens montant (une archive écrite par l'image **précédente**, lue par le binaire neuf). Le manuel promet aussi l'inverse : la sauvegarde que Kesh écrit dans `backup/pre-upgrade/` avant une migration se restaure dans la version de départ. Quand la release ne porte ni migration ni nouveau format de sauvegarde, une `.keshbackup` de la version neuve s'y restaure aussi. Quand une release change la bibliothèque d'archives (`zip`) ou le format de sauvegarde, ou porte une migration, on le joue à la main, sur une installation **jetable** (jamais la base du NAS ni `~/kesh/`), avec des conteneurs nommés `kesh-<story>-*` arrêtés et retirés par leur nom :

1. deux conteneurs `mariadb:10.11` neufs (bases A et B, ports libres, `MARIADB_DATABASE=kesh`, utilisateur `kesh`) ;
2. le **binaire de la branche** (variables de § *Prérequis Playwright local*, `KESH_TEST_MODE=true`, lancé depuis la racine du dépôt pour ses `locales/`) sur la base A ; `POST /api/v1/setup/admin` (`{"username","password"}`) rend un jeton d'Administrateur ;
3. importer la fixture de format 2 du dépôt (`crates/kesh-api/tests/fixtures/keshbackup-0.28.0-format2.keshbackup`) : `curl -F file=@<fixture> -H "Authorization: Bearer <jeton>" …/api/v1/admin/full-import` (multipart, champ `file`) ; l'import remplace les utilisateurs : pour la suite, forger un jeton HS256 (`sub`, `role`, `company_id`, `iat`, `exp`) avec le `KESH_JWT_SECRET` du run, pour l'administrateur importé ;
4. `GET /api/v1/admin/full-export` et `GET /api/v1/exports/global.zip` : archives écrites par la version neuve ; `unzip -t` et `python3 -m zipfile -t` sur chacune ;
5. `docker run gcorbaz/kesh:<version précédente>` sur la base B (dossier des documents neuf), `POST /api/v1/setup/admin`, puis le même `full-import` de l'archive de l'étape 4 : attendu `200`, décomptes de lignes égaux à ceux du manifeste (hors `audit_log` et `onboarding_state`), pièces aux empreintes du manifeste, PDF figé servi à l'octet.

**Release à migration** : l'archive de l'étape 4 porte le schéma neuf ; la version de départ peut la refuser, et ce refus est normal. L'étape 5 importe d'abord l'archive de `backup/pre-upgrade/` ; on y importe ensuite celle de l'étape 4, et l'on note la réponse. Les étapes 1 à 3 changent alors : la base A est peuplée par la **version de départ** (image précédente, `full-import` de la fixture), puis le binaire neuf y démarre et écrit `backup/pre-upgrade/` avant de migrer (une base neuve n'en écrit aucun). À l'étape 5, on importe ce fichier `backup/pre-upgrade/` que le binaire neuf écrit **avant** sa migration, seul fichier que le manuel promet de restaurer dans la version de départ. Sans migration, la recette telle quelle.

Le script de la Story 113-4 (`kesh-gate-logs/s113-4/sens-inverse.sh`, hors dépôt) l'enchaîne. Un refus de l'archive que le manuel promet de restaurer est un P1 : la phrase du manuel serait une promesse fausse.

## Cleanup entre tests (dette technique acceptée)

- **Pas de reset entre tests individuels d'une même spec** (dette `D-6-4-A`). Si un test pollue (création + archivage incomplet), le test suivant peut être affecté. Mitigation : convention de cleanup explicite dans chaque test, ou adoption progressive de `test.beforeEach(seedTestState(...))` si symptômes apparaissent.
- **Pas de tests d'intégration de l'endpoint depuis le helper TypeScript** (dette `D-6-4-B`). Chicken-and-egg : le helper teste lui-même. La couverture Rust (`test_endpoints_e2e`) + le `globalSetup` Playwright suffisent pour détecter une régression.

## Références

- Story 6.4 : `_bmad-output/implementation-artifacts/6-4-fixtures-e2e-deterministes.md`
- Helper Rust : `crates/kesh-db/src/test_fixtures.rs`
- Endpoint runtime : `crates/kesh-api/src/routes/test_endpoints.rs`
- Helper Playwright : `frontend/tests/e2e/helpers/test-state.ts`
- Tests d'intégration de l'endpoint : `crates/kesh-api/tests/test_endpoints_e2e.rs`
- CI : `.github/workflows/ci.yml`, job `e2e-smoke` (Story 31-2) — une seule spec, `frontend/tests/e2e/smoke.spec.ts`, contre l'image Docker de la PR ; la suite complète ne tourne qu'en local (cf. `docs/ci.md`)
