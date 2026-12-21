# Story 112-4 : tests E2E et outillage de recette (lot sans risque)

Status: ready-for-dev

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0), fichier d'epic `_bmad-output/planning-artifacts/epic-112-nettoyage.md`. Branche de développement : `story/112-4-tests-e2e-et-recette`, partie de `main` après l'entrée de la 0.28.0. Les quinze issues et leurs commentaires ont été relus (seize avec **KF-076 (#2195)**, ajoutée à la passe P1 : § 5 bis) (`gh api`, lecture seule), chaque prémisse cherchée au code. **Rien n'a été exécuté** (ni Playwright, ni `shellcheck` hors lecture de décompte, ni mutation) : tout « rouge sous M… » ci-dessous est à voir. Lot **sans risque** : specs E2E, helpers, scripts de `scripts/`, outillage de recette ; **aucun code de production**, aucune migration, aucun contrat d'API.*

## Story

En tant que mainteneur de Kesh,
je veux que les specs E2E ne dépendent plus d'un toast, d'une lecture trop tôt ou d'un clic synthétique, que les scripts de recette tiennent leurs propres mutations, et que cinq défauts de test sans cause établie restent nommés,
afin que le « vert » de l'E2E complet ne se gagne pas par un rejeu, et qu'aucun test ne soit « corrigé » par un délai plus long.

## Questions pour Guy (ouvertes)

- **Q1 — #1503 et #1502 : des outils hors du dépôt.** `perte-assumee.sh` (`kesh-gate-logs/rel0200/`) et `mutations.py` (`kesh-gate-logs/e491d/mut/`) sont de l'outillage de la 0.20.0, **non versionné** ; les défauts sont réels (`perte-assumee.sh:102` et `:133` sautent `^(\+\+\+|---) `). Trois sorties : (a) corriger en place, hors dépôt ; (b) les verser à `scripts/` avec leurs tests (une story de plus) ; (c) les déclarer obsolètes. **Recommandation : (a)**, une preuve jouée sur un diff jetable consignée au Dev Agent Record ; les issues se ferment alors avec la preuve, ou restent ouvertes si Guy veut (b).
- **Q2 — #731 : sort du lot ?** (§ 6.) Recommandation : oui.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1077** | P3 | **Déjà couverte.** `reconciliation-split.spec.ts:354-420` (« R0 », Story 36-2, #1150, #1151) : (a) choisit deux comptes à la souris, tape deux montants, clique *Éclater*, attend la fermeture, puis `montantsDeLEcriture` (`:303`) relit l'écriture par l'API et compare les montants par compte (`eclaterEtVerifier`, `:336`) ; (c) idem avec virgule décimale. L'issue date du 2026-11-13, avant la 36-2. **Reste** : le corps du `POST` n'est pas lu par `waitForRequest`, mais l'écriture créée l'est, ce qui voit une valeur perdue entre l'écran et le serveur. | **écartée** : à fermer avec cette preuve (par l'orchestrateur) |
| **#1780** | P4 | `credit-card-statement.spec.ts:121` : `option.dispatchEvent('mousedown')` toujours là. | **retenue** (§ 1) |
| **#2037** | P4 | Sept sites, quatre specs (§ 2) ; le helper `caisse(ctx)` existe (`helpers/api-fixtures.ts:917`). | **retenue** |
| **#2161** | P3 | Prémisse vraie : `confirmDelete` rappelle `await load()` après la suppression (`invoices/+page.svelte:326-341`), `load()` pose `loadError` (`:263`) ; aucun des quatre tests de `invoices-list-delete-reopen.test.ts` ne couvre « suppression réussie, relecture en échec ». | **retenue** (§ 3) |
| **#478** | P3 | KF-053. Cause **identifiée hors de Kesh** par la trace du 2026-10-03 : Chromium annule les requêtes en vol sur `net::ERR_NETWORK_CHANGED` (interface réseau de l'hôte qui change). Les pistes (option de Chromium, `retries`) sont « non essayées » et aucune n'est établie. | **sort du lot** |
| **#498** | P3 | KF-054. Cause **inconnue** (l'issue le dit), non reproduite ; la trace manque. | **sort du lot** |
| **#994** | P3 | KF-058. Déterministe avec `KESH_E2E_CAPTURES_DIR`, mais la cause (durée ajoutée par les captures ? session expirée ?) **n'est pas établie** : `capture()` (`backup-restore-new-install.spec.ts:94-99`) émule un schéma clair et prend une capture, rien qui touche la session à la lecture. | **sort du lot** |
| **#1021** | P3 | KF-059 : l'auteur du verrou de deux minutes n'a **jamais été identifié**. **Recoupe la story 111-3** (#1666, « pool timed out »), qui le nomme en hypothèses H3 et H4 (`TRUNCATE` bloqué par un verrou de métadonnées, `DO RELEASE_ALL_LOCKS()` qui attend) et prévoit d'y renvoyer #1021. | **sort du lot** : la cause ne se traite pas deux fois |
| **#2058** | P3 | KF-070 : cause **établie** (§ 4). La ligne citée (`:457`) est aujourd'hui `fx-entries.spec.ts:527`. | **retenue** |
| **#2159** | P3 | Cause établie dans l'issue et **confirmée** : `presentes()` (`invoices-paiement.spec.ts:106-113`) attend une ligne déjà visible dans la liste précédente. | **retenue** (§ 5) |
| **KF-076 (#2195)** | P3 | Ajoutée à la passe P1 (décision de l'orchestrateur du 2026-12-21, à confirmer par Guy). `supplier-internal-number.spec.ts:142` (« naît à la validation, se cherche, se trie, survit au brouillon ») lit la liste (`:183-198`) avant la réponse du tri : même classe que #2159 (lecture avant l'état voulu). | **retenue** (§ 5 bis) |
| **#1967** | P4 | `recette-montee.sh:1074` pose « joué en phases 2 et 5 » ; S17a l'asserte (`scripts/tests/recette-montee.test.sh:904-906`) ; aucune mutation consignée. | **retenue** |
| **#1969** | P4 | Recompté ci-dessous. | **retenue** |
| **#1503**, **#1502** | P3, P4 | Prémisses vraies (`perte-assumee.sh:102,133` ; `mutations.py:187-200` : `juger` ne borne pas les échecs). Voir Q1. | **retenues** (Q1) |
| **#731** | P3 | Aucun contrôle de listing coupé ; 119 `lstlisting` aux chapitres FR, une seule macro `\needspace` dans `admin-manual.tex`. | **sort du lot** (§ 6) |

## § 1 — #1780 : un vrai clic

`credit-card-statement.spec.ts:121` : `await option.dispatchEvent('mousedown')` → `await option.click()`. Le `dispatchEvent` ne voit pas une option masquée ou qui ne reçoit pas le pointeur. **Si `click()` rougit**, le défaut est celui que le contournement masquait : le test s'arrête là, **l'issue passe de test à comportement** et sort du lot (ne pas rétablir `dispatchEvent`). Même défaut que #1082, corrigé aux sites de la réconciliation (58-6) : imiter leur forme.

## § 2 — #2037 : sept sites, le helper existe

Remplacer `accounts.find((a) => a.number === '1000')` par `await caisse(ctx)` (rend l'identifiant, `helpers/api-fixtures.ts:917-925`) à : `account-links.spec.ts:539, 779, 1073` ; `invoice-write-off.spec.ts:223` ; `open-items.spec.ts:87, 143` ; `project-reassignment.spec.ts:101`. Les `caisse.id` / `caisse!.id` qui suivent deviennent l'identifiant lui-même ; `open-items.spec.ts:143` garde sa lecture de `accounts` (la vérification `letterable`, `:142`). **Inventaire clos, par le symptôme** (`grep -n "number === '1000'" frontend/tests/e2e/*.spec.ts`) : quatre autres sites existent (`reconciliation-cancel.spec.ts:62`, `reports-groupes-capitaux-propres.spec.ts:55`, `supplier-internal-number.spec.ts:287`, `reminder-fees.spec.ts:152` avec un filtre plus large) : **hors lot** (l'issue nomme quatre specs), à ouvrir en issue **seulement** si leur logique est identique après lecture.

## § 3 — #2161 : suppression réussie, relecture en échec

Test de composant dans `invoices-list-delete-reopen.test.ts` (même montage, `testid` `invoice-list-delete-open`, `invoice-list-delete-dialog`) : le `DELETE` réussit, le `GET` de la liste qui suit échoue ; vérifier (1) `invoice-list-load-error` est visible (`+page.svelte:523-526`), (2) **aucun** `invoice-list-delete-dialog-error` ni avis « Erreur lors de la suppression », (3) la facture supprimée ne figure plus dans la liste affichée avant la relecture (`:335-338`). **Mutation M1** : retirer le `try`/`catch` de `load()` (l'erreur remonte au `catch` de `confirmDelete`) → (2) rougit ; **M2** : n'ôter plus la facture de `items` avant `load()` → (3) rougit. Code de production touché **le temps de la mutation seulement**.

## § 4 — #2058 : le toast d'erreur est sous le pointeur

Le test 9 de `fx-entries.spec.ts` (`:527`) clique `journal-entry-submit` (`:559`), reçoit le refus `FX_RATE_NOT_AFC` : `JournalEntryForm.svelte` affiche alors `toast.error(message)` (`:1285`, branche `isFxRefusalCode`, `:1258`). Le pointeur reste sur le bouton ; le toast apparaît en bas à droite et le recouvre. Sonner **suspend la disparition d'un toast survolé** : au second clic (`:566`) le toast intercepte le clic, Playwright réessaie jusqu'au délai. C'est le défaut exact de **KF-067 (#1284, fermée)**, corrigé dans `opening-balances.spec.ts:213-224` : **reprendre le même geste** avant le second clic : `await page.mouse.move(0, 0)` puis `await expect(page.locator('[data-sonner-toast]')).toHaveCount(0, { timeout: 15000 })`. **Pas de délai ajouté.** Ce qui n'est **pas** établi : que le toast recouvre visuellement le bouton à la largeur de la fenêtre de Playwright (l'issue le suppose, l'avis d'erreur du journal le dit : `intercepts pointer events`). À contrôler par la **recette visuelle** : une capture de l'écran d'édition au moment du refus (largeur par défaut de Playwright, thème clair) ; si le toast couvre le bouton d'envoi **pour un utilisateur réel**, c'est un défaut de page : **issue à part**, hors du lot.

## § 5 — #2159 : attendre l'état filtré, pas une ligne déjà là

`presentes(page, j, attendue)` attend `ligne(attendue)` visible puis lit, mais `attendue` figure déjà dans la liste précédente (`nonEchue` sous `unpaid`, `echue` sous `overdue`). Le correctif de l'issue : à **chaque** étape (`:127-148` et le test suivant, `:156-160`), `await expect.poll(() => presentes(...)).toEqual(attendu)` — la lecture se répète jusqu'à l'état voulu, sans délai fixe. Garder l'assertion de décompte (`invoice-pagination-count`). Valider en rejouant le fichier `--repeat-each=20` (l'issue donne 14 sur 15 à l'état défaillant) **et** en vérifiant qu'une mutation (**M3** : `presentes` rend la liste `all` sans attendre) fait rougir le test.

## § 5 bis — KF-076 (#2195) : attendre la réponse du tri

`supplier-internal-number.spec.ts:142` clique `supplier-invoices-sort-internal-number` (`:184`), attend l'URL (`sort=internalNumber`, `order=asc`) puis lit **tout de suite** l'ordre des lignes (`croissant`, `:187-188`) ; au second clic (`:193`), il lit `numerosAffiches(page).first()` contre `croissant[croissant.length - 1]` (`:196-198`). L'URL change **avant** que la liste triée soit rendue : la lecture voit l'ancienne liste (non triée), et `indexOf` compare des positions de la mauvaise liste. Même classe que #2159 (§ 5). Remède, **sans délai ajouté** : armer `page.waitForResponse` (la réponse de `GET /api/v1/supplier-invoices` portant `sort=internalNumber` et `order=asc`, puis `order=desc`) **avant** chaque clic de tri, l'attendre, puis lire ; ou, au choix du développeur, `await expect.poll(async () => (await numerosAffiches(page).allTextContents()).filter((n) => n !== '—')).toEqual([...triés])` sur l'ordre attendu, au **tri croissant et au tri décroissant**. Les deux sens se couvrent (AC10). Valider `--repeat-each=20` ; **mutation M4** : retirer l'attente de la réponse (lire tout de suite après `toHaveURL`) fait rougir le test sous `--repeat-each=20` (ou, à défaut de rougir de façon déterministe, le dire au Dev Agent Record plutôt que d'inventer un délai). Si la cause réelle n'est pas celle-ci (étape 0 : relire la trace de KF-076), l'issue sort du lot, comme les autres KF.

## § 6 — #1967, #1969, #1503, #1502 ; #731 sort

- **#1967.** Mutation de la ligne `recette-montee.sh:1074` (`CROCHET_DIT="joué en phases 2 et 5"` → texte changé) jouée sur une copie : S17a (`recette-montee.test.sh:904-906`) doit rougir. Consigner la sortie au Dev Agent Record (l'issue admet « jouée une fois à la main et consignée »). Ne rien ajouter à `scripts/` : la campagne de mutations vit hors dépôt.
- **#1969.** Décompte **au 2026-12-20, `shellcheck` 0.11.0, `-S warning`** sur les fichiers du script : **14 constats** — `scripts/synology/recette.sh` 9 (`SC2010` ×8, `SC2034` ×1), `scripts/recette-montee.sh` 2, `scripts/manuel-identite.sh` 1, `scripts/regen-test-schema.sh` 1, `scripts/tests/recette-montee.test.sh` 1 ; par code : `SC2010` 8, `SC2034` 2, `SC2209`, `SC2054`, `SC2046`, `SC1007` 1 chacun. (La CI installe la version du runner : **recompter** au développement.) Corriger les vrais défauts, écrire une exception motivée (`# shellcheck disable=SCxxxx # raison`) pour les autres, puis `KESH_SHELLCHECK_SEVERITE` par défaut à `warning` dans `scripts/shellcheck-scripts.sh:13` (`SEVERITE=${KESH_SHELLCHECK_SEVERITE:-error}`) ; **`ci.yml` ne pose pas la variable** (il lance `bash scripts/shellcheck-scripts.sh` sans elle, `:187-188`) : seul son **commentaire** (`:181-182`, « au seuil `error` ») est à réécrire, avec `docs/testing.md:720` ; la sonde (`scripts/tests/shellcheck-sonde.test.sh`) reste verte. Sans changer le comportement des scripts : `scripts/tests/*.test.sh` verts avant et après. **Attention : `scripts/synology/recette.sh` (9 des 14 constats) n'a aucun test** (`ls scripts/tests` : pas de `recette-synology`) ; les `ls -A … | grep -c …` du script contrôlent des résidus `.tmp` et `.verrou` et un compte réécrit à tort resterait toujours à 0 sans que rien ne rougisse. Pour ce fichier, **préférer l'exception motivée** (`# shellcheck disable=SC2010 # raison`) ; à défaut, prouver la réécriture sur un répertoire jetable (avec et sans résidu : le compte diffère) et consigner la preuve au Dev Agent Record.
- **#1503** (Q1) : reconnaître l'en-tête de diff **par sa position** (la ligne suivant `diff --git`, jusqu'au premier `@@`), non par `^(\+\+\+|---) ` (`:102`, `:133`). Preuve : un diff jetable où une ligne retirée commence par `-- ` et une ajoutée par `++ ` ; avant : non comptées ; après : comptées. **#1502** (Q1) : `juger` (`mutations.py:187`) consigne le nombre d'échecs par mutation et exige un plafond déclaré (valeur par mutation, `S13` : 22, légitime) ; preuve : une mutation qui casse le script en bloc ne passe plus pour « tuée ».
- **#731 sort du lot.** Il n'existe aucun marqueur de listing dans le PDF ; un contrôle exige soit un marqueur par page (`zref`/`\write` dans l'`.aux`), soit un `lstnewenvironment` qui interdit la coupure, plus une cible `make fr`, plus la **correction des coupures existantes** (la 32-1c en comptait douze, 26 frontières candidates) dans des chapitres que l'Epic 77 réécrit. Cela change la mise en page des manuels et dépend de `xelatex` : ce n'est ni sans risque ni un test. **Proposition** : issue/story propre, après les chapitres de l'Epic 77.

## Critères d'acceptation

1. **AC1** : #1780 — le test vert avec `click()` (ou l'issue sort, § 1). **AC2** : #2037 — `grep -n "number === '1000'" frontend/tests/e2e/{account-links,invoice-write-off,open-items,project-reassignment}.spec.ts` ne rend plus rien ; les quatre specs vertes.
2. **AC3** : #2161 — le test de composant vert, **rouge sous M1 et M2**.
3. **AC4** : #2058 — `fx-entries.spec.ts` (test 9) vert **20 fois de suite** (`--repeat-each=20`, base remise à zéro à chaque tour si la spec est en `serial`) ; capture de la recette visuelle jointe.
4. **AC5** : #2159 — vert `--repeat-each=20` ; rouge sous M3.
5. **AC6** : #1967 — mutation rejouée, S17a rouge, consigné ; **AC7** : #1969 — `bash scripts/shellcheck-scripts.sh` vert **au seuil `warning`**, scripts de test verts ; **AC8** : #1503, #1502 — preuves de Q1 consignées. **AC10** : KF-076 — `supplier-internal-number.spec.ts` (test de `:142`) vert `--repeat-each=20`, la lecture de l'ordre attendant la réponse du tri (ou `expect.poll`) **au tri croissant et au tri décroissant** ; rouge sous M4 (ou la raison consignée).
6. **AC9** : #478, #498, #994, #1021, #731 restent **ouvertes**, et chacune reçoit à la clôture un commentaire qui dit pourquoi elle est sortie (cause non établie, ou doublon de la 111-3).

## Tâches (tests d'abord)

1. [ ] Brancher. Relire `docs/testing.md` § *Les échecs attendus* : ne **rien** y reclasser sans rejeu sur `main` (règle du CLAUDE.md).
2. [ ] #2161 : test de composant + M1 et M2. 3. [ ] #2159 : `expect.poll`, `--repeat-each=20` ; M3. 3 bis. [ ] KF-076 : § 5 bis, `--repeat-each=20`, M4. 4. [ ] #2058 : `mouse.move` + attente de disparition ; `--repeat-each=20` ; capture. 5. [ ] #1780. 6. [ ] #2037 (sept sites).
7. [ ] #1967 (mutation), #1969 (recompter, corriger, relever le seuil), #1503, #1502 (Q1).
8. [ ] **Manuel** : aucune règle visible (tests et outillage) — consigner « aucune » au Dev Agent Record. `docs/testing.md` : retirer KF-070 et KF-075 des échecs connus **s'ils y figurent** (`grep -n "KF-070\|KF-075\|2058\|2159" docs/testing.md` ne rend rien aujourd'hui : rien à retirer)  ; **le seuil de shellcheck s'écrit à deux endroits** : `docs/testing.md:720` (« au seuil `--severity=error` ») et le commentaire de `.github/workflows/ci.yml:181` — les réécrire à `warning`, puis `grep -rn "severity=error\|SEVERITE" docs scripts .github` pour les autres.
9. [ ] Gate complet + **E2E complet** au dernier commit de code (montage de `docs/testing.md` § *Prérequis Playwright local* ; `LANG=fr_CH.UTF-8` installée) ; Vitest (`npm run test:unit`, `npm run check`, `npm run build`). `scripts/tests/*.test.sh`.

## Gate

Gate Rust complet non requis (aucun `.rs`), mais **l'E2E complet et Vitest le sont**. Un rouge se juge fichier par fichier contre `docs/testing.md` § *Les échecs attendus* ; un échec n'est « attendu » que rejoué sur `main`.

## Notes de version

Aucune. Sans migration.

## Angles morts assumés

Les cinq issues qui restent ouvertes (AC9) ; les quatre autres recherches du compte 1000 (§ 2) ; la cause d'un toast qui recouvre un bouton, si la recette visuelle la montre (§ 4).

## Hors périmètre

#478, #498, #994, #1021 (dont #1021 ↔ **111-3**), #731, #1077 (couverte). Le comportement des pages (sauf § 1 et § 4, qui sortent si le test voit un défaut).

## Change Log

- 2026-12-20 : fiche rédigée (aucune passe de validation encore).
- 2026-12-21 — **Passe P1 (Opus 5.5), remédiée** (Sonnet 5.5). Décompte de la fiche : 15 → **16 issues** (KF-076 (#2195) entre, décision de l'orchestrateur du 2026-12-21, à confirmer par Guy ; dont 6 hors du traitement : #478, #498, #994, #1021 et #731 sorties, #1077 écartée, déjà couverte). Corrigés : V1-112-4-1 (KF-076 : § 5 bis, AC10, M4, tâche 3 bis) ; V1-112-4-2 (lignes : `recette-montee.sh:1074`, S17a `:904-906`, `shellcheck-scripts.sh:13` ; `ci.yml` ne pose pas la variable, seul son commentaire `:181-182` change). Réfutés : aucun. Prémisses relues au code : `supplier-internal-number.spec.ts:142-198`, `recette-montee.sh:1074`, `recette-montee.test.sh:904-906`, `shellcheck-scripts.sh:13`, `ci.yml:181-188`.

- **2026-12-21 — Passe P3 ciblée (Haiku) sur 5fcee5b47 : aucun finding sur cette fiche. **Validation terminée** (P1 Opus 5.5, P2 Sonnet, P3 ciblée Haiku).** Statut : ready-for-dev.

## Dev Agent Record

*(à remplir au développement)*
- 2026-12-21 — **Passe P2 (Sonnet), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **16 issues listées, 10 traitées**. Corrigé : V2-112-4-1 (`recette.sh` sans test : exception motivée de préférence, sinon preuve sur répertoire jetable). Réfutés : aucun. Prémisses relues au code : `ls scripts/tests` (aucun test de `recette.sh`), `ls scripts/synology`.
