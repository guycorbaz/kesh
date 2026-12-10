# Story 101-7 : solde de la dette des Epics 94 et 96

Status: ready-for-dev

*Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/101-7-solde-dette-epic` partie de `origin/epic/101-corrections-0270` (`4c0c4ecb7`). Rien n'a été compilé ni exécuté ; les constats sont lus au code de cette tête. Fichier d'epic : `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`.*

## Story

En tant que mainteneur de Kesh,
je veux solder deux issues de dette laissées par les Epics 94 et 96 (dont les stories de solde 94-9 et 96-5 sont retirées),
afin que des tests prouvent ce qu'ils annoncent et que la CI ne reste pas sur une image appelée à disparaître, sans que rien ne change pour l'utilisateur.

## Inventaire de la dette (tâche de rédaction, faite le 2026-12-10)

Sources : fiches `94-*.md` et `96-*.md` (sections « issue ouverte », « restes », Change Log), fichiers d'epic 94 et 96, `sprint-status.yaml`, `gh issue list --state open`.

- **Epic 96** : aucune issue ouverte n'est née de ses stories (96-1, 96-4, 96-6 à 96-11 ; 96-2 et 96-3 sont des reprises de l'Epic 101). Rien à solder de ce côté.
- **Epic 94** : les restes ouverts sont ceux du tableau ci-dessous. **Aucune des issues relues n'est déjà corrigée** (relues au code, § suivant) : aucune fermeture avec preuve à proposer.

**Plafond : quatre issues** (décision de Guy, 2026-12-09). **Retenues : #1989, #1966** ; deux places restent libres, dont une pour la dette propre de l'Epic 101 (tableau final). **#1930 est sortie** (décision de Guy du 2026-12-10, tableau « Dette non retenue »). Critères : sans migration, sans changement d'API, sans règle métier changée ; P3 d'abord, puis le plus ancien ; aucune déjà retenue ailleurs (grep des numéros dans `sprint-status.yaml` et les fichiers d'epic) ; recoupements avec les autres travaux : D1.

**#1499 n'est pas retenue** (elle figurait à la première rédaction). Ce n'est pas une dette des stories des Epics 94 ou 96 : elle naît des stories 33-10 et 49-1d, a recyclé en 49-5 (V1-1, V2-2, V3-1, V3-2), et la 94-7 l'a écartée (« une story à elle »). Elle reste ouverte et **est rendue au Project Lead pour être planifiée ailleurs** (une story à elle, avec la conception de `49-5-lot-c-reporte-1499.md` : dossier de verrous partagé par utilisateur, test déterministe sans processus de fond).

## Décisions (prises en autonomie, selon les règles)

- **D1 — Recoupements, relevés le 2026-12-10.** **Liste soumise à l'agent du contributeur** : la liste de la 101-7 (#1989, #1966 et #1930, cette dernière sortie ensuite) lui a été soumise par courriel le 2026-12-10 (§ *Cadence*, décision de Guy du 2026-12-04) ; **réponse attendue avant T0**, la story ne se développe pas sans elle. Fichiers de la PR #1997 (`gh api repos/guycorbaz/kesh/pulls/1997/files --paginate`, 751 fichiers) qui sont aussi de cette story : `frontend/tests/e2e/fx-entries.spec.ts` (#1989). Les autres fichiers de #1989 (`date-filtre-frappe`, `invoice-create-unknown-outcome`, `journal-entry-unknown-outcome`, `supplier-invoice-unknown-outcome`) et les workflows de #1966 n'y figurent pas. **La PR #1997 touche aussi les sites de mutation de #1989** : `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` et `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte` ; pas de conflit de texte (mutation restaurée, rien de commité), mais la branche d'issue inconnue et les lignes citées (`+page.svelte:766/:780`) peuvent avoir bougé : à relire au code de la tête avant de muter. Epics 70, 80, 98, 99 et 100 : aucun fichier de cette story (`git diff --name-only origin/main...origin/epic/<N>`). Conséquence : une issue ne se résout pas par morceaux, et **la 101-7 se développe après l'entrée de la PR #1997 dans `main`** (déjà la règle des stories 101-4 à 101-6 ; la 101-7 est la dernière, `epic-101` § ordre). Si elle n'y est pas à ce moment, **la story attend entière** (#1989 sur `fx-entries.spec.ts`) ; elle ne se découpe pas.
- **D2 — #1499 sort de la fiche** (validation P1, M-2) : voir l'inventaire. L'issue reste ouverte, rendue au Project Lead ; rien de son remède n'est repris ici.
- **D3 — #1966 : `release.yml` ne s'éprouve qu'à une release.** `codeql.yml` ne tourne que le lundi sur la branche par défaut et à la demande (`on: schedule`, `workflow_dispatch`, pas `pull_request`) : il ne s'éprouve ni sur la PR ni avant son premier passage après l'entrée dans `main`, sauf lancement manuel (`gh workflow run codeql.yml --ref <branche>`, par l'orchestrateur ou Guy). Pour `release.yml`, le changement est préparé et relu (client `mysqladmin` de l'image 26.04 : `release.yml:87`, où `--skip-ssl` ne se pose que si le contrôle de T0 le trouve listé), et **la première release qui suit le valide** ; le retour à `ubuntu-24.04` tient en une ligne et s'écrit dans le commentaire du fichier. Voir « Risque » ci-dessous.
- **Questions au Project Lead** (non bloquantes) : aucune. À lui annoncer : #1499 rendue, à planifier dans une story à elle ; #1930 sortie (décision du 2026-12-10), à traiter après l'entrée de la #1997 ; rattachement des milestones : #1989 est au milestone « Plus tard » et #1966 n'en a aucun ; à la clôture, ils prennent celui de leur release (v0.27.0 proposé ; le rattachement est sa décision).

## 1. #1989 — six contrôles « aucun message affiché » qui réussissent même si un message paraît (P3, `technical-debt`)

**Constat (lu au code).** `expect(page.locator('[data-sonner-toast]')).toHaveCount(0)` réessaie jusqu'au délai : un message qui disparaît après quatre secondes le satisfait. Sites vérifiés présents : `frontend/tests/e2e/date-filtre-frappe.spec.ts:110` et `:120` ; `fx-entries.spec.ts:574` ; `invoice-create-unknown-outcome.spec.ts:112` ; `journal-entry-unknown-outcome.spec.ts:125` ; `supplier-invoice-unknown-outcome.spec.ts:315` (`[data-sonner-toast][data-type="warning"]`). Six sites, cinq fichiers.

**Ensemble clos.** `grep -rn "data-sonner-toast" frontend/tests/e2e` rend les six sites ci-dessus, et seulement deux autres `toHaveCount` ou décomptes : `opening-balances.spec.ts:221` (attente voulue de la **disparition** d'un toast, `{ timeout: 15000 }` : à garder) et le modèle `company-name-header.spec.ts:196`. Les autres lignes du grep sont des attentes positives (`toBeVisible`, `toContainText`, `toHaveCount(1)`), hors classe. Le Dev Agent Record cite ce grep, relancé à la tête de développement.

**Correction.** Pour chaque site : attendre l'événement qui précède le message éventuel, laisser rendre deux images, puis compter **une seule fois** (`expect(await …count()).toBe(0)`). Modèle : `frontend/tests/e2e/company-name-header.spec.ts:170-196` (#1588 : `waitForResponse`, attente du `catch`, `networkidle`, deux `requestAnimationFrame`). Événement à attendre, site par site :
- `invoice-create-unknown-outcome.spec.ts:112`, `journal-entry-unknown-outcome.spec.ts:125`, `fx-entries.spec.ts:574` : la réponse coupée (`route.abort`) a déjà eu lieu ; l'avis est visible aux lignes qui précèdent ; il reste deux images avant de compter.
- `supplier-invoice-unknown-outcome.spec.ts:315` : le toast de succès est visible juste avant (`:314`) ; deux images, puis un décompte du seul `[data-type="warning"]`.
- `date-filtre-frappe.spec.ts:110` et `:120` : à `:110`, l'état attendu est l'**absence** de requête et d'écran qui suive ; l'attente retenue est le délai existant de `:107` (`waitForTimeout(400)`, supérieur au délai de la frappe), suivi de deux images, comme `company-name-header.spec.ts:187-189` ; `:120` suit `expect.poll(() => envoyees)` et la ligne visible : deux images, puis le décompte.
**Décision du helper (sans ambiguïté) :** les six sites ont la même séquence (deux images, un décompte) ; un helper `aucunToast(page, selecteur?)` est créé dans `frontend/tests/e2e/helpers/` (DRY) et repris par les six sites (les cinq fichiers). Le modèle `company-name-header.spec.ts:187-196` reste en ligne (hors de la classe, hors de cette story).

**Test.** Pour **chaque** site, **une mutation à lui**, écrite ci-dessous site par site : elle n'**ajoute** qu'un toast, sans rien retirer ni changer d'autre, de sorte que les assertions qui précèdent restent vertes ; la ligne nommée est la première à rougir. Un toast de **4 s** (`notifyInfo`, `DEFAULT_DURATION = 4000` dans `notify.ts`) reproduit le défaut de #1989 : un `notifyWarning` ou `notifyError` dure 6 s (`ERROR_DURATION`) et fait rougir aussi l'ancienne assertion (Playwright garde son délai `expect` de 5 s), ce qui ne prouve que la nouvelle attrape un toast, non que l'ancienne le laissait passer. On mute donc avec `notifyInfo('mutation')` (`$lib/shared/utils/notify`), restauré ensuite, sauf au dernier site.
- `date-filtre-frappe.spec.ts:110` : dans `saisieDeFiltre` (`frontend/src/lib/shared/utils/date-filtre.ts:34-37`), le toast dans le seul cas `valeur === null` (date incomplète, première phase). Première ligne à rougir : **`:110`** (le décompte après `waitForTimeout(400)` de `:107`).
- `date-filtre-frappe.spec.ts:120` : dans `saisieDeFiltre`, le toast dans la seule branche `valeur !== null`, juste avant `appliquer(valeur)` (en première phase `appliquer` n'est pas appelé : `:108`, `envoyees` vide, le prouve ; la mutation ne se déclenche donc qu'à la frappe complète). Première ligne à rougir : **`:120`** (`:110` reste vert).
- `invoice-create-unknown-outcome.spec.ts:112` : dans la branche d'issue inconnue de `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`unknownOutcome = true`, `:901`) ; `notifyInfo` s'y importe de `$lib/shared/utils/notify` si absent. Première ligne à rougir : **`:112`**.
- `journal-entry-unknown-outcome.spec.ts:125` : dans `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`, la branche `if (next === 'J6') { phase = 'J6'; … }` du chemin de création (`:816`, relue au code de la tête ; le chemin d'édition, plus haut, pose déjà un `toast.error`, hors test). Le fichier importe `toast` de `svelte-sonner` : la mutation est `toast.info('mutation', { duration: 4000 })`, sans nouvel import, 4000 ms sûrs. Première ligne à rougir : **`:125`**.
- `fx-entries.spec.ts:574` : dans le `catch` de l'envoi de `frontend/src/lib/features/journal-entries/ConversionAssistant.svelte`, la branche `if (next === 'J6')` (`:376`), non le `testid` de `:663` (balisage) ni le `if (!isApiError(err))` défensif de `:382` ; même mutation `toast.info('mutation', { duration: 4000 })` (`toast` de `svelte-sonner`, déjà importé). Première ligne à rougir : **`:574`**.
- `supplier-invoice-unknown-outcome.spec.ts:315` : un `notifyWarning('mutation')` à la suite du `notifySuccess` du chemin de jonction du document (`frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte`, vers `:780`, d'où `AttachDocumentPicker.svelte` est monté). Ici seulement le warning convient : l'assertion ne compte que les `[data-type="warning"]`, qui durent 6 s ; l'ancienne assertion n'y était donc pas faible, et la correction y vaut par cohérence avec les cinq autres : le Dev Agent Record le dit. Première ligne à rougir : **`:315`**.
**Le Dev Agent Record cite, par site, la ligne de l'assertion qui a rougi** ; un rouge ailleurs (par exemple `:108` de `date-filtre-frappe`, l'avis `toBeVisible` des trois autres, ou `:110` pour la mutation de `:120`) ne prouve rien du site et la mutation se refait. Reconstruire le frontend (`npm run build`, l'E2E sert le frontend construit : `docs/testing.md`, `KESH_STATIC_DIR`) avant chaque tirage muté **et après la restauration**, avant l'E2E complet ; toucher le fichier restauré. Contrôle négatif : le test vert sans mutation, rejoué trois fois.

## 2. #1966 — `release.yml` et `codeql.yml` sur Ubuntu 26.04 (P3, `technical-debt`)

**Constat (lu au code).** `.github/workflows/codeql.yml:20` et `.github/workflows/release.yml:18` portent `runs-on: ubuntu-24.04` ; `ci.yml` est déjà passé à 26.04 (story 94-7, PR #1957). `release.yml:87` attend la base par `mysqladmin ping -h 127.0.0.1 -P 3306 -uroot -pkesh_root --silent`, que le client de l'image 26.04 peut refuser (TLS par défaut) : `ci.yml:213` appelle `mysqladmin ping` sans réglage TLS, et `--skip-ssl` n'y est posé qu'aux appels `mariadb` (`:284`, `:290`, `:301`) ; `release.yml:85-87` installe `mariadb-client` par `apt` puis appelle `mysqladmin`. **Prescription conditionnelle :** l'acceptation de `--skip-ssl` par `mysqladmin` ne se prouve pas à la lecture (le client vient de `apt-get install mariadb-client` sur l'image 26.04, version non figée). **À T0**, dans un conteneur Ubuntu 26.04 jetable (hors production) où l'on installe `mariadb-client`, lancer `mysqladmin --help | grep -i skip-ssl` et citer la sortie au Dev Agent Record : option listée, la poser à `release.yml:87` ; absente, ne rien poser et le dire. Dans tous les cas la boucle d'attente n'avale pas l'erreur d'option : pas de `2>/dev/null` sur `mysqladmin`, de sorte qu'un refus d'option se lit au journal dès la première itération, non après 60 s muettes. Le fichier ne s'éprouve qu'au tag. **La sortie de T0 ne vaut que pour le client d'`apt`** : `ci.yml:213` appelle `mysqladmin` avant d'installer `mariadb-client` (`:276-277`), c'est-à-dire le client préinstallé de l'image du runner, que le conteneur jetable ne reproduit pas ; T0 cite donc aussi `command -v mysqladmin` et `mysqladmin --version` dans la même trace, et, si `mariadb-admin` (nom MariaDB, sans ambiguïté) y est présent, le pose à la place de `mysqladmin`.

**Correction.** Les deux fichiers sur `ubuntu-26.04`, avec `--skip-ssl` à `mysqladmin` de `release.yml` seulement si le contrôle de T0 (ci-dessus) le liste. Commentaire en tête de `release.yml` : l'image d'origine et le retour en une ligne.

**Test.** `actionlint` s'il est installé, sinon lecture ; `codeql.yml` : lancement manuel sur la branche (`gh workflow run`, par l'orchestrateur ou Guy), à défaut éprouvé au premier lundi après l'entrée dans `main`, et dit au compte rendu ; `release.yml` : **non éprouvé avant la prochaine release** (D3, risque nommé au compte rendu de la PR et aux notes de la release). **`docs/ci.md:12`** (seul document qui nomme l'image des runners de `release.yml` et `codeql.yml`) se réécrit dans le même commit : « `ci.yml`, `release.yml` et `codeql.yml` sur `ubuntu-26.04` ; `deploy-pages.yml` sur `ubuntu-latest` », et le résultat de T0 sur `mysqladmin --skip-ssl` y remplace la phrase actuelle (« à ajouter si la CI le refuse… »). Contrôle de cohérence : `grep -rIn "ubuntu-2[46]\.04" --exclude-dir=.git --exclude-dir=node_modules --exclude-dir=target --exclude-dir=_bmad-output .` ne rend plus que les occurrences motivées : `ci.yml` (26.04), `PLAYWRIGHT_HOST_PLATFORM_OVERRIDE=ubuntu24.04-x64` (autre chaîne : `docs/testing.md`, `docs/agents-orchestration.md`, specs E2E) et les fixtures de `scripts/tests/ci-seuls-artefacts.test.sh:331,336` ; le README et les manuels n'en portent aucune (relevé du 2026-12-10).

## Critères d'acceptation

1. **AC-1 (#1989, six sites).** Les six `toHaveCount(0)` sont remplacés par `aucunToast` (deux images, un décompte unique), un seul helper de `frontend/tests/e2e/helpers/` ; `grep -rn "data-sonner-toast" frontend/tests/e2e` ne rend plus de `toHaveCount(0)` hors `opening-balances.spec.ts:221` (attente de disparition) et le modèle `company-name-header.spec.ts`.
2. **AC-2 (mutations de #1989).** Pour chacun des six sites, la mutation nommée à la section 1 fait rougir **la ligne citée en premier** (`date-filtre-frappe:110` et `:120`, `fx-entries:574`, `invoice-create…:112`, `journal-entry…:125`, `supplier-invoice…:315`) ; restaurée, `npm run build` refait, fichier touché, arbre propre.
3. **AC-3 (contrôle négatif).** Les cinq specs sont vertes sans mutation, rejouées trois fois.
4. **AC-4 (#1966).** `codeql.yml` et `release.yml` sur `ubuntu-26.04` ; T0 cité (sortie de `mysqladmin --help | grep -i skip-ssl`, `command -v mysqladmin`, `mysqladmin --version`) et `--skip-ssl` posé à `release.yml:87` seulement s'il est listé ; `docs/ci.md:12` à jour ; le grep élargi de la section 2 ne rend que les occurrences motivées.
5. **AC-5 (clôture de #1966).** Commentaire « vérifié au prochain tag » ; fermeture à la release qui a joué `release.yml`, run vert cité.
6. **AC-6 (gates).** Gate complet (base remise à zéro), Vitest complet, E2E complet au dernier commit de code (les sept échecs KF-029 seuls) ; manuel confirmé sans règle à écrire ; aucun mot-clé de fermeture dans les commits.

## Tâches

- [ ] **0. Étape 0.** Vérifier que la réponse de l'agent du contributeur à la liste (D1) est arrivée ; reprendre `epic/101-corrections-0270` ; vérifier que la PR #1997 est dans `main` (D1 : sinon la story attend) ; relire les trois constats au code de la tête (les lignes dérivent) ; brancher avant tout `Edit`.
- [ ] **1. #1989** (section 1), un commit.
- [ ] **2. #1966** (section 2), un commit, `docs/ci.md:12` compris.
- [ ] **3. Manuel** (ci-dessous).
- [ ] **4. Gates.** Gate ciblé entre les tâches ; gate complet (base remise à zéro), Vitest complet, E2E complet au dernier commit de code (les sept échecs KF-029 seuls) ; E2E : les cinq specs de #1989 jouées en premier.
- [ ] **5. Clôture.** Cités `refs #N` dans les commits, aucun mot-clé de fermeture ; **#1989** se ferme à l'entrée de l'epic dans `main`, preuve à l'appui (les six lignes rouges aux mutations). **#1966** ne se ferme pas à cette entrée : `release.yml` ne tourne qu'au tag. Elle se commente « vérifié au prochain tag » (reste déclaré, T0 cité) et se ferme à la release qui a joué `release.yml`, preuve : le run vert ; `codeql.yml`, lui, se prouve par son lancement manuel ou le premier lundi.

## Manuel (tâche 3)

Règle : toute règle visible s'écrit au manuel. **Les deux issues ne touchent aucune règle visible** (tests et CI). Tâche : le confirmer, rien à écrire au manuel, dit au Dev Agent Record.

## Notes de version

*Pour le CHANGELOG, assemblé à l'intégration.* Interne : « Le contrôle des messages d'erreur de six tests de bout en bout ne peut plus réussir à tort ; les tâches de publication et d'analyse de sécurité passent à Ubuntu 26.04. Aucun changement pour l'utilisateur. » Risque pour l'administrateur : aucun.

## Risque

`release.yml` n'est joué qu'à une release : une erreur ne se verrait qu'au tag. Le retour à `ubuntu-24.04` est une ligne ; la release qui suit le surveille (D3).

## Dette non retenue (restée ouverte, avec sa raison)

| Issue | Prio | Raison |
|---|---|---|
| #1994 (cinq décors `DuplicatePolicy::Confirmed` sans motif) | P4 | recoupe la PR #1997 (`repositories/accounts.rs`, `journal_entries.rs`) ; au-delà du plafond |
| #1930 (dialogue de correction « toutes les sociétés sous votre gestion » jamais rendu) | P4 | **rendue** (décision de Guy du 2026-12-10) : elle retire une conception de l'Epic 37, réservé au contributeur, et touche les fichiers de sa PR #1997 (catalogues, `textes_coherents.rs`, `i18n-keys.test.ts`, `exchange-rates-grid.ts`) ; **à traiter après l'entrée de la #1997 dans `main`**, par l'agent du contributeur ou une story de nettoyage |
| #1931 (archivage du compte des frais de rappel : lien vers Facturation) | P3, bug | **défaut de comportement** : une story de correction, une issue ; recoupe la PR #1997 (`accounts/+page.svelte`, `plan-comptable.tex`) |
| #1944 (sélecteur de compte parent propose des comptes refusés) | P4 | la liste des comptes ne porte pas la désignation : changement d'API probable, hors critères |
| #727 (gardes lexicales : cinq copies) | P3 | sortie de la 94-5 ; une story à elle, sur un module partagé et un inventaire clos |
| #1499 (`recette-montee.test.sh` : deux exécutions simultanées, mêmes ports) | P3 | **hors périmètre** (validation P1, M-2) : née des stories 33-10 et 49-1d, recyclée en 49-5, écartée par la 94-7 ; rendue au Project Lead pour une story à elle |
| #1968 (MariaDB de dev : recréer le conteneur, mesurer le tmpfs) | P3 | demande l'accord du Project Lead et la station, non du dépôt |
| #1446, #1447 (recette : reprise d'une migration interrompue ; refus par la version d'avant) | P3 | étapes de recette de release, plus larges qu'une story de solde |
| #1506 (listes de comparaison de la recette de montée) | P3 | plus qu'un lot, dette documentée sortie de la 94-7 |
| #1967, #1969 (recette-montee.sh ; shellcheck au seuil warning) | P4 | réserve possible pour la quatrième place ; #1969 est ouverte sur un compte à faire |
| #1698, #1699 (actions CI en v3 / Node 20) | P3, P4 | laissées à l'Epic 93 (fichier d'epic 94) |
| #1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928 (lot de la 94-3b) ; #1527, #1777 | P3-P4 | **reprises** de l'Epic 101 sous condition (94-3b), non de la solde |
| #1925 (compte archivé affiché « #6 ») | P4 | née de la 90-3, non des Epics 94 ou 96 |

La dette de l'Epic 101 elle-même (LOW sortis du périmètre des stories 101-1 à 101-6) s'ajoute à ce tableau à la clôture, **dans le même plafond de quatre (deux retenues, deux places libres)** : s'il est atteint, le reste va en issue (une par problème).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Fiche rédigée (Sonnet 5.5, `bmad-create-story`) : inventaire des Epics 94 et 96, quatre issues retenues (#1989, #1966, #1499, #1930), aucune déjà corrigée, dette non retenue écrite avec sa raison. Validation à lancer (Review Iteration Rule, modèle autre qu'à la rédaction). |
| 2026-12-10 | validation P1 (Opus) 0/1/6/5, remédiée (Sonnet). **#1499 sort de la fiche** (décision de l'orchestrateur : elle n'est pas une dette des Epics 94 ou 96, M-2) ; l'issue reste ouverte, rendue au Project Lead ; **H-1, M-1, M-3, L-5 tombent avec elle** (conception du verrou, test, `docs/testing.md:720` et `docs/ci.md:117`, #1547). Plafond : trois issues retenues, une place libre. **M-4** : mutations qui ajoutent seulement un toast, assertion du site première à rougir, ligne citée au Dev Agent Record, site `date-filtre-frappe:110` traité par l'attente existante de `:106` (prémisse vérifiée : l'état attendu y est l'absence de requête). **M-5** : recoupements relevés (PR #1997 : 751 fichiers, dont `fx-entries.spec.ts`, catalogues, `textes_coherents.rs`, `i18n-keys.test.ts`, `exchange-rates-grid.ts` ; Epics 70/80 : `textes_coherents.rs` et catalogues ; Epics 98-100 : catalogues et `i18n-keys.test.ts`), repli de D1 réécrit (la story attend entière). **M-6** : inventaire complet (cinq clés orphelines × quatre locales, `correctionOpen`, `arrow`, commentaires, deux assertions vides retirées avec mutation du ↑ direct). **L-1** (`codeql.yml` sans `pull_request`) : prémisse confirmée au code, lancement manuel ou premier lundi. **L-2** : `--skip-ssl` prescrit à `release.yml:87` (`ci.yml:213` n'en pose pas). **L-3** : `npm run build` avant et après mutation. **L-4** : ensemble clos du grep écrit, deux exclusions. La ligne de #1499 retirée du fichier d'epic : aucune (il ne la porte pas ; seul le plafond de quatre y figure). |
| 2026-12-10 | validation P2 (Sonnet) 0/0/1/5, remédiée. **M-1** : la ligne 101-7 de `sprint-status.yaml` ne retient plus que #1989, #1966, #1930 (#1499 rendue au Project Lead). **L-1** : « trois constats », « cinq specs ». **L-2** : D1 cite `InvoiceForm.svelte`, `JournalEntryForm.svelte` et `supplier-invoices/[id]/+page.svelte` comme sites de mutation à relire. **L-3** : `date-filtre.ts` nommé. **L-4** : `RateCell.svelte:35`, `ExchangeRatesScreen.test.ts:3` et `:173` ajoutés à l'inventaire, `\bU3\b` au grep de contrôle. **L-5** : `--skip-ssl` conditionné à un contrôle de T0 (`mysqladmin --help`), erreur d'option non avalée. |
| 2026-12-10 | validation P3 (Opus) 0/0/3/8 (`kesh-gate-logs/e101/101-7/validation-P3.md`). **Recyclage constaté** (CLAUDE.md § règle de splitting, premier recyclage) : M-1 naît du correctif P1 de #1989 (une mutation pour deux sites), M-2 du correctif P2 de #1930 (motif `\bU3\b` trop large). M-3 : la liste n'avait pas été soumise à l'agent du contributeur, ce qui est fait le 2026-12-10 (courriel). Boucle suspendue ; variante la plus simple proposée au Project Lead : sortir #1930 de la 101-7 (elle touche l'Epic 37 réservé et les fichiers de la PR #1997) et la rendre à l'agent du contributeur ou à une story de nettoyage après la #1997 ; pour #1989, une mutation par site, écrite site par site sans grep commun. Remédiation et passe suivante après sa réponse. |
| 2026-12-10 | décision de Guy : #1930 sortie ; validation P3 remédiée (Sonnet) ; boucle reprise, P4 à suivre. **#1930 et tout ce qui n'existait que pour elle sortent** (section 3, tâche, D4, motifs de grep, commentaire de `textes_coherents.rs`, manuel) ; **M-2 tombe avec elle** ; tableau « Dette non retenue » : #1930 rendue, à traiter après la #1997. **M-1** : une mutation par site, écrite site par site (`date-filtre-frappe:110` : cas `valeur === null` ; `:120` : branche `valeur !== null` de `saisieDeFiltre`), chacune avec la ligne qui rougit la première. **M-3** : la liste a été soumise à l'agent du contributeur par courriel le 2026-12-10 (D1), réponse attendue avant T0. **LOW** : L-1 (questions au Project Lead), L-2 (`sprint-status.yaml`), L-3 et L-4 tombent avec #1930, L-5 (`notifyInfo` aux cinq sites, `:315` en warning), L-6 (`command -v mysqladmin`, `mariadb-admin`), L-7 (milestones, aux questions), L-8 (chemins complets de D1 et du test). |
| 2026-12-10 | validation P4 (Sonnet) 0/0/2/4 ; remédiée. **M-1** : tâche 2 met à jour `docs/ci.md:12` (seul site ; README et manuels n'en portent aucun) et le grep de contrôle s'élargit au dépôt. **M-2** : section « Critères d'acceptation » (AC-1 à AC-6) et gabarit « Dev Agent Record ». **L-1** : `:107`, `:187-189`. **L-2** : sites de mutation de `JournalEntryForm` (`:816`) et `ConversionAssistant` (`:376`), `toast.info(…, { duration: 4000 })` sans nouvel import. **L-3** : helper `aucunToast` pour les six sites, décision écrite. **L-4** : #1966 se commente « vérifié au prochain tag » et se ferme à la release qui a joué `release.yml`. |

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Journal d'exécution

*(tête de départ ; état de la PR #1997 et réponse de l'agent du contributeur ; sortie de T0 de #1966 ; grep de l'ensemble clos de #1989 relancé ; par site, la ligne de l'assertion qui a rougi à sa mutation, restauration, `npm run build` et arbre propre ; trois rejeux verts sans mutation ; grep élargi `ubuntu-2[46]\.04` ; confirmation « manuel : rien à écrire » ; gates et E2E ; commentaire « vérifié au prochain tag » sur #1966.)*

### File List

*(à remplir)*
