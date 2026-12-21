# Story 111-2 : un compte rendu non imputable parce qu'il devient parent laisse une ligne d'audit

Status: in-progress

*Fiche rédigée le 2026-12-20, `bmad-create-story`. Epic 111, **sans migration**. Issue **#1432** (P2 : piste de contrôle incomplète). Code lu sur `kesh-rel0280`. Commits `refs #1432`. Dépôt `accounts.rs` : gate complet même en cours de boucle (exception `kesh-db`).*

## Story

En tant qu'administrateur qui relit le journal d'audit, je veux voir quand et pourquoi un compte est devenu non imputable parce qu'il a reçu un sous-compte, afin de comprendre qu'on ne puisse plus y saisir d'écriture.

## Preuve au code : tous les sites qui passent `postable` à FALSE sur un parent

Les lignes de l'issue (308-325, 1262-1282) sont périmées. Inventaire clos (`grep -rniE "postable *= *(false|\?)|SET postable" crates/*/src` + les migrations), recompté :

| # | Site (`kesh-db/src/repositories/accounts.rs`) | Geste | Trace du parent aujourd'hui |
|---|---|---|---|
| 1 | `create_in_tx` `:401` | création d'un sous-compte | aucune (commentaire `:386-396` : « pas de bump de `version` ») |
| 2 | `update_in_tx_selon` `:1749` | changement de parent d'un compte | aucune ; la trace `account.updated`/`retyped` du compte déplacé (`:1805-1823`) ne dit rien du parent |
| 3 | `reactivate` `:2619` | réactivation d'un sous-compte archivé | aucune (le doc dit « pas de hausse de `version` ») |

Écartés avec preuve : `:1710` (`UPDATE … postable = ?` du compte **modifié lui-même** : son `before/after` porte déjà `postable`, `account_snapshot_json` `:79-103`) ; `journal_entries.rs:7762` (test) ; `bulk_create` `:~2684` et `bulk_create_from_chart_in_tx` `:~2827` (chargement initial d'un plan : `postable` est inséré, aucun `UPDATE` du parent ; le plan entier s'inscrit en une entrée « Plan comptable chargé », `tracabilite-journal-d-audit.tex:266`) ; migration `20260722000001:177` (historique, hors journal) **et sa copie rejouée à la restauration** `crates/kesh-db/src/post_restore/20260722000001_accounts_role_postable.sql:40` et `:48` (`UPDATE accounts a SET a.postable = FALSE …`, `UPDATE accounts SET postable = FALSE WHERE role = 'CurrentYearResult'`) : même raison, backfill historique rejoué à l'import d'une sauvegarde, hors journal (un import n'est pas un geste de plan comptable) ; `archive_guarded` ne touche pas au parent. `kesh-api`, `kesh-seed` : aucun `UPDATE … postable`. `apply_groups` passe par `create_in_tx` (groupe créé : site 1) et par `update_in_tx` (membres rangés sous le groupe, `GroupKind::Attach`/`Reuse` : site 2, `accounts.rs:2162-2189`) : couvert, et **testé** (T1). Le doc `company_invoice_settings.rs:1140` ne fait que le citer.

## Décision sur `version` (tranchée)

**Pas d'incrément de `version` du parent.** Raisons : (a) la règle `effective_postable` (`accounts.rs:169-174`, doc `:165-168`) renormalise **déjà** un `PUT` périmé : un client dont la page date d'avant le sous-compte renvoie `postable: true` et obtient `false` sans conflit ; le verrou optimiste n'a donc rien à protéger ici ; (b) l'incrément ferait rendre `409 OPTIMISTIC_LOCK_CONFLICT` aux clients API qui ont lu le parent avant de lui créer un sous-compte — un changement de contrat observable, sans bénéfice, pour une release `c` ; (c) le doc de `create` dit déjà que `postable` est ici « une conséquence structurelle ». Le choix D2 de la 14-3a est **confirmé**. *Recommandation à Guy si l'agent du contributeur de la TVA demande l'inverse (finding P1-8 du 2026-11-20) : le 409 est la seule conséquence ; l'audit seul suffit à la piste de contrôle.*

## Conception de la trace (variante la plus simple)

Une ligne d'audit **au nom du parent**, action **existante** `account.updated` (déjà au registre `kesh-api/src/audit_labels.rs:87` et traduite : aucun libellé neuf, aucune locale), par `NewAuditLogEntry::par(acteur, …)` avec l'`Acteur` que ces trois fonctions reçoivent depuis la 110-2 (une clé d'API y est donc journalisée comme telle), dans **la même transaction** :
`details = { before: <snapshot parent>, after: <snapshot parent>, cause: { kind: "child_added", childAccountId, via: "created" | "moved" | "reactivated" } }` — `before.postable = true`, `after.postable = false`, `version` inchangée aux deux.
**Seulement si le parent était imputable** (lire `postable` du parent sous `FOR UPDATE` avant l'`UPDATE`) : un deuxième sous-compte, ou un parent déjà non imputable, n'écrit rien. Les trois sites passent par **une fonction privée commune** `mark_parent_non_postable_in_tx(tx, acteur, company_id, parent_id, child_id, via)` (DRY) qui remplace les trois `UPDATE` isolés.

*Angle mort assumé* : l'ancien parent d'un compte déplacé garde son état (règle existante, `:1736-1742`), aucune trace à écrire.

## Critères d'acceptation

- **AC1** — créer un sous-compte sous un parent imputable écrit, en plus de `account.created` du sous-compte, une entrée `account.updated` du **parent** (`entity_id` = parent) dont `before.postable = true`, `after.postable = false`, `cause.via = "created"`, `cause.childAccountId`, dans la même transaction ; la `version` du parent est inchangée.
- **AC2** — idem pour `PUT` changeant le parent (`via = "moved"`) et pour la réactivation (`via = "reactivated"`).
- **AC3** — un parent déjà non imputable (second sous-compte) : aucune entrée du parent.
- **AC4** — par clé d'API `read-write`, l'entrée du parent porte `actor_type = 'api_key'` et la clé (patron `assert_toutes_a_la_cle`, `kesh-api/tests/acteur_cle_e2e.rs` / `common::audit_traces`) ; en session, `'user'`.
- **AC5** — atomicité : si l'insertion de l'audit échoue, le sous-compte n'est pas créé (rollback), et le parent reste imputable.
- **AC6** — la garde `audit_acteur_garde.rs` reste verte (le site écrit par `par(acteur, …)` ; aucune entrée neuve de la table `SITES`) ; `audit_label_registry.rs` vert (action déjà inscrite).
- **AC7** — `PUT` périmé d'un parent (page antérieure au sous-compte) : toujours accepté, toujours `postable = false`, pas de 409 (prouve la décision).

## Tâches

- [ ] **T0** — Recompter l'inventaire (grep ci-dessus, à la main sur chaque `UPDATE accounts SET`) ; écrire l'écart au Change Log.
- [ ] **T1 — Tests rouges** : `kesh-db/tests/accounts_repository.rs` et `account_parent_change.rs` (AC1-AC3, AC5 par échec injecté de l'insertion d'audit), `kesh-api/tests/acteur_cle_e2e.rs` (AC4, un test `cle_cree_un_sous_compte`), AC7 dans `accounts_e2e.rs` ; **regroupement** (`apply_groups`, `GroupKind::Attach` : un compte imputable existant reçoit des membres) : une entrée `account.updated` du parent, `via = "moved"`, une seule même avec plusieurs membres (le premier rend le parent non imputable, M4 le tue), dans `kesh-db/tests/` au binaire du regroupement (à relever à l'étape 0).
- [ ] **T2** — Fonction commune, trois appels ; mettre à jour les commentaires périmés `:386-396`, `:1736-1742`, `:2606-2615` (ils disent « pas de trace »).
- [ ] **T3** — Gate complet (exception `kesh-db`), E2E complet à la clôture.
- [ ] **T4 — Manuel** (§ Manuel), grep du symptôme (« conséquence structurelle », « sans bump »).

## Mutations (production)

- **M1** — retirer l'insertion d'audit du site 1 → rouge AC1. **M2** — idem site 2 → AC2. **M3** — idem site 3 → AC2. **M4** — retirer la lecture préalable de `postable` (écrire à chaque sous-compte) → rouge AC3. **M5** — `Acteur::utilisateur` à la place de `acteur` → rouge AC4. **M6** — incrémenter `version` du parent → rouge AC1/AC7.

## Manuel

`docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex` (liste des gestes du plan comptable), une fois : « un compte qui reçoit un sous-compte devient non imputable ; le journal l'inscrit au nom du parent, sous « Compte modifié », avec le sous-compte en cause (création, déplacement ou réactivation) ». `plan-comptable.tex` (`:63`, `:123`, `:310`, qui disent déjà que le parent devient non postable) : renvoyer au journal, sans redire. Dire aussi que la version du parent ne change pas, à une phrase, si le manuel décrit la version du compte (relever).

## Modules touchés (2)

`kesh-db` (repositories/accounts.rs), `kesh-api` (tests seulement).

## Notes de version

Plan comptable : le journal d'audit inscrit désormais, au nom du compte parent, le passage à « non imputable » quand il reçoit un sous-compte (création, déplacement ou réactivation). Aucune migration, aucun changement de l'API : `c`.

## Recette visuelle

Aucun contrôle visible nouveau ; une capture de l'écran du journal d'audit montrant l'entrée du parent (base de démonstration), hors dépôt.

## Change Log

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW (V1-111-2-1, V1-111-2-2) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `post_restore/20260722000001_accounts_role_postable.sql:36-48` (copie rejouée, présente), `accounts.rs:2162-2189` (`Attach` et `Reuse` rangent les membres par `update_in_tx`). Corrigé : l'inventaire écarte la copie `post_restore/` avec sa raison ; T1 porte un test du regroupement (`Attach`).
- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche.** **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding au-dessus de LOW). Statut : ready-for-dev.

## Dev Agent Record

### Étape 0 (2026-12-21)

- Fusion de `origin/epic/111-corrections-bugs` sans objet : la branche part de `ecf86f92b`, tête de l'epic (`git merge-base --is-ancestor` vrai).
- Lignes citées relues, aucune n'a bougé : `accounts.rs:401` (`UPDATE accounts SET postable = FALSE` de `create_in_tx`), `:386-396` (commentaire « Pas de bump de `version` »), `:1749` (changement de parent, `update_in_tx_selon`), `:1736-1742`, `:2619` (`reactivate`), `:2606-2615`, `:1710`, `:79-103` (`account_snapshot_json`), `:169-174` (`effective_postable`), `:2162-2189` (`Attach`/`Reuse`). Inventaire du grep recompté : trois `UPDATE … postable = FALSE` de production (`:401`, `:1749`, `:2619`), plus `:1710` (le compte lui-même), `journal_entries.rs:7762` (test) et la copie `post_restore/20260722000001_accounts_role_postable.sql:40,48` ; aucun écart avec la fiche.
- Prémisse de T1 à corriger (sans effet sur le comportement voulu) : `GroupKind::Attach` exige une cible qui **a déjà** des sous-comptes actifs (`accounts.rs:2096`, `!has_children` → `NotAGroup`), donc déjà non imputable : il n'écrit rien du parent. Le cas « un compte imputable existant reçoit des membres » est `GroupKind::Reuse` (cible sans sous-compte, `:2099`). Le test du regroupement porte donc sur `Reuse` (une seule entrée du parent, `via = "moved"`, même avec plusieurs membres) et vérifie qu'`Attach` n'en écrit aucune.
