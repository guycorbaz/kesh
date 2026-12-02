# Story 71-5-arret-propre : Arrêt propre de kesh-api sur SIGTERM et Ctrl-C (#1807)

Status: done (close le 2026-12-01 ; revue P1 Opus 0/1/2/5 remédiée, P2 Sonnet 0/0/0/4 corrigés, P3 ciblée Haiku 0/0/0/1 de texte corrigé ; gate-ci 7231 au dernier commit de code 2911949c3 ; E2E complet idefix 595 + 7 KF-029 sur la tête finale d0db4b3ac, run 20261201-074412)

## Story

En tant qu'**administrateur** d'une installation Docker,
je veux que **`docker compose stop`, une mise à jour ou un gestionnaire de conteneurs arrêtent Kesh en quelques secondes, sans couper une opération en cours**,
afin de ne plus attendre le SIGKILL de Docker et de ne plus risquer un fichier de sauvegarde tronqué.

- Issue : [#1807](https://github.com/guycorbaz/kesh/issues/1807) (P2). **Epic 71**, release du vendredi 2026-12-04.
- **Aucune migration, aucun changement d'API, aucune clé i18n.** Code (`kesh-api`), `docker-compose*.yml`, manuel d'administration (`.tex` seul, les PDF se régénèrent à la release).
- Modules touchés : `kesh-api` seul (plus une ligne d'inscription dans `kesh-db/tests/test_schema_guard.rs`, voir tâche 5).

## Constat au code (2026-11-30)

- `crates/kesh-api/src/main.rs` : `axum::serve(...).await` sans `with_graceful_shutdown` ; aucun `signal`/`ctrl_c` (`grep -nE "with_graceful_shutdown|SignalKind|ctrl_c" crates/kesh-api/src` : vide).
- `Dockerfile` : `CMD ["./kesh-api"]` en forme exec, donc le binaire est le **PID 1** : sans gestionnaire, le noyau ignore SIGTERM. Aucun `STOPSIGNAL`, aucun `init`.
- `docker-compose.yml`, `docker-compose.prod.yml`, `docker-compose.dev.yml` : ni `init: true` ni `stop_grace_period` (défaut Docker : 10 s).
- Tâches de fond : `auto_backup::spawn(state)` (boucle `interval_at` de 5 min, chaque tour dans son propre `tokio::spawn`) et `exchange_rates::spawn(state)` (sommeil jusqu'au prochain réveil, hors `KESH_TEST_MODE`). Les deux rendent `()` et ne s'arrêtent jamais. Gardes lexicales existantes : `auto_backup::tests::lancement_par_main_seulement` (une occurrence de `auto_backup::spawn(` dans `main.rs`, zéro dans `lib.rs`) et son homologue `exchange_rates::tests::lancement_par_main_seulement` (le lancement suit un `if !` portant `test_mode`).
- **Écriture des sauvegardes : déjà atomique.** `routes::admin::write_backup_file` écrit `<nom>.keshbackup.partial` (`create_new`, 0600), `sync_all`, vérifie que le nom final est libre, puis `rename`. Un arrêt brutal laisse au pire un `.partial`, jamais un `.keshbackup` tronqué ; `auto_backup` supprime les `.partial` abandonnés au tour suivant (`PARTIEL_ABANDONNE_APRES`) et l'écrit lui-même en « angle mort assumé » (« Pas d'arrêt gracieux »). La sauvegarde avant mise à jour (`pre_upgrade_backup`) passe par la même fonction. **Le point 2 de l'issue (« à vérifier au code ») est donc vérifié : rien à changer côté écriture.**
- Un tour de sauvegarde tourne dans un `spawn_blocking` (écriture du zip) : il ne s'annule pas, il se termine ou il est interrompu avec le processus.

## Décisions

- **D1 — Signal.** SIGTERM et SIGINT (Ctrl-C) sous Unix ; Ctrl-C seul ailleurs (`cfg(not(unix))`). **Revue P1, H1 (décision de l'orchestrateur)** : l'écoute s'installe **en tête de `main`** (`arret::ecouter`), avant la sauvegarde d'avant mise à jour et les migrations ; sous `init: true`, SIGTERM tuerait sinon le processus tout de suite. Un signal reçu pendant le démarrage est **mémorisé** dans le jeton, jamais traité au milieu : sauvegarde et migrations vont à leur terme, puis sortie 0 sans servir. Au démarrage, tout `.partial` de `pre-upgrade/`, `auto/` et de la racine (pré-import) est supprimé. L'écoute vit dans `crates/kesh-api/src/arret.rs` (`ecouter`, `attendre_ou_arret` en `biased`).
- **D2 — Un jeton d'arrêt commun.** `tokio_util::sync::CancellationToken` (déjà dans les dépendances, module `sync` sans fonctionnalité). Il se déclenche au signal ; le serveur et les deux tâches de fond l'observent.
- **D3 — Délai borné : 8 s** (`DELAI_ARRET`, constante), inférieur aux 10 s de Docker. Il couvre **l'ensemble** : requêtes en cours puis fin des tâches de fond. Passé le délai, on journalise un avertissement et le processus sort quand même, **avec le code 0** (revue P1, L4, confirmé : l'arrêt demandé a été obéi ; Docker affiche « Exited (0) » pour un arrêt voulu, 137 pour un SIGKILL ; la coupure se lit au `warn!` et au manuel), **par un `std::process::exit(0)` explicite** : la chute du runtime attendrait sans limite un `spawn_blocking` en cours. Le garde du journal fichier se lâche (`drop`) juste avant. Raison : une connexion longue (flux, client lent) fait attendre `with_graceful_shutdown` indéfiniment.
- **D4 — Tâches de fond.** Elles reçoivent le jeton et rendent leur `JoinHandle`. Le jeton n'est observé qu'**entre** deux tours (à l'attente du tick ou du réveil) : un tour commencé va à son terme ; `main` attend les handles dans la limite de D3. Une sauvegarde qui dépasse le délai est abandonnée avec le processus : c'est un `.partial`, supprimé au démarrage suivant (aucun fichier tronqué sous le nom final).
- **D5 — Les gardes lexicales restent vraies** : `auto_backup::spawn(` et `exchange_rates::spawn(` restent écrits tels quels dans `main.rs` (une fois chacun), le second sous `if !test_mode`.
- **D6 — Compose.** `init: true` ajouté au service `kesh-api` (`kesh` dans le compose de développement) des trois fichiers `docker-compose*.yml` : défense en profondeur (un init Docker relaie les signaux et récolte les orphelins), le correctif réel étant le gestionnaire. Pas de `tini` dans l'image, pas de `STOPSIGNAL` (SIGTERM est le défaut).
- **D7 — Manuel.** Une phrase au manuel d'administration français (`docs/manual/fr/admin-manual.tex`), à l'endroit des opérations courantes (arrêt, redémarrage) : Kesh s'arrête sur SIGTERM, termine les requêtes en cours, au plus 8 s (pas pendant le démarrage ni les migrations) ; une sauvegarde interrompue laisse un fichier `.partial` jamais pris pour une sauvegarde. Les manuels DE/IT/EN n'existent que par un `README.md` : rien à y faire.

## Critères d'acceptation

- **AC1.** Le binaire qui reçoit SIGTERM sort avec le code **0** en moins de 8 s ; idem pour SIGINT. (Tests : `crates/kesh-api/tests/arret_propre.rs`.)
- **AC2.** Un signal reçu : le serveur cesse d'accepter, laisse finir les requêtes en cours, dans la limite de `DELAI_ARRET` ; passé ce délai, il sort quand même (code 0, avertissement journalisé).
- **AC3.** `auto_backup` et `exchange_rates` s'arrêtent à la réception du jeton (entre deux tours) ; un tour commencé n'est pas interrompu par le jeton.
- **AC4.** Aucun `.keshbackup` tronqué : l'écriture reste `.partial` puis renommage (inchangée, vérifiée au code et par le test existant `write_backup_file_*`).
- **AC5.** `init: true` figure au service `kesh-api` de `docker-compose.yml`, `docker-compose.prod.yml` et `docker-compose.dev.yml`.
- **AC6.** Le manuel d'administration (`.tex`) dit comment Kesh s'arrête ; le commentaire « Pas d'arrêt gracieux » d'`auto_backup.rs` est réécrit.
- **AC7.** Les deux gardes lexicales `lancement_par_main_seulement` passent sans modification de leur logique.

## Tâches

1. `arret.rs` : `DELAI_ARRET`, `attendre_signal()` ; `pub mod arret;` à `lib.rs`. Tests unitaires de ce qui se teste sans signal (le délai est inférieur à 10 s).
2. `auto_backup::spawn` et `exchange_rates::spawn` : paramètre `CancellationToken`, retour `JoinHandle<()>`, `select!` entre l'attente et `arret.cancelled()`.
3. `main.rs` : jeton, tâche d'écoute qui le déclenche, `with_graceful_shutdown`, borne de D3, attente des handles, `drop` du garde du journal, `std::process::exit(0)`.
4. `init: true` dans les trois compose.
5. Test du binaire `arret_propre.rs` : base éphémère `#[sqlx::test(migrations = false)]` (le binaire joue le vrai `MIGRATOR`), port libre, lancement par `std::process::Command` (sortie dans un fichier), attente de `/health` (jusqu'à 90 s : toutes les migrations se jouent), **signal envoyé au seul PID lancé** (`kill -TERM <pid>`), attente bornée du code de sortie. Le fichier s'inscrit à `ALLOWED_REAL_MIGRATOR_FILES` (`test_schema_guard.rs`).
6. Manuel d'administration (`.tex`), commentaire d'`auto_backup.rs`, CHANGELOG non touché (assemblé à l'intégration depuis les *Notes de version* ci-dessous).

## Notes de version

Kesh s'arrête désormais proprement sur SIGTERM : `docker compose stop` n'attend plus le délai de Docker. Les requêtes en cours se terminent (8 s au plus) ; une sauvegarde interrompue ne laisse jamais de fichier `.keshbackup` tronqué. Aucune migration.

## Validation P1

Passe faite par l'auteur de la fiche (Sonnet 5.5), contre le code, le 2026-11-30. **Décompte : CRITICAL 0 / HIGH 0 / MEDIUM 1 / LOW 5**, tous remédiés dans la fiche avant le développement. Une passe d'un autre modèle reste à lancer par l'orchestrateur.

Axes exercés : écriture des sauvegardes (`write_backup_file`, lu en entier) ; boucles de `auto_backup::spawn` et `exchange_rates::spawn` ; gardes lexicales (lues) ; `CancellationToken` sans fonctionnalité (`tokio-util-0.7.20/src/lib.rs:57`, `sync/mod.rs:3`) ; `axum` 0.8.9 ; `Dockerfile` et les trois compose ; gabarit des tests de binaire (`tests/common/binaire.rs`, `sauvegarde_avant_migration.rs`) ; garde `ALLOWED_REAL_MIGRATOR_FILES` ; manuel `.tex`. Non exercés : comportement réel sous Docker (pas de conteneur à redémarrer), manuels DE/IT/EN (un `README.md` chacun).

- **V1 (MEDIUM, remédié).** Sortir de `main` par `return` ne suffit pas : à la chute du runtime `#[tokio::main]`, tokio **attend les `spawn_blocking` en cours** sans limite (l'écriture d'une sauvegarde en est un). Le délai de D3 serait alors faux. **Remède** : après la borne, `main` sort par `std::process::exit(0)`, explicite. D3 et la tâche 3 le disent.
- **V2 (LOW, remédié).** `process::exit` ne lâche pas `_log_guard` (le journal fichier perdrait ses dernières lignes, limite déjà notée dans `main.rs`). **Remède** : `drop` explicite du garde juste avant la sortie (tâche 3).
- **V3 (LOW, remédié).** L'écoute du signal ne s'installe qu'à l'étape 7 : pendant le démarrage (vérification de version, sauvegarde avant mise à jour, migrations) le comportement ne change pas. C'est voulu : interrompre une migration DDL n'est pas plus sûr que le SIGKILL actuel. **Remède** : dit en D1, et au manuel (D7).
- **V4 (LOW, remédié).** Le service du compose de développement s'appelle `kesh` et non `kesh-api` (`docker-compose.dev.yml:6`) ; AC5 et D6 le précisent.
- **V5 (LOW, remédié).** Faute de français dans les Notes de version (« ne attend »).
- **V6 (LOW, remédié).** Le test de binaire doit garder un délai d'attente de `/health` généreux (le binaire joue toutes les migrations, plusieurs secondes) ; la tâche 5 le précise. Les e-mails envoyés en tâche de fond après une réponse (manuel, ligne « Arrêt du serveur pendant l'envoi ») ne sont **pas** attendus : la phrase du manuel reste exacte.

Prémisses vérifiées sans écart : sauvegarde déjà en `.partial` puis `rename` ; aucun autre appelant de `auto_backup::spawn` ni `exchange_rates::spawn` que `main.rs` ; aucun autre site de « arrêt gracieux » dans le dépôt hors le commentaire d'`auto_backup.rs:32` (`grep -rnIi "arrêt gracieux"`).

## Change Log

- Revue P1 (Opus) : 0/1/2/5, remédiée (Sonnet 5.5, 2026-12-01) : H1 (écoute en tête de `main`, signal mémorisé pendant le démarrage, `.partial` nettoyés au démarrage, test du binaire), M1 (manuel), M2 (tests AC2 et AC3, mutation), L1 (`biased`), L2 (fermeture du pool), L3 (garde `Drop`), L4 (code 0 confirmé, justifié), L5 (manuel). Une passe ciblée d'un autre modèle reste à lancer.
- 2026-11-30 : fiche créée (Sonnet 5.5). Validation P1 (auteur, Sonnet 5.5) : 0/0/1/5, remédiée dans la fiche ; une passe d'un autre modèle à lancer.

## Dev Agent Record

Développement (Sonnet 5.5, 2026-11-30), commit de code `2d58ad28a`.

- Réalisé : `arret.rs` (`DELAI_ARRET` 8 s, `attendre_signal`) ; `auto_backup::spawn` et `exchange_rates::spawn` prennent un `CancellationToken` et rendent leur `JoinHandle` (jeton lu aux attentes seulement) ; `main.rs` : écoute, `with_graceful_shutdown` dans une tâche, borne `timeout(DELAI_ARRET)`, `drop` du garde du journal, `std::process::exit(0)` ; `init: true` aux trois compose ; phrase au manuel d'administration (`.tex`) ; commentaire d'`auto_backup.rs` réécrit ; `arret_propre.rs` inscrit à `ALLOWED_REAL_MIGRATOR_FILES`.
- Écriture des sauvegardes : inchangée (`.partial` puis renommage, vérifié au code).
- Gate ciblé (station) : `cargo fmt`, `clippy --workspace --all-targets -D warnings` verts ; nextest 20/20 (arret_propre SIGTERM et SIGINT, gardes lexicales, `write_backup_file_*`, `test_schema_guard`, `sauvegarde_avant_migration`). Journaux : `kesh-gate-logs/e71/71-5/`.
- Gate complet : voir le compte rendu de l'orchestrateur (idefix, `gate-distant.sh … tout`).
- Écart de procédure : le fichier `sprint-status.yaml` a été créé par un script Python à l'étape 1 (consigne Edit-seulement), puis tout le reste par Edit.
- Mutation du test du binaire : jouée à la remédiation de la revue P1 (ci-dessous).

### Remédiation de la revue P1 (Sonnet 5.5, 2026-12-01)

Commit de code `724961b42` (manuel : `c0ebee94b`, garde G14 : la commande d'arrêt nomme le service, `stop kesh-api -t 120`). Journaux : `kesh-gate-logs/e71/71-5/remed/` et `remed-gate/`.

- **H1** : `arret::ecouter(arret)` pose les flux SIGTERM et SIGINT en tête de `main`, avant la configuration, la sauvegarde d'avant mise à jour et les migrations ; le signal est mémorisé dans le jeton, que rien ne lit avant la fin du démarrage. Si le jeton est déclenché à ce moment, Kesh sort avec le code 0 sans servir ni lancer de tâche. `supprimer_les_partiels_au_demarrage` supprime tout `.partial` de `pre-upgrade/`, `auto/` et de la racine (pré-import). `init: true` conservé.
- **M1, L5** : manuel d'administration réécrit (paragraphe « Arrêt de Kesh » : code 0, coupure au-delà de 8 s, pas d'arrêt pendant un import ou un export, signal mémorisé au démarrage, `.partial` supprimés au démarrage) ; la phrase « pas d'arrêt gracieux » du § Volume est corrigée.
- **M2** : test du binaire `une_requete_en_cours_finit_pendant_l_arret` (POST au corps incomplet, SIGTERM, connexion neuve refusée, corps terminé, réponse reçue, sortie 0) ; test `un_signal_pendant_le_demarrage_laisse_la_base_coherente` (SIGTERM pendant les migrations : aucune ligne `success = 0`, toutes les migrations appliquées, sortie 0 sans servir, `.partial` supprimés) ; test unitaire `un_tour_commence_finit_et_aucun_neuf_ne_demarre` (AC 3, sur `attendre_ou_arret`, que les deux tâches de fond emploient).
- **L1** `biased;` (via `attendre_ou_arret`, jeton d'abord) ; **L2** `pool.close()` dans la borne de 8 s (et à la sortie du démarrage) ; **L3** garde `Drop` qui tue l'enfant du test ; **L4** code 0 confirmé après le délai dépassé (justifié à D3 et au manuel) ; la course de `port_libre` reste déclarée en commentaire.
- **Mutations** (binaire `arret_propre`, 4 tests) : `serveur.abort()` après `arret.cancel()` : **rouge** (`une_requete_en_cours_finit_pendant_l_arret`, 1 échec) ; `auto_backup::spawn` qui ignore le jeton : **rouge** (3 échecs, « Arrêt propre terminé » absent) ; écoute des signaux retirée : **rouge** (4 échecs). Sources restaurées après chacune (`touch`). Écart : un tour **réel** de sauvegarde ou de cours en plein arrêt n'est pas reproduit au binaire (premier tour à 5 min / 60 s, sans crochet d'horloge) ; AC 3 est établi sur `attendre_ou_arret`.
- **Gates** : fmt, clippy `-D warnings` verts ; nextest ciblé 55/55 (`arret_propre`, `arret`, `auto_backup`, `exchange_rates`, gardes lexicales) ; `gate-ci.sh kesh_ci_715` 7231 passés, 0 échoué, 24 ignorés (un premier passage avait rougi `les_services_cites_existent`, G14, corrigé) ; frontend check, i18n, unit, build verts ; E2E complet au port 3715 : 595 passés, 20 ignorés, 7 échecs, exactement les sept de la KF-029 (#97).

### Revue P2 (Sonnet 5.5, 2026-12-01)

Revue P2 (Sonnet) : 0/0/0/4, LOW corrigés (un lot). L1 : doc de `supprimer_les_partiels` et de `supprimer_les_partiels_au_demarrage` alignées sur l'hypothèse « une seule instance par dossier de sauvegarde », dite au manuel. L2 : `pool.close()` de la sortie sans servir sous `DELAI_ARRET`. L3 : angle mort documenté au manuel (second Ctrl-C hors Docker mémorisé, seul `kill -9` force), pas de code : un arrêt forcé au milieu d'une migration est plus risqué que le défaut. L4 : doc de G14 distingue `stop -t 30 kesh-api` (non lue) de `stop kesh-api -t 120` (lue). Gates : fmt, clippy `-D warnings` verts ; nextest ciblé 42/42 (`arret_propre`, `configuration_transmise`, `arret::`) ; `gate-ci.sh kesh_ci_715` 7231 passés, 0 échoué, 24 ignorés.

- 2026-12-01 — Revue P3 ciblée (Haiku) sur `2911949c3` : 0/0/0/1. LOW de texte (manuel : second Ctrl-C « mémorisé », « seul kill -9 ») corrigé par l'orchestrateur, vérifié par grep, sans passe de plus. **Story close.** Tendance des revues : P1 (Opus) 0/1/2/5 → P2 (Sonnet) 0/0/0/4 → P3 ciblée (Haiku) 0/0/0/1 ; aucun reclassement.
- 2026-12-01 — E2E complet sur la tête finale (`d0db4b3ac`, idefix, run `20261201-074412`) : 595 passés, les sept KF-029 seuls.
