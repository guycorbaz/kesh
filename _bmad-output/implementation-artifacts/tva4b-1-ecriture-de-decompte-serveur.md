# Story tva4b-1 : L'écriture de décompte, côté serveur

Status: done

<!-- Epic TVA-4b « Comptabiliser et payer le décompte de TVA » (numéro d'epic à attribuer, clés provisoires
`tva4b-…`), refs #397. Fiche écrite le 2026-12-10 en mode non interactif, sur la tête de
`epic/tva-4b-comptabiliser` (`61cf2ecb7`, kickoff). Les fiches sœurs tva4b-2 à tva4b-7 s'écrivent en même temps :
cette fiche s'appuie sur les noms partagés du fichier d'epic et dit, section « Dépendances », ce qu'elle attend de
chacune. Aucun choix n'est reporté au registre par cette fiche (l'orchestrateur reporte). -->

## Story

En tant que **Comptable ou Administrateur d'une société assujettie à la TVA**,
je veux que Kesh me **propose l'écriture de décompte** d'un décompte de TVA déposé — le mouvement déclaré sur la TVA
due et l'impôt préalable passé au compte de décompte, l'écart d'arrondi sur un compte choisi, et, pour un
rectificatif ou une concordance annuelle, le seul delta —, que je **confirme** (date, compte d'arrondi), et que je
puisse **annuler** par contre-passation,
afin que le solde du compte de décompte soit exactement ma dette envers l'AFC (ou ma créance), période après
période, sans écriture de clôture annuelle et sans qu'aucun autre chemin ne puisse réécrire cette écriture.

## Contexte

- **Source** : conception de la TVA opposable (hors dépôt), § 0 (principes 5 et 6), § 3.2 (concordance), § 4
  (corrections : seul le delta se comptabilise), **§ 6.3** (comptabiliser et payer), § 7.2 (le plus strict
  l'emporte), § 12 *TVA-4* ligne 4.3 ; fichier d'epic `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md`
  (noms partagés, ligne de la story) ; registre `_bmad-output/implementation-artifacts/epic-tva4b-choix-autonomes.md`
  (C-0-2 à C-0-8 en particulier). Cette fiche recopie ce qu'elle en retient : **elle fait foi pour le développement**.
- **Ce qui existe** (branche d'origine `epic/tva-4-depots`, `75f6a73c5`, fait foi) : tables `vat_returns`,
  `vat_return_lines`, `vat_return_documents` (migration `20261211000001_vat_returns.sql`) ; colonne
  `vat_returns.settlement_entry_id BIGINT NULL` déjà déclarée, clé étrangère `fk_vat_returns_settlement_entry`
  `ON DELETE RESTRICT` (`20261211000001_vat_returns.sql:75`, contrainte `:94-95`) ; dépôt, rectificatif et
  concordance annuelle (84-1, 84-3a, 84-4a, 84-5) ; gels du décompte déposé (84-2) dans le moteur unique
  `edit_permission` (Epic 88).
- **Type de release** `b` : **une migration** (DDL seul, non breaking : une colonne et une table neuve) ; routes neuves ; refus neufs limités aux objets
  neufs (l'écriture de décompte appartient au décompte : `PUT`, `DELETE`, contre-passation directe et recodage de
  TVA refusés, comme pour une écriture de facture).
- **Hors de cette story** : la concordance qui reconnaît l'écriture de décompte et les justificatifs (tva4b-2) ; la
  référence RF et le montant confirmés (tva4b-3) ; le paiement au rapprochement, qui **écrit** `payment_entry_id`
  (tva4b-4) ; tout écran (tva4b-5, tva4b-6) ; TDFN et taux forfaitaire (Epic 86) ; acomptes (Epic 87).

## Acceptance Criteria

### A. La migration (une seule pour l'epic)

1. **AC-1 — `20261215000001_vat_return_payment.sql`** (numéro du registre C-0-12 : l'Epic 85 a pris
   `20261214000001`). Fichier `crates/kesh-db/migrations/20261215000001_vat_return_payment.sql`, deux instructions.
   **(i)** Un `ALTER TABLE vat_returns` qui ajoute `payment_entry_id BIGINT NULL COMMENT 'Écriture de paiement rapprochée
   (tva4b-4)'`, la clé étrangère `fk_vat_returns_payment_entry` vers `journal_entries(id)` `ON DELETE RESTRICT` et
   l'index `idx_vat_returns_payment_entry (payment_entry_id, company_id)` (une clé étrangère crée déjà un index sous
   InnoDB : le nommer explicitement pour qu'il soit stable au squash ; `payment_entry_id` en tête pour servir la clé
   étrangère, `company_id` ensuite pour la lecture `WHERE company_id = ? AND payment_entry_id = ?` de tva4b-4, C-1-16) ; **et** `ADD CONSTRAINT
   uq_vat_returns_settlement_entry UNIQUE (settlement_entry_id)` sur la colonne déclarée par 84-1 (C-1-15 : une
   écriture de décompte appartient à un seul décompte, invariant dont tva4b-2, D-1.1, dépend ; MariaDB admet
   plusieurs `NULL` sous `UNIQUE` ; aucune ligne ne porte la colonne avant cette story, la contrainte ne peut pas
   échouer ; pas de `UNIQUE` sur `payment_entry_id` : un complément de paiement reste possible, Q-0-3 du registre). **(ii)** `CREATE TABLE vat_return_settlement_cancellations`
   (registre C-0-11 ; historique des comptabilisations annulées, **jamais supprimé**) : `id BIGINT AUTO_INCREMENT`,
   `company_id BIGINT NOT NULL`, `vat_return_id BIGINT NOT NULL`, `journal_entry_id BIGINT NOT NULL` (l'écriture de
   décompte annulée), `reversal_entry_id BIGINT NOT NULL` (sa contre-passation), `cancelled_at DATETIME(3) NOT NULL`
   (horloge de l'application, jamais celle du serveur SQL, C-0-18 de l'Epic 84), `cancelled_by BIGINT NOT NULL` ;
   clés étrangères `ON DELETE RESTRICT` vers `companies`, `vat_returns`, `journal_entries` (deux) et `users` ;
   `UNIQUE (journal_entry_id)` et `UNIQUE (reversal_entry_id)` (une écriture ne s'annule qu'une fois, sa
   contre-passation est unique, `uq_journal_entries_reverses`) ; index `(company_id, vat_return_id)` ; utf8mb4.
   **DDL seul**, aucune ligne écrite (une base antérieure n'a aucune comptabilisation, donc rien à reprendre). En-tête du fichier sur
   le modèle de `20261211000001_vat_returns.sql:1-36` : (a) non breaking au sens de P1 (`ADD COLUMN` nullable, `ADD CONSTRAINT UNIQUE` sur une colonne vide de
   toute valeur, `CREATE TABLE` neuve : aucune opération de la liste P3), `kesh_version_min_required` inchangé, aucun bump Cargo ; (b) P7 : DDL seul, rien à
   trier ; (c) le SQL qui la défait (`ALTER TABLE vat_returns DROP FOREIGN KEY fk_vat_returns_payment_entry, DROP
   INDEX idx_vat_returns_payment_entry, DROP COLUMN payment_entry_id, DROP INDEX uq_vat_returns_settlement_entry;` —
   forme à confirmer par le jeu T0 ci-dessous (hypothèse non vérifiée à la rédaction) : si l'index implicite de
   `fk_vat_returns_settlement_entry` a disparu à la création de l'`UNIQUE`, le `DROP INDEX uq_…` seul échoue (1553, index requis par une clé
   étrangère), et le même `ALTER` recrée d'abord `ADD INDEX fk_vat_returns_settlement_entry (settlement_entry_id)` ;
   l'en-tête écrit la forme qui a passé, car il est figé dès la première application (P8) —, `DROP TABLE
   vat_return_settlement_cancellations;` (perd l'historique des annulations), puis `DELETE FROM _sqlx_migrations WHERE
   version = 20261215000001;`) ; (d) fenêtre d'import : la colonne et la table sont des absences admises (AC-3) ;
   (e) DDL non transactionnel : un échec de la seconde instruction laisse posés la colonne, sa clé, son index et la
   contrainte unique. Joué sur une base jetable MariaDB 10.11 **avant tout code** (T0, comme 84-1 AC-1 bis) **dans
   les deux sens** : la migration, puis le SQL de (c), après quoi `SHOW CREATE TABLE vat_returns` égale celui de la
   base 84-1 d'avant (index compris) ; relevé au Change Log, avant l'écriture de l'en-tête.
2. **AC-2 — Les registres de la migration, recomptés.** (a) ligne ajoutée **dans** le tableau de
   `docs/migrations-idempotence-audit.md` (après la ligne `20261211000001`, `:129`), verdict `tracked-by-sqlx` ; les
   **deux** sites du total (`## Table d'audit (107 migrations)` `:17` et la ligne `Total` `:133`, qui reçoit « + 1 Story
   tva4b-1 ») et la partition (`tracked-by-sqlx` 93 → 94 ; `yes` 14 ; `no` 0) **recomptés depuis le tableau**
   (`ls crates/kesh-db/migrations/*.sql | wc -l` et `grep -c '^| \`20' docs/migrations-idempotence-audit.md` doivent
   rendre 108) ; (b) squash `crates/kesh-db/test-schema/0001_schema_squash.sql` régénéré (table `vat_returns`, `:1642`
   et suivantes, et la table neuve) — `test_schema_guard.rs` le prouve égal au schéma réel ; (c) `crates/kesh-db/migrations.sha384` :
   ligne `20261215000001 <sha384>` ajoutée (garde `test_schema_guard.rs:616`) ; (d) **P6** : `grep -rn
   "migrations.len()\|apply_migrations_up_to" crates/` exécuté, chaque site inspecté et cité au Change Log (résolution
   par version, ou garde fail-loud) ; (e) **P7** : le détecteur de `post_restore.rs` ne la relève pas (DDL seul) —
   `every_data_backfill_migration_is_triaged` vert sans entrée ; (f) le nombre de migrations écrit en toutes lettres
   (rappel du test de synchro du `MIGRATOR`, `test_schema_guard.rs`, que rien d'autre ne contrôle) se recompte dans
   `.config/nextest.toml`, `CLAUDE.md`, `crates/kesh-db/README.md`, `crates/kesh-db/test-schema/README.md` et
   l'en-tête de `test_schema_guard.rs` : `grep -nE "\b107\b"` sur ces cinq fichiers, chaque occurrence triée
   (légitime ou à passer à 108), la régénération du squash par `scripts/regen-test-schema.sh` au développement.
3. **AC-3 — La sauvegarde.** `kesh-db/src/backup.rs` : entrée `AbsenceAdmise { absence:
   Absence::Colonne("vat_returns", "payment_entry_id"), migration: 20261215000001 }` ajoutée à la liste close
   `ABSENCES_ADMISES_EPIC_37` (`:179`, après les entrées de 84-1, `:289-300`), et
   `Absence::Table("vat_return_settlement_cancellations")` (même migration) ; la table entre à `TABLES_TO_TRUNCATE`
   (`:46`, avant `vat_returns`, `:69` : enfant de `vat_returns`, `journal_entries`, `companies`, `users`) et à
   **tous les sites que 84-1 a touchés pour une table neuve** (inventaire clos, recontrôlé à T0 par
   `grep -rln "vat_return_documents" crates`, tout site trouvé en plus s'ajoutant au Change Log) : `kesh-api/src/exports/global.rs`
   (`TABLES_EXPORTEES` `:126-181` — la table y entre, comme celles de 84-1 : C-1-15 —, le compte « 52 tables » du
   doc-comment `:194-199`, la lecture des lignes `:470`, l'entrée du fichier `:645`) ; `kesh-api/src/exports/csv_tables.rs`
   (serializer neuf `serialize_vat_return_settlement_cancellations_csv`, colonne `payment_entry_id` de
   `serialize_vat_returns_csv` `:1179-1255`, table des en-têtes `:3455`) ; `kesh-api/src/pre_upgrade_backup/tests.rs:56-66`
   (`TABLES_EN_ATTENTE` : table absente de la base de départ) ; `kesh-db/tests/migrations_fresh_install.rs:63`,
   `kesh-api/tests/onboarding_audit_e2e.rs:2136`, `admin_full_export_e2e.rs:281-288` (52 → 53 fichiers `data/`),
   `exports_global_e2e.rs:1110-1125` (nombre de lignes attendu par fichier : `vat_return_settlement_cancellations.csv`,
   0) et `admin_full_import_e2e.rs:6657-6830` (aller-retour et sauvegarde antérieure) ; relevés au `grep` mais **sans
   site** pour une table sans fichier ni ligne d'onboarding : `admin_backup/import.rs:115-121` (colonnes de fichiers
   des pièces), `vat_returns_schema.rs`, `vat_returns_corrections_e2e.rs` ; la garde
   `absences_admises_epic_37_sont_gardees` (`:1247`) la contrôle. Test : un `.keshbackup` écrit **avant** la migration
   (table `vat_returns` sans la colonne, sans la table d'historique) se réimporte, `payment_entry_id` à `NULL`, historique
   vide ; un aller-retour après une annulation garde ses lignes (test 26). Si la garde de partition de la remise à zéro
   (`reset_partition_is_guarded_by_the_schema`, `:1426`) ou l'inventaire des tables de l'export (`exports_global_e2e.rs`)
   exigent une ligne pour la table neuve, elle y est ajoutée. Le test d'export
   `crates/kesh-api/tests/exports_global_e2e.rs:1230-1254` (liste des colonnes de `vat_returns`) reçoit
   `payment_entry_id` à sa place (après `settlement_entry_id` si la migration la place là par `AFTER`, sinon en fin :
   le développement choisit et le dit ; la liste suit l'ordre réel du schéma).
4. **AC-4 — L'entité et la lecture.** `VatReturnRecord` (`kesh-db/src/entities/vat_return.rs:41-86`) reçoit
   `payment_entry_id: Option<i64>` (doc-comment : écrite par tva4b-4, `None` sinon) ; `COLONNES`
   (`repositories/vat_returns.rs:97-101`) la lit. `GET /api/v1/vat-returns/{id}` (`DetailDuDepot`,
   `services/depots_tva.rs:727-770`) sert `paymentEntryId` à côté de `settlementEntryId` (`:753`), `null` jusqu'à
   tva4b-4. Garde d'inventaire `crates/kesh-db/tests/journal_entries_modification.rs` (`REFERENCES_TRIEES`, `:47-91`) :
   ligne `("vat_returns", "payment_entry_id", "MatchedBankTransaction — l'écriture de paiement reste possédée par sa
   transaction bancaire ; la colonne la désigne (tva4b-4)")`, et deux lignes pour l'historique :
   `("vat_return_settlement_cancellations", "journal_entry_id", "AlreadyReversed — trace d'une écriture de décompte
   annulée, non propriétaire (elle est contre-passée)")`, `("vat_return_settlement_cancellations", "reversal_entry_id",
   "IsAReversal — trace de la contre-passation, non propriétaire")`. Aucune des deux n'entre à `document_owners` : la
   propriété vivante reste `settlement_entry_id` ; les deux écritures sont déjà gelées par les motifs de
   contre-passation existants.

### B. Le calcul pur (kesh-core)

5. **AC-5 — Le mouvement déclaré, par compte.** Module neuf `crates/kesh-core/src/accounting/vat_settlement.rs`
   (tests à côté, `vat_settlement_tests.rs`, patron `#[path]` de `vat_form.rs:1824-1826`), inscrit à
   `accounting/mod.rs` (`:25-38`). Fonction `mouvement_declare_par_compte(lignes: &[LigneInstantanee]) ->
   BTreeMap<i64, Decimal>` : pour chaque ligne d'instantané **de rôle `tax`** et de `form_box` non nul, l'effet de sa
   contribution d'impôt sur le solde, lu par **la seule table** `vat_form::effet_sur_les_totaux` (`vat_form.rs:542-552`,
   « seule écriture du quel chiffre va dans quel total ») appliquée à `Contribution { chiffre: form_box, rate, part:
   Tax, amount }` : `du − prealable`, sommé par `account_id`. Règles, toutes testées :
   - les rôles différés (`base_deferred`, `tax_deferred`) ne sont **jamais** comptés (défense : le formulaire les
     saute déjà, `vat_form.rs:973`, et ne les met pas à l'instantané) ;
   - une ligne `base` ne contribue rien (son `amount` d'impôt est nul ; le filtre de rôle le garantit) ;
   - une ligne `form_box = None` (ligne comptée sans contribution : hors inscription, avertissement bloquant) ne
     contribue rien ;
   - les lignes d'une **TVA étrangère** ne sont pas à l'instantané (`vat_form.rs:991-997` : `continue` sans ligne) ;
     aucune règle propre, un test le constate sur un instantané produit par `instantane_du_formulaire` ;
   - `line_amount` **ne se somme pas** (répété par ligne d'instantané, `vat_returns.rs:617-619`) : il n'est pas lu.
   **Invariant** (AC-6) : pour un instantané `initial` ou `correction` produit par `instantane_du_formulaire`,
   `Σ mouvement = totals.payable`. Aucun code du jeu suisse, aucun numéro de chiffre en dur : seule
   `effet_sur_les_totaux` sait quel chiffre va où.
6. **AC-6 — L'écriture cible.** `cible_effective(entree: &EntreeCible) -> Result<Cible, RefusEcritureDeDecompte>` :
   à partir du mouvement déclaré `m` (AC-5), du compte de décompte `s`, du compte d'arrondi `r` (facultatif) et de
   `totals.payable` / `totals.payable_rounded` de l'instantané, la table **cible** `T : compte → montant signé (débit −
   crédit)` :
   - `T[a] = m[a]` pour chaque compte `a` du mouvement (sens : une TVA due au crédit se solde par un débit) ;
   - `arrondi = payable_rounded − payable` ; s'il est non nul : `T[r] += arrondi` (un arrondi vers le haut est une
     charge, au débit) ; sans `r` : refus `RefusEcritureDeDecompte::CompteDArrondiManquant` ;
   - `T[s] += −(Σ m + arrondi)` — la contrepartie, **ajoutée** (`+=`, non affectée) au montant que `m` porte déjà
     sur `s` si une ligne de rôle `tax` avait été passée sur le compte de décompte lui-même (C-1-2 : l'écriture reste
     équilibrée dans ce cas rare, un test) ; le solde créditeur du compte de décompte égale donc
     `payable_rounded` ;
   - si `Σ m ≠ payable` (impossible pour `initial`/`correction` par l'invariant ; possible en théorie pour une
     concordance dont les lignes du delta ne retombent pas sur ses totaux), avertissement non bloquant
     `VAT_SETTLEMENT_LINES_MISMATCH { linesTotal, payable }` : la contrepartie suit les lignes (l'écriture reste
     équilibrée), et l'avertissement dit que le solde du compte de décompte ne sera pas le montant calculé.
   `r` ne peut être ni `s` ni un compte du mouvement (contrôlé en AC-12, `reason: "settlement_role"` ou `"in_movement"`, défense ici : `Invariant`).
7. **AC-7 — Le point d'entrée de l'Epic 86 (méthode).** `cible(entree) -> Result<Cible, RefusEcritureDeDecompte>`
   fait un `match` **exhaustif, sans joker** sur `entree.method` (`VatMethod`, lu de l'instantané) :
   `Effective → cible_effective(entree)` ; `NetTaxRate | FlatRate → Err(MethodeNonServie { method })`. Le doc-comment
   nomme l'Epic 86 : « l'Epic 86 remplace ce bras par `cible_forfaitaire(entree, compte_de_contrepartie)` (impôt
   calculé contre un compte de produit ou de charge choisi), et lève `VAT_SETTLEMENT_METHOD_NOT_SERVED` ». Constante
   `VAT_SETTLEMENT_METHOD_NOT_SERVED: &str` exportée.
8. **AC-8 — Le delta.** `delta(cible: &BTreeMap<i64, Decimal>, deja_passe: &BTreeMap<i64, Decimal>) -> BTreeMap<i64,
   Decimal>` = `cible − déjà passé`, compte par compte sur l'union, les montants nuls retirés. **Règle exacte**
   (C-0-4 de l'epic, précisée ici, C-1-3) — « déjà passé » est la somme, par compte, de `débit − crédit` de **toutes
   les lignes** des écritures de décompte **encore passées** (`settlement_entry_id` non nul, donc jamais annulées) des
   **autres versions de la même période** (`company_id, year, period` ; pour une concordance, période `0`) :

   | Cas | Versions déduites | Résultat |
   |---|---|---|
   | décompte `initial`, aucune autre version | aucune | l'écriture entière |
   | rectificatif r2, la version r1 (`superseded`) **comptabilisée** | r1 | le delta r2 − r1, compte par compte, arrondi compris |
   | rectificatif r2, r1 **jamais comptabilisée** | aucune | r2 porte tout (avertissement `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED`) |
   | rectificatif r3 ; r1 comptabilisée, r2 jamais | r1 | r3 − r1 |
   | rectificatif r3 ; r1 et r2 (delta) comptabilisées | r1 et r2 | r3 − (r1 + (r2 − r1)) = r3 − r2 |
   | r1 comptabilisée puis **annulée**, r2 | aucune (`settlement_entry_id` remis à `NULL`) | r2 porte tout |
   | concordance annuelle | autres versions de la période 0 (aucune : une seule concordance par année, 84-5) | ses propres lignes, qui sont déjà le delta de l'année (`vat_annual::lignes_du_delta`, `vat_annual.rs:718-771`) |

   La déduction porte sur **tous les comptes**, compte de décompte et comptes d'arrondi compris : un compte d'arrondi
   changé entre deux versions est contre-passé sur l'ancien et posé sur le nouveau ; un compte de décompte réattribué
   transfère la dette. L'écriture delta reste équilibrée (deux tables équilibrées). Le rectificatif d'une période déjà
   couverte par une concordance annuelle **comptabilisée** de son année n'est pas réduit de ce que la concordance a
   déclaré pour la période : avertissement `VAT_SETTLEMENT_AFTER_ANNUAL { annualReturnId, declaredDelta }`
   (Q-1-2 ; recoupe l'entrée 18 des issues à ouvrir de l'Epic 84), où `annualReturnId` est la concordance comptabilisée
   de l'année et `declaredDelta` (montant signé en chaîne, dû positif) le **mouvement déclaré** par elle pour cette
   période : `Σ mouvement_declare_par_compte` de ses lignes d'instantané dont `entry_date ∈ [period_start,
   period_end]` du décompte. Le montant est donné pour que l'utilisateur juge ; **aucune réduction automatique**
   (double comptage possible, à confirmer avec l'AFC, Q-1-2) — un test le constate sur un exemple chiffré. Un delta entièrement nul → `nothingToPost`
   (AC-10, AC-12).
9. **AC-9 — La date proposée.** `date_proposee(fin: NaiveDate, c: &ContraintesDeDate) -> Option<DateProposee>` (pur) :
   `fin` = `period_end` du décompte (le 31 décembre pour une concordance, `period_end` de sa ligne). La date proposée
   est la **première date ≥ `fin`** postérieure au verrou de période (`books_locked_through`), à toute borne de gel
   (complet ou des montants) des comptes de l'écriture, et **dans un exercice ouvert** (statut ouvert ou rouvert ;
   sinon, le premier jour du premier exercice ouvert suivant qui satisfait les autres bornes). `DateProposee { date,
   deplacee: Option<MotifDeDeplacement> }` avec `MotifDeDeplacement` ∈ `PeriodLocked { through }`,
   `AccountFrozen { account_id, through }`, `FiscalYearClosed`, `NoFiscalYear` (le plus fort à `fin`, ordre du
   module `freezes`). `None` si aucune date ne convient (aucun exercice ouvert après les bornes). Le décompte déposé
   ne déplace rien : l'écriture n'a **aucune ligne codée**, et `Gel::VatPeriodFiled` laisse alors les montants permis
   (`freezes.rs:198-209`) ; un test le prouve par le moteur réel (`gels_from_facts` + `writer_refusal`,
   `freezes.rs:476`, `:574`).
10. **AC-10 — Le libellé et les lignes.** `libelle(kind, period_start, period_end, year, revision) -> String`, en
    français comme les autres flux automatiques (`invoice_settlements_write.rs:430`, `supplier_invoices.rs:2729`) :
    « Décompte TVA du 01.07.2026 au 30.09.2026 », « Décompte TVA rectificatif n° 2 du … au … », « Concordance
    annuelle TVA 2026 » ; au plus 500 caractères. `lignes_d_ecriture(delta) -> Vec<LigneProposee { account_id, debit,
    credit }>` : montant positif au débit, négatif au crédit, ordre stable (comptes du mouvement par `account_id`, puis
    arrondi, puis décompte) ; vide si le delta est vide.

### C. Les routes

11. **AC-11 — `GET /api/v1/vat-returns/{id}/settlement`** (tous rôles, `EXIGENCE_LIRE_DEPOT`,
    `depots_tva.rs:70-74` ; jamais au MCP ; paramètres facultatifs `?date=YYYY-MM-DD&roundingAccountId=` pour
    prévisualiser un choix ; la structure de requête porte `date` avec `#[serde(default, deserialize_with =
    "crate::dates_recues::date_opt")]`, comme le corps du `POST` — la garde `dates_recues_garde.rs` couvre les items
    `Deserialize` de `src/routes`, requêtes comprises, et aucune exception ne s'écrit). Les paramètres se reçoivent en `Result<Query<…>, QueryRejection>` et passent par `routes::vat::requete` (`routes/vat.rs:54`, `pub(crate)`) : une `date` mal formée ou hors de la plage de la base (`date_opt`), un `roundingAccountId` non numérique ou une clé répétée sont refusés en `400 VALIDATION_ERROR` (JSON, message qui nomme le paramètre, C-1-17), avant le `404` : Axum capte le rejet (`QueryRejection`), et le handler le convertit par `requete` en **première instruction**, avant toute lecture (patron de `list_vat_rates`, `routes/vat.rs:150-152`). Ordre : `404 VAT_RETURN_NOT_FOUND` (autre
    société comprise) ; décompte **comptabilisé** (`settlement_entry_id` non nul) → `200 { state: "settled", … }`
    (quel que soit son statut) ; sinon statut autre que `filed` → `409 VAT_RETURN_NOT_FILED { status }` ; méthode
    TDFN ou taux forfaitaire → `409 VAT_SETTLEMENT_METHOD_NOT_SERVED { method }` (C-0-6) ; sinon `200 { state:
    "proposed", … }`. Corps (camelCase, montants en chaînes) :
    ```
    { vatReturnId, version, state,
      proposal: null | {
        date, defaultDate, dateMoved: null | { reason, through?, accountId?, accountNumber? },
        periodFrom, periodTill, label,
        basis: "initial" | "correction" | "annual",
        previousEntries: [{ entryId, entryNumber, entryDate, returnId, revision }],
        lines: [{ accountId, accountNumber, accountName, kind: "vat"|"settlement"|"rounding"|"previous", debit, credit }],
        totals: { debit, credit }, settlementAmount,            // signé : dû positif
        rounding: null | { amount, accountId, proposedAccountId },
        nothingToPost, fingerprint,
        warnings: [{ code, params, message }], blockers: [{ code, params, message }] },   // codes : voir ci-dessous
      settled: null | { entry: { id, number, date }, cancellable, cancelBlockedBy } }
    ```
    `lines[].kind` : `vat` (compte du mouvement), `settlement` (compte de décompte), `rounding` (compte d'arrondi),
    `previous` (compte qui ne figure que dans le « déjà passé » — ancien compte d'arrondi ou de décompte, compte
    sorti du mouvement : sa ligne contre-passe ce que les versions antérieures y ont porté). `blockers[].code` est le
    code que le `POST` rendrait (`VAT_SETTLEMENT_ACCOUNT_MISSING`, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`,
    `VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID`, `VAT_SETTLEMENT_DATE_UNAVAILABLE`, `VAT_SETTLEMENT_NOTHING_TO_POST`),
    avec ses `params` et son `message` ; `warnings[].code` ∈ `VAT_SETTLEMENT_DATE_MOVED`,
    `VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD`, `VAT_SETTLEMENT_LINES_MISMATCH`, `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED`,
    `VAT_SETTLEMENT_AFTER_ANNUAL`, `VAT_SETTLEMENT_NON_VAT_ACCOUNT` (liste fermée, `params` camelCase).
    `blockers` liste ce que le `POST` refuserait avec la même proposition (compte de décompte manquant, compte
    d'arrondi manquant ou invalide, compte archivé, date indisponible, rien à passer) ; `cancelBlockedBy` ∈ `null`,
    `VAT_SETTLEMENT_PAID`, `VAT_SETTLEMENT_LATER_VERSION_SETTLED` (les gels se lisent sur la fiche de l'écriture,
    `editPermission`, et le `DELETE` les oppose). `fingerprint` : empreinte SHA-256 hexadécimale (fonction existante
    `crate::exports::metadata::sha256_hex`, employée par `routes/vat_returns.rs:562`) d'une forme canonique `date` +
    lignes triées `accountId:debit:credit`. Lecture sur `state.lecture()` (transaction de lecture), aucune trace.
12. **AC-12 — `POST /api/v1/vat-returns/{id}/settlement`** (Comptable, Administrateur, clés `read-write` du même rang,
    `EXIGENCE_DEPOSER`, `depots_tva.rs:76-81`), corps `{ version, date?, roundingAccountId?, fingerprint? }`
    (`date` : `#[serde(default, deserialize_with = "crate::dates_recues::date_opt")]`, garde
    `tests/dates_recues_garde.rs`). Refus, **dans cet ordre** : `403` (rôle) ; `400 VALIDATION_ERROR` (forme : le corps se reçoit par un extracteur `impl_validation_extractor!`
    — `SettleVatReturnExtractor`, patron de `FileVatReturnExtractor`, `routes/vat_returns.rs:114`, `extractors.rs:18` —
    qui convertit **tout** rejet du corps, JSON illisible, champ requis absent, et `date` mal formée ou hors de la plage
    de la base refusée par `date_opt`, en `400 VALIDATION_ERROR` et non en `422` natif ; il s'exécute avant le handler,
    donc avant le `404` ; le `?date=` du `GET` : même code, AC-11, C-1-17 ; le message du corps est celui de la macro,
    « corps JSON malformé ou champ requis manquant (…) », sans le texte de plage de `date_opt` ; description des champs
    `"version, date? (AAAA-MM-JJ), roundingAccountId?, fingerprint?"`, sans le marqueur « 1000 à 9999 » de
    `dates_bornes_e2e.rs:47`, qui rendrait tout refus de ce corps semblable à un refus de plage ; le test 18 juge le code,
    non ce texte) ;
    `404 VAT_RETURN_NOT_FOUND` (jugé sur le pool, avant la transaction, comme `file_vat_return`,
    `routes/vat_returns.rs:696-702`) ; **dans la transaction, après les verrous (AC-14)** :
    `409 OPTIMISTIC_LOCK_CONFLICT` (`version` du décompte) ; `409 VAT_RETURN_ALREADY_SETTLED { entryId }` (avant
    le statut : un décompte comptabilisé puis remplacé répond « déjà comptabilisé », comme le `GET`, AC-11) ;
    `409 VAT_RETURN_NOT_FILED { status }` ; `409 VAT_SETTLEMENT_METHOD_NOT_SERVED { method }` ;
    `400 VAT_SETTLEMENT_ACCOUNT_MISSING` (aucun compte actif de rôle `VatSettlement`, imputable, du type
    `VAT_SETTING_ACCOUNT_TYPES.settlement`, `company_invoice_settings.rs:1999`) ;
    `400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID { accountId, reason }` (`reason` ∈ `unknown` — compte inconnu ou d'une
    autre société —, `archived`, `not_postable`, `mirror`, `foreign_currency`, `vat_role` — rôle de TVA —,
    `settlement_role`, `in_movement` — compte du mouvement —, liste fermée) ;
    `400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING` (arrondi non nul, ni compte reçu ni compte proposé utilisable : la
    cible, donc le delta, ne se calcule pas sans lui, d'où sa place **avant** le suivant) ;
    `409 VAT_SETTLEMENT_DATE_UNAVAILABLE` (date non reçue et aucune date proposable, AC-9) ;
    `409 VAT_SETTLEMENT_NOTHING_TO_POST` ; `409 VAT_SETTLEMENT_PROPOSAL_CHANGED { proposal }` (`fingerprint` reçu
    différent de celui de la proposition recalculée sous verrou, **ou** date non reçue dont la date proposée
    recalculée sous verrou n'est plus celle qui a servi à verrouiller l'exercice, AC-14 ; le `fingerprint` est
    facultatif, C-1-9) ; puis les refus de la création
    d'écriture **inchangés** (`create_in_tx`, gels : exercice clos, `PERIOD_LOCKED`, `ACCOUNT_FROZEN`, date hors
    exercice, compte archivé…). Succès `200 { vatReturn: <détail>, entry: { id, number, date }, warnings }`.
    Effets, une transaction : l'écriture (journal `OD`, libellé AC-10, lignes sans code TVA, sans projet, en CHF) par
    `journal_entries::create_in_tx` (`journal_entries.rs:535`, `enforce_postable = false` comme les flux automatiques,
    les comptes reçus étant contrôlés en amont), qui trace `journal_entry.created` ; puis `settlement_entry_id` posé
    et `version` + 1 ; puis l'audit `vat_return.settled` (AC-16). Date : `date` reçue, sinon la date proposée (AC-9) ;
    une date reçue hors de `[period_start, period_end]` est permise, avec l'avertissement
    `VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD` (C-0-8). Compte d'arrondi : reçu, sinon
    `company_invoice_settings.default_rounding_account_id` s'il est utilisable (C-0-7).
13. **AC-13 — `DELETE /api/v1/vat-returns/{id}/settlement`** (mêmes rôles), corps `{ version }` (extracteur `impl_validation_extractor!`, patron de `DeleteVatReturnExtractor`), **sans motif**
    (C-1-11). Refus dans l'ordre : `403` ; `400 VALIDATION_ERROR` ; `404` ; sous verrous : `409 OPTIMISTIC_LOCK_CONFLICT` ;
    `409 VAT_RETURN_NOT_SETTLED` ; `409 VAT_SETTLEMENT_PAID { paymentEntryId }` (`payment_entry_id` non nul,
    posé par tva4b-4) ; `409 VAT_SETTLEMENT_LATER_VERSION_SETTLED { returnId, revision }` (une version **plus
    récente** de la même période est comptabilisée : on annule d'abord la dernière, sans quoi son delta perdrait sa
    base) ; puis les refus de la contre-passation **inchangés** (exercice de l'origine clos, verrou de période, gel,
    compte archivé : `400` qui nomme). Effets, une transaction : `journal_entries::reverse_owned_in_tx`
    (`journal_entries.rs:4056`) avec l'autorité neuve `ReversalAuthority::VatReturn { vat_return_id }` et
    `CancellationDating::OriginDate` (la contre-passation datée de l'écriture, dans son exercice : une annulation ne
    fausse jamais deux exercices, `journal_entries.rs:4085-4090`) ; une ligne insérée dans
    `vat_return_settlement_cancellations` (`company_id`, `vat_return_id`, `journal_entry_id` = l'écriture annulée,
    `reversal_entry_id` = la contre-passation rendue par le socle, `cancelled_at` = instant de l'horloge lu après les
    verrous, `cancelled_by` = l'utilisateur) ; `settlement_entry_id` remis à `NULL`, `version` + 1 ; audit
    `vat_return.settlement_cancelled`. Succès `200 { vatReturn: <détail>, reversalEntry: { id,
    number, date } }`. Le décompte redevient comptabilisable (le `GET` repropose).
14. **AC-14 — L'ordre des verrous** (C-0-8, C-0-13 de l'Epic 84 ; `repositories/vat_returns.rs:17-43`). Fonction
    neuve `vat_returns::lock_for_settlement_in_tx(tx, company_id, id, date: Option<NaiveDate>) -> (VatReturnRecord,
    Vec<VatReturnRecord>)` : rang 1 sentinelle `companies` (par `sentinelle_et_localisation`, `:130`) ; rang 2
    `vat_years` ; rang 3 **l'exercice qui couvre la date de l'écriture** (`FOR UPDATE`) ; rang 4 toutes les versions de
    la période (`verrouiller_rangs_2_a_4`, `:159-218`, **seul** endroit où ces rangs se posent, réemployé avec
    `exercices = date.map(|d| (d, d))` : sans date, le rang 3 est sauté, voir ci-dessous) ; rang 5 les écritures (création ou contre-passation, qui reprennent
    l'exercice déjà tenu). Les lectures des comptes (compte de décompte, compte d'arrondi, rôles des comptes du
    mouvement) se font **après** les verrous, en `LOCK IN SHARE MODE` (comme `create_in_tx` lit les comptes,
    `journal_entries.rs:705-715`), jamais `FOR UPDATE` (C-1-6). La date de l'écriture, quand elle n'est pas reçue, se
    calcule **avant** la transaction sur le pool (patron de `fx_revaluation::post_revaluation`,
    `routes/fx_revaluation.rs:193-205`) ; sous verrou, la création la rejuge (un verrou posé entre-temps rend
    `PERIOD_LOCKED`). Pour le `DELETE`, rang 3 = l'exercice de l'écriture de décompte (date d'origine).
    **Comment la date est connue avant les verrous** (aucune lecture consistante avant eux, `vat_returns.rs:15-43`) :
    *`POST`* — la date est celle reçue ou la date proposée calculée sur le pool avant la transaction ; sous verrou,
    la proposition se recalcule **avec cette date imposée** ; si la date n'avait pas été reçue et que la date
    proposée recalculée diffère (verrou de période, gel ou exercice posés entre-temps), `409
    VAT_SETTLEMENT_PROPOSAL_CHANGED` : l'exercice verrouillé n'est jamais celui d'une autre date. *`DELETE`* — le
    `settlement_entry_id` du décompte et la date de son écriture se lisent sur le pool avant la transaction ; sous
    verrou, `version` égale à celle reçue **et** `settlement_entry_id` égal à celui lu (toute écriture de la colonne
    incrémente `version`, AC-15) prouvent que la date lue vaut encore, sinon `409 OPTIMISTIC_LOCK_CONFLICT`.
    **Sans date avant les verrous** (rang 3 sauté, `date = None` ; aucune écriture ne peut alors s'écrire, le refus
    est certain) : *`POST`* — date non reçue et aucune date proposable sur le pool : sous verrou, la proposition se
    recalcule sans date imposée ; toujours aucune date → `409 VAT_SETTLEMENT_DATE_UNAVAILABLE` à son rang ; une date
    devenue proposable entre-temps → `409 VAT_SETTLEMENT_PROPOSAL_CHANGED` à son rang (l'exercice de cette date n'a
    pas été verrouillé ; le client recommence). *`DELETE`* — `settlement_entry_id` lu `NULL` sur le pool : sous
    verrou, `version` différente → `409 OPTIMISTIC_LOCK_CONFLICT` (une comptabilisation entre-temps l'a incrémentée),
    sinon `409 VAT_RETURN_NOT_SETTLED`. Les deux
    routes s'enveloppent dans `retry_app_on_deadlock` (`kesh-api/src/retry.rs:40`), opérations
    `vat_returns::settle` et `vat_returns::cancel_settlement`.
15. **AC-15 — Les écritures de `vat_returns`, inventoriées.** Trois fonctions neuves, seules à écrire les colonnes
    et la table d'historique :
    `mark_settled_in_tx(tx, company_id, id, entry_id)` (`UPDATE … SET settlement_entry_id = ?, version = version + 1
    WHERE id = ? AND company_id = ? AND settlement_entry_id IS NULL AND status = 'filed'`, une ligne attendue, sinon
    refus typé) et `clear_settlement_in_tx(tx, company_id, id, entry_id)` (`… SET settlement_entry_id = NULL, version
    = version + 1 WHERE … AND settlement_entry_id = ? AND payment_entry_id IS NULL`) ; `insert_settlement_cancellation_in_tx`
    (seule écriture de `vat_return_settlement_cancellations` ; **aucune** fonction ne la met à jour ni ne la
    supprime ; aucune fonction de lecture : tva4b-2 lit la table par sa propre requête, C-2-8, C-1-18). L'inventaire clos du
    doc-comment (`repositories/vat_returns.rs:45-69`) remplace la puce « colonnes `rf_reference`, `amount_due` et
    `settlement_entry_id`, écrites hors de l'Epic 84 » par ces deux fonctions pour `settlement_entry_id` (et laisse
    `rf_reference`, `amount_due` à tva4b-3, `payment_entry_id` à tva4b-4) et y ajoute la table d'historique (insertion
    seule). Le doc-comment de l'entité
    (`entities/vat_return.rs:36-40`, `:64-71`) suit.

### D. Audit, RBAC, multi-société, API

16. **AC-16 — Audit.** Dans la transaction, par `NewAuditLogEntry::for_actor(user_id, api_key_id, …, "vat_return",
    id, …)` (clé d'API comprise), action en littéral :
    - `vat_return.settled` : `details` = clés communes (`details_communs`, `routes/vat_returns.rs:315-322`) +
      `entry_id`, `entry_number`, `entry_date`, `default_date`, `date_moved` (motif ou `null`), `basis`,
      `previous_entry_ids`, `settlement_amount`, `rounding_amount`, `rounding_account_id`, `warnings` (codes),
      `fingerprint_checked` ;
    - `vat_return.settlement_cancelled` : clés communes + `entry_id`, `reversal_entry_id`, `reversal_date`.
    Les deux actions s'inscrivent à `kesh-api/src/audit_labels.rs` (`:264-268`, ordre alphabétique) et à la garde
    `tests/audit_route_registry.rs` (`("post", "vat_returns::settle_vat_return", Traced, Rejouee)`,
    `("delete", "vat_returns::cancel_vat_return_settlement", Traced, Rejouee)` ; compteur `traced` 181 → 183,
    `:1399-1406`, recompté à la source par la garde ; **et** les deux compteurs qu'elle tient avec lui : le total
    `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` 195 → 197 (`:1472-1474`), l'inventaire des routes relevées
    `assert_eq!(tout.len(), 195)` → 197 (`:1954`, avec sa ligne d'historique) et le manuel d'administration, que la
    garde `le_manuel_dit_le_compte_du_registre` lit — `docs/manual/fr/chapitres/administration/securite.tex:107`,
    « 181 des 190 routes à verbe mutant » → « 183 des 192 » et « 181 + 4 + 5 = 190 » → « 183 + 4 + 5 = 192 » ; tous
    recomptés par la garde après la fusion de tva4b-3 et tva4b-4, qui y ajoutent aussi) ; **et** la puce « Les décomptes de TVA déposés »
    du même chapitre (`securite.tex:113`) reçoit les trois routes et leurs rangs (`GET …/settlement` par tous les rôles,
    clés d'API comprises ; `POST` et `DELETE` réservés aux rôles Comptable et Administrateur, clé `read-write` du même
    rang, clé `read` → `403 API_KEY_READ_ONLY`) et les deux actions `vat_return.settled` et
    `vat_return.settlement_cancelled` (C-1-18 ; tva4b-7 n'y est plus que le filet, sa C-7-12). `journal_entry.created` et `journal_entry.reversed` restent
    écrits par le socle.
17. **AC-17 — RBAC et multi-société.** `GET` dans les routes de lecture (`lib.rs:1506-1526`), `POST` et `DELETE` dans
    `comptable_routes` (`lib.rs:770-784`) ; Consultation → `403` aux deux écritures ; une clé `read-only` → `403` ;
    pas d'`ensure_not_pat` (ouvertes aux clés `read-write`, comme le dépôt) : aucune ligne à `admin_pat_denied_e2e.rs`.
    Société lue sur `current_user`, jamais en paramètre ; un décompte d'une autre société → `404
    VAT_RETURN_NOT_FOUND` aux trois routes (aucune écriture, aucune trace) ; un `roundingAccountId` d'une autre société
    → `400 VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID { reason: "unknown" }` (indiscernable d'un compte absent).
18. **AC-18 — `docs/api-external.md`.** Ligne du tableau des ressources (`:247`) complétée ; section « Les décomptes
    déposés » (`:2639` et suivantes) : sous-section « Comptabiliser un décompte » (les trois routes, corps, réponses,
    refus dans l'ordre, la règle du delta d'AC-8, la date d'AC-9, l'arrondi, `fingerprint`, `paymentEntryId` au
    détail, le refus `OWNED_BY_VAT_RETURN` d'AC-19 et le recodage refusé d'AC-20). Les énumérations existantes des motifs et des types de pièce reçoivent leur valeur neuve
    (`grep -nE "OWNED_BY_SETTLEMENT|bankTransaction" docs/api-external.md`, relevé à T0 : `:481`, `:693-694`, `:794`
    — `document.type` gagne `vatReturn`, et le journal d'audit du lettrage en reçoit la valeur —, `:909`, `:929`) ; la
    sortie de l'outil MCP `kesh_postes_ouverts` gagne la valeur `vatReturn` de `nature` (additif, AC-19). Phrase
    « `amountDue` (toujours `null` dans cette release) » laissée à tva4b-3. La table du § 10 « Gestion des erreurs »
    (lignes `VAT_RETURN_*`, `:3077-3084` au relevé, T0 le refait) reçoit une ligne par code de cette story (code,
    statut, route, `details`, mention de la release) : `VAT_RETURN_NOT_FILED` si 84-6a ne l'y a pas inscrite (sinon
    sa ligne est élargie au `GET` et au `POST …/settlement`, `details { status }`), `VAT_RETURN_ALREADY_SETTLED`,
    `VAT_RETURN_NOT_SETTLED`, `VAT_SETTLEMENT_PAID`, `VAT_SETTLEMENT_METHOD_NOT_SERVED`, `VAT_SETTLEMENT_ACCOUNT_MISSING`
    et les six codes de C-1-13 ; `VAT_RETURN_NOT_FOUND` (`/vat-returns/{id}…`) couvre déjà les trois routes. Les
    phrases que cette story rend fausses sont récrites (C-1-18) : `:2861` (« le delta n'est pas comptabilisé ») et
    `:2972-2973` (« la comptabilisation et le paiement de la différence … ne sont pas faits par Kesh ») disent que la
    comptabilisation passe par `…/settlement` (renvoi à la sous-section neuve) ; la moitié « paiement » reste vraie
    jusqu'à tva4b-4, qui la récrit (sinon le filet de tva4b-7, sa C-7-11).

### E. La propriété de l'écriture et les gels

19. **AC-19 — `DocumentKind::VatReturn`.** Variante ajoutée en **dernier** de `DocumentKind`
    (`journal_entries.rs:3515-3530`, rang 8 de la précédence de `reversal_blockers`, après la transaction bancaire) ;
    `reversal_blocker() → ReversalBlocker::OwnedByVatReturn` (variante neuve de `errors.rs:521-574`, placée avant
    `AccountArchived`, qui reste le dernier) ; `code()` → `OWNED_BY_VAT_RETURN` ; `as_str()` → `"vatReturn"` ;
    `blocks_manual_lettering()` → **faux** (C-1-8) ; `rank()` / `from_rank()` → 5. `document_owners`
    (`:3680-3797`) : sixième bloc `UNION ALL` sur `vat_returns.settlement_entry_id` (dérivée `MIN(id)` jointe en
    retour, bornée par la liste et par `je.company_id`, `number` = `NULL`), et le tableau des marqueurs passe à
    `[1, 1, 2, 1, 1, 1]`. `client_invoice_of` (`letterings/open_items.rs:309-318`) reçoit le bras `VatReturn => None` ;
    **le seul autre `match` exhaustif sur `DocumentKind` hors `kesh-db`** (inventaire clos par `grep -rn
    "DocumentKind::BankTransaction" crates`, T0 le refait) : `kesh-api/src/mcp/outils/postes_ouverts.rs:78-86`
    (`nature()`, `NaturePiece` `:41-47` et `champ_enum!` `:70`) reçoit `DocumentKind::VatReturn =>
    NaturePiece::VatReturn`, valeur sérialisée `vatReturn` — changement **additif** de la sortie de
    `kesh_postes_ouverts` (le test de contrat du protocole et la doc de l'outil suivent ; l'outil ne sert aucune
    route de décompte).
    `reversal_blocker_message` (`kesh-api/src/errors.rs:3399-3440`) : clé `journal-entries-reverse-blocked-vat-return`,
    « Cette écriture est l'écriture de décompte d'un décompte de TVA : annulez la comptabilisation depuis le décompte,
    qui indique si c'est possible. » (quatre locales). `ReversalAuthority::VatReturn { vat_return_id }`
    (`journal_entries.rs:4003-4044`) lève `OwnedByVatReturn` pour ce décompte seulement (`exempts`), aucun contrôle de
    rôle de colonne (une seule colonne). La justification provisoire de `journal_entries_modification.rs:80-90`
    (« déclarée, jamais écrite dans l'Epic 84 ») est remplacée par `"OwnedByVatReturn"` (entrée 8 des issues à ouvrir
    de l'Epic 84, traitée ici). Conséquences, chacune testée : `PUT` et `DELETE` de l'écriture → `409
    OWNED_BY_VAT_RETURN` (par `modification_guard`, `:1869-1915`, et `delete_in_tx`) ; `POST /reverse` → `409
    OWNED_BY_VAT_RETURN` ; `GET /journal-entries/{id}` sert `reversalBlockedBy` et `modificationBlockedBy` =
    `OWNED_BY_VAT_RETURN` (l'écran est tva4b-6).
20. **AC-20 — Le recodage de TVA refusé.** Le geste « attributs de ligne » ne soumet pas les attributs de TVA à la
    garde de propriété (`line_attributes.rs:35-39`, étape 5 `:573-582` : « une écriture de pièce se recode ») ; pour
    l'écriture de décompte, poser un code en ferait une ligne comptée par un décompte suivant (double comptage). Règle
    neuve à l'étape 5 : si un attribut de TVA change (`tva_changee`, `:275`) et que l'écriture est possédée par un
    décompte (`document_owners` rend `VatReturn`), refus `409 OWNED_BY_VAT_RETURN` (même conversion
    `modification_refusal`). Couvre `PATCH …/line-attributes`, le lot du recodage et celui de l'appariement (tous deux
    par `line_attributes::apply_in_tx`, `vat_recoding.rs:20-33`) — dans un lot, refus **par élément**
    (`refus_d_element`, `failed[]`, *Pattern batch*). Libellé et projet restent soumis à la garde existante (déjà
    refusés pour une écriture possédée). La lecture du recodage (`vat_recoding.rs:419-466`, les deux requêtes de `selectionner` `:395`, **partagée** par
    `lire_page` et `lire_page_appariement` : un seul site pour les deux écrans) exclut les écritures désignées par `vat_returns.settlement_entry_id` (`AND NOT EXISTS (SELECT 1 FROM
    vat_returns vr WHERE vr.company_id = je.company_id AND vr.settlement_entry_id = je.id)`), compte compris : l'écran
    ne propose pas ce que le geste refuse.
21. **AC-21 — Les gels, sans moteur neuf.** Aucun gel n'est réécrit : la création passe par `create_in_tx` (verrou de
    période, exercice clos, gels de comptes, période de TVA déposée jugés par `refuse_frozen` /
    `writer_refusal`) et l'annulation par `reverse_owned_in_tx`. Tests de bout en bout, un par gel : exercice clos
    (date reçue dans l'exercice clos) → refus de l'exercice ; verrou de période couvrant la date reçue →
    `PERIOD_LOCKED` ; gel complet d'un compte de TVA à la date → `ACCOUNT_FROZEN` ; période du décompte déposé (date =
    fin de période, écriture sans code) → **permise** ; annulation après pose d'un verrou de période couvrant la date
    de l'écriture → `PERIOD_LOCKED`. Et l'écriture de décompte n'est jamais « comptée » : aucune ligne codée, donc ni
    `VAT_RETURN_FROZEN` ni entrée à un instantané (test : un brouillon de la période suivante créé après la
    comptabilisation ne la compte pas).

### F. L'inventaire des chemins d'écriture (classe de défauts fermée)

22. **AC-22 — Tout chemin qui pourrait écrire, modifier ou supprimer l'écriture de décompte** est résolu ou écrit
    comme angle mort (Dev Notes, « Inventaire »), et chaque ligne « résolu » a son test. Le développement **recontrôle
    l'inventaire au code** (T0) et y ajoute tout chemin oublié.

### G. Manuel et notes de version

23. **AC-23 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : sous-section neuve
    `\subsubsection{Comptabiliser le décompte}\label{sec:decompte-tva-comptabiliser}`, après « La concordance annuelle »
    (`:679`) et avant `\subsection{Codes TVA}` (`:701`) : ce que Kesh propose (mouvement déclaré → compte de décompte),
    l'arrondi et son compte, la date proposée et ses déplacements, le delta d'un rectificatif et d'une concordance (le
    tableau d'AC-8 en prose), l'annulation (contre-passation datée de l'écriture, refusée si payé ou si une version
    plus récente est comptabilisée), l'écriture en lecture seule hors du décompte, TDFN et taux forfaitaire non servis.
    Mention d'en-tête comme `:681` (« les gestes passent par l'API `/api/v1/vat-returns/{id}/settlement` ; l'écran les
    reprend ») — tva4b-5 la retire en ajoutant l'écran. Phrases que cette story rend fausses, récrites (C-1-18) :
    `:677` (« L'écart n'est pas comptabilisé par Kesh : l'écriture de décompte viendra avec la comptabilisation du
    décompte ») renvoie à `sec:decompte-tva-comptabiliser` (le delta du rectificatif se comptabilise) ; `:697` (« Kesh
    ne la comptabilise pas », différence de la concordance) dit qu'elle se comptabilise comme un décompte (même
    renvoi), le paiement restant décrit par tva4b-5 (`sec:decompte-tva-payer`). **Pas de PDF** (régénéré à la release).

## Tasks / Subtasks

- [x] **T0 — Recontrôle (étape 0, avant toute ligne).** Relire au code de la branche, à sa tête, chaque ligne citée
  (chemins et numéros pouvant avoir bougé) ; relire les fiches sœurs tva4b-2 à tva4b-6 telles qu'elles sont, et
  l'Epic 84 (84-6a, 84-7) ; jouer la migration sur une base jetable MariaDB 10.11 ; refaire l'inventaire d'AC-22 au
  code (`grep -rn "journal_entries\b" crates/kesh-db/src/repositories/ | grep -E "UPDATE|DELETE"`, gestes de lot,
  imports). Écrire au Change Log chaque écart trouvé et sa résolution.
- [x] **T1 — Tests d'abord (rouges sans le code)** : ceux de la section « Tests prescrits », dans l'ordre kesh-core,
  kesh-db, kesh-api ; constater leur rouge (compilation ou assertion) et le dire au Change Log.
- [x] **T2 — Migration et registres** (AC-1 à AC-4, sites de la sauvegarde et des exports compris) : fichier (colonne et table), audit des migrations recompté,
  squash, `sha384`, P6, P7, sauvegarde (absences, `TABLES_TO_TRUNCATE`, export), entité `VatReturnSettlementCancellation`
  (`entities/vat_return.rs`, sans `Serialize`), `COLONNES`, détail, garde d'inventaire (trois lignes), liste de l'export.
- [x] **T3 — kesh-core** (AC-5 à AC-10) : module `vat_settlement.rs`, refus typés `RefusEcritureDeDecompte`
  (`thiserror`, `as_str` = code stable), constantes de codes, fonctions pures.
- [x] **T4 — kesh-db** (AC-14, AC-15, AC-19, AC-20) : `DocumentKind::VatReturn` et ses quatre méthodes,
  `document_owners`, `ReversalBlocker::OwnedByVatReturn`, `ReversalAuthority::VatReturn`, `client_invoice_of`, et le `match` MCP
  de `postes_ouverts.rs` (AC-19) ; `uq_vat_returns_settlement_entry` et `usable_role_account` / `usable_settlement_account` ;
  `lock_for_settlement_in_tx`, `mark_settled_in_tx`, `clear_settlement_in_tx`, `insert_settlement_cancellation_in_tx`,
  lecture « déjà passé »
  (`settled_postings_in_tx` : lignes des écritures `settlement_entry_id` des autres versions verrouillées,
  `SUM(debit − credit)` par compte, plus la liste des écritures pour `previousEntries`), lecture du compte de rôle
  `VatSettlement` utilisable et du compte d'arrondi (`Lecture::Conseil` pour le `GET`, `LOCK IN SHARE MODE` sous le
  `POST`), faits de date (`ContraintesDeDate` : verrou, exercices, bornes de gel des comptes de l'écriture par
  `accounts::freeze_bounds_in_tx`) ; règle d'AC-20 dans `line_attributes.rs` et filtre de `selectionner` (partagé par `lire_page` et
  `lire_page_appariement`).
- [x] **T5 — kesh-api** (AC-11 à AC-13, AC-16 à AC-18) : service `services/decompte_ecriture.rs` (proposition partagée
  par le `GET` et le `POST`, une seule fonction `proposition_in(conn, …)` — DRY : le `POST` recalcule sous verrou par
  la même fonction), handlers dans `routes/vat_returns.rs` (`get_vat_return_settlement`, `settle_vat_return`,
  `cancel_vat_return_settlement`), variantes d'`AppError` et leurs réponses (code, message traduit, `details`), routes
  à `lib.rs`, audit, garde des dates, `audit_labels.rs`, `audit_route_registry.rs`, `docs/api-external.md`.
- [x] **T6 — i18n** : clés serveur dans les quatre catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
  (section « Décomptes TVA ») : `journal-entries-reverse-blocked-vat-return`, `error-vat-return-not-filed`,
  `error-vat-return-already-settled`, `error-vat-return-not-settled`, `error-vat-settlement-paid`,
  `error-vat-settlement-later-version-settled`, `error-vat-settlement-method-not-served`,
  `error-vat-settlement-nothing-to-post`, `error-vat-settlement-proposal-changed`, `error-vat-settlement-account-missing`,
  `error-vat-settlement-rounding-account-missing`, `error-vat-settlement-rounding-account-invalid`,
  `error-vat-settlement-date-unavailable`, et les messages des avertissements et empêchements
  `vat-settlement-warning-date-moved`, `-date-outside-period`, `-lines-mismatch`, `-previous-not-settled`,
  `-after-annual`, `-non-vat-account`. `error-vat-return-not-filed` est posée par 84-6a : la réemployer, texte
  généralisé (voir Dépendances, 84-6a) ; la poser ici seulement si 84-6a n'est pas fusionnée (T0).
  Aucun site frontend (tva4b-6) : `sitesTotal` d'`i18n-keys.test.ts` inchangé.
- [x] **T7 — Manuel** (AC-23) ; **T8 — Notes de version** (section plus bas) ; **T9 — Gates** : par story, `fmt` et
  `clippy` du workspace, nextest complet (**exception `kesh-db` : gate complet même en cours de boucle**, la story
  touche une migration et des dépôts), Vitest et `npm run check` (aucun changement attendu, preuve que le frontend
  ne casse pas sur le motif neuf), E2E partiel des écrans du journal et de la TVA ; `gate-ci` et E2E complet à la fin
  de l'epic. Base de gate remise à zéro avant tout gate complet.

## Tests prescrits (écrits d'abord ; chacun rougit sans le code)

### kesh-core — `vat_settlement_tests.rs`

1. `effectif_vente_et_achat` : une vente 1000 + TVA 81 (crédit 2200), un achat TVA 40 (débit 1170) → mouvement
   `{2200: 81, 1170: −40}`, cible `{2200: 81, 1170: −40, s: −41}`, lignes : débit 2200 81, crédit 1170 40, crédit `s` 41.
2. `invariant_somme_egale_payable` : sur des formulaires générés (`vat_form_generateur.rs`), méthode effective,
   `instantane_du_formulaire` puis `mouvement_declare_par_compte` : `Σ = totals.payable` pour chacun (propriété ;
   corrections 415/420 de signe négatif, acquisitions 382/383 et leur déduction 400/405, dégrèvement 410 compris).
3. `roles_differes_jamais_comptes` : une ligne `tax_deferred` à `form_box` et `amount` non nuls (instantané forgé) ne
   contribue rien. `ligne_sans_contribution` : `form_box = None` ne contribue rien. `ligne_base` : rien.
4. `ligne_etrangere_absente` : un formulaire dont une ligne porte un code d'une autre juridiction → instantané sans
   cette ligne → mouvement sans son compte.
5 bis. `compte_de_decompte_dans_le_mouvement` : une ligne `tax` sur le compte de décompte lui-même → cible équilibrée
   (`Σ T = 0`, `T[s]` additionné), avertissement `VAT_SETTLEMENT_NON_VAT_ACCOUNT`.
5. `arrondi_cinq_centimes` : payable 123.42, arrondi 123.40 → `T[r] = −0.02`, `T[s] = −123.40` ; arrondi 123.45 depuis
   123.43 → `T[r] = +0.02`. Sans compte d'arrondi → `CompteDArrondiManquant`. Arrondi nul sans compte → accepté.
6. `remboursement` : payable négatif (impôt préalable supérieur) → `T[s]` débiteur ; `settlementAmount` négatif.
7. `methode_non_servie` : `NetTaxRate` et `FlatRate` → `MethodeNonServie { method }`, code
   `VAT_SETTLEMENT_METHOD_NOT_SERVED`.
8. `delta_cas_du_tableau` : un test par ligne du tableau d'AC-8 (r2 sur r1 passée, r1 jamais, r3 sur r1 et r2, compte
   d'arrondi changé, compte de décompte changé, delta nul → vide).
9. `date_proposee_*` : fin de période libre → même date, `deplacee = None` ; verrou au 30.09 → 01.10 `PeriodLocked` ;
   exercice clos au 31.12, fin 31.12 → 01.01 de l'exercice suivant ouvert `FiscalYearClosed` ; gel des montants d'un
   compte de l'écriture au 15.10 → 16.10 `AccountFrozen` ; aucun exercice ouvert après → `None` ; et un test par le
   moteur réel : `writer_refusal(gels_from_facts(faits, état sans ligne codée daté de la fin d'une période déposée),
   Amounts)` rend `None`.
10. `libelle_*` : trois genres, bornes au format suisse, longueur ≤ 500.

### kesh-db (`#[sqlx::test(migrations = "./test-schema")]`)

11. `document_owners_rend_le_decompte` : une écriture désignée par `settlement_entry_id` → `[DocumentOwner { kind:
    VatReturn, id: <décompte> }]` ; une autre société → absente ; ordre de précédence avec une transaction bancaire
    sur la même écriture (forgée) : `BankTransaction` avant `VatReturn`.
12. `reversal_blockers_owned_by_vat_return` ; `modification_guard_refuse_put_et_delete` ;
    `reverse_owned_avec_autorite_du_decompte` (lève le seul motif du décompte nommé ; l'autorité d'un autre décompte
    ne lève rien).
13. `line_attributes_refuse_la_tva_sur_l_ecriture_de_decompte` (code posé sur la ligne `VatPayable` → refus) et
    `line_attributes_laisse_le_projet_refuse_comme_avant` (garde de propriété existante) ;
    `recodage_lot_refus_par_element` ; `lire_page_n_affiche_pas_l_ecriture_de_decompte`.
14. `mark_settled_une_fois` (second appel → refus ; statut `superseded` → refus) ; `clear_settlement_refuse_si_paye`
    (`payment_entry_id` forgé) ; `version_incrementee` ; `settlement_entry_unique` (un second décompte désignant la même écriture → refusé par `uq_vat_returns_settlement_entry` ;
    plusieurs `NULL` admis) ; `historique_des_annulations` (une ligne par annulation, deux
    annulations successives du même décompte → deux lignes ; second insert de la même écriture → `UNIQUE` ; suppression
    d'une écriture désignée → refusée par la clé étrangère ; autre société → invisible à la lecture).
15. `settled_postings_somme_les_autres_versions` (exclut la version cible et les annulées) ;
    `lock_for_settlement_ordre_des_verrous` (empreinte des verrous par entrelacement, patron de
    `journal_entries_modification.rs` famille 2 : un dépôt concurrent de la même période attend).
16. Gardes existantes rendues rouges puis vertes : `journal_entries_modification.rs` (inventaire), `backup.rs`
    (`absences_admises_epic_37_sont_gardees`), `test_schema_guard.rs` (squash, `sha384`).

### kesh-api (de bout en bout, `tests/vat_return_settlement_e2e.rs`, données écrites par l'application : codes,
réglage de l'année, écritures codées, dépôt par `POST /vat-returns` puis `/file`)

17. `proposer_puis_comptabiliser` : `GET` → `proposed`, lignes et `fingerprint` ; `POST` avec ce `fingerprint` →
    `200`, écriture `OD` sans code, solde du compte de décompte = `computedAmountDue` ; `settlementEntryId` au
    détail ; `version` + 1 ; audit `vat_return.settled` et `journal_entry.created` avec l'acteur (clé d'API comprise).
18. `refus_dans_l_ordre` : un test par refus d'AC-12 et d'AC-13, dont `fingerprint` périmé (une version antérieure
    annulée entre `GET` et `POST`) → `409 VAT_SETTLEMENT_PROPOSAL_CHANGED` ; date non reçue et verrou de période posé
    entre le calcul et les verrous → `409 VAT_SETTLEMENT_PROPOSAL_CHANGED` (AC-14) ; décompte déposé, comptabilisé puis
    remplacé : `POST` → `ALREADY_SETTLED` (non `NOT_FILED`) ; aucune date proposable avant les verrous (rang 3 sauté)
    → `DATE_UNAVAILABLE`, et la même avec un exercice ouvert entre le calcul et les verrous → `PROPOSAL_CHANGED` ;
    `DELETE` d'un décompte non comptabilisé → `NOT_SETTLED` sans verrou d'exercice ; arrondi non nul sans compte → `ROUNDING_ACCOUNT_MISSING`
    (avant `NOTHING_TO_POST`) ; chaque `reason` de `ROUNDING_ACCOUNT_INVALID` ; une `date` mal formée ou hors plage, au corps du `POST` et au `?date=` du `GET` : `400 VALIDATION_ERROR` aux deux (C-1-17), refusée avant le `404` ; de même un `roundingAccountId` non numérique ou répété au `GET`, et un corps illisible ou sans `version` au `POST` et au `DELETE` (`400 VALIDATION_ERROR`, sur un décompte inexistant : jamais `404`).
19. `rectificatif_delta` : r1 déposée et comptabilisée, réouverture, correction datée dans la période, r2 déposée →
    `GET` rend `basis: "correction"`, le delta seul, `previousEntries = [r1]` ; après `POST`, Σ des deux écritures sur
    le compte de décompte = montant de r2.
20. `concordance_annuelle` : périodes déposées, correction à sa date, concordance déposée → l'écriture porte son delta.
21. `annulation` : `DELETE` → contre-passation datée de l'origine, `settlementEntryId` `null`, ligne d'historique
    (écriture, contre-passation, instant de l'horloge de test, auteur), `GET` repropose ;
    `DELETE` de r1 quand r2 est comptabilisée → `409 VAT_SETTLEMENT_LATER_VERSION_SETTLED`.
22. `gels` : les cinq cas d'AC-21.
23. `rbac_et_societe` : Consultation `403` aux écritures, `200` au `GET` ; clé `read-only` `403` ; autre société
    `404` aux trois routes ; `roundingAccountId` d'une autre société `400 { reason: "unknown" }`.
24. `ecriture_en_lecture_seule` : `PUT`, `DELETE`, `POST /reverse` de l'écriture → `409 OWNED_BY_VAT_RETURN` ;
    `GET /journal-entries/{id}` → `reversalBlockedBy = OWNED_BY_VAT_RETURN`.
25. `methode_non_servie` : année réglée en TDFN, décompte déposé (forgé en base si le dépôt TDFN n'est pas servi) →
    `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` au `GET` et au `POST`.
26. `sauvegarde_aller_retour` : décompte comptabilisé **puis annulé puis comptabilisé de nouveau**, export
    `.keshbackup`, import dans une installation neuve → `settlement_entry_id` et lignes de
    `vat_return_settlement_cancellations` intacts, propriété rétablie (le `PUT` de l'écriture refusé) ; l'export CSV
    global porte `vat_return_settlement_cancellations.csv` et la colonne `payment_entry_id`.
27. `rectificatif_apres_concordance` : concordance annuelle comptabilisée, puis rectificatif d'une de ses périodes →
    avertissement `VAT_SETTLEMENT_AFTER_ANNUAL` avec `annualReturnId` et `declaredDelta` du chiffrage d'AC-8, la
    proposition non réduite.
28. `mcp_postes_ouverts_nature_vat_return` : un poste du compte de décompte lu par l'outil MCP rend `nature =
    "vatReturn"` (et le test de contrat du protocole reste vert).

### Mutations prescrites (chacune doit faire rougir au moins un test nommé)

- M1 : dans `mouvement_declare_par_compte`, ignorer le filtre des rôles différés → test 3.
- M2 : inverser le signe de l'effet (`prealable − du`) → tests 1, 2.
- M3 : ne pas déduire les versions passées (delta = cible) → tests 8, 19.
- M4 : déduire aussi les écritures annulées (lire les versions sans filtre `settlement_entry_id IS NOT NULL`) → 8, 15.
- M5 : arrondi porté sur le compte de décompte → test 5 et le solde de 17.
- M6 : retirer le bloc `vat_returns` de `document_owners` → 11, 12, 24.
- M7 : retirer la règle d'AC-20 → 13.
- M8 : `CancellationDating::Today` au lieu d'`OriginDate` → 21.
- M9 : supprimer le contrôle `VAT_SETTLEMENT_LATER_VERSION_SETTLED` → 21.
- M12 : omettre l'insertion de l'historique à l'annulation → 21, 26.
- M13 : retirer `uq_vat_returns_settlement_entry` de la migration → `settlement_entry_unique` (14).
- M14 : affecter `T[s]` au lieu de l'additionner à `m[s]` → test 5 bis.
- M10 : prendre le verrou des versions avant l'exercice → 15 (entrelacement).
- M11 : bras `NetTaxRate` servi comme `Effective` → 7, 25.

## Dev Notes

### Ce que porte l'instantané, par compte (vérifié au code)

- `vat_return_lines` : **une ligne par (ligne d'écriture comptée, chiffre, taux)**, `account_id` de la ligne d'écriture
  (`vat_returns.rs:598-626`, `lignes_de` `:731-830`) ; `amount` = somme des contributions **d'impôt** à ce (chiffre,
  taux) ; `base_amount` = celles de base ; `line_amount` = débit − crédit, **répété**, ne se somme pas.
- Pour toute ligne `tax` comptée, l'effet de ses contributions sur le solde vaut `−line_amount` (vente : `crédit −
  débit` en impôt dû ; achat 400/405/410 : `débit − crédit` en impôt préalable ; correction 415/420 : `crédit − débit`
  au signe −1 ; acquisition : dette au 38x et déduction 400/405 — `vat_form.rs:1660-1817`). Lire l'effet par
  `effet_sur_les_totaux` plutôt que `line_amount` garde **une seule** table chiffre → total (C-1-1) et rend
  l'invariant `Σ = payable` démontrable.
- Ce qui n'est pas à l'instantané : lignes de TVA étrangère (`ForeignLineIgnored`, `vat_form.rs:991-997`), rôles
  différés (`:973`), lignes hors de la période calendaire. Les lignes à avertissement bloquant y sont, `form_box =
  None`, montants nuls.
- Concordance annuelle : ses lignes sont **déjà** le delta (`grand livre − déposées`, agrégé par écriture, compte,
  code, rôle, chiffre, taux ; `vat_annual.rs:700-771`) ; ses totaux viennent du delta des instantanés
  (`:604-690`). L'avertissement `VAT_SETTLEMENT_LINES_MISMATCH` existe pour le cas où les deux divergeraient.
- **Un compte du mouvement qui n'a plus le rôle `VatPayable` ou `VatRecoverable`** (ligne `tax` sur un compte sans rôle
  de TVA, que la concordance signale déjà ; rôle retiré depuis) : la ligne de l'écriture le solde quand même (c'est là
  que la TVA déclarée a été écrite), avec l'avertissement `VAT_SETTLEMENT_NON_VAT_ACCOUNT { accountId,
  accountNumber }` — signaler, jamais bloquer (C-1-2). Rôle lu au moment de la proposition.

### Le compte de décompte et l'arrondi

- Rôle `VatSettlement` singleton (`entities/account.rs:101-102`, `:186-206`), type exigé
  `VAT_SETTING_ACCOUNT_TYPES.settlement` (`company_invoice_settings.rs:1999`). La lecture existante
  `lock_usable_role_account` (`:2096-2110`, privée) prend `FOR UPDATE` : ne pas l'appeler sous ce geste (C-1-6) ;
  factoriser sa requête et son contrôle (imputable, type ; l'actif se lit par le rôle singleton, qui n'existe que pour un
  compte actif) dans une fonction **`pub`** `usable_role_account(conn, company_id, role, expected, lock:
  AccountLock) -> Result<Option<i64>, DbError>` (`AccountLock::{None, Share, Update}` : `Update` pour
  `lock_vat_role_accounts_in_tx`, `Share` pour ce geste, `None` pour la lecture du `GET`), et un enrobage `pub
  usable_settlement_account(conn, company_id, lock)` (rôle `VatSettlement`, type `VAT_SETTING_ACCOUNT_TYPES.settlement`)
  que **tva4b-4 réemploie** (sa D-1.3 attend une aide publique unique ; `pub` et non `pub(crate)`, car elle est appelée
  depuis `kesh-api`) — DRY, aucune seconde copie du contrôle.
- Compte d'arrondi proposé : `company_invoice_settings.default_rounding_account_id` (Story 25-4-c3-a1 ; lecture
  existante du réglage, `company_invoice_settings.rs:47`). Contrôles d'AC-12 ; un compte en devise est refusé (lignes
  CHF seulement, aucune partie en devise).

### Inventaire des chemins d'écriture de l'écriture de décompte (AC-22)

| Chemin | Effet possible | Résolution |
|---|---|---|
| `PUT /journal-entries/{id}` | réécrire lignes, date, montants | **résolu** : `modification_guard` → `Owned(OwnedByVatReturn)` (AC-19), test 24 |
| `DELETE /journal-entries/{id}` | supprimer | **résolu** : même garde (`delete_in_tx` sous `enforce_ownership`) ; FK `RESTRICT` en défense ; test 24 |
| `POST /journal-entries/{id}/reverse` (et contre-passation au début de l'exercice suivant, `reverse_at_next_fiscal_year_start_in_tx`, `:4493`) | contre-passer hors du décompte, laisser `settlement_entry_id` sur une écriture annulée | **résolu** : `reversal_blockers` (`reverse_in_tx_inner` sans autorité, `:4721-4734`) ; T0 vérifie que la seconde passe par `reverse_in_tx_inner` ; test 24 |
| `DELETE /vat-returns/{id}/settlement` | contre-passer | **le** chemin : `reverse_owned_in_tx` + autorité étroite + `clear_settlement_in_tx` dans la même transaction |
| `PATCH …/line-attributes` — libellé, projet | changer des attributs hors TVA | **résolu** : garde de propriété existante (étape 5) — refusés, comme pour toute écriture de pièce |
| `PATCH …/line-attributes` — attributs de TVA ; lots du recodage et de l'appariement | coder une ligne → comptée par un décompte suivant | **résolu** : règle neuve d'AC-20 ; lecture du recodage filtrée ; tests 13 ; lots : refus par élément (`failed[]`, `OWNED_BY_VAT_RETURN`, revue de code P1, H1), `recodage_lot_refus_par_element` |
| `PATCH …/line-attributes` — attributs de TVA de la **paire annulée** (écriture de décompte contre-passée et sa contre-passation) ; lots du recodage et de l'appariement | hors de la période déposée (date déplacée, période rouverte), coder une ligne de l'une des deux → impôt déjà déclaré compté par un décompte suivant | **résolu** (revue de code P1, M1) : la règle 5 bis lit aussi `vat_return_settlement_cancellations` (`journal_entry_id`, `reversal_entry_id`) → `409 OWNED_BY_VAT_RETURN`, `documentId` = le décompte ; lecture du recodage filtrée de même ; `PUT`, `DELETE`, contre-passation : `AlreadyReversed` / `IsAReversal` existants ; test `paire_annulee_non_recodable` |
| Réaffectation de projet (36-16a, `project_reassignment.rs`) | changer le projet des lignes | **permis, assumé** : la réaffectation ne consulte pas la propriété (elle change aussi le projet d'une écriture de facture) ; attribut analytique, sans effet sur la TVA ni les montants (C-1-10) |
| Lettrage manuel (`letterings.rs`, R5) | lettrer la ligne du compte de décompte avec son paiement | **permis, voulu** : `blocks_manual_lettering = false` (C-1-8) ; le lettrage ne change aucun montant ; l'annulation d'une écriture lettrée suit la contre-passation telle qu'elle est (R6, `:4743-4748`) |
| Rapprochement : rattacher une transaction à une écriture déjà passée (#671, `reconciliation_link.rs:488-540`) | faire de l'écriture de décompte l'écriture d'une transaction | **résolu par construction** : condition 3 (mouvement sur le compte du grand livre de la banque égal au montant) — l'écriture de décompte n'a aucune ligne bancaire ; T0 le confirme, test négatif dans tva4b-4 si elle y touche |
| Rapprochement : affecter, ventiler, accepter une proposition | créer une écriture neuve | sans objet : aucun ne réécrit une écriture existante |
| Dévalidation, avoir, annulations de pièces | contre-passer l'écriture de leur pièce | sans objet : autorités étroites d'une autre pièce (`exempts`, `:4028-4043`) |
| Réévaluation de fin d'exercice (37-5), écritures d'ouverture et de clôture | écrire des écritures neuves | sans objet ; la réévaluation ne touche que les comptes en devise |
| Import d'installation (`.keshbackup`) et remise à zéro de démonstration | remplacer la base | **angle mort assumé** (restauration complète, données et propriété restaurées ensemble) ; test 26 |
| SQL direct, `reset_demo` (`FOREIGN_KEY_CHECKS=0`) | tout | hors de l'application, angle mort de tout le journal |
| `vat_returns.settlement_entry_id` écrit ailleurs | lien vers une écriture étrangère | **résolu** : deux seules fonctions (AC-15), inventaire du doc-comment ; tva4b-4 écrit `payment_entry_id`, jamais `settlement_entry_id` |
| `vat_return_settlement_cancellations` réécrite ou vidée | perdre la trace d'une annulation | **résolu** : insertion seule (AC-15), clés étrangères `RESTRICT` ; restauration : angle mort assumé ci-dessus |

### Garde-fous de conception

- **Kesh propose, l'utilisateur confirme** : le `GET` ne crée rien ; le `POST` exige un geste ; `fingerprint` (C-1-9)
  garantit que ce qui est passé est ce qui a été vu.
- **Un seul moteur de gels** : aucun refus de gel n'est réécrit ; le calcul de la date proposée (AC-9) **prédit**, le
  socle **tranche**.
- **Générique** : aucun code ni numéro de chiffre du jeu suisse ; toutes périodicités (la période vient de
  l'instantané), convenu et reçu (les rôles différés ne sont jamais comptés), trois genres de dépôt.
- **Batch** : aucune route de lot neuve ; le refus d'AC-20 dans les lots existants suit le *Pattern batch*
  (`failed[]`, code `OWNED_BY_VAT_RETURN`, identifiant métier = l'écriture).
- **Messages** : codes stables, message traduit côté serveur ; jamais d'interpolation dans `error_code`.

### Fichiers touchés (modules)

`crates/kesh-db` (migration, squash, `sha384`, `backup.rs`, `entities/vat_return.rs`, `repositories/vat_returns.rs`,
`journal_entries.rs`, `line_attributes.rs`, `vat_recoding.rs`, `letterings/open_items.rs`,
`company_invoice_settings.rs`, `errors.rs`, tests) ; `crates/kesh-core` (`accounting/vat_settlement.rs`, `mod.rs`) ;
`crates/kesh-api` (`exports/global.rs`, `exports/csv_tables.rs`, `pre_upgrade_backup/tests.rs`,
`mcp/outils/postes_ouverts.rs`, `routes/vat_returns.rs`, `services/decompte_ecriture.rs`, `services/depots_tva.rs`, `errors.rs`,
`lib.rs`, `audit_labels.rs`, tests) ; `crates/kesh-i18n` (quatre catalogues) ; `docs/` (`migrations-idempotence-audit.md`,
`api-external.md`, manuel FR : `rapports-comptables.tex`, `administration/securite.tex`). **Cinq modules de code** (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, docs) : à la
limite de la règle de splitting préventif (plus de cinq), non au-delà ; aucun frontend (tva4b-6). La story est
découpée au kickoff ; elle ne se découpe pas davantage. **Si la validation la juge trop large**, découpage proposé
(non appliqué) : tva4b-1a (migration, kesh-core, propriété et AC-19 à AC-22) / tva4b-1b (routes, audit, API,
manuel). *Jugé à la validation P1 : le signal est levé* — 23 critères, 29 tests, 14 mutations, six zones de code
(`kesh-core`, `kesh-db`, `kesh-api` — routes, exports, MCP —, `kesh-i18n`, docs) ; découpage recommandé tel qu'écrit,
avec une précision : les tests de bout en bout des gels (AC-21) et l'inventaire (AC-22) passent par les routes, ils
vont à tva4b-1b ; tva4b-1a livre migration, sauvegarde et exports (AC-1 à AC-4), calcul pur (AC-5 à AC-10),
propriété et recodage (AC-19, AC-20) — `kesh-db`, `kesh-core` et les exports —, tva4b-1b les routes, l'audit, les
gels, l'API et le manuel. À l'orchestrateur d'accorder ou non (le fichier d'epic interdit de redécouper sans son
accord).

### Captures d'écran

Aucun contrôle visible n'est ajouté ou modifié par cette story (aucun fichier `frontend/`) : pas de captures. Le
motif `OWNED_BY_VAT_RETURN` atteint les écrans existants du journal sans libellé propre jusqu'à tva4b-6 (le repli
générique de `blocker-messages.ts`) : les deux stories sortent dans la même release, l'epic n'entre dans `main` que
terminé.

### Références

- Conception § 6.3, § 3.2, § 4, § 7.2 ; fichier d'epic (noms partagés) ; registre de l'epic C-0-2 à C-0-9.
- `crates/kesh-core/src/accounting/vat_form.rs:150-200, 505-552, 940-1130, 1660-1817` ;
  `vat_returns.rs:425-830` ; `vat_annual.rs:595-800` ; `freezes.rs:161-246, 411-546, 574`.
- `crates/kesh-db/src/repositories/journal_entries.rs:442-760, 1869-1930, 3515-3990, 4003-4100, 4637-4770` ;
  `vat_returns.rs:1-260, 433-503` ; `line_attributes.rs:20-60, 275, 560-600` ; `vat_recoding.rs:1-60, 354-470` ;
  `company_invoice_settings.rs:1999-2110` ; `backup.rs:144-315, 1239-1310` ; `letterings/open_items.rs:306-318` ;
  `errors.rs:513-600`.
- `crates/kesh-api/src/routes/vat_returns.rs:1-330, 513-728` ; `services/depots_tva.rs:60-135, 725-770, 1015-1066` ;
  `routes/fx_revaluation.rs:182-250` ; `errors.rs:3396-3450` ; `lib.rs:590, 770-784, 1506-1526` ;
  `audit_labels.rs:255-270` ; `tests/audit_route_registry.rs:486-531, 559-571, 1390-1410` ;
  `tests/dates_recues_garde.rs` ; `dates_recues.rs:43-70`.
- `crates/kesh-db/tests/journal_entries_modification.rs:40-155` ; `crates/kesh-api/tests/exports_global_e2e.rs:1230-1254`.
- `docs/migrations-idempotence-audit.md:17, 125-150` ; `docs/api-external.md:247, 2639-2830, 2861, 2972-2973, 3030-3084` ;
  `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:521-700` ; `docs/manual/fr/chapitres/administration/securite.tex:107, 113` ;
  `crates/kesh-api/src/routes/vat.rs:54, 150-152` ; `extractors.rs:1-60`.

## Dépendances (à recontrôler à la validation et à T0)

- **Epic 84** (fait foi, développé jusqu'à 84-5) : `vat_returns`, `vat_return_lines`, instantané et `lignes_de`
  (84-1) ; ordre des verrous C-0-8 / C-0-13 et `verrouiller_rangs_2_a_4` ; statuts et transitions ; `revision` ;
  concordance annuelle et ses lignes-delta (84-5) ; `VAT_RETURN_NOT_FOUND` (C-0-10). **Attendu de 84-6a/84-7** :
  rien ne touche `settlement_entry_id` ni `DocumentKind` ; si 84-7 change `document_owners` ou la liste des
  absences admises, T0 reprend la fusion.
- **Epic 88** (`edit_permission`, `writer_refusal`, `gels_from_facts`) : inchangé ; 88-2 `Gel::VatPeriodFiled`
  laisse les montants d'une écriture sans ligne codée.
- **Epic 83** : `effet_sur_les_totaux` reste la seule table chiffre → total ; si 83-6 la déplace, l'appel suit.
- **tva4b-2** : (a) reconnaît l'écriture de décompte par `settlement_entry_id` (lien vivant), l'exclut du mouvement de
  sa période dans la concordance et liste celle d'une autre période ; (b) **sa Q-2-1 (trace des annulées), tranchée par
  le registre C-0-11** : cette story crée et écrit `vat_return_settlement_cancellations` (AC-1, AC-13, AC-15), sans
  fonction de lecture (tva4b-2 la lit par sa propre requête, sa C-2-8 ; C-1-18) ; l'annulation est datée de l'écriture d'origine (`OriginDate`), si bien
  que l'écriture annulée et sa contre-passation tombent le même jour, dans la même période ; (c) la colonne
  `payment_entry_id` et la table d'historique sont aux absences admises et à la sauvegarde (AC-3).
- **84-6a** (`ready-for-dev`, développée **avant** cette story) : **définit** `409 VAT_RETURN_NOT_FILED` (C-6a-3 :
  variante d'`AppError` et clé i18n, pour un **brouillon**, `details { status: "draft" }`). Cette story la réemploie
  sans la redéfinir, en l'**élargissant** à `reopened` et `superseded` jamais comptabilisés (`details { status }`
  porte la valeur réelle) : le message traduit ne doit donc pas dire « brouillon » (« Ce décompte n'est pas déposé en
  l'état : seul un décompte déposé se comptabilise. ») — T0 relit la clé posée par 84-6a et, si son texte dit
  « brouillon », le corrige dans les quatre locales (même clé, aucune seconde). Si 84-6a n'est pas fusionnée à T0,
  cette story pose la variante et la clé, et 84-6a les réemploie.
- **tva4b-3** : écrit `rf_reference` et `amount_due`, jamais `settlement_entry_id` ; réemploie la même définition de
  `409 VAT_RETURN_NOT_FILED` ; incrémente `version` comme ici.
- **tva4b-4** : écrit `payment_entry_id` (posé à l'acceptation, retiré à l'annulation du rapprochement) — le refus
  `VAT_SETTLEMENT_PAID` d'AC-13 et `clear_settlement_in_tx` le lisent ; l'écriture de paiement reste possédée par sa
  transaction bancaire (motif existant) ; elle passe en débit ou crédit du compte de décompte, lu par le même rôle. Repris par tva4b-4 (sa validation P2, D-1.1) : l'index de `payment_entry_id` y est le composé `idx_vat_returns_payment_entry (payment_entry_id, company_id)` de C-1-16.
- **tva4b-5** : consomme `GET`/`POST`/`DELETE …/settlement` à la forme d'AC-11 à AC-13 : `state` `proposed` |
  `settled`, refus `409` pour la méthode non servie et le brouillon ; `version` incrémentée aux deux gestes ;
  `fingerprint` renvoyé au `POST` ; annulation **sans motif** (sa C-5-10 : choix par défaut) ; complète la
  sous-section du manuel et retire la mention « par l'API ».
- **tva4b-6** : affiche `OWNED_BY_VAT_RETURN` (union `ReversalBlocker`, `blocker-messages.ts`,
  `OWNERSHIP_BLOCKERS`, `form-helpers.ts`) ; **à ajouter à sa liste** : le type `DocumentType` des postes ouverts
  (`frontend/src/lib/features/open-items/open-items.types.ts:12-17`) reçoit `'vatReturn'`, et `documentHref` /
  le libellé des postes ouverts (`open-items.ts:118-135`, `open-items-labels.ts:115,165`) un bras (lien vers
  `/vat?returnId=…`), car le serveur sert `document.type = "vatReturn"` pour une ligne du compte de décompte.
- **Epic 86** : remplace le bras `NetTaxRate | FlatRate` de `vat_settlement::cible` (AC-7) par
  `cible_forfaitaire(entree, compte_de_contrepartie)`, ajoute `counterAccountId` au corps du `POST`, lève
  `VAT_SETTLEMENT_METHOD_NOT_SERVED`.
- **Epic 87** : les acomptes payés au débit du compte de décompte s'imputent d'eux-mêmes ; aucune déduction des
  acomptes dans l'écriture de décompte (elle porte l'impôt déclaré, non le reste à payer).

## Choix autonomes et questions produit

### Choix (sans effet sur le comportement décrit par la conception)

- **C-1-1** — Le mouvement par compte se lit par `effet_sur_les_totaux` appliqué aux contributions d'impôt de
  l'instantané, non par `line_amount`. Motif : une seule table chiffre → total ; invariant `Σ = payable` prouvable.
  Alternative : `−line_amount` des lignes `tax` dédupliquées par `journal_entry_line_id` (même résultat aujourd'hui,
  deux règles à tenir). Réversible.
- **C-1-2** — Une ligne `tax` sur un compte sans rôle de TVA est soldée sur ce compte, avec avertissement. Motif :
  le solde du compte de décompte reste le montant déclaré ; signaler, jamais bloquer. Alternative : l'exclure (solde
  faux) ou refuser (blocage sans certitude).
- **C-1-3** — « Déjà passé » se lit sur les **écritures** des autres versions encore comptabilisées, tous comptes
  confondus (arrondi et décompte compris), non sur leurs instantanés. Motif : l'écriture est la vérité du grand livre
  ; un compte d'arrondi ou de décompte changé se corrige de lui-même. Alternative : recalcul depuis les instantanés
  (faux si un compte a changé).
- **C-1-4** — Cible = `T[s] += −(Σ m + arrondi)` (la contrepartie suit les lignes, additionnée à `m[s]`, AC-6) plutôt que `−payable_rounded`.
  Motif : l'écriture reste équilibrée même si une concordance diverge ; l'écart est averti.
- **C-1-5** — Date proposée calculée en kesh-core depuis des contraintes lues (verrou, exercices, bornes de gel des
  comptes de l'écriture) et contrôlée par un test qui passe par le moteur réel. Motif : prédire sans réécrire les gels.
- **C-1-6** — Comptes lus en partagé sous le `POST`, jamais `FOR UPDATE` ; requête de `lock_usable_role_account`
  factorisée. Motif : l'ordre C-0-13 ne range pas les comptes en exclusif ; `create_in_tx` les lit en partagé.
- **C-1-7** — Libellé de l'écriture en français fixe, comme les flux automatiques existants. Alternative : langue de
  l'installation (aucun flux automatique ne le fait aujourd'hui).
- **C-1-8** — `blocks_manual_lettering = false` pour le décompte. Motif : lettrer la ligne du compte de décompte avec
  son paiement est légitime et ne change aucun montant ; à `true`, le compte de décompte ne se lettrerait jamais.
  Réversible si tva4b-4 lettre d'office.
- **C-1-9** — `fingerprint` facultatif au `POST` (écart motivé au corps du fichier d'epic, qui reste valide) : la
  proposition peut changer entre l'aperçu et la confirmation sans que la `version` du décompte change (annulation de
  la version précédente). L'écran l'envoie ; un client d'API qui l'omet accepte le recalcul sous verrou.
- **C-1-10** — Réaffectation de projet permise sur l'écriture de décompte (comme sur toute écriture de pièce).
- **C-1-11** — Annulation sans motif (C-0-5 : geste existant de contre-passation, qui n'en demande pas).
- **C-1-12** — *(Remplacé par C-0-11 du registre, 2026-12-10.)* La table `vat_return_settlement_cancellations` est
  créée par cette migration ; détails retenus ici : `UNIQUE` sur les deux écritures, insertion seule, lecture pour
  tva4b-2, instant lu sur l'horloge de l'application.
- **C-1-13** — Codes neufs ajoutés aux noms partagés, chacun motivé : `VAT_SETTLEMENT_LATER_VERSION_SETTLED`
  (annulation hors de l'ordre), `VAT_SETTLEMENT_NOTHING_TO_POST`, `VAT_SETTLEMENT_PROPOSAL_CHANGED`,
  `VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING`, `VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID`, `VAT_SETTLEMENT_DATE_UNAVAILABLE`.
- **C-1-14** — Réponses `200` (non `201`/`204`) au `POST` et au `DELETE`, avec le détail du décompte : l'écran lit la
  `version` nouvelle sans relecture (patron de `POST /vat-returns/{id}/file`).
- **C-1-15** — `UNIQUE (settlement_entry_id)` ajouté à la migration, et la table d'historique exportée au CSV global
  comme celles de 84-1. Motif : tva4b-2 (D-1.1) traite « jamais deux décomptes sur la même écriture » comme un invariant
  que rien, sinon, ne garantit en base ; l'export suit la conservation (art. 70 LTVA) des tables de 84-1. Alternative :
  invariant applicatif seul (`mark_settled_in_tx`) ; table hors export (`TABLES_HORS_EXPORT`, motif écrit). Réversible
  avant la fusion (P8).
- **C-1-16** — L'index de `payment_entry_id` est composé `(payment_entry_id, company_id)`, sous son nom
  `idx_vat_returns_payment_entry` (validation P2). Motif : `payment_entry_id` en tête sert la clé étrangère (un index
  `(company_id, payment_entry_id)`, souhaité par tva4b-4 D-1.1, ne la servirait pas et ferait créer un second index
  implicite) ; `company_id` ensuite couvre les deux égalités de la lecture verrouillante de tva4b-4 (T-32), si bien que
  l'optimiseur ne lui préfère pas un index de société, même sur une petite table. Alternative : index simple
  `(payment_entry_id)`, suffisant en sélectivité mais laissant le plan à l'estimation. Réversible avant la fusion (P8).

- **C-1-17** — Les refus de forme des trois routes sont uniformément `400 VALIDATION_ERROR` (JSON) : corps par
  `impl_validation_extractor!` (règle de `extractors.rs:1-12`, celle de toutes les routes de dépôt voisines), `?date=` et
  autres paramètres du `GET` par `routes::vat::requete` (`routes/vat.rs:54`, patron de `GET /vat-rates`). Motif : une
  date hors plage rendait « 422 texte au corps, 400 texte au `?date=` » dans les validations P2 et P3, ce qui supposait un
  `Json<T>` natif ; or l'extracteur du dépôt convertit déjà tout rejet de corps (la `date_opt` en fait partie) en
  `400 VALIDATION_ERROR`, et la fiche n'a aucun refus antérieur à préserver. Alternative : `Json<T>` et `Query<T>` natifs
  (classe C de `dates_recues.rs:7-9` : `422` texte au corps, `400` texte à la requête), refus en texte hors du contrat
  JSON des autres routes. Réversible avant la fusion.
- **C-1-18** — *(Validation P5, reprises croisées.)* (a) Aucune fonction `list_settlement_cancellations` : son seul
  consommateur prévu, tva4b-2, lit la table par sa propre requête bornée (sa C-2-8) ; une lecture sans appelant serait du
  code mort. Alternative : la garder pour un usage futur (non retenue : rien ne l'exerce). (b) Cette story écrit au
  manuel et à `docs/api-external.md` ce que ses routes rendent faux ou ajoutent : codes au § 10, phrases
  `rapports-comptables.tex:677`, `:697` et `api-external.md:2861`, `:2972-2973`, puce `securite.tex:113` ; tva4b-7 n'en
  est que le filet (ses C-7-10 à C-7-12). Alternative : tout laisser à tva4b-7 (documentation fausse entre deux
  fusions). Réversible.

*Choix du développement (2026-12-11), à reporter au registre par union :*

- **C-1-19** — `payment_entry_id` placée `AFTER settlement_entry_id` (AC-3 laissait le choix) ; la liste des colonnes
  de l'export (`exports_global_e2e.rs`) et le CSV suivent cet ordre. Réversible avant la fusion (P8).
- **C-1-20** — Les refus d'état (déjà comptabilisé, non déposé, méthode, payé, version plus récente) se rendent par
  la route, sous les verrous, sur la ligne verrouillée ; `mark_settled_in_tx` et `clear_settlement_in_tx` sont des
  `UPDATE` gardés qui rendent `OptimisticLockConflict` si leur garde ne tient plus (défense, « refus typé » d'AC-15).
  Alternative : de nouvelles variantes de `RefusDecompte` (liste de l'Epic 84, démêlée ailleurs). Réversible.
- **C-1-21** — Une seule variante `AppError::VatSettlementRefused`, portant `RefusComptabilisation` (statut, code,
  message, `details` : une table) ; le statut y est un `u16` (la couche de services ne nomme pas Axum, garde AC10
  (vi) de `services_motif.rs`), converti dans `errors.rs`. Les `blockers[]` du `GET` sont tirés de la même table.
- **C-1-22** — Raison du compte d'arrondi : `mirror` jugé avant `not_postable` (un compte miroir n'est jamais
  imputable ; sans cet ordre, `mirror` ne se rendrait jamais). Ordre : `unknown`, `archived`, `mirror`,
  `not_postable`, `foreign_currency`, `vat_role` (rôle `is_vat_account`), `settlement_role`, `in_movement`.
- **C-1-23** — La date proposée évite aussi un exercice **postérieur** clos (le socle refuse la création sous
  `LaterFiscalYearClosed`) : motif `FISCAL_YEAR_CLOSED`, date au-delà du dernier exercice clos, `None` s'il n'y a
  plus d'exercice.
- **C-1-24** — `VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED` est émis pour un rectificatif dont la version remplacée n'est
  pas comptabilisée **et** dont aucune autre version de la période n'est déduite (r3 sur r1 comptabilisée et r2 non :
  pas d'avertissement, le delta r3 − r1 est juste). `params { returnId, revision }`.
- **C-1-25** — Le `GET` lit le décompte sur le pool, puis les faits de la proposition dans une transaction de lecture
  (un seul instantané) : `find_by_id` générique sur `&mut *tx` rendait le futur du handler non `Send`.
- **C-1-26** — Le texte de `error-vat-return-not-filed` (84-6a, quatre locales) est généralisé : « Ce décompte n'est
  pas déposé en l'état : joindre une pièce ou comptabiliser ne se fait que sur un décompte déposé. » (même clé).
  *(Annoté le 2026-12-12 : périmé — la revue de tva4b-1 (L4) a séparé les messages de la pièce et de la
  comptabilisation, puis C-0-20 de l'epic TVA-4b, à l'intégration de tva4b-3, a donné un message par route ;
  ce texte n'existe plus.)*
- **C-1-27** — Les tests 13 (recodage refusé, page du recodage) passent par HTTP, dans
  `vat_return_settlement_e2e.rs` (`ecriture_en_lecture_seule`), non dans `kesh-db` : le montage des codes TVA et de
  l'année y existe ; le test 26 (aller-retour) et le test de la sauvegarde antérieure sont dans
  `admin_full_import_e2e.rs`, où vivent les outils de l'export et de l'import.

### Questions produit (tranchées comme le dirait la conception ; le développement suit la proposition)

- **Q-1-1** — Une version `reopened` ou `superseded` jamais comptabilisée ne se comptabilise pas (`409
  VAT_RETURN_NOT_FILED`) : on comptabilise la version qui fait foi, le rectificatif portant le delta. Annulation
  permise quel que soit le statut, en commençant par la plus récente.
- **Q-1-2** — Rectificatif après une concordance annuelle comptabilisée : le delta ne retranche pas ce que la
  concordance a déclaré pour la période ; avertissement avec le montant déclaré (`declaredDelta`, défini en AC-8). À confirmer avec
  l'AFC, comme l'entrée 18 des issues à ouvrir de l'Epic 84.
- **Q-1-3** — Un décompte dont le delta est nul (rectificatif qui ne change que des bases) n'a rien à passer : il
  reste « non comptabilisé » avec `nothingToPost: true`, sans écriture vide.
- **Q-1-4** — Date proposée déplacée au premier jour libre quand la fin de période est verrouillée ou dans un
  exercice clos, avec avertissement ; l'utilisateur peut en choisir une autre (C-0-8).
- **Q-1-5** — L'écriture de décompte porte l'impôt déclaré, pas le reste à payer après acomptes (Epic 87) ; les
  acomptes vivent sur le même compte de décompte.

## Notes de version

- **Ajouté** — *Comptabiliser un décompte de TVA déposé* : Kesh propose l'écriture de décompte (TVA due et impôt
  préalable déclarés passés au compte de décompte, écart d'arrondi aux 5 centimes sur un compte choisi, datée de la fin
  de la période), et, pour un rectificatif ou une concordance annuelle, le seul delta ; l'utilisateur confirme, et
  peut annuler par contre-passation. Routes `GET`, `POST`, `DELETE /api/v1/vat-returns/{id}/settlement`. TDFN et taux
  forfaitaire : pas encore servis (refus nommé).
- **Modifié** — L'écriture de décompte appartient à son décompte : sa modification, sa suppression, sa
  contre-passation directe et la pose d'un code TVA sont refusées (`409 OWNED_BY_VAT_RETURN`), comme pour une
  écriture de facture. `GET /vat-returns/{id}` sert `paymentEntryId`. Valeurs neuves de listes fermées (additives) :
  `OWNED_BY_VAT_RETURN` aux motifs de blocage, `vatReturn` au type de pièce des postes ouverts et à la `nature` de
  l'outil MCP `kesh_postes_ouverts`.
- ⚠️ **Migration** `20261215000001_vat_return_payment` (une colonne et une table d'historique, non breaking) : sauvegarde complète avant la mise
  à jour ; la version précédente ne démarre pas sur une base migrée.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

- **Ce qui est livré** : migration `20261215000001_vat_return_payment.sql` (colonne, clé, index composé, `UNIQUE
  (settlement_entry_id)`, table d'historique) et ses registres ; module pur `kesh-core::accounting::vat_settlement`
  (mouvement, cible, delta, date proposée, libellé, lignes) ; `DocumentKind::VatReturn`,
  `ReversalBlocker::OwnedByVatReturn`, `ReversalAuthority::VatReturn` ; écritures et lectures de `vat_returns`
  (`lock_for_settlement_in_tx`, `mark_settled_in_tx`, `clear_settlement_in_tx`, `insert_settlement_cancellation_in_tx`,
  `settled_postings_on`, `settlement_accounts_on`, `settlement_date_constraints_on`, `settled_annual_of_year_on`,
  `list_all_settlement_cancellations_by_company`) ; `usable_role_account` / `usable_settlement_account` publiques
  (`AccountLock`) ; règle d'AC-20 et filtre du recodage ; service `decompte_ecriture` et les trois routes ; sauvegarde,
  exports, i18n (quatre locales), `docs/api-external.md`, manuel FR (`.tex` seulement).
- **Tests écrits** (périmètre : de `7a71657b6` à la tête) : 32 tests `kesh-core` (`vat_settlement_tests.rs`), 9
  `kesh-db` (`tests/vat_return_settlement.rs`), 14 de bout en bout (`tests/vat_return_settlement_e2e.rs`), 2
  unitaires du service, 2 dans `admin_full_import_e2e.rs` (sauvegarde antérieure, aller-retour) ; gardes recomptées.
- **Rouge d'abord** : `kesh-core` rouge à la compilation (67 erreurs, journal `e84b1/core-rouge.log`) avant le
  module ; pour `kesh-db` et `kesh-api`, les tests ont été écrits avant les routes mais compilés avec le code : leur
  rouge est prouvé par les mutations (ci-dessous) et par les gardes rendues rouges puis vertes (gate `complet1`).
- **Mutations jouées** (chacune rouge, journaux `e84b1/mut-*.log`) : M1 → `roles_differes_jamais_comptes` ; M2 →
  `effectif_vente_et_achat`, `invariant_somme_egale_payable`, `ligne_etrangere_absente` ; M14 →
  `compte_de_decompte_dans_le_mouvement` ; M6 (bloc `vat_returns` de `document_owners` neutralisé) → trois tests
  `kesh-db` (11, 12) et `ecriture_en_lecture_seule` ; M7 (règle d'AC-20 neutralisée) → `ecriture_en_lecture_seule`
  (test 13) ; M8 (`Today` au lieu d'`OriginDate`) → `annulation`, `gels` ; M9 (contrôle de la version plus récente
  retiré) → `rectificatif_delta` ; M3 (aucune déduction) → `rectificatif_delta` ; M12 (historique non inséré) →
  `annulation`. **Non jouées** : M4 (sans objet par construction : une version annulée porte `settlement_entry_id`
  à `NULL`, `settled_postings_on` ne lit que ce lien — le test 15 le constate) ; M5 (couverte par
  `arrondi_cinq_centimes`, non exécutée en mutation) ; M10 (entrelacement des rangs 3 et 4 : seul le test de
  l'attente de la sentinelle est écrit) ; M11 (le bras `NetTaxRate | FlatRate` est couvert par `methode_non_servie`
  du cœur et de bout en bout, non muté) ; M13 (retirer l'`UNIQUE` exige de régénérer le squash : non jouée ;
  `settlement_entry_unique` prouve la contrainte).
- **Limites de la preuve** : le `409 VAT_SETTLEMENT_PROPOSAL_CHANGED` sur une date proposée qui change entre le calcul
  sur le pool et les verrous n'est pas exercé de bout en bout (aucune injection entre les deux) ; sa décision est
  la fonction pure `controle_de_date`, testée (`controle_de_date_sous_verrou`). L'empreinte périmée, elle, l'est.
- **Rectifié à la revue de code P1 (2026-12-11)** : le relevé ci-dessus taisait trois tests prescrits manquants ou
  muets — le test de lot du test 13 (`recodage_lot_refus_par_element`, absent), la page du recodage du test 13
  (assertion négative seule, sans témoin), la raison `in_movement` du test 18 (non exercée) ; et M5 « couverte » n'avait
  pas été jouée. Écrits ou joués à la revue de code P1 (voir le Change Log).
- **Gates réellement exécutés** (place 1, `kesh-mariadb-dev2`, cible `kesh-targets/e84b`) :
  `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`clippy3`, arbre de
  `78f8db3d5`) ; nextest complète `complet1` : 8880 exécutés, 8863 passés, 17 échecs (gardes à recompter, montages de
  bases anciennes, trois tests de la story), 28 ignorés ; après correction, `complet2` : **8880 exécutés, 8880 passés,
  28 ignorés** (arbre de `78f8db3d5`, dernier commit de code Rust) ; `kesh-core` ciblé : 32/32 ; gate frontend
  `front1` : `check`, `lint-i18n-ownership`, `build` verts, `test:unit` 1 fichier rouge (garde des codes `VAT_*` du
  § 10, `vat-refusals.test.ts`, 2 tests), corrigée (`1a434624f`) ; gate frontend `final` (arbre de `1a434624f`) : `check`, `lint-i18n-ownership`, `test:unit` (507 fichiers,
  8925 tests passés), `build` verts. E2E
  Playwright non lancé : aucun écran ni spec ne change (consigne du prompt).

### File List

- `crates/kesh-db/migrations/20261215000001_vat_return_payment.sql` (neuf), `crates/kesh-db/migrations.sha384`,
  `crates/kesh-db/test-schema/0001_schema_squash.sql`, `docs/migrations-idempotence-audit.md`
- `crates/kesh-core/src/accounting/vat_settlement.rs` (neuf), `vat_settlement_tests.rs` (neuf), `mod.rs`
- `crates/kesh-db/src/backup.rs`, `entities/vat_return.rs`, `errors.rs`, `repositories/company_invoice_settings.rs`,
  `repositories/journal_entries.rs`, `repositories/letterings/open_items.rs`, `repositories/line_attributes.rs`,
  `repositories/vat_recoding.rs`, `repositories/vat_returns.rs`
- `crates/kesh-db/tests/vat_return_settlement.rs` (neuf), `common/mod.rs`, `document_owners.rs`,
  `journal_entries_modification.rs`, `lexique_sondes.rs`, `migrations_fresh_install.rs`, `migrations_upgrade_path.rs`
- `crates/kesh-api/src/services/decompte_ecriture.rs` (neuf), `services/mod.rs`, `services/depots_tva.rs`,
  `routes/vat_returns.rs`, `lib.rs`, `errors.rs`, `audit_labels.rs`, `exports/global.rs`, `exports/csv_tables.rs`,
  `mcp/outils/postes_ouverts.rs`, `pre_upgrade_backup/tests.rs`
- `crates/kesh-api/tests/vat_return_settlement_e2e.rs` (neuf), `admin_full_export_e2e.rs`, `admin_full_import_e2e.rs`,
  `audit_route_registry.rs`, `dates_recues_garde.rs`, `exports_global_e2e.rs`, `onboarding_audit_e2e.rs`,
  `services_motif.rs`, `vat_returns_ecritures_closes.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  `docs/manual/fr/chapitres/administration/securite.tex`

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — Contrat de l'epic mis à jour (registre C-0-11, C-0-12 ; `16afff026`) : migration renommée
  `20261215000001_vat_return_payment.sql` ; table `vat_return_settlement_cancellations` ajoutée (AC-1, AC-3, AC-4,
  AC-13, AC-15, tests 14, 21, mutation M12, inventaire, dépendance tva4b-2, C-1-12).
- 2026-12-10 — **Validation P1** — passe complète (P1), modèle B : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 7 LOW avant remédiation
  (tous remédiés, hors le découpage, proposé non appliqué). MEDIUM : (1) sites de la sauvegarde et des exports d'une
  table neuve non inventoriés (`exports/global.rs`, `csv_tables.rs`, `pre_upgrade_backup/tests.rs`, tests de
  schéma et d'aller-retour) — AC-3 ; (2) `match` exhaustif MCP `postes_ouverts.rs:78-86` et énumérations de
  `api-external.md` omis — AC-18, AC-19 ; (3) date de l'écriture et verrou de l'exercice : ni la date du `POST` non reçue
  ni celle du `DELETE` n'avaient de règle avant les verrous — AC-14 ; (4) ordre des refus impossible
  (`NOTHING_TO_POST` avant `ROUNDING_ACCOUNT_MISSING`, alors que le delta exige le compte d'arrondi) et
  `NOT_FILED` avant `ALREADY_SETTLED` — AC-12 ; (5) `VAT_RETURN_NOT_FILED` : définie par 84-6a (brouillon seulement),
  que la fiche attribuait à tva4b-3 — Dépendances, T6 ; (6) aucune contrainte `UNIQUE (settlement_entry_id)`, que
  tva4b-2 tient pour un invariant — AC-1, C-1-15 ; (7) `declaredDelta` de `VAT_SETTLEMENT_AFTER_ANNUAL` sans
  définition — AC-8 ; (8) `lines[].kind = previous`, `reason` du compte d'arrondi, codes de `blockers` et
  `warnings` non définis — AC-11, AC-12 ; (9) aide « compte de décompte utilisable » sans nom ni visibilité
  alors que tva4b-4 (D-1.3) l'appelle — Dev Notes. LOW : `T[s]` affecté et non additionné (AC-6, M14) ;
  compteurs d'audit incomplets (total 195, `securite.tex:107`, AC-16) ; nombre de migrations en toutes lettres
  (AC-2 f) ; site du recodage `selectionner` partagé par l'appariement (AC-20) ; `sha256_hex` cité `:568` pour `:562` ;
  `date` de la requête du `GET` à `date_opt` (AC-11) ; entrée M12 hors rang. Origine : fiche d'origine pour tous ;
  l'intégration de C-0-11 (table d'historique) a ajouté ses propres sites à (1), non un recyclage. Tests 5 bis, 27, 28 et
  mutations M13, M14 ajoutés ; signal de splitting jugé levé, découpage 1a/1b précisé, non appliqué. Statut laissé
  `drafted` (MEDIUM restants à relire en P2).
- 2026-12-10 — **Validation P2** — passe ciblée (P2), modèle A, sur la remédiation de la P1 (`51d9e3a99`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 5 LOW avant remédiation, tous remédiés. MEDIUM : (1) date inconnue avant les verrous — date
  proposée introuvable sur le pool au `POST`, décompte non comptabilisé au `DELETE` : `lock_for_settlement_in_tx`
  exigeait une date pour le rang 3 ; désormais `date: Option<NaiveDate>`, rang 3 sauté sans date (refus certain :
  `DATE_UNAVAILABLE` ou `PROPOSAL_CHANGED` au `POST`, `NOT_SETTLED` ou `OPTIMISTIC_LOCK_CONFLICT` au `DELETE`), test 18
  complété — AC-14 (fiche d'origine, rendue visible par la règle de la P1) ; (2) SQL de retour de l'en-tête :
  `DROP INDEX uq_vat_returns_settlement_entry` peut échouer (1553) si l'index implicite de
  `fk_vat_returns_settlement_entry` a été retiré à la création de l'`UNIQUE`, et l'en-tête est figé dès la première
  application (P8) ; jeu T0 dans les deux sens, `SHOW CREATE TABLE` comparé, forme de repli écrite — AC-1 (né de la
  remédiation P1 M6 : recyclage). LOW : inventaire d'AC-3 (lignes décalées de `global.rs` et `csv_tables.rs`,
  `exports_global_e2e.rs:1110-1125` et le 52 → 53 d'`admin_full_export_e2e.rs` ajoutés, sites relevés sans objet
  nommés) ; troisième compteur du registre d'audit `tout.len()` `:1954` omis et total à `:1472-1474` (AC-16) ; copies
  restantes `lire_page` (T4) et `T[s] =` (C-1-4) ; refus d'une date hors plage par `date_opt` en `422`/`400` texte
  (AC-12) ; index de `payment_entry_id` tranché composé `(payment_entry_id, company_id)` (C-1-16). Remédiations P1
  relues justes au code : inventaire `DocumentKind` (seul `postes_ouverts.rs:78-86` hors `kesh-db`), ordre des refus,
  `VAT_RETURN_NOT_FILED` (84-6a, AC-4 et C-6a-3), `UNIQUE` sur une colonne qu'aucun code n'écrit, `declaredDelta`
  (`vat_return_lines.entry_date` existe), listes fermées (six avertissements = six clés de T6), `usable_role_account`
  (`singleton_role` n'existe que pour un compte actif, `account.rs:183`). Signal de découpage (registre C-0-14) :
  sévérité MEDIUM → MEDIUM (9 → 2), dont un recyclage — signalé à l'orchestrateur, découpage non appliqué. Statut
  laissé `drafted`.
- 2026-12-10 — **Validation P3** — passe ciblée (P3), modèle C, sur la remédiation de la P2 (`9f3c2524e`) : 0 CRITICAL,
  0 HIGH, 2 MEDIUM, 4 LOW avant remédiation, tous remédiés. MEDIUM, tous deux recyclés de la P2 : (1) C-1-16 changeait
  l'index de `payment_entry_id` sans propager la description de tva4b-4 (D-1.1 et T-32 : index « à une colonne »,
  composé `(company_id, payment_entry_id)` jugé préférable) — la dépendance tva4b-4 le signale ici (Dépendances), la
  fiche tva4b-4 reste à reprendre par son propriétaire, non éditée par cette passe ; (2) AC-12 rangeait une date mal
  formée sous « `400 VALIDATION_ERROR` » tout en la disant en `422` texte — phrase refondue (désérialisation du corps,
  `422` texte ; `?date=` du `GET`, `400` texte), test 18 complété. LOW : refus du `?date=` absent d'AC-11 (ajouté) ;
  repli du SQL de retour (AC-1 c) présenté comme acquis alors que son mécanisme n'est pas vérifié (marqué hypothèse à
  confirmer au T0) ; C-1-16 remis dans l'ordre des choix (après C-1-14). Remédiations P2 relues justes au code :
  `verrouiller_rangs_2_a_4` accepte déjà `exercices: Option` (`repositories/vat_returns.rs:159-165`) ; `T[s] +=` solde
  `payable_rounded` avec ou sans `s` dans le mouvement ; `date_opt` (`dates_recues.rs:48`) exige `default`, présent en
  AC-11 et AC-12 ; ancres d'AC-3 et d'AC-16 (`exports/global.rs:126`, `csv_tables.rs:1179`, `audit_route_registry.rs:1405,
  1472, 1954`) ; `selectionner` (`vat_recoding.rs:395`) et `lire_page_appariement` (`:1060`). Signal de découpage (C-0-14) :
  sévérité MEDIUM → MEDIUM (2 → 2), les deux recyclés de la P2 — signalé à l'orchestrateur, découpage non appliqué.
  Statut laissé `drafted` : la passe rend des MEDIUM, remédiés, à relire en P4.
- 2026-12-10 — **Validation P4** — passe ciblée (P4), modèle B, sur la remédiation de la P3 (`a2becb821`) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 3 LOW avant remédiation, tous remédiés. MEDIUM, recyclé de la P3 (et de la P2) : la remédiation « date
  mal formée : `422` texte au corps, `400` texte au `?date=` » (AC-12, AC-11, test 18) supposait un `Json<T>` natif ; or le
  corps des routes de dépôt voisines se reçoit par `impl_validation_extractor!` (`routes/vat_returns.rs:114`,
  `extractors.rs:1-12` : tout rejet du corps, `date_opt` compris, rend `400 VALIDATION_ERROR`) et les paramètres d'un `GET`
  récent par `routes::vat::requete` (`routes/vat.rs:54`) — l'ordre « `403` ; `400` ; date en `422` » était donc
  contradictoire. Tranché C-1-17 : `400 VALIDATION_ERROR` partout ; AC-11, AC-12, AC-13, test 18 alignés. LOW : note des
  Dépendances « à reprendre dans cette fiche » (tva4b-4 a repris l'index composé à sa P2 : réécrite en constat) ; C-1-15
  restée avant C-1-14 (remise dans l'ordre) ; `roundingAccountId` non numérique du `GET` sans refus nommé (ajouté à AC-11).
  Remédiations P3 relues justes au code : `T[s] +=` (le solde de `s` vaut `payable_rounded` grand livre compris), repli
  du SQL de retour marqué hypothèse (le comportement de MariaDB sur l'index implicite est connu, T0 le tranche), C-1-16 (index
  conduit par `payment_entry_id`). Signal de découpage (C-0-14) : MEDIUM → MEDIUM → MEDIUM (2 → 1), recyclage — signalé à
  l'orchestrateur, découpage non appliqué. Statut laissé `drafted` : la passe rend un MEDIUM, remédié, à relire en P5.
- 2026-12-10 — **Validation P5** — passe ciblée (P5), modèle A, sur la remédiation de la P4 (`2936dce00`) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW avant remédiation, tous remédiés. Remédiation P4 relue juste au code : C-1-17 tient — le corps
  par `impl_validation_extractor!` (`extractors.rs:18` ; l'erreur de `date_opt` naît dans serde, `Json` la rend en
  `JsonDataError`, converti en `AppError::Validation`, `:37-42` ; aucun champ de corps `date_opt` sous cette macro au
  dépôt, la mécanique est lue, non constatée : T1 la rend rouge d'abord), la requête par `requete`
  (`routes/vat.rs:54`, `pub(crate)`) ; AC-12, AC-13 et C-1-14 à C-1-17 cohérents ; l'index composé de tva4b-4 relu
  (constat de la note des Dépendances juste). LOW : (1) AC-11 disait le refus des paramètres « par l'extracteur et non
  par le handler », alors que `requete` s'appelle dans le handler (`routes/vat.rs:150-152`) — récrit : rejet capté par
  Axum, converti en première instruction, avant toute lecture (issu de la P4) ; (2) test 18 ne couvrait que la date
  parmi les refus de forme de C-1-17 — complété (`roundingAccountId` non numérique ou répété, corps illisible ou sans
  `version`, jamais `404` ; issu de la P4) ; (3) le message du refus de corps ne porte pas le texte de plage de
  `date_opt` (la macro le remplace, `extractors.rs:37-42`) : AC-12 le dit et fixe la description des champs ; (4) Notes de version muettes sur les valeurs neuves de listes fermées
  (`OWNED_BY_VAT_RETURN`, `vatReturn`) — ajoutées. Reprises croisées appliquées : `list_settlement_cancellations`
  retirée (AC-15, T4, Dépendances tva4b-2 ; C-1-18 a) ; codes au § 10 de `docs/api-external.md` et phrases périmées
  `api-external.md:2861`, `:2972-2973` (AC-18), `rapports-comptables.tex:677`, `:697` (AC-23), puce `securite.tex:113`
  (AC-16) prises par cette story, tva4b-7 restant le filet (C-1-18 b) ; aide `usable_settlement_account(conn, company_id,
  lock)` `pub`, `Option`, déjà conforme. Décisions du 2026-12-10 : aucun taux écrit dans la fiche ; fiche serveur, sans
  formulaire. Valeurs grepées après patch : `list_settlement_cancellations` (seule C-1-18 la nomme), `par l'extracteur`
  (aucune), `2861`, `2972`, `:677`, `:697`, `securite.tex:113` (AC, C-1-18, sources). Statut passé à `ready-for-dev` : la
  passe ne rend aucun finding au-dessus de LOW et ses remédiations ne touchent que la fiche.
- 2026-12-11 — **Développement** (mode non interactif, sur `7a71657b6`, l'Epic 84 complet fusionné). **Étape 0,
  lignes relues au code et écarts** : (a) T0 de la migration joué sur `kesh_e84b1_t0` (dev2, MariaDB 10.11.19,
  créée puis supprimée) : l'`UNIQUE` **remplace** l'index implicite `fk_vat_returns_settlement_entry` ; le SQL de
  retour simple échoue (errno 150) **après** avoir retiré la clé du paiement ; la forme de repli (`ADD INDEX
  fk_vat_returns_settlement_entry` dans le même `ALTER`) passe et rend les mêmes colonnes, clés et index (seul l'ordre
  d'affichage de l'index recréé change) — écrite en tête de la migration ; (b) compteurs de la fiche périmés par la
  fusion de 84-6a/84-7 : routes `LIB_ROUTES` 192 (et non 190), `traced` 183, total 197, `tout.len()` 197 → 194, 185,
  199, 199, `securite.tex:107` « 185 des 194 », « 185 + 4 + 5 = 194 » ; lignes citées décalées
  (`api-external.md:2861` → `:2906-2909`, `:2972-2973` → `:3028-3030`, § 10 `:3215-3240`, `rapports-comptables.tex:677`
  → `:682`, `:697` → `:704`, et `:658` « il ne le comptabilise pas », relevée en plus) — toutes récrites ; (c)
  `VAT_RETURN_NOT_FILED` posée par 84-6a, texte « jamais à un brouillon » : généralisé dans les quatre locales
  (C-1-26) ; (d) `grep -rln "vat_return_documents" crates` : sites en plus de l'inventaire d'AC-3 —
  `tests/vat_returns_ecritures_closes.rs` (inventaire clos des écritures : trois sites et la table d'historique
  ajoutés), `document_storage.rs`, `routes/mod.rs`, `routes/vat_return_documents.rs`, `repositories/mod.rs`,
  `vat_return_documents_*` (sans objet : propres aux pièces) ; `grep -rn "DocumentKind::BankTransaction" crates` :
  `open_items.rs`, `postes_ouverts.rs` (traités) et `tests/document_owners.rs` (table fermée, recomptée) ; (e) aucun
  « 107 » dans `.config/nextest.toml`, `CLAUDE.md`, `kesh-db/README.md`, `test-schema/README.md`,
  `test_schema_guard.rs` (AC-2 f : rien à passer à 108) ; (f) **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to"
  crates/` — `migrations_upgrade_path.rs:155-157` (garde `total == 107` → 108, fenêtre `total - 73` → `- 74`,
  frontière inchangée à 34, historique ajouté), les autres sites résolus par version (`migrations_before(...)`,
  `.position(|m| m.version == …)`) ; (g) **P7** : DDL seul, `every_data_backfill_migration_is_triaged` vert sans
  entrée ; (h) le squash régénéré par `scripts/regen-test-schema.sh` (client MariaDB de la station sans TLS côté
  serveur : enveloppe `--skip-ssl` locale, hors dépôt) — l'en-tête prend les formes de directive normalisées
  (`/*!50503 …*/`), le squash versionné à la tête portait les formes brutes ; (i) les montages de bases anciennes
  (`tests/common/mod.rs`, table `vat_returns` réduite) reçoivent `settlement_entry_id`, que `document_owners` lit
  désormais ; (j) inventaire d'AC-22 refait : `UPDATE`/`DELETE` de `journal_entries`/`journal_entry_lines` hors du
  socle : `project_reassignment.rs` (réaffectation, permis, C-1-10), `letterings.rs` (lettrage, permis, C-1-8),
  `invoices.rs:4698` et `accounts.rs:5138` (nettoyages de tests) ; `reverse_at_next_fiscal_year_start_in_tx` passe
  par `reverse_in_tx_inner` (`journal_entries.rs:4493-4510`) : résolu. **Reprises croisées appliquées** :
  `usable_settlement_account(conn, company_id, lock)` publique, rend `Option` ; aucune `list_settlement_cancellations`
  (la seule lecture de la table est celle de l'export, `list_all_settlement_cancellations_by_company`) ; refus de
  forme `400 VALIDATION_ERROR` (`impl_validation_extractor!`, `routes::vat::requete`) ; codes au § 10 ; routes et
  actions d'audit à `securite.tex`. Choix C-1-19 à C-1-27. Gates et mutations : Dev Agent Record. Statut `review`.
- 2026-12-11 — **Revue de code P1** — passe complète, modèle A : **0 CRITICAL, 1 HIGH, 2 MEDIUM, 5 LOW**. Prémisses
  relues au code avant remédiation. **Corrigés** :
  (H1) le refus d'AC-20 dans un lot faisait échouer le lot entier — `refus_d_element` (`vat_recoding.rs`) rangeait
  `EntryNotModifiable(_)` au bras `false`, `appliquer_lot` rendait alors `Err` ; désormais
  `EntryNotModifiable(Owned { blocker: OwnedByVatReturn, .. })` est un refus d'élément (les autres gardes restent des
  erreurs du lot), `code_d_element` rend le code de la garde (`OWNED_BY_VAT_RETURN`, et non le repli
  `ENTRY_NOT_MODIFIABLE`) pour `FailedRecoding::refus`, `details_d_element` rend `{ documentId, documentNumber }`
  (`document_refusal_details`, source unique du 409 unitaire) ; tests `recodage_lot_refus_par_element` (élément
  légitime accepté dans le même lot, l'écriture de décompte dans `failed[]` ; dans le lot d'appariement, l'écriture
  est refusée par élément, `VAT_PAIRING_NO_LONGER_MATCHES`, avant la règle 5 bis : le recalcul ne propose aucune paire
  sur ses lignes) et unitaires `chaque_refus_d_element_…` / `les_erreurs_non_metier_…` complétés ;
  (M1) la paire annulée était recodable — la règle 5 bis de `line_attributes` lit aussi
  `vat_return_settlement_cancellations` (`journal_entry_id`, `reversal_entry_id`, fonction
  `decompte_d_une_paire_annulee`) et `HORS_ECRITURE_DE_DECOMPTE` écarte les deux écritures ; inventaire d'AC-22 (ligne
  ajoutée), justification de `journal_entries_modification.rs`, doc-comment de `line_attributes`,
  `docs/api-external.md` (§ attributs de ligne, § écriture de décompte, § 10) et manuel FR (`rapports-comptables.tex`,
  « Annuler la comptabilisation ») corrigés ; test `paire_annulee_non_recodable` (écriture datée hors de la période
  déposée, `PATCH` et lot sur les deux écritures, page du recodage avec témoin) ;
  (M2) tests prescrits écrits : lot du test 13 (ci-dessus), témoin positif de la page du recodage dans
  `ecriture_en_lecture_seule`, raison `in_movement` du test 18 dans `arrondi_et_compte_d_arrondi` (compte du
  mouvement dont le rôle de TVA est retiré après la saisie) ; déclaration du Dev Agent Record rectifiée (puce datée) ;
  LOW du périmètre, en un lot : (L3) `VAT_RETURN_NOT_FILED` : message exact pour les deux routes, quatre locales et
  repli (« une pièce ne se joint pas à un brouillon, et seul un décompte déposé se comptabilise »), § 10 et § des
  pièces de `api-external.md` ; (L4) audit `vat_return.settled` : `rounding_account_id` nul sans arrondi, test
  `audit_sans_arrondi_sans_compte_d_arrondi` ; (L5) `GET …/settlement` relit le décompte parmi les versions lues dans
  sa transaction de lecture (le `404` reste jugé sur le pool) — aucun test : la course n'est pas injectable ; (L2)
  `settlement_entry_unique` attend `UniqueConstraintViolation` sur `uq_vat_returns_settlement_entry` ; M5 jouée.
  **Rejeté (motif écrit)** : (L1) le squash n'est pas régénéré : la branche de l'epic portait les directives brutes d'un
  client MariaDB (`/*!40101 SET NAMES`, `NOTE_VERBOSITY`, ligne *sandbox*), `scripts/regen-test-schema.sh` les ramène,
  par `scripts/normaliser-dump-schema.sh` (#1471), à la forme versionnée sur `main` (`/*!50503 …*/`, `SQL_NOTES`) ;
  le changement d'en-tête est donc le retour à la forme canonique de l'outillage, sans effet sur le schéma (P8 ne
  s'applique pas au squash) ; l'intégration avec le squash de l'Epic 85 le régénère de toute façon après fusion.
  **Renvoyé en issue (texte proposé à l'orchestrateur)** : M10 (entrelacement des rangs 3 et 4 de
  `lock_for_settlement_in_tx` sans test capable de rougir), hors du périmètre de cette passe. **Mutations jouées**
  (journaux `e84b1/mutp1/`) : mut-A (bras H1 retiré, lecture de l'historique 5 bis neutralisée, filtre L4 retiré) →
  `recodage_lot_refus_par_element` (409 au lieu de 200), `paire_annulee_non_recodable` (`PATCH` accepté, 200),
  `audit_sans_arrondi_sans_compte_d_arrondi` ; mut-B (filtre `HORS_ECRITURE_DE_DECOMPTE` neutralisé) →
  `ecriture_en_lecture_seule`, `paire_annulee_non_recodable` (pages) ; M5 (arrondi porté sur le compte de décompte) →
  `arrondi_cinq_centimes`. Valeurs grepées après patch : `déposé en l’état` (aucune hors historique),
  `ne se joint qu'à un décompte déposé` (corrigée), `rounding_account_id`, `HORS_ECRITURE_DE_DECOMPTE`,
  `OWNED_BY_VAT_RETURN` (doc, manuel). **Gates réellement passés** (place 1, `kesh-mariadb-dev2`) : `cargo fmt --check`
  vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`clippy-p1b`, arbre final) ; nextest ciblée
  `p1-cible` 37/37 (avant l'ajout d'`in_movement`) ; **nextest complète `review-p1` : 8883 exécutés, 8883 passés,
  28 ignorés** ; gate frontend `front.sh 1 review-p1` : `check` vert (0 erreur, 31 avertissements préexistants), `lint-i18n-ownership`
  vert, `test:unit` 507 fichiers, 8925 tests passés, `build` vert. E2E non lancé : aucun écran ne change.
  Fichiers de production touchés : oui (`kesh-db` `line_attributes.rs`, `vat_recoding.rs` ; `kesh-api` `errors.rs`,
  `routes/vat_recoding.rs`, `routes/vat_returns.rs`, `services/decompte_ecriture.rs` ; quatre `.ftl`) — la boucle
  n'est pas close.
- 2026-12-11 — **Revue de code P2** — passe complète, modèle B : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW**. Aucune
  régression de la remédiation P1 trouvée. Prémisses relues au code (lignes citées) puis traitées :
  **L1** corrigé — le test du lot d'appariement (`vat_return_settlement_e2e.rs`, `recodage_lot_refus_par_element`) accepte
  désormais un élément légitime (achat sans code, paire proposée par la page puis confirmée) à côté de l'écriture de décompte
  refusée `VAT_PAIRING_NO_LONGER_MATCHES` ; `docs/api-external.md` (§ attributs de ligne, § 10, table des refus) dit ce que
  l'API rend : `OWNED_BY_VAT_RETURN` par élément dans le lot du **recodage**, `VAT_PAIRING_NO_LONGER_MATCHES` dans celui de
  l'appariement. **L2** — mutation `in_movement` jouée seule (`if false && mouvement.contains_key(&c.id)`,
  `decompte_ecriture.rs:389`) : `arrondi_et_compte_d_arrondi` rougit (journal `mut-in-movement.log`, 1 échec) ; mutation
  retirée ; les trois mutations de `mut-A` ne sont pas rejouées séparément (le lot d'origine reste attribué par lecture).
  **L3** — clippy relancé sur l'arbre final (`clippy-p2b`, vert). **L4** corrigé — deux clés et deux messages
  (`error-vat-return-not-filed` : pièce d'un brouillon ; `error-vat-return-not-filed-settlement` : comptabilisation),
  quatre locales, repli Rust, doc ; même code `VAT_RETURN_NOT_FILED`, `AppError::VatReturnNotFiled` porte un
  booléen `settlement` ; deux assertions de message ajoutées (`statut_du_decompte`, test du refus de
  comptabilisation). **L5** déjà traité par l'orchestrateur (`issues-a-ouvrir.md`). **L6** corrigé (commentaire :
  « état imité d'un cycle comptabiliser / annuler / comptabiliser »). Rejeté : aucun. Renvoyé en issue : aucun.
  Valeurs grepées après patch : `n’est pas dans un état qui le permet`, `not in a state that allows` (aucune
  résiduelle), `VatReturnNotFiled` (deux sites, tous mis à jour). **Gates réellement passés** (place 1) : `cargo fmt
  --check` vert ; nextest ciblée `review-p2-cible` 1170/1170 passés, 5 ignorés ; **nextest complète `review-p2-final` :
  8883 exécutés, 8883 passés (8 lents), 28 ignorés** ; `cargo clippy --workspace --all-targets -D warnings`
  (`clippy-p2b`) vert, ces deux derniers runs sur l'arbre final après la remise à niveau de fraîcheur de la cible ;
  gate frontend `front.sh 1 review-p2` : `check` vert, `lint-i18n-ownership` vert, `test:unit` 507 fichiers, 8925 tests passés, `build` vert. E2E non lancé : aucun écran ne change. Fichiers de production
  touchés : oui (`errors.rs`, `services/decompte_ecriture.rs`, `routes/vat_return_documents.rs`, quatre `.ftl`) — le lot
  se relit par une passe ciblée.
- 2026-12-11 — **Revue de code P3** (passe ciblée sur `c72ff09cf`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW. Corrigés par
  l'orchestrateur, en un lot : **L1** — rectification de l'entrée P2 ci-dessus, sans la réécrire : « aucun écran ne
  change » est inexact en partie, le texte du refus d'une pièce de brouillon s'affiche dans le panneau des pièces
  (`VatReturnDocumentsPanel.svelte`) ; aucune spec ni test n'en fixe l'ancien texte, l'E2E reste non requis pour ce lot
  (aucun contrôle ni état d'écran ne change, seule la phrase servie par l'API). **L2** — la clé
  `error-vat-return-not-filed-settlement` déplacée, dans les quatre `.ftl`, sous l'en-tête de tva4b-1 (contenu
  inchangé, `git diff` limité au déplacement d'une ligne par fichier). Gates de ce lot : `lint-i18n-ownership` et
  garde i18n (voir l'entrée suivante de l'orchestrateur) ; une passe ciblée relit ce lot.
- 2026-12-11 — **Gates du lot de l'orchestrateur (P3)** : `npm run lint-i18n-ownership` vert ; `cargo nextest run -p
  kesh-i18n` 43/43 (journal `e84b1/orch-p3-i18n.log`). Contenu des messages inchangé : la nextest complète
  `review-p2-final` (8883/8883) et le gate frontend `review-p2` restent ceux de l'arbre fonctionnel.
- 2026-12-11 — **Revue de code P4** (passe ciblée sur `ff9ab557e`, lot de l'orchestrateur) : 0 CRITICAL / 0 HIGH / 0
  MEDIUM / 2 LOW — **boucle close** (aucun finding au-dessus de LOW ; ce dernier lot ne touche aucune ligne de code).
  L1 : le `lint-i18n-ownership` de l'entrée P3 avait tourné sans journal ; rejoué sur `ff9ab557e`, vert
  (`e84b1/orch-p4-lint.log`). L2 : la nextest complète porte sur `c72ff09cf` ; `ff9ab557e` ne fait que déplacer une
  ligne par `.ftl`, et la nextest complète de la branche d'epic après la fusion de la story couvre l'arbre final.
  Tendance de la revue : P1 complète (modèle A) 0/1/2/5 → P2 complète (modèle B) 0/0/0/6 → P3 ciblée 0/0/0/2 → P4
  ciblée 0/0/0/2. Statut `done`.
