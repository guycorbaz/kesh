# Story tva1-4b : Ligne d'écriture codée, proposition, contrôles et scission

Status: done

<!-- Fille de tva1-4 (découpée le 2026-12-04, règle de splitting préventif : sept modules). Partie B de la fiche mère
     `81-4-ligne-codee-serveur.md` (statut `split`). Statut `drafted` jusqu'à la clôture de la boucle de validation. -->

> **Note du 2026-12-05 — reprise par 81-1c** (C-0-10 ; AC de cette fiche inchangés). La conception arrêtée (juridiction
> des codes, note sur la TVA étrangère § 5.2 ligne TVA-1.4 et § 5.3) vise des contrôles de cette story ; ils sont écrits
> dans **81-1c** (AC-7), qui se développe **après la fusion de 81-4b** et retouche ses sites : `CodeLu` gagne la
> juridiction du code ; `exige_l_assujettissement` est faux pour un code non `CH` ; le rang 5 (`VAT_TAX_LINE_NOT_ALLOWED`,
> TDFN et taux forfaitaire) ne vise que les codes `CH` ; le rang 6 se juge par juridiction (code `CH` → `VatPayable` /
> `VatRecoverable`, code étranger → `ForeignVatPayable` / `ForeignVatRecoverable`) et un rang 6 bis neuf,
> `VAT_TAX_LINE_JURISDICTION_MISMATCH`, refuse une ligne de TVA sur le compte de TVA de l'autre juridiction ; le rang 7
> compte les rôles étrangers ; la table des taux des avertissements est clée par (juridiction, catégorie) et
> `find_for_category_at_date` prend la juridiction. Les fonctions publiques de C-0-6 gardent leurs noms. Cette story se
> développe et se revoit telle que ses AC la décrivent, sans anticiper ces changements.

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`).
**Branche** : `story/tva1-4b-ligne-codee-controles`, partie de `epic/tva-1-codes` **après la fusion de tva1-4a et de
tva1-3**. **Issue** : refs #396 (aucune fermeture : #396 se ferme en TVA-5.5 ; commits et PR en `refs #396`).
**Migration** : aucune (la migration est celle de tva1-4a). **Dépend de** : **tva1-4a** (colonnes, `LineVat`,
`VatLineRole`, rôles de compte, `defaultVatCodeId`, formes de requête et de réponse) ; **tva1-3** (réglage en vigueur à
une date : `vat_settings::status_at`) ; tva1-1a (codes, équivalences, `VatMethod`, `MethodSet`) ; tva1-2a pour le
**prédicat daté unique** de `vat_rates.rs` (AC-1 de sa fiche). ⚠️ tva1-2a ne rend **pas** `find_for_category_at_date`
générique sur l'exécuteur (son AC-1 ne le dit que de la fonction de liste et de la fonction de contrôle) : cette
story le fait **dans tous les cas** (AC-5, T0) ; si tva1-2a n'est pas fusionnée au démarrage, voir T0. *(Validation
P1 : la fiche attribuait cet accès générique à tva1-2a.)* **Bloque** : tva1-5 (le formulaire d'écriture).

**Modules touchés : quatre** — `kesh-core` (fonctions pures de proposition, de contrôle et de scission), `kesh-db`
(lecture du réglage à la date dans la transaction, accès aux taux, lecture des comptes étendue), `kesh-api` (route de
proposition, refus, avertissements, audit), `kesh-i18n` (messages serveur). Sous la borne de cinq ; le frontend n'est pas
touché (tva1-5).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe ses
écritures par l'API),
je veux que Kesh **refuse à l'enregistrement les codages impossibles** selon le réglage TVA de la date de l'écriture,
**m'avertisse quand la TVA s'écarte de base × taux**, et **propose un code par défaut** par une route de lecture,
afin que **le décompte de TVA puisse, dès TVA-3, se tirer du grand livre seul** (conception § 0, principe 1) sans
qu'aucune écriture sans code ne change de comportement.

## Contexte

Conception finale de la TVA opposable (hors dépôt, cité « conception ») :

- **§ 1.3** — **Ordre de proposition** : code saisi, code de l'article (documents), défaut du compte ; si ce défaut
  n'est pas valide pour la méthode en vigueur à la date, son équivalent pour cette méthode ; à défaut, aucun.
  **Contrôles** à l'enregistrement, avec la date de la ligne et les réglages de l'année : refus (code inactif ou non
  valide pour la méthode ; code imposable ou d'impôt préalable hors assujettissement ; ligne de TVA hors compte de TVA
  ou base sur un compte de TVA ; ligne de TVA en TDFN ou taux forfaitaire ; code de vente au débit d'une charge ; ligne
  `tax` sans base sauf `vat_base_amount` ; groupe à deux codes) et **avertissement** (TVA écartée de base × taux de plus
  d'un centime par ligne de base ; Kesh ne recalcule pas : la TVA déductible est celle qui a été facturée, art. 28
  al. 1 LTVA — cité par la conception, *non relu dans `droit-tva.md`* —, #396 c).
- **§ 3.1, déductibilité** (#393) — la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas au
  compte d'impôt préalable : la ligne de TVA se scinde en une part déductible (compte de TVA) et une part non
  déductible, portée au compte de la charge.
- **§ 9.2, ligne TVA-1** : **refus neufs limités aux champs neufs**.

Principe d'ensemble : **une écriture sans attribut de TVA se comporte exactement comme avant** — mêmes refus, même JSON,
même audit à l'octet, aucune lecture neuve en base. Les colonnes, rôles de compte, formes de requête et contrôles de
**forme** sont ceux de tva1-4a ; cette story ajoute les contrôles **de fond**, qui lisent la base.

## Découpage (2026-12-04) — correspondance avec la fiche mère

Fille de `81-4-ligne-codee-serveur.md` (statut `split`) : partie B. Les AC sont **renumérotés** :

| Cette fiche | Fiche mère |
|---|---|
| AC-1 — Le réglage de la date | AC-8 |
| AC-2 — Fonctions pures (`kesh-core`) | AC-9 |
| AC-3 — Proposition, route de lecture | AC-10 |
| AC-4 — Contrôles à l'enregistrement, refus | AC-11 |
| AC-5 — Avertissement base × taux, et scission | AC-12 |
| AC-6 — `docs/api-external.md` et i18n (part B) | AC-13 (part B) |

Les AC-1 à AC-7 de la mère (schéma, rôles, entités, comptes, API de forme, inventaire, sauvegarde) sont dans tva1-4a ;
leurs références dans le texte ci-dessous se lisent « AC-n de tva1-4a ».

## Acceptance Criteria

**AC-1 — Le réglage de la date.** *(Mère : AC-8.)* Les contrôles et la proposition lisent `vat_settings::status_at(executor,
company_id, date)` de tva1-3 (AC-9 de sa fiche), **dans la transaction** de l'écriture, à la date de l'écriture
(`journal_entries.entry_date`, la seule date ; les lignes n'en ont pas) — dans la transaction par
`vat_settings::status_at_on(&mut **tx, …)` (son pendant sur connexion), à la route de proposition par `status_at_on(&mut *tx, …)` dans sa transaction de
lecture (AC-3).
`StatutTva::NonAssujetti { motif }` (`HorsInscription` ou `AnneeNonReglee`, `kesh-core/src/accounting/vat_settings.rs:425-453`
de tva1-3) ou `Assujetti { reglage.method, … }`. Au `PUT`, la date est celle de l'écriture **après** modification
(`updated.entry_date`), comme pour les taux de l'AC-5 *(validation P3)*. Rien n'est lu en base si aucune ligne de
l'écriture ne porte d'attribut de TVA.

**AC-2 — Fonctions pures (`kesh-core`).** *(Mère : AC-9.)* Le module `crates/kesh-core/src/accounting/vat_lines.rs`, **créé par tva1-4a** (`VatLineRole`, `LineVat`, déclaration et ré-export dans `accounting/mod.rs`) et que cette story complète :
- `proposer_code(entree: EntreeProposition) -> Proposition` : `entree` = code saisi, code de l'article (toujours
  `None` dans cette story : **hors périmètre jusqu'à TVA-5**, le paramètre existe pour l'ordre), défaut du compte
  (`id`, `actif`, `methods`), équivalences du défaut (méthode → code, avec `actif` et `methods` du code cible), statut
  de la date ; `Proposition { code_id: Option<i64>, source: Option<SourceProposition> }`, `SourceProposition` ∈
  `Saisi`, `Article`, `Compte`, `Equivalence`. Règles : le saisi l'emporte ; sinon l'article ; sinon le défaut **s'il
  est actif et valide pour la méthode** ; sinon son équivalent actif et valide pour la méthode ; sinon rien. Société
  **non assujettie** à la date : le défaut est proposé **seulement s'il est actif et admis par le rang 3 de l'AC-4**
  (genre `outside`, ou `sale` sans catégorie de taux), jamais son équivalent (aucune méthode) ; un défaut imposable
  n'est pas proposé (il y serait refusé). La proposition ne propose donc jamais un code que les rangs 1 à 4 des
  contrôles (code, assujettissement, méthode) refuseraient (C-4b-v1-3) ; les rangs 5 à 10 dépendent de la ligne et
  restent jugés à l'enregistrement *(revue de code P1, L-2)*. Tests : chaque branche, défaut inactif, équivalent inactif, équivalent non valide, aucune équivalence
  pour la méthode, non assujettie avec un défaut imposable (rien) et avec un défaut hors champ (proposé).
- `controler_lignes(lignes: &[LigneACoder], statut: &StatutTva, codes: &HashMap<i64, CodeLu>, codes_avant:
  &HashSet<i64>, taux: &HashMap<String, Option<Decimal>>) -> Result<Vec<AvertissementTva>, RefusTva>` : l'ordre des
  refus de l'AC-4, puis les avertissements de l'AC-5. `LigneACoder` = rang 1-based dans la requête, `debit`,
  `credit`, `vat: Option<LineVat>`, `role` (`Option<AccountRole>`) et `account_type` du compte ; `codes` = les codes lus
  (absent de la table = rang 1) ; `codes_avant` = les `vat_code_id` des lignes de l'écriture **avant** la modification
  (vide à la création ; exception C-4-15) ; `taux` = taux à la date **par catégorie** (`None` = aucun taux à la date).
  `RefusTva { code: CodeRefusTva, ligne: usize, groupe: Option<i16>, motif_non_assujetti: Option<MotifNonAssujetti> }`.
  `CodeLu` = ce que les contrôles lisent d'un code : `kind` (`VatCodeKind`), `rate_category`, `methods` (`MethodSet`),
  `active`, `deductible_pct` — construit par le dépôt depuis `VatCode` (`kind()`, `methods()`) ;
  `AvertissementTva` = `code` (`VAT_AMOUNT_DEVIATION` ou `VAT_RATE_MISSING_AT_DATE`), `ligne`, `groupe`, `attendu` et
  `trouve` (`Decimal`, mis en chaîne par la route), `categorie` ; il dérive `Debug` et `Clone`, que
  `JournalEntryWithLines` dérive *(validation P3 : `CodeLu` et les champs d'`AvertissementTva` n'étaient pas définis)*.
  *(Validation P1 : la signature ne permettait ni l'exception du rang 2 ni la lecture du taux par catégorie.)*
  **Nom et types** *(validation P2)* : la fonction se nomme `controler_lignes` dans `vat_lines.rs` (kesh-core) et
  s'appelle **en chemin qualifié** (`vat_lines::controler_lignes`) : `journal_entry_fx::controler_lignes` (kesh-db,
  37-3a, `journal_entry_fx.rs:80`) existe déjà et est appelée aux deux mêmes sites (`journal_entries.rs:747`, `:2166`).
  `LigneACoder.role` et `.account_type` sont les types de **kesh-core** (`chart_of_accounts::{AccountRole, AccountType}`,
  copies assumées de celles de kesh-db, `chart_of_accounts/mod.rs:44-50` : aucune conversion n'existe entre les deux) ;
  le dépôt lit `role` et `account_type` en texte et les parse (`AccountRole` a un `FromStr`, `:169` ; `AccountType` n'a que
  `as_str` : le `FromStr` est à écrire dans kesh-core) **seulement quand le contrôle court** : une valeur que la copie
  de kesh-core ne connaît pas rend `DbError::Invariant` sur une écriture codée, jamais un refus d'une écriture sans TVA
  *(validation P3)*. Les montants d'une ligne : `|débit − crédit|` ; la somme de
  plusieurs lignes : `|Σ (débit − crédit)|` (même sens que la base `B` de l'AC-5).
- `scinder_tva(montant: Decimal, deductible_pct: Decimal) -> (Decimal, Decimal)` : part déductible =
  `line_vat_amount(montant, pct)` (`accounting/vat.rs:40` : `Money::round_to_centimes`, demi loin de zéro — **aucune
  fonction `arrondi_centime` n'existe** ; DRY : on réutilise la fonction, on n'écrit pas un second arrondi), non
  déductible = `montant − déductible` ; somme exacte ; tests à 100, 0, 50, 33,33 et sur des montants à demi-centime.
  *(Validation P2 : la fiche citait une fonction inexistante.)*

**AC-3 — Proposition, route de lecture.** *(Mère : AC-10.)* `GET /api/v1/vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` (tout rôle
authentifié, clés d'API comprises, patron des lectures de `routes/vat_codes.rs`) rend `{ "vatCodeId": n|null,
"source": "account"|"equivalence"|null, "method": "effective"|"net_tax_rate"|"flat_rate"|null }` (`method` `null` hors
assujettissement) ; `accountId` d'une autre société → `404` ; paramètres absents ou mal formés → `400
VALIDATION_ERROR` nommant le paramètre (`date` analysé à la main puis borné par `dates_recues::borner(d, "date")`,
patron du `GET /vat-settings/status` de tva1-3, `routes/vat_settings.rs:612-620` sur sa branche ; test d'une date hors
1000-9999). Les lectures (compte, code, équivalences, code équivalent) se font dans une **transaction de lecture**
ouverte par la route : `find_by_id_for_company` et `equivalences_of_in_tx` (`repositories/vat_codes.rs:108`, `:124`)
prennent une `Transaction` ; le code équivalent se lit par `find_by_id_for_company` (portée par la société) ; le
compte, par `accounts::find_by_id_in_company` (`repositories/accounts.rs:476`), aujourd'hui sur le **pool seul** :
cette story la rend générique sur l'exécuteur (patron de `count_by_company`, même fichier, juste en dessous), le
statut se lit par `status_at_on(&mut *tx, …)` dans la même transaction *(validation P3 : la fonction de lecture du
compte n'était pas nommée et ne prend pas de transaction)*.
Un compte archivé ou non imputable reçoit la proposition comme un autre (lecture seule : c'est l'écriture qui le
refusera) *(validation P2)*. C'est la source unique de la proposition pour tva1-5 (C-4-13). **Le serveur ne recopie jamais d'office** le défaut sur
une ligne reçue sans `vat` : le contrat des clients existants ne change pas (C-4-14, Q-4-4).

**AC-4 — Contrôles à l'enregistrement, refus.** *(Mère : AC-11.)* **Lecture des codes (C-0-4)** : le code de
chaque ligne se lit par la fonction existante, **non verrouillante**, `vat_codes::find_by_id_for_company`
(`repositories/vat_codes.rs:108`) ; aucune lecture verrouillante, aucun verrou de `companies` avancé, aucun rejeu
ajouté. Un code supprimé entre cette lecture et l'`INSERT` des lignes échoue à la clé étrangère (1452), que tva1-4a
traduit en `400 VALIDATION_ERROR` nommant `lines[].vat.codeId` (sans `details.line`) ; un code dont les champs
structurants changent pendant l'écriture fait juger la ligne sur l'état lu — limite écrite par tva1-4a (AC-7, issue
tracée). Pour toute écriture dont une ligne porte `vat`, au `POST` et au `PUT`, dans la transaction :

- **Chemins concernés, ensemble clos** (inventaire de l'AC-6 de tva1-4a) : la saisie (`POST`, par
  `create_with_policy` → `create_in_tx_inner`) et la modification (`PUT`, `update_in_tx`). **La contre-passation est
  exclue** (C-4-10 : elle recopie les attributs sans contrôle) : elle passe pourtant par `create_in_tx_inner`
  (`reverse_in_tx_inner`, `journal_entries.rs:3903`, avec `reverses_entry_id = Some(…)`) ; le contrôle et les
  avertissements n'y courent donc que si `reverses_entry_id.is_none()` — test : une écriture codée d'une date
  assujettie, contre-passée à une date non assujettie (ou d'une méthode où son code n'est plus valide), passe sans
  refus, sans `warnings` et sans `vatWarnings` à l'audit. La conversion entre devises refuse `vat` avant toute
  transaction (C-4a-v1-1) ; les autres chemins de `create_in_tx_inner` passent `vat: None` et ne lisent rien.
  *(Validation P1 : branché tel quel dans `create_in_tx_inner`, le contrôle aurait jugé les contre-passations.)*
- **Point d'insertion au `PUT`** : après le contrôle des comptes (`validate_lines_accounts_in_tx`,
  `journal_entries.rs:269`, étendu pour lire aussi `role` et `account_type` — rien d'autre ; aucune requête ajoutée
  (la première des deux, celle des comptes, gagne deux colonnes ; celle des miroirs ne change pas), au
  même verrou partagé `LOCK IN SHARE MODE`, qui sérialise aussi un changement de rôle ou de type d'un compte avec
  l'`INSERT` des lignes ; la fonction rend en plus de `devises` une table `account_id → (rôle, type)`, **sans** changer
  le type de `devises`, lu par `journal_entry_fx::Contexte` et `take_controlled_currencies` ; elle garde ses **deux**
  appels, que compte `chf_line_lexical.rs:99` — le contrôle de TVA se place à côté de ses appels, il n'en ajoute pas)
  et le contrôle central des devises (étape 6-bis, `:2166`, après la lecture des lignes d'avant,
  qui donne `codes_avant`), **avant** le verrou de période (étape 7, `:2185`). **Au `POST`** l'ordre des étapes n'est
  pas le même : le verrou de période (étape 1-bis, `:704-728`) y précède déjà les comptes (étape 2, `:730-743`) et les devises
  (étape 2-bis, `:745-761`) ; le contrôle se place **après l'étape 2-bis et avant l'étape 3** (compteur, `:763`), donc
  avant la règle anti-doublon (étape 3-bis), qui reste le dernier refus. L'ordre se documente au doc-comment
  d'`update` (`# Ordre des refus`, `:1979-1995`) et au commentaire d'étape de `create_in_tx_inner`. *(Validation P1 :
  la fiche plaçait le contrôle du `POST` « avant `PERIOD_LOCKED` », ce que l'ordre des étapes de la création exclut.)*
- **Ordre des refus** : d'abord les rangs 1 à 8, **ligne par ligne** dans l'ordre de la requête (tous les rangs de la
  ligne 1, puis ceux de la ligne 2…) ; puis les rangs 9 et 10, **groupe par groupe** par numéro de groupe croissant
  (rang 9 puis rang 10 pour un groupe, avant le groupe suivant). Le premier refus rencontré est rendu ; `details.line`
  d'un refus de groupe est la première ligne du groupe dans l'ordre de la requête.
- **Transport** : `controler_lignes` (AC-2) est appelée par le dépôt ; son refus devient une variante neuve de
  `DbError` (`VatLineRefused(RefusTva)`, avec son bras de `DbError::error_code()`, `kesh-db/src/errors.rs:3012`, qui
  rend `RefusTva.code` en `&'static str` ; `DbError` dérive `Debug` et `thiserror::Error` : la variante porte son
  `#[error("…")]`, et `RefusTva` dérive au moins `Debug`). Deux `match` sur `DbError` sont **exhaustifs** et le
  compilateur les fait compléter tous deux : `error_code` et le `match db_err` d'`AppError::into_response`
  (`kesh-api/src/errors.rs:5304-7234`, sans bras `_`) *(validation P3 : la fiche disait `error_code` seul exhaustif)*.
  **Il n'y a pas de variante d'`AppError` dédiée** *(validation P2, qui corrige la P1)* : la route rend l'erreur du
  dépôt par `?`, qui l'enveloppe dans `AppError::Database` (`#[from]`, `errors.rs:207`), et c'est le `match db_err` de
  `AppError::into_response` (`:5304`) qui rend les refus du dépôt (patrons `PeriodLocked`, `:6802`, et la table
  `fx_db_refusal`, `:1838`, bras `:6234`). Cette story ajoute **un bras** à ce `match` — statut `400`, code
  `RefusTva.code`, message par `t_args` (`:94`) — pour les refus d'une ligne, par `line_message` (`:1947`, qui pose
  déjà `$line` et le repli « Ligne n : … » des refus de `fx_db_refusal` ; DRY), par `t_args` avec `$line` et `$group`
  pour les rangs 9 et 10 —, `details` de l'AC-4 — et le range dans une fonction à table
  `vat_line_db_refusal(&DbError)` (patron `fx_db_refusal`, une seule table pour la réponse HTTP et pour un futur
  `FailedProposal`) ; le Dev Agent Record recense les sites touchés (`error_code`, le bras, la table). Une variante
  `AppError` n'y serait jamais produite : aucune conversion `DbError` → `AppError` ne rend de variante dédiée.
  *(Validation P1 : la fiche ne disait pas comment un refus jugé dans le dépôt atteint la route.)*

Le refus est rendu en **`400`** avec `details: { "line": n }` (1-based, comme `ValidationAtLine`) et, pour les refus
de groupe, `"group": g` ; pour le rang 3, `"reason": "not_registered" | "year_not_set"` (le `motif` de
`StatutTva::NonAssujetti`, `MotifNonAssujetti::as_str` de tva1-3), et deux messages distincts (« la société n'est pas
assujettie à cette date » / « l'année n'est pas réglée dans Paramètres → TVA ») : une société inscrite qui n'a pas
réglé son année ne doit pas lire qu'elle n'est pas assujettie (C-4b-v1-2) ; messages i18n
`error-vat-line-not-registered` et `error-vat-line-year-not-set` (liste des onze clés à l'AC-6) dans les **quatre**
catalogues. Codes :

| Ordre | Code | Condition |
|---|---|---|
| 1 | `VAT_CODE_NOT_FOUND` | `codeId` inconnu ou d'une autre société |
| 2 | `VAT_CODE_INACTIVE` | code inactif — **sauf**, au `PUT`, s'il était déjà porté par une ligne de l'écriture avant la modification (C-4-15) |
| 3 | `VAT_CODE_NOT_REGISTERED` | date hors assujettissement (`NonAssujetti`) et code imposable ou d'impôt préalable : genre `sale` avec `rate_category` non nulle, `purchase`, `acquisition`, `correction` (C-4-16) |
| 4 | `VAT_CODE_NOT_VALID_FOR_METHOD` | assujettie et code non valide pour la méthode de l'année (`MethodSet::contains`) |
| 5 | `VAT_TAX_LINE_NOT_ALLOWED` | rôle `tax` et méthode `net_tax_rate` ou `flat_rate` (conception § 1.4) |
| 6 | `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` | rôle `tax` sur un compte dont le rôle n'est ni `VatPayable` ni `VatRecoverable` (C-4-17) |
| 7 | `VAT_BASE_LINE_ON_VAT_ACCOUNT` | rôle `base` sur un compte de rôle `VatPayable`, `VatRecoverable`, `VatPayableDeferred` ou `VatRecoverableDeferred` |
| 8 | `VAT_SALE_CODE_ON_EXPENSE_DEBIT` | code de genre `sale`, ligne au débit, compte de type `Expense` |
| 9 | `VAT_GROUP_MIXED_CODES` | deux codes différents dans un même groupe (par groupe) |
| 10 | `VAT_TAX_LINE_WITHOUT_BASE` | ligne `tax` sans `baseAmount` dans un groupe qui n'a aucune ligne `base` (par groupe) |

Les rangs 4 et 5 ne s'appliquent que si la société est assujettie à la date (ils jugent la méthode, que `NonAssujetti`
ne porte pas) ; les rangs 6 à 10 s'appliquent dans les deux cas. *(Validation P2.)*
Les refus de forme de l'AC-5 de tva1-4a et le refus des rôles différés passent avant. Rien n'est écrit en cas de refus.

**Course d'un changement de réglage TVA pendant l'écriture — limite écrite** *(validation P2, C-4b-p2-1)* :
`status_at_on` est une lecture ordinaire de la transaction (instantané `REPEATABLE READ`, né à la première lecture
ordinaire, étape 0-bis du `POST`), sans verrou, comme la borne du verrou de période (`journal_entries.rs:648`, `:2096`) ;
les écritures des réglages (tva1-3) prennent le verrou de société, que l'écriture comptable ne prend pas. Une
inscription ou une année réglée **validée après cet instantané** n'est donc pas vue : l'écriture est jugée sur le
réglage d'avant, comme si elle avait été enregistrée un instant plus tôt. Le seul effet est une écriture admise sous
l'ancien réglage ; la concordance de TVA-3 la relève, et, dès TVA-4, `409 VAT_PERIOD_FILED` (conception § 9.2) borne
la fenêtre aux périodes non déposées. Un verrou partagé sur les réglages bloquerait chaque écriture derrière toute
modification de réglage, pour un gain nul (même raisonnement que C-0-4). Aucune AC testable de plus (la course ne se
rejoue pas sans bloquer deux transactions) ; la limite s'ouvre en issue (texte au registre), et
`docs/api-external.md` la dit en une phrase (AC-6).
L'exception du `PUT` ne vaut que pour le rang 2 : un code déjà porté par l'écriture mais devenu non valide pour la
méthode, ou porté à une date devenue non assujettie, est refusé aux rangs 3 et 4 même sur un `PUT` qui ne change que
la description (le codage est devenu impossible ; la contre-passation, elle, reste possible).
**Limite écrite — impôt sur les acquisitions hors assujettissement** : le rang 3 refuse un code `acquisition` à une
date non assujettie, suivant la conception (§ 1.3, « code imposable ») et `droit-tva.md` § 5 (« une période non
assujettie ne porte ni TVA due ni impôt préalable ») ; or l'art. 45 al. 2 let. b LTVA (*article non relu dans
`droit-tva.md`*) assujettit à l'impôt sur les acquisitions une personne non inscrite qui acquiert plus de 10 000 CHF
de telles prestations par année civile. Question **Q-4b-1** au registre ; la proposition (refus) est suivie, et le
point s'écrit à `docs/api-external.md` comme limite.
Tests : un test par code (au `POST` et, pour 2, au `PUT`), un test d'ordre (deux refus sur une écriture, le premier
rendu), un test « écriture sans TVA » (réponse JSON, `details_json` d'audit et `vat_warnings` vide **identiques** à ceux
d'une écriture de référence ; la preuve « aucune lecture neuve » est structurelle : la condition d'entrée — au moins une
ligne porte `vat`, et ce n'est pas une contre-passation — est une fonction nommée, testée sur ses trois branches, et
c'est elle seule qui ouvre les lectures du réglage, des codes et des taux), isolation
entre deux sociétés, un test par statut (non assujettie hors inscription, année non réglée — `reason` et message
distincts —, effective, TDFN), le test de contre-passation ci-dessus, un test de `PUT` d'une écriture dont le code est
devenu inactif (admis, rang 2) et d'une dont le code n'est plus valide pour la méthode (refusé, rang 4).

**AC-5 — Avertissement base × taux, et scission.** *(Mère : AC-12.)* Pour chaque ligne `tax` d'un groupe dont le code a une
`rate_category` : taux = `vat_rates` de cette catégorie **à la date de l'écriture**, lu dans la transaction par
`find_for_category_at_date` rendu **générique sur l'exécuteur par cette story** (patron `status_at` / `status_at_on`
de tva1-3 ; aujourd'hui `pool` seul, `repositories/vat_rates.rs:89-108`), sur le prédicat daté unique de tva1-2a
(une catégorie lue une fois par écriture) ; base `B` = `baseAmount` de la ligne s'il est
posé, sinon la somme des lignes `base` du groupe (crédit moins débit en valeur absolue, sens de la ligne `tax`
ignoré) ; attendu = `line_vat_amount(B, taux)` ; si la ligne est sur un compte `VatRecoverable` (ou
`VatRecoverableDeferred`) et que `deductible_pct` < 100, attendu = part déductible de `scinder_tva(attendu, pct)`.
Écart > 0,01 × max(1, nombre de lignes `base` du groupe) → avertissement `{ "code": "VAT_AMOUNT_DEVIATION", "line":
n, "group": g, "expected": "…", "found": "…" }`. Plusieurs lignes `tax` sans `baseAmount` dans un même groupe : elles
se comparent **côté par côté** — la **somme** des lignes du côté de la TVA due (`VatPayable`, `VatPayableDeferred`)
d'une part, celle des lignes du côté de l'impôt préalable (`VatRecoverable`, `VatRecoverableDeferred`) d'autre part,
chaque côté à l'attendu de la somme des lignes `base` avec sa propre part déductible, l'avertissement portant la
première ligne du côté *(revue de code P1, M1, C-4b-rp1-1 : la somme des deux côtés d'une acquisition, de sens
opposés, valait zéro et avertissait chaque acquisition juste)*. **Les rôles différés** (`VatPayableDeferred`,
`VatRecoverableDeferred`) sont classés mais **inatteignables** à l'avertissement : le rang 6 refuse toute ligne `tax`
sur un autre rôle que `VatPayable` ou `VatRecoverable` (81-1c reprend le rang 6) *(revue de code P2, L3)*. **Groupe
sans ligne `tax`** : son `expected` est celui du seul côté de l'impôt préalable (part déductible appliquée), même pour une
acquisition dont la TVA due serait entière *(revue de code P2, L2, C-4b-rp2-1)* ; une ligne `tax` qui porte `baseAmount`
se compare **seule**, à sa propre base, et les autres lignes `tax` du groupe se comparent, côté par côté, à la somme des
lignes `base` *(validation P2 : le mélange n'était pas défini)* ; la tolérance d'une ligne `tax` comparée à son propre
`baseAmount` est de 0,01 (une seule base). Les avertissements se rangent groupe par groupe, par numéro de groupe
croissant, puis dans l'ordre des lignes de la requête (ordre déterministe, que les tests comparent) *(validation P3)*.
**Groupe sans ligne `tax`** (méthode
effective seulement ; en TDFN et en taux forfaitaire, la ligne de TVA n'existe pas, § 1.4) dont le code a une
`rate_category` et dont l'attendu (part déductible comprise pour un code d'achat) n'est pas nul → avertissement
`VAT_AMOUNT_DEVIATION` sur la première ligne `base` du groupe, `found` = `"0.00"` : c'est l'erreur la plus courante,
la TVA oubliée, que la conception range parmi les écarts (§ 1.3 ; concordance, § 3.2) (C-4b-v1-4). *(Validation P1 :
seule une ligne `tax` déclenchait le contrôle.)* Aucun taux à la date pour la catégorie → avertissement
`VAT_RATE_MISSING_AT_DATE` (`line`, `group`, `category`), sans refus (le refus d'un taux absent est l'affaire de
tva1-2a pour les documents). Kesh **ne recalcule rien** et n'écrit aucune ligne de lui-même.
- **Scission** (conception § 3.1) : la part non déductible se porte au compte de la charge par une **ligne ordinaire,
  sans attribut de TVA** (C-4-18, Q-4-1) ; la part déductible est la ligne `tax` sur le compte d'impôt préalable. Le
  serveur la **contrôle** par l'avertissement ci-dessus ; la saisie qui la produit est celle de tva1-5, avec
  `scinder_tva` (exposée par une table de vecteurs de test partagée, à recopier dans le test TypeScript de tva1-5).
- **Réponse** : `POST` et `PUT` portent `warnings: [ … ]` **omis** quand il est vide (le JSON d'une écriture sans
  avertissement ne change pas) ; `JournalEntryResponse` (`routes/journal_entries.rs:210`). Les avertissements
  remontent du dépôt par le retour de `create_with_policy` et d'`update` : `JournalEntryWithLines`
  (`entities/journal_entry.rs:226`) gagne `vat_warnings: Vec<AvertissementTva>` (vide hors contrôle), que la route
  recopie (C-4b-v1-1). *(Validation P2, au code de `40dfe225b`)* : **cinq** sites de construction, tous dans
  `repositories/journal_entries.rs` (`:936`, `:1292`, `:1499`, `:2215`, `:2288`) — aucun dans les tests — ; **une
  déstructuration exhaustive**, `mcp/outils/ecritures.rs:180` (`let JournalEntryWithLines { entry, lines } = e`), qui
  ne compilerait plus : elle prend `..` (le serveur MCP ne rend pas les avertissements, il ne rend que du texte) ;
  la structure dérive `Serialize` et `Deserialize` (`#[serde(rename_all = "camelCase")]`) : le champ porte
  `#[serde(skip)]` — le JSON de l'écriture est celui de `JournalEntryResponse`, jamais cette structure — et
  `AvertissementTva` n'a donc pas besoin de dériver `serde` dans kesh-core. Le champ vaut `Vec::new()` aux lectures
  (`find`, liste) ; le court-circuit no-op y met ceux qu'il a calculés (ci-dessous).
  Les montants des avertissements (`expected`, `found`) s'écrivent par `kesh_core::types::format_two_decimals`
  (`money.rs:115`), jamais par `{:.2}` : la garde `arrondi_centime_garde.rs` (48-11) rougit sur toute précision de
  format ajoutée dans un fichier hors de sa liste. Un `PUT` **no-op** (court-circuit de
  l'étape 8, après les contrôles) rend les avertissements calculés, sans entrée d'audit (il n'en écrit aucune).
- **Audit** (principe 5 de la conception) : les détails de `journal_entry.created` (`repositories/journal_entries.rs:904-915`,
  objet de l'instantané de l'écriture) et de `journal_entry.updated` (`:2276-2286`, objet `{ before, after }`)
  portent la clé `vatWarnings` **à leur racine** quand il en est — absente sinon (octets inchangés).
- Tests : TVA exacte, à un centime (pas d'avertissement), à deux centimes (avertissement), deux bases dans un groupe
  (tolérance 0,02), `baseAmount`, déductible à 50 %, catégorie sans taux à la date, taux 2023 (7,7) pour une écriture
  de 2023 et 8,1 pour 2024, groupe imposable sans ligne `tax` (avertissement en effective, aucun en TDFN), deux lignes
  `tax` dans un groupe, `PUT` no-op avec avertissement, acquisition juste à 100 % et à 50 % (aucun avertissement) et
  acquisition fausse d'un seul côté (revue de code P1, M1).

**AC-6 — `docs/api-external.md` et i18n (part de la story).** *(Correspond à l'AC-13 de la fiche mère, part B.)*
- `docs/api-external.md` : § « Saisir une écriture » / « Modifier une écriture » : les refus de fond (tableau de l'AC-4),
  `warnings` (forme, omis quand vide) ; la route de proposition `GET /vat-codes/proposal` ; tableau des codes d'erreur
  (§ 10) complété des dix codes ; les deux codes d'**avertissement** (`VAT_AMOUNT_DEVIATION`,
  `VAT_RATE_MISSING_AT_DATE`) et leurs champs dans un tableau à part (ce ne sont pas des erreurs) ; « *depuis la
  release de l'Epic 81* » (C-1a-dev-7).
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : **onze** clés `error-vat-line-*`
  par catalogue — les dix codes de l'AC-4, le rang 3 portant deux messages (`not_registered`, `year_not_set`) —, dans
  un **bloc propre** à la story ; chaque message nomme la ligne (`$line`) et, pour les rangs 9 et 10, le groupe
  (`$group`), par `t_args`. Les onze clés *(validation P3 : elles n'étaient pas nommées)* :
  `error-vat-line-code-not-found`, `error-vat-line-code-inactive`, `error-vat-line-not-registered`,
  `error-vat-line-year-not-set`, `error-vat-line-code-not-valid-for-method`, `error-vat-line-tax-line-not-allowed`,
  `error-vat-line-tax-line-not-on-vat-account`, `error-vat-line-base-line-on-vat-account`,
  `error-vat-line-sale-code-on-expense-debit`, `error-vat-line-group-mixed-codes`,
  `error-vat-line-tax-line-without-base` (le motif du rang 3 s'y écrit avec un tiret, `not_registered` →
  `not-registered`, la valeur de `details.reason` gardant le soulignement). Garde-fous, relus et **tranchés**
  *(validation P2, complétés en P3)* : la parité des quatre catalogues
  (`kesh-i18n/src/loader.rs`, `parity_between_locales`), G9 (le repli Rust égale la valeur `fr-CH` de sa clé,
  `crates/kesh-api/tests/textes_coherents.rs` ; étendue aux onze clés par la revue de code P1, L-3 : préfixe commun
  et suite littérale contrôlés séparément) et le maillon 2 de
  `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts` (« les quatre locales déclarent le même jeu de variables
  pour chaque clé » : il parcourt **toutes** les clés de `fr-CH`, celles du serveur comprises — les quatre locales
  portent donc `$line`, et `$group` pour les rangs 9 et 10) s'appliquent et doivent rester verts ; `i18n-keys.test.ts`
  (`sitesTotal`, garde B) ne compte que les sites `i18nMsg` du frontend et `lint-i18n-ownership.js` ne lit que
  `frontend/src/lib/features` : cette story ne touche aucun fichier du frontend, ni l'un ni l'autre ne bouge — `npm run
  lint-i18n-ownership` et `test:unit` (T5) le constatent, sans recompte.
- `docs/api-external.md` dit aussi : la contre-passation recopie les attributs sans contrôle ni avertissement
  (C-4-10) ; `reason` du rang 3 ; la limite de l'impôt sur les acquisitions hors assujettissement (Q-4b-1) ; la limite
  de la course d'un changement de réglage (écriture jugée sur le réglage d'avant l'instantané de sa transaction).
- Manuel utilisateur : **rien dans cette story** (aucun contrôle visible avant tva1-5, qui documente la saisie) ; le
  manuel d'administration ne change pas.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [x] **T0 — Relectures** (AC-1, AC-5) : fusions de tva1-4a, de tva1-3 et de tva1-2a dans la branche de l'epic
  constatées (`status_at` / `status_at_on`, prédicat daté de tva1-2a) ; rendre `find_for_category_at_date` générique
  sur l'exécuteur **dans cette story** (tva1-2a ne le fait pas) ; à défaut de tva1-2a fusionnée, s'appuyer sur le
  prédicat écrit aujourd'hui dans la fonction (`vat_rates.rs:89-108`) et le dire au Change Log ; relire au code les points d'insertion (`create_in_tx_inner`,
  `update_in_tx`, doc-comments d'ordre) ; garde i18n.
- [x] **T1 — Fonctions pures** (AC-2) : tests unitaires de `proposer_code`, `controler_lignes`, `scinder_tva` (rouges),
  puis le module.
- [x] **T2 — Contrôles et avertissements** (AC-1, AC-4, AC-5) : tests e2e par code et par statut (montage de
  `vat_settings` par le dépôt de tva1-3), puis le branchement dans `create_in_tx_inner` (hors contre-passation,
  `reverses_entry_id.is_none()`) et `update_in_tx`, la variante `DbError`, le bras de `AppError::Database` et le champ
  `vat_warnings` (`#[serde(skip)]`, déstructuration du serveur MCP).
- [x] **T3 — Proposition** (AC-3) : tests de la route, puis la route (registres de routes, `audit_route_registry.rs` et
  `admin_pat_denied_e2e.rs`, relus : un registre des lectures, s'il en est un, la reçoit).
- [x] **T4 — Documentation et i18n** (AC-6).
- [x] **T5 — Gates** : nextest **complète** (la story touche `kesh-db`), gate frontend (aucun fichier frontend touché :
  non-régression), E2E partiel des specs touchant les écritures (`journal-entries.spec.ts`,
  `journal-entry-unknown-outcome.spec.ts`, `vat-purchase-assistant.spec.ts`), au dernier commit de code ; ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `0b1a1bf75`)

- **`PUT`** : `modification_guard` (`crates/kesh-db/src/repositories/journal_entries.rs:2118`), comptes (`:2151`), devises
  (`:2166`), verrou de période (`:2185`), lettrage (`:2201`), no-op (`:2214`), `DELETE` (`:2224`), en-tête
  (`:2229-2241`), `insert_lines` (`:2242`), équilibre (`:2245`), audit (`:2276`). `validate_lines_accounts_in_tx`
  (`:269`) ; `create_in_tx_inner` (`:579`).
- **API** : `routes/journal_entries.rs` — `parse_entry_body` (`:667`), `JournalEntryResponse` (`:210`) ; erreurs :
  `AppError::Validation` (`errors.rs:195`, français littéral), `ValidationAtLine` (`:662`), variantes i18n par `t_args`
  (`:94` ; `t` est `:78`) — patron du message seulement : `VatCodeDuplicate` (`:1026`, `:4092`) est une erreur de **route**, non du dépôt ; les refus du dépôt passent par `AppError::Database` (AC-4, Transport). Avertissements non bloquants : aucun sur les écritures ;
  précédents `provider_imports.rs:192` (`ImportWarning`), `bank_statements_manual.rs:79`.
- **Codes** : `VatCode` (`entities/vat_code.rs:22`, `kind()`, `methods()`), `VatCodeEquivalence` (`:64`) ;
  `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`, transaction, **non verrouillante**, celle qui lit le
  code d'une ligne, AC-4, C-0-4), `equivalences_of_in_tx` (`:124`).
- **Taux** : `vat_rates::find_for_category_at_date(pool, company_id, category, date)` (`repositories/vat_rates.rs:89`,
  pool seulement ; tva1-2a écrit le prédicat daté unique sans rendre cette fonction générique — cette story le fait) ; `line_vat_amount` (`kesh-core/src/accounting/vat.rs:40`).
- **Réglages** : `vat_settings::status_at` de tva1-3 (fiche `81-3-reglages-tva-par-annee.md`, AC-9), générique en
  exécuteur (`Acquire`), et `status_at_on(conn, …)` pour une transaction (`repositories/vat_settings.rs:69`, `:82` sur
  sa branche), deux requêtes indexées.
- **Contre-passation** : `reverse_in_tx_inner` (`:3646`) appelle `create_in_tx_inner` (`:3903`) avec
  `reverses_entry_id = Some(…)` ; le contrôle central des devises s'y distingue déjà par `contre_passation:
  reverses_entry_id.is_some()` (`:756`).
- **Assistant d'achat** : `frontend/src/lib/features/journal-entries/vat-purchase.ts` calcule côté client et poste des
  lignes ordinaires ; aucun calcul de TVA côté serveur sur les écritures saisies (inchangé ici).

### Pièges

- **Rien ne change pour une écriture sans TVA** : ni lecture neuve, ni champ neuf au JSON, ni octet neuf à l'audit. Un
  test le constate sur une écriture existante.
- **`registered_to` inclusif, `valid_to` exclusif** (tva1-3, Pièges) : ne pas recopier un prédicat.
- **Le jour** : la date de l'écriture, jamais `state.horloge` ; aucune forme interdite par `date_du_jour_garde.rs`.
- **Ne pas classer « compte de TVA » par numéro** (1170/1171, 2200/2201 : l'impôt anticipé n'est pas la TVA, Story
  18-1) : par le rôle seulement.
- **Propagation** : après tout correctif de revue, greper le symptôme (`VAT_*`, `vat_lines`, `warnings`) sur code,
  fiche, `docs/api-external.md` et les quatre catalogues.

### Choix et questions de cette fiche (registre `epic-81-choix-autonomes.md`)

Choix **C-4-13 à C-4-18** (route de proposition, pas de recopie d'office, code inactif admis au `PUT`, codes refusés hors
assujettissement, « compte de TVA » par le rôle, scission) ; **C-4-19** (le découpage) ; **C-4b-v1-1 à C-4b-v1-4** (validation P1 : avertissements portés par
`JournalEntryWithLines`, motif du non-assujettissement au refus, proposition alignée sur les contrôles hors
assujettissement, groupe imposable sans ligne de TVA averti) ; **C-4b-p2-1 à C-4b-p2-3** (validation P2 : course d'un
changement de réglage, refus rendu par un bras d'`AppError::Database` et non une variante dédiée, `vat_warnings` en
`#[serde(skip)]`) ; **C-4b-p3-1 et C-4b-p3-2** (validation P3 : noms des onze clés et `line_message`, transaction de
lecture unique de la route de proposition). Questions **Q-4-1**, **Q-4-2**, **Q-4-4**, **Q-4-5** ;
**Q-4-6** (dérogation : l'epic compte neuf stories) ; **Q-4b-1** (impôt sur les acquisitions hors assujettissement).

### Project Structure Notes

Fichier neuf : `crates/kesh-api/tests/journal_entries_vat_e2e.rs` (nom
libre). Modifiés : ceux cités aux AC, dont `crates/kesh-core/src/accounting/vat_lines.rs` (créé par tva1-4a, complété ici de ses fonctions). Aucune migration, aucun fichier du frontend.

### References

- Conception finale (hors dépôt) : § 0 (principes 1, 3, 5, 7), § 1.3, § 3.1 (déductibilité), § 9.2 (TVA-1).
- Fiches `81-4a-ligne-codee-schema.md`, `81-1a-codes-tva-serveur.md` (C-1a-rp1-3), `81-3-reglages-tva-par-annee.md`
  (AC-9), `81-2a-taux-a-la-date-serveur.md` (AC-1), fiche mère `81-4-ligne-codee-serveur.md` (`split`).
- `CLAUDE.md` : *Règle de splitting préventif*, *Review Iteration Rule*.

## Notes de version

- **Contrôles de TVA sur les lignes codées (API)** : Kesh refuse les codages impossibles selon le réglage TVA de la
  date de l'écriture (société non assujettie, méthode, ligne de TVA hors compte de TVA, groupe incohérent…) et avertit
  (`warnings`) quand la TVA s'écarte de base × taux. Les écritures sans code ne changent pas.
- **Proposition d'un code** : `GET /api/v1/vat-codes/proposal` rend le code proposé pour un compte et une date
  (défaut du compte, ou son équivalent pour la méthode en vigueur). Kesh ne recopie jamais le défaut d'office.

## Questions produit

Reportées au registre `epic-81-choix-autonomes.md` ; le développement suit la proposition en attendant.

- **Q-4-1** — Part non déductible : ligne ordinaire, sans code, sur le compte de la charge (proposition), ou ligne
  codée (même code, rôle `base`) ? La seconde garde la trace du code mais fausserait la somme des bases du groupe.
- **Q-4-2** — « Compte de TVA » : par le rôle du compte seul (proposition), ou aussi par les désignations des
  paramètres de facturation ?
- **Q-4-4** — Le serveur ne recopie pas d'office le défaut du compte sur une ligne reçue sans code (proposition :
  contrat inchangé pour les intégrations ; la concordance de TVA-3 signalera les lignes de TVA sans code).
- **Q-4-5** — Codes refusés hors assujettissement : `sale` imposables, `purchase`, `acquisition`, `correction`
  (proposition) ; `outside` et les ventes sans catégorie (220, 230…) restent admis.
- **Q-4-6** — Dérogation à la borne de six stories de l'epic (neuf stories, par les découpages de tva1-1, tva1-2 et
  tva1-4). *Proposition suivie* : oui, la découpe n'ajoute rien au périmètre.
- **Q-4b-1** (validation P1) — Impôt sur les acquisitions hors assujettissement : l'art. 45 al. 2 let. b LTVA (*non
  relu dans `droit-tva.md`*) y soumet une personne non inscrite au-delà de 10 000 CHF d'acquisitions par année civile ;
  faut-il admettre les codes `acquisition` à une date non assujettie (rang 3) ? *Proposition suivie* : refus (conception
  § 1.3, `droit-tva.md` § 5), limite écrite à `docs/api-external.md` ; à trancher avant TVA-3 (formulaire).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (skill `bmad-dev-story`, mode non interactif), 2026-12-05.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva14b/` : `cible1` à `cible3` (nextest ciblée), `essai1/`
(première nextest complète, au commit `2cf0947e8`), `final*`, `front-final*`, `e2e-final*` (gates du dernier commit de
code).

### Completion Notes List

**Étape 0 (T0) — relectures, ligne lue citée.**
- tva1-4a fusionnée (`f716b6bb1`) : `crates/kesh-core/src/accounting/vat_lines.rs` porte `pub enum VatLineRole` et
  `pub struct LineVat` ; `JournalEntryLine::vat()` (`entities/journal_entry.rs:238`) ; `insert_lines` lie les quatre
  colonnes.
- tva1-3 fusionnée : `repositories/vat_settings.rs:82`, `pub async fn status_at_on(conn: &mut MySqlConnection,
  company_id: i64, date: NaiveDate)` ; `StatutTva` / `MotifNonAssujetti` à `kesh-core/src/accounting/vat_settings.rs:437`
  et `:456` (la fiche citait `:425-453`, décalage sans effet).
- tva1-2a fusionnée : le prédicat daté unique, `vat_rates.rs:60`, `const PREDICAT_A_LA_DATE: &str = "active = TRUE AND
  valid_from <= ? AND (valid_to IS NULL OR ? < valid_to)"` ; `find_for_category_at_date` (`:226`) était sur
  `pool: &MySqlPool` — rendue générique sur l'exécuteur par cette story (AC-5).
- Points d'insertion relus : au `POST`, `journal_entry_fx::controler_lignes(` (étape 2-bis, `:768` au moment de la
  lecture, `:747` dans la fiche) puis `// Étape 3 : consommer le prochain entry_number au COMPTEUR.` (`:784`) ; au
  `PUT`, étape 6-bis (`:2223`, `:2166` dans la fiche) et `// Étape 7 — verrou de période` (`:2239`) ; doc-comment
  `/// # Ordre des refus` (`:2036`). Les numéros de ligne de la fiche dataient de `0b1a1bf75` ; l'ordre est celui de
  la fiche.
- `accounts::find_by_id_in_company` (`repositories/accounts.rs:495`) : sur `pool: &MySqlPool` — rendue générique.
- Garde i18n : `chf_line_lexical.rs:99`, `assert_eq!(vus.len(), 2, …)` sur `validate_lines_accounts_in_tx` — les deux
  appels sont gardés ; `i18n-entrees-a-variables.test.ts` (maillon 2) parcourt toutes les clés de `fr-CH` : les quatre
  locales portent `$line`, et `$group` pour les rangs 9 et 10.
- C-0-4 (pas de verrou sur les codes) appliquée : le code de chaque ligne se lit par `vat_codes::find_by_id_for_company`,
  non verrouillante.

**Réalisation.**
- AC-2 : `kesh-core/src/accounting/vat_lines.rs` complété — `CodeLu`, `proposer_code` (`EntreeProposition`,
  `Proposition`, `SourceProposition`), `controler_lignes` (`LigneACoder`, `RefusTva`, `CodeRefusTva`,
  `AvertissementTva`, `CodeAvertissementTva`), `scinder_tva`, `tva_attendue` (l'attendu de l'avertissement, C-0-6),
  `controle_tva_requis` (la condition d'entrée, fonction nommée testée sur ses trois branches) ;
  `AccountType: FromStr` dans `kesh-core` (`chart_of_accounts/mod.rs`). Tests : `vat_lines_tests.rs` (31 tests), avec
  la table de vecteurs `VECTEURS_SCISSION` à recopier dans le test TypeScript de tva1-5.
- AC-1, AC-4, AC-5 : `kesh-db/src/repositories/vat_lines.rs` (neuf) — `controler_lignes` (statut par `status_at_on`,
  codes par `find_by_id_for_company`, taux par catégorie par `find_for_category_at_date(&mut **tx, …)`, rôle et type
  analysés seulement quand le contrôle court), `proposer_code`, `code_lu`, `avertissement_json(s)`.
  `validate_lines_accounts_in_tx` lit `role, account_type` dans sa première requête (même verrou partagé, aucune requête
  ajoutée) et rend `(devises, RolesEtTypes)`. Branchement : `create_in_tx_inner` étape 2-ter (après 2-bis, avant 3 ;
  hors contre-passation par `controle_tva_requis(…, reverses_entry_id.is_some())`), `update_in_tx` étape 6-ter (date
  d'après, `codes_avant` lus des lignes d'avant ; avant le verrou de période) ; `# Ordre des refus` d'`update`
  complété. `DbError::VatLineRefused(RefusTva)` et son bras d'`error_code` ; `JournalEntryWithLines.vat_warnings`
  (`#[serde(skip)]`, cinq sites de construction, déstructuration MCP en `..`) ; `vatWarnings` à la racine de l'audit
  (`with_vat_warnings`) ; `PUT` no-op qui rend les avertissements sans audit.
- Transport des refus (C-4b-p2-2) — sites touchés : `DbError::error_code` (`kesh-db/src/errors.rs`, bras
  `VatLineRefused`), le `match db_err` d'`AppError::into_response` (bras `e @ DbError::VatLineRefused(_)`), la table
  `vat_line_db_refusal` (`kesh-api/src/errors.rs`, après `line_message`, qu'elle emploie pour les refus d'une ligne).
- Réponse : `JournalEntryResponse.warnings` (`skip_serializing_if = "Vec::is_empty"`), rempli par
  `From<JournalEntryWithLines>` ; montants par `format_two_decimals`.
- AC-3 : `GET /api/v1/vat-codes/proposal` (`routes/vat_codes.rs::get_vat_code_proposal`, monté avec `GET /vat-codes`,
  tout rôle, clés d'API comprises) ; transaction de lecture terminée par `rollback`. Registres relus :
  `audit_route_registry.rs` ne recense que les routes mutantes, `admin_pat_denied_e2e.rs` les routes
  d'administration ; aucun registre des lectures — rien à y inscrire.
- AC-6 : onze clés `error-vat-line-*` dans un bloc propre des quatre catalogues ; `docs/api-external.md` (tableau des
  ressources, § « Saisir une écriture », tableau du `PUT` passé à 17 lignes, § « Lignes codées TVA » — refus de fond,
  ordre, avertissements, part non déductible, contre-passation, deux limites —, note ¹ᶜ — la proposition —, § 10 — dix
  codes d'erreur et un tableau à part des deux avertissements). Manuel : rien (AC-6).
- Tests e2e : `kesh-api/tests/journal_entries_vat_e2e.rs` (13 tests, montage des réglages par le dépôt de tva1-3).
  Tests de tva1-4a adaptés (C-4b-dev-6).

**Gates réellement exécutés.**
- Tests d'abord, `kesh-core` : 31 tests écrits sur des fonctions à `todo!()`, constatés rouges (`31 failed`, 2 passés —
  les deux tests de tva1-4a du module), puis verts (`33 passed`).
- Ciblés (place 1) : `cible1` (8/28 exécutés avant arrêt, 7 passés, 1 échec : catégorie `custom` des taux du semis, corrigée dans le
  montage du test) ; `cible2` (27/28, 1 échec : un test de tva1-4a changeait le code d'une seule ligne d'un groupe —
  rang 9 —, adapté) ; `cible3` — `journal_entries_vat_e2e`, `journal_lines_vat_e2e`, `journal_lines_vat_repository`
  et `package(kesh-core)` : **586/586**.
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (après C-4b-dev-7).
- Nextest complète, premier essai au commit `2cf0947e8` : **7670/7671**, 20 ignorés — un échec,
  `kesh-i18n loader::tests::les_chemins_cites_aux_catalogues_existent` (« Paramètres → TVA » non reconnu), corrigé au
  commit `8f1db4da1` (carte « TVA » ajoutée aux sections ; chemin italien « Impostazioni ») ; `cargo test -p
  kesh-i18n` : 43/43. Chaîne de gates relancée au commit `8f1db4da1`.
- **Au dernier commit de code `8f1db4da1`** : nextest complète (place 1, base remise à zéro, profil `ci`) **7671/7671
  passés**, 20 ignorés, 5 lents (`final.log`, 1383 s) ; gate frontend (`front.sh`) — `npm run check` rc 0,
  `lint-i18n-ownership` rc 0, `test:unit` **7036 tests, 399 fichiers**, `build` rc 0 ; E2E partiel (place 1, port
  3465) — `journal-entries.spec.ts`, `journal-entry-unknown-outcome.spec.ts`, `vat-purchase-assistant.spec.ts` :
  **31 passés, 6 ignorés, 0 échec**. Aucun fichier du frontend touché : `sitesTotal` non recompté (inchangé).
  Captures d'écran : aucune — aucun contrôle visible (AC-6 ; l'écran est celui de tva1-5).

**Écarts à la fiche.**
- Ordre « tests d'abord » tenu pour `kesh-core` (rouges constatés) ; pour `kesh-db` et `kesh-api`, le code a précédé
  les tests e2e, qui n'ont donc pas été constatés rouges.
- Une modification d'un fichier source (`kesh-api/src/errors.rs`, la table `vat_line_db_refusal`, restructurée en un
  seul `match`) a été faite par un script de remplacement et non par l'outil d'édition, contre la consigne commune ;
  contenu relu après coup, gates complets passés dessus.
- `status_at_on(tx, …)` au lieu de `&mut **tx` (C-4b-dev-7).
- `loader.rs` (`kesh-i18n`, garde des chemins cités) touché : la carte « TVA » de tva1-3 n'y figurait pas.

**Choix** : C-4b-dev-1 à C-4b-dev-9 au registre.

**Issues à ouvrir** (texte proposé, aucune commande `gh` lancée) :
1. « Une écriture codée peut être jugée sur le réglage TVA d'avant un changement validé pendant sa transaction » —
   limite assumée de tva1-4b (C-4b-p2-1), bornée dès TVA-4 par `VAT_PERIOD_FILED` ; écrite à `docs/api-external.md`.
2. Q-4b-1 : « Impôt sur les acquisitions hors assujettissement : admettre un code `acquisition` à une date non
   assujettie (art. 45 al. 2 let. b LTVA) ? » — question produit, à trancher avant TVA-3.

### File List

- `crates/kesh-core/src/accounting/vat_lines.rs` (complété), `crates/kesh-core/src/accounting/vat_lines_tests.rs`
  (neuf), `crates/kesh-core/src/chart_of_accounts/mod.rs`
- `crates/kesh-db/src/repositories/vat_lines.rs` (neuf), `crates/kesh-db/src/repositories/mod.rs`,
  `crates/kesh-db/src/repositories/journal_entries.rs`, `crates/kesh-db/src/repositories/vat_rates.rs`,
  `crates/kesh-db/src/repositories/accounts.rs`, `crates/kesh-db/src/entities/journal_entry.rs`,
  `crates/kesh-db/src/errors.rs`, `crates/kesh-db/tests/journal_lines_vat_repository.rs`
- `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/lib.rs`, `crates/kesh-api/src/routes/journal_entries.rs`,
  `crates/kesh-api/src/routes/vat_codes.rs`, `crates/kesh-api/src/mcp/outils/ecritures.rs`,
  `crates/kesh-api/tests/journal_entries_vat_e2e.rs` (neuf), `crates/kesh-api/tests/journal_lines_vat_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `crates/kesh-i18n/src/loader.rs`
- `docs/api-external.md`, `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, cette fiche,
  `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Change Log

- 2026-12-04 — **Découpage (2026-12-04)** : fille de tva1-4 (partie B de la fiche mère, AC-8 à AC-12 devenus AC-1 à
  AC-5, plus la part B de l'AC-13 devenue AC-6), quatre modules, sans dérogation de modules (choix C-4-19, question
  Q-4-6 pour l'epic). Reprend les choix C-4-13 à C-4-18 de la mère. Dépend de tva1-4a et de tva1-3.
- 2026-12-04 — **Correction (validation P2 de tva1-4a)** : `vat_lines.rs` n'est plus un fichier neuf de cette story —
  tva1-4a le crée (`VatLineRole`, `LineVat`) ; l'AC-2 et les *Project Structure Notes* disent désormais que tva1-4b le
  complète. Aucun autre changement.
- 2026-12-04 — **Correction (validation P4 de tva1-4a)** : l'AC-4 et les Dev Notes lisent le code de chaque ligne par
  `find_by_id_for_company_locked(…, Partage)` (créée par tva1-4a, C-4a-p3-1) et non par `find_by_id_for_company`, avec
  l'ordre `companies` → code : à la création, `companies` en partage avant la première lecture d'un code (seulement si
  une ligne porte `vat`), à la modification, lecture avant le `DELETE` des lignes (C-4a-p4-2). Aucun autre changement.
- 2026-12-04 — **Correction (validation P5 de tva1-4a, décision C-0-4)** : le dispositif de verrous est retiré. L'AC-4
  et les Dev Notes lisent le code de chaque ligne par `find_by_id_for_company` (non verrouillante) ; plus de
  `find_by_id_for_company_locked`, plus d'ordre `companies` → code ni de verrou de `companies` avancé à la création.
  Un code supprimé entre la lecture et l'`INSERT` rend le `400` de la traduction de la 1452 de tva1-4a (`lines[].vat.codeId`) ;
  la fenêtre d'un `PUT` structurant concurrent est une limite écrite par tva1-4a. Aucun autre changement.
- 2026-12-04 — **Validation P1** (passe complète, contexte frais) : **1 HIGH, 8 MEDIUM, 13 LOW** avant remédiation.
  HIGH — la contre-passation passe par `create_in_tx_inner` (`journal_entries.rs:3903`, `reverses_entry_id`
  posé) : branché tel quel, le contrôle l'aurait jugée, contre C-4-10 → exclue par `reverses_entry_id.is_none()`,
  test (AC-4, T2, Dev Notes). MEDIUM — (1) au `POST`, le verrou de période (étape 1-bis) précède comptes et devises :
  « avant `PERIOD_LOCKED` » impossible → après l'étape 2-bis, avant l'étape 3 et l'anti-doublon ; (2) transport du
  refus et des avertissements du dépôt à la route non dit → `DbError::VatLineRefused`, une variante `AppError`,
  `JournalEntryWithLines.vat_warnings` (C-4b-v1-1) ; (3) `find_for_category_at_date` n'est pas rendu générique par
  tva1-2a → cette story le fait dans tous les cas (en-tête, AC-5, T0, Dev Notes) ; (4) signature de
  `controler_lignes` sans les codes d'avant (C-4-15) ni taux par catégorie → `codes_avant`, `taux` par catégorie,
  `LigneACoder` et `RefusTva` définis ; (5) ordre des refus ambigu → rangs 1-8 ligne par ligne, puis 9-10 groupe par
  groupe ; (6) groupe imposable sans ligne `tax` jamais averti → avertissement en effective (C-4b-v1-4) ; (7) rang 3
  sans le motif de tva1-3 (`year_not_set` lu « non assujettie ») → `details.reason`, deux messages (C-4b-v1-2) ;
  (8) impôt sur les acquisitions hors assujettissement (art. 45 al. 2 let. b LTVA) → question Q-4b-1, limite écrite.
  LOW remédiés — `borner` sur `date` de la proposition ; transaction de lecture de la route ; proposition hors
  assujettissement alignée sur le rang 3 (C-4b-v1-3) ; `default_vat_code_id` retiré de la lecture des comptes ;
  `PUT` no-op ; plusieurs lignes `tax` d'un groupe ; ligne d'un refus de groupe ; rangs 3-4 sans exemption au `PUT` ;
  emplacement de `vatWarnings` à l'audit ; `t_args` `:94` ; garde G9 ; specs E2E nommées ; art. 28 cité comme non relu
  dans `droit-tva.md`. Symptômes grepés dans la fiche et le registre (`PERIOD_LOCKED`, `default_vat_code_id`,
  `générique`, `hors saisi`, `HashMap<i64`, `:78`, `journal-entries*`). Rapport hors dépôt (`tva1-4b-validate-p1.md`).
- 2026-12-04 — **Validation P2** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW** avant
  remédiation. MEDIUM — (1) transport du refus faux : aucune conversion `DbError` → `AppError` ne rend de variante
  dédiée, les refus du dépôt passent par `AppError::Database` et le `match db_err` (`errors.rs:5304`, patrons
  `PeriodLocked`, `fx_db_refusal`) → un bras et une table `vat_line_db_refusal`, un seul `match` exhaustif
  (`error_code`) (C-4b-p2-2) ; (2) `JournalEntryWithLines` : « dix littéraux » faux (cinq sites, aucun dans les tests),
  déstructuration exhaustive du serveur MCP (`ecritures.rs:180`) qui ne compilerait plus, structure `Serialize` /
  `Deserialize` → `#[serde(skip)]` (C-4b-p2-3) ; (3) `arrondi_centime` n'existe pas → `line_vat_amount` (DRY), et garde
  d'arrondi 48-11 (`format_two_decimals`) ; (4) course d'un changement de réglage TVA pendant l'écriture non traitée →
  limite écrite, lecture non verrouillante (C-4b-p2-1) ; (5) garde-fous i18n : « dix motifs » contredisait les deux
  messages du rang 3 (onze clés) et `sitesTotal` / propriété des clés étaient laissés à « relire » → tranchés (frontend
  intouché). LOW remédiés — nom `controler_lignes` en collision avec celui de `journal_entry_fx` (chemin qualifié) ;
  types `AccountRole` / `AccountType` de kesh-core et retour de `validate_lines_accounts_in_tx` (table à part, deux
  appels gardés pour `chf_line_lexical.rs`) ; rangs 4 et 5 hors assujettissement ; montant d'une ligne `tax`, somme et
  mélange avec `baseAmount` ; preuve de « aucune lecture neuve » rendue décidable ; compte archivé à la proposition,
  codes d'avertissement à `docs/api-external.md`. Symptômes grepés dans la fiche (`variante dédiée`, `arrondi_centime`,
  `dix littéraux`, `trois sites`, `AppError`, `sitesTotal`) : l'entrée P1 ci-dessus est l'historique, laissée telle
  quelle. Rapport hors dépôt (`tva1-4b-validate-p2.md`).
- 2026-12-04 — **Validation P3** (passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW** avant
  remédiation ; les remédiations de la P2 (transport par `AppError::Database` et `vat_line_db_refusal`,
  `JournalEntryWithLines` et `#[serde(skip)]`, `line_vat_amount` et `format_two_decimals`, course du réglage, garde-fous
  i18n) relues au code : justes, aucun défaut n'en vient. LOW remédiés — (1) le `match db_err` d'`AppError::into_response`
  (`errors.rs:5304-7234`) est exhaustif lui aussi : « `error_code` seul exhaustif » corrigé, `#[error]` de la variante ;
  (2) le maillon 2 de `i18n-entrees-a-variables.test.ts` lit toutes les clés de `fr-CH` et s'applique aux onze clés ;
  (3) lecture du compte de la route de proposition : `accounts::find_by_id_in_company` (`:476`) est sur le pool seul →
  rendue générique, statut par `status_at_on` dans la même transaction (AC-1 aligné) ; (4) les onze clés nommées, refus
  d'une ligne par `line_message` (`errors.rs:1947`, DRY) ; (5) `CodeLu` et les champs d'`AvertissementTva` définis
  (`Debug`, `Clone`) ; (6) date du `PUT` (`updated.entry_date`), tolérance d'une ligne à `baseAmount`, ordre des
  avertissements ; (7) chemin de `StatutTva` (kesh-core), colonne `account_type`, deux requêtes de
  `validate_lines_accounts_in_tx` (aucune ajoutée), parse du rôle et du type seulement quand le contrôle court.
  Symptômes grepés dans la fiche et le registre (`seul \`match\``, `error-vat-line-<`, `par \`status_at\``,
  `` `type` en texte ``, `requête reste une`) : seule reste l'entrée P2 ci-dessus, historique. Rapport hors dépôt
  (`tva1-4b-validate-p3.md`).
- 2026-12-05 — **Développement** (statut `review`). Étape 0 (T0), lignes lues : `vat_settings.rs:82` `pub async fn
  status_at_on(conn: &mut MySqlConnection, …)` (tva1-3) ; `vat_rates.rs:60` `const PREDICAT_A_LA_DATE` et `:226`
  `find_for_category_at_date(pool: &MySqlPool, …)` (tva1-2a fusionnée ; fonction rendue générique ici) ;
  `accounts.rs:495` `find_by_id_in_company(pool: &MySqlPool, …)` (rendue générique) ; points d'insertion relus aux
  lignes `:768` / `:784` (`POST`) et `:2223` / `:2239` (`PUT`), `# Ordre des refus` `:2036` — l'ordre de la fiche tient,
  ses numéros de ligne dataient de `0b1a1bf75` ; `chf_line_lexical.rs:99` (deux appels de
  `validate_lines_accounts_in_tx`, gardés). Commits : `8a5b6cf81` (code et tests), `2cf0947e8` (API externe, registre),
  `8f1db4da1` (garde des chemins cités : carte « TVA » ; chemin italien — dernier commit de code). Gates au dernier
  commit de code : nextest complète 7671/7671, front (check, lint, Vitest 7036/399 fichiers, build) vert, E2E partiel
  31 passés, 6 ignorés. Choix C-4b-dev-1 à C-4b-dev-9 ; écarts et issues à ouvrir au Dev Agent Record. Aucune
  migration.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A, contexte frais, lecture seule) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 8 LOW**. Prémisses relues au code avant remédiation.
  **Corrigés** — M1 (prémisse confirmée : `vat_lines.rs`, `montant(sans_base.iter().copied())` = `|Σ (débit −
  crédit)|`, et `pct(Some(premiere))` sur la seule première ligne) : les lignes `tax` sans `baseAmount` se comparent
  désormais **côté par côté** (TVA due / impôt préalable, différés compris), chacune avec sa part déductible ; une
  acquisition juste n'est plus avertie ; AC-5 amendée, `docs/api-external.md` (§ « Lignes codées TVA », tableau des
  avertissements du § 10), choix C-4b-rp1-1 ; tests `une_acquisition_juste_n_est_pas_avertie` et
  `une_acquisition_fausse_est_avertie_par_cote` (kesh-core, **constatés rouges** avant le correctif : `trouve` 0.00) et
  `l_acquisition_se_compare_cote_par_cote` (e2e, 100 % et 50 %, non constaté rouge). M2 (prémisse confirmée :
  `journal_entries.rs` étape 1-bis, `return Err(DbError::PeriodLocked` avant l'étape 2 et l'étape 2-ter) :
  `docs/api-external.md` dit l'ordre du `POST` (après le verrou de période, les comptes et les devises, avant
  l'anti-doublon) et celui du `PUT` (avant le verrou de période). L-1 : « Les rangs 1 à 8 ». L-2 : la proposition ne
  propose pas un code que les rangs 1 à 5 refuseraient (doc ¹ᶜ et AC-2). L-3 : G9 étendue aux onze clés
  `error-vat-line-*` (préfixe du catalogue contre le gabarit du code, suite littérale une fois dans `errors.rs`,
  variables du préfixe dans les quatre locales ; C-4b-rp1-2, revient sur C-4b-dev-9), AC-6 complétée. L-4 :
  `la_proposition_d_un_code` appelle aussi la route en rôle Consultation et par une clé d'API `read`. L-5 :
  `une_ecriture_sans_tva_ne_change_pas` compare chaque valeur de la réponse du `POST` et du `PUT` à la lecture
  (`GET`), et l'audit (`created`, `updated`) à l'instantané attendu, valeur pour valeur. L-6 : disparu avec M1 (test
  d'ordre inversé). **Rien à faire** — L-7 (écart de méthode déjà déclaré au Dev Agent Record, contenu correct).
  **Hors périmètre** — L-8 (juridiction de l'addendum de conception : rang 6 et lecture du taux), repris par la story
  81-1c (C-0-10) ; aucune issue. Symptômes grepés sur le dépôt (`somme de leurs`, `se comparent ensemble`, `avant le
  verrou de période et`, `lignes 1 à 8`, `refuserai`) : seuls restent la fiche mère tva1-4 (historique) et des
  occurrences sans rapport. Production touchée : `kesh-core/src/accounting/vat_lines.rs` seul ; aucun fichier de
  `kesh-db`, du frontend ni des catalogues. **Gates** : `cargo fmt --check` vert ; `cargo clippy --workspace
  --all-targets -D warnings` rc 0 ; nextest ciblée (`journal_entries_vat_e2e`, `textes_coherents`, `vat_lines` de
  kesh-core) 99/99 ; nextest **complète** (place 1, profil ci) **7674 passés**, 20 ignorés, 6 lents (1412 s). Gate
  frontend et E2E non relancés : aucun fichier du frontend, aucun écran touché.
- 2026-12-05 — **Revue de code P2** (passe complète, modèle B, contexte frais, lecture seule) : **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 6 LOW**. Prémisses relues au code avant remédiation. **Corrigés** (lot unique des LOW du périmètre) — L1
  (prémisse confirmée : `vat_lines.rs`, doc-comment de `proposer_code`, « jamais un code que `controler_lignes`
  refuserait ») : « les rangs 1 à 5 de `controler_lignes` ». L2 (prémisse confirmée : branche `impots.is_empty()`,
  `tva_attendue(base_des_lignes, taux, pct(true))`) : comportement gardé, écrit à l'AC-5, à `docs/api-external.md` et
  en commentaire, choix C-4b-rp2-1, test `la_tva_oubliee_d_une_acquisition_s_attend_du_cote_prealable`. L3 (prémisse
  confirmée : rang 6 `matches!(l.role, Some(VatPayable | VatRecoverable))`) : doc-comment de
  `est_cote_impot_prealable`, AC-5 et choix C-4b-rp2-2 disent les bras différés inatteignables ; rang 6 non touché
  (81-1c). L4 (prémisse confirmée : `matches(...).count() == 1` seul) : G9 exige désormais que la clé soit suivie de sa
  suite dans `errors.rs` (expression régulière clé puis suite). L5 : tests `deux_lignes_d_un_meme_cote_d_une_acquisition_se_somment`
  et `une_acquisition_a_base_declaree_d_un_seul_cote`. Les tests de L2 et L5 verrouillent un comportement déjà juste :
  ils ne rougissent pas sans correctif, et n'ont pas été constatés rouges. **Hors périmètre, renvoyé** — L6 (acquisition
  d'un seul côté non avertie ; conception, à décider avec tva1-5/6) : texte d'issue dans le rapport de la passe de
  remédiation, aucune issue ouverte. Production touchée : commentaires seuls de `kesh-core/src/accounting/vat_lines.rs`
  (aucune ligne exécutable) ; ni `kesh-db`, ni frontend, ni catalogues. Symptômes grepés (`refuserait`, `différés
  compris`, `la TVA oubliée`) : le « différés compris » du rang 7 (base sur compte de TVA) est juste et reste.
  **Gates** : `cargo fmt --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; nextest ciblée
  (place 1 : package `kesh-core`, binaires `textes_coherents` et `journal_entries_vat_e2e`) **627 passés sur 627**, dont
  les trois tests neufs. Gate complet, frontend et E2E non relancés : aucun code exécutable de production, aucun
  frontend, aucun écran touchés.

### Clôture de la revue de code (2026-12-05)

P1 complète (modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 8 LOW, remédiée (`e9dd70993`, règle de l'avertissement côté par côté, C-4b-rp1-1) ; P2 complète (modèle B, la remédiation changeait une règle métier) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, lot des LOW du périmètre (`0959a6e4a`), L6 en issue ; P3 ciblée sur ce lot : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW (rangs 1 à 4 pour la proposition, le rang 5 dépendant du rôle de la ligne), corrigé par l'orchestrateur dans des commentaires et la documentation seulement. Boucle close. L-8 de la P1 (juridiction) reprise par 81-1c (C-0-10). Prompts versionnés hors dépôt (`81-4b-review-p1.md` à `-p3.md`). Statut `done`.
