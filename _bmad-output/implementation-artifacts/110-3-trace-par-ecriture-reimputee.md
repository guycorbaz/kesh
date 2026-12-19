# Story 110-3 : Une trace d'audit au nom de chaque écriture réimputée

Status: drafted

*Fiche rédigée le 2026-12-19 (Sonnet 5.5), `bmad-create-story`. Epic 110 (corrections de la v0.27.1), **sans migration**. Issue : **#1450** (P2 : piste de contrôle incomplète vue depuis l'écriture ; aucun montant ni compte touché). Branche de story : `story/110-3-trace-par-ecriture-reimputee`, partie de `epic/110-corrections-0271`. Modules : `kesh-db` (dépôt), `kesh-api` (registre des libellés), `kesh-i18n` (quatre locales). Un seul module de production avec logique ; **pas de dérogation de splitting**.*

## Story

En tant que comptable qui ouvre l'*Historique* d'une écriture, je veux y voir le changement de compte analytique qui l'a modifiée, afin que la piste de contrôle se lise depuis l'écriture et non seulement depuis la facture.

## Contexte et preuve au code

- Le geste « changer le compte analytique » d'une facture client (`reassign_invoice`, `crates/kesh-db/src/repositories/project_reassignment.rs:689`, route `POST /api/v1/invoices/{id}/reassign-project`, `crates/kesh-api/src/routes/invoices.rs:1513`) réécrit `project_id` sur **toutes les lignes** des écritures concernées et incrémente leur `version` (`reassign_lines_in_tx`, `:624`, appelé en `:786`) ; ces écritures s'affichent alors « Modifiée ».
- **Une seule trace** est écrite (`audit_log::insert_in_tx`, `:802-818`) : action `invoice.project_reassigned`, entité `invoice`, `entity_id = invoice_id`, `details { fromProjectId, toProjectId, journalEntryIds, closedPeriodsAcknowledged }`, par `NewAuditLogEntry::par(acteur, …)`, donc déjà au nom de la clé d'API quand il y en a une. **Aucune** trace n'a pour entité `journal_entry`.
- Le lien *Historique* de la fiche d'une écriture (`frontend/src/routes/(app)/journal-entries/[id]/+page.svelte:852`) filtre le journal d'audit sur `entity_type = journal_entry` et le numéro de l'écriture : la réimputation n'y figure donc pas. Seule la fiche d'une écriture porte ce lien (manuel `tracabilite-journal-d-audit.tex:87`).
- **Précédents au code, à copier** : le geste « attributs de ligne » écrit déjà **une trace par écriture** (`journal_entry.line_attributes_changed`, `crates/kesh-db/src/repositories/line_attributes.rs:785-796`, entité `journal_entry`, `entity_id = entry_id`, dans la transaction), et le manuel le dit (`tracabilite-journal-d-audit.tex:86`).
- **Inventaire clos des écritures qu'une réimputation modifie** (relevé au code, `:731-775`) — l'ensemble `ids` de `entry_ids_in_tx(…, false)`, restreint par `entries_that_change` (`:560`) à celles dont une ligne ne porte pas déjà le compte visé, `NULL` compris :
  1. l'**écriture de vente** de la facture (`invoices.journal_entry_id`) ;
  2. les écritures de **règlement** (`invoice_settlements.journal_entry_id`), rapprochées comprises, et le **solde du reste** d'une facture payée (c'est un règlement) ; un règlement **groupé** (ligne attribuée) est refusé en amont (`409 PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`, `:748-757`), donc jamais touché ;
  3. l'écriture de l'**avoir** (`credit_notes.journal_entry_id`, `Option`) ;
  4. **aucune contre-passation** : `include_reversals = false` pour la facture client (`:731-735`, doc de `entry_ids_in_tx`) ; un règlement annulé perd sa ligne et garde son ancien compte (manuel `comptabilite-analytique.tex:205`).
  Un brouillon n'a pas d'écriture : seule la facture change (aucune trace d'écriture). Une écriture dont toutes les lignes portent déjà le compte n'est pas touchée : ni version, ni trace d'écriture.
- **Seul appelant de production** de `reassign_invoice` : la route (`invoices.rs:1524`). `reassign_lines_in_tx` n'a, hors tests, que cet appelant (inventaire `journal_frozen_inventory.rs`, motif `reassign_lines_in_tx(`). La facture fournisseur (36-16b) n'a pas de geste équivalent dans le dépôt aujourd'hui ; la règle « une trace par écriture modifiée » vaudra pour lui quand il existera (le correctif se pose dans une fonction générique du patron, § Décision).
- **Libellés** : `ACTIONS` (`crates/kesh-api/src/audit_labels.rs:170-184`, liste triée, garde `tests/audit_label_registry.rs`) ne connaît pas d'action `journal_entry.project_reassigned` ; `journal_entry` est déjà un type d'entité connu (`audit_labels.rs:45`). Clé i18n dérivée : `audit-log-action-journal-entry-project-reassigned` (à ajouter aux quatre `messages.ftl`, à côté de `…-invoice-project-reassigned`, fr `:4860`, de `:4776`, en `:4782`, it `:4777`).
- Le manuel dit aujourd'hui le défaut : « Cette entrée est celle de la facture. Les écritures n'ont pas la leur. » (`comptabilite-analytique.tex:207`) ; et `docs/api-external.md:1048` décrit l'audit de la route comme une seule trace.
- Décision de Guy du 2026-11-20 (story 48-2, Q2) : **« une trace par écriture modifiée »**. Epic 110, Q5 : garder aussi la trace de la facture. **À confirmer par Guy** (voir *Questions*).

## Décision technique

1. **Deux niveaux de trace, dans la même transaction que les `UPDATE`.**
   - la trace de la facture **reste telle quelle** (`invoice.project_reassigned`, mêmes `details`, mêmes tests) : l'historique de la facture continue de montrer le geste ;
   - **une trace par écriture réellement modifiée** (celles de `changing`, soit `changed_ids`) : action neuve **`journal_entry.project_reassigned`**, entité `journal_entry`, `entity_id` = l'écriture, au nom de l'`acteur` par `NewAuditLogEntry::par` (clé d'API comprise), `details` :
     ```json
     { "fromProjectIds": [<comptes distincts des lignes avant, NULL compris, triés>],
       "toProjectId": <compte visé ou null>,
       "invoiceId": <la facture>,
       "closedPeriodsAcknowledged": <bool, exposition > 0 ET accusé> }
     ```
     `fromProjectIds` est une **liste** : une écriture manuelle peut porter des comptes différents par ligne ; une valeur unique mentirait. Source : les `LockedLine` déjà lues sous verrou (`:758-760`), aucune lecture de plus. `closedPeriodsAcknowledged` de l'écriture est **vrai seulement si cette écriture était exposée** (calculée par écriture, pas globalement) ; si le calcul par écriture demande de changer `period_exposure_in_tx`, la fiche prend la plus simple des deux variantes : le booléen de l'exposition globale de l'appel, comme la trace de la facture (variante retenue par défaut, écrite au manuel et au guide de l'API ; **à trancher en validation si l'on veut mieux**).
2. **Une fonction générique du patron, à côté de `reassign_lines_in_tx`** : `audit_reassigned_entries_in_tx(tx, acteur, changing, lines, to_project_id, source_ref, acknowledged)`. Elle écrit les traces d'écriture par `id` croissant, **avant** celle de la facture, dans la transaction ; un échec d'une trace fait échouer le geste entier (comme aujourd'hui pour la facture, test `a_failing_trace_fails_the_whole_gesture`). Tout futur geste du patron (facture fournisseur) l'appelle : la règle ne s'oublie pas par appelant. `source_ref` porte le type et l'identifiant de la pièce (`invoice`, id) pour le champ `invoiceId` (nommé `documentType`/`documentId` si la fiche de la facture fournisseur le généralise ; pour l'instant `invoiceId`).
3. **Pas de trace pour une écriture non modifiée** (déjà au bon compte) ni pour le cas « rien à faire » (`200`, rien écrit, comme aujourd'hui, AC11 de la 36-16a).
4. **Aucune migration, aucun changement de contrat de l'API** : la réponse (`{ invoice, journalEntryIds }`) ne change pas ; seuls des éléments s'ajoutent au journal d'audit (lisible par `GET /api/v1/audit-log` : une action de plus dans la liste connue). Ajout sans rupture : `c`.
5. **Attribution (dépendance déclarée avec la 110-2, #431).** La 110-3 s'écrit sur la **forme actuelle** : l'écrivain d'audit est `NewAuditLogEntry::par(acteur, …)` avec `Acteur { user_id, api_key_id }` (`crates/kesh-db/src/entities/audit_log.rs:173`), déjà reçu par `reassign_invoice`. **Ordre recommandé : 110-3 avant 110-2** (c'est celui de l'epic, qui le motive par le fait de « ne pas résoudre deux fois »). Si la 110-2 entre **avant** : la 110-3 reprend `main`/l'epic, lit la forme alors en vigueur de l'écrivain et de `Acteur`, et ne change que **l'appel** de la nouvelle fonction (même `acteur` transmis, même constructeur) ; elle ne duplique rien de la 110-2 (aucune garde, aucun changement d'`Acteur`, aucune conversion de site). Côté garde `audit_acteur_garde.rs` : la 110-3 ne crée **aucun** site `AConvertir` (elle n'écrit pas de littéral `Acteur`) ; elle vérifie, à l'étape 0, que la garde reste verte avec la fonction neuve.

### Variantes écartées

- *Remplacer* la trace de la facture par celles des écritures : l'historique de la facture ne montrerait plus le geste (recommandation Q5 de l'epic).
- *Réutiliser* `journal_entry.line_attributes_changed` : ce serait mentir sur le geste (autre action, autres `details`, autre libellé au journal) ; le filtre *Action* du journal ne distinguerait plus les deux.
- *Écrire les traces à la route* : hors transaction, donc possible incohérence entre version modifiée et trace.

## Critères d'acceptation

1. **AC1.** Une réimputation d'une facture client **payée** (vente + règlement(s) + solde) écrit, en plus de `invoice.project_reassigned` (inchangée, une seule), **une** trace `journal_entry.project_reassigned` par écriture dont une ligne change, entité `journal_entry`, `entity_id` = l'écriture, `details` ci-dessus ; ni plus (une écriture déjà au bon compte n'a pas la sienne), ni moins.
2. **AC2.** Facture **annulée** : traces de la vente et de l'avoir ; facture **brouillon** : aucune trace d'écriture, la trace de la facture seule.
3. **AC3.** L'*Historique* de la fiche d'une écriture réimputée (`journal_entry`, son numéro) montre la trace, libellée dans la langue de l'installation (« Compte analytique de l'écriture changé », et ses trois traductions), jamais la clé brute ni le code.
4. **AC4.** Par une **clé d'API** : chaque trace d'écriture porte `actor_type = 'api_key'` et la clé, comme celle de la facture.
5. **AC5.** **Atomicité** : un échec d'écriture d'une trace (déclencheur `SIGNAL` sur `audit_log`) fait échouer le geste entier ; ni `project_id`, ni `version`, ni aucune trace n'a changé.
6. **AC6.** « Rien à faire » (`200`, `journalEntryIds: []`) et tout refus (périodes closes, gel, version périmée, règlement groupé) : **aucune** trace, ni de facture ni d'écriture (rien n'est écrit avant l'étape 8).
7. **AC7.** Aucun montant, compte du plan, date, numéro, lettrage ni règlement ne change ; réponse de la route et `journalEntryIds` **inchangés** ; la trace de la facture garde exactement ses `details` (test existant T8 intact).
8. **AC8.** Le libellé est enregistré : `journal_entry.project_reassigned` figure dans `ACTIONS` (ordre trié), et les quatre catalogues portent `audit-log-action-journal-entry-project-reassigned` ; les gardes `audit_label_registry.rs`, `audit_route_registry.rs` et `audit_acteur_garde.rs` restent vertes.
9. **AC9.** **Manuel** : la règle visible est écrite (voir tâche 5) ; **guide de l'API** : la ligne d'audit de la route décrit les deux niveaux de trace.

## Tâches

0. **Étape 0.** Relire `project_reassignment.rs:560-818`, `line_attributes.rs:775-800` (précédent), `audit_labels.rs`, `audit_acteur_garde.rs` ; **recompter** l'inventaire des écritures (vente, règlements, solde, avoir ; aucune contre-passation) et les appelants de `reassign_lines_in_tx` (`grep -rn "reassign_lines_in_tx(" crates/`) ; si la 110-2 est entrée, relire la forme de l'écrivain et d'`Acteur` (décision 5) ; lire la doc `docs/testing.md` § *Base de dev jetable* avant de lancer des tests avec base.
1. **Test rouge d'abord (commit 1, sans correctif)** dans `crates/kesh-api/tests/project_reassignment_e2e.rs` (patron T8 : `audits`, `paid_invoice`, `linked_entries`) :
   - facture payée réimputée : `audits(&pool, "journal_entry.project_reassigned")` doit compter **une trace par écriture modifiée** (rouge : zéro) ; détails, entité, ordre ;
   - **assertion de montage** : le nombre d'écritures liées (`linked_entries`) vaut le nombre attendu (vente + règlement + solde) avant le geste, et la `version` de chacune a augmenté d'une unité après ; sans elle le test passerait à vide ;
   - cas annulée (vente + avoir), brouillon (aucune), clé d'API (AC4), « rien à faire » et refus (aucune trace, AC6), échec de trace (AC5, extension du test `a_failing_trace_fails_the_whole_gesture` : aucune trace d'écriture ne subsiste) ;
   - un test de l'*Historique* par la route d'audit filtrée `entityType=journal_entry&entityId=<écriture>` (AC3) et du libellé traduit dans les quatre locales (par le bundle réel, patron `audit_labels.rs::tests`).
2. **Correctif (commit 2).** Ajouter `audit_reassigned_entries_in_tx` à `project_reassignment.rs` et l'appeler dans `reassign_invoice` entre `reassign_lines_in_tx` et la trace de la facture ; doc-comment de `reassign_invoice` et de l'en-tête du module (étape 8 : « l'audit » devient « les audits : écritures, puis facture ») ; `journal_entry.project_reassigned` à `ACTIONS` (après `line_attributes_changed`, avant `reversed`) ; quatre entrées `.ftl` (fr « Compte analytique de l'écriture changé », de « Analytisches Konto der Buchung geändert », en « Journal entry analytical account changed », it « Conto analitico della registrazione cambiato »). Greper le symptôme (`project_reassigned`, « Les écritures n'ont pas la leur », « une seule trace ») sur code, tests, i18n et manuels (décision de propagation).
3. **Mutation nommée.** (a) retirer l'appel de `audit_reassigned_entries_in_tx` → les tests AC1/AC2/AC4 rougissent ; (b) la faire écrire pour **toutes** les écritures de l'ensemble au lieu de `changing` → AC1 (écriture déjà au bon compte) rougit ; (c) l'appeler **après** le `COMMIT` ou hors transaction (autre exécuteur) → AC5 rougit. Restaurer, **toucher les fichiers** (cargo garde le binaire muté après un `cp`/`mv`), relancer au vert.
4. **Libellés** : lancer la garde `audit_label_registry` ; vérifier à l'écran (recette visuelle) l'*Historique* d'une écriture réimputée, sur une base de démonstration, thème clair, quatre locales si possible (au moins fr) ; captures dans `kesh-gate-logs/`, jointes au Dev Agent Record et au prompt de revue.
5. **Manuel (règle visible, décision du 2026-12-01).**
   - `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex:206-207` : remplacer « Cette entrée est celle de la facture. Les écritures n'ont pas la leur. » par la règle : chaque écriture modifiée a **sa propre entrée**, « Compte analytique de l'écriture changé », visible dans son *Historique* ; la facture garde la sienne ; une écriture déjà au bon compte n'en a pas ; l'entrée d'écriture donne les anciens comptes de ses lignes, le nouveau, la facture, et la confirmation d'une période close ;
   - `tracabilite-journal-d-audit.tex` (près de `:86`) : ajouter l'action «~Compte analytique de l'écriture changé~» au même titre que «~Attributs de ligne modifiés~», et dire que l'*Historique* d'une écriture la montre ;
   - ne pas répéter : la règle s'écrit **une fois** (`comptabilite-analytique.tex`), le chapitre de traçabilité renvoie (`\S\ref{…}`) ;
   - **PDF** : contrôler le manuel, PDF compris, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), pour toute autre phrase qui dit « une seule entrée » ; les PDF ne se commitent pas dans la branche (régénérés à la release) ;
   - **guide de l'API** `docs/api-external.md:1048` : « Audit : `invoice.project_reassigned` … » complété par « et, **une par écriture modifiée**, `journal_entry.project_reassigned` `details { fromProjectIds, toProjectId, invoiceId, closedPeriodsAcknowledged }`, dans la même transaction, au nom de la clé quand une clé agit ».
6. **Dev Agent Record, Change Log, `sprint-status.yaml`** par le workflow de développement (pas par cette fiche).

## Contrôles et gate

- **Story `kesh-db` : gate complet** (touche un dépôt de `kesh-db`, le patron des gestes d'écriture) : `cargo fmt --all -- --check`, `cargo build --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/test-fast.sh`, puis `scripts/gate-ci.sh <base>` à la clôture ; base remise à zéro avant (§ *Base de gate* du CLAUDE.md) ; verrou `flock` du gate et `scripts/mem-guard.sh`. Entre passes : gate ciblé `binary(project_reassignment_e2e)`, `binary(audit_label_registry)`, `binary(audit_route_registry)`, `binary(audit_acteur_garde)`, `binary(journal_frozen_inventory)`, `binary(account_freezes_refusals)`.
- **Frontend** : aucun changement de code (le journal rend les libellés du serveur) ; si un test d'i18n le demande, `npm run lint-i18n-ownership` et `npm run test:unit`.
- **E2E Playwright complet** à la clôture (règle de l'epic) ; un rouge se juge contre `docs/testing.md` § *Les échecs attendus*, rejoué sur `main`.
- **Aucune migration** : pas d'entrée à `docs/migrations-idempotence-audit.md`, pas de `grep migrations.len()`.
- Le story file n'affirme que ce qui a tourné.
- **Boucle de revue** : règle du CLAUDE.md (modèle alterné, première passe jamais ciblée, axes exercés et non exercés déclarés) ; **les prompts nomment le manuel** (`comptabilite-analytique.tex`, `tracabilite-journal-d-audit.tex`, PDF aplati) et le guide de l'API.

## Dev Notes

- **Pourquoi `fromProjectIds` est une liste** : l'invariant « toutes les lignes portent le compte de la pièce » vaut à la création, pas après coup pour une écriture saisie à la main ou antérieure à la 36-16a ; une liste dit la vérité sans choix arbitraire.
- **Volume** : une facture a quelques écritures (vente, règlements, solde, avoir) ; N traces + 1 est borné par ce nombre, pas par les lignes.
- **Ordre des verrous** inchangé : l'audit s'écrit à l'étape 8, après tous les verrous ; l'insertion dans `audit_log` ne prend aucun verrou sur les tables du patron.
- **Facture fournisseur** (36-16b) : quand son geste existera, il appelle la même fonction avec `include_reversals = true`, et ses contre-passations auront aussi leur trace ; rien à coder ici.
- **Cas rare qui s'écrit, ne se code pas** : les traces des écritures **déjà** réimputées avant la v0.27.1 n'existent pas et ne se reconstruisent pas (l'ancienne trace de la facture porte `journalEntryIds`) ; une phrase du manuel le dit.

## Questions pour Guy

Aucune qui retienne la story.

*À confirmer sans bloquer* (Q5 de l'epic) : **recommandation retenue par la fiche** — garder la trace de la facture **et** ajouter une trace par écriture, conforme à votre décision du 2026-11-20 « une trace par écriture modifiée ». Variante contraire (remplacer) écartée : elle ferait perdre l'historique de la facture. Secondaire : la trace d'écriture porte `closedPeriodsAcknowledged` de l'**appel** (variante simple retenue), non un booléen par écriture ; dites si vous voulez la précision par écriture.

## Notes de version (v0.27.1)

> **Journal d'audit** : le changement de compte analytique d'une facture laisse désormais une entrée au nom de **chaque écriture modifiée**, visible dans son *Historique*, en plus de celle de la facture (« Compte analytique de l'écriture changé »). Aucun montant ni compte ne change. Les réimputations faites avant cette version n'ont pas ces entrées. Sans migration. Le journal d'audit de l'API compte une action de plus, `journal_entry.project_reassigned` (ajout sans rupture).

## Change Log

- 2026-12-19 — Fiche rédigée (Sonnet 5.5). Établi au code : une seule trace (`invoice.project_reassigned`, `project_reassignment.rs:802-818`), aucune au nom d'une écriture ; précédent par écriture dans `line_attributes.rs:785` ; inventaire des écritures touchées (vente, règlements, solde, avoir ; ni contre-passation ni règlement groupé) ; manuel et guide de l'API à corriger (`comptabilite-analytique.tex:207`, `api-external.md:1048`). Dépendance déclarée : écrit sur la forme actuelle de l'écrivain d'audit (`NewAuditLogEntry::par(Acteur, …)`) ; ordre recommandé 110-3 avant 110-2. Statut `drafted`, validation à lancer.
