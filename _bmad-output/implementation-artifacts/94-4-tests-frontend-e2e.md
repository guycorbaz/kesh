# Story 94-4 : tests du frontend et E2E

Status: drafted

*Fiche rédigée le 2026-12-08 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/94-4-tests-frontend-e2e` à `3230654e0` (tête de l'Epic 94 : 94-1, 94-3, 94-5 à 94-8 et 94-10 y sont entrées ; `origin/main` à v0.25.1). Étape 0 faite : les douze issues relues en entier (`gh api`, lecture seule), chaque symptôme cherché au code de cette tête, les inventaires recomptés par `git grep`. Rien n'a été compilé ni exécuté : aucune mutation ci-dessous n'a encore été vue rouge ; c'est la tâche de développement.*

## Story

En tant que mainteneur de Kesh,
je veux que les tests du frontend qui comptent des lignes, nomment un nombre ou gardent une constante partagée prouvent ce qu'ils annoncent, et que deux gardes de dépôt empêchent le retour des deux défauts les plus répandus (un nombre nu, un glyphe d'`Intl`),
afin qu'un décompte faux, une limite recopiée de travers ou une montée d'ICU rougissent un test, sans qu'aucun comportement visible ne change.

## Ce qui se lit au code (`3230654e0`)

**Aucune issue n'est corrigée en entier ; aucune ne révèle un défaut de comportement.** Une seule sort de la story : #1089 (voir Q1). Les lignes citées ont bougé depuis l'écriture des issues.

| Issue | Prio | État prouvé au code | Décision |
|---|---|---|---|
| #1071 | P4 | Vraie. `format.ts:254` : `OpeningAmountReading = { kind; payload?: string }`. Deux sites testent l'absence : `bank-accounts/+page.svelte:623` (`reading.payload === undefined`, retour sans message) et `:1024` (`opening.payload !== undefined`). Seule la saisie `clear` a un refus nul (`openingAmountRefusal`, `:573-590` : tous les autres genres rendent un message), donc la branche n'est atteinte que par un `clear` sans charge. | **D1** : union discriminée. Seul code de production de la story avec #1089 si Guy le veut. |
| #1089 | P4 | Vraie en jsdom seulement. `guard` (`ReconciliationProposals.svelte:449-456`) fige `confirmSelectedCount` ; `onReject` (`:650`) relit `selected`. Les cases (`:772-775`) ne sont pas inertes. Au navigateur, la modale intercepte le pointeur et le focus reste piégé : prouvé par `reconciliation-already-booked-reject.spec.ts:322-338` (`intercepts pointer events`, six `Tab`). | **Sort de la story** (cas rare qui ne fausse ni comptes ni données, décision du 2026-12-04) ; **Q1**. |
| #1094 | P4 | Vraie : `grep -nE "double\|Échap\|partiel" ReconciliationProposals.test.ts` ne rend aucun test de ces trois comportements (l'`Échap` de `:1837` et `:1945` ferme la confirmation, non l'envoi). | **D2** : trois tests Vitest. |
| #1148 | P4 | Vraie, mais **réduite par la 94-10** : plus aucun formateur `Intl` de montant en production (`montants-sans-intl.test.ts`). Il reste **un** site de test qui fige une sortie d'`Intl` : `AutoBackupSection.test.ts:475` (U+202F, `Intl` de `backup-format.ts:21`). Les 9 autres U+202F des tests sont des assertions négatives ou des entrées de saisie (inventaire D3). | **D3** : garde de dépôt + correction du site. |
| #1244 | P4 | Vraie, en deux parties. (1) `settings/+page.svelte:356` recopie `NAME_MAX = 70` ; aucun test ne le lie à `kesh_qrbill::validation::NAME_MAX` (`validation.rs:10`). (2) `nameValue.trim()` (`:386`) ne retire pas U+0085, `str::trim` le retire. | **D4** : (1) garde sans toucher la page ; (2) **angle mort assumé** (cas rare, sans effet sur les comptes). |
| #1265 | P4 | Vraie. `gap-label.test.ts:37-43` : les quatre libellés du mock commencent par une majuscule, donc l'assertion `charAt(0) === toUpperCase()` ne dit rien du texte ; elle rougit seulement si `inSentence` est ignoré. | **D5** : valeurs exactes. |
| #1496 | P4 | Vraie. `invoice-validation-pdf.spec.ts:72-84` : le cas (a) lit le statut par l'API seulement. La fiche affiche « Brouillon — Brouillon » (`invoices/[id]/+page.svelte:1530`), sans `data-testid`. | **D6**. |
| #1588 | P3 | Vraie. `company-name-header.spec.ts:168-185` : la seule mutation jouée est le retrait du bouchon ; et `toHaveCount(0)` sur le toast peut passer **avant** que le `catch` du store ait tourné. | **D7** : attente de la lecture en échec + trois mutations. |
| #1589 | P3 | Vraie. `company-identity.svelte.test.ts:113-129` : `void companyIdentity.load()` dans un `$effect`, jamais attendu. | **D8**. |
| #1781 | P4 | Vraie : `reminders.spec.ts:178` (et `:255`, quatrième site du commentaire : `toContainText('21')`), `dunning-roundtrip.spec.ts:89`, `reminder-batch-refus-pdf.spec.ts:57`. Le texte est « { $n } sélectionnée(s) » (`reminders/+page.svelte:333`). | **D9**. |
| #1792 | P4 | Vraie, **et pire que dite** : `project-reassignment.spec.ts:281` lit tout l'avertissement, qui porte aussi la date du verrou (`:278`, « JJ.MM.AAAA » contient « 2 » dans tout le monde 2026) : l'assertion est vide. | **D9**. |
| #1793 | P4 | Vraie : `homepage-charts.spec.ts:228` lit toute la rangée « Autres », dont le libellé est « Autres ({ $count }) » (`ExpensePieCard.svelte:218`). | **D9**. |

## Décisions

**D1 — #1071 : l'union.** `format.ts` : `type OpeningAmountReading = { kind: 'clear'; payload: string } | { kind: Exclude<OpeningAmountKind, 'clear'>; payload?: undefined }`. Le retour de `openingAmountKind` compile tel quel (les `return UNREADABLE` et `{ kind: 'empty' }` sont de la seconde branche). `bank-accounts/+page.svelte:622-625` devient `if (reading.kind !== 'clear') { openingError = openingAmountRefusal(reading.kind); return; }` (même comportement : le refus d'un autre genre n'est jamais nul) ; `:1024` devient `opening?.kind === 'clear'` ; `format.ts:349` perd son `?? null`. Test de type : une affectation `const sansCharge: OpeningAmountReading = { kind: 'clear' }` précédée de `// @ts-expect-error` dans `format.test.ts` (`npm run check` rougit si l'union se relâche).

**D2 — #1094 : trois tests** dans `ReconciliationProposals.test.ts`, dans le bloc des confirmations (`describe` de la 34-4, autour de `:1931-1990`, helpers `monter`, `signalee`, `cocherEtRejeter`).
- **T1, double clic.** Deux lignes cochées dont une signalée ; *Rejeter quand même* cliqué deux fois de suite sur le même nœud (`fireEvent.click` ×2 sans attendre) ; `rejectProposals` appelé **une fois**.
- **T2, Échap pendant l'envoi.** `rejectProposals` rendu par une promesse libérée à la main ; après *Rejeter quand même*, `keyDown` Échap sur le document, puis résolution : un seul appel, bilan « 1 opération(s) réussie(s) » affiché, aucune relecture de la liste en plus de celle de fin de lot.
- **T3, `failed[]` partiel après confirmation.** Lot rendu `{ rejected: [1], failed: [{ bankTransactionId: 2, errorCode: 'RECONCILIATION_ALREADY_RECONCILED' }] }` : le bloc `reconciliation-failed` nomme la ligne 2 par son libellé (« Cette transaction est déjà réconciliée. »), jamais le code, et le compteur dit 1.

**D3 — #1148 : une garde, un site corrigé.** Inventaire clos des U+202F et U+2009 dans les tests (quatre formes : littéral, ` `, `\u{202f}`, `0x202f` ; `git grep` du 2026-12-08, 591 fichiers de `frontend/src/**/*.test.*` et `frontend/tests/**/*.ts`) : **10 sites dans 9 fichiers**.

| Fichier | Sites | Nature | Sort |
|---|---|---|---|
| `admin-backup/AutoBackupSection.test.ts` | 1 (`:475`) | **fige la sortie d'`Intl`** (« 7,3 Mo ») | corrigé : motif `\s` (l'issue #1144, voir Q2) |
| `bank-accounts/format.test.ts` | 2 (`:261`, `:304`) | une saisie qui contient U+202F ; la constante d'une assertion négative | exemption nommée |
| `fiscal-years/FiscalYearChecks.test.ts`, `.k9.test.ts`, `RevaluationPanel.test.ts` | 1 chacun | assertion négative « aucune U+202F » | exemption nommée |
| `homepage/HomepageCards.test.ts`, `routes/(app)/bank-accounts/bank-accounts-page.test.ts` | 1 chacun | idem | exemption nommée |
| `journal-entries/balance.test.ts`, `shared/utils/iban.test.ts` | 1 chacun | entrée de saisie (le blanc qu'on tape) | exemption nommée |

Dix sites, c'est près de la borne de quinze, mais la correction à la main d'un site ne protège pas du suivant : **la garde est le livrable**. Fichier neuf `frontend/src/lib/shared/gardes-assertions.test.ts` (précédent : `e2e-selecteurs-traduits.test.ts`, allowlist décroissante). **G1** : aucun test ne porte U+202F ni U+2009 hors de l'ensemble clos des exemptions ci-dessus, chacune avec **son nombre exact de sites** (un site de plus ou de moins dans un fichier exempté rougit) et sa raison ; le fichier de la garde n'écrit pas ces glyphes en clair (il les forme par `String.fromCharCode`) ; plancher : plus de 500 fichiers lus ; sonde positive (une chaîne d'essai porte les quatre formes et les quatre sont vues) ; sonde négative. **Angle mort assumé** : U+00A0 n'est pas gardé. Ses 30 sites sont Kesh (`CHF_SUFFIX`, espace avant « : » du catalogue, `••••` des cartes) ou des entrées de saisie, et aucun formateur `Intl` de production n'en écrit en `fr-CH` aujourd'hui ; la garde `montants-sans-intl` (94-10) interdit déjà le formateur de montant. Si un jour un test fige un U+00A0 venu d'`Intl`, c'est la même classe : on ajoute la forme à G1.

**D4 — #1244 : garde sans toucher la page.** Test neuf (dans `gardes-assertions.test.ts`, bloc propre) qui lit `../crates/kesh-qrbill/src/validation.rs` (précédent : `provider-labels.test.ts:82`), extrait `pub const NAME_MAX: usize = N`, puis lit **chaque** `.svelte` et `.ts` hors tests de `src/routes/(app)/settings/` et de `src/lib/features/settings/`, sans commentaires (`sansCommentaires`, `shared/utils/sans-commentaires.test-helper.ts`), cherche `const NAME_MAX = M` et exige M = N. **Plancher : au moins une occurrence trouvée**, sinon rouge (la 91-1a1 qui déménage la constante hors de ces deux dossiers fait rougir la garde, jamais passer à vide). Elle ne nomme pas `+page.svelte` : la 91-1a1 (démantèlement en onglets) et la 96-6 (cinquième bloc) n'ont pas à la toucher. **Partie 2 (U+0085)** : angle mort assumé, à écrire dans les notes de la story et à citer à la clôture : un nom de 71 points de code dont U+0085 en bord est refusé à tort par l'écran (jamais l'inverse, aucune fuite) ; la différence générale `trim()` / `str::trim` est portée par #992. `ContactPersonsManager.svelte:148-149` (`maxlength={70}`, prénom et nom de personne) recopie aussi la limite : hors du titre de #1244, laissé, nommé ici.

**D5 — #1265 : valeurs exactes.** Le test « en tête de libellé » devient une table `it.each` des quatre locales avec le libellé **exact** attendu (« Moins-payé de 0.40 », « Minderzahlung von 0.40 », « Pagamento inferiore di 0.40 », « Underpayment of 0.40 »), `gapSenseLabel('client', -4000n)` sans `inSentence`. Il rougit alors si le texte change et, avec les tests `inSentence`, encadre la logique de casse des deux côtés. Pas de nouveau test de logique.

**D6 — #1496 : le statut à l'écran.** Dans le cas (a), après les assertions du dialogue : `await expect(page.getByTestId('invoice-detail')).toContainText(/—\s*Brouillon/)`, `not.toContainText('Validée')`, et `invoice-validate-button` encore visible (il n'existe que pour un brouillon, `+page.svelte:1245`). Pas de `data-testid` neuf : aucun code de production. La forme est choisie robuste à une pastille de statut (Epics 95 et 98 : voir Recoupements).

**D7 — #1588 : le test d'échec devient sensible.** Dans `company-name-header.spec.ts:168-185`, après `await lecture;` : attendre l'événement console du `catch` du store (`page.waitForEvent('console', (m) => m.text().includes('company identity'))`, posé **avant** `login`, comme `lecture`), puis les assertions existantes. Sans cette attente, « aucun toast » peut passer avant que le `catch` ait tourné. **Mutations jouées contre le backend, consignées** (production remise à l'identique) : **M8** un `toast.error` dans le `catch` du store ; **M9** un `goto('/login')` dans le `catch` ; **M10** `(app)/+layout.svelte:74-77` décore le titre même sans nom (retrait du `if (!name) return` et `watchTabTitle(name ?? '')`). Les trois doivent rougir le test (M8 sur le toast, M9 sur `toHaveURL('/')`, M10 sur le titre) ; une qui survit est un finding, et l'assertion se corrige avant de continuer.

**D8 — #1589 : attendre la lecture.** Dans le test de `:113`, garder la promesse (`const lecture = companyIdentity.load()` dans le `$effect`, rangée dans un tableau), `flushSync()`, puis `await vi.waitFor(() => expect(companyIdentity.name).toBe('Effet SA'))`, `stop()` en dernier. Le test affirme aussi le nom final : c'est ce qu'il laissait filer.

**D9 — #1781, #1792, #1793 : le nombre borné.** Inventaire clos des `toContainText('<1 à 3 chiffres>')` des E2E (`git grep -nE "toContainText\(\s*['\"\`][0-9]+['\"\`]\s*\)" frontend/tests` : 14 lignes, dont un commentaire de `bank-csv-import.spec.ts:505` : **13 sites**) :

| Site | Élément lu | Sort |
|---|---|---|
| `reminders.spec.ts:178`, `dunning-roundtrip.spec.ts:89`, `reminder-batch-refus-pdf.spec.ts:57` | `reminder-selected-count` | `toHaveText('1 sélectionnée(s)')` |
| `reminders.spec.ts:255` | idem (21) | `toHaveText('21 sélectionnée(s)')` |
| `project-reassignment.spec.ts:281` | `project-reassign-warning` (vide, voir tableau) | cibler `project-reassign-warning-entries` : `toHaveText(/^2 écritures/)` |
| `homepage-charts.spec.ts:228` | `homepage-chart-others-row` | `others.getByRole('rowheader')` : `toHaveText('Autres (3)')` |
| `invoices-settle-unknown-outcome.spec.ts:112` (`"108"`) | `invoice-amount-settled` | montant entier lu au développement (`toHaveText` du montant exact formaté) |
| `company-address.spec.ts:149` (`'71'`) | `settings-company-address-error` | `'(71)'`, comme ses voisines |
| `company-name.spec.ts:95`, `onboarding-motif.spec.ts:83` (`'70'`) | message de dépassement | `toContainText(/\b70\b/)` (rejette 170 et 700) |
| `bank-account-journal-link.spec.ts:129` (`'1000'`), `bank-account-opening-balance.spec.ts:123` (`'1026'`), `onboarding-bank-account.spec.ts:77` (`'1020'`) | numéro de compte ou d'issue (4 chiffres) | **laissés** : un identifiant, non un décompte ; la garde ne vise que 1 à 3 chiffres |

Dix sites corrigés (neuf specs) ; trois laissés avec leur raison. **G2**, dans `gardes-assertions.test.ts` : aucun `tests/e2e/**/*.spec.ts` ne contient `toContainText(` suivi d'une chaîne de 1 à 3 chiffres seule ; zéro exemption ; plancher (plus de 100 specs lues) ; sondes positive et négative. **Angle mort assumé, à tracer par l'orchestrateur en issue neuve** (une issue, P4) : le même motif en Vitest, `….textContent).toContain('<1 à 3 chiffres>')` sur un décompte (relevé du 2026-12-08, treize sites : `InvoiceForm.test.ts:362`, `AdminBackupPanel.test.ts:129`, `AdminRestorePanel.test.ts:229, :244`, `HomepageCharts.test.ts:274`, `ProjectReassignDialog.test.ts:99`, `ReconciliationProposals.test.ts:494, :561, :1103, :1132, :1166, :1167, :1191`) ; en jsdom l'élément est déjà ciblé, le risque est moindre, et un lot de treize dépasse l'objet de #1781.

## Critères d'acceptation

1. **AC-1 (#1071).** `OpeningAmountReading` est l'union de D1 ; `reading.payload === undefined` et `opening.payload !== undefined` ont disparu de la page ; `npm run check` rougit sur la sonde `@ts-expect-error` si l'union se relâche ; les tests existants de `format.test.ts` et `bank-accounts-page.test.ts` passent sans changement de comportement.
2. **AC-2 (#1094).** T1, T2 et T3 existent et passent ; chacun rougit à la mutation de son tableau.
3. **AC-3 (#1148).** G1 existe, passe, rougit sur la réintroduction d'un U+202F littéral dans un test non exempté et sur un site de plus dans un fichier exempté ; `AutoBackupSection.test.ts:475` n'écrit plus U+202F.
4. **AC-4 (#1244).** G-NAME existe, passe, rougit quand `NAME_MAX` de l'écran vaut 71 et quand aucune occurrence n'est trouvée ; aucune ligne de `settings/+page.svelte` n'est modifiée par cette story.
5. **AC-5 (#1265).** Le test « en tête de libellé » porte les quatre libellés exacts.
6. **AC-6 (#1496).** Le cas (a) asserte l'étiquette de statut ; mutation M7 rouge.
7. **AC-7 (#1588).** Les trois mutations M8 à M10 de D7 sont jouées contre le backend, rouges, annulées, consignées au Dev Agent Record.
8. **AC-8 (#1589).** Le test de `:113` attend la lecture et affirme le nom final ; M11 rouge.
9. **AC-9 (#1781, #1792, #1793).** Les dix sites de D9 sont corrigés ; G2 passe et rougit sur la réintroduction d'un `toContainText('1')` ; les mutations M12 à M15 rougissent les specs concernées.
10. **AC-10 (manuel et code).** Aucun fichier de `docs/manual/` ne change ; le seul code de production touché est celui de D1 (deux fichiers du domaine `bank-accounts`) et, si Guy le veut (Q1), une ligne de `ReconciliationProposals.svelte`.

## Mutations de contrôle

Chaque mutation s'applique, se joue, **s'annule** (`git status` propre, `touch` du fichier après `cp`/`mv`) ; le diff final de production ne contient que D1.

| # | Mutation | Rouge attendu |
|---|---|---|
| M1 | `format.ts` : l'union relâchée en `{ kind; payload?: string }` | `npm run check` (`@ts-expect-error` inutilisé) |
| M2 | `confirmGesture` : retirer `pendingGesture = null` | T1 (deux appels) |
| M3 | le dialogue reste ouvert pendant l'envoi (`pendingGesture` remis à `null` dans le `finally` d'`onReject`) et `cancelGesture` appelle `clearBatchReport()` | T2 (bilan perdu) |
| M4 | `onReject` : retirer `failed = r.failed` | T3 ; **rouge partagé** avec `:431`, dit |
| M5 | remettre un U+202F littéral à `AutoBackupSection.test.ts:475` | G1 |
| M6 | `settings/+page.svelte:356` : `NAME_MAX = 71` | G-NAME |
| M6b | `gap-label.ts` : retirer `!inSentence \|\|` | D5 (rouge en tête de libellé) |
| M7 | `invoices/[id]/+page.svelte:1180` : `'draft'` rend `'Validée'` | D6 |
| M8, M9, M10 | (D7) toast, `goto`, titre sans nom | `company-name-header.spec.ts` AC10 |
| M11 | `company-identity.svelte.ts` : `_name = normalize(…)` omis dans le `try` | D8 (nom final) |
| M12 | `reminders/+page.svelte:334` : `n: selected.size * 10` | les trois specs de rappels (quatre sites, plus `:255`) |
| M13 | `ProjectReassignDialog.svelte` : `entryCount + 10` dans le texte | `project-reassignment.spec.ts` |
| M14 | `ExpensePieCard.svelte:218` : `accountCount + 10` | `homepage-charts.spec.ts` |
| M15 | `invoices/[id]/+page.svelte:1728` : le montant réglé ×10 | `invoices-settle-unknown-outcome.spec.ts` |
| M16 | un `toContainText('1')` remis dans un spec | G2 |

## Tâches

- [ ] **0. Étape 0 et mise en place.** Reprendre `origin/main` et la tête de l'Epic 94 si elles ont avancé ; relire les recoupements (branches `epic/95-tableau-de-bord`, `story/96-6-ide-de-la-societe`, `story/98-2-couleurs-filets-et-contrastes`, `git diff --name-only origin/main...<branche>`) ; relire `invoice-validation-pdf.spec.ts`, `homepage-charts.spec.ts`, `ExpensePieCard.svelte` après l'entrée de l'Epic 95 ; écrire la ligne « tête de départ ».
- [ ] **1. Gardes d'abord (D3, D4, D9).** `gardes-assertions.test.ts` : G1, G-NAME, G2 avec sondes ; les voir **rouges** sur l'état actuel (G1 : `AutoBackupSection.test.ts:475` ; G2 : les dix sites ; G-NAME vert, puis M6 rouge).
- [ ] **2. #1071 (D1).** Test de type rouge d'abord, puis l'union et les deux sites de la page. M1.
- [ ] **3. #1094 (D2).** T1 à T3 ; M2 à M4.
- [ ] **4. #1265, #1589 (D5, D8).** Tests ; M6b, M11.
- [ ] **5. E2E (D6, D7, D9).** Corriger les sites ; M7 à M10, M12 à M15 ; **rejouer chaque spec touchée contre le backend** (`docs/testing.md` § *Prérequis Playwright local*), consigner les rouges.
- [ ] **6. AutoBackupSection (D3).** Le motif `\s` ; test rejoué.
- [ ] **7. Grep du symptôme.** Voir plus bas.
- [ ] **8. Manuel (AC-10).** Voir *Manuel*.
- [ ] **9. Gates.** Frontend : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; l'E2E complet au dernier commit de code (CLAUDE.md § *E2E*) ; le gate Rust n'est pas touché.

## Grep du symptôme (à rejouer en fin de développement)

- `git grep -nE "toContainText\(\s*['\"\`][0-9]{1,3}['\"\`]\s*\)" frontend/tests` : vide.
- U+202F et U+2009, quatre formes, `frontend/src` et `frontend/tests` : seulement les exemptions de D3 (neuf sites).
- `git grep -nE "payload === undefined|payload !== undefined" "frontend/src/routes/(app)/bank-accounts"` : vide. Les autres sites de `.payload` (`dunning/+page.svelte`, `invoicing/+page.svelte`) lisent un autre type : laissés.
- `git grep -nE "NAME_MAX\s*=" frontend/src` : `settings/+page.svelte` (gardé), `group-proposals.ts` (`NAME_MAX_BYTES`, autre limite) ; rien de neuf.

## Manuel

Aucune règle visible n'est attendue, et c'est vérifié : la story ne change aucun écran. `facturation.tex:366` (« Nom & 70 caractères », R105) et `carnet-d-adresses.tex:16` disent la limite que la garde G-NAME fige, sans la changer ; aucune phrase ne parle de U+0085 (angle mort écrit ici). Le développement relit ces deux lignes et les PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) sur « 70 caractères ». Rien à écrire.

## Recoupements

- **Epic 91, 91-1a1** (démantèlement de `settings/+page.svelte` en onglets) : **#1244 se règle par une garde qui ne touche pas la page**, donc sans attendre ; la garde cherche `NAME_MAX` dans deux dossiers et exige un plancher. La 96-6 (branche `story/96-6-ide-de-la-societe`) y ajoute un cinquième bloc : ses hunks (`git diff -U0`) tombent hors de `:356`, aucun conflit. `company-name-header.spec.ts` est commun avec la 91-1a1 (D7 ne touche que le cas AC10).
- **94-10** : `#1148` s'appuie sur `montants-sans-intl.test.ts` (aucun `Intl` de montant en production) ; la garde de cette fiche en est le complément côté tests. `backup-format.ts`, exemption de la 94-10, est le site de `AutoBackupSection.test.ts:475`.
- **94-1** (close, fusionnée) : `AppBrand` (D3 de la 94-1) est dans la tête ; D7 relit le cas AC10 sur son état final.
- **Epic 95** (`epic/95-tableau-de-bord`) : touche `ExpensePieCard.svelte` (hunks `-26, -79, -102, -112`, hors de `:214-218`), `homepage-charts.spec.ts` (hunks `-22`, `-59`, `-233` et plus bas : **`:228` n'est pas touché**) et `invoices/[id]/+page.svelte`. Le second arrivé résout ; D9 (rowheader) et D6 (texte de statut) sont écrits pour survivre à une réécriture de ces écrans. Relire après l'entrée de l'Epic 95 dans `main`.
- **Epic 98** (`story/98-2-couleurs-filets-et-contrastes`) : touche les tons de statut des pastilles (`invoice-status-tone`, `PaymentStatusBadge`), pas `invoices/[id]/+page.svelte` ni les specs de cette fiche. Une pastille de statut ne casse pas D6 (texte, non classe).
- **Contributeur** (`JournalEntryForm`, `AccountAutocomplete`, plan comptable, revue des prestataires) : aucun fichier de cette fiche. Les sites Vitest `AccountAutocomplete.test.ts` (numéros de compte à 4 chiffres) ne sont pas touchés.
- **94-6** : même forme, côté Rust ; aucun fichier commun. **94-9** : ses issues éventuelles viennent de cette story.

## Angles morts assumés

- **U+0085** (#1244, partie 2) : voir D4.
- **U+00A0 non gardé** : voir D3.
- **Vitest, nombre nu en `textContent`** : treize sites, à tracer par l'orchestrateur (D9).
- **`ContactPersonsManager.svelte:148-149`** : `maxlength={70}` recopié, hors du titre de #1244.
- **#1089** : cas rare de jsdom, hors story (Q1).
- **G2 ne voit que les chaînes littérales de 1 à 3 chiffres** : `toContainText(String(n))` ou un gabarit avec un nombre ne sont pas relevés.
- **G-NAME lit la source Rust par son chemin relatif** : un déplacement de `kesh-qrbill/src/validation.rs` le fait rougir bruyamment (plancher), jamais passer à vide.

## Règle de splitting préventif

**Modules de production comptés : 1 (`frontend/src/lib/features/bank-accounts` et sa page `routes/(app)/bank-accounts`, un seul domaine : D1), 2 si Guy retient la ligne de #1089 (`features/reconciliation`).** Borne de cinq : tenue. Les autres modifications sont des tests (`reconciliation`, `reminders`, `homepage`, `settings`, `company-identity`, `admin-backup`, `shared`, `tests/e2e`) ; la règle compte le code de production. La validation ne recycle rien (première passe). Pas de dérogation.

## Questions au Project Lead

- **Q1 (#1089).** L'issue décrit un défaut que seul jsdom atteint : la modale empêche la sélection de changer au navigateur (`reconciliation-already-booked-reject.spec.ts:322-338`). Selon la décision du 2026-12-04 (« un cas rare qui ne fausse ni les comptes ni les données ne se code pas »), la fiche **la sort de la story** et propose de la **fermer avec cette preuve**. L'autre voie coûte une ligne de production (`disabled={pendingGesture !== null}` aux cases, `:772`) et un test, et fait entrer `features/reconciliation` dans les modules de production. **Défaut proposé : fermer.**
- **Q2 (#1144).** L'issue #1144 (P3, v0.26.0, « AutoBackupSection fige l'espace fine U+202F d'Intl ») est le site que D3 corrige : la garde de #1148 ne passe pas sans lui. **La fiche l'ajoute à la story** (refs #1144), ce qui garde le compte à douze issues. Si Guy préfère l'exempter, G1 garde le site comme exemption et #1144 reste ouverte. **Défaut proposé : l'ajouter.**

## Notes de version (pour le CHANGELOG, assemblé à la release)

Aucune : tests seulement, aucun comportement n'a changé (le type de D1 est sans effet visible).

## References

- `_bmad-output/planning-artifacts/epic-94-nettoyage-issues-simples.md` § 94-4 et *Recoupements de fichiers*.
- `_bmad-output/implementation-artifacts/94-6-crates-tests-manquants.md` (forme), `94-10-soldes-separateur-milliers.md` (D4 : garde `montants-sans-intl`).
- `docs/testing.md` § *Prérequis Playwright local*, § *Les échecs attendus*.
- `CLAUDE.md` : § *Cadence* (deux traitements), § *Les cas rares s'écrivent*, § *Inventorier les sites NON RÉSOLUS*, § *Toute règle visible s'écrit au manuel*, § *Règle de splitting préventif*, § *E2E*, § *Recette visuelle* (aucun contrôle visible : aucune capture).
- Précédents : #1091 (58-6, nombre nu dans la réconciliation), #1144, `e2e-selecteurs-traduits.test.ts` (allowlist décroissante), `provider-labels.test.ts` (lecture d'une source Rust).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-08 | Fiche rédigée (Sonnet 5.5) : douze issues relues au code de `3230654e0`, **aucune déjà corrigée**, **#1089 sort** (cas rare de jsdom, Q1), **#1144 entre** (Q2). Trouvailles : #1792 est vide (la date du verrou contient « 2 ») ; #1148 réduite par la 94-10 à un site de test (AutoBackupSection:475) ; #1244 en deux parties, dont une angle mort ; #1588 peut passer avant le `catch` du store. Inventaires clos : 13 `toContainText` de nombre nu (10 corrigés, 3 identifiants laissés), 10 U+202F (9 exemptés), 13 sites Vitest laissés à une issue. Statut `drafted` ; validation P1 (Opus) à lancer. |

## Dev Agent Record

### Agent Model Used

À remplir au développement.

### Journal d'exécution

À remplir : tête de départ, tableau des mutations M1 à M16 avec le rouge observé, E2E rejoués (specs et résultat), gate frontend, E2E complet.

### À écrire à la fermeture

- **#1089** : fermée avec la preuve de Q1 (ou traitée si Guy l'a décidé).
- **#1244** : garde G-NAME ; partie U+0085 en angle mort (cité, voir #992).
- **#1148** : G1 ; U+00A0 non gardé (cité).
- **#1781, #1792, #1793** : dix sites corrigés, G2 ; le motif Vitest à tracer par une issue neuve.
- **#1144** : fermée avec cette story si Q2 retient l'ajout.

### Completion Notes List

À remplir.

### File List

À remplir au développement. Prévu : `frontend/src/lib/features/bank-accounts/{format.ts,format.test.ts}`, `frontend/src/routes/(app)/bank-accounts/+page.svelte`, `frontend/src/lib/features/reconciliation/{ReconciliationProposals.test.ts,gap-label.test.ts}`, `frontend/src/lib/app/stores/company-identity.svelte.test.ts`, `frontend/src/lib/features/admin-backup/AutoBackupSection.test.ts`, `frontend/src/lib/shared/gardes-assertions.test.ts` (neuf), onze specs de `frontend/tests/e2e/` (`invoice-validation-pdf`, `company-name-header`, `reminders`, `dunning-roundtrip`, `reminder-batch-refus-pdf`, `project-reassignment`, `homepage-charts`, `invoices-settle-unknown-outcome`, `company-address`, `company-name`, `onboarding-motif`), cette fiche et `sprint-status.yaml`.
