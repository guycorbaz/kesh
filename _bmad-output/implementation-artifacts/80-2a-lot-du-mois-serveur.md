# Story 80-2a : le lot du mois, serveur

Status: superseded

> **Remplacée par la 80-5a** (`80-5a-lot-par-periode-serveur.md`) le 2026-12-26, avec la refonte de l'Epic 80. Cette fiche
> ne se développe pas. Ses décisions du Project Lead (Q1 à Q11) restent en vigueur et sont reprises par la 80-5a ; ses
> passes de validation ne valent plus. Le texte ci-dessous est laissé tel quel.

*Rédigée le 2026-12-25 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `6b8bee642` (80-1a à 80-1d
closes, `main` 79a26e2d6 repris). Source : la ligne de la 80-2a et le § « La période dans la QR-facture » du fichier
d'epic, les décisions B1 à B8 du 2026-12-05, les réponses du Project Lead du 2026-12-24 (Q3, Q6, Q-N6, Q-N7) reportées
par la 80-1c, et la liste des phrases du manuel qui décrivent déjà le lot (80-1c, Dev Notes, « L9 »).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au
tag). Branche : `story/80-2a-lot-du-mois-serveur`, partie de `epic/80-baux-loyers` (`6b8bee642`). **Une migration**
(non breaking).

## Ce qui est déjà décidé

- **D1 — Une seule facture de loyer par bail et par mois** (B3), datée du 1er du mois, échéance le 1er (B4). **Garde
  d'unicité (bail, période) en base.** Le lot **propose** : il crée des **brouillons**, rien n'entre dans les livres sans
  la validation (D4 de l'ancien epic).
- **D2 — Le loyer de la fiche est hors taxe** (Q-N7) : la ligne est au type de prix `net`.
- **D3 — Le code TVA du bail se juge à la date du loyer, à la préparation**, par la fonction commune
  `premier_refus_de_fond` (« 3 bis » compris) et par la pré-passe `vat_lines::pre_passe_par_positions`. Code refusé →
  **aucun brouillon**, le compte rendu dit pourquoi (Q3). Une **catégorie sans taux** à la date se juge ici (la pré-passe
  n'en fait qu'un avertissement). **Année TVA non réglée** à une date **couverte par une inscription** → aucun
  brouillon, quel que soit le code, et le compte rendu dit « réglez l'année TVA AAAA dans *Paramètres TVA*, puis relancez
  le lot » (Q-N6). Bail sans code → ligne à 0 % sans code saisi, la proposition ordinaire joue.
- **D4 — Les lots suivent le pattern batch `FailedProposal`** du `CLAUDE.md` (§ *Pattern batch*).
- **D5 — Pas de prorata dans la 80-2a** : le lot facture le mois entier ; le manuel dit « à corriger à la main » (R583
  l'écrit déjà). Le prorata d'un mois partiel arrive par la **80-2c** (décisions du Project Lead du 2026-12-25 sur Q3 et
  Q7, § *Décisions du Project Lead*) ; la 80-2a ne pose rien qui l'empêche (invariant de la période, AC-1).
- **D6 — Hors périmètre, domaine du contributeur** : `VatCodeSelect`, `VatCodeLabel`, les avis de TVA d'`InvoiceForm`,
  tout `vat_lines*.rs` (on **appelle** ses fonctions, on ne les modifie pas), les passages de TVA de
  `rapports-comptables.tex` et du guide de l'API hors l'ajout du bail.
- **D7 — B6** : une période annulée par un avoir reste « facturée » ; **B7** : la période figure sur la ligne et dans le
  message de la QR-facture ; **B5** : le paiement reçu d'avance passe par un compte « loyers reçus d'avance », une phrase
  au manuel, sans code.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux préparer d'un geste, pour un mois donné, le brouillon de la facture de loyer de chacun de mes baux, puis les
valider en lot,
afin de facturer mes loyers chaque mois sans les ressaisir, sans jamais facturer deux fois le même mois du même bail.

## État des lieux (relu au code le 2026-12-25, `6b8bee642`)

### Baux (80-1a, 80-1c)

- Table `leases` : `crates/kesh-db/migrations/20261224000002_leases.sql` l. 34-79 (`active`, `start_date`, `end_date`,
  `contact_id`, `object_label`, `rent_account_id`, `vat_code_id` facultatif, clé `RESTRICT` l. 66-67) ; `lease_rents`
  l. 81-91 (`valid_from`, `rent_amount`, unique `(lease_id, valid_from)` l. 89). Migration **non publiée** ; la 80-2a ne
  la touche pas (nouvelle migration, D-migration ci-dessous).
- Cœur pur : `crates/kesh-core/src/leases/mod.rs` — `rent_at` l. 365 (ligne la plus récente `<= date`, `None` avant la
  première) ; `lease_state` l. 375 ; `prochain_loyer_facturable` l. 398 ; `lease_vat_code_issue` l. 477, qui appelle
  `premier_refus_de_fond(code, true, statut)` l. 489 (`a_une_activite = true` tant que l'Epic 86 n'est pas raccordé,
  commentaire l. 485-488) et traduit chaque refus l. 489-505. `first_of_month` et `next_month` :
  `crates/kesh-core/src/exchange_rates/mod.rs` l. 124 et 129.
- Dépôt : `crates/kesh-db/src/repositories/leases.rs` (`find_by_id` l. 321, `list_by_company` l. 372,
  `list_all_by_company` l. 684, `list_all_rents_by_company` l. 699). Routes : `crates/kesh-api/src/routes/leases.rs`
  (handlers l. 514-709 ; avertissement `vat_code_issues` l. 436-497, qui lit codes et statut TVA par date distincte — le
  patron des lectures du lot) ; montage `crates/kesh-api/src/lib.rs` l. 982-992 (écritures, `comptable_routes` ouvert
  l. 737) et l. 1579-1580 (lectures).
- Codes d'erreur du bail : `LEASE_TENANT_ARCHIVED` (`crates/kesh-api/src/errors.rs` l. 3443-3445), `LEASE_TENANT_INVALID`
  l. 3434-3436, `LeaseError` l. 3278.

### La fonction commune du code TVA

- **`premier_refus_de_fond`** : `crates/kesh-core/src/accounting/vat_lines_documents.rs` **l. 435** (doc-comment l.
  380-434 : rangs 2 à 4 puis « 3 bis » — option au chiffre 205 refusée en TDFN et au forfait ; « aujourd'hui, aucun
  chemin de validation de document ne l'appelle », l. 418-419). Ses refus : `RefusDeCodeDeVente` l. 261-270 et leur code
  d'API `RefusDeCodeDeVente::code` l. 275-281 (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`,
  `VAT_CODE_NOT_VALID_FOR_METHOD` ; chaînes : `crates/kesh-core/src/accounting/vat_lines.rs` l. 425-426). **Laissé à
  l'appelant** (l. 401-405) : code inconnu, genre, taux à la date, « un code est-il exigé ? ».
- **Pré-passe** : `crates/kesh-db/src/repositories/vat_lines.rs` `pre_passe_par_positions` **l. 424** (une ligne
  « base » par ligne codée, rangs de `controler_lignes`, avertissements jetés) ; `LigneDePrePasse` l. 406-414. Taux d'un
  code : `taux_du_code` l. 334, `TauxDuCode` l. 310-317 (`SansTaux` = catégorie sans taux actif à la date).
  `code_lu_de_la_societe` l. 394. Fichier **à ne pas modifier** (D6).
- Statut TVA : `vat_settings::status_at` (`crates/kesh-db/src/repositories/vat_settings.rs` l. 94) ;
  `StatutTva::NonAssujetti { motif }` (`crates/kesh-core/src/accounting/vat_settings.rs` l. 552-561) ;
  `MotifNonAssujetti::AnneeNonReglee` l. 537 (une inscription couvre la date, année non réglée).

### Factures

- Création : `crates/kesh-api/src/routes/invoices.rs` `create_invoice` l. 1027-1145 — contact
  (`ensure_contact_belongs_to_company` l. 909-921, refuse un contact archivé), `preparer_les_lignes` l. 1152-1172
  (→ `sale_documents_vat::preparer_brouillon`, `crates/kesh-db/src/repositories/sale_documents_vat.rs` l. 423 :
  code saisi contrôlé, proposition posée si compatible avec le taux, taux du code, avertissements), `controler_les_taux`
  l. 872-890 (`vat_rates::ensure_rates_valid` à la date du document), `NewInvoice` l. 1103-1115 avec
  `VatRounding::POUR_UNE_PIECE_NEUVE` (obligatoire pour toute pièce neuve, `crates/kesh-db/src/entities/invoice.rs`
  l. 181-187 et la garde `kesh-db/tests/pied_regle_des_pieces_neuves.rs`), puis
  `invoices::create_avec_avertissements` sous `retry_on_deadlock` l. 1126-1134.
- Dépôt : `crates/kesh-db/src/repositories/invoices.rs` `create` l. 968, `create_avec_avertissements` l. 978-1110
  (une transaction, `INSERT INTO invoices` l. 1044-1062, lignes, audit `invoice.created` avec
  `invoice_snapshot_json` l. 113) ; **liste unique des colonnes** `invoice_columns!` l. 91-99 (`FromRow` : un oubli
  échoue à l'exécution) ; `validate_invoice` l. 2662.
- `NewInvoice` (`entities/invoice.rs` l. 167-195) est construit hors de `kesh-db` par `kesh-seed`
  (`crates/kesh-seed/src/pieges.rs` l. 581) : **ne pas lui ajouter de champ** (sinon un cinquième module) ; le lien du
  bail passe par un paramètre à part (AC-4).
- Validation unitaire : `validate_invoice_handler` l. 1304-1335 (contrôle de capacité du PDF avant la transaction,
  `retry_on_deadlock`, avertissements). Ses contrôles de TVA : `sale_documents_vat::controler_validation` l. 614-690 —
  `VAT_CODE_REQUIRED` (`RefusDocumentTva::CodeRequired`, `crates/kesh-db/src/errors.rs` l. 1787) est un **refus** ;
  `VAT_DOCUMENT_NOT_CODED` (`sale_documents_vat.rs` l. 157-160) est un **avertissement** de la validation.
- Effacement d'un brouillon : **Administrateur seulement** (`crates/kesh-api/src/lib.rs` l. 408-416, #440).
  Dévalidation : la pièce redevient brouillon et garde son numéro (`unvalidate_invoice_handler`, `routes/invoices.rs` l. 1364).
- Statuts : `draft`, `validated`, `cancelled` (`20260416000001_invoices.sql` l. 34).

### PDF et QR-facture

- `crates/kesh-api/src/routes/invoice_pdf_service.rs` : préfixe dans la langue du document l. 390
  (`qr_message_prefix_for` l. 439-453, qui retire déjà U+2068 / U+2069 du préfixe du rappel l. 450) ;
  **`qr_unstructured_message` l. 462-470**, fonction **privée de `kesh-api`** (« `<préfixe> <numéro>` », 140
  caractères, le numéro jamais coupé, `QR_MESSAGE_MAX_CHARS` l. 456) ; `build_qrbill_inputs` l. 480 ; le message est
  posé l. 591-594. Les lignes citées par le fichier d'epic (l. 385, 503-516) ont glissé : ce sont celles-ci qui font foi.
- Adresse du locataire exigée par le PDF : `contact.structured_address()` puis `adresse_complete` (NPA et localité,
  l. 1188) — refus `AdresseClientRequise` (l. 498-501).
- Marques d'isolation de Fluent : Fluent entoure chaque variable interpolée de U+2068 / U+2069 ; un texte **stocké** ou
  imprimé les retire (`crates/kesh-api/src/routes/contacts.rs` l. 568-572, `payment_terms`, Helvetica WinAnsi sans
  glyphe pour ces caractères).
- Rapprochement par contenance : `reference_score` (`crates/kesh-reconciliation/src/matching.rs` l. 270) compare le
  numéro au message sans frontière de mot.
- Langue d'un document : `invoice_email::resolve_language` (`crates/kesh-api/src/routes/invoice_email.rs` l. 70-72 :
  langue du contact, sinon celle de l'instance).

### Pattern batch

- `FailedProposal` du rapprochement : `crates/kesh-api/src/routes/reconciliation.rs` l. 669-673 ; constructeur unique
  du `DATABASE_ERROR` d'un `failed[]` : `database_error_failed_proposal` l. 696, `pub(super)`, qui prend un
  `bank_transaction_id` (garde `tests/database_error_garde.rs` l. 57-77 : le littéral `"DATABASE_ERROR"` une seule fois
  en production, dans `reconciliation.rs`, sur la liste `FICHIERS` des fichiers de routes qu'elle lit).
- Erreur → réponse : le seul chemin est `impl IntoResponse for AppError` (`crates/kesh-api/src/errors.rs` l. 4694), qui
  consomme l'erreur ; aucune fonction ne rend `(code, détails)` sans passer par lui. `DbError::ConnectionUnavailable`
  y est traduit l. 10090.

### Sauvegarde, export, audit

- `crates/kesh-db/src/backup.rs` : `leases` est déjà **après** `invoices` dans `TABLES_TO_TRUNCATE` (l. 75-86 : « que la
  80-2a reliera à `leases` ») ; absences admises `ABSENCES_ADMISES_EPIC_37` l. 194, dernières entrées l. 401-421 (patron :
  `Absence::Colonne("invoices", "reverse_charge")` l. 408-411).
- Export CSV de la table `invoices` : `crates/kesh-api/src/exports/csv_tables.rs` `serialize_invoices_csv` l. 610 (en-tête l. 649, test
  d'en-tête l. 2823).
- Registre des routes mutantes : `crates/kesh-api/tests/audit_route_registry.rs` (`LIB_ROUTES` l. 552 ; baux l. 756-759 ;
  `invoices::validate_invoice_handler` l. 796, `Traced, Rejouee`) ; `le_manuel_dit_le_compte_du_registre` l. 1554 lit
  « 191 des 199 routes à verbe mutant » et « 191 + 3 + 5 = 199 »
  (`docs/manual/fr/chapitres/administration/securite.tex` l. 156).
- Migrations : 113 fichiers (`ls crates/kesh-db/migrations/*.sql | wc -l`), la plus récente `20261224000002_leases.sql` ;
  sur `main`, `20261217000001_invoice_reverse_charge.sql`. Audit d'idempotence : `## Table d'audit (113 migrations)`
  l. 17 et `Total` l. 139 de `docs/migrations-idempotence-audit.md`. Registre des empreintes :
  `crates/kesh-db/migrations.sha384` (garde `crates/kesh-db/tests/test_schema_guard.rs` l. 619). Squash :
  `crates/kesh-db/test-schema/` (régénéré par `scripts/regen-test-schema.sh`, jamais édité). Sites P6 :
  `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` (86 lignes au 2026-12-25).
- Manuel d'administration, `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 »
  (écrit par la 80-1a, qui le renvoie à la 80-2a) : l. 83 « la 0.30.0 porte une migration », l. 85 « La migration des
  baux » (une migration, 113 au total, deux tables), l. 89 « Pour les intégrations » (six routes sous
  `/api/v1/leases`). Paragraphe « Compatibilité » : `sauvegarde-et-restauration.tex` l. 811 (la 0.30.0 y ajoute deux
  tables).
- Guide de l'API : table des routes par domaine, `docs/api-external.md` l. 243 (ligne « Fiches de bail »).

### Le manuel décrit déjà le lot

`docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` porte, depuis la 80-1b et la 80-1c, des phrases qui
**décrivent la 80-2a** ; elles doivent être vraies à la livraison (AC-21) :

| Ligne | Marqueur | Ce qu'elle promet |
|---|---|---|
| 72 | R531 | le lot prend le loyer en vigueur au 1er du mois (une ligne datée un 15 vaut le mois suivant) |
| 122 | R545 | un lot relancé pour un mois passé prend le code actuel de la fiche |
| 132 | **R1964** | « La validation d'une facture ne connaît pas encore cette seconde règle : l'avertissement du bail est plus strict qu'elle. » |
| 134-136 | R1953, R1954, R1955 | ce qui change après le prochain loyer se voit au lot ; régler l'année TVA ; le lot exige une année réglée à une date couverte par l'inscription |
| 137-138 | R1956, R1957 | taux du code à la date du loyer, code exclu → taux de 0 % actif ; code refusé → pas de brouillon, compte rendu ; brouillon qui ne suit pas un changement de code |
| 119 | R1949 | brouillon sans code : code par défaut du compte du loyer s'il convient ; `VAT_CODE_REQUIRED` à la validation |
| 116 | R1946 | chaque fiche « donne sa facture du mois » |
| 177 | R554 | les factures du lot sont datées du 1er du mois |
| 209 | (sans marqueur) | archiver une fiche la retire du lot du mois |
| 266 | R583 | pas de mois partiel : corriger le brouillon du premier ou du dernier mois |

**R1964, après la 80-2a** : l'élément de la l. 132 compte quatre phrases ; c'est la **dernière** qui change. Sa première
moitié reste vraie pour la validation d'une facture **saisie à la main**, qui
n'appelle toujours pas `premier_refus_de_fond` ; elle devient fausse pour le lot, qui l'appelle. La phrase se
**réécrit** (AC-20) : « Le lot du mois applique cette règle : il ne prépare pas la facture d'un tel bail. La validation
d'une facture saisie à la main ne la connaît pas encore. »

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core` (période, mois concerné, loyer de la période — pur), `kesh-db` (migration, dépôts des factures
et des baux, sauvegarde), `kesh-api` (routes du lot, PDF, erreurs, export), `kesh-i18n` (catalogues). Aucun écran
(`frontend` : 80-2b). Les tests, le manuel, le guide de l'API et l'audit d'idempotence ne comptent pas. `kesh-seed`
n'est pas touché (AC-4). `kesh-reconciliation` ne change que dans son **code de test** (littéral `Invoice` de
`src/matching.rs` l. 361, trois champs de plus, AC-4) : déclaré ici, il ne compte pas comme module. **Signal** : toute modification de production hors de ces quatre modules (`kesh-seed`,
`kesh-qrbill`, `frontend`, `vat_lines*.rs`) se déclare au Project Lead avant d'être faite.

## Critères d'acceptation

Les codes d'erreur et les clés citées sont des propositions de la fiche ; un nom changé se change partout (fiche, code,
guide de l'API, manuel).

### Base

1. **AC-1 — Migration `<horodatage>_invoice_lease_period.sql`**, horodatage fixé au T0, **strictement postérieur** à
   `20261224000002` et à toute migration de `main` et des branches d'epic ouvertes (au 2026-12-25 :
   `20261225000001`). Les migrations de TVA du contributeur qui arriveront dans la même release avec des dates
   antérieures ne sont **pas** supposées présentes. Contenu, ajouts seuls :
   - `invoices.lease_id BIGINT NULL`, `invoices.lease_period_start DATE NULL`, `invoices.lease_period_end DATE NULL` ;
   - `CONSTRAINT fk_invoices_lease FOREIGN KEY (lease_id) REFERENCES leases(id) ON DELETE RESTRICT` ;
   - `CONSTRAINT uq_invoices_lease_period UNIQUE (lease_id, lease_period_start)` (une facture ordinaire, `NULL`, n'est
     pas concernée) ;
   - deux `CHECK` **nommés** : `ck_invoices_lease_all_or_none` (les trois colonnes toutes nulles ou toutes posées) et
     `ck_invoices_lease_period_order` (`lease_period_end >= lease_period_start`).
   Pas de colonne de type (B3). **Invariant de la période, tenu par le code et non par la base** : dans la 80-2a,
   `lease_period_start` est toujours le **1er du mois facturé** et `lease_period_end` son dernier jour (Q7) ; c'est ce
   qui fait de la clé `(lease_id, lease_period_start)` une garde « une facture par bail et par mois », et de la lecture
   du mois (AC-6) une lecture complète. Il n'est **pas** posé en `CHECK`, pour laisser la 80-2c (prorata) libre de dater
   autrement le début ou la fin d'une période partielle ; si elle date un début ailleurs qu'au 1er, sa fiche doit
   rétablir la garde par mois (par exemple : `lease_period_start` reste le 1er et le prorata vit ailleurs). La fonction
   qui pose la période (AC-7) le documente. En-tête au patron de `20261217000001_invoice_reverse_charge.sql` l. 1-37 :
   (a) **non breaking** (P1, P3 : aucune opération de la liste), `kesh_version_min_required` reste 0.17.6, aucun bump
   Cargo ; (b) P7 : DDL seul ; (c) le SQL qui la défait, dans cet ordre : `ALTER TABLE invoices DROP CONSTRAINT
   ck_invoices_lease_all_or_none, DROP CONSTRAINT ck_invoices_lease_period_order, DROP FOREIGN KEY fk_invoices_lease,
   DROP INDEX uq_invoices_lease_period, DROP COLUMN …` ×3 ; `DELETE FROM _sqlx_migrations WHERE version = …` — le patron
   n'a pas de `CHECK` et ne donne donc pas de précédent : ce SQL n'entre dans l'en-tête qu'**éprouvé** (T0) ; (d) fenêtre
   d'import (AC-3) ; (e) DDL non transactionnel sous MariaDB.
2. **AC-2 — Tâches de migration** : ligne à `docs/migrations-idempotence-audit.md` (P5 ; en-tête et `Total` passent de
   113 à 114, recomptés par `ls … | wc -l` et `grep -c '^| \`20'`) ; inspection des sites de
   `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` (P6), chaque site résolu par version ou gardé par une
   assertion, consignée au Dev Agent Record ; tri P7 (`every_data_backfill_migration_is_triaged` vert sans entrée :
   DDL seul) ; empreinte ajoutée à `crates/kesh-db/migrations.sha384` ; squash régénéré par
   `scripts/regen-test-schema.sh` ; `test_schema_guard.rs` vert.
3. **AC-3 — Sauvegarde et import** : trois entrées `Absence::Colonne("invoices", …)` à `ABSENCES_ADMISES_EPIC_37`
   (`backup.rs`, après l. 421), migration de la story ; une sauvegarde antérieure se réimporte, les trois colonnes à
   `NULL`. Une sauvegarde de cette version qui porte une facture liée se réimporte avec son lien (ordre des tables déjà
   bon : `leases` après `invoices` dans `TABLES_TO_TRUNCATE`). Test d'aller-retour.

### Dépôt

4. **AC-4 — Création d'un brouillon lié** : `invoices::create_for_lease(pool, acteur, new, lien, avertissements)`,
   `lien: LienDeBail { lease_id, period_start, period_end }`, qui écrit les trois colonnes **dans le même `INSERT`** et la
   même transaction que `create_avec_avertissements`. Le corps commun est factorisé (DRY) ; `create` et
   `create_avec_avertissements` gardent leur signature ; **`NewInvoice` ne change pas** (`kesh-seed` intact).
   **Isolation** : dans sa transaction, `create_for_lease` vérifie que le bail appartient à la société de la facture
   (`new.company_id`) ; sinon, `DbError::Invariant` (la clé étrangère ne le garantit pas). La route l'appelle sous
   `retry_on_deadlock`, comme `create_invoice` (l'insertion sur l'index unique peut s'interbloquer entre deux lots).
   L'entité `Invoice` gagne `lease_id`, `lease_period_start`, `lease_period_end` (ajoutées à `invoice_columns!`, seule
   liste **des colonnes SQL**) ; `invoice_snapshot_json` les porte (`leaseId`, `leasePeriodStart`, `leasePeriodEnd`),
   donc l'audit `invoice.created`. Autres sites de l'entité que les trois champs cassent, à traiter : la déstructuration
   exhaustive de `crates/kesh-api/src/services/factures.rs` l. 451 (outil MCP : trois champs en `_`, avec un commentaire
   comme l. 474-481, le service MCP n'étant pas modifié) ; les littéraux de test de `kesh-reconciliation/src/matching.rs`
   l. 361, `kesh-db/src/repositories/reconciliation.rs` l. 1611, `kesh-api/src/routes/invoice_email.rs` l. 1659 et
   `invoice_pdf_service.rs` l. 1562 et 1633 (liste à recompter au T2 par le compilateur).
5. **AC-5 — Doublon** : la violation de `uq_invoices_lease_period` se traduit en un refus typé du dépôt
   (`DbError` dédié, jamais un `500`), que la route range en `LEASE_PERIOD_ALREADY_INVOICED` (AC-9, rang 8). C'est ce
   refus, non la lecture préalable, qui tient deux lots lancés ensemble ; un test `kesh-db` **déterministe** le prouve :
   deux `create_for_lease` successifs sur le même (bail, période), sans lecture préalable, le second rend le refus typé.
6. **AC-6 — Lecture du mois** : une fonction du dépôt rend, pour une société et un 1er du mois, les factures liées à un
   bail de ce mois (`lease_id`, `id`, `status`, `invoice_number`), en une requête, filtrée par société (sous
   l'invariant de la période, AC-1).

### Cœur pur (`kesh-core/src/leases/`)

7. **AC-7 — Période, bail concerné, loyer** (fonctions pures, tests unitaires) :
   - `periode_du_mois(mois) -> (debut, fin)` : le 1er et le dernier jour du mois (doc-comment : l'invariant d'AC-1) ;
   - `bail_concerne(actif, debut_bail, fin_bail, periode) -> bool` : actif **et** entrée `<=` fin de période **et** (sans
     fin **ou** fin `>=` début de période). Un bail qui entre ou sort en cours de mois est concerné, pour le **mois
     entier** (D5) ;
   - `loyer_de_la_periode(lignes, debut_bail, periode)` : `rent_at` au **1er du mois** ; pour le mois d'entrée, au jour
     de l'entrée (avant lui, `rent_at` rend `None`) — Q3. Une ligne datée un 15 vaut le mois suivant (R531).
   - le format `JJ.MM.AAAA` des dates de la période (quatre langues).

### Préparer le lot

8. **AC-8 — `POST /api/v1/leases/invoices/prepare`**, corps `{ "month": "AAAA-MM" }` (mois illisible ou hors bornes →
   `400` global ; bornes : Q1). Rôles **Comptable** et **Administrateur** (`comptable_routes`, comme les écritures du
   bail) ; une clé API d'écriture y passe comme pour `POST /api/v1/invoices`. Réponse **200**
   `{ month, accepted: [...], failed: [...] }`. Les baux **non concernés** (archivés, à venir après le mois, terminés
   avant) n'apparaissent nulle part. Chaque bail concerné est traité **dans sa propre transaction** : un refus n'annule
   pas les autres.
9. **AC-9 — Ordre des contrôles d'un bail**, le premier refus est rendu dans `failed[]`
   (`{ leaseId, errorCode, details }`, identifiant métier, jamais un index ; `error_code` constante) :
   1. période déjà facturée — une facture du bail pour ce 1er, **quel que soit son statut** (brouillon, validée,
      annulée, annulée par un avoir : B6) → `LEASE_PERIOD_ALREADY_INVOICED`, `details { invoiceId, status,
      invoiceNumber }` ;
   2. locataire archivé → `LEASE_TENANT_ARCHIVED` (code existant) ;
   3. statut TVA au 1er du mois : `NonAssujetti { motif: AnneeNonReglee }` → `LEASE_VAT_YEAR_NOT_SET`,
      `details { year }`, **quel que soit le code, ou sans code** (Q-N6 ; Q8 pour le nom du code) ;
   4. bail codé : `premier_refus_de_fond(code, true, statut)` → le code de `RefusDeCodeDeVente::code`, `details
      { vatCodeId, reason }` (motif ou raison, valeurs de l'API existantes) ;
   5. bail codé : `taux_du_code` au 1er → `SansTaux` → `VAT_RATE_MISSING_AT_DATE` (code existant), `details { vatCodeId,
      category, date }` ;
   6. bail codé : `pre_passe_par_positions` sur une ligne (rang 1, crédit = loyer, compte du loyer, code) → le code du
      refus rendu ;
   7. préparation ordinaire des lignes (`sale_documents_vat::preparer_brouillon`, comme `create_invoice`) puis
      `ensure_rates_valid` au 1er (un code exclu suppose un taux de 0 % actif, R1956) → le code du refus
      (`VAT_RATE_NOT_VALID_AT_DATE`…) ;
   8. écriture (AC-4) ; doublon concurrent → `LEASE_PERIOD_ALREADY_INVOICED` **avec `details: null`** (AC-5 ; la
      facture gagnante n'est pas relue : l'état du mois la montre). Seul le rang 1 porte `details { invoiceId, status,
      invoiceNumber }`.
   Toute autre erreur propre au bail va dans `failed[]` ; seules restent globales 401, 403, 400 (corps illisible),
   500 (pool fermé, panique, I/O). **Mécanisme, un seul pour les deux lots** (AC-9 et AC-15) : un helper
   `refus_en_proposition(AppError) -> (code, details)` du module des routes du lot appelle `into_response()` et lit
   `error.code` et `error.details` du corps JSON — la table des codes reste celle d'`errors.rs`, sans seconde table. Un
   statut 5xx ne s'y lit pas : `DbError::ConnectionUnavailable` reste **global** ; toute autre panne de base d'un bail
   ou d'une facture devient un `DATABASE_ERROR` par le constructeur partagé — `reconciliation.rs` expose
   `pub(crate) fn database_error_details(context, err) -> (code, details)`, qu'appellent
   `database_error_failed_proposal` et le lot, si bien que le littéral reste unique ; le fichier des routes du lot
   s'ajoute à la liste `FICHIERS` de `tests/database_error_garde.rs`. Pas de `unreachable!()` dans un `match` sur les
   variantes.
10. **AC-10 — Le brouillon** : contact = locataire du bail ; date et échéance = le **1er du mois** (B4), quel que soit le
    délai de paiement du contact ; conditions de paiement vides (Q4) ; `VatRounding::POUR_UNE_PIECE_NEUVE` ; case
    d'autoliquidation `None` ; sans projet. **Une ligne** : désignation
    « `Loyer du 01.01.2027 au 31.01.2027 — <objet loué>` » dans la langue du document (`resolve_language`), **sans
    U+2068 ni U+2069** (retirées comme le libellé de `contacts.rs` l. 568-572 : la désignation est stockée dans
    `invoice_lines.description`, exportée et imprimée), quantité 1,
    prix = loyer de la période (AC-7), type de prix `net` (D2), compte = compte du loyer, code = celui du bail (code
    **saisi**) ou aucun ; taux : celui du code au 1er (`Taux` ou 0 pour `SansCategorie`), 0 % sans code. La période
    des colonnes est le mois entier, même pour un bail qui entre ou sort en cours de mois (Q7).
11. **AC-11 — `accepted[]`** : `{ leaseId, invoiceId, periodStart, periodEnd, rentAmount, warnings }` ; `warnings`
    reprend ceux de la préparation (`preparer_brouillon` : proposition non posée, taux du code, pays) et ajoute
    `LEASE_TENANT_ADDRESS_INCOMPLETE` (`details { contactId }`) quand le locataire n'a pas d'adresse structurée complète
    (NPA et localité, la règle de `adresse_complete`) : le brouillon est créé et reste validable en lot (la validation
    ne contrôle que la capacité des lignes, `routes/invoices.rs` l. 1314), son PDF sera refusé tant que l'adresse manque
    (F17 de la 80-1a) — Q9.
    Ordre de `accepted` et de `failed` : celui des baux par identifiant croissant.
12. **AC-12 — Relance** : relancer le lot du même mois ne prépare que les baux sans facture de la période ; les autres
    reviennent en `LEASE_PERIOD_ALREADY_INVOICED`, dans `failed[]`, à chaque relance (Q10). Un lot relancé pour un mois
    passé lit la fiche **telle qu'elle est** : locataire actuel (le locataire n'est pas daté, comme le code : R545), et un
    bail archivé depuis n'est plus concerné (Q11). Un brouillon effacé (Administrateur) libère sa période ; une facture
    dévalidée ne la libère pas (elle redevient brouillon, toujours liée). Un brouillon déjà préparé ne suit pas un
    changement ultérieur de la fiche (loyer, code, compte, locataire) — R1957.

### État du mois

13. **AC-13 — `GET /api/v1/leases/invoices?month=AAAA-MM`** (lecture, tous les rôles, comme `GET /api/v1/leases`) :
    pour chaque bail **concerné** (AC-7), `{ leaseId, objectLabel, contact { id, name }, invoice: null |
    { id, status, invoiceNumber } }`, plus, pour un bail sans facture, son `vatCodeIssue` jugé **au 1er du mois** par
    `lease_vat_code_issue` (la règle de la 80-1c, non réécrite). En tête de la réponse, **`vatYearNotSet: AAAA | null`** :
    l'année du 1er du mois quand le statut TVA à cette date est `NonAssujetti { motif: AnneeNonReglee }` (statut déjà lu
    pour les avertissements) — c'est le refus du rang 3 d'AC-9, qui vaut pour tous les baux, alors que
    `lease_vat_code_issue` ne le signale que pour un bail codé imposable (`kesh-core/src/leases/mod.rs` l. 489-496 et
    l. 506-510). Le filtre de société s'applique aux baux et aux factures lus. C'est l'aperçu dont la 80-2b a besoin
    (Q2, décidée) ; aucune simulation à blanc. **Ce que l'état du mois n'annonce pas** (limite assumée, écrite au
    manuel) : le locataire archivé, la catégorie sans taux à la date, le taux de 0 % inactif d'un code exclu, les refus
    de la pré-passe et l'adresse incomplète du locataire ; ils n'apparaissent qu'au compte rendu de la préparation.

### Valider en lot

14. **AC-14 — `POST /api/v1/leases/invoices/validate`**, corps `{ "invoiceIds": [..] }` (1 à 500 identifiants, doublons
    fusionnés ; vide, trop long ou illisible → `400` global). Rôles Comptable et Administrateur. Réponse **200**
    `{ accepted: [{ invoiceId, invoiceNumber, warnings }], failed: [{ invoiceId, errorCode, details }] }`. Les factures
    se traitent **par identifiant croissant**, qui est aussi l'ordre d'attribution des numéros et l'ordre des deux
    listes.
15. **AC-15 — Chaque facture** : introuvable dans la société → `INVOICE_NOT_FOUND` ; non liée à un bail →
    `LEASE_INVOICE_NOT_FROM_LEASE` (Q6) ; plus en brouillon → le code de `validate_invoice` (pas de second contrôle) ;
    sinon le contrôle de capacité du PDF puis `invoices::validate_invoice` sous `retry_on_deadlock`, **comme
    `validate_invoice_handler`** (factoriser, ne pas recopier). Chaque refus de la validation va dans `failed[]` avec
    son code d'API et ses détails — `VAT_CODE_REQUIRED` (avec ses `lines`), `FISCAL_YEAR_*` (exercice absent ou clos),
    numérotation, comptes désignés… ; l'avertissement `VAT_DOCUMENT_NOT_CODED` et les autres avertissements de la
    validation vont dans `warnings` de l'élément accepté (Q5). La traduction en (code, détails) passe par le helper
    `refus_en_proposition` et le constructeur partagé du `DATABASE_ERROR` décrits à AC-9, sans seconde table des codes.

### PDF et QR-facture

16. **AC-16 — Message de la QR** : une facture liée à un bail porte
    « `<préfixe> <numéro>, <période>` », la période par la clé `lease-qr-period-rent` (`$from`, `$to` en `JJ.MM.AAAA`),
    dans la langue du document, **en caractères ASCII seulement** (ni tiret demi-cadratin, ni point médian, ni marque
    d'isolation Fluent). **Le numéro ne se coupe jamais** : au-delà de 140 caractères, la période tombe d'abord, puis le
    préfixe se raccourcit comme aujourd'hui. Le rappel d'une telle facture garde « Rappel N de la facture X ». Une facture
    ordinaire est inchangée. Test borné : la plus longue des quatre langues, avec un numéro de longueur maximale
    (64 caractères, `20260416000001_invoices.sql` l. 19). Avec les catalogues réels, le message (~117 caractères) ne
    dépasse jamais 140 : la branche « la période tombe » se prouve par un **test unitaire** de la fonction, à préfixe ou
    numéro artificiellement longs. La fonction et ses tests vivent dans `kesh-api` (`invoice_pdf_service.rs`, module
    `#[cfg(test)]`), où est `qr_unstructured_message`.
17. **AC-17 — La désignation de la ligne** (AC-10) est la seule autre trace de la période sur le PDF ; aucun autre
    changement du PDF.

### API, textes, export

18. **AC-18 — Réponses des factures** : `InvoiceResponse` (détail, création, validation) porte `leaseId`,
    `leasePeriodStart`, `leasePeriodEnd` (`null` pour une facture ordinaire) — ajout, sans rupture. La liste des
    factures (`InvoiceListItemResponse`, `routes/invoices.rs` l. 614, autre structure) **ne change pas** : la 80-2b lit
    l'état du mois (AC-13). Export CSV `invoices` : trois colonnes ajoutées en fin de ligne (en-tête et test d'en-tête
    mis à jour). Guide de l'API (`docs/api-external.md`) : les trois routes (corps, réponses, codes de `failed[]`,
    `details` de chaque code — dont `null` pour le doublon concurrent —, rôles, borne de 500 factures par validation en
    lot, ordre par identifiant croissant), les trois champs, la contrainte d'unicité, les trois colonnes de
    `invoices.csv` à la liste du § export global, et la ligne « Fiches de bail » de la table des routes par domaine
    (l. 243) ; rien d'autre n'est réécrit dans ses passages de TVA (D6).
19. **AC-19 — Textes, quatre locales** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) : les **deux** clés
    que le serveur lit, `lease-invoice-line-rent` (désignation, `$from`, `$to`, `$object`) et `lease-qr-period-rent`.
    Les messages des codes neufs (`LEASE_PERIOD_ALREADY_INVOICED`, `LEASE_VAT_YEAR_NOT_SET` avec la phrase décidée « Réglez
    l'année TVA AAAA dans *Paramètres TVA*, puis relancez le lot. », `LEASE_INVOICE_NOT_FROM_LEASE`,
    `LEASE_TENANT_ADDRESS_INCOMPLETE`) **passent à la 80-2b**, qui les affiche : `failed[]` et `warnings` ne portent
    pas de message, et une clé sans demandeur dormirait au catalogue (`frontend/src/lib/shared/i18n-keys.test.ts`
    l. 2448-2455). Aucune chaîne en dur dans le code de production.

### Manuel

20. **AC-20 — Manuel de l'utilisateur** (`factures-recurrentes.tex`, `.tex` seulement, marqueurs `% R…` pris à la suite
    du plus grand du manuel — R1973 au 2026-12-25 —, recontrôlés à l'intégration) : une sous-section
    « Préparer les factures du mois » (`\label{sec:bail-lot}`), placée avant « Ce que la fiche ne fait pas ». Sa partie
    *mise en œuvre* nomme les routes et renvoie au guide de l'API ; les étapes de l'écran viendront avec la 80-2b, qui
    la réécrit. Règles à écrire, **chacune une fois** (ailleurs, renvoi) :
    - quels baux le lot prend (actifs, entrés au plus tard le dernier jour du mois, non terminés avant le 1er) ;
    - une facture par bail et par mois, en brouillon, datée du 1er, échéance le 1er ; conditions de paiement vides ;
    - la ligne : désignation avec la période et l'objet, loyer hors taxe, compte du loyer, code du bail ;
    - le loyer pris : celui du 1er du mois, ou du jour de l'entrée pour le mois d'entrée (complète R531) ;
    - mois d'entrée et de sortie facturés entiers : renvoi à R583 ;
    - période déjà facturée : relancer ne refait rien pour elle, quel que soit le statut de la facture ; elle revient au
      compte rendu à chaque relance, et ce n'est pas une erreur (Q10) ;
    - un lot relancé pour un mois passé prend le locataire actuel de la fiche (renvoi à R545 pour le code), et ne prend
      plus un bail archivé depuis (Q11) ;
    - un brouillon de loyer dont on change ensuite la date garde sa période ;
    - l'état du mois : les baux concernés, leur facture, l'avertissement du code et l'année TVA non réglée ; il
      n'annonce ni le locataire archivé, ni la catégorie sans taux, ni le taux de 0 % inactif, ni l'adresse incomplète,
      que seul le compte rendu de la préparation dit ;
    - période annulée par un avoir : reste facturée, à refaire à la main (B6) ;
    - un brouillon effacé (par un administrateur) libère sa période, une facture dévalidée non ;
    - un brouillon ne suit pas les changements de la fiche (renvoi à R1957) ;
    - refus du compte rendu, au tableau `keshrefus` : période déjà facturée, locataire archivé, année TVA non réglée
      (renvoi à R1955), code refusé à la date du loyer, catégorie sans taux à la date, taux de 0 % inactif ; et
      l'avertissement « adresse du locataire incomplète » (brouillon créé et validable, PDF refusé tant que l'adresse
      manque, Q9) ;
    - la validation en lot : chaque facture se valide ou est refusée seule ; les numéros s'attribuent par identifiant
      croissant des factures ; au plus 500 factures par validation (mise en œuvre, renvoi au guide de l'API) ;
      exercice de l'année à créer avant le lot de janvier ; `VAT_CODE_REQUIRED` d'un brouillon sans code (renvoi à
      R1949) ;
    - la période dans la QR-facture et sur la ligne ; le rappel n'en porte pas ;
    - le paiement reçu d'avance : compte « loyers reçus d'avance » (B5), une phrase ;
    - les droits : Comptable et Administrateur préparent et valident ; Consultation lit l'état du mois ; seul un
      administrateur efface un brouillon ;
    - les bornes du mois admis (selon la réponse à Q1).
    **R1964 réécrite** (l. 132), **dernière** phrase de l'élément remplacée par : « Le lot du mois applique cette règle : il ne prépare pas
    la facture d'un tel bail. La validation d'une facture saisie à la main ne la connaît pas encore. » **R531** (l. 72)
    complétée pour le mois d'entrée.
21. **AC-21 — Les phrases du lot déjà écrites** (tableau de l'état des lieux) sont **chacune** vraies au code livré,
    chacune couverte par un test cité au Dev Agent Record ; une phrase fausse se corrige dans la story.
22. **AC-22 — Manuel d'administration** : le compte du registre (`securite.tex` l. 156) suit `LIB_ROUTES` (deux routes
    tracées de plus : `prepare` `Traced, SansEcritureAuJournal` ; `validate` `Traced, Rejouee`), recompté par le test ;
    la sauvegarde d'avant la mise à jour est déjà écrite par la 80-1a pour cette release (vérifier, ne pas répéter).
    § « Passer à la 0.30.0 » de `mise-a-jour-de-kesh.tex`, que la 80-1a renvoie à la 80-2a : l. 83, « une migration »
    devient « deux migrations » ; l. 85, « La migration des baux » se réécrit — deux migrations, total recompté par
    `ls crates/kesh-db/migrations/*.sql | wc -l`, trois colonnes et une contrainte d'unicité sur `invoices`, aucune
    valeur réécrite, non breaking ; retour à la 0.29.0 : le SQL de l'en-tête des deux migrations, et une sauvegarde de
    la 0.30.0 refusée par la 0.29.x ; l. 89, « Pour les intégrations » : trois routes de plus, trois champs des
    factures, trois colonnes en fin de `invoices.csv`. Paragraphe « Compatibilité » de `sauvegarde-et-restauration.tex`
    (l. 811) relu : une sauvegarde de la 0.29.x s'importe, les trois colonnes à `NULL` ; ajouter la phrase si elle
    manque. Les migrations de TVA du contributeur qui entreront dans la même release se recomptent à l'intégration.

### Tests et mutations

23. **AC-23 — Tests rouges d'abord.** `kesh-core` : tests unitaires d'AC-7 (bornes : entrée le 1er, le 31, le dernier
    jour de février, sortie le 1er, la veille du 1er, sans fin). `kesh-api`, tests unitaires du module de
    `invoice_pdf_service.rs` : le message de la QR (AC-16), dont la branche « la période tombe » à entrée artificielle.
    `kesh-db` : migration (unicité, `CHECK` « trois colonnes ensemble », clé étrangère), `create_for_lease` (dont un
    bail d'une autre société → `Invariant`), doublon typé par deux `create_for_lease` successifs (AC-5), absences
    admises, aller-retour de sauvegarde. `kesh-api` : un fichier `tests/lease_invoices_e2e.rs` — chaque ligne d'AC-9
    (dont OPTION en TDFN refusé par le « 3 bis », année non réglée sans code, catégorie sans taux, période validée avec
    `details.status = "validated"` et `details.invoiceNumber`), AC-10 à AC-15 (dont la désignation lue en base, sans
    U+2068 ni U+2069, dans les quatre langues ; `vatYearNotSet` de l'état du mois), relance, deux préparations en
    parallèle (une seule facture ; **fumée**, la preuve déterministe est celle d'AC-5), rôles, **isolation par société**
    (deux sociétés : les baux de B n'entrent ni dans `prepare` ni dans l'état du mois de A ; `validate` d'une facture de
    B par A → `INVOICE_NOT_FOUND`), `failed[]` à 200. Les mutations ci-dessous rougissent chacune au moins un test
    (protocole de la 80-1b : appliquer, constater le rouge, restaurer, **toucher le fichier**) :
    - **M1** contrainte unique retirée de la migration (squash régénéré) → test `kesh-db` des deux `create_for_lease`
      successifs (AC-5) ;
    - **M2** appel de `premier_refus_de_fond` retiré → OPTION en TDFN prépare un brouillon ;
    - **M3** contrôle `AnneeNonReglee` retiré → bail sans code préparé en année non réglée ;
    - **M4** `SansTaux` non jugé → brouillon préparé ;
    - **M5** loyer pris au 1er pour le mois d'entrée → bail entré le 15 sans brouillon ou `Invariant` ;
    - **M6** `>=` changé en `>` dans `bail_concerne` (fin le 1er du mois) ;
    - **M7** bail archivé non filtré ;
    - **M8** période gardée avant le numéro à 140 caractères (numéro coupé) → test unitaire à entrée artificielle
      (AC-16) ;
    - **M9** `VAT_CODE_REQUIRED` de la validation rendu en erreur globale ;
    - **M10** `failed[]` identifié par la position au lieu de `leaseId` / `invoiceId` ;
    - **M11** contrôle de la période déjà facturée limité aux brouillons → la contrainte refuse encore l'écriture, mais
      le refus sort du rang 8 avec `details: null` ; le test exige `details.status = "validated"` et
      `details.invoiceNumber` ;
    - **M12** avertissement d'adresse incomplète retiré ;
    - **M13** filtre `company_id` retiré de la lecture des baux concernés → test d'isolation ;
    - **M14** contrôle `LEASE_INVOICE_NOT_FROM_LEASE` retiré → un brouillon saisi à la main validé par le lot ;
    - **M15** contrôle du locataire archivé (AC-9, rang 2) retiré → brouillon préparé pour un locataire archivé (si un
      autre contrôle le refuse quand même, le consigner : la mutation survit, et le rang 2 se justifie ou se retire).
24. **AC-24 — Recette visuelle** : aucun contrôle d'écran n'est touché ; le **PDF** change (ligne et QR). Captures, sur une
    base de démonstration, du PDF d'une facture de loyer validée (ligne et section de paiement) et d'une facture
    ordinaire (inchangée), dans `kesh-gate-logs/s80-2a/`, citées au Dev Agent Record et au prompt de revue.

## Tâches

- [ ] **T0 — Départ** (AC-1) : relire `git log` d'`epic/80-baux-loyers` et d'`origin/main`, lister les migrations de
  `main` et des branches d'epic ouvertes, fixer l'horodatage ; base `kesh_80_2a` jetable (`docs/testing.md`
  § *Base de dev jetable*). **Preuve du SQL de retour (AC-1, c), avant que la migration soit figée** : sur
  `kesh_80_2a`, appliquer le DDL de la migration, jouer le SQL de retour (retrait des deux `CHECK`, de la clé
  étrangère, de l'index, `DROP COLUMN` ×3), vérifier que `invoices` a retrouvé son schéma (`SHOW CREATE TABLE`
  comparé), puis réappliquer ; consigner les commandes et leur sortie au Dev Agent Record. Le SQL de l'en-tête est
  celui qui a tourné ; aucun commit de la migration avant cette preuve (P8 la fige ensuite).
- [ ] **T1 — Tests rouges** (AC-23) : `kesh-core` (AC-7), `kesh-api` unitaire (AC-16), `kesh-db` (AC-1, AC-3 à
  AC-6), `kesh-api` (`lease_invoices_e2e.rs`) ; commit « rouge ».
- [ ] **T2 — Migration et dépôt** (AC-1 à AC-6) : migration, P5, P6, P7, empreinte, squash ; entité `Invoice`,
  `invoice_columns!` et les autres sites de l'entité (AC-4), `create_for_lease` factorisé avec son contrôle de
  société, refus de doublon typé, lecture du mois ; `backup.rs` ; commit.
- [ ] **T3 — Cœur pur** (AC-7) : fonctions de `kesh-core/src/leases/`, documentées ; commit.
- [ ] **T4 — Préparer** (AC-8 à AC-12) : route, ordre des contrôles, brouillon, `FailedProposal` du lot, helper
  `refus_en_proposition` et constructeur partagé du `DATABASE_ERROR` (fichier ajouté à `FICHIERS` de la garde), montage
  dans `comptable_routes`, registre `audit_route_registry.rs` ; commit.
- [ ] **T5 — État du mois et valider en lot** (AC-13 à AC-15) : routes, factorisation avec `validate_invoice_handler`,
  registre ; commit.
- [ ] **T6 — QR et réponses** (AC-16 à AC-18) : `qr_unstructured_message` avec la période facultative, champs de
  `InvoiceResponse`, export CSV ; commit.
- [ ] **T7 — Textes** (AC-19) : deux clés, quatre catalogues ; commit.
- [ ] **T8 — Guide de l'API et manuel** (AC-18, AC-20 à AC-22) : `docs/api-external.md` ; sous-section du lot ;
  R1964 réécrite, R531 complétée ; chaque phrase du tableau recontrôlée ; `securite.tex` recompté ; § « Passer à la
  0.30.0 » de `mise-a-jour-de-kesh.tex` réécrit et « Compatibilité » relu (AC-22) ; **pas de PDF
  commité** ; PDF régénéré localement et aplati pour la relecture
  (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; commit.
- [ ] **T9 — Mutations et recette** (AC-23, AC-24) : M1 à M15 consignées ; captures du PDF ; commit.
- [ ] **T10 — Gates** : base remise à zéro, gate complet (`scripts/gate-ci.sh`, exception `kesh-db` : gate complet même
  en cours de boucle), contrôles frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build` : aucun fichier
  du frontend n'est touché, mais un catalogue l'est), E2E complet au dernier commit de code ; Dev Agent Record ; push de
  la branche `story/…`.

## Dev Notes

- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases `kesh_<clé>`.
- **Réutiliser, ne pas réécrire** : la règle du code TVA est dans `premier_refus_de_fond` et la pré-passe ; la
  proposition et le taux du code dans `preparer_brouillon` ; le contrôle des taux dans `ensure_rates_valid` ; la
  validation dans `invoices::validate_invoice` ; l'avertissement de l'état du mois dans `lease_vat_code_issue`. Le lot
  n'en recopie aucune : il les appelle dans l'ordre d'AC-9.
- **Pourquoi juger le code avant `preparer_brouillon`** : celle-ci ne contrôle ni l'assujettissement, ni la méthode
  (doc-comment l. 413-416 de `sale_documents_vat.rs`) ; la validation les juge, mais sans le « 3 bis ». Sans AC-9 (3 à 6),
  le lot préparerait le brouillon d'un bail que la fiche annonce « Kesh ne préparera pas la facture ».
- **Lectures groupées** : une lecture des baux concernés avec leur historique, une des codes de la société, une du
  statut TVA (une seule date : le 1er du mois), une des factures du mois (AC-6) ; puis une transaction par bail.
- **Concurrence** : la contrainte unique est le seul garde-fou ; la lecture préalable n'est qu'une politesse. Deux lots
  du même mois lancés ensemble donnent une facture par bail, l'autre lot rend `LEASE_PERIOD_ALREADY_INVOICED`.
- **Cas rares écrits, non codés** : un brouillon de loyer dont on change ensuite la date garde sa période (une phrase au
  manuel, AC-20) ; un code désactivé entre la préparation et la validation est refusé par la validation (rang 2), le
  compte rendu le dit ; un bail réactivé après un lot se prépare à la relance.
- **Angles morts assumés** (ni les comptes ni les données ne sont faussés ; on les traitera par une issue s'ils gênent
  à l'usage) :
  - *Robustesse du lot* : pas de plafond de baux par préparation, pas de délai global (aucun `TimeoutLayer` dans
    `kesh-api`) ; une panne au milieu du lot rend une erreur globale après des brouillons déjà créés. La relance
    complète le mois sans doublon (contrainte unique) : c'est le geste de reprise, que le guide de l'API dit.
  - *Rapprochement par contenance* : les dates de la période, dans le message de la QR, peuvent contenir un numéro de
    facture court et tout en chiffres (« 31 », « 2027 ») ; `reference_score` en ferait une fausse **proposition**,
    jamais une écriture (un appariement propose, il ne crée pas).
  - *Proposition sans taux* : pour un bail **sans code**, `preparer_brouillon` pose le code proposé même quand sa
    catégorie n'a pas de taux à la date (`sale_documents_vat.rs` l. 523, `TauxDuCode::SansTaux => true`), avec le seul
    avertissement `VAT_RATE_MISSING_AT_DATE`, alors que le même cas refuse un bail codé (AC-9, rang 5). C'est le
    comportement ordinaire d'une facture ; le brouillon se corrige avant la validation.
- **Rien sur `frontend/`** : la 80-2b emploiera les trois routes et les trois champs.
- **Recoupements** : `invoice_pdf_service.rs` est aussi touché par la story de #2218 (hors epic, même release) — se
  limiter à `qr_unstructured_message` et à son site d'appel ; `backup.rs`, `migrations.sha384`, `test-schema/`, l'audit
  d'idempotence et le compte du registre se recomptent à l'intégration (migrations de TVA du contributeur). **R1964
  réécrite** (« La validation d'une facture saisie à la main ne la connaît pas encore ») devient fausse si le
  raccord de l'Epic 86 (`option_en_tdfn` dans la validation) entre dans la même release : phrase à recontrôler à
  l'intégration. **Fiche 80-2b** : elle reprend les messages des quatre codes neufs (AC-19), dont la phrase décidée
  pour `LEASE_VAT_YEAR_NOT_SET`, et les affiche à partir de `errorCode` et `details` ; elle lit `vatYearNotSet` de
  l'état du mois (AC-13).
- **Phrases du manuel** : la sous-section du lot est neuve ; ne répéter aucune règle déjà écrite (renvoyer à R583, R1955,
  R1957, R1949).
- **Taille estimée** : une journée et demie d'agent (une migration, trois routes, des fonctions pures, une QR).

### Références

- Fichier d'epic : ligne de la 80-2a, § *La période dans la QR-facture*, § *Migrations*, § *Ce que chaque story porte
  au manuel*.
- Fiches : `80-1a-fiche-de-bail.md` (F17 : adresse du locataire), `80-1c-code-tva-du-bail.md` (Dev Notes, « Ce que la
  80-2a devra réécrire », « Phrases qui décrivent le lot »), `80-1b-fiche-de-bail-ecran.md` (protocole des mutations).
- `CLAUDE.md` : *Migration breaking policy* (P1 à P8), *Pattern batch*, *Toute règle visible s'écrit au manuel*, *Les cas
  rares s'écrivent*, *Recette visuelle*, *Base de gate*.

## Questions au Project Lead

*Choix de produit que l'epic ne tranche pas. Chacune porte une recommandation ; la fiche suit la recommandation en
attendant la réponse. Q2 à Q8 sont tranchées : § Décisions du Project Lead.*

- **Q1 — Quels mois le lot admet-il ?** R545 suppose qu'un mois passé se relance. *Recommandation* : tout mois passé
  (dans les bornes de date de Kesh), et au plus le **mois suivant** le jour de Zurich, pour qu'une faute de frappe ne
  prépare pas les factures de 2037. *Variante* : aucune borne future. *(Clarification en cours au 2026-12-25.)*
- **Q9 — Locataire sans adresse complète.** Le PDF d'une facture exige le NPA et la localité du locataire ; la
  validation, elle, ne les contrôle pas. *Recommandation* : le lot crée quand même le brouillon, avec l'avertissement
  `LEASE_TENANT_ADDRESS_INCOMPLETE` au compte rendu ; le brouillon reste validable en lot, et son PDF est refusé tant
  que l'adresse n'est pas complétée (AC-11). *Variante* : refuser le bail à la préparation (aucun brouillon tant que
  l'adresse manque).
- **Q10 — Un mois déjà facturé, à chaque relance.** Relancer le lot d'un mois fait revenir chaque bail déjà facturé
  avec le code `LEASE_PERIOD_ALREADY_INVOICED`. *Recommandation* : le garder dans la liste des refus (`failed[]`),
  comme le veut le patron des lots — chaque bail concerné a une réponse, rien n'est tu — ; l'écran de la 80-2b pourra
  les ranger à part, sous « déjà facturés », d'après le code ; le manuel dit que ce n'est pas une erreur. *Variante* :
  une troisième liste `alreadyInvoiced[]` dans la réponse, ou taire ces baux.
- **Q11 — Le locataire d'un mois passé.** Le locataire d'un bail n'est pas daté (comme son code, R545). *Recommandation* :
  un lot relancé pour un mois passé facture le **locataire actuel** de la fiche, et ne prend plus un bail archivé
  depuis ; le manuel le dit (AC-20). *Variante* : dater le locataire (un historique, une migration de plus), hors du
  périmètre de cette story.

## Décisions du Project Lead

*Réponses du 2026-12-25 aux questions de la rédaction ; la fiche les applique.*

- **Q2 — L'aperçu de la 80-2b** : recommandation acceptée. La 80-2a livre la lecture de l'état du mois (AC-13), sans
  simulation à blanc ; l'aperçu montre les baux concernés et leur avertissement, puis le compte rendu de la
  préparation. *Précision de la passe de validation 1* : l'état du mois porte aussi l'année TVA non réglée
  (`vatYearNotSet`), le seul refus qui vaut pour tous les baux ; il **n'annonce pas** le locataire archivé, la
  catégorie sans taux à la date, le taux de 0 % inactif d'un code exclu, les refus de la pré-passe ni l'adresse
  incomplète — ils ne se voient qu'au compte rendu de la préparation, ce qu'implique le refus de la simulation à
  blanc. Le manuel le dit (AC-20).
- **Q3 — Le loyer du mois d'entrée** : recommandation acceptée — le loyer du jour de l'entrée, et R531 complétée.
  Le Project Lead veut en outre le **prorata d'un mois partiel** : il arrive par la **80-2c** ; la 80-2a facture le mois
  entier (D5). *Proposition de l'orchestrateur, non encore confirmée* : les trois stories (80-2a, 80-2b, 80-2c)
  sortent dans la même release.
- **Q4 — Échéance et conditions de paiement** : recommandation acceptée — conditions de paiement vides, le délai par
  défaut du contact ignoré.
- **Q5 — `VAT_DOCUMENT_NOT_CODED`** : recommandation acceptée — `VAT_CODE_REQUIRED` dans `failed[]`,
  `VAT_DOCUMENT_NOT_CODED` dans les `warnings` de la facture acceptée.
- **Q6 — Validation en lot réservée aux factures de loyer** : recommandation acceptée (`LEASE_INVOICE_NOT_FROM_LEASE`).
- **Q7 — Période d'un bail qui sort en cours de mois** : recommandation acceptée — la période et la désignation
  disent le mois entier, comme le montant ; le **prorata** arrive par la **80-2c**, comme pour Q3. Conséquence :
  l'invariant « `lease_period_start` est le 1er du mois » est tenu par le code de la 80-2a, non par un `CHECK`, et la
  80-2c qui daterait autrement une période doit rétablir la garde par mois (AC-1).
- **Q8 — Code de l'année TVA non réglée** : recommandation acceptée — `LEASE_VAT_YEAR_NOT_SET`, `details { year }`.

## Notes de version

- **Factures de loyer du mois** : pour un mois donné, Kesh prépare le brouillon de la facture de loyer de chaque bail
  actif — une seule par bail et par mois, datée du 1er —, puis les valide en lot ; chaque facture refusée l'est seule,
  avec sa raison. La période figure sur la ligne et dans le message de la QR-facture. *(Par l'API ; l'écran suit dans
  la même version.)*
- **Guide de l'API** : trois routes neuves (`/api/v1/leases/invoices`, `…/prepare`, `…/validate`) ; les factures portent
  `leaseId`, `leasePeriodStart`, `leasePeriodEnd` (ajout, sans rupture).
- **Migration** (non breaking) : trois colonnes et une contrainte d'unicité sur `invoices`. Sauvegarde complète d'avant la
  mise à jour obligatoire (base, `.keshbackup`, dossier des documents), en tête des notes de la release.

## Change Log

- 2026-12-25 — Fiche rédigée (`bmad-create-story`, Opus 5.5), sur `epic/80-baux-loyers` à `6b8bee642`. Quatre modules,
  24 critères, 11 tâches (T0 à T10), 12 mutations, 8 questions au Project Lead. Validation à lancer.
- 2026-12-25 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Décompte : CRITICAL 0, HIGH 0, MEDIUM 9, LOW 14 (23). Chaque prémisse relue au code avant correction ; aucune
  réfutée, aucun faux positif. **MEDIUM, tous corrigés** : M1 manuel d'administration « Passer à la 0.30.0 » ajouté à
  AC-22 et T8 ; M2 preuve déterministe du doublon (AC-5, mutation M1 réorientée, M11 réécrite, `details: null` au
  rang 8) ; M3 désignation sans U+2068 / U+2069 (AC-10, AC-23) ; M4 mécanisme `refus_en_proposition` et constructeur
  partagé du `DATABASE_ERROR` (AC-9, AC-15, T4) ; M5 isolation par société (AC-4, AC-6, AC-13, AC-23, mutation M13) ;
  M6 `vatYearNotSet` à l'état du mois et limite écrite (AC-13, AC-20, décision Q2 précisée sans la changer) ; M7 les
  messages des quatre codes passent à la 80-2b (AC-19) ; M8 `CHECK` nommés, SQL de retour complet et **éprouvé au T0**
  avant que la migration soit figée ; M9 cinq règles ajoutées à AC-20, ordre par identifiant croissant à AC-14.
  **LOW** (14) : dix corrigés (L1 citations, L2 lieu des tests de la QR, L3 liste des factures inchangée, L4 sites de
  l'entité, L6 invariant de la période écrit sans `CHECK`, L7 test unitaire de la mutation M8, L8 recoupement R1964 et
  Epic 86, L9 notes de version, L12 guide de l'API, L13 mutations M14 et M15) ; L5 en partie corrigé
  (`retry_on_deadlock` à AC-4) et en partie écrit en angle mort assumé (plafond, délai, panne au milieu) ; deux écrits
  en angles morts assumés (L11 rapprochement par contenance, L14 proposition sans taux) ; L10 devenu trois questions
  (Q9, Q10, Q11). **Décisions du Project Lead du 2026-12-25** portées : Q2 à Q8 acceptées,
  prorata par la 80-2c (Q3, Q7) ; Q1 reste ouverte. Décomptes après la passe : quatre modules (plus du code de test
  dans `kesh-reconciliation`), 24 critères, 11 tâches (T0 à T10), 15 mutations (M1 à M15), 4 questions ouvertes (Q1,
  Q9, Q10, Q11), 7 décisions (Q2 à Q8). Passe 2 à lancer (modèle différent).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
