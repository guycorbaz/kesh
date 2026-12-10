# Story 101-7 : solde de la dette des Epics 94 et 96

Status: ready-for-dev

*Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/101-7-solde-dette-epic` partie de `origin/epic/101-corrections-0270` (`4c0c4ecb7`). Rien n'a été compilé ni exécuté ; les constats sont lus au code de cette tête. Fichier d'epic : `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`.*

## Story

En tant que mainteneur de Kesh,
je veux solder trois issues de dette laissées par les Epics 94 et 96 (dont les stories de solde 94-9 et 96-5 sont retirées),
afin que des tests prouvent ce qu'ils annoncent, que la CI ne reste pas sur une image appelée à disparaître, et qu'un code mort disparaisse, sans que rien ne change pour l'utilisateur.

## Inventaire de la dette (tâche de rédaction, faite le 2026-12-10)

Sources : fiches `94-*.md` et `96-*.md` (sections « issue ouverte », « restes », Change Log), fichiers d'epic 94 et 96, `sprint-status.yaml`, `gh issue list --state open`.

- **Epic 96** : aucune issue ouverte n'est née de ses stories (96-1, 96-4, 96-6 à 96-11 ; 96-2 et 96-3 sont des reprises de l'Epic 101). Rien à solder de ce côté.
- **Epic 94** : les restes ouverts sont ceux du tableau ci-dessous. **Aucune des issues relues n'est déjà corrigée** (relues au code, § suivant) : aucune fermeture avec preuve à proposer.

**Plafond : quatre issues** (décision de Guy, 2026-12-09). **Retenues : #1989, #1966, #1930** ; la quatrième place reste libre pour la dette propre de l'Epic 101 (tableau final). Critères : sans migration, sans changement d'API, sans règle métier changée ; P3 d'abord, puis le plus ancien ; aucune déjà retenue ailleurs (grep des numéros dans `sprint-status.yaml` et les fichiers d'epic) ; recoupements avec les autres travaux : D1.

**#1499 n'est pas retenue** (elle figurait à la première rédaction). Ce n'est pas une dette des stories des Epics 94 ou 96 : elle naît des stories 33-10 et 49-1d, a recyclé en 49-5 (V1-1, V2-2, V3-1, V3-2), et la 94-7 l'a écartée (« une story à elle »). Elle reste ouverte et **est rendue au Project Lead pour être planifiée ailleurs** (une story à elle, avec la conception de `49-5-lot-c-reporte-1499.md` : dossier de verrous partagé par utilisateur, test déterministe sans processus de fond).

## Décisions (prises en autonomie, selon les règles)

- **D1 — Recoupements, relevés le 2026-12-10.** Fichiers de la PR #1997 (`gh api repos/guycorbaz/kesh/pulls/1997/files --paginate`, 751 fichiers) qui sont aussi de cette story : `frontend/tests/e2e/fx-entries.spec.ts` (#1989), `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl`, `crates/kesh-api/tests/textes_coherents.rs` (+1354 −42), `frontend/src/lib/shared/i18n-keys.test.ts` et `frontend/src/lib/features/exchange-rates/exchange-rates-grid.ts` (même domaine que #1930). Les autres fichiers de #1989 (`date-filtre-frappe`, `invoice-create-unknown-outcome`, `journal-entry-unknown-outcome`, `supplier-invoice-unknown-outcome`) et les workflows de #1966 n'y figurent pas. Epics 70 et 80 : `textes_coherents.rs` et les quatre catalogues ; Epics 98, 99 et 100 : les catalogues et `i18n-keys.test.ts` (`git diff --name-only origin/main...origin/epic/<N>`). **La PR #1997 touche aussi les sites de mutation de #1989** : `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `JournalEntryForm.svelte` et `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte` ; pas de conflit de texte (mutation restaurée, rien de commité), mais la branche d'issue inconnue et les lignes citées (`+page.svelte:766/:780`) peuvent avoir bougé : à relire au code de la tête avant de muter. Pour le reste, aucun ne touche `exchange-rates/`, les specs ni les workflows. Conséquence : une issue ne se résout pas par morceaux, et **la 101-7 se développe après l'entrée de la PR #1997 dans `main`** (déjà la règle des stories 101-4 à 101-6 ; la 101-7 est la dernière, `epic-101` § ordre). Si elle n'y est pas à ce moment, **la story attend entière** (#1989 sur `fx-entries.spec.ts`, #1930 sur les catalogues, `textes_coherents.rs`, `i18n-keys.test.ts`) ; elle ne se découpe pas. Quels que soient les epics entrés avant elle, `sitesTotal` de `i18n-keys.test.ts`, les catalogues et `textes_coherents.rs` se recomptent depuis la source après chaque fusion (CLAUDE.md, § *Fusions et fichiers communs*).
- **D2 — #1499 sort de la fiche** (validation P1, M-2) : voir l'inventaire. L'issue reste ouverte, rendue au Project Lead ; rien de son remède n'est repris ici.
- **D3 — #1966 : `release.yml` ne s'éprouve qu'à une release.** `codeql.yml` ne tourne que le lundi sur la branche par défaut et à la demande (`on: schedule`, `workflow_dispatch`, pas `pull_request`) : il ne s'éprouve ni sur la PR ni avant son premier passage après l'entrée dans `main`, sauf lancement manuel (`gh workflow run codeql.yml --ref <branche>`, par l'orchestrateur ou Guy). Pour `release.yml`, le changement est préparé et relu (client `mysqladmin` de l'image 26.04 : `release.yml:87`, où `--skip-ssl` ne se pose que si le contrôle de T0 le trouve listé), et **la première release qui suit le valide** ; le retour à `ubuntu-24.04` tient en une ligne et s'écrit dans le commentaire du fichier. Voir « Risque » ci-dessous.
- **D4 — #1930 : on retire le code mort, on ne l'adapte pas.** Décision du Project Lead du 2026-12-03 (une instance, une société) : la portée « toutes les sociétés sous votre gestion » n'a plus d'objet.
- **Questions au Project Lead** (non bloquantes) : aucune, hors la variante de D2 si la validation recycle.

## 1. #1989 — six contrôles « aucun message affiché » qui réussissent même si un message paraît (P3, `technical-debt`)

**Constat (lu au code).** `expect(page.locator('[data-sonner-toast]')).toHaveCount(0)` réessaie jusqu'au délai : un message qui disparaît après quatre secondes le satisfait. Sites vérifiés présents : `frontend/tests/e2e/date-filtre-frappe.spec.ts:110` et `:120` ; `fx-entries.spec.ts:574` ; `invoice-create-unknown-outcome.spec.ts:112` ; `journal-entry-unknown-outcome.spec.ts:125` ; `supplier-invoice-unknown-outcome.spec.ts:315` (`[data-sonner-toast][data-type="warning"]`). Six sites, cinq fichiers.

**Ensemble clos.** `grep -rn "data-sonner-toast" frontend/tests/e2e` rend les six sites ci-dessus, et seulement deux autres `toHaveCount` ou décomptes : `opening-balances.spec.ts:221` (attente voulue de la **disparition** d'un toast, `{ timeout: 15000 }` : à garder) et le modèle `company-name-header.spec.ts:196`. Les autres lignes du grep sont des attentes positives (`toBeVisible`, `toContainText`, `toHaveCount(1)`), hors classe. Le Dev Agent Record cite ce grep, relancé à la tête de développement.

**Correction.** Pour chaque site : attendre l'événement qui précède le message éventuel, laisser rendre deux images, puis compter **une seule fois** (`expect(await …count()).toBe(0)`). Modèle : `frontend/tests/e2e/company-name-header.spec.ts:170-196` (#1588 : `waitForResponse`, attente du `catch`, `networkidle`, deux `requestAnimationFrame`). Événement à attendre, site par site :
- `invoice-create-unknown-outcome.spec.ts:112`, `journal-entry-unknown-outcome.spec.ts:125`, `fx-entries.spec.ts:574` : la réponse coupée (`route.abort`) a déjà eu lieu ; l'avis est visible aux lignes qui précèdent ; il reste deux images avant de compter.
- `supplier-invoice-unknown-outcome.spec.ts:315` : le toast de succès est visible juste avant (`:314`) ; deux images, puis un décompte du seul `[data-type="warning"]`.
- `date-filtre-frappe.spec.ts:110` et `:120` : à `:110`, l'état attendu est l'**absence** de requête et d'écran qui suive ; l'attente retenue est le délai existant de `:106` (`waitForTimeout(400)`, supérieur au délai de la frappe), suivi de deux images, comme `company-name-header.spec.ts:189-191` ; `:120` suit `expect.poll(() => envoyees)` et la ligne visible : deux images, puis le décompte.
Ne pas factoriser à la légère : si trois sites ou plus ont la même séquence (deux images, un décompte), un helper dans `frontend/tests/e2e/helpers/` (DRY) ; sinon, en ligne.

**Test.** Pour **chaque** site, une mutation qui n'**ajoute** qu'un toast, sans rien retirer ni changer d'autre, de sorte que les assertions qui précèdent restent vertes et que la première à rougir soit celle du site : un `notifyWarning('mutation')` (`$lib/shared/utils/notify`) émis dans le chemin que le spec observe, restauré ensuite. Site par site : `date-filtre-frappe` (`:110`, `:120`) : dans le gestionnaire de frappe commun `frontend/src/lib/shared/utils/date-filtre.ts` (ou, si la frappe n'y passe pas, celui de la page filtrée ; une page de la liste suffit pour le contrôle, puis les sept filtres rejoués avec la mutation) ; `invoice-create-unknown-outcome` : dans la branche d'issue inconnue de `frontend/src/lib/components/invoices/InvoiceForm.svelte` ; `journal-entry-unknown-outcome` : même branche dans `JournalEntryForm.svelte` ; `fx-entries` : dans `ConversionAssistant.svelte` ; `supplier-invoice-unknown-outcome` : un `notifyWarning` à la suite du `notifySuccess` du chemin de jonction du document (`supplier-invoices/[id]/+page.svelte`, d'où `AttachDocumentPicker.svelte` est monté). **Le Dev Agent Record cite, par site, la ligne de l'assertion qui a rougi** ; un rouge ailleurs (par exemple `:108` de `date-filtre-frappe`, l'avis `toBeVisible` des trois autres) ne prouve rien du site et la mutation se refait. Reconstruire le frontend (`npm run build`, l'E2E sert le frontend construit : `docs/testing.md`, `KESH_STATIC_DIR`) avant chaque tirage muté **et après la restauration**, avant l'E2E complet ; toucher le fichier restauré. Contrôle négatif : le test vert sans mutation, rejoué trois fois.

## 2. #1966 — `release.yml` et `codeql.yml` sur Ubuntu 26.04 (P3, `technical-debt`)

**Constat (lu au code).** `.github/workflows/codeql.yml:20` et `.github/workflows/release.yml:18` portent `runs-on: ubuntu-24.04` ; `ci.yml` est déjà passé à 26.04 (story 94-7, PR #1957). `release.yml:87` attend la base par `mysqladmin ping -h 127.0.0.1 -P 3306 -uroot -pkesh_root --silent`, que le client de l'image 26.04 peut refuser (TLS par défaut) : `ci.yml:213` appelle `mysqladmin ping` sans réglage TLS, et `--skip-ssl` n'y est posé qu'aux appels `mariadb` (`:284`, `:290`, `:301`) ; `release.yml:85-87` installe `mariadb-client` par `apt` puis appelle `mysqladmin`. **Prescription conditionnelle :** l'acceptation de `--skip-ssl` par `mysqladmin` ne se prouve pas à la lecture (le client vient de `apt-get install mariadb-client` sur l'image 26.04, version non figée). **À T0**, dans un conteneur Ubuntu 26.04 jetable (hors production) où l'on installe `mariadb-client`, lancer `mysqladmin --help | grep -i skip-ssl` et citer la sortie au Dev Agent Record : option listée, la poser à `release.yml:87` ; absente, ne rien poser et le dire. Dans tous les cas la boucle d'attente n'avale pas l'erreur d'option : pas de `2>/dev/null` sur `mysqladmin`, de sorte qu'un refus d'option se lit au journal dès la première itération, non après 60 s muettes. Le fichier ne s'éprouve qu'au tag.

**Correction.** Les deux fichiers sur `ubuntu-26.04`, avec `--skip-ssl` à `mysqladmin` de `release.yml` seulement si le contrôle de T0 (ci-dessus) le liste. Commentaire en tête de `release.yml` : l'image d'origine et le retour en une ligne.

**Test.** `actionlint` s'il est installé, sinon lecture ; `codeql.yml` : lancement manuel sur la branche (`gh workflow run`, par l'orchestrateur ou Guy), à défaut éprouvé au premier lundi après l'entrée dans `main`, et dit au compte rendu ; `release.yml` : **non éprouvé avant la prochaine release** (D3, risque nommé au compte rendu de la PR et aux notes de la release). Contrôle de cohérence : `grep -rn "ubuntu-24.04" .github/` ne rend plus que les occurrences motivées.

## 3. #1930 — dialogue de correction « toutes les sociétés sous votre gestion » jamais rendu (P4, `technical-debt`)

**Constat (lu au code).** `frontend/src/lib/features/exchange-rates/exchange-rates-access.ts:12` : `CAN_MANAGE_SEVERAL_COMPANIES = false` ; `ExchangeRatesScreen.svelte:64, :79-82, :265, :751` (prop `canManageSeveralCompanies`, branches `{#if canManageSeveralCompanies && pendingCorrection}`) ; `CorrectionDialog.svelte` n'a **qu'un importeur** (`ExchangeRatesScreen.svelte:66`) et n'est rendu que sous cette condition : le dialogue entier part. Le dialogue n'est jamais rendu.

**Inventaire des sites (clos, relevé au code de la tête de rédaction).**
- Code : `exchange-rates-access.ts` (constante, et le fichier s'il n'a plus d'autre export : grep d'abord) ; `ExchangeRatesScreen.svelte` : import `:66`, prop `:79-82`, `correctionOpen` `:112`, `pendingCorrection`, `arrow` `:263-270` (et son commentaire « sauf le ↑ d'une correction quand le dialogue U3 est offert »), `confirmCorrection` `:272-277`, `cancelCorrection` `:280-283`, le bloc `{#if}` `:751`, le commentaire de tête `:15-16` ; `CorrectionDialog.svelte` (supprimé).
- Catalogues, **quatre locales** : les **cinq** clés du dialogue, qui n'ont d'autre usage que lui (grep : aucun hors `CorrectionDialog.svelte` et `ExchangeRatesScreen.test.ts:326`) : `exchange-rates-correction-title`, `-body`, `-scope-company`, `-scope-managed`, `-confirm` (fr-CH `messages.ftl:4532-4536`, de-CH `:4450-4454`, it-CH `:4451-4455`, en-CH `:4456-4460`).
- Garde et compteurs : l'entrée de `ECRANS_ASSUMES` de G18-ter de `crates/kesh-api/tests/textes_coherents.rs:1893-1901` (fr-CH seulement ; elle couvrait `-scope-managed`) ; `sitesTotal` de `i18n-keys.test.ts` (les 7 sites de `CorrectionDialog.svelte` et ceux de l'écran qui disparaissent : à recompter par la garde, jamais à deviner) et ses commentaires de ventilation `:1033-1037` (historique : on ne les réécrit pas, une entrée vivante annonce le nouveau total).
- Tests : `RateCell.svelte:35` (commentaire « le dialogue U3 », à reformuler), `ExchangeRatesScreen.test.ts:3` (en-tête « condition U3 à false et à true ») et `:173` (titre « condition U3 à false », à reformuler sans la condition), `ExchangeRatesScreen.test.ts:49, :56, :312-351` (le `describe` « dialogue U3 », qui forçait `canManageSeveralCompanies: true`, part) ; deux assertions deviennent **vraies par construction** sans le `data-testid` : `ExchangeRatesScreen.test.ts:186` et `frontend/tests/e2e/exchange-rates.spec.ts:251` (`exchange-rates-correction-dialog` absent) ; `exchange-rates.spec.ts:250` (« ↑ direct, sans dialogue (A23) ») reste vrai, à garder. Traitement : les deux lignes sont retirées ; ce que prouvent leurs tests reste porté par les assertions voisines, **à contrôler par mutation** : le test `:173` prouve le reset direct par l'appel du reset et le second `getYearGrid` (`:187`), le spec `:241-252` par `waitForResponse` du `POST …/rates/reset` (statut 200) et la valeur `0.8850` ; une mutation qui casse le ↑ direct (le gestionnaire `arrow` ne fait plus rien) doit rougir les deux.

**Correction.** Retirer tous les sites ci-dessus. **Aucun comportement visible ne change** : si le grep montre un usage vivant du dialogue ou d'une des cinq clés, la correction se réduit à l'option et la story l'écrit au Dev Agent Record.

**Test.** `npm run test:unit` (Vitest : le décompte `sitesTotal` de `i18n-keys.test.ts` se recompte depuis la source), `npm run lint-i18n-ownership`, `cargo nextest run -E 'binary(textes_coherents)'` ; mutation du ↑ direct (ci-dessus). Contrôle : `grep -rnE "\bU3\b|exchange-rates-correction-|CorrectionDialog|scope-managed|canManageSeveralCompanies|CAN_MANAGE_SEVERAL|correctionOpen|pendingCorrection" frontend crates docs` est vide (hors historique des fiches de `_bmad-output/`).

## Tâches

- [ ] **0. Étape 0.** Reprendre `epic/101-corrections-0270` ; vérifier que la PR #1997 est dans `main` (D1 : sinon la story attend) ; relire les trois constats au code de la tête (les lignes dérivent) ; brancher avant tout `Edit`.
- [ ] **1. #1989** (section 1), un commit.
- [ ] **2. #1966** (section 2), un commit.
- [ ] **3. #1930** (section 3), un commit.
- [ ] **4. Manuel** (ci-dessous).
- [ ] **5. Gates.** Gate ciblé entre les tâches ; gate complet (base remise à zéro), Vitest complet, E2E complet au dernier commit de code (les sept échecs KF-029 seuls) ; E2E : les cinq specs de #1989 jouées en premier.
- [ ] **6. Clôture.** Cités `refs #N` dans les commits, aucun mot-clé de fermeture ; les issues se ferment à l'entrée de l'epic dans `main`, preuve à l'appui.

## Manuel (tâche 4)

Règle : toute règle visible s'écrit au manuel. **Les trois issues ne touchent aucune règle visible** (tests, CI, script de test, code mort jamais rendu). Tâche : le confirmer au manuel, **PDF compris** — `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` puis `grep -ci "sociétés sous votre gestion\|toutes les sociétés"` sur les manuels FR ; un résultat non vide pour #1930 transformerait la tâche en correction de promesse fausse (§ *Une promesse fausse dans la documentation*). Sinon : rien à écrire, dit au Dev Agent Record.

## Notes de version

*Pour le CHANGELOG, assemblé à l'intégration.* Interne : « Le contrôle des messages d'erreur de six tests de bout en bout ne peut plus réussir à tort ; les tâches de publication et d'analyse de sécurité passent à Ubuntu 26.04 ; un dialogue de correction de cours jamais affiché est retiré. Aucun changement pour l'utilisateur. » Risque pour l'administrateur : aucun.

## Risque

`release.yml` n'est joué qu'à une release : une erreur ne se verrait qu'au tag. Le retour à `ubuntu-24.04` est une ligne ; la release qui suit le surveille (D3).

## Dette non retenue (restée ouverte, avec sa raison)

| Issue | Prio | Raison |
|---|---|---|
| #1994 (cinq décors `DuplicatePolicy::Confirmed` sans motif) | P4 | recoupe la PR #1997 (`repositories/accounts.rs`, `journal_entries.rs`) ; au-delà du plafond |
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

La dette de l'Epic 101 elle-même (LOW sortis du périmètre des stories 101-1 à 101-6) s'ajoute à ce tableau à la clôture, **dans le même plafond de quatre (trois retenues, une place libre)** : s'il est atteint, le reste va en issue (une par problème).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Fiche rédigée (Sonnet 5.5, `bmad-create-story`) : inventaire des Epics 94 et 96, quatre issues retenues (#1989, #1966, #1499, #1930), aucune déjà corrigée, dette non retenue écrite avec sa raison. Validation à lancer (Review Iteration Rule, modèle autre qu'à la rédaction). |
| 2026-12-10 | validation P1 (Opus) 0/1/6/5, remédiée (Sonnet). **#1499 sort de la fiche** (décision de l'orchestrateur : elle n'est pas une dette des Epics 94 ou 96, M-2) ; l'issue reste ouverte, rendue au Project Lead ; **H-1, M-1, M-3, L-5 tombent avec elle** (conception du verrou, test, `docs/testing.md:720` et `docs/ci.md:117`, #1547). Plafond : trois issues retenues, une place libre. **M-4** : mutations qui ajoutent seulement un toast, assertion du site première à rougir, ligne citée au Dev Agent Record, site `date-filtre-frappe:110` traité par l'attente existante de `:106` (prémisse vérifiée : l'état attendu y est l'absence de requête). **M-5** : recoupements relevés (PR #1997 : 751 fichiers, dont `fx-entries.spec.ts`, catalogues, `textes_coherents.rs`, `i18n-keys.test.ts`, `exchange-rates-grid.ts` ; Epics 70/80 : `textes_coherents.rs` et catalogues ; Epics 98-100 : catalogues et `i18n-keys.test.ts`), repli de D1 réécrit (la story attend entière). **M-6** : inventaire complet (cinq clés orphelines × quatre locales, `correctionOpen`, `arrow`, commentaires, deux assertions vides retirées avec mutation du ↑ direct). **L-1** (`codeql.yml` sans `pull_request`) : prémisse confirmée au code, lancement manuel ou premier lundi. **L-2** : `--skip-ssl` prescrit à `release.yml:87` (`ci.yml:213` n'en pose pas). **L-3** : `npm run build` avant et après mutation. **L-4** : ensemble clos du grep écrit, deux exclusions. La ligne de #1499 retirée du fichier d'epic : aucune (il ne la porte pas ; seul le plafond de quatre y figure). |
| 2026-12-10 | validation P2 (Sonnet) 0/0/1/5, remédiée. **M-1** : la ligne 101-7 de `sprint-status.yaml` ne retient plus que #1989, #1966, #1930 (#1499 rendue au Project Lead). **L-1** : « trois constats », « cinq specs ». **L-2** : D1 cite `InvoiceForm.svelte`, `JournalEntryForm.svelte` et `supplier-invoices/[id]/+page.svelte` comme sites de mutation à relire. **L-3** : `date-filtre.ts` nommé. **L-4** : `RateCell.svelte:35`, `ExchangeRatesScreen.test.ts:3` et `:173` ajoutés à l'inventaire, `\bU3\b` au grep de contrôle. **L-5** : `--skip-ssl` conditionné à un contrôle de T0 (`mysqladmin --help`), erreur d'option non avalée. |
| 2026-12-10 | validation P3 (Opus) 0/0/3/8 (`kesh-gate-logs/e101/101-7/validation-P3.md`). **Recyclage constaté** (CLAUDE.md § règle de splitting, premier recyclage) : M-1 naît du correctif P1 de #1989 (une mutation pour deux sites), M-2 du correctif P2 de #1930 (motif `\bU3\b` trop large). M-3 : la liste n'avait pas été soumise à l'agent du contributeur, ce qui est fait le 2026-12-10 (courriel). Boucle suspendue ; variante la plus simple proposée au Project Lead : sortir #1930 de la 101-7 (elle touche l'Epic 37 réservé et les fichiers de la PR #1997) et la rendre à l'agent du contributeur ou à une story de nettoyage après la #1997 ; pour #1989, une mutation par site, écrite site par site sans grep commun. Remédiation et passe suivante après sa réponse. |
