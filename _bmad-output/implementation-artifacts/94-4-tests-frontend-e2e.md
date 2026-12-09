# Story 94-4 : tests du frontend et E2E

Status: done

*Fiche rédigée le 2026-12-08 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/94-4-tests-frontend-e2e` à `3230654e0` (tête de l'Epic 94 : 94-1, 94-3, 94-5 à 94-8 et 94-10 y sont entrées ; `origin/main` à v0.25.1), remédiée le 2026-12-08 après la validation P1 (Opus, tête `dc7e286f8` : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW). Étape 0 faite : les douze issues relues en entier (`gh api`, lecture seule), chaque symptôme cherché au code, les inventaires recomptés par `git grep` (périmètre de chaque décompte dit à sa ligne). Rien n'a été compilé ni exécuté : aucune mutation ci-dessous n'a encore été vue rouge ; c'est la tâche de développement.*

## Story

En tant que mainteneur de Kesh,
je veux que les tests du frontend qui comptent des lignes, nomment un nombre ou gardent une constante partagée prouvent ce qu'ils annoncent, et que trois gardes de dépôt (un nombre nu, un glyphe d'`Intl`, une limite recopiée) empêchent le retour de ces défauts,
afin qu'un décompte faux, une limite recopiée de travers ou une montée d'ICU rougissent un test, sans qu'aucun comportement visible ne change.

## Ce qui se lit au code (`3230654e0`)

**Aucune issue n'est corrigée en entier ; aucune ne révèle un défaut de comportement.** Une seule sort de la story : #1089 (voir Q1). Les lignes citées ont bougé depuis l'écriture des issues.

| Issue | Prio | État prouvé au code | Décision |
|---|---|---|---|
| #1071 | P4 | Vraie. `format.ts:254` : `OpeningAmountReading = { kind; payload?: string }`. Deux sites testent l'absence : `bank-accounts/+page.svelte:623` (`reading.payload === undefined`, retour sans message) et `:1024` (`opening.payload !== undefined`). Seule la saisie `clear` a un refus nul (`openingAmountRefusal`, `:573-590` : tous les autres genres rendent un message), donc la branche n'est atteinte que par un `clear` sans charge. | **D1** : union discriminée. Seul code de production de la story avec #1089 si Guy le veut. |
| #1089 | P4 | Vraie en jsdom seulement. `guard` (`ReconciliationProposals.svelte:449-456`) fige `confirmSelectedCount` ; `onReject` (`:648`) relit `selected`. Les cases (`:772-775`) ne sont pas inertes. Au navigateur, les cases sont **inatteignables à la souris et au clavier** (non « impossibles » : un autre chemin n'est pas exclu) : la modale intercepte le pointeur et le piège de focus de bits-ui (`focus-scope`) garde le `Tab` dans le dialogue. Preuve : `reconciliation-already-booked-reject.spec.ts:322-338` (`intercepts pointer events`, six `Tab`), sur le même composant `AlreadyBookedConfirmDialog` (un autre geste, le rapprochement manuel). | **Sort de la story** (cas rare qui ne fausse ni comptes ni données, décision du 2026-12-04) ; **Q1** tranchée par Guy le 2026-12-08 : #1089 est fermée avec la preuve. |
| #1094 | P4 | Vraie : `grep -nE "double\|Échap\|partiel" ReconciliationProposals.test.ts` ne rend aucun test de ces trois comportements (l'`Échap` de `:1837` et `:1945` ferme la confirmation, non l'envoi). Mais le troisième, *Échap pendant l'envoi*, n'existe pas : `confirmGesture` (`:560-562`) remet `pendingGesture` à `null` **avant** de lancer le lot, donc le dialogue est déjà fermé quand l'envoi part, et `onReject` (`:648-665`) réécrit le bilan après l'`await`. | **D2** : deux tests Vitest (double clic, `failed[]` partiel). |
| #1148 | P4 | Vraie, mais **réduite par la 94-10** : plus aucun formateur `Intl` de montant en production (`montants-sans-intl.test.ts`). Il reste **un** site de test qui fige une sortie d'`Intl` : `AutoBackupSection.test.ts:475` (U+202F, `Intl` de `backup-format.ts:21`). Les 9 autres U+202F des tests sont des assertions négatives ou des entrées de saisie (inventaire D3). | **D3** : garde de dépôt + correction du site. |
| #1244 | P4 | Vraie, en deux parties. (1) `settings/+page.svelte:356` recopie `NAME_MAX = 70` ; aucun test ne le lie à `kesh_qrbill::validation::NAME_MAX` (`validation.rs:10`). (2) `nameValue.trim()` (`:386`) ne retire pas U+0085, `str::trim` le retire. | **D4** : (1) garde sans toucher la page ; (2) **angle mort assumé** (cas rare, sans effet sur les comptes). |
| #1265 | P4 | Vraie. `gap-label.test.ts:37-43` : les quatre libellés du mock commencent par une majuscule, donc l'assertion `charAt(0) === toUpperCase()` ne dit rien du texte ; elle rougit seulement si `inSentence` est ignoré. | **D5** : valeurs exactes. |
| #1496 | P4 | Vraie. `invoice-validation-pdf.spec.ts:72-84` : le cas (a) lit le statut par l'API seulement. La fiche affiche « Brouillon — Brouillon » (`invoices/[id]/+page.svelte:1530`), sans `data-testid`. | **D6**. |
| #1588 | P3 | Vraie. `company-name-header.spec.ts:168-185` : la seule mutation jouée est le retrait du bouchon ; et `toHaveCount(0)` sur le toast peut passer **avant** que le `catch` du store ait tourné. | **D7** : attente de la lecture en échec + trois mutations. |
| #1589 | P3 | Vraie. `company-identity.svelte.test.ts:113-129` : `void companyIdentity.load()` dans un `$effect`, jamais attendu. | **D8**. |
| #1781 | P4 | Vraie : `reminders.spec.ts:178` (et `:255`, quatrième site du commentaire : `toContainText('21')`), `dunning-roundtrip.spec.ts:89`, `reminder-batch-refus-pdf.spec.ts:57` ; même classe, relevé par la validation : `contacts.spec.ts:285` (D9). Le texte est « { $n } sélectionnée(s) » (`reminders/+page.svelte:333`). | **D9**. |
| #1792 | P4 | Vraie, **et pire que dite** : `project-reassignment.spec.ts:281` lit tout l'avertissement, qui porte aussi la date du verrou (`:278`, « JJ.MM.AAAA » contient « 2 » dans tout le monde 2026) : l'assertion est vide. | **D9**. |
| #1793 | P4 | Vraie : `homepage-charts.spec.ts:228` lit toute la rangée « Autres », dont le libellé est « Autres ({ $count }) » (`ExpensePieCard.svelte:218`). | **D9**. |

## Décisions

**D1 — #1071 : l'union.** `format.ts` : `type OpeningAmountReading = { kind: 'clear'; payload: string } | { kind: Exclude<OpeningAmountKind, 'clear'>; payload?: undefined }`. Le retour de `openingAmountKind` compile tel quel (les `return UNREADABLE` et `{ kind: 'empty' }` sont de la seconde branche). `bank-accounts/+page.svelte:622-625` devient `if (reading.kind !== 'clear') { openingError = openingAmountRefusal(reading.kind); return; }` (même comportement : le refus d'un autre genre n'est jamais nul) ; `:1024` devient `opening?.kind === 'clear'` ; `format.ts:349` perd son `?? null`. Test de type : une affectation `const sansCharge: OpeningAmountReading = { kind: 'clear' }` précédée de `// @ts-expect-error` dans `format.test.ts` (`npm run check` rougit si l'union se relâche).

**D2 — #1094 : deux tests** dans `ReconciliationProposals.test.ts`, dans le bloc des confirmations (`describe` de la 34-4, autour de `:1931-1990`, helpers `monter`, `signalee`, `cocherEtRejeter`).
- **T1, double clic.** Deux lignes cochées dont une signalée ; *Rejeter quand même* cliqué deux fois de suite sur le même nœud (`fireEvent.click` ×2 sans attendre) ; `rejectProposals` appelé **une fois**.
- **T2, `failed[]` partiel après confirmation.** Lot rendu `{ rejected: [1], failed: [{ bankTransactionId: 2, errorCode: 'RECONCILIATION_ALREADY_RECONCILED' }] }` : le bloc `reconciliation-failed` nomme la ligne 2 par son libellé (« Cette transaction est déjà réconciliée. »), jamais le code, et le compteur dit 1.
- **Abandonné : Échap pendant l'envoi.** `confirmGesture` (`:560-562`) ferme le dialogue (`pendingGesture = null`) avant de lancer le lot, et `onReject` (`:648-665`) réécrit le bilan après l'`await` : Échap n'a plus rien à défaire, et une mutation qui rouvrirait le dialogue serait une mise en scène. La note de fermeture de #1094 le dit, avec cette raison.

**D3 — #1148 : une garde, un site corrigé.** Inventaire clos des U+202F et U+2009 dans les tests (quatre formes : littéral, `\u202f`, `\u{202f}`, `0x202f` ; `git ls-files` des 588 fichiers `frontend/src/**/*.test.*` et `frontend/tests/**/*.ts`, relevé du 2026-12-08) : **10 sites dans 9 fichiers**, dont **un seul littéral**.

| Forme | Sites | Nature | Sort |
|---|---|---|---|
| littéral | 1 : `admin-backup/AutoBackupSection.test.ts:475` | **fige la sortie d'`Intl`** (« 7,3 Mo ») | corrigé : motif `\s` (issue #1144, dans la story) |
| formé par code (`String.fromCharCode(0x202f)`, `cp(0x202f)`, `0x202f` d'un tableau) | 9 : `bank-accounts/format.test.ts` (`:261`, `:304`), `fiscal-years/FiscalYearChecks.test.ts`, `.k9.test.ts`, `RevaluationPanel.test.ts`, `homepage/HomepageCards.test.ts`, `journal-entries/balance.test.ts`, `shared/utils/iban.test.ts`, `routes/(app)/bank-accounts/bank-accounts-page.test.ts` | assertions négatives « aucune U+202F » (six) ou entrées de saisie (trois) | **non gardés** (angle mort ci-dessous) |

**G1** (fichier neuf `frontend/src/lib/shared/gardes-assertions.test.ts`, précédent : `e2e-selecteurs-traduits.test.ts`) : aucun test ne porte U+202F ni U+2009 **sous forme littérale ou échappée** (`\u202f`, `\u{202f}`, casse indifférente). **Zéro exemption, aucun compte par fichier.** Le fichier de la garde n'écrit ni le glyphe ni l'échappement : il forme motif et sondes par `String.fromCharCode` et concaténation ; il se lit lui-même comme les autres. Plancher : plus de 500 fichiers lus ; sonde positive (une chaîne d'essai porte les trois formes de chaque glyphe, et les six sont vues) ; sonde négative (la forme `String.fromCharCode(0x202f)` n'est pas vue). **Angle mort assumé** : un glyphe formé par code dans une assertion **positive** (un test qui attendrait la sortie d'`Intl` ainsi construite) n'est pas vu ; les neuf sites actuels sont des assertions négatives ou des entrées de saisie. Il en va de même d'U+00A0 : **30 sites dans 15 fichiers** (quatre formes : littéral, `\u00a0`, `\u{a0}`, `0xa0`/`0x00a0` ; mêmes 588 fichiers), tous Kesh (`CHF_SUFFIX`, espace avant « : » du catalogue, `••••` des cartes) ou entrées de saisie ; aucun formateur `Intl` de production n'en écrit en `fr-CH`, et la garde `montants-sans-intl` (94-10) interdit déjà le formateur de montant. Si un jour un test fige un U+00A0 venu d'`Intl`, c'est la même classe : on ajoute la forme à G1. **Autres dates figées au glyphe près** (`format-instant`, `backup-format`, `mcp-sends-format`, `audit-log-page`, `exchange-rates-grid`) : angle mort assumé, non codé, dit à la fermeture de #1148.

**D4 — #1244 : garde sans toucher la page.** Test neuf (dans `gardes-assertions.test.ts`, bloc propre) qui lit `../crates/kesh-qrbill/src/validation.rs` (précédent : `provider-labels.test.ts:82`), extrait `pub const NAME_MAX: usize = N`, puis lit **chaque** `.svelte` et `.ts` hors tests de `src/routes/(app)/settings/` et de `src/lib/features/settings/`, sans commentaires (`sansCommentaires`, `shared/utils/sans-commentaires.test-helper.ts`), cherche `const NAME_MAX = M` et exige M = N. **Plancher : au moins une occurrence trouvée**, sinon rouge (la 91-1a1 qui déménage la constante hors de ces deux dossiers fait rougir la garde, jamais passer à vide). Elle ne nomme pas `+page.svelte` : la 91-1a1 (démantèlement en onglets) et la 96-6 (cinquième bloc) n'ont pas à la toucher. **Partie 2 (U+0085)** : angle mort assumé, à écrire dans les notes de la story et à citer à la clôture : un nom de 71 points de code dont U+0085 en bord est refusé à tort par l'écran (jamais l'inverse, aucune fuite) ; la différence générale `trim()` / `str::trim` est portée par #992. `ContactPersonsManager.svelte:148-149` (deux copies de `maxlength={70}`, prénom et nom de personne ; `git grep` de `src`, seules copies hors de la page) recopie aussi la limite : hors du titre de #1244, laissé, nommé ici.

**D5 — #1265 : valeurs exactes.** Le test « en tête de libellé » devient une table `it.each` des quatre locales avec le libellé **exact** attendu (« Moins-payé de 0.40 », « Minderzahlung von 0.40 », « Pagamento inferiore di 0.40 », « Underpayment of 0.40 »), `gapSenseLabel('client', -4000n)` sans `inSentence`. Il rougit alors si le texte change **ou si le libellé est rendu en capitales** (`label.toLocaleUpperCase()`, que l'ancien test laissait passer : voir M6) et, avec les tests `inSentence`, encadre la logique de casse des deux côtés. Pas de nouveau test de logique.

**D6 — #1496 : le statut à l'écran.** Dans le cas (a), après les assertions du dialogue : `await expect(page.getByTestId('invoice-detail')).toContainText(/—\s*Brouillon/)`, `not.toContainText('Validée')`, et `invoice-validate-button` encore visible (il n'existe que pour un brouillon, `+page.svelte:1245`). Pas de `data-testid` neuf : aucun code de production. La forme est choisie robuste à une pastille de statut (Epics 95 et 98 : voir Recoupements).

**D7 — #1588 : le test d'échec devient sensible.** Dans `company-name-header.spec.ts:168-185`, après `await lecture;` : attendre l'événement console du `catch` du store (`page.waitForEvent('console', (m) => m.text().includes('company identity'))`, posé **avant** `login`, comme `lecture`), puis `await page.waitForLoadState('networkidle')` (comme AC9 du même fichier, `:162`) **avant** les assertions négatives, qui restent les existantes. Sans cette attente, « aucun toast » peut passer avant que le `catch` ait tourné. **Mutations jouées contre le backend, consignées** (production remise à l'identique) : **M8** un `toast.error` dans le `catch` du store ; **M9** une redirection vers `/login` dans le `catch` (jouée : `window.location.assign('/login')`) ; **M10** `(app)/+layout.svelte:74-77` décore le titre même sans nom (retrait du `if (!name) return` et `watchTabTitle(name ?? '')`). Les trois doivent rougir le test (M8 sur le toast, M9 sur `toHaveURL('/')`, M10 sur le titre) ; **M8 et M9 se jouent plusieurs fois chacune** (trois, au dossier) : un rouge qui ne vient qu'une fois sur trois est un test encore tributaire du délai, et se corrige avant de continuer ; une mutation qui survit est un finding.

**D8 — #1589 : attendre la lecture.** Dans le test de `:113`, garder la promesse (`const lecture = companyIdentity.load()` dans le `$effect`, rangée dans un tableau), `flushSync()`, puis `await vi.waitFor(() => expect(companyIdentity.name).toBe('Effet SA'))`, `stop()` en dernier. Le test affirme aussi le nom final : c'est ce qu'il laissait filer. **M11 rougit aussi d'autres tests de `load()`** du même fichier : le rouge qui compte est celui du test de `:113`, et le Dev Agent Record liste les autres.

**D9 — #1781, #1792, #1793 et le nombre nu : E2E et Vitest.**

*E2E.* Inventaire clos des `toContainText` d'une chaîne de chiffres seule, hors commentaires (`git grep -nE "toContainText\(\s*['\"\`][0-9]{1,3}['\"\`]\s*[,)]" frontend/tests`, relevé du 2026-12-08) : **11 sites**, plus 3 sites de quatre chiffres laissés, soit **14 sites** (le douzième résultat du `git grep`, `bank-csv-import.spec.ts:505`, est un commentaire).

| Site | Élément lu | Sort |
|---|---|---|
| `reminders.spec.ts:178`, `dunning-roundtrip.spec.ts:89`, `reminder-batch-refus-pdf.spec.ts:57` | `reminder-selected-count` | `toHaveText('1 sélectionnée(s)')` |
| `reminders.spec.ts:255` | idem (21) | `toHaveText('21 sélectionnée(s)')` |
| `project-reassignment.spec.ts:281` | `project-reassign-warning` (vide, voir tableau) | cibler `project-reassign-warning-entries` : `toHaveText(/^2 écritures/)` |
| `homepage-charts.spec.ts:228` | `homepage-chart-others-row` | `others.getByRole('rowheader')` : `toHaveText('Autres (3)')` |
| `invoices-settle-unknown-outcome.spec.ts:112` (`"108"`) | `invoice-amount-settled` | montant entier lu au développement (`toHaveText` du montant exact formaté) |
| `company-address.spec.ts:149` (`'71'`) | `settings-company-address-error` | `'(71)'`, comme ses voisines |
| `company-name.spec.ts:95`, `onboarding-motif.spec.ts:83` (`'70'`) | message de dépassement | `toContainText(/\b70\b/)` (rejette 170 et 700) |
| `contacts.spec.ts:285` (`'320'`, avec `{ timeout: 5000 }`) | `contact-form-error` | `toContainText(/\b320\b/, { timeout: 5000 })` ; message du serveur (`MAX_EMAIL_LEN`) |
| `bank-account-journal-link.spec.ts:129` (`'1000'`), `bank-account-opening-balance.spec.ts:123` (`'1026'`), `onboarding-bank-account.spec.ts:77` (`'1020'`) | numéro de compte ou d'issue (4 chiffres) | **laissés** : un identifiant, non un décompte ; la garde ne vise que 1 à 3 chiffres |

Onze sites corrigés (dix specs) ; trois laissés avec leur raison.

*Vitest.* Inventaire clos (`git grep` de `.toContain(` d'une chaîne de 1 à 3 chiffres sur un `textContent` ou un attribut `title`, `frontend/src/**/*.test.*`, 2026-12-08) : **14 sites dans 7 fichiers**, tous corrigés **dans cette story, sans issue neuve**. La forme se choisit à la lecture du texte rendu : texte exact (`toBe`) si le nœud ne porte que le décompte, sinon motif borné (`/\bN\b/` avec son mot voisin).

| Site | Élément lu | Sort |
|---|---|---|
| `AdminBackupPanel.test.ts:129` (`'3'`) | `admin-backup-files-not-included` | `/\b3\b/` |
| `AdminRestorePanel.test.ts:229` (`'2'`), `:244` (`'3'`) | `admin-restore-success`, `admin-restore-files-missing` | `/\b2\b/`, `/\b3\b/` |
| `HomepageCharts.test.ts:274` (`'2'`) | `homepage-chart-others-row` (toute la rangée, non bornée : « 12 » ou « 20 » passent ; vide ou non, M14 le dit) | le `rowheader` de la rangée : `'Autres (2)'` (M14) |
| `ProjectReassignDialog.test.ts:99` (`'3'`) | `project-reassign-warning` (**vide** : il porte aussi « Exercice 2025 » et « 31.03.2026 », qui contiennent un « 3 ») | `project-reassign-warning-entries` : `/^3 écritures/` (M13) |
| `ProjectExpensesView.test.ts:80` (`'340'`) | `project-expenses-grand-total` | le total exact formaté |
| `InvoiceForm.test.ts:362` (`'4'`) | l'attribut `title` de `create-invoice-button` (non un `textContent`) | `/\b4\b/`, avec le `not.toContain('2, 4')` voisin |
| `ReconciliationProposals.test.ts:494, :561, :1103, :1132` (`'1'`) | `reconciliation-success` | `/\b1 opération\(s\) réussie\(s\)\./` |
| `ReconciliationProposals.test.ts:1166` (`'100'`), `:1167` (`'500'`), `:1191` (`'500'`) | `reconciliation-more`, `reconciliation-show-older-btn`, `reconciliation-more-capped` | `/\b100\b/`, `/\b500\b/`, `/\b500\b/` |

**G2**, dans `gardes-assertions.test.ts`, sur le texte **sans commentaires** (`sansCommentaires`) : (1) aucun `tests/e2e/**/*.spec.ts` ne contient `toContainText\(\s*['"`]\d{1,3}['"`]\s*[,)]` ; (2) aucun `src/**/*.test.ts` ne contient `textContent\)\.toContain\(\s*['"`]\d{1,3}['"`]\s*[,)]` (treize des quatorze sites : le quatorzième lit un attribut). Zéro exemption ; plancher (plus de 100 specs, plus de 400 fichiers de test lus) ; sondes positives (une chaîne d'essai porte le motif nu, **et une forme à option** `toContainText('320', { timeout: 5000 })`) et négative (`toContainText(/\b70\b/)`, `toContainText('1000')` ne rougissent pas). **Angle mort assumé** : G2 ne voit que les chaînes littérales de 1 à 3 chiffres ; `toContainText(String(n))`, un gabarit, un attribut (`InvoiceForm.test.ts:362`) ou `textContent?.` ne sont pas relevés.

## Critères d'acceptation

1. **AC-1 (#1071).** `OpeningAmountReading` est l'union de D1 ; `reading.payload === undefined` et `opening.payload !== undefined` ont disparu de la page ; `npm run check` rougit sur la sonde `@ts-expect-error` si l'union se relâche ; les tests existants de `format.test.ts` et `bank-accounts-page.test.ts` passent sans changement de comportement.
2. **AC-2 (#1094).** T1 et T2 existent et passent ; chacun rougit à la mutation de son tableau (M2, M3).
3. **AC-3 (#1148, #1144).** G1 existe, passe, rougit sur la réintroduction d'un U+202F littéral ou échappé dans un test (M4) ; `AutoBackupSection.test.ts:475` n'écrit plus U+202F ; aucune exemption.
4. **AC-4 (#1244).** G-NAME existe, passe, rougit quand `NAME_MAX` de l'écran vaut 71 (M5) et quand aucune occurrence n'est trouvée ; aucune ligne de `settings/+page.svelte` n'est modifiée par cette story.
5. **AC-5 (#1265).** Le test « en tête de libellé » porte les quatre libellés exacts ; M6 et M17 rouges.
6. **AC-6 (#1496).** Le cas (a) asserte l'étiquette de statut ; mutation M7 rouge.
7. **AC-7 (#1588).** Les trois mutations M8 à M10 de D7 sont jouées contre le backend, rouges, annulées, consignées au Dev Agent Record.
8. **AC-8 (#1589).** Le test de `:113` attend la lecture et affirme le nom final ; M11 rouge.
9. **AC-9 (#1781, #1792, #1793 et le nombre nu).** Les onze sites E2E et les quatorze sites Vitest de D9 sont corrigés ; G2 passe, **rouge d'abord sur les 24 sites d'avant correction (onze E2E, treize Vitest)**, et rougit sur la réintroduction d'un `toContainText('1')` ou d'un `textContent).toContain('1')` (M16) ; les mutations M12 à M15 rougissent les specs concernées, M13 et M14 aussi leur test Vitest.
10. **AC-10 (manuel et code).** Aucun fichier de `docs/manual/` ne change ; le seul code de production touché est celui de D1 (deux fichiers du domaine `bank-accounts`) .

## Mutations de contrôle

Chaque mutation s'applique, se joue, **s'annule** (`git status` propre, `touch` du fichier après `cp`/`mv`) ; le diff final de production ne contient que D1.

| # | Mutation | Rouge attendu |
|---|---|---|
| M1 | `format.ts` : l'union relâchée en `{ kind; payload?: string }` | `npm run check` (`@ts-expect-error` inutilisé) |
| M2 | `confirmGesture` : retirer `pendingGesture = null` | T1 (deux appels) |
| M3 | `onReject` : retirer `failed = r.failed` | T2 ; **rouge partagé** avec `:431`, dit |
| M4 | remettre un U+202F littéral à `AutoBackupSection.test.ts:475` | G1 |
| M5 | `settings/+page.svelte:356` : `NAME_MAX = 71` | G-NAME |
| M6 | `gap-label.ts` : rendre `label.toLocaleUpperCase()` (l'ancien test, sur des libellés déjà en majuscule initiale, ne rougissait pas) | D5 (valeur exacte) |
| M7 | `invoices/[id]/+page.svelte:1180` : `'draft'` rend `'Validée'` | D6 |
| M8, M9, M10 | (D7) toast, redirection (`window.location.assign('/login')`, tel que jouée), titre sans nom ; M8 et M9 jouées trois fois | `company-name-header.spec.ts` AC10 |
| M11 | `company-identity.svelte.ts` : `_name = normalize(…)` omis dans le `try` | D8 (nom final) ; d'autres tests de `load()` rougissent aussi, listés |
| M12 | `reminders/+page.svelte:334` : `n: selected.size * 10` | les trois specs de rappels (quatre sites, plus `:255`) |
| M13 | `ProjectReassignDialog.svelte` : `entryCount + 10` dans le texte | `project-reassignment.spec.ts` et `ProjectReassignDialog.test.ts` |
| M14 | `ExpensePieCard.svelte:218` : `accountCount + 10` | `homepage-charts.spec.ts` et `HomepageCharts.test.ts` |
| M15 | `invoices/[id]/+page.svelte:1728` : le montant réglé ×10 | `invoices-settle-unknown-outcome.spec.ts` |
| M16 | un `toContainText('1')` remis dans un spec, un `textContent).toContain('1')` remis dans un test Vitest | G2 (deux motifs) |
| M17 | `gap-label.ts` : retirer `!inSentence \|\|` | D5 (rouge en tête de libellé) |

## Tâches

- [x] **0. Étape 0 et mise en place.** Reprendre `origin/main` et la tête de l'Epic 94 si elles ont avancé ; relire les recoupements (branches `epic/95-tableau-de-bord`, `story/96-6-ide-de-la-societe`, `story/98-2-couleurs-filets-et-contrastes`, `git diff --name-only origin/main...<branche>`) ; relire `invoice-validation-pdf.spec.ts`, `homepage-charts.spec.ts`, `ExpensePieCard.svelte` après l'entrée de l'Epic 95 ; écrire la ligne « tête de départ ».
- [x] **1. Gardes d'abord (D3, D4, D9).** `gardes-assertions.test.ts` : G1, G-NAME, G2 avec sondes ; les voir **rouges** sur l'état actuel (G1 : `AutoBackupSection.test.ts:475` ; G2 : les 24 sites, onze E2E et treize Vitest ; G-NAME vert, puis M5 rouge).
- [x] **2. #1071 (D1).** Test de type rouge d'abord, puis l'union et les deux sites de la page. M1.
- [x] **3. #1094 (D2).** T1 et T2 ; M2 et M3.
- [x] **4. #1265, #1589 (D5, D8).** Tests ; M6, M17, M11.
- [x] **5. E2E et Vitest (D6, D7, D9).** Corriger les onze sites E2E et les quatorze sites Vitest ; M7 à M10, M12 à M15 ; **rejouer chaque spec touchée contre le backend** (`docs/testing.md` § *Prérequis Playwright local*), consigner les rouges.
- [x] **6. AutoBackupSection (D3).** Le motif `\s` ; test rejoué.
- [x] **7. Grep du symptôme.** Voir plus bas.
- [x] **8. Manuel (AC-10).** Voir *Manuel*.
- [x] **9. Gates.** Frontend : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; l'E2E complet au dernier commit de code (CLAUDE.md § *E2E*) ; le gate Rust n'est pas touché.

## Grep du symptôme (à rejouer en fin de développement)

- `git grep -nE "toContainText\(\s*['\"\`][0-9]{1,3}['\"\`]\s*[,)]" frontend/tests` : seule la ligne de commentaire de `bank-csv-import.spec.ts:505` ; `git grep -nE "textContent\)\.toContain\(\s*['\"\`][0-9]{1,3}['\"\`]\s*[,)]" -- 'frontend/src/*.test.*'` : vide.
- U+202F et U+2009, quatre formes, `frontend/src` et `frontend/tests` : neuf sites, tous formés par code ; plus aucun littéral ni échappement.
- `git grep -nE "payload === undefined|payload !== undefined" "frontend/src/routes/(app)/bank-accounts"` : vide. Les autres sites de `.payload` (`dunning/+page.svelte`, `invoicing/+page.svelte`) lisent un autre type : laissés.
- `git grep -nE "NAME_MAX\s*=" frontend/src` : `settings/+page.svelte` (gardé), `group-proposals.ts` (`NAME_MAX_BYTES`, autre limite) ; rien de neuf.

## Manuel

Aucune règle visible n'est attendue, et c'est vérifié : la story ne change aucun écran. `facturation.tex:366` (« Nom & 70 caractères », R105) et `carnet-d-adresses.tex:16` disent la limite que la garde G-NAME fige, sans la changer ; aucune phrase ne parle de U+0085 (angle mort écrit ici). Le développement relit ces deux lignes et les PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) sur « 70 caractères ». Rien à écrire.

## Recoupements

- **Epic 91, 91-1a1** (démantèlement de `settings/+page.svelte` en onglets) : **#1244 se règle par une garde qui ne touche pas la page**, donc sans attendre ; la garde cherche `NAME_MAX` dans deux dossiers et exige un plancher. La 96-6 (branche `story/96-6-ide-de-la-societe`) y ajoute un cinquième bloc : ses hunks (`git diff -U0`) tombent hors de `:356`, aucun conflit. `company-name-header.spec.ts` est commun avec la 91-1a1 (D7 ne touche que le cas AC10).
- **94-10** : `#1148` s'appuie sur `montants-sans-intl.test.ts` (aucun `Intl` de montant en production) ; la garde de cette fiche en est le complément côté tests. `backup-format.ts`, exemption de la 94-10, est le site de `AutoBackupSection.test.ts:475`.
- **94-1** (close, fusionnée) : `AppBrand` (D3 de la 94-1) est dans la tête ; D7 relit le cas AC10 sur son état final.
- **Epic 95** (`epic/95-tableau-de-bord`) : touche `ExpensePieCard.svelte` (hunks `-26, -79, -102, -112`, hors de `:214-218`), `homepage-charts.spec.ts` (hunks `-22`, `-59`, `-233` et plus bas : **`:228` n'est pas touché**), `HomepageCharts.test.ts` (hunks `-17`, `-77` à `-299` et `-537` ; **`:274` n'est pas touché**) et `invoices/[id]/+page.svelte`. Le second arrivé résout ; D9 (rowheader) et D6 (texte de statut) sont écrits pour survivre à une réécriture de ces écrans. Relire après l'entrée de l'Epic 95 dans `main`.
- **Epic 98** (`story/98-2-couleurs-filets-et-contrastes`) : touche les tons de statut des pastilles (`invoice-status-tone`, `PaymentStatusBadge`), pas `invoices/[id]/+page.svelte` ni les specs de cette fiche. Une pastille de statut ne casse pas D6 (texte, non classe).
- **`contacts.spec.ts`, `AdminBackupPanel`, `AdminRestorePanel`, `ProjectReassignDialog.test.ts`, `ProjectExpensesView.test.ts`, `InvoiceForm.test.ts`, `ReconciliationProposals.test.ts`, `AutoBackupSection.test.ts`** : aucun des quatre recoupements ci-dessus ne les touche (`git diff --name-only origin/main...origin/<branche>`, 2026-12-08).
- **Contributeur** (`JournalEntryForm`, `AccountAutocomplete`, plan comptable, revue des prestataires) : aucun fichier de cette fiche. Les sites Vitest `AccountAutocomplete.test.ts` (numéros de compte à 4 chiffres) ne sont pas touchés.
- **94-6** : même forme, côté Rust ; aucun fichier commun. **94-9** : ses issues éventuelles viennent de cette story.

## Angles morts assumés

- **U+0085** (#1244, partie 2) : voir D4.
- **U+00A0 non gardé, glyphe formé par code dans une assertion positive** : voir D3 (G1 ne voit que le littéral et l'échappement).
- **Dates figées au glyphe près** (`format-instant`, `backup-format`, `mcp-sends-format`, `audit-log-page`, `exchange-rates-grid`) : voir D3, dites à la fermeture de #1148.
- **`ContactPersonsManager.svelte:148-149`** : deux copies de `maxlength={70}`, hors du titre de #1244.
- **#1089** : cas rare de jsdom, hors story, fermée (Q1).
- **Fichiers de données JSON** : `bank-accounts/opening-amount-cases.json:61` et `:79` écrivent `\u202f` et `\u2009` comme entrées de saisie ; G1 lit les `.test.*` et `tests/**/*.ts`, non les `.json` : angle mort assumé (données de saisie, aucun glyphe d'`Intl` figé).
- **G2 et `TrialBalanceView.test.ts:247`** : `expect(container.textContent).not.toContain("999")` est une assertion négative sur un nombre nu ; G2 ne vise que `.toContain` positif en `textContent).toContain(` et ne la voit pas : angle mort assumé (une assertion négative ne peut pas passer à vide par un décompte voisin).
- **G2 ne voit que les chaînes littérales de 1 à 3 chiffres** : `toContainText(String(n))`, un gabarit, un attribut (`InvoiceForm.test.ts:362`) ou `textContent?.` ne sont pas relevés.
- **G-NAME lit la source Rust par son chemin relatif** : un déplacement de `kesh-qrbill/src/validation.rs` le fait rougir bruyamment (plancher), jamais passer à vide.
- **Ligne qui commence par un commentaire fermé suivi de code** (`/* … */ expect(…)`) : G2 l'écarte en entier ; aucun site au dépôt (revue P2).

## Règle de splitting préventif

**Modules de production comptés : 1 (`frontend/src/lib/features/bank-accounts` et sa page `routes/(app)/bank-accounts`, un seul domaine : D1), (la voie de #1089 qui touchait `features/reconciliation` est écartée).** Borne de cinq : tenue. Les autres modifications sont des tests (`reconciliation`, `reminders`, `homepage`, `settings`, `company-identity`, `admin-backup`, `admin-restore`, `projects`, `reports`, `components/invoices`, `shared`, `tests/e2e`) ; la règle compte le code de production. La validation de la première passe n'a rien recyclé. Pas de dérogation.

## Question au Project Lead

- **Q1 (#1089), tranchée par Guy le 2026-12-08 : fermer avec la preuve.** L'issue décrit un défaut que seul jsdom atteint : au navigateur, les cases sont inatteignables à la souris et au clavier tant que la modale est ouverte (`reconciliation-already-booked-reject.spec.ts:322-338`, piège de focus de bits-ui). Selon la décision du 2026-12-04 (« un cas rare qui ne fausse ni les comptes ni les données ne se code pas »), la fiche **la sort de la story** et la ferme **avec cette preuve**. (L'autre voie, écartée, coûtait une ligne de production, `disabled={pendingGesture !== null}` aux cases, `:772`, et un test.)

**#1144** (P3, v0.26.0, « AutoBackupSection fige l'espace fine U+202F d'Intl ») est **dans la story**, tranchée par l'orchestrateur : c'est le site que D3 corrige, la garde de #1148 ne passe pas sans lui. Le compte reste de douze issues, #1089 sortie et #1144 entrée.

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
| 2026-12-08 | **Validation P1 (Opus, tête `dc7e286f8`) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW ; remédiation (Sonnet 5.5).** M-1 (#1094) : T2 (Échap pendant l'envoi) et M3 (ancienne numérotation) abandonnés, `confirmGesture` (`:560-562`) ayant fermé le dialogue avant le lot ; T1 et T2 (ex-T3) gardés, mutations renumérotées sans trou (M1 à M17). M-2 : `contacts.spec.ts:285` entre à l'inventaire E2E (onze sites corrigés sur quatorze, trois identifiants laissés), motif de G2 avec option. M-3 : les quatorze sites Vitest (sept fichiers, `ProjectExpensesView.test.ts:80` ajouté, `InvoiceForm.test.ts:362` lit un `title`) se corrigent dans la story, sans issue neuve ; G2 gagne un second motif (treize sites). L-1 : G1 interdit littéral et échappement, sans exemption ni compte par fichier. L-2 : dates figées au glyphe près en angle mort. L-3 : M6 (`toLocaleUpperCase`). L-4 : `networkidle` avant les assertions négatives, M8 et M9 jouées trois fois. L-5 : #1089 « inatteignable » (bits-ui), fermeture soumise au Project Lead. Q2 tranchée (#1144 dans la story). #1589 : M11 rougit d'autres tests de `load()`. Recomptés : 588 fichiers de test (et non 591), 30 U+00A0 dans 15 fichiers, deux copies de `maxlength={70}` : exacts au périmètre dit. Un point de la validation écarté : `HomepageCharts.test.ts:274` n'est pas prouvé « vide » (seul le test de `ProjectReassignDialog` l'est, preuve au code) ; la fiche le dit « non borné ». Boucle suivante : passe P2 ciblée (Haiku), `94-4-validation-prompt-p2-ciblee.md`. |
| 2026-12-08 | **Validation P2 ciblée (Haiku, tête `58c466975`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW ; validation terminée** (Sonnet 5.5 / Opus 5.5 pour la remédiation). L-a : `TrialBalanceView.test.ts:247` (`.not.toContain('999')`) nommé en angle mort de G2. L-b : `opening-amount-cases.json:61` et `:79` (espaces échappées, données de saisie) en angle mort de G1. L-c : « M3 abandonnée » précisé « ancienne numérotation ». Q1 tranchée par Guy (2026-12-08) : #1089 fermée avec la preuve, « soumise au Project Lead » retiré. Statut `ready-for-dev`. |
| 2026-12-08 | **Développement terminé (Opus 5.5), statut `review`.** Tête de départ `c22a65d83`. Tâches 1 à 9 faites dans l'ordre, un commit par étape (refs dans chaque message). Écarts : D7 insuffisant tel qu'écrit (voir Dev Agent Record : M8 survivait, corrigé) ; `HomepageCharts.test.ts:274` passait grâce au rang du poste (« 2 »), non au décompte ; T2 type `rejected` en `RejectedProposal`. Deux angles morts ajoutés à la fiche (JSON, assertion négative). Contrôles : `npm run check` 0 erreur, `lint-i18n-ownership` PASS, `test:unit` 406 fichiers et 7102 tests verts, `build` vert, douze specs E2E touchées 59 passés et 2 `test.skip` d'origine (contacts). Ni gate complet ni E2E complet : l'orchestrateur les lance. Boucle suivante : revue de code P1 complète (Opus), `94-4-review-prompt-p1.md`. |
| 2026-12-08 | **Revue de code P1 (Opus, tête `30852472e`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW ; remédiation en un lot (Opus 5.5).** L-1 : `sansCommentaires` prenait le `/*` d'un glob de route pour un commentaire (`invoices.spec.ts:400` cachait 470 lignes, `supplier-invoice-duplicate.spec.ts:389` quinze) ; G2 écarte maintenant les seules lignes qui commencent, après espaces, par un double oblique, un oblique-étoile ou une étoile (`sansLignesDeCommentaire`) ; sonde « glob puis nombre nu » ; preuve : un `toContainText('1')` posé à `invoices.spec.ts:421` laissait l'ancienne garde verte et rend la nouvelle rouge ; G2 reste verte sur le dépôt ; G1 lit le texte brut, sans `sansCommentaires` : pas le même angle mort. L-2 : six `toHaveCount(0)` négatifs de cinq autres specs, écrits à la fiche, issue à ouvrir par l'orchestrateur. L-3 : texte de fermeture de #1148 complété (apostrophe de groupement non gardée ; `montants-sans-intl` ; `nombreLocal` **non testé**, contrairement à ce que supposait la remarque). L-4 : tâches cochées, sorties de M8 à M10 dites non gardées, M9 décrite telle que jouée. Contrôles : garde 9 tests verts, `npm run check` 0 erreur, `lint-i18n-ownership` PASS. Boucle suivante : passe P2 ciblée (Sonnet), `94-4-review-prompt-p2-ciblee.md`. |
| 2026-12-08 | **Revue de code P2 ciblée (Sonnet, commit `e459a9c00`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, de texte, corrigés : `nombreLocal` est éprouvé par `McpSendDetail.test.ts:155`, contrairement à ce que disait l'entrée précédente ; angle mort de G2 déclaré. Boucle terminée ; gate complet et E2E complet sur idefix à suivre. |
| 2026-12-09 | **Gates verts sur `93481f1a1`, story terminée.** Station : 7513 tests Rust passés, 0 échec, 24 ignorés ; 7103 tests Vitest. E2E complet sur le serveur d'exécution, même tête : 650 passés, 22 ignorés, sept échecs, tous de la KF-029 (#97). |

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (développement, 2026-12-08).

### Journal d'exécution

**Tête de départ** `c22a65d83` (fiche `ready-for-dev`). Aucune des cinq branches de recoupement n'a été relue : les fichiers de la story ne bougent pas dans l'Epic 95 (`homepage-charts.spec.ts:228`, `HomepageCharts.test.ts:274` repérés intacts au développement).

**Commits** (refs d'issues dans chaque message) : gardes ; #1071 ; #1094 ; #1265 et #1589 ; sites Vitest, AutoBackupSection ; sites E2E, D6, D7 ; D7 (deux correctifs) ; T2 (type).

**Gardes d'abord (tâche 1).** G1 rouge sur `AutoBackupSection.test.ts` seul (un fichier) ; G2 rouge sur dix specs E2E et six fichiers Vitest, soit **24 sites** relus par `git grep` sur le commit des gardes (onze E2E, treize Vitest) ; G-NAME vert, puis rouge à `NAME_MAX = 71` (M5). Plancher de G-NAME : une occurrence renommée rend la garde rouge (`toBeGreaterThanOrEqual(1)`). Sondes : G1 voit les neuf formes d'essai et ne voit ni `String.fromCharCode(0x202f)` ni U+00A0 ; G2 voit le nombre nu, la forme à option et la chaîne en `toContain`, et ne voit ni `/\b70\b/` ni `'1000'`.

**Mutations (rouge vu ; production restaurée par `git checkout` puis `touch`, arbre vérifié propre, `git status --porcelain` vide, après chacune).**

| # | Résultat |
|---|---|
| M1 | `npm run check` : 5 erreurs, dont « Unused '@ts-expect-error' directive » (`format.test.ts`). Test de type rouge d'abord (1 erreur), vert avec l'union (0). |
| M2 | rouge : T1 et trois tests AC-6 (rouge partagé, dit). |
| M3 | rouge : T2 et trois tests existants du bloc des échecs (rouge partagé, dit). |
| M4 | G1 rouge sur `AutoBackupSection.test.ts`, pour le glyphe littéral **et** pour `\u202f`. |
| M5 | G-NAME rouge (`fichier: settings/+page.svelte, valeur: 71`). |
| M6 | cinq rouges : les quatre locales de D5 et le test allemand « dans une phrase ». L'ancien test n'a pas été rejoué. |
| M17 | trois rouges (fr, it, en de D5). |
| M11 | quatre rouges : le test de `$effect` (cible) et trois autres tests de `load()` du fichier (« lecture réussie : le nom, rogné », « set("A") puis load() en vol », « load() rejoué remplace le nom »). |
| M7 | spec `invoice-validation-pdf` : 1 échec. |
| M8 (import statique de `svelte-sonner`, `toast.error` dans le `catch`) | **survivait** à la première version de D7 (voir écart ci-dessous) ; après correction, **rouge trois fois sur trois**. |
| M9 | rouge trois fois sur trois (`window.location.assign('/login')` dans le `catch`), avant et après la correction de D7. |
| M10 | rouge (`watchTabTitle(name ?? '')`), avant et après la correction de D7. |
| M12 | rouge : **4 échecs** (quatre sites E2E de `reminder-selected-count`) sur 11 tests des trois specs. |
| M13 | rouge : `project-reassignment.spec.ts` 1 échec, et `ProjectReassignDialog.test.ts` 1 test. |
| M14 | rouge : `homepage-charts.spec.ts` 1 échec, et `HomepageCharts.test.ts` 1 test. |
| M15 | rouge : `invoices-settle-unknown-outcome.spec.ts` 1 échec. |
| M16 | rouge : un `toContainText('1')` remis dans `reminders.spec.ts` (G2 E2E), un `textContent).toContain('3')` remis dans `AdminBackupPanel.test.ts` (G2 Vitest). |

**Écarts à la fiche et trouvailles.**
- **D7 insuffisant tel qu'écrit.** `waitForLoadState('networkidle')` résout aussitôt sur une SPA (l'état est atteint depuis la page de login) ; et `toHaveCount(0)` **réessaie jusqu'au délai** : un toast d'erreur, qui disparaît après quatre secondes, le satisfait (constaté : `[data-sonner-toast]` à 1 au décompte direct, spec verte). M8 survivait donc (même à trois essais). Correctif simple : après l'événement console du `catch`, deux `requestAnimationFrame`, puis des **décomptes immédiats** (`expect(await …count()).toBe(0)`) pour le nom et le toast. `waitForLoadState` est resté (inoffensif). Le même défaut guette tout autre `toHaveCount(0)` négatif de l'E2E : angle mort inventorié à la revue : six sites, voir *Issue à ouvrir par l'orchestrateur*.
- **`HomepageCharts.test.ts:274`** passait par le **rang** du poste (« 2 » dans la première cellule de la rangée), non par le décompte de comptes : l'assertion était vide ; `Autres (2)` lu dans l'en-tête de ligne la rend sensible (M14).
- **D1** : le refus se calcule après la garde `kind !== 'clear'` (`openingAmountRefusal` ne rend jamais `null` pour un autre genre) ; la variable `refusal` disparaît.
- **T2** : le lot rendu porte `rejected: [{ bankTransactionId: 1, rejectedAt }]` (type `RejectedProposal`), pas `[1]` comme écrit à la fiche (`npm run check` l'a relevé).
- **Valeurs lues au développement** : `ProjectExpensesView` `'340.00'` ; `invoice-amount-settled` `'108.10'` ; texte des compteurs de rappels `'1 sélectionnée(s)'`, `'21 sélectionnée(s)'`.
- Les 2 `test.skip` de `contacts.spec.ts:145-146` préexistent.

**Contrôles.** `npm run check` : 0 erreur, 30 avertissements (ceux de la tête). `npm run lint-i18n-ownership` : PASS. `npm run test:unit` : 406 fichiers, 7102 tests verts. `npm run build` : vert. **E2E des douze specs touchées** (backend du worktree, base `kesh_94_4`, montage de `docs/testing.md`, `--workers=1`) : 59 passés, 2 sautés (d'origine), deux fois (avant les mutations, et sur le build propre final). Pas de gate complet ni d'E2E complet (l'orchestrateur). Grep du symptôme : les quatre greps de la fiche rendent ce qu'elle attend (seul `bank-csv-import.spec.ts:505` en commentaire ; aucun `payload === undefined` ; `NAME_MAX =` à `settings/+page.svelte` seul ; U+202F et U+2009 : seuls les deux JSON `opening-amount-cases.json:61,79`, angle mort déclaré). Manuel : `facturation.tex:366`, `carnet-d-adresses.tex:16` et les PDF `user-manual.pdf`, `admin-manual.pdf` disent 70 caractères, comme `NAME_MAX` ; rien à écrire.

### À écrire à la fermeture

- **#1089** : fermée avec la preuve de Q1 (décision de Guy du 2026-12-08) : « Cas de jsdom seulement : au navigateur, les cases sont inatteignables à la souris et au clavier tant que la modale est ouverte (`reconciliation-already-booked-reject.spec.ts`, piège de focus de bits-ui) ; cas rare qui ne fausse ni les comptes ni les données (décision du 2026-12-04). »
- **#1094** : « T1 (double clic sur *Rejeter quand même* : un seul rejet) et T2 (lot partiel après confirmation : compteur et ligne refusée nommée sans son code) ajoutés à `ReconciliationProposals.test.ts` ; mutations rouges. *Échap pendant l'envoi* est abandonné : `confirmGesture` ferme le dialogue avant le départ du lot et `onReject` réécrit le bilan après l'`await`, Échap n'a plus rien à défaire. »
- **#1244** : « Garde G-NAME (`gardes-assertions.test.ts`) : `NAME_MAX` de l'écran des paramètres égale celui de `kesh-qrbill`, plancher d'une occurrence, rouge à 71. Partie U+0085 non codée (cas rare, aucun effet sur les comptes) : la différence `trim()` / `str::trim` est portée par #992 ; deux `maxlength={70}` de `ContactPersonsManager.svelte` laissés. »
- **#1148** : « Garde G1 : aucun test ne fige U+202F ou U+2009, littéral ou échappé ; `AutoBackupSection.test.ts` dit un blanc (`\s`). Non gardés, déclarés : U+00A0, un glyphe formé par code, les fichiers JSON de saisie, les dates figées au glyphe près (`format-instant`, `backup-format`, `mcp-sends-format`, `audit-log-page`, `exchange-rates-grid`) ; l'apostrophe de groupement (U+2019) des montants n'est pas gardée par G1 (les montants ne passent plus par `Intl`, garde `montants-sans-intl.test.ts`, et `formatChfBalance`/`formatChfExact` ont leurs tests de forme littérale) ; `nombreLocal` (`mcp-sends-format.ts`, exemption nommée de `montants-sans-intl`, un nombre d'octets rendu par `Intl.NumberFormat`) n'est éprouvé que par le rendu du compteur (`McpSendDetail.test.ts:155`, motif `24\D576`), sans test unitaire propre ni forme figée du séparateur. »
- **#1144** : « `AutoBackupSection.test.ts` ne fige plus l'espace fine d'`Intl` (motif `\s`), garde G1. »
- **#1071** : « `OpeningAmountReading` en union discriminée ; deux tests de `payload` retirés de la page ; sonde `@ts-expect-error` dans `format.test.ts`. »
- **#1265** : « libellés exacts des quatre locales (`it.each`) ; rouge à la mise en capitales et au retrait de `!inSentence`. »
- **#1589** : « le test du `$effect` garde la promesse de `load()`, l'attend et affirme le nom final. »
- **#1496** : « le cas (a) lit le statut à l'écran (`Brouillon`, pas `Validée`, bouton de validation présent) ; rouge si le statut du brouillon se lit `Validée`. »
- **#1588** : « attente du `catch` du store, deux images, décomptes immédiats ; M8 (toast), M9 (redirection), M10 (titre) rouges. `toHaveCount(0)` négatif réessaie jusqu'au délai : un toast qui disparaît le satisfait. »
- **#1781, #1792, #1793** : « onze sites E2E (dont `contacts.spec.ts:285`) et quatorze sites Vitest corrigés ; garde G2 sur les deux formes ; angles morts : `String(n)`, gabarit, attribut, `textContent?.`, assertion négative (`TrialBalanceView.test.ts:247`). Aucune issue neuve. »

### Issue à ouvrir par l'orchestrateur (revue P1, L-2)

Six `toHaveCount(0)` sur `[data-sonner-toast]` (assertion négative qui réessaie jusqu'au délai : un toast de quatre secondes la satisfait) dans cinq specs non touchées par la story : `date-filtre-frappe.spec.ts:110` et `:120`, `fx-entries.spec.ts:574`, `invoice-create-unknown-outcome.spec.ts:112`, `journal-entry-unknown-outcome.spec.ts:125`, `supplier-invoice-unknown-outcome.spec.ts:315`. Non corrigés ici (autres specs, autres modules) : **issue à ouvrir par l'orchestrateur** (dette de test, priorité P3 ou P4).

### Sorties des mutations M8 à M10

Les sorties de M8, M9 et M10 n'ont **pas été gardées** dans `kesh-gate-logs/s94-4/` : elles ont été lues à la console de l'agent (`mutate.py M8 3`, `M9 3`, `M10 1`, résultats « 1 failed » par essai, trois fois sur trois pour M8 et M9) ; seules `m14.out`, `final.log`, `gates.log` et `e2e-1.log` sont conservées. Non rejouées (montage backend, base et trois reconstructions du frontend : plus d'un quart d'heure).

### Completion Notes List

- Tout le code de production touché : `format.ts` (type), `bank-accounts/+page.svelte` (deux gardes de `payload`). Aucun changement de comportement, aucune clé i18n, aucune capture (aucun contrôle visible).
- Angles morts assumés (voir plus haut) : JSON de saisie en G1, assertion négative en G2.
- Reste ouvert pour la revue : l'inventaire des `toHaveCount(0)` négatifs de l'E2E qui pourraient réessayer jusqu'à la disparition d'un toast (non traité : hors périmètre, à décider).

### File List

`frontend/src/lib/features/bank-accounts/{format.ts,format.test.ts}`, `frontend/src/routes/(app)/bank-accounts/+page.svelte` ; `frontend/src/lib/features/reconciliation/{ReconciliationProposals.test.ts,gap-label.test.ts}`, `frontend/src/lib/app/stores/company-identity.svelte.test.ts`, `frontend/src/lib/features/admin-backup/{AutoBackupSection.test.ts,AdminBackupPanel.test.ts}`, `frontend/src/lib/features/admin-restore/AdminRestorePanel.test.ts`, `frontend/src/lib/features/homepage/HomepageCharts.test.ts`, `frontend/src/lib/features/projects/ProjectReassignDialog.test.ts`, `frontend/src/lib/features/reports/ProjectExpensesView.test.ts`, `frontend/src/lib/components/invoices/InvoiceForm.test.ts`, `frontend/src/lib/shared/gardes-assertions.test.ts` (neuf) ; douze specs de `frontend/tests/e2e/` (`invoice-validation-pdf`, `company-name-header`, `reminders`, `dunning-roundtrip`, `reminder-batch-refus-pdf`, `project-reassignment`, `homepage-charts`, `invoices-settle-unknown-outcome`, `company-address`, `company-name`, `onboarding-motif`, `contacts`) ; cette fiche, `94-4-review-prompt-p1.md` et `sprint-status.yaml`. Vingt-six fichiers de `frontend/` modifiés ou créés.
