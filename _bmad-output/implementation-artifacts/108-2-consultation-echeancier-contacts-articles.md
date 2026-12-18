# Story 108.2 : un rôle ne voit pas ce qu'il ne peut pas faire — l'échéancier, les contacts, les articles (#2108, #2109, #2110)

Status: drafted

*Epic 108 (corrections de la v0.27.1), story 108-2, ex-105-6 ; issues **#2108** (échéancier), **#2109** (contacts), **#2110** (articles), `bug`, **P2**, milestone v0.27.1 (provisoire). **Sans migration, sans changement du contrat de l'API** : le serveur refuse déjà ces gestes ; la story ne touche que l'interface. Fiche rédigée le 2026-12-18 (Sonnet 5.5) sur `epic/108-corrections-0271` (tête `948c7fe65`, partie de `main` à `7bbe9e61a`, Release 0.27.0) ; **tout le code cité est lu à cette tête**. Les numéros de ligne des issues sont périmés (les 105-2 et 105-4 ont déplacé le code ; `lib.rs` a bougé aussi) : les lignes ci-dessous les remplacent.*

## Décisions de l'orchestrateur (2026-12-18)

Les trois questions de la rédaction ne sont pas des choix de produit neufs : elles appliquent la règle générale de Guy du 2026-12-15 (« cacher les pages et les boutons auxquels un rôle n'a pas accès »). L'orchestrateur retient les trois recommandations, qui sont celles que la fiche suit déjà : **Q1** clé existante `common-empty` au Consultation, sans clé neuve ; **Q2** colonne *Actions* retirée au Consultation (en-tête, cellules, `colspan`) ; **Q3** lien « Voir les rappels » caché au Consultation dans cette story. Elles sont signalées à Guy au compte rendu de son retour ; s'il en décide autrement, la story change avant son développement ou par une issue.

### Questions de la rédaction (pour mémoire)

- **Q1. Le texte de la liste vide promet un bouton que le rôle ne voit plus.** `contact-empty-list` (« Aucun contact. Créez votre premier contact avec le bouton « Nouveau contact ». ») et `product-empty-list` (idem pour « Nouveau produit ») s'affichent au Consultation quand le carnet ou le catalogue est vide ; une fois le bouton caché, la phrase promet un bouton absent. *Recommandation* : au Consultation, la ligne vide montre la clé **existante** `common-empty` (« Aucun élément trouvé. », `crates/kesh-i18n/locales/fr-CH/messages.ftl:357`), **sans clé neuve** ; les autres rôles gardent leur texte. Variante écartée : deux clés neuves « Aucun contact. » / « Aucun produit. » dans les quatre locales (plus lourd, même effet).
- **Q2. La colonne *Actions* reste-t-elle, vide, au Consultation ?** Sur les trois listes, la colonne (`contact-col-actions`, `product-col-actions`, `common-actions`) n'aurait plus aucun contenu. *Recommandation* : la **retirer** (en-tête, cellules, `colspan` des lignes « … » et « liste vide ») pour le Consultation ; un en-tête sans cellule est une colonne qui ne dit rien (BO7 : « pas de bouton grisé », la place ne se réserve pas). Variante : la laisser vide (diff plus petit, colonne muette visible).
- **Q3. Le lien « Voir les rappels » de l'échéancier** (`due-dates-link-reminders`, `invoices/due-dates/+page.svelte:428`) mène à une page qui ne montre au Consultation qu'un avis « Accès réservé » (`reminders/+page.svelte:346-348` ; `GET /dunning/reminders` est sous `comptable_routes`, `lib.rs:1097`). Le lien est un geste que ce rôle ne peut pas employer : *Recommandation* : **le cacher** dans cette story (inventaire clos de l'écran, décision du 2026-12-15 « liens cachés ») ; l'adresse `/invoices/reminders` tapée reste l'affaire de la 108-4 (#2115). Variante : le laisser à la 108-4.

## La règle (décision du Project Lead du 2026-12-15, appliquée à ces trois écrans)

**Un rôle ne voit pas ce qu'il ne peut pas faire** : boutons, icônes, liens cachés ; le serveur refuse déjà, cacher ne protège rien, cela évite de proposer un geste voué à l'échec. Charte d'interface BO7 et NA4 (`_bmad-output/planning-artifacts/charte-interface.md:77,154`), déjà écrites par la 101-2 : **cette story ne les modifie pas**.

## Story

En tant que personne au rôle **Consultation**,
je veux que l'échéancier, le carnet d'adresses et le catalogue d'articles ne m'offrent aucun geste que Kesh me refusera,
afin de ne pas ouvrir un formulaire ou un dialogue de règlement pour essuyer un refus à l'enregistrement.

## Le motif repris (101-2, `_bmad-output/implementation-artifacts/101-2-nouvelle-facture-role-consultation.md`)

- **Lecture du rôle** : `authState.currentUser?.role` (`$lib/app/stores/auth.svelte`), critère unique `role === 'Admin' || role === 'Comptable'` (celui de `require_comptable_role`, `lib.rs:1278`). Un dérivé `$derived` par page, **sans helper partagé** (101-2, Dev Notes : `navigation/droits.ts` n'existe pas, l'extraction est l'affaire de #2132). Ne pas inventer de critère.
- **Masquage** : `{#if canWrite}` autour du bouton, de l'icône ou du lien ; pas de bouton grisé (BO7).
- **Adresse interdite → liste** : **sans objet ici**. Les trois écrans n'ont aucune page de saisie séparée (la création et la modification sont des dialogues de la liste) : `ls` de `contacts/` et `products/` ne montre que `+page.svelte` ; aucune clé d'URL n'ouvre un dialogue (`contacts/+page.svelte:261-272` et `products/+page.svelte:177-190` ne lisent que des filtres, tris et pages). **Aucun `+page.ts`, aucune redirection** à écrire ici ; l'AC5 le dit, et le motif de garde de la 101-2 n'est donc pas repris.
- **Tests** : un mock d'`authState` modifiable par test (patron `invoices/[id]/invoice-role-page.test.ts:30-35`, `vi.hoisted`) ; sondes positives (Admin et Comptable voient) avant l'assertion d'absence ; chaque test nomme sa mutation ; E2E sur `data-testid` (jamais un libellé, garde `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`), patron `frontend/tests/e2e/invoice-role-consultation.spec.ts` (`seedTestState('with-company')` en `beforeAll`, **puis** `createUser`).

## L'état des lieux, au code de la tête `948c7fe65`

Serveur : toutes les mutations ci-dessous sont sous `comptable_routes` (`lib.rs:691`, `route_layer(require_comptable_role)` à `:1278`) ; les lectures sont ouvertes à tout rôle authentifié (`lib.rs:1506-1514`).

### L'échéancier (`frontend/src/routes/(app)/invoices/due-dates/+page.svelte`, 751 lignes)

Le rôle est déjà lu : `canExportCsv` (`:73-75`, `role === 'Admin' || role === 'Comptable'`, commentaire « B2 » : l'export CSV est caché au Consultation « pour éviter un 403 »). Inventaire **clos** des contrôles de l'écran :

| Geste | Site | Gardé ? | Serveur |
|---|---|---|---|
| *Régler* d'une ligne non payée (`due-dates-settle-{id}`) | `:687-695`, dans `{#if !inv.paidAt}` (`:686`) | **non : à cacher** | `POST /invoices/{id}/settlements` `lib.rs:1075` (Comptable+) |
| dialogue `SettleInvoiceDialog` (`markTarget`) | `:725-746` | atteint par *Régler* seul (`openMark`, `:336`, appelé du seul bouton `:690`) | idem |
| *Exporter CSV* (`due-dates-export-button`) | `:582-587`, `{#if canExportCsv}` | **oui** | `GET …/export` (Comptable+) |
| lien *Voir les rappels* (`due-dates-link-reminders`) | `:428-430` | **non : Q3** | `GET /dunning/reminders` `lib.rs:1097` (Comptable+) |
| lien *Voir la balance âgée* (`due-dates-link-aged`) | `:432-434` | lecture : `GET /reports/aged-receivables` `lib.rs:1833` (tout rôle) | — |
| numéro de facture → fiche | `:667` | lecture | `GET /invoices/{id}` ouvert |
| onglets de filtre, tris, dates, `ContactPicker`, *Réinitialiser*, *Réessayer*, pagination | `:527-598`, `:705-720` | lectures | — |
| colonne *Actions* (en-tête) | `:655` | **vide au Consultation : Q2** | — |

Précharge du dialogue (`:152-158`, `fetchAccounts`, `listBankAccounts`) : lectures ouvertes à tout rôle (`lib.rs:1778`), inutiles au Consultation mais **inoffensives** ; **angle mort assumé** (ne se code pas : pas de donnée faussée, `catch` déjà posé).

### Les contacts (`frontend/src/routes/(app)/contacts/+page.svelte`, 1671 lignes)

Aucune lecture du rôle (`grep -n "authState" contacts/+page.svelte` : vide ; l'import est à ajouter). Inventaire **clos** :

| Geste | Site | Gardé ? | Serveur |
|---|---|---|---|
| *Nouveau contact* (`contact-new`, `openCreate`) | `:975-978`, dans l'en-tête `:973-979` | **non : à cacher** | `POST /contacts` `lib.rs:907` |
| icône *Modifier* (`contact-edit`, `openEdit`) | `:1152-1160`, dans `{#if c.active}` (`:1151`) | **non : à cacher** | `PUT /contacts/{id}` `lib.rs:908-911` |
| icône *Archiver* (`openArchive`, **sans `data-testid`** : à ajouter) | `:1161-1168` | **non : à cacher** | `PUT /contacts/{id}/archive` `lib.rs:912-915` |
| dialogue de formulaire (création/modification) | `:1192-1620` | atteint seulement par *Nouveau* et *Modifier* (`openCreate` `:470`, `openEdit` `:497`, appelés de ces deux sites seuls) | idem |
| `ContactPersonsManager` (ajout, modification, suppression d'une personne) | `:1536`, **dans** le dialogue de modification | atteint par *Modifier* seul | `POST /contacts/{id}/persons`, `PUT`/`DELETE /contact-persons/{id}` `lib.rs:917-924` |
| dialogue d'archivage | `:1623-1650` | atteint par *Archiver* seul (`openArchive` `:913`) | idem |
| dialogue de conflit de version | `:1654-1670` | atteint par un enregistrement | — |
| filtres, tris, pagination, *Réinitialiser*, *Réessayer*, **liste des personnes en lecture** | `:1061-1185` | lectures | `GET` ouverts (`lib.rs:1506-1511`) |

**Hors page, mais même geste** : `lib/features/supplier-invoices/SupplierCreatePanel.svelte` crée un contact depuis la saisie d'une facture fournisseur ; cette page est Comptable+ (garde `bank-import/manual`-like, voir 108-4) : **hors périmètre**.

### Les articles (`frontend/src/routes/(app)/products/+page.svelte`, 995 lignes)

Aucune lecture du rôle (`grep -n "authState"` : vide ; import à ajouter). Inventaire **clos** :

| Geste | Site | Gardé ? | Serveur |
|---|---|---|---|
| *Nouveau produit* (`openCreate`, **sans `data-testid`** : à ajouter) | `:619-622` | **non : à cacher** | `POST /products` `lib.rs:927` |
| icône *Modifier* (`product-list-edit`) | `:736-743`, dans `{#if p.active}` (`:735`) | **non : à cacher** | `PUT /products/{id}` `lib.rs:928-931` |
| icône *Archiver* (**sans `data-testid`** : à ajouter) | `:745-752` | **non : à cacher** | `PUT /products/{id}/archive` `lib.rs:932-935` |
| dialogues de formulaire, d'archivage, de conflit | `:780-990` | atteints par ces trois gestes seuls (`openCreate` `:304`, `openEdit` `:322`, `openArchive` `:555`) | idem |
| filtres, tris, pagination, *Réessayer* | `:649-775` | lectures | `GET` ouverts (`lib.rs:1513-1514`) |
| colonne *Actions*, texte de liste vide | `:702`, `:710-715` | **Q2, Q1** | — |

## Décision de conception

1. **Un dérivé par page**, même forme que `canExportCsv` : `canWrite = $derived(authState.currentUser?.role === 'Admin' || authState.currentUser?.role === 'Comptable')`, doc-comment d'une ligne (« #2108/#2109/#2110 : ces mutations sont Comptable+ ; le masquage ne protège rien, le 403 fait foi »).
2. **Échéancier : un seul critère.** `canExportCsv` et le nouveau critère sont identiques : **introduire `canWrite` et ramener `canExportCsv` à `$derived(canWrite)`** (une ligne, commentaire B2 gardé), de sorte que la 108-7 n'ait **rien à dupliquer** ; ne pas renommer `canExportCsv` (la 108-7 le lit). DRY : pas de troisième copie du critère dans ce fichier.
3. **Échéancier** : `{#if canWrite}` autour du `<Button>` *Régler* **en conservant** `{#if !inv.paidAt}` (les deux conditions se cumulent) ; la cellule `<td>` reste ou disparaît selon Q2. Le dialogue `SettleInvoiceDialog` et `openMark` **ne se touchent pas** (inatteignables sans le bouton). Le lien *Voir les rappels* se cache selon Q3.
4. **Contacts et articles** : `{#if canWrite}` autour du bouton de création, des deux icônes de rangée (dans le `{#if c.active}` existant, **sans le toucher** : la garde va sur le bloc de deux boutons, ou sur chacun) ; `data-testid` ajoutés à *Nouveau produit* (`product-new`), à l'icône *Archiver* des contacts (`contact-archive`) et des articles (`product-archive`) : sans eux, la spec E2E devrait cibler un libellé, ce que la garde interdit. Les dialogues ne se touchent pas.
5. **Colonne *Actions*** (Q2, recommandation) : en-tête, cellules et `colspan` (`5` → dérivé `colonnes`, `6` → idem) conditionnés par `canWrite` ; l'échéancier : la colonne ne porte que *Régler*, donc idem. **Si Guy préfère la colonne vide**, retirer cette ligne et les AC8.
6. **Liste vide** (Q1, recommandation) : `canWrite ? i18nMsg('contact-empty-list', …) : i18nMsg('common-empty', 'Aucun élément trouvé.')` (idem produits). **Aucune clé neuve** ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` (`:1843`, 5545 à la tête) **se recompte depuis la source** par la garde (deux sites `i18nMsg('common-empty', …)` de plus, à confirmer par la garde ; la valeur de la tête change avec chaque story, on ne la recopie pas).
7. **Aucune route Rust, aucune migration, aucun `+page.ts`.** Le serveur ne change pas.

## Recoupements

- **108-7** (#1929, export CSV de l'échéancier, **après** cette story) touche la même page : voir § *Ce que la 108-7 devra reprendre*.
- **105-2 et 105-4** (livrées) ont réécrit les mêmes pages (état d'erreur, `Notice`, `Réessayer`) : **partir du code tel qu'il est** ; **ne pas toucher** `loadError`, `Notice`, `contact-list-load-error`, `due-dates-retry` ; les tests `*-page-load-error.test.ts` restent verts sans modification (mock d'`authState` Comptable fixe : un mock **modifiable** ne s'ajoute que dans les fichiers neufs de cette story, ou se pose dans le fichier existant avec la valeur par défaut Comptable).
- **Epic 70** (`epic/70-factures-recurrentes`, non entré dans `main`) : `git diff --stat main...epic/70-factures-recurrentes -- products/+page.svelte` = 417 insertions, 97 suppressions (réécriture de la page des articles, 70-1b-1). **Epic 72** (`epic/72-comptes-clients`) : 50 insertions, 2 suppressions sur `contacts/+page.svelte`. Aucun n'est dans `main` : **le second arrivé résout, dans sa branche, en gardant les deux intentions** ; diff **minimal** exigé ici (aucun reformatage, aucune extraction). À rejouer au développement (`git diff main...epic/…`) avant d'écrire.
- **Epic 109 et #2167 (escompte)** de Beat : ses fichiers connus (kickoff : `SettleInvoiceDialog` possible) ne sont pas ceux de cette story ; **non vérifié**, à demander à l'agent du contributeur à la synchro de début (forme « [Kesh synchro] Epic 108 : début »).
- **108-4** : ne touche pas ces pages (trois `+page.ts` et deux autres écrans) ; seul le lien *Voir les rappels* (Q3) est voisin de #2115.

## Critères d'acceptation

1. **AC1 (échéancier)** : au rôle **Consultation**, aucune ligne de l'échéancier ne montre *Régler* (`due-dates-settle-{id}` absent, y compris sur une ligne non payée) ; Admin et Comptable le voient sur une ligne non payée, et pas sur une ligne payée (comportement inchangé). Le dialogue de règlement ne peut pas s'ouvrir.
2. **AC2 (contacts)** : au Consultation, la liste des contacts ne montre ni *Nouveau contact* (`contact-new`), ni *Modifier* (`contact-edit`), ni *Archiver* (`contact-archive`) ; elle montre les lignes (nom, type, rôles, IDE, e-mail) et les filtres. Admin et Comptable voient les trois (le crayon et l'archive sur un contact actif seulement, comme avant).
3. **AC3 (articles)** : au Consultation, la liste des articles ne montre ni *Nouveau produit* (`product-new`), ni *Modifier* (`product-list-edit`), ni *Archiver* (`product-archive`) ; Admin et Comptable les voient.
4. **AC4 (lien, Q3)** : au Consultation, l'échéancier ne montre pas `due-dates-link-reminders` ; il montre `due-dates-link-aged`. Admin et Comptable voient les deux.
5. **AC5 (pas d'adresse)** : aucun `+page.ts` n'est créé ; `git diff --stat` ne nomme aucun fichier hors des listes de la *File List*.
6. **AC6 (serveur inchangé)** : aucune route Rust ; `POST /api/v1/contacts`, `POST /api/v1/products` et `POST /api/v1/invoices/{id}/settlements` restent refusés en 403 au Consultation (couverture générique, `crates/kesh-api/tests/rbac_e2e.rs:281`, `consultation_blocked_on_comptable_route` ; la story n'ajoute pas de test Rust : le serveur ne change pas).
7. **AC7 (liste vide, Q1)** : au Consultation, la ligne vide des contacts et des articles dit « Aucun élément trouvé. » (`common-empty`) et ne nomme aucun bouton ; Admin et Comptable gardent le texte actuel. Aucune clé neuve (`git diff` des quatre `messages.ftl` : vide).
8. **AC8 (colonne, Q2)** : au Consultation, les trois tableaux n'ont plus de colonne *Actions* (en-tête et cellules) et les lignes « … » et « liste vide » de contacts et d'articles couvrent le bon nombre de colonnes (`colspan` = nombre de colonnes affichées).
9. **AC9 (non-régression)** : le bouton CSV (`due-dates-export-button`) reste caché au Consultation et visible aux deux autres ; les tests de chargement en erreur des trois pages (`due-dates-page-load-error`, `contacts-page-load-error`, `products-page-load-error`) restent verts sans modification de leur contenu.
10. **AC10 (manuel)** : les règles de la tâche T6 sont écrites **une fois** ; aucun chapitre n'en répète le texte.

## Tâches

- [ ] **T0 — Relire et libérer les marqueurs.** Relire à la tête de la branche toutes les lignes citées (celles qui ont bougé se corrigent au Dev Agent Record) ; rejouer `git diff --stat main...epic/70-factures-recurrentes` et `…epic/72-comptes-clients` sur les trois fichiers (recoupements). **Marqueur `% R<n>`** : plus haut relevé sur toutes les refs au 2026-12-18 = **R1748** (`for r in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do git grep -hoE "% R[0-9]+" $r -- docs; done | sed 's/% R//' | sort -un | tail -3` rend `1746 1747 1748`) ; en prendre **un seul** au-dessus du plus haut au moment de T0 (sonde positive écrite au Dev Agent Record), pour la phrase de carnet-d'adresses (T6) ; R1711 (facturation) est **réécrite**, son marqueur ne change pas.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2108 #2109 #2110`). **Chaque test nomme sa mutation.**
  - [ ] `invoices/due-dates/due-dates-page-role.test.ts` (neuf ; patron `due-dates-page.test.ts:1-60` pour les mocks, `authState` en `vi.hoisted` modifiable comme `invoice-role-page.test.ts:30-35`) : une ligne non payée et une ligne payée ; Admin et Comptable : `due-dates-settle-5` présent sur la non payée, absent sur la payée, `due-dates-link-reminders` et `due-dates-export-button` présents ; Consultation : `due-dates-settle-5` absent, lien rappels absent, `due-dates-link-aged` présent, export absent, ligne rendue (sonde : `due-dates-date` ou le numéro de facture), pas de colonne *Actions* (AC8).
  - [ ] `contacts/contacts-page-role.test.ts` (neuf ; mocks calqués sur `contacts-page-load-error.test.ts`) : un contact actif et un archivé ; Admin et Comptable : `contact-new`, `contact-edit`, `contact-archive` présents (sur l'actif seulement pour les deux dernières) ; Consultation : aucun des trois, ligne visible ; liste vide : texte `common-empty` au Consultation, texte des contacts aux autres (AC7) ; `colspan` (AC8).
  - [ ] `products/products-page-role.test.ts` (neuf, même forme) : idem avec `product-new`, `product-list-edit`, `product-archive`.
  - [ ] `frontend/tests/e2e/consultation-echeancier-contacts-articles.spec.ts` (neuf ; patron `invoice-role-consultation.spec.ts:1-40` : **`seedTestState('with-company')` en `beforeAll`, puis `createUser(page, 'Consultation')` et `createUser(page, 'Comptable')`** ; contact, produit et facture validée non soldée créés par l'API, helpers de `frontend/tests/e2e/helpers/api-fixtures.ts`) : (a) Comptable : sur `/invoices/due-dates`, `due-dates-settle-{id}` visible et son clic ouvre le dialogue ; `/contacts` montre `contact-new` et `contact-edit` ; `/products` montre `product-new` et `product-list-edit` ; (b) Consultation : les mêmes pages, **après que la liste a rendu** (sonde positive : une ligne visible), ne montrent aucun de ces contrôles (`toHaveCount(0)`) ni `due-dates-link-reminders` ; (c) captures (T4). **Aucun libellé traduit comme sélecteur.**
  - [ ] **Mutations à attraper** (à écrire au Dev Agent Record, chacune jouée et vue rouge) : **M1** retirer le `{#if canWrite}` de *Régler* → test Consultation de l'échéancier rouge ; **M2** réduire le critère de l'échéancier à `role === 'Admin'` → test Comptable rouge ; **M3** retirer `{#if !inv.paidAt}` en gardant `canWrite` → test « ligne payée sans *Régler* » rouge ; **M4** retirer le `{#if canWrite}` du lien *Voir les rappels* (si Q3 retenue) → rouge ; **M5** retirer le garde de *Nouveau contact* → rouge ; **M6** retirer le garde de l'icône *Modifier* **ou** *Archiver* des contacts (un à la fois) → rouge ; **M7** idem *Nouveau produit*, *Modifier*, *Archiver* des articles (un à la fois) ; **M8** masquer à tous le bouton (`{#if false}`) → sonde positive Comptable rouge, dans chacune des trois pages ; **M9** garde sur toute la rangée au lieu des seuls boutons (cache aussi les données) → test « lignes lisibles au Consultation » rouge ; **M10** retirer le remplacement du texte de liste vide (Q1) → AC7 rouge ; **M11** `colspan` figé à l'ancienne valeur au Consultation (Q2) → AC8 rouge ; **M12** `canExportCsv` rendu indépendant de `canWrite` avec un critère différent → test export rouge. La mutation « retirer `browser &&` d'une garde » **n'existe pas** : aucune garde de route ici.
- [ ] **T2 — Le code** (frontend seulement, **aucune autre ligne**)
  - [ ] `invoices/due-dates/+page.svelte` : `canWrite` (décision 1 et 2) ; `{#if canWrite}` autour de *Régler* ; lien *Voir les rappels* (Q3) ; colonne *Actions* (Q2).
  - [ ] `contacts/+page.svelte` : import de `authState`, `canWrite`, gardes des trois contrôles, `data-testid="contact-archive"`, colonne et `colspan` (Q2), texte de liste vide (Q1).
  - [ ] `products/+page.svelte` : idem, `data-testid="product-new"` et `product-archive`.
- [ ] **T3 — Propagation** (grep du symptôme, après le patch ; chaque site traité ou dit au Dev Agent Record) : `grep -rn "contact-new\|product-list-edit\|contact-edit\|due-dates-settle" frontend/src frontend/tests` (les E2E existants `contacts.spec.ts`, `products.spec.ts`, `invoices-settle-version.spec.ts`, `invoices-settle-unknown-outcome.spec.ts` se connectent-ils en Admin ? vérifier : ils doivent rester verts) ; `grep -rn "Nouveau contact\|Nouveau produit" frontend/src crates/kesh-i18n docs/manual/fr` (textes d'aide, étapes de manuel) ; `grep -rn "common-empty" frontend/src/routes/(app)/contacts frontend/src/routes/(app)/products` ; `sitesTotal` recompté ; **la valeur, pas la formulation** (`\b5545\b` : ne pas recopier le compteur à la main).
- [ ] **T4 — Recette visuelle** (hors dépôt, `/home/gcorbaz/devel/kesh-gate-logs/e108/108-2/`, thème clair, base de démonstration jetable, **jamais** la base du NAS ; prises par `page.screenshot` dans la spec E2E via `KESH_CAPTURES_DIR`, patron `invoice-role-consultation.spec.ts:33-36`) : (1) échéancier en Comptable (*Régler*, lien rappels) ; (2) échéancier en Consultation (sans *Régler*, sans lien rappels, sans colonne *Actions*, export absent) ; (3) contacts en Comptable (bouton, crayon, archive) ; (4) contacts en Consultation (aucun des trois, colonne retirée) ; (5) articles en Comptable ; (6) articles en Consultation ; (7) liste vide des contacts et des articles en Consultation (« Aucun élément trouvé. ») ; (8) liste vide en Comptable (texte du bouton, inchangé). Jointes au Dev Agent Record et au prompt de la revue.
- [ ] **T5 — Charte** : **rien à écrire** (BO7, NA4 et la § 15 sont posées par la 101-2) ; vérifier seulement que `charte-interface.md` ne liste pas ces écrans comme « à corriger » (`grep -n "contacts\|échéancier\|articles" _bmad-output/planning-artifacts/charte-interface.md`), et corriger la ligne si elle existe.
- [ ] **T6 — Manuel** (`docs/manual/fr/chapitres/utilisateur/*.tex` seuls ; PDF **non commités** ; consigne de Guy du 2026-12-15 : **une règle s'écrit une fois, ailleurs on renvoie**). Règles visibles à écrire, et **où** :
  - **Échéancier** : élargir **la phrase R1711** de `facturation.tex` (`:59`) au lieu d'en ajouter une autre : « Dans la liste des factures, sur la page d'une facture et dans l'échéancier, le rôle \emph{Consultation} ne voit ni les boutons ni les icônes des gestes qui lui sont refusés~; … » (le reste de la phrase inchangé) ; le lien *Voir les rappels* est un bouton-lien : couvert par « boutons ». **R262** (`:806`, « *Régler* ouvre le dialogue de règlement ») dit ce que fait le bouton : **non retouchée**. Rien à ajouter au paragraphe d'amorce (`:788`).
  - **Contacts et articles** : **une seule phrase** à `carnet-d-adresses.tex`, dans la liste de règles du chapitre (près de R1722, `:154`), marqueur neuf pris à T0 : « Le rôle \emph{Consultation} lit la liste des contacts et celle des articles, mais ne voit ni \emph{Nouveau contact} ni \emph{Nouveau produit}, ni les icônes \emph{Modifier} et \emph{Archiver}~; dans une liste vide, il lit « Aucun élément trouvé. » (si Q1 retenue). » La phrase ne dit **ni qui peut** créer (déjà dit aux sous-sections de création) **ni la règle générale** (qui n'existe qu'à la charte : le manuel ne promet pas ce que d'autres écrans ne font pas encore).
  - **Contrôle** : PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : `Consultation`, `Régler`, `Nouveau contact`, `Nouveau produit`, `Voir les rappels` ; rien ne doit contredire ce que voit le Consultation (le manuel actuel ne dit rien du Consultation dans `carnet-d-adresses.tex` : `grep -n Consultation` vide à la tête). **Le manuel ne contient pas de texte sur la colonne *Actions* retirée** (détail visuel, sans règle métier).
  - `premiers-pas.tex` n'est **pas touché** (la règle générale n'y entre pas tant que des écrans ne sont pas corrigés : décision de Guy du 2026-12-15, 101-2).
- [ ] **T7 — Gates** : ciblé entre deux passes (`npm run check`, `npx vitest run` sur les trois dossiers touchés et `src/lib/shared`, `npm run lint-i18n-ownership`) ; **complet au push** (frontend entier : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; **gate Rust complet** non exigé par cette story seule : aucun `messages.ftl` ni crate ne change ; il tourne au gate de la release) ; **E2E complet au dernier commit de code**, montage `docs/testing.md` § *Prérequis Playwright local* ; échecs attendus jugés fichier par fichier. Le story file n'affirme que ce qui a tourné.

## Ce que la 108-7 devra reprendre (même page de l'échéancier)

1. **`canWrite` et `canExportCsv`** : après cette story, `canExportCsv` est `$derived(canWrite)` ; la 108-7 y **lit** le critère et ne le redéclare pas. Si elle déplace le bouton CSV (elle réécrit l'export, `:582-587` et `onExportCsv`), elle **garde** `{#if canExportCsv}` : un export réapparu au Consultation rougit le test de non-régression de l'AC9 (`due-dates-page-role.test.ts`, test « export absent au Consultation »).
2. **Le mock d'`authState`** : la 108-7 écrit ses tests dans `due-dates-page.test.ts` (mock fixe « Comptable ») ; pour un cas Consultation, elle **réutilise** le mock modifiable du fichier neuf de cette story (ou l'importe), elle n'en recrée pas un troisième.
3. **Colonnes** : si Q2 est retenue, le nombre de colonnes dépend du rôle ; la 108-7 n'ajoute pas de colonne en dur ; le CSV exporté est une affaire de serveur (colonnes de l'export, `R451`, `R263`), indépendante.
4. **Manuel** : la 108-7 réécrit R451 (`:797-798` de `facturation.tex`, « L'export CSV garde l'ordre des échéances ») ; la phrase R1711 élargie ici **ne se retouche pas** (elle ne parle pas d'export). Le Consultation n'a pas d'export : la 108-7 ne le promet pas non plus.
5. **E2E** : sa spec cible `due-dates-export-button` par `data-testid` ; le Consultation de la spec de cette story sert de sonde que le bouton n'est pas revenu.
6. **Ordre** : cette story d'abord (déclarée au kickoff : « 108-2, puis 108-7 ») ; la 108-7 reprend le code **tel qu'il est après la 108-2** ; si la 108-7 est sortie de l'epic faute de temps, rien à défaire ici.

## Version, migration, contrat de l'API

Aucune migration. Contrat de l'API inchangé (AC6). Release `c` (v0.27.1, provisoire).

## Modules (règle de splitting)

**Trois domaines du frontend** (`routes/(app)/invoices/due-dates`, `contacts`, `products`) et le manuel (`facturation.tex`, `carnet-d-adresses.tex`) : **quatre modules**, sous la borne de cinq ; aucune clé i18n neuve, aucun crate. Les trois pages sont indépendantes (aucun code partagé entre elles : trois dérivés d'une ligne, volontairement non extraits, comme la 101-2). Pas de dérogation au splitting. **Signal de recyclage** : aucun à la rédaction ; si la validation recycle (défaut né du correctif précédent), proposer à Guy la variante simple (Q2 : laisser la colonne vide ; Q3 : laisser le lien à la 108-4).

## Charte d'interface

Règles exercées : **BO7** (un bouton qu'un rôle ne peut pas utiliser ne lui est pas montré) et **NA4** (un lien non plus). Aucune couleur, aucun texte neuf (Q1 réutilise `common-empty`).

## Dev Notes

- **Ne pas inventer un critère de rôle** : `role === 'Admin' || role === 'Comptable'` ; pas de helper partagé (diff minimal : Epics 70 et 72 touchent les mêmes fichiers) ; `navigation/droits.ts` reste l'affaire de #2132.
- Une icône d'archivage ou de modification **dans `{#if c.active}` / `{#if p.active}`** : ne pas toucher cette condition (un contact archivé n'a ni crayon ni archive pour personne) ; la garde du rôle s'**ajoute**.
- Les `data-testid` ajoutés (`product-new`, `contact-archive`, `product-archive`) sont des ajouts de rangée, sans autre changement de balisage.
- Cas rares écrits, non codés : un changement de rôle en cours de session (le 403 du serveur règle) ; la précharge inutile des comptes dans le dialogue de règlement pour le Consultation (lectures ouvertes, inoffensives).
- Aucune donnée réelle (clients, montants, numéros de facture de production) dans les tests, les captures ni cette fiche : contacts et produits de démonstration fabriqués par les helpers.

## Notes de version

*Corrigé* : au rôle *Consultation*, l'échéancier ne propose plus *Régler* ni le lien vers les rappels, la liste des contacts ne propose plus *Nouveau contact* ni les icônes *Modifier* et *Archiver*, et la liste des articles ne propose plus *Nouveau produit* ni ces deux icônes : Kesh refusait déjà ces gestes. La colonne *Actions*, devenue vide, n'est plus affichée à ce rôle, et une liste vide ne l'invite plus à utiliser un bouton qu'il ne voit pas. Aucun effet sur les comptes. (#2108, #2109, #2110)

## Dev Agent Record

*À remplir au développement : modèle, lignes relues à T0, sonde du marqueur, mutations M1 à M12 jouées et vues rouges (restauration vérifiée par `git status`, fichier touché ensuite), captures (T4), gates exécutés.*

## File List

Prévu : `frontend/src/routes/(app)/invoices/due-dates/+page.svelte`, `frontend/src/routes/(app)/contacts/+page.svelte`, `frontend/src/routes/(app)/products/+page.svelte` ; tests neufs : `invoices/due-dates/due-dates-page-role.test.ts`, `contacts/contacts-page-role.test.ts`, `products/products-page-role.test.ts`, `frontend/tests/e2e/consultation-echeancier-contacts-articles.spec.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`, recompté) ; `docs/manual/fr/chapitres/utilisateur/facturation.tex` (R1711 élargie), `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex` (une phrase). Ni `premiers-pas.tex`, ni `messages.ftl`, ni code Rust, ni `+page.ts`.

## Change Log

- 2026-12-18 — **Fiche créée** (Sonnet 5.5, `bmad-create-story`) ; trois questions ouvertes pour Guy (Q1 liste vide, Q2 colonne *Actions*, Q3 lien *Voir les rappels*), recommandations suivies par la fiche ; aucun `+page.ts` (pas d'adresse interdite : dialogues de liste) ; recoupements Epics 70 et 72 relevés au diff ; reprise de la 108-7 écrite. Boucle de validation à lancer.
- 2026-12-18 : Q1 à Q3 retenues par l'orchestrateur selon la règle de Guy du 2026-12-15 ; statut `drafted`, validation à suivre.
