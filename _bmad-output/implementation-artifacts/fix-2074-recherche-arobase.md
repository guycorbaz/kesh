# Correctif : une recherche dont le terme contient « @ » ou « % » ne rend plus d'erreur 500 (#2074)

Status: ready-for-dev

*Fiche rédigée le 2026-12-12, branche `fix/2074-recherche-arobase`, partie de `main` (`0ebc8d919`, v0.26.1 et suites).
Correctif hors epic. Issue : [#2074](https://github.com/guycorbaz/kesh/issues/2074), **P2** (erreur 500, sans effet sur
les comptes), milestone **v0.27.0** (décision de Guy du 2026-12-12). **Aucune migration.** Deux modules de production
touchés (`kesh-db` ; frontend, `features/contacts`, pour le miroir de la liste), plus `docs/search-patterns.md` et le manuel.*

## Intention

Toute recherche dont le terme contient « @ » rend une erreur 500 (`INTERNAL_ERROR`) sur les contacts, les factures
clients et les articles ; on ne peut donc pas retrouver un contact par son adresse électronique, alors que le manuel
dit que la recherche du carnet lit l'e-mail. **La validation (passe P1) a trouvé un second caractère, « % »** : un terme
fait seulement de « % » (`%`, `%%`) rend la même erreur 1064, donc le même 500, par la même fonction. Le correctif retire
« @ » **et « % »** de ce que la recherche plein texte reçoit, comme les dix autres caractères opérateurs (la liste passe
à **12**), et ajoute ce qui manquait : **des tests qui exécutent la requête sur MariaDB**, dont une garde qui part du
symptôme (tout caractère ASCII imprimable) et non d'une liste écrite à la main.

## Prémisses vérifiées (au code et sur MariaDB)

- **La cause est confirmée par une sonde** (MariaDB **10.11.19**, base jetable `kesh_fix2074` sur le MariaDB de dev,
  table InnoDB avec `FULLTEXT(name)`, **supprimée après la sonde**) :
  `SELECT … WHERE MATCH(name) AGAINST('a@b*' IN BOOLEAN MODE)` rend

  `ERROR 1064 (42000): syntax error, unexpected '@', expecting $end`

  Même erreur pour `@*`, `test@*`, `a@b` et `test@exemple.ch*` (les termes de l'issue, après ajout du `*`). Contre-sonde :
  `Marie*` rend 1 ligne ; `"a b" @3` (l'opérateur de proximité d'InnoDB, `"mots" @distance`) est **accepté** et rend 0.
  Donc « @ » est bien un opérateur de la grammaire `BOOLEAN MODE` : valide **seulement** après une expression entre
  guillemets, syntaxe erronée partout ailleurs. L'erreur remonte en `sqlx::Error` puis en 500.
- **Second caractère, « % » (passe de validation P1, sonde sur 32 ponctuations ASCII et 9 caractères non ASCII, sept
  formes chacune : seuls `@` et `%` échouent)** : `AGAINST('%*' IN BOOLEAN MODE)`, `'%%*'`, `'% %*'`, `'%%%*'` et `'%-*'`
  rendent `ERROR 1064: syntax error, unexpected $end, expecting FTS_TERM or FTS_NUMB or '*'`. `escape_boolean_ft("%")` rend
  `"%"` (non vide), donc les appelants envoient `'%*'` : `GET /contacts?search=%25` rend 500 ; `has_fulltext_token("%%%")`
  est vrai, donc le rapprochement envoie aussi `'%%%*'`. Un « % » **à côté d'un mot** ne casse pas (`abc %*`, `%abc*`,
  `100%*` rendent des lignes ou 0, sans erreur). Remplacer « % » par une espace ne change **pas** ce que trouve le plein
  texte (sonde : `100%*` et `100*` trouvent tous deux `Promo 100% net` ; `20%rabais*` et `20 rabais*` trouvent
  `Remise 20%rabais`) ; le `LIKE` des contacts garde le terme brut (`contacts.rs:203`).
- **La documentation et le test mentent** : `crates/kesh-db/src/util/search.rs:38-40` (« `@` n'est PAS un opérateur
  `BOOLEAN MODE` — il appartient à la grammaire SQL générale »), `:59` (liste « préservés : `@` »), `:60-63` (`%`
  « préservé »), et les tests `test_escape_at_passes_through` (`:233-237`) et `test_escape_percent_passes_through`
  (`:282-287`), qui ne regardent que la chaîne produite, jamais son exécution. La liste `BOOLEAN_FT_OPERATORS` (`:41`)
  compte dix caractères ; l'en-tête, la doc et les commentaires disent « 10 » (`:31`, `:50`, `:54`, `:194`, `:283`) et
  « MariaDB 11.x » (`:31`, `:49`) alors que la production et le dev sont en **MariaDB 10.11** (`docker-compose.yml:4`
  `image: mariadb:10.11`, sonde 10.11.19).
- **Pourquoi `"`, `*` etc. ne cassaient pas** : ils sont dans la liste, donc remplacés par une espace avant la requête.
  Seuls « @ » et « % » en avaient été exclus à tort.

### Inventaire clos des appelants (`grep -rnF "escape_boolean_ft"` et `grep -rnF "AGAINST("` sur `crates/`)

Hors tests, **6 sites de production** de `escape_boolean_ft` (tous appelés avec le terme `trim()`é, dans 5 fichiers),
**7 occurrences d'`AGAINST(`** de production (`products.rs` en porte deux, nom et description) ; chaque site est vérifié au code de `0ebc8d919`.

| # | Site | `AGAINST(` | Terme vide après nettoyage | Verdict |
|---|---|---|---|---|
| 1 | `contacts.rs:202`, requête `:214` | `MATCH(name)` OR `email LIKE` OR numéro client OR IDE | `email/client_number/ide_number LIKE` | **500 aujourd'hui**, corrigé par le correctif central |
| 2 | `invoices.rs:479`, requête `:489` (liste) | `MATCH(c.name)` OR `invoice_number LIKE` OR `payment_terms LIKE` | `LIKE` sur numéro et conditions | **500** (issue) |
| 3 | `invoices.rs:1124`, requête `:1134`, dans `due_dates_summary` (`:1066`) : le **résumé de l'échéancier**, seul appelant `kesh-api/src/services/factures.rs:554`, route `GET /api/v1/invoices/due-dates` (`lib.rs:1370-1371`) | idem | idem | **500** : même cause, **non cité par l'issue**. `GET /invoices` n'appelle pas cette fonction. Le site 2 (`push_where_clauses`, `:373`) sert aussi `list_for_export` (`:3121`), appelé par `routes/invoices.rs:1718` : `GET /api/v1/invoices/due-dates/export.csv` (`lib.rs:900`) est donc un **appelant de plus du site 2**, 500 lui aussi |
| 4 | `products.rs:126`, requêtes `:138-140` | `MATCH(name)` OR `MATCH(description)` | `AND FALSE` (aucun résultat) | **500** (issue) |
| 5 | `journal_entries.rs:1382`, requête `:1394` | `MATCH(description)` | `AND FALSE` | **500** : `description` du filtre du journal ; non vérifié par l'API (issue) |
| 6 | `reconciliation_group_candidates.rs:149`, requête `:152` | `MATCH(c.name)` OR `LIKE` sur numéros | repli `c.name LIKE` (ou si aucun mot de 3 lettres : `has_fulltext_token`) | **500** quand le terme garde un mot de 3 lettres ou plus avec « @ » (ex. `test@exemple.ch`) ; `@` seul prend le repli `LIKE` et ne casse pas ; **`%%%`** (trois caractères : `has_fulltext_token` vrai) envoie `'%%%*'` et casse |
| 7 | `supplier_invoices.rs:331-338` | **aucun** : `LIKE` seul, via `escape_like` | — | **200 aujourd'hui**, sans `escape_boolean_ft` ; hors correctif. C'est pourquoi les factures fournisseur répondent 200, comme le dit l'issue |

*Autres occurrences, non appelantes* : `kf005_fulltext_index_e2e.rs:330,352,374,397,685` (requêtes brutes de test, termes
fixes sans « @ » ni « % »), `contacts.rs:1341,1388,1450` et `journal_entries.rs:5704` (commentaires et test de la chaîne
vide). Le site 5 de l'inventaire de l'issue (« journal_entries ») est donc un **vrai** appelant, `invoices.rs` en porte
**deux**, et le résumé de l'échéancier (site 3) est l'ajout de cette fiche. Aucun appel de `escape_boolean_ft` dans
`kesh-api` (le contrat HTTP passe par ces dépôts), `kesh-import`, `kesh-seed` ni `kesh-report`.

**Sites du symptôme hors des appelants** (même cause, hors `kesh-db`/`AGAINST`, relevés en passe P1) :

| # | Site | Ce qui est faux | Traitement |
|---|---|---|---|
| 8 | `frontend/src/lib/features/contacts/duplicate-probe.ts:49-52` (`BOOLEAN_FT_OPERATORS`, regex miroir ; `:69` « les dix opérateurs » ; usage `:78`) ; consommé par `routes/(app)/contacts/+page.svelte:28`, `SupplierCreatePanel.svelte:29`, `supplier-proposals.ts:27,172` | liste miroir de dix caractères, commentaire « miroir de `search.rs:41` » | **mise à jour** : `/[+\-><()~*"\\@%]/g` (12), commentaires « douze » ; cas vitest ajoutés dans `duplicate-probe.test.ts` (`describe('normalizeTerm'`, `it.each` de `:57-63`) |
| 9 | `docs/search-patterns.md:64` (« versions 11.x »), `:66` (« **10 caractères opérateurs supprimés** » : faux aussi depuis #314, ils sont remplacés), `:69-70` (liste « PRÉSERVÉS » : `@` et `%`) | doc de référence des contributeurs | réécrite : 12 caractères **remplacés par une espace**, ni `@` ni `%` préservés, MariaDB 10.11 |

Les numéros de ligne sont ceux de `0ebc8d919` relus au code sur la tête de branche (`grep -nF`) et se recontrôlent à
l'étape 0.

## Décision

1. **Correctif central** : ajouter `'@'` **et `'%'`** à `BOOLEAN_FT_OPERATORS` (`search.rs:41`). Décision de
   l'orchestrateur (passe P1, H-1) : « % » entre dans cette story, c'est le même symptôme (erreur 500 sur une recherche)
   et la même fonction. Il y a une **seule** source de nettoyage : les six appelants le reçoivent sans autre changement
   (DRY). La liste compte désormais **12** caractères : `+ - > < ( ) ~ * " \ @ %`. Le nom `BOOLEAN_FT_OPERATORS`
   reste ; la doc dit que « @ » et « % » y figurent parce que leur présence seule fait échouer la requête, non parce que
   ce seraient tous deux des opérateurs de la grammaire.
2. **Pourquoi l'espace, comme les dix autres**, et non une suppression : même raison que #314. `test@exemple.ch` devient
   `test exemple.ch`, deux mots que l'index a de toute façon séparés (sonde : le point est un séparateur, `exemple*` trouve
   `test exemple.ch`, et `exemple.ch*` aussi ; à recontrôler à l'étape 0 pour « @ » une fois retiré). Pour « % », la
   sonde P1 établit que l'espace ne change pas ce que trouve le plein texte (`100%*` et `100*` trouvent la même ligne).
3. **Ce qu'une recherche par adresse doit trouver, et ne trouve pas aujourd'hui** :
   - **Contacts** : `email LIKE '%terme%'` est déjà dans la requête (`contacts.rs:216-217`, bras courant, et `:205-206`,
     bras du terme vide) et reçoit le **terme brut**, « @ » compris (`escape_like` n'échappe que `% _ \`). Donc `test@exemple.ch`,
     `test@`, `@exemple.ch` et `a@b` **retrouvent** le contact par son e-mail, dès que « @ » ne casse plus la
     requête. **Pas de `FULLTEXT` sur `email`** (aucun index n'existe sur cette colonne, pas de migration) : le repli
     `LIKE` est la bonne voie, et le manuel dit déjà « y compris sur un fragment ».
   - **« @ » ou « % » seul** : le terme nettoyé est vide → contacts et factures prennent la branche `LIKE` brute : les
     contacts dont l'e-mail contient « @ » (c'est-à-dire tous ceux qui en ont un) ; les factures ne trouvent rien, aucune
     colonne cherchée n'en porte d'ordinaire ; articles et critère de description du journal : `AND FALSE` (aucun
     résultat, comme pour `+++`). **Réponse 200, jamais 500.**
   - **`a@b`** : `a b` + `*` → `a b*` ; `a` (moins de 3 lettres) n'est pas indexé, `b*` est un préfixe ; le contact dont
     l'e-mail contient `a@b` est retrouvé par le `LIKE`. Le nom peut en plus remonter par `b*`.
   - **Comportement existant du plein texte, que le correctif n'introduit pas** (décision de l'orchestrateur, passe P1,
     M-4) : une recherche retrouve aussi les fiches qui contiennent **l'un des mots** du terme (sémantique « OU », déjà
     documentée en tête de `escape_boolean_ft`). Sonde P1 : `AGAINST('info dupont.ch*')` rend `Info Services Sàrl`,
     `Marie Dupont` et `Dupont SA`. Une adresse e-mail ramène donc aussi les contacts dont le **nom** contient un de ses
     mots ; ce n'est pas un cas rare, c'est le cas normal. Rien n'est caché ni perdu ; le résultat est un sur-ensemble du
     bon, trié par ordre alphabétique (`contacts.rs:1507`). C'est une **règle visible : elle s'écrit au manuel** (tâche
     « manuel »). Le changer (un `LIKE` seul quand le terme contient « @ », ou un tri par pertinence) est hors périmètre
     et relève de l'issue existante **#315** (pertinence), non d'une question à Guy.
   - **Factures clients, articles, journal, rapprochement** : **aucune** colonne e-mail n'est cherchée, et ce n'est pas à
     ajouter (la fiche ne change pas ce qui est cherché). Un terme avec « @ » ne casse plus, et trouve au mieux ce que ses
     mots trouvent.
4. **La règle de fond** : un nettoyage de chaîne ne se teste pas par sa seule sortie. Chaque dépôt appelant reçoit un
   test d'intégration qui **exécute la requête sur MariaDB** avec « @ » (voir Tests). C'est le défaut de fond de #2074 :
   le test d'origine passait vert pendant que la requête échouait.
5. **Contrat de l'API** : aucun changement de route ni de champ ; une requête qui rendait 500 rend 200. Release `c`,
   **sans ⚠️**.
6. **Pas de renforcement structurel en plus** (pas de capture de l'erreur 1064 pour la transformer en repli `LIKE`) : ce
   serait masquer la prochaine cause du même type. La garde figure dans les tests (T2) et **part du symptôme**, non d'une
   liste : tout caractère ASCII imprimable (et quelques non-ASCII) passe dans la vraie requête sur MariaDB, seul et sous
   plusieurs formes, et aucune ne doit lever d'erreur. Une liste écrite à la main n'aurait pas vu « % » (passe P1).
7. **Le miroir frontend suit** (`duplicate-probe.ts`) : sa liste passe à 12 caractères, avec un cas vitest.

## Critères d'acceptation

- **AC-1** `escape_boolean_ft("a@b")` rend `a b` ; `escape_boolean_ft("@")` rend `""` ; `escape_boolean_ft("@gmail.com")`
  rend `gmail.com` ; `escape_boolean_ft("user@example.org")` rend `user example.org` ; `escape_boolean_ft("%")` et
  `escape_boolean_ft("%%")` rendent `""` ; `escape_boolean_ft("100%")` rend `100` ; `escape_boolean_ft("50% remise")`
  rend `50 remise`.
- **AC-2** `GET /api/v1/contacts?search=` avec `test@exemple.ch`, `test@`, `@`, `a@b`, `%`, `%%` rend **200** ; avec
  l'e-mail complet d'un contact (ou un fragment contenant « @ »), la liste **contient** ce contact **et ne contient pas**
  un contact témoin dont le nom et l'e-mail ne partagent aucun mot avec le terme.
- **AC-3** Rendent **200** pour les mêmes termes : `GET /api/v1/invoices?search=` (liste), `GET /api/v1/invoices/due-dates?search=`
  (liste **et** résumé, `due_dates_summary`), `GET /api/v1/invoices/due-dates/export.csv?search=` (`list_for_export`), et
  `GET /api/v1/products?search=`.
- **AC-4** Le filtre `description` du journal (`journal_entries`) et la recherche de candidats du rapprochement
  (`reconciliation_group_candidates`) rendent un résultat, non une erreur, pour les mêmes termes.
- **AC-5** `GET /api/v1/supplier-invoices?search=` rend toujours 200 (non-régression : `LIKE` seul).
- **AC-6** Une **garde par le symptôme** (voir Tests, T2) passe **chaque caractère ASCII imprimable** (`0x20` à `0x7E`) et
  `é · NBSP ’ … € § °`, sous les formes `x`, `x*`, `ax`, `axb*`, `xx`, dans la **vraie requête** `MATCH … AGAINST` de
  `contacts::list_by_company_paginated` sur MariaDB, et **exige qu'aucune ne lève d'erreur**. La prochaine omission du
  même type est vue par le test, pas par un utilisateur, qu'elle figure ou non dans une liste.
- **AC-7** La documentation de `escape_boolean_ft` et de `BOOLEAN_FT_OPERATORS` ne dit plus que « @ » ni « % » sont
  préservés ; le nombre d'opérateurs (« 10 », « dix ») devient **12 partout**, et « MariaDB 11.x » devient
  « MariaDB 10.11 (production) ». Sites : `search.rs` (`:31`, `:38-40`, `:49-54`, `:59-63`, `:194`, `:283`),
  `contacts.rs:1341` et `:1435-1437`, `journal_entries.rs:5704`, `frontend/.../contacts/duplicate-probe.ts:49-52,69`,
  `docs/search-patterns.md:64,66,69-70`. Contrôle : `grep -rnE '\b10\b|dix|11\.x|préserv|@'` sur ces fichiers, chaque
  occurrence relue ; `grep -rnF "strip-list" crates frontend/src` (4 sites, dont les deux de `contacts.rs`/`journal_entries.rs`).
- **AC-8** Le manuel (utilisateur, FR) dit quels caractères la recherche ignore (« @ » et « % » compris), ce que fait
  une recherche par adresse, et que **la recherche retrouve aussi les fiches qui contiennent l'un des mots du terme** ;
  il ne se contredit plus sur le joker `*` (voir tâche « manuel » : cinq chapitres nommés, deux phrases réécrites). Les
  traductions DE/IT/EN, s'il en existe un chapitre, attendent (CLAUDE.md : « viendront plus tard »).
- **AC-9** Le miroir frontend `normalizeTerm` remplace aussi « @ » et « % » par une espace (`a@b` → `a b`, `100%` →
  `100`, `@` → ``) ; `npm run check` et `npm run test:unit` verts.

## Tâches

- [ ] **0.** Recontrôler les lignes de l'inventaire sur la tête de branche ; relancer la sonde de l'erreur (MariaDB de
      dev, base `kesh_fix2074` ou la base du test) ; **vérifier la tokenisation de « @ » et de « . »** par une sonde
      `MATCH(name) AGAINST('exemple*' …)` sur un nom `test exemple.ch`.
- [ ] **1.** `search.rs` : `'@'` et `'%'` dans `BOOLEAN_FT_OPERATORS` (12) ; réécrire la doc (`:31`, `:38-40`, `:49-54`,
      `:59-63`) : la liste des caractères remplacés devient `+ - > < ( ) ~ * " \ @ %` ; **ne laisser aucune mention**
      « @ préservé » ni « % préservé » ; écrire « MariaDB 10.11 (production) » à la place de « 11.x ». Motif d'une
      phrase : « `@` est l'opérateur de proximité d'InnoDB (`"mots" @distance`), erreur de syntaxe partout ailleurs
      (MariaDB 10.11 : `ERROR 1064 … unexpected '@'`) ; `%` seul fait la même erreur (`unexpected $end`) ».
      Recontrôler d'abord le trim : le résultat est `split_whitespace().join(" ")`, donc `%` seul rend `""`.
- [ ] **2.** Tests unitaires de `search.rs` : `test_escape_at_passes_through` **réécrit** (renommé `test_escape_at_is_replaced`)
      selon l'AC-1 ; `test_escape_percent_passes_through` (`:282-287`) **réécrit** (renommé `test_escape_percent_is_replaced`) :
      `100%` → `100`, `50% remise` → `50 remise`, `%` → `""` ; la boucle existante sur `BOOLEAN_FT_OPERATORS` (`:196`)
      couvre les 12 ; un test de non-régression `Coop-Vaud` → `Coop Vaud` reste. Les commentaires de test de
      `contacts.rs:1338-1346` et `:1435-1437` et de `journal_entries.rs:5702-5708` (« `%` n'est PAS dans la strip-list »)
      sont réécrits ; leurs assertions (la ligne `100% Promo` reste trouvée par le token `100`) ne changent pas.
- [ ] **3.** Tests d'intégration `#[sqlx::test(migrations = "./test-schema")]`, nouveau fichier
      `crates/kesh-db/tests/recherche_arobase.rs` (modèle : `reconciliation_group_candidates.rs`, `kf005_fulltext_index_e2e.rs`) :
      - **T2, la garde par le symptôme** (`garde_aucun_caractere_ne_leve_d_erreur`) : pour chaque caractère `c` de `0x20` à
        `0x7E` et de `é · NBSP ’ … € § °`, les formes `c`, `c*`, `a{c}`, `a{c}b*`, `{c}{c}` passent comme `search` dans
        `contacts::list_by_company_paginated` (vraie requête `MATCH … AGAINST` sur MariaDB, avec son bras du terme vide) ;
        **chaque appel doit rendre `Ok`**, le message d'échec nomme le caractère et la forme. Elle ne dépend d'aucune liste
        d'opérateurs : c'est elle qui aurait vu « % ».
      - **Un test par dépôt appelant**, chacun semant une ligne qui porte « @ » là où c'est possible, exécutant la **vraie
        requête** du dépôt : `contacts::list_by_company_paginated`, `invoices::list_by_company_paginated` (site 2),
        `invoices::due_dates_summary` (site 3) **et** `invoices::list_for_export`, `products::list_by_company_paginated`,
        `journal_entries::list_by_company_paginated` avec le filtre `description`, `reconciliation_group_candidates`
        (`find_group_candidates`), avec les termes `test@exemple.ch`, `a@b`, `@`, `test@`, `%`, `%%` : **aucune erreur**.
      - **Données semées, pour que les mutations rougissent** : contacts : un contact **cible** (`Dupont Marie`, e-mail
        `test@exemple.ch` : aucun mot du nom dans l'e-mail) et un contact **témoin** (`Témoin Zeta SA`, e-mail
        `zeta@autre.ch`, aucun mot commun avec les termes). `test@exemple.ch` et `test@` : cible **présente**, témoin
        **absent** ; `@` : cible présente (`LIKE '%@%'`) ; `%` et `%%` : `Ok`, témoin décidé par le bras `LIKE` (relu à
        l'étape 0). Factures, articles, journal : au moins **une ligne semée** (un article, une écriture, une facture sans
        « @ ») et, pour `@` seul, `items.is_empty()` **affirmé** (jamais « souvent vide »). Rapprochement : `Ok` et
        résultat attendu écrit.
      - Un test de supplier-invoices (non-régression) suffit à une assertion.
- [ ] **4.** Test E2E API (`crates/kesh-api/tests/`, famille de `contact_client_number_e2e.rs`, helpers :
      `#[sqlx::test(migrations = "../kesh-db/test-schema")]`, `build_router`) : **le statut 200 est affirmé avant `.json()`**
      (le helper existant, `:372-381`, ne le fait pas : en ajouter un qui l'affirme). `GET /contacts?search=test%40exemple.ch`
      rend 200, contient le contact cible et **ne contient pas** le témoin ; `GET /contacts?search=%25` rend 200 ;
      `GET /invoices?search=…`, `GET /invoices/due-dates?search=…` (harnais : `invoice_echeancier_e2e.rs`),
      `GET /invoices/due-dates/export.csv?search=…` et `GET /products?search=…` rendent 200.
- [ ] **4 bis.** Frontend, `features/contacts` : `duplicate-probe.ts:49-52,69` — regex `/[+\-><()~*"\\@%]/g`, commentaires
      « douze » ; dans `duplicate-probe.test.ts`, le `it.each` de `normalizeTerm` (`:57-63`) gagne `['a@b', 'a b']`,
      `['100%', '100']`, `['@', '']` ; mutation notée dans le test comme les autres (« retirer `@` du miroir »).
- [ ] **4 ter.** `docs/search-patterns.md:64,66,69-70` réécrit (site 9).
- [ ] **5.** **Manuel** (tâche « manuel » ci-dessous).
- [ ] **6.** Notes de version (ci-dessous). `CHANGELOG.md` n'est pas écrit dans la story (assemblé à l'intégration).
- [ ] **7.** Mutations (voir ci-dessous). Gate ciblé en cours de boucle ; gate complet au dernier commit de code
      (`scripts/test-fast.sh`, **kesh-db touché : base remise à zéro avant**), **plus le gate frontend** (le miroir change) :
      `cd frontend && npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous
      `scripts/mem-guard.sh`) ; puis E2E complet **avant le push** de la PR.
- [ ] **8.** Captures : **aucun contrôle visible ne change** ; on joint au Dev Agent Record le relevé `curl` (code 200 et corps)
      des routes (`/contacts`, `/invoices`, `/invoices/due-dates`, `/invoices/due-dates/export.csv`, `/products`) sur une
      installation jetable, **jamais sur le NAS**.

## Tests et mutations prévues

Mutations à jouer (restaurer, puis **toucher le fichier** pour que cargo reconstruise) ; chacune doit faire rougir au moins
un test nommé.

| Mutation | Test qui la tue |
|---|---|
| retirer `'@'` de `BOOLEAN_FT_OPERATORS` | `test_escape_at_is_replaced`, la garde T2 (formes `ax`, `axb*` avec `@`), et **chacun des tests d'intégration** (erreur 1064) |
| retirer `'%'` de `BOOLEAN_FT_OPERATORS` | `test_escape_percent_is_replaced`, la garde T2 (forme `%*` : erreur 1064), les tests `%` et `%%` des dépôts |
| remplacer `'@'` par la **suppression** au lieu de l'espace (`a@b` → `ab`) | test unitaire AC-1 (`a b`) |
| retirer `'@'` de la liste mais le laisser dans un seul appelant (contourner par `replace` locale dans `contacts.rs`) | test d'intégration des autres dépôts |
| retirer la branche `LIKE` de l'e-mail dans `contacts.rs` | test contact cible trouvé par son e-mail : son nom ne partage aucun mot avec l'e-mail, donc seul le `LIKE` le retrouve → **rouge** |
| `escape_like` appliqué à l'e-mail avec le terme nettoyé et non brut | test « fragment contenant `@` » du contact cible (`test@` : le terme nettoyé `test` ne retrouve plus `@`) |
| remplacer `AND FALSE` par la suppression de la clause (`products`, `journal_entries`) | test `@` seul : une ligne est semée et `items.is_empty()` est affirmé → **rouge** (tout le catalogue ressort) |
| faire échouer le test E2E : ne plus passer `search` au dépôt | test E2E de la route : sans filtre, le contact **témoin** ressort alors qu'il est affirmé absent → **rouge** (la seule présence du contact cible serait vraie sans filtre) |
| retirer `@` ou `%` de la regex de `duplicate-probe.ts` | cas vitest `['a@b', 'a b']`, `['100%', '100']` |

## Tâche « manuel » (règles visibles à écrire)

CLAUDE.md : toute règle visible s'écrit au manuel. **Constat** (grep de `docs/manual/fr`, sur `recherch`) :

- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex:67-71` (« Recherche de contacts ») dit que la recherche lit
  le nom (plein texte), l'e-mail, le numéro de client et le numéro IDE « y compris sur un fragment », et (`:69`) que
  « le wildcard `*` est supporté en suffixe du nom ». **Rien** ne dit quels caractères sont ignorés dans la recherche ni
  que `@` ne fait pas d'erreur.
- `ecritures-comptables.tex:391-420` (« Recherche d'écritures ») : `:420` (`keshtip`) dit « pour rechercher un mot
  incomplet, ajoutez `*` : `Marc*` matche `Marcel`… ».
- `reconciliation-bancaire.tex:191` : la recherche d'une facture par le nom du tiers, son numéro ou la référence.
- `factures-fournisseurs-et-paiements.tex:167` décrit la recherche de factures fournisseur (`LIKE`, hors correctif).
- **Aucune phrase** ne décrit la recherche des factures clients (`facturation.tex`) ni du catalogue produits
  (`carnet-d-adresses.tex:80-104`).

**Ce que l'utilisateur obtient réellement du `*`** (lu au code, `search.rs:146-153` et `contacts.rs:213`) : `*` est dans
la liste des caractères remplacés, donc **retiré** de ce que tape l'utilisateur ; puis le dépôt **ajoute lui-même** un `*`
à la fin du terme nettoyé (`format!("{escaped}*")`, `contacts.rs:213`, `journal_entries.rs:1393`). Résultat : le **début
du dernier mot suffit** (`Marc` trouve `Marcel`, `Marcus`, `Marchand`), les mots précédents se cherchent entiers, et taper
`*` soi-même est inutile : Kesh le prend pour une espace. Les deux phrases du manuel se **réécrivent** donc, elles ne se
complètent pas.

À écrire, **fichier par fichier** (une seule règle, dite une fois par chapitre, FR) :

1. **Contacts : `carnet-d-adresses.tex:69`** (sous-section « Recherche de contacts »). Remplacer « Le wildcard `*` est
   supporté en suffixe du nom » par : *le début du dernier mot suffit (« Marc » trouve « Marcel ») ; les signes
   `+ - > < ( ) ~ * " \ @ %` ne servent pas à la recherche, Kesh les prend pour des espaces ; l'adresse électronique se
   retrouve en tapant l'adresse entière ou un fragment (`dupont@`, `exemple.ch`)*. Et la règle visible (M-4) : *une
   recherche retrouve aussi les fiches qui contiennent l'un des mots du terme : une adresse e-mail ramène aussi les contacts
   dont le nom contient un de ses mots*.
2. **Écritures du journal : `ecritures-comptables.tex:420`** (`keshtip` de « Recherche d'écritures »). Remplacer « ajoutez
   `*` » par : *le début du dernier mot suffit (`Marc` trouve `Marcel`, `Marcus`, `Marchand`) ; il est inutile d'ajouter
   `*`, et les signes `+ - > < ( ) ~ * " \ @ %` sont pris pour des espaces* ; une recherche retrouve aussi les écritures
   qui contiennent l'un des mots du terme.
3. **Factures clients, liste : `facturation.tex`**, sous-section « La facture et ses états » (`:8-55`, liste des règles
   visibles, à la suite des puces de la liste des factures, `:36-52`) : une puce de renvoi (la recherche de la liste lit le
   nom du client, le numéro et les conditions de paiement ; mêmes signes ignorés ; retrouve aussi les factures contenant
   l'un des mots du terme).
4. **Factures clients, échéancier et son export CSV : `facturation.tex`**, sous-section « L'échéancier » (`:741-768`, liste
   des règles, après `:766`) : une puce disant que la même recherche s'applique à la liste, aux totaux du haut et à
   l'export CSV.
5. **Catalogue : `carnet-d-adresses.tex`**, sous-section « Catalogue produits » (`:80-104`, liste des règles, après `:104`) :
   une puce de renvoi (la recherche lit le nom et la description de l'article ; mêmes signes ignorés ; un terme fait
   uniquement de ces signes ne trouve rien).
6. **Rapprochement : `reconciliation-bancaire.tex:191`** (puce « chercher une facture ») : ajouter que les signes ignorés
   sont les mêmes et que la recherche retrouve aussi les factures contenant l'un des mots du terme.

Plus de « à placer par le développement » : les six lieux sont fixés ; seule la ligne exacte se relit à l'étape 5.
**PDF** : régénérés à la release, non commités ici. **Contrôles** : `grep -c` de la règle dans chaque `.tex` ci-dessus ;
`grep -nF 'wildcard' docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex` et `grep -nF 'ajoutez' …/ecritures-comptables.tex`
ne rendent plus l'ancienne phrase ; **le PDF aplati** (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`,
puis `grep -o` de « wildcard », « ajoutez » et de la règle) est relu **contre le code** et sur le PDF régénéré à la release
(le PDF commité garde l'ancienne phrase jusque-là : l'écart est attendu et consigné au Dev Agent Record).

## Notes de version

- **Fixed** — Une recherche dont le terme contient « @ » (une adresse électronique, ou un fragment), ou n'est fait que de
  « % », ne rend plus d'erreur dans les contacts, les factures (liste, échéancier et export CSV), les articles, le
  journal et le rapprochement ; elle retrouve le contact par son adresse. Les signes `+ - > < ( ) ~ * " \ @ %`
  sont pris pour des espaces dans les termes cherchés ([#2074](https://github.com/guycorbaz/kesh/issues/2074)).

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- Aucune recherche par adresse sur les **factures**, les **articles** ni le **journal** : ces colonnes n'existent pas, la
  fiche n'étend pas ce qui est cherché.
- Le plein texte des **noms** contenant « @ » ou « % » (rare) n'est pas retrouvé par ce signe : il l'est par ses mots.

*Le sur-ensemble « OU » du plein texte (une adresse ramène aussi les contacts dont le nom contient un de ses mots) n'est
**pas** un angle mort rare : c'est le comportement existant, systématique et sans effet sur les données. Il devient une
règle visible, écrite au manuel (tâche « manuel »). Le changer relève de l'issue #315 (pertinence).*

## Questions au Project Lead

**Aucune.** La question « remplacer le plein texte par un `LIKE` seul dès qu'un terme contient « @ » » est retirée
(décision de l'orchestrateur, passe P1, M-4) : c'est un changement de comportement du plein texte, hors périmètre, qui
relève de l'issue existante #315. La garde T2 est retenue, et part du symptôme (AC-6).

## Dev Notes

- **Deux modules de production changent** : `kesh-db` (`search.rs`, liste et doc ; commentaires de `contacts.rs`,
  `journal_entries.rs`) et le frontend (`features/contacts/duplicate-probe.ts`, miroir de la liste), plus
  `docs/search-patterns.md`. Les six appelants ne se touchent pas ; si un test d'intégration rougit sur un autre site,
  c'est un défaut distinct (issue ou fiche), non un patch d'appelant.
- La base de sonde `kesh_fix2074` a été **supprimée** à la rédaction. Les tests d'intégration utilisent leurs propres
  bases `#[sqlx::test]`.
- **Contraintes de gate** : `kesh-db` touché (repositories seulement par leurs tests) : base remise à zéro avant le gate
  complet (CLAUDE.md § *Base de gate*), travail sur la base `kesh_<clé>` en parallèle, jamais `docker compose` depuis le
  worktree.
- **Tokenisation** : sondée pour « . » (séparateur) ; « @ » n'étant plus transmis, seul le point compte pour les
  fragments (`exemple.ch`).
- **Haiku** : tout finding qui affirme l'absence d'un code se vérifie par `grep -nF` avant d'être traité.

## Dev Agent Record

*(à remplir au développement)*

## Change Log

- 2026-12-12 — fiche rédigée. Cause **confirmée par sonde** sur MariaDB 10.11.19 (erreur 1064 `unexpected '@'`).
  Inventaire clos : 6 sites appelants de `escape_boolean_ft` en production dans 5 fichiers (7 requêtes `AGAINST(`), plus
  `supplier_invoices` en `LIKE` seul (200). Ajout à l'issue : `invoices.rs:1124` (résumé de l'échéancier).
- 2026-12-12 — remédiation de la validation P1 (Opus, contexte frais ; 0 CRITICAL, 1 HIGH, 5 MEDIUM, 3 LOW). **Un second
  caractère a été trouvé, « % »** : il fait la même erreur 1064 quand le terme n'est fait que de lui (`%`, `%%`) ; il
  entre dans la story (même symptôme, même fonction), la liste passe à 12, et la garde T2 part désormais du symptôme
  (tout caractère ASCII imprimable dans la vraie requête) (H-1). Site 3 rattaché à `due_dates_summary`
  (`/invoices/due-dates`), export CSV ajouté (`list_for_export`), AC-3 et test 3 corrigés (M-1). Miroir frontend
  `duplicate-probe.ts` et `docs/search-patterns.md` ajoutés à l'inventaire et à l'AC-7 ; gate frontend prévu (M-2, L-3).
  Manuel : phrases `*` de `carnet-d-adresses.tex:69` et `ecritures-comptables.tex:420` réécrites, six chapitres nommés
  avec leur fichier, PDF aplati au contrôle (M-3). Le sur-ensemble « OU » devient règle visible écrite au manuel, la
  question à Guy est retirée, la variante `LIKE` seul relève de #315 (M-4). Tests : contact témoin affirmé absent, statut
  200 avant `.json()`, `items.is_empty()` sur `@` seul, ce qui fait rougir les deux mutations (M-5). Numéros de ligne
  relus au code ; « MariaDB 10.11 (production) » (L-1, L-2). Décision de l'orchestrateur ; boucle de validation à
  relancer (contenu neuf : « % » et le frontend).
