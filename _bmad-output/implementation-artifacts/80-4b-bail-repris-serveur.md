# Story 80-4b : fiche de bail reprise, serveur

Status: done

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `9ac3502c0`. Sources : le
fichier d'epic (§ 80-4b), le modèle de données (`modele-baux-charges.md`, § 4.1, § 5.1, § 5.4), les fiches 80-1a et
80-1c, le code relu à cette tête. Elle suppose la 80-4a fusionnée : ses noms de tables et de routes sont repris tels
quels ; s'ils ont changé à son développement, ils se corrigent ici au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste ouverte
après l'epic). Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au
tag). Branche : `story/80-4b-bail-repris-serveur`, partie de `epic/80-baux-loyers` après la 80-4a. **Migration** : aucune
neuve ; `20261224000002_leases.sql` est récrite sur place, **seconde et dernière fois**. Dépend de : 80-4a. Bloque :
80-4c-bis, 80-5a, Epic 116 (personnes du bail).

## Ce qui est déjà décidé

- **D1 — Un bail porte un seul objet.** Un locataire qui loue un logement et un dépôt a deux baux.
- **D2 — Deux baux d'un même objet ne se chevauchent pas : refus.** L'accord entre l'ancien et le nouveau locataire n'est
  pas traité ; le manuel le dit en une phrase.
- **D3 — On ne change pas le locataire d'un bail** : une date de fin et un bail neuf (décision du 2026-12-26, qui
  **remplace** celle du 2026-12-05 de la 80-1a, où le locataire se changeait sur la fiche).
- **D4 — Périodicité** de 1, 3, 6 ou 12 mois, avec un mois d'ancrage, payable d'avance. **Ordre permanent** : une case ;
  la facture existe, elle n'est pas envoyée.
- **D5 — Régime des charges daté avec le loyer.** La base connaît les quatre régimes ; le serveur n'admet que
  « comprises » (`included`) et « au décompte, sans acompte » (`statement`). Forfait et acompte viennent avec l'Epic 117.
- **D6 — Le code TVA du bail** et son avertissement (80-1c) : inchangés.
- **D7 — Aucune rupture à annoncer** : l'API des baux n'est dans aucune version publiée.
- **D8 — L'objet d'un bail ne se change pas** ; un immeuble ou un objet loué peut s'archiver, et son bail reste facturé ;
  un bail trimestriel, semestriel ou annuel commence par une période écourtée, au mois de l'entrée (Project Lead,
  2026-12-26).
- **D9 — Un local en partie soumis à la TVA se saisit en deux objets**, avec un bail chacun (Q3, Project Lead,
  2026-12-26). Le refus de chevauchement (AC-8) n'a donc aucune exception.

## Story

En tant que bailleur,
je veux que chaque bail désigne un objet de mes immeubles, avec sa périodicité et le régime de ses charges,
afin que Kesh sache quand et quoi facturer, et refuse de louer deux fois le même objet au même moment.

## État des lieux (relu au code le 2026-12-26, `9ac3502c0`)

- **Cœur** — `crates/kesh-core/src/leases/mod.rs` : `MAX_OBJECT_LABEL_LEN`, `MAX_OBJECT_ADDRESS_LEN`, `MAX_RENTS`,
  `RentEntry`, `LeaseDraft`, `LeaseRuleError` (dix codes), `validate`, `rent_at`, `lease_state`,
  `prochain_loyer_facturable` (suppose une facture chaque 1er du mois), `lease_vat_code_issue`. `first_of_month` et
  `next_month` : `crates/kesh-core/src/exchange_rates/mod.rs`.
- **Entité et dépôt** — `crates/kesh-db/src/entities/lease.rs` (`Lease`, `LeaseRent`, `NewLeaseRent`, `LeaseFields`,
  `NewLease`, `LeaseWithRents`) ; `crates/kesh-db/src/repositories/leases.rs` : `guard_rent_account_in_tx`,
  `read_in_tx`, `insert_rents_in_tx`, `create`, `list_by_company` (tri et recherche sur `object_label`),
  `is_no_op_change`, `update` (reçoit `contact_id`), `set_active`, `reactivate` (ne recontrôle rien),
  `list_all_rents_by_company`.
- **Verrous** — `create` et `update` lisent la société et le compte **avant** la fiche ; `update` remplace tout
  l'historique (`DELETE` puis `insert_rents_in_tx`).
- **Routes** — `crates/kesh-api/src/routes/leases.rs` : `RentRequest`, `LeaseRequest`, `LeaseListItem`, `LeaseResponse`,
  `check_tenant`, `check_vat_code`, `vat_code_issues`, `state_and_rent`. Refus : `LeaseError`, `lease_error_response`
  (`errors.rs`) ; clés énumérées par `crates/kesh-api/tests/textes_coherents.rs`.
- **Plan comptable** — `crates/kesh-db/src/repositories/accounts.rs`, `first_lease_designating_in_tx` lit `object_label`
  dans `leases` **seule**, sous verrou partagé ; `LeaseDesignation` et `ParentDesignation::details` (`errors.rs` de
  `kesh-db`) le rendent en `objectLabel`.
- **Sauvegarde et export** — `backup.rs` (`TABLES_TO_TRUNCATE`, `ABSENCES_ADMISES_EPIC_37` : `lease_rents`) ;
  `exports/global.rs` ; `exports/csv_tables.rs` (`serialize_leases_csv`, `serialize_lease_rents_csv`). Garde des décimales
  d'`exports_global_e2e.rs` : `(54, 33, 18, 3)` après la 80-4a, `(55, 33, 19, 3)` ici (`charges_amount`).
- **Tous les sites** : `grep -rln "object_label\|objectLabel\|lease_rents" crates docs` rend, hors squash, vingt-trois
  fichiers au 2026-12-26 ; ce `grep` se rejoue au T0 et à la fin (seuls restent les emplois voulus d'`objectLabel`).
- **Écran** — `frontend/src/lib/features/leases/`, `frontend/src/routes/(app)/leases/` et
  `frontend/tests/e2e/leases.spec.ts` parlent l'ancien contrat : **ils ne sont pas repris ici** (AC-18).
- **Données de démonstration** — ni `kesh-seed` ni `scripts/seed-dev-db.sql` ne crée de bail (écart 1).
- **Manuel** — `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` : les phrases que la story rend fausses
  sont au tableau de la tâche T8.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`. L'epic en comptait cinq avec `kesh-seed` ; il n'y a rien à y
reprendre, et les données de démonstration ne reçoivent pas de bail pour l'instant (Q1, tranchée). Toute autre modification de
production se déclare avant d'être faite.

## Critères d'acceptation

Les noms de codes et de champs sont des propositions ; un nom changé se change partout.

### Base

1. **AC-1 — `leases`** : perd `object_label`, `object_address` et `chk_leases_object_label_not_empty` ; gagne
   `unit_id BIGINT NOT NULL` (`fk_leases_unit` → `building_units`, `RESTRICT`),
   `billing_months TINYINT NOT NULL DEFAULT 1` (`chk_leases_billing_months` : 1, 3, 6, 12),
   `billing_anchor_month TINYINT NOT NULL DEFAULT 1` (`chk_leases_billing_anchor_month` : 1 à 12),
   `standing_order BOOLEAN NOT NULL DEFAULT FALSE`, et `idx_leases_unit (unit_id, active)`. Le reste ne bouge pas.
2. **AC-2 — `lease_amounts`** remplace `lease_rents` : `id` et `created_at` gardés, `lease_id`
   (`fk_lease_amounts_lease`, `RESTRICT`), `valid_from`, `uq_lease_amounts_lease_date`, `rent_amount DECIMAL(19,2)`
   (`chk_lease_amounts_rent` : `> 0`, `<= 1 000 000 000`), `charges_regime VARCHAR(16) NOT NULL DEFAULT 'included'`
   (`chk_lease_amounts_regime` : quatre valeurs, comparées en binaire comme à la 80-4a),
   `charges_amount DECIMAL(19,2) NULL` (`chk_lease_amounts_charges` : présent et `> 0` si et seulement si le régime est
   `flat` ou `advance`).
3. **AC-3 — Suites de la migration**, comme à la 80-4a : en-tête et date de récriture, SQL de retour **qui a tourné**
   (`lease_amounts`, `leases`, `building_units`, `buildings`, ligne de `_sqlx_migrations`), schéma défait égal à celui
   d'une base arrêtée à la migration précédente (`mariadb-dump --no-data`), empreinte, squash, ligne
   d'audit (113 migrations, inchangé), sites de P6 relus. Bases persistantes recréées, et la liste des autres demandée à
   l'orchestrateur. Après cette story, la migration ne se récrit plus sans accord du Project Lead.

### Règles pures (`kesh-core/src/leases/`)

4. **AC-4 — Montants datés.** `RentEntry` devient une ligne de montants : date, loyer, régime, montant des charges. Les
   règles de l'historique (1 à 120 lignes, première ligne à l'entrée, dates distinctes, aucune après la fin, bornes du
   loyer) et leurs codes `LEASE_RENTS_*`, `LEASE_RENT_*`, `LEASE_AMOUNT_INVALID` **restent**. S'ajoutent : régime `flat`
   ou `advance` → `400 LEASE_CHARGES_REGIME_NOT_AVAILABLE`, `details { field: "chargesRegime", rentIndex, regime }` ;
   régime inconnu → `LEASE_FIELD_INVALID` ; un montant de charges sous `included` ou `statement` → `LEASE_FIELD_INVALID`,
   `details { field: "chargesAmount", rentIndex }`. Le refus des deux régimes tient en **une seule fonction**, que
   l'Epic 117 retire. Les refus de l'historique qui nommaient `rents` disent `details { field: "amounts" }`, nom JSON
   du champ neuf ; `rentIndex` reste.
5. **AC-5 — Périodicité.** `billingMonths` hors de 1, 3, 6, 12, ou `billingAnchorMonth` hors de 1 à 12 →
   `LEASE_FIELD_INVALID` avec son champ. Pour un bail mensuel, l'ancrage est sans effet ; il s'enregistre tel quel.
6. **AC-6 — La grille des périodes**, fonction pure : `periode_de_la_grille(mois, billing_months, anchor) -> (début, fin)`
   rend la période de la grille qui contient `mois` (début au 1er, fin au dernier jour d'un mois). La 80-5a s'en sert et
   ne la récrit pas. Exemples testés : trimestre ancré en janvier, en février (la période de janvier 2027 commence le
   01.11.2026) ; semestre ancré en juillet ; année ancrée en octobre ; mois simple ; février bissextile.
7. **AC-7 — Prochain loyer.** `prochain_loyer_facturable` reçoit la périodicité : la première date `>=` au prochain 1er
   où une période du bail commence. Une période commence au début de sa grille ou, pour la première, au 1er du mois de
   l'entrée (D8). **Une seule fonction pure** porte cette règle ; la 80-5a l'appelle. Pour
   un bail mensuel, le résultat est **identique** à l'actuel (les tests existants restent, sans changer
   d'attente). L'avertissement `vatCodeIssue` se juge donc à la date de la prochaine facture réelle.

### Dépôt

8. **AC-8 — Refus de chevauchement.** Deux baux non archivés (Q5) du même objet dont les dates se touchent, bornes
   comprises, une fin absente valant « sans fin » : `409 LEASE_UNIT_OVERLAP`,
   `details { leaseId, tenantName, startDate, endDate }` du premier bail en conflit (par date d'entrée). Un bail qui finit
   le 31 et un autre qui commence le 1er suivant ne se chevauchent pas. Le contrôle joue à la **création**, à
   **chaque `PUT` qui écrit** et à la **réactivation**.
9. **AC-9 — Verrous.** Ordre unique : société, compte du loyer, **objet (`FOR UPDATE`)**, fiche, lignes. L'immeuble ne se
   verrouille pas. Dans la transaction : (a) `guard_rent_account_in_tx` ; (b) pré-lecture **simple** de l'objet et de son
   immeuble (société, `active`), ou de l'objet de la fiche au `PUT` et à la réactivation, stable puisqu'il ne change pas
   (AC-11) ; (c) verrou de la ligne de l'objet, par son identifiant, où `active` se relit ; (d) lecture **verrouillante**
   des baux de l'objet. C'est le verrou de l'objet qui sérialise. Mais la pré-lecture (b) a ouvert l'instantané de la
   transaction (`REPEATABLE READ`, première lecture non verrouillante) : une lecture simple en (d) manquerait un bail
   validé pendant l'attente. Les écritures passent sous `retry_on_deadlock`. **`JOINS` ne change pas** : `read_in_tx`
   lit la fiche par une jointure `FOR UPDATE`, qui verrouillerait aussi l'objet et l'immeuble ; leur libellé, leur nom et
   l'adresse viennent de sous-requêtes scalaires ou d'une seconde lecture. La **liste et son compte**
   (`list_by_company`), qui ne verrouillent rien, ajoutent leurs propres jointures pour trier et chercher par immeuble et
   objet (AC-14).
10. **AC-10 — Objet disponible.** À la création : objet introuvable ou d'une autre société → `400 LEASE_UNIT_INVALID` ;
    objet ou immeuble archivé → `400 LEASE_UNIT_ARCHIVED` ; `details { field: "unitId" }`. Contrôle dans la
    transaction (AC-9, b et c) ; objet effacé pendant l'attente du verrou → `LEASE_UNIT_INVALID`. À la réactivation, objet
    ou immeuble archivé → **`409`** `LEASE_UNIT_ARCHIVED`, `details { unitId }` : le corps ne porte pas ce champ, c'est
    l'état qui refuse, comme `ACCOUNT_PARENT_ARCHIVED` à la réactivation d'un compte et `BUILDING_ARCHIVED` à celle d'un
    objet. Le guide de l'API dit les deux statuts. Au `PUT` : pas de
    recontrôle, un objet archivé depuis n'empêche pas de modifier la fiche.
11. **AC-11 — Ni le locataire ni l'objet ne changent.** Un `PUT` dont `contactId` ou `unitId`, présent, diffère de la
    fiche → `409 LEASE_TENANT_IMMUTABLE` ou `409 LEASE_UNIT_IMMUTABLE`, `details { field }`. Absent ou égal : admis.
    `check_tenant` ne sert plus qu'à la création. Une erreur de saisie se corrige en archivant la fiche et en en créant
    une neuve : l'archivée ne compte pas au chevauchement, tant qu'elle n'a pas de facture (Q5).
12. **AC-12 — Objet et immeuble cités** (refus reporté de la 80-4a) : effacer un objet que porte un bail, archivé
    compris → `409 BUILDING_UNIT_IN_USE`, `details { leaseId }`, sous le verrou de l'objet, pris aussi par la
    création d'un bail, et par une lecture **verrouillante** des baux, pour la raison d'AC-9 (d) ; la clé `RESTRICT`
    reste en base, sans traduction, inatteignable sous ce verrou. Archiver un objet ou un immeuble loué reste admis (D8).
13. **AC-13 — Sans changement** : la garde du compte du loyer, le code TVA, le verrou optimiste, le `PUT` sans changement
    (`is_no_op_change` compare les champs neufs), l'audit (instantané : `unitId`, `unitLabel`, `buildingId`,
    `buildingName`, périodicité, ordre permanent, lignes avec régime).

### API

14. **AC-14 — Contrat.** Corps : `unitId` (obligatoire au `POST`), `billingMonths` (1 par défaut), `billingAnchorMonth`
    (1 par défaut), `standingOrder` (`false` par défaut), `amounts` (`{ validFrom, rentAmount, chargesRegime?,
    chargesAmount? }`) à la place de `rents` ; `objectLabel` et `objectAddress` disparaissent. Réponses : `unit { id,
    label }`, `building { id, name, address }`, la périodicité, `standingOrder`, `amounts`, `currentRent`,
    `currentChargesRegime`. Liste : triée par locataire, immeuble, objet ; recherche sur les trois ; filtres
    `buildingId` et `unitId` (demandés par la 80-4c-bis) ; **chaque élément de la liste porte `standingOrder`**, dont l'écran
    tire une pastille. Ordre des refus, celui du code (la route
    contrôle avant la transaction, le compte ouvre celle-ci) : `POST` — règles, locataire, code TVA, compte, objet,
    chevauchement ; `PUT` — introuvable, archivée, version, immuables, règles, code TVA, compte, chevauchement.
15. **AC-15 — Plan comptable.** `first_lease_designating_in_tx` continue de verrouiller `leases` **seule** ; le libellé
    vient d'une seconde lecture, simple, de `building_units` et `buildings`. `objectLabel` devient « immeuble, objet » :
    deux immeubles peuvent avoir un « Logement 1 ».
16. **AC-16 — Sauvegarde, import, export.** `lease_amounts` remplace `lease_rents` dans `TABLES_TO_TRUNCATE`, les absences
    admises, `TABLES_EXPORTEES` (43, inchangé ; 57 à la sauvegarde, inchangé aussi) ; `lease_amounts.csv` remplace
    `lease_rents.csv` ; `leases.csv` suit la table. Ordre de vidage : `lease_amounts`, `leases`, `building_units`,
    `buildings`. Aller-retour prouvé avec un bail trimestriel, un régime `statement` et un ordre permanent.
    `serialize_leases_csv_neutralise_le_libelle_de_l_objet` perd son champ : il se reporte sur `remark`, sous un nom qui
    le dit ; il ne se supprime pas.
17. **AC-17 — Textes et guide.** Refus neufs dans les quatre catalogues (en français, `BUILDING_UNIT_IN_USE` dit
    « supprimer », non « effacer » : charte, VO2) et dans `textes_coherents.rs` ;
    `docs/api-external.md`, § « Fiches de bail » récrit (corps, refus, « Ce qui se contrôle au `PUT` », colonnes des
    CSV, date du prochain loyer).
18. **AC-18 — L'écran entre 80-4b et 80-4c-bis.** Aucun fichier de production du frontend ne change. Les tests de
    `frontend/tests/e2e/leases.spec.ts` parlent l'ancien contrat : les **seize** tests, tous au niveau du fichier (aucun
    `test.describe`), se suspendent par un seul `test.skip(true, '…')` en tête du fichier, avec la raison et « à rétablir
    par la 80-4c-bis ». **La 80-4c-bis les rétablit** : c'est écrit au fichier d'epic. Aucun autre fichier E2E n'est suspendu :
    seul `sidebar-navigation.spec.ts` ouvre aussi la liste des baux, vide sans `leases.spec.ts`, et, une fois le lot A de la
    80-6 fusionné, par le groupe « Loyers et baux » ; ce lot touche aussi `leases.spec.ts` (aide `ouvrirLesBaux`), le second
    arrivé garde les deux ; le T7 le rejoue et
    consigne le résultat. Entre les deux stories, l'écran des baux de la branche
    d'epic ne fonctionne pas : la branche n'est pas livrable avant la 80-4c-bis.

## Tests et mutations

Tests rouges d'abord. Noms proposés :

- `kesh-core`, `leases/tests.rs` : `grille_trimestre_ancre_en_fevrier`, `grille_annuelle_ancree_en_octobre`,
  `prochain_loyer_d_un_bail_mensuel_inchange`, `prochain_loyer_trimestriel_saute_au_trimestre`,
  `prochain_loyer_d_une_entree_en_cours_de_periode`, `prochain_loyer_aucun_si_la_fin_le_precede_au_trimestre`,
  `forfait_et_acompte_refuses`, `montant_de_charges_sans_regime_refuse`, `periodicite_hors_liste_refusee`.
- `kesh-db`, `tests/leases_repository.rs` : `chevauchement_refuse`, `baux_qui_se_suivent_acceptes`,
  `chevauchement_d_un_seul_jour_refuse`, `bail_sans_fin_bloque_tout_bail_posterieur`, `bail_archive_ne_bloque_pas`,
  `reactivation_en_chevauchement_refusee`, `allonger_la_fin_en_chevauchement_refuse`,
  `check_de_la_base_forfait_sans_montant_refuse` (SQL direct).
- **Concurrence**, `kesh-db` : `deux_baux_simultanes_du_meme_objet` — deux créations en parallèle, une seule réussit,
  l'autre rend `LEASE_UNIT_OVERLAP`. Montage **déterministe**, patron
  `criteres_du_compte_lus_sous_verrou` : une première transaction tient l'objet `FOR UPDATE` et a inséré son bail sans
  valider ; la seconde création est lancée, on constate qu'elle attend (elle a donc fait sa pré-lecture), on valide la
  première, on exige le refus. `creer_un_bail_attend_l_effacement_de_l_objet`, même montage : une première transaction a
  effacé l'objet sans valider ; la création est lancée, on constate qu'elle attend, on valide l'effacement, on exige
  `LEASE_UNIT_INVALID`.
- `kesh-api`, `tests/leases_e2e.rs` : reprise des tests existants au contrat neuf ; `locataire_ne_se_change_pas` (remplace
  `locataire_se_change_au_put_et_n_est_controle_que_s_il_change`), `objet_ne_se_change_pas`,
  `objet_ou_immeuble_archive_refuse_a_la_creation`, `reactivation_refusee_si_l_objet_ou_l_immeuble_est_archive`,
  `put_d_un_bail_dont_l_objet_est_archive_admis`, `objet_d_une_autre_societe_refuse`, `objet_loue_ne_s_efface_pas`,
  chaque refus avec ses `details`, filtres et recherche de la liste, `la_liste_porte_l_ordre_permanent`.

Mutations (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | contrôle de chevauchement retiré | `chevauchement_refuse` |
| M2 | lecture des baux de l'objet (AC-9, d) rendue simple | `deux_baux_simultanes_du_meme_objet` |
| M3 | borne `<=` changée en `<` | `chevauchement_d_un_seul_jour_refuse` |
| M4 | contrôle retiré de la réactivation | `reactivation_en_chevauchement_refusee` |
| M5 | filtre `active` retiré du contrôle | `bail_archive_ne_bloque_pas` |
| M6 | refus de `flat` et `advance` retiré | `forfait_et_acompte_refuses` |
| M7 | refus du locataire changé retiré | `locataire_ne_se_change_pas` |
| M8 | filtre de société retiré du contrôle de l'objet | `objet_d_une_autre_societe_refuse` |
| M9 | périodicité ignorée par `prochain_loyer_facturable` | `prochain_loyer_trimestriel_saute_au_trimestre` |
| M10 | contrôle de l'objet et de l'immeuble archivés retiré de la réactivation | `reactivation_refusee_si_l_objet_ou_l_immeuble_est_archive` |

Le verrou de l'objet retiré **seul** ne fait pas rougir ce test : la lecture verrouillante attend déjà le bail non validé
de l'autre transaction. La mutation survit, on le consigne ; le verrou se justifie par l'ordre unique et par l'effacement
de l'objet (AC-12).

## Tâches

- [x] **T0 — Départ** : relire la 80-4a livrée, le `grep` des sites ; base `kesh_80_4b` jetable ; SQL de retour joué,
  schéma comparé.
- [x] **T1 — Tests rouges** ; commit.
- [x] **T2 — Migration et ses suites** (AC-1 à AC-3) ; commit.
- [x] **T3 — Règles pures** (AC-4 à AC-7) ; commit.
- [x] **T4 — Dépôt** (AC-8 à AC-13, AC-15) ; commit.
- [x] **T5 — Routes, refus, textes** (AC-14, AC-17) ; commit.
- [x] **T6 — Sauvegarde, import, export** (AC-16) ; commit.
- [x] **T7 — Guide de l'API** (AC-17) et suspension de l'E2E (AC-18) ; commit.
- [x] **T8 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). Le chapitre se nomme « Loyers et
  baux » dès le lot A de la 80-6 (même fichier, même étiquette) : ne pas rétablir l'ancien nom. La 80-4c-bis le réécrit
  autour des écrans ; ici, **aucune phrase fausse ne reste** et chaque règle neuve est écrite une fois.

  *Règles neuves* : un bail porte un seul objet, deux objets font deux baux ; deux baux d'un même objet ne se
  chevauchent pas, et l'accord entre ancien et nouveau locataire n'est pas traité ; un bail archivé ne compte pas ;
  l'objet doit être actif à la création et à la réactivation ; ni le locataire ni l'objet ne se changent, une erreur se
  corrige par une fiche neuve ; un bail **sans date de fin** bloque tout bail postérieur du même objet : poser d'abord la
  fin ; périodicités admises, mois d'ancrage, sans effet pour un bail mensuel ; archiver un objet ou un immeuble loué
  n'arrête pas la facturation de son bail ; ordre permanent ; régimes « comprises » et « au décompte, sans acompte » ;
  régime et loyer changent par une ligne datée ; un objet loué, même par un bail archivé, ne se supprime pas. Refus au
  tableau `keshrefus`.

  *Phrases à reprendre* :

  | Marqueur | Pourquoi |
  |---|---|
  | R521, R522 | l'avertissement de doublon cède la place au refus |
  | R526, R575 | le locataire ne se contrôle plus qu'à la création |
  | texte d'ouverture du § « Modifier, archiver et réactiver » | « le locataire compris : un couple se sépare… » est faux |
  | **R1946** | « un objet en partie exclu et en partie imposé se tient en deux fiches » : deux baux du même objet se chevauchent ; il faut **deux objets** (écart 3, D9) |
  | R1950, R1953 | la date du prochain loyer suit la périodicité |
  | R519, R562, R568 | objet choisi, longueurs, tri de la liste |
  | étape « puis saisissez l'*Objet loué* » (§ « Créer une fiche de bail », sans marqueur) | l'objet se choisit |
  | R574 | « on ne recrée pas une fiche archivée, on la réactive » : faux pour une erreur de locataire ou d'objet |
  | « Fiche de bail » au glossaire (`annexes.tex`, sans marqueur) | l'objet est celui d'un immeuble |
  | R573 | « Réactiver le défait » : la réactivation peut être refusée (chevauchement, objet archivé) |
  | R548 ; `plan-comptable.tex`, « si sa fiche est archivée, il faut la réactiver… » ; `docs/api-external.md`, « Pour libérer un compte que retient une fiche archivée » (au T7) | vrai **si la réactivation est admise** ; une fiche fausse déjà remplacée ne se réactive plus, et garde son compte |
  | R1950 | à compléter : pour un bail trimestriel, semestriel ou annuel, l'avis « année TVA non réglée » peut s'afficher des mois d'avance ; il suffit de régler l'année avant le lot (R1954) |
  | R581 | les acomptes n'y sont pas encore ; les régimes offerts, si |

  Administration : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.30.0 », **qui devient « Passer à la 0.31.0 »**, avec son
  étiquette et les autres « 0.30.0 » qui parlent des baux (`sauvegarde-et-restauration.tex`, `docs/api-external.md`)
  (paragraphe « Les fiches de bail » : « le
  locataire se change sur la fiche » est faux) ; `exports-de-souverainete.tex` (`lease_amounts.csv`) ; compte des
  tables de la 80-4a inchangé. La 80-5a complète la phrase sur le bail archivé (Q5).
- [x] **T9 — Mutations** M1 à M10 consignées ; commit.
- [ ] **T10 — Gates** : base remise à zéro, gate complet, contrôles du frontend, E2E complet au dernier commit de code
  (`leases.spec.ts` suspendu) ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Pourquoi l'objet est immuable** : le même geste que pour le locataire, une seule règle à expliquer, et pas de double
  verrou d'objets au `PUT`. Un déménagement est un bail neuf.
- **Ce que la story ne peut pas tenir**, faute de lien entre facture et bail : l'exception du bail archivé déjà facturé
  (Q5), qui vient à la **80-5a** (AC-15), et la limite de période d'un changement de périodicité, à la **80-5a-bis**
  (AC-3).
- **Cas rares, écrits et non codés** : le compte d'une fiche fausse, archivée puis remplacée, ne se libère plus par une
  réactivation, son code TVA non plus ; une remise des clés en cours de mois donne deux baux qui se suivent dans le même
  mois, chacun facturé pour le mois entier jusqu'au prorata (Epic 117) ; le manuel renvoie à R583.
- **Angles morts assumés** : archiver un objet loué ne prévient pas ; aucun lien entre l'ancien bail et le neuf
  (Epic 117) ; un seul locataire par bail jusqu'à l'Epic 116.
- **Angle mort assumé, `lease_amounts.charges_amount` sans plafond en base** (revue P1, L1) : `kesh-core` refuse tout
  montant de charges tant que `flat` et `advance` ne sont pas offerts, la valeur est donc inatteignable. **L'Epic 117, qui
  les ouvre, doit la borner dans `kesh-core`** comme le loyer (1 000 000 000, deux décimales) ; la migration ne se récrit pas.
- **À l'intégration de la 0.31.0** (revue P1, L4) : `mise-a-jour-de-kesh.tex`, § « Passer à la 0.31.0 », dit encore « se
  pose sur la 0.29.0 », « retour à la 0.29.0 » et « 113 au total ». La 0.30.0 (TVA) sort entre les deux : reprendre la
  version de départ, celle du retour, le total des migrations, et le paragraphe jumeau de
  `sauvegarde-et-restauration.tex`.
- **Périmètre exclu** : le lot et la facture (80-5a) ; les écrans (80-4c, 80-4c-bis) ; `lease_parties` ; `previous_lease_id` ;
  forfait, acompte, prorata ; rubriques convenues.
- **Recoupements** : `backup.rs`, `test-schema/`, `migrations.sha384` et les catalogues avec l'Epic 70 et les epics de la
  TVA. `lease_vat_code_issue` n'est pas modifiée : seule change la date qu'on lui donne.

### Écarts entre l'epic et le code

1. **`kesh-seed` ne contient aucun bail** : « données de démonstration reprises » n'a pas d'objet. D'où Q1.
2. **Le `PUT` change aujourd'hui le locataire** (80-1a) : la décision du 2026-12-26 demande de retirer un comportement
   livré sur la branche, son test, sa phrase au manuel et au guide.
3. **R1946 contredit le refus de chevauchement** (voir T8). L'epic dit la 80-1c « telle quelle » : cette phrase, elle,
   change.
4. **L'écran des baux casse** entre la 80-4b et la 80-4c-bis (AC-18), ce que l'epic ne dit pas.

## Questions au Project Lead

Aucune question ouverte. **Tranchées par lui le 2026-12-26** : Q1 à Q5, et la première période écourtée (AC-7).

- **Q1 — Faut-il des baux dans les données de démonstration ?** **Tranchée** : non, pas pour l'instant.
- **Q2 — L'objet d'un bail peut-il se changer ?** **Tranchée** : non, comme le locataire.
- **Q3 — Un local en partie exclu de la TVA et en partie imposé par option.** **Tranchée** : deux objets dans l'immeuble,
  chacun avec son bail ; aucune variante, AC-8 ne change pas. Le manuel le dit (R1946) ; l'orchestrateur soumet la phrase
  au contributeur de la TVA.
- **Q4 — Archiver un immeuble ou un objet encore loué ?** **Tranchée** : admis ; son bail reste facturé.
- **Q5 — Un bail archivé libère-t-il son objet ?** **Tranchée** : non, dès qu'il a une facture de loyer **non annulée**,
  brouillon compris ; oui sinon. (Cette réponse remplace « une facture validée », décidé plus tôt le même jour : deux
  brouillons du même mois auraient pu se valider.) Pour refaire une fiche fausse : faire effacer son brouillon par un
  administrateur, ou annuler sa facture par un avoir. Pour un bail **juste** archivé sans date de fin : le réactiver,
  poser sa fin, l'archiver de nouveau, puisqu'une fiche archivée ne se modifie pas. *Partage* : le lien entre facture et
  bail n'existe qu'à partir de la
  **80-5a** ; la 80-4b ne code que « un bail archivé ne compte pas », et la 80-5a code et teste l'exception dans la même
  story que le lot. Rien ne peut donc être facturé deux fois entre les deux.

## Notes de version

- **Fiches de bail** : chaque bail désigne un objet d'un immeuble ; Kesh refuse deux baux du même objet aux mêmes dates.
  Le loyer se facture par mois, trimestre, semestre ou année. Les charges sont comprises dans le loyer, ou
  se paient à part, sur votre décompte, sans acompte (Kesh ne les facture pas encore).
- **Guide de l'API** : la fiche de bail (`/api/v1/leases`) porte `unitId`, `billingMonths`, `billingAnchorMonth`,
  `standingOrder` et `amounts`.

## Change Log

- 2026-12-27 : **story close.** Tête `e87685f51` (la 80-4b contient la 80-4a) : `gate-ci` 10146 passés, 0 échec, 43 ignorés ; Vitest vert ; E2E complet 887 passés, 44 sautés, sept échecs, tous de la KF-029, aucun autre.
- 2026-12-26 — Fiche rédigée, sur `9ac3502c0`. Quatre modules, 18 critères, 11 tâches (T0 à T10), 9 mutations,
  4 questions. Validation à lancer.

- 2026-12-26 — **Validation, passe 1** (complète, contexte frais ; rapport hors dépôt, `kesh-gate-logs/e80/`). Findings de
  cette fiche : CRITICAL 0, HIGH 0, MEDIUM 3 (M-1, M-2, M-3), LOW 8 (L-7 à L-14), plus L-15, commun à la 80-4a. Prémisses
  relues au code ; seul le décompte de L-7 est corrigé (seize tests, non dix-neuf). **Corrigés** : raison de la lecture
  verrouillante et mutation M2 ; ordre des refus aligné sur le code ; M-3 devient la question Q5, non tranchée ; verrou de
  l'immeuble, test d'archivage concurrent et traduction de la clé retirés ; contrôle à chaque `PUT` qui écrit ; colonnes
  gardées ; suspension de l'E2E précisée ; manuel complété, une règle laissée à la 80-5a ; preuve du SQL de retour. Après
  la passe : 18 critères, 11 tâches, 9 mutations, 5 questions.

- 2026-12-26 — **Décisions du Project Lead** : Q2, Q4 et Q5 tranchées, et la première période écourtée (AC-7). Restent
  ouvertes Q1 (données de démonstration) et Q3 (local à TVA mixte), non encore posées.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 4 (L4 à L7), plus L3, commun à la 80-4a ; le MEDIUM de la
  80-5a (M1) touche aussi Q5. Aucun réfuté, tous corrigés : lecture verrouillante à l'effacement d'un objet ; geste pour
  libérer un bail archivé sans fin ; phrases du manuel et du guide que la réactivation contrôlée rend fausses ; avis
  d'année non réglée d'un bail annuel ; liste des régimes en binaire. Tendance, L communs compris : passe 1, 3 MEDIUM et
  9 LOW ; passe 2, 0 MEDIUM et 5 LOW. Après la passe : 18 critères, 11 tâches, 9 mutations, 2 questions ouvertes (Q1, Q3).

- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`).
  Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 7 (L5 à L11), plus L4, commun à la 80-4a. Tous d'origine,
  aucun réfuté. **Corrigés** : échéance de Q3 (L5) ; objet et immeuble archivés prouvés à la création, à la réactivation
  et au `PUT`, mutation M10 (L6) ; `JOINS` inchangé (L7) ; objet effacé pendant l'attente (L8) ; `field: "amounts"` (L9) ;
  test de neutralisation reporté sur `remark` (L10) ; `409` et non `400` à la réactivation, d'après la convention du
  dépôt (L11). Tendance, LOW communs compris : passe 1, 3 MEDIUM et 9 LOW ; passe 2, 0 et 5 ; passe 3, 0 et 8. Après la
  passe : 18 critères, 11 tâches, 10 mutations, 2 questions ouvertes (Q1, Q3).

- 2026-12-26 — **Validation, passe 4** (ciblée sur la remédiation de la passe 3, contexte frais, Sonnet 5.6 ; rapport hors
  dépôt, `kesh-gate-logs/e80/`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3, tous de cette fiche et de texte, tous corrigés :
  test déterministe de l'objet effacé pendant l'attente (P4-L1) ; échéance de Q3 avancée au T4 (P4-L2) ; jointures propres
  à la liste et à son compte (P4-L3). Contrôle par `grep`, sans passe de plus. Tendance, LOW communs compris : passe 1,
  3 MEDIUM et 9 LOW ; passe 2, 0 et 5 ; passe 3, 0 et 8 ; passe 4, 0 et 3. Modèles des passes 2 à 4 : Opus 5.6,
  Fable 5.2, Sonnet 5.6 (celui de la passe 1 n'est pas noté dans son rapport). 18 critères, 11 tâches, 10 mutations, 2 questions ouvertes (Q1, Q3). **Validation
  terminée.**

- 2026-12-26 — **Décision du Project Lead** : Q1 tranchée, aucun bail dans les données de démonstration pour l'instant ; la
  fiche la suivait déjà. Renvois à la 80-4c mis à jour après sa coupe : l'écran du bail et le rétablissement de
  `leases.spec.ts` sont à la **80-4c-bis**. Aucune règle de code ne change. 18 critères, 11 tâches, 10 mutations,
  1 question ouverte (Q3).
- 2026-12-26 — **Décision du Project Lead** : Q3 tranchée (D9), selon la recommandation. Aucune règle de code ne change.
  Aucune question ouverte.
- 2026-12-26 — **Release visée : 0.31.0** (décision du Project Lead) ; la 0.30.0 devient une release de TVA seule. Portés aussi :
  `standingOrder` dans chaque élément de la liste (AC-14), demandé par la 80-4c-bis, avec son test ; « supprimer » pour
  `BUILDING_UNIT_IN_USE` (AC-17) ; nom du chapitre et ouverture par le menu (80-6). 18 critères, 11 tâches, 10 mutations,
  aucune question ouverte. *Repris de `ea54be82c` (branche `story/80-4-fiches`) en cours de développement.*
- 2026-12-26 — **Développement terminé** (T0 à T9 ; T10 et le rejeu de `sidebar-navigation.spec.ts` à l'orchestrateur).
  Dix mutations sur dix rougissent ; un écart à l'AC-18 (test unitaire du frontend), détail au Dev Agent Record.
- 2026-12-26 — **Fusion de la 80-4a corrigée** (`81b26b436`, revue de code terminée). Quatre conflits, les deux intentions
  gardées. Le marqueur du manuel « archiver un élément déjà archivé », R2001 à la 80-4a, devient **R2018** (R2001 est
  pris ici, R2017 par la 80-6a). `populate` d'`onboarding_audit_e2e.rs` pose un bail et son montant sur l'objet de la
  80-4a : `leases` et `lease_amounts` quittent `EMPTY_BEFORE_RESET`.
- 2026-12-26 — **Revue de code, passe 1** (complète, contexte frais, Opus 5.6, sur `49a39bd32` ; rapport hors dépôt,
  `kesh-gate-logs/e80/`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 6 ; aucun réfuté. **Corrigés** : loyer d'**un mois**, dit au
  guide, au manuel (R2019) et aux doc-comments (M1) ; refus du locataire et de l'objet changés, qui distinguent le bail
  neuf de l'erreur de saisie, repli, quatre catalogues et R2013 (M2 ; une fiche de bail n'a pas de suppression,
  « archiver » reste le bon geste) ; valeurs absentes d'un `PUT` (L2) ; « dès le » (L3) ; verrou de l'objet au `PUT` et à
  la réactivation, test `put_et_reactivation_attendent_l_objet` (L5). L6 était résolu par la fusion de la 80-4a. L1 et L4
  sont écrits aux Dev Notes. Retirer le verrou de l'objet du `PUT`, puis de la réactivation, fait rougir le test neuf.
  *Contrôles après la remédiation* : fmt, clippy du workspace ; kesh-core, kesh-db et kesh-i18n entiers (3768 verts,
  3 ignorés) ; kesh-api, `lib`, `leases_e2e`, `buildings_e2e` et `textes_coherents` (1218 verts, 6 ignorés) ; 11119 tests
  unitaires du frontend ; manuel utilisateur compilé hors dépôt. Gate complet et E2E non lancés. Passe suivante à lancer.
- 2026-12-26 — **Revue de code, passe 2** (complète, contexte frais, Sonnet 5.6, sur `6af4e33d9`, fusion `2915f478e`
  comprise ; rapport hors dépôt, `kesh-gate-logs/e80/`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 3, tous de texte, corrigés et
  contrôlés par `grep`, sans passe de plus : charges « au décompte » que Kesh ne facture pas (notes de version) ; remède
  de R2014 pour un objet ou un immeuble archivé ; commentaire de `backup.rs`, où la 80-5a remplace la 80-2a (le rapport
  annonçait une table de lien : réfuté, la fiche 80-5a garde `invoices.lease_id`). Fusion jugée saine. Droits par rôle,
  axe non exercé par la passe, relus par l'orchestrateur dans `lib.rs` : écritures dans `comptable_routes`, lectures à
  tout rôle authentifié. Tendance : passe 1, 0/0/2/6 ; passe 2, 0/0/0/3. **Revue terminée** ; gate complet et E2E complet
  à lancer.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6 (`claude-opus-5-6`), 2026-12-26, `bmad-dev-story`.

### Debug Log References

**T0 — étape 0 (2026-12-26, branche à `61562cd68`, `origin/main` à `d739ad788`).**

- La migration reste non publiée : `git tag --contains 41c49b803` et `git ls-tree origin/main
  crates/kesh-db/migrations/20261224000002_leases.sql` rendent une sortie vide.
- **La 80-4a livrée garde les noms attendus** : `buildings`, `building_units`, `uq_*`, les routes et les codes
  `BUILDING_*`. `buildings::delete_unit` passe déjà par `retry_on_deadlock` à sa route.
- **Lignes citées relues, aucune prémisse fausse** : 113 migrations ; `TABLES_EXPORTEES` à 43 et la sauvegarde à 57 ;
  garde des décimales `(54, 33, 18, 3)` ; seize tests dans `leases.spec.ts`, aucun `test.describe` ; seul
  `sidebar-navigation.spec.ts` ouvre aussi la liste des baux ; plus grand marqueur du manuel : R2000 ; le `grep` des
  sites rend vingt-trois fichiers sous `crates` et `docs`, hors squash.

**T2 — migration.** 113 migrations appliquées sur `kesh_80_4b`. SQL de retour de l'en-tête joué : schéma identique à celui
d'une base arrêtée à la 112e (`mariadb-dump --no-data`) ; migration rejouée, schéma identique au premier. Le site P6 de
`migrations_upgrade_path.rs` résout par version : inchangé.

**T9 — mutations**, jouées sur l'arbre final, chacune restaurée et son fichier touché :

| | Tests rouges |
|---|---|
| M1 | `chevauchement_refuse`, `chevauchement_d_un_seul_jour_refuse` |
| M2 | `deux_baux_simultanes_du_meme_objet` |
| M3 | `chevauchement_d_un_seul_jour_refuse`, `allonger_la_fin_en_chevauchement_refuse` |
| M4 | `reactivation_en_chevauchement_refusee` |
| M5 | `bail_archive_ne_bloque_pas` |
| M6 | `forfait_et_acompte_refuses` |
| M7 | `locataire_ne_se_change_pas` |
| M8 | `objet_d_une_autre_societe_refuse` |
| M9 | `prochain_loyer_trimestriel_saute_au_trimestre`, `prochain_loyer_d_une_entree_en_cours_de_periode`, `prochain_loyer_aucun_si_la_fin_le_precede_au_trimestre` |
| M10 | `reactivation_refusee_si_l_objet_ou_l_immeuble_est_archive` |

Verrou de l'objet retiré **seul** : la fiche annonçait une mutation survivante ; elle **rougit**
(`deux_baux_simultanes_du_meme_objet`), parce que le test attend nommément la requête `FOR UPDATE` de l'objet. Ce n'est
pas une preuve que le refus manquerait sans ce verrou.

**Contrôles exécutés après la restauration.** `cargo fmt --check` ; clippy `-D warnings` sur tout le workspace ; binaires
entiers de kesh-core, kesh-db et kesh-i18n : 3766 verts, 3 ignorés ; kesh-api, `lib` et onze binaires (`leases_e2e`,
`buildings_e2e`, `textes_coherents`, les deux registres d'audit, export et import d'installation, `exports_global_e2e`,
`onboarding_audit_e2e`, `services_motif`, `services_rollout`) : 1536 verts, 9 ignorés. Frontend : `check` sans erreur,
`lint-i18n-ownership`, 11119 tests unitaires, `build`. Les deux manuels compilent sur une copie hors dépôt, sans renvoi
indéfini. **Non exécutés** : gate complet, E2E complet et `sidebar-navigation.spec.ts` (T7, T10), laissés à
l'orchestrateur.

### Completion Notes List

- AC-1 à AC-18 réalisés ; T10 reste à l'orchestrateur, et le rejeu de `sidebar-navigation.spec.ts` du T7 avec lui.
- **Écart à l'AC-18** : trois tests unitaires de `lease-helpers.test.ts` comparent le guide de l'API à la table des refus
  de l'écran. Aucun fichier de production ne change ; le test porte une liste close des **six** codes neufs sans place à
  l'écran, que la **80-4c-bis** doit vider.
- **Au-delà des tests de la fiche** : deux tests d'interblocage rejoué (création, archivage), la suppression d'un objet
  qui attend la création de son bail, la requête de liste illisible (`400` JSON).
- **Manuel** : règles neuves R2001 à R2016, puis R2019 ; Q3 à R1946. PDF non régénérés.
- **Recette visuelle** : aucun écran touché, aucune capture.
- **Bases persistantes à recréer** : la migration change d'empreinte ; toute base qui porte l'ancienne (`kesh` de dev,
  `kesh_80_4a`, installations de démonstration de la branche) refuse de démarrer. À partir d'ici, elle ne se récrit plus
  sans accord du Project Lead.
- La 80-4a corrigée (`81b26b436`) est fusionnée ici.

### File List

- `_bmad-output/implementation-artifacts/80-4b-bail-repris-serveur.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/exports/csv_tables.rs`
- `crates/kesh-api/src/exports/global.rs`
- `crates/kesh-api/src/pre_upgrade_backup/tests.rs`
- `crates/kesh-api/src/routes/leases.rs`
- `crates/kesh-api/tests/admin_full_export_e2e.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/exports_global_e2e.rs`
- `crates/kesh-api/tests/leases_e2e.rs`
- `crates/kesh-api/tests/onboarding_audit_e2e.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-core/src/leases/mod.rs`
- `crates/kesh-core/src/leases/tests.rs`
- `crates/kesh-db/migrations.sha384`
- `crates/kesh-db/migrations/20261224000002_leases.sql`
- `crates/kesh-db/src/backup.rs`
- `crates/kesh-db/src/entities/lease.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/accounts.rs`
- `crates/kesh-db/src/repositories/buildings.rs`
- `crates/kesh-db/src/repositories/leases.rs`
- `crates/kesh-db/test-schema/0001_schema_squash.sql`
- `crates/kesh-db/tests/leases_repository.rs`
- `crates/kesh-i18n/locales/de-CH/messages.ftl`
- `crates/kesh-i18n/locales/en-CH/messages.ftl`
- `crates/kesh-i18n/locales/fr-CH/messages.ftl`
- `crates/kesh-i18n/locales/it-CH/messages.ftl`
- `docs/api-external.md`
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`
- `docs/manual/fr/chapitres/utilisateur/annexes.tex`
- `docs/manual/fr/chapitres/utilisateur/exports-de-souverainete.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
- `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`
- `docs/migrations-idempotence-audit.md`
- `frontend/src/lib/features/leases/lease-helpers.test.ts`
- `frontend/tests/e2e/leases.spec.ts`
