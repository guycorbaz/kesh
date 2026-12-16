# Story 105-2 : Les listes des contacts, des articles et des utilisateurs ne montrent plus une erreur de chargement comme une liste vide (#2122, #2123, #2121)

Status: drafted

*Fiche rédigée le 2026-12-16 (`bmad-create-story`, Sonnet 5.5). Worktree `/home/gcorbaz/devel/kesh-e105`, branche d'epic `epic/105-deploiement-motifs-101` (tête `50ef4009a`, qui contient la 101-3 fusionnée à `0e236c79f`). Tout le code cité est lu à cette tête. Issues **#2122** (contacts), **#2123** (articles), **#2121** (utilisateurs), toutes `bug`, P2. Sans migration, sans changement d'API : frontend, catalogues i18n, manuel.*

## Story

En tant qu'utilisateur (Administrateur pour les utilisateurs) qui ouvre une liste après une coupure réseau ou une erreur du serveur,
je veux que l'écran dise que la liste n'a pas pu être chargée et m'offre *Réessayer*,
afin de ne pas lire « Aucun contact », « Aucun produit » ou « Aucun utilisateur trouvé » et croire que mes données ont disparu.

## Le motif à reprendre (101-3, `101-3-factures-erreur-de-chargement.md`, code à `0e236c79f`)

Il n'est pas réinventé :

- composant `Notice` (`frontend/src/lib/components/ui/notice/notice.svelte`, ton `erreur` seul, `role="alert"`, icône **et** texte, slot `action`, aucune classe reçue) ;
- un état `loadError` (texte, `''` si aucune erreur), remis à `''` **juste avant la vraie lecture** ; au `catch`, `loadError = errorMessageOf(err, i18nMsg('<clé>', '<repli>'))` (`$lib/shared/utils/error-message`) : **toujours un texte**, y compris pour une exception qui n'est pas une `ApiError` ; `items = []`, `total = 0` ; **plus de toast d'erreur de lecture** (un seul message : l'avis) ;
- rendu : `loading` (« Chargement… ») → `loadError` (`Notice` + bouton *Réessayer* `Button variant="outline" size="sm"` qui rappelle la même fonction de lecture avec les paramètres courants) → liste vide → tableau ; **jamais** le message de liste vide tant que `loadError` est posé ; pas de pagination ni de compteur sous un avis ;
- **état initial** : `loading` vaut `true` à l'ouverture, pour que l'écran ne dise jamais « Aucun … » avant la première lecture ;
- garde `frontend/src/lib/components/ui/notice-inventory.test.ts` : liste close des fichiers qui emploient `Notice` (`EMPLOIS`, `:30-33`, aujourd'hui les deux pages de factures).

## L'état des lieux, au code (lu à `50ef4009a`)

1. **Contacts** — `frontend/src/routes/(app)/contacts/+page.svelte`. `loading = $state(false)` (`:64`). `loadContacts()` (`:294-322`) : `loading = true`, `listContacts(query)` (`:309`), `contacts = result.items; total = result.total` ; le `catch` (`:312-317`) n'appelle que `notifyError(...)` (message de l'`ApiError`, sinon « Erreur inattendue. ») **sans toucher `contacts` ni `total`** : au premier chargement la liste reste vide, après une première lecture réussie la liste périmée reste affichée. Le `$effect` de `:324` relit à chaque changement de filtre, de tri, de page ou d'archivés (`:325-341`, `loadContacts()` appelée dans `untrack`). `loadContacts()` est aussi rappelée après chaque mutation (`:653`, `:658`, `:874`, `:880`, `:896`, `:913`, `:923`, `:938`). Rendu du tableau : conteneur `:1052`, `{#if loading}` ligne « … » (`:1078-1079`), `{:else if contacts.length === 0}` → `contact-empty-list` « Aucun contact. Créez votre premier contact… » (`:1080-1087`), tableau (`:1088-1145`), pagination `:1149-1157`. **Les deux autres lectures `listContacts` de la page** (`:401` sonde « nom proche », `:437` sonde IDE) sont des **aides à la saisie**, hors périmètre (voir *Inventaire*).
2. **Articles** — `products/+page.svelte`. `loading = $state(false)` (`:85`). `loadProducts()` (`:211-238`) : `const seq = ++loadSeq` (`:212`), garde de réponse périmée avant la pose (`:226`) et au `catch` (`:230`), puis `notifyError(...)` seul (`:231-235`), **sans toucher `products` ni `total`** ; `finally` : `if (seq === loadSeq) loading = false` (`:237`). Le `$effect` de `:241` attend que `onMount` ait lu l'adresse (`:109-115`). Rendu : tableau `:627`, `{#if loading}` (`:663`), `{:else if products.length === 0}` → `product-empty-list` (`:665-672`), pagination `:719-735`.
3. **Utilisateurs** — `users/+page.svelte` (page Admin : `users/+page.ts:6-9` renvoie les autres rôles vers `/`). `loading = $state(false)` (`:49`). `loadUsers()` (`:91-106`) : `apiClient.get('/api/v1/users?limit=…&offset=…')`, `catch` : `toast.error(err.message)` ou `toast.error('Erreur inattendue.')` (**texte en dur**, `svelte-sonner` direct, non `notifyError`), `users` et `total` intacts. Lecture initiale par `$effect` dès que `authState.isAuthenticated` (`:312-316`) ; relue après création, modification, désactivation et réinitialisation (`:159`, `:206`, `:239`, `:287`) et aux pages (`:110`, `:116`). Rendu : `{#if loading && users.length === 0}` « Chargement… » (`:333-334`), sinon `Table.Root data-testid="user-table"` (`:336`) dont le vide « Aucun utilisateur trouvé. » est l'`{:else}` du `{#each}` (`:382-385`) ; pagination `:390-399` (seulement si `total > PAGE_SIZE`).
4. **Les trois défauts, dits d'un mot** : la lecture échoue, `loading` retombe, la liste est vide, et l'écran affiche son message de liste vide (« Aucun contact… », « Aucun produit… », « Aucun utilisateur trouvé. ») avec, au mieux, un toast qui se ferme (les contacts et les articles passent par `notifyError`, persistant depuis la 98-7 ; les utilisateurs par `toast.error`, **non** persistant : `grep -nF "toast.error" "frontend/src/routes/(app)/users/+page.svelte"`).
5. **Tests existants** : `contacts/contacts-page.test.ts` (1299 lignes ; `$lib/shared/utils/i18n.svelte` mocké pour rendre le **repli français**, `:21-25` ; `notifyError` mocké `:27-30`), `products/products-page.test.ts` (739 lignes, mêmes mocks `:34-47`), `users/users-page.test.ts` (garde `+page.ts` seulement) et `users-roles-page.test.ts`, `users-dates-page.test.ts`, `users-password-length-page.test.ts`. **Aucun** test existant ne fige le défaut (`grep -nF "contact-empty-list"` et `product-empty-list` sur les `*.test.ts` est à rejouer en T0 ; le pendant de `invoices-list-page.test.ts:714-729` n'existe pas ici).
6. **Catalogues** : `contact-empty-list` (`fr-CH/messages.ftl:588`), `product-empty-list` (`:654`) ; **aucune** clé `users-*` pour la liste (les clés `users-password-*` seules, `:2971-2972`). Les clés du motif existent pour les factures : `invoice-list-load-error` / `invoice-list-retry` (`:751-752`), `supplier-invoices-load-error` / `-retry` (`:3475-3476`) : **une clé de message et une clé de bouton par page** (liste fermée des tests i18n et règle « une clé, un propriétaire »).

## Décision de conception

Le motif ci-dessus, **écran par écran**, au plus petit diff :

- **Contacts** : `loading = $state(true)` (`:64`) ; `let loadError = $state('')` ; `loadContacts()` pose `loadError = ''` en tête (avant `loading = true`), et au `catch` : `loadError = errorMessageOf(err, i18nMsg('contact-list-load-error', "Les contacts n'ont pas pu être chargés."))`, `contacts = []`, `total = 0`, **sans `notifyError`**. Rendu : le **conteneur du tableau et la pagination** (`:1052-1157`) sont remplacés, quand `loadError` est posé, par `<Notice tone="erreur" data-testid="contact-list-load-error">` + `action` `<Button variant="outline" size="sm" data-testid="contact-list-retry" onclick={loadContacts}>` ; les **filtres restent affichés** au-dessus (en changer relit la liste par le `$effect` et lève l'avis). Le rendu du tableau garde son ordre `{#if loading}` → `{:else if contacts.length === 0}`.
- **Articles** : `loading = $state(true)` (`:85`) ; `loadError` ; remis à `''` en tête de `loadProducts()` (après `++loadSeq`) ; au `catch`, **après** la garde `seq !== loadSeq` (`:230`), `loadError = errorMessageOf(err, i18nMsg('product-list-load-error', "Les articles n'ont pas pu être chargés."))`, `products = []`, `total = 0`. `data-testid` : `product-list-load-error`, `product-list-retry`. Même rendu (conteneur `:627-717` et pagination `:719-735`).
- **Utilisateurs** : `loading = $state(true)` (`:49`) ; `loadError` ; remis à `''` en tête de `loadUsers()` ; au `catch`, `loadError = errorMessageOf(err, i18nMsg('users-load-error', "Les utilisateurs n'ont pas pu être chargés."))`, `users = []`, `total = 0`, **sans `toast.error`**. Rendu : `{#if loading && users.length === 0}` (`:333`) → `{:else if loadError}` → `Notice` (`data-testid="users-load-error"`) + bouton (`users-retry`, qui rappelle `loadUsers()` **avec l'`offset` courant**) → `{:else}` le tableau. Le bouton *Nouvel utilisateur* de l'en-tête reste affiché (il ne dépend pas de la liste). L'import `toast` reste (autres emplois : à vérifier au grep de T0).
- **Les trois écrans, ce qui ne change pas** : le texte d'une erreur d'API est celui du serveur (ME6 : la page n'ajoute ni code ni statut) ; un **401** est géré par `api-client` avant que l'erreur n'arrive (redirection vers `/login`), ni `goto` ni cas particulier au `catch` ; `errorMessageOf` journalise une exception ordinaire.
- **`Notice` n'est pas modifié.** `notice-inventory.test.ts` : `EMPLOIS` reçoit les trois pages (1 emploi chacune).

**Messages** (6 clés neuves, quatre locales `fr-CH`, `de-CH`, `it-CH`, `en-CH`, repli français) : `contact-list-load-error`, `contact-list-retry`, `product-list-load-error`, `product-list-retry`, `users-load-error`, `users-retry` (« Réessayer »). Les traductions DE, IT et EN se calquent sur celles des factures (`invoice-list-load-error` : « Die Rechnungen konnten nicht geladen werden. », « Non è stato possibile caricare le fatture. », « The invoices could not be loaded. » ; bouton « Erneut versuchen », « Riprova », « Retry »).

**Angles morts assumés** (cas rares sans effet sur les comptes ni sur les données, écrits ici et non codés ; décision de Guy du 2026-12-04) :

- (a) après *Réessayer*, le bouton disparaît (« Chargement… » le remplace) et le focus retombe sur la page ;
- (b) **contacts et utilisateurs n'ont pas de jeton de séquence** (`loadSeq` n'existe que chez les articles, `:133`) : deux lectures qui se chevauchent peuvent se poser dans le désordre ; défaut **antérieur** à la story, la story n'en crée aucun nouveau (un avis d'erreur peut seulement apparaître ou disparaître un instant avant la lecture la plus récente). Pas de jeton ajouté ; les articles gardent le leur et le test de la réponse périmée ;
- (c) une lecture qui suit une **mutation** réussie (création, archivage, désactivation…) et qui échoue montre l'avis à la place de la liste, la mutation, elle, est faite : l'avis le dit (la liste n'a pas pu être chargée), *Réessayer* relit ; cas rare, aucun compte faussé ;
- (d) une erreur sur la page 2 vide la liste et la pagination : *Réessayer* relit la **même** page (offset conservé) ; seul un changement de filtre ou de tri (qui remet l'`offset` à 0) ramène à la première.

## Inventaire clos des lectures (consigne de la dérogation : toutes les lectures du `load`, pas la seule liste principale)

| Écran | Lecture | Rôle | Traitement |
|---|---|---|---|
| contacts | `listContacts(query)` `:309` | **la liste** | **dans la story** |
| contacts | `listContacts({search…})` `:401` | sonde « nom proche » à la saisie | hors périmètre : aide à la saisie, son `catch` est propre à la sonde |
| contacts | `listContacts({search: ide…})` `:437` | sonde IDE à la saisie | hors périmètre : idem |
| contacts | `getContact(…, {retry:false})` `:850` | relecture d'une fiche en conflit | hors périmètre : fiche, pas liste |
| articles | `listProducts(query)` `:224` | **la liste** | **dans la story** |
| articles | `getVatRates` (état `vatLoadState`, `:52`) et `fetchAccounts` (`accountsLoadError`, `:859`) | aides du formulaire | hors périmètre : ont déjà leur état d'erreur propre (89-8) |
| utilisateurs | `apiClient.get('/api/v1/users…')` `:94` | **la liste** | **dans la story** |

*Lu au code, non joué ; à rejouer en T0 par `grep -nE "await (list|get|fetch)|apiClient.get" <fichier>` sur chacun des trois fichiers.*

## Critères d'acceptation

Chaque AC vaut **pour chacun des trois écrans**, avec ses `data-testid` (`<ecran>` : `contact-list`, `product-list`, `users`) ; **un test par écran et par AC** (dérogation de l'Epic 105).

1. **AC1 — Erreur d'API.** La lecture de la liste rejette une `ApiError` (503, coupure, 500) : l'écran montre le message de l'erreur dans `Notice` (`role="alert"`, icône, `data-testid="<ecran>-load-error"`) et le bouton *Réessayer* (`<ecran>-retry`) ; le message de liste vide (`contact-empty-list`, `product-empty-list`, « Aucun utilisateur trouvé. ») est **absent** ; ni tableau, ni pagination ; **aucun toast** (`notifyError` pour contacts et articles, `toast.error` pour les utilisateurs : jamais appelés).
2. **AC2 — Exception ordinaire.** Rejet d'une `Error('boom')`, ou d'une `ApiError` de `message: ''` : même avis, avec le **texte de repli** de la clé de la page (jamais le message de liste vide, jamais un avis vide).
3. **AC3 — Réessayer.** Clic : **une** nouvelle lecture part, **avec les mêmes paramètres** (contacts : `search`, `contactType`, `isClient`, `isSupplier`, `includeArchived`, `sortBy`, `sortDirection`, `limit`, `offset` ; articles : `search`, `includeArchived`, `sortBy`, `sortDirection`, `limit`, `offset` ; utilisateurs : `limit` et `offset` de l'URL de la requête) ; succès → le tableau (ou le message de liste vide si la liste est réellement vide), l'avis disparaît ; échec → l'avis revient. Le test part d'une page **autre que la première** (offset non nul) pour qu'un `offset: 0` soit vu.
4. **AC4 — Un changement de filtre ou de page lève l'erreur ; l'état initial n'est jamais un vide.** Contacts et articles : après une erreur, changer un filtre (ou la recherche, ou le tri) relit la liste ; succès → l'avis disparaît. Utilisateurs : *Réessayer* seul (pas de filtre ; la pagination est masquée sous l'avis, angle mort (d)). **Scénario imposé, des trois côtés** : tableau affiché (première lecture **réussie**), puis erreur à la lecture suivante, puis relecture en attente (promesse différée) → « Chargement… » visible, **aucune ligne de l'ancien tableau** ; le test ne part jamais d'une erreur initiale (liste déjà vide : l'oubli de `items = []` survivrait). **État initial** : lecture en attente (promesse différée, jamais résolue) → « Chargement… », ni message de liste vide ni tableau ; ce test rougit avant le correctif de `loading`. Articles : une réponse périmée (`loadSeq`) ne pose ni n'efface l'erreur (test sur deux promesses différées résolues dans le désordre).
5. **AC5 — Les listes vides restent des listes vides.** Réponse 200 sans élément : `contact-empty-list`, `product-empty-list`, « Aucun utilisateur trouvé. », **à l'octet** de leur texte actuel. Aucun test existant ne change (à vérifier par le gate).
6. **AC6 — Inventaire.** `notice-inventory.test.ts` : `EMPLOIS` égale les cinq pages (les deux de factures, plus `contacts`, `products`, `users`), un emploi chacune.
7. **AC7 — Quatre locales.** Les six clés existent en `fr-CH`, `de-CH`, `it-CH`, `en-CH` (garde `i18n-keys.test.ts` ; `sitesTotal` recompté depuis la source, lu à `i18n-keys.test.ts:1538` avant le patch : 4425) ; `lint-i18n-ownership` vert ; le domaine de chaque clé pris par le test `i18n-un-repli-par-cle.test.ts` (à contrôler en T0 : les trois pages y figurent-elles ?).
8. **AC8 — Manuel.** La règle visible est écrite **une fois** (T5), sous réserve de la question Q1.
9. **AC9 — Recette visuelle.** Captures des états touchés, sur base de démonstration (hors dépôt, `/home/gcorbaz/devel/kesh-gate-logs/s105-2/`) : pour chacun des trois écrans, l'avis d'erreur, la liste après *Réessayer* réussi, la liste réellement vide ; erreur provoquée par **interception de route** dans un script Playwright de capture, jamais en arrêtant le backend de la base de démonstration.

## Tâches (tests d'abord)

- [ ] **T0** — Étape 0 : contrôler que `epic/105-deploiement-motifs-101` n'a pas avancé (`git merge-base --is-ancestor 50ef4009a HEAD`) ; relire les ancres des trois pages ; rejouer `grep -nF "contact-empty-list" -r frontend/src --include=*.test.ts` (et `product-empty-list`) pour confirmer qu'aucun test ne fige le défaut ; rejouer l'inventaire des lectures ; lire `git diff main...origin/epic/72-comptes-clients -- "frontend/src/routes/(app)/contacts"` et le diff des Epics 70 (`products`) **si ces branches existent** (le kickoff signale le recoupement de `products/+page.svelte` avec la 70-1b-1, `epic-105-…md:106` et `:124-125`) : la seconde branche résout, en gardant les deux ; contrôler que les numéros `R…` choisis en T5 sont libres sur `refs/heads` et `refs/remotes` (`git grep -hoE "% R[0-9]{3,5}"`, dernier lu : R1711).
- [ ] **T1** — Tests **rouges** (unitaires), un fichier de test par page (ajouts à `contacts/contacts-page.test.ts`, `products/products-page.test.ts` ; **nouveau** `users/users-page-load-error.test.ts`, car `users-page.test.ts` ne teste que la garde de route), sur promesses différées là où l'ordre compte (modèle : `invoices/invoices-list-page.test.ts`, tests de la 101-3) : AC1 à AC5 par écran, `toHaveBeenLastCalledWith` sur tous les paramètres de l'AC3, scénario imposé de l'AC4. Pour les utilisateurs, `apiClient.get` est simulé (`vi.mock('$lib/shared/utils/api-client')`) et `toast.error` espionné. Commit `refs #2122 #2123 #2121`.
- [ ] **T2** — **Contacts** : `loading = true` initial, `loadError`, `catch`, rendu `Notice` + bouton (diff minimal : `:64`, `:294-322`, `:1051-1157`, imports `Notice` et `errorMessageOf`). Commit `refs #2122`.
- [ ] **T3** — **Articles** : même chose (`:85`, `:211-238`, `:627-735`). Commit `refs #2123`.
- [ ] **T4** — **Utilisateurs** : même chose (`:49`, `:91-106`, `:333-400`). Commit `refs #2121`.
- [ ] **T5** — i18n : six clés × quatre locales (`crates/kesh-i18n/locales/*/messages.ftl`, à côté des clés voisines `contact-empty-list` / `product-empty-list` / `users-password-*`), `notice-inventory.test.ts` (`EMPLOIS`), recomptage de `sitesTotal` (`i18n-keys.test.ts:1538`), contrôle `i18n-un-repli-par-cle.test.ts`. `cargo fmt`/`clippy` seulement si un test Rust (`textes_coherents`) lit les `.ftl` touchés (le dire au Dev Agent Record).
- [ ] **T6** — **Manuel** (`.tex` seul ; PDF et DE/IT/EN hors de la story) : voir *Tâche « Manuel »*.
- [ ] **T7** — E2E : `frontend/tests/e2e/listes-contacts-articles-utilisateurs-erreur-de-chargement.spec.ts`, sur le modèle de `liste-factures-erreur-de-chargement.spec.ts` (interception de `**/api/v1/contacts`, `**/api/v1/products`, `**/api/v1/users` : 500 à la première lecture, puis `route.continue()` ; avis, absence du message de liste vide, *Réessayer*, tableau). **Sélecteurs par `data-testid`** (`e2e-selecteurs-traduits.test.ts`) ; l'assistant `pannePuisReprise` de la spec des factures est **extrait** vers `frontend/tests/e2e/helpers/` plutôt que copié (DRY ; la spec des factures l'importe). Connexion `admin` (la page des utilisateurs l'exige). `LANG=fr_CH.UTF-8`. Recette visuelle (AC9). Gates : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`, E2E complet au dernier commit de code, gate complet au push ; le Dev Agent Record n'affirme que ce qui a tourné.

## Mutations (chacune doit faire rougir un test de T1 ; à jouer, fichier restauré puis **touché** avant le test suivant : cargo/vite gardent le binaire muté)

- **M1** — retirer la remise à `''` de `loadError` en tête de lecture (un avis reste après un succès) : tué par l'AC3 ou l'AC4, par écran.
- **M2** — inverser, dans le rendu, `loadError` et le message de liste vide (le vide passe devant l'avis) : tué par l'AC1.
- **M3** — supprimer `contacts = []` / `products = []` / `users = []` au `catch` : tué par le scénario imposé de l'AC4 (tableau, erreur, relecture en attente), qui part d'une lecture réussie.
- **M4** — *Réessayer* qui relit avec `offset: 0` : tué par l'AC3 (départ page 2).
- **M5** — (articles) retirer la garde `seq !== loadSeq` avant la pose de l'erreur : tué par le test de la réponse périmée de l'AC4.
- **M6** — remettre le toast (`notifyError` / `toast.error`) au `catch` : tué par l'AC1.
- **M7** — `loading = $state(false)` à l'état initial : tué par le test de l'état initial de l'AC4.
- **M8** — laisser la pagination affichée sous l'avis : tué par l'AC1 (pas de pagination).

## Tâche « Manuel » (T6)

Consigne de Guy du 2026-12-15 : une règle s'écrit **une fois**, ailleurs on renvoie. **Règles visibles à écrire** :

1. *Une liste (contacts, articles, utilisateurs) qui n'a pas pu être chargée (coupure du réseau, erreur du serveur) affiche un avis d'erreur à la place de la liste, avec le bouton* Réessayer *; le message de liste vide n'apparaît que pour une liste réellement vide.*
2. *Réessayer relit la même page, avec les mêmes filtres et le même tri.*

**Où** (sous réserve de Q1) : **une seule phrase générale**, en `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (`\label{sec:conseils-quotidien}`, `:2`), à côté de la règle sur les messages d'erreur persistants (`:116`, `% 98-7 R4`), énoncée pour **toute liste de Kesh** (« toute liste ») sans nommer les écrans ; chaque phrase propre à un écran renvoie à elle par `\S\ref{sec:…}`. Les deux phrases des factures (`facturation.tex:68`, `% R1703`, et `factures-fournisseurs-et-paiements.tex:629`, `% R1704`) sont **ramenées à un renvoi** pour ne pas répéter la règle. Les écrans des contacts et des articles (`carnet-d-adresses.tex`) et la gestion des utilisateurs : **rien** (le renvoi général suffit ; vérifier en T6 par `grep -n "Aucun contact\|Aucun produit\|Aucun utilisateur"` des PDF aplatis que nulle phrase ne promet un message de liste vide en cas d'échec). **PDF aplati** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`. Chaque ligne ajoutée porte son `% R<n>` (numéro libre choisi en T0, hors R1703, R1704 et R1711).

## Questions pour Guy

- **Q1 — Où écrire la règle au manuel ?** Les stories 105-3 à 105-5 déploient le **même** motif sur treize autres listes (écritures, plan comptable, échéancier, rappels, avoirs, réconciliation…). Écrire une phrase par chapitre répéterait treize fois la même règle. *Recommandation* : **une seule phrase générale** dans le chapitre « Conseils d'utilisation au quotidien », rédigée dans cette story (105-2) pour « toute liste », avec renvois depuis les deux phrases des factures (101-3) ; les stories 105-3 à 105-5 n'écrivent plus rien au manuel pour ce motif, elles vérifient seulement que la phrase générale reste vraie. *Variante* : une phrase par chapitre, plus proche de l'écran, au prix de la répétition.

## Recoupements et modules

- **Modules touchés : trois**, sous la borne de cinq : `frontend` (routes `contacts`, `products`, `users`, `ui/notice` : test d'inventaire seul, tests), `kesh-i18n` (catalogues), manuel (`.tex`). Une story de trois écrans, un test par écran.
- **Epic 105** : la **105-6** (rôle Consultation, #2109 contacts, #2110 articles) touche les mêmes fichiers : **105-2 avant 105-6** (kickoff). La **105-8** n'y touche pas. `epic-105-…md:106` déclare `products/+page.svelte` recoupé par la PR #1997 de Beat et par l'Epic 70 (70-1b-1) ; `contacts/+page.svelte` par l'Epic 72 à rejouer (`:125`) : changements locaux de notre côté (un état, un rendu, un bouton) ; le second arrivé résout.
- **101-3** : fournit `Notice`, `errorMessageOf` et la garde d'inventaire ; **101-2** : n'a pas touché ces trois pages.
- **#1988** (page devenue vide, pas de retour à la dernière page remplie : contacts, articles) : **non retenue**, mise en réserve par le kickoff (`epic-105-…md:59`), décision de comportement.
- **Charte** : règles exercées **TA7** (avis d'erreur à la place du tableau, avec *Réessayer*), **AC4** (icône et texte), **AC7** (`role="alert"`), **ME4** (une icône, une phrase, une action), **ME6** (ni code ni statut), **ME2** (le toast d'erreur persistant est retiré : un seul message). Aucun nouveau jeton de couleur, aucun `dark:` (`jetons-non-definis.test.ts`).

## Version, migration, contrat de l'API

Aucune migration, aucun changement de l'API ni de `kesh-api`. Version : `c`. Aucun handler migré vers la couche de services : la garde `services_motif.rs` ne s'applique pas.

## Notes de version

Les listes des contacts, des articles et des utilisateurs n'affichent plus « aucun élément » quand leur chargement échoue (coupure du réseau, erreur du serveur) : un avis d'erreur remplace la liste, avec un bouton *Réessayer*, et le message de liste vide ne s'affiche que pour une liste réellement vide (#2122, #2123, #2121).

## Change Log

- 2026-12-16 — Fiche rédigée (Sonnet 5.5, `bmad-create-story`), statut `drafted` ; validation adversariale à suivre par un autre agent. Aucune décision de Guy en attente hors Q1 (emplacement d'une règle au manuel).
