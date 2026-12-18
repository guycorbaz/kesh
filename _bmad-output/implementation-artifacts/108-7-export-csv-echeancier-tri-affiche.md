# Story 108.7 : l'export CSV de l'échéancier suit le tri affiché (#1929)

Status: ready-for-dev

*Epic 108 (corrections de la v0.27.1), story 108-7, ex-105-9 ; issue **#1929**, `enhancement`, **P4**, fonctionnalité (kickoff d'origine : `_bmad-output/planning-artifacts/epic-105-deploiement-motifs-101.md`, décision de Guy du 2026-12-15). **Sans migration, sans rupture du contrat de l'API** : le paramètre de tri existe déjà sur la route d'export (voir plus bas) ; seul le serveur cesse de l'ignorer. Fiche rédigée le 2026-12-18 (Sonnet 5.5) sur `epic/108-corrections-0271`, **après la 108-2** (page de l'échéancier : `canWrite`, `canExportCsv`, `data-testid="due-dates-export-csv"` déjà posés).*

## Questions ouvertes pour Guy

Aucune qui bloque. Un point à confirmer, avec recommandation :

- **Q1. L'ordre des lignes à égalité.** La liste départage les égalités par identifiant **décroissant** (`, i.id DESC`, `invoices.rs:1015`) ; l'export les départageait par identifiant **croissant** (`invoices.rs:3160`). « Même ordre que la liste » (la proposition de l'issue) impose le décroissant : à tri égal, deux factures de même échéance changent de place dans le fichier par rapport à la 0.27.0. Sans effet sur les montants ni les comptes. *Recommandation* : suivre la liste (une seule règle d'ordre, écrite une fois), l'écrire au manuel en une phrase. Retenu dans la fiche tant que Guy n'a pas dit autrement.

## Story

En tant que personne qui trie l'échéancier puis exporte,
je veux que le fichier CSV garde l'ordre que je vois à l'écran,
afin de ne pas devoir retrier le fichier dans le tableur.

## L'état des lieux, au code de la tête de l'epic

### Le client envoie déjà le tri

- `frontend/src/routes/(app)/invoices/due-dates/+page.svelte:391-409` (`onExportCsv`) appelle `exportDueDatesCsv({ search, contactId, dueBefore, paymentStatus, sortBy, sortDirection })`. Le commentaire `:395-397` dit au contraire que « le serveur ignore `sortBy` et `sortDirection` » : **à réécrire**.
- `frontend/src/lib/features/invoices/invoices.api.ts:204-208` (`exportDueDatesCsv`) passe par `buildDueDatesQueryString` (`:39-40` pose `sortBy` et `sortDirection`). **Rien à changer côté client**, hors le commentaire.
- Le bouton : `+page.svelte:587-597`, `{#if canExportCsv}` (`canExportCsv = $derived(canWrite)`, `:78`), `data-testid="due-dates-export-csv"` (posé par la 108-2). **La 108-7 n'y touche pas** : un export réapparu au Consultation rougit `due-dates-page-role.test.ts` (`:107`, `:117`).
- Les filtres envoyés à l'export : `search`, `contactId`, `dueBefore`, `paymentStatus` ; **ni `limit` ni `offset`** (l'export n'est pas paginé).

### Le serveur reçoit le tri et l'ignore (la seule ligne fautive)

- Route : `GET /api/v1/invoices/due-dates/export.csv` (`crates/kesh-api/src/lib.rs:1058-1059`), handler `export_due_dates_csv_handler` (`crates/kesh-api/src/routes/invoices.rs:1716`). Il lit les **mêmes** paramètres que la liste (`ListDueDatesQuery`, qui porte `sort_by` et `sort_direction`, `invoices.rs:1168-1171`), force `limit` et `offset` à `None` (`:1733-1734`), et passe par `factures::requete_echeances(demande_echeances(params))` (`:1735`).
- `requete_echeances` (`crates/kesh-api/src/services/factures.rs:487`) pose déjà `sort_by: demande.sort_by.unwrap_or(InvoiceSortBy::DueDate)` et `sort_direction: … unwrap_or(SortDirection::Asc)` (`:543-544`) dans l'`InvoiceListQuery` (`crates/kesh-db/src/repositories/invoices.rs:314-315`). **Le paramètre de tri existe donc déjà** : aucune route, aucun champ, aucun code d'erreur à ajouter ; **aucun changement du contrat de l'API**. Une valeur de tri inconnue est déjà refusée en `400` par l'extracteur (même énumération `InvoiceSortBy` que la liste : `Date`, `DueDate`, `TotalAmount`, `TotalTtc`, `ContactName`, `CreatedAt`, `as_sql_column`, `invoices.rs:177-186`).
- **Le défaut** : `invoices::list_for_export` (`invoices.rs:3121`) reçoit cette requête et **n'en lit que les filtres** : `invoices.rs:3159-3160`, `ORDER BY i.due_date IS NULL, i.due_date ASC, i.id ASC LIMIT`. Sa doc (`:3101-3103`, « Tri : `due_date ASC, id ASC` (NULLs last) ») le dit.
- Ce que la liste fait (`list_by_company_paginated`, `invoices.rs:1005-1015`) : `ORDER BY <col> IS NULL, <col> <ASC|DESC>, i.id DESC` — NULL en dernier quel que soit le sens, égalités par identifiant décroissant.

### Ce que contient le fichier exporté (la fiche le fixe)

- **Aucun tri choisi** : l'écran envoie `sortBy=DueDate`, `sortDirection=Asc` (défauts, `+page.svelte:104-105`) ; un appel sans paramètre (script, clé d'API) reçoit les mêmes défauts (`factures.rs:543-544`). Le fichier est donc **trié par échéance croissante, factures sans échéance en dernier, égalités par identifiant décroissant** — comme la liste à son ouverture.
- **Des filtres actifs** : le fichier contient **toutes** les lignes qui répondent aux filtres de l'écran (recherche, client, « échéance avant », onglet de paiement), **sur toutes les pages** (pas seulement la page affichée), jusqu'à 10 000 lignes (au-delà : `400 RESULT_TOO_LARGE`, inchangé). Rien de cela ne change ; seule la **suite des lignes** change.
- **Statut** : seules les factures validées sont exportées (`invoices.rs:3156-3157`), inchangé.

### Les autres exports CSV de Kesh (cohérence, sans élargir le périmètre)

- **Journal d'audit** (`GET /api/v1/audit-log/export.csv`, `lib.rs:1424`) : ordre fixe `created_at DESC, id DESC` (`crates/kesh-db/src/repositories/audit_log.rs:345,379`) ; l'écran du journal n'a pas de tri par colonne (aucun `sort` dans `audit-log/+page.svelte`) : **pas de tri affiché à suivre, règle sans objet**.
- **Plan comptable** (`accounts/+page.svelte:746`, exporté en CSV ou PDF), **rapports** (`reports/+page.svelte:953`, `exportReport`) et **export global** (`global.zip`, ordre `ORDER BY id`) : exports d'un état, sans tri choisi par l'utilisateur à l'écran ; la fiche ne les relit pas plus avant et **n'y touche pas**. À l'écriture du Dev Agent Record : un `grep -rn "sortBy" frontend/src/routes | grep -i export` pour confirmer qu'aucune autre page n'envoie un tri à un export (inventaire clos du symptôme).
- **L'échéancier est donc le seul export dont l'écran a un tri** : la règle « l'export suit le tri affiché » n'a pas d'autre site. Si l'inventaire de la tâche 1 en trouve un autre, il s'écrit comme issue, il n'entre pas ici.

## Critères d'acceptation

1. **AC1 — Le serveur suit le tri.** `GET /invoices/due-dates/export.csv?sortBy=ContactName&sortDirection=Desc` rend les lignes dans l'ordre que `GET /invoices/due-dates` rend, pour les mêmes filtres, **page entière** concaténée (mêmes identifiants, même suite). Vrai pour chacune des cinq valeurs que l'écran peut envoyer : `Date`, `DueDate`, `TotalTtc`, `ContactName`, dans les deux sens (`TotalAmount` et `CreatedAt` ne sont pas proposés par l'écran mais restent acceptés : un cas de table les couvre).
2. **AC2 — Un seul ordre, écrit une fois.** La clause `ORDER BY` de la liste et celle de l'export viennent **du même helper** (DRY) ; il n'existe plus de seconde clause en dur dans `list_for_export`.
3. **AC3 — Défaut inchangé pour l'échéance.** Sans paramètre de tri, l'export est trié par échéance croissante, NULL en dernier ; **égalités par identifiant décroissant** (Q1).
4. **AC4 — NULL en dernier, dans les deux sens.** Une facture sans échéance reste en dernière position pour `sortBy=DueDate`, `Asc` comme `Desc` (le piège de MariaDB : NULL en premier à l'ASC).
5. **AC5 — Filtres et plafond inchangés.** Mêmes lignes qu'avant pour un même jeu de filtres (seul l'ordre change) ; le plafond de 10 000 lignes et `RESULT_TOO_LARGE` sont inchangés ; `limit` et `offset` restent ignorés.
6. **AC6 — Un tri inconnu reste refusé** : `?sortBy=Bogus` rend la même `400` que la liste (aucun code neuf).
7. **AC7 — Le client envoie le tri affiché** (déjà vrai ; test existant, `due-dates-page.test.ts:610`, conservé) **dans les deux sens** : un cas ajouté couvre `sortDirection: 'Desc'`.
8. **AC8 — Aucun changement visible du bouton ni du Consultation** : `due-dates-page-role.test.ts` reste vert tel quel.
9. **AC9 — E2E.** Une spec trie l'échéancier par la colonne *Client* (clic sur `due-dates-sort-contact`), exporte (`due-dates-export-csv`), lit le fichier et constate que l'ordre des lignes est celui de l'écran. Sélecteurs par `data-testid` seulement.
10. **AC10 — Manuel et guide de l'API** disent la règle nouvelle (tâche 6) ; les deux phrases qui disent l'ancienne disparaissent ; `grep` du symptôme vide.
11. **AC11 — Aucune migration, aucune rupture** : un appel sans paramètre de tri garde le même contrat (même route, mêmes colonnes, mêmes lignes).

## Tâches (tests d'abord)

1. **Inventaire clos des sites touchés (avant tout code).**
   - `grep -rn "list_for_export" crates` : l'export de l'échéancier (`routes/invoices.rs:1743`) est le **seul appelant** de `invoices::list_for_export` (les autres occurrences sont celles de `audit_log`, autre fonction, et des commentaires).
   - `grep -rn "due-dates/export.csv" crates frontend docs` : tests Rust (`invoice_echeancier_e2e.rs:296,366,1012,1789`, `invoice_ttc_e2e.rs:297`, `jour_suisse_nuit_e2e.rs:1213,1249`, `recherche_arobase_e2e.rs:230`), client (`invoices.api.ts:205`), guide (`api-external.md:899`). **Les huit sites de tests Rust existants** lisent la première ligne ou la ligne de l'unique facture : relire chacun pour s'assurer que l'inversion des égalités (Q1) ne les déplace pas ; noter le résultat au Dev Agent Record, test par test.
   - `grep -rn "ignore.*sortBy\|garde l'ordre des échéances\|ordonne pourtant\|due_date ASC, id ASC" crates frontend docs` : **liste des sites du symptôme** (au moins `+page.svelte:395-397`, `due-dates-page.test.ts:599-600`, `invoices.rs:3101-3103,3160`, `facturation.tex:799`, `api-external.md:899`) ; chacun est traité à la tâche 5 ou 6.
2. **Tests rouges.**
   - **DB** (`crates/kesh-db/tests/`, nouveau fichier `invoice_export_tri.rs` ou ajout à un fichier de factures existant, au choix du développeur, qui l'écrit) : `#[sqlx::test(migrations = "./test-schema")]`, une société de test, quatre factures validées (échéances distinctes dont une à égalité, une sans échéance, contacts de noms distincts, totaux distincts). **Un test par cas, nommé** : `export_suit_le_tri_contact_desc`, `export_suit_le_tri_total_ttc`, `export_suit_le_tri_date`, `export_echeance_asc_null_en_dernier`, `export_echeance_desc_null_en_dernier`, `export_egalites_par_identifiant_decroissant`, et **`export_meme_ordre_que_la_liste`** : pour chacune des cinq valeurs de tri et les deux sens, la suite d'identifiants de `list_for_export` égale celle de `list_by_company_paginated` (même requête, `limit` large).
   - **API** (`crates/kesh-api/tests/invoice_echeancier_e2e.rs`, ajout) : `export_csv_suit_sort_by_et_sort_direction` (trois factures, `sortBy=ContactName&sortDirection=Desc`, lit la colonne *Client* du fichier), `export_csv_sans_tri_est_par_echeance` (non-régression du défaut), `export_csv_tri_inconnu_400`. Chaque test **se joue seul** (`cargo nextest run -E 'test(nom)'`) et chaque mutation de la section *Mutations* nomme celui qui rougit.
   - **Frontend** (`due-dates-page.test.ts`, bloc `:596-640`) : cas ajouté « clic deux fois sur *Client* : l'export part avec `sortBy: 'ContactName'` et `sortDirection: 'Desc'` ». Le commentaire de tête du bloc (`:599-600`, « Le serveur ordonne pourtant le CSV par échéance… ») est **réécrit** (l'écart a disparu).
3. **Helper d'ordre** (`crates/kesh-db/src/repositories/invoices.rs`) : extraire de `list_by_company_paginated` (`:1005-1015`) une fonction privée `push_order_by(qb, query)` (l'`ORDER BY`, le commentaire P7 « NULL en dernier » qui l'accompagne, le tri par colonne, le sens, `i.id DESC`), appelée par la liste **et** par `list_for_export`, qui garde son ` LIMIT ` propre. Doc de `list_for_export` (`:3101-3103`) réécrite : « Tri : celui de la requête (`sort_by`, `sort_direction`), comme la liste ». **Aucun autre changement** de repository.
4. **Handler** (`routes/invoices.rs:1716`) : **aucun changement de code attendu** (les paramètres de tri traversent déjà). Réécrire la doc du handler (`:1712-1715`) pour dire que l'ordre est celui de la liste. Un handler migré vers la couche de services ne lit pas `state.pool` (garde `crates/kesh-api/tests/services_motif.rs:2988` : `export_due_dates_csv_handler` y est inventorié) : **ne rien déplacer**, ne pas ajouter de `state.pool` ; si le handler garde son état actuel, la garde reste verte.
5. **Frontend** : réécrire le commentaire `+page.svelte:395-397` (« Propage les filtres et le tri visibles à l'écran ; le fichier suit l'ordre de la liste (#1929). ») ; **aucune autre ligne** de la page.
6. **Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, `.tex` seulement, PDF non commités). **Une règle, écrite une fois**, à l'endroit où elle l'est déjà (`:799`, marqueur R451) ; ailleurs on renvoie :
   - Remplacer « L'export CSV garde l'ordre des échéances, quel que soit le tri affiché. » par : « L'export CSV suit le tri affiché~: mêmes filtres, mêmes lignes, même ordre que la liste, **toutes pages comprises** ; à tri égal, la facture la plus récente d'abord. Sans tri choisi, il est par échéance, de la plus proche à la plus lointaine, les factures sans échéance en dernier. Il compte 10 000 lignes au plus~: au-delà, affinez les filtres. » (la dernière phrase n'y est pas, vérifier d'abord si une autre ligne la porte déjà ; ne l'écrire qu'une fois).
   - Conserver la suite de la ligne (« Sa colonne *Total* est le total TVA comprise », R451) : règle voisine, non touchée.
   - **Toute règle visible** de la story y figure : suit le tri, toutes pages, ordre des égalités, défaut, plafond. Vérifier par `grep` que « quel que soit le tri affiché » ne figure plus nulle part ; **PDF aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), sans le commiter (les PDF se régénèrent à la release).
   - Chapitres qui renvoient à l'échéancier (bandeau de rôle, aide) : aucun ne répète la règle, **aucun changement** ; le dire au Dev Agent Record après `grep -rn "export" docs/manual/fr/chapitres/utilisateur/*.tex | grep -i "échéanc"`.
7. **Guide de l'API** (`docs/api-external.md:899`) : remplacer la phrase « L'export CSV de l'échéancier … garde l'ordre des échéances, quel que soit `sortBy`. » par la règle nouvelle, avec la **mention de la version** (« depuis la v0.27.1 »), l'annonce « ajout : aucun contrat existant ne change, sauf l'ordre des lignes du fichier, qui suit désormais `sortBy` et `sortDirection` (jusqu'à la v0.27.0 : toujours par échéance) ». **Pas de ⚠️ de rupture** : le format, les colonnes et les lignes sont les mêmes ; seule la suite change, et le paramètre existait ; la règle « Versions de l'API » classe cela en `c`. À confirmer à la revue : si elle juge qu'un script qui comptait sur l'ordre par échéance est une rupture, ce serait un `b` et un ⚠️ — **la fiche tient `c`**, parce que l'ordre d'un export n'a jamais été garanti par le contrat quand `sortBy` est passé (il était simplement ignoré).
8. **E2E** (`frontend/tests/e2e/`, nouvelle spec `invoices-echeancier-export-tri.spec.ts` ou ajout à `invoices_echeancier.spec.ts`) : patron `telecharger` de `accounts-export.spec.ts:62-71` ; données de démonstration inventées (trois clients de noms ordonnables) ; clic sur `due-dates-sort-contact`, puis sur `due-dates-export-csv` ; lecture du fichier, ordre de la colonne *Client* égal à l'ordre des lignes de la page. **Suite complète avant tout push** (règle de CLAUDE.md, montage `docs/testing.md`).
9. **Recette visuelle** : le bouton et l'écran ne changent pas : **aucune capture de contrôle** ; une capture du **fichier ouvert** n'a pas d'intérêt. Le dire au Dev Agent Record (la règle vise un contrôle visible modifié ; ici aucun).
10. **Gates** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, gate ciblé `binary(…)` entre deux passes ; **gate complet** au push, base remise à zéro d'abord (`kesh-db` touché : gate complet dès la première remédiation) ; `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`. Aucune clé i18n n'est ajoutée ni retirée : `sitesTotal` de `i18n-keys.test.ts` ne bouge pas (à constater, pas à supposer).

## Mutations (chacune se joue seule ; le test nommé rougit)

- **M1** — dans `list_for_export`, rétablir `ORDER BY i.due_date IS NULL, i.due_date ASC, i.id ASC` : rougissent `export_suit_le_tri_contact_desc`, `export_suit_le_tri_total_ttc`, `export_meme_ordre_que_la_liste` (DB) et `export_csv_suit_sort_by_et_sort_direction` (API).
- **M2** — le helper ignore `sort_direction` (toujours `ASC`) : rougit `export_echeance_desc_null_en_dernier` et `export_meme_ordre_que_la_liste` (sens `Desc`).
- **M3** — le helper n'ajoute plus `IS NULL` avant la colonne : rougissent `export_echeance_asc_null_en_dernier` et `export_echeance_desc_null_en_dernier`.
- **M4** — le helper départage par `i.id ASC` : rougit `export_egalites_par_identifiant_decroissant`.
- **M5** — le handler force `params.sort_by = None; params.sort_direction = None` : rougit `export_csv_suit_sort_by_et_sort_direction` (API).
- **M6** — `onExportCsv` n'envoie plus `sortDirection` : rougit le cas ajouté de `due-dates-page.test.ts` (AC7) ; sans `sortBy` : rougit `due-dates-page.test.ts:610`.
- **M7** — l'export ne renvoie plus `400` sur un tri inconnu (valeur retombée sur le défaut) : rougit `export_csv_tri_inconnu_400`.
- **Restauration** : après chaque mutation restaurée par `cp`/`mv`, **toucher le fichier** (cargo garde sinon le binaire muté) ; le Dev Agent Record n'affirme une mutation que si elle a tourné, avec le nom du test rouge.

## Modules (règle de splitting)

**Trois modules** de production et de tests, sous la borne de cinq : `kesh-db` (repository `invoices.rs`, helper et doc), `kesh-api` (tests seulement, doc de handler), `frontend` (`invoices/due-dates`, commentaire et test). Plus le manuel et le guide de l'API (documents, pas des modules). **Pas de découpage.** Aucun fichier partagé avec la 108-5 déclaré à l'epic ; `docs/api-external.md` et `facturation.tex` sont des fichiers communs : la 108-5 n'y touche pas à la connaissance de cette fiche, mais le second arrivé résout, en gardant les deux (règle des fichiers communs).

## Version, migration, contrat de l'API

- **Migration** : aucune. **Version** : `c` (voir tâche 7). Cette story est une **fonctionnalité** dans un epic de corrections : sortie en premier si la coupure ne tient pas (§ *Ordre* de l'epic) ; **une story sortie n'emporte rien d'autre** (pas de migration).
- Compatibilité : le client de la 0.27.0 envoie déjà le tri ; un serveur de cette version rend un fichier dans un ordre qui le suit. Un client plus ancien qui n'envoie pas de tri reçoit l'ordre par échéance, à égalités inversées.

## Charte d'interface

Aucun contrôle ni libellé neuf ; aucune clé i18n. Le bouton, son emplacement et son masquage au Consultation (108-2) ne changent pas.

## Dev Notes

- **Ne pas dupliquer l'`ORDER BY`** : la cause du défaut est une seconde clause écrite à la main (`invoices.rs:3160`), restée derrière quand la liste a gagné ses tris. Le helper de la tâche 3 est le correctif de la classe, pas seulement du symptôme.
- **`TotalTtc` est une expression, non une colonne** (`invoices.rs:182`) : elle est valide dans l'`ORDER BY` de l'export puisque la requête de l'export joint déjà `amount_due_derived_joins()` et sélectionne `{ttc} AS total_ttc` (`:3141-3149`) ; le test `export_suit_le_tri_total_ttc` le prouve, ne pas le supposer.
- **Cas rare écrit, non codé** : deux exports lancés pendant qu'une facture est validée ou réglée peuvent différer d'une ligne ; l'ordre d'un fichier est celui d'un instantané, sans effet sur les comptes. Rien à coder.
- **Cas rare écrit, non codé** : le fichier suit le tri **au moment du clic** ; si la liste a été relue entre-temps par un autre onglet, la même règle vaut pour le filtre. Rien à coder.
- Aucune donnée réelle : clients, montants et numéros des tests sont inventés.
- **Passes de revue** : le prompt de chaque passe **nomme le manuel** (PDF aplati avant de greper) et exige la liste des axes exercés et non exercés.

## Notes de version

*Corrigé* : l'export CSV de l'échéancier suit désormais le tri choisi à l'écran (colonne et sens), avec les mêmes filtres que la liste ; sans tri choisi, il reste par échéance. À tri égal, la facture la plus récente vient d'abord. Aucun effet sur les montants ni sur les comptes, aucun changement de format. (#1929)

## Dev Agent Record

*À remplir au développement. Il n'affirme que ce qui a tourné : chaque mutation avec le nom du test rouge, chaque gate avec son périmètre (ciblé ou complet), l'inventaire de la tâche 1 test par test.*

## File List

*À remplir.*

## Change Log

- 2026-12-18 — Fiche rédigée (Sonnet 5.5), `create-story`. Aucune validation passée.
