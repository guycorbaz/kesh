# Story 82-1a : Assistant de TVA côté serveur — la route

Status: done

<!-- Fille de `82-1-assistant-tva-serveur.md` (mère `split`, découpée à sa création le 2026-12-05, choix C-82-1-8).
     Les dépendances, le contexte, les choix C-82-1-1 à C-82-1-7 et les questions Q-82-1-1 à Q-82-1-3 sont dans la
     mère ; cette fiche les applique. Lignes citées vérifiées au `grep -nF` sur `epic/82-saisie-recodage` à
     `4b904e8f6` puis, à la validation P2, à `e043b8a0b` (mêmes lignes), puis, à la validation P4, à `8bec14b70` (mêmes lignes ; compteurs de `audit_route_registry.rs` relus à cette référence), sauf mention (code de 81-4a lu sur sa branche à `d8b50bd2a`, par `git show`). -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-1a-assistant-tva-route`, partie de `epic/82-saisie-recodage` **après la fusion, dans la branche
de l'epic, de l'Epic 81 jusqu'à 81-4b** (81-4a et 81-4b, en plus de 81-1a, 81-2a et 81-3 déjà présentes).
**Issue** : refs #396 (b ; c pour la saisie manuelle) — aucun mot-clé de fermeture. **Migration** : aucune (une
migration serait un défaut de cette fiche). **Bloque** : 82-1b.

**Modules touchés : quatre** *(validation P5)* — `kesh-core` (module neuf `accounting/vat_assistant.rs`, fonction `vat_from_gross` dans
`accounting/vat.rs`), `kesh-api` (route, refus, registres), `kesh-i18n` (messages des refus neufs), `kesh-db` (une lecture
seule : `company_invoice_settings::find_by_company`, sans création ni verrou, partagée avec 82-5a, C-82-1a-11 — si 82-5a
ne l'a pas déjà écrite ; les autres lectures sont génériques par 81-4b, AC-3 et AC-5 de sa fiche ; si T0 constate un autre
manque, l'ajout est une lecture du même module). Quatre modules, sous la borne de cinq. Le frontend n'est
pas touché (82-1b).

## Dépendances

| Story | Ce que cette fiche en attend | État au 2026-12-05 |
|---|---|---|
| 81-1a | `VatCode` (`kind()`, `methods()`, `rate_category`, `deductible_pct`, `active` — `crates/kesh-db/src/entities/vat_code.rs:22-56`) ; `vat_codes::find_by_id_for_company`, `equivalences_of_in_tx` (`repositories/vat_codes.rs:108`, `:124`, sur une `Transaction`) | fusionnée |
| 81-2a | `vat_rates::find_for_category_at_date` (`repositories/vat_rates.rs:226`, prédicat daté `PorteeTaux::ALaDate`) | fusionnée |
| 81-3 | `vat_settings::status_at_on(&mut *tx, company_id, date)` (`repositories/vat_settings.rs:82`) → `StatutTva` (`kesh-core/src/accounting/vat_settings.rs:456-465`), `ReglageAnnee.method`, `.prices_include_vat` (`:256`, `:264`), `MotifNonAssujetti::as_str` | fusionnée |
| 81-4a | `LineVat`, `VatLineRole` (`kesh-core/src/accounting/vat_lines.rs`, branche de 81-4a : `:22`, `:77`) ; forme de la ligne du `POST` (`CreateJournalEntryLineRequest`, `VatLineRequest` `{ codeId, role, group, baseAmount? }`, `routes/journal_entries.rs:72-128` sur sa branche) que la réponse de cette route **reprend** pour être postable telle quelle ; rôles de compte `VatPayable`, `VatRecoverable` | en revue, non fusionnée |
| 81-4b | `vat_lines::proposer_code` et `Proposition`/`SourceProposition` (AC-2) ; `vat_lines::controler_lignes`, `LigneACoder`, `CodeLu`, `RefusTva`, `AvertissementTva` (AC-2, AC-4, AC-5) ; `vat_lines::scinder_tva` (AC-2) ; l'avertissement d'un groupe sans ligne `tax` (AC-5, C-4b-v1-4 : la TVA facturée à `0.00` sur un code imposable) ; `find_for_category_at_date` générique sur l'exécuteur (AC-5) ; `accounts::find_by_id_in_company` générique (AC-3) ; `DbError::VatLineRefused(RefusTva)` et la table `vat_line_db_refusal` d'`AppError::into_response` (AC-4, *Transport*) ; route `GET /api/v1/vat-codes/proposal` (AC-3), dont cette route reprend la lecture du compte, du code et des équivalences | fiche drafted, non développée |
| 82-5a (parallèle) | rien d'obligatoire : elle partage `vat_from_gross` (AC-1) et la fonction du compte de TVA désigné (AC-3, C-82-0-5) — la première des deux arrivée les écrit, l'autre les appelle. Nom et emplacement arrêtés par l'orchestrateur (C-82-0-5, Q-82-1a-2 tranchée) : `crate::vat_tax_account::compte_tva_designe`, `CompteTvaDesigne`, dans `kesh-api` ; 82-5a s'y est alignée (sa validation P3). Elle partage aussi la lecture `company_invoice_settings::find_by_company` (`kesh-db`, sans création ni verrou, C-82-5-25 de sa fiche, C-82-1a-11) | fiche drafted *(validation P3)* |
| Epic 88 | rien : la route n'écrit rien (C-82-1-1) | — |

## Story

En tant qu'**utilisateur (ou intégrateur par l'API) qui saisit un achat ou une vente d'une société assujettie**,
je veux **une route qui, depuis le montant de la pièce, sa TVA facturée et le compte, me propose les lignes codées de
l'écriture** selon le réglage TVA de la date (méthode, convention de prix, déductibilité),
afin que **la logique de TVA de la saisie manuelle vive au serveur** (#396 b) et que **la TVA déductible soit celle de
la pièce** (#396 c).

## Acceptance Criteria

**AC-1 — `vat_from_gross` (`kesh-core`).** `crates/kesh-core/src/accounting/vat.rs` gagne
`pub fn vat_from_gross(gross: Decimal, rate_percent: Decimal) -> Decimal` = `gross × rate / (100 + rate)` arrondi par
`Money::new(…).round_to_centimes().amount()` (même arrondi que `line_vat_amount`, `vat.rs:40-44` : aucun second
arrondi écrit), ré-exportée à côté de `line_vat_amount` (`accounting/mod.rs:35`). Doctest et tests : 108.10 à 8,1 →
8.10 ; 100 à 8,1 → 7.49 ; 0 % → 0.00 ; demi-centime (cas construit) ; un TTC à 7,7 % (2023). Doc-comment : C-82-1-6
(la story TVA-8.3 la réemploie) et « l'appelant borne l'entrée » (C-82-1a-5 : la multiplication de `Decimal` panique au dépassement).

**AC-2 — Fonction pure `proposer_lignes` (`kesh-core`).** Module neuf `crates/kesh-core/src/accounting/vat_assistant.rs`
(déclaré et ré-exporté dans `accounting/mod.rs`, doc de module citant la conception § 1.3, § 1.4, § 3.1 et #396).
Entrée `EntreeAssistant` : `genre` (`GenreAssistant::{Achat, Vente}`), `statut: &StatutTva`, `code: Option<(i64,
&CodeLu)>` (le code retenu, AC-3), `taux: Option<Decimal>` (taux de la catégorie du code à la date, `None` si le code n'a
pas de catégorie ou si aucun taux n'existe à la date), `montant: Decimal`, `tva_facturee: Option<Decimal>`,
`compte_principal`, `contrepartie` (ids), `compte_tva: CompteTva` — `CompteTva::{Designe(i64), NonDesigne,
MauvaisRole}`, établi par la route (AC-3) : `proposer_lignes` ne lit rien et doit pouvoir rendre les deux motifs de
`TaxAccountMissing` *(validation P1 : `Option<i64>` ne savait pas dire `wrong_role`)*. Sortie `Result<Brouillon, RefusAssistant>`,
`Brouillon { mode: Option<ModeMontant>, source_tva: Option<SourceTva>, lignes: Vec<LigneProposee> }`,
`ModeMontant::{Net, Brut}`, `SourceTva::{Facturee, Calculee}`, `LigneProposee { compte, debit, credit, vat:
Option<LineVat>, part: Part }`, `Part::{Base, Tva, NonDeductible, Contrepartie}`. Les montants sont arrondis au centime
avant le calcul (AC-4). Règles, **dans cet ordre** :

0. **Genre du code retenu, dans toutes les règles** *(validation P3, C-82-1a-8)* : un code de genre `sale` sur un
   `Achat`, ou de genre `purchase` sur une `Vente`, est refusé `CodeKindMismatch { expected }` quel que soit le statut
   — sinon, en TDFN, au taux forfaitaire ou hors assujettissement, un code de vente posé sur l'achat d'une
   immobilisation (compte qui n'est pas de type `Expense`, donc hors du rang 8 de 81-4b) passerait tous les contrôles
   et porterait le prix d'achat au chiffre d'affaires du décompte (chiffres 200 à 2xx). Les genres `outside`,
   `acquisition` et `correction` ne sont pas jugés ici en règles 1 et 2 (`outside` est le seul que `proposer_code`
   propose hors assujettissement ; les deux autres y tombent au rang 3 de 81-4b) ; la règle 3 reste plus stricte.
   *(Validation P4 : la règle 0 vaut aussi pour un code **proposé** — le défaut d'un compte qui serait un code de vente
   sur un achat : l'utilisateur en choisit un autre par `vatCodeId` ; et, refusant le genre `sale` sur tout achat, elle
   rend inatteignable le rang 8 de 81-4b, « code de vente au débit d'un compte de charge ».)*
1. **Non assujettie** (`NonAssujetti`) : `tva_facturee` posée et non nulle (C-82-1a-10) → refus `NoTaxLine { reason: not_registered |
   year_not_set }` ; sinon **deux** lignes au montant saisi (principale, contrepartie), `mode` `None`, la ligne
   principale codée en rôle `base`, groupe 1, si un code est retenu (sinon sans code). Un code **proposé** est déjà
   admis hors assujettissement (`proposer_code` de 81-4b ne propose que le genre `outside` ou `sale` sans catégorie) ;
   un code **saisi** est posé tel quel, et `controler_lignes` le refuse au rang 3 de 81-4b
   (`VAT_CODE_NOT_REGISTERED`) s'il est imposable — jamais retiré en silence *(validation P1)*.
2. **Assujettie, TDFN ou taux forfaitaire** (`reglage.method` ≠ `effective`, conception § 1.4) : `mode` = `Brut` quelle
   que soit `prices_include_vat` ; aucune ligne de TVA ; `tva_facturee` posée et non nulle → refus `NoTaxLine { reason: method }` ;
   deux lignes au montant TVA comprise ; la ligne principale codée en `base`, groupe 1, si un code est retenu (sinon
   sans code).
3. **Assujettie, méthode effective** : un code est **requis** (refus `CodeRequired` sinon) et son genre doit
   correspondre (`Achat` → `purchase` ; `Vente` → `sale` ; refus `CodeKindMismatch { expected }` sinon — un code
   `acquisition`, `outside` ou `correction` ne passe pas par l'assistant). `mode` = `Brut` si `prices_include_vat`,
   `Net` sinon.
   - Le code n'a pas de catégorie de taux (vente exonérée ou exportée, chiffres 220, 230…) : `tva_facturee` posée et non nulle →
     refus `NoTaxLine { reason: no_rate_category }` ; deux lignes, la principale codée en `base`.
   - Sinon : `tva_facturee` posée → TVA = `tva_facturee`, `source_tva` = `Facturee` ; absente → taux requis (refus
     `RateMissing { category }` si `taux` est `None`), TVA = `line_vat_amount(montant, taux)` en `Net`,
     `vat_from_gross(montant, taux)` en `Brut`, `source_tva` = `Calculee`. En `Net` : base = montant, TTC = base + TVA ;
     en `Brut` : TTC = montant, base = TTC − TVA, refus `VatNotBelowGross` si TVA ≥ TTC.
   - TVA > 0 (pour un achat : part déductible `ded` > 0) → `compte_tva` doit être `Designe` (refus
     `TaxAccountMissing { reason: not_configured }` sur `NonDesigne`, `{ reason: wrong_role }` sur `MauvaisRole`) ;
     aucune ligne de TVA à poser → `compte_tva` n'est pas jugé (une société en TDFN, ou qui ne vend qu'exonéré, n'a
     pas à désigner de compte de TVA).
   - **Achat** : `(ded, non_ded) = scinder_tva(TVA, deductible_pct)` (81-4b) ; lignes, dans cet ordre : débit
     principal = base (`base`, groupe 1) ; débit `compte_tva` = `ded` (`tax`, groupe 1) si `ded` > 0 ; débit principal
     = `non_ded`, **ligne ordinaire sans `vat`** (C-4-18 de 81-4b) si `non_ded` > 0 ; crédit contrepartie = TTC.
   - **Vente** : débit contrepartie = TTC ; crédit principal = base (`base`, groupe 1) ; crédit `compte_tva` = TVA
     (`tax`, groupe 1) si TVA > 0. (`deductible_pct` ne s'applique pas à une vente.)
   - TVA = 0 (taux 0, ou TVA facturée 0.00) : aucune ligne de TVA ; la base reste codée.

L'écriture rendue est **équilibrée par construction** (Σ débits = Σ crédits, au centime) : test de propriété sur une
table de cas (les deux genres, les deux modes, 100 / 50 / 0 % déductibles, TVA facturée et calculée). Aucune ligne à
0.00 n'est rendue (`chk_jel_debit_credit_exclusive`). Tests unitaires : chaque règle et chaque refus ; le cas #396 c
(TTC 108.15, TVA facturée 8.15 au taux 8,1 : la ligne de TVA vaut **8.15**, non 8.10).

**AC-3 — La route `POST /api/v1/journal-entries/vat-assistant`.** Handler `journal_entries::vat_assistant`
(`crates/kesh-api/src/routes/journal_entries.rs`), monté dans `comptable_routes` à côté de `/journal-entries/conversions`
(`crates/kesh-api/src/lib.rs:704-707` : Administrateur et Comptable ; Consultation `403` comme tout `POST` ; clés d'API
`read-write` admises comme la création d'une écriture, `docs/api-external.md:238`). Corps (camelCase ; le handler prend `Json<…>` comme les autres routes du fichier,
`routes/journal_entries.rs:915`, dont un échec de désérialisation rend **`422` en texte** : pour que les refus de
l'AC-4 soient des `400 VALIDATION_ERROR` nommant le champ, **tous** les champs sont facultatifs à la désérialisation
(`#[serde(default)]`, `Option<…>`) et jugés dans le handler, patron `VatLineRequest` de 81-4a ; `kind`, `date`,
`amount` et `invoicedVat` sont des **chaînes** (patron `ForeignLineRequest`) ; `accountId`, `counterpartyAccountId` et
`vatCodeId` des `Option<i64>`, dont un mauvais type JSON (`"12"`) rend le `422` d'axum, comme `codeId` au `POST`
*(validation P1 : la fiche promettait `400` pour une date mal formée ou un compte absent, ce qu'un champ requis ou un
`deserialize_with` sur un corps `Json` ne rend pas)*) :

```json
{ "kind": "purchase" | "sale", "date": "AAAA-MM-JJ", "accountId": 12, "counterpartyAccountId": 34,
  "vatCodeId": 5,            // facultatif : sinon proposé par le compte
  "amount": "108.15",        // TTC ou HT selon la convention de l'année (réponse : amountMode)
  "invoicedVat": "8.15" }    // facultatif : la TVA de la pièce
```

`date` est une `Option<String>` analysée à la main (`NaiveDate::parse_from_str(…, "%Y-%m-%d")`, absente ou mal
formée → `400 VALIDATION_ERROR` nommant `date`), puis bornée par `dates_recues::borner(d, "date")`
(`crates/kesh-api/src/dates_recues.rs:55`, classe B de son en-tête), **avant** toute lecture. *Pas* de
`deserialize_with = dates_recues::date` (`:43`) : sur un corps `Json`, il rend `422` en texte (classe C, en-tête de
`dates_recues.rs:7-9`). La garde `crates/kesh-api/tests/dates_recues_garde.rs` ne voit pas une date en chaîne (angle
mort écrit à son en-tête, « une chaîne de date analysée à la main ») : ce sont les tests e2e de l'AC-4 (absente, mal
formée, année 999 et 10000) qui la tiennent. Puis, dans **une
transaction de lecture** ouverte par la route (patron de la route de proposition de 81-4b, AC-3), terminée par
`rollback` : le réglage de facturation, par la lecture **sans création ni verrou**
`company_invoice_settings::find_by_company(&mut *tx, company_id) -> Result<Option<CompanyInvoiceSettings>, DbError>`
(`SELECT … WHERE company_id = ?`, lecture partagée avec 82-5a, C-82-5-25 de sa fiche ; écrite par la première des deux
stories arrivée, avec son test « ligne absente : `None`, aucune ligne créée » ; C-82-1a-11) — ligne absente → `CompteTva`
`NonDesigne`, sans rien créer ; **jamais** `get_or_create_default` (`repositories/company_invoice_settings.rs:216`, qui
insère la ligne par défaut et valide sa propre transaction : une proposition n'écrit rien) **ni**
`get_or_create_default_in_tx` (`:250`, `INSERT IGNORE` et `FOR UPDATE` : bloquerait un `PUT` concurrent des réglages
derrière une simple proposition) *(validation P5 ; la P1 avait retenu `get_or_create_default`)* ; le statut (`status_at_on(&mut *tx, …)`), les deux comptes et, s'il est désigné, le compte de TVA du genre
(`accounts::find_by_id_in_company`, générique par 81-4b ; compte principal ou contrepartie d'une autre société → `404` ;
leur `role` et leur `account_type` alimentent les `LigneACoder` de `controler_lignes`, qui exige ces deux champs pour
**chaque** ligne, ligne de TVA comprise), le code saisi
(`vat_codes::find_by_id_for_company` ; inconnu ou d'une autre société → `400 VAT_CODE_NOT_FOUND`, le code de 81-4b,
rendu ici par la table des refus de l'assistant avec `details: { "field": "vatCodeId" }` — aucune ligne n'existe
encore, donc pas de `details.line` — et le message `error-vat-assistant-code-not-found`) ou,
sans code saisi, la proposition par `vat_lines::proposer_code` sur le défaut du compte principal et ses équivalences
(**la même lecture que `GET /vat-codes/proposal`**, extraite en une fonction de la route partagée par les deux handlers :
DRY, aucune seconde copie de l'ordre de proposition), le taux de la catégorie du code à la date
(`find_for_category_at_date`, dans la transaction). Le compte de TVA est celui des réglages de facturation lus
ci-dessus (C-82-1-4) : `default_vat_recoverable_account_id` à l'achat, `default_vat_payable_account_id` à la vente
(`entities/company_invoice_settings.rs:29`, `:27`). La route en tire `CompteTva` (AC-2) : `NonDesigne` si la colonne
est nulle, si la société n'a pas de ligne de réglages de facturation (`find_by_company` rend `None` : rien n'est créé), ou si le compte n'est plus lu dans la société ; `MauvaisRole` si son rôle n'est pas `VatRecoverable` à
l'achat ni `VatPayable` à la vente ; `Designe(id)` sinon. Un compte de TVA archivé ou non imputable reste `Designe` :
c'est le `POST` qui le refusera (même règle que les deux autres comptes, ci-dessous).
**Une seule fonction choisit ce compte, partagée avec 82-5a** *(validation P3, décision de l'orchestrateur C-82-0-5,
qui tranche Q-82-5-22 au profit de la règle C-82-1-4)* : `crate::vat_tax_account::compte_tva_designe(conn: &mut
MySqlConnection, company_id: i64, reglages: &CompanyInvoiceSettings, role: AccountRole) -> Result<CompteTvaDesigne,
AppError>`, module neuf `crates/kesh-api/src/vat_tax_account.rs` ; `role` ∈ `VatRecoverable` (lit
`default_vat_recoverable_account_id`) ou `VatPayable` (lit `default_vat_payable_account_id`), tout autre rôle →
`AppError::Internal` ; `CompteTvaDesigne::{Designe(Account), NonDesigne, MauvaisRole}` — le compte **lu** est rendu,
pour que 82-1a en tire `role` et `account_type` (`LigneACoder`) et que 82-5a juge lui-même archivé et non imputable
(son refus `CONFIGURATION_REQUIRED`), chacun avec sa table de refus. La fonction ne lit **pas** les réglages : chaque
appelant les lit dans sa transaction par la même lecture `find_by_company` (82-1a dans sa transaction de lecture,
ci-dessus ; 82-5a dans sa transaction d'écriture ; C-82-1a-11), et n'appelle pas la fonction si la ligne est absente et la lecture du compte se fait par `accounts::find_by_id_in_company` générique (81-4b, AC-3) sur `conn`
(`&mut *tx`). **La première des deux stories arrivée l'écrit** sous ce nom et cette signature, avec ses tests (les
trois issues, un rôle hors liste, un compte d'une autre société → `NonDesigne`) ; l'autre l'appelle (même règle que
`vat_from_gross`, AC-1). 82-1a la convertit en `CompteTva` de `kesh-core` (`Designe(a)` → `Designe(a.id)`) : deux
énumérations voisines, parce que `kesh-core` ne voit pas l'`Account` de `kesh-db`. La route appelle
`proposer_lignes` (AC-2), puis **`vat_lines::controler_lignes`** (81-4b)
sur les lignes proposées (`codes_avant` vide, taux par catégorie lus ci-dessus) : un refus garde **le code et les
`details` de 81-4b** (`details.line` = rang 1-based dans les `lines` que la réponse aurait portées, plus `details.part`,
la `part` de cette ligne) mais s'écrit **sans rang dans son message** — l'utilisateur ne voit jamais ces lignes
(C-82-1a-7, Q-82-1b-1) : la route passe par `vat_line_db_refusal` (81-4b, qui prend un `&DbError` : la route enveloppe le `RefusTva` dans `DbError::VatLineRefused`, sans rien écrire) pour le code et les `details`, puis remplace
le message des refus qu'une proposition peut produire (rangs 2, 3, 4 et 7 de 81-4b ; le rang 8 est inatteignable, règle 0 de l'AC-2) par celui de la clé
`error-vat-assistant-line-*` correspondante, sans `$line` (AC-6) ; les autres rangs, inatteignables par construction,
gardent le message de 81-4b. Les avertissements (`VAT_AMOUNT_DEVIATION` si la TVA facturée s'écarte de base × taux de plus
d'un centime, `VAT_RATE_MISSING_AT_DATE`) vont dans `warnings`. **La TVA facturée de `0.00` sur un code à taux non nul** *(validation
P6, qui corrige la P5 : la route ne pose aucun avertissement elle-même)* : elle ne produit aucune ligne `tax`, mais
`controler_lignes` n'attend pas de ligne `tax` pour avertir — l'AC-5 de 81-4b (C-4b-v1-4) avertit déjà un **groupe sans
ligne `tax`** (méthode effective) dont le code a une catégorie de taux et dont l'attendu (part déductible comprise pour
un code d'achat) n'est pas nul : `VAT_AMOUNT_DEVIATION` sur la première ligne `base` du groupe, `found` `"0.00"`. Cet
avertissement vient donc de `controler_lignes` et se range dans `warnings` comme les autres ; **la route n'en ajoute pas
un second** (il serait en double). Sans lui, une vente codée imposable porterait sa base au décompte sans TVA due au
grand livre, en silence : T0 relit cette règle dans le code de 81-4b ; si elle n'y est pas, c'est un écart à signaler à
l'orchestrateur et à 81-4b, non à combler dans la route. **Rien n'est écrit** : aucune ligne, aucune entrée
d'audit, aucune ligne de réglages de facturation *(validation P5)* ; la transaction de lecture se termine par `rollback`
(ou par sa chute).

Réponse `200` :

```json
{ "kind": "purchase", "date": "2026-03-10", "subject": true, "reason": null,
  "method": "effective", "consideration": "agreed", "amountMode": "gross", "pricesIncludeVat": true,
  "vatCodeId": 5, "codeSource": "account", "rate": "8.10", "vatSource": "invoiced",
  "lines": [
    { "accountId": 12, "debit": "100.00", "credit": "0.00", "vat": { "codeId": 5, "role": "base", "group": 1 }, "part": "base" },
    { "accountId": 1170, "debit": "8.15", "credit": "0.00", "vat": { "codeId": 5, "role": "tax", "group": 1 }, "part": "tax" },
    { "accountId": 34, "debit": "0.00", "credit": "108.15", "part": "counterparty" } ],
  "warnings": [ { "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 1, "expected": "8.10", "found": "8.15" } ] }
```

`subject` / `reason` : le statut de la date (`reason` ∈ `not_registered`, `year_not_set`, `null`) ; `method` `null`
hors assujettissement ; `pricesIncludeVat` (`true` | `false` | `null`) : la convention de l'année, `null` hors assujettissement
(statut `NonAssujetti`, aucune année réglée à lire) *(validation P5, signalé par la validation P3 de 82-1b, qui la lit
`boolean | null`)* ; `consideration` (`"agreed" | "received" | null`, `VatConsideration::as_str` de 81-3,
`null` hors assujettissement) : informatif, l'assistant ne s'en sert pas (C-82-1a-4) ; `amountMode` `"net" | "gross" |
null` ; `codeSource` ∈ `entered`, `account`, `equivalence`, `null` ; `rate` `null` sans taux, sinon le taux **tel
qu'enregistré**, en chaîne d'au moins deux décimales et **sans arrondi** (`"8.10"`, `"8.101"` — la forme des `rates`
de `docs/api-external.md`, § des taux contrôlés à la date), jamais par `format_two_decimals`, qui arrondirait un taux
à trois décimales ; `vatSource` ∈ `invoiced`, `computed`, `null` ; `lines[]` reprend **la forme de la ligne
du `POST /journal-entries`** (`accountId`, `debit`, `credit`, `vat` omis sur une ligne sans TVA) plus `part`, que le
`POST` ignore — un client peut poster `lines` tel quel (test : la réponse, postée telle quelle avec une date, un
journal et un libellé, est enregistrée sans refus et sans avertissement quand la TVA est calculée). L'objet `vat` d'une
ligne rendue s'écrit par une **structure de réponse de la route** (`codeId`, `role` par `VatLineRole::as_str`,
`group`), jamais par le `Serialize` dérivé de `LineVat` (81-4a), qui rendrait `code_id` et `"Base"` *(validation P1)*.
`warnings` est **omis** quand il est vide (comme au `POST` de 81-4b). Montants par
`kesh_core::types::format_two_decimals` (garde `arrondi_centime_garde.rs`), jamais `{:.2}`.

**AC-4 — Refus.** Tous en `400`, rien n'est écrit, messages i18n (AC-6) — hors un compte inconnu ou d'une autre société, `404 NOT_FOUND` (AC-3 ; `DbError::NotFound`, `errors.rs:5513`, sans `details` : le message ne dit pas lequel des deux comptes, *validation P7*), et une clé d'API en lecture seule (`scope=read`), refusée en amont en `403 API_KEY_READ_ONLY` comme tout `POST` (`middleware/auth.rs:146` : une clé qui ne fait que lire ne peut pas se servir de l'assistant, bien qu'il n'écrive rien ; testé, et dit dans `docs/api-external.md`) *(validation P6)* :

| Code | Condition | `details` |
|---|---|---|
| `VALIDATION_ERROR` | `kind` absent ou hors liste, `date` absente ou mal formée, ou d'une année hors 1000-9999 (`dates_recues::borner`), `accountId` ou `counterpartyAccountId` absent, les deux comptes égaux, `amount` absent, non décimal, plus de quatre décimales (`MAX_DECIMAL_SCALE`, `routes/limits.rs:28`), ≤ 0 **une fois arrondi au centime** ou **supérieur à `MAX_LINE_TOTAL`** (10¹², `routes/limits.rs:23`), `invoicedVat` négatif, mal formé, à plus de quatre décimales ou supérieur à `MAX_LINE_TOTAL` *(validation P2 : sans borne, `montant × taux` sur un `Decimal` à 28 chiffres panique au dépassement — précédent `routes/journal_entries.rs:832-836`, « ne doivent pas faire paniquer le handler »)* | le champ nommé (patron des refus de forme existants) |
| `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` | l'un des deux comptes (`accountId`, `counterpartyAccountId`) est le compte que la colonne du réglage de facturation désigne pour le genre (qu'il soit `Designe` ou `MauvaisRole`, quel que soit le statut de la date ; jugé avant `proposer_lignes`, *validation P5*) *(validation P2 : refus à code propre, Q-82-1b-1 ; il valait `VALIDATION_ERROR`)* | `{ "field": "accountId" \| "counterpartyAccountId" }` |
| `VAT_CODE_NOT_FOUND` | `vatCodeId` inconnu ou d'une autre société (le code de 81-4b, rendu par la table de l'assistant, AC-3) | `{ "field": "vatCodeId" }` |
| `VAT_ASSISTANT_CODE_REQUIRED` | méthode effective, aucun code saisi ni proposé | — |
| `VAT_ASSISTANT_CODE_KIND_MISMATCH` | genre du code incompatible avec `kind` (AC-2, règle 0 dans tous les statuts, règle 3 en méthode effective) | `{ "expected": "purchase" \| "sale" }` |
| `VAT_ASSISTANT_NO_TAX_LINE` | `invoicedVat` non nul (après arrondi) alors qu'aucune ligne de TVA n'est possible | `{ "reason": "not_registered" \| "year_not_set" \| "method" \| "no_rate_category" }` |
| `VAT_ASSISTANT_RATE_MISSING` | TVA à calculer, aucun taux de la catégorie du code à la date | `{ "category": "…" }` |
| `VAT_ASSISTANT_VAT_NOT_BELOW_GROSS` | mode brut, TVA ≥ TTC | — |
| `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` | ligne de TVA à poser, compte de TVA non désigné ou de mauvais rôle | `{ "reason": "not_configured" \| "wrong_role" }` |
| refus de 81-4b (`VAT_CODE_INACTIVE`, `VAT_CODE_NOT_REGISTERED`, `VAT_CODE_NOT_VALID_FOR_METHOD`, `VAT_BASE_LINE_ON_VAT_ACCOUNT`…) | rendus par `controler_lignes` sur les lignes proposées ; **atteignables** par une proposition : rangs 2, 3, 4 et 7 (la base codée est la seule ligne codée, et la seule qu'un choix de l'utilisateur peut faire refuser ; 1, 5, 6, 9, 10 sont écartés par construction, et le **8** aussi *(validation P4)* : il juge un code de genre `sale` au **débit** d'un compte de charge, or un code `sale` sur un achat est déjà refusé par la règle 0 de l'AC-2, et sur une vente la base est au crédit) ; message **sans rang de ligne** (AC-3, C-82-1a-7) | ceux de 81-4b (`line`, `reason`) plus `part` |

Le refus `RefusAssistant` de `kesh-core` devient `AppError` dans la route par **une** fonction à table (patron
`fx_db_refusal` / `vat_line_db_refusal`), sans variante `DbError` (la route n'est pas un dépôt). Un compte archivé ou
non imputable n'est **pas** refusé ici (lecture : c'est le `POST` qui le refusera, comme la proposition de 81-4b, AC-3).
Tests e2e (`crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`, fichier neuf) : un test par code, isolation
entre deux sociétés (compte d'une autre société, principal puis contrepartie : `404 NOT_FOUND` ; code d'une autre société : `400 VAT_CODE_NOT_FOUND`, *validation P7*), Consultation `403`, clé d'API `read-write` admise, clé `read` refusée `403 API_KEY_READ_ONLY` ; pour
`date` : absente, mal formée (`"2026-13-01"`), années 999 et 10000 — chacune `400 VALIDATION_ERROR` en JSON, non `422` ;
un corps sans `accountId` : `400` nommant le champ ; un code saisi imposable sur une date non assujettie :
`VAT_CODE_NOT_REGISTERED` (règle 1) ; une société sans ligne de réglages de facturation : **aucune ligne n'est créée** (compte des lignes
de `company_invoice_settings` inchangé après l'appel), le refus est `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` `not_configured` sur un achat imposable, et une vente exonérée passe (compte de TVA non jugé) *(validation P5, C-82-1a-11)*.
*(Validation P2)* Tests ajoutés : `amount` à 10²⁷ et `invoicedVat` à 10²⁷ → `400 VALIDATION_ERROR` nommant le champ, **sans panique** (l'appel suivant répond) ; `amount` à `MAX_LINE_TOTAL` admis ; le compte de TVA désigné pris comme compte principal, puis comme contrepartie → `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` avec `details.field` ; un refus de 81-4b atteignable (code saisi inactif, rang 2 ; code imposable hors assujettissement, rang 3 ; code non valide pour la méthode, rang 4 ; compte principal de rôle `VatPayable` sur un achat, rang 7 (`VatRecoverable` est un rôle singleton, `entities/account.rs:157-168` : sur un achat, le seul compte de ce rôle est le compte désigné, qui rend `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`)) : code et `details` de 81-4b, `details.part`, et **message sans « Ligne n »** (les quatre locales). *(Validation P4 : le rang 8, « code de vente sur un compte de charge au débit en TDFN », avait été listé ; inconstructible depuis la règle 0 de la P3, il est retiré. Un test à la place : un code `sale` sur un achat en TDFN → `VAT_ASSISTANT_CODE_KIND_MISMATCH`, jamais `VAT_SALE_CODE_ON_EXPENSE_DEBIT`.)*

**AC-5 — Comportement par réglage (tests e2e).** Montage par les dépôts de 81-1a (jeu suisse) et de 81-3 (inscription,
année) : achat effective **HT** (`prices_include_vat` faux) TVA calculée ; achat effective **TTC** TVA facturée égale
au calcul (aucun avertissement) et à un écart de 5 centimes (avertissement, ligne de TVA au montant facturé) ; achat à
50 % déductible (trois lignes de débit, la non déductible sans `vat`) ; vente effective HT et TTC ; vente exonérée (code
sans catégorie, deux lignes) ; TDFN (deux lignes, base TVA comprise, aucune ligne de TVA) et un **achat** en TDFN (dans le jeu suisse, les codes d'achat ne sont valides qu'en méthode effective : aucun code proposé, deux lignes sans code ; un code d'achat saisi : `VAT_CODE_NOT_VALID_FOR_METHOD`, sans rang dans le message ; un code de vente saisi (`205`) sur un compte d'immobilisation : `VAT_ASSISTANT_CODE_KIND_MISMATCH` `expected: purchase`, règle 0 — de même hors assujettissement) ; non assujettie hors
inscription et année non réglée (`reason` distincts ; `method`, `consideration`, `amountMode` et `pricesIncludeVat` à `null`, *validation P5*) ; une date de 2023 (taux 7,7) et de 2024 (8,1) ; code proposé par
**équivalence** (année TDFN, défaut effectif du compte ; le jeu suisse ne porte aucune équivalence, le test en pose une par `vat_codes::replace_equivalences_in_tx`, `repositories/vat_codes.rs:276`) ; compte de TVA désigné de mauvais rôle ; une année en
**contre-prestations reçues** (mêmes lignes, rôles ordinaires, `consideration: "received"`, C-82-1a-4) ; *(validation P4)* un code à catégorie de taux dont aucun taux n'existe à la date : TVA facturée posée → lignes rendues et avertissement `VAT_RATE_MISSING_AT_DATE`, TVA à calculer → `VAT_ASSISTANT_RATE_MISSING` ; `invoicedVat: "0.00"` sur une vente exonérée, pour une société non assujettie et en année TDFN → proposition sans refus (C-82-1a-10) ; *(validation P5, corrigée P6)* `invoicedVat: "0.00"` sur une vente et sur un achat codés à 8,1 % en méthode effective → aucune ligne de TVA, **un seul** avertissement `VAT_AMOUNT_DEVIATION` (rendu par `controler_lignes`, groupe sans ligne `tax`, C-4b-v1-4 de 81-4b) sur la ligne `base` (`found` `"0.00"`, `expected` la TVA calculée, part déductible pour l'achat) — le test compte les avertissements : un, jamais deux —, et le même `"0.00"` sur un code à taux 0 → aucun avertissement. Chaque réponse
équilibrée, et postée telle quelle par `POST /api/v1/journal-entries` (sauf les refus) : enregistrée, contrôles de 81-4b
verts.

**AC-6 — Documentation, i18n, registres.**
- `docs/api-external.md` : la route dans le tableau des écritures (`:238`, colonne des écritures permises aux clés), un
  paragraphe « Assistant de TVA — `POST /journal-entries/vat-assistant` » à côté de « Saisir une écriture » (`:419`) :
  n'écrit rien (pas même la ligne de réglages de facturation par défaut, *validation P5*) mais reste refusée à une clé en lecture seule (`403 API_KEY_READ_ONLY`, *validation P6*), corps, réponse, `amountMode`
  selon la convention de l'année, TVA facturée prise telle quelle et avertie, scission, TDFN sans ligne de TVA, mode
  reçu (lignes en rôles ordinaires, limite C-82-1a-4), refus (tableau de l'AC-4, plus le `404 NOT_FOUND` d'un compte inconnu ou d'une autre société, *validation P7*), devises (montants abstraits, C-82-1-5) ;
  tableau des codes d'erreur complété des sept codes `VAT_ASSISTANT_*` du tableau de l'AC-4 (`VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` compris) ; « *depuis la release de l'Epic 82* ». La
  phrase « l'assistant d'achat [n'est] pas contrôlé côté serveur » (`docs/api-external.md:685`) est corrigée (les
  factures fournisseur restent non contrôlées, TVA-5.5).
- Catalogues `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : un **bloc propre** à la story, clés
  `error-vat-assistant-code-not-found`, `-code-required`, `-code-kind-mismatch-purchase`, `-code-kind-mismatch-sale`
  *(validation P2 : une seule clé ne pouvait dire quel genre est attendu)*, `-no-tax-line-not-registered`,
  `-no-tax-line-year-not-set`, `-no-tax-line-method`, `-no-tax-line-no-rate-category`, `-rate-missing` (`$category`),
  `-vat-not-below-gross`, `-tax-account-not-configured-purchase`, `-tax-account-not-configured-sale`, `-tax-account-wrong-role-purchase`, `-tax-account-wrong-role-sale` *(validation P3, Q-82-1b-2 de la sœur tranchée : le message nomme le compte d'impôt préalable à l'achat, le compte de TVA due à la vente ; le suffixe suit `kind`, comme `-code-kind-mismatch-*`)*, `-tax-account-as-line`, puis les
  cinq messages **sans rang de ligne** des refus de 81-4b atteignables (C-82-1a-7 ; le rang 8, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`, ne l'est pas, *validation P4*) : `-line-code-inactive`,
  `-line-not-registered`, `-line-year-not-set`, `-line-code-not-valid-for-method`, `-line-base-line-on-vat-account`
  — **vingt clés par catalogue** (15 + 5 ; la première rend `VAT_CODE_NOT_FOUND` sans
  ligne, AC-3, le message de 81-4b portant `$line`). Gardes : parité des quatre
  catalogues (`kesh-i18n/src/loader.rs`), G9 de `crates/kesh-api/tests/textes_coherents.rs` (repli Rust = valeur
  `fr-CH`), maillon 2 de `frontend/src/lib/shared/i18n-entrees-a-variables.test.ts` (mêmes variables dans les quatre
  locales) ; aucun site `i18nMsg` du frontend : `sitesTotal` ne bouge pas.
- Registres : `crates/kesh-api/tests/audit_route_registry.rs`, `LIB_ROUTES` (`:498`) gagne `("post",
  "journal_entries::vat_assistant", NoMatter("calcule une proposition de lignes sans persistance — aucune mutation"), SansEcritureAuJournal)`
  (patron `:705`) ; **les compteurs de ce registre et le manuel d'administration** *(validation P2 : la fiche disait
  que le manuel ne change pas ; il change)* : ajouter une route au registre fait bouger `assert_eq!(LIB_ROUTES.len(), …)`
  (`:1226`, et son texte de justification : « + 1 : l'assistant de TVA, 82-1a »), **le compte des routes `NoMatter`**
  (`assert_eq!(no_matter, 4, …)`, `:1330-1335`, quatre aujourd'hui, et son message qui les énumère : « + l'assistant de
  TVA, 82-1a » ; *validation P3 : la P2 l'avait omis, il rougissait le premier*), le total du registre élargi
  (`:1342`, commentaire compris), **et, dans `the_replay_partition_is_what_the_story_declares`, le compte des routes
  `SansEcritureAuJournal` (`assert_eq!(sans_ecriture, 144, …)`, `:1758`, et son message qui énumère les routes) et le total
  de la partition (`assert_eq!(tout.len(), 180)`, `:1808`, avec son commentaire de journal, « + 1 : l'assistant de TVA,
  82-1a »)** *(validation P4 : la route est classée `SansEcritureAuJournal`, donc ces deux compteurs-là bougent aussi, et la
  fiche ne les nommait pas ; `rejouees` (33), `exemptees` (3), `traced` (168) et `exempt` (4) ne bougent pas)*, et deux phrases du manuel d'administration que
  `le_manuel_dit_le_compte_du_registre` (`:1353-1389`) relit dans le `.tex` : « N des M routes à verbe mutant » et
  « N + E + R = M » (`docs/manual/fr/chapitres/administration/securite.tex:106`, aujourd'hui « 168 des 176 » et
  « 168 + 4 + 4 = 176 » ; la route est `NoMatter`, donc **R** et **M** gagnent un — « quatre autres routes qui n'écrivent
  rien » devient « cinq » dans la prose). **Se recompte depuis le registre à l'intégration**, ne se fusionne pas
  (les autres stories de l'Epic 82 et de l'Epic 81 ajoutent aussi des routes) ; seul le `.tex` est commité, jamais le
  PDF (CLAUDE.md, *fichiers communs*) ; `admin_pat_denied_e2e.rs` : route hors du bloc admin, rien à ajouter (T0 le constate) ;
  `dates_recues_garde.rs` : rien à ajouter — `date` est une chaîne bornée par `borner` dans le handler, hors du champ de
  la garde (AC-3), et tenue par les tests e2e de l'AC-4 ; inventaire des écrivains de `journal_entry_lines` de l'Epic 88 (`journal_frozen_inventory.rs`,
  s'il est fusionné) : **non** concerné (aucune écriture), le dire au Dev Agent Record.
- Serveur MCP : la route **n'est pas** exposée (le serveur MCP ne passe aucune écriture ; une proposition d'écriture
  n'y a pas d'usage). Manuel utilisateur : rien dans cette fille (82-1b documente l'écran). Manuel d'administration : **une phrase de
  compte du registre des routes** (ci-dessus), rien d'autre.

## Tasks / Subtasks

Tests d'abord, constatés rouges, puis le code.

- [x] **T0 — Relire au code les dépendances** : la fonction de choix du compte de TVA (AC-3, `compte_tva_designe`) déjà écrite par 82-5a ou non, **sous le nom et à l'emplacement arrêtés** (`crate::vat_tax_account::compte_tva_designe`, Q-82-1a-2 tranchée par C-82-0-5) — une seule fonction, jamais deux ; sinon cette story l'écrit ; `vat_from_gross` de même (AC-1) ; fusions de 81-4a et 81-4b dans la branche de l'epic constatées ; noms et
  signatures réels de `proposer_code`, `controler_lignes`, `scinder_tva`, `CodeLu`, `LigneACoder`, `RefusTva`,
  `AvertissementTva`, `vat_line_db_refusal`, **la règle du groupe sans ligne `tax`** de `controler_lignes` (AC-5 de 81-4b, C-4b-v1-4 : `VAT_AMOUNT_DEVIATION`, `found` `"0.00"`, sur la première ligne `base` ; absente → écart signalé à l'orchestrateur, jamais comblé dans la route, AC-3, *validation P7*), du handler de `GET /vat-codes/proposal` et de sa lecture (à factoriser,
  AC-3) ; `find_for_category_at_date` et `accounts::find_by_id_in_company` génériques (sinon : l'ajout est à cette story,
  `kesh-db` touché, Change Log) ; `status_at_on` ; `company_invoice_settings::find_by_company` déjà écrite par 82-5a ou non (C-82-1a-11 : sinon cette story l'écrit, générique sur l'exécuteur, sans création ni verrou, avec son test « ligne absente : `None`, aucune ligne créée ») ;
  registres (`audit_route_registry.rs` — ses compteurs et la phrase du manuel d'administration qui les redit, AC-6 —, `admin_pat_denied_e2e.rs`, `dates_recues_garde.rs`) ; **la construction de `CodeLu` depuis un `VatCode`** et la conversion des `role` et `account_type` d'un `Account` de `kesh-db` vers les types de `kesh-core` de `LigneACoder` (81-4b, AC-2 : « construit par le dépôt », *visibilité non dite*) : publiques depuis `kesh-api`, sinon un petit assistant de la route (`as_str` puis `parse`, `AppError::Internal` si la copie de `kesh-core` ne connaît pas la valeur), le dire au Change Log. Écarts au Change Log, lignes
  lues citées.
- [x] **T1 — `vat_from_gross`** (AC-1) : tests rouges, puis la fonction.
- [x] **T2 — `proposer_lignes`** (AC-2) : tests unitaires et de propriété rouges, puis le module.
- [x] **T3 — La route** (AC-3, AC-4, AC-5) : tests e2e rouges, puis le handler, la factorisation de la proposition, la
  table des refus, le montage dans `lib.rs`, les registres.
- [x] **T4 — Documentation et i18n** (AC-6) : `docs/api-external.md`, vingt clés dans les quatre catalogues, compteurs du registre d'audit et phrase de `securite.tex` (recomptés depuis le registre, jamais incrémentés de confiance).
- [x] **T5 — Gates** (consignes de la story) : `cargo fmt --check`, `clippy -D warnings` workspace ; nextest **complète**
  si T0 a touché `kesh-db`, sinon nextest des binaires touchés (`kesh-core`, `kesh-api`, i18n) ; gate frontend
  (non-régression, aucun fichier touché) ; E2E partiel `vat-purchase-assistant.spec.ts` et
  `journal-entries.spec.ts` au dernier commit de code. Ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code

- Montage : `/api/v1/journal-entries` `POST` et `/journal-entries/conversions` dans `comptable_routes`
  (`crates/kesh-api/src/lib.rs:697-707`) ; un `POST` d'aperçu qui n'écrit rien :
  `/fiscal-years/{id}/fx-revaluation/preview` (`lib.rs:1009-1011`), inscrit `NoMatter` au registre d'audit
  (`audit_route_registry.rs:705`) — patron de cette route.
- Arrondi : `line_vat_amount` (`crates/kesh-core/src/accounting/vat.rs:40-44`, `Money::round_to_centimes`, demi loin de
  zéro) ; l'écran l'imite en `vat-purchase.ts:40-45` (half-up sur des montants positifs ≡) — c'est ce calcul frontal que
  82-1b retire.
- Statut : `StatutTva` (`kesh-core/src/accounting/vat_settings.rs:456`), `statut_a_la_date` (`:469`),
  `ReglageAnnee.prices_include_vat` (`:264`) ; jusqu'ici, `prices_include_vat` « est enregistré mais ne gouverne encore
  aucun » calcul (fiche 81-3, ligne 55) : **cette story est la première à le lire** ; le manuel de 81-3 le décrit
  comme « prix saisis TVA comprise ».
- Dates reçues : `borner` (`dates_recues.rs:55`), employé ici sur une date analysée à la main ; `dates_recues::date` (`:43`) ne convient pas à un corps `Json` (`422` en texte, AC-3).
- Réglages de facturation : `CompanyInvoiceSettings` (`entities/company_invoice_settings.rs:20-32`),
  lus par `find_by_company` (neuve, C-82-1a-11 ; patron des lectures pures `round_to_5_centimes`, `repositories/company_invoice_settings.rs:781`) — et non `get_or_create_default` (`:216`, qui insère et valide sa propre transaction, lu par `GET /company/invoice-settings`, `routes/company_invoice_settings.rs:326`) ni `get_or_create_default_in_tx` (`:250`, `FOR UPDATE`).
- Décimales : `MAX_DECIMAL_SCALE` = 4 (`routes/limits.rs:28`) ; borne des montants : `MAX_LINE_TOTAL` (`routes/limits.rs:23`, 10¹²), qui évite le dépassement de `Decimal` (panique) dans `montant × taux` et dans les sommes.
- Anti-doublon du `POST` : « postée telle quelle » se heurte au `409 JOURNAL_ENTRY_PROBABLE_DUPLICATE` quand deux cas d'un même test passent la même écriture (même date, journal, libellé, lignes ; `docs/api-external.md:421`) : un libellé distinct par cas.

### Pièges

- **Ne pas recalculer la TVA facturée** (#396 c, conception § 1.3, risque 9) : posée, elle est prise telle quelle ;
  l'écart s'avertit par `controler_lignes`, jamais ne se corrige.
- **Le genre du compte n'est pas contrôlé ici** au-delà de 81-4b (rangs 7 : base sur un compte de TVA ; le rang 8, code de
  vente au débit d'une charge, est inatteignable depuis la règle 0, qui refuse le code `sale` sur un achat) : ne pas
  dupliquer ses contrôles dans `proposer_lignes`, ni tester le rang 8 par la route.
- **Une seule source de l'ordre de proposition** : `proposer_code` (81-4b) ; la route n'en écrit pas une seconde.
- **Le jour** : la date du corps, jamais `state.horloge` (`date_du_jour_garde.rs`).
- **Compte de TVA par le rôle**, jamais par le numéro (1170/1171 et 2200/2201 : l'impôt anticipé n'est pas la TVA,
  Story 18-1 ; 81-4b, Pièges).
- **Bornes** : `amount` et `invoicedVat` sont plafonnés à `MAX_LINE_TOTAL` avant tout calcul (C-82-1a-5) ; `proposer_lignes` et `vat_from_gross` ne vérifient pas le dépassement.
- **Propagation** : après tout correctif de revue, greper le symptôme (`VAT_ASSISTANT_`, `vat_assistant`,
  `vat-assistant`, `amountMode`) sur code, fiche, `docs/api-external.md` et les quatre catalogues.

### Project Structure Notes

Neufs : `crates/kesh-core/src/accounting/vat_assistant.rs`, `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`, et `crates/kesh-api/src/vat_tax_account.rs` (`compte_tva_designe`, AC-3) si 82-5a ne l'a pas déjà écrit — T0 le constate.
Modifiés : `kesh-db/src/repositories/company_invoice_settings.rs` (`find_by_company` et son test, si 82-5a ne l'a pas déjà écrite, C-82-1a-11), `kesh-core/src/accounting/{vat.rs,mod.rs}`, `kesh-api/src/routes/journal_entries.rs` (handler, et
factorisation de la proposition avec `routes/vat_codes.rs`), `kesh-api/src/lib.rs`, `kesh-api/src/errors.rs` (table des
refus), `kesh-api/tests/audit_route_registry.rs`, les quatre `messages.ftl`, `docs/api-external.md`, `docs/manual/fr/chapitres/administration/securite.tex` (la phrase du compte des routes). Aucune migration,
aucun fichier du frontend, aucun PDF (régénérés à la release).

### References

- Conception (hors dépôt) § 0 (principes 4, 6), § 1.3, § 1.4, § 3.1, § 9.2 (TVA-2), § 11 (risque 9), § 12 (TVA-2.1).
- Fiches : mère `82-1-assistant-tva-serveur.md` ; `81-4b-ligne-codee-controles.md` (AC-2 à AC-5) ;
  `81-4a-ligne-codee-schema.md` ; `81-3-reglages-tva-par-annee.md` (AC-9).
- `CLAUDE.md` : *Review Iteration Rule*, *Règle de splitting préventif*, *Migration breaking policy* (aucune migration),
  *Recompter ses propres comptes rendus*.

### Multi-société, RBAC, audit

Tout se lit par `company_id` de la session ou de la clé (comptes, code, taux, réglages) ; compte ou code d'une autre
société : `404` / `400 VAT_CODE_NOT_FOUND`. Administrateur et Comptable (Consultation `403`) ; clé d'API `read-write` admise, clé `read` refusée en amont `403 API_KEY_READ_ONLY` (AC-4, *validation P7*). Aucun audit (rien
n'est écrit ; l'écriture enregistrée ensuite est auditée par le `POST`).

## Notes de version

- **API** : `POST /api/v1/journal-entries/vat-assistant` propose, sans rien enregistrer, les lignes codées d'un achat ou
  d'une vente (base, TVA facturée ou calculée, part non déductible, contrepartie) selon le réglage TVA de la date ;
  `lines` se poste telle quelle par `POST /api/v1/journal-entries`. Ajout, sans rupture.

## Choix autonomes et questions produit

Ceux de la mère (C-82-1-1 à C-82-1-7, Q-82-1-1 à Q-82-1-3). Propres à cette fille :

- **C-82-1a-1 — La proposition sans code saisi se factorise avec `GET /vat-codes/proposal`.** *Retenu* : une fonction
  de route partagée (lecture compte, défaut, équivalences, statut ; appel `proposer_code`). *Alternative* : appeler la
  route de lecture depuis l'écran puis passer `vatCodeId` (deux allers-retours, et un client d'API devrait le savoir).
  *Réversible* : oui.
- **C-82-1a-2 — `part` dans les lignes rendues.** *Retenu* : un champ informatif (`base`, `tax`, `nonDeductible`,
  `counterparty`) que le `POST` ignore ; l'écran en tire la conversion en devise (la ligne `tax` reste en CHF) et le
  libellé. *Alternative* : le déduire de `vat.role` et de l'ordre (fragile pour la part non déductible, sans `vat`).
  *Réversible* : oui.
- **C-82-1a-3 — Montants arrondis au centime à l'entrée.** *Retenu* : `amount` et `invoicedVat` admis à quatre
  décimales (comme les lignes) et arrondis au centime avant le calcul (comportement de l'assistant d'aujourd'hui,
  `vat-purchase.ts:48-50`, `:86`) ; refus si `amount` s'arrondit à 0. *Alternative* : refuser plus de deux décimales
  (contrat plus strict que le formulaire). *Réversible* : oui.
- **C-82-1a-4 — Mode « contre-prestations reçues » : rôles ordinaires, le mode est rendu sans être appliqué**
  *(validation P1)*. *Contexte* : en mode reçu, la TVA naît au paiement (conception § 1.5, art. 39 al. 2 LTVA) ; les
  rôles différés (`base_deferred`, `tax_deferred`) sont refusés par l'API jusqu'à TVA-7 (81-4a, `VatLineRequest.role`),
  et la conception ne les prévoit que pour les **documents** ; une écriture de caisse ou de banque, datée du paiement,
  reste en rôles ordinaires (§ 1.5, dernier point). *Retenu* : l'assistant rend les **mêmes lignes** dans les deux
  modes, en rôles `base` et `tax`, et rend `consideration` pour que le client le sache ; `docs/api-external.md` écrit
  la limite : en mode reçu, une saisie manuelle contre un compte de débiteur ou de créancier compte la TVA à la date
  de l'écriture et non à celle du paiement — saisir l'achat ou la vente à la date du paiement, contre la trésorerie.
  *Alternatives* : refuser l'assistant en mode reçu (prive les écritures de caisse et de banque, qui sont justes) ;
  rendre des rôles différés (refusés au `POST` d'ici TVA-7). *Réversible* : oui (TVA-7 peut brancher les rôles
  différés sur `consideration`).
- **C-82-1a-5 — Les montants d'entrée sont bornés par `MAX_LINE_TOTAL`** *(validation P2)*. *Contexte* : `amount` et
  `invoicedVat` sont des `Decimal` lus d'une chaîne du client ; `montant × taux` et `base + TVA` paniquent au dépassement
  de `rust_decimal` (le précédent `routes/journal_entries.rs:832-836` a été ajouté à une revue pour cette raison).
  *Retenu* : refus `400 VALIDATION_ERROR` nommant le champ au-delà de `MAX_LINE_TOTAL` (10¹², `routes/limits.rs:23`,
  la borne d'un total de ligne de facture) ; `vat_from_gross` dit en doc-comment que son appelant borne l'entrée.
  *Alternative* : sommes `checked_*` dans `proposer_lignes` (code défensif partout pour un cas que la route écarte
  d'une ligne). *Réversible* : oui.
- **C-82-1a-6 — Le compte de TVA n'est jugé que si une ligne de TVA est à poser** *(validation P2)*. Précise C-82-1-4 de
  la mère (« la route refuse s'il n'est pas désigné ou si son rôle… ») : une société en TDFN, ou une vente exonérée, n'a
  pas à désigner de compte de TVA (AC-2, règle 3). *Réversible* : oui. La mère (C-82-1-4) a été alignée à la validation P3.
- **C-82-1a-7 — Les refus de 81-4b sortent sans rang de ligne, et le compte de TVA pris pour une ligne a un code propre**
  *(validation P2, qui tranche Q-82-1b-1 de la sœur 82-1b)*. *Contexte* : le message d'un refus de 81-4b nomme « Ligne n »,
  rang d'une ligne proposée que l'utilisateur ne voit jamais ; et le refus « compte de TVA choisi comme charge ou
  contrepartie » n'avait que `VALIDATION_ERROR`. *Retenu* : code et `details` de 81-4b conservés (un intégrateur les
  lit), plus `details.part` ; message par cinq clés `error-vat-assistant-line-*` sans `$line` pour les quatre rangs
  qu'une proposition peut produire (2, 3 avec ses deux motifs, 4, 7 ; le 8 est écarté par la règle 0, C-82-1a-8, *validation P4*) ; `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` avec
  `details.field`. *Alternatives* : laisser le message de 81-4b tel quel (illisible à l'écran) ; faire rendre les lignes
  proposées avec le refus (réponse d'erreur à deux formes) ; une clé unique générique (perd le motif). *Réversible* : oui.
  Conséquence pour 82-1b : son AC-6 dit que ce refus est un `VALIDATION_ERROR` (à mettre à jour par l'orchestrateur).
- **C-82-1a-8 — Le genre du code se juge dans tous les statuts** *(validation P3)*. *Contexte* : la règle 3 seule
  refusait un code de vente sur un achat ; en TDFN, au taux forfaitaire ou hors assujettissement, rien ne le refusait
  hors du rang 8 de 81-4b (compte de type `Expense` seulement), si bien qu'un achat d'immobilisation codé `205` ou `220`
  aurait porté son prix au chiffre d'affaires du décompte. *Retenu* : règle 0 de l'AC-2 — `sale` sur un achat ou
  `purchase` sur une vente → `VAT_ASSISTANT_CODE_KIND_MISMATCH` partout ; les autres genres restent à la règle 3 et aux
  contrôles de 81-4b. *Alternatives* : la règle 3 stricte partout (refuserait le code `outside` que `proposer_code`
  propose hors assujettissement) ; ne rien juger (erreur muette au décompte). *Réversible* : oui.
- **C-82-1a-9 — Le compte de TVA se choisit par une fonction partagée avec 82-5a** *(validation P3, application de
  C-82-0-5)* : `compte_tva_designe` (AC-3), écrite par la première des deux stories arrivée. *Alternatives* : chacune
  sa lecture (deux règles divergentes, Q-82-5-22) ; une lecture dans `kesh-db` (ferait toucher `kesh-db` à cette
  story, pour une règle de route). *Réversible* : oui. La fiche 82-5a la nommait autrement (constat de la validation P4,
  Q-82-1a-2) ; tranché par l'orchestrateur au profit de ce nom (C-82-0-5), 82-5a alignée.
- **Q-82-1a-1** — En mode reçu, l'assistant doit-il **avertir** quand la contrepartie est un compte de débiteur ou de
  créancier ? *Proposition suivie* : non dans cette story ; la limite est écrite à `docs/api-external.md` ; à reprendre
  en TVA-7. *(Validation P2 : la raison donnée à la P1, « aucun rôle ne désigne la trésorerie », ne tenait pas — les
  rôles `Receivable` et `Payable` existent, `chart_of_accounts/mod.rs:53`, `:57`, et la route lit déjà le rôle de la
  contrepartie ; l'avertissement est donc réalisable, mais il ne verrait pas un compte de tiers sans rôle, d'où un
  faux sentiment de couverture : à décider avec la conception de TVA-7.)*

- **C-82-1a-10 — Une TVA facturée à 0.00 vaut absente quand aucune ligne de TVA n'est possible** *(validation P4)*.
  *Contexte* : les règles 1, 2 et 3 (code sans catégorie) refusaient `NoTaxLine` dès que `invoicedVat` était posée ;
  or une pièce exonérée ou d'un fournisseur non assujetti porte souvent « TVA 0.00 », et la sœur 82-1b admet `0.00` dans le
  champ (AC-2). *Retenu* : `invoicedVat` **posée et non nulle après arrondi** → refus ; `0.00` se lit comme absente
  (`vatSource` `null`, aucun avertissement). En règle 3 avec catégorie, `0.00` posée reste une TVA facturée de zéro (aucune
  ligne de TVA) ; *(validation P5)* l'avertissement `VAT_AMOUNT_DEVIATION` sur la ligne `base`
  quand la TVA attendue est non nulle vient de `controler_lignes` (AC-5 de 81-4b, groupe sans ligne `tax`, C-4b-v1-4) ;
  *(validation P6 : la P5 l'avait fait poser par la route, sur la prémisse fausse que 81-4b ne juge que les lignes `tax` — il aurait été rendu deux fois ; la route n'ajoute rien)*. *Alternatives* : refuser le
  zéro (gêne la saisie d'une pièce exonérée) ; ignorer toute TVA posée hors méthode effective (masquerait une TVA
  réelle saisie par erreur). *Réversible* : oui.
- **C-82-1a-11 — Les réglages de facturation se lisent sans création ni verrou, par la lecture partagée avec 82-5a**
  *(validation P5, demande de l'orchestrateur)*. *Contexte* : la P1 avait retenu `get_or_create_default`, qui insère la
  ligne par défaut et valide sa propre transaction — une écriture dans une route de proposition qui « n'écrit rien », et
  une lecture hors de la transaction où se lisent les comptes ; 82-5a (C-82-5-25 de sa fiche) introduit
  `company_invoice_settings::find_by_company<'e, E>(executor, company_id) -> Result<Option<CompanyInvoiceSettings>,
  DbError>` (patron de `group_settlement_max_difference`, `repositories/company_invoice_settings.rs:67`). *Retenu* : la
  même lecture, dans la transaction de lecture ; ligne absente → `NonDesigne`, rien n'est créé ; écrite par la première
  des deux stories arrivée (comme `compte_tva_designe`). Conséquence : `kesh-db` est touché, **quatre modules** (sous la
  borne) ; la justification `NoMatter` du registre n'a plus d'exception. *Alternatives* : garder `get_or_create_default`
  (une écriture dans une proposition, que l'API devrait documenter) ; lire la colonne par une requête propre à la route
  (seconde lecture, contraire au DRY). *Réversible* : oui.
- **Q-82-1a-2** *(validation P4 ; **tranchée** par l'orchestrateur, C-82-0-5 : la fonction de 82-1a, `compte_tva_designe`,
  `CompteTvaDesigne`, `kesh-api` ; 82-5a s'aligne à sa validation P3 — constat de la validation P5)* — **Un seul nom, un seul emplacement pour le choix du compte de TVA désigné.** La
  décision C-82-0-5 veut une fonction partagée ; or 82-1a (AC-3) la place dans `kesh-api` (`vat_tax_account::compte_tva_designe`,
  qui rend le compte lu, `CompteTvaDesigne`) et 82-5a (AC, § *BaseEtTva*) dans `kesh-db`
  (`company_invoice_settings::vat_tax_account_in_tx(…, GenreTva)`, qui rendait `CompteTva` avec l'id — *état de 82-5a à la P4, périmé : 82-5a emploie désormais `compte_tva_designe` et `CompteTvaDesigne` de 82-1a et la lecture partagée `find_by_company`, validation P6*). Deux stories
  développées chacune sur sa fiche écriraient deux fonctions. *Proposition suivie* : celle de 82-1a (aucune lecture neuve dans
  `kesh-db`, le compte lu sert à `LigneACoder` comme au refus `CONFIGURATION_REQUIRED` de 82-5a) ; **l'orchestrateur aligne
  82-5a** (fichier que cette passe ne modifie pas). Si l'on préfère `kesh-db`, 82-1a passe à quatre modules (sous la borne) et
  l'AC-3 se réécrit autour de la signature de 82-5a. *(Validation P7 : « aucune lecture neuve dans `kesh-db` » et « passe à
  quatre modules » datent de la P4 ; depuis la P5, la lecture `find_by_company` est neuve dans `kesh-db` et 82-1a compte
  déjà quatre modules, C-82-1a-11 — la fonction de choix, elle, reste dans `kesh-api`.)*

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (passe de développement, mode non interactif).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e821a/` : `t1t2-rouge.log` (tests de T1 et T2 rouges),
`cible1.log` (nextest ciblée), `final.log` (nextest complète au commit `b40c7f4c6`, une garde rouge), `final2.log`
(nextest complète au dernier commit de code `8e9ec5d6c`), `final/front-*.log` (gate frontend), `e2e-final/e2e.log`
(E2E partiel).

### Completion Notes List

**Étape 0 — lignes lues** (branche à `9907a58d8`) :

- Fusions de 81-4a et 81-4b constatées : `2fe3d25ce Merge epic/tva-1-codes dans epic/82-saisie-recodage (81-1a, 1b, 2a,
  3, 4a, 4b, 5b)`.
- `compte_tva_designe` **absente** (`ls crates/kesh-api/src/vat_tax_account.rs` : aucun fichier ; 82-5a non développée) →
  écrite ici, sous le nom et à l'emplacement arrêtés (C-82-0-5). `vat_from_gross` absente (`grep -rn vat_from_gross
  crates` : rien) → écrite ici. `company_invoice_settings::find_by_company` absente → écrite ici (`kesh-db` touché,
  C-82-1a-11), avec son test « ligne absente : `None`, aucune ligne créée ».
- Signatures réelles relues : `kesh_core::accounting::vat_lines` — `pub fn proposer_code(entree: EntreeProposition<'_>)
  -> Proposition` (`vat_lines.rs:212`), `pub fn controler_lignes(lignes: &[LigneACoder], statut: &StatutTva, codes:
  &HashMap<i64, CodeLu>, codes_avant: &HashSet<i64>, taux: &HashMap<String, Option<Decimal>>) -> Result<Vec<AvertissementTva>,
  RefusTva>` (`:591`), `pub fn scinder_tva(montant: Decimal, deductible_pct: Decimal) -> (Decimal, Decimal)` (`:649`) ;
  `pub(crate) fn vat_line_db_refusal(e: &DbError) -> Option<(StatusCode, &'static str, String, serde_json::Value)>`
  (`errors.rs`).
- **Règle du groupe sans ligne `tax`** présente : `if impots.is_empty() {` (`vat_lines.rs:530`, « Groupe imposable sans
  ligne de TVA, en effective : la TVA oubliée ») → la route n'ajoute aucun avertissement ; testé (un seul
  `VAT_AMOUNT_DEVIATION`, sur la ligne `base`).
- Lecture de `GET /vat-codes/proposal` : **déjà factorisée par 81-4b** dans `kesh-db` — `pub async fn proposer_code(tx,
  company_id, account_id, date) -> Result<Option<(Proposition, StatutTva)>, DbError>` (`repositories/vat_lines.rs:131`),
  appelée par la route de proposition (`routes/vat_codes.rs:487`). L'assistant l'appelle telle quelle : aucune seconde
  copie, rien à extraire (écart à la lettre de l'AC-3, « extraite en une fonction de la route », sans effet).
- `find_for_category_at_date<'e, E>` générique (`repositories/vat_rates.rs:230`) ; `find_by_id_in_company<'e, E>`
  générique (`repositories/accounts.rs:503`) ; `status_at_on(conn: &mut MySqlConnection, …)` (`repositories/vat_settings.rs:82`).
- `CodeLu` depuis un `VatCode` : `pub fn code_lu(c: &VatCode) -> Result<CodeLu, DbError>` (`repositories/vat_lines.rs:43`),
  publique, employée. La conversion du rôle et du type d'un `Account` vers `kesh-core` n'est pas publique (elle vit dans
  `vat_lines::controler_lignes`, sur des chaînes) → petite aide de la route `role_et_type` (`as_str` puis `parse`,
  `AppError::Internal` sur une valeur inconnue).
- Registres : `audit_route_registry.rs` (compteurs recomptés par le test, voir plus bas) ; `admin_pat_denied_e2e.rs` :
  la route est montée dans `comptable_routes`, hors du bloc d'administration — rien à ajouter ; `dates_recues_garde.rs` :
  `date` est une chaîne bornée par `borner` dans le handler, hors de la garde — rien à ajouter, tenu par les tests e2e ;
  `journal_frozen_inventory.rs` (Epic 88, fusionné) : non concerné, la route n'écrit aucune ligne (vert à la nextest
  complète).

**Ce qui est livré** : `vat_from_gross` (AC-1) ; le module pur `vat_assistant` (AC-2 : règles 0 à 3, refus,
`MotifSansTva`, `MotifCompteTva`) ; `find_by_company` (kesh-db) ; `vat_tax_account::compte_tva_designe` et
`colonne_du_role` (kesh-api) ; la route `POST /api/v1/journal-entries/vat-assistant` (AC-3) et sa table de refus
`vat_assistant_refusal` (variante `AppError::VatAssistantRefused(VatAssistantRefusal)`, AC-4) ; vingt clés par catalogue
(AC-6) ; registre d'audit, inventaire des handlers de `services_motif.rs` et phrase de `securite.tex` recomptés ;
`docs/api-external.md`.

**Compteurs recomptés depuis la source** (le test les a fait rougir, puis ils ont été posés sur ce qu'il mesurait) :
`LIB_ROUTES.len()` 178 → 179 ; `no_matter` 4 → 5 ; total élargi 182 → 183 ; `sans_ecriture` 146 → 147 ; `tout.len()`
182 → 183 ; `traced` (170), `exempt` (4), `rejouees`, `exemptees` inchangés ; `securite.tex` « 170 des 179 » et
« 170 + 4 + 5 = 179 » (« cinq autres routes »). *Écart à la fiche* : la fiche annonçait 176/180/144/168 — la branche porte
depuis l'Epic 88 (deux routes de gel) ; ce sont les valeurs mesurées qui sont posées. `sitesTotal` ne bouge pas (aucun
fichier du frontend).

**Gates réellement exécutés** :

- `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` verts au commit de la route
  et au dernier commit de code `8e9ec5d6c`.
- T1/T2 rouges constatés : `cargo test -p kesh-core --lib -- vat_assistant vat::tests` → 27 échecs (`todo!`), 24 verts ;
  puis 51 verts + le doctest de `vat_from_gross`.
- nextest ciblée (`cible1`) : 179/179 (assistant e2e, registre d'audit, `textes_coherents`, dépôt des réglages de
  facturation, `vat_tax_account`, `kesh-i18n`).
- nextest **complète** au commit `b40c7f4c6` (`final`) : 7836 exécutés, 7835 verts, **1 rouge** —
  `services_motif::ac12_iii_inventaire_des_sites_non_resolus` (l'inventaire des handlers de `journal_entries.rs`, qui ne
  connaissait pas `vat_assistant`) → corrigé au commit `8e9ec5d6c` (10 / 11 fonctions, `vat_assistant` parmi les handlers
  sur `state.pool`).
- nextest **complète** au dernier commit de code `8e9ec5d6c` (`final2`, base remise à zéro, serveur dev2) : **7836
  exécutés, 7836 verts, 20 ignorés** (7 lents).
- Gate frontend (`front.sh`, au commit `b40c7f4c6` ; le dernier commit de code ne touche qu'un test Rust, le frontend est
  identique) : `check` 0 erreur (30 avertissements préexistants), `lint-i18n-ownership` vert, `test:unit` **7235 / 7235**
  (414 fichiers), `build` vert.
- E2E partiel au dernier commit de code (`e2e.sh`, port 3821) : `vat-purchase-assistant.spec.ts` et
  `journal-entries.spec.ts` — **29 passés, 6 ignorés, 0 échec**.

**Tests neufs** (de `9907a58d8` à `8e9ec5d6c`) : 51 — `vat_assistant_tests.rs` 24, `vat.rs` 3 (24 → 27, plus un doctest),
`journal_entries_vat_assistant_e2e.rs` 21 (20 `#[sqlx::test]` et un `#[test]` sur les catalogues),
`vat_tax_account.rs` 2, `company_invoice_settings_repository.rs` 1 (48 → 49).

**Écarts à la fiche** :

- *Tests d'abord* : tenu pour `kesh-core` (rouges constatés) ; pour la route, le handler a été écrit **avant** le fichier
  e2e, et le fichier e2e n'a jamais été vu rouge (il est passé à son premier passage) — le test de la lecture
  `find_by_company` a aussi été écrit après elle.
- `CompteTvaDesigne::Designe(Box<Account>)` et non `Designe(Account)` : `clippy::large_enum_variant` (208 octets contre
  zéro) ; 82-5a lit le compte par déréférence, sans autre changement.
- La lecture de proposition n'est pas « extraite » : elle l'était déjà dans `kesh-db` (étape 0).
- Aucune capture d'écran : la story n'ajoute ni ne modifie de contrôle visible (le frontend n'est pas touché ; 82-1b).
- C-82-0-8 : la garde `AUTRES_CODES_VAT` de 81-5a n'est pas sur la branche (`grep -rn AUTRES_CODES_VAT` : rien) ; les sept
  codes `VAT_ASSISTANT_*` ajoutés au tableau de la § 10 de `docs/api-external.md` seront à y classer **à la fusion de
  81-5a**.

**Choix (sans effet sur le comportement décrit par la fiche)** :

- C-82-1a-dev-1 — Ordre des lectures de la route : réglages de facturation, deux comptes (`404`), compte de TVA du genre et
  refus `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` (avant le statut et le code), statut, code (saisi ou proposé), taux. Un code
  saisi d'une autre société et un compte de TVA pris pour une ligne : c'est le second qui l'emporte. Réversible.
- C-82-1a-dev-2 — Ordre des lignes : à l'achat, principale d'abord (base, TVA, non déductible, contrepartie) ; à la vente,
  contrepartie d'abord (contrepartie, base, TVA) — y compris pour les deux lignes sans TVA (règles 1, 2, 3 sans
  catégorie), pour qu'une vente se lise toujours de la même façon. Réversible.
- C-82-1a-dev-3 — `vatSource` : `invoiced` pour une TVA facturée de `0.00` en méthode effective avec catégorie (« une TVA
  facturée de zéro », C-82-1a-10) ; `null` là où `0.00` vaut absente. Réversible.
- C-82-1a-dev-4 — Les deux comptes égaux : refus `VALIDATION_ERROR` nommant `counterpartyAccountId`. Réversible.
- C-82-1a-dev-5 — `colonne_du_role` publique dans `vat_tax_account` (la colonne brute du réglage, qui sert au refus
  `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` quel que soit le rôle du compte désigné) : une seule table colonne ↔ rôle, partagée
  par la route et par `compte_tva_designe`. Réversible.
- C-82-1a-dev-6 — Une ligne refusée par 81-4b sans `part` connue (rang hors des lignes rendues, inatteignable) prend
  `part` `base`. Réversible.

**Questions produit** : aucune nouvelle (Q-82-1a-1 inchangée).

### File List

Neufs :

- `crates/kesh-core/src/accounting/vat_assistant.rs`
- `crates/kesh-core/src/accounting/vat_assistant_tests.rs`
- `crates/kesh-api/src/vat_tax_account.rs`
- `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`

Modifiés :

- `crates/kesh-core/src/accounting/vat.rs`, `crates/kesh-core/src/accounting/mod.rs`
- `crates/kesh-db/src/repositories/company_invoice_settings.rs`, `crates/kesh-db/tests/company_invoice_settings_repository.rs`
- `crates/kesh-api/src/lib.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-api/src/routes/journal_entries.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`, `crates/kesh-api/tests/services_motif.rs`
- revue de code P1 : `crates/kesh-db/src/repositories/vat_lines.rs` (`role_et_type`),
  `crates/kesh-api/tests/textes_coherents.rs` (G9)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/api-external.md`, `docs/manual/fr/chapitres/administration/securite.tex`
- `_bmad-output/implementation-artifacts/82-1a-assistant-tva-route.md`, `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif), fille de 82-1 (découpée à sa création, C-82-1-8).
  Trois modules (quatre si T0 constate une lecture manquante dans `kesh-db`). Dépend de 81-4a et 81-4b, non fusionnées
  au 2026-12-05 : T0 relit leurs noms réels. Choix C-82-1a-1 à C-82-1a-3.
- 2026-12-05 — **Validation P1** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW** ; tous de la rédaction d'origine (aucune passe précédente, donc aucun
  recyclage). MEDIUM remédiés : (M1) réglages de facturation lus par `get_or_create_default_in_tx` dans la transaction
  de lecture — `INSERT` et `FOR UPDATE` sur une proposition, « T0 tranche `commit` si inséré » invérifiable (la fonction
  ne le dit pas) → lecture par `get_or_create_default` sur le pool, avant la transaction, comme
  `GET /company/invoice-settings` (`routes/company_invoice_settings.rs:326`) ; (M2) contrat du corps contradictoire —
  `deserialize_with = dates_recues::date` et champs requis sur un corps `Json` rendent `422` en texte, l'AC-4 promettait
  `400 VALIDATION_ERROR` → champs tous facultatifs, `date` en chaîne analysée puis `borner`, tests ajoutés ; (M3)
  `compte_tva: Option<i64>` ne pouvait rendre `wrong_role`, et `controler_lignes` exige `role` et `account_type` de
  chaque compte, compte de TVA compris, que la route ne lisait pas → `CompteTva::{Designe, NonDesigne, MauvaisRole}`,
  compte de TVA lu dans la transaction, compte non jugé sans ligne de TVA ; (M4) mode « contre-prestations reçues »
  absent (axe imposé) → C-82-1a-4, Q-82-1a-1, champ `consideration`, test AC-5, limite à `docs/api-external.md`. LOW
  remédiés : code saisi hors assujettissement non retiré en silence (règle 1, rang 3 de 81-4b) ; `rate` sans arrondi ;
  objet `vat` par une structure de réponse (le `Serialize` dérivé de `LineVat` rend `code_id` et `"Base"`) ;
  `VAT_CODE_NOT_FOUND` sans ligne (`details.field`, clé `error-vat-assistant-code-not-found` : onze clés) ; journal du
  test « posté tel quel » ; `VAT_CODE_NOT_REGISTERED` nommé au tableau. Modules : toujours trois (aucune lecture neuve
  dans `kesh-db`). Valeurs grepées après patch dans toute la fiche (`get_or_create_default`, `Option<i64>`,
  `dix clés`, `deserialize_with`, `tranche`). Statut : reste `drafted` (MEDIUM trouvés : une passe P2 suit).
- 2026-12-05 — **Validation P2** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW**. Les remédiations de la P1 relues au code : lecture des réglages par
  `get_or_create_default` sur le pool (`repositories/company_invoice_settings.rs:216-239`, sa transaction, `INSERT IGNORE`
  puis `commit`, sans `FOR UPDATE` ; même appel que `routes/company_invoice_settings.rs:326`), `borner` sur une date
  analysée à la main (`dates_recues.rs:55`), `LineVat` sans `camelCase` (`vat_lines.rs`, branche de 81-4a), `CompteTva`,
  mode reçu : **justes, aucun des trois MEDIUM n'en vient** (aucun recyclage). MEDIUM, tous de la rédaction d'origine :
  (M1) `amount` et `invoicedVat` sans borne supérieure — `montant × taux` sur un `Decimal` de 28 chiffres panique, alors
  que le fichier porte déjà un précédent (`routes/journal_entries.rs:832-836`) → plafond `MAX_LINE_TOTAL`, refus
  `VALIDATION_ERROR`, tests, C-82-1a-5 ; (M2) registre d'audit et manuel d'administration : la fiche écrivait « le
  manuel d'administration ne change pas », or `audit_route_registry.rs` fige `LIB_ROUTES.len()` (`:1226`) et le total
  élargi (`:1342`), et `le_manuel_dit_le_compte_du_registre` (`:1353`) relit dans `securite.tex:106` « 168 des 176 » et
  « 168 + 4 + 4 = 176 » : une route `NoMatter` de plus les fait rougir → AC-6, T0, T4, structure, recompte à
  l'intégration ; (M3) Q-82-1b-1 laissée sans réponse par la sœur : les refus de 81-4b nommaient une « Ligne n » jamais
  montrée et le refus du compte de TVA pris pour une ligne n'avait pas de code → C-82-1a-7 (message sans rang par six
  clés, `details.part`, `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`), dix-neuf clés par catalogue. LOW remédiés : (L1) une seule
  clé `-code-kind-mismatch` ne disait pas le genre attendu → deux clés ; (L2) Q-82-1a-1, prémisse inexacte (les rôles
  `Receivable` et `Payable` existent) corrigée, proposition inchangée ; (L3) C-82-1-4 de la mère précisée par
  C-82-1a-6 (compte de TVA jugé seulement si ligne à poser) ; (L4) T0 : constructeur de `CodeLu` et conversion des
  `role` / `account_type` de `kesh-db` vers `kesh-core` à relire (visibilité non dite par 81-4b) ; (L5) tests « posté tel
  quel » exposés au `409 JOURNAL_ENTRY_PROBABLE_DUPLICATE` (`docs/api-external.md:421`) → libellé distinct par cas ;
  (L6) achat en TDFN non couvert au test (aucun code proposé) et lignes citées relues à `e043b8a0b`. Modules : toujours
  trois (kesh-core, kesh-api, kesh-i18n ; le `.tex` du manuel et `docs/` ne sont pas des modules). Valeurs grepées après
  patch dans toute la fiche (`six codes`, `onze clés`, `1226`, `manuel d'administration`, `VALIDATION_ERROR`,
  `compte de TVA désigné`) : seules restent les occurrences de l'entrée P1, historique, laissée telle quelle. Statut :
  reste `drafted` (MEDIUM trouvés : une passe P3 suit).
- 2026-12-05 — **Validation P3** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW**. Remédiations de la P2 relues au code : `MAX_LINE_TOTAL` (10¹²,
  `routes/limits.rs:23`) et `MAX_DECIMAL_SCALE` (`:28`) justes ; `LIB_ROUTES.len()` = 176 (`audit_route_registry.rs:1226`),
  total élargi 180 (`:1342`), `securite.tex:106` « 168 des 176 », « 168 + 4 + 4 = 176 » : justes ; dix-neuf clés
  recomptées : justes ; les deux clés `-code-kind-mismatch-*` : justes. MEDIUM : (M1, **recyclage** de la
  remédiation P2) le compte `assert_eq!(no_matter, 4, …)` (`audit_route_registry.rs:1330-1335`) n'était pas nommé, alors
  qu'une route `NoMatter` de plus le fait rougir le premier → AC-6 ; (M2, conception d'origine, axe TDFN) le genre du
  code n'était jugé qu'en méthode effective : en TDFN, au forfait ou hors assujettissement, un code de vente sur l'achat
  d'une immobilisation passait tous les contrôles (le rang 8 de 81-4b ne voit que les comptes `Expense`) et portait le
  prix d'achat au chiffre d'affaires du décompte → règle 0 de l'AC-2, test AC-5, C-82-1a-8 ; (M3, décision de
  l'orchestrateur C-82-0-5) le choix du compte de TVA n'était pas partagé avec 82-5a (règles divergentes, Q-82-5-22) →
  `compte_tva_designe` (`crates/kesh-api/src/vat_tax_account.rs`), écrite par la première des deux stories arrivée,
  AC-3, T0, structure, dépendance, C-82-1a-9. LOW remédiés : (L1) test du rang 7 inconstructible sur un achat
  (`VatRecoverable` singleton, `entities/account.rs:157-168`) → compte `VatPayable` sur un achat ; (L2) test
  d'équivalence : le jeu suisse n'en porte aucune → le test en pose une (`replace_equivalences_in_tx`,
  `repositories/vat_codes.rs:276`) ; (L3) « les six du tableau plus `AS_LINE` » faux (le tableau en porte sept) ;
  (L4) Q-82-1b-2 de la sœur, transmise par l'orchestrateur : une seule clé `-tax-account-not-configured` ne nommait pas
  le compte → quatre clés `-tax-account-{not-configured,wrong-role}-{purchase,sale}`, **vingt et une clés par
  catalogue** (recomptées) ; (L5) mère C-82-1-4 alignée sur C-82-1a-6 et C-82-0-5 (mère modifiée). Axes 81-5a (AC-9) et
  81-2b (AC-3) : cohérents (82-1b remplace l'un et retire l'autre, mère § Dépendances) ; `droit-tva.md` : aucune erreur
  relevée sur la TVA facturée ni la scission. Modules : toujours trois. Valeurs grepées après patch dans toute la fiche
  (`dix-neuf`, `-tax-account-not-configured`, `six du tableau`, `no_matter`, `98-100`, `La mère n'est pas modifiée`) :
  seules restent les occurrences des entrées P1 et P2, historiques. Statut : reste `drafted` (MEDIUM trouvés : une passe
  P4 suit).
- 2026-12-05 — **Validation P4** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW**. Remédiations de la P3 relues au code : compteur `no_matter` (`assert_eq!(no_matter, 4`,
  `audit_route_registry.rs:1330-1335`), `LIB_ROUTES.len()` 176 (`:1226`), total élargi 180 (`:1342`), `securite.tex:106`
  « 168 des 176 » et « 168 + 4 + 4 = 176 » : justes ; les quinze clés hors `-line-*` et les quatre clés `-tax-account-*` :
  justes ; lignes de `docs/api-external.md` (`:238`, `:419`, `:421`, `:685`) : justes. MEDIUM : (M1, **recyclage** de la
  règle 0 de la P3, C-82-1a-8) le rang 8 de 81-4b (code `sale` au débit d'un compte de charge) était donné atteignable, testé
  et doté d'une clé, alors que la règle 0 refuse le code `sale` sur tout achat et que la base d'une vente est au crédit :
  inconstructible → rang 8 retiré (quatre rangs, **cinq** clés `-line-*`, **vingt clés par catalogue** au lieu de vingt et une),
  test remplacé ; (M2, **recyclage** de la remédiation P2/P3 sur les compteurs) la fiche nommait trois compteurs du registre
  d'audit mais pas ceux de `the_replay_partition_is_what_the_story_declares` : `sans_ecriture` 144 (`:1758`) et
  `tout.len()` 180 (`:1808`), que la route (classée `SansEcritureAuJournal`) fait rougir → AC-6 ; (M3, **recyclage** de la
  décision C-82-0-5 appliquée à la P3) la fonction partagée du compte de TVA n'a pas le même nom, le même emplacement ni le même
  type de retour dans 82-1a (`kesh-api`, `compte_tva_designe`, rend le compte) et dans 82-5a (`kesh-db`,
  `vat_tax_account_in_tx`, rend `CompteTva`) : deux fonctions seraient écrites → Q-82-1a-2 (proposition : celle de 82-1a ;
  82-5a à aligner par l'orchestrateur, fichier non modifié ici), T0 et dépendance précisés. LOW remédiés : (L1) `invoicedVat`
  à `0.00` refusée hors méthode effective alors que 82-1b l'admet → C-82-1a-10 ; (L2) règle 0 sur un code proposé : dite ;
  (L3) `vat_line_db_refusal` prend un `&DbError` : l'enveloppe `DbError::VatLineRefused` est dite ; (L4) AC-5 sans test du taux
  absent à la date ni de la TVA à zéro. Modules : toujours trois. **Signal de splitting** : sévérité égale à la P3 (3 MEDIUM),
  les trois venant de remédiations des passes précédentes (recyclage) ; aucun lien avec le nombre de modules, la découpe de la
  fiche mère reste suffisante — déclaré au Project Lead. Valeurs grepées après patch dans toute la fiche (`vingt et une`,
  `six messages`, `rang 8`, `rangs 2, 3, 4, 7, 8`, `VAT_SALE_CODE_ON_EXPENSE_DEBIT`) : seules restent les occurrences des
  entrées P2 et P3, historiques. Statut : reste `drafted` (MEDIUM trouvés : une passe P5 suit).
- 2026-12-05 — **Validation P5** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 3 MEDIUM, 3 LOW**. Remédiations de la P4 relues au code : rang 8 de 81-4b
  (`VAT_SALE_CODE_ON_EXPENSE_DEBIT`, « code `sale`, ligne au débit, compte `Expense` », tableau de l'AC-4 de 81-4b)
  inatteignable depuis la règle 0 : juste ; rangs atteignables 2, 3, 4, 7 et écartés 1, 5, 6, 9, 10 : justes ; cinq clés
  `-line-*` et vingt clés par catalogue (15 + 5, liste recomptée) : justes ; compteurs de `audit_route_registry.rs` relus
  à la source : `LIB_ROUTES.len()` 176 (`:1226`), `traced` 168 (`:1285`), `exempt` 4 (`:1326`), `no_matter` 4
  (`:1331`), total élargi 180 (`:1342`), `rejouees` 33 (`:1738`), `exemptees` 3 (`:1756`), `sans_ecriture` 144
  (`:1758`), `tout.len()` 180 (`:1808`), `examinees` 33 (`:1597`, Rejouee seules) ; seuls bougent ceux que l'AC-6 nomme :
  justes ; `securite.tex:106` « 168 des 176 », « 168 + 4 + 4 = 176 » : juste. MEDIUM : (M1, **recyclage** de C-82-1a-10,
  P4) l'avertissement d'une TVA facturée `0.00` sur un code à taux non nul était attribué à 81-4b, qui ne juge que les
  lignes `tax` (AC-5 de sa fiche) : aucun avertissement, et une vente codée imposable passait sans TVA due, en silence
  → la route pose elle-même `VAT_AMOUNT_DEVIATION` sur la ligne `base` (AC-3), C-82-1a-10 corrigé, tests AC-5 ; (M2,
  **recyclage** de la remédiation M1 de la P1, demande de l'orchestrateur) les réglages de facturation se lisaient par
  `get_or_create_default`, qui insère et valide sa propre transaction, dans une route qui « n'écrit rien », et autrement
  que 82-5a → lecture partagée `find_by_company` sans création ni verrou, dans la transaction de lecture, ligne absente
  → `NonDesigne` (AC-3, AC-4 test « aucune ligne créée », AC-6 justification `NoMatter` et `docs/api-external.md`, T0,
  Dev Notes, structure, C-82-1a-11) ; **quatre modules** (`kesh-db` touché), sous la borne ; (M3, rédaction d'origine,
  signalé par la validation P3 de 82-1b) `pricesIncludeVat` hors assujettissement non dit → `null`, testé (AC-3, AC-5).
  LOW remédiés : (L1) Q-82-1a-2 tranchée par l'orchestrateur (C-82-0-5) : dépendance, T0, C-82-1a-9 et Q-82-1a-2
  marqués ; (L2) portée de `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` (désignation `Designe` ou `MauvaisRole`, tout statut,
  avant `proposer_lignes`). LOW signalé hors fiche : (L3) 82-5a appelle `compte_tva_designe`, qui rend
  `Result<_, AppError>`, depuis `resoudre_codage_in_tx`, qui rend `RefusCodage` ; et la mère 82-5 motive encore
  `kesh-db` par le compte de TVA désigné. **Signal de splitting** : sévérité égale à la P4 (3 MEDIUM), deux sur trois
  venant de remédiations passées (recyclage) ; quatre modules, sous la borne — déclaré au Project Lead. Valeurs grepées
  après patch dans toute la fiche (`get_or_create_default`, `création paresseuse`, `trois modules`, `la ligne est
  créée`, `vat_tax_account_in_tx`, `de 81-4b si base`) : seules restent les occurrences des entrées passées et les
  mentions « jamais » voulues. Statut : reste `drafted` (MEDIUM trouvés : une passe P6 suit).
- 2026-12-05 — **Validation P6** (revue adversariale, contexte frais ; rapport hors dépôt). Décompte avant remédiation :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**. Remédiations de la P5 relues au code et aux fiches : `find_by_company` (absente
  de `repositories/company_invoice_settings.rs`, patrons `group_settlement_max_difference` `:67` et `round_to_5_centimes`
  `:781`, `get_or_create_default` `:216` et `_in_tx` `:250` : justes), alignement sur 82-5a (même nom, signature,
  `compte_tva_designe` : juste), `pricesIncludeVat` `null`, `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`, quatre modules,
  compteurs du registre (`:1226`, `:1285`, `:1326`, `:1331`, `:1342`, `:1758`, `:1808`, `securite.tex:106`) : justes.
  MEDIUM : (M1, **recyclage** de la remédiation M1 de la P5, C-82-1a-10) la route était chargée de poser elle-même
  `VAT_AMOUNT_DEVIATION` sur la ligne `base` pour une TVA facturée de `0.00`, au motif que 81-4b ne juge que les lignes
  `tax` ; or l'AC-5 de 81-4b (`81-4b-ligne-codee-controles.md`, « Groupe sans ligne `tax` », C-4b-v1-4, ajouté à sa
  validation P1) avertit déjà un groupe sans ligne `tax` de méthode effective dont l'attendu est non nul, `found` `"0.00"`
  sur la première ligne `base` : l'avertissement aurait été rendu deux fois → la route n'ajoute rien, le test compte un
  seul avertissement, T0 relit la règle de 81-4b, dépendance, AC-3, AC-5, C-82-1a-10 corrigés. LOW remédiés : (L1) AC-4
  disait « tous en `400 `» alors qu'un compte inconnu ou d'une autre société rend `404` ; (L2) une clé d'API en lecture
  seule est refusée `403 API_KEY_READ_ONLY` sur tout `POST` (`middleware/auth.rs:146`), même sans écriture : dit,
  testé, documenté ; (L3) trois points tapés `l.a`, `l.ajout`, `n.écrit` pour des apostrophes. **Signal de splitting** :
  sévérité en baisse (1 MEDIUM, contre 3 en P4 et en P5), mais le seul MEDIUM vient encore d'une remédiation passée
  (recyclage) ; quatre modules, sous la borne ; la fiche n'est pas à découper. Le MEDIUM touchant la logique d'avertissement
  (aucun code de production écrit, fiche seulement) : une passe P7 suit. Valeurs grepées après patch dans la fiche, la mère
  et 82-1b (`posé par la route`, `pose elle-même`, `ne juge que`, `ne compare que`) : seules restent les occurrences de
  l'entrée P5, historique. Aucune des fiches 82-1b, 82-5a, 82-5 modifiée ; à signaler à 82-1b : l'avertissement
  `VAT_AMOUNT_DEVIATION` d'une TVA facturée à `0.00` est unique et porte `line` = la ligne `base` (celle de 81-4b), ce que
  sa table `vat-entry-warnings` (81-5a) sait déjà lire. Statut : reste `drafted` (MEDIUM trouvé : une passe P7 suit).
- 2026-12-05 — **Validation P7** (passe ciblée, une lentille : chasse aux régressions de la remédiation P6, commit
  `2d4c8eddf` ; contexte frais ; rapport hors dépôt). Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW**.
  Relu au code et dans la fiche 81-4b (AC-5, « Groupe sans ligne `tax` », C-4b-v1-4) : l'avertissement d'une TVA
  facturée à `0.00` vient bien de `controler_lignes`, unique, sur la première ligne `base`, part déductible comprise pour
  un code d'achat, méthode effective seulement — AC-3, AC-5, C-82-1a-10 et le tableau des dépendances sont justes ;
  `403 API_KEY_READ_ONLY` à `middleware/auth.rs:146` (gate de scope `Read` sur toute méthode non sûre) : juste ; l'annotation
  de 82-5a dans Q-82-1a-2 concorde avec la fiche 82-5a (`compte_tva_designe`, `CompteTvaDesigne`, `find_by_company`).
  LOW remédiés : (L1) « Ce avertissement » → « Cet avertissement » (AC-3) ; (L2) le `404` de l'AC-4 sans code : `404
  NOT_FOUND` (`DbError::NotFound`, `errors.rs:5513`, sans `details`), le test d'isolation dit les codes attendus (compte
  `404`, code `400 VAT_CODE_NOT_FOUND`), et `docs/api-external.md` (AC-6) le nomme ; (L3) T0 ne nommait pas la règle de
  81-4b que l'AC-3 lui fait relire : ajoutée ; (L4) Q-82-1a-2 disait encore « aucune lecture neuve dans `kesh-db` » et
  « passe à quatre modules », périmés depuis C-82-1a-11 : annoté ; (L5) la section *Multi-société, RBAC, audit* omettait la
  clé `read` refusée `403` : ajoutée. Valeurs grepées après patch (`Ce avertissement`, `` `404` (AC-3) ``, `aucune lecture
  neuve`) : seules restent l'annotation P7 et une entrée passée du Change Log. **Signal de splitting** : aucun (sévérité
  retombée à 0 au-dessus de LOW, aucun recyclage, quatre modules). Remédiations : fiche seulement. Statut :
  **`ready-for-dev`**.
- 2026-12-05 — **Développement** (`bmad-dev-story`, non interactif). Étape 0 : lignes lues citées au Dev Agent Record
  (fusions de 81-4a et 81-4b `2fe3d25ce` ; `compte_tva_designe`, `vat_from_gross` et `find_by_company` absentes, écrites
  ici ; règle du groupe sans ligne `tax` présente, `vat_lines.rs:530` ; lecture de proposition déjà factorisée dans
  `kesh-db`, `repositories/vat_lines.rs:131` ; `code_lu` publique, `repositories/vat_lines.rs:43` ; conversion rôle/type
  par une aide de la route). Commits : `f34d309fe` (route, cœur, lecture, i18n, registres), `b40c7f4c6`
  (`docs/api-external.md`), `8e9ec5d6c` (inventaire des handlers de `services_motif.rs`, rouge à la première nextest
  complète). Gates au dernier commit de code `8e9ec5d6c` : fmt et clippy verts ; nextest complète 7836 / 7836 (20
  ignorés) ; gate frontend 7235 / 7235 ; E2E partiel 29 passés, 6 ignorés. Écarts : route écrite avant ses tests e2e ;
  `Designe(Box<Account>)` ; compteurs du registre posés sur la branche (179/183/147, Epic 88 compris). Statut : **`review`**.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A ; trois lentilles, lecture seule ; rapport hors dépôt).
  Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW**, tous du périmètre ; prémisses relues au code avant remédiation, en
  un lot. (L1) les vingt replis `error-vat-assistant-*` de `errors.rs` absents de la table de G9 (`textes_coherents.rs`,
  `les_replis_rust_suivent_le_catalogue`) alors que l'AC-6 l'y cite : ajoutés, un site chacun, `{ $category }` →
  `{categorie}` pour `-rate-missing` (relu : les vingt replis égaux à `fr-CH`). (L2) `invoicedVat` `-0.004` lu `0.00`
  (le signe se jugeait après `round_to_centimes`) : `assistant_montant` refuse désormais tout montant négatif **avant**
  l'arrondi (`amount` et `invoicedVat`), le contrôle d'après l'arrondi de `invoicedVat` est retiré ; `-0.004` ajouté à
  `les_refus_de_forme_nomment_le_champ_en_json` (rouge sans le correctif : `200`). (L3) **prémisse fausse, rejetée** :
  `POST /journal-entries` ne borne pas une ligne à 10¹² (`parse_line_amounts` → `parse_decimal`, sans plafond ; seule la
  colonne `DECIMAL(19,4)` borne, `max_decimal_19_4`, quinze chiffres entiers) ; la contrepartie TTC au plafond se poste —
  établi par le test neuf `au_plafond_la_contrepartie_ttc_se_poste` (achat HT de 10¹² à 8,1 %, contrepartie
  `1081000000000.00`, `201`), et dit dans `docs/api-external.md`. (L4) la conversion rôle/type recopiée dans la route :
  extraite en `kesh_db::repositories::vat_lines::role_et_type` (publique, seule conversion), employée par
  `controler_lignes` et par l'assistant ; l'aide `role_et_type` de la route est retirée (l'entrée « Développement » qui la
  décrit reste telle quelle). (L5) `docs/api-external.md` : une TVA facturée `0.00` sur un code à taux non nul est
  avertie (`VAT_AMOUNT_DEVIATION` sur la ligne `base`), non un code à taux 0 % : phrase ajoutée. Valeurs grepées après
  patch (`ne peut être négative`, `role_et_type`, `error-vat-assistant-`) : aucune copie hors des sites traités (le
  « ne peut être négative » de `company_dunning_settings.rs` est un autre refus). Aucun renvoi en issue. Code de
  production touché : `routes/journal_entries.rs`, `kesh-db/src/repositories/vat_lines.rs`. Gates au dernier commit de
  code : fmt et clippy workspace verts ; nextest **complète** (place 1, `kesh-db` touché) **7837 / 7837** (20 ignorés,
  un test neuf) ; frontend non touché, `front.sh` non relancé ; E2E partiel (port 3821) `vat-purchase-assistant.spec.ts`
  et `journal-entries.spec.ts` : **29 passés, 6 ignorés, 0 échec**. Statut : reste **`review`** (la boucle se poursuit
  sur une passe ciblée de ce lot, qui touche la production).
- 2026-12-05 — **Revue de code P2** (passe ciblée, une lentille, modèle C ; sur le seul commit `8a3241203`).
  Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, du périmètre, sans code de production. (L-P2-1) un `amount`
  négatif reçoit désormais le message « ne peut être inférieur à zéro » (avant : « doit être strictement positif ») ;
  même champ, même `400` — changement voulu par L2, noté ici. (L-P2-2) phrase de `docs/api-external.md` à l'accord
  ambigu : récrite (« un montant négatif est refusé avant l'arrondi, dans les deux champs »). Remédiation hors
  production (une phrase de documentation, cette entrée). **Boucle de revue close** : P1 0/0/0/5 → P2 ciblée 0/0/0/2.
  Statut : **`done`**.
