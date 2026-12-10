# Story 80-1a : la fiche de bail (serveur)

Status: done

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md` — décisions de Guy du 2026-12-05 **B1** (contenu de
la fiche), **B2** (le loyer n'est pas un article), **B3** (réécrite le 2026-12-05 au soir : une seule facture, celle
du loyer ; **les acomptes de charges ne figurent pas sur la fiche**, ils se facturent à part). Issue : **#223**
(versant loyers ; elle reste ouverte après l'epic). Commits : `refs #223`. Story sœur : **80-1b**
(`80-1b-fiche-de-bail-ecran.md`, écran et chapitre), qui dépend de celle-ci.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux une **fiche de bail** par locataire et par objet loué, qui porte le loyer avec son historique daté, le
compte de produit, le traitement TVA et tous les éléments du bail,
afin que Kesh sache, pour chaque mois, quoi facturer à qui et sur quel compte — et que la story 80-2a puisse préparer
les factures du mois sans que je les ressaisisse.

Cette story livre le **serveur** : schéma, règles, routes, audit, sauvegarde, export, guide de l'API, manuel
d'administration et corrections voisines du manuel de l'utilisateur. L'écran et le chapitre « Factures récurrentes » sont
la **80-1b**.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core` (règles de la fiche, loyer à une date, état du bail), `kesh-db` (migration, entités, dépôt,
sauvegarde, squash de test, garde de désignation), `kesh-api` (routes, erreurs, audit, export global), `kesh-i18n`
(codes d'erreur et audit, quatre locales). Le texte existant de l'écran d'export (« 31 tables », repli de
`routes/(app)/export/+page.svelte`, AC-6) est une page de `routes/`, non un domaine `features/` : il n'ajoute pas de
module. Le doc-comment de `frontend/src/lib/features/accounts/fx-accounts.ts` (AC-8, ligne 67), comme celui d'`account-options.ts` (l. 143, B2-P3 L10), ne change **aucun
comportement** : ce n'est pas du code de production modifié, les modules restent quatre (validation B2-P2, L6).

**Coupe accordée par Guy le 2026-12-05** (validation P4, M4 : second recyclage). La story s'arrête à la tête de
**T5** : état serveur complet, gates du backend, du frontend et E2E complet verts (M3, à jouer sur la tête finale), push. L'écran (ancienne T6),
ses tests, sa part d'i18n, le chapitre « Factures récurrentes » (ancienne T7), la mutation M15 et la recette visuelle
(ancienne T8) forment la **80-1b**. La 80-2a ne dépend que du serveur : elle part de la 80-1a.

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
- **Garde de devise et de change de l'article** (`crates/kesh-db/src/repositories/products.rs`,
  `guard_revenue_account_in_tx`, l. 147-166, appelée **avant** la lecture de la ligne d'article, l. 312-326) :
  `accounts::lock_company_currency_in_tx(tx, company_id, CompanyLock::Share)`, puis
  `accounts::refuse_designation_in_tx(tx, company_id, &state, account_id, true)` (`accounts.rs` l. 3273), enveloppe
  de **`accounts::designation_refusal_in_tx`** (l. 3248), qui rend `Option<DesignationRefusal>` :
  `ForeignCurrency { currency }` (devise relue `LOCK IN SHARE MODE`) ou `FxDifference(FxDesignationHit)` (compte de
  gains ou de pertes de change, de la société ou propre à un compte en devise, archivé compris ; recherches
  verrouillantes). Index de la recherche inverse : `idx_products_default_revenue_account`
  (`20260804000001_products_default_revenue_account.sql`, l. 38). La facture, elle, contrôle la devise par
  `refuse_foreign_currency_accounts_in_tx` (l. 3315), qui lit **sans verrou** et ne cherche aucune désignation de
  change : **la fiche ne l'emploie pas** (validation P4, H1).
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
  **Le locataire se change sur la fiche** (décision de Guy du 2026-12-05, Q-3 : un couple loue, se sépare, et l'un
  des deux reprend le bail) ; les factures déjà émises restent au nom de l'ancien, le lot du mois de la 80-2a facture
  le locataire en place au moment du lot ; un couple peut être un seul contact du carnet d'adresses. **Le locataire n'a pas à être marqué client** (`is_client` n'est pas exigé,
  ni au serveur ni à l'écran), comme pour une facture ; le sélecteur liste les contacts actifs par nom.
- **F2 — Les dates.** Entrée obligatoire ; durée **indéterminée** (par défaut) ou **fixe** ; date de fin facultative
  pour une durée indéterminée (on la pose à la résiliation), obligatoire pour une durée fixe ; fin ≥ entrée.
- **F3 — L'historique daté du loyer** : chaque ligne dit « dès le <date> : loyer X ». Il ne porte que le loyer :
  **les acomptes de charges ne figurent pas sur la fiche** (décision de Guy du 2026-12-05, Q2 et Q4) ; ils se
  facturent à part, par des factures séparées, en attendant le décompte des charges (#877). La première ligne est
  datée de l'entrée. Le montant en vigueur à une date est celui de la ligne **la plus récente dont la date ≤ cette
  date** (`rent_at`, `kesh-core`). Avant l'entrée : aucun. **Bail ancien** (ceux de Guy) : on saisit la date d'entrée
  réelle avec le loyer actuel ; l'historique antérieur est sans effet sur les factures à venir (l'aide de l'écran et
  le manuel le disent, 80-1b).
- **F4 — L'historique s'écrit avec la fiche** : le `PUT` de la fiche porte la liste complète des lignes (remplacement
  entier, sous le même verrou optimiste). Pas de route par ligne : un seul formulaire, un seul audit. Une facture déjà
  émise ne change jamais quand l'historique change (elle porte ses propres montants, 80-2a) ; le manuel le dit.
- **F5 — Le compte du loyer**, seul compte de la fiche, obligatoire. Il est contrôlé par **les refus de la validation
  d'une facture et par la garde du compte de produit de l'article, telle quelle** (validation P4, H1 : la variante
  simple, qui réutilise le code de l'article) — **six refus** : introuvable ou d'une autre société, inactif, non
  produit, non imputable (la fonction pure `revenue_account_rejection`), **en devise étrangère**, et **compte de gains
  ou de pertes de change** désigné, de la société ou propre à un compte en devise, archivé compris
  (`designation_refusal_in_tx(…, true)`, CO 959b : un loyer n'est pas un gain de change). Ainsi un lot ne tombe pas à
  la validation sur un compte que la fiche aurait accepté, et le compte du loyer ne bloque jamais la réévaluation ni
  les conversions (troisième garde de F18). **Écart assumé** : la facture exempte le compte de produit par défaut de
  la société du critère « imputable » (D3-bis) ; la fiche ne l'exempte pas. Elle est donc plus stricte pour ce seul
  compte, ce qui est inoffensif : tout compte qu'elle accepte, la facture l'accepte.
- **F6 — TVA.** La fiche porte un **taux**, parmi les taux actifs de la société ; l'écran **propose** 0 % à la
  création. Le taux garde son libellé existant « 0,00 % — Exonéré » ; l'écran affiche à côté l'aide « exclue, art. 21
  LTVA » (Q-E4, confirmée par Guy le 2026-12-05). Le serveur n'impose aucune valeur.
- **F7 — Valeur proposée par l'écran, jamais par le serveur** (Q1, tranchée par Guy le 2026-12-05 : Guy crée son
  compte « Produits des loyers ») : à la création, le compte du loyer est celui de la **fiche créée le plus
  récemment** dans la société, **archivée comprise**, s'il y en a une ; sinon vide, avec l'aide « par exemple un
  compte de produits « Produits des loyers » ; créez-le dans le plan comptable s'il manque ». Kesh ne crée aucun
  compte (« un appariement propose, il ne crée jamais »). **Moyen** (serveur, ici) : chaque élément de `GET /leases`
  porte `rentAccountId` et `createdAt` (AC-9) ; l'écran (80-1b) lit la liste avec `includeArchived=true` et la limite
  maximale de la route, et prend l'élément au `createdAt` le plus récent (à égalité, l'`id` le plus grand). **Angle
  mort assumé** : au-delà d'une page de fiches, la proposition peut venir d'une fiche moins récente ; elle se relit
  avant l'enregistrement, et les comptes ne sont pas faussés.
- **F8 — Information seulement, sans calcul** : préavis (en mois) et termes de résiliation (texte), taux de référence
  et IPC à la signature, date de la dernière adaptation, garantie (case, montant, banque, date), remarque. Kesh ne
  calcule ni l'adaptation du loyer, ni un délai de résiliation, et n'écrit **aucune écriture** pour la garantie.
- **F9 — Garantie** : case décochée → montant, banque et date vides (refus sinon) ; cochée → les trois facultatifs.
- **F10 — L'échéance se note à titre d'information** (Q3, tranchée par Guy le 2026-12-05 : « la fiche a tous les
  éléments du bail ») : champ **texte libre** facultatif `due_terms` (`dueTerms`, 255 caractères au plus), par
  exemple « payable d'avance le 1er du mois » ou « trimestriellement d'avance ». **Elle ne pilote pas la
  facturation** : le lot date et fait échoir ses factures le 1er (B4, 80-2a), quoi que dise ce champ. *Pourquoi le
  texte plutôt qu'un jour du mois* : c'est le plus simple — une seule borne (la longueur), le patron des termes de
  résiliation (F8), aucun refus neuf ni aucune règle de 1 à 31 (ni de 29, 30 ou 31 selon le mois) ; et il garde ce
  qu'un jour ne dit pas (« d'avance », une échéance trimestrielle), puisque rien ne le calcule.
- **F11 — Archiver et réactiver.** Une fiche ne se supprime pas. Elle s'**archive** (le lot l'ignore, la liste la
  cache par défaut) et se **réactive** : recréer une fiche archivée par erreur échapperait à la garde d'unicité des
  périodes de la 80-2a, d'où la réactivation (différence assumée avec l'article). Une fiche archivée ne se modifie pas.
  Archiver une fiche déjà archivée → 409 `LEASE_ARCHIVED` (patron de l'article) ; réactiver une fiche active → 409
  `LEASE_NOT_ARCHIVED`. La réactivation ne recontrôle ni le contact, ni le compte du loyer, ni le taux (F14) : la 80-2a
  rendra en échec le bail dont un élément est devenu inutilisable.
- **F12 — État affiché** (calculé, non stocké) : « à venir » (aujourd'hui < entrée), « en cours », « terminé »
  (fin < aujourd'hui) ; « archivé » prime. Le loyer **en vigueur** affiché est celui de `rent_at` au jour de Zurich,
  quel que soit l'état : pour un bail terminé ou archivé, la dernière ligne ; `null` seulement avant l'entrée.
- **F13 — Droits** : Consultation lit ; Comptable et Administrateur créent, modifient, archivent, réactivent (comme
  l'article). Une clé d'API **d'écriture** agit comme un comptable, et l'audit porte la clé (`actor_type='api_key'`),
  non une personne ; une clé **en lecture seule** reçoit 403 `API_KEY_READ_ONLY` sur toute écriture (garde existante).
- **F14 — Ce qui se contrôle à la création, et ce qui se contrôle à la modification** (patron « inchangé » de
  l'article, D4).
  - Le **contact** (introuvable, d'une autre société, archivé) se contrôle au `POST`, et au `PUT` **seulement s'il
    change** (F1, décision de Guy du 2026-12-05) : un contact inchangé, même archivé depuis, passe. Archiver plus tard le contact d'une fiche n'est pas bloqué
    (« signaler, jamais bloquer ») ; la 80-2a rendra ce bail en échec dans son compte rendu.
  - Le **compte du loyer** se contrôle au `POST`, et au `PUT` **seulement s'il change** (valeur reçue différente de la
    valeur en base). Une fiche dont le compte a été archivé depuis se modifie donc encore, tant qu'on ne touche pas ce
    compte.
  - **Le taux de TVA se contrôle toujours, au `POST` et au `PUT`, même inchangé** (décision de Guy du 2026-12-06,
    variante (b) de la 89-7, #1854) : un taux désactivé est refusé (`400`, `verify_vat_rates_against_db`) **sans
    exemption « inchangé »**. L'écran (80-1b) ouvre alors le champ vide, avec un avis, et exige un choix parmi les
    taux actifs avant d'enregistrer ; la liste des baux marque les baux à taux désactivé. Le patron D4 de l'article ne
    vaut donc que pour le contact et le compte. La réactivation d'une fiche archivée ne recontrôle pas le taux : la
    80-2a rend en échec le bail dont le taux est désactivé (le lot passe par la même vérification serveur).
  - *Exemple réel* : le locataire part ; on pose la date de fin, on archive le contact, puis on corrige une ligne
    d'historique. Le `PUT` réussit.
- **F15 — Cas précisés** :
  - **tous les paramètres de la fiche sont modifiables par le `PUT`** (décision de Guy du 2026-12-05) : dates, loyers,
    compte, TVA, échéance, garantie, préavis, termes, remarque, etc., **et le locataire** (F1, Q-3 tranchée par Guy le
    2026-12-05 : locataire modifiable) ;
  - au `PUT`, `contactId` est **facultatif** : absent, le locataire reste ; présent et différent, il change, contrôlé
    comme à la création (`LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`) ; l'audit `{before, after}` porte l'ancien
    et le nouveau locataire (`contactId`, `contactName`) ;
  - les montants voyagent en **chaînes JSON** (convention Kesh), dans les deux sens.
- **F16 — Doublon par double clic** : deux `POST` identiques créeraient deux fiches, et avec la 80-2a deux factures
  au même locataire pour le même mois. Prévention **à l'écran (80-1b)** : le bouton d'enregistrement est
  **verrouillé pendant l'envoi** (testé à l'E2E), et l'écran affiche un **avertissement non bloquant** quand on crée
  une fiche active au même contact et au même objet (libellé comparé sans les blancs de tête et de fin, sans la casse)
  qu'une fiche active existante ; une phrase au manuel. **Le serveur ne refuse pas** (rien à coder dans la 80-1a).
  **Angle mort assumé** (validation B2-P3, L8) : l'avertissement compare aux fiches de la liste lue ; au-delà d'une
  page (100 fiches), il peut ne pas voir un doublon, sans effet sur les comptes (comme F7) ; la phrase du manuel le dit.
- **F17 — Adresse du locataire** : le PDF d'une facture exige le NPA et la localité du débiteur. La fiche n'en
  contrôle rien ; le manuel le dit en une phrase, et le signalement d'un bail au locataire sans adresse complète est
  **renvoyé à la 80-2a** (compte rendu bail par bail, selon la table du fichier d'epic) **et à la 80-2b** (PDF du lot,
  qui ne se produit pas pour ce bail). L'adresse est écrite aux Dev Notes de la 80-1a **et** au fichier d'epic, aux
  lignes de la 80-2a et de la 80-2b (T0).

- **F18 — Un compte de bail est protégé comme un compte d'article** (validation P2, M2 ; décision de l'orchestrateur,
  option (a) : ce qui protège les données se code). Le plan comptable refuse, sur un compte désigné par un bail
  (le compte du loyer, seul compte de la fiche, fiche **archivée comprise**) : de le **rendre compte de
  regroupement** (`ParentDesignation::Lease { lease_id, object_label, tenant_name, active }`, refus sur le patron
  `ParentDesignation::Product`, #1431) ; de le **mettre en devise étrangère** (site « baux » de
  `currency_use_site_in_tx`, patron `CurrencyUseSite::Product`) ; de le **désigner compte de gains ou de pertes de
  change** (troisième garde : `check_fx_accounts_in_tx` lit aussi les baux, `FxAccountReason::RevenueAccount`, CO
  959b — un loyer est un produit, non un écart de change). **Décision de Guy du 2026-12-05 : « Tout coder »** — les
  trois gardes et toute leur propagation (codes, `details`, messages des quatre catalogues, guide de l'API, manuel).
  Sans cela, un bailleur qui crée « Produits des loyers » puis des sous-comptes par immeuble ferait tomber tous ses
  baux au lot de la 80-2a, ce que F5 veut éviter. Les modules restent ceux de la fiche (`kesh-db`, `kesh-api`).
  **La garde symétrique**, du côté du bail, est celle de l'article, telle quelle (F5, AC-8 : un compte de change ne
  devient pas compte du loyer), sans quoi la troisième garde bloquerait la réévaluation et les conversions
  (validation P4, H1). **Libérer un compte retenu par un bail archivé** : une fiche archivée ne se modifie pas (F11) ;
  la marche d'une fiche **archivée** est de **réactiver la fiche, changer son compte, l'archiver de nouveau**, celle
  d'une fiche **active** de changer son compte (la réactiver rendrait 409 `LEASE_NOT_ARCHIVED`) — le message et le
  manuel la disent **sous condition** (validation P4, L4 ; B2-P3, L1), et ils nomment le bail par son objet **et le nom de son locataire**, pour distinguer
  deux baux « Place de parc ».

## Questions au Project Lead — tranchées par Guy le 2026-12-05

- **Q1 — « Produits des loyers » n'existe dans aucun plan comptable de Kesh.** **Tranchée par Guy le 2026-12-05 :
  recommandation suivie.** Guy crée son compte « Produits des loyers » ; l'écran propose le compte de la fiche la plus
  récente (F7), et pour la première fiche un champ vide avec l'aide. Aucun compte n'est ajouté aux plans livrés.
- **Q2 — Compte de l'acompte de charges.** **Tranchée par Guy le 2026-12-05 : les acomptes de charges ne figurent
  pas sur la fiche de bail.** Ils se facturent à part, par des factures séparées, pour le moment (#877 plus tard). La
  fiche n'a plus de compte ni de montant d'acompte ; elle n'a qu'un compte, celui du loyer (F3, F5).
- **Q3 — Échéance.** **Tranchée par Guy le 2026-12-05 : elle se note à titre d'information** sur la fiche (« la
  fiche a tous les éléments du bail ») et ne pilote pas la facturation : champ texte libre (F10).
- **Q4 — Loyer et acompte dans le même historique.** **Tranchée par Guy le 2026-12-05 : sans objet** (Q2) :
  l'historique daté ne porte que le loyer.
- **Q-E2 de l'epic (prorata).** **Tranchée par Guy le 2026-12-05** : aucun prorata dans cette version, **mais à
  ajouter rapidement** : story 80-2c « prorata d'entrée et de sortie », après la 80-2b. La phrase du manuel
  (« corriger le brouillon du premier ou du dernier mois ») s'écrit au chapitre de la 80-1b.
- **Q-E3 et Q-E4 de l'epic.** **Tranchées par Guy le 2026-12-05 : recommandations confirmées** — pas d'envoi du lot
  par e-mail ; le taux reste « 0,00 % — Exonéré », avec l'aide « exclue, art. 21 LTVA » (F6).

## Critères d'acceptation

### Schéma

1. **Migration** `crates/kesh-db/migrations/<horodatage>_leases.sql`, horodatage strictement postérieur à toute
   migration de `main` et des branches d'epic ouvertes au T0 (proposé `20261207000001` ; contrôle au T0, résultat au
   Change Log). Ni `IF NOT EXISTS`, ni `ENUM`. `ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci`.
   - `CREATE TABLE leases` : `id BIGINT AUTO_INCREMENT PRIMARY KEY` ; `company_id BIGINT NOT NULL` (FK
     `companies(id)`, `RESTRICT`) ; `contact_id BIGINT NOT NULL` (FK `contacts(id)`, `RESTRICT`) ;
     `object_label VARCHAR(255) NOT NULL` ; `object_address VARCHAR(500) NULL` ; `start_date DATE NOT NULL` ;
     `fixed_term BOOLEAN NOT NULL DEFAULT FALSE` ; `end_date DATE NULL` ; `due_terms VARCHAR(255) NULL` (échéance
     notée, F10) ; `notice_months SMALLINT NULL` ; `termination_terms VARCHAR(255) NULL` ; `reference_rate
     DECIMAL(4,2) NULL` ; `cpi_at_signature VARCHAR(64) NULL` ; `last_adjustment_date DATE NULL` ; `deposit_held
     BOOLEAN NOT NULL DEFAULT FALSE` ; `deposit_amount DECIMAL(19,2) NULL` ; `deposit_bank VARCHAR(255) NULL` ;
     `deposit_date DATE NULL` ; `remark TEXT NULL` ; `rent_account_id BIGINT NOT NULL` (FK `accounts(id)`,
     `RESTRICT`) ; `vat_rate DECIMAL(5,2) NOT NULL` ; `active BOOLEAN NOT NULL DEFAULT TRUE` ; `version INT NOT NULL
     DEFAULT 1` ; `created_at`, `updated_at` `DATETIME(3)` sur le patron de `products` ; index `(company_id, active)`,
     `(contact_id)` et **`idx_leases_rent_account (rent_account_id)`**, sur le patron de
     `idx_products_default_revenue_account` : les gardes de F18 cherchent les baux par ce seul index, sans `OR`
     (validation P4, M1). Contraintes **nommées** : `chk_leases_object_label_not_empty`
     (`CHAR_LENGTH(TRIM(object_label)) > 0`), `chk_leases_end_after_start` (`end_date IS NULL OR end_date >=
     start_date`), `chk_leases_fixed_term_end` (`fixed_term = FALSE OR end_date IS NOT NULL`),
     `chk_leases_notice_months` (0 à 24), `chk_leases_reference_rate` (0 à 20), `chk_leases_deposit` (`deposit_held =
     TRUE OR (deposit_amount IS NULL AND deposit_bank IS NULL AND deposit_date IS NULL)`),
     `chk_leases_deposit_amount` (≥ 0 et ≤ 1 000 000 000, comme les loyers).
   - `CREATE TABLE lease_rents` : `id BIGINT AUTO_INCREMENT PRIMARY KEY` ; `lease_id BIGINT NOT NULL` (FK
     `leases(id)`, `RESTRICT`) ; `valid_from DATE NOT NULL` ; `rent_amount DECIMAL(19,2) NOT NULL` ; `created_at
     DATETIME(3)` ; `CONSTRAINT uq_lease_rents_lease_date UNIQUE (lease_id, valid_from)` ; `chk_lease_rents_rent` (`> 0
     AND <= 1000000000`). Aucune colonne d'acompte de charges (Q2).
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
   - **Cellules de texte libre** (validation B2-P1, H1) : chaque cellule de texte libre des deux sérialiseurs passe
     par **`txt()`** (`csv_tables.rs` l. 155-171, qui appelle `util::csv_sanitize`) : `object_label`,
     `object_address`, `due_terms`, `termination_terms`, `cpi_at_signature`, `deposit_bank` et `remark`. Ces cellules
     sont saisies par un Comptable ou par une clé d'écriture et l'export s'ouvre dans un tableur : sans `txt()`, une
     cellule `=1+1` sort en formule (injection ; précédent de la 25-5-a, #386). `lease_rents.csv` n'a **aucune**
     cellule de texte (`id`, `lease_id`, `valid_from`, `rent_amount`, `created_at`) : le test ne porte que sur
     `leases.csv`, sur le patron de `serialize_invoice_reminders_csv_neutralise_destinataire_et_note`
     (`csv_tables.rs`, vers l. 2679) : un `object_label` à `=1+1` (`String` non nul, qui appelle `txt()` directement ;
     les champs facultatifs passent par `fmt_opt_str`, qui appelle déjà `txt()`, l. 155) ne sort pas en formule ;
     **mutation M20** (AC-17), qui retire `txt()` de `object_label`.
   - **Échelle décimale** (validation B2-P1, M1) : `rent_amount` et `deposit_amount` sont en `DECIMAL(19,2)` et
     `reference_rate` en `DECIMAL(4,2)`, donc **deux décimales** à l'export (les articles sont en (19,4)). Le
     sérialiseur réutilise `DEC_19_2` pour les montants et ajoute la constante **`DEC_4_2`** (voisine de `DEC_5_2`,
     `csv_tables.rs` l. 110-120) pour le taux de référence. Le guide de l'API et le manuel le disent (AC-11, AC-15).
   - **Test de colonnes** (validation B2-P1, L8) : le test de `csv_tables.rs` (vers l. 2926, `assert_eq!(ici,
     registre)` avec `COLONNES_HORS_EXPORT`) échoue, bruyamment, tant que les deux tables n'y entrent pas : il est
     du T0 et du T5.
   - **Isolation des sociétés** (test) : deux sociétés, chacune avec un bail et des lignes d'historique ; l'export de
     A ne contient que ses lignes, dans les deux fichiers (mutation M16).
   - **Textes recomptés** : `exports/global.rs` l. 172, « les 45 tables » → **47** ; texte visible de l'écran
     d'export, grep de la valeur `\b31\b` : clé `export-global-content-includes` des **quatre** catalogues et repli de
     `routes/(app)/export/+page.svelte` (l. 76), « 31 tables » → **« 33 tables »**, en citant les baux ; manuel
     `exports-de-souverainete.tex` (AC-15).

### Règles (`kesh-core`, zéro I/O)

7. Module `crates/kesh-core/src/leases/` : `LeaseDraft` (les champs de la fiche, sans compte ni contact résolus),
   `RentEntry { valid_from, rent_amount }`, `validate(&LeaseDraft) -> Result<(), LeaseRuleError>`,
   `rent_at(&[RentEntry], NaiveDate) -> Option<RentEntry>` (F3 ; ordre des lignes indifférent), `lease_state(start,
   end, today) -> LeaseState` (F12). `validate` refuse, avec une variante par règle :
   - libellé de l'objet vide ou blanc, ou > 255 caractères ; adresse > 500 ; échéance (`dueTerms`) > 255 ; termes >
     255 ; IPC > 64 ; banque > 255 ; remarque > 2000 ;
   - **fin avant l'entrée** (`EndBeforeStart`) ; **durée fixe sans fin** (`FixedTermWithoutEnd`) ;
   - historique vide (`RentsEmpty`), plus de 120 lignes (`RentsTooMany`), **la ligne la plus ancienne n'est pas datée de
     l'entrée, ou une ligne est datée avant l'entrée** (`FirstRentNotAtStart` ; jugé sur les dates, jamais sur la
     position dans la liste : `rent_at` est indifférent à l'ordre, alors que `rentIndex` suit la position), deux lignes à la même date (`RentDateDuplicate`), une ligne datée **après la fin**
     (`RentAfterEnd`) ;
   - loyer ≤ 0, > 1 000 000 000 ou à plus de deux décimales (`AmountInvalid`, avec la ligne) ;
   - préavis hors de 0 à 24 ; taux de référence hors de 0 à 20 ou à plus de deux décimales ; ces refus, comme ceux de
     longueur (champs texte), passent tous par la variante `FieldInvalid { field }` → `LEASE_FIELD_INVALID` ;
   - garantie décochée avec montant, banque ou date (`DepositInconsistent`) ; montant de garantie < 0, > 1 000 000 000 ou à
     plus de deux décimales (`LEASE_FIELD_INVALID`, `field: "depositAmount"`).
   Tests unitaires : un cas par refus, et pour `rent_at` : avant l'entrée (`None`), le jour de l'entrée, entre deux
   lignes, le jour d'une seconde ligne (cette ligne), après la dernière, lignes dans le désordre ; pour
   `lease_state` : la veille de l'entrée, le jour de l'entrée, le jour de la fin (en cours), le lendemain (terminé),
   sans fin.

### Serveur

8. **Dépôt** `crates/kesh-db/src/repositories/leases.rs`, entités `crates/kesh-db/src/entities/lease.rs` : `create`
   (fiche + lignes, une transaction, audit `lease.created`), `find_by_id` (scopé société), `list_by_company` (filtre
   `includeArchived`, recherche sur le nom du contact et l'objet (en `LIKE`, jointure sur `contacts`, **non** en `MATCH`
   comme l'article ; motif passé par `escape_like`, `kesh-db/src/util/search.rs`, et borné à 100 caractères
   par **la propre constante de `routes/leases.rs`** (`MAX_SEARCH_LEN`, avec un renvoi à celle de `routes/products.rs`
   l. 40, qui est privée et ne se partage pas ; refus `VALIDATION_ERROR`, comme l'article ; validation B2-P3, L2),
   tri par nom du locataire puis objet, pagination
   comme les articles ; lignes chargées en **une** requête pour la page, sans N+1), `update` (remplacement entier des
   lignes : suppression puis insertion dans la transaction, verrou optimiste, fiche active exigée, `version` + 1,
   no-op si rien ne change — `version` inchangée, aucun audit ; **les lignes se comparent triées par `validFrom`** :
   deux corps identiques aux lignes permutées ne montent pas la `version` et n'écrivent pas d'audit), `archive` et `reactivate` (verrou optimiste,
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
   - **Le compte du loyer, dans la transaction** de `create`, et de `update` (F14), **par la garde de l'article,
     telle quelle** (validation P4, H1 et M1 ; patron `guard_revenue_account_in_tx`, `products.rs` l. 147-166 et
     312-326). **Ordre des verrous, celui de l'article**, sans exception :
     1. `accounts::lock_company_currency_in_tx(tx, company_id, CompanyLock::Share)` — `companies` en partage ;
     2. le **compte en partage** : sa ligne relue `LOCK IN SHARE MODE` (`company_id`, `active`, `account_type`,
        `postable`), puis la fonction pure partagée `revenue_account_rejection` (AC-9) sur ces critères ; puis
        **`accounts::designation_refusal_in_tx(tx, company_id, &state, rent_account_id, true)`** (devise relue en
        partage, désignations de change par les recherches verrouillantes de `fx_designations_of_in_tx`). La fiche
        appelle `designation_refusal_in_tx` plutôt que `refuse_designation_in_tx` (son enveloppe, que l'article
        appelle) : c'est la même règle, mais elle rend la cause (`DesignationRefusal`), que le bail traduit en son
        propre code sans passer par un `DbError` ;
     3. **puis** la ligne de la fiche (`update` : lecture de la version, `FOR UPDATE`) ;
     4. **puis** `lease_rents` (suppression et insertion).
     Au `update`, comme l'article (`products.rs` l. 312-326, puis l. 360-366), le compte se lit sous verrou **avant**
     la ligne de la fiche, et son refus ne s'applique que si la valeur **change**, jugé après le contrôle de
     l'archivage, de la version et le no-op. Traductions : `ForeignCurrency` → `LEASE_ACCOUNT_INVALID`, `reason:
     "FOREIGN_CURRENCY"` ; `FxDifference(hit)` → `LEASE_ACCOUNT_INVALID`, `reason: "FX_DIFFERENCE_ACCOUNT"`, avec
     `designation` (`gain` | `loss` — `designation_refusal_in_tx` écarte déjà le compte de conversion, `transit` —)
     dans `details` ; champ `rentAccountId`. **Choix de la clé de message** : `match` sur `hit.holder`
     (`DesignationRefusal::FxDifference(hit)`, `accounts.rs` l. 3063-3069) ; `Some((id, number))` donne la clé
     `…-own` avec l'argument `number`, et `holderAccountId` et `holderNumber` dans `details` ; `None` donne la clé de
     la société ; c'est le patron de `errors.rs` l. 6234-6262 (validation B2-P1, L7).
     **Ajout par rapport à l'article** (validation B2-P1, L6) : l'article ne relit ni `active`, ni `account_type`, ni
     `postable` sous verrou (sa route les juge sans verrou, `validate_revenue_account`, `routes/products.rs`
     l. 339-376). « Telle quelle » vaut pour l'ordre des verrous et la règle de désignation, **non pour cette
     lecture** : le bail la fait sous `LOCK IN SHARE MODE`, dans une fonction nommée au patron de
     `currency_in_share_mode` (`accounts.rs` l. 3292), avant `designation_refusal_in_tx` ; une lecture simple
     rouvrirait la course sous REPEATABLE READ. **Un test**, dans cet ordre : une transaction A tient le compte en
     exclusif (archivage, ou création d'un sous-compte) ; le bail, lancé pendant ce temps, attend le verrou partagé,
     puis il est refusé après le commit de A. **Preuve d'attente** (validation B2-P3, L4) : le test vérifie, après un
     court délai et **avant** le commit de A, que la tâche du bail n'est pas terminée ; sans quoi un commit de A trop
     précoce ferait passer la mutation M21 à vide. Et **une mutation** (M21 : la lecture des critères perd son
     `LOCK IN SHARE MODE` ; une lecture simple ouvrirait l'instantané avant le commit de A et accepterait le compte),
     AC-17. Le contrôle de devise des pièces (`refuse_foreign_currency_accounts_in_tx`, sans verrou, sans
     désignation de change) **n'est pas employé**. Le doc-comment de la fonction du dépôt dit cet ordre de verrous, sur
     le patron de `guard_revenue_account_in_tx`. *Pourquoi l'ordre* : les gardes de F18, en face, tiennent
     `companies` (exclusif, `companies::update_currency_settings`) ou le compte (`FOR UPDATE`, création d'un
     sous-compte) avant de lire `leases` en partage ; prendre `companies` puis le compte avant la fiche ferme la course
     (un bail inséré sur un compte devenu regroupement entre le contrôle et l'écriture) et l'interblocage.
   - **Désignation d'un compte par un bail (F18)**, dans `crates/kesh-db/src/repositories/accounts.rs` et
     `crates/kesh-db/src/errors.rs` : variante `ParentDesignation::Lease { lease_id, object_label, tenant_name, active }`,
     cherchée par `refuse_designated_parent_in_tx` à côté de `first_product_designating_in_tx` (premier bail par
     identifiant, archivé compris, `WHERE rent_account_id = ?` par `idx_leases_rent_account` ; lecture verrouillante de
     `leases` **seule** (`id`, `object_label`, `contact_id`, `active`), **sans jointure** : une jointure verrouillerait aussi la
     ligne du contact (pas de clause `OF table`) ; le nom du locataire (`tenantName`) vient d'une **seconde lecture**
     de `contacts`) ; site « baux » dans `currency_use_site_in_tx` (variante `CurrencyUseSite::Lease(i64)`,
     `details` `{ site: "lease", leaseId }`) ; **troisième garde** : `check_fx_accounts_in_tx` (vers l. 2866) ajoute
     aux `revenue_ids` les comptes lus dans `leases` (`rent_account_id`, `LOCK IN SHARE MODE`, après les articles), de
     sorte que `fx_account_rejection` refuse un compte de loyer comme compte de gains ou de pertes de change
     (`FxAccountReason::RevenueAccount`). Une seule colonne à chercher : **aucun `OR`** dans ces requêtes. **Index forcé** (validation B2-P1, L5) : les
     trois lectures de F18 (`refuse_designated_parent_in_tx`, `currency_use_site_in_tx`, `check_fx_accounts_in_tx`)
     écrivent `FORCE INDEX (idx_leases_rent_account)`, comme les recherches de change voisines forcent leur index
     (`idx_accounts_fx_gain`) : le plan d'exécution ne dépend plus de l'optimiseur, et le verrou ne s'étend pas à
     toute la société ; la lecture de `check_fx_accounts_in_tx` s'écrit `WHERE company_id = ? AND rent_account_id IN
     (…) … LOCK IN SHARE MODE`.
     **Ordre des sites** (validation B2-P3, M2 ; lu au code de `accounts.rs`, `currency_use_site_in_tx` et
     `refuse_designated_parent_in_tx`) : pour la **devise**, réglages de facturation → compte bancaire → article →
     **bail** → règle de réconciliation ; pour le **parent**, réglages de facturation → article → **bail**. Le bail
     s'insère **juste après l'article** dans les deux fonctions (`first_lease_designating_in_tx`, patron de
     `first_product_designating_in_tx`) ; le premier site trouvé donne `details.site` ou le message, et l'ordre des
     verrous suit celui des lectures. Le doc-comment des deux fonctions dit cet ordre ; un test fige l'ordre de la
     devise (un compte désigné à la fois par un article et par un bail rend `product`).
     `crates/kesh-api/src/errors.rs` traduit :
     - `ACCOUNT_PARENT_DESIGNATED` avec `details.designation = "lease"` (et `leaseId`, `objectLabel`, `tenantName`,
       `active`),
       en deux messages sur le patron de ceux de l'article, **`error-account-parent-designated-lease`** (création du
       regroupement) et **`error-account-reactivate-parent-designated-lease`** (réactivation d'un enfant), noms alignés
       sur `error-account-parent-designated-product` et `error-account-reactivate-parent-designated-product`. Le bail
       s'y nomme par son objet **et le nom du locataire** (« le bail « Place de parc » de Jean Exemple »), et le
       premier message dit la marche **sous condition** (« si la fiche est archivée : la réactiver, changer son compte,
       l'archiver de nouveau ; sinon, changer son compte » ; une fiche archivée ne se modifie pas, F11 ; validation P4,
       L4 ; B2-P3, L1) ;
     - `ACCOUNT_CURRENCY_IN_USE` avec `details.site = "lease"` (message `error-account-currency-in-use`, dont
       l'énumération reçoit « bail » : fr-CH l. 1316 de `messages.ftl`, et les trois autres locales) ;
     - le refus de change `RevenueAccount` n'a pas de code neuf, mais son message `error-fx-account-revenue-account`
       (fr-CH l. 1296) dit « compte de produit par défaut des factures ou d'un article » : l'énumération reçoit
       « d'un bail », dans les quatre locales, et son repli reste égal au catalogue (G9) ; grep de la valeur
       `compte de produit par défaut des factures ou d` sur le dépôt entier.

     Clés dans les **quatre** catalogues, replis de `errors.rs` (vers l. 6198 pour `error-account-currency-in-use`)
     égaux au catalogue (garde G9). **Propagation** (AC-11, AC-15) : guide `docs/api-external.md` (AC-11), manuels
     `plan-comptable.tex` et `comptabilite-multi-devises.tex` (AC-15). **Doc-comments qui disent un inventaire clos**
     (validation P4, L3), à corriger dans le même patch, par le grep du symptôme sur les doc-comments
     (`article`, `product`, `Inventaire clos`) : `kesh-db/src/errors.rs` l. 52-54 (`RevenueAccount`), l. 290-296
     (`CurrencyUseSite`, « Inventaire clos »), l. 330-338 (`ParentDesignation`) ; `accounts.rs` :
     `fx_account_rejection` (l. 2738-2740), `check_fx_accounts_in_tx` (l. 2797-2801), `refuse_designated_parent_in_tx`
     (l. 3396-3413), `first_product_designating_in_tx` et `currency_use_site_in_tx` (l. 3587-3593) ;
     `kesh-api/src/errors.rs` l. 5651-5653 ; **le test `table_absente_admise_ne_vaut_que_pour_la_liste`
     (`backup.rs`), qui ne cite que `exchange_rates`, et le message de la garde
     `absences_admises_epic_37_sont_gardees` (« migration antérieure à l'Epic 37 »), dont la formulation ne vaut plus
     avec les baux** (validation B2-P3, L10) ; **et le frontend** (validation B2-P1, L3) :
     `frontend/src/lib/features/accounts/fx-accounts.ts` l. 67 (« réglages de facturation et des articles » reçoit
     « et des baux ») **et `frontend/src/lib/features/accounts/account-options.ts` l. 143 (« compte désigné par un
     compte bancaire ou par la facturation » : le bail s'y ajoute ; validation B2-P3, L10)** ; numéros relevés au T0, le fichier ayant pu bouger. **Un test par garde** :
     regroupement refusé (compte du loyer, fiche active, puis fiche archivée), devise refusée, réactivation d'un enfant
     dont le parent est désigné, **compte de loyer refusé comme compte de gains puis de pertes de change** ; et, du
     côté du bail, **un compte de gains de change, puis un compte de pertes de change propre à un compte en devise,
     refusés comme compte du loyer** (`LEASE_ACCOUNT_INVALID` / `FX_DIFFERENCE_ACCOUNT`, au `POST` puis au `PUT` qui
     change le compte) ; mutations M17, M18 et M19.
   - **Tests d'audit** : les quatre actions ; le snapshot porte la fiche **et** ses lignes ; aucune entrée pour un
     `PUT` sans changement ; une **clé d'API** crée, modifie, archive et réactive : chaque entrée porte
     `actor_type='api_key'` et la clé.
9. **Routes** `crates/kesh-api/src/routes/leases.rs`, enregistrées dans `lib.rs` : lectures sous les routes
   authentifiées, écritures sous `comptable_routes` avant son `route_layer`.
   - `GET /api/v1/leases?includeArchived=&search=&limit=&offset=` : chaque élément porte `id`, `contact` (`id`,
     `name`), `objectLabel`, `startDate`, `endDate`, `state` (`upcoming`, `current`, `ended`, `archived`),
     `currentRent` (`rent_at` au jour de Zurich, F12 : `null` avant l'entrée seulement), `rentAccountId`,
     **`vatRate`** (revue P1, LOW-1 : la 80-1b marque les baux dont le taux est désactivé), `createdAt` (F7), `active`,
     `version`.
   - `GET /api/v1/leases/{id}` : la fiche entière, `rents` triées par date croissante, **`state` et `currentRent`**
     comme l'élément de liste (validation B2-P3, L7 : l'écran de la 80-1b affiche l'état sur la fiche).
   - **Montant illisible** (validation B2-P3, L6) : les montants voyagent en chaînes (F15) et se lisent en
     `rust_decimal::Decimal` dans le corps de la requête. Les corps des requêtes de baux passent par
     `impl_validation_extractor!` (`crates/kesh-api/src/extractors.rs`) : **tout rejet du corps rend 400
     `VALIDATION_ERROR`, jamais le 422 natif d'Axum**. L'article, lui, prend `Json<…>` d'Axum
     (`routes/products.rs` l. 383 et 412) et rend donc le 422 natif (preuve : `bank_profiles_e2e.rs` l. 693-726) ;
     il n'a **aucune** traduction d'un prix illisible. Pour tout ce que la désérialisation rejette (« abc » dans
     `rentAmount`, `depositAmount` ou `referenceRate` : 400 `VALIDATION_ERROR` générique, sans `details`),
     la fiche de bail rend ce 400 ; `LEASE_AMOUNT_INVALID` (avec la ligne) et
     `LEASE_FIELD_INVALID` (`depositAmount`, `referenceRate`) ne portent que les montants **lisibles** hors bornes ou à
     plus de deux décimales. Test : un « abc » dans `rentAmount` rend 400 sans créer de fiche. **`LeaseDraft` porte
     `rents`** (la liste de `RentEntry`), que `validate` juge.
   - `POST /api/v1/leases` → 201 ; `PUT /api/v1/leases/{id}` (corps entier, `version`, `contactId` facultatif, F15)
     → 200 ; `PUT /api/v1/leases/{id}/archive` et `PUT /api/v1/leases/{id}/reactivate` (`{ version }`) → 200.
   - Montants en chaînes JSON (F15). Dates en `dates_recues::date` / `date_opt`, **y compris `rents[].validFrom`**,
     `default` sur chaque champ daté facultatif (garde `dates_recues_garde.rs`) ; « aujourd'hui » par l'horloge.
   - Contrôles serveur, après `kesh-core` (ce qui se contrôle au `PUT` : F14) : contact puis TVA dans la route, avant
     la transaction ; compte du loyer dans la transaction du dépôt (AC-8) :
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
     - **compte du loyer**, au `POST`, et au `PUT` s'il change : une **fonction pure partagée**
       `revenue_account_rejection(active, account_type, postable, is_default) -> Option<RevenueAccountRejection>`,
       extraite dans `kesh-db` à côté de `RevenueAccountRejection` et appelée **par l'échelle de `invoices.rs`** et par
       les baux (qui passent `is_default = false`, F5) — pas de fonction neuve ; puis **la règle de désignation de
       l'article** (`designation_refusal_in_tx(…, true)`, AC-8), sous l'ordre de verrous d'AC-8. Refus : 400
       `LEASE_ACCOUNT_INVALID`, `details: { field: "rentAccountId", reason }`, `reason` parmi **six** :
       `UNKNOWN_OR_CROSS_COMPANY`, `INACTIVE`, `NOT_REVENUE`, `NOT_POSTABLE`, `FOREIGN_CURRENCY`,
       `FX_DIFFERENCE_ACCOUNT` (avec `designation`, et `holderAccountId` et `holderNumber` pour un compte propre).
       **Messages** (validation B2-P1, L7 ; B2-P3, M1) : **une clé par raison**, `error-lease-account-invalid-<raison>`
       (raison en minuscules et tirets : `unknown-or-cross-company`, `inactive`, `not-revenue`, `not-postable`,
       `foreign-currency`, `fx-difference-account`), dans les **quatre** catalogues, replis de `errors.rs` égaux au
       catalogue (G9). **`fx-difference-account` a deux clés**, société et propre
       (`error-lease-account-invalid-fx-difference-account` et `error-lease-account-invalid-fx-difference-account-own`),
       choisies par un **`match` Rust sur `holder_number`** de `details` (absent : compte de la société ; présent :
       compte propre, qui nomme son titulaire par l'argument `number`), comme `errors.rs` l. 6243 pour l'article
       (`error-account-is-fx-difference-account` et `…-own`) ; **aucun sélecteur Fluent** : un sélecteur sur une
       variable absente ou sur une chaîne qui n'égale pas une clé de variante tombe sur la variante par défaut, et la
       garde G9, table fermée de replis d'une seule chaîne, ne compare pas un message à sélecteur. Le texte dit
       « compte de gains ou de pertes de change » ; `designation` (`gain` | `loss`) reste dans `details`, sans entrer
       au message. **Nombre de clés** (validation B2-P2, L4 ; B2-P3, M1) : **22** par locale, soit **15 clés
       simples** (les 15 codes `LEASE_*` autres que `LEASE_ACCOUNT_INVALID`) et **7 clés de raison** (six raisons, la
       septième clé étant la variante « propre » du compte de change) ; il n'existe **pas** de clé
       `error-lease-account-invalid` nue. Toutes entrent dans la table de G9. `FOREIGN_CURRENCY` ne porte **pas**
       `currency` dans `details` (`{ field, reason }` seulement). Les tests existants de
       la validation de facture et de l'article restent verts sans modification ;
     - **TVA**, au `POST`, et **à chaque `PUT`, même si le taux n'a pas changé** (F14, décision de Guy du 2026-12-06) : `vat::validate_vat_rate(pool, company_id, &rate) ->
       Result<bool, DbError>` (`routes/vat.rs`, l. 59 ; un seul taux, rend un booléen) ; `false` → 400
       **`LEASE_VAT_RATE_INVALID`**, `details: { field: "vatRate" }`. Aucune traduction d'un `AppError::Validation`.
   - **Une seule variante d'erreur** `AppError::Lease(…)` porte tous les codes `LEASE_*` (un bras dans `errors.rs`, une
     clé par code dans les quatre catalogues, un repli égal au catalogue, garde G9), plutôt qu'une variante par code
     (seize : les dix de `kesh-core` ci-dessous, et `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`,
     `LEASE_ACCOUNT_INVALID`, `LEASE_VAT_RATE_INVALID`, `LEASE_ARCHIVED`,
     `LEASE_NOT_ARCHIVED`).
   - **Noms JSON du corps (fixés ici, validation P3 de la 80-1b, M1)** : `#[serde(rename_all = "camelCase")]`
     (convention de `routes/products.rs`), donc : `contactId`, `objectLabel`, `objectAddress`, `startDate`,
     `fixedTerm`, `endDate`, `dueTerms`, `noticeMonths`, `terminationTerms`, `referenceRate`, `cpiAtSignature`,
     `lastAdjustmentDate`, `depositHeld`, `depositAmount`, `depositBank`, `depositDate`, `remark`, `rentAccountId`,
     `vatRate`, `rents` (éléments `validFrom` et `rentAmount`), `version`. Ils valent pour les requêtes, les réponses
     et `details.field` ; le guide de l'API (`docs/api-external.md`) les reprend tels quels, et un test d'API les fige.
   - Refus de `kesh-core` : 400, un code par règle (`LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END`,
     `LEASE_RENTS_EMPTY`, `LEASE_RENTS_TOO_MANY`, `LEASE_FIRST_RENT_NOT_AT_START`, `LEASE_RENT_DATE_DUPLICATE`,
     `LEASE_RENT_AFTER_END`, `LEASE_AMOUNT_INVALID`, `LEASE_DEPOSIT_INCONSISTENT`, `LEASE_FIELD_INVALID`), message
     traduit (quatre locales). **`details`, pour que l'écran place chaque refus près de son champ** :
     - refus d'un champ de la fiche : `{ field }` (nom JSON du champ, par exemple `endDate`, `dueTerms`,
       `noticeMonths`, `depositAmount`) ; **`LEASE_END_BEFORE_START` et `LEASE_FIXED_TERM_WITHOUT_END` : `field:
       "endDate"` ; `LEASE_DEPOSIT_INCONSISTENT` : `field: "depositHeld"`** (validation B2-P3, L5) ;
     - refus d'une ligne de l'historique (`LEASE_AMOUNT_INVALID`, `LEASE_RENT_DATE_DUPLICATE`, `LEASE_RENT_AFTER_END`,
       `LEASE_FIRST_RENT_NOT_AT_START`) : `{ field: "rentAmount" | "validFrom", rentIndex, validFrom }`, `rentIndex` étant la position de la ligne **dans la liste envoyée** (deux lignes à la même date ne
       se distinguent pas par leur date) ; `LEASE_RENTS_EMPTY` et `LEASE_RENTS_TOO_MANY` : `{ field: "rents" }`.
   - **Ordre des contrôles d'un `PUT`** : la route lit d'abord la fiche par `find_by_id` **hors transaction**, en tête
     (patron `update_product` ; elle fournit aussi la valeur « en base » du taux et du compte pour F14) ; la
     transaction rejuge l'archivage et la `version`. Puis fiche archivée (409 `LEASE_ARCHIVED`), puis `version`
     périmée (409 du verrou optimiste), puis règles de `kesh-core` (400), puis contact (`contactId`, F15), TVA et compte du loyer (F14 ; lu
     sous verrou avant la fiche, mais son refus jugé en dernier, AC-8). Une `version`
     périmée rend 409 **même quand le corps est identique** : sur l'article, `routes/products.rs` (garde
     `before.version != req.version`) et `repositories/products.rs` (contrôle de version avant `is_no_op_change`)
     jugent la version avant le court-circuit « inchangé » ; la fiche de bail fait de même.
   - `PUT` : `contactId` présent et différent du locataire → le locataire change, contrôlé comme au `POST` (F1) ; fiche archivée →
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
    Elles se recomptent de nouveau après la fusion des autres epics. **Grep des valeurs** (validation B2-P3, L9) :
    `\b167\b|\b159\b|\b135\b|\b171\b` sur `audit_route_registry.rs` — les nombres vivent aussi dans le doc-comment
    (l. 47) et dans le texte du message d'assertion (l. 1213, « 167 routes (+ 1 … »), que « toutes les assertions »
    ne couvre pas ; chaque site traité. **Le manuel dit ce compte** :
    `administration/securite.tex` l. 106 (« 159 des 167 routes … 159 + 4 + 4 = 167 ») passe à « 163 des 171 » et
    « 163 + 4 + 4 = 171 » ; le test `le_manuel_dit_le_compte_du_registre` (`crates/kesh-api/tests/audit_route_registry.rs`,
    vers l. 1331) l'exige égal au registre.
11. **`docs/api-external.md`** : les six routes, les champs, les codes d'erreur et leurs `details`, ce qui se
    contrôle au `PUT` (F14), la clé en lecture seule ; ajout sans rupture (release `b` du fait de la migration
    seulement). C'est la description des règles tant que l'écran et son chapitre n'existent pas (80-1b). Le refus
    `LEASE_ACCOUNT_INVALID` y porte ses **six** raisons, dont `FX_DIFFERENCE_ACCOUNT` (avec `designation`). **Sites
    de F18 et de la garde symétrique** :
    - l. 1435, 1575, 1628 et 1783 (les listes des désignations qui retiennent un parent) : « ou comme compte de produit
      par défaut d'un article » reçoit « ou par un bail » ; `designation` vaut aussi `lease`, avec `leaseId`,
      `objectLabel`, `tenantName` et `active` ;
    - l. 1829 (`ACCOUNT_CURRENCY_IN_USE`) : `details.site` reçoit `lease`, avec `leaseId` ;
    - **l. 1431** (même refus, `PUT /accounts/{id}`, validation B2-P3, M2) : la liste de `details.site` (`role`,
      `invoiceSettings`, `bankAccount`, `product`, `reconciliationRule`, « le premier site trouvé, dans cet ordre »)
      reçoit `lease` **entre `product` et `reconciliationRule`** (voir « Ordre des sites » à AC-8) ;
    - **l. 1435** (ordre des refus du parent : `ACCOUNT_PARENT_DESIGNATED`) : le bail est cherché **après** les
      réglages de facturation et l'article ; le premier trouvé donne le message ;
    - l. 1437 (`FX_ACCOUNT_INVALID`, `details.reason` `revenueAccount`) : « ou de produit par défaut des réglages de
      facturation ou d'un article » reçoit « ou d'un bail » ;
    - **l. 1433 et 1831** (`ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` : un compte de change désigné ne reçoit pas « la
      désignation de compte de produit par défaut ») : ils disent aussi qu'il **ne devient pas compte du loyer d'un
      bail**, refus rendu par la route des baux en **`LEASE_ACCOUNT_INVALID`** / `FX_DIFFERENCE_ACCOUNT`, et non en
      `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` ;
    - **statut du corps illisible** : les requêtes de baux rendent 400 `VALIDATION_ERROR` (`impl_validation_extractor!`,
      AC-9), là où la route de l'article rend le 422 natif d'Axum ; le guide le dit au passage des baux ;
    - **l. 1432** (« un compte en devise ne sert pas là où Kesh comptabilise en CHF … compte de produit d'un article →
      `400 ACCOUNT_IN_FOREIGN_CURRENCY` ») : il nomme le bail **avec son code propre** — « compte du loyer d'un bail →
      `400 LEASE_ACCOUNT_INVALID` / `FOREIGN_CURRENCY` » —, et **ne reçoit pas** « ou d'un bail →
      `ACCOUNT_IN_FOREIGN_CURRENCY` » (validation P4, L2).
    **Export et sauvegarde** (validation B2-P1, M1 et M2 ; une ligne par précédent du guide : l. 311, 1445-1449 et
    1523) :
    - les deux fichiers neufs de `GET /exports/global.zip`, `leases.csv` et `lease_rents.csv`, avec leurs colonnes ;
    - **l. 1449** (paragraphe daté « depuis la v0.20.0, #1245 », **justifié sans réécriture** au Change Log : il dit
      vrai de sa release) ; l'échelle des nombres des baux s'écrit dans le **passage neuf** du guide sur `leases.csv` et
      `lease_rents.csv` : deux décimales pour les loyers et la garantie (`DECIMAL(19,2)`), et pour le taux de
      référence (`DECIMAL(4,2)`) ; grep `quatre décimales` sur `docs/api-external.md` ;
    - une sauvegarde de la 0.24.x **s'importe**, les baux restant vides ;
    - une sauvegarde qui porte les baux est **refusée par la 0.24.x** en **400 `INVALID_BACKUP_STRUCTURE`**, message
      générique ; le motif n'est écrit qu'au journal du serveur ; ce n'est pas `409 IMPORT_VERSION_INCOMPATIBLE`
      (l. 311) : `kesh_version_min_required` ne bouge pas. Aucun texte de message n'est cité au guide.
    Grep de contrôle : `d'un article` sur `docs/api-external.md`, chaque site au Change Log. Le texte neuf de ce
    fichier passe la garde **G25** (jamais le mot « projet » : « compte analytique »).

### Écran — sorti en 80-1b

12. **L'écran est la 80-1b** (`80-1b-fiche-de-bail-ecran.md`, AC-1) : liste, fiche, entrée de menu « Factures récurrentes », titre d'onglet,
    refus placés près de leur champ, recette visuelle et E2E `leases.spec.ts`. Rien de la 80-1a n'en dépend.
13. **i18n de la 80-1a** : les clés des **codes d'erreur** (**22 clés `LEASE_*` par locale (AC-9), plus les deux clés de F18 et les énumérations de
    `error-account-currency-in-use` et `error-fx-account-revenue-account`**) et de
    l'**audit** dans les quatre catalogues (`kesh-i18n/locales/*/messages.ftl`), un repli par clé égal au catalogue
    (G9, toutes les clés en table) ; le texte de l'export
    (« 33 tables », AC-6). `sitesTotal` de `i18n-keys.test.ts` recompté si ces clés y entrent ; `npm run
    lint-i18n-ownership` vert (T5). Les clés `leases-…` de l'écran sont la 80-1b (AC-2).

### Manuel

14. **Le chapitre neuf « Factures récurrentes » (section « Baux et loyers ») est la 80-1b** (AC-3), avec la liste de chaque règle visible de cette fiche.
    La **part de F18 dans les chapitres existants** reste ici, à AC-15 (validation P4, M2 : les refus partent avec la
    80-1a, et toute règle visible s'écrit au manuel dans la même story).
15. **Corrections voisines, F18 aux chapitres existants et manuel d'administration** (faites en T5) :
    - **F18 aux chapitres existants** (validation P4, M2 ; L2) :
      - `plan-comptable.tex` : l. 32 (champ du compte parent : « compte de produit d'un **article** » reçoit « ou
        compte du loyer d'un bail ») ; l. 68-69 et 149-151 ; l. 107 (conseil sur le compte miroir : « un article ou
        une règle de rapprochement » reçoit « un bail », trouvé à la lecture, aucun grep ne le trouve) ; l. 234-241
        (paragraphe « Un compte désigné par la facturation » : le bail s'y ajoute, avec la marche, **sous
        condition** : bail archivé — **réactiver la fiche, changer son compte, l'archiver de nouveau**, une fiche
        archivée ne se modifiant pas ; bail actif — changer son compte, L4, B2-P3 L1 ; le message nomme l'objet et le
        locataire) ; l. 247 (réactivation d'un sous-compte dont le
        parent est compte du loyer d'un bail) ;
      - `comptabilite-multi-devises.tex` (`docs/manual/fr/chapitres/utilisateur/`) : **la liste « Les comptes qui ne
        prennent pas de devise » (l. 70-76) énumère les sites dans l'ordre du code** : un item « le compte du loyer
        d'un \\textbf{bail}, même archivé » s'ajoute **après l'item de l'article** et avant la règle d'affectation
        (validation B2-P3, M2) ; l. 29 (gains et pertes de change : « pas un compte de chiffre d'affaires
        … ou d'un article » reçoit « ou le compte du loyer d'un bail ») ; l. 43 (compte désigné protégé : il ne peut
        pas non plus **devenir compte du loyer d'un bail** — refus `LEASE_ACCOUNT_INVALID`, raison
        `FX_DIFFERENCE_ACCOUNT`, que rend la fiche de bail, et non `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` : la phrase
        nomme les deux refus, chacun à son geste ; en LaTeX, avec les `\allowbreak` du fichier) ; l. 78 de la liste de la v0.24.1 (comptes en devise qui ne peuvent pas être désignés : le
        compte du loyer d'un bail s'y nomme **avec son propre refus**, `400 LEASE_ACCOUNT_INVALID`, raison
        `FOREIGN_CURRENCY`, et reste **hors** de la parenthèse `ACCOUNT_IN_FOREIGN_CURRENCY`) ;
      - **grep du symptôme** `compte de produit d'un article`, `d'un article` et `d'un \\textbf{article}` sur les
        `.tex` de `docs/manual/`, **et** `compte de produit d'un article` sur le PDF aplati, apostrophe typographique
        ramenée à la droite (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"` ; la forme
        `\\textbf{article}` n'a pas de sens sur un PDF) : tous sites traités ou justifiés au Change Log (L1) ; **à
        justifier sans réécriture** (validation B2-P1, L2) : `mise-a-jour-de-kesh.tex` l. 205 (section 0.22.0, « Le
        plan comptable » : « compte de produit d'un article », énoncé daté) ; les sites sur deux lignes
        (`plan-comptable.tex` l. 68-69) échappent au grep `.tex` et se retrouvent au grep du PDF ;
      - `premier-demarrage.tex` l. 516 (tableau des rôles, ligne Consultation : « écritures, factures, contacts,
        produits, rapports ») reçoit « baux » (facultatif, L9 : la liste n'est pas annoncée fermée pour les lectures) ;
      - le chapitre neuf « Factures récurrentes » (80-1b, section « Baux et loyers ») ne reprendra qu'une phrase de renvoi.
    - `facturation.tex` l. 895 (« le niveau 3, ferme, est la mise en demeure » → le niveau 3 est le plus ferme ; le
      renvoi au chapitre des baux pour un loyer s'écrit avec ce chapitre, dans la 80-1b) et l. 933 (« Envoyez la mise
      en demeure » → « Envoyez le dernier rappel ») ;
    - glossaire `annexes.tex` : **l. 48**, l'entrée « Mise en demeure » se réécrit (le dernier niveau de rappel de
      Kesh n'est pas l'avis de l'art. 257d CO ; la phrase « Dans Kesh, c'est le niveau 3 par défaut » disparaît) ; l. 59,
      l'entrée « Rappel » ;
    - **greper** `mise en demeure` (et `mettons en demeure`) sur `docs/manual/` (`.tex`, et PDF aplatis avec
      `sed "s/’/'/g"`), sur l'i18n
      des quatre locales **et sur les `.rs` et les `.sql`** du dépôt, **puis sur le frontend, `website/`,
      `README.md` et `docs/*.md`** (validation B2-P1, L4 : ces greps sont vides à `0905f0318`) ; chaque site traité ou
      justifié au Change Log. Les deux seuls commentaires Rust connus, `email_template_defaults.rs` l. 68 et
      `company_dunning_settings.rs` l. 235, se **nomment** et se justifient au Change Log (non modifiés, Dev Notes) ;
      Le site connu du code, le modèle d'e-mail par défaut du niveau 3 (`email_template_defaults.rs`), **n'est pas
      modifié dans cette story** (Dev Notes) : il se justifie au Change Log par l'issue à ouvrir ;
    - `exports-de-souverainete.tex` : l. 33, « Les trente et une tables » → « trente-trois » ; l. 45-46,
      `leases.csv`, `lease_rents.csv` ; **l. 57-59** (échelle des nombres : « quatre décimales pour les… ») reçoit
      « deux pour … les loyers, la garantie et le taux de référence des baux » (validation B2-P1, M1 ; B2-P2, L2) ;
      **une phrase neuve** (validation B2-P2, L10) : une cellule de texte qui commence par `=`, `+`, `-` ou `@` sort
      précédée d'une apostrophe, pour qu'un tableur ne l'exécute pas (une remarque « -5 % négocié » sort donc
      altérée), **et que les retours à la ligne et les tabulations d'une cellule deviennent des espaces**
      (`csv_sanitize`, `kesh-core/src/csv.rs` : une remarque ou une adresse sur plusieurs lignes sort sur une seule ;
      validation B2-P3, L3) ; grep `quatre décimales` sur les `.tex`
      de `docs/manual/` **et** sur le PDF aplati : `mise-a-jour-de-kesh.tex` l. 203 (section 0.20.0, énoncé daté,
      vrai de sa release) **à justifier sans réécriture** au Change Log ;
    - `sauvegarde-et-restauration.tex`, paragraphe **« Compatibilité »** (l. 799) : les deux directions, dans la
      forme des releases précédentes — une sauvegarde de la 0.24.x **s'importe** dans la release qui porte cette
      migration, les baux restant vides ; une sauvegarde de cette release est **refusée** par la 0.24.x et les
      versions antérieures (tables inconnues), en **400 `INVALID_BACKUP_STRUCTURE`**, message générique « Fichier de
      sauvegarde invalide ou corrompu » ; le motif du journal du serveur (« table … présente dans le manifeste mais
      hors inventaire applicatif ») se donne **à côté** de l'autre sens, « absente du manifeste » (validation B2-P2,
      M1) ;
    - **la règle générale « mêmes tables », fausse depuis la 0.19.0** (absences admises) : elle se réécrit en T5 —
      « une sauvegarde se réimporte dans une version qui porte **au moins les tables de la sauvegarde** ; une
      sauvegarde antérieure à laquelle manquent les tables ajoutées depuis la 0.19.0 s'importe, ces tables restant
      vides ; l'inverse est refusé ». Greper `mêmes tables` sur `docs/manual/fr/chapitres/administration/` **et sur
      le PDF aplati** (`pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`), chaque site au
      Change Log.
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
      tout ce qui a été saisi depuis étant perdu ; et un paragraphe **« Pour les intégrations »** (validation P4, L5) :
      six routes neuves sous `/api/v1/leases` et leurs codes `LEASE_*` arrivent ; la valeur `lease` s'ajoute aux
      listes de `details.designation` (`ACCOUNT_PARENT_DESIGNATED`, avec `leaseId`, `objectLabel`, `tenantName`, `active`) et
      de `details.site` (`ACCOUNT_CURRENCY_IN_USE`, avec `leaseId`) ; un client qui traite ces listes comme closes
      doit accepter la valeur neuve ; renvoi au guide de l'API.
    Manuel en **FR seul** ; DE, IT, EN plus tard (règle des manuels). Les PDF ne se commitent pas dans la branche.

### Tests rouges d'abord, et mutations

16. **Tests rouges du serveur (T1)**, écrits et commités avant le code (un commit « test rouge ») ; ceux de l'écran
    (`lease-helpers.ts`, E2E `leases.spec.ts`) sont la 80-1b (AC-4) :
    - les tests de `kesh-core` (AC-7), dont l'échéance (`dueTerms`) de plus de 255 caractères ;
    - un test d'intégration du dépôt : création, lecture, remplacement de l'historique, no-op, archivage,
      réactivation, archivage d'une fiche archivée et réactivation d'une fiche active (409), verrou optimiste, scoping
      société, et les tests d'audit d'AC-8 (clé d'API comprise) ;
    - un test d'API par refus de l'AC-9, avec ses `details` : `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`,
      `LEASE_ACCOUNT_INVALID` × **six raisons** (dont `FOREIGN_CURRENCY` et `FX_DIFFERENCE_ACCOUNT`) sur le champ
      `rentAccountId`, `LEASE_VAT_RATE_INVALID`, le changement de locataire au `PUT` (contrôlé s'il change), `LEASE_ARCHIVED`, `LEASE_NOT_ARCHIVED`, un
      refus par ligne avec son `rentIndex`, 404 d'une autre société, 403 pour Consultation, 403 `API_KEY_READ_ONLY`
      pour une clé en lecture seule ;
    - **F14** : une fiche dont le contact, puis le compte du loyer, est archivé après la création : le `PUT` qui n'y
      touche pas réussit ; le `PUT` qui remplace ce compte par un compte archivé est refusé ; **le taux de TVA
      désactivé après la création est refusé au `PUT`, même renvoyé inchangé** (`400`, décision de Guy du 2026-12-06) :
      un test le fige, et le `PUT` qui choisit un taux actif réussit ;
    - la liste porte `rentAccountId`, `vatRate`, `createdAt`, et le loyer en vigueur d'un bail terminé ;
    - **les noms JSON** (AC-9, validation P4 de la 80-1b, L6) : un test d'API fige les noms du corps, des réponses et de
      `details.field` pour chacun des dix codes de `kesh-core` (`endDate`, `depositHeld`, les noms de
      `LEASE_FIELD_INVALID`, etc.) ;
    - la facture : ses messages de contact figés avant l'extraction de la garde (AC-9) ;
    - **F18** : un test par garde (regroupement du compte du loyer d'une fiche active, puis d'une fiche archivée ; mise
      en devise ; réactivation d'un enfant dont le parent est désigné ; compte de loyer refusé comme compte de gains,
      puis de pertes de change, `RevenueAccount`) ; les `details` `designation: "lease"` (avec `tenantName` et `active`) : le message dit la marche sous condition (une seule clé) ; `active` est dans `details` ; et
      `site: "lease"` ;
    - **la garde symétrique** (AC-8, validation P4, H1) : un compte de gains de change de la société, puis un compte
      de pertes de change propre à un compte en devise, refusés comme compte du loyer (`LEASE_ACCOUNT_INVALID` /
      `FX_DIFFERENCE_ACCOUNT`, au `POST`, puis au `PUT` qui change le compte) ; le même compte **inchangé** au `PUT`
      n'est pas recontrôlé (F14) ;
    - **l'export** (AC-6, validation B2-P1, H1 ; B2-P2, L3) : un test sur `leases.csv` seulement (`lease_rents.csv`
      n'a aucune cellule de texte) : un `object_label` à `=1+1` sort neutralisé ;
    - **le verrou des critères du compte du loyer** (AC-8, validation B2-P1, L6 ; B2-P2, L5) : la transaction A tient
      le compte en exclusif, le bail attend puis est refusé après le commit de A ;
    - l'import (AC-4), l'export et l'isolation des sociétés (AC-6), la remise à zéro (`EMPTY_BEFORE_RESET`).
17. **Mutations** à jouer, chacune rougissant au moins un test nommé au Change Log (copie, mutation, `touch`,
    test, restauration, `touch` : voir la mémoire « mutation restaurée, binaire périmé ») :
    - M1 `rent_at` prend `<` au lieu de `<=` (le jour d'une ligne rend la précédente) ;
    - M2 `rent_at` prend la plus ancienne ligne au lieu de la plus récente ;
    - M3 `validate` accepte une fin égale à la veille de l'entrée ;
    - M4 suppression de la règle `FirstRentNotAtStart` ;
    - M5 suppression de la règle `RentAfterEnd` ;
    - M6 suppression du critère « imputable » sur le compte du loyer ;
    - M7 suppression du critère « produit » sur le compte du loyer ;
    - M8 contact archivé accepté ;
    - M9 `update` ajoute les lignes sans supprimer les anciennes ;
    - M10 la liste lit le loyer à la date d'entrée au lieu du jour ;
    - M11 scoping : `find_by_id` sans `company_id` ;
    - M12 `leases` retirée des absences admises (l'import de la v0.24.1 doit rougir) ;
    - M13 `leases` retirée de `TABLES_EXPORTEES` ;
    - M14 `lease_state` rend « terminé » le jour de la fin ;
    - M15 : **sortie en 80-1b** (mutation de l'écran ; le numéro est gardé) ;
    - M16 l'export de `lease_rents` fait sa jointure sur `leases` sans filtre société ;
    - M17 la recherche des baux est retirée de `refuse_designated_parent_in_tx` (le regroupement d'un compte de bail
      doit rougir), puis du site « baux » de `currency_use_site_in_tx` (la mise en devise doit rougir) : un test chacun.
    - M18 la lecture des `leases` est retirée de `check_fx_accounts_in_tx` (un compte de loyer doit cesser d'être
      refusé comme compte de gains ou de pertes de change : le test de la troisième garde doit rougir).
    - M19 la garde symétrique est retirée du compte du loyer : `designation_refusal_in_tx` appelée avec
      `default_revenue = false` (ou son résultat `FxDifference` ignoré) — le test « compte de gains de change refusé
      comme compte du loyer » (AC-16) doit rougir.
    - M20 `txt()` est retiré de `object_label` dans `leases.csv` : le test de neutralisation du sérialiseur doit
      rougir (validation B2-P1, H1 ; B2-P2, L3).
    - M21 la lecture des critères du compte du loyer perd son `LOCK IN SHARE MODE` : le test du verrou doit rougir
      (validation B2-P1, L6).

### Recette visuelle

18. **Sortie en 80-1b** (AC-6 de la 80-1b) : la 80-1a n'ajoute ni ne modifie aucun contrôle visible. Le seul texte
    visible qu'elle touche, « 31 tables » → « 33 tables » de l'écran d'export, est un texte, non un contrôle ; il se
    vérifie par le grep d'AC-6.

## Tâches

- [x] **T0** — reprise : `git fetch`, horodatage de la migration contre `main` et toutes les branches `origin/epic/*`, **`origin/story/*` et `origin/release/*`** (la story
  `origin/story/89-1-lot-transmis-annulation` porte `20261205000001_payment_batch_pain001_download.sql` ; `20261207000001`
  reste postérieur) (résultat au Change Log) ; les **gardes de l'extraction du contact** (AC-9) :
  `services_motif.rs` (`ac12_iii…`, `ac10_vi…`) et le doc-comment de `services/mod.rs`, nommés au Change Log ;
  fixtures appelant `Acteur::utilisateur(` (AC-8) ; numéros de ligne des doc-comments d'AC-8 (L3) et des sites
  d'AC-11 et d'AC-15 relevés de nouveau ; inventaire P6
  (AC-3) ; inventaire des tests et des textes qui listent ou comptent les tables, avec **deux sondes** :
  `grep -rln '"exchange_rates"' crates` et `grep -rln '"products"' crates` (la première ne montre pas qu'il faut
  ajouter les baux à `EMPTY_BEFORE_RESET`), plus les sites connus d'AC-4, d'AC-6 et d'AC-10 (`EMPTY_BEFORE_RESET`,
  `data_count`, le test de colonnes de `csv_tables.rs` (`COLONNES_HORS_EXPORT`, AC-6, L8), « 45 tables », « 31 tables » des quatre catalogues et du repli Svelte, les deux totaux du registre
  d'audit, `audit_acteur_garde`, `dates_recues_garde`, `arrondi_centime_garde`) ; **grep de `\b159\b` et de `\b167\b`
  sur les `.tex` de `docs/manual/` et sur le PDF aplati** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed
  "s/’/'/g"` ; `securite.tex` l. 106 en porte deux : AC-10, AC-15).
- [x] **T1** — tests rouges du serveur (AC-16), commit ; ils se posent sur des signatures provisoires
  (`todo!()`) ou en `#[ignore]` levé à T4/T5. *Annotation (revue P1, LOW-2) : rouge prouvé pour `kesh-core` seulement ;
  pour le dépôt et les routes, les tests ont été écrits avec le code, leur capacité à rougir étant établie par les
  mutations (Dev Agent Record).*
- [x] **T2** — `kesh-core` : module `leases` (AC-7).
- [x] **T3** — migration, P5, P6, squash, sauvegarde, import, absences admises, remise à zéro (AC-1 à AC-5), commit ;
  gate ciblé sur les binaires `kesh-db` touchés (le gate complet reste obligatoire à T5). *Annotation (revue P6,
  P6-2) : `t3-cible.log` est rouge et interrompu (`180/573 tests run: 179 passed, 1 failed`, `393/573 tests were not
  run due to test failure`, échec de `repositories::accounts::tests::create_rejects_taken_singleton_role_and_names_the_holder`) ;
  `kesh-db` entier a été couvert ensuite par `cible-4.log`, rouge sur un inventaire (`account_columns_inventory`),
  vert à `cible-5.log`.*
- [x] **T4** — entités, dépôt (AC-8) avec la garde du compte du loyer reprise de l'article et son ordre de verrous,
  fonction pure `revenue_account_rejection` et son appel par `invoices.rs`, gardes de désignation d'un compte (F18 :
  `ParentDesignation::Lease`, site « baux » de `currency_use_site_in_tx`, lecture des baux par
  `check_fx_accounts_in_tx`, par `idx_leases_rent_account`, sans `OR`), doc-comments d'inventaire (L3), commit.
- [x] **T5a** — routes, `AppError::Lease`, clés d'erreur et d'audit des quatre catalogues, audit, extraction de la
  garde du contact, export et ses textes, `api-external.md`, **F18 aux chapitres existants, manuel d'administration
  et corrections voisines** (AC-6, AC-9 à AC-11, AC-13, AC-15), mutations du serveur (M1 à M14, M16 à M21), commit.
- [x] **T5b** — **Les gates de clôture** (validation P4, M3 ; CLAUDE.md § Test Locally First), **base remise à zéro au
  préalable** (§ Base de gate) : gate complet du backend ; frontend (`npm run check`, `npm run
  lint-i18n-ownership`, `npm run test:unit`, `npm run build` — T5 touche les quatre catalogues et
  `routes/(app)/export/+page.svelte`) ; **E2E complet** sous `LANG=fr_CH.UTF-8`, échecs jugés fichier par fichier
  contre `docs/testing.md` § *Les échecs attendus*. Dev Agent Record ; push. La tête de T5 est la fin de la story.
  *Annotation (revue P6, P6-1) : T5a (code, mutations, commit) est faite ; **T5b, le gate complet, les gates du
  frontend et l'E2E complet, reste à jouer sur la tête finale par l'orchestrateur** avant `done` (`gate-distant.log` :
  code 255, aucun journal de frontend ni d'E2E).*
- **T6 à T9 : sorties en 80-1b** (écran, chapitre, mutation M15, recette visuelle ; voir
  `80-1b-fiche-de-bail-ecran.md`). Leurs gates (ancienne T9) sont joués en T5 pour la 80-1a.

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
- **Coupe** (accordée par Guy le 2026-12-05) : la 80-1a s'arrête à la tête de T5 (gates verts, poussée) ; la 80-1b
  reprend l'écran, le chapitre, la mutation M15 et la recette visuelle, avec les tests rouges de l'écran. Rien de T1
  à T5 ne dépend de l'écran.
- **Angle mort assumé** (validation B2-P2) : les lectures de bail de `check_fx_accounts_in_tx` posent des verrous de
  gap sur `idx_leases_rent_account` ; un `INSERT` de bail dans le même gap attend, et un interblocage éventuel rendrait
  un 500 sans rejeu (routes `SansEcritureAuJournal`) ; aucun cycle au code, cas rare qui ne fausse ni les comptes ni
  les données : non codé.
- **Angle mort assumé** (revue de code P1, LOW-8) : `read_in_tx(…, for_update = true)` joint `contacts` et pose donc
  aussi un verrou exclusif sur la ligne du contact pendant `update`, l'archivage et la réactivation ; aucun cycle
  trouvé au code, cas rare qui ne fausse ni les comptes ni les données : non codé.
- **À l'intégration avec la 89-1** (revue de code P1, LOW-10) : si sa migration `20261205000001` entre dans `main`
  avant l'Epic 80, recompter « 101 migrations » dans `docs/manual/fr/administration/mise-a-jour-de-kesh.tex` (section
  « Passer à la 0.26.0 »), `docs/migrations-idempotence-audit.md`, `crates/kesh-db/tests/migrations_upgrade_path.rs`
  (`total == 101`, `total - 67`) et l'en-tête du squash.
- **Garde du compte du loyer** : celle de l'article, telle quelle (AC-8). Ne pas écrire une sixième garde de compte,
  ni reprendre `refuse_foreign_currency_accounts_in_tx`.
- **Modèle d'e-mail du niveau 3** (`email_template_defaults.rs`, « Nous vous mettons en demeure… ») : son texte
  **n'est pas dans cette story**. **Issue à ouvrir par l'orchestrateur, décision de Guy.** Les modèles des sociétés
  existantes sont déjà copiés en base : ce n'est pas un correctif de migration. Le chapitre des baux dit seulement que
  ce modèle emploie le mot sans avoir l'effet de l'art. 257d CO (80-1b).
- **Pour la 80-2a** (ne pas coder ici) : la fiche fournit `rent_at`, le compte du loyer, le taux, l'objet ; la 80-2a
  émet **une seule** facture par bail et par mois, celle du loyer (B3), et ajoute à `invoices` le lien (bail,
  période) et sa contrainte unique. L'échéance notée sur la fiche (`due_terms`) n'est pas lue par le lot (F10). Les colonnes ajoutées à `invoices` doivent être
  **nullables ou à défaut**, sinon une sauvegarde de la 0.24.x ne s'importe plus, et entrer aux absences admises.
  L'ordre `invoices` avant `leases` de `TABLES_TO_TRUNCATE` est le bon pour la restauration (parents insérés
  d'abord). Le lot prend la valeur au 1er du mois (une ligne datée un 15 vaut le mois suivant).
- **Pour la 80-2a** (suite) : sa migration **s'ajoute** à la section « Passer à la 0.26.0 » du manuel
  d'administration (deux migrations, total recompté), au paragraphe « Compatibilité » et aux notes de version ; elle
  signale, dans le compte rendu bail par bail, un locataire sans adresse complète (F17).
- **Pour la 80-2b** : le PDF du lot ne se produit pas pour un bail dont le locataire n'a pas d'adresse complète (le
  PDF de sa facture ne se produit pas, F17) ; le compte rendu du lot le dit.
- **Angles morts assumés** (revue de code P2, cas rares sans effet sur les comptes, aucun code) :
  - **LOW-4** : le contrôle du locataire et du taux de TVA se fait à la route, hors de la transaction du dépôt. Un
    contact archivé ou un taux désactivé dans la fenêtre entre le contrôle et l'écriture laisse passer une fiche ; la
    80-2a revalide au lot (F11, F14).
  - **LOW-5** : le `PUT` prend les verrous de la société et du compte du loyer (verrous partagés sur la ligne
    `companies` et sur celle du compte) même quand le compte ne change pas (l'ordre des verrous
    impose de lire le compte avant la fiche ; la valeur « changé » n'est connue qu'après). Au pire, une attente derrière
    un geste exclusif sur le compte ; aucun effet sur les données.
  - **LOW-6** : `LEASE_FIELD_INVALID` n'a qu'un message pour tous les champs ; `details.field` distingue le champ, et
    l'écran de la 80-1b place le refus près de lui (à revoir à l'écran si le message générique gêne).

## Notes de version

- ⚠️ **Migration** : deux tables neuves (`leases`, `lease_rents`), non breaking. Sauvegarde complète d'avant la mise à
  jour obligatoire (base, `.keshbackup`, dossier des documents). Une sauvegarde d'une version antérieure reste
  importable (sans baux) ; une sauvegarde de cette version est refusée par les versions antérieures, et le retour en
  arrière passe par la sauvegarde d'avant la mise à jour.
- **Nouveau : la fiche de bail** (côté serveur ; l'écran est la 80-1b, dans la même release). Pour chaque locataire
  et chaque objet loué : le loyer avec son historique daté, le compte du loyer, la TVA, la durée, l'échéance, le
  préavis, la garantie (pour information) et une remarque. Les acomptes de charges se facturent à part. Le compte du
  loyer d'un bail ne devient ni compte de regroupement, ni compte en devise, ni compte de gains ou de pertes de
  change ; un compte de change ne devient pas compte du loyer.
- **API** : six routes neuves sous `/api/v1/leases` (ajout) ; la valeur `lease` s'ajoute à `details.designation`
  (`ACCOUNT_PARENT_DESIGNATED`) et à `details.site` (`ACCOUNT_CURRENCY_IN_USE`). **Export** : `leases.csv`,
  `lease_rents.csv`.

## Change Log

- 2026-12-09 — **Reprise de `main` (v0.26.0, `38bd9bb91`) dans la 80-1a, par fusion (`git merge --no-ff origin/main`) ;
  quatorze conflits, aucun de fond.** Résolution :
  - `sprint-status.yaml` : les deux blocs gardés (Epic 80, Epic 89/94), YAML relu par un parseur, aucune clé en double.
  - `audit_route_registry.rs` : compteurs recomptés depuis les deux côtés (base 167/159/171/135/171) : inventaire
    `LIB_ROUTES` 174 (+4 de la 80-1a, +3 de main), tracées 166, registre 179, `sans_ecriture` 143, `tout` 179 — dont
    deux assertions (179, 143) que git avait fusionnées sans conflit à une valeur égale des deux côtés, donc fausse.
  - `migrations.sha384` : les deux lignes gardées, dans l'ordre des versions (registre append-only) ; empreintes
    recontrôlées par `sha384sum`, puis par `published_migrations_keep_their_checksums`.
  - `migrations_upgrade_path.rs` : `total` 102, fenêtre `total - 68`, frontière inchangée à 34 (doc-comments compris).
    P6 : les autres sites de `apply_migrations_up_to` résolvent par version (`migrations_before`). P7 :
    `20261207000001_leases` reste du DDL seul, hors registre.
  - Les quatre `messages.ftl` : la liste des tables de la 80-1a (33, baux compris), avec la correction allemande de
    `main` (« Zahlungsstapel ») ; la phrase des exclusions de `main`.
  - `docs/migrations-idempotence-audit.md` : les deux lignes ; totaux recomptés depuis le tableau : 102 = 14 `yes`
    + 88 `tracked-by-sqlx` + 0 `no`, ventilation du `Total` = 102.
  - Manuel : rédaction de `main` gardée dans les cinq chapitres ; réinsérés seulement le rôle Comptable (fiches de bail)
    et Consultation (baux) dans `premier-demarrage` ; 166 des 174 routes tracées (166 + 4 + 4) dans `securite` ;
    dans `exports-de-souverainete`, les fichiers `leases.csv` et `lease_rents.csv`, les fiches de bail archivées (R004)
    et les deux décimales des loyers ; `facturation` : texte de `main`.
  - **Numéro de version** : la 0.26.0 est publiée sans migration ; la section « Passer à la 0.26.0 » de la 80-1a devient
    **« Passer à la 0.27.0 »** (`sec:maj-0-27-0`, numéro provisoire : `b` monte avec la migration), posée sur la
    0.26.0, avec 102 migrations. Il en va de même pour la compatibilité des sauvegardes (`sauvegarde-et-restauration`)
    et pour les quatre mentions « depuis la v0.26.0 » des baux dans `docs/api-external.md`. Les fichiers de
    planification (fiche, epic, `sprint-status.yaml`) gardent « v0.26.0 visée » : à l'orchestrateur.
  - Squash de test régénéré par `scripts/regen-test-schema.sh` (base jetable `_sqlx_test_kesh_80_1a_squash`) : seul
    l'en-tête diffère de la fusion automatique (101 → 102 migrations).
  - Ce qui a tourné, sur la base jetable `kesh_80_1a` (recréée, 102 migrations, seed), via `mem-guard` et le verrou
    de gate : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; nextest
    `binary(migrations_upgrade_path|audit_route_registry|test_schema_guard|textes_coherents|leases_e2e|leases_repository)`
    + `kesh-core` `test(leases)` : **174 passés sur 174** (`kesh-gate-logs/e80/80-1a/reprise-main-0260.log`) ;
    `textes_coherents`, `kesh-db` lib `post_restore` et `kesh-api` lib `export`, rejoués après les dernières
    corrections de texte : **118 passés sur 118** (`reprise-main-0260-b.log`). **Non joués** : gate complet, frontend, E2E
    (orchestrateur, serveur d'exécution).

- 2026-12-06 — **Revue de code P2 (Sonnet) 0/0/0/6, LOW corrigés en un lot ; passe ciblée à suivre.** LOW-1 : test de
  bout en bout des décimales à zéros non significatifs, rouge sous mutation puis vert ; LOW-2 : décompte (41) et
  couverture des gates corrigés au Dev Agent Record, gate complet distant à rejouer sur la tête finale ; LOW-3 :
  manuel d'administration (rôles) ; LOW-4, LOW-5, LOW-6 : angles morts assumés aux Dev Notes, sans code. Code de
  production touché : aucun (un test, un manuel, la fiche).
- 2026-12-06 — **Décision de Guy (2026-12-06) sur la TVA, F14 précisé** (Opus 5.5, texte seul) : le serveur refuse
  **toujours** un taux de TVA désactivé au `PUT`, même inchangé (plus d'exemption « inchangé » pour le taux ; le
  contact et le compte du loyer gardent la leur). Suite de la variante (b) de la 89-7 (#1854) : l'écran de la 80-1b ouvre
  le champ vide avec un avis et exige un choix. Conséquence pour le développement : le contrôle du taux au `PUT`
  est **inconditionnel** (pas de comparaison avec la valeur en base pour le taux), et un test nommé le fige. Sites
  touchés dans cette fiche : F14, la liste des tests de F14, la phrase M1 du Change Log (annotée).
- 2026-12-05 — fiche rédigée (Opus 5.5) au kickoff de l'Epic 80 recadré, d'après les décisions de Guy du 2026-12-05 ;
  statut `drafted` ; questions Q1 à Q4 au Project Lead ; validation P1 à lancer.
- 2026-12-05 — **Validation P1 (Sonnet) 0/2/8/12, remédiée** (Opus 5.5), en un seul lot ; rapport :
  `kesh-gate-logs/e80/80-1a/validation-P1.md`. Choix de l'orchestrateur appliqués :
  - **H1** : acteur d'audit par `Acteur` (AC-8, AC-10), garde `audit_acteur_garde` nommée, test d'une clé d'API ;
  - **H2** : paragraphe « Compatibilité » et section de mise à jour du manuel d'administration (AC-15), notes de
    version ;
  - **M1** : première voie — contact contrôlé au `POST` seulement, comptes et taux au `PUT` s'ils changent (F14),
    test ; **le taux a depuis changé de règle le 2026-12-06** (contrôlé toujours, F14) ;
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
- 2026-12-05 — **Validation P4 (Opus) 0/1/4/5, remédiée** (Opus 5.5), en un seul lot, avec les décisions de Guy du
  2026-12-05 et la coupe ; rapport : `kesh-gate-logs/e80/80-1a/validation-P4.md`.
  - **Recyclages constatés et signalés à Guy** : la P3 a constaté un **premier recyclage** (M2, M3, L5, L6, nés de
    F18) ; la P4 un **second**, de sévérité supérieure (H1, M1, M2, L1 à L5, nés de F18). Signal de découpage
    (règle de splitting préventif, règle de l'epic : « si une passe recycle, l'écran sort en 80-1b ») déclaré au
    Project Lead.
  - **Décision de couper** : accordée par Guy le 2026-12-05. La 80-1a garde T1 à T5 (serveur) ; la **80-1b**
    (`80-1b-fiche-de-bail-ecran.md`, statut `backlog`, `ready-for-dev` après sa validation) prend l'écran, l'i18n de
    l'écran, le chapitre « Baux et loyers », la mutation M15, la recette visuelle et l'E2E `leases.spec.ts`
    (anciennes AC-12, part écran d'AC-13, AC-14 hors F18, AC-18, T6 à T9). Fichier d'epic et `sprint-status.yaml`
    de la branche d'epic mis à jour (80-1b et 80-2c en `backlog`).
  - **Décisions de Guy du 2026-12-05 reportées** (toutes les questions marquées « tranchées ») : **Q1**
    recommandation suivie (F7) ; **Q2 et Q4** les acomptes de charges ne figurent pas sur la fiche — retirés
    `charges_account_id`, `charges_amount` de `lease_rents`, `chk_leases_charges_account_distinct`,
    `chk_lease_rents_charges`, `ChargesAccountMissing`, `ChargesAccountSameAsRent` et leurs codes (dix-neuf codes
    `LEASE_*` → dix-sept), `currentCharges` et `chargesAccountId` de la liste, le champ `chargesAccountId` des refus,
    la mutation M7 recentrée sur le compte du loyer, F3, F5, F6, F7 ; un seul compte de bail ; **Q3** l'échéance se
    note, champ texte libre `due_terms` (F10, AC-1, AC-7 ; texte plutôt que jour du mois : le plus simple, justifié à
    F10) ; **Q-E1** sans objet ; **Q-E2** aucun prorata ici, story 80-2c ajoutée ; **Q-E3, Q-E4** confirmées. Fichier
    d'epic : la 80-2a émet une seule facture de loyer par bail (contrainte (bail, période), sans type).
  - **H1 et M1, la variante simple** : le compte du loyer passe par la garde de l'article **telle quelle** (F5,
    AC-8, AC-9) — `lock_company_currency_in_tx(Share)`, critères de `revenue_account_rejection` lus `LOCK IN SHARE
    MODE`, `designation_refusal_in_tx(…, true)` (l'article appelle son enveloppe `refuse_designation_in_tx`, lu au
    code, `products.rs` l. 165 ; la fiche prend la forme qui rend la cause) ; ordre des verrous de l'article
    (`companies`, compte, fiche, `lease_rents`) ; `ForeignCurrency` → `FOREIGN_CURRENCY`, `FxDifference` →
    `FX_DIFFERENCE_ACCOUNT` ; `refuse_foreign_currency_accounts_in_tx` n'est plus employé ; index
    `idx_leases_rent_account` (AC-1) ; une seule colonne, aucun `OR` ; test de la garde symétrique (AC-16) ;
    mutation **M19** ; propagation F5, AC-9 (six raisons), AC-16, guide de l'API l. 1432, 1433 et 1831 (AC-11),
    `comptabilite-multi-devises.tex` l. 29 et 43 (AC-15).
  - **M2** : F18 aux chapitres existants passée d'AC-14 à **AC-15** (T5). **M3** : T5 joue les gates du frontend et
    l'E2E complet, base remise à zéro au préalable. **M4** : cette entrée.
  - **L1** `sed "s/’/'/g"` ajouté aux commandes sur PDF (AC-15, T0) ; **L2** `plan-comptable.tex` l. 32, 107 et 247,
    guide l. 1432 avec le code propre du bail (AC-11, AC-15) ; **L3** doc-comments d'inventaire clos nommés (AC-8) ;
    **L4** marche « réactiver la fiche, changer son compte, l'archiver de nouveau » au message et au manuel, objet
    doublé du nom du locataire (`tenantName`) (F18, AC-8, AC-15) ; **L5** paragraphe « Pour les intégrations » de
    « Passer à la 0.26.0 » (AC-15).
  - **Boucle neuve ouverte le 2026-12-05 : contenu neuf décidé par Guy (F18 entière, charges retirées, échéance,
    coupe) ; les passes suivantes recomptent depuis 1.** Prochaine passe : P1 de la boucle neuve, complète, modèle
    différent de la P4 (Sonnet), jamais ciblée.
- 2026-12-05 — **Boucle neuve, P1 (Sonnet) 0/1/2/9, remédiée ; pas de recyclage** (Opus 5.5), en un seul lot ;
  rapport : `kesh-gate-logs/e80/80-1a/validation-B2-P1.md`.
  - **H1** : `txt()` sur chaque cellule de texte libre des deux sérialiseurs, un test par sérialiseur, mutation
    **M20** (AC-6, AC-16, AC-17).
  - **M1** : échelle décimale de l'export (deux décimales, `DEC_19_2` et `DEC_4_2`) au guide l. 1449 et à
    `exports-de-souverainete.tex` l. 57-59 ; `mise-a-jour-de-kesh.tex` l. 203 justifié (AC-6, AC-11, AC-15).
    **M2** : partie « export et sauvegarde » du guide (fichiers, import 0.24.x, refus 400 `INVALID_BACKUP_STRUCTURE`)
    (AC-11).
  - **L1** « ⚠️ Migration » en tête des notes ; **L2** `mise-a-jour-de-kesh.tex` l. 205 à justifier ; **L3**
    `fx-accounts.ts` l. 67 ; **L4** grep « mise en demeure » élargi, deux commentaires Rust nommés ; **L5**
    `FORCE INDEX (idx_leases_rent_account)` aux trois lectures de F18 ; **L6** lecture des critères sous verrou nommée
    comme ajout à l'article, test et mutation **M21** ; **L7** une clé `error-lease-account-invalid-<raison>` par
    raison, quatre catalogues, replis égaux (G9), `holderNumber` aux `details` ; **L8** test de colonnes
    (`COLONNES_HORS_EXPORT`) à T0 ; **L9** « baux » au tableau des rôles de `premier-demarrage.tex` l. 516 (facultatif).
  - Aucune phrase visible de l'écran touchée : rien à reporter à la 80-1b.
- 2026-12-05 — **Boucle neuve, P2 (Opus) 0/0/1/10, remédiée** (Opus 5.5), en un seul lot ; rapport :
  `kesh-gate-logs/e80/80-1a/validation-B2-P2.md`.
  - **M1 né de la remédiation P1 (recyclage, même sévérité) : signal déclaré au Project Lead le 2026-12-05, variante
    la plus simple appliquée (code d'erreur sans citation de message)** : AC-11 et AC-15, refus en 400
    `INVALID_BACKUP_STRUCTURE`, message générique, motif au journal seulement.
  - **L1** l. 1449 du guide justifiée sans réécriture, échelle écrite dans le passage neuf (AC-11) ; **L2** taux de
    référence à `exports-de-souverainete.tex` (AC-15) ; **L3** test et M20 sur `leases.csv` (`object_label`), test du
    verrou à sa puce (AC-6, AC-16, AC-17) ; **L4** 22 clés (16 simples, 6 de raison), deux variantes de change par
    sélecteur, `FOREIGN_CURRENCY` sans `currency` (AC-9) ; **L5** test du verrou réécrit dans son ordre (AC-8) ;
    **L6** `fx-accounts.ts` : doc-comment seul, modules restent quatre ; ligne 80-1a du fichier d'epic complétée ;
    **L7** lecture de `leases` seule sous verrou, nom du contact par seconde lecture (AC-8, F18) ; **L8** pré-lecture
    `find_by_id` en tête du `PUT` (AC-9) ; **L9** lignes comparées triées par `validFrom` (AC-8) ; **L10**
    `escape_like`, `MAX_SEARCH_LEN`, phrase de neutralisation au manuel d'export (AC-8, AC-15).
  - Point sans finding (verrous de gap, 500 sans rejeu) : angle mort assumé aux Dev Notes.
- 2026-12-05 — **Boucle neuve, P3 (Sonnet) 0/0/2/9, remédiée** (Opus 5.5), en un seul lot ; rapport :
  `kesh-gate-logs/e80/80-1a/validation-B2-P3.md`. **M1 né de P2 L4 (recyclage) : variante la plus simple, précédent
  de l'article** : deux clés pour `fx-difference-account` (société et propre), choisies par un `match` Rust sur
  `holder_number` (`errors.rs` l. 6243), aucun sélecteur Fluent, `designation` seulement dans `details` ; **23** clés
  (16 simples, 7 de raison), toutes en table G9 ; recomptées à AC-9, AC-13 et à la 80-1b (dépendance, AC-1, AC-2).
  - **M2** : l. 1431 du guide ajoutée à AC-11 (et l. 1435) ; ordre des sites **lu au code** (`accounts.rs`) :
    `currency_use_site_in_tx` = réglages → compte bancaire → article → règle de réconciliation ;
    `refuse_designated_parent_in_tx` = réglages → article ; le **bail s'insère juste après l'article** dans les deux
    (devise : réglages → compte bancaire → article → bail → règle ; parent : réglages → article → bail) ; liste de
    `comptabilite-multi-devises.tex` (`utilisateur/`, l. 70-76) complétée dans cet ordre (AC-8, AC-11, AC-15).
  - **L1** `active` à la lecture, au `details` et à `ParentDesignation::Lease`, message à marche conditionnelle
    (F18, AC-8, AC-15) ; **L2** constante de 100 propre à `routes/leases.rs` (celle de `products.rs`, l. 40, est
    privée) ; **L3** phrase sur les retours à la ligne et tabulations au manuel d'export ; **L4** preuve d'attente du
    test du verrou ; **L5** `details.field` des trois refus de `kesh-core` ; **L6** lu au code : l'article n'a **aucune**
    traduction d'un montant illisible (`Decimal` désérialisé dans l'extracteur, `extractors.rs` : 400 générique « corps
    JSON malformé ») ; la fiche s'**aligne** sur l'article (400 générique pour « abc »), `LEASE_AMOUNT_INVALID` et
    `LEASE_FIELD_INVALID` ne portent que les montants lisibles hors bornes ; `LeaseDraft` porte `rents` ; **L7**
    `state` et `currentRent` au détail ; **L8** angle mort de F16 déclaré ; **L9** grep des totaux du registre sur
    `audit_route_registry.rs` ; **L10** `account-options.ts` l. 143 et les deux tests de `backup.rs` à la liste.
- 2026-12-05 — **Validation de la 80-1a terminée (entrée finale unique)** ; statut `ready-for-dev`.
  - **Ancienne boucle** : P1 0/2/8/12 (Sonnet), P2 0/0/3/12 (Opus), P3 0/0/3/6 (Sonnet), P4 0/1/4/5 (Opus).
  - **Boucle neuve**, ouverte sur la décision de Guy : P1 0/1/2/9 (Sonnet), P2 0/0/1/10 (Opus), P3 0/0/2/9 (Sonnet),
    P4 0/0/0/5 (Opus). Aucun MEDIUM à la P4.
  - **Recyclages déclarés à Guy** et **variantes simples appliquées** : ancienne boucle, P3 (premier recyclage, né de
    F18) → Guy décide « Tout coder » ; P4 (second recyclage) → garde du compte d'article réutilisée telle quelle, avec
    son ordre de verrous. Boucle neuve, P2 (M1 né de P1) → code d'erreur du refus d'import sans citation de message ;
    P3 (M1 né de P2) → deux clés de change choisies en Rust, comme l'article, sans sélecteur Fluent.
  - **Lot final** (Opus 5.5) : L1 corps des requêtes de baux en 400 `VALIDATION_ERROR` par `impl_validation_extractor!`,
    et non le 422 natif de l'article (AC-9, AC-11) ; L2 refus propre du bail à `comptabilite-multi-devises.tex` l. 78,
    doublon « l. 74 » retiré (AC-15) ; L3 message à marche conditionnelle, une seule clé, `active` dans `details`
    (AC-16) ; L4 choix de la clé par `match` sur `hit.holder` (AC-9) ; L5 décompte des clés i18n recomposé (AC-13,
    80-1b : dépendance et AC-2).
  - LOW de texte de la P4 corrigés et vérifiés par grep, sans passe de plus : validation terminée.
- 2026-12-05 — **Correction de F1 (Opus 5.5), venue de la validation P2 de la 80-1b** : « le sélecteur propose
  d'abord les clients » devient « le sélecteur liste les contacts actifs par nom ; le locataire n'a pas à être marqué
  client » (F1 ; AC-14 ne porte que le renvoi au chapitre de la 80-1b, sans cette phrase, rien à y changer). Motif :
  l'ordre « clients d'abord » était un choix de l'orchestrateur, que Guy n'a pas décidé ; retiré au premier
  recyclage (variante simple). La fiche reste `ready-for-dev`.

- 2026-12-05 — **Noms JSON du corps fixés à la source (Opus 5.5), venus de la validation P3 de la 80-1b (M1)** :
  AC-9 liste désormais les noms camelCase de tous les champs (`objectAddress`, `cpiAtSignature`, etc.) ; F1 : la
  phrase « le locataire n'a pas à être marqué client » n'y figure plus qu'une fois (L15). La fiche reste
  `ready-for-dev`.

- 2026-12-05 — **Décisions de Guy du 2026-12-05 (Q-1, Q-2) reportées ; passe ciblée à suivre** (Opus 5.5) : le chapitre
  de la 80-1b s'intitule « Factures récurrentes » (section « Baux et loyers ») et l'entrée de menu aussi ; F15 écrit que
  tous les paramètres sont modifiables par le `PUT`, le locataire seul restant immuable (Q-3 à Guy, au fichier de la
  80-1b). Aucun changement de code ni de contrat d'API. La fiche reste `ready-for-dev`.

- 2026-12-05 — **Décision de Guy du 2026-12-05 : locataire modifiable (Q-3)** (Opus 5.5, en développement). Le
  `contactId` se modifie par le `PUT` ; il n'est contrôlé que s'il change (`LEASE_TENANT_INVALID`,
  `LEASE_TENANT_ARCHIVED`), comme le compte et la TVA (F14) ; l'audit porte l'ancien et le nouveau locataire ; les
  factures déjà émises restent au nom de l'ancien. Le code `LEASE_TENANT_IMMUTABLE` est retiré (code, clés des quatre
  catalogues, repli, table G9, test) : **16 codes `LEASE_*`, 22 clés par locale (15 simples, 7 de raison)**, recomptés
  depuis la source. F1, F14, F15, AC-9, AC-13 et AC-16 réécrits. Retrait dans un commit séparé de celui qui posait
  l'immuabilité. Le manuel d'administration (« Passer à la 0.26.0 ») dit la règle ; la fiche 80-1b est mise à jour à
  part par l'orchestrateur.

- 2026-12-06 — **Développement (Opus 5.5), T0 à T5 ; statut `review`.** T0 : `main` repris (`772c228c1`, 77-0 déjà
  présent) ; horodatage `20261207000001` postérieur à toute migration des branches distantes (la plus récente :
  `20261205000001` sur `origin/story/89-1-lot-transmis-annulation` ; `20261202000001` sur l'Epic 70) ; P6 : seuls
  `migrations_upgrade_path.rs` (positionnel gardé : 101, `total - 67`, frontière 34) et
  `pre_upgrade_backup/tests.rs` (`TABLES_EN_ATTENTE`) à toucher, les autres sites résolvent par version ; fixtures :
  `kesh-seed/src/pieges.rs` seul appelle `Acteur::utilisateur(` (hors baux) — la liste de `audit_acteur_garde` ne
  bouge pas, verte. **Recomptes** : 101 migrations (87 `tracked-by-sqlx`, 14 `yes`) ; 16 codes `LEASE_*`, 22 clés
  par locale ; registre d'audit 171 / 163 / 139 / 175 (33 rejouées et 3 exemptées inchangées) ; 47 fichiers de
  sauvegarde ; 33 tables d'export ; 43 colonnes décimales exportées (25 à 4, 15 à 2, 3 à 10) ; 80 champs datés reçus ;
  11 sites d'audit indirects. **Justifiés sans réécriture** : `mise-a-jour-de-kesh.tex` l. 203 (« quatre
  décimales », 0.20.0), l. 216 (« compte de produit d'un article », 0.22.0), « mêmes tables » des sections 0.17.x
  (l. 389, 403, 417, 435) et `sauvegarde-et-restauration.tex` l. 371 et 891 ; guide de l'API l. 1449 (daté v0.20.0) ;
  commentaires Rust « mise en demeure » (`email_template_defaults.rs` l. 68 et 100, `company_dunning_settings.rs`
  l. 235) non modifiés — le texte du modèle d'e-mail est l'issue à ouvrir par l'orchestrateur. Décisions de Guy
  appliquées en cours de développement, chacune dans son commit : locataire modifiable (Q-3, `0a23254a2`), taux de
  TVA contrôlé à chaque `PUT` (`badadec85`).
- 2026-12-06 — **Revue de code P1 (Opus) 0/0/0/10, LOW corrigés en un lot ; passe ciblée à suivre** (Sonnet 5.5,
  rapport `kesh-gate-logs/e80/80-1a/revue-P1.md`). LOW-1 : `vatRate` à `LeaseListItem`, test rouge d'abord (noms figés
  de la liste), guide de l'API. LOW-2 : T1 et T5 annotées (gate complet distant, gates du frontend et E2E à relever par
  l'orchestrateur). LOW-3 : puce TVA d'AC-9 réécrite (contrôle à chaque `PUT`). LOW-4 : doc-comment de
  `entities/lease.rs`. LOW-5 : Q-3 propagée à la fiche 80-1b (revalidation à faire, notée à son Change Log). LOW-6 :
  demi-phrase au guide sur le détail réduit de `LEASE_RENT_DATE_DUPLICATE`. LOW-7 : `normalize()` avant le contrôle des
  décimales (loyer, garantie, taux de référence), test `loyer_a_zeros_non_significatifs_accepte`, phrase au guide.
  LOW-8 : angle mort du verrou sur la ligne du contact, aux Dev Notes. LOW-9 : `fiche_scopee_par_societe` n'accepte
  plus que `NotFound`. LOW-10 : note d'intégration avec la 89-1 aux Dev Notes. **Phrase du guide corrigée hors fiche
  (écart relevé par la revue, isolée par diff mot à mot contre `main`)** : « Un compte de gains ou de pertes de change
  **ne devient pas non plus compte du loyer d'un bail** : ce refus-là est rendu par la route des baux… » et la ligne de
  `docs/api-external.md` qui renvoie `FOREIGN_CURRENCY` au code propre de la fiche de bail, ajoutées au passage de F18
  sans que la fiche les liste. Grep du symptôme : voir le Dev Agent Record. Gates : seulement ceux que le Dev Agent
  Record dit avoir tourné.
- 2026-12-06 — **Revue de code P3 ciblée (Haiku) 0/0/3/1, remédiée ; passe ciblée P4 à suivre.** T1 (MEDIUM) : le test
  `decimales_a_zeros_non_significatifs_acceptees_et_normalisees` pose `referenceRate = "1.250"` au `PUT` et vérifie
  `"1.25"` ; mutation `rate.normalize().scale()` → `rate.scale()` (`mod.rs:268`, copie `mod.rs.orig-P3`, `touch`,
  restauration par `cp`, `touch`) : rouge (`rouge-T1.log`), mais au `POST` (l. 390), qui précède le `PUT` : la
  fonction est partagée, la mutation ne rougit pas le `PUT` seul. T2, T3 (MEDIUM) : Dev Agent Record réécrit selon les
  journaux (`cible-4.log` rouge, `cible-5.log` 1 échec, `cible-6.log` vert ; gate distant sans résultat, code 255).
  T4 (LOW) : angle mort LOW-5 complété (verrou de la société). Aucun code de production touché.
- 2026-12-10 — **Story close.** Gate complet sur idefix, tête fc91e5cf3, base remise à zéro par le script du serveur : gate-ci 7653 passés, 0 échoué ; E2E 689 passés, 7 échecs, tous de la KF-029 (`mode-expert.spec.ts:26`, `:41`, `onboarding-path-b.spec.ts:65`, `:92`, `onboarding.spec.ts:57`, `:77`, `:150`) ; journaux `kesh-gate-logs/idefix/20261210-040139-story_80-1a-fiche-de-bail-tout/`. Deux gates précédents rouges, corrigés : `prompts_lus_par_leur_service` (témoin lexical sans source après la 80-1a, 031537394), `chaque_item_de_test_des_sources_se_range_dans_une_forme_connue` (module `leases::tests` entré à l'inventaire clos, 37 items, fc91e5cf3, passe ciblée Haiku 0/0/0/0). Rouge hors périmètre constaté, préexistant : `reminder-fees.spec.ts:291` entre minuit et 1 h, ouvert en #2042.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.5 (dev-story, 2026-12-05 et 2026-12-06).

### Debug Log References

Journaux sous `kesh-gate-logs/e80/80-1a/` : `t3-cible.log` (rouge, interrompu, voir T3), `clippy-6.log`, `cible-4.log` (gate ciblé),
`cible-5.log`, `cible-6.log`, `mutation-M*.log`, `mutations-serveur.log`, `gate-distant.log`. Gate complet distant :
run **`20261206-004147-story_80-1a-fiche-de-bail-tout`** sur idefix (journaux
`kesh-gate-logs/idefix/20261206-004147-story_80-1a-fiche-de-bail-tout/`), lancé sur `650149169`, **n'a pas abouti** :
`gate-distant.log` s'achève sur le code 255 pendant l'attente du verrou Rust, sans résultat de test.

Contrôles après la remédiation de la revue P3 (`3b867d5e1`) : `cargo nextest run -p kesh-api --test leases_e2e` 21/21
(`vert-T1.log`), `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-P3.log`), `cargo fmt --all --
--check` vert (`fmt-P3.log` ne porte pas le code de sortie ; rejoué à la P5 : `exit=0`, `fmt-P5.log`).

### Completion Notes List

- **Ce qui a tourné (et seulement cela)** :
  - `cargo test -p kesh-core --lib leases` : rouge 38/40 avant le code (commit `3f3781b45`), (aucun journal ne porte le 40/40 après le code : seuls les décomptes de 41 sont journalisés) ; **41
    depuis `2f2d466b3`** (le test `loyer_a_zeros_non_significatifs_accepte` s'ajoute), recomptés à la revue P2 :
    `grep -c "#\[test\]" crates/kesh-core/src/leases/tests.rs` = 41, `cargo nextest run -p kesh-core --lib leases` =
    41 passés.
  - `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy-6.log`, antérieur à `7951a92c8` ; dernier état couvert :
    `clippy-P3.log`, `Finished`, puis `CLIPPY_EXIT=0` dans `controles-LOW.log`) ; `cargo fmt --all -- --check` : `exit=0`
    à `fmt-P5.log` (arbre final) ; aucun journal ne le porte à la date de la revue P2.
  - Gate ciblé nextest (kesh-db entier, kesh-core entier, 17 binaires d'intégration de kesh-api (recomptés dans `cible-4.log`) dont `leases_e2e`,
    `exports_global_e2e`, `admin_full_export_e2e`, `admin_full_import_e2e`, `audit_route_registry`,
    `textes_coherents`, `onboarding_audit_e2e`, `services_motif`, `audit_acteur_garde`, la lib) : **3836 tests,
    3832 verts, 4 rouges**, tous des inventaires clos complétés ensuite (`account_columns_inventory`,
    `audit_label_registry` ×2, `dates_recues_garde`). **`cible-4.log` est rouge** (écrit à 00:36:22, avant le commit
    `7951a92c8` de 00:36:40). Ce qui l'a corrigé : les inventaires complétés dans `7951a92c8` (colonne
    `leases.rent_account_id`, actions `lease.*`, champs datés), vérifiés par **`cible-5.log`** (25 tests, 24 verts :
    `account_columns_inventory` et `dates_recues_garde` verts, et les deux tests `audit_label_registry` des 4 échecs
    verts) ; mais **`cible-5.log` porte 1 échec** (`audit_label_registry`
    `l_inventaire_compte_ce_que_le_fichier_annonce`, `left: 11 / right: 10` de `SITES_INDIRECTS`), apparu avec
    l'inventaire neuf et corrigé par le recomptage des onze sites (commit `650149169`) : **`cible-6.log`** (binaire
    `audit_label_registry` seul, 12 tests) est vert. Aucun journal ne rejoue les trois binaires ensemble au vert.
  - **Couverture des gates par commit** : le gate ciblé `cible-4.log` (3836 tests) a rendu 4 échecs (ci-dessus) sur
    un arbre antérieur à `7951a92c8` : il n'est vert sur aucun commit. Le gate distant `tout`, lancé sur
    `650149169`, **n'a pas abouti** : `gate-distant.log` s'achève sur « code 255 » pendant l'attente du verrou Rust,
    sans aucun résultat de test. Aucun des deux ne couvre `2f2d466b3` (remédiation de la revue P1) ni le commit de la
    revue P2.
    Le gate complet distant **reste à jouer par l'orchestrateur sur la tête finale de la branche**, après la
    passe ciblée ; celui lancé sur `650149169` n'a rien rendu.
  - **Revue de code P2, LOW corrigés en un lot** (commit « 80-1a revue de code P2 ») : (LOW-1) test
    `leases_e2e::decimales_a_zeros_non_significatifs_acceptees_et_normalisees`. **Mutation** (`mod.rs:215`,
    `amount.normalize().scale()` → `amount.scale()`, copie `mod.rs.orig`, `touch` après restauration) :
    **rouge**, `LEASE_FIELD_INVALID` `{field: depositAmount}`, 400 au lieu de 201 (`rouge-LOW1.log`, « 1 test run: 0
    passed, 1 failed ») ; restauré, **vert** : `cargo nextest run -p kesh-api --test leases_e2e` = **21 passés sur 21**
    (`vert-LOW1.log`) ; `cargo nextest run -p kesh-core --lib leases` = **41 passés** ; `cargo fmt --all -- --check`
    non journalisé ici (`controles-LOW.log` ne le porte pas ; arbre final : `exit=0`, `fmt-P5.log`) ; `cargo clippy --workspace --all-targets -- -D warnings` : sortie 0 (`controles-LOW.log`). Gate complet non
    lancé (consigne). Écart déclaré : la mutation temporaire a été posée par `sed -i` sur une ligne (consigne
    Edit-seulement), restaurée par `cp` depuis la copie. (LOW-3) manuel d'administration, ligne Comptable du tableau
    des rôles : fiches de bail créées, modifiées, archivées, réactivées (routes d'écriture sous `comptable_routes`,
    `lib.rs` ; lectures `GET` à la ligne Consultation, qui citait déjà « baux ») ; PDF non régénéré. (LOW-4 à LOW-6)
    angles morts assumés aux Dev Notes. (LOW-2) la présente entrée.
  - **Non joués localement** : gate complet du backend (`cargo test --workspace`), gates du frontend (`npm run
    check`, `lint-i18n-ownership`, `test:unit`, `build`) et E2E complet. Le gate distant `tout` lancé sur `650149169` n'a donné aucun résultat (code 255, `gate-distant.log`) :
    ils se jouent sur la tête finale de la branche.
- **Tests rouges d'abord** : prouvé pour `kesh-core` (commit rouge séparé). Pour le dépôt et les routes, les tests
  ont été écrits dans la même étape que le code (pas de commit rouge séparé) ; leur capacité à rougir est établie
  par les mutations ci-dessous. Écart à la consigne, déclaré.
- **Mutations** (copie, mutation, `touch`, test, restauration par `cp`, `touch` ; arbre propre vérifié après chacune) :
  M1 → `rent_at_le_jour_d_une_seconde_ligne_rend_cette_ligne` ; M2 → `rent_at_apres_la_derniere_rend_la_derniere` ;
  M3 → `fin_avant_l_entree_refusee` ; M4 → `premiere_ligne_non_datee_de_l_entree_refusee`,
  `ligne_datee_avant_l_entree_refusee` ; M5 → `ligne_datee_apres_la_fin_refusee` ; M6, M7 →
  `leases_e2e::compte_du_loyer_six_raisons` ; M8 → `leases_e2e::locataire_controle_a_la_creation` ; M9 →
  `leases_repository::update_remplace_l_historique` ; M10 → `leases_e2e::creation_rend_la_fiche_entiere_aux_noms_figes` ;
  M11 → `leases_repository::fiche_scopee_par_societe` ; M12 →
  `admin_full_import_e2e::full_import_of_a_backup_without_leases_leaves_them_empty` ; M13 →
  `exports::global::tests::export_couvre_toutes_les_tables` ; M14 → `etat_le_jour_de_la_fin_est_en_cours` ; M16 →
  `exports_global_e2e::export_global_baux_et_loyers_scopes_par_societe` ; M17 (parent) →
  `leases_e2e::regroupement_du_compte_du_loyer_refuse`, M17 (devise) → `leases_e2e::devise_du_compte_du_loyer_refusee` ;
  M18 → `leases_e2e::compte_du_loyer_refuse_comme_compte_de_change` ; M19 →
  `leases_e2e::put_ne_recontrole_que_ce_qui_change` ; M20 →
  `csv_tables::tests::serialize_leases_csv_neutralise_le_libelle_de_l_objet` ; M21 →
  `leases_repository::criteres_du_compte_lus_sous_verrou`. Toutes rouges. Une première série M6-M7 a été tuée par
  oomd (pression mémoire de la station, construction de tous les binaires de test) ; rejouée avec `--test`.
- **`test-fast.sh` non employé** (il refuse de tourner, droits en trop sur le conteneur de dev) : ses commandes
  rejouées à la main (fmt, clippy, nextest), sur la base jetable `kesh_80_1a`.
- **Incidents** : disque de la station plein pendant un temps (aucune écriture perdue, un commit retardé) ; la
  suppression du cache incrémental de mon worktree m'a été refusée, rien contourné. Une édition de
  `kesh-db/src/errors.rs` a été faite par un script Python à remplacements uniques vérifiés (consigne 14 : Edit
  seulement) — écart déclaré, contenu revu à la compilation et aux tests.
- **Choix d'implémentation** : `ParentDesignation::Lease(Box<LeaseDesignation>)` (en boîte : deux chaînes de plus
  dépassaient la garde `result_large_err` d'`AppError`) ; `DbError::Lease(LeaseRefusal)` rendu par
  `AppError::Lease` ; garde du contact partagée `contact_guard::contact_of_company` (hors `services/`, `&MySqlPool`) ;
  snapshot d'audit avec `contactName`.
- **À demander à l'orchestrateur** : jouer le gate complet distant sur la tête finale ; ouvrir l'issue du modèle d'e-mail du niveau 3
  (« Nous vous mettons en demeure… ») ; PDF des manuels à régénérer à la release (non commités).

### File List

Code : `crates/kesh-core/src/leases/{mod.rs,tests.rs}`, `crates/kesh-core/src/lib.rs` ;
`crates/kesh-db/migrations/20261207000001_leases.sql`, `crates/kesh-db/migrations.sha384`,
`crates/kesh-db/test-schema/0001_schema_squash.sql`, `crates/kesh-db/src/{backup.rs,errors.rs}`,
`crates/kesh-db/src/entities/{lease.rs,mod.rs}`, `crates/kesh-db/src/repositories/{leases.rs,accounts.rs,invoices.rs,mod.rs}` ;
`crates/kesh-api/src/{contact_guard.rs,errors.rs,audit_labels.rs,lib.rs}`, `crates/kesh-api/src/routes/{leases.rs,invoices.rs,mod.rs}`,
`crates/kesh-api/src/exports/{csv_tables.rs,global.rs}`, `crates/kesh-api/src/pre_upgrade_backup/tests.rs` ;
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
`frontend/src/routes/(app)/export/+page.svelte`, `frontend/src/lib/features/accounts/{fx-accounts.ts,account-options.ts}`.
Tests : `crates/kesh-db/tests/{leases_repository.rs,migrations_upgrade_path.rs,account_columns_inventory.rs}`,
`crates/kesh-api/tests/{leases_e2e.rs,exports_global_e2e.rs,admin_full_export_e2e.rs,admin_full_import_e2e.rs,audit_route_registry.rs,audit_label_registry.rs,textes_coherents.rs,dates_recues_garde.rs,onboarding_audit_e2e.rs}`.
Documentation : `docs/api-external.md`, `docs/migrations-idempotence-audit.md`, manuels FR
(`utilisateur/{plan-comptable,comptabilite-multi-devises,exports-de-souverainete,facturation,annexes}.tex`,
`administration/{sauvegarde-et-restauration,mise-a-jour-de-kesh,le-serveur-mcp,securite,premier-demarrage}.tex`).

- 2026-12-06 — **Revue de code P4 ciblée (Sonnet) 0/0/1/2, remédiée par l'orchestrateur (texte de la fiche seulement) ; passe ciblée P5 à suivre (Haiku).** Rapport : `kesh-gate-logs/e80/80-1a/revue-P4-ciblee.md`. T1 (MEDIUM) : « 20 binaires de kesh-api » devient « 17 binaires d'intégration », recomptés dans `cible-4.log` (plus la lib). T2 : le gate distant sur `650149169` « n'a pas abouti » (code 255), aux Debug Log References comme au Dev Agent Record. T3 : contrôles d'après la P3 consignés au Dev Agent Record (`vert-T1.log` 21/21, `clippy-P3.log`, `fmt-P3.log`).
- 2026-12-06 — **Revue de code P5 ciblée (Haiku) 0/0/1/2, remédiée par l'orchestrateur (texte de la fiche seulement) ; passe ciblée P6 à suivre (Sonnet).** Rapport : `kesh-gate-logs/e80/80-1a/revue-P5-ciblee.md`. **Recyclage constaté** : P3, P4 et P5 trouvent chacune une affirmation inexacte sur les gates du Dev Agent Record ; variante simple retenue (CLAUDE.md, « Au premier recyclage ») : toutes les mentions de gates de la fiche relevées d'un coup par `grep` (`gate distant`, `en file`, `run arrêté`, `fmt-P3`), et la fiche ne dit plus qu'une chose — **aucun gate complet n'a abouti sur cette story ; il se joue sur la tête finale**. P5-1 (MEDIUM) : « en file » remplacé (Completion Notes). P5-2 : « run arrêté ; la file… » retiré (non sourcé au journal). P5-3 : `cargo fmt --check` rejoué, `exit=0` (`fmt-P5.log`). Les entrées passées du Change Log gardent leur texte.
- 2026-12-06 — **Revue de code P6 ciblée (Sonnet) 0/0/0/5 : revue close ; LOW de texte corrigés et vérifiés par grep, sans passe de plus.** Rapport : `kesh-gate-logs/e80/80-1a/revue-P6-ciblee.md`. P6-1 : T5 scindée en T5a `[x]` et T5b `[ ]` (gates à jouer sur la tête finale). P6-2 : résultat réel de `t3-cible.log` écrit (rouge, interrompu, 180/573) et couverture ultérieure par `cible-4.log`. P6-3 : « vert 40/40 » retiré, aucun journal. P6-4 : fmt renvoyé à `fmt-P5.log` (`exit=0`, arbre final). P6-5 : justification de clippy corrigée, renvoi à `clippy-P3.log`. **Tendance des passes de la revue de code** : P1 (Opus) 0/0/0/10 ; P2 (Sonnet) 0/0/0/6 ; P3 ciblée (Haiku) 0/0/3/1 ; P4 ciblée (Sonnet) 0/0/1/2 ; P5 ciblée (Haiku) 0/0/1/2 ; P6 ciblée (Sonnet) 0/0/0/5 : aucun CRITICAL ni HIGH ; le MEDIUM tombe de 3 (P3) à 1 (P4, P5) puis à 0 (P6). **Recyclage constaté** : P3 à P5 trouvent chacune une affirmation inexacte sur les gates du Dev Agent Record, et P6 cinq imprécisions de même famille ; toutes de texte de fiche, aucune de code. Les entrées passées gardent leur texte.
- 2026-12-05 — **Test d'API des noms JSON ajouté à la liste des tests (AC-17), venu de la validation P4 de la 80-1b (L6)** :
  AC-9 promettait ce test sans que la liste le planifie. La fiche reste `ready-for-dev`.
