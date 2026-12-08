# Story 94-8 : exercice en double

Status: drafted

*Fiche rédigée le 2026-12-08 (Sonnet 5.5), workflow `bmad-create-story`, sur `epic/94-nettoyage-issues-simples` à `cb1fed9eb` (`origin/main` à `94e3c5b51`, v0.25.1, sans écart sur les fichiers cités). Étape 0 faite : les deux issues relues (`gh issue view`, lecture seule), leur symptôme retrouvé au code de la branche et de `origin/main`, le relevé des sites **recompté** (il dépasse celui de la 94-1 : voir ci-dessous). Rien n'a été compilé ni exécuté pour cette fiche : aucun test ci-dessous n'a encore été vu rouge. Story d'un **epic de nettoyage** (§ *Cadence*) : textes seulement, **aucune migration, aucun changement de contrat de l'API, aucune règle métier changée**. Issues : #1864 (reçue de la 94-1, D7) et #1928 (passée de la 94-1 à la 94-8, 94-1 D11).*

## Story

En tant qu'utilisateur francophone de Kesh,
je veux que les messages qui nomment un exercice ne redisent pas le mot (« l'exercice Exercice 2026 »), et que les tableaux de lignes d'une facture titrent leur dernière colonne « Total HT » dans ma langue,
afin que les textes restent justes quel que soit le nom donné à l'exercice, et que « Total » ne désigne plus un montant hors taxe sous un pied qui dit « Total HT ».

## Ce qui se lit au code (`cb1fed9eb`, identique à `origin/main` sur ces fichiers)

Les deux issues sont **encore vraies** : aucune n'est à fermer avec preuve. Aucune ne cache un défaut de comportement, une règle métier, une migration ou un changement d'API. **L'Epic 90 est dans `main`** (publié dans la v0.25.0 par squash : `epic-90: done` au `sprint-status.yaml`, `invoice-form-total-ht` présent dans `origin/main` depuis `23537470a`) : la condition de la 94-1 (D11) est levée, #1928 se traite ici, sans attente.

**#1864 — le défaut.** `nom_par_defaut` (`crates/kesh-core/src/accounting/exercice.rs:33`) écrit « Exercice AAAA » ou « Exercice AAAA/AAAA », en français, dans toutes les langues ; la démonstration (`kesh-seed/src/lib.rs:299`) et le premier exercice de l'assistant (`frontend/src/lib/features/fiscal-years/fiscal-years.helpers.ts:54`) font de même. Les messages écrits « l'exercice « { $name } » » redoublent donc le mot dans le cas **courant**. Les clés de l'écran des Rapports sont déjà corrigées (74-6, 74-5) : `reports-account-info-opening-named` = « Solde d'ouverture de « { $name } » » et `reports-nav-heading-part-named` = « … (partie de « { $name } ») » **nomment l'exercice sans redire le mot** ; c'est le précédent que cette fiche étend.

**Recomptage des sites** (le relevé de la 94-1 : « une trentaine de clés, neuf replis Rust, trois assertions Rust, le manuel » est **faux par défaut** : les replis du frontend et les tests Vitest et Playwright n'y figuraient pas). Les sites où le mot touche le nom (« l'exercice « X » », « exercice { $x } ») :

| Famille | Sites | Lignes (`cb1fed9eb`) |
|---|---|---|
| Catalogue `fr-CH/messages.ftl`, mot collé au nom | **23 clés** : `error-number-format-unrenderable-{too-long,brace,duplicate}`, `journal-entries-reverse-next-year-dialog-body`, `error-later-fiscal-year-closed`, `reconciliation-cancel-confirm-{entry,invoice,supplier-invoice,group,group-supplier}`, `fiscal-year-out-of-order-warning`, `fiscal-year-{close,reopen}-confirmation-body`, `fiscal-year-reopen-blocked-later-closed`, `fiscal-year-close-blocked-earlier-open`, `fiscal-years-checks-k1-attention`, `error-fiscal-year-close-earlier-open`, `error-next-fiscal-year-missing`, `error-fiscal-year-create-later-{closed,mono-currency}`, `opening-balances-{intro,complete-date-opening,complete-date-today}` | `:393-395, :497, :507, :1016-1018, :1143, :1155, :1163, :1167-1168, :1183, :1286, :1288, :1290-1291, :1374, :1414-1415, :1939-1940` |
| Catalogue, mot séparé du nom par un qualificatif (« l'exercice suivant, « X » ») | `journal-entries-reverse-next-year-reason-closed`, `error-next-fiscal-year-closed`, `reconciliation-failed-later-fiscal-year-closed`, `supplier-invoices-unvalidate-blocked-later-fiscal-year-closed-named`, `opening-balances-locked-first-year-closed`, `exchange-rates-kinds-{apply-next,next-not-applied}`, `projects-reassign-warning-fiscal-years` | `:501, :1289, :1773, :3497, :1388, :4510, :4512, :4647` : **inchangés** (D1) |
| Catalogue, nom sans guillemets | `journal-entries-modify-blocked-later-fiscal-year-closed` (« L'exercice postérieur { $name } est clôturé ») | `:506` : guillemets ajoutés (D1) |
| Catalogue, plusieurs noms | `reports-nav-heading-several` (« (exercices { $fiscalYears }) » : noms saisis ou années) | `:4791` (D2) |
| Replis Rust (`crates/kesh-api/src/errors.rs`, tenus par G9 `les_replis_rust_suivent_le_catalogue`, `textes_coherents.rs:837`) | 8 collés : `:2177, :2683, :2690, :2697, :3107, :6139, :6395, :6487` ; 1 à qualificatif (`:6510`, inchangé) | |
| Replis du frontend (texte de secours de `i18nMsg`) | `routes/(app)/journal-entries/[id]/+page.svelte:841` ; `routes/(app)/settings/fiscal-years/+page.svelte:462, :547, :570, :760, :859` ; `routes/(app)/settings/opening-balances/+page.svelte:735, :744, :891` ; `features/reconciliation/CancelReconciliationDialog.svelte:206, :215, :234, :240, :246` ; `features/fiscal-years/FiscalYearChecks.svelte:211` ; `features/reports/ReportPeriodHeading.svelte:42` ; `features/journal-entries/blocker-messages.ts:96` (nom sans guillemets) | 15 collés, un sans guillemets (`blocker-messages.ts`), un « plusieurs » (`ReportPeriodHeading`) : 17 |
| Tests Rust qui citent le texte | `fiscal_years_e2e.rs:2303, :2340, :2413` ; `journal_entry_reversal_e2e.rs:3869` (`:3888` : qualificatif, inchangé) | |
| Tests Vitest | `fiscal-years-page.test.ts:334, :371, :412` ; `journal-entry-page.test.ts:389` ; `JournalEntryForm.create.test.ts:75` ; `invoice-validate-page.test.ts:164` ; `CancelReconciliationDialog.test.ts:137, :176, :198` ; `ReportPeriodHeading.test.ts` (mutation citée, `:46`) | à relire un par un : un test qui **simule** le message du serveur ne change pas, un test qui lit le repli ou le catalogue change |
| Tests Playwright | `fiscal-year-closing-journey.spec.ts:271` ; `reconciliation-cancel.spec.ts:200, :393` ; `reconciliation-link.spec.ts:227` | |
| Manuel | `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex:337` (la confirmation de la contre-passation, citée mot pour mot ; retrouvée au PDF aplati de `user-manual.pdf`, **une** occurrence ; **aucune** au manuel d'administration) | |

*Non touchés, vérifiés* : `kesh-db/src/errors.rs:1493-1805` (`#[error("Exercice postérieur {fiscal_year_name} clôturé …")]` : texte de journal, converti en message du catalogue par `kesh-api` ; à relire à l'étape 0), les catalogues `de-CH`, `it-CH`, `en-CH` (ils écrivent « Geschäftsjahr „Exercice 2026“ » : le mot n'est pas redoublé ; le nom, lui, reste en français : voir *Angles morts*), la clé `reports-nav-heading-fy` (« Exercice { $years } » reçoit les années, pas le nom).

**#1928 — le défaut.** Sur `origin/main`, `InvoiceForm.svelte:1195-1208` écrit **cinq** en-têtes en français en dur (Description, Quantité, Prix unitaire, TVA %, Total) et `invoices/[id]/+page.svelte:1609-1621` **six** (les mêmes plus « Compte de produit »), sous deux commentaires (« AC6-bis », « AC11 ») qui **interdisent** d'en traduire une seule « hors périmètre ». La colonne « Total » porte le montant **HT** de la ligne (`lineTotal`, `l.lineTotal`) ; le pied du formulaire dit « Total HT » (`InvoiceForm.svelte:1364`, `invoice-form-total-ht`), celui de la fiche « Total » ou « Total TTC » (`:1698-1708`). Le chemin de l'issue (`features/…`) est faux : `lib/components/invoices/`.

## Décisions

- **D1 — #1864 : le mot « exercice » ne se colle plus au nom ; le qualificatif suffit à les séparer.** *Règle proposée à Guy (question Q1, avec sa variante).* Le nom d'un exercice se cite **seul** entre guillemets, quand le mot le précédait directement ; un qualificatif entre le mot et le nom (« l'exercice **suivant**, « X » », « le **premier** exercice « X » ») ne redouble pas assez pour qu'on y touche. Précédent : `reports-account-info-opening-named`, `reports-nav-heading-part-named`. Formes d'arrivée, par famille (le **tableau avant/après** des 23 clés est écrit à l'étape 0, avant toute modification, et reste au Dev Agent Record) :
  - « dans l'exercice « X » » → « dans « X » » (`:393, :395, :497, :1016-1018, :1415, :1939-1940`) ; « premier jour de l'exercice « X » » → « premier jour de « X » » (`:1374, :1414`) ;
  - « clôturer / rouvrir l'exercice « X » », « Clôturez / Rouvrez d'abord l'exercice « X » » → le verbe suivi de « X » seul (`:1155, :1163, :1167, :1168, :1286`) ;
  - « L'exercice « X », plus ancien / postérieur, est … » → « « X », plus ancien, est … » (`:507, :1183, :1290, :1291`), le qualificatif restant après le nom ; « Aucun exercice ne suit l'exercice « X » » → « Aucun exercice ne suit « X » » (`:1288`) ; `:1143` : « « X » est ouvert alors qu'un exercice postérieur, « Y », est clôturé » (le second, qualifié, ne bouge pas) ;
  - « Le nom de l'exercice « X » contient une accolade » → « Le nom « X » de l'exercice contient une accolade » (`:394`) ;
  - `:506` (sans guillemets) : « L'exercice postérieur « { $name } » est clôturé » (même famille que `:3497`).
  Les replis Rust, les replis du frontend, les tests et le manuel suivent **à l'identique** du catalogue (G9 l'exige pour Rust ; au frontend, la garde de repli par préfixe ne couvre pas tout : le grep du symptôme, D4, couvre le reste).
- **D2 — `reports-nav-heading-several`.** « (exercices { $fiscalYears }) » reçoit des **années** pour un nom par défaut et des **noms saisis** sinon (`libellesExercices`, `fiscal-year-menu.ts:57`) : « exercices Exercice CI 2020-2030 et 2027 » redouble pour un nom saisi. Forme proposée, la plus simple : **« (sur les exercices : { $fiscalYears }) »** (le deux-points sépare le mot de la liste). Texte de secours de `ReportPeriodHeading.svelte:42` et test `ReportPeriodHeading.test.ts` suivent. Q1 couvre aussi ce point.
- **D3 — #1928 : toutes les en-têtes en i18n, avec les clés de la famille `invoice-line-*` qui existent déjà.** *Corrige D11 de la 94-1*, écrite avant d'avoir vu que le catalogue porte déjà `invoice-line-description`, `invoice-line-quantity` (« Quantité »), `invoice-line-unit-price`, `invoice-line-vat-rate` (`fr-CH:690-693`, quatre locales, **aucun appelant** : `grep -rn "invoice-line-quantity" frontend/src crates/*/src` ne rend que les `data-testid` d'une page et le catalogue). Ce sont les clés **du domaine** : elles évitent la réutilisation inter-domaines des clés d'avoir de D11 **et le changement visible « Quantité » → « Qté »** (le manuel écrit « Quantité » : `grep -n "Quantité" docs/manual/fr/…` et PDF aplati). Clés employées : `invoice-line-description`, `invoice-line-quantity`, `invoice-line-unit-price`, `invoice-line-vat-rate`, `invoice-line-col-revenue-account` (déjà au formulaire ; reprise à la fiche) et **`invoice-form-total-ht`** (« Total HT », quatre locales, déjà au pied du formulaire) pour la colonne « Total ». **Aucune clé neuve, aucune traduction à écrire.** `invoice-line-total` (« Total », orpheline aussi) reste en l'état, notée aux angles morts. *Question Q2 : valider « Quantité » plutôt que « Qté ».*
- **D4 — le grep du symptôme est une garde.** Une garde Rust (`textes_coherents.rs`, à côté de G9) et une garde Vitest lisent le catalogue `fr-CH`, `errors.rs` et les sources du frontend (texte littéral des replis) et refusent le motif « exercice(s) » suivi de `« {` ou de `{ $name|$fiscalYear` (variables d'un nom d'exercice), avec une sonde positive par forme (« l'exercice « { $name } » », « l'exercice { $fiscalYear } »), une sonde négative par forme admise (qualificatif entre le mot et le nom ; « Exercice { $years } » des années) et le **plancher** du nombre de sites lus. **L'ensemble clos des sites qui ne résolvent pas** est écrit au Dev Agent Record : chaque site du motif, soit corrigé, soit admis (qualificatif), soit angle mort nommé ; aucune forme ne se déclare traitée parce qu'elle n'a pas été cherchée (§ *Inventorier les sites NON RÉSOLUS*).
- **D5 — pas de code de production.** Aucune fonction ne remplace le nom d'un exercice par ses années (ce serait un changement de logique dans trois crates et le frontend) : on réécrit les phrases. Les noms saisis par l'utilisateur ne sont jamais modifiés.

## Critères d'acceptation

1. **AC-1 (#1864, catalogue).** Les 23 clés collées prennent la forme de D1, `:506` reçoit ses guillemets, `reports-nav-heading-several` la forme de D2 ; les clés à qualificatif et celles des années ne bougent pas ; aucun message ne rend plus « l'exercice Exercice … » pour un nom par défaut **ni** pour un nom saisi qui commence par « Exercice ».
2. **AC-2 (#1864, replis Rust).** Les huit replis de `errors.rs` égalent le catalogue (G9 vert, sans changement de sa table `NOM`).
3. **AC-3 (#1864, replis du frontend).** Les dix-sept replis de D1 et D2 égalent le catalogue ; `grep -rnE "exercices? « ?\{|exercice \{ ?\$(name|fiscalYear)" frontend/src --include=*.svelte --include=*.ts` ne rend que les formes admises (liste close au compte rendu).
4. **AC-4 (tests).** Les assertions de la dernière ligne du tableau de relevé sont mises à jour **sans** changer ce qu'elles prouvent : un test qui lit un message simulé du serveur est laissé tel quel (déclaré) ; chaque test modifié a été vu rouge sur l'ancien texte.
5. **AC-5 (gardes, D4).** Les deux gardes rougissent sur la mutation « une clé remise à l'ancien texte » et sur chaque sonde positive, sont vertes sur les sondes négatives, et leur plancher est écrit.
6. **AC-6 (#1928).** Les cinq en-têtes du formulaire et les six de la fiche d'une facture sont des appels `i18nMsg` (clés de D3), le repli égal à la valeur `fr-CH` (« Quantité », « Total HT » compris) ; aucune en-tête n'est plus en dur ; les commentaires « AC6-bis » et « AC11 » sont réécrits ; la colonne « Total » des lignes se lit « Total HT » en fr, « Total exkl. MWST » en de, et les valeurs des deux autres locales, quatre locales (vérifiées au catalogue, sans traduction nouvelle) ; `i18n-keys.test.ts` : `sitesTotal` et les décomptes des deux fichiers recomptés (+5 au formulaire, +6 à la fiche, sauf écart constaté) ; Vitest sur les libellés (le test de `InvoiceForm.test.ts:163` garde le pied « Total HT »).
7. **AC-7 (manuel, règle du 2026-12-01).** Tâche 8 : le texte cité au manuel concorde avec le message ; la règle « la colonne des lignes porte le HT » est écrite ; vérification au PDF aplati.
8. **AC-8 (gates).** Voir tâche 9. Le story file n'affirme que ce qui a tourné.

## Tâches

- [ ] **0. Étape 0 et mise en place.** Reprendre `main` dans la branche d'epic (`git log origin/main --oneline` : le dernier commit connu de cette fiche est `94e3c5b51`) ; relire si les Epics 91, 95 (95-2), 96 et 70 sont entrés (recoupements) ; **recompter les sites** par le motif de D4 sur le dépôt entier (catalogues, `errors.rs`, frontend, tests, manuel, `docs/`), **y compris** les `.ts` de `features/` et les `.tex` : toute forme neuve s'ajoute au tableau ; relire `kesh-db/src/errors.rs:1493-1805` (texte de journal : jamais montré à l'utilisateur ?). **Écrire le tableau avant/après** des clés (Dev Agent Record). Brancher `story/94-8-exercice-en-double` avant le premier `Edit`.
- [ ] **1. Tests rouges d'abord (AC-5).** Les deux gardes de D4 avec leurs sondes, **avant** toute réécriture : elles rougissent sur l'état actuel et nomment les sites ; sondes négatives vertes ; plancher.
- [ ] **2. Catalogue `fr-CH` (AC-1).** Les 23 clés, `:506`, `reports-nav-heading-several`, un commit ; les trois autres locales ne changent pas (déclaré).
- [ ] **3. Replis Rust (AC-2).** Les huit replis de `errors.rs` ; tests de `fiscal_years_e2e.rs` et `journal_entry_reversal_e2e.rs` mis à jour (rouge sur l'ancien texte) ; gate ciblé `binary(textes_coherents)`, `binary(fiscal_years_e2e)`, `binary(journal_entry_reversal_e2e)`.
- [ ] **4. Replis du frontend et leurs tests (AC-3, AC-4).** Les fichiers du tableau ; les tests Vitest un à un (qui lit le repli change, qui simule le serveur ne change pas) ; les trois specs Playwright.
- [ ] **5. #1928 (AC-6).** En-têtes du formulaire puis de la fiche, **ensemble** (une issue ne se résout pas par morceaux) ; commentaires réécrits ; `sitesTotal` ; Vitest sur les libellés dans les quatre locales (rendu sous une locale choisie, au moins de-CH).
- [ ] **6. Propagation (grep du symptôme).** Voir D4 ; regreper aussi `exercice Exercice` et `« Exercice` dans `docs/`, `_bmad-output/implementation-artifacts/*.md` récentes (une fiche qui cite le message), `README.md`, `website/` (rien attendu, vérifié).
- [ ] **7. Notes de version.** Dans la fiche seulement.
- [ ] **8. Manuel (AC-7).** Voir la liste ci-dessous.
- [ ] **9. Gates.** Gate complet Rust (`kesh-i18n`, `kesh-api` : exception du `CLAUDE.md` pour un patch de catalogue : gate complet dès qu'un `errors.rs` est touché) ; frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; E2E complet au dernier commit de code ; recette visuelle (Dev Notes).

**Manuel (règles visibles).** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex:337` : la citation de la confirmation devient « La contre-passation de l'écriture n° 42 « Loyer de janvier payé d'avance » sera datée du 01.01.2027, dans « Exercice 2027 ». » (texte exact du catalogue après D1) ; `facturation.tex` (chapitre réécrit, Epic 77 : la règle neuve porte son marqueur `% R###` et sa ligne à `77-1a-inventaire-regles.md`, puis `scripts/langage-clair.py`, `docs/manual/guide-de-redaction.md` § 10) : **une règle** à côté de `:42` : « Dans le tableau des lignes, la dernière colonne, \emph{Total HT}, porte le montant hors taxe de chaque ligne, à la saisie comme sur la fiche. » ; aucune autre règle visible (les messages changent de tournure, non de cause ni de refus) ; vérification au PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, PDF de la v0.25.1, régénéré à la release) : **une** occurrence du message au manuel utilisateur, **zéro** au manuel d'administration. Les `.tex` seulement, **aucun PDF commité**.

## Grep du symptôme (étape 0, 2026-12-08)

- Catalogue : `grep -nE "xercice[^{]{0,25}\{ ?\\$(name|fiscalYear|fiscalYears|open|closed|names)" crates/kesh-i18n/locales/fr-CH/messages.ftl` : 36 lignes, 23 collées (D1), 8 à qualificatif, `:506`, `:4647`, `:4787-4791` (années).
- `errors.rs` : `grep -nE "l[’']exercice « \{" crates/kesh-api/src/errors.rs` : `:2177, :2683, :2690, :2697, :3107, :6139, :6395, :6487`.
- Frontend : `grep -rnE "l[’']exercice « ?[\{\$]" frontend/src --include=*.svelte --include=*.ts` : les sites du tableau (hors tests).
- Manuel : `grep -rnE "xercice[~ ]*«" docs/manual/fr/chapitres` : `ecritures-comptables.tex:337` seul ; PDF aplati de `user-manual.pdf` : une occurrence.
- **Aucune forme neuve attendue**, mais l'étape 0 recompte : le relevé de la 94-1 s'est révélé incomplet une fois.

## Dev Notes

- **Modules de production touchés : sept** (borne de cinq de la règle de splitting **dépassée**, § *Dérogation* ci-dessous) : `kesh-i18n` (catalogue), `kesh-api` (`errors.rs`), et, côté frontend, `routes/(app)/settings/fiscal-years`, `routes/(app)/settings/opening-balances`, `features/reconciliation`, `features/fiscal-years` et `features/journal-entries` (plus la page `journal-entries/[id]`), `components/invoices` et la page `invoices/[id]` (#1928) ; plus des tests, le manuel. Aucun code logique ne change : des textes.
- **Fichiers touchés** : `crates/kesh-i18n/locales/fr-CH/messages.ftl` ; `crates/kesh-api/src/errors.rs`, `crates/kesh-api/tests/{textes_coherents,fiscal_years_e2e,journal_entry_reversal_e2e}.rs` ; les fichiers Svelte et `.ts` du tableau ; `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `frontend/src/lib/shared/i18n-keys.test.ts` ; les tests Vitest et specs Playwright du tableau ; `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables,facturation}.tex` ; `_bmad-output/implementation-artifacts/77-1a-inventaire-regles.md` (ligne de la règle).
- **Recoupements** : **94-5** (même `errors.rs` : #1533 ; même `textes_coherents.rs` : G-gardes) : l'ordre se règle à l'intégration, le second arrivé résout ; **94-3b** et **94-4** (frontend, pages `invoices/[id]`, `settings`) ; **95-2** (Epic 95, ex-90-4, `invoices/[id]`, résolution en second arrivé) ; **Epic 91** (catalogues, `+layout.svelte`) ; **Epic 70 et 89-4** (`InvoiceForm.svelte`) ; **contributeur, Epics 81 à 88** (`journal-entries/[id]`, `JournalEntryForm` : à contrôler au kickoff de chacun, aucun message d'exercice n'est dans leurs fichiers déclarés). Les catalogues sont communs : chaque epic dans son bloc.
- **Gates** (`CLAUDE.md` § *Test Locally First*, rien n'a tourné pour cette fiche) : base remise à zéro avant le gate complet ; `scripts/test-fast.sh` ; `scripts/gate-ci.sh` une fois (G9 et les gardes lisent des sources) ; frontend ; E2E complet au dernier commit de code, les échecs attendus de `docs/testing.md` § *Les échecs attendus* seuls.
- **Recette visuelle** (thème clair, base de démonstration, captures hors dépôt, `kesh-gate-logs/e94/94-8/`, jointes au Dev Agent Record et au prompt de la revue) : *Paramètres → Exercices comptables* : la confirmation de clôture, celle de réouverture, l'avertissement d'ordre, le refus « plus ancien encore ouvert » ; la confirmation de contre-passation d'une écriture ; le refus de contre-passation (exercice suivant clôturé) ; la confirmation d'annulation d'un rapprochement (une capture) ; *Rapports*, une période sur deux exercices ; le formulaire et la fiche d'une facture, **une capture par langue** (fr, de, it, en) du tableau des lignes.
- **Mutation de contrôle** : après `cp`/`mv` d'une mutation, toucher le fichier (cargo garde sinon le binaire muté).

### Dérogation règle de splitting (proposée)

La story touche sept modules de production, au-dessus de la borne de cinq, **et l'epic est à la borne de dix stories** (aucune story de plus). Elle ne crée aucun cycle de dépendances et ne change aucune logique ; #1928 peut sortir seule (tâche 5, distincte). Précédent : dérogation de Guy du 2026-12-05 pour la 94-1 (retouches d'une ligne, sans logique, revue fichier par fichier). **Question Q3** ; à défaut, #1928 sort vers l'epic de nettoyage suivant et la story retombe à cinq modules.

### Angles morts assumés (les cas rares s'écrivent)

- Le **nom** d'un exercice reste en français dans les trois autres langues (« Geschäftsjahr „Exercice 2026“ ») : un défaut de traduction du nom par défaut, **non un redoublement** ; hors de cette fiche (il demanderait un nom par défaut par langue, donc du code).
- Les formes à **qualificatif** (« l'exercice suivant, « Exercice 2027 » ») gardent le mot : elles se lisent sans heurt ; si l'usage montre le contraire, une issue.
- `invoice-line-total` (« Total ») et les autres clés orphelines de la famille `invoice-line-*` ne sont ni retirées ni modifiées ici.
- Un nom d'exercice saisi, sans « Exercice » (« 2026 »), se lit « dans « 2026 » » : correct, plus sec.

### Notes de version (pour le CHANGELOG, assemblé à la release)

*Corrigé* — Les messages qui nomment un exercice (clôture, réouverture, contre-passation, annulation d'un rapprochement, soldes de départ, refus de création d'un exercice) ne disent plus « l'exercice Exercice 2026 » : ils citent le nom seul, « Exercice 2026 », entre guillemets. *Corrigé* — Le tableau des lignes d'une facture, à la saisie comme sur la fiche, titre sa dernière colonne « Total HT » (elle portait « Total » alors qu'elle montre le montant hors taxe) et traduit toutes ses en-têtes dans les quatre langues.

### References

- `_bmad-output/planning-artifacts/epic-94-nettoyage-issues-simples.md` § 94-8 et *Lancement (synchro)*.
- `_bmad-output/implementation-artifacts/94-1-textes-et-presentation.md` (D7, D11 et Change Log), `74-6-solde-dette-epic.md` (D2, D3, D4 : la règle des Rapports et le relevé « à proposer en issue »).
- `CLAUDE.md` : § *Cadence*, § *Toute règle visible s'écrit au manuel*, § *Inventorier les sites NON RÉSOLUS*, § *Les cas rares s'écrivent*, § *Règle de splitting préventif*, § *Recette visuelle*.

## Questions au Project Lead

**État au 2026-12-08** : Q1 et Q3 sont soumises au Project Lead ; la validation attend ses réponses. **Q2 est réglée** : « Quantité », déjà affiché et écrit au manuel, donc sans changement visible.


- **Q1 — la règle de rédaction (D1, D2).** Recommandation : citer le nom **seul** entre guillemets quand le mot le précédait directement, laisser le mot quand un qualificatif s'interpose, comme les écrans de Rapports depuis la 74-6. Variante : écrire « l'exercice **nommé** « X » » partout (le mot reste, la phrase est toujours juste, mais plus lourde sur 23 messages). Et pour la liste de plusieurs exercices : « (sur les exercices : … ) ». Le texte exact de chaque message est au tableau avant/après de l'étape 0 ; veux-tu le relire avant le développement ?
- **Q2 — « Quantité » ou « Qté » (D3).** La 94-1 (D11) avait retenu « Qté », par réutilisation des clés d'avoir. Le catalogue porte déjà des clés de facture, inutilisées, qui disent « Quantité » (aussi celle du manuel). Recommandation : « Quantité », donc aucun changement visible hors « Total HT ».
- **Q3 — dérogation au splitting.** Sept modules de production, tous des textes ; l'epic ne peut plus recevoir de story. Recommandation : accorder la dérogation (précédent 94-1).

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-08 | Fiche rédigée (Sonnet 5.5) : #1864 et #1928 relues au code, **aucune déjà corrigée**, aucune ne sort du lot comme défaut de comportement. **Recomptage** : le relevé de la 94-1 (trente clés, neuf replis Rust, trois assertions Rust, le manuel) omettait les replis du frontend, les tests Vitest et Playwright et la clé « plusieurs exercices » ; la fiche compte 23 clés collées, 8 replis Rust, 17 replis frontend, 5 assertions Rust, une dizaine de tests Vitest, 4 specs Playwright, une citation du manuel. **D3 corrige D11 de la 94-1** (clés `invoice-line-*` existantes, « Quantité » conservée, aucune traduction à écrire). Condition de la 94-1 levée (Epic 90 dans `main`). Dérogation de splitting proposée (Q3). Statut `drafted` ; validation à lancer (prompt P1 versionné à côté). |
| 2026-12-08 | Q2 réglée par l'orchestrateur (« Quantité », texte actuel gardé) ; Q1 et Q3 soumises au Project Lead. |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
