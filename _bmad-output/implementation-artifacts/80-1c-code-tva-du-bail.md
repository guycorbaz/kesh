# Story 80-1c : le code TVA du bail

Status: in-progress

*Rédigée le 2026-12-24 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `da46e30cb` (reprise de
`main` v0.29.0 faite). Source : la proposition `kesh-gate-logs/e80/proposition-tva-baux.md` (variante simple, § 2.1) et
les décisions du Project Lead du 2026-12-24 ci-dessous. Elle remplace la décision Q-E4 du 2026-12-05 (fichier d'epic) et
F6 de la 80-1a (« la fiche porte un taux »), et, par la réponse à Q-N2, la décision du 2026-12-06 (taux contrôlé à
chaque `PUT`). Validation : passes 1 à 3 faites le 2026-12-24 (la 3, ciblée sur la remédiation de M1 : AC-12, AC-13,
AC-17, sans finding au-dessus de LOW). Réponses du Project Lead du 2026-12-24 aux Q-N1 à Q-N7 reportées. Le **contenu
neuf du 2026-12-24 au soir** (Q-N7 tranchée, Q-N6 précisée, avertissement `code_required`, relecture du contributeur de
la TVA) **ouvre une boucle de validation neuve** (Change Log). **Dépendance déclarée** : la fonction commune
`premier_refus_de_fond` de `kesh-core`, écrite par le contributeur (§ *Ce qui attend le contributeur*) ; tout ce qui
en dépend est regroupé dans la tâche finale T7.*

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
  réglée, est à la **80-2a** (aucun code ici). **Précisée le 2026-12-24 au soir** : ce refus ne vaut que si une
  inscription couvre la date du loyer (motif `AnneeNonReglee`), et son message dit quoi faire (régler l'année dans
  *Paramètres TVA*, puis relancer le lot).
- **Q-N7 (réponse du 2026-12-24 au soir)** : le loyer d'un bail **se saisit hors taxe** ; le champ et le manuel le
  disent ; la fiche du bail affiche le montant TVA comprise quand le code porte un taux — calcul d'affichage seul, aucune
  donnée de plus au bail, aucune colonne à la migration (AC-13, AC-16).
- **Réponses du contributeur de la TVA du 2026-12-25, transmises par l'orchestrateur** : (1) loyer saisi hors taxe
  et montant TVA comprise affiché à titre indicatif : confirmé, rien ne change (Q-N7) ; (2) les charges et frais
  accessoires du bail suivent le code TVA du loyer (C9) : une phrase au manuel, aucun contenu neuf — les acomptes
  restent hors de la fiche (B3) ; (3) sans objet pour cette story.
- **Avertissement `code_required` (décision du 2026-12-24 au soir)** : bail sans code chez une société servie en
  documents codés (méthode effective, contre-prestations convenues) dont le compte du loyer n'a pas de code par défaut
  utilisable — la facture serait refusée à la validation (`VAT_CODE_REQUIRED`). Prédicat exact à l'AC-8.

### Vocabulaire de l'inscription (validation, passe 1, M2)

Deux expressions, deux sens, jamais l'une pour l'autre dans la fiche ni au manuel :

- **« société sans inscription »** : elle n'a saisi **aucune** inscription à la TVA, ni passée, ni en cours, ni future
  (`registrations` vide ; `registrationOf` rend `not_registered`, `features/accounts/vat-default.ts` l. 50-58). C'est
  la seule qui **masque le champ** du code (si le bail n'en porte pas).
- **« société non inscrite au prochain loyer »** : aucune inscription ne couvre la **date du prochain loyer** du bail
  (le prochain 1er du mois facturable, AC-8 ; relecture du contributeur, point 5 ; motif `HorsInscription`). Elle peut
  avoir une inscription passée (radiée) ou future : elle **voit le champ**, et un code qui impose la TVA porte
  l'avertissement `not_registered`. (Cette expression remplace « non inscrite au jour même » des passes 1 à 3.)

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
- **Quand `VAT_CODE_REQUIRED` est levé** (relu le 2026-12-24 au soir) : `sale_documents_vat::controler_validation`
  (`crates/kesh-db/src/repositories/sale_documents_vat.rs` l. 614-683), étape (4) : si
  `service_documents_codes(&statut à la date de la facture)` rend `Servi` — assujettie, méthode `Effective` **et**
  contre-prestations `Agreed` (`kesh-core/src/accounting/vat_lines_documents.rs` l. 203-217) — et qu'une ligne
  **chiffrée** (`est_chiffree` : ligne à prix, `line_total > 0`, l. 202-204) n'a pas de code, la validation refuse ; la
  proposition y est calculée pour `details`, jamais appliquée. Une ligne sans code n'en reçoit un **qu'au brouillon**
  (`preparer_dans`, l. 451-550) : la proposition ordinaire (`proposer_pour_une_ligne_de_vente`, l. 68-92 : défaut du
  compte de produit, `accounts.default_vat_code_id`, filtré par `proposer_code_du_defaut`, `vat_lines.rs` l. 510-554,
  statut, méthode et genre `Vente`) n'est posée que si son taux à la date **concorde avec le taux de la ligne**
  (l. 520-524 : `Taux(r) => r == taux de la ligne`, `SansCategorie => taux de la ligne nul`, `SansTaux => vrai`).
- **Une ligne de facture client est toujours hors taxe** : `preparer_dans` refuse le type de prix `Gross`
  (`PriceTypeNotServed`, l. 482-486). Le loyer d'un bail se saisit donc hors taxe (Q-N7).
- **La pré-passe ne refuse pas une catégorie sans taux à la date** (relecture du contributeur, point 3, relu) :
  `pre_passe_par_positions` (`vat_lines.rs` l. 416-429) **jette** les avertissements de `controler_lignes`, dont
  `VAT_RATE_MISSING_AT_DATE` (`CodeAvertissementTva::RateMissingAtDate`, `accounting/vat_lines.rs` l. 477 et 490). La
  80-2a juge ce cas elle-même.
- **`premier_refus_de_fond` n'existe pas encore** : `grep -rn "premier_refus_de_fond\|option_not_allowed" crates` est
  vide sur la branche. Le refus de l'option (chiffre 205) en TDFN et au taux forfaitaire arrive avec cette fonction
  (§ *Ce qui attend le contributeur*).
- **Taux d'un code à une date, à l'écran** : `GET /vat-codes?date=` rend `atDate { date, rate, formBox }`
  (`features/vat-codes/vat-codes.types.ts` l. 64-75 ; `rate` nul sans catégorie ou sans taux à la date) ;
  `CodesALaDate.chargerParDefaut()` charge la liste **au jour de Zurich** (`vat-codes-at-date.svelte.ts` l. 17-19).
  **Méthode de l'année à l'écran** : `getVatStatus(date)` (`features/vat-settings/vat-settings.api.ts` l. 34), lue comme
  la facture (`InvoiceForm.svelte` l. 777-781 : `subject ? setting?.method : null`) et passée à la prop `method` de
  `VatCodeSelect`, qui filtre déjà les codes offerts par méthode (`optionsDuSelecteur`, `vat-code-select.ts` l. 214-227).
- **Le loyer en vigueur** : `currentRent` (chaîne ou `null`) sur la fiche et la liste (`leases.types.ts` l. 43 et 75).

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

1. `kesh-core` — les fonctions pures `lease_vat_code_issue` et `prochain_loyer_facturable` (`kesh-core/src/leases/`,
   domaine des baux, posé par la 80-1a) ;
2. `kesh-db` — migration, entité, dépôt (dont la lecture du code par défaut du compte du loyer, AC-8), `EMPLOIS`,
   commentaires de `backup.rs`, squash, `migrations.sha384` ;
3. `kesh-api` — `routes/leases.rs`, `errors.rs`, `exports/csv_tables.rs` ;
4. `kesh-i18n` — catalogues des quatre locales ;
5. `frontend/src/lib/features/leases` — types, helpers (dont `rentWithVat`), `LeaseForm`.

**Recompté le 2026-12-24 au soir, contenu neuf compris : cinq**, inchangé. `code_required` lit `service_documents_codes`,
`code_de_vente_admis` (`kesh-core`) et `accounts.default_vat_code_id` (lu par la jointure du dépôt des baux, module 2) ;
la date du prochain loyer est une fonction de `kesh-core/src/leases/` (module 1) ; l'affichage TVA comprise est un helper
de `features/leases` (module 5) ; `getVatStatus` s'emploie tel quel. **`premier_refus_de_fond`** est écrite par le
contributeur, dans son code de la TVA de `kesh-core`, sur sa branche : la 80-1c l'**appelle**, ne la modifie pas — elle
ne compte pas comme un sixième module (`kesh-core` est déjà le module 1).

Ne comptent pas : les pages `routes/(app)/leases/` (pas un domaine, même lecture que la 80-1b) ; les tests d'autres
domaines (`vat-rates-appels.test.ts`, `components/ui/formulaires-inventory.test.ts` : des tests, non du code de
production) ; le manuel et le guide de l'API. **Employés tels quels, sans modification** :
`VatCodeSelect`, `VatCodeLabel`, `CodesALaDate`, `codesDeVente`, `showVatCodeField`, `getVatSettings`, `getVatStatus`,
`StatusBadge`, `service_documents_codes`, `code_de_vente_admis`, `premier_refus_de_fond` (dépendance),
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
   `full_import_round_trip_keeps_leases_and_rents`, étendu à un bail codé et un bail sans code : l'aide `poser_baux`,
   l. 9436-9455, pose un bail au code `EXCLU`, que le test installe, et un bail sans code).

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
   `"not_valid_for_method"`, `"code_required"`, ou `null`. Règle (une seule écriture, la fonction pure de `kesh-core`
   `lease_vat_code_issue(code: Option<&CodeLu>, statut: Option<&StatutTva>, defaut: Option<&CodeLu>) ->
   Option<LeaseVatCodeIssue>`, où `code` = `None` signifie **bail sans code** et rien d'autre (un code porté mais
   introuvable dans la liste de la société rend `null` **chez l'appelant, sans appeler la fonction**), `statut` est le
   statut TVA à `J`, `None` pour un bail non facturable, et `defaut` le code par défaut du compte du loyer lu dans la
   liste de la société (`None` si le compte n'en porte pas ou s'il est introuvable) — le prédicat `defaut_utilisable`
   se calcule **dans** la fonction pure, sous la matrice de l'AC-9 (validation, boucle 2, passe 1, L1)), jugée **à la
   date du prochain loyer** `J` (relecture du contributeur, point 5) :
   - **`J`** = `prochain_loyer_facturable(debut, fin, aujourd_hui)` (`kesh-core/src/leases/`, fonction pure,
     `aujourd_hui` = `state.horloge.aujourd_hui()`, jour de Zurich) : le jour même s'il est un 1er, sinon le 1er du mois
     suivant ; s'il précède le 1er du mois de l'entrée, ce dernier ; **aucun `J`** si la fin du bail précède `J`. Les
     factures sont datées du 1er (B4) ; la règle se recontrôle contre les mois que facture la ligne de la 80-2a du fichier d'epic (L9) ;
   - bail **non facturable** → `null` : archivé, ou sans `J` (bail terminé, ou qui le sera avant le prochain 1er) —
     Q-N5 (réponse du 2026-12-24), élargie par le point 5 ; un bail à venir (`upcoming`) reste facturable. Un archivé
     réactivé retrouve son avertissement ;
   - **bail codé** : `premier_refus_de_fond(code, a_une_activite, statut à J)` (**dépendance**, fonction commune du
     contributeur, `kesh-core` `vat_lines_documents`, § *Ce qui attend le contributeur* ; **`a_une_activite` : `true`**
     — aligné au T7 sur la fonction réelle, dont la documentation demande `true` à tout appelant qui n'est pas raccordé
     aux activités des codes, lesquelles n'existent pas encore ; la fiche disait « la valeur que passe la facture,
     `false` ») ; `Inactif` → `inactive` ; `NonAssujetti(HorsInscription)` →
     `not_registered`, `NonAssujetti(AnneeNonReglee)` → `year_not_set` (Q-N3) ; `HorsMethode(_)` → `not_valid_for_method`
     (dont l'option, chiffre 205, en TDFN et au taux forfaitaire : art. 77 al. 3 et 97 al. 3 OTVA, relecture du
     contributeur, C1) ; `None` → `null`. **Écart relevé au T7** : `RaisonHorsMethode` a trois raisons,
     `MethodesDuCode`, `OptionNonAdmise` et **`ActiviteManquante`** (vente imposable sans activité en TDFN ou au
     forfait, contre-prestations convenues), que la fiche ne connaissait pas. Le bail passant `true`, cette raison
     **ne sort jamais du bail** ; le `match` du bail la nomme quand même (bras exhaustif, sans `unreachable!()`,
     rendu `not_valid_for_method`), pour qu'une raison neuve oblige à décider. Aucun autre traitement.
     L'ordre des refus est celui de la fonction commune : le bail ne le réécrit pas.
     Code inconnu et genre restent à l'appelant (contrat de la fonction) : un code introuvable dans la société rend
     `null` (ci-dessous). **L'option est jugée plus strictement que par la validation d'une facture** de la dernière
     release, qui ne juge que les méthodes du code : écart assumé, dit au manuel et au guide de l'API en une phrase.
     *(Jusqu'au T7, ce bras rendait `None` provisoirement ; il appelle la fonction commune depuis `b634ae024`.)* ;
   - **bail sans code** → `code_required` si et seulement si `service_documents_codes(statut à J)` rend `Servi`
     (assujettie, méthode effective, contre-prestations convenues) **et** `!defaut_utilisable` ; sinon `null`.
     **`defaut_utilisable`** (prédicat lu au code, § *État des lieux*, *Quand `VAT_CODE_REQUIRED` est levé*, dans sa
     forme la plus simple, calculé dans la fonction sur `defaut`) : `defaut` est présent (le compte du loyer porte un
     `default_vat_code_id` qui est dans la liste de la société), **actif**, **de vente admis** (`code_de_vente_admis`)
     et **sans catégorie de taux** — la ligne d'un bail sans code est à 0 % (règle du lot, ligne de la 80-2a du fichier
     d'epic, non du code de la facture : à recontrôler, Dev Notes L9), et la proposition n'est posée au brouillon que si son taux concorde avec celui de
     la ligne. **Limite écrite** (cas rare, ne fausse pas les comptes : la validation refuse, le compte rendu du lot le
     dit) : les équivalences et le filtre de méthode de `proposer_code_du_defaut`, et une catégorie sans taux à `J`
     (`SansTaux`, posée quand même), ne sont pas reproduits ;
   - sinon `null`.
   Un code `EXCLU` (sans catégorie) ne porte donc aucun avertissement chez une société non inscrite au prochain loyer ;
   `OPTION` porte `not_registered` dès que la société ne l'est pas. **Bornes du jour** (aujourd'hui le 2026-12-24,
   `J` = 2027-01-01, **années 2026 et 2027 réglées** sauf mention contraire) : une inscription finie le 2026-12-31
   rend `not_registered` ; une inscription qui finit le 2027-01-01 rend `null` (prédicat de `status_at_on`,
   `registeredTo` ≥ jour) — l'année 2027 non réglée, ce même cas rendrait `year_not_set` (motif `AnneeNonReglee`). **Angles morts écrits, non codés** (L4,
   M6) : (i) une catégorie sans taux à la date du loyer : `vatCodeIssue` ne le dit pas, la pré-passe non plus (elle jette
   l'avertissement, § *État des lieux*) : la 80-2a juge ce cas elle-même ; (ii) seul le **prochain** loyer est jugé : une
   fin d'inscription, un changement de méthode ou une année non réglée **après** `J` ne se voit qu'au lot du mois
   concerné ; (iii) un bail `EXCLU` (ou sans code) d'une société inscrite dont l'année de `J` n'est pas réglée ne porte
   aucun avertissement (`service_documents_codes` rend `NonAssujetti`, `kesh-core/src/accounting/vat_lines_documents.rs`
   l. 203-217) : Q-N6 — le manuel le dit en une phrase (AC-16) et le **lot de la 80-2a refusera** le loyer d'une date
   **couverte par une inscription** dont l'année n'est pas réglée (motif `AnneeNonReglee`), quel que soit le code, son
   message disant quoi faire (renvoi à la 80-2a, aucun code ici). **Lecture** : une lecture du statut **par date `J`
   distincte** (une seule d'ordinaire), une seule des codes de la société (`vat_codes::list_by_company(…, true)` puis
   `vat_lines::code_lu`) et le `default_vat_code_id` du compte du loyer par la jointure de lecture du dépôt
   (`repositories/leases.rs`, comme `contactName`) — jamais une lecture par bail. Un code introuvable dans la société
   (état que l'API ne produit pas : clé étrangère `RESTRICT`, contrôle de société à la saisie) rend `null` — angle mort
   écrit, le lot de la 80-2a le refusera (`VAT_CODE_NOT_FOUND`).
9. **Correspondance.** Un test de `kesh-core` éprouve `lease_vat_code_issue` sur une matrice : chaque refus de
   `premier_refus_de_fond` (`Inactif`, `NonAssujetti` des deux motifs, `HorsMethode`) et son absence donnent la valeur
   attendue ; pour un bail sans code, sur les statuts non assujetti des deux motifs et assujetti des trois méthodes et
   des deux contre-prestations, croisés avec `defaut` absent, actif sans catégorie, désactivé, d'une catégorie de taux
   et d'achat. **Attendus littéraux** (validation, boucle 2, passe 1, L2) : le test écrit la valeur attendue de chaque
   case, jamais en appelant `service_documents_codes` — seul « assujettie, effective, convenues » avec un `defaut` non
   utilisable rend `code_required`. La partie « bail sans code » de la matrice entre au T2 ; la partie « bail codé »
   attend la dépendance et entre au T7. La règle de fond n'est écrite qu'une fois, dans la fonction commune, que la
   facture appellera aussi selon le contributeur — **annonce, non fait** : aujourd'hui `refus_de_ligne`
   (`kesh-core/src/accounting/vat_lines.rs` l. 595-628) écrit ses rangs lui-même. Le T7 relève, à la fusion de la
   branche du contributeur, que `refus_de_ligne` appelle bien `premier_refus_de_fond` : alors l'ancien test de
   concordance contre `controler_lignes` tombe (ses deux côtés sortiraient de la même fonction, vrai par
   construction) ; sinon la règle existe deux fois, le test de concordance se garde, et le T7 le dit au Change Log.
   **Relevé du T7 (2026-12-25, `8119203e7`)** : `refus_de_ligne` (`vat_lines.rs` l. 595) et `premier_refus_de_fond`
   (`vat_lines_documents.rs` l. 435) passent tous deux par `refus_de_fond_du_code` (l. 310, appelée l. 618 de
   `vat_lines.rs`) : la règle n'est écrite qu'une fois. **Le bail n'écrit donc aucun test de concordance** ; la
   matrice « bail codé » (`matrice_du_bail_code`), aux attendus littéraux, porte seule la preuve.
10. **Export de souveraineté.** `leases.csv` : la colonne `vat_rate` devient `vat_code_id` (à la même place ; entier, vide
    pour `null`) ; tests d'`exports_global_e2e.rs` (l. 3535-3539, 3595, 4296-4328) et de `csv_tables.rs` (l. 3546)
    adaptés. Le nombre de fichiers et de tables de l'export ne change pas. Le compteur des colonnes `DECIMAL` exportées
    (`exports_global_e2e.rs` l. 3598, recompté depuis `information_schema`, qui compte `leases.vat_rate`) passe de
    `(53, 33, 17, 3)` à **`(52, 33, 16, 3)`**, commentaire l. 3595-3597 complété (« Story 80-1c : − `leases.vat_rate` »).
11. **Guide de l'API** (`docs/api-external.md`) : § *Fiches de bail* réécrit sur le code (présentation, élément de liste
    `vatCodeId` et `vatCodeIssue` avec ses cinq valeurs et sa date de jugement — le prochain loyer, AC-8 —, corps, loyer
    `rentAmount` **hors taxe** (Q-N7), et `currentRent` de même (validation, boucle 2, passe 1, L6), table des refus — la ligne
    `LEASE_VAT_RATE_INVALID` remplacée par les trois codes de vente avec `details`, paragraphe du `PUT`, ordre des refus,
    réactivation) ; `leases.csv` (`vat_code_id`) ; § codes employés (l. 2787-2791) : « *depuis la v0.30.0*, aussi s'il
    est porté par une fiche de bail (`leases.vat_code_id`), archivée comprise » — **passage de TVA du guide, hors de
    la story** (consigne de l'orchestrateur du 2026-12-25) : l'ajout se demande à l'orchestrateur, le § *Fiches de
    bail* dit seul, d'ici là, qu'un code porté par un bail est employé. Le § garde « *Depuis la v0.30.0* (ajout
    sans rupture) ».

### Écran

12. **Types et helpers.** `vatRate` remplacé par `vatCodeId: number | null` (liste, fiche, corps) et `vatCodeIssue:
    LeaseVatCodeIssue | null` (liste, fiche), type fermé des **cinq** valeurs (`code_required` compris). La section (e) de
    `lease-helpers.ts` est remplacée par : `proposedLeaseVatCode(codes, method)` (l'identifiant de l'**unique** code
    **actif** de genre `sale` — non `outside` —, de juridiction suisse et de chiffre **230**, lu par `formBox` et genre —
    jamais par le nom —, **valable pour la méthode de l'année** (`method === null || c.methods.includes(method)`, comme le
    sélecteur, `optionsDuSelecteur` ; relecture du contributeur, C3) ; sinon `null`) ; les chiffres 230 et 205 sont des constantes nommées de `features/leases` (`CHIFFRE_LOYER_EXCLU`,
    `CHIFFRE_LOYER_OPTION` ; L9) ; **`vatCodeIdToSend({ shown, chosen, stored })`** (M4) : le champ affiché → le choix
    en cours ; le champ masqué, ou les codes en vol ou illisibles → **le code relu** (`stored`), jamais `null` à sa
    place (le `PUT` effacerait le code d'un bail opté, AC-5) ; `vatCodeIssueText(issue)` (la clé et le
    repli de chacune des cinq valeurs, exhaustif sur le type) ; **`rentWithVat(rent, rate, issue)`** (Q-N7) : le loyer
    TVA comprise, `rent × (1 + rate / 100)` arrondi au centime, demi-centime vers le haut (arrondi commercial,
    `MidpointAwayFromZero` de `kesh-core/src/types/money.rs` l. 61-69), calculé par `big.js` (déjà importé par
    `lease-helpers.ts` l. 16 ; aides de montant de l'écran relevées au T0, jamais recopiées), ou `null` si `rent` ou
    `rate` est nul, si `rate` vaut zéro, ou si `issue` (le `vatCodeIssue` relu) n'est pas nul (validation, boucle 2,
    passe 1, L4) ; **mise en forme** de la ligne (L5) : `{ $rate }` par `libelleTaux(rate, locale)`
    (`features/vat-rates/vat-rates-at-date.svelte.ts` l. 119, « 8,1 % », décision #2053), `{ $date }` par
    `formatSwissDate` (`lib/shared/utils/swiss-date.ts`), importés tels quels ; **`leaseVatCodeShown(codes, settings, stored)`**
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
    **`method`** = la méthode de l'année au jour de Zurich, lue par `getVatStatus` comme la facture (`InvoiceForm.svelte`
    l. 777-781 ; `null` si la lecture échoue ou si la société n'est pas assujettie), `accountType="Revenue"`, `jurisdiction={JURIDICTION_SUISSE}`, **`idPrefix="lease-f"`** — `VatCodeSelect` y ajoute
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
      choisi : `proposedLeaseVatCode(codes, method)`. Sans jeu installé, avec deux codes au chiffre 230, ou sans code
      au chiffre 230 valable pour la méthode : champ vide, la fiche s'enregistre. **Cas rare écrit, non codé**
      (validation, boucle 2, passe 1, L9) : `method` est la méthode du jour de Zurich, l'avertissement se juge au
      prochain loyer ; en décembre, si la méthode de l'année suivante diffère, le code proposé peut porter aussitôt
      `not_valid_for_method` — l'avertissement le dit, rien ne fausse les comptes.
    - **Loyer hors taxe** (Q-N7, réponse du 2026-12-24 au soir) : le libellé de la colonne du montant du tableau des
      loyers dit « Loyer hors taxe (CHF) » (valeur de `leases-rent-amount` changée, et de `leases-rent-amount-aria`,
      « Loyer hors taxe, ligne { $n } ») ; l'aide `leases-rent-help` gagne la phrase « Saisissez le loyer hors taxe :
      quand le code TVA du bail impose la TVA, la facture l'ajoute. » La colonne de la liste garde « Loyer en vigueur »
      (`leases-col-rent`) : choix assumé (validation, boucle 2, passe 1, L6), le montant affiché étant celui de la fiche,
      hors taxe, et le manuel le disant une fois (AC-16).
    - **Loyer TVA comprise, affiché** (Q-N7) : sous le tableau des loyers, une ligne `data-testid="lease-rent-with-vat"`
      (clé `leases-rent-with-vat`) : « Loyer en vigueur TVA comprise : CHF { $amount } (TVA { $rate } au { $date }),
      à titre indicatif. » Elle s'affiche quand le **code relu** du bail (`stored`, non le choix en cours) porte un taux :
      **le taux vient de `atDate.rate` de ce code dans la liste de `CodesALaDate`**, chargée par `chargerParDefaut()`,
      donc **lu au jour de Zurich** (`atDate.date`, affichée en `{ $date }`) ; le loyer est `currentRent`, relu du
      serveur ; le calcul est `rentWithVat`. Rien ne s'affiche pour un code sans catégorie (`EXCLU` : `rate` nul), sans
      code, sans loyer en vigueur (`currentRent` nul), quand le bail porte un avertissement (`vatCodeIssue` non nul :
      aucune facture ne porterait ce montant ; L4), ni tant que les codes sont en vol ou en échec. Calcul d'affichage
      seul : aucune donnée de plus au bail, aucune colonne à la migration, rien au corps envoyé. Vue aussi en
      Consultation et sur une fiche archivée. **Le montant est indicatif** (validation, boucle 2, passe 1, M1, relu au
      code) : il est arrondi au centime, alors que la facture arrondit son total à 5 centimes quand ce réglage est actif
      (`company_invoice_settings.round_to_5_centimes`, `DEFAULT TRUE`,
      `crates/kesh-db/migrations/20261001000001_invoice_rounding_5_centimes.sql` l. 26) ; le manuel le dit en une
      phrase avec renvoi (AC-16, puce *loyer hors taxe*). **Cas rares écrits, non codés** : un changement de taux entre
      aujourd'hui et le prochain loyer ne se voit pas.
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
      n'est pas relié au champ, à la différence du sélecteur de taux qu'il remplace. L'écart est l'écart **E-11** de la fiche 80-1d (champ
      du code TVA hors `FormField`, erreur non reliée), dont l'issue est à ouvrir par l'orchestrateur ; l'avis
      d'attention écrit hors `Notice` (puce *Avis de la fiche*) relève, lui, de son écart **E-7** ; la variante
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
    `leases-vat-issue-code-required`, `leases-rent-with-vat`, `leases-vat-codes-load-error`,
    `error-lease-vat-code-not-found`, `error-lease-vat-code-inactive`, `error-lease-vat-code-sale-expected` (**quatorze**
    par locale). **Valeurs changées** (×4, clés gardées) : `leases-rent-amount`, `leases-rent-amount-aria`,
    `leases-rent-help` (loyer hors taxe, AC-13) ; leurs **replis Svelte** suivent la valeur fr-CH neuve
    (`LeaseForm.svelte` l. 424-425, 438 et 475 ; validation, boucle 2, passe 1, M3), et le grep de la **valeur**
    ancienne (AC-16, tâche « manuel ») les contrôle. Textes fr-CH proposés (à mesurer au langage clair) :
    - avis `inactive` : « Le code TVA de ce bail est désactivé. Choisissez-en un autre : sinon, Kesh ne préparera pas la
      facture de ce loyer. »
    - avis `not_registered` (relecture du contributeur, point 6 : le texte vaut pour ce code seul, un bail `EXCLU` ou
      sans code étant facturé) : « Ce code TVA impose la TVA, mais la société ne sera pas inscrite à la TVA à la date
      du prochain loyer. Avec ce code, Kesh ne préparera pas la facture. Pour un bailleur non inscrit, choisissez le
      code des loyers exclus, ou aucun code. »
    - avis `year_not_set` : « Ce code TVA impose la TVA, mais l'année TVA du prochain loyer n'est pas réglée. Réglez-la
      dans *Paramètres TVA* : sinon, Kesh ne préparera pas la facture de ce loyer. » (chemin du menu relevé au T0 ;
      titre de la page `vat-settings-title` = « Paramètres TVA »)
    - avis `not_valid_for_method` : « Ce code TVA n'est pas admis pour la méthode de décompte de l'année du prochain
      loyer. Choisissez un autre code : sinon, Kesh ne préparera pas la facture de ce loyer. » (texte revu à la revue
      de code : passe 1, L1, l'ancien « Choisissez un code valide pour cette méthode » égarait quand c'est l'option
      qui est refusée ; passe 2, L1, le texte de la passe 1, qui parlait de l'option et conseillait le code exclu,
      égarait pour un code restreint à une autre méthode : variante simple, vraie dans les deux cas)
    - avis `code_required` : « Ce bail n'a pas de code TVA, et le compte du loyer n'a pas de code par défaut
      utilisable : la facture de ce loyer serait refusée à la validation. Choisissez un code TVA (pour un logement, le
      code des loyers exclus). »
    - ligne `leases-rent-with-vat` : « Loyer en vigueur TVA comprise : CHF { $amount } (TVA { $rate } au { $date }), à
      titre indicatif. »
    - refus : « Ce code TVA est inconnu dans la société. » ; « Ce code TVA est désactivé : choisissez un code actif. » ;
      « Ce code TVA n'est pas un code de vente : un bail porte un code de vente ou hors champ. »
    Les gardes i18n (`i18n-keys.test.ts`, `lint-i18n-ownership`, `sitesTotal`) se recomptent depuis la source. Deux
    autres gardes de textes bougent (validation, passe 2, L4) : `crates/kesh-api/tests/textes_coherents.rs`
    (`les_replis_rust_suivent_le_catalogue`, l. 1264-1280) perd la ligne `error-lease-vat-rate-invalid` et **gagne**
    les trois clés `error-lease-vat-code-*`, et son commentaire « les 22 clés des refus de la fiche de bail » passe à
    **24** (22 − 1 + 3) ; `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`, qui relève les fonctions de libellé
    par leur nom (`*Label`, `*Text`, `*Display`), gagne `vatCodeIssueText` (+ 1, `conforme` + 1) — aucun helper du
    taux retiré ne porte un tel nom ; total recompté par la garde (263 au relevé de la l. 707). Les
    phrases « Kesh ne préparera pas la facture » décrivent le lot de la 80-2a : voir Dev Notes (L9). Les textes des
    avis du bail codé (`inactive`, `not_registered`, `year_not_set`, `not_valid_for_method`) s'écrivent au T3 avec les
    autres : `vatCodeIssueText` est un helper pur, testable sans la dépendance ; seul leur affichage sur une fiche
    attend le T7.

### Manuel

16. **Tâche « manuel »** — `factures-recurrentes.tex`, **tous les sites** relevés en passe 1 (§ *État des lieux*) :
    l. 20 (procédure de création : « Choisissez le *Compte du loyer* et, s'il s'affiche, le *Code TVA* ») ; l. 56
    (« Saisissez le nouveau montant dans *Loyer hors taxe (CHF)* » : le champ renommé, validation, boucle 2, passe 1,
    M3) ; § 
    `sec:bail-compte-tva`, retitré « Choisir le compte du loyer et le code TVA » (le `\label` reste), concept l. 89
    (« Le code TVA dit comment ces factures traitent la TVA »), étape l. 95 « Choisissez un code dans *Code TVA*
    (facultatif) » ; R542, R544, R545 et R553 **remplacées**, R543 gardée et reformulée sur le code ; **R575** (l. 198)
    complétée : « Kesh contrôle le locataire, le compte et le code TVA seulement s'ils changent » (la règle s'écrit une
    fois : la règle neuve « le code se contrôle… » ci-dessous renvoie à R575 au lieu de la redire) ; règles neuves
    numérotées à la suite du plus grand `% R###` relevé au T0 sur `docs/manual/fr/` de **toutes les branches distantes
    déjà connues du dépôt** (sans `git fetch` d'une autre branche) **et** après les plages réservées par les fiches
    ouvertes de la même release — la fiche fix-2218 réserve « à partir de R1914 » : la 80-1c prend la suite de sa
    plage, jamais R1914 (validation, boucle 2, passe 2, L5 ; aucune garde ne refuse un doublon ; R1913 en passe 1). Au T4, grep de
    propagation sur tout `docs/manual/fr/` et `docs/api-external.md` : `grep -rn -iE "taux de TVA|vat_rate|vatRate"`,
    puis `grep -n -iE "taux" factures-recurrentes.tex` ; chaque site qui parle du bail est traité, les autres (taux de
    référence, taux des articles) se déclarent au Change Log. **Grep de la valeur du libellé renommé** (M3), au T3
    pour l'écran et au T4 pour le manuel, sur `docs/`, `frontend/src/` et `crates/kesh-i18n/` :
    `grep -rnF "Loyer (CHF)"` et `grep -rnF "Loyer, ligne"`, puis, pour chacune des trois autres locales, les
    anciennes valeurs de `leases-rent-amount` et `leases-rent-amount-aria`, lues dans son catalogue au T0, greppées de
    même (`-F`) ; il ne doit rester que les sites déclarés au Change Log (aucun attendu : catalogues, replis Svelte
    l. 438 et 475 et manuel l. 56 changent). **Chaque règle visible** :
    - **quel code pour quel loyer** : logement (et toute location exclue) → le code de vente au chiffre 230 (« EXCLU » du
      jeu suisse, qui va aux chiffres 200 et 230 du décompte) ; loyer imposé par option (art. 22 LTVA), bailleur inscrit
      → le code au chiffre 205 (« OPTION », qui va aux chiffres 200, 205 et au chiffre de son taux ; relecture du
      contributeur, C2) ; **bailleur non inscrit** (cas c), deux situations (§ *Vocabulaire*) : une **société sans
      inscription** ne voit pas le champ (règle écrite à la puce *bail sans code*, ici un renvoi) ; une société **non
      inscrite au prochain loyer** mais qui a une inscription passée ou future voit le champ et pose le code au
      chiffre 230, ou aucun code (renvoi à la puce *avertissements* pour un code qui impose la TVA). Dans les deux cas,
      ses factures de loyer **ne portent pas de montant de TVA**. Le manuel ne dit rien de plus sur la présentation de
      la facture (colonne ou mention de TVA au PDF) : c'est l'objet de la story de l'issue #2218 (v0.30.0), qui l'écrira ;
    - **loyer mixte** (relecture du contributeur, point 7) : un objet dont une part est exclue (logement) et une part
      imposée par option (local commercial) se tient en **deux fiches de bail**, une par traitement de TVA, chacune avec
      son code et sa part du loyer ; chacune donne sa facture du mois (B3) ;
    - **loyer hors taxe** (Q-N7, réponse du 2026-12-24 au soir ; **la phrase s'écrit une fois, ici**) : « Saisissez le
      loyer hors taxe. Quand le code du bail impose la TVA, la facture l'ajoute au loyer : une ligne de facture est
      toujours hors taxe. La fiche affiche, à titre indicatif, le loyer en vigueur TVA comprise, au taux du code au
      jour même. Ce montant est arrondi au centime ; la facture arrondit son total à 5 centimes quand ce réglage est
      actif (voir le chapitre de la facturation, \ref{sec:facturation}, § *Le total arrondi à 5 centimes*). »
      (Validation, boucle 2, passe 1, M1 : un renvoi, la règle de l'arrondi n'est pas redite ; le § n'a pas de
      `\label`, d'où le renvoi au chapitre.) La deuxième phrase vaut pour toute facture (`PriceTypeNotServed`, § *État des lieux*), non pour le
      seul lot : elle n'est pas une phrase du lot ;
    - **méthode de décompte** : l'option est exclue en méthode des taux de la dette fiscale nette et au taux forfaitaire
      (art. 77 al. 3 et 97 al. 3 OTVA) ; un bail au code de l'option d'une société dans l'une de ces méthodes porte
      l'avertissement « méthode » (renvoi à la puce *avertissements*, qui porte la règle). **Phrase conditionnelle** :
      elle ne s'écrit qu'avec la dépendance (`premier_refus_de_fond` dans la branche) ; sans elle, la story ne se clôt
      pas (§ *Ce qui attend le contributeur*) ; elle s'écrit au **T7** ;
    - **année TVA de la date du loyer** (M6 ; Q-N6, réponse du Project Lead du 2026-12-24, précisée le soir) : « Réglez
      l'année TVA avant de préparer le lot de son premier mois (en décembre, l'année suivante). » ; et, **phrase du lot**
      (L9, à recontrôler contre la ligne de la 80-2a du fichier d'epic) : « Pour une date couverte par l'inscription de la société, si l'année
      TVA de cette date n'est pas réglée, Kesh ne prépare aucune facture de loyer, quel que soit le code du bail : le
      compte rendu du lot demande de régler l'année dans *Paramètres TVA*, puis de relancer le lot. » Le refus est codé
      par la 80-2a, non ici ;
    - une place de parc louée seule et imposable de plein droit pour un bailleur inscrit prend le **code imposable
      ordinaire** (non le code de l'option ; relecture du contributeur, C2) (R543) ;
    - l'option est exclue pour ce que le locataire affecte exclusivement à l'habitation ; Kesh ne le vérifie pas ;
    - **code des acomptes de charges** (question **C9**, **réponse du contributeur du 2026-12-25, transmise par
      l'orchestrateur** : les charges et frais accessoires du bail **suivent le code TVA du loyer** — ce que la fiche
      supposait, « en principe, elles suivent le loyer ») : une phrase, à côté de la règle existante R581 (les acomptes
      se facturent à part, B3) : « Sur ces factures, donnez aux charges et aux frais accessoires le même code TVA
      qu'au loyer. » Conseil de saisie seulement : les acomptes ne figurent pas sur la fiche (B3), Kesh ne pose ni ne
      contrôle ce code ; ni champ, ni règle, ni écran neufs ;
    - **bail sans code** (puce qui porte la règle d'affichage) : le champ est facultatif ; une société sans inscription
      (aucune inscription saisie, passée, en cours ou future) ne voit le champ que si le bail porte déjà un code. Ce que
      devient la facture d'un bail sans code (phrase **relue au code**, § *État des lieux*, *Quand `VAT_CODE_REQUIRED`
      est levé*) : « Un brouillon sans code reçoit le code par défaut du compte du loyer, s'il convient à la ligne ; une
      société en méthode effective et contre-prestations convenues ne peut pas valider une facture dont une ligne reste
      sans code. » — renvoi à la puce *avertissements* (`code_required`) ;
    - **proposition** : à la création, Kesh propose le code de vente actif au chiffre 230 valable pour la méthode de
      l'année, s'il est le seul ; sinon le champ reste vide ;
    - le code se contrôle à la création et quand il change (renvoi à R575) ; un code désactivé depuis reste sur la
      fiche, avec l'avertissement ; la réactivation d'un bail ne recontrôle pas le code ;
    - **le code du bail n'est pas daté** (cas rare écrit, relecture du contributeur) : un lot relancé pour un mois passé
      prend le code actuel de la fiche (phrase du lot, L9) ;
    - **avertissements** (puce qui porte ces règles) : les cinq cas (code désactivé ; code qui impose la TVA, société
      non inscrite au prochain loyer ; année TVA du prochain loyer non réglée ; code non valable pour la méthode de cette
      année — dont l'option en TDFN ou au taux forfaitaire, phrase conditionnelle ci-dessus ; bail sans code d'une société
      en méthode effective et contre-prestations convenues dont le compte du loyer n'a pas de code par défaut
      utilisable), jugés **à la date du prochain loyer** (le prochain 1er du mois facturable) ; marque « Code TVA à
      revoir » dans la liste, avis sur la fiche ; rien ne bloque l'enregistrement ; ce qui change **après** le prochain
      loyer ne se voit qu'au lot du mois concerné ; un bail archivé, ou terminé avant le prochain 1er, n'en porte pas
      (Q-N5) ;
    - **ce que fait le lot du mois** (phrases à retirer si la 80-2a sort de l'epic, L9) : le taux de la facture vient du
      code, à la date du loyer ; un bail dont le code est refusé à cette date (désactivé, imposé sans inscription, non
      valide pour la méthode ; sans taux à cette date, cas que la 80-2a juge elle-même) n'a pas de brouillon, et le
      compte rendu dit pourquoi ; de même
      d'une année TVA non réglée (puce *année TVA*, Q-N6) ; un code exclu suppose un taux de 0 % actif à la date du loyer
      (cas rare écrit, relecture du contributeur ; à recontrôler contre la 80-2a) ; un brouillon ne suit pas un
      changement de code de la fiche ;
    - un code porté par un bail est **employé**, **même si le bail est archivé** (relecture du contributeur, C4) : le
      chapitre des baux n'écrit que « Un code porté par une fiche de bail, archivée comprise, est employé » avec le
      renvoi à `rapports-comptables.tex`, § *Les codes employés*, qui porte seul la règle (ni suppression, ni
      changement du genre, du chiffre, de la catégorie et des méthodes ; désactivation) — une règle s'écrit une fois
      (validation, boucle 2, passe 2, L6). La liste des emplois de ce § gagnerait « une fiche de bail, archivée
      comprise » : **ce passage est hors de la story** (consigne de l'orchestrateur du 2026-12-25 : les passages de
      TVA de `rapports-comptables.tex` ne se touchent pas ici), l'ajout se demande à l'orchestrateur ;
    - **qui peut faire quoi** : Comptable et Administrateur choisissent le code ; Consultation voit le code,
      l'avertissement et le loyer TVA comprise ; seul l'Administrateur installe le jeu suisse (renvoi, sans redire) ;
    - Kesh ne calcule pas la correction de l'impôt préalable au début ou à la fin d'une option ;
    - **refus** (tableau `keshrefus`) : code inconnu, désactivé, pas un code de vente — avec leurs messages.
    Renvoyer au chapitre de la TVA pour les codes (`sec:codes-tva`, `sec:selecteur-code-tva`), sans les redire (une règle
    s'écrit une fois). **Les phrases données entre guillemets ci-dessus fixent le fond, non la coupe** (validation,
    boucle 2, passe 2, L7) : le chapitre suit le guide de rédaction (25 mots par phrase), et trois d'entre elles le
    dépassent (« Pour une date couverte par l'inscription… », « Un brouillon sans code reçoit… », « Ce montant est
    arrondi au centime… ») ; au T4, elles se coupent en phrases de 25 mots au plus et se mesurent
    (`scripts/langage-clair.py mesure`), comme les textes de l'écran (AC-15). Glossaire : rien de neuf attendu (« code TVA » y est ; à vérifier). PDF non commités ; `make fr`
    pour la compilation seulement.

### Tests rouges d'abord, et mutations

17. **Tests rouges d'abord, et chaque commit compile** (validation, boucle 2, passe 1, M2). Les tests de chaque tâche
    s'écrivent avant son code, **dans la tâche qui porte ce code** (§ *Tâches*), jamais dans une tâche antérieure :
    - un test qui **compile** sur l'arbre courant et rougit par son comportement se commite seul (« test rouge »),
      puis le correctif ;
    - un test dont le rouge est une **erreur de compilation** (champ renommé `vatRate` → `vatCodeId`, fonction ou
      helper neufs) s'écrit d'abord, l'erreur est consignée au Change Log (commande et message), puis il se commite
      **avec** le code de la tâche ; « rougit » se réserve aux comportements (L12). Les tests unitaires de `kesh-core`
      vivent dans le crate (`crates/kesh-core/src/leases/tests.rs`) : un test qui appelle une fonction absente casse
      `cargo build --workspace --all-targets`, clippy et nextest pour tout le workspace.
    Les tests marqués **[T7]** ci-dessous **attendent la branche du contributeur** (`premier_refus_de_fond`) et
    n'entrent qu'à la tâche finale ; tous les autres se jouent sans elle.
    - `kesh-core` : matrice de `lease_vat_code_issue` (AC-9) — partie « bail sans code » au T2, partie « bail codé »
      **[T7]**, écrite contre la signature réelle relevée à la fusion ; **[T7] test de concordance,
      conditionnel** (AC-9 ; validation, boucle 2, passe 2, L4) : seulement si, à la fusion, `refus_de_ligne`
      n'appelle **pas** `premier_refus_de_fond` — il compare alors `lease_vat_code_issue` aux rangs 2 à 4 de
      `controler_lignes`, sur la matrice « bail codé » de l'AC-9, et vit dans `crates/kesh-core/src/leases/tests.rs`
      (un test, non du code de production) ; si la condition ne joue pas, son absence se consigne au Change Log ;
      `prochain_loyer_facturable` : jour même un 1er → lui-même ; 24 décembre → 1er janvier ; entrée le 15 mars,
      aujourd'hui en janvier → 1er mars ; fin le 31 décembre, aujourd'hui le 24 → aucun `J` ; fin le 15 janvier,
      aujourd'hui le 24 décembre → 1er janvier ;
    - `kesh-db` (`leases_repository.rs`) : création et modification avec `vat_code_id` posé et `null` ; un `PUT` qui ne
      change que le code n'est pas un no-op (version + 1, audit) ; instantané `vatCodeId` ; `in_use_ids` contient le code
      d'un bail archivé ; `toute_cle_vers_vat_codes_est_triee` (rougit après la migration, avant `EMPLOIS`) ;
    - `kesh-api` (`leases_e2e.rs`, jeu suisse installé par `vat_codes::install_swiss_set_in_tx`, inscription et année
      posées par les aides de `tests/common/`) : `POST` sans code → `201`, `vatCodeId` et `vatCodeIssue` `null` ; avec
      `EXCLU` → `201`, `null` ; code d'achat → `400 VAT_SALE_CODE_EXPECTED`, `details.field = "vatCodeId"`, message du
      bail ; code désactivé → `400 VAT_CODE_INACTIVE` ; code d'une autre société → `400 VAT_CODE_NOT_FOUND` ; code
      désactivé **après** l'enregistrement : `PUT` qui le garde → `200` (T1), et `vatCodeIssue = "inactive"`
      **[T7]**, `PUT` qui passe à un autre code désactivé → `400` (T1) ; **[T7]** `OPTION` chez une société non
      inscrite au prochain loyer → `201` et `"not_registered"` ; **[T7]** inscrite, année non réglée → `"year_not_set"` ;
      **[T7]** inscrite, méthode hors des méthodes du code → `"not_valid_for_method"` — **ordre de création imposé**
      (M5) : le code est créé restreint (`POST /vat-codes`, méthodes sans celle de l'année) **avant** d'être posé sur le
      bail, un code employé ayant ses méthodes figées (AC-3) ; bail **sans code** au `code_required` (ci-dessous)
      archivé → `null`, réactivé → `"code_required"` revient (T2, sans la dépendance) ; bail terminé (`ended`), ou qui
      finit avant le prochain 1er → `null` (Q-N5, point 5 ; T2, sur le même bail sans code) ; **jugement au prochain
      loyer, dans la route** (T2, sans la dépendance ; validation, boucle 2, passe 2, L3) : bail sans code, compte du
      loyer sans code par défaut, société en méthode effective et contre-prestations convenues dont l'inscription
      finit le 2026-12-31, aujourd'hui le 2026-12-24 (horloge injectable), années 2026 et 2027 réglées → `null`
      (au jour même, il rendrait `code_required`) ; **[T7]** `OPTION` chez
      une société en TDFN → `"not_valid_for_method"` (C1) ; **`code_required`** (T2) (société inscrite, méthode effective, contre-prestations convenues, année réglée) :
      bail sans code, compte du loyer sans code par défaut → `"code_required"` ; défaut au code `EXCLU` actif → `null` ;
      défaut à un code d'une catégorie de taux → `"code_required"` ; défaut désactivé → `"code_required"` ; même bail
      chez une société en TDFN, en contre-prestations reçues, ou dont l'année de `J` n'est pas réglée → `null` ; la liste
      porte le
      même `vatCodeIssue` que la fiche ; `inUse` du code ; audit `lease.created` avec `vatCodeId` et `vatCode` ; un
      corps qui porte encore `vatRate` n'a pas d'effet ; **`PUT` sans `vatCodeId`, puis `PUT` avec `vatCodeId: null`**,
      sur un bail codé → `200`, code effacé, version + 1, audit `before`/`after` (AC-5, M4) ; **[T7]** **bornes du
      prochain loyer**, bail au code `OPTION`, par l'horloge injectable (`state.horloge`, patron de
      `jour_suisse_nuit_e2e.rs`), aujourd'hui le 2026-12-24, **années 2026 et 2027 réglées** sauf dans le troisième
      cas (L3) : inscription finie le 2026-12-31 → `"not_registered"`, inscription qui finit le 2027-01-01 → `null`,
      année 2027 non réglée (2026 réglée) → `"year_not_set"` (AC-8, M4, point 5). Les tests de `LEASE_VAT_RATE_INVALID`
      (l. 679-687, 855-881) sont retirés. **Tests existants à adapter** (L2, relevé de la passe 1, à confirmer au T0) :
      `leases_e2e.rs` l. 245, 334, 442, 450 ; `leases_repository.rs` l. 77 ; `admin_full_import_e2e.rs` : l'aide
      `poser_baux` (l. 9436-9455, deux `INSERT INTO leases (…, vat_rate …)` en SQL brut) et ses **deux** tests,
      `full_import_of_a_backup_without_leases_leaves_them_empty` (l. 9510, appel l. 9529) et
      `full_import_round_trip_keeps_leases_and_rents` (appel l. 9547) — validation, boucle 2, passe 2, L1.
    - export (compteur `DECIMAL` à `(52, 33, 16, 3)`), import (AC-4, AC-10) ; `textes_coherents.rs` (trois clés
      `error-lease-vat-code-*` ajoutées, AC-15) ;
    - frontend : `lease-helpers.test.ts` (proposition : un code 230 actif → son id ; deux → `null` ; aucun → `null` ; un
      code 230 désactivé, d'achat ou `outside` → ignoré ; un code 230 dont les méthodes n'incluent pas la méthode de
      l'année → ignoré, `method` nul → retenu (C3) ; texte des cinq avertissements (`vatCodeIssueText`, helper pur :
      T3) ; **`rentWithVat`** : `("1000.00", "8.1", null)` → `"1081.00"` ; demi-centime `("1005.00", "8.10", null)` →
      `"1086.41"` (1086.405, arrondi vers le haut ; L5) ; `rate` nul ou zéro → `null`, `rent` nul → `null`, `issue` non
      nul → `null` (L4) ; place des trois refus
      (`field`, clé **`vat-code`**, AC-12) ;
      **`vatCodeIdToSend`** (M4) : champ affiché → le choix ; champ masqué, codes en vol, codes illisibles → le code
      relu, **jamais `null` quand un code était relu** ; création champ masqué → `null`) ; **affichage du champ** (M4) :
      société sans inscription et bail sans code → masqué ; même société, bail codé → affiché ; société radiée (une
      inscription passée) → affiché ; société inscrite qui n'a que des codes d'achat actifs → masqué — test Vitest
      sur **`leaseVatCodeShown`** (AC-12), le helper que `LeaseForm` appelle, jamais sur `vatDefaultShown` seul, déjà
      testé chez les comptes (validation, passe 2, L2 ; mutation **M-affichage**, AC-18) ;
      `formulaires-inventory.test.ts` passe au vert avec la table à 47 lignes ; E2E `frontend/tests/e2e/leases.spec.ts`
      réécrit sur le code (création qui reçoit la proposition et son aide ; bail au code `OPTION` d'une société inscrite
      → ligne `lease-rent-with-vat` visible, absente au code `EXCLU` — T3 ; **[T7]** bail dont le code est désactivé
      par l'API → marque dans la liste, avis sur la fiche, enregistrement possible, changement de code qui fait
      disparaître l'avis) ;
      **le test crée et désactive son propre code** (`POST /vat-codes`), il ne touche à aucun code semé que d'autres
      specs partagent, et ce code **ne porte pas le chiffre 230** (sinon la proposition, qui exige l'unique code 230,
      tombe selon l'ordre des tests ; L2) ; le test de la proposition exige une société inscrite et le jeu suisse :
      **`seedTestState('with-company')` ne pose ni l'un ni l'autre** (`routes/test_endpoints.rs` l. 172-200,
      `seed_accounting_company` : quatre taux, aucun code, aucune inscription ; validation, boucle 2, passe 2, L2) ;
      le spec les pose lui-même par l'API, au patron de `journal-entry-line-attributes.spec.ts` (l. 5 et 216 : `POST
      /api/v1/vat-codes/swiss-set`, inscription et années réglées) — sans quoi `leaseVatCodeShown` masque le champ
      dans tous ses tests ; sélecteurs `data-testid`. Tests
      E2E existants à réécrire (L2, à confirmer au T0) : `leases.spec.ts` l. 83-101, 389-403, 444-500, 613-636, 638-650
      et l'aide `leaseViaApi` (l. 60).
18. **Mutations** (protocole de la 80-1b : copie, mutation, `touch`, test, restauration, `touch` ; `npm run build` avant et
    après une mutation que seul l'E2E prouve) ; le Change Log nomme le test qui rougit et la commande :
    - **M-emploi** : `("leases", "vat_code_id")` retiré d'`EMPLOIS` ;
    - **M-jour** (point 5 ; au **T5**, sans la dépendance — validation, boucle 2, passe 2, L3) : l'avertissement jugé
      au jour de Zurich au lieu du prochain loyer (le test du T2 « bail sans code, inscription finie le 2026-12-31,
      aujourd'hui le 24 → `null` » doit rougir ; les bornes du bail `OPTION` restent des tests [T7]). *(M-ordre des passes 1 à 3 tombe : l'ordre
      des refus est celui de la fonction commune du contributeur, non du bail.)*
    - **M-défaut** (`code_required`) : `defaut_utilisable` réduit à « le compte porte un code par défaut » (le test
      « défaut à un code d'une catégorie de taux → `code_required` » doit rougir) ;
    - **M-relu** : `vatCodeIdToSend` qui envoie `null` quand le champ est masqué (le test Vitest de `vatCodeIdToSend`
      doit rougir ; M4) ;
    - **M-change** : le code contrôlé à chaque `PUT` (le `PUT` qui garde un code désactivé doit rougir) ;
    - **M-archivé** : `vatCodeIssue` calculé pour un bail archivé (le test du bail sans code archivé doit rougir) ;
    - **M-proposition** : `proposedLeaseVatCode` qui prend le premier code au chiffre 230 au lieu de l'unique ;
    - **M-affichage** (validation, passe 2, L2) : `leaseVatCodeShown` qui rend toujours `true` (le test Vitest
      « société sans inscription, bail sans code → masqué » doit rougir), puis qui omet le filtre `codesDeVente` (le
      test « codes d'achat seuls → masqué » doit rougir).

### Recette visuelle

19. Captures (thème clair ; base de démonstration jetable ; rien sur le NAS), rangées dans `kesh-gate-logs/e80/80-1c/`,
    jointes au Dev Agent Record et au prompt de la revue : fiche neuve d'une société inscrite avec la proposition « EXCLU »
    et son aide ; code `OPTION` choisi et son aide, avec la ligne « Loyer en vigueur TVA comprise » ; colonne « Loyer
    hors taxe (CHF) » ; liste ouverte du sélecteur ; l'avis `code_required` sur la fiche ; liste avec la marque
    « Code TVA à revoir » et son infobulle (sur ce bail) ; **[T7]** chacun des quatre avis d'un bail codé
    (`inactive`, `not_registered`, `year_not_set`, `not_valid_for_method` ; pour ce dernier, le code restreint est créé
    avant d'être posé sur le bail, AC-17) ; fiche d'une société sans inscription sans code (champ
    masqué) et avec un code porté (champ visible) ; fiche d'une société radiée (champ visible) ; fiche vue par
    Consultation ; refus « code désactivé » (second onglet
    qui désactive le code entre le chargement et l'enregistrement) ; liste et fiche en allemand à 1280 px.

## Tâches

- [x] **T0** : relevés : numéros de ligne de l'état des lieux ; plus grand `% R###` du manuel sur toutes les branches
  distantes connues et plages réservées par les fiches ouvertes (fix-2218 dès R1914 ; AC-16) ; `409 VAT_CODE_IN_USE` au
  `DELETE` d'un code employé (confirmé) ; `deny_unknown_fields` absent de `LeaseRequest` ; aides de test d'inscription
  et d'année (`crates/kesh-api/tests/common/`) ; le jeu suisse **et** l'inscription de la société dans la base de l'E2E
  (absents de `seedTestState('with-company')` : le spec les pose par l'API, AC-17) ; tests existants à adapter (AC-17, L2) ; réponse de la route à une violation de
  clé étrangère sur `vat_code_id` (AC-6, L8) ; colonne du code court de `vat_codes` (AC-2) ;
  `grep -rn "sameRate" frontend/src` ; aides de montant de l'écran pour `rentWithVat` ; chemin du menu vers
  *Paramètres TVA* ; présence de `premier_refus_de_fond` dans la branche (`grep -rn premier_refus_de_fond crates`) et
  sa signature réelle ; anciennes valeurs de `leases-rent-amount` et `leases-rent-amount-aria` dans les catalogues
  de-CH, it-CH et en-CH, pour le grep de la valeur (AC-16, M3) ; comment obtenir sur la base de démonstration une
  société en méthode effective et contre-prestations convenues dont le compte du loyer n'a pas de code par défaut
  (capture `code_required`, AC-19), et comment y poser une inscription et une radiation (la base de démonstration
  installe le jeu suisse, sans inscription : captures « société inscrite » et « société radiée » de l'AC-19 ;
  validation, boucle 2, passe 2, L2). Vérifier que la migration n'est toujours pas
  publiée (`git ls-tree origin/main crates/kesh-db/migrations/ | grep leases` vide, aucun tag nouveau).
*Ordre (validation, boucle 2, passe 1, M2)* : chaque commit compile, et chaque contrôle demandé se joue au moment où
il est demandé. Les T0 à T6 se font **sans** la fonction commune du contributeur ; tout ce qui en dépend est regroupé
dans le **T7**, tâche finale. Les tests suivent la règle de l'AC-17 (écrits avant le code, dans la tâche du code).

- [x] **T1** — **Serveur : données et contrat** (AC-1 à AC-7, AC-10 ; AC-11 hors `vatCodeIssue`) : migration,
  `migrations.sha384`, squash, audit d'idempotence, P6 consigné ; entité, dépôt, `EMPLOIS`, `backup.rs` ; **et, dans
  la même tâche**, ce que le retrait de `Lease.vat_rate` casse dans `kesh-api` : corps `vatCodeId`, contrôle du code
  (`LeaseError::VatCode`), retrait de `check_vat_rate` et de `LEASE_VAT_RATE_INVALID`, export `vat_code_id`, guide
  (sauf `vatCodeIssue`), `textes_coherents.rs` et les trois clés `error-lease-vat-code-*` (×4) dont la garde a
  besoin — sans quoi le workspace ne compile pas. Tests de `kesh-db`, de l'import, de l'export et de `leases_e2e.rs`
  qui ne lisent pas `vatCodeIssue`. **Gate complet** (exception `kesh-db`), commit(s).
- [x] **T2** — **Avertissement, sans la dépendance** (AC-8, AC-9 partie « bail sans code », AC-11 `vatCodeIssue`) :
  `prochain_loyer_facturable` et `lease_vat_code_issue` dans `kesh-core` — bail non facturable, bras « bail sans
  code » (`code_required`, `defaut_utilisable` dans la fonction) ; **le bras « bail codé » rend `None`
  provisoirement**, commentaire qui renvoie au T7 ; lecture du `default_vat_code_id` du compte du loyer par la
  jointure du dépôt ; champ `vatCodeIssue` aux réponses ; tests `code_required`, archivé/réactivé et terminé sur un
  bail sans code (AC-17). Gate complet, commit(s).
- [x] **T3** — **Écran et textes** (AC-12 à AC-15) : types, helpers (dont `vatCodeIssueText` pour les cinq valeurs
  et `rentWithVat`), `LeaseForm`, liste, quatre locales, replis Svelte ; ligne `LeaseForm.svelte` retirée de
  `formulaires-inventory.test.ts` et total recompté (47) ; `leases.spec.ts` réécrit hors scénario **[T7]** ; grep de
  la valeur du libellé renommé (AC-16) côté écran et catalogues. Frontend (`check`, `lint-i18n-ownership`,
  `test:unit`, `build`), commit(s).
- [x] **T4** — **Manuel** (AC-16, tous ses sites dont l. 20, 56, 89, 95 et R575), grep de propagation de l'AC-16 et
  grep de la valeur du libellé renommé consignés, liste de contrôle des règles au Change Log, commit. Les phrases de
  l'année TVA non réglée (Q-N6), du loyer hors taxe et de l'arrondi (Q-N7, M1) s'écrivent ; celles du lot sont
  recontrôlées contre la ligne de la 80-2a du fichier d'epic (Dev Notes, L9). **N'est pas écrite ici** : la phrase
  de l'option en TDFN et au taux forfaitaire (T7). Celle du code des acomptes de charges (C9) s'écrit : le
  contributeur a répondu le 2026-12-25 (les charges suivent le code du loyer, AC-16).
- [x] **T5** — **Mutations et recette sans la dépendance** : les huit mutations de l'AC-18, M-jour comprise (sur
  le test du T2) ; captures de l'AC-19
  sauf celles marquées **[T7]**.
- [ ] **T6** — **Point d'attente** : gates complets sur l'arbre sans la dépendance, base remise à zéro avant
  (CLAUDE.md § *Base de gate*) : Rust (`fmt`, `build`, `clippy`, tests ; `scripts/gate-ci.sh`), frontend, **E2E
  complet** sous `LANG=fr_CH.UTF-8` sur une SPA reconstruite ; push de la seule branche
  `story/80-1c-code-tva-du-bail`. Le Dev Agent Record dit ce qui a tourné et ce qui attend le T7. **Q-N8** (si la
  fonction commune tarde) est une question **ouverte** du Project Lead : la story ne la tranche pas.
- [x] **T7** — **Tâche finale : ATTEND LA BRANCHE DU CONTRIBUTEUR** (`premier_refus_de_fond` fusionnée dans
  `epic/80-baux-loyers`, revue indépendante de la fusion faite ; § *Ce qui attend le contributeur*) :
  signature réelle relevée, AC-8 aligné si elle diffère ; relevé que `refus_de_ligne` appelle `premier_refus_de_fond`
  (AC-9 : sinon le test de concordance se garde) ; bras « bail codé » de `lease_vat_code_issue` (le `None`
  provisoire disparaît) ; tests **[T7]** de l'AC-17 (matrice « bail codé », `inactive`, `not_registered`,
  `year_not_set`, `not_valid_for_method`, `OPTION` en TDFN, bornes du prochain loyer, scénario E2E de la marque et de
  l'avis ; test de concordance conditionnel, AC-17) ; captures **[T7]** de l'AC-19, et **recontrôle des captures du
  T5 qui montrent un code `OPTION`** (la ligne TVA comprise n'est attendue que sans avertissement : sous le `None`
  provisoire elle s'affiche quelle que soit l'inscription ; les reprendre si l'état change — validation, boucle 2,
  passe 2, L8) ; phrase du manuel de l'option en TDFN et au taux
  forfaitaire (AC-16) ; gates complets et **E2E complet** comme au T6, base remise à zéro avant ; Dev Agent Record ;
  push de la seule branche `story/80-1c-code-tva-du-bail`. La story ne se clôt pas sans le T7 (sauf réponse
  contraire du Project Lead à Q-N8).
  *Cochée le 2026-12-25 pour le développement (Change Log, « T7 ») : les gates complets et l'E2E complet n'ont pas
  tourné dans cette tâche, ils restent à l'orchestrateur avec le T6 ; seuls les contrôles ciblés du Dev Agent Record
  ont tourné.*

## Dev Notes

- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test `kesh_<clé>` ; toute base qui a vu l'ancienne
  version de la migration se recrée (§ État des lieux).
- **Gate complet même en cours de boucle** : la fiche touche `crates/kesh-db/migrations/` et un repository (exception
  `kesh-db` du CLAUDE.md).
- **Ce que la 80-2a devra réécrire.** Dans le fichier d'epic, sa ligne « le taux de TVA du bail passe par la même
  vérification serveur que toute facture (`verify_vat_rates_against_db`, qui refuse un taux désactivé) … » ne vaut plus.
  Elle devient : le lot juge le **code** du bail à la date du loyer par la pré-passe existante
  (`vat_lines::pre_passe_par_positions`, rangs 1 à 4) ; code refusé à cette date (désactivé, non inscrit — Q3 —, non
  valide pour la méthode) → **pas de brouillon**, le bail entre au compte rendu avec le code d'erreur existant ; une
  **catégorie sans taux** à la date n'est **pas** refusée par la pré-passe, qui en jette l'avertissement (relecture du
  contributeur, point 3, relu au code) : la 80-2a juge ce cas elle-même ; code admis → une ligne codée (code **saisi**), taux du code à la date ; bail sans code → une ligne à
  0 % sans code saisi, la proposition ordinaire de `main` joue, et le taux passe `ensure_rates_valid` à la date ;
  `VAT_CODE_REQUIRED` et `VAT_DOCUMENT_NOT_CODED` de la validation passent dans `failed[]` et la réponse du lot. Le
  fichier d'epic porte cette réécriture, corrigée le 2026-12-24 au soir (point 3) ; la fiche 80-2a la reprendra. **S'y
  ajoute Q-N6** (réponse du Project Lead du 2026-12-24, précisée le soir) : le lot **refuse** — aucun brouillon — le
  loyer d'une date **couverte par une inscription** dont l'année TVA n'est pas réglée (motif `AnneeNonReglee` ; une
  date hors inscription n'est pas concernée), quel que soit le code (ou sans code) ; le compte rendu dit quoi faire :
  « Réglez l'année TVA AAAA dans *Paramètres TVA*, puis relancez le lot. » ; et **Q-N7** : la ligne du loyer est au type
  de prix `net` (seul servi), le loyer de la fiche s'entendant hors taxe. Le fichier d'epic porte les deux depuis le
  2026-12-24 au soir.
- **Phrases qui décrivent le lot (L9, comme la 80-1b)** : les avis (« Kesh ne préparera pas la facture… ») et les règles
  du manuel sur le lot décrivent la 80-2a : la puce *ce que fait le lot du mois*, la phrase de l'année TVA non réglée
  (Q-N6), le code non daté d'un lot relancé, le taux de 0 % actif qu'exige un code exclu. (La phrase du bail sans code
  et celle du loyer hors taxe sont relues au code de la facture, non du lot : elles ne sont plus des phrases du lot.)
  S'y ajoute une prémisse du lot que porte l'AC-8 : `defaut_utilisable` exige un défaut **sans catégorie** parce que
  « la ligne d'un bail sans code est à 0 % », règle du lot (fichier d'epic), non du code de la facture. Toutes se
  **recontrôlent contre la ligne de la 80-2a du fichier d'epic** (la fiche 80-2a n'existe pas encore, et la 80-1c
  passe avant elle, Q6) avant d'être écrites au T4 ; la fiche 80-2a reprendra cette liste (validation, boucle 2,
  passe 1, L8). Si la 80-2a sort de l'epic avant le tag, elles se retirent dans la même fiche de sortie (promesse fausse sinon).
- **Course assumée (cas rare sans effet sur les comptes)** : le code se contrôle dans une transaction courte avant
  l'écriture, comme pour l'article ; un code désactivé entre les deux s'enregistre et porte aussitôt l'avertissement
  `inactive` ; le lot le refuse. Ne pas le coder. De même : un code « employé » par un bail enregistré pendant qu'on
  modifie son genre dans un autre onglet.
- **Le cas (c) n'est tenu en entier qu'avec la story de l'issue #2218** (aucune mention de TVA au PDF ni à l'écran d'une
  facture d'une société hors inscription, v0.30.0) : décision du Project Lead, hors de cette fiche. Le manuel de la
  80-1c ne promet ni l'absence de colonne ni l'absence de mention : seulement l'absence de **montant** de TVA (AC-16).
- **TDFN et taux forfaitaire** (relecture du contributeur, C1, 2026-12-24 ; remplace la note de la passe 1, M5) :
  l'option pour les loyers est exclue en TDFN (**art. 77 al. 3 OTVA**, référence confirmée par le contributeur sur
  Fedlex, version du 1.1.2025) et au taux forfaitaire (**art. 97 al. 3 OTVA**). Le contributeur la refuse **par la
  donnée** (une installation existante n'est corrigée que si l'Administrateur réinstalle le jeu suisse) **et par une
  règle** : tout code de vente au chiffre 205 hors méthode effective refusé (`VAT_CODE_NOT_VALID_FOR_METHOD`, raison
  `option_not_allowed`). Cette règle n'est pas dans la branche (grep vide, § *État des lieux*) : elle arrive avec
  `premier_refus_de_fond`, que le bail appelle (AC-8) ; lire les méthodes du code ne suffit pas. Avec la dépendance, un
  bail au code de l'option d'une société en TDFN ou au forfait porte `not_valid_for_method` : la limite de conformité
  des passes 1 à 3 se ferme, et aucune issue n'est à ouvrir pour elle.
- **C2 et C3, confirmés par le contributeur** : `EXCLU` et `OPTION` sont les codes à poser ; une place de parc imposable de
  plein droit prend le code imposable ordinaire ; la proposition par le chiffre 230, jamais par le nom, est acceptée,
  filtrée aussi par la méthode de l'année (AC-12). **C4** : le bail comme emploi est conforme ; l'Epic 86 gèlera
  l'activité d'un code employé (hors de cette fiche).
- **Méthode et documents codés** : une société en TDFN ou au forfait n'est pas servie en documents codés
  (`service_documents_codes`) ; le code du bail n'atteint donc la facture qu'en méthode effective, contre-prestations
  convenues. C'est la 80-2a qui le met en œuvre ; la 80-1c ne promet rien d'autre au manuel que la phrase de l'AC-16.
- **Pas d'automatisme** : la proposition du code 230 se montre dans le champ, l'utilisateur la voit et peut la changer ;
  Kesh ne choisit jamais entre deux codes au même chiffre (champ vide).
- **Taille estimée** : une journée de travail d'agent (cinq modules, mais chacun par des gestes connus : patron de
  l'article, composant existant, dix clés remplacées par quatorze, trois valeurs changées). **Signal de splitting** : une modification de production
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

*Posées au Project Lead le 2026-12-24. Q-N1 à Q-N7 : répondues le 2026-12-24 (oui aux six premières recommandations ;
Q-N7 tranchée le soir), réponses reportées ci-dessous et dans les critères. Q-N8 : **ouverte**, née du contenu neuf.*

- **Q-N1 — Affichage du champ chez une société sans inscription.** Le champ suit `showVatCodeField` et `registrationOf`,
  le patron de l'article : **une inscription de toute période suffit** pour l'afficher. Il est donc masqué pour une
  **société sans inscription** (aucune inscription saisie, passée, en cours ou future) dont le bail ne porte pas de
  code, et visible dès qu'un code est porté. Une société **radiée** (ou inscrite pour une date future) voit le champ :
  un bail opté reste modifiable après une radiation, son code se garde ou se change, et l'avertissement
  « société non inscrite au prochain loyer » le signale. Fiche et manuel emploient ces deux expressions, chacune dans un seul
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
  (iii)), à l'AC-16 (puces *année TVA* et *ce que fait le lot du mois*), au T5 (devenu T4 en boucle 2, passe 1) et
  aux Dev Notes. **Précision du
  2026-12-24 au soir** (avis du contributeur retenu) : le refus ne vaut que si une inscription couvre la date (motif
  `AnneeNonReglee`), et le message dit quoi faire — régler l'année dans *Paramètres TVA*, puis relancer le lot.
- **Q-N7 — Loyer d'un bail opté : hors taxe ou TVA comprise ?** (M7) Avec `OPTION`, le lot ajoutera 8,1 % au loyer de la
  fiche ou l'y lira comme compris, selon le type de prix de la ligne (`net` / `gross`, Epic 85). La mise en œuvre est à
  la **80-2a**. *Recommandation : la 80-1c ne pose aucune donnée* ; règle fixe : le loyer de la fiche s'entend **hors
  TVA** quand le code impose la TVA (usage des baux commerciaux optés, « loyer plus TVA »), la facture ajoute la TVA ;
  une phrase au manuel de la 80-1c le dit (phrase du lot, L9). *Variante* : une colonne « loyer TVA comprise » par bail,
  posée **maintenant** dans la migration non publiée (plus tard, il faudrait une migration de plus) — elle élargit la
  80-1c (base, API, écran, manuel). *Variante la plus simple* : la recommandation. Question soumise aussi au
  contributeur.
  **Réponse du Project Lead, 2026-12-24 au soir** : le loyer **se saisit hors taxe** ; le champ et le manuel le disent ;
  la fiche affiche le montant TVA comprise quand le code porte un taux (calcul d'affichage seul, aucune donnée de plus,
  aucune colonne à la migration). Reporté au § *Décisions*, à l'état des lieux (`PriceTypeNotServed`), à l'AC-11, à
  l'AC-12 (`rentWithVat`), à l'AC-13, à l'AC-15, à l'AC-16 (puce *loyer hors taxe*), à l'AC-17, à l'AC-19, au T2, au T5
  et aux Notes de version. *(Tâches renumérotées en boucle 2, passe 1 : ex-T2 → T1, ex-T5 → T4.)*
- **Q-N8 — Si la fonction commune du contributeur tarde.** La 80-1c attend `premier_refus_de_fond` pour calculer
  `vatCodeIssue` (§ *Ce qui attend le contributeur*) ; l'epic vise `main` vers le 30 décembre. *Recommandation* : si la
  branche du contributeur n'est pas dans `epic/80-baux-loyers` quand le T6 est fini (tâches renumérotées en boucle 2,
  passe 1 ; ex-« reste du T3 »), le bail écrit les rangs
  2 à 4 par les prédicats publics existants (`CodeLu.active`, `exige_l_assujettissement`, `methods.contains`, design des
  passes 1 à 3, avec le test de concordance contre `controler_lignes`), **sans** le refus de l'option en TDFN (phrase
  conditionnelle de l'AC-16 non écrite, issue P2 ouverte), puis passe à la fonction commune dans la story suivante qui la
  reçoit. *Variante* : la story attend la fonction, quitte à sortir de l'epic à la coupure.

### Ce qui attend le contributeur

Relevé au 2026-12-24 au soir (Q-N7 est tranchée : plus rien ne l'attend), ordre des tâches de la boucle 2, passe 1 :

- **Dépendance déclarée : `premier_refus_de_fond`** (C8, relecture du contributeur) —
  `premier_refus_de_fond(c: &CodeLu, a_une_activite: bool, statut: &StatutTva) -> Option<RefusDeCodeDeVente>`, dans
  `kesh-core` `vat_lines_documents`, trois refus (`Inactif`, `NonAssujetti(motif)`, `HorsMethode(raison)`, dont l'option
  en TDFN et au taux forfaitaire), écrite par le contributeur sur une petite branche partie de la v0.29.0, à fusionner
  dans `epic/80-baux-loyers` (revue indépendante de la fusion, CLAUDE.md). La signature se relève au T0 et à la fusion ;
  si elle diffère, l'AC-8 s'aligne sur la réelle. **En l'attendant**, la story avance de T0 à T6, chaque commit
  compilant et chaque gate jouable (`vatCodeIssue` calculé pour le bail sans code et le bail non facturable ; bras
  « bail codé » provisoirement `None`). Tout ce qui dépend de la fonction est regroupé au **T7**, tâche finale :
  bras « bail codé », tests et captures marqués **[T7]**, phrase du manuel de l'option en TDFN. La
  story ne se clôt pas sans le T7 (aucune copie de la règle de fond, DRY) — sauf réponse contraire à **Q-N8**,
  question ouverte.
- **C9** : **répondue le 2026-12-25** (réponse du contributeur, transmise par l'orchestrateur) — les charges et frais
  accessoires du bail suivent le code TVA du loyer ; une phrase au manuel (AC-16, T4). Plus rien n'attend.
- **Reçue le 2026-12-25** (fusion `8119203e7`), relevée au code à l'étape 0 du T7 :
  `premier_refus_de_fond(c: &CodeLu, a_une_activite: bool, statut: &StatutTva) -> Option<RefusDeCodeDeVente>`
  (`crates/kesh-core/src/accounting/vat_lines_documents.rs` l. 435) — la signature annoncée. `RefusDeCodeDeVente`
  (l. 261) : `Inactif`, `NonAssujetti(MotifNonAssujetti)`, `HorsMethode(RaisonHorsMethode)`, méthodes `code()`
  (l. 275) et `motif_non_assujetti()` (l. 284). `MotifNonAssujetti` (`vat_settings.rs` l. 533) : `HorsInscription`
  (« not_registered »), `AnneeNonReglee` (« year_not_set »). `RaisonHorsMethode` (l. 232) : `MethodesDuCode` (sans
  `reason`), `OptionNonAdmise` (« option_not_allowed »), `ActiviteManquante` (« activity_missing ») ; `reason()`
  (l. 249). **Deux écarts avec la fiche**, écrits à l'AC-8 : la raison `ActiviteManquante`, et la valeur de
  `a_une_activite` (`true`, demandée par la documentation de la fonction). Plus rien n'attend le contributeur.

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
*Réponses du contributeur du 2026-12-24 (relecture, fil de courriel ; une information, relue au code avant d'être écrite) :
C1 → par la donnée et par une règle, via la fonction de C8 (Dev Notes, *TDFN et taux forfaitaire*) ; C2 → oui (Dev
Notes) ; C3 → oui, par le chiffre, filtré par la méthode (AC-12) ; C4 → conforme, bail archivé compris (AC-16) ; C8 → oui,
il écrit `premier_refus_de_fond` (§ *Ce qui attend le contributeur*) ; art. 77 al. 3 OTVA → confirmé, art. 97 al. 3 de
même ; Q-N6 → refus seulement sous inscription (Q-N6, précision) ; Q-N7 → tranchée par le Project Lead (hors taxe).*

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
- *(Ajout du 2026-12-24 au soir, point 7 de la relecture)* **C9.** Les acomptes de charges d'un loyer (facturés à part,
  B3) suivent-ils le traitement de TVA du loyer (exclu ou opté) ? Sur quelle source (LTVA, OTVA, info TVA de l'AFC) ?
  La règle ne se lit pas au code ; le manuel n'en dit rien avant la réponse.
  **Réponse du contributeur du 2026-12-25, transmise par l'orchestrateur : oui**, les charges et frais accessoires du
  bail suivent le code TVA du loyer (AC-16, puce *code des acomptes de charges*).
- *(Réponses du contributeur du 2026-12-25, transmises par l'orchestrateur)* **Q-N7** : loyer saisi hors taxe et
  montant TVA comprise affiché à titre indicatif — **confirmé**, la fiche reste telle quelle (AC-12, AC-13, AC-16).
  Une troisième réponse du même jour est sans objet pour cette story.

## Notes de version

- **Fiche de bail : le code TVA du loyer.** Chaque fiche de bail porte un code TVA facultatif — loyer exclu de la TVA,
  ou loyer imposé par option pour un bailleur inscrit —, repris sur ses factures de loyer. Kesh propose le code « exclu »
  à la création. Le loyer se saisit **hors taxe** ; quand le code impose la TVA, la fiche affiche à titre indicatif le
  loyer en vigueur TVA comprise. La fiche et la liste avertissent quand le code ne conviendra pas au **prochain loyer** :
  code désactivé, code qui impose la TVA alors que la société ne sera pas inscrite, année TVA non réglée, code non
  valable pour la méthode de décompte (dont l'option en méthode des taux de la dette fiscale nette ou au taux
  forfaitaire), ou bail sans code dont la facture serait refusée faute de code ; un bail archivé ou terminé n'en porte
  pas. Pour l'option, cet avertissement est plus strict que la validation d'une facture, qui ne connaît pas encore
  cette règle.

**Condition (revue de code, passe 1, L7).** R545, R1948, R1955 à R1957 et les avis « Kesh ne préparera pas la facture »
décrivent au présent le lot de loyers de la story 80-2a, écrits en avance à dessein. **Si la 80-2a ne part pas dans la
même release que cette story, ces phrases se retirent du manuel, du guide de l'API et des quatre catalogues avant la
coupure.**

## Angles morts assumés (revue de code)

- **L2** — Au rôle *Consultation* (lecture seule), un code désactivé s'affiche sans le suffixe « (inactif) » : la fiche
  emploie le composant d'affichage partagé `VatCodeLabel` (sans suffixe, comme la fiche d'une facture et la liste des
  articles), qui n'est pas un module de cette story. L'avis placé juste dessous dit déjà « est désactivé » (capture
  `captures-t7/12d`). Pas de code.
- **L5** — Une lecture qui échoue **après** une écriture réussie du bail (`lease_response` → `vat_code_issues`, après
  le commit du `POST`, du `PUT`, de l'archivage ou de la réactivation) rend 500 alors que la fiche est enregistrée :
  cas rare, sans effet sur les comptes ; un rechargement de la page montre la fiche à jour.
- **L2 (revue de code, passe 3)** — Une société inscrite, en méthode effective et contre-prestations convenues, sans
  aucun code de vente actif (jeu suisse non installé) : le champ du code est masqué (R1947), mais l'avis
  `code_required` demande de choisir un code. Cas rare, sans effet sur les comptes ni les données (la validation de
  toute facture refuserait déjà). Pas de code ; R1947 dit quoi faire : installer le jeu suisse, ou créer ou réactiver
  un code de vente (*Paramètres* → *Codes TVA*), puis revenir au bail.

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
  ligne `error-lease-vat-rate-invalid`) ; `i18n-libelle-en-dur.test.ts` l. 706 [lire l. 707 : annotation du 2026-12-24, passe 3, LOW-1] (263) ; proposition § 1.2 (proposition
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
- 2026-12-24 (soir) — **Passe 3 de validation (ciblée), sur `ce3793595`** : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  2 LOW (rapport `kesh-gate-logs/e80/validation-80-1c-p3-ciblee.md`). LOW-1 corrigé (compteur 263 à la l. 707 de
  `i18n-libelle-en-dur.test.ts`, `grep -n` ; l'entrée de la passe 2, fausse à sa date, porte une annotation datée) ;
  LOW-2 corrigé (en-tête aligné sur « AC-12, AC-13, AC-17 »). La boucle des passes 1 à 3 se clôt sur cette passe.
  **CONTENU NEUF, qui ouvre une boucle de validation neuve** (règle d'itération, contenu décidé en cours de boucle,
  déclaré ici à son ouverture) — décisions du Project Lead du 2026-12-24 au soir et relecture du contributeur de la TVA
  (`kesh-gate-logs/e80/relecture-beat-2026-12-24.md`, information relue point par point au code du worktree) ; fiche
  seule, et la ligne de la 80-2a du fichier d'epic ; aucun code (Opus 5.5) :
  - **Q-N7 tranchée** : loyer saisi hors taxe (libellé et aide du champ, manuel en une phrase), loyer en vigueur TVA
    comprise affiché sur la fiche (`rentWithVat`, taux `atDate.rate` du code relu, liste de `CodesALaDate` au jour de
    Zurich) ; aucune colonne ; le T2 n'attend plus. Prémisse relue : `preparer_dans` refuse `Gross`
    (`sale_documents_vat.rs` l. 482-486).
  - **Q-N6 précisée** : refus de la 80-2a seulement sous inscription (`AnneeNonReglee`), message « régler l'année dans
    *Paramètres TVA*, puis relancer le lot » ; titre de page relu (`vat-settings-title`).
  - **`code_required`** : prédicat relu au code (`controler_validation` l. 614-683, `service_documents_codes` l. 203-217,
    `preparer_dans` l. 520-524) : bail sans code ∧ `Servi` à `J` ∧ ¬`defaut_utilisable` (défaut du compte du loyer
    présent, actif, de vente, sans catégorie) ; limite écrite (équivalences, filtre de méthode, `SansTaux`) ; aucun
    sixième module.
  - **Relecture du contributeur** : C1 et C8 → dépendance déclarée `premier_refus_de_fond` (§ *Ce qui attend le
    contributeur*), refus de l'option en TDFN et au forfait (art. 77 al. 3, 97 al. 3 OTVA) par cette fonction, absente
    de la branche (grep vide) ; AC-8 et AC-9 réécrits sur elle, l'ancien test de concordance tombe (vrai par
    construction) ; C2 (codes, place de parc au code ordinaire), C3 (proposition filtrée par la méthode, `getVatStatus`
    et prop `method`), C4 (bail archivé employé, au manuel) ; point 3 (pré-passe : avertissement jeté, relu
    `vat_lines.rs` l. 416-429 et `accounting/vat_lines.rs` l. 477, 490) corrigé dans la fiche et à la ligne de la 80-2a
    de l'epic ; point 5 (jugement au prochain 1er facturable, `prochain_loyer_facturable` ; vocabulaire « non inscrite
    au prochain loyer ») ; point 6 (texte `not_registered`) ; point 7 (loyer mixte au manuel ; code des charges en
    question **C9**) ; cas rares écrits (taux 0 % actif d'un code exclu, code non daté d'un lot relancé).
  - **Mutations** : M-ordre retirée (l'ordre est celui de la fonction commune), M-jour et M-défaut ajoutées.
  - **Question neuve au Project Lead** : **Q-N8** (si la fonction commune tarde), avec recommandation.
  - **Grep de propagation** (fiche entière) : `jour même`, `aujourd'hui`, `quatre valeurs|avis|avertissements`,
    `douze`, `M-ordre`, `concordance`, `attend Q-N7`, `Q-N7.*ouverte`, `ne vérifie pas que votre méthode`,
    `catégorie sans taux` : ne restent que les sites corrigés, le texte des questions telles que posées et les entrées
    historiques du Change Log.
  - **Décomptes recomptés** (fiche, ce commit) : modules de production **5** (recomptés, aucun ajouté) ; valeurs de
    `vatCodeIssue` **5** ; clés i18n **10 retirées, 14 ajoutées, 3 valeurs changées** par locale ; mutations **8**
    (`grep -c '^    - \*\*M-'`) ; questions au Project Lead **8**, **1 ouverte** (Q-N8) ; questions au contributeur
    **9** (C1 à C4, C8, Q-N6, Q-N7, art. 77 al. 3 OTVA, C9), **1 ouverte** (C9) ; issue **#223**.
  - Une **passe 1 de la boucle neuve** est due, complète (non ciblée), contexte frais.
- 2026-12-24 (soir) — **Boucle 2, validation, passe 1 (Fable 5.2)**, complète, contexte frais, sur `63fb8e588` :
  **0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW** (rapport `kesh-gate-logs/e80/validation-80-1c-b2-p1.md`). Remédiation en un
  lot (Opus 5.5), fiche seule, aucun code ; chaque prémisse relue au code du worktree. Lignes lues citées :
  `20261001000001_invoice_rounding_5_centimes.sql` l. 26 (`round_to_5_centimes BOOLEAN NOT NULL DEFAULT TRUE`) ;
  `money.rs` l. 61-69 (`MidpointAwayFromZero`) ; `facturation.tex` l. 2 (`sec:facturation`) et l. 401 (§ *Le total
  arrondi à 5 centimes*, sans `\label`) ; `factures-recurrentes.tex` l. 56 ; `grep -rnF "Loyer (CHF)"` (fr-CH
  l. 6961, `LeaseForm.svelte` l. 438, manuel l. 56) et `"Loyer, ligne"` (fr-CH l. 6964, `LeaseForm.svelte` l. 475) ;
  repli de `leases-rent-help` `LeaseForm.svelte` l. 424-425 ; `crates/kesh-core/src/leases/` (`mod.rs` l. 377 `mod
  tests;`, `tests.rs`) ; `routes/leases.rs` l. 114, 165, 194, 241, 276, 353 (`vat_rate`) ; `vat_lines.rs` (kesh-core)
  l. 595 (`refus_de_ligne`) ; `libelleTaux` `vat-rates-at-date.svelte.ts` l. 119 (« { $rate } % ») ;
  `formatSwissDate` `swiss-date.ts` l. 69 ; `big.js` `lease-helpers.ts` l. 16 ; `leases-col-rent` fr-CH l. 6922 ;
  fichier d'epic l. 57. **Toutes les prémisses confirmées, aucun finding écarté.** Corrections :
  - **M1** (consigne de l'orchestrateur, par le texte) : AC-13, la prémisse fausse (« un centime », « 80-2a ») est
    remplacée — le montant TVA comprise est indicatif, arrondi au centime, la facture arrondissant son total à
    5 centimes quand le réglage est actif ; AC-16, puce *loyer hors taxe*, une phrase avec renvoi au chapitre de la
    facturation (`sec:facturation`, § *Le total arrondi à 5 centimes*), la règle non redite ;
  - **M2** (consigne : chaque commit compile, chaque contrôle jouable) : AC-17 réécrit (tests écrits avant le code,
    dans la tâche du code ; rouge de compilation commité avec le code) ; tâches réordonnées — **T1** serveur données
    **et** contrat (le retrait de `Lease.vat_rate` casse `kesh-api` : même tâche, gate complet jouable), **T2**
    avertissement sans la dépendance (bras « bail codé » provisoirement `None`), **T3** écran, **T4** manuel, **T5**
    mutations et captures, **T6** gates et push au point d'attente, **T7** tâche finale « attend la branche du
    contributeur » qui regroupe tout ce qui dépend de `premier_refus_de_fond` ; tests, captures et mutation marqués
    **[T7]** (16 marques) ; archivé/réactivé et terminé éprouvés sur un bail sans code (`code_required`), donc sans
    la dépendance ; renvois aux anciens numéros alignés (en-tête, Q-N6, Q-N7, Q-N8, § *Ce qui attend le
    contributeur*) ; **Q-N8 reste ouverte**, non tranchée ;
  - **M3** : l. 56 ajoutée aux sites de l'AC-16 et du T4 ; grep de la **valeur** (`Loyer (CHF)`, `Loyer, ligne`, et
    les anciennes valeurs des trois autres locales relevées au T0) au T3 et au T4 ; AC-15 : les replis Svelte des
    trois valeurs changées suivent (l. 424-425, 438, 475) ;
  - **LOW** : L1 (signature `defaut: Option<&CodeLu>`, `defaut_utilisable` calculé dans la fonction pure ; code
    introuvable rendu `null` par l'appelant) ; L2 (attendus littéraux ; relevé au T7 que `refus_de_ligne` appelle la
    fonction commune, sinon test de concordance gardé) ; L3 (années réglées écrites à l'AC-8 et à l'AC-17) ; L4
    (ligne TVA comprise masquée sous un avertissement, `rentWithVat(rent, rate, issue)`, cas de test) ; L5
    (`libelleTaux`, `formatSwissDate`, `big.js`, arrondi commercial, cas `("1005.00", "8.10")` → `"1086.41"`) ; L6
    (`currentRent` hors taxe au guide ; « Loyer en vigueur » de la liste gardé, choix assumé) ; L8 (recontrôle contre
    la ligne de la 80-2a du fichier d'epic ; prémisse du défaut « sans catégorie » ajoutée à la liste) ; L9 (cas rare
    écrit à l'AC-13). **L7 non remédié ici** : il porte sur le fichier d'epic (ligne de la 80-1c l. 57, « dépend de »),
    hors de la consigne « fiche seule » ; il revient à l'orchestrateur.
  - **Grep de propagation** (fiche entière, hors Change Log) : `un centime`, `defaut_utilisable: bool`,
    `rouge de compilation`, `fiche 80-2a`, `Loyer (CHF)`, `rentWithVat(rent, rate)`, `dernier commit du T3`,
    `reste du T3`, `\bT[1-7]\b` : ne restent que les sites corrigés, la valeur ancienne citée dans le grep à jouer, la
    fiche 80-2a nommée comme future reprise, et les renvois de Q-N6, Q-N7 et Q-N8 annotés de la renumérotation.
  - **Décomptes recomptés** (fiche, ce commit) : modules de production **5** (inchangé, aucun ajouté) ; tâches **8**
    (T0 à T7, `grep -c '^- \[ \] \*\*T'`) ; mutations **8** (`grep -c '^    - \*\*M-'`), dont **1** au T7 (M-jour) ;
    valeurs de `vatCodeIssue` **5** ; clés i18n **10 retirées, 14 ajoutées, 3 valeurs changées** par locale ;
    questions au Project Lead **8**, **1 ouverte** (Q-N8) ; issue **#223**.
  - Une **passe 2 de la boucle neuve** est due (MEDIUM corrigés) ; la remédiation de M2 change l'ordre des tâches et
    touche plusieurs critères : passe complète, non ciblée, modèle différent.
- 2026-12-25 — **Boucle 2, validation, passe 2 (complète, contexte frais)**, sur `5d71f7cc0` : **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 8 LOW** (rapport `kesh-gate-logs/e80/validation-80-1c-b2-p2.md`) : **la validation est terminée sur cette
  passe.** Les huit LOW corrigés en un lot (Fable 5.2), texte de la fiche seul, vérifiés par `grep` : **L1** (`poser_baux`
  et ses deux tests à l'AC-4 et à l'AC-17) ; **L2** (le jeu suisse et l'inscription sont absents de
  `seedTestState('with-company')` : fait écrit, patron `journal-entry-line-attributes.spec.ts` ; T0 : inscription et
  radiation sur la base de démonstration) ; **L3** (test du T2 « jugement au prochain loyer » par `code_required` ;
  **M-jour passe du T7 au T5**, sur ce test) ; **L4** (test de concordance conditionnel décrit dans la liste [T7]) ;
  **L5** (marqueurs `% R###` : toutes les branches distantes connues et plages réservées, fix-2218 dès R1914) ; **L6**
  (la règle des codes employés ne s'écrit qu'à `rapports-comptables.tex`, le chapitre des baux renvoie) ; **L7** (les
  phrases imposées fixent le fond, se coupent et se mesurent au T4) ; **L8** (recontrôle au T7 des captures `OPTION`
  du T5). **Renvoi corrigé** (relevé de la fiche 80-1d, lue à `3c898b31c`, tableau des écarts l. 123 et 127) : l'écart
  d'accessibilité de l'AC-13 est l'écart **E-11** de la 80-1d (champ du code TVA hors `FormField`), non E-7 (avis
  d'attention hors `Notice`, qui reste cité pour l'avis). Les deux constats « hors fiche » du rapport (lignes « dépend
  de » du fichier d'epic, note périmée de la 80-1d) reviennent à l'orchestrateur : non touchés.
  **Réponses du contributeur de la TVA du 2026-12-25, transmises par l'orchestrateur**, reportées (§ *Décisions*,
  AC-16, T4, § *Ce qui attend le contributeur*, questions) : (1) loyer hors taxe et montant TVA comprise affiché :
  confirmé, fiche inchangée ; (2) **C9** : les charges et frais accessoires suivent le code TVA du loyer — la fiche le
  supposait (« en principe, elles suivent le loyer ») ; une phrase au manuel, **aucun contenu neuf** (ni champ, ni
  règle codée, ni écran : les acomptes restent hors de la fiche, B3) ; (3) sans objet. **Consignes de l'orchestrateur
  du 2026-12-25 écrites** : les passages de TVA de `rapports-comptables.tex` et du guide de l'API (§ codes employés)
  ne se touchent pas dans la story (AC-11, AC-16 : ajouts demandés à l'orchestrateur) ; le T7 ne se développe pas
  (aucun contrôle provisoire, décision du Project Lead du 2026-12-24). **Grep** : `E-7` (un site vivant, l'avis),
  `sauf M-jour` (0), `à confirmer au T0` (reste la liste des lignes de tests à relever), `avant la réponse` (texte de
  la question posée seulement). **Décomptes recomptés** : modules **5** ; tâches **8** ; mutations **8**
  (`grep -c '^    - \*\*M-'`), **0** au T7 (M-jour au T5) ; questions au contributeur **9**, **0 ouverte** ; questions
  au Project Lead **8**, **1 ouverte** (Q-N8) ; issue **#223**.

- 2026-12-25 — **Développement, T0 à T5 (Fable 5.2, `bmad-dev-story`, sans interaction)**. Commits `c131865ff` (T1),
  `2bca39c08` (T2), `9d0a9e958` (T3), `66b406c4d` (T4), puis le commit du T5 et de la fiche. **T7 non développée**
  (consigne de l'orchestrateur, décision du Project Lead du 2026-12-24) : le bras « bail codé » de
  `lease_vat_code_issue` rend `None`, avec son commentaire ; **T6 non cochée** : ses gates complets, `gate-ci.sh` et
  l'E2E complet reviennent à l'orchestrateur.
  - **Rouges vus avant les correctifs** : T1 — `toute_cle_vers_vat_codes_est_triee` (`vat_codes_repository.rs:81`) et
    `le_code_d_un_bail_archive_est_employe` (12 tests, 2 échecs) ; T2 — 18 erreurs de compilation des tests de
    `kesh-core`, puis six tests de `leases_e2e` par assertion (32 tests, 6 échecs : `left: Null`,
    `right: "code_required"`, et la clé `vatCodeIssue` absente des noms figés). Sorties :
    `kesh-gate-logs/e80/80-1c/t1-rouges-et-verts.md`, `t2-rouges-et-verts.md`.
  - **Défaut trouvé dans la story, corrigé** : le test de l'export porte **deux** compteurs de colonnes `DECIMAL`
    (`(52, 33, 16, 3)` et `verifiees`) ; la fiche n'en nommait qu'un. Le second est passé de 53 à 52
    (`exports_global_e2e.rs`, rouge `left: 52, right: 53`).
  - **Mutations (AC-18)** : huit mutations, neuf jeux (M-affichage en deux temps), toutes vues rouges puis restaurées
    (`git checkout`, `touch`) : M-emploi (2 tests de `kesh-db`), M-jour (5 tests de `leases_e2e`, dont
    `avertissement_juge_au_prochain_loyer`), M-défaut (`matrice_du_bail_sans_code` et
    `bail_sans_code_avertit_selon_le_defaut_du_compte`), M-change (`code_desactive_depuis_se_garde_au_put`),
    M-archivé (`bail_archive_sans_avertissement_puis_reactive`), M-relu, M-proposition, M-affichage (1 : 3 tests ;
    2 : 1 test) sur `lease-helpers.test.ts`. Commandes et tests : `t5-mutations.md`.
  - **Gardes recomptées par elles-mêmes** : `sitesTotal` 5845 → **5846**, `sitesNonResolus` 34 → **33**, libellés
    candidats 263 → **264** (`conforme` 237 → **238**), selects bruts 48 → **47** ; clés i18n par locale : **10
    retirées** (9 de l'écran, 1 refus), **14 ajoutées** (11 de l'écran, 3 refus), 3 valeurs changées ; clés
    `leases-*` par locale : 95 (`grep -c '^leases-'`).
  - **Greps de propagation (AC-16)**, sur `crates`, `frontend/src`, `frontend/tests`, `docs`, `website`, `README.md` :
    `leases?[._-]vat[._-]?rate|LEASE_VAT_RATE|vat-rate-invalid|leases-vat-(disabled|choose|exempt|load-error)|leases-field-vat-rate|leases-err-(choose-rate|vat-unavailable)`
    → restent 2 commentaires du compteur de l'export et 2 assertions négatives de `lease-helpers.test.ts` ; valeurs
    anciennes du libellé (`Loyer (CHF)`, `Mietzins (CHF)`, `Pigione (CHF)`, `Rent (CHF)`, `Loyer, ligne`,
    `Mietzins, Zeile`, `Pigione, riga`, `Rent, line`, `grep -F`) → **0** ; `Taux désactivé`, `Choisir un taux` → ne
    restent que les sites de l'article et des taux ; `(bail|baux|loyer)…taux de TVA` dans les manuels, le site et le
    README → **0**.
  - **Manuel — liste de contrôle des règles (AC-16)**, `factures-recurrentes.tex`, marqueurs **R1940 à R1963** (24 ;
    plus grand marqueur relevé sur les branches distantes : R1913, et R1925 sur `story/fix-2218-pdf-hors-inscription`) :
    loyer hors taxe (R1940), montant TVA comprise indicatif et ses absences (R1941), arrondi (R1942), code du loyer
    exclu (R1943), de l'option (R1944), option exclue pour l'habitation, non vérifiée (R1945), place de parc (R543),
    objet mixte en deux fiches (R1946), champ facultatif et masqué (R1947), bailleur non inscrit (R1948), brouillon
    sans code et code par défaut (R1949), proposition à la création (R542), code désactivé gardé, contrôle au seul
    changement (R544, R575), code non daté (R545), jugement à la date du prochain loyer (R1950), cinq cas (R1951),
    défaut utilisable (R1952), ce qui ne se voit pas, bail archivé ou terminé (R1953), année à régler d'avance
    (R1954), lot et année non réglée (R1955), taux de la facture (R1956), bail refusé au lot (R1957), code employé
    (R1958, renvoi), rôles (R1959), correction de l'impôt préalable non calculée (R1960), trois refus (R553, R1961,
    R1962), charges au code du loyer (R1963). **Non écrite** : la phrase de l'option en TDFN et au taux forfaitaire
    (T7). `langage-clair.py` : `structure` 0 erreur (92 marqueurs), `glossaire` 0 terme à éviter, `mesure` : seule
    une phrase antérieure à la story dépasse (33 mots). Aucun PDF régénéré.
  - **Promesses à surveiller jusqu'au T7** : le manuel (R544, R1951) et le guide de l'API décrivent les quatre
    avertissements d'un bail codé, que le serveur ne rend pas encore ; les phrases du lot (R1955 à R1957, textes
    « Kesh ne préparera pas la facture ») décrivent la 80-2a, comme la fiche le demande (Dev Notes, L9).
  - **Recette visuelle (AC-19)** : 17 captures dans `kesh-gate-logs/e80/80-1c/captures/`, regardées ; inventaire
    dans `t5-captures-et-controles.md`. Non prises : les quatre avis **[T7]**.
  - **Décomptes recomptés** : fichiers modifiés depuis `348638729` : **35** (`git diff --name-status`), hors la
    fiche ; migrations **113** (inchangé, migration modifiée en place) ; tests neufs de `leases_e2e` au T2 : 7 ;
    `leases_e2e` : 32 tests ; `lease-helpers.test.ts` : 52 tests ; `leases.spec.ts` : 14 tests.

- **2026-12-25 — T7 développée (agent de développement, Claude Fable 5.2), de `8119203e7` à `221f06a98`, puis le
  commit de cette fiche.** Entrée vivante du T7 ; les entrées plus haut gardent leur état à leur date.
  - **Étape 0, relevés au code (`8119203e7`)** : `premier_refus_de_fond(c: &CodeLu, a_une_activite: bool, statut:
    &StatutTva) -> Option<RefusDeCodeDeVente>` (`kesh-core/src/accounting/vat_lines_documents.rs` l. 435) ;
    `RefusDeCodeDeVente` (l. 261) : `Inactif`, `NonAssujetti(MotifNonAssujetti)`, `HorsMethode(RaisonHorsMethode)` ;
    `RaisonHorsMethode` (l. 232) : `MethodesDuCode`, `OptionNonAdmise`, `ActiviteManquante` ; `refus_de_ligne`
    (`vat_lines.rs` l. 595) et `premier_refus_de_fond` passent tous deux par `refus_de_fond_du_code` (l. 310, appel
    l. 618). **La règle n'est donc écrite qu'une fois : aucun test de concordance** (AC-9) ; `matrice_du_bail_code`
    porte la preuve du bail.
  - **Écarts à l'AC-8, alignés dans la fiche** : le bail passe `a_une_activite = true` (la documentation de la
    fonction le demande à tout appelant non raccordé aux activités des codes) ; la raison `ActiviteManquante` ne sort
    donc jamais du bail, et son bras rend `not_valid_for_method` sans `unreachable!()`. Pour l'option (chiffre 205),
    l'avertissement du bail est **plus strict que la validation d'une facture**, qui ne juge que `methods` : Q-N8
    devient sans objet, le manuel, le guide de l'API et les Notes de version le disent en une phrase.
  - **Rouges d'abord (`8d9f68607`)** : `matrice_du_bail_code` (kesh-core, 8 statuts × 5 codes, attendus littéraux) —
    `cargo nextest run -p kesh-core -E 'test(/leases::/)'` : 50 tests, 1 échec ; `leases_e2e` : 40 tests, **8 échecs**
    (`code_desactive_depuis_se_garde_au_put`, `option_sans_inscription_avertit_not_registered`,
    `option_annee_non_reglee_avertit_year_not_set`, `option_en_methode_effective_sans_avertissement`,
    `code_hors_methode_avertit_not_valid_for_method`, `option_en_tdfn_et_au_forfait_avertit_not_valid_for_method`,
    `borne_inscription_finie_la_veille_du_prochain_loyer`, `borne_annee_du_prochain_loyer_non_reglee`).
    `borne_inscription_qui_finit_le_jour_du_prochain_loyer` passe avant comme après (témoin de borne : `null`).
  - **Vert (`b634ae024`)** : le bras « bail codé » appelle `premier_refus_de_fond` ; le `None` provisoire et son
    commentaire disparaissent. Seul fichier de production touché : `crates/kesh-core/src/leases/mod.rs`. La route
    `vat_code_issues` n'a pas changé. Aucune migration touchée, aucune clé i18n ajoutée (aucun compteur à recompter).
  - **Mutations (4, `t7-mutations.md`)**, chacune vue rouge puis restaurée (`git checkout`, `touch`, témoin vert) :
    **M-bras** (le bras rend `None` : c'est le commit rouge, 1 + 8 échecs) ; **M-activité** (`true` → `false` :
    `matrice_du_bail_code` et `option_en_tdfn_et_au_forfait_…` rouges) ; **M-motif** (`AnneeNonReglee` →
    `NotRegistered` : `matrice_du_bail_code` rouge) ; **M-méthode** (`HorsMethode` → `Inactive` :
    `matrice_du_bail_code` rouge). En plus, pour le scénario E2E : bras rendu muet sur un binaire reconstruit, le test
    « code TVA (80-1c) … » rouge (marque `lease-vat-issue-<id>` introuvable), puis 14 passés après restauration.
  - **E2E (`221f06a98`)** : le dernier test de `leases.spec.ts` est étendu (pas de test neuf, **14 tests**) : un code
    propre au test, posé sur un bail puis désactivé par l'API → marque « Code TVA à revoir » dans la liste, avis
    « est désactivé » sur la fiche, ligne TVA comprise absente, enregistrement d'une remarque qui garde le code
    (`vatCodeIssue: 'inactive'`), puis choix d'un autre code : l'avis et la marque disparaissent.
  - **Manuel** : un `\item` neuf **sans marqueur R** dans `factures-recurrentes.tex` (l. 128, avant R1952) : un code
    ne vaut pas pour la méthode quand elle n'est pas parmi ses méthodes ; l'option ne vaut ni en TDFN ni au taux
    forfaitaire (art. 77 al. 3 et 97 al. 3 OTVA) ; l'avertissement du bail est plus strict que la validation d'une
    facture. Le marqueur est à attribuer par l'orchestrateur. R544 et R1951 relus contre le code : vrais, inchangés.
    `langage-clair.py` : `structure` 0 erreur (92 marqueurs), `glossaire` 0 terme à éviter, `mesure` : seule la
    phrase antérieure de 33 mots dépasse. Aucun PDF régénéré.
  - **Guide de l'API (§ *Fiches de bail* seul), deux promesses corrigées** : la ligne `not_valid_for_method` disait
    l'option refusée « hors méthode effective » ; elle dit maintenant les deux cas (méthode hors `methods` ; chiffre
    205 en TDFN ou au forfait, même si `methods` les comprend). La phrase « au code sans taux » était fausse pour un
    code désactivé (qui avertit `inactive` même sans inscription) : elle dit « à un code actif sans taux ». L'ordre
    des avertissements (le premier du tableau) est écrit.
  - **Recette visuelle (AC-19)** : 8 captures neuves dans `kesh-gate-logs/e80/80-1c/captures-t7/` (12a à 12d
    `inactive` : fiche, liste, infobulle, rôle Consultation ; 13a et 13b `not_valid_for_method` : code restreint,
    option en TDFN ; 14 `year_not_set` ; 15 `not_registered`), regardées. **Recontrôle des captures du T5 au code
    `OPTION`** (02, 03, 09a, 11c), rejouées : 02 et 03 identiques à l'octet, 09a et 11c identiques à l'œil — société
    inscrite en méthode effective, année réglée : aucun avis, ligne TVA comprise affichée. **Aucune n'est à
    reprendre.** Inventaire : `t7-captures-et-controles.md`.
  - **Signalé, non corrigé (hors du périmètre du T7)** : le texte de l'avis `not_valid_for_method` dit « Choisissez
    un code valide pour cette méthode », alors qu'aucun code d'option ne vaut en TDFN ni au forfait (capture 13b) ;
    au rôle Consultation, un code désactivé s'affiche sans le suffixe « (inactif) » du sélecteur (capture 12d).
  - **Décomptes recomptés** : `leases_e2e` **40** tests (32 au T5, + 8) ; `kesh-core` **1122** tests ;
    `leases.spec.ts` **14** tests (inchangé) ; fichiers touchés par le T7, de `8119203e7` à `221f06a98`
    (`git diff --name-only`) : **6**, plus cette fiche, tous déjà à la File List ; migrations inchangées.
- 2026-12-25 — **Revue de code (entrée vivante).** **Passe 1 (Opus 5.5)**, complète, contexte frais, sur `36b593087` :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW** (rapport `kesh-gate-logs/e80/revue-80-1c-p1.md`). Remédiation en un lot
  (Opus 5.5), chaque prémisse relue au code ; **aucun faux positif** :
  - **M1, corrigé** (consigne de l'orchestrateur après la réponse du contributeur : nous portons les deux phrases) :
    prémisse lue `crates/kesh-db/src/repositories/vat_codes.rs` l. 64-65 (`("leases", "vat_code_id")` dans `EMPLOIS`,
    sans filtre sur `active`) et `crates/kesh-db/tests/leases_repository.rs` l. 499 (`le_code_d_un_bail_archive_est_employe` :
    bail archivé, `in_use_ids` contient le code). Ajout minimal à la liste, sans autre retouche :
    `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` l. 892 (« ou qu'une fiche de bail, même archivée, le
    porte ») et `docs/api-external.md` l. 2807-2808 (« Il l'est aussi s'il est posé sur une fiche de bail, même archivée
    (`leases.vat_code_id`) », phrase à part pour ne pas ranger le bail sous la version du membre précédent). R1958 garde
    son renvoi, désormais vrai (le paragraphe cité nomme le bail) ; aucune section de dette ouverte.
  - **L1, corrigé** : `leases-vat-issue-not-valid-for-method` (clé propre aux baux, aucun autre écran) réécrite dans les
    quatre locales et au repli de `lease-helpers.ts` (identique au français) : plus de promesse d'un code « valide pour
    cette méthode » ; la phrase dit que l'option n'est admise qu'en méthode effective et invite à choisir un autre code,
    par exemple celui des loyers exclus. Test `lease-helpers.test.ts` (`vatCodeIssueText`) : trois assertions de plus
    (`L'option n'est admise…`, `loyers exclus`, absence de `valide pour cette méthode`). AC du § *Textes* mise à jour.
    Le manuel ne cite pas ce texte (R1951 l'énumère sans le citer).
  - **L2** : angle mort assumé (§ *Angles morts assumés*). Pas de code.
  - **L3** : rien (marqueur R attribué par l'orchestrateur à la fusion) ; aucun marqueur posé.
  - **L4, corrigé** : `LeaseForm.svelte` — le titre du champ est un `<svelte:element>` : `<label for="lease-f-vat-code">`
    en saisie, `<span>` en lecture seule (aucun champ à nommer) ; le `<p>` du libellé perd son `id`. `data-testid`
    `lease-vat-code-title` neuf. Aucun test ne couvrait la lecture seule du code : assertion ajoutée à la fin du test
    « code TVA » de `frontend/tests/e2e/leases.spec.ts` (bail archivé par l'API, libellé du code affiché, titre `SPAN`,
    aucun `label[for="lease-f-vat-code"]`). **E2E non rejoué par la remédiation** (à l'orchestrateur).
  - **L5** : angle mort assumé (§ *Angles morts assumés*).
  - **L6, corrigé** : prémisse lue `routes/leases.rs` l. 218-235 (`current_rent` = `rent_at(…, today)`, `None` avant
    l'entrée) et `LeaseForm.svelte` (`rentWithVat(lease.currentRent, …)` → `null` sans loyer). R1941 complétée : « Elle
    ne l'affiche pas non plus avant l'entrée, tant que le bail n'a pas de loyer en vigueur. »
  - **L7** : condition écrite aux *Notes de version*.
  - Contrôles de la remédiation : voir le Dev Agent Record (`Debug Log References`).

  **Passe 2 (Fable)**, complète, contexte frais, sur `40c44dad5` : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW** (rapport
  `kesh-gate-logs/e80/revue-80-1c-p2.md`). Tendance : 1 MEDIUM + 7 LOW → 1 MEDIUM + 5 LOW ; modèles Opus 5.5 puis
  Fable. Remédiation en un lot (Opus 5.5), chaque prémisse relue au code ; **aucun faux positif** :
  - **M1, corrigé (test seul, aucun code de production)** : prémisse lue `routes/leases.rs` l. 444-446
    (`prochain_loyer_facturable(l.lease.start_date, …)`) et l. 490 (`statuts.get(jour)`). Test neuf
    `leases_e2e::bail_a_venir_juge_au_premier_du_mois_de_l_entree` : société inscrite, 2026 et 2027 réglées, 2028 non
    réglée, vu le 24.12.2026 ; un bail en cours et un bail entrant le 15.03.2028, au code de l'option, lus dans une
    même liste (`null` et `year_not_set`) puis par `GET /leases/{id}`. Mutation S1 (l. 445, `start_date` → `today`) :
    1 rouge, ce test, l. 2321 (`left: Null`, `right: "year_not_set"`) ; mutation S2 (l. 490,
    `statuts.values().next()`) : 1 rouge, ce test, même ligne ; chacune restaurée (`git checkout` + `touch`), puis
    41 verts (`kesh-gate-logs/e80/80-1c/revue-p2-mutations.md`).
  - **L1, corrigé — défaut né du correctif de la passe 1** : le texte de `not_valid_for_method` parlait de l'option et
    conseillait le code exclu, faux pour un code restreint à une autre méthode (prémisse lue
    `kesh-core/src/leases/mod.rs`, les deux causes `OptionNonAdmise` et `MethodesDuCode`). **Variante simple**
    (consigne de l'orchestrateur, § *Simplifier dès le recyclage*) : ni phrase conditionnelle, ni mention de
    l'option, ni conseil d'un code précis — « Ce code TVA n'est pas admis pour la méthode de décompte de l'année du
    prochain loyer. Choisissez un autre code : sinon, Kesh ne préparera pas la facture de ce loyer. » Quatre locales
    et repli de `lease-helpers.ts` (égal au français à l'octet) ; `lease-helpers.test.ts` : égalité exacte au texte et
    trois assertions négatives (`valide pour cette méthode`, `option`, `loyers exclus`). AC du § *Textes* mise à jour.
    Manuel relu : l'`\item` vers la l. 128 de `factures-recurrentes.tex` dit déjà que le code de l'option ne vaut ni
    en TDFN ni au taux forfaitaire ; inchangé.
  - **L2, corrigé** : captures `captures-t7/13a` et `13b` reprises avec le texte neuf (anciennes rangées dans
    `captures-t7/remplacees-p2/`), regardées ; capture de contrôle de la lecture seule après le passage du titre en
    `<span>` : `captures-p2/12d` ; inventaire de `t7-captures-et-controles.md` mis à jour.
  - **L3, corrigé** : `leases.spec.ts` joué seul (port 3182, base jetable) : **14 passés**, dont le test « code TVA
    (80-1c) … » qui porte l'assertion de la lecture seule (l. 761-767).
  - **L4** : rien dans la branche ; inscrit aux restes de l'orchestrateur (Completion Notes).
  - **L5, corrigé** : prémisse vraie (`vat-default.ts` l. 66-77, `hasActiveCode` sur les seuls codes de vente,
    `registrationOf` rend `registered` dès qu'une inscription existe ; `showVatCodeField` l. 36-39). R1947 complétée :
    « Il en va de même d'une société qui a une inscription, mais aucun code de vente actif. »

  **Passe 3 (Opus 5.5)**, complète, contexte frais, sur `c3ee67c58` : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW** (rapport
  `kesh-gate-logs/e80/revue-80-1c-p3.md`). Tendance : 1 MEDIUM + 7 LOW → 1 MEDIUM + 5 LOW → 0 MEDIUM + 6 LOW ; modèles
  Opus 5.5, Fable, Opus 5.5. LOW corrigés en un lot (Opus 5.5), chaque prémisse relue au code ; **aucun faux positif** :
  - **L1, corrigé (test seul)** : prémisse lue `routes/leases.rs` l. 646-657 (`check_tenant` si le locataire change,
    puis `check_vat_code` si le code change ; le compte dans `leases::update`) : l'ordre réel est celui du guide de
    l'API, qui ne change pas. Test neuf `leases_e2e::ordre_des_refus_au_put_locataire_code_compte`, au patron du test
    du `POST`. Mutation (les deux contrôles inversés dans `update_lease`) : 1 rouge, ce test, l. 1633
    (`left: (400, "VAT_CODE_NOT_FOUND")`, `right: (400, "LEASE_TENANT_INVALID")`) ; restaurée (`git checkout` +
    `touch`), puis vert.
  - **L2** : angle mort assumé (§ *Angles morts assumés*), pas de code. R1947 ne disait pas quoi faire : complétée
    (installer le jeu suisse, ou créer ou réactiver un code de vente, *Paramètres* → *Codes TVA*, puis revenir au bail).
  - **L3, corrigé** : prémisse lue `kesh-core/src/leases/mod.rs` l. 403-408 (`prochain_premier.max(first_of_month(debut))`).
    R1950 complétée : « et pour un bail qui n'a pas encore commencé, le 1er du mois de son entrée, même si elle tombe en
    cours de mois ». R531 (lignes de loyer datées un 15) n'est pas contredite : elle porte sur les lignes, non sur
    l'entrée.
  - **L4** : rien dans le code ; écrit aux Completion Notes (pour la 80-2a) et à la ligne de la 80-2a du fichier d'epic
    (`premier_refus_de_fond`, le « 3 bis » compris).
  - **L5, corrigé (commentaire seul)** : doc-comment de `vat_code_issues` — « d'ordinaire une, celle du prochain 1er ;
    une de plus par mois d'entrée distinct des baux à venir de la page ».
  - **L6, corrigé (texte allemand seul)** : `leases-vat-issue-not-registered` et `leases-vat-issue-year-not-set` —
    « belastet die MWST » → « ist steuerbar » (« steuerbare Codes », l. 5672-5673) ; « nicht im MWST-Register
    eingetragen » → « nicht MWST-pflichtig » (l. 5266, 5306). La clé `vat-recoding-refusal-code-not-registered`
    (l. 5923), hors des baux, garde sa tournure.
  - Contrôles du lot : voir le Dev Agent Record. **Gate complet et E2E à venir** (orchestrateur).

  **Passe 4 (Sonnet 5.5), ciblée** sur le seul commit `65696180d` : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** (rapport
  `kesh-gate-logs/e80/revue-80-1c-p4-ciblee.md`). Remédiation de l'orchestrateur, textes seuls, prémisse lue
  `kesh-core/src/leases/mod.rs` l. 403-408 (`prochain_premier.max(first_of_month(debut))`) :
  - **M1, corrigé (manuel)** : la phrase ajoutée à R1950 par le lot précédent était fausse quand l'entrée tombe plus
    tard dans le mois en cours (jugement au prochain 1er, non au 1er du mois de l'entrée). R1950 dit maintenant :
    « ou, pour un bail qui n'a pas encore commencé, le 1er du mois de son entrée s'il vient plus tard ».
  - **L1, corrigé (commentaire seul)** : doc-comment de `vat_code_issues` — « au plus une de plus par mois d'entrée
    distinct […] (aucune si ce mois ne vient pas après le prochain 1er) ».
  - **L2, corrigé (manuel)** : R1947 dit « un administrateur doit d'abord installer le jeu suisse, ou créer ou
    réactiver un code de vente ».
  - Aucun contrôle rejoué pour ces trois textes (ni code ni test changés) ; une passe ciblée de plus suit (Haiku).

  **Passe 5 (Haiku 5.5), ciblée** sur le seul commit `dd3891289` : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** (rapport
  `kesh-gate-logs/e80/revue-80-1c-p5-ciblee.md`) ; R1950 vérifiée vraie sur quatre cas contre
  `prochain_loyer_facturable`. **Boucle de revue terminée.** Tendance des cinq passes (au-dessus de LOW) :
  1 MEDIUM, 1 MEDIUM, 0, 1 MEDIUM (né du lot de la passe 3), 0 ; modèles Opus 5.5, Fable 5.2, Opus 5.5, Sonnet 5.5,
  Haiku 5.5. Les deux LOW de la passe 5, sans changement :
  - L1 (R1950 ne dit pas qu'un bail terminé avant le prochain loyer n'est pas jugé) : déjà écrit à R1953
    (`grep -n "terminé avant le prochain 1er" docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`,
    l. 130) ; une règle ne s'écrit qu'une fois.
  - L2 (« Passe 4 (Sonnet 5.5) » contre le co-auteur du commit) : faux positif — la passe 4 a tourné sur Sonnet, sa
    remédiation est de l'orchestrateur (Fable 5.2).
  Reste avant `done` : gate complet et E2E complet sur `dd3891289` (run `80-1c-final` du serveur d'exécution).

## Dev Agent Record

### Agent Model Used

Claude Fable 5.2 (`claude-fable-5-2`), compétence `bmad-dev-story`, sans interaction, le 2026-12-25.

### Debug Log References

Hors dépôt, `kesh-gate-logs/e80/80-1c/` : `t1-rouges-et-verts.md`, `t2-rouges-et-verts.md`, `t5-mutations.md`,
`t5-captures-et-controles.md`, `captures/` (17 fichiers), `captures-80-1c.spec.ts.txt` (le spec jetable des
captures), `captures-essai-1/` (premier essai, écarté). **T7** : `t7-rouges-et-verts.md`, `t7-mutations.md`,
`t7-captures-et-controles.md`, `captures-t7/` (12 fichiers : 8 neufs, 4 recontrôles),
`captures-80-1c-t7.spec.ts.txt` (le spec jetable).

**Remédiation de la revue de code, passe 1** (contrôles joués sur l'arbre remédié, sous `scripts/mem-guard.sh`) :
`cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
`cargo nextest run -p kesh-i18n` 45/45 ; `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` 79/79 ;
`npm run check` 0 erreur (32 avertissements, aucun dans `features/leases/`) ; `npm run lint-i18n-ownership` vert ;
`npm run test:unit` 610 fichiers, 10967 tests verts ; `npm run build` vert. **Non joués** : E2E (l'assertion neuve de
`leases.spec.ts` n'a pas tourné), gate complet, `gate-ci.sh` — à l'orchestrateur. Aucune garde à compteur déplacée
(aucune clé i18n ajoutée ni retirée).

**Remédiation de la revue de code, passe 2** (sous `scripts/mem-guard.sh`, cible `kesh-cargo/80-1c`) :
`cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
`cargo nextest run -p kesh-api --test leases_e2e -E 'binary(leases_e2e)'` **41/41** (après les mutations S1 et S2,
chacune 1 rouge sur `bail_a_venir_juge_au_premier_du_mois_de_l_entree`, `revue-p2-mutations.md`) ;
`cargo nextest run -p kesh-i18n` 45/45 ; `cargo nextest run -p kesh-api --test textes_coherents -E
'binary(textes_coherents)'` 79/79 ; `npm run check` 0 erreur (32 avertissements, 6 fichiers, aucun de la story) ;
`npm run lint-i18n-ownership` vert ; `npm run test:unit` 610 fichiers, 10967 tests verts ; `npm run build` vert ;
Playwright `tests/e2e/leases.spec.ts` seul, port 3182 : **14 passés** ; captures `13a`, `13b` reprises
(`t7-captures-et-controles.md`, § *Revue de code, passe 2*). **Non joués** : gate complet, `gate-ci.sh`, E2E
complet — à l'orchestrateur. Aucune clé i18n ajoutée ni retirée.

**Remédiation de la revue de code, passe 3** (sous `scripts/mem-guard.sh`, cible `kesh-cargo/80-1c`) :
`cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
`cargo nextest run -p kesh-api --test leases_e2e` **42/42** (après la mutation de l'ordre des refus au `PUT`, 1 rouge
sur le test neuf) ; `cargo nextest run -p kesh-i18n` 45/45 ; `cargo nextest run -p kesh-api --test textes_coherents`
79/79 ; `npm run test:unit` 610 fichiers, 10967 tests verts. **Non joués** : gate complet, `gate-ci.sh`, E2E, `npm run check`, build — à
l'orchestrateur. Aucune clé i18n ajoutée ni retirée.

### Completion Notes List

- **T0 (relevés)** : `premier_refus_de_fond` absent de la branche (`grep -rn premier_refus_de_fond crates` vide) ;
  la migration `20261224000002_leases.sql` absente de `origin/main` ; `deny_unknown_fields` absent de
  `LeaseRequest` ; une violation de la clé `vat_code_id` rend `400 FOREIGN_KEY_VIOLATION` ; `sameRate` des baux sans
  autre usage (un homonyme vit dans `exchange-rates-grid.ts`) ; `seedTestState('with-company')` ne pose ni jeu
  suisse ni inscription ; chemin du menu : *Paramètres* → *TVA* (titre « Paramètres TVA ») ; P6 :
  `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` relu, aucun site positionnel touché (aucune
  migration ajoutée) ; P7 : la migration reste du DDL seul, hors registre et hors exemptions ; P5 : ligne de l'audit
  d'idempotence réécrite, total 113 inchangé.
- **T1** : `leases.vat_rate` remplacé par `vat_code_id BIGINT NULL` (`fk_leases_vat_code`, `ON DELETE RESTRICT`,
  `idx_leases_vat_code`) dans la migration non publiée ; `migrations.sha384` et squash de test régénérés ;
  `("leases", "vat_code_id")` à `EMPLOIS` ; contrat `vatCodeId` ; `LeaseError::VatCode` (codes d'erreur de TVA
  existants, messages `error-lease-vat-code-*`) ; contrôle à la création et au seul changement ; export
  `vat_code_id` ; guide de l'API.
- **T2** : `prochain_loyer_facturable` et `lease_vat_code_issue` (`kesh-core/src/leases/`) ; le dépôt lit le code par
  défaut du compte du loyer par une sous-requête scalaire (pas de verrou sur le compte en `FOR UPDATE`) ; la route
  calcule `vatCodeIssue` aux six réponses, sans lecture quand aucune fiche n'a de date de jugement. **Le bras
  « bail codé » rend `None`** (commentaire « PROVISOIRE … T7 »).
- **T3** : `VatCodeSelect` non modifié ; helpers `proposedLeaseVatCode`, `leaseVatCodeShown`, `vatCodeIdToSend`,
  `vatCodeIssueText`, `rentWithVat`, `leaseVatCodeHelp`, `shouldNotifyVatCodesError` ; la liste ne lit plus les taux.
  Ajout au spec E2E, au-delà de la liste de l'AC-17 : la marque de la liste et l'avis de la fiche pour un bail sans
  code (`code_required`), puis leur disparition après le choix d'un code — seul contrôle E2E de ces deux éléments
  visibles avant le T7.
- **T4** : voir la liste de contrôle au Change Log.
- **T5** : mutations et captures, voir le Change Log et les journaux.
- **Ce qui a tourné (agent de développement)**, sous `scripts/mem-guard.sh`, cible
  `kesh-cargo/80-1c`, base `kesh_80_1c` : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace
  --all-targets -- -D warnings` vert ; `cargo nextest run --no-fail-fast -p kesh-core -p kesh-i18n -p kesh-db` :
  **3710 passés, 3 sautés** ; `cargo nextest run --no-fail-fast -p kesh-api -E 'binary(leases_e2e) |
  binary(exports_global_e2e) | binary(admin_full_import_e2e) | binary(textes_coherents) | binary(vat_codes_e2e) |
  kind(lib)'` : **1357 passés, 7 sautés** ; `npm run check` : 0 erreur ; `npm run lint-i18n-ownership` vert ;
  `npm run test:unit` : **610 fichiers, 10967 tests passés** ; `npm run build` vert ; Playwright,
  `tests/e2e/leases.spec.ts` seul, port 3180 : **14 passés**. Ces contrôles Rust ont tourné sur l'arbre du T2 avec les
  catalogues du T3 ; depuis, aucun fichier Rust n'a changé (`git diff --stat 2bca39c08 HEAD -- crates` : les quatre
  catalogues seuls).
- **Ce qui n'a pas tourné** : gate complet du workspace (`cargo build --workspace --all-targets`, nextest ou
  `cargo test` de tout le workspace), `scripts/gate-ci.sh`, la suite E2E complète, `make fr`. Ils reviennent à
  l'orchestrateur (T6).
- **Ce qui attendait le T7** (état au T5) : le bras « bail codé », ses tests et ses captures, la phrase du manuel
  sur l'option en TDFN et au taux forfaitaire, le recontrôle des captures 02, 03, 09a et 11c (code `OPTION`).
- **T7 (2026-12-25)** : fait, voir l'entrée « T7 développée » du Change Log. Le bras « bail codé » ne rend plus
  `None` ; **Q-N8 est sans objet** (la fonction du contributeur est arrivée).
- **Ce qui a tourné au T7**, sous `scripts/mem-guard.sh`, cible `kesh-cargo/80-1c`, base `kesh_80_1c` :
  `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (sur
  `b634ae024`) ; `cargo nextest run --no-fail-fast -p kesh-core` : **1122 passés, 0 sauté** ;
  `cargo nextest run --no-fail-fast -p kesh-api -E 'binary(leases_e2e) | binary(textes_coherents) | kind(lib)'` :
  **1188 passés, 6 sautés** ; `npm run check` : 0 erreur (32 avertissements, aucun de la story) ;
  `npm run lint-i18n-ownership` vert ; `npm run test:unit` : **610 fichiers, 10967 tests passés** ; `npm run build`
  vert ; Playwright, `tests/e2e/leases.spec.ts` seul, port 3181 : **14 passés**. Depuis `b634ae024`, aucun fichier
  Rust n'a changé ; les contrôles du frontend et l'E2E ont tourné sur l'arbre de `221f06a98`.
- **Ce qui n'a pas tourné au T7** : `kesh-db` (non touché), le gate complet du workspace, `scripts/gate-ci.sh`, la
  suite E2E complète, `make fr`. Ils reviennent à l'orchestrateur (T6).
- **À l'orchestrateur, avant la fusion dans l'epic** (revue de code, passe 2, L4) : poser le marqueur R de l'`\item` « Un code ne vaut pas pour la méthode de l'année… » de `factures-recurrentes.tex` (l. 128), toujours sans marqueur dans la branche.
- **Pour la story 80-2a** (revue de code, passe 3, L4) : le lot doit juger le code du bail par `premier_refus_de_fond`, le « 3 bis » compris, et non par la seule pré-passe (`vat_lines::pre_passe_par_positions`, qui passe par `PorteeDuControle::Ligne` et ne refuse pas le code de l'option en dette fiscale nette ou au taux forfaitaire). Sinon, l'avis `not_valid_for_method` (« Kesh ne préparera pas la facture de ce loyer ») serait faux pour l'option en dette fiscale nette et au forfait. Écrit aussi à la ligne de la 80-2a du fichier d'epic.
- **À l'orchestrateur, en plus** : attribuer un marqueur R à l'`\item` neuf de `factures-recurrentes.tex` (l. 128) ;
  juger les deux points signalés au Change Log (texte de l'avis `not_valid_for_method` pour l'option, suffixe
  « (inactif) » au rôle Consultation).
- **À l'orchestrateur** (hors des fichiers que la story peut toucher) : ajouter le bail à la liste des emplois d'un
  code dans `rapports-comptables.tex` (« Les codes employés ») et au § des codes employés du guide de l'API ; ouvrir
  l'issue de l'écart d'accessibilité **E-11** (AC-13) ; lignes « dépend de » du fichier d'epic.
- **Observation hors story** : après une connexion sans rechargement, les libellés des codes du jeu s'affichent en
  clés (`vat-code-std-exclu`) dans tout sélecteur de code — le catalogue n'est chargé qu'au montage de la page
  (issue **#647**, ouverte). Vu au premier essai des captures.

### File List

Modifiés (35, `git diff --name-status 348638729 HEAD`) :

- `crates/kesh-core/src/leases/mod.rs`, `crates/kesh-core/src/leases/tests.rs`
- `crates/kesh-db/migrations/20261224000002_leases.sql`, `crates/kesh-db/migrations.sha384`,
  `crates/kesh-db/test-schema/0001_schema_squash.sql`, `crates/kesh-db/src/backup.rs`,
  `crates/kesh-db/src/entities/lease.rs`, `crates/kesh-db/src/repositories/leases.rs`,
  `crates/kesh-db/src/repositories/vat_codes.rs`, `crates/kesh-db/tests/leases_repository.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/exports/csv_tables.rs`,
  `crates/kesh-api/src/routes/leases.rs`, `crates/kesh-api/tests/admin_full_import_e2e.rs`,
  `crates/kesh-api/tests/exports_global_e2e.rs`, `crates/kesh-api/tests/leases_e2e.rs`,
  `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/leases/LeaseForm.svelte`, `lease-helpers.ts`, `lease-helpers.test.ts`,
  `leases.types.ts` ; `frontend/src/routes/(app)/leases/+page.svelte` ; `frontend/tests/e2e/leases.spec.ts`
- gardes : `frontend/src/lib/components/ui/formulaires-inventory.test.ts`,
  `frontend/src/lib/features/vat-rates/vat-rates-appels.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`,
  `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `docs/api-external.md`, `docs/migrations-idempotence-audit.md`,
  `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`,
  `docs/manual/fr/chapitres/utilisateur/annexes.tex`
- remédiation de la revue de code, passe 1 : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` (ajout du
  bail à la liste des emplois d'un code, l. 892, seul changement de ce fichier)
- `_bmad-output/implementation-artifacts/80-1c-code-tva-du-bail.md` (cette fiche)

Aucun fichier ajouté ni supprimé par la story. Le T7 a touché six de ces fichiers (`kesh-core/src/leases/mod.rs` et
`tests.rs`, `kesh-api/tests/leases_e2e.rs`, `frontend/tests/e2e/leases.spec.ts`, `docs/api-external.md`,
`factures-recurrentes.tex`) et cette fiche. Depuis la fusion `8119203e7`, `git diff --name-status 348638729 HEAD`
compte aussi les fichiers de la branche du contributeur (40 lignes, dont un ajout,
`vat_lines_refus_vente_tests.rs`) : ils ne sont pas de cette story.
