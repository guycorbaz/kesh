# Story 95-5-accueil-graphiques-et-exercice : l'accueil montre les graphiques d'abord, et l'exercice qu'on choisit

Status: drafted

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/95-5-accueil-graphiques-et-exercice`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issues : **#1950** (graphiques avant les tuiles, P3) et **#1951** (choix de l'exercice, P3), milestone v0.26.0. Décisions de Guy du 2026-12-07, lues dans les deux issues (aucun commentaire). Aucune migration.*

## Story

En tant que personne qui ouvre Kesh pour suivre ses comptes, je veux **voir d'abord les deux graphiques de l'accueil, puis les trois tuiles**, et **choisir l'exercice que les graphiques montrent** (le courant par défaut, les clos aussi), pour comparer une année à l'autre sans passer par les rapports, et pour ne plus tomber sur un message « Aucun exercice… » quand l'exercice du jour n'est pas encore créé.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07. **Non** : l'accueil montre les trois tuiles d'abord (`frontend/src/routes/(app)/+page.svelte:108-121`, la grille des tuiles précède `<HomepageCharts>`), et la route `GET /api/v1/reports/homepage-summary` ne prend aucun paramètre (`crates/kesh-api/src/routes/reports.rs:356-364`). Les deux issues sont ouvertes, sans commentaire.

## Ce qui se lit au code

### 1. La règle actuelle de l'exercice affiché

- `generate` (`crates/kesh-report/src/homepage_summary.rs:190-249`) lit `fiscal_years::find_covering_date` (`crates/kesh-db/src/repositories/fiscal_years.rs:939`, exercice qui couvre le jour, **quel que soit son statut**), puis **ne garde que l'exercice ouvert** (`.filter(|fy| fy.status == Open)`, l. 196). Sinon : `state = noOpenFiscalYear`, `fiscalYear = null`, listes vides, montants à zéro (l. 197-208). Le commentaire de `generate` (l. 186-189) en fait une règle : « sans bascule sur un autre exercice (C-e332-15) ».
- La date du jour est celle de Zurich, lue sur l'horloge de la `Lecture` (`services/rapports.rs:1124-1131`, `Lecture::aujourd_hui`, `services/poignees.rs:62` ; #929). **C'est un argument pour tenir la règle de défaut côté serveur** : le front ne doit pas deviner « aujourd'hui » à l'heure du navigateur (garde `lib/shared/utils/local-date-guard.test.ts`).
- Ce que donne la règle actuelle, cas par cas (`crates/kesh-api/tests/homepage_summary_e2e.rs:559-585`, `no_open_year_in_three_cases`) :

| Situation | Réponse actuelle |
|---|---|
| (a) la société n'a aucun exercice | `noOpenFiscalYear` |
| (b) l'exercice du jour est **clos** | `noOpenFiscalYear`, même si l'exercice suivant existe |
| (c) aucun exercice ne couvre le jour (le dernier est fini, ou un trou entre deux exercices) | `noOpenFiscalYear` |
| (d) l'exercice du jour est ouvert | `open` |
| (e) tous les exercices commencent après le jour | `noOpenFiscalYear` |

  Le cas de la nuit du nouvel an sans exercice neuf (`crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1129-1141`) est un cas (c) : le test exige `noOpenFiscalYear`, **sans retomber sur l'exercice précédent**. La décision de Guy du 2026-12-07 le renverse ; ce test se réécrit.
- Le front affiche pour tous ces cas la phrase « Aucun exercice n'est ouvert à la date du jour. » (`HomepageCharts.svelte:26-29`, clé `homepage-charts-no-open-year`, quatre locales : `fr-CH/messages.ftl:4308`, `de-CH:4226`, `en-CH:4232`, `it-CH:4227`), et la spec E2E 7 et 8b l'attendent (`frontend/tests/e2e/homepage-charts.spec.ts:256-266`, `homepage-charts-no-open-year`).

### 2. Une règle de défaut simple et complète (proposition)

Un exercice est **l'exercice en cours** s'il couvre la date du jour ; sinon on prend le plus proche. En une règle, qui ne laisse aucun cas sans exercice tant que la société en a un :

1. l'exercice qui **couvre le jour** (clos ou non : voir Q1) ;
2. sinon le **dernier déjà terminé** (la `end_date` la plus récente, avant le jour) ;
3. sinon (tous commencent après le jour) le **premier à venir** (voir Q2) ;
4. sinon (aucun exercice) : rien.

Au vu du tableau du § 1 : (b) donne l'exercice clos du jour ; (c) donne le dernier terminé (la nuit du nouvel an sans exercice neuf donne donc l'exercice de l'an passé) ; (e) donne le premier à venir ; (a) reste vide. Les exercices d'une société ne se chevauchent pas (`FY_OVERLAP_KEY`, `fiscal_years.rs:214`) : au plus un exercice couvre un jour, la règle est sans ambiguïté.

**Ce qui reste du message « Aucun exercice… »** : seulement le cas (a), la société sans aucun exercice. La phrase, fausse pour les autres cas, se remplace : « Aucun exercice n'est encore créé. » (le renvoi vers *Paramètres > Exercices comptables*, `/settings/fiscal-years`, ne vaut que pour Admin et Comptable ; un Consultation lit la phrase seule). La clé `homepage-charts-no-open-year` se renomme `homepage-charts-no-fiscal-year`, dans les quatre locales, avec son `data-testid`.

Forme du code : une fonction **pure** `default_fiscal_year(&[FiscalYear], today) -> Option<&FiscalYear>` dans `homepage_summary.rs`, alimentée par `fiscal_years::list_by_company` (`fiscal_years.rs:1293`, tous les exercices de la société, `ORDER BY start_date DESC`, borne `MAX_LIST_LIMIT`), testable sans base.

### 3. Les mois et la borne `asOf` pour un exercice passé ou à venir

- `fetch_months` et `fetch_expense_balances` (`homepage_summary.rs:252-330`) bornent par **les dates de l'exercice** (`je.entry_date BETWEEN start AND end`) ; **aucun filtre sur `asOf`**. `asOf` n'est que la date du jour rendue dans la réponse (l. 233) ; le front ne la lit pas (seulement le type, `homepage-summary.api.ts:42`). Pour un exercice passé ou clos, les douze mois (ou autant que l'exercice en couvre, `calendar_months`, l. 336) sont tous ceux de l'exercice ; pour un exercice à venir, les mois sont ceux de l'exercice, à zéro sauf écriture postdatée. `asOf` **reste la date du jour** : il ne devient pas la borne de l'exercice (angle mort assumé, écrit au guide de l'API).
- Les totaux sont la somme des mois (l. 225-226) : `totalRevenues` et `totalExpenses` égalent le compte de résultat **de l'exercice demandé** (invariant C-e332-10, `homepage_summary_e2e.rs::totals_equal_the_income_statement`), vrai pour un exercice clos comme pour un ouvert.

### 4. Le contrat de l'API

- Route : `GET /api/v1/reports/homepage-summary` (`crates/kesh-api/src/lib.rs:1531-1535`, groupe des rapports « tous rôles authentifiés, lecture seule »), handler `homepage_summary` (`routes/reports.rs:356`), service `synthese_accueil` (`services/rapports.rs:1124`, exigence `EXIGENCE_SYNTHESE_ACCUEIL`, rôle `Consultation`, jamais servie au MCP : `portee_mcp: None`). Pas de paramètre aujourd'hui.
- Réponse : `state` ∈ {`open`, `noOpenFiscalYear`}, **toujours en 200** (`docs/api-external.md:316`, paragraphe « La synthèse de l'accueil » : « sans bascule sur un autre exercice »).
- **Les autres rapports** acceptent `fiscalYearId` : valeur ≤ 0 → 400 `VALIDATION_ERROR` (`services/rapports.rs:712-719`) ; exercice inexistant **ou d'une autre société** → 404 `FISCAL_YEAR_NOT_FOUND` (`ReportError::FiscalYearNotFound`, converti en `AppError::ReportFiscalYearNotFound`, `errors.rs:1718-1720` et `5153-5161`), sans distinguer les deux cas (anti-énumération ; lecture par `fiscal_years::find_by_id_in_company`, `fiscal_years.rs:910`). La synthèse suit la même convention.
- **Ajout ou rupture ?** (CLAUDE.md § *Versions de l'API* : un ajout de route, de champ facultatif ou de code d'erreur ne change rien pour le client, `c` ; une rupture, `b` et ⚠️.)
  - Un paramètre facultatif `fiscalYearId` : **ajout**. Sans lui, la réponse reste octet pour octet celle d'aujourd'hui.
  - **Changer la réponse par défaut** (`open` à la place de `noOpenFiscalYear` pour les cas (b), (c), (e)) est une **rupture** : le paragraphe du guide de l'API la décrit comme contrat (« sans bascule sur un autre exercice »), et un client qui en dépend (clé d'API en lecture) verrait changer sa réponse sans avoir rien demandé. Avant la 1.0 elle reste sous `/api/v1/`, mais s'annonce ⚠️ en tête des notes de version, et la release est `b`.
- **La forme qui n'en est pas une (proposée)** : deux ajouts, **aucune réponse existante ne change**.
  1. `fiscalYearId` (entier, facultatif) : rend la synthèse de cet exercice, **quel que soit son statut**. `state` vaut alors `open` dès que l'exercice existe (le mot signifie « une synthèse est rendue » ; le renommer serait une rupture) ; `fiscalYear` porte l'exercice. Absent : comportement actuel, inchangé.
  2. `defaultFiscalYearId` (entier ou `null`, nouveau champ de la réponse, présent dans tous les cas) : l'exercice que la règle du § 2 désigne, à la date de Zurich. `null` seulement sans aucun exercice. Quand `state` vaut `open` sans paramètre, il égale `fiscalYear.id` par construction.
  Le front appelle sans paramètre : si `state` vaut `open`, il affiche ; sinon, si `defaultFiscalYearId` n'est pas `null`, un **second appel** avec ce numéro ; sinon la phrase du cas (a). La règle vit une fois, côté serveur, à l'heure de Zurich.
- **Variante qui rompt (à écarter sauf avis contraire)** : la réponse sans paramètre applique elle-même la règle du § 2. Plus simple (un appel, pas de nouveau champ), mais ⚠️ et `b` ; les tests `no_open_year_in_three_cases` et `ac1_…_sans_exercice_neuf` se réécrivent au lieu de rester. **Question Q4.**
- Valeurs : `fiscalYearId` non entier → 400 (rejet de la requête, comme les autres rapports) ; ≤ 0 → 400 `VALIDATION_ERROR` ; inconnu ou d'une autre société → 404 `FISCAL_YEAR_NOT_FOUND`, **sans aucune donnée de l'autre société** (le test `other_company_never_enters` existe pour les données ; un cas neuf pour l'identifiant).
- **La liste des exercices** : `GET /api/v1/fiscal-years` (`lib.rs:1480-1483`, `routes/fiscal_years.rs:228`, service `exercices::lister`, exigence `Consultation`, **tout rôle authentifié** ; classée « lecture exercices comptables (tout rôle authentifié) »). Les trois rôles Admin, Comptable et Consultation la lisent donc, et lisent la synthèse : le sélecteur est le même pour tous. Elle est triée du plus récent au plus ancien ; `status` vaut `Open` ou `Closed` ; borne défensive `MAX_LIST_LIMIT`. Le client la consomme déjà (`features/fiscal-years/fiscal-years.api.ts:17`, `listFiscalYears`).

### 5. Le front aujourd'hui

- `routes/(app)/+page.svelte` charge cinq sources indépendantes dans `onMount` (l. 92-98) ; `loadCharts` (l. 44-51) appelle `fetchHomepageSummary()` sans paramètre. Les trois tuiles ne reçoivent **aucun paramètre d'exercice** (`fetchJournalEntries({limit: 5})`, `listDueDates({limit: 1})`, `listBankAccounts(false)`) : elles ne dépendent donc déjà pas de l'exercice affiché ; l'exigence de Guy se tient en **ne leur en donnant pas**.
- `HomepageCharts.svelte` (l. 21-39) tient les quatre états `loading` / `error` / `noOpenFiscalYear` / graphiques, et rend `MonthlyBarsCard` et `ExpensePieCard` en deux colonnes (`lg:grid-cols-2`).
- **Les liens des graphiques suivent l'exercice de la réponse, non un état de la page** : les mois par `monthHref(m)` (`homepage-charts.ts:252`, `dateFrom`/`dateTo` bornés par l'API, mois par mois) ; les parts par `ledgerHref(accountId, summary.fiscalYear.startDate, summary.fiscalYear.endDate)` (`ExpensePieCard.svelte:68-70`). Tant que le graphique ne lit que **la réponse affichée**, ses liens la suivent. Le sélecteur ne doit donc jamais fournir lui-même les dates d'un lien.
- Aucune annulation de requête disponible : `api-client.ts` écrase le `signal` de l'appelant (l. 345-350). Précédent pour les réponses tardives : un compteur de séquence (`++listSeq`, `lib/features/open-items/OpenItemsScreen.svelte:140-161`).
- Précédent de défaut d'exercice côté front : `defaultFiscalYearId` (`lib/features/provider/provider-review.ts:40`, « celui qui contient `today`, sinon le plus récent ») : règle **différente** (date du navigateur, plus récent même à venir), à ne pas réutiliser ici.
- Largeur : la page ne descend pas sous 1280 px (`(app)/+layout.svelte:316`) ; `lg:` (1024 px de fenêtre) est le seul point de rupture des grilles (commentaire C-e332-30, `MonthlyBarsCard.svelte`). « Écran étroit » = fenêtre sous 1024 px : les grilles passent sur une colonne, et l'ordre du DOM fait l'ordre de lecture. Mettre les graphiques **avant** les tuiles **dans le DOM** donne l'ordre voulu à toute largeur, et change aussi l'ordre de tabulation (les liens des graphiques précèdent ceux des tuiles).
- Tests existants touchés : `HomepageCharts.test.ts:79-90` (cas `noOpenFiscalYear`), `homepage-page.test.ts` (accueil : les graphiques en erreur n'abattent pas les tuiles), `homepage-charts.spec.ts` (E2E, 7 scénarios + axe).

## Décisions et questions

### Décisions prises (Guy, 2026-12-07)

- **D-a** Graphiques d'abord (revenus et dépenses par mois, répartition des dépenses), puis « Dernières écritures », « Factures ouvertes », « Comptes bancaires » ; l'ordre vaut sur écran étroit (#1950).
- **D-b** **Une seule liste** pour les deux graphiques, **au-dessus** d'eux, avec **tous les exercices, clos compris** (#1951).
- **D-c** Par défaut **toujours l'exercice en cours** ; le choix **n'est pas mémorisé** d'une ouverture à l'autre (#1951).
- **D-d** **Si l'exercice en cours n'est pas encore créé, l'exercice précédent s'affiche**, au lieu du message « Aucun exercice n'est ouvert à la date du jour » (#1951).
- **D-e** Les trois tuiles ne dépendent pas de l'exercice choisi (#1951).
- **D-f** `GET /reports/homepage-summary` reçoit l'exercice en **paramètre facultatif** ; aucune migration (#1951).

### Propositions de l'auteur de la fiche (à valider, non décidées)

- **P-1** La règle de défaut du § 2 (couvrant, sinon dernier terminé, sinon premier à venir), tenue **côté serveur**.
- **P-2** La forme additive de l'API du § 4 (`fiscalYearId`, `defaultFiscalYearId`), qui garde la release en `c`.
- **P-3** Pas de nouveau champ `status` dans `fiscalYear` : le statut vient de la liste des exercices.
- **P-4** Libellé de chaque option : le **nom de l'exercice**, suivi de « (Clôturé) » pour un exercice clos (clé existante `fiscal-year-status-closed`, `fr-CH/messages.ftl:1151`) ; ordre de l'API (plus récent d'abord).
- **P-5** Pendant un changement d'exercice, le sélecteur **reste en place** et garde le focus ; seul le corps des graphiques passe à l'état « chargement » (`aria-busy`).

### Questions à Guy

- **Q1. L'exercice clos qui couvre le jour est-il « l'exercice en cours » ?** Aujourd'hui l'accueil dit « aucun exercice ouvert » dans ce cas. Je propose de montrer cet exercice clos (c'est celui du jour), plutôt que le précédent. Réponse A : le montrer (proposé). Réponse B : afficher l'exercice ouvert le plus récent, ou le précédent.
- **Q2. Si tous les exercices commencent après aujourd'hui** (cas rare : on vient de créer l'exercice de l'an prochain et rien d'autre), faut-il montrer le premier à venir (proposé, le défaut reste complet) ou la phrase « Aucun exercice… » ? Le cas ne fausse aucun chiffre : si Guy préfère, il s'écrit au manuel et ne se code pas.
- **Q3. Faut-il dire pourquoi l'exercice affiché n'est pas celui d'aujourd'hui** (une ligne sous la liste : « L'exercice en cours n'est pas encore créé : l'exercice précédent est affiché. ») ? Sans elle, le nom de l'exercice dans la liste suffit à le voir ; avec elle, un contrôle visible de plus (quatre langues, manuel). Proposé : **oui**, une ligne discrète, car sinon on croit voir l'année en cours.
- **Q4. Forme de l'API** : l'ajout seul (proposé : le front fait un second appel quand le défaut n'est pas celui du jour, l'API ne rompt rien, la release reste `c`) ou la réponse par défaut qui change tout de suite (un appel, plus simple, mais ⚠️ en tête des notes et `b`) ? Question de coût pour les clients de l'API ; le Project Lead tranche.

## Critères d'acceptation (proposés, sous réserve des réponses)

**Ordre et liste (frontend)**
1. **AC1** Sur l'accueil, dans l'ordre du DOM : le titre, la liste des exercices, les deux graphiques, puis « Dernières écritures », « Factures ouvertes », « Comptes bancaires ». Vérifié par la position relative des éléments (`compareDocumentPosition`) en Vitest, et à trois largeurs en E2E (1440, 1280, 900 px).
2. **AC2** Une seule liste, au-dessus des deux graphiques, valable pour les deux ; elle propose **tous les exercices de la société**, clos compris, du plus récent au plus ancien ; elle est libellée (`<label>` associé) et se manœuvre au clavier.
3. **AC3** À l'ouverture, la liste porte l'exercice **du défaut** du § 2 ; elle **n'est écrite nulle part** (ni `localStorage`, ni `sessionStorage`, ni adresse) : on choisit un exercice, on recharge la page, le défaut revient.
4. **AC4** Choisir un exercice remplace **les deux** graphiques : titre, barres, totaux, anneau, tableaux, liens. Les trois tuiles ne bougent pas et **n'émettent aucune requête** pendant ce changement (test Vitest : les trois fonctions de chargement ne sont appelées qu'à l'ouverture).
5. **AC5** Les liens des graphiques suivent l'exercice **affiché** : pour un exercice choisi, un mois ouvre `/journal-entries?dateFrom=…&dateTo=…` dans les bornes de ce mois de cet exercice ; une part ouvre le grand livre du compte de **cet** exercice (`startDate`, `endDate` de la réponse). Vérifié en E2E sur un exercice clos choisi.
6. **AC6** **Réponses tardives** : si on change deux fois d'exercice, seule la dernière réponse s'affiche, quel que soit l'ordre d'arrivée ; une réponse tardive d'un exercice abandonné n'écrase ni les graphiques ni la liste (test Vitest, compteur de séquence, avec deux promesses résolues dans l'ordre inverse).
7. **AC7** États : chargement (liste en place, focus gardé, `aria-busy` sur les graphiques) ; échec de la synthèse choisie (« Graphiques indisponibles pour le moment. », liste en place pour en choisir un autre) ; échec de la liste des exercices (les graphiques du défaut s'affichent, la liste manque et le dit : « La liste des exercices est indisponible. ») ; société sans aucun exercice (« Aucun exercice n'est encore créé. », pas de liste).
8. **AC8** Les trois rôles (Admin, Comptable, Consultation) voient la même liste et les mêmes graphiques (E2E avec un Consultation).
9. **AC9** (Q3) Quand l'exercice affiché n'est pas celui qui couvre le jour, une ligne le dit ; elle disparaît quand on choisit un autre exercice, et revient si on revient au défaut.

**API (backend)**
10. **AC10** `default_fiscal_year` : exercice couvrant (ouvert ou clos) ; sinon le dernier terminé ; sinon le premier à venir ; sinon `None` ; un trou entre deux exercices donne le précédent ; ordre indifférent de la liste d'entrée (tests unitaires purs, un par cas).
11. **AC11** `GET …/homepage-summary?fiscalYearId=N` rend la synthèse de l'exercice N, **clos comme ouvert, passé comme à venir** : `state` `open`, `fiscalYear` = N, mois = ceux de N, `totalRevenues` et `totalExpenses` égaux à ceux de `GET /reports/income-statement` pour N (cas d'un exercice clos et d'un exercice passé).
12. **AC12** Sans paramètre, la réponse est **inchangée** (`no_open_year_in_three_cases`, `ac1_…` restent verts à la lettre), plus le champ `defaultFiscalYearId` : l'id du défaut, ou `null` sans exercice ; égal à `fiscalYear.id` quand `state` vaut `open`.
13. **AC13** `fiscalYearId` : `0` ou négatif → 400 `VALIDATION_ERROR` ; non entier → 400 ; inexistant → 404 `FISCAL_YEAR_NOT_FOUND` ; **exercice d'une autre société → le même 404**, sans donnée de cette société ; aucun de ces refus n'écrit une ligne.
14. **AC14** Tout rôle authentifié lit avec ou sans `fiscalYearId` ; sans jeton : 401 ; la route reste hors MCP (`portee_mcp: None`) ; la lecture n'écrit aucune ligne ni trace d'audit.

**Manuel et documentation**
15. **AC15** Le chapitre *Tableau de bord* du manuel utilisateur dit chaque règle visible : l'ordre ; la liste et ce qu'elle propose (clos compris, du plus récent au plus ancien) ; **le défaut et ses quatre cas** ; que le choix n'est pas retenu ; que les tuiles n'en dépendent pas ; que les liens suivent l'exercice affiché ; la phrase du cas « aucun exercice » ; ce qui se passe si la liste ne charge pas ; **que `asOf` n'est pas une borne** (côté guide de l'API seulement). La phrase fausse du manuel (`tableau-de-bord.tex:31-34`, « sans montrer un autre exercice à la place ») est retirée dans cette story.
16. **AC16** Guide de l'API (`docs/api-external.md:316`) : paramètre `fiscalYearId`, champ `defaultFiscalYearId`, erreurs, sens de `state` avec paramètre, rôles, `asOf`.

## Tâches

**T1. Tests rouges d'abord** (un commit « test rouge » avant tout correctif)
- [ ] `kesh-report` : tests purs de `default_fiscal_year` (AC10), cas (a) à (e), trou entre deux exercices, liste désordonnée.
- [ ] `crates/kesh-api/tests/homepage_summary_e2e.rs` : `fiscalYearId` d'un exercice clos, passé, à venir (AC11) avec recoupement du compte de résultat ; refus 400/404/autre société (AC13) ; `defaultFiscalYearId` dans les cinq cas (AC12) ; rôles et clé d'API (AC14). Contrôle positif : chaque test de refus a son jumeau qui réussit.
- [ ] `jour_suisse_nuit_e2e.rs` : le cas « sans exercice neuf » garde `noOpenFiscalYear` et gagne l'assertion `defaultFiscalYearId` = l'exercice de l'an passé.
- [ ] Vitest : `HomepageCharts.test.ts` (liste, états AC7), `homepage-page.test.ts` (ordre AC1, tuiles sans requête AC4, réponses tardives AC6, non-mémorisation AC3).
- [ ] E2E Playwright (`homepage-charts.spec.ts`, nouveau fichier si la spec dépasse) : exercice précédent par défaut ; exercice clos choisi ; liens qui suivent (AC5) ; rechargement qui revient au défaut ; Consultation ; ordre à trois largeurs ; spec 7 et 8b adaptées au nouveau message (testid renommé).

**T2. Backend**
- [ ] `default_fiscal_year` pure ; `generate` gagne un paramètre `Option<i64>` (exercice demandé) ; lecture par `find_by_id_in_company` (`FiscalYearNotFound` si `None`) ; `defaultFiscalYearId` calculé sur `list_by_company`.
- [ ] `routes/reports.rs` : struct `Query` (`fiscalYearId`, camelCase) ; `services/rapports.rs` : `validate_fiscal_year_id` réutilisé ; la garde `ac10_vii_le_bon_usage_a_chaque_handler` et le préfixe du handler restent respectés.
- [ ] Mettre à jour le commentaire de tête de `homepage_summary.rs` et celui de `generate` (la règle « sans bascule » devient « sans paramètre, inchangée »).

**T3. Frontend**
- [ ] `homepage-summary.api.ts` : `fetchHomepageSummary(fiscalYearId?)`, champ `defaultFiscalYearId`.
- [ ] `+page.svelte` : l'ordre (AC1), le chargement en deux temps (appel sans paramètre, puis second appel si besoin), la liste des exercices en parallèle, le compteur de séquence (AC6).
- [ ] Sélecteur neuf (`features/homepage/FiscalYearPicker.svelte`, JSDoc) : `<select>` natif étiqueté, libellés de P-4.
- [ ] `HomepageCharts.svelte` : états de l'AC7, ligne de l'AC9 si Q3 = oui.

**T4. Textes dans les quatre langues** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc de l'epic) : étiquette de la liste ; « (Clôturé) » (clé existante réutilisée) ; liste indisponible ; « Aucun exercice n'est encore créé. » ; ligne de Q3. Renommage de `homepage-charts-no-open-year` en `homepage-charts-no-fiscal-year`, **repli Svelte compris**, et `npm run lint-i18n-ownership`. Grep du symptôme avant la passe : `no-open-year`, `homepage-charts-no-open`, `ouvert à la date du jour` sur tout le dépôt (code, tests, quatre locales, manuels).

**T5. Manuel et guide de l'API** : AC15 et AC16 ; le chapitre `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` (sections *Quel exercice*, *Vers le détail*, intro) ; DE, IT et EN viendront plus tard. Le PDF n'est pas commité dans la branche (règle des fichiers communs).

**T6. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration), jointes au Dev Agent Record et au prompt de la revue : accueil nominal (graphiques puis tuiles) ; liste ouverte ; exercice clos choisi ; exercice précédent par défaut (sans exercice en cours) avec sa ligne ; société sans exercice ; liste indisponible ; chargement ; fenêtre sous 1024 px. `website/img/vitrine/accueil-graphiques.png` et le README se reprennent, l'écran montré changeant (données de démonstration inventées seulement).

**T7. Notes de version** (ci-dessous) ; **Dev Agent Record** ; gates : ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Tableau de bord** : les deux graphiques s'affichent désormais avant les trois tuiles ; une liste unique, au-dessus des graphiques, permet de choisir l'exercice (clos compris). Par défaut, l'exercice en cours ; s'il n'est pas encore créé, l'exercice précédent ; le choix n'est pas retenu d'une ouverture à l'autre. Les tuiles ne dépendent pas du choix.
- **API** (ajout, sans rupture) : `GET /api/v1/reports/homepage-summary` accepte `fiscalYearId` (facultatif) et rend `defaultFiscalYearId`. Sans paramètre, la réponse existante est inchangée.
- *(Si Q4 retient la variante qui rompt : ⚠️ en tête, la réponse par défaut change dans les cas d'un exercice clos, d'un exercice terminé et d'un exercice à venir ; release `b`.)*

## Angles morts assumés (cas rares écrits, non codés)

- **Un exercice effacé ou clos entre l'ouverture de la liste et le choix** : la synthèse répond 404 ou rend l'exercice tel qu'il est ; l'écran dit « indisponible » ou montre l'exercice, sans autre traitement.
- **Un exercice de plus de douze mois** : le graphique mensuel passe en largeur pleine (`FULL_WIDTH_ABOVE_MONTHS`) comme aujourd'hui ; rien de nouveau.
- **Heure du changement de jour** : le défaut suit le jour de Zurich du serveur (comme #929) ; une page ouverte avant minuit garde l'exercice déjà affiché jusqu'au rechargement.
- **Exercice à venir (Q2)** : si Guy préfère n'avoir aucun cas de plus à coder, ce cas s'écrit au manuel en une phrase.
- **`state = open` avec un exercice clos** : le mot décrit « une synthèse est rendue » ; documenté, non renommé (le renommage serait une rupture).
- **La variante de Q4 « l'API change » n'est pas écrite** tant que Guy n'a pas répondu.

## Fichiers touchés (prévus)

- Rust : `crates/kesh-report/src/homepage_summary.rs` ; `crates/kesh-api/src/routes/reports.rs`, `crates/kesh-api/src/services/rapports.rs` ; tests `crates/kesh-api/tests/homepage_summary_e2e.rs`, `jour_suisse_nuit_e2e.rs`, `crates/kesh-report/tests/rapports_chf_seulement.rs` (lecture) ; `crates/kesh-api/tests/services_motif.rs` (si la signature de `synthese_accueil` change).
- Frontend : `frontend/src/routes/(app)/+page.svelte`, `frontend/src/lib/features/homepage/{HomepageCharts.svelte,homepage-summary.api.ts,FiscalYearPicker.svelte (neuf)}`, leurs tests, `frontend/tests/e2e/homepage-charts.spec.ts`.
- i18n : les quatre catalogues `messages.ftl`.
- Docs : `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex`, `README.md` et `website/img/vitrine/accueil-graphiques.png` (capture).
- **Modules de production** : `kesh-report`, `kesh-api`, `kesh-i18n`, `frontend/…/features/homepage` (et la page d'accueil qui l'emploie) : **quatre**, sous la borne de cinq (§ *Règle de splitting préventif*) ; pas de découpage nécessaire. Si la validation recycle ses défauts, découpage proposé : 95-5a (API : défaut, paramètre, champ) puis 95-5b (écran : ordre, liste, états).

## Questions au Project Lead

Q1 à Q4 du paragraphe *Questions à Guy* ci-dessus. Aucune n'est posée ailleurs.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : constat au code, règle de défaut proposée, forme additive de l'API, quatre questions ouvertes ; aucun code ; aucune écriture sur GitHub.
