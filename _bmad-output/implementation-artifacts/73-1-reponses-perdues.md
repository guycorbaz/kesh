# Story 73-1 : Réponses perdues et conflits de version — comptes bancaires, brouillon fournisseur, lot de paiement, relecture d'un document (#984, #986, #1356, #1404)

Status: split

<!-- FICHE MÈRE, statut `split` (2026-12-01) : découpée en `73-1a-reponses-perdues-ecrans.md` (lot A : #984, #986 ; `features/bank-accounts`, `features/supplier-invoices`, `kesh-i18n` ; port 3731, bases `kesh_731` et `kesh_e2e_731`) et `73-1b-reponses-perdues-lot-et-piece.md` (lot B : #1356, #1404 ; `features/payment-batches`, `features/imported-supplier-invoices`, `kesh-api`, `kesh-i18n` ; port 3733, bases `kesh_733` et `kesh_e2e_733`) par la règle de splitting préventif (six modules, au-dessus de la borne de cinq) ; découpage décidé par l'orchestrateur, signal déclaré au Project Lead. Seules les filles se développent ; ce texte reste pour l'historique. Clé `sprint-status.yaml` : `73-1-reponses-perdues`. -->

*Fiche rédigée le 2026-12-01 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-73-1-reponses-perdues`, branche `story/73-1-reponses-perdues`, partie de `main` à **`cf05d21f1`**. **Tout le code cité est lu à `cf05d21f1`** (la branche porte en plus le seul commit `5f0785eb4`, qui ouvre l'Epic 73 : aucun fichier de code). Epic : `epic-73-corrections-suite.md`, release visée : celle du vendredi 2026-12-04 si prête au point du jeudi soir, sinon la release intermédiaire suivante. **Aucune migration.** Ressources réservées : port **3731**, bases **`kesh_731`** et **`kesh_e2e_731`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e731/`.*

## Déclaration de découpage (règle de splitting préventif)

La story, telle que demandée, touche **six modules de production** : `features/bank-accounts` (et sa route), `features/supplier-invoices` (et ses routes `edit` et `new`), `features/payment-batches` (et sa route), `features/imported-supplier-invoices`, le crate `kesh-api`, le crate `kesh-i18n` — plus le manuel français. **Six est au-dessus de la borne de cinq.** Aucun cycle de dépendance ne justifie une dérogation : le découpage est **déclaré au Project Lead**, qui tranche.

| Lot | Issues | Modules de production | Nombre |
|---|---|---|---|
| **A — conflit de version** | #984, #986 | `features/bank-accounts`, `features/supplier-invoices`, `kesh-i18n` | 3 |
| **B — issue inconnue** | #1356, #1404 | `features/payment-batches`, `features/imported-supplier-invoices` (avec la route `supplier-invoices/new`, du domaine `supplier-invoices`), `kesh-api`, `kesh-i18n` | 4 à 5 |

Les deux lots **ne partagent aucun fichier** hors les quatre catalogues i18n (chacun dans son bloc de clés) et le manuel français (sections distinctes). Proposition : deux stories **73-1a** (lot A) et **73-1b** (lot B), indépendantes, parallélisables ; la présente fiche porte les deux lots, **étiquetés**, pour qu'on la coupe sans réécriture. Si le Project Lead maintient une story unique, c'est une dérogation à écrire (section « Dérogation règle de splitting »), non décidée ici.

## Story

En tant que comptable de Kesh, quand la réponse à un envoi se perd ou qu'un collègue a modifié l'enregistrement entre-temps, je veux que l'écran relise ce qui est enregistré, me le montre et ne remplace ni ne double jamais rien sans que je l'aie vu, pour que mon second clic ne produise ni écrasement muet, ni faux échec, ni second lot.

## Le motif commun — ce qui existe déjà, et que la story applique

Recherche faite (clé d'idempotence, jeton de version, relecture après issue inconnue, garde contre le double envoi) :

| Brique existante | Où | Rôle | Emploi dans la story |
|---|---|---|---|
| **Comparateur à trois voies** `companyEditConflict` (+ `conflictNotice`, `sameBlockValues`, `adoptionDecision`) et l'avis `CompanyConflictNotice.svelte` | `frontend/src/lib/features/settings/company-conflict.ts` (l. 1-198), `CompanyConflictNotice.svelte` (l. 1-76), **générique en `K extends string`** ; branché en `settings/+page.svelte:142` | Story 34-6 (#953) : après un 409, relire, fusionner les champs non touchés, montrer ce qui a changé, dire « déjà enregistré » | **#984** (comptes bancaires) : même règle, importée telle quelle ; l'issue dit « comme le fait la 34-6 pour la société » |
| **`isUnknownOutcome` / `isSettlementOutcomeUnknown`** | `frontend/src/lib/shared/utils/unknown-outcome.ts:27-34`, `:60-63` | Reconnaît une réponse perdue (timeout, coupure, 502/504, tout 5xx) | **#1356**, **#1404** |
| **Table d'états d'envoi figeant l'écran après une issue inconnue** (état « J6 », « E6 » : avis, lien de vérification, bouton « J'ai vérifié, … reprendre la saisie ») | `journal-entries/entry-submit-state.ts` (`stateAfterRejection`, l. 130-146) ; `supplier-invoices/supplier-invoice-form.ts:523-640` et `SupplierInvoiceForm.svelte:582-615`, `:1214-1262` | Stories 48-12b (#975, #985) et 53-1a/b : aucun renvoi à l'aveugle | **#1356** (lot de paiement) |
| **Crochet de relecture `onRefusal`** → `RefusalNotice` | `supplier-invoice-form.ts:666-669`, `SupplierInvoiceForm.svelte:161`, `:582-596` ; employé par `supplier-invoices/new/+page.svelte:167-186` | Relit l'enregistrement avant que la table d'états ne décide | **#986** (page d'édition : brancher le même crochet) ; **#1404** (le remplacer par une lecture ciblée) |
| **`refreshAfterVersionConflict`** | `bank-accounts/+page.svelte:937-939` | Un 409 relit la liste ; employé par la clôture et la réouverture, **pas** par l'archivage ni la modification | **#984** (l'étendre aux deux gestes qui l'oublient) |
| Refus serveur d'une facture déjà dans un lot `generated` (`ALREADY_IN_GENERATED_BATCH`) | `kesh-db/src/repositories/payment_batches.rs:444-455` (sous `FOR UPDATE`, l. 422) | Dernier filet contre un second lot sur les mêmes factures | **#1356** (le test le fige ; il ne se modifie pas) |

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), **hors de cette story** (déclaré, non traité). La story n'invente donc **aucun mécanisme neuf** : elle branche les quatre écrans sur les briques ci-dessus et ajoute **une seule** route de lecture (#1404).

## Constats relus au code (`cf05d21f1`)

Chaque issue a été vérifiée **avant** d'être retenue : aucune n'est déjà corrigée (`gh issue view N --state`, tous quatre `OPEN` ; `git log` de chaque fichier cité : aucun commit postérieur aux releases d'où viennent les constats). **Deux issues décrivent un code qui a bougé** : la lecture suivante fait foi, non le texte des issues.

### #984 — comptes bancaires, modification et archivage : **encore présente, sous une autre forme**

- `routes/(app)/bank-accounts/+page.svelte:802-861` (`submitUpdateFull`) : la version envoyée est `formVersion` (l. 820, 832, 842), **posée une fois** à l'ouverture (`openEditFull`, l. 618) et jamais plus ; le `catch` (l. 855-857) n'écrit que `formError = errorMessageOf(err)` et **ne relit rien**. **Conséquence au code actuel** : après un 409, le second clic renvoie **la même version périmée** et rend un 409 à chaque fois — une **boucle** sans issue, qui ne montre jamais ce qui a changé et ne se défait qu'en fermant le formulaire (la saisie est perdue). Le scénario d'écrasement de l'issue (« relit la liste, puis envoie avec la version fraîche ») décrivait l'état de `d2260575` ; il ne se produit plus par ce chemin, mais **le défaut visible demeure** : aucune relecture, aucun affichage, aucun moyen de reprendre sans tout perdre. Un second clic après une réponse perdue (le `PUT` est passé) tombe dans la même boucle et annonce « modifié entre-temps » d'une modification qui est la sienne (même mécanisme que #986).
- `bank-accounts/+page.svelte:863-882` (`confirmArchive`) : lit `ba.version` de la liste (l. 868), annonce l'échec par un toast (l. 877) et **ne relit pas** sur 409 (`refreshAfterVersionConflict` n'y est pas appelé, contrairement à `confirmClose` l. 903-905 et `confirmReopen` l. 922-924). La liste reste périmée : le clic suivant rend le même 409 (« V1-6 » de la fiche 48-12).
- Comparateur disponible, jamais appelé ici : `settings/+page.svelte:142`.
- **Pas de `GET /bank-accounts/{id}`** (`lib.rs:1174-1178` : `PATCH`, `PUT`, `DELETE` seulement) : la relecture passe par `reload()` (l. 288-325, `listBankAccounts`), qui existe et suffit (liste courte, bornée par société).

### #986 — édition d'un brouillon fournisseur après une réponse perdue : **encore présente**

- `routes/(app)/supplier-invoices/[id]/edit/+page.svelte:129-134` (`save`) : `updateSupplierInvoice(id, { ...req, version: invoice.version })` ; `invoice` est lu **une fois** au montage, jamais relu. Après un `PUT` réussi dont la réponse est perdue, le formulaire passe en **E6** (`SupplierInvoiceForm.svelte:582-615`, l. 1214-1262 : « Vérifiez… ; si oui, rechargez cette page avant de modifier encore » ; bouton « J'ai vérifié, elle n'a pas été enregistrée — reprendre la saisie »). Un utilisateur qui reprend **sans recharger** renvoie la version d'avant : **`409 OPTIMISTIC_LOCK_CONFLICT`** (`supplier_invoices.rs`, `lock_draft_in_tx`), rendu par `describeSubmitError` (`supplier-invoice-form.ts:440-448`) comme « modifiée entre-temps : rechargez la page, puis refaites votre correction » — **faux** quand la modification enregistrée est précisément la sienne, et « recharger » **fait perdre la saisie**. Aucune relecture n'a lieu : la page d'édition ne passe pas `onRefusal` (seule la page de complétion le fait, `new/+page.svelte:248`).
- `RefusalNotice.kind` (`supplier-invoice-form.ts:667`) ne connaît que `completed | pending | gone | unknown` : il faut deux issues de plus (`already-saved`, `changed`).
- Mise en garde héritée de la fiche 48-12 (« Reportés à la 0.21.0 », findings **V6-1 à V6-6** de `kesh-gate-logs/e4812/validation-p6.md`, 0/1/2/3, « recycle ») : la conception d'un conflit **à trois voies** sur un brouillon à lignes a produit trois défauts hauts successifs. La présente fiche **n'en reprend pas la conception** : voir D3.

### #1356 — lot de paiement : **partiellement corrigée côté serveur, encore présente à l'écran**

- `routes/(app)/payment-batches/+page.svelte:106-133` (`submit`) : `saving = true` (l. 117) ; `createPaymentBatch` (l. 119) ; `catch` : `if (isApiError(err)) formError = err.message` (l. 128-129) — **aucune distinction d'une issue inconnue**, aucune relecture du lot, aucun avertissement ; la fonction ne commence par aucun `if (saving) return` : le bouton est `disabled={saving}` (l. 214) mais le formulaire se soumet aussi par Entrée (`onsubmit`, l. 159-162) tant qu'un rendu n'a pas désactivé le bouton.
- **Le « second lot sur les mêmes factures » est déjà refusé par le serveur** : `payment_batches.rs:422` verrouille la facture (`FOR UPDATE`), `:444-455` refuse `ALREADY_IN_GENERATED_BATCH` pour une facture déjà dans un lot `generated`, et le handler (`routes/payment_batches.rs:195-240`) rend 200 avec `failed[]` (§ Pattern batch). Le test existe (`kesh-db/tests/payment_batches_repository.rs`). **Reste à l'écran** : après une réponse perdue, l'utilisateur ne sait pas si le lot existe ; son second clic montre « Factures non incluses : déjà dans un lot » sans lien vers le lot qu'il n'a jamais vu, et rien ne l'invite à vérifier. Le risque « payer deux fois » vient de ce que l'utilisateur **recompose** un lot de factures **différentes** par prudence, ou en crée un autre après annulation du premier sans vérifier — d'où l'avis d'issue inconnue.
- Étiquette de l'issue (« un second lot est créé ») à **nuancer** dans le compte rendu de la story : la création du second lot sur les mêmes factures n'est pas atteignable ; le défaut qui reste est l'absence de relecture et de garde synchrone.

### #1404 — relecture d'un document après une issue inconnue : **encore présente**

- `routes/(app)/supplier-invoices/new/+page.svelte:167-186` (`relireApresRefus`) : `listImported('to_complete', { retry: false })` (l. 172), puis, si le document n'y est plus, `listImported('completed', { retry: false })` (l. 174) — **toute** la liste des documents complétés, filtrée côté client (`find`, l. 175). Le coût croît avec l'historique. **Même symptôme au montage** : `new/+page.svelte:118` lit `listImported('to_complete')` entière pour retrouver un seul document (`find`, l. 127) — à traiter dans la même story (grep du symptôme).
- Le serveur n'offre que la liste (`lib.rs:818-821`, `list_imported` ; `services/pieces.rs:153-170`, `lister_tout`) : **aucune route de lecture par identifiant**. Le dépôt la porte déjà : `kesh-db/src/repositories/imported_supplier_invoices.rs:120-132` (`find_by_id_scoped`, scopée société).
- Autres sites de `listImported` (conservés, ils veulent la liste) : `supplier-invoices/import/+page.svelte`, `AttachDocumentPicker.svelte`.

## Décisions

- **D1 (#984, modification) — la règle de la 34-6, importée, non copiée.** `submitUpdateFull` appelle `companyEditConflict` (générique) sur les champs du formulaire : `base` = copie des valeurs à l'ouverture (`openEditFull`), `stored` = le compte relu (`reload()` puis recherche par `id`), `input` = la saisie. Issues, comme à la 34-6 : `already-saved` (le compte porte déjà la saisie : le formulaire se ferme sur « déjà enregistré », sans renvoi) ; `unchanged`/fusion (les champs non touchés reprennent la valeur relue, `formVersion` prend la version fraîche, avis « rechargées, vérifiez puis enregistrez ») ; `changed` (la valeur enregistrée entre-temps s'affiche **sous le champ**, avis « enregistrer de nouveau remplacera », `formVersion` fraîche). **Le second clic ne part qu'après cet affichage.** Le compte disparu de la liste (archivé, clos ailleurs) est refermé par `closeOrphanMode` (existant). Les champs comparés : nom, description, IBAN, QR-IBAN, compte lié, principal, quatre chiffres de la carte, paramètres PayPal/Wise/Stripe selon le cas, **sous la forme que le serveur range** (`trim`, vide ⇔ `null`, IBAN sans espaces). Le comparateur et l'avis (`CompanyConflictNotice`) restent dans `features/settings` : **pas de renommage** dans cette story (il toucherait un septième module) ; le renommage en `edit-conflict` est une dette LOW à ouvrir en issue **si** le Project Lead le veut.
- **D2 (#984, archivage) — relire, sans autre règle.** `confirmArchive` appelle `refreshAfterVersionConflict(err)` dans son `catch` (comme `confirmClose`/`confirmReopen`) ; la version vient de la liste relue au clic suivant. Le message reste affiché, dans le dialogue d'archivage plutôt qu'en toast qui disparaît (comme la clôture : `closeError`).
- **D3 (#986) — relire, juger **deux** cas, montrer ; pas de fusion à trois voies.** La page d'édition passe `onRefusal` au formulaire. Sur `OPTIMISTIC_LOCK_CONFLICT` (et seulement lui ; l'issue inconnue garde l'avis E6 existant), elle relit la facture (`getSupplierInvoice`) puis juge, par une **fonction pure** `sameSupplierInvoiceInput(stored, sent)` de `supplier-invoice-form.ts` (comparaison **sous la forme que le serveur range** : montants et taux en décimal `Big.eq`, dates, trim, chaîne vide ⇔ `null`, lignes **dans l'ordre**) :
  1. **la facture n'est plus un brouillon** → `RefusalNotice` « n'est plus un brouillon », lien vers la fiche (la saisie reste affichée, rien n'est renvoyé) ;
  2. **le brouillon enregistré égale la saisie envoyée** → `already-saved` : avis « Votre modification est déjà enregistrée », lien vers la fiche, formulaire figé (comme E9), **aucun renvoi** ;
  3. **sinon** → `changed` : l'avis dit « modifiée entre-temps par quelqu'un d'autre », **liste les champs d'en-tête qui diffèrent avec leur valeur enregistrée** (et le nombre de lignes enregistrées si elle diffère) ; la page **adopte la version fraîche** pour le clic suivant ; **la saisie n'est jamais remplacée** (aucun « reprendre la version enregistrée » destructif : l'utilisateur recharge de lui-même la fiche s'il veut la perdre). Le clic suivant remplace, **sciemment**.
  *Motif du choix* : deux comparaisons simples, sans base ni fusion de lignes, ferment le faux échec sans rouvrir les défauts V6-1 à V6-6 de la 48-12 (qui venaient de la base remise à `stored`, de la source du « garder » et d'un bouton destructif). Le texte `supplier-invoices-err-stale` (« rechargez la page… ») ne s'affiche plus après relecture réussie ; il reste le **repli** quand la relecture elle-même échoue.
- **D4 (#1356) — garde synchrone, issue inconnue, relecture de la liste.** `submit` commence par `if (saving) return` (la garde se lit avant tout `await`) ; sur `isSettlementOutcomeUnknown(err)` l'écran **se fige** (sélection et bouton inactifs), **relit la liste des lots** (`reload()`, qui montre le lot s'il existe), affiche un avis « Le lot a peut-être été créé : vérifiez dans la liste ci-dessous avant de recommencer » et un bouton « J'ai vérifié, il n'existe pas — reprendre la saisie » (même forme que E6/J6, mêmes `data-testid` suffixés `payment-batch-…`). Tout autre refus (4xx lisible) reste l'erreur ordinaire. Le serveur n'est **pas** modifié (le test d'`ALREADY_IN_GENERATED_BATCH` est figé, non remplacé). La table d'états est locale à l'écran (trois états : saisie, figé, enregistré) : **pas** d'extraction dans un module partagé.
- **D5 (#1404) — une lecture par identifiant.** Nouvelle route `GET /api/v1/imported-supplier-invoices/{id}` (**Comptable+**, montée avec la liste dans `comptable_routes`, **sans corps ni écriture**), rendant **la même forme** qu'un élément de la liste ; `404 IMPORTED_INVOICE_NOT_FOUND` pour un identifiant inconnu **ou d'une autre société** (anti-IDOR, comme `discard`). Elle passe par `services::pieces` (nouvelle fonction `lire`, `EXIGENCE_LISTER`, société d'abord puis lecture par `find_by_id_scoped`), non par un accès direct au dépôt, comme la liste (32-9b) ; **aucun outil MCP** n'est ajouté (la route est pour l'écran). Côté frontend, `getImported(id)` remplace les **deux** lectures de liste de `new/+page.svelte` : `relireApresRefus` (`to_complete` → `pending` ; `completed` avec `supplierInvoiceId` numérique → `completed` ; `404` ou `discarded` → `gone` ; `completed` sans facture → `unknown`) et le montage (document trouvé en `to_complete` sinon `documentGone`). `docs/api-external.md` documente la route (ajout : `c`, **sans nouvelle version de l'API**).
- **D6 — rien au serveur pour #984, #986, #1356.** Les trois se règlent à l'écran avec les briques existantes ; seul #1404 ajoute une route.
- **D7 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration), #1354, #1355, #1357 à #1361, #1365 à #1373 (autres sites du même symptôme, issues propres : la 48-12 les a inventoriés). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.

## Critères d'acceptation

**Lot A — conflit de version**

1. **AC1 (#984).** Sur 409 à la modification d'un compte, l'écran relit la liste, **ne renvoie rien**, affiche sous chaque champ en conflit la valeur enregistrée entre-temps, reprend les champs non touchés, et le clic suivant part avec la **version fraîche** (l'ancien comportement — même version périmée, 409 en boucle — disparaît).
2. **AC2 (#984).** Si le compte porte déjà la saisie (réponse perdue), l'écran se ferme sur « déjà enregistré », sans second `PUT`.
3. **AC3 (#984).** Un 409 à l'archivage relit la liste ; le clic suivant part avec la version relue ; le compte devenu absent referme le dialogue avec le message existant.
4. **AC4 (#986).** Sur 409 à l'édition d'un brouillon, la page relit la facture ; saisie égale à l'enregistré → avis « déjà enregistrée » + lien, **aucun renvoi** ; facture plus brouillon → avis dédié ; sinon avis « modifiée entre-temps » qui **nomme les champs et valeurs enregistrés**, saisie conservée, version fraîche adoptée.
5. **AC5 (#986).** `err-stale` (« rechargez ») ne s'affiche plus qu'en repli, si la relecture échoue elle-même ; une relecture en échec ne perd pas la saisie.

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

Les tests s'écrivent **avant** le correctif et **rougissent sur `cf05d21f1`** (journal de chaque rouge dans `e731/`).

| Test | Issue | Rouge parce que… |
|---|---|---|
| `bank-accounts-page.test.ts` (étendu ; ou nouveau `bank-accounts-conflict-page.test.ts`) — « 409 à la modification : relit, affiche la valeur enregistrée, le second clic part avec la version fraîche » | #984 | aujourd'hui le catch ne relit rien (`+page.svelte:855-857`) et renvoie la version périmée |
| même fichier — « saisie déjà enregistrée : fermeture sans second PUT » ; « 409 à l'archivage : relit la liste » | #984 | `confirmArchive` n'appelle pas `refreshAfterVersionConflict` (l. 877) |
| `edit-page.test.ts` (existant, étendu) — « 409 puis saisie égale à l'enregistré : avis déjà enregistré, un seul PUT » ; « 409 puis valeurs différentes : avis nommant les champs, saisie intacte » ; « relecture en échec : repli `err-stale` » | #986 | la page d'édition ne passe pas `onRefusal`, le 409 rend « rechargez » |
| `supplier-invoice-form.test.ts` — table de `sameSupplierInvoiceInput` (`100.0000` ≡ `100`, `' x '` ≡ `'x'`, `''` ≡ `null`, lignes réordonnées ≠, ligne en plus ≠) | #986 | la fonction n'existe pas (rouge de compilation, puis rouge d'assertions) |
| `payment-batches-page.test.ts` (existant, étendu) — « deux `submit` synchrones : un seul appel » ; « issue inconnue : figé, liste relue, avis, aucun renvoi avant la reprise » ; « 400 : erreur ordinaire, formulaire modifiable » | #1356 | aucun garde, aucun état figé (`+page.svelte:106-133`) |
| `payment_batches_repository.rs` (existant) — vérifier qu'un test pose `ALREADY_IN_GENERATED_BATCH` à deux requêtes **successives** et à deux requêtes **simultanées** ; sinon l'ajouter | #1356 | vert dès le départ, **non rouge** : il **fige** le filet (la mutation M7 le fait rougir) |
| `imported_supplier_invoice_get_e2e.rs` (nouveau, kesh-api) — 200 sur un document `completed` de la société ; 404 autre société ; 404 inconnu ; 403 Consultation ; 401 | #1404 | la route n'existe pas (404 partout, 405 selon le routeur) |
| `new-page.test.ts` (existant, étendu) — « relecture après issue inconnue : un seul appel `getImported`, `listImported` jamais appelé » ; « montage avec `documentId` : idem » | #1404 | `relireApresRefus` et le montage lisent la liste (l. 118, 172, 174) |
| `imported-supplier-invoices.api.test.ts` — `getImported` : URL, 404 propagé | #1404 | la fonction n'existe pas |

**Mutations** (chacune doit être **tuée** ; journal `e731/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `submitUpdateFull` : retire la relecture après 409 (retour à `formError` seul) | AC1 |
| M2 | D1 : `formVersion` ne prend pas la version fraîche | AC1 (version du second `PUT`) |
| M3 | D1 : `already-saved` ne ferme pas, renvoie | AC2 |
| M4 | `confirmArchive` : retire `refreshAfterVersionConflict` | AC3 |
| M5 | D3 : `sameSupplierInvoiceInput` compare littéralement (`===` sur `"100.0000"`/`"100"`) | table de la fonction + AC4 |
| M6 | D3 : la branche `changed` remplace la saisie par la facture relue | AC4 (saisie intacte) |
| M7 | serveur : retire le refus `ALREADY_IN_GENERATED_BATCH` (`payment_batches.rs:444-455`) | AC8 |
| M8 | `submit` : retire `if (saving) return` | AC6 |
| M9 | D4 : une issue inconnue ne fige pas (retour à `formError`) | AC7 |
| M10 | D5 : la route lit sans filtre de société | AC9 (404 autre société) |
| M11 | D5 : `relireApresRefus` retombe sur `listImported('completed')` | AC10 |
| M12 | D5 : la route `discarded` se lit `to_complete` | AC10 (document écarté → `gone`) |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** (`listImported\(`, `OPTIMISTIC_LOCK_CONFLICT`, `refreshAfterVersionConflict`, `if (saving)`) sur tout le dépôt, **jetons** compris, avant la passe de revue.

## Tâches et modules

Cinq modules au plus **par lot** (voir la déclaration).

**Lot A** (modules : `features/bank-accounts` + route `bank-accounts`, `features/supplier-invoices` + route `supplier-invoices/[id]/edit`, `kesh-i18n`)
1. Tests rouges AC1-AC5 (Vitest) ; journaux de rouge.
2. `bank-accounts/+page.svelte` : D1 (copie `base`, jugement par `companyEditConflict`, avis par `CompanyConflictNotice`), D2.
3. `supplier-invoice-form.ts` : `sameSupplierInvoiceInput`, `RefusalNotice` étendu (`already-saved`, `changed`) ; `SupplierInvoiceForm.svelte` : rendu des deux avis (E9 pour `already-saved`) ; `edit/+page.svelte` : `onRefusal`, adoption de la version fraîche.
4. i18n ×4 (clés `bank-accounts-conflict-…`, `supplier-invoices-edit-conflict-…`) ; compteurs.

**Lot B** (modules : `features/payment-batches` + route, `features/imported-supplier-invoices` + route `supplier-invoices/new`, `kesh-api`, `kesh-i18n`)
5. Tests rouges AC6-AC10 (Vitest et `cargo nextest`).
6. `payment-batches/+page.svelte` : garde, états, relecture ; `payment-batch-helpers.ts` : pur, si l'état s'y range.
7. `kesh-api` : `services/pieces.rs` (`lire`), `routes/imported_supplier_invoices.rs` (handler), `lib.rs` (route), garde de routes `v1` si elle existe (`grep -rn "imported-supplier-invoices/{id}/discard" crates docs` : chaque site qui énumère les routes), `services/mod.rs` (tableau du rollout), `docs/api-external.md`.
8. `imported-supplier-invoices.api.ts` : `getImported` ; `new/+page.svelte` : les deux sites.
9. i18n ×4 (clés `payment-batches-unknown-outcome-…`).

**Communes** : manuel français, notes de version, `README.md` (Feuille de route : rien à changer tant que l'Epic 73 n'est pas clos — à vérifier), captures. Règle P6 (migrations) : sans objet, **aucune migration**.

## Recette visuelle (AC12)

Contrôles visibles touchés : avis de conflit sous les champs du formulaire d'un compte bancaire ; dialogue d'archivage (message de conflit) ; avis de la page d'édition d'un brouillon (trois états : déjà enregistrée, plus brouillon, modifiée entre-temps) ; avis figé et bouton de reprise de la page « Paiements fournisseurs ». Captures, thème clair, base de démonstration **jetable** `kesh_e2e_731` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e731/captures/` : (1) compte, 409 avec valeur enregistrée sous un champ ; (2) compte, « déjà enregistré » ; (3) archivage, 409 dans le dialogue ; (4) brouillon, « déjà enregistrée » ; (5) brouillon, « modifiée entre-temps » avec champs nommés ; (6) brouillon, « n'est plus un brouillon » ; (7) lot, avis figé après issue inconnue ; (8) lot, après « J'ai vérifié… ». Les 409 et les issues inconnues se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit ces écrans ; il se met à jour **dans la même story** (les PDF ne se commitent pas : `.tex` seul). Sites relus : `\subsection{Le brouillon~: modifier, valider, supprimer}` (`:2462`) — ajouter la relecture après un conflit (trois cas) ; `\subsection{Paiements par fichier pain.001}` (`:2855-2883`) — l'avis d'issue inconnue et la vérification dans la liste des lots ; `\section{Comptes bancaires}` (`:3156`) — le conflit à la modification et à l'archivage, **en renvoyant à la règle déjà écrite pour la société** (`:1740`, #953) plutôt que la recopier. **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Comptes bancaires : un conflit de version à la modification ou à l'archivage relit le compte et montre ce qui a changé au lieu de refuser sans fin (#984). Brouillon de facture fournisseur : après une réponse perdue, l'écran dit que la modification est déjà enregistrée au lieu d'annoncer un échec, et nomme ce qu'un autre a changé (#986). Paiements fournisseurs : après une réponse perdue, l'écran avertit et invite à vérifier la liste des lots avant de recommencer, et un double envoi du formulaire ne part plus deux fois (#1356). Complétion d'un document importé : la relecture après une réponse perdue lit le seul document concerné (#1404). » *Ajouté (API)* — « `GET /api/v1/imported-supplier-invoices/{id}` — lecture d'un document par identifiant (Comptable). Ajout sans effet sur les clients existants. » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3731** ; bases : **`kesh_731`** (gate), **`kesh_e2e_731`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e731/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 4).
- Gates : **ciblé** entre les passes (`cargo nextest run -E 'binary(imported_supplier_invoice_get_e2e)'` et `binary(payment_batches_repository)` ; Vitest des fichiers touchés), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : un seul parcours Playwright par lot au plus (conflit simulé par `route`), le reste en Vitest ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée).

## Change Log

- 2026-12-01 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `cf05d21f1` ; découpage déclaré (six modules de production, deux lots) ; motif retenu : le comparateur à trois voies de la 34-6, le crochet `onRefusal` et la table d'états d'issue inconnue de la 48-12b, sans mécanisme neuf. Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
- 2026-12-01 — **Signal de la règle de splitting préventif déclaré au Project Lead** : six modules de production (`features/bank-accounts`, `features/supplier-invoices`, `features/payment-batches`, `features/imported-supplier-invoices`, `kesh-api`, `kesh-i18n`), au-dessus de la borne de cinq ; aucun cycle de dépendance, donc pas de dérogation. Découpage décidé par l'orchestrateur selon les deux lots déjà étiquetés : **73-1a** (lot A, #984 et #986, trois modules, port 3731, bases `kesh_731` et `kesh_e2e_731`) et **73-1b** (lot B, #1356 et #1404, quatre à cinq modules, port 3733, bases `kesh_733` et `kesh_e2e_733`). Statut `split` ; les filles reprennent à l'identique constats, décisions, AC, tests, mutations, recette visuelle, manuel et notes de version de leur lot, sans renumérotation. Seules les filles se développent.
