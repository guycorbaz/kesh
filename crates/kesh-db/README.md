# kesh-db

Couche de persistance MariaDB de Kesh. Schéma, entités, repository pattern.

## Structure

```
src/
├── lib.rs           # Expose les modules + MIGRATOR
├── errors.rs        # DbError enum + map_db_error helper
├── pool.rs          # create_pool(url, max_conn, timeout)
├── entities/        # Structs de données (Company, User, FiscalYear, ...)
└── repositories/    # CRUD par entité (companies, users, fiscal_years)
migrations/          # Migrations SQLx (sqlx migrate run) — audit dans docs/migrations-idempotence-audit.md
tests/               # Tests d'intégration (#[sqlx::test])
```

## Tests d'intégration

Les tests utilisent `#[sqlx::test(migrations = "./test-schema")]` qui crée
une **base de données temporaire par test** (ce n'est pas un rollback de
transaction). La base est clonée puis détruite automatiquement.

Le répertoire `test-schema/` porte le **squash** du schéma — une seule
migration DDL au lieu des 61 cycles du vrai `MIGRATOR` (cf. `test-schema/README.md`).
Seuls les tests qui exercent le chemin des migrations lui-même gardent
`migrator = "kesh_db::MIGRATOR"` ; la liste est tenue en dur par
`tests/test_schema_guard.rs`, qui rougit sur tout écart.

### Prérequis

1. MariaDB en cours d'exécution, **conteneur créé depuis le dépôt principal**
   (jamais un worktree : le montage des droits est relatif au répertoire de
   lancement) :
   ```bash
   docker compose -f docker-compose.dev.yml up -d mariadb
   ```

2. Les droits de l'utilisateur `kesh` — `ALL` sur `\_sqlx\_test%`.* (les bases
   éphémères de `#[sqlx::test]`) et sur `kesh%`.*, **aucun droit global** —
   **sans rien faire à la main** : `scripts/mariadb-init/01-dev-grants.sql` les
   pose à chaque démarrage du conteneur (depuis la Story 22-5, le datadir de dev
   est en tmpfs : tout droit accordé une fois disparaît au redémarrage). Aucun
   `GRANT` à la main : `scripts/check-dev-grants.sh` (lancé par
   `scripts/test-fast.sh`) vérifie que les droits réels sont ceux du fichier.
   Détail, angles morts du garde et remise en état : `docs/testing.md`
   § « Base de dev jetable ».

3. `DATABASE_URL` configurée :
   ```bash
   export DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci'
   ```

4. Le schéma et le seed de la base partagée, **à rejouer après chaque
   redémarrage du conteneur** (même raison qu'au point 2) :
   ```bash
   sqlx migrate run --source crates/kesh-db/migrations
   docker exec -i kesh-mariadb-dev mariadb -uroot -pkesh_dev_root kesh \
     < scripts/seed-dev-db.sql
   ```
   Passer par `sqlx migrate run`, et non par un `mariadb <` sur les fichiers :
   c'est ce qui remplit `_sqlx_migrations`, sans quoi un `cargo run -p kesh-api`
   sur cette base tenterait de tout ré-appliquer. Détails et modes d'échec :
   `docs/testing.md` § « Base de dev jetable ».

### Lancer les tests

```bash
DATABASE_URL='mysql://kesh:kesh_dev@127.0.0.1:3306/kesh?collation=utf8mb4_unicode_ci' cargo test -p kesh-db
```

### Flakiness connue — `#[sqlx::test]` en mode workspace parallèle

Sur MySQL/MariaDB, `#[sqlx::test]` crée une **base de données temporaire
par test** via un meta-système (`_sqlx_test`). Quand `cargo test --workspace`
lance plusieurs binaires de tests en parallèle (unit tests de `kesh-db`,
tests d'intégration `kesh-db/tests/*.rs`, tests de `kesh-api`, E2E
`kesh-api/tests/auth_e2e.rs`), tous ces binaires partagent le même meta-système
SQLx et peuvent entrer en contention sur la création/destruction des DBs
temporaires.

**Symptôme observé** : 1 échec intermittent sur ~4 runs de
`cargo test --workspace` (reproductible < 25 % du temps), typiquement
sur un test de bootstrap ou d'un autre test qui fait `SELECT COUNT(*)`
puis lit/écrit immédiatement. Les runs isolés
(`cargo test -p kesh-db` ou `cargo test -p kesh-api`) ne montrent
**jamais** cette flakiness.

**Contournement** si le flake bloque un CI :

```bash
# Sérialiser la création/exécution des test binaries
DATABASE_URL='...' cargo test --workspace -- --test-threads=1
# OU limiter le parallélisme côté cargo lui-même
DATABASE_URL='...' cargo test --workspace -j1
```

**Ne pas** chercher à corriger le code applicatif sur cette base — c'est
un problème connu du test runner `sqlx::test` sur MySQL, pas un bug
produit. À réévaluer si SQLx ajoute un support transactionnel pour
MySQL (comme sur Postgres).

## Types enum stockés en VARCHAR

Les enums (`OrgType`, `Language`, `Role`, `FiscalYearStatus`) implémentent
manuellement `sqlx::Type<MySql>`, `Encode<MySql>` et `Decode<MySql>` en
déléguant à `String`. Le derive `sqlx::Type` par défaut traite les enums
string-backed comme colonne `ENUM` native MySQL, incompatible avec notre
schéma qui utilise `VARCHAR` + `CHECK` constraints pour la portabilité.

## Verrouillage optimiste

Chaque entité modifiable possède un champ `version: i32`. Les fonctions
`update()` comparent la version fournie avec celle en base :

- Version match → UPDATE réussit, version incrémentée
- Version mismatch → `DbError::OptimisticLockConflict` (409 côté API)
- Entité absente → `DbError::NotFound` (404 côté API)
