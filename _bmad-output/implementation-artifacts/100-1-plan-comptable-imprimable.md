# Story 100.1 — Imprimer le plan comptable en PDF, l'exporter en CSV, avec ou sans les comptes archivés

Status: ready-for-dev

Epic 100 (« Socle de l'interface, suite », ouvert le 2026-12-09 ; pas de fichier d'epic propre : le kickoff vit à la ligne `epic-100` de `sprint-status.yaml` et dans `planning-artifacts/epic-98-socle-interface.md`). Release visée : v0.27.0 (18 décembre 2026, numéro provisoire). Issue : **#2056** (P2, milestone v0.27.0). **Aucune migration, aucune règle comptable** ; **une route ajoutée à l'API, sans rupture** (`c`, § *Numérotation des versions*).

## Story

En tant que **personne qui tient ou relit un plan comptable** (comptable, fiduciaire, lecteur en Consultation),
je veux **imprimer le plan comptable en PDF, ou l'exporter en CSV, avec ou sans les comptes archivés**,
afin de **le remettre à une fiduciaire, le joindre aux archives d'un exercice et le relire d'un coup d'œil**.

Décision de Guy du 2026-12-11 : « un plan comptable imprimé est un outil quasi indispensable pour un comptable ». Les points marqués **(reco.)** de l'issue sont des **recommandations, révisables par Guy** : colonnes sobres sans les rôles particuliers, CSV dans la même story. Ils sont écrits comme tels ci-dessous.

## Vérification préalable

Faite le 2026-12-11 sur la branche `story/100-1-plan-comptable-imprimable` (partie de `epic/100-socle-interface-suite`).

- **Aucune sortie imprimable du plan** : `git grep -n "plan-comptable\|chart-of-accounts"` sur `crates/kesh-report/src` et `crates/kesh-api/src/routes` ne rend rien ; `kesh-report/src/lib.rs` n'a aucun rendu de plan. L'écran seul le montre.
- **Issue non couverte** : recherche `--state all` sur « plan comptable imprimer PDF export » : seule #2056. Aucun commit ni PR déjà fusionné.
- **Étape 0 du développement** : voir T0 ; relire `git diff --name-only origin/main...HEAD` et les branches `origin/epic/*` et `origin/story/*` sur les fichiers de § *Fichiers touchés* (la page `accounts/+page.svelte`, `pdf.rs`, `csv.rs`, les quatre `messages.ftl`, `plan-comptable.tex` sont des fichiers que d'autres epics touchent) ; recompter les numéros `% R…` libres (§ *Manuel*).

## Ce qui se lit au code

Chemins relatifs à la racine du dépôt.

### 1. Ce que montre l'écran (la référence de l'ordre et des groupes)

- `frontend/src/routes/(app)/accounts/+page.svelte:197` : `treeAccounts = buildAccountTree(accounts)`. L'écran ne trie rien lui-même : il met la liste de l'API **en ordre d'arbre**.
- `frontend/src/lib/features/accounts/account-options.ts:212-240` (`buildAccountTree`) : parcours en profondeur depuis les racines, chaque compte suivi de ses sous-comptes, **les frères dans l'ordre reçu (celui de l'API, par numéro)**. Une **racine** est un compte sans parent, **ou dont le parent n'est pas dans la liste** (cas rare : Kesh refuse d'archiver un compte qui a des sous-comptes actifs, `routes/accounts.rs:1992`, et de réactiver ou créer un compte sous un parent archivé, manuel `plan-comptable.tex:65, :247` ; il ne naît que de données anciennes ou de SQL ; `ArbreComptes::depuis_noeuds` émet alors un `tracing::warn!` « parent inconnu », à signaler en Dev Notes). Un compte rangé sous un groupe dont le numéro ne l'encadre pas s'affiche sous son vrai parent. Un cycle (aucun chemin d'écriture n'en produit) : ajouté à la fin, niveau 0.
- `+page.svelte:650-662` : une ligne par compte, **retrait de `16 + level × 24` px**, numéro (monospace) puis nom, puis pastille du type (`typeLabel`, `:663`), puis, selon le cas, devise (`:671`, multi-devises seulement), rôle (`:683`), « Non postable » (`:693`), « (Archivé) » (`:701`, `account-archived-label`). Une ligne archivée est à 50 % d'opacité (`:652`).
- Il n'y a **pas de ligne de classe ou de groupe distincte** : les « classes » et « groupes » sont des **comptes** (`parent_id`), non imputables (`postable = false`) en général ; ce sont eux que l'arbre indente. Le PDF les rend donc comme l'écran : un compte, un niveau.
- La case de l'écran s'affiche **« Afficher les comptes archivés »** (`:626-627`, `account-show-archived-toggle` ; clé `accounts-show-archived`, fr-CH `messages.ftl:251`) ; le manuel actuel l'écrit « Afficher les archivés » (`plan-comptable.tex:12, :102, :247, :249`) : **le manuel de la story nomme le libellé affiché** et corrige ces sites dans le même commit. Pour les comptes, le mot **« désactivé » n'apparaît nulle part** (il existe ailleurs : `error-cannot-disable-self`, `vat-rates-deactivated`, `admin-backup-auto-disabled`) : l'état s'appelle **archivé** (`account-archived-label` = « Archivé », `messages.ftl:222` ; route `PUT /accounts/{id}/archive`, `crates/kesh-api/src/lib.rs:654` ; colonne `active`, `crates/kesh-db/src/entities/account.rs:229`). Décision Q1 (§ *Décisions*).
- La lecture de l'écran : `fetchAccounts(includeArchived)` → `GET /api/v1/accounts?includeArchived=…` (`frontend/src/lib/features/accounts/accounts.api.ts:11-14`).

### 2. La lecture côté serveur

- `GET /api/v1/accounts`, `crates/kesh-api/src/lib.rs:1284` (`authenticated_routes`, **tous rôles**, Consultation compris) → `routes/accounts.rs:475` `list_accounts` → `services/plan_comptable.rs:38` `lister(acces, lecture, inclure_archives)` ; exigence `EXIGENCE_LISTER` (`plan_comptable.rs:28` : Consultation, portée MCP `BooksRead`) ; **« une lecture sans trace »** (en-tête du module, `:1-2`).
- `kesh-db/src/repositories/accounts.rs:784-806` `list_by_company(pool, company_id, include_archived)` : `ORDER BY number`, `active = TRUE` quand les archivés sont exclus. « Un plan comptable est borné à ~200-400 comptes » (`:783`), sans pagination.
- Paramètre de requête : `ListAccountsQuery { include_archived }`, `camelCase`, `#[serde(default)]` (`routes/accounts.rs:31-36`).
- `AccountResponse` (`routes/accounts.rs:385-430`) : `number`, `name`, `account_type` (`Asset | Liability | Revenue | Expense`, `kesh-db/src/entities/account.rs:12-17`), `parent_id`, `active`, `role`, `postable`, `currency`, `mirror_account_id`… ; **aucun solde**.
- **Une route statique sous `/api/v1/accounts/…` voisine de `{id}` a un précédent** : `POST /api/v1/accounts/groups` (`lib.rs:646`) coexiste avec `PUT /accounts/{id}` (`lib.rs:650`).

### 3. Le moteur PDF des rapports

- `crates/kesh-report/src/pdf.rs` (5794 lignes) : `PdfBuilder` (`:482`) — `new_page` (`:534`), `ensure_space_for_row` (`:562`), `write_line`, `write_inline`, `write_right` (alignement à droite par mesure), `finalize` (`:643`) qui dessine le pied « page X / Y » sur toutes les pages. Constantes de page : A4 portrait, marges 15 mm, `LINE_HEIGHT_MM = 4.2` (`:49-69`). `PdfContext` (`:89`) : `company_name`, `locale`, `empty_message`, `section_labels`. `draw_header_with` (`:752`) écrit société (gras 14), titre (gras 12), « Période : … » ; **aucune** fonction d'en-tête sans période : le plan, qui n'a pas de période, écrit le sien.
- **Le pied « page X / Y » est écrit en français en dur** (`draw_footers`, `pdf.rs:628-632` : `format!("page {} / {}", …)`) : dans un PDF allemand, le seul mot français serait « page » (voir AC-9).
- Retrait par niveau, déjà éprouvé : `GROUPE_RETRAIT_PAS_MM = 4.0`, `GROUPE_RETRAIT_MAX_MM = 5 × 4.0` (`pdf.rs:1191-1195`), `retrait_groupe_mm(depth)` (`:1208`) ; troncature `truncate_with_ellipsis` (`:423`) ; formatage de date `format_swiss_date` (`:411`).
- **Répéter l'en-tête de colonnes à chaque page** : le moteur sait déjà le faire pour les colonnes de devise (`en_tete_devises`, `pdf.rs:499` et `new_page`, #1421). Un plan de 300 comptes tient sur 5 à 6 pages : sans en-tête répété, une page de milieu n'a pas de titre de colonne.
- Un rapport voisin, sans période : `render_project_expenses_pdf` (`pdf.rs:2186-2236`) écrit à la main société / titre / ligne libre, avec un message vide sans en-tête de période.
- **Le PDF des rapports est français seulement** : `load_pdf_context` (`crates/kesh-api/src/routes/reports.rs:1118-1137`) construit toujours `PdfContext::fr_ch_default` ; seule `locale` (BCP-47, de `companies.accounting_language`) est posée, « informatif ». **#1426** (P4, milestone « Plus tard », ouverte) : les clés `reports-pdf-*` (`messages.ftl:2495-2499`) sont posées dans les quatre langues et **non lues**, par décision de Beat du 2026-11-18 (« pas de mot allemand isolé dans un PDF français »). L'issue #2056 dit « langue de l'utilisateur, comme les autres rapports » : **la prémisse est fausse** (les autres rapports ne suivent aucune langue) ; décision Q2 (§ *Décisions*).
- **Il n'y a pas de langue par utilisateur** (`crates/kesh-db/src/entities/user.rs` : aucun champ de langue), mais **trois langues dans le code** : (1) **`KESH_LANG`**, langue de l'installation et de l'interface (`state.config.locale`) ; (2) **`companies.accounting_language`**, « langue des libellés comptables (noms de comptes, etc.) » (`entities/company.rs:162-163`) ; (3) **`companies.instance_language`**, langue des **documents remis à un tiers** : facture, son PDF, e-mails (`entities/company.rs:164-168`). La locale des PDF de rapports vient de `accounting_language` (`services/rapports.rs:1101`, `util.rs:186` `map_language_to_bcp47`). L'export CSV du journal d'audit s'interdit `accounting_language` et suit `KESH_LANG` (`routes/audit_log.rs:15-17`, manuel `tracabilite-journal-d-audit.tex:81`).
- Test de lecture d'un PDF : `kesh-report/src/texte_pdf.rs` (`lignes`, `poses`) lit un PDF **non compressé** (profil de test seulement) ; abscisse conservée par `poses` (le retrait se lit).

### 4. Le CSV des rapports

- `crates/kesh-report/src/csv.rs` : BOM UTF-8 (`:36`, `write_bom` `:131`), séparateur `;`, fin de ligne CRLF (`make_writer` `:47-51`), **toute cellule de texte passe par `txt()`** (`:42`, `csv_sanitize` : neutralise les formules), montants jamais passés par `txt`. En-têtes **français fixes**, quelle que soit la langue (`render_trial_balance_csv`, `csv.rs:582` et `:645-655` : `Niveau`, `TypeLigne`, `NumeroCompte`, `NomCompte`…), constantes de ligne en français minuscule (`type_ligne` `:232` : `groupe`, `compte`…). Un rapport vide écrit l'en-tête seul (`:937-940`).

### 5. La route d'un export de rapport (le patron à suivre)

- `routes/reports.rs:922-980` `export_trial_balance` : `validate_format` (`:273`, `pdf|csv` en minuscules strictes, sinon `400 VALIDATION_ERROR`) → `ContexteAcces::depuis_api` → `acces.exiger(…)` → rendu → `build_export_response_with_locale` (`:1180`) : `Content-Type`, `Content-Disposition` RFC 5987 (`util::build_content_disposition`), nom `kesh-{slug du type}-{société}-{période}.{ext}` (`build_filename` `:1204`) ; slug de type localisé par `reports-filename-{type}` (`resolve_type_slug` `:1145`, quatre langues, `messages.ftl:2487-2494`).
- Les rapports passent par `Rapport<T, U>` (`services/rapports.rs:470`) qui **écrit une trace d'audit à l'export** (`report.exported`, `tracer` `:586`). Le plan comptable n'en écrit aucune à la lecture (`plan_comptable.rs:1-2`) : décision Q3.
- Le nom de fichier des rapports porte une **période** ; le plan n'en a pas : son nom portera la **date d'impression** (date de Zurich, `lecture.aujourd_hui()`, comme la balance âgée `services/rapports.rs:982-991`), **lue une seule fois** par requête (en-tête « Imprimé le » et nom du fichier).
- Côté frontend : `downloadReport` (`frontend/src/lib/features/reports/reports.api.ts:466-478`) = `apiClient.getBlob(url)` + `triggerDownload(blob, filename)` (`$lib/shared/utils/download.ts`, qui sait aussi lire `Content-Disposition`). À réutiliser, non à recopier.

### 6. L'arbre côté Rust

`kesh-report/src/groupes.rs:144-` `ArbreComptes` (`depuis`, `parent`, `noeud`) résout `parent_id` avec les mêmes garde-fous que l'écran (parent inconnu ou cycle : le compte devient racine) ; il ne donne pas l'**ordre de parcours**. Le rendu du plan écrit donc le parcours en profondeur (frères dans l'ordre reçu, par numéro) et **réutilise `ArbreComptes::parent`** pour résoudre les parents, sans second résolveur. Écart assumé avec l'écran sur un cycle (AC-4, *Angles morts*).

## Décisions

### De Guy (2026-12-11, issue #2056)

D1. Un bouton **« Imprimer (PDF) »** sur l'écran du plan comptable. D2. Une case **« Inclure les comptes désactivés »**, décochée par défaut ; cochée, ces comptes figurent, **marqués**. D3. En-tête (société, date d'impression) ; comptes dans l'ordre et les groupes de l'écran, numéro, libellé, type ; **sans soldes**. D4. Même moteur PDF que le bilan et la balance. D5. Tous les rôles, Consultation compris. D6. Règles visibles écrites au manuel utilisateur. Sans migration ; une route ajoutée.

### De Guy (2026-12-11, réponses aux questions Q1 à Q4 de la fiche) — closes

- **Q1 — « archivé » partout** : écran, PDF, CSV, manuel. Le mot « désactivé » ne s'emploie pas pour un compte.
- **Q2 — le plan s'imprime dans la langue de la comptabilité de la société, `accounting_language`**, pour **tout** le PDF et le CSV : titre, en-têtes, mentions, pied de page, libellés de comptes. Les autres PDF restent inchangés (#1426 reste ouverte). *Pourquoi `accounting_language`* : c'est la langue dans laquelle sont saisis les noms de comptes que ce document imprime ; un plan dont les libellés sont allemands et les en-têtes français serait un mélange. *Pourquoi l'interdit de `audit_log.rs:15-17` ne s'applique pas* : cet interdit vaut pour le **journal d'audit**, document d'écran dont les libellés viennent du vocabulaire de l'interface (`KESH_LANG`) ; le plan imprimé est un **autre document**, remis à une fiduciaire, et son contenu (les noms de comptes) est dans la langue comptable. `instance_language`, langue des documents adressés à un tiers (factures), n'est pas retenue : le plan n'est pas un document de facturation. **La CSV suit la même langue** pour ce qui est des libellés de comptes (les noms) ; ses **en-têtes de colonnes restent français fixes**, comme tous les CSV de Kesh (C7).
- **Q3 — aucune trace d'audit** (« cette impression n'a aucun aspect légal »). Le manuel d'audit corrige sa phrase générale (`tracabilite-journal-d-audit.tex:22`, « tous les exports sont tracés ») par une **exception écrite** (tâche manuel).
- **Q4 — case d'impression indépendante** de celle de l'écran, décochée à l'ouverture ; **libellés distincts et placement à côté des boutons d'impression** pour éviter la confusion : « **Inclure les comptes archivés dans l'impression** » (à fixer avec les clés i18n ; la case de l'écran reste « Afficher les comptes archivés »).

### Recommandations de l'issue, révisables par Guy (reco.)

R1. **Colonnes sobres, sans les rôles particuliers** (ni rôle, ni « non postable », ni devise, ni compte miroir). R2. **Un export CSV avec le même filtre, dans la même story.**

### Choix de l'orchestration (à juger comme tels)

C1. **Vocabulaire : « archivé »** (décision Q1), celui de l'écran, du manuel et de la route d'archivage ; la marque est « archivé ». Seuls les textes de l'issue disent « désactivé ».
C2. **Route `GET /api/v1/accounts/export?format=pdf|csv&includeArchived=true|false`** (même voisinage que `POST /accounts/groups`), montée dans `authenticated_routes` **à côté de `GET /accounts`** (`lib.rs:1284`) : même rôle (Consultation), mêmes clés d'API (lecture). Plutôt que `/reports/…`, dont tout export exige un exercice (`fiscalYearId`) que le plan n'a pas.
C3. **Langue du PDF et du CSV : `accounting_language` de la société** (décision Q2, pourquoi ci-dessus), **tous les libellés du PDF dans cette langue**, pied de page compris, tirés de nouvelles clés `accounts-pdf-*` des quatre catalogues. Les autres PDF restent français (#1426 hors périmètre).
C4. **Aucune trace d'audit** (décision Q3 ; comme `GET /accounts`, `plan_comptable.rs:1-2`).
C5. **La case d'impression est indépendante de « Afficher les comptes archivés » de l'écran** (décision Q4) : décochée au chargement de la page quelle que soit la case de l'écran, jamais synchronisée ; libellé « Inclure les comptes archivés dans l'impression », **placée à côté des deux boutons d'impression**, non à côté de la case de l'écran.
C6. **Les lignes qui ont des sous-comptes s'impriment en gras** (les classes et groupes se lisent d'un coup d'œil, sans colonne de plus) ; pas de ligne de groupe inventée. Le gras ne se lit pas par `texte_pdf` (`TextePose` n'a ni police ni graisse) : son test vit dans `pdf.rs`, avec l'aide privé `pdf_poses` (champ `bold`, `pdf.rs:3954`).
C7. **CSV (reco. R2)** : colonnes `Niveau;NumeroCompte;NomCompte;Type;Etat`, **en-têtes français fixes** comme les autres CSV (`csv.rs`), `Type` = `actif | passif | produit | charge`, `Etat` = **`ouvert | archive`** (distinct des valeurs de `Type`, pour un filtre de tableur), `Niveau` = profondeur (0 = racine), dans l'ordre d'arbre ; texte par `txt()`, BOM, `;`, CRLF.
C8. **Mention du filtre en en-tête**, sur une ligne : « Comptes actifs seulement » / « Comptes actifs et archivés » (clés `accounts-pdf-filter-*`), de façon que la feuille imprimée dise ce qu'elle contient.

## Critères d'acceptation

1. **Boutons et case (écran `/accounts`).** Trois contrôles, visibles pour **tous les rôles** (Consultation compris), sans condition `canModify()` : une case **« Inclure les comptes archivés dans l'impression »** (décochée à chaque chargement, placée à côté des deux boutons, `data-testid="account-print-include-archived"`, distincte de la case de l'écran « Afficher les comptes archivés »), un bouton **« Imprimer (PDF) »** (`account-print-pdf-button`) et un bouton **« Exporter (CSV) »** (`account-export-csv-button`). Un clic télécharge le fichier (nom lu de `Content-Disposition`) ; pendant la demande le bouton est désactivé et ne part qu'une fois ; un échec affiche un toast, sans autre effet. Les états de chargement et d'échec sont ceux de l'export des rapports (`reports-export-loading`, `reports-export-error-generic`) ou de clés neuves du même ton (`accounts-export-error`, le texte « le rapport » de `reports-export-error-generic` étant impropre ici). **En-tête de page** : la story **ne change pas l'en-tête** (`<h1>` écrit à la main, `gabarit-inventory.test.ts:52` : `'routes/(app)/accounts/+page.svelte': 1`, intact) ; elle ajoute le groupe case + deux boutons dans la zone d'actions existante. Adopter `PageHeader` (`components/ui/page-header/`, livré par la 98-3) est un chantier d'écran, hors de cette story sauf nécessité constatée à la recette visuelle, qui le dirait alors au Change Log.
2. **Route.** `GET /api/v1/accounts/export` : `format=pdf|csv` (minuscules strictes, absent ou autre : `400 VALIDATION_ERROR`, **contrôlé avant tout accès**, comme `validate_format`) ; `includeArchived` facultatif, `false` par défaut (mal formé : le `400` en texte brut de l'extracteur d'axum, comme `GET /accounts`). Réponse binaire : `application/pdf` ou `text/csv; charset=utf-8`, `Content-Disposition: attachment` avec `filename*` RFC 5987. **Nom** : `kesh-{slug}-{société}-{AAAA-MM-JJ}.{pdf|csv}`, `slug` = valeur localisée de la clé `reports-filename-chart-of-accounts` (fr `plan-comptable`, de `kontenplan`, it `piano-dei-conti`, en `chart-of-accounts`), date = jour de Zurich.
3. **Droits.** Exigence **Consultation** (`Exigence { role_api: Consultation, portee_mcp: None }` : jamais servi au MCP, comme `EXPORT_SANS_MCP`, `services/rapports.rs:151`), donc Consultation, Comptable, Administrateur et clé d'API en **lecture**, **sans condition de plus** ; pas d'autre route, pas de refus propre aux clés. Multi-sociétés strict : la société est celle du jeton (aucun paramètre `companyId`). **Aucune trace d'audit** (C4).
4. **Ordre et groupes = écran.** Les comptes sortent en **ordre d'arbre** : parcours en profondeur depuis les racines, chaque compte suivi de ses sous-comptes, **frères par numéro**, parent résolu par `ArbreComptes::parent` ; un compte dont le parent n'est pas dans la liste (parent archivé quand les archivés sont exclus) est une **racine**, exactement comme `buildAccountTree`. Le **niveau** (profondeur, **0 pour une racine**) se lit au **retrait** du numéro : `retrait_groupe_mm(niveau + 1)` (`pdf.rs:1208`, qui compte les racines au niveau 1), soit 4 mm par niveau, plafonné à 20 mm (`GROUPE_RETRAIT_MAX_MM`) ; sans le `+ 1`, racines et niveau 1 auraient le même retrait ; un compte qui a des sous-comptes dans la liste imprimée est en **gras** (C6). Test de parité : § *Ce que les tests figent* (fixture à suite attendue écrite à la main, sans cycle), y compris un compte rangé sous un groupe dont le numéro ne l'encadre pas.
5. **Comptes archivés.** Par défaut, **exclus** (`list_by_company(…, false)`). Cochée, ils sont **inclus à leur place d'arbre** et marqués « archivé » après le libellé (PDF) / `Etat = archive` (CSV). Un compte archivé dont le parent est actif reste sous lui ; un compte actif sous un parent archivé, archivés exclus, remonte en racine (AC-4) : **cas rare**, que l'application empêche (§ 1), écrit au manuel en une phrase. Le total « N comptes » n'est pas imprimé (non demandé) ; la ligne du filtre (C8) dit le contenu.
6. **Contenu du PDF.** En-tête : **nom de la société** (gras), **titre** « Plan comptable » (gras), **« Imprimé le JJ.MM.AAAA »** (`format_swiss_date`, date de Zurich), **la ligne du filtre** (C8) ; puis, par compte : **numéro**, **libellé**, **type** (Actif / Passif / Charge / Produit, `account-type-*` de la langue du PDF). **Sans solde, sans montant, sans rôle, sans « non postable », sans devise, sans compte miroir (reco. R1).** **L'en-tête de colonnes se répète en tête de chaque page** (écrit par le rendu du plan lui-même, `PdfBuilder` intact, T1.3). Un libellé trop long est tronqué par `…` sans chevaucher la colonne du type. Un plan **sans compte** (filtre vide) écrit les en-têtes puis un message « Aucun compte. » (clé `accounts-pdf-empty`), sans erreur ; le PDF est valide. Les propriétés du PDF portent le **titre réel**, `Plan comptable` / `Kontenplan` / `Piano dei conti` / `Chart of accounts` (quatre titres ASCII : `set_pdf_title`, `pdf.rs:712`, n'est pas exercé par eux ; **aucun test d'accents n'est prétendu**).
7. **CSV (reco. R2).** Colonnes et valeurs de C7, **même filtre** que le PDF (même fonction de liste, même ordre) ; en-tête seul si le plan est vide ; un nom de compte qui commence par `=`, `+`, `-`, `@` sort neutralisé (`txt`) ; BOM, `;`, CRLF.
8. **Pas de solde, pas de période.** Ni `fiscalYearId`, ni montant dans le PDF, le CSV, la requête ou la réponse : la balance les donne.
9. **Langue.** Tous les libellés du PDF — titre, « Imprimé le », ligne du filtre, en-têtes de colonnes, types, mention « archivé », message vide **et le mot « page » du pied** — viennent du catalogue de **`accounting_language` de la société** (décision Q2 ; quatre langues : fr-CH, de-CH, it-CH, en-CH), jamais d'un mélange. Une langue inconnue retombe sur fr-CH (`map_language_to_bcp47`). Le **pied** est écrit par le rendu du plan dans la langue du plan (T1.3) ; le `PdfBuilder` partagé, et donc le pied « page » des autres rapports, ne change pas. Les en-têtes du CSV restent français fixes (C7).
10. **API, sans rupture.** `GET /accounts`, ses réponses et tous les autres exports **ne changent pas** ; la route est un ajout (`c`). `docs/api-external.md` : ligne du tableau de la § 7 (plan comptable : `GET /accounts/export`), un paragraphe du contrat (paramètres, refus, nom de fichier, droits, **aucune trace d'audit**, CSV en colonnes fixes).
11. **Manuel.** Chaque règle visible de § *Manuel* y figure ; le manuel utilisateur français est mis à jour (PDF régénérés à la release, jamais dans la branche de story).
12. **Gates.** Backend : `cargo fmt`, `clippy -D warnings`, `scripts/test-fast.sh` ; frontend : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; `gate-ci.sh` ; E2E complet (seulement les échecs attendus de `docs/testing.md`) ; recette visuelle jointe à la revue.

## Tâches

- [ ] **T0. Étape 0, avant la première écriture.** (a) **Prérequis d'ordre** : la 100-1 part de `epic/100-socle-interface-suite` **après la fusion de la 98-7** (`origin/story/98-7-erreurs-qui-restent`, revue de code close le 2026-12-11) ; la 98-7 touche les **mêmes fichiers** que la 100-1 — `accounts/+page.svelte` (+21/−3 ; `toast.error` enveloppé, qui reste jusqu'à fermeture), `plan-comptable.tex`, les quatre `messages.ftl`, `i18n-keys.test.ts` (`sitesTotal`) — et change le comportement du toast de l'AC-1 : **la capture (5) du toast se prend après cette fusion**, et `sitesTotal` se recompte alors. (b) Relire `git diff --name-only origin/main...HEAD` et **toutes** les branches `origin/epic/*` et `origin/story/*` sur les fichiers de § *Fichiers touchés*. (c) **Marqueurs `% R…`** : relire les **fiches** (`_bmad-output/implementation-artifacts/` de chaque branche) **et** les manuels (`docs/manual/`), non les seuls manuels : au 2026-12-11, R1200–R1219 sont réservés à l'Epic 102 et R1220–R1243 aux fiches de l'Epic 101 (101-9 et sœurs). **La 100-1 prend à partir de R1244**, bloc nommé **R1244 à R1259**, à confirmer par cette relecture.
- [ ] **T1. Rendu pur du plan dans `kesh-report`** (AC 4, 5, 6, 7, 8, 9). Nouveau module `crates/kesh-report/src/plan_comptable.rs` (ou nom voisin, exporté par `lib.rs`).
  - [ ] T1.1 `LignePlan { niveau, numero, nom, type, archive, a_des_sous_comptes }` et `ordonner_plan(&[Account]) -> Vec<LignePlan>` : parcours en profondeur, frères dans l'ordre reçu, parents par `ArbreComptes::parent` (aucun second résolveur) ; documenté `///` ; tests purs (racines, enfant sous parent hors numéro, parent absent → racine, cycle, plan vide ; **pas de test « doublon de numéro »** : `uq_accounts_company_number UNIQUE (company_id, number)`, `20260411000001_accounts.sql:19`, l'interdit).
  - [ ] T1.2 `PlanPdfLabels` (titre, « Imprimé le », filtre ×2, colonnes, types ×4, mention archivé, message vide, « page ») construit **par le handler** depuis `kesh-i18n` (patron `ProjectExpensesPdfLabels`, `pdf.rs:2124`) ; `render_plan_comptable_pdf(lignes, ctx, labels, date, avec_archives)` dans `pdf.rs` (ou module voisin) : **en-tête propre au plan** (C8), retrait par niveau (`retrait_groupe_mm(niveau + 1)`), gras des groupes, troncature, message vide. **L'en-tête de colonnes répété à chaque page et le libellé de pied sont portés par le rendu du plan, sans toucher à `PdfBuilder`** (T1.3, variante simple).
  - [ ] T1.3 **Variante simple retenue : le plan n'altère pas le `PdfBuilder` partagé** (`PdfBuilder::new` a huit appelants, `pdf.rs:944, 1125, 1599, 1811, 2030, 2191, 2332, 2529`, dont trois — TVA et les deux rapports de projet — sans fichier de référence). *Pourquoi* : une modification du builder demanderait une non-régression de huit rapports, dont trois à créer d'abord, et le recyclage de validation que § *Splitting* redoute ; le plan n'a besoin que de deux choses que le builder ne donne pas — un en-tête de colonnes répété à chaque page, un mot « page » localisé — et le rendu du plan peut les poser lui-même. Le rendu du plan : (i) **écrit l'en-tête de colonnes lui-même à chaque `new_page`**, par un compteur de page tenu côté plan et une fonction `ecrire_en_tete_plan` appelée au début de chaque page (le builder n'expose pas de crochet, et `en_tete_devises` reste réservé aux colonnes de devise) ; (ii) **écrit son propre pied « page X / Y »** dans la langue du plan, après `finalize`-équivalent, ou, si `finalize` écrit toujours « page » en dur, **construit le plan par un chemin qui ne l'appelle pas** (le développement lit `PdfBuilder::finalize` et `draw_footers`, `pdf.rs:628-643`, et **choisit le plus petit de ces deux chemins**, dit au Change Log). Si, à la lecture, ni l'un ni l'autre n'est possible sans modifier `PdfBuilder`, le développement **s'arrête et le déclare** (signal de splitting au Project Lead) ; il n'élargit pas la story. **Non-régression** : le code de `PdfBuilder` n'est pas modifié (`git diff` du fichier ne touche pas l'impl de `PdfBuilder`) ; les fichiers de référence existants `crates/kesh-report/tests/fixtures/mono_devise/{chf,multi_sans_devise}/{bilan,resultat,balance,journal,grand_livre}.pdf.txt` (lus par `tests/rapports_mono_devise.rs`, pied « page 1 / 1 » compris) couvrent cinq des huit appelants et restent verts ; la TVA et les deux rapports de projet n'en ont pas, et n'en ont pas besoin puisqu'aucun code partagé ne change.
  - [ ] T1.4 `render_plan_comptable_csv` dans `csv.rs` : C7, BOM, `;`, CRLF, `txt()`.
- [ ] **T2. Service et route dans `kesh-api`** (AC 2, 3, 10). `services/plan_comptable.rs` : `exporter(acces, lecture, inclure_archives)` qui réutilise `lister` (même contrôle d'accès, même société existante, **mêmes comptes**) et lit l'identité de la société (`identite_societe`, `rapports.rs:1095`) ; exigence `EXIGENCE_EXPORTER` (Consultation, `portee_mcp: None`). Handler `export_plan_comptable` dans `routes/accounts.rs` (mince : `validate_format` → service → rendu → réponse) ; nom de fichier du plan (date de Zurich ; `util::slugify`, `slugify_max`, `build_content_disposition` réutilisés) ; `lib.rs` : route `GET /api/v1/accounts/export` dans `authenticated_routes`. **La date de Zurich est lue une seule fois** (`lecture.aujourd_hui()`, patron `rapports.rs:982-991`) et passée à l'en-tête « Imprimé le » et au nom du fichier. **DRY** : `validate_format`, `render_csv_to_vec` et `resolve_type_slug` de `routes/reports.rs` sont privés : les passer en `pub(crate)` plutôt que les recopier.
- [ ] **T3. i18n, quatre langues** (AC 1, 2, 9). `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` : `reports-filename-chart-of-accounts` ; `accounts-pdf-*` (titre, imprimé le, filtre ×2, colonnes ×3, marque archivé, message vide, page) ; `accounts-print-pdf-button`, `accounts-export-csv-button`, `accounts-print-include-archived` (« Inclure les comptes archivés dans l'impression »), `accounts-export-error` (clé neuve : `reports-export-error-generic` dit « le rapport »). **`sitesTotal`** de `frontend/src/lib/shared/i18n-keys.test.ts:1492` (`sitesTotal: 4317` sur la tête actuelle) se **recompte depuis la source après la fusion de la 98-7** ; son message d'erreur propre au plan nomme la story et le nombre de sites ajoutés. **`lint-i18n-ownership` ne lit que `src/lib/features`** (`scripts/lint-i18n-ownership.js`) : une clé employée dans `features/accounts/` doit y être possédée ; les clés `reports-export-*` ne sont admises que dans `routes/`. Mêmes clés dans les quatre langues ; terminologie des catalogues voisins (Kontenplan, piano dei conti, chart of accounts) ; le garde de cohérence des quatre langues et `lint-i18n-ownership` verts. **Les clés `account-type-*` (`:218-221`) sont réutilisées, non redéfinies.**
- [ ] **T4. Écran** (AC 1). `frontend/src/lib/features/accounts/accounts.api.ts` : `downloadAccountsExport(format, includeArchived)` (URL `accountsExportUrl`, réemploi de `apiClient.getBlob` et `triggerDownload`) ; `routes/(app)/accounts/+page.svelte` : la case, les deux boutons (sans `canModify()`), état « en cours » anti-double clic, toast d'échec ; `i18nMsg` avec repli français. Aucun style neuf hors composants existants (`Button`, case comme `account-show-archived-toggle`).
- [ ] **T5. Tests** (§ *Ce que les tests figent*).
- [ ] **T6. Mutations** (§ *Mutations à jouer*), hors de l'arbre de travail (copie du fichier, `docs/agents-orchestration.md` § 8.3), `touch` du fichier restauré.
- [ ] **T7. Manuel** (§ *Manuel*) et **guide de l'API** (`docs/api-external.md`, AC 10) : l'un et l'autre **dans le commit du code**, pas à part.
- [ ] **T8. Recette visuelle** (§ *Recette visuelle*), captures hors dépôt dans `kesh-gate-logs/`.
- [ ] **T9. Notes de version** (§ *Notes de version*) au Dev Agent Record ; **pas de `CHANGELOG.md`** (assemblé à l'intégration).
- [ ] **T10. Gates** (AC 12) : gate complet et E2E complet **au dernier commit de code** ; base remise à zéro avant le gate (`CLAUDE.md` § *Base de gate*).

## Ce que les tests figent

**Unitaires (`kesh-report`).**
- `ordonner_plan` : ordre d'arbre sur un plan PME réaliste synthétique (classes 1 à 9) ; un compte rangé sous un groupe hors de sa tranche de numéros ; parent hors de la liste → racine ; parent de lui-même, cycle → racine, sans boucle ni panique ; niveau et `a_des_sous_comptes` justes ; liste vide.
- **Parité avec l'écran** : une **fixture partagée** `crates/kesh-report/tests/fixtures/plan-parite.json` (lue par Vitest par chemin relatif depuis `frontend/`) porte **l'entrée** (une liste de comptes) **et la suite attendue `(numéro, niveau)` écrite à la main**, **sans cycle** (l'écart sur un cycle est assumé, *Angles morts* ; le cycle reste dans les tests Rust seuls) et avec un compte rangé sous un groupe hors de sa tranche de numéros, un parent absent, des frères non triés à l'entrée. **Chaque côté se compare à la suite écrite à la main**, jamais à la sortie de l'autre ni à une suite produite en exécutant l'un des deux (assertion vraie par construction, `CLAUDE.md` § *Inventorier les sites NON RÉSOLUS*). Aucun cycle de dépendance : la fixture n'est lue que par des tests.
- PDF, lu par `texte_pdf::lignes`/`poses` : titre, société, « Imprimé le », ligne du filtre ; une ligne par compte avec numéro, libellé et type ; **aucune ligne ne contient un chiffre décimal de solde** ; retrait croissant avec le niveau (abscisse de `poses`, racine et niveau 1 **distincts**) ; **les groupes sont en gras — test dans `pdf.rs` (aide `pdf_poses`), `texte_pdf` ne lisant pas la graisse** ; la mention « archivé » seulement sur un compte archivé et seulement quand le filtre les inclut ; **en-tête de colonnes présent à chaque page** sur un plan de 300 comptes ; message vide ; libellé tronqué par `…` ; pied « page X / Y » **dans la langue du PDF** (quatre langues) ; **titre des propriétés = titre réel de la langue** (sans prétendre exercer les accents : les quatre titres sont ASCII).
- **Non-régression des autres PDF** : `PdfBuilder` n'est pas modifié (T1.3) ; les fichiers de référence `tests/fixtures/mono_devise/*/*.pdf.txt` (cinq rapports × deux jeux) restent verts, `rapports_mono_devise.rs` inchangé.
- CSV : en-tête et colonnes exactes, BOM, `;`, CRLF ; `=2+3` neutralisé ; vide = en-tête seul ; archivé ⇒ `Etat = archive`, sinon `ouvert`.

**Intégration (`crates/kesh-api/tests/accounts_export_e2e.rs`, sur le patron de `reports_export_e2e.rs`).**
- PDF et CSV **sans archivés** : le compte archivé d'un plan synthétique **n'y est pas** ; **avec** (`includeArchived=true`) : il y est, marqué ; le même filtre au PDF et au CSV.
- **Droits** : Consultation, Comptable, Administrateur → 200 ; clé d'API en lecture → 200 ; sans jeton → 401 ; **société isolée** (un second plan d'une autre société n'y figure jamais).
- Refus : `format` absent, `PDF`, `xml` → 400 `VALIDATION_ERROR` (avant tout accès) ; `includeArchived=oui` → 400 texte brut.
- En-têtes : `Content-Type`, `Content-Disposition` (nom, `filename*` RFC 5987, **slug localisé** dans les quatre langues de la société), date du jour de Zurich.
- Langue : la société dont **`accounting_language`** est DE, IT, EN, FR → libellés du PDF dans cette langue (`texte_pdf::lignes`), **aucun mot français** hors fr ; une société dont `instance_language` diffère de `accounting_language` : le PDF suit `accounting_language`.
- **Aucune trace** : `audit_log` inchangé après l'export (le compte des lignes avant/après, `report.exported` absent).
- Non-régression : `GET /accounts` et la route `PUT /accounts/{id}` répondent comme avant (la route statique `export` ne capture pas `{id}`).

**Frontend (Vitest).** La case n'est jamais cochée au chargement, même si « Afficher les archivés » l'est ; les boutons existent pour un rôle Consultation ; l'URL demandée porte `format` et `includeArchived` justes ; un clic ne part qu'une fois ; l'échec affiche le toast ; le repli français de chaque `i18nMsg` neuf est l'octet de la clé fr-CH (test d'inventaire existant à étendre).

**E2E Playwright** (`frontend/tests/e2e/accounts-export.spec.ts`, sur le patron de `reports-export-pdf.spec.ts`, `waitForEvent('download')` puis `saveAs` + `fs.readFile`) : connecté en Comptable, sur la base `with-company`, **case décochée** → PDF télécharge (signature `%PDF-`, nom `kesh-plan-comptable-…`) ; **archiver un compte**, case décochée → le PDF n'en porte pas le numéro, case cochée → il le porte ; **CSV** idem ; **même parcours en Consultation** (boutons présents, téléchargement 200). Le contenu du PDF se lit par une extraction de texte du test (le PDF d'E2E est en profil release : compressé — ne **pas** s'appuyer sur `texte_pdf` ; contrôler la signature, le nom et le CSV, et laisser le texte au test d'intégration non compressé).

## Mutations à jouer

Sur copie hors de l'arbre, chacune doit être vue **rouge** avant restauration :
1. `list_by_company(…, true)` en dur (les archivés toujours inclus) → le test « sans archivés » rougit.
2. `inclure_archives` ignoré par le handler (toujours `false`) → le test « avec archivés » rougit.
3. Tri des frères par nom au lieu du numéro, ou plan à plat (`niveau = 0` partout) → la parité avec `buildAccountTree` et le test de retrait rougissent.
4. Parent absent traité en erreur ou omis au lieu de racine → le test « parent archivé » rougit.
5. Le libellé de pied « page » ne suit pas la langue (ou la langue lue est `instance_language`) → le test de pied en allemand rougit.
6. `txt()` retiré du nom au CSV → le test `=2+3` rougit.
7. Exigence `Role::Comptable` au lieu de `Consultation` → le test Consultation rougit.
8. Route montée dans `comptable_routes` → idem.
9. L'en-tête de colonnes non répété (hook `None`) → le test à 300 comptes rougit.
10. Une ligne d'audit écrite à l'export → le test « aucune trace » rougit.
11. Date en UTC au lieu du jour de Zurich (un test à une heure où les deux jours diffèrent) → le test de nom de fichier et d'en-tête rougit.

## Recette visuelle

Captures **thème clair**, base de démonstration (données inventées), jointes au Dev Agent Record et au prompt de la revue de code, rangées dans `kesh-gate-logs/` : (1) l'en-tête de l'écran du plan, rôle **Comptable** : case et deux boutons ; (2) le même, rôle **Consultation** (la case et les boutons y sont) ; (3) la case cochée ; (4) l'état « en cours » du bouton ; (5) le toast d'échec ; (6) **la première page du PDF** sans archivés (en-tête, retrait des classes et des groupes, gras) ; (7) **la page 2 ou 3** (en-tête de colonnes répété) ; (8) le PDF **avec archivés** (marque « archivé ») ; (9) le PDF d'une société en **allemand**, pied compris ; (10) le CSV ouvert dans un tableur (accents et BOM) ; (11) **un libellé tronqué par « … »** et (12) **le message « Aucun compte. »** (PDF de test). La capture (5), du toast, se prend **après la fusion de la 98-7**.

## Manuel

`docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` (le libellé affiché de la case de l'écran, « Afficher les comptes archivés », remplace « Afficher les archivés » aux sites `:12, :102, :247, :249`), sous-section **« Imprimer le plan comptable »** après `\subsection{Visualisation}` (`:6`), et `docs/api-external.md`. Numéros `% R…` : les marqueurs libres, **relus sur toutes les branches** à l'étape 0 (`git grep -E "%[ ]*R[0-9]+" origin/epic/… origin/story/…` ; les **fiches** des autres branches réservent R1200–R1219 (Epic 102) et R1220–R1243 (Epic 101) ; **la 100-1 prend R1244 à R1259**, T0). Les captures du manuel viennent de la recette visuelle (données inventées seulement). **Aucune mention « depuis la version X »** dans le corps du manuel ; l'historique va à l'annexe des versions.

| Règle visible | Où |
|---|---|
| Le plan s'imprime en PDF (« Imprimer (PDF) ») et s'exporte en CSV (« Exporter (CSV) ») depuis *Administration* → *Plan comptable* | sous-section neuve |
| **Tous les rôles**, Consultation compris, peuvent l'imprimer ; l'impression ne modifie rien | idem |
| Par défaut, **les comptes archivés n'y sont pas** ; la case « Inclure les comptes archivés dans l'impression » (décochée à chaque ouverture de la page, **distincte** de « Afficher les comptes archivés » de l'écran) les ajoute, marqués « archivé » | idem |
| Le PDF reprend **l'ordre et les groupes de l'écran** (un compte sous son vrai parent, les sous-comptes en retrait, les comptes qui ont des sous-comptes en gras) ; *cas rare, une phrase* : un compte actif dont le parent est archivé et exclu figure au premier niveau (l'application empêche cette situation ; elle ne vient que de données anciennes) | idem |
| Le PDF porte la société, la date d'impression, la mention de ce qu'il contient, et, par compte, **numéro, libellé, type**, **sans soldes** (la balance les donne), sans rôle, sans devise | idem |
| **Langue** : celle de la comptabilité de la société (*Société* → langue des libellés comptables), pour **tous** les libellés du PDF ; ce n'est ni la langue de l'écran, ni celle des factures ; **les autres PDF restent en français** (dire la différence, une phrase) ; les en-têtes du CSV sont toujours en français | idem |
| Le CSV : colonnes `Niveau`, `NumeroCompte`, `NomCompte`, `Type`, `Etat` ; `;`, UTF-8 avec BOM ; même filtre que le PDF | idem |
| Le nom du fichier : `kesh-plan-comptable-<société>-<date>` ; la date est celle du jour (Zurich) | idem |
| **Aucune trace au journal d'audit** de l'impression : la phrase générale de `:22` (« …les exports… ») **nomme l'exception** (l'export et l'impression du plan comptable ne sont pas tracés), en plus de la liste de ce qui n'est pas tracé (`:25`, R002) | `tracabilite-journal-d-audit.tex` |
| Un libellé trop long est abrégé par « … » au PDF ; le CSV le porte en entier | sous-section neuve |
| **Le plan imprimé ne dit pas les rôles particuliers** (compte miroir, non imputable, devise) : ils se lisent à l'écran | idem |
| Les comptes de clôture 9000, 9100, 9200 s'impriment avec leur type enregistré, **« Charge »** (#426) | renvoi à `\subsection{Les comptes de clôture 9000, 9100 et 9200}` (`:279`) |

Chaque passe de validation et de revue vérifie **chaque ligne** de ce tableau au manuel, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), non seulement l'absence de contradiction.

## Recoupements

- **#1426** (PDF des rapports français seulement, P4, « Plus tard ») : la story ne la traite pas ; le PDF du plan est **le premier PDF localisé** et crée un précédent (le pied « page » localisable sera réutilisable par #1426). À dire dans la PR et à la rétrospective.
- **#426** (comptes de clôture typés `Expense`, P3) : le type imprimé d'un compte 9000 est « Charge » ; dit au manuel (§ *Manuel*), non corrigé ici.
- **Epic 98 / 100** : **98-7** (`origin/story/98-7-erreurs-qui-restent`) touche `accounts/+page.svelte`, `plan-comptable.tex`, les quatre `messages.ftl`, `i18n-keys.test.ts` et la politique des toasts d'erreur : la 100-1 **part après sa fusion** (T0). **98-3** a livré `PageHeader` ; la 100-1 **ne change pas l'en-tête de page** (AC-1) et ne touche donc pas la garde `gabarit-inventory.test.ts`. Le tableau commun (98-4) ne concerne pas cet écran.
- **Epics réservés à un contributeur** : `accounts/+page.svelte` est touché par les epics du plan comptable (46-5b groupes, 47-2 miroir). L'étape 0 relit `origin/epic/*` pour ce fichier avant la première écriture.
- **Aucune recoupe** des modules de la TVA (Epics 81-88), de la facturation ni des paiements.

## Angles morts assumés

- **Cycle de parents** (possible par SQL seulement) : l'écran range le compte pris dans le cycle à la fin, au niveau 0 ; `ArbreComptes` le fait racine **à sa place d'ordre de numéro**. L'ordre d'impression peut différer de l'écran dans ce seul cas. Cas rare qui ne fausse ni comptes ni données : écrit ici, non codé (décision de Guy du 2026-12-04).
- **Plan de plus de ~1000 comptes** : pas de pagination, le PDF s'étend sur autant de pages que nécessaire ; la mémoire est celle d'un rapport.
- **Collation** : l'ordre « par numéro » est celui de la base (`ORDER BY number`), comme l'écran.
- **Multi-devises** : la devise d'un compte n'est pas imprimée (reco. R1) ; elle est à l'écran.

## Splitting

**Modules touchés (code de production)** : (1) `kesh-report`, (2) `kesh-api`, (3) `kesh-i18n` (catalogues), (4) frontend `features/accounts` et la page `accounts`. **Quatre, sous la borne de cinq** : pas de découpage préventif. `kesh-db` n'est pas touché (`list_by_company` existe) ; la documentation et les tests ne comptent pas comme modules. Le risque que la modification du `PdfBuilder` recycle la validation est **écarté d'emblée** : la variante simple (en-tête de colonnes et pied propres au plan, builder intact) est celle de T1.3.

## Notes de version

*(à reprendre par l'orchestrateur dans `CHANGELOG.md` à l'intégration)*

- **Ajouté — Plan comptable imprimable** : *Administration* → *Plan comptable* offre **Imprimer (PDF)** et **Exporter (CSV)**, avec une case **Inclure les comptes archivés** (décochée par défaut). Le PDF reprend l'ordre et les groupes de l'écran, sans soldes, dans la langue de la comptabilité de la société ; il est ouvert à tous les rôles, Consultation compris. API : `GET /api/v1/accounts/export?format=pdf|csv&includeArchived=…` (ajout, sans rupture). Aucune migration.

## Fichiers touchés (à confirmer à l'étape 0)

`crates/kesh-report/src/plan_comptable.rs` (neuf), `lib.rs`, `pdf.rs`, `csv.rs` ; `crates/kesh-api/src/lib.rs`, `routes/accounts.rs`, `routes/reports.rs` (visibilité de trois helpers), `services/plan_comptable.rs`, `tests/accounts_export_e2e.rs` (neuf) ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/lib/features/accounts/accounts.api.ts`, `frontend/src/routes/(app)/accounts/+page.svelte`, tests Vitest et `frontend/tests/e2e/accounts-export.spec.ts` (neuf) ; `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` (+ `tracabilite-journal-d-audit.tex`), `docs/api-external.md`. **Ni `CHANGELOG.md`, ni PDF des manuels, ni migration.**

## Issues P3/P4 proposées, non retenues

Aucune issue P3 ou P4 **sans risque** des mêmes modules n'a été trouvée à la lecture (`gh issue list`, mots « plan comptable ») : #1686 (renumérotation), #1434, #1435, #1944, #1706 changent une règle du plan ; #1688 et #1650 sont des fonctions nouvelles. **#426** (P3, comptes de clôture typés `Expense`) recoupe l'impression (§ *Recoupements*) mais change une règle comptable : hors périmètre. Pas d'ajout proposé.

## Questions au Project Lead (Guy)

**Q1 à Q4 : closes le 2026-12-11** (§ *Décisions*, « De Guy (2026-12-11, réponses… ») ; plus de question ouverte.

## Dev Agent Record

### Agent Model Used

*(à remplir par le développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-11 — Fiche rédigée (Sonnet 5.5) d'après #2056 et la décision de Guy du 2026-12-11. Prémisse de l'issue corrigée au code : les PDF des rapports sont **français seulement** (#1426), l'état « désactivé » s'appelle « archivé » dans l'application : deux questions (Q1, Q2) à Guy, recommandations écrites. Quatre modules, sans découpage. Validation (`bmad-create-story validate`) à lancer, première passe complète (Sonnet ou Opus, jamais Haiku).
- 2026-12-11 — **Validation P1 (Opus, contexte frais, lecture seule) : 0 CRITICAL, 1 HIGH, 4 MEDIUM, 11 LOW**, remédiée par l'orchestration (Sonnet 5.5) après relecture au code de chaque prémisse. **Décisions de Guy Q1 à Q4** écrites à § *Décisions* et questions closes : « archivé » partout ; langue = `accounting_language` (H1 : les trois langues du code, `KESH_LANG`, `accounting_language`, `instance_language`, sont écrites, avec la raison du choix et celle pour laquelle l'interdit de `audit_log.rs:15-17` ne s'applique pas) ; aucune trace d'audit, exception écrite au manuel d'audit (L10) ; case d'impression indépendante, libellé distinct « Inclure les comptes archivés dans l'impression » à côté des boutons. **M1** : marqueurs à partir de R1244 (R1200–R1219 : Epic 102 ; R1220–R1243 : Epic 101), étape 0 étendue aux fiches. **M2** : fixture de parité à suite attendue écrite à la main, sans cycle. **M3** : variante simple retenue, **`PdfBuilder` intact** (en-tête de colonnes et pied propres au plan), parce qu'elle supprime tout risque pour huit rapports dont trois sans fichier de référence ; les cinq fichiers de référence existants nommés. **M4** : prérequis d'ordre sur la 98-7 (T0) et fichiers communs ; `PageHeader` non adopté dans cette story. **LOW** : L1 (`retrait_groupe_mm(niveau + 1)`), L2 (gras testé dans `pdf.rs`), L3 (titres ASCII, pas de test d'accents), L4 (test doublon retiré), L5 (cas rare au manuel), L6 (libellé exact de la case), L7 (`Etat = ouvert|archive`), L8 (citation `csv.rs`), L9 (`sitesTotal`, ownership, clé d'erreur neuve), L11 (date de Zurich lue une fois, captures et mutation 11). Statut `ready-for-dev` ; **P2 de validation à lancer** (Sonnet, contexte frais : une passe au-dessus de LOW appelle une passe de plus).
