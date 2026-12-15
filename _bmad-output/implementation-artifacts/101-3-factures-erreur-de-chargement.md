# Story 101-3 : Une erreur de chargement des listes de factures ne s'affiche plus comme une liste vide (#1987)

Status: drafted

*Fiche rédigée le 2026-12-14 (`bmad-create-story`, Opus 5.5), remédiée le 2026-12-15 après la passe P1 de validation (voir le Change Log). Worktree `/home/gcorbaz/devel/kesh-101-3`, branche `story/101-3-factures-erreur-de-chargement`, **réancrée le 2026-12-15 sur `epic/101-corrections-0270` (`61c75ab08` : `main` + Epics 99 et 100), commit de fusion `ab0bd24c8`**. Tout le code cité est lu à `ab0bd24c8`. Issue **#1987** (P2, `bug`).*

## Story

En tant qu'utilisateur qui consulte ses factures après une coupure réseau ou une erreur du serveur,
je veux que l'écran dise que la liste n'a pas pu être chargée, et m'offre un bouton pour réessayer,
afin de ne pas lire « Aucune facture. » et croire que mes factures n'existent pas.

## L'état des lieux, au code (lu à `ab0bd24c8`)

1. **Factures client** — `frontend/src/routes/(app)/invoices/+page.svelte`. `load()` (`:196-256`) : deux gardes sans requête (`:202-214` : date illisible, plage inversée) précèdent `const seq = ++loadSeq` (`:216`). Le `catch` (`:246-251`) pose `items = []` et `total = 0`, et n'appelle `notifyError(err.message)` que si `isApiError(err)` (`:248`) ; **aucun état d'erreur**. Le rendu (`:497-503`, commentaire 98-4 à `:497-498`) : `{#if loading && items.length === 0}` « Chargement… » puis `{:else if items.length === 0}` → `<EmptyState data-testid="invoice-empty-list">` « Aucune facture. ». Après un échec, `loading` retombe (`finally`, `:253`), `items` est vide : l'écran dit « Aucune facture. ». Une exception qui n'est pas une `ApiError` ne dit rien.
2. **Factures fournisseurs** — `routes/(app)/supplier-invoices/+page.svelte`. `loading` (`:150`, `true` à l'ouverture, **jamais remis à `true`**) et `errorMsg` (`:151`). `load()` (`:228-264`) : `errorMsg = ''` au début (`:237`) ; le `catch` (`:258-261`) pose `errorMsg = err.message` **seulement si `isApiError(err)`** et ne remet pas `items` à zéro. Rendu (`:335-364`) : `{#if loading}` puis `{:else if errorMsg}` → `<p class="text-sm text-destructive">` (`:337-338`, sans `role`, sans `data-testid`, sans bouton) puis `{:else if items.length === 0}`. Donc : une erreur d'API **s'affiche** ; une autre exception laisse `errorMsg` vide et affiche **la liste précédente** (ou « Aucune facture fournisseur enregistrée. » au premier chargement). Défaut **plus étroit** que sur les factures client, et pas de « Réessayer ». **Les factures fournisseurs relèvent de la même story** : même famille d'écrans, même symptôme, la liste est lue par un seul fichier et la fiche d'origine (#1987) demande de la contrôler ; ce qui n'est pas ces deux listes est hors périmètre.
3. **Une coupure réseau est une `ApiError`** : `api-client.ts` (`toFetchApiError`) rend une `ApiError` de message `error-network` après épuisement des reprises. Sur un **401**, `api-client` appelle `refreshTokens()` puis `expireSession()` (`window.location.replace('/login?reason=session_expired')`) **avant** de jeter l'erreur : le `catch` des pages ne traite pas ce cas (ni `goto`, ni cas particulier). Sous `restoreHold`, il n'y a pas de redirection et l'avis d'erreur s'affiche, ce qui convient.
4. **Le composant d'avis standard de la charte n'existe pas encore.** La charte d'interface (`_bmad-output/planning-artifacts/charte-interface.md`, #2081) fixe **TA7** : « un bandeau d'erreur à la place du tableau, avec "Réessayer" ; jamais un tableau vide » (composant `Notice`, « à créer ») ; **AC4** (une erreur porte une icône **et** un texte) ; **AC7** (une erreur en `role="alert"`, le chargement en `role="status"`) ; **TA6** (l'ancien contenu reste pendant une relecture) ; **ME2** (un toast d'erreur reste jusqu'à fermeture, 98-7 de l'Epic 100) ; **ME6** (ni code technique ni statut HTTP). `ls frontend/src/lib/components/ui` ne contient **aucun** `notice/` ; la story S-3 de la charte (`charte-interface-ecarts.md:304`) le prévoit à l'epic de socle. **`ui/empty-state` dit « À ne pas employer pour une erreur de chargement »** (en-tête `@component`) : l'avis d'erreur n'est pas un `EmptyState`.
5. **Les motifs locaux existants** (pour mémoire) : `loadError` texte + `role="alert"` + `data-testid="…-load-error"` (`bank-accounts/+page.svelte:1617-1618`, `settings/api-keys/+page.svelte:299-300`, `audit-log/+page.svelte:341-342`) ; bouton *Réessayer* : `settings/opening-balances/+page.svelte:630-653`. `lib/shared/utils/error-message.ts` fournit `errorMessageOf(err, repli)` (en-tête : « tout `catch` qui affiche une erreur passe par `errorMessageOf` ») : une `ApiError` au message vide ou blanc donne le repli, une exception ordinaire est journalisée et donne le repli.
6. **Tests existants** : `invoices/invoices-list-page.test.ts` (dont, **`:714-729`, un test de la 99-4 qui fige le défaut** : à `:725` `mockRejectedValueOnce(new Error('panne'))`, puis à `:727` `expect(container.textContent).toContain('Aucune facture.')`) ; `invoices/invoices-list-page-i18n.test.ts` (**liste fermée** des clés de la page) ; `supplier-invoices/supplier-invoices-list-page.test.ts` (aucun test de rejet : `grep -nE "mockRejected|rejects" …` est vide) ; `lib/shared/i18n-keys.test.ts` (`sitesTotal: 4423` à `:1535` ; à recompter). E2E : `tests/e2e/error-messages.spec.ts:108` intercepte déjà une route (`page.route('**/api/v1/bank-profiles*', route => route.abort('failed'))`) avec `__KESH_RETRY_DELAYS = [10,10,10,10]` ; modèle à suivre.

## Décisions de Guy du 2026-12-15 (elles ouvrent une boucle de validation neuve)

- **Q3** : l'avis d'erreur est le **composant d'avis standard de la charte** (TA7, `Notice`), pas un bandeau propre à la page.
- **Q4** : le **toast d'erreur est retiré** de la liste des factures : un seul message, l'avis, là où l'on attendait la liste.
- **Les autres listes** qui montrent une erreur comme une liste vide sont **hors périmètre, une issue chacune** (ouvertes par l'orchestrateur) : l'inventaire clos est en § *Hors périmètre*.

## Décision de conception

**`Notice` n'existant pas, la 101-3 le crée, au plus petit** : `frontend/src/lib/components/ui/notice/` (`index.ts`, `notice.svelte` avec en-tête `@component`, `notice.test.ts`). Contrat :

- props : `tone: 'erreur' | 'attention'` (les deux tons dont les jetons existent : `--color-error-soft`, `--color-warning-soft`, `text-error`/`text-warning` ; **les tons « information » et « réussite » de la charte (ME4) viennent avec la S-3**, faute de jeton), `children` (la phrase), un snippet facultatif `action` (au plus une action, ME4), les attributs `data-*` transmis ; **aucune classe reçue** (la forme est la même partout, comme `EmptyState`) ;
- rendu : une icône (`CircleAlert` pour `erreur`, `TriangleAlert` pour `attention`, `@lucide/svelte`, `aria-hidden="true"`) **et** le texte (AC4) ; `role="alert"` (AC7) pour les deux tons ; fond `bg-error-soft` / `bg-warning-soft`, bord de la même famille, texte `text-error` / `text-warning` ; aucune couleur brute, aucun `dark:` (`jetons-non-definis.test.ts`) ; le bouton de l'`action` est un `Button variant="outline" size="sm"` de l'appelant ;
- **pilote** : la liste des factures client ; la liste des factures fournisseurs ; section « Avis » de `/design-system` ; garde `notice-inventory.test.ts` (liste close des fichiers qui emploient `Notice` : les deux pages et `/design-system`), sur le modèle de `gabarit-inventory.test.ts` (lecture du balisage par `svelte/compiler`). **La S-3 le reprend** (tons restants, déploiement sur les bandeaux du cadre) ; il lui est annoncé par la synchro de fin d'epic.

**Les deux listes**, même comportement :

- un état `loadError` (texte, `''` si aucune erreur), **remis à `''` en tête de `load()`, avant les gardes sans requête** (sinon une erreur antérieure reste affichée à côté de `dateRangeError`) ;
- au `catch` (lecture encore à jour) : `loadError = errorMessageOf(err, i18nMsg('<clé>-load-error', '<repli>'))` — **toujours un texte**, y compris pour une exception qui n'est pas une `ApiError` ou une `ApiError` au message vide ; `items = []`, `total = 0` (**les deux pages**) ; **le `notifyError` du `catch` est supprimé** de la page client (le toast des *suppressions*, `:324-329`, reste) ;
- rendu, dans cet ordre : `{#if loading && items.length === 0}` « Chargement… » ; `{:else if loadError}` → `<Notice tone="erreur" data-testid="…-load-error">` + action `<Button variant="outline" size="sm" data-testid="…-retry">Réessayer</Button>` ; `{:else if items.length === 0}` le vide ; **jamais** `EmptyState` tant que `loadError` est posé ;
- *Réessayer* appelle la même fonction `load()` (page client) ou `load(statusesToRequest(selected), offset, limit, searchTerm, sortedByNumber, sortOrder)` (page fournisseurs : une fonction `reload()` les relit), **avec le tri, les filtres et la page courants** ; pendant la relecture, « Chargement… » remplace l'avis (la liste étant vide), qui revient si elle échoue encore ;
- **les filtres restent affichés** au-dessus (ils ne dépendent pas de la liste) : en changer relit la liste et lève l'erreur ;
- **factures fournisseurs, `loading`** : `loading = true` **en tête de chaque lecture** (comme la page client, `:217`) et le rendu `{#if loading && items.length === 0}` — **jamais** `{#if loading}` seul : un tableau déjà affiché reste affiché pendant un tri ou un changement de page (98-4, charte TA6 : le focus de l'en-tête trié au clavier ne se perd pas) ; effet voulu : après une erreur (liste vide), un geste de filtre montre « Chargement… » et non « Aucune facture fournisseur… » ;
- **un avis d'erreur n'est pas un vide** : la pagination et le compteur « N factures » ne s'affichent pas (total à zéro).

**Messages** (nouvelles clés, quatre locales, repli français) : `invoice-list-load-error` « Les factures n'ont pas pu être chargées. » ; `supplier-invoices-load-error` « Les factures fournisseurs n'ont pas pu être chargées. » ; `invoice-list-retry` et `supplier-invoices-retry` « Réessayer » (une clé par page : la liste fermée du test i18n et la règle « une clé, un propriétaire » l'imposent). ME6 : le texte d'une erreur d'API est celui que le serveur donne ; la page n'ajoute ni code ni statut.

**Angles morts assumés** (cas sans effet sur les comptes, écrits ici et non codés) : (a) après *Réessayer*, le bouton disparaît (« Chargement… » le remplace) et le focus retombe sur la page ; (b) une erreur sur la page 2 vide la liste et la pagination : seuls un changement de filtre (`offset = 0`) ou l'adresse ramènent à la page 1 (`syncUrl` en `replaceState`) ; *Réessayer* relit bien la même page ; (c) la garde de plage de dates (`:206-214`) sort avant `loadSeq` : une lecture plus ancienne encore en vol peut se poser après elle (défaut antérieur à la story) ; (d) à la perte de session, la chaîne en dur « Session expirée » d'`api-client` (`:533`), antérieure, n'est pas traduite.

## Critères d'acceptation

1. **AC1 — Factures client, erreur d'API.** `listInvoices` rejette une `ApiError` (503, coupure) : l'écran montre le message de l'erreur dans l'avis `Notice` (`role="alert"`, icône, `data-testid="invoice-list-load-error"`) et le bouton *Réessayer* ; **`invoice-empty-list` est absent** ; ni tableau, ni pagination ; **aucun toast** n'est émis.
2. **AC2 — Factures client, exception ordinaire.** Rejet d'une `Error` quelconque, ou d'une `ApiError` de `message: ''` : même avis, avec le texte de repli `invoice-list-load-error` (jamais « Aucune facture. », jamais un avis vide).
3. **AC3 — Réessayer.** Clic sur *Réessayer* : une nouvelle lecture part **avec les mêmes paramètres** (`search`, `status`, `contactId`, `dateFrom`, `dateTo`, `paused`, `paymentStatus`, `sortBy`, `sortDirection`, `limit`, `offset`) ; succès → le tableau (ou, si la liste est réellement vide, « Aucune facture. »), l'avis disparaît ; échec → l'avis revient. **Une seule lecture par clic**.
4. **AC4 — Un changement de filtre lève l'erreur.** Après une erreur, changer un filtre relit la liste ; succès → l'avis disparaît. Une réponse périmée (`seq`) ne pose ni n'efface l'erreur. `loadError` est vidé avant les gardes sans requête.
5. **AC5 — Factures fournisseurs.** Mêmes AC1 à AC4 avec `supplier-invoices-load-error`, `supplier-invoices-retry`, `data-testid` `supplier-invoices-load-error` / `supplier-invoices-retry` ; **en plus** : une erreur qui n'est pas une `ApiError` n'affiche **plus** la liste précédente ni « Aucune facture fournisseur enregistrée. » (`items = []` et `total = 0` au `catch`) ; l'erreur d'API a le même avis (`role="alert"`, icône) ; **« Chargement… » s'affiche pendant une relecture dont la liste est vide, et le tableau déjà affiché reste affiché pendant un tri ou un changement de page**.
6. **AC6 — Les listes vides restent des listes vides.** Réponse 200 sans élément : « Aucune facture. » / les variantes des fournisseurs (`supplier-invoices-empty`, `-empty-search`, `-empty-active`, `-empty-filtered`, `-empty-filtered-several`), **à l'octet**. **Un test existant change** : `invoices-list-page.test.ts:714-729` est **réécrit** : après le rejet (`:725`), il attend `invoice-list-load-error`, l'absence d'`invoice-empty-list` et **le même nœud** `invoice-payment-filter` (il passe de « fige le défaut » à « prouve le correctif »). Le test de `:511` (texte d'une `ApiError`) reste valide. Aucun autre test existant ne change (à vérifier par le gate).
7. **AC7 — `Notice`.** `notice.test.ts` : `role="alert"`, icône `aria-hidden` **et** texte, `data-testid` transmis, une classe reçue ignorée, l'`action` rendue, les deux tons ; `notice-inventory.test.ts` : la liste close ; section de `/design-system`.
8. **AC8 — Quatre locales** : les quatre clés neuves existent en `fr-CH`, `de-CH`, `it-CH`, `en-CH` (garde `i18n-keys.test.ts` ; `sitesTotal` recompté depuis la source) ; les deux clés de la page client ajoutées à la liste fermée de `invoices-list-page-i18n.test.ts` ; domaine `supplier-invoices` de `i18n-un-repli-par-cle.test.ts`.
9. **AC9 — Manuel** (T6) : la règle visible « une liste qui n'a pas pu être chargée le dit et propose *Réessayer*, elle ne dit jamais qu'il n'y a rien » est écrite aux deux chapitres, phrases exactes en T6.
10. **AC10 — Recette visuelle** (T7) : captures de chaque état touché, sur base de démonstration (hors dépôt, `kesh-gate-logs/e101/101-3/`) : liste des factures, avis d'erreur, après *Réessayer* réussi, liste réellement vide ; idem fournisseurs ; section `/design-system`. **L'erreur se provoque par une interception de route** (`page.route('**/api/v1/invoices*', …)`, puis `route.continue()`) dans un script Playwright de capture, jamais en arrêtant le backend de la base de démonstration.

## Tâches

- [ ] **T0** — Étape 0 : la branche est **déjà réancrée** (`ab0bd24c8`) ; contrôler que `epic/101-corrections-0270` n'a pas avancé (`git merge-base --is-ancestor`), relire les ancres des deux pages, regreper `catch` / `items = []` ; la **101-2** (`invoices/+page.svelte`, bouton *Nouvelle facture*, en-tête) se développe **avant ou après**, la seconde résout (zones distinctes). Contrôler que **R1703 et R1704 sont libres** sur toutes les branches (`git grep -hoE "% R[0-9]{3,5}"` sur `refs/heads` et `refs/remotes`).
- [ ] **T1** — Tests rouges (unitaires), sur promesses différées là où l'ordre compte (modèle : `invoices-list-page.test.ts:716-717` ; `supplier-invoices-list-page.test.ts` à l'équivalent) : `invoices-list-page.test.ts` (AC1 à AC4, AC6 ; **réécriture de `:714-729`**) et `supplier-invoices-list-page.test.ts` (AC5, AC6) ; une erreur simulée par `mockRejectedValueOnce(new ApiError(…))`, par `new Error('boom')`, puis par une `ApiError` de message `''` (AC2) ; `toHaveBeenLastCalledWith` sur tous les paramètres de AC3. Tests propres aux fournisseurs : erreur, changement de case, lecture en attente → pas de `supplier-invoices-empty`, « Chargement… » visible ; **inverse** : tableau affiché, tri → le tableau reste. Commit `refs #1987`. **Mutations** à jouer, chacune tuée par un test nommé : (1) retirer la remise à zéro de `loadError` ; (2) inverser `loadError` et le vide dans le rendu ; (3) supprimer `items = []` au `catch` des fournisseurs ; (4) *Réessayer* qui relit avec `offset: 0` ; (5) une réponse périmée qui pose l'erreur (sans le test de `seq`) ; (6) remettre le toast ; (7) `loading = true` sans le `&& items.length === 0` (le tableau disparaît au tri) ; (8) `loadError` vidé après la garde de plage.
- [ ] **T2** — `Notice` : `ui/notice/` (`notice.svelte`, `index.ts`, `notice.test.ts`), `notice-inventory.test.ts`, section `/design-system`. Commit `refs #1987`.
- [ ] **T3** — Factures client : `loadError`, `catch` (`errorMessageOf`, sans `notifyError`), rendu `Notice` + bouton (diff **minimal** : la déclaration d'état `:55`, `load()` `:196-256`, le rendu `:497-503`, l'import de `Notice` et d'`errorMessageOf`).
- [ ] **T4** — Factures fournisseurs : `errorMsg` → `loadError`, `errorMessageOf`, `items = []` et `total = 0` au `catch`, `Notice`, bouton, `loading = true` en tête de lecture, rendu `{#if loading && items.length === 0}`, `reload()`.
- [ ] **T5** — i18n : quatre clés × quatre locales (`crates/kesh-i18n/locales/*/messages.ftl`), `invoices-list-page-i18n.test.ts`, recomptage de `sitesTotal` (`i18n-keys.test.ts`, valeur lue à `:1535` avant le patch).
- [ ] **T6** — **Manuel**, le `.tex` seul (les PDF se régénèrent à la release ; DE/IT/EN : hors de la story) :
  - `docs/manual/fr/chapitres/utilisateur/facturation.tex`, **à la suite de la phrase de R467** (« Sans facture à montrer… “Aucune facture.” ») : « Si la liste n'a pas pu être chargée (coupure du réseau, erreur du serveur), Kesh affiche un avis d'erreur à la place de la liste, avec le bouton \emph{Réessayer}~; il ne montre jamais « Aucune facture. » dans ce cas. % R1703 » ;
  - `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, **à la suite de la phrase des listes filtrées vides** (`:628`) : « Si la liste n'a pas pu être chargée (coupure du réseau, erreur du serveur), Kesh affiche un avis d'erreur à la place de la liste, avec le bouton \emph{Réessayer}~; il ne dit jamais qu'il n'y a aucune facture fournisseur dans ce cas. % R1704 » ;
  - **PDF aplati** (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`) : aucune phrase ne promet une liste vide en cas d'échec ; R467 ne vise que l'absence de facture.
- [ ] **T7** — E2E (`frontend/tests/e2e/liste-factures-erreur-de-chargement.spec.ts`) : intercepter `**/api/v1/invoices*` puis `**/api/v1/supplier-invoices*` (`route.fulfill({ status: 500, … })` à la première lecture, **puis `route.continue()`** après un compteur ; le 500 n'est pas repris par `api-client`, seuls 503, réseau et délai le sont), vérifier l'avis et l'absence de « Aucune facture. », cliquer *Réessayer*, vérifier le tableau. Sélecteurs par `data-testid` (`e2e-selecteurs-traduits.test.ts`), `LANG=fr_CH.UTF-8`. Recette visuelle (AC10) et gates : `cargo fmt`/`clippy` si `.ftl` touche un test Rust (`textes_coherents`), `npm run check`, `lint-i18n-ownership`, `test:unit` (dont `i18n-keys`, `invoices-list-page-i18n`, `i18n-un-repli-par-cle`, `gabarit-inventory`, `tableaux-inventory`, `e2e-selecteurs-traduits`, `erreurs-en-texte`, `jetons-non-definis`), `build`, E2E complet au dernier commit de code, gate complet au push. Le Dev Agent Record n'affirme que ce qui a tourné.

## Recoupements (déclarés)

- **101-2** (#1986, `invoices/new` rôle consultation ; `backlog`, sans fiche) : touche `invoices/+page.svelte` (bouton *Nouvelle facture*, en-tête). La 101-3 touche la déclaration d'état (`:55`), `load()` (`:196-256`) et le rendu (`:497-503`), **ni l'en-tête ni les filtres**. Aucun ordre imposé ; la seconde branche résout, en gardant les deux.
- **Epic 99 et Epic 100 sont dans la branche** : la 98-4 (tableau commun, `done`) a remanié la liste (`Table.SortHead`, tableau conservé pendant une relecture), la 98-6 les dates (`DateInput`), la **98-7 rend les toasts d'erreur persistants** (`notifyError` : `duration: Number.POSITIVE_INFINITY`, `closeButton: true`) : c'est l'une des raisons de retirer le toast (Q4), deux avis persistants coexisteraient. La 98-4 n'absorbe pas la 101-3 : son `catch` est resté identique.
- **S-3 de la charte** (`Notice` à quatre tons, déploiement sur les bandeaux du cadre) : la 101-3 en livre la forme minimale (deux tons) ; la S-3 la reprend.
- **PR #1997 (Epics 81 à 83)** : le kickoff dit qu'elle ne touche pas la liste des factures ; à recontrôler à T0 sur l'arbre de la branche de release.

## Hors périmètre : les autres listes qui confondent erreur et vide (une issue chacune, ouvertes par l'orchestrateur)

Méthode : **partir du symptôme**, sur l'ensemble clos des `.svelte` de `frontend/src/routes` et `frontend/src/lib/features` qui portent un rendu de vide (`EmptyState`, `-empty`, `.length === 0`), soit 57 fichiers à `ab0bd24c8` (`find … | xargs grep -lE "EmptyState|-empty|\.length === 0\}|\.length === 0 \?" | wc -l`) ; pour chacun, le `catch` ou l'état d'erreur de lecture, puis le rendu du vide ; **forme comprise** : `catch` qui vide la liste, `catch` qui ne la vide pas (vide au premier chargement), `Promise.allSettled` rejeté, `catch {}` muet. **Lu au code, non joué.** Recoupé avec `charte-interface-ecarts.md`. Une issue par écran, P2 pour un vide trompeur (décision Q12 de la charte), recherche `--state all` avant l'ouverture ; **l'ouverture n'attend plus aucune décision**.

**Défaut : l'erreur de lecture finit en état vide** (écran | `catch` | rendu du vide) :

| Écran | `catch` | Rendu du vide |
|---|---|---|
| `invoices/due-dates/+page.svelte` | `:239-252` (toast si `ApiError`, `items = []`, KPI à zéro) | `:581-585` « Aucune facture à afficher. » |
| `invoices/reminders/+page.svelte` | `:124-128` (toast si `ApiError`, `groups = []`) | `:357-359` « Aucune facture à rappeler. » |
| `journal-entries/+page.svelte` | `:169-172` (`allSettled` rejeté → `entries = []`, aucun message) | `:628-630` « Aucune écriture saisie pour l'instant » |
| `accounts/+page.svelte` | `:234-241` (toast seul ; liste `[]` à la première lecture) | `:700-701` « Aucun élément trouvé. » |
| `users/+page.svelte` | `:97-103` (toast seul, texte en dur) | `:384` « Aucun utilisateur trouvé. » |
| `contacts/+page.svelte` | `:312-319` (toast seul) | `:1080-1084` `contact-empty-list` |
| `products/+page.svelte` | `:229-237` (toast seul) | `:665` `product-empty-list` |
| `settings/fiscal-years/+page.svelte` | `:183-191` (toast seul) | `:594` « Aucun exercice comptable. » |
| `reconciliation/+page.svelte` | `:31-32` (`catch` muet, `bankAccounts = []`) | `:54-59` « Aucun compte bancaire configuré. » |
| `settings/+page.svelte` | `:749-751` (`catch` muet) | `:1463-1464` « Aucune organisation configurée. Complétez l'onboarding. » |
| `accounts/groups/+page.svelte` | `:89-90` (toast seul, `accounts = []`) | `:253-255` (grille à colonnes vides) |
| `bank-import/+page.svelte` | `:40-41` (`catch` muet, `bankAccounts = []`) | liste de choix de comptes vide, sans message (`BankImportUpload`) |

**Défaut étroit : l'erreur d'API s'affiche, une autre exception laisse le vide** (même défaut que les factures fournisseurs, sans *Réessayer* ; lecture au montage seulement, donc vide au premier chargement) :

| Écran | `catch` | Rendu |
|---|---|---|
| `credit-notes/+page.svelte` | `:24-25` | `:40-41` (erreur) puis le vide |
| `payment-batches/+page.svelte` | `:103-104` | `:329-330` (erreur) puis le vide |
| `supplier-invoices/import/+page.svelte` | `:212-213` | `:522-523` (erreur), vide `imported-empty` |

**Sain** (un état d'erreur visible existe ; l'absence de *Réessayer* relève de TA7 sans être le symptôme) : `audit-log/+page.svelte:341-342` ; `open-items/OpenItemsScreen.svelte:515` ; `bank-accounts/+page.svelte:1617-1618` ; `settings/api-keys/+page.svelte:299-300` ; `settings/vat-rates/+page.svelte:291` ; `settings/projects/+page.svelte:464` ; `reconciliation/rules/+page.svelte:88` ; `lib/features/provider/ProviderReviewPage.svelte:406-407` (donc `reconciliation/stripe`, dont les `catch` de `:88-95` sont des listes d'aide) ; `exchange-rates/ExchangeRatesScreen.svelte:406-407, :459-460` ; `mcp-server/McpKeysSection.svelte:357` ; `mcp-sends/McpSendsList.svelte:57` ; `mcp-prompts/McpPromptsList.svelte:196` ; `bank-import/BankProfileList.svelte:53-54` ; `contacts/ContactPersonsManager.svelte:114` ; `bank-import/manual/+page.svelte:29-31, :68` (`loadFailed`) ; `routes/(app)/+page.svelte` (accueil : `LoadState` par carte, `:28`, `:162`) ; `settings/opening-balances/+page.svelte:630-653` (avec *Réessayer*) ; les écrans de rapprochement (`ReconciliationProposals`, `GroupSettlementModal`, `LinkSettlementModal` : `errorMsg` par `errorMessageOf`) ; `settings/dunning/+page.svelte`, `lib/features/fiscal-years/RevaluationPanel.svelte`, `imported-supplier-invoices/AttachDocumentPicker.svelte` (états d'erreur propres, repérés par `grep` de `loadError`/`errorMsg`, non relus ligne à ligne : angle mort assumé). `reports/+page.svelte` : aucun *Réessayer* après une erreur de chargement (#1728, TA7 seul).

**Hors sujet** : les `.catch(() => (x = []))` des **listes d'aide** (comptes de contrepartie, projets, `reports/+page.svelte:173, :180`, `invoices/due-dates/+page.svelte:148, :151`, `invoices/[id]/+page.svelte`, modales de rapprochement), traités à la 89-8 (`AccountAutocomplete`, `loadError` + `onRetry`). Les écrans sans `catch` ni état propre (`lib/features/homepage/*Card`, `open-items/OpenItemsTable`, `reminders/ReminderHistory`, `reports/*View`) reçoivent leurs données d'un parent déjà classé.

## Version, migration, contrat de l'API

Aucune migration, aucun changement de l'API ni de `kesh-api`. Version : `c`.

## Modules (règle de splitting)

`frontend` (routes `invoices` et `supplier-invoices`, `ui/notice`, tests), `kesh-i18n` (catalogues), manuel (`.tex`). Trois, sous la borne de cinq.

## Charte d'interface

Règles exercées : **TA7** (avis d'erreur à la place du tableau, avec *Réessayer*), **TA6** (l'ancien contenu reste pendant une relecture : le tableau déjà affiché ne disparaît pas), **AC4** (icône et texte), **AC7** (`role="alert"`), **ME4** (une icône, une phrase, au plus une action), **ME6** (ni code ni statut), **ME2** (le toast d'erreur, devenu persistant par la 98-7, est retiré : un seul avis). Bouton `variant="outline" size="sm"`, jamais un lien. Aucun nouveau jeton de couleur, aucun `dark:` (Kesh n'a pas de thème sombre ; `jetons-non-definis.test.ts`). **Écart laissé** : les tons « information » et « réussite » de `Notice` (S-3).

## Dev Notes

- `isApiError` reste importé dans la page client (suppression, `:324`). `Button` : `$lib/components/ui/button` ; `errorMessageOf` : `$lib/shared/utils/error-message`.
- Ne pas toucher `EmptyState` (son commentaire dit déjà de ne pas l'employer pour une erreur).
- **Concurrence** : la page client incrémente `loadSeq` ; l'erreur ne se pose que si `seq === loadSeq` (déjà le cas du `catch`) ; la page fournisseurs utilise `requestSeq`. Une relecture déclenchée par *Réessayer* passe par la même fonction : pas de second chemin.
- La page fournisseurs relit par un `$effect` qui lit l'adresse (`:267`) : *Réessayer* rappelle `load(...)` avec les valeurs courantes (`reload()`), sans naviguer.
- **401** : `api-client` redirige vers `/login` avant de jeter ; ni `goto` ni cas particulier dans le `catch`.
- **Estimation** : 4 h dont `Notice` et E2E ; le gain est dans les tests rouges (T1).

### Références

- #1987 ; `charte-interface.md` (TA6, TA7, AC4, AC7, ME2, ME4, ME6, § 13, § 15 Q4 et Q12) ; `charte-interface-ecarts.md` (`:39`, `:304`) ; `98-3-gabarit-de-page.md` ; `98-7-erreurs-qui-restent.md` ; `ui/empty-state/empty-state.svelte` (commentaire) ; `settings/opening-balances/+page.svelte:630-653` ; `bank-accounts/+page.svelte:1617-1618` ; `tests/e2e/error-messages.spec.ts:95-115`.

## Questions au Project Lead

- **Q1 (composant partagé) et Q2 (toast) : tranchées le 2026-12-15** (voir *Décisions de Guy*). Plus de question ouverte.

## Notes de version

*Pour le CHANGELOG, assemblé à l'intégration.* **Corrigé** : sur les listes des **factures** et des **factures fournisseurs**, une erreur de chargement (coupure, erreur du serveur) ne s'affiche plus comme « Aucune facture » : un avis d'erreur reste à l'écran, à la place de la liste, avec un bouton *Réessayer* ; l'ancien message qui disparaissait seul est retiré. Sans effet sur les comptes. Sans migration, sans changement de l'API.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-14 — Fiche rédigée (Opus 5.5). Ancres relues à `b3a771596`.
- 2026-12-15 — **Remédiation de la passe P1 de validation (Opus ; 0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW), faite par Opus 5.5 ; branche réancrée par deux fusions de `epic/101-corrections-0270` (`6e1fc5ec5` puis `61c75ab08`, tête `ab0bd24c8`) ; toutes les ancres relues à `ab0bd24c8`.**
  - **Décisions de Guy du 2026-12-15, qui ouvrent une boucle de validation neuve** (contenu neuf décidé en cours de boucle, déclaré au moment où elle s'ouvre) : Q3 (avis d'erreur = composant d'avis standard de la charte, TA7), Q4 (toast d'erreur retiré), autres listes hors périmètre une issue chacune (inventaire clos refait). Conséquence : `Notice` n'existant pas, la fiche le crée au plus petit (deux tons) ; périmètre accru (nouveau composant, sa garde, sa section de `/design-system`), modules inchangés (trois).
  - **M1** : le test de la 99-4 (`invoices-list-page.test.ts:714-729`, rejet à `:725`, « Aucune facture. » attendue à `:727`) est nommé **à réécrire** (AC6, T1) ; `supplier-invoices-list-page.test.ts` : `grep` de rejet vide, rien à réécrire.
  - **M2** : `loading = true` en tête de lecture **et** rendu `{#if loading && items.length === 0}` (jamais `{#if loading}` seul) ; deux tests nommés (erreur puis filtre en attente ; tableau conservé au tri) et la mutation (7).
  - **M3** : `errorMessageOf(err, repli)` remplace le ternaire `isApiError` ; test d'une `ApiError` de message vide (AC2) ; motif décrit en état des lieux 5, le bloc d'`opening-balances` n'étant plus le modèle.
  - **M4** : charte lue (TA6, TA7, AC4, AC7, ME2, ME4, ME6, Q4, Q12) ; section « Charte d'interface » réécrite ; Q1 et Q2 tranchées par Guy, sections supprimées.
  - **M5** : recoupements réécrits sur l'arbre fusionné (Epics 99 et 100 dans la branche, 98-4 `done`, 98-7 toasts persistants) ; ancres reprises ; T0 simplifié.
  - **M6** : inventaire clos refait **partant du symptôme** (57 fichiers à rendu de vide, `catch` qui vide ou non, `allSettled`, `catch {}`) : 12 écrans en défaut, 3 en défaut étroit, une liste de sains, les listes d'aide hors sujet ; le regroupement en une seule issue est retiré (une issue par écran, P2, `--state all`) ; l'ouverture n'attend plus de décision. Les factures fournisseurs relèvent de la même story (même famille, même symptôme, contrôle demandé par l'issue).
  - **L1** : 401 écrit en état des lieux 3 et Dev Notes, chaîne « Session expirée » en angle mort (d). **L2** : `paused` et `paymentStatus` ajoutés à AC3 et au test de *Réessayer*. **L3** : `loadError = ''` en tête de `load()`, avant les gardes ; course de la garde en angle mort (c) ; mutation (8). **L4** : angle mort (b). **L5** : huit mutations en T1, promesses différées, gardes vitest citées en T7. **L6** : R1703 (facturation, après R467) et R1704 (fournisseurs, après `:628`), phrases exactes en T6, libres au 2026-12-15 sur toutes les branches (R1702 pris), recontrôle en T0 ; PDF aplati : aucune promesse de vide. **L7** : `total = 0` ajouté à AC5. **L8** : « avant ou après la 101-2 ; la seconde résout ». **L9** : méthode de provocation de l'erreur (interception de route) en AC10.
  - Décomptes recomptés depuis la source : 57 fichiers à rendu de vide (`find … | xargs grep -lE … | wc -l`, à `ab0bd24c8`) ; 12 + 3 écrans en défaut ; `sitesTotal` `4423` à `:1535` (valeur de départ, à recompter au développement).
  - **Status inchangé** : la boucle neuve commence à la passe 1 (Sonnet, contexte frais, jamais ciblée).
