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
locales), `frontend/…/leases` (domaine neuf : liste, fiche, menu). Le texte existant de l'écran d'export (« 31
tables », repli de `routes/(app)/export/+page.svelte`, AC-6) est une page de `routes/`, non un domaine `features/` :
il n'ajoute pas de module.

**La coupe est gratuite** (validation P1, axe 4). **T1 à T5 forment un état serveur complet** : schéma, règles,
dépôt, routes, erreurs traduites, audit, export, `docs/api-external.md`, manuel d'administration et corrections
voisines du manuel. Gate complet et push à la fin de T5. L'**écran** (T6), ses tests rouges (E2E, `lease-helpers`),
sa part d'i18n, le **chapitre « Baux et loyers »** (T7) et sa part de la recette visuelle peuvent sortir en
**80-1b** sans rien défaire. La 80-2a ne dépend que du serveur : elle peut partir de la tête de T5. **La décision de
couper revient à Guy** ; la règle de l'epic tient toujours (si une passe recycle, l'écran sort en 80-1b, signal au
Project Lead).

## Le code actuel (lu sur `main` à `3c4742202`)

- **Aucune table de bail ni de contrat** n'existe. 100 migrations ; la dernière est
  `20261130000001_dunning_fee_collection.sql`. La branche `origin/epic/70-factures-recurrentes` porte
  `20261202000001_product_prices` (pas dans `main`) : l'horodatage de cette story lui est postérieur.
- **Contact** (`crates/kesh-db/src/entities/contact.rs`, l. 172) : `active` (faux = archivé), `is_client`. La facture
  vérifie son contact par `ensure_contact_belongs_to_company`, `fn` privée de `crates/kesh-api/src/routes/invoices.rs`
  (l. 684-697, appelée l. 802 et 905) : introuvable ou d'une autre société → 400 « Contact introuvable » ; archivé →
  400 « Contact archivé » ; les deux en `AppError::Validation`, donc sous le code générique `VALIDATION_ERROR` ;
  **`is_client` n'est pas exigé**. Elle lit le contact par `contacts::find_by_id`, puis compare elle-même son
  `company_id` (l. 689-692) ; `contacts::find_by_id_in_company` fait la même chose en une requête. Les autres lectures
  de contact (`invoice_email.rs` l. 95, `contact_persons.rs` l. 137, `credit_notes.rs` l. 298) ne sont pas des gardes
  d'état. **Deux gardes la figent** : `crates/kesh-api/tests/services_motif.rs`, test
  `ac12_iii_inventaire_des_sites_non_resolus`, entrée `"routes/invoices.rs"` (16 `async fn`, aides lisant
  `state.pool` : `ensure_contact_belongs_to_company`, `with_draft_rounding_preview`), et, dans le même fichier,
  `ac10_vi_services_sans_axum_ni_app_state` (aucun `AppState` sous `services/`) ; le doc-comment de
  `crates/kesh-api/src/services/mod.rs` (l. 235) la nomme aussi.
- **Compte de produit** : la validation d'une facture (`crates/kesh-db/src/repositories/invoices.rs`, l. 680-735)
  refuse, ligne par ligne, un compte introuvable ou d'une autre société, inactif, non `Revenue`, non imputable
  (`postable = false`) — sauf le **compte de produit par défaut** de la société, exempté du critère « imputable »
  (D3-bis) — puis un compte **en devise étrangère** par `accounts::refuse_foreign_currency_accounts_in_tx`
  (`crates/kesh-db/src/repositories/accounts.rs`, l. 3315 ; `DbError::AccountInForeignCurrency { account_id,
  currency }`, code `ACCOUNT_IN_FOREIGN_CURRENCY`, Epic 37). `RevenueAccountRejection` : `crates/kesh-db/src/errors.rs`,
  l. 431 ; codes `UNKNOWN_OR_CROSS_COMPANY`, `INACTIVE`, `NOT_REVENUE`, `NOT_POSTABLE`,
  `crates/kesh-api/src/errors.rs`, l. 107-114. Quatre gardes de compte voisines existent déjà
  (`routes/products.rs` `validate_revenue_account` l. 339-376, qui ne contrôle que les trois premiers critères ;
  `company_invoice_settings.rs` l. 275 ; `invoices.rs` ; `bank_accounts.rs`) : la fiche n'en écrit pas une cinquième
  (AC-9).
- **Article modifié** (`routes/products.rs`, l. 296-337) : un compte **inchangé** n'est pas recontrôlé au `PUT`
  (exemption « inchangé » de D4, étape 484). C'est le patron que retient F14.
- **TVA** : une ligne porte un **taux** (`vat_rate DECIMAL(5,2)`), contrôlé contre les taux actifs de la société par
  `vat::verify_vat_rates_against_db` (`crates/kesh-api/src/routes/vat.rs`, l. 79), qui rend
  `AppError::Validation(VAT_REJECTED_MSG)` — `VALIDATION_ERROR`, sans champ. Le taux 0,00 de catégorie
  `exempt` est semé pour chaque société (`20260428000001_vat_rates.sql`, libellé `product-vat-exempt` « 0,00 % —
  Exonéré »). Kesh ne distingue pas « exclue » d'« exonérée ».
- **Clé d'API** : une clé de portée `Read` reçoit 403 `API_KEY_READ_ONLY` sur un `POST` ou un `PUT`
  (`crates/kesh-api/src/middleware/auth.rs`, l. 145-146) ; une clé d'écriture agit comme un comptable.
- **Acteur d'audit** : `repositories/products.rs` (l. 172, 307, 432) reçoit un `user_id: i64` nu, et son entrée
  d'audit est écrite comme celle d'une personne même quand une clé agit (#431). Chaque site de ce genre est inventorié
  en liste close, à égalité stricte, dans `crates/kesh-api/tests/audit_acteur_garde.rs` (raison `AConvertir`,
  l. 346-350 pour l'article). Patron juste : `kesh_db::entities::audit_log::Acteur`, `NewAuditLogEntry::par`,
  `Acteur::from(&current_user)` (`kesh-api/src/audit.rs`) ; précédents `invoice_settlements_write`, `letterings`,
  `project_reassignment`.
- **Rappels** : `DEFAULT_LEVELS` (`company_dunning_settings.rs`, l. 235) pose des frais de 20 et 40 CHF aux niveaux 2
  et 3. Le modèle d'e-mail par défaut du niveau 3 (`crates/kesh-db/src/entities/email_template_defaults.rs`, vers
  l. 98-103) dit en français « Nous vous mettons en demeure de régler le montant dû… » (DE « Letzte Mahnung vor
  Betreibung », IT « Ultimo sollecito prima dell'esecuzione ») ; les sociétés existantes en ont une copie en base.
- **PDF de facture** : il exige un NPA et une localité du débiteur (`invoice_pdf_service.rs`,
  `adresse_complete("debtor", …)`).
- **Plans comptables** (`crates/kesh-core/assets/charts/*.json`) : **aucun compte « Produits des loyers »** ; 6000
  « Loyers » est une charge.
- **Rôles** (`crates/kesh-db/src/entities/user.rs`, l. 20) : `Admin`, `Comptable`, `Consultation`. Écritures sous
  `comptable_routes`, lectures sous les routes authentifiées (`crates/kesh-api/src/lib.rs`, articles l. 751-758 et
  1322-1323). Une clé d'API d'écriture agit comme un comptable.
- **Patron le plus proche** : l'article (`entities/product.rs`, `repositories/products.rs`, `routes/products.rs`,
  `frontend/src/lib/features/products/`, `routes/(app)/products/+page.svelte`) : verrou optimiste `version`, audit
  atomique (`audit_log::insert_in_tx`), archivage par `PUT …/archive` (refusé sur un article déjà archivé,
  `test_archive_rejects_already_archived`), aucune réactivation, liste plafonnée à `MAX_LIST_LIMIT = 100`. **Sauf
  son acteur d'audit** (`user_id` nu, ci-dessus), que la fiche ne recopie pas.
- **Sauvegarde et import** (`crates/kesh-db/src/backup.rs`) : `TABLES_TO_TRUNCATE` (ordre : enfants d'abord ;
  `invoices` l. 71, `accounts` l. 123, `contacts` l. 126) ; l'import exige l'égalité des inventaires de tables, sauf
  les **absences admises** `ABSENCES_ADMISES_EPIC_37` (l. 172 ; garde `absences_admises_epic_37_sont_gardees` : entrée
  ≥ `PREMIERE_MIGRATION_EPIC_37`, SQL de la migration contenant `CREATE TABLE <NOM>`). Une table neuve **non** admise
  refermerait la fenêtre d'import (`post_restore::creates_application_table`, l. 992-1012) : une sauvegarde de la
  v0.24.x ne s'importerait plus. Précédent : `exchange_rates` (Story 37-2), `product_prices` (70-1a, sur sa branche).
  Le doc-comment d'`ABSENCES_ADMISES_EPIC_37` dit la sauvegarde antérieure « forcément mono-devise » : vrai pour
  `exchange_rates`, faux pour les baux. Une table absente admise est traitée comme vide à l'import
  (`admin_backup/import.rs`, l. 251) ; la remise à zéro (`onboarding_audit_e2e.rs`, `EMPTY_BEFORE_RESET`, l. 2068)
  compare par `assert_eq!` une liste close des tables vides avant la remise à zéro.
- **Export de souveraineté** : `TABLES_EXPORTEES` / `TABLES_HORS_EXPORT` (`crates/kesh-api/src/exports/global.rs`,
  l. 118 ; garde `export_couvre_toutes_les_tables` ; « les 45 tables », l. 172) ; sérialiseurs dans
  `exports/csv_tables.rs` ; nombre de fichiers du `.keshbackup` : `admin_full_export_e2e.rs`, l. 281 (45). Texte visible
  de l'écran d'export : « 31 tables », clé `export-global-content-includes` des quatre catalogues (fr-CH l. 2764,
  en-CH l. 2670, DE et IT à relever) et repli de `frontend/src/routes/(app)/export/+page.svelte`, l. 76.
- **Audit** : `crates/kesh-api/src/audit_labels.rs` (entités l. 19-52, actions l. 61 sq., listes triées) ; registre
  des routes auditées `crates/kesh-api/tests/audit_route_registry.rs` (deux statuts par route, audit et rejeu ;
  l'article : `Traced, SansEcritureAuJournal`, l. 613-615 ; totaux
  `the_registry_partition_is_what_the_story_declares` l. 1210-1313 et `the_replay_partition_is_what_the_story_declares`
  l. 1719-1788). Valeurs à `3c4742202` : `LIB_ROUTES` 167, `traced` 159, `sans_ecriture` 135, `tout.len()` 171,
  `rejouees` 33, `exemptees` 3.
- **Dates** : `crates/kesh-api/src/dates_recues.rs` (`date`, `date_opt`, années 1000 à 9999) ; « aujourd'hui » par
  l'horloge (`crates/kesh-api/src/horloge.rs`), jamais `CURDATE()` (garde `tests/date_du_jour_garde.rs`). Garde
  `dates_recues_garde.rs` : chaque champ daté reçu porte `dates_recues::`, et `default` s'il est facultatif. Garde
  `arrondi_centime_garde.rs` : aucun `format!("{:.2}")`.
- **i18n** : `frontend/scripts/lint-i18n-ownership.js` exige, pour tout fichier sous `features/<dossier>/`, que le
  premier segment de la clé égale le nom du dossier : sous `features/leases/`, des clés **`leases-…`** (pas
  `lease-…`) ; les pages sous `routes/` ne sont pas concernées.
- **Manuel** : chapitres en fichiers (`docs/manual/fr/chapitres/utilisateur/*.tex`, inclus par `user-manual.tex`).
  « Mise en demeure » : `facturation.tex`, l. 895 (« le niveau 3, ferme, est la mise en demeure ») et l. 933
  (« Envoyez la mise en demeure en recommandé ») ; glossaire `annexes.tex`, l. 48 (entrée « Mise en demeure » :
  « Dans Kesh, c'est le niveau 3 par défaut ») et l. 59 (entrée « Rappel » : « du premier rappel à la mise en
  demeure ») ; ni le manuel d'administration ni la brochure. Export : `exports-de-souverainete.tex`, l. 33 (« Les
  trente et une tables ») et l. 45-46. Administration : paragraphe **« Compatibilité »** de
  `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex` (l. 799 : une sauvegarde « ne se
  réimporte que dans une version qui porte les mêmes tables », énumération release par release) ; section « Passer à
  la 0.24.0 » de `mise-a-jour-de-kesh.tex` (l. 86-95), modèle de la section neuve.

## Décisions de la fiche

- **F1 — Une fiche = un locataire + un objet loué.** Un locataire qui loue un appartement et une place de parc a deux
  fiches, ou une seule si le bail est unique (l'objet se décrit alors « Appartement 3 pièces et place de parc n° 4 »).
  Le **locataire ne change pas** après la création : un nouveau locataire, c'est une nouvelle fiche (la 80-2a garde
  l'unicité des périodes par fiche ; changer le locataire d'une fiche déjà facturée fausserait l'historique). **Le locataire n'a pas à être marqué client** (`is_client` n'est pas exigé,
  ni au serveur ni à l'écran), comme pour une facture ; le sélecteur de contact **propose d'abord les clients**,
  puis les autres contacts actifs.
- **F2 — Les dates.** Entrée obligatoire ; durée **indéterminée** (par défaut) ou **fixe** ; date de fin facultative
  pour une durée indéterminée (on la pose à la résiliation), obligatoire pour une durée fixe ; fin ≥ entrée.
- **F3 — L'historique du loyer porte aussi l'acompte** : chaque ligne dit « dès le <date> : loyer X, acompte Y ». Une
  seule mécanique pour les deux montants ; la première ligne est datée de l'entrée ; un acompte nul veut dire « pas de
  facture d'acompte » (80-2a). Le montant en vigueur à une date est celui de la ligne **la plus récente dont la date ≤
  cette date** (`rent_at`, `kesh-core`). Avant l'entrée : aucun. **Bail ancien** (ceux de Guy) : on saisit la date
  d'entrée réelle avec le loyer actuel ; l'historique antérieur est sans effet sur les factures à venir (l'aide de
  l'écran et le manuel le disent).
- **F4 — L'historique s'écrit avec la fiche** : le `PUT` de la fiche porte la liste complète des lignes (remplacement
  entier, sous le même verrou optimiste). Pas de route par ligne : un seul formulaire, un seul audit. Une facture déjà
  émise ne change jamais quand l'historique change (elle porte ses propres montants, 80-2a) ; le manuel le dit.
- **F5 — Comptes.** Compte du loyer obligatoire ; compte de l'acompte obligatoire dès qu'une ligne porte un acompte
  non nul ; **distinct** du compte du loyer (B3). Chacun : de la société, actif, de type produit, imputable, et **pas
  en devise étrangère** — les cinq refus de la validation d'une facture, pour qu'un lot ne tombe pas à la validation
  sur un compte que la fiche aurait accepté. **Écart assumé** : la facture exempte le compte de produit par défaut de
  la société du critère « imputable » (D3-bis) ; la fiche ne l'exempte pas. Elle est donc plus stricte pour ce seul
  compte, ce qui est inoffensif : tout compte qu'elle accepte, la facture l'accepte.
- **F6 — TVA.** La fiche porte un **taux**, parmi les taux actifs de la société ; l'écran **propose** 0 % à la
  création, libellé « 0 % — exclue (art. 21 LTVA) ». Le même taux vaut pour le loyer et l'acompte (prestation
  accessoire). Le serveur n'impose aucune valeur.
- **F7 — Valeurs proposées par l'écran, jamais par le serveur** : à la création, les comptes du loyer et de l'acompte
  sont ceux de la **fiche créée le plus récemment** dans la société, **archivée comprise**, s'il y en a une ; sinon
  vides, avec l'aide « par exemple un compte de produits « Produits des loyers » ; créez-le dans le plan comptable
  s'il manque ». Kesh ne crée aucun compte (« un appariement propose, il ne crée jamais »). Voir Q1. **Moyen** :
  chaque élément de `GET /leases` porte `rentAccountId`, `chargesAccountId` et `createdAt` (AC-9) ; l'écran lit la
  liste avec `includeArchived=true` et la limite maximale de la route, et prend l'élément au `createdAt` le plus
  récent (à égalité, l'`id` le plus grand). **Angle mort assumé** : au-delà d'une page de fiches, la proposition peut
  venir d'une fiche moins récente ; elle se relit avant l'enregistrement, et les comptes ne sont pas faussés.
- **F8 — Information seulement, sans calcul** : préavis (en mois) et termes de résiliation (texte), taux de référence
  et IPC à la signature, date de la dernière adaptation, garantie (case, montant, banque, date), remarque. Kesh ne
  calcule ni l'adaptation du loyer, ni un délai de résiliation, et n'écrit **aucune écriture** pour la garantie.
- **F9 — Garantie** : case décochée → montant, banque et date vides (refus sinon) ; cochée → les trois facultatifs.
- **F10 — L'échéance n'est pas une donnée de la fiche** : le loyer est payable d'avance le 1er (B4), règle fixe de la
  80-2a ; la fiche l'affiche en texte. Voir Q3.
- **F11 — Archiver et réactiver.** Une fiche ne se supprime pas. Elle s'**archive** (le lot l'ignore, la liste la
  cache par défaut) et se **réactive** : recréer une fiche archivée par erreur échapperait à la garde d'unicité des
  périodes de la 80-2a, d'où la réactivation (différence assumée avec l'article). Une fiche archivée ne se modifie pas.
  Archiver une fiche déjà archivée → 409 `LEASE_ARCHIVED` (patron de l'article) ; réactiver une fiche active → 409
  `LEASE_NOT_ARCHIVED`. La réactivation ne recontrôle ni le contact, ni les comptes, ni le taux (F14) : la 80-2a
  rendra en échec le bail dont un élément est devenu inutilisable.
- **F12 — État affiché** (calculé, non stocké) : « à venir » (aujourd'hui < entrée), « en cours », « terminé »
  (fin < aujourd'hui) ; « archivé » prime. Le loyer et l'acompte **en vigueur** affichés sont ceux de `rent_at` au
  jour de Zurich, quel que soit l'état : pour un bail terminé ou archivé, la dernière ligne ; `null` seulement avant
  l'entrée.
- **F13 — Droits** : Consultation lit ; Comptable et Administrateur créent, modifient, archivent, réactivent (comme
  l'article). Une clé d'API **d'écriture** agit comme un comptable, et l'audit porte la clé (`actor_type='api_key'`),
  non une personne ; une clé **en lecture seule** reçoit 403 `API_KEY_READ_ONLY` sur toute écriture (garde existante).
- **F14 — Ce qui se contrôle à la création, et ce qui se contrôle à la modification** (patron « inchangé » de
  l'article, D4).
  - Le **contact** (introuvable, d'une autre société, archivé) ne se contrôle **qu'au `POST`**. Au `PUT`, seule
    l'immuabilité du locataire s'applique (F1). Archiver plus tard le contact d'une fiche n'est pas bloqué
    (« signaler, jamais bloquer ») ; la 80-2a rendra ce bail en échec dans son compte rendu.
  - Les **comptes** et le **taux de TVA** se contrôlent au `POST`, et au `PUT` **seulement s'ils changent** (valeur
    reçue différente de la valeur en base, champ par champ). Une fiche dont un compte a été archivé depuis se modifie
    donc encore, tant qu'on ne touche pas ce compte.
  - *Exemple réel* : le locataire part ; on pose la date de fin, on archive le contact, puis on corrige une ligne
    d'historique. Le `PUT` réussit.
- **F15 — Cas précisés** :
  - au `PUT`, `contactId` est **facultatif** ; présent et différent du locataire → `LEASE_TENANT_IMMUTABLE` ;
  - les montants voyagent en **chaînes JSON** (convention Kesh), dans les deux sens.
- **F16 — Doublon par double clic** : deux `POST` identiques créeraient deux fiches, et avec la 80-2a deux factures
  au même locataire pour le même mois. Prévention : le bouton d'enregistrement est **verrouillé pendant l'envoi**
  (testé à l'E2E), et l'écran affiche un **avertissement non bloquant** quand on crée une fiche active au même contact
  et au même objet (libellé comparé sans les blancs de tête et de fin, sans la casse) qu'une fiche active existante ;
  une phrase au manuel. Le serveur ne refuse pas.
- **F17 — Adresse du locataire** : le PDF d'une facture exige le NPA et la localité du débiteur. La fiche n'en
  contrôle rien ; le manuel le dit en une phrase, et le signalement d'un bail au locataire sans adresse complète est
  **renvoyé à la 80-2a** (compte rendu bail par bail, selon la table du fichier d'epic) **et à la 80-2b** (PDF du lot,
  qui ne se produit pas pour ce bail). L'adresse est écrite aux Dev Notes de la 80-1a **et** au fichier d'epic, aux
  lignes de la 80-2a et de la 80-2b (T0).

- **F18 — Un compte de bail est protégé comme un compte d'article** (validation P2, M2 ; décision de l'orchestrateur,
  option (a) : ce qui protège les données se code). Le plan comptable refuse, sur un compte désigné par un bail
  (compte du loyer ou de l'acompte, fiche **archivée comprise**) : de le **rendre compte de regroupement**
  (`ParentDesignation::Lease { lease_id, object_label }`, refus sur le patron `ParentDesignation::Product`, #1431) ; de
  le **mettre en devise étrangère** (site « baux » de `currency_use_site_in_tx`, patron `CurrencyUseSite::Product`) ;
  de le **désigner compte de gains ou de pertes de change** (troisième garde : `check_fx_accounts_in_tx` lit aussi
  les baux, `FxAccountReason::RevenueAccount`, CO 959b — un loyer est un produit, non un écart de change).
  **Décision de Guy du 2026-12-05 : « Tout coder »** — les trois gardes et toute leur propagation (codes, `details`,
  messages des quatre catalogues, guide de l'API, manuel). Sans cela, un bailleur qui crée « Produits des loyers » puis des sous-comptes par immeuble ferait tomber tous ses
  baux au lot de la 80-2a, ce que F5 veut éviter. Les modules restent ceux de la fiche (`kesh-db`, `kesh-api`).

## Questions au Project Lead (avec recommandation)

- **Q1 — « Produits des loyers » n'existe dans aucun plan comptable de Kesh.** *Recommandation* : F7 (proposer le
  compte de la dernière fiche ; pour la première, champ vide avec l'aide) ; Guy choisit son compte une fois. Autre
  voie, plus lourde et hors de cette story : ajouter un compte aux plans par défaut (ne touche pas les sociétés
  existantes). *Constat de la validation P1* : aucun plan livré (`pme`, `independant`, `association`) ne porte ce
  compte ; F7 n'était pas réalisable avec la liste d'origine, d'où les comptes et la date de création dans chaque
  élément de la liste (AC-9).
- **Q2 — Compte de l'acompte de charges** : de type produit (seul type admis sur une ligne de facture), voir Q-E1 du
  fichier d'epic. *Recommandation* : oui, un compte de produit dédié en attendant #877. *Conséquence* : le produit est
  gonflé des acomptes jusqu'au décompte des charges ; le manuel dit de les régulariser à la clôture.
- **Q3 — Échéance** : *recommandation* : non stockée (F10). Si un bail prévoyait une autre échéance, on corrigerait
  le brouillon.
- **Q4 — Loyer et acompte dans le même historique** (F3) : *recommandation* : oui. *Conséquence* : modifier l'acompte
  seul ajoute une ligne qui reprend le loyer (et inversement) ; le manuel le dit.
- **Q-E2 de l'epic (prorata)** : la phrase du manuel (AC-14) suit la recommandation ; **à trancher avant T7**.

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
     deposit_date IS NULL)`), `chk_leases_deposit_amount` (≥ 0 et ≤ 1 000 000 000, comme les loyers), `chk_leases_charges_account_distinct`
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
   absences admises (bloc ouvert par un commentaire « Story 80-1a »), `migration:` = l'horodatage d'AC-1. Le
   doc-comment d'`ABSENCES_ADMISES_EPIC_37` et les messages de sa garde se corrigent (la sauvegarde antérieure n'est
   plus seulement « mono-devise » : elle peut aussi être sans baux ; grep du symptôme `mono-devise` sur `backup.rs`
   et ses tests) ; la constante **ne se renomme pas** ici. Les deux tables sont vidées à la remise à zéro (absentes de
   `RESET_PRESERVED_TABLES`) ; elles entrent dans `EMPTY_BEFORE_RESET` (`onboarding_audit_e2e.rs`, l. 2068), sauf si
   `populate` crée un bail — sinon `reset_clears_every_company_table_and_traces_itself` rougit. Le nombre de fichiers du
   `.keshbackup` (`admin_full_export_e2e.rs`, `data_count`, l. 281) passe de **45 à 47**, le message du test nommant
   `leases` et `lease_rents` ; tout autre compteur trouvé au T0 se recompte. **Test**
   (`admin_full_import_e2e.rs` ou voisin) : une sauvegarde **sans** les deux tables (forme v0.24.1) s'importe, tables
   vides ; une sauvegarde **avec** deux fiches et trois lignes d'historique s'importe à l'identique (aller-retour
   export puis import, valeurs comparées champ par champ, garantie et dates comprises).
5. **Squash de test** régénéré par `scripts/regen-test-schema.sh`, jamais édité ; `test_schema_guard` vert.
6. **Export de souveraineté** : `leases.csv` et `lease_rents.csv` dans `TABLES_EXPORTEES` (scopés par société ;
   `lease_rents` par jointure sur `leases`, patron `invoices::list_all_lines_by_company`), sérialiseurs dans
   `csv_tables.rs` (montants à deux décimales sans `format!("{:.2}")`, garde `arrondi_centime_garde.rs` ; dates ISO ;
   booléens comme les colonnes voisines) ; `export_couvre_toutes_les_tables` vert ; `exports_global_e2e.rs` vérifie
   les deux fichiers et leur en-tête.
   - **Isolation des sociétés** (test) : deux sociétés, chacune avec un bail et des lignes d'historique ; l'export de
     A ne contient que ses lignes, dans les deux fichiers (mutation M16).
   - **Textes recomptés** : `exports/global.rs` l. 172, « les 45 tables » → **47** ; texte visible de l'écran
     d'export, grep de la valeur `\b31\b` : clé `export-global-content-includes` des **quatre** catalogues et repli de
     `routes/(app)/export/+page.svelte` (l. 76), « 31 tables » → **« 33 tables »**, en citant les baux ; manuel
     `exports-de-souverainete.tex` (AC-15).

### Règles (`kesh-core`, zéro I/O)

7. Module `crates/kesh-core/src/leases/` : `LeaseDraft` (les champs de la fiche, sans comptes ni contact résolus),
   `RentEntry { valid_from, rent_amount, charges_amount }`, `validate(&LeaseDraft) -> Result<(), LeaseRuleError>`,
   `rent_at(&[RentEntry], NaiveDate) -> Option<RentEntry>` (F3 ; ordre des lignes indifférent), `lease_state(start,
   end, today) -> LeaseState` (F12). `validate` refuse, avec une variante par règle :
   - libellé de l'objet vide ou blanc, ou > 255 caractères ; adresse > 500 ; termes > 255 ; IPC > 64 ; banque >
     255 ; remarque > 2000 ;
   - **fin avant l'entrée** (`EndBeforeStart`) ; **durée fixe sans fin** (`FixedTermWithoutEnd`) ;
   - historique vide (`RentsEmpty`), plus de 120 lignes (`RentsTooMany`), **la ligne la plus ancienne n'est pas datée de
     l'entrée, ou une ligne est datée avant l'entrée** (`FirstRentNotAtStart` ; jugé sur les dates, jamais sur la
     position dans la liste : `rent_at` est indifférent à l'ordre, alors que `rentIndex` suit la position), deux lignes à la même date (`RentDateDuplicate`), une ligne datée **après la fin**
     (`RentAfterEnd`) ;
   - loyer ≤ 0, acompte < 0, montant > 1 000 000 000 ou à plus de deux décimales (`AmountInvalid`, avec la ligne) ;
   - préavis hors de 0 à 24 ; taux de référence hors de 0 à 20 ou à plus de deux décimales ; ces refus, comme ceux de
     longueur (champs texte), passent tous par la variante `FieldInvalid { field }` → `LEASE_FIELD_INVALID` ;
   - garantie décochée avec montant, banque ou date (`DepositInconsistent`) ; montant de garantie < 0, > 1 000 000 000 ou à
     plus de deux décimales (`LEASE_FIELD_INVALID`, `field: "depositAmount"`) ;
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
   - **Acteur** : chaque écriture prend `Acteur` **par valeur** (`Copy` ; `kesh_db::entities::audit_log::Acteur`) et écrit son audit par
     `NewAuditLogEntry::par` ; les routes passent `Acteur::from(&current_user)` (précédents
     `invoice_settlements_write`, `letterings`, `project_reassignment`). **Aucun `user_id: i64` nu** : la liste close
     de `crates/kesh-api/tests/audit_acteur_garde.rs` ne gagne aucun site. Elle reste verte sans modification **si
     aucune fixture hors `#[cfg(test)]`** (`crates/kesh-db/src/test_fixtures.rs`, `kesh-seed`) n'appelle
     `Acteur::utilisateur(` pour les baux ; sinon ce site entre à la liste en raison `Fixture` (précédent
     `kesh-seed/src/pieges.rs`). Le contrôle se fait au T0.
   - **Comptes, dans la transaction** de `create`, et de `update` pour les seuls comptes qui changent (F14) : la
     fonction pure partagée `revenue_account_rejection` (AC-9) sur la ligne du compte lue dans la transaction, puis
     `accounts::refuse_foreign_currency_accounts_in_tx`. `DbError::AccountInForeignCurrency { account_id, … }` se
     traduit en `LEASE_ACCOUNT_INVALID`, `reason: "FOREIGN_CURRENCY"`, le champ déduit de `account_id`.
   - **Désignation d'un compte par un bail (F18)**, dans `crates/kesh-db/src/repositories/accounts.rs` et
     `crates/kesh-db/src/errors.rs` : variante `ParentDesignation::Lease { lease_id, object_label }`, cherchée par
     `refuse_designated_parent_in_tx` à côté de `first_product_designating_in_tx` (premier bail par identifiant,
     archivé compris, sur `rent_account_id` ou `charges_account_id`) ; site « baux » dans `currency_use_site_in_tx`
     (variante `CurrencyUseSite::Lease(i64)`, `details` `{ site: "lease", leaseId }`) ; **troisième garde** :
     `check_fx_accounts_in_tx` (vers l. 2866) ajoute aux `revenue_ids` les comptes lus dans `leases`
     (`rent_account_id` et `charges_account_id`, `LOCK IN SHARE MODE`, après les articles), de sorte que
     `fx_account_rejection` refuse un compte de loyer ou d'acompte comme compte de gains ou de pertes de change
     (`FxAccountReason::RevenueAccount`). `crates/kesh-api/src/errors.rs` traduit :
     - `ACCOUNT_PARENT_DESIGNATED` avec `details.designation = "lease"` (et `leaseId`, `objectLabel`), en deux
       messages sur le patron de ceux de l'article, **`error-account-parent-designated-lease`** (création du
       regroupement) et **`error-account-reactivate-parent-designated-lease`** (réactivation d'un enfant), noms alignés
       sur `error-account-parent-designated-product` et `error-account-reactivate-parent-designated-product` ;
     - `ACCOUNT_CURRENCY_IN_USE` avec `details.site = "lease"` (message `error-account-currency-in-use`, dont
       l'énumération reçoit « bail » : fr-CH l. 1316 de `messages.ftl`, et les trois autres locales) ;
     - le refus de change `RevenueAccount` n'a pas de code neuf, mais son message `error-fx-account-revenue-account`
       (fr-CH l. 1296) dit « compte de produit par défaut des factures ou d'un article » : l'énumération reçoit
       « d'un bail », dans les quatre locales, et son repli reste égal au catalogue (G9) ; grep de la valeur
       `compte de produit par défaut des factures ou d` sur le dépôt entier.

     Clés dans les **quatre** catalogues, replis de `errors.rs` (vers l. 6198 pour `error-account-currency-in-use`)
     égaux au catalogue (garde G9). **Propagation** (AC-11, AC-14) : guide `docs/api-external.md` (cinq sites, AC-11),
     manuels `plan-comptable.tex` et `comptabilite-multi-devises.tex` (AC-14). **Un test par garde** : regroupement
     refusé (compte du loyer, compte de l'acompte, fiche archivée), devise refusée, réactivation d'un enfant dont le
     parent est désigné, **compte de loyer refusé comme compte de gains puis de pertes de change** ; mutations M17
     et M18.
   - **Tests d'audit** : les quatre actions ; le snapshot porte la fiche **et** ses lignes ; aucune entrée pour un
     `PUT` sans changement ; une **clé d'API** crée, modifie, archive et réactive : chaque entrée porte
     `actor_type='api_key'` et la clé.
9. **Routes** `crates/kesh-api/src/routes/leases.rs`, enregistrées dans `lib.rs` : lectures sous les routes
   authentifiées, écritures sous `comptable_routes` avant son `route_layer`.
   - `GET /api/v1/leases?includeArchived=&search=&limit=&offset=` : chaque élément porte `id`, `contact` (`id`,
     `name`), `objectLabel`, `startDate`, `endDate`, `state` (`upcoming`, `current`, `ended`, `archived`),
     `currentRent` et `currentCharges` (`rent_at` au jour de Zurich, F12 : `null` avant l'entrée seulement),
     `rentAccountId`, `chargesAccountId`, `createdAt` (F7), `active`, `version`.
   - `GET /api/v1/leases/{id}` : la fiche entière et `rents` triées par date croissante.
   - `POST /api/v1/leases` → 201 ; `PUT /api/v1/leases/{id}` (corps entier, `version`, `contactId` facultatif, F15)
     → 200 ; `PUT /api/v1/leases/{id}/archive` et `PUT /api/v1/leases/{id}/reactivate` (`{ version }`) → 200.
   - Montants en chaînes JSON (F15). Dates en `dates_recues::date` / `date_opt`, **y compris `rents[].validFrom`**,
     `default` sur chaque champ daté facultatif (garde `dates_recues_garde.rs`) ; « aujourd'hui » par l'horloge.
   - Contrôles serveur, après `kesh-core` (ce qui se contrôle au `PUT` : F14) : contact puis TVA dans la route, avant
     la transaction ; comptes dans la transaction du dépôt (AC-8) :
     - **contact**, au `POST` seulement : introuvable ou d'une autre société → 400 `LEASE_TENANT_INVALID` ; archivé →
       400 `LEASE_TENANT_ARCHIVED`. La garde du contact de la facture (`ensure_contact_belongs_to_company`) est
       **extraite** dans un module partagé de `kesh-api`, construit sur `contacts::find_by_id_in_company`, qui rend un
       **résultat neutre** (par exemple `Result<Contact, ContactRefusal { Unknown, Archived }>`). Chaque appelant le
       traduit en son code : la facture garde ses messages et son `VALIDATION_ERROR`, les baux rendent les codes
       `LEASE_*`. Un test fige les messages de la facture avant l'extraction (« sans changer le comportement » se
       prouve). **Emplacement et gardes** : le module partagé se place **hors de `services/`** et prend un
       **`&MySqlPool`** (ou un exécuteur), jamais un `&AppState` (garde `ac10_vi_services_sans_axum_ni_app_state`).
       `routes/invoices.rs` **garde** `ensure_contact_belongs_to_company` comme **enveloppe** qui appelle le module
       partagé avec `&state.pool` : le compte des `async fn` du fichier (16) et la liste des aides qui lisent
       `state.pool` restent **intacts** dans `services_motif.rs` (`ac12_iii_inventaire_des_sites_non_resolus`, entrée
       `"routes/invoices.rs"`, qui n'est pas modifiée) ; le doc-comment de `services/mod.rs` (l. 235) reste vrai ;
     - **comptes**, au `POST`, et au `PUT` s'ils changent : une **fonction pure partagée**
       `revenue_account_rejection(active, account_type, postable, is_default) -> Option<RevenueAccountRejection>`,
       extraite dans `kesh-db` à côté de `RevenueAccountRejection` et appelée **par l'échelle de `invoices.rs`** et par
       les baux (qui passent `is_default = false`, F5) — pas de fonction neuve ; puis le **contrôle de devise**
       (`refuse_foreign_currency_accounts_in_tx`, AC-8). Refus : 400 `LEASE_ACCOUNT_INVALID`, `details: { field:
       "rentAccountId" | "chargesAccountId", reason }`, `reason` parmi `UNKNOWN_OR_CROSS_COMPANY`, `INACTIVE`,
       `NOT_REVENUE`, `NOT_POSTABLE`, `FOREIGN_CURRENCY`. Les tests existants de la validation de facture restent
       verts sans modification ;
     - **TVA**, au `POST`, et au `PUT` si le taux change : `vat::validate_vat_rate(pool, company_id, &rate) ->
       Result<bool, DbError>` (`routes/vat.rs`, l. 59 ; un seul taux, rend un booléen) ; `false` → 400
       **`LEASE_VAT_RATE_INVALID`**, `details: { field: "vatRate" }`. Aucune traduction d'un `AppError::Validation`.
   - **Une seule variante d'erreur** `AppError::Lease(…)` porte tous les codes `LEASE_*` (un bras dans `errors.rs`, une
     clé par code dans les quatre catalogues, un repli égal au catalogue, garde G9), plutôt qu'une variante par code
     (dix-neuf : les douze de `kesh-core` ci-dessous, et `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`,
     `LEASE_ACCOUNT_INVALID`, `LEASE_VAT_RATE_INVALID`, `LEASE_TENANT_IMMUTABLE`, `LEASE_ARCHIVED`,
     `LEASE_NOT_ARCHIVED`).
   - Refus de `kesh-core` : 400, un code par règle (`LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END`,
     `LEASE_RENTS_EMPTY`, `LEASE_RENTS_TOO_MANY`, `LEASE_FIRST_RENT_NOT_AT_START`, `LEASE_RENT_DATE_DUPLICATE`,
     `LEASE_RENT_AFTER_END`, `LEASE_AMOUNT_INVALID`, `LEASE_DEPOSIT_INCONSISTENT`, `LEASE_CHARGES_ACCOUNT_MISSING`,
     `LEASE_CHARGES_ACCOUNT_SAME_AS_RENT`, `LEASE_FIELD_INVALID`), message traduit (quatre locales). **`details`,
     pour que l'écran place chaque refus près de son champ** :
     - refus d'un champ de la fiche : `{ field }` (nom JSON du champ, par exemple `endDate`, `noticeMonths`,
       `depositAmount`, `chargesAccountId`) ;
     - refus d'une ligne de l'historique (`LEASE_AMOUNT_INVALID`, `LEASE_RENT_DATE_DUPLICATE`, `LEASE_RENT_AFTER_END`,
       `LEASE_FIRST_RENT_NOT_AT_START`) : `{ field: "rentAmount" | "chargesAmount" | "validFrom", rentIndex,
       validFrom }`, `rentIndex` étant la position de la ligne **dans la liste envoyée** (deux lignes à la même date ne
       se distinguent pas par leur date) ; `LEASE_RENTS_EMPTY` et `LEASE_RENTS_TOO_MANY` : `{ field: "rents" }`.
   - **Ordre des contrôles d'un `PUT`** : fiche archivée (409 `LEASE_ARCHIVED`), puis `version` périmée (409 du verrou
     optimiste), puis règles de `kesh-core` (400), puis contact (`contactId`, F15), TVA et comptes (F14). Une `version`
     périmée rend 409 **même quand le corps est identique** : sur l'article, `routes/products.rs` (garde
     `before.version != req.version`) et `repositories/products.rs` (contrôle de version avant `is_no_op_change`)
     jugent la version avant le court-circuit « inchangé » ; la fiche de bail fait de même.
   - `PUT` : `contactId` présent et différent du locataire → 400 `LEASE_TENANT_IMMUTABLE` (F1) ; fiche archivée →
     409 `LEASE_ARCHIVED` ; `version` périmée → 409 du verrou optimiste existant. `archive` d'une fiche archivée → 409
     `LEASE_ARCHIVED` ; `reactivate` d'une fiche active → 409 `LEASE_NOT_ARCHIVED` (F11).
   - Fiche d'une autre société → **404** sur toutes les routes (anti-IDOR, jamais 403).
   - Consultation : 403 sur les écritures (garde existante). Clé d'API en lecture seule : 403 `API_KEY_READ_ONLY` sur
     les écritures (garde existante, F13).
10. **Audit** : entité `lease`, actions `lease.created`, `lease.updated`, `lease.archived`, `lease.reactivated` dans
    `audit_labels.rs` (listes triées) et les quatre catalogues ; acteur par `Acteur` (AC-8, garde
    `audit_acteur_garde.rs`). Les quatre routes d'écriture entrent au registre `audit_route_registry.rs` avec leurs
    **deux** statuts, `Traced, SansEcritureAuJournal` (précédent de l'article, l. 613-615) ; **toutes les assertions** des
    deux tests (`the_registry_partition_is_what_the_story_declares`, l. 1210-1313, et
    `the_replay_partition_is_what_the_story_declares`, l. 1719-1788) se recomptent depuis le registre. Valeurs à
    `3c4742202` → attendues avec les quatre routes : `LIB_ROUTES` 167 → **171** ; `traced` 159 → **163** ;
    `sans_ecriture` 135 → **139** ; `tout.len()` 171 → **175** ; `rejouees` (33) et `exemptees` (3) **inchangés**.
    Elles se recomptent de nouveau après la fusion des autres epics. **Le manuel dit ce compte** :
    `administration/securite.tex` l. 106 (« 159 des 167 routes … 159 + 4 + 4 = 167 ») passe à « 163 des 171 » et
    « 163 + 4 + 4 = 171 » ; le test `le_manuel_dit_le_compte_du_registre` (`crates/kesh-api/tests/audit_route_registry.rs`,
    vers l. 1331) l'exige égal au registre.
11. **`docs/api-external.md`** : les six routes, les champs, les codes d'erreur et leurs `details`, ce qui se
    contrôle au `PUT` (F14), la clé en lecture seule ; ajout sans rupture (release `b` du fait de la migration
    seulement). C'est la description des règles tant que l'écran et son chapitre n'existent pas (coupe éventuelle en
    80-1b). **F18, les cinq sites de la décision** : l. 1435, 1575, 1628 et 1783 (les listes des désignations qui retiennent un parent :
    « ou comme compte de produit par défaut d'un article » reçoit « ou par un bail », `designation` vaut aussi
    `lease`, avec `leaseId` et `objectLabel`) et l. 1829 (`ACCOUNT_CURRENCY_IN_USE`, `details.site` reçoit `lease`,
    avec `leaseId`) ; **et un sixième site, trouvé par le grep du symptôme** : l. 1437, `FX_ACCOUNT_INVALID`,
    `details.reason` `revenueAccount` (« ou de produit par défaut des réglages de facturation ou d'un article »
    reçoit « ou d'un bail »). Grep de contrôle : `d'un article` sur `docs/api-external.md`. Le texte neuf de ce fichier passe la garde **G25** (jamais le mot « projet » : « compte analytique »).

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
      création seulement, F7 par la liste, archivées comprises) ; *Résiliation et adaptation* (préavis, termes, taux
      de référence, IPC, dernière adaptation, avec la mention « information seulement : Kesh ne calcule pas
      l'adaptation ») ; *Garantie* (case ; les trois champs n'apparaissent que cochée ; mention « aucune écriture ») ;
      *Remarque*. Aide du premier historique : pour un bail ancien, la date d'entrée réelle avec le loyer actuel (F3).
    - **TVA** : le sélecteur affiche les libellés existants des taux (« 0,00 % — Exonéré », clé `product-vat-exempt`) ;
      la mention « exclue (art. 21 LTVA) » est une **aide à côté du sélecteur**, sans renommer le taux (Q-E4 reste aux
      epics de la TVA).
    - Boutons « Archiver » (avec confirmation : « Le lot du mois ignorera ce bail. ») et « Réactiver ».
    - Bouton d'enregistrement **verrouillé pendant l'envoi** ; **avertissement non bloquant** de doublon (F16).
    - Chaque refus du serveur s'affiche **près de son champ** (code et `details` → champ ou ligne, AC-9) ; le 409 du
      verrou propose de recharger.
    - Consultation : fiche en lecture seule, sans boutons d'écriture.
    - Composants existants réutilisés (sélecteur de contact, sélecteur de compte avec sa bulle d'information, champs
      de montant et de date au format suisse) ; aucun composant dupliqué.
13. **i18n** : toutes les chaînes dans les quatre catalogues (`kesh-i18n/locales/*/messages.ftl`), un repli par clé ;
    les clés utilisées sous `features/leases/` portent le préfixe **`leases-`** (`lint-i18n-ownership.js`) ; les codes
    d'erreur et l'audit (T5) ont leurs propres clés, posées avec le serveur ; `sitesTotal` de `i18n-keys.test.ts`
    recompté ; `npm run lint-i18n-ownership` vert.

### Manuel

14. **Chapitre neuf** `docs/manual/fr/chapitres/utilisateur/baux-et-loyers.tex`, inclus par `user-manual.tex` après
    la facturation, rédigé selon le guide de l'Epic 77 (langage clair, termes du glossaire). **Sa ligne s'ajoute à
    `docs/manual/chapitres.txt`, et il ne porte qu'un seul `\section`** (garde G29 de
    `crates/kesh-api/tests/textes_coherents.rs`). Il dit **chaque règle visible** de cette fiche :
    - ce qu'est une fiche de bail, et qu'un nouveau locataire demande une nouvelle fiche (F1) ; que le locataire n'a
      pas à être marqué client et que la liste de choix propose d'abord les clients (F1) ;
    - qu'un compte désigné par un bail ne devient ni compte de regroupement, ni compte en devise étrangère, ni
      compte de gains ou de pertes de change (F18) ;
    - **F18 aux chapitres existants, au lieu de « une phrase au plan comptable »** : `plan-comptable.tex` (l. 68-69,
      149-151 et 236-240 : « compte de produit d'un article » reçoit « ou d'un bail ») et
      `comptabilite-multi-devises.tex` (l. 29, 43, 74 et 78 de la liste de la v0.24.1 : gains et pertes de change,
      compte désigné protégé, liste des emplois d'un compte qui refuse une devise, comptes en devise qui ne peuvent
      pas être désignés) ; **grep du symptôme** `compte de produit d'un article` et `d'un \\textbf{article}` sur
      `docs/manual/` **et sur le PDF aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), tous sites traités ;
    - les dates et leurs refus (F2) ; l'historique du loyer et de l'acompte, la règle du montant en vigueur, la
      première ligne à la date d'entrée, une date par ligne, aucune ligne après la fin (F3) ; qu'une facture émise ne
      change pas quand on modifie l'historique (F4) ;
    - les comptes : les cinq refus (dont le compte en devise étrangère), compte d'acompte obligatoire dès qu'un acompte existe et distinct du compte du
      loyer, acompte sur un compte de produit en attendant le décompte des charges (F5, Q2) ; la TVA à 0 % proposée
      (F6) ; les propositions de l'écran et qu'aucun compte n'est créé (F7) ;
    - l'échéance : payable d'avance le 1er (F10) ;
    - archiver, réactiver, pourquoi on ne recrée pas une fiche archivée (F11) ; les états et le loyer affiché d'un
      bail terminé (F12) ; qui peut faire quoi, clé d'API en lecture seule comprise (F13) ; ce qui se contrôle à la
      création et à la modification, et le contact archivé (F14) ; l'avertissement de doublon (F16) ; l'adresse
      complète du locataire qu'exige le PDF de la facture (F17) ;
    - **les informations de F8 et F9** et leurs bornes : préavis de 0 à 24 mois, taux de référence de 0 à 20 % à deux
      décimales au plus, garantie décochée avec un montant, une banque ou une date refusée, montant de la garantie de 0 à 1 000 000 000 ;
    - **les bornes** : loyer > 0, acompte ≥ 0, montants d'au plus 1 000 000 000 à deux décimales, 120 lignes
      d'historique au plus, longueurs (objet 255, adresse 500, termes 255, IPC 64, banque 255, remarque 2000) ; une
      fiche d'une autre société est introuvable ;
    - **cas d'usage** : un **bail ancien** se saisit avec sa date d'entrée réelle et le loyer actuel (F3) ; une ligne
      datée **un 15** ne s'applique qu'au mois suivant, le lot prenant la valeur au 1er du mois ; un **loyer nul** est
      refusé : pour un mois offert, on corrige le brouillon ; modifier l'acompte seul ajoute une ligne qui reprend le
      loyer (Q4) ; un acompte tenu sur un compte de produit gonfle le produit jusqu'au décompte : **régularisation à la
      clôture** (Q2) ;
    - **les phrases « hors sujet » de l'analyse des loyers** :
      - *garantie* : pour un logement, elle est déposée sur un compte au nom du locataire (art. 257e CO) et n'entre
        pas dans les livres du bailleur ; Kesh la note sans écriture ; versée au bailleur (bail commercial), elle va
        sur un compte de passif, jamais en produit ;
      - *adaptation du loyer* (IPC, art. 269b CO ; taux de référence) : Kesh ne la calcule pas et ne produit pas la
        formule officielle (art. 269d CO) ; on ajoute à l'historique une ligne datée du jour d'effet ;
      - *rappels* : le rappel de niveau 3 de Kesh **n'est pas** la mise en demeure de l'art. 257d CO (délai de
        30 jours au moins, menace de résiliation, envoi séparé à chacun des époux, art. 266n CO) ; **le modèle
        d'e-mail par défaut du niveau 3 emploie le mot « mise en demeure », mais n'a pas l'effet de l'avis de
        l'art. 257d CO** ; des frais de rappel ne se réclament au locataire que si le bail les prévoit, et Kesh en
        pose par défaut aux niveaux 2 et 3 (20 et 40 CHF), à ajuster dans les réglages des rappels si le bail ne les
        prévoit pas ;
      - *résiliation* : poser une date de fin dans Kesh ne résilie pas le bail (formule officielle, art. 266l CO) ;
      - *colocation* : une fiche a un seul locataire, celui de la QR-facture ; pour des colocataires solidaires, un
        contact « A et B » ; Kesh ne répartit pas le loyer ;
      - *TVA* : un loyer de logement est exclu (art. 21 al. 2 ch. 21 LTVA) ; une place de parc louée seule peut être
        imposable pour un bailleur assujetti ;
      - *prorata* : pas de calcul d'un mois partiel (Q-E2 de l'epic) ; le brouillon se corrige avant validation —
        phrase écrite ici si Guy suit la recommandation, sinon reportée à la 80-2a ; à trancher avant T7.
    - **Gardes du texte** : G18 ; G25 (jamais le mot « projet » : « compte analytique ») ; G26 (aucun nom
      d'entreprise ni de logiciel tiers) ; la garde « NNNN Nom » (aucun numéro de compte absent des plans livrés,
      par exemple 3400 ou 2030 : « Produits des loyers » s'écrit sans numéro). La **note en tête du manuel** qui liste
      les chapitres réécrits (Epic 77) se met à jour si elle existe.
15. **Corrections voisines et manuel d'administration** (part serveur, faite en T5 : elle reste dans la 80-1a même
    si l'écran sort en 80-1b) :
    - `facturation.tex` l. 895 (« le niveau 3, ferme, est la mise en demeure » → le niveau 3 est le plus ferme ; le
      renvoi au chapitre des baux pour un loyer s'écrit avec ce chapitre, en T7) et l. 933 (« Envoyez la mise en
      demeure » → « Envoyez le dernier rappel ») ;
    - glossaire `annexes.tex` : **l. 48**, l'entrée « Mise en demeure » se réécrit (le dernier niveau de rappel de
      Kesh n'est pas l'avis de l'art. 257d CO ; la phrase « Dans Kesh, c'est le niveau 3 par défaut » disparaît) ; l. 59,
      l'entrée « Rappel » ;
    - **greper** `mise en demeure` (et `mettons en demeure`) sur `docs/manual/` (`.tex` et PDF aplatis), sur l'i18n
      des quatre locales **et sur les `.rs` et les `.sql`** du dépôt ; chaque site traité ou justifié au Change Log.
      Le site connu du code, le modèle d'e-mail par défaut du niveau 3 (`email_template_defaults.rs`), **n'est pas
      modifié dans cette story** (Dev Notes) : il se justifie au Change Log par l'issue à ouvrir ;
    - `exports-de-souverainete.tex` : l. 33, « Les trente et une tables » → « trente-trois » ; l. 45-46,
      `leases.csv`, `lease_rents.csv` ;
    - `sauvegarde-et-restauration.tex`, paragraphe **« Compatibilité »** (l. 799) : les deux directions, dans la
      forme des releases précédentes — une sauvegarde de la 0.24.x **s'importe** dans la release qui porte cette
      migration, les baux restant vides ; une sauvegarde de cette release est **refusée** par la 0.24.x et les
      versions antérieures (tables inconnues) ;
    - **la règle générale « mêmes tables », fausse depuis la 0.19.0** (absences admises) : elle se réécrit en T5 —
      « une sauvegarde se réimporte dans une version qui porte **au moins les tables de la sauvegarde** ; une
      sauvegarde antérieure à laquelle manquent les tables ajoutées depuis la 0.19.0 s'importe, ces tables restant
      vides ; l'inverse est refusé ». Greper `mêmes tables` sur `docs/manual/fr/chapitres/administration/` **et sur
      le PDF aplati** (`pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`), chaque site au Change Log.
      Sites connus (`.tex`, `docs/manual/fr/chapitres/administration/`) : **à réécrire** —
      `sauvegarde-et-restauration.tex` l. 799 (ouverture du paragraphe « Compatibilité », qui dit aussi « refuse la
      moindre différence ») et l. 949 (procédure de reprise après une panne : « dans une version qui porte les mêmes
      tables … l'import refuse toute autre sauvegarde »), `mise-a-jour-de-kesh.tex` l. 477 (« Les sauvegardes
      d'avant »), `le-serveur-mcp.tex` l. 55 et l. 311 ; **à justifier, sans réécriture** (énoncé daté, vrai de sa
      release, ou autre sens) — `sauvegarde-et-restauration.tex` l. 371 (deux exports qui ne portent pas les mêmes
      tables : comparaison des empreintes, pas l'import) et l. 891 (« depuis la 0.16.0 », historique vrai),
      `mise-a-jour-de-kesh.tex` l. 389, 403, 417, 435 (« mêmes tables » d'une release à la suivante, vrai de chacune).
      Le recomptage des numéros de ligne se refait au T5, le fichier ayant pu bouger ;
    - `securite.tex` l. 106 : « 159 des 167 » → **« 163 des 171 »** et « 159 + 4 + 4 = 167 » → **« 163 + 4 + 4 = 171 »**
      (les quatre routes d'écriture des baux, AC-10) ; test `le_manuel_dit_le_compte_du_registre`
      (`crates/kesh-api/tests/audit_route_registry.rs`, vers l. 1331), qui l'exige égal au registre ;
    - `mise-a-jour-de-kesh.tex` : section neuve **« Passer à la 0.26.0 »** (release visée par l'epic, numéro
      provisoire jusqu'au tag ; elle se pose **au-dessus de « Passer à la 0.24.1 »** (l. 77), la 0.24.1 étant la
      dernière version publiée, et le dit : une
      0.25.x existera si l'Epic 70 ou le 89 part avant ; **greper `0\.26\.0` au tag** dans les manuels, le README et
      `website/`), sur le modèle de « Passer à la 0.24.0 » (l. 86-95) : sauvegarde complète d'avant la mise à jour (base, `.keshbackup`,
      dossier des documents) ; « une migration » avec le total recompté au moment de la rédaction (101 si la 80-1a
      est seule) ; aucune valeur existante réécrite, `kesh_version_min_required` inchangé ; **retour en arrière** :
      la version précédente ne démarre pas sur une base migrée et refuse une sauvegarde prise après la mise à jour,
      tout ce qui a été saisi depuis étant perdu.
    Manuel en **FR seul** ; DE, IT, EN plus tard (règle des manuels). Les PDF ne se commitent pas dans la branche.

### Tests rouges d'abord, et mutations

16. **Tests rouges** écrits et commités avant le code (un commit « test rouge »), en deux temps pour que la coupe
    reste gratuite.
    - **Serveur (T1)** :
      - les tests de `kesh-core` (AC-7) ;
      - un test d'intégration du dépôt : création, lecture, remplacement de l'historique, no-op, archivage,
        réactivation, archivage d'une fiche archivée et réactivation d'une fiche active (409), verrou optimiste,
        scoping société, et les tests d'audit d'AC-8 (clé d'API comprise) ;
      - un test d'API par refus de l'AC-9, avec ses `details` : `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`,
        `LEASE_ACCOUNT_INVALID` × cinq raisons (dont `FOREIGN_CURRENCY`) × deux champs, `LEASE_VAT_RATE_INVALID`,
        `LEASE_TENANT_IMMUTABLE`, `LEASE_ARCHIVED`, `LEASE_NOT_ARCHIVED`, un refus par ligne avec son `rentIndex`, 404
        d'une autre société, 403 pour Consultation, 403 `API_KEY_READ_ONLY` pour une clé en lecture seule ;
      - **F14** : une fiche dont le contact, puis le compte du loyer, est archivé après la création : le `PUT` qui n'y
        touche pas réussit ; le `PUT` qui remplace ce compte par un compte archivé est refusé ;
      - la liste porte `rentAccountId`, `chargesAccountId`, `createdAt`, et le loyer en vigueur d'un bail terminé ;
      - la facture : ses messages de contact figés avant l'extraction de la garde (AC-9) ;
      - **F18** : un test par garde (regroupement d'un compte de loyer, d'un compte d'acompte, d'une fiche archivée ;
        mise en devise ; réactivation d'un enfant dont le parent est désigné ; compte de loyer refusé comme compte de
        gains, puis de pertes de change, `RevenueAccount`) ; les `details` `designation: "lease"` et `site: "lease"` ;
      - l'import (AC-4), l'export et l'isolation des sociétés (AC-6), la remise à zéro (`EMPTY_BEFORE_RESET`).
    - **Écran (T6)** : les tests de `lease-helpers.ts`, et l'E2E Playwright `frontend/tests/e2e/leases.spec.ts` :
      créer une fiche avec deux lignes d'historique et une garantie, la relire, modifier l'acompte par une ligne
      neuve, archiver, afficher les archivés, réactiver ; un refus « fin avant l'entrée » affiché près du champ ; le
      bouton d'enregistrement verrouillé pendant l'envoi ; Consultation en lecture seule.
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
    - M15 l'écran n'envoie plus la date d'entrée comme date de la première ligne après un changement d'entrée ;
    - M16 l'export de `lease_rents` fait sa jointure sur `leases` sans filtre société ;
    - M17 la recherche des baux est retirée de `refuse_designated_parent_in_tx` (le regroupement d'un compte de bail
      doit rougir), puis du site « baux » de `currency_use_site_in_tx` (la mise en devise doit rougir) : un test chacun.
    - M18 la lecture des `leases` est retirée de `check_fx_accounts_in_tx` (un compte de loyer doit cesser d'être
      refusé comme compte de gains ou de pertes de change : le test de la troisième garde doit rougir).
    M15 appartient à l'écran : elle suit T6 si l'écran sort en 80-1b.

### Recette visuelle

18. Captures sur une base de démonstration (thème clair), jointes au Dev Agent Record et au prompt de la revue de
    code, rangées dans `kesh-gate-logs/80-1a/` : liste vide ; liste avec un bail en cours, un à venir, un terminé ;
    liste avec les archivés ; fiche neuve avec les propositions (TVA 0 %, comptes vides et aide ; puis comptes
    repris d'une fiche existante) ; garantie décochée puis cochée ; historique à deux lignes ; refus « fin avant
    l'entrée », « contact archivé », « compte non imputable », « acompte sans compte d'acompte », « taux de TVA
    refusé » ; le 409 du verrou avec son invite à recharger ; l'avertissement de doublon (F16) ; confirmation
    d'archivage ; fiche archivée avec « Réactiver » ; fiche vue par Consultation ; **liste vue par Consultation**. Rien
    sur la base du NAS. Toute la recette visuelle suit l'écran (80-1b si coupe).

## Tâches

- [ ] **T0** — reprise : `git fetch`, horodatage de la migration contre `main` et toutes les branches `origin/epic/*`, **`origin/story/*` et `origin/release/*`** (la story
  `origin/story/89-1-lot-transmis-annulation` porte `20261205000001_payment_batch_pain001_download.sql` ; `20261207000001`
  reste postérieur) (résultat au Change Log) ; les **gardes de l'extraction du contact** (AC-9) :
  `services_motif.rs` (`ac12_iii…`, `ac10_vi…`) et le doc-comment de `services/mod.rs`, nommés au Change Log ;
  fixtures appelant `Acteur::utilisateur(` (AC-8) ; réponses de Guy à Q1-Q4 et Q-E2 reportées, et décision de couper ou non ; inventaire P6
  (AC-3) ; inventaire des tests et des textes qui listent ou comptent les tables, avec **deux sondes** :
  `grep -rln '"exchange_rates"' crates` et `grep -rln '"products"' crates` (la première ne montre pas qu'il faut
  ajouter les baux à `EMPTY_BEFORE_RESET`), plus les sites connus d'AC-4, d'AC-6 et d'AC-10 (`EMPTY_BEFORE_RESET`,
  `data_count`, « 45 tables », « 31 tables » des quatre catalogues et du repli Svelte, les deux totaux du registre
  d'audit, `audit_acteur_garde`, `dates_recues_garde`, `arrondi_centime_garde`) ; **grep de `\b159\b` et de `\b167\b`
  sur les `.tex` de `docs/manual/` et sur le PDF aplati** (`securite.tex` l. 106 en porte deux : AC-10, AC-15).
- [ ] **T1** — tests rouges du serveur (AC-16, part serveur), commit ; ils se posent sur des signatures provisoires
  (`todo!()`) ou en `#[ignore]` levé à T4/T5.
- [ ] **T2** — `kesh-core` : module `leases` (AC-7).
- [ ] **T3** — migration, P5, P6, squash, sauvegarde, import, absences admises, remise à zéro (AC-1 à AC-5), commit ;
  gate ciblé sur les binaires `kesh-db` touchés (le gate complet reste obligatoire à T5).
- [ ] **T4** — entités, dépôt (AC-8), fonction pure `revenue_account_rejection` et son appel par `invoices.rs`,
  gardes de désignation d'un compte (F18 : `ParentDesignation::Lease`, site « baux » de `currency_use_site_in_tx`, lecture des baux par `check_fx_accounts_in_tx`),
  commit.
- [ ] **T5** — routes, `AppError::Lease`, clés d'erreur et d'audit des quatre catalogues, audit, extraction de la
  garde du contact, export et ses textes, `api-external.md`, **manuel d'administration et corrections voisines**
  (AC-6, AC-9 à AC-11, AC-15), mutations du serveur (M1 à M14, M16 à M18), commit. **Gate complet, puis push : la tête de
  T5 est un état serveur complet, point de coupe possible vers une 80-1b.**
- [ ] **T6** — tests rouges de l'écran (AC-16, part écran), commit ; écran, menu, i18n de l'écran (AC-12, AC-13),
  commit.
- [ ] **T7** — chapitre « Baux et loyers » (AC-14) et renvoi de `facturation.tex` vers lui : **chaque règle de F1 à
  F18 et de l'AC-7 et de l'AC-9 se retrouve au chapitre** (liste de contrôle au Change Log, règle → phrase) ; `make
  fr` dans `docs/manual/` pour vérifier la compilation, PDF non commités.
- [ ] **T8** — mutation M15 (AC-17), recette visuelle (AC-18).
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
- **Coupe** : si Guy décide de couper, la 80-1a s'arrête à la tête de T5 (gate complet vert, poussée) ; la 80-1b
  reprend T6, T7, la mutation M15 et la recette visuelle, avec les tests rouges de l'écran. Rien de T1 à T5 ne
  dépend de l'écran.
- **Modèle d'e-mail du niveau 3** (`email_template_defaults.rs`, « Nous vous mettons en demeure… ») : son texte
  **n'est pas dans cette story**. **Issue à ouvrir par l'orchestrateur, décision de Guy.** Les modèles des sociétés
  existantes sont déjà copiés en base : ce n'est pas un correctif de migration. Le chapitre des baux dit seulement que
  ce modèle emploie le mot sans avoir l'effet de l'art. 257d CO (AC-14).
- **Pour la 80-2a** (ne pas coder ici) : la fiche fournit `rent_at`, les comptes, le taux, l'objet ; la 80-2a ajoute
  à `invoices` le lien (bail, type, période) et sa contrainte unique. Les colonnes ajoutées à `invoices` doivent être
  **nullables ou à défaut**, sinon une sauvegarde de la 0.24.x ne s'importe plus, et entrer aux absences admises.
  L'ordre `invoices` avant `leases` de `TABLES_TO_TRUNCATE` est le bon pour la restauration (parents insérés
  d'abord). Le lot prend la valeur au 1er du mois (une ligne datée un 15 vaut le mois suivant).
- **Pour la 80-2a** (suite) : sa migration **s'ajoute** à la section « Passer à la 0.26.0 » du manuel
  d'administration (deux migrations, total recompté), au paragraphe « Compatibilité » et aux notes de version ; elle
  signale, dans le compte rendu bail par bail, un locataire sans adresse complète (F17).
- **Pour la 80-2b** : le PDF du lot ne se produit pas pour un bail dont le locataire n'a pas d'adresse complète (le
  PDF de sa facture ne se produit pas, F17) ; le compte rendu du lot le dit.

## Notes de version

- **Nouveau : la fiche de bail.** Le menu « Baux » tient, pour chaque locataire et chaque objet loué, le loyer et
  l'acompte de charges avec leur historique daté, les comptes, la TVA, la durée, le préavis, la garantie (pour
  information) et une remarque.
- ⚠️ **Migration** : deux tables neuves (`leases`, `lease_rents`), non breaking. Sauvegarde complète d'avant la mise à
  jour obligatoire (base, `.keshbackup`, dossier des documents). Une sauvegarde d'une version antérieure reste
  importable (sans baux) ; une sauvegarde de cette version est refusée par les versions antérieures, et le retour en
  arrière passe par la sauvegarde d'avant la mise à jour.
- **API** : six routes neuves sous `/api/v1/leases` (ajout). **Export** : `leases.csv`, `lease_rents.csv`.

## Change Log

- 2026-12-05 — fiche rédigée (Opus 5.5) au kickoff de l'Epic 80 recadré, d'après les décisions de Guy du 2026-12-05 ;
  statut `drafted` ; questions Q1 à Q4 au Project Lead ; validation P1 à lancer.
- 2026-12-05 — **Validation P1 (Sonnet) 0/2/8/12, remédiée** (Opus 5.5), en un seul lot ; rapport :
  `kesh-gate-logs/e80/80-1a/validation-P1.md`. Choix de l'orchestrateur appliqués :
  - **H1** : acteur d'audit par `Acteur` (AC-8, AC-10), garde `audit_acteur_garde` nommée, test d'une clé d'API ;
  - **H2** : paragraphe « Compatibilité » et section de mise à jour du manuel d'administration (AC-15), notes de
    version ;
  - **M1** : première voie — contact contrôlé au `POST` seulement, comptes et taux au `PUT` s'ils changent (F14),
    test ;
  - **M2** : fonction pure partagée `revenue_account_rejection` et contrôle de devise, sans « fonction neuve » ; écart
    « imputable plus strict » déclaré (F5) ;
  - **M3** : garde du contact extraite avec un résultat neutre, messages de la facture figés par un test ;
  - **M4** : test d'isolation des sociétés à l'export, mutation M16 ;
  - **M5** : `EMPTY_BEFORE_RESET`, `data_count` 45 → 47, « 45 tables », « 31 tables » (quatre catalogues et repli
    Svelte), `exports-de-souverainete.tex` l. 33, registre d'audit (deux statuts, deux totaux), gardes
    `dates_recues_garde` et `arrondi_centime_garde` (AC-4, AC-6, AC-9, AC-10, T0) ;
  - **M6** : grep étendu aux `.rs` et `.sql`, `annexes.tex` l. 48, phrase du modèle d'e-mail du niveau 3 au chapitre ;
    texte du modèle hors story (Dev Notes : issue à ouvrir par l'orchestrateur, décision de Guy) ;
  - **M7** : `rentAccountId`, `chargesAccountId`, `createdAt` dans l'élément de liste, fiche archivée comprise (F7) ;
    pagination écrite comme angle mort assumé ;
  - **M8** : une seule variante `AppError::Lease(…)`, `LEASE_VAT_RATE_INVALID`, `details` par champ ou par ligne ;
  - **L1 à L12** appliqués : doc-comment des absences admises (AC-4) ; clé en lecture seule (F13) ; cas précisés
    (F11, F12, F15, `LEASE_NOT_ARCHIVED`) ; doublon (F16) ; adresse du locataire renvoyée à la 80-2b (F17) ; manuel
    (AC-14) ; recette visuelle (AC-18) ; libellé du taux 0 % (AC-12) ; préfixe `leases-` (AC-13) ; tests d'audit
    (AC-8) ; Dev Notes de la 80-2a ; sonde `products` (T0) ;
  - **taille (axe 4)** : pas de découpage ; coupe rendue gratuite (T1 à T5 = état serveur complet, gate complet et
    push à la fin de T5 ; écran, chapitre et recette en 80-1b si Guy le décide).
  Choix laissés au remédiateur, là où le rapport ouvrait une alternative : archivage d'une fiche archivée et
  réactivation d'une fiche active refusés en 409 (code neuf `LEASE_NOT_ARCHIVED`, patron de l'article) ; loyer en
  vigueur d'un bail terminé = dernière ligne ; signalement de l'adresse incomplète renvoyé à la 80-2b plutôt qu'à la
  saisie ; refus de TVA traduit par la route depuis `verify_vat_rates_against_db`. Fichier d'epic mis à jour (coupe
  gratuite, manuel, fichiers touchés, Q-E2). Q1 à Q4 et Q-E1 à Q-E4 restent ouvertes à Guy ; conséquences relevées
  ajoutées (Q1, Q2, Q4, Q-E2). Passe 2 à lancer (modèle différent : Opus).

- 2026-12-05 — **Validation P2 (Opus) 0/0/3/12, remédiée**, en un seul lot ; rapport :
  `kesh-gate-logs/e80/80-1a/validation-P2.md`. Choix de l'orchestrateur appliqués :
  - **M1** : garde du contact en enveloppe dans `routes/invoices.rs` (`&state.pool`), module partagé **hors de
    `services/`** sur un `&MySqlPool` ; gardes `services_motif.rs` (`ac12_iii…`, `ac10_vi…`) et doc-comment de
    `services/mod.rs` nommés (AC-9, T0, « code actuel ») ;
  - **M2, option (a)** : `ParentDesignation::Lease`, site « baux » de `currency_use_site_in_tx`, messages des quatre
    catalogues, phrase au plan comptable, un test par garde, mutation M17 (F18, AC-8, AC-14, AC-17, T4) ;
  - **M3** : règle générale « mêmes tables » réécrite en T5 (AC-15) ; greper sur `administration/` (11 sites `.tex`,
    même contenu confirmé au PDF aplati) : **5 à réécrire** (`sauvegarde-et-restauration.tex` l. 799 et 949,
    `mise-a-jour-de-kesh.tex` l. 477, `le-serveur-mcp.tex` l. 55 et 311), **6 à justifier** (l. 371, 891 ;
    `mise-a-jour-de-kesh.tex` l. 389, 403, 417, 435 : sens ou énoncé daté, vrais) ; recomptés au T5 ;
  - **L1** `vat::validate_vat_rate` (AC-9) ; **L2** `Acteur` par valeur ; **L3** fixtures hors `cfg(test)` (AC-8, T0) ;
    **L4** totaux du registre (167→171, 159→163, 135→139, 171→175 ; 33 et 3 inchangés) ; **L5** garde du contact lue
    par `find_by_id` puis comparée (« code actuel ») ; **L6** adresse incomplète (F17) renvoyée à la 80-2a et à la
    80-2b, inscrite au fichier d'epic (commit local, non poussé) ; **L7** section « Passer à la 0.26.0 » (version
    sur laquelle elle se pose, Dev Notes de la 80-2a, grep `0\.26\.0`) ; **L8** T0 étendu à `origin/story/*` et
    `origin/release/*` ; **L9** `chapitres.txt` et G29 (AC-14) ; **L10** garantie bornée à 1 000 000 000 (AC-1, AC-7,
    AC-14) ; **L11** `FirstRentNotAtStart` jugé sur les dates (AC-7) ; **L12** locataire non tenu d'être client,
    sélecteur proposant d'abord les clients (F1, AC-14).
  Pas de signal de recyclage (les trois MEDIUM sont des oublis d'origine). Passe 3 à lancer (modèle différent :
  Sonnet).
- 2026-12-05 — Validation P3 (Sonnet) 0/0/3/6 : M1, L1-L4 et G25 remédiés ; M2, M3, L5 et L6 (nés de F18, premier
  recyclage) en attente de la décision de Guy.
- 2026-12-05 — **Décision de Guy (2026-12-05) : F18 entière, variante (a) ; M2, M3, L5 et L6 remédiés.** F18 couvre
  trois gardes (regroupement, devise, compte de gains ou de pertes de change) et toute leur propagation : **M2**
  `designation: "lease"` et `site: "lease"` aux `details`, énumérations de `error-account-currency-in-use` et de
  `error-fx-account-revenue-account` (quatre locales, replis G9), cinq sites du guide de l'API (AC-11) plus un
  sixième trouvé au grep (l. 1437, `revenueAccount`), AC-14 par la liste des sites des deux chapitres et le grep du
  symptôme ; **M3** lecture des `leases` par `check_fx_accounts_in_tx`, test et mutation M18 (AC-17, T5), manuel
  `comptabilite-multi-devises.tex` ; **L5** T7 « F1 à F18 » ; **L6** clés `error-account-parent-designated-lease` et
  `error-account-reactivate-parent-designated-lease`, alignées sur le patron `…-product` (grep de `parent-designated`
  dans `messages.ftl`). `comptabilite-multi-devises.tex` ajouté à la liste des fichiers du fichier d'epic (commit
  local `328998d72`, non poussé). Passe de validation à lancer sur ce lot.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
