# Story 73-2 : les tests datés de 2026 passent le 1er janvier 2027, et les mutations de la 35-5a se jouent à chaque site (#1125, #1127)

Status: drafted

*Fiche rédigée le 2026-12-01 par un agent de rédaction (`bmad-create-story`), code lu sur `main` à `cf05d21f1`, sans
exécuter ni `cargo`, ni `docker`, ni `curl`, ni `faketime` : tout ce qui suit est établi à la lecture ; ce qui demande
une exécution est prescrit au développement et nommé comme tel. Epic 73
(`_bmad-output/planning-artifacts/epic-73-corrections-suite.md`), priorité P3 avec **échéance réelle le 2026-12-31**.
Release visée : celle du vendredi 2026-12-04, sinon la release intermédiaire de la semaine suivante ; dans tous les cas
**avant le 2026-12-26** (le premier rouge à l'heure réelle, voir § *Constats*). Aucune migration, aucune ligne de code de
production.*

## Story

En tant que mainteneur de Kesh, je veux que la suite entière (Rust, Vitest, Playwright) reste verte le 1er janvier 2027
et au-delà, et que chaque site de la 35-5a qui lit la date du jour soit tué par sa propre mutation, afin que #1125 et
#1127 se ferment sur une preuve exécutée, et non sur une lecture.

## Constats lus sur `main` (`cf05d21f1`)

### Ce qui est déjà fait, et ne se refait pas

L'issue #1125 date du 2026-11-12 ; ses sites d'origine ont été traités depuis. **La fiche ne reprend pas ce qui est
corrigé**, elle le rétablit au code :

| Site cité par #1125 | État sur `main` | Preuve lue |
|---|---|---|
| `bank_statements_manual_e2e.rs:218-220` | **décor volontairement fixe** : l'exercice 2026 de `setup()` (21 tests) reste, les tests qui datent au jour en dérivent leur propre exercice | `:1064` et `:1073` (`aujourd_hui_test().year() - 1`), `:1087-1092` |
| `admin_full_import_e2e.rs:4972` | converti : l'exercice et les comptes suivent `aujourd_hui_test().year()` | `:4897`, `:4909` |
| `journal_entries_modification.rs` | converti | `:311`, `:332` (commentaires de la 36-7a) ; plus aucun littéral `2026` |
| `migrations_upgrade_path.rs:1498` | converti (aucun littéral `2026` près du site) | `:1488-1505` |
| `opening_complement_repository.rs` (`year_span(2026)`) | **encore des `year_span(2026)`** (`:251`, `:282`, `:303`), mais datés avec `today = d(2026, 6, 1)` : un décor en vase clos, sans lecture du jour | `:251-259` ; à confirmer par la campagne |
| `open_items_invariant.rs:180` | converti : `a2` suit le jour sous le verrou glissant (jour − 300) | `:196-200` |
| `dates_bornes_e2e.rs:1010` (témoin `"2027-01-01"`) | converti : `echeance_temoin()` = jour + 30 | `:60-70` |

Journal de la décision : la 36-7a (`done`, publiée en 0.18.0) a corrigé **treize** rouges de 2027 et prouvé la suite verte
sous `2027-01-04T10:00:00Z`, `2026-12-31T23:30:00Z` et `2029-06-15T10:00:00Z` (`docs/testing.md:121`). **Ce qui reste de
#1125 est donc de deux espèces** : (i) ce qui rougit sous un instant **antérieur** (neuf tests, ex-36-7b/48-5), qui n'est
jamais rouge à l'heure réelle ; (ii) **ce qui a été écrit depuis la campagne** (la tête de la 0.18.0 est le 2026-11-16 ;
35 commits ont suivi jusqu'à `cf05d21f1`), que la campagne n'a jamais vu.

### Un rouge réel au 2027-01-01, encore au code

- `frontend/tests/e2e/supplier-internal-number.spec.ts:241` : `toContainText('KF-2026-0001')`, l'aperçu d'un format
  `KF-{YEAR}-{SEQ:04}` avec une année littérale. Relevé par la 35-5c (commentaire de #1125), **non corrigé** :
  `:249` (`/^KF-\d{4}-\d{4,}$/`) montre que le test sait déjà tolérer l'année. Il rougit **à l'heure réelle** dès le
  2027-01-01 (si l'aperçu suit l'année du jour : à lire au code de l'aperçu, étape 0). Remède : année d'`todayInZurich()`.

### Les neuf rouges sous un instant antérieur (ex-36-7b, ex-48-5)

Relevé de la fiche `36-7b-tests-bornes-anterieures.md` (statut `superseded`, reprise par la 48-5 `ready-for-dev`, qui
n'a pas de fiche propre) : sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z`, neuf tests rougissent parce qu'ils posent une
date fixe de 2026 que le jour du test n'a pas encore atteinte. **Ils ne rougissent ni à l'heure réelle ni en 2027**, mais
`docs/testing.md:119` les déclare « exception (a) », et #1125 reste ouverte pour eux. Lignes relues sur `main` :

| Test | Site | Remède proposé |
|---|---|---|
| `admin_full_import_e2e::full_import_letters_a_reopened_historical_piece` | `:2004` `from_ymd_opt(2026, 3, 31)`, garde `:2007` | année calculée (N-1) |
| `admin_full_import_e2e::validating_a_backdated_invoice_is_refused_by_the_period_lock` | `:2278` `from_ymd_opt(2026, 6, 30)`, garde `:2280` | année calculée (N-1) |
| `invoice_echeancier_e2e::settlement_cancel_blocked_by_closed_lettering` | `NaiveDate::from_ymd_opt(2026, 4, 15)` | année calculée (N-1) |
| `reconciliation_e2e::unreconcile_of_a_closed_lettering_is_refused_in_its_family` | `paid_on = from_ymd_opt(2026, 5, 15)` | année calculée (N-1) |
| `supplier_settlement_cancel_e2e::cancel_blocked_by_closed_lettering` | `paid_on = from_ymd_opt(2026, 6, 20)` | année calculée (N-1) |
| `project_reports_e2e::project_expenses_cumulative_mode` | `entry_date … from_ymd_opt(2026, 6, 1)` | `asOf` explicite, ou jour − k |
| `services_rollout::ac11_a_les_services_lisent_en_lecture_seule` | `poser_livres` : `from_ymd_opt(2026, 6, 1)` | `asOf` explicite, ou jour − k |
| `supplier_invoice_draft_e2e::the_open_items_document_carries_both_numbers` | `"paymentDate": "2026-06-20"` | `asOf` explicite, ou jour − k |
| `kesh-db::supplier_invoices_draft::cancelled_invoice_returns_to_draft` | `jour(2026, 6, 15)` | année calculée (N-1) |

Les numéros de ligne de ce tableau sont ceux de la fiche d'origine pour les sites que le code a déplacés : **à relire à
l'étape 0** (`grep -nE '\b2026\b'` sur chaque fichier), avant tout correctif. Règle des remèdes : `docs/testing.md:121`
(« N = l'année d'`aujourd_hui_test()` ; pièces passées en N-1 ; verrou glissant par `jours_avant(k)` ; une date de décor
partagé ne change pas, le test en dérive sa copie »).

### Inventaire clos, par couche (grep du symptôme, lu à `cf05d21f1`)

**Le symptôme** : une date ou un exercice fixe de 2026 qui rencontre un jugement « au jour » (lecture de l'horloge, du
jour du serveur, ou de MariaDB). Un littéral seul ne suffit pas : sur 4 033 occurrences de `2026` dans `crates/*/tests`,
l'écrasante majorité est un décor en vase clos (relevé CAMT, migrations numérotées `2026…`, noms de fichiers). L'inventaire
s'établit donc en trois filtres, comptés depuis la source :

| Couche | Population | Candidats (littéral 2026 **et** lecture du jour) | Dont déjà vus par la campagne de la 36-7a |
|---|---|---|---|
| Rust, `crates/*/tests` (`#[sqlx::test]`, ~4 738 tests) | 150 fichiers portent une date de 2026 (`'2026-MM`, `from_ymd_opt(2026`, `(2026, m, j)`, `year_span(2026`, `"Exercice 2026"`) | **78 fichiers** : kesh-api 38, kesh-db 31, kesh-report 9 | **61** ; **17 sont postérieurs** (ajoutés depuis `v0.18.0`, liste ci-dessous) |
| Rust, `crates/*/src` (tests unitaires et `mod tests`) | 153 sites de lecture du jour dans `src`, dont les tests | exceptions (b) et (c) de `docs/testing.md:119` ; reste tenu par la garde `date_du_jour_garde.rs` | tous |
| Vitest, `frontend/src` | 36 fichiers de test lisent l'horloge ; 34 portent `2026` | **26** sans `useFakeTimers`/`setSystemTime`/`pinClock` ; **8** épinglés | non joués (Vitest ne lit pas la variable) |
| Playwright, `frontend/tests/e2e` | 141 specs ; ~30 portent un littéral 2026 et un `todayInZurich`/`new Date` | **1 rouge connu** (`supplier-internal-number.spec.ts:241`), le reste à la campagne | sonde `horloge-sonde.spec.ts` seule |
| Fixtures et seeds | `scripts/seed-dev-db.sql`, `crates/kesh-seed/src` : **0** littéral `2026` ; fixtures CAMT (`v04_overlap.xml` 18, `camt053_v04_overlap.xml` 18, `v04_minimal` 12) | **aucun** : relevés datés de 2026 volontairement (dates de pièces d'un décor) | sans objet |

Les **17 fichiers Rust postérieurs à la campagne** (à jouer en premier, car personne ne les a vus sous 2027) :
`kesh-api/tests/` : `email_test_e2e.rs`, `exchange_rates_api_e2e.rs`, `exchange_rates_fetch_e2e.rs`,
`journal_entry_documents_e2e.rs`, `paypal_import_e2e.rs`, `stripe_client.rs`, `stripe_import_e2e.rs`,
`wise_import_e2e.rs` ; `kesh-db/tests/` : `grouped_settlements.rs`, `grouped_settlements_supplier.rs`,
`journal_entries_foreign_currency.rs`, `journal_entry_conversions.rs`, `journal_entry_duplicate.rs`,
`reconciliation_group_candidates.rs` ; `kesh-report/tests/` : `documents.rs`, `rapports_en_devise.rs`,
`rapports_mono_devise.rs`.

**Classement des sites par remède** (lecture ; la colonne de preuve est la campagne, § *Méthode de preuve*) :

| Famille | Sites lus | Remède |
|---|---|---|
| **Rien : date volontairement fixe, horloge arrêtée sur 2026** | `email_test_e2e.rs:53` (« 28 novembre 2026 à Zurich »), `exchange_rates_fetch_e2e.rs:52` (« lundi 16.11.2026 »), `exchange_rates_api_e2e.rs` (`avec_horloge(state, instant())`, `:195`) | aucun : l'horloge est arrêtée par le test, indépendante d'aujourd'hui |
| **Rien : fonction pure, sans base** | `journal_entries.rs` (lib) `mod verdict_de_datation`, `j(m, d)` = `from_ymd_opt(2026, m, d)` (`:3335`) ; `stripe_client.rs:438` (`debut_du_jour_suisse(jour(2026, 11, 1))`) | aucun |
| **Rien : décor en vase clos, exercices 2026 et 2027 posés par le test** | `rapports_en_devise.rs:147`/`:679` (FY 2026 et FY 2027), `rapports_mono_devise.rs:97` (FY 2026 seul : à confirmer, pièces et rapports portent des dates explicites) | aucun si la campagne reste verte |
| **Exceptions (b) et (c) tenues par la garde** | `journal_entries.rs` (lib) `setup()` `:4135` (`jour_suisse(Utc::now())`, jour réel lu une fois), `middleware/auth.rs:302` `test_state()` | aucun : la garde `date_du_jour_garde.rs` tient close la liste |
| **À corriger** | les neuf tests de l'instant antérieur (tableau ci-dessus) ; `supplier-internal-number.spec.ts:241` | année calculée, `jours_avant(k)`, `asOf` explicite, `todayInZurich()` |
| **À prouver par la campagne** | `paypal_import_e2e.rs:1152`, `stripe_import_e2e.rs:1102`, `wise_import_e2e.rs:1389` (jour du test mêlé à des relevés et règlements fixes de 2026, refusés `409 BANK_ACCOUNT_IS_PROVIDER` avant tout écrit) ; les `NOW()` des fixtures de `grouped_settlements*.rs`, `reconciliation_group_candidates.rs`, `documents.rs`, `journal_entries_foreign_currency.rs` (horodatages, non dates comptables) ; les 26 Vitest non épinglés | rien tant que la campagne est verte ; correctif à la ligne du premier rouge |

**Les rouges attendus sous faketime sont déjà connus** (`docs/testing.md:134`) : six tests Rust dont les durées sont
calculées sur l'horloge du processus et jugées par `NOW(3)` de MariaDB (`refresh_tokens_repository` ×2,
`password_reset_tokens_repository::expired_token_is_not_valid`, `password_recovery_e2e::expired_token_returns_generic_400`,
`cles_mcp_e2e::cle_expiree_refusee`, `admin_auto_backup_e2e::partiels_residuels_supprimes`) et `audit-log.spec.ts:56`.
**Ils ne comptent pas comme défaut de 2027** : verts sous `KESH_TEST_INSTANT` seul, rouges sous faketime pour une raison
sans rapport avec l'année. À ne pas « corriger » ici ; à reclasser seulement si la campagne en montre d'autres.

### #1127 : les mutations d'un seul site

Constat de la 35-5a (`35-5a-date-du-jour-horloge.md`, § *LOW non traités*, A4). Les tests d'AC2 (solde d'ouverture) et
d'AC3 (contre-passation et annulations) enchaînent plusieurs sites qui lisent la date du jour ; **M3** (« un site qui lit
`Utc::now()` ») n'a été jouée que sur `journal_entries.rs` et **M7** (« la contre-passation de l'annulation relit
l'horloge ») que sur l'annulation du règlement d'une facture client (`ac3_annulation_d_un_reglement_client_la_nuit`). Pour
les autres, la couverture est « établie par lecture ». Les tests sont dans
`crates/kesh-api/tests/jour_suisse_nuit_e2e.rs` (`ac2_solde_d_ouverture_la_nuit_du_nouvel_an` `:565`,
`ac3_contre_passation_la_nuit_du_nouvel_an` `:641`, `ac3_annulation_d_un_reglement_client_la_nuit` `:664`,
`ac3_annulation_d_une_facture_fournisseur_la_nuit` `:685`, `ac3_annulation_d_un_reglement_fournisseur_la_nuit` `:704`,
`ac3_annulation_d_un_rapprochement_la_nuit` `:739`, et les cas « sans exercice au jour suisse » `:788`, `:819`). Les sites
de production à muter, relus : `routes/bank_accounts.rs` (`state.horloge.aujourd_hui()` à `:1433`, `:1708`, `:2323`),
`routes/opening_balances.rs` (`:284`, `:684`), `routes/onboarding.rs` (`:271`, `:1048`), `routes/journal_entries.rs:577`,
et les sites du noyau (`ReversalDating::Today`, rang 5 d'`settlement_cancellation.rs`, `lock_books`/`unlock_books` de
`companies.rs`), dont les lignes **se relisent à l'étape 0** : les numéros de la fiche 35-5a (`:2935`, `:172`, `:1013`,
`:1100`) ont bougé. **Ce qui manque** : un rouge de départ relevé **à chaque** assertion de ces tests, et une mutation
par site, tuée par une assertion nommée.

## Décisions

- **D1 — Remède par site** : année calculée, `jours_avant(k)`, `asOf` explicite, ou rien, selon la règle de
  `docs/testing.md:121`. Une date de décor partagé ne change pas ; le test en dérive sa copie.
- **D2 — La preuve est une campagne, non un grep.** Aucun inventaire de littéraux ne prouve qu'un test passe en 2027 : ce
  qui prouve, c'est la suite jouée sous l'horloge de 2027. L'inventaire sert à **ordonner** la campagne et à nommer les
  exceptions ; le critère de clôture est le **vert de la campagne**, non l'épuisement de la liste.
- **D3 — Pas d'horloge simulée globale à écrire.** Les trois moyens existent : `KESH_TEST_INSTANT` (suite Rust, bancs de
  tests), `faketime` (processus : serveur lancé, runner Playwright, navigateur), préchargement Node (Vitest) ; `pinClock`
  (`frontend/src/lib/shared/utils/pin-clock.test-helper.ts`) et `common::horloge::avec_horloge` sont les épinglages locaux.
  *Écartée* : une horloge mondiale commune aux trois couches — l'état d'un processus Rust (`HorlogeFixe`), d'un runner Node
  et de MariaDB (qui reste à l'heure réelle) ne se rejoignent pas ; la limite de MariaDB est documentée (`:134`).
- **D4 — Les neuf rouges sous instant antérieur sont dans le périmètre** (#1125 ne se ferme qu'avec eux), mais **après**
  les rouges réels de 2027 : l'ordre des tâches suit l'échéance.
- **D5 — Une issue pour ce qui sort du lot** : un défaut de **production** révélé par la campagne (comme #1208, #1209,
  #1210 le furent par la 36-7a) s'ouvre en issue, ne se corrige pas ici ; un rouge de test sans rapport avec l'année
  (famille de faketime) se classe, ne se corrige pas.
- **D6 — Une garde statique contre le retour des littéraux** (interdire `from_ymd_opt(2026` près d'une lecture du jour)
  est **écartée** : la lecture ne suffit pas à distinguer un décor volontaire d'un défaut, et la garde existante
  (`date_du_jour_garde.rs`, `local-date-guard.test.ts`) tient déjà les lectures du jour. La campagne annuelle de
  `docs/testing.md:121` est le filet ; elle s'écrit au rappel de fin d'année.

## Critères d'acceptation

1. **AC1 — La suite Rust verte sous 2027.** `KESH_TEST_INSTANT=2027-01-04T10:00:00Z scripts/test-fast.sh --ci`,
   `…=2026-12-31T23:30:00Z` (jour suisse 2027-01-01, jour UTC 2026-12-31) et `…=2029-06-15T10:00:00Z` : **0 échec**, aux
   rouges de charge nommés près. Journaux `kesh-gate-logs/e732/`. Chaque rouge se classe : défaut de test (corrigé),
   défaut de production (issue, D5), rouge de la famille faketime (nommé).
2. **AC2 — La suite Rust sous horloge de processus.** nextest sous `faketime '@2027-01-04 11:00:00'` (recette de
   `docs/testing.md:124-134`, cargo à l'heure réelle, borné par `timeout`) : les seuls rouges sont les **six** de la liste
   connue ; tout autre rouge est classé comme à l'AC1.
3. **AC3 — Les 17 fichiers postérieurs à la campagne** sont rejoués sous les trois instants de l'AC1 par un **filtre
   nommé** (`-E 'binary(…) | …'`) avant la suite entière, et leur verdict est écrit au Change Log fichier par fichier.
4. **AC4 — Vitest sous 2027.** `npm run test:unit` sous préchargement Node décalant `Date` à `2027-01-04T10:00:00Z`
   (`NODE_OPTIONS="--import <fichier>"`, fichier **hors dépôt**, `docs/testing.md:135`) : 0 échec ; les 26 fichiers non
   épinglés sont nommés, leur verdict écrit. Un test rouge est corrigé par `pinClock`, non par une date plus lointaine.
5. **AC5 — Playwright sous 2027.** La sonde `horloge-sonde.spec.ts` d'abord, avec `KESH_SONDE_JOUR_ATTENDU=2027-01-04`,
   puis l'E2E complet, serveur et runner sous `faketime` (`docs/testing.md:134`) : les seuls rouges sont les **échecs
   attendus** du dépôt (§ *Les échecs attendus*, KF-029) plus `audit-log.spec.ts:56` ; `supplier-internal-number.spec.ts`
   vert. Un échec n'est « attendu » que prouvé (rejoué sur `main`, même environnement).
6. **AC6 — Les neuf rouges de l'instant antérieur sont verts** : `scripts/test-fast.sh --ci` sous
   `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` : 0 échec ; les neuf tests du tableau passent. Un instant antérieur au
   2026-01-01 ou postérieur au 2029-12-31 n'est pas visé (exercice de la base de dev 2020-2030, garde `y <= 2029`).
7. **AC7 — `supplier-internal-number.spec.ts:241`** attend l'aperçu de l'**année du jour de Zurich**
   (`todayInZurich().slice(0, 4)`), non `2026`.
8. **AC8 — Les mutations de la 35-5a à chaque site (#1127).** Pour chaque site de la liste de § *Les mutations à jouer*,
   la mutation (repasser au jour UTC, M3 ; relire l'horloge réelle, M7) est jouée **et tuée par une assertion nommée**,
   journal `kesh-gate-logs/e732/mut/M<n>.log`. Un site dont la mutation ne rougit se dit : test muet, ou équivalent
   constaté (raison lue), jamais déclaré par simple lecture.
9. **AC9 — Le rouge de départ de chaque assertion de #1127** est relevé : pour chaque test d'AC2 et d'AC3 de la
   35-5a, le code de départ (avant la 35-5a, ou la mutation M1) rougit **à chaque assertion**, non à la première seule ;
   le relevé liste assertion par assertion (voir § *Tests*).
10. **AC10 — Aucune ligne de production ne bouge** : `git diff --stat origin/main...HEAD -- 'crates/*/src/*'
    'crates/*/src/**' 'frontend/src'` ne contient que des fichiers de test (`*.test.ts`, `pin-clock.test-helper.ts`).
11. **AC11 — Les docs disent vrai** : `docs/testing.md:119` n'annonce plus l'exception (a) des neuf tests ; la recette
    de fin d'année (`:121`) nomme les instants rejoués et la date du rejeu ; aucun manuel d'utilisateur ne change.
12. **AC12 — La garde est intacte** : `date_du_jour_garde.rs` et `local-date-guard.test.ts` verts sans retouche de
    leurs listes closes.

## Les mutations à jouer (#1127)

Chaque mutation s'applique à **un site de production**, est commitée avant d'être jouée, se restaure par
`git restore --worktree -- <fichier>` puis `touch` (binaire périmé), et se joue sous
`KESH_TEST_INSTANT=2025-12-31T23:30:00Z` ou l'instant du test nommé (la nuit où jours UTC et suisse diffèrent).

| M | Site muté (relu à l'étape 0) | Mutation | Test qui la tue (attendu) |
|---|---|---|---|
| M3-a | `bank_accounts.rs` création d'un compte avec solde d'ouverture (`:1433`) | `state.horloge.aujourd_hui()` → jour UTC | `ac2_solde_d_ouverture_la_nuit_du_nouvel_an` (assertion « écriture datée `2026-01-01` dans l'exercice 2026 ») |
| M3-b | `bank_accounts.rs` solde d'ouverture d'un compte existant (`:1708`) | idem | idem, second appel |
| M3-c | `opening_balances.rs` statut du complément (`:284`, `GET`, `branch: Today`) | idem | idem, assertion du statut |
| M3-d | `opening_balances.rs` complément (`:684`, `POST /complete`) | idem | idem, assertion de la date de l'écriture |
| M3-e | `onboarding.rs` année du premier exercice (`:1048`) | idem | `ac5` de la 35-5a (finalisation du chemin B) ; à nommer à l'étape 0 |
| M3-f | rang 5 d'`settlement_cancellation.rs` (exercice ouvert au jour d'annulation) | idem | `ac3_sans_exercice_au_jour_suisse_l_annulation_passe` (`:788`) et `…_d_un_paiement_fournisseur_passe` (`:819`) |
| M3-g | `lock_books` / `unlock_books` (`companies.rs`) | idem | `ac4_verrouiller_jusqu_a_hier_la_nuit` (`:903`), `…_une_nuit_d_ete` (`:911`), `ac4_lever_le_verrou_jusqu_a_hier_la_nuit` (`:919`) — la 35-5a en a déjà joué une (M4) : recompter, ne pas rejouer à l'identique |
| M7-a | annulation d'une facture fournisseur validée (`supplier_invoices.rs`, la date de l'écriture inverse) | relit l'horloge au lieu de la date du bloqueur | `ac3_annulation_d_une_facture_fournisseur_la_nuit` (`:685`) |
| M7-b | annulation du règlement d'une facture fournisseur | idem | `ac3_annulation_d_un_reglement_fournisseur_la_nuit` (`:704`) |
| M7-c | annulation d'un rapprochement (`reconciliation_cancel.rs`) | idem | `ac3_annulation_d_un_rapprochement_la_nuit` (`:739`) |
| M7-d | contre-passation directe (`routes/journal_entries.rs:577`) | idem | `ac3_contre_passation_la_nuit_du_nouvel_an` (`:641`) — M3 y a déjà été jouée ; recompter |

**Ce qui est joué une seule fois par la 35-5a** (M3 sur `journal_entries.rs`, M7 sur le règlement client) **ne se
rejoue pas** : la ligne du tableau se barre au Change Log, avec la référence du journal d'origine.

## Tests à écrire, et la preuve du rouge

La story **corrige des montages** (neuf tests Rust, une spec Playwright) et **ajoute zéro test de production** ; si une
assertion manque à un site de #1127 (une mutation qui reste verte), un test s'ajoute dans
`jour_suisse_nuit_e2e.rs`, rouge d'abord, nommé `ac2_`/`ac3_…` selon le site, avec l'assertion qui tue la mutation.

- **Rouge de départ, #1125** : le relevé de la fiche d'origine (`inventaire-B2026.log`) se **rejoue à l'étape 0** à la tête
  de la branche, journal `kesh-gate-logs/e732/rouges.log` ; les neuf rouges sous `2026-03-10T23:30:00Z` sont attendus, le
  nombre exact se **recompte**.
- **Sonde positive du harnais** : un test corrigé rougit sous `KESH_TEST_INSTANT=pas-un-instant` (panique d'`instant_de_test`) ;
  un grep « vide » sur une famille corrigée éveille le soupçon (§ *Propagation post-patch* du `CLAUDE.md`).
- **Rouge de départ, #1127** : pour chaque test d'AC2 et d'AC3, relever **chaque** assertion qui rougit à la mutation
  M1 (jour UTC partout), non la première seule ; un tableau « assertion → rouge ? » au Change Log.

## Tâches

1. **Étape 0** : brancher depuis `main` ; relire `docs/testing.md:119-135` ; rejouer les rouges de départ (AC6, AC9) ;
   relire au code les numéros de ligne de tout le document (§ *Constats*) et corriger la fiche si l'un a bougé ; lire au
   code de l'aperçu de la numérotation interne (frontend) si l'année vient du jour (AC7).
2. **Campagne 2027** (dans cet ordre, une commande lourde à la fois, sous `flock` et `mem-guard`) : les 17 fichiers
   postérieurs (AC3) ; la suite Rust sous les trois instants (AC1) ; nextest sous faketime (AC2) ; Vitest sous préchargement
   (AC4) ; E2E sous faketime (AC5). Journaux classés rouge par rouge.
3. Corriger les rouges de test trouvés (D1), dont `supplier-internal-number.spec.ts:241` (AC7) ; ouvrir en issue tout
   défaut de production (D5).
4. Corriger les neuf montages de l'instant antérieur (AC6) ; relancer AC1 et AC6.
5. Mutations de #1127 (AC8, AC9) ; ajouter l'assertion qui manque, le cas échéant.
6. Documentation (`docs/testing.md:119` et `:121`, AC11).
7. Gates (§ *Dev Notes*) → `Status: review`, Dev Agent Record, prompt de la revue P1 de la story, recette visuelle
   sans objet (aucun contrôle visible touché).

## Note de version

*Modifié* — Les tests de Kesh restent verts après le 31 décembre 2026 et sous tout instant de test de 2026 à 2029 ;
les mutations qui garantissent le jour de Zurich la nuit sont jouées à chaque site. Aucun changement pour l'utilisateur.
(refs #1125, refs #1127)

## Dev Notes

### Hors périmètre

- La correction d'un défaut de **production** révélé par la campagne : issue séparée (D5), à la manière de #1208 à #1210.
- Les six rouges de la famille faketime et `audit-log.spec.ts:56` : connus, sans rapport avec l'année.
- L'exercice de la base de dev (2020-2030) : au-delà de 2029, la suite n'est pas établie ; à écrire en issue seulement si
  la campagne le demande, sans rien changer ici.
- La story 48-5 (`ready-for-dev`, sans fiche) et la fiche `36-7b` (`superseded`) : **reprises par cette story**. Au
  passage en `done`, `sprint-status.yaml` passe la 48-5 en `superseded`, avec la référence à la 73-2 (le jour de la
  clôture, non maintenant).

### Modules touchés (règle de splitting)

Cinq modules, borne atteinte : `kesh-api` (tests : neuf à douze fichiers, dont `jour_suisse_nuit_e2e.rs`),
`kesh-db` (tests : `supplier_invoices_draft.rs`, au besoin d'autres de la campagne), `kesh-report` (tests, seulement si la
campagne le montre), `frontend` (`tests/e2e/supplier-internal-number.spec.ts`, et au besoin des `*.test.ts`),
`docs` (`testing.md`). **Aucun fichier de production.** **Déclaration de découpage** : si la campagne trouve plus de
quinze fichiers à corriger, ou touche un sixième module (un crate de `src`), la story se **découpe** — 73-2a (rouges réels
de 2027, échéance 2026-12-31 : AC1 à AC5, AC7) et 73-2b (instant antérieur, AC6, et mutations de #1127, AC8 et AC9) —
sans cycle de dépendance (73-2b part de 73-2a fusionnée). Le signal se déclare au Project Lead avec le constat au Change
Log.

### Fichiers communs

`docs/testing.md` (avec toute story de l'Epic 73 qui l'édite : un conflit se résout en gardant les deux côtés) ;
`supplier_invoice_draft_e2e.rs`, `reconciliation_e2e.rs`, `invoice_echeancier_e2e.rs` : à surveiller avec les stories de
l'Epic 67 (TVA de l'avoir, contre-passations d'un autre exercice) et de l'Epic 71, qui y ajoutent des tests.

### Ressources réservées

- **Port du serveur de test : `3732`** ; **bases `kesh_732` et `kesh_e2e_732`** (clé courte `732`) ; MariaDB de dev
  partagé, jamais redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 2). E2E : `KESH_COOKIE_SECURE=false`,
  `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` (`docs/testing.md` § *Prérequis Playwright local*).
- Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e732/` (mutations dans `mut/`). Verrou de gate :
  `flock /home/gcorbaz/devel/kesh-gate-logs/.gate.lock scripts/mem-guard.sh …`.
- **Faketime** : cargo et rustc **ne tournent jamais sous faketime** (blocage constaté le 2026-11-16) ; l'archive nextest se
  construit à l'heure réelle et s'exécute par `cargo-nextest` appelé directement, `timeout` obligatoire.

### Gates

- Entre deux remédiations : gate ciblé (`cargo nextest run -E 'binary(<touché>)'`, fmt, clippy). **`kesh-db` touché** :
  gate complet dès le premier patch qui y touche un test.
- Passage en `review` : `scripts/test-fast.sh --ci` à l'heure réelle et sous les trois instants de l'AC1 et celui de
  l'AC6, `scripts/gate-ci.sh` sur la base de la place, `npm run check`, `npm run lint-i18n-ownership`,
  `npm run test:unit`, `npm run build`.
- Clôture : E2E complet à l'heure réelle au **dernier commit de code**, puis la campagne E2E de l'AC5.
- Le story file n'affirme que ce qui a tourné.

### Axes de la revue (à nommer dans chaque prompt de passe)

Axes à exercer et déclarer **exercés/non exercés** : la lecture de chaque correctif contre la règle de
`docs/testing.md:121` ; la sonde positive de chaque famille ; une mutation par site ; la propagation (grep de la **valeur**
`\b2026\b` sur les tests touchés, du jeton `KF-2026` et de `2027-01-01`) ; l'absence de toute ligne de production ;
**le manuel** (`docs/manual/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucun contrôle
visible n'est touché, le grep doit le **confirmer**, non le supposer.
