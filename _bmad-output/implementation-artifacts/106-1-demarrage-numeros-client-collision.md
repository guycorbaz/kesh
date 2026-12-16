# Story 106-1 : Kesh démarre malgré des numéros de client fautifs, et les signale à l'administrateur

Status: drafted

*Fiche rédigée le 2026-12-16 (Sonnet 5.5), branche `epic/106-corrections-bugs` (partie de `origin/main` à `9d8340f3d`). Issue **#2049** (bug, P2, milestone v0.27.0). Une issue, une story. **Sans migration.** Les numéros de ligne ci-dessous sont lus dans ce worktree.*

## Décision de Guy (2026-12-15, au soir), acquise

Kesh **démarre** quand des fiches de client ont des numéros en collision ou trop longs, et les **signale à l'administrateur** ; il ne quitte plus au démarrage. Le contrôle avant restauration n'est pas retenu. Le démarrage protège les données et la disponibilité : ce qui le touche se **code et se teste**, y compris le cas d'une **base de production existante** (saine), sans toucher à `~/kesh/`.

## Questions ouvertes pour Guy (recommandation à chaque fois)

- **Q1. Un contact archivé dont le numéro normalisé dépasse 50 caractères est-il une fiche « à corriger » ?** Aujourd'hui, oui : il fait refuser le démarrage (`backfill.rs:197-206` et `:170`, « refusée MÊME sur un archivé »). Or un archivé est hors de la contrainte d'unicité (colonne générée `client_number_uniq`, `20260814000001_contacts_client_number_canonical.sql:44-47`), `client_number_canonical` ne sert qu'à cette contrainte (seules écritures : `repositories/contacts.rs:263-289` et `575-602`), et un archivé ne se modifie plus (`update` rend `IllegalStateTransition`, `contacts.rs:523` et `:547`) : le signaler le rendrait **incorrigible**, le bandeau resterait allumé à vie. *Recommandation* : ne pas le signaler ; sa canonique reste `NULL`, ce qui est inoffensif ; écrit au manuel en une phrase (cas rare qui ne fausse ni les comptes ni les données). Le texte de la fiche suit cette recommandation (AC3).
- **Q2. Forme du signal.** *Recommandation* : un **bandeau** pour l'Administrateur (modèle `BackupScheduleBanner`, `frontend/src/lib/features/admin-backup/BackupScheduleBanner.svelte`) qui dit le nombre de fiches et renvoie à une **petite page de liste** (plus de trois ou quatre données : un panneau de page, non une fenêtre), chaque ligne renvoyant à la fiche. Variante simple si Guy préfère moins de frontend : bandeau seul, sans page, la liste nominative restant au journal et dans la réponse de l'API (moins utile : l'administrateur ne voit pas quelles fiches).
- **Q3. Classement de la release.** Une route neuve en lecture est un ajout (`c`) ; le démarrage qui ne refuse plus n'est pas une rupture de contrat. *Recommandation* : `c`, sans ⚠️.

## Prémisse vérifiée au code

- `kesh-api/src/main.rs:243-269` : `backfill_client_number_canonical` au boot ; sur `Err(e)` (refus **ou** panne de base), `tracing::error!` puis `std::process::exit(1)` ; l'`acquire` en échec sort aussi (`:264-267`). Seul le journal nomme les fiches.
- `kesh-db/src/backfill.rs:190-233` : le pré-scan calcule la canonique recalculée de **chaque** ligne porteuse d'un numéro ; collisions entre **actifs** de même société, canonique de plus de `CLIENT_NUMBER_MAX_CHARS` (50, `kesh-core/src/text.rs:28`) sur tout le monde ; au moindre constat, `Err(Refused)` et **rien n'est écrit, même pour les fiches saines** (`:233-235`).
- `kesh-api/src/routes/admin.rs:550-570` : la **même** fonction tourne dans la transaction de l'import d'installation, qui refuse en 400 `ImportClientNumberCollision` avec le rapport. **Ce comportement ne change pas** (l'import est tout ou rien ; une sauvegarde fautive « se répare d'abord »).
- Seules les écritures `contacts.rs:263-289` et `575-602` posent `client_number_canonical` ; la saisie par l'interface est gardée par la contrainte (409 `CLIENT_NUMBER_ALREADY_EXISTS`). Le cas qui mène à l'impasse est un dump rechargé à la main ou une base retouchée.
- Aucune migration d'Epic 72 ne touche ni le backfill ni `main.rs` (`git diff main...origin/epic/72-comptes-clients --stat` : `contacts.rs`, `repositories/contacts.rs` seulement, pour un refus à la décoche de `is_client` sans rapport). La PR #1997 de Beat touche `routes/admin.rs` et le manuel d'administration, pas `main.rs` ni `backfill.rs` : conflit mécanique possible dans `admin.rs` seulement si la 106-1 y touche ; **elle n'y touche pas** (AC9).

## Conception

1. **`kesh-db/src/backfill.rs`** : extraire le pré-scan en une fonction **en lecture seule** `scan_client_numbers(conn, company_id: Option<i64>) -> Result<ClientNumberBackfillRefusal, sqlx::Error>` (DRY : la version stricte l'appelle, plus de code dupliqué). Elle porte la règle de la Q1 via un paramètre explicite `ArchivedOverlong::{Refuse, Ignore}` (strict pour l'import = `Refuse`, comportement actuel ; tolérant = `Ignore`).
2. **Variante tolérante** `reconcile_client_numbers_tolerant(conn) -> Result<ToleranceOutcome { written: u64, faulty: ClientNumberBackfillRefusal }, sqlx::Error>` : réconcilie **toutes les fiches saines** (mêmes écritures que la version stricte : canonique recalculée, vacuité D2 ramenée à `NULL` sur les deux colonnes) et **ne touche à aucune fiche fautive** (membres d'un groupe en collision, canonique trop longue d'un actif). Une écriture qui heurte tout de même la contrainte d'unicité (code MariaDB 1062, p. ex. une canonique périmée d'une fiche fautive que la fiche saine recalculée reprendrait) laisse la fiche telle quelle et l'ajoute au compte rendu en `tracing::warn!` ; elle se retente au démarrage suivant (**angle mort assumé**, voir ci-dessous).
3. **`kesh-api/src/main.rs`** : le bloc `4-bis` appelle une fonction de la lib (`demarrage::remplir_numeros_client(&pool)`, nouveau module de `kesh-api`, pour qu'un `#[sqlx::test]` l'exerce : `main.rs` n'est pas testable). Fiches fautives : `tracing::warn!` avec le rapport nominatif (`Display` existant) et **démarrage normal**. Panne de base (`acquire` ou requête en erreur) : **reste `exit(1)`** (ce n'est pas une fiche, Kesh ne peut rien servir sans base).
4. **Signal** : `GET /api/v1/admin/client-number-issues` (Administrateur, refusé aux clés d'API comme tout le bloc `admin_routes`, `lib.rs:332`, `require_not_pat`), **relu à chaque appel** depuis la base (pas d'état gardé au démarrage : le bandeau s'éteint de lui-même dès que l'administrateur a corrigé la fiche), limité à la société de l'utilisateur. Réponse `{ count, collisions: [{ canonical, contacts: [{ id, clientNumber }] }], overlong: [{ contactId, clientNumber, canonicalChars }] }`. Handler en lecture seule, sans audit (convention des backfills, `backfill.rs:27-32`). La garde `crates/kesh-api/tests/services_motif.rs` ne vise que les handlers migrés vers la couche de services : le contrôler au développement et, si elle s'applique, passer par la couche.
5. **Frontend** : `ClientNumberIssuesBanner.svelte` (`frontend/src/lib/features/contacts/`), monté dans `routes/(app)/+layout.svelte` à côté de `BackupScheduleBanner` (`:401`), Administrateur seulement, `role="status"`, lu au montage puis toutes les 30 minutes, échec de lecture = aucun bandeau ; page de liste `routes/(app)/contacts/numeros-a-corriger/+page.svelte` (selon la Q2), chaque ligne renvoyant à `/contacts` avec le numéro en recherche (la page lit déjà `page.url.searchParams`, `contacts/+page.svelte:214`).

## Critères d'acceptation

- **AC1.** Base **saine, déjà remplie** (cas de la production : toutes les canoniques posées par une version antérieure) : le démarrage ne lit que les fiches, **zéro écriture**, rapport vide, comportement identique à aujourd'hui. Le test construit la base par les écritures du dépôt (`repositories/contacts.rs`) sans rien lire de `~/kesh/`.
- **AC2.** Base **saine à canonique vide** (migration neuve sur un parc existant) : toutes les fiches sont remplies, nombre écrit = celui de la version stricte (équivalence testée sur le même jeu).
- **AC3.** Base avec **fiches fautives** (deux actifs en collision, un actif trop long, un archivé trop long) : le démarrage **ne sort pas** ; les fiches saines sont réconciliées ; les fautives gardent exactement leurs colonnes (comparaison avant/après) ; l'archivé trop long n'est **pas** signalé (Q1) et sa canonique reste `NULL`.
- **AC4.** La contrainte d'unicité reste tenue pour les fiches saines : une insertion d'un numéro canoniquement égal à celui d'une fiche saine rend toujours 409 `CLIENT_NUMBER_ALREADY_EXISTS`.
- **AC5.** `GET /api/v1/admin/client-number-issues` : 200 pour un Administrateur avec le contenu décrit ; **403** pour Comptable et Consultation ; **refusé à une clé d'API** ; limité à la société de l'appelant (une collision d'une autre société n'apparaît pas) ; **vide** (`count: 0`) sur une base saine.
- **AC6.** Après correction de la fiche par l'interface (changer son numéro), l'appel suivant ne la liste plus (la lecture est vivante, rien n'est mémorisé).
- **AC7.** La panne de base au démarrage sort toujours en erreur (`exit(1)`) et le message reste celui de `Backfill client_number_canonical : connexion impossible` (le manuel le cite).
- **AC8.** L'import d'installation est **inchangé** : une sauvegarde en collision ou trop longue est refusée en 400 `ImportClientNumberCollision`, rapport nominatif, rien écrit (`admin_full_import_e2e.rs` et `client_number_canonical_backfill.rs` restent verts sans retouche).
- **AC9.** `routes/admin.rs` n'est pas modifié (évite un conflit avec la PR #1997) ; la version stricte garde sa signature.
- **AC10.** Bandeau : visible pour l'Administrateur seulement quand `count > 0`, `data-testid="client-number-issues-banner"` ; absent pour un autre rôle et quand `count = 0` ; sa page de liste porte une ligne par fiche (`data-testid`) ; textes dans les quatre catalogues, repli français identique au catalogue fr-CH (garde G9, `textes_coherents.rs`).
- **AC11.** Journal : un `warn!` par démarrage avec le rapport nominatif ; aucun `error!` ni sortie pour des fiches fautives.

## Tâches (tests d'abord)

1. **Tests rouges, `kesh-db`** (`crates/kesh-db/tests/client_number_canonical_backfill.rs`, mêmes montages `#[sqlx::test(migrator = "kesh_db::MIGRATOR")]`, helpers `seed_company`/`seed_contact`) : AC1, AC2, AC3, AC4, plus la 1062 (canonique périmée d'une fautive).
2. **Tests rouges, `kesh-api`** : nouveau fichier de test du démarrage (appel de `demarrage::remplir_numeros_client` sur base fautive, AC3/AC11) et de la route (AC5, AC6, rôles, clé d'API).
3. Code `kesh-db` (extraction du scan, variante tolérante, `ArchivedOverlong`), vérifier que les neuf tests existants du fichier restent verts.
4. Code `kesh-api` : module `demarrage`, `main.rs` (bloc `4-bis`), handler, route dans `admin_routes`, mise à jour du doc-module de `backfill.rs` (qui dit « le boot refuse », `:9-12`) et du commentaire du bloc 4-bis de `main.rs` (`:243`).
5. Frontend : tests vitest du bandeau (rôle, `count`, échec de lecture), puis composant, page, montage au layout ; i18n quatre locales ; `npm run lint-i18n-ownership`.
6. **Spec E2E** `frontend/tests/e2e/…` : base à une collision posée par SQL brut (en `KESH_TEST_MODE`), l'Administrateur voit le bandeau, ouvre la liste, corrige la fiche, le bandeau disparaît ; sélecteurs par `data-testid` uniquement (garde `e2e-selecteurs-traduits.test.ts`).
7. **Manuel** (tâche ci-dessous).
8. Recette visuelle : captures du bandeau et de la page (thème clair, base de démonstration), dans `kesh-gate-logs/`.
9. Gate complet (exception `kesh-db` : même en cours de boucle) puis E2E complet.

## Mutations qui doivent faire rougir les tests

- **M1.** Remettre `process::exit(1)` sur fiches fautives dans `demarrage` : AC3/AC11 rougissent.
- **M2.** Faire écrire aussi les fiches fautives (retirer l'exclusion dans la variante tolérante) : AC3 (colonnes inchangées) rougit.
- **M3.** Ne rien écrire dès qu'une fiche est fautive (comportement « strict ») : AC3 (fiches saines réconciliées) rougit.
- **M4.** Écrire sur une base saine remplie : AC1 (zéro écriture) rougit.
- **M5.** Retirer l'exclusion de l'archivé trop long : AC3 rougit (Q1).
- **M6.** Retirer le filtre `company_id` de la route : le cas multi-sociétés d'AC5 rougit.
- **M7.** Exiger un rôle plus bas que Admin : les 403 d'AC5 rougissent.
- **M8.** Faire passer l'import par la variante tolérante : AC8 rougit.

## Modules touchés

`kesh-db` (`backfill.rs`, tests), `kesh-api` (`main.rs`, nouveau `demarrage`, nouvelle route, tests), frontend (`features/contacts`, `routes/(app)/+layout.svelte`, page de liste, i18n), `kesh-i18n` (quatre catalogues), manuel d'administration : **cinq**, le plafond de la règle de splitting, non dépassé. Si la Q2 prend la variante « bandeau seul », la page de liste tombe. Pas de dérogation.

## Manuel (tâche, `.tex` seulement)

Une règle s'écrit **une fois** ; ailleurs on renvoie (décision de Guy du 2026-12-15).

1. `docs/manual/fr/chapitres/administration/depannage.tex:85` : retirer « Backfill client\_number\_canonical refusé » de la liste des refus de démarrage (Kesh ne s'arrête plus pour cela) ; **garder** la ligne `:86` (« connexion impossible », qui s'arrête toujours). Le paragraphe d'introduction de la liste (`:83` environ) reste vrai.
2. **Une seule section décrit la règle**, au chapitre de maintenance (`maintenance.tex`) ou de dépannage (à choisir au développement, la règle y figure une fois) : « Numéros de client à corriger » : ce que dit le bandeau, la page de liste, que Kesh démarre et que les fiches saines sont à jour, que les fiches fautives restent telles quelles **et échappent à la détection des doublons tant qu'elles ne sont pas corrigées**, comment les corriger (changer le numéro de l'une des fiches dans l'écran des contacts ; aucune commande SQL), que le bandeau s'éteint seul, qui le voit (Administrateur seulement), le journal (`warn!`).
3. Les cas rares : un contact **archivé** dont le numéro normalisé dépasse 50 caractères n'est pas signalé (il est hors de l'unicité) ; une fiche dont l'écriture se heurte à une valeur périmée d'une fiche fautive se retente au démarrage suivant. Une phrase chacun, dans la section de la tâche 2.
4. `sauvegarde-et-restauration.tex:911` : **ne change pas** (l'import refuse toujours) ; y ajouter seulement un renvoi à la section de la tâche 2 pour « comment corriger », sans répéter la règle. Vérifier que `:862` reste exact.
5. Contrôle : PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) puis `grep` du symptôme (« Backfill client », « refus du boot », « numéros de client ») sur `docs/manual/*/` et `docs/*.md` ; aussi `docs/migrations-idempotence-audit.md:83`, qui dit « boot + fin d'import », exact, à ne pas changer.

## Angles morts assumés (cas rares, écrits, non codés)

- Deux fiches échangeant leurs canoniques périmées par SQL direct : l'écriture saine se heurte transitoirement à la contrainte, la fiche est retentée au démarrage suivant (`warn!`).
- Tant que des fiches fautives existent, un nouvel enregistrement peut se loger dans le même groupe (la contrainte ne voit pas les fautives) ; le groupe grossit au signalement suivant, sans fausser les comptes.
- Un contact archivé trop long (Q1).

## Notes de version (v0.27.0 ou suivante, numéro provisoire)

Kesh **démarre** désormais même quand des numéros de client se heurtent ou sont trop longs une fois normalisés : l'Administrateur est averti par un bandeau et une liste nominative des fiches à corriger, qui s'éteint dès qu'elles le sont. L'import d'une sauvegarde continue de refuser une sauvegarde dans cet état. Sans migration ; ajout d'une route de lecture (`GET /api/v1/admin/client-number-issues`).

## Change Log

- 2026-12-16 : fiche rédigée (Sonnet 5.5), statut `drafted` ; validation adversariale à suivre par un autre agent.
