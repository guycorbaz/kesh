//! Registre des routes mutantes et sa garde — Story 25-1b (AC 11), étendu au
//! rejeu sur interblocage par la Story 15-5e1 (AC1, AC4 test 6 ; choix C58),
//! achevé par la Story 15-5e2 (plus aucune route « à rejouer », `retry_with`
//! restreint à `post_accept`).
//!
//! Chaque route mutante porte **deux statuts** : son statut d'audit
//! ([`Status`]) et son statut de rejeu ([`Rejeu`]). Une route ajoutée demain
//! s'examine **une fois**, pour les deux propriétés.
//!
//! # Ce que ce test établit, et ce qu'il n'établit PAS
//!
//! ⛔ **Il ne vérifie PAS qu'une route est réellement tracée.** Le traçage se
//! fait au repository, parfois à trois appels de distance du handler, et aucune
//! analyse statique raisonnable ne le suit. Le contenu des traces est l'affaire
//! des tests par route (`users_e2e`, `contact_persons_e2e`, …).
//!
//! ✅ **Il vérifie que toute route mutante a été EXAMINÉE.** C'est une propriété
//! plus faible, et la seule qui soit décidable — mais elle ferme le mode
//! d'échec le plus coûteux : une route ajoutée demain, qui n'écrirait aucune
//! trace **sans que rien ne le signale**.
//!
//! # Pourquoi un diff ensembliste et non un compteur
//!
//! ⚠️ Comparer des NOMBRES ne détecterait pas une route retirée pendant qu'une
//! autre est ajoutée : le compte resterait égal et la dérive invisible. Le test
//! `admin_pat_denied_e2e` peut compter, lui, parce qu'il opère sur un bloc clos
//! entre marqueurs ; les 145 routes sont réparties dans tout le fichier.
//!
//! # Deux fichiers, deux volets
//!
//! L'ensemble clos de l'INVENTAIRE est celui de `lib.rs` (142 routes à la
//! release 0.17.0 — v017-3a, v016-2a et v017-4a réunies, mesuré le 2026-10-31 —,
//! puis 144 à la 0.17.3, Story v0172-session, 145 à la 33-5, 146 à la 34-2 et
//! 147 à la 37-1, 152 à la 37-2 — la récupération des cours, puis les quatre
//! routes des cours retenus et des genres d'un exercice —, 153 à la 37-3b — la
//! conversion entre devises —, 155 à la 37-5 — l'aperçu et la passation de la
//! réévaluation —, 156 à la v0190-nom-societe — le nom de la société —, 157 à
//! la 36-16a (42-1) — le changement de compte analytique d'une facture —, ces
//! deux dernières unies à l'Epic 37 par l'intégration de la 0.19.0 — et 158 à la
//! 38-11b — l'import du CSV PayPal — ; dont `/mcp`, monté
//! par `route_service` — Story 32-6a) ; celui du REGISTRE est plus large
//! (162), car quatre routes
//! mutantes vivent dans `routes/test_endpoints.rs` (la quatrième, le pilotage
//! de la source factice des cours, à la 37-2) et sont montées par un `nest()`.
//! *(Ces nombres sont l'historique de leur date ; les valeurs vivantes sont celles
//! des assertions de `the_registry_partition_is_what_the_story_declares` et de
//! `the_replay_partition_is_what_the_story_declares` : 212 routes de `lib.rs` et
//! 217 au registre à la réunion des Stories 80-5a-bis et 80-6, la validation des loyers
//! d'un mois et la case des loyers et des baux comprises.)*
//! D'où :
//!
//! - volet « route absente du registre » → sur les **deux** fichiers, faute de
//!   quoi une cinquième route de `test_endpoints.rs` n'alerterait personne ;
//! - volet « entrée du registre absente du code » → sur les deux également,
//!   chaque entrée nommant le fichier dont elle provient.
//!
//! # Le rejeu sur interblocage : ce que le registre établit, et ce qu'il n'établit PAS
//!
//! ✅ La colonne [`Rejeu`] grave l'**inventaire fermé des routes qui écrivent au
//! journal** (Story 15-5e1, AC1 — remonté depuis les primitives d'écriture au
//! journal jusqu'aux handlers) : toute route mutante y est classée, et le volet
//! (c) ([`every_replayed_route_calls_an_envelope`]) échoue sur une route
//! `Rejouee` dont le handler n'appelle aucune enveloppe. Le volet (c bis)
//! ([`no_route_calls_retry_with_except_post_accept`]) échoue sur tout appel
//! direct à la primitive `retry_with` dans `src/routes/`, **quel que soit le
//! statut de la route**, hors des handlers de [`RETRY_WITH_AUTORISE`].
//!
//! ⛔ Il n'établit PAS :
//!
//! - **(i)** qu'une route classée `SansEcritureAuJournal` n'écrit pas au
//!   journal : l'écriture se fait au dépôt, parfois à trois appels du handler.
//!   C'est la classification de l'inventaire de l'AC1, recontrôlée en revue.
//! - **(ii)** que le 1213 **atteint** le prédicat : le volet (c) est statique —
//!   il voit l'appel, pas le chemin de l'erreur ; une conversion faite dans la
//!   fermeture le passerait. Seuls les tests 2 à 5, 7, 9 et 10 de
//!   `rejeu_interblocage_e2e.rs` le prouvent dynamiquement, pour huit routes de
//!   la famille `DbError` (quatre qui écrivent au journal, l'enregistrement des
//!   réglages de facturation, et — Story 15-12a — la clôture et la création
//!   d'un exercice, enveloppe `kesh_db::retry` ; et — Story 30-1a, #686 — la
//!   création d'un lot de paiement, `payment_batches::create_payment_batch`,
//!   par `payment_batch_creation_is_replayed_when_it_is_the_deadlock_victim`,
//!   T-a14). Pour la famille `AppError`, le test 1 éprouve
//!   le prédicat et l'enveloppe, et le test 8 le chemin propre aux routes à
//!   verrou nommé sur `reconciliation::manual` (1213 levé sous le verrou,
//!   `match` du handler, `RELEASE_LOCK`, `rollback`, nouvelle tentative) ; et —
//!   Story 29-4a, #651 — six routes `SansEcritureAuJournal` de la famille
//!   `AppError` (`retry_app_on_deadlock`) le prouvent dynamiquement :
//!   `bank_accounts::close_bank_account`, `reopen_bank_account`,
//!   `patch_bank_account_journal_link` et — revue de code P1, E-1 —
//!   `update_bank_account`, `archive_bank_account`, `create_bank_account`, par
//!   `closing_is_replayed_when_it_is_the_deadlock_victim`,
//!   `reopening_is_replayed_when_it_is_the_deadlock_victim`,
//!   `bank_link_patch_is_replayed_when_it_is_the_deadlock_victim`,
//!   `bank_account_update_is_replayed_when_it_is_the_deadlock_victim`,
//!   `bank_account_archive_is_replayed_when_it_is_the_deadlock_victim` et
//!   `bank_account_creation_is_replayed_when_it_is_the_deadlock_victim`
//!   (T29a-4, T29a-9, T29a-10, T29a-13, T29a-14, T29a-15) ; et — Story 84-7 —
//!   `journal_entries::create_journal_entry` (famille `DbError`) et
//!   `vat_returns::file_vat_return` (famille `AppError`), dans le cycle dépôt ↔
//!   écrivain du journal, par `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot`
//!   et `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain`
//!   (`vat_returns_e2e.rs`) ; pour les autres routes, c'est la revue fichier par
//!   fichier.
//! - **(iii)** une enveloppe appelée par une fonction auxiliaire du handler : le
//!   nom doit figurer dans le corps du handler lui-même — c'est la forme exigée.
//! - **(iii bis)** — **angle mort assumé** (revue P1, B-4 = E-2) — que
//!   l'enveloppe **enveloppe l'écriture** : le volet (c) est vrai dès qu'un
//!   appel de ce nom figure dans le corps. Un handler `Rejouee` qui
//!   envelopperait une lecture et ferait l'écriture hors de la fermeture
//!   resterait vert. Ont une preuve dynamique : les huit routes des tests 2 à
//!   5, 7, 9 et 10 de `rejeu_interblocage_e2e.rs` (dont `close_fiscal_year` et
//!   `create_fiscal_year`, Story 15-12a) et de son test T-a14
//!   (`create_payment_batch`, Story 30-1a), la réouverture et le renommage d'un
//!   exercice (`reopen_fiscal_year`, Story 33-1a ; `update_fiscal_year`, Story
//!   34-7, ses deux tests du même fichier), et `reconciliation::manual` (test 8 du
//!   même fichier, Story 15-5e2) ;
//!   `accept_replays_the_batch_when_it_is_the_deadlock_victim`
//!   (`reconciliation_e2e.rs`) pour `reconciliation::accept` ;
//!   `the_put_replays_a_deadlock_it_lost` (`journal_entry_reversal_e2e.rs`,
//!   15-8a) pour `journal_entries::update` ;
//!   `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` (`vat_returns_e2e.rs`,
//!   Story 84-7) pour `journal_entries::create_journal_entry` et
//!   `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` (même fichier) pour
//!   `vat_returns::file_vat_return` ; et, pour la famille `AppError`
//!   des routes `SansEcritureAuJournal` rejouées, la clôture, la réouverture, le
//!   `PATCH`, le `PUT`, l'archivage et la création d'un compte bancaire (Story
//!   29-4a, T29a-4, T29a-9, T29a-10, T29a-13, T29a-14, T29a-15 du même
//!   fichier). Pour toutes les autres routes
//!   `Rejouee` — dont `reconciliation::split` et
//!   `imported_supplier_invoices::complete`, les deux autres fonctions « une
//!   tentative » extraites par la 15-5e2, et `journal_entries::delete`
//!   (rejouée par uniformité avec le `PUT` à la 15-8b — choix C-15-8b-6 —, et
//!   contre un cycle connu depuis la 15-1a-ii : l'acte 1 du lettrage prend une
//!   ligne puis son écriture, le `DELETE` l'écriture puis ses lignes) —, c'est
//!   la revue fichier par fichier.
//! - **(iv)** — **angle mort assumé** — qu'une route `SansEcritureAuJournal` qui
//!   prend un verrou ne soit pas la **victime** d'un cycle avec un flux qui écrit
//!   au journal. P. ex. `accept_batch` tient un verrou partagé sur la ligne
//!   `companies` dès qu'une proposition a inséré son écriture
//!   (`fk_journal_entries_company`), puis demande la sentinelle `FOR UPDATE` de
//!   cette ligne pour une règle à projet ; une route qui attend entre-temps un
//!   verrou exclusif sur `companies` (`companies::lock_books`, `unlock_books`, la
//!   sentinelle des routes de `projects`, `bank_accounts`, `vat`,
//!   `dunning_levels`) ferme le cycle et, plus légère, rend 500. Rare, et hors de
//!   la promesse (« les routes qui écrivent au journal ») : le registre établit
//!   que **toute route mutante a été examinée**. Autres candidates nommées en
//!   revue P1 de la 15-5e2 (L-5), sans cycle démontré : `PUT /invoices/{id}`
//!   quand le projet change (sentinelle, projet, facture),
//!   et `POST /projects/{id}/archive` — elle prend des verrous que les flux
//!   rejoués prennent aussi. `POST /fiscal-years/{id}/close`, depuis la Story
//!   33-1a `POST /fiscal-years/{id}/reopen` et, depuis la Story 34-7 (#945), le
//!   renommage `PUT /fiscal-years/{id}` ne sont plus de la liste : elles sont
//!   rejouées (point (vi)). Le lot de **rejet** (`reconciliation::post_reject`, non
//!   rejoué) verrouille ses transactions par identifiant croissant depuis la
//!   Story 27-1 (AC4-bis), comme la suppression d'un import, ce qui ferme leur
//!   cycle. L'**annulation d'un rejet**
//!   (`reconciliation::post_unreject_transaction`, Story 28-5a, non rejouée)
//!   verrouille **une** ligne de `bank_transactions` puis insère une ligne
//!   d'audit ; un seul cycle est nommé (C-28-5-30) : la remise à zéro
//!   d'onboarding (`kesh_seed::reset_demo`) prend `audit_log` par une lecture
//!   verrouillante **puis** supprime `bank_transactions` — l'ordre inverse.
//!   Victime, l'annulation rend 500 sans rien de partiel ; rare (installation
//!   de démonstration), et c'est le cas même de `post_reject`.
//!   S'y ajoutent, **par choix** (Story 15-7a2, revue P1 B-4 = E-4, choix
//!   C-15-7a2-4), les **huit routes d'étape de l'onboarding** autres que
//!   `finalize` (`language`, `mode`, `start-production`, `org-type`,
//!   `accounting-language`, `coordinates`, `bank-account`, `skip-bank`) : leur
//!   transaction unique prend `onboarding_state → companies → accounts` ou
//!   `bank_accounts` et écrit leurs entrées d'audit, **sans enveloppe de rejeu**.
//!   Un 1213 y rend 500 avec annulation complète — rien de partiel, ni mutation
//!   ni trace —, et l'administrateur rejoue l'étape. Une installation en cours
//!   de configuration n'a pas de trafic concurrent : le rejeu n'achèterait rien
//!   qu'on puisse mesurer.
//! - **(v)** quoi que ce soit d'une route `GET` : l'extracteur ne balaie que
//!   `post`, `put`, `delete` et `patch`. Des routes `GET` écrivent pourtant au
//!   journal (`report.generated` et `report.exported` pour les rapports,
//!   `exports.global`, `invoice.pdf_frozen` au premier PDF d'une facture, seule ou
//!   dans le PDF réuni des loyers d'un mois — Story 80-5b, son sommaire compris —,
//!   `payment_batch.pain001_downloaded` à **chaque** téléchargement du fichier d'un
//!   lot de paiement, `HEAD` compris — Story 89-1, son audit tenu par
//!   `payment_batches::download_pain001`, qui ne rend rien sans sa trace) : elles
//!   restent hors de l'extracteur, angle mort assumé et du même ordre que celui de
//!   l'audit (`GET /invoices/{id}/pdf`, `GET /leases/invoices/pdf` et
//!   `GET /leases/invoices/pdf/contents`, plus bas).
//! - **(vi)** **des routes `SansEcritureAuJournal` sont rejouées quand même**
//!   (Story 87-5a : + 3, `vat_instalments::create_vat_instalment`,
//!   `::update_vat_instalment` et `::delete_vat_instalment`, enveloppe
//!   `AppError`, opérations `vat_instalments::create`, `::update`, `::delete` —
//!   leur transaction prend la sentinelle de la société puis la ligne
//!   d'acompte, rangs 1 et 4 bis, cycle possible avec un écrivain du journal ;
//!   Story 115-1 : + 1, `invoice_original_pdf::put_original_pdf`, enveloppe
//!   `AppError` `retry_app_on_deadlock`, opération
//!   `invoice_original_pdf::attach` — sa transaction tient la facture, puis les
//!   verrous d'une pièce jointe à l'écriture ; Story 41-4a : + 3, `journal_entry_documents::post_document`,
//!   `::attach_document` et `::delete_document`, enveloppe `AppError`
//!   `retry_app_on_deadlock`, opérations `journal_entry_documents::add`,
//!   `::attach` et `::delete` — leur transaction tient l'écriture, ses lignes,
//!   puis l'exercice, que la clôture et les écrivains du journal prennent aussi ;
//!   Story 80-6, lot B : + 1, `companies::update_leases_settings`, enveloppe
//!   `DbError`, opération du même nom — la case ne verrouille que la société ; rejouée
//!   comme sa sœur `companies::update_currency_settings`, sans preuve dynamique ;
//!   Story 80-5a : + 1, `lease_invoices::prepare_rent_invoices`, dont l'aide
//!   `lease_invoices::preparer` porte l'enveloppe `DbError`, opération `lease_invoices::create`, un rejeu par bail — la création
//!   tient la fiche puis prend le compte du loyer, `leases::update` fait l'inverse ;
//!   Story 80-4b : + 4, `leases::create_lease`, `leases::update_lease`,
//!   `leases::archive_lease` et `leases::reactivate_lease`, enveloppe `DbError`,
//!   opérations `leases::create`, `update`, `archive` et `reactivate` — le
//!   contrôle de chevauchement lit les baux de l'objet sous verrou : deux
//!   créations sur deux objets sans bail tiennent chacune l'intervalle où l'autre
//!   insère, et l'archivage tient la fiche avant l'entrée d'index que lit le
//!   contrôle ; cycles prouvés par `leases_e2e.rs`, les deux autres font la même
//!   lecture ; Story 80-4a : + 3, `buildings::delete_building`,
//!   `buildings::update_unit` et `buildings::delete_unit`, enveloppe `DbError`,
//!   opérations `buildings::delete`, `buildings::update_unit` et
//!   `buildings::delete_unit` — modifier le libellé d'un objet tient l'objet puis
//!   prend l'immeuble en partagé par la clé étrangère, l'effacement de
//!   l'immeuble fait l'inverse : cycle prouvé des deux côtés par
//!   `buildings_e2e.rs` ; `delete_unit`, par défense ; Story tva4b-3 : + 1, `vat_returns::set_vat_return_payment`,
//!   enveloppe `AppError`, opération `vat_returns::set_payment` — sa
//!   transaction prend `lock_for_update_in_tx`, rangs 1, 2 et 4, sentinelle
//!   comprise, cycle réel avec un écrivain du journal ; Story 84-6a : + 1, `vat_return_documents::post_document`, enveloppe
//!   `AppError` `retry_app_on_deadlock`, opération `vat_return_documents::add` —
//!   par défense : sa transaction prend `lock_for_update_in_tx`, rangs 1, 2 et 4 ;
//!   Story 84-4a : + 2, `vat_returns::reopen_vat_return` et
//!   `vat_returns::create_vat_return_correction`, enveloppe `AppError`
//!   `retry_app_on_deadlock`, opérations `vat_returns::reopen` et
//!   `vat_returns::create_correction` — mêmes verrous que le dépôt, rangs 1, 2
//!   et 4 de C-0-13 ;
//!   Story 84-3a : + 1, `vat_returns::file_vat_return`, enveloppe
//!   `AppError` `retry_app_on_deadlock`, opération `vat_returns::file` — un moyen,
//!   non une défense : un écrivain du journal tient l'exercice puis prend le verrou
//!   partagé de la clé étrangère sur `companies`, le dépôt tient la sentinelle de
//!   société puis attend l'exercice, cycle réel prouvé des deux côtés par
//!   `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` et
//!   `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` (`vat_returns_e2e.rs`,
//!   Story 84-7 ; `depot_et_creation_concurrents_aboutissent_tous_deux` garde,
//!   par la route réelle, l'absence de 500) ;
//!   Story 89-1, unie par la fusion de la v0.25.0 : + 2,`payment_batches::release_payment_batch_item` et
//!   `payment_batches::cancel_payment_batch_declared`, enveloppe `DbError`,
//!   opérations `payment_batches::release` et `payment_batches::cancel_declared`,
//!   écriture sous le verrou du lot puis des factures) : `fiscal_years::update_fiscal_year` (enveloppe `DbError`, opération
//!   `fiscal_years::update_name`, Story 34-7, #945 : le renommage tient l'exercice
//!   puis son homonyme par la lecture de doublon, alors que la clôture tient ses
//!   antérieurs puis l'exercice, et la validation d'une facture fournisseur le
//!   sien puis les autres exercices de son année ; victime, il rendait 500 là où
//!   le pré-contrôle refuse en 400 ; tenue par
//!   `fiscal_year_rename_is_replayed_when_it_is_the_deadlock_victim` et
//!   `fiscal_year_valid_rename_succeeds_after_the_replay`,
//!   `rejeu_interblocage_e2e.rs`), `fiscal_years::reopen_fiscal_year` (enveloppe `DbError`, Story 33-1a,
//!   #926 : la réouverture tient un exercice puis demande ses postérieurs, la
//!   validation d'une facture fournisseur tient le sien puis demande ceux de son
//!   année ; tenue par `fiscal_year_reopen_is_replayed_when_it_is_the_deadlock_victim`,
//!   `rejeu_interblocage_e2e.rs`), `onboarding::finalize` (enveloppe `AppError`, Story
//!   15-5e2 — la seule des neuf routes d'étape à l'être, cf. (iv)),
//!   `company_invoice_settings::update_invoice_settings` (enveloppe `DbError`,
//!   exposée par l'avance des réglages de la saisie fournisseur — choix C70),
//!   et — Story 15-12a, #543 — `fiscal_years::create_fiscal_year` et
//!   `fiscal_years::close_fiscal_year` (enveloppe `DbError`
//!   `kesh_db::retry::retry_on_deadlock`, opérations `fiscal_years::create` /
//!   `fiscal_years::close` : la clôture dans l'ordre et la garde de création
//!   forment des cycles avec la contre-passation et entre elles), et —
//!   Story 15-7b1, #434 — `onboarding::seed_demo`, dont la dernière
//!   transaction est rejouée **dans `kesh-seed`** (`retry_with`, prédicat
//!   `kesh_seed::is_seed_retryable`), hors de `src/routes/` : ni le volet (c)
//!   ni le (c bis) ne la voient (choix C-15-7b1-1). La colonne
//!   dit l'inventaire de l'AC1, pas la présence d'une enveloppe, et le volet
//!   (c) ne les examine pas : `update_invoice_settings` est tenue par le test
//!   7 de `rejeu_interblocage_e2e.rs`, la clôture et la création d'un exercice
//!   par ses tests 9 et 10, `onboarding::finalize` par sa revue,
//!   `onboarding::seed_demo` par `seed_demo_last_transaction_is_replayed_on_deadlock`
//!   et `is_seed_retryable_accepts_1213_and_only_it` (`onboarding_audit_e2e.rs`,
//!   une 1213 levée par déclencheur — revue P1 de la 15-7b1) — et le volet
//!   (c bis) interdit qu'elle revienne à un `retry_with` à prédicat écrit en
//!   ligne. Et — Story 15-7b2, #434 — `onboarding::reset`, dont chaque essai
//!   est une transaction unique rejouée **dans `kesh-seed`** (`reset_demo`,
//!   `retry_with`, même prédicat), tenue par `reset_replays_a_deadlocked_attempt`
//!   et `is_seed_retryable_on_a_real_deadlock` (`onboarding_audit_e2e.rs`) —
//!   choix C-15-7b2-1. Et — Story 27-1, #632 — `bank_imports::delete`
//!   (enveloppe `AppError` `crate::retry::retry_app_on_deadlock`, opération
//!   `bank_imports::delete`) : un lot d'acceptation verrouille plusieurs
//!   transactions du même import dans l'ordre des propositions, la suppression
//!   par identifiant croissant — un cycle est possible (choix C-27-1-2) ; tenue
//!   par sa revue, aucune preuve dynamique. Et — Story 29-4a, #651 —
//!   `bank_accounts::close_bank_account`, `bank_accounts::reopen_bank_account`
//!   et `bank_accounts::patch_bank_account_journal_link` (enveloppe `AppError`,
//!   opérations `bank_accounts::close`, `::reopen`, `::patch`) : chacune
//!   demande l'exclusif de la ligne du compte, et sa demande **en attente**
//!   derrière un détenteur partagé fait attendre toute demande **neuve** de la
//!   ligne — l'exclusif d'une route de gestion qui tient la sentinelle
//!   `companies`, ou la transaction `t2` de T29a-4 ; non la revérification de
//!   l'import et du lot, redemande d'un partagé tenu, qui passe (T29a-6,
//!   T29a-7). Le cycle à trois atteignable en 29-4a est `I → M → E → I` : un
//!   import ou un lot `I` tient le compte en partagé par son `INSERT` et
//!   demande `companies`, que tient la route de gestion `M`, en file derrière
//!   `E` ; `E` y est la victime désignée, la plus légère (choix C-29-4-5,
//!   C-29-4-14, C-29-4-19) ; tenues par T29a-4, T29a-9 et T29a-10
//!   (`rejeu_interblocage_e2e.rs`). Et — même story, revue de code P1, E-1 —
//!   `bank_accounts::update_bank_account`, `archive_bank_account` et
//!   `create_bank_account` (enveloppe `AppError`, opérations
//!   `bank_accounts::update`, `::archive`, `::create`) : chacune tient la
//!   sentinelle `companies` en exclusif puis demande la ligne d'un compte
//!   (`PUT`, archivage ; la création quand elle démote le principal) — la
//!   route de gestion `M` du cycle ci-dessus, à deux (`I ↔ M`) ou à trois,
//!   préexistant, dont elle était la victime en `500` (choix C-29-4-28) ;
//!   tenues par T29a-13, T29a-14 et T29a-15 (même fichier). ⚠️ *Mesuré et
//!   supposé* (Story 29-4b, T6-bis, R-1 et R-4) : T29a-13 et T29a-14 jouent
//!   la forme réelle à deux (la route tient la sentinelle et attend la ligne
//!   du compte, tenue par la transaction de test) ; **T29a-15 joue un cycle
//!   synthétique** — la transaction de test tient `company_invoice_settings`
//!   en exclusif, que la création demande en partagé après la sentinelle ;
//!   aucune route réelle ne tient ce verrou puis demande `companies` —, même
//!   mécanique de rejeu, mais **la démotion du principal n'est pas jouée**.
//!   Restent **raisonnés, non mesurés** : que l'`INSERT` d'un import ou d'un
//!   lot contrôle sa clé étrangère vers le compte **avant** celle vers
//!   `companies` (ordre des contrôles d'InnoDB ; le squash et les migrations
//!   ne déclarent pas ces clés dans le même ordre), et le périmètre de
//!   l'exclusif de `flip_primary_off_for_company` (balayage de l'index
//!   `fk_bank_accounts_company`, sans `EXPLAIN` au dépôt — il peut couvrir
//!   d'autres comptes de la société que l'ancien principal). Treize : dix
//!   avant la revue de code P1 de la 29-4a, plus ces trois. Et — Story 29-8,
//!   #670 — `reconciliation::post_link_transaction` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération `reconciliation::link`,
//!   comme `post_manual`) : le rattachement n'écrit rien au journal, mais il
//!   verrouille, sous le verrou nommé du compte, la transaction, le règlement
//!   puis son écriture (`reconciliation_link::link_in_tx`) — l'ordre `s → je`
//!   de l'annulation d'un règlement, avec laquelle il se dispute le règlement ;
//!   tenue par sa revue, **aucune preuve dynamique** (aucun test d'interblocage
//!   forcé, C-29-8-11). Quatorze avec elle. Et — Story 30-1a, #686, AC-a8 —
//!   `payment_batches::create_payment_batch` (enveloppe `DbError`
//!   `kesh_db::retry::retry_on_deadlock`, opération `payment_batches::create`,
//!   comme la confirmation) : la création d'un lot n'écrit rien au journal,
//!   mais la Story 30-1b ouvre un cycle entre elle et l'acceptation de
//!   plusieurs propositions (verrous facture → compte → articles) ; tenue par
//!   T-a14 (`rejeu_interblocage_e2e.rs`). Quinze avec elle. Et — Story 30-2c,
//!   #685, AC19 et AC24 — `imported_supplier_invoices::attach_source_document`
//!   et `detach_source_document` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opérations
//!   `imported_supplier_invoices::attach` et `::detach`) : joindre et détacher
//!   un document n'écrivent rien au journal ; le rattachement verrouille le
//!   document, la facture puis la sentinelle `companies` (C-30-2-46), et forme
//!   un cycle nommé avec l'acceptation d'un lot de rapprochement et la
//!   confirmation d'un lot de paiement (qui tiennent `companies` en partagé
//!   puis verrouillent une facture) ; le détachement ne
//!   verrouille que la ligne du document. Tenues par les tests sans rejeu de
//!   `crates/kesh-db/tests/supplier_document_attachment.rs`, **aucune preuve
//!   dynamique du rejeu** (C-30-2-45). Dix-sept avec elles. Et — Story
//!   v017-3a, #671 — `reconciliation::post_link_entry` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération
//!   `reconciliation::link_entry`, comme `post_link_transaction`) : le
//!   rattachement à une écriture n'écrit rien au journal, mais il verrouille,
//!   sous les verrous nommés du compte de la transaction et des comptes
//!   bancaires de l'écriture, la transaction puis l'écriture
//!   (`reconciliation_link::link_entry_in_tx`), que se disputent la
//!   contre-passation, la modification et la suppression d'une écriture ;
//!   tenue par sa revue et par l'entrelacement forcé T-race-3
//!   (`reconciliation_link_entry_e2e.rs`), **aucune preuve dynamique du
//!   rejeu** (aucun interblocage forcé). Dix-huit avec elle. Et — Story
//!   v017-4a, #849 — quatre routes de la facture fournisseur, qui n'écrivent
//!   plus au journal mais gardent ou reçoivent une enveloppe (C-v017-4-37) :
//!   `supplier_invoices::create_supplier_invoice` et
//!   `imported_supplier_invoices::complete_import`, reclassées depuis
//!   `Rejouee` (un brouillon, sans écriture), et le `PUT` et le `DELETE` d'un
//!   brouillon (`update_supplier_invoice`, enveloppe `AppError`, opération
//!   `supplier_invoices::update` ; `delete_supplier_invoice`, enveloppe
//!   `DbError`, opération `supplier_invoices::delete`) : les verrous partagés
//!   des clés étrangères de l'insertion des lignes forment un cycle avec une
//!   validation aux comptes croisés ; tenues par leur revue, **aucune preuve
//!   dynamique du rejeu**. Vingt-deux avec elles. Et — Story v0172-session
//!   (0.17.3), #876, choix C-v0172s-59 — `session_settings::update_session_settings`
//!   (enveloppe `DbError` `kesh_db::retry::retry_on_deadlock`, opération
//!   `session_settings::update_session_settings`) : deux `PUT` simultanés à
//!   version 0 sur table vide s'interbloquent sur le verrou d'intervalle du
//!   `SELECT … FOR UPDATE` ; tenue par `session_settings_e2e.rs` (rejeu
//!   exigé). Story 34-2 (#533) : `bank_accounts::create_bank_account` **sort**
//!   de ce point — elle écrit au journal quand elle porte un solde d'ouverture,
//!   et passe `Rejouee` ; ce qui est dit d'elle plus haut (cycle de la
//!   démotion, T29a-15) reste vrai. Et — Story
//!   34-11a2, #972, choix C-e341-40 — `accounts::update_account` (enveloppe
//!   `AppError` `crate::retry::retry_app_on_deadlock`, opération
//!   `accounts::update`) : le retypage prend la ligne `accounts` `FOR UPDATE`
//!   puis lit les comptes bancaires liés sous verrou partagé, contre une
//!   création, un `PUT` ou un `PATCH` de compte bancaire qui relit le type du
//!   compte lié sous verrou partagé ; tenue par
//!   `retypage_croise_avec_la_creation_d_une_carte`
//!   (`crates/kesh-db/tests/credit_card_repository.rs`, sérialisation, non
//!   rejeu) — **aucune preuve dynamique du rejeu**. Et — Story 37-1, AC-3
//!   (37-1-CR2-P1-1) — `companies::update_currency_settings` (enveloppe
//!   `DbError` `kesh_db::retry::retry_on_deadlock`, opération
//!   `companies::update_currency_settings`) : le réglage multi-devises n'écrit
//!   rien au journal, mais l'activation tient `companies` `FOR UPDATE` puis
//!   demande les exercices de la société, alors qu'une saisie d'écriture tient
//!   l'exercice puis prend `companies` en partage par sa clé étrangère ; et la
//!   validation d'une facture, l'avoir et la saisie fournisseur prennent les
//!   réglages de facturation `FOR UPDATE` avant l'exercice, que l'activation
//!   lit en partage après lui ; tenue par
//!   `currency_settings_activation_is_replayed_when_it_is_the_deadlock_victim`
//!   (`rejeu_interblocage_e2e.rs`). Et — Story 37-1, AC-4 bis
//!   (37-1-CR3-P2-1) — `accounts::create_account` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération `accounts::create`) : un
//!   `POST` qui porte des comptes de différence propres tient `companies`
//!   `FOR UPDATE`, puis passe le parent à non imputable (exclusif sur sa
//!   ligne), alors qu'une écriture CHF sur ce parent le tient en partage puis
//!   demande `companies` en partage à son `INSERT` ; tenue par
//!   `account_creation_is_replayed_when_it_is_the_deadlock_victim`
//!   (`rejeu_interblocage_e2e.rs`). Le même cycle, par le compte visé, vaut
//!   pour `accounts::update_account` quand le `PUT` porte des comptes propres
//!   (`account_update_is_replayed_when_it_is_the_deadlock_victim`, même
//!   fichier — la première preuve dynamique de son rejeu). Et — Story 37-2,
//!   AC-3 — `exchange_rates::fetch_rates` (enveloppe `DbError`
//!   `kesh_db::retry::retry_on_deadlock`, opérations `exchange_rates::fetch` et
//!   `exchange_rates::copy_fetched`, appelée **dans
//!   `exchange_rates::recuperation`**, hors de `src/routes/`, comme
//!   `onboarding::seed_demo` l'est dans `kesh-seed`) : la récupération n'écrit
//!   rien au journal, mais elle tient ses lignes `_kesh_fetched_exchange_rates`
//!   `FOR UPDATE`, puis copie dans `exchange_rates` (`companies` en partage par
//!   la clé étrangère, `accounts` lus en partage par le filtre des devises) —
//!   cycle possible avec une route d'exercice ou de compte qui copie aussi ;
//!   tenue par sa revue, **aucune preuve dynamique du rejeu**. Et — Story
//!   37-2, AC-5 — les quatre routes des cours retenus et des genres :
//!   `exchange_rates::put_rate`, `exchange_rates::reset_rate`,
//!   `exchange_rates::acknowledge_notices` (enveloppe `DbError`
//!   `kesh_db::retry::retry_on_deadlock`, opérations du même nom) et
//!   `fiscal_years::update_rate_kinds` (opération
//!   `fiscal_years::update_rate_kinds`) : elles écrivent `exchange_rates` (ou,
//!   pour les genres, l'exercice `FOR UPDATE` puis y copient), `companies` en
//!   partage par la clé étrangère — cycle possible entre elles, avec la
//!   récupération et la copie (mêmes clés uniques), et, pour les genres, avec
//!   l'activation de 37-1 ; `put_rate` est tenue par
//!   `exchange_rate_put_is_replayed_when_it_is_the_deadlock_victim`
//!   (`rejeu_interblocage_e2e.rs`), les trois autres par leur revue. Et — Story
//!   48-12a, #975, D3ter (décision de Guy du 2026-11-19) — `invoices::create_invoice`
//!   et `invoices::update_invoice` (enveloppe `DbError`
//!   `kesh_db::retry::retry_on_deadlock`, opérations `invoices::create` et
//!   `invoices::update`) : avec un projet, la création d'une facture client tient
//!   la sentinelle `companies` et le projet en exclusif avant de demander le
//!   contact en partage (clé étrangère de son `INSERT`), et la modification fait
//!   de même quand elle pose un projet non nul neuf et change le contact ; la
//!   création, la complétion et la modification d'une facture fournisseur
//!   tiennent ce contact en exclusif (verrou du fournisseur de la règle
//!   anti-doublon) avant de demander `companies` ou le projet en partage ; tenues
//!   par `invoice_create_is_replayed_when_it_is_the_deadlock_victim` et
//!   `invoice_update_is_replayed_when_it_is_the_deadlock_victim`
//!   (`rejeu_interblocage_e2e.rs`).
//!   Et — Story 38-11c1 (relevé P2-L1 de la revue de la 38-11b) —
//!   `paypal_imports::create` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération `paypal_imports::create`) :
//!   l'import PayPal n'écrit rien au journal, mais sa relecture verrouillante
//!   des soldes pose des verrous partagés sur les lignes `bank_accounts` de la
//!   société, puis son `INSERT bank_imports` demande `companies` en partage,
//!   alors qu'un `POST`, `PUT`, `PATCH` ou archivage de compte bancaire tient
//!   la sentinelle `companies` en exclusif puis demande une de ces lignes ;
//!   tenue par `import_rejoue_un_interblocage_avec_un_geste_de_compte`
//!   (`paypal_import_e2e.rs`). Et — Story 39-11b — `wise_imports::create`
//!   (opération `wise_imports::create`), pour la même raison : les imports de
//!   prestataire passent par le cœur commun `provider_imports::import_lines`
//!   (Story 38-12a ; Wise depuis la Story 39-14 — avant, la copie de la 39-11b,
//!   `paypal_imports::run_provider_import`), qui porte l'enveloppe (et non plus
//!   le corps du handler) ; tenue par
//!   `import_wise_rejoue_un_interblocage_avec_un_geste_de_compte`
//!   (`wise_import_e2e.rs`).
//!   Et — Story 46-5a — `accounts::apply_groups` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération `accounts::apply_groups`,
//!   appelée par son corps `apply_groups_checked`, comme
//!   `exchange_rates::acknowledge_notices` par `acquitter`) : la route groupée
//!   du plan n'écrit rien au journal, mais elle verrouille tous les comptes de
//!   la demande `FOR UPDATE`, les numéros des groupes à créer (verrou
//!   d'intervalle d'un numéro absent) puis les parents et leurs ancêtres —
//!   deux demandes sur des numéros voisins, ou des déplacements croisés,
//!   peuvent s'interbloquer ; tenue par sa revue, **aucune preuve dynamique du
//!   rejeu**.
//!   Et — Story 88-1a — `accounts::freeze_account` et
//!   `accounts::unfreeze_account` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opérations `accounts::freeze` et
//!   `accounts::unfreeze`) : elles ne verrouillent que la ligne du compte, mais
//!   leur verrou exclusif en attente peut fermer un cycle avec un écrivain qui
//!   lit plusieurs comptes en partagé (88-1b), et InnoDB désigne alors la
//!   transaction la plus légère ; **aucune preuve dynamique du rejeu**, comme
//!   `accounts::apply_groups`.
//!   Et — Story 82-3a — `accounts::apply_vat_defaults` (enveloppe `AppError`
//!   `crate::retry::retry_app_on_deadlock`, opération
//!   `accounts::apply_vat_defaults`) : le lot des codes TVA par défaut n'écrit
//!   au journal que `account.updated`, mais il verrouille les comptes du lot
//!   `FOR UPDATE` par `accountId` croissant, un point de sauvegarde par compte ;
//!   un interblocage levé dans un élément remonte avant tout
//!   `ROLLBACK TO SAVEPOINT` et rejoue tout le lot — **preuve dynamique** :
//!   `interblocage_rejoue`, `account_vat_defaults_e2e.rs`.
//!   Et — Story 120-9 (#1701) — cinq routes rejouées que ce point ne nommait
//!   pas : `stripe_imports::create` (opération `stripe_imports::create`, par
//!   `provider_imports::import_lines`) ; les deux téléchargements,
//!   `paypal_downloads::create` et `stripe_downloads::create`, rejoués dans leur
//!   tâche de fond par le même cœur (opérations `paypal_downloads::import` et
//!   `stripe_downloads::import`) ; `accounts::archive_account` (enveloppe
//!   `AppError`, opération `accounts::archive`) et
//!   `vat_codes::delete_vat_code` (opération `vat_codes::delete`).
//!   Et — #1280, Story 121-4 — `accounts::reactivate_account` (enveloppe
//!   `AppError`, opération `accounts::reactivate`) : elle tient `companies`
//!   en partage puis demande le parent `FOR UPDATE`, qu'une écriture tient en
//!   partage avant de demander `companies` ; la seconde est tenue par
//!   `account_reactivation_is_replayed_when_it_is_the_deadlock_victim`
//!   (`rejeu_interblocage_e2e.rs`).
//!   Les appelantes d'enveloppe qui ne sont pas au registre sont tenues par
//!   [`les_appelantes_d_enveloppe_hors_registre_sont_ecrites`].
//!
//!   Les décomptes qui suivent sont des **relevés datés** : aucun n'est le
//!   total présent.
//!
//!   **Décompte : quarante-deux** à la Story 121-4 (le 2026-12-28, additionné et
//!   non recompté en entier : les quarante ci-dessous, plus l'archivage et la
//!   réactivation d'un compte).
//!   **Quarante** à la Story 82-3a (le 2026-12-05, additionné et non
//!   recompté en entier : les trente-neuf de la Story 88-1a, plus le lot des
//!   codes TVA par défaut).
//!   **Trente-neuf** à la Story 88-1a : les trente-sept ci-dessous,
//!   plus la pose et la levée d'un gel de compte.
//!   **Trente-sept**, recompté le 2026-11-26 à la fusion anticipée de
//!   `pr/39-wise-v2` dans `pr/46-rapports-groupes-v2`, additionné et non recompté en
//!   entier : les trente-six de `pr/39-wise-v2`, plus `accounts::apply_groups` (Story
//!   46-5a, trente-trois sur sa branche le 2026-11-22).
//!   Trente-six le 2026-11-25, à la fusion de `pr/40-stripe` dans
//!   `pr/39-wise-v2`, additionné et non recompté en entier : les trente-cinq de
//!   `pr/40-stripe`, plus `wise_imports::create` (Story 39-11b, trente-quatre de son
//!   côté le 2026-11-20).
//!   **Trente-cinq**, recompté le 2026-11-24 à la reprise de `main` dans
//!   epic/50, additionné et non recompté en entier : trente-quatre à la Story 48-12a
//!   (recompté le 2026-11-19), plus `paypal_imports::create` (Story 38-11c1, trente-trois
//!   le 2026-11-20) : trente-deux handlers
//!   `SansEcritureAuJournal` de `src/routes/` portent une enveloppe, plus
//!   `onboarding::seed_demo` et `onboarding::reset`, rejouées dans `kesh-seed`,
//!   plus `exchange_rates::fetch_rates`, rejouée dans
//!   `exchange_rates::recuperation`. *(Trente-deux le 2026-11-16 à la Story 37-2,
//!   avant les deux routes de la facture client ; vingt-huit à la Story 37-2 avant les
//!   routes des cours retenus ; vingt-sept le 2026-11-16 à la Story 37-1, avant
//!   la récupération des cours.)*
//!   *(Relevés antérieurs, datés : vingt-trois le 2026-11-05, revue de la
//!   0.17.3, #899 S2-A1 ; vingt-cinq dans la branche de la 34-7 le 2026-11-10 ;
//!   vingt-quatre à l'intégration de la 34-7 sur la 34-2, avant la 34-11a2 ;
//!   vingt-cinq le 2026-11-12, à l'intégration de la 0.17.6 ; vingt-six le
//!   2026-11-16, réglage multi-devises de la Story 37-1, avant
//!   `accounts::create_account`.)*
//! - **(vii)** — **angles morts assumés du volet (c bis)** (revue P1 de la
//!   15-5e2, L-3 = B-4 = A5). Le volet reconnaît un appel au **dernier
//!   segment** du chemin appelé (`retry_with`) dans un arbre `syn` ; il ne voit
//!   donc PAS : (a) un alias — `use kesh_db::retry::retry_with as r;` puis
//!   `r(…)` ; (b) un appel placé dans une macro — `syn` ne descend pas dans un
//!   `TokenStream` de macro : pour le volet (c), c'est un faux rouge, pour le
//!   (c bis) un **faux vert** ; (c) un appel hors de `src/routes/` (`lib.rs`,
//!   `middleware`, module d'aide), le seul répertoire qu'il balaie ; (d)
//!   l'exemption [`RETRY_WITH_AUTORISE`] désigne une fonction par son **seul
//!   nom** : une autre `fn post_accept`, dans un autre fichier de
//!   `src/routes/`, serait tolérée. La méthode qui fermerait (a) et (b) est le
//!   relevé lexical par jetons de la 15-11b (choix C78 : parcours du flux de
//!   jetons complet, macros comprises, de chaque `.rs` de production) ; elle
//!   n'est pas introduite ici.

#[path = "common/manuel.rs"]
mod manuel;

use std::collections::{BTreeMap, BTreeSet};

/// Statut d'examen d'une route mutante au regard du journal d'audit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    /// Une entrée d'audit est écrite sur son chemin — dans la route ou dans le
    /// repository, parfois plus bas.
    Traced,
    /// Non tracée, et c'est un **angle mort assumé** : la justification porte le
    /// numéro de l'issue qui le suit. *Une justification sans suivi est un
    /// abandon déguisé.*
    Exempt(&'static str),
    /// Route mutante qui ne mute rien — rien à auditer.
    NoMatter(&'static str),
}

use Status::{Exempt, NoMatter, Traced};

/// Story 33-7 (C-e334-11, C-e334-28) — le motif des gestes de session : une
/// décision, et non un manque suivi. `auth::refresh` écrit tout de même une entrée
/// sur le seul chemin du vol de jeton, ce que le motif dit.
const DECISION_GESTES_SESSION: &str = "décision de Guy du 2026-11-06 — les gestes de session ne se tracent pas, hors la révocation de masse d'un vol de jeton et hors la connexion marquée (décision de Guy du 2026-12-12)";

/// Les seuls handlers à qui [`DECISION_GESTES_SESSION`] tient lieu de motif.
/// `auth::login` en est sorti (story 2067a) : la connexion « rester connecté » est
/// tracée (`auth.remember_device_login`), `login` est donc `Traced`.
const HANDLERS_DECISION_GESTES_SESSION: [&str; 3] =
    ["auth::logout", "auth::refresh", "auth::activity"];

/// Statut de rejeu sur interblocage d'une route mutante (Story 15-5e1, AC1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rejeu {
    /// Écrit au journal et rejouée : son handler appelle une enveloppe
    /// (`retry_on_deadlock`, `retry_on_deadlock_with`, `retry_app_on_deadlock`
    /// — ou la primitive pour les seuls handlers de [`RETRY_WITH_AUTORISE`]) —
    /// contrôlé par le volet (c).
    ///
    /// Le statut transitoire `ARejouer` de la 15-5e1 a été retiré par la
    /// 15-5e2, qui a rejoué toutes les routes qu'il portait.
    Rejouee,
    /// N'écrit pas au journal (inventaire de l'AC1). Ne dit rien de la présence
    /// d'une enveloppe — cf. point (vi) du doc-comment du module.
    SansEcritureAuJournal,
    /// Écrit au journal et n'est pas rejouée, raison écrite.
    Exemptee(&'static str),
}

use Rejeu::{Exemptee, Rejouee, SansEcritureAuJournal};

/// Les routes mutantes de `crates/kesh-api/src/lib.rs`, par identité
/// `(verbe, module::handler)`.
#[rustfmt::skip]
const LIB_ROUTES: &[(&str, &str, Status, Rejeu)] = &[
    ("post", "users::create_user", Traced, SansEcritureAuJournal),
    ("put", "users::update_user", Traced, SansEcritureAuJournal),
    ("put", "users::disable_user", Traced, SansEcritureAuJournal),
    ("put", "users::reset_password", Traced, SansEcritureAuJournal),
    ("put", "company_invoice_settings::update_invoice_settings", Traced, SansEcritureAuJournal),
    ("post", "vat::create_vat_rate", Traced, SansEcritureAuJournal),
    ("put", "vat::update_vat_rate", Traced, SansEcritureAuJournal),
    ("delete", "vat::deactivate_vat_rate", Traced, SansEcritureAuJournal),
    // Story tva1-1a (#394) — les codes TVA : `vat_code.created`, `.updated`,
    // `.deleted`, et `vat_code.swiss_set_installed` quand l'installation ajoute
    // quelque chose (un second appel ne mute rien et n'écrit rien).
    ("post", "vat_codes::create_vat_code", Traced, SansEcritureAuJournal),
    ("post", "vat_codes::install_swiss_set", Traced, SansEcritureAuJournal),
    ("put", "vat_codes::update_vat_code", Traced, SansEcritureAuJournal),
    ("delete", "vat_codes::delete_vat_code", Traced, SansEcritureAuJournal),
    // Story 86-1b (Epic 86) — les activités TVA : `vat_activity.created`,
    // `.updated`, `.deleted` ; leurs taux nets : `vat_net_rate.set`, `.deleted` ;
    // la confirmation des codes d'activité : `vat_code.created` par code créé,
    // `vat_code.updated` par code de vente qui reçoit une équivalence.
    ("post", "vat_activities::create_vat_activity", Traced, SansEcritureAuJournal),
    ("put", "vat_activities::update_vat_activity", Traced, SansEcritureAuJournal),
    ("delete", "vat_activities::delete_vat_activity", Traced, SansEcritureAuJournal),
    ("post", "vat_activities::confirm_activity_codes", Traced, SansEcritureAuJournal),
    ("put", "vat_activities::put_net_rate", Traced, SansEcritureAuJournal),
    ("delete", "vat_activities::delete_net_rate", Traced, SansEcritureAuJournal),
    // Story tva1-3 — les réglages TVA : `vat_settings.changed`, une entrée par
    // mutation réelle (une simulation `dryRun` n'écrit rien).
    ("post", "vat_settings::create_registration", Traced, SansEcritureAuJournal),
    ("put", "vat_settings::update_registration", Traced, SansEcritureAuJournal),
    ("delete", "vat_settings::delete_registration", Traced, SansEcritureAuJournal),
    ("put", "vat_settings::put_year", Traced, SansEcritureAuJournal),
    ("delete", "vat_settings::delete_year", Traced, SansEcritureAuJournal),
    // Story 84-3a — les décomptes de TVA déposés : `vat_return.created`,
    // `vat_return.filed`, `vat_return.draft_deleted`, dans la transaction ;
    // aucune écriture au journal des écritures. Le dépôt est enveloppé de
    // `retry_app_on_deadlock` (opération `vat_returns::file`, point (vi)).
    ("post", "vat_returns::create_vat_return", Traced, SansEcritureAuJournal),
    ("post", "vat_returns::file_vat_return", Traced, SansEcritureAuJournal),
    ("delete", "vat_returns::delete_vat_return", Traced, SansEcritureAuJournal),
    // Story 84-4a — la réouverture (`vat_return.reopened`) et le brouillon
    // rectificatif (`vat_return.created`), dans la transaction ; aucune écriture
    // au journal des écritures ; enveloppées de `retry_app_on_deadlock`
    // (opérations `vat_returns::reopen`, `vat_returns::create_correction`,
    // point (vi)).
    ("post", "vat_returns::reopen_vat_return", Traced, SansEcritureAuJournal),
    ("post", "vat_returns::create_vat_return_correction", Traced, SansEcritureAuJournal),
    // Story 84-6a — une pièce jointe à un décompte déposé
    // (`vat_return.document_added`), dans la transaction ; aucune écriture au
    // journal des écritures ; enveloppée de `retry_app_on_deadlock` (opération
    // `vat_return_documents::add`, point (vi)).
    ("post", "vat_return_documents::post_document", Traced, SansEcritureAuJournal),
    // Story 41-4a (#235) — une pièce jointe à une écriture, rattachée ou effacée
    // (`journal_entry.document_added`, `.document_attached`, `.document_deleted`),
    // dans la transaction ; l'écriture est verrouillée, jamais modifiée ;
    // enveloppées de `retry_app_on_deadlock` (opérations
    // `journal_entry_documents::add`, `::attach` et `::delete`, point (vi)).
    ("post", "journal_entry_documents::post_document", Traced, SansEcritureAuJournal),
    ("post", "journal_entry_documents::attach_document", Traced, SansEcritureAuJournal),
    ("delete", "journal_entry_documents::delete_document", Traced, SansEcritureAuJournal),
    // Story tva4b-3 — la référence RF et le montant à payer d'un décompte déposé
    // (`vat_return.payment_set`), dans la transaction ; aucune écriture au
    // journal des écritures ; enveloppée de `retry_app_on_deadlock` (opération
    // `vat_returns::set_payment`, point (vi)).
    ("put", "vat_returns::set_vat_return_payment", Traced, SansEcritureAuJournal),
    // Story tva4b-1 — la comptabilisation d'un décompte déposé (écriture de
    // décompte, `journal_entry.created` et `vat_return.settled`) et son
    // annulation (contre-passation, `journal_entry.reversed` et
    // `vat_return.settlement_cancelled`), dans la transaction ; enveloppées de
    // `retry_app_on_deadlock` (opérations `vat_returns::settle`,
    // `vat_returns::cancel_settlement`).
    ("post", "vat_returns::settle_vat_return", Traced, Rejouee),
    // Story 87-3a — la confirmation de la transition convenu ↔ reçu (une
    // écriture par pièce, `journal_entry.created`, puis `vat_transition.posted`),
    // dans la transaction ; enveloppée de `retry_app_on_deadlock` (opération
    // `vat_transitions::post`).
    ("post", "vat_mode_transitions::post_vat_transition", Traced, Rejouee),
    ("delete", "vat_returns::cancel_vat_return_settlement", Traced, Rejouee),
    // Story 87-5a — les acomptes du décompte annuel (`vat_instalment.created`,
    // `.updated`, `.deleted`), dans la transaction ; aucune écriture au journal ;
    // enveloppées de `retry_app_on_deadlock` (opérations
    // `vat_instalments::create`, `::update`, `::delete`, point (vi)) : elles
    // prennent la sentinelle de la société puis la ligne (rang 4 bis).
    ("post", "vat_instalments::create_vat_instalment", Traced, SansEcritureAuJournal),
    ("put", "vat_instalments::update_vat_instalment", Traced, SansEcritureAuJournal),
    ("delete", "vat_instalments::delete_vat_instalment", Traced, SansEcritureAuJournal),
    ("put", "company_dunning_settings::update_dunning_settings", Traced, SansEcritureAuJournal),
    ("post", "dunning_levels::create_dunning_level", Traced, SansEcritureAuJournal),
    ("put", "dunning_levels::update_dunning_level", Traced, SansEcritureAuJournal),
    ("delete", "dunning_levels::delete_dunning_level", Traced, SansEcritureAuJournal),
    ("delete", "invoices::delete_invoice", Traced, SansEcritureAuJournal),
    ("post", "dunning_reminders::cancel_reminder", Traced, SansEcritureAuJournal),
    ("post", "admin::full_import", Traced, Exemptee("restauration d'instance : geste d'administration exclusif des autres imports seulement (pas des écrivains : angle mort assumé de la restauration en vol, Story 15-12b), hors exploitation — un 1213 annule sa transaction unique et la relance manuelle est sûre")),
    // Story 31-1c (#503) — sauvegarde automatique : le réglage
    // (`admin.backup_schedule_updated`, dans la transaction du dépôt) et
    // « Sauvegarder maintenant » (`admin.backup_run`, best-effort).
    ("put", "backup_schedule::update_backup_schedule", Traced, SansEcritureAuJournal),
    ("post", "backup_schedule::run_backup_now", Traced, SansEcritureAuJournal),
    // Story 66-1a (#1771) — l'e-mail d'essai (`admin.email_test`) : audit non bloquant,
    // hors transaction métier, aucun interblocage à rejouer ; même classement que
    // `backup_schedule::run_backup_now`.
    ("post", "email_test::send_test_email", Traced, SansEcritureAuJournal),
    // Story v0172-session (0.17.3, CR #891) — la durée d'inactivité de la
    // session (`admin.session_settings_updated`, dans la transaction du dépôt).
    ("put", "session_settings::update_session_settings", Traced, SansEcritureAuJournal),
    // Story 32-5c (refs #723) — les clés du serveur MCP (`mcp_key.created`,
    // `.revoked`, `.send_validation_changed`) et ses réglages
    // (`mcp_server_settings.updated`), chacune dans la transaction de son
    // écriture. Aucune n'écrit au journal comptable ; chacune est une
    // transaction courte sur une seule table métier, sans verrou nommé.
    ("post", "mcp_keys::create_mcp_key", Traced, SansEcritureAuJournal),
    ("delete", "mcp_keys::revoke_mcp_key", Traced, SansEcritureAuJournal),
    ("put", "mcp_keys::set_mcp_key_send_validation", Traced, SansEcritureAuJournal),
    ("put", "mcp_server_settings::update_mcp_server_settings", Traced, SansEcritureAuJournal),
    // Story 32-8b (refs #723) — la décision d'un envoi du serveur MCP
    // (`mcp_send.approved` / `.refused`), dans la transaction de la décision.
    // Elle n'écrit pas au journal comptable.
    ("post", "mcp_envois::decider_envoi", Traced, SansEcritureAuJournal),
    // Story 32-10a-iii (refs #723) — les prompts du serveur MCP : prompt neuf
    // (`mcp_prompt.created`), version d'administrateur (`.version_created`),
    // approbation et refus d'une proposition (`.version_approved`,
    // `.version_refused`), retour au standard (`.standard_restored`) — chacune
    // dans la transaction de son écriture, verrou de société d'abord. Aucune
    // n'écrit au journal comptable.
    ("post", "mcp_prompts::creer_prompt", Traced, SansEcritureAuJournal),
    ("post", "mcp_prompts::ajouter_version", Traced, SansEcritureAuJournal),
    ("post", "mcp_prompts::approuver_version", Traced, SansEcritureAuJournal),
    ("post", "mcp_prompts::refuser_version", Traced, SansEcritureAuJournal),
    ("post", "mcp_prompts::revenir_au_standard", Traced, SansEcritureAuJournal),
    // Story 32-6a (refs #723) — l'endpoint `/mcp`, monté par `route_service`
    // (toute méthode, dont `POST`). Ses outils ne lisent qu'en lecture seule ;
    // il écrit la dernière utilisation de la clé et, depuis la 32-6b, l'entrée
    // `mcp.tool_called` de chaque appel d'outil (`serveur_mcp::journaliser_appel`,
    // fail closed). Le rejeu parle du journal comptable : `/mcp` n'y écrit rien.
    ("route_service", "mcp::recevoir", Traced, SansEcritureAuJournal),
    ("put", "email_templates::update_email_template", Traced, SansEcritureAuJournal),
    ("delete", "email_templates::restore_email_template_default", Traced, SansEcritureAuJournal),
    ("put", "companies::update_company_email", Traced, SansEcritureAuJournal),
    ("put", "companies::update_company_contact_details", Traced, SansEcritureAuJournal),
    ("put", "companies::update_company_address", Traced, SansEcritureAuJournal),
    ("put", "companies::update_currency_settings", Traced, SansEcritureAuJournal),
    // Story 80-6, lot B : la case « Gérer des loyers et des baux », tracée par
    // `company.updated`. Rejouée (enveloppe `DbError`), liste (vi).
    ("put", "companies::update_leases_settings", Traced, SansEcritureAuJournal),
    ("put", "companies::update_company_name", Traced, SansEcritureAuJournal),
    ("put", "companies::update_company_ide", Traced, SansEcritureAuJournal),
    ("post", "fiscal_years::reopen_fiscal_year", Traced, SansEcritureAuJournal),
    ("post", "companies::unlock_company_books", Traced, SansEcritureAuJournal),
    ("post", "onboarding::reset", Traced, SansEcritureAuJournal),
    ("post", "accounts::create_account", Traced, SansEcritureAuJournal),
    // Story 46-5a : créer des groupes et y ranger des comptes, tout ou rien —
    // `account.created` par groupe créé et `account.updated` par compte déplacé,
    // écrites par `create_in_tx` et `update_in_tx` ; aucune écriture comptable.
    ("post", "accounts::apply_groups", Traced, SansEcritureAuJournal),
    // Story 82-3a : poser en lot les codes TVA par défaut acceptés —
    // `account.updated` par compte modifié, écrite par `update_in_tx` ; un
    // élément refusé n'écrit rien (point de sauvegarde) ; aucune écriture
    // comptable. Rejouée (enveloppe `AppError`), liste (vi).
    ("post", "accounts::apply_vat_defaults", Traced, SansEcritureAuJournal),
    ("put", "accounts::update_account", Traced, SansEcritureAuJournal),
    ("put", "accounts::archive_account", Traced, SansEcritureAuJournal),
    ("put", "accounts::reactivate_account", Traced, SansEcritureAuJournal),
    // Story 88-1a : la pose et la levée d'un gel de compte — `account.frozen`
    // et `account.unfrozen`, écrites par `accounts::freeze` et `unfreeze` ;
    // aucune écriture comptable ; rejouées sur interblocage (point (vi)).
    ("post", "accounts::freeze_account", Traced, SansEcritureAuJournal),
    ("post", "accounts::unfreeze_account", Traced, SansEcritureAuJournal),
    ("post", "journal_entries::create_journal_entry", Traced, Rejouee),
    // Story 82-1a (#396) : l'assistant de TVA propose les lignes d'une écriture,
    // dans une transaction de lecture terminée par `rollback` — aucune ligne,
    // aucune trace, pas même la ligne de réglages de facturation (C-82-1a-11).
    ("post", "journal_entries::vat_assistant", NoMatter("calcule une proposition de lignes sans persistance — aucune mutation"), SansEcritureAuJournal),
    // Story 37-3b (AC-2 bis) : la conversion entre devises — deux écritures dans une
    // transaction, `journal_entry.created` ×2 par `create_in_tx` ; enveloppe
    // `retry_app_on_deadlock`.
    ("post", "journal_entries::create_conversion", Traced, Rejouee),
    // Story 15-8a (#532) : l'audit `journal_entry.updated` vient de `journal_entries::update`.
    // Rejouée par la 15-8a (C-15-8-19), nommée à l'intégration de la 15-5e1 ; enveloppe
    // `DbError` depuis la 15-5e2.
    ("put", "journal_entries::update_journal_entry", Traced, Rejouee),
    // Story 15-8b (#532) : l'audit `journal_entry.deleted` vient de `journal_entries::delete_in_tx`.
    // Rejouée par la 15-8b (par uniformité avec le `PUT`), nommée à son intégration ; enveloppe
    // `DbError` depuis la 15-5e2 ; cycle connu avec l'acte 1 du lettrage depuis la Story 15-1a-ii.
    ("delete", "journal_entries::delete_journal_entry", Traced, Rejouee),
    ("post", "companies::lock_company_books", Traced, SansEcritureAuJournal),
    ("post", "journal_entries::reverse_journal_entry", Traced, Rejouee),
    // Story 82-2a — le geste « attributs de ligne » : l'audit
    // `journal_entry.line_attributes_changed` vient de `line_attributes::apply_in_tx`,
    // dans la transaction ; rejoué par l'enveloppe `DbError`
    // (`retry_on_deadlock("journal_entries::patch_line_attributes", …)`) : la
    // sentinelle de société précède l'écriture, ordre inverse du `PUT` et de la
    // contre-passation (cycle borné par le rejeu, la `version` le rend sûr).
    ("patch", "journal_entries::patch_line_attributes", Traced, Rejouee),
    // Story 82-3b — le recodage des lignes sans code TVA, par lots : une entrée
    // `journal_entry.line_attributes_changed` par écriture recodée, écrite par
    // `line_attributes::apply_in_tx` (aucune action neuve, C-82-3b-7) ; un élément
    // refusé n'écrit rien (point de sauvegarde). Rejouée par l'enveloppe `AppError`
    // (`retry_app_on_deadlock("vat_recoding::apply", …)`, dans le corps du handler) :
    // un interblocage remonte avant tout retour au point de sauvegarde et le lot est
    // rejoué en entier ; preuve dynamique `interblocage_rejoue`, `vat_recoding_e2e.rs`.
    // La lecture (`GET /vat-recoding/lines`) n'entre pas au registre (non mutante).
    ("post", "vat_recoding::apply_recoding", Traced, Rejouee),
    // Story 82-4a — l'appariement des lignes de TVA, par lots : même boucle, même
    // trace (une entrée `journal_entry.line_attributes_changed` par écriture
    // appariée, par `line_attributes::apply_in_tx`, aucune action neuve,
    // C-82-4a-7) ; rejouée dans le corps du handler
    // (`retry_app_on_deadlock("vat_recoding::apply_pairings", …)`) ; preuve
    // dynamique `interblocage_rejoue`, `vat_pairing_e2e.rs`. La lecture
    // (`GET /vat-recoding/pairings`) n'entre pas au registre (non mutante).
    ("post", "vat_recoding::apply_pairings", Traced, Rejouee),
    // Story 29-1b (#232) : la contre-passation au début de l'exercice suivant. Même
    // fonction interne que `/reverse` (audit `journal_entry.reversed`), mêmes
    // verrous, donc rejouée comme elle.
    (
        "post",
        "journal_entries::reverse_journal_entry_at_next_fiscal_year_start",
        Traced,
        Rejouee,
    ),
    // Story 15-1a-i (#518) : le lettrage manuel. L'audit `lettering.created` /
    // `lettering.removed` vient de la primitive unique (`letterings::create_group_in_tx`,
    // `dissolve_group_in_tx`). Rejouées (enveloppe `DbError`) : la séquence de verrous
    // de la primitive forme des cycles résiduels nommés (R7 de la fiche).
    ("post", "letterings::create_lettering", Traced, Rejouee),
    ("delete", "letterings::delete_lettering", Traced, Rejouee),
    ("post", "opening_balances::generate_opening_balances", Traced, Rejouee),
    // Story 25-7 (#445) : l'audit vient de `create_in_tx` (`journal_entry.created`).
    ("post", "opening_balances::complete_opening_balances", Traced, Rejouee),
    ("post", "contacts::create_contact", Traced, SansEcritureAuJournal),
    ("put", "contacts::update_contact", Traced, SansEcritureAuJournal),
    ("put", "contacts::archive_contact", Traced, SansEcritureAuJournal),
    ("put", "contacts::reactivate_contact", Traced, SansEcritureAuJournal),
    ("post", "contact_persons::create_person", Traced, SansEcritureAuJournal),
    ("put", "contact_persons::update_person", Traced, SansEcritureAuJournal),
    ("delete", "contact_persons::delete_person", Traced, SansEcritureAuJournal),
    ("post", "products::create_product", Traced, SansEcritureAuJournal),
    ("put", "products::update_product", Traced, SansEcritureAuJournal),
    ("put", "products::archive_product", Traced, SansEcritureAuJournal),
    // Story 80-1a (#223) : la fiche de bail, tracée par `lease.*`, sans écriture ;
    // point (vi) (Story 80-4b).
    ("post", "leases::create_lease", Traced, SansEcritureAuJournal),
    ("put", "leases::update_lease", Traced, SansEcritureAuJournal),
    ("put", "leases::archive_lease", Traced, SansEcritureAuJournal),
    ("put", "leases::reactivate_lease", Traced, SansEcritureAuJournal),
    // Story 80-5a (#223) : le lot des factures de loyer ; chaque brouillon porte son
    // `invoice.created`, sans écriture au journal ; point (vi).
    (
        "post",
        "lease_invoices::prepare_rent_invoices",
        Traced,
        SansEcritureAuJournal,
    ),
    // Story 80-5a-bis (#223) : la validation des loyers d'un mois ; chaque facture porte
    // son `invoice.validated` et son écriture, sous la même enveloppe que la validation
    // d'une facture seule.
    (
        "post",
        "lease_invoices::validate_rent_invoices",
        Traced,
        Rejouee,
    ),
    // Story 80-4a (#223) : les immeubles (`building.*`) et leurs objets
    // (`building_unit.*`), sans écriture ; point (vi) pour les trois rejouées.
    ("post", "buildings::create_building", Traced, SansEcritureAuJournal),
    ("put", "buildings::update_building", Traced, SansEcritureAuJournal),
    ("put", "buildings::archive_building", Traced, SansEcritureAuJournal),
    ("put", "buildings::reactivate_building", Traced, SansEcritureAuJournal),
    ("delete", "buildings::delete_building", Traced, SansEcritureAuJournal),
    ("post", "buildings::create_unit", Traced, SansEcritureAuJournal),
    ("put", "buildings::update_unit", Traced, SansEcritureAuJournal),
    ("put", "buildings::archive_unit", Traced, SansEcritureAuJournal),
    ("put", "buildings::reactivate_unit", Traced, SansEcritureAuJournal),
    ("delete", "buildings::delete_unit", Traced, SansEcritureAuJournal),
    // Story 70-1a (#1832) — ajout et retrait d'un prix daté
    // (`product.price_added`, `product.price_removed`).
    ("post", "products::add_product_price", Traced, SansEcritureAuJournal),
    ("delete", "products::remove_product_price", Traced, SansEcritureAuJournal),
    // Story 70-1b-4 (#1832) — remplacement du prix daté d'aujourd'hui
    // (`product.price_replaced`).
    ("put", "products::replace_product_price", Traced, SansEcritureAuJournal),
    ("post", "invoices::create_invoice", Traced, SansEcritureAuJournal),
    ("put", "invoices::update_invoice", Traced, SansEcritureAuJournal),
    ("post", "credit_notes::create_credit_note", Traced, Rejouee),
    // Story v017-4a (#849) — la création n'écrit plus au journal (un brouillon) :
    // reclassée `SansEcritureAuJournal`, rejouée quand même (point (vi),
    // C-v017-4-37). Le `PUT` et le `DELETE` d'un brouillon n'écrivent pas au
    // journal, rejoués (point (vi)) ; la validation et la dévalidation écrivent
    // au journal (passent ou suppriment l'écriture d'achat) : `Rejouee`.
    ("post", "supplier_invoices::create_supplier_invoice", Traced, SansEcritureAuJournal),
    ("put", "supplier_invoices::update_supplier_invoice", Traced, SansEcritureAuJournal),
    ("delete", "supplier_invoices::delete_supplier_invoice", Traced, SansEcritureAuJournal),
    ("post", "supplier_invoices::validate_supplier_invoice", Traced, Rejouee),
    ("post", "supplier_invoices::unvalidate_supplier_invoice", Traced, Rejouee),
    ("post", "supplier_invoices::pay_supplier_invoice", Traced, Rejouee),
    ("post", "supplier_invoices::cancel_supplier_invoice", Traced, Rejouee),
    ("post", "supplier_invoices::scan_qr_supplier_invoice", NoMatter("parsing pur du payload SPC, aucun accès base"), SansEcritureAuJournal),
    ("post", "imported_supplier_invoices::post_inbox_import", Traced, SansEcritureAuJournal),
    // Story v017-4a (#849) — la complétion crée un brouillon, sans écriture :
    // reclassée `SansEcritureAuJournal`, gardée rejouée (point (vi)).
    ("post", "imported_supplier_invoices::complete_import", Traced, SansEcritureAuJournal),
    ("post", "imported_supplier_invoices::discard_import", Traced, SansEcritureAuJournal),
    // Story 30-2c (#685, AC19, AC24) — joindre un document à une facture,
    // le détacher (audits `imported_supplier_invoice.attached` / `.detached`,
    // dans la transaction ; rejouées, sans écriture au journal — point (vi)).
    ("post", "imported_supplier_invoices::attach_source_document", Traced, SansEcritureAuJournal),
    ("delete", "imported_supplier_invoices::detach_source_document", Traced, SansEcritureAuJournal),
    ("post", "payment_batches::create_payment_batch", Traced, SansEcritureAuJournal),
    ("post", "payment_batches::confirm_payment_batch", Traced, Rejouee),
    ("post", "payment_batches::cancel_payment_batch", Traced, SansEcritureAuJournal),
    // Story 89-1 (#1873, #1913) — libérer une facture d'un lot
    // (`payment_batch.item_released`), annuler un lot téléchargé
    // (`payment_batch.cancelled`), dans la transaction de
    // `payment_batches::release_items` ; aucune écriture comptable ; rejouées
    // sur interblocage (point (vi)).
    ("post", "payment_batches::release_payment_batch_item", Traced, SansEcritureAuJournal),
    ("post", "payment_batches::cancel_payment_batch_declared", Traced, SansEcritureAuJournal),
    ("post", "invoices::validate_invoice_handler", Traced, Rejouee),
    ("post", "invoices::unvalidate_invoice_handler", Traced, Rejouee),
    // Story 25-6-b (#387) — refiger le PDF d'une facture (audit
    // `invoice.pdf_refrozen`, dans la transaction de `invoices::refreeze_pdf`).
    //
    // ⚠️ ANGLE MORT ASSUMÉ : `GET /api/v1/invoices/{id}/pdf`
    // (`invoice_pdf::get_invoice_pdf`) ÉCRIT désormais — le premier rendu fige
    // le document et trace `invoice.pdf_frozen` —, et `HEAD` aussi, axum le
    // servant par le handler `get` ; `?freeze=false` n'écrit rien. Ce registre ne balaie que les méthodes
    // d'écriture : cette route mutante lui échappe. Son audit est tenu par
    // `invoices::freeze_pdf`, qui ne pose rien sans sa trace.
    // Story 80-5b (#223) — de même `GET /api/v1/leases/invoices/pdf/contents`
    // (`lease_invoices_pdf::get_month_pdf_contents`) et `GET /api/v1/leases/invoices/pdf`
    // (`lease_invoices_pdf::get_month_pdf`), par le même chemin : une trace par
    // facture figée.
    ("post", "invoice_pdf::refreeze_invoice_pdf", Traced, SansEcritureAuJournal),
    // Story 115-1 (#1609) — le PDF d'origine d'une facture
    // (`invoice.original_pdf_attached`, dans la transaction ; rejouée, point (vi)).
    ("put", "invoice_original_pdf::put_original_pdf", Traced, SansEcritureAuJournal),
    ("post", "invoices::settle_invoice_handler", Traced, Rejouee),
    ("post", "invoices::write_off_invoice_handler", Traced, Rejouee),
    // Story 36-16a (#1167) — `invoice.project_reassigned`, dans la transaction,
    // et (Story 110-3) une `journal_entry.project_reassigned` par écriture
    // modifiée, avant elle ; réécrit les lignes et les versions des écritures de la facture.
    ("post", "invoices::reassign_project_handler", Traced, Rejouee),
    ("post", "invoices::cancel_invoice_settlement_handler", Traced, Rejouee),
    ("post", "supplier_invoices::cancel_supplier_invoice_settlement", Traced, Rejouee),
    ("put", "dunning_reminders::pause_dunning", Traced, SansEcritureAuJournal),
    ("put", "dunning_reminders::resume_dunning", Traced, SansEcritureAuJournal),
    ("post", "dunning_reminders::record_manual_reminder", Traced, SansEcritureAuJournal),
    ("post", "invoice_email::send_reminder", Traced, SansEcritureAuJournal),
    ("post", "invoice_email::send_reminder_batch", Traced, SansEcritureAuJournal),
    ("post", "invoice_email::send_invoice_email", Traced, SansEcritureAuJournal),
    ("post", "fiscal_years::create_fiscal_year", Traced, SansEcritureAuJournal),
    ("put", "fiscal_years::update_fiscal_year", Traced, SansEcritureAuJournal),
    ("post", "fiscal_years::close_fiscal_year", Traced, SansEcritureAuJournal),
    // Story 37-2 (AC-5) — récupérer les cours d'un mois ou d'un jour
    // (`exchange_rates.fetched`, entité `installation`, dans la transaction des
    // cours) ; rejouée dans `exchange_rates::recuperation` (point (vi)).
    ("post", "exchange_rates::fetch_rates", Traced, SansEcritureAuJournal),
    // Story 37-2 (AC-5) — cours retenus par la société : saisie
    // (`exchange_rate.created` / `.updated`), ↑ (`exchange_rate.reset`),
    // acquittement des corrections (`exchange_rates.corrections_acknowledged`) ;
    // genres d'un exercice (`fiscal_year.rate_kinds_updated`). Aucune n'écrit
    // au journal comptable ; toutes rejouées (point (vi)).
    ("put", "exchange_rates::put_rate", Traced, SansEcritureAuJournal),
    ("post", "exchange_rates::reset_rate", Traced, SansEcritureAuJournal),
    ("post", "exchange_rates::acknowledge_notices", Traced, SansEcritureAuJournal),
    ("put", "fiscal_years::update_rate_kinds", Traced, SansEcritureAuJournal),
    // Story 37-5 (AC-2) — réévaluation de fin d'exercice : l'aperçu calcule sans
    // rien écrire ; la passation écrit une écriture par compte réévalué
    // (`journal_entry.created`) et `fx_revaluation.posted` (entité
    // `fiscal_year`), dans une transaction rejouée par le handler
    // (`retry_on_deadlock("fx_revaluation::post", …)`).
    ("post", "fx_revaluation::preview_revaluation", NoMatter("calcule sans persistance — aucune mutation"), SansEcritureAuJournal),
    ("post", "fx_revaluation::post_revaluation", Traced, Rejouee),
    ("post", "bank_imports::preview", NoMatter("parse et valide sans persistance — aucune mutation"), SansEcritureAuJournal),
    ("post", "bank_imports::create", Traced, SansEcritureAuJournal),
    ("delete", "bank_imports::delete", Traced, SansEcritureAuJournal),
    // Story v016-2a (#816) — saisir un relevé à la main.
    ("post", "bank_statements_manual::preview", NoMatter("analyse et contrôle un relevé saisi, sans persistance — aucune mutation"), SansEcritureAuJournal),
    ("post", "bank_statements_manual::create", Traced, SansEcritureAuJournal),
    // Story 38-11b (Epic 38) — l'import du CSV PayPal d'un compte PayPal,
    // ventilé par devise : `bank_import.created` par devise et
    // `paypal_import.created`, dans sa transaction ; aucune écriture au journal.
    ("post", "paypal_imports::create", Traced, SansEcritureAuJournal),
    // Story 39-11b (Epic 39) — l'import des relevés CSV d'un compte Wise, un
    // fichier par devise : `bank_import.created` par fichier et
    // `wise_import.created`, dans sa transaction ; aucune écriture au journal.
    ("post", "wise_imports::create", Traced, SansEcritureAuJournal),
    // Story 40-7b (Epic 40) — l'import du rapport Stripe d'un compte Stripe,
    // ventilé par devise, par le même cœur que l'import PayPal :
    // `bank_import.created` par devise et `stripe_import.created`, dans sa
    // transaction ; aucune écriture au journal (la revue et l'acceptation sont
    // d'autres routes, 40-7c).
    ("post", "stripe_imports::create", Traced, SansEcritureAuJournal),
    // Story 38-12a (Epic 38, phase 2) — le téléchargement par l'API PayPal :
    // la tâche écrit `bank_import.created` par devise et
    // `paypal_download.created`, dans la transaction de l'import ; aucune
    // écriture au journal.
    ("post", "paypal_downloads::create", Traced, SansEcritureAuJournal),
    // Story 40-8b (Epic 40, phase 2) — le téléchargement par l'API Stripe,
    // même forme : `bank_import.created` par devise et
    // `stripe_download.created`, dans la transaction de l'import ; aucune
    // écriture au journal.
    ("post", "stripe_downloads::create", Traced, SansEcritureAuJournal),
    // Story 38-11c2 (Epic 38) — l'acceptation des propositions de la revue
    // PayPal, par le moteur commun des prestataires (`provider_accept`) :
    // écritures au journal (`journal_entry.created`), rattachements
    // (`reconciliation.entry_linked`), `reconciliation_rule.applied` et
    // `provider.proposal_accepted` par proposition. Rejouée par l'enveloppe
    // `retry_app_on_deadlock` (opération `paypal::accept`), jamais
    // `retry_with` : le handler ne s'appelle pas `post_accept`.
    ("post", "paypal::accept_proposals", Traced, Rejouee),
    // Story 39-11c (Epic 39) — l'acceptation des propositions de la revue
    // Wise, par le même moteur : écritures au journal (`journal_entry.created`,
    // dont l'écriture groupée d'un paiement par carte converti),
    // rattachements, `reconciliation_rule.applied` et
    // `provider.proposal_accepted` par proposition. Rejouée par l'enveloppe
    // `retry_app_on_deadlock` (opération `wise::accept`), jamais
    // `retry_with` : le handler ne s'appelle pas `post_accept`.
    ("post", "wise::accept_proposals", Traced, Rejouee),
    // Story 40-7c (Epic 40) — l'acceptation des propositions de la revue
    // Stripe (`link_entry`, `fee`, `payout`), par le même moteur : mêmes
    // traces, `provider.proposal_accepted` par proposition. Rejouée par
    // `retry_app_on_deadlock` (opération `stripe::accept`), jamais
    // `retry_with` : le handler ne s'appelle pas `post_accept`.
    ("post", "stripe::accept_proposals", Traced, Rejouee),
    ("post", "bank_profiles::create", Traced, SansEcritureAuJournal),
    ("put", "bank_profiles::update", Traced, SansEcritureAuJournal),
    ("delete", "bank_profiles::delete", Traced, SansEcritureAuJournal),
    ("post", "reconciliation::post_accept", Traced, Rejouee),
    ("post", "reconciliation::post_reject", Traced, SansEcritureAuJournal),
    ("post", "reconciliation::post_manual", Traced, Rejouee),
    ("post", "reconciliation::post_split", Traced, Rejouee),
    // Story 25-3-b (#418) — `reconciliation.cancelled`.
    ("post", "reconciliation::post_cancel_reconciliation", Traced, Rejouee),
    // Story 28-5a (#526) — `reconciliation.unrejected`.
    ("post", "reconciliation::post_unreject_transaction", Traced, SansEcritureAuJournal),
    // Story 29-8 (#670) — `reconciliation.linked` ; rejouée (point (vi)).
    ("post", "reconciliation::post_link_transaction", Traced, SansEcritureAuJournal),
    // Story v017-3a (#671) — `reconciliation.entry_linked` ; rejouée (point (vi)).
    ("post", "reconciliation::post_link_entry", Traced, SansEcritureAuJournal),
    // Story 29-4a (#651), revue de code P1 (E-1) — la création, le `PUT` et
    // l'archivage : rejoués, victimes possibles du cycle avec un import ou un
    // lot qui tient le compte et attend la sentinelle (point (vi)).
    // Story 34-2 (#533) : la création écrit au journal quand elle porte un
    // solde d'ouverture (`journal_entry.created` ; `bank_account.created`
    // nomme l'écriture) — reclassée `Rejouee` (elle l'était déjà, point (vi)).
    ("post", "bank_accounts::create_bank_account", Traced, Rejouee),
    // Story 34-2 (#533) — saisir le solde d'ouverture d'un compte existant :
    // écrit au journal (`journal_entry.created`), rejouée.
    ("post", "bank_accounts::enter_opening_balance", Traced, Rejouee),
    // Story 29-4a (#651) — le lien du compte : rejoué, victime possible d'un
    // cycle par la file d'attente de la ligne du compte (point (vi)).
    ("patch", "bank_accounts::patch_bank_account_journal_link", Traced, SansEcritureAuJournal),
    ("put", "bank_accounts::update_bank_account", Traced, SansEcritureAuJournal),
    ("delete", "bank_accounts::archive_bank_account", Traced, SansEcritureAuJournal),
    // Story 28-4a (#642) — clore et rouvrir un compte bancaire. Story 29-4a
    // (#651) : rejouées, chacune victime possible d'un cycle par la file
    // d'attente de la ligne du compte (point (vi)).
    ("post", "bank_accounts::close_bank_account", Traced, SansEcritureAuJournal),
    ("post", "bank_accounts::reopen_bank_account", Traced, SansEcritureAuJournal),
    ("post", "reconciliation_rules::post_create", Traced, SansEcritureAuJournal),
    ("patch", "reconciliation_rules::patch", Traced, SansEcritureAuJournal),
    ("delete", "reconciliation_rules::delete", Traced, SansEcritureAuJournal),
    ("post", "api_keys::create", Traced, SansEcritureAuJournal),
    ("delete", "api_keys::revoke", Traced, SansEcritureAuJournal),
    ("post", "projects::create_project", Traced, SansEcritureAuJournal),
    ("put", "projects::update_project", Traced, SansEcritureAuJournal),
    ("post", "projects::archive_project", Traced, SansEcritureAuJournal),
    ("post", "projects::unarchive_project", Traced, SansEcritureAuJournal),
    ("put", "auth::change_password", Traced, SansEcritureAuJournal),
    // Story v0172-session (0.17.3, #876) — le battement d'activité n'écrit que
    // l'échéance d'une session (`refresh_tokens.expires_at`), comme le
    // renouvellement : exempté avec lui, statut de rejeu des routes d'auth.
    ("post", "auth::activity", Exempt(DECISION_GESTES_SESSION), SansEcritureAuJournal),
    ("put", "profile::set_mode", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_language", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_mode", Traced, SansEcritureAuJournal),
    ("post", "onboarding::seed_demo", Traced, SansEcritureAuJournal),
    ("post", "onboarding::start_production", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_org_type", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_accounting_language", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_coordinates", Traced, SansEcritureAuJournal),
    ("post", "onboarding::set_bank_account", Traced, SansEcritureAuJournal),
    ("post", "onboarding::skip_bank", Traced, SansEcritureAuJournal),
    ("post", "onboarding::finalize", Traced, SansEcritureAuJournal),
    // Story 2067a (refs #2067) : la connexion « rester connecté » s'inscrit
    // (`auth.remember_device_login`, au mieux) ; la connexion ordinaire, non. Le statut
    // de rejeu ne change pas : il qualifie le journal comptable.
    ("post", "auth::login", Traced, SansEcritureAuJournal),
    ("post", "auth::logout", Exempt(DECISION_GESTES_SESSION), SansEcritureAuJournal),
    ("post", "auth::refresh", Exempt(DECISION_GESTES_SESSION), SansEcritureAuJournal),
    ("post", "setup::create_admin", Traced, SansEcritureAuJournal),
    ("post", "auth::forgot_password", Traced, SansEcritureAuJournal),
    ("post", "auth::reset_password", Traced, SansEcritureAuJournal),];

/// Les routes mutantes de `crates/kesh-api/src/routes/test_endpoints.rs`,
/// montées par le `nest("/api/v1/_test", …)` de `lib.rs` et conditionnées au
/// mode test.
#[rustfmt::skip]
const TEST_ENDPOINT_ROUTES: &[(&str, &str, Status, Rejeu)] = &[
    ("post", "/seed", Exempt("chemin de test, jamais monté en production — efface delibérément la base"), Exemptee("mode test, jamais monté en production")),
    ("post", "/reset", Exempt("chemin de test, jamais monté en production"), Exemptee("mode test, jamais monté en production")),
    ("post", "/password-reset-token", Exempt("chemin de test, jamais monté en production"), SansEcritureAuJournal),
    // Story 37-2 (AC-3) — pilotage de la source factice des cours : n'écrit
    // ni au journal comptable ni au journal d'audit.
    ("post", "/exchange-rates/source", Exempt("chemin de test, jamais monté en production"), SansEcritureAuJournal),
    // Story 90-3 (#1876) — forge l'état d'avant la 90-3 (frais sans compte) : n'écrit ni au
    // journal comptable ni au journal d'audit.
    ("post", "/fee-account/clear", Exempt("chemin de test, jamais monté en production"), SansEcritureAuJournal),
];

/// Extrait les routes mutantes d'un source par leur identité, **avec le nombre
/// d'occurrences de chacune**.
///
/// ⛔ **Le compte n'est pas décoratif** : deux routes différentes peuvent
/// partager le même couple `(verbe, handler)` — un alias. L'ensemble extrait
/// serait alors identique à celui d'avant l'ajout, et le diff resterait **vert
/// sur une route mutante que personne n'a examinée**. C'est le faux vert que
/// l'AC 11 nommait, et il a été vérifié empiriquement en passe 1 de revue.
///
/// Story 32-6a (AC-a6, refs #723) — **lignes de commentaire retirées**, et
/// `route_service(` lu comme un verbe : son argument est ce qui suit la
/// **première virgule** (le chemin écarté), rogné, jusqu'à `.with_state` ou à la
/// `)` fermante — si bien que `route_service("/mcp", routes::mcp::recevoir
/// .with_state(e))` rend `("route_service", "mcp::recevoir")`, sur une ligne
/// comme coupée par rustfmt. Un argument qui ne commence pas par `routes::` va
/// à l'inventaire des non-résolus, comme pour les autres verbes.
fn extract_counted(source: &str, pattern_prefix: &str) -> BTreeMap<(String, String), usize> {
    let mut out: BTreeMap<(String, String), usize> = BTreeMap::new();
    let source: String = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let source = source.as_str();
    {
        let needle = "route_service(";
        let mut rest = source;
        while let Some(pos) = rest.find(needle) {
            let after = &rest[pos + needle.len()..];
            if let Some(virgule) = after.find(',') {
                let apres = &after[virgule + 1..];
                let fin = apres.find(')').unwrap_or(apres.len());
                let mut arg = &apres[..fin];
                if let Some(w) = arg.find(".with_state") {
                    arg = &arg[..w];
                }
                let arg = arg.trim();
                if arg.starts_with(pattern_prefix) {
                    *out.entry((
                        "route_service".to_string(),
                        arg.trim_start_matches(pattern_prefix).to_string(),
                    ))
                    .or_insert(0) += 1;
                }
            }
            rest = &rest[pos + needle.len()..];
        }
    }
    for verb in ["post", "put", "delete", "patch"] {
        let needle = format!("{verb}(");
        let mut rest = source;
        while let Some(pos) = rest.find(&needle) {
            let after = &rest[pos + needle.len()..];
            if let Some(close) = after.find(')') {
                let arg = &after[..close];
                if arg.starts_with(pattern_prefix) {
                    *out.entry((
                        verb.to_string(),
                        arg.trim_start_matches(pattern_prefix).to_string(),
                    ))
                    .or_insert(0) += 1;
                }
            }
            rest = &rest[pos + needle.len()..];
        }
    }
    out
}

#[test]
fn every_mutating_route_of_lib_is_in_the_registry() {
    // ⚠️ **La coupe tombe au DÉBUT du bloc d'exemple commenté**, non à sa fin.
    //
    // Le marqueur employé d'abord — `// let app = build_router` — est la
    // DERNIÈRE ligne de ce bloc : les lignes précédentes, dont un
    // `.route(…, post(...))` d'exemple, restaient dans la source balayée. Elles
    // n'étaient inoffensives que grâce au filtre de préfixe, c'est-à-dire par
    // accident. On coupe donc à l'en-tête du bloc, ce qui rend l'inventaire des
    // sites non lus **vide** plutôt que d'avoir à y accueillir un faux site.
    let source = include_str!("../src/lib.rs");
    let source = source
        .split("// NOTE: les stories futures ajouteront leurs routes protégées")
        .next()
        .expect("le fichier n'est pas vide");
    assert!(
        !source.contains("// let app = build_router"),
        "⛔ la coupe doit précéder le bloc d'exemple commenté en entier — si ce \
         marqueur subsiste, l'en-tête du bloc a été réécrit et la coupe est \
         retombée trop tard"
    );

    // ⛔ **L'INVENTAIRE DES SITES QUE L'EXTRACTEUR NE SAIT PAS LIRE.**
    //
    // L'extraction ci-dessous énumère **une forme qui marche** —
    // `post(routes::module::handler)`. Une route écrite autrement, par exemple
    // `post(users::create_widget)` après un `use crate::routes::users;`, ne
    // serait **pas extraite** : trois ensembles vides, test vert, et personne
    // n'aurait examiné la route. La passe 1 croyait fermer ce faux vert en
    // traitant les alias ; elle l'avait seulement déplacé.
    //
    // La § *Inventorier les sites NON RÉSOLUS* du `CLAUDE.md` dit quoi faire :
    // ne pas énumérer les formes qui marchent, mais inventorier **l'ensemble
    // clos de celles qui ne résolvent pas**, et exiger que chacune soit soit
    // résolue, soit écrite comme angle mort assumé.
    let non_resolus: Vec<(String, String)> = extract_counted(source, "")
        .into_keys()
        .filter(|(_, arg)| !arg.starts_with("routes::"))
        .collect();
    assert_eq!(
        non_resolus,
        Vec::<(String, String)>::new(),
        "⛔ Site(s) de montage de route que l'extracteur du registre NE SAIT PAS \
         lire : {non_resolus:?}\n\n\
         Soit la route est écrite `post(routes::module::handler)` comme toutes les \
         autres, soit cet inventaire doit l'accueillir explicitement comme angle \
         mort assumé. ⚠️ Ne PAS élargir le filtre d'extraction sans élargir aussi \
         cet inventaire : c'est lui qui empêche une forme imprévue de passer."
    );

    let counted = extract_counted(source, "routes::");

    // ⛔ Un alias — deux routes partageant verbe et handler — rendrait l'ensemble
    // extrait identique à celui d'avant l'ajout, et ce test vert sur une route
    // mutante jamais examinée. On échoue donc BRUYAMMENT, au lieu de compter sur
    // une unicité que rien n'impose.
    let aliases: Vec<_> = counted.iter().filter(|(_, n)| **n > 1).collect();
    assert!(
        aliases.is_empty(),
        "⛔ Deux routes de lib.rs partagent le même couple (verbe, handler) : \
         {aliases:?}\n\n\
         L'identité du registre cesse alors d'être discriminante, et une route \
         mutante pourrait s'ajouter sans que ce test ne rougisse. Donner un \
         handler distinct à chaque route, ou enrichir l'identité du registre \
         (par exemple du chemin HTTP)."
    );

    let in_code: BTreeSet<(String, String)> = counted.into_keys().collect();
    let in_registry: BTreeSet<(String, String)> = LIB_ROUTES
        .iter()
        .map(|(v, h, _, _)| (v.to_string(), h.to_string()))
        .collect();

    let missing: Vec<_> = in_code.difference(&in_registry).collect();
    assert!(
        missing.is_empty(),
        "⛔ Route(s) mutante(s) ajoutée(s) à lib.rs sans entrée au registre \
         d'audit : {missing:?}\n\n\
         Ajouter chacune à LIB_ROUTES avec son statut : `Traced` si son chemin \
         écrit une entrée d'audit, `Exempt(\"issue #NNN — motif\")` sinon. \
         ⚠️ Une exemption SANS numéro d'issue est un abandon déguisé."
    );

    let stale: Vec<_> = in_registry.difference(&in_code).collect();
    assert!(
        stale.is_empty(),
        "⛔ Entrée(s) du registre qui ne correspondent plus à aucune route de \
         lib.rs : {stale:?} — les retirer."
    );
}

#[test]
fn every_mutating_route_of_test_endpoints_is_in_the_registry() {
    // ⚠️ Ce second volet existe parce que le patch d'une passe de revue avait
    // exclu ces trois routes du diff ENTIER : une quatrième route ajoutée ici
    // serait alors restée aussi invisible qu'avant la story.
    let source = include_str!("../src/routes/test_endpoints.rs");

    // ⚠️ La forme diffère de `lib.rs` : ici le chemin est porté par `.route(`,
    // et le verbe vient APRÈS. Un extracteur recopié tel quel rendait un
    // ensemble vide — et un ensemble vide se compare sans rien prouver.
    let mut in_code: BTreeSet<(String, String)> = BTreeSet::new();
    for line in source.lines() {
        let Some(rest) = line.trim().strip_prefix(".route(\"") else {
            continue;
        };
        let Some((path, tail)) = rest.split_once('"') else {
            continue;
        };
        for verb in ["post", "put", "delete", "patch"] {
            if tail.contains(&format!("{verb}(")) {
                in_code.insert((verb.to_string(), path.to_string()));
            }
        }
    }

    let in_registry: BTreeSet<(String, String)> = TEST_ENDPOINT_ROUTES
        .iter()
        .map(|(v, h, _, _)| (v.to_string(), h.to_string()))
        .collect();

    assert!(
        !in_code.is_empty(),
        "⛔ l'extracteur n'a trouvé AUCUNE route dans test_endpoints.rs — c'est \
         le détecteur qui est cassé, pas le code : un ensemble vide se compare \
         sans rien prouver"
    );

    assert_eq!(
        in_code, in_registry,
        "⛔ Les routes mutantes de test_endpoints.rs ne correspondent plus au \
         registre. Code : {in_code:?} — registre : {in_registry:?}"
    );
}

/// ⛔ **Le registre couvre DEUX fichiers ; rien n'exigeait qu'un troisième le
/// soit.** Un futur sous-routeur externe échapperait aux deux volets — ses
/// routes vivant hors de `lib.rs` et hors de `test_endpoints.rs`.
///
/// ⚠️ **Ce test inventorie les sites NON RÉSOLUS, il n'énumère pas une forme
/// qui marche.** Une première rédaction cherchait la sous-chaîne `::router()` :
/// un module exposant `routes()`, `mount()` ou `build()` l'aurait contournée en
/// silence. *C'est exactement la faute que la passe 2 avait relevée sur l'autre
/// garde de ce fichier, refaite un cran plus loin — et relevée de nouveau en
/// passe 3.*
///
/// La propriété décidable est : **tout appel à une fonction d'un module de
/// `routes::` qui n'est PAS un handler de route doit être connu.** Un handler
/// apparaît toujours comme argument d'un constructeur de méthode
/// (`post(routes::m::h)`) ; tout autre usage construit ou monte quelque chose,
/// et c'est cela qu'il faut inventorier.
/// Les appels à un module de `routes::` qui **ne sont pas des handlers** —
/// donc les sites qui construisent ou montent quelque chose.
///
/// Fonction pure, pour que la garde ci-dessous soit **éprouvable sur une source
/// factice** : muter `lib.rs` pour la tester ne compile pas, et un test qui ne
/// compile pas ne rougit pas — il se tait.
///
/// Story 32-6a (AC-a6) — est aussi un handler un `routes::…` qui suit
/// `route_service("…", ` : blancs et sauts de ligne admis entre
/// `route_service(`, le littéral du chemin et la virgule (forme coupée par
/// rustfmt) ; l'argument est alors lu par `extract_counted`.
fn suit_route_service(avant: &str) -> bool {
    let Some(sans_virgule) = avant.trim_end().strip_suffix(',') else {
        return false;
    };
    let Some(sans_guillemet) = sans_virgule.trim_end().strip_suffix('"') else {
        return false;
    };
    let Some(ouverture) = sans_guillemet.rfind('"') else {
        return false;
    };
    sans_guillemet[..ouverture]
        .trim_end()
        .ends_with("route_service(")
}

fn appels_non_handlers(source: &str) -> Vec<String> {
    let mut appels: Vec<String> = Vec::new();
    let mut reste = source;
    while let Some(pos) = reste.find("routes::") {
        let apres = &reste[pos..];
        if let Some(paren) = apres.find('(') {
            let chemin = &apres[..paren];
            // Un chemin de module tient sur une ligne et n'a ni espace ni virgule.
            if !chemin.contains(char::is_whitespace) && !chemin.contains(',') {
                // Handler ? Le constructeur de méthode le précède immédiatement.
                let avant = &reste[..pos];
                let est_handler = ["post(", "put(", "delete(", "patch(", "get("]
                    .iter()
                    .any(|c| avant.ends_with(c))
                    || suit_route_service(avant);
                if !est_handler {
                    appels.push(chemin.to_string());
                }
            }
        }
        reste = &reste[pos + "routes::".len()..];
    }
    appels.sort();
    appels.dedup();
    appels
}

#[test]
fn no_third_route_file_escapes_the_registry() {
    let source = include_str!("../src/lib.rs");
    let source = source
        .split("// NOTE: les stories futures ajouteront leurs routes protégées")
        .next()
        .expect("le fichier n'est pas vide");

    let appels = appels_non_handlers(source);
    assert_eq!(
        appels,
        vec!["routes::test_endpoints::router".to_string()],
        "⛔ Appel(s) à un module de `routes::` qui ne sont pas des handlers et \
         que le registre ne connaît pas : {appels:?}\n\n\
         Si c'est un sous-routeur externe, ses routes mutantes échappent aux \
         DEUX volets du registre : ajouter un volet pour son fichier, sur le \
         modèle de `every_mutating_route_of_test_endpoints_is_in_the_registry`, \
         puis inscrire ses routes. ⚠️ Ne PAS se contenter d'ajouter le nom ici."
    );
}

/// ⛔ **La garde ci-dessus est éprouvée sur une source factice**, parce que la
/// muter dans `lib.rs` ne compilerait pas — et *un test qui ne compile pas ne
/// rougit pas : il se tait.*
///
/// Les trois formes ci-dessous sont celles qui contournaient la rédaction
/// précédente, qui cherchait la sous-chaîne `::router()`.
#[test]
fn the_third_file_guard_sees_forms_that_are_not_named_router() {
    let handler_seul = r#"        .route("/api/v1/users", post(routes::users::create_user))"#;
    assert!(
        appels_non_handlers(handler_seul).is_empty(),
        "un handler n'est pas un montage — il ne doit pas être inventorié"
    );

    for forme in [
        r#"        .nest("/api/v1/x", routes::widgets::router())"#,
        r#"        .nest("/api/v1/x", routes::widgets::mount())"#,
        r#"        let sous = routes::widgets::build();"#,
    ] {
        assert_eq!(
            appels_non_handlers(forme).len(),
            1,
            "⛔ la garde doit voir CE montage, quel que soit le nom de la \
             fonction : {forme}"
        );
    }
}

/// Story 32-6a (AC-a6) — le détecteur lit `route_service(`, éprouvé sur une
/// source factice : la forme sur une ligne, coupée par rustfmt, à argument non
/// `routes::` (non résolu), en commentaire (ignorée).
#[test]
fn the_detector_reads_route_service() {
    let une_ligne = r#"        .route_service("/x", routes::a::b.with_state(e))"#;
    let cle = ("route_service".to_string(), "a::b".to_string());
    assert_eq!(
        extract_counted(une_ligne, "routes::"),
        BTreeMap::from([(cle.clone(), 1)])
    );
    assert!(appels_non_handlers(une_ligne).is_empty());

    let rustfmt = "    main_router = main_router.route_service(\n        \"/x\",\n        routes::a::b.with_state(e),\n    );";
    assert_eq!(
        extract_counted(rustfmt, "routes::"),
        BTreeMap::from([(cle.clone(), 1)])
    );
    assert!(
        appels_non_handlers(rustfmt).is_empty(),
        "témoin vert, multi-ligne"
    );

    let non_resolu = r#"        .route_service("/x", users::h.with_state(e))"#;
    assert!(extract_counted(non_resolu, "routes::").is_empty());
    assert_eq!(
        extract_counted(non_resolu, "")
            .into_keys()
            .collect::<Vec<_>>(),
        vec![("route_service".to_string(), "users::h".to_string())],
        "rouge : un argument non `routes::` va à l'inventaire des non-résolus"
    );

    assert!(
        extract_counted(r#"        // .route_service("/x", routes::a::b)"#, "").is_empty(),
        "une ligne de commentaire n'est pas lue"
    );

    // Témoin discriminant : la même forme, sans la reconnaissance de
    // `route_service(`, est un « appel non-handler » inconnu.
    assert_eq!(
        appels_non_handlers(r#"        .nest_service("/x", routes::a::b.with_state(e))"#),
        vec!["routes::a::b.with_state".to_string()]
    );
}

#[test]
fn the_registry_partition_is_what_the_story_declares() {
    // ⚠️ Ce test recompte la ventilation DEPUIS la source plutôt que de la
    // croire : un total doit être cohérent avec sa propre ventilation.
    let traced = LIB_ROUTES
        .iter()
        .filter(|(_, _, s, _)| *s == Traced)
        .count();
    let exempt = LIB_ROUTES
        .iter()
        .filter(|(_, _, s, _)| matches!(s, Exempt(_)))
        .count();
    let no_matter = LIB_ROUTES
        .iter()
        .filter(|(_, _, s, _)| matches!(s, NoMatter(_)))
        .count();

    assert_eq!(
        LIB_ROUTES.len(),
        230,
        "l'inventaire porte sur 230 routes (+ 1 : le remplacement du prix daté du jour, 70-1b-4 ; + 2 : l'ajout et le retrait d'un prix daté, 70-1a ; + 1 : la case des loyers et des baux, 80-6 ; + 1 : la validation des loyers d'un mois, 80-5a-bis ; + 1 : le lot des factures de loyer, 80-5a ; + 10 : les immeubles et leurs objets, 80-4a ; + 4 : la fiche de bail, 80-1a, unie à la reprise de main v0.29.0 ; + 1 : la réactivation d'un contact, #2304 ; + 1 : le PDF d'origine d'une facture, 115-1 ; + 3 : joindre une pièce à une écriture, la rattacher et l'effacer, 41-4a ; + 4 à la jonction des Epics 86 et 87 : la saisie, la modification et la suppression d'un acompte de TVA, 87-5a, et la confirmation de la transition convenu ↔ reçu, 87-3a ; + 1 : la référence RF et le montant à payer d'un décompte de TVA déposé, tva4b-3 ; + 2 : la comptabilisation d'un décompte de TVA déposé et son annulation, tva4b-1, unies par la fusion de l'Epic 85 repris (v0.27.0) ; + 6 : les activités TVA, leurs taux nets et la confirmation des codes d'activité, 86-1b ; + 1 : une pièce jointe à un décompte de TVA déposé, 84-6a ; + 1 : l'IDE de la société, 96-6, unie par la fusion de la v0.26.0 dans l'Epic 84 ; + 2 : la réouverture et le rectificatif d'un décompte de TVA, 84-4a ; + 3 : la création, le dépôt et la suppression d'un décompte de TVA, 84-3a ; + 2 : la libération d'une facture d'un lot et l'annulation d'un lot téléchargé, 89-1, unie par la fusion de la v0.25.0 ; + 1 : le lot de l'appariement, 82-4a ; + 1 : le lot du recodage, 82-3b ; + 1 : le lot des codes TVA par défaut, 82-3a ; + 1 : le geste « attributs de ligne », 82-2a ; + 1 : l'assistant de TVA, 82-1a ; + 2 : la pose et la levée d'un gel de compte, 88-1a, unie à l'Epic 81 par la fusion de l'Epic 88 ; + 5 : la création, la modification et la suppression d'une inscription au registre de la TVA, le réglage et la suppression d'une année de TVA, tva1-3 ; + 4 : la création, la modification et la suppression d'un code TVA, et l'installation du jeu suisse, tva1-1a ; + 1 : l'e-mail d'essai, 66-1a ; + 1 : la création de groupes du plan, 46-5a ; + 1 : le téléchargement par l'API Stripe, 40-8b, uni aux 39-11b et 39-11c par la propagation d'epic/40-stripe dans epic/39-wise ; + 1 : l'acceptation de la revue Wise, 39-11c, unie aux 40-7b et 40-7c à l'intégration des Epics 39 et 40 ; + 1 : l'import des relevés Wise, 39-11b, uni aux 40-7b et 40-7c à l'intégration des Epics 39 et 40 ; + 1 : l'acceptation de la revue Stripe, 40-7c ; + 1 : l'import du rapport Stripe, 40-7b ; + 1 : l'acceptation de la revue PayPal, 38-11c2 ; + 1 : le téléchargement par l'API PayPal, 38-12a ; + 1 : l'import du CSV PayPal, 38-11b ; + 1 : le changement de compte analytique d'une facture, 36-16a ; + 1 : le nom de la société, v0190-nom-societe ; + 2 : l'aperçu et la passation de la réévaluation de fin d'exercice, 37-5 ; + 1 : la conversion entre devises, 37-3b ; + 5 : la récupération des cours de change, la saisie et le ↑ d'un cours retenu, l'acquittement des corrections et les genres d'un exercice, 37-2 ; + 1 : le réglage multi-devises de la société, 37-1 ; + 1 : le solde d'ouverture d'un compte bancaire existant, 34-2 ; + 1 : l'adresse de la société, 33-5 ; + 1 : `/mcp`, 32-6a ; + 1 : la décision d'un \
         envoi MCP, 32-8b ; + 5 : les routes mutantes des prompts du serveur MCP, 32-10a-iii ; \
         + 1 : le rattachement d'une transaction à une écriture, v017-3a ; + 2 : l'aperçu et \
         la création d'un relevé saisi à la main, v016-2a ; + 4 : le `PUT`, le `DELETE`, la \
         validation et la dévalidation d'une facture fournisseur, v017-4a ; + 2 : le réglage \
         de la durée d'inactivité et le battement d'activité, v0172-session)"
    );
    assert_eq!(traced + exempt + no_matter, LIB_ROUTES.len());
    // Release 0.17.0 (2026-10-31) : 130 dans la v017-3a ET dans la v016-2a (chacune +1
    // depuis 129) — git a fusionné la ligne identique sans conflit ; **131 mesuré** sur
    // l'arbre réuni. Story v017-4a (#849) : 131 → 135 (le `PUT`, le `DELETE`, la
    // validation et la dévalidation d'une facture fournisseur, tracés).
    // Story v0172-session (#876, CR #891) : 135 → 136 (le `PUT` du réglage de la
    // durée d'inactivité, tracé ; le battement est exempté).
    // Story 33-5 (#909) : 136 → 137 (la correction de l'adresse de la société).
    // Story 33-7 (#435) : 136 → 137 (le changement de mot de passe, tracé).
    // Fusion de la release 0.17.5 (2026-11-07) : les deux réunies, **138**.
    // Story 34-2 (#533) : 138 → 139 (le solde d'ouverture d'un compte bancaire
    // existant, tracé par `journal_entry.created`).
    // Story 37-1 : 139 → 140 (le réglage multi-devises de la société, tracé par
    // `company.currency_settings_updated`).
    // Story 37-2 : 140 → 145 (la récupération des cours de change, tracée par
    // `exchange_rates.fetched` ; la saisie et le ↑ d'un cours retenu,
    // l'acquittement des corrections et les genres d'un exercice).
    // Story 37-3b : 145 → 146 (la conversion entre devises, tracée par
    // `journal_entry.created` ×2).
    // Story 37-5 : 146 → 147 (la passation de la réévaluation de fin
    // d'exercice, tracée par `fx_revaluation.posted`).
    // Story v0190-nom-societe (#1097), unie à l'Epic 37 par l'intégration de la
    // 0.19.0 : 147 → 148 (la correction du nom de la société, tracée par
    // `company.updated`).
    // Story 36-16a (#1167, 42-1), unie par l'intégration de la 0.19.0 : 148 → 149
    // (le changement de compte analytique d'une facture, tracé par
    // `invoice.project_reassigned`).
    // Story 38-11b (Epic 38) : 149 → 150 (l'import du CSV PayPal, tracé par
    // `bank_import.created` et `paypal_import.created`).
    // Story 39-11b (Epic 39) : 150 → 151 (l'import des relevés Wise, tracé par
    // `bank_import.created` et `wise_import.created`).
    // Story 38-12a (Epic 38, phase 2) : 151 → 152 (le téléchargement par l'API
    // PayPal, tracé par `bank_import.created` et `paypal_download.created`).
    // Story 38-11c2 (Epic 38) : 152 → 153 (l'acceptation de la revue PayPal,
    // tracée par `provider.proposal_accepted` et les traces des écritures).
    // Story 40-7b (Epic 40), unie à la 38-11c2 par la 40-7c : 152 → 153 (l'import du
    // rapport Stripe, tracé par `bank_import.created` et `stripe_import.created`).
    // Story 40-7c (Epic 40) : 153 → 154 (l'acceptation de la revue Stripe,
    // tracée par `provider.proposal_accepted` et les traces des écritures).
    // Intégration des Epics 39 et 40 : 154 → 155 (l'import des relevés Wise de
    // la 39-11b s'ajoute aux routes Stripe).
    // Story 39-11c (Epic 39), unie à la 40-7c à l'intégration des Epics 39 et
    // 40 : 155 → 156 (l'acceptation de la revue Wise, même trace).
    // Story 40-8b (Epic 40, phase 2), unie par la propagation d'epic/40-stripe :
    // 156 → 157 (le téléchargement par l'API Stripe).
    // Story 46-5a (Epic 46) : 157 → 158 (la création de groupes du plan, tracée par
    // `account.created` et `account.updated`).
    // Story 66-1a (Epic 66) : 158 → 159 (l'e-mail d'essai, tracé par `admin.email_test`).
    // Story tva1-1a (Epic TVA-1) : 159 → 163 (les quatre mutations des codes TVA).
    // Story tva1-3 (Epic TVA-1) : 163 → 168 (les cinq mutations des réglages TVA).
    // Story 88-1a (Epic 88), unie par la fusion de l'Epic 88 : 168 → 170 (la pose
    // et la levée d'un gel de compte, tracées par `account.frozen` et
    // `account.unfrozen`).
    // Story 82-2a (Epic 82) : 170 → 171 (le geste « attributs de ligne », tracé par
    // `journal_entry.line_attributes_changed`).
    // Story 82-3a (Epic 82) : 171 → 172 (le lot des codes TVA par défaut, tracé
    // par `account.updated`).
    // Story 82-3b (Epic 82) : 172 → 173 (le lot du recodage, tracé par
    // `journal_entry.line_attributes_changed`).
    // Story 82-4a (Epic 82) : 173 → 174 (le lot de l'appariement, tracé par
    // `journal_entry.line_attributes_changed`).
    // Story 89-1 (Epic 89), unie par la fusion de la v0.25.0 : 174 → 176 (la
    // libération d'une facture d'un lot, tracée par `payment_batch.item_released`,
    // et l'annulation d'un lot téléchargé, par `payment_batch.cancelled`).
    // Story 84-3a (Epic 84) : 176 → 179 (la création, le dépôt et la suppression
    // d'un décompte de TVA, tracés par `vat_return.created`, `.filed`,
    // `.draft_deleted`) ; recompté à la source après la fusion de 84-2.
    // Story 84-4a (Epic 84) : 179 → 181 (la réouverture et le rectificatif d'un
    // décompte de TVA, tracés par `vat_return.reopened` et `.created`) ; recompté
    // à la source par la garde.
    // Story 96-6 (#1959), unie par la fusion de la v0.26.0 dans l'Epic 84 : 181 → 182
    // (l'IDE de la société, tracé par `company.updated`).
    // Story 84-6a (Epic 84) : 182 → 183 (une pièce jointe à un décompte de TVA
    // déposé, tracée par `vat_return.document_added`) ; recompté à la source par
    // la garde.
    // Story 86-1b (Epic 86) : 183 → 189 (les activités TVA, leurs taux nets et la
    // confirmation des codes d'activité, tracés par `vat_activity.*`,
    // `vat_net_rate.*` et `vat_code.*`).
    // Story tva4b-1 (Epic TVA-4b) : 183 → 185 (la comptabilisation d'un décompte
    // de TVA déposé et son annulation, tracées par `vat_return.settled` et
    // `vat_return.settlement_cancelled`) ; recompté à la source par la garde.
    // Story tva4b-3 (Epic TVA-4b) : 185 → 186 (la référence RF et le montant à
    // payer d'un décompte déposé, tracés par `vat_return.payment_set`) ;
    // recompté à la source par la garde.
    // Story 2067a (refs #2067), unie par la fusion de la v0.27.0 : 186 → 187 (la
    // connexion « rester connecté », tracée par `auth.remember_device_login` ;
    // `auth::login` quitte les exemptions).
    // Stories 86-1b (Epic 86 : activités TVA, taux nets, confirmation des codes
    // d'activité, + 6), 87-5a (Epic 87 : la saisie, la modification et la
    // suppression d'un acompte, tracées par `vat_instalment.created`, `.updated`,
    // `.deleted`, + 3) et 87-3a (la confirmation de la transition convenu ↔ reçu,
    // + 1), unies à la jonction des Epics 86 et 87 : 187 + 10 = 197.
    // Story 41-4a (#235) : 187 → 190 (joindre une pièce à une écriture, la
    // rattacher, l'effacer, tracés par `journal_entry.document_added`,
    // `.document_attached` et `.document_deleted`) ; recompté à la source par la
    // garde.
    // Story 115-1 (#1609) : 190 → 191 (le PDF d'origine d'une facture, tracé par
    // `invoice.original_pdf_attached`) ; recompté à la source par la garde.
    // Loyers (Epics 80 et 116) et v0.32.0 réunis : 202 + 17 = 219 — 80-1a (+ 4 : la fiche
    // de bail, `lease.*`), 80-4a (+ 10 : les immeubles et leurs objets, `building.*` et
    // `building_unit.*`), 80-5a (+ 1 : le lot des factures de loyer, l'`invoice.created` de
    // chaque brouillon), 80-5a-bis (+ 1 : la validation des loyers d'un mois,
    // l'`invoice.validated` de chaque facture) et 80-6 (+ 1 : la case « Gérer des loyers et
    // des baux », `company.updated`) ; recompté à la source par la garde.
    // Story 70-1a (#1832) : 219 → 221 (l'ajout et le retrait d'un prix daté, tracés par
    // `product.price_added` et `product.price_removed`).
    // Story 70-1b-4 (#1832) : 221 → 222 (le remplacement du prix daté d'aujourd'hui,
    // tracé par `product.price_replaced`).
    assert_eq!(
        traced, 222,
        "73 tracées avant la 25-1b, plus ses 14, plus la dévalidation (25-2-b-1, #440), \
         plus l'annulation d'un règlement client (25-3-a-1) et fournisseur (25-3-a-2, #414), \
         plus l'annulation d'un rapprochement (25-3-b, #418), plus le solde du reste \
         (25-4-d2a, #384), plus le refigeage du PDF d'une facture (25-6-b, #387), plus le \
         complément des soldes de départ (25-7, #445), plus la modification d'une écriture \
         (15-8a, #532 — le `PUT` gelé par la 24-4b ne mutait rien), plus les neuf routes \
         de configuration de l'installation (15-7a2, #434), plus le peuplement de \
         démonstration (15-7b1, #434), plus le lettrage et le délettrage manuels \
         (15-1a-i, #518), plus la remise à zéro (15-7b2, #434), plus la suppression d'un \
         import non rapproché (27-1, #632), plus l'annulation d'un rejet (28-5a, #526), \
         plus la clôture et la réouverture d'un compte bancaire (28-4a, #642), plus le \
         rattachement d'une transaction à un règlement (29-8, #670), plus la \
         contre-passation au début de l'exercice suivant (29-1b, #232), plus le \
         rattachement et le détachement d'un document fournisseur (30-2c, #685), plus le \
         réglage et « Sauvegarder maintenant » de la sauvegarde automatique (31-1c, #503), \
         plus la création, la révocation et la politique de validation d'une clé du serveur \
         MCP et l'enregistrement de ses réglages (32-5c, refs #723), plus chaque appel \
         d'outil MCP (32-6b, #723), plus la décision d'un envoi du serveur MCP (32-8b, \
         refs #723), plus les cinq routes mutantes des prompts du serveur MCP (32-10a-iii, \
         refs #723), plus le rattachement d'une transaction à une écriture (v017-3a, \
         refs #671), plus la saisie manuelle d'un relevé (v016-2a, refs #816), plus le \
         `PUT`, le `DELETE`, la validation et la dévalidation d'une facture fournisseur \
         (v017-4a, refs #849), plus le réglage de la durée d'inactivité de la session \
         (v0172-session, refs #891), plus la correction de l'adresse de la société \
         (33-5, refs #909), plus le changement de mot de passe (33-7, refs #435), plus le \
         solde d'ouverture d'un compte bancaire existant (34-2, refs #533), plus le réglage \
         multi-devises de la société (37-1), plus la récupération des cours de change, la \
         saisie et le ↑ d'un cours retenu, l'acquittement des corrections et les genres d'un \
         exercice (37-2), plus la conversion entre devises (37-3b), plus la passation de la \
         réévaluation de fin d'exercice (37-5), plus la correction du nom de la société \
         (v0190-nom-societe, refs #1097), plus le changement de compte analytique d'une \
         facture (36-16a, refs #1167), plus l'import du CSV PayPal (38-11b), plus le \
         téléchargement par l'API PayPal (38-12a), plus l'import des relevés Wise (39-11b), plus l'acceptation de la revue \
         PayPal (38-11c2), plus l'import du rapport Stripe (40-7b) et l'acceptation de la revue \
         Stripe (40-7c), plus l'acceptation de la revue Wise (39-11c), plus le téléchargement par l'API Stripe (40-8b), plus la création de groupes du plan (46-5a), \
         plus l'e-mail d'essai (66-1a, refs #1771), plus la création, la modification et la \
         suppression d'un code TVA et l'installation du jeu suisse (tva1-1a, refs #394), plus \
         les mutations des inscriptions et des années de TVA (tva1-3), plus la pose et la \
         levée d'un gel de compte (88-1a), plus le geste « attributs de ligne » (82-2a), \
         plus le lot des codes TVA par défaut (82-3a), plus le lot du recodage (82-3b), \
         plus le lot de l'appariement (82-4a), plus la libération d'une facture d'un lot \
         et l'annulation d'un lot téléchargé (89-1, refs #1873), plus les six mutations des \
         activités TVA, de leurs taux nets et de la confirmation des codes d'activité (86-1b), plus la connexion « rester \
         connecté » (2067a, refs #2067), plus la création, le dépôt, la suppression, la \
         réouverture d'un décompte de TVA et une pièce jointe à un décompte déposé (84-3a, \
         84-4a, 84-6a), plus la comptabilisation d'un décompte de TVA déposé et son \
         annulation (tva4b-1, refs #397), plus la référence RF et le montant à payer d'un \
         décompte déposé (tva4b-3, refs #397), plus la confirmation de la transition convenu ↔ reçu (87-3a), \
         plus le PDF d'origine d'une facture (115-1, refs #1609), plus la réactivation d'un contact (refs #2304), \
         plus l'ajout et le retrait d'un prix daté (70-1a, refs #1832)"
    );
    assert_eq!(
        exempt, 3,
        "déconnexion, renouvellement et battement d'activité : \
         DECISION_GESTES_SESSION (33-7, la connexion en est sortie à la 2067a)"
    );
    assert_eq!(
        no_matter, 5,
        "cinq routes mutantes qui ne mutent rien (le `PUT` des écritures en est sorti, 15-8a ; \
         l'aperçu de la saisie manuelle d'un relevé y est entré, v016-2a ; l'aperçu de la \
         réévaluation de fin d'exercice, 37-5 ; l'assistant de TVA, 82-1a)"
    );
    assert_eq!(
        // 40-7b et 38-11c2, unies par la 40-7c : 164 → 165 ; 40-7c : 166 ; 39-11b,
        // unie à l'intégration des Epics 39 et 40 : 167 ; 39-11c, de même : 168 ;
        // 40-8b, unie par la propagation d'epic/40-stripe : 169 ; 46-5a (Epic 46) : 170 ;
        // 66-1a (Epic 66) : 171 ; tva1-1a (Epic TVA-1) : 175 ; tva1-3 : 180 ;
        // 88-1a (Epic 88), unie par la fusion de l'Epic 88 : 182 ; 82-1a (Epic 82) :
        // 183 (l'assistant de TVA) ; 82-2a (Epic 82) : 184 (le geste « attributs de ligne ») ;
        // 82-3a (Epic 82) : 185 (le lot des codes TVA par défaut) ; 82-3b (Epic 82) :
        // 186 (le lot du recodage) ; 82-4a (Epic 82) : 187 (le lot de l'appariement) ;
        // à la fusion de la v0.25.0 : 89-1 (Epic 89) : 189 ; 90-3 (route de test) : 190 ;
        // 84-3a (Epic 84) : 193 (les trois écritures d'un décompte de TVA) ;
        // 84-4a (Epic 84) : 195 (la réouverture et le rectificatif) ;
        // à la fusion de la v0.26.0 dans l'Epic 84 : 96-6 (l'IDE de la société) : 196 ;
        // 84-6a (Epic 84) : 197 (une pièce jointe à un décompte déposé) ;
        // tva4b-1 (Epic TVA-4b) : 199 (comptabiliser un décompte, et annuler) ;
        // tva4b-3 (Epic TVA-4b) : 200 (la référence RF et le montant à payer) ;
        // 86-1b (Epic 86) : 206 (activités TVA, taux nets, confirmation des codes) ;
        // 87-5a (Epic 87) : 209 (la saisie, la modification et la suppression d'un
        // acompte de TVA) ; 87-3a (Epic 87) : 210 (la confirmation de la transition
        // convenu ↔ reçu) ;
        // 41-4a (Epic 41) : 213 (joindre, rattacher et effacer une pièce) ;
        // 115-1 (Epic 115) : 214 (le PDF d'origine d'une facture) ;
        // #2304, unie par la fusion de la v0.31.0 : 215 (la réactivation d'un contact) ;
        // loyers et v0.32.0 réunis : 80-1a (la fiche de bail) 219, 80-4a (les immeubles et
        // leurs objets) 229, 80-5a (le lot des factures de loyer) 230, 80-5a-bis (leur
        // validation) 231, 80-6 (la case des loyers et des baux) 232 ;
        // 70-1a (Epic 70) : 234 (l'ajout et le retrait d'un prix daté) ;
        // 70-1b-4 (Epic 70) : 235 (le remplacement du prix daté du jour).
        LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len(),
        235,
        "le registre est plus large que l'inventaire, et c'est voulu"
    );
}

/// Story 32-11 (AC-T1, C-32-11-10) : le manuel d'administration dit le compte
/// **du registre**, recalculé ici depuis la partition — « N des M routes à verbe
/// mutant » et « N + E + R = M », chacune **exactement une fois**. Trois
/// stories de l'Epic 32 avaient laissé ce compte faux, rien ne le reliant au
/// registre.
#[test]
fn le_manuel_dit_le_compte_du_registre() {
    let compter = |filtre: fn(&Status) -> bool| LIB_ROUTES.iter().filter(|r| filtre(&r.2)).count();
    let traced = compter(|s| *s == Traced);
    let exempt = compter(|s| matches!(s, Exempt(_)));
    let no_matter = compter(|s| matches!(s, NoMatter(_)));
    let total = LIB_ROUTES.len();

    let chemin = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/manual/fr/admin-manual.tex"
    );
    // Le manuel est coupé en chapitres (story 77-0) : il se lit assemblé.
    let source = manuel::texte_manuel_assemble(std::path::Path::new(chemin));
    let texte = manuel::normaliser(&source);

    let phrase = regex::Regex::new(r"(\d+) des (\d+) routes à verbe mutant").unwrap();
    let trouvees: Vec<(usize, usize)> = phrase
        .captures_iter(&texte)
        .map(|c| (c[1].parse().unwrap(), c[2].parse().unwrap()))
        .collect();
    assert_eq!(
        trouvees,
        [(traced, total)],
        "le manuel doit dire une seule fois « {traced} des {total} routes à verbe mutant »"
    );

    let somme = regex::Regex::new(r"(\d+) \+ (\d+) \+ (\d+) = (\d+)").unwrap();
    let trouvees: Vec<[usize; 4]> = somme
        .captures_iter(&texte)
        .map(|c| std::array::from_fn(|i| c[i + 1].parse().unwrap()))
        .collect();
    assert_eq!(
        trouvees,
        [[traced, exempt, no_matter, total]],
        "le manuel doit dire une seule fois « {traced} + {exempt} + {no_matter} = {total} »"
    );
}

#[test]
fn every_exemption_names_the_issue_that_follows_it() {
    // ⛔ C'est la garde qui empêche l'exemption de devenir la sortie la moins
    // coûteuse : écrire une justification est plus rapide que tracer une route,
    // et une justification sans suivi ne se distingue pas d'un oubli.
    // Limite qui reste (Story 33-7, C-e334-28) : `issue #` n'y prouve pas que
    // l'issue soit ouverte — une seule chaîne ne peut pas le dire.
    for (verb, handler, status, _) in LIB_ROUTES.iter().chain(TEST_ENDPOINT_ROUTES) {
        if let Exempt(motif) = status {
            assert!(
                motif_recevable(handler, motif),
                "l'exemption de `{verb} {handler}` doit nommer l'issue qui la \
                 suit, ou dire pourquoi aucune n'est nécessaire — trouvé : {motif:?}"
            );
        }
    }
}

/// Story 33-7 (AC-10, C-e334-28) — ce qui rend une exemption recevable : une issue
/// qui la suit, un chemin jamais monté en production, ou, **pour les seuls
/// [`HANDLERS_DECISION_GESTES_SESSION`]**, la décision de Guy sur les gestes de
/// session : une décision ne devient pas la sortie la moins coûteuse.
fn motif_recevable(handler: &str, motif: &str) -> bool {
    motif.contains("issue #")
        || motif.contains("jamais monté en production")
        || (motif == DECISION_GESTES_SESSION && HANDLERS_DECISION_GESTES_SESSION.contains(&handler))
}

#[test]
fn motif_recevable_ne_laisse_la_decision_qu_aux_gestes_de_session() {
    let cas: &[(&str, &str, bool)] = &[
        ("invoices::create", "issue #1 — suivi", true),
        ("invoices::create", "jamais monté en production", true),
        ("auth::login", "issue #1 — suivi", true),
        // Story 2067a : la connexion est tracée, la décision ne la couvre plus.
        ("auth::login", DECISION_GESTES_SESSION, false),
        ("auth::logout", DECISION_GESTES_SESSION, true),
        ("auth::refresh", DECISION_GESTES_SESSION, true),
        ("auth::activity", DECISION_GESTES_SESSION, true),
        ("auth::change_password", DECISION_GESTES_SESSION, false),
        ("invoices::create", DECISION_GESTES_SESSION, false),
        ("auth::login", "une raison quelconque", false),
        ("invoices::create", "une raison quelconque", false),
        ("auth::login", "décision de Guy", false),
    ];
    for (handler, motif, attendu) in cas {
        assert_eq!(
            motif_recevable(handler, motif),
            *attendu,
            "{handler} : {motif:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Rejeu sur interblocage — Story 15-5e1 (AC4, test 6)
// ---------------------------------------------------------------------------

/// Les enveloppes de rejeu, cherchées par le **dernier segment** du chemin
/// appelé. La primitive [`PRIMITIVE`] n'en est pas une : elle n'est acceptée
/// que dans les handlers de [`RETRY_WITH_AUTORISE`] (Story 15-5e2).
const ENVELOPPES: &[&str] = &[
    "retry_on_deadlock",
    "retry_on_deadlock_with",
    "retry_app_on_deadlock",
];

/// Les seuls handlers autorisés à appeler la primitive `retry_with`
/// directement (Story 15-5e2, choix C85) : `post_accept`, dont le prédicat est
/// élargi au 1305 (`ReconciliationTransactionAborted`), propre à la route. Le
/// volet (c) y accepte la primitive comme enveloppe ; le volet (c bis)
/// ([`no_route_calls_retry_with_except_post_accept`]) refuse tout autre appel
/// direct dans `src/routes/`, et exige que celui-ci existe encore.
const RETRY_WITH_AUTORISE: &[&str] = &["post_accept"];

/// Nom de la primitive de rejeu, réservée aux handlers de [`RETRY_WITH_AUTORISE`].
const PRIMITIVE: &str = "retry_with";

/// Visiteur `syn` du **corps** d'un handler : vrai dès qu'il rencontre un appel
/// à une enveloppe — `ExprCall` dont la fonction est un chemin terminé par l'un
/// des noms de [`ENVELOPPES`], ou `ExprMethodCall` de ce nom ; et, pour un
/// handler de [`RETRY_WITH_AUTORISE`] seulement (`accepte_primitive`), un appel
/// à la primitive [`PRIMITIVE`].
///
/// ⚠️ Les deux surcharges **rappellent** l'implémentation par défaut : sans ce
/// rappel, le visiteur ne descendrait plus sous un appel et manquerait
/// `Ok(retry_on_deadlock(…).await.map_err(…)?)`. Il ne descend pas, en
/// revanche, dans les items déclarés dans le corps (`fn`, `impl`, `mod`
/// imbriqués).
#[derive(Default)]
struct ChercheEnveloppe {
    trouve: bool,
    accepte_primitive: bool,
}

impl ChercheEnveloppe {
    fn est_enveloppe(&self, nom: &syn::Ident) -> bool {
        ENVELOPPES.iter().any(|e| nom == e) || (self.accepte_primitive && nom == PRIMITIVE)
    }
}

impl<'ast> syn::visit::Visit<'ast> for ChercheEnveloppe {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(chemin) = &*node.func
            && let Some(dernier) = chemin.path.segments.last()
            && self.est_enveloppe(&dernier.ident)
        {
            self.trouve = true;
        }
        syn::visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if self.est_enveloppe(&node.method) {
            self.trouve = true;
        }
        syn::visit::visit_expr_method_call(self, node);
    }

    fn visit_item(&mut self, _node: &'ast syn::Item) {
        // Un item déclaré dans le corps n'est pas le corps du handler.
    }
}

/// Retrouve **par son nom** les `fn` libres d'un fichier source.
struct CherchePlusieursFn<'a> {
    nom: &'a str,
    corps: Vec<syn::Block>,
}

impl<'ast> syn::visit::Visit<'ast> for CherchePlusieursFn<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if node.sig.ident == self.nom {
            self.corps.push((*node.block).clone());
        }
        syn::visit::visit_item_fn(self, node);
    }
}

/// Le corps du handler `nom` appelle-t-il une enveloppe ? La primitive n'en
/// est une que si `nom` figure à [`RETRY_WITH_AUTORISE`]. `Err` (message qui
/// nomme la cause) si le source ne se parse pas, ou si aucun `fn` — ou plus
/// d'un — ne porte ce nom : une route `Rejouee` n'est jamais sautée.
fn handler_appelle_une_enveloppe(source: &str, nom: &str) -> Result<bool, String> {
    use syn::visit::Visit;
    let fichier = syn::parse_file(source).map_err(|e| format!("source non analysable : {e}"))?;
    let mut cherche = CherchePlusieursFn {
        nom,
        corps: Vec::new(),
    };
    cherche.visit_file(&fichier);
    match cherche.corps.as_slice() {
        [corps] => {
            let mut visiteur = ChercheEnveloppe {
                trouve: false,
                accepte_primitive: RETRY_WITH_AUTORISE.contains(&nom),
            };
            visiteur.visit_block(corps);
            Ok(visiteur.trouve)
        }
        [] => Err(format!("aucun `fn {nom}` dans le fichier")),
        plusieurs => Err(format!("{} `fn {nom}` dans le fichier", plusieurs.len())),
    }
}

/// **Volet (c)** — toute route `Rejouee` appelle une enveloppe **dans le corps
/// de son handler**, vérifié par l'analyseur de Rust (`syn`) : un commentaire,
/// un doc-comment, un littéral ne sont pas des appels.
///
/// Limite écrite : un appel placé dans une macro (`tokio::join!(…)`) n'est pas
/// analysé — il rend « absente », un faux rouge, jamais un faux vert.
#[test]
fn every_replayed_route_calls_an_envelope() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes");
    let mut examinees = 0;
    for (verbe, identite, _, rejeu) in LIB_ROUTES {
        if *rejeu != Rejouee {
            continue;
        }
        let (module, handler) = identite
            .split_once("::")
            .unwrap_or_else(|| panic!("identité sans module : {identite}"));
        let chemin = racine.join(format!("{module}.rs"));
        let source = std::fs::read_to_string(&chemin).unwrap_or_else(|e| {
            panic!(
                "⛔ route `{verbe} {identite}` (Rejouee) : fichier {} illisible ({e}) — \
                 module en répertoire ? Une route Rejouee n'est jamais sautée.",
                chemin.display()
            )
        });
        match handler_appelle_une_enveloppe(&source, handler) {
            Ok(true) => examinees += 1,
            Ok(false) => panic!(
                "⛔ route `{verbe} {identite}` classée Rejouee, mais le corps de son \
                 handler n'appelle aucune enveloppe ({ENVELOPPES:?} ; la primitive \
                 `{PRIMITIVE}` n'est acceptée que pour {RETRY_WITH_AUTORISE:?}). \
                 Envelopper son écriture (Story 15-5e1, AC2) ou corriger son \
                 statut de rejeu."
            ),
            Err(cause) => panic!(
                "⛔ route `{verbe} {identite}` (Rejouee) : handler introuvable dans {} — \
                 {cause}",
                chemin.display()
            ),
        }
    }
    assert_eq!(
        examinees, 40,
        "les quarante routes Rejouee ont été examinées (80-5a-bis : + la validation des loyers d'un mois ; 87-3a : + la confirmation de la transition convenu ↔ reçu ; tva4b-1 : + la comptabilisation d'un décompte de TVA et son annulation ; 82-4a : + le lot de l'appariement ; 82-3b : + le lot du recodage ; 82-2a : + le geste « attributs de ligne » ; 39-11c : + l'acceptation de la revue Wise ; 40-7c : + l'acceptation de la revue Stripe ; vingt-sept avant la conversion \
         entre devises, 37-3b, et la passation de la réévaluation de fin d'exercice, 37-5 ; \
         36-16a : + le changement de compte analytique d'une facture ; 38-11c2 : + \
         l'acceptation de la revue PayPal)"
    );
}

/// Le visiteur du volet (c), éprouvé sur un **source synthétique** : muter les
/// fichiers de routes pour l'éprouver ne laisserait rien dans le dépôt.
#[test]
fn the_envelope_visitor_sees_calls_and_only_calls() {
    let source = r##"
        /// Le handler suivant n'appelle pas retry_with(…) : ce doc-comment est
        /// placé au-dessus de `doc_du_suivant`, pas dans le corps de `nu`.
        pub async fn nu(s: &'static str, t: &'_ str) -> Result<(), E> {
            let _octet = b';';
            let _brut = r#"} retry_with( {"#;
            retry_on_deadlock("x", || async { Ok(()) }).await
        }

        /// … retry_with(…)
        pub async fn doc_du_suivant() -> Result<(), E> {
            // retry_with(1, p, f)
            /* retry_on_deadlock("x", f) */
            let _ = "retry_with(";
            mon_retry_with(1, p, f).await
        }

        pub async fn qualifie() -> Result<(), E> {
            kesh_db::retry::retry_on_deadlock("x", f).await
        }

        pub async fn turbofish() -> Result<(), E> {
            retry_app_on_deadlock::<_, _, ()>("x", f).await
        }

        pub async fn methode() -> Result<(), E> {
            enveloppe.retry_app_on_deadlock("x", f).await
        }

        pub async fn imbrique<'a>(x: &'a str) -> Result<i64, E> {
            Ok(retry_on_deadlock_with("x", 3, || async { Ok(1) }).await.map_err(conv)?)
        }

        pub async fn dans_une_fermeture() -> Result<(), E> {
            let f = || async move { retry_app_on_deadlock("x", g).await };
            f().await
        }

        pub async fn dans_un_bloc() -> Result<(), E> {
            {
                { retry_on_deadlock("x", f).await }
            }
        }

        pub async fn ailleurs() -> Result<(), E> {
            aide().await
        }

        async fn aide() -> Result<(), E> {
            retry_app_on_deadlock("x", f).await
        }

        pub async fn primitive_seule() -> Result<(), E> {
            kesh_db::retry::retry_with("x", 3, p, f).await
        }

        pub async fn post_accept() -> Result<(), E> {
            retry_with("x", 3, p, f).await
        }

        pub async fn item_imbrique() -> Result<(), E> {
            fn interne() { retry_with("x", 3, p, f); }
            Ok(())
        }

        pub async fn deux() {}
        mod m { pub async fn deux() {} }
    "##;
    for trouve in [
        "nu",
        "qualifie",
        "turbofish",
        "methode",
        "imbrique",
        "dans_une_fermeture",
        "dans_un_bloc",
        "aide",
        "post_accept",
    ] {
        assert_eq!(
            handler_appelle_une_enveloppe(source, trouve),
            Ok(true),
            "l'appel de `{trouve}` doit être trouvé"
        );
    }
    // `primitive_seule` : la primitive `retry_with` n'est PAS une enveloppe
    // pour un handler hors de `RETRY_WITH_AUTORISE` (Story 15-5e2).
    for absent in [
        "doc_du_suivant",
        "ailleurs",
        "item_imbrique",
        "primitive_seule",
    ] {
        assert_eq!(
            handler_appelle_une_enveloppe(source, absent),
            Ok(false),
            "`{absent}` n'appelle aucune enveloppe dans son corps"
        );
    }
    assert!(
        handler_appelle_une_enveloppe(source, "introuvable").is_err(),
        "un handler absent est une erreur, pas un « non »"
    );
    assert!(
        handler_appelle_une_enveloppe(source, "deux").is_err(),
        "deux `fn` du même nom sont une erreur, pas un choix"
    );
    assert!(
        handler_appelle_une_enveloppe("fn cassé( {", "x").is_err(),
        "un source que syn ne parse pas est une erreur"
    );
}

/// Les fonctions de `src/` qui appellent une enveloppe de rejeu (ou la
/// primitive) **sans être un handler du registre** : [`Appelantes::relever`]
/// les accumule sous la forme `module::fonction`. Les modules `#[cfg(test)]`
/// sont sautés.
struct Appelantes<'a> {
    module: &'a str,
    trouvees: &'a mut BTreeSet<String>,
}

impl Appelantes<'_> {
    fn relever(&mut self, nom: &syn::Ident, corps: &syn::Block) {
        use syn::visit::Visit;
        let mut visiteur = ChercheEnveloppe {
            trouve: false,
            accepte_primitive: true,
        };
        visiteur.visit_block(corps);
        if visiteur.trouve {
            self.trouvees.insert(format!("{}::{nom}", self.module));
        }
    }
}

impl<'ast> syn::visit::Visit<'ast> for Appelantes<'_> {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.relever(&node.sig.ident, &node.block);
        syn::visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.relever(&node.sig.ident, &node.block);
        syn::visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let de_test = node.attrs.iter().any(|a| {
            a.path().is_ident("cfg")
                && a.parse_args::<syn::Ident>()
                    .is_ok_and(|condition| condition == "test")
        });
        if !de_test {
            syn::visit::visit_item_mod(self, node);
        }
    }
}

/// Story 120-9 (#1701) — les fonctions de `src/routes/` et de
/// `src/exchange_rates/recuperation.rs` qui appellent une enveloppe de rejeu
/// sans être un handler du registre sont **écrites ici**, chacune avec ses
/// routes : une appelante neuve, ou une enveloppe retirée d'une appelante,
/// fait rougir ce test.
///
/// ⚠️ Angles morts : une route neuve qui délègue à une appelante déjà listée,
/// une enveloppe hors de ces sources (`kesh-seed`), et un handler enveloppé
/// dans son propre corps que le point (vi) omettrait de nommer.
#[test]
fn les_appelantes_d_enveloppe_hors_registre_sont_ecrites() {
    use syn::visit::Visit;
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut fichiers = vec![src.join("exchange_rates/recuperation.rs")];
    let mut repertoires = vec![src.join("routes")];
    while let Some(repertoire) = repertoires.pop() {
        for entree in std::fs::read_dir(&repertoire).expect("répertoire des routes") {
            let chemin = entree.expect("entrée").path();
            if chemin.is_dir() {
                repertoires.push(chemin);
            } else if chemin.extension().is_some_and(|e| e == "rs") {
                fichiers.push(chemin);
            }
        }
    }
    let mut trouvees = BTreeSet::new();
    for chemin in &fichiers {
        let source = std::fs::read_to_string(chemin).expect("source lisible");
        let fichier = syn::parse_file(&source)
            .unwrap_or_else(|e| panic!("{} non analysable : {e}", chemin.display()));
        let module = chemin
            .file_stem()
            .and_then(|n| n.to_str())
            .expect("nom de module");
        Appelantes {
            module,
            trouvees: &mut trouvees,
        }
        .visit_file(&fichier);
    }
    for (_, identite, ..) in LIB_ROUTES.iter().chain(TEST_ENDPOINT_ROUTES) {
        trouvees.remove(*identite);
    }
    let ecrites: BTreeSet<String> = [
        // `POST /accounts/groups` (`accounts::apply_groups`).
        "accounts::apply_groups_checked",
        // `POST` des avis de cours (`exchange_rates::acknowledge_notices`).
        "exchange_rates::acquitter",
        // `POST /leases/invoices/prepare` (`lease_invoices::prepare_rent_invoices`).
        "lease_invoices::preparer",
        // `GET /payment-batches/{id}/pain001` : route de lecture, hors registre.
        "payment_batches::get_payment_batch_pain001",
        // `POST /paypal-imports`, `/wise-imports`, `/stripe-imports`, et la
        // tâche de fond de `/paypal-downloads` et `/stripe-downloads`.
        "provider_imports::import_lines",
        // La récupération des cours (`exchange_rates::fetch_rates`) et la
        // copie dans la table de la société.
        "recuperation::copier_pour",
        "recuperation::ecrire",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(
        trouvees, ecrites,
        "⛔ les appelantes d'enveloppe hors registre ont changé : nommer la route \
         au point (vi) de l'en-tête et corriger la liste"
    );
}

/// **Volet (d)** — la partition de rejeu, recomptée depuis la source, avec
/// son total (Story 15-5e1, AC4 test 6).
#[test]
fn the_replay_partition_is_what_the_story_declares() {
    let tout: Vec<_> = LIB_ROUTES.iter().chain(TEST_ENDPOINT_ROUTES).collect();
    let rejouees = tout.iter().filter(|(_, _, _, r)| *r == Rejouee).count();
    let exemptees = tout
        .iter()
        .filter(|(_, _, _, r)| matches!(r, Exemptee(_)))
        .count();
    let sans_ecriture = tout
        .iter()
        .filter(|(_, _, _, r)| *r == SansEcritureAuJournal)
        .count();

    assert_eq!(
        rejouees, 40,
        "80-5a-bis : + la validation des loyers d'un mois — 40 ; 87-3a : + la confirmation de la transition convenu ↔ reçu — 39 ; tva4b-1 : + la comptabilisation d'un décompte de TVA et son annulation — 38 ; 82-4a : + le lot de l'appariement — 36 ; 82-3b : + le lot du recodage — 35 ; 82-2a : + le geste « attributs de ligne » — 34 ; 39-11c : + l'acceptation de la revue Wise — 33 ; 40-7c : + l'acceptation de la revue Stripe — 32 ; 38-11c2 : + l'acceptation de la revue PayPal — 31 ; 36-16a : + le changement de compte analytique d'une facture — 30 ; 37-5 : + la passation de la réévaluation — 29 ; 37-3b : + la conversion entre devises — 28 ; 5 rejouées avant la 15-5e1 (write_off, accept, cancel du rapprochement, \
         complément des soldes de départ, modification d'une écriture — 15-8a) + 4 par \
         elle (validation, règlement, annulation de règlement, saisie fournisseur) + la \
         suppression d'une écriture (15-8b) + 12 par la 15-5e2 (dévalidation, avoir, \
         règlement, annulation et annulation de règlement fournisseurs, lot de \
         paiement, écriture manuelle et contre-passation, bilan d'ouverture, \
         complétion d'import, rapprochement manuel et ventilé) + le lettrage et le \
         délettrage manuels (15-1a-i) + la contre-passation au début de l'exercice \
         suivant (29-1b) ; v017-4a : − la saisie fournisseur et la complétion d'import \
         (brouillons, sans écriture au journal) + la validation et la dévalidation d'une \
         facture fournisseur — compte inchangé ; 34-2 : + la création d'un compte bancaire \
         (reclassée, elle porte un solde d'ouverture) + la saisie du solde d'ouverture d'un \
         compte existant — 27 ; 37-3b : + la conversion entre devises — 28 ; 37-5 : + la \
         passation de la réévaluation de fin d'exercice — 29 ; 36-16a : + le changement de \
         compte analytique d'une facture — 30 ; 38-11c2 : + l'acceptation de la revue \
         PayPal — 31"
    );
    assert_eq!(exemptees, 3, "full_import, /seed, /reset");
    assert_eq!(
        sans_ecriture, 192,
        "192 avec 70-1b-4 (+ 1 — le remplacement du prix daté du jour) — 191 avec 70-1a (+ 2 — l'ajout et le retrait d'un prix daté) — 189 à la réunion des loyers et de la v0.32.0 (80-6 : + 1 — la case des loyers et des baux ; 80-5a : + 1 — le lot des factures de loyer ; 80-4a : + 10 — les immeubles et leurs objets ; 80-1a : + 4 — la fiche de bail) — 173 avec #2304 (+ 1 — la réactivation d'un contact) — 172 avec 115-1 (+ 1 — le PDF d'origine d'une facture) — 171 avec 41-4a (+ 3 — joindre une pièce à une écriture, la rattacher et l'effacer) — 168 à la jonction des Epics 86 et 87 (87-5a : + 3 — la saisie, la modification et la suppression d'un acompte de TVA) — 165 à la fusion de l'Epic 85 repris, v0.27.0 (tva4b-3 : + 1 — la référence RF et le montant à payer d'un décompte de TVA déposé) — 164 avec 86-1b (+ 6 — les activités TVA, leurs taux nets et la confirmation des codes d'activité) — 158 avec 84-6a (+ 1 — une pièce jointe à un décompte de TVA déposé) — 157 à la fusion de la v0.26.0 dans l'Epic 84 (96-6 : + 1 — l'IDE de la société) — 156 avec 84-4a (+ 2 — la réouverture et le rectificatif d'un décompte de TVA) — 154 avec 84-3a (+ 3 — la création, le dépôt et la suppression d'un décompte de TVA) — 151 à la fusion de la v0.25.0 (90-3 : + 1 — la route de test qui retire le compte des frais ; 89-1 : + 2 — la libération d'une facture d'un lot et l'annulation d'un lot téléchargé) — 148 avant ; 146 routes de lib.rs (82-3a : + 1 — le lot des codes TVA par défaut) — 145 avant (82-1a : + 1 — l'assistant de TVA) — 144 avant (88-1a : + 2 — la pose et la levée d'un gel de compte, unie par la fusion de l'Epic 88) — 142 avant (tva1-3 : + 5 — la création, la modification et la suppression d'une inscription au registre de la TVA, le réglage et la suppression d'une année de TVA) — 137 avant (tva1-1a : + 4 — la création, la modification et la suppression d'un code TVA, l'installation du jeu suisse) — 133 avant (66-1a : + 1 — l'e-mail d'essai) — 132 avant (46-5a : + 1 — la création de groupes du plan) — 131 avant (40-8b : + 1 — le téléchargement par l'API Stripe, uni par la propagation d'epic/40-stripe) — 130 avant (39-11b : + 1 — l'import des relevés Wise ; 40-7b : + 1 — l'import du rapport Stripe, unis à l'intégration des Epics 39 et 40) — 128 avant (38-12a : + 1 — le téléchargement par l'API PayPal) — 127 avant (38-11b : + 1 — l'import du CSV PayPal) — 126 avant (v0190-nom-societe : + 1 — le nom de la société, unie à l'Epic 37 par l'intégration de la 0.19.0) — 125 avant (37-5 : + 1 — l'aperçu de la réévaluation de fin d'exercice) — 124 avant (37-2 : + 5 — la récupération des cours de change, la saisie et le ↑ d'un cours retenu, l'acquittement des corrections, les genres d'un exercice) — 119 avant (37-1 : + 1 — le réglage multi-devises de la société) — 118 avant (34-2 : − 1 — la création d'un compte bancaire, reclassée \
         `Rejouee`) — 119 avant (33-5 : + 1 — l'adresse de la société ; v0172-session : + 2 — le réglage de la durée d'inactivité \
         et le battement d'activité ; v017-4a : + 4 — la saisie fournisseur et la complétion \
         d'import reclassées, le `PUT` et le `DELETE` d'un brouillon) — 112 avant \
         (la remise à zéro y est entrée, 15-7b2 ; la suppression d'un \
         import, 27-1 ; l'annulation d'un rejet, 28-5a ; la clôture et la réouverture d'un \
         compte bancaire, 28-4a ; le rattachement d'une transaction à un règlement, 29-8 ; \
         le rattachement et le détachement d'un document fournisseur, 30-2c ; le réglage et \
         « Sauvegarder maintenant » de la sauvegarde automatique, 31-1c ; les quatre routes \
         mutantes des clés et des réglages du serveur MCP, 32-5c ; + 1 : `/mcp`, 32-6a ; la \
         décision d'un envoi du serveur MCP, 32-8b ; les cinq routes mutantes des prompts \
         du serveur MCP, 32-10a-iii ; le rattachement d'une transaction à une écriture, \
         v017-3a ; l'aperçu et la création de la saisie manuelle d'un relevé, v016-2a), \
         plus /password-reset-token et /exchange-rates/source (37-2) de test_endpoints.rs"
    );
    assert_eq!(rejouees + exemptees + sans_ecriture, tout.len());
    // Story v017-4a (#849) : 141 → 145 (quatre routes de la facture fournisseur).
    // Story v0172-session (#876, #891) : 145 → 147 (le réglage de la durée
    // d'inactivité, le battement d'activité).
    // Story 33-5 (#909) : 147 → 148 (l'adresse de la société).
    // Story 34-2 (#533) : 148 → 149 (le solde d'ouverture d'un compte existant).
    // Story 37-1 : 149 → 150 (le réglage multi-devises de la société).
    // Story 37-2 : 150 → 156 (la récupération des cours de change ; le
    // pilotage de la source factice, endpoint de test ; la saisie et le ↑ d'un
    // cours retenu, l'acquittement des corrections, les genres d'un exercice).
    // Story 37-3b : 156 → 157 (la conversion entre devises).
    // Story 37-5 : 157 → 159 (l'aperçu et la passation de la réévaluation).
    // Story v0190-nom-societe (#1097), unie à l'Epic 37 par l'intégration de la
    // 0.19.0 : 159 → 160 (le nom de la société).
    // Story 36-16a (#1167, 42-1), unie par l'intégration de la 0.19.0 : 160 → 161
    // (le changement de compte analytique d'une facture).
    // Story 38-11b (Epic 38) : 161 → 162 (l'import du CSV PayPal).
    // Story 39-11b (Epic 39) : 162 → 163 (l'import des relevés Wise).
    // Story 38-12a (Epic 38, phase 2) : 163 → 164 (le téléchargement par l'API
    // PayPal).
    // Story 38-11c2 (Epic 38) : 163 → 164 (l'acceptation de la revue PayPal).
    // Story 40-7b (Epic 40), unie à la 38-11c2 par la 40-7c : 164 → 165 (l'import du
    // rapport Stripe).
    // Story 40-7c (Epic 40) : 165 → 166 (l'acceptation de la revue Stripe).
    // Story 39-11b (Epic 39), unie à la 40-7c par l'intégration des Epics 39 et 40 :
    // 166 → 167 (l'import des relevés Wise).
    // Story 39-11c (Epic 39), unie à l'intégration des Epics 39 et 40 :
    // 167 → 168 (l'acceptation de la revue Wise).
    // Story 40-8b (Epic 40, phase 2), unie par la propagation d'epic/40-stripe :
    // 168 → 169 (le téléchargement par l'API Stripe).
    // Story 46-5a (Epic 46) : 169 → 170 (la création de groupes du plan).
    // Story 66-1a (Epic 66) : 170 → 171 (l'e-mail d'essai).
    // Story tva1-1a (Epic TVA-1) : 171 → 175 (les quatre mutations des codes TVA).
    // Story tva1-3 (Epic TVA-1) : 175 → 180 (les cinq mutations des réglages TVA).
    // Story 88-1a (Epic 88), unie par la fusion de l'Epic 88 : 180 → 182 (la pose
    // et la levée d'un gel de compte).
    // Story 82-1a (Epic 82) : 182 → 183 (l'assistant de TVA).
    // Story 82-2a (Epic 82) : 183 → 184 (le geste « attributs de ligne »).
    // Story 82-3a (Epic 82) : 184 → 185 (le lot des codes TVA par défaut).
    // Story 82-3b (Epic 82) : 185 → 186 (le lot du recodage).
    // Story 82-4a (Epic 82) : 186 → 187 (le lot de l'appariement).
    // Story 89-1 (Epic 89), unie par la fusion de la v0.25.0 : 187 → 189 (la
    // libération d'une facture d'un lot, l'annulation d'un lot téléchargé).
    // Story 90-3 (#1876), unie de même : 189 → 190 (la route de test qui retire le
    // compte des frais).
    // Story 84-3a (Epic 84) : 190 → 193 (la création, le dépôt et la suppression
    // d'un décompte de TVA).
    // Story 84-4a (Epic 84) : 193 → 195 (la réouverture et le rectificatif d'un
    // décompte de TVA).
    // Story 96-6 (#1959), unie par la fusion de la v0.26.0 dans l'Epic 84 : 195 → 196
    // (l'IDE de la société).
    // Story 84-6a (Epic 84) : 196 → 197 (une pièce jointe à un décompte de TVA
    // déposé).
    // Story tva4b-1 (Epic TVA-4b) : 197 → 199 (comptabiliser un décompte de TVA
    // déposé, et annuler la comptabilisation).
    // Story tva4b-3 (Epic TVA-4b) : 199 → 200 (la référence RF et le montant à
    // payer d'un décompte déposé).
    // Story 86-1b (Epic 86) : 200 → 206 (activités TVA, taux nets, confirmation
    // des codes d'activité).
    // Story 87-5a (Epic 87) : 206 → 209 (la saisie, la modification et la
    // suppression d'un acompte de TVA).
    // Story 87-3a (Epic 87) : 209 → 210 (la confirmation de la transition convenu
    // ↔ reçu).
    // Story 41-4a (Epic 41) : 210 → 213 (joindre une pièce à une écriture, la
    // rattacher et l'effacer).
    // Story 115-1 (Epic 115) : 213 → 214 (le PDF d'origine d'une facture).
    // #2304, unie par la fusion de la v0.31.0 : 214 → 215 (la réactivation d'un contact).
    // Loyers et v0.32.0 réunis : 215 → 232 (80-1a : + 4 ; 80-4a : + 10 ; 80-5a : + 1 ;
    // 80-5a-bis : + 1 ; 80-6 : + 1).
    // Story 70-1a (Epic 70) : 232 → 234 (l'ajout et le retrait d'un prix daté).
    // Story 70-1b-4 (Epic 70) : 234 → 235 (le remplacement du prix daté du jour).
    assert_eq!(tout.len(), 235);
}

/// Visiteur `syn` d'un fichier de routes : relève chaque appel à la primitive
/// [`PRIMITIVE`] — `ExprCall` dont le chemin se termine par ce nom, ou
/// `ExprMethodCall` de ce nom —, avec le nom de la **fonction** (libre ou
/// méthode) qui le contient au plus près. Un appel hors de toute fonction
/// (initialiseur de `const`, `static`) est relevé sous `<hors fonction>`.
#[derive(Default)]
struct ChercheLaPrimitive {
    pile: Vec<String>,
    appels: Vec<String>,
}

impl ChercheLaPrimitive {
    fn releve(&mut self) {
        let fonction = self
            .pile
            .last()
            .cloned()
            .unwrap_or_else(|| "<hors fonction>".to_string());
        self.appels.push(fonction);
    }
}

impl<'ast> syn::visit::Visit<'ast> for ChercheLaPrimitive {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.pile.push(node.sig.ident.to_string());
        syn::visit::visit_item_fn(self, node);
        self.pile.pop();
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.pile.push(node.sig.ident.to_string());
        syn::visit::visit_impl_item_fn(self, node);
        self.pile.pop();
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(chemin) = &*node.func
            && let Some(dernier) = chemin.path.segments.last()
            && dernier.ident == PRIMITIVE
        {
            self.releve();
        }
        syn::visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if node.method == PRIMITIVE {
            self.releve();
        }
        syn::visit::visit_expr_method_call(self, node);
    }
}

/// Les fonctions d'un source qui appellent la primitive, une entrée par appel.
fn appels_de_la_primitive(source: &str) -> Result<Vec<String>, String> {
    use syn::visit::Visit;
    let fichier = syn::parse_file(source).map_err(|e| format!("source non analysable : {e}"))?;
    let mut visiteur = ChercheLaPrimitive::default();
    visiteur.visit_file(&fichier);
    Ok(visiteur.appels)
}

/// **Volet (c bis)** — Story 15-5e2 (finding F6-5) : aucun fichier de
/// `src/routes/` n'appelle la primitive `retry_with` hors des fonctions de
/// [`RETRY_WITH_AUTORISE`], **quel que soit le statut de la route** — le volet
/// (c) n'examine que les routes `Rejouee`, et une route
/// `SansEcritureAuJournal` (`onboarding::finalize`) pourrait sinon revenir à
/// un `retry_with` à prédicat écrit en ligne sans que rien ne rougisse.
///
/// Il échoue aussi si une fonction de [`RETRY_WITH_AUTORISE`] n'appelle plus
/// la primitive : la liste ne doit pas survivre à son objet.
///
/// ⛔ Ce qu'il ne voit pas — alias `use … as`, appel dans une macro, appel
/// hors de `src/routes/`, exemption par le seul nom de fonction — est écrit au
/// point (vii) du doc-comment du module.
#[test]
fn no_route_calls_retry_with_except_post_accept() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes");
    let mut fichiers: Vec<std::path::PathBuf> = Vec::new();
    let mut a_voir = vec![racine.clone()];
    while let Some(dossier) = a_voir.pop() {
        for entree in std::fs::read_dir(&dossier)
            .unwrap_or_else(|e| panic!("{} illisible : {e}", dossier.display()))
        {
            let chemin = entree.expect("entrée de répertoire").path();
            if chemin.is_dir() {
                a_voir.push(chemin);
            } else if chemin.extension().is_some_and(|x| x == "rs") {
                fichiers.push(chemin);
            }
        }
    }
    fichiers.sort();
    assert!(
        fichiers.len() > 10,
        "⛔ le balayage de src/routes/ n'a trouvé que {} fichier(s) — c'est le \
         détecteur qui est cassé",
        fichiers.len()
    );

    let mut interdits: Vec<String> = Vec::new();
    let mut autorises_vus: BTreeSet<String> = BTreeSet::new();
    for chemin in &fichiers {
        let source = std::fs::read_to_string(chemin)
            .unwrap_or_else(|e| panic!("{} illisible : {e}", chemin.display()));
        let appels = appels_de_la_primitive(&source)
            .unwrap_or_else(|e| panic!("{} : {e}", chemin.display()));
        let nom_fichier = chemin
            .strip_prefix(&racine)
            .unwrap_or(chemin)
            .display()
            .to_string();
        for fonction in appels {
            if RETRY_WITH_AUTORISE.contains(&fonction.as_str()) {
                autorises_vus.insert(fonction);
            } else {
                interdits.push(format!("{nom_fichier} : fn {fonction}"));
            }
        }
    }
    assert!(
        interdits.is_empty(),
        "⛔ appel(s) direct(s) à la primitive `{PRIMITIVE}` hors de \
         {RETRY_WITH_AUTORISE:?} : {interdits:?}\n\n\
         Passer par une enveloppe — `kesh_db::retry::retry_on_deadlock` (erreur \
         `DbError`) ou `kesh_api::retry::retry_app_on_deadlock` (erreur \
         `AppError`) —, qui porte le prédicat d'interblocage au lieu de le \
         réécrire en ligne (Story 15-5e2)."
    );
    let manquants: Vec<&&str> = RETRY_WITH_AUTORISE
        .iter()
        .filter(|f| !autorises_vus.contains(**f))
        .collect();
    assert!(
        manquants.is_empty(),
        "⛔ {manquants:?} figure(nt) à RETRY_WITH_AUTORISE mais n'appelle(nt) plus \
         `{PRIMITIVE}` : retirer l'entrée — la liste ne survit pas à son objet"
    );
}

/// Le visiteur du volet (c bis), éprouvé sur un source synthétique.
#[test]
fn the_primitive_visitor_names_the_enclosing_function() {
    let source = r#"
        /// retry_with( dans un doc-comment
        pub async fn propre() -> Result<(), E> {
            // retry_with(1, p, f)
            let _ = "retry_with(";
            retry_app_on_deadlock("x", f).await
        }

        pub async fn fautive() -> Result<(), E> {
            let g = || async { kesh_db::retry::retry_with("x", 3, p, f).await };
            g().await
        }

        impl T {
            async fn methode(&self) -> Result<(), E> {
                self.retry_with("x", 3, p, f).await
            }
        }

        pub async fn post_accept() -> Result<(), E> {
            retry_with("x", 3, p, f).await
        }
    "#;
    assert_eq!(
        appels_de_la_primitive(source),
        Ok(vec![
            "fautive".to_string(),
            "methode".to_string(),
            "post_accept".to_string(),
        ])
    );
    assert!(appels_de_la_primitive("fn cassé( {").is_err());
}
