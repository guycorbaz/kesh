# Story 101-3 : Une erreur de chargement des listes de factures ne s'affiche plus comme une liste vide (#1987)

Status: drafted

*Fiche rédigée le 2026-12-14 (`bmad-create-story`, Opus 5.5), worktree `/home/gcorbaz/devel/kesh-101-3`, branche `story/101-3-factures-erreur-de-chargement`, partie de `origin/epic/101-corrections-0270` (`b3a771596`, Epic 99 fusionné). Issue **#1987** (P2, `bug`), née de la revue de code de la 98-3 (2026-12-08). Tout le code cité est lu à `b3a771596`. Validation à suivre, par l'orchestrateur ; **le développement se fait après celui de la 101-2** (même fichier).*

## Story

En tant qu'utilisateur qui consulte ses factures après une coupure réseau ou une erreur du serveur,
je veux que l'écran dise que la liste n'a pas pu être chargée, et m'offre un bouton pour réessayer,
afin de ne pas lire « Aucune facture. » et croire que mes factures n'existent pas.

## L'état des lieux, au code (lu à `b3a771596`)

1. **Factures client** — `frontend/src/routes/(app)/invoices/+page.svelte`. `load()` (`:194-240`) : le `catch` (`:232-236`) pose `items = []`, `total = 0`, et n'appelle `notifyError(err.message)` que si `isApiError(err)` ; il n'y a **aucun état d'erreur**. Le rendu (`:475-478`) : `{#if loading && items.length === 0}` « Chargement… » puis `{:else if items.length === 0}` → `<EmptyState data-testid="invoice-empty-list">` « Aucune facture. ». Après un échec, `loading` retombe (`finally`, `:239`), `items` est vide : l'écran dit « Aucune facture. ». Le toast disparaît seul ; l'erreur qui n'est pas une `ApiError` (exception du script) ne dit rien.
2. **Factures fournisseurs** — `routes/(app)/supplier-invoices/+page.svelte`. `load()` (`:238-272`) : le `catch` (`:266-269`) pose `errorMsg = err.message` **seulement si `isApiError(err)`** ; il ne remet pas `items` à zéro. Rendu (`:343-349`) : `{#if loading}` puis `{:else if errorMsg}` → `<p class="text-sm text-destructive">` puis `{:else if items.length === 0}` (variantes « Aucune facture fournisseur… »). Donc : une erreur d'API **s'affiche** (sans bouton, sans `role="alert"`, sans `data-testid`) ; une erreur qui n'est pas une `ApiError` laisse `errorMsg` vide et affiche **la liste précédente** (ou « Aucune facture fournisseur enregistrée. » au premier chargement). Le défaut est donc **réel mais plus étroit** que sur les factures client, et il manque le bouton « Réessayer ». `loading` ne repasse pas à `true` à une relecture (initial seulement, `:158`).
3. **Une coupure réseau est une `ApiError`** : `api-client.ts` (`toFetchApiError`, `:374-385`) rend un `ApiError` de message `error-network` après épuisement des reprises. Le cas « pas une `ApiError` » est rare (exception de code) ; **le cas courant est la coupure ou le 5xx**, que les deux pages traitent déjà comme une `ApiError`.
4. **Le motif commun de l'Epic 98 n'existe pas pour l'erreur de liste.** Relevé : `ui/empty-state` dit en tête **« À ne pas employer … pour une erreur de chargement »** ; la 98-3 a laissé « chargement et erreur de chargement » hors de sa portée et renvoie un « composant d'état de page (chargement, erreur, vide) » à **#1525 « si le besoin se confirme »** (`98-3-gabarit-de-page.md:55, :163`) ; `SANS_LOAD_ERROR` n'est que la liste fermée des quatre dialogues de rapprochement sans mode dégradé du champ de compte (`account-autocomplete-retry-inventory.test.ts`, story 89-8) ; `tableaux-inventory.test.ts` et `gabarit-inventory.test.ts` n'ont **pas** de colonne « état d'erreur ». **Aucun composant ni aucune garde ne recense les écrans sans état d'erreur.** Les patrons existants sont **locaux** et sont ceux à reprendre :
   - bloc d'erreur + bouton : `settings/opening-balances/+page.svelte:630-653` (`<div … data-testid="opening-balances-status-error">`, texte `text-destructive`, `<Button variant="outline" size="sm" … data-testid="opening-balances-retry">` et clé `opening-balances-retry` « Réessayer ») ;
   - état d'erreur d'une liste : `audit-log/+page.svelte:107-113, :342` (`listError`, `role="alert"`, `data-testid`, repli `audit-log-error`), `open-items/OpenItemsScreen.svelte:160-165, :515-518` (`list.status === 'error'`, `role="alert"`) ; ni l'un ni l'autre n'offre de bouton.
5. **Tests existants** : `invoices/invoices-list-page.test.ts` (simule `listInvoices` et `i18nMsg` par le repli), `invoices/invoices-list-page-i18n.test.ts` (**liste fermée** des clés de la page : une clé neuve s'y ajoute), `supplier-invoices/supplier-invoices-list-page.test.ts` (+ `page-state.test-helper.svelte.ts`). Le comptage des clés : `lib/shared/i18n-keys.test.ts` (`sitesTotal`, à recompter). E2E : `tests/e2e/error-messages.spec.ts:108` intercepte déjà une route (`page.route('**/api/v1/bank-profiles*', route => route.abort('failed'))`) avec `__KESH_RETRY_DELAYS = [10,10,10,10]` ; modèle à suivre.

## Décision de conception (variante simple)

Pas de composant partagé dans cette story : la 101-2 touche le **même fichier** (`invoices/+page.svelte`) et un composant neuf élargirait le diff et les recoupements (Epic 100 remanie la même liste). On reprend le **patron local** d'`opening-balances` : un message d'erreur persistant, `role="alert"`, et un bouton *Réessayer*. Le composant partagé est proposé à Guy en **Q1** ; la fiche le **différencie** de la story (il serait une story d'Epic 100, avec la liste des autres écrans ci-dessous).

**Les deux listes**, même comportement :

- un état `loadError` (texte, `''` si aucune erreur), **remis à `''` au début de chaque lecture** ;
- au `catch` (lecture encore à jour) : `loadError = isApiError(err) ? err.message : <repli>` — **toujours un texte**, y compris pour une exception qui n'est pas une `ApiError` ; `items = []`, `total = 0` ;
- rendu : `loading` d'abord (« Chargement… »), **puis `loadError` avant le vide** : `<div role="alert" data-testid="…-load-error">` avec le texte et un `<Button variant="outline" size="sm" data-testid="…-retry">Réessayer</Button>` ; **jamais** `EmptyState` tant que `loadError` est posé ;
- *Réessayer* relit la liste **avec les filtres, le tri et la page courants** ; pendant la relecture, « Chargement… » remplace le bloc, qui revient si elle échoue encore ;
- **les filtres restent affichés** au-dessus (ils ne dépendent pas de la liste) : l'utilisateur peut les changer, ce qui relit la liste et lève l'erreur ;
- le **toast** de la page client (`notifyError(err.message)`) est **retiré du `catch` de `load()`** : le bloc dit la même chose durablement, deux avis seraient redondants (le toast des *suppressions* reste, `:309-312`).

**Un état d'erreur n'est pas un vide** : la pagination ne s'affiche pas (total à zéro), le compteur « N factures » non plus.

**Message de repli** (nouvelles clés, quatre locales) : `invoice-list-load-error` « Les factures n'ont pas pu être chargées. » ; `supplier-invoices-load-error` « Les factures fournisseurs n'ont pas pu être chargées. » ; bouton : `invoice-list-retry` et `supplier-invoices-retry` « Réessayer » (une clé par page : la liste fermée du test i18n et la règle « une clé, un propriétaire » l'imposent ; la clé `opening-balances-retry` n'est pas réutilisée hors de son écran).

**Angle mort assumé** (cas sans effet sur les comptes) : après un clic sur *Réessayer*, le bouton disparaît (« Chargement… » le remplace) et le focus clavier retombe sur la page ; le patron `opening-balances` fait de même. Pas codé.

## Critères d'acceptation

1. **AC1 — Factures client, erreur d'API.** `listInvoices` rejette une `ApiError` (503, coupure) : l'écran montre le message de l'erreur dans un bloc `role="alert"` (`data-testid="invoice-list-load-error"`) et le bouton *Réessayer* ; **`invoice-empty-list` est absent** ; ni tableau ni pagination.
2. **AC2 — Factures client, exception ordinaire.** Rejet d'une `Error` quelconque : même bloc, avec le message de repli `invoice-list-load-error` (jamais « Aucune facture. », jamais un bloc vide).
3. **AC3 — Réessayer.** Clic sur *Réessayer* : une nouvelle lecture part **avec les mêmes paramètres** (`search`, `status`, `contactId`, dates, tri, `limit`, `offset`) ; succès → le tableau (ou, si la liste est réellement vide, « Aucune facture. »), le bloc disparaît ; échec → le bloc revient. Une seule lecture par clic (pas de double envoi pendant « Chargement… »).
4. **AC4 — Un changement de filtre lève l'erreur.** Après une erreur, changer un filtre relit la liste ; succès → le bloc disparaît. Une réponse périmée (`seq`) ne repose ni n'efface l'erreur.
5. **AC5 — Factures fournisseurs.** Mêmes AC1 à AC4 avec `supplier-invoices-load-error`, `supplier-invoices-retry`, `data-testid` `supplier-invoices-load-error` / `supplier-invoices-retry` ; **en plus**, une erreur qui n'est pas une `ApiError` n'affiche **plus** la liste précédente ni « Aucune facture fournisseur enregistrée. » : `items` est remis à zéro au `catch` ; `role="alert"` ajouté au bloc d'erreur d'API ; « Chargement… » s'affiche pendant une relecture déclenchée par *Réessayer*.
6. **AC6 — Les listes vides restent des listes vides.** Réponse 200 sans élément : « Aucune facture. » / les quatre variantes des fournisseurs, **à l'octet** (aucun test existant ne change).
7. **AC7 — Quatre locales** : les quatre clés neuves existent en `fr-CH`, `de-CH`, `it-CH`, `en-CH` (garde `i18n-keys.test.ts` ; `sitesTotal` recompté, ses deux entrées de liste fermée de `invoices-list-page-i18n.test.ts` ajoutées).
8. **AC8 — Manuel** (tâche T6) : la règle « une liste qui n'a pas pu être chargée le dit et propose *Réessayer*, elle ne dit jamais qu'il n'y a rien » est écrite aux deux chapitres.
9. **AC9 — Recette visuelle** (T7) : captures de chaque état touché, sur base de démonstration (hors dépôt, `kesh-gate-logs/e101/101-3/`) : liste des factures, état d'erreur, après *Réessayer* réussi, liste réellement vide ; idem fournisseurs.

## Tâches

- [ ] **T0** — Étape 0 : **après la 101-2**, reprendre `epic/101-corrections-0270` dans la branche (`git merge`), relire `invoices/+page.svelte` (la 101-2 le modifie : bloc de rendu `:475-478` et fonction `load()` à relocaliser), regreper `catch` / `items = []` des deux pages ; si le rendu a bougé, adapter les ancres, pas la conception.
- [ ] **T1** — Tests rouges (unitaires) : `invoices-list-page.test.ts` (AC1 à AC4, AC6) et `supplier-invoices-list-page.test.ts` (AC5, AC6) ; une erreur simulée par `mockRejectedValueOnce(new ApiError(…))` puis par `new Error('boom')`. Commit `refs #1987`.
- [ ] **T2** — Factures client : `loadError`, `catch`, rendu, bouton (diff **minimal** : trois hunks, voir *Recoupement*).
- [ ] **T3** — Factures fournisseurs : `errorMsg` → `loadError` (ou nom gardé, au choix du développeur, un seul), `items = []` au `catch`, `role="alert"`, bouton, `loading = true` à la relecture.
- [ ] **T4** — i18n : quatre clés × quatre locales (`crates/kesh-i18n/locales/*/messages.ftl`), `invoices-list-page-i18n.test.ts`, recomptage de `sitesTotal` (`i18n-keys.test.ts`).
- [ ] **T5** — E2E (`frontend/tests/e2e/liste-factures-erreur-de-chargement.spec.ts`) : intercepter `**/api/v1/invoices*` puis `**/api/v1/supplier-invoices*` (`route.fulfill({ status: 500, … })` à la première lecture, **puis `route.continue()`** après un compteur), vérifier bloc + absence de « Aucune facture. », cliquer *Réessayer*, vérifier le tableau. Sélecteurs par `data-testid` (jamais par le texte traduit : `e2e-selecteurs-traduits.test.ts`). Tourner sous `LANG=fr_CH.UTF-8`.
- [ ] **T6** — **Manuel** : `docs/manual/fr/chapitres/utilisateur/facturation.tex` (la liste des factures, `:36-61`) et `factures-fournisseurs-et-paiements.tex` (la liste, `:168`, `:619`) : la règle d'AC8, en une phrase chacune, au chapitre de leur liste. Le `.tex` seul (les PDF se régénèrent à la release). Vérifier, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), qu'aucune phrase ne promet une liste vide en cas d'échec ; DE/IT/EN : hors de la story (« viendront plus tard »).
- [ ] **T7** — Recette visuelle (AC9) et gates : `cargo fmt`/`clippy` si `.ftl` touche un test Rust (`textes_coherents`), `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet au dernier commit de code, gate complet au push. Le Dev Agent Record n'affirme que ce qui a tourné.

## Recoupement avec la 101-2 (déclaré)

La **101-2** (#1986, `invoices/new` rôle consultation) touche aussi **`invoices/+page.svelte`** (le bouton *Nouvelle facture*, `:347`, en tête de page). La 101-3 touche trois zones **distinctes** du même fichier : la déclaration d'état (`:53`), le `catch` de `load()` (`:232-236`) et le rendu de la liste (`:475-478`), plus la ligne d'import de `Button` si absente. **Elle ne touche ni l'en-tête ni les filtres.** Le diff reste minimal ; la 101-3 se développe **après** la 101-2 (T0) ; un conflit se résout dans la branche de la 101-3, en gardant les deux. Le fichier `supplier-invoices/+page.svelte` n'est touché que par la 101-3 dans l'Epic 101 (reste à confirmer à T0 : Epic 100). L'**Epic 100** (98-4 : tableau commun) remanie la même liste : si elle entre avant le développement, la fiche se rebase sur son rendu ; si elle entre après, c'est elle qui reprend le bloc d'erreur.

## Les autres listes qui confondent erreur et vide (inventaire pour une issue, rien d'ouvert)

Méthode : **partir du symptôme**, c'est-à-dire des `catch` de lecture de liste qui laissent la liste vide (grep `-A6 "} catch"` dans `routes/(app)` et `lib/features`, `= []` dans le `catch`, puis lecture du rendu) et non d'une liste d'écrans. Relevé à `b3a771596`, **lu au code, non joué** :

**Même défaut que les factures client** (toast seulement ou rien, puis état vide affiché) :
- `routes/(app)/invoices/due-dates/+page.svelte:238-243` (échéancier : toast si `ApiError`, `items = []`, remise à zéro des KPI) ;
- `routes/(app)/invoices/reminders/+page.svelte:124-128` (rappels : toast, `groups = []`) ;
- `routes/(app)/journal-entries/+page.svelte:151-190` (journal : `entries = []` **sans aucun message** si la lecture échoue ; l'échec des comptes pose `accountsLoadError`, celui des écritures rien) ;
- `routes/(app)/audit-log/+page.svelte` **n'est pas concerné** (état d'erreur et `role="alert"` déjà là, sans bouton) ; `open-items/OpenItemsScreen.svelte` non plus.

**Même défaut que les factures fournisseurs** (erreur d'API visible, rien pour une autre exception, pas de bouton) :
- `routes/(app)/credit-notes/+page.svelte:22-23` (avoirs) ; `routes/(app)/payment-batches/+page.svelte:101-102` (lots de paiement) ; `routes/(app)/supplier-invoices/import/+page.svelte:212-213` (documents à traiter).

**À confirmer à l'inventaire** (le `catch` ne montre que des toasts ; le rendu du vide n'a pas été lu en entier) : contacts (`:312`), produits (`:229`), plan comptable (`:226`), utilisateurs (`:71`), `bank-import` (`:40`, ne remet que `bankAccounts = []`), rapprochement, `reports/+page.svelte:173-180` (projets et comptes en `.catch(() => (… = []))`, sans signal).

**Hors sujet** : les `.catch(() => (xxx = []))` des **listes d'aide** (comptes de contrepartie dans l'échéancier, projets des modales) : le défaut y est le mode dégradé d'un champ, traité à la 89-8 (`AccountAutocomplete`, `loadError` + `onRetry`).

**Recommandation** : **une issue par problème** (règle du dépôt) : une pour le groupe « toast seulement » (échéancier, rappels, journal, avoirs, lots, documents à traiter, avec l'inventaire ci-dessus), **ou** une issue par écran pour les écrans d'usage réel de Guy (factures client **déjà émises**, échéancier, rappels) ; les P3 sans règle métier relèvent de l'epic de nettoyage, **sous un composant partagé** (Q1). L'ouverture est faite par l'orchestrateur, avec la recherche `--state all` de la règle d'unicité ; elle est **à faire après** la décision de Guy sur Q1.

## Version, migration, contrat de l'API

Aucune migration, aucun changement de l'API ni de `kesh-api`. Version : `c`.

## Modules (règle de splitting)

`frontend` (routes `invoices` et `supplier-invoices`, tests), `kesh-i18n` (catalogues), manuel (`.tex`). Trois, sous la borne de cinq.

## Charte d'interface

Bloc d'erreur : texte `text-destructive`, bordure `border-destructive` et fond `bg-red-50` comme `opening-balances` (la charte de l'Epic 98 n'a pas de thème sombre : aucun `dark:`). Bouton `variant="outline" size="sm"`, jamais un lien. Cible tactile et contraste : ceux du composant `Button`. Aucun nouveau jeton de couleur (`jetons-non-definis.test.ts`).

## Dev Notes

- `isApiError` est déjà importé dans les deux pages. `Button` : `$lib/components/ui/button`.
- Ne pas toucher `EmptyState` (son commentaire dit déjà de ne pas l'employer pour une erreur).
- **Concurrence** : la page client incrémente `loadSeq` ; l'erreur et le texte ne se posent que si `seq === loadSeq` (déjà le cas du `catch`) ; la page fournisseurs utilise `requestSeq`. Une relecture déclenchée par *Réessayer* passe par la même fonction : pas de second chemin.
- La page fournisseurs relit par un `$effect` qui lit l'adresse (`:276`) : *Réessayer* rappelle `load(...)` avec les mêmes arguments (une fonction `reload()` qui les relit), sans naviguer.
- **Estimation** : 3 h dont E2E ; le gain est dans les deux tests rouges (T1).

### Références

- #1987 ; `98-3-gabarit-de-page.md:55, :163, :185` ; `ui/empty-state/empty-state.svelte` (commentaire) ; `settings/opening-balances/+page.svelte:630-653` ; `audit-log/+page.svelte:107-113` ; `tests/e2e/error-messages.spec.ts:95-115`.

## Questions au Project Lead

- **Q1 — Un composant partagé d'erreur de liste ?** La 98-3 renvoie à #1525 « si le besoin se confirme » ; il se confirme (au moins neuf écrans). **Recommandation** : cette story reste **locale** (variante simple, diff minimal pour ne pas gêner la 101-2) ; le composant (`ListLoadError`, message + *Réessayer*, `role="alert"`) et sa garde d'inventaire (écrans sans état d'erreur) font une story de l'Epic 100, qui reprend ensuite les neuf écrans listés. Non bloquant.
- **Q2 — Retirer le toast de la liste client ?** Recommandé (le bloc dit la même chose, durablement) ; si Guy préfère garder le toast en plus, une ligne.

## Notes de version

*Pour le CHANGELOG, assemblé à l'intégration.* **Corrigé** : sur les listes des **factures** et des **factures fournisseurs**, une erreur de chargement (coupure, erreur du serveur) ne s'affiche plus comme « Aucune facture » : un message d'erreur reste à l'écran avec un bouton *Réessayer*. Sans effet sur les comptes. Sans migration, sans changement de l'API.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-14 — Fiche rédigée (Opus 5.5). Ancres relues à `b3a771596`. Écarts par rapport à l'issue : la liste des factures fournisseurs n'a pas le même défaut (l'erreur d'API s'y affiche déjà, sans bouton ; seule l'exception ordinaire et l'absence de *Réessayer* sont en cause) ; l'inventaire des autres écrans est consigné ci-dessus, pour une issue, rien n'est ouvert. Validation à lancer.
