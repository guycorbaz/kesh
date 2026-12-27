# Story 80-4a : immeubles et objets, serveur

Status: done

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `9ac3502c0`. Sources : le
fichier d'epic (§ 80-4a et § « La migration non publiée, récrite sur place »), le modèle de données
(`modele-baux-charges.md`, § 4.1, § 5.4), le code relu à cette tête.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au
tag). Branche : `story/80-4a-immeubles-objets-serveur`, partie de `epic/80-baux-loyers`. **Migration** : aucune neuve ;
`20261224000002_leases.sql`, non publiée, est **récrite sur place** (première fois). Dépend de : rien. Bloque : 80-4b,
80-4c.

## Ce qui est déjà décidé

- **D1 — Un immeuble réunit des objets** (décision du Project Lead du 2026-12-26). Un objet a une surface et un volume,
  tous deux facultatifs. Il peut exister sans bail (prêté, vide).
- **D2 — Les places de parc se décrivent dans l'objet** (`description`) ; pas de table ni de compteur.
- **D3 — Deux tables neuves** : `buildings`, `building_units` (modèle, § 4.1). Elles entrent dans la migration des baux,
  avant `leases`, qui ne change pas encore : l'ancienne fiche garde son libellé et son adresse jusqu'à la 80-4b.
- **D4 — Effacement** (modèle, § 5.4) : un immeuble ou un objet cité nulle part s'efface ; sinon, il s'archive.
- **D5 — Aucune case « chauffé »**, aucune colonne de hauteur : hors du modèle.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux inscrire mes immeubles et les objets qu'ils contiennent, loués ou non,
afin que mes baux, puis mes décomptes de charges, désignent toujours le même objet.

## État des lieux (relu au code le 2026-12-26, `9ac3502c0`)

### La migration

- `crates/kesh-db/migrations/20261224000002_leases.sql` : `leases` et `lease_rents`, plus un en-tête qui porte la
  politique et le SQL de retour. C'est la dernière des **113** migrations. Son empreinte est à la ligne `20261224000002`
  de `crates/kesh-db/migrations.sha384`, contrôlée par `crates/kesh-db/tests/test_schema_guard.rs`. Le squash
  `crates/kesh-db/test-schema/` se régénère par `scripts/regen-test-schema.sh`, jamais à la main.
- `docs/migrations-idempotence-audit.md` : « Table d'audit (113 migrations) » et la ligne de `20261224000002_leases.sql`.
  Une récriture **ne change pas** le décompte.
- `crates/kesh-db/tests/migrations_upgrade_path.rs` : `assert_eq!(total, 113)` et la fenêtre `total - 79` — inchangés.

### Les patrons à suivre

- Entité et dépôt : `crates/kesh-db/src/entities/lease.rs`, `crates/kesh-db/src/repositories/leases.rs` (`create`,
  `find_by_id`, `list_by_company`, `update`, `is_no_op_change`, `archive`, `reactivate`, `snapshot_json`, `audit_in_tx`).
- Routes : `crates/kesh-api/src/routes/leases.rs` ; montage dans `crates/kesh-api/src/lib.rs`, écritures dans
  `comptable_routes`, lectures avec les `GET` ouverts à tout rôle.
- Refus typés : `LeaseError` et `lease_error_response` (`crates/kesh-api/src/errors.rs`) ; `LeaseRefusal`
  (`crates/kesh-db/src/errors.rs`). Violation d'unicité : `DbError::UniqueConstraintViolation`, message `1062` — le
  message porte le nom de la contrainte, patron `LEASE_RENT_DATE_DUPLICATE`. Refus d'effacer un élément employé :
  `VAT_CODE_IN_USE` (`errors.rs`).
- Audit : `crates/kesh-api/src/audit_labels.rs` (entité `lease`, actions `lease.*`), gardes
  `tests/audit_label_registry.rs` (dont `SITES_INDIRECTS`, à compléter si l'action se choisit par un ternaire, comme dans
  `set_active` des baux) et `tests/audit_route_registry.rs` (`LIB_ROUTES`) ; le manuel porte « 191 des 199
  routes à verbe mutant » (`docs/manual/fr/chapitres/administration/securite.tex`), lu par
  `le_manuel_dit_le_compte_du_registre`.

### Sauvegarde, import, export

- `crates/kesh-db/src/backup.rs` : `TABLES_TO_TRUNCATE` (ordre enfants → parents : `invoices`, `lease_rents`, `leases`…),
  `ABSENCES_ADMISES_EPIC_37` (dernières entrées : les deux tables des baux), garde
  `absences_admises_epic_37_sont_gardees`.
- `crates/kesh-api/src/exports/global.rs` : `TABLES_EXPORTEES`, `lire!`, `push_csv!`, garde
  `export_couvre_toutes_les_tables` (elle cherche les tables orphelines, elle ne compte rien) ; `exports/csv_tables.rs`
  : `serialize_leases_csv` (patron).
- Tests qui énumèrent les tables : `kesh-api/src/pre_upgrade_backup/tests.rs` (`TABLES_EN_ATTENTE`),
  `kesh-api/tests/admin_full_export_e2e.rs` (55 fichiers `ndjson`), `admin_full_import_e2e.rs`, `exports_global_e2e.rs`,
  `onboarding_audit_e2e.rs` (`EMPTY_BEFORE_RESET`), `textes_coherents.rs`. La garde des décimales
  d'`exports_global_e2e.rs` compte les colonnes `DECIMAL` exportées, `(52, 33, 16, 3)`, puis `verifiees` à 52, et cherche
  chaque colonne **par son nom** dans l'en-tête du CSV : `floor_area` et `volume` les portent à `(54, 33, 18, 3)` et 54.
- Texte de l'écran d'export : clé `export-global-content-includes` des quatre catalogues, et son repli dans
  `frontend/src/routes/(app)/export/+page.svelte`. Il ne porte **plus de nombre de tables** (écart avec l'epic, plus bas).

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core` (règles pures de saisie), `kesh-db`, `kesh-api`, `kesh-i18n`. Le repli de l'écran d'export
(`frontend/…/export/+page.svelte`) est une chaîne qui doit rester égale au catalogue : déclaré ici, il n'est pas un écran
de la story. Toute autre modification de production hors de ces modules se déclare au Project Lead avant d'être faite.

## Critères d'acceptation

Les noms de codes, de routes et de clés sont des propositions de la fiche ; un nom changé se change partout.

### Base

1. **AC-1 — Contrôle préalable, levé** (Q1) : la migration n'est ni dans `main` ni dans aucun tag. Le T0 rejoue les deux
   commandes de Q1 et consigne leur sortie ; si l'une rend quelque chose, la migration ne se récrit pas.
2. **AC-2 — Tables.** `20261224000002_leases.sql` crée, **avant** `leases` :
   - `buildings` : `id`, `company_id BIGINT NOT NULL` (`fk_buildings_company`, `RESTRICT`), `name VARCHAR(150) NOT NULL`,
     `address VARCHAR(500) NULL`, `active BOOLEAN NOT NULL DEFAULT TRUE`, `version`, `created_at`, `updated_at` ;
     `uq_buildings_company_name (company_id, name)` ; `chk_buildings_name_not_empty` ;
   - `building_units` : `id`, `building_id BIGINT NOT NULL` (`fk_building_units_building`, `RESTRICT`),
     `label VARCHAR(150) NOT NULL`, `unit_usage VARCHAR(16) NOT NULL DEFAULT 'dwelling'` (`chk_building_units_usage`,
     comparé en binaire, `CHECK (BINARY … IN (…))`, comme `chk_invoice_lines_line_type` : `dwelling`, `commercial`,
     `annex`, `other`), `description VARCHAR(500) NULL`, `floor_area DECIMAL(9,2) NULL` et `volume DECIMAL(10,2) NULL`
     (`chk_building_units_floor_area`, `chk_building_units_volume` : nuls ou `> 0`), `active`, `version`, `created_at`,
     `updated_at` ; `uq_building_units_building_label (building_id, label)` ; `chk_building_units_label_not_empty`.

   La colonne `usage` du modèle se nomme **`unit_usage`** : `USAGE` est un mot réservé de MariaDB (erreur
   1064 constatée sur la 10.11.19) ; un nom sans guillemets obligatoires évite l'oubli. L'API garde `usage`. `leases` et
   `lease_rents` : inchangées.
3. **AC-3 — En-tête.** Il dit la récriture et sa date, la nature (création seule, non breaking, `min_required` 0.17.6,
   DDL seul), et le SQL de retour dans cet ordre : `lease_rents`, `leases`, `building_units`, `buildings`, puis la ligne
   de `_sqlx_migrations`. **Ce SQL a tourné** (T0) avant le commit de la migration : sur une base montée par toutes les
   migrations, puis défaite, le schéma (`mariadb-dump --no-data`) est **égal** à celui d'une base arrêtée à la migration
   précédente.
4. **AC-4 — Suites de la migration.** Empreinte recalculée, squash régénéré, `test_schema_guard.rs` vert ; ligne d'audit
   récrite (quatre tables), décomptes inchangés ; sites de P6 (`grep -rn "migrations.len()\|apply_migrations_up_to"
   crates/`) relus, sans changement attendu ; P7 : DDL seul, aucune entrée de registre.
5. **AC-5 — Bases persistantes.** Le Dev Agent Record nomme les bases recréées (celle de la story, celle de l'E2E) et
   le rapport final demande à l'orchestrateur de recréer les autres (base de développement, places de gate,
   installations de démonstration de la branche).

### Règles et dépôt

6. **AC-6 — Règles de saisie** (`kesh-core/src/buildings/`, pures) : nom et libellé, espaces de bord retirés, de 1 à 150
   caractères, dont un visible au moins (`kesh_core::text::is_invisible`) ; adresse et description, 500 au plus, vides → `NULL` ; surface `> 0`, au plus 9 999 999.99, deux décimales
   au plus ; volume `> 0`, au plus 99 999 999.99, deux décimales au plus ; usage dans la liste. Refus :
   `BUILDING_FIELD_INVALID` et `BUILDING_UNIT_FIELD_INVALID`, `400`, `details { field }`. Les décimales se jugent sur la
   valeur (`"85.500"` vaut deux décimales), comme les loyers.
7. **AC-7 — Unicité.** Un nom déjà pris dans la société → `409 BUILDING_NAME_TAKEN` ; un libellé déjà pris dans
   l'immeuble → `409 BUILDING_UNIT_LABEL_TAKEN` ; `details { field }`. La **contrainte de la base** décide, archivés
   compris ; aucune lecture préalable. L'égalité est celle de la collation `utf8mb4_unicode_ci` : ni la casse ni les
   accents ne distinguent deux noms.
8. **AC-8 — Appartenance.** Un objet n'a pas de `company_id` : toute lecture ou écriture d'un objet passe par une
   jointure sur `buildings.company_id`. Une fonction du dépôt porte cette jointure une seule fois. Un immeuble ou un objet
   d'une autre société rend `404` sur toutes les routes. La jointure se lit **sans verrou** ; seule la ligne de l'objet,
   ou celle de l'immeuble, se verrouille ensuite par son identifiant — jamais par une jointure verrouillante, qui
   prendrait les deux dans l'ordre du plan. À la modification et à la réactivation d'un objet, `active` de l'immeuble se
   lit lui aussi **sans verrou** : un archivage de l'immeuble au même instant peut passer entre les deux, course bénigne
   et assumée ; le prendre après l'objet s'interbloquerait avec l'effacement de l'immeuble.
9. **AC-9 — Version.** Verrou optimiste comme les baux : version périmée → `409 OPTIMISTIC_LOCK_CONFLICT`, même à corps
   identique ; un `PUT` sans changement n'écrit rien, ni version ni audit.
10. **AC-10 — Archiver et réactiver.** Un élément archivé ne se modifie pas : `409 BUILDING_ARCHIVED` ou
    `BUILDING_UNIT_ARCHIVED` ; réactiver un élément actif : `409 BUILDING_NOT_ARCHIVED` ou `BUILDING_UNIT_NOT_ARCHIVED`.
    Archiver un immeuble **ne touche pas** ses objets ; un objet est « disponible » si lui et son immeuble sont actifs.
    On n'ajoute, ne modifie ni ne réactive aucun objet d'un immeuble archivé : `409 BUILDING_ARCHIVED`.
11. **AC-11 — Effacer.** Un immeuble qui a au moins un objet, archivé compris : `409 BUILDING_IN_USE`,
    `details { unitCount }`. Un immeuble sans objet et un objet s'effacent, avec leur audit. **Le refus d'un objet cité
    par un bail vient à la 80-4b**, avec `leases.unit_id` : ici, aucune table ne cite un objet. **Un seul mécanisme**
    contre la course : l'effacement prend l'immeuble `FOR UPDATE`, puis compte ses objets par une **lecture
    verrouillante** (une lecture d'existence faite avant le verrou a déjà ouvert l'instantané, un compte simple
    manquerait un objet validé pendant l'attente) ; la création d'un objet lit
    son immeuble `LOCK IN SHARE MODE` (elle y juge aussi `active`, AC-10) et rend `404` s'il a disparu. La clé
    `RESTRICT` reste en base, sans traduction : ce verrou la rend inatteignable.

### Routes, audit

12. **AC-12 — Routes**, montants et mesures en chaînes décimales :

    | Route | Rôle | Réponse |
    |---|---|---|
    | `GET /api/v1/buildings?includeArchived=` | tout rôle | les immeubles, triés par nom, avec `unitCount` |
    | `GET /api/v1/buildings/{id}` | tout rôle | l'immeuble et ses objets, archivés compris, triés par libellé |
    | `POST /api/v1/buildings`, `PUT …/{id}`, `PUT …/{id}/archive`, `PUT …/{id}/reactivate`, `DELETE …/{id}` | Comptable, Administrateur | `201`, `200`, `200`, `200`, `204` |
    | `GET /api/v1/building-units?available=` | tout rôle | tous les objets, avec leur immeuble ; `available=true` : les seuls disponibles (sélecteur du bail) |
    | `POST /api/v1/buildings/{id}/units` | Comptable, Administrateur | `201` |
    | `PUT /api/v1/building-units/{id}`, `…/archive`, `…/reactivate`, `DELETE …/{id}` | Comptable, Administrateur | `200`, `200`, `200`, `204` |

    *Corps* : immeuble `{ name, address }` ; objet `{ label, usage, description, floorArea, volume }` (`usage` :
    `dwelling` par défaut) ; `version` en plus au `PUT`, seule à l'archivage et à la réactivation. *Réponses* : immeuble
    `{ id, name, address, active, unitCount, version, createdAt, updatedAt }`, `unitCount` comptant **tous** les objets,
    archivés compris ; la fiche d'un immeuble (`GET …/{id}`) y ajoute `units: [objet…]` ; objet
    `{ id, building: { id, name, active }, label, usage, description, floorArea, volume, active, version, createdAt, updatedAt }`. La liste des immeubles n'a que les actifs, sauf `includeArchived=true`.

    Listes non paginées : une société a quelques dizaines d'objets (angle mort assumé). Consultation : `403` sur les
    écritures ; clé d'API de lecture : `403 API_KEY_READ_ONLY` ; clé d'écriture : comme un comptable. L'immeuble d'un
    objet ne se change pas. `DELETE` reçoit la version dans son
    corps, `{ "version" }`, et se rejoue sur interblocage, comme `delete_vat_code` (`routes/vat_codes.rs`).
13. **AC-13 — Audit.** Entités `building` et `building_unit` ; actions `building.created`, `.updated`, `.archived`,
    `.reactivated`, `.deleted` et les cinq mêmes pour `building_unit`. L'instantané d'un objet porte le nom de son
    immeuble. Libellés dans les quatre catalogues (patron `audit-log-entity-lease`, `audit-log-action-lease-*`).
    `LIB_ROUTES` reçoit les **dix** routes mutantes ; les totaux et la phrase du manuel se recomptent par le test.

### Sauvegarde, import, export

14. **AC-14 — Sauvegarde et import.** `building_units`, puis `buildings`, dans `TABLES_TO_TRUNCATE`, **après `leases`** et
    avant `companies` ; deux `Absence::Table` à `ABSENCES_ADMISES_EPIC_37`, migration `20261224000002`. Une sauvegarde de
    la dernière version publiée s'importe, les quatre tables vides ; une sauvegarde qui porte un immeuble et un objet
    revient à l'identique (aller-retour) ; la remise à zéro d'une installation vide les deux tables. `TABLES_TO_TRUNCATE`
    et les fichiers `ndjson` de la sauvegarde passent de 55 à **57**.
15. **AC-15 — Export.** `buildings.csv` et `building_units.csv` (toutes les colonnes, sous leur nom et dans l'ordre de la
    table : l'en-tête dit `unit_usage`, seul le JSON de l'API dit `usage`), archivés compris, **bornés à la société**, les
    objets par jointure sur `buildings`, les quatre textes libres (`name`, `address`, `label`,
    `description`) neutralisés par `txt` ou `fmt_opt_str`, chacun prouvé par un test. `TABLES_EXPORTEES` passe de 41 à
    **43** ; `export-global-content-includes` nomme les immeubles et les objets, quatre locales et repli.

### Textes et documents

16. **AC-16 — Catalogues.** Messages des refus d'AC-6, AC-7, AC-10 et AC-11, libellés d'audit : quatre locales, aucune
    chaîne en dur ; clés ajoutées à la liste de `crates/kesh-api/tests/textes_coherents.rs`, comme celles des baux.
17. **AC-17 — Guide de l'API** (`docs/api-external.md`) : section « Immeubles et objets » (routes, corps, refus et leurs
    `details`, droits, collation), ligne à la table des routes par domaine, deux fichiers au § de l'export global.
18. **AC-18 — Manuel.** Voir la tâche T7 : chaque règle visible y figure une fois.

## Tests et mutations

Tests rouges d'abord. Noms proposés :

- `kesh-core`, `buildings/tests.rs` : `nom_vide_ou_blanc_refuse`, `nom_de_151_caracteres_refuse_150_accepte`,
  `surface_nulle_negative_ou_a_trois_decimales_refusee`, `volume_hors_bornes_refuse`, `usage_inconnu_refuse`.
- `kesh-db`, `tests/buildings_repository.rs` : `creation_et_lecture`, `deux_immeubles_de_meme_nom_refuses`,
  `meme_nom_dans_deux_societes_accepte`, `meme_libelle_dans_deux_immeubles_accepte`,
  `nom_d_un_archive_reste_pris`, `immeuble_avec_objet_ne_s_efface_pas`, `objet_d_une_autre_societe_introuvable`,
  `objet_dans_un_immeuble_archive_refuse` (ajout, modification et réactivation),
  `put_sans_changement_n_ecrit_rien`, `check_de_la_base_refuse_une_surface_nulle` (insertion SQL directe).
- **Concurrence**, `kesh-db`, déterministe (patron `criteres_du_compte_lus_sous_verrou`, `tests/leases_repository.rs`) :
  `creer_un_objet_attend_l_effacement_de_l_immeuble` — une première transaction tient l'immeuble `FOR UPDATE` et l'a
  effacé sans valider ; la création est lancée, on constate qu'elle attend, on valide, on exige `NotFound`. Pas de test de
  deux noms créés ensemble : sans lecture préalable (AC-7), `deux_immeubles_de_meme_nom_refuses` exerce déjà la
  contrainte.
- `kesh-api`, `tests/buildings_e2e.rs` : chaque ligne d'AC-12 avec ses droits et clés d'API, chaque refus avec code et
  `details`, l'isolation par société, l'audit de chaque action, le corps illisible (`400`).
- Sauvegarde et export : `full_import_of_a_backup_without_buildings_leaves_them_empty`,
  `full_import_round_trip_keeps_buildings_and_units` (`admin_full_import_e2e.rs`) ;
  `export_global_immeubles_et_objets_scopes_par_societe` (`exports_global_e2e.rs`, deux sociétés, un objet chacune, patron
  `export_global_baux_et_loyers_scopes_par_societe`) ; à côté de `serialize_leases_csv_neutralise_le_libelle_de_l_objet`
  (`exports/csv_tables.rs`), `serialize_buildings_csv_neutralise_nom_et_adresse` et
  `serialize_building_units_csv_neutralise_libelle_et_description` ; et les énumérations de l'état des lieux.

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | `uq_buildings_company_name` retirée | `deux_immeubles_de_meme_nom_refuses` |
| M2 | filtre de société retiré de la jointure d'un objet | `objet_d_une_autre_societe_introuvable` |
| M3 | contrôle « l'immeuble a des objets » retiré | `immeuble_avec_objet_ne_s_efface_pas` |
| M4 | `building_units` retirée de `ABSENCES_ADMISES_EPIC_37` | import d'une sauvegarde antérieure |
| M5 | `building_units` retirée de `TABLES_EXPORTEES` | `export_couvre_toutes_les_tables` |
| M6 | contrôle de l'immeuble archivé retiré, un geste après l'autre (création, modification, réactivation d'un objet) | `objet_dans_un_immeuble_archive_refuse` |
| M7 | jointure sur `buildings.company_id` retirée de la lecture d'export des objets | `export_global_immeubles_et_objets_scopes_par_societe` |
| M8 | lecture partagée de l'immeuble rendue simple à la création d'un objet | `creer_un_objet_attend_l_effacement_de_l_immeuble` |
| M9 | neutralisation retirée d'un texte libre des deux CSV, un après l'autre | `serialize_buildings_csv_neutralise_nom_et_adresse`, `serialize_building_units_csv_neutralise_libelle_et_description` |

## Tâches

- [x] **T0 — Départ** : relire `git log` de l'epic et de `main` ; AC-1 (preuve de Q1 rejouée) ; base `kesh_80_4a`
  jetable (`docs/testing.md`, § *Base de dev jetable*) ; jouer le DDL et le SQL de retour, comparer les schémas (AC-3),
  rejouer.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Migration et ses suites** (AC-2 à AC-5) ; commit.
- [x] **T3 — Cœur et dépôt** (AC-6 à AC-11) ; commit.
- [x] **T4 — Routes, refus, audit** (AC-12, AC-13, AC-16) ; commit.
- [x] **T5 — Sauvegarde, import, export** (AC-14, AC-15) ; commit.
- [x] **T6 — Guide de l'API** (AC-17) ; commit.
- [x] **T7 — Manuel** (`.tex` seulement, jamais de PDF commité ; marqueurs `% R…` à la suite du plus grand du manuel,
  recompté). L'écran arrive avec la 80-4c : les règles se posent dans une sous-section courte « Immeubles et objets » de
  `factures-recurrentes.tex`, que la 80-4c réécrit autour de l'écran. **Chaque règle, une fois** :
  - un immeuble réunit des objets ; un objet peut n'avoir aucun bail (vide, prêté) ;
  - le nom d'un immeuble est unique dans la société, le libellé d'un objet unique dans son immeuble, archivés compris,
    sans distinguer majuscules ni accents ;
  - surface et volume sont facultatifs, supérieurs à zéro, deux décimales au plus ; longueurs maximales ;
  - quatre usages offerts (logement, local commercial, annexe, autre) ; l'usage ne change aucun calcul ; les places de
    parc se décrivent dans l'objet ;
  - un immeuble qui a des objets, même archivés, ne s'efface pas : on l'archive ; un objet s'efface (la 80-4b ajoute :
    sauf s'il est cité par un bail) ; un élément archivé ne se modifie pas, on le réactive ; un élément actif ne se
    réactive pas ;
  - l'immeuble d'un objet ne se change pas ;
  - archiver un immeuble ne touche pas ses objets, mais aucun n'est plus proposé ; on n'y ajoute, n'y modifie et n'y
    réactive aucun objet tant qu'il est archivé ;
  - Comptable et Administrateur créent, modifient, archivent et effacent ; Consultation et une clé d'API en lecture
    lisent ;
  - tableau `keshrefus` de la sous-section : nom ou libellé pris, champ hors bornes, immeuble qui a des objets, élément
    archivé, élément actif à réactiver ;
  - l'export et la sauvegarde portent les deux tables : `exports-de-souverainete.tex` (deux fichiers, liste « Baux » ;
    immeubles et objets à la phrase R004 des éléments archivés ; surface et volume à celle des colonnes à deux
    décimales) ;
  - administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 » (« crée deux tables » → quatre, et les routes
    neuves au paragraphe des intégrations) ; `sauvegarde-et-restauration.tex`, § « Compatibilité » (« ajoute deux
    tables » → quatre) ; `securite.tex` : compte du registre, et immeubles et objets aux rôles Comptable et Consultation.
- [x] **T8 — Mutations** M1 à M9 consignées ; commit.
- [ ] **T9 — Gates** : base remise à zéro, gate complet, contrôles du frontend (un catalogue et un repli changent), E2E
  complet au dernier commit de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Recette visuelle** : le seul texte d'écran touché est la phrase de l'export ; une capture suffit.
- **Compteurs** : `sitesTotal` de `i18n-keys.test.ts`, registre des routes, tables exportées : recomptés depuis la
  source, encore une fois à l'intégration (Epic 70, epics de la TVA).
- **Cas rares, écrits et non codés** : deux noms qui ne diffèrent que par un accent sont refusés (manuel) ; une surface
  corrigée n'a pas d'historique (le décompte des charges gèlera ses propres copies).
- **Angles morts assumés** : aucune pagination ; aucun contrôle de vraisemblance entre surface et volume ; aucun contrôle
  de l'adresse, qui est un texte libre et ne sert pas à la QR-facture.
- **Angles morts assumés, revue de code** : la collation `utf8mb4_unicode_ci` ignore les caractères invisibles et de
  contrôle (« La⟨U+200B⟩c » égale « Lac ») et confond la plupart des émojis : deux noms qui ne diffèrent que par là se
  refusent, sous un message qui ne parle que des majuscules et des accents ; un nom qui contient un caractère invisible ou
  de contrôle **parmi des caractères visibles** (« Lac⟨saut de ligne⟩4 ») est admis ; une adresse ou une description faite
  de seuls caractères invisibles aussi.
- **Angle mort assumé, revue de code P2** : `is_invisible` ne couvre pas tous les signes sans dessin (U+202E, U+2066,
  U+FE0F, U+034F, U+3164) ; un nom fait de ces seuls signes est admis et paraît vide. Aucun clavier ne les produit seuls ;
  sans effet sur les comptes.
- **Périmètre exclu** : `leases` et sa fiche (80-4b) ; les écrans (80-4c) ; les colonnes de charges de l'immeuble ; la
  répartition ; les données de démonstration.

### Écarts entre l'epic et le code

1. L'epic veut « un immeuble ou un objet cité par un bail ne s'efface pas » dans cette story : aucune colonne ne cite un
   objet avant la 80-4b. AC-11 prend l'immeuble et ses objets ; le refus par le bail passe à la 80-4b.
2. L'epic parlait du « compte affiché » des tables à l'écran de l'export : ce nombre n'y est plus. Reste la phrase de
   contenu. Le fichier d'epic est corrigé (passe 1).
3. Le modèle nomme une colonne `usage` : voir AC-2.

## Questions au Project Lead

Aucune question ouverte.

- **Q1 — Une installation réelle a-t-elle déjà démarré sur la branche de l'epic ?** **Levée le 2026-12-26 : non.** La
  migration n'est publiée nulle part : `git tag --contains 41c49b803` (le commit qui l'a créée) est vide, et
  `git ls-tree origin/main crates/kesh-db/migrations/20261224000002_leases.sql` aussi ; la production tourne en 0.29.0.
  **Reste à faire** : recréer les bases persistantes de développement qui l'ont appliquée (AC-5).
- **Q2 — Qui efface un immeuble ou un objet ?** **Tranchée par le Project Lead le 2026-12-26** : Comptable et
  Administrateur, si aucun bail ne cite l'élément.
- **Q3 — Archiver un immeuble dont des objets sont actifs ou loués ?** **Tranchée par le Project Lead le 2026-12-26** :
  admis ; les objets gardent leur état et ne sont plus proposés, et un bail en cours reste facturé.

## Notes de version

- **Immeubles et objets** : Kesh tient la liste de vos immeubles et de leurs objets (logement, local, annexe), avec
  surface et volume facultatifs, loués ou non.
- **Guide de l'API** : routes neuves `/api/v1/buildings` et `/api/v1/building-units` (ajout, sans rupture).
- **Migration** (non breaking) : les tables des immeubles et des objets s'ajoutent à celles des baux. Sauvegarde complète
  d'avant la mise à jour obligatoire (base, `.keshbackup`, dossier des documents), en tête des notes.

## Change Log

- 2026-12-27 : **story close.** Tête `e87685f51` (la 80-4b contient la 80-4a) : `gate-ci` 10146 passés, 0 échec, 43 ignorés ; Vitest vert ; E2E complet 887 passés, 44 sautés, sept échecs, tous de la KF-029, aucun autre.
- 2026-12-26 — Fiche rédigée, sur `9ac3502c0`. Quatre modules, 18 critères, 10 tâches (T0 à T9), 6 mutations,
  3 questions. Validation à lancer.

- 2026-12-26 — **Validation, passe 1** (complète, contexte frais ; rapport hors dépôt, `kesh-gate-logs/e80/`). Findings de
  cette fiche : CRITICAL 0, HIGH 0, MEDIUM 3 (M-4, M-5, M-6), LOW 6 (L-1 à L-6), plus L-15, commun à la 80-4b. Prémisses
  relues au code, aucune réfutée. **Corrigés** : un seul mécanisme contre la course de l'effacement, test déterministe ;
  export des objets borné à la société, prouvé (M7) ; règles du manuel complétées ; verrous jamais par jointure ; corps
  et réponses nommés ; en-tête CSV `unit_usage` ; garde des décimales et `SITES_INDIRECTS` nommées ; fichier d'epic ;
  preuve du SQL de retour. **Q1 levée**. Après la passe : 18 critères, 10 tâches, 8 mutations, 2 questions ouvertes.

- 2026-12-26 — **Décisions du Project Lead** : Q2 et Q3 tranchées, selon les recommandations. Aucune question ouverte.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2 (L1, L2), plus L3, commun à la 80-4b. Aucun réfuté, tous
  corrigés : décompte des objets verrouillant ; test et mutation M6 étendus aux trois gestes ; liste des usages comparée
  en binaire. L1 naît du correctif de la passe 1. Tendance, L communs compris : passe 1, 3 MEDIUM et 7 LOW ; passe 2, 0
  MEDIUM et 3 LOW. Après la passe : 18 critères, 10 tâches, 8 mutations, aucune question ouverte.

- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 1 (M1), LOW 3 (L1 à L3), plus L4, commun à la 80-4b. Tous
  d'origine, aucun né de la passe 2, aucun réfuté. **Corrigés** : neutralisation des textes libres des deux CSV prouvée
  (deux tests, M9) ; `units` nommé dans la fiche d'un immeuble ; lecture sans verrou de l'immeuble à la modification et à
  la réactivation d'un objet ; deux phrases de l'export au manuel ; comptes recomptés à la source (41 tables exportées, 55
  à la sauvegarde). Tendance, LOW communs compris : passe 1, 3 MEDIUM et 7 LOW ; passe 2, 0 et 3 ; passe 3, 1 et 4. Après
  la passe : 18 critères, 10 tâches, 9 mutations, aucune question ouverte.

- 2026-12-26 — **Développement** (Opus 5.6) : T0 à T8 faites, 14 mutations rouges sur 14, contrôles ciblés verts ; T9
  (gate complet, E2E) à l'orchestrateur. Interblocage signalé par la dernière relecture : réel, rejoué. Statut `review`.

- 2026-12-26 — **Revue de code, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e80/revue-80-4a-p1.md`). Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 5 (L1 à L5). Aucun réfuté, tous
  **remédiés en un lot** (Opus 5.6) : L1, nom de seuls caractères invisibles refusé ; L2, phrase au manuel et angle mort ;
  L3, paramètre de requête illisible en `400 VALIDATION_ERROR` JSON sur les deux listes ; L4, un immeuble et un objet dans
  la population du test de remise à zéro ; L5, trois règles au manuel. Dans le même lot, hors findings : « supprimer » et
  non « effacer » dans les textes français visibles (charte, VO2). Migration inchangée. Reste une passe ciblée sur ce
  commit.
- **2026-12-26 — Revue de code, passe 2 (Sonnet 5.6, ciblée, sur `fe821e3e8`)** : 0/0/0/1. L1, signes sans dessin hors
  de `is_invisible` : écrit aux angles morts, non codé. **Revue terminée**, deux passes (Fable, Sonnet), tendance 0/0/0/5 →
  0/0/0/1. Restent le gate complet et l'E2E complet.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6 (`claude-opus-5-6`), 2026-12-26, `bmad-dev-story`.

### Debug Log References

**T0 — étape 0 (2026-12-26, branche à `e5b6d607f`, `origin/main` à `ad0e13c10`).**

- **AC-1, Q1 rejouée** : `git tag --contains 41c49b803` → sortie vide ; `git ls-tree origin/main
  crates/kesh-db/migrations/20261224000002_leases.sql` → sortie vide. La migration se récrit.
- **Lignes citées relues, aucune n'a bougé** : 113 fichiers de migration ; `migrations_upgrade_path.rs` l. 204-206
  (`total, 113`) et l. 337 (`total - 79`) ; `TABLES_EXPORTEES` : 41 ; `admin_full_export_e2e.rs` (`data_count, 55`) ;
  `exports_global_e2e.rs` (`(52, 33, 16, 3)`, `verifiees, 52`) ; `securite.tex` l. 156 (« 191 des 199 routes », « 191 + 3
  + 5 = 199 ») ; `audit_route_registry.rs` (`traced, 191`, 199 routes) ; `backup.rs` (`"lease_rents"`, `"leases"` après
  `"invoices"` ; deux `Absence::Table`) ; `EMPTY_BEFORE_RESET`, `TABLES_EN_ATTENTE`, `SITES_INDIRECTS` : conformes.
- **SQL de retour joué** (AC-3), extrait de l'en-tête même de la migration : base `kesh_80_4a_ret` montée par les 113
  migrations, puis défaite ; `mariadb-dump --no-data` **identique** à celui de `kesh_80_4a_ref`, arrêtée à la 112e
  (1817 lignes, 59 tables, 112 lignes de `_sqlx_migrations` des deux côtés). Migration rejouée : schéma identique à la
  première montée. MariaDB 10.11.19.

**Interblocage signalé par la validation : il est réel.** Modifier le libellé d'un objet réécrit l'index unique
`(building_id, label)`, qui sert aussi la clé étrangère : InnoDB prend l'immeuble en partagé **après** l'objet, l'ordre
inverse de l'effacement de l'immeuble. Sans rejeu, la route rendait un `500 INTERNAL_ERROR` (test rouge constaté). Elle
passe donc par `retry_on_deadlock`, comme les deux `DELETE`. Deux tests déterministes de `buildings_e2e.rs`, un par
victime : la modification rejouée rend `200`, l'effacement rejoué rend `409 BUILDING_IN_USE`. Rien d'autre n'est codé.

**Mutations (T8)**, chacune appliquée seule, test nommé rouge, fichier restauré puis touché ; 14 rouges sur 14 :

| Mutation | Test rougi | Constat |
|---|---|---|
| M1 | `deux_immeubles_de_meme_nom_refuses` | le second nom passe |
| M2 | `objet_d_une_autre_societe_introuvable` | l'objet se lit |
| M3 | `immeuble_avec_objet_ne_s_efface_pas` | le refus n'est plus `InUse` |
| M4 | `full_import_of_a_backup_without_buildings_leaves_them_empty` | `400 INVALID_BACKUP_STRUCTURE` |
| M5 | `export_couvre_toutes_les_tables` | table ni exportée ni exemptée |
| M6, création, modification, réactivation | `objet_dans_un_immeuble_archive_refuse` | trois rouges, trois assertions distinctes |
| M7 | `export_global_immeubles_et_objets_scopes_par_societe` | l'objet de l'autre société sort |
| M8 | `creer_un_objet_attend_l_effacement_de_l_immeuble` | la création n'attend plus |
| M9, `name`, `address` | `serialize_buildings_csv_neutralise_nom_et_adresse` | `=1+1`, `@SOMME` sortent tels quels |
| M9, `label`, `description` | `serialize_building_units_csv_neutralise_libelle_et_description` | `=1+1`, `+41` sortent tels quels |

M2 et M7 remplacent le filtre par une condition toujours vraie, le paramètre restant lié.

**Contrôles passés** (2026-12-26, station, sous `mem-guard`) :

- `cargo fmt --check` ; `cargo clippy --workspace --all-targets -- -D warnings` : verts.
- `cargo nextest run -p kesh-db -p kesh-core -p kesh-i18n` (tous les binaires) : 3740 verts sur 3741. Le rouge,
  `lexique_sondes::chaque_item_de_test_des_sources_se_range_dans_une_forme_connue`, demandait d'inscrire
  `kesh-core/src/buildings/mod.rs` à sa liste close ; inscrit, `binary(lexique_sondes)` seul rejoué : 4 sur 4.
- `kesh-api`, 1553 verts sur 1553 : tests unitaires et binaires `buildings_e2e`, `audit_route_registry`,
  `audit_label_registry`, `textes_coherents`, `exports_global_e2e`, `admin_full_import_e2e`, `admin_full_export_e2e`,
  `onboarding_audit_e2e`, `leases_e2e`, `services_motif`, `services_rollout`, `sauvegarde_avant_migration`,
  `rejeu_interblocage_e2e`. Les autres binaires de `kesh-api` n'ont pas tourné.
- Frontend : `npm run check`, `lint-i18n-ownership`, `test:unit` (617 fichiers, 11119 tests) : verts.
- Manuels utilisateur et administrateur compilés par `xelatex` sur une copie hors dépôt : aucune erreur ; aucun PDF commité.
- **Pas passés** : gate complet (base remise à zéro), `npm run build`, E2E Playwright, capture de la phrase de l'export.
  Ils reviennent à l'orchestrateur (T9).

**Remédiation de la revue, passe 1 (2026-12-26, branche à `2649dce41`).** Prémisses relues au code :

- L1 : `required_name` ne faisait que `trim()` et compter ; `kesh_core::text::is_invisible` réemployé. Il couvre les
  contrôles : un nom de seuls contrôles est refusé aussi.
- L2 : sondes sur MariaDB 10.11.19, `utf8mb4_unicode_ci` : 🏠 égale 🏢 et 😀 égale 🚗, ☀ diffère de ☁ ; U+200B et U+0001
  sont ignorés dans « Lac ».
- L3 : les deux `GET` à paramètres prenaient `Query<…>` nu ; `routes::vat::requete` réemployé. `routes/leases.rs` a la
  même forme : hors de la story, la 80-4b le réécrit.
- L4 : `building_units` et `buildings` sortent de `EMPTY_BEFORE_RESET` et entrent dans les tables que le montage doit
  peupler.
- L5 : lu dans `set_active`, `set_unit_active`, `delete` et `delete_unit` ; règles R1986, R1990, R1992, R1994, R1999
  complétées, R2001 ajoutée.
- Vocabulaire : `error-building-in-use` et son repli, deux libellés d'audit fr-CH, règles du manuel, guide de l'API. Les
  trois autres langues étaient justes. Les commentaires du code gardent « effacer ».

Contrôles de ce lot (station, `mem-guard`) :

- `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` (avant une remise en forme de
  `buildings/tests.rs` par `cargo fmt`, sans autre changement) : verts.
- Gate ciblé, 2558 verts sur 2558 : `kesh-core` et `kesh-i18n` entiers ; `kesh-api`, tests unitaires et binaires
  `buildings_e2e`, `onboarding_audit_e2e`, `textes_coherents`, `audit_label_registry`, `audit_route_registry`,
  `services_motif`, `services_rollout`, `leases_e2e`, `exports_global_e2e`.
- Frontend : `npm run check` (0 erreur), `lint-i18n-ownership`, `test:unit` (617 fichiers, 11119 tests) : verts.
- Mutations, 3 rouges sur 3, fichiers restaurés, puis `buildings_e2e` (9) et les tests `buildings` du cœur (7) reverts :
  contrôle des invisibles retiré → `nom_de_seuls_caracteres_invisibles_refuse` ; `Query<…>` nu remis sur
  `GET /buildings`, puis sur `GET /building-units` → `parametre_illisible_rend_400_validation_error`.
- Manuel utilisateur compilé par `xelatex` (une passe) sur une copie hors dépôt : aucune erreur ; aucun PDF commité.
- **Pas passés** : `kesh-db`, dont aucun fichier ne change ; gate complet, `npm run build`, E2E Playwright (T9).

### Completion Notes List

- Migration récrite sur place, avec empreinte, squash et ligne d'audit ; total inchangé (113) ; `leases` et `lease_rents`
  inchangées.
- Treize routes, dont dix mutantes : registre à 209 routes de `lib.rs` (201 tracées), 214 au total ; trois routes
  rejouées ajoutées au point (vi) de `audit_route_registry.rs`.
- **Bases (AC-5)** : `kesh_80_4a` recréée par les 113 migrations et la semence. `kesh_80_4a_ref` et `kesh_80_4a_ret`,
  montées pour AC-3, sont effacées. Aucune base E2E montée ici. **À recréer par l'orchestrateur** : base de développement
  commune, places de gate, installations de démonstration de la branche.
- **Écarts à la fiche** : le rejeu couvre aussi `PUT /building-units/{id}` (AC-12 ne le demandait qu'aux `DELETE`), pour
  la raison ci-dessus ; `lexique_sondes.rs` s'ajoute aux registres de l'état des lieux ; le manuel dit que cette version
  n'a pas d'écran pour les immeubles, phrase que la 80-4c devra retirer.

### File List

- `_bmad-output/implementation-artifacts/80-4a-immeubles-objets-serveur.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-api/src/audit_labels.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/exports/csv_tables.rs`
- `crates/kesh-api/src/exports/global.rs`
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/pre_upgrade_backup/tests.rs`
- `crates/kesh-api/src/routes/buildings.rs`
- `crates/kesh-api/src/routes/mod.rs`
- `crates/kesh-api/tests/admin_full_export_e2e.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`
- `crates/kesh-api/tests/audit_label_registry.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/buildings_e2e.rs`
- `crates/kesh-api/tests/exports_global_e2e.rs`
- `crates/kesh-api/tests/onboarding_audit_e2e.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-core/src/buildings/mod.rs`
- `crates/kesh-core/src/buildings/tests.rs`
- `crates/kesh-core/src/lib.rs`
- `crates/kesh-db/migrations.sha384`
- `crates/kesh-db/migrations/20261224000002_leases.sql`
- `crates/kesh-db/src/backup.rs`
- `crates/kesh-db/src/entities/building.rs`
- `crates/kesh-db/src/entities/mod.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/buildings.rs`
- `crates/kesh-db/src/repositories/mod.rs`
- `crates/kesh-db/src/repositories/vat_recoding.rs`
- `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-db/tests/buildings_repository.rs`
- `crates/kesh-db/tests/lexique_sondes.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`
- `docs/manual/fr/chapitres/administration/securite.tex`
- `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
- `docs/migrations-idempotence-audit.md`
- `frontend/src/routes/(app)/export/+page.svelte`
