# Story 101-7 : solde de la dette des Epics 94 et 96

Status: ready-for-dev

*Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/101-7-solde-dette-epic` partie de `origin/epic/101-corrections-0270` (`4c0c4ecb7`). Rien n'a été compilé ni exécuté ; les constats sont lus au code de cette tête. Fichier d'epic : `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`.*

## Story

En tant que mainteneur de Kesh,
je veux solder quatre issues de dette laissées par les Epics 94 et 96 (dont les stories de solde 94-9 et 96-5 sont retirées),
afin que des tests prouvent ce qu'ils annoncent, que la CI ne reste pas sur une image appelée à disparaître, et qu'un code mort disparaisse, sans que rien ne change pour l'utilisateur.

## Inventaire de la dette (tâche de rédaction, faite le 2026-12-10)

Sources : fiches `94-*.md` et `96-*.md` (sections « issue ouverte », « restes », Change Log), fichiers d'epic 94 et 96, `sprint-status.yaml`, `gh issue list --state open`.

- **Epic 96** : aucune issue ouverte n'est née de ses stories (96-1, 96-4, 96-6 à 96-11 ; 96-2 et 96-3 sont des reprises de l'Epic 101). Rien à solder de ce côté.
- **Epic 94** : les restes ouverts sont ceux du tableau ci-dessous. **Aucune des issues relues n'est déjà corrigée** (relues au code, § suivant) : aucune fermeture avec preuve à proposer.

**Plafond : quatre issues** (décision de Guy, 2026-12-09). **Retenues : #1989, #1966, #1499, #1930.** Critères : sans migration, sans changement d'API, sans règle métier changée ; P3 d'abord, puis le plus ancien ; aucune déjà retenue ailleurs (grep des numéros dans `sprint-status.yaml` et les fichiers d'epic : #1989, #1966, #1499, #1930 n'y sont portées par aucune story) ; aucun recoupement avec l'Epic 99 (`epic/99-listes-et-contacts`), l'Epic 100 (`epic/100-socle-interface-suite`) ni la PR #1997 de Beat, sauf le point déclaré à D1.

## Décisions (prises en autonomie, selon les règles)

- **D1 — #1989 : un seul site recoupe la PR #1997.** `frontend/tests/e2e/fx-entries.spec.ts` est dans la liste de fichiers de la PR #1997 (import de `retirerInscriptions` ; `afterEach` ; autres régions que la ligne 574). Une issue ne se résout pas par morceaux : elle est retenue entière, et **la 101-7 se développe après l'entrée de la PR #1997 dans `main`** (déjà la règle des stories 101-4 à 101-6 ; la 101-7 est la dernière, `epic-101` § ordre). Si la PR n'est pas entrée à ce moment, le site `fx-entries.spec.ts:574` est le seul à reprendre `main` avant de le toucher (tâche 0).
- **D2 — #1499 : variante la plus simple.** Le remède conçu à la 49-5 (verrou `flock` par port, `49-5-lot-c-reporte-1499.md`) a été retiré une fois pour recyclage ; au premier recyclage on propose la variante simple (CLAUDE.md § *Les cas rares s'écrivent*). La variante retenue : **réserver chaque port par un fichier verrou `flock` pris dans le shell principal et gardé jusqu'à la fin du script**, sans autre mécanisme ; si la validation de la fiche recycle, **le Project Lead tranche** (variante : refuser le second lancement par un verrou unique sur tout le script).
- **D3 — #1966 : `release.yml` ne s'éprouve qu'à une release.** `codeql.yml` s'éprouve sur la PR. Pour `release.yml`, le changement est préparé et relu (client `mysqladmin` de l'image 26.04 : `release.yml:87`, même réglage sans TLS que `ci.yml`), et **la première release qui suit le valide** ; le retour à `ubuntu-24.04` tient en une ligne et s'écrit dans le commentaire du fichier. Voir « Risque » ci-dessous.
- **D4 — #1930 : on retire le code mort, on ne l'adapte pas.** Décision du Project Lead du 2026-12-03 (une instance, une société) : la portée « toutes les sociétés sous votre gestion » n'a plus d'objet.
- **Questions au Project Lead** (non bloquantes) : aucune, hors la variante de D2 si la validation recycle.

## 1. #1989 — six contrôles « aucun message affiché » qui réussissent même si un message paraît (P3, `technical-debt`)

**Constat (lu au code).** `expect(page.locator('[data-sonner-toast]')).toHaveCount(0)` réessaie jusqu'au délai : un message qui disparaît après quatre secondes le satisfait. Sites vérifiés présents : `frontend/tests/e2e/date-filtre-frappe.spec.ts:110` et `:120` ; `fx-entries.spec.ts:574` ; `invoice-create-unknown-outcome.spec.ts:112` ; `journal-entry-unknown-outcome.spec.ts:125` ; `supplier-invoice-unknown-outcome.spec.ts:315` (`[data-sonner-toast][data-type="warning"]`). Six sites, cinq fichiers.

**Correction.** Pour chaque site : attendre l'événement qui précède le message éventuel (réponse réseau, `waitForResponse`, ou l'état d'écran qui le suit), laisser rendre deux images, puis compter **une seule fois** (`expect(await …count()).toBe(0)`). Modèle déjà dans le dépôt : `frontend/tests/e2e/company-name-header.spec.ts:170-185` (#1588). Ne pas factoriser à la légère : si trois sites ou plus ont la même séquence, un helper dans `frontend/tests/e2e/helpers/` (DRY) ; sinon, en ligne.

**Test.** Pour **chaque** site, une mutation temporaire qui fait paraître un toast (par exemple retirer le garde, ou émettre le message dans le composant) : le test **doit rougir** ; consigner les six mutations au Dev Agent Record, puis les restaurer (toucher le fichier après restauration : cargo/vite gardent l'artefact muté). Contrôle négatif : le test vert sans mutation, rejoué trois fois.

## 2. #1966 — `release.yml` et `codeql.yml` sur Ubuntu 26.04 (P3, `technical-debt`)

**Constat (lu au code).** `.github/workflows/codeql.yml:20` et `.github/workflows/release.yml:18` portent `runs-on: ubuntu-24.04` ; `ci.yml` est déjà passé à 26.04 (story 94-7, PR #1957). `release.yml:87` attend la base par `mysqladmin ping -h 127.0.0.1 -P 3306 -uroot -pkesh_root --silent`, que le client de l'image 26.04 peut refuser (TLS par défaut) : reprendre le réglage de `ci.yml` (client sans TLS).

**Correction.** Les deux fichiers sur `ubuntu-26.04`, avec les réglages que `ci.yml` a demandés. Commentaire en tête de `release.yml` : l'image d'origine et le retour en une ligne.

**Test.** `actionlint` s'il est installé, sinon lecture ; `codeql.yml` : la CI de la PR le joue ; `release.yml` : **non éprouvé avant la prochaine release** (D3, risque nommé au compte rendu de la PR et aux notes de la release). Contrôle de cohérence : `grep -rn "ubuntu-24.04" .github/` ne rend plus que les occurrences motivées.

## 3. #1499 — `recette-montee.test.sh` : deux exécutions simultanées prennent les mêmes ports (P3, `technical-debt`)

**Constat (lu au code).** `scripts/tests/recette-montee.test.sh:403-410` : `port_libre` constate qu'un port n'est pas à l'écoute (`ss -ltn`) mais ne le **réserve** pas ; deux copies lancées ensemble choisissent `PA=23310` et `PB=23410`. Le script sous test refuse alors (`scripts/recette-montee.sh:153-157`). Le remède conçu et ses tests sont dans `_bmad-output/implementation-artifacts/49-5-lot-c-reporte-1499.md` (à relire, constats encore ouverts compris).

**Correction (D2).** Réserver chaque port par un verrou `flock` sur un fichier par port (dans un dossier de verrous du `$TMPDIR` du test), pris **dans le shell principal** (non dans une substitution de commande, dont le descripteur se ferme à la sortie du sous-shell : c'est la cause du recyclage de la 49-5) et gardé jusqu'à la fin ; libération par le shell à sa sortie. `port_libre` ne rend plus qu'un port dont le verrou est pris. **Hors de l'issue** : l'arrêt sous `set -e` avant le résumé (#1547).

**Test.** Test de la collision elle-même : deux exécutions réelles simultanées du script de test, bornées (`timeout`, jamais sans plafond : les tests shell restent bornés), qui choisissent des ports **distincts** ; mutation : retirer le `flock` (le test doit rougir). `shellcheck` au seuil de la CI (`scripts/shellcheck-scripts.sh`).

## 4. #1930 — dialogue de correction « toutes les sociétés sous votre gestion » jamais rendu (P4, `technical-debt`)

**Constat (lu au code).** `frontend/src/lib/features/exchange-rates/exchange-rates-access.ts:12` : `CAN_MANAGE_SEVERAL_COMPANIES = false` ; `ExchangeRatesScreen.svelte:64, :79-82, :265, :751` (prop `canManageSeveralCompanies`, branches `{#if canManageSeveralCompanies && pendingCorrection}`) ; `CorrectionDialog.svelte:5, :62` (clé `exchange-rates-correction-scope-managed`) ; clé dans les quatre catalogues (`fr-CH` `:4535`, `de-CH` `:4453`, `en-CH` `:4459`, `it-CH` `:4454`, lignes de cette tête) ; tests `ExchangeRatesScreen.test.ts:49, :56, :319, :339, :347` ; entrée de G18-ter dans `crates/kesh-api/tests/textes_coherents.rs`. Le dialogue n'est jamais rendu.

**Correction.** Retirer la constante, la prop et les branches mortes de `ExchangeRatesScreen.svelte`, le dialogue entier `CorrectionDialog.svelte` s'il n'a plus d'autre usage (grep de ses importeurs d'abord ; sinon, seulement l'option « toutes les sociétés »), la clé `exchange-rates-correction-scope-managed` aux quatre catalogues, et l'entrée de G18-ter qui la couvrait ; adapter les tests qui forçaient `canManageSeveralCompanies: true`. **Aucun comportement visible ne change** : si le grep montre un usage vivant du dialogue, la correction se réduit à l'option et la story l'écrit au Dev Agent Record.

**Test.** `npm run test:unit` (Vitest : le décompte `sitesTotal` de `i18n-keys.test.ts` se recompte depuis la source), `npm run lint-i18n-ownership`, `cargo nextest run -E 'binary(textes_coherents)'` ; contrôle : `grep -rn "scope-managed\|canManageSeveralCompanies\|CAN_MANAGE_SEVERAL" frontend crates docs` est vide.

## Tâches

- [ ] **0. Étape 0.** Reprendre `epic/101-corrections-0270` ; vérifier que la PR #1997 est dans `main` (D1) ; relire les quatre constats au code de la tête (les lignes dérivent) ; brancher avant tout `Edit`.
- [ ] **1. #1989** (section 1), un commit.
- [ ] **2. #1966** (section 2), un commit.
- [ ] **3. #1499** (section 3), un commit.
- [ ] **4. #1930** (section 4), un commit.
- [ ] **5. Manuel** (ci-dessous).
- [ ] **6. Gates.** Gate ciblé entre les tâches ; gate complet (base remise à zéro), Vitest complet, E2E complet au dernier commit de code (les sept échecs KF-029 seuls) ; E2E : les six specs de #1989 jouées en premier.
- [ ] **7. Clôture.** Cités `refs #N` dans les commits, aucun mot-clé de fermeture ; les issues se ferment à l'entrée de l'epic dans `main`, preuve à l'appui.

## Manuel (tâche 5)

Règle : toute règle visible s'écrit au manuel. **Les quatre issues ne touchent aucune règle visible** (tests, CI, script de test, code mort jamais rendu). Tâche : le confirmer au manuel, **PDF compris** — `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` puis `grep -ci "sociétés sous votre gestion\|toutes les sociétés"` sur les manuels FR ; un résultat non vide pour #1930 transformerait la tâche en correction de promesse fausse (§ *Une promesse fausse dans la documentation*). Sinon : rien à écrire, dit au Dev Agent Record. `docs/testing.md` : si #1499 change la façon de lancer le test du script, une phrase.

## Notes de version

*Pour le CHANGELOG, assemblé à l'intégration.* Interne : « Le contrôle des messages d'erreur de six tests de bout en bout ne peut plus réussir à tort ; les tâches de publication et d'analyse de sécurité passent à Ubuntu 26.04 ; deux exécutions simultanées du test de la recette de montée ne se heurtent plus ; un dialogue de correction de cours jamais affiché est retiré. Aucun changement pour l'utilisateur. » Risque pour l'administrateur : aucun.

## Risque

`release.yml` n'est joué qu'à une release : une erreur ne se verrait qu'au tag. Le retour à `ubuntu-24.04` est une ligne ; la release qui suit le surveille (D3).

## Dette non retenue (restée ouverte, avec sa raison)

| Issue | Prio | Raison |
|---|---|---|
| #1994 (cinq décors `DuplicatePolicy::Confirmed` sans motif) | P4 | recoupe la PR #1997 (`repositories/accounts.rs`, `journal_entries.rs`) ; au-delà du plafond |
| #1931 (archivage du compte des frais de rappel : lien vers Facturation) | P3, bug | **défaut de comportement** : une story de correction, une issue ; recoupe la PR #1997 (`accounts/+page.svelte`, `plan-comptable.tex`) |
| #1944 (sélecteur de compte parent propose des comptes refusés) | P4 | la liste des comptes ne porte pas la désignation : changement d'API probable, hors critères |
| #727 (gardes lexicales : cinq copies) | P3 | sortie de la 94-5 ; une story à elle, sur un module partagé et un inventaire clos |
| #1968 (MariaDB de dev : recréer le conteneur, mesurer le tmpfs) | P3 | demande l'accord du Project Lead et la station, non du dépôt |
| #1446, #1447 (recette : reprise d'une migration interrompue ; refus par la version d'avant) | P3 | étapes de recette de release, plus larges qu'une story de solde |
| #1506 (listes de comparaison de la recette de montée) | P3 | plus qu'un lot, dette documentée sortie de la 94-7 |
| #1967, #1969 (recette-montee.sh ; shellcheck au seuil warning) | P4 | au-delà du plafond ; #1969 est ouverte sur un compte à faire |
| #1698, #1699 (actions CI en v3 / Node 20) | P3, P4 | laissées à l'Epic 93 (fichier d'epic 94) |
| #1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928 (lot de la 94-3b) ; #1527, #1777 | P3-P4 | **reprises** de l'Epic 101 sous condition (94-3b), non de la solde |
| #1925 (compte archivé affiché « #6 ») | P4 | née de la 90-3, non des Epics 94 ou 96 |

La dette de l'Epic 101 elle-même (LOW sortis du périmètre des stories 101-1 à 101-6) s'ajoute à ce tableau à la clôture, **dans le même plafond de quatre** : s'il est atteint, le reste va en issue (une par problème).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Fiche rédigée (Sonnet 5.5, `bmad-create-story`) : inventaire des Epics 94 et 96, quatre issues retenues (#1989, #1966, #1499, #1930), aucune déjà corrigée, dette non retenue écrite avec sa raison. Validation à lancer (Review Iteration Rule, modèle autre qu'à la rédaction). |
