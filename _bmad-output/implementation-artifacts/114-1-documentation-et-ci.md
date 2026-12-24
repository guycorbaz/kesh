# Story 114-1 : documentation du dépôt, manuels, fiches, CI (lot sans risque ; 12 issues, #1670 sortie)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story` sans interaction, pour l'Epic 114 (`epic/114-nettoyage`, tête `12fb3148e`, partie de `main` après la v0.29.0). Le code se lit sur cette tête. Les treize issues listées par le fichier d'epic et leurs commentaires ont été relus (`gh issue view`, lecture seule) ; chaque prémisse a été cherchée au code d'aujourd'hui (fichier:ligne ci-dessous, relus le 2026-12-24, non recopiés des issues ni des notes de tri). Rien n'a été compilé ni exécuté (la station est occupée) : aucune sonde ni mutation ci-dessous n'a encore été vue rouge. Lot **sans risque** : aucune migration, aucun changement de règle métier ni du contrat de l'API ; guide de l'API, manuels, fiches, une fixture de test, la feuille de style des manuels (conditionnelle) et deux workflows.*

## Décompte (périmètre : les 13 issues de la 114-1 au fichier d'epic)

| | Fermes | Conditionnelles | Total |
|---|---|---|---|
| Listées par l'epic | 10 | 3 | 13 |
| **Retenues** | **10** (#1042, #1675, #1201, #1743, #1857, #1068, #1069, #1145, #1698, #1699) | **2** (#2207, #2106 — condition : réponse du Project Lead, Q1 et Q2) | **12** |
| Sorties | 0 | 1 (#1670) | 1 |

Objectif de la story : **10 issues fermées** (les fermes) ; chaque conditionnelle qui tient s'y ajoute.

## Sorties du lot

- **#1670 sort** (conditionnelle ; CI : filtre des artefacts étendu au `CLAUDE.md`). *Preuve* : la prémisse de l'issue (« aucun test ne lit le `CLAUDE.md` », relevé du 2026-11-26) est **fausse aujourd'hui**. Deux gardes de `crates/kesh-api/tests/textes_coherents.rs` lisent **tous** les fichiers versionnés (`chemins_versionnes()`, `:4026`, `git ls-files`), donc le `CLAUDE.md` : `aucun_chemin_de_station_dans_les_fichiers_versionnes` (`:4062`, par `fichiers_versionnes_portant`, `:4042-4055`, sans exclusion) et `g26_aucun_nom_de_tiers_dans_les_fichiers_versionnes` (`:4437`, exclusions `EXCLUSIONS_G26` `:4135-4139` : `_bmad-output/implementation-artifacts/`, `_bmad/`, `.claude/` seulement). L'issue elle-même exige « avant d'ajouter un chemin, vérifier qu'aucun test ni aucune garde ne le lit », et `docs/ci.md:18` le répète (« l'erreur de ce filtre est muette, elle saute des tests à tort »). Une PR qui ne toucherait que le `CLAUDE.md` sauterait ces deux gardes : la condition tombe. L'issue reste ouverte (Q3).
  - **Constat voisin, préexistant, à tracer** (non corrigé ici, hors lot) : le filtre actuel (`scripts/ci-seuls-artefacts.sh:55`, `_bmad-output/?*`) fait déjà sauter ces deux mêmes gardes à une PR qui ne touche que `_bmad-output/` ; or la garde des chemins de station lit tout `_bmad-output/`, et G26 lit `_bmad-output/planning-artifacts/` (non exclu, « documents publics », `:4133-4134`). Un chemin de station ou un nom de tiers écrit dans `_bmad-output/` par une PR d'artefacts seuls n'est vu qu'au premier push suivant qui lance la CI complète. Proposition à l'orchestrateur : une issue `technical-debt` P3 (test défaillant), Q3.

## Story

En tant qu'intégrateur, administrateur et développeur de Kesh, je veux que le guide de l'API, les manuels, les fiches et la CI disent ce que fait le code, pour ne pas suivre une règle fausse (ordre des verrous, voie SSH obligatoire), ne pas lire en base ce que l'API sert (périodes des rapports) et ne pas perdre l'analyse CodeQL à la fin de vie de sa v3.

## Ce qui se lit au code (`12fb3148e`)

| Issue | Prio | État au code (lu le 2026-12-24) | Décision |
|---|---|---|---|
| **#1042** | P3 | `post_cancel_reconciliation` lit `body: axum::body::Bytes` (`crates/kesh-api/src/routes/reconciliation.rs:7023`) ; la route (`lib.rs:1356-1359`) n'a pas de `DefaultBodyLimit` (seules l'import complet `:436`, `:871`, les imports bancaires `:1217-1254`, `:1307`, `:1315` en ont une ; aucun `RequestBodyLimit` global). Limite par défaut **2 097 152 octets** (`axum-core-0.5.6/src/ext_traits/request.rs:319`, `DEFAULT_LIMIT`, axum 0.8.9 au `Cargo.lock`) ; au-delà, `LengthLimitError` : **`413`, corps texte « Failed to buffer the request body »** (`axum-core-0.5.6/src/extract/rejection.rs:40-47`), hors enveloppe JSON. Le guide (`docs/api-external.md:1785`) dit « Corps facultatif » sans limite. | **retenue** (documenter ; rendre en JSON changerait l'API : non) |
| **#1675** | P3 | `ReportQuery` (`routes/reports.rs:63-69`) : `fiscalYearId` **obligatoire** (`i64`), `periodStart`/`periodEnd` facultatifs ; mêmes champs dans `JournalReportQuery` (`:211-216`, plus `journal`) et `ExportQuery` (`:239-245`, plus `format`). Résolution (`kesh-report/src/period.rs:35-71`) : borne absente = borne de l'exercice ; borne hors de l'exercice → `PeriodOutOfFiscalYear` → **`400 REPORT_PERIOD_OUT_OF_FISCAL_YEAR`**, `details { fyStart, fyEnd, requestedStart, requestedEnd }` (`errors.rs:2020-2030`, `:7269-7288`) ; début > fin → `PeriodInvalid` → `AppError::Validation` → **`400 VALIDATION_ERROR`** (`errors.rs:2019`, `:4405-4406`) ; exercice inconnu → **`404 FISCAL_YEAR_NOT_FOUND`**, `details.fiscalYearId` (`:7256-7264`). **Le bilan ignore `periodStart`** (arrêté à `periodEnd`, `kesh-report/src/balance_sheet.rs:11-14`, `:251-253`). Routes : `lib.rs:1809-1867` (tous rôles, lecture). Le grand livre (`from`/`to`, `lib.rs:1830-1833`) et les rapports par projet (`ProjectReportQuery`, `reports.rs:739-750`) ont d'autres paramètres. Le guide : aucun `periodStart` de rapport (`grep -n periodStart docs/api-external.md` : TVA seulement) ; tableau du § 7 (`:237-258`) sans ligne « Rapports ». | **retenue** |
| **#1201** | P3 | Bloc « Global Lock Order » (`docs/MULTI-TENANT-SCOPING-PATTERNS.md:314-321`) : `5. bank_accounts` avant `6. company_invoice_settings`, réglages **après** les comptes. Le code met les réglages avant les comptes et les comptes bancaires : `routes/bank_accounts.rs:463-465` (« ordre `companies` → réglages → `accounts` → `bank_accounts` ») et `:1102-1104` ; `invoices::validate_invoice` (`kesh-db/src/repositories/invoices.rs:2547-2554` : (2) réglages, puis (2 bis') comptes) ; `PUT /accounts/{id}` (même document, ligne du tableau : companies → company_invoice_settings → le compte). Le document le reconnaît déjà dans la ligne `finalize` du tableau (`:331`, « ⚠️ Settings before bank accounts contradicts items 5 and 6 … not reconciled here (#1201) »). Aucun test ne lit ce document. | **retenue** |
| **#1743** | P3 | `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:164` : « (celle que retient le navigateur, à l'arrivée sur la page) ». Au code, sans présentation dans l'adresse, la vue des contrôles reste, et elle suit les choix de la visite (`routes/(app)/reports/+page.svelte:1241-1260`, `applyPresentation` rend sans rien changer si `presentation === null` ; `writeGroupingView` à chaque choix, `:334`). Aucun jumeau ailleurs (`grep -rn "arrivée sur la page" docs website README.md frontend/src/lib/i18n` : une ligne). | **retenue** |
| **#1857** | P3 | **Encore vrai** (la note de tri `verif-A.md` le disait corrigé ; le fichier d'epic a raison) : `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex:733` : « La sauvegarde de sécurité pré-import fait exception à l'absence de SSH : la rapatrier pour la restaurer demande un accès SSH (voir plus bas) », présent aussi dans `docs/manual/fr/admin-manual.pdf` (aplati). Le « plus bas » (`:882`) dit l'inverse : voie normale par l'écran (*Sauvegardes sur le serveur*, « Télécharger » sur la ligne *Avant import*), SSH en secours. Code : `BackupKind::PreImport` (`crates/kesh-api/src/auto_backup.rs:278-301`), route `GET /api/v1/admin/backups/{kind}/{name}` (`lib.rs:465`). | **retenue** |
| **#1068** | P4 | Fiche 35-6 (`_bmad-output/implementation-artifacts/35-6-solde-ouverture-saisie.md:132`) : « `1'234.567` (groupée) » parmi les bornes claires ; quatre chiffres de partie entière : claire par la seule longueur, ce n'est pas une borne du groupement. Les vraies bornes sont dans la fixture (`opening-amount-cases.json:81-82`, `1 2.345` et `12'3.456`, claires) ; la fiche l'avoue (`:466`). | **retenue** : annotation datée (la phrase était fausse à sa date ; règle « Recompter » du `CLAUDE.md`) |
| **#1069** | P4 | `frontend/src/lib/features/bank-accounts/opening-amount-cases.json:127` : `{ "raw": "1,5e2", "kind": "unreadable", "serverAccepts": "150" }`. Le serveur refuse : `Decimal::from_str` (`rust_decimal-1.43.0/src/decimal.rs:2112-2117`) retombe sur `from_scientific_lossy`, qui relit la base `1,5` par `from_str` (`:599-604`) et échoue sur la virgule (`str.rs:242-246`, `tail_invalid_digit`). Le test de parité (`crates/kesh-api/src/routes/opening_balances.rs:860-921`) ne l'éprouve pas : la ligne sort de l'alphabet `[0-9._+-eE]` et tombe dans `_ => {}` (`:910`) ; le compte `(60, 1, 26, 14, 4)` (`:918`) ne la compte pas. La fiche 35-6 le répète (`:121` « lues aujourd'hui 1000, 1000, 150, 0,5 ; le serveur les accepte toujours » ; `:137`). | **retenue** |
| **#1145** | P4 | Fiche 35-6, AC3 (`:189`) : « « 1 000.00 CHF » à l'espace fine U+202F, non une apostrophe ». **La prémisse a encore bougé** : depuis la v0.26.0 (94-10, #1953), Kesh écrit l'apostrophe **U+2019** quel que soit l'ICU (`format.test.ts:255-258` : `openingAmountPreview('1_000')` vaut `'1\u2019000.00\u00a0CHF'` ; `:318-330` : jamais U+202F). L'AC3 est donc faux dans l'autre sens. Vérifié par le contenu : `git grep "94-10, #1953"` absent de `v0.25.0`, présent à `v0.26.0`. | **retenue** : annotation datée, contenu ajusté |
| **#1698** | P3 | `.github/workflows/codeql.yml:38` (`codeql-action/init@v3`) et `:45` (`analyze@v3`). La v4 existe et vise Node 24 (`init/action.yml` à `v4` : `using: node24`, lu par `gh api`, 2026-12-24). | **retenue** |
| **#1699** | P4 | `actions/checkout@v4` : **9 occurrences dans 4 fichiers** (`ci.yml:36, :66, :172, :337, :386, :509` ; `codeql.yml:35` ; `release.yml:39` ; `deploy-pages.yml:31`), non « huit workflows ». Majeures qui visent Node 24 : v5, v6 et v7 (`action.yml` : `using: node24` pour les trois ; dernière : `v7.0.1`, 2026-07-20). Seul paramètre employé : `fetch-depth: 0` (`ci.yml:37-38`). `docs/ci.md` ne cite aucune version d'action. | **retenue** |
| **#2207** | P4, c | Prémisse fausse : `\subsubsection` est en `keshText` (`docs/manual/shared/kesh-style.sty:158-160`). `keshPrimaryLight` (#3B82F6, `:87`, 3,68:1 sur blanc selon l'issue) sert à : `\paragraph` (`:163`, et la variante d'origine `:426`), `urlcolor` des liens (`:227`), puces `\textbullet` et `--` (`:359`, `:366`), `\keshpath` (`:519`), étiquette du type de manuel en couverture (`:563`). `keshPrimary` (#1E40AF, `:86`) sert déjà aux titres de section et de sous-section (`:151`, `:155`) et à la variante `\paragraph` courante (`:420`). Modèle : les encadrés de #1839 (`:94-99`). | **conditionnelle** : quelles occurrences (Q1) |
| **#2106** | P3, c | `UpdateContactRequest` : `#[serde(default)] is_client: bool`, `is_supplier: bool` (`routes/contacts.rs:139-141` ; création `:91-93`). Le guide dit déjà le remplacement complet pour `isClient` (`docs/api-external.md:891`) mais ne nomme pas `isSupplier` et renvoie à l'issue (« suivi par #2106 », `:891` ; « (#2106) », `:1280`). Passer à `Option<bool>` serait une rupture du contrat (exclue). | **conditionnelle** : fermer sur la seule phrase du guide (Q2) |
| **#1670** | P4, c | Voir *Sorties du lot*. | **sortie** |

## § 1 — #1042 : la limite du corps de l'annulation d'un rapprochement

Dans `docs/api-external.md`, § « Annuler un rapprochement bancaire » (`:1785`), après « Corps facultatif (ci-dessous) » : « un corps de plus de 2 Mio (2 097 152 octets) est refusé en `413` par le serveur HTTP, au corps **texte**, hors de l'enveloppe d'erreur JSON ». **Recommandation** (à appliquer si la vérification tient) : écrire aussi la règle une fois, de façon générale, au voisinage de la table des erreurs génériques (`:480`, « Corps illisible … rejet de l'extracteur ») : toute route qui lit un corps et n'a pas de limite propre (les imports, l'import complet et la saisie d'un relevé ont la leur) refuse au-delà de 2 Mio en `413` texte ; la phrase de la route y renvoie (règle « une règle s'écrit une fois »). **Vérifier avant d'écrire** : `grep -n "DefaultBodyLimit" crates/kesh-api/src/lib.rs` (les routes à limite propre, à nommer ou à couvrir par « sauf limite propre ») et la source d'axum-core de la version du `Cargo.lock`. *Preuve* : aucune ligne de code ne change ; sonde : `grep -n "2 Mio\|2 097 152" docs/api-external.md` rend 0 avant, ≥ 1 après ; `textes_coherents` vert. Aucun test ne fige la limite (angle mort assumé, ci-dessous).

## § 2 — #1675 : la période des rapports

Dans `docs/api-external.md` :

- **§ 7, tableau** : une ligne « Rapports » : lecture `GET /reports/balance-sheet`, `/income-statement`, `/trial-balance`, `/journals`, `/general-ledger`, `/aged-receivables`, `/project-expenses`, `/project-return`, et leurs `…/export` ; écriture : —. Portée : `read`. **Vérifier au code** la portée de chaque route (`lib.rs:1809-1887` : `authenticated_routes`, tous rôles ; **l'export de la balance âgée** est Comptable+, monté dans `comptable_routes`, `lib.rs:1110` et commentaire `:1846-1847`) et le nommer.
- **Une sous-section « La période d'un rapport »** (près du § « Le bilan et le compte de résultat par groupes », `:357`) : `fiscalYearId` obligatoire (absent ou mal formé → `400` au corps texte, rejet de l'extracteur, comme `:1242`) ; `periodStart`, `periodEnd` facultatifs, `AAAA-MM-JJ`, **dans l'exercice** ; absents : bornes de l'exercice ; refus : `400 REPORT_PERIOD_OUT_OF_FISCAL_YEAR` (`details { fyStart, fyEnd, requestedStart, requestedEnd }`), `400 VALIDATION_ERROR` (début après la fin ; le `message` nomme les deux dates), `404 FISCAL_YEAR_NOT_FOUND` (`details.fiscalYearId`) ; **le bilan ne lit que `periodEnd`** (date d'arrêté, cumulatif). Le grand livre (`from`, `to`, sans exercice) et les rapports par projet (`projectId`, `mode`) renvoient à leurs propres paragraphes (`:334`, `:340` ; rapports par projet : à vérifier s'ils sont décrits, sinon une phrase qui nomme leurs paramètres d'après `ProjectReportQuery`). **Mal formé** : vérifier au code qu'une date mal formée rend bien le `400` texte de l'extracteur (`NaiveDate` sans `deserialize_with` dans `ReportQuery`), et la forme exacte du refus de `periodStart` vide.
- **Un exemple** : « balance d'un trimestre », `GET /api/v1/reports/trial-balance?fiscalYearId=1&periodStart=2026-04-01&periodEnd=2026-06-30`, avec les **noms de champs** de la réponse relus dans `TrialBalanceRow` (`kesh-report/src/trial_balance.rs:91`) et sa sérialisation (`camelCase`) — non devinés.

Rien n'est écrit des paragraphes TVA ou devises. *Preuve* : sonde `grep -n "periodStart" docs/api-external.md` : les lignes de rapport apparaissent ; chaque code d'erreur cité existe (`grep -n '"REPORT_PERIOD_OUT_OF_FISCAL_YEAR"\|"FISCAL_YEAR_NOT_FOUND"' crates/kesh-api/src/errors.rs`) ; `textes_coherents` vert (ses gardes lisent le guide).

## § 3 — #1201 : l'ordre global des verrous

Réécrire le bloc de `docs/MULTI-TENANT-SCOPING-PATTERNS.md:314-321` (le document est en anglais : il le reste) :

```
1. onboarding_state
2. companies
3. projects
4. company_invoice_settings  (settings row, before the accounts it designates)
5. accounts
6. bank_accounts
```

et sa phrase « Rationale » (`:323`) : les réglages se prennent avant les comptes qu'ils désignent et avant les comptes bancaires — ordre de `invoices::validate_invoice` ((2) puis (2 bis')), de `PUT /accounts/{id}` et de la Story 15-6c (`bank_accounts.rs:463-465`, `:1102-1104`). **Exception à écrire, non à cacher** : `finalize` et `seed_demo` prennent les comptes **candidats** `FOR UPDATE` avant la ligne de réglages (`:331`, `:337`) ; la relire dans `company_invoice_settings::complete_default_accounts_in_tx` avant de l'écrire, puis remplacer la note « ⚠️ … contradicts items 5 and 6 … (#1201) » de la ligne `finalize` par cette exception. Vérifier aussi la place de `projects` contre `POST /invoices` (companies → project → contact) et `validate_invoice` (projets lus sans verrou). *Preuve* : aucun test ne lit ce document (`grep -rn MULTI-TENANT crates/*/tests` : à rejouer) ; sondes `grep -n "5. bank_accounts" docs/MULTI-TENANT-SCOPING-PATTERNS.md` 1 → 0, `grep -n "#1201" docs/MULTI-TENANT-SCOPING-PATTERNS.md` 1 → 0.

## § 4 — #1743 : « à l'arrivée sur la page »

`rapports-comptables.tex:164` : « Une adresse sans présentation prend la présentation en cours, celle que retient le navigateur et qui suit vos choix pendant la visite. » *Preuve* : sonde `grep -rn "arrivée sur la page" docs` 1 → 0 ; `textes_coherents` vert ; PDF non commité.

## § 5 — #1857 : la sauvegarde pré-import se télécharge

`sauvegarde-et-restauration.tex:733`, dernière phrase : remplacer « La sauvegarde de sécurité pré-import fait exception à l'absence de SSH : la rapatrier pour la restaurer demande un accès SSH (voir plus bas). » par une phrase qui dit la règle de `:882` sans la répéter : « La sauvegarde de sécurité prise avant un import se télécharge, elle aussi, depuis l'écran ; l'accès SSH n'en est que le secours (voir plus bas). » ⚠️ **Recoupement** : la story 113-3, de la même release, touche aussi ce chapitre (fichier d'epic) : le second arrivé résout. *Preuve* : sonde `grep -rn "rapatrier pour la restaurer" docs` 1 → 0 (le PDF se régénère à la release : il garde l'ancienne phrase jusque-là, ne pas le commiter).

## § 6 — #1068, #1069, #1145 : la fiche 35-6 et sa fixture

La fiche 35-6 est close : ses énoncés fautifs **ne se réécrivent pas** ; chacun reçoit une annotation datée en italique, juste sous la ligne, forme « *Annotation du 2026-12-xx (#N) : …* » :

- **#1068**, sous `:132` : `1'234.567` n'éprouve pas le groupement (quatre chiffres : claire par la longueur) ; les bornes groupées sont `1 2.345` et `12'3.456` (fixture `:81-82`).
- **#1069**, sous `:121` et `:137` : `1,5e2` n'est pas lue par le serveur (virgule, `rust_decimal`) ; « 150 » était la lecture de l'ancien écran. **Fixture** : retirer `"serverAccepts": "150"` de `opening-amount-cases.json:127` (la ligne reste `unreadable`) ; le `_doc` (`:2`) reste juste (« acceptée par le serveur »). **Garde** (Q4) : dans `solde_ouverture_parite_ecran_serveur`, remplacer le bras muet `_ => {}` des lignes `unreadable`/`negative` (`opening_balances.rs:910`) par un bras qui refuse une ligne `serverAccepts` hors de l'alphabet du serveur (`Some(_) => panic!("(e) {raw:?} : serverAccepts hors de l'alphabet, non éprouvée")`), en gardant `None` hors alphabet silencieux (les non-lisibles hors alphabet, `١٢٣`, `abc`, ne sont pas éprouvées par (d), voulu). **Rouge sans le correctif** : avec la fixture d'aujourd'hui, le bras neuf rougit sur `1,5e2` ; le compte `(60, 1, 26, 14, 4)` ne change pas.
- **#1145**, sous `:189` : le glyphe de l'AC3 est périmé ; depuis la v0.26.0 (94-10, #1953), le séparateur des milliers est l'apostrophe U+2019 quel que soit l'ICU, et `format.test.ts:255-258` le fige. Ce que l'AC exigeait vraiment (mille, jamais « NaN ») reste vrai.

*Preuve* : `npm run test:unit` (`format.test.ts` relit la fixture) et le test de parité, avant et après ; sondes `grep -n '"1,5e2".*serverAccepts' frontend/src/lib/features/bank-accounts/opening-amount-cases.json` 1 → 0.

## § 7 — #1698, #1699 : les actions de la CI

- **#1698** : `codeql.yml:38` et `:45` passent à `@v4`.
- **#1699** : les 9 `actions/checkout@v4` passent à **une même majeure** qui vise Node 24. **Règle de choix, à l'étape 0** : la dernière majeure (v7 aujourd'hui), après lecture de ses notes de version et de celles de v5 et v6 (changements de rupture) ; si l'une touche ce que les workflows emploient (`fetch-depth: 0`, extraction d'un tag dans `release.yml`, jeton par défaut), prendre la plus haute majeure qui ne les touche pas. Le choix et sa raison vont au Dev Agent Record.
- Hors lot : les autres actions (`setup-node`, `rust-cache`, `docker/*`…) ne sont pas touchées ; aucune n'est nommée par les issues.

*Preuve* : sonde `grep -rnE "actions/checkout@v4|codeql-action/(init|analyze)@v3" .github/workflows` 11 → 0. La CI de la PR exerce `ci.yml` (quatre jobs, `audit`, `changes`) ; `codeql.yml` ne tourne que planifié ou à la main : son essai (`gh workflow run codeql.yml --ref story/114-1-documentation-et-ci`, écriture sur GitHub) revient à l'orchestrateur, les trois analyses vertes, run cité au Dev Agent Record ; `release.yml` (tag seulement) et `deploy-pages.yml` (push sur `main` touchant `website/`) se relisent à la main et s'exercent à la release. La garde de `scripts/tests/ci-seuls-artefacts.test.sh` (jobs, `runs-on`, `node-version`, `docs/ci.md:12`) doit rester verte : la lancer (`bash scripts/tests/ci-seuls-artefacts.test.sh`).

## § 8 — #2207 (conditionnelle) : le contraste des titres et textes en bleu clair

**Condition** : réponse du Project Lead à Q1. Recommandation : passer en `keshPrimary` les occurrences **de texte** — `\paragraph` (`:163` et `:426`), `urlcolor` (`:227`), `\keshpath` (`:519`), étiquette de couverture (`:563`) — et garder les puces (`:359`, `:366`), éléments graphiques pour lesquels 3:1 suffit. La feuille sert aux manuels, à la brochure et à la fiche technique, en français et en anglais : leurs PDF se régénèrent à la release (aucun PDF commité). **Garde** (Q4) : dans `textes_coherents.rs`, un test lit `kesh-style.sty` et refuse `keshPrimaryLight` hors des lignes `label=` (puces), avec sonde sur texte fabriqué (une ligne `\color{keshPrimaryLight}` dans un `\titleformat` rougit, une ligne `label=\color{keshPrimaryLight}` non) ; **rouge sans le correctif** (cinq lignes aujourd'hui). Contrôle visuel : `make fr` en local (sous `mem-guard`), une page avant et après d'un manuel jointe à `kesh-gate-logs/e114/114-1/`. Si la condition ne tient pas : l'issue sort, reste ouverte, et se dit à la clôture.

## § 9 — #2106 (conditionnelle) : le `PUT` d'un contact remplace tout, rôles compris

**Condition** : le Project Lead accepte de fermer l'issue sur le guide seul (Q2) ; `Option<bool>` est une rupture, hors lot. Réécrire `docs/api-external.md:891` : le `PUT` est un remplacement complet ; un champ omis vaut `false` ou s'efface, **`isClient` et `isSupplier` compris** : une intégration doit toujours renvoyer les deux rôles ; un `isSupplier` omis retire le rôle de fournisseur sans refus (`200`), un `isClient` omis aussi, sauf pour un client qui a des factures émises (`409 CONTACT_CLIENT_HAS_INVOICES`). Retirer « (L'omission elle-même reste un piège, suivi par #2106.) » et « (#2106) » de `:1280`. **Vérifier au code** qu'un rôle de fournisseur retiré n'est refusé par aucune garde (`routes/contacts.rs`, `repositories/contacts.rs` : chercher `is_supplier` dans les refus), sinon écrire le refus. *Preuve* : sonde `grep -n "#2106\|issues/2106" docs/api-external.md` 2 → 0, `grep -n "isSupplier" docs/api-external.md` dans le § « Modifier un contact » ; `textes_coherents` vert.

## Critères d'acceptation

1. **AC1 (#1042)** : le guide dit la limite de 2 Mio et le `413` texte, pour la route et (si retenu) en règle générale, chaque route à limite propre relue.
2. **AC2 (#1675)** : la ligne « Rapports » au § 7 avec leurs portées ; la sous-section de période (obligatoire, défauts, bornes, trois refus, bilan arrêté à `periodEnd`) ; l'exemple trimestriel aux champs relus au code.
3. **AC3 (#1201)** : l'ordre global met les réglages avant les comptes et les comptes bancaires ; l'exception de `finalize`/`seed_demo` est écrite ; plus de renvoi à #1201.
4. **AC4 (#1743)** et **AC5 (#1857)** : les deux phrases du manuel disent ce que fait le code ; sondes à 0.
5. **AC6 (#1068, #1145)** : deux annotations datées dans la fiche 35-6, énoncés d'origine intacts.
6. **AC7 (#1069)** : la fixture ne prétend plus que le serveur lit `1,5e2` ; annotation dans la fiche ; garde du test de parité rouge sur l'ancienne fixture (si Q4 accordée ; sinon la sonde seule, dite telle au Dev Agent Record).
7. **AC8 (#1698, #1699)** : aucun `checkout@v4` ni `codeql-action@v3` ; CI de la PR verte ; essai CodeQL vert (orchestrateur) ; majeure choisie et raison écrites.
8. **AC9 (#2207, si Q1)** : les occurrences décidées en `keshPrimary` ; garde rouge avant, verte après ; captures avant/après.
9. **AC10 (#2106, si Q2)** : le guide nomme `isSupplier` et le remplacement complet ; plus de « suivi par #2106 ».
10. **AC11** : `git diff --stat` ne nomme que les fichiers de la rubrique *Fichiers touchés* ; aucun PDF, aucun `CHANGELOG.md`, aucun catalogue i18n, aucun `sprint-status.yaml` hors de l'orchestrateur.

## Tâches (tests d'abord)

- [ ] **0. Étape 0** : `git fetch` et reprise de `origin/epic/114-nettoyage` ; rejouer chaque relevé du tableau (lignes, comptes : 9 `checkout@v4`, 2 `codeql@v3`, 5 occurrences texte de `keshPrimaryLight`) ; corriger la fiche (Change Log) avant d'écrire si un relevé a bougé. Relire Q1 à Q4 : une conditionnelle sans réponse ne se fait pas.
- [ ] **1. Rouges d'abord** : garde du test de parité (#1069, si Q4) rouge sur la fixture d'aujourd'hui ; garde du contraste (#2207, si Q1 et Q4) rouge sur la feuille d'aujourd'hui. Journal dans `kesh-gate-logs/e114/114-1/`.
- [ ] **2. #1069** : fixture, puis garde verte ; annotations de la fiche 35-6 (#1068, #1069, #1145).
- [ ] **3. #1042, #1675** : guide de l'API (§§ 1, 2), chaque phrase relue contre le code.
- [ ] **4. #2106** (si Q2) : § 9.
- [ ] **5. #1201** : § 3.
- [ ] **6. #1743, #1857** : §§ 4, 5.
- [ ] **7. #2207** (si Q1) : § 8, garde verte, captures.
- [ ] **8. #1698, #1699** : § 7 ; `bash scripts/tests/ci-seuls-artefacts.test.sh` vert.
- [ ] **9. Manuel** (règle « toute règle visible s'écrit au manuel ») : la story ne crée ni ne change aucune règle de l'utilisateur ; elle **corrige** deux phrases du manuel (#1743, #1857) qui décrivaient autre chose que le code. Les règles de l'intégrateur (limite de 2 Mio, période des rapports, remplacement complet du contact) vont au guide de l'API, qui est leur lieu ; le manuel utilisateur dit déjà la période d'un rapport (`rapports-comptables.tex:4-32`) : le relire contre le § 2, sans le répéter. Aucun texte d'interface ne change : les quatre catalogues ne sont pas touchés. Les manuels n'existent qu'en français (`docs/manual/{de,it}` : un README ; `en` : brochure et fiche technique, touchées par la seule feuille de style si #2207). Les documents de l'utilisateur et de l'intégrateur ne nomment que des numéros de release : `grep -nE "\bEpic[ ~]?[0-9]|\bStor(y|ies) [0-9]+[-.]" ` sur chaque fichier de `docs/` touché, vide pour les lignes ajoutées.
- [ ] **10. Propagation (grep de la valeur, tout le dépôt : code, fiches, doc-comments, tests, catalogues des quatre locales, manuels `.tex`, site, README)** : `2097152\|2 Mio\|2 MiB` (aucune autre phrase fausse sur la limite) ; `periodStart` (guide, site : aucune promesse contraire) ; `bank_accounts.*company_invoice_settings\|items 5 and 6` ; `arrivée sur la page` ; `rapatri` et `accès SSH` (manuels, site : la sauvegarde pré-import) ; `1'234.567` (CHANGELOG et manuel : #1076 fermée, vérifier) ; `1,5e2` et `serverAccepts` ; `U+202F\|202f` (fiches et tests : aucun autre énoncé qui l'exige) ; `checkout@v4`, `codeql-action` (docs, `docs/ci.md`) ; `keshPrimaryLight` ; `isSupplier`, `2106`. Chaque site trouvé de la même classe se traite dans le même patch ou s'écrit au Dev Agent Record avec sa raison.
- [ ] **11. Contrôles, gate**, Dev Agent Record, File List, Notes de version.

## Fichiers touchés

Dans la déclaration du fichier d'epic pour la 114-1 : `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `docs/manual/fr/chapitres/administration/sauvegarde-et-restauration.tex`, `docs/manual/shared/kesh-style.sty` (si Q1), `_bmad-output/implementation-artifacts/35-6-solde-ouverture-saisie.md`, `frontend/src/lib/features/bank-accounts/opening-amount-cases.json`, `.github/workflows/{ci,codeql,release,deploy-pages}.yml`, cette fiche. **Plus rien de #1670** : `scripts/ci-seuls-artefacts.sh` et `docs/ci.md` ne changent pas.

**Hors déclaration, soumis à Q4** : `crates/kesh-api/src/routes/opening_balances.rs` (`mod tests` seulement, garde de #1069) et `crates/kesh-api/tests/textes_coherents.rs` (garde de #2207). Sans accord, ces deux gardes ne s'écrivent pas et la preuve se limite aux sondes, dite telle.

**Fichiers partagés de l'epic** : la 114-1 ne touche **ni les catalogues i18n ni `sitesTotal`** (`i18n-keys.test.ts`), partagés par les 114-3 à 114-6 rédigées en parallèle ; si un patch de revue devait y toucher, il s'écrirait dans le bloc de la 114-1 et le compteur se recompterait à la fusion. **Autres recoupements** : `docs/api-external.md` (113-3, Epics 70 et 80) et `sauvegarde-et-restauration.tex` (113-3) : le second arrivé résout, en gardant les deux intentions.

## Contrôles

- **Rust** : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ; `cargo nextest run -p kesh-api -E 'binary(textes_coherents) | test(solde_ouverture_parite_ecran_serveur)'` (sous `scripts/mem-guard.sh`, verrou `flock` du gate). `textes_coherents` est **obligatoire** : guide et manuels changent (leçon de la v0.29.0 : le gate ciblé ne la lance pas d'office).
- **Frontend** (fixture) : `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`.
- **CI** : `bash scripts/tests/ci-seuls-artefacts.test.sh` ; CI de la PR ; essai CodeQL (orchestrateur).
- **Manuel** : chaque phrase retouchée relue contre le code ; PDF aplati pour vérifier qu'aucune autre occurrence ne subsiste dans la source (`pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`, au regard du `.tex`, le PDF n'étant régénéré qu'à la release).

## Gate adapté aux fichiers touchés

- Entre deux passes : le gate ciblé ci-dessus.
- Clôture : gate complet (base remise à zéro avant) et E2E complet, exigés par le fichier d'epic à la clôture de chaque story ; aucun écran ne change : la suite doit rester aux seuls échecs attendus (`docs/testing.md` § *Les échecs attendus*, jugés fichier par fichier).
- **Recette visuelle** : aucun contrôle visible de l'application ne change ; rien à capturer, sauf #2207 (deux pages de PDF, avant et après, hors dépôt).

## Notes de version (numéros de release, pour le CHANGELOG)

- **Guide de l'API** : la période des rapports (`fiscalYearId`, `periodStart`, `periodEnd`, bornes, refus, bilan arrêté à la fin de la période) est documentée, avec un exemple de balance trimestrielle ; la limite de 2 Mio du corps de l'annulation d'un rapprochement (refus `413` au corps texte) est écrite ; le `PUT` d'un contact remplace aussi les rôles client et fournisseur (si #2106).
- **Manuels** : la sauvegarde prise avant un import se télécharge depuis l'écran (l'accès SSH n'est qu'un secours) ; la présentation d'un rapport suit les choix de la visite ; titres de paragraphe, liens et chemins plus contrastés dans les PDF (si #2207).
- Sans effet sur le fonctionnement, aucune migration, aucun changement du contrat de l'API. Outillage interne (non au CHANGELOG) : actions de la CI à jour (Node 24), fixture et fiche du solde d'ouverture corrigées, ordre des verrous du document de développement réconcilié avec le code.

## Questions au Project Lead

- **Q1 (#2207)** : quelles occurrences de `keshPrimaryLight` passent à un contraste de 4,5:1 ? **Recommandation** : toutes celles de texte — titres `\paragraph`, liens, chemins `\keshpath`, étiquette de couverture — en `keshPrimary` (#1E40AF, déjà la couleur des titres de section) ; garder les puces (graphiques, 3:1 suffit). Change l'aspect de tous les PDF à la release.
- **Q2 (#2106)** : accepter de fermer l'issue sur la seule documentation (« le `PUT` remplace tout, rôles compris ; renvoyer `isClient` et `isSupplier` ») ? **Recommandation** : oui ; `Option<bool>` serait une rupture annoncée ⚠️ et un `b`, pour un piège que le guide suffit à éviter. Sinon, l'issue sort et devient une story à part.
- **Q3 (#1670, sortie)** : la prémisse est fausse (deux gardes lisent le `CLAUDE.md`). **Recommandation** : laisser l'issue ouverte avec la preuve en commentaire, ou la fermer comme non faisable tant que ces gardes lisent tout le dépôt ; et faire ouvrir par l'orchestrateur une issue P3 `technical-debt` pour l'angle mort préexistant (une PR d'artefacts seuls saute la garde des chemins de station et G26, qui lisent `_bmad-output/`).
- **Q4 (fichiers hors déclaration)** : accorder deux gardes hors des fichiers déclarés — le bras qui refuse une ligne `serverAccepts` hors alphabet dans `opening_balances.rs` (`mod tests`, #1069) et la garde du contraste dans `textes_coherents.rs` (#2207) ? **Recommandation** : oui pour les deux : ce sont des tests seuls, et sans eux #1069 et #2207 n'ont pour preuve qu'un grep ; aucun autre fichier de l'epic ne les touche (Epics 70 et 80 : `textes_coherents.rs` à vérifier à la fusion).

## Angles morts assumés (les cas rares s'écrivent)

- La limite de 2 Mio vient d'axum : aucun test ne la fige ; une montée d'axum qui la changerait ne rougirait rien (relue à chaque montée d'axum, rien de plus).
- Le guide ne décrit pas route par route les refus de l'extracteur pour une date mal formée : la phrase générale de `:480` les couvre.
- `release.yml` ne s'exerce qu'au tag et `deploy-pages.yml` qu'au push sur `main` : la nouvelle majeure de `checkout` n'y est éprouvée qu'à la release.
- Les annotations de la fiche 35-6 ne corrigent pas les comptes rendus de revue qui citent l'ancien énoncé (historique).

## Hors périmètre

- #1670 en entier (Q3). L'angle mort du filtre pour `_bmad-output/` (issue proposée). Rendre le `413` en JSON (changement d'API, #1042). `Option<bool>` pour les rôles (#2106). Les autres actions des workflows.

## Change Log

- 2026-12-24 — Fiche rédigée (Opus 5.5). Écarts avec le fichier d'epic et les notes de tri, lus au code : **#1670 sort** (le `CLAUDE.md` est lu par `aucun_chemin_de_station_dans_les_fichiers_versionnes` et G26, `textes_coherents.rs:4042-4066`, `:4437-4450`) ; #1857 encore vraie (`sauvegarde-et-restauration.tex:733`, la note de tri la disait corrigée) ; #1145 : la prémisse a bougé (apostrophe U+2019 forcée depuis la v0.26.0, `format.test.ts:255-258`), l'annotation dit l'état réel ; #1675 : le bilan ignore `periodStart` (`balance_sheet.rs:11-14`) ; #1069 : le test de parité saute la ligne en silence (`opening_balances.rs:910`), garde proposée (Q4) ; #1699 : 9 occurrences en 4 fichiers. Décompte : 13 listées → 12 retenues (10 fermes, 2 conditionnelles), 1 sortie.

## Dev Agent Record

### Étape 0

### Issues traitées, preuve de chacune (pour fermeture à la fusion)

### Laissé en attente (questions)

### Ce qui a tourné

### File List

### Change Log (développement)
