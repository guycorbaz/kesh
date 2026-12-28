# Story 87-5a : Les acomptes du décompte annuel, côté serveur

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception). Fiche écrite le 2026-12-10 en
mode non interactif, en même temps que les fiches 87-4 et 87-5b, qui peuvent encore bouger : elle s'appuie sur les
**noms partagés** du fichier d'epic (`_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md`) et écrit à
la section « Dépendances » ce qu'elle attend de chacune et des Epics 83, 84, 85, 86 et 104, pour que la validation
le recontrôle. Story découpée au kickoff : elle ne se découpe pas davantage (voir « Dérogation à la règle de
splitting »). **Porte la migration de l'epic** (C-0-2). Les choix sont sous « Choix autonomes et questions produit »
(`C-5a-k`, `Q-5a-k`), à reporter au registre par l'orchestrateur. **Développement après 87-4** dans `epic/tva-7-recu`
(C-0-1) ; les Epics 104 (ex-TVA-4b) et 85 y sont repris depuis le 2026-12-17 (fusions `8fc4dc290`, `a3e000764`) : la
fiche se branche sur leur code. Les doc-comments du code de l'Epic 104 disent encore « Story tva4b-k » ; ses fiches se
nomment `104-k`.*

## Story

En tant que **comptable ou administrateur d'une société assujettie au décompte annuel**,
je veux **saisir les acomptes que l'AFC me facture (montant, échéance, référence RF, note), les voir proposés au
rapprochement bancaire quand je les paie — le paiement écrivant banque ↔ compte de décompte TVA et marquant
l'acompte payé —, et lire sur le décompte annuel ce qui reste à payer une fois les acomptes payés imputés, avec un
avertissement quand les acomptes paraissent trop bas au regard de la révocation du décompte annuel**,
afin que **les acomptes suivent le chemin ordinaire du rapprochement, s'imputent d'eux-mêmes sur le solde du compte
de décompte, et que je sache ce que je dois encore à l'AFC sans calcul à part**.

## Contexte

- **Ligne du fichier d'epic** : « migration de l'epic (`vat_instalments`) ; routes des acomptes (saisie, modification,
  suppression d'un acompte non payé) ; cible « acompte » de la proposition `vat_liability` (Epic 104) ;
  `payment_entry_id` ; imputation : reste à payer du décompte annuel ; avertissement de révocation (moins de 50 % de
  l'impôt, 35 % en TDFN) ; audit ; RBAC ». Dépend de 87-4 et de 104-4. Principe 7 : « Les acomptes facturés par
  l'AFC se saisissent, se paient contre le compte de décompte par la proposition `vat_liability` de l'Epic 104, et
  s'imputent d'eux-mêmes sur le décompte annuel (solde du compte de décompte) ; Kesh avertit quand ils paraissent trop
  bas au regard de la révocation (Info TVA 15, ch. 2.1.5). »
- **Noms partagés** (fait foi) : migration `crates/kesh-db/migrations/20261219000001_vat_instalments.sql`, table
  `vat_instalments` (`id`, `company_id`, `year`, `sequence` 1 à 3, `due_date`, `amount` positif, `rf_reference` même
  forme que `vat_returns.rf_reference`, `payment_entry_id` FK `journal_entries` `ON DELETE RESTRICT`, `note`,
  `version`, `created_at`, `created_by`, `updated_at` ; unicité `(company_id, year, sequence)`), DDL seul ; routes
  `GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` ; refus `409 VAT_INSTALMENT_PAID`,
  `404 VAT_INSTALMENT_NOT_FOUND` ; audit `vat_instalment.created`, `.updated`, `.deleted`, `.paid`,
  `.payment_cancelled`.
- **Conception** § 6.3 : « Décompte annuel avec acomptes — `vat_instalments` … les acomptes facturés par l'AFC se
  saisissent : un quart de l'impôt attendu aux 30 mai, 30 août et 30 novembre en effective ; une moitié au 30 août en
  TDFN (art. 86a LTVA) ; ils se paient contre le compte de décompte, et le décompte annuel les impute ; Kesh avertit
  quand les acomptes paraissent trop bas au regard de la révocation. » § 0 principe 5 (refuser l'impossible, avertir
  sur le discutable), principe 6 (un appariement propose, il ne crée jamais).
- **Droit** (`droit-tva.md` § 3.2) : l'AFC fixe et facture les acomptes sur la base de l'impôt de la période
  précédente ; minimum 500 CHF (1 000 en TDFN) ; ils s'imputent sur le décompte annuel (art. 86a al. 7) ; un retard
  fait courir l'intérêt moratoire (art. 87 al. 1bis) ; **révocation** (Info TVA 15, ch. 2.1.5) dès la période d'après
  si les acomptes sont trop réduits : moins de 50 % de l'impôt, moins de 35 % en TDFN.
- **Registre** : C-0-1 (développement après la reprise de l'Epic 104), C-0-2 (une seule migration, ici), Q-0-4
  (avertissement quand la somme des acomptes de l'année est inférieure à 50 % de l'impôt du décompte annuel, 35 % en
  TDFN ; signalé, jamais bloquant).

### Ce qui existe et se réemploie (DRY), lu au code

Sur cette branche (`epic/tva-7-recu`, lignes relues à la tête `c7572284d`) :

- **Le modèle de la table** : `crates/kesh-db/migrations/20261211000001_vat_returns.sql` — en-tête (a) à (f) (non
  breaking, P7, SQL qui défait, fenêtre d'import, DDL non transactionnel, contraintes jouées à T0), contraintes
  nommées `fk_…`, `chk_…`, `uq_…`, `BINARY` dans les `CHECK` de chaînes, `chk_vat_returns_rf_reference`
  (`:118-119`, `^RF[0-9]{2}[0-9A-Z]{1,21}$`), `chk_vat_returns_year` (`BETWEEN 1000 AND 9999`), colonnes
  `version INT NOT NULL DEFAULT 0`, `created_at`/`updated_at` `DATETIME(3)`.
- **Les points de contact d'une table neuve**, tels que 84-1 les a tenus (`84-1-schema-persistance.md`, AC-9, AC-10,
  AC-13) : `crates/kesh-db/src/backup.rs` (`TABLES_TO_TRUNCATE` `:46-139`, `vat_returns` à `:69` ;
  `ABSENCES_ADMISES_EPIC_37`, entrées 84-1 `:289-301`) ; `crates/kesh-api/tests/admin_full_import_e2e.rs` (tests
  `full_import_round_trip_keeps_the_vat_returns`, `…_without_vat_returns_leaves_them_empty`, `:6691`, `:6810`) ;
  `admin_full_export_e2e.rs:253-280` (nombre de `data/*.ndjson`) ; `onboarding_audit_e2e.rs:2112`
  (`EMPTY_BEFORE_RESET`) ; `crates/kesh-db/tests/migrations_fresh_install.rs:65` ;
  `crates/kesh-api/src/pre_upgrade_backup/tests.rs:58` (`TABLES_EN_ATTENTE`) ; `exports/global.rs:178` et
  `exports/csv_tables.rs:1207-1280` (`serialize_vat_returns_csv`), `:3631`, `:3730` (sérialiseur et ses tests) ;
  `crates/kesh-db/tests/journal_entries_modification.rs` (`REFERENCES_TRIEES`, `:49`, références vers `journal_entries`
  triées, `vat_returns` à `:85-88`) ;
  `crates/kesh-db/tests/migrations_upgrade_path.rs` (`assert_eq!(total, …)`, P6) ; squash
  `crates/kesh-db/test-schema/0001_schema_squash.sql` (régénéré par `scripts/regen-test-schema.sh`, garde
  `test_schema_guard.rs`) ; `crates/kesh-db/migrations.sha384` ; `docs/migrations-idempotence-audit.md`
  (`## Table d'audit (110 migrations)` à la reprise de l'Epic 85, recompté à l'étape 0 : l'Epic 86, s'il est repris
  avant, en ajoute une).
- **L'ordre des verrous** des décomptes (doc-comment de tête de `crates/kesh-db/src/repositories/vat_returns.rs` :
  sentinelle `companies` → `vat_years` → exercices → versions `vat_returns` → écritures ; « un geste saute les rangs
  qui ne le concernent pas, il ne les inverse jamais ») ; `acquire_company_sentinel_lock`
  (`repositories/bank_accounts.rs`, importé par `vat_returns.rs:92`).
- **Le réglage de l'année** : `vat_settings::load_for_company_on`, `ReglageAnnee` (`kesh-core/.../vat_settings.rs:326`),
  `VatMethod` (`vat_codes.rs:120`), `VatPeriodicity::Yearly`.
- **Les acomptes légaux** : 87-4 (fiche sœur) pose dans `kesh-core/src/accounting/vat_calendar.rs` `ACOMPTES_EFFECTIVE`,
  `ACOMPTES_TDFN`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`, `acomptes_attendus(reglage)`, `statut_d_acompte` —
  réemployés ici, jamais redéfinis (D-4).
- **L'audit** : `NewAuditLogEntry::for_actor(user_id, actor_api_key_id, action, …)`
  (`crates/kesh-db/src/entities/audit_log.rs:238`) — la clé d'API nommée ; `crates/kesh-api/src/audit_labels.rs`
  (`ACTIONS`, liste triée, `vat_return.*` `:264-268` ; `message_key`) ; registre
  `crates/kesh-api/tests/audit_route_registry.rs` (lignes `vat_returns::…` `:581-608`, décompte des routes rejouées
  au doc-comment de tête, point (vi), `:183-`).
- **Les rôles** : `EXIGENCE_DEPOSER` (`services/depots_tva.rs:84`, `Role::Comptable`) et `EXIGENCE_LIRE_DEPOT`
  pour les décomptes ; routes d'écriture sous `comptable_routes` (`lib.rs`, autour de `:776`), lectures aux routes
  authentifiées (`lib.rs:1550-1575`).
- **Les erreurs** : `DbError::OptimisticLockConflict` → `409 OPTIMISTIC_LOCK_CONFLICT` (`errors.rs:7512`) ;
  `AppError::VatReturnNotFound` (`errors.rs:1143`, `:5840`) comme patron d'un `404` codé ; notices
  `Notice { code, params, message }` (`services/depots_tva.rs:1513`).
- **Le garde des dates reçues** : `crates/kesh-api/tests/dates_recues_garde.rs` — tout champ daté d'un corps
  `Deserialize` porte `dates_recues::` (ou une exception motivée).

De l'Epic 104, **repris dans la branche** (code lu à l'étape 0 du 2026-12-17 ; les fiches `104-k` en donnent les motifs) :

- **104-4** (`104-4-paiement-rapprochement-serveur.md`, AC-1, « Epic 87 » des Dépendances) : module
  `crates/kesh-db/src/repositories/vat_liabilities.rs`, `enum VatLiabilityTarget { Return { vat_return_id } }` dont
  le doc-comment annonce « Epic 87 : ajoute `Instalment { vat_instalment_id: i64 }` (table `vat_instalments`, colonne
  `payment_entry_id`) — aucune route neuve, aucun autre site » ; six fonctions à `match` exhaustif sans `_`
  (`facts_of`, `find_payable`, `lock_payable_in_tx`, `mark_paid_in_tx`, `find_by_payment_entry`, `clear_payment_in_tx` ;
  la fiche de 104-4 n'en comptait que cinq, `facts_of` est venu au code) et les autres `match` listés à l'AC-12 ;
  `PayableVatLiability { target, rf_reference, amount_due, facts: PayableFacts }` ; noms d'audit par cible
  (`entity_type()`, `paid_action()`, `payment_cancelled_action()`) ; JSON `{ "kind": "vat_return", "id" }` — « L'Epic 87
  n'ajoute qu'une valeur de `kind` (`vat_instalment`) » ; note pure `propose_vat_liabilities`
  (`kesh-reconciliation/src/vat_liability.rs`) ; acceptation `accept_one_vat_liability`
  (`routes/reconciliation_vat.rs`) ; annulation `ReconciliationKind::VatLiability { target }` ; inventaire AC-16 (a)
  des écrivains de `payment_entry_id` ; libellé d'écriture dans la langue comptable (AC-19).
- **104-3** : `CreditorReference::parse` (`kesh-core/src/types/creditor_reference.rs`) — « `vat_instalments.rf_reference`
  réemploiera `CreditorReference` » ; `montant_de_comparaison(kind, instantané, instantané remplacé, acomptes_payes:
  Option<Decimal>) -> Comparaison { basis, computed_amount_due, period_total, instalments_paid }` (`kesh-core/src/accounting/vat_payment.rs`) — « le reste à payer d'un
  décompte annuel avec acomptes prolongera `montant_de_comparaison`, seule définition » (104-3 a depuis posé l'argument `acomptes_payes` et sa branche `Some`, C-3-20 : 87-5a l'appelle, AC-5) ; notices
  `VAT_AMOUNT_DUE_DIFFERS`, `notices_du_montant`.
- **104-1** : `vat_returns.payment_entry_id`, compte de rôle `VatSettlement` et son aide.
- **104-5** : panneau *Paiement* de l'écran du décompte, `paymentStatus` (D-2 (c)).
- **Le point d'entrée réel du montant de comparaison** (`crates/kesh-api/src/services/paiement_tva.rs`) :
  `montant_de_comparaison` n'a qu'**un** appelant, `comparaison_de(v, remplacee)` (`:101-113`), qui lui passe **`None` en
  dur** et n'a pas de paramètre d'acomptes. `comparaison_de` a trois appelants : le détail (`depots_tva.rs:889`, d'où
  `paymentDueDate`, `paymentStatus` et `interestFrom` par `echeance_et_statut`, `paiement_tva.rs:176-209`) ;
  `comparaison_lue` (`paiement_tva.rs:368`, la proposition lue du PDF) ; `PUT …/payment` (`routes/vat_returns.rs:1499`,
  notices et trace `vat_return.payment_set`, `:1520-1522`). 87-4 (C-4-22) extrait le bloc du détail en
  `paiement_tva::paiement_de_la_version(v, remplacee, aujourd_hui)`, que le détail **et l'échéancier** appellent (87-5a
  l'étend du total des acomptes payés de l'année, signatures cibles à l'AC-10). En
  revanche, `ResumeDuDepot.computed_amount_due` (`depots_tva.rs:640`) et `DetailDuDepot.computed_amount_due` (`:921`)
  appellent `montant_calcule` (`:110`), l'impôt de la version — le **total** pour un rectificatif, contrat de
  `GET /vat-returns` (`docs/api-external.md` § « Les décomptes déposés ») —, non la comparaison (delta).
- **`verrouiller_exercices_du_paiement`** existe déjà, `pub`, à la signature attendue (`repositories/vat_returns.rs:186-200`,
  doc-comment « Interface de l'Epic 87 (acompte : rang 3 sans le rang 4 de l'année) ») : 87-5a l'appelle, elle ne l'extrait pas.

### Ce qui manque

Aucune table, aucune route, aucune cible de paiement pour un acompte ; le décompte annuel ne connaît pas les acomptes
payés (`computed_amount_due` de 104-3 compare le montant confirmé à l'impôt entier) ; l'échéancier (87-4) n'affiche
que les acomptes légaux.

## Acceptance Criteria

### A. La migration

**AC-1 — `20261219000001_vat_instalments.sql`, DDL seul.** Une `CREATE TABLE vat_instalments` :

| Colonne | Type | Contraintes |
|---|---|---|
| `id` | `BIGINT NOT NULL AUTO_INCREMENT` | `PRIMARY KEY` |
| `company_id` | `BIGINT NOT NULL` | `fk_vat_instalments_company` → `companies(id)` `ON DELETE RESTRICT` |
| `year` | `SMALLINT NOT NULL` (comme `vat_returns.year`) | `chk_vat_instalments_year` `BETWEEN 1000 AND 9999` |
| `sequence` | `TINYINT NOT NULL` | `chk_vat_instalments_sequence` `BETWEEN 1 AND 3` |
| `due_date` | `DATE NOT NULL` | — |
| `amount` | `DECIMAL(19,4) NOT NULL` | `chk_vat_instalments_amount` `amount > 0` |
| `rf_reference` | `VARCHAR(25) NULL` | `chk_vat_instalments_rf_reference` : la forme de `chk_vat_returns_rf_reference`, recopiée **à l'octet** (test T-2 qui compare les deux expressions lues dans `information_schema.CHECK_CONSTRAINTS`) |
| `payment_entry_id` | `BIGINT NULL` | `fk_vat_instalments_payment_entry` → `journal_entries(id)` `ON DELETE RESTRICT` ; `uq_vat_instalments_payment_entry UNIQUE` (une écriture paie un acompte au plus) |
| `note` | `VARCHAR(500) NULL` | `chk_vat_instalments_note` `note IS NULL OR CHAR_LENGTH(TRIM(note)) > 0` |
| `version` | `INT NOT NULL DEFAULT 0` | verrou optimiste |
| `created_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3)` | — |
| `created_by` | `BIGINT NOT NULL` | `fk_vat_instalments_created_by` → `users(id)` `ON DELETE RESTRICT` |
| `updated_at` | `DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3)` | — |

`uq_vat_instalments_slot UNIQUE (company_id, year, sequence)` ; `idx_vat_instalments_company_due (company_id,
due_date)` (lecture des cibles payables, AC-12). `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci`.
En-tête sur le patron de 84-1 : (a) non breaking (une `CREATE TABLE`, P3 sans opération de la liste,
`kesh_version_min_required` inchangé, aucun bump) ; (b) P7 : DDL seul, rien à trier ; (c) le SQL qui la défait
(`DROP TABLE vat_instalments; DELETE FROM _sqlx_migrations WHERE version = 20261219000001;`) ; (d) fenêtre d'import :
absence admise ; (e) DDL non transactionnel ; (f) contraintes jouées à T0 sur une base jetable MariaDB 10.11 (AC-1 bis).
Commentaires de colonnes en français. ⚠️ **P8** : réversible jusqu'à la fusion de 87-5a dans la branche d'epic, plus
jamais ensuite (pas même un commentaire).

**AC-1 bis — T0 des contraintes.** Avant tout code, chaque contrainte est jouée sur une base jetable (insertion
valide ; `amount = 0` ; `sequence = 4` ; RF minuscule ; note blanche ; doublon `(company_id, year, sequence)` ;
même `payment_entry_id` sur deux lignes ; suppression d'une écriture référencée) et le résultat est écrit au Change
Log.

**AC-2 — Les gardes de migration** (recomptées depuis la source, jamais additionnées) :
1. squash régénéré par `scripts/regen-test-schema.sh` ; `test_schema_guard.rs` vert ;
2. `docs/migrations-idempotence-audit.md` : ligne `20261219000001_vat_instalments.sql` (verdict `tracked-by-sqlx`,
   `CREATE TABLE` sans `IF NOT EXISTS`, DDL seul ⇒ ni registre ni exemption, absence admise, non breaking, Story 87-5a),
   en-tête et ligne `Total` recomptés (`ls crates/kesh-db/migrations/*.sql | wc -l` = `grep -c '^| \`20'
   docs/migrations-idempotence-audit.md`), compteurs de partition recomptés ;
3. `crates/kesh-db/migrations.sha384` : une ligne ajoutée (`sha384sum` du fichier final) ;
4. **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relancé, chaque site inspecté et listé au
   Change Log ; `migrations_upgrade_path.rs` : `assert_eq!(total, N)` relevé du même pas, ligne d'historique
   « Story 87-5a : … » ;
5. **Ordre** (décision de l'orchestrateur du 2026-12-17, migration renommée) : `20261219000001_vat_instalments.sql` est
   **postérieure** à toutes celles des epics voisins — Epic 85 `20261214000001_vat_documents.sql` et
   `20261217000001_invoice_reverse_charge.sql`, Epic 104 `20261215000001_vat_return_payment.sql`, Epic 86
   `20261218000001_vat_activities.sql` (antérieure désormais). Aucune ne référence les tables des autres : l'ordre n'a pas
   d'autre enjeu que les tests positionnels du P6. Contrôlé à l'étape 0 (`ls crates/kesh-db/migrations | tail` : 87-5a la
   dernière ; si une migration d'un autre epic la dépasse à l'intégration, le renommage se décide alors, P8 compris) et
   rejoué à l'intégration (`CLAUDE.md` § *Fusions*). *(La garde sur `Migrator::run` pour une migration plus ancienne que
   la dernière appliquée, écrite quand l'Epic 86 était postérieur, n'a plus d'objet sous ce nom.)*

**AC-3 — Sauvegarde, import, remise à zéro, export.** (patron 84-1 AC-9 et AC-10)
1. `backup.rs`, `TABLES_TO_TRUNCATE` : `vat_instalments`, avec son commentaire, **avant** `journal_entry_lines` et
   `journal_entries` (elle référence `journal_entries`), à côté des tables de 84-1 ;
   `backup_inventory_matches_schema` et `reset_partition_is_guarded_by_the_schema` verts ;
2. `ABSENCES_ADMISES_EPIC_37` : `Absence::Table("vat_instalments")`, `migration: 20261219000001`, commentaire
   « Story 87-5a — une sauvegarde antérieure se réimporte sans acompte » ; `registry_entries_are_within_import_window`
   vert ;
3. `admin_full_import_e2e.rs` : `full_import_round_trip_keeps_the_vat_instalments` (deux acomptes dont un payé —
   écriture et transaction rapprochée comprises —, note, RF ; aller-retour identique colonne par colonne) et
   `full_import_of_a_backup_without_vat_instalments_leaves_it_empty` ;
4. comptes et listes relevés : `admin_full_export_e2e.rs` (nombre de `data/*.ndjson` + 1, message complété),
   `onboarding_audit_e2e.rs` (`EMPTY_BEFORE_RESET` + la table), `migrations_fresh_install.rs` (+ la table),
   `pre_upgrade_backup/tests.rs` (`TABLES_EN_ATTENTE` + la table) ;
5. export de souveraineté : `exports/global.rs` (liste, commentaire « Story 87-5a »), `csv_tables.rs` :
   `serialize_vat_instalments_csv` (patron `serialize_vat_returns_csv` : BOM, en-tête, montants à quatre décimales,
   `fmt_opt_*`), fichier `vat_instalments.csv` ; tests : en-tête vide, un test peuplé avec une ligne d'une autre
   société absente ; la partition « exportées ∪ `TABLES_HORS_EXPORT` = inventaire » verte sans toucher
   `TABLES_HORS_EXPORT` ;
6. `journal_entries_modification.rs`, `REFERENCES_TRIEES` (liste ouverte à `:49`) :
   `("vat_instalments", "payment_entry_id", "MatchedBankTransaction — l'écriture de paiement d'un acompte reste
   possédée par sa transaction bancaire ; posée seulement avec le rapprochement (104-4)")` — même tri que
   `vat_returns.payment_entry_id` de 104-1 (D-4b (a)) ; aucune variante neuve de `DocumentKind`.

### B. Le calcul pur — `crates/kesh-core/src/accounting/vat_instalments.rs` (neuf, tests à côté)

**AC-4 — Les notices d'une saisie, liste close.** `notices_d_un_acompte(acompte: &AcompteSaisi, reglage:
Option<&ReglageAnnee>) -> Vec<NoticeAcompte { code: &'static str, params }>` (`code` statique : c'est le type de
`Notice.code`, `depots_tva.rs:1513`), dans cet ordre, constante `NOTICE_CODES` ; **jamais un refus** (l'AFC peut
facturer ce que Kesh ne prévoit pas, principe 5). Une notice qui dépend de la méthode ou de la périodicité n'est
**évaluée que si l'année a un réglage `yearly`** (sans réglage ou hors `yearly`, seule la première s'émet : les trois
autres n'ont pas de référence légale à comparer) :

| Code | Quand | `params` |
|---|---|---|
| `VAT_INSTALMENT_YEAR_NOT_YEARLY` | l'année n'a pas de réglage, ou sa périodicité n'est pas `yearly` (art. 86a : acomptes du seul décompte annuel) | `{ year, periodicity }` (`null` sans réglage) |
| `VAT_INSTALMENT_SEQUENCE_UNEXPECTED` | réglage `yearly` et `sequence` > nombre d'acomptes attendus pour la méthode (`acomptes_attendus(reglage).len()`, 87-4 : trois, ou un en TDFN) | `{ sequence, expectedCount, method }` |
| `VAT_INSTALMENT_DUE_DATE_UNEXPECTED` | réglage `yearly`, `sequence` attendue et `due_date` ≠ date légale de cette séquence pour la méthode | `{ dueDate, expectedDueDate }` |
| `VAT_INSTALMENT_BELOW_MINIMUM` | réglage `yearly` et `amount` < `MINIMUM_D_ACOMPTE_*` de la méthode (87-4) | `{ amount, minimum, method }` |

**AC-5 — Le reste à payer et l'avertissement de révocation.**
- **Le reste à payer n'a pas de fonction propre** (validation P5) : c'est la branche `Some(total)` de
  `montant_de_comparaison` (`vat_payment.rs:145-179` : `computed_amount_due = payable_rounded − total`, signé —
  négatif, l'AFC rembourse le trop-versé —, `instalments_paid = Some(total)`), atteinte par le **seul** point d'entrée
  `paiement_tva::comparaison_de`, que 87-5a étend (AC-10) ; `total` = somme des **montants payés** des acomptes payés
  (montants de leurs écritures de paiement — C-0-26, qui tranche C-5a-13). 87-5a ne recopie pas cette soustraction : `comparaison_de` choisit la version qui reçoit `Some(total)` — la
  version initiale retenue, AC-10 — et passe `None` partout ailleurs (un rectificatif, `basis = delta`, et une
  concordance, `annual`, ne la reçoivent jamais : `Some` sur eux est l'invariant de `montant_de_comparaison`) ;
- une fonction pure, `notice_de_revocation(impot_annuel: Decimal, acomptes_factures: Decimal, methode: VatMethod) ->
  Option<NoticeAcompte>` : `VAT_INSTALMENTS_TOO_LOW`, `params { invoicedTotal, annualTax, ratio, thresholdPercent }`,
  quand `impot_annuel > 0` et `acomptes_factures < impot_annuel × seuil`, seuil `SEUIL_DE_REVOCATION_EFFECTIVE =
  50 %` (effective et taux forfaitaire), `SEUIL_DE_REVOCATION_TDFN = 35 %` (constantes nommées, Info TVA 15
  ch. 2.1.5) ; égalité : pas d'avertissement (« moins de ») ; `impot_annuel <= 0` : jamais ; **aucun acompte saisi**
  pour l'année (`acomptes_factures = 0`, chaque montant étant positif) : jamais (Q-5a-6 — Kesh ne sait pas alors si
  l'AFC n'a rien facturé ou si les acomptes n'ont pas été saisis ; l'échéancier montre déjà les acomptes légaux
  attendus). `acomptes_factures` =
  somme des montants **saisis** de l'année, payés ou non (c'est le montant fixé par l'AFC qui est jugé, Q-5a-2).
  `ratio` en pourcent, **tronqué vers le bas à deux décimales**, puis écrit sans zéro final (`normalize`, C-5a-19 :
  4 999.99 sur 10 000 s'écrit `49.99` dans l'API, « 49,99 % » dans un message en français ; 4 000 sur 10 000 s'écrit
  `40`, « 40 % » ; jamais `50` à côté d'un avertissement « moins de 50 % »). `impot_annuel` et `methode` viennent de la **version initiale
  retenue par l'AC-10** (son instantané : `method` et montant calculé), non du réglage courant de l'année.

### C. Le dépôt — `crates/kesh-db/src/repositories/vat_instalments.rs` (neuf)

**AC-6 — Lectures et écritures, `company_id` partout.** `VatInstalmentRecord` (entité
`crates/kesh-db/src/entities/vat_instalment.rs`, neuve, déclarée dans `entities/mod.rs`) ; fonctions :
- `list_by_year(conn, company_id, year) -> Vec<VatInstalmentRecord>` (par `sequence`) ;
- `find_by_id(conn, company_id, id) -> Option<…>` (une autre société : `None`) ;
- `create_in_tx(tx, company_id, NewVatInstalment, created_by) -> VatInstalmentRecord` — doublon de
  `(company_id, year, sequence)` → `DbError::UniqueConstraintViolation` mappée en `409 VAT_INSTALMENT_SEQUENCE_TAKEN`
  (code neuf, C-5a-6) ;
- `lock_for_update_in_tx(tx, company_id, id)` : sentinelle `companies` (rang 1), puis la ligne `FOR UPDATE` (rang
  4 bis, AC-12) ;
- `update_in_tx(tx, company_id, id, version, VatInstalmentChanges)` — `UPDATE … WHERE id = ? AND company_id = ? AND
  version = ?`, `version + 1` ; aucune ligne → relecture : absente → `NotFound`, sinon `OptimisticLockConflict` ;
  **ne nomme jamais `payment_entry_id`** ;
- `delete_in_tx(tx, company_id, id, version)` — mêmes règles, et `AND payment_entry_id IS NULL` dans le `WHERE`
  (seconde garde de l'AC-14 ; la route a déjà refusé un acompte payé sous le verrou, AC-9) ;
- `paid_total_by_year(conn, company_id, year) -> Decimal` et `invoiced_total_by_year(…)` (une requête : `SUM(amount)`
  et `SUM(CASE WHEN payment_entry_id IS NOT NULL THEN amount END)`, `0` si vide). **Lecture ordinaire, jamais
  verrouillante** (règle des verrous, AC-12 : un geste qui tient des versions `vat_returns` — `PUT …/payment`,
  détail, échéancier — lit les acomptes **sans verrou**) ; le total vient d'une seule lecture par année et par
  requête (liste des décomptes comprise : pas une lecture par version) ;
- `list_all_by_company` (export et sauvegarde, patron `vat_returns::list_all_by_company`).
Doc-comment de tête : **inventaire clos des écrivains** de la table (AC-14) et place de la ligne dans l'ordre des
verrous.

### D. Les routes — `crates/kesh-api/src/routes/vat_instalments.rs` (neuf)

**AC-7 — `GET /api/v1/vat-instalments?year=`.** Tous rôles, clés `read` (routes authentifiées de lecture, à côté de
`vat-returns`) ; lecture sans trace. Service de lecture `acomptes_tva::acomptes_de_l_annee(acces, lecture, paires:
&[(String, String)])` — les paramètres de requête bruts, passés tels quels par le handler, **patron du service de
l'échéancier** `echeancier_tva::echeancier(acces, lecture, paires)` de 87-4 (C-4-16) — (règles R1 à R8 de
`services/mod.rs` : `acces.exiger(EXIGENCE_LIRE_ACOMPTES)` en **première instruction** — `Role::Consultation`,
`portee_mcp: None` —, **puis** la validation de l'année **dans le service** (R6) : `year` requis et unique par l'aide
`annee_unique(paires)` de 87-4 (D-4 (c)), puis `annee_du_chemin` ; test de refus — refus avant la validation **et**
avant la lecture, R7, année absente ou invalide comprise — et contrôle positif sur une `Lecture` en lecture seule,
handler inscrit à `HANDLERS_MIGRES` de `crates/kesh-api/tests/services_motif.rs`). Réponse :

```json
{ "year": 2027, "today": "2027-06-02",
  "setting": { "method": "effective", "periodicity": "yearly" },
  "expected": [ { "sequence": 1, "dueDate": "2027-05-30", "share": "0.25" } ],
  "instalments": [ { "id": 7, "year": 2027, "sequence": 1, "dueDate": "2027-05-30", "amount": "1500.00",
                     "rfReference": "RF18539007547034", "note": null, "paymentEntryId": 812,
                     "status": "paid", "interestFrom": null, "version": 2,
                     "createdAt": "…", "updatedAt": "…", "notices": [] } ],
  "summary": { "invoicedTotal": "4500.00", "paidTotal": "1500.00", "annualReturnId": 41,
               "annualTax": "12000.00", "remainingToPay": "10500.00" },
  "notices": [ { "code": "VAT_INSTALMENTS_TOO_LOW", "params": { … }, "message": "…" } ] }
```

`today` = `Lecture::aujourd_hui`, la date qui juge les statuts (servie pour que l'écran n'en calcule aucune, patron
`today` de 87-4, C-4-6 ; C-5a-15) ; `status` et `interestFrom` = `StatutDAcompte { status, interest_from }` rendu par
`statut_d_acompte` de 87-4 (D-4 (a)), qui **délègue** à `vat_payment::statut_du_paiement(rapproche, montant, echeance,
aujourd_hui)` de 104-3 (aucune seconde règle du retard ; aucun `JOURS_AVANT_L_INTERET`), appelé avec `saisi = Some((rapproche, amount))`, `rapproche` =
`payment_entry_id` posé et `amount` le montant de l'acompte : `status` ∈ `open`, `paid`, `overdue` ; `nothing_due`
(montant nul, 104-3 C-3-19) appartient à la liste close mais n'est **jamais** servi pour un acompte saisi
(`chk_vat_instalments_amount` : `amount > 0`), et `expected` ne vaut que pour un acompte légal non saisi ; `expected` par
`acomptes_attendus` (vide hors `yearly`) ; chaque acompte porte ses notices de l'AC-4 ; `summary.annualReturnId`,
`annualTax`, `remainingToPay` : `null` tant que l'année n'a pas de **version initiale retenue** (AC-10 : la version
`initial`, révision 1, de la période 1 d'une année `yearly`, hors brouillon, quel que soit son statut — une initiale
`superseded` ou `reopened` reste celle sur laquelle les acomptes s'imputent) ; alors aucune notice de révocation ;
sinon `annualTax` = `montant_calcule` de **son** instantané (`depots_tva::montant_calcule`, `:110`, 500 positif, 510
négatif) et `remainingToPay` = le `computed_amount_due` de `paiement_tva::comparaison_de` appelé sur cette version avec
le total payé (`Some(paidTotal)` jusqu'à `montant_de_comparaison`, AC-5, AC-10). Messages des notices traduits par `depots_tva::notice()`, dont la clé
est **toujours** `cle_de_la_notice(code)` = `vat-return-notice-<code en kebab>` (`:1520`, aucune seconde fabrique de
clés : `vat-return-notice-vat-instalment-below-minimum`, `…-sequence-unexpected`, `…-due-date-unexpected`,
`…-year-not-yearly`, `vat-return-notice-vat-instalments-too-low`).

**AC-8 — `POST /api/v1/vat-instalments`.** Comptable et Administrateur, clés `read-write` (`comptable_routes`,
`acces.exiger(EXIGENCE_SAISIR_ACOMPTES)` en première instruction du handler — constante nommée à côté du service
(R3), de même rôle `Role::Comptable` que `EXIGENCE_DEPOSER`, `portee_mcp: None`, C-5a-8 et C-5a-12). Corps `{ year, sequence,
dueDate, amount, rfReference?, note? }` (`deny_unknown_fields`) :
- `year` borné comme `annee_du_chemin` ; `sequence` 1 à 3 ; `dueDate` par `dates_recues::` (garde
  `dates_recues_garde.rs`) ; `amount` décimal **strictement positif**, au centime au plus (plus de deux décimales →
  `400`) ; `rfReference` vide ou blanc → `null`, sinon `CreditorReference::parse` (104-3) et forme normalisée
  stockée, refus `400 VAT_RF_REFERENCE_INVALID` (code de 104-3) ; `note` rognée, vide → `null`, plus de 500
  caractères → `400` ; un champ inconnu → `400` ;
- refus dans cet ordre : validation (`400 VALIDATION_ERROR` ou `VAT_RF_REFERENCE_INVALID`) ; séquence prise →
  `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `details { year, sequence, existingId }` ;
- une transaction : sentinelle, insertion, audit `vat_instalment.created` (AC-11) ;
- réponse `201`, l'acompte (forme de l'AC-7) avec ses `notices` (jamais un refus).

**AC-9 — `PUT /api/v1/vat-instalments/{id}` et `DELETE /api/v1/vat-instalments/{id}`.** Mêmes rôles.
- `PUT` corps `{ version, dueDate, amount, rfReference?, note? }` — `year` et `sequence` ne changent pas (supprimer et
  recréer, C-5a-4) ; un champ optionnel **absent** du `PUT` (`rfReference`, `note`) garde sa valeur ; **présent** avec `null`, une chaîne vide ou blanche, il l'efface (C-5a-18 : la désérialisation distingue l'absence de `null`, un `Option<String>` ordinaire les confondrait) ; `DELETE` corps `{ version }` (patron `DELETE /vat-returns/{id}`, `apiClient.delete(url, body)`).
- Ordre : validation du corps ; `lock_for_update_in_tx` ; absent ou d'une autre société → `404
  VAT_INSTALMENT_NOT_FOUND`, `details { vatInstalmentId }` ; `version` différente → `409 OPTIMISTIC_LOCK_CONFLICT` ;
  **payé** (`payment_entry_id` posé) → `409 VAT_INSTALMENT_PAID`, `details { vatInstalmentId, paymentEntryId }`, pour
  le `DELETE` et pour tout `PUT` qui change `dueDate`, `amount` ou `rfReference` ; la **note seule** reste modifiable
  sur un acompte payé (C-5a-5) ; valeurs identiques à la ligne → aucune écriture, aucune trace, `200` inchangé
  (`version` comprise ; patron C-3-5 de 104-3) ;
- `PUT` : `update_in_tx`, audit `vat_instalment.updated` avec `previous` / `new` ; réponse `200` et notices ;
  `DELETE` : `delete_in_tx`, audit `vat_instalment.deleted` (l'acompte entier en `details`) ; réponse `204`.

**AC-10 — Le reste à payer sur le décompte annuel.** **La version initiale retenue** (C-5a-14) est, pour une année
dont une version porte `periodicity = yearly` : la ligne `vat_returns` `kind = initial`, `revision = 1`, `period = 1`,
`periodicity = yearly` (lue à **son** enregistrement, non au réglage courant), **hors `draft`**, quel que soit son statut
(`filed`, `reopened`, `superseded`) — prédicat **unique** `paiement_tva::est_l_initiale_retenue(v: &VatReturnRecord) ->
Result<bool, AppError>`, appelé partout où la question se pose (C-5a-20). Pour cette version **seulement** :
- **Le point d'entrée** (relevé de l'étape 0, Contexte) : `montant_de_comparaison` (seule définition, `vat_payment.rs:145`)
  porte **déjà** l'argument `acomptes_payes: Option<Decimal>`, sa branche `Some` et le champ `instalments_paid` (104-3
  C-3-20) ; 87-5a **n'en change ni la signature ni le corps**. Ce qui change est son **seul appelant**,
  `paiement_tva::comparaison_de`, qui lui passe aujourd'hui `None` en dur : sa signature devient `comparaison_de(v,
  remplacee, acomptes_payes_de_l_annee: Decimal)`, et il passe `Some(acomptes_payes_de_l_annee)` quand
  `est_l_initiale_retenue(v)`, `None` sinon (C-5a-20). **Signatures cibles** (kesh-api, `services/paiement_tva.rs`),
  écrites ici parce que 87-4 garde la sienne (arbitrage du coordinateur du 2026-12-17) :
  - `pub fn comparaison_de(v: &VatReturnRecord, remplacee: Option<&VatReturnRecord>, acomptes_payes_de_l_annee: Decimal)
    -> Result<Comparaison, AppError>` ;
  - `pub fn paiement_de_la_version(v: &VatReturnRecord, remplacee: Option<&VatReturnRecord>, acomptes_payes_de_l_annee:
    Decimal, aujourd_hui: NaiveDate) -> Result<Option<PaiementDeLaVersion>, AppError>` — 87-4 la crée à trois
    paramètres (`v, remplacee, aujourd_hui`, son AC-4) ; **87-5a l'étend** de ce paramètre, qu'elle passe tel quel à
    `comparaison_de` ;
  - `pub fn montant_calcule_servi(v: &VatReturnRecord, remplacee: Option<&VatReturnRecord>, acomptes_payes_de_l_annee:
    Decimal) -> Result<Decimal, AppError>` — pour la version retenue, `comparaison_de(v, remplacee, total)?.computed_amount_due` ;
    pour toute autre, `depots_tva::montant_calcule(&v.instantane()?)` (C-5a-21).
  **Impact sur 87-4, déclaré** : les appels de `paiement_de_la_version` (détail, échéancier) et les tests T-3 de 87-4
  (enregistrements construits, sans base) gagnent l'argument ; T-3 passe `Decimal::ZERO` (aucun acompte payé : montant,
  échéance et statut identiques ; seul `comparaison.instalments_paid` vaut `Some(0)` pour une initiale `yearly` retenue,
  `None` sinon), sans autre changement ; l'échéancier lit le total **une fois pour l'année** de la requête et le passe à chaque période. Les appelants de `comparaison_de` lisent le total par
  `vat_instalments::paid_total_by_year(conn, company_id, v.year)` — **une** lecture par requête, sans verrou (AC-6,
  règle (i) de l'AC-12) — et le passent ; la notice `VAT_AMOUNT_DUE_DIFFERS` compare alors le montant confirmé au reste à
  payer (le portail de l'AFC demande le reste ; Q-5a-1) ; le `basis` reste `"return"` ; le `payable_rounded` de
  l'instantané ne change jamais ;
- **inventaire clos des sites du montant calculé et du montant de comparaison** (relevé au code de l'étape 0 :
  `grep -rn "comparaison_de(\|montant_de_comparaison(\|montant_calcule(" crates/kesh-api/src`, hors la définition
  `depots_tva.rs:110` et le test `depots_tva_tests.rs:331`) — chacun résolu **ou** écrit comme laissé à l'impôt entier :

  | Site | Ce qu'il sert | Statut |
  |---|---|---|
  | `paiement_tva::comparaison_de` (`paiement_tva.rs:101-113`) | la comparaison | **résolu** : paramètre `acomptes_payes_de_l_annee`, `Some` pour la version retenue seulement (ci-dessus) |
  | détail, par `paiement_de_la_version` de 87-4 (aujourd'hui `depots_tva.rs:889`, `GET /vat-returns/{id}` et toute réponse qui rend le détail, `PUT …/payment` compris) | `paymentDueDate`, `paymentStatus`, `interestFrom` | **résolu** : le détail lit le total et le passe ; pour la version retenue, **tant que le montant n'est pas confirmé**, l'échéance et le statut se jugent sur le **reste à payer** (reste nul → `nothing_due` ; négatif → remboursement, échéance au dépôt + 60 jours) ; une fois confirmé, sur le montant confirmé (`paiement_tva::montant_utilise`, extraite par 87-4 AC-4 ; règle C-3-16 de 104-3), la notice `VAT_AMOUNT_DUE_DIFFERS` signalant l'écart au reste |
  | l'échéancier de 87-4, par `paiement_de_la_version` (`services/echeancier_tva.rs`) | `payment` de la période (statut, échéance, `comparison`) | **résolu** : même appel ; le total se lit une fois pour l'année de la requête (signatures ci-dessus ; écrit ici, la fiche de 87-4 ne le porte pas) |
  | `comparaison_lue` (`paiement_tva.rs:368`, proposition du montant lu du PDF du portail : « un montant égal à `computedAmountDue` ») | `comparison` de la proposition, `matchesComputed` | **résolu** : même appel |
  | `PUT …/payment` (`routes/vat_returns.rs:1499`, `notices_du_montant`, trace `vat_return.payment_set` `:1520-1522`) | notices, trace | **résolu** : même appel ; la trace gagne la clé `instalments_paid` quand elle est posée (`snake_case` comme les autres clés de la trace ; 104-3 AC-10 l'annonçait pour l'Epic 87) |
  | `DetailDuDepot.computed_amount_due` (`depots_tva.rs:921`) et `ResumeDuDepot.computed_amount_due` (`:640`, liste `GET /vat-returns`) | le champ `computedAmountDue` | **résolu pour la seule version retenue** : `paiement_tva::montant_calcule_servi(v, remplacee, acomptes_payes_de_l_annee)` rend, pour elle, le `computed_amount_due` de `comparaison_de` (le reste à payer), et **`montant_calcule` pour toute autre version** — un rectificatif garde le **total** de la période, non le delta de la comparaison (C-5a-21 : passer ces champs par `comparaison_de` changerait en silence le `computedAmountDue` des rectificatifs, contrat de la liste et du détail) ; la liste lit le total **une fois** par requête |
  | `annualTax` (`summary` de l'AC-7, `instalments` du détail) | l'impôt de la version retenue | **laissé à l'impôt entier**, voulu : c'est l'impôt avant imputation |
  | audit de la création (`routes/vat_returns.rs:350`, `vat_return.created`), du dépôt (`:613`, `vat_return.filed`) et de la suppression d'un brouillon (`:776`, `vat_return.draft_deleted`) | `montant_calcule` | **laissé à l'impôt entier** : une trace dit ce que Kesh calculait alors (un brouillon n'a pas d'acompte imputé) |
  Un site neuf qui rendrait `computed_amount_due` ou appellerait `montant_calcule(` sans figurer au tableau rougit au test
  de lecture des sources T-8b (diff dans les deux sens, patron de l'AC-14) ;
- `GET /api/v1/vat-returns/{id}` (détail, `depots_tva::detail_de_l_enregistrement`) gagne un champ **additif**
  `instalments` : `{ invoicedTotal, paidTotal, annualTax, remainingToPay, count, notices }` (`annualTax` =
  `montant_calcule` de l'instantané de la version retenue, comme `summary.annualTax` de l'AC-7 ; notice de
  révocation comprise), `null` pour toute autre version, brouillon compris ; pour la version retenue, le
  `computedAmountDue` du même détail devient le reste à payer, et **`paymentDueDate`, `paymentStatus` et `interestFrom`
  se jugent sur ce reste tant que le montant n'est pas confirmé** (ci-dessus ; changement de valeur déclaré, AC-21) ; l'impôt entier se lit à
  `instalments.annualTax` ; `PUT …/payment` (104-3) rend la même forme dans sa réponse ;
- un rectificatif (`basis = delta`) et une concordance (`annual`) : inchangés (les acomptes sont imputés sur
  l'initial ; C-5a-3) ; l'initiale `superseded` garde son reste à payer **tel qu'il se calcule** (les acomptes payés
  restent imputés sur elle) ;
- le reste à payer est **calculé à la lecture**, jamais stocké : le montant **confirmé** d'un décompte (`amount_due`,
  104-3) est une valeur posée par l'utilisateur à une date ; si un acompte est payé ou annulé **après** cette
  confirmation, le montant confirmé ne bouge pas et la notice `VAT_AMOUNT_DUE_DIFFERS` le signale à la lecture (jamais
  un refus, principe 5).
Les acomptes payés au débit du compte de décompte s'imputent d'eux-mêmes sur son solde (écriture de décompte au
crédit pour l'impôt entier, `payable_rounded` — Q-1-5 de 104-1) : aucune écriture neuve n'est passée par cette story
pour l'imputation. Le total imputé est celui des montants **payés** des acomptes payés — le montant de leur écriture de
paiement, celui que le grand livre débite au compte de décompte (C-0-26, qui tranche C-5a-13) : un paiement accepté à
un autre montant (`amountGap`, 104-4 AC-9) suit le solde du compte, et la notice d'écart l'indique pour information.

### E. Le paiement — la cible « acompte » de `vat_liability` (Epic 104, 104-4)

**AC-11 — Audit.** Dans la transaction, `NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API nommée),
`entity_type = "vat_instalment"`, `entity_id` = l'acompte :
- `vat_instalment.created` : `{ year, sequence, due_date, amount, rf_reference, note, notices }` (clés en `snake_case`,
  comme `vat_return.*` de l'Epic 84, C-5a-17) ;
- `vat_instalment.updated` : `{ previous: {…}, new: {…}, notices }` ;
- `vat_instalment.deleted` : l'acompte supprimé ;
- `vat_instalment.paid` : **exactement** la forme de `vat_return.paid` (104-4 AC-11, clés en `snake_case`, C-4-19
  et C-0-19 du registre de l'Epic 104) : `{ bank_transaction_id, bank_account_id, payment_entry_id, direction: "payment",
  transaction_amount, amount_due, amount_gap, rf_reference, reference_matched, score }`, `amount_due` = `amount` de
  l'acompte ; ces `details` sont construits **une fois**, par l'acceptation générique de 104-4
  (`accept_one_vat_liability`, qui passe `details` au constructeur `paid_audit_entry` de la cible) : 87-5a n'écrit
  **aucune** branche par cible dans ce calcul (C-5a-17) ;
- `vat_instalment.payment_cancelled` : `{ bank_transaction_id, payment_entry_id, reversal_journal_entry_id }` (forme
  de `vat_return.payment_cancelled`, 104-4 AC-14, construite de même par l'annulation générique).
Les cinq actions ajoutées à `ACTIONS` d'`audit_labels.rs` (triées) avec leur libellé (`message_key`) dans les quatre
locales, **et** `"vat_instalment"` ajouté à `ENTITY_TYPES` (`audit_labels.rs`, à côté de `"vat_return"`, `:64`) avec
sa clé `audit-log-entity-vat-instalment` dans les quatre locales (sans elle, la garde `audit_label_registry.rs`
rougit : son diff est bilatéral) ; les actions `vat_instalment.paid` et `vat_instalment.payment_cancelled` sont écrites
par le **site indirect** de 104-4 — ses constructeurs `paid_audit_entry` et `payment_cancelled_audit_entry` de
`vat_liabilities.rs` (C-4-16 de 104-4), que l'acceptation et l'annulation du rapprochement appellent : leurs actions
s'ajoutent aux `match` de `paid_action()` et `payment_cancelled_action()` de la cible `Instalment`, et à la **seule**
ligne de `vat_liabilities.rs` dans `SITES_INDIRECTS` de `audit_label_registry.rs` (une ligne par fichier), avec les codes qu'il produit,
écrits à la main ; les trois routes inscrites à `audit_route_registry.rs` (`("post", "vat_instalments::create_vat_instalment",
Traced, SansEcritureAuJournal)`, `put`, `delete`), le décompte des routes rejouées **recompté** depuis le registre si
les routes passent par `retry_app_on_deadlock` (elles prennent la sentinelle : oui, opérations
`vat_instalments::create|update|delete`).

**AC-12 — La cible `Instalment`.** Dans `vat_liabilities.rs` (104-4) :
- `VatLiabilityTarget::Instalment { vat_instalment_id: i64 }` **et** `VatLiabilityKind::Instalment`, ajoutée à
  `VatLiabilityKind::ALL` (longueur 2) ; `find_payable` et `find_by_payment_entry` — qui ne reçoivent pas de cible —
  parcourent `ALL` et ont **un bras par sorte** (104-4 AC-1) ; le test de lecture des sources T-33 de 104-4
  (variantes de `VatLiabilityKind` = éléments de `ALL`, mêmes noms que `VatLiabilityTarget`) est rejoué et doit rester
  vert ; JSON `{ "kind": "vat_instalment", "id" }` (entrée et
  sortie) ; un bras dans chacune des **six** fonctions à `match` sur la cible ou la sorte de `vat_liabilities.rs`
  (`facts_of` `:262`, `find_payable` `:286`, `lock_payable_in_tx` `:330`, `mark_paid_in_tx` `:354`,
  `find_by_payment_entry` `:423`, `clear_payment_in_tx` `:478`), dans `PayableVatLiability::cle_de_tri` (`:189`) et dans
  les trois noms d'audit (`entity_type` `:92`, `paid_action` `:99`, `payment_cancelled_action` `:106` :
  `"vat_instalment"`, `"vat_instalment.paid"`, `"vat_instalment.payment_cancelled"`) — **aucun bras `_`** ; et, côté
  `routes/reconciliation_vat.rs`, les `match` sur la cible ou ses faits : `candidate_view` (`:152`), `view_of` (`:250`),
  `refusal_failed_proposal` (`:357`) et l'étape (8) de l'acceptation (`:538`, l'écriture et son libellé) — le compilateur
  les signale, la liste les nomme pour la revue ; **sites de `match` et de décodage à compléter aussi** : `VatLiabilityTarget::id()`
  et `code()` (`vat_liabilities.rs:78-89`) ; `VatLiabilityKindInput` (`reconciliation_vat.rs:56-60`, variante neuve
  `#[serde(rename = "vat_instalment")] VatInstalment`, l'entrée JSON) et `VatLiabilityTargetInput::target()` (`:69-76`) ;
  le `match` du test `t7_tri` (`crates/kesh-reconciliation/src/vat_liability.rs:308`, fichier aux Fichiers). **Refus
  par sorte, par les types** (C-5a-22) : `VatLiabilityRefusal` (`vat_liabilities.rs:203`) devient une énumération à
  deux variantes qui portent leur cible, `Return { vat_return_id: i64, refusal: VatReturnRefusal }` (les cinq refus
  actuels, `NotFound`, `NotFiled`, `AmountNotConfirmed`, `NothingDue`, `Paid { payment_entry_id }`, déplacés tels
  quels ; `eligibilite` rend `VatReturnRefusal`) et `Instalment { vat_instalment_id: i64, refusal:
  VatInstalmentRefusal }` (`NotFound`, `Paid { payment_entry_id }` seulement) ; `lock_payable_in_tx` emballe le refus
  de sa sorte. `refusal_failed_proposal(bank_transaction_id, refusal)` (`reconciliation_vat.rs:357`) perd son
  paramètre `target` et fait un `match` exhaustif sur le refus seul : bras décompte inchangé (mêmes codes, même
  `details`), bras acompte `VAT_INSTALMENT_NOT_FOUND` (`details: null`, comme `NotFound` du bras décompte,
  `reconciliation_vat.rs:364`) et `VAT_INSTALMENT_PAID` (`details { vatInstalmentId, paymentEntryId }`) — un
  refus de décompte pour un acompte n'est **pas constructible**, d'où aucun bras d'invariant, aucun chemin d'erreur neuf, la signature `Result<AcceptedProposal, FailedProposal>` de
  `accept_one_vat_liability` (`:420-424`) inchangée, **aucun code d'API inventé** ; l'appel `:474` passe le seul refus ;
  les assertions de `t10_lock_payable_juge_l_eligibilite` (`crates/kesh-db/tests/vat_liabilities_repository.rs:501-547`)
  s'écrivent sous la forme `VatLiabilityRefusal::Return { vat_return_id, refusal: VatReturnRefusal::… }`, comportement
  inchangé ;
- `find_payable` : ajoute les acomptes de la société dont `payment_entry_id IS NULL` (montant toujours > 0, donc
  toujours un paiement à l'AFC, notés contre un débit seulement), dans la même borne `VAT_PAYABLE_LIMIT` : chaque sorte rend au plus 200 lignes (acompte : `due_date` décroissante puis
  `id` décroissant, index `idx_vat_instalments_company_due`), puis les deux listes se **fusionnent** par date
  décroissante (`period_end` d'un décompte, `due_date` d'un acompte) puis `id`, et se tronquent à 200 (C-5a-9) ;
  **clé de tri de la note** : `propose_vat_liabilities` départage ses ex æquo par `period_end` croissant, `revision`,
  `id` (104-4 AC-4 (5)) — pour un acompte la date de tri est `due_date` et la révision `0`, par une méthode
  `PayableVatLiability::cle_de_tri(&self) -> (NaiveDate, i32, i64)` (104-4 C-4-17 : `(period_end, revision,
  vat_return_id)` pour un décompte, `(due_date, 0, id)` pour un acompte ; la note la lit ; elle n'est donc pas
  « inchangée » sur ce seul point) ;
  `PayableFacts::Instalment { year, sequence, due_date }` ; `rf_reference` peut être absente : la note ne se fait
  alors que par le montant (0,40, 104-4 C-4-4) ;
- `lock_payable_in_tx` (acompte) : sentinelle (rang 1), exercice couvrant la date du paiement (rang 3), ligne
  `vat_instalments` `FOR UPDATE` (rang **4 bis**) ; le rang 2 (`vat_years`) est **sauté** : un acompte ne dépend
  d'aucune ligne de l'année de TVA, qui peut ne pas exister (Q-5a-4), et un `FOR UPDATE` sur une ligne absente ne
  poserait qu'un verrou d'intervalle sans effet. Le rang 3 se prend par `vat_returns::verrouiller_exercices_du_paiement(tx,
  company_id, du: NaiveDate, au: NaiveDate) -> Result<(), DbError>`, **qui existe déjà**, `pub`
  (`repositories/vat_returns.rs:186-200`, posée par 104-4 pour l'Epic 87, doc-comment « Interface de l'Epic 87 » ; sa
  précondition — aucun rang 4 pris avant — est celle d'un acompte) : 87-5a l'**appelle**, sans extraction ni changement ;
  rang 4 bis inscrit au doc-comment de l'ordre des verrous de `vat_returns.rs`.
  **Règle du rang 4 bis, écrite à ce doc-comment** : (i) un geste qui tient des versions `vat_returns` (rang 4) ne
  prend **jamais** de verrou sur `vat_instalments` : il lit les acomptes sans verrou (AC-6) ; (ii) les gestes qui
  verrouillent un acompte (`POST`, `PUT`, `DELETE` : sentinelle puis ligne ; acceptation : sentinelle, exercice, ligne ;
  annulation : exercice puis ligne) ne prennent aucun verrou exclusif sur une version `vat_returns` **après** la ligne
  d'acompte — deux lectures de `vat_returns` restent, toutes deux écrites : la lecture partagée que `create_in_tx` /
  `reverse_in_tx` font eux-mêmes du gel (rang 4, partagée, ligne d'une **autre** nature que celles que (i) interdit),
  et, à l'annulation, la recherche verrouillante de `find_by_payment_entry`, qui parcourt `VatLiabilityKind::ALL` dans
  l'ordre (`vat_returns` par l'index de `payment_entry_id`, rang 4, **puis** `vat_instalments`, rang 4 bis) — ordre
  3 → 4 → 4 bis, jamais l'inverse ; aucun cycle ne s'écrit donc, et T-12 le rejoue (acceptation d'acompte ∥ `PUT …/payment` d'un décompte
  de la même année, 1213 interdit). Éligibilité :
  absent ou autre société → `VAT_INSTALMENT_NOT_FOUND` (`details: null`) ; payé → `VAT_INSTALMENT_PAID`
  (`details { vatInstalmentId, paymentEntryId }`) ; codes dans `failed[]` seulement (§ *Pattern batch*) ;
- `mark_paid_in_tx` / `clear_payment_in_tx` : `UPDATE vat_instalments SET payment_entry_id = …, version = version + 1
  WHERE id = ? AND company_id = ? AND payment_entry_id IS NULL` (resp. `= ?`), une ligne vérifiée, sinon
  `DbError::Invariant` (patron 104-4) ;
- `find_by_payment_entry` : cherche dans `vat_returns` puis `vat_instalments` (ordre de `ALL`), et rend la première
  sorte trouvée, comme le bras existant (`vat_liabilities.rs:431-465`). **Au plus une cible** : au sein de la sorte
  acompte, par `uq_vat_instalments_payment_entry` (AC-1) ; au sein des décomptes, `vat_returns.payment_entry_id` n'a
  qu'un **index** (`idx_vat_returns_payment_entry`, `20261215000001_vat_return_payment.sql:50`), non une unicité, et
  deux lignes trouvées → `DbError::Invariant` (bras existant) ; **entre les sortes**, aucune contrainte : l'exclusion
  tient à la construction — l'écriture de paiement naît dans la transaction de l'acceptation qui la pose sur **une**
  cible, par `mark_paid_in_tx` gardé par `payment_entry_id IS NULL`, sous la sentinelle — ; invariant écrit au
  doc-comment, non contrôlé par une seconde lecture. **Patron exact du bras décompte** (`vat_liabilities.rs:394-446`,
  revue de code P1 de 104-4, L5) : (1) une **lecture ordinaire**, constante publique
  `VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL` (`SELECT id FROM vat_instalments WHERE company_id = ? AND payment_entry_id = ?`,
  **jamais** `FOR UPDATE`), dont le **plan est asserté** (`EXPLAIN`, T-32 : `uq_vat_instalments_payment_entry`, accès
  `const`/`ref` sur une ligne — un parcours de `idx_vat_instalments_company_due` lirait tous les acomptes de la
  société à chaque annulation d'une écriture propre) ; (2) en forme `Lecture::Verrouillante` et **seulement si une ligne
  est trouvée**, le verrou de cette ligne **par sa clé primaire**, constante privée `VAT_INSTALMENT_PAYMENT_LOCK_SQL`
  (`SELECT id FROM vat_instalments WHERE id = ? AND company_id = ? AND payment_entry_id = ? FOR UPDATE`) ; ligne
  trouvée que le verrou ne retrouve plus → `DbError::Invariant`. Une écriture propre ordinaire, qui ne paie rien, ne
  pose ainsi **aucun** verrou d'intervalle sur l'index unique (un `FOR UPDATE` sur une valeur absente d'un index
  unique, en REPEATABLE READ, en poserait un à chaque annulation, `refine_vat_liability` appelant la forme verrouillante
  pour toute écriture propre) ; la précondition de la sentinelle (doc-comment de `find_by_payment_entry`) vaut pour la
  sorte acompte ; la lecture verrouillante garde l'ordre : exercice (rang 3) **avant** la ligne (4 bis) ;
- note pure (`propose_vat_liabilities`) : aucune règle de note neuve (elle ne lit que `rf_reference` et `amount_due` = `amount`) ; seule la clé de tri des ex æquo est étendue (ci-dessus) ;
- candidate de proposition : dans l'objet `vatLiability` de 104-4 AC-5, `target = { kind: "vat_instalment", id }`,
  `direction: "payment"`, et **deux champs frères** `vatInstalment: { year, sequence, dueDate }` et `vatReturn: null`
  (forme additive : l'objet `vatReturn` de 104-4 devient `null` pour une cible acompte, `vatInstalment` `null` pour
  un décompte) ; la vue d'annulation (104-4 AC-15, `vatLiability: { target, direction, vatReturn }`) gagne de même
  `vatInstalment`. En Rust, `vat_return: CandidateVatReturn` (`reconciliation_vat.rs:149`) et `vat_return: VatReturnRef`
  de la vue (`:245`) **deviennent `Option<…>`** (sérialisés `null`), et `vat_instalment: Option<…>` s'ajoute à chacune ;
  les types du frontend sont déjà `| null` ;
- libellé de l'écriture, dans la langue comptable (patron 104-4 AC-19) :
  `reconciliation-vat-instalment-entry-description = Acompte TVA { $year } n° { $sequence }` (quatre locales) ;
  `LibellesTva::description(payment, start, end)` (`reconciliation_vat.rs:316`) prend les bornes d'une période : elle
  s'**étend** (un paramètre de cible, ou une seconde méthode `description_d_acompte(year, sequence)` de la même structure
  `LibellesTva`, `:306`, choix écrit au Change Log) pour qu'un acompte passe `year` et `sequence`, sans second chargeur de
  libellés ;
- l'écriture : banque ↔ compte de décompte (`VatSettlement`, aide de 104-1), par le même chemin que celui d'un
  décompte (`build_journal_entry_for_counterparty`, `create_in_tx`, mappage partagé des refus) — aucune ligne codée.

**AC-13 — L'annulation du rapprochement** défait le paiement de l'acompte par le chemin de 104-4 AC-14
(contre-passation, `clear_payment_in_tx`, audit `vat_instalment.payment_cancelled`) ; un refus existant n'écrit rien
(`payment_entry_id` reste posé). Après annulation, l'acompte est de nouveau modifiable et supprimable.

### F. Inventaire et branchement

**AC-14 — Inventaire clos des écrivains de `vat_instalments`** (test de lecture des sources, patron
`crates/kesh-api/tests/bank_account_closed_inventory.rs`, lexique `crates/kesh-db/tests/lexique/mod.rs`, diff dans les
deux sens) :

| Site | Écrit | Statut |
|---|---|---|
| `vat_instalments::create_in_tx` | `INSERT` | route `POST` |
| `vat_instalments::update_in_tx` | `UPDATE` sans `payment_entry_id` | route `PUT` |
| `vat_instalments::delete_in_tx` | `DELETE` (refusé si payé, en amont **et** par `WHERE payment_entry_id IS NULL`) | route `DELETE` |
| `vat_liabilities::mark_paid_in_tx` | `payment_entry_id` | acceptation `vat_liability` |
| `vat_liabilities::clear_payment_in_tx` | `payment_entry_id = NULL` | annulation du rapprochement |
| import d'installation (`backup.rs`, noms de tables non littéraux) | toute la table | angle mort assumé : état restauré cohérent |
| remise à zéro (`TABLES_TO_TRUNCATE`, `kesh-seed`) | vide la table | angle mort assumé : geste d'installation |

L'inventaire AC-16 (a) de 104-4 (écrivains de `payment_entry_id`) s'étend à `vat_instalments` ; un site neuf rougit
en se nommant. Résolus par garde existante : suppression d'une écriture de paiement (refusée par
`MatchedBankTransaction` avant la clé `RESTRICT`), contre-passation directe (idem), suppression d'un import portant
une transaction rapprochée.

**Chemins de règlement d'un acompte — inventaire (revue de code P1, M-2).** L'inventaire ci-dessus porte sur les
**écrivains** de la table ; celui des **chemins par lesquels un acompte se règle** est le suivant. Résolu : le
rapprochement d'une transaction bancaire importée, cible `vat_instalment`, à cible unique (AC-12). **Angles morts
écrits** (aucun geste ne marque l'acompte payé ; il reste `open` puis `overdue`, `paidTotal` l'omet et le reste à payer
est surévalué) : (1) un acompte réglé par une **écriture saisie à la main** ; (2) par un **compte bancaire non importé** ;
(3) par une transaction **déjà rattachée à une écriture existante** ; (4) **un seul virement qui règle deux acomptes**
(`uq_vat_instalments_payment_entry` et l'acceptation à cible unique l'interdisent). Contournement : le montant confirmé du
décompte annuel (`PUT …/payment`) se pose à la valeur facturée par l'AFC, la notice `VAT_AMOUNT_DUE_DIFFERS` signale
l'écart. Écrits à `docs/api-external.md` (§ acomptes) ; le manuel utilisateur de 87-5b les reprend ; issue proposée
(rattacher un acompte à une écriture existante ou à un virement groupé).

**Un acompte payé pour un autre montant (revue de code P1, M-1).** Un paiement accepté à un `amountGap` non nul se
**signale, sans refus** : notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` (`params { amount, paidAmount, gap }`) sur la
candidate et l'élément d'`accepted[]` (`vatLiability.notices`, omis vide) et sur l'acompte payé (`notices`, champ additif
`paidAmount` : le montant de l'écriture de paiement, somme de ses débits). Notice **purement informative** depuis la
décision du décideur TVA (C-0-26) : le reste à payer impute le **montant payé**. Aucune notice
d'écart dans `summary` (revue P2, L1, toléré) : le résumé impute déjà le montant payé, l'écart se lit sur l'acompte.

**AC-15 — L'échéancier lit les acomptes saisis** (87-4, D-4 (b)) : `GET /api/v1/vat-calendar?year=` rend
`instalments.source = "recorded"` dès qu'un acompte est saisi pour l'année, et la liste des acomptes **saisis**
(`instalmentId`, `sequence`, `dueDate`, `amount`, `status` et `interestFrom` par `statut_d_acompte` avec `saisi = Some((rapproche, amount))`, `rapproche` =
`payment_entry_id` posé et `amount` le montant de l'acompte — mêmes règles que l'AC-7, `nothing_due` jamais servi —,
`share: null`) à la place des acomptes légaux ; aucun acompte saisi → `source: "legal"`
inchangé. **Année sans réglage `yearly`** (Q-5a-4) : 87-4 rend `instalments: null` ; dès qu'un acompte est saisi pour
l'année, **`instalments` est servi quand même** (`source: "recorded"`, les acomptes saisis, aucun légal), pour qu'un
acompte admis ne disparaisse pas de l'échéancier (déjà écrit à la fiche de 87-4, AC-10). Une fonction pure de
`vat_calendar` (`acomptes_de_l_echeancier(attendus, saisis, aujourd_hui)`), appelée par le service de 87-4
(`echeancier_tva::echeancier(acces, lecture, paires)`, C-4-16 : l'année y est déjà validée, la lecture des acomptes saisis
s'ajoute à ses lectures) ; aucune route neuve. Le paiement des périodes, servi par 87-4 dès sa livraison
(`paiement_de_la_version`, Epic 104 repris), suit le reste à payer de l'initiale `yearly` par le paramètre de
`comparaison_de` (AC-10) : cette story met à jour le test T-28 de 87-4 (reste nul → `nothing_due`, reste négatif →
`direction: refund`).

### G. Transverses

**AC-16 — Multi-société.** Toute lecture et toute écriture porte `company_id` ; un acompte d'une autre société est
indiscernable d'un absent (`404`, ou `VAT_INSTALMENT_NOT_FOUND` dans `failed[]`) ; `find_payable` ne lit que la
société ; l'unicité de séquence est par société (deux sociétés peuvent avoir chacune leur acompte n° 1 de 2027).

**AC-17 — RBAC.** Lecture : tous rôles et clés `read`. Écriture : Comptable et Administrateur, clés `read-write` ;
Lecteur → `403` (test) ; clé `read` → `403`. Aucune route fermée aux clés (`admin_pat_denied_e2e.rs` non touché :
saisir un acompte n'est pas plus sensible que déposer un décompte).

**AC-18 — i18n, quatre locales**, bloc `# Story 87-5a` : libellés d'audit (cinq, plus le libellé du type d'entité `audit-log-entity-vat-instalment`), messages des notices, sous les clés de `cle_de_la_notice` (`vat-return-notice-…`, AC-7 ; quatre de l'AC-4, `VAT_INSTALMENTS_TOO_LOW`), messages des refus neufs (`VAT_INSTALMENT_NOT_FOUND`, `VAT_INSTALMENT_PAID`,
`VAT_INSTALMENT_SEQUENCE_TAKEN`), libellé de l'écriture. Traductions réelles. **Pourcentages des messages formatés par la locale** (décision du mainteneur du
2026-12-10 : « 8,1 % » en français) : `params.ratio` et `params.thresholdPercent` restent des chaînes à point dans
l'API, sans zéro final (`"49.99"`, `"40"`, `"50"`), mais l'argument Fluent que `depots_tva::notice()` reçoit (`args`,
déjà mis en forme par l'appelant : `notice()` ne formate rien) passe par les fonctions **existantes**, sans formateur
neuf (C-5a-19) : `kesh_core::accounting::vat_lines::format_vat_rate(&valeur, crate::helpers::langue_taux(
crate::errors::locale_des_messages()))` — `format_vat_rate` (définie dans `vat_lines_documents.rs:239`, ré-exportée
par `vat_lines`, « **seule** fonction serveur
d'écriture d'un taux » : zéros de fin retirés, virgule en français, point ailleurs, « % » compris), `langue_taux`
(`helpers.rs:141`), `locale_des_messages()` (`errors.rs:106`, la locale de `t_args`, `FrCh` sans catalogue, posée par
85-4b) ; patron du message `VAT_RATE_NOT_VALID_AT_DATE`. Rendu : « 49,99 % », « 40 % », « 50 % » en français, « 49.99 % »
en allemand ; en italien et en anglais, la forme que `format_vat_rate` rend à la date du développement (« 49.99% »
aujourd'hui ; la décision #2053 du mainteneur met une espace avant « % » dans les quatre langues ; l'arbitrage du 2026-12-17
(reprises croisées) étend #2053 à `format_vat_rate`, que l'Epic 85 aligne — 87-5a en hérite sans rien écrire). L'argument porte déjà le « % » : les gabarits des quatre locales
écrivent `{ $ratio }` et `{ $thresholdPercent }` **sans** « % » (patron `error-vat-rate-*`, `{ $rates }`). `amount` et `minimum` passent par `kesh_i18n::format_money` (apostrophe,
point : « 1’500.00 »), seul formateur de montants existant, **sans locale** (sa signature `format_money(&Decimal)` ne prend pas de locale ; la décision du 2026-12-10 ne vise que les pourcentages, et les montants gardent la forme du reste de l'application). `sitesTotal` recompté si la garde
compte ces clés. Garde Rust : chaque code de notice a sa clé dans les quatre catalogues. Les libellés **à l'écran**
des codes de `failed[]` (`failed-proposal-label.ts`) sont de 87-5b (D-5b).

**AC-19 — `docs/api-external.md`.** Ligne « Acomptes de TVA » au tableau des droits (lecture et écriture, rôles) ;
section « Les acomptes du décompte annuel — `/api/v1/vat-instalments` » : corps, réponses, notices, refus et leur
ordre, verrou optimiste, acompte payé (note seule modifiable), reste à payer et champ `instalments` du détail d'un
décompte (`annualTax` compris), **`computedAmountDue` du détail et de la liste devenu le reste à payer pour la seule
version initiale retenue** (un rectificatif garde le total de sa période) et **`paymentDueDate`, `paymentStatus`,
`interestFrom` de cette version jugés sur ce reste tant que le montant n'est pas confirmé** (ensuite sur le montant
confirmé) — paragraphe « Échéance et statut du paiement » et § « Référence de
paiement et montant » (`VAT_AMOUNT_DUE_DIFFERS`, montant de comparaison : le reste pour la version retenue) complétés
(AC-10, AC-21), `today` de la liste, avertissement de révocation (aucun sans acompte saisi) ; § « Payer un décompte de TVA par le rapprochement » (104-4) complété :
`kind: "vat_instalment"`, `vatInstalment`, codes `VAT_INSTALMENT_NOT_FOUND` (`details: null`) et `VAT_INSTALMENT_PAID`
(`details { vatInstalmentId, paymentEntryId }`) dans `failed[]` ;
mention « *depuis la release de l'Epic 87* ».

**AC-20 — Manuel et captures.** Aucun contrôle visible : ni capture ni manuel utilisateur ici (87-5b, D-5b). Manuel
d'administration (`docs/manual/fr/chapitres/administration/`, section des sauvegardes et des mises à jour) : une
phrase — la release ajoute la table des acomptes, une sauvegarde antérieure s'y réimporte sans acompte. `.tex`
seulement.

**AC-21 — Migration et contrat.** Une migration non breaking ; routes et champs **ajoutés** seulement (`kind`
`vat_instalment`, champ `instalments` du détail d'un décompte — `annualTax` compris —, `today` de la liste des
acomptes ; `instalments_paid` n'est **pas** un champ de l'API : il vit dans `Comparaison` et dans la trace
`vat_return.payment_set`, le total payé se lit à `instalments.paidTotal`). ⚠️ Un client qui
énumérait `vatLiability.target.kind` rencontrera une valeur neuve. ⚠️ **Changement de contrat, déclaré** : pour la
version initiale retenue d'une année annuelle avec acomptes payés, `computedAmountDue` (liste et détail) devient le reste
à payer (il valait l'impôt entier depuis l'Epic 84), et `paymentDueDate`, `paymentStatus`, `interestFrom` du détail (Epic
104, tant que le montant n'est pas confirmé), `comparison.computedAmountDue` de la proposition et la notice
`VAT_AMOUNT_DUE_DIFFERS` se jugent sur ce reste :
changement de valeur de champs existants, à écrire aux notes de version (si l'Epic 104 et l'Epic 87 sortent dans la même
release, ce n'est pas un changement pour les clients ; la release le tranche). **Aucun autre `computedAmountDue` ne
change** : un rectificatif garde le total de sa période dans la liste et le détail (C-5a-21).

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle, cité au Change Log, lignes relues)** : (a) le code de l'Epic 104 (repris) : `grep -rn
  "VatLiabilityTarget\|montant_de_comparaison\|comparaison_de(\|CreditorReference\|payment_entry_id" crates/` — noms et
  signatures comparés au Contexte et aux Dépendances D-4b ; (b) 87-4 est fusionnée (`vat_calendar.rs`, constantes,
  `annee_unique`, `paiement_de_la_version`) ; (c) les migrations de la branche (`ls crates/kesh-db/migrations | tail`) :
  `20261219000001` la dernière ; (d) les comptes et listes de l'AC-3 et de l'AC-2 recomptés ; (e) l'inventaire de l'AC-14
  relevé (`grep -rn "vat_instalments" crates/*/src`) ; (f) l'inventaire de l'AC-10 relevé (`grep -rn
  "comparaison_de(\|montant_de_comparaison(\|montant_calcule(" crates/kesh-api/src`). (AC-1–AC-3, AC-10, AC-12, AC-14,
  AC-15)
- [x] **T1 — T0 des contraintes** (AC-1 bis), puis **tests d'abord** (section « Tests prescrits »), constatés rouges.
- [x] **T2 — Migration et gardes** (AC-1, AC-2, AC-3) — gate complet `kesh-db` même en cours de boucle.
- [x] **T3 — kesh-core** : `vat_instalments.rs` (AC-4, AC-5) ; `acomptes_de_l_echeancier` dans `vat_calendar`
  (AC-15) ; aucun changement de `montant_de_comparaison` (AC-5, AC-10) ; `comparaison_de`, `est_l_initiale_retenue` et
  `montant_calcule_servi` sont en kesh-api (`paiement_tva.rs`, T5).
- [x] **T4 — kesh-db** : entité, dépôt `vat_instalments.rs`, bras `Instalment` de `vat_liabilities.rs`, rang 4 bis
  inscrit (AC-6, AC-12, AC-13).
- [x] **T5 — kesh-api** : routes, service, registres (`lib.rs`, `routes/mod.rs`), erreurs neuves, audit ; `paiement_tva`
  (`comparaison_de` étendue, `est_l_initiale_retenue`, `montant_calcule_servi`, `paiement_de_la_version` étendue d'un paramètre, signatures de l'AC-10, tests T-3 de 87-4
  mis à jour) et ses
  appelants (détail, liste, proposition, `PUT …/payment`, échéancier) ; candidate et vue d'annulation (types `Option`),
  libellé d'écriture (AC-7–AC-12, AC-15–AC-17).
- [x] **T6 — kesh-reconciliation / acceptation** : libellé d'écriture, faits d'affichage ; aucune règle de note neuve
  (AC-12).
- [x] **T7 — Inventaire** (AC-14).
- [x] **T8 — i18n, audit, docs** (AC-18–AC-20).
- [x] **T9 — Mutations** (section « Mutations prescrites »).
- [x] **T10 — Gates** au dernier commit de code : `cargo fmt`, `clippy -D warnings`, nextest complet, Vitest
  (`i18n-keys`), E2E partiel du rapprochement et des décomptes ; `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

### Tests prescrits (écrits avant le code ; chacun rougit sans lui)

**Schéma, `crates/kesh-db/tests/vat_instalments_schema.rs`** (`#[sqlx::test(migrations = "./test-schema")]`)

- **T-1** les refus de l'AC-1 bis (chaque contrainte, une insertion qui la viole → erreur nommée par la contrainte).
- **T-2** la contrainte RF égale à celle de `vat_returns` (expressions comparées depuis `information_schema`).
- **T-3** une écriture référencée par `payment_entry_id` ne se supprime pas (`RESTRICT`) ; la même écriture ne paie
  pas deux acomptes (`uq_vat_instalments_payment_entry`).

**Pur, `crates/kesh-core/src/accounting/vat_instalments_tests.rs`**

- **T-4** notices de l'AC-4 : année non réglée (seule `YEAR_NOT_YEARLY`, même séquence 4 ou 100 CHF) ; `quarterly` (idem) ; `yearly` effective séquence 3 au 30.11 (aucune) ;
  TDFN séquence 2 (`SEQUENCE_UNEXPECTED`) ; date au 31.05 (`DUE_DATE_UNEXPECTED`, attendue 30.05) ; 499.99 en
  effective, 999.99 en TDFN (`BELOW_MINIMUM`) ; 500.00 (aucune) ; ordre de `NOTICE_CODES`.
- **T-5** révocation : impôt 10 000, acomptes 4 999.99 → notice, ratio `49.99` (arrondi vers le bas, jamais `50` à côté de la notice) ; 4 000 → ratio `40` (sans zéro final) ; 5 000.00 → aucune ;
  TDFN 3 499.99 → notice, 3 500.00 → aucune ; impôt 0 ou négatif → aucune ; aucun acompte saisi (0) pour un impôt de
  10 000 → aucune (Q-5a-6).
- **T-6** *(retiré en validation P5 : le reste à payer est la branche `Some` de `montant_de_comparaison`, éprouvée par
  le T6 de 104-3 ; le cas du trop-versé se joue à l'API, T-26.)*
- **T-7** `acomptes_de_l_echeancier` : aucun saisi → légaux ; un saisi → `recorded` et le seul saisi ; payé, ouvert,
  en retard (`interestFrom`).
- **T-8** choix de la version qui reçoit `Some(total)` (`crates/kesh-api/src/services/paiement_tva` tests, appel réel de
  `comparaison_de`) : `est_l_initiale_retenue` — initiale `yearly` déposée, `reopened`, `superseded` → vrai ; initiale
  trimestrielle, rectificatif, concordance, brouillon, révision 2 → faux ; `comparaison_de` pour la version retenue →
  `computed_amount_due` réduit, `instalments_paid` posé ; pour les autres → valeurs de 104-3 T6 rejouées (`None`) ;
  `paid_total = 0` → `Some(0)`, reste = impôt ; `montant_calcule_servi` : version retenue → le reste, **rectificatif → le
  total de la période** (`montant_calcule`, non le delta ; mutation M-12).
- **T-8b** inventaire des sites du montant calculé et du montant de comparaison (AC-10), par lecture des sources, diff
  dans les deux sens : tout site qui écrit `computed_amount_due` (champ de struct `computed_amount_due:`, ou clé
  `details["computed_amount_due"]`), qui appelle `montant_calcule(` ou `comparaison_de(`, hors de leurs définitions, de
  `montant_calcule_servi`, de `paiement_de_la_version` et des tests, est dans le tableau avec son statut (le motif
  `computed_amount_due:` seul ne voit pas les traces d'audit, qui écrivent une clé de `details`) ; un site qui garde
  `montant_calcule` y porte son motif (trace datée, ou version non retenue). **Exclusions écrites du motif
  `computed_amount_due:`**, parce qu'elles **convertissent** une `Comparaison` déjà calculée sans rien calculer :
  `ComparaisonRendue` de la proposition (`paiement_tva.rs:486`, champ `computed_amount_due:` `:488`,
  `comparaison.computed_amount_due`) et la conversion
  partagée que 87-4 en extrait (sa C-4-22) ; le test les nomme dans une liste d'exceptions, motif écrit, et rougit
  si l'une d'elles lit autre chose que `comparaison.computed_amount_due`.

**Dépôt, `crates/kesh-db/tests/vat_instalments_repository.rs`**

- **T-9** création, doublon de séquence (même société → violation ; autre société → admis), liste par séquence,
  `find_by_id` d'une autre société → `None`.
- **T-10** `update_in_tx` : version périmée → `OptimisticLockConflict` ; id d'une autre société → `NotFound` ;
  `version + 1` ; `payment_entry_id` intact.
- **T-11** totaux : saisis et payés, `0` si vide.
- **T-12** cible `Instalment` : `find_payable` rend un acompte non payé et pas un payé (fusion avec les décomptes,
  borne de 200 et tri de la note : acompte à `due_date`, révision 0) ; `lock_payable_in_tx` en ordre
  (test d'interblocage : une acceptation et un `PUT` concurrents se sérialisent sans 1213 — patron 84-1 AC-12) ;
  `mark_paid_in_tx` deux fois → `Invariant` ; `find_by_payment_entry` rend l'acompte ; `clear_payment_in_tx`.
- **T-12b** (ordre) : une acceptation d'acompte ∥ un `PUT …/payment` du décompte annuel de la même année, et une
  annulation d'acompte ∥ un `PUT` de la note du même acompte : se sérialisent sans 1213.
- **T-32** plan : `EXPLAIN` de la seule lecture ordinaire `VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL` (AC-12, sans
  `FOR UPDATE`) : index `uq_vat_instalments_payment_entry` ; et aucun verrou d'intervalle : une transaction tient la
  forme verrouillante sur une écriture qui ne paie rien (résultat `None`), une seconde pose un `payment_entry_id` voisin
  sur un acompte (`mark_paid_in_tx`) sans attendre (délai court, aucun `1205`).
- **T-33** `VatLiabilityKind::ALL` (104-4 T-33) rejoué avec la sorte `Instalment` : une sorte retirée de `ALL`, ou un
  corps de `find_payable` qui ne parcourt pas `ALL`, rougit.

**API, `crates/kesh-api/tests/vat_instalments_e2e.rs`** (neuf)

- **T-20** `POST` : `201`, notices ; `amount` 0, −1, 1.234 → `400` ; RF invalide → `400 VAT_RF_REFERENCE_INVALID` ;
  RF espacée minuscule → stockée normalisée ; séquence prise → `409 VAT_INSTALMENT_SEQUENCE_TAKEN` ; champ inconnu
  → `400` ; date hors bornes → `400` (garde des dates).
- **T-21** `PUT` / `DELETE` : version périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; autre société → `404
  VAT_INSTALMENT_NOT_FOUND` ; valeurs identiques → `200` sans trace ni `version + 1` ; `PUT` sans `rfReference` garde la référence, `rfReference: null` et `""` l'effacent, de même pour `note` (C-5a-18) ; sur un acompte payé **qui porte une référence**, `rfReference: null` → `409 VAT_INSTALMENT_PAID` et `rfReference` absent → `200` (sur un acompte payé sans référence, `rfReference: null` ne change rien : `200` sans trace).
- **T-22** acompte payé (montage par le rapprochement : transaction bancaire, `POST /reconciliation/accept` type
  `vat_liability` cible `vat_instalment`) → `DELETE` `409 VAT_INSTALMENT_PAID` ; `PUT` du montant `409` ; `PUT` de
  la note seule `200` ; l'écriture banque ↔ compte de décompte existe, libellé dans la langue comptable ; audit
  `vat_instalment.paid` aux clés `snake_case` de `vat_return.paid`, `direction: "payment"` et `amount_due` compris
  (clé d'API nommée quand l'acceptation vient d'une clé) ; `vat_instalment.created` aux clés `snake_case` ; aucune clé
  `camelCase` dans les `details` des cinq traces `vat_instalment.*`.
- **T-23** proposition : `GET /reconciliation/proposals` d'un débit égal au montant et portant la RF → candidate
  `vat_liability` à 1,00, `target.kind = "vat_instalment"`, `vatInstalment` rempli ; un crédit du même montant → aucune.
- **T-24** annulation du rapprochement → contre-passation, `paymentEntryId` remis à `null`, audit
  `vat_instalment.payment_cancelled` ; un refus (exercice clos) → rien d'écrit, `payment_entry_id` posé.
- **T-25** deux propositions du même lot visant le même acompte → la seconde `VAT_INSTALMENT_PAID` dans `failed[]`
  (`details { vatInstalmentId, paymentEntryId }`, ce dernier celui de la première) ; une proposition visant un acompte
  d'une autre société → `VAT_INSTALMENT_NOT_FOUND`, `details: null` ; le lot rend
  `200`.
- **T-26** reste à payer : année `yearly` effective, initial déposé (impôt 12 000), deux acomptes payés (3 000 chacun),
  un ouvert → `GET /vat-instalments` `summary.remainingToPay = "6000.00"` ; `GET /vat-returns/{id}` `instalments`
  idem (`annualTax = "12000.00"`) et `computedAmountDue = "6000.00"` ; `PUT …/payment` avec 6 000 → aucune `VAT_AMOUNT_DUE_DIFFERS` ; avec
  12 000 → la notice ; trop-versé (impôt 4 000, acomptes payés 4 500) → `remainingToPay = "-500.00"`. **Statut de
  paiement du détail** (horloge fixée après la fin février de l'année suivante, montant non confirmé) : reste 6 000 →
  `paymentStatus = "overdue"`, `paymentDueDate` = l'échéance de la période ; acomptes payés égaux à l'impôt (reste nul) →
  `paymentStatus = "nothing_due"`, `paymentDueDate: null`, `interestFrom: null` (sans l'extension de `comparaison_de` :
  `overdue` sur l'impôt entier — mutation M-13) ; trop-versé → `paymentDueDate` = jour du dépôt + 60 (remboursement) ;
  **montant confirmé** à l'impôt entier (12 000) avec reste 6 000 → le statut et l'échéance se jugent sur les 12 000
  confirmés (`paiement_tva::montant_utilise`, extraite par 87-4 AC-4 ; règle C-3-16 de 104-3), et la notice `VAT_AMOUNT_DUE_DIFFERS` signale l'écart ;
  `GET /vat-returns` : la ligne de l'initiale porte `computedAmountDue = "6000.00"`, **un rectificatif déposé de la même
  année garde le total de sa période** (non le delta ; mutation M-12) ; la proposition (`GET …/payment/proposal`) porte
  `comparison.computedAmountDue = "6000.00"`.
- **T-27** révocation : acomptes saisis 4 000 pour un impôt de 10 000 → `VAT_INSTALMENTS_TOO_LOW` dans `notices` et
  dans `instalments.notices` du détail, `params.ratio = "40"` et `params.thresholdPercent = "50"`, le message français
  de la notice portant « 40 % » et « 50 % », le message allemand « 40 % » ; acomptes 4 999.99 → `ratio = "49.99"`,
  « 49,99 % » en français, « 49.99 % » en allemand ; en italien et en anglais, la chaîne que rend
  `format_vat_rate` pour la même valeur (le test compare à son appel, non à un littéral : la forme suit #2053 quand
  l'Epic 85 l'applique) (AC-18, C-5a-19) ; **avec un rectificatif déposé** (l'initiale `superseded`) : `annualReturnId`
  et `remainingToPay` restent ceux de l'initiale, et le détail du rectificatif porte `instalments: null` ; un décompte
  initial en brouillon : `instalments: null`.
- **T-27b** écart de paiement : un acompte de 3 000 payé par une transaction de 2 900 (acceptation à `amountGap` −100) :
  `remainingToPay` impute **2 900** (C-0-26 : le reste augmente de 100 par rapport au montant saisi), `paidTotal`
  2 900, l'écriture porte 2 900, l'audit `vat_instalment.paid` porte l'écart, la notice d'écart informe.
- **T-28** échéancier : un acompte saisi → `GET /vat-calendar` `instalments.source = "recorded"`.
- **T-28b** année `quarterly` avec un acompte saisi : `GET /vat-calendar` rend `instalments.source = "recorded"`.
- **T-29** multi-société (AC-16) et RBAC (AC-17) : Lecteur lit et reçoit `403` en écriture ; clé `read` idem ; clé
  `read-write` crée ; service `acomptes_de_l_annee` (R7) : canal refusé → `Forbidden` avant la validation (année absente
  ou doublée comprise) et avant toute lecture ; contrôle positif sur une `Lecture` en lecture seule ; `today` servi.
- **T-30** sauvegarde (AC-3) : aller-retour et sauvegarde antérieure (tests nommés à l'AC-3), export CSV.

**Inventaire, `crates/kesh-api/tests/vat_instalments_inventory.rs`** (ou extension de `vat_payment_inventory.rs` de
104-4)

- **T-31** l'inventaire de l'AC-14 (diff dans les deux sens).

### Mutations prescrites (chacune jouée, rougeur relevée au Change Log, code rétabli)

- **M-1** retirer le refus « payé » du `DELETE` (et le `WHERE payment_entry_id IS NULL`) → T-22.
- **M-2** autoriser le changement de montant d'un acompte payé → T-22.
- **M-3** `<` → `<=` dans `notice_de_revocation` → T-5.
- **M-4** seuil TDFN pris à 50 % → T-5. **M-4b** garde « aucun acompte saisi » retirée → T-5.
- **M-5** `Some(paid_total)` passé aussi au rectificatif → T-8 (et l'invariant de 104-3).
- **M-12** `ResumeDuDepot` et `DetailDuDepot` passés par `comparaison_de` pour toute version (le rectificatif sert son
  delta au lieu du total) → T-8, T-26.
- **M-13** un appelant de `comparaison_de` (le détail) passe `0` au lieu du total lu : le statut de paiement reste jugé
  sur l'impôt entier → T-26.
- **M-6** `company_id` retiré de `find_by_id` → T-9, T-21.
- **M-7** `update_in_tx` qui écrit aussi `payment_entry_id` → T-31 (inventaire) et T-10.
- **M-8** bras `Instalment` de `find_payable` qui propose aussi les acomptes payés → T-12, T-23.
- **M-9** ordre des verrous inversé (ligne d'acompte prise avant l'exercice) → T-12b (interblocage) ; **M-10** `find_by_payment_entry` d'acompte qui prend le verrou sur la lecture par index (`FOR UPDATE` ajouté à
`VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL`) au lieu de la ligne trouvée par sa clé primaire, ou qui lit par un autre index → T-32 ; **M-11** `paid_total_by_year` lu `FOR UPDATE` → T-12b.

### Fichiers

- Neufs : `crates/kesh-db/migrations/20261219000001_vat_instalments.sql`,
  `crates/kesh-db/src/entities/vat_instalment.rs`, `crates/kesh-db/src/repositories/vat_instalments.rs`,
  `crates/kesh-core/src/accounting/{vat_instalments.rs, vat_instalments_tests.rs}`,
  `crates/kesh-api/src/routes/vat_instalments.rs`, `crates/kesh-api/src/services/acomptes_tva.rs`,
  `crates/kesh-db/tests/{vat_instalments_schema.rs, vat_instalments_repository.rs}`,
  `crates/kesh-api/tests/{vat_instalments_e2e.rs, vat_instalments_inventory.rs}`.
- Modifiés : `test-schema/0001_schema_squash.sql`, `migrations.sha384`, `docs/migrations-idempotence-audit.md`,
  `crates/kesh-db/src/{backup.rs, entities/mod.rs, repositories/mod.rs, repositories/vat_returns.rs (doc de l'ordre
  des verrous ; `verrouiller_exercices_du_paiement` appelée, non extraite), repositories/vat_liabilities.rs}`, `crates/kesh-core/src/accounting/{mod.rs, vat_calendar.rs}`, `crates/kesh-api/src/{lib.rs, routes/mod.rs, routes/vat_returns.rs (clé `instalments_paid` de `vat_return.payment_set`), services/mod.rs, errors.rs (codes neufs), audit_labels.rs,
  services/depots_tva.rs, services/paiement_tva.rs, services/echeancier_tva.rs, routes/reconciliation_vat.rs, exports/global.rs,
  exports/csv_tables.rs, pre_upgrade_backup/tests.rs}`, tests listés à l'AC-3, `audit_route_registry.rs`,
  `crates/kesh-api/tests/{audit_label_registry.rs (SITES_INDIRECTS), services_motif.rs (HANDLERS_MIGRES)}`,
  `crates/kesh-reconciliation/src/vat_liability.rs` (bras `Instalment` du `match` du test `t7_tri`, `:308`),
  `crates/kesh-db/tests/vat_liabilities_repository.rs` (assertions de `t10_lock_payable_juge_l_eligibilite` sous la
  forme par sorte du refus, C-5a-22),
  tests T-3 de 87-4 (argument `Decimal::ZERO`, AC-10),
  `crates/kesh-i18n/locales/*/messages.ftl`, `docs/api-external.md`, une phrase du manuel d'administration. Aucun
  formateur neuf : ni `kesh-i18n/src/formatting.rs`, ni `errors.rs` pour une aide de locale (`locale_des_messages`
  existe, C-5a-19).
- Pas de PDF, pas de `CHANGELOG.md`.

### Dérogation à la règle de splitting

Modules : kesh-db (migration, dépôt, sauvegarde), kesh-core, kesh-api (routes, rapprochement, détail du décompte,
exports), i18n, documentation — cinq, plus le prolongement de trois sites posés par l'Epic 104. La règle des cinq
modules est à la limite. **Dérogation** : le fichier d'epic place migration, routes, paiement et imputation dans la
même story (kickoff, C-0-2) ; le paiement n'ajoute qu'un **bras** à des `match` exhaustifs préparés par 104-4 pour
cela (aucune route, aucun type d'acceptation neuf) ; l'imputation passe par le point d'entrée de 104-3, `comparaison_de`, vers une fonction pure dont l'argument est déjà posé (AC-5, AC-10). Découpage proposé si la
validation le juge nécessaire (**non appliqué**) : 87-5a1 (migration, dépôt, routes CRUD, audit, sauvegarde, export)
puis 87-5a2 (cible `Instalment`, reste à payer, révocation, échéancier). Risque accepté : gate `kesh-db` complet à
chaque passe.

### References

- Conception : § 0 (principes 5, 6), **§ 6.3**, § 9.1 (TVA-7.5), § 11 (risques 5 et 12) ; `droit-tva.md` § 3.2, § 6.
- Fichier d'epic : principe 7, noms partagés (migration, routes, refus, audit), ligne 87-5a, interfaces de l'Epic 104.
- Registre : C-0-1, C-0-2, Q-0-4. Registre de l'Epic 104 : C-0-2, C-0-9.
- Fiches : `84-1-schema-persistance.md` (patron d'une table neuve), 104-1, 104-3, 104-4 (branche de l'Epic 104).
- `CLAUDE.md` : § Migration breaking policy (P1–P8), § Pattern batch, § Un appariement automatique propose, il ne crée
  jamais, § Test Locally First (exception `kesh-db`), § Inventorier les sites non résolus.

## Dépendances (ce que la fiche attend, à recontrôler par la validation et à l'étape 0)

- **D-4 — 87-4 (fiche sœur)** : (a) `kesh-core/src/accounting/vat_calendar.rs` avec `ACOMPTES_EFFECTIVE`,
  `ACOMPTES_TDFN`, `PART_D_ACOMPTE_*`, `MINIMUM_D_ACOMPTE_*`, `acomptes_attendus(reglage)`, `statut_d_acompte(due_date,
  saisi: Option<(bool, Decimal)>, aujourd_hui)` (signature de 87-4 AC-5, reprise ici ; `saisi = None` → `expected`, acompte
  légal ; `saisi = Some((rapproche, montant))` pour un acompte saisi, `montant` toujours positif, `nothing_due` n'y étant
  donc jamais servi) rendant `StatutDAcompte { status, interest_from }`, qui délègue à `statut_du_paiement(rapproche,
  montant, echeance, aujourd_hui)` de 104-3 (signature de AC-22, C-3-19 : `open`, `paid`, `overdue`, `nothing_due`) ;
  (b) la réponse de
  `GET /vat-calendar` porte déjà `instalments.source`, `items[].amount`, `items[].instalmentId` (contrat inchangé ici) ;
  (c) l'aide `annee_unique` ; (d) `paiement_tva::paiement_de_la_version(v, remplacee, aujourd_hui)` (87-4 AC-4, C-4-22),
  livrée à trois paramètres par 87-4 ; cette story l'étend du paramètre `acomptes_payes_de_l_annee` (signatures cibles
  à l'AC-10) et met à jour ses appelants et les tests T-3 de 87-4.
- **D-5b — 87-5b (fiche sœur)** : écran de saisie et liste ; libellés à l'écran des codes `VAT_INSTALMENT_NOT_FOUND`,
  `VAT_INSTALMENT_PAID` dans `failed-proposal-label.ts` ; branche `vat_instalment` de la candidate au rapprochement et
  du dialogue d'annulation ; panneau du reste à payer ; manuel utilisateur et captures. 87-5b lit exactement les
  formes des AC-7 à AC-10 et AC-12.
- **D-4b — Epic 104** (repris dans la branche le 2026-12-17, `8fc4dc290` ; code lu à l'étape 0) :
  (a) 104-1 : `vat_returns.payment_entry_id` (même tri `MatchedBankTransaction` dans
  `journal_entries_modification.rs`), compte `VatSettlement` et son aide ; écriture de décompte au crédit du compte de
  décompte pour l'impôt entier ;
  (b) 104-3 : `CreditorReference::parse` et `VAT_RF_REFERENCE_INVALID` ; `montant_de_comparaison` et `Comparaison`
  dans `kesh-core/src/accounting/vat_payment.rs`, **avec** l'argument `acomptes_payes`, sa branche `Some` et le champ
  `instalments_paid` (C-3-20), `notices_du_montant`, réponse de `PUT …/payment` par
  `detail_de_l_enregistrement` ; `paiement_tva::comparaison_de` (seul appelant de `montant_de_comparaison`, `None` en
  dur), `echeance_et_statut`, `comparaison_lue` ;
  (c) 104-4 : `vat_liabilities.rs` (enum et `VatLiabilityKind` + `ALL` + T-33, `VAT_RETURN_BY_PAYMENT_ENTRY_SQL` et son plan, six fonctions sans `_` (AC-12), `PayableVatLiability`, `PayableFacts`, noms
  d'audit), `VAT_PAYABLE_LIMIT`, JSON `{ kind, id }`, `accept_one_vat_liability` et son mappage partagé, annulation
  `ReconciliationKind::VatLiability { target }` et `refine_vat_liability`, inventaire AC-16, libellé dans la langue
  comptable ; l'ordre des verrous du dépôt des décomptes ;
  (d) 104-5 : le détail `GET /vat-returns/{id}` lu par l'écran (champ `instalments` additif lu par 87-5b).
  Si un nom diffère à la reprise, la fiche se réaligne à l'étape 0 et l'écrit au Change Log.
- **D-84 — Epic 84** : `vat_returns`, `depots_tva::montant_calcule`, `detail_de_l_enregistrement`, ordre des verrous,
  patron 84-1 des points de contact d'une table (sur la branche).
- **D-85 — Epic 85** (repris, `a3e000764`) : réemploie `format_vat_rate` (`vat_lines`), `langue_taux` (`helpers.rs`)
  et `errors::locale_des_messages()` (85-4a, 85-4b) pour les pourcentages des messages (AC-18, C-5a-19) ; l'alignement
  de `format_vat_rate` sur #2053 (espace avant « % » en italien et en anglais, arbitrage du 2026-12-17) est de
  l'Epic 85, 87-5a en hérite ; ses migrations `20261214000001_vat_documents.sql` et
  `20261217000001_invoice_reverse_charge.sql` précèdent celle-ci (ordre contrôlé, AC-2).
- **D-86 — Epic 86 (TDFN)** : sa migration `20261218000001_vat_activities.sql` est **antérieure** à celle-ci (AC-2 (5)) ; seuils et acompte unique de la TDFN tenus par les constantes ; l'écriture de décompte en
  TDFN (refusée par 104-1 jusqu'à l'Epic 86) ne change pas le paiement d'un acompte (banque ↔ compte de décompte).
- **D-83 — Epic 83** : aucune (le paiement d'un acompte ne touche aucun compte de TVA due ni d'impôt préalable).
- **D-88 — Epic 88 (gels)** : l'écriture de paiement passe par `create_in_tx`, sa contre-passation par
  `reverse_in_tx` : les gels s'appliquent ; la table des acomptes n'est pas une ligne d'écriture, aucun gel ne la vise.

## Notes de version

- ⚠️ **Migration** `20261219000001_vat_instalments` : une table neuve, celle des acomptes de TVA (DDL seul) ; faites
  une sauvegarde complète avant la mise à jour. Une sauvegarde antérieure s'y réimporte, sans acompte.
- **Acomptes du décompte annuel** : les acomptes facturés par l'AFC se saisissent (montant, échéance, référence RF,
  note) ; leur paiement est **proposé** au rapprochement bancaire et l'accepter passe l'écriture banque ↔ compte de
  décompte TVA ; le décompte annuel montre ce qui reste à payer une fois les acomptes payés imputés ; Kesh avertit
  quand les acomptes paraissent trop bas au regard de la révocation du décompte annuel (moins de 50 % de l'impôt,
  35 % en TDFN). Rien n'est jamais refusé pour un acompte inattendu : Kesh le signale.
- **API** : routes neuves `GET|POST /api/v1/vat-instalments`, `PUT|DELETE /api/v1/vat-instalments/{id}` ; cible
  `kind: "vat_instalment"` de la proposition `vat_liability` ; champ `instalments` du détail d'un décompte ; refus
  `404 VAT_INSTALMENT_NOT_FOUND`, `409 VAT_INSTALMENT_PAID`, `409 VAT_INSTALMENT_SEQUENCE_TAKEN`. ⚠️ Pour un décompte
  initial d'une année annuelle avec acomptes payés, `computedAmountDue` est le reste à payer, et l'échéance et le statut de
  paiement de ce décompte (`paymentDueDate`, `paymentStatus`, `interestFrom`) se jugent sur ce reste tant que le montant
  à payer n'est pas confirmé ; un rectificatif
  garde le total de sa période.

## Choix autonomes et questions produit

### Choix

- **C-5a-1** — **Notices, jamais de refus**, pour l'année non annuelle, la séquence, la date et le minimum (principe 5 ;
  l'AFC peut facturer autrement). Seuls l'impossible (montant ≤ 0, séquence hors 1–3, RF invalide, doublon) se refuse.
- **C-5a-2** — **`year` = année de TVA** (année civile, art. 34 al. 2), non l'exercice comptable.
- **C-5a-3** — **Reste à payer sur l'initial seulement** : les acomptes s'imputent sur le décompte annuel initial ; un
  rectificatif porte son delta, une concordance le sien.
- **C-5a-4** — **`year` et `sequence` immuables** après création (supprimer et recréer) : ils forment la clé métier et
  l'unicité ; un `PUT` qui les change compliquerait le verrou et l'audit pour un geste rare.
- **C-5a-5** — **Acompte payé : la note reste modifiable**, montant, échéance et référence figés (`409
  VAT_INSTALMENT_PAID`) — patron Q-0-2 de l'Epic 104 pour un décompte payé.
- **C-5a-6** — **Code neuf `409 VAT_INSTALMENT_SEQUENCE_TAKEN`** (non prévu par le fichier d'epic, qui le permet en le
  disant) pour le doublon `(company_id, year, sequence)`.
- **C-5a-7** — **`uq_vat_instalments_payment_entry`** : une écriture paie un acompte au plus (symétrique de
  « un décompte, un paiement accepté », 104-4 AC-10) ; colonne posée dès la migration (principe 7 : tout d'emblée).
- **C-5a-8** — **Rôle d'écriture** : celui du dépôt d'un décompte (Comptable et Administrateur, clés `read-write`).
- **C-5a-9** — **Borne de lecture commune** des cibles payables (`VAT_PAYABLE_LIMIT`, 104-4 C-4-9) pour décomptes et
  acomptes, par date décroissante. Angle mort hérité : au-delà de la borne, rien n'est proposé.
- **C-5a-10** — **Rang 4 bis** de l'ordre des verrous pour `vat_instalments` (après les versions `vat_returns`, avec la règle de l'AC-12 : aucun geste qui tient des versions ne verrouille un acompte ; le rang 2 est sauté), inscrit
  au doc-comment de l'ordre unique.
- **C-5a-11** — **Révocation jugée sur les acomptes saisis** (montants fixés par l'AFC), payés ou non, contre l'impôt de
  l'initial déposé ; avant le dépôt, aucune notice ; sans acompte saisi, aucune non plus (Q-5a-6).
- **C-5a-12** — **Service `acomptes_tva.rs`** (nom français des services), **deux `Exigence` nommées** (R3 : une par
  opération, à côté du service) : `EXIGENCE_LIRE_ACOMPTES` (`Role::Consultation`) pour la lecture, `EXIGENCE_SAISIR_ACOMPTES`
  (`Role::Comptable`) pour les trois écritures ; `portee_mcp: None`. (La première rédaction réemployait celle du dépôt
  « si elle convient » : la règle R3 veut une constante par opération.)
- **C-5a-13** — **Le reste à payer impute les montants saisis** des acomptes payés (ce que l'AFC a facturé et que
  Kesh a rapproché), non les montants des écritures : lire le montant réellement débité sur le compte de décompte
  exigerait une jointure sur les lignes d'écriture et la désignation du compte à la date du paiement, pour un écart
  rare (`amountGap`, signalé à l'acceptation et à l'audit). Angle mort écrit (AC-10, T-27b) ; **à tracer en issue** si
  le mainteneur veut le solde exact. *(Revue de code P1, M-1 : l'écart est désormais signalé par la notice
  `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` à la proposition, à l'acceptation et sur l'acompte payé ; l'issue du solde exact
  est proposée au rapport de remédiation.)* **Tranchée le 2026-12-19 : décision du décideur TVA (C-0-26)** : le reste à payer impute le **montant payé** de chaque acompte — celui que le grand
  livre débite au compte de décompte, la somme des débits de l'écriture de paiement —, non le montant saisi ; la
  notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` reste, purement informative ; `invoicedTotal` et l'avertissement de
  révocation restent sur les montants saisis.
- **C-5a-14** — **La version initiale retenue** pour le reste à payer et l'avertissement de révocation est la version
  `initial`, révision 1, période 1, `periodicity = yearly`, non brouillon, de n'importe quel statut, lue à son
  instantané (`method`, montant calculé) : les acomptes s'imputent sur l'initial même quand un rectificatif l'a
  remplacé (C-5a-3).

- **C-5a-15** — **`today` servi par `GET /vat-instalments`** : la date qui juge `status` et `interestFrom`, comme
  `today` de l'échéancier (87-4, C-4-6), pour que l'écran n'en calcule aucune ; champ additif, sans effet sur les
  statuts (reprise demandée par la validation P1 de 87-5b, retenue en P2).
- **C-5a-16** — **Service de lecture sur les paramètres bruts** (`paires`), patron du service de l'échéancier (87-4
  C-4-16) : `exiger` d'abord, la validation de l'année ensuite, dans le service (R2, R6, R7). Le patron plus ancien de
  `depots_de_l_annee` (année validée au handler) n'est pas suivi : il ferait valider avant le refus.
- **C-5a-17** — **Clés des `details` d'audit en `snake_case`, pour les cinq traces `vat_instalment.*`** et pour la clé
  `instalments_paid` ajoutée à `vat_return.payment_set`, comme les traces `vat_return.*` de l'Epic 84
  (`computed_amount_due`, `period_start`, `rounding_5ct` : `routes/vat_returns.rs:334-341`) et selon l'arbitrage
  C-0-19 du registre de l'Epic 104 (104-4 C-4-19). `created`, `.updated`, `.deleted` sont écrites par les routes de cette
  story ; `.paid` et `.payment_cancelled` par le code **générique** de 104-4 (`details` bâtis une fois pour les deux
  cibles, `direction` et `amount_due` compris), sans branche par cible. Les clés des réponses de l'API restent en
  `camelCase`. *(Validation P5 : la rédaction de la P4, qui reprenait des clés `camelCase` alors prêtées à
  `vat_return.paid`, est défaite — 104-4 les écrit en `snake_case` depuis sa P6.)*
- **C-5a-18** — **Champ optionnel absent d'un `PUT` = valeur inchangée** (`rfReference`, `note`) ; une valeur vide ou
  blanche l'efface (`null`) ; `null` explicite et chaîne vide sont deux écritures de la même intention. Un `PUT` qui
  n'envoie que la note ne lit donc pas la référence comme `null` (reprise de la validation de 87-5b, T-21). `dueDate`
  et `amount` restent requis à chaque `PUT`. **Réalisation** : `rfReference` et `note` du corps du `PUT` sont des `Option<Option<String>>` sous
  `#[serde(default, deserialize_with = "crate::helpers::double_option")]` (aide existante, `helpers.rs:134`, patron
  `routes/reconciliation_rules.rs:162` ; sans `default`, un champ absent serait refusé) : `None` = absent, `Some(None)` =
  `null`, `Some(Some(s))` = une chaîne, rognée, vide → effacement. `dueDate` et `amount` restent des champs requis
  ordinaires (garde `dates_recues_garde.rs` pour `dueDate`).
- **C-5a-19** — **Pourcentages des messages** (décision du mainteneur du 2026-12-10, « 8,1 % » en français) :
  **aucun formateur neuf** — `format_vat_rate(&valeur, langue_taux(locale_des_messages()))`, les fonctions existantes
  de l'Epic 85 (`vat_lines`, `helpers.rs:141`, `errors.rs:106`), patron du message `VAT_RATE_NOT_VALID_AT_DATE` :
  virgule en français, point ailleurs, **sans zéro final** (« 40 % », « 49,99 % »), « % » posé par la fonction (les
  gabarits ne l'écrivent pas) ; la forme de l'italien et de l'anglais suit `format_vat_rate` (#2053, alignement de
  l'Epic 85). La valeur n'est pas réarrondie (le `ratio` est déjà tronqué à deux décimales, AC-5). Les `params` de
  l'API restent des chaînes à point, sans zéro final elles aussi (`"40"`, `"49.99"`, `"50"`). *(Étape 0, P1 ciblée,
  M-1, arbitrage du coordinateur : la rédaction précédente créait `kesh_i18n::format_percent` et une aide
  `errors::locale_des_messages` qui existe déjà ; `format_rate` de `kesh-report` n'existe plus.)* Réversible.

- **C-5a-20** — **Le choix de la version qui reçoit les acomptes vit dans `comparaison_de`** (prédicat
  `est_l_initiale_retenue`, un seul site), et le total vient des appelants (une lecture `paid_total_by_year` par requête,
  sans verrou) : `comparaison_de` reste pure, ses quatre usages (détail et échéancier par `paiement_de_la_version`,
  proposition, `PUT …/payment`) reçoivent le même reste. Alternative : laisser chaque appelant décider `Some`/`None` (quatre
  copies du prédicat). *(Étape 0 : la rédaction d'origine prêtait le choix « aux appelants de `montant_de_comparaison` »,
  qui n'en a qu'un, en dur à `None`.)*
- **C-5a-21** — **`computedAmountDue` de la liste et du détail : le reste pour la seule version retenue,
  `montant_calcule` pour toutes les autres** (`montant_calcule_servi`). Motif : faire passer ces champs par
  `comparaison_de` ferait servir le **delta** d'un rectificatif à la place du total de sa période, contrat de
  `GET /vat-returns` et du détail (`docs/api-external.md`), changé en silence. Alternative : servir la comparaison partout
  (changement de contrat à déclarer, hors périmètre de l'epic).
- **C-5a-22** — **Refus de la cible payable par sorte, par les types** : `VatLiabilityRefusal` porte sa sorte et sa
  cible (`Return { vat_return_id, refusal: VatReturnRefusal }`, `Instalment { vat_instalment_id, refusal:
  VatInstalmentRefusal }`), et `refusal_failed_proposal` ne reçoit plus que le refus : un refus de décompte
  (`NotFiled`, `AmountNotConfirmed`, `NothingDue`) n'est pas constructible pour un acompte, ni un couple cible/refus
  discordant. Motif : la chaîne d'appel (`accept_one_vat_liability` → `Result<AcceptedProposal, FailedProposal>`,
  `reconciliation_vat.rs:420-424` ; lot → `ReconciliationError`, `reconciliation.rs:2778-2800`) ne porte aucun
  `AppError`, et un bras d'invariant exigerait d'en changer la signature et l'appelant du lot. Alternative écartée :
  `accept_one_vat_liability` rend `Result<Result<AcceptedProposal, FailedProposal>, ReconciliationError>` et le bras
  acompte rend `ReconciliationError::Db(DbError::Invariant(…))` après `tracing::error!` (patron du même site) — un
  chemin d'erreur pour un cas que les types excluent. *(Étape 0, passe ciblée P2, M-1, arbitrage du coordinateur.)*
  Réversible.

### Questions produit

- **Q-5a-1** — Le **montant confirmé** du décompte annuel (référence RF du portail) est-il le reste après acomptes ?
  Tranché **oui** : la comparaison se fait au reste à payer (AC-10), le montant entier déclenche la notice d'écart. À
  confirmer sur un PDF réel du portail.
- **Q-5a-2** — La révocation se juge-t-elle sur les acomptes **facturés** ou **payés** ? Tranché **facturés** (Info TVA
  15 : « acomptes trop réduits » — c'est leur niveau qui est jugé, non le paiement, dont le retard relève de
  l'intérêt moratoire).
- **Q-5a-3** — **Remboursement d'un trop-versé** d'acomptes (reste à payer négatif) : le remboursement de l'AFC se
  rapproche par la proposition du décompte (montant confirmé négatif) ; aucune cible propre à l'acompte.
- **Q-5a-4** — **Un acompte en dehors d'une année annuelle** (l'AFC peut facturer ce que Kesh ne prévoit pas, principe 5) : admis, signalé (`VAT_INSTALMENT_YEAR_NOT_YEARLY`) ; il se lit au `GET /vat-instalments` et à l'échéancier (AC-15), et se paie par le rapprochement comme les autres (aucun rang `vat_years` à tenir, AC-12).
- **Q-5a-5** — **Plus de trois acomptes ou une séquence 4** : refusé (`400`, limite du schéma et de l'art. 86a : trois au plus) ; c'est le seul refus de forme que l'AFC ne peut pas contredire. Un acompte supplémentaire d'une année exceptionnelle se saisit en note ou en écriture ordinaire.
- **Q-5a-6** — **Avertissement de révocation sans aucun acompte saisi** : tranché **non** — une somme nulle ne dit
  pas si l'AFC n'a rien facturé ou si l'utilisateur n'a rien saisi ; avertir chaque assujetti au décompte annuel qui ne
  saisit pas ses acomptes serait un faux signal permanent (principe 5 : avertir sur le discutable, non sur l'inconnu).
  Dès le premier acompte saisi, le seuil s'applique.

## Dev Agent Record

### Agent Model Used

Modèle A (développement, mode non interactif).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-87/e875a/` : `complet1.log` (nextest complète sur l'état non commité,
10 échecs, corrigés avant le commit — voir le Change Log), `cible1.log` (3 échecs, mêmes familles), `cible2.log`
(66/66), `mut-core.log` et `mut-reste.log` (mutations), `final-disque-plein.log` (interrompu par `/home` plein, sans
valeur), `final.log` (nextest complète au contenu de `461021865`, verte), `clippy.log`, `fmt-final.log`.

### Completion Notes List

- **T0 des contraintes (AC-1 bis)** : joué par les tests `vat_instalments_schema::t1_chaque_contrainte_refuse_sa_violation`,
  `t2_la_reference_rf_a_l_expression_des_decomptes` et `t3_l_ecriture_de_paiement_est_tenue`, sur MariaDB 10.11.19
  (`kesh-mariadb-dev4`), chaque refus asserté par le **nom** de sa contrainte : insertion valide acceptée ;
  `amount` 0 et −1 → `chk_vat_instalments_amount` ; `sequence` 4 et 0 → `chk_vat_instalments_sequence` ; année 999 →
  `chk_vat_instalments_year` ; RF minuscule → `chk_vat_instalments_rf_reference` (expression des décomptes à l'octet,
  T-2) ; note blanche → `chk_vat_instalments_note` ; doublon `(company_id, year, sequence)` → `uq_vat_instalments_slot` ;
  même `payment_entry_id` sur deux lignes → `uq_vat_instalments_payment_entry` ; suppression de l'écriture
  référencée → refusée (`fk_vat_instalments_payment_entry`, `RESTRICT`). Aucune contrainte n'a dû être réécrite.
- **P6 (AC-2.4)** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` → 11 fichiers (86 lignes) :
  `kesh-api/src/pre_upgrade_backup/tests.rs`, `kesh-api/tests/sauvegarde_avant_migration.rs`,
  `kesh-db/tests/{accounts_role_backfill, audit_log_company_id_backfill, closing_accounts_backfill, common/mod,
  grouped_settlements, invoice_lines_revenue_account_backfill, journal_entry_number_sequences_bootstrap,
  lettering_documents_backfill, migrations_upgrade_path}.rs`. Tous résolus par version (`migrations_before(…)`,
  assertion de montage) sauf `migrations_upgrade_path.rs`, positionnel assumé : `assert_eq!(total, 111)` relevé, ligne
  d'historique « Story 87-5a ». P5 recompté depuis la source : 111 fichiers, 111 lignes au tableau, en-tête et `Total`
  à 111, partitions `yes` 14, `tracked-by-sqlx` 97, `no` 0. P7 : DDL seul, rien à trier. Squash régénéré,
  `migrations.sha384` d'une ligne, absence admise au `.keshbackup`.
- **Étape 0, recontrôles (a) à (f)** au code de la branche (tête `8988dcfd3`) : (a) `VatLiabilityTarget`,
  `montant_de_comparaison`, `comparaison_de`, `CreditorReference`, `payment_entry_id` aux noms et signatures des
  Dépendances D-4b ; (b) 87-4 fusionnée (`vat_calendar.rs`, `paiement_de_la_version` à trois paramètres) ; (c)
  `20261219000001` la dernière migration de la branche ; (d) comptes de l'AC-2 et de l'AC-3 recomptés (ci-dessus) ;
  (e) inventaire de l'AC-14 relevé (`grep -rn "vat_instalments" crates/*/src`) ; (f) inventaire de l'AC-10 relevé
  (`comparaison_de(`, `montant_de_comparaison(`, `montant_calcule(`). LOW de la passe ciblée P4 de l'étape 0 (ligne
  trop longue de l'AC-12, l. 472) : rewrappée.
- **AC-10** : `paiement_de_la_version(v, remplacee, acomptes_payes_de_l_annee, aujourd_hui)` ; les tests T-3 de 87-4
  passent `Decimal::ZERO` (`services/paiement_tva.rs`, module de tests).
- **Choix de développement** : `description_d_acompte` est une seconde méthode de `LibellesTva`
  (`routes/reconciliation_vat.rs`), même mise en forme que `description` (langue comptable, BiDi retirées, troncature) —
  aucune structure neuve. L'inventaire de l'AC-14 (T-29a, T-31) étend `vat_payment_inventory.rs` et
  `vat_returns_ecritures_closes.rs` au lieu d'un fichier `vat_instalments_inventory.rs` (option prévue par la fiche).
- **Mutations** (code rétabli après chacune, `git diff` vide) : M-1 → `t10_modification_gardee_par_la_version`,
  `t22_a_t25_paiement_par_le_rapprochement` ; M-2 → `t22_a_t25…` ; M-3 → `t5_revocation_tdfn`,
  `t5_revocation_effective` ; M-4 → `t5_revocation_tdfn` ; M-4b → `t5_aucune_sans_impot_ni_acompte` ; M-5 →
  `t8_les_autres_versions_ne_recoivent_rien`, `t3_rectificatif_delta_nul`, `t26_trop_verse_et_rectificatif` ; M-6 →
  `t9_creation_doublon_liste_et_societe` ; M-7 → `t29a_les_ecrivains_de_payment_entry_id_sont_inventories` ; M-8 →
  `t12_la_cible_acompte` ; M-10 → `t32_la_precision_passe_par_l_index_unique`, `t32_aucun_verrou_d_intervalle` ; M-12 →
  `t8_les_autres_versions_ne_recoivent_rien`, `t26_trop_verse_et_rectificatif` ; M-13 → `t26_reste_a_payer`,
  `t26_trop_verse_et_rectificatif`. **M-9 et M-11 survivent** (aucun test rouge) : les deux gestes de T-12b prennent la
  sentinelle de société en premier, si bien que l'ordre des verrous pris sous elle n'est pas observable — comme tous
  les chemins de production prennent la sentinelle d'abord, ces deux mutations y sont équivalentes. Déclarées sans
  détecteur (repris par la revue de code P1, L-2).
- **Codes interdits** : aucun site neuf de `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN` ; aucun
  comportement ne suppose une période déposée figée.
- **Gates au contenu de `461021865`** : `cargo fmt --check` vert ; nextest complète **9410 exécutés, 9410 passés, 32
  ignorés** (`final.log`, dev4, 1902 s). `clippy -D warnings` vert à 10:54, avant les dernières corrections de tests :
  rejoué au dernier commit de code de la remédiation. `front.sh` et l'E2E partiel n'ont **pas** tourné à `461021865` : la
  revue de code P1 rendait des MEDIUM à remédier dans le code, ils tournent au dernier commit de code de la remédiation.
- **Issues à ouvrir** (texte au rapport `done/dev-5a.md`) : aucune venue du développement lui-même ; celles de la revue
  P1 au rapport de remédiation.
- **Remédiation de la revue P1** (2026-12-19) : voir le Change Log ; gates au dernier commit de code `f51152569` —
  nextest complète 9414/9414, clippy et fmt verts, E2E partiel 6/6 ; `front.sh` vert à `150f133e3` (Vitest 9555/9555),
  rien du frontend changé depuis.

### File List

Neufs : `crates/kesh-db/migrations/20261219000001_vat_instalments.sql`, `crates/kesh-db/src/entities/vat_instalment.rs`,
`crates/kesh-db/src/repositories/vat_instalments.rs`, `crates/kesh-core/src/accounting/vat_instalments.rs`,
`crates/kesh-core/src/accounting/vat_instalments_tests.rs`, `crates/kesh-api/src/routes/vat_instalments.rs`,
`crates/kesh-api/src/services/acomptes_tva.rs`, `crates/kesh-db/tests/vat_instalments_schema.rs`,
`crates/kesh-db/tests/vat_instalments_repository.rs`, `crates/kesh-api/tests/vat_instalments_e2e.rs`.

Modifiés : `crates/kesh-api/src/{audit_labels.rs, errors.rs, exports/csv_tables.rs, exports/global.rs, lib.rs,
pre_upgrade_backup/tests.rs, routes/mod.rs, routes/reconciliation_vat.rs, routes/vat_returns.rs, services/depots_tva.rs,
services/echeancier_tva.rs, services/mod.rs, services/paiement_tva.rs}` ; `crates/kesh-api/tests/{admin_full_export_e2e,
admin_full_import_e2e, audit_label_registry, audit_route_registry, dates_recues_garde, exports_global_e2e,
onboarding_audit_e2e, reconciliation_vat_liability_e2e, services_motif, vat_payment_inventory,
vat_returns_ecritures_closes}.rs` ; `crates/kesh-core/src/accounting/{mod.rs, vat_calendar.rs, vat_calendar_tests.rs}` ;
`crates/kesh-db/{migrations.sha384, src/backup.rs, src/entities/mod.rs, src/repositories/mod.rs,
src/repositories/vat_liabilities.rs, src/repositories/vat_returns.rs, test-schema/0001_schema_squash.sql}` ;
`crates/kesh-db/tests/{journal_entries_modification, lexique_sondes, migrations_fresh_install, migrations_upgrade_path,
vat_liabilities_repository}.rs` ; `crates/kesh-i18n/locales/{de-CH,en-CH,fr-CH,it-CH}/messages.ftl` ;
`crates/kesh-reconciliation/src/vat_liability.rs` ; `docs/api-external.md` ; `docs/migrations-idempotence-audit.md` ;
`docs/manual/fr/chapitres/administration/{sauvegarde-et-restauration.tex, securite.tex}` ;
`frontend/src/lib/features/vat-calendar/{VatCalendarScreen.svelte, VatCalendarScreen.test.ts, vat-calendar.types.ts}`
(échéancier : statut d'un acompte saisi). Aucun PDF, pas de `CHANGELOG.md`.

## Change Log

- 2026-12-10 — Fiche créée (`drafted`), mode non interactif.
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle B) : **0 CRITICAL, 0 HIGH, 10 MEDIUM, 3 LOW** avant
  remédiation, tous venus de la fiche d'origine (aucun recyclage : première passe). Statut laissé à `drafted`.
  Remédié dans la fiche : (M1) clés de notices sous `cle_de_la_notice` (`vat-return-notice-…`) et non
  `vat-instalment-notice-*` — AC-7, AC-18 ; (M2) `ENTITY_TYPES` + libellé `audit-log-entity-vat-instalment` et site
  indirect de `SITES_INDIRECTS` — AC-11, Fichiers ; (M3) inventaire clos des six sites du montant calculé, argument
  `acomptes_payes` de `montant_de_comparaison`, résumé de l'échéancier aligné, reste jamais stocké — AC-10, T-8, T-8b ;
  (M4) rang 2 sauté, rang 3 par une fonction extraite de `verrouiller_rangs_2_a_4`, règle du rang 4 bis (lecture des
  acomptes sans verrou sous les versions) — AC-6, AC-12, T-12b, M-9 à M-11 ; (M5) `VatLiabilityKind::Instalment` et
  `ALL`, T-33, constante SQL et plan de `find_by_payment_entry` d'acompte — AC-12, T-32, T-33 ; (M6) l'imputation
  porte les montants saisis, écart de paiement écrit — C-5a-13, T-27b ; (M7) version initiale retenue définie (initiale
  `superseded` comprise, instantané) — AC-10, C-5a-14, T-27 ; (M8) échéancier servi pour une année non annuelle qui
  porte un acompte saisi, contrat de 87-4 amendé — AC-15, T-28b ; (M9) forme de la candidate (`vatInstalment` et
  `vatReturn` frères dans `vatLiability`), clé de tri de la note, fusion bornée des deux sortes — AC-12, T-12 ; (M10)
  deux `Exigence` nommées et handler inscrit à `HANDLERS_MIGRES` (R3, R8) — AC-7, AC-8, C-5a-12 ; (L1) noms et ordre
  des migrations des Epics 85, TVA-4b (`20261215…`, et non `20261214…`) et 86 (`20261218…`) — AC-2 (5) ; (L2) `autres`
  retiré, notices de méthode évaluées sous un réglage `yearly` seulement — AC-4, T-4 ; (L3) ratio arrondi vers le
  bas — AC-5, T-5. Choix neufs : C-5a-13, C-5a-14, Q-5a-5 (à reporter au registre). Valeurs regrepées sur la fiche :
  `vat-instalment-notice`, `EXIGENCE_ACOMPTES`, `20261214000001_vat_return`, `50.00`, `initiale courante`, `rang 2`,
  `inchangée`, `cinq fonctions`. Non exercé : aucun test, aucun code (phase de fiche) ; le comportement de `sqlx`
  pour une migration plus ancienne que la dernière appliquée est renvoyé à l'étape 0 (AC-2 (5)).
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle A, lentille : la remédiation de la P1 et les reprises
  croisées) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ;
  P3 requise). Remédiations de la P1 relues au code : M1 (`cle_de_la_notice`, `depots_tva.rs:1465`), M2
  (`"vat_return"` d'`ENTITY_TYPES`, `audit_labels.rs:64`), M3 (sites de `montant_calcule`), M4
  (`verrouiller_rangs_2_a_4`, `vat_returns.rs:159-189`), M5 (`ALL` de tva4b-4), M7 (`revision = 1` de l'initiale,
  `chk` de la migration `:124`), M8, M9, M10 justes ; défauts trouvés et remédiés : (M1) `StatutDAcompte { status,
  interest_from }` délégué à `vat_payment::statut_du_paiement(rapproche, montant, echeance, aujourd_hui)`, `nothing_due`
  jamais servi pour un acompte saisi — AC-7, AC-15, D-4 (a) (reprise croisée ; fiche d'origine) ; (M2) service de
  lecture sur les paramètres bruts, `exiger` puis validation de l'année dans le service (R2, R6, R7), patron
  `echeancier(acces, lecture, paires)` de 87-4 — AC-7, AC-15, T-29, C-5a-16 (recyclage : né de la remédiation M10 de
  la P1) ; (M3) `annualTax` ajouté au champ `instalments` du détail, `computedAmountDue` devenu reste à payer écrit au
  contrat, `today` servi par la liste — AC-7, AC-10, AC-19, AC-21, T-26, C-5a-15 (reprise croisée de 87-5b) ; (M4)
  aucun avertissement de révocation sans acompte saisi — AC-5, T-5, M-4b, C-5a-11, Q-5a-6 (fiche d'origine) ; (L1) cinq
  sites d'appel de `montant_calcule`, non six — AC-10 ; (L2) deux sites indirects (acceptation, annulation), une ligne
  chacun dans `SITES_INDIRECTS` — AC-11 ; (L3) règle (ii) du rang 4 bis : la recherche verrouillante de
  `find_by_payment_entry` à l'annulation (rang 4 puis 4 bis) écrite — AC-12 ; (L4) `delete_in_tx` gardé par
  `payment_entry_id IS NULL`, extraction de `verrouiller_exercices_du_paiement` aux Fichiers — AC-6, Fichiers. Valeurs
  regrepées sur la fiche : `lecture, year`, `StatutDAcompte`, `count, notices`, `six sites`, `à la ligne de ce site`,
  `computedAmountDue`. Choix neufs : C-5a-15, C-5a-16, Q-5a-6 (à reporter au registre). Décisions du 2026-12-10 : aucun
  taux écrit dans la fiche ; aucun écran (règle d'interface sans objet).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C, lentille : la remédiation de la P2) : **0 CRITICAL, 0
  HIGH, 4 MEDIUM, 2 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P4 requise). Remédiations de la
  P2 relues au code et aux fiches, justes : `montant_calcule` aux cinq sites (`depots_tva.rs:634`, `:871`,
  `routes/vat_returns.rs:340`, `:597`, `:745`), `cle_de_la_notice` (`depots_tva.rs:1465`), `SITES_INDIRECTS` et
  `ENTITY_TYPES` (`audit_labels.rs:64`), service sur `paires` et R2/R6/R7 (`services/mod.rs`), `annualTax` et
  `computedAmountDue`, aucune notice sans acompte, `delete_in_tx` gardé. Défauts trouvés et remédiés : (M1, recyclage
  de la P2 M1) D-4 (a) donnait `statut_d_acompte(due_date, paid: Option<bool>, aujourd_hui)`, sans montant, contre la
  signature de 87-4 AC-5 `statut_d_acompte(due_date, saisi: Option<(bool, Decimal)>, aujourd_hui)` ; signature de 87-4
  reprise, AC-7 et AC-15 appellent `saisi = Some((rapproche, amount))` — D-4 (a), AC-7, AC-15 ; (M2, recyclage de la
  P2 L2) « deux sites indirects, une ligne chacun » contredit tva4b-4 C-4-16 (constructeurs `paid_audit_entry` et
  `payment_cancelled_audit_entry` de `vat_liabilities.rs`, seul site, une ligne) — AC-11 ; (M3, reprise non appliquée)
  traces d'audit en `snake_case` comme `vat_return.*` (`routes/vat_returns.rs:334-341`), `instalments_paid` —
  AC-10, AC-11, C-5a-17 ; (M4, reprise de 87-5b P2 non appliquée) champ optionnel absent d'un `PUT` non défini — AC-9,
  T-21, C-5a-18 ; (L1, reprise tva4b-4 C-4-17) signatures exactes de `cle_de_tri` et de
  `verrouiller_exercices_du_paiement` — AC-12 ; (L2, recyclage de la P2 M4) Q-5a-6 remise après Q-5a-5, où elle se
  lit. Valeurs regrepées sur la fiche : `statut_d_acompte`, `paid: Option<bool>`, `instalmentsPaid`, `cle_de_tri()`,
  `verrouiller_exercices_du_paiement`, `chacun dans son fichier`, `avec \`paid\` =`, `dueDate`, `rfReference`. Choix
  neufs : C-5a-17, C-5a-18 (à reporter au registre). Décisions du 2026-12-10 : aucun taux ni écran dans la fiche
  (sans objet).
- 2026-12-10 — **Validation P4** (passe ciblée (P4), modèle B, lentille : la remédiation de la P3) : **0 CRITICAL, 0
  HIGH, 6 MEDIUM, 2 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P5 requise). Remédiations de la
  P3 relues au code et aux fiches : justes `statut_d_acompte(due_date, saisi, aujourd_hui)` (D-4 (a), AC-7, AC-15, au
  regard de 87-4 AC-5 l. 227), `cle_de_tri(&self) -> (NaiveDate, i32, i64)` (tva4b-4 l. 122), constructeurs de trace et
  ligne unique de `SITES_INDIRECTS` (tva4b-4 C-4-16), `instalments_paid` de `payment_set` (tva4b-3 AC-10, `snake_case`),
  Q-5a-6 à sa place. Défauts trouvés et remédiés : (M1, recyclage de la P3 L1) `verrouiller_exercices_du_paiement`
  écrite `pub(crate)` alors que tva4b-4 la pose `pub` (validation P5 H1 de tva4b-4 : ses tests d'intégration l'appellent) —
  AC-12 ; (M2, recyclage de la P3 M3) traces `vat_instalment.paid` et `.payment_cancelled` en `snake_case`, sans
  `direction`, avec `amount`, alors que leurs `details` sont bâtis une fois par l'acceptation et l'annulation
  génériques de tva4b-4 en `camelCase` (`amountDue`, `direction`) : forme de tva4b-4 reprise, `snake_case` gardé pour
  `created`, `.updated`, `.deleted` et `payment_set` — AC-11, C-5a-17, T-22 ; (M3, fiche d'origine, P1 M3 non
  recontrôlé au code) le tableau des sites de `montant_calcule` nommait `:745` « `vat_return.payment_set` », alors que
  c'est `vat_return.draft_deleted` (`routes/vat_returns.rs:751`) et que `payment_set` est une trace neuve de tva4b-3
  (reste à payer par `Comparaison`) — AC-10 ; (M4, recyclage de la P3 M3) AC-21 listait encore `instalmentsPaid` comme
  champ de l'API (aucun site : `instalments_paid` vit dans `Comparaison` et la trace) — AC-21 ; (M5, recyclage de la P3
  M4) « absent = inchangé, vide = null » sans dire que `Option<String>` confond absence et `null`, ni le sort de `null`
  explicite, ni test — AC-9, T-21, C-5a-18 ; (M6, fiche d'origine, décision du 2026-12-10) `ratio` et
  `thresholdPercent` des messages de révocation affichés en « 49.99 » : formatés par la locale (« 49,99 % ») — AC-18,
  T-27 ; (L1, L2) deux paragraphes mal indentés (AC-5, AC-12). Valeurs regrepées sur la fiche : `pub(crate)`,
  `instalmentsPaid`, `sans \`direction\``, `snake_case`, `:745`, `payment_set`, `amount_gap`, `49.99`. Choix modifié :
  C-5a-17 (reporter au registre), C-5a-18 précisé. Signal de splitting : sévérité égale à la P3 (4 puis 6 MEDIUM) ;
  quatre des six viennent d'une remédiation (propagation incomplète, non défaut de conception) : signal déclaré,
  découpage non retenu (dérogation inchangée). Décisions du 2026-12-10 : taux en virgule décimale appliqué aux messages
  (M6) ; aucun écran (règle d'interface sans objet).
- 2026-12-10 — **Validation P5** (passe ciblée (P5), modèle A, lentille : la remédiation de la P4, et les reprises
  croisées) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P6
  requise). Remédiations de la P4 relues au code et aux fiches, justes : M1 `pub` de
  `verrouiller_exercices_du_paiement` (tva4b-4 l. 234), M3 sites de `montant_calcule` (`routes/vat_returns.rs:340`
  dans `details_de_creation`, `:597` dans `deposer`, `:745` sous `vat_return.draft_deleted`, `:751`), M4
  (`instalmentsPaid` retiré), M5 (trois états du `PUT`). Défauts trouvés et remédiés : (M1, recyclage de la P4 M2,
  arbitrage C-0-19 du registre TVA-4b) `details` de `vat_instalment.paid` et `.payment_cancelled` en `camelCase`,
  alors que tva4b-4 AC-11 et AC-14 les écrivent en `snake_case` (C-4-19) : défait — AC-11, T-22, C-5a-17 ; (M2,
  reprise croisée non appliquée, fiche d'origine depuis la P1 M3) AC-10 disait que `montant_de_comparaison` « gagne »
  l'argument `acomptes_payes` et AC-5 recopiait sa soustraction dans `reste_a_payer`, alors que tva4b-3 (AC-9, C-3-20)
  pose déjà l'argument, sa branche `Some` et `instalments_paid` : `reste_a_payer` retiré, 87-5a ne fait que choisir la
  version qui reçoit `Some` — AC-5, AC-7, AC-10, T-6 (retiré), T-8, T-26, M-5, T3, Contexte, D-4b (b), Dérogation ;
  (M3, recyclage de la P4 M6) « même formateur que les autres notices » : aucun formateur de pourcentage n'existe côté
  serveur (`format_rate` est privé à `kesh-report/src/pdf.rs:2031`), aucune notice de décompte ne formate de montant,
  `notice()` ne formate rien (`depots_tva.rs:1474`) et la locale des messages est le `I18N` global de `t_args`
  (`errors.rs:94`) : fonction neuve `kesh_i18n::format_percent(valeur, locale)`, aide `errors::locale_des_messages`,
  montants par `format_money`, seuil « 50 % » sans décimales — AC-18, T-27, C-5a-19 (neuf), Fichiers ; (L1, recyclage
  de la P4 M5) réalisation des trois états par l'aide existante `crate::helpers::double_option` sous `#[serde(default,
  …)]` (sans `default`, un champ absent serait refusé) — C-5a-18 ; (L2) T-21 : le `409` sur `rfReference: null` d'un
  acompte payé suppose une référence posée ; (L3) clé `instalments_paid` de `vat_return.payment_set` ajoutée par 87-5a
  (non par tva4b-3 AC-10), `routes/vat_returns.rs` aux Fichiers — AC-10 ; (L4) T-28 remis avant T-28b. Valeurs
  regrepées sur la fiche : `camelCase`, `amountDue`, `bankTransactionId`, `reversalJournalEntryId`, `reste_a_payer`,
  `gagne un argument`, `prolonge`, `même formateur`, `49,99`, `deserialize_with`, `Mélange` (restes : entrées passées
  du Change Log seulement). Choix modifiés ou neufs : C-5a-17 (réécrit), C-5a-18 (réalisation), C-5a-19 (neuf), à
  reporter au registre. Décisions du 2026-12-10 : taux en virgule en français (C-5a-19) ; aucun écran (règle
  d'interface sans objet). Signal de splitting : sévérité en baisse (6 puis 3 MEDIUM), dont deux recyclages de la P4 :
  découpage non retenu.
- 2026-12-10 — **Validation P6** (passe ciblée (P6), modèle C, lentille : la remédiation de la P5, et les reprises croisées) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 1 LOW** avant remédiation. Statut laissé à `drafted` (MEDIUM rendus ; P7 requise). Remédiations de la P5 relues au code et aux fiches : justes F1 (traces `vat_instalment.paid` et `.payment_cancelled` en `snake_case`, confirmé à tva4b-4 AC-11 et AC-14, C-4-19), F2 (`montant_de_comparaison` avec `acomptes_payes`, branche `Some` et `instalments_paid` posés par tva4b-3 AC-9 et C-3-20), F4 (`crate::helpers::double_option`, `helpers.rs:134`, patron de `reconciliation_rules.rs:162`), F5 à F7 ; F3 juste sur le fond (`kesh_i18n::format_percent`, `errors::locale_des_messages`, `format_money`), mais incomplète (M1). Défauts trouvés et remédiés : (M1, recyclage de la P5 F3) l'en-tête d'AC-18 disait « pourcentages et montants des messages formatés par la locale », alors que les montants passent par `format_money(&Decimal)`, qui ne prend pas de locale — AC-18 ; (M2, recyclage de la P5 F2) `vat_payment.rs` restait aux Fichiers modifiés, contre AC-10 et T3 (`montant_de_comparaison` ne change ni signature ni corps) — Fichiers ; (M3, fiche d'origine, P1 M3) T-8b ne cherchait que le motif `computed_amount_due:` (champ de struct) et ne voyait pas la clé `details["computed_amount_due"]` des traces `vat_return.created`, `.filed` et `.draft_deleted` : un site neuf de ce genre échappait au test, contrairement à ce qu'écrit AC-10 — AC-10, T-8b ; (L1) AC-5 : « 49.99 » est la chaîne de l'API, l'écran affiche « 49,99 % » en français (décision du 2026-12-10, exemples des fiches) — AC-5. Valeurs regrepées sur la fiche : `formatés par la locale`, `format_money`, `computed_amount_due:`, `details["computed_amount_due"]`, `vat_payment.rs`, `49.99`, `49,99 %` ; `reste_a_payer` ne subsiste que dans les entrées passées du Change Log. Non exercé : aucun test, aucun code (phase de fiche). Décision du 2026-12-10 : aucun écran dans la fiche (règle d'interface sans objet).
- 2026-12-10 — **Validation P7** (passe ciblée (P7), modèle B, lentille : la remédiation de la P6) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation. Remédiations de la P6 relues au code et aux fiches, toutes justes : M1 (AC-18 : `format_money(&Decimal)`, `kesh-i18n/src/formatting.rs:16`, sans locale ; `t_args` lit le `I18N` global, `errors.rs:94`), M2 (`vat_payment.rs` retiré des Fichiers modifiés, cohérent avec AC-10 et T3 ; tva4b-3 AC-9 porte déjà `acomptes_payes` et `instalments_paid`, l. 165-171), M3 (`details["computed_amount_due"]` aux l. 340, 597, 745 de `routes/vat_returns.rs`, `montant_calcule(` aux `depots_tva.rs:634` et `:871`), L1 (« 49,99 % » à l'écran en français). Défauts trouvés et remédiés (tous LOW, issus de la remédiation de la P6, recyclage) : (L1) T-8b : « tout » doublé ; (L2) T-8b : le motif `montant_calcule(` voyait aussi la définition (`depots_tva.rs:104`) et le test (`depots_tva_tests.rs:331`), que l'AC-10 écarte — exclusions écrites. Valeurs regrepées : `tout`, `montant_calcule(`, `computed_amount_due`, `vat_payment.rs`. Reprises croisées concernant 87-5a vérifiées appliquées. Statut passé à `ready-for-dev` (0 au-dessus de LOW). Non exercé : aucun test, aucun code (phase de fiche) ; recontrôle à l'étape 0 : lignes citées de `routes/vat_returns.rs` et `depots_tva.rs`. Décision du 2026-12-10 : aucun écran dans la fiche.
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (relecture `etape0-relecture-4-5a-5b-6`,
  points vérifiés au code de la branche, tête `ca6d3c0db`). Statut laissé `ready-for-dev`. Appliqués : **H-1** le vrai
  point d'entrée est `paiement_tva::comparaison_de` (`paiement_tva.rs:101-113`, `None` en dur, seul appelant de
  `montant_de_comparaison`), aux appelants détail (`depots_tva.rs:889`, statut et échéance de paiement), proposition
  (`paiement_tva.rs:368`) et `PUT …/payment` (`routes/vat_returns.rs:1499`), plus l'échéancier de 87-4 : signature étendue
  (`acomptes_payes_de_l_annee`), prédicat `est_l_initiale_retenue`, tableau de l'AC-10 refait, T-26 étendu à
  `paymentStatus`, `paymentDueDate`, `interestFrom`, M-13 neuve (Contexte, AC-5, AC-7, AC-10, AC-15, T0, T3, T5, T-8,
  T-8b, D-4 (d), D-4b, C-5a-20) ; **M-1** migration renommée `20261219000001_vat_instalments.sql` partout, ordre réécrit
  (Epic 86 antérieure, `20261217000001_invoice_reverse_charge.sql` de l'Epic 85 ajoutée, garde `Migrator::run` retirée),
  compteur d'audit 110 (AC-1, AC-2, AC-3, Fichiers, D-85, D-86, Notes de version) ; **M-2** `ResumeDuDepot` et
  `DetailDuDepot` (`depots_tva.rs:640`, `:921`) gardent `montant_calcule` hors de la version retenue
  (`montant_calcule_servi`) : le `computedAmountDue` d'un rectificatif reste le total, motif au tableau pour T-8b ; le
  changement de valeur de la version retenue (`computedAmountDue`, `paymentDueDate`, `paymentStatus`, `interestFrom`,
  `comparison`) est déclaré comme changement de contrat (AC-10, AC-19, AC-21, T-26, M-12, C-5a-21). LOW : **L-1**
  `verrouiller_exercices_du_paiement` existe, `pub` (`vat_returns.rs:186-200`) : appelée, non extraite (Contexte, AC-12,
  Fichiers) ; **L-2** six fonctions à `match` (`facts_of` `:262` ajoutée), `cle_de_tri` `:189`, `candidate_view`,
  `view_of`, `refusal_failed_proposal`, étape (8) nommées (AC-12, Contexte) ; **L-3** `LibellesTva::description`
  (`reconciliation_vat.rs:316`) étendue pour `year` et `sequence` (AC-12) ; **L-4** `vat_return` de la candidate et de la
  vue rendus `Option` en Rust (`:149`, `:245`) (AC-12) ; **L-5** lignes recalées (`depots_tva.rs:110`, `:1520`, `:1513`,
  `:84`, `:640`, `:921`, `routes/vat_returns.rs:350`, `:613`, `:776`, `lib.rs:1550-1575`). Transverse : `tva4b-k` →
  `104-k`, « TVA-4b » → « Epic 104 » hors Change Log. Aucun point écarté. Propagation : `20261216`, `postérieure`,
  `Migrator`, `extraite`, `cinq fonctions`, `:634`, `:871`, `Some(total)`, `appelants passent`, `TVA-4b`, `tva4b` regrepés
  sur la fiche (restes légitimes : Change Log, mention « ex-TVA-4b » et « Story tva4b-k » du code) et sur 87-4, 87-5b, 87-6.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P1** (rapport `87-5a-etape0-ciblee-p1`, 0 CRITICAL, 0 HIGH,
  3 MEDIUM, 6 LOW ; points vérifiés au code, tête `c7572284d`). Statut laissé `ready-for-dev`. Appliqués : **M-1**
  (arbitrage du coordinateur) aucun formateur neuf — `format_vat_rate` (`vat_lines`, défini `vat_lines_documents.rs:239`),
  `langue_taux` (`helpers.rs:141`) et `errors::locale_des_messages()` (`errors.rs:106`, existante) réemployés, sans zéro
  final (« 40 % », API `"40"`), « % » posé par la fonction, forme it/en héritée de l'alignement de l'Epic 85 sur #2053 ;
  `format_percent`, `format_rate` et `locale_des_messages` retirés des Fichiers (AC-5, AC-18, T-5, T-27, C-5a-19, D-85,
  Fichiers) ; **M-2** `find_by_payment_entry` d'acompte sur le patron exact de `vat_liabilities.rs:394-446` : lecture
  ordinaire `VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL` (plan asserté, jamais `FOR UPDATE`), puis verrou de la ligne trouvée par
  clé primaire `VAT_INSTALMENT_PAYMENT_LOCK_SQL` (AC-12, T-32, M-10) ; **M-3** signatures cibles de `comparaison_de`,
  `paiement_de_la_version` (87-4 la livre à trois paramètres, 87-5a l'étend) et `montant_calcule_servi` écrites à l'AC-10,
  impact déclaré sur les tests T-3 de 87-4 (`Decimal::ZERO`) et sur l'échéancier (total lu une fois pour l'année) ;
  référence erronée « 87-4 D-5a (c) » retirée (AC-10, Contexte, T5, D-4 (d), Fichiers). LOW : **L-1** statut et échéance
  jugés sur le reste « tant que le montant n'est pas confirmé » (AC-10 ×2, AC-19, AC-21, Notes de version), cas T-26
  « confirmé à l'impôt entier » ajouté ; **L-2** unicité : `vat_returns.payment_entry_id` n'a qu'un index
  (`20261215000001_vat_return_payment.sql:50`), exclusion entre sortes par construction, écrite (AC-12) ; **L-3**
  `VatLiabilityTarget::id()`/`code()`, `VatLiabilityKindInput`, `VatLiabilityTargetInput::target()`, test `t7_tri`
  nommés, refus `NotFiled`/`AmountNotConfirmed`/`NothingDue` du bras acompte traités en invariant (`AppError::Internal`,
  aucun code d'API) (AC-12, Fichiers) ; **L-4** exclusions du motif `computed_amount_due:` de T-8b (`ComparaisonRendue`
  `paiement_tva.rs:487`, conversion extraite par 87-4) ; **L-5** lignes recalées (`errors.rs:7512`, `:1143`, `:5840`,
  `audit_route_registry.rs:581-608` et `:183-`, `admin_full_import_e2e.rs:6691`, `:6810`, `csv_tables.rs:1207-1280`,
  `:3631`, `:3730`, `REFERENCES_TRIEES` `:49`, tête). **L-6** : hors fiche (fichier d'epic, déjà corrigé). Aucun point
  écarté. Propagation : `format_percent`, `format_rate`, `locale_des_messages`, `40,00`, `40.00`, `D-5a (c)`,
  `jugent sur ce reste`, `FOR UPDATE` regrepés sur la fiche (restes : Change Log et C-5a-19 qui cite l'ancienne
  rédaction) et sur 87-4, 87-5b, 87-6 (aucun reste). Reprise vers 87-4 (non touchée) : sa T-3 et ses appels de
  `paiement_de_la_version` changent à la livraison de 87-5a, écrit ici seulement.
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P2** (rapport `87-5a-etape0-ciblee-p2`, 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 3 LOW ; points vérifiés au code, tête `4fc4d376f`). Statut laissé `ready-for-dev`. Appliqués : **M-1**
  (arbitrage du coordinateur, forme par les types) le bras d'invariant `AppError::Internal` de `refusal_failed_proposal`
  est retiré — `refusal_failed_proposal` rend `FailedProposal` (`reconciliation_vat.rs:357-361`), seul appelant
  `accept_one_vat_liability` → `Result<AcceptedProposal, FailedProposal>` (`:420-424`, appel `:474`), lot →
  `ReconciliationError` (`reconciliation.rs:2779-2783`) : aucun `AppError` ne traverse ; `VatLiabilityRefusal`
  (`vat_liabilities.rs:203-214`) devient par sorte (`Return`/`Instalment`, cible portée), refus de décompte non
  constructibles pour un acompte, signature de `accept_one_vat_liability` inchangée, assertions de `t10` réécrites
  (AC-12, Fichiers, C-5a-22 neuf) ; **L-1** `montant_utilise` attribuée à 87-4 AC-4 (règle C-3-16 de 104-3) (AC-10,
  T-26) ; **L-2** `ComparaisonRendue` `paiement_tva.rs:486` (champ `:488`), `match` de `t7_tri` `:308` (AC-12, T-8b,
  Fichiers) ; **L-3** reformulé selon l'arbitrage du 2026-12-17 (reprises croisées : #2053 étendue à `format_vat_rate`,
  alignée par l'Epic 85) — l'affirmation devient juste, datée (AC-18, D-85). Aucun point écarté. Propagation :
  `AppError::Internal`, `invariant rompu`, `:309`, `paiement_tva.rs:487`, `C-3-16 de 104-3)` regrepés sur la fiche
  (restes : Change Log) et sur 87-4, 87-5b, 87-6 (aucun `VatLiabilityRefusal` ni `refusal_failed_proposal`).
- 2026-12-17 — **Étape 0 : remédiation de la passe ciblée P3** (rapport `87-5a-etape0-ciblee-p3`, 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 2 LOW ; points vérifiés au code). Statut laissé `ready-for-dev`. Appliqués : **M-1** `failed[].details`
  des refus d'acompte tranché comme le bras décompte (`reconciliation_vat.rs:364` : `NotFound` → `None`) :
  `VAT_INSTALMENT_NOT_FOUND` → `details: null`, `VAT_INSTALMENT_PAID` → `details { vatInstalmentId, paymentEntryId }`
  (AC-12, bras acompte, aligné sur l'éligibilité de la même AC ; AC-19, contrat de `docs/api-external.md` ; T-25 assert
  les deux `details`, cas « autre société » ajouté) ; **L-1** plage de `t10_lock_payable_juge_l_eligibilite` corrigée
  en `:501-547` (AC-12) ; **L-2** appel d'`accept_one_vat_liability` dans le lot cité `reconciliation.rs:2778-2800`
  (C-5a-22). Aucun point écarté. Le `404 VAT_INSTALMENT_NOT_FOUND` des routes `PUT`/`DELETE` (AC-9, `details {
  vatInstalmentId }`) est une réponse HTTP, non un `failed[]` : laissé tel quel. Propagation : `VAT_INSTALMENT_NOT_FOUND`,
  `VAT_INSTALMENT_PAID`, `500-545`, `2779-2783` regrepés sur la fiche (restes : Change Log, historique) et sur 87-5b
  (D-5a (d), l.593, déjà `details: null` / `{ vatInstalmentId, paymentEntryId }`, concordante) et 87-6 (codes seuls, sans
  `details`).
- 2026-12-18 — **Développement** (modèle A) : commits `c5c4c9728` (code et tests) et `461021865` (API, audit des
  migrations, manuel d'administration). Statut `review`. T0, P5 à P7, recontrôles de l'étape 0, mutations et gates au
  Dev Agent Record. Le premier run complet (`complet1`, sur l'état non commité, 10 échecs) portait sur un état antérieur
  au commit : registres d'audit (trois routes neuves, compteur du manuel 189/198), `COMPTE_CHAMPS` des dates reçues
  (90 → 92), colonne `amount` du test d'échelle décimale, deux appels de test à `init_error_i18n` retirés, forme
  `mod tests` ajoutée au lexique, attente fausse de T-26 (échéance du décompte annuel au 28 février, code juste) et deux
  tests de dépôt qui s'interbloquaient eux-mêmes (création par le pool pendant qu'une transaction du test tenait le
  verrou), restructurés ; aucun code de production en cause. Nextest complète verte ensuite (9410/9410).
- 2026-12-19 — **Remédiation de la revue de code P1** (rapport `87-5a-review-p1.md`, 0 CRITICAL, 0 HIGH, 4 MEDIUM,
  12 LOW ; prémisses relues au code). Commits `7f7fee143` (remédiation), `150f133e3` (garde des refus TVA du frontend,
  rougie par L-5), `f51152569` (consigne de l'Epic 110). Statut laissé `review`. Appliqués : **M-1** un acompte payé pour
  un autre montant se signale sans refus — notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` (`params { amount, paidAmount,
  gap }`, quatre locales) sur la candidate et l'élément d'`accepted[]` (`vatLiability.notices`, omis vide) et sur
  l'acompte payé (champ additif `paidAmount`, somme des débits de l'écriture, lu avec les lignes dans une même
  transaction de lecture, `vat_instalments::paid_amounts_by_year_on`) ; le reste impute toujours le montant saisi
  (C-5a-13, annoté), limite écrite à `docs/api-external.md`, issue du solde exact au rapport ; **M-2** chemins de
  règlement inventoriés, quatre angles morts écrits (AC-14 et `docs/api-external.md`), issue au rapport ; **M-3**
  `export_global_zip_acomptes_tva_scopes` (deux sociétés, en-tête exact, valeurs, rien de l'autre) ; **M-4** Dev Agent
  Record et Change Log du développement (`4d5aa4f84`), fichier de migration intact (P8). LOW : **L-1** doc-comment du
  dépôt (`vat_payment_inventory.rs`, `vat_returns_ecritures_closes.rs`) ; **L-2** M-9 et M-11 déclarées sans détecteur
  aux doc-comments de T-12b (motif : sentinelle prise en premier par tous les chemins) ; **L-3** T-28 de 87-4 : reste
  négatif → `direction: refund` à l'échéancier (`t26_trop_verse_et_rectificatif`) ; **L-4** `rfReference: ""` et
  `note: null` sur des valeurs posées, acompte payé sans référence avec `rfReference: null` (200, ni trace ni version),
  `vat_instalment.paid` sous la clé d'API (`t29`) ; **L-5** lignes `VAT_INSTALMENT_NOT_FOUND`, `VAT_INSTALMENT_PAID`,
  `VAT_INSTALMENT_SEQUENCE_TAKEN` au tableau des codes, routes de `VAT_RF_REFERENCE_INVALID` complétées (garde
  `vat-refusals.test.ts` mise à jour) ; **L-8** totaux dérivés des lignes lues (`TotauxDesAcomptes::des_acomptes`) dans
  `GET /vat-instalments` et l'échéancier ; **L-9** fusion départagée par `(date, sorte, id)` (`cle_de_fusion`, test
  unitaire) ; **L-10** doc-comment de `Comparaison::instalments_paid`, clé `instalments_paid` (`"0.00"` sans acompte
  payé) déclarée au contrat ; **L-11** conversions inatteignables en invariant (`AppError::Internal`), plus de
  `Validation("year")` non traduit ni de `unwrap_or_default` ; **L-12** rapport tronqué à zéro écrit « < 0,01 % ».
  Hors périmètre, texte d'issue au rapport : **L-6**, **L-7**. **Consignes de l'Epic 110** : `list_all_by_company`
  générique sur l'exécuteur (`sqlx::Executor`, patron de `accounts::list_by_company_with`), le pool accepté par
  l'export ; règle d'audit (110-2, #431) vérifiée sans changement — aucune fonction de dépôt neuve n'écrit l'audit,
  les traces des acomptes passent par `for_actor` (routes) et par les constructeurs `paid_audit_entry` /
  `payment_cancelled_audit_entry` (104-4), `t12b` appelle l'annulation avec `Acteur::utilisateur(u)`. **Mutations**
  (code rétabli, `git diff` limité à la fiche) : MR-1 notice jamais émise → `m1_ecart_de_paiement_signale`,
  `t27b_ecart_de_paiement` ; MR-2 candidate et acceptation sans notice → `t27b` ; MR-3 acompte sans notice → `t27b` ;
  MR-4 export sans filtre de société → `export_global_zip_acomptes_tva_scopes` ; MR-5 fusion sans la sorte →
  `l9_la_sorte_departage_avant_l_identifiant`. **Gates** : `cargo fmt --check` vert ; clippy `-D warnings` vert à
  `f51152569` ; nextest complète **9414/9414**, 32 ignorés, à `7f7fee143` (dev2) et à `f51152569` (dev4) ; nextest
  ciblée de l'export (`admin_full_import_e2e`, `admin_full_export_e2e`, `exports_global_e2e`,
  `vat_instalments_repository`) 170/170 ; `front.sh` à `150f133e3` : check, lint-i18n-ownership, build verts, Vitest
  **9555/9555** (537 fichiers) — le run précédent, à `7f7fee143`, rendait 2 échecs de `vat-refusals.test.ts`, causés par
  L-5 et corrigés ; E2E partiel à `f51152569` (port 3870, dev4) : `vat-calendar`, `reconciliation-vat-liability`,
  `vat-return-settlement`, `vat-returns`, `vat-return-correction`, **6/6**. Propagation : `vat_instalments_inventory`,
  `Validation("year")`, `None` dans cette story, `paidAmount`, `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` regrepés (restes :
  Change Log).
- 2026-12-19 — **C-0-26 et revue de code P2** (rapport `87-5a-review-p2.md` : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW).
  Commit `43f87186d`. Statut laissé `review`. **C-0-26, décision du décideur TVA** (tranche C-5a-13) : le reste à
  payer, `paidTotal` et l'échéancier imputent le **montant payé** de chaque acompte — la somme des débits de son
  écriture de paiement, ce que le grand livre débite au compte de décompte —, non le montant saisi ; `invoicedTotal` et
  l'avertissement de révocation restent sur les montants saisis ; la notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` devient
  purement informative (message des quatre locales réécrit : il ne dit plus que le montant saisi est imputé). Sites :
  `vat_instalments::totals_by_year_on` (sous-requête corrélée des débits), `TotauxDesAcomptes::des_acomptes(saisis,
  payes)`, `list_by_year_with_paid_on` (liste et montants payés d'un même instantané, seule lecture de
  `GET /vat-instalments` et de l'échéancier), doc-comments (`TotauxDesAcomptes::paid`, `paid_total_by_year`,
  `paiement_tva::comparaison_de`, `AcompteRendu::paid_amount`, candidate de rapprochement, notice du noyau),
  `docs/api-external.md` (reste à payer, `paidTotal`, paragraphe de l'écart : la limite écrite disparaît), fiche (Contexte,
  AC-10, M-1, T-27b, C-5a-13). Le manuel ne décrit pas ce cas : inchangé. Tests : `t27b_ecart_de_paiement` — un acompte de
  3 000 payé 2 900 : `paidTotal` 2 900, reste 9 250 (il augmente de 100 par rapport au montant saisi), au résumé, au
  détail (`computedAmountDue`) et à l'échéancier ; `t11_totaux_de_l_annee` et `t12b` au montant de l'écriture ;
  `marquer_paye` (e2e) écrit désormais les deux lignes de l'écriture. **LOW de la P2** : **L1** toléré — aucune notice
  d'écart dans `summary`, le résumé imputant déjà le montant payé (écrit au § M-1) ; **L2** doc-comment de
  `date_de_fusion` remis au-dessus de sa fonction ; **L3** « < 0,01 % » écrit au contrat, `l12_…` resserré aux chaînes
  exactes ; **L4** la présente modification. **Mutations** : MC-1 (totaux dérivés des lignes au montant saisi) →
  `t11_totaux_de_l_annee`, `t27b_ecart_de_paiement` ; MC-2 (totaux SQL au montant saisi) → `t11`, `t12b`,
  `t26_reste_a_payer`, `t26_trop_verse_et_rectificatif`, `t27b` ; code rétabli. **Gates** à `43f87186d` : fmt et
  clippy `-D warnings` verts ; nextest ciblée 133/133 ; nextest complète **9414/9414**, 32 ignorés (dev4). Les tests
  `pain001_xsd` n'existent pas sur cette branche (apportés par la 101-1, release 0.27.0) : ils tourneront à la reprise ;
  les tests XSD eCH-0217 de la branche restent `#[ignore]` (XSD hors dépôt). Propagation : `montant saisi`, `C-5a-13`,
  `provisoire`, `impute toujours`, `n’entre pas dans le reste` regrepés (restes : Change Log et l'historique de
  C-5a-13).
- 2026-12-19 — **Revue de code P3** (passe ciblée sur `43f87186d`, rapport `87-5a-review-p3.md` : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 3 LOW), LOW corrigés au commit `01dc62c77` (tests seuls, aucun code de production) : **L1** doc-comment de
  `paiement_rapproche` remis au-dessus de sa fonction (`vat_instalments_repository.rs`) ; **L2** mutation MC-2 rejouée
  sous une forme propre — `CASE WHEN i.payment_entry_id IS NOT NULL THEN i.amount END AS paye` dans
  `totals_by_year_on` — : rougit `t11_totaux_de_l_annee` et `t27b_ecart_de_paiement` (la forme précédente,
  `MAX(i.amount)` dans la sous-requête, rougissait aussi `t12b` et les deux `t26` ; MC-1 rejouée du même pas, mêmes
  rougeurs qu'avant : `t11`, `t27b`), code rétabli ; **L3** après une annulation réussie, `paidAmount` revient à `null`
  et `paidTotal` à `"0.00"` (`t22_a_t25_paiement_par_le_rapprochement`). Gates à `01dc62c77` : fmt et clippy `-D warnings`
  verts ; nextest ciblée `vat_instalments_e2e` et `vat_instalments_repository` 20/20 ; nextest complète verte au dernier
  commit de code de production (`43f87186d`, 9414/9414). Statut **`done`**.
- 2026-12-19 — **Synthèse de la boucle de revue de code** : P1 complète (modèle A) **0/0/4/12** → P2 complète (modèle B)
  **0/0/0/4** → P3 ciblée (modèle A) **0/0/0/3** ; boucle close sur une passe sans finding au-dessus de LOW. Les MEDIUM
  de la P1 venaient tous du développement d'origine (aucun recyclage) ; les LOW de la P2 et de la P3 portaient sur la
  remédiation précédente (doc-comment déplacé, forme d'un test, mutation). Hors boucle, C-0-26 (décision du décideur
  TVA, montant payé imputé) a tranché C-5a-13 entre la P2 et la P3, couvert par la P3. Issues proposées : rapports
  `done/87-5a-remed-p1.md` (C-5a-13 devenu sans objet par C-0-26, M-2, L-6, L-7). LOW hors périmètre : L-6, L-7.
