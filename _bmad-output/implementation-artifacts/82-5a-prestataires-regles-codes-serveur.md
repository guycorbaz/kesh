# Story 82-5a : Prestataires et règles de rapprochement codés — serveur

Status: done

<!-- Fille de `82-5-prestataires-regles-codes.md` (mère `split`, 2026-12-05, choix C-82-5-1). Les lignes citées valent
     à `4b904e8f6` (branche `epic/82-saisie-recodage` : Epic 81 avec 81-1a, 81-2a, 81-3 fusionnées ; sans le code de
     81-4a, 81-4b, 81-5a). Ce qui n'existe pas encore se cite par la fiche qui le promet. -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, ligne TVA-2.5). **Branche** : `story/82-5a-prestataires-regles-codes-serveur`, partie de
`epic/82-saisie-recodage` **après la fusion, dans la branche de l'epic, de 81-4a et de 81-4b** (voir Dépendances).
**Issue** : refs #1605 (aucune fermeture ; commits et PR en `refs #1605`). **Migration** : aucune — aucune colonne,
aucune table ; une fiche qui en exigerait une serait un défaut. **Bloque** : 82-5b (écrans).

**Modules touchés : quatre** *(validation P2 : trois, avant que la décision C-82-0-5 impose la lecture du compte désigné et que le défaut du compte rejoigne la lecture de la contrepartie)* — `kesh-core` (fonctions pures : TVA comprise, plan de codage ; déplacement de
`double_option`), `kesh-db` (deux lectures : les réglages de facturation **sans création ni verrou**, `company_invoice_settings::find_by_company`, AC-2 *(validation P3)* ; la colonne `default_vat_code_id` ajoutée à `CounterpartyAccount`, AC-2), `kesh-reconciliation` (champ de proposition et de revue), `kesh-api` (acceptation, écriture, revue,
propositions de rapprochement, audit ; `compte_tva_designe` de 82-1a AC-3, si cette story arrive la première). *(Recompté à la validation P1 : `kesh-reconciliation` porte aussi les sites
de construction de `Proposal::Fee` / `Rule` et de `CardGroupProposal`, que le champ neuf touche — même module.)* `kesh-db` : **deux ajouts de lecture, sans migration ni écriture** (les autres lectures sont celles de 81-3, 81-4a et 81-4b) ; si T0 constate qu une lecture de plus manque, le compte passe à cinq, à la borne (découpage à examiner). `kesh-i18n` et le frontend : non (82-5b) — sauf si T0 constate que la garde de 81-5a (`vat-refusals.test.ts`) relève les codes de cette story (AC-9, C-82-5-26) : la ligne de `AUTRES_CODES_VAT` qui les classe est alors écrite ici, le frontend devient le cinquième module, à la borne, et `npm run test:unit` entre au gate.

## Dépendances

| Story | État au 2026-12-05 | Ce que cette fiche en attend |
|---|---|---|
| **81-3** — réglages par année | **fusionnée** sur la branche (`b293a4a8c`) | `vat_settings::status_at_on(&mut **tx, company_id, date)` (`crates/kesh-db/src/repositories/vat_settings.rs:82`) ; `StatutTva::{NonAssujetti { motif }, Assujetti { inscription, reglage }}` (`crates/kesh-core/src/accounting/vat_settings.rs:456-465`), `reglage.method` (`ReglageAnnee`, `:254`) |
| **81-1a** — codes TVA | **fusionnée** | `vat_codes::find_by_id_for_company` (`repositories/vat_codes.rs:108`), `equivalences_of_in_tx` (`:124`) ; `VatCode::kind()` (`entities/vat_code*.rs:42`), `rate_category`, `deductible_pct` |
| **81-2a** — taux à la date | **fusionnée** | prédicat daté unique de `vat_rates.rs` ; `find_for_category_at_date` (`repositories/vat_rates.rs:226`, aujourd'hui sur `&MySqlPool`) |
| **81-4a** — ligne codée, schéma | code en **review** sur `story/tva1-4a-ligne-codee-schema` (fiche `81-4a-ligne-codee-schema.md`, statut `review`) | `NewJournalEntryLine.vat: Option<LineVat>` sans `Default` (AC-3 de sa fiche ; `entities/journal_entry.rs:291` de sa branche) ; `LineVat { code_id, role: VatLineRole, group: i16, base_amount }` (`kesh-core/src/accounting/vat_lines.rs:77-88` de sa branche) ; `vat: None` posé par elle aux sites de `provider_accept.rs`, `wise.rs`, `reconciliation.rs` (inventaire de son AC-6, ligne « prestataires (`provider_accept.rs:1616`), Wise (`wise.rs:1159`) », « rapprochements (`routes/reconciliation.rs:…:4555…`) ») — constaté au code de sa branche (`provider_accept.rs:1584`, `wise.rs:855`) ; `defaultVatCodeId` des comptes (AC-4). *(Les rôles de compte `VatPayable` et `VatRecoverable` existent déjà sur cette branche, singletons : `crates/kesh-db/src/entities/account.rs:98-100`, `is_singleton` `:157-168` — validation P1.)* Une ligne en devise **peut** être codée (sa fiche, « Une ligne en devise peut être codée ; `vat_base_amount` est en CHF ») |
| **81-4b** — contrôles et proposition | fiche **ouverte** (`81-4b-ligne-codee-controles.md`, statut `drafted`), non développée | `vat_lines::proposer_code(EntreeProposition) -> Proposition { code_id, source }` (AC-2 : saisi, article, défaut du compte s'il est actif et valide pour la méthode, son équivalent, sinon rien ; non assujettie : défaut seulement s'il est `outside` ou `sale` sans catégorie) ; `scinder_tva(montant, pct)` (AC-2) ; `CodeLu` ; `find_for_category_at_date` **rendu générique sur l'exécuteur** (AC-5) ; `accounts::find_by_id_in_company` générique (AC-3) ; la séquence de lecture de la route `GET /api/v1/vat-codes/proposal` (AC-3) ; **le contrôle `vat_lines::controler_lignes` dans `create_in_tx_inner`** pour toute écriture dont une ligne porte `vat`, hors contre-passation (AC-4 : « les autres chemins de `create_in_tx_inner` passent `vat: None` et ne lisent rien ») ; `DbError::VatLineRefused(RefusTva)` et **la table `vat_line_db_refusal(&DbError)`**, « une seule table pour la réponse HTTP et pour un futur `FailedProposal` » (AC-4) ; `JournalEntryWithLines.vat_warnings` (AC-5) |
| 81-5a — formulaire | fiche ouverte (`drafted`) | rien côté serveur ; 82-5b reprend ses présentations (code, ligne de TVA, scission) |
| 82-1a — assistant de TVA, route | fiche ouverte (parallèle, `82-1a-assistant-tva-route.md`) | **la même fonction pure** : son AC-1 promet `kesh_core::accounting::vat::vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal` (`gross × rate / (100 + rate)`, arrondi par `Money::round_to_centimes`, ré-exportée à côté de `line_vat_amount`). La première des deux stories arrivée l'écrit **sous ce nom et cette signature** ; l'autre l'appelle (DRY, C-82-5-4). *(Validation P1 : la fiche nommait `tva_comprise`, doublon de la même formule dans le même fichier.)* **Le compte de TVA : une seule fonction partagée** (décision de l'orchestrateur C-82-0-5, qui tranche Q-82-5-22 *— validation P2*) : le compte **désigné** dans les réglages de facturation (`default_vat_payable_account_id` à la vente, `default_vat_recoverable_account_id` à l'achat), contrôlé par son rôle (`VatPayable` / `VatRecoverable`) — **la fonction de 82-1a AC-3, sous son nom, sa signature et son type** *(validation P3 : la fiche nommait un `vat_tax_account_in_tx` rendant `CompteTva`, que 82-1a n'a pas)* : `crate::vat_tax_account::compte_tva_designe(conn: &mut MySqlConnection, company_id: i64, reglages: &CompanyInvoiceSettings, role: AccountRole) -> Result<CompteTvaDesigne, AppError>`, module `crates/kesh-api/src/vat_tax_account.rs`, `CompteTvaDesigne::{Designe(Account), NonDesigne, MauvaisRole}` (le compte **lu** est rendu ; archivé ou non imputable reste `Designe`, c'est l'appelant qui en juge). Elle **ne lit pas** les réglages : chaque appelant les lit à sa façon — 82-1a par `get_or_create_default` sur le pool, cette story par une lecture sans création dans sa transaction (AC-2, C-82-5-25). Le `CompteTva` de `kesh-core` (82-1a AC-2) n'est pas employé ici. La première des deux stories arrivée écrit `compte_tva_designe` avec ses tests ; l'autre l'appelle (DRY, comme `vat_from_gross`). Les motifs de refus reprennent ceux de 82-1a (`not_configured`, `wrong_role`), plus `account_unusable`, propre à cette story (AC-6) |
| 88-1b — refus `ACCOUNT_FROZEN` | **done** sur `epic/tva-8-gels` (non fusionnée ici) | rien : fichier commun. Elle ajoute un bras `DbError::AccountFrozen` à `provider_accept.rs::entry_refusal` et à l'`if let` d'`accept_one_rule` ; cette story y ajoute le sien. Le second arrivé garde les deux |

## Story

En tant qu'**utilisateur assujetti qui accepte les propositions de ses comptes PayPal, Stripe ou Wise, ou applique une
règle de rapprochement** (et d'intégrateur qui passe ces acceptations par l'API),
je veux que l'écriture passée **porte le code TVA proposé par le compte de contrepartie** et, en méthode effective,
**la ligne de TVA tirée du montant TVA comprise**, que la revue me **montre** ce code avant d'accepter et que je
puisse en **donner un autre ou aucun**,
afin que ces opérations entrent dans le décompte tiré des lignes codées (TVA-3) sans recodage.

## Contexte

- Aujourd'hui l'écriture d'un prestataire a **deux lignes sans TVA** : « Journal Banque, date de la transaction, deux
  lignes : compte du plan du compte de prestataire et contrepartie … Aucun code TVA. »
  (`crates/kesh-api/src/routes/provider_accept.rs:58-65`, construites `:1578-1604`, écrites `:1616`) ; celle d'une
  règle de rapprochement bancaire aussi (`build_journal_entry_for_counterparty`, `crates/kesh-reconciliation/src/manual.rs:68`,
  appelée `crates/kesh-api/src/routes/reconciliation.rs:4741`, écrite `:4750`) ; le paiement par carte groupé de Wise
  écrit ses lignes lui-même (`crates/kesh-api/src/routes/wise.rs:843-856`, `:1139-1159`).
- **Le montant d'une transaction de prestataire ou de banque est un montant payé, donc TVA comprise**, quelle que soit
  la convention de saisie de l'année (`prices_include_vat`, qui ne règle que les documents ; C-82-5-3).
- **Les écritures de paiement sont en rôles ordinaires**, même en mode « reçu » (conception § 1.5, dernier point).
- **Principe** : une transaction dont la contrepartie **n'a pas de code par défaut** s'écrit **exactement comme
  avant** (deux lignes, `vat: None`, même JSON, même audit). Aucun compte n'a de défaut avant 81-4a : le comportement
  ne change pour un client d'API existant que lorsque l'utilisateur pose un défaut (C-82-5-10). Le serveur suit en
  cela l'epic (« des lignes codées là où le compte de contrepartie porte un défaut ») et le principe 3 de la
  conception (« le code par défaut du compte se **recopie** sur la ligne à la saisie ») ; 81-4b C-4-14 (« le serveur
  ne recopie jamais d'office le défaut sur une ligne reçue sans `vat` ») vise la saisie d'écriture, où le client
  envoie ses lignes : ici, c'est le serveur qui compose l'écriture, et l'**acceptation** de la proposition est la
  confirmation que le principe 6 exige (la revue montre le code avant, AC-7). ⚠️ **C'est un changement de contrat
  pour un client d'API existant** qui accepte sans `vatCodeId` : dès qu'un défaut est posé, ses écritures portent un
  code et, en méthode effective, une ligne de TVA ; il est écrit comme tel à `docs/api-external.md` (AC-9) et soumis
  au mainteneur (Q-82-5-21) *(validation P1)*. La conception classe TVA-2 « sans rupture », release de type `c`
  (§ 9.2, § 9.3) : le changement ne vaut qu'après un geste de l'utilisateur sur un champ neuf de TVA-1
  (`defaultVatCodeId`), et `"vatCodeId": null` garde l'écriture d'avant ; si le mainteneur le juge une rupture
  (Q-82-5-21), le type de la release de l'epic se revoit avec lui *(validation P3)*.

## Acceptance Criteria

**AC-1 — Fonctions pures (`kesh-core`).**
- **TVA d'un montant TVA comprise** : `kesh_core::accounting::vat::vat_from_gross(gross: Decimal, rate_percent:
  Decimal) -> Decimal` — **la fonction de 82-1a AC-1**, même nom, même signature, écrite par la première des deux
  stories arrivée, appelée par l'autre (DRY, C-82-5-4) : `tva = Money::new(gross × taux ÷ (100 + taux)).round_to_centimes()`
  (demi loin de zéro, `crates/kesh-core/src/types/money.rs:66-71` ; aucun second arrondi) ; cette story pose
  `base = montant − tva` : **la base absorbe l'arrondi** et `base + tva = montant` exactement. Doc-comment (ajouté par
  cette story si 82-1a l'a écrite sans lui) : l'écart au contrôle de 81-4b (`line_vat_amount(base, taux)`,
  `accounting/vat.rs:40`) est **au plus d'un centime** — soit `x = m·t/(100+t)`, `tva = x + e` avec `|e| ≤ 0,005`, alors (`m − x = 100·x/t`) `base·t/100 = x − e·t/100`, donc `base·t/100 − tva = −e·(1 + t/100)` et `|base·t/100 − tva| ≤ 0,005·(1 + t/100) ≤ 0,01` pour tout `t ≤ 100` *(validation P4 : la majoration « 0,0055 » supposait `t ≤ 10` sans le dire)* ; `line_vat_amount(base)` est l'arrondi de `base·t/100`, à au plus 0,005 de lui, donc à au plus 0,015 de `tva`, et, les deux valeurs étant sur la grille du centime, `|line_vat_amount(base) − tva| ≤ 0,01` —, ce qui est sous la tolérance de l'avertissement `VAT_AMOUNT_DEVIATION` (> 0,01) **pour un groupe qui porte une ligne de TVA** : aucun avertissement par construction. **Exception, groupe sans ligne de TVA** *(validation P4)* : 81-4b avertit sans tolérance dès que l'attendu déductible n'est pas nul ; pour `BaseEtNonDeductible`, un écart d'un centime peut donc le produire (0,20 à 8,1 : `tva` 0,01 mais `line_vat_amount(0,19)` 0,02 ; à 33,33 %, la part déductible écrite est 0,00, l'attendue 0,01), **et de même pour un `BaseSeule` né d'une `tva` nulle en méthode effective** *(validation P5)* : `tva` = 0 donne `x < 0,005`, mais `base·t/100 = m·t/100` peut atteindre `0,005·(1 + t/100)` et s'arrondir à 0,01 (0,20 à 2,5 : `tva` = arrondi de 0,004878 = 0,00, `BaseSeule`, `line_vat_amount(0,20 ; 2,5)` = arrondi de 0,005 = 0,01) — l'exception vaut donc pour **tout groupe sans ligne de TVA dont l'attendu 81-4b n'est pas nul** — avertissement non bloquant, remonté dans `warnings`, limite écrite (C-82-5-28). **Scission** : la part déductible
  comparée par 81-4b est celle de `scinder_tva(line_vat_amount(base), pct)`, la ligne écrite celle de
  `scinder_tva(tva, pct)` ; deux montants distants d'au plus 0,01, multipliés par `pct ≤ 100 %` puis arrondis au
  centime, restent distants d'au plus 0,01 : même conclusion *(validation P1 : la preuve ne couvrait pas la scission)*.
  Tests (vecteurs, sur `(montant − vat_from_gross, vat_from_gross)`) : 108,10 à 8,1 → (100,00 ; 8,10) ; 10,00 à 8,1 →
  (9,25 ; 0,75) ; 1,00 à 2,6 → (0,97 ; 0,03) ; 0,01 à 8,1 → (0,01 ; 0,00) ; 1000,00 à 7,7 → (928,51 ; 71,49) ; taux 0 →
  (montant ; 0) ; et une boucle de propriété sur 1 à 100 000 centimes à 8,1 / 2,6 / 3,8 / 7,7 / 2,5 / 3,7 : somme exacte,
  `|line_vat_amount(base, t) − tva| ≤ 0,01`, et, à 50 % et 33,33 % déductibles, l'écart des parts déductibles ≤ 0,01 ; sonde : le vecteur 0,20 à 8,1 à 33,33 % rend `BaseEtNonDeductible` et un attendu 81-4b non nul, le vecteur 0,20 à 2,5 rend `BaseSeule` et un attendu 81-4b de 0,01 (chaque test nomme l'exception ; *validation P5*).
- `kesh_core::accounting::vat_lines::planifier_codage(entree: EntreePlan) -> Result<PlanCodage, RefusPlan>` :
  `EntreePlan` = montant CHF de la contrepartie (positif), code retenu (`Option<CodeLu>` avec son `id`), statut de la
  date (`&StatutTva`), taux du code à la date (`Option<Decimal>`). Règles, dans l'ordre :
  1. aucun code → `PlanCodage::SansCode` ;
  2. genre `acquisition` ou `correction` → `RefusPlan::GenreNonAutomatise` (C-82-5-8) ;
  3. genre `outside`, ou `sale` / `purchase` sans `rate_category`, ou société non assujettie à la date, ou méthode
     `net_tax_rate` / `flat_rate` → `PlanCodage::BaseSeule { code_id, montant }` (le montant entier, TVA comprise —
     conception § 1.4 ; aucune ligne de TVA) ;
  4. méthode effective, `sale` ou `purchase` avec `rate_category` : taux absent → `RefusPlan::TauxAbsent { categorie }` ;
     sinon `tva = vat_from_gross(montant, taux)`, `base = montant − tva` et, pour un `purchase` dont
     `deductible_pct < 100`, `(deductible, non_deductible) = scinder_tva(tva, pct)` (81-4b) ; `PlanCodage::BaseEtTva {
     code_id, base, tva: deductible_ou_tva, non_deductible, compte_tva: RoleCompteTva::{Due, Prealable} }` (`Due` pour
     `sale`, `Prealable` pour `purchase`) — **une ligne `Prealable` est un impôt préalable calculé du montant payé, non lu d'une pièce** : le plan la porte, mais elle ne s'écrit que sur choix explicite (AC-2, C-82-5-22). **Aucune ligne à 0,00** *(validation P1)* : une `tva` nulle (petit montant : jusqu'à 0,06 à 8,1, 0,20 à 2,5 ; *précisé à la validation P5*)
     donne `BaseSeule` (sans ligne de TVA : même exception que ci-dessus) ; une part **déductible** nulle avec une part non déductible positive (déductible à
     0 %, ou petit montant : 0,20 à 8,1 et 33,33 % : `tva` 0,01, part déductible 0,00) donne `PlanCodage::BaseEtNonDeductible { code_id, base, non_deductible }`
     — la ligne de base codée et la ligne ordinaire non déductible, **sans ligne de TVA** ni compte de TVA lu (patron
     de 82-1a AC-2, « débit `compte_tva` = `ded` si `ded` > 0 » ; 81-4b AC-5 n'avertit pas quand l'attendu déductible est nul, ce qui n'est pas toujours le cas : voir la preuve ci-dessus, C-82-5-28).
  Tests : chaque branche ; effective / TDFN / taux forfaitaire / non assujettie (deux motifs) ; `sale` à 8,1 ;
  `purchase` à 8,1 déductible 100, 50 et 0 ; 0,20 à 8,1 déductible 33,33 (`BaseEtNonDeductible` ; 0,01 à 8,1 : `BaseSeule`) ; code d'exportation (`sale` sans
  catégorie) ; `outside` ; `acquisition` ; taux absent ; montant d'un centime.
- `double_option` (`crates/kesh-api/src/helpers.rs:135`) **se déplace** dans `kesh-core` (module public neuf
  `kesh_core::serde_option`) pour servir `kesh-reconciliation` ; `helpers.rs` le ré-exporte (`pub(crate) use`) : ses
  appelants (`routes/reconciliation_rules.rs:162`, `routes/company_invoice_settings.rs:139-162`,
  `routes/company_dunning_settings.rs:48`) ne changent pas (DRY, C-82-5-15).

**AC-2 — La proposition, résolue dans la transaction.** Un module neuf `crates/kesh-api/src/routes/contrepartie_tva.rs`
(nom libre, doc-comment de module) porte
`resoudre_codage_in_tx(tx, company_id, compte_contrepartie, date, choix: ChoixTva, usage: UsageCodage) -> Result<Codage, EchecCodage>` *(sans montant : validation P4, C-82-5-27 ; `compte_contrepartie` = son id et son `default_vat_code_id`, lus par l'appelant dans la lecture qu'il fait déjà, ci-dessous — validation P5)* :
- `ChoixTva` = `Proposition` (champ absent du corps), `SansCode` (`null`), `Code(id)` (nombre) — AC-5 ; `UsageCodage` =
  `Ecriture` (l'acceptation) ou `Revue` (AC-7, qui montre ce que l'écriture ferait) *(validation P2)* ;
- **la lecture du défaut du compte est la seule lecture de tout chemin** *(validation P2 : la première rédaction
  disait « le chemin sans TVA ne lit rien de neuf », ce que son premier pas, la lecture du statut, contredisait)* :
  `provider_review::counterparty_account` (`crates/kesh-db/src/repositories/provider_review.rs:478`, déjà appelée par
  `check_counterparty`, `provider_accept.rs:1332`, et par `stripe.rs:419`) gagne la colonne `default_vat_code_id` (de 81-4a) dans son `SELECT` et dans `CounterpartyAccount` —
  **aucune seconde lecture du compte** côté prestataires (DRY ; `check_counterparty` ne rend aujourd'hui que la devise : elle rend aussi le défaut) ; le rapprochement bancaire lit son compte de contrepartie par sa propre voie, deux `SELECT` de `kesh-api` qui **gagnent la même colonne** *(décidé à la validation P5 ; la fiche laissait le choix à T0)* : celui de `accounts_info_rows` pour `get_proposals` (`reconciliation.rs:1372-1373`, `SELECT id, number, name, postable, currency FROM accounts`, sur le pool) et celui du step 5 d'`accept_one_rule` (`reconciliation.rs:4547-4549`, `SELECT active, postable, name, number, currency FROM accounts`) — aucune seconde lecture du compte. Aucun défaut **et** `choix` = `Proposition` ou `SansCode` → `Codage`
  `SansCode`, provenance `none`, **sans autre lecture** (ni statut, ni réglage, ni code) : c'est la fonction d'entrée
  nommée, testée sur ses branches, qui garantit l'écriture, la réponse et l'audit identiques à ceux d'avant (patron de
  81-4b AC-4) ;
- sinon, lecture du statut (`status_at_on`), puis, pour `Proposition` (et pour `SansCode`, **seulement** quand le
  compte a un défaut : l'audit garde `proposed_vat_code_id`, AC-8), du compte (`active`, `methods` de son code), de ses
  équivalences et du code équivalent, puis `proposer_code` (81-4b) : **la séquence est celle de la route `GET
  /api/v1/vat-codes/proposal` de 81-4b** ; DRY : si 81-4b l'a écrite en une fonction, ou si 82-1a l'a déjà extraite (son AC-3 fait la même extraction), on l'appelle ; sinon elle
  s'**extrait** de la route dans ce module et la route l'appelle (même réponse, test de la route inchangé) ;
- pour `Code(id)`, lecture du code (`find_by_id_for_company`) : inconnu ou d'une autre société → `RefusCodage`
  `VAT_CODE_NOT_FOUND` ; sinon le code tel quel — **son inactivité ou sa méthode ne se jugent pas ici** : ce sont les
  refus de 81-4b à l'écriture (AC-6) ;
- **contrepartie en devise** : le prédicat est **un seul**, `contrepartie_en_devise(ledger_currency,
  counterparty_currency) -> bool`, **extrait** du calcul de `counterparty_foreign` de `write_provider_entry`
  (`provider_accept.rs:1572-1575` : `(Some(c), Some(f)) if c == entry.ledger_currency`, `f` n'existant que pour un compte de prestataire hors CHF : le prédicat vaut `counterparty_currency == Some(ledger_currency) && ledger_currency != BASE_CURRENCY`) et **calculé par l'appelant** (l'écriture : `write_provider_entry` ; la revue, AC-7), qui le passe à `juger_codage` (AC-3, paramètre `en_devise`) — `juger_codage` ne reçoit aucune devise et ne l'appelle pas *(validation P6 : la phrase disait « dans `juger_codage` », contre la signature de l'AC-3)* ; **`false` pour un `card_group` Wise et pour la règle bancaire** : leur ligne de charge est toujours en CHF (`check_counterparty` refuse un compte de contrepartie hors CHF, `COUNTERPARTY_CURRENCY_MISMATCH`, `routes/wise.rs:990-995` ; ligne écrite avec `foreign: None`, `routes/wise.rs:1043-1048`) — sans quoi la revue annoncerait `coded` pour une contrepartie que
  l'acceptation n'a pas codée *(validation P2)*. **Il n'est pas appelé par `resoudre_codage_in_tx`** *(validation P5)* : elle ne reçoit ni la devise du compte de prestataire ni celle de la contrepartie, et ses lectures se mémoïsent par (compte, date) — or une même contrepartie (règle) peut servir, à la même date, des soldes de devises différentes (Wise) ; la devise se juge par transaction, après la résolution. Le rapprochement bancaire n'écrit qu'en CHF
  (`manual.rs:119` et `:126`, `foreign: None`) : jamais en devise. Une **transaction** en devise dont la contrepartie est
  en CHF **est** codée, sur le montant CHF de sa ligne de contrepartie (`chf`, au cours mensuel de l'écriture) ;
- taux à la date par `find_for_category_at_date` (générique, 81-4b AC-5) quand le code a une catégorie ;
- **le plan ne se calcule pas ici** *(validation P4, C-82-5-27)* : il dépend du montant CHF de la ligne de
  contrepartie, que la résolution ignore — pour un prestataire, `write_provider_entry` le calcule après coup
  (`provider_accept.rs:1524-1566` : `amount.abs()` en CHF, `known_chf`, ou `fx_chf` au cours mensuel), et la revue n'a
  aucun montant CHF (elle ne cherche aucun cours). `resoudre_codage_in_tx` ne prend donc **aucun montant** et ne rend que
  ce qu'elle a lu ; `planifier_codage` (AC-1) est appelée, par `juger_codage` (AC-3, *validation P5*), **à l'application** (AC-3) et **à la revue** (AC-7), sur le
  montant CHF de la ligne. Conséquence : **toutes** les lectures de la résolution se mémoïsent par (compte, date) ;
- **impôt préalable calculé : jamais par une proposition implicite** *(validation P2, C-82-5-22, droit ; condition
  jugée sur le code et non sur le montant, validation P4)* : un code **proposé** (`Proposition`) de genre `purchase`
  à catégorie de taux, sous la méthode effective, de `deductible_pct > 0`, donne, à l'**écriture**
  (`UsageCodage::Ecriture`), un `Codage` `SansCode` de provenance `input_tax_needs_confirmation` (l'écriture passe comme
  avant, sans code ; y compris pour un montant d'un ou deux centimes dont le plan aurait été `BaseSeule`, choix prudent) ;
  **à la revue**, le plan est montré (AC-7, `explicitChoiceRequired`). Il ne s'écrit que sur un `Code(id)` explicite —
  ce que l'écran envoie toujours (C-82-5-11) et que l'intégration choisit en connaissance de cause. Les plans sans
  ligne d'impôt préalable (`BaseSeule`, `BaseEtNonDeductible`) et ceux de la vente (`Due`, TVA due : calculée sur la
  contre-prestation, art. 24 et 25 LTVA) s'appliquent par la proposition ;
- le compte de TVA se **lit** ici (code `sale` ou `purchase` à catégorie, méthode effective) et se **juge à l'application** (AC-3), seulement si le plan est `BaseEtTva` *(validation P4 : un plan `BaseSeule` d'un centime ne doit pas refuser pour un compte de TVA absent)*, par **la fonction partagée** de la section Dépendances (C-82-0-5, C-82-5-5) :
  `compte_tva_designe(&mut **tx, company_id, &reglages, AccountRole::VatPayable | AccountRole::VatRecoverable)`
  (82-1a AC-3), qui rend `CompteTvaDesigne`. **Les réglages** se lisent par une lecture **neuve de `kesh-db`, sans
  création ni verrou** *(validation P3, C-82-5-25)* : `company_invoice_settings::find_by_company<'e, E>(executor,
  company_id) -> Result<Option<CompanyInvoiceSettings>, DbError>` (`SELECT {COLUMNS} FROM company_invoice_settings
  WHERE company_id = ?`, patron des lectures pures `round_to_5_centimes`, `company_invoice_settings.rs:781`, et
  `group_settlement_max_difference`, `:67`), sur `&mut **tx`, une fois par transaction (mémoïsée avec les autres
  lectures). Ligne absente → `NonDesigne`, sans appeler `compte_tva_designe` (aucune ligne créée). **Ni**
  `get_or_create_default` (`:216`, la lecture de 82-1a : sa propre transaction, `INSERT IGNORE` puis `commit` — une
  écriture que les routes de revue, des `GET`, ne doivent pas faire, motif écrit à `round_to_5_centimes`, `:778-780`,
  et que l'AC-4 exclut, « aucune ligne créée » ; hors de la transaction de l'acceptation, elle lirait de plus un état
  distinct de celui qu'elle écrit), **ni** `get_or_create_default_in_tx` (`:250` : `INSERT IGNORE` et `FOR UPDATE` sur
  la ligne de réglages, verrou exclusif dans une transaction d'acceptation qui tient déjà ses verrous de compte : ordre
  global *sociétés → réglages → comptes*, `accounts.rs` (34-11a2)), **ni** `vat_payable_account_for_write` (`:876`,
  `FOR UPDATE` sur le compte). `Designe(compte)` (jugé à l'application) : compte archivé ou non imputable (jugé sur le compte rendu, sans
  seconde lecture) → `RefusCodage` `CONFIGURATION_REQUIRED`, `details: { "role": "VatPayable" | "VatRecoverable",
  "reason": "account_unusable" }` ; `NonDesigne` → même code, `reason: "not_configured"` ; `MauvaisRole` → `reason:
  "wrong_role"` — les motifs de 82-1a (`VAT_ASSISTANT_TAX_ACCOUNT_MISSING`, `not_configured` | `wrong_role`), que 82-5b
  lit déjà (C-82-5-35) ; le rang 6 de 81-4b exige un compte de ce rôle ;
- `Codage` rend le code retenu (`CodeLu`, `id`), le taux à la date, le résultat de `compte_tva_designe` (non jugé), le statut, et la **provenance** : `account`, `equivalence` (de `proposer_code`),
  `override` (code choisi), `none`, `foreign_counterparty` (AC-3), `kind_not_automated` ou
  `input_tax_needs_confirmation`.
- **Correspondance des refus du plan** *(validation P1)* : `RefusPlan::GenreNonAutomatise` (jugé à l'application, AC-3) d'un code **proposé**
  (`Proposition`) → `Codage` `SansCode`, provenance `kind_not_automated`, l'écriture passe sans code (C-82-5-8) ; d'un
  code **choisi** (`Code(id)`) → `RefusCodage` `VAT_CODE_KIND_NOT_AUTOMATED` (AC-6). `RefusPlan::TauxAbsent` → refus
  `VAT_RATE_MISSING_AT_DATE` dans les deux cas (C-82-5-7). Une erreur de base pendant ces lectures n'est pas un
  `RefusCodage` : `resoudre_codage_in_tx` rend `Result<Codage, EchecCodage>`, `EchecCodage::{Refus(RefusCodage), Erreur(AppError)}` *(validation P4 : `compte_tva_designe` rend une `AppError`, que `RefusCodage` ne peut porter ; C-82-5-27)* ; `Erreur(AppError::Database(e))` suit le patron d'erreur du fichier appelant (prestataires : interblocage en `Refusal::Abort`,
  sinon `db_refusal` ; rapprochement bancaire : `DATABASE_ERROR`, un interblocage y étant rejoué par `accept_batch`,
  `reconciliation.rs:2504-2506`) ; toute autre variante d'`AppError` est un défaut structurel (le rôle est fixé par l'appelant) : `tracing::error!` puis `INTERNAL_ERROR` par proposition (`failed(…)` côté prestataires, `FailedProposal` côté banque, comme `reconciliation.rs:2543`).
Toutes ces lectures sont **ordinaires** (non verrouillantes), dans la transaction de l'acceptation, après ses verrous
de compte. Le compte de TVA lu ainsi n'est verrouillé qu'à l'écriture, par le `LOCK IN SHARE MODE` de
`create_in_tx_inner` (Dev Notes, *Verrous*).

**AC-3 — L'écriture codée.** *(Titre et début de signature rétablis à la validation P3 : la remédiation de la P2 les
avait emportés.)* Une fonction `appliquer_codage(lignes: &mut Vec<NewJournalEntryLine>, indice: usize,
codage: &mut Codage, groupe: i16) -> Result<(), RefusCodage>` remplace la ligne de contrepartie d'indice `indice` (montant `m` CHF — celui de la ligne, connu à ce moment-là —, côté `c`) par le plan que rend **`juger_codage`** sur `m` *(validation P4 ; fonction partagée avec la revue à la validation P5)*. `juger_codage(codage: &Codage, montant_chf: Decimal, en_devise: bool) -> Result<PlanJuge, RefusCodage>` (nom libre, pure, dans `contrepartie_tva.rs`) est **la seule** à juger, dans cet ordre : la devise (`en_devise`, prédicat de l'AC-2 ; contrepartie en devise → `SansCode`, provenance `foreign_counterparty`, qui l'emporte sur toute autre provenance de la résolution, `input_tax_needs_confirmation` comprise ; mais un `Code(id)` **explicite** sur une contrepartie en devise → `RefusCodage` `VALIDATION_ERROR`, `details: { "reason": "vat_code_on_foreign_counterparty", "vatCodeId" }`, C-82-5-30), `planifier_codage` (AC-1) sur `montant_chf`, la correspondance des refus du plan (AC-2), puis le compte de TVA (AC-2), lu seulement si le plan est `BaseEtTva` ; `PlanJuge` = le plan, la provenance finale et le compte de TVA retenu. `appliquer_codage` l'appelle puis compose les lignes ; la revue (AC-7) l'appelle et traduit son résultat en statut — **la revue et l'acceptation ne peuvent donc pas juger différemment le même codage au même montant** ; le plan écrit s'inscrit dans le `Codage` (champ rempli), d'où l'audit (AC-8) tire `tax_line` et `tax_line_computed` ; plan :
- `SansCode` → la ligne inchangée, `vat: None` ;
- `BaseSeule` → la ligne inchangée, `vat: Some(LineVat { code_id, role: Base, group, base_amount: None })` ;
- `BaseEtTva` → la ligne de base (même compte, côté `c`, montant `base`, `vat` rôle `Base`), la **ligne de TVA** (compte
  de TVA, côté `c`, montant `tva`, `vat` rôle `Tax`, même code, même groupe, `base_amount: None`), et, si
  `non_deductible > 0`, une ligne **ordinaire sans attribut** sur le compte de contrepartie, côté `c` (81-4b Q-4-1 :
  « la part non déductible se porte au compte de la charge par une ligne ordinaire ») ; la somme des lignes égale `m`,
  l'équilibre de l'écriture ne change pas ;
- `BaseEtNonDeductible` (AC-1) → la ligne de base (montant `base`, `vat` rôle `Base`) et la ligne ordinaire non
  déductible, côté `c` ; aucune ligne de TVA. Aucune ligne n'est jamais écrite à 0,00.
Le côté suit celui de la contrepartie : vente encaissée (crédit), achat payé (débit), remboursement d'une vente
(débit, code de vente : diminution, comptée au 235 par TVA-3) ou d'un achat (crédit). `project_id` et `foreign` de la
ligne d'origine se recopient sur la ligne de base ; les lignes de TVA et non déductible portent `project_id` de la
ligne d'origine, `foreign: None`. **Une contrepartie en devise** (sa ligne porte `foreign`, ce qui équivaut au prédicat de l'AC-2) **n'est pas codée** :
`juger_codage` la rend `SansCode`, provenance `foreign_counterparty` (C-82-5-9), ou refuse un code explicite (C-82-5-30).
Branchements :
- **prestataires** : `ProviderEntry` (`provider_accept.rs:1484-1512`) gagne `codage: Option<&'a mut Codage>` ; `write_provider_entry`
  (`:1513`) l'applique à la ligne de contrepartie (indice 1 du `vec!` de `:1595-1602`), groupe 1. `accept_fee` (`:1807`)
  et `accept_rule` (`:1856`) résolvent le codage après `check_counterparty` (date = `payment_date(t)`) ;
  `accept_withdrawal` (`:1985`, `ProviderEntry` construit `:2010`) et le versement Stripe (`routes/stripe.rs:377`,
  `ProviderEntry` construit `:469`) passent `codage: None` (C-82-5-2) — ce sont les **quatre** sites de construction de
  `ProviderEntry` (`:1829`, `:1913`, `:2010`, `stripe.rs:469`) ; la conversion n'en construit pas (elle écrit par
  `journal_entry_conversions`) ;
- **Wise, paiement par carte groupé** (`wise.rs:875`) : la ligne de charge (contrepartie de la règle, **indice 0** du
  `vec!` de `:1043-1048`) est codée par le choix du corps (groupe 1) ; les lignes de frais et la ligne d'écart de change
  **ne le sont pas** (C-82-5-12, révisé à la validation P1 : la revue ne les montre pas, et rien ne se code sans avoir
  été montré) ;
- **règle du rapprochement bancaire** (`reconciliation.rs:4418`) : après `build_journal_entry_for_counterparty`
  (signature stable, `manual.rs:9-11`, **inchangée**) au step 12 (`:4740-4748`), `appliquer_codage` sur la deuxième
  ligne (contrepartie, **indice 1** ; `manual.rs:44-46`), groupe 1 ; la résolution se place après le step 11bis
  (projet), avant `create_in_tx`.
`appliquer_codage` rend un `RefusCodage` que l'appelant range en `failed[]` (AC-6) : `write_provider_entry` le convertit en `Refusal` par `failed(id, code, details)` (il rend déjà des `Refusal`), `accept_one_rule` en `FailedProposal` *(validation P4)*. Le contrôle de 81-4b (`controler_lignes` dans `create_in_tx_inner`) juge l'écriture codée comme toute autre ; T0
vérifie qu'il y court pour `create_in_tx` (s'il n'était branché qu'à `create_with_policy`, cette story l'y étend,
même fonction d'entrée).

**AC-4 — Méthodes et statuts.** Tests d'intégration, une société par cas, contrepartie de produit (règle, encaissement
de 108,10) et de charge (frais ou règle, débit de 54,05) :
- **effective, convenu** : base 100,00 crédit 3xxx code de vente à 8,1, TVA 8,10 crédit du compte `VatPayable`,
  même groupe (la vente s'écrit par la proposition ou par le choix) ; achat : base 50,00 + TVA 4,05 au débit du compte
  `VatRecoverable` **sur `vatCodeId` explicite seulement** *(validation P2, C-82-5-22)* ;
- **effective, achat, corps sans `vatCodeId`** : deux lignes, sans code, provenance `input_tax_needs_confirmation` ; la
  revue montre la ligne de TVA avec `explicitChoiceRequired` ;
- **effective, reçu** : mêmes lignes, rôles `base` / `tax` (jamais différés) ;
- **effective, achat déductible à 50 %** : base 50,00, TVA déductible 2,03 (`scinder_tva(4,05 ; 50)`), ligne
  ordinaire 2,02 sur la charge ;
- **effective, achat déductible à 0 %** : base 50,00 codée, ligne ordinaire 4,05 sur la charge, **aucune ligne de
  TVA** (AC-1, `BaseEtNonDeductible`) ;
- **TDFN** et **taux forfaitaire** : produit — une ligne de base au code d'activité (son équivalent pour la méthode),
  108,10, **aucune ligne de TVA** ; charge — le code que rend `proposer_code` (l'équivalent du code d'achat pour la
  méthode s'il en a un, en base seule 54,05 ; sinon **aucun code**, deux lignes) *(validation P1 : le côté charge
  n'était pas dit)* ;
- **non assujettie** (hors inscription, et année non réglée) : défaut imposable → **aucun code** (`proposer_code` ne
  le propose pas) ; défaut hors champ → base seule ;
- **défaut absent** : écriture, réponse JSON et `details_json` d'audit **identiques** à ceux d'une acceptation de
  référence (non-régression, par prestataire et pour la règle bancaire) ;
- **défaut posé, corps sans `vatCodeId`** (client d'API d'avant) : l'écriture est codée selon la proposition **pour la vente et pour les plans sans ligne d'impôt préalable** — le changement de contrat que dit l'AC-9 (C-82-5-10, Q-82-5-21) — et le test le nomme comme tel ; un achat à ligne d'impôt préalable reste sans code (ci-dessus) ;
- **transaction en devise, contrepartie en CHF** (PayPal en EUR, règle sur un compte de charge en CHF) : la ligne de
  contrepartie, au `chf` du cours mensuel, est codée ; base + TVA = ce `chf` à l'unité ; la ligne du compte de
  prestataire reste en devise ;
- **compte de TVA** *(C-82-0-5)* : réglage vide ou ligne de réglages absente → `CONFIGURATION_REQUIRED` (`reason: not_configured`) ; désigné de
  mauvais rôle → `wrong_role` ; désigné archivé → `account_unusable` ; désigné et de bon rôle → utilisé ; **aucune
  écriture dans `company_invoice_settings`** (ligne absente : aucune ligne créée) ;
- **compte de TVA gelé** (une fois l'Epic 88 fusionné, `ACCOUNT_FROZEN` de 88-1b) : refus par proposition, rien d'écrit ;
- **contrepartie en devise** (règle de prestataire, compte en EUR) : deux lignes, sans code ;
- **paiement par carte Wise groupé avec frais**, charge à défaut et compte de frais à défaut : la charge codée, les
  lignes de frais et d'écart de change **sans code** (C-82-5-12).
Chaque cas relit les lignes écrites (`vat_code_id`, `vat_role`, `vat_group`) et vérifie qu'aucun avertissement
(`vat_warnings`) n'est produit, **sauf** les groupes sans ligne de TVA à un centime d'écart (part déductible nulle, ou `BaseSeule` né d'une `tva` nulle ; AC-1, C-82-5-28), qui ont leurs tests propres.

**AC-5 — Proposer, ne jamais imposer : le choix du corps.** Les corps d'acceptation gagnent un champ facultatif
`vatCodeId`, **à trois états** (`#[serde(default, deserialize_with = "kesh_core::serde_option::double_option")]`,
`Option<Option<i64>>`) : **absent** = la proposition du serveur à l'acceptation ; **`null`** = sans code (écriture
d'avant) ; **nombre** = ce code, qui l'emporte (rang « code saisi » de `proposer_code`). Corps touchés :
`Proposal::Fee` et `Proposal::Rule` (`crates/kesh-reconciliation/src/provider_review.rs:321-330`),
`CardGroupProposal::CardGroup` (`crates/kesh-reconciliation/src/wise.rs:342-346`), `AcceptProposalInput::Rule`
(`crates/kesh-api/src/routes/reconciliation.rs:962-966`). ⚠️ **`Proposal` et `CardGroupProposal` sont à la fois la
proposition servie par la revue et le corps de l'acceptation** (`provider_review.rs:307`, « Une proposition — servie
par la revue, et corps de l'acceptation » ; précédent : `Withdrawal.counterparty_account_id`, `:337-340`, sérialisé
dans la revue) : le champ porte donc **aussi** `skip_serializing_if = "Option::is_none"`, et la revue le laisse
toujours à `None` — sans quoi chaque proposition `fee`, `rule` et `card_group` de la revue gagnerait `"vatCodeId":
null` et la revue d'une société sans défaut ne serait plus identique à l'octet (AC-7) ; la proposition du serveur se lit
dans `vat` (AC-7), non dans ce champ. Tous les sites de construction de ces variantes le posent à `None`
(recensés au `grep -n "Proposal::Fee {\|Proposal::Rule {\|CardGroupProposal::CardGroup {"` au Dev Agent Record ; au
`4b904e8f6` : `provider_review.rs:687`, `:717`, et ses tests, `kesh-reconciliation/src/wise.rs:958`,
`kesh-api/src/routes/wise.rs:420`, `:1232`, `provider_accept.rs:2232`) ; les motifs de `match` qui nomment les champs
(`provider_accept.rs:1130-1145`, `accept_common`) se complètent. Test : désérialisation des trois états **à travers
l'enveloppe `#[serde(untagged)]` de `WiseProposal`** (`kesh-reconciliation/src/wise.rs:348-355`), où l'absence et le
`null` passent par le tampon de serde *(validation P1)*. Le champ n'existe que sur ces genres : envoyé sur un autre (`link_entry`, `conversion`, `withdrawal`, `payout`,
facture…), il est **ignoré** comme tout champ inconnu aujourd'hui (aucun `deny_unknown_fields` dans ces corps ; le
refuser changerait le contrat pour tout champ inconnu). Un nombre non positif est refusé par `check_shape`
(`provider_accept.rs:719` pour `fee` et `rule` ; `routes/wise.rs:779` pour `card_group`, que celui de
`provider_accept.rs` ne voit pas ; Stripe délègue `fee` au premier, `stripe.rs:291-294` — *validation P3*) et par le pré-vol du rapprochement, en `400 VALIDATION_ERROR` global nommant `vatCodeId`
(forme du corps, exception « 400 body » du *Pattern batch*). Un code choisi d'un genre `acquisition` ou `correction` → `failed[]`
`VAT_CODE_KIND_NOT_AUTOMATED` (`details: { "vatCodeId", "kind" }`). Tests : les trois états sur `rule` (prestataire et
bancaire), `fee`, `card_group` ; un code choisi inactif → refus de 81-4b (AC-6) ; « sans code » sur une contrepartie à
défaut → deux lignes sans code ; un code choisi sur une contrepartie en devise → `VALIDATION_ERROR` (`vat_code_on_foreign_counterparty`), `null` → deux lignes sans code (C-82-5-30).

**AC-6 — Refus par proposition (*Pattern batch*).** Aucun refus de TVA n'escalade en erreur globale ; chacun va dans
`failed[]` avec l'identifiant de la transaction (la principale d'un `card_group`), HTTP 200 :
| Code | Cause | `details` |
|---|---|---|
| `VAT_RATE_MISSING_AT_DATE` | code à catégorie, méthode effective, aucun taux à la date (C-82-5-7) | `vatCodeId`, `category`, `date` |
| `CONFIGURATION_REQUIRED` | compte de TVA désigné absent, de mauvais rôle, archivé ou non imputable | `role`, `reason` (`not_configured` \| `wrong_role` \| `account_unusable` ; les deux premiers sont ceux de 82-1a) *(validation P2 ; motifs alignés à la validation P3)* |
| `VAT_CODE_NOT_FOUND` | code choisi inconnu ou d'une autre société | `vatCodeId` |
| `VAT_CODE_KIND_NOT_AUTOMATED` | code choisi `acquisition` ou `correction` | `vatCodeId`, `kind` |
| `VALIDATION_ERROR` | code choisi (nombre) sur une contrepartie en devise, que l'écriture ne code pas (C-82-5-30, *validation P5*) | `reason: "vat_code_on_foreign_counterparty"`, `vatCodeId` |
| les dix codes de 81-4b (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_VALID_FOR_METHOD`, …) | contrôle de l'écriture | ceux de 81-4b (`line`, `group`, `reason`) |
| `ACCOUNT_FROZEN` (88-1b, une fois fusionnée) | l'un des comptes de l'écriture, **le compte de TVA compris**, est gelé à la date : la revue montre `coded`, l'acceptation refuse *(validation P2 : le compte de TVA est une ligne neuve de l'écriture)* | ceux de 88-1b |
Les refus de 81-4b remontent de `create_in_tx` en `DbError::VatLineRefused` ; **un bras** s'ajoute à
`provider_accept.rs::entry_refusal` (`:1389`) et à l'`if let` d'erreur d'`accept_one_rule` (`reconciliation.rs:4764-4808`),
qui appellent la table `vat_line_db_refusal` de 81-4b (aucune seconde table) — sans quoi ils tomberaient en
`DATABASE_ERROR` (`provider_accept.rs:1425-1428`, `reconciliation.rs:4804`). Côté prestataires, un interblocage reste
`Refusal::Abort` (test d'ordre : `is_deadlock_error` avant le bras, patron de `:1390`) ; côté rapprochement bancaire,
`accept_one_rule` rend des `FailedProposal` et non des `Refusal` : le bras s'ajoute à la suite des `if let` de
`PeriodLocked`, `LaterFiscalYearClosed` et `fx_failed_proposal`, avant le repli `DATABASE_ERROR`, dont l'interblocage
reste rejoué par `accept_batch` (`:2504-2506`) *(validation P1 : la fiche prêtait aux deux fichiers le patron du
premier)*. Le code `VAT_RATE_MISSING_AT_DATE` est, chez 81-4b, un **avertissement** de saisie (`warnings`) ; ici, la même
condition est un **refus** par proposition (C-82-5-7) : même nom, canal différent, dit tel quel à l'AC-9. Rien n'est écrit pour la proposition refusée (point de sauvegarde du lot) ; les autres
propositions du lot passent. Tests : un par code, dans un lot de deux propositions dont l'autre est acceptée.

**AC-7 — La revue et les propositions montrent le code.** Champ additif, **omis** (`skip_serializing_if =
"Option::is_none"`) quand il n'y a rien à dire, dans les deux réponses :
- `ReviewProposal` (`crates/kesh-reconciliation/src/provider_review.rs:478`, générique `ReviewProposal<P = Proposal>` — à ne pas confondre avec `counterparty_account`, à la même ligne du fichier homonyme de `kesh-db`) gagne `vat: Option<VatProposalView>` *(validation P2 : le champ est construit à neuf à **chaque** site de construction — `provider_review.rs:575` (`map_proposals`, qui **doit le recopier**, sans quoi la revue Stripe et la revue Wise le perdent en silence), `:686`, `:700`, `:716`, `:829`, `:1141`, `kesh-reconciliation/src/stripe.rs:563`, `kesh-api/src/routes/wise.rs:324`, `:394`, l'assistant `common` de `wise.rs`, et ses tests — recensés au `grep -n "ReviewProposal {"` du Dev Agent Record ; la conversion finale de la revue Wise en `WiseReviewProposal` passe par `map_proposals`)*, rempli pour `fee`, `rule` et
  `card_group` par **une seule** fonction (`remplir_vat_revue`, nom libre, dans `contrepartie_tva.rs`) appelée par les
  **trois** routes de revue, chacune dans sa transaction de lecture et **après** que ses propositions sont complètes :
  PayPal (`provider_accept::review`, `provider_accept.rs:523`), Stripe (`routes/stripe.rs:68`, après
  `load_review_in_tx` `:127` et sa conversion en propositions Stripe), Wise (`routes/wise.rs:146`, après
  `load_review_in_tx` `:203` **et** l'ajout des propositions `card_group`) *(validation P1 : la fiche ne nommait que
  la route PayPal ; Stripe et Wise ont leur propre route de revue)* ;
- `ReconciliationCandidate` (`reconciliation.rs:207-246`) gagne `vat: Option<VatProposalView>` pour les candidats de
  type règle (construits `:1597`), **omis** pour les factures *(validation P1 : la fiche disait à la fois « omis » et
  « `null` pour les factures »)*. `get_proposals` (`reconciliation.rs:1115`) lit aujourd'hui sur le **pool**, sans
  transaction (`&state.pool`, `:1136`, `:1155`, `:1170`) : il ouvre une transaction de **lecture** pour les lectures de
  TVA, et **seulement** si au moins un candidat de règle a été construit (aucune lecture ni transaction neuve
  autrement).
`VatProposalView` (dans `kesh-reconciliation`, `serde` camelCase) : `status` (`coded` |
`foreign_counterparty` | `rate_missing` | `vat_account_missing` | `kind_not_automated`), `vatCodeId`, `code`, `label`,
`source` (`account` | `equivalence`), `method`, `taxLine` (`{ "accountId", "amount", "computed": true }` ou absent ; `computed` dit que la TVA est **calculée du montant payé**, non lue d'une pièce), `explicitChoiceRequired` (`true`, **omis** sinon : plan à ligne d'impôt préalable, C-82-5-22 ; l'écran affiche « à comparer à la pièce » et n'écrit qu'en renvoyant `vatCodeId`),
`nonDeductibleAmount` (absent si nul), `baseAmount`, et *(validation P5, C-82-5-29)* `category` (la `rate_category` du code, omise sans catégorie) et `role` (`VatPayable` | `VatRecoverable`, le rôle du compte de TVA que le plan exige — mêmes valeurs que `details.role` du refus `CONFIGURATION_REQUIRED` ; omis quand le plan n'a pas de ligne de TVA). La vue dérive `Debug, Clone, PartialEq, Eq, Serialize` (montants en chaînes), `ReviewProposal` dérivant `PartialEq, Eq` (`provider_review.rs:476`). **Aucun code proposé** (contrepartie sans défaut, ou
défaut non proposable à la date) : `vat` est **omis** — d'où une revue identique à l'octet quand aucun compte n'a de
défaut. Calcul : **la même** `resoudre_codage_in_tx` (choix
`Proposition`) dans la transaction de lecture de la revue (`usage: Revue`), puis **`juger_codage`** (AC-3 ; *validation P5 : la revue appelait `planifier_codage` seule et ne disait ni comment juger le compte de TVA ni d'où venait chaque statut*) sur le **montant CHF** de la proposition *(validation P4)* : `|montant|` pour un compte du plan en CHF (prestataires) et pour un candidat de règle bancaire (`manual.rs:85`, toujours en CHF), `merchant_chf` du jugement pour un `card_group` (`crates/kesh-api/src/routes/wise.rs:287`, bras `CardGroupJudgement::Valid`), et, pour un `fee` ou une `rule` en devise, le CHF au **cours mensuel** lu par la même recherche que l'acceptation (`find_company_rate_in_tx`, mémoïsée par (devise, mois)), au mois de `payment_date(t)` et converti par `fx_chf(|montant|, cours)` — **le calcul de `write_provider_entry`** (`provider_accept.rs:1527`, `:1553-1560`), **extrait en une fonction partagée** (T3), que l'acceptation convertit en `Refusal` (`RATE_UNAVAILABLE`, `FX_RATE_INVALID`) et la revue en omission de `vat`, jamais recopié *(validation P5 ; rendu obligatoire à la validation P6 : « si T2 le juge » laissait la copie permise)* ; le CHF connu d'avance (`known_chf`, sans appelant hors test, `paypal_reconciliation_e2e.rs:2699`) n'a pas de sens pour une revue, qui l'ignore — cours absent : `vat` **omis** (l'acceptation refuserait `RATE_UNAVAILABLE`, `provider_accept.rs:1453`, quel que soit le codage) ; **ce qui se mémoïse par (compte, date) ce sont les lectures** (défaut, code, équivalences, statut, taux, compte de TVA), **non le plan** : base, TVA et part non déductible dépendent du montant de chaque transaction, le plan se calcule par proposition *(validation P2 : « mémoïsée par (compte, date) » aurait servi à toutes les transactions du compte le montant de la première)* ; la contrepartie en devise se juge par le prédicat unique de l'AC-2, passé à `juger_codage`. **Statut** *(validation P5)* : `Ok` → `coded` (avec `explicitChoiceRequired` si la provenance de la résolution est `input_tax_needs_confirmation`) ; `SansCode` de provenance `foreign_counterparty` ou `kind_not_automated` → ce statut ; refus `VAT_RATE_MISSING_AT_DATE` → `rate_missing` ; refus `CONFIGURATION_REQUIRED` (les trois motifs) → `vat_account_missing` ; `SansCode` de provenance `none` : `vat` omis ; **dans les deux statuts de refus, aucun plan n'est rendu** : `taxLine`, `nonDeductibleAmount` et `baseAmount` sont omis, `category` se lit de `details.category` du refus `VAT_RATE_MISSING_AT_DATE` et `role` de `details.role` du refus `CONFIGURATION_REQUIRED` *(validation P6 : la source de `role` et de `category` n'était dite que pour un plan rendu)* ; aucun autre refus n'est atteignable sous `Proposition` (un refus inattendu : `tracing::error!`, `vat` omis) ; montants par
`format_two_decimals` (garde `arrondi_centime_garde.rs`). Une proposition dont le statut est `rate_missing` ou
`vat_account_missing` reste proposée (l'utilisateur peut choisir « sans code ») ; l'écran le dit (82-5b). La
proposition affichée et celle de l'acceptation peuvent différer si un réglage change entre-temps : l'écran envoie
**toujours** `vatCodeId` explicitement (82-5b, C-82-5-11), un client d'API qui l'omet reçoit la proposition du moment
de l'acceptation. Tests : forme JSON par statut ; revue d'une société sans aucun défaut **identique** à l'octet à la
référence ; performance : une revue de 500 propositions sur 3 comptes de contrepartie ne lit le compte qu'une fois
par (compte, date) (compteur de lectures en test).

**AC-8 — Réponse et audit.**
- `ProviderAccepted` (`provider_accept.rs:598-609`) et `AcceptedProposal` (`reconciliation.rs:581-597`) gagnent
  `warnings` (omis si vide) : les `vat_warnings` de l'écriture (81-4b AC-5), vides par construction (AC-1) hors l'exception des groupes sans ligne de TVA (C-82-5-28) — filet
  d'un code choisi dont l'attendu diffère. Ils y entrent **sous la forme JSON que la route d'écriture de 81-4b rend**
  (même fonction de conversion, montants en chaînes) et non comme `AvertissementTva`, qui ne dérive que `Debug` et
  `Clone` (81-4b AC-2) quand `ProviderAccepted` dérive `PartialEq, Eq, Serialize` (`provider_accept.rs:596`).
- Audit : les détails de `provider.proposal_accepted` (`audit_accepted`, `provider_accept.rs:1091-1115`) et de
  `reconciliation_rule.applied` (`record_rule_applied`, `provider_accept.rs:1941-1980`, appelée par `accept_rule` `:1926` et par le paiement par carte Wise `wise.rs:1168` ; et la trace de la règle bancaire, step 15 d'`accept_one_rule`, `reconciliation.rs:4859-4882`) gagnent, **à
  leur racine et seulement quand une ligne est codée**, `"vat": { "vat_code_id": n, "source": "account" |
  "equivalence" | "override", "tax_line": true | false, "tax_line_computed": true }` (`tax_line_computed` seulement avec une ligne d'impôt préalable, C-82-5-22) (C-82-5-14 ; clés en `snake_case` comme le reste de ces
  détails, `provider_accept.rs:1107-1112` — *validation P1*) ; un choix `null` contre une proposition **que l'écriture aurait appliquée** (provenance finale de `PlanJuge` autre que `foreign_counterparty` : contre une contrepartie en devise, aucune proposition n'avait d'effet, rien ne s'écrit — *validation P6*) s'écrit `"vat": {
  "source": "override_none", "proposed_vat_code_id": n }`. Absent sinon : octets inchangés. Les lignes elles-mêmes sont
  dans `journal_entry.created` (instantané de 81-4a). **Le porteur** *(validation P2)* : `audit_accepted` ne reçoit que `ProviderAccepted` (ids) et `record_rule_applied` que la règle et la transaction ; `ProviderAccepted` gagne `vat_audit: Option<serde_json::Value>` en `#[serde(skip)]` (jamais servi), posé par `accept_fee`, `accept_rule` et `accept_card_group` **après l'écriture**, depuis le `Codage` où `appliquer_codage` a inscrit le plan écrit (AC-3), et `record_rule_applied` gagne le même paramètre ; `grep -rn "ProviderAccepted {" crates` rend **huit** occurrences au `4b904e8f6` (la définition comprise), toutes complétées (recompté au Dev Agent Record), ceux sans codage à `None`. Aucune action d'audit neuve : `audit_label_registry.rs`
  inchangé.

**AC-9 — `docs/api-external.md`.** Sections « Accepter des propositions de rapprochement » (`:890`), « Rapprocher un
compte PayPal — revue et acceptation » (`:918`), « Le rapprochement d'un compte Wise » (`:1285`) et Stripe : le champ
`vat` de la revue et des candidats, `vatCodeId` à trois états, les lignes écrites selon la méthode (tableau), le
montant pris TVA comprise et l'arrondi (base absorbe), les refus du tableau de l'AC-6 **dans ces sections, comme
codes de `failed[]` en `200`** — la forme des refus par proposition existants (`api-external.md:898`, `:900`, `:906`),
**non** en lignes du tableau des statuts HTTP de la § 10, qui ne liste que des refus de toute la requête *(validation
P3, C-82-5-26 : une ligne `` | `200` | `VAT_…` | `` y serait relevée par la garde de 81-5a, `vat-refusals.test.ts`,
fiche 81-5a AC-8, qui rougirait dès la fusion de cette story)* ; T0 relit la forme que cette garde relève : si elle
capture malgré tout une ligne de ces sections, `VAT_CODE_KIND_NOT_AUTOMATED` et `VAT_RATE_MISSING_AT_DATE` (et tout
autre `VAT_*` de cette story qu'elle relève) s'ajoutent à `AUTRES_CODES_VAT` **dans cette story**, même commit, et
`npm run test:unit` entre au gate (T8) — `warnings` ; « *depuis la release de l'Epic 82* ». **Changement de contrat écrit comme tel** : un client qui accepte sans `vatCodeId` reçoit
désormais, dès qu'un code par défaut est posé sur le compte de contrepartie, une écriture codée et, en méthode
effective, une ligne de TVA **due** pour une vente ; la ligne d'**impôt préalable** d'un achat, calculée du montant payé, n'est écrite que sur un `vatCodeId` explicite (`explicitChoiceRequired`, `taxLine.computed`, C-82-5-22) ; le compte de TVA est le compte désigné aux réglages de facturation (refus `CONFIGURATION_REQUIRED`, `reason`) ; pour garder l'écriture d'avant, il envoie `"vatCodeId": null` (C-82-5-10, Q-82-5-21).
Les phrases qui disent aujourd'hui l'inverse se corrigent : « sans code TVA » de la section Stripe (`:1308`) et ses
équivalentes des sections PayPal et Wise (grep `code TVA` dans le fichier, recompté au Dev Agent Record), et le
doc-comment de module `provider_accept.rs:58-65` (« Aucun code TVA »). `VAT_RATE_MISSING_AT_DATE` : avertissement à la
saisie, refus à l'acceptation (AC-6). Limites écrites : genres `acquisition` / `correction` non automatisés ;
contrepartie en devise non codée (un code choisi y est refusé, C-82-5-30) ; lignes de frais et d'écart de change du paiement par carte Wise groupé non codées ;
rapprochement manuel, éclatement, et lignes d'écart ou de frais de rappel des règlements de factures non codés
(C-82-5-2, Dev Notes). **MCP** : aucun outil du serveur MCP n'expose la revue ni l'acceptation (relu :
`kesh-api/src/mcp/outils/`, aucun fichier ne nomme `provider_review`, `ReviewProposal` ni `get_proposals`) ; les lignes
codées s'y voient par les outils d'écriture, que 81-4a et 81-4b adaptent — rien à faire ici.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [x] **T0 — Relire au code les dépendances avant de commencer** : fusion de 81-4a et 81-4b dans
  `epic/82-saisie-recodage` constatée (sinon : arrêt, la story attend) ; relire et citer au Change Log : la forme de
  `LineVat` et de `NewJournalEntryLine.vat`, `proposer_code` / `EntreeProposition` / `CodeLu` / `scinder_tva`, la
  route `GET /vat-codes/proposal` et sa séquence de lecture (fonction réutilisable ou à extraire), l'endroit du
  contrôle (`create_in_tx_inner` ou `create_with_policy`), `vat_line_db_refusal`, `vat_warnings`,
  `find_for_category_at_date` générique ; si 82-1a a écrit `vat_from_gross` et `compte_tva_designe` (`crate::vat_tax_account`, `CompteTvaDesigne`, 82-1a AC-3), les réutiliser (sinon les écrire sous ces noms, signatures et emplacement, avec leurs tests) ; si 82-1a a déjà extrait la séquence de proposition de la route `GET /vat-codes/proposal`, l'appeler ; si `company_invoice_settings::find_by_company` (ou une lecture équivalente sans création ni verrou) existe, l'employer ; la forme des lignes que relève la garde de 81-5a (`vat-refusals.test.ts`, AC-9) ; si 88 a été fusionné, relire les bras `AccountFrozen` voisins. Tout écart à cette fiche :
  Change Log, ligne lue citée.
- [x] **T1 — Fonctions pures** (AC-1) : `vat_from_gross` (ou son appel), `planifier_codage`, vecteurs et propriété ;
  déplacement de `double_option` et ré-export.
- [x] **T2 — Résolution et application** (AC-2, AC-3) : lectures de `kesh-db` (réglages de facturation sans création ni verrou, `find_by_company`, avec un test « ligne absente : `None`, aucune ligne créée » ; `default_vat_code_id` de `CounterpartyAccount`), `compte_tva_designe` si 82-1a ne l'a pas écrite, prédicat `contrepartie_en_devise` extrait, module `contrepartie_tva.rs`, `resoudre_codage_in_tx`,
  `juger_codage`, `appliquer_codage` ; tests unitaires de `juger_codage` (chaque provenance, chaque refus, devise avec et sans code explicite) et d'`appliquer_codage` (côtés, somme, non déductible, devise).
- [x] **T3 — Branchements** (AC-3, AC-4) : `write_provider_entry`, `accept_fee`, `accept_rule`, `accept_card_group`,
  `accept_one_rule` ; tests d'intégration de l'AC-4 dans `paypal_reconciliation_e2e.rs`, `wise_reconciliation_e2e.rs`,
  `stripe_reconciliation_e2e.rs` (frais), `reconciliation_rules_e2e.rs`.
- [x] **T4 — Corps et refus** (AC-5, AC-6) : champs `vatCodeId`, `check_shape`, bras d'erreur ; tests.
- [x] **T5 — Revue et candidats** (AC-7) ; **T6 — réponse et audit** (AC-8).
- [x] **T7 — Documentation** (AC-9).
- [x] **T8 — Gates** : par story (consignes de l'epic) : fmt, clippy, nextest complet (la story touche le chemin
  d'écriture de `journal_entry_lines` : pas de gate ciblé seul), `npm run test:unit` non requis (aucun fichier du
  frontend), sauf dans le cas de l'AC-9 où `AUTRES_CODES_VAT` est complétée ; `gate-ci` et E2E complet à la fin de l'epic.

## Dev Notes

- **Inventaire clos des chemins** (CLAUDE.md, « inventorier les sites non résolus ») — *étendu à la validation P1 :
  la première rédaction ne comptait que les sites de `kesh-api` et laissait sans classement les autres genres des
  mêmes routes d'acceptation*. L'ensemble clos est celui des **genres acceptés** par les trois moteurs d'acceptation
  (`POST /api/v1/{paypal,stripe,wise}/accept`, `POST /api/v1/reconciliation/accept`) et des routes de rapprochement
  qui écrivent une écriture, chacun avec son site d'écriture (grep `NewJournalEntryLine {`, `build_` et
  `ProviderEntry {` au `4b904e8f6`) :

  | Genre | Site | Sort |
  |---|---|---|
  | `fee`, `rule` (prestataires) | `write_provider_entry`, `provider_accept.rs:1578` | **codé** |
  | `card_group` (Wise) | `wise.rs:848` (`entry_line`), `:1043` | **charge codée** ; frais et écart non (C-82-5-12) |
  | `rule` (banque) | `build_journal_entry_for_counterparty` (`kesh-reconciliation/src/manual.rs:68`, lignes `:112`, `:121`), appelé `reconciliation.rs:4741` | **codé** |
  | `withdrawal`, `payout` | `write_provider_entry` (`provider_accept.rs:2010`, `stripe.rs:469`) | non : virement entre comptes propres (C-82-5-2) |
  | `conversion` | `kesh-db/src/repositories/journal_entry_conversions.rs:711` | non (C-82-5-2) |
  | `link_entry` | aucune écriture | non (C-82-5-2) |
  | manuel (`post_manual`) | `build_journal_entry_for_counterparty`, `reconciliation.rs:5648` | non, limite écrite (C-82-5-2) |
  | éclatement (`split`, lot et `…/split`) | `build_split_journal_entry` (`kesh-reconciliation/src/split.rs:96`, lignes `:123`, `:140`), appelé `reconciliation.rs:4263`, `:6141` | non, limite écrite (C-82-5-2) |
  | `invoice`, `supplier_invoice` | `kesh-db/src/repositories/invoice_settlements.rs` (`:288`-`:439`), `supplier_invoices.rs:2700` | non : règlement d'une créance ou d'une dette, la TVA est portée par le document ; le solde avec parts de TVA (`invoice_settlements.rs:431`) reste celui des documents (TVA-5 et § 1.5) |
  | `invoice_group`, `supplier_invoice_group` | `kesh-db/src/repositories/grouped_settlements.rs:806`, `:2642` | non : idem ; la ligne d'**écart** sur le compte que l'utilisateur choisit (`difference_account_id`) et la ligne de produit des **frais de rappel** (Story 67-1a, `:824-835`) restent sans code — limite écrite à l'AC-9, issue à ouvrir (texte au registre : « Règlements groupés : coder la ligne d'écart et celle des frais de rappel ») |

  Les autres sites de `kesh-api` (`journal_entries.rs:730`, `opening_balances.rs:491`) ne sont pas des acceptations.
  Le Dev Agent Record recompte ce tableau au `grep`.
- **Verrous** : les lectures neuves sont ordinaires. Le compte de TVA ajouté à l'écriture entre dans le
  `LOCK IN SHARE MODE` des comptes de `create_in_tx_inner` (`validate_lines_accounts_in_tx`, déjà au code :
  `crates/kesh-db/src/repositories/journal_entries.rs:269`, verrou `:284`, Story 37-3a — *validation P3 : la fiche
  l'attribuait à 81-4b*) : un verrou partagé
  de plus, sur une ligne de compte que les factures prennent `FOR UPDATE` à leur validation (`vat_payable_account_for_write`, `company_invoice_settings.rs:876`) : une acceptation et une validation de facture concurrentes peuvent donc s'interbloquer sur ce compte *(validation P2 : la première rédaction disait « que lisent déjà les factures »)* — l'ordre *sociétés → réglages → comptes* est tenu (la lecture du réglage est non verrouillante et précède les verrous de compte) ; le rejeu sur interblocage des prestataires
  (`retry_app_on_deadlock`) et de `post_accept` (`retry_with`) reste le filet. Aucun `FOR UPDATE` ajouté.
- **Fichiers communs** : `provider_accept.rs`, `reconciliation.rs` (Epic 88 : 88-1b, `AccountFrozen` aux mêmes
  fonctions ; Epic 74 : corrections des prestataires), `wise.rs`. Le second arrivé garde les deux bras.
- **Registres** : aucune route neuve ⇒ `audit_route_registry.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`
  inchangés ; RBAC inchangé (mêmes routes, mêmes rôles : comptable et administrateur pour l'acceptation, clés
  d'API à la portée existante) ; multi-société : toutes les lectures portent `company_id` (test : code d'une autre
  société choisi → `VAT_CODE_NOT_FOUND`).
- **Garde `arrondi_centime_garde.rs`** : aucun `{:.2}` ; `format_two_decimals` pour les montants de la revue.
- **i18n** : aucun message serveur neuf (les refus par proposition n'ont pas de message serveur ; leurs libellés sont
  ceux de l'écran, 82-5b).

## Notes de version

- PayPal, Stripe, Wise et règles de rapprochement : à l'acceptation, la ligne de contrepartie reçoit le **code TVA
  par défaut de son compte** (ou son équivalent pour la méthode de l'année) ; en méthode effective, Kesh écrit la
  **ligne de TVA** tirée du montant TVA comprise (la base absorbe l'arrondi au centime) ; en TDFN ou au taux
  forfaitaire, la ligne porte le code, TVA comprise, sans ligne de TVA. Un compte sans code par défaut s'écrit comme
  avant. L'API accepte `vatCodeId` (code, ou `null` pour sans code) et la revue montre la proposition (`vat`).
  ⚠️ Pour les intégrations : une acceptation **sans** `vatCodeId` prend désormais le code proposé dès qu'un code par
  défaut est posé (la **ligne d'impôt préalable** d'un achat n'est, elle, écrite que sur un `vatCodeId` explicite : Kesh la calcule du montant payé, non d'une pièce) ; envoyer `null` garde l'écriture d'avant. Les frais d'un paiement par carte Wise groupé ne sont pas
  codés. Sans migration.

## Choix autonomes et questions produit

Communs (C-82-5-1, C-82-5-2, Q-82-5-1, Q-82-5-2) : fiche mère. Propres au serveur :
- **C-82-5-3** — Montant pris **TVA comprise**, `prices_include_vat` ignoré (un montant payé comprend la TVA).
  Réversible : aucun.
- **C-82-5-4** — Arrondi : TVA = arrondi au centime (demi loin de zéro) de `m·t/(100+t)`, **la base absorbe l'écart** ;
  preuve de l'écart ≤ 0,01 au contrôle de 81-4b (AC-1). Alternative : arrondir la base et déduire la TVA (écart possible
  de deux centimes au contrôle, avertissement). Fonction `vat_from_gross` de 82-1a AC-1 (même nom, même signature),
  écrite par la première des deux stories arrivée *(validation P1)*.
- **C-82-5-5** *(révisé à la validation P2, décision de l'orchestrateur C-82-0-5)* — Compte de TVA : le compte **désigné** dans les réglages de facturation (`default_vat_payable_account_id` à la vente, `default_vat_recoverable_account_id` à l'achat), contrôlé par son rôle (`VatPayable` / `VatRecoverable`) ; absent ou de mauvais rôle → refus nommé `CONFIGURATION_REQUIRED` (`role`, `reason`). Une seule fonction partagée avec 82-1a (DRY) : `compte_tva_designe`, `CompteTvaDesigne` (82-1a AC-3), motifs `not_configured` et `wrong_role` de 82-1a, plus `account_unusable` *(précisé à la validation P3)*. *Remplace* : la lecture par le seul rôle (`find_singleton_role_in_tx`), qui laissait l'acceptation passer là où l'assistant et la facture refusent. Réversible : oui, avant la publication.
- **C-82-5-6** — Un avertissement de 81-4b (`vat_warnings`) n'empêche pas l'acceptation : il remonte dans `warnings` de
  la proposition acceptée (champ additif, omis vide) et à l'audit de l'écriture, comme pour une saisie. Alternative
  écartée : refuser en `failed[]` (Kesh avertit, il ne refuse pas le discutable, conception § 0 principe 5).
- **C-82-5-7** — Taux absent à la date : **refus** de la proposition (une écriture qui prendrait le TTC pour la base
  fausserait le décompte, P1) plutôt qu'un avertissement ; « sans code » reste possible.
- **C-82-5-8** — Genres `acquisition` et `correction` : non automatisés (proposition `kind_not_automated`, ligne sans
  code ; choix explicite refusé). Q-82-5-1.
- **C-82-5-9** — Contrepartie en devise : non codée. 81-4a admet une ligne en devise codée ; ce qui n'est défini nulle
  part, c'est le **partage du montant en devise** de la ligne entre la base et la TVA (cours, arrondi de chaque part)
  *(validation P1 : la fiche prêtait ce manque à 81-4a)*. Issue à ouvrir si le besoin se présente.
- **C-82-5-10** — Codage par défaut à l'acceptation sans `vatCodeId` (proposition). *Motif* : l'epic (« des lignes
  codées là où le compte de contrepartie porte un défaut »), le principe 3 de la conception (le défaut se recopie sur
  la ligne), et l'acceptation comme confirmation de l'appariement (principe 6), la revue montrant le code avant (AC-7).
  *Ce que cela change* : un client d'API d'avant qui accepte sans le champ reçoit des écritures codées dès qu'un défaut
  est posé — **changement de contrat**, écrit à l'AC-9, soumis à Q-82-5-21. *Écarté* : absent = sans code (contrat
  inchangé, l'intégration choisit en envoyant le code de `vat`) — plus strict, mais l'écran envoie déjà toujours le
  champ (C-82-5-11) ; le choix ne change donc que le comportement des clients d'API. *Réversible* : oui, avant la
  publication (une ligne de `ChoixTva`). *(Validation P1 : la fiche ne disait ni le motif du principe 3 ni le
  changement de contrat que 81-4b C-4-14 / Q-4-4 protège pour la saisie.)*
- **C-82-5-11** — L'écran envoie toujours `vatCodeId` explicitement : ce qui est écrit est ce qui a été montré.
- **C-82-5-12** — Paiement par carte groupé : un seul choix au corps, pour la **charge** ; les lignes de **frais** et
  d'écart de change restent **sans code**. *Révisé à la validation P1* : la première rédaction codait les frais par la
  proposition de leur compte, sans que la revue les montre — contraire au principe 6 et à la story de 82-5b (« rien ne
  soit codé sans que je l'aie vu »). *Écartés* : montrer les frais dans `vat` (champ et affichage de plus pour un cas
  rare) ; un choix par ligne de frais (corps plus lourd). Les frais d'un paiement groupé se recodent par 82-3.
- **C-82-5-13** — Part non déductible : ligne ordinaire sur la contrepartie (suit 81-4b Q-4-1).
- **C-82-5-14** — Audit : objet `vat` à la racine des traces existantes, absent sans codage.
- **C-82-5-15** — `double_option` déplacé dans `kesh-core`, ré-exporté (une seule définition).
- **C-82-5-16** — Les lectures de la proposition forment une fonction partagée avec la route de 81-4b (pas de seconde
  séquence).

- **C-82-5-22** *(validation P2, droit)* — **Un impôt préalable calculé ne s'écrit jamais par une proposition implicite.** *Contexte* : la conception (§ 1.3) dit « Kesh ne recalcule pas : la TVA déductible est celle qui a été **facturée** » (art. 28 al. 1 LTVA, #396 c) ; or un montant de prestataire ou de banque est un montant payé, sans pièce lue, et la TVA qu'en tire cette story est **calculée** au taux du code (l'acceptation n'a pas de champ « TVA facturée »). Une ligne d'impôt préalable déduit sans pièce est une erreur comptable (P1) et un risque de redressement. *Retenu* : la ligne `Prealable` ne s'écrit que sur un `vatCodeId` **explicite** (nombre) ; sous une proposition implicite (champ absent), l'achat s'écrit comme avant, sans code (provenance `input_tax_needs_confirmation`) ; la revue montre la ligne (`computed: true`, `explicitChoiceRequired`) pour que l'utilisateur la compare à sa pièce avant d'accepter ; l'audit garde `tax_line_computed`. La **vente** (TVA due, calculée sur la contre-prestation) et les plans sans ligne d'impôt préalable se proposent comme prévu. *Écarté* : tout écrire par proposition (déduction sans pièce) ; refuser tout code d'achat sur ces chemins (perd la base codée en TDFN). *Réversible* : oui. Voir Q-82-5-23.
- **C-82-5-25** *(validation P3)* — **Lecture des réglages de facturation sans création ni verrou**, dans la
  transaction (acceptation ou revue) : `company_invoice_settings::find_by_company` neuve (patron de
  `round_to_5_centimes`), ligne absente → `NonDesigne`. *Contexte* : `compte_tva_designe` (82-1a AC-3) prend les
  réglages lus par l'appelant ; 82-1a les lit par `get_or_create_default` sur le pool, qui insère et valide sa propre
  transaction. *Écartés* : `get_or_create_default` (écriture dans des routes de revue `GET`, ligne créée que l'AC-4
  exclut, lecture hors de la transaction qui écrit) ; `get_or_create_default_in_tx` (`FOR UPDATE`, ordre des verrous).
  *Réversible* : oui (une lecture). 82-1a l'emploie à son tour dans sa transaction de lecture (C-82-1a-11, validation P5 de 82-1a) : la première des deux stories arrivée l'écrit, avec son test, l'autre l'appelle.
- **C-82-5-26** *(validation P3)* — **Les refus de l'AC-6 se documentent dans les sections d'acceptation** de
  `docs/api-external.md`, comme codes de `failed[]` en `200` (forme des refus par proposition existants), et non en
  lignes du tableau des statuts HTTP de la § 10. *Contexte* : la garde de 81-5a relève les lignes `VAT_*` de ce tableau
  et rougit sur un code non classé ; 82-5b ne fusionne qu'après cette story. *Écarté* : ajouter les lignes au tableau
  et classer les codes dans `AUTRES_CODES_VAT` d'ici (un fichier du frontend dans une story serveur, cinquième module)
  — gardé comme repli si T0 constate que la garde relève aussi ces sections. *Réversible* : oui (documentation).
- **C-82-5-27** *(validation P4)* — **La résolution ignore le montant ; le plan se calcule à l'application et à la revue.** *Contexte* : le montant CHF d'une transaction de prestataire en devise n'existe que dans `write_provider_entry` (cours mensuel), après la résolution, et la revue n'en a pas. *Retenu* : `resoudre_codage_in_tx` sans montant (lectures mémoïsables en entier), `planifier_codage` appelée par `appliquer_codage` et par la revue (à travers `juger_codage`, une seule fonction de jugement depuis la validation P5) ; le compte de TVA se juge seulement si le plan l'exige ; `EchecCodage::{Refus, Erreur(AppError)}` (conversion de `compte_tva_designe`). *Écarté* : calculer le CHF avant l'écriture (déplacer le cours hors de `write_provider_entry`, quatre appelants touchés). *Réversible* : oui.
- **C-82-5-28** *(validation P4 ; étendu à la validation P5)* — Groupe sans ligne de TVA à un centime d'écart du contrôle (part déductible nulle d'un `BaseEtNonDeductible`, ou `BaseSeule` né d'une `tva` nulle en méthode effective, 0,20 à 2,5) : avertissement non bloquant accepté (limite écrite). *Écarté aussi (P5)* : écrire une ligne de TVA d'un centime quand `tva` est nulle (la TVA écrite ne serait plus `vat_from_gross`, seule formule partagée avec 82-1a). *Écarté* : calculer la part déductible sur `line_vat_amount(base)` (écart d'un centime entre la ligne de TVA écrite et `tva`, qui romprait « base + tva = montant » par construction). *Réversible* : oui.
- **C-82-5-29** *(validation P5, tranche la suggestion C-82-5-37 de 82-5b)* — `VatProposalView` porte `category` et `role`. *Contexte* : 82-5b doit dire la catégorie de l'avis `rate_missing` et le côté (TVA due, impôt préalable) de `vat_account_missing` ; sans ces champs, l'écran les reconstitue depuis la liste des codes (une lecture de plus, illisible parfois, et une seconde déduction du côté, que le serveur a déjà faite). *Retenu* : deux champs additifs, omis quand ils n'ont pas de sens ; `role` reprend les valeurs de `details.role` du refus. *Écarté* : la reconstitution par l'écran (C-82-5-37, repli de 82-5b). *Réversible* : oui (champs additifs, avant la publication).
- **C-82-5-30** *(validation P5)* — Un `vatCodeId` **nombre** sur une contrepartie en devise (que l'écriture ne code pas, C-82-5-9) est **refusé** par proposition (`VALIDATION_ERROR`, `reason: "vat_code_on_foreign_counterparty"`, code existant, aucune clé i18n neuve), non ignoré : ce qui est écrit est ce qui a été demandé ou rien. *Écarté* : l'ignorer comme un champ inconnu (un choix explicite perdu en silence). L'écran envoie `null` pour une proposition `foreign_counterparty` (82-5b). *Réversible* : oui.
- **C-82-5-21** — Part déductible nulle : base codée et ligne ordinaire non déductible, sans ligne de TVA (aucune ligne
  à 0,00 ; patron de 82-1a AC-2) *(validation P1)*.

Questions propres au serveur *(validation P1)* :
- **Q-82-5-21** — Un client d'API qui accepte une proposition **sans** `vatCodeId` : la proposition du serveur
  (proposition suivie, C-82-5-10 — changement de contrat dès qu'un défaut est posé), ou « sans code » (contrat
  inchangé ; l'intégration envoie le code lu dans `vat`) ?
- **Q-82-5-23** *(validation P2)* — Faut-il un champ `vatAmount` (TVA **facturée**, lue de la pièce) au corps d'acceptation, pour déduire l'impôt préalable d'une pièce au lieu de le calculer ? *Proposition suivie* : non dans cette story (l'achat dont la pièce porte la TVA se passe par la saisie assistée de 82-1 ou le recodage de 82-3, qui prennent la TVA facturée) ; à décider par le mainteneur.
- **Q-82-5-22** — *Tranchée* par l'orchestrateur (C-82-0-5) : une seule source, le compte désigné contrôlé par son rôle (C-82-5-5).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), `bmad-dev-story` en mode non interactif (2026-12-05).

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-82/e825a/` (`rouge-integration.log` : 12 tests d'intégration
rouges avant le code ; journaux des gates du dernier commit de code, ci-dessous).

### Completion Notes List

**Étape 0 (T0) — lignes relues au code de la branche (`0ec8c0b7a`, 81-4a, 81-4b et 82-1a fusionnées)** :
- `LineVat { code_id, role, group, base_amount }` — `crates/kesh-core/src/accounting/vat_lines.rs:98` ;
  `NewJournalEntryLine.vat: Option<LineVat>` sans `Default` — `crates/kesh-db/src/entities/journal_entry.rs:297`.
- `proposer_code(EntreeProposition) -> Proposition`, `CodeLu`, `scinder_tva` — `kesh-core/.../vat_lines.rs:212`, `:115`,
  `:649` ; la séquence de lecture de `GET /vat-codes/proposal` est déjà une fonction du dépôt,
  `kesh_db::repositories::vat_lines::proposer_code(tx, company, account_id, date)` (`vat_lines.rs:143`), appelée par la
  route (`routes/vat_codes.rs:487`) et par l'assistant de 82-1a (`journal_entries.rs:1513`) : elle lit le compte. Écart :
  le corps de la séquence en est **extrait** en `proposer_code_du_defaut(tx, company, default_vat_code_id, date)` (le
  défaut lu par l'appelant, AC-2), que `proposer_code` appelle — même réponse, tests de la route inchangés (C-82-5-16).
- Contrôle de 81-4b : `create_in_tx_inner` (`journal_entries.rs:873`, `controle_tva_requis`), donc atteint par
  `create_in_tx` — rien à étendre.
- `vat_line_db_refusal(&DbError) -> Option<(StatusCode, code, message, details)>` — `crates/kesh-api/src/errors.rs:2005` ;
  `JournalEntryWithLines.vat_warnings` — `entities/journal_entry.rs:259` ; `avertissement_json` —
  `repositories/vat_lines.rs` (forme JSON de la saisie).
- `find_for_category_at_date<'e, E: Executor>` générique — `repositories/vat_rates.rs:230`.
- 82-1a a écrit `vat_from_gross` (`kesh-core/.../vat.rs:69`), `crate::vat_tax_account::compte_tva_designe` et
  `CompteTvaDesigne::{Designe(Box<Account>), NonDesigne, MauvaisRole}` (`crates/kesh-api/src/vat_tax_account.rs:52`),
  et `company_invoice_settings::find_by_company` (`company_invoice_settings.rs:220`) : réemployés, non recopiés.
  `CompteTvaDesigne::Designe` porte une **boîte** (la fiche écrivait `Designe(Account)`).
- `compte_tva_designe` prend `kesh_db::entities::AccountRole`, distinct de l'`AccountRole` de `kesh-core` : une
  conversion locale (`role_du_depot`) dans `contrepartie_tva.rs`.
- Garde de 81-5a (`vat-refusals.test.ts`, `AUTRES_CODES_VAT`) : **absente** de la branche (aucun fichier du frontend ne
  la porte) — les refus sont documentés dans les sections d'acceptation (C-82-5-26) ; aucun fichier du frontend touché.
  Codes `VAT_*` de cette story à classer à la fusion de 81-5a (C-82-0-8) : `VAT_RATE_MISSING_AT_DATE` (refus par
  proposition ici, avertissement à la saisie), `VAT_CODE_KIND_NOT_AUTOMATED` (neuf) ; `VAT_CODE_NOT_FOUND` et les codes de
  81-4b sont existants. Aucune ligne n'est ajoutée au tableau de la § 10.
- Epic 88 fusionné : bras `DbError::AccountFrozen` présents dans `entry_refusal` (`provider_accept.rs`) et
  `accept_one_rule` ; le bras `VatLineRefused` s'ajoute à côté, avant le repli `DATABASE_ERROR`.

**Écarts à la fiche** :
- **Pas de mémoïsation à l'acceptation** : les lectures de la résolution se mémoïsent dans la **revue** (`MemoRevue`,
  par (compte, date)) ; à l'acceptation, une résolution par proposition (le contexte d'acceptation est partagé en
  lecture seule entre propositions, et un lot est borné à 500). Comportement identique ; coût : quelques lectures
  ordinaires de plus par lot. Choix C-82-5a-dev-1.
- **Les avertissements** passent par le `Codage` (`avertissements`), posé après l'écriture, plutôt que par la valeur de
  retour de `write_provider_entry` (inchangée, `i64`). C-82-5a-dev-2.
- **Tests d'intégration** : un fichier neuf, `crates/kesh-api/tests/contrepartie_tva_e2e.rs` (règle bancaire et
  PayPal), et un test ajouté à `wise_reconciliation_e2e.rs` (paiement par carte groupé, montage de ce fichier) ; montage
  TVA partagé dans `tests/common/tva_contrepartie.rs`. Le frais **Stripe** n'a pas de test d'intégration propre : il
  délègue à `accept_common` (`stripe.rs`, `check_shape` et `accept` des genres communs), le même chemin que le frais
  PayPal testé ; la revue Stripe appelle la même `remplir_vat_revue`. C-82-5a-dev-3.
- **Cours de la revue** : `remplir_vat_revue` mémoïse le **cours** par (devise, mois) en appelant la fonction extraite
  `chf_au_cours_du_mois` sur 1, puis `fx_chf` sur le montant — le même calcul que l'acceptation (C-82-5a-dev-4).
- Les **tests unitaires** de `juger_codage`, `appliquer_codage`, de l'audit et de la vue ont été écrits avec le code,
  dans la même étape ; les tests de `kesh-core` (AC-1) et les douze tests d'intégration ont été constatés rouges avant
  le code (compilation, puis exécution : `rouge-integration.log`, 12/12 en échec).

**Choix autonomes (C-82-5a-dev-k)** :
- **C-82-5a-dev-1** — Mémoïsation à la revue seule (ci-dessus). Alternative : un `Mutex` asynchrone dans
  `AcceptContext`. Réversible : oui.
- **C-82-5a-dev-2** — Avertissements portés par le `Codage`. Réversible : oui.
- **C-82-5a-dev-3** — Fichier de tests neuf et montage TVA commun (`tests/common/tva_contrepartie.rs`). Réversible : oui.
- **C-82-5a-dev-4** — Cours de la revue mémoïsé par (devise, mois). Réversible : oui.
- **C-82-5a-dev-5** — `check_counterparty_account` (rend le compte lu) ; `check_counterparty` l'enveloppe et garde sa
  signature pour ses autres appelants (retrait, versement, frais du paiement groupé). Réversible : oui.
- **C-82-5a-dev-6** — `ProviderAccepted::sans_tva(…)` / `avec_codage(&Codage)` : constructeurs, plutôt que deux champs à
  recopier dans chaque site. Réversible : oui.
- **C-82-5a-dev-7** — `get_proposals` lit le défaut dans `accounts_info_rows` (fiche) et n'ouvre sa transaction de
  lecture que s'il existe un candidat de règle **dont le compte porte un défaut** (plus étroit que « au moins un
  candidat de règle » : sans défaut, aucune lecture ne peut rien montrer). Réversible : oui.

**Recomptes** :
- `grep -rn "ProviderAccepted {" crates` : 1 (la définition) ; les sept constructions passent par `sans_tva`.
- Inventaire clos des chemins (Dev Notes) : inchangé — codés : `fee`, `rule` (prestataires), `card_group` (charge),
  `rule` (banque) ; non codés : `withdrawal`, `payout`, `conversion`, `link_entry`, manuel, éclatement, factures et
  règlements groupés (`codage: None` aux deux sites de retrait et de versement).
- `grep -n "sans code TVA" docs/api-external.md` : les phrases des sections PayPal et Stripe corrigées (renvoi à la
  section neuve) ; la section Wise n'en portait pas.
- Aucune route neuve : `audit_route_registry.rs`, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`, compteurs de
  `securite.tex` inchangés. Aucune migration, aucun fichier du frontend, aucune clé i18n, aucun manuel (les écrans sont
  82-5b).

**Garde des codes du moteur des prestataires** (`frontend/src/lib/features/provider/provider-labels.test.ts`, qui
relit les littéraux de `provider_accept.rs`) : rouge au premier gate frontend sur un `"INTERNAL_ERROR"` écrit dans
`provider_accept.rs` ; le refus interne du codage naît désormais dans `contrepartie_tva.rs` (`refus_interne`), comme
tous les codes de refus du codage (`VAT_*`, `CONFIGURATION_REQUIRED`). ⚠️ Cette garde **ne voit pas** ces codes (ils
ne sont pas des littéraux de `provider_accept.rs`) : leurs libellés sont à l'écran de 82-5b — à rappeler à sa fiche.

**Gates réellement exécutés** (journaux `kesh-gate-logs/epic-tva/epic-82/e825a/`) :
- tests rouges avant le code : `cargo test -p kesh-core --lib plan_tests` (compilation refusée, 24 erreurs : types
  absents) ; `rouge-integration.log` : nextest `binary(contrepartie_tva_e2e)`, 12 exécutés, 12 en échec ;
- en cours : `cible-1.log` (nextest ciblée : `contrepartie_tva_e2e`, `s825a_…`, `contrepartie_tva`, `plan_tests`,
  trois états) 45 exécutés, 44 passés, 1 échec de montage (seconde société), corrigé (`4410eaee4`) ;
- au dernier commit de code **`c1624028b`** : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace
  --all-targets -- -D warnings` vert (`clippy-5.log`) ; **nextest complète** (place 1, base remise à zéro, profil ci)
  **7882 exécutés, 7882 passés, 20 ignorés** (`final-2.log`) ; **gate frontend** (`front.sh`, `final-2/`) : `check`,
  `lint-i18n-ownership`, `test:unit` **7235 passés (414 fichiers)**, `build` — verts.
- Le gate frontend précédent (`final/`, au `4410eaee4`) avait rendu **1 échec** : `provider-labels.test.ts`, « les codes
  écrits en dur sont ceux de la source Rust » (`"INTERNAL_ERROR"` littéral dans `provider_accept.rs`) → `c1624028b`.
  La nextest complète au `4410eaee4` était verte (7882/7882, `final.log`).
- **E2E partiel** : aucune spec touchée ni neuve (aucun fichier du frontend) — non exécuté, rien à exécuter ; l'E2E
  complet est celui de la fin d'epic.

**Questions produit** : Q-82-5-21 et Q-82-5-23 restent ouvertes (fiche) ; aucune neuve.

**Issues à ouvrir** (texte proposé, aucune créée) : « Règlements groupés : coder la ligne d'écart et celle des frais de
rappel » (déjà au registre) ; « Rapprochement manuel et éclatement : proposer le code et la ligne de TVA comme 82-5 »
(déjà au registre). Aucune neuve.

**Captures d'écran** : aucun contrôle visible dans cette story (serveur seul).

### File List

Neufs :
- `crates/kesh-core/src/serde_option.rs` — `double_option` déplacé (C-82-5-15).
- `crates/kesh-core/src/accounting/vat_lines_plan_tests.rs` — AC-1 (vecteurs, propriété, sondes, branches).
- `crates/kesh-api/src/routes/contrepartie_tva.rs` — `ChoixTva`, `Codage`, `resoudre_codage_in_tx`, `juger_codage`,
  `appliquer_codage`, `audit_tva`, `vue_de_revue`, `MemoRevue`, `remplir_vat_revue`, `contrepartie_en_devise`,
  `vat_code_id_positif`.
- `crates/kesh-api/src/routes/contrepartie_tva_tests.rs` — tests purs et mémoire de la revue.
- `crates/kesh-api/tests/contrepartie_tva_e2e.rs` — règle bancaire et PayPal (AC-4 à AC-8).
- `crates/kesh-api/tests/common/tva_contrepartie.rs` — montage TVA commun.

Modifiés :
- `crates/kesh-core/src/lib.rs`, `accounting/vat.rs` (doc-comment de l'écart), `accounting/vat_lines.rs`
  (`planifier_codage`, `PlanCodage`, `RefusPlan`, `RoleCompteTva`, `EntreePlan`).
- `crates/kesh-db/src/repositories/vat_lines.rs` (`proposer_code_du_defaut`, `PropositionLue`),
  `repositories/provider_review.rs` (`CounterpartyAccount.default_vat_code_id`).
- `crates/kesh-reconciliation/src/provider_review.rs` (`vat_code_id` de `Fee` et `Rule`, `ReviewProposal.vat`,
  `VatProposalView`, `VatTaxLineView`, `map_proposals`), `wise.rs` (`vat_code_id` de `card_group`, test des trois états),
  `stripe.rs`.
- `crates/kesh-api/src/helpers.rs` (ré-export), `routes/mod.rs`, `routes/provider_accept.rs`, `routes/wise.rs`,
  `routes/stripe.rs`, `routes/reconciliation.rs`, `routes/reconciliation_group.rs`.
- `crates/kesh-api/tests/common/mod.rs`, `tests/paypal_reconciliation_e2e.rs` (champs neufs),
  `tests/wise_reconciliation_e2e.rs` (test `s825a_…`).
- `docs/api-external.md` (section « Le code TVA de la contrepartie à l'acceptation », deux phrases corrigées).

## Change Log

- 2026-12-05 — Fiche créée (fille 82-5a de la mère découpée), contexte établi au code de `4b904e8f6` et dans les
  fiches 81-3, 81-4a, 81-4b, 81-5a, 88-1b. Statut `drafted`.
- 2026-12-05 — **Validation P1** (revue adversariale, contexte frais ; code relu à `4b904e8f6`, fiches 81-4a — code de
  sa branche à `d8b50bd2a` —, 81-4b, 82-1a, 82-5b). **0 CRITICAL, 0 HIGH, 7 MEDIUM, 15 LOW**, tous de la conception
  d'origine de la fiche (première passe, aucun recyclage). MEDIUM remédiés : (1) `vatCodeId` ajouté à `Proposal` /
  `CardGroupProposal`, qui sont aussi la proposition **servie** par la revue (`provider_review.rs:307`) → aurait
  sérialisé `"vatCodeId": null` dans chaque revue : `skip_serializing_if`, sites de construction recensés, test à
  travers `WiseProposal` (AC-5) ; (2) AC-7 ne nommait que la route de revue PayPal : Stripe (`stripe.rs:68`) et Wise
  (`wise.rs:146`, avec `card_group`) ont la leur, et `get_proposals` lit sur le pool sans transaction → une fonction
  partagée, trois routes, transaction de lecture ouverte seulement s'il y a un candidat de règle ; (3) doublon de
  82-1a AC-1 (`vat_from_gross`, même formule, même fichier) → la fonction de 82-1a, sous son nom ; (4) part
  déductible nulle (0 %, ou 0,01 à 33,33 %) → une ligne de TVA à 0,00 : `BaseEtNonDeductible`, C-82-5-21 ; (5)
  inventaire des chemins restreint aux sites de `kesh-api`, règlements de factures (dont l'écart choisi et les frais de
  rappel des règlements groupés) non classés → tableau clos par genre accepté, mère C-82-5-2 complétée ; (6)
  C-82-5-10 : changement de contrat pour les clients d'API, que 81-4b C-4-14 / Q-4-4 protège pour la saisie, ni motivé
  par le principe 3 ni écrit → motif, AC-4, AC-9, Notes de version, Q-82-5-21 ; (7) frais du paiement par carte groupé
  codés sans être montrés (principe 6) → non codés, C-82-5-12 révisé. LOW remédiés (14 sur 15) : candidats « omis »
  contre « `null` » ; clés d'audit en `snake_case` ; correspondance des refus du plan (`kind_not_automated`) et des
  erreurs de base ; lignes citées (`:6141`, sites de `ProviderEntry`, conversion) ; appelants de `double_option` ;
  rôles `VatPayable` / `VatRecoverable` déjà présents ; motif de C-82-5-9 ; preuve « ≤ 0,01 » étendue à la scission ;
  patron d'erreur du rapprochement bancaire (`FailedProposal`, non `Refusal`) ; côté charge en TDFN ; nom
  `VAT_RATE_MISSING_AT_DATE` avertissement et refus ; phrases « sans code TVA » à corriger dans `docs/api-external.md`
  et le doc-comment `provider_accept.rs:58-65` ; MCP dit ; forme des `warnings` dans `ProviderAccepted`. LOW laissé :
  le « compteur de lectures en test » de l'AC-7 (moyen laissé au développement). Question nouvelle Q-82-5-22
  (source du compte de TVA, divergence avec 82-1a). Statut inchangé : `drafted` (des MEDIUM ont été rendus ; passe
  suivante requise).
- 2026-12-05 — **Validation P2** (revue adversariale, contexte frais ; code relu à `4b904e8f6`, fiches 82-1a, 82-5b, 81-4a, 81-4b, 88-1b, `droit-tva.md`, conception § 1.3, 3.1, 7.2, 8). **0 CRITICAL, 1 HIGH, 4 MEDIUM, 4 LOW avant remédiation.**
  HIGH : (H1) la ligne d'**impôt préalable** était calculée du montant payé (TTC, aucune pièce) et écrite par une
  proposition implicite — contraire à la conception § 1.3 (« la TVA déductible est celle qui a été facturée », art. 28
  al. 1 LTVA) → C-82-5-22 : elle ne s'écrit que sur `vatCodeId` explicite, la revue la montre (`computed`,
  `explicitChoiceRequired`), audit `tax_line_computed`, Q-82-5-23 (champ `vatAmount`). *Origine : conception d'origine
  de la fiche (aucune remédiation de la P1 ne le touche).* MEDIUM : (M1) décision C-82-0-5 non appliquée — le compte de
  TVA se lisait par le rôle ; de plus aucune lecture non verrouillante des désignations n'existait
  (`get_or_create_default_in_tx` écrit et prend `FOR UPDATE`) → fonction partagée avec 82-1a, lecture ordinaire,
  `kesh-db` touché (quatre modules), `reason` ajouté aux `details` ; *origine : décision neuve de l'orchestrateur,
  remplace C-82-5-5 de la P1* ; (M2) `ReviewProposal` gagne `vat` : une dizaine de sites de construction et
  `map_proposals` (qui aurait perdu le champ en silence pour Stripe et Wise) non recensés → AC-7 ; *origine : même
  classe que le MEDIUM 1 de la P1 (champ ajouté sans recenser les sites), sur un type que la remédiation P1 n'avait
  pas regardé — recyclage de classe, non du correctif* ; (M3) « mémoïsée par (compte, date) » servait à toute
  transaction le plan de la première, et le prédicat « contrepartie en devise » était à recopier de
  `write_provider_entry` → mémoïsation des lectures seules, prédicat unique extrait (AC-2, AC-7) ; *origine : conception
  d'origine* ; (M4) « le chemin sans TVA ne lit rien de neuf » faux (statut lu d'abord ; défaut du compte à lire) et
  porteur d'audit `ProviderAccepted` absent → défaut du compte lu par `counterparty_account` étendue, plus aucune autre
  lecture sans défaut ; `vat_audit` en `#[serde(skip)]` (AC-2, AC-8) ; *origine : conception d'origine*. LOW
  remédiés : citations (`provider_accept.rs:1572-1575`, `manual.rs:119`/`:126`), `ACCOUNT_FROZEN` sur le compte de TVA
  (AC-6, test), transaction en devise à contrepartie CHF (test AC-4), interblocage possible avec la validation d'une
  facture (`FOR UPDATE` du compte de TVA, Dev Notes). Axes relus des remédiations P1 : `skip_serializing_if` et
  enveloppe `WiseProposal` (`wise.rs:348-355`) justes ; `vat_from_gross` partagée et preuve ≤ 0,01 refaite à la main
  (juste, y compris la scission) ; `BaseEtNonDeductible` cohérent ; inventaire par genre complet ; frais `card_group`
  non codés cohérents avec AC-4. Statut inchangé : `drafted` (un HIGH et quatre MEDIUM rendus ; passe suivante requise).
- 2026-12-05 — **Validation P3** (revue adversariale, contexte frais ; code relu au worktree, `6ae7fbb3d`, lignes de
  `4b904e8f6` inchangées aux sites cités ; fiches 82-1a (AC-1, AC-3), 82-5b, 81-5a (AC-8, garde des codes), 88-1b
  (code de `epic/tva-8-gels`) ; conception § 1.3, 1.4, 1.5, 3.1, 7.2, 7.3, 8, 9.2, 9.3, 12 ; `droit-tva.md` § 2).
  **0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW avant remédiation.** MEDIUM remédiés : (M1) le compte de TVA se lisait par un
  `company_invoice_settings::vat_tax_account_in_tx(…, GenreTva)` rendant `CompteTva::{Designe(i64), …}`, absent de
  82-1a, dont l'AC-3 définit `crate::vat_tax_account::compte_tva_designe(conn, company_id, &CompanyInvoiceSettings,
  AccountRole) -> CompteTvaDesigne::{Designe(Account), NonDesigne, MauvaisRole}` → nom, type, signature et emplacement
  de 82-1a partout (Dépendances, AC-2, T0, T2, C-82-5-5), seconde lecture du compte par `counterparty_account`
  retirée (le compte est rendu) ; *origine : remédiation de la P2 (M1), écrite avant que la P3 de 82-1a fixe la
  signature — recyclage* ; (M2) aucune lecture des réglages sans création ni verrou n'existe, et celle de 82-1a
  (`get_or_create_default`, `company_invoice_settings.rs:216`, `INSERT IGNORE` + `commit`) écrirait dans les routes de
  revue (`GET`) et créerait la ligne que l'AC-4 exclut → `find_by_company` neuve dans `kesh-db` (patron
  `round_to_5_centimes`, `:781`), ligne absente → `NonDesigne`, C-82-5-25 ; *origine : remédiation de la P2* ; (M3) le
  titre de l'AC-3 et le début de la signature d'`appliquer_codage` avaient disparu (la ligne commençait à
  « `codage: &Codage, groupe: i16)` »), l'AC-3 restant cité par T2, T3 et l'AC-2 → rétablis ; *origine : remédiation
  de la P2 (édition tronquée)* ; (M4) motif `not_designated` contre `not_configured` de 82-1a, que 82-5b lit déjà
  (C-82-5-35) → `not_configured` | `wrong_role` | `account_unusable` (AC-2, AC-4, AC-6) ; *origine : remédiation de la
  P2* ; (M5) l'AC-9 portait les refus de l'AC-6 « au § 10 » : la garde de 81-5a (`vat-refusals.test.ts`, fiche 81-5a
  AC-8) relève les lignes `VAT_*` de ce tableau et aurait rougi dès la fusion de cette story, qui ne touche pas le
  frontend → refus documentés dans les sections d'acceptation comme codes de `failed[]` (forme de
  `api-external.md:898`, `:900`, `:906`), repli écrit (classement dans `AUTRES_CODES_VAT` ici, cinquième module) si T0
  constate que la garde les relève, C-82-5-26 ; *origine : conception d'origine de la fiche (AC-9 depuis sa création)*.
  LOW remédiés (7) : `validate_lines_accounts_in_tx` déjà au code (`journal_entries.rs:269`, `:284`, 37-3a), non de
  81-4b ; `check_shape` de `card_group` (`wise.rs:779`) et de Stripe (`stripe.rs:291-294`) ; chemin de `ReviewProposal`
  qualifié (`kesh-reconciliation`, homonyme de `kesh-db` à la même ligne) ; appelants de `record_rule_applied`
  (`provider_accept.rs:1926`, `wise.rs:1168`) et trace de la règle bancaire (`reconciliation.rs:4859-4882`) cités ;
  type de release `c` de TVA-2 (§ 9.2, § 9.3) rapproché du changement de contrat (Contexte, Q-82-5-21) ; séquence de
  proposition peut-être déjà extraite par 82-1a (AC-2, T0) ; mère : correspondance « ligne de TVA » complétée
  (C-82-5-22, C-82-5-5). Axes relus des remédiations de la P2, justes au code : ligne `Prealable` sur `vatCodeId`
  explicite seulement (AC-2, AC-4, AC-7, AC-8, AC-9 cohérents) ; `taxLine.computed`, `explicitChoiceRequired` ; sites
  de `ReviewProposal { … }` (`provider_review.rs:575`, `:686`, `:700`, `:716`, `:829`, `:1141`, tests `:1900`,
  `:1994` ; `stripe.rs:563` ; `wise.rs:324`, `:394`) et `map_proposals` (`:570`), la revue Wise `card_group` passant bien
  par `ReviewProposal<WiseProposal>` puis `map_proposals` (`wise.rs:324`, `:536-558`) ; mémoïsation des lectures
  seules ; prédicat de devise (`provider_accept.rs:1572-1575`) ; `counterparty_account` (`kesh-db`
  `provider_review.rs:478-490`) ; huit `ProviderAccepted {` (recompté) ; `ACCOUNT_FROZEN` (bras de 88-1b,
  `provider_accept.rs:1414` et `reconciliation.rs:4862` de sa branche) ; interblocage avec `vat_payable_account_for_write`
  (`:876`, `FOR UPDATE` `:892`). Droit : TVA due d'une vente tirée du montant encaissé, `m·t/(100+t)` — la
  contre-prestation comprend la TVA (art. 24 LTVA) ; écriture datée du paiement, rôles ordinaires en reçu (art. 39
  al. 2, conception § 1.5) : juste. Signal de découpage : aucun (quatre modules, cinq au plus par le repli de l'AC-9 ;
  quatre des cinq MEDIUM sont des recyclages de la P2, mais d'une décision extérieure — la signature de 82-1a — non
  d'un défaut qui revient). Statut inchangé : `drafted` (des MEDIUM ont été rendus ; passe suivante requise).
- 2026-12-05 — **Validation P4** (revue adversariale, contexte frais ; code relu au worktree à `e52a1b4af`, fiches 82-1a,
  82-5 mère, 81-4b, 81-5a (garde de `docs/api-external.md`), 82-5b ; `droit-tva.md` non rouvert : aucun point de droit
  nouveau). **0 CRITICAL, 0 HIGH, 4 MEDIUM, 2 LOW avant remédiation** (dont deux MEDIUM apportés par l'orchestrateur
  depuis la P5 de 82-1a). MEDIUM : (M1) le plan (base, TVA, part non déductible) dépendait d'un montant que
  `resoudre_codage_in_tx` n'avait pas — signature sans montant, alors que le CHF d'une transaction de prestataire en
  devise ne se calcule que dans `write_provider_entry` (`provider_accept.rs:1524-1566`) et que la revue n'a aucun CHF →
  résolution sans montant, plan calculé à l'application (`appliquer_codage` rend un `Result`, inscrit le plan dans le
  `Codage`) et à la revue (CHF : `|montant|`, `merchant_chf` de `wise.rs:287`, cours mensuel, `vat` omis si le cours
  manque), compte de TVA jugé seulement si le plan est `BaseEtTva`, C-82-5-27 ; *origine : conception d'origine de la
  fiche, que ni la P2 (mémoïsation « par proposition ») ni la P3 n'ont éprouvée au montant* ; (M2) preuve d'arrondi de
  l'AC-1 : la majoration « 0,0055 » supposait `t ≤ 10` sans le dire, et la conclusion « aucun avertissement par
  construction » est fausse pour `BaseEtNonDeductible` — 81-4b avertit sans tolérance dès que l'attendu déductible
  n'est pas nul (0,20 à 8,1, 33,33 % : `tva` 0,01, `line_vat_amount(0,19)` 0,02, part écrite 0,00, attendue 0,01) ;
  l'exemple « 0,01 à 33,33 % » de la fiche donnait en fait `BaseSeule` → preuve refaite (`−e·(1 + t/100)`), exception
  écrite, vecteur de sonde, C-82-5-28 ; *origine : remédiation de la P1 (M4), `BaseEtNonDeductible`* ; (M3)
  `compte_tva_designe` rend une `AppError` que `RefusCodage` ne portait pas → `EchecCodage::{Refus, Erreur(AppError)}`,
  conversions par fichier (`db_refusal`, `INTERNAL_ERROR` par proposition, `reconciliation.rs:2543`) ; *origine :
  remédiation de la P3 (M1), signalé par la P5 de 82-1a* ; (M4) mère : `kesh-db` justifié par le compte de TVA désigné,
  qui vit dans `kesh-api` → deux lectures (`find_by_company`, défaut du compte), mère corrigée ; *même origine*. LOW :
  `appliquer_codage` rendant un `Result` (refus rangés dans `failed[]`) ; C-82-5-25 : 82-1a lit désormais
  `find_by_company` (C-82-1a-11). Axes relus des remédiations de la P3, justes au code : `find_by_company` (patron
  `round_to_5_centimes`, `company_invoice_settings.rs:781`, `COLUMNS` `:41`, `get_or_create_default` `:216` insère et
  valide) ; `compte_tva_designe` et `CompteTvaDesigne` de 82-1a AC-3 (signature identique) ; motifs `not_configured` /
  `wrong_role` / `account_unusable` ; AC-3 rétabli entier ; garde de 81-5a : elle ne relève que les lignes
  `` | <statut> | `VAT_…` | `` de la § 10 (fiche 81-5a, AC-8), non les sections d'acceptation en prose
  (`api-external.md:898-906`) — C-82-5-26 tenue ; recoupements : les corps ne sont jamais comparés à la proposition
  rejugée (aucune égalité sur `Proposal`), `double_option` de `helpers.rs:135` déplaçable (`kesh-core` et
  `kesh-reconciliation` portent `serde`). Recyclage : M1 à M3 viennent de remédiations antérieures ou d'un point jamais
  éprouvé, non d'un défaut qui revient ; aucun signal de découpage (quatre modules). **Signalé hors fiche** : 82-1a
  (lignes 31, 301, 456-462, 471, 572) décrit encore 82-5a avec `vat_tax_account_in_tx` / `CompteTva` de `kesh-db` :
  périmé depuis la P3 de 82-5a. Statut inchangé : `drafted` (des MEDIUM ont été rendus ; passe suivante requise).
- 2026-12-05 — **Validation P5** (revue adversariale, contexte frais ; code relu au worktree à `2d4c8eddf` : lignes citées
  de `provider_accept.rs`, `reconciliation.rs`, `wise.rs`, `stripe.rs`, `manual.rs`, `provider_review.rs` des deux
  crates, `company_invoice_settings.rs`, `journal_entries.rs`, `vat.rs`, `money.rs`, `helpers.rs` vérifiées au `sed -n` ;
  fiches 81-4b (contrôle `VAT_AMOUNT_DEVIATION`, `scinder_tva`), 82-1a (AC-3, `compte_tva_designe`), 82-5b (C-82-5-37),
  mère 82-5). **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW avant remédiation.** MEDIUM : (M1) le prédicat de devise était dit
  appelé par `resoudre_codage_in_tx`, qui ne reçoit aucune devise et dont les lectures se mémoïsent par (compte, date)
  — une même règle sert des soldes Wise de devises différentes → prédicat jugé par transaction, hors de la résolution ;
  *origine : remédiations des P2 (prédicat) et P4 (signature sans montant, mémoïsation entière) — recyclage* ; (M2)
  l'exception « groupe sans ligne de TVA » de l'AC-1 ne couvrait que `BaseEtNonDeductible` : un `BaseSeule` né d'une
  `tva` nulle avertit aussi (0,20 à 2,5 : `tva` = arrondi de 0,004878 = 0,00, `line_vat_amount(0,20 ; 2,5)` = arrondi
  de 0,005 = 0,01, demi loin de zéro, `money.rs:66-71`) → exception généralisée (tout groupe sans ligne de TVA dont
  l'attendu 81-4b n'est pas nul), vecteur de sonde, AC-4, AC-8 et C-82-5-28 étendus ; *origine : remédiations des P1
  (`BaseSeule` sur `tva` nulle) et P4 (exception énumérée) — recyclage de la même classe que le M2 de la P4* ; (M3) la
  revue appelait `planifier_codage` seule : ni le jugement du compte de TVA, ni la correspondance des refus, ni la
  traduction en statuts (`rate_missing`, `vat_account_missing`…) n'étaient dits pour elle, d'où deux jugements
  possibles du même codage → `juger_codage`, pure, seule fonction de jugement, appelée par `appliquer_codage` et par la
  revue, table des statuts écrite (AC-3, AC-7) ; *origine : remédiation de la P4 (plan déplacé à l'application et à la
  revue) — recyclage*. LOW remédiés (6) : CHF de la revue au mois de `payment_date(t)` et par `fx_chf`, le calcul de
  `write_provider_entry` (`:1527`, `:1553-1560`) ; un `vatCodeId` nombre sur une contrepartie en devise était forcé sans
  code en silence → refus `VALIDATION_ERROR` `vat_code_on_foreign_counterparty` (AC-3, AC-5, AC-6, AC-9, C-82-5-30) ;
  « `tva` nulle (montant d'un centime) » imprécis (jusqu'à 0,06 à 8,1, 0,20 à 2,5) ; lecture du défaut côté banque
  tranchée (les `SELECT` de `reconciliation.rs:1372-1373` et `:4547-4549` gagnent la colonne ; `compte_contrepartie`
  porte le défaut lu par l'appelant) ; dérivations de `VatProposalView` (`ReviewProposal` dérive `Eq`,
  `provider_review.rs:476`) ; mère : la ligne de 82-5a du tableau de découpage nomme `kesh-db`. Axe 3 tranché : `role`
  et `category` ajoutés à `VatProposalView` (C-82-5-29, suggestion C-82-5-37 de 82-5b). Axes relus des remédiations de
  la P4, justes au code : `write_provider_entry` (`provider_accept.rs:1513-1620` : `amount.abs()` en CHF, `known_chf` sans
  appelant, `month_rate` `:1453` puis `fx_chf`) ; résolution sans montant ; `appliquer_codage -> Result` converti par
  `failed(…)` / `FailedProposal` ; preuve d'arrondi refaite (`base·t/100 − tva = −e·(1 + t/100)`, ≤ 0,01 pour `t ≤ 100`,
  puis ≤ 0,01 entre valeurs du centime ; scission par monotonie et équivariance de l'arrondi au centime) ; vecteurs de
  l'AC-1 recalculés (108,10, 10,00, 1,00, 0,01, 1000,00, 0,20 à 8,1 et 33,33 %) ; `EchecCodage::{Refus, Erreur(AppError)}`
  (`AppError::Database(#[from] DbError)`, `errors.rs:207` ; `db_refusal` rend déjà `Abort` sur interblocage,
  `provider_accept.rs:634-636` ; `DATABASE_ERROR` puis rejeu côté banque, `reconciliation.rs:2504-2506`) ; mère
  (`find_by_company` et défaut du compte dans `kesh-db`). Revue d'une transaction en devise : `vat` calculé au cours
  mensuel, omis si le cours manque, `foreign_counterparty` si la contrepartie est dans la devise du solde. **Signal de
  découpage** : M1 à M3 sont des recyclages de remédiations (M2 de la même classe que le M2 de la P4) ; quatre modules
  inchangés ; la classe « avertissement impossible par construction » est désormais fermée par une condition générale
  (attendu 81-4b non nul sur un groupe sans ligne de TVA), non par une énumération — découpage non proposé, signal
  déclaré au mainteneur. **Signalé hors fiche (82-5b)** : lire `vat.category` et `vat.role` (C-82-5-29) plutôt que la
  liste des codes (C-82-5-37) ; envoyer `null` pour une proposition `foreign_counterparty` et libeller le refus
  `VALIDATION_ERROR` `vat_code_on_foreign_counterparty` (C-82-5-30). Statut inchangé : `drafted` (des MEDIUM ont été
  rendus ; passe suivante requise).
- 2026-12-05 — **Validation P6** (passe ciblée, une lentille : régressions de la remédiation P5, commit `5c17bcb3d` relu en
  diff, chaque phrase changée vérifiée au code du worktree et dans la fiche 81-4b AC-5 ; lignes lues :
  `provider_accept.rs:1519-1575` (`payment_date`, `month_rate`, `fx_chf`, `counterparty_foreign`), `:1453`,
  `reconciliation.rs:1372-1373` et `:4547-4549`, `provider_review.rs:476` (dérivations), `routes/wise.rs:287`, `:990-995`,
  `:1043-1048`, `manual.rs:85`, `:119`, `:126`, 81-4b AC-5 « groupe sans ligne `tax` »). **0 CRITICAL, 0 HIGH, 0 MEDIUM,
  5 LOW avant remédiation, tous remédiés** : (L1) AC-2 disait le prédicat de devise appelé « dans `juger_codage` », qui
  ne reçoit que `en_devise` (AC-3) → calculé par l'appelant ; (L2) `en_devise` non dit pour le `card_group` et la règle
  bancaire → `false`, leur charge est toujours en CHF (`COUNTERPARTY_CURRENCY_MISMATCH`, `foreign: None`) ; (L3) statuts
  de refus de la revue sans source de `role` et de `category` ni de champs omis, et provenance `none` absente de la table
  → dits ; (L4) le calcul CHF partagé « si T2 le juge » laissait la copie permise → extraction obligatoire (T3), `known_chf`
  ignoré par la revue, `wise.rs:287` qualifié (`kesh-api`) ; (L5) audit `override_none` contre une contrepartie en devise,
  où la proposition n'avait aucun effet → non écrit (provenance finale). Vérifiés justes, sans changement : exception
  « groupe sans ligne de TVA dont l'attendu 81-4b n'est pas nul » (0,20 à 2,5 : `tva` 0,00, attendu 0,01 ; 0,20 à 8,1 et
  33,33 % : écrite 0,00, attendue 0,01 ; jusqu'à 0,06 à 8,1 pour `tva` nulle ; 0,06 à 8,1 sans avertissement car
  `line_vat_amount` = 0,00) ; `juger_codage` seule fonction qui juge, `planifier_codage` appelée par elle seule ;
  C-82-5-30 (`failed(id, "VALIDATION_ERROR", {reason…})`, forme déjà au code `provider_accept.rs:1521-1525`, par
  proposition en `failed[]`, Pattern batch) ; les deux `SELECT` de `reconciliation.rs` ; `ReviewProposal` dérive `Eq`.
  **Les 5 LOW ne viennent pas d'une remédiation par recyclage de sévérité** (L1, L2, L3, L5 : précisions de la rédaction
  P5 ; L4 : formulation conditionnelle de la P5). Signal de découpage : aucun, quatre modules inchangés, aucune
  nouvelle classe de défaut. Axes non exercés : le reste de la fiche (hors commit P5), le manuel, l'i18n, les captures
  (hors lentille). Statut : `ready-for-dev` (0 finding au-dessus de LOW).
- 2026-12-05 — **Développement** (`bmad-dev-story`, mode non interactif). Tests d'abord (AC-1 de `kesh-core` et douze
  tests d'intégration constatés rouges), puis le code : `planifier_codage`, `double_option` déplacé, la séquence de
  proposition extraite (`proposer_code_du_defaut`), le défaut lu avec la contrepartie, le module
  `routes/contrepartie_tva.rs` (résolution, jugement, application, audit, vue de la revue, mémoire), les branchements
  (frais et règles des prestataires, paiement par carte Wise groupé, règle bancaire), la revue et les candidats, la
  documentation de l'API. Commits : `12875d2d4` (code et tests), `e77c3f764` (documentation), `4410eaee4` (test),
  `c1624028b` (dernier commit de code). Gates au dernier commit de code : fmt, clippy, nextest complète 7882/7882,
  gate frontend vert (7235 tests). Écarts et choix C-82-5a-dev-1 à 7 : Dev Agent Record. Statut : `review`.
- 2026-12-06 — **Reprise de la branche de l'epic** (commit de fusion `2d590ee38`) : 81-1c (codes lisibles,
  juridiction, `TauxALaDate` par juridiction), 81-1d, 82-2a. Fusion sans conflit de texte ; adaptation au code de 81-1c
  dans le même commit de fusion : le taux du codage se lit dans la juridiction du code
  (`find_for_category_at_date(…, lu.jurisdiction, …)`, `contrepartie_tva.rs`), les fixtures pures (`CodeLu`, `VatCode`)
  portent `CH`. `proposer_code_du_defaut` et `tests/common/tva_contrepartie.rs` compilent et passent tels quels (la
  colonne `jurisdiction` vaut `CH` par défaut, le libellé `product-vat-normal` demeure). Aucun compteur touché de notre
  côté (ni i18n, ni migration, ni registre) : rien à recompter.
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A ; rapport hors dépôt). **0 CRITICAL, 0 HIGH, 0 MEDIUM,
  4 LOW.** Corrigés dans la story (LOW du périmètre, un lot) : (L1) l'audit `override_none` s'écrivait pour un `null`
  contre toute proposition, même sans effet (prémisse vérifiée : `resoudre_codage_in_tx` rendait le `Codage` dès la
  lecture du défaut sous `SansCode`, et `audit_tva` n'excluait que `foreign_counterparty`) — l'AC-8 dit « contre une
  proposition **que l'écriture aurait appliquée** » : sous `null`, la proposition est désormais résolue comme
  l'écriture l'aurait résolue (`completer_codage`, extrait de la résolution, usage `Ecriture`, `proposition_ecartee`),
  `appliquer_codage` la juge sur le montant (`proposition_aurait_code`), et la trace ne s'écrit que si elle aurait codé
  la ligne — rien pour l'impôt préalable à confirmer, un genre non automatisé, une contrepartie en devise, une
  proposition refusée (taux absent, compte de TVA) ; test unitaire étendu et test par le chemin réel
  `banque_null_contre_une_proposition_sans_effet` (achat, genre `acquisition`, taux absent, contre-épreuve sur une
  vente) ; `docs/api-external.md` dit la règle. (L3) test Stripe `s825a_frais_stripe_codes_par_la_revue_et_l_acceptation`
  (`stripe_reconciliation_e2e.rs`, montage de ce fichier) : revue `coded`, proposition renvoyée telle quelle codée en
  base seule avec trace `vat`, code d'achat explicite en base 2.97 et impôt préalable 0.23. (L4) test
  `s825a_paiement_par_carte_groupe_refus_par_proposition_et_null` : lot de deux paiements par carte, l'un refusé
  `VAT_CODE_NOT_FOUND` en `failed[]` sans écriture, l'autre sur `null` sans code ni trace ; puis
  `CONFIGURATION_REQUIRED` par proposition. Partie du L4 rejetée : « code choisi sur contrepartie en devise » est
  inatteignable pour un `card_group` (`wise.rs`, `if let Some(c) = compte.currency.as_deref() && c != BASE_CURRENCY`
  → `COUNTERPARTY_CURRENCY_MISMATCH` avant le codage ; ligne de charge écrite `foreign: None`) — le refus
  `vat_code_on_foreign_counterparty` reste couvert par `paypal_frais_chf_et_frais_en_devise`. (L2, hors périmètre,
  exposition à 81-1c) : traitée par la fusion ci-dessus — erreur de compilation franche comme prévu, corrigée ;
  `contrepartie_tva_e2e` rejoué vert. Aucun renvoi en issue. Symptôme grepé (`override_none` : code, tests, docs,
  manuels, i18n) : seul `docs/api-external.md:1133` le décrivait, corrigé. Gates (code final) : fmt, clippy workspace
  `-D warnings` verts ; nextest ciblée (quatre binaires et tests purs) 161/161 ; **nextest complète 7986/7986** (20
  ignorés, place 1) ; gate frontend vert (check, lint-i18n-ownership, Vitest 7341 tests / 417 fichiers, build). E2E
  non relancé : aucun écran touché par la remédiation. Production touchée : oui (`contrepartie_tva.rs`) — passe
  suivante requise.
- 2026-12-06 — **Revue de code P2** (passe ciblée, une lentille, modèle C ; sur `0945bbbd4` et les adaptations à
  81-1c de la fusion `2d590ee38`). Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, du périmètre. (L-P2-1)
  `docs/api-external.md` ne nommait que le compte de TVA non désigné parmi les refus qui suppriment la trace
  `override_none` : complété (mauvais rôle, compte inutilisable). (L-P2-2) la sonde de la proposition écartée propage
  par `?` les erreurs de base de ses lectures : **rejeté** — ces lectures se font dans la transaction de
  l'acceptation, dont une erreur de base est fatale de toute façon ; l'avaler masquerait une panne réelle et ferait
  écrire une trace d'audit fausse (choix C-82-5a-rp2-1). Remédiation hors code de production (une phrase de
  documentation, cette entrée). **Boucle de revue close** : P1 0/0/0/4 → P2 ciblée 0/0/0/2. Statut : **`done`**.
