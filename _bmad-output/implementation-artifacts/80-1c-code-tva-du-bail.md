# Story 80-1c : le code TVA du bail

Status: ready-for-dev

*Rédigée le 2026-12-24 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `da46e30cb` (reprise de
`main` v0.29.0 faite). Source : la proposition `kesh-gate-logs/e80/proposition-tva-baux.md` (variante simple, § 2.1) et
les décisions du Project Lead du 2026-12-24 ci-dessous. Elle remplace la décision Q-E4 du 2026-12-05 (fichier d'epic) et
F6 de la 80-1a (« la fiche porte un taux »). Validation à ouvrir (P1) avant le développement.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`. Release visée : **v0.30.0** (numéro provisoire jusqu'au tag), celle qui porte la
migration des baux. Branche : `story/80-1c-code-tva-du-bail`, partie de `origin/epic/80-baux-loyers` (`da46e30cb`).

## Décisions du Project Lead (Guy, 2026-12-24)

- **D1 — Trois cas de TVA d'un loyer dès la v0.30.0**, avec **un code TVA par bail** : (a) loyer **exclu** (art. 21
  LTVA) ; (b) loyer **imposé par option** (art. 22 LTVA), si le bailleur est inscrit ; (c) **bailleur non inscrit**.
- **Q1 — Un bail peut rester sans code.** Si un code est exigé, c'est la **validation de la facture** qui refuse et le dit.
- **Q2 — L'inscription à la TVA se juge à la création des factures** (le lot, story 80-2a), **pas à la saisie du bail**,
  où un simple avertissement suffit.
- **Q3 — Bail imposé par option à une date où la société n'est pas inscrite : aucun brouillon**, le compte rendu du lot
  dit pourquoi. La 80-2a le code ; la 80-1c en pose la donnée et le dit (manuel, avertissement).
- **Q5 — Les avertissements** (code désactivé, société non inscrite, méthode incompatible) viennent d'un **champ calculé
  à la lecture du bail** (`vatCodeIssue`), affiché sur sa fiche (et en marque dans la liste) ; **rien n'est ajouté à
  l'écran des réglages de TVA**.
- **Q6 — La 80-1c passe avant la 80-2a.**
- **Hors de cette fiche** : la colonne « TVA 0 % » du PDF d'une société non inscrite fait l'objet d'une **story de
  correction à part** (elle touche toute facture, pas seulement les loyers).
- **Charte** : `LeaseForm` sera mis à la charte par une **autre** story de l'Epic 80. Ici, le champ du code emploie
  d'emblée le composant de la charte pour un choix de code TVA — **`VatCodeSelect`**, celui de l'article et de la ligne de
  facture —, **sans réécrire le reste du formulaire**.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux poser sur chaque fiche de bail le **code TVA** de son loyer (exclu, imposé par option, ou aucun), et être averti
quand ce code ne conviendra plus à la facture,
afin que le lot du mois (80-2a) facture chaque loyer avec le bon traitement de TVA, sans taux saisi à la main.

## État des lieux (relu au code le 2026-12-24, `da46e30cb`)

### La migration n'est pas publiée

- `crates/kesh-db/migrations/20261224000002_leases.sql` est **absente de `origin/main`** (`git ls-tree origin/main
  crates/kesh-db/migrations/ | grep -c leases` → 0) **et du tag `v0.29.0`**, dernière release. Elle a été redatée le
  2026-12-24 (`72d3150d4`, ex-`20261207000001`, contenu inchangé à l'octet). Elle est **postérieure** à
  `20261203000001_vat_codes.sql` : la clé étrangère vers `vat_codes` est possible dans le même fichier.
- l. 51 : `vat_rate DECIMAL(5,2) NOT NULL,` — aucune colonne de code. Le commentaire de tête (l. 1-28) décrit deux
  `CREATE TABLE`, DDL seul, non breaking.
- **Ce qui dépend de son empreinte** (à traiter dans le même commit que la modification) :
  - `crates/kesh-db/migrations.sha384` l. 128 : `20261224000002 3573c794…` — l'empreinte change. Le fichier dit « une
    ligne ne se modifie jamais » : la règle vaut pour une migration **publiée** (P8) ; celle-ci ne l'est pas, et le
    précédent du redatage (`72d3150d4`) a modifié la même ligne. La garde `published_migrations_keep_their_checksums`
    (`crates/kesh-db/tests/test_schema_guard.rs` l. 618-712) rougit tant que la ligne n'est pas recalculée (`sha384sum`).
  - **Schéma de test** `crates/kesh-db/test-schema/0001_schema_squash.sql` (table `leases`, l. 1078-1120) : à régénérer
    (`scripts/regen-test-schema.sh`, par l'agent de développement ; c'est un script mutant, hors de cette fiche).
  - **Audit d'idempotence** `docs/migrations-idempotence-audit.md` l. 135 : la ligne décrit les clés et index de `leases`
    → ajouter `vat_code_id` → `vat_codes(id)` `RESTRICT` et son index ; **le total (113) ne change pas** (aucune migration
    ajoutée), la partition non plus (`tracked-by-sqlx`).
  - **P6** : aucune migration ajoutée, les sites positionnels (`migrations_upgrade_path.rs` l. 200-206, `total == 113`,
    l. 329 ; `pre_upgrade_backup/tests.rs` l. 59 ; `sauvegarde_avant_migration.rs`) ne bougent pas. Relancer quand même
    `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` et le consigner.
  - **P7** : DDL seul, aucune ligne écrite : hors registre `POST_RESTORE_BACKFILLS` / `EXEMPT_MIGRATIONS`, inchangé.
  - **P1-P4** : non breaking (table neuve de la même release) ; `kesh_version_min_required` reste 0.17.6, pas de bump.
  - **Bases persistantes** : toute base sur laquelle l'ancienne version de `20261224000002` a été appliquée (bases
    `kesh_<clé>` des agents, bases du serveur d'exécution, base de l'E2E local si elle n'a pas été remise à zéro) refusera
    de démarrer (« was previously applied but has been modified ») : **la recréer**, jamais éditer `_sqlx_migrations`.
    Le NAS n'est pas concerné (migration jamais publiée). La recette de montée part de l'image 0.29.0 : inchangée.
  - Manuel d'administration `mise-a-jour-de-kesh.tex` l. 85 (« crée deux tables… aucune valeur existante n'est
    réécrite ») : **reste vrai**, rien à changer.

### Serveur

- **Entité** `crates/kesh-db/src/entities/lease.rs` : doc l. 7 (« `vat_rate` en `DECIMAL(5,2)` ») ; `Lease.vat_rate:
  Decimal` l. 41 ; `LeaseFields.vat_rate` l. 91.
- **Dépôt** `crates/kesh-db/src/repositories/leases.rs` : `COLUMNS` l. 32-36 (`l.vat_rate`) ; instantané d'audit
  `"vatRate"` l. 85 ; doc de `create` l. 230-233 (« le taux de TVA se contrôle à la route ») ; `INSERT` l. 250-275 ;
  `is_no_op_change` l. 458 ; `UPDATE` l. 519-544.
- **Emplois des codes** `crates/kesh-db/src/repositories/vat_codes.rs` l. 51-64 (`EMPLOIS`) : `products.vat_code_id`
  y est, pas les baux. La garde `toute_cle_vers_vat_codes_est_triee` (`crates/kesh-db/tests/vat_codes_repository.rs`
  l. 63) lit `information_schema` et **rougit** pour toute clé vers `vat_codes` absente d'`EMPLOIS` et de
  `CLES_QUI_NE_SONT_PAS_DES_EMPLOIS`. `in_use_ids` (l. 160-174) en tire `inUse` ; un code employé ne se supprime plus et
  son genre, son chiffre, sa catégorie et ses méthodes se figent.
- **Sauvegarde** `crates/kesh-db/src/backup.rs` l. 75-85 : `lease_rents` puis `leases` **avant** `vat_codes` (l. 143) :
  l'ordre est déjà sûr pour la nouvelle clé ; seuls les commentaires (« enfant de companies, contacts et accounts » ;
  « référencée par … » de `vat_codes`) gagnent `vat_codes` / `leases`. Absences admises l. 411-420 : inchangées.
- **Routes** `crates/kesh-api/src/routes/leases.rs` : import `vat_rates` l. 28 ; `LeaseRequest.vat_rate` l. 114 et le
  message de l'extracteur l. 120-124 ; `LeaseListItem.vat_rate` l. 164-165 (struct l. 154) ; `LeaseResponse.vat_rate` l. 194 ;
  constructeurs l. 241 et 276 ; `fields_of` l. 353 ; **`check_vat_rate` l. 374-396** (`vat_rates::rates_not_valid`,
  portée `NonEchuAu`) appelé au `POST` (l. 479) et **à chaque `PUT`, même inchangé** (l. 529-531, décision du
  2026-12-06) ; doc du `PUT` l. 496-502 ; doc de la réactivation l. 567-568 (« ni le taux »).
- **Erreurs** `crates/kesh-api/src/errors.rs` : `LeaseError::VatRateInvalid` l. 3287, rendu `400
  LEASE_VAT_RATE_INVALID`, `details { field: "vatRate" }` l. 3416-3423. Les refus de code d'un document passent par
  `vat_document_refusal` (l. 2557-2620) : **sans ligne, ses messages nomment l'article** (« Le code TVA de l'article est
  inconnu… », « Le code TVA choisi pour l'article est désactivé. ») — inutilisables tels quels pour un bail.
- **Export** `crates/kesh-api/src/exports/csv_tables.rs` : colonne `vat_rate` de `leases.csv` l. 1455 et sa valeur
  `fmt_decimal_scale(l.vat_rate, DEC_5_2)` l. 1484 ; test l. 3546.
- **Le contrôle d'un code de vente existe** : `vat_lines::controler_code_de_vente(tx, company_id, id, line, exiger_actif)`
  (`crates/kesh-db/src/repositories/vat_lines.rs` l. 368-391) — code de la société (`VAT_CODE_NOT_FOUND`), actif
  (`VAT_CODE_INACTIVE`), genre de vente admis par `code_de_vente_admis` (`kesh-core/src/accounting/vat_lines_documents.rs`
  l. 106-110 : `sale` ou `outside`, pas le chiffre des diminutions, suisse ; sinon `VAT_SALE_CODE_EXPECTED`). L'article
  l'appelle dans une transaction courte, **à la création et au `PUT` seulement si le code change**
  (`routes/products.rs` l. 55-130 et 665-677). `vat_lines::code_lu(&VatCode)` (l. 54) et `code_lu_de_la_societe` (l. 395)
  donnent le `CodeLu`.
- **Les prédicats des avertissements existent** (`kesh-core`) : `CodeLu.active`, `CodeLu::exige_l_assujettissement()`
  (`accounting/vat_lines.rs` l. 160-172 : un code de vente l'exige s'il a une catégorie de taux), `CodeLu.methods`
  (`MethodSet::contains`). Les rangs 2 à 4 de la facture (`refus_de_ligne`, l. 598-628 ; `CodeRefusTva` l. 392-414) :
  inactif, puis **non inscrit** (`StatutTva::NonAssujetti { motif }` et code qui exige l'assujettissement → 
  `VAT_CODE_NOT_REGISTERED`, avec `motif` `not_registered` ou `year_not_set`, `accounting/vat_settings.rs` l. 533-561),
  puis **non valide pour la méthode** de l'année (`VAT_CODE_NOT_VALID_FOR_METHOD`). Le statut d'une date :
  `vat_settings::status_at(pool, company_id, date)` (`crates/kesh-db/src/repositories/vat_settings.rs` l. 94) ou
  `status_at_on` (l. 107).
- **Les codes du jeu suisse** (`kesh-core/src/accounting/vat_codes.rs`) : `OPTION` l. 539-547 (vente, chiffre **205**,
  catégorie `normal`, trois méthodes) ; `EXCLU` l. 623-631 (vente, chiffre **230**, sans catégorie, trois méthodes).
  Aucun code ne manque pour (a) et (b) ; (c) n'est pas un choix du bail mais l'état de la société à la date du loyer.
  Le jeu n'est pas partout (assistant de démarrage, ou geste `POST /vat-codes/swiss-set` d'un Administrateur).

### Écran

- `frontend/src/lib/features/leases/leases.types.ts` : `vatRate: string` l. 45 (liste), l. 72 (fiche), l. 102 (corps).
- `frontend/src/lib/features/leases/lease-helpers.ts` : section « (e) Taux de TVA désactivé — H1 » l. 139-212
  (`VatLoadState`, `sameRate`, `isRateDisabled`, `fieldVatValue`, `showVatNotice`, `vatChoiceMissing`,
  `initialCreateVat`, `rowRateDisabled`) ; `refusalPlace` `LEASE_VAT_RATE_INVALID` l. 286-287 ; valeurs du formulaire
  l. 327, 352, 378 ; `'vat-unavailable'` l. 392 ; `shouldNotifyVatError` l. 414-421 ; `validateLeaseForm` l. 434-444 ;
  corps envoyé l. 516. Tests : `lease-helpers.test.ts` l. 85, 176, 193-229, 240, 278-290, 314-321, 354.
- `frontend/src/lib/features/leases/LeaseForm.svelte` : imports `getVatRates`, `distinctVatRates` l. 28-29 et helpers
  l. 40-53 ; état du taux l. 85-135 (chargement, proposition 0 %) ; messages l. 212-216 ; envoi l. 275-276 ; **champ
  « Taux de TVA »** l. 581-617 (sélecteur natif, avis « taux désactivé », aide « exclu, art. 21 LTVA »).
- `frontend/src/routes/(app)/leases/+page.svelte` : chargement des taux l. 19, 28-29, 42-44, 78-95 ; **marque « Taux
  désactivé »** (`StatusBadge` et infobulle) l. 199-209.
- **Le composant de la charte pour un code** : `frontend/src/lib/features/vat-codes/VatCodeSelect.svelte` (combobox,
  props `value`, `stored`, `codes`, `accountType`, `jurisdiction`, `idPrefix`, `label`, `hint`, `onchoose`), alimenté par
  `CodesALaDate` (`vat-codes-at-date.svelte.ts`) filtré par `codesDeVente` (`vat-code-select.ts` l. 102-109). Emplois de
  référence : l'article, `routes/(app)/products/+page.svelte` l. 145-171 (chargeur, `showVatCodeField`, réglages de TVA)
  et l. 989-997 (balise) ; la ligne de facture, `lib/components/invoices/InvoiceForm.svelte` l. 1605-1617.
  `VatCodeLabel.svelte` affiche un code en lecture. `showVatCodeField` (`vat-code-visibility.ts`) est **le** prédicat
  d'affichage d'un champ « Code TVA ».
- Gardes de test qui nomment les baux : `frontend/src/lib/features/vat-rates/vat-rates-appels.test.ts` l. 36-39 (les
  deux fichiers des baux appellent `getVatRates` : ils en sortent) ; `components/ui/formulaires-inventory.test.ts` l. 67
  (`LeaseForm` en exception `BAUX` : inchangé, l'autre story l'en sortira).

### Textes, guide de l'API, manuel

- **Dix clés par locale** portent le taux (quatre catalogues) : `error-lease-vat-rate-invalid` (fr-CH l. 359),
  `leases-vat-disabled-badge`, `leases-vat-disabled-tooltip` (l. 6927-6928), `leases-field-vat-rate`,
  `leases-vat-choose`, `leases-vat-disabled-notice`, `leases-vat-exempt-help` (l. 6974-6977), `leases-err-choose-rate`
  (l. 6992), `leases-err-vat-unavailable`, `leases-vat-load-error` (l. 6996-6997). Garde des messages d'erreur :
  `crates/kesh-api/tests/textes_coherents.rs` l. 1280 (`error-lease-vat-rate-invalid`).
- `docs/api-external.md` § *Fiches de bail* (l. 2476-2505) : présentation (« le taux de TVA »), élément de liste
  (`vatRate`, l. 2480), corps, table des refus (`LEASE_VAT_RATE_INVALID`, l. 2498), paragraphe « Ce qui se contrôle au
  `PUT` » (taux contrôlé à chaque `PUT`, ordre des refus, réactivation) ; export `leases.csv` (`vat_rate`, l. 2505) ;
  codes employés `inUse` (l. 2787-2791).
- Manuel : `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` § *Choisir le compte du loyer et la TVA*
  (`sec:bail-compte-tva`, l. 85-120 : étape « Choisissez un taux », R542 à R545, refus R553) ; `rapports-comptables.tex`
  § *Les codes employés* (l. 890-895, liste des emplois, sans le bail) ; sélecteur `sec:selecteur-code-tva` (l. 859).

## Modules touchés (règle de splitting préventif)

**Cinq modules de production**, à la borne (« plus de cinq » découpe), sans la dépasser :

1. `kesh-core` — la fonction pure `lease_vat_code_issue` (`kesh-core/src/leases/`, domaine des baux, posé par la 80-1a) ;
2. `kesh-db` — migration, entité, dépôt, `EMPLOIS`, commentaires de `backup.rs`, squash, `migrations.sha384` ;
3. `kesh-api` — `routes/leases.rs`, `errors.rs`, `exports/csv_tables.rs` ;
4. `kesh-i18n` — catalogues des quatre locales ;
5. `frontend/src/lib/features/leases` — types, helpers, `LeaseForm`.

Ne comptent pas : les pages `routes/(app)/leases/` (pas un domaine, même lecture que la 80-1b) ; les tests d'autres
domaines (`vat-rates-appels.test.ts`) ; le manuel et le guide de l'API. **Employés tels quels, sans modification** :
`VatCodeSelect`, `VatCodeLabel`, `CodesALaDate`, `codesDeVente`, `showVatCodeField`, `getVatSettings`, `StatusBadge`.
**Aucun fichier de production de `features/vat-codes`, `features/vat-settings`, `features/products`, `components/ui` ni
du code TVA de `kesh-core`/`kesh-db` (`vat_lines`, `sale_documents_vat`) n'est modifié** ; une telle modification
porterait la fiche à six modules et se déclarerait au Project Lead. *Variante à quatre modules* : écrire la fonction de
l'avertissement dans `routes/leases.rs` ; écartée, la règle métier vivant dans `kesh-core` (CLAUDE.md, structure).

## Critères d'acceptation

### Base et dépôt

1. **Migration modifiée avant publication.** Dans `20261224000002_leases.sql`, `vat_rate DECIMAL(5,2) NOT NULL` devient
   `vat_code_id BIGINT NULL`, avec `CONSTRAINT fk_leases_vat_code FOREIGN KEY (vat_code_id) REFERENCES vat_codes(id) ON
   DELETE RESTRICT` et `INDEX idx_leases_vat_code (vat_code_id)`. Le commentaire de tête le dit en une phrase (et que la
   migration, non publiée, a été modifiée en place le 2026-12-24 par décision du Project Lead). `migrations.sha384`
   l. 128 recalculée ; squash régénéré ; ligne de l'audit d'idempotence complétée ; P6 relancé et consigné. Le SQL de
   retour en tête (`DROP TABLE …`) reste juste.
2. **Entité et dépôt.** `Lease.vat_code_id: Option<i64>` et `LeaseFields.vat_code_id: Option<i64>` remplacent
   `vat_rate` ; `COLUMNS`, `INSERT`, `UPDATE`, `is_no_op_change` suivent ; l'instantané d'audit porte `"vatCodeId"`
   (nombre ou `null`) au lieu de `"vatRate"` — `lease.created`, `lease.updated` (`before`/`after`), `lease.archived`,
   `lease.reactivated`. La doc de `create` dit « le locataire et le code TVA se contrôlent à la route ».
3. **Le bail est un emploi du code.** `("leases", "vat_code_id")` entre à `EMPLOIS` (commentaire « Story 80-1c ») :
   `toute_cle_vers_vat_codes_est_triee` repasse au vert ; `inUse` d'un code porté par un bail vaut `true` ; un `DELETE`
   de ce code est refusé comme pour un article (code d'erreur existant, à relever au T0) ; son genre, son chiffre, sa
   catégorie et ses méthodes ne se modifient plus. Un bail **archivé** compte aussi (la clé existe toujours).
4. **Sauvegarde et import.** `leases` reste avant `vat_codes` dans `TABLES_TO_TRUNCATE` ; commentaires de `leases` et de
   `vat_codes` complétés. L'aller-retour d'une sauvegarde garde `vat_code_id` (test d'`admin_full_import_e2e.rs`,
   `full_import_round_trip_keeps_leases_and_rents`, étendu à un bail codé et un bail sans code).

### API (contrat non publié : ni rupture, ni ⚠️)

5. **Corps.** `vatRate` disparaît ; **`vatCodeId`** (entier, facultatif, `null` admis) le remplace. Absent au `PUT` : il
   s'efface (remplacement complet, comme l'article, D5 de la 85-4a) ; le guide le dit. Un client qui enverrait encore
   `vatRate` le voit ignoré (l'extracteur n'a pas `deny_unknown_fields` : à vérifier au T0 et à écrire). Le message de
   l'extracteur (l. 120-124) nomme `vatCodeId`.
6. **Contrôle du code**, par `vat_lines::controler_code_de_vente(…, None, true)` dans une transaction courte (patron de
   `code_et_taux_de_l_article`, sans la partie « taux ») : à la **création** si un code est posé, et au **`PUT` seulement
   si le code change** vers une valeur non nulle (patron de l'article ; voir Q-N2). Refus, **codes existants** et
   `details { field: "vatCodeId", vatCodeId }` : `400 VAT_CODE_NOT_FOUND` (inconnu ou d'une autre société), `400
   VAT_CODE_INACTIVE` (désactivé), `400 VAT_SALE_CODE_EXPECTED` (pas un code de vente). Messages **propres au bail**
   (trois clés `error-lease-vat-code-*`, § Textes), jamais ceux de l'article : variante `LeaseError::VatCode(…)` qui
   porte le refus de `kesh-db` et le rend avec ces messages. **Aucun refus sur l'inscription ni la méthode** à la saisie
   (Q2). `LeaseError::VatRateInvalid`, `LEASE_VAT_RATE_INVALID` et `check_vat_rate` disparaissent, avec l'import de
   `vat_rates` et de `Juridiction` s'ils ne servent plus.
7. **Ordre des refus** — `POST` : règles de `kesh-core`, locataire, **code**, compte du loyer (transaction du dépôt).
   `PUT` : `404`, `409 LEASE_ARCHIVED`, `409` version, règles, locataire s'il change, **code s'il change**, compte s'il
   change. La réactivation ne recontrôle ni le locataire, ni le compte, ni le code.
8. **`vatCodeIssue`**, champ calculé à la lecture, sur chaque élément de `GET /leases`, sur `GET /leases/{id}` et dans la
   réponse des quatre écritures. Valeurs : `"inactive"`, `"not_registered"`, `"year_not_set"`,
   `"not_valid_for_method"`, ou `null`. Règle (une seule écriture, la fonction pure de `kesh-core`
   `lease_vat_code_issue(code: Option<&CodeLu>, statut: &StatutTva, active_lease: bool) -> Option<LeaseVatCodeIssue>`),
   jugée **au jour de Zurich** (`state.horloge.aujourd_hui()`, comme `state`), **dans l'ordre des rangs 2 à 4 de la
   facture** :
   - bail archivé, ou bail sans code → `null` (un bail archivé n'est pas facturé ; réactivé, il retrouve son
     avertissement) ;
   - code désactivé → `inactive` ;
   - date non assujettie et code qui exige l'assujettissement (`exige_l_assujettissement`) → `not_registered`
     (motif `HorsInscription`) ou `year_not_set` (motif `AnneeNonReglee`) — voir Q-N3 ;
   - date assujettie et `!code.methods.contains(reglage.method)` → `not_valid_for_method` ;
   - sinon `null`.
   Un code `EXCLU` (sans catégorie) ne porte donc aucun avertissement chez une société non inscrite ; `OPTION` porte
   `not_registered` dès que la société n'est pas inscrite au jour même. **Lecture** : une seule lecture du statut et une
   seule des codes de la société (`vat_codes::list_by_company(…, true)` puis `vat_lines::code_lu`) par requête de liste,
   jamais une par bail. Un code introuvable dans la société (état que l'API ne produit pas : clé étrangère `RESTRICT`,
   contrôle de société à la saisie) rend `null` — angle mort écrit, le lot de la 80-2a le refusera
   (`VAT_CODE_NOT_FOUND`).
9. **Concordance.** Un test de `kesh-core` confronte `lease_vat_code_issue` à `controler_lignes` (fonction publique,
   `accounting/vat_lines.rs` l. 883) sur une matrice (code actif ou non ; avec ou sans catégorie ; méthodes ; statut
   non assujetti des deux motifs, assujetti des trois méthodes) : pour une ligne de base codée, le refus de rang 2, 3 ou 4
   de la facture et la valeur de l'avertissement se correspondent un à un, et `null` ⇔ aucun de ces trois refus. Le
   bail ne réécrit pas la règle de la facture ; s'il dérive, ce test rougit.
10. **Export de souveraineté.** `leases.csv` : la colonne `vat_rate` devient `vat_code_id` (à la même place ; entier, vide
    pour `null`) ; tests d'`exports_global_e2e.rs` (l. 3535-3539, 3595, 4296-4328) et de `csv_tables.rs` (l. 3546)
    adaptés. Le nombre de fichiers et de tables de l'export ne change pas.
11. **Guide de l'API** (`docs/api-external.md`) : § *Fiches de bail* réécrit sur le code (présentation, élément de liste
    `vatCodeId` et `vatCodeIssue` avec ses valeurs et son jour de jugement, corps, table des refus — la ligne
    `LEASE_VAT_RATE_INVALID` remplacée par les trois codes de vente avec `details`, paragraphe du `PUT`, ordre des refus,
    réactivation) ; `leases.csv` (`vat_code_id`) ; § codes employés (l. 2787-2791) : « *depuis la v0.30.0*, aussi s'il
    est porté par une fiche de bail (`leases.vat_code_id`), archivée comprise ». Le § garde « *Depuis la v0.30.0* (ajout
    sans rupture) ».

### Écran

12. **Types et helpers.** `vatRate` remplacé par `vatCodeId: number | null` (liste, fiche, corps) et `vatCodeIssue:
    LeaseVatCodeIssue | null` (liste, fiche), type fermé des quatre valeurs. La section (e) de `lease-helpers.ts` est
    remplacée par : `proposedLeaseVatCode(codes)` (l'identifiant de l'**unique** code de vente **actif** de chiffre
    **230**, lu par `formBox` et genre — jamais par le nom ; sinon `null`) ; `vatCodeIssueText(issue)` (la clé et le
    repli de chacune des quatre valeurs, exhaustif sur le type) ; `refusalPlace` place `VAT_CODE_NOT_FOUND`,
    `VAT_CODE_INACTIVE`, `VAT_SALE_CODE_EXPECTED` au champ `vatCodeId`. `validateLeaseForm` n'exige plus rien de la TVA
    (champ facultatif) ; `sameRate`, `isRateDisabled`, `fieldVatValue`, `showVatNotice`, `vatChoiceMissing`,
    `initialCreateVat`, `rowRateDisabled` et la valeur `'vat-unavailable'` disparaissent s'ils ne servent plus
    (`sameRate` sert peut-être ailleurs : grep).
13. **Formulaire** (`LeaseForm`, section *Comptabilisation*) : le sélecteur de taux est remplacé par **`VatCodeSelect`**,
    au patron de l'article (`products/+page.svelte` l. 989-997) : `bind:value={form.vatCodeId}`,
    `stored={lease?.vatCodeId ?? null}`, `codes` = `codesDeVente` de la liste de `CodesALaDate` (`chargerParDefaut()`),
    `accountType="Revenue"`, `jurisdiction={JURIDICTION_SUISSE}`, `idPrefix="lease-f-vat-code"`, libellé « Code TVA
    (facultatif) ». Le reste du formulaire n'est pas réécrit (pas de passage à `FormField` : autre story).
    - **Affichage** du champ par `showVatCodeField` (`carriesCode` = un code est porté par le bail relu ; `hasActiveCode`
      = au moins un code de vente actif ; `registration` tirée de `getVatSettings`, comme l'article) : masqué pour une
      société non inscrite dont le bail ne porte pas de code (voir Q-N1).
    - **Proposition à la création** seulement, une fois les codes chargés et le champ affiché, si l'utilisateur n'a rien
      choisi : `proposedLeaseVatCode`. Sans jeu installé ou avec deux codes au chiffre 230 : champ vide, la fiche
      s'enregistre.
    - **Aides sous le champ**, selon le code choisi : chiffre 230 → « Loyer exclu de la TVA (art. 21 LTVA) : la facture
      ne porte pas de TVA. » ; chiffre 205 → « Option (art. 22 LTVA) : exclue pour ce que le locataire affecte
      exclusivement à l'habitation. Kesh ne le vérifie pas. » (Kesh ne connaît pas l'affectation : il ne refuse pas, il
      le dit). Lues par `formBox` du code dans la liste.
    - **Avis de la fiche** : bail actif dont `vatCodeIssue` n'est pas `null` → un avis sous le champ (forme de l'avis
      actuel « taux désactivé », jetons `bg-badge-warning` / `text-badge-warning-text`, `data-testid="lease-vat-code-issue"`,
      relié par `aria-describedby`) au texte de `vatCodeIssueText`. L'avis suit la valeur **relue**, non le choix en
      cours : il disparaît après l'enregistrement d'un code sans avertissement. Le composant `Notice` de la charte n'a que
      le ton `erreur` : il n'est pas employé ici, et `components/ui` n'est pas modifié.
    - **Consultation** (lecture seule) : le code s'affiche par `VatCodeLabel` (ou le sélecteur désactivé, comme
      l'article en lecture) ; l'avis aussi.
    - Échec de lecture des codes : `notifyError` « Impossible de charger les codes TVA : rechargez la page. » (clé
      `leases-vat-codes-load-error`), sans bloquer l'enregistrement : la valeur relue part telle quelle.
    - Le `getVatRates`/`distinctVatRates` du formulaire disparaît.
14. **Liste** (`routes/(app)/leases/+page.svelte`) : la marque « Taux désactivé » est **remplacée** par un `StatusBadge`
    ton `warning`, libellé « Code TVA à revoir » (`leases-vat-issue-badge`), infobulle au texte de `vatCodeIssueText`,
    `data-testid="lease-vat-issue-{id}"`, pour tout élément dont `vatCodeIssue` n'est pas `null` (le serveur rend `null`
    pour un archivé). Le chargement des taux de la liste (l. 19, 28-29, 42-44, 78-95) disparaît : la liste ne lit plus
    que `GET /leases`. `vat-rates-appels.test.ts` perd les deux entrées des baux.

### Textes (quatre locales)

15. **Retirées** (×4) : les dix clés de l'état des lieux, et leur ligne de `textes_coherents.rs`. **Ajoutées** (×4),
    replis Svelte égaux à la valeur fr-CH : `leases-field-vat-code`, `leases-vat-code-excluded-help`,
    `leases-vat-code-option-help`, `leases-vat-issue-badge`, `leases-vat-issue-inactive`,
    `leases-vat-issue-not-registered`, `leases-vat-issue-year-not-set`, `leases-vat-issue-not-valid-for-method`,
    `leases-vat-codes-load-error`, `error-lease-vat-code-not-found`, `error-lease-vat-code-inactive`,
    `error-lease-vat-code-sale-expected`. Textes fr-CH proposés (à mesurer au langage clair) :
    - avis `inactive` : « Le code TVA de ce bail est désactivé. Choisissez-en un autre : sinon, Kesh ne préparera pas la
      facture de ce loyer. »
    - avis `not_registered` : « Ce code TVA impose la TVA, mais la société n'est pas inscrite à la TVA aujourd'hui. Kesh
      ne prépare pas de facture de loyer à une date où elle n'est pas inscrite. »
    - avis `year_not_set` : « Ce code TVA impose la TVA, mais l'année TVA en cours n'est pas réglée. Réglez-la dans les
      réglages de la TVA : sinon, Kesh ne préparera pas la facture de ce loyer. »
    - avis `not_valid_for_method` : « Ce code TVA ne vaut pas pour la méthode de décompte de l'année en cours. Choisissez
      un code valide pour cette méthode : sinon, Kesh ne préparera pas la facture de ce loyer. »
    - refus : « Ce code TVA est inconnu dans la société. » ; « Ce code TVA est désactivé : choisissez un code actif. » ;
      « Ce code TVA n'est pas un code de vente : un bail porte un code de vente ou hors champ. »
    Les gardes i18n (`i18n-keys.test.ts`, `lint-i18n-ownership`, `sitesTotal`) se recomptent depuis la source. Les
    phrases « Kesh ne préparera pas la facture » décrivent le lot de la 80-2a : voir Dev Notes (L9).

### Manuel

16. **Tâche « manuel »** — `factures-recurrentes.tex` § `sec:bail-compte-tva`, retitré « Choisir le compte du loyer et le
    code TVA » (le `\label` reste) : étape « Choisissez un code dans *Code TVA* (facultatif) » ; R542, R544, R545 et R553
    **remplacées**, R543 gardée et reformulée sur le code ; règles neuves numérotées à la suite du dernier `% R###` de la
    branche (relevé au T0). **Chaque règle visible** :
    - **quel code pour quel loyer** : logement (et toute location exclue) → le code de vente au chiffre 230 (« EXCLU » du
      jeu suisse) ; loyer imposé par option (art. 22 LTVA), bailleur inscrit → le code au chiffre 205 (« OPTION ») ;
      bailleur non inscrit → rien à imposer : le code au chiffre 230, ou aucun code ; ses factures ne portent ni TVA ni
      mention de TVA ;
    - une place de parc louée seule peut être imposable pour un bailleur inscrit : on pose le code de vente qui convient
      (R543) ;
    - l'option est exclue pour ce que le locataire affecte exclusivement à l'habitation ; Kesh ne le vérifie pas ;
    - **bail sans code** : le champ est facultatif ; une société non inscrite ne voit le champ que si le bail porte déjà
      un code ; quand la société est inscrite et que sa méthode exige un code, la **validation de la facture** refuse une
      ligne sans code et le dit ; on choisit alors le code dans la fiche, puis on refait le brouillon ;
    - **proposition** : à la création, Kesh propose le code de vente actif au chiffre 230 s'il est le seul ; sinon le champ
      reste vide ;
    - le code se contrôle à la création et quand il change ; un code désactivé depuis reste sur la fiche, avec
      l'avertissement ; la réactivation d'un bail ne recontrôle pas le code ;
    - **avertissements** : les quatre cas (code désactivé ; code qui impose la TVA, société non inscrite ; année TVA non
      réglée ; code non valide pour la méthode), jugés **au jour même** ; marque « Code TVA à revoir » dans la liste, avis
      sur la fiche ; rien ne bloque l'enregistrement ; une fin d'inscription future ne se voit qu'au lot du mois concerné ;
      un bail archivé n'en porte pas ;
    - **ce que fait le lot du mois** (phrases à retirer si la 80-2a sort de l'epic, L9) : le taux de la facture vient du
      code, à la date du loyer ; un bail dont le code est refusé à cette date (désactivé, imposé sans inscription, non
      valide pour la méthode) n'a pas de brouillon, et le compte rendu dit pourquoi ; un brouillon ne suit pas un
      changement de code de la fiche ;
    - un code porté par un bail est **employé** : il ne se supprime plus, son genre, son chiffre, sa catégorie et ses
      méthodes ne se modifient plus ; il se désactive (renvoi à `rapports-comptables.tex`, *Les codes employés*, dont la
      liste gagne « une fiche de bail ») ;
    - **qui peut faire quoi** : Comptable et Administrateur choisissent le code ; Consultation voit le code et
      l'avertissement ; seul l'Administrateur installe le jeu suisse (renvoi, sans redire) ;
    - Kesh ne calcule pas la correction de l'impôt préalable au début ou à la fin d'une option ;
    - **refus** (tableau `keshrefus`) : code inconnu, désactivé, pas un code de vente — avec leurs messages.
    Renvoyer au chapitre de la TVA pour les codes (`sec:codes-tva`, `sec:selecteur-code-tva`), sans les redire (une règle
    s'écrit une fois). Glossaire : rien de neuf attendu (« code TVA » y est ; à vérifier). PDF non commités ; `make fr`
    pour la compilation seulement.

### Tests rouges d'abord, et mutations

17. **Tests rouges** commités avant le code (un commit « test rouge ») ; chacun rougit sans le correctif :
    - `kesh-core` : matrice de `lease_vat_code_issue` et test de concordance (AC-9) ;
    - `kesh-db` (`leases_repository.rs`) : création et modification avec `vat_code_id` posé et `null` ; un `PUT` qui ne
      change que le code n'est pas un no-op (version + 1, audit) ; instantané `vatCodeId` ; `in_use_ids` contient le code
      d'un bail archivé ; `toute_cle_vers_vat_codes_est_triee` (rougit après la migration, avant `EMPLOIS`) ;
    - `kesh-api` (`leases_e2e.rs`, jeu suisse installé par `vat_codes::install_swiss_set_in_tx`, inscription et année
      posées par les aides de `tests/common/`) : `POST` sans code → `201`, `vatCodeId` et `vatCodeIssue` `null` ; avec
      `EXCLU` → `201`, `null` ; code d'achat → `400 VAT_SALE_CODE_EXPECTED`, `details.field = "vatCodeId"`, message du
      bail ; code désactivé → `400 VAT_CODE_INACTIVE` ; code d'une autre société → `400 VAT_CODE_NOT_FOUND` ; code
      désactivé **après** l'enregistrement : `PUT` qui le garde → `200` et `vatCodeIssue = "inactive"`, `PUT` qui passe à
      un autre code désactivé → `400` ; `OPTION` chez une société non inscrite → `201` et `"not_registered"` ; inscrite,
      année non réglée → `"year_not_set"` ; inscrite, méthode hors des méthodes du code (méthodes du code réduites dans
      le test) → `"not_valid_for_method"` ; bail archivé → `null`, réactivé → l'avertissement revient ; la liste porte le
      même `vatCodeIssue` que la fiche ; `inUse` du code ; audit `lease.created` avec `vatCodeId` ; un corps qui porte
      encore `vatRate` n'a pas d'effet. Les tests de `LEASE_VAT_RATE_INVALID` (l. 679-687, 855-881) sont retirés.
    - export, import (AC-4, AC-10) ; `textes_coherents.rs` ;
    - frontend : `lease-helpers.test.ts` (proposition : un code 230 actif → son id ; deux → `null` ; aucun → `null` ; un
      code 230 désactivé ou d'achat → ignoré ; texte des quatre avertissements ; place des trois refus) ; E2E
      `frontend/tests/e2e/leases.spec.ts` réécrit sur le code (création qui reçoit la proposition et son aide ; bail dont
      le code est désactivé par l'API → marque dans la liste, avis sur la fiche, enregistrement possible, changement de
      code qui fait disparaître l'avis) ; **le test crée et désactive son propre code** (`POST /vat-codes`), il ne touche
      à aucun code semé que d'autres specs partagent ; sélecteurs `data-testid`.
18. **Mutations** (protocole de la 80-1b : copie, mutation, `touch`, test, restauration, `touch` ; `npm run build` avant et
    après une mutation que seul l'E2E prouve) ; le Change Log nomme le test qui rougit et la commande :
    - **M-emploi** : `("leases", "vat_code_id")` retiré d'`EMPLOIS` ;
    - **M-ordre** : `not_valid_for_method` jugé avant `not_registered` (ou `inactive` après) ;
    - **M-change** : le code contrôlé à chaque `PUT` (le `PUT` qui garde un code désactivé doit rougir) ;
    - **M-archivé** : `vatCodeIssue` calculé pour un bail archivé ;
    - **M-proposition** : `proposedLeaseVatCode` qui prend le premier code au chiffre 230 au lieu de l'unique.

### Recette visuelle

19. Captures (thème clair ; base de démonstration jetable ; rien sur le NAS), rangées dans `kesh-gate-logs/e80/80-1c/`,
    jointes au Dev Agent Record et au prompt de la revue : fiche neuve d'une société inscrite avec la proposition « EXCLU »
    et son aide ; code `OPTION` choisi et son aide ; liste ouverte du sélecteur ; chacun des quatre avis sur la fiche ;
    liste avec la marque « Code TVA à revoir » et son infobulle ; fiche d'une société non inscrite sans code (champ
    masqué) et avec un code porté (champ visible) ; fiche vue par Consultation ; refus « code désactivé » (second onglet
    qui désactive le code entre le chargement et l'enregistrement) ; liste et fiche en allemand à 1280 px.

## Tâches

- [ ] **T0** : relevés : numéros de ligne de l'état des lieux ; dernier `% R###` du manuel ; code d'erreur du `DELETE`
  d'un code employé ; `deny_unknown_fields` absent de `LeaseRequest` ; aides de test d'inscription et d'année ; le jeu
  suisse dans la base de l'E2E ; `grep -rn "sameRate" frontend/src`. Vérifier que la migration n'est toujours pas
  publiée (`git ls-tree origin/main crates/kesh-db/migrations/ | grep leases` vide, aucun tag nouveau).
- [ ] **T1** : tests rouges (AC-17), commit.
- [ ] **T2** : migration, `migrations.sha384`, squash, audit d'idempotence, P6 consigné ; entité, dépôt, `EMPLOIS`,
  `backup.rs` (AC-1 à AC-4) ; gate complet (exception `kesh-db`), commit.
- [ ] **T3** : `kesh-core` (`lease_vat_code_issue`, concordance), routes, erreurs, export, guide de l'API (AC-5 à AC-11),
  commit.
- [ ] **T4** : écran, textes des quatre locales (AC-12 à AC-15), commit.
- [ ] **T5** : manuel (AC-16), liste de contrôle des règles au Change Log, commit.
- [ ] **T6** : mutations (AC-18), recette visuelle (AC-19).
- [ ] **T7** : gates complets, base remise à zéro avant (CLAUDE.md § *Base de gate*) : Rust (`fmt`, `build`, `clippy`,
  tests ; `scripts/gate-ci.sh`), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), **E2E complet** sous
  `LANG=fr_CH.UTF-8` sur une SPA reconstruite après la dernière restauration ; Dev Agent Record ; push de la seule branche
  `story/80-1c-code-tva-du-bail`.

## Dev Notes

- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test `kesh_<clé>` ; toute base qui a vu l'ancienne
  version de la migration se recrée (§ État des lieux).
- **Gate complet même en cours de boucle** : la fiche touche `crates/kesh-db/migrations/` et un repository (exception
  `kesh-db` du CLAUDE.md).
- **Ce que la 80-2a devra réécrire.** Dans le fichier d'epic, sa ligne « le taux de TVA du bail passe par la même
  vérification serveur que toute facture (`verify_vat_rates_against_db`, qui refuse un taux désactivé) … » ne vaut plus.
  Elle devient : le lot juge le **code** du bail à la date du loyer par la pré-passe existante
  (`vat_lines::pre_passe_par_positions`, rangs 1 à 4) ; code refusé à cette date (désactivé, non inscrit — Q3 —, non
  valide pour la méthode, catégorie sans taux à la date) → **pas de brouillon**, le bail entre au compte rendu avec le code
  d'erreur existant ; code admis → une ligne codée (code **saisi**), taux du code à la date ; bail sans code → une ligne à
  0 % sans code saisi, la proposition ordinaire de `main` joue, et le taux passe `ensure_rates_valid` à la date ;
  `VAT_CODE_REQUIRED` et `VAT_DOCUMENT_NOT_CODED` de la validation passent dans `failed[]` et la réponse du lot. Le
  fichier d'epic porte déjà cette réécriture (commit de cette fiche) ; la fiche 80-2a la reprendra.
- **Phrases qui décrivent le lot (L9, comme la 80-1b)** : les avis (« Kesh ne préparera pas la facture… ») et les règles
  du manuel sur le lot décrivent la 80-2a. Si la 80-2a sort de l'epic avant le tag, elles se retirent dans la même fiche
  de sortie (promesse fausse sinon).
- **Course assumée (cas rare sans effet sur les comptes)** : le code se contrôle dans une transaction courte avant
  l'écriture, comme pour l'article ; un code désactivé entre les deux s'enregistre et porte aussitôt l'avertissement
  `inactive` ; le lot le refuse. Ne pas le coder. De même : un code « employé » par un bail enregistré pendant qu'on
  modifie son genre dans un autre onglet.
- **Le cas (c) n'est tenu en entier qu'avec la story de correction du PDF** (colonne « TVA 0 % » d'une société non
  inscrite) : décision du Project Lead, hors de cette fiche. Le manuel de la 80-1c ne promet pas l'absence de colonne.
- **TDFN** : `OPTION` est valide pour les trois méthodes dans le jeu suisse (donnée modifiable) ; l'avertissement
  `not_valid_for_method` ne se lève donc aujourd'hui qu'avec un code dont on a retiré la méthode. Il suivra ce que fera
  l'Epic 86 (question C1).
- **Pas d'automatisme** : la proposition du code 230 se montre dans le champ, l'utilisateur la voit et peut la changer ;
  Kesh ne choisit jamais entre deux codes au même chiffre (champ vide).
- **Taille estimée** : une journée de travail d'agent (cinq modules, mais chacun par des gestes connus : patron de
  l'article, composant existant, dix clés remplacées par douze). **Signal de splitting** : une modification de production
  hors des cinq modules, ou un recyclage en validation, se déclare au Project Lead ; la coupe naturelle serait « serveur »
  (kesh-core, kesh-db, kesh-api, kesh-i18n) puis « écran ».

### Références

- Proposition : `kesh-gate-logs/e80/proposition-tva-baux.md` (§ 1 et 2.1).
- Fiches : `80-1a-fiche-de-bail.md` (F6, F11, F14), `80-1b-fiche-de-bail-ecran.md` (H1, L9, protocole des mutations).
- Code : voir l'état des lieux (chemins et lignes).
- CLAUDE.md : *Migration breaking policy* (P5-P8), *Base de gate*, *Recette visuelle*, *Règle de splitting préventif*,
  *Les cas rares s'écrivent*.

## Questions au Project Lead (neuves, nées de la rédaction)

- **Q-N1 — Affichage du champ chez une société non inscrite.** Le champ suit `showVatCodeField`, le prédicat de l'article
  et de la ligne de facture : masqué pour une société non inscrite dont le bail ne porte pas de code, visible dès qu'un code
  est porté. *Recommandation : oui* (même règle partout ; le cas (c) n'a rien à choisir, Q1 admet le bail sans code).
  *Variante* : toujours afficher le champ sur la fiche de bail, avec la proposition du code 230.
- **Q-N2 — Le code se contrôle-t-il seulement quand il change ?** La décision du 2026-12-06 contrôlait le **taux** à chaque
  `PUT`, même inchangé, parce qu'un taux désactivé aurait été facturé. Avec le code, le lot rejuge le code à la date du
  loyer (Q3) et l'avertissement `inactive` le signale (Q5). *Recommandation : contrôle à la création et quand le code
  change* (patron de l'article) ; sinon un code désactivé bloquerait toute modification du bail, contre Q5.
- **Q-N3 — Une quatrième valeur, `year_not_set`.** La facture distingue « hors inscription » et « année non réglée »
  (`motif` de `VAT_CODE_NOT_REGISTERED`). *Recommandation : oui*, deux textes (« pas inscrite » / « année non réglée »),
  le geste à faire n'étant pas le même. *Variante* : une seule valeur `not_registered`.
- **Q-N4 — Codes des refus de saisie.** *Recommandation : reprendre les codes existants* (`VAT_CODE_NOT_FOUND`,
  `VAT_CODE_INACTIVE`, `VAT_SALE_CODE_EXPECTED`) avec des messages propres au bail et `details.field = "vatCodeId"`,
  comme la proposition. *Variante* : des codes `LEASE_VAT_CODE_*`, homogènes avec les autres refus du bail.
- **Q-N5 — Un bail archivé ne porte pas d'avertissement** (`vatCodeIssue` `null`) ; réactivé, il le retrouve.
  *Recommandation : oui* (un archivé n'est pas facturé ; la liste masquait déjà la marque d'un archivé).

## Questions à faire relire par l'agent du contributeur

Celles de la proposition qui touchent cette story (C5, C6 et C7 vont à la 80-2a et à la story du PDF) :

- **C1.** L'Epic 86 refusera-t-il l'option en TDFN par la **donnée** (`OPTION` non valide pour `net_tax_rate`) ou par une
  **règle** (chiffre 205) ? Dans le second cas, quel prédicat de `kesh-core` le bail doit-il lire pour `not_valid_for_method` ?
- **C2.** `OPTION` et `EXCLU` sont-ils bien les codes à poser pour un loyer opté et un loyer exclu ? `OPTION` porte la seule
  catégorie `normal` : suffisant pour un bail ?
- **C3.** Proposer à la création du bail « l'unique code de vente actif au chiffre 230 » : cet emploi du chiffre vous
  convient-il, ou existe-t-il un prédicat à réutiliser ?
- **C4.** Le bail comme **emploi** d'un code (`EMPLOIS`), à l'égal de l'article : d'accord ? Il fige le genre, le chiffre,
  la catégorie et les méthodes du code.
- *(Ajout de cette fiche)* **C8.** `lease_vat_code_issue` lit les rangs 2 à 4 de `refus_de_ligne` par les prédicats publics
  et un test de concordance contre `controler_lignes` : préférez-vous exposer dans `kesh-core` une fonction publique
  « premier refus de fond d'un code à une date » que la facture et le bail appelleraient tous deux ? (Elle toucherait le
  code de la TVA, réservé : la fiche ne le fait pas sans votre accord.)

## Notes de version

- **Fiche de bail : le code TVA du loyer.** Chaque fiche de bail porte un code TVA facultatif — loyer exclu de la TVA,
  ou loyer imposé par option pour un bailleur inscrit —, repris sur ses factures de loyer. Kesh propose le code « exclu »
  à la création. La fiche et la liste avertissent quand le code ne convient plus : code désactivé, société non inscrite
  ou année TVA non réglée, méthode de décompte incompatible.

## Change Log

- 2026-12-24 — Fiche rédigée par `bmad-create-story` (Opus 5.5), sans interaction, sur `da46e30cb`. Décisions du Project
  Lead du 2026-12-24 écrites telles quelles ; cinq questions neuves (Q-N1 à Q-N5) ; C1 à C4 et C8 pour l'agent du
  contributeur. Fichier d'epic mis à jour dans le même commit (story 80-1c au tableau, ordre, Q-E4 remplacée, ligne de la
  80-2a réécrite). `sprint-status.yaml` non touché (l'orchestrateur l'inscrit). Validation P1 à ouvrir.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
