# Story 73-1b : Issue inconnue — lot de paiement figé et document relu par identifiant (#1356, #1404)

Status: review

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
- **Le « second lot sur les mêmes factures » est déjà refusé par le serveur** : `payment_batches.rs:422` verrouille la facture (`FOR UPDATE`), `:444-455` refuse `ALREADY_IN_GENERATED_BATCH` pour une facture déjà dans un lot `generated`, et le handler (`routes/payment_batches.rs:195-240`) rend 200 avec `failed[]` (§ Pattern batch). Les tests existent, **tous deux** (relu à la validation P1) : `kesh-db/tests/payment_batches_repository.rs::invoice_cannot_be_in_two_generated_batches` (l. 330, deux requêtes **successives**) et `::two_concurrent_batches_never_take_the_same_invoice` (l. 1122, deux requêtes **simultanées**, qui tue déjà la mutation M-a7 de sa story). Le handler recopie `failed[]` sans distinguer les codes (`routes/payment_batches.rs:217-239`) : aucun test HTTP propre à ce code n'est nécessaire. **Reste à l'écran** : après une réponse perdue, l'utilisateur ne sait pas si le lot existe ; son second clic montre « Factures non incluses : … Déjà dans un lot créé » (`payment-batches-failed-already-in-generated-batch`) sans lien vers le lot qu'il n'a jamais vu, et rien ne l'invite à vérifier. Le risque « payer deux fois » vient de ce que l'utilisateur **recompose** un lot de factures **différentes** par prudence, ou en crée un autre après annulation du premier sans vérifier — d'où l'avis d'issue inconnue.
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
  - **Ce qui se fige** : tout le formulaire (compte source, date, cases, bouton « Créer le lot »), par `<fieldset disabled>` ou équivalent — **l'avis et le bouton de reprise se placent HORS du `<fieldset>`** (un `fieldset disabled` désactive tout bouton descendant : la reprise serait inerte) ; l'envoi par Entrée est refusé par la garde d'état de `submit` (`if (state !== 'saisie') return`, qui subsume `if (saving) return`). Le bouton « Fermer / Créer un lot de virements » reste actif ; l'état, porté par la page, survit à la fermeture du formulaire.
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

**Inventaire clos des tests existants de `new-page.test.ts` qui lisent `listImportedMock`** (validation P1, V1-5, **recompté à la validation P2, V2-1**) : le fichier compte **dix-sept `it(`** (l. 120, 128, 151, 166, 178, 199, 227, 279, 305, 315, 324, 334, 343, 357, 366, 384, 394) **et un `it.each` de deux cas** (l. 138 : `inconnu` / `illisible`, soit 19 tests à l'exécution) ; **dix-sept lisent `listImportedMock`** — seize `it(` (le `it(` de la l. 227, rôle Consultation, **ne le lit pas** : il n'est pas à réécrire, mais gagne `expect(getImportedMock).not.toHaveBeenCalled()`) **plus l'`it.each` de la l. 138**, qui porte les cas « document inconnu » (`404`) et « paramètre illisible » (**aucune requête**, AC10) — et l'aide `completionPrete` (l. 253). Chacun se **réécrit** sur `getImported` en gardant le cas qu'il tient (les mutations de la 48-12b ne doivent pas perdre leur test) : l. 120 (sans document : aucune lecture), 128 (montage d'un document à traiter), **138** (`it.each` : `document=99` → `404` → `documentGone` ; `document=abc` → `documentGone`, `getImported` **non appelé**), 151 (chargement puis erreur), 166 et 178 (propositions), 199 (complétion réussie), 279 (`IMPORT_NOT_PENDING_COMPLETION` → E9 ; l'ordre « `to_complete` puis `completed` » devient **un** appel), 305 (issue inconnue, complété → E9), 315 (`to_complete` → E7), 324 (retiré → E7 : devient `404` **et** `discarded`), 334 et 343 (complété sans `supplierInvoiceId` → E6), 357 (relecture en échec → E6), 366 (doublon → aucune relecture), 384 (E8 en attente), 394 (chaîne V4-3). Le Dev Agent Record rend ce tableau ligne à ligne (ancien test → nouveau test).

**Mutations** (chacune doit être **tuée** ; journal `e733/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M7 | serveur : retire le refus `ALREADY_IN_GENERATED_BATCH` (`payment_batches.rs:444-455`) | AC8 |
| M8 | `submit` : retire la garde d'entrée (`if (state !== 'saisie') return`, qui subsume `if (saving) return`) | AC6 |
| M9 | D4 : une issue inconnue ne fige pas (retour à `formError`) | AC7 |
| M10 | D5 : la lecture ne filtre plus par société (temporaire, comme M7 : `AND company_id = ?` retiré de `FIND_BY_ID_SQL`, `kesh-db/src/repositories/imported_supplier_invoices.rs:29-30`, restauré et fichier touché après) | AC9 (404 autre société) |
| M11 | D5 : `relireApresRefus` retombe sur `listImported('completed')` | AC10 |
| M12 | D5 : dans `relireApresRefus`, un document `discarded` rend `pending` au lieu de `gone` (libellé réécrit à la validation P1) | AC10 (document écarté → `gone`) |
| M13 | D5 : au montage, le statut n'est plus vérifié (un document `completed` s'affiche) | AC10 (montage, `completed` → `documentGone`) |
| M14 | D4 : la relecture qui suit un succès revient dans le `try` de l'envoi (un échec fige) | AC7bis |
| M15 | D5 : `lire_entiere` retiré du motif de `mcp_sans_fichier` | le cas « rouge » factice de la garde |
| M16 | D5 : au montage, `getImported` revient dans le `Promise.all` des listes (un `404` rejette tout) | AC10 (montage, `404` → `documentGone`, non `loadError`) |
| M17 | D4 : « J'ai vérifié… » vide la sélection (ou renvoie la requête) | AC7 (la reprise garde sélection, compte et date, et n'envoie rien) |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** (`listImported\(`, `if (saving)`) sur tout le dépôt, **jetons** compris, avant la passe de revue.

## Tâches et modules

Cinq modules au plus.

**Lot B** (modules : `features/payment-batches` + route, `features/imported-supplier-invoices` + route `supplier-invoices/new`, `kesh-api`, `kesh-i18n`)
5. Tests rouges AC6-AC10 (Vitest et `cargo nextest`).
6. `payment-batches/+page.svelte` : garde, états, relecture ; `payment-batch-helpers.ts` : pur, si l'état s'y range.
7. `kesh-api` : `services/pieces.rs` (`lire_entiere`), `routes/imported_supplier_invoices.rs` (handler `get_imported` et en-tête), `lib.rs` (route, à côté de la liste, l. 818-821), `services/mod.rs` (tableau du rollout), les trois gardes nommées en D5 ; `docs/api-external.md` (une entrée après celle de la liste, l. 1268 : « lecture, *depuis la v0.23.0* » — la release porte une migration, donc `b` monte ; numéro à confirmer au tag (R1-1 ; écrit d'abord « v0.22.1 », faux) —, Comptable, `404 IMPORTED_INVOICE_NOT_FOUND` inconnu ou d'une autre société, même forme qu'un élément de la liste). Garde statique des routes `v1` : **n'existe pas** (relu à la validation P1 ; `grep -rn "imported-supplier-invoices/{id}/discard" crates docs` ne rend que `lib.rs`, l'en-tête du fichier de routes, deux tests et `api-external.md`).
8. `imported-supplier-invoices.api.ts` : `getImported` ; `new/+page.svelte` : les deux sites.
9. i18n ×4 (clés `payment-batches-unknown-outcome` et `payment-batches-resume-entry`, D4).

**Communes** : manuel français, notes de version, `README.md` (Feuille de route : rien à changer tant que l'Epic 73 n'est pas clos — à vérifier), captures. Règle P6 (migrations) : sans objet, **aucune migration**.

## Recette visuelle (AC12)

Contrôles visibles touchés : avis figé et bouton de reprise de la page « Paiements fournisseurs ». Captures, thème clair, base de démonstration **jetable** `kesh_e2e_733` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e733/captures/` : (7) lot, avis figé après issue inconnue ; (8) lot, après « J'ai vérifié… ». (La numérotation 7 et 8 est celle de la mère ; les captures 1 à 6, sur les comptes bancaires et le brouillon, relèvent de `73-1a`.) Les issues inconnues se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit ces écrans ; il se met à jour **dans la même story** (les PDF ne se commitent pas : `.tex` seul). Site relu : `\subsection{Paiements par fichier pain.001}` (`:2855-2883`) — l'avis d'issue inconnue et la vérification dans la liste des lots. Relu à la validation P1, `.tex` et PDF aplati (`user-manual.pdf`, 0.22.0, du 2026-11-30, conforme au `.tex` sur cette section) : **rien** n'y dit aujourd'hui ni la réponse perdue ni le refus d'une facture déjà dans un lot généré (« Factures non incluses : … Déjà dans un lot créé ») ; le paragraphe neuf dit les deux, sur le modèle de celui des factures fournisseurs (`:2675-2684` : « se fige », « peut-être », lien, « J'ai vérifié… — reprendre la saisie », « sans rien envoyer »). #1404 ne change rien de visible : aucun texte à écrire pour la complétion. (Les sites `\subsection{Le brouillon~: modifier, valider, supprimer}` et `\section{Comptes bancaires}` de la mère relèvent de `73-1a`.) **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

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
| V1-12 | LOW | interaction avec la `73-1a`, qui étend `RefusalNotice.kind` (`already-saved`, `changed`) dans `features/supplier-invoices/supplier-invoice-form.ts`, type que rend `relireApresRefus` | la `73-1b` ne touche pas ce fichier ; à relire à la revue d'intégration (le `switch` du formulaire sur `kind`) — *annotation du 2026-12-01 (revue P1, R1-9) : l'extension de `RefusalNotice.kind` relève de la `73-1c` (#986), non de la `73-1a`* |

**Réponses aux questions posées** : la route neuve est un **ajout** (`c`), sans version d'API ; rôle Comptable par `comptable_routes` **et** `EXIGENCE_LISTER` ; isolement par `find_by_id_scoped` ; 404 `IMPORTED_INVOICE_NOT_FOUND` pour l'inconnu comme pour l'autre société ; **aucune garde statique des routes `v1` n'existe** ; **aucun outil MCP** (et la garde lexicale l'interdit). `isSettlementOutcomeUnknown` se réemploie tel quel, à condition de borner le `catch` (V1-1) ; les tables E/J ne se réemploient pas telles quelles (états propres) — table locale justifiée. Le test vert d'`ALREADY_IN_GENERATED_BATCH` rougi par M7 est une preuve **suffisante du filet serveur**, que la story ne modifie pas, et **insuffisante comme preuve du correctif** : celle-ci tient à M8, M9 et M14 en Vitest — la fiche le dit désormais.

**Axes exercés** : constats ligne à ligne (`payment-batches/+page.svelte`, `supplier-invoices/new/+page.svelte`, `unknown-outcome.ts`, `entry-submit-state.ts`, `supplier-invoice-form.ts`, `SupplierInvoiceForm.svelte`, `imported-supplier-invoices.api.ts`, `payment_batches.rs` dépôt et route, `imported_supplier_invoices.rs` dépôt et route, `services/pieces.rs`, `services/mod.rs`, `lib.rs`, `errors.rs`) ; existence des tests serveur ; rougeur au départ de chaque test prévu ; tuabilité des mutations ; RBAC, 401, anti-IDOR, 404 ; contrat de l'API et `docs/api-external.md` ; garde `v1`, registre d'audit, gardes MCP et du rollout des services ; outil MCP ; décompte des modules et splitting ; manuel FR, `.tex` et PDF aplati ; recette visuelle ; i18n (catalogues dans `kesh-i18n/locales/*/messages.ftl`) ; recoupement avec la `73-1a` ; libellés et priorités des issues.

**Axes non exercés** : aucun test lancé (fiche seule) ; manuels DE/IT/EN non relus (la fiche n'y prévoit rien, motif : `README.md` seul) ; ordre exact des appels du client `apiClient` sur un 404 (forme de l'`ApiError`) supposé d'après `isApiError` et les tests existants, non tracé ; `README.md` (Feuille de route) non relu ; `website/` non relu.

**Suite** : la passe a rendu des MEDIUM (corrigés) : la Review Iteration Rule demande une **passe P2**, complète, en contexte frais, sur **Sonnet**. Le statut reste `drafted`.

## Validation P2

*2026-12-01, `bmad-create-story validate`, deuxième passe, **complète**, contexte frais, Sonnet 5.5 (modèle différent de la P1, Opus). Code relu sur `main` à jour (`0865ab9f7`) : les fichiers de la story y sont identiques à `cf05d21f1` (`git diff cf05d21f1 main` ne touche, côté code, que `kesh-reconciliation`, `routes/wise.rs`, `routes/provider_accept.rs` et deux paragraphes Wise de `api-external.md` et du manuel : aucun fichier de la 73-1b).*

**Décompte : 7 findings — 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW — tous remédiés dans la fiche.** Tendance : P1 0/0/5/7, P2 0/0/1/6.

| # | Sév. | Constat | Remède |
|---|---|---|---|
| V2-1 | MEDIUM | L'inventaire « clos » de la V1-5 est faux : il omet l'`it.each` de la l. 138 de `new-page.test.ts` (cas `document=99` et `document=abc`, qui portent « inconnu → `404` » et « illisible → aucune requête », AC10 ; non vu par un `grep '^\s*it('`) et il range la l. 227 (Consultation), qui ne lit pas `listImportedMock`. Le total « dix-sept » ne tenait que par compensation (17 `it(` + 1 `it.each` de 2 cas = 19 tests ; 17 lisent la liste) | inventaire recompté et réécrit (l. 138 ajoutée avec ses deux cas, l. 227 : assertion `getImported` non appelé) |
| V2-2 | LOW | D4 : `<fieldset disabled>` désactive aussi tout bouton descendant ; l'avis et la reprise « dans le formulaire » rendraient la reprise inerte | l'avis et la reprise se placent **hors** du `<fieldset>` |
| V2-3 | LOW | M8 nomme `if (saving) return`, alors que D4 le remplace par la garde d'état `state !== 'saisie'` | M8 réécrite |
| V2-4 | LOW | Mutations manquantes : le `404` au montage rendu `loadError` (V1-3 n'avait que M13, qui vise le statut) ; la reprise qui vide la sélection (« la reprise garde sélection, compte et date » n'avait pas de mutation) | M16 et M17 ajoutées |
| V2-5 | LOW | M10 ne dit pas où la mutation se pose (la route n'accède pas au dépôt) | M10 localisée (`FIND_BY_ID_SQL`, temporaire, non commitée) |
| V2-6 | LOW | Libellé cité faux : le code dit « Déjà dans un lot créé » (`payment-batch-helpers.ts:102-103`, `messages.ftl:3542`), non « déjà dans un lot » ; le paragraphe du manuel l'aurait recopié | constat et § Manuel corrigés |
| V2-7 | LOW | Tâche 9 : clés `payment-batches-unknown-outcome-…` (suffixe) contre D4 (`payment-batches-unknown-outcome`, `payment-batches-resume-entry`) | alignée sur D4 |

**Vérifié au code, sans écart** : (1) **remédiation P1** — le `catch` borné (AC7bis, M14) : `submit` actuel (`+page.svelte:106-133`) met `reload` et `loadOpenInvoices` dans le même `try`, le défaut décrit est réel, et `isSettlementOutcomeUnknown` rend `true` hors `ApiError` (`unknown-outcome.ts:70-73`) ; table d'états : transitions complètes ; `data-testid` et clés sans collision (`grep unknown-outcome|resume-entry` : seuls `supplier-invoices-*` et `invoice-settle-*` existent) ; montage : `onMount` actuel (`new/+page.svelte:107-142`) met `listImported` dans le `Promise.all`, la règle `-1` / `404` / statut / autre échec est complète (`documentId === -1` existe déjà, l. 69) ; gardes de D5 : `HANDLERS_MIGRES` (l. 2357), `SITES_NON_RESOLUS` (l. 2393 : `9, 12` = comptes actuels, 9 `pub async fn` et 12 `async fn`, donc `10, 13` avec `get_imported`), motif de `mcp_sans_fichier` (l. 1337), AC-b1 (l. 3052), tableau du rollout (`services/mod.rs:262-267`) ; `get_imported` ne heurte pas `corps_du_handler` (égalité de nom, non préfixe, avec `get_imported_source_document`) ; `lire` est bien pris (`envois_mcp.rs:250`). (2) **Route** : `comptable_routes` (l. 621-1245, `route_layer` Comptable) donc 403 Consultation ; 401 par le middleware ; `find_by_id_scoped` filtre `AND company_id = ?` ; `AppError::ImportedInvoiceNotFound` rend `404 IMPORTED_INVOICE_NOT_FOUND` (`errors.rs:1666`, `:5042`) ; `ImportedSupplierInvoice` est le type de la liste, donc la même forme ; aucun OpenAPI ni garde `v1` à mettre à jour ; `docs/api-external.md:1268` existe, l'entrée se pose après ; ajout = `c`. Les helpers du test neuf (`setup`, `seed_staging`, `other_company_jwt`) sont **locaux** à `inbox_import_e2e.rs` : `imported_supplier_invoice_get_e2e.rs` les réécrit ou, **de préférence** (DRY), le cas entre dans `inbox_import_e2e.rs` (où `supplier_candidates_by_iban` fait déjà les mêmes 404) — au choix du développeur, déclaré au Dev Agent Record. (3) **Mutations M7 à M17** : M7 ne prouve que le filet serveur (la fiche le dit) ; la preuve du correctif tient à M8, M9, M14, M17 (Vitest, page des lots) et M11, M12, M13, M16 (page de complétion). (4) **Manuel** : `user-manual.pdf` (0.22.0, 2026-11-30) aplati : la section « Paiements par fichier pain.001 » ne dit ni la réponse perdue ni « Déjà dans un lot créé » (`grep` vide), conforme au `.tex` (`:2855-2883`) ; le modèle `:2675-2684` existe ; recette visuelle : deux captures (7, 8), suffisantes, aucune n'existe encore (`kesh-gate-logs/e733/` absent : normal) ; modules : cinq exactement, `shared/` et `features/supplier-invoices/` non touchés par les tâches.

**Axes exercés** : tous ceux de la demande ; en plus l'`it.each` et le décompte des tests de `new-page.test.ts` (`it(` et `it.each(`), la collision de noms du détecteur de handlers, le comportement d'un `fieldset disabled`, le libellé réel du refus, l'emplacement des helpers de test, la base de la branche (`cf05d21f1` n'est pas ancêtre de `main`, qui n'a pas le correctif Wise #1805 : sans effet sur cette story).

**Axes non exercés** : aucun test lancé (fiche seule) ; forme de l'`ApiError` sur un `404` (`api-client.ts:306-316` lu : `code` repris du corps, `status` du HTTP, cohérent avec `err.code === 'IMPORTED_INVOICE_NOT_FOUND'`, mais aucun test du client lu) ; manuels DE/IT/EN, `README.md`, `website/` non relus ; `payment-batches-dates-page.test.ts` (second fichier qui mocke `payment-batches.api`, `listPaymentBatches` non-`vi.fn`) : sans effet attendu, non exécuté.

**Suite** : un MEDIUM (V2-1, corrigé) : la Review Iteration Rule demande une **passe P3**, **Opus**, complète ou ciblée sur le seul commit de cette remédiation (fiche seule : la ciblée suffit, lentille « inventaire et mutations »). Statut **maintenu `drafted`** (fiche et `sprint-status.yaml`).

## Validation P3 (ciblée)

*2026-12-01, `bmad-create-story validate`, troisième passe, **ciblée** sur le seul commit `eace4b6bd` (remédiation V2-1 à V2-7), contexte frais, Haiku 5.5 (passe ciblée : Haiku admis, modèle différent de la P2 complète, Sonnet). Lentille unique : **exactitude de chaque correction au code**. Fiche seule : aucun code modifié, aucun test lancé.*

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW.** Aucun finding au-dessus de LOW ; aucun LOW de texte à corriger. Tendance : P1 0/0/5/7, P2 0/0/1/6, P3 0/0/0/0.

**Vérifié, sans écart** (`grep -nF`, sorties citées) :

1. **V2-1, inventaire de `new-page.test.ts`.** `grep -nE "^\s*(it|it\.each|describe|test)\("` : 17 `it(` (l. 120, 128, 151, 166, 178, 199, 227, 279, 305, 315, 324, 334, 343, 357, 366, 384, 394) et un `it.each([` à **l. 138** (cas `inconnu` / `document=99`, `illisible` / `document=abc`, soit 19 tests à l'exécution). Lecture de `listImportedMock` : 16 `it(` + l'`it.each` = **17 blocs**, conformes à la liste de la fiche (l. 120, 128, 138, 151, 166, 178, 199, 279, 305, 315, 324, 334, 343, 357, 366, 384, 394). **L. 227** (« pour un rôle Consultation ») : son corps (l. 227-232) n'appelle pas `listImportedMock` ; la seule occurrence voisine, l. 256, est dans l'aide `completionPrete` (l. 253), hors du test. Le `it.each` lit bien la liste (l. 143, `listImportedMock.mockResolvedValue([doc()])`).
2. **Libellé « Déjà dans un lot créé ».** `grep -rnF` : `crates/kesh-i18n/locales/fr-CH/messages.ftl:3542` (`payment-batches-failed-already-in-generated-batch = Déjà dans un lot créé`) ; `frontend/src/lib/features/payment-batches/payment-batch-helpers.ts:103` (`i18nMsg(…, 'Déjà dans un lot créé')`, case l. 102) ; `payment-batch-helpers.test.ts:91` (`toBe('Déjà dans un lot créé')`). Citation de la fiche (§ #1356 et § *Manuel*) exacte.
3. **M10, `FIND_BY_ID_SQL`.** Existe : `crates/kesh-db/src/repositories/imported_supplier_invoices.rs:29-30` (`"SELECT * FROM imported_supplier_invoices WHERE id = ? AND company_id = ?"`), utilisé l. 111 et 125. Les autres occurrences du symbole dans le dépôt (`contacts.rs`, une migration en commentaire) ne concernent pas cette table. Localisation et mutation temporaire exactes.
4. **Reprise hors du `<fieldset disabled>`.** Constat : **la page ne contient aucun `<fieldset`** (`grep -rnF "fieldset"` sur `frontend/src/routes/(app)/supplier-invoices/new/` et `payment-batches/` : aucune sortie). Ce n'est pas un écart : la story n'est pas implémentée, la fiche prescrit le placement (D4, « Ce qui se fige »), et la règle est exacte (un `fieldset disabled` désactive les boutons descendants). Rien à corriger avant `bmad-dev-story`.

**Axes exercés** : les quatre de la demande ; en plus, le décompte recompté depuis `grep` sur le fichier de test, le cas `it.each` lu ligne à ligne, l'emplacement de l'aide `completionPrete`, l'emplacement exact de `FIND_BY_ID_SQL` et de ses deux usages, la présence du libellé dans les tests.

**Axes non exercés** : le reste de la fiche (D1 à D5, ACs, tâches 1 à 9, § Manuel et notes de version) hors des corrections V2-1 à V2-7 ; les autres catalogues (DE/IT/EN) pour le libellé ; le contenu du manuel (non relu à cette passe, rien n'y étant corrigé) ; tout test lancé.

**Suite** : aucun finding au-dessus de LOW : la Review Iteration Rule est satisfaite pour cette lentille, la boucle se ferme. Statut passé à **`ready-for-dev`** (fiche et `sprint-status.yaml`, ligne 1398).

## Dev Agent Record

*2026-12-01, `bmad-dev-story`, Sonnet 5.5. Branche `story/73-1b-reponses-perdues-lot-et-piece`, partie de `main` à jour (`0865ab9f7`, qui porte #1805). Journaux : `/home/gcorbaz/devel/kesh-gate-logs/e73/73-1b/` (le dossier demandé par l'orchestrateur ; la fiche citait `e733/`).*

### Ce qui a été fait

- **#1356 (D4)** — `routes/(app)/payment-batches/+page.svelte` : état `saisie | en-vol | fige` porté par la page ; `submit` commence par `if (etat !== 'saisie') return` (garde synchrone, avant tout `await`). L'issue inconnue se juge sur le seul échec de `createPaymentBatch` (`isSettlementOutcomeUnknown`, réemployé tel quel) : écran **figé** (`<fieldset disabled>` autour des champs, bouton « Créer le lot » inactif), `reload()` lancé sans attente et son échec attrapé ; avis `payment-batch-unknown-outcome` et bouton `payment-batch-resume-entry` **hors du fieldset**. La reprise ne fait que repasser en `saisie` (sélection, compte et date gardés, rien envoyé). Un refus 4xx reste `formError`. Un lot créé dont la relecture échoue : résultat affiché, jamais figé ; **choix du développeur** : l'échec de `reload()` / `loadOpenInvoices()` après un succès se dit par `formError` s'il s'agit d'une `ApiError`, se tait sinon. `payment-batch-helpers.ts` non touché.
- **#1404 (D5)** — `GET /api/v1/imported-supplier-invoices/{id}` : `services::pieces::lire_entiere` (exigence `EXIGENCE_LISTER`, société, `find_by_id_scoped`, `None` → `ImportedInvoiceNotFound`), handler `get_imported`, route dans `comptable_routes` à côté de la liste. Client : `getImported(id, call?)`. `new/+page.svelte` : `relireApresRefus` fait **un** `getImported(id, { retry: false })` (`to_complete` → `pending`, `completed` avec facture → `completed`, sans facture → `unknown`, `discarded` ou 404 `IMPORTED_INVOICE_NOT_FOUND` → `gone`, tout autre échec lève) ; le montage enveloppe la lecture (404 → `gone`) dans le `Promise.all`, `-1` → `documentGone` sans requête, statut vérifié. En-têtes réécrits.
- **Gardes** (même commit) : `services_motif.rs` (`HANDLERS_MIGRES` + `SITES_NON_RESOLUS` `9, 12` → `10, 13`, rouge au départ de la modification), `mcp_gardes_lexicales.rs::mcp_sans_fichier` (motif + cas rouge factice), `services_rollout.rs::ac_b1_pieces_refus_controle_positif_lecture_seule` (refus avant lecture pour toutes les portées sauf `DocumentsRead`, témoin, Consultation refusé, Comptable et Admin servis), tableau du rollout de `services/mod.rs`, en-tête de `routes/imported_supplier_invoices.rs`.
- **i18n ×4** : `payment-batches-unknown-outcome`, `payment-batches-resume-entry`. Compteurs relevés par la garde, non additionnés : `sitesTotal` 4071 → 4073, `CLES_RELEVEES` (domaine `payment-batches-`, `PREFIXES` du test des replis, l. 57 ; R1-8) 481 → 483.
- **Manuel** : § *Paiements par fichier pain.001* (`user-manual.tex`), paragraphe « Réponse perdue » ; `.tex` seul, PDF non régénérés. **`docs/api-external.md`** : l'entrée de la route (« depuis la v0.23.0 », numéro à confirmer au tag). `README.md` : rien (Epic 73 non clos).
- **Test de la route** : placé dans `inbox_import_e2e.rs` (`get_imported_by_id_returns_the_document_or_404`, choix de la P2 : DRY, helpers `setup` / `other_company_jwt` / `seed_staging` réemployés), non dans un binaire neuf ; la forme est comparée à l'élément de la liste (`assert_eq!`), le code `IMPORTED_INVOICE_NOT_FOUND` se lit dans le corps. **E2E** : `payment-batches.spec.ts`, un test (`page.route` : le serveur crée le lot, la réponse est coupée), les captures 7 et 8.

### Tests rouges avant correctif (journaux `rouge-*.log`)

`rouge-1356.log` : 5 tests de la page des lots rouges sur `0e1b8681c` (AC6, AC7, 4xx, AC7bis, relecture figée — AC7bis rougit ici par l'absence du `fieldset`, non par un figement : il ne prouve que par M14) ; `rouge-1404-front.log` : 23 tests rouges (client, page de complétion) ; `rouge-1404.log` : la route absente rend 404 pour 200 (`left: 404, right: 200`).

### Inventaire de `new-page.test.ts` (ancien test → nouveau)

Le fichier passe de 17 `it(` + l'`it.each` (19 tests) à 22 tests ; `listImportedMock` devient `getImportedMock` (renommage), et un `listImportedMock` neuf ne sert qu'à prouver qu'il n'est **jamais appelé**.

| Ancien (ligne de la fiche) | Nouveau |
|---|---|
| l. 120 sans document | idem, + `getImported` et `listImported` jamais appelés |
| l. 128 montage d'un document | « UN `getImported`, `listImported` jamais appelé (#1404, M11/M16) » |
| l. 138 `it.each` (`document=99`, `document=abc`) | scindé : 404 → `documentGone`, jamais `loadError` ; paramètre illisible → `documentGone`, **aucune requête** ; + `it.each` `completed` / `discarded` → `documentGone` (M13) |
| l. 151 chargement puis erreur | « 500 → `loadError` » |
| l. 166, 178 propositions | `getImported` rend le document seul |
| l. 199 complétion réussie | idem |
| l. 227 Consultation | + `getImported` non appelé |
| l. 279 `IMPORT_NOT_PENDING_COMPLETION` → E9 | un seul appel `[7, { retry: false }]`, liste jamais appelée |
| l. 305 issue inconnue, complété → E9 | idem, un seul `getImported` |
| l. 315 `to_complete` → E7 | `getImported` rend `to_complete` |
| l. 324 retiré → E7 | `it.each` : 404 **et** `discarded` |
| l. 334, 343 complété sans facture → E6 | `getImported` rend le document sans `supplierInvoiceId` / sans le champ |
| l. 357 relecture en échec → E6 | idem (500) |
| l. 366 doublon → aucune relecture | idem |
| l. 384 E8 en attente | + `listImported` jamais appelé |
| l. 394 chaîne V4-3 | un `getImported` par relecture |

### Mutations (journaux `mut/`, chacune restaurée par `git checkout` puis `touch`, arbre propre contrôlé)

M7 (serveur, `ALREADY_IN_GENERATED_BATCH` neutralisé) : les deux tests de `payment_batches_repository` rougissent. M8 : AC6 et AC7. M9 : AC7 et « figé, relecture en échec ». M10 (`FIND_BY_ID_SQL` sans filtre de société, par `AND ? > 0` pour garder le nombre de paramètres) : `get_imported_by_id_returns_the_document_or_404` rougit. M11 : sept tests (rejouée avec l'import de `listImported`, sans quoi la mutation aurait pu rougir par `ReferenceError`). M12 : « retiré (discarded) ». M13 : les deux cas `completed` / `discarded` du montage. M14 (rejouée fidèlement : `await reload()` déplacé dans le `try` de l'envoi ; ma première version, qui ajoutait un second appel, était infidèle et a été écartée) : AC7bis. M15 : `mcp_sans_fichier`. M16 : « document inconnu (404) … jamais `loadError` ». M17 : AC7. **Toutes tuées.**

### Gates qui ont tourné (voie `flock … mem-guard`, jamais gate-ci ni E2E complet)

- `cargo fmt --all -- --check` : propre. `cargo clippy --workspace --all-targets -- -D warnings` : propre (`clippy.log`).
- `cargo nextest` ciblé : `services_motif`, `mcp_gardes_lexicales`, `services_rollout` et `inbox_import_e2e::get_imported_by_id…` : **79 tests, 79 verts** (`vert-1404.log`) ; `payment_batches_repository` et `inbox_import_e2e` en entier (dernier commit de code `263b5a163`) : **76 tests, 76 verts** (`vert-binaires.log`).
- `npm run check` : 0 erreur, 30 avertissements (aucun dans les fichiers touchés). `npm run lint-i18n-ownership` : PASS. **Vitest complet** : 346 fichiers, 6103 tests, **2 rouges** — les deux compteurs i18n ci-dessus, corrigés ; **le Vitest complet n'a pas été rejoué en entier après ce correctif**, seuls `i18n-keys.test.ts` et `i18n-un-repli-par-cle.test.ts` l'ont été (15 verts). `npm run build` : réussi.
- **E2E** : seule `payment-batches.spec.ts`, sur le port 3733 et `kesh_e2e_733` : **2 passés** (`e2e-payment-batches.log`) ; backend arrêté par son PID (`e2e-pid.txt`). Pas d'E2E complet (l'orchestrateur).
- **Grep du symptôme** : `listImported\(` ne reste que dans `supplier-invoices/import/+page.svelte` et `AttachDocumentPicker.svelte` (les deux sites qui veulent la liste) ; `if (saving)` : aucun site de production.

### Recette visuelle (AC12), thème clair, base jetable `kesh_e2e_733`

`/home/gcorbaz/devel/kesh-gate-logs/e73/73-1b/captures/` : `73-1b-7-lot-avis-fige.png` (avis lu, bouton de reprise actif, case et bouton « Créer le lot » grisés, lot #2 apparu dans la liste relue) ; `73-1b-8-lot-apres-verification.png` (avis disparu, sélection gardée, saisie rendue). Les deux images ont été regardées.

### Reste à faire / à signaler

- Le gate complet, `gate-ci.sh`, l'E2E complet et la revue de code : à l'orchestrateur.
- Étiquette de #1356 (« un second lot est créé ») à nuancer au compte rendu de la PR : le second lot n'est pas atteignable (serveur), le correctif est la garde synchrone et l'avis. L'E2E le montre : le renvoi après reprise rend « Déjà dans un lot créé ».
- Revue d'intégration avec la `73-1c` (#986), non la `73-1a` : c'est elle qui étend `RefusalNotice.kind` (`already-saved`, `not-draft`, `changed`) et généralise E9 par `kind` (V1-12, R1-9) ; elle cite `new/+page.svelte:167-186`, lignes que la 73-1b déplace ; à relire aussi : `sitesTotal`, catalogues, `sprint-status.yaml`.
- Le numéro « v0.23.0 » de `api-external.md` et du manuel est à confirmer au tag.
- **Limite assumée (R1-6)** : après un `TIMEOUT` de 30 s, la relecture de la liste part aussitôt ; si le serveur n'a pas encore validé son `COMMIT`, le lot manque dans la liste relue, sans dommage comptable (le `FOR UPDATE` puis `ALREADY_IN_GENERATED_BATCH` empêchent un second lot sur les mêmes factures). Le manuel dit de recharger la page dans ce cas.

## Change Log

- 2026-12-01 — fiche rédigée (Sonnet 5.5) dans la mère `73-1-reponses-perdues.md`, `drafted`. Constats relus à `cf05d21f1` ; motif retenu : la table d'états d'issue inconnue de la 48-12b, sans mécanisme neuf, et une seule route de lecture.
- 2026-12-01 — fille de la 73-1, `drafted` : lot B de la mère (#1356, #1404), quatre à cinq modules ; texte repris à l'identique de la mère, hors les parties du lot A. Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
- 2026-12-01 — validation P1 (Opus 5.5, complète, contexte frais) : 12 findings (0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW), tous remédiés dans la fiche (§ *Validation P1*) : portée du `catch` et transitions de D4, montage par `getImported` hors `Promise.all` avec contrôle du statut, service renommé `lire_entiere` et trois gardes nommées, inventaire des dix-sept tests de `new-page.test.ts` à réécrire ; AC7bis, mutations M13 à M15 ajoutées ; #1404 reclassé P3 dans la fiche (lu sur GitHub). Statut maintenu `drafted` : passe P2 complète sur Sonnet à lancer.
- 2026-12-01 — validation P2 (Sonnet 5.5, complète, contexte frais) : 7 findings (0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW), tous remédiés (§ *Validation P2*) : inventaire de `new-page.test.ts` recompté (`it.each` de la l. 138 omis, l. 227 en trop), reprise hors du `fieldset`, M8 réécrite, M16 et M17 ajoutées, M10 localisée, libellé « Déjà dans un lot créé », clés de la tâche 9. Tendance P1 0/0/5/7, P2 0/0/1/6. Statut maintenu `drafted` : passe P3 (Opus) à lancer.
- 2026-12-01 — validation P3 (Haiku 5.5, ciblée sur `eace4b6bd`, contexte frais, lentille « exactitude des corrections au code ») : 0 finding (0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW) ; V2-1 (17 blocs lisant `listImportedMock`, `it.each` l. 138, l. 227 non lisant), libellé « Déjà dans un lot créé », `FIND_BY_ID_SQL` (`imported_supplier_invoices.rs:29-30`) et placement de la reprise (la page n'a pas encore de `fieldset`, prescription D4) vérifiés. Statut passé à `ready-for-dev` (fiche et `sprint-status.yaml`). Tendance P1 0/0/5/7, P2 0/0/1/6, P3 0/0/0/0.
- 2026-12-01 — développement (`bmad-dev-story`, Sonnet 5.5) : #1356 (page des lots figée après une réponse perdue, garde synchrone) et #1404 (route `GET /imported-supplier-invoices/{id}`, `getImported`, relecture et montage par identifiant) ; tests rouges d'abord, onze mutations tuées, gates ciblés verts (voir § Dev Agent Record, qui dit ce qui n'a pas tourné). Statut passé à `review` (fiche et `sprint-status.yaml`).
