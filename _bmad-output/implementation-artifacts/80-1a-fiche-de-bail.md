# Story 80-1a : la fiche de bail

Status: drafted

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md` — décisions de Guy du 2026-12-05 **B1** (contenu de
la fiche), **B2** (le loyer n'est pas un article), **B3** (deux factures, deux comptes). Issue : **#223** (versant
loyers ; elle reste ouverte après l'epic). Commits : `refs #223`.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux une **fiche de bail** par locataire et par objet loué, qui porte le loyer et l'acompte de charges avec leur
historique daté, le compte de produit et le traitement TVA,
afin que Kesh sache, pour chaque mois, quoi facturer à qui et sur quel compte — et que la story 80-2a puisse préparer
les factures du mois sans que je les ressaisisse.

## Modules touchés (règle de splitting préventif)

**Cinq**, à la limite : `kesh-core` (règles de la fiche, loyer à une date, état du bail), `kesh-db` (migration,
entités, dépôt, sauvegarde, squash de test), `kesh-api` (routes, erreurs, audit, export global), `kesh-i18n` (quatre
locales), `frontend/…/leases` (domaine neuf : liste, fiche, menu). **Si la validation recycle** (une passe N+1 de
sévérité égale ou supérieure, défauts revenus sous une autre forme), l'écran sort en **80-1b** et la 80-1a garde le
serveur ; le signal se déclare au Project Lead.

## Le code actuel (lu sur `main` à `3c4742202`)

- **Aucune table de bail ni de contrat** n'existe. 100 migrations ; la dernière est
  `20261130000001_dunning_fee_collection.sql`. La branche `origin/epic/70-factures-recurrentes` porte
  `20261202000001_product_prices` (pas dans `main`) : l'horodatage de cette story lui est postérieur.
- **Contact** (`crates/kesh-db/src/entities/contact.rs`, l. 172) : `active` (faux = archivé), `is_client`. La facture
  vérifie son contact par `ensure_contact_belongs_to_company` (`crates/kesh-api/src/routes/invoices.rs`, l. 683-697) :
  introuvable ou d'une autre société → 400 « Contact introuvable » ; archivé → 400 « Contact archivé » ; **`is_client`
  n'est pas exigé**.
- **Compte de produit** : la validation d'une facture refuse, ligne par ligne, un compte introuvable ou d'une autre
  société, inactif, non `Revenue`, non imputable (`postable = false`)
  (`crates/kesh-db/src/repositories/invoices.rs`, l. 697-725 ; `RevenueAccountRejection`,
  `crates/kesh-db/src/errors.rs`, l. 431 ; codes `UNKNOWN_OR_CROSS_COMPANY`, `INACTIVE`, `NOT_REVENUE`,
  `NOT_POSTABLE`, `crates/kesh-api/src/errors.rs`, l. 107-114). L'article ne contrôle que les trois premiers
  (`validate_revenue_account`, `crates/kesh-api/src/routes/products.rs`, l. 339-376).
- **TVA** : une ligne porte un **taux** (`vat_rate DECIMAL(5,2)`), contrôlé contre les taux actifs de la société par
  `vat::verify_vat_rates_against_db` (`crates/kesh-api/src/routes/vat.rs`, l. 79). Le taux 0,00 de catégorie
  `exempt` est semé pour chaque société (`20260428000001_vat_rates.sql`, libellé `product-vat-exempt` « 0,00 % —
  Exonéré »). Kesh ne distingue pas « exclue » d'« exonérée ».
- **Plans comptables** (`crates/kesh-core/assets/charts/*.json`) : **aucun compte « Produits des loyers »** ; 6000
  « Loyers » est une charge.
- **Rôles** (`crates/kesh-db/src/entities/user.rs`, l. 20) : `Admin`, `Comptable`, `Consultation`. Écritures sous
  `comptable_routes`, lectures sous les routes authentifiées (`crates/kesh-api/src/lib.rs`, articles l. 751-758 et
  1322-1323). Une clé d'API agit comme un comptable.
- **Patron le plus proche** : l'article (`entities/product.rs`, `repositories/products.rs`, `routes/products.rs`,
  `frontend/src/lib/features/products/`, `routes/(app)/products/+page.svelte`) : verrou optimiste `version`, audit
  atomique (`audit_log::insert_in_tx`), archivage par `PUT …/archive`, aucune réactivation.
- **Sauvegarde et import** (`crates/kesh-db/src/backup.rs`) : `TABLES_TO_TRUNCATE` (ordre : enfants d'abord ;
  `invoices` l. 71, `accounts` l. 123, `contacts` l. 126) ; l'import exige l'égalité des inventaires de tables, sauf
  les **absences admises** `ABSENCES_ADMISES_EPIC_37` (l. 172 ; garde `absences_admises_epic_37_sont_gardees` : entrée
  ≥ `PREMIERE_MIGRATION_EPIC_37`, SQL de la migration contenant `CREATE TABLE <NOM>`). Une table neuve **non** admise
  refermerait la fenêtre d'import (`post_restore::creates_application_table`, l. 992-1012) : une sauvegarde de la
  v0.24.x ne s'importerait plus. Précédent : `exchange_rates` (Story 37-2), `product_prices` (70-1a, sur sa branche).
- **Export de souveraineté** : `TABLES_EXPORTEES` / `TABLES_HORS_EXPORT` (`crates/kesh-api/src/exports/global.rs`,
  l. 118 ; garde `export_couvre_toutes_les_tables`) ; sérialiseurs dans `exports/csv_tables.rs`.
- **Audit** : `crates/kesh-api/src/audit_labels.rs` (entités l. 19-52, actions l. 61 sq., listes triées) ; registre
  des routes auditées `crates/kesh-api/tests/audit_route_registry.rs`.
- **Dates** : `crates/kesh-api/src/dates_recues.rs` (`date`, `date_opt`, années 1000 à 9999) ; « aujourd'hui » par
  l'horloge (`crates/kesh-api/src/horloge.rs`), jamais `CURDATE()` (garde `tests/date_du_jour_garde.rs`).
- **Manuel** : chapitres en fichiers (`docs/manual/fr/chapitres/utilisateur/*.tex`, inclus par `user-manual.tex`).
  « Le niveau 3, ferme, est la mise en demeure » : `facturation.tex`, l. 895 ; glossaire « du premier rappel à la mise
  en demeure » : `annexes.tex`, l. 59 ; « Envoyez la mise en demeure en recommandé » : `facturation.tex`, l. 933.

## Décisions de la fiche

- **F1 — Une fiche = un locataire + un objet loué.** Un locataire qui loue un appartement et une place de parc a deux
  fiches, ou une seule si le bail est unique (l'objet se décrit alors « Appartement 3 pièces et place de parc n° 4 »).
  Le **locataire ne change pas** après la création : un nouveau locataire, c'est une nouvelle fiche (la 80-2a garde
  l'unicité des périodes par fiche ; changer le locataire d'une fiche déjà facturée fausserait l'historique).
- **F2 — Les dates.** Entrée obligatoire ; durée **indéterminée** (par défaut) ou **fixe** ; date de fin facultative
  pour une durée indéterminée (on la pose à la résiliation), obligatoire pour une durée fixe ; fin ≥ entrée.
- **F3 — L'historique du loyer porte aussi l'acompte** : chaque ligne dit « dès le <date> : loyer X, acompte Y ». Une
  seule mécanique pour les deux montants ; la première ligne est datée de l'entrée ; un acompte nul veut dire « pas de
  facture d'acompte » (80-2a). Le montant en vigueur à une date est celui de la ligne **la plus récente dont la date ≤
  cette date** (`rent_at`, `kesh-core`). Avant l'entrée : aucun.
- **F4 — L'historique s'écrit avec la fiche** : le `PUT` de la fiche porte la liste complète des lignes (remplacement
  entier, sous le même verrou optimiste). Pas de route par ligne : un seul formulaire, un seul audit. Une facture déjà
  émise ne change jamais quand l'historique change (elle porte ses propres montants, 80-2a) ; le manuel le dit.
- **F5 — Comptes.** Compte du loyer obligatoire ; compte de l'acompte obligatoire dès qu'une ligne porte un acompte
  non nul ; **distinct** du compte du loyer (B3). Chacun : de la société, actif, de type produit, imputable — les
  quatre critères de la validation d'une facture, pour qu'un lot ne tombe pas à la validation sur un compte que la
  fiche aurait accepté.
- **F6 — TVA.** La fiche porte un **taux**, parmi les taux actifs de la société ; l'écran **propose** 0 % à la
  création, libellé « 0 % — exclue (art. 21 LTVA) ». Le même taux vaut pour le loyer et l'acompte (prestation
  accessoire). Le serveur n'impose aucune valeur.
- **F7 — Valeurs proposées par l'écran, jamais par le serveur** : à la création, les comptes du loyer et de l'acompte
  sont ceux de la **fiche créée le plus récemment** dans la société, s'il y en a une ; sinon vides, avec l'aide
  « par exemple un compte de produits « Produits des loyers » ; créez-le dans le plan comptable s'il manque ». Kesh ne
  crée aucun compte (« un appariement propose, il ne crée jamais »). Voir Q1.
- **F8 — Information seulement, sans calcul** : préavis (en mois) et termes de résiliation (texte), taux de référence
  et IPC à la signature, date de la dernière adaptation, garantie (case, montant, banque, date), remarque. Kesh ne
  calcule ni l'adaptation du loyer, ni un délai de résiliation, et n'écrit **aucune écriture** pour la garantie.
- **F9 — Garantie** : case décochée → montant, banque et date vides (refus sinon) ; cochée → les trois facultatifs.
- **F10 — L'échéance n'est pas une donnée de la fiche** : le loyer est payable d'avance le 1er (B4), règle fixe de la
  80-2a ; la fiche l'affiche en texte. Voir Q3.
- **F11 — Archiver et réactiver.** Une fiche ne se supprime pas. Elle s'**archive** (le lot l'ignore, la liste la
  cache par défaut) et se **réactive** : recréer une fiche archivée par erreur échapperait à la garde d'unicité des
  périodes de la 80-2a, d'où la réactivation (différence assumée avec l'article). Une fiche archivée ne se modifie pas.
- **F12 — État affiché** (calculé, non stocké) : « à venir » (aujourd'hui < entrée), « en cours », « terminé »
  (fin < aujourd'hui) ; « archivé » prime.
- **F13 — Droits** : Consultation lit ; Comptable et Administrateur créent, modifient, archivent, réactivent (comme
  l'article). Une clé d'API agit comme un comptable.
- **F14 — Le contact archivé** : refusé à la création. Archiver plus tard le contact d'une fiche n'est pas bloqué
  (« signaler, jamais bloquer ») ; la 80-2a rendra ce bail en échec dans son compte rendu.

## Questions au Project Lead (avec recommandation)

- **Q1 — « Produits des loyers » n'existe dans aucun plan comptable de Kesh.** *Recommandation* : F7 (proposer le
  compte de la dernière fiche ; pour la première, champ vide avec l'aide) ; Guy choisit son compte une fois. Autre
  voie, plus lourde et hors de cette story : ajouter un compte aux plans par défaut (ne touche pas les sociétés
  existantes).
- **Q2 — Compte de l'acompte de charges** : de type produit (seul type admis sur une ligne de facture), voir Q-E1 du
  fichier d'epic. *Recommandation* : oui, un compte de produit dédié en attendant #877.
- **Q3 — Échéance** : *recommandation* : non stockée (F10). Si un bail prévoyait une autre échéance, on corrigerait
  le brouillon.
- **Q4 — Loyer et acompte dans le même historique** (F3) : *recommandation* : oui ; changer l'acompte seul ajoute une
  ligne qui reprend le loyer.

Tant qu'elles ne sont pas tranchées, la fiche suit la recommandation ; une réponse contraire se reporte avant le
développement.

## Critères d'acceptation

### Schéma

1. **Migration** `crates/kesh-db/migrations/<horodatage>_leases.sql`, horodatage strictement postérieur à toute
   migration de `main` et des branches d'epic ouvertes au T0 (proposé `20261207000001` ; contrôle au T0, résultat au
   Change Log). Ni `IF NOT EXISTS`, ni `ENUM`. `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci`.
   - `CREATE TABLE leases` : `id BIGINT AUTO_INCREMENT PRIMARY KEY` ; `company_id BIGINT NOT NULL` (FK
     `companies(id)`, `RESTRICT`) ; `contact_id BIGINT NOT NULL` (FK `contacts(id)`, `RESTRICT`) ;
     `object_label VARCHAR(255) NOT NULL` ; `object_address VARCHAR(500) NULL` ; `start_date DATE NOT NULL` ;
     `fixed_term BOOLEAN NOT NULL DEFAULT FALSE` ; `end_date DATE NULL` ; `notice_months SMALLINT NULL` ;
     `termination_terms VARCHAR(255) NULL` ; `reference_rate DECIMAL(4,2) NULL` ; `cpi_at_signature VARCHAR(64)
     NULL` ; `last_adjustment_date DATE NULL` ; `deposit_held BOOLEAN NOT NULL DEFAULT FALSE` ; `deposit_amount
     DECIMAL(19,2) NULL` ; `deposit_bank VARCHAR(255) NULL` ; `deposit_date DATE NULL` ; `remark TEXT NULL` ;
     `rent_account_id BIGINT NOT NULL` et `charges_account_id BIGINT NULL` (FK `accounts(id)`, `RESTRICT`) ;
     `vat_rate DECIMAL(5,2) NOT NULL` ; `active BOOLEAN NOT NULL DEFAULT TRUE` ; `version INT NOT NULL DEFAULT 1` ;
     `created_at`, `updated_at` `DATETIME(3)` sur le patron de `products` ; index `(company_id, active)` et
     `(contact_id)`. Contraintes **nommées** : `chk_leases_object_label_not_empty` (`CHAR_LENGTH(TRIM(object_label)) >
     0`), `chk_leases_end_after_start` (`end_date IS NULL OR end_date >= start_date`), `chk_leases_fixed_term_end`
     (`fixed_term = FALSE OR end_date IS NOT NULL`), `chk_leases_notice_months` (0 à 24), `chk_leases_reference_rate`
     (0 à 20), `chk_leases_deposit` (`deposit_held = TRUE OR (deposit_amount IS NULL AND deposit_bank IS NULL AND
     deposit_date IS NULL)`), `chk_leases_deposit_amount` (≥ 0), `chk_leases_charges_account_distinct`
     (`charges_account_id IS NULL OR charges_account_id <> rent_account_id`).
   - `CREATE TABLE lease_rents` : `id BIGINT AUTO_INCREMENT PRIMARY KEY` ; `lease_id BIGINT NOT NULL` (FK
     `leases(id)`, `RESTRICT`) ; `valid_from DATE NOT NULL` ; `rent_amount DECIMAL(19,2) NOT NULL` ;
     `charges_amount DECIMAL(19,2) NOT NULL DEFAULT 0` ; `created_at DATETIME(3)` ; `CONSTRAINT
     uq_lease_rents_lease_date UNIQUE (lease_id, valid_from)` ; `chk_lease_rents_rent` (`> 0 AND <= 1000000000`) ;
     `chk_lease_rents_charges` (`>= 0 AND <= 1000000000`).
   - **En-tête** (immuable une fois appliqué, P8) : objet ; **non breaking** (P1, P3 : `CREATE TABLE` seulement,
     aucune table existante touchée ; `kesh_version_min_required` reste 0.17.6, pas de bump Cargo lié, P2, P2-bis) ;
     comme toute migration, elle empêche le binaire antérieur de démarrer, et ce binaire refuse une sauvegarde qui
     porte les tables ; **le SQL qui la défait** : `DROP TABLE lease_rents; DROP TABLE leases; DELETE FROM
     _sqlx_migrations WHERE version = <horodatage>;` ; aucune donnée écrite (P7 : rien à trier) ; fenêtre d'import
     (AC-4).
2. **P5** — ligne à `docs/migrations-idempotence-audit.md`, verdict `tracked-by-sqlx`, justification ; en-tête
   `## Table d'audit (N migrations)`, ligne `Total` et compteurs de partition recomptés depuis la source (`ls
   crates/kesh-db/migrations/*.sql | wc -l` ; `grep -c '^| \`20' docs/migrations-idempotence-audit.md`) : attendu
   **101** si rien d'autre n'entre avant.
3. **P6** — `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` lancé, chaque site inspecté et listé au
   Change Log. Connus : `crates/kesh-db/tests/migrations_upgrade_path.rs` (`total == 100` → **101**, `total - 66` →
   **`total - 67`**, frontière constante à 34 ; généalogie du commentaire l. 125-142 ; greper `\b100\b`, `\b66\b`,
   `\b99\b` dans le fichier et ses messages) ; `crates/kesh-api/tests/sauvegarde_avant_migration.rs` ;
   `crates/kesh-api/src/pre_upgrade_backup/tests.rs` (`TABLES_EN_ATTENTE`, l. 53 : gagne `leases` et `lease_rents`,
   absentes de la base partielle). Un site positionnel sans garde est un finding MEDIUM.
4. **Sauvegarde, import, remise à zéro.** `lease_rents` puis `leases` entrent dans `TABLES_TO_TRUNCATE` **juste après
   `invoices`** (la 80-2a y ajoutera `invoices.lease_id` : `invoices` doit précéder `leases`) et avant `accounts` et
   `contacts`, avec leur commentaire. `Absence::Table("leases")` et `Absence::Table("lease_rents")` entrent aux
   absences admises (bloc ouvert par un commentaire « Story 80-1a »), `migration:` = l'horodatage d'AC-1. Les deux
   tables sont vidées à la remise à zéro (absentes de `RESET_PRESERVED_TABLES`). Le nombre de fichiers du
   `.keshbackup` (`admin_full_export_e2e.rs`, `data_count`, l. 281) et tout autre compteur se recomptent. **Test**
   (`admin_full_import_e2e.rs` ou voisin) : une sauvegarde **sans** les deux tables (forme v0.24.1) s'importe, tables
   vides ; une sauvegarde **avec** deux fiches et trois lignes d'historique s'importe à l'identique (aller-retour
   export puis import, valeurs comparées champ par champ, garantie et dates comprises).
5. **Squash de test** régénéré par `scripts/regen-test-schema.sh`, jamais édité ; `test_schema_guard` vert.
6. **Export de souveraineté** : `leases.csv` et `lease_rents.csv` dans `TABLES_EXPORTEES` (scopés par société ;
   `lease_rents` par jointure sur `leases`), sérialiseurs dans `csv_tables.rs` (montants à deux décimales, dates ISO,
   booléens comme les colonnes voisines) ; `export_couvre_toutes_les_tables` vert ; `exports_global_e2e.rs` vérifie
   les deux fichiers et leur en-tête.

### Règles (`kesh-core`, zéro I/O)

7. Module `crates/kesh-core/src/leases/` : `LeaseDraft` (les champs de la fiche, sans comptes ni contact résolus),
   `RentEntry { valid_from, rent_amount, charges_amount }`, `validate(&LeaseDraft) -> Result<(), LeaseRuleError>`,
   `rent_at(&[RentEntry], NaiveDate) -> Option<RentEntry>` (F3 ; ordre des lignes indifférent), `lease_state(start,
   end, today) -> LeaseState` (F12). `validate` refuse, avec une variante par règle :
   - libellé de l'objet vide ou blanc, ou > 255 caractères ; adresse > 500 ; termes > 255 ; IPC > 64 ; banque >
     255 ; remarque > 2000 ;
   - **fin avant l'entrée** (`EndBeforeStart`) ; **durée fixe sans fin** (`FixedTermWithoutEnd`) ;
   - historique vide (`RentsEmpty`), plus de 120 lignes (`RentsTooMany`), **première ligne pas datée de l'entrée**
     (`FirstRentNotAtStart`), deux lignes à la même date (`RentDateDuplicate`), une ligne datée **après la fin**
     (`RentAfterEnd`) ;
   - loyer ≤ 0, acompte < 0, montant > 1 000 000 000 ou à plus de deux décimales (`AmountInvalid`, avec la ligne) ;
   - préavis hors de 0 à 24 ; taux de référence hors de 0 à 20 ou à plus de deux décimales ;
   - garantie décochée avec montant, banque ou date (`DepositInconsistent`) ; montant de garantie < 0 ou à plus de
     deux décimales ;
   - acompte non nul sans compte d'acompte (`ChargesAccountMissing`) ; compte d'acompte égal au compte du loyer
     (`ChargesAccountSameAsRent`).
   Tests unitaires : un cas par refus, et pour `rent_at` : avant l'entrée (`None`), le jour de l'entrée, entre deux
   lignes, le jour d'une seconde ligne (cette ligne), après la dernière, lignes dans le désordre ; pour
   `lease_state` : la veille de l'entrée, le jour de l'entrée, le jour de la fin (en cours), le lendemain (terminé),
   sans fin.

### Serveur

8. **Dépôt** `crates/kesh-db/src/repositories/leases.rs`, entités `crates/kesh-db/src/entities/lease.rs` : `create`
   (fiche + lignes, une transaction, audit `lease.created`), `find_by_id` (scopé société), `list_by_company` (filtre
   `includeArchived`, recherche sur le nom du contact et l'objet, tri par nom du locataire puis objet, pagination
   comme les articles ; lignes chargées en **une** requête pour la page, sans N+1), `update` (remplacement entier des
   lignes : suppression puis insertion dans la transaction, verrou optimiste, fiche active exigée, `version` + 1,
   no-op si rien ne change — `version` inchangée, aucun audit), `archive` et `reactivate` (verrou optimiste,
   `version` + 1, audit `lease.archived`, `lease.reactivated`), `list_all_by_company` et
   `list_all_rents_by_company` (export). Snapshot d'audit : la fiche **et** ses lignes. Listes de colonnes explicites,
   aucun `SELECT *`. La contrainte `uq_lease_rents_lease_date` se traduit en `LEASE_RENT_DATE_DUPLICATE` (patron
   `uq_journal_entries_reverses` d'`errors.rs`), pour une course que `kesh-core` n'a pas vue.
9. **Routes** `crates/kesh-api/src/routes/leases.rs`, enregistrées dans `lib.rs` : lectures sous les routes
   authentifiées, écritures sous `comptable_routes` avant son `route_layer`.
   - `GET /api/v1/leases?includeArchived=&search=&limit=&offset=` : chaque élément porte `id`, `contact` (`id`,
     `name`), `objectLabel`, `startDate`, `endDate`, `state` (`upcoming`, `current`, `ended`, `archived`),
     `currentRent` et `currentCharges` (à la date du jour de Zurich, `null` avant l'entrée), `active`, `version`.
   - `GET /api/v1/leases/{id}` : la fiche entière et `rents` triées par date croissante.
   - `POST /api/v1/leases` → 201 ; `PUT /api/v1/leases/{id}` (corps entier, `version`) → 200 ;
     `PUT /api/v1/leases/{id}/archive` et `PUT /api/v1/leases/{id}/reactivate` (`{ version }`) → 200.
   - Dates en `dates_recues::date` / `date_opt` ; « aujourd'hui » par l'horloge.
   - Contrôles serveur, dans cet ordre, après `kesh-core` : **contact** (introuvable ou d'une autre société → 400
     `LEASE_TENANT_INVALID` ; archivé → 400 `LEASE_TENANT_ARCHIVED`) — la garde du contact de la facture
     (`ensure_contact_belongs_to_company`) est **extraite** dans un module partagé et appelée par les deux, sans
     changer le comportement de la facture (DRY) ; **comptes** : chacun des quatre critères de F5, 400
     `LEASE_ACCOUNT_INVALID` avec `details: { field: "rentAccountId" | "chargesAccountId", reason }`, `reason` parmi
     les codes de `RevenueAccountRejection` (fonction partagée avec la validation de la facture si son extraction est
     sans risque ; sinon une fonction neuve, et l'écart nommé au Change Log) ; **TVA** :
     `verify_vat_rates_against_db`.
   - Refus de `kesh-core` : 400, un code par règle (`LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END`,
     `LEASE_RENTS_EMPTY`, `LEASE_RENTS_TOO_MANY`, `LEASE_FIRST_RENT_NOT_AT_START`, `LEASE_RENT_DATE_DUPLICATE`,
     `LEASE_RENT_AFTER_END`, `LEASE_AMOUNT_INVALID`, `LEASE_DEPOSIT_INCONSISTENT`, `LEASE_CHARGES_ACCOUNT_MISSING`,
     `LEASE_CHARGES_ACCOUNT_SAME_AS_RENT`, `LEASE_FIELD_INVALID` avec le champ), message traduit (quatre locales).
   - `PUT` : `contactId` présent et différent du locataire → 400 `LEASE_TENANT_IMMUTABLE` (F1) ; fiche archivée →
     409 `LEASE_ARCHIVED` ; `version` périmée → 409 du verrou optimiste existant.
   - Fiche d'une autre société → **404** sur toutes les routes (anti-IDOR, jamais 403).
   - Consultation : 403 sur les écritures (garde existante).
10. **Audit** : entité `lease`, actions `lease.created`, `lease.updated`, `lease.archived`, `lease.reactivated` dans
    `audit_labels.rs` (listes triées) et les quatre catalogues ; les routes d'écriture au registre
    `audit_route_registry.rs`.
11. **`docs/api-external.md`** : les six routes, les champs, les codes d'erreur ; ajout sans rupture (release `b`
    du fait de la migration seulement).

### Écran

12. Domaine `frontend/src/lib/features/leases/` (`leases.api.ts`, `leases.types.ts`, `lease-helpers.ts` et ses
    tests) ; pages `frontend/src/routes/(app)/leases/+page.svelte` (liste), `leases/new/+page.svelte` et
    `leases/[id]/+page.svelte` (fiche) ; entrée **« Baux »** au menu, à côté du catalogue
    (`routes/(app)/+layout.svelte`, l. 107), titre d'onglet (`titres-d-onglet.test.ts`).
    - **Liste** : locataire, objet, entrée, fin, état (F12), loyer et acompte en vigueur ; case « Afficher les baux
      archivés » ; bouton « Nouveau bail » (masqué pour Consultation) ; état vide qui explique ce qu'est une fiche de
      bail.
    - **Fiche**, en sections : *Locataire et objet* (sélecteur de contact actif, libellé, adresse) ; *Durée* (entrée,
      durée indéterminée ou fixe, fin) ; *Loyer et acompte* (tableau daté : ajouter, retirer une ligne ; la première
      ligne prend la date d'entrée et la suit tant qu'elle n'est pas modifiée ; texte fixe « Payable d'avance, le 1er
      du mois ») ; *Comptabilisation* (compte du loyer, compte de l'acompte, TVA — propositions de F6 et F7 à la
      création seulement) ; *Résiliation et adaptation* (préavis, termes, taux de référence, IPC, dernière adaptation,
      avec la mention « information seulement : Kesh ne calcule pas l'adaptation ») ; *Garantie* (case ; les trois
      champs n'apparaissent que cochée ; mention « aucune écriture ») ; *Remarque*.
    - Boutons « Archiver » (avec confirmation : « Le lot du mois ignorera ce bail. ») et « Réactiver ».
    - Chaque refus du serveur s'affiche **près de son champ** (code → champ) ; le 409 du verrou propose de recharger.
    - Consultation : fiche en lecture seule, sans boutons d'écriture.
    - Composants existants réutilisés (sélecteur de contact, sélecteur de compte avec sa bulle d'information, champs
      de montant et de date au format suisse) ; aucun composant dupliqué.
13. **i18n** : toutes les chaînes dans les quatre catalogues (`kesh-i18n/locales/*/messages.ftl`), un repli par clé ;
    `sitesTotal` de `i18n-keys.test.ts` recompté ; `npm run lint-i18n-ownership` vert.

### Manuel

14. **Chapitre neuf** `docs/manual/fr/chapitres/utilisateur/baux-et-loyers.tex`, inclus par `user-manual.tex` après
    la facturation, rédigé selon le guide de l'Epic 77 (langage clair, termes du glossaire). Il dit **chaque règle
    visible** de cette fiche :
    - ce qu'est une fiche de bail, et qu'un nouveau locataire demande une nouvelle fiche (F1) ;
    - les dates et leurs refus (F2) ; l'historique du loyer et de l'acompte, la règle du montant en vigueur, la
      première ligne à la date d'entrée, une date par ligne, aucune ligne après la fin (F3) ; qu'une facture émise ne
      change pas quand on modifie l'historique (F4) ;
    - les comptes : quatre critères, compte d'acompte obligatoire dès qu'un acompte existe et distinct du compte du
      loyer, acompte sur un compte de produit en attendant le décompte des charges (F5, Q2) ; la TVA à 0 % proposée
      (F6) ; les propositions de l'écran et qu'aucun compte n'est créé (F7) ;
    - l'échéance : payable d'avance le 1er (F10) ;
    - archiver, réactiver, pourquoi on ne recrée pas une fiche archivée (F11) ; les états (F12) ; qui peut faire
      quoi (F13) ; un contact archivé (F14) ;
    - **les phrases « hors sujet » de l'analyse des loyers** :
      - *garantie* : pour un logement, elle est déposée sur un compte au nom du locataire (art. 257e CO) et n'entre
        pas dans les livres du bailleur ; Kesh la note sans écriture ; versée au bailleur (bail commercial), elle va
        sur un compte de passif, jamais en produit ;
      - *adaptation du loyer* (IPC, art. 269b CO ; taux de référence) : Kesh ne la calcule pas et ne produit pas la
        formule officielle (art. 269d CO) ; on ajoute à l'historique une ligne datée du jour d'effet ;
      - *rappels* : le rappel de niveau 3 de Kesh **n'est pas** la mise en demeure de l'art. 257d CO (délai de
        30 jours au moins, menace de résiliation, envoi séparé à chacun des époux, art. 266n CO) ; des frais de
        rappel ne se réclament au locataire que si le bail les prévoit ;
      - *résiliation* : poser une date de fin dans Kesh ne résilie pas le bail (formule officielle, art. 266l CO) ;
      - *colocation* : une fiche a un seul locataire, celui de la QR-facture ; pour des colocataires solidaires, un
        contact « A et B » ; Kesh ne répartit pas le loyer ;
      - *TVA* : un loyer de logement est exclu (art. 21 al. 2 ch. 21 LTVA) ; une place de parc louée seule peut être
        imposable pour un bailleur assujetti ;
      - *prorata* : pas de calcul d'un mois partiel (Q-E2 de l'epic) ; le brouillon se corrige avant validation —
        phrase écrite ici si Guy suit la recommandation, sinon reportée à la 80-2a.
15. **Corrections voisines** : `facturation.tex` l. 895 (« le niveau 3, ferme, est la mise en demeure » → le niveau
    3 est le plus ferme, avec renvoi au chapitre des baux pour un loyer) et l. 933 (« Envoyez la mise en demeure » →
    « Envoyez le dernier rappel ») ; glossaire `annexes.tex` l. 59 ; **greper** `mise en demeure` sur
    `docs/manual/` (`.tex` et PDF aplatis) et l'i18n des quatre locales, chaque site traité ou justifié au Change
    Log. `exports-de-souverainete.tex` (l. 45-46) : `leases.csv`, `lease_rents.csv`. Manuel d'administration :
    sauvegarde complète d'avant la mise à jour pour la release qui porte cette migration (chapitre de la mise à
    jour), et les deux tables dans la description de la sauvegarde si elle les énumère. Manuel en **FR seul** ; DE,
    IT, EN plus tard (règle des manuels). Les PDF ne se commitent pas dans la branche.

### Tests rouges d'abord, et mutations

16. **Tests rouges** écrits et commités avant le code (un commit « test rouge ») : les tests de `kesh-core` (AC-7),
    un test d'intégration du dépôt (création, lecture, remplacement de l'historique, no-op, archivage, réactivation,
    verrou optimiste, scoping société), un test d'API par refus de l'AC-9 (dont `LEASE_TENANT_ARCHIVED`,
    `LEASE_ACCOUNT_INVALID` × quatre raisons × deux champs, `LEASE_TENANT_IMMUTABLE`, `LEASE_ARCHIVED`, 404 d'une
    autre société, 403 pour Consultation), l'import (AC-4), l'export (AC-6), et l'E2E Playwright
    `frontend/tests/e2e/leases.spec.ts` (créer une fiche avec deux lignes d'historique et une garantie, la relire,
    modifier l'acompte par une ligne neuve, archiver, afficher les archivés, réactiver ; un refus « fin avant
    l'entrée » affiché près du champ ; Consultation en lecture seule).
17. **Mutations** à jouer, chacune rougissant au moins un test nommé au Change Log (copie, mutation, `touch`,
    test, restauration, `touch` : voir la mémoire « mutation restaurée, binaire périmé ») :
    - M1 `rent_at` prend `<` au lieu de `<=` (le jour d'une ligne rend la précédente) ;
    - M2 `rent_at` prend la plus ancienne ligne au lieu de la plus récente ;
    - M3 `validate` accepte une fin égale à la veille de l'entrée ;
    - M4 suppression de la règle `FirstRentNotAtStart` ;
    - M5 suppression de la règle `RentAfterEnd` ;
    - M6 suppression du critère « imputable » sur le compte du loyer ;
    - M7 suppression du critère « produit » sur le compte de l'acompte ;
    - M8 contact archivé accepté ;
    - M9 `update` ajoute les lignes sans supprimer les anciennes ;
    - M10 la liste lit le loyer à la date d'entrée au lieu du jour ;
    - M11 scoping : `find_by_id` sans `company_id` ;
    - M12 `leases` retirée des absences admises (l'import de la v0.24.1 doit rougir) ;
    - M13 `leases` retirée de `TABLES_EXPORTEES` ;
    - M14 `lease_state` rend « terminé » le jour de la fin ;
    - M15 l'écran n'envoie plus la date d'entrée comme date de la première ligne après un changement d'entrée.

### Recette visuelle

18. Captures sur une base de démonstration (thème clair), jointes au Dev Agent Record et au prompt de la revue de
    code, rangées dans `kesh-gate-logs/80-1a/` : liste vide ; liste avec un bail en cours, un à venir, un terminé ;
    liste avec les archivés ; fiche neuve avec les propositions (TVA 0 %, comptes vides et aide ; puis comptes
    repris d'une fiche existante) ; garantie décochée puis cochée ; historique à deux lignes ; refus « fin avant
    l'entrée », « contact archivé », « compte non imputable » ; confirmation d'archivage ; fiche archivée avec
    « Réactiver » ; vue Consultation. Rien sur la base du NAS.

## Tâches

- [ ] **T0** — reprise : `git fetch`, horodatage de la migration contre `main` et toutes les branches `origin/epic/*`
  (résultat au Change Log) ; réponses de Guy à Q1-Q4 reportées ; inventaire P6 (AC-3) ; inventaire des tests qui
  listent les tables (`exchange_rates` sert de sonde : `grep -rln '"exchange_rates"' crates`).
- [ ] **T1** — tests rouges (AC-16), commit.
- [ ] **T2** — `kesh-core` : module `leases` (AC-7).
- [ ] **T3** — migration, P5, P6, squash, sauvegarde, import, absences admises (AC-1 à AC-5), commit ; **gate complet**
  (exception `kesh-db`).
- [ ] **T4** — entités, dépôt (AC-8), commit.
- [ ] **T5** — routes, erreurs, audit, extraction des gardes partagées, export, `api-external.md` (AC-6, AC-9 à
  AC-11), commit.
- [ ] **T6** — écran, menu, i18n (AC-12, AC-13), commit.
- [ ] **T7** — manuel (AC-14, AC-15) : **chaque règle de F1 à F14 et de l'AC-7 et de l'AC-9 se retrouve au chapitre**
  (liste de contrôle au Change Log, règle → phrase) ; `make fr` dans `docs/manual/` pour vérifier la compilation, PDF
  non commités.
- [ ] **T8** — mutations (AC-17), recette visuelle (AC-18).
- [ ] **T9** — gates complets (CLAUDE.md § Test Locally First : Rust, frontend, E2E complet sous `LANG=fr_CH.UTF-8`),
  base remise à zéro avant ; Dev Agent Record.

## Dev Notes

- **Simplicité d'abord** : pas de route par ligne d'historique (F4), pas de calcul (F8), pas d'état stocké (F12),
  aucune proposition côté serveur (F7). Un cas rare qui ne fausse ni les comptes ni les données s'écrit au manuel, il
  ne se code pas.
- **Montants** : `rust_decimal::Decimal`, deux décimales (CHF, centimes) ; l'arrondi à 5 centimes est celui de la
  facture (80-2a), pas de la fiche.
- **Libellé de l'objet** : il entrera dans la désignation des lignes de facture (80-2a) ; aucune contrainte de jeu de
  caractères QR ici (la désignation n'est pas dans la QR).
- **Ordre des tables** (AC-4) : `invoices` → `lease_rents` → `leases` → … → `accounts` → `contacts` → `companies`.
- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test : `kesh_<clé>` (docs/testing.md).
- **Pour la 80-2a** (ne pas coder ici) : la fiche fournit `rent_at`, les comptes, le taux, l'objet ; la 80-2a ajoute
  à `invoices` le lien (bail, type, période) et sa contrainte unique.

## Notes de version

- **Nouveau : la fiche de bail.** Le menu « Baux » tient, pour chaque locataire et chaque objet loué, le loyer et
  l'acompte de charges avec leur historique daté, les comptes, la TVA, la durée, le préavis, la garantie (pour
  information) et une remarque.
- ⚠️ **Migration** : deux tables neuves (`leases`, `lease_rents`), non breaking. Sauvegarde complète d'avant la mise à
  jour obligatoire (base, `.keshbackup`, dossier des documents). Une sauvegarde d'une version antérieure reste
  importable.
- **API** : six routes neuves sous `/api/v1/leases` (ajout). **Export** : `leases.csv`, `lease_rents.csv`.

## Change Log

- 2026-12-05 — fiche rédigée (Opus 5.5) au kickoff de l'Epic 80 recadré, d'après les décisions de Guy du 2026-12-05 ;
  statut `drafted` ; questions Q1 à Q4 au Project Lead ; validation P1 à lancer.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
