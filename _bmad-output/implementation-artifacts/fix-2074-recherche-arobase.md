# Correctif : une recherche dont le terme contient « @ » ne rend plus d'erreur 500 (#2074)

Status: ready-for-dev

*Fiche rédigée le 2026-12-12, branche `fix/2074-recherche-arobase`, partie de `main` (`0ebc8d919`, v0.26.1 et suites).
Correctif hors epic. Issue : [#2074](https://github.com/guycorbaz/kesh/issues/2074), **P2** (erreur 500, sans effet sur
les comptes), milestone **v0.27.0** (décision de Guy du 2026-12-12). **Aucune migration.** Un seul module de production
touché (`kesh-db`), plus le manuel.*

## Intention

Toute recherche dont le terme contient « @ » rend une erreur 500 (`INTERNAL_ERROR`) sur les contacts, les factures
clients et les articles ; on ne peut donc pas retrouver un contact par son adresse électronique, alors que le manuel
dit que la recherche du carnet lit l'e-mail. Le correctif retire « @ » de ce que la recherche plein texte reçoit, comme
les dix autres caractères opérateurs, et ajoute ce qui manquait : **des tests qui exécutent la requête sur MariaDB**.

## Prémisses vérifiées (au code et sur MariaDB)

- **La cause est confirmée par une sonde** (MariaDB **10.11.19**, base jetable `kesh_fix2074` sur le MariaDB de dev,
  table InnoDB avec `FULLTEXT(name)`, **supprimée après la sonde**) :
  `SELECT … WHERE MATCH(name) AGAINST('a@b*' IN BOOLEAN MODE)` rend

  `ERROR 1064 (42000): syntax error, unexpected '@', expecting $end`

  Même erreur pour `@*`, `test@*`, `a@b` et `test@exemple.ch*` (les termes de l'issue, après ajout du `*`). Contre-sonde :
  `Marie*` rend 1 ligne ; `"a b" @3` (l'opérateur de proximité d'InnoDB, `"mots" @distance`) est **accepté** et rend 0.
  Donc « @ » est bien un opérateur de la grammaire `BOOLEAN MODE` : valide **seulement** après une expression entre
  guillemets, syntaxe erronée partout ailleurs. L'erreur remonte en `sqlx::Error` puis en 500.
- **La documentation et le test mentent** : `crates/kesh-db/src/util/search.rs:34-36` (« `@` n'est PAS un opérateur
  `BOOLEAN MODE` — il appartient à la grammaire SQL générale »), `:56` et `:66` (liste « préservés : `@` »), et le test
  `test_escape_at_passes_through` (`:233-237`), qui ne regarde que la chaîne produite, jamais son exécution. La liste
  `BOOLEAN_FT_OPERATORS` (`:41`) compte dix caractères ; l'en-tête, la doc et les commentaires disent « 10 ».
- **Pourquoi `"`, `*` etc. ne cassaient pas** : ils sont dans la liste, donc remplacés par une espace avant la requête.
  Seul « @ » en avait été exclu à tort.

### Inventaire clos des appelants (`grep -rnF "escape_boolean_ft"` et `grep -rnF "AGAINST("` sur `crates/`)

Hors tests, **6 sites de production** de `escape_boolean_ft` (tous appelés avec le terme `trim()`é, dans 5 fichiers),
**7 occurrences d'`AGAINST(`** de production (`products.rs` en porte deux, nom et description) ; chaque site est vérifié au code de `0ebc8d919`.

| # | Site | `AGAINST(` | Terme vide après nettoyage | Verdict |
|---|---|---|---|---|
| 1 | `contacts.rs:202`, requête `:214` | `MATCH(name)` OR `email LIKE` OR numéro client OR IDE | `email/client_number/ide_number LIKE` | **500 aujourd'hui**, corrigé par le correctif central |
| 2 | `invoices.rs:479`, requête `:489` (liste) | `MATCH(c.name)` OR `invoice_number LIKE` OR `payment_terms LIKE` | `LIKE` sur numéro et conditions | **500** (issue) |
| 3 | `invoices.rs:1124`, requête `:1134` (totaux de la liste) | idem | idem | **500** : même cause, **non cité par l'issue** (les totaux sont demandés avec la liste) |
| 4 | `products.rs:126`, requêtes `:138-140` | `MATCH(name)` OR `MATCH(description)` | `AND FALSE` (aucun résultat) | **500** (issue) |
| 5 | `journal_entries.rs:1382`, requête `:1394` | `MATCH(description)` | `AND FALSE` | **500** : `description` du filtre du journal ; non vérifié par l'API (issue) |
| 6 | `reconciliation_group_candidates.rs:149`, requête `:152` | `MATCH(c.name)` OR `LIKE` sur numéros | repli `c.name LIKE` (ou si aucun mot de 3 lettres : `has_fulltext_token`) | **500** quand le terme garde un mot de 3 lettres ou plus avec « @ » (ex. `test@exemple.ch`) ; `@` seul prend le repli `LIKE` et ne casse pas |
| 7 | `supplier_invoices.rs:331-338` | **aucun** : `LIKE` seul, via `escape_like` | — | **200 aujourd'hui**, sans `escape_boolean_ft` ; hors correctif. C'est pourquoi les factures fournisseur répondent 200, comme le dit l'issue |

*Autres occurrences, non appelantes* : `kf005_fulltext_index_e2e.rs:330,352,374,397,685` (requêtes brutes de test, termes
fixes sans « @ »), `contacts.rs:1341,1388,1450` et `journal_entries.rs:5704` (commentaires et test de la chaîne
vide). Le site 5 de l'inventaire de l'issue (« journal_entries ») est donc un **vrai** appelant, `invoices.rs` en porte
**deux**, et les « totaux » du site 3 sont l'ajout de cette fiche. Aucun appel dans `kesh-api` (le contrat HTTP passe
par ces dépôts), `kesh-import`, `kesh-seed` ni `kesh-report`.

Les numéros de ligne sont ceux de `0ebc8d919` et se recontrôlent à l'étape 0.

## Décision

1. **Correctif central, une ligne** : ajouter `'@'` à `BOOLEAN_FT_OPERATORS` (`search.rs:41`). Il y a une **seule**
   source de nettoyage : les six appelants le reçoivent sans autre changement (DRY). La liste compte désormais **11**
   caractères.
2. **Pourquoi l'espace, comme les dix autres**, et non une suppression : même raison que #314. `test@exemple.ch` devient
   `test exemple.ch`, deux mots que l'index a de toute façon séparés (sonde : le point est un séparateur, `exemple*` trouve
   `test exemple.ch`, et `exemple.ch*` aussi ; à recontrôler à l'étape 0 pour « @ » une fois retiré).
3. **Ce qu'une recherche par adresse doit trouver, et ne trouve pas aujourd'hui** :
   - **Contacts** : `email LIKE '%terme%'` est déjà dans la requête (`contacts.rs:218-219`, et dans la branche du terme
     vide) et reçoit le **terme brut**, « @ » compris (`escape_like` n'échappe que `% _ \`). Donc `test@exemple.ch`,
     `test@`, `@exemple.ch` et `a@b` **retrouvent** le contact par son e-mail, dès que « @ » ne casse plus la
     requête. **Pas de `FULLTEXT` sur `email`** (aucun index n'existe sur cette colonne, pas de migration) : le repli
     `LIKE` est la bonne voie, et le manuel dit déjà « y compris sur un fragment ».
   - **« @ » seul** : le terme nettoyé est vide → contacts et factures prennent la branche `LIKE` brute : les contacts
     dont l'e-mail contient « @ » (c'est-à-dire tous ceux qui en ont un) ; les factures ne trouvent rien, aucune
     colonne cherchée n'en porte d'ordinaire ; articles et critère de description du journal : `AND FALSE` (aucun
     résultat, comme pour `+++`). **Réponse 200, jamais 500.**
   - **`a@b`** : `a b` + `*` → `a b*` ; `a` (moins de 3 lettres) n'est pas indexé, `b*` est un préfixe ; le contact dont
     l'e-mail contient `a@b` est retrouvé par le `LIKE`. Le nom peut en plus remonter par `b*`.
   - **Effet secondaire assumé** : le `MATCH(name)` reçoit les mots de l'adresse (`test`, `exemple.ch`) : un contact dont le
     **nom** commence par un de ces mots remonte aussi, comme pour tout terme multi-mots (sémantique « OU », déjà
     documentée en tête de `escape_boolean_ft`). Rien n'est caché ni perdu ; le résultat est un sur-ensemble du bon.
   - **Factures clients, articles, journal, rapprochement** : **aucune** colonne e-mail n'est cherchée, et ce n'est pas à
     ajouter (la fiche ne change pas ce qui est cherché). Un terme avec « @ » ne casse plus, et trouve au mieux ce que ses
     mots trouvent.
4. **La règle de fond** : un nettoyage de chaîne ne se teste pas par sa seule sortie. Chaque dépôt appelant reçoit un
   test d'intégration qui **exécute la requête sur MariaDB** avec « @ » (voir Tests). C'est le défaut de fond de #2074 :
   le test d'origine passait vert pendant que la requête échouait.
5. **Contrat de l'API** : aucun changement de route ni de champ ; une requête qui rendait 500 rend 200. Release `c`,
   **sans ⚠️**.
6. **Pas de renforcement structurel en plus** (pas de capture de l'erreur 1064 pour la transformer en repli `LIKE`) : ce
   serait masquer la prochaine cause du même type. Une garde par liste fermée figure dans les tests (voir plus bas).

## Critères d'acceptation

- **AC-1** `escape_boolean_ft("a@b")` rend `a b` ; `escape_boolean_ft("@")` rend `""` ; `escape_boolean_ft("@gmail.com")`
  rend `gmail.com` ; `escape_boolean_ft("user@example.org")` rend `user example.org`.
- **AC-2** `GET /api/v1/contacts?search=` avec `test@exemple.ch`, `test@`, `@`, `a@b` rend **200** ; avec l'e-mail
  complet d'un contact (ou un fragment contenant « @ »), la liste **contient** ce contact.
- **AC-3** `GET /api/v1/invoices?search=` avec les mêmes termes rend **200** (liste **et** totaux), de même
  `GET /api/v1/products?search=`.
- **AC-4** Le filtre `description` du journal (`journal_entries`) et la recherche de candidats du rapprochement
  (`reconciliation_group_candidates`) rendent un résultat, non une erreur, pour les mêmes termes.
- **AC-5** `GET /api/v1/supplier-invoices?search=` rend toujours 200 (non-régression : `LIKE` seul).
- **AC-6** Une **garde** échoue si un caractère d'une liste fermée d'opérateurs de la grammaire `BOOLEAN MODE` n'est pas
  retiré (voir Tests, T2) : la prochaine omission du même type est vue par le test, pas par un utilisateur.
- **AC-7** La documentation de `escape_boolean_ft` et de `BOOLEAN_FT_OPERATORS` ne dit plus que « @ » est préservé ;
  le nombre d'opérateurs (« 10 ») devient 11 **partout** (grep de la valeur `\b10\b` dans `search.rs`, et de
  « 10 caractères » dans `contacts.rs:1341` et `journal_entries.rs:5704`).
- **AC-8** Le manuel (utilisateur, FR) dit quels caractères la recherche ignore, « @ » compris, et ce que fait une
  recherche par adresse ; les traductions DE/IT/EN, s'il en existe un chapitre, attendent (CLAUDE.md : « viendront plus
  tard »).

## Tâches

- [ ] **0.** Recontrôler les lignes de l'inventaire sur la tête de branche ; relancer la sonde de l'erreur (MariaDB de
      dev, base `kesh_fix2074` ou la base du test) ; **vérifier la tokenisation de « @ » et de « . »** par une sonde
      `MATCH(name) AGAINST('exemple*' …)` sur un nom `test exemple.ch`.
- [ ] **1.** `search.rs` : `'@'` dans `BOOLEAN_FT_OPERATORS` (11) ; réécrire la doc (`:34-36`, `:49-58`, `:66`) : la liste
      des caractères remplacés devient `+ - > < ( ) ~ * " \ @` ; **ne laisser aucune mention** « @ préservé ». Motif d'une
      phrase : « `@` est l'opérateur de proximité d'InnoDB (`"mots" @distance`), erreur de syntaxe partout ailleurs
      (MariaDB 10.11 : `ERROR 1064 … unexpected '@'`) ».
- [ ] **2.** Tests unitaires de `search.rs` : `test_escape_at_passes_through` **réécrit** (renommé `test_escape_at_is_replaced`)
      selon l'AC-1 ; **T2, la garde** : une boucle sur la liste fermée des opérateurs de la grammaire
      (`+ - > < ( ) ~ * " \ @`) vérifie que `escape_boolean_ft(&format!("a{op}b"))` ne contient plus l'opérateur ;
      un test de non-régression `Coop-Vaud` → `Coop Vaud` reste.
- [ ] **3.** Tests d'intégration `#[sqlx::test(migrations = "./test-schema")]`, nouveau fichier
      `crates/kesh-db/tests/recherche_arobase.rs` (modèle : `reconciliation_group_candidates.rs`, `kf005_fulltext_index_e2e.rs`) :
      un test **par dépôt appelant**, chacun semant une ligne qui porte « @ » là où c'est possible, exécutant la **vraie
      requête** du dépôt (`contacts::list_by_company_paginated`, `invoices::list_by_company_paginated` **et** la fonction de
      totaux du site 3, `products::list_by_company_paginated`, `journal_entries::list_by_company_paginated` avec le filtre
      `description`, `reconciliation_group_candidates` via sa fonction publique), avec les termes `test@exemple.ch`, `a@b`,
      `@`, `test@` : **aucune erreur**, et pour les contacts : le contact **est dans le résultat**. Quand un site n'a pas de
      colonne cherchable, on affirme « pas d'erreur, résultat attendu (souvent vide) », jamais « pas d'assertion ».
      Un test de supplier-invoices (non-régression) suffit à une assertion.
- [ ] **4.** Test E2E API (`crates/kesh-api/tests/`, famille de `contact_client_number_e2e.rs`) : `GET /contacts?search=test%40exemple.ch`
      rend 200 et contient le contact ; `GET /invoices?search=…` et `GET /products?search=…` rendent 200.
- [ ] **5.** **Manuel** (tâche « manuel » ci-dessous).
- [ ] **6.** Notes de version (ci-dessous). `CHANGELOG.md` n'est pas écrit dans la story (assemblé à l'intégration).
- [ ] **7.** Mutations (voir ci-dessous). Gate ciblé en cours de boucle ; gate complet au dernier commit de code
      (`scripts/test-fast.sh`, **kesh-db touché : base remise à zéro avant**), puis E2E complet **avant le push** de la PR.
- [ ] **8.** Captures : **aucun contrôle visible ne change** ; on joint au Dev Agent Record le relevé `curl` (code 200 et corps)
      des trois routes sur une installation jetable, **jamais sur le NAS**.

## Tests et mutations prévues

Mutations à jouer (restaurer, puis **toucher le fichier** pour que cargo reconstruise) ; chacune doit faire rougir au moins
un test nommé.

| Mutation | Test qui la tue |
|---|---|
| retirer `'@'` de `BOOLEAN_FT_OPERATORS` | `test_escape_at_is_replaced`, la garde T2, et **chacun des tests d'intégration** (erreur 1064) |
| remplacer `'@'` par la **suppression** au lieu de l'espace (`a@b` → `ab`) | test unitaire AC-1 (`a b`) |
| retirer `'@'` de la liste mais le laisser dans un seul appelant (contourner par `replace` locale dans `contacts.rs`) | test d'intégration des autres dépôts |
| retirer la branche `LIKE` de l'e-mail dans `contacts.rs` | test contact trouvé par son e-mail |
| `escape_like` appliqué à l'e-mail avec le terme nettoyé et non brut | test « fragment contenant `@` » du contact |
| remplacer `AND FALSE` par la suppression de la clause (`products`) | test `@` seul sur les articles : tout le catalogue |
| faire échouer le test E2E : ne plus passer `search` au dépôt | test E2E de la route |

## Tâche « manuel » (règles visibles à écrire)

CLAUDE.md : toute règle visible s'écrit au manuel. **Constat** (grep de `docs/manual/fr`, sur `recherch`) :

- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex:67-71` (« Recherche de contacts ») dit que la recherche lit
  le nom (plein texte), l'e-mail, le numéro de client et le numéro IDE « y compris sur un fragment », et que `*` est
  accepté en suffixe. **Rien** ne dit quels caractères sont ignorés dans la recherche ni que `@` ne fait pas d'erreur.
- `ecritures-comptables.tex:399-420` donne l'astuce `Marc*` pour les écritures.
- `factures-fournisseurs-et-paiements.tex:167` décrit la recherche de factures fournisseur (`LIKE`).
- **Aucune phrase** ne décrit la recherche des factures clients ni du catalogue produits dans le manuel utilisateur.

À écrire (une phrase, au chapitre « Recherche de contacts », en **`carnet-d-adresses.tex:69`**) : *les signes
`+ - > < ( ) ~ * " \ @` ne servent pas à la recherche : Kesh les prend pour des espaces ; l'adresse électronique se
retrouve en tapant l'adresse entière ou un fragment (`dupont@`, `exemple.ch`)*. Et **une phrase de renvoi** dans les chapitres
des factures clients et du catalogue, **à placer par le développement** (les chapitres sont à relire : les lignes ne sont pas
fixées ici). **PDF** : régénérés à la release, non commités ici. `grep -c` de la phrase dans `.tex` ; le PDF, aplati :
`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.

## Notes de version

- **Fixed** — Une recherche dont le terme contient « @ » (une adresse électronique, ou un fragment) ne rend plus d'erreur
  dans les contacts, les factures et les articles ; elle retrouve le contact par son adresse. Les signes `+ - > < ( ) ~ * " \ @`
  restent ignorés dans les termes cherchés ([#2074](https://github.com/guycorbaz/kesh/issues/2074)).

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- Un contact dont le **nom** commence par un mot de l'adresse cherchée remonte avec le contact trouvé par son e-mail
  (sémantique « OU » du plein texte multi-mots) : écrit, non codé.
- Aucune recherche par adresse sur les **factures**, les **articles** ni le **journal** : ces colonnes n'existent pas, la
  fiche n'étend pas ce qui est cherché.
- Le plein texte des **noms** contenant « @ » (rare) n'est pas retrouvé par ce signe : il l'est par ses mots.

## Questions au Project Lead

Aucune qui bloque. Deux points, tranchés par défaut (la fiche les écrit) :

1. **Contacts : remplacer le plein texte par un `LIKE` seul dès qu'un terme contient « @ »** (donc pas de
   sur-ensemble par le nom) ? Par défaut : **non**, un seul traitement, le correctif central ; la variante écarte le
   sur-ensemble du « OU » mais ajoute un cas particulier.
2. **Garde à liste fermée (T2)** : retenue. Dire s'il la veut seulement pour « @ ».

## Dev Notes

- **Un seul code de production change** : `search.rs` (liste + doc). Les six appelants ne se touchent pas ; si un test
  d'intégration rougit sur un autre site, c'est un défaut distinct (issue ou fiche), non un patch d'appelant.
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
  `supplier_invoices` en `LIKE` seul (200). Ajout à l'issue : `invoices.rs:1124` (totaux de la liste).
