# Story 75-3 : Avoir — une réponse perdue ne se rejoue pas à l'aveugle (#1357)

Status: done

<!-- Fiche rédigée le 2026-12-02 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-75-3`, branche `story/75-3-avoir-reponse-perdue`, partie de `epic/75-corrections-jeudi` à **`36ecc85b5`** (elle-même partie de `main` à `34e48cb25`). **Tout le code cité est lu à `36ecc85b5`.** Epic : `planning-artifacts/epic-75-corrections-jeudi.md`. Clé `sprint-status.yaml` : `75-3-avoir-reponse-perdue`. Coupure : jeudi 2026-12-03 au soir, release du vendredi 2026-12-04. **Aucune migration.** -->

## Story

En tant que comptable de Kesh, quand la réponse à « Créer un avoir » se perd, je veux que l'écran relise la facture, me dise si l'avoir a été créé et ne me laisse pas rejouer le geste à l'aveugle, pour que mon second clic ne produise ni double envoi, ni refus incompréhensible.

- Issue : [#1357](https://github.com/guycorbaz/kesh/issues/1357) (**P2**). **Aucune migration, aucune règle comptable, aucun changement d'API.**
- Modules de production touchés : **deux** (la fiche facture `routes/(app)/invoices/[id]` du frontend, et `kesh-i18n`). Le manuel français ne compte pas. Cinq au plus : respecté.

## Vérification préalable : l'issue est-elle déjà corrigée ?

**Non, encore présente à l'écran ; déjà bornée côté serveur** (lu à `36ecc85b5`).

- `gh issue view 1357 --json state` : `OPEN` ; l'issue ne porte aucun commentaire. `git log --oneline -- 'frontend/src/routes/(app)/invoices/[id]/+page.svelte' crates/kesh-db/src/repositories/credit_notes.rs` : aucun commit postérieur au constat du 2026-11-19 qui touche ce geste (le dernier, `34e48cb25`, ajoute des liens de compte). Recherche `gh issue list --state all --search "avoir réponse perdue"` et `git log --grep 1357` : aucune PR ni issue qui le couvre (à rejouer à l'étape 0 du développement).
- **Le « second avoir » n'est pas atteignable.** `crates/kesh-db/src/repositories/credit_notes.rs:366-` (`create_credit_note`) verrouille la facture (`FOR UPDATE`, l. 386-392), refuse un statut autre que `validated` (l. 399-404, `IllegalStateTransition`), refuse un avoir déjà présent (l. 441-448, avec `UNIQUE(invoice_id)` en base), et passe la facture à `cancelled` dans la même transaction (l. 843-844). Le test `credit_notes_repository.rs:323` (`credit_note_refused_when_already_credited`) fige ce refus. L'étiquette de l'issue (« crée un second avoir ») est donc à **nuancer** au compte rendu de la story : un second avoir ne se crée pas.
- **Ce qui reste, et que la story corrige** : `routes/(app)/invoices/[id]/+page.svelte:115-132` (`confirmCreateCreditNote`) — aucun `if (creditNoteSubmitting) return` avant l'`await` (le bouton est seulement `disabled`, l. 1969) ; le `catch` (l. 125-128) ne distingue **aucune issue inconnue** : après une réponse perdue, l'avoir existe et la facture est `cancelled`, mais l'écran garde le dialogue ouvert et, au second clic, affiche le refus **générique** du serveur, « Transition d'état interdite », sans dire que l'avoir **a été créé**, sans relire la facture, sans lien vers lui. *(Validation P1, F2 : le texte « un avoir ne peut viser qu'une facture validée (statut actuel : 'cancelled') » de `credit_notes.rs:401` n'atteint **pas** le client — `errors.rs:6811-6817` rend `DbError::IllegalStateTransition` en 409 `ILLEGAL_STATE_TRANSITION` avec la clé `error-illegal-state`, le message détaillé n'allant qu'au journal ; le refus de l'avoir déjà présent, l. 440-446, prend le même chemin.)* Le comptable peut conclure à un échec et recommencer par un autre chemin (dévalidation, nouvelle facture).

## Le motif commun — ce que la story réemploie, sans rien dupliquer

Le motif est celui de 73-1b (`origin/epic/73-corrections-suite`, fiche `73-1b-reponses-perdues-lot-et-piece.md`) : garde synchrone, avis « issue inconnue », relecture, `isSettlementOutcomeUnknown`, `catch` borné. **Rien de ce code n'est dans la base de cette branche** (l'Epic 73 n'est pas dans `main`) ; on réemploie ce qui y est **déjà** :

| Brique | Où (`36ecc85b5`) | Emploi |
|---|---|---|
| `isSettlementOutcomeUnknown(err)` | `frontend/src/lib/shared/utils/unknown-outcome.ts:60-63` (vrai pour un timeout, une coupure, 502/504, tout 5xx et toute erreur qui n'est pas une `ApiError`) | **Réemployé tel quel**, déjà importé par la page (`+page.svelte:34`). Aucun nouveau prédicat. |
| Motif « verify / blocked » du règlement | `+page.svelte:535-577` (`settleOutcome`, `rereadAfterSettle`) et avis `:1264-1286` (`data-testid="settle-unknown-outcome"`) ; clé « Relire » `invoice-settle-unknown-reread` | **Calqué** : même état à trois valeurs, même forme d'avis, **même clé « Relire »** (réemployée, non recréée). La relecture de l'avoir est plus courte (la facture seule : pas de règlements). |
| `getInvoice(id)` | déjà importé par la page | la relecture : la facture `cancelled` prouve l'avoir (UNIQUE + transition dans une transaction). |
| Bouton « Voir les avoirs » (`goto('/credit-notes')`) et clé `credit-notes-view-list` | `+page.svelte:1255-1258`, déjà dans la branche `cancelled` | le lien de vérification : **réemployé**, rien à créer. |

**Coordination avec la 75-2 (facture client, #1354).** Au moment de la rédaction (`git fetch`, 2026-12-02), `origin/story/75-2-facture-reponse-perdue` **n'existait pas encore** ; à la validation P1, elle porte la seule fiche (`116e570b6`, `drafted`), dont la D2 écarte toute extraction (« les stories 75-3 (avoir) et 75-4 (relevé) copieront la forme *sans* qu'on la factorise ici ; […] c'est [la 75-4] qui l'extrait ») et dont la D5 n'a pas de relecture (la création n'a pas d'identifiant). Il n'y a donc **aucun helper commun** à citer, et **cette story n'en crée aucun** (aucun fichier neuf hors tests : la logique tient dans deux fonctions locales de la page, calquées sur le règlement voisin). Les deux stories touchent des pages différentes (75-2 : formulaire de facture ; 75-3 : fiche `invoices/[id]`) : pas de conflit de fichier attendu, hors les catalogues i18n (« chaque epic dans son bloc ; un conflit se garde des deux côtés »). **À l'étape 0 du développement** : `git fetch origin` puis `git log origin/story/75-2-facture-reponse-perdue` ; **si la 75-2 a livré un helper partagé** (état d'envoi, avis), **l'importer** au lieu de la logique locale, le citer au Change Log, et ne pas en écrire un second. Les clés i18n propres à l'avoir (`credit-notes-…`) restent à cette story.

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), hors de cette story.

## Décisions

- **D1 — garde synchrone.** `confirmCreateCreditNote` commence par `if (creditNoteSubmitting) return` (lu avant tout `await`). Le bouton reste `disabled` pendant l'envoi.
- **D2 — issue inconnue.** Un `catch` borné : `isSettlementOutcomeUnknown(err)` → le dialogue se **ferme**, l'état `creditNoteOutcome` passe à `'blocked'` (le geste est fermé tant que la facture n'est pas relue), `getInvoice(id)` relit ; relue, l'état passe à `'verify'`. Un échec de relecture laisse `'blocked'` : « Relire » est le seul geste offert, « Créer un avoir » est `disabled`. Tout autre refus (4xx lisible), hors le 409 `ILLEGAL_STATE_TRANSITION` de D6, reste l'erreur ordinaire dans le dialogue, inchangé.
- **D3 — l'avis dit ce que la relecture a vu, et rien de plus** (`data-testid="credit-note-unknown-outcome"`, le bouton « Relire » de l'état bloquant `data-testid="credit-note-unknown-reread"`). Le texte est fonction du **seul statut relu** :
  - relue `cancelled` (`credit-notes-unknown-outcome-created`) : « La facture est annulée : l'avoir a été créé. Vérifiez-le dans la liste des avoirs. » (avec « Voir les avoirs », déjà présent dans la branche `cancelled`) ;
  - relue encore `validated` (`credit-notes-unknown-outcome-none`) : « La facture est encore validée : aucun avoir n'est enregistré pour l'instant. Après un délai dépassé, Kesh peut encore l'écrire : relisez la facture avant de recommencer. » **Cet avis offre le bouton « Relire »** (`credit-note-unknown-reread`, clé `invoice-settle-unknown-reread`, même fonction `rereadAfterCreditNote` : état `'blocked'` pendant la relecture, puis `'verify'`) : l'avis invite à relire, le geste doit exister (validation P2, F2) ; les avis « avoir créé » et « n'est plus validée » ne l'offrent pas (la relecture a tranché). — **jamais « aucun avoir n'a été enregistré » sans réserve** (validation P1, F1 : après un `TIMEOUT` du client, la transaction du serveur peut être encore en cours, `getInvoice` lit alors `validated`, puis le `COMMIT` passe ; le manuel le dit déjà du règlement, `user-manual.tex:2025-2027`). L'état ne revient à `'known'` qu'à l'**envoi effectif** de « Créer un avoir » (rouvrir le dialogue garde l'avis, revue de code L-5) ; si le serveur a écrit entre-temps, le second envoi est refusé et relu (D6) ;
  - relue dans un autre statut (dévalidée ailleurs, brouillon ; `credit-notes-unknown-outcome-not-validated`) : « La facture n'est plus validée : aucun avoir n'a été créé. » **Prémisse vérifiée à la rédaction** (`grep -n "status = 'cancelled'" crates/kesh-db/src` : seul `credit_notes.rs:843` annule une facture ; `invoices.rs:4115` est un test) ; le développeur la rejoue à l'étape 0 ; si elle cessait d'être vraie, l'avis ne conclurait pas « avoir créé » et dirait seulement « la facture est annulée : vérifiez la liste ».
- **D4 — le serveur n'est pas modifié** (le refus de la facture non validée et de l'avoir déjà présent est le dernier filet ; son test est figé, non remplacé). L'écran ne rejoue pas la règle métier.
- **D5 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration) ; #1354 (75-2) ; #1366 (75-4) ; tout autre site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici. Le libellé générique `error-illegal-state` du serveur n'est **pas** modifié (D4) : c'est l'écran qui, sur ce refus, relit (D6).
- **D6 — un refus d'état relit la facture** (validation P1, F2). Un rejet de `createCreditNote` en **409 `ILLEGAL_STATE_TRANSITION`** (facture plus validée, ou avoir déjà présent : les deux seuls `IllegalStateTransition` de `create_credit_note`) dit que la facture a changé ; « Transition d'état interdite » ne le dit pas. Le dialogue se ferme et la page relit **par le même chemin que D2** (`rereadAfterCreditNote`, `'blocked'` puis `'verify'`), et l'avis de D3 dit ce que la relecture a vu (relue `cancelled` : l'avoir a été créé). C'est le cas de la réponse perdue dont le serveur a écrit **après** la relecture, et celui d'un second onglet. Les autres refus 4xx (`CREDIT_NOTE_INVOICE_SETTLED`, comptes archivés, `VALIDATION_ERROR`…) restent l'erreur ordinaire dans le dialogue (AC5). Même forme que la fiche d'une facture fournisseur (34-8 : « refus qui relit la facture », doc-comment d'`isSettlementOutcomeUnknown`).

## Critères d'acceptation

1. **AC1 (D1).** Deux clics synchrones sur « Créer un avoir » (dialogue de confirmation) n'envoient **qu'une** requête : `createCreditNote` appelé une fois.
2. **AC2 (D2).** Après une issue inconnue (coupure, timeout, 502/504, 5xx, erreur non-API), le dialogue se ferme, la facture est relue (`getInvoice` appelé), et « Créer un avoir » ne renvoie rien avant la fin de la relecture.
3. **AC3 (D3).** Facture relue `cancelled` : l'avis dit que l'avoir a été créé et « Voir les avoirs » est offert ; facture relue `validated` : l'avis dit qu'aucun avoir n'est enregistré **pour l'instant** et invite à relire avant de recommencer (jamais une conclusion sans réserve) ; facture relue dans un autre statut : l'avis dit qu'elle n'est plus validée.
4. **AC4 (D2).** Relecture en échec : état bloquant, avis dédié, bouton « Relire » seul, « Créer un avoir » inactif ; « Relire » réussi débloque comme en AC3. L'avis « encore validée » offre aussi « Relire » (D3) ; il bloque le geste le temps de la relecture.
5. **AC5.** Un refus 4xx lisible (ex. `CREDIT_NOTE_INVOICE_SETTLED`, 409) reste l'erreur ordinaire **dans le dialogue**, sans avis d'issue inconnue ; test existant `invoice-settlements-page.test.ts:230-247` inchangé et vert.
6. **AC6 (D4).** Le serveur refuse toujours un second avoir (`credit_notes_repository.rs:323` vert, **non modifié**).
7. **AC7.** Les textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, `sitesTotal` recompté).
8. **AC8.** Recette visuelle jointe.
9. **AC9.** Manuel français et notes de version à jour.
10. **AC10 (D6).** Un rejet 409 `ILLEGAL_STATE_TRANSITION` de `createCreditNote` ferme le dialogue, relit la facture (`getInvoice` appelé) et montre l'avis de D3 selon le statut relu (relue `cancelled` : « l'avoir a été créé ») ; « Transition d'état interdite » n'est pas affiché dans le dialogue.

## Tests — un test rouge d'abord, puis les mutations

Les tests s'écrivent **avant** le correctif et **rougissent sur `36ecc85b5`** (journal de chaque rouge dans `e753/`).

| Test | Rouge parce que… |
|---|---|
| **Test rouge principal** — `frontend/src/routes/(app)/invoices/[id]/invoice-credit-note-unknown-outcome-page.test.ts` (nouveau ; gabarit : `invoice-settlements-page.test.ts`, mêmes simulacres de `createCreditNote` et `getInvoice`) : « issue inconnue : `createCreditNote` rejeté en `NETWORK_ERROR` → dialogue fermé, `getInvoice` rappelé, avis `credit-note-unknown-outcome` » | `+page.svelte:125-128` ne relit rien et garde le dialogue ouvert avec « Échec de la création de l'avoir » |
| même fichier — « deux clics synchrones : un seul appel » (AC1) ; les deux `fireEvent.click` sur `invoice-credit-note-confirm` se lancent **sans `await` entre eux** (`createCreditNote` rendu pendant), sans quoi l'attribut `disabled` posé au rendu suffit et la mutation M1 survit | aucune garde avant l'`await` (l. 116-118) |
| même fichier — « relue `cancelled` : avis « avoir créé » + « Voir les avoirs » ; relue `validated` : avis « pour l'instant » ; relue `draft` : avis « n'est plus validée » » (AC3) | pas d'avis |
| même fichier — « 409 `ILLEGAL_STATE_TRANSITION` : dialogue fermé, `getInvoice` rappelé, relue `cancelled` → avis « avoir créé », pas de « Transition d'état interdite » dans le dialogue » (AC10) | `+page.svelte:126` affiche `err.message` dans le dialogue |
| même fichier — « relecture en échec : bloqué, bouton Relire seul, bouton Créer inactif ; Relire réussi débloque » (AC4) ; et « relue `validated` : l'avis offre Relire ; Relire relit (`getInvoice` rappelé), bloque pendant la relecture » (AC4, D3) | pas d'état bloquant |
| même fichier — « issue inconnue » rejouée pour **chaque famille** de `isSettlementOutcomeUnknown` : `TIMEOUT`, `NETWORK_ERROR`, 502, 504, 503 (5xx), erreur non-API (`new Error`) — tableau de cas `it.each` (AC2) | un seul cas (`NETWORK_ERROR`) laisserait survivre un prédicat rétréci |
| même fichier — « 409 `CREDIT_NOTE_INVOICE_SETTLED` : erreur dans le dialogue, pas d'avis d'issue inconnue » (AC5) | **vert dès le départ** : il fige la non-régression (la mutation M3 le fait rougir) |
| `crates/kesh-db/tests/credit_notes_repository.rs:323` (existant) | **vert dès le départ**, non modifié : fige le filet serveur (AC6) ; la mutation M4 ne le fait pas rougir, c'est `:240` (`credit_note_refused_on_draft_invoice`) qui rougit (revue de code, L-1) |
| E2E `frontend/tests/e2e/credit-note-unknown-outcome.spec.ts` (nouveau, **un seul parcours**, gabarit `invoices-settle-unknown-outcome.spec.ts` : `route.fetch()` envoie, `route.abort()` jette la réponse) : l'avoir est réellement écrit, l'écran avertit, relit, montre la facture annulée et « Voir les avoirs » mène à la liste des avoirs, où il figure | pas d'avis (le test d'unité ne prouve pas la coupure réelle) |

**Mutations** (chacune doit être **tuée** ; journal `e753/mut/` ; fichier **touché après restauration**, binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | retire `if (creditNoteSubmitting) return` | AC1 |
| M2 | une issue inconnue retombe sur `creditNoteError` (retour à l'ancien `catch`) | AC2 |
| M3 | un 409 lisible traité en issue inconnue (`isSettlementOutcomeUnknown` remplacé par `true`) | AC5 |
| M4 | serveur : retire le refus de la facture non `validated` (`credit_notes.rs:399-404`) | AC6 (`credit_notes_repository.rs:240`, `credit_note_refused_on_draft_invoice` ; `:323` survit, le refus de l'avoir déjà présent l. 441-448 rattrape la facture annulée) |
| M5 | l'avis ignore la facture relue (toujours « avoir créé ») | AC3 |
| M6 | la relecture en échec débloque quand même le bouton | AC4 |
| M7 | le 409 `ILLEGAL_STATE_TRANSITION` retombe sur `creditNoteError` (branche de D6 retirée) | AC10 |
| M8 | l'avis relu `validated` perd sa réserve (texte « aucun avoir n'a été enregistré ») | AC3 (le test lit « pour l'instant ») |
| M9 | la branche de D6 s'élargit à **tout** 409 (le test sur `err.status === 409`, non sur `err.code === 'ILLEGAL_STATE_TRANSITION'`) | AC5 (`CREDIT_NOTE_INVOICE_SETTLED`, 409, doit rester dans le dialogue) |
| M10 | le bouton « Relire » de l'avis `validated` est retiré | AC4 (test « Relire » du tableau) |

À la clôture : **grep du symptôme** sur tout le dépôt (`createCreditNote\(`, `creditNoteSubmitting`) — un seul site d'appel hors tests (`+page.svelte:121`), jeton compris — puis la passe de revue.

## Tâches et modules

Deux modules.

1. Étape 0 : `git fetch`, regarder la 75-2 (helper partagé ? l'importer) ; rejouer la recherche d'issues couvrantes.
2. Tests rouges (Vitest) AC1-AC5, puis le spec E2E.
3. `routes/(app)/invoices/[id]/+page.svelte` : garde (D1), état `creditNoteOutcome` et `rereadAfterCreditNote` (D2), branche du 409 `ILLEGAL_STATE_TRANSITION` (D6), avis (D3, `data-testid` `credit-note-unknown-outcome` et `credit-note-unknown-reread`), `disabled` du bouton « Créer un avoir » (l. 1200-1206) tant que l'état est bloquant ; retour à `'known'` à la réouverture du dialogue. Le doc-comment d'`isSettlementOutcomeUnknown` (`unknown-outcome.ts`), qui nomme chacun de ses emplois, reçoit un paragraphe « Story 75-3 (#1357) — la création d'un avoir » (commentaire seul : aucun module de plus).
4. i18n ×4 (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc `credit-notes-`) : `credit-notes-unknown-outcome-created`, `credit-notes-unknown-outcome-none`, `credit-notes-unknown-outcome-not-validated`, `credit-notes-unknown-reread-failed` ; « Relire » : clé existante `invoice-settle-unknown-reread`. `sitesTotal` de `i18n-keys.test.ts` recompté.
5. Manuel, notes de version, captures.

Règle P6 (migrations) : sans objet. `README.md` (Feuille de route) : rien à changer (corrections de l'Epic 75, à vérifier au commit de clôture).

## Recette visuelle (AC8)

Contrôles visibles touchés : l'avis d'issue inconnue de la fiche facture et le bouton « Créer un avoir » inactif. Captures, thème clair, base de démonstration **jetable** `kesh_e2e_753` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e753/captures/` : (1) fiche facture validée, dialogue de confirmation ouvert ; (2) après coupure, avis « avoir créé » et « Voir les avoirs » (facture annulée) ; (3) avis « aucun avoir enregistré » (facture restée validée, coupure avant l'écriture, simulée par interception sans `route.fetch()`) ; (4) relecture en échec : avis, « Relire », « Créer un avoir » inactif ; (5) refus 409 de D6 (second onglet : avoir créé dans un premier onglet, puis « Créer un avoir » dans le second, resté sur la facture validée) : dialogue fermé, avis « avoir créé » ; (6) refus 409 de D6 avec facture **dévalidée** dans le second onglet (dévalidation dans le premier) : avis « n'est plus validée » ; (7) avis « aucun avoir pour l'instant » avec son bouton « Relire ». Chaque prise vérifie d'abord l'état (texte de l'avis lu). Les issues inconnues se provoquent par interception Playwright (`route`), jamais sur une base de production.

## Le manuel (`docs/manual/fr/user-manual.tex`)

Règle « toute règle visible s'écrit au manuel » : l'avis et le blocage sont visibles. Site : `\subsection{Avoirs et notes de crédit}` (`:2211`, `\label{sec:avoirs}`), après les **trois** `keshwarning` des refus (l. 2224-2262) et avant le `keshnote` de l'avoir total (l. 2264-2266) : un `keshnote` « Réponse perdue à la création d'un avoir » — si la connexion tombe pendant la création, Kesh ferme le dialogue, relit la facture et le dit : facture annulée = avoir créé (liste des avoirs) ; facture encore validée = aucun avoir **pour l'instant**, mais après un délai dépassé le serveur peut encore l'écrire : \emph{Relire} (bouton de l'avis) avant de recommencer ; facture relue ni validée ni annulée (dévalidée entre-temps, dans un autre onglet) = « La facture n'est plus validée : aucun avoir n'a été créé » ; le bouton « Voir les avoirs » mène à la liste, où l'avoir figure ; tant que la relecture échoue, « Créer un avoir » est inactif, « Relire » est le seul geste ; et si un nouvel essai est refusé parce que la facture n'est plus validée, Kesh la relit de même et dit si l'avoir a été créé (D6). Les PDF ne se commitent pas : `.tex` seul. **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Fiche d'une facture : si la réponse à « Créer un avoir » se perd, l'écran relit la facture et dit si l'avoir a été créé, au lieu de laisser rejouer le geste ; un refus parce que la facture n'est plus validée la relit de même ; un double clic ne part plus deux fois (#1357). » **Aucune migration, aucune rupture d'API.** (Le serveur refusait déjà un second avoir ; le défaut était l'absence d'avertissement.)

## Ressources réservées

- Port du backend de test : **3753** ; bases : **`kesh_753`** (gate), **`kesh_e2e_753`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e753/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md`).
- Gates : **ciblé** entre les passes (Vitest du fichier touché ; `cargo nextest run -E 'binary(credit_notes_repository)'` seulement pour M4), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée), `KESH_TEST_MODE=true` des deux côtés.

## Validation P1

`bmad-create-story validate`, passe 1, **complète** (Opus 5.5, contexte frais), le 2026-12-02, sur `df5cb40ce` (fiche) et le code à `36ecc85b5` (`git pull --ff-only` : à jour). Remédiations appliquées dans la fiche.

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW** (7 findings, tous remédiés dans la fiche).

| # | Sév. | Constat (lu au code) | Remédiation |
|---|---|---|---|
| F1 | MEDIUM | D3 et AC3 faisaient dire à l'écran, facture relue `validated`, « Aucun avoir n'a été enregistré ; vous pouvez recommencer ». Faux après un `TIMEOUT` du client : `create_credit_note` tient la facture `FOR UPDATE` jusqu'au `COMMIT` (`credit_notes.rs:386-392`, `:843`), `getInvoice` lit la version validée tant que la transaction n'est pas validée, et le `COMMIT` peut passer après. Le manuel le dit déjà du règlement (`user-manual.tex:2026`, « Après un délai dépassé, le serveur peut encore écrire »). Le motif de référence ne conclut jamais à l'absence (73-1b, D4 : « Le lot a peut-être été créé »). | D3 : texte « pour l'instant » + « relisez avant de recommencer » ; AC3 ; mutation M8 ; manuel. |
| F2 | MEDIUM | Constat et D5 faux : le refus d'un avoir sur une facture non validée n'arrive **pas** au client sous « un avoir ne peut viser qu'une facture validée (statut actuel : 'cancelled') » (`credit_notes.rs:401`, journal seulement), mais en 409 `ILLEGAL_STATE_TRANSITION`, « Transition d'état interdite » (`errors.rs:6811-6817`, clé `error-illegal-state` ; aucune traduction propre dans `routes/credit_notes.rs:192-218`). Avec F1, le second clic après une écriture tardive (ou depuis un second onglet) montrait ce refus incompréhensible, contraire à l'énoncé de la story (« ni refus incompréhensible »). | Constat rectifié ; D6 (le 409 `ILLEGAL_STATE_TRANSITION` ferme le dialogue et relit par le chemin de D2) ; D2 et D5 alignés ; AC10, test, mutation M7, capture (5), manuel, notes de version. |
| L1 | LOW | Site du manuel : « après les deux `keshwarning` (l. 2224-2240) » ; il y en a trois (l. 2224-2232, 2234-2252, 2254-2262), puis un `keshnote` (l. 2264-2266). | Emplacement rectifié. |
| L2 | LOW | Coordination 75-2 datée : `origin/story/75-2-facture-reponse-perdue` existe désormais (`116e570b6`, fiche seule), sa D2 écarte explicitement tout helper commun. | Paragraphe mis à jour, citation de la D2 de la 75-2. |
| L3 | LOW | `data-testid` du bouton « Relire » de l'avis non nommé ; test d'AC1 sans précision sur la synchronie des clics (M1 survivrait à deux clics séparés par un `await`, le `disabled` suffisant alors). | `credit-note-unknown-reread` nommé ; précision au tableau des tests. |
| L4 | LOW | Le doc-comment d'`isSettlementOutcomeUnknown` (`unknown-outcome.ts:38-59`) nomme chacun de ses emplois (33-6, 34-8, 48-12b) ; le nouvel emploi n'y figurait pas. | Tâche 3 : paragraphe « Story 75-3 » (commentaire seul). |
| L5 | LOW | « Voir les avoirs mène à l'avoir » : le bouton mène à la liste (`goto('/credit-notes')`, `+page.svelte:1255-1257`) ; AC8 et AC9 tenaient sur une ligne. | Libellé rectifié ; AC8 et AC9 séparés. |

**Vérifié au code, sans finding** : `confirmCreateCreditNote` (`+page.svelte:115-132`, pas de garde avant l'`await`, `disabled` l. 1969) ; `isSettlementOutcomeUnknown` (`unknown-outcome.ts:60-63`, déjà importé l. 34) et `isApiError` par forme (`api-error.ts:20-29`, donc le simulacre `{code,status}` du test `invoice-settlements-page.test.ts:231-247` reste un 4xx et AC5/M3 tiennent) ; motif `verify/blocked` (`+page.svelte:539-577`, avis l. 1264-1286, clé `invoice-settle-unknown-reread` au catalogue FR l. 909) ; « Voir les avoirs » dans la seule branche `cancelled` (l. 1252-1258) et `credit-notes-view-list` au catalogue ; filet serveur (`credit_notes.rs:386-392`, `399-404`, `440-446`, `843`) et test `credit_notes_repository.rs:323` ; seul site qui passe une facture à `cancelled` hors test : `credit_notes.rs:843` (grep `status = 'cancelled'`) ; gabarits E2E `invoices-settle-unknown-outcome.spec.ts` présents ; aucun helper de la 73-1b (`origin/story/73-1b-…`, `origin/epic/73-…`) ne touche `unknown-outcome.ts` ni `invoices/[id]/+page.svelte` (diff à trois points) : rien à importer, aucun conflit de fichier attendu hors catalogues ; modules : deux (page `invoices/[id]` et `kesh-i18n`), le doc-comment de L4 ne change aucun code ; aucune migration (P1-P8 sans objet).

**Axes exercés** : constats au code (frontend, dépôt, mapper d'erreurs, route) ; décisions et AC contre le code et contre le motif 73-1b ; tests rouges et mutations (survie possible de M1, tenue de M3 avec `isApiError`) ; réemploi sans duplication (`isSettlementOutcomeUnknown`, `rereadAfterSettle`, clés existantes, 75-2) ; manuel FR `.tex` (`\subsection{Avoirs et notes de crédit}`, l. 2211-2266, et § règlement l. 2019-2027) : chaque règle visible de D1-D6 a sa phrase prévue au `keshnote` ; recette visuelle (états couverts, base jetable) ; modules et splitting ; sprint-status.

**Axes non exercés** : PDF du manuel aplati (`pdftotext`) — sans objet à ce stade, la fiche n'a encore rien écrit au manuel ; manuels DE/IT/EN (README seul, non relus) ; exécution d'un test ou d'une mutation (aucun code) ; traductions DE/IT/EN des textes neufs (non rédigées) ; comportement de la page quand l'`id` de la route change sans démontage (non vérifié, existant aussi pour le règlement) ; existence de la règle « Toute règle visible s'écrit au manuel » au `CLAUDE.md` (grep vide au dépôt : la règle est citée par la fiche et par la 75-2, D7, non par `CLAUDE.md`).

**Statut** : deux MEDIUM rendus par cette passe ⇒ § *Review Iteration Rule* : une passe 2 est requise (Sonnet, contexte frais ; complète, D6 étant une décision neuve). La fiche reste `drafted`.

## Validation P2

`bmad-create-story validate`, passe 2, **complète** (Sonnet 5.5, contexte frais ; la P1 était Opus), le 2026-12-02, sur `5a19867ee` (`git pull --ff-only` : à jour) et le code à `36ecc85b5`. Remédiations appliquées dans la fiche.

**Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** (5 findings, tous remédiés dans la fiche).

| # | Sév. | Constat (lu au code) | Remédiation |
|---|---|---|---|
| F1 | MEDIUM | Règle du Project Lead du 2026-12-01 (« toute règle visible s'écrit au manuel ») : le `keshnote` prévu ne disait pas le troisième avis de D3 (« La facture n'est plus validée : aucun avoir n'a été créé »), visible et atteignable (dévalidation dans un autre onglet, puis 409 de D6) ; ni « Voir les avoirs » ; et il parlait de « relire » sans nommer le geste. | Manuel : les trois avis, « Voir les avoirs », le bouton « Relire ». |
| F2 | LOW | D3 : l'avis « encore validée » invitait à « relire la facture avant de recommencer », mais seul l'état bloquant offrait « Relire » (`+page.svelte`, motif calqué du règlement `:1264-1286`, où le bouton est sous `settleOutcome === 'blocked'`). Instruction sans geste. | D3 : « Relire » offert aussi dans cet avis ; AC4 ; test ; mutation M10 ; capture (7) ; manuel. |
| F3 | LOW | Recette visuelle : l'avis « n'est plus validée » n'avait aucune capture, alors qu'il s'obtient naturellement (dévalidation dans le premier onglet). | Captures (6) et (7). |
| F4 | LOW | Tests : AC2 énumère timeout, coupure, 502/504, 5xx, non-API, mais le test rouge n'en jouait qu'un (`NETWORK_ERROR`) ; aucune mutation ne couvrait un D6 élargi à tout 409 (`status === 409`). | Test `it.each` des six familles ; mutation M9. |
| F5 | LOW | Citation `credit_notes.rs:440-446` (avoir déjà présent) : le code est à 441-448. | Rectifiée à la première occurrence (la table de la P1 garde sa date). |

**Vérifié au code, sans finding.**
- **D6, pas de faux positif.** `errors.rs:6811-6817` rend `IllegalStateTransition` en 409 `ILLEGAL_STATE_TRANSITION`, libellé générique. Dans `create_credit_note` (`credit_notes.rs:366-`), la variante n'a que deux sources (l. 399-404 et l. 446-449). Les appels de la chaîne n'en ajoutent aucune : `journal_entries::create_in_tx` ne la rend que pour un projet archivé (`projects.rs:118`, via `validate_taggable_in_tx`), et les lignes de l'avoir portent `project_id: None` (`credit_notes.rs:291`, `304`, `322` ; `:768` copie le projet de la facture au niveau de l'écriture, que `create_in_tx` ne revalide pas : « SANS re-check archivé », `:765`) ; `fiscal_years`, `credit_note_number_sequences`, `company_invoice_settings` et `letterings::sync_invoice_in_tx` ne la rendent pas (`grep` sur tout `crates/kesh-db/src`). Les autres 409 de la route ont un autre code : `CREDIT_NOTE_INVOICE_SETTLED` (`CreditNoteBlockedBySettlement`), `OPTIMISTIC_LOCK_CONFLICT` (l. 854, inatteignable sous `FOR UPDATE` + `status = 'validated'`). La branche doit donc tester `err.code`, non `err.status` (M9). Le client conserve le `code` du corps (`api-client.ts:306`).
- **F1 de la P1 : le texte contre le manuel.** `user-manual.tex:2025-2027` : « Après un délai dépassé, le serveur peut encore écrire, sans que Kesh puisse dire jusqu'à quand : laissez-lui du temps, relisez, et vérifiez » ; l'avis « pour l'instant … relisez la facture avant de recommencer » dit la même chose. Réserve correcte.
- **Prémisse de D3, 3e cas** : seul `credit_notes.rs:843` passe une facture à `cancelled` (`grep`, `invoices.rs:4115` est un test) ; une facture relue ni `validated` ni `cancelled` n'a donc pas d'avoir.
- **AC et tests** : AC1 (clics sans `await` entre eux : `disabled` posé au rendu seulement, M1 tue) ; AC5 (`isApiError` par forme, `invoice-settlements-page.test.ts:233`) ; AC6 (`credit_notes_repository.rs:323`, intact) ; clé « Relire » dans les quatre locales (`messages.ftl` l. 909 FR, 847 DE/IT/EN) ; site d'appel unique de `createCreditNote(` ; deux modules (page `invoices/[id]`, `kesh-i18n`) ; aucune migration.
- **Manuel** : `\subsection{Avoirs et notes de crédit}` à `:2211`, trois `keshwarning` (2224-2262), `keshnote` `:2264` : le site tient.

**Axes exercés** : D6 contre `errors.rs`, `routes/credit_notes.rs`, tout `create_credit_note` et ses appels (autres 409 possibles) ; F1 de la P1 contre le manuel ; AC1-AC10, tests rouges, mutations M1-M8 (survie, ordre D2/D6) ; manuel FR `.tex` contre D1-D6, règle du 2026-12-01 ; recette visuelle (états couverts) ; modules, splitting, migration ; citations de lignes ; cohérence avec le motif du règlement voisin.

**Axes non exercés** : PDF du manuel aplati (`pdftotext`) — rien n'est encore écrit au manuel ; manuels DE/IT/EN (README seul) ; exécution de tests ou de mutations (aucun code) ; textes DE/IT/EN des clés neuves (non rédigés) ; `README.md` (Feuille de route) ; 75-2 (`origin/story/75-2-…`, non relue à cette passe) ; changement d'`id` de route sans démontage ; existence de la règle du 2026-12-01 dans `CLAUDE.md` (absente de `main`, annoncée par la commande).

**Statut** : un MEDIUM rendu par cette passe ⇒ § *Review Iteration Rule* : une passe 3 est requise (Opus, contexte frais ; **ciblée possible** sur le seul commit de cette remédiation s'il ne touche que la fiche, mais le manuel et D3 changent : préférer une passe complète). La fiche reste `drafted`.

## Validation P3 (ciblée)

Passe **ciblée**, une seule lentille (cohérence de la remédiation P2 avec le reste de la fiche et avec le code), en contexte frais, Haiku 5.5, le 2026-12-02, sur le seul commit `5953b5aab` (`git pull --ff-only` : à jour). Le commit ne touche que la fiche et `sprint-status.yaml` : aucun code de production change.

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.** Aucun finding ; aucune correction de texte nécessaire.

**Vérifié, sans finding.**
- **D3, le bouton « Relire » de l'avis « encore validée ».** Il n'existe pas encore dans `+page.svelte` : `grep -nF 'credit-note-unknown-reread'` et `grep -nF 'rereadAfterCreditNote'` ne rendent rien, ni `grep -nF 'credit-notes-unknown-outcome-none'`. C'est attendu, le code de la story n'est pas écrit (base `36ecc85b5`). Le geste réutilise l'existant : `grep -nF 'invoice-settle-unknown-reread'` rend `+page.svelte:1283` et `:1313` (règlement), clé présente en FR `messages.ftl:909`, DE `:847`, IT `:847`, EN `:847`.
- **AC4, D3 et M10 disent la même chose.** AC4 (« l'avis « encore validée » offre aussi « Relire » ») et le tableau de tests (ligne « relue `validated` : l'avis offre Relire ») portent le même geste que M10 (« le bouton Relire de l'avis `validated` est retiré »).
- **Plan du manuel.** Le `keshnote` (fiche, § *Le manuel*) nomme les trois avis avec les mêmes mots que D3 et AC3 : « aucun avoir pour l'instant », « La facture n'est plus validée : aucun avoir n'a été créé », « Voir les avoirs », « Relire ».
- **M9 et AC5/AC10.** M9 (branche sur `err.code`, non sur `err.status`) est tuée par l'AC5 (409 `CREDIT_NOTE_INVOICE_SETTLED` doit rester dans le dialogue), et la discrimination par code est écrite à D6 et à AC10 (`ILLEGAL_STATE_TRANSITION`). Le code existant suit déjà ce motif : `+page.svelte:491` (`err.code === 'ILLEGAL_STATE_TRANSITION' || …`).
- **Citation `credit_notes.rs:441-448`.** `sed -n '441,448p'` rend le bloc de la requête `FOR UPDATE` sur l'avoir existant (l. 441-445) et le refus `IllegalStateTransition` (l. 446-448) : la citation tient.

**Axes exercés** : D3 contre le code (`grep -nF`), AC4 et M10, plan du manuel contre AC3/D3, M9 contre AC5/AC10 et le code existant (`+page.svelte:491`), citation de lignes (`sed`).

**Axes non exercés** : tout le reste de la fiche (AC1-AC3, AC5-AC9, tests rouges, mutations M1-M8, recette visuelle), le manuel PDF aplati (`pdftotext`), les textes DE/IT/EN des clés neuves, `README.md`, la branche 75-2, l'exécution de tests ou d'E2E (aucun code).

**Statut** : aucun finding au-dessus de LOW ⇒ `ready-for-dev` (fiche et `sprint-status.yaml`). Réserve signalée à l'orchestrateur : la fiche prescrivait (§ *Validation P2*) une passe 3 **complète** (Opus) ; la passe ciblée ne se justifie que si la dernière remédiation ne touche pas de code de production, ce qui est le cas du commit `5953b5aab`. L'arbitrage revient à l'orchestrateur.

## Dev Agent Record

Développement (Sonnet 5.5), 2026-12-02. Journaux : `kesh-gate-logs/e75/75-3/` (`rouge.log`, `vert.log`, `mut/M*.log`, `front-final.log`, `check-final.log`, `i18n.log`, `manuel-aplati.txt`, `e2e.log`). Commits : tests rouges `613c31b49` ; correctif `0c5c420ef` ; manuel `46064a429` ; E2E `c52c7e8e4` puis `4757e0b72` (fonction dupliquée retirée).

- **Étape 0** : `origin/story/75-2-facture-reponse-perdue` ne porte que la fiche (aucun helper partagé) : rien à importer, logique locale à la page. Prémisse de D3 rejouée : `status = 'cancelled'` n'est écrit que par `credit_notes.rs:843`.
- **Test rouge** (`rouge.log`) : 13 rouges sur 14 (AC5 vert dès le départ). **Vert** : 14/14 (`vert.log`).
- **Correctif** : `+page.svelte` — garde synchrone (D1), `creditNoteOutcome` (`known`/`verify`/`blocked`) et `rereadAfterCreditNote` (D2), branche `ILLEGAL_STATE_TRANSITION` par `code` (D6), avis `credit-note-unknown-outcome` selon le seul statut relu (D3) avec « Relire » (`credit-note-unknown-reread`), bouton « Créer un avoir » `disabled` si bloqué, retour à `known` à la réouverture ; `data-testid="invoice-view-credit-notes"` ajouté à « Voir les avoirs » (la garde `e2e-selecteurs-traduits` refusait un sélecteur sur le libellé) ; doc-comment d'`isSettlementOutcomeUnknown` complété.
- **i18n** : quatre clés `credit-notes-unknown-*` dans les quatre locales, repli Svelte identique au fr-CH ; `sitesTotal` **4090 → 4095** (4 avis + « Relire », relevé par la garde). `cargo test -p kesh-i18n` : 43 passés. `lint-i18n-ownership` : PASS.
- **Mutations** (Edit, restaurées par Edit, `git diff` vide, fichier touché) : M1 tuée (AC1), M2 tuée (12 rouges), M3 tuée (AC5 + test 25-4-a), M5 tuée (2), M6 tuée (AC4), M7 tuée (AC10), M8 tuée (AC3), M9 tuée (AC5), M10 tuée (AC4). **M4** (serveur, `credit_notes.rs:399`) tuée par `credit_note_refused_on_draft_invoice` (`credit_notes_repository.rs:240`) ; **écart avec la fiche** : `credit_note_refused_when_already_credited` (:323) **survit** à M4, car le refus de l'avoir déjà présent (l. 446) rattrape la facture annulée : ~~AC6 se fige par :240 et :323 ensemble~~ (corrigé par la revue de code, L-1 : AC6 tient par `:323` seul pour le refus du second avoir ; M4 est tuée par `:240`, et `:323` ne se tue qu'en retirant à la fois les l. 399-404 et 441-448 — **double mutation non jouée**).
- **Gates** : `npm run check` 0 erreur (`check-final.log`) ; Vitest complet 365 fichiers, 6499 tests verts (`front-final.log`) ; `cargo test -p kesh-i18n` vert. Manuel FR : `make user` compile, PDF aplati lu (`manuel-aplati.txt`), PDF non commité. Gate complet Rust et `gate-ci` : à l'orchestrateur (idefix).
- **Manuel** : `keshnote` « Réponse perdue à la création d'un avoir » (`user-manual.tex`, § avoirs), trois avis, « Voir les avoirs », « Relire », blocage, 409, double clic.
- **Grep du symptôme** : `createCreditNote(` un seul site hors tests (`+page.svelte`).
- **E2E et captures** : voir ci-dessous.
- **Capture ajoutée (revue P2, L-3, 2026-12-03)** : `3b-dialogue-rouvert-avis-affiche.png` (`kesh-gate-logs/e75/75-3/captures/`), dialogue « Créer un avoir » rouvert pendant que l'avis « encore validée » reste affiché ; prise par le second test de `credit-note-unknown-outcome.spec.ts`, rejoué sur `kesh_e2e_753` : 2 tests passés (`e2e-rem.log`). La liste de la recette visuelle compte ainsi huit images.
- **Remédiation de la revue P1 (2026-12-03, Sonnet 5.5)** : mutations jouées par Edit, restaurées par Edit, `git diff` vide, fichier touché, test ciblé `invoice-credit-note-unknown-outcome-page.test.ts` (16 tests).

  | # | Mutation | Résultat | Journal |
  |---|---|---|---|
  | M11 | `{#if creditNoteRereading}` de l'avis remplacé par `{#if false}` | **tuée** : « M-1 — pendant la relecture, texte neutre… » (1 rouge, 15 verts) | `mut/M11.log` |
  | M12 | `disabled={creditNoteOutcome === 'blocked'}` devenu `!== 'known'` | **tuée** : « AC3 — relue `validated`… » (1 rouge, 15 verts), qui porte le contrôle L-2 | `mut/M12.log` |
  | M13 | `creditNoteOutcome = 'known'` ajouté à l'ouverture du dialogue | **tuée** : « L-5 — rouvrir le dialogue garde l'avis… » (1 rouge, 15 verts) | `mut/M13.log` |

  `mut/M11-avorte.log` : premier lancement sans mutation (Edit refusé), arrêté par PID, sans valeur de preuve.
- **Gates de la remédiation** : frontend ciblé vert (`rem-front.log`, commit `1ecba2711` : Vitest 3 fichiers, 31 tests ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS) ; `cargo test -p kesh-i18n` 43 passés (`rem-i18n.log`). Rust : aucun fichier `.rs` touché par la story (seuls les catalogues `.ftl`) : clippy et nextest non lancés. Gate complet, `gate-ci` et E2E complet : à l'orchestrateur. E2E ciblé rejoué sur `kesh_e2e_753` au commit `e01eb1926` (le code n’a pas changé depuis `1ecba2711`, seule la fiche) : `credit-note-unknown-outcome.spec.ts`, 2 tests passés (`e2e-rem.log`). E2E complet : à l'orchestrateur.
- **Gate complet sur le serveur d'exécution (2026-12-03), tête `820eafccb`** : gate-ci 7285 passés, 0 échoué ; frontend vert ; E2E 623 passés et 7 échecs, exactement les 7 de la KF-029. Journal : `kesh-gate-logs/idefix/20261203-011009-story_75-3-avoir-reponse-perdue-tout/`. Revue de code close ; statut `done`.

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `36ecc85b5` ; l'issue est présente à l'écran, déjà bornée côté serveur (un second avoir est impossible) ; motif de la 73-1b réemployé sans helper neuf, `isSettlementOutcomeUnknown` et le motif `verify/blocked` du règlement voisin ; coordination 75-2 déclarée (branche absente à la rédaction). Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
- 2026-12-02 — validation P1 (Opus 5.5, complète, contexte frais) : 0 C / 0 H / 2 M / 5 L, tous remédiés dans la fiche (§ *Validation P1*). F1 : la relecture `validated` ne conclut plus à l'absence d'avoir (écriture tardive après un délai dépassé). F2 : le 409 d'état arrive au client en « Transition d'état interdite », non sous le motif détaillé ; D6 ajoutée (ce refus relit la facture), AC10, M7, M8. Statut maintenu `drafted` : passe 2 requise (Sonnet, complète).
- 2026-12-02 — validation P2 (Sonnet 5.5, complète, contexte frais) : 0 C / 0 H / 1 M / 4 L, tous remédiés dans la fiche (§ *Validation P2*). D6 confirmée sans faux positif (deux seules sources d'`IllegalStateTransition`, test sur `code` non `status`). F1 (M) : manuel, règle du 2026-12-01, troisième avis et bouton « Relire » absents du `keshnote`. F2 : « Relire » offert dans l'avis « encore validée ». Tendance : 0/0/2/5 → 0/0/1/4. Statut maintenu `drafted` : passe 3 requise (Opus, complète).
- 2026-12-02 — validation P3 ciblée (Haiku 5.5, une lentille, contexte frais, sur `5953b5aab`) : 0 C / 0 H / 0 M / 0 L. Bouton « Relire » de l'avis « encore validée » absent du code (attendu, story non écrite), geste réutilisé de `invoice-settle-unknown-reread`. Statut passé à `ready-for-dev` (réserve sur la passe ciblée, § *Validation P3*).
- 2026-12-02 — remédiation de la revue de code P1 (0 C / 0 H / 1 M / 5 L), en un lot. **M-1** : pendant `creditNoteRereading`, l'avis dit « Relecture en cours… » (clé `credit-notes-unknown-rereading`, quatre locales et repli) au lieu de « n'a pas pu être relue » ; test avec `getInvoice` en attente (mutation M11) ; le règlement garde son défaut jumeau, **#1835**, non touché. **L-1** : fiche (tableau des tests, M4, Dev Agent Record) : M4 rougit `credit_notes_repository.rs:240`, AC6 tient par `:323` seul, double mutation (l. 399-404 et 441-448) **non jouée**. **L-2** : relue `validated`, « Créer un avoir » est actif (mutation M12). **L-3** : libellé du test `cancelled` ne cite plus M5 à tort. **L-4** : manuel, « une coupure réseau ou une panne du serveur » et « Le serveur refuse un second avoir sur la même facture » ; le manuel dit aussi « Relecture en cours… » et la conservation de l'avis à la réouverture. **L-5** : `'known'` posé à l'envoi effectif, non à l'ouverture ; test (mutation M13). Mutations M11 à M13 : tuées (Dev Agent Record), E2E ciblé 2/2 (`e2e-rem.log`), gate frontend ciblé vert. Passe ciblée de la remédiation à lancer (module : la page seule, plus les catalogues).
