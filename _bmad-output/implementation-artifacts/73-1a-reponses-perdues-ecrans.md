# Story 73-1a : Conflit de version relu et montré — comptes bancaires (modification, archivage) et brouillon fournisseur (#984, #986)

Status: drafted

<!-- Fille de `73-1-reponses-perdues.md` (découpée le 2026-12-01 : règle de splitting, six modules ; signal déclaré au Project Lead). Reprend le lot A de la mère. Épic : `planning-artifacts/epic-73-corrections-suite.md`. Clé `sprint-status.yaml` : `73-1a-reponses-perdues-ecrans`. Fiche sœur : `73-1b-reponses-perdues-lot-et-piece.md` (lot B). Les constats, décisions, critères, tests et mutations ci-dessous sont ceux de la mère, à l'identique ; la numérotation des AC, des décisions et des mutations de la mère est conservée (pas de renumérotation) pour que les renvois restent valables. -->

*Fiche mère rédigée le 2026-12-01 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-73-1-reponses-perdues`, branche `story/73-1-reponses-perdues`, partie de `main` à **`cf05d21f1`**. **Tout le code cité est lu à `cf05d21f1`** (la branche porte en plus le seul commit `5f0785eb4`, qui ouvre l'Epic 73 : aucun fichier de code). Epic : `epic-73-corrections-suite.md`, release visée : celle du vendredi 2026-12-04 si prête au point du jeudi soir, sinon la release intermédiaire suivante. **Aucune migration.** Ressources réservées à cette fille : port **3731**, bases **`kesh_731`** et **`kesh_e2e_731`**, journaux `/home/gcorbaz/devel/kesh-gate-logs/e731/`.*

## Story

En tant que comptable de Kesh, quand la réponse à un envoi se perd ou qu'un collègue a modifié l'enregistrement entre-temps, je veux que l'écran relise ce qui est enregistré, me le montre et ne remplace ni ne double jamais rien sans que je l'aie vu, pour que mon second clic ne produise ni écrasement muet, ni faux échec, ni second lot.

- Issues : [#984](https://github.com/guycorbaz/kesh/issues/984), [#986](https://github.com/guycorbaz/kesh/issues/986) (**P2**). **Aucune migration, aucun changement de l'API, aucune règle comptable.**
- Modules de production touchés : **trois** (`features/bank-accounts` et sa route, `features/supplier-invoices` et sa route `[id]/edit`, `kesh-i18n`) ; le manuel français ne compte pas. La règle de splitting (plus de cinq) n'est pas atteinte.

## Le motif commun — ce qui existe déjà, et que la story applique

Recherche faite (clé d'idempotence, jeton de version, relecture après issue inconnue, garde contre le double envoi) :

| Brique existante | Où | Rôle | Emploi dans la story |
|---|---|---|---|
| **Comparateur à trois voies** `companyEditConflict` (+ `conflictNotice`, `sameBlockValues`, `adoptionDecision`) et l'avis `CompanyConflictNotice.svelte` | `frontend/src/lib/features/settings/company-conflict.ts` (l. 1-198), `CompanyConflictNotice.svelte` (l. 1-76), **générique en `K extends string`** ; branché en `settings/+page.svelte:142` | Story 34-6 (#953) : après un 409, relire, fusionner les champs non touchés, montrer ce qui a changé, dire « déjà enregistré » | **#984** (comptes bancaires) : même règle, importée telle quelle ; l'issue dit « comme le fait la 34-6 pour la société » |
| **`isUnknownOutcome` / `isSettlementOutcomeUnknown`** | `frontend/src/lib/shared/utils/unknown-outcome.ts:27-34`, `:60-63` | Reconnaît une réponse perdue (timeout, coupure, 502/504, tout 5xx) | **#1356**, **#1404** (lot B) |
| **Table d'états d'envoi figeant l'écran après une issue inconnue** (état « J6 », « E6 » : avis, lien de vérification, bouton « J'ai vérifié, … reprendre la saisie ») | `journal-entries/entry-submit-state.ts` (`stateAfterRejection`, l. 130-146) ; `supplier-invoices/supplier-invoice-form.ts:523-640` et `SupplierInvoiceForm.svelte:582-615`, `:1214-1262` | Stories 48-12b (#975, #985) et 53-1a/b : aucun renvoi à l'aveugle | **#1356** (lot de paiement, lot B) |
| **Crochet de relecture `onRefusal`** → `RefusalNotice` | `supplier-invoice-form.ts:666-669`, `SupplierInvoiceForm.svelte:161`, `:582-596` ; employé par `supplier-invoices/new/+page.svelte:167-186` | Relit l'enregistrement avant que la table d'états ne décide | **#986** (page d'édition : brancher le même crochet) ; **#1404** (le remplacer par une lecture ciblée, lot B) |
| **`refreshAfterVersionConflict`** | `bank-accounts/+page.svelte:937-939` | Un 409 relit la liste ; employé par la clôture et la réouverture, **pas** par l'archivage ni la modification | **#984** (l'étendre aux deux gestes qui l'oublient) |
| Refus serveur d'une facture déjà dans un lot `generated` (`ALREADY_IN_GENERATED_BATCH`) | `kesh-db/src/repositories/payment_batches.rs:444-455` (sous `FOR UPDATE`, l. 422) | Dernier filet contre un second lot sur les mêmes factures | **#1356** (lot B ; le test le fige ; il ne se modifie pas) |

**Pas de clé d'idempotence durable** : elle reste l'issue #1362 (migration), **hors de cette story** (déclaré, non traité). La story n'invente donc **aucun mécanisme neuf** : elle branche les écrans de ce lot sur les briques ci-dessus (la seule route de lecture neuve, #1404, relève du lot B).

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

## Décisions

- **D1 (#984, modification) — la règle de la 34-6, importée, non copiée.** `submitUpdateFull` appelle `companyEditConflict` (générique) sur les champs du formulaire : `base` = copie des valeurs à l'ouverture (`openEditFull`), `stored` = le compte relu (`reload()` puis recherche par `id`), `input` = la saisie. Issues, comme à la 34-6 : `already-saved` (le compte porte déjà la saisie : le formulaire se ferme sur « déjà enregistré », sans renvoi) ; `unchanged`/fusion (les champs non touchés reprennent la valeur relue, `formVersion` prend la version fraîche, avis « rechargées, vérifiez puis enregistrez ») ; `changed` (la valeur enregistrée entre-temps s'affiche **sous le champ**, avis « enregistrer de nouveau remplacera », `formVersion` fraîche). **Le second clic ne part qu'après cet affichage.** Le compte disparu de la liste (archivé, clos ailleurs) est refermé par `closeOrphanMode` (existant). Les champs comparés : nom, description, IBAN, QR-IBAN, compte lié, principal, quatre chiffres de la carte, paramètres PayPal/Wise/Stripe selon le cas, **sous la forme que le serveur range** (`trim`, vide ⇔ `null`, IBAN sans espaces). Le comparateur et l'avis (`CompanyConflictNotice`) restent dans `features/settings` : **pas de renommage** dans cette story (il toucherait un septième module) ; le renommage en `edit-conflict` est une dette LOW à ouvrir en issue **si** le Project Lead le veut.
- **D2 (#984, archivage) — relire, sans autre règle.** `confirmArchive` appelle `refreshAfterVersionConflict(err)` dans son `catch` (comme `confirmClose`/`confirmReopen`) ; la version vient de la liste relue au clic suivant. Le message reste affiché, dans le dialogue d'archivage plutôt qu'en toast qui disparaît (comme la clôture : `closeError`).
- **D3 (#986) — relire, juger **deux** cas, montrer ; pas de fusion à trois voies.** La page d'édition passe `onRefusal` au formulaire. Sur `OPTIMISTIC_LOCK_CONFLICT` (et seulement lui ; l'issue inconnue garde l'avis E6 existant), elle relit la facture (`getSupplierInvoice`) puis juge, par une **fonction pure** `sameSupplierInvoiceInput(stored, sent)` de `supplier-invoice-form.ts` (comparaison **sous la forme que le serveur range** : montants et taux en décimal `Big.eq`, dates, trim, chaîne vide ⇔ `null`, lignes **dans l'ordre**) :
  1. **la facture n'est plus un brouillon** → `RefusalNotice` « n'est plus un brouillon », lien vers la fiche (la saisie reste affichée, rien n'est renvoyé) ;
  2. **le brouillon enregistré égale la saisie envoyée** → `already-saved` : avis « Votre modification est déjà enregistrée », lien vers la fiche, formulaire figé (comme E9), **aucun renvoi** ;
  3. **sinon** → `changed` : l'avis dit « modifiée entre-temps par quelqu'un d'autre », **liste les champs d'en-tête qui diffèrent avec leur valeur enregistrée** (et le nombre de lignes enregistrées si elle diffère) ; la page **adopte la version fraîche** pour le clic suivant ; **la saisie n'est jamais remplacée** (aucun « reprendre la version enregistrée » destructif : l'utilisateur recharge de lui-même la fiche s'il veut la perdre). Le clic suivant remplace, **sciemment**.
  *Motif du choix* : deux comparaisons simples, sans base ni fusion de lignes, ferment le faux échec sans rouvrir les défauts V6-1 à V6-6 de la 48-12 (qui venaient de la base remise à `stored`, de la source du « garder » et d'un bouton destructif). Le texte `supplier-invoices-err-stale` (« rechargez la page… ») ne s'affiche plus après relecture réussie ; il reste le **repli** quand la relecture elle-même échoue.
- **D6 — rien au serveur pour #984 et #986.** Les deux se règlent à l'écran avec les briques existantes (la route de lecture neuve de #1404 relève du lot B, `73-1b`).
- **D7 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration), #1354, #1355, #1357 à #1361, #1365 à #1373 (autres sites du même symptôme, issues propres : la 48-12 les a inventoriés). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème), sans entrer ici.

## Critères d'acceptation

**Lot A — conflit de version**

1. **AC1 (#984).** Sur 409 à la modification d'un compte, l'écran relit la liste, **ne renvoie rien**, affiche sous chaque champ en conflit la valeur enregistrée entre-temps, reprend les champs non touchés, et le clic suivant part avec la **version fraîche** (l'ancien comportement — même version périmée, 409 en boucle — disparaît).
2. **AC2 (#984).** Si le compte porte déjà la saisie (réponse perdue), l'écran se ferme sur « déjà enregistré », sans second `PUT`.
3. **AC3 (#984).** Un 409 à l'archivage relit la liste ; le clic suivant part avec la version relue ; le compte devenu absent referme le dialogue avec le message existant.
4. **AC4 (#986).** Sur 409 à l'édition d'un brouillon, la page relit la facture ; saisie égale à l'enregistré → avis « déjà enregistrée » + lien, **aucun renvoi** ; facture plus brouillon → avis dédié ; sinon avis « modifiée entre-temps » qui **nomme les champs et valeurs enregistrés**, saisie conservée, version fraîche adoptée.
5. **AC5 (#986).** `err-stale` (« rechargez ») ne s'affiche plus qu'en repli, si la relecture échoue elle-même ; une relecture en échec ne perd pas la saisie.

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

**Mutations** (chacune doit être **tuée** ; journal `e731/mut/`, fichier **touché après restauration** — binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `submitUpdateFull` : retire la relecture après 409 (retour à `formError` seul) | AC1 |
| M2 | D1 : `formVersion` ne prend pas la version fraîche | AC1 (version du second `PUT`) |
| M3 | D1 : `already-saved` ne ferme pas, renvoie | AC2 |
| M4 | `confirmArchive` : retire `refreshAfterVersionConflict` | AC3 |
| M5 | D3 : `sameSupplierInvoiceInput` compare littéralement (`===` sur `"100.0000"`/`"100"`) | table de la fonction + AC4 |
| M6 | D3 : la branche `changed` remplace la saisie par la facture relue | AC4 (saisie intacte) |

Ajouter, à la clôture, le **recontrôle par `grep` du symptôme** (`OPTIMISTIC_LOCK_CONFLICT`, `refreshAfterVersionConflict`) sur tout le dépôt, **jetons** compris, avant la passe de revue.

## Tâches et modules

Cinq modules au plus (voir l'en-tête : trois).

**Lot A** (modules : `features/bank-accounts` + route `bank-accounts`, `features/supplier-invoices` + route `supplier-invoices/[id]/edit`, `kesh-i18n`)
1. Tests rouges AC1-AC5 (Vitest) ; journaux de rouge.
2. `bank-accounts/+page.svelte` : D1 (copie `base`, jugement par `companyEditConflict`, avis par `CompanyConflictNotice`), D2.
3. `supplier-invoice-form.ts` : `sameSupplierInvoiceInput`, `RefusalNotice` étendu (`already-saved`, `changed`) ; `SupplierInvoiceForm.svelte` : rendu des deux avis (E9 pour `already-saved`) ; `edit/+page.svelte` : `onRefusal`, adoption de la version fraîche.
4. i18n ×4 (clés `bank-accounts-conflict-…`, `supplier-invoices-edit-conflict-…`) ; compteurs.

**Communes** : manuel français, notes de version, `README.md` (Feuille de route : rien à changer tant que l'Epic 73 n'est pas clos — à vérifier), captures. Règle P6 (migrations) : sans objet, **aucune migration**.

## Recette visuelle (AC12)

Contrôles visibles touchés : avis de conflit sous les champs du formulaire d'un compte bancaire ; dialogue d'archivage (message de conflit) ; avis de la page d'édition d'un brouillon (trois états : déjà enregistrée, plus brouillon, modifiée entre-temps). Captures, thème clair, base de démonstration **jetable** `kesh_e2e_731` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e731/captures/` : (1) compte, 409 avec valeur enregistrée sous un champ ; (2) compte, « déjà enregistré » ; (3) archivage, 409 dans le dialogue ; (4) brouillon, « déjà enregistrée » ; (5) brouillon, « modifiée entre-temps » avec champs nommés ; (6) brouillon, « n'est plus un brouillon ». (Les captures 7 et 8 de la mère, sur le lot de paiement, relèvent de `73-1b`.) Les 409 se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`)

Le manuel décrit ces écrans ; il se met à jour **dans la même story** (les PDF ne se commitent pas : `.tex` seul). Sites relus : `\subsection{Le brouillon~: modifier, valider, supprimer}` (`:2462`) — ajouter la relecture après un conflit (trois cas) ; `\section{Comptes bancaires}` (`:3156`) — le conflit à la modification et à l'archivage, **en renvoyant à la règle déjà écrite pour la société** (`:1740`, #953) plutôt que la recopier. (Le site `\subsection{Paiements par fichier pain.001}` de la mère relève de `73-1b`.) **DE/IT/EN** : `README.md` seul (rien à écrire). Le prompt de chaque passe de revue **nomme** le manuel et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Comptes bancaires : un conflit de version à la modification ou à l'archivage relit le compte et montre ce qui a changé au lieu de refuser sans fin (#984). Brouillon de facture fournisseur : après une réponse perdue, l'écran dit que la modification est déjà enregistrée au lieu d'annoncer un échec, et nomme ce qu'un autre a changé (#986). » **Aucune migration, aucune rupture d'API.**

## Ressources réservées

- Port du backend de test : **3731** ; bases : **`kesh_731`** (gate), **`kesh_e2e_731`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e731/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md` § 4).
- Gates : **ciblé** entre les passes (Vitest des fichiers touchés), **complet** avant tout push et à la clôture (`scripts/test-fast.sh`, `scripts/gate-ci.sh`, frontend `check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet).
- E2E : un seul parcours Playwright au plus (conflit simulé par `route`), le reste en Vitest ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée).

## Change Log

- 2026-12-01 — fiche rédigée (Sonnet 5.5) dans la mère `73-1-reponses-perdues.md`, `drafted`. Constats relus à `cf05d21f1` ; motif retenu : le comparateur à trois voies de la 34-6, le crochet `onRefusal` de la 48-12b, sans mécanisme neuf.
- 2026-12-01 — fille de la 73-1, `drafted` : lot A de la mère (#984, #986), trois modules ; texte repris à l'identique de la mère, hors les parties du lot B. Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
