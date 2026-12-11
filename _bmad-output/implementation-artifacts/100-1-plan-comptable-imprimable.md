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
- **Étape 0 du développement** : relire `git diff --name-only origin/main...HEAD` et les branches `origin/epic/*` et `origin/story/*` sur les fichiers de § *Fichiers touchés* (la page `accounts/+page.svelte`, `pdf.rs`, `csv.rs`, les quatre `messages.ftl`, `plan-comptable.tex` sont des fichiers que d'autres epics touchent) ; recompter les numéros `% R…` libres (§ *Manuel*).

## Ce qui se lit au code

Chemins relatifs à la racine du dépôt.

### 1. Ce que montre l'écran (la référence de l'ordre et des groupes)

- `frontend/src/routes/(app)/accounts/+page.svelte:197` : `treeAccounts = buildAccountTree(accounts)`. L'écran ne trie rien lui-même : il met la liste de l'API **en ordre d'arbre**.
- `frontend/src/lib/features/accounts/account-options.ts:212-240` (`buildAccountTree`) : parcours en profondeur depuis les racines, chaque compte suivi de ses sous-comptes, **les frères dans l'ordre reçu (celui de l'API, par numéro)**. Une **racine** est un compte sans parent, **ou dont le parent n'est pas dans la liste** (c'est ce qui arrive à un compte actif sous un parent archivé quand les archivés sont masqués). Un compte rangé sous un groupe dont le numéro ne l'encadre pas s'affiche sous son vrai parent. Un cycle (aucun chemin d'écriture n'en produit) : ajouté à la fin, niveau 0.
- `+page.svelte:650-662` : une ligne par compte, **retrait de `16 + level × 24` px**, numéro (monospace) puis nom, puis pastille du type (`typeLabel`, `:663`), puis, selon le cas, devise (`:671`, multi-devises seulement), rôle (`:683`), « Non postable » (`:693`), « (Archivé) » (`:701`, `account-archived-label`). Une ligne archivée est à 50 % d'opacité (`:652`).
- Il n'y a **pas de ligne de classe ou de groupe distincte** : les « classes » et « groupes » sont des **comptes** (`parent_id`), non imputables (`postable = false`) en général ; ce sont eux que l'arbre indente. Le PDF les rend donc comme l'écran : un compte, un niveau.
- La case de l'écran s'appelle **« Afficher les archivés »** (`:626-627`, `account-show-archived-toggle` ; clé `accounts-show-archived`, fr-CH « Afficher les comptes archivés », `crates/kesh-i18n/locales/fr-CH/messages.ftl:251`). Le mot **« désactivé » n'apparaît nulle part** dans l'application : l'état s'appelle **archivé** (`account-archived-label` = « Archivé », `messages.ftl:222` ; route `PUT /accounts/{id}/archive`, `crates/kesh-api/src/lib.rs:654` ; colonne `active`, `crates/kesh-db/src/entities/account.rs:229`). Voir la question Q1.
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
- **Le PDF des rapports est français seulement** : `load_pdf_context` (`crates/kesh-api/src/routes/reports.rs:1118-1137`) construit toujours `PdfContext::fr_ch_default` ; seule `locale` (BCP-47, de `companies.accounting_language`) est posée, « informatif ». **#1426** (P4, milestone « Plus tard », ouverte) : les clés `reports-pdf-*` (`messages.ftl:2495-2499`) sont posées dans les quatre langues et **non lues**, par décision de Beat du 2026-11-18 (« pas de mot allemand isolé dans un PDF français »). L'issue #2056 dit « langue de l'utilisateur, comme les autres rapports » : **la prémisse est fausse** (les autres rapports ne suivent aucune langue) ; voir Q2.
- **Il n'y a pas de langue par utilisateur** : `crates/kesh-db/src/entities/user.rs` ne porte aucun champ de langue ; la langue des PDF est `accounting_language` de la société (`services/rapports.rs:1101`, `util.rs:186` `map_language_to_bcp47`).
- Test de lecture d'un PDF : `kesh-report/src/texte_pdf.rs` (`lignes`, `poses`) lit un PDF **non compressé** (profil de test seulement) ; abscisse conservée par `poses` (le retrait se lit).

### 4. Le CSV des rapports

- `crates/kesh-report/src/csv.rs` : BOM UTF-8 (`:36`, `write_bom` `:131`), séparateur `;`, fin de ligne CRLF (`make_writer` `:47-51`), **toute cellule de texte passe par `txt()`** (`:42`, `csv_sanitize` : neutralise les formules), montants jamais passés par `txt`. En-têtes **français fixes**, quelle que soit la langue (`render_aged_receivables_csv` `:921`, `NumeroCompte`…), constantes de ligne en français minuscule (`type_ligne` `:232` : `groupe`, `compte`…). Un rapport vide écrit l'en-tête seul (`:937-940`).

### 5. La route d'un export de rapport (le patron à suivre)

- `routes/reports.rs:922-980` `export_trial_balance` : `validate_format` (`:273`, `pdf|csv` en minuscules strictes, sinon `400 VALIDATION_ERROR`) → `ContexteAcces::depuis_api` → `acces.exiger(…)` → rendu → `build_export_response_with_locale` (`:1180`) : `Content-Type`, `Content-Disposition` RFC 5987 (`util::build_content_disposition`), nom `kesh-{slug du type}-{société}-{période}.{ext}` (`build_filename` `:1204`) ; slug de type localisé par `reports-filename-{type}` (`resolve_type_slug` `:1145`, quatre langues, `messages.ftl:2487-2494`).
- Les rapports passent par `Rapport<T, U>` (`services/rapports.rs:470`) qui **écrit une trace d'audit à l'export** (`report.exported`, `tracer` `:586`). Le plan comptable n'en écrit aucune à la lecture (`plan_comptable.rs:1-2`) : voir Q3.
- Le nom de fichier des rapports porte une **période** ; le plan n'en a pas : son nom portera la **date d'impression** (date de Zurich, `lecture.aujourd_hui()`, comme la balance âgée `services/rapports.rs:985-991`).
- Côté frontend : `downloadReport` (`frontend/src/lib/features/reports/reports.api.ts:466-478`) = `apiClient.getBlob(url)` + `triggerDownload(blob, filename)` (`$lib/shared/utils/download.ts`, qui sait aussi lire `Content-Disposition`). À réutiliser, non à recopier.

### 6. L'arbre côté Rust

`kesh-report/src/groupes.rs:144-` `ArbreComptes` (`depuis`, `parent`, `noeud`) résout `parent_id` avec les mêmes garde-fous que l'écran (parent inconnu ou cycle : le compte devient racine) ; il ne donne pas l'**ordre de parcours**. Le rendu du plan écrit donc le parcours en profondeur (frères dans l'ordre reçu, par numéro) et **réutilise `ArbreComptes::parent`** pour résoudre les parents, sans second résolveur. Écart assumé avec l'écran sur un cycle (AC-4, *Angles morts*).

## Décisions

### De Guy (2026-12-11, issue #2056)

D1. Un bouton **« Imprimer (PDF) »** sur l'écran du plan comptable. D2. Une case **« Inclure les comptes désactivés »**, décochée par défaut ; cochée, ces comptes figurent, **marqués**. D3. En-tête (société, date d'impression) ; comptes dans l'ordre et les groupes de l'écran, numéro, libellé, type ; **sans soldes**. D4. Même moteur PDF que le bilan et la balance. D5. Tous les rôles, Consultation compris. D6. Règles visibles écrites au manuel utilisateur. Sans migration ; une route ajoutée.

### Recommandations de l'issue, révisables par Guy (reco.)

R1. **Colonnes sobres, sans les rôles particuliers** (ni rôle, ni « non postable », ni devise, ni compte miroir). R2. **Un export CSV avec le même filtre, dans la même story.**

### Choix de l'orchestration (à juger comme tels)

C1. **Vocabulaire : « archivé »**, celui de l'écran, du manuel et de la route d'archivage ; la case se lit « Inclure les comptes archivés » et la marque « archivé ». Seuls les textes de l'issue disent « désactivé ». Réversible : un changement de mot ne touche que les clés `.ftl` et le manuel. **Question Q1.**
C2. **Route `GET /api/v1/accounts/export?format=pdf|csv&includeArchived=true|false`** (même voisinage que `POST /accounts/groups`), montée dans `authenticated_routes` **à côté de `GET /accounts`** (`lib.rs:1284`) : même rôle (Consultation), mêmes clés d'API (lecture). Plutôt que `/reports/…`, dont tout export exige un exercice (`fiscalYearId`) que le plan n'a pas.
C3. **Langue du PDF : celle de la comptabilité de la société** (`accounting_language`), **tous les libellés du PDF dans cette langue**, pied de page compris, tirés de nouvelles clés `accounts-pdf-*` des quatre catalogues. Les autres PDF restent français (#1426 hors périmètre). **Question Q2.**
C4. **Aucune trace d'audit** (comme `GET /accounts`, `plan_comptable.rs:1-2` ; le plan ne porte ni montant ni donnée de tiers). **Question Q3.**
C5. **La case d'impression est indépendante de « Afficher les archivés » de l'écran** : décochée au chargement de la page quelle que soit la case de l'écran, jamais synchronisée (la décision D2 dit « décochée par défaut »). **Question Q4.**
C6. **Les lignes qui ont des sous-comptes s'impriment en gras** (les classes et groupes se lisent d'un coup d'œil, sans colonne de plus) ; pas de ligne de groupe inventée.
C7. **CSV (reco. R2)** : colonnes `Niveau;NumeroCompte;NomCompte;Type;Etat`, **en-têtes français fixes** comme les autres CSV (`csv.rs`), `Type` = `actif | passif | produit | charge`, `Etat` = `actif | archive`, `Niveau` = profondeur (0 = racine), dans l'ordre d'arbre ; texte par `txt()`, BOM, `;`, CRLF.
C8. **Mention du filtre en en-tête**, sur une ligne : « Comptes actifs seulement » / « Comptes actifs et archivés » (clés `accounts-pdf-filter-*`), de façon que la feuille imprimée dise ce qu'elle contient.

## Critères d'acceptation

1. **Boutons et case (écran `/accounts`).** Trois contrôles, visibles pour **tous les rôles** (Consultation compris), sans condition `canModify()` : une case **« Inclure les comptes archivés »** (décochée à chaque chargement, `data-testid="account-print-include-archived"`), un bouton **« Imprimer (PDF) »** (`account-print-pdf-button`) et un bouton **« Exporter (CSV) »** (`account-export-csv-button`). Un clic télécharge le fichier (nom lu de `Content-Disposition`) ; pendant la demande le bouton est désactivé et ne part qu'une fois ; un échec affiche un toast, sans autre effet. Les états de chargement et d'échec sont ceux de l'export des rapports (`reports-export-loading`, `reports-export-error-generic`) ou de clés neuves du même ton. *(La place exacte dans l'en-tête de page est à trancher à la recette visuelle : l'en-tête porte déjà la case « Afficher les archivés » et, pour un comptable, deux boutons.)*
2. **Route.** `GET /api/v1/accounts/export` : `format=pdf|csv` (minuscules strictes, absent ou autre : `400 VALIDATION_ERROR`, **contrôlé avant tout accès**, comme `validate_format`) ; `includeArchived` facultatif, `false` par défaut (mal formé : le `400` en texte brut de l'extracteur d'axum, comme `GET /accounts`). Réponse binaire : `application/pdf` ou `text/csv; charset=utf-8`, `Content-Disposition: attachment` avec `filename*` RFC 5987. **Nom** : `kesh-{slug}-{société}-{AAAA-MM-JJ}.{pdf|csv}`, `slug` = valeur localisée de la clé `reports-filename-chart-of-accounts` (fr `plan-comptable`, de `kontenplan`, it `piano-dei-conti`, en `chart-of-accounts`), date = jour de Zurich.
3. **Droits.** Exigence **Consultation** (`Exigence { role_api: Consultation, portee_mcp: None }` : jamais servi au MCP, comme `EXPORT_SANS_MCP`, `services/rapports.rs:151`), donc Consultation, Comptable, Administrateur et clé d'API en **lecture**, **sans condition de plus** ; pas d'autre route, pas de refus propre aux clés. Multi-sociétés strict : la société est celle du jeton (aucun paramètre `companyId`). **Aucune trace d'audit** (C4).
4. **Ordre et groupes = écran.** Les comptes sortent en **ordre d'arbre** : parcours en profondeur depuis les racines, chaque compte suivi de ses sous-comptes, **frères par numéro**, parent résolu par `ArbreComptes::parent` ; un compte dont le parent n'est pas dans la liste (parent archivé quand les archivés sont exclus) est une **racine**, exactement comme `buildAccountTree`. Le **niveau** (profondeur) se lit au **retrait** du numéro (4 mm par niveau, plafonné à 5 niveaux comme `retrait_groupe_mm`) ; un compte qui a des sous-comptes dans la liste imprimée est en **gras** (C6). Un test de parité compare la suite de numéros du PDF à celle de `buildAccountTree` sur le même plan, y compris un compte rangé sous un groupe dont le numéro ne l'encadre pas.
5. **Comptes archivés.** Par défaut, **exclus** (`list_by_company(…, false)`). Cochée, ils sont **inclus à leur place d'arbre** et marqués « archivé » après le libellé (PDF) / `Etat = archive` (CSV). Un compte archivé dont le parent est actif reste sous lui ; un compte actif sous un parent archivé, archivés exclus, remonte en racine (AC-4). Le total « N comptes » n'est pas imprimé (non demandé) ; la ligne du filtre (C8) dit le contenu.
6. **Contenu du PDF.** En-tête : **nom de la société** (gras), **titre** « Plan comptable » (gras), **« Imprimé le JJ.MM.AAAA »** (`format_swiss_date`, date de Zurich), **la ligne du filtre** (C8) ; puis, par compte : **numéro**, **libellé**, **type** (Actif / Passif / Charge / Produit, `account-type-*` de la langue du PDF). **Sans solde, sans montant, sans rôle, sans « non postable », sans devise, sans compte miroir (reco. R1).** **L'en-tête de colonnes se répète en tête de chaque page** (extension de `PdfBuilder` sur le modèle de `en_tete_devises`, sans effet sur les autres rapports). Un libellé trop long est tronqué par `…` sans chevaucher la colonne du type. Un plan **sans compte** (filtre vide) écrit les en-têtes puis un message « Aucun compte. » (clé `accounts-pdf-empty`), sans erreur ; le PDF est valide et le titre de ses propriétés se relit juste (accents : `set_pdf_title`, `pdf.rs:712`).
7. **CSV (reco. R2).** Colonnes et valeurs de C7, **même filtre** que le PDF (même fonction de liste, même ordre) ; en-tête seul si le plan est vide ; un nom de compte qui commence par `=`, `+`, `-`, `@` sort neutralisé (`txt`) ; BOM, `;`, CRLF.
8. **Pas de solde, pas de période.** Ni `fiscalYearId`, ni montant dans le PDF, le CSV, la requête ou la réponse : la balance les donne.
9. **Langue.** Tous les libellés du PDF — titre, « Imprimé le », ligne du filtre, en-têtes de colonnes, types, mention « archivé », message vide **et le mot « page » du pied** — viennent du catalogue de la langue de la société (quatre langues : fr-CH, de-CH, it-CH, en-CH), jamais d'un mélange. Une langue inconnue retombe sur fr-CH (`map_language_to_bcp47`). Le **pied** s'obtient par un champ du `PdfBuilder` (« page » par défaut : les autres rapports ne changent pas d'un octet) que le rendu du plan renseigne. Les en-têtes du CSV restent français fixes.
10. **API, sans rupture.** `GET /accounts`, ses réponses et tous les autres exports **ne changent pas** ; la route est un ajout (`c`). `docs/api-external.md` : ligne du tableau de la § 7 (plan comptable : `GET /accounts/export`), un paragraphe du contrat (paramètres, refus, nom de fichier, droits, **aucune trace d'audit**, CSV en colonnes fixes).
11. **Manuel.** Chaque règle visible de § *Manuel* y figure ; le manuel utilisateur français est mis à jour (PDF régénérés à la release, jamais dans la branche de story).
12. **Gates.** Backend : `cargo fmt`, `clippy -D warnings`, `scripts/test-fast.sh` ; frontend : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; `gate-ci.sh` ; E2E complet (seulement les échecs attendus de `docs/testing.md`) ; recette visuelle jointe à la revue.

## Tâches

- [ ] **T1. Rendu pur du plan dans `kesh-report`** (AC 4, 5, 6, 7, 8, 9). Nouveau module `crates/kesh-report/src/plan_comptable.rs` (ou nom voisin, exporté par `lib.rs`).
  - [ ] T1.1 `LignePlan { niveau, numero, nom, type, archive, a_des_sous_comptes }` et `ordonner_plan(&[Account]) -> Vec<LignePlan>` : parcours en profondeur, frères dans l'ordre reçu, parents par `ArbreComptes::parent` (aucun second résolveur) ; documenté `///` ; tests purs (racines, enfant sous parent hors numéro, parent absent → racine, cycle, doublon de numéro, plan vide).
  - [ ] T1.2 `PlanPdfLabels` (titre, « Imprimé le », filtre ×2, colonnes, types ×4, mention archivé, message vide, « page ») construit **par le handler** depuis `kesh-i18n` (patron `ProjectExpensesPdfLabels`, `pdf.rs:2124`) ; `render_plan_comptable_pdf(lignes, ctx, labels, date, avec_archives)` dans `pdf.rs` (ou module voisin) : en-tête propre (C8), retrait par niveau, gras des groupes, troncature, **en-tête de colonnes répété à chaque page**, message vide.
  - [ ] T1.3 `PdfBuilder` : champ du **libellé de pied** (« page » par défaut) lu par `draw_footers`, et **hook d'en-tête de colonnes par page** généralisant `en_tete_devises` (sans le casser : `None` = comportement actuel). Aucun octet de PDF des autres rapports ne change (test de non-régression : une balance, un bilan, un grand livre rendus avant/après sont égaux ligne à ligne par `texte_pdf::lignes`).
  - [ ] T1.4 `render_plan_comptable_csv` dans `csv.rs` : C7, BOM, `;`, CRLF, `txt()`.
- [ ] **T2. Service et route dans `kesh-api`** (AC 2, 3, 10). `services/plan_comptable.rs` : `exporter(acces, lecture, inclure_archives)` qui réutilise `lister` (même contrôle d'accès, même société existante, **mêmes comptes**) et lit l'identité de la société (`identite_societe`, `rapports.rs:1095`) ; exigence `EXIGENCE_EXPORTER` (Consultation, `portee_mcp: None`). Handler `export_plan_comptable` dans `routes/accounts.rs` (mince : `validate_format` → service → rendu → réponse) ; nom de fichier du plan (date de Zurich ; `util::slugify`, `slugify_max`, `build_content_disposition` réutilisés) ; `lib.rs` : route `GET /api/v1/accounts/export` dans `authenticated_routes`. **DRY** : `validate_format`, `render_csv_to_vec` et `resolve_type_slug` de `routes/reports.rs` sont privés : les passer en `pub(crate)` plutôt que les recopier.
- [ ] **T3. i18n, quatre langues** (AC 1, 2, 9). `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` : `reports-filename-chart-of-accounts` ; `accounts-pdf-*` (titre, imprimé le, filtre ×2, colonnes ×3, marque archivé, message vide, page) ; `accounts-print-pdf-button`, `accounts-export-csv-button`, `accounts-print-include-archived`, `accounts-export-error` (ou réemploi de `reports-export-error-generic` si le texte convient). Mêmes clés dans les quatre langues ; terminologie des catalogues voisins (Kontenplan, piano dei conti, chart of accounts) ; le garde de cohérence des quatre langues et `lint-i18n-ownership` verts. **Les clés `account-type-*` (`:218-221`) sont réutilisées, non redéfinies.**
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
- **Parité avec l'écran** : un jeu de comptes (fixture JSON partagée) lu par `ordonner_plan` (Rust) et par `buildAccountTree` (Vitest) donne **la même suite de numéros et de niveaux** (fixture hors des deux côtés de l'extracteur : écrite à la main, non rendue par l'un d'eux — « les deux côtés d'une assertion ne sortent pas du même extracteur », `CLAUDE.md` § *Les cas rares…*/§ *Inventorier*).
- PDF, lu par `texte_pdf::lignes`/`poses` : titre, société, « Imprimé le », ligne du filtre ; une ligne par compte avec numéro, libellé et type ; **aucune ligne ne contient un chiffre décimal de solde** ; retrait croissant avec le niveau (abscisse de `poses`) ; les groupes sont en gras ; la mention « archivé » seulement sur un compte archivé et seulement quand le filtre les inclut ; **en-tête de colonnes présent à chaque page** sur un plan de 300 comptes ; message vide ; libellé tronqué par `…` ; pied « page X / Y » **dans la langue du PDF** (quatre langues) ; **titre des propriétés lu juste** avec accents (de/it).
- **Non-régression des autres PDF** : balance, bilan, grand livre, journal, TVA, rapports analytiques rendus avec le builder modifié, lignes de texte et abscisses identiques à celles d'avant (jeux déjà présents dans `pdf.rs`/`kesh-report/tests`).
- CSV : en-tête et colonnes exactes, BOM, `;`, CRLF ; `=2+3` neutralisé ; vide = en-tête seul ; archivé ⇒ `Etat = archive`.

**Intégration (`crates/kesh-api/tests/accounts_export_e2e.rs`, sur le patron de `reports_export_e2e.rs`).**
- PDF et CSV **sans archivés** : le compte archivé d'un plan synthétique **n'y est pas** ; **avec** (`includeArchived=true`) : il y est, marqué ; le même filtre au PDF et au CSV.
- **Droits** : Consultation, Comptable, Administrateur → 200 ; clé d'API en lecture → 200 ; sans jeton → 401 ; **société isolée** (un second plan d'une autre société n'y figure jamais).
- Refus : `format` absent, `PDF`, `xml` → 400 `VALIDATION_ERROR` (avant tout accès) ; `includeArchived=oui` → 400 texte brut.
- En-têtes : `Content-Type`, `Content-Disposition` (nom, `filename*` RFC 5987, **slug localisé** dans les quatre langues de la société), date du jour de Zurich.
- Langue : la société en DE, IT, EN, FR → libellés du PDF dans cette langue (`texte_pdf::lignes`), **aucun mot français** hors fr.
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
5. Le libellé de pied « page » ne suit pas la langue → le test de pied en allemand rougit.
6. `txt()` retiré du nom au CSV → le test `=2+3` rougit.
7. Exigence `Role::Comptable` au lieu de `Consultation` → le test Consultation rougit.
8. Route montée dans `comptable_routes` → idem.
9. L'en-tête de colonnes non répété (hook `None`) → le test à 300 comptes rougit.
10. Une ligne d'audit écrite à l'export → le test « aucune trace » rougit.

## Recette visuelle

Captures **thème clair**, base de démonstration (données inventées), jointes au Dev Agent Record et au prompt de la revue de code, rangées dans `kesh-gate-logs/` : (1) l'en-tête de l'écran du plan, rôle **Comptable** : case et deux boutons ; (2) le même, rôle **Consultation** (la case et les boutons y sont) ; (3) la case cochée ; (4) l'état « en cours » du bouton ; (5) le toast d'échec ; (6) **la première page du PDF** sans archivés (en-tête, retrait des classes et des groupes, gras) ; (7) **la page 2 ou 3** (en-tête de colonnes répété) ; (8) le PDF **avec archivés** (marque « archivé ») ; (9) le PDF d'une société en **allemand**, pied compris ; (10) le CSV ouvert dans un tableur (accents et BOM).

## Manuel

`docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, sous-section **« Imprimer le plan comptable »** après `\subsection{Visualisation}` (`:6`), et `docs/api-external.md`. Numéros `% R…` : les marqueurs libres, **relus sur toutes les branches** à l'étape 0 (`git grep -E "%[ ]*R[0-9]+" origin/epic/… origin/story/…` ; au 2026-12-11, le plus haut relevé est **R1218**, et `plan-comptable.tex` n'en porte encore aucun : prendre le premier numéro libre au-delà). Les captures du manuel viennent de la recette visuelle (données inventées seulement). **Aucune mention « depuis la version X »** dans le corps du manuel ; l'historique va à l'annexe des versions.

| Règle visible | Où |
|---|---|
| Le plan s'imprime en PDF (« Imprimer (PDF) ») et s'exporte en CSV (« Exporter (CSV) ») depuis *Administration* → *Plan comptable* | sous-section neuve |
| **Tous les rôles**, Consultation compris, peuvent l'imprimer ; l'impression ne modifie rien | idem |
| Par défaut, **les comptes archivés n'y sont pas** ; la case « Inclure les comptes archivés » (décochée à chaque ouverture de la page, **distincte** de « Afficher les archivés ») les ajoute, marqués « archivé » | idem |
| Le PDF reprend **l'ordre et les groupes de l'écran** (un compte sous son vrai parent, les sous-comptes en retrait, les comptes qui ont des sous-comptes en gras) ; **un compte actif dont le parent est archivé et exclu figure au premier niveau** | idem |
| Le PDF porte la société, la date d'impression, la mention de ce qu'il contient, et, par compte, **numéro, libellé, type**, **sans soldes** (la balance les donne), sans rôle, sans devise | idem |
| **Langue** : celle de la comptabilité de la société, pour **tous** les libellés du PDF ; **les autres PDF restent en français** (dire la différence, une phrase) ; les en-têtes du CSV sont toujours en français | idem |
| Le CSV : colonnes `Niveau`, `NumeroCompte`, `NomCompte`, `Type`, `Etat` ; `;`, UTF-8 avec BOM ; même filtre que le PDF | idem |
| Le nom du fichier : `kesh-plan-comptable-<société>-<date>` ; la date est celle du jour (Zurich) | idem |
| **Aucune trace au journal d'audit** de l'impression | `tracabilite-journal-d-audit.tex`, liste de ce qui n'est pas tracé |
| Un libellé trop long est abrégé par « … » au PDF ; le CSV le porte en entier | sous-section neuve |
| **Le plan imprimé ne dit pas les rôles particuliers** (compte miroir, non imputable, devise) : ils se lisent à l'écran | idem |
| Les comptes de clôture 9000, 9100, 9200 s'impriment avec leur type enregistré, **« Charge »** (#426) | renvoi à `\subsection{Les comptes de clôture 9000, 9100 et 9200}` (`:279`) |

Chaque passe de validation et de revue vérifie **chaque ligne** de ce tableau au manuel, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), non seulement l'absence de contradiction.

## Recoupements

- **#1426** (PDF des rapports français seulement, P4, « Plus tard ») : la story ne la traite pas ; le PDF du plan est **le premier PDF localisé** et crée un précédent (le pied « page » localisable sera réutilisable par #1426). À dire dans la PR et à la rétrospective.
- **#426** (comptes de clôture typés `Expense`, P3) : le type imprimé d'un compte 9000 est « Charge » ; dit au manuel (§ *Manuel*), non corrigé ici.
- **Epic 98 / 100** : la place des trois contrôles dans l'en-tête de page suit le gabarit de page (98-3, `components/ui`) ; si la 98-3 a livré un composant de barre d'actions, l'utiliser plutôt que de poser des classes à la main. Le tableau commun (98-4) ne concerne pas cet écran, qui n'est pas un tableau.
- **Epics réservés à un contributeur** : `accounts/+page.svelte` est touché par les epics du plan comptable (46-5b groupes, 47-2 miroir). L'étape 0 relit `origin/epic/*` pour ce fichier avant la première écriture.
- **Aucune recoupe** des modules de la TVA (Epics 81-88), de la facturation ni des paiements.

## Angles morts assumés

- **Cycle de parents** (possible par SQL seulement) : l'écran range le compte pris dans le cycle à la fin, au niveau 0 ; `ArbreComptes` le fait racine **à sa place d'ordre de numéro**. L'ordre d'impression peut différer de l'écran dans ce seul cas. Cas rare qui ne fausse ni comptes ni données : écrit ici, non codé (décision de Guy du 2026-12-04).
- **Plan de plus de ~1000 comptes** : pas de pagination, le PDF s'étend sur autant de pages que nécessaire ; la mémoire est celle d'un rapport.
- **Collation** : l'ordre « par numéro » est celui de la base (`ORDER BY number`), comme l'écran.
- **Multi-devises** : la devise d'un compte n'est pas imprimée (reco. R1) ; elle est à l'écran.

## Splitting

**Modules touchés (code de production)** : (1) `kesh-report`, (2) `kesh-api`, (3) `kesh-i18n` (catalogues), (4) frontend `features/accounts` et la page `accounts`. **Quatre, sous la borne de cinq** : pas de découpage préventif. `kesh-db` n'est pas touché (`list_by_company` existe) ; la documentation et les tests ne comptent pas comme modules. La validation **recyclera** si la modification du `PdfBuilder` (T1.3) change l'allure des autres PDF : signal à déclarer alors au Project Lead (variante simple : un en-tête de colonnes répété **propre au plan**, sans toucher au builder partagé).

## Notes de version

*(à reprendre par l'orchestrateur dans `CHANGELOG.md` à l'intégration)*

- **Ajouté — Plan comptable imprimable** : *Administration* → *Plan comptable* offre **Imprimer (PDF)** et **Exporter (CSV)**, avec une case **Inclure les comptes archivés** (décochée par défaut). Le PDF reprend l'ordre et les groupes de l'écran, sans soldes, dans la langue de la comptabilité de la société ; il est ouvert à tous les rôles, Consultation compris. API : `GET /api/v1/accounts/export?format=pdf|csv&includeArchived=…` (ajout, sans rupture). Aucune migration.

## Fichiers touchés (à confirmer à l'étape 0)

`crates/kesh-report/src/plan_comptable.rs` (neuf), `lib.rs`, `pdf.rs`, `csv.rs` ; `crates/kesh-api/src/lib.rs`, `routes/accounts.rs`, `routes/reports.rs` (visibilité de trois helpers), `services/plan_comptable.rs`, `tests/accounts_export_e2e.rs` (neuf) ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; `frontend/src/lib/features/accounts/accounts.api.ts`, `frontend/src/routes/(app)/accounts/+page.svelte`, tests Vitest et `frontend/tests/e2e/accounts-export.spec.ts` (neuf) ; `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` (+ `tracabilite-journal-d-audit.tex`), `docs/api-external.md`. **Ni `CHANGELOG.md`, ni PDF des manuels, ni migration.**

## Issues P3/P4 proposées, non retenues

Aucune issue P3 ou P4 **sans risque** des mêmes modules n'a été trouvée à la lecture (`gh issue list`, mots « plan comptable ») : #1686 (renumérotation), #1434, #1435, #1944, #1706 changent une règle du plan ; #1688 et #1650 sont des fonctions nouvelles. **#426** (P3, comptes de clôture typés `Expense`) recoupe l'impression (§ *Recoupements*) mais change une règle comptable : hors périmètre. Pas d'ajout proposé.

## Questions au Project Lead (Guy)

**Q1. Vocabulaire : « désactivé » ou « archivé » ?** L'issue dit « comptes désactivés » ; l'application, le manuel, l'API et la base disent **« archivé »** (`Afficher les archivés`, `Archivé`, `PUT …/archive`). *Recommandation : « archivé » partout* (case « Inclure les comptes archivés », marque « archivé ») : un mot nouveau pour la même chose ferait croire à deux états. Un changement ultérieur ne coûte que les clés `.ftl` et le manuel.

**Q2. Langue du PDF.** L'issue demande « la langue de l'utilisateur, comme les autres rapports » ; or **les PDF des autres rapports sont tous en français** (#1426, décision de Beat du 2026-11-18), et Kesh n'a pas de langue par utilisateur (celle de la **comptabilité** de la société). *Recommandation : ce PDF-ci suit la langue de la comptabilité de la société, tous ses libellés dans cette langue, pied de page compris (aucun mot isolé d'une autre langue) ; les autres PDF restent français, #1426 reste ouverte.* Variante plus simple : tout en français comme les autres rapports (moins de clés, mais un plan imprimé en français pour une fiduciaire alémanique).

**Q3. Trace d'audit de l'impression.** Les exports de rapports écrivent `report.exported` ; la lecture du plan (`GET /accounts`) n'écrit rien. *Recommandation : aucune trace* (le plan ne porte ni montant ni donnée de tiers ; pas d'action d'audit neuve à traduire dans le journal) ; si Guy veut la trace, c'est une action d'audit de plus, à libeller dans les quatre langues.

**Q4. La case d'impression et « Afficher les archivés ».** *Recommandation : indépendantes* (la case d'impression est décochée à chaque ouverture, comme le dit la décision) ; l'autre choix — l'initialiser sur la case de l'écran — éviterait de cocher deux fois, mais imprimerait un jour les archivés sans qu'on l'ait demandé.

## Dev Agent Record

### Agent Model Used

*(à remplir par le développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-11 — Fiche rédigée (Sonnet 5.5) d'après #2056 et la décision de Guy du 2026-12-11. Prémisse de l'issue corrigée au code : les PDF des rapports sont **français seulement** (#1426), l'état « désactivé » s'appelle « archivé » dans l'application : deux questions (Q1, Q2) à Guy, recommandations écrites. Quatre modules, sans découpage. Validation (`bmad-create-story validate`) à lancer, première passe complète (Sonnet ou Opus, jamais Haiku).
