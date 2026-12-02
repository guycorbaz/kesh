# Story 75-3 : Avoir — une réponse perdue ne se rejoue pas à l'aveugle (#1357)

Status: drafted

<!-- Fiche rédigée le 2026-12-02 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-75-3`, branche `story/75-3-avoir-reponse-perdue`, partie de `epic/75-corrections-jeudi` à **`36ecc85b5`** (elle-même partie de `main` à `34e48cb25`). **Tout le code cité est lu à `36ecc85b5`.** Epic : `planning-artifacts/epic-75-corrections-jeudi.md`. Clé `sprint-status.yaml` : `75-3-avoir-reponse-perdue`. Coupure : jeudi 2026-12-03 au soir, release du vendredi 2026-12-04. **Aucune migration.** -->

## Story

En tant que comptable de Kesh, quand la réponse à « Créer un avoir » se perd, je veux que l'écran relise la facture, me dise si l'avoir a été créé et ne me laisse pas rejouer le geste à l'aveugle, pour que mon second clic ne produise ni double envoi, ni refus incompréhensible.

- Issue : [#1357](https://github.com/guycorbaz/kesh/issues/1357) (**P2**). **Aucune migration, aucune règle comptable, aucun changement d'API.**
- Modules de production touchés : **deux** (la fiche facture `routes/(app)/invoices/[id]` du frontend, et `kesh-i18n`). Le manuel français ne compte pas. Cinq au plus : respecté.

## Vérification préalable : l'issue est-elle déjà corrigée ?

**Non, encore présente à l'écran ; déjà bornée côté serveur** (lu à `36ecc85b5`).

- `gh issue view 1357 --json state` : `OPEN` ; l'issue ne porte aucun commentaire. `git log --oneline -- 'frontend/src/routes/(app)/invoices/[id]/+page.svelte' crates/kesh-db/src/repositories/credit_notes.rs` : aucun commit postérieur au constat du 2026-11-19 qui touche ce geste (le dernier, `34e48cb25`, ajoute des liens de compte). Recherche `gh issue list --state all --search "avoir réponse perdue"` et `git log --grep 1357` : aucune PR ni issue qui le couvre (à rejouer à l'étape 0 du développement).
- **Le « second avoir » n'est pas atteignable.** `crates/kesh-db/src/repositories/credit_notes.rs:366-` (`create_credit_note`) verrouille la facture (`FOR UPDATE`, l. 386-392), refuse un statut autre que `validated` (l. 399-404, `IllegalStateTransition`), refuse un avoir déjà présent (l. 440-446, avec `UNIQUE(invoice_id)` en base), et passe la facture à `cancelled` dans la même transaction (l. 843-844). Le test `credit_notes_repository.rs:323` (`credit_note_refused_when_already_credited`) fige ce refus. L'étiquette de l'issue (« crée un second avoir ») est donc à **nuancer** au compte rendu de la story : un second avoir ne se crée pas.
- **Ce qui reste, et que la story corrige** : `routes/(app)/invoices/[id]/+page.svelte:115-132` (`confirmCreateCreditNote`) — aucun `if (creditNoteSubmitting) return` avant l'`await` (le bouton est seulement `disabled`, l. 1969) ; le `catch` (l. 125-128) ne distingue **aucune issue inconnue** : après une réponse perdue, l'avoir existe et la facture est `cancelled`, mais l'écran garde le dialogue ouvert et, au second clic, affiche le refus brut du serveur (« un avoir ne peut viser qu'une facture validée (statut actuel : 'cancelled') ») sans dire que l'avoir **a été créé**, sans relire la facture, sans lien vers lui. Le comptable peut conclure à un échec et recommencer par un autre chemin (dévalidation, nouvelle facture).

## Le motif commun — ce que la story réemploie, sans rien dupliquer

Le motif est celui de 73-1b (`origin/epic/73-corrections-suite`, fiche `73-1b-reponses-perdues-lot-et-piece.md`) : garde synchrone, avis « issue inconnue », relecture, `isSettlementOutcomeUnknown`, `catch` borné. **Rien de ce code n'est dans la base de cette branche** (l'Epic 73 n'est pas dans `main`) ; on réemploie ce qui y est **déjà** :

| Brique | Où (`36ecc85b5`) | Emploi |
|---|---|---|
| `isSettlementOutcomeUnknown(err)` | `frontend/src/lib/shared/utils/unknown-outcome.ts:60-63` (vrai pour un timeout, une coupure, 502/504, tout 5xx et toute erreur qui n'est pas une `ApiError`) | **Réemployé tel quel**, déjà importé par la page (`+page.svelte:34`). Aucun nouveau prédicat. |
| Motif « verify / blocked » du règlement | `+page.svelte:535-577` (`settleOutcome`, `rereadAfterSettle`) et avis `:1264-1286` (`data-testid="settle-unknown-outcome"`) ; clé « Relire » `invoice-settle-unknown-reread` | **Calqué** : même état à trois valeurs, même forme d'avis, **même clé « Relire »** (réemployée, non recréée). La relecture de l'avoir est plus courte (la facture seule : pas de règlements). |
| `getInvoice(id)` | déjà importé par la page | la relecture : la facture `cancelled` prouve l'avoir (UNIQUE + transition dans une transaction). |
| Bouton « Voir les avoirs » (`goto('/credit-notes')`) et clé `credit-notes-view-list` | `+page.svelte:1255-1258`, déjà dans la branche `cancelled` | le lien de vérification : **réemployé**, rien à créer. |

**Coordination avec la 75-2 (facture client, #1354).** Au moment de la rédaction (`git fetch`, 2026-12-02), `origin/story/75-2-facture-reponse-perdue` **n'existe pas encore** : il n'y a donc **aucun helper commun** à citer, et **cette story n'en crée aucun** (aucun fichier neuf hors tests : la logique tient dans deux fonctions locales de la page, calquées sur le règlement voisin). Les deux stories touchent des pages différentes (75-2 : formulaire de facture ; 75-3 : fiche `invoices/[id]`) : pas de conflit de fichier attendu, hors les catalogues i18n (« chaque epic dans son bloc ; un conflit se garde des deux côtés »). **À l'étape 0 du développement** : `git fetch origin` puis `git log origin/story/75-2-facture-reponse-perdue` ; **si la 75-2 a livré un helper partagé** (état d'envoi, avis), **l'importer** au lieu de la logique locale, le citer au Change Log, et ne pas en écrire un second. Les clés i18n propres à l'avoir (`credit-notes-…`) restent à cette story.

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), hors de cette story.

## Décisions

- **D1 — garde synchrone.** `confirmCreateCreditNote` commence par `if (creditNoteSubmitting) return` (lu avant tout `await`). Le bouton reste `disabled` pendant l'envoi.
- **D2 — issue inconnue.** Un `catch` borné : `isSettlementOutcomeUnknown(err)` → le dialogue se **ferme**, l'état `creditNoteOutcome` passe à `'blocked'` (le geste est fermé tant que la facture n'est pas relue), `getInvoice(id)` relit ; relue, l'état passe à `'verify'`. Un échec de relecture laisse `'blocked'` : « Relire » est le seul geste offert, « Créer un avoir » est `disabled`. Tout autre refus (4xx lisible) reste l'erreur ordinaire dans le dialogue, inchangé.
- **D3 — l'avis dit ce que la relecture a vu.** Facture relue `cancelled` : « L'issue n'a pas été confirmée, mais la facture est annulée : l'avoir a été créé. Vérifiez-le dans la liste des avoirs. » (avec « Voir les avoirs », déjà présent). Facture relue encore `validated` : « Aucun avoir n'a été enregistré ; vous pouvez recommencer. » (l'état revient à `'known'` au prochain clic : le serveur refuse un double, aucune garde de plus n'est nécessaire). **Prémisse vérifiée à la rédaction** (`grep -n "status = 'cancelled'" crates/kesh-db/src` : seul `credit_notes.rs:843` annule une facture ; `invoices.rs:4115` est un test) ; le développeur la rejoue à l'étape 0 ; si elle cessait d'être vraie, l'avis ne conclurait pas « avoir créé » et dirait seulement « la facture est annulée : vérifiez la liste ».
- **D4 — le serveur n'est pas modifié** (le refus de la facture non validée et de l'avoir déjà présent est le dernier filet ; son test est figé, non remplacé). L'écran ne rejoue pas la règle métier.
- **D5 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration) ; #1354 (75-2) ; #1366 (75-4) ; tout autre site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici. Le message brut d'un refus 409 « statut actuel : 'cancelled' » reste tel quel pour un refus **certain** (ce n'est plus l'issue inconnue) : éventuelle clarté de ce libellé = issue à part si la recette la juge utile.

## Critères d'acceptation

1. **AC1 (D1).** Deux clics synchrones sur « Créer un avoir » (dialogue de confirmation) n'envoient **qu'une** requête : `createCreditNote` appelé une fois.
2. **AC2 (D2).** Après une issue inconnue (coupure, timeout, 502/504, 5xx, erreur non-API), le dialogue se ferme, la facture est relue (`getInvoice` appelé), et « Créer un avoir » ne renvoie rien avant la fin de la relecture.
3. **AC3 (D3).** Facture relue `cancelled` : l'avis dit que l'avoir a été créé et « Voir les avoirs » est offert ; facture relue `validated` : l'avis dit qu'aucun avoir n'a été enregistré.
4. **AC4 (D2).** Relecture en échec : état bloquant, avis dédié, bouton « Relire » seul, « Créer un avoir » inactif ; « Relire » réussi débloque comme en AC3.
5. **AC5.** Un refus 4xx lisible (ex. `CREDIT_NOTE_INVOICE_SETTLED`, 409) reste l'erreur ordinaire **dans le dialogue**, sans avis d'issue inconnue ; test existant `invoice-settlements-page.test.ts:230-247` inchangé et vert.
6. **AC6 (D4).** Le serveur refuse toujours un second avoir (`credit_notes_repository.rs:323` vert, **non modifié**).
7. **AC7.** Les textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, `sitesTotal` recompté).
8. **AC8.** Recette visuelle jointe ; **AC9.** manuel français et notes de version à jour.

## Tests — un test rouge d'abord, puis les mutations

Les tests s'écrivent **avant** le correctif et **rougissent sur `36ecc85b5`** (journal de chaque rouge dans `e753/`).

| Test | Rouge parce que… |
|---|---|
| **Test rouge principal** — `frontend/src/routes/(app)/invoices/[id]/invoice-credit-note-unknown-outcome-page.test.ts` (nouveau ; gabarit : `invoice-settlements-page.test.ts`, mêmes simulacres de `createCreditNote` et `getInvoice`) : « issue inconnue : `createCreditNote` rejeté en `NETWORK_ERROR` → dialogue fermé, `getInvoice` rappelé, avis `credit-note-unknown-outcome` » | `+page.svelte:125-128` ne relit rien et garde le dialogue ouvert avec « Échec de la création de l'avoir » |
| même fichier — « deux clics synchrones : un seul appel » (AC1) | aucune garde avant l'`await` (l. 116-118) |
| même fichier — « relue `cancelled` : avis « avoir créé » + « Voir les avoirs » ; relue `validated` : avis « aucun avoir » » (AC3) | pas d'avis |
| même fichier — « relecture en échec : bloqué, bouton Relire seul, bouton Créer inactif ; Relire réussi débloque » (AC4) | pas d'état bloquant |
| même fichier — « 409 `CREDIT_NOTE_INVOICE_SETTLED` : erreur dans le dialogue, pas d'avis d'issue inconnue » (AC5) | **vert dès le départ** : il fige la non-régression (la mutation M3 le fait rougir) |
| `crates/kesh-db/tests/credit_notes_repository.rs:323` (existant) | **vert dès le départ**, non modifié : fige le filet serveur (AC6, mutation M4) |
| E2E `frontend/tests/e2e/credit-note-unknown-outcome.spec.ts` (nouveau, **un seul parcours**, gabarit `invoices-settle-unknown-outcome.spec.ts` : `route.fetch()` envoie, `route.abort()` jette la réponse) : l'avoir est réellement écrit, l'écran avertit, relit, montre la facture annulée et « Voir les avoirs » mène à l'avoir | pas d'avis (le test d'unité ne prouve pas la coupure réelle) |

**Mutations** (chacune doit être **tuée** ; journal `e753/mut/` ; fichier **touché après restauration**, binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | retire `if (creditNoteSubmitting) return` | AC1 |
| M2 | une issue inconnue retombe sur `creditNoteError` (retour à l'ancien `catch`) | AC2 |
| M3 | un 409 lisible traité en issue inconnue (`isSettlementOutcomeUnknown` remplacé par `true`) | AC5 |
| M4 | serveur : retire le refus de la facture non `validated` (`credit_notes.rs:399-404`) | AC6 (`credit_notes_repository.rs:323`) |
| M5 | l'avis ignore la facture relue (toujours « avoir créé ») | AC3 |
| M6 | la relecture en échec débloque quand même le bouton | AC4 |

À la clôture : **grep du symptôme** sur tout le dépôt (`createCreditNote\(`, `creditNoteSubmitting`) — un seul site d'appel hors tests (`+page.svelte:121`), jeton compris — puis la passe de revue.

## Tâches et modules

Deux modules.

1. Étape 0 : `git fetch`, regarder la 75-2 (helper partagé ? l'importer) ; rejouer la recherche d'issues couvrantes.
2. Tests rouges (Vitest) AC1-AC5, puis le spec E2E.
3. `routes/(app)/invoices/[id]/+page.svelte` : garde (D1), état `creditNoteOutcome` et `rereadAfterCreditNote` (D2), avis (D3), `disabled` du bouton « Créer un avoir » (l. 1200-1206) tant que l'état est bloquant.
4. i18n ×4 (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc `credit-notes-`) : `credit-notes-unknown-outcome-created`, `credit-notes-unknown-outcome-none`, `credit-notes-unknown-reread-failed` ; « Relire » : clé existante `invoice-settle-unknown-reread`. `sitesTotal` de `i18n-keys.test.ts` recompté.
5. Manuel, notes de version, captures.

Règle P6 (migrations) : sans objet. `README.md` (Feuille de route) : rien à changer (corrections de l'Epic 75, à vérifier au commit de clôture).

## Recette visuelle (AC8)

Contrôles visibles touchés : l'avis d'issue inconnue de la fiche facture et le bouton « Créer un avoir » inactif. Captures, thème clair, base de démonstration **jetable** `kesh_e2e_753` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e753/captures/` : (1) fiche facture validée, dialogue de confirmation ouvert ; (2) après coupure, avis « avoir créé » et « Voir les avoirs » (facture annulée) ; (3) avis « aucun avoir enregistré » (facture restée validée, coupure avant l'écriture, simulée par interception sans `route.fetch()`) ; (4) relecture en échec : avis, « Relire », « Créer un avoir » inactif. Chaque prise vérifie d'abord l'état (texte de l'avis lu). Les issues inconnues se provoquent par interception Playwright (`route`), jamais sur une base de production.

## Le manuel (`docs/manual/fr/user-manual.tex`)

Règle « toute règle visible s'écrit au manuel » : l'avis et le blocage sont visibles. Site : `\subsection{Avoirs et notes de crédit}` (`:2211`, `\label{sec:avoirs}`), après les deux `keshwarning` des refus (l. 2224-2240) : un `keshnote` « Réponse perdue à la création d'un avoir » — si la connexion tombe pendant la création, Kesh relit la facture et le dit : facture annulée = avoir créé (liste des avoirs) ; facture encore validée = rien d'enregistré, on peut recommencer ; tant que la relecture échoue, « Créer un avoir » est inactif, « Relire » est le seul geste. Les PDF ne se commitent pas : `.tex` seul. **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Fiche d'une facture : si la réponse à « Créer un avoir » se perd, l'écran relit la facture et dit si l'avoir a été créé, au lieu de laisser rejouer le geste ; un double clic ne part plus deux fois (#1357). » **Aucune migration, aucune rupture d'API.** (Un second avoir n'a jamais pu être créé : le serveur le refusait ; le défaut était l'absence d'avertissement.)

## Ressources réservées

- Port du backend de test : **3753** ; bases : **`kesh_753`** (gate), **`kesh_e2e_753`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e753/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md`).
- Gates : **ciblé** entre les passes (Vitest du fichier touché ; `cargo nextest run -E 'binary(credit_notes_repository)'` seulement pour M4), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée), `KESH_TEST_MODE=true` des deux côtés.

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `36ecc85b5` ; l'issue est présente à l'écran, déjà bornée côté serveur (un second avoir est impossible) ; motif de la 73-1b réemployé sans helper neuf, `isSettlementOutcomeUnknown` et le motif `verify/blocked` du règlement voisin ; coordination 75-2 déclarée (branche absente à la rédaction). Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
