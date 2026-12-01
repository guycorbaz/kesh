# Story 73-1b : Issue inconnue — lot de paiement figé et document relu par identifiant (#1356, #1404)

Status: drafted

<!-- Fille de `73-1-reponses-perdues.md` (découpée le 2026-12-01 : règle de splitting, six modules ; signal déclaré au Project Lead). Reprend le lot B de la mère. Épic : `planning-artifacts/epic-73-corrections-suite.md`. Clé `sprint-status.yaml` : `73-1b-reponses-perdues-lot-et-piece`. Fiche sœur : `73-1a-reponses-perdues-ecrans.md` (lot A). Les constats, décisions, critères, tests et mutations ci-dessous sont ceux de la mère, à l'identique ; la numérotation des AC, des décisions et des mutations de la mère est conservée (pas de renumérotation) pour que les renvois restent valables. -->

*Fiche mère rédigée le 2026-12-01 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-73-1-reponses-perdues`, branche `story/73-1-reponses-perdues`, partie de `main` à **`cf05d21f1`**. **Tout le code cité est lu à `cf05d21f1`** (la branche porte en plus le seul commit `5f0785eb4`, qui ouvre l'Epic 73 : aucun fichier de code). Epic : `epic-73-corrections-suite.md`, release visée : celle du vendredi 2026-12-04 si prête au point du jeudi soir, sinon la release intermédiaire suivante. **Aucune migration.** Ressources réservées à cette fille : port **3733**, bases **`kesh_733`** et **`kesh_e2e_733`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e733/`.*

## Story

En tant que comptable de Kesh, quand la réponse à un envoi se perd ou qu'un collègue a modifié l'enregistrement entre-temps, je veux que l'écran relise ce qui est enregistré, me le montre et ne remplace ni ne double jamais rien sans que je l'aie vu, pour que mon second clic ne produise ni écrasement muet, ni faux échec, ni second lot.

- Issues : [#1356](https://github.com/guycorbaz/kesh/issues/1356) (**P2**, `bug`), [#1404](https://github.com/guycorbaz/kesh/issues/1404) (**P3**, `technical-debt` ; relu sur GitHub à la validation P1). **Aucune migration, aucune règle comptable.** Un **ajout** d'API (une route de lecture, #1404) : `c`, sans nouvelle version de l'API.
- Modules de production touchés : **cinq exactement** (validation P1) — `features/payment-batches` (la route `routes/(app)/payment-batches/+page.svelte`, et `payment-batch-helpers.ts` si l'état s'y range), `features/imported-supplier-invoices` (`imported-supplier-invoices.api.ts`), `supplier-invoices` (la route `routes/(app)/supplier-invoices/new/+page.svelte`, **sans** toucher `features/supplier-invoices/`, réservé à la `73-1a`), `kesh-api`, `kesh-i18n` ; le manuel, `docs/api-external.md` et les tests ne comptent pas. ⛔ **`frontend/src/lib/shared/` ne se touche pas** (pas même le doc-comment d'`unknown-outcome.ts`, qui énumère ses emplois) : ce serait un sixième module et la règle de splitting serait dépassée. `kesh-db` ne change pas (la mutation M7 y est temporaire).

## Le motif commun — ce qui existe déjà, et que la story applique

Recherche faite (clé d'idempotence, jeton de version, relecture après issue inconnue, garde contre le double envoi) :

| Brique existante | Où | Rôle | Emploi dans la story |
|---|---|---|---|
| **Comparateur à trois voies** `companyEditConflict` (+ `conflictNotice`, `sameBlockValues`, `adoptionDecision`) et l'avis `CompanyConflictNotice.svelte` | `frontend/src/lib/features/settings/company-conflict.ts` (l. 1-198), `CompanyConflictNotice.svelte` (l. 1-76), **générique en `K extends string`** ; branché en `settings/+page.svelte:142` | Story 34-6 (#953) : après un 409, relire, fusionner les champs non touchés, montrer ce qui a changé, dire « déjà enregistré » | **#984** (comptes bancaires, lot A, `73-1a`) |
| **`isUnknownOutcome` / `isSettlementOutcomeUnknown`** | `frontend/src/lib/shared/utils/unknown-outcome.ts:29-37`, `:70-73` (lignes relues à la validation P1) | Reconnaît une réponse perdue (timeout, coupure, 502/504, tout 5xx) | **#1356**, **#1404** |
| **Table d'états d'envoi figeant l'écran après une issue inconnue** (état « J6 », « E6 » : avis, lien de vérification, bouton « J'ai vérifié, … reprendre la saisie ») | `journal-entries/entry-submit-state.ts` (`stateAfterRejection`, l. 126-139) ; `supplier-invoices/supplier-invoice-form.ts:523-640` et `SupplierInvoiceForm.svelte:582-615`, `:1214-1262` | Stories 48-12b (#975, #985) et 53-1a/b : aucun renvoi à l'aveugle | **#1356** (lot de paiement) |
| **Crochet de relecture `onRefusal`** → `RefusalNotice` | `supplier-invoice-form.ts:666-669`, `SupplierInvoiceForm.svelte:161`, `:582-596` ; employé par `supplier-invoices/new/+page.svelte:167-186` | Relit l'enregistrement avant que la table d'états ne décide | **#986** (page d'édition, lot A, `73-1a`) ; **#1404** (le remplacer par une lecture ciblée) |
| **`refreshAfterVersionConflict`** | `bank-accounts/+page.svelte:937-939` | Un 409 relit la liste ; employé par la clôture et la réouverture, **pas** par l'archivage ni la modification | **#984** (lot A, `73-1a`) |
| Refus serveur d'une facture déjà dans un lot `generated` (`ALREADY_IN_GENERATED_BATCH`) | `kesh-db/src/repositories/payment_batches.rs:444-455` (sous `FOR UPDATE`, l. 422) | Dernier filet contre un second lot sur les mêmes factures | **#1356** (le test le fige ; il ne se modifie pas) |

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), **hors de cette story** (déclaré, non traité). La story n'invente donc **aucun mécanisme neuf** : elle branche les écrans de ce lot sur les briques ci-dessus et ajoute **une seule** route de lecture (#1404).

## Constats relus au code (`cf05d21f1`)

Chaque issue a été vérifiée **avant** d'être retenue : aucune n'est déjà corrigée (`gh issue view N --state`, tous quatre `OPEN` ; `git log` de chaque fichier cité : aucun commit postérieur aux releases d'où viennent les constats). **Deux issues décrivent un code qui a bougé** : la lecture suivante fait foi, non le texte des issues.

### #1356 — lot de paiement : **partiellement corrigée côté serveur, encore présente à l'écran**

- `routes/(app)/payment-batches/+page.svelte:106-133` (`submit`) : `saving = true` (l. 117) ; `createPaymentBatch` (l. 119) ; `catch` : `if (isApiError(err)) formError = err.message` (l. 128-129) — **aucune distinction d'une issue inconnue**, aucune relecture du lot, aucun avertissement ; la fonction ne commence par aucun `if (saving) return` : le bouton est `disabled={saving}` (l. 214) mais le formulaire se soumet aussi par Entrée (`onsubmit`, l. 159-162) tant qu'un rendu n'a pas désactivé le bouton.
- **Le « second lot sur les mêmes factures » est déjà refusé par le serveur** : `payment_batches.rs:422` verrouille la facture (`FOR UPDATE`), `:444-455` refuse `ALREADY_IN_GENERATED_BATCH` pour une facture déjà dans un lot `generated`, et le handler (`routes/payment_batches.rs:195-240`) rend 200 avec `failed[]` (§ Pattern batch). Les tests existent, **tous deux** (relu à la validation P1) : `kesh-db/tests/payment_batches_repository.rs::invoice_cannot_be_in_two_generated_batches` (l. 330, deux requêtes **successives**) et `::two_concurrent_batches_never_take_the_same_invoice` (l. 1122, deux requêtes **simultanées**, qui tue déjà la mutation M-a7 de sa story). Le handler recopie `failed[]` sans distinguer les codes (`routes/payment_batches.rs:217-239`) : aucun test HTTP propre à ce code n'est nécessaire. **Reste à l'écran** : après une réponse perdue, l'utilisateur ne sait pas si le lot existe ; son second clic montre « Factures non incluses : déjà dans un lot » sans lien vers le lot qu'il n'a jamais vu, et rien ne l'invite à vérifier. Le risque « payer deux fois » vient de ce que l'utilisateur **recompose** un lot de factures **différentes** par prudence, ou en crée un autre après annulation du premier sans vérifier — d'où l'avis d'issue inconnue.
- Étiquette de l'issue (« un second lot est créé ») à **nuancer** dans le compte rendu de la story : la création du second lot sur les mêmes factures n'est pas atteignable ; le défaut qui reste est l'absence de relecture et de garde synchrone.

### #1404 — relecture d'un document après une issue inconnue : **encore présente**

- `routes/(app)/supplier-invoices/new/+page.svelte:167-186` (`relireApresRefus`) : `listImported('to_complete', { retry: false })` (l. 172), puis, si le document n'y est plus, `listImported('completed', { retry: false })` (l. 174) — **toute** la liste des documents complétés, filtrée côté client (`find`, l. 175). Le coût croît avec l'historique. **Même symptôme au montage** : `new/+page.svelte:118` lit `listImported('to_complete')` entière pour retrouver un seul document (`find`, l. 127) — à traiter dans la même story (grep du symptôme).
- Le serveur n'offre que la liste (`lib.rs:818-821`, `list_imported` ; `services/pieces.rs:153-170`, `lister_tout`) : **aucune route de lecture par identifiant**. Le dépôt la porte déjà : `kesh-db/src/repositories/imported_supplier_invoices.rs:120-132` (`find_by_id_scoped`, scopée société).
- Autres sites de `listImported` (conservés, ils veulent la liste) : `supplier-invoices/import/+page.svelte`, `AttachDocumentPicker.svelte`.

## Décisions

- **D4 (#1356) — garde synchrone, issue inconnue, relecture de la liste.** `submit` commence par `if (saving) return` (la garde se lit avant tout `await`) ; sur `isSettlementOutcomeUnknown(err)` l'écran **se fige** (sélection et bouton inactifs), **relit la liste des lots** (`reload()`, qui montre le lot s'il existe), affiche un avis « Le lot a peut-être été créé : vérifiez dans la liste ci-dessous avant de recommencer » et un bouton « J'ai vérifié, il n'existe pas — reprendre la saisie » (même forme que E6/J6, mêmes `data-testid` suffixés `payment-batch-…`). Tout autre refus (4xx lisible) reste l'erreur ordinaire. Le serveur n'est **pas** modifié (le test d'`ALREADY_IN_GENERATED_BATCH` est figé, non remplacé). La table d'états est locale à l'écran : **pas** d'extraction dans un module partagé (les tables E de la 48-12b et J de la 53-1a portent des états propres à leur formulaire — doublon, E8/E9 — et la 53-1a a déjà choisi de suivre la 48-12b « sans la refactorer » ; elles ne se réemploient pas telles quelles). `isSettlementOutcomeUnknown` se réemploie **tel quel** (un 5xx peut suivre un `COMMIT` validé ; une erreur hors `ApiError` se lit « inconnue »).

  **Précisions de la validation P1 (V1-1, V1-2)** :
  - **États** : `saisie` → (envoi) `en vol` → `saisie` (succès : résultat affiché, sélection vidée, **un autre lot reste possible aussitôt**, comme aujourd'hui) | `saisie` (refus 4xx lisible : `formError`, sélection gardée) | `figé` (issue inconnue). `figé` → `saisie` par le seul bouton de reprise, **sans rien envoyer**, sélection, compte et date **gardés**. Il n'y a **pas** d'état « enregistré » qui figerait l'écran après un succès.
  - **Portée du `catch`** : l'issue inconnue ne se juge que sur l'échec de **`createPaymentBatch`** lui-même. Les relectures qui suivent un succès (`reload()`, `loadOpenInvoices()`) sortent de ce `try` : leur échec ne fige pas (le lot est connu, `lastResult` affiché) ; il se dit par `formError` ou se tait, au choix du développeur, déclaré au Dev Agent Record. Motif : `isSettlementOutcomeUnknown` rend `true` pour toute erreur hors `ApiError`, et un `catch` englobant figerait l'écran sur un lot **créé et affiché**.
  - **Relecture en `figé`** : `reload()` se lance après le passage en `figé` ; son échec est attrapé (aucun rejet non géré), l'avis reste, la liste garde son dernier contenu.
  - **Ce qui se fige** : tout le formulaire (compte source, date, cases, bouton « Créer le lot »), par `<fieldset disabled>` ou équivalent ; l'envoi par Entrée est refusé par la garde d'état de `submit` (`if (state !== 'saisie') return`, qui subsume `if (saving) return`). Le bouton « Fermer / Créer un lot de virements » reste actif ; l'état, porté par la page, survit à la fermeture du formulaire.
  - **Noms** : `data-testid` `payment-batch-unknown-outcome` (l'avis) et `payment-batch-resume-entry` (la reprise) ; clés `payment-batches-unknown-outcome` et `payment-batches-resume-entry`. L'avis se place dans le formulaire, au-dessus du bouton, à la place de `formError`.
- **D5 (#1404) — une lecture par identifiant.** Nouvelle route `GET /api/v1/imported-supplier-invoices/{id}` (**Comptable+**, montée avec la liste dans `comptable_routes`, **sans corps ni écriture**), rendant **la même forme** qu'un élément de la liste ; `404 IMPORTED_INVOICE_NOT_FOUND` pour un identifiant inconnu **ou d'une autre société** (anti-IDOR, comme `discard`). Elle passe par `services::pieces` (nouvelle fonction `lire`, `EXIGENCE_LISTER`, société d'abord puis lecture par `find_by_id_scoped`), non par un accès direct au dépôt, comme la liste (32-9b) ; **aucun outil MCP** n'est ajouté (la route est pour l'écran). Côté frontend, `getImported(id)` remplace les **deux** lectures de liste de `new/+page.svelte` : `relireApresRefus` (`to_complete` → `pending` ; `completed` avec `supplierInvoiceId` numérique → `completed` ; `404` ou `discarded` → `gone` ; `completed` sans facture → `unknown`) et le montage (document trouvé en `to_complete` sinon `documentGone`). `docs/api-external.md` documente la route (ajout : `c`, **sans nouvelle version de l'API**).

  **Précisions de la validation P1 (V1-3, V1-4)** :
  - **Nom du service : `pieces::lire_entiere`**, non `lire` : il rend l'`ImportedSupplierInvoice` **entière** (empreinte, chemin, données du QR), comme `lister_tout`, et ne doit jamais atteindre `src/mcp/` ; `lire` est déjà le nom de `envois_mcp::lire`, appelé depuis `src/mcp/repartiteur.rs:426`, et ne peut pas entrer au motif de la garde. Ordre de `lister_tout` : exigence, société (`company_for_ids`), lecture `find_by_id_scoped(company.id, id)`, `None` → `AppError::ImportedInvoiceNotFound`. Sans trace (lecture, règle R5).
  - **Rôle et 401** : la route est dans `comptable_routes` (RBAC Comptable par `route_layer`) **et** le service exige `EXIGENCE_LISTER` ; une session absente rend 401 par le middleware d'authentification. Contrat `c` : un ajout de route ne change rien pour un client existant (§ *Versions de l'API*) ; la **garde statique des routes `v1`** prévue au CLAUDE.md n'existe pas encore (CR à part) : rien à y inscrire. `audit_route_registry.rs` ne recense que les routes **mutantes** : un `GET` n'y entre pas.
  - **Aucun outil MCP** : `kesh_pieces` liste déjà les pièces sous `PiecePublique` ; la route sert l'écran.
  - **Gardes à mettre à jour dans le même commit** (elles rougissent ou laissent un trou sinon) : `crates/kesh-api/tests/services_motif.rs` — `HANDLERS_MIGRES` (l. 2357, ajouter `("routes/imported_supplier_invoices.rs", "get_imported")`) et `SITES_NON_RESOLUS` (l. 2393, ligne du fichier : `9, 12` → `10, 13`, liste des handlers sur `state.pool` inchangée) ; `crates/kesh-api/tests/mcp_gardes_lexicales.rs::mcp_sans_fichier` (l. 1336 : ajouter `\blire_entiere\b` au motif et un cas « rouge » factice `pieces::lire_entiere(…)`) ; `crates/kesh-api/tests/services_rollout.rs::ac_b1_pieces_refus_controle_positif_lecture_seule` (l. 3052 : étendre (i) et (ii) à `lire_entiere`, refus MCP sans `DocumentsRead` avant toute lecture, `Consultation` refusé) ; le tableau du rollout de la 32-9b dans `services/mod.rs` (l. 262-267) et le paragraphe qui le suit ; l'en-tête de `routes/imported_supplier_invoices.rs` (l. 1-10, liste des routes).
  - **Frontend** : `getImported(id: number, call?: CallOptions)`, qui propage toute erreur (aucun `catch` dans le client). `relireApresRefus` l'appelle avec `{ retry: false }` (comme aujourd'hui) et n'attrape **que** `404 IMPORTED_INVOICE_NOT_FOUND` (→ `gone`) ; tout autre échec lève, et le formulaire passe en E6 (inchangé). Au **montage**, la lecture du document **ne passe pas dans le `Promise.all`** des listes, ou s'y enveloppe : un `404` y rejetterait tout et donnerait `loadError` au lieu de `documentGone`. Règle : `documentId === -1` (paramètre illisible) → `documentGone` **sans requête** ; `404` → `documentGone` ; statut `completed` ou `discarded` → `documentGone` (le statut se **vérifie** : la liste `to_complete` le filtrait implicitement, la lecture unitaire non) ; tout autre échec → `loadError`. L'en-tête de `new/+page.svelte` (l. 10-13 : « aucune lecture unitaire n'existe ») et le doc-comment de `relireApresRefus` (l. 160-166) se réécrivent.
- **D6 — rien au serveur pour #1356.** Il se règle à l'écran avec les briques existantes ; seul #1404 ajoute une route.
- **D7 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration), #1354, #1355, #1357 à #1361, #1365 à #1373 (autres sites du même symptôme, issues propres : la 48-12 les a inventoriés). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.

## Critères d'acceptation

**Lot B — issue inconnue**

6. **AC6 (#1356).** Deux soumissions du formulaire dans le même tour d'événements n'envoient **qu'une** requête (`createPaymentBatch` appelé une fois).
7. **AC7 (#1356).** Après une issue inconnue, l'écran se fige, relit la liste des lots, avertit et n'envoie plus rien avant « J'ai vérifié… ». Un refus 4xx lisible reste une erreur ordinaire, formulaire modifiable.
7bis. **AC7bis (#1356, validation P1).** Un lot **créé** dont la relecture qui suit échoue ne fige pas l'écran : le résultat reste affiché, le formulaire reste modifiable.
8. **AC8 (#1356).** Le serveur refuse toujours `ALREADY_IN_GENERATED_BATCH` et rend 200 avec `failed[]` : les deux tests existants nommés au constat, **non modifiés**. C'est une garde de non-régression du filet, non la preuve du correctif (celle-ci est en Vitest, M8, M9, M14).
9. **AC9 (#1404).** `GET /imported-supplier-invoices/{id}` rend le document de la société (même forme qu'un élément de la liste), `404 IMPORTED_INVOICE_NOT_FOUND` sinon (autre société comprise — **le code se vérifie dans le corps**, pas seulement le statut : à `cf05d21f1` la route absente rend déjà un 404, et le test serait vert d'emblée), `403` pour Consultation, `401` sans session.
10. **AC10 (#1404).** Ni `relireApresRefus` ni le montage de `new/+page.svelte` n'appellent plus `listImported` ; un document `completed` se relit en **une** requête, quel que soit l'historique. Au montage : document `to_complete` → affiché ; `completed`, `discarded` ou `404` → `documentGone` ; autre échec → `loadError` ; paramètre illisible → `documentGone` sans requête.

**Commun**

11. **AC11.** Les textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, compteur `sitesTotal` recompté).
12. **AC12.** Recette visuelle jointe (§ ci-dessous). **AC13.** Manuel français et notes de version à jour (§ ci-dessous).

## Tests — un test rouge par issue, puis les mutations

Les tests s'écrivent **avant** le correctif et **rougissent sur `cf05d21f1`** (journal de chaque rouge dans `e733/`).

| Test | Issue | Rouge parce que… |
|---|---|---|
| `payment-batches-page.test.ts` (existant, étendu ; la fabrique de `payment-batches.api` devient un `vi.fn` pour `listPaymentBatches`, afin de compter la relecture) — « deux `submit` synchrones : un seul appel » ; « issue inconnue : figé, liste relue, avis, aucun renvoi avant la reprise ; la reprise garde sélection, compte et date » ; « 400 : erreur ordinaire, formulaire modifiable » ; « succès puis relecture en échec : pas figé, résultat affiché » (AC7bis) ; « figé, relecture en échec : avis gardé, aucun rejet non géré » | #1356 | aucun garde, aucun état figé (`+page.svelte:106-133`) ; AC7bis est **vert d'emblée** (aucun état figé n'existe) : il ne prouve qu'avec M14 |
| `payment_batches_repository.rs` (existant, **non modifié**) — `invoice_cannot_be_in_two_generated_batches` (l. 330) et `two_concurrent_batches_never_take_the_same_invoice` (l. 1122) | #1356 | verts dès le départ, **non rouges** : ils **figent** le filet (M7 les fait rougir) ; rien à ajouter |
| `imported_supplier_invoice_get_e2e.rs` (nouveau, kesh-api) — 200 sur un document `completed` de la société (corps : `id`, `status`, `supplierInvoiceId`) ; 404 + code `IMPORTED_INVOICE_NOT_FOUND` autre société ; idem inconnu ; 403 Consultation ; 401 | #1404 | la route n'existe pas : 200, 403 et 401 rougissent ; les deux 404 ne rougissent que par le **code** du corps |
| `new-page.test.ts` (existant, **réécrit** sur `getImported`, voir l'inventaire ci-dessous) — plus : « relecture : un seul appel `getImported(id, { retry: false })`, `listImported` jamais appelé » ; « montage avec `documentId` : un seul `getImported`, `listImported` jamais appelé » ; « montage : `completed` → `documentGone` » ; « montage : `404` → `documentGone`, non `loadError` » ; « montage : `500` → `loadError` » ; « paramètre illisible : aucune requête » | #1404 | `relireApresRefus` et le montage lisent la liste (l. 118, 172, 174) |
| `imported-supplier-invoices.api.test.ts` — `getImported` : URL, options transmises, 404 propagé | #1404 | la fonction n'existe pas |
| gardes `services_motif.rs`, `mcp_gardes_lexicales.rs`, `services_rollout.rs` (D5, précisions) | #1404 | `SITES_NON_RESOLUS` rougit au compte `9, 12` ; les deux autres s'étendent |

**Inventaire clos des tests existants de `new-page.test.ts` qui lisent `listImportedMock`** (validation P1, V1-5) : chacun se **réécrit** sur `getImported` en gardant le cas qu'il tient (les mutations de la 48-12b ne doivent pas perdre leur test) — les **dix-sept** tests du fichier (recomptés : `awk` sur les `it(` qui précèdent un `listImportedMock`, à `cf05d21f1`) et l'aide `completionPrete` (l. 253) : l. 120 (sans document : aucune lecture), 128 (montage d'un document à traiter), 151 (chargement puis erreur), 166 et 178 (propositions), 199 (complétion réussie), 227 (Consultation), 279 (`IMPORT_NOT_PENDING_COMPLETION` → E9 ; l'ordre « `to_complete` puis `completed` » devient **un** appel), 305 (issue inconnue, complété → E9), 315 (`to_complete` → E7), 324 (retiré → E7 : devient `404` **et** `discarded`), 334 et 343 (complété sans `supplierInvoiceId` → E6), 357 (relecture en échec → E6), 366 (doublon → aucune relecture), 384 (E8 en attente), 394 (chaîne V4-3). Le Dev Agent Record rend ce tableau ligne à ligne (ancien test → nouveau test).

**Mutations** (chacune doit être **tuée** ; journal `e733/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M7 | serveur : retire le refus `ALREADY_IN_GENERATED_BATCH` (`payment_batches.rs:444-455`) | AC8 |
| M8 | `submit` : retire `if (saving) return` | AC6 |
| M9 | D4 : une issue inconnue ne fige pas (retour à `formError`) | AC7 |
| M10 | D5 : la route lit sans filtre de société | AC9 (404 autre société) |
| M11 | D5 : `relireApresRefus` retombe sur `listImported('completed')` | AC10 |
| M12 | D5 : dans `relireApresRefus`, un document `discarded` rend `pending` au lieu de `gone` (libellé réécrit à la validation P1) | AC10 (document écarté → `gone`) |
| M13 | D5 : au montage, le statut n'est plus vérifié (un document `completed` s'affiche) | AC10 (montage, `completed` → `documentGone`) |
| M14 | D4 : la relecture qui suit un succès revient dans le `try` de l'envoi (un échec fige) | AC7bis |
| M15 | D5 : `lire_entiere` retiré du motif de `mcp_sans_fichier` | le cas « rouge » factice de la garde |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** (`listImported\(`, `if (saving)`) sur tout le dépôt, **jetons** compris, avant la passe de revue.

## Tâches et modules

Cinq modules au plus.

**Lot B** (modules : `features/payment-batches` + route, `features/imported-supplier-invoices` + route `supplier-invoices/new`, `kesh-api`, `kesh-i18n`)
5. Tests rouges AC6-AC10 (Vitest et `cargo nextest`).
6. `payment-batches/+page.svelte` : garde, états, relecture ; `payment-batch-helpers.ts` : pur, si l'état s'y range.
7. `kesh-api` : `services/pieces.rs` (`lire_entiere`), `routes/imported_supplier_invoices.rs` (handler `get_imported` et en-tête), `lib.rs` (route, à côté de la liste, l. 818-821), `services/mod.rs` (tableau du rollout), les trois gardes nommées en D5 ; `docs/api-external.md` (une entrée après celle de la liste, l. 1268 : « lecture, *depuis la v0.22.1* » — numéro provisoire, confirmé au tag —, Comptable, `404 IMPORTED_INVOICE_NOT_FOUND` inconnu ou d'une autre société, même forme qu'un élément de la liste). Garde statique des routes `v1` : **n'existe pas** (relu à la validation P1 ; `grep -rn "imported-supplier-invoices/{id}/discard" crates docs` ne rend que `lib.rs`, l'en-tête du fichier de routes, deux tests et `api-external.md`).
8. `imported-supplier-invoices.api.ts` : `getImported` ; `new/+page.svelte` : les deux sites.
9. i18n ×4 (clés `payment-batches-unknown-outcome-…`).

**Communes** : manuel français, notes de version, `README.md` (Feuille de route : rien à changer tant que l'Epic 73 n'est pas clos — à vérifier), captures. Règle P6 (migrations) : sans objet, **aucune migration**.

## Recette visuelle (AC12)

Contrôles visibles touchés : avis figé et bouton de reprise de la page « Paiements fournisseurs ». Captures, thème clair, base de démonstration **jetable** `kesh_e2e_733` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e733/captures/` : (7) lot, avis figé après issue inconnue ; (8) lot, après « J'ai vérifié… ». (La numérotation 7 et 8 est celle de la mère ; les captures 1 à 6, sur les comptes bancaires et le brouillon, relèvent de `73-1a`.) Les issues inconnues se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit ces écrans ; il se met à jour **dans la même story** (les PDF ne se commitent pas : `.tex` seul). Site relu : `\subsection{Paiements par fichier pain.001}` (`:2855-2883`) — l'avis d'issue inconnue et la vérification dans la liste des lots. Relu à la validation P1, `.tex` et PDF aplati (`user-manual.pdf`, 0.22.0, du 2026-11-30, conforme au `.tex` sur cette section) : **rien** n'y dit aujourd'hui ni la réponse perdue ni le refus d'une facture déjà dans un lot généré (« Factures non incluses : … déjà dans un lot ») ; le paragraphe neuf dit les deux, sur le modèle de celui des factures fournisseurs (`:2675-2684` : « se fige », « peut-être », lien, « J'ai vérifié… — reprendre la saisie », « sans rien envoyer »). #1404 ne change rien de visible : aucun texte à écrire pour la complétion. (Les sites `\subsection{Le brouillon~: modifier, valider, supprimer}` et `\section{Comptes bancaires}` de la mère relèvent de `73-1a`.) **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Paiements fournisseurs : après une réponse perdue, l'écran avertit et invite à vérifier la liste des lots avant de recommencer, et un double envoi du formulaire ne part plus deux fois (#1356). Complétion d'un document importé : la relecture après une réponse perdue lit le seul document concerné (#1404). » *Ajouté (API)* — « `GET /api/v1/imported-supplier-invoices/{id}` — lecture d'un document par identifiant (Comptable). Ajout sans effet sur les clients existants. » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3733** ; bases : **`kesh_733`** (gate), **`kesh_e2e_733`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e733/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 4).
- Gates : **ciblé** entre les passes (`cargo nextest run -E 'binary(imported_supplier_invoice_get_e2e)'` et `binary(payment_batches_repository)` ; Vitest des fichiers touchés), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : un seul parcours Playwright au plus (issue inconnue simulée par `route`), le reste en Vitest ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée).

## Validation P1

*2026-12-01, `bmad-create-story validate`, première passe, **complète** (non ciblée), contexte frais, Opus 5.5. Code relu à `cf05d21f1` (la branche n'ajoute que des fiches : `git diff --stat cf05d21f1 HEAD` ne nomme que `_bmad-output/`). Issues relues sur GitHub (lecture seule) : #1356 et #1404 `OPEN`.*

**Décompte : 12 findings — 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW — tous remédiés dans la fiche.**

| # | Sév. | Constat | Remède |
|---|---|---|---|
| V1-1 | MEDIUM | D4 : le `catch` de `submit` couvre aussi `reload()` et `loadOpenInvoices()` après un succès ; `isSettlementOutcomeUnknown` rendant `true` pour toute erreur hors `ApiError`, l'écran se figerait sur un lot créé et affiché ; l'échec de la relecture en état figé n'était pas dit | D4 précisé (portée du `catch`, relecture en `figé`) ; AC7bis ; M14 |
| V1-2 | MEDIUM | D4 : table « saisie, figé, enregistré » ambiguë — un état « enregistré » figeant l'écran bloquerait un second lot légitime (comportement actuel : possible aussitôt) ; contrôles figés et identifiants non nommés | transitions écrites ; tout le formulaire figé ; `data-testid` et clés nommés |
| V1-3 | MEDIUM | D5, montage : `getImported` dans le `Promise.all` (`new/+page.svelte:113-119`) rejetterait tout sur un `404` → `loadError` au lieu de `documentGone` ; la lecture unitaire ne filtre plus le statut que la liste `to_complete` filtrait | règle du montage écrite ; AC10 étendu ; tests montage ; M13 |
| V1-4 | MEDIUM | D5 : trois gardes non nommées — `services_motif.rs` (`SITES_NON_RESOLUS`, `9, 12` → rouge), `mcp_gardes_lexicales.rs::mcp_sans_fichier` (une seconde fonction rendant la pièce entière, hors motif), `services_rollout.rs` (AC-b1) ; le nom `lire` est déjà pris par `envois_mcp::lire`, appelé depuis `src/mcp/` | service renommé `lire_entiere` ; les trois gardes et l'en-tête des routes au § D5 et à la tâche 7 ; M15 |
| V1-5 | MEDIUM | Tests : `new-page.test.ts` « étendu » — en fait les dix-sept tests existants du fichier, et l'aide `completionPrete`, lisent `listImportedMock` (montage et relecture) et se réécrivent ; sans inventaire, les mutations de la 48-12b peuvent perdre leur test | inventaire clos des tests à réécrire, rendu ligne à ligne au Dev Agent Record |
| V1-6 | LOW | AC9 : les deux 404 seraient verts sur `cf05d21f1` (route absente = 404) | le code `IMPORTED_INVOICE_NOT_FOUND` se vérifie dans le corps |
| V1-7 | LOW | #1404 est **P3** (`technical-debt`), non P2 | corrigé en tête |
| V1-8 | LOW | lignes citées d'`unknown-outcome.ts` (29-37, 70-73) et d'`entry-submit-state.ts` (126-139) | corrigées |
| V1-9 | LOW | AC8 : « vérifier, sinon ajouter » — les deux tests existent | nommés (l. 330, 1122) ; AC8 dit ce qu'il prouve (le filet, non le correctif) |
| V1-10 | LOW | M12 illisible (« la route `discarded` se lit `to_complete` ») | réécrite |
| V1-11 | LOW | modules « quatre à cinq » : c'est cinq exactement ; `shared/` (doc-comment d'`unknown-outcome.ts`) ferait un sixième | « cinq », interdit écrit |
| V1-12 | LOW | interaction avec la `73-1a`, qui étend `RefusalNotice.kind` (`already-saved`, `changed`) dans `features/supplier-invoices/supplier-invoice-form.ts`, type que rend `relireApresRefus` | la `73-1b` ne touche pas ce fichier ; à relire à la revue d'intégration (le `switch` du formulaire sur `kind`) |

**Réponses aux questions posées** : la route neuve est un **ajout** (`c`), sans version d'API ; rôle Comptable par `comptable_routes` **et** `EXIGENCE_LISTER` ; isolement par `find_by_id_scoped` ; 404 `IMPORTED_INVOICE_NOT_FOUND` pour l'inconnu comme pour l'autre société ; **aucune garde statique des routes `v1` n'existe** ; **aucun outil MCP** (et la garde lexicale l'interdit). `isSettlementOutcomeUnknown` se réemploie tel quel, à condition de borner le `catch` (V1-1) ; les tables E/J ne se réemploient pas telles quelles (états propres) — table locale justifiée. Le test vert d'`ALREADY_IN_GENERATED_BATCH` rougi par M7 est une preuve **suffisante du filet serveur**, que la story ne modifie pas, et **insuffisante comme preuve du correctif** : celle-ci tient à M8, M9 et M14 en Vitest — la fiche le dit désormais.

**Axes exercés** : constats ligne à ligne (`payment-batches/+page.svelte`, `supplier-invoices/new/+page.svelte`, `unknown-outcome.ts`, `entry-submit-state.ts`, `supplier-invoice-form.ts`, `SupplierInvoiceForm.svelte`, `imported-supplier-invoices.api.ts`, `payment_batches.rs` dépôt et route, `imported_supplier_invoices.rs` dépôt et route, `services/pieces.rs`, `services/mod.rs`, `lib.rs`, `errors.rs`) ; existence des tests serveur ; rougeur au départ de chaque test prévu ; tuabilité des mutations ; RBAC, 401, anti-IDOR, 404 ; contrat de l'API et `docs/api-external.md` ; garde `v1`, registre d'audit, gardes MCP et du rollout des services ; outil MCP ; décompte des modules et splitting ; manuel FR, `.tex` et PDF aplati ; recette visuelle ; i18n (catalogues dans `kesh-i18n/locales/*/messages.ftl`) ; recoupement avec la `73-1a` ; libellés et priorités des issues.

**Axes non exercés** : aucun test lancé (fiche seule) ; manuels DE/IT/EN non relus (la fiche n'y prévoit rien, motif : `README.md` seul) ; ordre exact des appels du client `apiClient` sur un 404 (forme de l'`ApiError`) supposé d'après `isApiError` et les tests existants, non tracé ; `README.md` (Feuille de route) non relu ; `website/` non relu.

**Suite** : la passe a rendu des MEDIUM (corrigés) : la Review Iteration Rule demande une **passe P2**, complète, en contexte frais, sur **Sonnet**. Le statut reste `drafted`.

## Change Log

- 2026-12-01 — fiche rédigée (Sonnet 5.5) dans la mère `73-1-reponses-perdues.md`, `drafted`. Constats relus à `cf05d21f1` ; motif retenu : la table d'états d'issue inconnue de la 48-12b, sans mécanisme neuf, et une seule route de lecture.
- 2026-12-01 — fille de la 73-1, `drafted` : lot B de la mère (#1356, #1404), quatre à cinq modules ; texte repris à l'identique de la mère, hors les parties du lot A. Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
- 2026-12-01 — validation P1 (Opus 5.5, complète, contexte frais) : 12 findings (0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW), tous remédiés dans la fiche (§ *Validation P1*) : portée du `catch` et transitions de D4, montage par `getImported` hors `Promise.all` avec contrôle du statut, service renommé `lire_entiere` et trois gardes nommées, inventaire des dix-sept tests de `new-page.test.ts` à réécrire ; AC7bis, mutations M13 à M15 ajoutées ; #1404 reclassé P3 dans la fiche (lu sur GitHub). Statut maintenu `drafted` : passe P2 complète sur Sonnet à lancer.
