# Story 95-5-accueil-graphiques-et-exercice : l'accueil montre les graphiques d'abord, et l'exercice qu'on choisit

Status: done

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/95-5-accueil-graphiques-et-exercice`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issues : **#1950** (graphiques avant les tuiles, P3) et **#1951** (choix de l'exercice, P3), milestone v0.26.0. Décisions de Guy du 2026-12-07, lues dans les deux issues (aucun commentaire). Aucune migration.*

## Story

En tant que personne qui ouvre Kesh pour suivre ses comptes, je veux **voir d'abord les deux graphiques de l'accueil, puis les trois tuiles**, et **choisir l'exercice que les graphiques montrent** (le courant par défaut, les clos aussi), pour comparer une année à l'autre sans passer par les rapports, et pour ne plus tomber sur un message « Aucun exercice… » quand l'exercice du jour n'est pas encore créé.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07. **Non** : l'accueil montre les trois tuiles d'abord (`frontend/src/routes/(app)/+page.svelte:108-121`, la grille des tuiles précède `<HomepageCharts>`), et la route `GET /api/v1/reports/homepage-summary` ne prend aucun paramètre (`crates/kesh-api/src/routes/reports.rs:356-364`). Les deux issues sont ouvertes, sans commentaire.

## Ce qui se lit au code

### 1. La règle actuelle de l'exercice affiché

- `generate` (`crates/kesh-report/src/homepage_summary.rs:190-249`) lit `fiscal_years::find_covering_date` (`crates/kesh-db/src/repositories/fiscal_years.rs:939`, exercice qui couvre le jour, **quel que soit son statut**), puis **ne garde que l'exercice ouvert** (`.filter(|fy| fy.status == Open)`, l. 196). Sinon : `state = noOpenFiscalYear`, `fiscalYear = null`, listes vides, montants à zéro (l. 197-208). Le commentaire de `generate` (l. 186-189) en fait une règle : « sans bascule sur un autre exercice (C-e332-15) ».
- La date du jour est celle de Zurich, lue sur l'horloge de la `Lecture` (`services/rapports.rs:1124-1131`, `Lecture::aujourd_hui`, `services/poignees.rs:62` ; #929). **La règle de défaut se tient donc côté serveur** : le front ne devine pas « aujourd'hui » à l'heure du navigateur (garde `lib/shared/utils/local-date-guard.test.ts`).
- Ce que donne la règle actuelle, cas par cas (`crates/kesh-api/tests/homepage_summary_e2e.rs:559-585`, `no_open_year_in_three_cases`) :

| Situation | Réponse actuelle |
|---|---|
| (a) la société n'a aucun exercice | `noOpenFiscalYear` |
| (b) l'exercice du jour est **clos** | `noOpenFiscalYear`, même si l'exercice suivant existe |
| (c) aucun exercice ne couvre le jour (le dernier est fini, ou un trou entre deux exercices) | `noOpenFiscalYear` |
| (d) l'exercice du jour est ouvert | `open` |
| (e) tous les exercices commencent après le jour | `noOpenFiscalYear` |

  Le cas de la nuit du nouvel an sans exercice neuf (`crates/kesh-api/tests/jour_suisse_nuit_e2e.rs:1129-1141`) est un cas (c) : le test appelle la route **sans paramètre** et exige `noOpenFiscalYear`. **Ce test ne change pas** (la réponse sans paramètre est inchangée, AC11) : le nouveau comportement se teste à part, avec `?defaultFiscalYear=true`, qui rend l'exercice de l'an passé.
- Le front affiche pour tous ces cas la phrase « Aucun exercice n'est ouvert à la date du jour. » (`HomepageCharts.svelte:26-29`, clé `homepage-charts-no-open-year`, quatre locales : `fr-CH/messages.ftl:4308`, `de-CH:4226`, `en-CH:4232`, `it-CH:4227`), et la spec E2E 7 et 8b l'attendent (`frontend/tests/e2e/homepage-charts.spec.ts:256-266`, `homepage-charts-no-open-year`).

### 2. Règle de défaut retenue (choix de l'orchestrateur, soumis à Guy)

Deux étapes, sans cas à coder de plus :

1. l'exercice qui **couvre le jour** (clos ou non) ;
2. sinon le **dernier déjà terminé** (la `end_date` la plus récente, avant le jour) ;
3. sinon : **un message**, et pas de graphique.

Au vu du tableau du § 1 : (b) donne l'exercice clos du jour ; (c) donne le dernier terminé (la nuit du nouvel an sans exercice neuf donne l'exercice de l'an passé) ; (a) et (e) donnent le message. Les exercices d'une société ne se chevauchent pas (`FY_OVERLAP_KEY`, `fiscal_years.rs:214`) : au plus un exercice couvre un jour.

**Le cas (e), tous les exercices à venir, n'est pas codé** (choix de l'orchestrateur) : il tombe dans le message ; **la liste reste affichée** s'il existe au moins un exercice, et permet de choisir l'exercice à venir. Le message doit rester vrai pour (a) comme pour (e) : « Aucun exercice en cours ni terminé à afficher. » (la clé `homepage-charts-no-open-year` se renomme `homepage-charts-no-fiscal-year`, quatre locales, avec son `data-testid`). Une phrase au manuel dit le cas (e). Sans aucun exercice, pas de liste.

**Où vit la règle** : au **serveur**, fonction pure `default_fiscal_year(&[FiscalYear], today)` de `homepage_summary.rs`, alimentée par `fiscal_years::list_by_company` (tous les exercices de la société, `ORDER BY start_date DESC`, borne `MAX_LIST_LIMIT`) et par le jour de Zurich de la `Lecture`. Le client la demande par le paramètre `defaultFiscalYear=true` (§ 4) ; il n'implémente aucune règle de défaut.

### 3. Les mois et la borne `asOf` pour un exercice passé ou à venir

- `fetch_months` et `fetch_expense_balances` (`homepage_summary.rs:252-330`) bornent par **les dates de l'exercice** (`je.entry_date BETWEEN start AND end`) ; **aucun filtre sur `asOf`**. `asOf` n'est que la date du jour rendue dans la réponse (l. 233) ; le front ne la lit pas (seulement le type, `homepage-summary.api.ts:42`). Pour un exercice passé ou clos, les douze mois (ou autant que l'exercice en couvre, `calendar_months`, l. 336) sont tous ceux de l'exercice ; pour un exercice à venir, les mois sont ceux de l'exercice, à zéro sauf écriture postdatée. `asOf` **reste la date du jour** : il ne devient pas la borne de l'exercice (angle mort assumé, écrit au guide de l'API).
- Les totaux sont la somme des mois (l. 225-226) : `totalRevenues` et `totalExpenses` égalent le compte de résultat **de l'exercice demandé** (invariant C-e332-10, `homepage_summary_e2e.rs::totals_equal_the_income_statement`), vrai pour un exercice clos comme pour un ouvert, **sauf pour un compte de produits ou de charges qui a un compte miroir et un solde de sens inverse** : l'accueil lit les soldes réels, le compte de résultat présente le miroir (`mirror_leaves_the_homepage_on_real_balances`, manuel `tableau-de-bord.tex`, guide `api-external.md:316`) ; le résultat net est le même.

### 4. Le contrat de l'API

- Route : `GET /api/v1/reports/homepage-summary` (`crates/kesh-api/src/lib.rs:1531-1535`, groupe des rapports « tous rôles authentifiés, lecture seule »), handler `homepage_summary` (`routes/reports.rs:356`), service `synthese_accueil` (`services/rapports.rs:1124`, exigence `Consultation`, jamais servie au MCP : `portee_mcp: None`). Pas de paramètre aujourd'hui. Réponse : `state` ∈ {`open`, `noOpenFiscalYear`}, **toujours en 200** ; `asOf` = jour de Zurich (`docs/api-external.md:316`, « sans bascule sur un autre exercice »).
- **Les autres rapports** acceptent `fiscalYearId` : ≤ 0 → 400 `VALIDATION_ERROR` (`services/rapports.rs:712-719`) ; inexistant **ou d'une autre société** → 404 `FISCAL_YEAR_NOT_FOUND` (`errors.rs:1718-1720`, `5153-5161`), sans distinguer (anti-énumération ; `fiscal_years::find_by_id_in_company`, `fiscal_years.rs:910`). La synthèse suit la même convention.
- **Ajout ou rupture ?** (CLAUDE.md § *Versions de l'API*.) Deux paramètres facultatifs sont des **ajouts** : sans eux, la réponse reste octet pour octet la même. Changer la réponse par défaut serait une **rupture** (le guide la décrit comme contrat) : ⚠️ et `b`. **Retenu : l'ajout seul**, la release reste `c`.
- **Trois formes comparées** pour obtenir l'exercice par défaut :
  - *X, champ serveur* : un champ neuf `defaultFiscalYearId` dans toutes les réponses ; un second appel du front quand le défaut n'est pas l'exercice du jour.
  - *Y, choix au front d'après la liste* : règle au front, date de référence prise dans le `asOf` de la synthèse ; second appel aussi, et un état « chargement » à tenir entre les deux appels (une synthèse `noOpenFiscalYear` ne doit jamais s'afficher avant que le défaut soit résolu, ni si la liste échoue).
  - *Z, paramètre de défaut, un seul appel* (**retenue**, choix de l'orchestrateur après la validation P1, finding M2) : `GET …/homepage-summary?defaultFiscalYear=true` fait appliquer la règle du § 2 par le serveur, à la date de Zurich, et rend directement la synthèse de l'exercice de défaut. Disparaissent : le second appel, le clignotement, la dépendance du défaut à la liste, toute règle de défaut au front. La liste ne sert plus qu'à **choisir** ; si elle échoue, les graphiques s'affichent quand même. Coût : un paramètre de plus au contrat.
  **Contrat de Z** : `defaultFiscalYear` est un booléen facultatif (`true` ou `false`, `false` = absent ; autre valeur → 400) ; `defaultFiscalYear=true` **avec** `fiscalYearId` dans la même requête → **400 `VALIDATION_ERROR`** (deux demandes d'exercice qui se contredisent, refusées au lieu de choisir) ; **`state`** : `open` quand un exercice est rendu, `noOpenFiscalYear` quand la règle ne désigne rien (société sans exercice, ou exercices tous à venir), avec `fiscalYear` à `null` et les listes vides, comme aujourd'hui ; **`asOf`** : toujours le jour de Zurich, jamais une borne (inchangé).
- `fiscalYearId` (entier, facultatif) rend la synthèse de cet exercice, **quel que soit son statut ou sa date** ; `state` vaut alors `open` dès que l'exercice existe (le mot signifie « une synthèse est rendue » ; le renommer serait une rupture) ; `asOf` reste le jour de Zurich. Non entier → 400 ; ≤ 0 → 400 `VALIDATION_ERROR` ; inconnu ou d'une autre société → 404 `FISCAL_YEAR_NOT_FOUND`, sans donnée de l'autre société (`other_company_never_enters` couvre les données ; un cas neuf pour l'identifiant).
- **La liste des exercices** : `GET /api/v1/fiscal-years` (`lib.rs:1480-1483`, `routes/fiscal_years.rs:228`, exigence `Consultation`, **tout rôle authentifié**) : Admin, Comptable et Consultation la lisent, comme la synthèse. Triée du plus récent au plus ancien ; `status` `Open` ou `Closed` ; client existant `features/fiscal-years/fiscal-years.api.ts:17`.

### 5. Le front aujourd'hui

- `routes/(app)/+page.svelte` charge cinq sources indépendantes dans `onMount` (l. 92-98) ; `loadCharts` (l. 44-51) appelle `fetchHomepageSummary()` sans paramètre. Les trois tuiles ne reçoivent **aucun paramètre d'exercice** (`fetchJournalEntries({limit: 5})`, `listDueDates({limit: 1})`, `listBankAccounts(false)`) : elles ne dépendent donc déjà pas de l'exercice affiché ; l'exigence de Guy se tient en **ne leur en donnant pas**.
- `HomepageCharts.svelte` (l. 21-39) tient les quatre états `loading` / `error` / `noOpenFiscalYear` / graphiques, et rend `MonthlyBarsCard` et `ExpensePieCard` en deux colonnes (`lg:grid-cols-2`).
- **Les liens des graphiques suivent l'exercice de la réponse, non un état de la page** : les mois par `monthHref(m)` (`homepage-charts.ts:252`, `dateFrom`/`dateTo` bornés par l'API, mois par mois) ; les parts par `ledgerHref(accountId, summary.fiscalYear.startDate, summary.fiscalYear.endDate)` (`ExpensePieCard.svelte:68-70`). Tant que le graphique ne lit que **la réponse affichée**, ses liens la suivent. Le sélecteur ne doit donc jamais fournir lui-même les dates d'un lien.
- Aucune annulation de requête disponible : `api-client.ts` écrase le `signal` de l'appelant (l. 345-350). Précédent pour les réponses tardives : un compteur de séquence (`++listSeq`, `lib/features/open-items/OpenItemsScreen.svelte:140-161`).
- Précédent de défaut d'exercice côté front : `defaultFiscalYearId` (`lib/features/provider/provider-review.ts:40`, « celui qui contient `today`, sinon le plus récent ») : règle différente (le plus récent même à venir, `today` fourni par l'appelant) ; non réutilisée : la règle de cette story vit au serveur.
- Largeur : la page ne descend pas sous 1280 px (`(app)/+layout.svelte:316`) ; `lg:` (1024 px de fenêtre) est le seul point de rupture des grilles (commentaire C-e332-30, `MonthlyBarsCard.svelte`). « Écran étroit » = fenêtre sous 1024 px : les grilles passent sur une colonne, et l'ordre du DOM fait l'ordre de lecture. Mettre les graphiques **avant** les tuiles **dans le DOM** donne l'ordre voulu à toute largeur, et change aussi l'ordre de tabulation (les liens des graphiques précèdent ceux des tuiles).
- Tests existants touchés : `HomepageCharts.test.ts:79-90` (cas `noOpenFiscalYear`), `homepage-page.test.ts` (accueil : les graphiques en erreur n'abattent pas les tuiles), `homepage-charts.spec.ts` (E2E, 7 scénarios + axe).

## Décisions et questions

### Décisions prises (Guy, 2026-12-07)

- **D-a** Graphiques d'abord, puis « Dernières écritures », « Factures ouvertes », « Comptes bancaires » ; l'ordre vaut sur écran étroit (#1950).
- **D-b** **Une seule liste**, **au-dessus** des deux graphiques, avec **tous les exercices, clos compris** (#1951).
- **D-c** Par défaut **toujours l'exercice en cours** ; choix **non mémorisé** (#1951).
- **D-d** **Si l'exercice en cours n'est pas encore créé, l'exercice précédent s'affiche**, au lieu du message « Aucun exercice n'est ouvert à la date du jour » (#1951).
- **D-e** Les trois tuiles ne dépendent pas du choix (#1951).
- **D-f** L'exercice entre dans `GET /reports/homepage-summary` en **paramètre facultatif** ; aucune migration (#1951).

### Choix de l'orchestrateur du 2026-12-07 (soumis à Guy, non décidés par lui)

- **C-1** L'exercice qui couvre le jour s'affiche **clos ou non** (§ 2).
- **C-2** Règle de défaut en deux étapes (couvrant, sinon dernier terminé, sinon message) ; **le cas « tous les exercices à venir » n'est pas codé** : message, liste affichée et qui permet de choisir l'exercice à venir ; le texte du message reste vrai dans ce cas ; une phrase au manuel.
- **C-3** **Pas de ligne d'explication** sous la liste : la liste montre l'exercice affiché.
- **C-4** **API en ajout seul, un seul appel** : paramètre facultatif `defaultFiscalYear=true` (règle du § 2 au serveur) et `fiscalYearId` (§ 4) ; la liste ne sert qu'à choisir ; release `c`, aucun ⚠️.
- **C-5** Libellé d'une option : celui du menu des rapports, `libellesExercices` (`features/reports/fiscal-year-menu.ts:57`, années ou nom saisi, bornes ajoutées aux seuls doublons), suivi de « (Clôturé) » pour un exercice clos (clé existante `fiscal-year-status-closed`, `fr-CH/messages.ftl:1151`) : le même exercice porte le même libellé aux deux endroits ; ordre de l'API ; pas de champ `status` neuf dans `fiscalYear`.
- **C-6** « Chargement » reste affiché jusqu'à la réponse de la synthèse ; pendant un changement d'exercice, le sélecteur reste en place et garde le focus, seul le corps des graphiques passe à « chargement » (`aria-busy`).

### Questions à Guy

Aucune question propre à la fiche ne reste ouverte : les choix C-1 à C-4 lui sont soumis avec la fiche. Le choix C-4 (un seul appel) répond au finding M2 de la validation P1.

## Critères d'acceptation

**Ordre et liste (frontend)**
1. **AC1** Ordre du DOM : titre, liste des exercices, les deux graphiques, puis les trois tuiles ; vérifié par `compareDocumentPosition` (Vitest) et à trois largeurs en E2E (1440, 1280, 900 px).
2. **AC2** Une seule liste, au-dessus des graphiques, valable pour les deux : **tous les exercices de la société**, clos compris, du plus récent au plus ancien ; `<label>` associé ; manœuvrable au clavier. **La carte mensuelle et la carte des postes nomment l'exercice affiché par le même libellé que la liste** (`libellesExercices`, « (Clôturé) » pour un exercice clos), passé en propriété aux deux cartes ; sans liste (elle a échoué), le nom de l'exercice de la réponse.
3. **AC3** À l'ouverture, la liste porte l'exercice du **défaut** du § 2 ; rien n'est écrit nulle part (ni `localStorage`, ni `sessionStorage`, ni adresse) : on choisit, on recharge, le défaut revient.
4. **AC4** Choisir un exercice remplace **les deux** graphiques (titre, barres, anneau, tableaux, liens) ; les trois tuiles ne bougent pas et n'émettent **aucune requête** (Vitest : leurs trois chargements ne sont appelés qu'à l'ouverture).
5. **AC5** Les liens suivent l'exercice **affiché** : un mois ouvre `/journal-entries?dateFrom=…&dateTo=…` borné à ce mois de cet exercice ; une part ouvre le grand livre du compte sur `startDate`/`endDate` de la réponse (E2E sur un exercice clos choisi).
6. **AC6** **Réponses tardives** : après deux changements rapides, seule la dernière réponse s'affiche ; un choix fait **pendant le chargement initial** n'est pas écrasé par la réponse initiale, qui arrive après lui (Vitest à promesses retenues : réponses résolues dans l'ordre inverse, compteur de séquence).
7. **AC7** États : « chargement » **jusqu'à la réponse de la synthèse** (jamais « Aucun exercice… » entre deux appels, puisqu'il n'y en a qu'un) ; échec de la synthèse : « Graphiques indisponibles pour le moment. », liste en place si elle est arrivée ; **échec de la liste : les graphiques de l'exercice de défaut s'affichent, la liste manque et le dit** (« La liste des exercices est indisponible. ») ; synthèse `noOpenFiscalYear` : message du § 2, vrai pour une société sans exercice comme pour des exercices tous à venir, **liste affichée s'il en existe** (placeholder « Choisir un exercice »), aucune liste sans exercice ; **jamais** « Aucun exercice… » quand la liste échoue (testé). **États de la liste (le plus simple)** : absente tant que la liste n'est pas arrivée (ni attente de la synthèse) ; une fois arrivée, **toujours active**, même pendant le chargement ou après l'échec d'une synthèse ; sa valeur est l'exercice de la **réponse** reçue, ou le placeholder tant qu'aucune synthèse n'a abouti (le défaut est décidé par le serveur, le front ne le devine pas). Après l'échec d'un changement, la liste garde le choix tenté : **réessayer le même exercice demande de choisir un autre puis celui-là ; recharger la page ramène à l'exercice par défaut** (angle mort assumé, ci-dessous) ; aucun bouton « Réessayer » neuf.
8. **AC8** Les trois rôles voient la même liste et les mêmes graphiques (E2E avec un Consultation).
9. **AC9** `default_fiscal_year` (Rust, tests purs, un par cas) : couvrant (clos ou non) ; sinon dernier terminé ; sinon `None` ; trou entre deux exercices : le précédent ; liste désordonnée ; exercices tous à venir : `None`.

**API (backend)**
10. **AC10** `?fiscalYearId=N` rend la synthèse de N, **clos comme ouvert, passé comme à venir** : `state` `open`, `fiscalYear` = N, mois de N, totaux égaux à ceux de `GET /reports/income-statement` pour N **quand aucun compte miroir ne s'y applique** (même réserve que l'accueil actuel).
11. **AC11** Sans paramètre, la réponse est **inchangée** (`no_open_year_in_three_cases` et `ac1_…_sans_exercice_neuf` restent verts à la lettre, sans modification). `?defaultFiscalYear=true` rend, pour les cinq cas (a) à (e) du § 1, l'exercice du § 2 ou `noOpenFiscalYear` ; `defaultFiscalYear=true` avec `fiscalYearId` : 400 `VALIDATION_ERROR` ; `defaultFiscalYear=false` : comme sans paramètre, **y compris avec `fiscalYearId`** (rend l'exercice demandé, 200 : testé) ; valeur autre : 400 (corps texte brut de l'extracteur).
12. **AC12** `fiscalYearId` : `0`/négatif → 400 `VALIDATION_ERROR` ; non entier → 400 ; inexistant → 404 `FISCAL_YEAR_NOT_FOUND` ; **autre société → le même 404**, sans donnée ; aucun refus n'écrit.
13. **AC13** Tout rôle authentifié lit avec ou sans paramètre ; sans jeton : 401 ; hors MCP ; aucune écriture ni trace d'audit.

**Manuel et documentation**
14. **AC14** Chapitre *Tableau de bord* : l'introduction (l. 4-6 : « trois tuiles de synthèse, puis, dessous, les deux graphiques de l'exercice ouvert ») et la légende de la capture (l. 8) ; la section *Quel exercice* (l. 31-34, « sans montrer un autre exercice à la place », retirée) ; l'ordre ; la liste (clos compris, plus récent d'abord) ; **le défaut en deux étapes** ; le cas des exercices tous à venir (une phrase : message, liste active) ; choix non retenu ; tuiles indépendantes ; liens qui suivent l'exercice affiché ; message « aucun exercice… » ; liste indisponible.
15. **AC15** Guide de l'API (`docs/api-external.md:316`) : `fiscalYearId`, `defaultFiscalYear`, leur exclusion mutuelle (400), erreurs (**un paramètre mal formé, `fiscalYearId=abc` ou `defaultFiscalYear=oui`, est refusé par l'extracteur d'axum en `400` au corps texte brut, non en JSON `VALIDATION_ERROR`** : vérifié par `reports_e2e.rs::fiscal_year_id_malformed_returns_400` pour les autres rapports et par un test neuf ici), sens de `state` avec paramètre, rôles, `asOf` = jour de Zurich et non une borne. La phrase « sans paramètre » du guide reste **vraie** pour la réponse sans paramètre : elle se précise (« sans paramètre, … ») plutôt que de disparaître. **La date de référence du défaut est celle de Zurich** : écrite au guide et au manuel (chapitre *Tableau de bord*), **sans mention de version** dans le corps du manuel (règle du CLAUDE.md).

## Tâches

**T1. Tests rouges d'abord** (commit « test rouge » avant tout correctif)
- [x] `homepage_summary_e2e.rs` : AC10 (exercice clos, passé, à venir, recoupement du compte de résultat), AC11 (`defaultFiscalYear` dans les cinq cas, exclusion, valeur invalide), AC12 (chaque refus a son jumeau qui réussit), AC13 (rôles, clé d'API). Mutations à jouer : retirer le filtre de société de `fiscalYearId` ; filtrer les exercices clos dans la règle ; prendre le plus récent même à venir ; laisser passer `defaultFiscalYear` avec `fiscalYearId`.
- [x] Vitest à **promesses retenues** : `HomepageCharts.test.ts` (liste, états de l'AC7, dont « liste en échec : pas de message Aucun exercice ») ; `homepage-page.test.ts` (ordre AC1, tuiles sans requête AC4, réponses tardives et choix pendant le chargement initial AC6, non-mémorisation AC3). Mutation : retirer le compteur de séquence.
- [x] E2E (`homepage-charts.spec.ts`, nouveau fichier si besoin) : exercice précédent par défaut ; exercice clos choisi ; liens qui suivent (AC5) ; rechargement ; Consultation ; ordre à trois largeurs ; spec 7 et 8b adaptées au nouveau message (testid renommé).

**T2. Backend** : `generate` gagne un choix d'exercice facultatif (un identifiant lu par `find_by_id_in_company`, `FiscalYearNotFound` si `None`, ou la règle de défaut `default_fiscal_year`), l'exclusion des deux paramètres étant refusée avant toute lecture ; `routes/reports.rs` : struct `Query` camelCase ; `services/rapports.rs` : `validate_fiscal_year_id` réutilisé ; la garde `ac10_vii_le_bon_usage_a_chaque_handler` reste respectée ; commentaires de `homepage_summary.rs` mis à jour (« sans bascule » devient « sans paramètre »).

**T3. Frontend** : `homepage-summary.api.ts` : `fetchHomepageSummary({ fiscalYearId?, defaultFiscalYear? })` ; `+page.svelte` : ordre, **deux appels en parallèle** (synthèse `?defaultFiscalYear=true`, et liste des exercices), compteur de séquence, « chargement » jusqu'à la réponse de la synthèse ; `features/homepage/FiscalYearPicker.svelte` (neuf, JSDoc, libellés par `libellesExercices`) ; `HomepageCharts.svelte` : états de l'AC7.

**T4. Textes dans les quatre langues** (`messages.ftl`, bloc de l'epic) : étiquette de la liste ; liste indisponible ; nouveau message ; option « Choisir un exercice » quand aucun exercice n'est sélectionné ; « (Clôturé) » réutilisé. Renommage de `homepage-charts-no-open-year`, **repli Svelte compris** ; `npm run lint-i18n-ownership` ; **recompter `sitesTotal`** (`frontend/src/lib/shared/i18n-keys.test.ts:1812`, valeur exacte) depuis la source. Grep du symptôme : `no-open-year`, `ouvert à la date du jour`.

**T5. Manuel et guide de l'API** (AC14, AC15) ; DE, IT, EN plus tard ; aucun PDF commité.

**T6. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : accueil nominal ; liste ouverte ; exercice clos choisi ; exercice précédent par défaut ; message avec liste (exercice à venir seul) ; société sans exercice ; liste indisponible ; chargement ; fenêtre sous 1024 px. `website/img/vitrine/accueil-graphiques.png` et README repris (données de démonstration inventées).

**T7. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

*Numéro provisoire jusqu'au tag (CLAUDE.md § Numérotation) : le guide de l'API et les notes écrivent « depuis la v0.26.0 » ; à confirmer au tag.*

- **Tableau de bord** : les deux graphiques s'affichent avant les trois tuiles ; une liste unique, au-dessus, permet de choisir l'exercice (clos compris). Par défaut, l'exercice en cours ; s'il n'est pas encore créé, le dernier exercice terminé ; le choix n'est pas retenu d'une ouverture à l'autre. Les tuiles ne dépendent pas du choix.
- **API** (ajout, sans rupture) : `GET /api/v1/reports/homepage-summary` accepte `fiscalYearId` et `defaultFiscalYear=true` (facultatifs, exclusifs l'un de l'autre : les deux ensemble, `400`). `defaultFiscalYear=true` fait choisir par le serveur l'exercice du jour (clos ou non), sinon le dernier terminé. Sans paramètre, la réponse est inchangée.

## Angles morts assumés (cas rares écrits, non codés)

- **Tous les exercices à venir** : message et liste active, sans exercice affiché d'office ; une phrase au manuel (C-2).
- **Exercice effacé ou clos entre la liste et le choix** : « indisponible » ou l'exercice tel qu'il est, sans autre traitement.
- **Heure du changement de jour** : le défaut suit le jour de Zurich du serveur à la date de la requête ; une page ouverte avant minuit garde son exercice jusqu'au rechargement.
- **`state = open` avec un exercice clos** : le mot décrit « une synthèse est rendue » ; documenté, non renommé.
- **Échec d'un changement d'exercice** : pas de bouton « Réessayer » ; on choisit un autre exercice puis celui-là (la liste est toujours active) ; recharger la page ramène à l'exercice par défaut.
- **Exercice de plus de douze mois** : carte pleine largeur comme aujourd'hui.

## Fichiers touchés (prévus)

- Rust : `crates/kesh-report/src/homepage_summary.rs` ; `crates/kesh-api/src/routes/reports.rs`, `services/rapports.rs` ; tests `crates/kesh-api/tests/homepage_summary_e2e.rs`, `jour_suisse_nuit_e2e.rs` (cas neuf à part, test existant inchangé) (et `services_motif.rs` si la signature de `synthese_accueil` change).
- Frontend : `frontend/src/routes/(app)/+page.svelte`, `frontend/src/lib/features/homepage/{HomepageCharts.svelte,homepage-summary.api.ts,FiscalYearPicker.svelte (neuf)}`, leurs tests, `frontend/tests/e2e/homepage-charts.spec.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`).
- i18n : quatre `messages.ftl` ; docs : `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex`, `README.md`, `website/img/vitrine/accueil-graphiques.png`.
- **Modules de production** : `kesh-report`, `kesh-api`, `kesh-i18n`, frontend `features/homepage` : **quatre**, sous la borne de cinq ; pas de découpage nécessaire. Si la validation recycle, 95-5a (paramètre de l'API) puis 95-5b (écran).

## Questions au Project Lead

Aucune ; les choix C-1 à C-4 sont soumis à Guy avec la fiche.

## Dev Agent Record

*Développement du 2026-12-07 (Opus 5.5, un seul agent, worktree `kesh-95-5`). Journaux dans `kesh-gate-logs/e95/95-5/`.*

### Rouges puis verts

- **Serveur** : `rouge-serveur.log` (avant tout correctif, `default_fiscal_year` en souche qui rend `None`, la route ignorant les paramètres) : **6 rouges sur 8** tests purs `default_*` (les deux cas `None` passent par construction), **4 rouges** de `homepage_summary_e2e` (`fiscal_year_id_serves_closed_past_and_future`, `fiscal_year_id_refusals_and_their_twins`, `default_fiscal_year_in_the_five_cases`, `default_fiscal_year_flag_contract`) et **1** de `jour_suisse_nuit_e2e` (`…rend_l_exercice_de_l_an_passe`). Vert : `vert-serveur-1.log`, **119 tests, 119 verts** (binaires `homepage_summary_e2e`, `jour_suisse_nuit_e2e`, `services_motif`, et les tests `homepage_summary` de `kesh-report`).
- **Écran** : `rouge-ecran.log` (avant le code) **19 rouges** sur 51 ; après : `homepage-*` et `HomepageCharts` verts, puis Vitest complet, 1er passage (12 h 41) : **394 fichiers, 7040 tests verts** (`front-test:unit.log`) ; dernier passage complet (14 h 25, `front-final-test:unit.log`) : **7039 verts sur 7040**, le rouge étant un délai de 5 s dépassé par `boutons-rouges-inventory.test.ts` sous charge, rejoué vert seul avec `i18n-keys.test.ts` (22 sur 22, `front-final-rejeu.log`) ; aucun test touché par la story n'a échoué.
- **E2E isolé, rejoué après la remédiation P1** (`e2e-homepage-charts-2.log` : 18 verts, avec la tuile bancaire et l'assertion du lien d'une part). Premier passage : (base `kesh_e2e_95_5`, port 3955, backend propre à la story, conteneur MariaDB intact) : `homepage-charts.spec.ts` **18 verts** (11 anciens adaptés, 7 neufs : scénarios 9 à 13, dont l'ordre à 1440, 1280 et 900 px et l'axe-core), `homepage-dashboard`, `homepage-settings`, `homepage-reminders` **9 verts** (`e2e-*.log`). L'E2E complet reste à idefix.

**Ce que chaque journal prouve** : `rouge-serveur.log` et `rouge-ecran.log` ont été pris sur du code sans correctif (souche, route et page inchangées) ; mais le premier commit de l'écran (« tests rouges… puis exercice choisi ») embarque déjà le code, si bien que **seul le journal, non l'historique git, atteste le rouge de l'écran**. `vert-*` : les verts ciblés joués après le code. `front-final-*` : les derniers gates frontend avant la remédiation P1 ; `front-rem-*`, `vert-serveur-2.log`, `clippy-2.log` : après elle (voir le Change Log pour ce qui a tourné).

### Mutations (défaites, fichiers restaurés et touchés, `git status` vide ensuite)

| Mutation | Rouges |
|---|---|
| `find_by_id` sans filtre de société pour `fiscalYearId` | `fiscal_year_id_refusals_and_their_twins` |
| la règle de défaut exclut les exercices clos | 3 (`default_is_the_covering_year_even_closed`, `default_bounds_are_inclusive`, `default_fiscal_year_in_the_five_cases`) |
| la règle de défaut prend le plus récent même à venir | 3 (`default_is_none_when_all_years_are_to_come`, `default_in_a_gap_is_the_previous_one`, `default_fiscal_year_in_the_five_cases`) |
| `defaultFiscalYear=true` avec `fiscalYearId` accepté | `default_fiscal_year_flag_contract` |
| retrait du compteur de séquence (page) | 2 (AC6, `mutation-F1-compteur.log`) |
| cartes sans le libellé de la liste | 1 (`mutation-F2-libelle.log`) |

### Recette visuelle (`captures/`, thème clair, données inventées, interception réseau Playwright ; script `captures.mjs`)

Huit états à 1440 px et à 900 px (écran étroit) : `1-exercice-en-cours`, `2-exercice-passe-choisi`, `3-precedent-par-defaut`, `4a-aucun-exercice`, `4b-exercices-a-venir`, `5a-echec-synthese`, `5b-echec-liste`, `6-chargement`. Regardées : la liste est au-dessus des graphiques, les cartes portent « 2025 (Clôturé) » comme l'option, le placeholder « Choisir un exercice » apparaît pour les exercices à venir, les tuiles viennent après les graphiques à toute largeur. **Déclaré aux écarts : la capture « liste ouverte » (le menu natif d'un `<select>` ne se rend pas dans une capture Playwright).** Reste à Guy : la capture de la vitrine (`website/img/vitrine/accueil-graphiques.png`) et le README, non repris ici (le montage de démonstration est celui de l'orchestrateur).

### Écarts à la fiche

- **Clé « Clôturé »** : la fiche (C-5) réutilisait `fiscal-year-status-closed` ; `lint-i18n-ownership` l'interdit (clé d'une autre fonction). Clé neuve `homepage-fiscal-year-closed`, quatre langues, même valeur. Au total quatre clés neuves par langue, plus `-no-fiscal-year` qui remplace `-no-open-year`.
- `sitesTotal` : **4279 → 4283** (+4 après la remédiation de la revue P1 ; 4284 avant), relevé par la garde.
- `generate` est conservée (sans paramètre) ; `generate_for` et `FiscalYearChoice` portent le nouveau contrat ; `synthese_accueil` gagne deux paramètres (`services_motif.rs` adapté et étendu).
- Vitrine et README non touchés (voir ci-dessus).

### File List

Rust : `crates/kesh-report/src/{homepage_summary.rs,lib.rs}` ; `crates/kesh-api/src/{routes/reports.rs,services/rapports.rs}` ; tests `crates/kesh-api/tests/{homepage_summary_e2e.rs,jour_suisse_nuit_e2e.rs,services_motif.rs}`.
Frontend : `frontend/src/routes/(app)/+page.svelte` ; `frontend/src/lib/features/homepage/{HomepageCharts.svelte,FiscalYearPicker.svelte (neuf),fiscal-year-labels.ts (neuf),MonthlyBarsCard.svelte,ExpensePieCard.svelte,homepage-summary.api.ts}` ; tests `HomepageCharts.test.ts`, `(app)/homepage-page.test.ts`, `(app)/homepage-fiscal-year.test.ts (neuf)`, `lib/shared/i18n-keys.test.ts` ; E2E `frontend/tests/e2e/homepage-charts.spec.ts`.
i18n : quatre `crates/kesh-i18n/locales/*/messages.ftl`. Docs : `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` (le `.tex` seulement). Planning : cette fiche, la fiche 95-6, `sprint-status.yaml`.

### Gates

Ciblés seulement (voir Change Log) ; le gate complet et l'E2E complet passent sur idefix, non écrits ici.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : constat au code, règle de défaut, API additive.
- 2026-12-07 — Révisée sur les choix de l'orchestrateur (soumis à Guy) : exercice du jour affiché clos ou non ; règle en deux étapes, cas « tous à venir » non codé (message vrai, liste active) ; ligne d'explication retirée ; API en ajout seul, **sans `defaultFiscalYearId` ni second champ** : le front choisit le défaut d'après la liste et le `asOf` de Zurich de la synthèse (forme Y). Retirés : critères et tâches de `defaultFiscalYearId`, de la ligne d'explication, du cas « premier à venir », les questions Q1 à Q4, la variante qui rompt.
- 2026-12-07 — **Passe P1 de validation (Opus 5.5, contexte frais, lecture seule) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW.** Remédiation de l'agent, prémisses relues au code : M1 (états du chargement) et M2 (forme à un seul appel) **réels** : adoption de la forme Z, paramètre `defaultFiscalYear=true` (§ 4, C-4, C-6, AC7, AC11, T3), qui supprime le second appel, la fonction de défaut du front et le cas M1 ; M3 **réel** (`jour_suisse_nuit_e2e` : test appelé sans paramètre, il ne change pas) : § 1 et AC11 alignés. LOW : L1 (synthèse en échec sans `asOf`) **sans objet** avec Z ; L2 (choix pendant le chargement initial) **corrigé** (AC6) ; L3 (comptes miroirs) **corrigé** (§ 3, AC10) ; L4 (`libellesExercices`, `fiscal-year-menu.ts:57` relu) **corrigé** (C-5) ; L5 (manuel l. 4-6 et légende l. 8 relus) **corrigé** (AC14) ; L6 (mutations) **ajoutées** (T1) ; L7 (`sitesTotal`, `i18n-keys.test.ts:1812` relu) **ajouté** (T4, fichiers). Décomptes de la passe : 0/0/3/7. Suites : une passe ciblée sur ce commit de remédiation (Sonnet), un seul lot de LOW.
- 2026-12-07 — **Passe P2 de validation (Sonnet 5.5, contexte frais) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW. Validation terminée ; passage à `in-progress`.** LOW corrigés en un lot : (1) notes de version : `defaultFiscalYear` cité ; (2) AC15 : date de Zurich au guide et au manuel, phrase « sans paramètre » du guide conservée et précisée, pas de mention de version ; (3) AC12/AC15 : l'extracteur d'axum refuse un paramètre mal formé en `400` texte brut (relu : `reports_e2e.rs::fiscal_year_id_malformed_returns_400`) ; (4) AC2 : même libellé sur les cartes et la liste ; (5) AC7 : états de la liste définis, réessai en angle mort ; (6) AC11 : test de `defaultFiscalYear=false` avec `fiscalYearId`. Le rapport de la passe n'est pas sur disque ; les six LOW sont ceux transmis par l'orchestrateur.
- 2026-12-07 — **Développement (Sonnet 5.5).** Tests rouges constatés (serveur puis écran), code, six mutations défaites, manuel (`.tex`) et guide de l'API, E2E isolé 27 verts, recette visuelle (16 captures). Écart : clé `homepage-fiscal-year-closed` (voir Dev Agent Record). Statut `review`. Gate complet et E2E complet : à idefix.
- 2026-12-07 — **Passe P1 de revue de code (Opus 5.5, contexte frais) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 9 LOW ; remédiation de l'agent en un lot, prémisses relues au code** (`kesh-gate-logs/e95/95-5/revue-P1.md`). L1 manuel/AC7/angles morts : réel (`onMount` rend le défaut), « recharger ramène à l'exercice par défaut », « les graphiques » au pluriel, corrigé ; L2 : réel, `de-CH` « beendetes » ; L3 : réel, commentaires de `services/mod.rs` et de `SummaryState` mis à jour ; L4 : réel, assertion du `href` d'une part sur l'exercice clos choisi (E2E 10) ; L5 : réel, compte bancaire inventé ajouté à l'ordre (Vitest AC1 et E2E 12, qui place désormais les trois tuiles), nouvelles captures `1b-exercice-en-cours-tuiles` et `2-exercice-passe-choisi` aux trois tuiles remplies (1440 px et étroit) ; L6 : réel, l'ordonnée remplacée par un vrai focus et une touche Tab ; L7 : réel, `labels` calculé une fois dans `HomepageCharts` et passé au sélecteur, `selected=` retiré, import redressé, `sitesTotal` **4284 → 4283** (relevé par la garde) ; L8 : réel, « depuis la v0.26.0 » au guide, numéro provisoire jusqu'au tag (noté aux notes de version) ; L9 : réel, Dev Agent Record corrigé (dernier Vitest complet 7039/7040, rouge de délai rejoué vert seul), cases T cochées, registre aligné, capture « liste ouverte » déclarée aux écarts (menu natif d'un `<select>` absent d'une capture Playwright). Fusion de `origin/main` (v0.25.1) dans la branche, sans conflit. Décomptes de la passe : 0/0/0/9 ; suite : passe ciblée P2 (Sonnet) sur le commit de remédiation, prompt `95-5-review-prompt-p2-ciblee.md`.
- 2026-12-07 — **Gates ciblés après la remédiation P1** : `cargo fmt --check` ok ; clippy workspace `-D warnings` ok (`clippy-2.log`) ; nextest `textes_coherents`, `kesh-i18n`, `kesh-report`, `homepage_summary_e2e`, `jour_suisse_nuit_e2e`, `services_motif` : 529 verts, 1 ignoré (`vert-serveur-2.log`) ; `npm run check` 0 erreur, lint i18n et build ok ; Vitest complet 394 fichiers, 7040 verts (`front-rem-test-unit.log`) ; E2E `homepage-charts.spec.ts` 18 verts (`e2e-homepage-charts-2.log`). Gate complet et E2E complet : à idefix.
- 2026-12-07 — **Passe P2 de revue de code, ciblée (Sonnet 5.5, contexte frais, sur `da4a9e6db`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW ; boucle terminée.** Axes non exercés repris par l'orchestrateur : journaux relus (nextest 529 verts et 1 ignoré, Vitest 7040, E2E ciblé 18, `check` 0 erreur), captures `1b-…-etroit` et `2-…-1440` regardées. Modèles : Opus, puis Sonnet en passe ciblée. Défaut plus ancien relevé sur les captures et tracé à part : #1953 (séparateur de milliers des soldes bancaires). Gate complet et E2E complet à passer sur idefix.
- 2026-12-08 — **Gate complet vert, story close**, sur idefix, tête `819efeffa` : gate-ci 7493 passés, 0 échoué (run `20261208-081921`, arrêté ensuite avant son frontend, qui attendait une place de mémoire) ; frontend 7040 tests Vitest passés et E2E complet 657 passés, 22 ignorés, 7 échoués (run `20261208-103752`, même tête). Les sept échecs sont ceux de la KF-029 (#97), contrôlés fichier par fichier : `mode-expert` 26 et 41, `onboarding-path-b` 65 et 92, `onboarding` 57, 77 et 150.
