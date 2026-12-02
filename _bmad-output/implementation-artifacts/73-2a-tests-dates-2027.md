# Story 73-2a : les tests datés de 2026 passent le 1er janvier 2027 (#1125)

Status: drafted

<!-- Fille de `73-2-tests-dates-2026.md` (découpée le 2026-12-01 : règle de splitting préventif, la validation recycle ; signal déclaré au Project Lead). Reprend **#1125 entière** de la mère (KF-060 : tests datés de 2026, échéance réelle le 2026-12-31) : AC1 à AC7, AC10 à AC12, D1 à D7, tâches 1 à 4, 6, 6-bis et 7. Épic : `planning-artifacts/epic-73-corrections-suite.md`. Clé `sprint-status.yaml` : `73-2a-tests-dates-2027`. Fiche sœur : `73-2b-mutations-jour-suisse.md` (#1127 entière : AC8 et AC9, les sept mutations). Les constats, décisions, critères, tests, tâches et l'historique des validations P1 à P4 ci-dessous sont ceux de la mère, à l'identique, sauf les passages de #1127, retirés d'ici et portés par la fille sœur ; la numérotation des AC, des décisions et des tâches de la mère est conservée (pas de renumérotation) pour que les renvois restent valables. Ressources de cette fille : port **3732**, bases **`kesh_732`** et **`kesh_e2e_732`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e732/`. -->

*Fiche rédigée le 2026-12-01 par un agent de rédaction (`bmad-create-story`), code lu sur `main` à `cf05d21f1`, sans
exécuter ni `cargo`, ni `docker`, ni `curl`, ni `faketime` : tout ce qui suit est établi à la lecture ; ce qui demande
une exécution est prescrit au développement et nommé comme tel. Epic 73
(`_bmad-output/planning-artifacts/epic-73-corrections-suite.md`), priorité P3 avec **échéance réelle le 2026-12-31**.
Release visée : celle du vendredi 2026-12-04, sinon la release intermédiaire de la semaine suivante ; dans tous les cas
**avant le 2026-12-26** (le premier rouge à l'heure réelle, voir § *Constats*). Aucune migration, aucune ligne de code de
production.*

*Validation P3 (2026-12-01, Opus) : 0/0/4/3 remédiée, plus la décision D7 du Project Lead (préchargement Vitest versé
sous `scripts/`), voir § *Validation P3*.*

*Validation P4 (2026-12-01, Sonnet) : 0/0/2/3 remédiée, voir § *Validation P4* ; recyclage constaté, signal de
splitting déclaré ; P5 à lancer.*

*Validation P5 (2026-12-01, Opus, sur cette fille) : 0/0/2/6 remédiée, voir § *Validation P5* ; recyclage persistant
(AC5 et recettes copiées), signal redéclaré ; P6 à lancer.*

*Validation P2 (2026-12-01, Sonnet) : 0/0/2/5 remédiée, voir § *Validation P2*.*

*Validation P1 (2026-12-01, contexte frais) : sites relus sur `main` à `0865ab9f7` (deux commits après `cf05d21f1`, qui ne
touchent aucun des fichiers de test cités ici, `wise_reconciliation_e2e.rs` excepté) ; corrections portées dans le texte,
détail en § *Validation P1*.*

## Story

En tant que mainteneur de Kesh, je veux que la suite entière (Rust, Vitest, Playwright) reste verte le 1er janvier 2027
et au-delà, afin que #1125 se ferme sur une preuve exécutée, et non sur une lecture. *(La seconde moitié de la story
de la mère, « chaque site de la 35-5a qui lit la date du jour tué par sa propre mutation » (#1127), est portée par la
fille sœur `73-2b-mutations-jour-suisse`.)*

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

### `supplier-internal-number.spec.ts:241` : pas un rouge de 2027, et réglé par la 71-2a

*(Corrigé par la validation P1 : la fiche le donnait pour « un rouge réel au 2027-01-01 ».)*

- Sur `main` (`0865ab9f7`), la spec attend `toContainText('KF-2026-0001')` **et** l'aperçu est figé sur 2026 **dans le
  code de production** : `frontend/src/routes/(app)/settings/invoicing/+page.svelte:236`,
  `previewInvoiceNumber(supplierFormat, 2026, '', 1)` (de même `:215` et `:229` pour les factures et les avoirs). Les deux
  côtés disent 2026 quel que soit le jour : la spec **reste verte** le 2027-01-01, à l'heure réelle comme sous faketime.
  Le défaut est l'aperçu figé, un défaut de **production** (#1196), non un défaut de test.
- La story **71-2a** (`origin/story/71-2a-textes-titres-coque`, commit `177ad1584`, release du 2026-12-04) corrige les
  deux ensemble : l'aperçu prend `previewYear = Number(todayInZurich().slice(0, 4))` (`+page.svelte:43`, `:222`,
  `:236`, `:243` de sa branche) et la spec attend `` `KF-${todayInZurich().slice(0, 4)}-0001` `` (`:241-243`). Avec ou
  sans elle, le site ne rougit pas en 2027.
- **Conséquence pour la 73-2** : ce site sort du périmètre. Le corriger ici, comme le prescrivait l'ancienne AC7, aurait
  **créé** un rouge sur `main` dès le 2027-01-01 (spec à l'année du jour contre un aperçu figé sur 2026) et un conflit
  avec la 71-2a. La 73-2 ne touche pas `supplier-internal-number.spec.ts` ; la campagne E2E (AC5) le juge tel qu'il est
  sur la base de la branche.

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

Lignes relues par la validation P1 (`cf05d21f1`, fichiers inchangés jusqu'à `0865ab9f7`) : `invoice_echeancier_e2e`
fn `:1998`, date `:2022` ; `reconciliation_e2e` fn `:7519`, date `:7523` ; `supplier_settlement_cancel_e2e` fn `:804`,
date `:807` ; `project_reports_e2e` fn `:224`, la date est dans l'aide `post_expense` (`:131`) ; `services_rollout` fn
`:1254`, `poser_livres` (`:1255`), dates `:207`, `:240` ; `supplier_invoice_draft_e2e` fn `:1863`, `"2026-06-20"` dans une
aide appelée (candidats `:1843`, `:1853`) ; `kesh-db::supplier_invoices_draft` fn `:1659`, date `:1662` (voisin non
relevé : `cancelled_invoice_returns_to_draft_legacy_reversal_dated_today` `:1799`, même date `:1802`, à juger par le
rejeu). Ces numéros restent **à relire à l'étape 0** (`grep -nE '\b2026\b'` sur chaque fichier), avant tout correctif. Règle des remèdes : `docs/testing.md:121`
(« N = l'année d'`aujourd_hui_test()` ; pièces passées en N-1 ; verrou glissant par `jours_avant(k)` ; une date de décor
partagé ne change pas, le test en dérive sa copie »).

### Inventaire d'ordonnancement, par couche (formes connues, lu à `cf05d21f1`) — l'ensemble clos est la campagne

*(Corrigé par la validation P1 : la section s'intitulait « Inventaire clos » ; elle n'en est pas un.)*

**Le symptôme** : un test qui rougit quand le jour passe en 2027 (ou sous un instant antérieur). **L'ensemble clos des
sites qui ne résolvent pas est la liste des rouges de la campagne**, couche par couche (AC1, AC2, AC4, AC5, AC6) : chaque
rouge y est classé (défaut de test corrigé, défaut de production en issue, famille faketime nommée), et un vert de la
campagne ferme la couche. Le tableau ci-dessous n'est qu'un **filtre de formes** (un littéral de 2026 **et** une lecture
du jour **dans le fichier de test**) qui sert à ordonner la campagne ; il ne peut pas être clos, pour trois raisons :

- **le juge du jour est le plus souvent le serveur**, non le fichier de test : une date fixe de 2026 envoyée à une route
  qui la compare au jour (verrou, exercice, échéance) rougit sans que le fichier lise l'horloge. Exemple :
  `frontend/tests/e2e/supplier-invoice-draft-cycle.spec.ts` porte des dates fixes de 2026 (`:129`, `:478`, `:522`
  `requestedExecutionDate: '2026-07-31'`, `:699-701`) sans aucune lecture du jour ; le filtre ne le voit pas, la campagne
  si ;
- **les décomptes de la fiche d'origine ne se reproduisent pas** (commandes non écrites) ; ceux de la validation P1 sont
  donnés avec leur commande (ci-dessous) et se **recomptent à l'étape 0** ;
- **trois angles morts de la campagne elle-même**, assumés : (i) les **21** tests `#[ignore]` de `crates/*/tests`
  (`grep -rn '#\[ignore' crates/*/tests | wc -l`) ne tournent ni au gate ni en campagne (relevés réels hors dépôt,
  générateurs, bancs de coût, placeholder `reconciliation_e2e.rs:2282` ; **treize fichiers**, dont huit portent
  `\b2026\b`) ; l'étape 0 relit la **raison** de chacun et l'écrit au Change Log, un test à date fixe qui pourrait tourner
  sur la base de dev se rejoue une fois avec `--run-ignored all` ; les autres restent un angle mort assumé ; (ii) **MariaDB reste à l'heure réelle** sous les trois recettes (`docs/testing.md:134`) :
  un jugement par `NOW()`/`CURRENT_TIMESTAMP` côté base n'est jamais décalé — la garde `date_du_jour_garde.rs`
  (`CURDATE(`, `CURRENT_DATE`, `DATE(`) le tient hors de `crates/*/src` ; (iii) un instant autre que ceux rejoués
  (fin de mois, 29 février) n'est pas établi (`docs/testing.md:121`) ; (iv) *(validation P5)* **les doctests** ne
  tournent pas sous nextest : ni l'AC1 ni l'AC3 ne les jouent sous 2027 ; huit fichiers de `crates/*/src` portent un
  bloc de doctest (une ligne de commentaire `///` ou `//!` qui n'est qu'une clôture de code, nue ou `rust`) et un
  commentaire qui cite `\b2026\b`, à `c9ca4d24b` ; un doctest ne reçoit ni `KESH_TEST_INSTANT` ni l'horloge de test, il ne juge pas le jour —
  angle mort assumé, que le `cargo test` de la CI rejoue à l'heure réelle dès le 2027-01-01.

Commandes de la validation P1 (à la racine, `cf05d21f1`) :

```sh
P="'2026-[0-9]{2}|from_ymd_opt\(2026|\(2026, *[0-9]+, *[0-9]+\)|year_span\(2026|Exercice 2026"
grep -rlE "$P" crates/*/tests | sort > lit.txt                                   # 133 fichiers
grep -lE 'aujourd_hui_test|jours_avant|Utc::now|Local::now|horloge|CURDATE|NOW\(' $(cat lit.txt)   # 85 : api 46, db 30, report 9
# Vitest (frontend/) : fichiers *.test.ts|*.spec.ts de src (342) ; lisant le jour
#   (new Date()|Date.now(|todayInZurich|todayIso|aujourd) : 28 ; dont \b2026\b : 26 ; dont sans
#   useFakeTimers|setSystemTime|pinClock : 19. Sans filtre de lecture : 187 portent 2026, 168 non épinglés.
# Playwright : 141 specs (tests/e2e/*.spec.ts) ; 28 portent \b2026\b ; 5 de ces 28 lisent le jour
#   (todayInZurich|new Date(|ajouterJoursIso).
```

Les décomptes ci-dessous sont ceux de la fiche d'origine, **non reproduits** par la validation P1 (écarts : 150 contre
133, 78 contre 85, Vitest 36/34/26 contre 28/26/19, E2E « ~30 avec littéral **et** lecture » contre 28 avec littéral dont
5 avec lecture). Ils ne fondent aucun critère : seule la campagne en fonde.

| Couche | Population | Candidats (littéral 2026 **et** lecture du jour) | Dont déjà vus par la campagne de la 36-7a |
|---|---|---|---|
| Rust, `crates/*/tests` (`#[sqlx::test]`, ~4 738 tests) | 150 fichiers portent une date de 2026 (`'2026-MM`, `from_ymd_opt(2026`, `(2026, m, j)`, `year_span(2026`, `"Exercice 2026"`) | **78 fichiers** : kesh-api 38, kesh-db 31, kesh-report 9 (validation P1 : 133 puis 85, api 46, db 30, report 9) | **61** ; **17 sont postérieurs** (validation P1 : 20 ajoutés passent le filtre, 35 ajoutés portent un littéral, 81 modifiés ; liste ci-dessous) |
| Rust, `crates/*/src` (tests unitaires et `mod tests`) | 153 sites de lecture du jour dans `src`, dont les tests | exceptions (b) et (c) de `docs/testing.md:119` ; reste tenu par la garde `date_du_jour_garde.rs` | tous |
| Vitest, `frontend/src` | 36 fichiers de test lisent l'horloge ; 34 portent `2026` | **26** sans `useFakeTimers`/`setSystemTime`/`pinClock` ; **8** épinglés (validation P1 : 28 / 26 / 19 ; sans filtre de lecture, 168 fichiers non épinglés portent 2026) | joués sous préchargement par la 36-7a (`kesh-gate-logs/e36-7/ac6-vitest-A2027.log` : 3 709 verts) ; ce qui a été écrit depuis, non |
| Playwright, `frontend/tests/e2e` | 141 specs ; 28 portent un littéral 2026, dont 5 lisent le jour (validation P1) | **aucun rouge connu** (`supplier-internal-number.spec.ts:241` n'en est pas un, voir plus haut) ; les specs à dates fixes jugées par le serveur (`supplier-invoice-draft-cycle.spec.ts`) d'abord, le reste à la campagne | sonde `horloge-sonde.spec.ts` seule |
| Fixtures et seeds | `scripts/seed-dev-db.sql`, `crates/kesh-seed/src` : **0** littéral `2026` ; fixtures CAMT (`v04_overlap.xml` 18, `camt053_v04_overlap.xml` 18, `v04_minimal` 12) | **aucun** : relevés datés de 2026 volontairement (dates de pièces d'un décor) | sans objet |

**Les fichiers Rust que la campagne de la 36-7a n'a pas vus** (tête de la 0.18.0, tag `v0.18.0`, 2026-11-16 ; à jouer
en premier). *(Corrigé par la validation P1 : la fiche en nommait 17, liste incomplète.)* La population se calcule, elle
ne se recopie pas :

```sh
git diff --name-only --diff-filter=A v0.18.0 HEAD -- 'crates/*/tests/*' | LC_ALL=C sort > ajoutes.txt   # 160 fichiers ajoutés
LC_ALL=C comm -12 ajoutes.txt lit.txt      # 35 ajoutés portent un littéral de 2026 (motif P, voir ci-dessous)
git diff --name-only --diff-filter=M v0.18.0 HEAD -- 'crates/*/tests/*' | LC_ALL=C sort | LC_ALL=C comm -12 - lit.txt   # 81 modifiés
```

*(Corrigé par la validation P2 : le motif `P` ci-dessus porte une **apostrophe de tête** — `P="'2026-[0-9]{2}|…` — qui
restreint sa première branche aux dates entre apostrophes SQL ; il ne voit ni `"2026-06-20"` de `json!`, ni `2026-` hors
guillemets. Les chiffres 133 / 35 / 81 / 85 ne se reproduisent qu'avec cette apostrophe. **La population de l'AC3 se
calcule avec le motif large** `'\b2026\b'`, sur `--include=*.rs` :
`grep -rlE '\b2026\b' --include=*.rs crates/*/tests | LC_ALL=C sort > lit3.txt`, puis les deux `comm -12` ci-dessus sur
`lit3.txt` : **41 fichiers ajoutés** et **98 modifiés** à `781e4abd1` (contre 35 et 81). Les six que le motif étroit
omettait : `kesh-api/tests/account_groups_e2e.rs`, `common/sommes_de_controle.rs`, `invoice_line_types_e2e.rs`,
`journal_entries_fx_ecrans_e2e.rs`, `paypal_reconciliation_e2e.rs`, `kesh-db/tests/account_columns_inventory.rs`. Les
fichiers non `.rs` de `tests/fixtures/` ne sont pas des tests : ils ne comptent pas.)*

*(Validation P3 : 174 / 41 / 98 recomptés à `538d45169`, sans renommage depuis `v0.18.0` — `git diff --name-status -M`
ne rend que des `A` et des `M` ; écrire tout de même `--no-renames` dans les deux `git diff`, faute de quoi un fichier
renommé sortirait des deux listes. L'ensemble est **reproductible, non clos** : (i) deux des 41 ne sont pas des binaires
de test, mais des modules d'aide — `kesh-api/tests/common/sommes_de_controle.rs` (aucun test ; inclus par
`common/mod.rs`, employé par `email_test_e2e` et `mcp_outils_e2e`) et `kesh-api/tests/support/jeu_pme.rs` (employé par
`reports_e2e` et `reports_export_e2e`, deux fichiers **modifiés**) : un filtre `binary(…)` ne peut pas les nommer, il
nomme leurs binaires consommateurs ; (ii) un fichier ajouté qui n'écrit pas `2026` mais appelle une aide qui l'écrit
échappe au filtre ; (iii) au moins vingt fichiers de `crates/*/src` ajoutés depuis `v0.18.0` portent `\b2026\b` (taux de
change, Stripe, PayPal, `email_test`, `exercice.rs`, `grouped_settlements.rs`…), dans leurs `mod tests` jamais joués par
la campagne de la 36-7a :
`git diff --no-renames --name-only --diff-filter=A v0.18.0 HEAD -- 'crates/*/src/*' | xargs -r grep -lE '\b2026\b'`.
L'AC3 les rejoue par `kind(lib)`. Seule l'AC1 ferme la couche.)*

Des 35 ajoutés, **20** passent le filtre de lecture du jour : les 17 de la fiche d'origine (`kesh-api/tests/` :
`email_test_e2e.rs`, `exchange_rates_api_e2e.rs`, `exchange_rates_fetch_e2e.rs`, `journal_entry_documents_e2e.rs`,
`paypal_import_e2e.rs`, `stripe_client.rs`, `stripe_import_e2e.rs`, `wise_import_e2e.rs` ; `kesh-db/tests/` :
`grouped_settlements.rs`, `grouped_settlements_supplier.rs`, `journal_entries_foreign_currency.rs`,
`journal_entry_conversions.rs`, `journal_entry_duplicate.rs`, `reconciliation_group_candidates.rs` ; `kesh-report/tests/` :
`documents.rs`, `rapports_en_devise.rs`, `rapports_mono_devise.rs`) **plus** `kesh-api/tests/account_currency_e2e.rs`,
`journal_entries_foreign_currency_e2e.rs` et `reconciliation_group_e2e.rs`, que la fiche omettait. Les **81 fichiers
modifiés** depuis `v0.18.0` portent aussi des tests que la campagne n'a pas vus (par exemple les tests `s536a_*` de
`jour_suisse_nuit_e2e.rs`) : ils ne se distinguent pas, la suite entière de l'AC1 les couvre.

**Classement des sites par remède** (lecture ; la preuve est la campagne, décisions D2 et D3) :

| Famille | Sites lus | Remède |
|---|---|---|
| **Rien : date volontairement fixe, horloge arrêtée sur 2026** | `email_test_e2e.rs:53` (« 28 novembre 2026 à Zurich »), `exchange_rates_fetch_e2e.rs:52` (« lundi 16.11.2026 »), `exchange_rates_api_e2e.rs` (`avec_horloge(state, instant())`, `:195`) | aucun : l'horloge est arrêtée par le test, indépendante d'aujourd'hui |
| **Rien : fonction pure, sans base** | `journal_entries.rs` (lib) `mod verdict_de_datation`, `j(m, d)` = `from_ymd_opt(2026, m, d)` (`:3335`) ; `stripe_client.rs:438` (`debut_du_jour_suisse(jour(2026, 11, 1))`) | aucun |
| **Rien : décor en vase clos, exercices 2026 et 2027 posés par le test** | `rapports_en_devise.rs:147`/`:679` (FY 2026 et FY 2027), `rapports_mono_devise.rs:97` (FY 2026 seul : à confirmer, pièces et rapports portent des dates explicites) | aucun si la campagne reste verte |
| **Exceptions (b) et (c) tenues par la garde** | `journal_entries.rs` (lib) `setup()` `:4135` (`jour_suisse(Utc::now())`, jour réel lu une fois), `middleware/auth.rs:302` `test_state()` | aucun : la garde `date_du_jour_garde.rs` tient close la liste |
| **À corriger** | les neuf tests de l'instant antérieur (tableau ci-dessus) | année calculée, `jours_avant(k)`, `asOf` explicite |
| **Hors périmètre** | `supplier-internal-number.spec.ts:241` (vert en 2027 sur `main` ; corrigé avec l'aperçu par la 71-2a, #1196) | aucun ici |
| **À prouver par la campagne** | `paypal_import_e2e.rs:1152`, `stripe_import_e2e.rs:1102`, `wise_import_e2e.rs:1389` (jour du test mêlé à des relevés et règlements fixes de 2026, refusés `409 BANK_ACCOUNT_IS_PROVIDER` avant tout écrit) ; les `NOW()` des fixtures de `grouped_settlements*.rs`, `reconciliation_group_candidates.rs`, `documents.rs`, `journal_entries_foreign_currency.rs` (horodatages, non dates comptables) ; les Vitest non épinglés qui portent 2026 (commande de § *Constats*) ; les specs E2E à dates fixes jugées par le serveur | rien tant que la campagne est verte ; correctif à la ligne du premier rouge |

**Les rouges attendus sous faketime sont déjà connus** (`docs/testing.md:134`) : six tests Rust dont les durées sont
calculées sur l'horloge du processus et jugées par `NOW(3)` de MariaDB (`refresh_tokens_repository` ×2,
`password_reset_tokens_repository::expired_token_is_not_valid`, `password_recovery_e2e::expired_token_returns_generic_400`,
`cles_mcp_e2e::cle_expiree_refusee`, `admin_auto_backup_e2e::partiels_residuels_supprimes`) et `audit-log.spec.ts:56`.
**Ils ne comptent pas comme défaut de 2027** : verts sous `KESH_TEST_INSTANT` seul, rouges sous faketime pour une raison
sans rapport avec l'année. À ne pas « corriger » ici ; à reclasser seulement si la campagne en montre d'autres.

### #1127 : porté par la fille sœur

*(Retiré de cette fille au découpage du 2026-12-01.)* Les constats de #1127 (les sept sites 35-5a à muter, les
annulations qui ne lisent plus le jour, les tests tueurs) sont dans `73-2b-mutations-jour-suisse.md`, à l'identique.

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
- **D7 — Le préchargement Vitest entre au dépôt comme un vrai fichier** (décision du Project Lead du 2026-12-01,
  transmise à la validation P3) : `scripts/date-decalee.mjs`, repris de `kesh-gate-logs/e36-7/date-decalee-36-7.mjs`,
  et non un bloc de code dans `docs/testing.md` (ce que prescrivait la P2) ; `docs/testing.md` y renvoie et donne la
  commande. Le fichier est de l'outillage de test, non du code de production (AC10) ; sa preuve est la sonde positive de
  l'AC4 (une année lue de 2027 sous `KESH_TEST_INSTANT_JS=2027-01-04T10:00:00Z`, de 2026 sans), journalisée. Le choix
  C-36-7-4 tombe pour ce seul fichier : les scripts de relevé de la 36-7a restent hors dépôt.

## Critères d'acceptation

1. **AC1 — La suite Rust verte sous 2027.** `KESH_TEST_INSTANT=2027-01-04T10:00:00Z scripts/test-fast.sh --ci`,
   `…=2026-12-31T23:30:00Z` (jour suisse 2027-01-01, jour UTC 2026-12-31) et `…=2029-06-15T10:00:00Z` : **0 échec**, aux
   rouges de charge nommés près — *(précisé par la validation P5)* un rouge de charge est un échec intermittent sans
   rapport avec l'année (par exemple un `reconciliation_*_e2e` sous `test-threads = 8`, `CLAUDE.md` § *Gate rapide*),
   classé tel **seulement** après un rejeu isolé vert sous le même instant, journal `ac1-rejeu-<test>.log`. Journaux `kesh-gate-logs/e732/`. Chaque rouge se classe : défaut de test (corrigé),
   défaut de production (issue, D5), rouge de la famille faketime (nommé).
2. **AC2 — La suite Rust sous horloge de processus.** nextest sous `faketime '@2027-01-04 11:00:00'` (recette de
   `docs/testing.md:124-134`, cargo à l'heure réelle, borné par `timeout`) : les seuls rouges sont les **six** de la liste
   connue ; tout autre rouge est classé comme à l'AC1.
3. **AC3 — Les fichiers ajoutés depuis `v0.18.0`** qui portent `\b2026\b` (**41** à la validation P2, avec le motif
   large de § *Constats* ; 35 avec le motif étroit de la P1, qui en omettait six ; liste **recalculée** à l'étape 0 par
   la commande de § *Constats*, motif large) sont rejoués sous les trois instants de l'AC1 par un
   **filtre nommé** (`-E 'binary(…) | …'`) avant la suite entière, et leur verdict est écrit au Change Log fichier par
   fichier. Les fichiers modifiés depuis `v0.18.0` sont couverts par l'AC1, sans verdict séparé.
   *(Validation P3.)* Un module d'aide de la liste (`common/…`, `support/…`) se joue par ses **binaires consommateurs**
   (`grep -rln '<module>' crates/*/tests`), nommés au Change Log ; les fichiers de `crates/*/src` ajoutés depuis `v0.18.0`
   qui portent `\b2026\b` (commande de § *Constats*) se jouent par `package(<crate>) & kind(lib)` (`kind(lib)` seul prendrait les tests de
   bibliothèque de tous les crates). *(Validation P5 : 30 fichiers à `c9ca4d24b`, tête de la branche, dans six crates ; tous
   sont des modules de bibliothèque — `kesh-api/src/main.rs` ne déclare aucun `mod` ; trois ne portent **aucun test**
   et ne citent 2026 qu'en commentaire : `kesh-api/src/exchange_rates/recuperation.rs`,
   `kesh-db/src/repositories/journal_entry_conversions.rs`, `kesh-db/src/repositories/provider_review.rs`, dont le
   verdict au Change Log est « sans test », non « vert ».)* **Sonde du filtre** : avant le
   rejeu, `cargo nextest list --message-format json -E '<filtre>'` (un seul appel) est groupé par identifiant de binaire :
   chaque binaire nommé, et chaque `package(…) & kind(lib)`, rend un nombre de tests non nul, écrit au journal — un
   terme qui ne sélectionne rien donnerait un vert à vide, que le refus par défaut d'un filtre entièrement vide
   (`--no-tests`, `auto` = échec) ne voit pas tant qu'un autre terme sélectionne quelque chose. *(Validation P4 : syntaxe
   relue contre `cargo-nextest 0.9.140` — `binary()`, `kind()`, `package()`, `|` et `&` sont des prédicats du filtre
   nextest ; `binary(reports_e2e)` ne nomme pas `reports_export_e2e` ; rien n'est exécuté à la lecture.)*
4. **AC4 — Vitest sous 2027.** `npm run test:unit` sous le préchargement Node **versé au dépôt** par la story
   (décision D7) : `scripts/date-decalee.mjs`, repris de `kesh-gate-logs/e36-7/date-decalee-36-7.mjs` (Story 36-7a ; il
   lit **`KESH_TEST_INSTANT_JS`**, non `KESH_TEST_INSTANT`) : `KESH_TEST_INSTANT_JS=2027-01-04T10:00:00Z
   NODE_OPTIONS="--import $PWD/scripts/date-decalee.mjs"` (chemin **absolu** : les processus de Vitest le résolvent
   depuis `frontend/`), sous `mem-guard` comme `ac6-vitest-A2027.log` de la 36-7a. Le fichier décale `Date.now()` et
   `new Date()` sans argument ; un test qui arrête lui-même l'horloge le remplace ; son en-tête dit ses limites
   (`Date()` appelé sans `new` lève une `TypeError` sous la classe dérivée ; un `Intl.DateTimeFormat#format()` sans
   argument lit l'heure réelle — aucun site de `frontend/src` ne fait ni l'un ni l'autre à `538d45169`, le dire au
   Change Log après un `grep` refait) et ne porte plus la mention « hors dépôt ».
   Sonde positive d'abord (un test qui affiche l'année lue rend 2027). 0 échec ; les fichiers non épinglés qui portent
   2026 sont nommés depuis la commande de § *Constats*, leur verdict écrit. Un test rouge est corrigé par `pinClock`, non
   par une date plus lointaine.
5. **AC5 — Playwright sous 2027.** La sonde `horloge-sonde.spec.ts` d'abord, avec `KESH_SONDE_JOUR_ATTENDU=2027-01-04`,
   puis l'E2E complet, serveur et runner sous `faketime` (`docs/testing.md:134`) : les seuls rouges sont les **échecs
   attendus** du dépôt (§ *Les échecs attendus*, KF-029) plus `audit-log.spec.ts:56` ; `supplier-internal-number.spec.ts`
   vert (avec ou sans la 71-2a, voir § *Constats*). Un échec n'est « attendu » que prouvé (rejoué sur `main`, même
   environnement). **Un rouge attendu peut en masquer un de 2027** : la même campagne se joue d'abord **à l'heure réelle**
   dans le même montage (base, ports, `LANG`), et l'on compare, spec par spec et **test par test**, l'ensemble des échecs
   et le **message** de chacun ; un échec attendu dont le message ou le test change sous `faketime` est un rouge à classer,
   non un attendu. **Sites jugés par le serveur** : la spec témoin `supplier-invoice-draft-cycle.spec.ts` (dates fixes de
   2026 envoyées à des routes qui les comparent au jour : le filtre de formes ne la voit pas) se joue **seule d'abord**
   sous `faketime`, avant l'E2E complet, et son verdict s'écrit au Change Log ; les 28 specs à littéral `\b2026\b`
   (commande de § *Constats*) sont nommées au journal avec leur verdict. Recette : `kesh-gate-logs/e36-7/e2e-36-7a.sh` (verrou et `mem-guard` à l'heure réelle, `faketime` en
   dernier, chaque processus borné par `timeout`).
   *(Validation P3.)* **La recette ne se lance pas telle quelle** : elle est câblée sur le worktree retiré
   `kesh-36-7` (`WT=`), le port `3367`, la base `kesh_e2e_e367` du conteneur `kesh-mariadb-dev2` (`3307`) et le verrou
   `.gate-base2.lock` (de même `ac4-36-7a.sh` : `kesh_e367`, `3307`). Lancée ainsi, son `mkdir -p "$D/inbox"`, qui précède
   le `cd`, **crée `kesh-36-7/` hors du worktree**, puis elle supprime et recrée `kesh_e2e_e367`. Elle se **copie** sous
   `kesh-gate-logs/e732/` et s'adapte avant tout lancement : `WT` = ce worktree, port `3732`, bases `kesh_732` /
   `kesh_e2e_732`, conteneur, port MariaDB et verrou de la place réellement employée (§ *Ressources réservées*) ; l'en-tête
   du journal nomme ces valeurs. **La comparaison se fait sur des rapports lisibles par machine** : chaque run écrit un
   rapport JSON (`--reporter=line,json`, `PLAYWRIGHT_JSON_OUTPUT_NAME=<journal>.json`) ; l'identité d'un test est
   fichier, ligne et titre ; son message est la première ligne de l'erreur, séquences ANSI, durées (`\d+ms`) et identifiants aléatoires
   retirés, **dates gardées** (comparateur en `jq` ou en Node sous `kesh-gate-logs/e732/`, hors dépôt ; `jq` et `node`
   sont installés ; `workers: 1` et aucun `retries` à `playwright.config.ts:53`, donc un échec = un résultat par test). Toute différence — test rouge d'un seul côté, message changé, y compris un échec de
   pollution qui varie d'un run à l'autre — se rejoue **seule** à l'heure réelle puis sous `faketime`, journal
   `ac5-rejeu-<spec>-<ligne>.log` comme à la 36-7a, et se classe. **Angle mort assumé** : un test déjà rouge à l'heure
   réelle s'arrête à son premier échec ; ce qui le suit n'est exercé par **aucun** des deux runs, et la comparaison ne
   peut rien en dire. C'est le cas des sept tests de la KF-029 (#97), dont `onboarding-path-b.spec.ts:65` et `:92` et
   `onboarding.spec.ts`, où la finalisation crée le premier exercice à l'année du jour (site 17). *(Réécrit par la
   validation P5 : la P4 avait corrigé à raison le test de minuit, mais conclu à tort que seul le côté navigateur et la
   mutation M3-e de la 73-2b touchaient ce chemin.)* **Côté serveur, le chemin est exercé sous 2027 par l'AC1** :
   `fiscal_years_e2e::path_b_finalize_creates_fiscal_year` (`:1053`) monte son serveur par `spawn_app` →
   `spawn_app_a(pool, None)` → `AppState::new_for_tests` (`:47-70`), donc sur l'horloge de test qui lit
   `KESH_TEST_INSTANT`, puis attend le nom `Exercice {année d'aujourd_hui_test()}` et les bornes `{année}-01-01` /
   `{année}-12-31` (`:1078-1084`) ; de même `demo_path_creates_fiscal_year` (`:1631-1632`) pour le chemin A. Sous
   `2027-01-04T10:00:00Z` et `2026-12-31T23:30:00Z`, ces deux tests attendent « Exercice 2027 » : leur vert, **nommé au
   journal de l'AC1 pour chacun des trois instants** (`--status-level pass` ou relevé du rapport), est la preuve de
   cette story. `path_b_finalize_a_minuit_le_1er_janvier_cree_l_exercice_suisse` (`:1115`), lui, monte un instant fixe
   (`2025-12-31T23:30:00Z`, « Exercice 2026 ») : `KESH_TEST_INSTANT` n'y change rien, il ne compte pas ici. La mutation
   M3-e de la 73-2b prouve autre chose (que ces assertions **tuent** une lecture du jour UTC) ; cette story n'en dépend
   pas. Ce qui reste hors de toute preuve : la **suite côté navigateur des sept tests** après leur premier échec. Elle ne
   porte une date que pour les trois `onboarding*.spec.ts` (affichage après la finalisation) ; `mode-expert.spec.ts:26`
   et `:41` ne font que se connecter (`changeme`) et ne lisent aucune date. L'angle mort s'écrit au Change Log dans ces
   termes.
6. **AC6 — Les neuf rouges de l'instant antérieur sont verts** : `scripts/test-fast.sh --ci` sous
   `KESH_TEST_INSTANT=2026-03-10T23:30:00Z` : 0 échec ; les neuf tests du tableau passent. Un instant antérieur au
   2026-01-01 ou postérieur au 2029-12-31 n'est pas visé (exercice de la base de dev 2020-2030, garde `y <= 2029`).
7. **AC7 — `supplier-internal-number.spec.ts` n'est pas touché** par la 73-2 (*réécrite par la validation P1* : l'ancienne
   AC7 aurait créé un rouge sur `main` en 2027, voir § *Constats*) ; `git diff --stat origin/main...HEAD --
   frontend/tests/e2e/supplier-internal-number.spec.ts` est vide.
8. **AC8 — (#1127) portée par la 73-2b** (`73-2b-mutations-jour-suisse.md`) : les mutations de la 35-5a à chaque site restant.
9. **AC9 — (#1127) portée par la 73-2b** : le rouge de départ de chaque assertion de #1127.
10. **AC10 — Aucune ligne de production ne bouge** : `git diff --stat origin/main...HEAD -- 'crates/*/src/*'
    'crates/*/src/**' 'frontend/src'` ne contient que des fichiers de test (`*.test.ts`, `pin-clock.test-helper.ts`) ;
    `scripts/date-decalee.mjs` (D7) est de l'outillage de test et n'entre pas dans ce contrôle ;
    **seule exception**, un rouge d'un `mod tests` de `crates/*/src` (exceptions (b) et (c) de `docs/testing.md:119`) :
    le diff de ce fichier ne touche alors que des lignes du bloc `#[cfg(test)]`, ce que le Change Log démontre.
11. **AC11 — Les docs disent vrai** : `docs/testing.md:119` n'annonce plus l'exception (a) des neuf tests ; la recette
    de fin d'année (`:121`) nomme les instants rejoués et la date du rejeu ; la recette Vitest (`:135`) **renvoie à
    `scripts/date-decalee.mjs`** (D7) et donne la commande entière (variable `KESH_TEST_INSTANT_JS`, chemin absolu,
    sonde positive) ; la phrase du choix C-36-7-4 (`:137`, « ces recettes ne sont pas outillées dans le dépôt ») se
    réécrit : le préchargement l'est désormais, les scripts de relevé ne le sont pas ; aucun manuel d'utilisateur ne
    change. Toute la documentation reste dans la story qui porte #1125 (§ *Modules touchés*, découpage par issue).
12. **AC12 — La garde est intacte** : `date_du_jour_garde.rs` et `local-date-guard.test.ts` verts sans retouche de
    leurs listes closes.

## Les mutations à jouer (#1127)

Portées par la fille sœur `73-2b-mutations-jour-suisse.md` (retirées d'ici au découpage du 2026-12-01).

## Tests à écrire, et la preuve du rouge

La story **corrige des montages** (neuf tests Rust, plus les rouges que la campagne trouverait) et **ajoute zéro test de
production**. *(Le cas d'une assertion manquante à un site de #1127 est porté par la 73-2b.)*

- **Rouge de départ, #1125** : le relevé de la fiche d'origine (`inventaire-B2026.log`) se **rejoue à l'étape 0** à la tête
  de la branche, journal `kesh-gate-logs/e732/rouges.log` ; les neuf rouges sous `2026-03-10T23:30:00Z` sont attendus, le
  nombre exact se **recompte**.
- **Sonde positive du harnais** : un test corrigé rougit sous `KESH_TEST_INSTANT=pas-un-instant` (panique d'`instant_de_test`) ;
  un grep « vide » sur une famille corrigée éveille le soupçon (§ *Propagation post-patch* du `CLAUDE.md`).
- **Rouge de départ, #1125, journal d'origine** : `kesh-gate-logs/e36-7/inventaire-B2026.log` (et le script
  `inventaire-36-7.sh` du même dossier).

## Tâches

1. **Étape 0** : brancher depuis `main` ; relire `docs/testing.md:119-135` ; rejouer les rouges de départ (AC6 ; ceux
   de l'AC9 sont à la 73-2b) ;
   relire au code les numéros de ligne de tout le document (§ *Constats*) et corriger la fiche si l'un a bougé ;
   recalculer les populations par les commandes de § *Constats* ; noter si la 71-2a est fusionnée dans la base de la
   branche (elle change l'aperçu et `supplier-internal-number.spec.ts`, sans effet sur l'AC5).
2. **Campagne 2027** (dans cet ordre, une commande lourde à la fois, sous `flock` et `mem-guard`) : les fichiers
   ajoutés depuis `v0.18.0` (AC3) ; la suite Rust sous les trois instants (AC1) ; nextest sous faketime (AC2) ; Vitest sous préchargement
   (AC4) ; E2E sous faketime (AC5). Journaux classés rouge par rouge.
3. Corriger les rouges de test trouvés (D1) ; ouvrir en issue tout défaut de production (D5) ; ne pas toucher
   `supplier-internal-number.spec.ts` (AC7).
4. Corriger les neuf montages de l'instant antérieur (AC6) ; relancer AC1 et AC6.
5. *(Mutations de #1127, AC8 et AC9 : portées par la 73-2b ; la numérotation de la mère est conservée.)*
6. Documentation (`docs/testing.md:119`, `:121`, `:135` et `:137`, AC11).
6-bis. *(À jouer **avant la tâche 2**, dont l'AC2 emploie déjà la recette `ac4-36-7a.sh` copiée ; corrigé par la
   validation P4, qui lisait « avant l'AC4 » pour les deux.)* **Verser `scripts/date-decalee.mjs`** (D7), avant l'AC4 : repris de
   `kesh-gate-logs/e36-7/date-decalee-36-7.mjs`, en-tête réécrit (usage, variable, limites, plus de « hors dépôt » ;
   aucun chemin absolu de la station : la commande y écrit `$PWD/scripts/date-decalee.mjs`, *validation P5*) ;
   sonde positive journalisée (`kesh-gate-logs/e732/vitest-sonde.log` : 2027 avec la variable, 2026 sans) ; commit
   propre. Copier et adapter les recettes `e2e-36-7a.sh` et `ac4-36-7a.sh` sous `kesh-gate-logs/e732/` (AC5) avant tout
   lancement.
7. Gates (§ *Dev Notes*) → `Status: review`, Dev Agent Record, prompt de la revue P1 de la story, recette visuelle
   sans objet (aucun contrôle visible touché).

## Note de version

*Modifié* — Les tests de Kesh restent verts après le 31 décembre 2026 et sous tout instant de test de 2026 à 2029.
Aucun changement pour l'utilisateur. (refs #1125)

## Dev Notes

### Hors périmètre

- La correction d'un défaut de **production** révélé par la campagne : issue séparée (D5), à la manière de #1208 à #1210.
- Les six rouges de la famille faketime et `audit-log.spec.ts:56` : connus, sans rapport avec l'année.
- L'exercice de la base de dev (2020-2030) : au-delà de 2029, la suite n'est pas établie ; à écrire en issue seulement si
  la campagne le demande, sans rien changer ici.
- `supplier-internal-number.spec.ts:241` et l'aperçu de numérotation figé sur 2026 : #1196, Story 71-2a.
- Les mutations des sites 35-5a (#1127) : fille sœur `73-2b-mutations-jour-suisse`. Le retrait du rang 5 inatteignable
  de `settlement_cancellation.rs` : #1759.
- La story 48-5 (`ready-for-dev`, sans fiche) et la fiche `36-7b` (`superseded`) : **reprises par cette story**. Au
  passage en `done`, `sprint-status.yaml` passe la 48-5 en `superseded`, avec la référence à la 73-2 (le jour de la
  clôture, non maintenant).

### Modules touchés (règle de splitting)

*(Corrigé par la validation P1.)* **Aucun module au sens du `CLAUDE.md`** : un module est un crate ou un domaine du
frontend dont le **code de production** change, et la 73-2 n'en change aucun. Les arborescences de tests touchées :
`kesh-api/tests` (sept fichiers des neuf rouges),
`kesh-db/tests` (`supplier_invoices_draft.rs`, au besoin d'autres de la campagne), `kesh-report/tests` (seulement si la
campagne le montre), `frontend` (seulement des `*.test.ts` ou specs que la campagne fait rougir ; jamais
`supplier-internal-number.spec.ts`), `docs/testing.md`. Le seuil de cinq modules de la règle de splitting n'est donc pas
le signal ici ; le signal est le **volume** (D2 : la liste des rouges n'est connue qu'après la campagne) et
l'**échéance**.

**Découpage exécuté le 2026-12-01** (la validation P4 constate le recyclage ; signal déclaré au Project Lead ; la coupe
de réserve ci-dessous est appliquée par l'orchestrateur) : cette fille est la **73-2a = #1125 entière** ; la 73-2b
porte #1127 entière. Le paragraphe suivant est celui de la mère, conservé à l'identique pour l'historique.

**Une seule story** *(réécrit par la validation P3)*. Le volume le permet : neuf montages connus dans huit fichiers, au
remède écrit ; la campagne, dont la 36-7a a tiré treize rouges sur une suite plus petite ; sept mutations sur un même
fichier de tests ; un fichier d'outillage (D7) et `docs/testing.md`. L'ancienne coupe par instant (73-2a : 2027 ;
73-2b : instant antérieur et #1127) partageait #1125 entre deux stories, ce que la règle « une issue, une release »
(décision de Guy du 2026-11-19) interdit sans scission de l'issue par le Project Lead : elle ne pouvait donc pas faire
partir 2027 plus tôt, seul motif d'un découpage. **Déclaration de découpage, en réserve** : si la campagne trouve plus de
quinze fichiers à corriger, ou si l'échéance (premier rouge réel le 2026-12-26) est menacée, la coupe se fait **par
issue** — 73-2a = **#1125 entière** (AC1 à AC7, AC11, la campagne, les neuf montages et D7) ; 73-2b = **#1127 entière**
(AC8, AC9 ; sans échéance, P3) — sans cycle : leurs fichiers ne se recoupent que sur `jour_suisse_nuit_e2e.rs`, et
seulement si la campagne y trouve un rouge (la 73-2b part alors de la 73-2a fusionnée). AC10 et AC12 valent pour les
deux. Aucune issue ne se partage, aucune décision du Project Lead n'est requise ; le signal se déclare tout de même au
Project Lead, avec le constat au Change Log.

### Fichiers communs

`docs/testing.md` (avec toute story de l'Epic 73 qui l'édite : un conflit se résout en gardant les deux côtés) ;
`jour_suisse_nuit_e2e.rs` (avec la 73-2b, seulement si la campagne y trouve un rouge : la 73-2b part alors de la 73-2a
fusionnée) ; `supplier_invoice_draft_e2e.rs`, `reconciliation_e2e.rs`, `invoice_echeancier_e2e.rs` : à surveiller avec les stories de
l'Epic 67 (TVA de l'avoir, contre-passations d'un autre exercice) et de l'Epic 71, qui y ajoutent des tests.

### Ressources réservées

- **Port du serveur de test : `3732`** ; **bases `kesh_732` et `kesh_e2e_732`** (clé courte `732`) ; MariaDB de dev
  partagé, jamais redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 2). *(Validation P4 : AC5 renvoyait
  ici pour le conteneur, le port et le verrou sans qu'ils y soient.)* **Place retenue** : conteneur
  `kesh-mariadb-dev` (port `3306`), voie « base et Rust » de `docs/agents-orchestration.md` § 5.1 (prise
  `flock /tmp/station-heavy.lock flock <kesh-gate-logs>/.gate.lock scripts/mem-guard.sh …`), `TMPDIR` propre
  `/tmp/kesh-732` ; la voie 2 (`kesh-mariadb-dev2`, `3307`, `.gate-base2.lock`) n'est employée que si l'orchestrateur la
  désigne au lancement, et l'en-tête du journal nomme celle qui l'a été. Les recettes copiées ne gardent aucune valeur de
  la 36-7a (`kesh-36-7`, `3367`, `kesh_e367`, `kesh_e2e_e367`, `.gate-base2.lock`, `/tmp/kesh-voie2`).
  **Structure des verrous des deux copies** *(validation P5 : remplacer seulement la valeur du verrou ne suffit pas)* :
  - `e2e-36-7a.sh` ne prend aucun verrou lui-même : sa copie se lance **sous** la prise de la voie, une prise par run
    (`flock /tmp/station-heavy.lock flock <kesh-gate-logs>/.gate.lock scripts/mem-guard.sh <copie> <run> …`), comme
    son en-tête le dit pour la voie 2.
  - `ac4-36-7a.sh` prend **lui-même** son verrou (`flock $V2LOCK` avant la suite et avant la sonde) et son
    `mem-guard` (archive), et lance la suite sous `faketime` **hors de `mem-guard`**. Sa copie **ne se lance pas** sous
    la prise de la voie : un `flock .gate.lock` intérieur, ouvert sur une autre description de fichier, attendrait
    sans fin le verrou que tient la prise extérieure, et un `mem-guard` imbriqué prendrait une seconde place des deux
    de la station. La copie se lance nue ; à l'intérieur, l'archive passe par `scripts/mem-guard.sh` seul (voie
    compilation), et chaque commande qui touche la base — `base()`, la suite, la sonde — par la prise entière de la voie
    (`flock /tmp/station-heavy.lock flock <kesh-gate-logs>/.gate.lock scripts/mem-guard.sh timeout … faketime …
    cargo-nextest …`), `mem-guard` et les verrous à l'heure réelle, `faketime` en dernier (`docs/testing.md:124`).
  - Les deux copies créent leur `TMPDIR` (`mkdir -p /tmp/kesh-732`) avant de l'exporter : les originaux l'exportent
    sans le créer, et `/tmp/kesh-732` n'existe pas.
  - Vitest (AC4) et le versement de D7 passent par la **voie frontend**
    (`flock <kesh-gate-logs>/.gate-front.lock scripts/mem-guard.sh …`), non par celle de la base.

  E2E : `KESH_COOKIE_SECURE=false`,
  `KESH_TEST_MODE=true` des deux côtés, `LANG=fr_CH.UTF-8` (`docs/testing.md` § *Prérequis Playwright local*).
- Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e732/`. Verrou de gate :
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
`docs/testing.md:121` ; la sonde positive de chaque famille ; la propagation (grep de la **valeur**
`\b2026\b` sur les tests touchés, du jeton `KF-2026` et de `2027-01-01`) ; l'absence de toute ligne de production ;
**le manuel** (`docs/manual/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucun contrôle
visible n'est touché, le grep doit le **confirmer**, non le supposer.

## Validation P1

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker`, ni commande `gh` qui écrit. Code lu sur `main` à `0865ab9f7` et sur la tête de la branche (`cf05d21f1` pour le
code) ; branche de la 71-2a lue à `origin/story/71-2a-textes-titres-coque`.*

**Décompte : 0 CRITICAL, 2 HIGH, 3 MEDIUM, 4 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V1-1 | HIGH | Le « rouge réel au 2027-01-01 » de `supplier-internal-number.spec.ts:241` n'en est pas un : sur `main`, l'aperçu est figé sur 2026 dans le code de production, la spec est verte en 2027. L'ancienne AC7 (spec à l'année du jour) aurait **créé** ce rouge, et un conflit avec la 71-2a, qui corrige aperçu et spec ensemble (#1196). | `+page.svelte:215`, `:229`, `:236` sur `main` ; `+page.svelte:43`, spec `:241-243` sur la branche de la 71-2a (`177ad1584`) | § *Constats* réécrit ; AC7 réécrite (fichier non touché) ; tâches 1 et 3, tableau de classement, Hors périmètre |
| V1-2 | HIGH | Le tableau des mutations de #1127 était périmé : depuis les Stories 53-6a et 63-1, aucune annulation ne lit plus le jour (M7-a à M7-c sans objet, les tests le disent) ; le rang 5 (M3-f) est inatteignable en production (#1759) ; M7-d confondait la contre-passation directe (site 5, M3 déjà jouée) avec M7 ; `bank_accounts.rs:2323` et `onboarding.rs:271` sont des sites 35-5b, hors de #1127 ; `unlock_books` n'était pas distingué de `lock_books`. | `settlement_cancellation.rs:67-73`, `:110-113` ; `jour_suisse_nuit_e2e.rs:661`, `:683`, `:701-702`, `:735-737` ; `CancellationDating::Today(` hors tests seulement à `journal_entries.rs:4010` ; fiche 35-5a, tableau des sites | § *#1127* (tableau des sites 1-8 et 17), § *Les mutations à jouer* (sept lignes : sites 1, 2, 3, 4, 7, 8, 17), AC8, AC9 |
| V1-3 | MEDIUM | L'« inventaire clos » est une liste de formes (littéral **et** lecture du jour dans le fichier), non l'ensemble clos des sites qui ne résolvent pas : le juge du jour est le plus souvent le serveur. Décomptes non reproductibles (commandes absentes) ; angles morts non nommés. | contre-exemple `supplier-invoice-draft-cycle.spec.ts` (`:522`, sans lecture du jour) ; 21 `#[ignore]` ; recomptes 133/85, 28/26/19, 28 dont 5 | section retitrée, ensemble clos = rouges de la campagne, commandes et chiffres écrits, trois angles morts assumés |
| V1-4 | MEDIUM | « 17 fichiers postérieurs à la campagne » : 20 fichiers ajoutés depuis `v0.18.0` passent le même filtre (trois omis), 35 ajoutés portent un littéral, 81 modifiés portent aussi des tests jamais joués sous 2027. | `git diff --diff-filter=A/M v0.18.0 HEAD` (commandes en § *Constats*) | paragraphe réécrit, AC3 par commande |
| V1-5 | MEDIUM | AC4 ne désignait pas le préchargement : il existe hors dépôt (`kesh-gate-logs/e36-7/date-decalee-36-7.mjs`) et lit `KESH_TEST_INSTANT_JS`, non `KESH_TEST_INSTANT` ; écrit d'après la fiche, un préchargement neuf pouvait rester sans effet, et le tableau disait Vitest « non joué » par la 36-7a, alors qu'il l'a été (3 709 verts). | `date-decalee-36-7.mjs:5`, `ac6-vitest-A2027.log` | AC4 nomme le fichier, la variable, `mem-guard` et une sonde positive ; tableau corrigé |
| V1-6 | LOW | « Cinq modules, borne atteinte » : des fichiers de test ne font pas un module au sens du `CLAUDE.md`. | `CLAUDE.md` § *La passe ciblée* | § *Modules touchés* réécrit ; déclaration de découpage gardée, sur le volume et l'échéance |
| V1-7 | LOW | Renvoi à une section « § *Méthode de preuve* » qui n'existe pas. | grep de la fiche | renvoi à D2 et D3 |
| V1-8 | LOW | Lignes des neuf tests de l'instant antérieur absentes pour six d'entre eux ; un voisin (`…_legacy_reversal_dated_today`, `:1799`) à la même date fixe non mentionné. | lecture des huit fichiers | lignes écrites, voisin signalé, relecture à l'étape 0 gardée |
| V1-9 | LOW | AC9 exigeait un rouge « à chaque assertion », y compris celles qui ne portent aucune date (statut HTTP). | `jour_suisse_nuit_e2e.rs:641-655` | AC9 : chaque assertion qui porte une date ou un exercice |

**Vérifié sans finding** : les numéros de ligne des sites de production de #1127 sur `main` (`bank_accounts.rs:1433`,
`:1708`, `:2323`, `opening_balances.rs:284`, `:684`, `onboarding.rs:271`, `:1048`, `journal_entries.rs:577` : tous justes) ;
les lignes de `docs/testing.md` citées (`:119`, `:121`, `:123`, `:124`, `:134`, `:135`) ; `KESH_TEST_INSTANT`
(`kesh-core/src/horloge.rs:30`, `tests/support/jour.rs`), `faketime` (`/usr/bin/faketime`, libfaketime 0.9.10),
`cargo-nextest` (`~/.cargo/bin`), `pin-clock.test-helper.ts`, `common/horloge.rs`, `horloge-sonde.spec.ts` existent ;
les recettes de la 36-7a sont praticables sous `mem-guard` (archive construite sous `mem-guard`, `faketime` en dernier,
`timeout` : `kesh-gate-logs/e36-7/ac4-36-7a.sh:31-38`, `e2e-36-7a.sh:9-23`) ; les trois sites « à prouver » des imports
(`paypal_import_e2e.rs:1152`, `stripe_import_e2e.rs:1102`, `wise_import_e2e.rs:1389`) ; la reprise de la 48-5 (aucune
fiche propre, `sprint-status.yaml` : `ready-for-dev`) et de la 36-7b (`superseded`), passage de la 48-5 en `superseded`
à la clôture seulement.

**Axes exercés** : la correction du constat 71-2a (branche lue) ; l'inventaire contre le symptôme, un grep par couche
(Rust `tests/`, Vitest, E2E) refait et comparé ; les fichiers postérieurs à `v0.18.0` ; l'existence des trois mécanismes
au code, dans `docs/testing.md` et dans les journaux de la 36-7a, et leur emploi sous `mem-guard` ; les sites de #1127
contre la fiche 35-5a et le code actuel (Stories 53-6a, 63-1) ; les lignes citées ; les modules et le découpage ; la
reprise de la 48-5 et de la 36-7b.

**Axes non exercés** : aucune exécution (interdite) — ni le rejeu des neuf rouges, ni la campagne, ni les mutations : les
décomptes de rouges restent ceux de la fiche d'origine ; le contenu des 168 fichiers Vitest non épinglés et des 23 specs E2E
à littéral sans lecture du jour n'a pas été lu site par site (laissé à la campagne, D2) ; la compatibilité de `faketime`
avec `mem-guard` n'est établie que par les journaux de la 36-7a, non rejouée ; le manuel (`docs/manual/`) n'a pas été
grepé : la story ne touche aucun texte visible, l'axe revient à la revue de code.

**Verdict** : des findings HIGH et MEDIUM ont été rendus ; remédiés dans la fiche, ils appellent une **passe P2** (contexte
frais, Sonnet) avant `ready-for-dev`. Statut maintenu à `drafted`.

## Validation P2

*2026-12-01, `bmad-create-story validate`, contexte frais (Sonnet), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker`, ni commande `gh` qui écrit. Code lu à `781e4abd1` (tête de la branche ; `main` à `0865ab9f7`).*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V2-1 | MEDIUM | Le motif `P` des commandes de population porte une apostrophe de tête (`P="'2026-…`) : sa première branche ne voit que les dates entre apostrophes SQL. Les chiffres de la P1 (133, 35, 81, 85) ne se reproduisent qu'avec elle ; l'AC3 omettait **six fichiers ajoutés** (et 17 modifiés). | `grep` rejoué : 133 / 35 / 81 / 85 avec l'apostrophe ; `'\b2026\b'` sur `*.rs` : 174 fichiers, **41 ajoutés**, **98 modifiés** | § *Constats* : motif large, chiffres et six noms ; AC3 |
| V2-2 | MEDIUM | AC5 : « seuls rouges = échecs attendus » peut masquer un rouge de 2027 dans une spec déjà rouge (KF-029) ; et les specs jugées par le serveur (`supplier-invoice-draft-cycle.spec.ts`) n'avaient ni verdict ni ordre. | AC5 d'origine ; spec : dates fixes `:129`, `:202`, `:315`, `:323` | AC5 : rejeu à l'heure réelle, comparaison test par test et message par message ; spec témoin jouée seule d'abord ; 28 specs nommées au journal |
| V2-3 | LOW | Préchargement Vitest hors dépôt : la preuve ne se rejoue qu'avec `kesh-gate-logs`. | `date-decalee-36-7.mjs` (vingt lignes) ; `docs/testing.md:137` (C-36-7-4) | texte versé en bloc de code à `docs/testing.md:135` (AC4, AC11), sans script outillé |
| V2-4 | LOW | § *Mutations* : « jouée sous `KESH_TEST_INSTANT=2025-12-31T23:30:00Z` » : les tests posent leur propre instant (`monter(…)`, `spawn_app_a`), la variable n'y fait rien. | `jour_suisse_nuit_e2e.rs:565-575`, `:903-925` ; `fiscal_years_e2e.rs:1115-1121` | texte réécrit ; forme de la mutation précisée |
| V2-5 | LOW | AC10 interdit tout fichier de `crates/*/src`, alors que les exceptions (b) et (c) vivent dans des `mod tests` de `src`. | `docs/testing.md:119` | exception bornée au bloc `#[cfg(test)]`, démontrée au Change Log |
| V2-6 | LOW | Les 21 `#[ignore]` : angle mort assumé, mais sans nommer qu'ils sont dans treize fichiers dont huit portent 2026, ni relire leurs raisons. | `grep` : générateurs, bancs, relevés réels, placeholder `reconciliation_e2e.rs:2282` | raisons relues à l'étape 0, rejeu `--run-ignored all` si praticable |
| V2-7 | LOW | Découpage 73-2a / 73-2b : #1125 s'y partage, contre « une issue, une release » ; `docs/testing.md:119` et `:121` ne vont pas à la même story. | décision de Guy du 2026-11-19 ; AC11 | contrainte ajoutée à la déclaration de découpage ; AC11 ventilée |

**Vérifié sans finding** : les sept sites de production de #1127 relus à `781e4abd1` (`bank_accounts.rs:1433`, `:1708` ;
`opening_balances.rs:284`, `:684` ; `companies.rs:711`, `:732` et leurs comparaisons `kesh-db` `companies.rs:1202`, `:1290` ;
`onboarding.rs:1048`) et leurs numéros de la fiche 35-5a (1, 2, 3, 4, 7, 8, 17) ; chaque site a une assertion nommée qui le
tue (`ac2_…` : `entryDate`, `fiscalYearId`, `complementDate`, `complementDateKind`, date du complément ; `ac4_*` : refus
et acceptation de la borne ; site 17 : nom et bornes de l'exercice) ; les sites 5, 6 et M7 sans objet ; la remédiation de
#1196 (aucune ligne ne touche `supplier-internal-number.spec.ts`) ; `KESH_TEST_INSTANT` (`horloge.rs:30`),
`KESH_TEST_INSTANT_JS` (`date-decalee-36-7.mjs:5`), `/usr/bin/faketime`, `horloge-sonde.spec.ts`, les scripts de la 36-7a,
`ac6-vitest-A2027.log` (3 709 verts) ; les lignes de `docs/testing.md` (`:119`, `:121`, `:124-134`, `:135`, `:137`) ; les
lignes des neuf tests (`admin_full_import_e2e.rs:2004`, `:2278` ; `invoice_echeancier_e2e.rs:2022` ;
`reconciliation_e2e.rs:7523` ; `supplier_settlement_cancel_e2e.rs:807` ; `supplier_invoices_draft.rs:1662`, `:1802`) ; les
21 `#[ignore]`. L'ensemble clos : les rouges de la campagne couvrent bien le juge serveur, puisque la suite Rust monte le
serveur sur l'horloge de test et que l'E2E décale le binaire servi.

**Axes exercés** : remédiation V1-1 et V1-2 ; sept lignes de production ; assertions tueuses ; ensemble clos et sites
jugés par le serveur ; angles morts ; existence des mécanismes ; reproduction des commandes (rejouées, avec et sans
apostrophe) ; AC3, AC10, AC11, découpage ; statut dans `sprint-status.yaml`.

**Axes non exercés** : aucune exécution (interdite) : mutations, campagne, sonde ; contenu des specs E2E et des Vitest
non épinglés (laissé à la campagne, D2) ; compatibilité `faketime` / `mem-guard` (journaux de la 36-7a seulement) ; le
manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe revient à la revue de code.

**Verdict** : deux MEDIUM rendus, remédiés dans la fiche hors production : la règle de la boucle appelle une **passe P3**
(contexte frais, Opus) ; statut maintenu à `drafted`.

## Validation P3

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), lecture seule du code : ni `cargo`, ni `faketime`, ni
`docker` qui écrive, ni commande `gh` qui écrit. Fiche et populations lues à `538d45169` (tête de la branche) ; sites de
production lus sur `main` (`0865ab9f7`) et sur `origin/main` (`cf05d21f1`), identiques aux lignes citées. En cours de
passe, décision du Project Lead transmise par l'orchestrateur : D7 (préchargement versé sous `scripts/`).*

**Décompte : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 3 LOW**, tous remédiés dans la fiche ; plus la décision D7 portée au texte.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V3-1 | MEDIUM | AC3 : les 41 / 98 de la P2 se recomptent (174 fichiers à `\b2026\b`, 160 ajoutés, 129 modifiés), mais l'ensemble n'est pas jouable tel quel ni clos : deux des 41 sont des modules d'aide, que `binary(…)` ne peut nommer (vert à vide) ; au moins vingt fichiers de `crates/*/src` ajoutés depuis `v0.18.0` portent `2026` dans des `mod tests` jamais joués sous 2027 ; un renommage sortirait un fichier des deux listes. | `common/sommes_de_controle.rs` (0 test, `common/mod.rs:300`) ; `support/jeu_pme.rs` (consommé par `reports_e2e`, `reports_export_e2e`) ; `git diff --diff-filter=A v0.18.0 HEAD -- 'crates/*/src/*' \| xargs grep -lE '\b2026\b'` | § *Constats* (note P3), AC3 : binaires consommateurs, `kind(lib)`, `--no-renames`, sonde `nextest list` non nulle par terme |
| V3-2 | MEDIUM | AC5 : la comparaison « test par test, message par message » n'avait ni support (pas de rapport lisible par machine), ni règle de normalisation, ni traitement des échecs de pollution variables. Et elle **peut encore masquer** un rouge de 2027 : un test rouge à l'heure réelle s'arrête à son premier échec, la suite du test n'est exercée par aucun run — c'est le cas de la KF-029, dont `onboarding-path-b`, qui crée le premier exercice à l'année du jour (site 17). | `docs/testing.md:455-485` (sept KF-029) ; `playwright.config.ts:53` ; #97 ouverte | AC5 : rapport JSON, identité et message normalisés (dates gardées), rejeu isolé de toute différence, angle mort nommé et couvert côté Rust |
| V3-3 | MEDIUM | La recette E2E prescrite (`e2e-36-7a.sh`, et `ac4-36-7a.sh`) est câblée sur le worktree retiré `kesh-36-7`, le port `3367`, `kesh_e2e_e367` / `kesh_e367` sur `kesh-mariadb-dev2` et `.gate-base2.lock`, contre les ressources réservées de la fiche ; lancée telle quelle, son `mkdir -p` crée `kesh-36-7/` hors du worktree avant le `cd`, puis elle recrée une base d'une autre story. | `e2e-36-7a.sh:12`, `:15-16`, `:28`, `:30`, `:33` ; `ac4-36-7a.sh:11-26` ; `ls /home/gcorbaz/devel/kesh-36-7` : absent | AC5 : copie adaptée sous `e732/`, valeurs au journal ; tâche 6-bis |
| V3-4 | MEDIUM | Découpage : la coupe 73-2a / 73-2b partageait #1125 ; « une issue, une release » obligeait alors à sortir les deux ensemble ou à faire scinder l'issue par le Project Lead — la coupe ne pouvait pas avancer 2027, son seul motif. | § *Modules touchés* (P2) ; décision de Guy du 2026-11-19 | une seule story ; coupe de réserve **par issue** (#1125 entière / #1127 entière) ; AC11 réécrite |
| V3-5 | LOW | Le préchargement versé en bloc de code (P2) n'était pas rejouable tel quel : commande absente, chemin absolu non dit, en-tête « hors dépôt », limites non écrites (`Date()` sans `new`, `format()` sans argument). Superseded par D7. | `date-decalee-36-7.mjs:1-4` ; `local-date-guard.test.ts:36-37` (ces deux formes déjà relevées par la garde) | D7, AC4, AC10, AC11, tâche 6-bis |
| V3-6 | LOW | Preuve de M7 : `grep 'CancellationDating::Today('` rend trois sites hors `mod tests`, non un ; deux sont des bras de `match`. | `journal_entries.rs:3214`, `:4010` ; `settlement_cancellation.rs:244` | texte précisé |
| V3-7 | LOW | Mutations « commitées avant d'être jouées » puis restaurées par `git restore --worktree` : une mutation commitée ne se restaure pas ainsi (l'index la porte). | § *Les mutations à jouer* | arbre commité avant, mutation jamais commitée, `git status --porcelain` vide au journal |

**Les sept mutations de #1127, sur `main`** (`0865ab9f7`, et `origin/main` `cf05d21f1`) : sans finding. Les sept sites
lisent bien `state.horloge.aujourd_hui()` aux lignes citées (`bank_accounts.rs:1433`, `:1708` ; `opening_balances.rs:284`,
`:684` ; `companies.rs:711`, `:732` ; `onboarding.rs:1048`), et les comparaisons `kesh-db` `companies.rs:1202`
(`through >= aujourd_hui`) et `:1290` (`d >= aujourd_hui`) ; les tests tueurs existent aux lignes citées
(`jour_suisse_nuit_e2e.rs:565`, `:641`, `:903`, `:911`, `:919` ; `fiscal_years_e2e.rs:1115`, instant fixe
`2025-12-31T23:30:00Z`, que la mutation au jour UTC fait passer à l'exercice 2025). Sites 5, 6 et M7 : sans objet, preuve
précisée (V3-6).

**Axes exercés** : recompte de V2-1 (motif large, ajoutés, modifiés, renommages, supprimés) et clôture de l'ensemble ;
jouabilité d'un filtre `binary(…)` par fichier ; `mod tests` de `src` ajoutés ; praticabilité et masquage de l'AC5
(échecs attendus, configuration Playwright, recette de la 36-7a lue ligne à ligne) ; le préchargement lu en entier et
contre `todayInZurich`, l'environnement `jsdom` et la garde `local-date-guard.test.ts` ; découpage et « une issue, une
release » ; les sept sites et leurs tests sur `main` ; la procédure de mutation ; les lignes de `docs/testing.md`
(`:119`, `:121`, `:135`, `:137`, `:455`).

**Axes non exercés** : aucune exécution (interdite) — ni nextest, ni Vitest, ni faketime, ni mutation : la propagation de
`NODE_OPTIONS` aux processus de Vitest sous `mem-guard` n'est établie que par `ac6-vitest-A2027.log` et
`ac6-vitest-sonde.log` de la 36-7a ; contenu des 41 fichiers ajoutés et des Vitest non épinglés, site par site (laissé à
la campagne, D2) ; le manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe revient à la revue
de code ; les 21 `#[ignore]` (relus par la P2).

**Verdict** : quatre MEDIUM rendus et remédiés dans la fiche, plus une décision du Project Lead portée au texte : la règle
de la boucle appelle une **passe P4** (contexte frais, Sonnet), complète (la remédiation touche AC3, AC4, AC5, AC10,
AC11, D7, les tâches et le découpage). Statut maintenu à `drafted`.

## Validation P4

*2026-12-01, `bmad-create-story validate`, contexte frais (Sonnet), lecture seule : ni `cargo`, ni `faketime`, ni `docker`
qui écrive, ni commande `gh` qui écrit. Fiche lue à `b0402035b`.*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V4-1 | MEDIUM | AC5 déclarait l'angle mort de la KF-029 « couvert côté Rust par `path_b_finalize_…` et par l'AC1 ». Faux pour l'AC1 : le test monte un instant **fixe** (`2025-12-31T23:30:00Z`) et attend « Exercice 2026 », `KESH_TEST_INSTANT` n'y change rien. Seule la mutation M3-e le met à l'épreuve. Et sur les sept tests, seuls les trois `onboarding*.spec.ts` portent une date. | `fiscal_years_e2e.rs:1115-1121` ; `mode-expert.spec.ts:20-50` (connexion seule) | AC5 réécrite : ce que le test prouve (site 17 lit l'horloge injectée), ce qui reste hors preuve |
| V4-2 | MEDIUM | AC5 renvoyait à § *Ressources réservées* pour le conteneur, le port et le verrou ; la section ne les nommait pas. Un développeur retombait sur les valeurs de la 36-7a (`kesh-mariadb-dev2`, `.gate-base2.lock`, `/tmp/kesh-voie2`) ou choisissait au hasard une place qu'une autre story emploie. | `docs/agents-orchestration.md` § 5.1 ; `e2e-36-7a.sh:15-16`, `:29` ; `ac4-36-7a.sh:13-15` | place retenue écrite (voie base et Rust, `kesh-mariadb-dev`, `TMPDIR` propre), voie 2 sur désignation seulement |
| V4-3 | LOW | AC3 : `kind(lib)` seul prend les tests de bibliothèque de tous les crates ; la sonde ne disait pas comment obtenir un compte par terme. | `cargo-nextest 0.9.140` : `--message-format json`, `--no-tests` (`auto` = échec seulement si tout le filtre est vide) | `package(<crate>) & kind(lib)`, sonde en un appel JSON groupé par binaire |
| V4-4 | LOW | Tâche 6-bis « avant l'AC4 » : la recette `ac4-36-7a.sh` copiée sert dès l'AC2, qui précède. | ordre de la tâche 2 | 6-bis avant la tâche 2 |
| V4-5 | LOW | Normalisation des messages Playwright : séquences ANSI non citées, comparateur sans lieu ni outil. | `jq` et `node` installés ; `playwright.config.ts:53` (`workers: 1`, aucun `retries`) | ANSI retirées, comparateur sous `e732/` |

**Réponses aux cinq vérifications demandées.**
1. *V3-1 / AC3* : la syntaxe est valide contre `cargo-nextest 0.9.140` ; `binary()`, `kind(lib)`, `package()`, `|` et `&`
   existent, `binary(reports_e2e)` ne prend pas `reports_export_e2e`. Les 41 se recalculent (174 fichiers, 41 ajoutés,
   `--no-renames` : sans renommage) ; **deux seulement** ne sont pas des binaires (`common/sommes_de_controle.rs`,
   `support/jeu_pme.rs`, tous deux en sous-dossier), et leurs consommateurs sont `email_test_e2e`, `mcp_outils_e2e`,
   `reports_e2e`, `reports_export_e2e` ; 30 fichiers de `src` ajoutés portent `2026`. L'ensemble est jouable et
   reproductible, **non clos** (assumé, fichier ajouté qui appelle une aide qui écrit `2026`) : l'AC1 le ferme. Le seul
   bandeau de `harness = false` est une `[[bench]]`, hors nextest.
2. *V3-2 / AC5* : praticable avec `--reporter=line,json`, `jq`, `node` ; corrigé (V4-1, V4-5). L'angle mort de la KF-029
   n'était **pas** bien couvert côté Rust (V4-1) ; il l'est désormais honnêtement : dit hors preuve, sauf le site 17.
3. *V3-3* : la copie sous `e732/` est prescrite et son adaptation désormais complète (V4-2). Les scripts d'origine ne
   suppriment que la base nommée (`DROP DATABASE` de `kesh_e2e_e367` / `kesh_e367`), et leur `mkdir -p "$D/…"` part de
   `WT` : copiés et adaptés, rien n'atteint la base ni le worktree d'une autre story.
4. *D7 / 6-bis* : `scripts/date-decalee.mjs` (vingt lignes, `KESH_TEST_INSTANT_JS`) est correct ; `Date()` sans `new` lève
   bien une `TypeError` sous la classe dérivée, limite écrite à l'AC4 ; aucune garde du dépôt ne lit `scripts/*.mjs`
   (`date_du_jour_garde.rs` : `crates/*/src` ; `local-date-guard.test.ts` : `frontend/src`) ; le motif de la garde des
   chemins est le préfixe d’un dossier personnel de la station, non les chemins de Guy. Défaut d'ordre corrigé (V4-4).
5. *Recyclage* : **oui, la fiche recycle.** Des quatre MEDIUM de la P3 : V3-1 (AC3 non jouable) et V3-2 (comparaison AC5
   sans support) sont nés des **corrections de la P2** (V2-1 et V2-2) ; V3-4 (découpage) est né de la remédiation V2-7 ;
   seul V3-3 (recette câblée sur la 36-7a) est un défaut d'origine. Les deux MEDIUM de la P4 naissent à leur tour de
   remédiations de la P3 (l'affirmation « couvert par l'AC1 » ajoutée par V3-2 ; le renvoi à des ressources écrit par
   V3-3). Sévérité égale (MEDIUM) à P2, P3 et P4, défauts nés du correctif précédent : **le signal de la règle de
   splitting préventif est déclaré au Project Lead.** La fiche porte déjà la coupe de réserve par issue (#1125 entière /
   #1127 entière, § *Modules touchés*) ; aucun module de production n'est touché, le volume est le seul motif.

**Axes exercés** : filtre nextest (syntaxe, binaires consommateurs, population recalculée) ; rapport JSON et angle mort
KF-029 contre `fiscal_years_e2e.rs` et `mode-expert.spec.ts` ; recettes de la 36-7a ligne à ligne (valeurs câblées,
écritures hors worktree) ; D7 et 6-bis contre le fichier d'origine et les gardes ; recyclage des MEDIUM ; propagation du
symptôme corrigé (grep de `kesh-voie2`, `.gate-base2`, « par l'AC1 » dans la fiche).

**Axes non exercés** : aucune exécution (interdite) : nextest, Vitest, faketime, mutations, campagne ; la propagation de
`NODE_OPTIONS` sous `mem-guard` (journaux de la 36-7a seulement) ; le contenu des 41 fichiers ajoutés et des Vitest non
épinglés (laissé à la campagne, D2) ; le manuel (`docs/manual/`, PDF compris) : aucun texte visible n'est touché, l'axe
revient à la revue de code ; les droits `GRANT` de l'utilisateur `kesh` sur `kesh_732` et `kesh_e2e_732` (à constater à
l'étape 0).

**Verdict** : deux MEDIUM rendus et remédiés dans la fiche, hors production : la règle de la boucle appelle une **passe
P5** (contexte frais, Opus). Statut maintenu à `drafted`, fiche et `sprint-status.yaml`.

## Validation P5

*2026-12-01, `bmad-create-story validate`, contexte frais (Opus), passe complète sur la fille, lecture seule du code : ni
`cargo`, ni `faketime`, ni `docker` qui écrive, ni commande `gh` qui écrit. Fiche lue à `c9ca4d24b` (tête de la
branche) ; recettes et préchargement de la 36-7a lus en entier sous `kesh-gate-logs/e36-7/`.*

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**, tous remédiés dans la fiche.

| # | Sévérité | Finding | Preuve lue | Remède |
|---|---|---|---|---|
| V5-1 | MEDIUM | AC5 : la remédiation V4-1 a sur-corrigé. Elle concluait que le chemin de la finalisation (site 17) n'est **pas** exercé sous 2027 côté Rust et que « seule la mutation M3-e » de la 73-2b le prouve — d'où une preuve de cette story qui dépendait de la fille sœur. Or `path_b_finalize_creates_fiscal_year` et `demo_path_creates_fiscal_year` montent le serveur sur l'horloge de test (`KESH_TEST_INSTANT`) et attendent l'exercice de l'année du jour : l'AC1 les joue sous 2027. | `fiscal_years_e2e.rs:47-70` (`spawn_app` → `spawn_app_a(pool, None)` → `new_for_tests`), `:1053`, `:1078-1084`, `:1631-1632` | AC5 réécrite : côté serveur prouvé par l'AC1 (deux tests nommés au journal sous chaque instant) ; M3-e prouve autre chose ; angle mort restreint à la suite côté navigateur |
| V5-2 | MEDIUM | Recettes copiées : remplacer seulement la valeur du verrou rend `ac4-36-7a.sh` inexécutable sous la place retenue. Le script prend lui-même `flock $V2LOCK` ; lancé sous la prise prescrite par § *Ressources réservées* (`flock … .gate.lock scripts/mem-guard.sh …`) avec `.gate.lock` à l'intérieur, il attend sans fin le verrou de sa propre prise ; et sa suite sous `faketime` tourne hors de `mem-guard` (un `mem-guard` imbriqué prendrait une seconde place sur deux). | `ac4-36-7a.sh` (`V2LOCK`, `flock $V2LOCK timeout …` ×2, `scripts/mem-guard.sh cargo nextest archive`) ; `e2e-36-7a.sh` (aucun verrou intérieur, « à lancer SOUS le verrou ») ; `docs/agents-orchestration.md:195-204` ; `scripts/mem-guard.sh` (deux places par station) | § *Ressources réservées* : structure des verrous de chaque copie écrite |
| V5-3 | LOW | Tâche 1 : « rejouer les rouges de départ (AC6, AC9) » — l'AC9 est à la 73-2b : renvoi cassé par le découpage. | ligne de la tâche 1 | renvoi corrigé |
| V5-4 | LOW | AC1 : « rouges de charge » sans définition ni preuve de classement. | AC1 | défini, classé après un rejeu isolé vert |
| V5-5 | LOW | Les deux recettes exportent `TMPDIR` sans le créer ; `/tmp/kesh-732` n'existe pas. | `e2e-36-7a.sh`, `ac4-36-7a.sh` (`export TMPDIR=…`) ; `ls /tmp/kesh-732` : absent | `mkdir -p` prescrit |
| V5-6 | LOW | Vitest (AC4) et D7 : voie de verrou non nommée (voie frontend). | `docs/agents-orchestration.md:198` | nommée |
| V5-7 | LOW | AC3 : trois des 30 fichiers de `src` n'ont aucun test (un `vert` y serait vide) ; les doctests ne tournent pas sous nextest (angle mort non nommé). | `grep` des `cfg(test)` et `#[test]` sur les 30 ; huit fichiers à doctest et commentaire `2026` | « sans test » au Change Log ; angle mort (iv) |
| V5-8 | LOW | D7 / tâche 6-bis : rien n'interdit un chemin absolu de la station dans l'en-tête de `scripts/date-decalee.mjs` (décision de Guy du 2026-11-27, garde à venir ; la garde actuelle de `textes_coherents.rs:3261` ne vise que `/ho`+`me/b`). | `textes_coherents.rs:3259-3262` | en-tête sans chemin absolu |

**Réponses aux vérifications demandées.**
1. *Cohérence seule* : les renvois à la 73-2b sont tous des renvois de périmètre (AC8, AC9, tâche 5, § *#1127*,
   § *Les mutations à jouer*), valides : la fiche sœur existe et porte ces éléments ; un seul cassé (V5-3), et une
   dépendance de preuve (V5-1), tous deux levés. Les renvois à la mère restent historiques (§ *Modules touchés*,
   validations P1 à P4), annoncés comme tels.
2. *AC3* : recompté à `c9ca4d24b` — 174 fichiers, **41 ajoutés**, dont deux modules d'aide (`common/sommes_de_controle.rs`,
   `support/jeu_pme.rs`) ; **30** fichiers de `src` ajoutés, tous de bibliothèque ; `package(<crate>) & kind(lib)` et la
   sonde par binaire sont corrects ; trois fichiers sans test (V5-7).
3. *AC5* : rapport JSON (`--reporter=line,json`, `PLAYWRIGHT_JSON_OUTPUT_NAME`), identité fichier-ligne-titre, message
   normalisé, rejeu isolé : praticables ; `workers: 1` vérifié (`playwright.config.ts:53`) ; aucun `retries` dans le
   fichier (défaut 0).
4. *Angle mort de la KF-029* : couvert **côté Rust par l'AC1** (V5-1), et non seulement par M3-e ; reste hors preuve la
   suite côté navigateur des trois `onboarding*.spec.ts`.
5. *Recettes et place* : les copies n'atteignent ni la base ni le worktree d'une autre story (les `DROP DATABASE` ne
   visent que la base nommée ; `mkdir -p "$D/…"` part de `WT` ; droits `kesh%` du fichier `01-dev-grants.sql` couvrant
   `kesh_732` et `kesh_e2e_732`). Défauts de verrou et de `TMPDIR` corrigés (V5-2, V5-5).
6. *D7* : le fichier d'origine (vingt lignes) est correct ; la tâche 6-bis précède bien la tâche 2.
7. *Production* : aucun module de production n'est touché ; AC10 le contrôle.
8. *Recyclage* : **oui, encore.** Les deux MEDIUM naissent de remédiations antérieures : V5-1 de V4-1 (même paragraphe
   de l'AC5, troisième réécriture de l'angle mort de la KF-029 : V3-2 → V4-1 → V5-1) ; V5-2 de V3-3 et V4-2 (adaptation
   des recettes de la 36-7a, troisième passe). Sévérité égale (MEDIUM) à P2, P3 et P4. Le découpage par issue ayant
   déjà été fait, le signal se déclare au Project Lead ; ce qui recycle n'est plus le périmètre, mais deux paragraphes
   de procédure qu'aucune lecture ne prouve — seule l'exécution de l'étape 0 les tranchera.

**Axes exercés** : cohérence de la fille seule (renvois à la 73-2b et à la mère) ; recompte de l'AC3 et nature des 30
fichiers de `src` ; praticabilité de l'AC5 (rapport, configuration Playwright) ; l'angle mort de la KF-029 contre
`fiscal_years_e2e.rs` (montage de l'horloge lu jusqu'à `new_for_tests`) ; les deux recettes de la 36-7a et le
préchargement, ligne à ligne, contre la place retenue, `docs/agents-orchestration.md` § 4 et § 5.1, `mem-guard` et le
fichier des droits ; les lignes de `docs/testing.md` (`:119`, `:121`, `:123`, `:124`, `:134`, `:135`, `:137`) et la
liste des six rouges de faketime ; la garde des chemins ; l'absence de module de production ; la propagation (grep de
« seule la mutation », `M3-e`, `AC9`, `V2LOCK`, `kesh-voie2` dans la fiche, et de `path_b_finalize` dans la 73-2b).

**Axes non exercés** : aucune exécution (interdite) : nextest, Vitest, faketime, campagne, sonde ; le comportement de
`flock(1)` imbriqué n'est établi que par sa sémantique (une description de fichier par `open`), non rejoué ; le contenu
des 41 fichiers ajoutés, des Vitest non épinglés et des 28 specs E2E (laissé à la campagne, D2) ; les neuf lignes de
l'instant antérieur (relues par la P2, à relire à l'étape 0) ; le manuel (`docs/manual/`, PDF compris) : aucun texte
visible n'est touché, l'axe revient à la revue de code ; la fiche sœur 73-2b n'a été lue qu'aux lignes qui citent
la 73-2a, `M3-e` et `path_b_finalize`.

**Verdict** : deux MEDIUM rendus et remédiés dans la fiche, hors production ; recyclage déclaré. La règle de la boucle
appelle une **passe P6** (contexte frais, Sonnet), complète. Statut maintenu à `drafted`, fiche et `sprint-status.yaml`.

## Change Log

- **2026-12-01 — Fille de la 73-2 (statut `drafted`).** Découpage par issue de la fiche mère `73-2-tests-dates-2026.md`
  (passée en `split`), décidé par l'orchestrateur : le recyclage constaté à la validation P4 (réponse 5) déclenche la
  règle de splitting préventif, signal déclaré au Project Lead. Cette fille porte **#1125 entière** ; la 73-2b porte
  #1127 entière. Ce qui a été retiré de la mère : § *#1127* des constats, § *Les mutations à jouer*, AC8 et AC9 (renvois
  conservés), tâche 5, le cas « assertion manquante » des tests, la ligne de la note de version. Tout le reste, historique
  des validations P1 à P4 compris, est à l'identique. La passe P5 se joue sur cette fille.
- **2026-12-01 — Validation P5 (Opus) : 0/0/2/6, remédiée dans la fiche.** Tendance des passes : P1 0/2/3/4 (Opus), P2
  0/0/2/5 (Sonnet), P3 0/0/4/3 (Opus), P4 0/0/2/3 (Sonnet), P5 0/0/2/6 (Opus). Recyclage persistant (V5-1 né de V4-1,
  V5-2 de V3-3 et V4-2), signal redéclaré au Project Lead. Statut `drafted` ; P6 à lancer (Sonnet, complète).
