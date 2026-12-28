# Story 86-3b — L'activité des exportations

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-17, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête 79e1563de), à la suite de la décision du décideur TVA sur Q-3-8 (registre, entrée « Décisions du décideur TVA
sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés »). Fiches sœurs lues : 86-1a (code de la branche
`story/86-1a-activites-taux-nets-domaine`, tête de6776cee, statut `review`), 86-1b, 86-2, 86-3 (statut `drafted` après
la même décision), 86-4a, 86-5a1, 86-5b, 86-9. Lignes citées : ce commit, sauf mention ; elles se relisent à l'étape 0
(T0), après la fusion de 86-1a, 86-1b et 86-3 dans la branche de l'epic. -->

## Story

En tant qu'**assujetti au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire qui exporte**,
je veux pouvoir **rattacher une ligne d'exportation à l'activité dont elle relève** (champ « activité » facultatif),
afin que la part de chaque activité dans mon chiffre d'affaires compte ses exportations (Info TVA 12, ch. 15.1 et 15.3 :
la part se mesure « y compris les prestations exonérées ») et que Kesh ne m'avertisse d'une caducité ou d'un
dépassement régulier que sur un chiffre juste.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6). Story **née de la décision du décideur TVA sur Q-3-8**
  (2026-12-17) : « si ce champ fait sortir une story de sa taille, proposer une story à part dans l'epic, plutôt qu'un
  report ». 86-3 était déjà à six modules sous dérogation (86-3, § Dérogation) ; le champ en ajoute un septième chantier
  (migration, saisie, geste « attributs de ligne », sauvegarde) : story à part, **onzième de l'epic** (C-3b-1).
- **Serveur et écran**, en deux temps stricts comme 86-3 (§ Dérogation à la règle de splitting).
- **Une migration** : `crates/kesh-db/migrations/20261218000002_journal_line_vat_activity.sql` (C-3b-2 : seconde
  migration de l'epic, à côté de celle de 86-1a, qui n'est pas modifiée).
- **Contrat de l'API : ajouts seulement** — `activityId` facultatif dans `vat` d'une ligne d'écriture (saisie, réponse,
  `PATCH …/line-attributes`) ; un refus neuf `400 VAT_LINE_ACTIVITY_NOT_ALLOWED` qui ne vise que des corps portant ce
  champ neuf ; `409 VAT_ACTIVITY_IN_USE` étendu aux lignes d'écriture (une activité employée par une ligne ne se supprime
  pas, comme une activité employée par un code).
- **Aucune issue rattachée.**

## Ce que la décision demande (recopié, fait foi pour le développement)

**Décision du décideur TVA sur Q-3-8 (2026-12-17)** : « Une exportation compte à la part de son activité. Un champ
« activité » **facultatif** sur les lignes d'exportation (vente au chiffre 220, code exonéré sans activité). Tant qu'il
n'est pas renseigné, le tableau des parts montre une ligne « exportations non ventilées par activité : X CHF », et la
garde par majorant les compte. »

Ce que fait chaque story :

| Part de la décision | Story |
|---|---|
| Calcul : une exportation rattachée entre au chiffre de son activité ; une non rattachée au total, à la ligne « non ventilées » et au majorant | **86-3** (AC-9 : `LigneDActivite` porte la nature de la ligne et une activité facultative ; tests avec des exportations rattachées) |
| Réponse de `…/shares` : `unallocatedExemptTurnover` par année ; ligne « non ventilées » du tableau | **86-3** (AC-11, AC-12) |
| Le champ lui-même : colonne, saisie, réponse, geste « attributs de ligne », audit, sauvegarde, lecture par les parts | **86-3b** (cette story) |

Avant 86-3b, toutes les exportations sont « non ventilées » (86-3 lit `activity_id = None` pour toute ligne au chiffre
220) ; après, la lecture des parts de 86-3 (`lire_parts`) lit la colonne et le calcul de 86-3 fait le reste, **sans
changement du calcul**.

## Contexte au code (relevé à 79e1563de ; 86-1a à de6776cee)

| Besoin | Où c'est aujourd'hui | Ce que la story fait |
|---|---|---|
| Attributs TVA d'une ligne | `crates/kesh-core/src/accounting/vat_lines.rs:105` `LineVat { code_id, role, group, base_amount }` (37 constructions dans 26 fichiers, `grep -rn "LineVat {" crates`) ; colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (`20261204000001_journal_lines_vat.sql:68-90`, CHECK `chk_jel_vat_all_or_none`) | champ neuf `activity_id: Option<i64>` dans `LineVat` ; colonne neuve `journal_entry_lines.vat_activity_id` (AC-1, AC-2) |
| Corps de la saisie | `crates/kesh-api/src/routes/journal_entries.rs:115` `VatLineRequest { code_id, role, group, base_amount }`, `:242` `VatLineResponse` ; analyse `parse_vat_line` | `activityId` facultatif (AC-4) |
| Geste « attributs de ligne » | `routes/journal_entries.rs:1960` `LineAttributesLineRequest.vat` (« un `vat` posé remplace l'objet entier ») ; `kesh-db/src/repositories/line_attributes.rs` (ordre des verrous et refus, pas 1 à 10) | `activityId` passe par `vat`, sans attribut neuf (AC-5) |
| Contrôles d'une écriture | `kesh-core` `controler_lignes` (`vat_lines.rs`), `CodeLu { kind, form_box, methods, … }` (`:125`) ; `controler_tva_in_tx` (`kesh-db/src/repositories/vat_lines.rs:179`) | une règle pure neuve, un contrôle d'appartenance au dépôt (AC-3) |
| Audit d'une écriture | `kesh-db/src/repositories/journal_entries.rs:1774-1787` (clé `vat` de l'instantané d'une ligne : `codeId`, `role`, `group`, `baseAmount`) | `activityId` quand il est posé (AC-6) |
| Lecture des lignes codées | `kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses` (`LigneBrute`, `LigneCodeeLue`, `kesh-core/src/accounting/vat_form.rs:421`, 10 constructions) | colonne lue, champ `activity_id` (AC-7) |
| Parts des activités | 86-3 : `lire_parts` (AC-10), `calculer_parts` (AC-9, nature et activité facultative de `LigneDActivite`) | `lire_parts` pose l'activité d'une ligne d'exportation depuis la ligne (AC-7) |
| Emplois d'une activité | 86-1a : `vat_activities::EMPLOIS = [("vat_codes", "activity_id")]` (`vat_activities.rs:32`), `references_of_in_tx` (`:232`, « chaque table d'`EMPLOIS` porte `company_id` ») ; refus `409 VAT_ACTIVITY_IN_USE` (86-1b) | ligne d'écriture ajoutée aux emplois, **par jointure** sur `journal_entries` (la table des lignes n'a pas de `company_id`) (AC-8) |
| Sauvegarde | `kesh-db/src/backup.rs:388-400` (86-1a : absences admises `vat_activities`, `vat_net_rates`, `vat_codes.activity_id`) | absence admise `journal_entry_lines.vat_activity_id` (AC-9) |
| Écran de saisie | `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` (cellules TVA d'une ligne, `:696`, `:712`), `LineAttributesDialog.svelte` (`:266`, `:445`), types `journal-entries.types.ts:46` (`VatLineResponse`), `:55` (`VatLineRequest`) ; magasin des activités de 86-2 (`vat-activities-store.svelte.ts`, C-2-4) ; prédicat `methodeTdfn` (86-3, AC-14b) | sélecteur facultatif « Activité » (AC-10) |

## Critères d'acceptation

### A. Serveur (temps i)

**AC-1 — Migration** `20261218000002_journal_line_vat_activity.sql` (horodatage après `20261218000001` de 86-1a, avant
`20261219*`, pris par l'Epic 87 ; ordre recontrôlé à l'intégration) — **DDL seul, non breaking** (P1 : `ADD COLUMN`
nullable, clé étrangère, index, `CHECK` ; aucune opération P3 ; `kesh_version_min_required` inchangé, aucun bump) :

```sql
ALTER TABLE journal_entry_lines
    ADD COLUMN vat_activity_id BIGINT NULL
        COMMENT 'Activité d''une ligne d''exportation (TDFN, taux forfaitaire), NULL = non ventilée',
    ADD CONSTRAINT fk_jel_vat_activity FOREIGN KEY (vat_activity_id)
        REFERENCES vat_activities(id) ON DELETE RESTRICT,
    ADD CONSTRAINT chk_jel_vat_activity_on_base
        CHECK (vat_activity_id IS NULL
            OR (vat_code_id IS NOT NULL AND BINARY vat_role = BINARY 'base')),
    ADD INDEX idx_jel_vat_activity (vat_activity_id);
```

En-tête de la migration sur le modèle de `20261218000001_vat_activities.sql` : (a) non breaking ; (b) P7 : DDL seul ;
(c) le SQL qui la défait (`DROP FOREIGN KEY`, `DROP CONSTRAINT` (*corrigé le 2026-12-27 : `DROP CHECK` n'existe pas dans MariaDB*), `DROP INDEX`, `DROP COLUMN`, puis `DELETE FROM
_sqlx_migrations WHERE version = 20261218000002`) ; (d) fenêtre d'import (AC-9) ; (e) DDL non transactionnel ; (f)
tests de schéma. **P5** : ligne de `docs/migrations-idempotence-audit.md` (`tracked-by-sqlx`), total et partitions
**recomptés depuis le tableau** ; **P6** : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` inspecté, chaque
site cité au Change Log ; **P7** : aucun tri (DDL seul ; `every_data_backfill_migration_is_triaged` reste vert) ; squash
`crates/kesh-db/test-schema/` régénéré par `scripts/regen-test-schema.sh` (sous `place.sh`), `migrations.sha384` mis à
jour. Tests de schéma (`crates/kesh-db/tests/journal_lines_vat_schema.rs`, à la suite des existants) : activité sur une
ligne `base` codée → accepté ; sur une ligne `tax` → `CHECK` ; sans code → `CHECK` ; activité inexistante → clé
étrangère ; `DELETE` d'une activité employée par une ligne → 1451.

**AC-2 — Le champ porté par `LineVat`** (`kesh-core`) : `pub activity_id: Option<i64>` — « l'activité d'une ligne
d'exportation (TDFN, taux forfaitaire) ; `None` = non ventilée, et toujours `None` hors de ce cas ». Chaque construction
existante pose `None` (inventaire recompté au Change Log par `grep -rn "LineVat {" crates`, avant et après ; **pas de
`..Default::default()`**, la structure n'en a pas). Les chemins automatiques (documents, règlements, avoirs, recodage,
assistant, diminutions) posent `None` : une ligne d'exportation écrite par un document est non ventilée (C-3b-4). La
contre-passation recopie `LineVat` entier, activité comprise (elle annule la ligne, part comprise). Le dépôt lit et écrit
la colonne partout où il lit et écrit `vat_code_id` (`LINE_OWN_COLUMNS`, les deux `INSERT` de `journal_entries.rs:214`,
`:241`, la lecture des lignes, `vat_columns_match` de `line_attributes.rs`).

**AC-3 — Contrôles** (rang après les contrôles existants de `controler_lignes`, qui ne changent pas) :

- **règle pure** neuve de `kesh-core` (`vat_lines.rs`, après `controler_lignes` et après la fonction de 86-3) :
  `controler_activites_d_exportation(lignes, statut, codes) -> Result<(), RefusTva>` ; une ligne qui porte
  `activity_id` est refusée `400 VAT_LINE_ACTIVITY_NOT_ALLOWED` (variante neuve de `CodeRefusTva`, rang = la ligne) si
  (a) son rôle n'est pas `base`, ou (b) son code n'est pas un **code de vente au chiffre `CHIFFRE_EXONEREES`** (`kind`
  vente et `form_box == Some(CHIFFRE_EXONEREES)` de `kesh_core::accounting::vat_form`, **jamais par son nom** ; un code
  d'activité a déjà son activité), ou (c) la méthode de l'année de la date n'est ni la TDFN ni le taux forfaitaire
  (`VatMethod::impot_au_decompte`, posé par 86-4a, `cb0f55c25`, C-4a-14 ; employé par 86-3, C-3-23), statut non assujetti compris. `details: { line, reason }`,
  `reason` ∈ `role`, `code`, `method` ;
- **au dépôt** (`controler_tva_in_tx`, même transaction) : l'activité est une activité **de la société** (lecture des
  activités nommées, `vat_activities::find_by_ids_for_company` s'il existe à T0, sinon une requête `IN` filtrée par
  `company_id` dans `vat_activities.rs`) ; absente ou d'une autre société → `404 VAT_ACTIVITY_NOT_FOUND` (code de
  86-1b), `details: { id }`. Une activité **inactive** est admise (signaler, jamais bloquer : une écriture ancienne se
  modifie sans perdre son rattachement ; le sélecteur ne propose que les actives, AC-10).

Tests unitaires (`vat_lines_tests.rs`, tests d'abord) : les trois raisons, chacune avec sa sonde positive (ligne `base`
d'un code au chiffre 220 en TDFN → admise ; même ligne en `flat_rate` → admise ; en effective → `method`) ; un code au
chiffre 221 → `code` ; un code d'activité → `code`. **Porteur de la raison et sites à compléter** (relevés à la tête de branche) : `RefusTva` (8 constructions, `grep -rn "RefusTva {" crates`) reçoit un champ `motif_activite: Option<MotifActivite>` (`role`, `code`, `method`, `as_str`), sur le modèle de `motif_non_assujetti` ; la variante neuve s'ajoute à `CodeRefusTva::as_str`, à `vat_line_db_refusal` (`errors.rs:2221`, `details["reason"]`, message par raison, trois clés `error-vat-line-activity-*` dans les quatre locales), à `refus_repliable` (`diminutions_tva.rs:206`, `match` exhaustif : `false`, un document ne pose jamais d'activité) et à `vat-refusals.ts` (frontend). Le test de `ABSENCES_ADMISES_EPIC_37` exige `migration: 20261218000002` et un `ALTER TABLE journal_entry_lines … ADD COLUMN vat_activity_id` (AC-1 le satisfait).

Tests e2e (`journal_entries_vat_e2e.rs`) : `POST` et `PUT` d'une
exportation rattachée → `201`/`200`, la réponse porte `vat.activityId` ; activité d'une autre société → `404` ; les
trois refus de forme.

**AC-4 — Saisie** (`routes/journal_entries.rs`) : `VatLineRequest.activity_id: Option<i64>` (`#[serde(default)]`,
entier ; absent ou `null` = non ventilée), passé à `LineVat` par `parse_vat_line` ; `VatLineResponse.activityId` rendu
seulement quand il est posé (une réponse sans exportation rattachée est identique à l'octet : test qui le garde). Le
`PUT` remplace les lignes : un client qui n'envoie pas `activityId` le retire (comme `baseAmount`) — écrit à
`docs/api-external.md`.

**AC-5 — Geste « attributs de ligne »** : `activityId` voyage dans `vat` (un `vat` posé remplace l'objet entier, sans
attribut neuf) ; changer la seule activité d'une ligne est un changement de `vat` (déclencheur de TVA vrai : gels
`VatAttributes` et contrôles de l'AC-3 appliqués, pas 7 à 9) ; « rien à faire » compare aussi l'activité
(`vat_columns_match`). Tests e2e (`journal_entries_line_attributes_e2e.rs` ou le fichier du geste relu à T0) : poser,
changer, retirer l'activité d'une ligne d'exportation d'une écriture **écrite par une facture** (cas d'usage : rattacher
après coup une exportation facturée, C-3b-4) → `200` et audit ; même geste sur une période gelée → refus du gel existant.

**AC-6 — Audit** : la clé `vat` de l'instantané d'une ligne (`journal_entries.rs:1777`) porte `activityId` quand il est
posé ; l'audit d'une écriture sans activité reste identique à l'octet (test). `journal_entry.line_attributes_changed`
le porte de même (même fonction).

**AC-7 — Lecture par les parts** : `vat_form::lignes_codees_suisses` lit `l.vat_activity_id` ; `LigneCodeeLue` reçoit
`activity_id: Option<i64>` (les dix constructions posent leur valeur, recomptées) ; le formulaire (86-5a1) **ne le lit
pas** : aucun chiffre du formulaire ni du XML ne change (une exportation reste au chiffre 220 ; `ActivityTurnover`
d'eCH-0217 ne compte que les ventes imposables). `lire_parts` (86-3, AC-10) pose `LigneDActivite.activity_id` d'une
ligne d'exportation depuis `LigneCodeeLue.activity_id` (au lieu de `None`). Tests : intégration `kesh-db`
(`vat_activity_shares_repository.rs` de 86-3, cas ajoutés : exportation rattachée lue avec son activité, non rattachée
lue sans) ; e2e `vat_activity_shares_e2e.rs` : une exportation rattachée entre au `turnover` de son activité et sort de
`unallocatedExemptTurnover` ; **sonde** : la même non rattachée → inverse ; une caducité que le majorant taisait tant que
l'exportation était non ventilée paraît quand elle est rattachée à une **autre** activité (règle 6 (b) de 86-3).

**AC-8 — Emplois d'une activité** (`vat_activities.rs` de 86-1a) : la ligne d'écriture devient un emploi —
`references_of_in_tx` compte aussi `journal_entry_lines` par jointure `journal_entries` (`e.company_id = ?`) ; la
constante `EMPLOIS` reste la liste des sites et son contrôle (toute clé étrangère vers `vat_activities` figure à
`EMPLOIS` ou à `CLES_QUI_NE_SONT_PAS_DES_EMPLOIS`, `vat_activities.rs:31`) passe avec la colonne neuve ; la forme de la
liste (couple table, colonne) s'étend sans second mécanisme (forme exacte choisie à T0, écrite au Change Log). Effet :
`DELETE /vat-activities/{id}` d'une activité employée par une ligne → `409 VAT_ACTIVITY_IN_USE` (et la 1451 d'un emploi
posé pendant le `DELETE` traduite de même) ; le `PUT` qui change le numéro d'une activité employée par une ligne → `409`
de même (86-1b). Tests e2e (fichier des activités de 86-1b).

**AC-9 — Sauvegarde** : `ABSENCES_ADMISES_EPIC_37` (`backup.rs`) reçoit `Absence::Colonne("journal_entry_lines",
"vat_activity_id")` (une sauvegarde antérieure se réimporte, lignes non ventilées) ; un `.keshbackup` écrit après la
migration emporte la colonne et se réimporte à l'identique (test aller-retour : `admin_full_import_e2e.rs` ou le test de
86-1a, relu à T0). L'ordre des tables de l'export ne change pas (`vat_activities` précède déjà `journal_entry_lines` au
rechargement, à recontrôler à T0 contre `backup.rs:133-134`).

### B. Écran, textes, documentation (temps ii)

**AC-10 — Sélecteur facultatif « Activité »** au formulaire d'écriture (`JournalEntryForm.svelte`) et au dialogue des
attributs de ligne (`LineAttributesDialog.svelte`) : il paraît **seulement** sur une ligne de rôle `base` dont le code
est un code de vente au chiffre 220 (`formBox` du code), à une date dont la méthode est la TDFN ou le taux forfaitaire
(`methodeTdfn`, 86-3 AC-14b) ; options = activités **actives** du magasin de 86-2 (numéro et libellé), plus
« Non ventilée » (valeur vide, par défaut) ; une activité inactive déjà posée reste affichée, marquée « inactive ». Le
code change ou la ligne passe en `tax` : l'activité se retire de la ligne (aucun envoi d'un champ que le serveur
refuserait). Pas un nouveau formulaire : un champ de plus dans une cellule existante (règle d'interface du 10.12,
C-0-22 : aucune fenêtre neuve ; le dialogue des attributs de ligne existe déjà). Charte : `Select` commun (FO8, même
écart que 86-3 C-3-27), libellé visible. Types : `VatLineRequest.activityId?: number | null`,
`VatLineResponse.activityId?: number`. Refus `VAT_LINE_ACTIVITY_NOT_ALLOWED` : texte par raison (table des refus de
saisie existante, relue à T0). Vitest : visibilité (code 220 en TDFN ou en taux forfaitaire : oui ; code 220 en effective, code d'activité,
ligne `tax` : non), retrait au changement de code, envoi de `activityId`.

**AC-11 — i18n** (quatre locales, un bloc « Story 86-3b ») : libellé du champ, « Non ventilée », « inactive », trois
textes de refus ; `sitesTotal` de `i18n-keys.test.ts` **recompté** après l'ajout.

**AC-12 — Manuel FR** (`.tex` seulement) : `ecritures-comptables.tex` (§ code TVA des lignes, paragraphe TDFN) — le
champ « Activité » d'une exportation, facultatif ; à quoi il sert (parts des activités, art. 86 OTVA ; Info TVA 12,
ch. 15.1, 15.3) ; une exportation non rattachée reste au total et à la ligne « non ventilées » ; une facture écrit ses
exportations non ventilées, à rattacher par *Attributs de ligne* ; aucun effet sur le formulaire ni le XML. Section des
activités (`rapports-comptables.tex`, écrite par 86-2 et 86-3) : une activité employée par une ligne ne se supprime pas.
**Texte déjà écrit, faux jusqu'à cette story** (revue d'intégration de 86-3, LOW-4 ; renvoi L1 de la revue de code P1 de
86-3) : `rapports-comptables.tex:536`, « Une exportation rattachée à son activité (champ *Activité* de la ligne) », décrit
le champ que pose cette story ; 86-3 lit toujours `activity_id = None` pour une exportation (`vat_activities::lire_parts`).
Cette story le rend vrai et le vérifie contre le code (PDF à la release) ; si elle sortait de la release, le solde
(86-9) retirerait la phrase.

**AC-13 — `docs/api-external.md`** : `activityId` de `vat` (saisie, réponse, `PATCH …/line-attributes`), le refus neuf et
ses raisons, `VAT_ACTIVITY_NOT_FOUND` sur la saisie, `VAT_ACTIVITY_IN_USE` étendu ; « *depuis la release de l'Epic 86* ».
**Texte déjà écrit, faux jusqu'à cette story** (revue d'intégration de 86-3, LOW-4 ; renvoi L1) :
`docs/api-external.md:2811` (§ « Parts des activités », « Base » : le `turnover` d'une activité compte « ses
exportations rattachées (champ d'activité de la ligne) ») ; cette story le rend vrai (lecture de
`journal_entry_lines.vat_activity_id` par `lire_parts`) et le vérifie ; si elle sortait de la release, le solde (86-9)
retirerait la phrase.

**AC-14 — E2E Playwright** : spec `frontend/tests/e2e/vat-tdfn-saisie.spec.ts` (86-3) complétée : écriture TDFN d'une
exportation, activité choisie au sélecteur, enregistrée ; le panneau des parts montre l'exportation dans la ligne de
l'activité et non plus dans « non ventilées » ; rattachement après coup par le dialogue des attributs de ligne.

**AC-15 — Captures** (thème clair, `kesh-gate-logs/`) : le sélecteur sur une ligne d'exportation (fermé, ouvert) ; le
dialogue des attributs de ligne avec le champ ; le panneau des parts avant et après rattachement.

## Tâches

- [x] **T0** — relire chaque ligne citée à la tête de branche (86-1a, 86-1b, 86-2, 86-3 fusionnées) ; inventaires
  `LineVat {` et `LigneCodeeLue {` recomptés ; ligne lue citée au Change Log.
- [x] **T1** — migration, tests de schéma, P5, P6, P7, squash, `migrations.sha384` (AC-1).
- [x] **T2** — `LineVat.activity_id`, dépôt, règle pure et contrôle (AC-2, AC-3) ; tests d'abord.
- [x] **T3** — saisie, geste, audit (AC-4 à AC-6) ; e2e.
- [x] **T4** — lecture des parts, emplois, sauvegarde (AC-7 à AC-9).
- [x] **T5** — écran, textes, manuel, API, E2E, captures (AC-10 à AC-15).
- [x] **T6** — gates et Dev Agent Record.

## Dev Notes

### Ce que cette story ne fait pas

- Le **calcul** des parts et la ligne « non ventilées » : 86-3 (AC-9, AC-11, AC-12), déjà prêt pour une exportation
  rattachée.
- L'activité sur les **lignes de document** (factures, avoirs) : une facture écrit ses exportations non ventilées ; le
  rattachement se fait après coup par le geste « attributs de ligne » (C-3b-4). Si l'usage le demande, un champ de
  ligne de document se pose dans un epic de suite (issue à ouvrir par l'orchestrateur, « on trace toujours »).
- Les **transferts en procédure de déclaration** (chiffre 225) : ils entrent au total (décision Q-3-9, 86-3) sans
  activité, et le majorant les compte (86-3, règle 6 (b)) ; la décision ne leur donne pas de champ.
- Une **proposition automatique** de l'activité (par le compte ou l'article) : aucune (« un appariement propose, il ne
  crée jamais » ; aucun défaut n'est demandé).
- Le formulaire, le XML, les dépôts : inchangés (AC-7).

### Pièges

- `LineVat` n'a pas de `Default` : chaque construction dit ce qu'elle pose (`None` partout sauf la saisie et le geste).
- Le `CHECK` `chk_jel_vat_activity_on_base` et la règle pure disent la même chose à deux niveaux : la règle refuse
  proprement (400 nommant la ligne), le `CHECK` garde la base ; un refus qui arriverait au `CHECK` est un défaut.
- `references_of_in_tx` suppose `company_id` sur chaque table d'`EMPLOIS` : `journal_entry_lines` n'en a pas —
  jointure obligatoire, sinon la requête échoue ou compte d'autres sociétés.
- Le recodage (82-3) ne liste que des lignes sans code : il ne rencontre jamais une ligne rattachée ; il pose `None`.
- Une contre-passation recopie l'activité ; une modification par `PUT` la perd si le client ne la renvoie pas
  (formulaire : la garder dans l'état de la ligne).

### Modules et taille ; dérogation à la règle de splitting

`kesh-db` (migration, schéma, dépôts, sauvegarde), `kesh-core` (`LineVat`, règle), `kesh-api` (saisie, geste), `frontend`
(deux composants), `kesh-i18n`, documentation : **six modules**, et une constante structurelle modifiée dans 26 fichiers
(mécanique : `activity_id: None`). Signal de découpage **déclaré** (C-0-18 : aucune story ne sort plus) ; contreparties :
deux temps stricts — **(i) serveur** AC-1 à AC-9, T0 à T4, nextest complète (migration et dépôts `kesh-db`) et sa revue de
code complète ; **(ii) écran** AC-10 à AC-15, T5, gate frontend et E2E partiel et sa revue de code complète.

### Gates

Temps (i) : `cargo fmt`, `clippy`, **nextest complète** (exception `kesh-db`, migration). Temps (ii) : gate frontend,
E2E partiel (`vat-tdfn-saisie.spec.ts`, `journal-entry-vat-codes.spec.ts`, la spec de l'écran des activités de 86-2, la
spec du dialogue des attributs de ligne). gate-ci et E2E complet : fin d'epic.

### Tests prescrits

| Niveau | Fichier | AC |
|---|---|---|
| schéma `kesh-db` | `journal_lines_vat_schema.rs` | 1 |
| unitaire `kesh-core` | `vat_lines_tests.rs` | 3 |
| intégration `kesh-db` | `vat_activity_shares_repository.rs` (86-3) | 7 |
| e2e `kesh-api` | `journal_entries_vat_e2e.rs`, fichier du geste « attributs de ligne », `vat_activity_shares_e2e.rs`, fichier des activités (86-1b), import de sauvegarde | 3 à 9 |
| Vitest | `JournalEntryForm`, `LineAttributesDialog` (tests existants complétés) | 10 |
| Playwright | `vat-tdfn-saisie.spec.ts` | 14 |

### Mutations prescrites

1. La raison `method` retirée (activité admise en effective) : test « effective → `method` » rouge.
2. La raison `code` jugée sur `kind` seul (un code au chiffre 221 admis) : test « chiffre 221 » rouge.
3. Contrôle de société retiré : e2e « activité d'une autre société → 404 » rouge.
4. `lire_parts` pose `None` comme avant : e2e « exportation rattachée au `turnover` de son activité » rouge.
5. Ligne d'écriture retirée des emplois : e2e `409 VAT_ACTIVITY_IN_USE` rouge.
6. Absence admise retirée : test d'import d'une sauvegarde antérieure rouge.

## Dépendances

- **86-1a** (fusionnée avant le développement) : `vat_activities`, `EMPLOIS`, `references_of_in_tx`, `backup.rs`
  (absences admises). **Aucune modification de sa fiche ni de sa migration** (C-3b-2) ; 86-3b étend son code après la
  fusion.
- **86-1b** : `404 VAT_ACTIVITY_NOT_FOUND`, `409 VAT_ACTIVITY_IN_USE` (étendu ici).
- **86-2** : magasin des activités (`vat-activities-store.svelte.ts`) ; aucun changement de 86-2.
- **86-3** : `VatMethod::impot_au_decompte`, `methodeTdfn`, `lire_parts`, `LigneDActivite` (nature, activité
  facultative), `unallocatedExemptTurnover`, la ligne « non ventilées » du panneau. **86-3 se développe avant 86-3b.**
- **86-5a1** : n'en dépend pas ; ne lit pas `LigneCodeeLue.activity_id`.
- **86-9** : relit `docs/api-external.md` (le champ, le refus, l'emploi étendu) et le manuel.

## Choix autonomes et questions produit

- **C-3b-1** — **Story à part plutôt qu'intégration à 86-3** : 86-3 tient déjà six modules sous dérogation (C-0-15,
  C-0-18) ; le champ ajoute une migration, la saisie, le geste « attributs de ligne », la sauvegarde et les emplois d'une
  activité, soit un chantier de six modules à lui seul. La décision Q-3-8 demande une story à part dans ce cas. 86-3 garde
  le calcul et l'affichage (prêts pour une exportation rattachée), 86-3b le champ. Onzième story de l'epic (la borne de
  dix, C-0-5 / C-0-15, cède à la décision du décideur TVA). Réversible : oui.
- **C-3b-2** — **Seconde migration plutôt qu'un ajout à celle de 86-1a** : 86-1a est en revue de code (statut `review`) ;
  modifier sa migration, jamais publiée, serait permis (P8 : délibéré, bases de dev `kesh_e86*` à reconstruire), mais
  rouvrirait sa boucle de revue sur du code de production pour une colonne qu'elle n'emploie pas. Une migration propre à
  86-3b garde le DDL avec ses tests. Écart à C-0-2 (« une seule migration »), déclaré. Aucun coût de plus pour
  l'utilisateur : même release, une seule sauvegarde avant la mise à jour. **Alternative** (si l'orchestrateur la
  préfère) : instruction pour 86-1a — ajouter l'`ALTER TABLE` de l'AC-1 en fin de `20261218000001_vat_activities.sql`,
  compléter son en-tête (c) et (d), régénérer le squash et `migrations.sha384`, annoncer la reconstruction des bases
  `kesh_e86*` ; 86-3b perd alors son AC-1. Réversible : oui, jusqu'à la première application persistante.
- **C-3b-3** — **Champ dans `LineVat` plutôt que dans `NewJournalEntryLine`** : l'activité d'une exportation est un
  attribut de TVA de la ligne ; elle voyage avec `vat` (saisie, geste, audit, contre-passation) ; `LineVat` compte 37
  constructions, `NewJournalEntryLine` 322 (113 en production). Réversible : oui.
- **C-3b-4** — **Documents non touchés** : une facture d'une année en TDFN écrit ses exportations non ventilées ;
  le rattachement se fait après coup (geste « attributs de ligne »), ou par un champ de ligne de document dans un epic de
  suite. Motif : la décision dit le champ « facultatif » et prévoit l'état non ventilé ; les lignes de document touchent
  l'Epic 85 et 86-4a. Réversible : oui.
- **C-3b-5** — **Refus là où le champ n'a pas de sens** (`VAT_LINE_ACTIVITY_NOT_ALLOWED` : ligne non `base`, code autre
  qu'une vente au chiffre 220, année hors TDFN et taux forfaitaire) : c'est un champ neuf, aucun corps existant ne le porte ; le refuser
  hors de son cas est certain (le champ n'aurait aucun effet) et évite un rattachement muet. Une activité inactive est
  admise. Réversible : oui.
- **C-3b-6 à C-3b-9** — écrits au développement : voir le Dev Agent Record (« Choix »).
- **C-3b-10** (passes ciblées P3 et P4) — **`CodesALaDate` reste inchangé** : après un rechargement échoué sous une liste
  affichée, il garde `etat = 'loaded'` avec la liste d'une autre date (`dernierEchec`), comportement voulu par 81-1d et
  lu ailleurs comme tel (`vat-default.ts`, contexte `vatCtx` de l'offre de la ligne de TVA, qui compare `atDate.date`).
  Le signal « activité non admise » se juge donc à son site, sur la seule liste **de la date** (`codes.date ===
  entryDate` au formulaire ; au dialogue, `!codes.dernierEchec && codes.date === initial.entryDate`, car
  « Réessayer », depuis l'état `error`, relit la liste du **jour**, non celle de la date de l'écriture — passe ciblée
  P5, M-1 ; `recharger` et le sélecteur ne changent pas, défaut préexistant tracé en issue). Alternative écartée : changer l'état du chargeur, ce qui toucherait les autres écrans. Réversible : oui.
- **Q-3b-1** — Le décideur a placé le champ **sur la ligne**. Une autre forme, sans migration, était possible : un code
  d'exportation qui porte une activité (`vat_codes.activity_id` sur un code au chiffre 220, un code par activité).
  *Réponse retenue* : la ligne, comme la décision (un seul code d'exportation, l'activité choisie à la saisie). Si le
  décideur préfère la forme par code, 86-3b se réduit à `valider_code` (86-1b) et à la lecture des parts. Réversible :
  oui, avant le développement.

## Notes de version (à assembler à la release)

- **Activité des exportations** (TDFN et taux forfaitaire) : une ligne d'exportation (chiffre 220) peut être rattachée
  à son activité, au formulaire d'écriture ou par *Attributs de ligne* ; elle compte alors à la part de l'activité. Sans
  rattachement, elle reste au total et à la ligne « exportations non ventilées par activité ». Aucun effet sur le
  formulaire de TVA ni sur le XML.
- **API** (ajouts) : `activityId` facultatif dans `vat` d'une ligne d'écriture ; refus `400 VAT_LINE_ACTIVITY_NOT_ALLOWED` ;
  refus `404 VAT_ACTIVITY_NOT_FOUND` (`details { line, id }`) pour une activité inconnue ou d'une autre société posée sur
  une ligne (saisie et *Attributs de ligne*) ;
  `409 VAT_ACTIVITY_IN_USE` aussi pour une activité employée par une ligne.
- **Migration** `20261218000002_journal_line_vat_activity` (DDL seul, non breaking).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-86/e863b/` : `clippy.log`, `regen.log`, `complet-1.log`
(première nextest complète, 14 rouges), `cible-1.log`, `mut-m1-*.log` à `mut-m6-*.log`, `final.log`
(nextest complète finale), `final/` (front), `e2e-final/` (E2E partiel), `vitest-cible.log`, `check.log`.

### Completion Notes List

**Gates réellement exécutés** (place 2, dev4) :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (sur `a94a07c45`
  et le travail de l'écran, avant commit).
- nextest complète n° 1 (après les trois premiers commits) : 10033 exécutés, **14 rouges**, 38 ignorés — tous
  dus à la colonne neuve (bases partielles montées par le dépôt courant sans `vat_activity_id`, garde
  `journal_entries_modification` des colonnes réinsérées, décompte des absences admises 32 → 33, deux
  lignes CSV attendues). Corrigés en `d922f6909` ; nextest ciblée des six binaires : 247/247.
- **nextest complète finale** (`d922f6909`) : **10033 exécutés, 10033 passés**, 38 ignorés.
- **Front complet** (`front.sh 3b final`) : check, lint-i18n-ownership, test:unit, build — rc 0 partout.
- **E2E partiel** (fr_CH, port 3861) : `vat-tdfn-saisie.spec.ts`, `journal-entry-vat-codes.spec.ts`,
  `vat-activities.spec.ts`, `journal-entry-line-attributes.spec.ts` — **5 passés**, 0 échec.
- **Mutations prescrites** (six, chacune vue rouge sur son test, code rétabli) : m1 raison `method`
  retirée → `s86_3b_raison_method_hors_tdfn_et_taux_forfaitaire` rouge ; m2 code jugé sur le genre seul →
  `s86_3b_raison_code_…` rouge ; m3 contrôle de société retiré → e2e `refus_de_l_activite_d_une_ligne`
  rouge ; m4 `lire_parts` à `None` → e2e `les_parts_comptent_l_exportation_rattachee` rouge ; m5 ligne
  retirée des emplois → e2e `une_activite_employee_par_une_ligne` rouge ; m6 absence admise retirée → e2e
  `full_import_keeps_the_activity_of_an_export_line_and_takes_an_older_backup` rouge.
- **« Tests d'abord »** : écart déclaré — tests et code écrits ensemble, la rougeur de chaque test établie
  par les six mutations ci-dessus (et, côté écran, par l'exécution Vitest qui a rougi deux cas avant
  correction de leur montage), non par une exécution préalable au code.
- Captures (thème clair), `kesh-gate-logs/epic-tva/epic-86/86-3b/captures/` : `86-3b-01-champ-activite-ferme`,
  `86-3b-02-champ-activite-choisie`, `86-3b-03-parts-avant-rattachement`, `86-3b-04-dialogue-attributs-activite`,
  `86-3b-05-parts-apres-rattachement`. Le `<select>` natif ne se capture pas ouvert (headless) : la capture 02
  montre l'activité choisie, liste fermée (écart à l'AC-15 « ouvert »).

**T0 — relevés à la tête `b31b387e6`** (lignes lues) :
- migration `20261218000002` libre sur toutes les branches locales et distantes (`git log --all`), après
  `20261218000001` (86-1a) et avant `20261219000001_vat_instalments` (Epic 87, `epic/tva-7-recu`) ; 113 migrations
  au départ → 114.
- `LineVat {` : 46 lignes (45 constructions et la définition ; deux en-têtes `-> LineVat {`) dans 27 fichiers
  (la fiche disait 37/26 à 79e1563de) ; 43 littéraux complétés `activity_id: None`, puis trois sites rendus
  porteurs (lecture `JournalEntryLine::vat`, contre-passation, `parse_vat_line`) ; 47 lignes après.
- `LigneCodeeLue {` : 10 lignes, dont **deux** constructions réelles (`vat_form.rs` du dépôt,
  `vat_form_generateur.rs`) ; les huit autres sont des signatures `-> LigneCodeeLue {`.
- `vat_activities::lire_parts` posait `activity_id: None` pour une exportation (`NatureDeLigne::Exoneree`) :
  rendu porteur (AC-7).
- `references_of_in_tx` : chaque table d'`EMPLOIS` portait `company_id` ; forme retenue (AC-8) : `EMPLOIS`
  reste la liste des couples, et une liste `PARENTS_DE_SOCIETE` (`journal_entry_lines` → `journal_entries`
  par `entry_id`) fait compter par jointure.
- `find_by_ids_for_company` des activités n'existait pas : `vat_activities::ids_de_la_societe` (requête `IN`).
- `impot_au_decompte` de 86-4a (`cb0f55c25`), relu ; ordre de rechargement de la sauvegarde :
  `journal_entry_lines` précède `vat_activities` dans `TABLES_TO_TRUNCATE` (l. 71 et 135), donc
  `vat_activities` est rechargée avant.
- Renvois (`reprises-croisees.md`, « Pour 86-3b ») : `docs/api-external.md` (§ Parts des activités, « Base »)
  et `rapports-comptables.tex` (« Les parts des activités ») rendus vrais et rattachés au champ
  (`vat.activityId`, § Lignes codées TVA ; \S\ref{sec:code-tva-lignes}).
- `issues-a-ouvrir.md`, entrée « 86-3b » (activité sur les lignes de document) : inchangée, toujours à ouvrir.
- Ajouts du coordinateur : aucun écrivain d'audit neuf (l'audit passe par l'instantané existant, déjà sur
  `NewAuditLogEntry::par`) ; aucune lecture d'export neuve (`list_all_lines_by_company`, déjà générique,
  lit la colonne) ; `NativeSelect` employé ; `sitesTotal` recompté par la garde (5833 → 5836).
- P6 : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/` — seul `migrations_upgrade_path.rs`
  (`total - N`) est positionnel : 114, soustracteur 80, frontière 34 ; tous les autres sites se résolvent par
  version (`migrations_before`). P7 : DDL seul, aucun tri. P5 : 114 lignes, 100 `tracked-by-sqlx`, 14 `yes`,
  recomptés depuis le tableau. Squash par `scripts/regen-test-schema.sh` (place 2, enveloppes `--skip-ssl`
  hors dépôt comme 86-1a) ; `migrations.sha384` par `sha384sum`.

**Choix (C-3b-6 à C-3b-9)** :
- **C-3b-6** — La raison `code` exige aussi un code **suisse** (juridiction `CH`) : une exportation au sens
  des parts suisses ; un code étranger n'y entre pas (`tva-internationale.md` § 7). Classification par
  `vat_activity_shares::nature_de_la_ligne` (une seule règle, DRY). Réversible.
- **C-3b-7** — Le refus d'appartenance passe par `CodeRefusTva::ActivityNotFound` (variante de `RefusTva`,
  champ `activite`) : il hérite des plombages existants (message par ligne, `details`, placement sous la
  ligne, lots) ; `404`, `details: { line, id }` (`line` en plus de la fiche, pour placer l'erreur ; une clé
  i18n de plus, `error-vat-line-activity-not-found`). Réversible.
- **C-3b-8** — Les tests HTTP de la story réunis dans un fichier neuf, `journal_line_vat_activity_e2e.rs`
  (montage commun `common/tva.rs`), plutôt que répartis dans quatre fichiers aux montages différents ; le
  rattachement d'une exportation facturée y est joué sur une facture validée « sans codes ». Réversible.
- **C-3b-9** — Composant commun `ExportActivitySelect.svelte` (formulaire et dialogue) ; la règle de
  visibilité `activiteDExportationOfferte` dans `vat-lines.ts` ; la constante `CHIFFRE_EXONEREES` dans
  `vat-codes.rules.ts` (module pur). `VAT_ACTIVITY_NOT_FOUND` est placé sous la ligne (`isVatRefusalCode`)
  sans entrer à la liste des refus de ligne (code des activités). Une date passée en méthode effective
  n'efface pas l'activité d'une ligne relue : le serveur refuse `method` (pas de retrait muet).

**Écarts de méthode** : éditions mécaniques par scripts Python à remplacement exact et unicité vérifiée
(insertion de `activity_id: None` dans 43 littéraux, quelques fichiers), et **un `sed -i`** d'une classe CSS
dans `ExportActivitySelect.svelte` (une ligne, relue) — contraire à la consigne « outil d'édition ». Tout le
diff a été relu.

**Questions produit** : aucune. **LOW relevé, non traité** : la phrase d'introduction du dialogue des
attributs (« seuls le code TVA, la base déclarée, les comptes analytiques et le libellé… ») ne nomme pas
l'activité (capture 04) — à la revue de l'écran.

### File List

- `crates/kesh-db/migrations/20261218000002_journal_line_vat_activity.sql` (neuf), `migrations.sha384`,
  `test-schema/0001_schema_squash.sql`, `docs/migrations-idempotence-audit.md`
- `crates/kesh-core/src/accounting/{vat_lines.rs, vat_lines_tests.rs, vat_form.rs, vat_form_generateur.rs,
  balance.rs, purchase.rs, vat_assistant.rs, vat_assistant_tests.rs, vat_concordance.rs, vat_lines_documents.rs,
  vat_recoding_appariement_tests.rs}`, `crates/kesh-core/tests/achat_vecteurs.rs`
- `crates/kesh-db/src/{backup.rs, entities/journal_entry.rs}`, `crates/kesh-db/src/repositories/{journal_entries.rs,
  line_attributes.rs, vat_lines.rs, vat_activities.rs, vat_form.rs, credit_notes.rs, diminutions_tva.rs,
  solde_tva.rs, invoice_settlements.rs, invoice_settlements_write.rs, vat_recoding.rs}`
- `crates/kesh-db/tests/{journal_lines_vat_schema.rs, vat_activity_shares_repository.rs, migrations_upgrade_path.rs,
  journal_entries_modification.rs, common/mod.rs, diminutions_tva.rs, journal_lines_vat_repository.rs,
  line_attributes_repository.rs, vat_return_freezes.rs}`, `crates/kesh-report/tests/ligne_codee.rs`
- `crates/kesh-api/src/{errors.rs, exports/csv_tables.rs, routes/journal_entries.rs, routes/vat_activities.rs,
  routes/contrepartie_tva.rs}`, `crates/kesh-api/tests/{journal_line_vat_activity_e2e.rs (neuf),
  admin_full_import_e2e.rs}`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/journal-entries/{ExportActivitySelect.svelte (neuf), JournalEntryForm.svelte,
  LineAttributesDialog.svelte, vat-lines.ts, form-helpers.ts, line-attributes.ts, vat-refusals.ts, vat-assistant.ts,
  journal-entries.types.ts}` et leurs tests (`JournalEntryForm.vat.test.ts`, `LineAttributesDialog.test.ts`,
  `line-attributes.test.ts`, `vat-lines.test.ts`, `vat-refusals.test.ts`, `vat-assistant.test.ts`),
  `frontend/src/lib/features/vat-codes/vat-codes.rules.ts`, `frontend/src/lib/features/vat-activities/vat-activities-labels.ts`,
  `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/tests/e2e/vat-tdfn-saisie.spec.ts`
- `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables.tex, rapports-comptables.tex}`

## Change Log

- 2026-12-17 — Fiche créée (bmad-create-story, mode non interactif), sur la décision du décideur TVA sur Q-3-8 ;
  statut `drafted` (une passe de validation suivra). Décomptes relevés à 79e1563de : `LineVat {` 37 lignes dans 26
  fichiers ; `NewJournalEntryLine {` 322 lignes, dont 113 hors `tests/` ; `LigneCodeeLue {` 10 lignes (`grep -rn`, toutes
  occurrences, définition comprise).
- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Sites renommés : `methodeTdfn` (trois), prose « en TDFN » (trois), « hors TDFN » (une). Statut `drafted` inchangé. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).
- 2026-12-17 — Validation P1 (passe ciblée, modèle B) : passe complète de la fiche neuve contre le code. Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW remédiés (point-virgule dans le `COMMENT` de la migration, rendu `;` coupant l'instruction au contrôle des absences ; raison (c) et sélecteur dits « TDFN » alors que `impot_au_decompte` couvre aussi le taux forfaitaire ; porteur de la raison du refus et sites à compléter non nommés (`RefusTva`, `vat_line_db_refusal`, `refus_repliable`, `vat-refusals.ts`) ; `migration:` de l'absence admise). Renommage A1 relu site par site : les sept remplacements désignent bien la méthode, aucun faux renommage. Inventaires recomptés : `LineVat {` 37 lignes dans 26 fichiers, `LigneCodeeLue {` 10, `NewJournalEntryLine {` 322. Statut `ready-for-dev`.
- 2026-12-21 — **Reprise de la revue d'intégration de la fusion de 86-3** (`1eaa5804d`, `done/integ-3.md`). **LOW-2** :
  `VatMethod::impot_au_decompte` a été posé par 86-4a (`cb0f55c25`, C-4a-14), non par 86-3 : renvoi corrigé (raison
  (c) du refus). **LOW-4** : l'AC-12 et l'AC-13 nomment les deux textes déjà écrits et faux jusqu'à cette story
  (`rapports-comptables.tex:536`, `docs/api-external.md:2811`, renvoi L1 de la revue de code P1 de 86-3), que cette
  story rend vrais ; à retirer par le solde (86-9) si elle sortait de la release. Statut inchangé.
- 2026-12-22 — **Développement** (bmad-dev-story, mode non interactif), deux temps : serveur `a94a07c45`, écran
  `8f6d7b9c1`, docs et E2E `1841c95d8`, correctif des tests partiels `d922f6909`. T0 relu (Dev Agent Record) ;
  choix C-3b-6 à C-3b-9. Gates : nextest complète 10033/10033, front complet vert, E2E partiel 5/5, six
  mutations tuées. Statut `review`.
- 2026-12-23 — **Remédiation de la revue de code P1** (0/0/1/4, `kesh-gate-logs/epic-tva/epic-86/86-3b-review-p1.md`),
  un lot. **M1** : une activité posée reste affichée et retirable quand le champ n'est plus offert (date passée en
  méthode effective, méthode de l'année changée), signalée (`nonAdmise` d'`ExportActivitySelect`, phrase
  `journal-entries-vat-activity-not-allowed`, `aria-invalid`) — formulaire et dialogue ; manuel FR complété.
  Vitest neufs (formulaire : date vers l'effective ; dialogue : activité relue en effective) **vus rouges** sans le
  correctif (2 échecs), verts avec. E2E (`vat-tdfn-saisie.spec.ts`, date vers l'année effective, capture 06) : vert
  avec le correctif. **Le pas M1 de l'E2E n'a pas été vu rouge sans le correctif** *(réécrit le 2026-12-23, passe
  ciblée P2, M2)* : les variantes « sans correctif » jouées alors (`e2e-m1-rouge`, `-rouge2`, `-rouge3`) n'étaient
  pas le code d'avant (mutations à la main dans `JournalEntryForm.svelte`, sources non conservées, tailles de build
  différentes de l'arbre d'avant) et ont échoué plus tôt, à la l. 334 ; la phrase « écart de réactivité non élucidé »
  était infondée. Voir l'entrée suivante pour le rejeu fidèle. **L1** : la phrase d'introduction du dialogue nomme
  l'activité (quatre locales, repli). **L2** : champ élargi (`w-72`), `title` du libellé entier ; captures avant
  (`86-3b-L2-avant-02`, `-04`) et après (`86-3b-02`, `-04`). **L3** : hors périmètre (issue de l'orchestrateur).
  **L4** : éditions à l'outil d'édition. Gates : front complet vert (check, lint-i18n-ownership, test:unit,
  build) ; `sitesTotal` 5836 → 5837 relevé par la garde ; nextest ciblée i18n/textes 121/121 ; E2E partiel :
  4 passés, 1 échec `vat-activities.spec.ts` (navigation interrompue par `session_expired` au login, hors
  périmètre), rejouée seule : passée.
- 2026-12-23 — **Remédiation de la passe ciblée P2** (0/0/2/3, `86-3b-review-p2.md`), `953130ee5`. **M1** : le signal
  « activité non admise » ne se calcule qu'une fois la méthode et les codes connus — formulaire : `statusNow` reçu
  pour la date et liste datée chargée, code présent ; dialogue : statut lu (`ok`) et codes chargés, code présent ;
  en chargement ou après un échec de lecture, aucun signal. Vitest neufs (formulaire : statut de la nouvelle date en
  chargement, puis en échec ; dialogue : codes en chargement, puis statut illisible) **vus rouges** sans le
  correctif (2 échecs, `vitest-p2-rouge.log`), verts avec. E2E : la réponse `vat-settings/status` de la date
  effective (méthode `effective`) est attendue avant d'asserter le pas M1. **M2** : entrée précédente réécrite ;
  rejeu fidèle demandé — la spec `vat-tdfn-saisie.spec.ts` (celle de `953130ee5`) jouée seule sur les trois
  `.svelte` repris tels quels de `7c9139d21^` (`git show`, sans autre modification, non commités, puis restaurés,
  arbre propre vérifié) : **1 passé, 1 échec**, le test 86-3b rouge **à la l. 334** (`journal-entries-vat-line-0-activity`
  jamais visible après le choix du code), donc **avant** le pas M1, qui n'a pas été atteint (`e2e-p2-avant/`). Ce
  même code d'avant avait passé la l. 334 au gate `e2e-final` (spec jouée après trois autres specs) ; joué seul, il
  échoue ici, et le code de la P1, joué seul (`e2e-vert-seul`), passe. Cause non établie (dépendance à l'ordre des
  specs ou à l'état, ou au code) : à examiner en revue ; le pas M1 de l'E2E reste non vu rouge. **LOW** :
  `journal-entries-line-attributes-remaining` nomme l'activité (quatre locales et le repli d'`edit-permission-messages.ts`) ;
  la phrase du signal dit « l'écriture sera refusée quand sa TVA sera enregistrée » (quatre locales, repli), manuel FR
  aligné. **Gates au commit `953130ee5`** (arbre propre) : front complet vert (check, lint-i18n-ownership, test:unit
  10973/10973, build) ; `sitesTotal` inchangé (5837, aucune clé neuve, garde verte) ; E2E partiel `vat-tdfn-saisie`
  et `journal-entry-vat-codes` : 3/3 passés ; nextest ciblée i18n/textes 121/121.
- 2026-12-23 — **Remédiation de la passe ciblée P3** (0/0/1/3, `86-3b-review-p3.md`), `b70e48cf0`. **M1** (montage de
  `vat-tdfn-saisie.spec.ts`) : avant le choix du code, les réponses `vat-settings/status?date=<date>` et
  `vat-codes?…date=<date>` sont attendues, puis l'avis TDFN visible ; le code d'exportation est **épinglé**
  (`EXPORT`). Le second test ne dépend plus des données du premier (codes, compte, activité propres à chaque
  test, code épinglé) ; les données laissées ne sont pas retirées (codes et activité employés par des écritures
  contre-passées). **L1** : le pas M1 ne s'appuie plus sur l'absence de l'avis TDFN (la réponse `effective` lue en
  est le signe positif). **L2** : le signal « non admise » ne se juge que sur la liste des codes **de la date**
  (`codes.date`), jamais après un rechargement échoué (`dernierEchec`) — formulaire et dialogue ; `CodesALaDate`
  n'est pas changé (son `loaded` sous `dernierEchec` est voulu et lu ailleurs, C-3b-10). Vitest neuf vu rouge
  sans le correctif (1 échec, `vitest-p3-rouge.log`), vert avec. **L3** : la phrase dit « sinon l'écriture sera
  refusée à l'enregistrement » (quatre locales, repli). **Résultats exacts** (journal `e863b/p3.log`, état git
  journalisé avant et après : `HEAD=b70e48cf0 porcelain=0`) :
  - front complet au commit : check, lint-i18n-ownership, test:unit **10974/10974** (garde i18n verte, `sitesTotal`
    5837 inchangé, aucune clé neuve), build ;
  - code de la story, spec **seule ×3** : 2/2, 2/2, 2/2 ; avec `journal-entry-vat-codes` : 3/3 ;
    **en série ×3** (`journal-entry-line-attributes`, `journal-entry-vat-codes`, `vat-activities`, puis la spec) :
    5/5, 5/5, 5/5 ;
  - trois `.svelte` de `7c9139d21^` remis tels quels (non commités ; `porcelain=3` journalisé), spec **seule** :
    1 passé, **1 échec à la l. 363**, le pas M1 (`journal-entries-vat-line-0-activity-not-allowed` absent) ; **en
    série** : 4 passés, **1 échec à la l. 363**, même pas. Fichiers restaurés depuis `HEAD`, `porcelain=0`
    journalisé. **Le pas M1 est donc vu rouge sans le correctif de la P1**, et l'échec antérieur à la l. 334
    venait du montage (lectures non attendues, code non épinglé), non du code.
  - Sur `953130ee5^` (code de la P1) : non rejoué — le pas M1 de l'E2E y est vert par construction (le signal
    paraissait déjà, `!offresActivite`) ; le défaut corrigé par la P2 (signal faux pendant une lecture ou après un
    échec) est transitoire et n'est discriminé que par les Vitest de la P2 et de la P3, vus rouges.
- 2026-12-23 — **LOW de la passe ciblée P4** (0/0/0/6, `86-3b-review-p4.md`), `472554248`. **L-1** : `activiteNonAdmise` du
  formulaire ne garde que `vat.codes.date === entryDate` (`dernierEchec` masquait un signal juste au retour à la date
  de la liste affichée) ; Vitest neuf vu rouge sans le correctif (1 échec au dernier pas, `vitest-p4-rouge.log`),
  vert avec. **L-2** : garde du dialogue retirée, au motif « une seule date, aucun rechargement sous une liste » —
  *(annoté le 2026-12-23, passe ciblée P5, L-5 : prémisse fausse, « Réessayer » relit la liste du jour ; garde
  rétablie en P5, entrée suivante)*. **L-3** : la spec attend la lecture `vat-codes` de `${ANNEE-1}-06-15` avant le pas M1. **L-4** :
  C-3b-10 écrit à la section « Choix autonomes ». L-5, L-6 : hors périmètre (issues de l'orchestrateur). Gates au
  commit (journal `e863b/p4.log`, `HEAD=472554248 porcelain=0` avant et après) : front complet vert (check,
  lint-i18n-ownership, test:unit **10975/10975**, garde i18n verte, `sitesTotal` 5837 inchangé, build) ; E2E
  `vat-tdfn-saisie` seule **2/2**, en série (line-attributes, vat-codes, vat-activities, puis la spec) **5/5**.
- 2026-12-23 — **Passe ciblée P5** (0/0/1/1, `86-3b-review-p5.md`), `819a63af9`. **M-1** : garde du dialogue rétablie sous la
  forme relue en P3 (`codes.dernierEchec || codes.date !== initial.entryDate` → aucun signal) : « Réessayer », depuis
  l'état `error`, relit la liste du **jour** (`recharger`), non celle de la date de l'écriture. Vitest neuf (retry avec
  une date d'écriture autre que le jour, liste du jour où le code porte un autre chiffre) vu rouge sans la garde
  (1 échec, `vitest-p5-rouge.log`), vert avec. Commentaire du dialogue et C-3b-10 corrigés ; `recharger` et le
  sélecteur inchangés (défaut préexistant, issue de l'orchestrateur). **L-5** : entrée P4 annotée (prémisse fausse).
  Gates au commit (journal `e863b/p5.log`, `HEAD=819a63af9 porcelain=0` avant et après) : front complet vert (check,
  lint-i18n-ownership, test:unit **10976/10976**, garde i18n verte, `sitesTotal` 5837 inchangé, build) ; E2E
  `vat-tdfn-saisie` seule **2/2**, en série **5/5**.
