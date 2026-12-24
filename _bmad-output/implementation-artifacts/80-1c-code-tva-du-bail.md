# Story 80-1c : le code TVA du bail

Status: ready-for-dev

*Rédigée le 2026-12-24 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `da46e30cb` (reprise de
`main` v0.29.0 faite). Source : la proposition `kesh-gate-logs/e80/proposition-tva-baux.md` (variante simple, § 2.1) et
les décisions du Project Lead du 2026-12-24 ci-dessous. Elle remplace la décision Q-E4 du 2026-12-05 (fichier d'epic) et
F6 de la 80-1a (« la fiche porte un taux »), et, par la réponse à Q-N2, la décision du 2026-12-06 (taux contrôlé à
chaque `PUT`). Validation : passes 1 et 2 faites et remédiées le 2026-12-24, passe 3 due (ciblée sur l'AC-13).
Réponses du Project Lead du 2026-12-24 aux Q-N1 à Q-N6 reportées ; **Q-N7 reste ouverte** : tant qu'elle l'est, **seul
le T1** (tests rouges) peut avancer (§ *Ce qui attend Q-N7*).*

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
  facture —, **sans réécrire le reste du formulaire**. Cette autre story est la **80-1d** (issue #2219), qui passe
  **après** la 80-1c, jamais en parallèle : elle réécrit le même `LeaseForm.svelte`.
- **Hors de cette fiche, suite** : l'absence de toute mention de TVA au PDF et à l'écran d'une facture d'une société hors
  inscription est la story de l'issue **#2218** (P2, milestone v0.30.0). La 80-1c n'en promet rien.
- **Q-N1 à Q-N5 (réponses du 2026-12-24)** : oui aux cinq recommandations — champ masqué pour la seule société sans
  inscription, un bail opté restant modifiable après une radiation ; code contrôlé à la création et au changement
  seulement (remplace la décision du 2026-12-06) ; avertissement distinct « année non réglée » (`year_not_set`) ; codes
  d'erreur de TVA existants, textes propres au bail ; aucun avertissement sur un bail archivé ou terminé. Le détail est
  écrit à chaque question.
- **Q-N6 (réponse du 2026-12-24)** : oui à la recommandation — une phrase au manuel dans la 80-1c (société inscrite
  dont l'année TVA n'est pas réglée) ; le **refus du loyer à la création des factures**, tant que l'année n'est pas
  réglée, est à la **80-2a** (aucun code ici). **Q-N7 reste ouverte** (§ *Questions au Project Lead*, *Ce qui attend
  Q-N7*).

### Vocabulaire de l'inscription (validation, passe 1, M2)

Deux expressions, deux sens, jamais l'une pour l'autre dans la fiche ni au manuel :

- **« société sans inscription »** : elle n'a saisi **aucune** inscription à la TVA, ni passée, ni en cours, ni future
  (`registrations` vide ; `registrationOf` rend `not_registered`, `features/accounts/vat-default.ts` l. 50-58). C'est
  la seule qui **masque le champ** du code (si le bail n'en porte pas).
- **« société non inscrite au jour même »** : aucune inscription ne couvre le jour de Zurich (motif `HorsInscription`).
  Elle peut avoir une inscription passée (radiée) ou future : elle **voit le champ**, et un code qui impose la TVA
  porte l'avertissement `not_registered`.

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
  2026-12-06, remplacée par la réponse à Q-N2 du 2026-12-24 : la 80-1c retire ce contrôle) ; doc du `PUT` l. 496-502 ; doc de la réactivation l. 567-568 (« ni le taux »).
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
  deux fichiers des baux appellent `getVatRates` : ils en sortent) ; `components/ui/formulaires-inventory.test.ts`
  (relu en validation, passe 1) : `LeaseForm.svelte` est à la table `SELECTS_BRUTS` (l. 67, motif `BAUX`, constante
  l. 49) parce qu'il écrit **un seul** `<select>` brut, celui du taux (`LeaseForm.svelte` l. 584-599). La 80-1c le
  remplace par `VatCodeSelect` : le fichier n'écrit plus de `<select>`, et le test « toute ligne de la table écrit encore
  un `<select>` brut » (l. 247-250) **rougit** tant que la ligne reste. La 80-1c retire donc la ligne l. 67, la
  constante `BAUX` devenue sans emploi (l. 49), et recompte le total (« 48 lignes (49 fichiers…) », l. 258-262 :
  **47 lignes, 48 fichiers à `<select>` brut au relevé, moins l'exempté**), commentaire de la l. 258 complété
  (« − `LeaseForm.svelte` (Story 80-1c) »). Les champs de date et la pagination du formulaire restent à la 80-1d.

### Textes, guide de l'API, manuel

- **Dix clés par locale** portent le taux (quatre catalogues) : `error-lease-vat-rate-invalid` (fr-CH l. 359),
  `leases-vat-disabled-badge`, `leases-vat-disabled-tooltip` (l. 6927-6928), `leases-field-vat-rate`,
  `leases-vat-choose`, `leases-vat-disabled-notice`, `leases-vat-exempt-help` (l. 6974-6977), `leases-err-choose-rate`
  (l. 6992), `leases-err-vat-unavailable`, `leases-vat-load-error` (l. 6996-6997). Garde des messages d'erreur :
  `crates/kesh-api/tests/textes_coherents.rs` l. 1280 (`error-lease-vat-rate-invalid`).
- `docs/api-external.md` § *Fiches de bail* (relu en passe 1 : l. 2478-2509) : présentation (« le taux de TVA »,
  l. 2478), élément de liste (`vatRate`, l. 2480), corps (`vatRate`, l. 2484), table des refus (`LEASE_VAT_RATE_INVALID`,
  l. 2498), paragraphe « Ce qui se contrôle au `PUT` » (l. 2505 : taux contrôlé à chaque `PUT`, ordre des refus,
  réactivation) ; export `leases.csv` (`vat_rate`, l. 2509) ; codes employés `inUse` (l. 2787-2791, à relever au T0).
- Manuel : `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` (relu en passe 1, `grep -n -iE "taux|TVA"`) :
  procédure de création l. 20 (« Choisissez le *Compte du loyer* et le *Taux de TVA* ») ; § *Choisir le compte du loyer
  et la TVA* (`sec:bail-compte-tva`, l. 85-120 : concept l. 89 « Le taux de TVA s'applique à ces factures », étape
  l. 95 « Choisissez un taux », R542 à R545, refus R553) ; R575 l. 198 (« Kesh contrôle le locataire et le compte
  seulement s'ils changent ») ; l. 11 et le glossaire (`annexes.tex` l. 32, « le compte et la TVA ») restent vrais.
  `rapports-comptables.tex` § *Les codes employés* (l. 890-895, liste des emplois, sans le bail) ; sélecteur
  `sec:selecteur-code-tva` (l. 859).

## Modules touchés (règle de splitting préventif)

**Cinq modules de production**, à la borne (« plus de cinq » découpe), sans la dépasser :

1. `kesh-core` — la fonction pure `lease_vat_code_issue` (`kesh-core/src/leases/`, domaine des baux, posé par la 80-1a) ;
2. `kesh-db` — migration, entité, dépôt, `EMPLOIS`, commentaires de `backup.rs`, squash, `migrations.sha384` ;
3. `kesh-api` — `routes/leases.rs`, `errors.rs`, `exports/csv_tables.rs` ;
4. `kesh-i18n` — catalogues des quatre locales ;
5. `frontend/src/lib/features/leases` — types, helpers, `LeaseForm`.

Ne comptent pas : les pages `routes/(app)/leases/` (pas un domaine, même lecture que la 80-1b) ; les tests d'autres
domaines (`vat-rates-appels.test.ts`, `components/ui/formulaires-inventory.test.ts` : des tests, non du code de
production) ; le manuel et le guide de l'API. **Employés tels quels, sans modification** :
`VatCodeSelect`, `VatCodeLabel`, `CodesALaDate`, `codesDeVente`, `showVatCodeField`, `getVatSettings`, `StatusBadge`,
et le patron de l'article `vatDefaultShown` / `registrationOf` (`features/accounts/vat-default.ts` l. 50-77), importés,
jamais recopiés (DRY).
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
   (nombre ou `null`) au lieu de `"vatRate"`, et, à côté, **`"vatCode"`**, le code court (colonne de `vat_codes` à
   relever au T0 ; `null` sans code), lu par la jointure de lecture comme `contactName` à côté de `contactId`
   (`repositories/leases.rs` l. 64-67 ; validation, passe 1, L7) — `lease.created`, `lease.updated`
   (`before`/`after`), `lease.archived`, `lease.reactivated`. La doc de `create` dit « le locataire et le code TVA se
   contrôlent à la route ».
3. **Le bail est un emploi du code.** `("leases", "vat_code_id")` entre à `EMPLOIS` (commentaire « Story 80-1c ») :
   `toute_cle_vers_vat_codes_est_triee` repasse au vert ; `inUse` d'un code porté par un bail vaut `true` ; un `DELETE`
   de ce code est refusé comme pour un article (`409 VAT_CODE_IN_USE`, `repositories/vat_codes.rs` l. 373, relu en
   passe 1) ; son genre, son chiffre, sa
   catégorie et ses méthodes ne se modifient plus. Un bail **archivé** compte aussi (la clé existe toujours).
4. **Sauvegarde et import.** `leases` reste avant `vat_codes` dans `TABLES_TO_TRUNCATE` ; commentaires de `leases` et de
   `vat_codes` complétés. L'aller-retour d'une sauvegarde garde `vat_code_id` (test d'`admin_full_import_e2e.rs`,
   `full_import_round_trip_keeps_leases_and_rents`, étendu à un bail codé et un bail sans code).

### API (contrat non publié : ni rupture, ni ⚠️)

5. **Corps.** `vatRate` disparaît ; **`vatCodeId`** (entier, facultatif, `null` admis) le remplace. Absent ou `null` au
   `PUT` : il s'efface (remplacement complet, comme l'article, D5 de la 85-4a ; version + 1 et audit `before`/`after`
   quand le bail portait un code) ; le guide le dit, et dit qu'un client qui modifie une fiche **renvoie toujours le code
   qu'il a lu** (l'écran le fait, AC-13). Un client qui enverrait encore
   `vatRate` le voit ignoré (l'extracteur n'a pas `deny_unknown_fields` : à vérifier au T0 et à écrire). Le message de
   l'extracteur (l. 120-124) nomme `vatCodeId`.
6. **Contrôle du code**, par `vat_lines::controler_code_de_vente(…, None, true)` dans une transaction courte (patron de
   `code_et_taux_de_l_article`, sans la partie « taux ») : à la **création** si un code est posé, et au **`PUT` seulement
   si le code change** vers une valeur non nulle (patron de l'article ; Q-N2, réponse du Project Lead du 2026-12-24, qui
   remplace la décision du 2026-12-06). Refus, **codes existants** et
   `details { field: "vatCodeId", vatCodeId }` : `400 VAT_CODE_NOT_FOUND` (inconnu ou d'une autre société), `400
   VAT_CODE_INACTIVE` (désactivé), `400 VAT_SALE_CODE_EXPECTED` (pas un code de vente) — Q-N4, réponse du 2026-12-24.
   Messages **propres au bail**
   (trois clés `error-lease-vat-code-*`, § Textes), jamais ceux de l'article : variante `LeaseError::VatCode(…)` qui
   porte le refus de `kesh-db` et le rend avec ces messages. **Aucun refus sur l'inscription ni la méthode** à la saisie
   (Q2). `LeaseError::VatRateInvalid`, `LEASE_VAT_RATE_INVALID` et `check_vat_rate` disparaissent, avec l'import de
   `vat_rates` et de `Juridiction` s'ils ne servent plus. **Course de suppression** (L8) : un code supprimé entre le
   contrôle et l'écriture heurte la clé étrangère (1452, traduite en `DbError::ForeignKeyViolation`,
   `kesh-db/src/errors.rs` l. 4013-4014) ; la réponse qu'en tire la route se relève au T0 et s'écrit ici comme angle
   mort assumé (cas rare : rien n'est écrit, la clé refuse) — pas de code neuf pour elle.
7. **Ordre des refus** — `POST` : règles de `kesh-core`, locataire, **code**, compte du loyer (transaction du dépôt).
   `PUT` : `404`, `409 LEASE_ARCHIVED`, `409` version, règles, locataire s'il change, **code s'il change**, compte s'il
   change. La réactivation ne recontrôle ni le locataire, ni le compte, ni le code.
8. **`vatCodeIssue`**, champ calculé à la lecture, sur chaque élément de `GET /leases`, sur `GET /leases/{id}` et dans la
   réponse des quatre écritures. Valeurs : `"inactive"`, `"not_registered"`, `"year_not_set"`,
   `"not_valid_for_method"`, ou `null`. Règle (une seule écriture, la fonction pure de `kesh-core`
   `lease_vat_code_issue(code: Option<&CodeLu>, statut: &StatutTva, facturable: bool) -> Option<LeaseVatCodeIssue>`),
   jugée **au jour de Zurich** (`state.horloge.aujourd_hui()`, comme `state`), **dans l'ordre des rangs 2 à 4 de la
   facture** :
   - bail non facturable, ou bail sans code → `null`. **Non facturable** = archivé, ou terminé (`state` `ended` au jour
     de Zurich) — Q-N5, réponse du 2026-12-24 ; un bail à venir (`upcoming`) reste facturable. Un archivé n'est pas
     facturé ; réactivé, il retrouve son avertissement ;
   - code désactivé → `inactive` ;
   - date non assujettie et code qui exige l'assujettissement (`exige_l_assujettissement`) → `not_registered`
     (motif `HorsInscription`) ou `year_not_set` (motif `AnneeNonReglee`) — Q-N3, réponse du 2026-12-24 ;
   - date assujettie et `!code.methods.contains(reglage.method)` → `not_valid_for_method` ;
   - sinon `null`.
   Un code `EXCLU` (sans catégorie) ne porte donc aucun avertissement chez une société non inscrite au jour même ;
   `OPTION` porte `not_registered` dès que la société n'est pas inscrite au jour même. **Bornes du jour** : une
   inscription finie hier rend `not_registered` ; une inscription qui finit aujourd'hui rend `null` (prédicat de
   `status_at_on`, `registeredTo` ≥ jour). **Angles morts écrits, non codés** (L4, M6) : (i) le lot refusera aussi un
   code dont la catégorie n'a pas de taux à la date du loyer ; `vatCodeIssue` ne le dit pas ; (ii) l'avertissement se
   juge au jour même, non à la date du loyer : une fin d'inscription future, ou l'année TVA suivante non réglée (lot de
   janvier préparé en décembre), ne se voit pas ici ; (iii) un bail `EXCLU` (ou sans code) d'une société inscrite dont
   l'année n'est pas réglée ne porte aucun avertissement, et la facture se validerait sans code (règle de l'Epic 85,
   `service_documents_codes`, `kesh-core/src/accounting/vat_lines_documents.rs` l. 203-217) : Q-N6, réponse du Project
   Lead du 2026-12-24 — `vatCodeIssue` n'en dit rien (la concordance de l'AC-9 tient) ; le manuel le dit en une phrase
   (AC-16) et le **lot de la 80-2a refusera** le loyer d'une date couverte par une inscription dont l'année n'est pas
   réglée, quel que soit le code (renvoi à la 80-2a, aucun code ici). **Lecture** :
   une seule lecture du statut et une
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
    adaptés. Le nombre de fichiers et de tables de l'export ne change pas. Le compteur des colonnes `DECIMAL` exportées
    (`exports_global_e2e.rs` l. 3598, recompté depuis `information_schema`, qui compte `leases.vat_rate`) passe de
    `(53, 33, 17, 3)` à **`(52, 33, 16, 3)`**, commentaire l. 3595-3597 complété (« Story 80-1c : − `leases.vat_rate` »).
11. **Guide de l'API** (`docs/api-external.md`) : § *Fiches de bail* réécrit sur le code (présentation, élément de liste
    `vatCodeId` et `vatCodeIssue` avec ses valeurs et son jour de jugement, corps, table des refus — la ligne
    `LEASE_VAT_RATE_INVALID` remplacée par les trois codes de vente avec `details`, paragraphe du `PUT`, ordre des refus,
    réactivation) ; `leases.csv` (`vat_code_id`) ; § codes employés (l. 2787-2791) : « *depuis la v0.30.0*, aussi s'il
    est porté par une fiche de bail (`leases.vat_code_id`), archivée comprise ». Le § garde « *Depuis la v0.30.0* (ajout
    sans rupture) ».

### Écran

12. **Types et helpers.** `vatRate` remplacé par `vatCodeId: number | null` (liste, fiche, corps) et `vatCodeIssue:
    LeaseVatCodeIssue | null` (liste, fiche), type fermé des quatre valeurs. La section (e) de `lease-helpers.ts` est
    remplacée par : `proposedLeaseVatCode(codes)` (l'identifiant de l'**unique** code **actif** de genre `sale` — non
    `outside` —, de juridiction suisse et de chiffre **230**, lu par `formBox` et genre — jamais par le nom ; sinon
    `null`) ; les chiffres 230 et 205 sont des constantes nommées de `features/leases` (`CHIFFRE_LOYER_EXCLU`,
    `CHIFFRE_LOYER_OPTION` ; L9) ; **`vatCodeIdToSend({ shown, chosen, stored })`** (M4) : le champ affiché → le choix
    en cours ; le champ masqué, ou les codes en vol ou illisibles → **le code relu** (`stored`), jamais `null` à sa
    place (le `PUT` effacerait le code d'un bail opté, AC-5) ; `vatCodeIssueText(issue)` (la clé et le
    repli de chacune des quatre valeurs, exhaustif sur le type) ; **`leaseVatCodeShown(codes, settings, stored)`**
    (validation, passe 2, L1 et L2) : `vatDefaultShown` appelé sur la lecture des codes **filtrée par `codesDeVente`**
    (pending et failed passent tels quels), pour que « au moins un code actif » s'entende d'un code **de vente** — une
    société qui n'aurait que des codes d'achat actifs ne voit pas un sélecteur vide ; `refusalPlace` place
    `VAT_CODE_NOT_FOUND`, `VAT_CODE_INACTIVE`, `VAT_SALE_CODE_EXPECTED` sous la clé de champ **`vat-code`** (et non
    `vatCodeId`) : l'`id` du champ rendu par `VatCodeSelect` est `lease-f-vat-code` (AC-13), et `focusFirst`
    (`lease-f-<clé>`) et `fieldError('vat-code')` (`lease-e-vat-code`) suivent la convention du formulaire
    (`lease-helpers.ts` l. 222, `LeaseForm.svelte` l. 238-250) sans autre code. `validateLeaseForm` n'exige plus rien de la TVA
    (champ facultatif) ; `sameRate`, `isRateDisabled`, `fieldVatValue`, `showVatNotice`, `vatChoiceMissing`,
    `initialCreateVat`, `rowRateDisabled` et la valeur `'vat-unavailable'` disparaissent s'ils ne servent plus
    (`sameRate` sert peut-être ailleurs : grep).
13. **Formulaire** (`LeaseForm`, section *Comptabilisation*) : le sélecteur de taux est remplacé par **`VatCodeSelect`**,
    au patron de l'article (`products/+page.svelte` l. 989-997) : `bind:value={form.vatCodeId}`,
    `stored={lease?.vatCodeId ?? null}`, `codes` = `codesDeVente` de la liste de `CodesALaDate` (`chargerParDefaut()`),
    `accountType="Revenue"`, `jurisdiction={JURIDICTION_SUISSE}`, **`idPrefix="lease-f"`** — `VatCodeSelect` y ajoute
    `-vat-code` (`VatCodeSelect.svelte` l. 89) : l'`id` et le `data-testid` du champ valent **`lease-f-vat-code`**
    (validation, passe 2, M1) —, libellé « Code TVA (facultatif) », **`hint`** = l'aide du code choisi (ci-dessous).
    Le reste du formulaire n'est pas réécrit (pas de passage à `FormField` : autre story). `VatCodeSelect` est employé
    **sans modification** (§ *Modules*).
    - **Affichage** du champ par `leaseVatCodeShown` (AC-12), qui appelle `vatDefaultShown` / `showVatCodeField`,
      patron de l'article (`carriesCode` = un code est porté par le bail relu ; `hasActiveCode` = au moins un code
      actif **parmi les codes de vente** (`codesDeVente`) ; `registration` =
      `registrationOf(getVatSettings)`, **une inscription de toute période suffit**) : masqué pour une **société sans
      inscription** (§ *Vocabulaire*) dont le bail ne porte pas de code, et tant que les codes sont en vol ou en échec ;
      affiché pour une société radiée ou inscrite pour une date future, et dès qu'un code est porté (Q-N1, réponse du
      2026-12-24 : un bail opté reste modifiable après une radiation).
    - **Corps envoyé** : `vatCodeId` = `vatCodeIdToSend` (AC-12) ; à la création, champ masqué → `null` (rien n'est
      relu).
    - **Proposition à la création** seulement, une fois les codes chargés et le champ affiché, si l'utilisateur n'a rien
      choisi : `proposedLeaseVatCode`. Sans jeu installé ou avec deux codes au chiffre 230 : champ vide, la fiche
      s'enregistre.
    - **Aides sous le champ**, passées par la prop **`hint`** de `VatCodeSelect` (le seul texte que le composant relie
      au champ par `aria-describedby`, l. 260-262 et 317), selon le code choisi : chiffre 230 → « Loyer exclu de la TVA (art. 21 LTVA) : la facture
      ne porte pas de TVA. » ; chiffre 205 → « Option (art. 22 LTVA) : exclue pour ce que le locataire affecte
      exclusivement à l'habitation. Kesh ne le vérifie pas. » (Kesh ne connaît pas l'affectation : il ne refuse pas, il
      le dit). Lues par `formBox` du code dans la liste.
    - **Avis de la fiche** : bail actif dont `vatCodeIssue` n'est pas `null` → un avis rendu **sous le composant**
      (forme de l'avis actuel « taux désactivé », jetons `bg-badge-warning` / `text-badge-warning-text`,
      `data-testid="lease-vat-code-issue"`) au texte de `vatCodeIssueText`. L'avis suit la valeur **relue**, non le
      choix en cours : il disparaît après l'enregistrement d'un code sans avertissement. Le composant `Notice` de la
      charte n'a que le ton `erreur` : il n'est pas employé ici, et `components/ui` n'est pas modifié.
    - **Écart d'accessibilité assumé** (validation, passe 2, M1) : `VatCodeSelect` n'a ni prop `describedBy` ni
      `aria-invalid` (props l. 39-68) et ne se modifie pas ici (§ *Modules*). L'avis et le message de refus
      (`fieldError('vat-code')`) se rendent donc sous le composant **sans** `aria-describedby` ni `aria-invalid` sur le
      champ : le refus reçoit le focus (`focusFirst`, `id` `lease-f-vat-code`) et s'annonce par son `role="alert"`, mais
      n'est pas relié au champ, à la différence du sélecteur de taux qu'il remplace. L'écart se joint à l'écart **E-7**
      de la fiche 80-1d (avis d'attention hors `Notice`), dont l'issue est à ouvrir par l'orchestrateur ; la variante
      — une prop `describedBy` / `invalid` sur `VatCodeSelect`, demandée au contributeur — ferait attendre la story.
    - **Consultation** et fiche archivée (lecture seule) : le code s'affiche par **`VatCodeLabel`** (L13 ; pas de
      sélecteur désactivé) ; l'avis aussi, au même texte (choix assumé, L6 : précédent de l'avis « taux désactivé »
      actuel ; l'avis dit ce qu'il faut faire, qu'un Comptable fera).
    - Échec de lecture des codes, en écriture seulement : `notifyError` « Impossible de charger les codes TVA :
      rechargez la page. » (clé `leases-vat-codes-load-error`) ; jamais en lecture seule (règle actuelle de
      `shouldNotifyVatError`, `lease-helpers.ts` l. 413-421, reprise) ; l'enregistrement n'est pas bloqué : le champ
      est masqué et le code relu part tel quel (`vatCodeIdToSend`).
    - Le `getVatRates`/`distinctVatRates` du formulaire disparaît, et avec lui le seul `<select>` brut du fichier :
      la ligne `LeaseForm.svelte` sort de la table `SELECTS_BRUTS` de `formulaires-inventory.test.ts`, la constante
      `BAUX` aussi, et le total passe de 48 à 47 (§ *État des lieux*, *Écran*).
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
    - avis `not_registered` : « Ce code TVA impose la TVA, mais la société n'est pas inscrite à la TVA aujourd'hui.
      Tant qu'elle ne l'est pas, Kesh ne préparera pas la facture de ce loyer. » (validation, passe 2, L8 : la phrase
      ne vaut que pour ce bail, un bail `EXCLU` ou sans code étant facturé)
    - avis `year_not_set` : « Ce code TVA impose la TVA, mais l'année TVA en cours n'est pas réglée. Réglez-la dans les
      réglages de la TVA : sinon, Kesh ne préparera pas la facture de ce loyer. »
    - avis `not_valid_for_method` : « Ce code TVA ne vaut pas pour la méthode de décompte de l'année en cours. Choisissez
      un code valide pour cette méthode : sinon, Kesh ne préparera pas la facture de ce loyer. »
    - refus : « Ce code TVA est inconnu dans la société. » ; « Ce code TVA est désactivé : choisissez un code actif. » ;
      « Ce code TVA n'est pas un code de vente : un bail porte un code de vente ou hors champ. »
    Les gardes i18n (`i18n-keys.test.ts`, `lint-i18n-ownership`, `sitesTotal`) se recomptent depuis la source. Deux
    autres gardes de textes bougent (validation, passe 2, L4) : `crates/kesh-api/tests/textes_coherents.rs`
    (`les_replis_rust_suivent_le_catalogue`, l. 1264-1280) perd la ligne `error-lease-vat-rate-invalid` et **gagne**
    les trois clés `error-lease-vat-code-*`, et son commentaire « les 22 clés des refus de la fiche de bail » passe à
    **24** (22 − 1 + 3) ; `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`, qui relève les fonctions de libellé
    par leur nom (`*Label`, `*Text`, `*Display`), gagne `vatCodeIssueText` (+ 1, `conforme` + 1) — aucun helper du
    taux retiré ne porte un tel nom ; total recompté par la garde (263 au relevé de la l. 706). Les
    phrases « Kesh ne préparera pas la facture » décrivent le lot de la 80-2a : voir Dev Notes (L9).

### Manuel

16. **Tâche « manuel »** — `factures-recurrentes.tex`, **tous les sites** relevés en passe 1 (§ *État des lieux*) :
    l. 20 (procédure de création : « Choisissez le *Compte du loyer* et, s'il s'affiche, le *Code TVA* ») ; § 
    `sec:bail-compte-tva`, retitré « Choisir le compte du loyer et le code TVA » (le `\label` reste), concept l. 89
    (« Le code TVA dit comment ces factures traitent la TVA »), étape l. 95 « Choisissez un code dans *Code TVA*
    (facultatif) » ; R542, R544, R545 et R553 **remplacées**, R543 gardée et reformulée sur le code ; **R575** (l. 198)
    complétée : « Kesh contrôle le locataire, le compte et le code TVA seulement s'ils changent » (la règle s'écrit une
    fois : la règle neuve « le code se contrôle… » ci-dessous renvoie à R575 au lieu de la redire) ; règles neuves
    numérotées à la suite du dernier `% R###` de la branche (relevé au T0 sur tout `docs/manual/fr/` ; R1913 en passe 1). Au T5, grep de
    propagation sur tout `docs/manual/fr/` et `docs/api-external.md` : `grep -rn -iE "taux de TVA|vat_rate|vatRate"`,
    puis `grep -n -iE "taux" factures-recurrentes.tex` ; chaque site qui parle du bail est traité, les autres (taux de
    référence, taux des articles) se déclarent au Change Log. **Chaque règle visible** :
    - **quel code pour quel loyer** : logement (et toute location exclue) → le code de vente au chiffre 230 (« EXCLU » du
      jeu suisse) ; loyer imposé par option (art. 22 LTVA), bailleur inscrit → le code au chiffre 205 (« OPTION ») ;
      **bailleur non inscrit** (cas c), deux situations (§ *Vocabulaire*) : une **société sans inscription** ne voit pas le
      champ (règle écrite à la puce *bail sans code*, ici un renvoi) ; une société **non inscrite au jour même** mais qui
      a une inscription passée ou future voit le champ et pose le code au chiffre 230, ou aucun code (renvoi à la puce
      *avertissements* pour un code qui impose la TVA). Dans les deux cas, ses factures de loyer **ne portent pas de
      montant de TVA**. Le manuel ne dit rien de plus sur la présentation de la facture (colonne ou mention de TVA au PDF) :
      c'est l'objet de la story de l'issue #2218 (v0.30.0), qui l'écrira ;
    - **méthode de décompte** (M5) : « Kesh ne vérifie pas que votre méthode de décompte permet l'option : dans le jeu
      suisse, le code au chiffre 205 vaut pour les trois méthodes. » ; pour l'avertissement « méthode », renvoi à la
      puce *avertissements*, qui porte la règle ;
    - **année TVA de la date du loyer** (M6 ; Q-N6, réponse du Project Lead du 2026-12-24) : « Réglez l'année TVA
      avant de préparer le lot de son premier mois (en décembre, l'année suivante). » ; et, **phrase du lot** (L9, à
      recontrôler contre la fiche 80-2a) : « Une société inscrite dont l'année TVA n'est pas réglée n'obtient aucune
      facture de loyer pour une date de cette année, quel que soit le code du bail : le compte rendu du lot lui demande
      de régler l'année. » Le refus est codé par la 80-2a, non ici ;
    - **loyer hors taxe ou TVA comprise** (M7) : une phrase (phrase du lot, L9), qui **attend Q-N7, ouverte** : rien
      n'en est écrit tant qu'elle n'est pas répondue (sous-tâche du T5) ;
    - une place de parc louée seule peut être imposable pour un bailleur inscrit : on pose le code de vente qui convient
      (R543) ;
    - l'option est exclue pour ce que le locataire affecte exclusivement à l'habitation ; Kesh ne le vérifie pas ;
    - **bail sans code** (puce qui porte la règle d'affichage) : le champ est facultatif ; une société sans inscription
      (aucune inscription saisie, passée, en cours ou future) ne voit le champ que si le bail porte déjà un code ; ce que
      devient la facture d'un bail sans code est une **phrase du lot** (validation, passe 2, L6 ; L9), à recontrôler
      contre la fiche 80-2a avant d'être écrite : un brouillon sans code reçoit d'abord la proposition ordinaire (code
      par défaut du compte de produit, proposition § 1.2), et la validation ne refuse une ligne restée sans code que
      quand la société est inscrite à la date de la facture et que sa méthode exige un code (méthode effective,
      contre-prestations convenues ; L11) ;
    - **proposition** : à la création, Kesh propose le code de vente actif au chiffre 230 s'il est le seul ; sinon le champ
      reste vide ;
    - le code se contrôle à la création et quand il change (renvoi à R575) ; un code désactivé depuis reste sur la
      fiche, avec l'avertissement ; la réactivation d'un bail ne recontrôle pas le code ;
    - **avertissements** (puce qui porte ces règles) : les quatre cas (code désactivé ; code qui impose la TVA, société
      non inscrite au jour même ; année TVA en cours non réglée ; code dont les méthodes, choisies à sa création,
      n'incluent pas celle de l'année), jugés **au jour même** ;
      marque « Code TVA à revoir » dans la liste, avis sur la fiche ; rien ne bloque l'enregistrement ; une fin
      d'inscription future, ou une année suivante non réglée, ne se voit qu'au lot du mois concerné ; un bail archivé
      ou terminé n'en porte pas (Q-N5) ;
    - **ce que fait le lot du mois** (phrases à retirer si la 80-2a sort de l'epic, L9) : le taux de la facture vient du
      code, à la date du loyer ; un bail dont le code est refusé à cette date (désactivé, imposé sans inscription, non
      valide pour la méthode) n'a pas de brouillon, et le compte rendu dit pourquoi ; de même d'une année TVA non réglée
      (puce *année TVA*, Q-N6) ; un brouillon ne suit pas un changement de code de la fiche ;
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

17. **Tests rouges** commités avant le code (un commit « test rouge ») ; chacun rougit sans le correctif. Pour un champ
    renommé (`vatRate` → `vatCodeId`), le « rouge » est une **erreur de compilation** : le Change Log le dit, et
    « rougit » se réserve aux comportements (L12).
    - `kesh-core` : matrice de `lease_vat_code_issue` et test de concordance (AC-9) ;
    - `kesh-db` (`leases_repository.rs`) : création et modification avec `vat_code_id` posé et `null` ; un `PUT` qui ne
      change que le code n'est pas un no-op (version + 1, audit) ; instantané `vatCodeId` ; `in_use_ids` contient le code
      d'un bail archivé ; `toute_cle_vers_vat_codes_est_triee` (rougit après la migration, avant `EMPLOIS`) ;
    - `kesh-api` (`leases_e2e.rs`, jeu suisse installé par `vat_codes::install_swiss_set_in_tx`, inscription et année
      posées par les aides de `tests/common/`) : `POST` sans code → `201`, `vatCodeId` et `vatCodeIssue` `null` ; avec
      `EXCLU` → `201`, `null` ; code d'achat → `400 VAT_SALE_CODE_EXPECTED`, `details.field = "vatCodeId"`, message du
      bail ; code désactivé → `400 VAT_CODE_INACTIVE` ; code d'une autre société → `400 VAT_CODE_NOT_FOUND` ; code
      désactivé **après** l'enregistrement : `PUT` qui le garde → `200` et `vatCodeIssue = "inactive"`, `PUT` qui passe à
      un autre code désactivé → `400` ; `OPTION` chez une société non inscrite au jour même → `201` et
      `"not_registered"` ; inscrite, année non réglée → `"year_not_set"` ; inscrite, méthode hors des méthodes du code →
      `"not_valid_for_method"` — **ordre de création imposé** (M5) : le code est créé restreint (`POST /vat-codes`, méthodes
      sans celle de l'année) **avant** d'être posé sur le bail, un code employé ayant ses méthodes figées (AC-3) ; bail
      archivé → `null`, réactivé → l'avertissement revient ; bail terminé (`ended`) → `null` (Q-N5, réponse du
      2026-12-24) ; la liste porte le
      même `vatCodeIssue` que la fiche ; `inUse` du code ; audit `lease.created` avec `vatCodeId` et `vatCode` ; un
      corps qui porte encore `vatRate` n'a pas d'effet ; **`PUT` sans `vatCodeId`, puis `PUT` avec `vatCodeId: null`**,
      sur un bail codé → `200`, code effacé, version + 1, audit `before`/`after` (AC-5, M4) ; **bornes du jour de
      Zurich** par l'horloge injectable (`state.horloge`, patron de `jour_suisse_nuit_e2e.rs`) : inscription finie hier →
      `"not_registered"`, inscription qui finit aujourd'hui → `null` (AC-8, M4). Les tests de `LEASE_VAT_RATE_INVALID`
      (l. 679-687, 855-881) sont retirés. **Tests existants à adapter** (L2, relevé de la passe 1, à confirmer au T0) :
      `leases_e2e.rs` l. 245, 334, 442, 450 ; `leases_repository.rs` l. 77.
    - export (compteur `DECIMAL` à `(52, 33, 16, 3)`), import (AC-4, AC-10) ; `textes_coherents.rs` (trois clés
      `error-lease-vat-code-*` ajoutées, AC-15) ;
    - frontend : `lease-helpers.test.ts` (proposition : un code 230 actif → son id ; deux → `null` ; aucun → `null` ; un
      code 230 désactivé, d'achat ou `outside` → ignoré ; texte des quatre avertissements ; place des trois refus
      (`field`, clé **`vat-code`**, AC-12) ;
      **`vatCodeIdToSend`** (M4) : champ affiché → le choix ; champ masqué, codes en vol, codes illisibles → le code
      relu, **jamais `null` quand un code était relu** ; création champ masqué → `null`) ; **affichage du champ** (M4) :
      société sans inscription et bail sans code → masqué ; même société, bail codé → affiché ; société radiée (une
      inscription passée) → affiché ; société inscrite qui n'a que des codes d'achat actifs → masqué — test Vitest
      sur **`leaseVatCodeShown`** (AC-12), le helper que `LeaseForm` appelle, jamais sur `vatDefaultShown` seul, déjà
      testé chez les comptes (validation, passe 2, L2 ; mutation **M-affichage**, AC-18) ;
      `formulaires-inventory.test.ts` passe au vert avec la table à 47 lignes ; E2E `frontend/tests/e2e/leases.spec.ts`
      réécrit sur le code (création qui reçoit la proposition et son aide ; bail dont le code est désactivé par l'API →
      marque dans la liste, avis sur la fiche, enregistrement possible, changement de code qui fait disparaître l'avis) ;
      **le test crée et désactive son propre code** (`POST /vat-codes`), il ne touche à aucun code semé que d'autres
      specs partagent, et ce code **ne porte pas le chiffre 230** (sinon la proposition, qui exige l'unique code 230,
      tombe selon l'ordre des tests ; L2) ; le test de la proposition exige une société inscrite et le jeu suisse
      (`seedTestState('with-company')`, `leases.spec.ts` l. 26 : à confirmer au T0) ; sélecteurs `data-testid`. Tests
      E2E existants à réécrire (L2, à confirmer au T0) : `leases.spec.ts` l. 83-101, 389-403, 444-500, 613-636, 638-650
      et l'aide `leaseViaApi` (l. 60).
18. **Mutations** (protocole de la 80-1b : copie, mutation, `touch`, test, restauration, `touch` ; `npm run build` avant et
    après une mutation que seul l'E2E prouve) ; le Change Log nomme le test qui rougit et la commande :
    - **M-emploi** : `("leases", "vat_code_id")` retiré d'`EMPLOIS` ;
    - **M-ordre** : `inactive` jugé après les autres (la forme « `not_valid_for_method` avant `not_registered` » est un
      mutant équivalent, les deux ne coexistant pas : `Assujetti` ou `NonAssujetti` ; L1) ;
    - **M-relu** : `vatCodeIdToSend` qui envoie `null` quand le champ est masqué (le test Vitest de `vatCodeIdToSend`
      doit rougir ; M4) ;
    - **M-change** : le code contrôlé à chaque `PUT` (le `PUT` qui garde un code désactivé doit rougir) ;
    - **M-archivé** : `vatCodeIssue` calculé pour un bail archivé ;
    - **M-proposition** : `proposedLeaseVatCode` qui prend le premier code au chiffre 230 au lieu de l'unique ;
    - **M-affichage** (validation, passe 2, L2) : `leaseVatCodeShown` qui rend toujours `true` (le test Vitest
      « société sans inscription, bail sans code → masqué » doit rougir), puis qui omet le filtre `codesDeVente` (le
      test « codes d'achat seuls → masqué » doit rougir).

### Recette visuelle

19. Captures (thème clair ; base de démonstration jetable ; rien sur le NAS), rangées dans `kesh-gate-logs/e80/80-1c/`,
    jointes au Dev Agent Record et au prompt de la revue : fiche neuve d'une société inscrite avec la proposition « EXCLU »
    et son aide ; code `OPTION` choisi et son aide ; liste ouverte du sélecteur ; chacun des quatre avis sur la fiche
    (pour `not_valid_for_method`, le code restreint est créé avant d'être posé sur le bail, AC-17) ;
    liste avec la marque « Code TVA à revoir » et son infobulle ; fiche d'une société sans inscription sans code (champ
    masqué) et avec un code porté (champ visible) ; fiche d'une société radiée (champ visible) ; fiche vue par
    Consultation ; refus « code désactivé » (second onglet
    qui désactive le code entre le chargement et l'enregistrement) ; liste et fiche en allemand à 1280 px.

## Tâches

- [ ] **T0** : relevés : numéros de ligne de l'état des lieux ; dernier `% R###` du manuel ; `409 VAT_CODE_IN_USE` au
  `DELETE` d'un code employé (confirmé) ; `deny_unknown_fields` absent de `LeaseRequest` ; aides de test d'inscription
  et d'année (`crates/kesh-api/tests/common/`) ; le jeu suisse **et** l'inscription de la société dans la base de l'E2E
  (`seedTestState('with-company')`) ; tests existants à adapter (AC-17, L2) ; réponse de la route à une violation de
  clé étrangère sur `vat_code_id` (AC-6, L8) ; colonne du code court de `vat_codes` (AC-2) ;
  `grep -rn "sameRate" frontend/src`. Vérifier que la migration n'est toujours pas
  publiée (`git ls-tree origin/main crates/kesh-db/migrations/ | grep leases` vide, aucun tag nouveau).
- [ ] **T1** : tests rouges (AC-17), commit.
- [ ] **T2** *(attend Q-N7 : sa seule variante « colonne loyer TVA comprise » toucherait la migration ; T3 à T7
  dépendent du T2 ; voir § Ce qui attend Q-N7)* : migration, `migrations.sha384`, squash, audit d'idempotence, P6 consigné ; entité, dépôt, `EMPLOIS`,
  `backup.rs` (AC-1 à AC-4) ; gate complet (exception `kesh-db`), commit.
- [ ] **T3** : `kesh-core` (`lease_vat_code_issue`, concordance), routes, erreurs, export, guide de l'API (AC-5 à AC-11),
  commit.
- [ ] **T4** : écran, textes des quatre locales (AC-12 à AC-15), ligne `LeaseForm.svelte` retirée de
  `formulaires-inventory.test.ts` et total recompté (47), commit.
- [ ] **T5** : manuel (AC-16, tous ses sites dont l. 20, 89, 95 et R575), grep de propagation de l'AC-16 consigné,
  liste de contrôle des règles au Change Log, commit. La phrase sur l'année TVA non réglée (Q-N6, répondue) s'écrit.
  **Une sous-tâche attend** : la phrase « loyer hors TVA ou TVA comprise » (Q-N7) ; sans réponse au T5, elle ne
  s'écrit pas et le Change Log le dit.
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
  fichier d'epic porte déjà cette réécriture (commit de cette fiche) ; la fiche 80-2a la reprendra. **S'y ajoute Q-N6**
  (réponse du Project Lead du 2026-12-24) : le lot **refuse** — aucun brouillon, le compte rendu dit « réglez l'année
  TVA AAAA » — le loyer d'une date couverte par une inscription dont l'année TVA n'est pas réglée, quel que soit le code
  (ou sans code) ; le fichier d'epic ne le porte pas encore (geste laissé à l'orchestrateur, la fiche seule étant
  touchée ici).
- **Phrases qui décrivent le lot (L9, comme la 80-1b)** : les avis (« Kesh ne préparera pas la facture… ») et les règles
  du manuel sur le lot décrivent la 80-2a : la puce *ce que fait le lot du mois*, la phrase de l'année TVA non réglée
  (Q-N6), ce que devient la facture d'un bail sans code (puce *bail sans code*, passe 2, L6) et la phrase « loyer hors
  TVA ou TVA comprise » (Q-N7). Elles se **recontrôlent contre la fiche 80-2a** avant d'être écrites au T5. Si la 80-2a
  sort de l'epic avant le tag, elles se retirent dans la même fiche de sortie (promesse fausse sinon).
- **Course assumée (cas rare sans effet sur les comptes)** : le code se contrôle dans une transaction courte avant
  l'écriture, comme pour l'article ; un code désactivé entre les deux s'enregistre et porte aussitôt l'avertissement
  `inactive` ; le lot le refuse. Ne pas le coder. De même : un code « employé » par un bail enregistré pendant qu'on
  modifie son genre dans un autre onglet.
- **Le cas (c) n'est tenu en entier qu'avec la story de l'issue #2218** (aucune mention de TVA au PDF ni à l'écran d'une
  facture d'une société hors inscription, v0.30.0) : décision du Project Lead, hors de cette fiche. Le manuel de la
  80-1c ne promet ni l'absence de colonne ni l'absence de mention : seulement l'absence de **montant** de TVA (AC-16).
- **TDFN** (corrigé en passe 1, M5) : `OPTION` est valide pour les trois méthodes dans le jeu suisse
  (`kesh-core/src/accounting/vat_codes.rs` l. 539-547, `TOUTES`) : un bail opté d'une société en TDFN ne porte
  **aucun** avertissement. Un code porté par un bail est **employé** : ses méthodes sont figées (AC-3) et ne peuvent plus
  être retirées. `not_valid_for_method` ne naît donc que d'un code **créé restreint** (méthodes choisies à sa création),
  posé ensuite sur le bail, puis d'un changement de méthode de l'année. L'option pour les loyers étant exclue en TDFN
  (art. 77 al. 3 OTVA, cité de mémoire en passe 1, à faire confirmer par le contributeur, C1), c'est une limite de
  conformité légale (P2) : le manuel la dit (AC-16), les notes de version ne promettent rien de plus (§ *Notes de
  version*), et l'avertissement suivra ce que fera l'Epic 86 (C1 ; la 86-4a prévoit une raison `sale_method_differs`,
  `epic-85-documents-codes.md` l. 201-206). Si la réponse à C1 laisse la limite ouverte, l'orchestrateur l'ouvre en
  issue P2 (on trace toujours).
- **Méthode et documents codés** : une société en TDFN ou au forfait n'est pas servie en documents codés
  (`service_documents_codes`) ; le code du bail n'atteint donc la facture qu'en méthode effective, contre-prestations
  convenues. C'est la 80-2a qui le met en œuvre ; la 80-1c ne promet rien d'autre au manuel que la phrase de l'AC-16.
- **Pas d'automatisme** : la proposition du code 230 se montre dans le champ, l'utilisateur la voit et peut la changer ;
  Kesh ne choisit jamais entre deux codes au même chiffre (champ vide).
- **Taille estimée** : une journée de travail d'agent (cinq modules, mais chacun par des gestes connus : patron de
  l'article, composant existant, dix clés remplacées par douze). **Signal de splitting** : une modification de production
  hors des cinq modules, ou un recyclage en validation, se déclare au Project Lead ; la coupe naturelle serait « serveur »
  (kesh-core, kesh-db, kesh-api, kesh-i18n) puis « écran ». La passe 1 de validation n'ajoute **aucun** module : ses
  corrections restent dans les cinq (un test de `components/ui` adapté ne compte pas).
- **80-1d après la 80-1c** (L14) : la 80-1d (#2219) réécrit `LeaseForm.svelte` (dates, liste, 20 lignes par page) ;
  elle part de la 80-1c close, jamais en parallèle.

### Références

- Proposition : `kesh-gate-logs/e80/proposition-tva-baux.md` (§ 1 et 2.1).
- Fiches : `80-1a-fiche-de-bail.md` (F6, F11, F14), `80-1b-fiche-de-bail-ecran.md` (H1, L9, protocole des mutations).
- Code : voir l'état des lieux (chemins et lignes).
- CLAUDE.md : *Migration breaking policy* (P5-P8), *Base de gate*, *Recette visuelle*, *Règle de splitting préventif*,
  *Les cas rares s'écrivent*.

## Questions au Project Lead (neuves, nées de la rédaction)

*Posées au Project Lead le 2026-12-24. Q-N1 à Q-N6 : répondues le 2026-12-24 (oui aux six recommandations), réponses
reportées ci-dessous et dans les critères. Q-N7 : **ouverte**, posée aussi au contributeur de la TVA.*

- **Q-N1 — Affichage du champ chez une société sans inscription.** Le champ suit `showVatCodeField` et `registrationOf`,
  le patron de l'article : **une inscription de toute période suffit** pour l'afficher. Il est donc masqué pour une
  **société sans inscription** (aucune inscription saisie, passée, en cours ou future) dont le bail ne porte pas de
  code, et visible dès qu'un code est porté. Une société **radiée** (ou inscrite pour une date future) voit le champ :
  un bail opté reste modifiable après une radiation, son code se garde ou se change, et l'avertissement
  « société non inscrite au jour même » le signale. Fiche et manuel emploient ces deux expressions, chacune dans un seul
  sens (§ *Vocabulaire*). *Recommandation : oui* (même règle partout ; le cas (c) n'a rien à choisir, Q1 admet le bail
  sans code). *Variante* : toujours afficher le champ sur la fiche de bail, avec la proposition du code 230.
  **Réponse du Project Lead, 2026-12-24 : oui** — champ masqué pour la seule société sans inscription (si le bail ne
  porte pas de code) ; un bail opté reste modifiable après une radiation. Reporté à l'AC-13, à l'AC-16 et à l'AC-17.
- **Q-N2 — Confirmation : le code se contrôle seulement quand il change**, ce qui **remplace la décision du 2026-12-06**
  (le **taux** contrôlé à chaque `PUT`, même inchangé, parce qu'un taux désactivé aurait été facturé). Q5
  (avertissement « code désactivé ») et le § 2.1 de la proposition l'impliquent déjà : avec le code, le lot rejuge le
  code à la date du loyer (Q3) et l'avertissement `inactive` le signale. *Recommandation : confirmer* (patron de
  l'article ; sinon un code désactivé bloquerait toute modification du bail, contre Q5).
  **Réponse du Project Lead, 2026-12-24 : oui** — le code se contrôle à la création et quand il change seulement, ce qui
  remplace la décision du 2026-12-06. Reporté à l'AC-6, à l'AC-7, à l'AC-16 (renvoi à R575) et à la mutation M-change.
- **Q-N3 — Une quatrième valeur, `year_not_set`.** La facture distingue « hors inscription » et « année non réglée »
  (`motif` de `VAT_CODE_NOT_REGISTERED`). *Recommandation : oui*, deux textes (« pas inscrite » / « année non réglée »),
  le geste à faire n'étant pas le même. *Variante* : une seule valeur `not_registered`.
  **Réponse du Project Lead, 2026-12-24 : oui** — `year_not_set` est une valeur à part, avec son texte. Reporté à
  l'AC-8, à l'AC-15 (clé `leases-vat-issue-year-not-set`), à l'AC-16 et à l'AC-17.
- **Q-N4 — Codes des refus de saisie.** *Recommandation : reprendre les codes existants* (`VAT_CODE_NOT_FOUND`,
  `VAT_CODE_INACTIVE`, `VAT_SALE_CODE_EXPECTED`) avec des messages propres au bail et `details.field = "vatCodeId"`,
  comme la proposition (§ 2.1, « refus existants » : la question vaut confirmation). *Variante* : des codes
  `LEASE_VAT_CODE_*`, homogènes avec les autres refus du bail.
  **Réponse du Project Lead, 2026-12-24 : oui** — codes d'erreur de TVA existants, textes propres au bail
  (`error-lease-vat-code-*`). Reporté à l'AC-6, à l'AC-11, à l'AC-15 et au tableau des refus de l'AC-16.
- **Q-N5 — Un bail archivé, ou terminé, ne porte pas d'avertissement** (`vatCodeIssue` `null`) ; réactivé, l'archivé le
  retrouve. Le bail **terminé non archivé** (`ended`) n'est plus facturé non plus : il ne devrait pas dire « Kesh ne
  préparera pas la facture ». *Recommandation : oui pour les deux* (`facturable` = ni archivé, ni terminé au jour de
  Zurich ; un bail à venir reste averti). *Variante* : seul l'archivé est exclu, le terminé garde l'avertissement, et le
  manuel le dit en une phrase.
  **Réponse du Project Lead, 2026-12-24 : oui** — aucun avertissement sur un bail archivé ou terminé ; l'archivé réactivé
  le retrouve. Reporté à l'AC-8, à l'AC-16, à l'AC-17 et à la mutation M-archivé.
- **Q-N6 — Société inscrite, année TVA non réglée, bail au code `EXCLU` (ou sans code)** (M6). La règle de l'Epic 85
  (`service_documents_codes` rend `NonAssujetti` pour les deux motifs ; `EXCLU` n'exige pas l'assujettissement) fait que
  ce bail n'a ni avertissement, ni refus : la facture de loyer se **validerait sans code**, et le décompte (chiffres 200
  et 230) ne la verrait pas. C'est le cas ordinaire du lot de janvier préparé fin décembre. (a) **Avertir à la lecture du
  bail ?** L'avertissement se juge au jour même : en décembre, l'année en cours est réglée, il ne verrait pas l'année
  suivante ; l'étendre à tout bail codé romprait la concordance avec la facture (AC-9). (b) **Que fait le lot ?**
  (c) **Un refus est-il plus simple ?** *Recommandation* : rien de plus dans la 80-1c qu'une phrase au manuel
  (« Réglez l'année TVA avant de préparer le lot de son premier mois ») ; à la **80-2a**, le lot **refuse** (aucun
  brouillon, le compte rendu dit « réglez l'année TVA AAAA ») le loyer d'une date couverte par une inscription dont
  l'année n'est pas réglée, quel que soit le code : un refus visible est plus simple et plus sûr qu'une facture validée
  sans code, et suit Q3. *Variante la plus simple* : la phrase du manuel seule, le lot inchangé (la facture se valide
  sans code). Question soumise aussi au contributeur (règle de l'Epic 85).
  **Réponse du Project Lead, 2026-12-24 : oui à la recommandation** — dans la 80-1c, une phrase au manuel (société
  inscrite dont l'année TVA n'est pas réglée) ; le refus du loyer à la création des factures, tant que l'année n'est pas
  réglée, est à la **80-2a** (renvoi, aucun code ici). Reporté à l'en-tête, au § *Décisions*, à l'AC-8 (angle mort
  (iii)), à l'AC-16 (puces *année TVA* et *ce que fait le lot du mois*), au T5 et aux Dev Notes.
- **Q-N7 — Loyer d'un bail opté : hors taxe ou TVA comprise ?** (M7) Avec `OPTION`, le lot ajoutera 8,1 % au loyer de la
  fiche ou l'y lira comme compris, selon le type de prix de la ligne (`net` / `gross`, Epic 85). La mise en œuvre est à
  la **80-2a**. *Recommandation : la 80-1c ne pose aucune donnée* ; règle fixe : le loyer de la fiche s'entend **hors
  TVA** quand le code impose la TVA (usage des baux commerciaux optés, « loyer plus TVA »), la facture ajoute la TVA ;
  une phrase au manuel de la 80-1c le dit (phrase du lot, L9). *Variante* : une colonne « loyer TVA comprise » par bail,
  posée **maintenant** dans la migration non publiée (plus tard, il faudrait une migration de plus) — elle élargit la
  80-1c (base, API, écran, manuel). *Variante la plus simple* : la recommandation. Question soumise aussi au
  contributeur.
  **Ouverte** : le Project Lead ne l'a pas tranchée le 2026-12-24 ; la question est posée au contributeur de la TVA.

### Ce qui attend Q-N7

Relevé au 2026-12-24, sur cette fiche (Q-N6 est répondue : elle n'attend plus rien) :

- **Q-N7** : la recommandation ne pose aucune donnée dans la 80-1c. Attendent : **la sous-tâche du T5** (phrase « loyer
  hors TVA ou TVA comprise ») et **le T2**, la variante « colonne loyer TVA comprise par bail » se posant dans la même
  migration non publiée (elle élargirait aussi T3, T4 et T5, et la fiche repasserait en validation). Le T2 ne commence
  pas avant la réponse à Q-N7, et **T3 à T7 dépendent de l'entité posée au T2** (validation, passe 2, L7) : tant que
  Q-N7 est ouverte, **seul le T1** (tests rouges) peut avancer. Le statut `ready-for-dev` ne vaut que pour le T1 :
  l'orchestrateur ne lance pas d'agent au-delà avant la réponse.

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
- *(Ajout de la passe 1, en même temps que le Project Lead)* **Q-N6.** Société inscrite dont l'année TVA n'est pas réglée :
  `service_documents_codes` rend `NonAssujetti`, et une facture au code `EXCLU` (ou sans code) se valide sans code, hors
  des chiffres 200 et 230. Est-ce voulu pour toute facture (Epic 85) ? Pour le lot des loyers, nous recommandons un refus
  du lot (aucun brouillon) à une date couverte par une inscription dont l'année n'est pas réglée : y voyez-vous un
  obstacle, ou une règle de l'Epic 85 à réutiliser ? *(Le Project Lead a dit oui à ce refus le 2026-12-24 ; l'avis du
  contributeur reste utile à la fiche 80-2a, qui le code.)*
- *(Ajout de la passe 1, en même temps que le Project Lead)* **Q-N7.** Loyer d'un bail opté (`OPTION`) : nous
  recommandons que le loyer de la fiche s'entende hors TVA, et que la ligne du lot (80-2a) soit au type de prix `net`.
  Est-ce le bon type de prix, et faut-il au contraire une donnée par bail (loyer TVA comprise) ?
- **Art. 77 al. 3 OTVA** (M5, lié à C1) : l'option pour les loyers est-elle bien exclue en TDFN ? La passe 1 l'a cité
  de mémoire.

## Notes de version

- **Fiche de bail : le code TVA du loyer.** Chaque fiche de bail porte un code TVA facultatif — loyer exclu de la TVA,
  ou loyer imposé par option pour un bailleur inscrit —, repris sur ses factures de loyer. Kesh propose le code « exclu »
  à la création. La fiche et la liste avertissent quand le code ne convient plus au jour même : code désactivé, code
  qui impose la TVA alors que la société n'est pas inscrite, année TVA en cours non réglée, ou code dont les méthodes de
  décompte n'incluent pas celle de l'année ; un bail archivé ou terminé n'en porte pas. Kesh ne vérifie pas que votre
  méthode de décompte permet l'option.

## Change Log

- 2026-12-24 — Fiche rédigée par `bmad-create-story` (Opus 5.5), sans interaction, sur `da46e30cb`. Décisions du Project
  Lead du 2026-12-24 écrites telles quelles ; cinq questions neuves (Q-N1 à Q-N5) ; C1 à C4 et C8 pour l'agent du
  contributeur. Fichier d'epic mis à jour dans le même commit (story 80-1c au tableau, ordre, Q-E4 remplacée, ligne de la
  80-2a réécrite). `sprint-status.yaml` non touché (l'orchestrateur l'inscrit). Validation P1 à ouvrir.
- 2026-12-24 — **Validation, passe 1 (Fable 5.2)**, complète, contexte frais, sur `1a9ed8c8d` : **0 CRITICAL, 0 HIGH,
  7 MEDIUM, 14 LOW** (rapport `kesh-gate-logs/e80/validation-80-1c-p1.md`). Remédiation en un lot (Opus 5.5), fiche et
  fichier d'epic seulement, aucun code ; chaque prémisse relue au code du worktree avant correction : **toutes
  confirmées, aucun finding écarté**. Lignes lues citées : `vat-default.ts` l. 50-58 (`registrations.length > 0`, toute
  période) ; `vat_lines.rs` l. 160-172 (`Sale => rate_category.is_some()`) ; `vat_lines_documents.rs` l. 203-217
  (`NonAssujetti` pour les deux motifs) ; `vat_codes.rs` (kesh-core) l. 539-547 (`OPTION`, `TOUTES`) ;
  `factures-recurrentes.tex` l. 20, 89, 95, 198 ; `formulaires-inventory.test.ts` l. 49, 67, 247-262 (un seul `<select>`
  dans `LeaseForm.svelte`, l. 584-599) ; `repositories/vat_codes.rs` (kesh-db) l. 373 (`409 VAT_CODE_IN_USE`) ;
  `kesh-db/src/errors.rs` l. 4013-4014 (1452). Corrections :
  - **M1** : AC-16 et T5 nomment l. 20, 89, 95 et R575, et le grep de propagation (`taux de TVA`, `vat_rate`, `vatRate`)
    sur `docs/manual/fr/` et `docs/api-external.md` ; état des lieux du guide relu (l. 2478-2509) ;
  - **M2** : § *Vocabulaire de l'inscription* (« société sans inscription », qui masque le champ ; « non inscrite au jour
    même », qui avertit) ; AC-13, AC-16, AC-17, AC-19, Q-N1 réécrits sur ces deux sens ;
  - **M3** : AC-16 ne promet que l'absence de montant de TVA ; renvoi à la story de #2218 (v0.30.0), Dev Note alignée ;
  - **M4** : helper `vatCodeIdToSend` (AC-12, AC-13 : le code relu part quand le champ est masqué), tests de l'AC-17
    (`vatCodeIdToSend`, `PUT` sans `vatCodeId` et avec `null`, bornes du jour de Zurich, affichage du champ), mutation
    **M-relu** ;
  - **M5** : notes de version et manuel ramenés à ce que la story fait (pas d'avertissement TDFN, phrase « Kesh ne vérifie
    pas… ») ; Dev Note TDFN corrigée (méthodes figées d'un code employé) ; ordre de création du code restreint à
    l'AC-17 et à l'AC-19 ;
  - **M6** : angle mort écrit à l'AC-8, phrase minimale au manuel, **Q-N6** neuve ; **M7** : **Q-N7** neuve ; toutes deux
    aussi soumises au contributeur ;
  - **LOW** : L1 (M-ordre réduit à « `inactive` après »), L2 (prérequis et tests cassés inventoriés, code propre hors
    chiffre 230), L3 (`vatDefaultShown`, `registrationOf` employés tels quels), L4 (angle mort à l'AC-8), L5 (Q-N5
    étendue au bail terminé ; `facturable` remplace `active_lease`), L6 (texte de l'avis en Consultation assumé), L7
    (`vatCode` à l'instantané d'audit), L8 (course de suppression : relevé au T0, angle mort écrit, non codé), L9
    (`sale` seul, constantes nommées), L10 (fichier d'epic), L11 (« méthode effective, contre-prestations convenues »),
    L12 (rouge de compilation), L13 (`VatCodeLabel` ; pas de `notifyError` en lecture seule), L14 (80-1d après la 80-1c).
  - **Relevé de la fiche 80-1d, vérifié au code** : la garde `formulaires-inventory.test.ts` rougirait ; la ligne
    `LeaseForm.svelte` et la constante `BAUX` sortent de `SELECTS_BRUTS`, total **48 → 47** (état des lieux, AC-13,
    AC-17, T4).
  - **Fichier d'epic** : 80-1d (#2219) au tableau, aux fichiers et à l'ordre ; renvoi à la story de #2218 (hors de
    l'epic, même release) ; taille huit stories ; recoupement « Q-E4 » périmé remplacé ; § *Migrations* : modification
    en place de `20261224000002_leases.sql`.
  - **Décomptes recomptés** : modules de production **5** (inchangé, aucun ajouté) ; mutations **6** (5 + M-relu) ;
    questions au Project Lead **7** (Q-N1 à Q-N7 ; Q-N2 et Q-N4 présentées comme confirmations) ; questions au
    contributeur **8** (C1 à C4, C8, Q-N6, Q-N7, art. 77 al. 3 OTVA) ; clés i18n inchangées (10 retirées, 12 ajoutées
    par locale) ; stories de l'epic **8**.
  - Questions Q-N1 à Q-N5 posées, sans réponse : non tranchées ; la fiche suit les recommandations en renvoyant à chacune.
    Une **passe 2** est due (findings au-dessus de LOW).
- 2026-12-24 — **Réponses du Project Lead aux questions neuves** (Opus 5.5), fiche seule, aucun code. **Q-N1 à Q-N5 :
  oui aux cinq recommandations**, écrites à chaque question (« Réponse du Project Lead, 2026-12-24 ») et propagées :
  en-tête, § *Décisions* (puce de synthèse), état des lieux (contrôle à chaque `PUT` du 2026-12-06 remplacé par Q-N2),
  AC-6 (Q-N2, Q-N4), AC-8 (Q-N3, Q-N5), AC-13 (Q-N1), AC-16 (Q-N5), AC-17 (Q-N5), Notes de version (bail archivé ou
  terminé sans avertissement). Aucune variante retenue : critères, tests, mutations et textes inchangés sur le fond.
  **Q-N6 et Q-N7 restent ouvertes**, non tranchées ; § neuf *Ce qui attend Q-N6 et Q-N7* : attendent la **sous-tâche
  du T5** pour chacune (phrase du lot sur une année non réglée ; phrase « loyer hors TVA ou TVA comprise »), et le
  **T2** pour Q-N7 (sa variante « colonne » toucherait la migration non publiée) ; marques posées au T2, au T5, à l'AC-8
  et à l'AC-16. Grep de propagation (`voir Q-N`, `selon Q-N`, `selon la recommandation`, `sans réponse`, `en attente`,
  `à chaque .PUT`) : restent seulement la description du code actuel (état des lieux, guide), la mutation M-change et
  l'entrée historique de la passe 1, non réécrite. **Décomptes recomptés** : modules de production **5**, issues
  **#223** (plus #2218 et #2219 citées, hors fiche), clés i18n **10 retirées, 12 ajoutées** par locale, mutations **6**
  — inchangés ; questions au Project Lead **2 ouvertes** sur 7 (Q-N6, Q-N7), **5 répondues** ; questions au
  contributeur **8**, inchangées.
- 2026-12-24 — **Validation, passe 2 (Fable 5.2)**, complète, contexte frais, sur `f9437cba7` : **0 CRITICAL, 0 HIGH,
  1 MEDIUM, 8 LOW** (rapport `kesh-gate-logs/e80/validation-80-1c-p2.md`). Remédiation en un lot (Opus 5.5), fiche
  seule, aucun code ; chaque prémisse relue au code du worktree. Lignes lues citées : `VatCodeSelect.svelte` l. 39-68
  (props : ni `describedBy` ni `aria-invalid`), l. 89 (`` champId = `${idPrefix}-vat-code` ``), l. 260-262 (`describedBy`
  = `hint` et « aucun résultat » seulement), l. 297 et 318 (`id` et `data-testid` = `champId`) ; `lease-helpers.ts`
  l. 222 (`lease-f-<key>`) ; `LeaseForm.svelte` l. 238-250 (`inv`, `desc`, `focusFirst`), l. 313-315 (`fieldError`,
  `id="lease-e-{key}"`, `role="alert"`) ; `vat-default.ts` l. 74 (`codes.value.some((c) => c.active)`, tout genre) ;
  `vat-code-visibility.ts` l. 36-38 ; `vat-code-select.ts` l. 102-109 (`codesDeVente`) ; `exports_global_e2e.rs`
  l. 3595-3598 (`(53, 33, 17, 3)`, `leases.vat_rate` compté) ; `textes_coherents.rs` l. 1264-1280 (« les 22 clés »,
  ligne `error-lease-vat-rate-invalid`) ; `i18n-libelle-en-dur.test.ts` l. 706 (263) ; proposition § 1.2 (proposition
  ordinaire d'un brouillon sans code). Corrections :
  - **M1** (AC-13), remède du rapport, consigne de l'orchestrateur, `VatCodeSelect` non modifié : `idPrefix="lease-f"`
    (`id` et `data-testid` `lease-f-vat-code`) ; clé de refus **`vat-code`** à l'AC-12 et au test de l'AC-17 ; aides du
    code par la prop `hint`, seul texte relié ; avis et refus rendus sous le composant sans `aria-describedby` ni
    `aria-invalid`, **écart d'accessibilité assumé** et écrit à l'AC-13, joint à l'écart E-7 de la 80-1d ; « relié par
    `aria-describedby` » retiré de l'avis ;
  - **L1 et L2** (une seule correction) : helper `leaseVatCodeShown` (AC-12) qui filtre la lecture par `codesDeVente`
    avant `vatDefaultShown` ; test Vitest sur ce helper (cas « codes d'achat seuls → masqué » ajouté) ; mutation neuve
    **M-affichage** (AC-18). Variante écartée : « au moins un code actif » de tout genre (sélecteur vide possible) ;
  - **L3** : compteur `DECIMAL` `(53, 33, 17, 3)` → `(52, 33, 16, 3)` écrit à l'AC-10 et à l'AC-17 ;
  - **L4** : AC-15 nomme `textes_coherents.rs` (trois clés ajoutées, 22 → 24) et `i18n-libelle-en-dur.test.ts`
    (+ 1, `vatCodeIssueText`). **Prémisse en partie réfutée** : « les helpers du taux en sortent » — aucun helper du
    taux ne porte un nom `*Label`/`*Text`/`*Display` (grep des fichiers des baux : seuls `leaseStateLabel` et
    `countLabel`), rien ne sort ; la fiche dit + 1 ;
  - **L5** : AC-16, chaque règle doublée portée par une seule puce (*bail sans code* pour l'affichage ; *avertissements*
    pour l'avertissement « société non inscrite » et l'avertissement « méthode »), l'autre renvoie ;
  - **L6** : AC-16, les deux phrases sur la validation d'une facture sans code passent parmi les phrases du lot (L9),
    réécrites sur la proposition ordinaire (§ 1.2) et à recontrôler contre la 80-2a ; Dev Note L9 complétée ;
  - **L7** : § *Ce qui attend Q-N7* et T2 : T3 à T7 dépendent du T2, seul le T1 avance ; en-tête aligné ;
    `sprint-status.yaml` non touché ;
  - **L8** : texte de l'avis `not_registered` réécrit (« Tant qu'elle ne l'est pas, Kesh ne préparera pas la facture
    de ce loyer. »).
  - **Q-N6, réponse du Project Lead du 2026-12-24 : oui à la recommandation**, reportée à l'en-tête, au § *Décisions*,
    à la question, à l'AC-8 (angle mort (iii)), à l'AC-16 (phrase du lot sur l'année non réglée, conditionnelle L9 ;
    renvoi dans la puce du lot), au T5 (la sous-tâche Q-N6 ne l'attend plus), aux Dev Notes (ce que la 80-2a devra
    coder : refus du loyer d'une année non réglée) et à la question au contributeur. Aucun code dans la 80-1c. **Q-N7
    reste ouverte**, posée au contributeur de la TVA ; § *Ce qui attend Q-N6 et Q-N7* devenu *Ce qui attend Q-N7*.
  - **Aucun finding écarté en entier** ; un fragment de L4 réfuté (ci-dessus).
  - **Grep de propagation** (valeurs) dans toute la fiche : `lease-f-vat-code"`, `au champ .vatCodeId`,
    `aria-describedby`, `code de vente actif`, `53, 33`, `Q-N6 et Q-N7`, `Q-N6.*ouvert`, `ne prépare pas de`,
    `on refait`, `22 clés`, `Deux sous-tâches` : ne restent que les sites corrigés, la description du code actuel et
    les entrées historiques du Change Log, non réécrites.
  - **Décomptes recomptés** : modules de production **5** (inchangé : le helper vit dans `features/leases`) ; mutations
    **7** (6 + M-affichage ; `grep -c '^    - \*\*M-'`) ; clés i18n **10 retirées, 12 ajoutées** par locale, inchangé ;
    questions au Project Lead **1 ouverte** (Q-N7) sur 7, **6 répondues** ; questions au contributeur **8**, inchangées ;
    issue **#223**.
  - Une **passe 3** est due (un MEDIUM corrigé), ciblée sur la remédiation de M1 (AC-12, AC-13, AC-17).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
