# Story 74-6 : solde de la dette des stories 74-1 à 74-5

Status: done

*Fiche rédigée le 2026-12-03, en autonomie, workflow `bmad-create-story` (fiche courte : story de solde). Branche
`story/74-6-solde`, partie de `epic/74-nos-defauts` = `3b365ee86`. Fichier d'epic :
`_bmad-output/planning-artifacts/epic-74-nos-defauts.md` § 74-6 — « la dette des stories 74-1 à 74-5, et elle seule ;
plafond : 8 issues, fixé au kickoff ; aucune issue préexistante ». **Aucune migration, aucun changement de contrat de
l'API** : la réponse de `GET /api/v1/accounts/{id}/summary` est la même, au champ et à l'ordre près. Quatre points de
dette, **six éléments** : E4 et A13 de la 74-4a (un chacun), L-1 et L-2 de la 74-5 (deux), T1 et T2 de la 74-4a (deux)
— 1 + 1 + 2 + 2 = 6, sous le plafond de huit. Le reste de la dette relevée aux fiches de l'epic, et sa destination,
est au § *Inventaire de la dette de l'epic*.*

## Story

En tant que mainteneur de l'epic, je veux solder la dette que les revues des stories 74-1 à 74-5 ont laissée dans
leur périmètre, afin que l'epic entre dans sa release sans reste connu dans le périmètre de ce solde, les autres restes
étant portés au rapport de l'epic comme issues proposées (§ *Inventaire*).

## Inventaire de la dette de l'epic

Relevé aux Change Logs et aux questions ouvertes des fiches 74-1 à 74-5 (lecture au commit `e933f9492`). « Reprise
ici » = cette story ; « issue proposée » = au rapport de l'epic (l'agent n'ouvre pas d'issue) ; « close » = déjà
traitée par une autre story de l'epic.

| Story | Reste relevé | Destination |
|---|---|---|
| 74-1 | `BANK_ACCOUNT_IS_PROVIDER` sans libellé à l'écran (C-741-11, `74-1-…md:850`) | close : repris par la 74-2 (« le refus « compte de prestataire » d'un lot s'affiche en clair », note de version de la 74-2) |
| 74-1 | compte rapproché avant d'être converti en compte de prestataire ; conversion d'un compte mouvementé | issue existante #1476 (hors epic, citée par la note de version de la 74-1) |
| 74-2 | Q1 : refus étendu au second côté d'un virement entre deux comptes ordinaires | issue proposée (décision de produit, 34-4) |
| 74-2 | Q2 : écriture générique sur la réception passée **avant** l'acceptation du versement, non vue par la revue du prestataire | issue proposée (comportement neuf) |
| 74-2 | Q3 : acceptation PayPal et Wise sans verrou du compte de la banque débitée (`paypal.rs:49`, `wise.rs:739`) | issue proposée (concurrence) |
| 74-3 | aucun reste ; points 1 et 2 de #1827 hors epic, l'issue reste ouverte | — |
| 74-4a | E4 : coût de `OFFSET` dans le résumé | **reprise ici** (point 1) |
| 74-4a | A13 : « exercice Exercice … » | **reprise ici** (point 2) |
| 74-4a | T1, T2 de la revue P5 | **reprise ici** (point 4) |
| 74-4a | D11 / A2 : sites d'un compte affiché sans « i » (C-744-12) | issue proposée (texte au § *Texte proposé* de la 74-4a) : évolution, non dette d'un défaut |
| 74-4a | B2 (JSDoc de `downloadReport`, antérieur), B3 (`LedgerIconLink` sans `newTab`, pages gardées), A6 (coût non chronométré), B5 (« i » d'un `LedgerIconLink` à icône masquée), B6 (réglages gardés), E5 (lecture non transactionnelle), E8 (brouillon de compte) | laissés avec motif écrit à la 74-4a, aucun ne décrit un comportement faux ; E5 en partie levée par le point 1 (la liste ne dépend plus du nombre) |
| 74-4b | aucun reste propre (renvoie à D11 de la 74-4a) | — |
| 74-5 | L-1, L-2 de la revue P6 | **reprise ici** (point 3) |

## Ce qui se lit au code (`3b365ee86`)

| Point | Source | Ce que dit le code |
|---|---|---|
| 1. Coût de la lecture des cinq derniers mouvements | 74-4a, revue P1, E4 ; limite E5 | `crates/kesh-report/src/account_summary.rs:163-187` : `offset = max(0, count − 5)`, puis `fetch_lines(…, offset, Some(5))`, puis `reverse()`. `fetch_lines` (`general_ledger.rs:556-586`) ordonne **toutes** les lignes de la période (`ORDER BY ORDRE_DES_LIGNES LIMIT ? OFFSET ?`) pour en garder les cinq dernières : le tri porte sur la période entière. La fenêtre dépend aussi de `count`, lu par une autre requête (`fetch_totals`) : une écriture passée entre les deux la décale d'une ligne (limite écrite à la 74-4a, `74-4a-…md:325`). |
| 2. « Exercice Exercice … » | 74-4a, revue P1, A13 | La bulle : `AccountInfo.svelte:236` passe `fiscalYear: s.fiscalYear.name` à `reports-account-info-opening` = « Solde d'ouverture de l'exercice { $fiscalYear } » (clé **neuve de la 74-4a**). Le nom par défaut d'un exercice est « Exercice 2026 » (`kesh-core/src/accounting/exercice.rs:33`, `nom_par_defaut` ; réplique frontend `nomParDefaut`, `fiscal-year-menu.ts:19` ; démonstration `kesh-seed/src/lib.rs:299`) : le cas **courant** rend « Solde d'ouverture de l'exercice Exercice 2026 ». L'en-tête des rapports : `reports-nav-heading-part` (préexistante) reçoit les **années** pour un nom par défaut (`fiscal-year-menu.ts:154-156`) : pas de redoublement. `reports-nav-heading-part-named` (clé **neuve de la 74-5**, #1718 ; texte de secours `ReportPeriodHeading.svelte:40`) = « … (partie de l'exercice « { $name } ») » : un nom saisi commençant par « Exercice » (« Exercice CI 2020-2030 ») y redouble le mot. |
| 3. Garde du soulignement, L-1 et L-2 | 74-5, revue P6 | `frontend/src/lib/shared/navigation/link-class.test.ts:124-131` lit `PALETTE` dans `node_modules/tailwindcss/theme.css` (Tailwind 4.2.2 : vingt-six gammes de onze nuances, plus `black` et `white`) par `/--color-([a-z]+-(?:50\|[1-9]00\|950))\s*:/` ; `:194` n'asserte que `PALETTE.size > 200`. Seule `mauve` a un cas (`:246`) ; `olive`, `taupe`, `mist` n'en ont pas. |
| 4. `AccountInfo.test.ts`, T1 et T2 | 74-4a, revue P5 | `:218` : « Mutation : `:disabled` retiré du filtre → le focus va au champ désactivé, rouge » — jsdom refuse le focus d'un champ désactivé, le repli rend le focus à la « i » : le test rougit pour une autre raison que celle écrite. `:193` : `render(…)` est **avant** le `try`, dont le `finally` démonte et nettoie : un `render` qui lève laisse `entre` et `apres` dans le document. |

## Décisions

- **D1 — Les cinq derniers par l'ordre inverse.** Nouvelle aide `fetch_last_lines(pool, company_id, account_id,
  period, n)` dans `general_ledger.rs`, à côté de `fetch_lines` : même `LIGNES_DU_COMPTE`, ordre
  **`ORDRE_DES_LIGNES` dont chaque `ASC` devient `DESC`** (dérivé de la constante, non recopié : une seule
  définition de l'ordre, AC-S2 de la 56-1), `LIMIT ?`, sans `OFFSET`. Elle rend les lignes **du plus récent au plus
  ancien** ; `account_summary::generate` les prend telles quelles (plus de `reverse()`, plus d'`offset`). Les cinq clés
  sont `NOT NULL` et la dernière, `jel.id`, est unique : l'ordre est **total**, les cinq lignes rendues sont exactement
  les cinq dernières de l'ordre croissant, renversées — mêmes résultats. Coût : les lignes de la période sont toujours
  lues (aucun index ne sert l'ordre, qui porte sur deux tables), mais le tri est **borné à cinq** au lieu de porter sur
  toutes. Effet de bord voulu : la liste ne dépend plus de `count` ; la dérive d'une ligne entre deux requêtes (E5)
  disparaît pour les mouvements (le nombre et les soldes restent lus par `fetch_totals`, limite inchangée pour eux).
  `fetch_lines`, `focus_rank` et le grand livre ne changent pas. Les commentaires qui nomment les utilisateurs de
  `LIGNES_DU_COMPTE` et d'`ORDRE_DES_LIGNES` (`general_ledger.rs:503-515`) et la doc du module `account_summary`
  (« Une seule règle », « Coût ») nomment `fetch_last_lines`.
- **D2 — Le nom d'exercice dans la bulle, sans concaténation.** Même règle que l'en-tête des rapports
  (`enTetePeriode`) : un exercice au **nom par défaut** (`name === nomParDefaut(startDate, endDate)`) se dit par ses
  **années** (`anneesDe`), sinon par son nom, entre les guillemets de la langue portés par le message :
  - `reports-account-info-opening` = « Solde d'ouverture de l'exercice { $years } » (variable renommée de
    `$fiscalYear` en `$years` : la clé n'est pas publiée, elle naît dans cet epic) ;
  - nouvelle clé `reports-account-info-opening-named` = « Solde d'ouverture de « { $name } » » ;
  - de-CH « Eröffnungssaldo des Geschäftsjahres { $years } » / « Eröffnungssaldo von «{ $name }» » ; en-CH « Opening
    balance of fiscal year { $years } » / « Opening balance of “{ $name }” » ; it-CH « Saldo d'apertura
    dell'esercizio { $years } » / « Saldo d'apertura di «{ $name }» ».
  Les fonctions `nomParDefaut` et `anneesDe` de `fiscal-year-menu.ts` sont réutilisées (DRY), non recopiées.
  Conséquence voulue : un exercice nommé « 2026 » (nom saisi, non par défaut) se lit « Solde d'ouverture de « 2026 » ».
- **D3 — `reports-nav-heading-part-named`, clé de la 74-5.** Le mot « exercice » sort du message, dans les catalogues
  **et** dans le texte de secours de `ReportPeriodHeading.svelte:40` : « Du { $from } au { $to } (partie de
  « { $name } ») » ; de-CH « (Teil von «{ $name }») », en-CH « (part of “{ $name }”) », it-CH « (parte di
  «{ $name }») ». `reports-nav-heading-part` (préexistante) ne redouble rien (années) : inchangée.
- **D4 — Ce qui reste, listé et non corrigé** (clés antérieures à l'Epic 74, hors du solde) :
  `reports-nav-heading-several` (« exercices { $fiscalYears } » avec des noms saisis) et les messages qui disent
  « l'exercice « { $name } » » (24 clés dans fr-CH : familles `fiscal-year-*`, `fiscal-years-checks-*`,
  `error-fiscal-year-*`, `error-later-fiscal-year-closed`, `error-next-fiscal-year-missing`, `opening-balances-*`,
  `reconciliation-cancel-confirm-*`, `error-number-format-unrenderable-*`,
  `journal-entries-reverse-next-year-dialog-body`). **Liste indicative** : le Dev Agent Record en donne le relevé par
  `grep`, pour une issue proposée. Au diff `fb291efc2..HEAD`, l'epic n'a ajouté que trois clés qui contiennent
  « exercice » : les deux traitées ici et `reports-account-info-no-movement`, sans nom.
- **D5 — La garde de la palette (L-1, L-2).** (a) Chaque gamme lue porte ses **onze** nuances (50, 100 … 900, 950) ;
  (b) la palette contient au moins les **vingt-six** gammes de Tailwind 4.2.2 (liste écrite dans le test — une gamme
  **ajoutée** par une version suivante reste admise, une gamme **perdue** rougit) ; (c) l'**ensemble** des noms
  relevés par l'expression large `--color-([a-z0-9-]+)-(\d+)\s*:` égale l'**ensemble** `PALETTE` (comparaison
  d'ensembles, non de nombres) : une gamme que l'expression étroite ne lirait pas rougit. (d) Un cas admis par gamme
  sans cas : `bg-olive-500`, `bg-taupe-50`, `bg-mist-950`.
- **D6 — `AccountInfo.test.ts` (T1, T2).** T1 : le commentaire dit ce que la mutation produit réellement — **établi par
  la mutation jouée** avant d'être écrit. T2 : `render` passe **dans** le `try` (le `finally` démonte ce qui a été
  monté, s'il l'a été).

## Critères d'acceptation

- **AC-1 — Mêmes résultats.** Les tests existants d'`account_summary_e2e.rs` passent sans changement d'assertion ;
  seuls les commentaires qui nomment `max(0, n − 5)` ou « ordre non renversé » sont réécrits.
- **AC-2 — Ordre et égalités.** Test neuf dans `account_summary_e2e.rs`, aide neuve d'écriture à lignes libres (l'aide
  `post` ne fait que deux lignes ; `journal_entries::create` pose `line_order = idx + 1` dans l'ordre des lignes
  données, `journal_entries.rs:169`). Exercice 2026/27, banque (B) et ventes (V), écritures **dans cet ordre de
  création** :

  | Création | Date | Lignes (dans l'ordre) | `line_order` de B |
  |---|---|---|---|
  | A | 2026-04-02 | B D 10, V C 10 | 1 |
  | P | 2026-04-05 | B D 1, V C 6, B D 5 | 1 et 3 |
  | C | 2026-04-06 | V C 20, B D 20 | 2 |
  | D | 2026-04-06 | B D 30, V C 30 | 1 |
  | E | 2026-04-07 | B D 40, V C 40 | 1 |
  | F | 2026-04-01 | B D 99, V C 99 | 1 (créée après E : numéro le plus grand, date la plus ancienne) |
  | G | 2026-04-08 | B D 50, V C 50 | 1 |

  Ordre croissant de B : F, A, P(1), P(5), C, D, E, G — huit lignes ; les cinq derniers coupent **à l'intérieur** de P.
  Assertions : `movementCount` = 8 ; montants rendus `[50, 40, 30, 20, 5]` (écrits en dur) ; `lineId` rendus égaux
  aux cinq derniers `lineId` du **grand livre** du même compte et de la même période (`GET
  /api/v1/reports/general-ledger?accountIds=<B>&from=2026-04-01&to=2026-04-30`, `sections[0].lines[].lineId` ; aide GET
  neuve dans le test), renversés. Descriptions des écritures : leur lettre. Mutations, **toutes sur l'`ORDER BY` de
  `fetch_last_lines`** (la constante `ORDRE_DES_LIGNES` est lue aussi par le grand livre, qui bougerait avec elle) ;
  l'aide rend les cinq **premières** lignes de son ordre, sans décalage ni renversement (D1). Résultat recalculé ligne
  par ligne et assertion qui l'attrape :
  - date seule en `DESC`, les autres clés en `ASC` → `[50, 40, 20, 30, 1]`, montants ;
  - `entry_number` retiré → C (`line_order` 2) avant D (`line_order` 1) → `[50, 40, 20, 30, 5]`, montants ;
  - l'aide garde l'ordre croissant (aucun `ASC` changé en `DESC`) → `[99, 10, 1, 5, 20]`, montants et grand livre ;
  - numéro avant la date → `[50, 99, 40, 30, 20]` (F entre G et E), montants.
  Chaque résultat est **confirmé en jouant la mutation** (T3) avant d'être écrit au Dev Agent Record.
  Angles morts écrits : `line_order` et `jel.id` croissent ensemble dans toute écriture créée par `create`, un
  départage par l'un plutôt que par l'autre n'est pas observable ; la période du résumé tient dans un seul exercice,
  la clé `fiscal_year_id` n'y est pas observable (tenue par les tests du grand livre).
- **AC-3 — L'ordre inverse est l'inverse.** Test unitaire dans `general_ledger.rs` : `ORDRE_DES_LIGNES` porte cinq
  clés, toutes `ASC`, aucune `DESC` ; l'ordre inverse les porte toutes en `DESC`, dans le même ordre de clés.
- **AC-4 — La bulle ne redouble plus.** Vitest `AccountInfo.test.ts` (texte de secours, `i18nMsg` simulé) ; la
  donnée de test d'exercice passe de « 2026 » à « Exercice 2026 » : « Exercice 2026 » du 01.01.2026 au 31.12.2026 →
  « Solde d'ouverture de l'exercice 2026 » ; « Exercice CI 2020-2030 » → « Solde d'ouverture de « Exercice CI
  2020-2030 » », sans « exercice Exercice » ; exercice décalé « Exercice 2025/2026 » (01.07.2025–30.06.2026) →
  « … de l'exercice 2025/2026 ». Le libellé « au { date } » sans exercice est inchangé.
- **AC-5 — L'en-tête ne redouble plus.** `ReportPeriodHeading.test.ts` : la partie d'un exercice au nom saisi
  « Compta TVA » se lit « (partie de « Compta TVA ») » ; « Exercice CI 2020-2030 » ne donne pas « exercice
  Exercice ». Les autres formes sont inchangées.
- **AC-6 — Les catalogues, et non seulement les textes de secours.** Test Vitest neuf (dans `AccountInfo.test.ts`,
  par `catalogueDe` de `i18n-repli-catalogue.ts`) : pour `reports-account-info-opening`,
  `reports-account-info-opening-named` et `reports-nav-heading-part-named`, la valeur fr-CH égale le texte de secours
  du composant, et, dans les quatre locales, aucune valeur des deux clés nommées ne place « exercice »,
  « Geschäftsjahr », « esercizio » ou « fiscal year » devant `{ $name }`. Gardes : `lint-i18n-ownership` PASS ;
  `i18n-entrees-a-variables.test.ts` (variables du secours, de fr-CH et des quatre locales, fournies par l'appel —
  elle tient le renommage `$fiscalYear` → `$years`) ; parité des locales côté Rust ; `sitesTotal` de
  `i18n-keys.test.ts` **recompté par la garde** (valeur lue, non additionnée). Aucun E2E ne lit ces libellés
  (`reports-navigation.spec.ts:483`, `:489` lisent `-fy` et `-part`, inchangées).
- **AC-7 — La palette tenue.** D5 (a) à (d) ; mutations jouées : une gamme retirée de la lecture (filtre
  `.filter((c) => !c.startsWith('olive'))` sur les couleurs lues, `mut-front-2.sh`) → rouge ; expression étroite rendue plus étroite (`[a-m]+`) → rouge.
- **AC-8 — Le test d'`AccountInfo` dit vrai.** D6 ; la mutation T1 jouée, son effet observé et cité au Dev Agent
  Record.

## Tâches

- [x] T1 — Rust : `fetch_last_lines`, commentaires et test d'AC-3 (`general_ledger.rs`) ; `account_summary.rs` (D1,
  doc du module) ; test d'AC-2 et commentaires d'AC-1 (`account_summary_e2e.rs`).
- [x] T2 — Frontend : `AccountInfo.svelte` (D2) ; `ReportPeriodHeading.svelte` (texte de secours, D3) ; catalogues
  (D2, D3) ; `AccountInfo.test.ts` (AC-4, AC-6, D6) ; `ReportPeriodHeading.test.ts` (AC-5) ; `link-class.test.ts`
  (D5) ; `sitesTotal`.
- [x] T3 — Mutations (AC-2, AC-7, AC-8), journal dans `kesh-gate-logs/epic-74/74-6/`.
- [x] T4 — Gates : fmt, clippy ; nextest ciblé puis complet (dev2) ; frontend (`check`, `lint-i18n-ownership`,
  `test:unit`, `build`) ; E2E partiel `account-info*`, `reports*`, `account-links*` (dev2).
- [x] T5 — Recette visuelle : capture de la bulle d'un exercice au nom par défaut et d'un exercice au nom saisi
  (thème clair), hors dépôt.

## Dev Notes

- Le manuel (`user-manual.tex:178-198`, la bulle ; `:4656-4658`, l'en-tête) ne cite ni le libellé de la bulle ni la
  forme nommée de l'en-tête : rien à changer. `docs/api-external.md` (`:628-645`) : la réponse ne change pas.
- Fichiers : `general_ledger.rs`, `account_summary.rs`, `account_summary_e2e.rs`, `AccountInfo.svelte`,
  `AccountInfo.test.ts`, `ReportPeriodHeading.svelte`, `ReportPeriodHeading.test.ts`, `link-class.test.ts`,
  `i18n-keys.test.ts`, quatre `messages.ftl` — tous déjà touchés par l'epic.
- Base de test : dev2 (3307) seulement ; cible cargo du worktree.

### Notes de version (pour le CHANGELOG, assemblé à la release)

- *Corrigé* — La bulle d'information d'un compte dit « Solde d'ouverture de l'exercice 2026 », non plus
  « … de l'exercice Exercice 2026 » ; un exercice au nom saisi y est nommé entre guillemets, comme la partie d'un
  exercice dans l'en-tête d'un rapport, qui ne redouble plus le mot non plus.
- *Modifié* — La bulle lit les cinq derniers mouvements d'un compte sans trier toute la période (tri borné à cinq ;
  même réponse).

### References

- `_bmad-output/implementation-artifacts/74-4a-bulle-compte-donnees-et-rapports.md` (Change Log, revues P1 et P5).
- `_bmad-output/implementation-artifacts/74-5-lot-rapports-frontend.md` (Change Log, revue P6).

## Change Log

- 2026-12-03 — Gates de story verts (Dev Agent Record), recette visuelle faite ; statut `done`.
- 2026-12-03 — Revue de code P2 (ciblée sur `30b8be560`, `74-6-solde-dette-epic-review-prompt-p2-ciblee.md`) :
  0/0/0/2. **Boucle de revue de code terminée** (P1 complète 0/0/0/3 → P2 ciblée 0/0/0/2 ; deux modèles, aucune passe
  au petit modèle). L2 corrigé dans la fiche (filtre de la mutation `olive` cité tel que joué). L1 laissé, avec motif :
  le commentaire du point (c) de `link-class.test.ts` généralise à « toute mutation de l'expression étroite » ce qui
  n'est joué que pour `[a-m]+` et lu au code pour la palette 4.2.2 — exact au code, sans effet sur la garde ; le
  corriger rouvrirait la boucle et les gates pour un commentaire.
- 2026-12-03 — Revue de code P1 (complète, `74-6-solde-dette-epic-review-prompt-p1.md`, base `3b365ee86`, tête
  `955db3259`) : 0/0/0/3. LOW corrigés en un lot (tests et registre, aucune ligne de production) : L1 (commentaire du
  point (c) de la garde de la palette : la mutation `[a-m]+` rattachée à (b), angle mort de (c) écrit), L2 (doc du
  test d'AC-3 : mutation jouée et mutation lue distinguées), L3 (`sprint-status.yaml` à `review`). Prochaine : passe
  ciblée sur ce lot.
- 2026-12-03 — Développement (`2f713c9c0`, `e3390c33c`) : D1 à D6 ; mutations jouées (Dev Agent Record) ; gates
  de story lancés ; statut `review`.
- 2026-12-03 — Validation P4 (ciblée, même prompt, diff `8f8d2a63c..a2e297104`) : 0/0/0/1. LOW L1 (citation
  `:182` → `:187`) corrigé. **Boucle de validation terminée** (P1 complète 0/0/4/7 → P2 complète 0/0/1/4 → P3 ciblée
  0/0/2/1 retenus → P4 ciblée 0/0/0/1 ; deux modèles alternés aux passes complètes, petit modèle à la P3 ciblée
  seulement). Statut : développement.
- 2026-12-03 — Validation P2 (complète, même prompt) : 0/0/1/4. Remédié : M1 (résultat de la mutation « date seule
  en `DESC` » recalculé, `[50, 40, 20, 30, 1]` ; mutations portées sur l'aide, non sur la constante) ; LOW L1 (« F entre
  G et E »), L2 (angle mort `fiscal_year_id`), L3 (aide GET du grand livre, descriptions), L4 (phrase « Story »).
  Prochaine : validation P3 ciblée.
- 2026-12-03 — Validation P3 (ciblée, `74-6-solde-dette-epic-validation-prompt-p3-ciblee.md`) : rendue 0/0/3/1 ;
  après vérification au code, 0/0/2/1 retenus. M1 réfuté : le recalcul de la lentille applique le décalage et le
  renversement de l'ancien code (`account_summary.rs:164`, `:187` — « `:182` » corrigé à la P4, citation fausse à sa date), que D1 supprime ; sur l'aide neuve (cinq
  premières lignes de l'ordre muté), « date seule en `DESC` » rend bien `[50, 40, 20, 30, 1]`. Retenus : M2 (libellé
  « ordre croissant gardé » ambigu, précisé : mutation de l'`ORDER BY` de l'aide, sans décalage ni renversement),
  M3 (l'entrée P1 du Change Log avait perdu « Prochaine : validation P2 » à la remédiation P2 : rétablie), L1
  (phrase « Story »). Prochaine : validation P4 ciblée.
- 2026-12-03 — Validation P1 (complète, `74-6-solde-dette-epic-validation-prompt-p1.md`) : 0/0/4/7. Remédié : M1 (jeu
  d'AC-2 écrit ligne par ligne, mutations et assertion qui les attrape, angle mort `line_order`/`jel.id`), M2
  (`ReportPeriodHeading.svelte` aux tâches et aux fichiers), M3 (AC-6 lit les catalogues), M4 (inventaire de la dette
  de l'epic et décompte des six éléments) ; LOW L1 (coût : tri borné), L2 (commentaires de `general_ledger.rs`), L3
  (données de test), L4 (D4 complétée, liste indicative), L5 (expression large et comparaison d'ensembles), L6
  (citations), L7 (garde des variables nommée). Prochaine : validation P2.
- 2026-12-03 — Fiche créée (autonomie).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (autonomie), contexte de la story.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-74/74-6/` : `clippy-1.log`, `cible-1.log`, `vitest-cible-2.log`,
`mut-front.log`, `mut-rust.log`, gates finaux (`nextest-complet.log`, `front.log`, `e2e-partiel.log`,
`gates-resume.log`).

### Completion Notes List

- **Point 1 (D1)** : `fetch_last_lines` et `ordre_inverse_des_lignes` dans `general_ledger.rs` ; les colonnes communes
  à `fetch_lines` et à la nouvelle aide extraites en `COLONNES_DES_LIGNES` (DRY : texte identique, la requête de
  `fetch_lines` ne change pas d'un caractère hors espaces de mise en page) ; `account_summary::generate` sans `offset`
  ni `reverse()` ; doc du module (« Une seule règle », « Coût ») et commentaires de `LIGNES_DU_COMPTE` et
  d'`ORDRE_DES_LIGNES` mis à jour. Tests existants d'`account_summary_e2e.rs` inchangés hors deux commentaires (AC-1).
- **AC-2** : test `ac2_ordre_et_egalites_comme_le_grand_livre`, aide `post_lines`. Mutations de l'`ORDER BY` de
  `fetch_last_lines`, toutes **rouges**, résultats observés égaux à ceux de la fiche (`mut-rust.log`) : date seule en
  `DESC` → `[50, 40, 20, 30, 1]` ; `entry_number` retiré → `[50, 40, 20, 30, 5]` ; croissant gardé → `[99, 10, 1, 5,
  20]` ; numéro avant la date → `[50, 99, 40, 30, 20]`. Le test existant `ac2_les_cinq_derniers_du_plus_recent`
  rougit aussi sous « croissant gardé ».
- **AC-3** : `ordre_inverse_est_l_inverse` ; mutation « remplacement limité à la première clé » (`replacen(…, 1)`)
  rouge ; « une clé `DESC` ajoutée à `ORDRE_DES_LIGNES` » lue au code, non jouée (écrit au test).
- **Point 2 (D2, D3)** : `AccountInfo.svelte` réutilise `nomParDefaut` et `anneesDe` de `fiscal-year-menu.ts` ; trois
  branches (sans exercice, nom par défaut, nom saisi) ; `reports-account-info-opening` passe à `$years`,
  `reports-account-info-opening-named` neuve ; `reports-nav-heading-part-named` sans « exercice » (catalogues et
  secours de `ReportPeriodHeading.svelte`) ; quatre locales. `sitesTotal` 4139 → **4140**, valeur relevée par la
  garde (`expected 4140 to be 4139`, `vitest-cible-1.log`).
- **AC-4, AC-5, AC-6** : mutations rouges (`mut-front.log`) — condition `nomParDefaut` retirée ; nom saisi rendu par
  la clé des années ; catalogue de-CH « Teil des Geschäftsjahres » ; catalogue fr-CH « de l'exercice « … » » ; secours
  de l'en-tête rétabli.
- **Point 3 (D5)** : `link-class.test.ts` — gammes, onze nuances, ensemble large égal à `PALETTE`, cas `olive`,
  `taupe`, `mist`. Mutations rouges : gamme `olive` filtrée de la lecture ; expression étroite `[a-m]+` — toutes deux
  attrapées par (b) ; (c) n'est observable seul que sur une gamme ou une nuance hors de la liste de la 4.2.2 (angle
  mort de mutation, écrit au test).
- **Point 4 (D6)** : T2 — `render` dans le `try`, `unmount?.()` au `finally`. T1 — mutation `:disabled` retiré jouée
  : le test rougit avec `expected <button …> to be <input>` — le focus revient au bouton « i » par le repli, non au
  champ désactivé ; commentaire réécrit en ce sens.
- **D4, restes listés (pour une issue proposée)** : relevé `grep -nE "exercice « \{ ?\$|l’exercice \{|l'exercice \{"
  crates/kesh-i18n/locales/fr-CH/messages.ftl` au commit de développement : clés antérieures à l'epic
  `error-number-format-unrenderable-too-long`, `-brace`, `-duplicate`, `journal-entries-reverse-next-year-dialog-body`,
  `error-later-fiscal-year-closed`, `reconciliation-cancel-confirm-entry`, `-invoice`, `-supplier-invoice`, `-group`,
  `-group-supplier`, `fiscal-year-out-of-order-warning`, `fiscal-year-close-confirmation-body`,
  `fiscal-year-reopen-confirmation-body`, `fiscal-year-reopen-blocked-later-closed`,
  `fiscal-year-close-blocked-earlier-open`, `fiscal-years-checks-k1-attention`, `error-fiscal-year-close-earlier-open`,
  `error-next-fiscal-year-missing`, `error-fiscal-year-create-later-closed`,
  `error-fiscal-year-create-later-mono-currency`, `opening-balances-locked-first-year-closed`,
  `opening-balances-complete-date-opening`, `opening-balances-complete-date-today`, et `reports-nav-heading-several`.
- Gates ciblés : fmt et clippy du workspace verts ; nextest `account_summary_e2e` et `kesh-report` sur dev2 **342/342**
  (`cible-1.log`) ; Vitest ciblé (huit fichiers) **84/84** (`vitest-cible-2.log`).
- **Gates de story**, au dernier commit de code (`30b8be560`, gates lancés à `d41eb3371`, qui n'y ajoute qu'un prompt) :
  nextest du workspace sur dev2, base de la story recréée, profil `ci` : **7341 passés, 20 ignorés**
  (`nextest-complet.log`) ; frontend : `check` 0 erreur, `lint-i18n-ownership` PASS, `test:unit` **379 fichiers, 6669
  tests**, `build` vert (`front.log`) ; E2E partiel (13 specs : `account-info*`, `reports*`, `account-links*`) sur dev2 :
  **66 passés, 0 échec** (`e2e-partiel.log`). E2E complet et `gate-ci.sh` : à la fin de l'epic.
- **Recette visuelle** (thème clair, hors dépôt, `captures/`) : bulle d'un exercice au nom par défaut (« Solde
  d'ouverture de l'exercice 2020/2030 »), au nom saisi (« Solde d'ouverture de « Exercice CI 2020-2030 » »), en-tête
  « (partie de « Exercice CI 2020-2030 ») ».

### File List

- `crates/kesh-report/src/general_ledger.rs`, `crates/kesh-report/src/account_summary.rs`
- `crates/kesh-api/tests/account_summary_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,en-CH,it-CH}/messages.ftl`
- `frontend/src/lib/features/reports/AccountInfo.svelte`, `AccountInfo.test.ts`, `ReportPeriodHeading.svelte`,
  `ReportPeriodHeading.test.ts`
- `frontend/src/lib/shared/navigation/link-class.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts`
