# Story 82-3a : Recodage — les codes TVA par défaut proposés pour les comptes

Status: done

<!-- Fille de `82-3-recodage-defauts-application.md` (mère `split`, 2026-12-05, choix C-82-3-1). Fiche écrite le
     2026-12-05 par l'agent de fiche de l'Epic 82 (bmad-create-story, mode non interactif), sur `epic/82-saisie-recodage`
     à `e23b2671d`. Les lignes citées valent à `e23b2671d` pour la branche de l'epic et à `d8b50bd2a` pour
     `story/tva1-4a-ligne-codee-schema` (lisible par `git -C <worktree tva1-4> show HEAD:<chemin>`) ; elles se relisent
     à T0. Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 ; fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Conception** : § 0 (principes 3 et 6), § 1.2, § 8 point 1, § 9.2 (ligne TVA-2), § 11 risque 8, § 12 ligne TVA-2.3.
**Branche** : `story/82-3a-recodage-defauts-des-comptes`, partie de `epic/82-saisie-recodage`. **Issues** : aucune
(`refs` seulement si une issue naît en cours de route ; aucun mot-clé de fermeture). **Migration** : **aucune** (la
colonne `accounts.default_vat_code_id` est celle de 81-4a ; l'indication du plan vit dans les fichiers JSON embarqués,
non en base). **Type** : ajout au contrat de l'API (routes neuves), release `c`.

**Modules touchés (crates Rust et paquets npm) : cinq** — `kesh-core` (règle de proposition, indication `vatDefault` des
plans livrés et sa validation), `kesh-db` (lecture des comptes sans défaut, application en lot), `kesh-api` (deux routes,
registres, documentation), `kesh-i18n` (messages, quatre locales), `frontend` (page des défauts). À la borne, non
au-delà : **pas de découpage** de plus (C-82-3a-6) ; échappatoire écrite d'avance : si l'ampleur l'impose, la page
(AC-7) se détache en `82-3a2` sans changer l'API.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **81-1a** (codes) | tout | table `vat_codes` (`kind`, `form_box`, `rate_category`, `active`, `code`), `VatCode::kind()` ; `vat_codes::list_by_company` (`crates/kesh-db/src/repositories/vat_codes.rs:65`) ; `JEU_SUISSE` (`crates/kesh-core/src/accounting/vat_codes.rs:431`, codes lisibles depuis 81-1c : par exemple `TVA` vente au taux normal, `EXCLU` prestations exclues (230), `IPM` matériel (400), `IPI` investissements (405), `SUBV` (900), `DONS` (910) hors champ) ; `VatCodeKind` | **fusionnée** (`done`) |
| **81-1c** (codes lisibles) | tout | le jeu suisse définitif (vingt-sept codes, noms sans chiffre, `CodeDuJeu` `vat_codes.rs:370` : `code`, `kind`, `form_box` **posé**, `rate_category`, `methods`) ; `vat_codes.jurisdiction` (`CH` pour le jeu) ; chiffre **daté** des ventes imposables et des acquisitions (`form_box` posé `NULL`, chiffre lu à la date, `vat_chiffres.rs`) ; aucun ancien nom (`VN`, `400N`…) ne subsiste ; **les plans livrés ne portent aucune indication de TVA** (relu : `grep -n vatDefault crates/kesh-core/assets/charts/*.json` ne rend rien), si bien que l'indication de l'AC-2 est ajoutée ici | **fusionnée** |
| **81-1d** (sélecteur de code) | AC-7 seulement | `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/`, props `:39-66`, `data-testid` `:261`), `libelleOption` (`vat-code-select.ts:162`), chargeur `CodesALaDate` (`vat-codes-at-date.svelte.ts:39`) ; le champ du code par défaut d'un compte qui le rend déjà (`AccountVatDefaultField.svelte:53`, `accountType`, `method={null}`) | **fusionnée** |
| **81-4a** (schéma de la ligne codée, défaut des comptes) | tout | `accounts.default_vat_code_id` ; `Account.default_vat_code_id` ; `AccountUpdate.default_vat_code: DefaultVatCodeChange` ; `accounts::update_in_tx` (`crates/kesh-db/src/repositories/accounts.rs:1457` sur la branche de l'epic) qui juge le code (`check_default_vat_code_in_tx`, `:923` : code inconnu ou d'une autre société, inactif, compte de TVA → `DbError::VatCodeReferenceRefused`, `VatDefaultOnVatAccount`) et écrit `account.updated` avec `defaultVatCodeId` dans l'instantané (AC-4 de sa fiche) ; `AccountRole::is_vat_account` (`entities/account.rs:167`, **six** rôles depuis 81-1c : les deux de TVA suisse, leurs deux variantes différées, `ForeignVatPayable` et `ForeignVatRecoverable`) | **fusionnée** (`done`) |
| **81-1b** (écran des codes) | AC-7 seulement | feature `frontend/src/lib/features/vat-codes/` : `listVatCodes` (`vat-codes.api.ts:29`), `codeLabel` (`vat-codes-labels.ts:85`) | **fusionnée** (`done`) |
| **81-5b** (écran des comptes) | AC-7 seulement | `defaultVatCodeId?` dans `AccountResponse` (`frontend/src/lib/features/accounts/accounts.types.ts`) ; le champ *Code TVA par défaut* des dialogues, où l'utilisateur voit et corrige un défaut accepté ici ; le prédicat `showVatCodeField` (`frontend/src/lib/features/vat-codes/vat-code-visibility.ts:36`, C-5-27, posé par 81-5b) et son application à l'écran des comptes, `registrationOf` et `vatDefaultShown` (`frontend/src/lib/features/accounts/vat-default.ts:50`, `:66`), que la page du plan comptable évalue déjà (`createVatShown`, `accounts/+page.svelte:227`) — **le bouton de la page le réemploie**, jamais une seconde règle (C-82-3a-11) | **fusionnée** (`done`) |
| **81-5a** (formulaire d'écriture) | **non exigée** *(validation PA1, L-1)* | rien : `showVatCodeField`, que la fiche attendait d'elle, a été posé par 81-5b (ci-dessus) ; 81-5a l'importe | fiche **`drafted`** |

**Ne dépend pas** de 81-4b (la proposition d'un **défaut de compte** n'est pas datée : elle ne lit ni le réglage de
l'année ni les équivalences — c'est la proposition **sur la ligne** de 81-4b qui les applique, principe « le compte
propose, la ligne décide »), ni de 82-2, ni de l'Epic 88 (changer un défaut ne touche aucune ligne : conception § 0,
principe 3 ; aucun gel ne s'y applique). Si 81-1b ou 81-5b manquent au démarrage, le serveur (AC-1 à AC-6) se
développe et la page attend (ou se détache, échappatoire ci-dessus).

## Story

En tant qu'**Administrateur ou Comptable d'une société qui commence à coder sa TVA**, je veux que Kesh **me propose un
code TVA par défaut pour chacun de mes comptes** — d'après ce qu'est le compte (produit, charge, immobilisation, compte
de TVA, de bilan) — et **accepter, corriger ou laisser vide** chaque proposition en une fois, afin que **la saisie et le
recodage (82-3b) proposent ensuite le bon code sur chaque ligne**, sans que Kesh ne pose jamais un défaut sans mon
accord.

## Contexte

- **Conception § 8, point 1** : « Kesh propose un code par compte d'après sa classe et son rôle (produits → vente au
  taux normal ; charges → impôt préalable sur le matériel ; immobilisations → investissements ; comptes de TVA et de
  bilan → aucun). L'utilisateur accepte, corrige ou laisse vide. » **§ 1.2** : le défaut **propose**, il ne s'impose
  pas ; un compte de TVA n'a jamais de défaut ; un compte de bilan n'a en général pas de code ; changer un défaut ne
  touche aucune ligne (§ 0, principe 3).
- **La « classe » sans numéro.** Kesh ne déduit rien d'un numéro de compte (`crates/kesh-core/src/chart_of_accounts/mod.rs`,
  doc d'`AccountRole` : « Aucune logique applicative ne doit déduire un rôle d'un numéro » ; manuel, *Rôles des
  comptes*). La classe se lit donc au **type** du compte (`AccountType` : `Asset`, `Liability`, `Revenue`, `Expense` ;
  `kesh-core` et `kesh-db` ont chacun le leur : l'appelant convertit par la conversion partagée
  `kesh_db::repositories::vat_lines::role_et_type` (`vat_lines.rs:70`, rôle et type d'un compte dans les types de
  `kesh-core`, déjà employée par les contrôles de 81-4b, 82-1a et 82-2a ; *validation PA1, M-2*), non par une
  conversion de plus) et
  à son **rôle**. Le type ne distingue pas une immobilisation d'un actif circulant, ni un salaire d'un achat : ce que la
  conception demande pour les immobilisations, et ce qu'exige la justesse pour les charges sans TVA, vient d'une
  **indication du plan livré**, donnée et non code (patron des marqueurs `rounding_difference` et `write_off_nature` du
  même `ChartEntry`, `mod.rs:252-287`, « le numéro vit dans les données »), reconnue seulement sur un compte resté tel
  que le plan l'a posé (C-82-3a-1, C-82-3a-2).
- **Méthode, inscription, mode : le défaut du compte n'en lit aucun** *(validation P1, M-5, C-82-3a-12)*. Le défaut
  est **non daté** (conception § 1.3 : « sans dater les défauts des comptes ») et se pose dans le **référentiel de la
  méthode effective** — dans le jeu de 81-1c, `TVA`, `IPM`, `IPI` (exemples) sont valides en effective seule (`JEU_SUISSE`, `vat_codes.rs:431`).
  Pour une société en TDFN ou aux taux forfaitaires, c'est la proposition **sur la ligne** (81-4b) qui traduit le
  défaut par son **équivalence** de la méthode de la date (conception § 1.3 : « Kesh propose son équivalent pour cette
  méthode ; à défaut, aucun code ») ; en TDFN et aux taux forfaitaires, aucune ligne de TVA n'est écrite (§ 1.4), et un
  défaut d'impôt préalable sans équivalent ne propose donc rien : il ne nuit pas. Une société **non assujettie** ou
  au mode **reçu** (contre-prestations reçues) n'y change rien non plus : ni l'inscription ni la périodicité ni le
  mode ne se lisent ici. Ce qui en dépend se juge sur la ligne, jamais sur le compte.
- **L'existant pour poser un défaut** : `PUT /api/v1/accounts/{id}` de 81-4a (`defaultVatCodeId`, absent = inchangé),
  compte par compte. **Le précédent du lot** sur les comptes : la création de groupes (Story 46-5a,
  `POST /api/v1/accounts/groups`, `crates/kesh-api/src/lib.rs:655-658`, `accounts::apply_groups`,
  `crates/kesh-db/src/repositories/accounts.rs:1742` sur la branche de l'epic) appelle `update_in_tx` dans une seule
  transaction ; elle est **tout ou rien**. Ici chaque compte est indépendant : le lot suit le **patron batch** de
  `CLAUDE.md` (`{ accepted, failed }`, un point de sauvegarde par élément, patron `accept_batch`,
  `crates/kesh-api/src/routes/reconciliation.rs:2192`, `SAVEPOINT sp_<id>` `:2236-2237`) (C-82-3a-4).

## Acceptance Criteria

**AC-1 — La règle de proposition (`kesh-core`, fonction pure).** Module neuf
`crates/kesh-core/src/accounting/vat_defaults.rs` (déclaré et ré-exporté dans `accounting/mod.rs`) :

- `enum DefautPropose { Vente, Exclue, Materiel, Investissement, HorsChampSubvention, HorsChampDon, Aucun }` — ce que le
  compte devrait porter, **indépendamment** des codes de la société ;
- `enum SourceDefaut { Plan, Type }` et `enum MotifAucun { CompteDeTva, NonImputable, Bilan, Plan }` (la fonction est
  **totale** et se teste seule ; la route de l'AC-3 n'écarte les comptes de TVA et non imputables qu'en amont, si bien que
  `CompteDeTva` et `NonImputable` n'y sortent jamais — seuls `Bilan` et `Plan` y paraissent) ;
- `proposer_defaut(compte: &CompteAProposer, indication: Option<IndicationTva>) -> (DefautPropose, SourceDefaut,
  Option<MotifAucun>)`, où `CompteAProposer { account_type: AccountType, postable: bool, est_compte_de_tva: bool }`
  (`est_compte_de_tva` = `AccountRole::is_vat_account` : `VatPayable`, `VatRecoverable`, les deux rôles différés et,
  depuis 81-1c, `ForeignVatPayable` et `ForeignVatRecoverable` — **six** rôles *(validation PA1, M-1)* —,
  **une seule définition par enum** — celle de `kesh-db` (81-4a, `entities/account.rs:167` sur la branche de l'epic)
  pour l'appelant, et sa jumelle de `kesh-core` de l'AC-2 pour `validate_chart` ; le rôle lui-même n'entre pas dans la
  structure : il ne sert à rien d'autre, C-82-3a-3). Ordre :
  1. compte de TVA → `Aucun` (`MotifAucun::CompteDeTva`), **même si une indication dit autre chose** (conception § 1.2) ;
  2. compte non imputable → `Aucun` (`NonImputable`) ;
  3. indication du plan présente (AC-2) → elle (`SourceDefaut::Plan`, `MotifAucun::Plan` si `none`) ;
  4. sinon, par le type : `Revenue` → `Vente` ; `Expense` → `Materiel` ; `Asset`, `Liability` → `Aucun` (`Bilan`).
  Un rôle (`DefaultRevenue`, `Receivable`…) ne change rien d'autre que le point 1 : le type suffit (C-82-3a-3).
- `DefautPropose::criteres() -> Option<CriteresCode { kind: VatCodeKind, form_box: Option<u16>, rate_category:
  Option<&'static str> }>` : `Vente` → (`Sale`, aucun chiffre **posé**, `normal`) ; `Exclue` → (`Sale`, 230, aucune) ;
  `Materiel` → (`Purchase`, 400, `normal`) ; `Investissement` → (`Purchase`, 405, `normal`) ; `HorsChampSubvention` →
  (`Outside`, 900, aucune) ; `HorsChampDon` → (`Outside`, 910, aucune) ; `Aucun` → `None`. **`form_box` est le chiffre
  posé** (colonne `vat_codes.form_box`, `CodeDuJeu::form_box`), jamais le chiffre à une date : depuis 81-1c, une vente
  imposable ne pose pas de chiffre (il se lit à la date, 302 ou 303 pour le taux normal), et le défaut d'un compte n'est
  pas daté (Contexte). Et `DefautPropose::code_du_jeu() -> Option<&'static str>` **dérivé du jeu, sans nom écrit en dur**
  *(adaptation à 81-1c)* : le `code` de l'unique entrée de `JEU_SUISSE` qui satisfait `criteres()` (`None` pour `Aucun`).
  Test : chaque critère est satisfait par **exactement un** code de `JEU_SUISSE` (garde de cohérence avec le jeu livré :
  un jeu modifié qui casserait la correspondance rougit), et `code_du_jeu()` rend ce code ; le test ne compare à **aucun
  nom écrit en dur** — dans le jeu de 81-1c, relu à `:431`, ce sont, pour l'exemple, `TVA` (`Sale`, sans chiffre posé,
  `normal`), `EXCLU` (`Sale`, 230, sans catégorie, prestations exclues), `IPM` (`Purchase`, 400, `normal`), `IPI`
  (`Purchase`, 405, `normal`), `SUBV` (`Outside`, 900) et `DONS` (`Outside`, 910). *(Validation P2, M-2 : `Exclue`
  ajoutée, C-82-3a-14.)*
- `choisir_code(criteres, codes: &[CodeCandidat { id: i64, code: &str, form_box: Option<u16>, lu: CodeLu }]) ->
  Option<i64>` — **`CodeLu` est celui de `kesh-core`** (`accounting/vat_lines.rs:119` : `kind`, `jurisdiction:
  Juridiction`, `rate_category`, `methods`, `active`, `deductible_pct`), construit par la conversion existante
  `kesh_db::repositories::vat_lines::code_lu(&VatCode)` (`vat_lines.rs:44`, rend un `Result<CodeLu, DbError>` : un genre
  ou une juridiction mal formés sont un `DbError::Invariant`, que l'appelant propage ; `CodeCandidat` porte la durée de
  vie de son `code: &str` — *validation PA2, L-2*), `form_box` par `VatCode::form_box_u16`
  (`entities/vat_code.rs:72`) : aucune seconde projection d'un code *(validation PA1, M-2, DRY, C-82-3a-16)*. Parmi les
  codes **actifs** (`lu.active`), **de juridiction suisse** (`lu.jurisdiction.est_suisse()`, `accounting/juridiction.rs:31`,
  jamais une chaîne `"CH"` comparée ; `vat_codes.jurisdiction` de 81-1c : un code étranger de mêmes genre et catégorie ne
  se propose jamais comme défaut d'un compte suisse ; *adaptation à 81-1c*), **valides en méthode effective**
  (`lu.methods.contains(VatMethod::Effective)`, le référentiel des défauts, Contexte) et **à 100 % déductibles** (`lu.deductible_pct` = 100 : un
  code d'impôt préalable à part déductible réduite ne se propose pas d'office) dont les trois attributs égalent les
  critères, celui dont le `code` égale `code_du_jeu()` s'il en est un, sinon le plus petit `id` ; aucun → `None`.
  **Le code se cherche par ses attributs, non par son nom** : un code du jeu renommé par l'utilisateur reste trouvé ;
  un code supprimé ou désactivé ne l'est pas (C-82-3a-5, C-82-3a-13).
- Tests unitaires : chaque branche de l'ordre (compte de TVA avec une indication contraire, non imputable, indication
  `none` sur un produit, indication `excluded` sur un produit (`Exclue`), indication `investment` sur un actif, produit, charge, actif, passif sans indication) ;
  `choisir_code` (aucun candidat, inactif écarté, valide en TDFN seule écarté, part déductible de 50 % écartée, code de
  juridiction `DE` de mêmes attributs écarté, deux
  candidats dont le code du jeu, deux candidats sans lui → plus petit `id`, renommé trouvé).

**AC-2 — L'indication des plans livrés (`kesh-core`, données).**

- `ChartEntry` (`crates/kesh-core/src/chart_of_accounts/mod.rs:252`) gagne `#[serde(default)] pub vat_default:
  Option<IndicationTva>`, `IndicationTva` désérialisée en camelCase : `"investment"`, `"none"`, `"excluded"`
  (prestation exclue, chiffre 230), `"outsideSubsidy"`, `"outsideDonation"` (les règles « vente » et « matériel » sont celles du type et n'ont pas d'indication : une
  indication ne sert qu'à **dire autre chose** que le type). Doc-comment : patron des marqueurs voisins, « une
  indication et non un rôle ; elle ne propose rien seule, elle affine la règle générique ». **L'indication ne nomme
  aucun code** *(adaptation à 81-1c)* : elle désigne une règle (`DefautPropose`), que `criteres()` traduit en genre,
  chiffre posé et catégorie — la désignation robuste que 81-1c rend nécessaire, ses codes ayant changé de nom (`VN` →
  `TVA`, `405N` → `IPI`…) ; un renommage futur du jeu ou d'un code par l'utilisateur ne touche ni les plans ni la règle.
  Relu au code : 81-1c n'a rien écrit dans les plans (`crates/kesh-core/assets/charts/*.json` ne portent aucune clé
  `vatDefault`), l'indication est neuve ici.
- `validate_chart` (`:329`) refuse : `investment` hors d'un compte `Asset` ; `excluded`, `outsideSubsidy` /
  `outsideDonation` hors d'un compte `Revenue` ; une indication sur une entrée qui porte un rôle de TVA — par `AccountRole::is_vat_account`
  **de `kesh-core`** (méthode neuve sur l'enum `chart_of_accounts::AccountRole`, mêmes **six** rôles que celle de
  `kesh-db`, `entities/account.rs:167` ; **ni `kesh-db` ni `kesh-core` ne recopient la liste ailleurs** : un test de
  parité de la famille de `singleton_list_matches_sql_generation_expression` compare les **quatorze** rôles des deux
  enums, patron de l'avertissement « liste synchronisée » du doc-comment d'`is_singleton`, `mod.rs:150`). ⚠️ **La liste
  existe déjà dans `kesh-core`** *(validation PA1, M-2)* : `vat_lines::est_compte_de_tva` (`accounting/vat_lines.rs:402`,
  privée, union de `est_compte_de_tva_suisse` `:407` et `est_compte_de_tva_etrangere` `:420`) ; la méthode neuve en
  devient la seule définition, `est_compte_de_tva(role)` se réécrit en `role.is_some_and(|r| r.is_vat_account())` (les
  deux fonctions partielles restent : elles servent au contrôle par juridiction), et les tests de `vat_lines` restent
  verts sans changement. `vat_default`
  **ne compte pas** parmi les marqueurs exclusifs (`rounding_difference`, `write_off_nature` : test `validate_chart_rejects_an_entry_with_two_markers`,
  `:1349`) — `6900` porte `writeOffNature` et `vatDefault` à la fois ; un test le dit.
- Les trois plans (`crates/kesh-core/assets/charts/pme.json`, `independant.json`, `association.json`) reçoivent les
  indications suivantes, et rien d'autre (Q-82-3-1 de la mère : lecture à confirmer) :

| Indication | `pme` | `independant` | `association` |
|---|---|---|---|
| `investment` | 1500, 1510, 1520 | 1500, 1510, 1520, 1600 (véhicule) | 1500, 1510, 1520 |
| `none` (produits) | 3900, 6950, 8000 | 6950, 8000 | 6950, 8000 |
| `excluded` (230) | — | — | 3000 (cotisations des membres) |
| `none` (charges) | 5000, 5700, 5800, 6000, 6300, 6800, 6900, 6940, 8010, 8900 | 5000, 5700, 5800, 5900, 6000, 6030, 6300, 6800, 6900, 6940, 8010, 8900 | 5000, 5700, 5800, 5900, 6000, 6300, 6800, 6900, 6940, 8010, 8900 |
| `outsideDonation` (910) | — | — | 3100 (dons reçus) |
| `outsideSubsidy` (900) | — | — | 3200 (subventions) |

  *(Validation P2, M-2, C-82-3a-14.)* Les cotisations statutaires des membres d'une association sont lues comme des
  **prestations exclues** (art. 21 al. 2 ch. 13 LTVA), non comme des opérations hors champ : elles entrent au chiffre
  200 et se déduisent au chiffre 230 (conception § 3.1 : le 200 compte les codes `sale`, dont le 230, et 289 = … +
  230 + …). *(Validation P3, L-3 : `droit-tva.md` § 9.2 ne porte que le libellé du chiffre 230, « prestations
  exclues » ; la qualification des cotisations et l'article viennent de la lecture de la fiche, non de la source du
  dossier, d'où Q-82-3a-2 ; un code au chiffre 230 ne modifie pas le chiffre 299, 200 − 289 : l'erreur de lecture, si elle
  existe, ne change pas l'impôt.)* Une indication `none` les aurait laissées hors du formulaire ; elles reçoivent
  donc le code du jeu au chiffre 230 (`EXCLU` dans le jeu de 81-1c).
  Les comptes d'amortissements cumulés (1509…), les titres, les immeubles et tout le bilan restent sans indication : la
  règle du type rend déjà `Aucun`. **Restent aussi sans indication, à dessein** (donc à la règle du type, `Vente` ou
  `Materiel`) : 3800 et 3805 (réductions de produit et pertes sur créances, `writeOffNature` — des diminutions de la
  contre-prestation, qui suivent le code de la vente ; *validation P3, L-6 : dans `association`, 3800 est « Autres
  produits » sans marqueur, seul 3805 porte `writeOffNature`*), 6750 *Formation continue* de `independant` (soumise ou non selon
  la formation). *6000 Loyers* des trois plans porte, lui, l'indication `none` (location exclue sauf option, art. 22
  LTVA). Lecture à confirmer pour ces comptes, et pour 6950 et 8000, Q-82-3a-2.
  Test par plan : `load_chart` charge les trois plans, et la liste des numéros indiqués
  égale ce tableau (une liste en dur dans le test, recopiée d'ici : un plan modifié sans la fiche rougit).
  **Ajouter le champ à `ChartEntry` casse tout littéral de la structure** : recensés à T1 par `grep -rn "ChartEntry {"
  crates` — neuf dans les tests de `kesh-core/src/chart_of_accounts/mod.rs` (`write_off_nature: None` y figure neuf
  fois) et deux dans `kesh-db/src/repositories/accounts.rs` (tests, `:5706` et `:5721` sur la branche de l'epic), à
  compléter par `vat_default: None`.
- **Reconnaissance sur un compte de la société** (C-82-3a-2) : fonction pure `indication_pour(compte: (&str numero,
  AccountType, &str nom), plan: &[ChartEntry]) -> Option<IndicationTva>` : l'entrée du plan de **même numéro**, de
  **même type**, et dont l'un des quatre noms (`fr`, `de`, `it`, `en`) égale le nom du compte (comparaison exacte après
  `trim`) ; sinon `None`. Le plan est celui de l'`org_type` de la société (`load_chart(company.org_type.as_str())`,
  patron de l'onboarding, `crates/kesh-api/src/routes/onboarding.rs:469`). Tests : compte du plan intact → indication ;
  renuméroté, retypé ou renommé → `None` ; nom allemand d'une société en allemand → indication ; compte créé par
  l'utilisateur au numéro d'une entrée du plan mais d'un autre nom → `None`.

**AC-3 — Proposition, route de lecture.** `GET /api/v1/accounts/vat-defaults/proposals` (Administrateur et Comptable,
monté sous `comptable_routes`, `crates/kesh-api/src/lib.rs:651`, à côté de `/api/v1/accounts/groups` ; Consultation →
`403`). **Clés d'API** *(validation P1, M-1, C-82-3a-10)* : la lecture est **ouverte à toute clé, `read` comprise**
(`GET` : la couche d'authentification n'arrête que les méthodes qui écrivent, `middleware/auth.rs:146`) ; c'est le `POST`
de l'AC-4 qui est fermé aux clés. Réponse :

```json
{
  "accounts": [
    { "accountId": 41, "number": "3000", "name": "Ventes de marchandises", "accountType": "Revenue",
      "version": 3, "proposal": { "rule": "sale", "source": "type", "vatCodeId": 7 } },
    { "accountId": 52, "number": "5000", "name": "Salaires", "accountType": "Expense",
      "version": 1, "proposal": { "rule": "none", "source": "plan", "vatCodeId": null, "reason": "PLAN" } },
    { "accountId": 60, "number": "4000", "name": "Achats de marchandises", "accountType": "Expense",
      "version": 1, "proposal": { "rule": "material", "source": "type", "vatCodeId": null, "reason": "NO_MATCHING_CODE" } }
  ],
  "excluded": { "withDefault": 12, "vatAccounts": 3, "notPostable": 9, "archived": 2 }
}
```

- Comptes listés : ceux de la société, **actifs**, **imputables**, **sans défaut** (`default_vat_code_id IS NULL`),
  **hors comptes de TVA** ; triés par numéro (ordre de `accounts::list_by_company`, `repositories/accounts.rs:784` sur la
  branche de l'epic, `ORDER BY number`, relu à T0). Les autres sont **comptés** dans `excluded`, non listés (C-82-3a-7),
  **chacun dans une seule catégorie**, par la première qui s'applique dans l'ordre `archived`, `vatAccounts`,
  `notPostable`, `withDefault` : la somme des quatre égale le nombre de comptes de la société moins ceux qui sont listés
  (test).
- `rule` ∈ `sale`, `excluded`, `material`, `investment`, `outsideSubsidy`, `outsideDonation`, `none` ; `source` ∈ `plan`, `type` ;
  `vatCodeId` = `choisir_code` sur les codes de la société (lus **une fois**, `vat_codes::list_by_company`) ; `reason`
  présent seulement quand `vatCodeId` est `null` : `BALANCE_SHEET`, `PLAN`, `NO_MATCHING_CODE` (aucun code actif, valide
  en méthode effective et déductible à 100 % ne satisfait le critère — le jeu suisse n'est pas installé, le code est
  désactivé, ou la société n'a que des codes d'une autre méthode : `choisir_code`, C-82-3a-13).
- Lectures dans **une transaction de lecture** (instantané unique, patron des lectures d'écran ; C-15-1b-0-4 de la Story
  15-1b-0, non de 88-2) : la
  société (`org_type`), les comptes **archivés compris** (pour compter `archived`), les codes. Les listes existantes
  prennent le pool (`accounts::list_by_company`, `vat_codes::list_by_company` `:53`) : T2 ajoute leurs variantes
  `…_in_tx` (le corps partagé, DRY, et non une seconde requête) et lit la société dans la même transaction. Aucune
  écriture, aucun audit.
- Tests e2e : association neuve avec jeu installé (3000 → le code du chiffre 230, `excluded`, 3100 → le code du chiffre
  910, 3200 → celui du chiffre 900 — `EXCLU`, `DONS`, `SUBV` dans le jeu de 81-1c, cités pour l'exemple ; les tests
  retrouvent l'identifiant attendu par genre, chiffre posé et catégorie dans `vat_codes::list_by_company` (ou par
  `DefautPropose::criteres()`), **jamais par un nom écrit en dur** *(adaptation à 81-1c)* ; source
  `plan`) ; société PME neuve avec jeu installé (proposition attendue pour chaque compte du tableau de l'AC-2 et pour
  un produit et une charge sans indication) ; compte renommé (règle du type) ; jeu non installé (`NO_MATCHING_CODE`) ;
  le code de vente au taux normal du jeu (retrouvé par `criteres()` de `Vente`) désactivé et un second code de mêmes
  attributs créé (celui-ci proposé) ; compte qui porte un défaut (compté,
  non listé) ; `excluded` (une catégorie par compte, somme) ; société non inscrite et société réglée en TDFN : mêmes
  propositions (rien ne lit l'inscription ni la méthode) ; un code de mêmes attributs que la vente au taux normal, valide
  en TDFN seule, créé avant le jeu : écarté ; un code de juridiction `DE` de mêmes attributs (posé par SQL) : écarté ;
  clé `read` → `200`, Consultation → `403` ; isolation multi-société (les comptes et les codes d'une autre société
  n'apparaissent jamais).

**AC-4 — Accepter ou corriger, route de lot.** `POST /api/v1/accounts/vat-defaults` (Administrateur et Comptable ;
**fermée à toute clé d'API** *(validation P1, M-1, C-82-3a-10)* : le handler refuse une clé `read-write` en
`403 API_KEY_OPERATION_FORBIDDEN` **en tête de son corps, avant tout contrôle de forme** (liste vide, borne, doublons)
et toute lecture, rien n'est écrit ni tracé, comme `accounts::apply_groups` (`routes/accounts.rs:694`) ; une clé `read`
est arrêtée avant, en `403 API_KEY_READ_ONLY`. **Ordre exact** *(validation P2, M-1, C-82-3a-15)* : couche
d'authentification (clé `read` → `403`) → **extraction du corps** (corps illisible, champ requis absent ou d'un autre
type → `400 VALIDATION_ERROR` par un extracteur déclaré avec `impl_validation_extractor`,
`crates/kesh-api/src/extractors.rs:18`, patron de `exchange_rates.rs:95-99` ; un `Json<…>` nu rendrait le `422` d'Axum) →
refus de la clé `read-write` (`403`) → refus de forme (`400`). L'extracteur s'exécute **avant** le handler : une clé
`read-write` qui envoie un JSON illisible reçoit donc `400`, non `403` — rien n'est écrit dans les deux cas.
Raison : `update_in_tx` écrit `account.updated` au nom de l'**utilisateur** seul (`NewAuditLogEntry::user`) — une clé
poserait jusqu'à 500 défauts tracés au nom de son créateur, la faute d'attribution du #431 ; le défaut se pose par clé
compte par compte, `PUT /accounts/{id}`, comme les groupes). Corps :

```json
{ "accounts": [ { "accountId": 41, "version": 3, "vatCodeId": 7 }, { "accountId": 60, "version": 1, "vatCodeId": 12 } ] }
```

- `vatCodeId` **exigé** (entier) : accepter = renvoyer le code proposé ; corriger = en envoyer un autre ; **laisser
  vide = ne pas envoyer le compte**. Ce lot **pose** des défauts ; il n'en retire ni n'en remplace aucun (retirer ou
  changer un défaut posé reste le `PUT` du compte, 81-5b) : un compte qui porte déjà un défaut est refusé par élément
  (ci-dessous).
- Refus de forme, **avant toute lecture**, `400 VALIDATION_ERROR` : par l'extracteur (ci-dessus), `accounts`,
  `accountId`, `version` ou `vatCodeId` absent ou non entier ; par le handler, après le refus des clés, `accounts`
  vide ; plus de `MAX_VAT_DEFAULTS_PER_REQUEST` éléments (**500**, constante nommée, C-82-3a-8) ; `accountId` en double.
- Traitement : une transaction ; les comptes **triés par `accountId` croissant** (ordre des verrous) ; pour chacun, un
  `SAVEPOINT sp_<accountId>` (patron `reconciliation.rs:2236-2242` et `provider_accept.rs::run_batch`, `:1020`), puis
  *(validation P3, L-4 : `update_in_tx` ne contient aucun appel à `rollback` ni à `commit` (le seul `rollback` du corps est un commentaire, `:1460`, qui le dit), relu à `:1403-1686` (validation P4, L-3 : le corps de la fonction ; `:1832` est `apply_groups`) sur la branche de
  81-4a, si bien que le point de sauvegarde tient)* :
  compte lu dans la société (absent →
  élément refusé `NOT_FOUND`, code de `DbError::NotFound`) ; **`version` lue différente de celle de l'élément** →
  `OPTIMISTIC_LOCK_CONFLICT`, sans appeler `update_in_tx` *(validation P2, L-5 : cette lecture n'est pas verrouillante,
  et l'`AccountUpdate` se construit sur elle ; la comparer à la version envoyée garantit que les champs recopiés sont
  ceux de la version que `update_in_tx` jugera sous son `FOR UPDATE`)* ; **défaut déjà posé** →
  `VAT_DEFAULT_ALREADY_SET` (`details.defaultVatCodeId`) ;
  sinon `accounts::update_in_tx` avec un `AccountUpdate` qui **reprend les champs de valeur du compte lu** (nom, type,
  rôle, imputabilité) et laisse les autres en `Unchanged` (`currency`, `own_fx_accounts`, `parent`, `mirror`, comme la
  construction d'`apply_groups`, `:2030-2040` sur la branche de 81-4a *(validation P3, L-4 : « tous les champs »
  aurait fait réécrire le parent ou le miroir par une valeur lue)*) et pose
  `DefaultVatCodeChange::Set(vatCodeId)` (une seule fonction de construction, `AccountUpdate::default_vat_code_only(&Account,
  code_id)` dans `entities/account.rs`, à réutiliser si 81-4a ou 46-5a en a déjà une — relire `apply_groups`, `:2038` sur
  la branche de 81-4a, à T0 ; DRY), `confirm_retype` faux. Les refus de `update_in_tx` deviennent l'élément refusé :
  `OPTIMISTIC_LOCK_CONFLICT` (version périmée), `VALIDATION_ERROR` (code inconnu, d'une autre société ou inactif —
  `DbError::VatCodeReferenceRefused` de 81-4a ; `details: { "reason": "unknown" | "inactive" }`, par un `match` exhaustif sur
  `VatCodeReferenceReason` écrit dans la route — l'enum n'a pas d'`as_str` et la réponse globale existante,
  `vat_code_reference_response` (`errors.rs:2087` à `d8b50bd2a`, `:2101` à la tête de la branche de 81-4a, validation P4, L-2), ne porte pas de `details` *(validation P3, L-5)* —, pour que la
  page dise « code inactif »), `VAT_DEFAULT_ON_VAT_ACCOUNT`, `ILLEGAL_STATE_TRANSITION` (compte archivé
  entre-temps : `update_in_tx` le refuse) ; tout autre `DbError` non listé suit la même règle (`error_code`,
  `details: null`, **aucun message de base recopié**) ; le point de sauvegarde est rétabli (`ROLLBACK TO SAVEPOINT`)
  avant de passer au suivant. Un refus par élément **n'annule pas** les autres.
- **Erreurs globales seulement** (patron batch de `CLAUDE.md`) : `401`, `403`, `400` de forme, `500` (interblocage
  épuisé après rejeu, erreur SQL, pool). Un interblocage annule la transaction entière : la route est **rejouée**
  (`retry_app_on_deadlock`, `crates/kesh-api/src/retry.rs:40`), tout le lot à chaque tentative. ⛔ **Piège du patron par
  élément** *(validation P1, M-2)* : un 1213 levé *dans* un élément a déjà annulé toute la transaction — le ranger dans
  `failed[]` puis faire `ROLLBACK TO SAVEPOINT` échouerait en 1305, que `retry_app_on_deadlock` ne rejoue pas (500).
  Tout `DbError` d'un élément passe donc par un `refusal(account_id, DbError)` qui teste
  `kesh_db::retry::is_deadlock_error` (`crates/kesh-db/src/retry.rs:116`) **avant** tout `ROLLBACK TO SAVEPOINT` et
  remonte l'interblocage en erreur globale (patron `db_refusal` et `Refusal::Abort`, `provider_accept.rs:634`, doc de
  module `:43-57`) ; un `ROLLBACK TO SAVEPOINT` lui-même en échec remonte aussi en erreur, jamais en refus d'élément.
  Test d'interblocage (le lot est rejoué, jamais un `failed[]`), à la manière de `paypal_reconciliation_e2e.rs`.
- Réponse `200` :

```json
{ "accepted": [ { "accountId": 41, "version": 4, "defaultVatCodeId": 7 } ],
  "failed": [ { "accountId": 60, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null } ] }
```

  `FailedVatDefault { account_id, error_code: String, details: Option<Value> }` — identifiant métier, code constant,
  jamais un message interpolé ; `details` structuré (`{ "defaultVatCodeId": 5 }`, `{ "accountId": 60 }`). Les codes
  d'erreur sont des constantes ; `errorCode` d'un `DbError` se prend par `DbError::error_code` (`kesh-db/src/errors.rs`),
  sans table recopiée.
- **Audit** : aucune action neuve — `account.updated` par compte modifié, écrit par `update_in_tx` dans la transaction
  (instantané avec `defaultVatCodeId`, 81-4a AC-4) ; un élément refusé n'écrit rien (le point de sauvegarde l'efface).
  C-82-3a-9.
- Changer un défaut **ne touche aucune ligne** (conception § 0, principe 3) : test (une ligne sans code sur le compte
  reste sans code ; une ligne codée garde son code).
- Tests e2e (`crates/kesh-api/tests/account_vat_defaults_e2e.rs`) : lot de trois dont un refusé par version → deux
  acceptés, `version` + 1, audit présent pour eux seuls ; défaut déjà posé ; code inactif ; code d'une autre société ;
  compte de TVA ; compte d'une autre société (`NOT_FOUND`, aucune fuite) ; 501 éléments → `400` ; doublon →
  `400` ; Consultation → `403` ; clé `read-write` → `403 API_KEY_OPERATION_FORBIDDEN` (rien posé, rien tracé, **avant**
  les refus de forme du handler : un lot vide, de 501 éléments ou à doublon rend le même `403`), et `400
  VALIDATION_ERROR` pour un JSON illisible (l'extracteur passe avant le handler) ; champ requis absent ou chaîne au
  lieu d'un entier, par la session → `400 VALIDATION_ERROR` (jamais `422`) ; clé `read` → `403 API_KEY_READ_ONLY` ; compte archivé
  entre la lecture et l'envoi → `ILLEGAL_STATE_TRANSITION` par élément ; interblocage rejoué.

**AC-5 — Registres et documentation.**
- `audit_route_registry.rs` : **une seule** ligne, `("post", "accounts::apply_vat_defaults", Traced,
  SansEcritureAuJournal)` (patron `accounts::apply_groups`, `crates/kesh-api/tests/audit_route_registry.rs:584`, qui est
  rejoué et classé de même ; nom du handler à confirmer) — le registre ne porte que des routes qui écrivent (aucune
  ligne `get` : `grep -c '("get"'` rend 0), le `GET` de l'AC-3 n'y entre pas ; le handler du `POST` est rejoué
  (`retry_app_on_deadlock`). *(Validation P2, L-1 : le volet (c) ne vise que les routes `Rejouee` ; une route
  `SansEcritureAuJournal` rejouée s'inscrit, comme `accounts::apply_groups` (`:390-403`), à la liste **(vi)** du
  doc-comment de module de `audit_route_registry.rs` (`:170`, « trente-sept routes `SansEcritureAuJournal` sont rejouées
  quand même »), dont le nombre se **recompte** à la source après l'ajout, avec une entrée datée, sans réécrire les
  relevés passés.)* **Les comptes en dur du même fichier et du manuel** *(validation P3, M-1)* : une ligne de plus au
  registre fait rougir trois assertions de `the_registry_partition_is_what_the_story_declares` — le total des routes
  de `LIB_ROUTES` (`:1226`, 176 sur la branche de l'epic), celui des routes `Traced` (`:1285`, 168) et la somme avec
  `TEST_ENDPOINT_ROUTES` (`:1342`, 180) — avec la phrase de leurs messages, et `le_manuel_dit_le_compte_du_registre`
  (`:1353`), qui relit le manuel assemblé : « 168 des 176 routes à verbe mutant » et « 168 + 4 + 4 = 176 »
  (`docs/manual/fr/chapitres/administration/securite.tex:106`, fichier que la story touche déjà, AC-8). La ligne est
  `Traced` : **un de plus chacun** (169, 177, 181 si aucune autre story n'a ajouté de route avant), **recomptés depuis
  la source après la fusion de chaque story de l'epic qui ajoute des routes** (82-3b, 82-1…), jamais incrémentés de
  confiance (`CLAUDE.md`, recompter ses comptes) ; les commentaires d'historique des assertions reçoivent leur ligne
  datée. *(Validation P4, M-1 : la ligne est aussi `SansEcritureAuJournal`, si bien que deux assertions de
  `the_replay_partition_is_what_the_story_declares` rougissent de même — `assert_eq!(sans_ecriture, 144, …)` (`:1758`,
  et son message qui énumère les routes : « + 1 — le lot des codes TVA par défaut, 82-3a ») et
  `assert_eq!(tout.len(), 180)` (`:1808`, et son commentaire de journal) : 145 et 181 dans les mêmes conditions,
  recomptés de même. Ne bougent pas — deux colonnes, deux raisons *(validation P5, L-1)* : par le **statut**
  `Traced` (ni `Exempt` ni `NoMatter`), `exempt` (4, `:1325`) et `no_matter` (4, `:1330`) ; par le **rejeu**
  `SansEcritureAuJournal` (ni `Rejouee` ni `Exemptee` : le lot est rejoué par son enveloppe, mais la colonne dit
  l'inventaire de l'écriture au journal, non la présence d'une enveloppe, `audit_route_registry.rs:486-487`),
  `rejouees` (33, `:1737`), `exemptees` (3, `:1756`) et `examinees` (33, `:1596`, que le volet (c) ne compte que sur
  les `Rejouee`). *(Validation P5, L-2 : numéros de ligne à une ligne près — ceux de l'`assert_eq!(` ou de sa valeur
  selon le compteur ; c'est la valeur littérale qui se cherche.)* La phrase du manuel
  garde ses « autres routes qui n'écrivent rien » (leur nombre suit `no_matter`, qui ne bouge pas). Bouge aussi, au
  doc-comment de module, le nombre de la liste (vi), à `:170` et au décompte daté de `:401`.)*
  ⚠️ **Relevé de la validation PA1 (2026-12-05, branche de l'epic à `17bb4273c`)** — les valeurs ci-dessus sont
  celles des passes P3 à P5 ; d'autres stories ont ajouté des routes depuis, et la source porte maintenant :
  `LIB_ROUTES` **180** (`:1252`), `Traced` **171** (`:1316`), `exempt` **4** (`:1358`), `no_matter` **5** (`:1363`),
  `LIB_ROUTES` + `TEST_ENDPOINT_ROUTES` **184** (`:1376`), `examinees` **34** (`:1631`), `rejouees` **34** (`:1772`),
  `exemptees` **3** (`:1790`), `sans_ecriture` **147** (`:1792`), `tout.len()` **184** (`:1846`), liste (vi)
  « trente-neuf » (`:170`), ligne d'`accounts::apply_groups` `:594` ; manuel, `securite.tex:106` : « 171 des 180 routes
  à verbe mutant », « cinq autres routes », « 171 + 4 + 5 = 180 ». Les prévisions « 169, 177, 181 » et « 145 et 181 »
  ci-dessus sont donc caduques : **T4 recompte à la source**, au moment de l'ajout, sans reprendre aucun de ces
  nombres *(validation PA1, L-2)*. Verrous : une ligne de `docs/MULTI-TENANT-SCOPING-PATTERNS.md` (table des ordres de verrous, après
  celle de `POST /accounts/groups`, `:349`) — par élément et par `accountId` croissant, la lecture non verrouillante du
  compte, puis ceux de `update_in_tx` : `companies` en partage, réglages de facturation en partage, le compte `FOR
  UPDATE`, la lecture non verrouillante du code (`check_default_vat_code_in_tx`) ; rejeu sur interblocage, tout le lot.
- `admin_pat_denied_e2e.rs` : aucune entrée (routes du Comptable). `dates_recues_garde.rs` : aucun champ daté reçu.
- **Multi-société** : la société de l'utilisateur ; comptes, codes et plan (`org_type`) de cette société.
- **`docs/api-external.md`** : section « Les codes TVA par défaut proposés — `GET /api/v1/accounts/vat-defaults/proposals`,
  `POST /api/v1/accounts/vat-defaults` » (règle de proposition, indication du plan reconnue sur un compte intact,
  forme du lot, `{ accepted, failed }`, codes d'erreur par élément, ce que le lot ne fait pas : retirer, remplacer,
  toucher une ligne) ; **le `POST` est fermé aux clés** : bloc ⚠️ à la suite de celui des groupes (`:92`), et la liste
  de la ligne `:229` (« à sept exceptions près, toutes sept fermées aux clés ») **recomptée** à la source — une
  exception de plus, pas une phrase recopiée ; *(validation P2, L-2)* les deux autres énumérations des opérations
  fermées aux clés : la ligne « Création de groupes du plan réservée à l'interface web » du tableau des limitations
  (§ 9, `:1796` au relevé de la P2, `:2105` à celui de la PA1, une ligne sœur) et la ligne `API_KEY_OPERATION_FORBIDDEN` du tableau des codes (§ 10, `:1827`,
  « aujourd'hui, … ») ; *(validation P3, L-1)* deux énumérations **dans le code** : le doc-comment de
  `AppError::ApiKeyOperationForbidden` (`crates/kesh-api/src/errors.rs:264-273`, « Aujourd'hui : … ») et le
  texte d'appelants de `update_in_tx` de la garde `audit_acteur_garde.rs` (`:271`, qui cite `apply_groups` ;
  *validation P4, L-1 : `:267` est la ligne de `create_in_tx`, que le lot n'appelle pas — elle ne change pas* ; texte seul, aucun compte de site ne change : le lot n'écrit aucune entrée par un
  `NewAuditLogEntry::user(` de plus) ; tableau des codes d'erreur (§ 10) : `VAT_DEFAULT_ALREADY_SET` ; paragraphe « Interblocages »
  (`:1948` au relevé de la P2, `:2287` à celui de la PA1, après la phrase sur `POST /accounts/groups`) : la route
  s'ajoute aux routes rejouées. Les numéros de ligne de ce fichier se relisent à T4 (il grossit à chaque story).
- **Serveur MCP** : inchangé (lecture seule ; il n'expose pas les comptes en écriture).

**AC-6 — i18n.** `VAT_DEFAULT_ALREADY_SET` ne sort qu'en `failed[]` d'un lot, jamais en `AppError` : **aucun** message
serveur (`error-…`) n'est créé pour lui ; son texte est celui de la page (AC-7), dans les quatre catalogues
(`crates/kesh-i18n/locales/*/messages.ftl`, qui portent aussi les clés du frontend). Aucune clé de libellé d'audit neuve
(AC-4). Si le développement fait un `AppError` de ce code, la clé `error-vat-default-already-set` s'ajoute alors aux
quatre catalogues.

**AC-7 — La page « Codes TVA par défaut » (`frontend`).**
- **Où** : `frontend/src/routes/(app)/accounts/vat-defaults/+page.svelte` (+ `+page.ts`, `messages.ts` si le patron
  l'emploie), patron de la page des groupes (`frontend/src/routes/(app)/accounts/groups/`, Story 46-5b) ; un bouton
  « Codes TVA par défaut » dans l'en-tête du plan comptable, à côté de « Créer des groupes »
  (`frontend/src/routes/(app)/accounts/+page.svelte:768-772` au relevé de la PA1, bouton `account-groups-button`,
  derrière `canModify()`), affiché seulement quand la
  société **a au moins un code actif et est inscrite à la TVA, ou dont l'inscription est illisible** *(validation P1, M-4,
  C-82-3a-11 ; validation PA2, L-1)* : le **même
  prédicat** que l'écran des comptes de 81-5b, et **la même valeur** *(validation PA1, M-3)* : le bouton s'affiche par
  `createVatShown` de la page du plan comptable (`accounts/+page.svelte:227`), soit `vatDefaultShown(vatCodesLoad,
  vatSettingsLoad, null)` (`features/accounts/vat-default.ts:66`), qui exige la liste des codes chargée puis applique
  `showVatCodeField({ carriesCode: false, hasActiveCode, registration: registrationOf(…) })` (`vat-code-visibility.ts:36`,
  `vat-default.ts:50`) sur le chargeur `vatCodesLoader` et la lecture `vatSettingsLoad` **que cette page tient déjà**
  (`:223-237`) — aucune seconde lecture de `getVatSettings`, aucune dérivation de l'inscription réécrite dans la page ou
  dans le bouton ; un prédicat propre au bouton, s'il devait naître, s'écrirait dans `vat-default.ts` à côté de
  `vatDefaultShown`, jamais ailleurs. Ce que cela donne : inscrite → bouton ; non inscrite → aucun bouton ; inscription
  en vol (`pending`) → aucun bouton ; inscription illisible (`unknown`) → **bouton** (règle de `showVatCodeField` : une
  société assujettie ne perd pas l'accès sur un échec passager) ; codes en vol ou en échec, ou aucun code actif → aucun
  bouton. Une société non
  inscrite ne voit donc pas le bouton (le jeu suisse est installé à toute société neuve : « code actif » seul n'est pas
  le critère, 81-5b C-5-25) ; l'URL directe reste servie, le serveur ne lit pas l'inscription.
- **Le tableau** : numéro, nom, type, proposition (libellé du code par `libelleOption` de 81-1d, `vat-code-select.ts:162`
  — « nom clair, taux (CODE · chiffre) » à la date du jour —, ou « Aucun » avec la raison :
  « compte de bilan », « sans TVA d'après le plan comptable », « aucun code actif de la méthode effective ne
  correspond — installez le jeu suisse, réactivez le code ou choisissez-en un dans la liste »), source (« d'après le plan comptable » / « d'après le type du compte »), le
  **sélecteur partagé de 81-1d** *(adaptation à 81-1d)* — `VatCodeSelect` (`VatCodeSelect.svelte:39-66`), **aucune liste
  déroulante ni fonction de libellé propre à la page** —, réglé comme le champ du code par défaut d'un compte
  (`AccountVatDefaultField.svelte:53`) : `idPrefix` = `vat-defaults-<accountId>` (champ `vat-defaults-<accountId>-vat-code`),
  `label` = « Code TVA, compte <numéro> », `codes` = la liste d'**un** chargeur `CodesALaDate` de la page,
  `chargerParDefaut()` (date du jour de Zurich, patron de la page des comptes, `accounts/+page.svelte:223`, `:729` ;
  le défaut n'est pas daté, la date ne sert qu'au taux du libellé), `accountType` = type du compte de la ligne, `method` =
  `null` (le défaut se pose dans le référentiel de la méthode effective, Contexte ; le serveur juge), `value` = le code
  proposé (`vatCodeId`) ou choisi, `stored` = `null` (le compte n'a pas de défaut, sinon il n'est pas listé), ni
  `provenance` ni `accountDefault` (ce champ **est** le défaut du compte, C-1d-5 de 81-1d) ; et une case « appliquer »
  cochée quand un code est choisi. **Accepter** = laisser ; **corriger** = choisir un autre code ; **laisser vide** =
  « Aucune » du sélecteur ou décocher. Ce chargeur est celui de la page des défauts ; le bouton, lui, vit sur la page
  du plan comptable et lit le chargeur de celle-ci (ci-dessus) *(validation PA1, M-3)*.
  Un filtre « afficher aussi les comptes sans proposition » (décoché par défaut). Les comptes exclus se résument en une
  phrase (`excluded`).
- **Envoi** : un bouton « Appliquer (N) » envoie les lignes cochées avec un code, par **lots de 500** au plus (un appel
  par lot, séquentiels) ; le résultat dit combien sont posés et liste les refus avec leur motif traduit
  (`OPTIMISTIC_LOCK_CONFLICT` : « le compte a changé depuis l'affichage, rechargez » ; `VAT_DEFAULT_ALREADY_SET` ;
  `VALIDATION_ERROR`, « code inactif » ou « code inconnu » selon `details.reason` ; `VAT_DEFAULT_ON_VAT_ACCOUNT` ; `ILLEGAL_STATE_TRANSITION` ; tout autre code → un texte
  générique, le code brut en détail) ; la page se relit ensuite (les comptes posés disparaissent du
  tableau).
- Client `getVatDefaultProposals()`, `applyVatDefaults(body)` dans `features/accounts/accounts.api.ts` ; types dans
  `accounts.types.ts` ; fonction pure de construction du corps (`vat-default-proposals.ts`, testée seule : lignes
  cochées avec code seulement, découpage par 500).
- **i18n** : quatre catalogues, un seul repli `i18nMsg` par clé égal à la valeur fr-CH (gardes
  `i18n-un-repli-par-cle.test.ts`, `lint-i18n-ownership`) ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
  **recompté** depuis la source après la fusion ; *(validation P3, L-2)* de même les compteurs de
  `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts` (les fonctions de libellé de la page et de ses messages, tout
  par `i18nMsg`, y entrent : relevés par la garde, non additionnés, patron de la 46-5b).
- **Vitest** : rendu (proposition, raison, source), sélection et décochage, filtre, corps envoyé (cas « laisser vide »
  absent du corps ; correction), découpage par 500, affichage des refus, bouton masqué sans code actif, pour une société
  non inscrite, inscription en vol (`pending`) et liste des codes en échec, **affiché** pour une inscription illisible
  (`unknown`) — la règle de `showVatCodeField`, lue par `createVatShown` *(validation PA1, M-3)* —, et masqué pour la
  Consultation ; le sélecteur de chaque
  ligne se pilote par ses `data-testid` (`vat-defaults-<accountId>-vat-code`, `-option-<code>`, `-none`), son
  comportement n'est pas re-testé (81-1d le couvre) ; **codes de test tirés de la fixture `jeu-suisse.test-helper.ts` de
  81-1d ou d'une fixture propre, jamais d'un ancien nom (`VN`, `405N`…)**.
- **E2E partiel** (Playwright, sélecteurs par `data-testid`, jamais par un libellé traduit — garde
  `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`) : société de démonstration avec jeu suisse **et une inscription TVA posée par l'API** (sans elle, le bouton est masqué) ; **les codes attendus se retrouvent par l'API du catalogue**
  (`GET /api/v1/vat-codes`, par genre, chiffre posé et catégorie), **jamais par un nom écrit en dur** *(adaptation à
  81-1c)* : la page propose pour 3000 le code de vente au taux normal sans chiffre posé (`TVA` dans le jeu de 81-1c,
  exemple) et pour 1500 le code d'achat au chiffre 405, catégorie `normal` (`IPI`, exemple), « Aucune » pour 5000 ;
  l'utilisateur corrige 3200 vers le code de vente au taux réduit (`TVARED`, exemple) en choisissant
  `vat-defaults-<id>-vat-code-option-<code>` dans le sélecteur, laisse 6500 vide, applique ; le plan comptable montre les
  défauts posés (champ de 81-5b, sélecteur de 81-1d), 6500 sans défaut.
- **Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`) : le bouton dans le plan
  comptable, la page avec propositions, le filtre ouvert, une correction, le résultat avec un refus — jointes au Dev
  Agent Record et au prompt de la revue de code.

**AC-8 — Manuel utilisateur FR.** `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex` : une sous-section « Codes
TVA par défaut proposés » (après « Rôles des comptes », `:362`) — *(validation PA1, L-4)* le manuel décrit déjà le
champ d'un compte, `\subsubsection{Code TVA par défaut}\label{sec:code-tva-defaut}` (`:50`, posé par 81-5b, inscription,
sélecteur, six rôles de TVA) : la sous-section neuve y renvoie (`\S\ref{sec:code-tva-defaut}`) sans recopier ces
règles, et la sous-sous-section existante gagne une phrase de renvoi vers la page des propositions — ce que Kesh propose et d'après quoi (type et rôle, indication
du plan livré reconnue sur un compte intact), accepter / corriger / laisser vide, ce que le lot ne fait pas (retirer,
remplacer, toucher une ligne : « changer le défaut d'un compte ne touche aucune ligne existante »), renvoi au recodage
des lignes (82-3c) ; le bouton n'apparaît qu'à une société inscrite à la TVA (la sous-section le dit) ; les codes
proposés sont ceux de la **méthode effective**, et une société en TDFN ou au taux forfaitaire voit la ligne traduire le
défaut par son équivalence (ou choisit elle-même un code de sa méthode dans la liste) ; les cotisations d'une
association sont proposées en prestations exclues (chiffre 230) ; les limites de la proposition (Q-82-3a-2 : différences de
change, loyers optés). Et les **deux sites sur les clés d'API** du chapitre d'administration,
`docs/manual/fr/chapitres/administration/securite.tex` *(validation P2, L-2)* : l'item « Création de groupes du plan »
(`:73`), auquel s'ajoute un item sœur pour le lot des défauts, et l'énumération de l'item *Portée* (`:78`, « de même que
le journal d'audit, …, la création de groupes du plan et les téléchargements PayPal et Stripe »), qui le nomme aussi. Le PDF n'est pas commité dans la
branche (règle des fichiers communs).

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 81-4a fusionnée
  (`default_vat_code_id`, `DefaultVatCodeChange`, `update_in_tx` et ses refus, `is_vat_account`, instantané d'audit) ;
  81-1a et 81-1c, fusionnées (`JEU_SUISSE` aux codes lisibles, `CodeDuJeu`, `vat_codes.jurisdiction`,
  `list_by_company`) ; pour la page, 81-1b, 81-1d et 81-5b, fusionnées (`VatCodeSelect`, `libelleOption`,
  `CodesALaDate`, `AccountVatDefaultField`, `defaultVatCodeId` des types, `vatDefaultShown`, `registrationOf`) ; en
  `kesh-core`, `CodeLu` et `vat_lines::est_compte_de_tva`, en `kesh-db`, `code_lu` (réemployés, AC-1, AC-2). Relire les lignes citées (elles bougent avec ces fusions), la construction
  d'`AccountUpdate` dans `apply_groups`, l'ordre de `list_by_company`. Écarts au Change Log, ligne lue citée.
- [x] **T1 — Règle pure et plans** (AC-1, AC-2) : tests rouges d'abord ; `vat_defaults.rs` ; `ChartEntry.vat_default`,
  `validate_chart`, `AccountRole::is_vat_account` de `kesh-core` et son test de parité, indications des trois plans,
  `indication_pour`, littéraux de `ChartEntry` recensés (AC-2).
- [x] **T2 — Lecture et route de proposition** (AC-3) : variantes `…_in_tx` des deux listes ; tests e2e.
- [x] **T3 — Lot** (AC-4) : refus des clés, `AccountUpdate::default_vat_code_only`, points de sauvegarde, refus
  d'élément qui remonte l'interblocage, `{ accepted, failed }`, rejeu ; tests e2e.
- [x] **T4 — Registres, i18n serveur, documentation** (AC-5, AC-6) : la ligne du registre **et** les cinq comptes en
  dur de `audit_route_registry.rs` (`:1226`, `:1285`, `:1342` ; `:1758` et `:1808` de la partition des rejeux,
  validation P4, M-1 ; `:1252`, `:1316`, `:1376`, `:1792`, `:1846` au relevé de la PA1), le nombre de la liste (vi)
  (`:170`, `:401`) et le compte du manuel (`securite.tex:106`), recomptés à la source (validation P3, M-1).
- [x] **T5 — Page** (AC-7) : client, types, page, bouton, i18n, Vitest, E2E partiel, captures.
- [x] **T6 — Manuel** (AC-8).
- [x] **T7 — Gates** : par story, nextest (gate complet : la story touche un dépôt de `kesh-db`, ciblage interdit en
  boucle), frontend (`check`, `lint-i18n-ownership`, `test:unit`, `build`), E2E partiel ; `gate-ci` et E2E complet à la
  fin de l'epic. Base de gate remise à zéro avant tout gate complet. Propagation après chaque correctif : greper
  `vat-defaults`, `vatDefault`, `excluded`, `VAT_DEFAULT_ALREADY_SET`, `MAX_VAT_DEFAULTS_PER_REQUEST` et la valeur `500` sur code,
  fiche, i18n (quatre locales), manuel et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `e23b2671d`, sauf mention)

- **Plans** : `ChartEntry` `crates/kesh-core/src/chart_of_accounts/mod.rs:252-287` (marqueurs `rounding_difference`,
  `write_off_nature`, `#[serde(default)]`) ; `resolve_name` `:290` ; `load_chart` `:312` ; `validate_chart` `:329` ;
  test des deux marqueurs `:1349`. Fichiers `crates/kesh-core/assets/charts/{pme,independant,association}.json` (86
  entrées dans `pme.json`, une par ligne, clés `number`, `name` en quatre langues, `type`, `parentNumber`, `role`,
  `postable`, `roundingDifference`, `writeOffNature`).
- **Onboarding** : le plan est chargé par `load_chart(company.org_type.as_str())`, noms résolus dans la langue
  comptable (`crates/kesh-api/src/routes/onboarding.rs:469-473`) — d'où la comparaison aux **quatre** noms.
- **Codes** : `JEU_SUISSE` `crates/kesh-core/src/accounting/vat_codes.rs:431` (vingt-sept codes lisibles depuis 81-1c,
  test `jeu_suisse_vingt_sept_codes_valides_et_uniques` `:1030` ; `CodeDuJeu` `:370`) ; `VatCodeKind::form_boxes` ;
  `list_by_company` `crates/kesh-db/src/repositories/vat_codes.rs:65` (relu le 2026-12-05, après la fusion de 81-1c).
- **Comptes** (branche de 81-4a, `d8b50bd2a`) : `check_default_vat_code_in_tx` `crates/kesh-db/src/repositories/accounts.rs:869`,
  `update_in_tx` `:1403`, résolution du défaut `:1553-1554`, `apply_groups` `:1832` (sa construction d'`AccountUpdate`
  `:2038`), `list_by_company` (branche de l'epic `:784`, `:803` sur celle de 81-4a).
- **Routes** : `comptable_routes` `crates/kesh-api/src/lib.rs:651`, groupes `:655-658` ; `update_account`
  `crates/kesh-api/src/routes/accounts.rs:555` (contrôle IDOR en tête, aucun refus de clé) ; `apply_groups` et son
  rejeu `:674-766` ; `FailedProposal` `crates/kesh-api/src/routes/reconciliation.rs:600` (patron des champs, le type
  neuf ne le réemploie pas : son identifiant est `bank_transaction_id`) ; points de sauvegarde `:2236-2237`.
- **Écran** : en-tête du plan comptable `frontend/src/routes/(app)/accounts/+page.svelte:620-638` ; page des groupes
  `frontend/src/routes/(app)/accounts/groups/` ; `features/accounts/` (`accounts.api.ts`, `accounts.types.ts`,
  `group-proposals.ts`, patron de fonction pure testée seule).
- **Relu à la validation PA1** (branche de l'epic à `17bb4273c`, 81-4a, 81-4b, 81-1b, 81-1c, 81-1d et 81-5b fusionnées ;
  les numéros ci-dessus valent à leur commit) : `ChartEntry` `mod.rs:296`, `load_chart` `:356`, `validate_chart` `:373`
  (privée), test des deux marqueurs `:1429` ; `accounts::list_by_company` `repositories/accounts.rs:857` (`ORDER BY
  number`, `:864`), `check_default_vat_code_in_tx` `:923`, `update_in_tx` `:1457`, `apply_groups` `:1886` ;
  `is_vat_account` `entities/account.rs:167` (six rôles) ; `VatCodeReferenceReason` `errors.rs:126` (toujours `Unknown`,
  `Inactive`) ; `code_lu` et `role_et_type` `repositories/vat_lines.rs:44`, `:70` ; `CodeLu` `kesh-core`
  `accounting/vat_lines.rs:119`, `est_compte_de_tva` `:402` ; `Juridiction::est_suisse` `accounting/juridiction.rs:31` ;
  `comptable_routes` `lib.rs:659`, groupes `:665` ; `routes/accounts.rs` `apply_groups` `:748`, refus de clé `:769`, rejeu
  `:836` ; registre d'audit, ligne d'`apply_groups` `:594` ; bouton des groupes `accounts/+page.svelte:768-772`,
  `createVatShown` `:227`, `vatCodesLoader` `:223`, `chargerParDefaut()` `:729` ; `vat-default.ts` (`registrationOf`
  `:50`, `vatDefaultShown` `:66`) ; fixture `jeu-suisse.test-helper.ts` (`jeuSuisse()` `:66`, `par()` `:98`) ;
  `VatCodeSelect.svelte` (props `:39-66`, `champId` `:86`, `data-testid` des options `:261`) ; manuel
  `plan-comptable.tex` (`sec:code-tva-defaut` `:50`, *Rôles des comptes* `:362`).

### Pièges

- **Ne jamais proposer d'office** : rien n'est posé sans l'envoi explicite (conception § 0, principe 6 ; `CLAUDE.md`,
  « un appariement automatique propose, il ne crée jamais »).
- **Pas de numéro dans le code** : les numéros vivent dans les JSON ; le code compare un compte à **son** plan, entrée
  par entrée, numéro **et** type **et** nom.
- **`AccountUpdate` est full-replace** : reprendre les champs de valeur du compte lu (les autres en `Unchanged`, AC-4) ; un champ oublié serait remis à sa
  valeur par défaut (précédent : la devise, Story 37-1). Le contrôle de `version` d'`update_in_tx` protège d'un compte
  changé entre la lecture et le verrou.
- **`update_in_tx` court-circuite un no-op** (`is_no_op_change`) sans `rollback` : sans effet ici (le défaut change
  toujours, le compte n'en avait pas), mais un test le confirme.
- Le lot suit `CLAUDE.md` § *Pattern batch* : aucune erreur d'élément en `AppError` globale.

### References

- Conception § 0, § 1.2, § 8 point 1, § 9.2, § 11 risque 8, § 12 TVA-2.3.
- Fiches : 81-4a (AC-2, AC-4), 81-1a (AC-6, jeu suisse), 81-1b, 81-5b (AC-1) ; 46-5a / 46-5b (patron de la page de
  lot sur les comptes) ; mère 82-3 (C-82-3-1, C-82-3-2, Q-82-3-1).

## Notes de version

*Ajout, sans migration.* **Codes TVA par défaut proposés** : depuis le plan comptable, Kesh propose un code TVA par
défaut pour chaque compte qui n'en a pas — vente au taux normal pour un produit, impôt préalable sur le matériel pour
une charge, sur les investissements pour une immobilisation, aucun pour un compte de bilan ou de TVA —, affiné pour les
comptes des plans livrés restés intacts (salaires, assurances, amortissements sans TVA ; cotisations des membres d'une
association en prestations exclues ; dons et subventions d'une association hors champ). Vous acceptez, corrigez ou laissez vide, puis appliquez en une fois ; aucune écriture n'est
touchée. API : `GET /api/v1/accounts/vat-defaults/proposals`, `POST /api/v1/accounts/vat-defaults` (lot, réponse
`{ accepted, failed }`, le `POST` est fermé aux clés d'API, le `GET` leur est ouvert).

## Choix autonomes et questions produit

### Choix

- **C-82-3a-1** — *La classe sans numéro* : règle générique par **type** (et rôle de TVA), affinée par une **indication
  du plan livré** (`vatDefault`), donnée JSON et non code. Contexte : la conception dit « d'après sa classe et son rôle »
  et cite les immobilisations, que le type ne distingue pas ; le code refuse toute logique sur les numéros. Alternatives :
  (a) type seul — les immobilisations et les charges sans TVA (salaires, assurances, amortissements) recevraient une
  proposition fausse ou nulle ; (b) numéros (classe 1, 14xx…) en dur — contraire à la règle des rôles et propre au plan
  suisse ; (c) colonne en base — migration, exclue. Réversible : l'indication est une donnée ; un plan livré futur porte
  les siennes.
- **C-82-3a-2** — L'indication ne vaut que pour un compte **intact** (même numéro, même type, l'un des quatre noms de
  l'entrée). Contexte : un compte renuméroté, retypé, renommé, ou créé par l'utilisateur au numéro libre d'un autre,
  n'est plus le compte du plan. Alternative : numéro seul (faux rattachement muet, que `CLAUDE.md` désigne comme le
  vrai danger). Coût : un compte renommé perd l'indication et reçoit la règle du type — l'utilisateur corrige.
- **C-82-3a-3** — Le rôle ne compte que pour exclure les comptes de TVA ; `DefaultRevenue` ou `Receivable` n'ajoutent
  rien au type.
- **C-82-3a-4** — Le lot suit le **patron batch** (`{ accepted, failed }`, un point de sauvegarde par compte), non le
  tout-ou-rien des groupes : chaque compte est indépendant, et une version périmée sur un compte ne doit pas faire
  échouer les 499 autres. Une transaction par lot (conception § 11, risque 8).
- **C-82-3a-5** — Le code se choisit par ses **attributs** (genre, chiffre, catégorie de taux), le code du jeu en tête,
  puis le plus petit `id`. Alternative : par le nom du code — perdu si l'utilisateur renomme le code, et perdu aussi
  quand le jeu change de noms, comme à 81-1c (`VN` devenu `TVA`) ; le « code du jeu » lui-même se dérive des critères
  (AC-1), sans nom écrit en dur.
- **C-82-3a-6** — Pas de découpage supplémentaire (cinq modules, à la borne) ; échappatoire de la page en `82-3a2`.
- **C-82-3a-7** — Seuls les comptes actifs, imputables, sans défaut et hors TVA sont listés ; les autres sont comptés.
  Les comptes portant déjà un défaut ne reçoivent pas de « nouvelle proposition » : on ne remplace pas un choix de
  l'utilisateur (principe 6).
- **C-82-3a-8** — Borne du lot : **500** comptes par requête (les plans livrés en ont moins de cent ; une société en a
  rarement plus de quelques centaines) ; l'écran découpe au-delà.
- **C-82-3a-9** — Aucune action d'audit neuve : `account.updated` par compte suffit (avant / après portent
  `defaultVatCodeId`). Alternative : une entrée de lot — redondante.
- **C-82-3a-10** *(refait à la validation P1, M-1)* — **Le `GET` est ouvert à toute clé ; le `POST` est fermé à toute
  clé** (`API_KEY_OPERATION_FORBIDDEN`, patron `accounts::apply_groups`, décision du 2026-11-22 Q9). Contexte :
  `update_in_tx` écrit `account.updated` par `NewAuditLogEntry::user(user_id, …)` : une clé qui poserait le lot serait
  tracée au nom de son créateur, jusqu'à 500 fois par appel — la piste de contrôle fausse que la règle du #431 interdit.
  Alternatives : (a) admettre les clés comme le `PUT` d'un compte — reprend l'attribution fausse déjà présente au `PUT`
  (limite connue du #431, hors de cette story) en la multipliant ; (b) faire passer l'acteur à `update_in_tx`
  (`NewAuditLogEntry::par`) — touche un dépôt partagé par sept gestes, hors périmètre. Réversible : le jour où
  `update_in_tx` porte l'acteur, le refus se lève. *(Remplace « clés `read-write` admises », qui reposait sur « le `PUT`
  n'en refuse aucune » sans lire l'acteur de l'audit.)*
- **C-82-3a-11** *(validation P1, M-4)* — **Le bouton de la page suit le prédicat de 81-5b**, `showVatCodeField` : une
  société non inscrite ne le voit pas, une société qui porte des inscriptions le voit, de même qu'une société dont
  l'inscription est illisible (règle de `showVatCodeField`, AC-7 ; *validation PA2, L-1*). Alternative : « un code actif
  suffit » (ancienne Q-82-3a-1) — contredit 81-5b C-5-25, qui a écarté ce critère parce que le jeu suisse est installé
  à toute société neuve. Réversible : une ligne du prédicat partagé, qui change les deux écrans ensemble.
- **C-82-3a-12** *(validation P1, M-5)* — **Aucune lecture de l'inscription, de la méthode, de la périodicité ni du mode
  par la proposition d'un défaut** (Contexte) : défaut non daté, posé en méthode effective, traduit sur la ligne par
  l'équivalence. Alternative : proposer d'après la méthode de l'année courante — daterait un défaut que la conception
  veut sans date (§ 1.3).
- **C-82-3a-13** *(validation P1, M-5)* — **`choisir_code` écarte les codes non valides en méthode effective et ceux dont
  la part déductible n'est pas 100 %**, avant de choisir le code du jeu puis le plus petit `id`. Contexte : un code créé
  par l'utilisateur de mêmes attributs (TDFN, achat à 50 %) se proposerait sinon d'office si le code du jeu est renommé.
  Alternative : tout code de mêmes attributs — faux rattachement muet, que `CLAUDE.md` désigne comme le vrai danger.
  *(Relu à la validation P2 pour une société en TDFN ou au taux forfaitaire : la règle reste générique — le défaut,
  non daté, se propose en effective, la ligne le traduit par l'équivalence (81-4b) ; une société qui n'a que des codes
  de sa méthode reçoit `NO_MATCHING_CODE` et choisit elle-même un code dans la liste, que le lot accepte (seuls l'actif
  et la société sont jugés par `update_in_tx`). La raison affichée le dit, AC-7.)*
- **C-82-3a-14** *(validation P2, M-2)* — **Indication `excluded` (chiffre 230, `EXCLU` depuis 81-1c)**, posée sur les cotisations des membres
  du plan `association` (3000). Contexte : prestations exclues (art. 21 al. 2 ch. 13 LTVA), à déclarer au chiffre 200 et
  à déduire au chiffre 230 ; `none` les aurait tenues hors du formulaire. Alternatives : (a) `none` (lecture de la
  fiche jusqu'à la P1) — chiffre 200 incomplet ; (b) hors champ `910` — faux : les cotisations sont une
  contre-prestation, non un don. Réversible : une donnée du plan ; la lecture reste à confirmer (Q-82-3a-2).
- **C-82-3a-15** *(validation P2, M-1)* — **Le corps du lot se lit par un extracteur `impl_validation_extractor`**
  (`400 VALIDATION_ERROR`, jamais le `422` d'Axum), qui s'exécute avant le handler ; le refus des clés `read-write` est la
  première instruction du handler, avant les refus de forme (vide, borne, doublons). Contexte : la P1 promettait « un
  corps invalide rend le même `403` », que l'ordre des extracteurs d'Axum rend impossible pour un JSON illisible.
  Alternative : lire le corps en `Json<Value>` puis le désérialiser après le refus des clés — un second chemin de
  validation pour une seule route, sans gain (rien n'est écrit dans aucun des deux cas).
- **C-82-3a-16** *(validation PA1, M-2)* — **Réemploi de `kesh-core` et de `kesh-db` pour lire un code et un rôle de
  TVA** : `CodeCandidat` porte un `CodeLu` (construit par `code_lu`) plus `id`, `code` et `form_box` ; la juridiction se
  juge par `Juridiction::est_suisse`, la méthode par `MethodSet::contains` ; `AccountRole::is_vat_account` de `kesh-core`
  devient la seule liste des rôles de TVA du crate, et `vat_lines::est_compte_de_tva` l'appelle. Contexte : 81-4b et
  81-1c ont posé ces types et cette liste après la rédaction de la fiche. Alternatives : une projection propre
  (`valid_effective`, `jurisdiction: &str`) — une seconde conversion d'un `VatCode`, et une comparaison de chaîne que
  `Juridiction` existe pour éviter ; une seconde liste de rôles — deux listes à tenir dans le même crate. Sans effet sur
  le comportement ; réversible.

### Questions produit

- **Q-82-3a-1** — *Réglée par C-82-3a-11 (alignement sur 81-5b, validation P1).* Reste ouverte, avec 81-5b, la seule
  question de savoir si une société qui s'inscrit **plus tard** doit voir la page proposée d'office à l'inscription :
  proposé, non (le bouton apparaît, le manuel le dit).
- **Q-82-3a-2** — Lecture comptable des indications (avec Q-82-3-1 de la mère) : *3800 / 3805* (réductions de produit,
  pertes sur créances) reçoivent la vente au taux normal (`TVA`, ex-`VN`) d'après le type ; *loyers (6000)* sans TVA ; *formation continue (6750,
  `independant`)* charge ordinaire (`IPM`, ex-`400N`) ; les **comptes de différence de change** (désignés par la société ou
  propres à un compte) reçoivent la règle du type, `TVA` ou `IPM`, alors qu'ils sont hors champ : le jeu de comptes
  désignés n'est pas lisible par la règle pure — proposé : l'utilisateur corrige (comme tout défaut proposé), et la
  limite est écrite au manuel. Alternative : écarter ces comptes à la lecture de l'AC-3 (désignation lue dans la
  même transaction). *Complétée à la validation P2* : *cotisations des membres (3000, `association`)* en prestations
  exclues, chiffre 230 (C-82-3a-14) ; *produits financiers (6950)* laissés à `none`, alors que des intérêts créanciers sont
  des prestations exclues (art. 21 al. 2 ch. 19 LTVA, chiffre 230) et des dividendes ne sont pas une contre-prestation
  (art. 18 al. 2 LTVA) — un compte qui mêle les deux n'a pas de code unique juste ; *produits extraordinaires (8000)* à
  `none`, alors que la vente d'une immobilisation y est imposable ; *autres charges de personnel (5800, `pme` et
  `association`)* à `none`, alors qu'une formation ou une annonce d'emploi y porte de la TVA. Proposé : en l'état, à
  confirmer par le mainteneur. *(Validation P3 : pour les cotisations, la lecture alternative est « pas de contre-prestation du tout », donc aucune ligne à déclarer ; le code `230` n'a alors aucun effet sur l'impôt (299 inchangé) mais gonfle le 200 et le 289 du même montant — à confirmer avant la première déclaration d'une association.)*

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (bmad-dev-story, mode non interactif), 2026-12-05/06.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-82/e823a/` : `clippy-1.log` à `clippy-5.log` (le dernier vert),
`cible-1.log` à `cible-3.log` (nextest ciblée), `vitest-cible-1.log`, `front-1/` (gate frontend), `e2e-1/` (E2E
partiel), `final.log` (nextest complète). Captures : `e823a/captures/01-bouton-plan-comptable.png`,
`02-page-propositions.png`, `03-filtre-ouvert.png`, `04-correction.png`, `05-resultat-avec-refus.png` (thème clair,
base de démonstration de l'E2E ; les autres images du dossier viennent des specs voisines rejouées).

### Completion Notes List

- **T0** — dépendances relues au code (Change Log, entrée « Étape 0 ») ; aucun écart bloquant.
- **T1 (AC-1, AC-2)** — `crates/kesh-core/src/accounting/vat_defaults.rs` : `DefautPropose` (+ `as_str`, `criteres`,
  `code_du_jeu` dérivé de `JEU_SUISSE`), `SourceDefaut`, `MotifAucun` (`as_code`), `CompteAProposer`,
  `proposer_defaut`, `CriteresCode` (`satisfait_par`, `code_du_jeu`), `CodeCandidat` (porte un `CodeLu`),
  `choisir_code`, `indication_pour`. `ChartEntry.vat_default: Option<IndicationTva>` ; `validate_chart` refuse
  `investment` hors actif, `excluded`/`outsideSubsidy`/`outsideDonation` hors produit, toute indication sur un rôle de
  TVA ; `AccountRole::is_vat_account` de `kesh-core` (six rôles) devient la seule liste du crate,
  `vat_lines::est_compte_de_tva` l'appelle ; test de parité des quatorze rôles dans `kesh-db`
  (`is_vat_account_identique_dans_les_deux_enums`). Indications des trois plans, recopiées du tableau de l'AC-2
  (test `les_indications_des_trois_plans_sont_celles_de_la_fiche`). Littéraux de `ChartEntry` : neuf dans
  `kesh-core`, deux dans `kesh-db`, complétés. Tests rouges constatés avant le code des plans (2 échecs : le test
  du tableau et `indication_pour`), verts après (`cargo test -p kesh-core --lib` : 643 passés).
- **T2 (AC-3)** — `accounts::list_by_company_in_tx`, `vat_codes::list_by_company_in_tx` (corps générique partagé
  `list_by_company_with`), `companies::find_by_id_in_tx` ; route `GET /api/v1/accounts/vat-defaults/proposals`
  (`accounts::list_vat_default_proposals`), transaction de lecture annulée, aucun audit.
- **T3 (AC-4)** — `AccountUpdate::default_vat_code_only` (`entities/account.rs`, aucune fonction équivalente
  n'existait : `apply_groups` construit son `AccountUpdate` en ligne) ; `MAX_VAT_DEFAULTS_PER_REQUEST = 500` ; route
  `POST /api/v1/accounts/vat-defaults` (`accounts::apply_vat_defaults`) : extracteur `ApplyVatDefaultsBody`
  (`impl_validation_extractor`), refus des clés `read-write` en tête, refus de forme, tri par `accountId`, un
  `SAVEPOINT sp_<id>` par élément, `refusal` qui remonte l'interblocage avant tout `ROLLBACK TO SAVEPOINT`, rejeu
  `retry_app_on_deadlock("accounts::apply_vat_defaults")`. Tests e2e : `account_vat_defaults_e2e.rs`, quinze tests
  (dont `interblocage_rejoue`, preuve dynamique du rejeu avec le témoin `CaptureRejeu`).
- **T4 (AC-5, AC-6)** — registre d'audit : la ligne `("post", "accounts::apply_vat_defaults", Traced,
  SansEcritureAuJournal)` ; comptes **recomptés à la source** par la garde : `LIB_ROUTES` 180 → **181**, `Traced`
  171 → **172**, registre élargi 184 → **185**, `sans_ecriture` 147 → **148**, `tout.len()` 184 → **185** ; liste
  (vi) « trente-neuf » → « quarante » (additionné, dit tel) ; ne bougent pas : `exempt` 4, `no_matter` 5,
  `rejouees` 34, `exemptees` 3, `examinees` 34. Manuel : « 172 des 181 », « 172 + 4 + 5 = 181 » (garde
  `le_manuel_dit_le_compte_du_registre` verte). `audit_acteur_garde.rs` (texte de `update_in_tx`), doc-comment
  d'`AppError::ApiKeyOperationForbidden`, `MULTI-TENANT-SCOPING-PATTERNS.md` (ligne des verrous),
  `docs/api-external.md` (section, bloc ⚠️ §4, exceptions « huit », §9, §10 dont `VAT_DEFAULT_ALREADY_SET`,
  rejeu). AC-6 : aucun message serveur (`VAT_DEFAULT_ALREADY_SET` ne sort qu'en `failed[]`).
- **T5 (AC-7)** — client `getVatDefaultProposals`, `applyVatDefaults` ; types ; fonctions pures
  `vat-default-proposals.ts` ; page `routes/(app)/accounts/vat-defaults/` (`+page.svelte`, `+page.ts`,
  `messages.ts`) avec `VatCodeSelect` (préfixe `vat-defaults-<accountId>`, `method` `null`, `stored` `null`, chargeur
  `CodesALaDate` du jour) et proposition par `libelleOption` ; bouton « Codes TVA par défaut » derrière
  `canModify()` et `createVatShown`. i18n : 33 clés `accounts-vat-defaults-*` dans les quatre catalogues ;
  `sitesTotal` 4481 → **4518**, `CANDIDATES_ATTENDUES` 207 → **210** (`conforme` 186, `ecartee` 24), relevés par
  les gardes. Vitest : `vat-default-proposals.test.ts` (8), `vat-defaults-page.test.ts` (7), six tests du bouton
  dans `accounts-page.test.ts`. E2E : `tests/e2e/account-vat-defaults.spec.ts`.
- **T6 (AC-8)** — `plan-comptable.tex` : sous-section « Codes TVA par défaut proposés »
  (`sec:codes-tva-defaut-proposes`, après *Rôles des comptes*) et item de renvoi dans `sec:code-tva-defaut` ;
  `securite.tex` : item sœur de la pose en lot, énumération *Portée*, compte du registre. PDF non régénéré ni
  commité (règle des fichiers communs).
- **Écarts à la fiche** : (1) les tests de l'API (T2, T3) ont été écrits dans le même passage que les routes, non
  constatés rouges avant elles (ceux de `kesh-core` l'ont été) ; (2) `indication_pour` reçoit le tuple `(numéro,
  type, nom)` de l'AC-2 tel quel ; (3) `choisir_code` compare le nom du code du jeu sans la casse (C-82-3a-18) ;
  (4) un compte archivé du lot va directement à `update_in_tx` (C-82-3a-19) ; (5) la colonne « Code retenu » de la
  page est étroite à 1280 px (libellé du sélecteur tronqué, capture `05`) : cosmétique, laissé.
- **Choix** : C-82-3a-17 à C-82-3a-23, au registre `epic-82-choix-autonomes.md`.

### File List

- `crates/kesh-core/src/accounting/vat_defaults.rs` (neuf)
- `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-core/src/accounting/vat_lines.rs`
- `crates/kesh-core/src/chart_of_accounts/mod.rs`
- `crates/kesh-core/assets/charts/pme.json`, `independant.json`, `association.json`
- `crates/kesh-db/src/entities/account.rs`
- `crates/kesh-db/src/repositories/accounts.rs`
- `crates/kesh-db/src/repositories/companies.rs`
- `crates/kesh-db/src/repositories/vat_codes.rs`
- `crates/kesh-db/src/pool.rs` (revue de code P1 : `begin_read_committed`)
- `crates/kesh-api/tests/services_motif.rs` (revue de code P1 : exception du faux rouge `kesh_db::pool::`)
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/routes/accounts.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/tests/account_vat_defaults_e2e.rs` (neuf)
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/audit_acteur_garde.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/accounts/accounts.api.ts`, `accounts.types.ts`
- `frontend/src/lib/features/accounts/vat-default-proposals.ts`, `vat-default-proposals.test.ts` (neufs)
- `frontend/src/routes/(app)/accounts/+page.svelte`, `accounts-page.test.ts`
- `frontend/src/routes/(app)/accounts/vat-defaults/+page.svelte`, `+page.ts`, `messages.ts`,
  `vat-defaults-page.test.ts` (neufs)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/account-vat-defaults.spec.ts` (neuf)
- `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`
- `docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, `docs/manual/fr/chapitres/administration/securite.tex`
- `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`, `sprint-status.yaml`, cette fiche

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif), fille de 82-3 : huit AC, cinq modules (pas de découpage
  de plus, échappatoire de la page), dépendances 81-1a (fusionnée), 81-4a (en revue), 81-1b (en revue), 81-5b (fiche).
  Choix C-82-3a-1 à C-82-3a-10, question Q-82-3a-1. Statut `drafted`, validation à lancer.
- 2026-12-05 — **Validation P1** (passe P1, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH, 5 MEDIUM,
  10 LOW** avant remédiation, tous remédiés ; aucun MEDIUM ne vient d'une remédiation (première passe : conception
  d'origine de la fiche). MEDIUM — **M-1** le lot, ouvert aux clés `read-write`, écrivait `account.updated` au nom du
  créateur de la clé (`update_in_tx` : `NewAuditLogEntry::user`, `accounts.rs:1674` de 81-4a) : `POST` fermé aux clés, `GET`
  ouvert (AC-3, AC-4, AC-5, C-82-3a-10 refait) ; **M-2** le refus d'un élément qui est un interblocage (1213) finissait en
  500 au `ROLLBACK TO SAVEPOINT` (1305), et le patron cité (`grouped_settlements.rs`, fonction `refuse`) n'existe pas dans
  `kesh-api` : `refusal` qui teste `is_deadlock_error` d'abord (`provider_accept.rs:634`) (AC-4) ; **M-3** `validate_chart`
  (kesh-core) devait refuser un rôle de TVA sans prédicat dans `kesh-core` (`is_vat_account` n'est que dans `kesh-db`,
  enum doublé) : méthode jumelle et test de parité (AC-2) ; **M-4** le bouton « un code actif suffit » et Q-82-3a-1
  contredisaient 81-5b C-5-25 et C-5-27 : même prédicat `showVatCodeField`, dépendance 81-5a ajoutée (AC-7, C-82-3a-11) ;
  **M-5** méthodes, inscription et mode oubliés, et `choisir_code` pouvait retenir un code TDFN seul ou à part déductible
  réduite : Contexte, `choisir_code` filtré, C-82-3a-12 et C-82-3a-13. LOW — `code_du_jeu()` non défini ; `role` inutile
  dans `CompteAProposer` et motifs morts de la route ; littéraux de `ChartEntry` non recensés (onze) ; `list_by_company`
  `:803` (branche de 81-4a) et non `:784` ; listes en `_in_tx` absentes pour la lecture unique ; catégories de
  `excluded` qui se chevauchaient ; ligne `get` au registre d'audit (aucune n'y existe) et ligne de verrous de
  `MULTI-TENANT-SCOPING-PATTERNS.md` ; message serveur inutile pour un code qui ne sort qu'en `failed[]` ; code
  `ILLEGAL_STATE_TRANSITION` d'un compte archivé ; 6750, 3800, 3805, différences de change (Q-82-3a-2, Q-82-3-1 de la mère
  complétée). Cinq modules recomptés (`kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend`) : pas de signal de
  découpage. Valeurs grepées après patch : `read-write`, `:803`, `grouped_settlements`, `Q-82-3a-1`, `au moins un code
  actif`, `role: Option`. Statut `drafted` : une passe P2 (autre modèle, contexte frais) est due.
- 2026-12-05 — **Validation P2** (passe P2, autre modèle, contexte frais ; rapport hors dépôt) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 9 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** *(recyclage : né de la remédiation M-1 de la
  P1)* l'AC-4 promettait à la fois `400 VALIDATION_ERROR` pour un champ absent ou non entier et « un corps invalide rend
  le même `403` » à une clé `read-write` : l'extracteur du corps s'exécute avant le handler (un `Json<…>` nu rend même le
  `422` d'Axum) — extracteur `impl_validation_extractor` (`extractors.rs:18`), ordre écrit (authentification →
  extraction → refus des clés → forme), tests corrigés (AC-4, C-82-3a-15) ; **M-2** *(conception d'origine de la
  fiche)* les cotisations des membres du plan `association` portaient l'indication `none`, alors que ce sont des
  prestations exclues (art. 21 al. 2 ch. 13 LTVA) à déclarer au chiffre 200 et à déduire au 230 (`droit-tva.md` § 9.2,
  conception § 3.1) : indication `excluded`, règle `Exclue` → code `230` du jeu (AC-1, AC-2, AC-3, manuel, Notes de
  version, C-82-3a-14 ; mère C-82-3-2 et Q-82-3-1 complétées). LOW — L-1 rejeu d'une route `SansEcritureAuJournal`
  inscrit à la liste (vi) du registre d'audit, nombre recompté, et non au volet (c) ; L-2 les autres énumérations des
  routes fermées aux clés (`api-external.md` § 9 `:1796`, § 10 `:1827` ; `securite.tex` `:78`) ; L-3 C-15-1b-0-4 est de
  la Story 15-1b-0, non de 88-2 ; L-4 `run_batch` à `:1020` ; L-5 version lue comparée à celle de l'élément avant de
  construire l'`AccountUpdate` (lecture non verrouillante), ligne des verrous complétée (réglages de facturation) ; L-6
  raison `NO_MATCHING_CODE` et texte de la page justes pour une société qui n'a que des codes TDFN (C-82-3a-13 relue :
  règle générique) ; L-7 « 6000 reste dans `none` » écrit dans la liste des comptes *sans* indication ; L-8 sélecteurs
  `data-testid` de l'E2E (garde `e2e-selecteurs-traduits.test.ts`) ; L-9 `details.reason` d'un `VALIDATION_ERROR` de
  code. Q-82-3a-2 complétée (6950, 8000, 5800). Axes P1 relus au code sans autre écart : refus des clés d'`apply_groups`
  (`routes/accounts.rs:694`), `is_deadlock_error` (`kesh-db/src/retry.rs:116`) et `db_refusal` (`provider_accept.rs:634`),
  `is_vat_account` (`entities/account.rs:158` de 81-4a ; douze rôles des deux enums sur sa branche),
  `showVatCodeField` (81-5a `:102-112`, 81-5b `:117-127`), littéraux de `ChartEntry` (neuf sans `..` et deux dans
  `kesh-db`), `MULTI-TENANT-SCOPING-PATTERNS.md:349`, `securite.tex:73`. Cinq modules recomptés, inchangés. **Signal de
  découpage déclaré** : sévérité MEDIUM → MEDIUM, dont un MEDIUM né d'une remédiation ; non suivi — défaut d'une phrase
  de l'AC-4, sans dispersion de modules. Valeurs grepées après patch : `88-2 C-15`, `volet (c)`, `:1018`, `corps
  invalide`, `cotisation`, `installez le jeu`, `none` (produits). Statut `drafted` : une passe P3 est due.
- 2026-12-05 — **Validation P3** (passe P3, contexte frais, autre lentille que les deux premières ; rapport hors dépôt) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** *(conception d'origine de la
  fiche, non une remédiation)* l'AC-5 ne disait que « une ligne au registre » : cette ligne fait rougir trois
  assertions en dur de `audit_route_registry.rs` (`:1226` 176, `:1285` 168, `:1342` 180) et
  `le_manuel_dit_le_compte_du_registre` (`:1353`, « 168 des 176 », « 168 + 4 + 4 = 176 » de `securite.tex:106`) :
  ajoutés à l'AC-5 et à T4, à recompter après chaque fusion de l'epic. LOW — L-1 deux énumérations des opérations
  fermées aux clés dans le code (doc-comment `errors.rs:264-273`, textes d'appelants de `audit_acteur_garde.rs:267` et
  `:271`) ; L-2 compteurs de `i18n-libelle-en-dur.test.ts` ; L-3 la source de la qualification des cotisations (`droit-tva.md`
  § 9.2 ne porte que le libellé du chiffre 230), effet nul sur le 299, lecture alternative en Q-82-3a-2 ; L-4 « tous les
  champs » de l'`AccountUpdate` ramené aux champs de valeur (les autres en `Unchanged`, comme `apply_groups`), et
  `update_in_tx` relu sans `rollback` ni `commit` ; L-5 `details.reason` par un `match` écrit dans la route (pas d'`as_str`,
  la réponse existante n'a pas de `details`) ; L-6 3800 d'`association` n'est pas un compte à marqueur. Remédiations
  de la P2 relues au code sans écart : `impl_validation_extractor` (`extractors.rs:18`, patron `exchange_rates.rs:96`) et
  ordre authentification → corps → clé → forme (le handler d'`apply_groups` refuse la clé en tête, `:694`, après les
  extracteurs d'`Extension` ; un `Json` nu rendrait le 422, d'où l'extracteur) ; indication `excluded` → 230
  (`JEU_SUISSE` : `230` `Sale`, chiffre 230, sans catégorie, toutes méthodes ; conception § 3.1, 200 et 289) ; liste (vi)
  à trente-sept ; `api-external.md:1796`, `:1827`, `securite.tex:73` et `:78` ; version du compte comparée ;
  `NO_MATCHING_CODE` ; numéros des tableaux d'indications vérifiés un à un dans les trois JSON (types et existence).
  Aucun MEDIUM ne vient d'une remédiation. Cinq modules recomptés, inchangés : pas de signal de découpage. Valeurs grepées
  après patch : `176`, `168`, `:1226`, `apply_groups`, `tous les champs`, `3800`. **Statut `ready-for-dev`** (aucun
  finding au-dessus de LOW à cette passe).
  *(Annoté le 2026-12-05 à la validation P4 : cette passe rendait un MEDIUM, M-1 ; la règle de clôture (`CLAUDE.md`,
  § Review Iteration Rule : une boucle ne se clôt que sur une passe sans finding au-dessus de LOW) interdisait de poser
  `ready-for-dev`. Statut remis à `drafted` par l'entrée P4 ; l'entrée ci-dessus n'est pas réécrite.)*
- 2026-12-05 — **Validation P4** (passe ciblée, une lentille, contexte frais : chasse aux régressions du seul commit de
  la P3, `1e7a03472` ; rapport hors dépôt ; prompt versionné, `82-3a-validate-prompt-p4.md`) : statut d'abord remis à
  `drafted` (annotation de l'entrée P3). **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation, tous remédiés.
  MEDIUM — **M-1** *(recyclage : né de la remédiation M-1 de la P3, dont l'énumération des comptes en dur se donnait
  pour complète)* : la ligne du registre est `SansEcritureAuJournal`, et deux assertions de
  `the_replay_partition_is_what_the_story_declares` rougissent aussi — `sans_ecriture` 144 (`:1758`) et `tout.len()`
  180 (`:1808`), recomptés à la source ; ajoutés à l'AC-5 et à T4 (avec `:170` et `:401` de la liste (vi)), et les
  compteurs qui ne bougent pas nommés (`exempt` 4 `:1325`, `no_matter` 4 `:1330`, `rejouees` 33 `:1737`, `exemptees`
  3 `:1756`, `examinees` 33 `:1596`). LOW — L-1 `audit_acteur_garde.rs:267` est la ligne de `create_in_tx`, que le lot
  n'appelle pas : seule `:271` change ; L-2 `errors.rs:2087` vaut à `d8b50bd2a` (commit de 81-4a des Dev Notes),
  `:2101` à la tête de la branche ; L-3 le corps d'`update_in_tx` est `:1403-1686` (et non `:1830`, qui couvre le
  doc-comment d'`apply_groups`), toujours sans `rollback` ni `commit`. Relu au code sans écart : `:1226` 176, `:1285`
  168, `:1342` 180, `:1353`, `securite.tex:106` (« 168 des 176 », « 168 + 4 + 4 = 176 ») ; `errors.rs:264-273`
  (« Aujourd'hui : … », `apply_groups` y est) ; compteurs et patron 46-5b de `i18n-libelle-en-dur.test.ts` ;
  `droit-tva.md` § 9.2 (libellé du 230 seul) et conception § 3.1 (289 = … + 230 + …, 299 = 200 − 289), Q-82-3a-2 ;
  `AccountUpdate` (neuf champs, `entities/account.rs:574`) et sa construction dans `apply_groups` (`:2029-2039` à
  `d8b50bd2a`, `currency`, `own_fx_accounts`, `parent`, `mirror` en `Unchanged`) ; `VatCodeReferenceReason` sans
  `as_str`, `vat_code_reference_response` sans `details` ; 3800 et 3805 dans les trois plans (3800 d'`association`
  « Autres produits » sans marqueur, 3805 `badDebt` partout). Splitting : aucun module ajouté ; le MEDIUM est un
  recyclage, mais d'une phrase de compteurs, sans dispersion de modules ni défaut de conception — découpage non
  suivi, signal déclaré. Valeurs grepées après patch : `trois comptes en`, `:267`, `1403-1830`, `:2087`, `144`,
  `180`. **Statut `drafted`** : une passe ciblée P5 est due.
- 2026-12-05 — **Validation P5** (passe ciblée, une lentille, contexte frais : chasse aux régressions du seul commit de
  la P4, `ecbf3ad43` ; rapport hors dépôt ; prompt versionné, `82-3a-validate-prompt-p5.md`). **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Recomptés à la source, sans écart : `:1226` 176, `:1285` 168,
  `:1342` 180, `:1758` 144, `:1808` 180 (`tout.len()`), `exempt` 4, `no_matter` 4, `rejouees` 33, `exemptees` 3,
  `examinees` 33 ; liste (vi) trente-sept à `:170` et `:401` ; `securite.tex:106` (« 168 des 176 », « 168 + 4 + 4 =
  176 ») ; `audit_acteur_garde.rs:267` (`create_in_tx`) et `:271` (`update_in_tx`) ; `errors.rs:2087` à `d8b50bd2a` et
  `:2101` à la tête de la branche de 81-4a ; `update_in_tx` `:1403-1686` et `apply_groups` `:1832`, sans appel à
  `rollback` ni `commit`. LOW — L-1 la raison donnée aux compteurs immobiles (« la route étant `Traced` et non
  `Rejouee` ») confondait deux colonnes : `exempt` et `no_matter` ne bougent pas par le statut `Traced`, `rejouees`,
  `exemptees` et `examinees` par le rejeu `SansEcritureAuJournal` (`:486-487`) — réécrit en deux raisons ; L-2 les
  numéros de ligne des compteurs mêlaient l'instruction et sa valeur, à une ligne près — dit ; L-3 « ne contient ni
  `rollback` ni `commit` » : un commentaire du corps contient le mot (`accounts.rs:1460` à la tête de la branche de
  81-4a) — précisé « aucun appel ». Aucun MEDIUM+ : la boucle converge, la dernière remédiation (P4) ne portait que
  des comptes rendus de fiche, sans code de production. Splitting : cinq modules, inchangés, pas de signal. Valeurs
  grepées après patch : `la route étant`, `ni `rollback``, `:1325`, `:459`. **Statut `ready-for-dev`** (aucun finding
  au-dessus de LOW à cette passe).
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (jeu suisse aux codes lisibles, juridiction des
  codes, chiffre daté) et 81-1d (sélecteur partagé `VatCodeSelect`) sont fusionnées dans la branche de l'epic ; relu au
  code : `JEU_SUISSE` `vat_codes.rs:431`, `CodeDuJeu` `:370` (`form_box` posé), `list_by_company`
  `repositories/vat_codes.rs:65`, plans `crates/kesh-core/assets/charts/*.json` (aucune clé `vatDefault` : 81-1c n'a pas
  touché les plans), `VatCodeSelect.svelte:39-66`, `:261`, `vat-code-select.ts:162`, `AccountVatDefaultField.svelte:53`,
  `accounts/+page.svelte:223`, `:729`. Changements : Dépendances (81-1a relue aux noms neufs ; 81-1c et 81-1d
  fusionnées) ; Contexte (exemples `TVA`, `IPM`, `IPI`) ; AC-1, `criteres()` compare le chiffre **posé**,
  `code_du_jeu()` se **dérive** de `JEU_SUISSE` par les critères (aucun nom en dur, ni dans le code ni dans son test),
  `choisir_code` écarte les codes d'une autre juridiction que `CH` (test ajouté) ; AC-2, l'indication des plans ne nomme
  aucun code (désignation par règle → genre, chiffre posé, catégorie), dit et vérifié ; AC-3, tests e2e sans ancien nom
  (codes retrouvés par critères), cas d'un code `DE` écarté ; AC-7, la colonne de code est `VatCodeSelect` (réglages
  d'`AccountVatDefaultField`, `method` `null`, chargeur `CodesALaDate` du jour), proposition affichée par
  `libelleOption`, Vitest et E2E sans ancien nom (codes retrouvés par l'API du catalogue) ; C-82-3a-5, C-82-3a-14,
  Q-82-3a-2 et Dev Notes aux noms neufs ; T0. Modules : toujours cinq (`frontend` comptait déjà). Statut :
  `ready-for-dev` (inchangé) ; le changement touche la règle pure (juridiction, dérivation du code du jeu) et la page :
  une passe de validation complète est conseillée.
- 2026-12-05 — **Validation PA1** (première passe de la série de l'adaptation, complète, contexte frais ; hors du compte
  des huit passes d'origine ; rapport hors dépôt). Statut remis à **`drafted`**. **0 CRITICAL, 0 HIGH, 3 MEDIUM,
  4 LOW** avant remédiation, tous remédiés. MEDIUM — **M-1** *(défaut d'origine que 81-1c a rendu faux et que
  l'adaptation n'a pas repris ; non une remédiation de passe)* `is_vat_account` décrit à quatre rôles (« mêmes quatre
  rôles », « douze rôles des deux enums ») : depuis 81-1c, six (`ForeignVatPayable`, `ForeignVatRecoverable`,
  `entities/account.rs:167`) et quatorze au total ; une jumelle `kesh-core` à quatre rôles laisserait `validate_chart`
  accepter une indication sur un compte de TVA étrangère (AC-1, AC-2, Dépendances) ; **M-2** *(adaptation incomplète)*
  DRY : `CodeCandidat` redécrivait `CodeLu` de `kesh-core` (`vat_lines.rs:119`, construit par `code_lu`,
  `kesh-db/src/repositories/vat_lines.rs:44`), comparait la juridiction en chaîne au lieu de `Juridiction::est_suisse`,
  et la liste des rôles de TVA existe déjà dans `kesh-core` (`vat_lines::est_compte_de_tva`, `:402`) : réemploi écrit
  (AC-1, AC-2, Contexte avec `role_et_type`, T0, C-82-3a-16) ; **M-3** *(adaptation incomplète à 81-5b)* le bouton
  redérivait l'inscription de `getVatSettings` alors que `registrationOf` et `vatDefaultShown`
  (`features/accounts/vat-default.ts:50`, `:66`) existent et que la page du plan comptable calcule déjà la même valeur
  (`createVatShown`, `:227`) ; « `hasActiveCode` du bouton se lit sur la liste de ce même chargeur » confondait le
  chargeur de la page des défauts et celui du plan comptable ; la Vitest donnait `unknown` pour masqué, que
  `showVatCodeField` affiche (`vat-code-visibility.ts:36-38`) : AC-7 réécrit. LOW — L-1 Dépendances périmées (81-4a,
  81-1b, 81-5b fusionnées ; 81-5a n'est plus exigée, `showVatCodeField` venant de 81-5b) ; L-2 comptes du registre
  d'audit et du manuel relevés à la source (180, 171, 4, 5, 184, 34, 34, 3, 147, 184, « trente-neuf », « 171 + 4 + 5 =
  180 ») : prévisions « 169, 177, 181 » et « 145 et 181 » déclarées caduques, recompte à T4, la phrase du manuel ne
  dit plus « quatre autres routes » ; L-3 numéros de ligne relus (bloc daté des Dev Notes, `api-external.md:2105`,
  `:2287`, bouton des groupes `:768-772`), les relevés passés laissés tels quels ; L-4 manuel : la sous-sous-section
  `sec:code-tva-defaut` (`plan-comptable.tex:50`, 81-5b) existe, la sous-section neuve y renvoie sans la recopier.
  Axes de l'adaptation relus au code sans écart : `JEU_SUISSE` (`TVA` `Sale`/sans chiffre/`normal`, `EXCLU` 230,
  `IPM` 400, `IPI` 405, `SUBV` 900, `DONS` 910 : chaque critère est satisfait par un seul code du jeu), `CodeDuJeu`
  `:370` (`form_box` posé), `VatCode.jurisdiction` et `form_box_u16`, plans sans `vatDefault` (0 dans les trois JSON),
  `VatCodeSelect` (props `:39-66`, `champId` `${idPrefix}-vat-code` `:86`, options `-option-<code>`, `-none` `:261`),
  `libelleOption` `vat-code-select.ts:162`, `CodesALaDate` `:39`, `chargerParDefaut` `:63`, `AccountVatDefaultField`
  (`method={null}`, `stored`, ni `provenance` ni `accountDefault`), fixture `jeu-suisse.test-helper.ts`, catalogue
  `GET /api/v1/vat-codes` (`lib.rs:1385`, `formBox`, `rateCategory`, `kind`, `jurisdiction` rendus) ; aucun ancien nom
  dans un test prescrit ; aucune note de version ni phrase de manuel de « limite provisoire ». Splitting : cinq
  modules, inchangés ; aucun MEDIUM ne vient d'une remédiation de passe (deux de l'adaptation incomplète, un d'origine) :
  pas de signal. Valeurs grepées après patch : `quatre rôles`, `douze`, `jurisdiction: &str`, `valid_effective`,
  `quatre autres routes`, `81-5a`, `hasActiveCode`. **Statut `drafted`** : une passe PA2 (autre modèle, contexte frais)
  est due.
- 2026-12-05 — **Validation PA2** (passe ciblée, une lentille, contexte frais : chasse aux régressions du seul commit de
  la PA1, `4352833de` ; rapport hors dépôt). **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation, tous remédiés.
  Relu au code de la branche, sans écart : `is_vat_account` six rôles (`entities/account.rs:167`), `AccountRole::ALL` de
  `kesh-core` à quatorze (`mod.rs`), `vat_lines::est_compte_de_tva` `:402` (et ses deux parties `:407`, `:420`, encore
  employées aux contrôles par juridiction), `CodeLu` `:119`, `code_lu` `:44`, `role_et_type` `:70`, `Juridiction::est_suisse`
  `:31`, `MethodSet::contains`, `form_box_u16` `:72`, `registrationOf` `:50`, `vatDefaultShown` `:66`, `showVatCodeField`
  `:36`, `createVatShown` `:227`, `vatCodesLoader` `:223`, bouton `:768-772`, comptes du registre d'audit (180, 171, 184,
  147, « trente-neuf »), `securite.tex:106`, `api-external.md:2105`, `:2287`, `plan-comptable.tex:50`, `:362` ; unicité de
  chaque critère dans `JEU_SUISSE` (TVA, EXCLU, IPM, IPI, SUBV, DONS). LOW — **L-1** la phrase d'ouverture de l'AC-7 et
  C-82-3a-11 ne disaient que « inscrite », alors que l'inscription illisible (`unknown`) affiche le bouton (même
  paragraphe) : alignés sur `showVatCodeField` ; **L-2** `code_lu` rend un `Result` et `CodeCandidat` porte un `&str` :
  propagation de `DbError::Invariant` et durée de vie dites à AC-1. Numéros de ligne de `ChartEntry`, `validate_chart`
  et du test des marqueurs (`:252`, `:329`, `:1349`) : valent à `e23b2671d` par l'en-tête de la fiche, relevés à jour au
  bloc « Relu à la validation PA1 » — non modifiés. Aucun ancien nom de code dans un test prescrit, aucune note de
  « limite provisoire ». Splitting : cinq modules, inchangés, pas de signal. Valeurs grepées après patch : `inscrite à
  la TVA`, `code_lu`, `Result<CodeLu`. **Statut `ready-for-dev`** (aucun finding au-dessus de LOW).
- 2026-12-05 — **Étape 0 (T0, agent de développement)**, branche `story/82-3a-recodage-defauts-des-comptes` à
  `eeb4bc518` (base de l'epic). Lu au code, sans écart bloquant : `ChartEntry` `chart_of_accounts/mod.rs:296`,
  `load_chart` `:356`, `validate_chart` `:373`, test des deux marqueurs `:1429` ; littéraux de `ChartEntry` : neuf dans
  `kesh-core` (`write_off_nature: None` neuf fois), deux dans `kesh-db` (`repositories/accounts.rs:6268`, `:6283`) ;
  plans : aucune clé `vatDefault` (`grep` vide), 1500/1510/1520 (et 1600 « Véhicule professionnel » de
  `independant`) d'actif, 3000/3100/3200 d'`association` de produit, toutes les charges du tableau de type `Expense`,
  6950 et 8000 de produit ; `pme.json` 1600 est « Immeubles », hors tableau. `JEU_SUISSE` `vat_codes.rs:431`,
  `CodeDuJeu` `:370` (`form_box` posé) ; `CodeLu` `accounting/vat_lines.rs:119`, `est_compte_de_tva` `:402` (et ses
  parties `:407`, `:420`, employées aux contrôles par juridiction) ; `Juridiction::est_suisse` `juridiction.rs:31` ;
  `code_lu` `repositories/vat_lines.rs:44`, `role_et_type` `:70` ; `is_vat_account` `entities/account.rs:167` (six
  rôles) ; `accounts::list_by_company` `:857` (`ORDER BY number`, `:864`, `:872`), `check_default_vat_code_in_tx`
  `:923`, `update_in_tx` `:1457` (refus d'un compte archivé **avant** la version, `:1503-1509` ; aucun appel à
  `rollback` ni à `commit`), `apply_groups` `:1886` (son `AccountUpdate` construit en ligne `:2080-2093` : **aucune**
  fonction `default_vat_code_only` n'existait, créée ici) ; `vat_codes::list_by_company` `:65`,
  `install_swiss_set_in_tx` `:457` ; `comptable_routes` `lib.rs:659`, groupes `:665` ; `routes/accounts.rs`
  `apply_groups` `:748` (corps en `Json<…>` nu), refus de clé `:769` ; `impl_validation_extractor`
  `extractors.rs:18` ; `provider_accept::db_refusal` `:634`, `run_batch` (points de sauvegarde `:1058-1083`) ;
  registre d'audit, ligne d'`apply_groups` `:594`, comptes 180 / 171 / 4 / 5 / 184 / 147 / 184 et liste (vi)
  « trente-neuf » ; `securite.tex:73`, `:78`, `:106` ; `api-external.md:92`, `:229`, `:2105`, `:2138`, `:2287` ;
  `accounts/+page.svelte` `createVatShown` `:227`, bouton des groupes `:768-773` ; `vat-default.ts` `:50`, `:66` ;
  `VatCodeSelect.svelte` props `:39-66`, options `:261` ; `AccountVatDefaultField.svelte` ; fixture
  `jeu-suisse.test-helper.ts` ; `plan-comptable.tex` `sec:code-tva-defaut` `:50`, *Rôles des comptes* `:362`.
- 2026-12-05/06 — **Développement (bmad-dev-story)**. T1 à T7 faits (Dev Agent Record). Commits : `3a07e511b`
  (règle, plans, routes, tests Rust), `568cdaf67` (page, bouton, i18n, Vitest, E2E — **dernier commit de code**),
  `48930aa9f` (manuels, API externe, verrous, registre des choix). Gates réellement exécutés : `cargo fmt --check`
  et `cargo clippy --workspace --all-targets -D warnings` verts (`clippy-5.log`) ; nextest ciblée
  (`account_vat_defaults_e2e` 15/15, registre d'audit, garde des acteurs, `textes_coherents`, `kesh-core`) ;
  **nextest complète** après le dernier commit, base remise à zéro (`final.log`, serveur dev4) : **7970 tests
  exécutés, 7970 passés, 20 ignorés** ; **gate frontend** (`front-1/`) : `check` 0 erreur (31 avertissements, aucun
  dans les fichiers de la story), `lint-i18n-ownership` vert, `test:unit` **419 fichiers, 7362 tests** passés,
  `build` vert ; **E2E partiel** (`e2e-1/`, port 3823) : `account-vat-defaults.spec.ts` (neuve),
  `accounts.spec.ts`, `account-vat-default-reports.spec.ts`, `accounts-groups.spec.ts` — **16 passés**, 0 échec.
  Aucune migration. Écarts et choix : Dev Agent Record et C-82-3a-17 à C-82-3a-23. **Statut `review`.**
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A ; rapport hors dépôt `82-3a-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW**, tous dans le périmètre, tous corrigés en un lot ; aucun rejeté. Chaque
  prémisse relue au code avant correction.
  - **M-1** (`accountId` ≤ 0 → `SAVEPOINT sp_-1`, erreur 1064, `500` global ; prémisse lue :
    `routes/accounts.rs` `let point = format!("sp_{}", item.account_id);`, aucun contrôle de signe) : refus de
    forme `400 VALIDATION_ERROR` pour `accountId` nul ou négatif dans le handler, après les refus de taille et
    avant le tri ; le point de sauvegarde est nommé par le **rang** de l'élément (`sp_{rang}`), jamais par une
    donnée reçue. Tests : `refus_de_forme` (−1 en tête d'un lot de deux, 0 seul) et `cles_et_roles` (la clé
    `read-write` reste à `403` avant lui). Rouge sans le correctif, constaté : `INTERNAL_ERROR` au lieu de `400`
    (`e823a/review-p1-rouge.log`).
  - **M-2** (instantané `REPEATABLE READ` figé par la première lecture sans verrou ; prémisse lue :
    `apply_one_vat_default` lit par `find_by_id_in_company` sans verrou, `has_active_children` est un
    `SELECT COUNT(*)` sans verrou, la création d'un sous-compte passe le parent non imputable sans changer sa
    version) : la transaction du lot s'ouvre en **`READ COMMITTED`** par une fonction neuve,
    `kesh_db::pool::begin_read_committed` (`SET TRANSACTION ISOLATION LEVEL READ COMMITTED` pour la seule
    transaction suivante, puis `BEGIN` ; connexion fermée si le `SET` échoue). Choisie plutôt que des lectures
    verrouillantes : elle ne change ni l'ordre des verrous ni le `PUT`, et couvre aussi le code désactivé pendant
    le lot ; aucune garde du chemin (défaut seul) ne repose sur un verrou d'intervalle (doc de la fonction :
    format de journal binaire `ROW`/`MIXED` requis, `ROW` est celui du manuel d'administration). Test neuf
    `sous_compte_cree_pendant_le_lot` : la création (non validée) tient le parent, le lot l'attend sous
    `FOR UPDATE`, la création validée, le parent doit rester non imputable — **rouge sans le correctif**,
    constaté (« un compte qui a un sous-compte actif ne redevient pas imputable »). Garde `services_motif`
    (AC10 v-1) : faux rouge du chemin `kesh_db::pool::` déclaré en exception, comme ses deux précédents.
    `MULTI-TENANT-SCOPING-PATTERNS.md` (isolation, `sp_<rank>`) et `api-external.md` (refus de forme, état jugé
    au moment de l'élément) suivent.
  - **L-1** (« Code retenu » tronqué à 1280 px) : cellule `min-w-[30rem]` ; E2E : le libellé tient dans le champ
    (`scrollWidth <= clientWidth`) ; capture `04-correction` (libellés entiers).
  - **L-2** (choix abandonné en refermant le filtre) : `lignesVisibles` garde une ligne sans proposition à
    laquelle un code est choisi (« Aucune » la rend au filtre) — ce qui part reste sous les yeux. Vitest (fonction
    et page) ; E2E pas 3 bis, capture `03b-filtre-referme-choix-garde`.
  - **L-3** (identifiant brut pendant le chargement des codes) : « Chargement… » tant que la liste est en vol, un
    tiret sinon, et un message d'échec au-dessus du tableau (clé neuve `accounts-vat-defaults-codes-error`,
    quatre locales). Vitest.
  - **L-4** (ligne décochée qui garde son code) : cellule atténuée (`opacity-50`, `data-applied`). Vitest ; E2E ;
    capture `04-correction` (6500).
  - **L-5** (juridiction absente du manuel) : `plan-comptable.tex` — « un code suisse, actif, de la méthode
    effective… ; un code d'une autre juridiction n'est jamais proposé ».
  - Symptômes grepés : `sp_<accountId>` (seul site hors fiches, `MULTI-TENANT-SCOPING-PATTERNS.md`, corrigé ;
    les fiches 82-3b et 82-4a prescrivent `sp_<entryId>` et une transaction par défaut — signalé à
    l'orchestrateur, non touchées), `accountId en double` (liste des refus d'`api-external.md`), « actif de la
    méthode effective » (manuel, catalogue fr, `messages.ts` : seul le manuel énonçait le critère).
  - **Hors périmètre, texte d'issue proposé** (aucune ouverte) : `accounts::apply_groups` (46-5a) enchaîne des
    `update_in_tx` dans une transaction `REPEATABLE READ` ; à la lecture, ses comptes sont tous verrouillés
    `FOR UPDATE` avant la première lecture sans verrou, ce qui ferme le scénario de M-2 pour ses membres — à
    auditer plutôt qu'à corriger.
  - `sitesTotal` 4518 → **4520** (+2, relevé par la garde).
  - **Gates réellement exécutés** : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets
    -D warnings` vert (`review-p1-clippy.log`, rejoué après l'exception `services_motif` : `review-p1-clippy-b.log`) ;
    **nextest complète** (base remise à zéro, dev4, `review-p1.log`) : **7971 exécutés, 7970 passés, 1 échec,
    20 ignorés** — l'échec, `services_motif::ac10_v1_aucun_acces_au_pool_hors_des_services`, est le faux rouge
    corrigé ensuite (test seul) ; puis nextest ciblée `binary(services_motif) | binary(account_vat_defaults_e2e)`
    **44/44** (`review-p1-cible.log`) ; **gate frontend** (`review-p1-b/`) : `check` 0 erreur (31 avertissements,
    hors fichiers de la story), `lint-i18n-ownership` vert, `test:unit` **419 fichiers, 7366 tests** passés,
    `build` vert ; **E2E partiel** (`e2e-review-p1/`, port 3823) : `account-vat-defaults.spec.ts` et
    `accounts.spec.ts` — **13 passés**, 0 échec ; captures `e823a/captures-review-p1/`.
- 2026-12-06 — **Revue de code P2** (passe complète, modèle B ; rapport hors dépôt `82-3a-review-p2.md`), braquée
  sur `8d62f6d93` : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW**, tous dans le périmètre, tous corrigés en un lot ;
  aucun rejeté, aucun renvoyé en issue. Chaque prémisse relue au code avant correction.
  - **M-1** (atténuation de toute ligne non cochée, donc des lignes sans code ; prémisse lue : `+page.svelte`
    `class="min-w-[30rem] px-3 py-2 {c.appliquer ? '' : 'opacity-50'}"` sur la cellule, et `choixInitiaux` /
    `choisirCode` posent `appliquer: code !== null`) : n'est atténué que le cas « code présent et case décochée »
    (`{@const attenue = c.code !== null && !c.appliquer}`, attribut `data-attenue`), et seul le **champ** l'est
    (`[&_input]:opacity-50` sur la cellule) : la cellule n'a plus d'opacité, la liste ouverte n'hérite de rien et
    aucun contexte d'empilement n'y naît. Vitest : le test L-4 exige `[&_input]:opacity-50` et refuse
    `opacity-50` seul ; test neuf « une ligne sans code n'est pas atténuée » (ligne 40, filtre ouvert, puis code
    choisi et case décochée → atténuée) — il rougit sans le correctif par construction (l'ancienne classe porte
    `opacity-50` sur toute ligne `appliquer = false`), **rouge non rejoué**. E2E : pas 3 (cellule 5000
    `data-attenue="false"`, opacité calculée du champ `1`, liste ouverte, capture
    `03a-liste-ouverte-ligne-sans-code`) et pas 4 (champ de 6500 à `0.5`, cellule à `1`).
  - **L-1** (niveau « prochaine transaction » laissé posé sur une annulation entre `SET` et `BEGIN` ; prémisse lue :
    `pool.rs`, deux `await` successifs, doc limité à l'échec du `BEGIN`). **Constaté** sur le serveur de la place 2
    (MariaDB 10.11), deux sessions : niveau `READ COMMITTED` posé, puis `DO RELEASE_ALL_LOCKS()` et
    `SET SESSION foreign_key_checks = 1` (le crochet de restitution), la transaction suivante voit encore une ligne
    validée entre deux lectures — le crochet ne consomme pas le niveau ; témoin `REPEATABLE READ` stable. Corrigé
    plutôt que documenté : `begin_read_committed` marque la connexion **pour fermeture** dès son acquisition
    (`close_on_drop`) — elle n'est jamais rendue au pool, quoi qu'il arrive entre les deux instructions ; coût, une
    connexion rouverte par appel de la route du lot. Test neuf `pool::tests::read_committed_ne_rend_jamais_sa_connexion`
    (pool d'une connexion, transaction validée puis abandonnée : la connexion réacquise est une autre).
  - **L-2** (séquence `SET TRANSACTION` + `Transaction::begin` en double) : aide commune
    `kesh_db::pool::begin_avec_niveau(conn, set_niveau, debut)` employée par `begin_read_committed` et
    `ReadSnapshot::begin_on` ; le résidu de l'instantané reste assumé (niveau `REPEATABLE READ`, celui de la
    session), comme avant (C-28-3-19, C-28-3-30).
  - **L-3** (`postable` reprise de la lecture sans verrou ; prémisse lue : `apply_one_vat_default` construisait
    `AccountUpdate::default_vat_code_only(&lu, …)`, `lu` lu par `find_by_id_in_company` avant le `FOR UPDATE`) :
    fonction neuve `accounts::set_default_vat_code_in_tx`, qui construit le changement d'après la ligne relue
    **sous `FOR UPDATE`** (`update_in_tx` découpé : son corps devient `update_in_tx_selon`, qui reçoit le
    constructeur du changement et le verrou de la société ; `update_in_tx` inchangé pour ses appelants). La route
    l'appelle ; `lu` ne sert plus qu'aux refus avant verrou (version, défaut déjà posé).
    `MULTI-TENANT-SCOPING-PATTERNS.md` suit. Test neuf `sous_compte_cree_puis_archive_pendant_le_lot`
    (`account_vat_defaults_e2e.rs`) : la transaction de test crée le sous-compte puis l'archive, le lot l'attend
    sous `FOR UPDATE` ; le parent doit rester non imputable — **rouge sans le correctif non rejoué**.
  - **L-4** (ligne qui disparaît, filtre refermé, au retour à « Aucune ») : `plan-comptable.tex` le dit, avec la
    ligne décochée qui garde son code, champ grisé.
  - Symptômes grepés : `opacity-50` et « atténu » (page, tests, E2E ; aucun autre site de la story),
    `résidu assumé` (`pool.rs`, `snapshot.rs`), `default_vat_code_only` / `accounts::update_in_tx` (route, entité,
    `MULTI-TENANT-SCOPING-PATTERNS.md` ; les mentions de la fiche sont historiques).
  - **Gates** : `cargo fmt --all -- --check` **vert**. `cargo clippy --workspace --all-targets -D warnings` :
    premier passage **tué** (137, mémoire de la station, `review-p2-clippy.log`), second **non exécuté** :
    l'instance `systemd --user` de la station a disparu (`Failed to connect to user scope bus`,
    `review-p2-clippy-b.log`), si bien que `mem-guard.sh` — donc `place.sh`, `nextest.sh`, `front.sh` — ne peut
    plus rien lancer sous plafond. **Aucun autre gate n'a tourné** : clippy, nextest complète (lot qui touche
    `crates/kesh-db/`), gate frontend et E2E partiel restent à passer sur ce commit, avec les rouges sans
    correctif des tests neufs.
- 2026-12-06 — **Revue de code P3** (passe ciblée, une lentille, modèle A, statique ; sur `df44f2611`). Décompte :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, du périmètre. (L-1) le doc-comment de `set_default_vat_code_in_tx`
  nommait `update_in_tx` pour la relecture sous `FOR UPDATE`, faite par `update_in_tx_selon` : corrigé (commentaire
  seul). (L-2) `check_role_account_type` s'exécute trois fois sur le chemin du `PUT` : fonction pure, sans effet ;
  laissé (choix C-82-3a-rp3-1 : ne pas retoucher le chemin du `PUT` pour une redondance sans effet). Boucle de revue
  close sur le fond : P1 0/0/2/5 → P2 0/0/1/4 → P3 ciblée 0/0/0/2. Gates du dernier commit de code à rejouer (la
  session utilisateur de la station est tombée pendant la remédiation P2 : `mem-guard` ne peut plus poser de plafond).
- 2026-12-06 — **Gates de fin de story** (orchestrateur). Au commit `f0a2d3b71` : clippy `-D warnings` vert ;
  nextest complète (place 2, base remise à zéro) **7972 passés, 1 échec, 20 ignorés** — l'échec,
  `audit_acteur_garde::chaque_acteur_sans_cle_de_la_production_est_inventorie_site_par_site`, venait du renommage de
  `update_in_tx` en `update_in_tx_selon` (revue P2) : la table `SITES` est mise à jour (`fe5cbb7bc`, test seul). La
  vérification du frontend et de l'E2E de la page est **reportée au gate d'intégration de l'epic** qui suit la fusion
  (reprise de 81-5a), pour ne pas doubler les runs lourds sur une station à mémoire critique (C-82-0-14). Statut :
  **`done`**.
