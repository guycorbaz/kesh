# Story 108-1 : le rapprochement par lot ne recopie plus le texte d'une erreur de base au client

Status: drafted

*Fiche rédigée le 2026-12-18 (Sonnet 5.5), branche `epic/108-corrections-0271` (partie de `origin/main` à `7bbe9e61a`, Release 0.27.0). Reprend la 106-10. Issue **#936** (bug, **P1** : « Kesh se juge comme exposé à Internet », décision de Guy du 2026-12-04 ; confirmée P1 le 2026-12-15). Release visée : v0.27.1 (numéro provisoire), **sans migration**, **sans rupture du contrat de l'API** (release `c`, sans ⚠️). Une issue par fiche ; module de production : **`kesh-api`** seul (un module, loin du plafond de cinq).*

## Décisions de l'orchestrateur (2026-12-18), à la place des questions de la rédaction

Les trois questions de la rédaction (conservées plus bas, pour mémoire) se règlent sans décision de produit. Le corps de la fiche est écrit selon ces décisions.

- **D1 (ex-Q1) — le champ `details.message` reste, avec un texte constant.** `DATABASE_ERROR` rend `details: { "message": DATABASE_ERROR_MESSAGE }`, où `DATABASE_ERROR_MESSAGE` est une constante sans rien d'interne : **`"erreur de base de données, détail au journal du serveur"`** (français, minuscule initiale, sans point final : la forme du seul autre `details.message` constant du fichier, celui de `PROJECT_ARCHIVED`, « le projet analytique est archivé », `kesh-db/src/repositories/projects.rs:118-120`). Fondement : le guide de l'API dit du `details.message` de la réconciliation que c'est « un texte technique » (`docs/api-external.md:3647`, dernière phrase de la ligne `INVOICE_NOT_PDF_READY`), et du `details.message` de `PROJECT_ARCHIVED` qu'il est « en français et non revu : seul le code fait foi » (`:16`) ; aucun client officiel ne le lit (`failed-proposal-label.ts:395-399`, `reminder-error-label.ts:65` ne le lit que pour `INVOICE_NOT_PDF_READY`). Changer le **contenu** d'un texte n'est pas une rupture (§ *Versions de l'API* : seuls un renommage, une suppression, un type changé ou un champ devenu obligatoire en sont une) ; le champ garde son nom et son type. Release `c`, sans ⚠️.
- **D2 (ex-Q2) — `PROJECT_ARCHIVED` reste tel quel**, hors #936 : constante documentée (`:16`), aucune fuite.
- **D3 (ex-Q3) — les `Debug` d'erreurs de calcul de cours et de conversion vont à une issue séparée** (P3, **#2175**, ouverte par l'orchestrateur le 2026-12-18) : **six sites**, § B ci-dessous (les cinq de `provider_accept.rs` et `wise.rs:1108`, relevé par la validation P1). La garde AC5 les nomme en exceptions, avec le numéro de l'issue, jusqu'à leur correction.

<details><summary>Questions de la rédaction (pour mémoire)</summary>

### Questions de la rédaction

*Annotation de la validation P1 (2026-12-18) : le premier fait de Q1 est inexact. `docs/api-external.md:1163` documente un `details.message` de `DATABASE_ERROR` (au passé : il « citait la contrainte `chk_jel_debit_credit_exclusive` ») et `:3647` qualifie le `details.message` de la réconciliation de « texte technique ». La conclusion (pas de rupture) tient ; D1 la fonde sur ces lignes.*

**Q1. Retirer `details.message` d'un `DATABASE_ERROR` de `failed[]` est-il une rupture du contrat de l'API ?**

Faits relevés :
- `docs/api-external.md:1163` décrit `failed` comme `[{ bankTransactionId, errorCode, details }]` ; `:1410` dit seulement « une erreur de base est rendue dans `failed[]` (`DATABASE_ERROR`, à rejouer ; `INTERNAL_ERROR`, défaut à signaler) ». **Aucun passage ne documente `details.message` d'un `DATABASE_ERROR`** (grep de `details.message` dans `docs/api-external.md` : seules `:16` (voir Q2) et les lignes `INVOICE_NOT_PDF_READY` du lot de rappels, `:3647` à `:3650`, qui sont un autre lot et ne sont pas touchées).
- Le client officiel ne le lit pas : `frontend/src/lib/features/reconciliation/failed-proposal-label.ts:395-399` rend un libellé fixe pour `DATABASE_ERROR` ; `reminder-error-label.ts:65` ne lit `details.message` que pour `INVOICE_NOT_PDF_READY`.
- CLAUDE.md § *Versions de l'API* : une rupture est un « renommage, suppression, type changé, champ devenu obligatoire » ; la correction d'un comportement **contraire au contrat documenté** est annoncée ⚠️ et `b`.

**Recommandation : ce n'est pas une rupture, sans ⚠️, release `c`.**

**Q2. Le texte du refus `PROJECT_ARCHIVED` (`details.message`) reste-t-il ?** `reconciliation.rs:948, 958-962` : il recopie la chaîne constante `DbError::IllegalStateTransition` de `kesh-db/src/repositories/projects.rs:118-120`. **Recommandation : la laisser, hors périmètre de #936.**

**Q3. Les `{:?}` de `provider_accept.rs` font-ils l'objet de cette story ?** `Debug` d'un enum Rust interne, sans SQLx. **Recommandation : une issue séparée.**

</details>

## Origine

#936 (relevée à la 33-4) : `failed[].details.message` de `POST /reconciliation/accept` reprend le texte de l'erreur de base ; attendu : un `error_code` canonique, aucun texte interne dans la réponse, le détail au journal du serveur. Les numéros de lignes du kickoff (`880, 2471, 2535, 2738, 2780, 2841, 2874`) **sont périmés** (la PR #1997 est entrée dans `main` ; le fichier a 8915 lignes) : l'inventaire ci-dessous est relu dans ce worktree.

## Prémisse vérifiée au code

- `DbError::Sqlx(sqlx::Error)` s'affiche `« Erreur SQLx : {0} »` (`kesh-db/src/errors.rs:3228-3229`) ; les variantes de contrainte affichent leur texte brut (`Contrainte d'unicité violée : {0}`, `de clé étrangère`, `CHECK`, `kesh-db/src/errors.rs:1575-1583`). `kesh-db/src/errors.rs:1557-1559` : « Ne jamais exposer le `Display` au frontend. » La fuite est donc plus large que SQLx : noms de contrainte, de table, fragments de requête, valeurs.
- Le motif correct existe déjà : `classify_db_error_to_failed_proposal` (`reconciliation.rs:2889-2919`) rend `INTERNAL_ERROR` sans `details` après `tracing::error!("{context} : {err}")` pour les erreurs structurelles ; le lot de rappels fait de même (`invoice_email.rs:1090-1099`, `BatchItemError::infra` : `tracing::error!` puis code seul).
- `failed-proposal-label.ts:395-399` : `DATABASE_ERROR` a déjà son libellé fixe côté client, qui n'emploie pas `details.message` ; `provider-labels.ts:104` délègue à ce même libellé pour PayPal, Wise et Stripe. **L'`error_code` ne change pas** (`docs/api-external.md:1410`, `paypal_reconciliation_e2e.rs:2519`).
- Le rejeu des interblocages ne lit pas le texte : `accept_batch` (`reconciliation.rs:2606-2622`) le détecte par le `ROLLBACK TO SAVEPOINT` qui échoue en 1305, `provider_accept.rs:710-712` par `is_deadlock_error` avant tout `FailedProposal`. Remplacer le texte par une constante ne change pas le rejeu.

## Inventaire clos des sites (relu le 2026-12-18, refait en validation P1)

Critère, parti du **symptôme** : tout site qui place dans une réponse HTTP, ou dans un `failed[]`, le `Display`/`Debug` d'une erreur interne. Balayage de `crates/kesh-api/src/` entier (routes, services, `mcp/`, `stripe/`, `paypal_api/`, `errors.rs`) : `"message"|"cause"|"error"|"detail"|"reason"` dans un `json!`, `\b(e|err|error|other|inner|db|source|cause)\.to_string\(\)`, `format!(… {e}|{e:?}|{err}|{other}…)` hors `tracing::`, puis lecture de chaque occurrence.

### A. Dans le périmètre de #936 : `DATABASE_ERROR` avec `details.message = <Display d'une DbError / sqlx::Error>`

1. **`routes/reconciliation.rs`, 43 sites** (`grep -nE '"message": (match|[a-z]+\.to_string\(\))'` avant la ligne 8071, premier `#[cfg(test)]`), lignes : 1014 (`project_error_to_failed_proposal`, bras `_`), 2853 (`claim_account_failed_proposal`), 2917 (`classify_db_error_to_failed_proposal`, bras `other`), 3120, 3162, 3223, 3256, 3329, 3364, 3410, 3424, 3490, 3535, 3559, 3660, 3674, 3704, 3759, 3824, 3871 (`accept_one_invoice` et ses assistants), 4079 (`supplier_payment_error_to_failed_proposal`), 4108, 4154 (fermeture locale `database_error` de `accept_one_supplier_invoice`, **trois appels** : 4174, 4307, 4340), 4430, 4465, 4516, 4569, 4629, 4708, 4758, 4862, 4892, 4932 (`accept_one_split` et assistants), 5004, 5056, 5117, 5165, 5197, 5262 (**forme `refus_tva("DATABASE_ERROR", json!({ "message": e.to_string() }))`**, codage TVA d'une règle), 5334 (**forme `match &e { DbError::Sqlx(inner) => inner.to_string(), other => other.to_string() }`**), 5358, 5401, 5437 (`accept_one_rule`).
2. **`routes/reconciliation_vat.rs:347-352`** : fonction locale `database_error(bank_transaction_id, e: &dyn Display)`, **huit appels** (448, 478, 521, 538, 584, 591, 621, 643). Même motif, même route (`POST /reconciliation/accept`, genre `vat_liability`).
3. **`routes/provider_accept.rs:709-722`** : `db_refusal` (forme `match &e { … }`), seul passage des erreurs de base des moteurs PayPal, Wise et Stripe vers `failed[]` (commentaire `:707-708`) ; appelé aussi depuis `wise.rs` (946, 969, 998, 1149, 1192) et `stripe.rs` (411, 427, 433).
4. **`routes/reconciliation_group.rs:243-262`** : **aucun site propre** ; `group_error_to_failed_proposal` délègue à `classify_db_error_to_failed_proposal` (A.1 : 2917). Son doc-comment (`:248-249`) et celui du test `:1040-1042` décrivent l'ancien comportement : à réécrire.

Total : **43 + 1 (fonction `database_error` de reconciliation_vat) + 1 (`db_refusal`) = 45 définitions**, plus 11 appels de fermetures/fonctions locales (3 + 8) sans site propre. Recompté en validation P1 : `grep -cE '"message": (match|[a-z]+\.to_string\(\))'` donne 43 / 1 / 1 / 0 pour `reconciliation.rs` / `reconciliation_vat.rs` / `provider_accept.rs` / `reconciliation_group.rs` (aucune occurrence dans les `mod tests`).

### B. Hors périmètre de #936 : issue séparée #2175 (D3), exceptions nommées de la garde

`Debug` d'une erreur de calcul (enum de `kesh_core`/`kesh-reconciliation`), **sans SQLx ni donnée de base**, dans `details.message` :

- **`provider_accept.rs:1717`** (`EchecCours::Invalide(format!("{e:?}"))`, rendu en `FX_RATE_INVALID` à **`:1814`**) ;
- **`provider_accept.rs:1781`** (`FX_RATE_INVALID`, `format!("{e:?}")` de `rate_from_chf`) ;
- **`provider_accept.rs:2394`** (`FX_RATE_INVALID`, `message` de `PlanError::RateInvalid`, lui-même `format!("{e:?}")` dans `kesh-reconciliation/src/conversion.rs:80-83` et `:111-114`) ;
- **`provider_accept.rs:2429`** (`VALIDATION_ERROR`, `reason = "conversion_refused"`, `format!("{other:?}")` d'une `ConversionErrorKind` non-base : `Core`, `TransitUnbalanced`, `Validation` ; la variante `Db` passe par `entry_refusal`, `:2418`) ;
- **`wise.rs:1108`** (`FX_RATE_INVALID`, `format!("{e:?}")` de `fx_chf`, regroupement de cartes Wise) — **manqué par la rédaction**, relevé en validation P1.

### C. Relus et fermés (aucun `Display` d'erreur interne dans la réponse)

- **`reconciliation.rs:948, 958-962`** (`PROJECT_ARCHIVED`) : constante documentée, D2.
- **`AppError::Validation(format!("… {e}"))` et apparentés** (`supplier_invoices.rs:1189`, `journal_entries.rs:625` (`CoreError`), `:1102`, `services/ecritures.rs:106,119`, `services/postes_ouverts.rs:66`, `wise_imports.rs:294-321`, `provider_imports.rs:919-940`, `vat_return_documents.rs:103-110` (multipart), `admin.rs:377,396`, `bank_accounts.rs:653,671`, `bank_profiles.rs:177` (`CsvError` d'un profil saisi), `companies.rs:626`, `company_invoice_settings.rs:422-434`, `onboarding.rs:661`, `util.rs:281`) : erreurs d'**analyse d'une entrée de l'utilisateur** ; aucune `DbError` ni `sqlx::Error`. Hors périmètre.
- **`"cause": inner.to_string()`** des imports CSV (`paypal_imports.rs:363`, `wise_imports.rs:357`, `stripe_imports.rs:371`) : erreur d'encodage du fichier envoyé par l'utilisateur. Hors périmètre.
- **`AdminFullImportFailed`, `AdminFullExportFailed`, `AdminPreImportBackupFailed`** (`admin.rs:196-811`) : leur texte va à `tracing::error!`, la réponse est un texte traduit fixe (`errors.rs:4766-4800`) ; témoin `errors.rs:10521-10543`. Fermé.
- **`AppError::Internal(format!(…))`** (`onboarding.rs:283, 338`) et **`AppError::Database(_)`** : rendus génériques, détail au journal (`errors.rs:1-6` ; `UniqueConstraintViolation`, `ForeignKeyViolation`, `CheckConstraintViolation`, `IllegalStateTransition` : `tracing::warn!` puis texte traduit, `errors.rs:7414, 7707, 7752, 8963`). Fermé.
- **MCP** (`mcp/repartiteur.rs:312-575`) : `tracing::error!` puis `TEXTE_ERREUR_INTERNE` fixe. Fermé.
- **Autres lots `{ accepted, failed }`** : `vat_recoding.rs:438-448` (`code_d_element` + `errors.rs:2553` `details_d_element`, détails structurés), `accounts.rs:1351-1403` (`e.error_code()`), `payment_batches.rs:329-336`, `invoice_email.rs:1090-1099` (`infra`), `stripe.rs:452-475` (`reason`) : fermés.
- **Chemins HTTP unitaires** (`POST /reconciliation/manual`, `/split`, rejet) : `AppError::Database`, rendu générique. Fermé.

## Conception

1. **Un seul constructeur, DRY** : dans `routes/reconciliation.rs`, `pub(crate) const DATABASE_ERROR_MESSAGE: &str = "erreur de base de données, détail au journal du serveur";` et `pub(super) fn database_error_failed_proposal(bank_transaction_id: i64, context: &str, err: &dyn std::fmt::Display) -> FailedProposal` : `tracing::error!(bank_transaction_id, context, error = %err, "rapprochement par lot : erreur de base, proposition écartée")` puis `FailedProposal { bank_transaction_id, error_code: "DATABASE_ERROR".to_string(), details: Some(json!({ "message": DATABASE_ERROR_MESSAGE })) }`. `context` est `&str` (non `&'static str` : `classify_db_error_to_failed_proposal` reçoit un `context: &str`, `reconciliation.rs:2892`) ; aux autres sites c'est un littéral qui nomme le geste et l'étape (par exemple `"accept_one_invoice : lecture de la facture"`). `error_code` reste la **constante** `"DATABASE_ERROR"`.
2. **Les 45 définitions du § A** appellent ce constructeur ; les fermetures et fonctions locales (`reconciliation.rs:4151-4155`, `reconciliation_vat.rs:347-352`) deviennent de minces appelants (ou disparaissent) ; le site 5262 (`refus_tva`) rend le `FailedProposal` du constructeur ; `db_refusal` (`provider_accept.rs:709`) l'appelle aussi, **l'interblocage restant `Refusal::Abort`** (`:710-712`, inchangé). Le bras structurel de `classify_db_error_to_failed_proposal` (`INTERNAL_ERROR` sans détail) est inchangé. Après le patch, la chaîne `"DATABASE_ERROR"` n'apparaît **qu'une fois** dans le code de production des fichiers de la garde (AC5) : dans le constructeur.
3. **Aucun nouveau code d'erreur, aucune clé i18n** : le libellé client de `DATABASE_ERROR` existe (`failed-proposal-label.ts:395-399` ; quatre locales). Aucune migration. Le frontend n'est pas touché.
4. **Les `FailedProposal` d'autres codes gardent leurs `details` contextuels** (identifiants, dates, raisons) : seul le `Display` d'erreur interne sort. Le `projectId` que le bras `_` de `project_error_to_failed_proposal` ne portait déjà pas n'est pas ajouté.
5. **Garde contre la récidive** (AC5) : partie du **symptôme**, non d'une liste de sites (CLAUDE.md § *Inventorier les sites NON RÉSOLUS*).

## Critères d'acceptation

- **AC1.** Pour **chaque** forme de site du § A, une erreur de base **identifiable** (`DbError::Sqlx(sqlx::Error::Protocol("secret-interne-xyz".into()))`, et `DbError::UniqueConstraintViolation("… secret-interne-xyz …")`) rend `error_code == "DATABASE_ERROR"`, `details == {"message": "erreur de base de données, détail au journal du serveur"}` — **comparé au littéral écrit dans le test**, non à la constante `DATABASE_ERROR_MESSAGE` (sinon les deux côtés sortent de la même source et M7 passerait) —, `details` sans autre clé, et la chaîne témoin `secret-interne-xyz` **n'apparaît nulle part** dans le JSON sérialisé. Tests unitaires du constructeur et de chaque classement : `project_error_to_failed_proposal`, `classify_db_error_to_failed_proposal` (par `lettering_error_to_failed_proposal` et `group_error_to_failed_proposal`), `claim_account_failed_proposal`, `supplier_payment_error_to_failed_proposal`, `db_refusal`, la fonction de `reconciliation_vat.rs`.
- **AC2.** **Bout en bout**, une panne de base provoquée en cours de lot (déclencheur `BEFORE UPDATE`/`INSERT` qui lève `SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'secret-interne-xyz'`, posé par le `#[sqlx::test]` sur la table écrite à l'étape visée ; précédents : `bank_statements_manual_e2e.rs`, `project_reassignment_e2e.rs`) donne `200`, la proposition en `failed[]` avec `errorCode = "DATABASE_ERROR"` et `details = {"message": <le littéral d'AC1>}`, **le corps entier ne contient pas `secret-interne-xyz`**, et une proposition saine du même lot passe. Au moins un test :
  - par genre de `POST /reconciliation/accept` : `invoice`, `supplier_invoice`, `split`, `rule` (le déclencheur sur `bank_transactions`, `BEFORE UPDATE`, pour frapper l'étape 13 de `accept_one_rule`, `reconciliation.rs:5318-5338`, site de M4), `vat_liability`, et un genre groupé (`invoice_group` ou `supplier_invoice_group`, chemin `classify_db_error_to_failed_proposal`) ;
  - pour un moteur de prestataire (`db_refusal`) : étendre le test de `paypal_reconciliation_e2e.rs:2519`, qui obtient déjà `DATABASE_ERROR`, aux assertions ci-dessus.
- **AC3.** **Le détail va au journal** : un test capture la sortie `tracing` d'une panne (précédent : `crates/kesh-api/tests/common/capture_trace.rs`) et constate que la ligne d'erreur contient le texte interne **et** `bank_transaction_id` **et** le `context`. Le journal garde le texte ; la réponse non.
- **AC4.** **L'interblocage est inchangé** : `db_refusal` rend toujours `Refusal::Abort` pour l'erreur 1213 (test existant conservé), jamais un `failed[]`.
- **AC5.** **Garde d'architecture** (dans `crates/kesh-api/tests/`, à côté de `services_motif.rs`, sources lues **commentaires retirés** par la logique de `sans_commentaires`, `services_motif.rs:2716`, et `#[cfg(test)] mod tests` retirés), sur les fichiers qui construisent un `failed[]` de rapprochement : `routes/reconciliation.rs`, `reconciliation_vat.rs`, `reconciliation_group.rs`, `provider_accept.rs`, `wise.rs`, `stripe.rs`. Deux verrous :
  - **(a)** la chaîne `"DATABASE_ERROR"` n'apparaît **qu'une fois** dans la production de ces fichiers (le constructeur) : tout nouveau site de panne de base passe par lui ;
  - **(b)** dans le corps de chaque macro `json!( … )` (parenthèses équilibrées, sur plusieurs lignes), aucun `.to_string()` dont le receveur est une liaison d'erreur (`e`, `err`, `error`, `other`, `inner`, `db`, `source`, `cause`), aucun `format!` qui interpole `{e}`, `{err}`, `{other}`, `{inner}` ou un `{…:?}`, **quelle que soit la clé** (`message`, `cause`, `error`…) — sauf les six exceptions du § B, nommées par fichier et par le texte de la ligne, avec le numéro de l'issue de D3. Une exception qui ne correspond plus à aucune ligne fait échouer la garde (pas d'exception morte).
  - **Sondes positives** : le détecteur (b) appliqué à un extrait synthétique (`json!({ "message": e.to_string() })` sur une ligne, puis le `match &e { … }` sur quatre lignes) le signale ; le détecteur (a) compte 2 sur une source à laquelle on ajoute un second `"DATABASE_ERROR"`.
- **AC6.** **Aucune régression de contrat sur les autres codes** : les tests existants des refus métier (`PERIOD_LOCKED`, `ACCOUNT_FROZEN`, `LATER_FISCAL_YEAR_CLOSED`, `PROJECT_ARCHIVED`, `RECONCILIATION_*`) passent inchangés ; un test de non-régression conserve les `details` de `ACCOUNT_FROZEN` et `PROJECT_ARCHIVED`.
- **AC7.** `docs/api-external.md` dit, au § *Accepter des propositions de rapprochement* (`:1159`, paragraphe `:1163`), que `DATABASE_ERROR` porte un `details.message` **fixe**, qui ne nomme pas la cause, laquelle est au journal du serveur, et que seul le code fait foi (T8) ; la dernière phrase de `:3647` (« Le `details.message` d'autres lots (la réconciliation) est un texte technique ») reste vraie pour `PROJECT_ARCHIVED` et les refus du § B, et n'est pas touchée. Les mentions historiques (`:1163`, `chk_jel_debit_credit_exclusive` ; `:1181`) ne changent pas.
- **AC8.** **Recompte** : après le patch, `grep -cE '"message": (match|[a-z]+\.to_string\(\))' crates/kesh-api/src/routes/{reconciliation,reconciliation_vat,provider_accept,reconciliation_group}.rs` donne zéro pour la production. Le décompte est écrit dans le Dev Agent Record avec ses bornes.

## Tâches (tests d'abord)

- [ ] **T1. Tests rouges** : AC1 (unitaires de chaque classement), AC3 (journal), AC4, AC6 ; AC2 en e2e (`reconciliation_e2e.rs`, `reconciliation_vat_liability_e2e.rs`, `reconciliation_group_e2e.rs`, `paypal_reconciliation_e2e.rs`, déclencheurs SQL posés par le test) ; AC5 (garde, d'abord rouge sur le code actuel). Chaque test est rouge **avant** T2 (le lancer et le consigner).
- [ ] **T2. Constructeur** `database_error_failed_proposal` et constante `DATABASE_ERROR_MESSAGE` ; remplacement des **45 définitions** (A.1, A.2, A.3). Réécrire les commentaires périmés : `reconciliation_group.rs:248-249` et `:1040-1042`, `reconciliation.rs:2872` (« `DATABASE_ERROR` (`details.message`) »), `reconciliation.rs:5321-5322` (« le message est celui de l'erreur sqlx »), `provider_accept.rs:706-708`. **Mettre à jour les deux tests qui exigent aujourd'hui le texte de l'erreur** : `reconciliation.rs:8317-8329` (`d["message"].as_str().is_some()` devient l'égalité de `details` au littéral d'AC1) et `reconciliation_group.rs:1057` (`sql.details.unwrap()["message"].is_string()` devient la même égalité) : ces assertions **vérifiaient la fuite**.
- [x] **T3. Issue de D3** (#2175, ouverte le 2026-12-18) : l'orchestrateur ouvre l'issue P3 des six sites du § B (rafale limitée) avant le premier commit de code, et son numéro entre ici et dans les exceptions de la garde. Les six sites ne sont **pas** corrigés dans cette story.
- [ ] **T4. Propagation (grep du symptôme sur tout le dépôt, CLAUDE.md § *Propagation post-patch*)** : `"message": .*to_string()`, `DATABASE_ERROR` avec « message » dans les commentaires et doc-comments, fiches des stories 25-4, 27-4, 33-4, 71-x citant le comportement, tests du frontend simulant un `details.message` de `DATABASE_ERROR` (relu en P1 : aucun ; `reconciliation-group.spec.ts:915` et `ReconciliationProposals.test.ts:2450` simulent un `500`, `reminder-error-label.test.ts:98` le lot de rappels, hors sujet).
- [ ] **T5. Recette de non-fuite** (sur une installation jetable, **jamais la base du NAS**) : poser le déclencheur d'AC2 sur une base de démonstration, accepter un lot, lire le corps brut de la réponse et le journal (copie hors dépôt, `kesh-gate-logs/e108/`). **Aucun contrôle visible nouveau** : pas de capture d'interface.
- [ ] **T6. Mutations** (ci-dessous), puis restauration **en touchant le fichier** (cargo garde le binaire muté).
- [ ] **T7. Manuel** : **aucune règle visible ne change pour l'utilisateur ; la tâche Manuel est vide, et c'est dit ici explicitement.** Justification : l'écran affiche déjà le libellé fixe de `DATABASE_ERROR` (`failed-proposal-label.ts:395-399`, et `provider-labels.ts:104` pour les prestataires) et jamais le `details.message` ; aucun refus, borne, ordre d'imputation, effet comptable ou droit ne change. Relu en validation P1, `.tex` **et** PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la seule mention de `DATABASE\_ERROR` est historique (`docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:641`, changement de contrat de la v0.13.x pour un débit contre une facture), qui reste vraie ; `details.message` n'apparaît dans aucun manuel. ⚠️ Un `grep DATABASE_ERROR` sur les `.tex` est aveugle : LaTeX écrit `DATABASE\_ERROR` ; greper `-F 'DATABASE\_ERROR'`.
- [ ] **T8. Documentation de l'API** (`docs/api-external.md`, une phrase, au paragraphe `:1163` du § *Accepter des propositions de rapprochement*) : une erreur de base sur une proposition rend `DATABASE_ERROR` (à rejouer), avec un `details.message` fixe qui ne dit pas la cause ; la cause est au journal du serveur ; seul le code fait foi. Le § PayPal (`:1258`), qui renvoie aux mêmes refus, et `:1410` (règlement groupé) ne se répètent pas. Pas d'annotation « depuis la version X » dans le corps.
- [ ] **T9. Gates** : gate ciblé entre deux passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(reconciliation_e2e)'` et les binaires touchés), **gate complet** avant tout push et avant `done` (base remise à zéro d'abord), **E2E Playwright complet** au dernier commit de code et avant tout push (CLAUDE.md § *E2E* ; kickoff de l'Epic 108, § *Gates*), même si aucun fichier du frontend n'est touché.

## Mutations (chacune doit faire rougir un test nommé)

- **M1.** Dans le constructeur, remettre `details: Some(json!({ "message": err.to_string() }))` : rouge **AC1, AC2, AC5 (b)**.
- **M2.** Retirer le `tracing::error!` du constructeur : rouge **AC3**.
- **M3.** Dans `db_refusal`, rendre l'interblocage 1213 en `Refusal::Failed(…)` au lieu de `Abort` : rouge **AC4**.
- **M4.** Dans `accept_one_rule`, ligne 5334, rétablir l'ancien `FailedProposal { error_code: "DATABASE_ERROR".to_string(), details: Some(json!({ "message": match &e { … } })) }` : rouge **AC5 (a) et (b)** et l'e2e `rule` d'AC2.
- **M5.** Faire rendre `error_code` par une chaîne interpolée (`format!("DATABASE_ERROR:{err}")`) : rouge **AC1**.
- **M6.** Dans `classify_db_error_to_failed_proposal`, supprimer le bras `INTERNAL_ERROR` (tout en `DATABASE_ERROR`) : rouge le test existant de `lettering_error_to_failed_proposal` (`lettering_errors_map_to_failed_proposals`, `reconciliation.rs:8287-8329`).
- **M7.** Changer la constante en `"erreur de base de données : {…}"` construite par `format!` avec `err` (ou modifier simplement son texte) : rouge **AC1** (égalité au littéral du test) et, pour la variante interpolée, **AC5 (b)**.

## Modules touchés

`kesh-api` seul en production : `routes/reconciliation.rs`, `routes/reconciliation_vat.rs`, `routes/provider_accept.rs`, `routes/reconciliation_group.rs` (doc-comments et un test) ; `wise.rs` et `stripe.rs` sont lus par la garde, non modifiés. Tests : `crates/kesh-api/tests/` (e2e et garde d'architecture). Documentation : `docs/api-external.md`. **Un module : règle de splitting non déclenchée.** Aucun handler migré (la garde `services_motif.rs` ne bouge pas). Ni frontend, ni i18n, ni migration.

## Recoupements

- Aucun autre epic du kickoff ne déclare `routes/reconciliation*.rs`, `provider_accept.rs`, `wise.rs` ni `stripe.rs` (kickoff de l'Epic 108, § *Fichiers et modules touchés*) ; l'Epic 109 (périodes déposées, contributeur) peut toucher `reconciliation_vat.rs` : **à confirmer par l'agent de Beat** avant le premier commit ; le changement y est localisé à une fonction.
- Les gardes `services_motif.rs` et `test_schema_guard.rs` ne sont pas concernées (aucun test ne monte le chemin des migrations).

## Cas rares : angles morts assumés

- Une panne de base **dans l'écriture même du journal** (`tracing`) ne se corrige pas ici.
- Un **interblocage absorbé** dans une proposition de `reconciliation.rs` (avant que le `ROLLBACK TO SAVEPOINT` en 1305 fasse rejouer le lot) écrit désormais une ligne `ERROR` au journal, alors que le lot est rejoué avec succès. Cas rare, sans effet sur les comptes : on ne le code pas (CLAUDE.md § *Les cas rares*).
- Un **client qui lisait** le texte de `details.message` d'un `DATABASE_ERROR` y lit désormais la phrase fixe : le champ garde son nom et son type (D1) ; le guide de l'API le dit (T8).

## Notes de version (v0.27.1, numéro provisoire)

Rapprochement bancaire par lot (et rapprochements des comptes PayPal, Wise et Stripe) : une erreur de base de données rencontrée sur une proposition ne recopie plus son texte technique dans la réponse de l'API ; la proposition est écartée avec le code `DATABASE_ERROR`, dont `details.message` est désormais une phrase fixe, le détail restant au journal du serveur. L'écran affichait déjà un message fixe : rien ne change pour l'utilisateur de l'interface. Sécurité (#936). Aucune migration.

## Dev Agent Record

*(à remplir : numéro de l'issue de D3, décompte des sites recompté depuis la source avec ses bornes, sortie des mutations, gate ciblé puis complet, E2E complet, copie de la recette de non-fuite hors dépôt.)*

## Change Log

- 2026-12-18 : **validation P1** (passe complète, contexte frais, Opus 5.5). Findings : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW**. MEDIUM : (F1) `wise.rs:1108` (`format!("{e:?}")` en `FX_RATE_INVALID`) manquait à l'inventaire et à D3 ; (F2) garde AC5 mal bâtie (fenêtre de trois lignes autour d'un `to_string()` qui aurait signalé `error_code: "DATABASE_ERROR".to_string()` du constructeur prescrit, clé `"message"` seule, quatre fichiers sans `wise.rs` ni `stripe.rs`) → deux verrous (a) unicité de `"DATABASE_ERROR"`, (b) corps des `json!` quelle que soit la clé, avec sondes ; (F3) prémisse de D1 et fait de Q1 inexacts (`:16` ne vise que `PROJECT_ARCHIVED` ; `:1163` et `:3647` parlent bien du `details.message` de la réconciliation) → D1 refondé sur `:3647`, conclusion inchangée, AC7 réécrit ; (F4) AC2 ne couvrait ni `db_refusal` (prestataires) ni les genres groupés → deux tests de plus ; (F5) T9 dispensait de l'E2E Playwright, contraire à CLAUDE.md et au kickoff → retiré. LOW : (F6) T8 visait `:1410` (règlement groupé) au lieu de `:1163` ; (F7) `context: &'static str` incompatible avec `classify_db_error_to_failed_proposal` → `&str` ; (F8) le grep de T7 était aveugle à `DATABASE\_ERROR` (mention historique à `mise-a-jour-de-kesh.tex:641`, conclusion « manuel vide » maintenue) ; (F9) ligne `ERROR` sur un interblocage absorbé → angle mort écrit ; (F10) AC1 annonçait « quatre classements » pour six, et M4 exigeait un e2e `rule` sur l'étape 13 sans le dire → précisé ; (F11) un test qui compare à la constante elle-même est vrai par construction → littéral dans le test, mutation M7. D1 à D3 intégrés au corps (constante fixée, constructeur, AC1 à AC8, T2, T3, T8, angles morts, notes de version). Rapport : `kesh-gate-logs/e108/108-1-validate-p1.md`. Statut `drafted`.
- 2026-12-18 : Q1 à Q3 réglées par l'orchestrateur (D1 : texte constant au lieu de `null`, ce qui ôte la question de rupture ; D2 ; D3 : issue séparée). Statut `drafted`, validation à suivre.
- 2026-12-18 : fiche créée (Sonnet 5.5), reprend la 106-10 ; inventaire relu dans le worktree ; trois questions à Guy (Q1 contrat, Q2 `PROJECT_ARCHIVED`, Q3 `{:?}` de `provider_accept.rs`).
