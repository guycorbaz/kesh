# Epic 93 — Dépendances et échéance de 2027

*Créé le 2026-12-04 au soir, sur décision du Project Lead (Guy) du même soir, en complément du plan de la v0.25.0.* Branche `epic/93-dependances-2027`, partie de `origin/main` à `895fa7357`. Release visée : **v0.25.0** (milestone 14, échéance 2026-12-11), numéro **provisoire** jusqu'au tag. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## Objet

Trois montées de dépendances dont une touche la sauvegarde (domaine P1 : un défaut qui perd ou altère des données est un P1), les tests datés de 2026 qui passent au rouge le 1er janvier 2027 (échéance réelle le **2026-12-31**, premier rouge possible à l'heure réelle avant le 2026-12-26), une borne de sécurité du rangement en groupes du plan comptable, et la story de solde.

## Stories

| Story | Issue | Priorité | Modules (production) |
|---|---|---|---|
| 93-1-zip-2-vers-9 | #790 ; revue de #1488 (KF-064) | P3, domaine P1 | `kesh-api` (`zip_read.rs`, `admin_backup/import.rs`, `exports/global.rs`), `Cargo.toml` et `Cargo.lock` |
| 93-2-montees-semver | **à ouvrir** (une issue par problème : à scinder à l'ouverture si les trois montées ne tiennent pas ensemble) | P3 | `Cargo.lock` (`cookie` 0.18.3, indirect par `axum-extra`), `frontend/package.json` et verrou (`@sveltejs/kit` 2.70.4, `@sveltejs/adapter-static` 3.0.11) |
| 93-3-tests-dates-2027 | #1125 (KF-060) | P3, **échéance 2026-12-31** | tests seulement (Rust, Vitest, Playwright), `scripts/` ; aucun code de production |
| 93-4-plan-comptable-groupes-borne | #1901 | à confirmer à la fiche | `kesh-api` ou `kesh-db` (rangement en groupes du plan comptable), tests |
| 93-5-solde-dette-epic | — | — | dette des stories de l'epic ; plafond à fixer par le Project Lead (proposé : 3 issues) |

Cinq stories, sous la borne de six, story de solde comprise. Ordre proposé : **93-3 d'abord** (l'échéance est la plus proche et la fiche existe déjà), puis 93-1, 93-4, 93-2.

### 93-1 — zip 2 vers 9 (#790)

La crate `zip` passe de la 2 à la 9 (`crates/kesh-api/Cargo.toml` l. 66 : `version = "2", default-features = false, features = ["deflate"]`). La story touche la **sauvegarde** : domaine P1. Trois erreurs de compilation sont connues, car `name()` et `file_names()` rendent désormais un `Result` :

- `crates/kesh-api/src/zip_read.rs:166` ;
- `crates/kesh-api/src/admin_backup/import.rs:211` ;
- `crates/kesh-api/src/exports/global.rs:628`.

Preuves exigées à la fiche (le gate vert ne suffit pas) : rejouer `admin_backup_e2e` et `admin_full_import_e2e` ; **importer un `.keshbackup` produit par la 0.24.0** (fichier fabriqué par l'image publiée v0.24.0, sur une installation jetable, jamais sur la base du NAS) ; **importer l'export de Wise** (chemin de l'import d'installation et des fournisseurs de paiement qui lisent des archives) ; revoir la **KF-064 (#1488)** pour dire si la montée la touche ou la résout ; vérifier que les fonctions par défaut désactivées (`default-features = false`) donnent toujours la même compression et la même lecture (chemins non ASCII, grosses archives, garde contre les bombes de décompression de `zip_read.rs`). Manuel : rien de visible attendu ; si un refus change, il s'écrit.

### 93-2 — montées semver

> **Décision de Guy du 2026-12-06** : ces trois montées (#1904) se font à l'intégration de la v0.25.0, sous le gate de la release. La story n'a plus rien à développer ; elle passe à `done` quand la release est dans `main`.

`cookie` 0.18.3 (Rust, dépendance indirecte de `axum-extra` avec la fonction `cookie` : à confirmer à la fiche, `cargo update -p cookie --precise 0.18.3` ou montée d'`axum-extra`), `@sveltejs/kit` 2.70.4 et `@sveltejs/adapter-static` 3.0.11 (frontend). **Issue à ouvrir** (numéro « à ouvrir » ; aucune création GitHub faite ici). Gates : fmt, build, clippy, nextest ; `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E complet (SvelteKit touche le rendu et la navigation) ; contrôle `npm audit` et dépôt de la sortie.

### 93-3 — tests datés de 2027 (#1125, KF-060)

Échéance réelle le **2026-12-31**. **On ne duplique pas la fiche** : la fiche `73-2a-tests-dates-2027` (`_bmad-output/implementation-artifacts/73-2a-tests-dates-2027.md`, branche `story/73-2a-tests-dates-2027`, worktree `/home/gcorbaz/devel/kesh-73-2a`, statut `drafted`, validation P5 faite) **est** la 93-3. Rattachement :

- la fiche garde son nom et son fichier ; la clé du registre dans le bloc de l'Epic 93 est `93-3-tests-dates-2027`, avec un renvoi à la fiche `73-2a-tests-dates-2027` ; la clé `73-2a-tests-dates-2027` du bloc de l'Epic 73 reste `moved` (elle y garde son historique), sa note gagne « reprise par la 93-3 » **à l'intégration**, non ici (cette branche ne touche pas celle de l'Epic 73) ;
- au démarrage de la 93-3, la branche `story/73-2a-tests-dates-2027` se reprend sur la branche d'epic (le plus simple : un `git merge` de la branche de story dans `epic/93-dependances-2027`, sans copier le fichier) ; le **premier commit de la 93-3** change l'en-tête de la fiche (« Epic 93 » au lieu de « Epic 73 », release v0.25.0 au lieu du 2026-12-04) et ses renvois à `epic-73-corrections-suite.md` ;
- la fiche est une fille de la 73-2 découpée par recyclage de ses validations (P1 à P5 : 0/2/3/4, 0/0/2/5, 0/0/4/3, 0/0/2/3, 0/0/2/6) : **au premier recyclage d'une fiche, on propose au Project Lead la variante la plus simple** (CLAUDE.md, *Les cas rares s'écrivent, ils ne se codent pas*). **Décision en attente** : la sixième passe est-elle lancée telle quelle, ou la fiche se simplifie-t-elle (par exemple : corriger les seuls tests qui rougissent le 2027-01-01, sans le préchargement `scripts/date-decalee.mjs` de la D7) ? Sa sœur `73-2b-mutations-jour-suisse` (#1127) reste hors de cet epic.

### 93-4 — borne du rangement en groupes du plan comptable (#1901)

Appliquer la **limite de 100 propositions avant l'allocation**, sans changer le contrat d'erreur (le refus existant, son code et son corps restent ceux d'aujourd'hui ; un test le fige). Fichiers à relever à la fiche (route et dépôt du rangement en groupes du plan comptable, Epic 46). Le cas relève du pattern batch du CLAUDE.md (§ *Pattern batch*) : à lire avant d'écrire.

## Lancement (synchro)

*Forme fixe du CLAUDE.md § Fusions et fichiers communs, objet « [Kesh synchro] Epic 93 : début ».*

- **Périmètre et issues** : #790 (zip 2 vers 9) et #1488 (KF-064, à revoir) ; une issue à ouvrir pour les montées semver (`cookie`, `@sveltejs/kit`, `@sveltejs/adapter-static`) ; #1125 (KF-060, tests datés de 2026) ; #1901 (borne du rangement en groupes).
- **Modules et fichiers touchés** : `crates/kesh-api/src/zip_read.rs`, `crates/kesh-api/src/admin_backup/import.rs`, `crates/kesh-api/src/exports/global.rs`, `crates/kesh-api/Cargo.toml`, `Cargo.lock`, `frontend/package.json` et son verrou, des tests de `crates/` et de `frontend/` (93-3), le fichier du rangement en groupes (93-4, à relever).
- **Migration** : **aucune attendue ni admise.**
- **Contrat de l'API** : aucun changement ; la 93-4 garde le contrat d'erreur.
- **Release visée** : v0.25.0. Priorité : la 93-3 (échéance du 2026-12-31) doit entrer **avant le 2026-12-26** ; si la v0.25.0 ne tient pas, la 93-3 sort seule en release de correction.
- **Dépendances** : aucune dépendance entre les stories, hors la 93-5 en dernier. L'epic ne dépend d'aucun epic absent de `main` ; il ne bloque aucun autre epic.
- **Recoupements de fichiers** (à contrôler à la fiche de chaque story, sur les branches poussées) :
  - **Epic 79** (`epic/79-corrections-1211`) : la 79-2a et la 79-2b touchent `routes/{admin,backup_schedule}.rs` et le manuel d'administration (sauvegardes) ; la 93-1 touche `admin_backup/import.rs` et `exports/global.rs` : même domaine, autres fichiers. Le second arrivé résout.
  - **Contributeur** : `Cargo.toml` et `Cargo.lock` (93-1, 93-2) sont des fichiers communs : `Cargo.lock` se régénère après la fusion. Les montées de la 93-1 touchent des fichiers que l'Epic 74 du contributeur a déjà fait entrer ; rien dans les fichiers communs annoncés pour les Epics 81 à 88 (TVA).
  - **Epics 89, 90, 91** : aucun fichier commun, hors `Cargo.lock` et `frontend/package-lock.json` (la 91 ne monte aucune dépendance).
- **Issues peu coûteuses des modules touchés** : aucune retenue au kickoff.
- **Story de solde** : 93-5, plafond à fixer par le Project Lead.

## Décisions du Project Lead

- **2026-12-04, Guy : création de l'Epic 93 « Dépendances et échéance de 2027 », en v0.25.0**, stories 93-1 à 93-5 comme ci-dessus ; la 93-3 reprend la fiche 73-2a.

## Décisions à prendre (Project Lead)

- **D1 (93-3)** : lancer la sixième passe de validation de la fiche 73-2a telle quelle, ou la simplifier (premier recyclage, CLAUDE.md).
- **D2 (93-2)** : une seule issue pour les trois montées, ou une par montée (règle « une issue par problème »).
- **D3 (93-5)** : le plafond d'issues de la story de solde.
