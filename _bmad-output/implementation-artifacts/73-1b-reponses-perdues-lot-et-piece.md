# Story 73-1b : Issue inconnue — lot de paiement figé et document relu par identifiant (#1356, #1404)

Status: drafted

<!-- Fille de `73-1-reponses-perdues.md` (découpée le 2026-12-01 : règle de splitting, six modules ; signal déclaré au Project Lead). Reprend le lot B de la mère. Épic : `planning-artifacts/epic-73-corrections-suite.md`. Clé `sprint-status.yaml` : `73-1b-reponses-perdues-lot-et-piece`. Fiche sœur : `73-1a-reponses-perdues-ecrans.md` (lot A). Les constats, décisions, critères, tests et mutations ci-dessous sont ceux de la mère, à l'identique ; la numérotation des AC, des décisions et des mutations de la mère est conservée (pas de renumérotation) pour que les renvois restent valables. -->

*Fiche mère rédigée le 2026-12-01 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-73-1-reponses-perdues`, branche `story/73-1-reponses-perdues`, partie de `main` à **`cf05d21f1`**. **Tout le code cité est lu à `cf05d21f1`** (la branche porte en plus le seul commit `5f0785eb4`, qui ouvre l'Epic 73 : aucun fichier de code). Epic : `epic-73-corrections-suite.md`, release visée : celle du vendredi 2026-12-04 si prête au point du jeudi soir, sinon la release intermédiaire suivante. **Aucune migration.** Ressources réservées à cette fille : port **3733**, bases **`kesh_733`** et **`kesh_e2e_733`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e733/`.*

## Story

En tant que comptable de Kesh, quand la réponse à un envoi se perd ou qu'un collègue a modifié l'enregistrement entre-temps, je veux que l'écran relise ce qui est enregistré, me le montre et ne remplace ni ne double jamais rien sans que je l'aie vu, pour que mon second clic ne produise ni écrasement muet, ni faux échec, ni second lot.

- Issues : [#1356](https://github.com/guycorbaz/kesh/issues/1356), [#1404](https://github.com/guycorbaz/kesh/issues/1404) (**P2**). **Aucune migration, aucune règle comptable.** Un **ajout** d'API (une route de lecture, #1404) : `c`, sans nouvelle version de l'API.
- Modules de production touchés : **quatre à cinq** (`features/payment-batches` et sa route, `features/imported-supplier-invoices` avec la route `supplier-invoices/new`, du domaine `supplier-invoices`, `kesh-api`, `kesh-i18n`) ; le manuel français ne compte pas. La règle de splitting (plus de cinq) n'est pas dépassée.

## Le motif commun — ce qui existe déjà, et que la story applique

Recherche faite (clé d'idempotence, jeton de version, relecture après issue inconnue, garde contre le double envoi) :

| Brique existante | Où | Rôle | Emploi dans la story |
|---|---|---|---|
| **Comparateur à trois voies** `companyEditConflict` (+ `conflictNotice`, `sameBlockValues`, `adoptionDecision`) et l'avis `CompanyConflictNotice.svelte` | `frontend/src/lib/features/settings/company-conflict.ts` (l. 1-198), `CompanyConflictNotice.svelte` (l. 1-76), **générique en `K extends string`** ; branché en `settings/+page.svelte:142` | Story 34-6 (#953) : après un 409, relire, fusionner les champs non touchés, montrer ce qui a changé, dire « déjà enregistré » | **#984** (comptes bancaires, lot A, `73-1a`) |
| **`isUnknownOutcome` / `isSettlementOutcomeUnknown`** | `frontend/src/lib/shared/utils/unknown-outcome.ts:27-34`, `:60-63` | Reconnaît une réponse perdue (timeout, coupure, 502/504, tout 5xx) | **#1356**, **#1404** |
| **Table d'états d'envoi figeant l'écran après une issue inconnue** (état « J6 », « E6 » : avis, lien de vérification, bouton « J'ai vérifié, … reprendre la saisie ») | `journal-entries/entry-submit-state.ts` (`stateAfterRejection`, l. 130-146) ; `supplier-invoices/supplier-invoice-form.ts:523-640` et `SupplierInvoiceForm.svelte:582-615`, `:1214-1262` | Stories 48-12b (#975, #985) et 53-1a/b : aucun renvoi à l'aveugle | **#1356** (lot de paiement) |
| **Crochet de relecture `onRefusal`** → `RefusalNotice` | `supplier-invoice-form.ts:666-669`, `SupplierInvoiceForm.svelte:161`, `:582-596` ; employé par `supplier-invoices/new/+page.svelte:167-186` | Relit l'enregistrement avant que la table d'états ne décide | **#986** (page d'édition, lot A, `73-1a`) ; **#1404** (le remplacer par une lecture ciblée) |
| **`refreshAfterVersionConflict`** | `bank-accounts/+page.svelte:937-939` | Un 409 relit la liste ; employé par la clôture et la réouverture, **pas** par l'archivage ni la modification | **#984** (lot A, `73-1a`) |
| Refus serveur d'une facture déjà dans un lot `generated` (`ALREADY_IN_GENERATED_BATCH`) | `kesh-db/src/repositories/payment_batches.rs:444-455` (sous `FOR UPDATE`, l. 422) | Dernier filet contre un second lot sur les mêmes factures | **#1356** (le test le fige ; il ne se modifie pas) |

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), **hors de cette story** (déclaré, non traité). La story n'invente donc **aucun mécanisme neuf** : elle branche les écrans de ce lot sur les briques ci-dessus et ajoute **une seule** route de lecture (#1404).

## Constats relus au code (`cf05d21f1`)

Chaque issue a été vérifiée **avant** d'être retenue : aucune n'est déjà corrigée (`gh issue view N --state`, tous quatre `OPEN` ; `git log` de chaque fichier cité : aucun commit postérieur aux releases d'où viennent les constats). **Deux issues décrivent un code qui a bougé** : la lecture suivante fait foi, non le texte des issues.

### #1356 — lot de paiement : **partiellement corrigée côté serveur, encore présente à l'écran**

- `routes/(app)/payment-batches/+page.svelte:106-133` (`submit`) : `saving = true` (l. 117) ; `createPaymentBatch` (l. 119) ; `catch` : `if (isApiError(err)) formError = err.message` (l. 128-129) — **aucune distinction d'une issue inconnue**, aucune relecture du lot, aucun avertissement ; la fonction ne commence par aucun `if (saving) return` : le bouton est `disabled={saving}` (l. 214) mais le formulaire se soumet aussi par Entrée (`onsubmit`, l. 159-162) tant qu'un rendu n'a pas désactivé le bouton.
- **Le « second lot sur les mêmes factures » est déjà refusé par le serveur** : `payment_batches.rs:422` verrouille la facture (`FOR UPDATE`), `:444-455` refuse `ALREADY_IN_GENERATED_BATCH` pour une facture déjà dans un lot `generated`, et le handler (`routes/payment_batches.rs:195-240`) rend 200 avec `failed[]` (§ Pattern batch). Le test existe (`kesh-db/tests/payment_batches_repository.rs`). **Reste à l'écran** : après une réponse perdue, l'utilisateur ne sait pas si le lot existe ; son second clic montre « Factures non incluses : déjà dans un lot » sans lien vers le lot qu'il n'a jamais vu, et rien ne l'invite à vérifier. Le risque « payer deux fois » vient de ce que l'utilisateur **recompose** un lot de factures **différentes** par prudence, ou en crée un autre après annulation du premier sans vérifier — d'où l'avis d'issue inconnue.
- Étiquette de l'issue (« un second lot est créé ») à **nuancer** dans le compte rendu de la story : la création du second lot sur les mêmes factures n'est pas atteignable ; le défaut qui reste est l'absence de relecture et de garde synchrone.

### #1404 — relecture d'un document après une issue inconnue : **encore présente**

- `routes/(app)/supplier-invoices/new/+page.svelte:167-186` (`relireApresRefus`) : `listImported('to_complete', { retry: false })` (l. 172), puis, si le document n'y est plus, `listImported('completed', { retry: false })` (l. 174) — **toute** la liste des documents complétés, filtrée côté client (`find`, l. 175). Le coût croît avec l'historique. **Même symptôme au montage** : `new/+page.svelte:118` lit `listImported('to_complete')` entière pour retrouver un seul document (`find`, l. 127) — à traiter dans la même story (grep du symptôme).
- Le serveur n'offre que la liste (`lib.rs:818-821`, `list_imported` ; `services/pieces.rs:153-170`, `lister_tout`) : **aucune route de lecture par identifiant**. Le dépôt la porte déjà : `kesh-db/src/repositories/imported_supplier_invoices.rs:120-132` (`find_by_id_scoped`, scopée société).
- Autres sites de `listImported` (conservés, ils veulent la liste) : `supplier-invoices/import/+page.svelte`, `AttachDocumentPicker.svelte`.

## Décisions

- **D4 (#1356) — garde synchrone, issue inconnue, relecture de la liste.** `submit` commence par `if (saving) return` (la garde se lit avant tout `await`) ; sur `isSettlementOutcomeUnknown(err)` l'écran **se fige** (sélection et bouton inactifs), **relit la liste des lots** (`reload()`, qui montre le lot s'il existe), affiche un avis « Le lot a peut-être été créé : vérifiez dans la liste ci-dessous avant de recommencer » et un bouton « J'ai vérifié, il n'existe pas — reprendre la saisie » (même forme que E6/J6, mêmes `data-testid` suffixés `payment-batch-…`). Tout autre refus (4xx lisible) reste l'erreur ordinaire. Le serveur n'est **pas** modifié (le test d'`ALREADY_IN_GENERATED_BATCH` est figé, non remplacé). La table d'états est locale à l'écran (trois états : saisie, figé, enregistré) : **pas** d'extraction dans un module partagé.
- **D5 (#1404) — une lecture par identifiant.** Nouvelle route `GET /api/v1/imported-supplier-invoices/{id}` (**Comptable+**, montée avec la liste dans `comptable_routes`, **sans corps ni écriture**), rendant **la même forme** qu'un élément de la liste ; `404 IMPORTED_INVOICE_NOT_FOUND` pour un identifiant inconnu **ou d'une autre société** (anti-IDOR, comme `discard`). Elle passe par `services::pieces` (nouvelle fonction `lire`, `EXIGENCE_LISTER`, société d'abord puis lecture par `find_by_id_scoped`), non par un accès direct au dépôt, comme la liste (32-9b) ; **aucun outil MCP** n'est ajouté (la route est pour l'écran). Côté frontend, `getImported(id)` remplace les **deux** lectures de liste de `new/+page.svelte` : `relireApresRefus` (`to_complete` → `pending` ; `completed` avec `supplierInvoiceId` numérique → `completed` ; `404` ou `discarded` → `gone` ; `completed` sans facture → `unknown`) et le montage (document trouvé en `to_complete` sinon `documentGone`). `docs/api-external.md` documente la route (ajout : `c`, **sans nouvelle version de l'API**).
- **D6 — rien au serveur pour #1356.** Il se règle à l'écran avec les briques existantes ; seul #1404 ajoute une route.
- **D7 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration), #1354, #1355, #1357 à #1361, #1365 à #1373 (autres sites du même symptôme, issues propres : la 48-12 les a inventoriés). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.

## Critères d'acceptation

**Lot B — issue inconnue**

6. **AC6 (#1356).** Deux soumissions du formulaire dans le même tour d'événements n'envoient **qu'une** requête (`createPaymentBatch` appelé une fois).
7. **AC7 (#1356).** Après une issue inconnue, l'écran se fige, relit la liste des lots, avertit et n'envoie plus rien avant « J'ai vérifié… ». Un refus 4xx lisible reste une erreur ordinaire, formulaire modifiable.
8. **AC8 (#1356).** Le serveur refuse toujours `ALREADY_IN_GENERATED_BATCH` (test figé, non modifié) et rend 200 avec `failed[]`.
9. **AC9 (#1404).** `GET /imported-supplier-invoices/{id}` rend le document de la société, `404 IMPORTED_INVOICE_NOT_FOUND` sinon (autre société comprise), `403` pour un rôle inférieur à Comptable, `401` sans session.
10. **AC10 (#1404).** Ni `relireApresRefus` ni le montage de `new/+page.svelte` n'appellent plus `listImported` ; un document `completed` se relit en **une** requête, quel que soit l'historique.

**Commun**

11. **AC11.** Les textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, compteur `sitesTotal` recompté).
12. **AC12.** Recette visuelle jointe (§ ci-dessous). **AC13.** Manuel français et notes de version à jour (§ ci-dessous).

## Tests — un test rouge par issue, puis les mutations

Les tests s'écrivent **avant** le correctif et **rougissent sur `cf05d21f1`** (journal de chaque rouge dans `e733/`).

| Test | Issue | Rouge parce que… |
|---|---|---|
| `payment-batches-page.test.ts` (existant, étendu) — « deux `submit` synchrones : un seul appel » ; « issue inconnue : figé, liste relue, avis, aucun renvoi avant la reprise » ; « 400 : erreur ordinaire, formulaire modifiable » | #1356 | aucun garde, aucun état figé (`+page.svelte:106-133`) |
| `payment_batches_repository.rs` (existant) — vérifier qu'un test pose `ALREADY_IN_GENERATED_BATCH` à deux requêtes **successives** et à deux requêtes **simultanées** ; sinon l'ajouter | #1356 | vert dès le départ, **non rouge** : il **fige** le filet (la mutation M7 le fait rougir) |
| `imported_supplier_invoice_get_e2e.rs` (nouveau, kesh-api) — 200 sur un document `completed` de la société ; 404 autre société ; 404 inconnu ; 403 Consultation ; 401 | #1404 | la route n'existe pas (404 partout, 405 selon le routeur) |
| `new-page.test.ts` (existant, étendu) — « relecture après issue inconnue : un seul appel `getImported`, `listImported` jamais appelé » ; « montage avec `documentId` : idem » | #1404 | `relireApresRefus` et le montage lisent la liste (l. 118, 172, 174) |
| `imported-supplier-invoices.api.test.ts` — `getImported` : URL, 404 propagé | #1404 | la fonction n'existe pas |

**Mutations** (chacune doit être **tuée** ; journal `e733/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M7 | serveur : retire le refus `ALREADY_IN_GENERATED_BATCH` (`payment_batches.rs:444-455`) | AC8 |
| M8 | `submit` : retire `if (saving) return` | AC6 |
| M9 | D4 : une issue inconnue ne fige pas (retour à `formError`) | AC7 |
| M10 | D5 : la route lit sans filtre de société | AC9 (404 autre société) |
| M11 | D5 : `relireApresRefus` retombe sur `listImported('completed')` | AC10 |
| M12 | D5 : la route `discarded` se lit `to_complete` | AC10 (document écarté → `gone`) |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** (`listImported\(`, `if (saving)`) sur tout le dépôt, **jetons** compris, avant la passe de revue.

## Tâches et modules

Cinq modules au plus.

**Lot B** (modules : `features/payment-batches` + route, `features/imported-supplier-invoices` + route `supplier-invoices/new`, `kesh-api`, `kesh-i18n`)
5. Tests rouges AC6-AC10 (Vitest et `cargo nextest`).
6. `payment-batches/+page.svelte` : garde, états, relecture ; `payment-batch-helpers.ts` : pur, si l'état s'y range.
7. `kesh-api` : `services/pieces.rs` (`lire`), `routes/imported_supplier_invoices.rs` (handler), `lib.rs` (route), garde de routes `v1` si elle existe (`grep -rn "imported-supplier-invoices/{id}/discard" crates docs` : chaque site qui énumère les routes), `services/mod.rs` (tableau du rollout), `docs/api-external.md`.
8. `imported-supplier-invoices.api.ts` : `getImported` ; `new/+page.svelte` : les deux sites.
9. i18n ×4 (clés `payment-batches-unknown-outcome-…`).

**Communes** : manuel français, notes de version, `README.md` (Feuille de route : rien à changer tant que l'Epic 73 n'est pas clos — à vérifier), captures. Règle P6 (migrations) : sans objet, **aucune migration**.

## Recette visuelle (AC12)

Contrôles visibles touchés : avis figé et bouton de reprise de la page « Paiements fournisseurs ». Captures, thème clair, base de démonstration **jetable** `kesh_e2e_733` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e733/captures/` : (7) lot, avis figé après issue inconnue ; (8) lot, après « J'ai vérifié… ». (La numérotation 7 et 8 est celle de la mère ; les captures 1 à 6, sur les comptes bancaires et le brouillon, relèvent de `73-1a`.) Les issues inconnues se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit ces écrans ; il se met à jour **dans la même story** (les PDF ne se commitent pas : `.tex` seul). Site relu : `\subsection{Paiements par fichier pain.001}` (`:2855-2883`) — l'avis d'issue inconnue et la vérification dans la liste des lots. (Les sites `\subsection{Le brouillon~: modifier, valider, supprimer}` et `\section{Comptes bancaires}` de la mère relèvent de `73-1a`.) **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Paiements fournisseurs : après une réponse perdue, l'écran avertit et invite à vérifier la liste des lots avant de recommencer, et un double envoi du formulaire ne part plus deux fois (#1356). Complétion d'un document importé : la relecture après une réponse perdue lit le seul document concerné (#1404). » *Ajouté (API)* — « `GET /api/v1/imported-supplier-invoices/{id}` — lecture d'un document par identifiant (Comptable). Ajout sans effet sur les clients existants. » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3733** ; bases : **`kesh_733`** (gate), **`kesh_e2e_733`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e733/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 4).
- Gates : **ciblé** entre les passes (`cargo nextest run -E 'binary(imported_supplier_invoice_get_e2e)'` et `binary(payment_batches_repository)` ; Vitest des fichiers touchés), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : un seul parcours Playwright au plus (issue inconnue simulée par `route`), le reste en Vitest ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée).

## Change Log

- 2026-12-01 — fiche rédigée (Sonnet 5.5) dans la mère `73-1-reponses-perdues.md`, `drafted`. Constats relus à `cf05d21f1` ; motif retenu : la table d'états d'issue inconnue de la 48-12b, sans mécanisme neuf, et une seule route de lecture.
- 2026-12-01 — fille de la 73-1, `drafted` : lot B de la mère (#1356, #1404), quatre à cinq modules ; texte repris à l'identique de la mère, hors les parties du lot A. Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
