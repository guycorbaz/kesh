# Story 82-2a : Le geste « attributs de ligne », serveur — modifier code TVA, rôle, groupe, base, libellé et projet sans remplacer les lignes

Status: done

<!-- Fille de 82-2 (découpée le 2026-12-05 à la validation P2, décision de l'orchestrateur C-82-0-4, qui tranche
     Q-82-2-5) : le serveur (dépôt, route, erreurs, audit, registres, documentation de l'API). L'écran et le manuel sont
     à 82-2b. Contexte commun, choix communs C-82-2-1 à C-82-2-16 et correspondance des AC : fiche mère
     `82-2-attributs-de-ligne.md`. Les lignes citées valent à `4b904e8f6` pour la branche de l'epic, à `816e77980` pour
     `epic/tva-8-gels` et à `d8b50bd2a` pour `story/tva1-4a-ligne-codee-schema` ; elles se relisent à T0. -->

**Epic** : 82 — Saisie assistée et recodage (TVA-2 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`). **Conception** : § 1.3, § 7.2, § 7.3, § 8, § 9.2 (ligne
TVA-2), § 11 (risques 5 et 8), § 12 (ligne TVA-2.2). **Fiche mère** : `82-2-attributs-de-ligne.md` (statut `split`).
**Branche** : `story/82-2a-attributs-de-ligne-serveur`, partie de `epic/82-saisie-recodage`. **Issues** : aucune
(`refs` seulement si une issue naît en cours de route ; aucun mot-clé de fermeture). **Migration** : **aucune** — une
migration exigée par cette story serait un défaut de la fiche. **Type** : ajout au contrat de l'API (route neuve),
release `c`.

**Modules touchés (règle de splitting préventif, crates Rust et paquets npm) : trois** — `kesh-db` (dépôt du geste,
faits de gel sous verrou, variantes d'erreur, fonction de contrôle de TVA extraite), `kesh-api` (route, réponse,
traduction des refus, registres, documentation de l'API), `kesh-i18n` (messages d'erreur du serveur, libellé d'audit).
`kesh-core` n'est **pas modifié** : la story **appelle** `freezes::edit_permission` (Epic 88) et
`vat_lines::controler_lignes` (81-4b) sans les toucher. L'écran (bouton et dialogue de la fiche d'écriture), son i18n,
ses captures, son E2E et le manuel sont à **82-2b**, qui consomme la route **sans en changer le contrat** ; 82-3 et 82-4
ne dépendent que de cette fille.

## Dépendances

⛔ **Aucun développement ne commence avant que les stories marquées « exigée » soient fusionnées dans
`epic/82-saisie-recodage`** (directement, ou par la fusion de leur branche d'epic). T0 relit au code ce que la fiche en
attend ; tout écart s'écrit au Change Log avant la première ligne de code.

| Story | Exigée pour | Ce que la fiche en attend | État au 2026-12-05 |
|---|---|---|---|
| **81-4a** (ligne codée, schéma et transport) | tout | colonnes `journal_entry_lines.vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` et leurs contraintes (`chk_jel_vat_all_or_none`, `chk_jel_vat_group`, `chk_jel_vat_base_amount`, AC-1 de sa fiche) ; `kesh_core::accounting::vat_lines::{VatLineRole, LineVat}` (AC-3) ; `JournalEntryLine::vat()` et les quatre champs de l'entité ; `LINE_COLUMNS` qui les lit ; `line_snapshot_json` qui écrit `vat` seulement si la ligne en porte (AC-3) ; forme de requête `VatLineRequest { codeId, role, group, baseAmount? }` et ses **contrôles de forme** (AC-5 : rôle hors des quatre valeurs, groupe 1-999, `baseAmount` > 0 à quatre décimales et seulement sur `tax`, rôles différés refusés `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`) ; réponse `vat` omise sans TVA ; traduction de la 1452 de `fk_jel_vat_code` (AC-7) | code **en revue** sur `story/tva1-4a-ligne-codee-schema` (fiche `review`) ; **non fusionnée** dans `epic/tva-1-codes` |
| **81-4b** (proposition, contrôles, scission) | tout | `vat_lines::controler_lignes(lignes, statut, codes, codes_avant, taux)` (AC-2 de sa fiche, **pure**, qui ne connaît pas la contre-passation : l'exclusion de C-4-10 est au **site d'appel**) ; `LigneACoder`, `CodeLu`, `RefusTva`, `AvertissementTva` ; refus `DbError::VatLineRefused(RefusTva)` et sa table `vat_line_db_refusal` (AC-4) ; champ `warnings` de la réponse et `JournalEntryWithLines.vat_warnings`, clé `vatWarnings` à la racine de l'audit (AC-5) ; l'exception du rang 2 (`codes_avant`, C-4-15). ⚠️ **Ce que sa fiche ne promet PAS** *(validation P1)* : une fonction de dépôt réemployable. Elle place le contrôle **en ligne** dans `create_in_tx_inner` (hors contre-passation, `reverses_entry_id.is_none()`) et `update_in_tx` (après `validate_lines_accounts_in_tx` étendue, qui lit `role` et `account_type` des comptes de lignes **à enregistrer**), sa « condition d'entrée » exclut les contre-passations, et ses AC ne nomment aucune fonction que le geste puisse appeler sur des lignes **déjà en base**. La story **extrait** donc ce branchement en une fonction de dépôt unique (T2, C-82-2-15 ; la demande que 81-4b la livre elle-même est la question Q-82-2-6, posée à l'Epic 81) | fiche **`drafted`** (validation en cours), non développée |
| **81-3** (réglages par année) | tout | `vat_settings::status_at_on` (lecture du statut à la date dans la transaction), lu par 81-4b | **fusionnée** dans la branche de l'epic (`b293a4a8c`) |
| **88-1a**, **88-1b** (gel de compte) | tout | bornes `accounts.frozen_full_through`, `frozen_amounts_through` ; `accounts::freeze_bounds_in_tx(conn, company_id, ids, Lecture)` (`crates/kesh-db/src/repositories/accounts.rs:4429`), `freeze_refusal(by, attempted)` (`:4475`, seul constructeur de `DbError::AccountFrozen`) ; `LockedLine.account_id` dans `project_reassignment.rs` ; l'inventaire clos des écrivains `crates/kesh-api/tests/journal_frozen_inventory.rs` (`REGISTRE`, inventaires par appelant (a) à (c)) | **done** sur `epic/tva-8-gels` (`816e77980`) ; **ni dans `main`, ni dans la branche de l'epic** |
| **88-2** (le plus strict l'emporte) | tout | `kesh_core::accounting::freezes` : `Gesture::{Amounts, VatAttributes, OtherAttributes}` (`freezes.rs:157`), `Gel` et `Gel::rank` (`:174`, `:214`), `verdict_of` (`:341`), `EditPermission` et `edit_permission` (`:372`, `:406` ; AC-5 de sa fiche : « le geste attributs de ligne (TVA-2.2) l'appellera sur `VatAttributes` et `OtherAttributes` »), `GelFacts`, `EtatEcriture`, `gels_from_facts` (`:461`, `:479`, `:488`) ; `refuse_if_frozen` dans `project_reassignment.rs` (`:235`) ; `journal_entries::refusal_of(gel, attempted)` (`journal_entries.rs:1770`, `pub(crate)`) ; projection `editPermission` du `GET /journal-entries/{id}` (AC-6 de sa fiche), lue par l'écran de 82-2b | **done** sur `epic/tva-8-gels` ; mêmes réserves que 88-1b |

**Si l'Epic 88 n'est pas fusionné au démarrage** : on **attend** (choix du kickoff C-82-0-1, question Q-82-0-2 au
registre) — la story ne réécrit aucun contrôle des verrous de période ni des exercices clos, et ne pose aucune « table
provisoire » à rebrancher. 81-5a et 81-1b ne sont exigées que par 82-2b (écran).

**Ce que 82-3 et 82-4 attendent de cette story** : la **fonction de dépôt** `line_attributes::apply_in_tx` (AC-9), qui
juge et applique une suite d'écritures dans une transaction ouverte par l'appelant, sans rien écrire sur un refus ; la
route `PATCH` de cette story n'en passe qu'une. **Ce que 82-2b attend de cette story** : la route, ses deux codes
d'accusé, la forme de la réponse et ses refus — rien d'autre (aucun champ de réponse neuf).

## Story

En tant qu'**utilisateur qui tient les livres d'une société assujettie à la TVA** (et d'intégrateur qui passe par l'API),
je veux **corriger le code TVA, le rôle, le groupe ou la base déclarée d'une ligne, le libellé d'une écriture ou le projet
d'une ligne sans réécrire l'écriture** — y compris sur une écriture dont les montants sont gelés, ou, pour un
Administrateur qui le confirme, d'une période verrouillée —,
afin de **recoder les écritures existantes** (socle du recodage, 82-3 et 82-4) et de corriger un attribut **sans
toucher aux montants** que gèlent le verrou de période, l'exercice clos ou le gel de compte (conception § 7.1 à 7.3).

## Contexte

- **Le `PUT` remplace toutes les lignes** (`DELETE FROM journal_entry_lines WHERE entry_id = ?`,
  `crates/kesh-db/src/repositories/journal_entries.rs:2224`, puis `insert_lines`) : leurs identifiants changent, et tout
  ce qui tiendrait une ligne par son `id` se perdrait. Le geste de cette story **met à jour les lignes en place**
  (`UPDATE … WHERE id = ?`), identifiants, ordre, montants, comptes, lettrage et partie en devise intacts.
- **Le `PUT` n'a aucun canal d'accusé** (88-2, AC-1 bis) : sur une écriture d'une période verrouillée ou d'un exercice
  clos, il refuse même un changement d'attribut. Le geste est le seul chemin qui offre l'accusé de la table des gels
  (conception § 7.2 : verrou de période → attributs « avec accusé de l'Administrateur » ; exercice clos → attributs TVA
  refusés, autres attributs « avec accusé (comme 36-16a) »).
- **Le patron** est la réaffectation analytique d'une facture (Story 36-16a,
  `crates/kesh-db/src/repositories/project_reassignment.rs`) : sentinelle de société (`lock_company_sentinel_in_tx`,
  `:93`), écritures puis lignes `FOR UPDATE` par `id` croissant (`lock_entries_and_lines_in_tx`, `:149`), exercices
  `FOR UPDATE` par `start_date` puis exercice postérieur clos (`period_exposure_in_tx`, `:238`), refus de l'exposition
  (`refuse_if_exposed`, `:336` : `403` hors Administrateur en session, `409` sans accusé), `UPDATE`, audit, `COMMIT` —
  « aucun `UPDATE` ne précède » le dernier pas ; route rejouée sur interblocage
  (`crates/kesh-api/src/routes/invoices.rs:1509-1534`).
- **La décision des gels est unique** : `freezes::edit_permission` (Epic 88) ; cette story n'écrit aucune table de
  gels. **Les contrôles de TVA sont uniques** : ceux de 81-4b, appliqués à l'écriture **après** modification, et
  seulement quand le geste **change** un attribut de TVA (C-82-2-14).
- **Le geste n'infère jamais un code** (« un appariement propose, il ne crée jamais ») : il pose ce que le client
  envoie, sans défaut du compte ni équivalent de méthode ; la proposition d'un code est l'affaire de 81-4b (route de
  proposition) et du recodage (82-3).

## Acceptance Criteria

**AC-1 — Route.** `PATCH /api/v1/journal-entries/{id}/line-attributes`, montée sous les routes du Comptable
(`crates/kesh-api/src/lib.rs`, à côté de `/api/v1/journal-entries/{id}/reverse`, `:723`) : Administrateur et Comptable
en session, clés d'API `read-write` ; Consultation et clé `read-only` → `403` (patron des routes d'écriture). Corps :

```json
{
  "version": 3,
  "description": "Achat de matériel",
  "lines": [
    { "lineId": 812, "vat": { "codeId": 14, "role": "base", "group": 1 } },
    { "lineId": 813, "vat": { "codeId": 14, "role": "tax", "group": 1 }, "projectId": null }
  ],
  "acknowledgeClosedPeriods": false
}
```

- `version` (entier) **exigé** : la `version` de l'écriture ; périmée → `409 OPTIMISTIC_LOCK_CONFLICT`.
- `description` : **absent = inchangé** ; une chaîne = le **libellé de l'écriture** (C-82-2-1), mêmes règles que la
  saisie (trim, longueur `MAX_DESCRIPTION_LEN` = 500, `routes/journal_entries.rs:499`, et la règle « non vide » de la
  saisie, relue à T0 dans `parse_entry_body`, `:667`, et `accounting::validate`) — DRY : la règle s'extrait en une
  fonction partagée avec `parse_entry_body`, non recopiée : trim et longueur, avec le message actuel de
  `parse_entry_body` (« libellé trop long … »), octets inchangés au `POST`/`PUT` ; le « non vide » est celui de
  `kesh_core::accounting::validate` (`balance.rs:183`, `CoreError::EntryDescriptionEmpty`), dont le geste réemploie le
  message par `map_core_error(CoreError::EntryDescriptionEmpty)` (`routes/journal_entries.rs:366`), sans toucher
  `kesh-core`. **Au geste seulement**, le message de ces deux refus est préfixé du nom du champ (`description : …`,
  C-82-2-27) : le `POST` et le `PUT` gardent le leur. `null` → `400 VALIDATION_ERROR`, message nommant `description`
  (désérialiseur `present_or_null`, qui distingue `null` de l'absent).
- `lines` : facultatif ; chaque élément désigne une ligne **de cette écriture** par `lineId` (l'`id` de
  `JournalEntryLineResponse`, `routes/journal_entries.rs:174`). Pour chaque champ d'attribut : **absent = inchangé,
  `null` = retiré, valeur = posée** (C-82-2-3) — `vat` (forme `VatLineRequest` de 81-4a, mêmes contrôles de forme,
  **même fonction d'analyse** *(validation P3 : `vat` posé **remplace l'objet entier**, aucune fusion sous-champ par
  sous-champ ; `{ "role": "tax" }` seul → `400` sur `codeId`)* : `parse_vat_line(line, vat)`, que 81-4a a écrite à part, privée, dans
  `routes/journal_entries.rs` (`:832` à `d8b50bd2a`, `:834` à `bc3f77e65` sur `story/tva1-4a-ligne-codee-schema` ; ses messages nomment déjà
  `lines[i].vat.<champ>` avec `details.line`), réemployée telle quelle, `line` = rang 1-based dans `lines` de la
  requête — `vat: null` (retrait) ne l'appelle pas) et `projectId`. Une ligne
  non citée est inchangée. Aucun autre champ n'est admis : un `debit`, `credit`, `accountId`, `foreign` ou `lineOrder`
  présent → `400 VALIDATION_ERROR` nommant le champ ; le message dit que les montants se modifient par `PUT`.
  ⚠️ **`#[serde(deny_unknown_fields)]` ne le rend pas** *(validation P1)* : un champ inconnu y devient le `422` natif
  d'Axum, sans nom de champ. Le corps se lit par un extracteur de la famille `impl_validation_extractor`
  (`crates/kesh-api/src/extractors.rs:18`, tout rejet du corps → `400 VALIDATION_ERROR`, patron `ConversionBody`,
  `routes/journal_entries.rs:1093`), et les champs étrangers se **capturent** (`#[serde(flatten)] extra:
  BTreeMap<String, serde_json::Value>`, sans `deny_unknown_fields`, incompatible avec `flatten`) puis se refusent
  **par leur nom**, au corps et à chaque élément de `lines` (`details.line` = rang dans `lines` pour un élément). Le
  corps lui-même (`version` d'un autre type, `lines` qui n'est pas une liste) rend le `400` générique de
  l'extracteur.
- `acknowledgeClosedPeriods` (booléen, défaut `false`) : l'accusé, sans effet hors Administrateur en session (AC-5).
- Refus de forme, **avant toute lecture en base**, `400 VALIDATION_ERROR` (variante `ValidationAtLine` avec
  `details.line` = rang 1-based dans `lines` quand le refus porte sur un élément) : ni `description` ni élément dans
  `lines` (rien à demander, C-82-2-13) ; `lineId` absent ou en double ; plus de `MAX_LINES_PER_ENTRY` éléments ; un
  élément qui ne porte ni `vat` ni `projectId` ; les refus de forme de `vat` de 81-4a (AC-5 de sa fiche), rôles différés
  compris (`400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`).
- `lineId` qui n'est pas une ligne de l'écriture (autre écriture, autre société, inexistant) → `400 VALIDATION_ERROR`
  nommant `lines[i].lineId`, `details.line`, jugé **après** le verrou des lignes (AC-3, pas 2), par une variante de `DbError` dédiée (AC-5, troisième variante) ; écriture inexistante
  ou d'une autre société → `404`.
- **`details.line` a deux sens sur cette route, selon la famille du refus** *(validation P6, M2, signalé par la P4 de
  82-2b ; C-82-2a-p6-1)* — au `POST` et au `PUT` les deux coïncident (la requête porte toutes les lignes, dans l'ordre),
  ici non (le client n'envoie que les lignes qu'il change) : (1) **rang 1-based de l'élément dans `lines` de la
  requête** pour les refus de forme de cet AC (`400 VALIDATION_ERROR` d'un élément, `lineId` étranger compris, et
  `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED`) — jugés avant toute lecture, ou sans rang d'écriture pour un `lineId` étranger ;
  le message de `parse_vat_line` (« ligne n : `lines[n-1].vat.<champ>` … ») parle de ce même rang ; (2) **rang de la
  ligne dans l'écriture** (`line_order`, rendu `lineOrder` par `JournalEntryLineResponse`) pour les dix refus de
  contrôle de 81-4b (AC-6, `VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE`), qui jugent l'écriture entière, lignes
  non citées comprises. Le client distingue les deux **par le code** (aucun code n'appartient aux deux familles) ; un
  code supprimé entre la lecture et l'`UPDATE` (clé étrangère `fk_jel_vat_code`, traduction de 81-4a) rend
  `400 VALIDATION_ERROR` sans `details.line` *(validation P7, L3 : un refus d'aucune des deux familles ;
  l'e2e de la clé étrangère `fk_jel_vat_code` se teste sur l'erreur, comme 81-4a, non par une course)*. Les
  **avertissements** de la réponse (`warnings[].line`, `VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`) suivent le sens
  (2) : rang dans l'écriture, comme les refus de contrôle dont ils sont issus *(validation P7, L2)*. Écrit à
  `docs/api-external.md` (AC-10) ; tests e2e, **sur deux requêtes distinctes** *(validation P7, L4 : « cette même ligne »
  laissait ouvert le rang de l'élément dans la requête)* : (i) deux éléments, le **second** désigne la **première** ligne
  de l'écriture et porte un `vat` de forme refusée → `details.line` = 2 ; (ii) la même requête corrigée, de sorte que le
  second élément (toujours la première ligne) passe la forme et soit refusé au contrôle (p. ex. rôle `tax` posé sur un
  compte qui n'est pas de TVA, rang 6, la société assujettie en méthode effective à la date de l'écriture : sous TDFN ou taux forfaitaire, le rang 5 répondrait d'abord *(validation P8, L2)*) → `details.line` = 1, rang dans l'écriture et non 2.

**AC-2 — Réponse.** `200` avec le corps de la réponse du `PUT` (`JournalEntryResponse`, lu **dans la transaction**, patron
33-6 : aucune relecture après le `COMMIT`), `version` à jour, lignes avec leurs **mêmes `id`**, et `warnings` (81-4b,
AC-5) **omis** quand vide. **Rien à faire** (chaque attribut demandé égale déjà l'état en base, en valeur : `1.0` =
`1.00` pour `baseAmount` ; le libellé comparé **après** trim) → `200`, rien d'écrit, ni `version`, ni audit, ni contrôle de gel ni de TVA (patron « rien à
faire » de 36-16a, `project_reassignment.rs`, étape 4 ; C-82-2-7) ; la réponse est l'écriture lue, sans `warnings`.

**AC-3 — Ordre des verrous et des refus** (doc-comment du module, patron de `project_reassignment.rs:17-50`) :

1. sentinelle `companies … FOR UPDATE` (`lock_company_sentinel_in_tx`), qui rend `books_locked_through` lue sous ce
   verrou — prise par l'**appelant** de `apply_in_tx` (route : `apply_one`, AC-9) et passée dans `Ctx` ;
2. en-têtes puis lignes de l'écriture (du lot) `FOR UPDATE`, par `id` croissant (`lock_entries_and_lines_in_tx`, étendue
   si besoin pour rendre ce que le geste compare — attributs de TVA, projet, compte, `version` ; lecture **une** fois) ;
   écriture absente → `404` — ⚠️ *(validation P2)* la fonction du patron rend `DbError::Invariant` (un `500`) quand une
   écriture demandée manque (`project_reassignment.rs`, « écriture(s) liée(s) attendue(s) … trouvée(s) » : ses
   identifiants viennent de la pièce) ; ici l'identifiant vient du client : l'écriture absente ou d'une autre société
   rend `DbError::NotFound` (`404`), par un paramètre ou une variante de la lecture, sans changer le comportement de
   36-16a (test : identifiant inexistant et identifiant d'une autre société → `404`, pas `500`) ; **`version`** → `409 OPTIMISTIC_LOCK_CONFLICT` (C-82-2-7) ; `lineId` étranger → `400`
   (AC-1) ;
3. **rien à faire** → `200` (AC-2) ;
4. **écriture de réévaluation** (`has_revaluation_line`, `journal_entries.rs:139`) → `409 ENTRY_IS_FX_REVALUATION`, quel
   que soit l'attribut (le `PUT` la refuse de même, étape 3-bis) ;
5. **garde de propriété**, pour les **autres attributs seulement** (libellé, projet), **et seulement quand l'un d'eux change** (une requête de TVA seule ne la lit pas ; une requête mixte sur une écriture de pièce est refusée entière, rien n'est écrit) : `modification_guard`
   (`journal_entries.rs:1629`) → le refus de `modification_refusal` (`:1677` : `409 ENTRY_IS_REVERSED`, ou
   `ENTRY_NOT_MODIFIABLE` avec la pièce, `IS_A_REVERSAL`, `DETACHED_SUPPLIER_SETTLEMENT`). Les **attributs de TVA n'y
   sont pas soumis** : une écriture de facture, d'avoir, de facture fournisseur, une contre-passée ou une
   contre-passation se recodent (conception § 8, point 4 ; C-82-2-5). La **marque de lettrage** n'empêche rien (le
   lettrage est un attribut, conception § 7.1) ;
6. **projets nouveaux** (absents de l'écriture avant) : `projects::validate_taggable_in_tx` (*grandfathering* d'un projet déjà présent, comme le `PUT`, étape 1-bis) → `404` / `409` existants. ⚠️ Contrairement au `PUT`, qui diffère ce refus après les gels (`journal_entries.rs:2052-2073`, rendu à l'étape 6), le geste le juge **avant** eux, au rang de 36-16a (`project_reassignment.rs`, étape 5) : un projet archivé parle avant un gel (test d'ordre) ;
7. **faits de gel sous verrou** (AC-4) : exercices `FOR UPDATE` par `start_date` croissant, statut lu sous ce verrou,
   puis l'exercice postérieur clos (`fiscal_years::find_later_closed_in_tx`), puis les bornes des comptes de **toutes
   les lignes** (`freeze_bounds_in_tx`, `Lecture::Verrouillante`, `LOCK IN SHARE MODE`), puis, **si le déclencheur de TVA
   (AC-6) est vrai**, le rôle et le type de ces comptes, mêmes verrou et ordre (AC-6, validation P3) ;
8. **décision des gels** (AC-4) : refus d'abord (gel complet, exercice clos sur la TVA…), puis l'accusé (AC-5) ;
9. **contrôles de TVA** de 81-4b sur l'écriture **après** modification, **quand le geste change un attribut de TVA** (AC-6) — après les gels, non avant comme au `PUT` (C-82-2-17) ;
10. les `UPDATE` (AC-7), l'audit (AC-8) et la relecture de l'écriture, **dans la transaction de l'appelant** ; le `COMMIT` est celui de l'appelant (la route, par `apply_one`, AC-9).

**Aucun `UPDATE` ne précède le pas 10** : un refus n'écrit rien (test par refus : `version` et `updated_at` de
l'écriture, lignes et audit inchangés). Cycles de verrous connus (exercice ↔ `companies`, lignes ↔ écriture avec l'acte
1 du lettrage, compte en partagé ↔ pose d'un gel `FOR UPDATE`, et écriture `FOR UPDATE` ↔ sentinelle de société en partagé avec la contre-passation, le `PUT` et toute création d'écriture, que le geste prend avant l'écriture, sentinelle puis écriture, là où elles prennent l'écriture puis la sentinelle, et — *validation P4* — lignes `FOR UPDATE` ↔ compte en partagé avec le changement d'un compte (37-1 : `has_journal_line_locked`, `accounts.rs:3554`, tient le compte `FOR UPDATE` puis une ligne du compte en partagé, quand le geste tient la ligne puis le compte au pas 7 ; hérité de 36-16a, même ordre ; `accounts::update_account` est rejouée de son côté) : bornés par le **rejeu** (`retry_on_deadlock`), la
`version` rendant le rejeu sûr. La séquence s'ajoute à la table « Where This Applies » de Pattern 5
(`docs/MULTI-TENANT-SCOPING-PATTERNS.md:330`).

**AC-4 — Gels : `edit_permission`, une seule décision.** Pour chaque écriture :

- **Le geste** (C-82-2-4) : `Gesture::VatAttributes` si au moins une ligne voit changer `vat` (code, rôle, groupe ou
  base, retrait compris) ; `Gesture::OtherAttributes` si le libellé ou un projet change ; une requête qui fait les
  deux juge **les deux**.
- **Les faits** : `GelFacts { fiscal_year: Some(statut lu sous verrou, nom), later_closed, books_locked_through (pas 1),
  accounts: bornes des comptes de toutes les lignes, vat_returns_filed: vide }` ; les gels par
  `gels_from_facts(&faits, EtatEcriture { date: entry_date, account_ids })` — **un seul état** : le geste ne change ni
  la date ni les comptes. Les faits se lisent par **une** fonction du patron, `entry_gel_facts_in_tx` (nom à confirmer
  au développement), qui prend les verrous de `period_exposure_in_tx` dans le même ordre — elle reçoit **toutes** les
  écritures de l'appel (`&[LockedEntry]`, leurs lignes et la borne du pas 1), verrouille **tous** leurs exercices par
  `start_date` croissant, puis cherche les exercices postérieurs clos, puis lit les bornes des comptes, et rend des faits
  **par écriture** (`Vec<(entry_id, GelFacts)>`) ; l'appeler écriture par écriture casserait l'ordre des verrous
  *(validation P2)* ; `period_exposure_in_tx` est
  **réécrite sur elle** (DRY, C-82-2-11), sans changer son contrat ni le comportement de 36-16a (ses tests
  `project_reassignment_e2e.rs` et le test de concordance de 88-2 AC-4 restent verts sans modification de leurs
  assertions). ⚠️ 88-2 a laissé `period_exposure_in_tx` « inchangée » (AC-4 de sa fiche, qui y refuse de faire rendre
  des faits par écriture) : la réécrire est un choix de **cette** story, relu à T0 contre la fonction telle que 88-2 la
  laisse. **Point d'accroche de TVA-4.1** : `vat_returns_filed` se remplit **dans cette fonction**, et nulle part ailleurs
  (un décompte déposé y deviendra un gel de la même décision).
- **La décision** : `edit_permission(&gels)`, **pour chaque geste en jeu** (`VatAttributes` seul, `OtherAttributes` seul,
  ou les deux) ; **seuls les gestes en jeu comptent** (un `vatAttributes` refusé ne refuse pas une requête de libellé).
  Un `Refused` → refus ; la cause est celle du `Refused` de **rang `Gel::rank` le plus strict** parmi les gestes en jeu
  (ex æquo : `VatAttributes` avant `OtherAttributes`, puis l'écriture de plus petit `id` du lot) — la cause que
  `edit_permission` donne par geste, non celle d'un écrivain (`writer_refusal`, AC-1 bis de 88-2, qui choisit au rang
  seul : sous exercice clos et gel complet, un libellé est ici `409 ACCOUNT_FROZEN`, au `PUT` `400 FISCAL_YEAR_CLOSED`).
  Elle se traduit par **la conversion existante** `journal_entries::refusal_of(gel, entry_date)` (88-2, `pub(crate)`,
  `journal_entries.rs:1770` sur `epic/tva-8-gels` ; DRY : aucune seconde table des refus) : `FiscalYearClosed` → `400
  FISCAL_YEAR_CLOSED` ; `LaterFiscalYearClosed` → `400 LATER_FISCAL_YEAR_CLOSED` (identifiant et nom) ;
  `AccountFrozenFull` → `409 ACCOUNT_FROZEN` (par `freeze_refusal`, seul constructeur) ; `VatReturnFiled` (inerte jusqu'à
  TVA-4.1) → `tracing::error!` + `DbError::Invariant`. Sinon, au moins un `NeedsAcknowledgement` → l'accusé (AC-5).
  Sinon permis.
- **La table, appliquée** (conception § 7.2) — tests e2e, un par case :

| Gel | TVA (`vatAttributes`) | Libellé, projet (`otherAttributes`) |
|---|---|---|
| aucun | permis | permis |
| exercice clos, exercice postérieur clos | `400 FISCAL_YEAR_CLOSED` / `LATER_FISCAL_YEAR_CLOSED` | accusé |
| gel complet d'un compte | `409 ACCOUNT_FROZEN` | `409 ACCOUNT_FROZEN` |
| verrou de période | accusé | accusé |
| gel des montants d'un compte | permis | permis |

  plus : deux gels (exercice clos et gel des montants : TVA refusée, libellé avec accusé) ; une requête mixte sous
  exercice clos (TVA + libellé → `400 FISCAL_YEAR_CLOSED`, rien d'écrit) ; gel complet **et** période verrouillée non
  accusée → `409 ACCOUNT_FROZEN` (un refus que l'accusé ne lève pas parle avant celui qu'il lève, 88-2 AC-4).

**AC-5 — L'accusé.** Régime de 36-16a, inchangé : `may_acknowledge` = rôle Administrateur **et** session (pas de clé
d'API, `routes/invoices.rs:1517-1518`) ; un geste en `NeedsAcknowledgement` → `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`
pour tout autre auteur, accusé ou non ; `409 LINE_ATTRIBUTES_CLOSED_PERIOD` pour l'Administrateur qui n'a pas accusé ;
accusé → permis. `details { entryCount, fiscalYears, lockedThrough }` (`ClosedPeriodExposure`,
`kesh-db/src/errors.rs:1398`), calculés **depuis les gels** `NeedsAcknowledgement` des écritures du lot (une seule
source) — *(validation P2)* depuis **tous** les gels de `EditPermission.freezes` dont `verdict_of(gel, geste)` est
`NeedsAcknowledgement` pour un geste en jeu, **non** depuis la seule cause que porte le verdict du geste (qui n'en
retient qu'une : sous exercice clos **et** verrou de période, `fiscalYears` et `lockedThrough` doivent tous deux être
remplis, comme au 36-16a ; test) ; `entryCount` = écritures qui changent et portent au moins un tel gel ;
`fiscalYears` = noms des `FiscalYearClosed` / `LaterFiscalYearClosed` sans doublon ; `lockedThrough` = la borne d'un
`PeriodLocked`, `null` sinon. **Trois** variantes neuves de `DbError` : `LineAttributesClosedPeriod(ClosedPeriodExposure)`,
`LineAttributesClosedPeriodAdminOnly(ClosedPeriodExposure)` et `LineAttributesUnknownLine { position }` (un `lineId` qui
n'est pas une ligne de l'écriture, AC-1, jugé sous verrou — le dépôt n'a pas d'`AppError::ValidationAtLine` à rendre :
la route la traduit en `400 VALIDATION_ERROR`, `details.line` = `position`, message nommant `lines[i].lineId`) *(validation
P1 : la fiche n'en avait que deux)* ; leurs bras de `DbError::error_code` (`LINE_ATTRIBUTES_CLOSED_PERIOD`,
`LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` et, *validation P6, C-82-2a-p6-2*, **`LINE_ATTRIBUTES_UNKNOWN_LINE`** pour la
troisième — code interne, que la route unitaire traduit en `400 VALIDATION_ERROR` et que le lot de 82-3b rend tel quel
dans `failed[]`, comme sa fiche l'attend) et du `match db_err`
d'`AppError::into_response` (exhaustifs) ; la réponse se construit par `closed_period_response`
(`kesh-api/src/errors.rs:2121`) **généralisée** par un paramètre (code, clé, repli) plutôt que recopiée (DRY,
C-82-2-6) — les deux codes de 36-16a et leurs octets inchangés (test existant). Messages : `error-line-attributes-closed-period`, **à deux formes** selon `$entryCount` comme celui de 36-16a
(`messages.ftl` : « … toucherait une écriture … » au singulier, « … toucherait { $entryCount } écritures … » sinon — la même
fonction sert le lot de 82-3, et la fonction de réponse pose déjà l'argument), le singulier étant « Modifier ces
attributs toucherait une écriture d'un exercice clos ou d'une période verrouillée. Confirmez pour continuer. », et `error-line-attributes-closed-period-admin-only` (« Seul un Administrateur connecté à l'interface web
peut modifier les attributs d'une écriture d'un exercice clos ou d'une période verrouillée : demandez-le à un
Administrateur. »), quatre catalogues.

**AC-6 — Contrôles de TVA après modification.** *(Réécrit à la validation P1 : la fiche nommait une fonction de dépôt et
une « condition d'entrée » de 81-4b que sa fiche ne définit pas comme réemployables, et dont la condition exclut les
contre-passations.)*

- **Déclencheur** (C-82-2-14) : les contrôles courent **si et seulement si** le geste change au moins un attribut de TVA
  (`Gesture::VatAttributes` en jeu, pose, changement ou retrait) **et** que l'écriture **après** modification porte au
  moins une ligne codée. Une requête de libellé ou de projet seule ne juge pas la TVA de l'écriture : sans cela, un
  libellé corrigé sur une écriture dont un code est devenu invalide pour la méthode de l'année (rang 4 de 81-4b, que
  l'exception de `codes_avant` ne couvre pas), ou sur une **contre-passation** (qui recopie les codes sans contrôle,
  C-4-10), serait refusé pour un défaut que le geste ne touche pas. Une requête qui retire tous les codes : aucun
  contrôle, aucun avertissement.
- **La contre-passation se contrôle quand on la recode** : le contrôle central de 81-4b l'exclut **à la création** (la
  copie n'est pas un nouveau codage), non ici, où l'utilisateur pose un code : la fonction de dépôt ci-dessous n'exclut
  **aucune** écriture ; c'est le site d'appel de la création qui garde son `reverses_entry_id.is_none()`. Test : recoder
  une contre-passation vers un code invalide pour la méthode est refusé (rang 4) ; en changer le seul libellé passe.
  *(Note du 2026-12-05, revue de code P1, L7 : cette dernière phrase contredit l'AC-3, pas 5, qui soumet le libellé à
  la garde de propriété — une contre-passation y est refusée `IS_A_REVERSAL`, comme au `PUT`. Le code suit l'AC-3
  (choix C-82-2a-dev-6) ; la phrase est laissée telle quelle, la question Q-82-2a-dev-1 reste ouverte pour le
  mainteneur.)*
- **La fonction de dépôt** (C-82-2-15) : 81-4b branche `controler_lignes` en ligne dans `create_in_tx_inner` et
  `update_in_tx`. Cette story l'**extrait**, sans changement de comportement de ces deux appelants (leurs tests de 81-4b
  restent verts sans retouche d'assertion), en une fonction de `repositories/journal_entries.rs` (nom à fixer à T0,
  p. ex. `controler_tva_in_tx`) qui prend la transaction, la société, la date de l'écriture, les lignes **sous une forme
  que les deux sources fournissent** (ligne à enregistrer ou ligne lue en base : rang, débit, crédit, `vat`, compte) et
  `codes_avant`, lit les rôle et type des comptes, les codes (`find_by_id_for_company`, non verrouillante), le réglage
  (`status_at_on`) et les taux par catégorie (une lecture par catégorie), appelle `vat_lines::controler_lignes` et rend les
  avertissements ou `DbError::VatLineRefused`. **Les rôle et type des comptes lui sont passés** (table
  `account_id → (rôle, type)`), elle ne les lit pas *(validation P2, qui corrige la P1)* : au `POST` et au `PUT`, la table
  vient de `validate_lines_accounts_in_tx` étendue par 81-4b (`journal_entries.rs:269`) ; **le geste ne passe jamais
  par `validate_lines_accounts_in_tx`**, qui refuse un compte archivé, absent ou non imputable
  (`DbError::InactiveOrInvalidAccounts`, `:298-300`) et un compte miroir (47-1) — refus d'écrivain de lignes neuves, sans
  objet pour un geste qui ne change aucun compte : le recodage d'une écriture passée sur un compte archivé depuis, cas
  courant du recodage historique (82-3), serait refusé. Le geste lit le rôle et le type des comptes de ses lignes par une
  lecture **sans refus de validité** (portée par la société). *(Validation P3, M1, recyclage de P2 : la lecture n'avait
  ni verrou ni rang.)* Cette lecture se fait **au pas 7**, juste après `freeze_bounds_in_tx` (qui ne rend ni rôle ni type :
  `FreezeBounds` = `(id, numéro, bornes)`), **seulement quand le déclencheur est vrai**, en `LOCK IN SHARE MODE`, comptes
  par `id` croissant (même verrou et même ordre que les bornes de gel, comme 81-4b le pose pour `validate_lines_accounts_in_tx`
  : un retypage ou un changement de rôle concurrent d'un compte se sérialise avec le recodage). *(Validation P4, M1 :
  DRY.)* Elle **n'écrit pas une seconde requête** : le symétrique existe, `accounts::lock_types_by_ids_in_tx`
  (`crates/kesh-db/src/repositories/accounts.rs:547` : `SELECT id, account_type … FORCE INDEX (PRIMARY) WHERE company_id = ?
  AND id IN (…) ORDER BY id LOCK IN SHARE MODE`, portée par la société, sans refus de validité) ; **une seule requête**,
  étendue à `role` et paramétrée par `Lecture`, qui garde son `FORCE INDEX (PRIMARY)` (il borne le verrou aux lignes
  visées ; sans lui, un verrou d'intervalle sur l'index de société bloquerait la création d'un compte, doc de
  `:527-541`). *(Validation P5, M1, C-82-2-28 : la forme est écrite ici, non laissée au T0.)* Elle prend une
  **connexion** (`&mut sqlx::MySqlConnection`, comme `freeze_bounds_in_tx` : une transaction s'y déréférence, et la
  lecture `Conseil` de 82-3b n'ouvre pas de transaction pour elle) ; `lock_types_by_ids_in_tx` **garde son nom, sa
  signature et son retour** (`Vec<(i64, String)>`) et devient le mince appelant de cette requête commune sous
  `Lecture::Verrouillante` : **ses appelants** (`create_opening_entry`, `journal_entries.rs:1198`, seul appelant de
  production ; et les tests de `crates/kesh-db/tests/opening_balances_repository.rs`, `:305` et `:328`) **ne bougent
  pas** *(validation P7, L1 : le fichier de tests était cité comme appelant)*. ⚠️ **Une garde épingle cette fonction** :
  `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs` exige que les *littéraux du corps* de
  `lock_types_by_ids_in_tx` portent `FORCE INDEX (PRIMARY)`, `ORDER BY id` et `LOCK IN SHARE MODE`
  (`la_requete_epingle_index_ordre_et_verrou`, avec sa sonde de portée
  `sonde_negative_l_extracteur_est_borne_a_la_fonction`), et que l'appel textuel
  `super::accounts::lock_types_by_ids_in_tx(&mut tx, company_id, &account_ids).await?` reste unique et au niveau du corps
  de `create_opening_entry` (#1657) : déplacer le SQL dans la requête commune la rougit. T0 **fait suivre la garde dans
  le même commit** et ne l'affaiblit pas. *(Validation P6, M1 : la P5 disait « la constante `LECTURE` de ses deux tests
  de requête vise la requête commune » ; or `LECTURE` sert aussi à dix autres occurrences du fichier — appelants, sondes,
  ordre et niveau de l'appel dans `create_opening_entry`, lignes 77 à 315 — et la retargeter rougirait ces tests, ou,
  appel renommé en conséquence, les ferait garder la requête commune au lieu de l'appel épinglé par #1657.)* La forme :
  une **constante neuve** (p. ex. `REQUETE`, le nom de la requête commune) remplace `LECTURE` dans les **deux seuls**
  tests de requête, `la_requete_epingle_index_ordre_et_verrou` (`:138`) et la dernière assertion de
  `sonde_negative_l_extracteur_est_borne_a_la_fonction` (`:168`) ; les trois motifs restent des **littéraux du corps**
  de la requête commune (`LOCK IN SHARE MODE` écrit dans le bras `Lecture::Verrouillante` d'un `match` de ce corps, non
  rendu par une fonction d'aide, que l'extracteur borné à la fonction ne verrait pas) ; `LECTURE` reste
  `"lock_types_by_ids_in_tx"` pour tous les autres tests, dont l'appel de `create_opening_entry` et ses sondes,
  inchangés. ⚠️ **Cette retouche seule affaiblit la garde** *(validation P7, M1)* : le SQL ayant quitté le corps de
  `lock_types_by_ids_in_tx`, plus rien n'épingle que **cette fonction délègue sous `Lecture::Verrouillante`** ni que
  **le bras `Verrouillante` est celui qui porte `LOCK IN SHARE MODE`** ; passer le mince appelant à `Lecture::Conseil`
  (ou permuter les deux bras) compilerait, laisserait verts les tests de requête (le motif reste un littéral du corps) et
  l'appel de `create_opening_entry` (le nom est appelé), et ferait lire les types **sans verrou** — le défaut même que
  la 53-3 ferme (#513, #669). Deux tests **neufs**, dans le même fichier et le même commit, sur le patron des existants
  (`corps_masque`, `litteraux_de`, `decouper`) : (a) `lock_types_by_ids_in_tx_delegue_sous_verrou` — dans le corps masqué
  de `lock_types_by_ids_in_tx` (source `accounts.rs`), l'appel de la requête commune (`REQUETE(`, avec la frontière
  d'identifiant de `appelants`) est **unique**, `Lecture::Verrouillante` y figure et `Lecture::Conseil` n'y figure pas ;
  (b) `le_bras_verrouillant_porte_le_verrou` — dans le corps de la requête commune, le littéral qui contient `LOCK IN
  SHARE MODE` est précédé, dans le corps masqué, du **jeton `Lecture::`** `Lecture::Verrouillante` (le dernier avant lui),
  jamais de `Lecture::Conseil` ; les deux exigent donc des chemins `Lecture::…` écrits en entier, sans `use Lecture::*`
  (limite écrite, avec l'alias, l'appel conditionnel et, pour (a), un `Lecture::Verrouillante` écrit dans le corps hors de l'argument de l'appel, que le test ne lie pas à lui *(validation P8, L1)*). Sondes négatives sur une copie du texte réel, transformation
  vérifiée effective (`assert_ne!`) : pour (a), `Lecture::Verrouillante` réécrit en `Lecture::Conseil` **dans le seul
  intervalle du corps** de `lock_types_by_ids_in_tx` (positions rendues par `fonctions`, le masque a la longueur du
  source ; `Lecture::Verrouillante` figure aussi ailleurs dans le fichier, d'où le remplacement par intervalle) ; pour (b),
  les deux noms de bras permutés dans le corps de la requête commune ; chacune doit faire rougir son test. La requête commune (nom fixé à T0, p. ex. `accounts::roles_types_by_ids`) est **`pub(crate)`**, comme
  `freeze_bounds_in_tx` : elle prend `Lecture` (`pub(crate)`), et une fonction `pub` lèverait `private_interfaces`. Le
  rôle et le type se parsent en types de `kesh-core` dans `lire_roles_types_in_tx`, qui n'est appelée **que quand le
  contrôle court**, une valeur inconnue rendant `DbError::Invariant` sur une écriture codée, jamais un refus (81-4b,
  AC-2) ; un compte d'une ligne absent du résultat rend aussi `DbError::Invariant`. Test : recoder une ligne d'une
  écriture dont le compte a été archivé depuis passe (et le `PUT` de la même écriture reste refusé, comportement
  inchangé). Si 81-4b a déjà livré une telle fonction au moment du développement, T0 la réemploie et ce point se réduit
  à la liste des appelants (DRY).
- **Conversion « lignes en base → `LigneACoder` »** *(validation P3, M2 : 82-3b la consomme, la fiche ne la nommait pas)* :
  `line_attributes::lignes_a_coder(lines: &[JournalEntryLine], comptes: &HashMap<i64, (Option<AccountRole>,
  AccountType)>) -> Vec<LigneACoder>` *(validation P4 : `accounts.role` est nullable, `LigneACoder.role` est un
  `Option<AccountRole>`, 81-4b ligne 97 de sa fiche)* (`pub`, même module que `apply_in_tx`, fonction pure, types de `kesh-core`), rang = `line_order`,
  `debit`, `credit`, `vat` (`JournalEntryLine::vat()`), rôle et type du compte ; et la fonction de dépôt extraite
  `controler_tva_in_tx(tx, company_id, entry_date, lignes: &[LigneACoder], codes_avant: &HashSet<i64>) ->
  Result<Vec<AvertissementTva>, DbError>` (noms confirmés à T0 ; elle reçoit des `LigneACoder`, la table des comptes
  étant déjà convertie par l'appelant : au `POST`/`PUT` à partir de `validate_lines_accounts_in_tx`, au geste et à l'aperçu
  de 82-3b par la lecture ci-dessus, `line_attributes::lire_roles_types_in_tx(conn: &mut sqlx::MySqlConnection, company_id,
  account_ids, lecture: Lecture) -> Result<HashMap<i64, (Option<AccountRole>, AccountType)>, DbError>` *(validation P5,
  L1 : dans `line_attributes`, nom que 82-3b cite ; `pub(crate)`, car `Lecture` l'est — une fonction `pub` à paramètre
  `pub(crate)` lève `private_interfaces`, que `clippy -D warnings` refuse ; ses appelants, `apply_in_tx` et les fonctions
  de dépôt de 82-3b, sont dans `kesh-db` ; si T0 trouve un appelant de `kesh-api`, `Lecture` devient `pub`, au même
  commit)*, qui parse les colonnes de la requête commune ci-dessus). *(Validation P4, demande de la P2 de 82-3b.)* `lecture` reprend l'énumération de l'Epic 88
  (`journal_entries::Lecture`, `pub(crate)`, celle de `freeze_bounds_in_tx`) : `Lecture::Verrouillante` → `LOCK IN
  SHARE MODE`, que le geste passe toujours (pas 7) ; `Lecture::Conseil` → lecture simple, pour la liste et l'aperçu de
  82-3b, qui n'écrivent pas et ne doivent pas tenir les comptes en partagé (ils bloqueraient la pose d'un gel de compte,
  qui les prend `FOR UPDATE`). Test de dépôt : sous `Conseil`, une transaction concurrente prend le compte `FOR UPDATE`
  sans attendre ; sous `Verrouillante`, elle attend.
  Le déclencheur est `pub fn tva_changee(avant: &[JournalEntryLine], changes: &[LineAttributesChange]) -> bool`. 82-3b
  lit à blanc avec ces trois fonctions sans écrire.
- **Appel** : sur **toutes les lignes** de l'écriture après modification (celles de la requête appliquées par-dessus les
  lignes lues sous les verrous du pas 2), à la **date de l'écriture**, `codes_avant` = les `vat_code_id` des lignes
  **avant** la modification (exception du rang 2 : un code devenu inactif qui était déjà sur l'écriture reste admis,
  C-4-15). Refus → `400` du code de 81-4b (`VAT_CODE_NOT_FOUND` … `VAT_TAX_LINE_WITHOUT_BASE`), `details.line` = **rang de
  la ligne dans l'écriture** (`line_order`, 1-based), non dans `lines` de la requête — écrit à `docs/api-external.md` ;
  rien n'est écrit. Les avertissements (`VAT_AMOUNT_DEVIATION`, `VAT_RATE_MISSING_AT_DATE`) sont rendus dans `warnings`
  et écrits à l'audit (AC-8).
- **Aucune lecture neuve** quand le déclencheur est faux (requête de libellé ou de projet, ou rien à faire) — test
  structurel : le déclencheur est une fonction nommée, testée sur ses branches (TVA changée / libellé seul / retrait de
  tous les codes / contre-passation), et c'est elle seule qui ouvre les lectures du réglage, des codes, des comptes et
  des taux.
- **Tests** : un refus par famille (code d'une autre société, code non valide pour la méthode à la date, `tax` hors compte
  de TVA, groupe à deux codes, `tax` sans base — l'écriture entière jugée : retirer la `base` d'un groupe dont la `tax`
  reste), **un refus par méthode et statut** (ligne `tax` en méthode TDFN et en taux forfaitaire, `VAT_TAX_LINE_NOT_ALLOWED` ;
  date non assujettie, rang 3, avec `reason` `not_registered` et `year_not_set`), un rôle différé
  (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, refus de forme), un avertissement, l'exception du rang 2, la contre-passation
  recodée, une écriture issue de la scission (la ligne non déductible, sans attribut, reste intacte ; recoder le groupe
  garde l'écart nul).

**AC-7 — Écriture en place.** Pour chaque ligne qui change : `UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = ?,
vat_group = ?, vat_base_amount = ?, project_id = ? WHERE id = ? AND entry_id = ?` (les quatre colonnes de TVA écrites
**ensemble**, `NULL` ensemble au retrait : `chk_jel_vat_all_or_none`), `rows_affected` contrôlé (1, sinon
`DbError::Invariant`) ; `UPDATE journal_entries SET description = ?, version = version + 1, updated_at = CURRENT_TIMESTAMP(3)
WHERE id = ? AND company_id = ?` **une fois par écriture qui change**. Rien d'autre ne change : test d'égalité, avant et
après, des `id`, `line_order`, `account_id`, `debit`, `credit`, colonnes en devise, `lettering_key`, `lettering_origin`
de chaque ligne, et de `entry_date`, `journal`, `entry_number`, `fiscal_year_id` de l'écriture. Le libellé seul
incrémente la `version` (comme un `PUT`).

**AC-8 — Audit.** Une entrée `journal_entry.line_attributes_changed` par écriture qui change, entité `journal_entry`,
par l'**acteur** (la clé d'API quand il y en a une, `NewAuditLogEntry::par`), **avant le `COMMIT`** (un échec de la trace
fait échouer le geste) ; `details_json = { "before": …, "after": …, "closedPeriodsAcknowledged": bool,
"vatWarnings"?: [ … ] }` — `before` / `after` par `entry_snapshot_json` (`journal_entries.rs:1516`, l'instantané du
`PUT`, qui porte `vat` par ligne depuis 81-4a), `vatWarnings` à la racine seulement s'il en est (forme de 81-4b, AC-5).
Le libellé d'action entre dans `kesh-api/src/audit_labels.rs` (liste des actions, patron `invoice.project_reassigned`,
`:163`) et les quatre catalogues (garde `audit_label_registry.rs`).

**AC-9 — Le lot : la fonction de dépôt.** Module neuf `crates/kesh-db/src/repositories/line_attributes.rs` (C-82-2-2) :

- `apply_in_tx(tx, ctx: &Ctx { company_id, acteur, may_acknowledge, acknowledge, books_locked_through }, changes: &[EntryAttributesChange])
  -> Result<Vec<AppliedEntry>, LineAttributesError>` ; `EntryAttributesChange { entry_id, version, description:
  Option<String>, lines: Vec<LineAttributesChange { line_id, vat: Change<LineVat>, project_id: Change<i64> }> }`
  (`Change` à trois états `Unchanged` / `Clear` / `Set`, patron `DefaultVatCodeChange` de 81-4a) ; `AppliedEntry { entry,
  lines, warnings, changed: bool }`.
- L'**appelant** ouvre la transaction, prend la sentinelle (pas 1) **une fois** par `lock_company_sentinel_in_tx` et passe la borne qu'elle rend (`Ctx.books_locked_through` : la fonction ne la relit pas, et ne peut pas la lire sous verrou sans reprendre la sentinelle), puis fait le `COMMIT` ; la fonction trie les écritures par
  `id`, verrouille, juge et écrit selon l'AC-3 ; un refus **nomme l'écriture** (`LineAttributesError { entry_id, error:
  DbError }`) pour que 82-3 puisse le présenter par écriture. L'accusé et son exposition se jugent **sur les écritures de
  l'appel** (une seule réponse 403/409 pour l'appel, `entryCount` = écritures exposées qui changeraient).
- **Le contrat que 82-3 et 82-4 consomment** *(validation P2 : la fiche disait « un refus annule tout le lot », quand
  82-3b prévoit « une transaction, un point de sauvegarde par écriture »)* — la fonction garantit, **par appel** :
  (a) **rien d'écrit sur un refus** (aucun `UPDATE` ni audit avant le pas 10 ; une erreur pendant le pas 10 —
  `Invariant`, base — laisse la transaction dans un état que **l'appelant** annule, par `ROLLBACK` ou
  `ROLLBACK TO SAVEPOINT`) ; (b) le jugement de **toutes** les écritures de l'appel, ou le premier refus dans l'ordre des
  `id`. **Ce qu'en fait le refus est le choix de l'appelant** : tout-ou-rien (un appel pour le lot, la transaction
  annulée) ou `{ accepted, failed }` (un appel **par écriture**, chacun dans son point de sauvegarde, la sentinelle prise
  une fois avant le premier). Dans le second cas, l'appelant passe les écritures **par `id` croissant** (ordre des verrous
  d'écriture du patron) ; les exercices, verrouillés alors écriture par écriture, ne suivent plus l'ordre global des
  `start_date` : cycle possible avec une clôture, borné par le rejeu du lot entier (`retry_with`), à écrire dans le
  doc-comment ; l'accusé se juge alors par écriture, et l'appelant décide s'il le demande une fois pour le lot. Aucun
  « à blanc » n'est offert ici : un aperçu (82-3b) appelle la fonction dans un point de sauvegarde qu'il annule, ou lit
  `edit_permission` et la fonction de contrôle de TVA (AC-6) sans écrire. Test de dépôt : deux appels dans deux points de
  sauvegarde, le second refusé et annulé, le premier écrit et audité.
- La route de cette story l'appelle avec **une** écriture. **82-3 ouvre sa propre route de lot** (forme, borne du lot,
  aperçu, présentation `{ accepted, failed }` ou tout-ou-rien) et appelle la même fonction : la borne du lot est l'affaire
  de 82-3 (C-82-2-2).
- **L'enveloppe de la route** *(validation P1 : `retry_on_deadlock` ne rejoue qu'une closure qui rend `Result<_, DbError>`, et `apply_in_tx` rend une `LineAttributesError`)* : `line_attributes::apply_one(pool, acteur, may_acknowledge, company_id, change, acknowledge) -> Result<AppliedEntry, DbError>` ouvre la transaction, prend la sentinelle, appelle `apply_in_tx` avec **une** écriture, **commit** et déballe `LineAttributesError.error` ; c'est ce que la route passe à `kesh_db::retry::retry_on_deadlock("journal_entries::patch_line_attributes", …)` (patron `reassign_invoice`). Le lot de 82-3b (C-82-3b-6) n'emploie **pas** `retry_with` sur `apply_in_tx` : il l'appelle une écriture à la fois, chacune dans son point de sauvegarde, reconnaît l'interblocage (`is_deadlock_error(&e.error)`) **avant** tout `ROLLBACK TO SAVEPOINT` et rejoue le **lot entier** par `retry_app_on_deadlock` *(validation P3, LOW : alignement sur 82-3b)*. `retry_with` reste l'outil d'un appelant tout-ou-rien sur un appel à plusieurs écritures, avec ce même prédicat.
- Doc-comment : patron, ordre, cycles, ce que la fonction ne juge pas (montants, date, comptes).

**AC-10 — Inventaires, registres, documentation.**
- **Inventaire clos des écrivains** (`crates/kesh-api/tests/journal_frozen_inventory.rs`, 88-1b, AC-10)
  *(validation P2 : la fiche demandait à la fois `Gardee` pour toute fonction qui porte un `UPDATE` et des SQL logés dans
  une fonction privée sans garde propre, qui est par définition `GardeeParAppelants`)* : les deux `UPDATE` vivent dans
  **une** fonction privée de `line_attributes.rs` (nom à fixer, p. ex. `write_attributes_in_tx`), inscrite au `REGISTRE`
  en `Statut::GardeeParAppelants("apply_in_tx, qui appelle edit_permission sur VatAttributes / OtherAttributes, faits
  par entry_gel_facts_in_tx, avant elle (82-2a AC-4)")`. Un **inventaire par appelant (d)** s'ajoute au test, patron de
  l'inventaire (c) (`APPELANTS_REAFFECTATION`) : la liste close des appelants de cette fonction (`apply_in_tx` seul), diff
  dans les deux sens, et pour chacun un appel textuel `edit_permission(` **avant** l'appel de la fonction d'écriture, dans
  le corps même de l'appelant (texte masqué, comme `reassignment_callers_call_the_freeze_guard_first` le fait pour
  `refuse_if_frozen(`) — d'où la règle : `apply_in_tx` appelle `edit_permission` **elle-même**, non par une fonction
  d'aide intermédiaire que le test ne verrait pas. L'assertion anti-muet de l'inventaire (`sites.len()`, 14 sur `epic/tva-8-gels`, et son ensemble `extraits`) se recompte à T0 : la fonction d'écriture ajoute deux sites (`UPDATE journal_entries`, `UPDATE journal_entry_lines`) *(validation P3, LOW)* ; ⚠️ *(validation P4)* l'analyseur voit
  aussi un littéral de message qui porte le verbe et la table (précédent du quatorzième site : l'invariant « … après INSERT
  journal_entries » de `create_in_tx_inner`) — les messages d'`Invariant` de la fonction d'écriture (`rows_affected`,
  AC-7) ne citent pas le SQL, ou le décompte les compte. Le test « les détecteurs sur des cas construits » gagne un cas
  (appelant sans `edit_permission(` → rouge). Un test de dépôt prouve que la garde **s'exécute** (gel complet →
  `ACCOUNT_FROZEN`, rien d'écrit). `entry_snapshot_json` (`journal_entries.rs:1516`, privée) passe `pub(crate)`.
- **Registre des routes** (`audit_route_registry.rs`) : `("patch", "journal_entries::patch_line_attributes", Traced,
  Rejouee)` (nom du handler à confirmer ; patron `:675`) ; le handler appelle `retry_on_deadlock`.
- `admin_pat_denied_e2e.rs` : **aucune entrée** (route du Comptable, non d'administration) — vérifié à la revue ;
  `dates_recues_garde.rs` : aucun champ daté reçu.
- **Multi-société** : société de l'utilisateur ; écriture, lignes, codes (rang 1 de 81-4b), projets, comptes, tous portés
  par la société ; test d'isolation (écriture et code d'une autre société → `404` et `400 VAT_CODE_NOT_FOUND`).
- **`docs/api-external.md`** : section « Modifier les attributs d'une écriture — `PATCH
  /api/v1/journal-entries/{id}/line-attributes` » (corps, sémantique absent / `null` / valeur, ce qui ne change pas,
  table des gels et de l'accusé, les **deux sens de `details.line`** de l'AC-1 — rang dans `lines` de la requête pour
  les refus de forme, rang dans l'écriture (`lineOrder`) pour les refus de contrôle de TVA et pour `warnings[].line` —, `warnings`, rien à faire) ;
  tableau des codes d'erreur (§ 10) : les deux codes neufs (le refus d'un `lineId` étranger est un `400
  VALIDATION_ERROR`, sans code neuf) ; paragraphe « Interblocages » (`:1948`) : la route s'ajoute
  à la liste des routes rejouées ; « *(Depuis la v<release>.)* » écrit à la release.
- **Serveur MCP** : inchangé — il est en lecture seule et ne rend ni les motifs de blocage ni l'accusé
  (`mcp/outils/ecritures.rs:1-7`) ; aucun outil d'écriture (C-82-2-12).

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances avant de commencer** (aucune ligne de code avant) : 81-4a et 81-4b fusionnées
  dans la branche (colonnes, `LineVat`, `VatLineRequest` et sa fonction d'analyse, `controler_lignes` et le branchement
  à extraire (AC-6), `vat_warnings`, `vatWarnings` d'audit, `line_snapshot_json`) ; Epic 88 fusionné (`freezes.rs` : `Gesture`,
  `edit_permission`, `gels_from_facts`, `GelFacts` ; `accounts::freeze_bounds_in_tx`, `freeze_refusal` ;
  `project_reassignment::refuse_if_frozen`, `LockedLine.account_id`, `journal_entries::refusal_of` ;
  `journal_frozen_inventory.rs` et son inventaire (c)) ; la fiche de 82-3b (contrat de l'AC-9). Relire les lignes citées de cette fiche (elles ont bougé avec ces fusions) et la règle « libellé non
  vide ». Écarts au Change Log, ligne lue citée. Si l'Epic 88 manque : **attendre** (C-82-0-1).
- [x] **T1 — Dépôt** (AC-3, AC-4, AC-7, AC-9) : tests de dépôt rouges d'abord (ordre des refus, rien d'écrit sur refus,
  table des gels case par case, appel à deux écritures dont la seconde refusée → rien d'écrit et `entry_id` nommé, deux
  appels dans deux points de sauvegarde (AC-9), écriture absente → `404`, accusé sous exercice clos et verrou à la fois
  (`fiscalYears` et `lockedThrough` remplis), égalité des colonnes non touchées) ; `entry_gel_facts_in_tx` et la réécriture de `period_exposure_in_tx` sur elle (tests 36-16a
  verts sans retouche) ; `line_attributes::apply_in_tx` ; variantes `DbError` (AC-5).
- [x] **T2 — Contrôles de TVA** (AC-6) : **extraction** du branchement de 81-4b en une fonction de dépôt unique (ses
  tests de 81-4b verts sans retouche), déclencheur nommé et testé, `codes_avant`, lecture du rôle et du type des comptes
  de lignes en base **sans refus de validité** (C-82-2-19), bâtie sur la requête de `accounts::lock_types_by_ids_in_tx`
  étendue à `role` et à `Lecture` (AC-6, DRY, C-82-2-28), **avec la garde `opening_types_sous_verrou_lexical.rs`
  suivie dans le même commit** (constante neuve pour les deux tests de requête, **deux tests neufs** de délégation sous
  verrou et de bras verrouillant, avec leurs sondes : AC-6), tests (dont contre-passation recodée, TDFN, taux forfaitaire,
  non assujetti, compte archivé depuis).
- [x] **T3 — Route et erreurs** (AC-1, AC-2, AC-5) : handler rejoué, analyse du corps (fonction d'analyse de `vat` et
  règle du libellé partagées avec `parse_entry_body`), `closed_period_response` généralisée, réponses ; tests e2e
  (`crates/kesh-api/tests/journal_entry_line_attributes_e2e.rs`) : rôles et clés, multi-société, chaque refus, rien à
  faire, accusé (Admin session, Admin par clé → 403, Comptable → 403).
- [x] **T4 — Audit et registres** (AC-8, AC-10) : `audit_labels.rs`, `audit_route_registry.rs`,
  `journal_frozen_inventory.rs`, Pattern 5, `docs/api-external.md`.
- [x] **T7 — Gates** : par story, nextest (gate complet : la story touche des dépôts de `kesh-db`, ciblage interdit en
  boucle), frontend (`lint-i18n-ownership`, `test:unit` : catalogues et gardes i18n touchés) ; `gate-ci` et E2E complet
  à la fin de l'epic. Base de gate remise à zéro avant tout gate complet. Propagation : après chaque correctif,
  greper le symptôme (`line-attributes`, `LINE_ATTRIBUTES_`, `line_attributes_changed`, `closed_period_response`) sur
  code, fiche, i18n (quatre locales) et `docs/api-external.md`.

## Dev Notes

### L'existant, lu au code (branche de l'epic, `4b904e8f6`)

- **Patron** `crates/kesh-db/src/repositories/project_reassignment.rs` (670 lignes) : doc du module et ordre des
  verrous `:1-50` ; `LockedEntry` `:64`, `LockedLine` `:72` (sans `account_id` ici ; 88-1b l'ajoute) ;
  `lock_company_sentinel_in_tx` `:93` ; `entry_ids_in_tx` `:122` ; `lock_entries_and_lines_in_tx` `:149` (message
  d'invariant propre à la réaffectation : à rendre neutre ou paramétrer si la fonction est réemployée) ;
  `entries_that_change` `:210` ; `period_exposure_in_tx` `:238-330` (réserve P2-1 #1218 sur les exercices
  intermédiaires, `:280-292`, héritée) ; `refuse_if_exposed` `:336` ; `reassign_lines_in_tx` `:358` (toutes les lignes
  d'une écriture : **ne convient pas** au geste, qui écrit ligne par ligne) ; `reassign_invoice` `:423`.
  Route : `crates/kesh-api/src/routes/invoices.rs:1471-1534` (`ReassignProjectRequest`, `may_acknowledge`,
  `retry_on_deadlock`) ; montage `crates/kesh-api/src/lib.rs:944`.
- **Écritures** `crates/kesh-db/src/repositories/journal_entries.rs` : `modification_guard` `:1629`,
  `modification_refusal` `:1677`, `modification_blocker` `:1777` (88-2 le remplace par `modification_state`) ; `update`
  `:1997`, `update_in_tx` `:2020` (verrou de l'écriture `:2033-2043`, projets 1-bis `:2052-2073`, exercices `:2077-2094`,
  borne lue ordinairement `:2096-2103`, `DELETE` des lignes `:2224`) ; `entry_snapshot_json` `:1516`,
  `line_snapshot_json` `:1532` ; `has_revaluation_line` `:139` ; `lines_of_entry_sql` `:119`.
- **Entité** `JournalEntryLine` `crates/kesh-db/src/entities/journal_entry.rs:152-188` : **aucun libellé de ligne** (d'où
  C-82-2-1).
- **Route des écritures** `crates/kesh-api/src/routes/journal_entries.rs` : `JournalEntryLineResponse` `:173` (porte
  `id`) ; `MAX_DESCRIPTION_LEN` `:499` ; `parse_entry_body` `:667` ; `update_journal_entry` `:1179` (rejeu `:1195`).
- **Erreurs** : `ClosedPeriodExposure` `crates/kesh-db/src/errors.rs:1398` ; `closed_period_response`
  `crates/kesh-api/src/errors.rs:2121` ; bras 36-16a `:7063-7068` ; `present_or_null`
  `crates/kesh-api/src/routes/accounts.rs:207` (`:213` sur la branche de 81-4a ; désérialiseur « absent / `null` / valeur », à réemployer ou à déplacer
  dans un module commun plutôt que recopier).
- **Registres** : `crates/kesh-api/tests/audit_route_registry.rs:675` (ligne 36-16a) ; `audit_labels.rs:163` ;
  Pattern 5 `docs/MULTI-TENANT-SCOPING-PATTERNS.md:330` ; interblocages `docs/api-external.md:1948`, codes 36-16a `:1824`.
- **Epic 88** (branche `epic/tva-8-gels`) : `crates/kesh-core/src/accounting/freezes.rs` (table `verdict_of` `:341` :
  exercice clos → TVA refusée, autres attributs accusé ; verrou → accusé ; gel des montants → permis ; gel complet →
  refusé) ; `accounts.rs:4429`, `:4475`, `:4498` ; `project_reassignment.rs:235` ; `journal_frozen_inventory.rs`
  (`REGISTRE`). ⚠️ `classify_update` (`freezes.rs:562`) ne connaît pas encore `VatAttributes` (« s'y ajoutera à
  l'intégration de TVA-1.4 ») : c'est le **`PUT`**, non ce geste (Q-82-2-2).

### Pièges

- **Lu à la validation P1, pour T0** : `journal_entries::refusal_of(gel, attempted)` (88-2, `pub(crate)`) traduit déjà un
  `Gel` en `DbError` ; `Lecture` et `freeze_bounds_in_tx` sont `pub(crate)` sur la branche de l'Epic 88 ; `present_or_null`
  (`routes/accounts.rs:207`) est **privée** : à déplacer dans un module commun ; `entry_snapshot_json` est privée ; la
  validation du libellé « non vide » est dans `kesh-core` (`balance.rs:183`), la route la partage sans modifier `kesh-core` ;
  `LockedEntry` ne porte pas la `version` (à ajouter si `lock_entries_and_lines_in_tx` est étendue) ; la contre-passation
  copie ses attributs sans contrôle (C-4-10), le geste, lui, les contrôle quand il les change (AC-6).
- **Vocabulaire (garde G25 de `textes_coherents.rs`, validation P3)** : « projet » est interdit dans la valeur des
  quatre catalogues, `api-external.md` et les manuels : écrire « compte analytique » dans les messages, la section de
  l'API et les notes de version (le nom du champ `projectId` reste). Le libellé d'audit s'écrit « Attributs de ligne
  modifiés », sans le mot.
- **Verrou des lignes sans jointure** : l'extension de `lock_entries_and_lines_in_tx` ne lit que `journal_entry_lines`
  (`LINE_FROM` joint `accounts` : sous `FOR UPDATE` il verrouillerait les comptes, `journal_entries.rs:112`) ; la
  relecture de la réponse emploie `lines_of_entry_sql()`.
- **Messages de refus du corps** : `description: null`, un libellé vide et un libellé trop long disent `description`
  dans le message du geste, par le préfixe `description : ` posé sur le message partagé (AC-1, C-82-2-27 ; le message de
  `map_core_error` ne nomme pas le champ, et celui du `PUT` ne change pas) ; un nom de champ étranger cité est tronqué à
  64 caractères.
- **Pattern 5** (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`) est rédigé en anglais : la ligne ajoutée l'est aussi.
- **Ne pas recoder les gels** : aucune comparaison de dates de verrou ni de statut d'exercice hors `gels_from_facts` /
  `edit_permission` ; les faits se lisent, la décision ne s'écrit pas.
- **Lecture des bornes avant décision** : `books_locked_through` est lue **sous la sentinelle** (patron), non
  ordinairement comme au `PUT`.
- **`rows_affected`** : MariaDB compte les lignes *changées* ; une ligne réécrite à l'identique rend 0 — le « rien à
  faire » ligne par ligne doit exclure ces lignes de l'`UPDATE` (ou le contrôle compter les lignes *trouvées*, option
  `CLIENT_FOUND_ROWS` non posée : relire à T0).
- **`baseAmount`** se compare en valeur (`Decimal`), non en chaîne.
- **Un `PUT` ultérieur** d'un client qui ne connaît pas `vat` retire les codes posés par ce geste (81-4a C-4a-p3-2) :
  écrit à `docs/api-external.md`, déjà dit par 81-4a.
- **Une seule source de l'accusé** : `entryCount` et `fiscalYears` viennent des gels, non d'un second calcul.

### Notes de projet

- Langue : messages et manuel en français ; libellés i18n en quatre locales.
- Revue de code : le prompt de chaque passe nomme `docs/api-external.md`, le contrat de l'AC-9 et l'inventaire des
  écrivains ; passes complètes en rotation de modèles, passe ciblée en fin de boucle ; une boucle ne se clôt que sur une
  passe sans finding au-dessus de LOW.

### References

- Conception § 1.3, § 7.2, § 7.3, § 8, § 9.2, § 11 (risques 5, 8), § 12 TVA-2.2.
- Fiches : mère 82-2 ; sœur 82-2b (écran) ; 82-3 (82-3b, contrat de l'AC-9) ; 81-4a
  (`story/tva1-4a-ligne-codee-schema`, AC-1, AC-3, AC-5, AC-7), 81-4b (AC-1 à AC-5) ;
  88-1b (AC-2, AC-3, AC-10), 88-2 (AC-1, AC-1 bis, AC-4, AC-5, AC-6) ; 36-16a (patron).
- Registre de l'epic : C-82-0-1, Q-82-0-2.

## Notes de version

*Ajout, sans migration.* **Modifier les attributs d'une écriture sans la réécrire** : le code TVA, le rôle, le groupe et
la base déclarée d'une ligne, son compte analytique, et le libellé de l'écriture se corrigent sans toucher aux montants, aux
comptes ni à la date — sur une écriture gelée en montants, et, pour un Administrateur qui le confirme, sur une écriture
d'une période verrouillée (attributs TVA et autres) ou d'un exercice clos (libellé et compte analytique seulement). Les contrôles
de TVA s'appliquent à l'écriture modifiée ; l'audit garde l'avant et l'après. API : `PATCH
/api/v1/journal-entries/{id}/line-attributes` (clés `read-write`), codes neufs `LINE_ATTRIBUTES_CLOSED_PERIOD` (409) et
`LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY` (403). *(Le bouton de la fiche d'écriture est à 82-2b ; les deux notes
s'assemblent à la release.)*

## Choix autonomes et questions produit

Les choix communs **C-82-2-1 à C-82-2-16** et les questions **Q-82-2-1 à Q-82-2-5** sont à la fiche mère
(`82-2-attributs-de-ligne.md`) et valent pour cette fille. C-82-2-9 (l'écran dans la story) est remplacé par le
découpage (C-82-0-4) ; C-82-2-15 (extraction de la fonction de contrôle de TVA) reste **dans cette fille**.

### Choix

- **C-82-2-17** *(validation P2)* — **Ordre : les gels avant les contrôles de TVA** (pas 8 puis 9), quand le `PUT` de
  81-4b place les contrôles de TVA **avant** le verrou de période. Contexte : le patron de la conception (36-16a, § 7.3)
  juge les gels d'abord ; un recodage refusé par un exercice clos n'a pas à afficher d'abord un défaut de code qu'il ne
  pourrait de toute façon pas corriger. Alternative : l'ordre du `PUT` (cohérence entre les deux chemins). Réversible :
  l'ordre se teste (test d'ordre : exercice clos et code invalide → `400 FISCAL_YEAR_CLOSED`).
- **C-82-2-18** *(validation P2)* — **Contrat de la fonction de dépôt par appel** : rien d'écrit sur un refus, et le
  sort du refus (tout-ou-rien, ou point de sauvegarde par écriture) est le choix de l'appelant (AC-9). Contexte : 82-3b
  prévoit un point de sauvegarde par écriture, la fiche disait « un refus annule tout le lot ». Alternative : imposer le
  tout-ou-rien (82-3b réécrirait son design) ou porter les points de sauvegarde dans la fonction (elle déciderait de la
  présentation d'un lot, que C-82-2-2 laisse à 82-3). Réversible.
- **C-82-2-19** *(validation P2)* — **Le geste ne juge pas la validité des comptes de ses lignes** (archivé, imputable,
  miroir) : il lit leur rôle et leur type sans refus (AC-6). Contexte : `validate_lines_accounts_in_tx` refuse un compte
  archivé à l'écriture de lignes neuves ; le geste ne change aucun compte. Alternative : refuser un recodage sur un compte
  archivé (fermerait le recodage historique de 82-3 sur les comptes clôturés depuis). Réversible.
- **C-82-2-27** *(validation P4, sous le numéro C-82-2-25, que 82-2b a pris entre-temps ; renuméroté à la P5)* — **Messages du libellé au
  geste** : la règle (trim, longueur, non vide) et ses messages sont ceux de la saisie (fonction partagée avec
  `parse_entry_body`, message de `map_core_error` pour le vide), préfixés au geste de `description : ` ; le `POST` et
  le `PUT` gardent leurs octets. Contexte : l'AC-1 disait « le même `AppError` » et les Pièges « un message qui nomme
  `description` », deux promesses contraires. Alternatives : nommer le champ aussi au `PUT` (change un message
  existant, hors périmètre) ; ne pas le nommer au geste (le client d'API ne sait pas quel champ corriger dans un corps
  à trois parties). Réversible.
- **C-82-2-28** *(validation P5)* — **Une requête commune pour les types et les rôles ; `lock_types_by_ids_in_tx` en
  reste le mince appelant verrouillant.** Contexte : la P4 a imposé de ne pas écrire une seconde requête et laissé la
  forme « au T0 », sans voir que `opening_types_sous_verrou_lexical.rs` épingle les littéraux du corps de cette fonction
  et l'appel de `create_opening_entry`, et que sa signature prend une transaction quand la lecture `Conseil` de 82-3b
  travaille sur une connexion. Option retenue : requête commune sur `&mut MySqlConnection`, paramétrée par `Lecture`
  (patron de `freeze_bounds_in_tx`), `lock_types_by_ids_in_tx` inchangée de l'extérieur, garde de la 53-3 déplacée sur la
  requête commune sans être affaiblie. Alternatives : laisser `lock_types_by_ids_in_tx` intacte et écrire une requête
  sœur (reproduit le défaut que la P4 a corrigé ; deux textes SQL à tenir d'accord) ; changer le retour de
  `lock_types_by_ids_in_tx` (touche les deux appelants et leurs tests, sans bénéfice). Réversible. *(Précisé à la
  validation P6 : « déplacée » vaut pour les **deux tests de requête** seulement, par une constante neuve ; les tests de
  l'appel gardent `LECTURE`, AC-6. Validation P7, M1 : « sans être affaiblie » n'était vrai qu'avec **deux tests neufs**,
  la délégation sous `Lecture::Verrouillante` et le bras qui porte le verrou, avec leurs sondes, AC-6 ; sans eux, la
  fonction épinglée par la 53-3 pouvait lire sans verrou sans qu'aucune garde rougisse.)*
- **C-82-2a-p6-1** *(validation P6)* — **`details.line` garde deux sens sur cette route, écrits** : rang dans `lines`
  de la requête pour les refus de forme (dont le `lineId` étranger), rang dans l'écriture (`lineOrder`) pour les refus
  de contrôle de 81-4b (AC-1, AC-10). Contexte : les refus de forme se jugent avant toute lecture (rang d'écriture
  inconnu), les refus de contrôle portent sur l'écriture entière (lignes non citées comprises, sans rang de requête).
  Alternatives : unifier sur le rang d'écriture (les refus de forme devraient attendre la lecture des lignes, contre
  l'ordre « forme avant base » ; un `lineId` étranger n'en a pas) ; unifier sur le rang de requête (impossible pour une
  ligne non citée) ; ajouter `details.lineId` aux refus de contrôle (toucherait la table `vat_line_db_refusal` de
  81-4b, hors périmètre). Réversible : un champ `details.lineId` pourra s'ajouter sans rompre le contrat. Effet sur
  82-2b : sa table de traduction par famille (P4 de 82-2b, M4) suit ce texte.
- **C-82-2a-p6-2** *(validation P6)* — **`DbError::error_code` de `LineAttributesUnknownLine` =
  `LINE_ATTRIBUTES_UNKNOWN_LINE`** (AC-5), la valeur que 82-3b (validation P3) et la table de 82-3c attendent ; la
  route unitaire rend toujours `400 VALIDATION_ERROR`. Alternative : `VALIDATION_ERROR` comme code interne (le lot de
  82-3b ne distinguerait plus ce refus d'un autre défaut de forme). Réversible.

- **C-82-2a-dev-1** *(développement)* — **La fonction de dépôt des contrôles de TVA vit dans
  `repositories/vat_lines.rs`** (`controler_tva_in_tx`), non dans `journal_entries.rs` : 81-4b y a déjà logé
  `controler_lignes` (« réemployable », C-0-6), qui en devient le mince appelant (conversion des lignes à
  enregistrer, `role_et_type` partagé) ; ses deux appelants (`create_in_tx_inner`, `update_in_tx`) sont inchangés.
  Alternative : la fonction dans `journal_entries.rs` (deux modules pour un seul contrôle). Réversible.
- **C-82-2a-dev-2** *(développement)* — **Lecture verrouillante propre au geste** (`line_attributes::lock_full_in_tx`)
  plutôt que `project_reassignment::lock_entries_and_lines_in_tx` étendue : le geste lit l'en-tête entier
  (`ENTRY_COLUMNS`, rendu `pub(crate)`) et les lignes entières (`LINE_OWN_COLUMNS`, sans jointure, extrait de
  `LINE_COLUMNS` par une macro, DRY) pour l'instantané d'audit, la comparaison et la réponse ; la fonction du
  patron et 36-16a restent inchangées. La devise du compte se lit à part, ordinairement (un compte qui porte des
  lignes a sa devise verrouillée, 37-1). La relecture après les `UPDATE` emploie la même lecture verrouillante :
  un appelant de lot (82-3b), dont l'instantané peut précéder les verrous, ne relit rien de périmé. Alternative :
  un paramètre de la fonction du patron (sa forme de retour aurait changé pour 36-16a). Réversible.
- **C-82-2a-dev-3** *(développement)* — **`lignes_a_coder` rend un `Result`** (`DbError::Invariant` pour un compte
  absent de la table), non un `Vec` nu : une ligne ignorée en silence fausserait le contrôle. 82-3b l'appelle avec
  `?`. Réversible.
- **C-82-2a-dev-4** *(développement)* — **`entry_gel_facts_in_tx` rend des `EntryGelFacts`** (écriture, date,
  exercice, début d'exercice, comptes, `GelFacts`) plutôt que `(entry_id, GelFacts)` : le début d'exercice est la
  clé d'ordre des noms d'exercice de l'exposition ; `exposure_of` (une fonction, depuis les gels) sert
  `period_exposure_in_tx` et le geste (AC-5, une seule source). Réversible.
- **C-82-2a-dev-5** *(développement)* — **Les pas de l'AC-3 se jugent pour toutes les écritures de l'appel avant le
  pas suivant** : le refus rendu est le premier dans l'ordre des pas, puis des `id` (le pas 7 verrouille de toute
  façon tous les exercices ensemble). Une erreur de base d'un pas commun (faits de gel, rôles des comptes) nomme
  la première écriture de l'appel. Réversible.
- **C-82-2a-dev-6** *(développement)* — **Contradiction de la fiche, AC-6 contre AC-3** : l'AC-6 demande qu'« en
  changer le seul libellé passe » sur une contre-passation, quand le pas 5 de l'AC-3 soumet le libellé à la garde de
  propriété, qui refuse une contre-passation (`IS_A_REVERSAL`). L'AC-3 est suivi (comme au `PUT`) ; l'intention de
  l'AC-6 (une requête de libellé ne juge pas la TVA) est éprouvée sur une écriture ordinaire dont le code est
  devenu invalide pour la méthode (`le_libelle_seul_ne_juge_pas_la_tva`), et la contre-passation l'est sur son
  recodage (refusé rang 4, admis d'un code valide) et sur le refus de son libellé par la garde. Question
  Q-82-2a-dev-1.
- **C-82-2a-dev-7** *(développement)* — `present_or_null` déplacé dans `crate::extractors` (`pub(crate)`), employé par
  `routes/accounts.rs` et la route du geste ; le champ étranger nommé est le premier dans l'ordre alphabétique
  (capture `BTreeMap`). Réversible.
- **C-82-2a-dev-8** *(développement)* — `closedPeriodsAcknowledged` de l'audit vaut, **par écriture**, « l'écriture
  portait au moins un gel à accuser » (patron 36-16a : `exposure.entry_count > 0`). Réversible.

### Questions produit

- **Q-82-2a-dev-1** *(développement, C-82-2a-dev-6)* — Le libellé d'une **contre-passation** doit-il se corriger par
  le geste (la garde de propriété le refuse aujourd'hui, comme au `PUT`) ? Proposition suivie : non, comme au
  `PUT` ; seuls ses attributs de TVA se recodent.
- **Q-82-2-6** *(validation P2, question pour l'Epic 81, à porter par l'orchestrateur)* — **81-4b peut-elle livrer
  elle-même la fonction de contrôle de TVA de dépôt** (AC-6 : lignes à enregistrer **ou** lignes en base, rôle et type
  des comptes reçus de l'appelant, `codes_avant`, aucune exclusion de la contre-passation dans la fonction) plutôt que
  le branchement en ligne de sa fiche ? Proposition : oui, si sa fiche s'amende avant son développement ; sinon 82-2a
  l'extrait (C-82-2-15), sans changement de comportement des appelants de 81-4b.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), contexte frais, skill `bmad-dev-story` en mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-82/e822a/` : `cible-depot-1.log`, `cible-2.log`, `cible-3.log`
(gates ciblés), `final.log` (nextest complète au commit `e426cb0d5`), `final2.log` (nextest complète au dernier
commit de code), `final/front-*.log` (gate frontend), `e2e-final/` (E2E partiel).

### Completion Notes List

- **T0** — dépendances relues au code (branche à `9907a58d8`) : 81-4a et 81-4b fusionnées (`2fe3d25ce`), l'Epic 88
  fusionné (`61fce3404`). Écarts et lignes lues au Change Log (entrée « Développement »).
- **T1 / T2** — module `crates/kesh-db/src/repositories/line_attributes.rs` : `Change`, `LineAttributesChange`,
  `EntryAttributesChange`, `Ctx`, `AppliedEntry`, `LineAttributesError`, `apply_in_tx`, `apply_one`,
  `tva_changee`, `lignes_a_coder`, `lire_roles_types_in_tx` (`pub(crate)`), `write_attributes_in_tx` (privée,
  `GardeeParAppelants`). `project_reassignment::entry_gel_facts_in_tx`, `EntryGelFacts`, `exposure_of` ;
  `period_exposure_in_tx` réécrite dessus (tests de 36-16a verts sans retouche). `vat_lines::controler_tva_in_tx`
  extraite de `controler_lignes` (tests de 81-4b verts sans retouche). `accounts::roles_types_by_ids` (requête
  commune, `pub(crate)`, `Lecture`), `lock_types_by_ids_in_tx` mince appelant sous `Lecture::Verrouillante` ;
  garde `opening_types_sous_verrou_lexical.rs` suivie (constante `REQUETE`, deux tests neufs et leurs sondes). Trois
  variantes de `DbError` (`LineAttributesClosedPeriod`, `…AdminOnly`, `LineAttributesUnknownLine`).
- **T3** — route `PATCH /api/v1/journal-entries/{id}/line-attributes` (`patch_line_attributes`, rejouée), corps par
  l'extracteur `LineAttributesBody` (champs étrangers capturés et nommés), règle du libellé partagée
  (`trimmed_description`), `closed_period_response` généralisée (`ClosedPeriodRefusal`, octets de 36-16a
  inchangés), bras de `DbError` exhaustifs ; i18n quatre locales (deux messages d'erreur, libellé d'audit),
  sélecteur résolu côté serveur inscrit (`loader.rs`).
- **T4** — `audit_labels.rs`, `audit_route_registry.rs` (route `Traced`, `Rejouee` ; compteurs 179 / 171 / 183 / 34
  recomptés), `journal_frozen_inventory.rs` (registre, inventaire (d), cas construit, `sites.len()` 14 → 16),
  `services_motif.rs` (AC12 (iii)), Pattern 5, `docs/api-external.md` (section, § 10, interblocages, tableau des
  ressources), `securite.tex` (171 des 179, recomptés depuis le registre). `admin_pat_denied_e2e.rs` : aucune entrée
  (route du Comptable) ; `dates_recues_garde.rs` : aucun champ daté reçu ; serveur MCP inchangé.
- **Gates réellement exécutés** (place 2, serveur dev4) :
  - en cours : `cargo fmt --check` et `cargo clippy --workspace --all-targets -D warnings` verts ; nextest ciblées
    `cible-depot-1` (dépôt : 83/119 exécutés, 2 rouges de montage de test, arrêt au premier échec), `cible-2` (302
    exécutés : 296 verts, 6 rouges — trois compteurs du registre des routes, deux de l'audit des libellés (action non
    littérale), un montage en doublon), `cible-3` (79 : 78 verts, 1 compteur), corrigés ;
  - nextest complète `final` au commit `e426cb0d5` : 7836 exécutés, 7835 verts, **1 rouge**
    (`services_motif::ac12_iii_inventaire_des_sites_non_resolus` : l'inventaire des handlers de
    `routes/journal_entries.rs`, corrigé par `c15a68ebd`) ;
  - **au dernier commit de code `c15a68ebd`** : `cargo fmt --check` vert, `cargo clippy --workspace --all-targets
    -D warnings` vert ; **nextest complète `final2` : 7836 exécutés, 7836 verts (5 lents), 20 ignorés** ; gate
    frontend `front.sh 2a final` (au commit `e426cb0d5`, le dernier ne touche qu'un test Rust) : `check` 0 erreur
    (30 avertissements préexistants), `lint-i18n-ownership` vert, Vitest **414 fichiers, 7235 tests verts**, `build`
    vert ;
  - **E2E partiel** (port 3822, aucune spec touchée ni neuve : specs voisines des chemins touchés) — `smoke`,
    `journal-entries`, `journal-entry-freezes`, `project-reassignment`, `accounts`, `account-vat-default-reports` :
    **46 verts, 6 ignorés, 1 rouge**, `account-vat-default-reports.spec.ts:116`, relancé une fois (base remise à
    zéro), rouge de même : `POST /journal-entries` codé refusé `400 VAT_CODE_NOT_REGISTERED` (`year_not_set`) — la
    spec (81-5b) inscrit la société sans régler l'année, que les contrôles de 81-4b exigent. **Hors périmètre** : le
    `POST` n'est pas modifié par cette story (contrôle extrait sans changement de comportement, tests de 81-4b verts) ;
    issue proposée à l'orchestrateur.
- **Aucune migration**, aucun compteur de migrations touché ; `sitesTotal` du frontend non concerné (aucune clé
  frontend). **Aucun contrôle visible** (l'écran est à 82-2b) : pas de captures d'écran ; aucune spec Playwright
  touchée ni neuve.
- **Écarts au protocole** (déclarés) : (1) **tests d'abord non tenu** — le dépôt et la route ont été écrits avant
  leurs tests ; la phase rouge n'a été observée que sur les défauts de montage des tests (trois) et sur les compteurs
  des registres (six assertions) au premier gate ciblé ; (2) une retouche de
  `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs` (deux tests de requête et les tests neufs) a été
  appliquée par un script de remplacement et non par l'outil d'édition, contre la consigne ; le résultat est relu et
  couvert par le gate.

### File List

- `crates/kesh-db/src/repositories/line_attributes.rs` (neuf)
- `crates/kesh-db/src/repositories/mod.rs`
- `crates/kesh-db/src/repositories/project_reassignment.rs`
- `crates/kesh-db/src/repositories/journal_entries.rs`
- `crates/kesh-db/src/repositories/vat_lines.rs`
- `crates/kesh-db/src/repositories/accounts.rs`
- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/tests/line_attributes_repository.rs` (neuf)
- `crates/kesh-db/tests/opening_types_sous_verrou_lexical.rs`
- `crates/kesh-api/src/routes/journal_entries.rs`
- `crates/kesh-api/src/routes/accounts.rs`
- `crates/kesh-api/src/extractors.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/audit_labels.rs`
- `crates/kesh-api/tests/journal_entry_line_attributes_e2e.rs` (neuf)
- `crates/kesh-api/tests/journal_frozen_inventory.rs`
- `crates/kesh-api/tests/audit_route_registry.rs`
- `crates/kesh-api/tests/services_motif.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `crates/kesh-i18n/src/loader.rs`
- `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`,
  `docs/manual/fr/chapitres/administration/securite.tex`

## Change Log

- 2026-12-05 — **Fiche créée par découpage** de la fiche mère 82-2 à la validation P2 (décision de l'orchestrateur
  C-82-0-4, qui tranche Q-82-2-5) : AC-1 à AC-10 de la mère (serveur), T0 à T4 et T7 ; trois modules (`kesh-db`,
  `kesh-api`, `kesh-i18n`). L'historique des passes P0 et P1 est au Change Log de la mère.
- 2026-12-05 — **Validation P2** (passe complète, contexte frais, sur la mère puis cette fille ; rapport
  `82-2-validate-p2.md`) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW** avant remédiation. MEDIUM : (M1, **recyclage** de la
  remédiation P1 H1) l'AC-6 faisait lire rôle et type des comptes par `validate_lines_accounts_in_tx`, qui refuse un
  compte archivé, non imputable ou miroir (`journal_entries.rs:298-300`) → la fonction de contrôle reçoit la table des
  comptes, le geste la lit sans refus de validité, test du compte archivé (C-82-2-19) ; (M2, origine) contrat de
  `apply_in_tx` contraire au design de 82-3b (« un point de sauvegarde par écriture ») → contrat par appel, rien d'écrit
  sur refus, tout-ou-rien ou points de sauvegarde au choix de l'appelant, ordre par `id`, test (C-82-2-18) ; (M3, origine)
  AC-10 contradictoire (`Gardee` et fonction d'écriture privée sans garde) → `GardeeParAppelants` et inventaire par
  appelant (d), `edit_permission(` appelé dans `apply_in_tx` même. LOW remédiés : écriture absente → `404` et non
  l'`Invariant` du patron ; exposition calculée sur tous les gels `NeedsAcknowledgement` (`fiscalYears` et
  `lockedThrough` à la fois) ; `entry_gel_facts_in_tx` reçoit toutes les écritures de l'appel ; `parse_vat_line` nommée
  (81-4a), `present_or_null` à `:213` sur sa branche ; ordre gels avant TVA écrit (C-82-2-17). Question Q-82-2-6 (Epic
  81). Statut laissé `drafted` : un MEDIUM appelle une passe P3.
- 2026-12-05 — **Validation P3** (passe complète, contexte frais ; rapport `82-2a-validate-p3.md`) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 6 LOW** avant remédiation. MEDIUM : (M1, **recyclage** de la remédiation P2 C-82-2-19) la lecture du rôle et du
  type des comptes sans refus de validité n'avait ni verrou ni rang : elle se fait au pas 7, après `freeze_bounds_in_tx`
  (qui ne rend pas rôle ni type), seulement si le déclencheur est vrai, en `LOCK IN SHARE MODE` par `id` croissant, parse
  seulement quand le contrôle court (`Invariant` sur valeur inconnue) ; (M2, origine, demande de 82-3b) la conversion
  « lignes en base → `LigneACoder` », la lecture `lire_roles_types_in_tx`, `controler_tva_in_tx` et le déclencheur
  `tva_changee` sont nommés avec leur signature (AC-6). LOW remédiés : phrase `retry_with` alignée sur 82-3b (C-82-3b-6) ;
  vocabulaire « compte analytique » (garde G25) ; anti-muet de l'inventaire à recompter (14, deux sites ajoutés) ; verrou
  des lignes sans jointure sur `accounts` ; `vat` posé remplace l'objet entier ; messages nommant `description`, nom de
  champ tronqué ; Pattern 5 en anglais. Statut laissé `drafted` : un MEDIUM appelle une passe P4.
- 2026-12-05 — **Validation P4** (passe complète, contexte frais ; rapport `82-2a-validate-p4.md`) : **0 CRITICAL, 0 HIGH,
  2 MEDIUM, 5 LOW** avant remédiation. MEDIUM, **tous deux recyclage** d'une remédiation de la P3 : (M1, de P3 M1) la
  lecture du rôle et du type des comptes (`lire_roles_types_in_tx`) était une requête neuve alors que
  `accounts::lock_types_by_ids_in_tx` (`accounts.rs:547`) lit déjà le type sous le même verrou, portée par la société,
  sans refus de validité, avec `FORCE INDEX (PRIMARY)` qui borne le verrou aux lignes visées → bâtie sur cette requête
  étendue à `role`, signature et `Invariant` sur compte absent écrits (AC-6, T2) ; (M2, de P3 LOW « messages nommant
  `description` ») l'AC-1 (« le même `AppError` » que la saisie) contredisait les Pièges (message qui nomme
  `description`) → message partagé, préfixé `description : ` au geste seulement, `POST`/`PUT` inchangés (C-82-2-25). LOW
  remédiés : type `Option<AccountRole>` dans `lignes_a_coder` et `lire_roles_types_in_tx` (`accounts.role` nullable) ;
  cycle lignes ↔ compte avec le changement d'un compte (37-1, `has_journal_line_locked`, `accounts.rs:3559`) ajouté à
  l'AC-3 ; littéral de message d'`Invariant` vu comme site par l'inventaire ; libellé comparé après trim au « rien à
  faire » ; `extractors.rs:21` → `:18`. Demande de la P2 de 82-3b intégrée : `lire_roles_types_in_tx` prend une
  `Lecture` (`Verrouillante` au geste, `Conseil` à la liste et à l'aperçu), avec son test. Relus sans finding : ordre des verrous (sentinelle → écritures → lignes →
  exercices → comptes en partagé) contre le `PUT`, 36-16a, la contre-passation, la création et le lettrage — aucun
  cycle neuf hors celui ci-dessus ; G25 (« projet » absent, `projectId` hors motif) ; `sites.len()` = 14 sur
  `epic/tva-8-gels`. Signal de splitting (recyclage) déclaré à l'orchestrateur : défauts distincts, de rédaction d'une
  seule fonction, trois modules ; découpage non proposé. Statut laissé `drafted` : un MEDIUM appelle une passe P5.
- 2026-12-05 — **Validation P5** (passe ciblée, une lentille : le seul commit de la validation P4 ; rapport `82-2a-validate-p5.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW** avant remédiation. MEDIUM, **recyclage** de la remédiation P4 (M1) : la P4
  avait imposé une requête unique étendue à `role` et laissé « sœur ou adaptation » au T0, sans voir que la garde
  `opening_types_sous_verrou_lexical.rs` (53-3) épingle les littéraux du corps de `lock_types_by_ids_in_tx` et l'appel
  textuel de `create_opening_entry`, et que la lecture `Conseil` de 82-3b travaille sur une connexion quand cette
  fonction prend une transaction → forme écrite (requête commune sur connexion, paramétrée par `Lecture`,
  `lock_types_by_ids_in_tx` mince appelant inchangé de l'extérieur, garde suivie dans le même commit ; AC-6, T2,
  C-82-2-28). LOW remédiés : (L1) `lire_roles_types_in_tx` `pub` avec un paramètre `Lecture` `pub(crate)` lève
  `private_interfaces` (refusé par `clippy -D warnings`) → dans `line_attributes`, `pub(crate)`, `Lecture` rendue `pub` si
  un appelant de `kesh-api` apparaît ; (L2) `C-82-2-25` était déjà pris par 82-2b (phrases de la fiche de 88-2) →
  le choix du libellé devient **C-82-2-27** (l'entrée P4 ci-dessus garde son numéro d'alors) ; citation
  `has_journal_line_locked` `:3559` → `:3554` (la définition). Relus sans finding : préfixe `description : ` au geste
  seul (`map_core_error`, `:366` ; `parse_entry_body` `:677`, `balance.rs:183`), `Option<AccountRole>` (`account.rs:231`,
  81-4b ligne 97), cycle 37-1 (`accounts.rs:3554`), `extractors.rs:18`, inventaire (`sites.len()` = 14, le message
  d'`Invariant` de la lecture ne cite ni verbe ni table de journal), note de la mère (C-82-2-21, -22, -24 de 82-2b
  existent). Statut laissé `drafted` : un MEDIUM appelle une passe P6. Signal de splitting : recyclage (cinquième passe, un
  MEDIUM de remédiation de plus sur la même fonction), trois modules ; déclaré à l'orchestrateur, découpage non proposé.
- 2026-12-05 — **Validation P6** (passe complète, contexte frais : axes imposés (0) et (1), puis relecture d'ensemble ;
  rapport `82-2a-validate-p6.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 3 LOW** avant remédiation. MEDIUM : (M1,
  **recyclage** de la remédiation P5, C-82-2-28) la fiche faisait viser la requête commune par la constante `LECTURE` de
  `opening_types_sous_verrou_lexical.rs`, qui sert aussi aux tests de l'appel de `create_opening_entry` (lignes 77 à
  315) : les retargeter les rougit ou leur fait garder la mauvaise fonction → constante neuve pour les deux seuls tests
  de requête (`:138`, `:168`), motifs littéraux dans le corps (bras `Verrouillante` d'un `match`, non une fonction
  d'aide), requête commune `pub(crate)` (AC-6) ; (M2, origine, axe imposé (0)(b), signalé par la P4 de 82-2b)
  `details.line` a deux sens (rang dans `lines` de la requête pour les refus de forme, rang dans l'écriture pour les dix
  refus de contrôle) et `docs/api-external.md` n'en disait qu'un → écrit à l'AC-1 et à l'AC-10, distinction par le code,
  test e2e des deux sens (C-82-2a-p6-1). LOW remédiés : (L1) `error_code` de `LineAttributesUnknownLine` fixé à
  `LINE_ATTRIBUTES_UNKNOWN_LINE`, valeur attendue par 82-3b et 82-3c (C-82-2a-p6-2) ; (L2) `parse_vat_line` à `:834` à
  `bc3f77e65` (tête actuelle de la branche de 81-4a) ; (L3, axe imposé (0)(a)) mère 82-2 : C-82-2-9 annotée en ligne
  (remplacée par C-82-2-21 de 82-2b, deux boutons sous gel des montants). Relus au code sans finding (remédiations P5) :
  `lock_types_by_ids_in_tx` (`accounts.rs:547`, transaction, `FORCE INDEX (PRIMARY)`, `ORDER BY id`, `LOCK IN SHARE
  MODE`), son appel unique `journal_entries.rs:1198`, `freeze_bounds_in_tx` (`&mut MySqlConnection`, `Lecture`,
  `pub(crate)`, `accounts.rs:4429` sur `epic/tva-8-gels`), `Lecture` `pub(crate)` (`journal_entries.rs:1835`), sonde
  `type_in_share_mode` (`accounts.rs:714`), renumérotation C-82-2-27 (les `C-82-2-25` restants sont historiques : note de renumérotation et entrées P4, P5). Statut
  laissé `drafted` : un MEDIUM appelle une passe P7. Signal de splitting : recyclage (M1, sixième passe, même fonction),
  trois modules ; déclaré à l'orchestrateur, découpage non proposé (défaut de rédaction d'un test de garde, non de
  conception).
- 2026-12-05 — **Validation P7** (passe ciblée, une lentille : régressions de la remédiation P6, commit `f1b5edfbb` ;
  rapport `82-2a-validate-p7.md`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** avant remédiation. MEDIUM (M1, **recyclage** de
  la remédiation P6 et de C-82-2-28) : la constante neuve `REQUETE` des deux tests de requête, seule retouche prescrite,
  ne garde plus que la présence des trois motifs dans la requête commune ; le SQL ayant quitté `lock_types_by_ids_in_tx`
  (`accounts.rs:547`, dont le corps ne portera plus de littéral), **rien n'épingle la délégation sous
  `Lecture::Verrouillante` ni le bras qui porte `LOCK IN SHARE MODE`** (`opening_types_sous_verrou_lexical.rs` : `:138`
  et `:168` lisent les littéraux, `:77` seul le **nom** appelé) — un passage à `Lecture::Conseil` compile et rend toute la
  garde verte, en lisant les types sans verrou (#513, #669) → deux tests neufs avec sondes (AC-6, T2, C-82-2-28). LOW
  remédiés : (L1) `opening_balances_repository.rs` cité comme appelant de `lock_types_by_ids_in_tx` : ce sont des tests
  (`:305`, `:328`), le seul appelant de production est `journal_entries.rs:1198` ; (L2) `warnings[].line` (81-4b,
  `"line": n`) suit le sens (2) de `details.line`, non dit → AC-1, AC-10 ; (L3) l'e2e de la clé étrangère : refus d'aucune
  des deux familles, précisé ; (L4) test e2e des deux sens : « cette même ligne » laissait ouvert le rang de l'élément →
  deux requêtes décrites (rang 2 pour la forme, rang 1 pour le contrôle 6). Relus au code sans finding : le texte
  de la garde en entier (`:19`, `:77`, `:87`, `:120-127`, `:138`, `:168`, `:187`, `:236`, `:278`, `:315` : dix usages
  hors les deux de requête, exacts) ; `litteraux_de` voit les littéraux d'un bras de `match` (filtre par position du corps,
  non par profondeur ; patron `freeze_bounds_in_tx`, `accounts.rs:4441-4447` sur `epic/tva-8-gels`, `Lecture`
  `pub(crate)` `journal_entries.rs:1835` ; `ORDER BY id{verrou}` reste un littéral qui contient `ORDER BY id`) ;
  `type_in_share_mode` pour la sonde de portée ; `parse_vat_line` `:834` à `bc3f77e65` (rôle différé et groupe jugés dans
  la fonction, `details.line` = rang de requête, message « ligne n : lines[n-1].vat.<champ> ») ; `fk_jel_vat_code` sans
  `details.line` (81-4a) ; dix codes de 81-4b à `details.line` = rang de `LigneACoder` = `line_order` 1-based
  (`journal_entries.rs:169`) ; `LINE_ATTRIBUTES_UNKNOWN_LINE` attendu par 82-3b (`:433-435`) et 82-3c (`:204`) ; annotation de
  C-82-2-9 de la mère (C-82-2-21 de 82-2b, `:377`, existe) et note d'en-tête de la mère cohérente. Statut laissé
  `drafted` : un MEDIUM appelle une passe P8 (dernière passe permise ; la remédiation de M1 est de rédaction de test, sans
  code de production). Signal de splitting : recyclage (M1, septième passe, même fonction), trois modules ; déclaré à
  l'orchestrateur, découpage non proposé.
- 2026-12-05 — **Validation P8** (passe ciblée, dernière permise : régressions de la remédiation P7, commit `1d7654c6d` ;
  rapport `82-2a-validate-p8.md`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation. Relus au code sans finding :
  la garde `opening_types_sous_verrou_lexical.rs` en entier (`:19` `LECTURE`, `:57-69` `litteraux_de` filtre par position
  du corps, `:138` et `:168` les deux tests de requête, `:173-180` `corps_masque` commence à l'accolade) ;
  `tests/lexique/mod.rs:26-36` (`decouper` : le masque est une copie octet pour octet où chaînes et commentaires
  deviennent des espaces, d'où des positions communes au masque et à la source — le remplacement **dans l'intervalle du
  corps** de la sonde (a) est faisable), `:187-211` (`fonctions` rend `(nom, début, fin)` du corps) ; les chemins
  `Lecture::…` sont du code, non masqués (tests (a) et (b) lisibles dans le corps masqué) ; `accounts.rs:547`
  (`lock_types_by_ids_in_tx`, SQL dans le corps aujourd'hui) ; `journal_entries.rs:1198` (seul appelant de production) ;
  `opening_balances_repository.rs:305`, `:328` (tests) ; `freeze_bounds_in_tx` sur `epic/tva-8-gels`
  (`accounts.rs:4441-4444`, bras `Lecture::Verrouillante => " LOCK IN SHARE MODE"` puis `Lecture::Conseil => ""` ;
  `use crate::repositories::journal_entries::Lecture;` `:29`, sans `use Lecture::*`) : `Lecture::Verrouillante` figure
  bien ailleurs dans `accounts.rs`, le remplacement par intervalle est nécessaire ; `warnings[].line` (81-4b,
  `AvertissementTva.ligne`, `"line": n`) = rang de `LigneACoder` = `line_order` 1-based (`journal_entries.rs:169`) ;
  `fk_jel_vat_code` sans `details.line` (81-4a, sa fiche `:392`) ; `VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT` est bien le rang 6
  (81-4b, sa fiche `:208`). LOW remédiés : (L1) le test (a) ne lie pas `Lecture::Verrouillante` à l'argument de l'appel
  (un jeton écrit ailleurs dans le corps le satisferait) → ajouté aux limites écrites (AC-6) ; (L2) l'e2e (ii) du sens
  (2) de `details.line` supposait sans le dire une société assujettie en méthode effective (sous TDFN ou taux
  forfaitaire, le rang 5 `VAT_TAX_LINE_NOT_ALLOWED` répond avant le rang 6) → précisé (AC-1). Valeurs grepées dans
  toute la fiche (`rang 6`, `appel conditionnel`) : aucune autre copie. Aucun finding au-dessus de LOW : statut passé à
  **`ready-for-dev`**. Signal de splitting : aucun nouveau (trois modules ; pas de recyclage dans cette passe).
- 2026-12-05 — **Développement** (agent de développement, `bmad-dev-story`). **T0**, lignes lues à `9907a58d8` (tête de
  la branche, l'Epic 88 et les 81-4a/81-4b fusionnés) : (a) **81-4b a livré une fonction de dépôt**,
  `vat_lines::controler_lignes` (`crates/kesh-db/src/repositories/vat_lines.rs:67`), mais sur des
  `NewJournalEntryLine` et des rôles en texte, rang = position dans la requête : le contrôle en est **extrait**
  (`controler_tva_in_tx`, sur des `LigneACoder`) dans ce même module (C-82-2a-dev-1), Q-82-2-6 sans objet ;
  (b) `parse_vat_line` à `routes/journal_entries.rs:951`, `present_or_null` privée à `routes/accounts.rs:215`,
  `closed_period_response` à `kesh-api/src/errors.rs:2303`, `refusal_of` `pub(crate)` à `journal_entries.rs:1885`,
  `Lecture` `pub(crate)` à `:1950`, `entry_snapshot_json` privée à `:1675`, `vat_columns_match` privée à `:2269`,
  `freeze_bounds_in_tx` à `accounts.rs:4533`, `lock_types_by_ids_in_tx` à `:577` (SQL dans son corps),
  `period_exposure_in_tx` à `project_reassignment.rs:296` ; « non vide » : `balance.rs:190`
  (`CoreError::EntryDescriptionEmpty`) ; (c) `sites.len()` = 14 (`journal_frozen_inventory.rs`), registre des routes
  178 / tracées 170 / rejouées 33 / registre élargi 182 ; (d) **sqlx pose `CLIENT_FOUND_ROWS`** (relevé à
  `letterings.rs:1300`) : `rows_affected` compte les lignes trouvées ; une ligne inchangée n'est de toute façon pas
  réécrite ; (e) **contradiction AC-6 / AC-3** sur le libellé d'une contre-passation : l'AC-3 est suivi
  (C-82-2a-dev-6, Q-82-2a-dev-1). Choix C-82-2a-dev-1 à -8. Écarts au protocole déclarés au Dev Agent Record (tests
  écrits après le code ; une retouche de test par script). Gates : au Dev Agent Record. Statut passé à **`review`**.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A, contexte frais ; rapport `82-2a-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW** dans le périmètre, plus un MEDIUM hors périmètre. Prémisses relues au code
  avant remédiation ; tout est corrigé en un lot, rien n'est rejeté. (M1) le test à deux écritures vérifiait « rien
  d'écrit » **après** le `ROLLBACK` (vrai par construction), et `rien_d_ecrit` ne comparait pas `updated_at` → la
  première écriture (plus petit `id`, traitée d'abord) devient valide et changeante (TVA et libellé), « rien d'écrit »
  se vérifie **dans la transaction, avant le `ROLLBACK`** (`version`, `updated_at`, audits du geste, lignes codées), avec
  la sonde inverse (un appel réussi dans la même transaction est vu) ; `rien_d_ecrit` compare `updated_at` et les
  identifiants de lignes (`Avant`, `avant_de`). Rougeur prouvée : sous une mutation qui écrit chaque écriture avant de
  juger les gels (retirée), le test rougit (`écriture 1 intacte dans la transaction après le refus`, version 2 contre 1),
  journal `e822a/review-p1-mutation-m1.log`. (L1) clé d'ex æquo `(rang, geste == OtherAttributes, id)` au lieu de
  l'indice du geste dans son écriture (`line_attributes.rs`, pas 8) ; test `ex_aequo_entre_ecritures_la_tva_d_abord`
  (libellé seul de la première et TVA de la seconde sous gel complet : le refus nomme la seconde ; rouge par
  construction sur l'ancienne clé, qui rendait la première — non rejoué sous mutation). (L2) le prédicat de
  réévaluation passe par `RateProvenance::Revaluation.as_str()` ; valeur grepée : les trois autres copies de
  production traitées (`journal_entries::has_revaluation_line` et `fx_revaluation::previous_revaluations` lient la
  valeur au lieu du littéral SQL, `kesh-report` `LedgerLine::is_revaluation`) ; les littéraux des tests (montages)
  restent. (L3) `form_box` retiré de l'`INSERT` des codes du test (colonne facultative ; le chiffre deviendra daté).
  (L4) le `PUT` refusé est `InactiveOrInvalidAccounts`. (L5) doc-comment de la sonde de portée : la requête commune
  `REQUETE`. (L6) `lines: null` → `400` « lines : ne peut pas être null » (`present_or_null`), cas ajouté à
  `les_refus_de_forme` (rouge sans le correctif : la requête passait sur son libellé), `docs/api-external.md` dit
  « `null` → `400` » ; la phrase de l'AC-1 n'est pas réécrite. (L7) note datée sous l'AC-6 (contradiction avec
  l'AC-3, choix C-82-2a-dev-6), AC non réécrit, Q-82-2a-dev-1 ouverte pour le mainteneur. Hors périmètre (M-HP1, spec
  E2E `account-vat-default-reports.spec.ts:116` rouge, 81-4b × 81-5b) : texte d'issue rendu à l'orchestrateur.
  Gates (sur le code de ce commit, mutation retirée) : `cargo fmt --check` vert ; `cargo clippy
  --workspace --all-targets -D warnings` vert ; **nextest complète** (place 2, base remise à zéro, profil ci) :
  **7837 exécutés, 7837 passés, 20 ignorés** (`e822a/review-p1.log`). Frontend non touché : pas de gate frontend ;
  aucun écran ne change : pas d'E2E.
- 2026-12-05 — **Revue de code P2** (passe complète, modèle A, braquée sur la remédiation `61553c3b9` et ses
  interactions : appelants de `has_revaluation_line`, `previous_revaluations`, `LedgerLine::is_revaluation`,
  `present_or_null`). Décompte : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, du périmètre. (L1) doc-comment de
  `parse_line_attributes_body` mal reflué : reflué (commentaire seul, aucune ligne de code). (L2) la phrase de l'AC-6
  reste, départagée par la note datée et le choix C-82-2a-dev-6 ; Q-82-2a-dev-1 reste ouverte pour le mainteneur :
  rien de plus. (L3) l'AC-1 ne citait pas le refus de `lines: null` (relevé au Change Log P1 et à l'API) : noté ici,
  l'AC n'est pas réécrit. Remédiation hors code de production (un commentaire, cette entrée). **Boucle de revue
  close** : P1 0/0/1/7 (+1 MEDIUM hors périmètre, issue à ouvrir) → P2 0/0/0/3. Statut : **`done`**.
