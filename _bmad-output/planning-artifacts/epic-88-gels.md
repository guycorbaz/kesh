# Epic 88 — Gels de compte et emboîtement des gels (partie indépendante)

*Kickoff le 2026-12-03.* **Numéro attribué le 2026-12-05 par le mainteneur : Epic 88** (TVA-8 dans la conception ;
clés provisoires `tva8-…` devenues `88-…`, fiches et registre renommés ; la migration garde son en-tête d'origine,
P8). La branche garde son nom. Branche `epic/tva-8-gels`, partie de `main` à `fb291efc2` (v0.23.0). L'epic n'entre dans `main` que
terminé ; il est le dernier des huit epics de la TVA opposable, mais sa partie « gels » ne dépend d'aucun autre et
se construit en parallèle de TVA-1.

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 1.3 « le gel par
écriture », § 6.1, § 7, § 9, § 10, § 11 risque 5, § 12 section *TVA-8*). Les fiches recopient ce qu'elles en
retiennent : elles font foi pour le développement.

**Type de release** : `b` — une migration en DDL seul, **non breaking** (`kesh_version_min_required` inchangé) ;
comme toute migration, elle empêche le binaire précédent de démarrer, d'où la sauvegarde complète obligatoire avant
la mise à jour. ⚠️ Un changement de contrat de l'API : `409 ACCOUNT_FROZEN` sur des gestes qui réussissaient (sur un
compte gelé seulement ; aucun compte n'est gelé à la mise à jour, les colonnes naissent vides) ; routes neuves de pose
et de levée du gel.

## Principes retenus de la conception

1. **Le gel se vérifie au niveau de l'écriture** : la modification d'une écriture remplace toutes ses lignes ; un gel
   tenu par identifiant de ligne se perdrait au premier `PUT`.
2. **Deux bornes par compte**, deux dates nullables : `frozen_full_through` (gel complet : l'écriture qui porte une
   ligne du compte datée jusqu'à la borne est en lecture seule) et `frozen_amounts_through` (gel des montants :
   montant, compte, date, création et suppression refusés ; attributs encore modifiables).
3. **Pose** par l'Administrateur ou le Comptable ; **levée** par l'Administrateur seul, avec motif, audit
   `account.frozen` et `account.unfrozen`, sur le modèle du verrou de période. Une contre-passation datée après la
   borne reste permise.
4. **Le plus strict l'emporte** : une seule fonction de décision combine les gels (verrou de période, exercice clos,
   gel complet, gel des montants ; décompte déposé à brancher par TVA-4.1) et rend, pour chaque geste, le refus le
   plus strict **avec sa cause**. L'écran dit pourquoi une écriture est en lecture seule.
5. **Tous les chemins d'écriture sont inventoriés** (risque 5 de la conception) : inventaire clos des sites qui
   écrivent `journal_entries` ou `journal_entry_lines`, chacun gardé ou exception nommée.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 88-1a — Gel de compte : bornes, pose et levée | colonnes `accounts.frozen_full_through`, `frozen_amounts_through` ; pose (Admin, Comptable) et levée (Admin, motif) ; audit ; écran du plan comptable ; manuel ; API | — | oui | — |
| 88-1b — Refus `ACCOUNT_FROZEN` sur tous les chemins d'écriture | fonction de décision pure (kesh-core) ; création, modification, suppression, contre-passation, lettrage, réaffectation analytique ; `PUT` des seuls attributs sous gel des montants ; inventaire clos des écrivains ; `409 ACCOUNT_FROZEN` (et `failed[]` des lots) | — | non | 88-1a |
| 88-2 — Le plus strict l'emporte | `edit_permission` unique sur les gels existants et les gels de compte, verdict par geste avec cause ; fiche d'écriture qui dit la cause et ce qui reste permis ; manuel | — | non | 88-1b |

**Hors de cette partie** (reste de TVA-8, écrit au rapport de l'epic) : 8.3 « Prix saisis TVA comprise » (dépend de
TVA-5, colonnes posées en 5.2) ; 8.4 « Manuel et guide de l'API de la TVA » (dépend de toutes, closes #1692) ; 8.5
« Solde » ; le branchement du gel « décompte déposé » dans la fonction de décision (TVA-4.1) ; l'appel de la fonction
par le geste « attributs de ligne » (TVA-2.2, qui en porte l'écriture).

**Le geste « attributs de ligne »** (`PATCH /api/v1/journal-entries/:id/line-attributes`) est placé par la conception
en TVA-2 (story 2.2) : TVA-8 ne l'écrit pas, pour qu'il n'existe pas deux fois. TVA-8 fournit la fonction de décision
(geste « attributs de TVA » et « autres attributs ») que 2.2 appellera ; en attendant, sous gel des montants, le `PUT`
d'une écriture qui ne change ni date, ni compte, ni montant reste permis (88-1b).

## Story de solde — plafond

Les LOW de revue dans le périmètre se corrigent dans la story (règle du mainteneur du 2026-11-27) ; les autres
s'écrivent au registre comme issues à ouvrir. **Plafond de la solde (8.5, hors de cette partie) : 3 issues.**

## Issues peu coûteuses des modules touchés

Aucune déclarée au kickoff : la liste des P3 et P4 des modules touchés n'a pas pu être relue (pas d'accès GitHub
pour ce travail). Question au mainteneur.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `crates/kesh-db/test-schema/`, `docs/migrations-idempotence-audit.md` (compteurs) | 88-1a | TVA-1 (`accounts.default_vat_code_id`, colonnes de ligne) ; tout epic à migration ; compteurs recomptés après fusion |
| `crates/kesh-db/src/entities/account.rs`, `crates/kesh-db/src/repositories/accounts.rs`, `crates/kesh-api/src/routes/accounts.rs` | 88-1a | TVA-1 (code par défaut du compte) |
| `crates/kesh-api/src/routes/admin.rs` (restauration, trace d'un gel reculé), `crates/kesh-api/src/exports/csv_tables.rs` | 88-1a | 41, #1609 |
| registres des tests de structure : `dates_recues_garde.rs`, `admin_pat_denied_e2e.rs`, `audit_route_registry.rs`, `audit_label_registry.rs` | 88-1a | tout epic à route neuve |
| `crates/kesh-db/src/errors.rs`, `frontend/…/journal-entries/form-helpers.ts`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md` (ordre des verrous, Pattern 5, 88-1b seule) | 88-1b, 88-2 | TVA-1 (1.4, 1.5), TVA-2 (2.2) |
| `crates/kesh-api/src/services/ecritures.rs`, `crates/kesh-api/src/mcp/outils/ecritures.rs` | 88-2 | TVA-2 (2.2) |
| `crates/kesh-db/src/repositories/journal_entries.rs` (gardes de création, `PUT`, suppression, `modification_blocker`) | 88-1b, 88-2 | TVA-1 (1.4), TVA-2 (2.2), TVA-4 (4.1), 51 |
| `crates/kesh-db/src/repositories/{letterings,project_reassignment}.rs` | 88-1b | TVA-2 (2.2 suit le patron de la réaffectation) |
| `crates/kesh-api/src/errors.rs`, `routes/{reconciliation,provider_accept}.rs` (refus des lots) | 88-1b | 74 |
| `frontend/src/routes/(app)/accounts/`, `frontend/…/journal-entries/` (fiche d'écriture) | 88-1a, 88-2 | TVA-1 (1.5), 51 |
| `crates/kesh-core/src/accounting/freezes.rs`, `crates/kesh-db/src/repositories/grouped_settlements.rs`, `frontend/src/lib/features/open-items/{open-items.types,open-items-labels}.ts`, `crates/kesh-api/tests/{journal_frozen_inventory,textes_coherents}.rs` | 88-1b, 88-2 | 74 (prestataires) |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex`, `admin-manual.tex`, `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml` | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* ⚠️ En tête : sauvegarde complète
(base, `.keshbackup`, dossier des documents) avant la mise à jour — une migration, non breaking.

## Questions au mainteneur (ouvertes)

Celles de la conception (§ 13, question 10 sur le gel de compte à deux bornes) ; s'y ajoutent celles des fiches,
reportées au registre `_bmad-output/implementation-artifacts/epic-88-choix-autonomes.md`.
