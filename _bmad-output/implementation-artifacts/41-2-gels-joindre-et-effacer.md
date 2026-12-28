# Story 41-2 : deux gestes de plus dans le moteur des gels — joindre et effacer une pièce

Status: done

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235. **Sans
migration.** Contrat de l'API : deux champs ajoutés. Code lu sur `f2859c9e2`. Commits `refs #235`. Toutes les cases sont
décidées par le mainteneur (2026-12-25). Le code commence quand il a relu la version 4 du modèle.*

## Story

En tant qu'utilisateur, je veux que Kesh juge « joindre » et « effacer une pièce » par la même table que tous les autres
gestes sur une écriture, afin qu'un livre arrêté le soit aussi pour ses pièces, et que l'écran me dise pourquoi un geste
est refusé.

Cette story pose la règle et l'expose en lecture. Les routes viennent en 41-4a, les boutons en 41-5.

## La règle

| Gel | `AttachDocument` | `DeleteDocument` |
|---|---|---|
| exercice clos | permis | refusé |
| exercice postérieur clos | permis | refusé |
| écriture comptée par un décompte déposé | permis | permis |
| période déposée, avec ou sans ligne codée | permis | permis |
| gel complet d'un compte | refusé | refusé |
| verrou de période | permis | refusé |
| gel des montants | permis | permis |

Aucune case n'est « avec accusé ». Joindre ajoute une pièce et ne change rien aux livres. Sous exercice clos, une pièce ne
s'efface pas, qu'elle ait été jointe avant ou après la clôture ; le moteur n'a pas à les distinguer.

## Prémisses vérifiées au code

1. `Gesture` a trois valeurs (`crates/kesh-core/src/accounting/freezes.rs:162-173`) ; `verdict_of` (`:374-408`) est la
   seule table. Trois bras sont généraux : `(_, Amounts)`, `(AccountFrozenFull, _) => Refuse`,
   `(AccountFrozenAmounts, _) => Permis`. Les deux derniers donnent déjà les cases voulues **sans qu'on les écrive** : le
   compilateur ne les réclamera pas, le test doit les tenir.
2. `EditPermission` (`:413-428`) a un champ par geste ; `edit_permission` (`:450-468`) le remplit. Les seuls `match`
   exhaustifs sur `Gesture` sont dans ce fichier.
3. La réponse est `EditPermissionResponse` (`crates/kesh-api/src/routes/journal_entries.rs:378-388`, conversion
   `:478-487`), portée par le seul `GET /journal-entries/{id}` (`:331, 770`).
4. **Quatre tests supposent trois gestes** par la constante `GESTES` (`freezes.rs:936`) : `:793`, `:1069`, `:1125` et
   `:1216`. Le dernier, `the_early_call_gives_the_same_cause_as_the_full_call`, exige qu'un gel d'exercice ne soit **jamais** permis :
   c'est faux pour `AttachDocument`. Il juge les écrivains du journal, à qui les nouveaux gestes sont étrangers.
5. Deux assertions d'API comparent l'objet entier : `tests/edit_permission_e2e.rs:205-214` et `:262-271`.
6. Le guide documente les trois gestes : `docs/api-external.md:459-472`. Deux textes disent en plus qu'un verdict
   `allowed` n'ouvre pas un geste que `modifiable: false` ferme pour un autre motif (pièce, lettrage…) :
   `api-external.md:474` et la documentation du champ (`journal_entries.rs:326-330`). C'est **faux** pour les deux gestes
   neufs, qui valent pour toute écriture, celle d'une facture comprise. Une troisième copie, `journal-entries.types.ts:218-221`,
   reste juste tant que le type ne porte que trois gestes : 41-5 la corrige avec les champs.

## Critères d'acceptation

- **AC1** — `Gesture::AttachDocument` et `Gesture::DeleteDocument` existent, documentés ; `verdict_of` rend la table
  ci-dessus, et sa documentation la porte, avec deux colonnes de plus.
- **AC2** — Les vingt-quatre cases existantes ne changent pas.
- **AC3** — `EditPermission` porte `attach_document` et `delete_document` ; `verdict(geste)` les rend.
- **AC4** — `GET /journal-entries/{id}` rend `editPermission.attachDocument` et `.deleteDocument`, de la forme des trois
  autres. Les champs existants, leur sens et leurs valeurs sont inchangés ; ni la liste, ni les réponses du `POST` et du
  `PUT`, ni les outils MCP ne les portent.
- **AC5** — À plusieurs gels, la cause est celle du rang le plus strict parmi ceux qui refusent : exercice clos et gel
  complet, `deleteDocument` cite l'exercice et `attachDocument` le gel complet.
- **AC6** — Pour ces deux gestes, `writer_refusal` (que lira 41-4a) et `edit_permission` (que lit l'écran) donnent
  **toujours** la même cause, sur toutes les paires de gels.
- **AC7** — Aucun fichier du frontend ne change. Les types TypeScript et les boutons viennent en 41-5 : un champ
  obligatoire de plus casserait une dizaine de montages de test pour rien aujourd'hui.

## Tâches

- [x] **T0** — Relire les lignes citées à la tête de la branche ;
  `grep -rnE 'Gesture::|EditPermission' crates --include=*.rs | grep -v DuplicateGesture` pour confirmer la prémisse 2.
- [x] **T1 — Tests rouges** (tableau ci-dessous). Garder `GESTES` à trois sous le nom `GESTES_D_ECRITURE` pour `:1216`,
  et ajouter `GESTES` à cinq pour `:793`, `:1069` et `:1125`. Le test des vingt-quatre cases en compte **quarante** et
  change de nom.
- [x] **T2 — Code** : l'énumération, la table, `EditPermission`, la réponse. Écrire les cases neuves gel par gel, sans
  bras général de plus, pour qu'un gel futur oblige à décider.
- [x] **T3 — Documentation** : la table de `verdict_of` ; l'en-tête du module, où le gel complet s'étend aux pièces
  (`:6-8`) ; `docs/api-external.md:459-472` : l'exemple, les deux champs « depuis » la version de la release, et une
  phrase : ils disent ce que permettent les gels, les routes suivent dans la même version. **Restreindre aux trois
  gestes d'écriture** les deux phrases de la prémisse 6 : un motif de `modifiable: false` **autre qu'un gel** ne ferme ni joindre ni effacer ; pour ces deux
  gestes, seul leur verdict compte. Dans
  `freezes.rs`, compléter aussi la liste des rangs (`:45-59`) et les documentations de `VatReturnFrozen` et de
  `PeriodLocked`, qui disent ce que chaque gel refuse ; la portée de `writer_refusal` (`:39-41, 471-484`),
  qui servira aussi aux pièces, avec la garantie d'AC6 ; et « trois gestes », « vingt-quatre cases » (`:772, 1045-1047`).
  La phrase du guide sur le gel complet (`api-external.md:2464`) se complète en 41-4a, avec les routes.
- [x] **T4 — Gates** ciblés. Le gate complet et l'E2E complet restent à jouer, à l'intégration de l'epic.

## Tests et mutations

| Test | Où | Mutation qui doit le faire rougir |
|---|---|---|
| Les quarante cases | `freezes.rs:1049` | **M1** effacer permis sous exercice clos ; **M2** effacer permis sous verrou ; **M3** joindre permis sous gel complet ; **M4** effacer refusé sous décompte déposé ; **M5** joindre refusé sous exercice clos ; **M10** effacer permis sous exercice postérieur clos |
| Effacer et joindre à deux gels (AC5) | `freezes.rs`, à côté de `:1106` | **M6** `edit_permission` remplit `attach_document` par `DeleteDocument` |
| Même cause pour les deux lectrices, toutes paires (AC6) | `freezes.rs`, à côté de `:1177` | **M7** effacer sous exercice clos passé en « avec accusé » : avec un gel complet, les deux lectrices divergent. Comparer le verdict entier : `None` ↔ `Allowed`, `Some(i)` ↔ `Refused(gels[i])` |
| `verdict(geste)` rend le bon champ | le même que M6 | **M8** `verdict(DeleteDocument)` rend `attach_document` |
| Sans gel et gel des montants : objet entier | `edit_permission_e2e.rs:205, 262` | — (les deux champs y sont égaux) |
| Gel complet : les deux gestes refusés, à ajouter à la liste de la boucle | `edit_permission_e2e.rs:236` | — |
| Exercice clos : `attachDocument` permis, `deleteDocument` refusé avec le nom de l'exercice | `edit_permission_e2e.rs:304` | **M9** la réponse échange les deux champs |
| `kesh_ecriture` ne porte toujours pas `editPermission` | `mcp_outils_e2e.rs:3695` (inchangé) | — |

## Gates ciblés

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings`.
- nextest : `package(kesh-core)` entier ; `edit_permission_writers` (`kesh-db`) ; `edit_permission_e2e`,
  `vat_return_freezes_e2e`, `vat_returns_corrections_e2e`, `journal_frozen_inventory`, `mcp_outils_e2e`, `textes_coherents` (`kesh-api`).
- Gate complet et E2E complet à la clôture.

## Captures

Aucune : aucun état visible ne change.

## Limites

- Entre cette story et 41-4a, l'API annonce des verdicts pour des gestes qui n'ont pas encore de route. Les deux sortent
  dans la même release.
- Le moteur ne juge qu'une **écriture**. Une pièce à rattacher n'en a pas : 41-4a l'efface sans le consulter.
- Les droits de l'utilisateur ne sont pas dans le verdict, comme pour les autres gestes.

## Fichiers

`kesh-core/src/accounting/freezes.rs` ; `kesh-api/src/routes/journal_entries.rs` (réponse),
`tests/edit_permission_e2e.rs` ; `docs/api-external.md`.

*En parallèle avec 41-1* : aucun fichier commun, sauf `docs/api-external.md`, à deux endroits éloignés.

## Notes de version

*Avec 41-4a.* `GET /journal-entries/{id}` dit, dans `editPermission`, si l'on peut joindre ou effacer une pièce.

## Dev Agent Record

**Accord** — Le mainteneur a relu la version 4 du modèle le 2026-12-25 et confirmé que la story pouvait commencer telle
quelle. Il demande de renommer le test des vingt-quatre cases : c'est `verdict_of_the_forty_cells`.

**Ce qui a tourné** (2026-12-25, code et documentation au commit `1cf204ac4`) :

| Contrôle | Résultat |
|---|---|
| `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` | verts |
| nextest `kesh-core` entier | 1068 passés, 0 ignoré |
| nextest `edit_permission_writers` (`kesh-db`) | 11 passés |
| nextest des six binaires nommés de `kesh-api` | 151 passés |

**Ce qui n'a pas tourné** : la nextest complète, `scripts/gate-ci.sh`, les gates du frontend (aucun fichier n'y change) et
l'E2E complet. Ils se jouent à l'intégration de l'epic.

**Rouge d'abord** — Dans `kesh-core`, les tests ne compilent pas sans les deux gestes (10 erreurs). Dans `kesh-api`, le rouge
a été relevé après coup, les deux champs retirés de la réponse : 2 tests sur 2 échouent.

**Mutations** — dix sur dix rouges, puis rétablies :

| Mutation | Tests rouges |
|---|---|
| M1 effacer permis sous exercice clos | quarante cases ; deux gels |
| M2 effacer permis sous verrou | quarante cases |
| M3 joindre permis sous gel complet | quarante cases ; deux gels ; table des niveaux et des dates |
| M4 effacer refusé sous décompte déposé | quarante cases |
| M5 joindre refusé sous exercice clos et postérieur clos | quarante cases ; deux gels |
| M6 `attach_document` rempli par `DeleteDocument` | deux gels ; même cause pour les deux lectrices |
| M7 effacer « avec accusé » sous exercice clos | quarante cases ; deux gels ; même cause pour les deux lectrices |
| M8 `verdict(DeleteDocument)` rend `attach_document` | deux gels ; même cause pour les deux lectrices |
| M9 la réponse échange les deux champs | `l_exercice_clos_est_nomme` |
| M10 effacer permis sous exercice postérieur clos | quarante cases |

M9 a été jouée sur le code final, les neuf autres au commit `79d66876f` : `freezes.rs` n'a changé ensuite que dans ses
commentaires.

**Choix** :

- Les deux bras généraux des gels de compte (`(AccountFrozenFull, _)`, `(AccountFrozenAmounts, _)`) restent tels quels ; le
  test tient leurs cases (prémisse 1). Les cases des autres gels sont écrites.
- Le test d'AC6 ajoute aux sept gels la période déposée sans ligne codée et un second gel complet, de même rang que le
  premier : 81 paires, dans les deux ordres.
- Le guide dit « depuis la v0.30.0 ». Ce numéro est **provisoire** : à contrôler à la release.
- La documentation de `writer_refusal` disait « pour `Amounts`, tous les gels refusent », ce qui est faux pour une période
  déposée sans ligne codée. La phrase dit maintenant qu'aucune case de `Amounts` n'est « accusé ».

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25, validation P1** (complète) — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW, tous vérifiés au code et corrigés. Le
  MEDIUM : deux textes du contrat devenaient faux (prémisse 6, T3). Les LOW : portée d'une réponse contraire à Q2, quatre
  tests et non trois, M7 précisée, M9 à sa ligne, documentations du module.
- **2026-12-25, validation P2** (complète) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW : **validation terminée**. Les LOW,
  vérifiés au code, sont corrigés ensuite, dans le texte seul : portée exacte de la phrase du guide, troisième copie
  laissée à 41-5, gate `textes_coherents`, forme du test d'AC6, documentations de `freezes.rs`.
- **2026-12-25, version 3.1 du modèle** — neuf cases marquées « en attente » (Q2, Q3, Q7, Q8) : le mainteneur demande
  qu'on attende ses réponses. La fiche revient à `backlog`. Aucune valeur de case ne change ; après les réponses, une
  passe ciblée relit la table et ce qui en découle.
- **2026-12-25** — « Joindre sous exercice postérieur clos » passe de Q8 à Q7 : cette case demande aujourd'hui un accusé pour
  changer un libellé, comme les deux autres de Q7.
- **2026-12-25, version 4 du modèle** — les neuf cases en attente sont décidées. Une seule valeur change : effacer sous
  exercice postérieur clos, de « permis » à « refusé » ; M10 la garde. Les conséquences d'une réponse contraire sont retirées.
- **2026-12-25, passe ciblée P3** (la table et ce qui en découle) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW : **validation
  terminée**. Les LOW sont corrigés dans le texte : ligne du gel complet au tableau des tests, un numéro de ligne, une
  justification qui ne valait que pour joindre, une phrase du guide confiée à 41-4a.
- **2026-12-25, développement** — tests rouges, code, documentation ; dix mutations sur dix rouges ; gates ciblés verts
  (Dev Agent Record). La nextest complète et l'E2E complet se joueront à l'intégration de l'epic. Branche `epic/41-pieces`
  reprise (artefacts seuls). Statut `review`.
- **2026-12-25, revue de code P1** (complète) — 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW : **revue terminée**. Aucun ne touche
  une ligne de code exécutable ; tous sont traités. L1 : le guide et la documentation du champ disent que les droits et les
  limites de la route s'ajoutent au verdict. L2 et L3 : la T6 de la 41-4a retire la phrase provisoire du guide et complète
  celle des codes de refus. L4 : l'epic passe à `in-progress` au registre. Après ces corrections : `cargo fmt --check` et
  `textes_coherents` verts. Statut `done` ; gate complet à la fin de l'epic.
