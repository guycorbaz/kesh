# Story 78-2-audit-reimputation-par-ecriture : la réimputation analytique d'une facture trace chaque écriture modifiée (#1450)

Status: ready-for-dev

## Story

En tant que **comptable qui consulte l'historique d'une écriture**,
je veux que **le changement de compte analytique d'une facture laisse une trace d'audit au nom de chaque écriture qu'il modifie**,
afin que l'écran *Historique* d'une écriture « Modifiée » dise ce qui l'a modifiée.

- Issue : [#1450](https://github.com/guycorbaz/kesh/issues/1450) (**P2**, piste de contrôle incomplète ; aucun montant ni compte touché). **Epic 78**, release visée v0.23.1 (milestone 2026-12-11 de l'issue : rattachement à confirmer par le Project Lead).
- **Aucune migration, aucun changement de contrat de l'API** : un code d'action de plus au journal ; la réponse du geste est inchangée. Release `c`.
- Modules touchés : `kesh-db` (`repositories/project_reassignment.rs`), `kesh-api` (`audit_labels.rs`, tests), `kesh-i18n` (libellé d'audit, quatre locales), manuel FR (paragraphe de la trace), `docs/api-external.md`.
- Ne recoupe aucun epic de la release (Epic 75 touche l'attribution d'acteur, #431 : on emploie `NewAuditLogEntry::par`, déjà celui du dépôt, voir D4).

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Le défaut existe encore. Dans `crates/kesh-db/src/repositories/project_reassignment.rs` :

- `reassign_invoice` (l. ~430-555) ne pose, à l'étape (8), qu'**une** trace : `audit_log::insert_in_tx(… NewAuditLogEntry::par(acteur, "invoice.project_reassigned", "invoice", invoice_id, …))` (l. 533-548), avec `journalEntryIds: changed_ids` en détail (`changed_ids` défini l. 516).
- Juste avant, `reassign_lines_in_tx(&mut tx, company_id, &changed_ids, project_id)` (l. 517) **incrémente la `version` de chaque écriture changée** (fonction terminée l. ~390 : `UPDATE … version = version + 1`, `rows_affected` contrôlé). Ces écritures s'affichent donc « Modifiée », sans qu'aucune ligne du journal d'audit ne porte `entity_type = 'journal_entry'` et leur `entity_id`.
- L'écran *Historique* d'une écriture lit le journal par entité (`audit_log::find_by_entity(pool, "journal_entry", id, …)`) : il ne voit rien du changement.
- Le code d'action existe côté registre : `audit_labels.rs` l. 158 (`invoice.project_reassigned`) ; les codes d'écriture, l. 166-170 (`journal_entry.created`, `.deleted`, `.duplicate_confirmed`, `.reversed`, `.updated`). Libellés : `fr-CH/messages.ftl` l. 4530 (`audit-log-action-invoice-project-reassigned`), l. 3805-3808 et 4618 pour les écritures ; mêmes clés dans `de-CH`, `en-CH`, `it-CH`.
- Aucun autre appelant du patron (`reassign_lines_in_tx`, `lock_entries_and_lines_in_tx`…) : la 48-1 (facture fournisseur) n'est pas livrée, elle suivra la même règle quand elle le sera (hors périmètre ici).

## Décisions

- **D1 — « En plus de », non « à la place de » : la trace de la facture reste.** *Décision de l'agent qui rédige la fiche, **à confirmer par le Project Lead** : l'issue renvoyait le choix à la fiche.* Motifs : (a) elle ne retire rien de la piste existante ; `invoice.project_reassigned` porte ce que les traces par écriture ne portent pas (l'ancien et le nouveau compte **de la facture**, `closedPeriodsAcknowledged`), et l'écran de la facture comme les exports d'audit la montrent déjà ; (b) elle évite de changer un code d'action déjà publié (0.19.0), que des clients de l'API ou des filtres de l'utilisateur peuvent employer ; (c) le coût est une ligne de plus par écriture modifiée, dans la même transaction. La décision de Guy du 2026-11-20 (« une trace par écriture modifiée ») reste respectée à la lettre : la facture garde la sienne, chaque écriture reçoit la sienne.
- **D2 — Une trace par écriture qui change réellement**, non par écriture de la facture : on itère sur `changed_ids` (les écritures dont au moins une ligne change de compte), **pas** sur `ids`. Une écriture déjà alignée n'a pas été modifiée, et sa `version` n'a pas bougé. « Rien à faire » : toujours **aucune** trace, ni de la facture ni d'une écriture (comportement actuel, test existant).
- **D3 — Nouveau code d'action `journal_entry.project_reassigned`**, entité `journal_entry`, `entity_id` = l'identifiant de l'écriture. On **ne réemploie pas** `journal_entry.updated` : son libellé (« Écriture modifiée ») ne dit pas pourquoi, et il a le détail de la modification d'une saisie. Détails : `{ "invoiceId": n, "fromProjectId": p, "toProjectId": q, "closedPeriodsAcknowledged": bool }`, avec `fromProjectId` = compte **de la facture** avant le geste (l'écriture, elle, peut porter autre chose ; l'ancien compte de chaque ligne n'est pas lu par le patron, on ne l'ajoute pas ici). Libellé fr : « Compte analytique de l'écriture changé » ; trois autres locales à traduire dans le même geste.
- **D4 — Même transaction, même acteur, même ordre.** Les traces d'écriture se posent dans la transaction du geste, par `NewAuditLogEntry::par(acteur, …)` (la clé d'API quand il y en a une, jamais `user()`), **par identifiant d'écriture croissant**, **avant** celle de la facture et avant le `COMMIT` ; un échec d'une seule fait échouer le geste entier (comme aujourd'hui pour la trace de la facture).
- **D5 — Pas de « pattern batch ».** Le geste est tout-ou-rien sur une facture, pas un lot de propositions : aucun `FailedProposal`, aucune réponse partielle. Dit ici pour qu'on ne le cherche pas.
- **D6 — La réponse HTTP ne change pas** (`journalEntryIds`, `version`, montants). Seul le journal d'audit grossit.

## Critères d'acceptation

1. **AC-1** — Réimputer une facture payée (vente, règlement, solde) de P vers Q : le journal contient **une** ligne `invoice.project_reassigned` (inchangée, mêmes détails) **et** une ligne `journal_entry.project_reassigned` par écriture changée, `entity_type = journal_entry`, `entity_id` = chaque écriture, `details` selon D3, `actor_type` et `actor_api_key_id` identiques à ceux de la ligne de la facture.
2. **AC-2** — Les deux sources s'accordent : l'ensemble des `entity_id` des traces d'écriture est **égal** à `journalEntryIds` de la trace de la facture et à celui de la réponse HTTP.
3. **AC-3** — *Historique* d'une écriture touchée (écran et `GET` du journal filtré sur l'entité) : la trace apparaît, libellée dans la langue de l'installation.
4. **AC-4 (rien à faire)** — facture et lignes déjà au compte visé : `200`, aucune trace de nulle sorte, aucune `version` changée.
5. **AC-5 (écriture déjà alignée)** — une écriture de la facture dont les lignes portent déjà le compte visé ne reçoit **pas** de trace et garde sa `version`.
6. **AC-6 (atomicité)** — si l'insertion d'une trace d'écriture échoue (déclencheur `SIGNAL` sur `audit_log`, comme `a_failing_trace_fails_the_whole_gesture`), le geste entier échoue : lignes, `version`s, facture inchangées, aucune trace posée.
7. **AC-7 (acteur)** — par une clé d'API, chaque trace d'écriture porte `actor_type = api_key` et la clé (comme `the_trace_names_the_api_key`).
8. **AC-8 (période close)** — l'exposition à une période close accusée par un Administrateur : `closedPeriodsAcknowledged: true` sur les traces d'écriture comme sur celle de la facture ; un refus n'écrit aucune trace (`audits(...).is_empty()` conservé).
9. **AC-9 (gardes de registre)** — le code `journal_entry.project_reassigned` est inscrit à `audit_labels.rs` (liste triée par code), les quatre catalogues portent `audit-log-action-journal-entry-project-reassigned`, et les gardes `audit_label_registry` et les tests de synchronisation des catalogues passent **sans** assouplissement.
10. **AC-10 (documentation)** — manuel FR et `docs/api-external.md` décrivent les deux traces (tâches).

## Tests à écrire, en rouge d'abord

Dans `crates/kesh-api/tests/project_reassignment_e2e.rs` (helpers `audits`, `linked_entries`, `entry_versions`, `setup`, `paid_invoice`), chacun **vu rouge sur `origin/main`** :

1. `each_changed_entry_gets_its_own_trace` (AC-1, AC-2, AC-3 côté base).
2. `an_already_aligned_entry_gets_no_trace` (AC-5) : facture avec une écriture déjà à Q, une à P.
3. `nothing_to_do_writes_no_entry_trace` (AC-4), à greffer sur le test « rien à faire » existant (l. ~1468 : `audits(...).await.len()`).
4. `a_failing_entry_trace_fails_the_whole_gesture` (AC-6) : déclencheur ciblé `NEW.action = 'journal_entry.project_reassigned'` pour **prouver** que c'est la trace d'écriture, non celle de la facture, qui fait échouer.
5. `the_entry_traces_name_the_api_key` (AC-7) ; `the_entry_traces_carry_the_closed_period_acknowledgement` (AC-8).
6. Garde de registre : le test d'inventaire existant de `audit_label_registry.rs` (`les_codes_de_l_inventaire_sont_verifies_dans_le_fichier_de_leur_site`) doit **voir** le nouveau site ; s'il garde une liste à compléter (fichier du site `project_reassignment.rs`), la compléter et recompter. Un test de catalogue (quatre locales) pour la clé.
7. Un test d'historique : lecture du journal filtré `entity_type=journal_entry&entity_id=<id>` après le geste, une ligne au bon libellé.

## Mutations à jouer

- **M1** — retirer la boucle des traces d'écriture → tests 1, 2 (côté positif), 5 rougissent.
- **M2** — itérer sur `ids` au lieu de `changed_ids` → le test 2 (AC-5) rougit.
- **M3** — mettre `NewAuditLogEntry::user(...)` à la place de `::par(acteur, …)` → le test 5 (clé d'API) rougit.
- **M4** — poser les traces **après** le `COMMIT`, ou avaler l'erreur d'insertion (`let _ =`) → le test 4 rougit.
- **M5** — mauvais `entity_type` (`"invoice"`) ou `entity_id` (celui de la facture) → les tests 1 et 7 rougissent.
- **M6** — retirer la trace de la facture (variante « à la place de ») → les tests existants (`the_trace_names_the_api_key`, etc.) rougissent : preuve que D1 est tenue.
- **M7** — omettre `closedPeriodsAcknowledged` des détails d'écriture → le test 5 rougit.
- Après chaque mutation : restaurer, puis **toucher le fichier** (cargo garde le binaire muté).

## Tâches

- [ ] Branche `story/78-2-audit-reimputation-par-ecriture` depuis `epic/78-bugs-simples` ; rouge d'abord (tests 1 à 7).
- [ ] `project_reassignment.rs` : boucle des traces d'écriture (D2 à D4) ; mettre à jour le commentaire de l'étape (8), le doc-comment de `reassign_invoice` (« La trace… » → les deux traces) et l'en-tête du module.
- [ ] `audit_labels.rs` + quatre catalogues FTL ; gardes de registre.
- [ ] Manuel FR et `docs/api-external.md` (AC-10).
- [ ] Mutations M1 à M7 au Dev Agent Record.
- [ ] Grep du symptôme avant la passe (§ *Propagation post-patch*) : `grep -rn "journalEntryIds\|project_reassigned" crates frontend/src docs` ; chaque site qui dit « une seule trace » ou « la trace » au singulier se corrige.
- [ ] Gate ciblé en cours ; **gate complet obligatoire** : le dépôt `kesh-db` est touché (§ *Exception `kesh-db`*), et `gate-ci` à la clôture.

## Manuel et captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`, § *Changer le compte analytique après coup*, puce « La trace », l. ~5296) : la phrase actuelle dit « chaque changement est inscrit au journal d'audit (*Compte analytique de la facture changé*) ». À réécrire en phrases de **25 mots au plus**, **sans** « depuis la version X », par exemple : « Chaque changement est inscrit au journal d'audit, sur la facture et sur chaque écriture modifiée. La facture garde l'ancien et le nouveau compte et les écritures touchées. L'*Historique* d'une écriture montre ce qui l'a modifiée. Une clé d'API y est nommée. » Vérifier d'abord au PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) qu'aucune autre phrase ne dit « une trace ». Les manuels DE, IT, EN sont tenus à part par la release ; on n'y touche pas dans cette story.
- **`docs/api-external.md`** (l. ~753, route `POST /invoices/{id}/project`) : ajouter que le journal reçoit une ligne `journal_entry.project_reassigned` par écriture modifiée, en plus de `invoice.project_reassigned`.
- **Captures** (§ *Recette visuelle*) : l'écran *Historique* d'une écriture n'est pas modifié dans sa forme (une ligne de plus, libellé nouveau). **Une capture** de l'*Historique* d'une écriture réimputée, sur base de démonstration, thème clair, jointe au Dev Agent Record et au prompt de la revue ; le libellé y est lu, pas seulement testé.

## Notes de version

- Le changement de compte analytique d'une facture inscrit désormais, au journal d'audit, une ligne au nom de **chaque écriture modifiée** (*Compte analytique de l'écriture changé*), en plus de celle de la facture : l'*Historique* d'une écriture « Modifiée » dit ce qui l'a modifiée. Aucun montant ni compte du plan n'est touché.

## Points à confirmer par le Project Lead

- **« En plus de » ou « à la place de »** la trace de la facture (D1) : la fiche retient **« en plus de »** (rien ne disparaît de la piste existante). Si Guy préfère « à la place de », seule la ligne de la facture et les tests qui la lisent changent ; le code d'action `invoice.project_reassigned` devrait alors être gardé au registre pour les anciennes lignes.
- Le rattachement de #1450 à la release (milestone 2026-12-11 aujourd'hui).

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défaut revérifié au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
