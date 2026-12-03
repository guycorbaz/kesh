# Story 78-2-audit-reimputation-par-ecriture : la réimputation analytique d'une facture trace chaque écriture modifiée (#1450)

Status: drafted — validation suspendue au 2026-12-03 (H-1 : arbitrage du Project Lead)

## Story

En tant que **comptable qui consulte l'historique d'une écriture**,
je veux que **le changement de compte analytique d'une facture laisse une trace d'audit au nom de chaque écriture qu'il modifie**,
afin que l'écran *Historique* d'une écriture « Modifiée » dise ce qui l'a modifiée.

- Issue : [#1450](https://github.com/guycorbaz/kesh/issues/1450) (**P2**, piste de contrôle incomplète ; aucun montant ni compte touché). **Epic 78**, release visée v0.23.1 (milestone 2026-12-11 de l'issue : rattachement à confirmer par le Project Lead).
- **Aucune migration, aucun changement de contrat de l'API** : un code d'action de plus au journal ; la réponse du geste est inchangée. Release `c`.
- Modules touchés : `kesh-db` (`repositories/project_reassignment.rs`, dont `period_exposure_in_tx`, fonction du patron partagé, voir D3 ; `errors.rs`, type `ClosedPeriodExposure`), `kesh-api` (`audit_labels.rs`, tests), `kesh-i18n` (libellé d'audit, quatre locales), manuel FR (paragraphe de la trace), `docs/api-external.md`.
- Ne recoupe aucun epic de la release (Epic 75 touche l'attribution d'acteur, #431 : on emploie `NewAuditLogEntry::par`, déjà celui du dépôt, voir D4).

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Le défaut existe encore. Dans `crates/kesh-db/src/repositories/project_reassignment.rs` :

- `reassign_invoice` (l. ~430-555) ne pose, à l'étape (8), qu'**une** trace : `audit_log::insert_in_tx(… NewAuditLogEntry::par(acteur, "invoice.project_reassigned", "invoice", invoice_id, …))` (l. 533-548), avec `journalEntryIds: changed_ids` en détail (`changed_ids` défini l. 516).
- Juste avant, `reassign_lines_in_tx(&mut tx, company_id, &changed_ids, project_id)` (l. 517) **incrémente la `version` de chaque écriture changée** (fonction terminée l. ~390 : `UPDATE … version = version + 1`, `rows_affected` contrôlé). Ces écritures s'affichent donc « Modifiée », sans qu'aucune ligne du journal d'audit ne porte `entity_type = 'journal_entry'` et leur `entity_id`.
- L'écran *Historique* d'une écriture lit le journal par entité (`audit_log::find_by_entity(pool, "journal_entry", id, …)`) : il ne voit rien du changement.
- Le code d'action existe côté registre : `audit_labels.rs` l. 158 (`invoice.project_reassigned`) ; les codes d'écriture, l. 166-170 (`journal_entry.created`, `.deleted`, `.duplicate_confirmed`, `.reversed`, `.updated`). Libellés : `fr-CH/messages.ftl` l. 4530 (`audit-log-action-invoice-project-reassigned`), l. 3805-3808 et 4618 pour les écritures ; mêmes clés dans `de-CH`, `en-CH`, `it-CH`.
- Aucun autre appelant du patron (`reassign_lines_in_tx`, `lock_entries_and_lines_in_tx`…) : la 48-1 (facture fournisseur) n'est pas livrée, elle suivra la même règle quand elle le sera (hors périmètre ici).

## Décisions

- **D1 — « En plus de », non « à la place de » : la trace de la facture reste.** *Décision de l'agent qui rédige la fiche, **à confirmer par le Project Lead** : l'issue renvoyait le choix à la fiche.* Motifs : (a) elle ne retire rien de la piste existante ; `invoice.project_reassigned` porte ce que les traces par écriture ne portent pas (l'ancien et le nouveau compte **de la facture**, `closedPeriodsAcknowledged`), et l'écran de la facture comme les exports d'audit la montrent déjà ; (b) elle évite de changer un code d'action déjà publié (0.19.0), que des clients de l'API ou des filtres de l'utilisateur peuvent employer ; (c) le coût est une ligne de plus par écriture modifiée, dans la même transaction. La décision de Guy du 2026-11-20 (« une trace par écriture modifiée ») reste respectée à la lettre : la facture garde la sienne, chaque écriture reçoit la sienne. **La question part vers le Project Lead dès la validation close, et la fusion de la story attend sa réponse** ; le choix est réversible (voir « Points à confirmer »).
- **D2 — Une trace par écriture qui change réellement**, non par écriture de la facture : on itère sur `changed_ids` (les écritures dont au moins une ligne change de compte), **pas** sur `ids`. Une écriture déjà alignée n'a pas été modifiée, et sa `version` n'a pas bougé. « Rien à faire » : toujours **aucune** trace, ni de la facture ni d'une écriture (comportement actuel, test existant).
- **D3 — Nouveau code d'action `journal_entry.project_reassigned`**, entité `journal_entry`, `entity_id` = l'identifiant de l'écriture. On **ne réemploie pas** `journal_entry.updated` : son libellé (« Écriture modifiée ») ne dit pas pourquoi, et il a le détail de la modification d'une saisie. Détails : `{ "invoiceId": n, "fromProjectIds": [p, …], "toProjectId": q, "closedPeriod": bool }`.
  - **`fromProjectIds`** : l'ensemble **trié et sans doublon** des `project_id` **antérieurs** des lignes de cette écriture **qui changent réellement** (`project_id` différent de la cible, comparaison sûre pour `NULL`), tiré des `LockedLine { id, entry_id, project_id }` que `lock_entries_and_lines_in_tx` rend déjà, lus `FOR UPDATE`, et que le patron détient dans `lines` à l'étape (8). Les lignes déjà à la cible n'y figurent pas : sur l'écriture réalignée de `a_diverging_line_is_realigned` (facture à Q, une ligne à P, l'autre déjà à Q, geste vers Q), il vaut `[P]`, non `[P, Q]` ni `[Q]`. **Une ligne sans compte (`NULL`) y devient l'élément JSON `null`, placé en tête** (ordre : `null` d'abord, puis les identifiants croissants). Ce n'est **pas** le compte de la facture : celui-ci vaudrait Q et la trace dirait « Q vers Q » sur la seule écriture réellement modifiée. Le compte de la facture reste dans la trace `invoice.project_reassigned`.
  - **`closedPeriod`** : drapeau **par écriture**, vrai si **cette** écriture est exposée à une période close. Il ne recopie pas `exposure.entry_count > 0` du geste, car l'exposition peut être partielle (voir `entry_count_counts_only_exposed_entries` : avec `lock_books(sale_day+7)`, 2 écritures sur 4 sont exposées) ; une écriture en période ouverte ne doit pas porter « période close ». **`period_exposure_in_tx` doit donc rendre, en plus de `entry_count`, l'ensemble des identifiants d'écriture exposés** : c'est un changement de la fonction du patron partagé, dit ici. Son seul appelant est `reassign_invoice` (l. ~512). Le type rendu, `ClosedPeriodExposure` (`crates/kesh-db/src/errors.rs`, l. ~1362), sert aussi de charge aux deux `DbError` de période close : il gagne le champ des identifiants, **`entry_count` reste égal à leur nombre**, et `kesh-api` (`errors.rs`, qui ne lit que `entry_count`) n'est pas touché. Le helper de test `exposure(entry_count)` (`project_reassignment.rs`, l. ~633) construit la struct : il se met à jour. La trace de la facture garde `closedPeriodsAcknowledged: exposure.entry_count > 0`, inchangée.
  - Libellé fr : « Compte analytique de l'écriture changé » ; trois autres locales à traduire dans le même geste.
- **D4 — Même transaction, même acteur, même ordre.** Les traces d'écriture se posent dans la transaction du geste, par `NewAuditLogEntry::par(acteur, …)` (la clé d'API quand il y en a une, jamais `user()`), **par identifiant d'écriture croissant**, **avant** celle de la facture et avant le `COMMIT` ; un échec d'une seule fait échouer le geste entier (comme aujourd'hui pour la trace de la facture).
- **D5 — Pas de « pattern batch ».** Le geste est tout-ou-rien sur une facture, pas un lot de propositions : aucun `FailedProposal`, aucune réponse partielle. Dit ici pour qu'on ne le cherche pas.
- **D7 — Pas de rattrapage des réimputations passées.** *Décision de l'agent qui rédige la fiche, **question au Project Lead** ; contrairement à D1, **la fusion de la story ne l'attend pas** : le non-rattrapage ne change rien à la release `c`.* Les écritures réimputées depuis la 0.19.0 sont « Modifiées » sans trace à leur nom ; la fiche ne les rattrape pas : **pour ces écritures, la trace de la facture (`journalEntryIds` de `invoice.project_reassigned`) fait foi**. Un rattrapage serait une **migration de données** (triage `POST_RESTORE_BACKFILLS`), donc une release `b` : il sort du périmètre d'une release `c`. La phrase du manuel est écrite en conséquence (voir « Manuel »).
- **D6 — La réponse HTTP ne change pas** (`journalEntryIds`, `version`, montants). Seul le journal d'audit grossit.

## Critères d'acceptation

1. **AC-1** — Réimputer une facture payée (vente, règlement, solde) de P vers Q : le journal contient **une** ligne `invoice.project_reassigned` (inchangée, mêmes détails) **et** une ligne `journal_entry.project_reassigned` par écriture changée, `entity_type = journal_entry`, `entity_id` = chaque écriture, `details` selon D3 (dont `fromProjectIds` : les comptes **antérieurs des seules lignes de l'écriture qui changent**, `null` en tête pour une ligne sans compte, y compris pour une écriture réalignée), les traces posées par **identifiant d'écriture croissant** et **avant** celle de la facture (D4 : les `id` d'audit le montrent), `actor_type` et `actor_api_key_id` identiques à ceux de la ligne de la facture.
2. **AC-2** — Les deux sources s'accordent : l'ensemble des `entity_id` des traces d'écriture est **égal** à `journalEntryIds` de la trace de la facture et à celui de la réponse HTTP.
3. **AC-3** — *Historique* d'une écriture touchée (écran et `GET` du journal filtré sur l'entité, `entityType=journal_entry&entityId=<id>`) : la trace apparaît, libellée dans la langue de l'installation.
4. **AC-4 (rien à faire)** — facture et lignes déjà au compte visé : `200`, aucune trace de nulle sorte, aucune `version` changée.
5. **AC-5 (écriture déjà alignée)** — une écriture de la facture dont les lignes portent déjà le compte visé ne reçoit **pas** de trace et garde sa `version`.
6. **AC-6 (atomicité)** — si l'insertion d'une trace d'écriture échoue (déclencheur `SIGNAL` sur `audit_log`, comme `a_failing_trace_fails_the_whole_gesture`), le geste entier échoue : lignes, `version`s, facture inchangées, aucune trace posée, **ni d'écriture ni de facture**.
7. **AC-7 (acteur)** — par une clé d'API, chaque trace d'écriture porte `actor_type = api_key` et la clé (comme `the_trace_names_the_api_key`).
8. **AC-8 (période close)** — l'exposition à une période close accusée par un Administrateur : `closedPeriodsAcknowledged: true` sur la trace de la facture, et `closedPeriod: true` **sur les seules traces des écritures exposées** ; à exposition mixte, les écritures en période ouverte portent `closedPeriod: false`. Un refus n'écrit aucune trace, **ni de la facture ni d'écriture** : les assertions `audits("invoice.project_reassigned").is_empty()` existantes (l. ~972, ~1706, ~1789) sont doublées d'une assertion sur `journal_entry.project_reassigned`, et le test du brouillon (l. ~1548, facture changée, zéro écriture) assure « aucune trace d'écriture ».
9. **AC-9 (gardes de registre)** — le code `journal_entry.project_reassigned` est inscrit à `audit_labels.rs` (liste triée par code), les quatre catalogues portent `audit-log-action-journal-entry-project-reassigned`, et les gardes `audit_label_registry` et les tests de synchronisation des catalogues passent **sans** assouplissement.
10. **AC-10 (documentation)** — manuel FR et `docs/api-external.md` décrivent les deux traces (tâches).

## Tests à écrire, en rouge d'abord

Dans `crates/kesh-api/tests/project_reassignment_e2e.rs` (helpers `audits`, `linked_entries`, `entry_versions`, `setup`, `paid_invoice`), chacun **vu rouge sur `origin/main`**. **Helper nouveau** : `audits` rend `(entity_id, actor_type, actor_api_key_id, details)`, sans l'`id` d'audit ni l'`entity_type`, et filtre par action ; les tests 1 et 7 (ordre de D4, `entity_type = journal_entry`) demandent un helper ou une requête qui rend aussi `id` et `entity_type`, à écrire d'abord.

1. `each_changed_entry_gets_its_own_trace` (AC-1, AC-2, AC-3 côté base) ; **assertion d'ordre** (D4) : les `id` d'audit des traces d'écriture sont croissants avec l'identifiant d'écriture, et tous inférieurs à l'`id` de la trace de la facture.
1bis. `a_realigned_entry_trace_names_its_previous_project` (AC-1) : sur le cas de `a_diverging_line_is_realigned` (facture à Q, une ligne à P, geste vers Q), la trace de l'écriture réalignée porte `fromProjectIds == [P]`, non `[Q]` ni `[P, Q]` (seules les lignes qui changent comptent, D3) ; **un second cas** : une écriture dont les lignes n'ont aucun compte (`NULL`) porte `fromProjectIds == [null]`, et, avec un `NULL` et un P, `[null, P]`.
2. `an_already_aligned_entry_gets_no_trace` (AC-5) : facture avec une écriture déjà à Q, une à P.
3. `nothing_to_do_writes_no_entry_trace` (AC-4), à greffer sur le test « rien à faire » existant (l. ~1468 : `audits(...).await.len()`).
4. `a_failing_entry_trace_fails_the_whole_gesture` (AC-6) : déclencheur ciblé `NEW.action = 'journal_entry.project_reassigned'` pour **prouver** que c'est la trace d'écriture, non celle de la facture, qui fait échouer.
5. `the_entry_traces_name_the_api_key` (AC-7) ; `the_entry_traces_carry_the_closed_period_acknowledgement` (AC-8, cas où toutes les écritures sont exposées).
5bis. `only_exposed_entries_carry_closed_period` (AC-8) : **exposition mixte**, sur le montage de `entry_count_counts_only_exposed_entries` (`lock_books(sale_day+7)`, 2 écritures sur 4 exposées) ; les deux exposées portent `closedPeriod: true`, les deux autres `false`.
6. Gardes de registre : l'action est écrite **littéralement** au site ; les gardes qui voient le nouveau code sont `les_actions_de_la_liste_sont_exactement_celles_que_le_code_ecrit` et `chaque_code_a_son_libelle_dans_les_quatre_catalogues`. **Aucune liste n'est à compléter** (`les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site` ne porte que sur `SITES_INDIRECTS`) ; on contrôle qu'elles passent sans assouplissement.
7. Un test d'historique : lecture du journal filtré `entityType=journal_entry&entityId=<id>` (noms des paramètres de `routes/audit_log.rs` ; `entityId` exige `entityType`) après le geste, une ligne au bon libellé.

## Mutations à jouer

- **M1** — retirer la boucle des traces d'écriture → tests 1, 2 (côté positif), 5 rougissent.
- **M2** — itérer sur `ids` au lieu de `changed_ids` → le test 2 (AC-5) rougit.
- **M3** — mettre `NewAuditLogEntry::user(...)` à la place de `::par(acteur, …)` → le test 5 (clé d'API) rougit.
- **M4** — poser les traces **après** le `COMMIT`, ou avaler l'erreur d'insertion (`let _ =`) → le test 4 rougit.
- **M5** — mauvais `entity_type` (`"invoice"`) ou `entity_id` (celui de la facture) → les tests 1 et 7 rougissent.
- **M6** — retirer la trace de la facture (variante « à la place de ») → les tests existants (`the_trace_names_the_api_key`, etc.) rougissent : preuve que D1 est tenue.
- **M7** — omettre `closedPeriod` des détails d'écriture → le test 5 rougit.
- **M8** — remplacer `fromProjectIds` par le compte de la facture (`[invoice.project_id]`) → le test 1bis rougit. **M8bis** — ne pas filtrer les lignes déjà à la cible (`[P, Q]`), ou traiter `NULL` comme absent → le test 1bis (cas réalignée, cas `NULL`) rougit.
- **M9** — recopier `exposure.entry_count > 0` dans `closedPeriod` de chaque écriture (drapeau du geste) → le test 5bis rougit.
- **M10** — poser les traces d'écriture dans l'ordre inverse, ou après celle de la facture → l'assertion d'ordre du test 1 rougit.
- Après chaque mutation : restaurer, puis **toucher le fichier** (cargo garde le binaire muté).

## Tâches

- [ ] Branche `story/78-2-audit-reimputation-par-ecriture` depuis `epic/78-bugs-simples` ; rouge d'abord (tests 1 à 7, dont 1bis et 5bis).
- [ ] `period_exposure_in_tx` rend aussi les identifiants des écritures exposées (D3) : `ClosedPeriodExposure` (`errors.rs`) gagne le champ, `entry_count` reste égal à leur nombre ; mettre à jour `reassign_invoice` (seul appelant), le helper de test `exposure(entry_count)` et les tests unitaires. Helper d'audit du test (tests 1 et 7).
- [ ] `project_reassignment.rs` : boucle des traces d'écriture (D2 à D4) ; mettre à jour le commentaire de l'étape (8), le doc-comment de `reassign_invoice` (« La trace… » → les deux traces) et l'en-tête du module.
- [ ] `audit_labels.rs` + quatre catalogues FTL ; gardes de registre.
- [ ] Manuel FR et `docs/api-external.md` (AC-10).
- [ ] Mutations M1 à M10 au Dev Agent Record.
- [ ] Grep du symptôme avant la passe (§ *Propagation post-patch*) : `grep -rn "journalEntryIds\|project_reassigned" crates frontend/src docs` ; chaque site qui dit « une seule trace » ou « la trace » au singulier se corrige.
- [ ] Gate ciblé en cours ; **gate complet obligatoire** : le dépôt `kesh-db` est touché (§ *Exception `kesh-db`*), et `gate-ci` à la clôture.

## Manuel et captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`, § *Changer le compte analytique après coup*, puce « La trace », l. ~5296) : la phrase actuelle dit « chaque changement est inscrit au journal d'audit (*Compte analytique de la facture changé*) ». À réécrire en phrases de **25 mots au plus**, **sans** « depuis la version X », par exemple : « Si une période close a été confirmée, chaque changement est inscrit au journal d'audit, sur la facture et sur chaque écriture modifiée. La facture garde l'ancien et le nouveau compte et les écritures touchées. L'*Historique* d'une écriture montre ce changement. Quand le geste vient d'une clé d'API, la trace la nomme. » (**reprendre « si une période close a été confirmée » tel qu'il figure dans la puce actuelle, l. ~5296 : le texte ne doit rien perdre** ; au besoin couper en deux phrases de 25 mots au plus.) **Pas de rattrapage (D7)** : ajouter, dans la même puce, « Pour un changement plus ancien, la trace de la facture indique les écritures touchées. » Vérifier d'abord au PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) qu'aucune autre phrase ne dit « une trace ». **Ajuster aussi la phrase de la l. ~902** de `user-manual.tex` (« chacune de ses modifications, avant et après ») : cette trace porte un avant et un après de compte analytique, sans instantané de l'écriture ; la phrase se limite à ce qu'elle porte. Texte proposé (25 mots au plus) : « … sa création et chacune de ses modifications ; pour un changement de compte analytique, l'ancien et le nouveau compte. » Les dossiers `docs/manual/{de,it,en}/` ne contiennent qu'un `README.md` : il n'y a **rien** à y modifier.
- **`docs/api-external.md`** (l. ~749-753, route `POST /api/v1/invoices/{id}/reassign-project`) : ajouter que le journal reçoit une ligne `journal_entry.project_reassigned` par écriture modifiée, en plus de `invoice.project_reassigned`. La phrase ajoutée porte la mention *(depuis la vX.Y.Z, à fixer au tag)*, à la manière du document (le numéro reste provisoire jusqu'au tag).
- **Captures** (§ *Recette visuelle*) : l'écran *Historique* d'une écriture n'est pas modifié dans sa forme (une ligne de plus, libellé nouveau). **Une capture** de l'*Historique* d'une écriture réimputée, sur base de démonstration, thème clair, jointe au Dev Agent Record et au prompt de la revue ; le libellé y est lu, pas seulement testé.

## Notes de version

- Le changement de compte analytique d'une facture inscrit désormais, au journal d'audit, une ligne au nom de **chaque écriture modifiée** (*Compte analytique de l'écriture changé*), en plus de celle de la facture : l'*Historique* d'une écriture « Modifiée » dit ce qui l'a modifiée. Les changements antérieurs ne sont pas rattrapés : la trace de la facture reste leur référence. Aucun montant ni compte du plan n'est touché.

## Points à confirmer par le Project Lead

- **« En plus de » ou « à la place de »** la trace de la facture (D1) : la fiche retient **« en plus de »** (rien ne disparaît de la piste existante). Si Guy préfère « à la place de », seule la ligne de la facture et les tests qui la lisent changent ; le code d'action `invoice.project_reassigned` devrait alors être gardé au registre pour les anciennes lignes.
- **Pas de rattrapage des réimputations passées** (D7) : la fiche retient que, pour les écritures réimputées depuis la 0.19.0, la trace de la facture fait foi. Un rattrapage serait une migration de données, donc une release `b` : à arbitrer par le Project Lead. **La fusion n'attend pas cette réponse** (contrairement à D1).
- Le rattachement de #1450 à la release (milestone 2026-12-11 aujourd'hui).

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défaut revérifié au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).
- 2026-12-03 : validation P1 (Opus) 0/0/3/7, remédiée. Statut remis à `drafted`. Corrections : M-1 `fromProjectIds` (D3, AC-1, test 1bis, M8) ; M-2 drapeau `closedPeriod` par écriture, `period_exposure_in_tx` rend les identifiants exposés (D3, AC-8, test 5bis, M7/M9, tâche) ; M-3 décision D7 « pas de rattrapage », question au Project Lead, phrase du manuel ; L-1 D1 : la question part, la fusion attend ; L-2 phrase du manuel l. ~902 ; L-3 route `POST /api/v1/invoices/{id}/reassign-project` ; L-4 gardes de registre du test 6 corrigées ; L-5 ordre D4 testé (test 1, M10) ; L-6 manuels DE/IT/EN : rien à modifier ; L-7 statut.
- 2026-12-03 : validation P2 (Sonnet) 0/0/1/7, remédiée. Corrections : M-1 `fromProjectIds` ne garde que les lignes qui changent (`null` en tête pour une ligne sans compte ; D3, AC-1, test 1bis dont le cas `NULL`, M8bis) ; L-1 helper d'audit nouveau (tests 1 et 7) ; L-2 paramètres `entityType`/`entityId` (AC-3, test 7) ; L-3 `ClosedPeriodExposure`, seul appelant, helper `exposure` (D3, modules, tâche) ; L-4 refus sans trace d'écriture (AC-8, AC-6) ; L-5 texte du manuel (période close conservée, « y » levé, phrase de la l. ~902 proposée) ; L-6 D7 : la fusion n'attend pas ; L-7 `api-external.md` : mention *(depuis la vX.Y.Z, à fixer au tag)*. Une passe P3 reste due (MEDIUM rendu).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
- 2026-12-03 : validation P3 (Opus) 0/1/2/8, **non remédiée** (rapport hors dépôt, kesh-gate-logs/nuit-2026-12-03/78-2-validation-P3.md). **HIGH H-1 (défaut d'origine)** : la fiche 48-2a (Epic 51, branche story/48-2-reimputation-ecriture-manuelle) et la 36-16c réservent déjà le code `journal_entry.project_reassigned` avec d'autres `details` (`lines: [{ entryId, lineId, fromProjectId, toProjectId }]`, drapeau du geste). Deux epics, un même contrat : arbitrage du Project Lead (CLAUDE.md). Options : (a) aligner la 78-2 sur la forme de la 48-2a, `invoiceId` en plus (recommandation de l'orchestrateur : un seul schéma) ; (b) un code distinct ; (c) réécrire la 48-2a. Boucle suspendue, statut `drafted` jusqu'à la réponse.
