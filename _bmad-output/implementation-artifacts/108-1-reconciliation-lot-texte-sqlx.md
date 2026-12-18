# Story 108-1 : le rapprochement par lot ne recopie plus le texte d'une erreur de base au client

Status: drafted

*Fiche rédigée le 2026-12-18 (Sonnet 5.5), branche `epic/108-corrections-0271` (partie de `origin/main` à `7bbe9e61a`, Release 0.27.0). Reprend la 106-10. Issue **#936** (bug, **P1** : « Kesh se juge comme exposé à Internet », décision de Guy du 2026-12-04 ; confirmée P1 le 2026-12-15). Release visée : v0.27.1 (numéro provisoire), **sans migration**. Une issue par fiche ; module de production : **`kesh-api`** seul (un module, loin du plafond de cinq).*

## Décisions de l'orchestrateur (2026-12-18), à la place des questions de la rédaction

Les trois questions de la rédaction (conservées ci-dessous, pour mémoire) se règlent sans décision de produit :

- **D1 (ex-Q1) — le champ `details.message` reste, avec un texte constant.** `DATABASE_ERROR` rend `details: { "message": <texte fixe, sans rien d'interne> }` au lieu de `details: null`. Le guide de l'API décrit déjà `failed[].details.message` comme un **texte libre, non revu, dont seul le code fait foi** (`docs/api-external.md:16`) : changer son contenu n'est pas une rupture du contrat (§ *Versions de l'API* : seuls un renommage, une suppression, un type changé ou un champ devenu obligatoire en sont une). Le retirer aurait été une suppression, à classer par Guy ; le garder supprime la question. Release `c`, sans ⚠️. Le texte fixe suit la langue et la forme des autres `details.message` constants du même fichier (relire `PROJECT_ARCHIVED`).
- **D2 (ex-Q2) — `PROJECT_ARCHIVED` reste tel quel**, hors #936 : constante documentée, aucune fuite.
- **D3 (ex-Q3) — les cinq `{:?}` de `provider_accept.rs` vont à une issue séparée** (P3, ouverte par l'orchestrateur) ; la garde AC5 les nomme en exception, avec le numéro de l'issue, jusqu'à leur correction.

Partout où la suite de la fiche écrit `details: None`, `details == null` ou `details: null` pour `DATABASE_ERROR`, lire : **le texte constant de D1** (le constructeur, AC1 à AC4, AC7, T8, l'angle mort sur les clients). La chaîne témoin `secret-interne-xyz` ne doit toujours apparaître nulle part dans la réponse.

<details><summary>Questions de la rédaction (pour mémoire)</summary>

### Questions de la rédaction

**Q1. Retirer `details.message` d'un `DATABASE_ERROR` de `failed[]` est-il une rupture du contrat de l'API ?**

Faits relevés :
- `docs/api-external.md:1163` décrit `failed` comme `[{ bankTransactionId, errorCode, details }]` ; `:1410` dit seulement « une erreur de base est rendue dans `failed[]` (`DATABASE_ERROR`, à rejouer ; `INTERNAL_ERROR`, défaut à signaler) ». **Aucun passage ne documente `details.message` d'un `DATABASE_ERROR`** (grep de `details.message` dans `docs/api-external.md` : seules `:16` (voir Q2) et les lignes `INVOICE_NOT_PDF_READY` du lot de rappels, `:3647` à `:3650`, qui sont un autre lot et ne sont pas touchées).
- Le client officiel ne le lit pas : `frontend/src/lib/features/reconciliation/failed-proposal-label.ts:395-399` rend un libellé fixe pour `DATABASE_ERROR` ; `reminder-error-label.ts:65` ne lit `details.message` que pour `INVOICE_NOT_PDF_READY`.
- CLAUDE.md § *Versions de l'API* : une rupture est un « renommage, suppression, type changé, champ devenu obligatoire » ; la correction d'un comportement **contraire au contrat documenté** est annoncée ⚠️ et `b`. Ici le texte retiré n'a jamais été documenté, et le § *Pattern batch* (« `details` pour le contexte », `error_code` constant) le proscrit.

**Recommandation : ce n'est pas une rupture, sans ⚠️, release `c`.** Le champ est un texte de diagnostic non documenté, d'ailleurs en variantes d'erreur SQLx (donc instable par nature) ; aucun client ne peut raisonnablement en dépendre. Le kickoff de l'Epic 108 l'avait déjà écrit (« change le texte d'un champ »). Pour fermer le doute **sans promettre ce que le code ne fait pas**, la story **documente** le comportement au guide de l'API (tâche T8) : `DATABASE_ERROR` rend `details: null`, la cause est au journal du serveur. Les notes de version le disent en une phrase (sans ⚠️). Si Guy préfère classer en rupture, la release devient `b` (0.28.0) avec ⚠️ en tête des notes, et la section *Notes de version* change ; le code et les tests sont identiques.

**Q2. Le texte du refus `PROJECT_ARCHIVED` (`details.message`) reste-t-il ?** `reconciliation.rs:948-949, 958-962` : il recopie la chaîne `DbError::IllegalStateTransition` produite par `kesh-db/src/repositories/projects.rs:118-120` (« le projet analytique est archivé », une constante, **aucun texte SQLx**). Elle est **documentée** comme libellé libre non revu, « seul le code fait foi » (`docs/api-external.md:16`) et pilotée par le test `reconciliation_rules_e2e.rs:1755-1816` (code seulement). **Recommandation : la laisser, hors périmètre de #936** (pas de fuite interne, contrat documenté) ; une issue de nettoyage la retirera quand Guy voudra. Alternative à Guy : l'inclure ici (un site de plus, trivial).

**Q3. Les `{:?}` de `provider_accept.rs` (voir inventaire, § B) font-ils l'objet de cette story ?** Ils recopient le `Debug` d'un enum Rust interne (erreur de calcul de cours, refus de conversion) ; ce **n'est pas un texte SQLx** et ne relève pas de #936 tel qu'écrit. **Recommandation : une issue séparée** (« une issue par problème », P3 : texte interne Rust visible par un client, aucune donnée de base), à ouvrir par l'orchestrateur (rafale limitée), non traitée ici. Si Guy les veut dans #936, T3 gagne trois sites.


</details>

## Origine

#936 (relevée à la 33-4) : `failed[].details.message` de `POST /reconciliation/accept` reprend le texte de l'erreur de base ; attendu : un `error_code` canonique, aucun texte interne dans la réponse, le détail au journal du serveur. Les numéros de lignes du kickoff (`880, 2471, 2535, 2738, 2780, 2841, 2874`) **sont périmés** (la PR #1997 est entrée dans `main` ; le fichier a 8915 lignes) : l'inventaire ci-dessous est relu dans ce worktree.

## Prémisse vérifiée au code

- `DbError::Sqlx(sqlx::Error)` s'affiche `« Erreur SQLx : {0} »` (`kesh-db/src/errors.rs:3228-3229`) ; les variantes de contrainte affichent leur texte brut (`Contrainte d'unicité violée : {0}`, `de clé étrangère`, `CHECK`, `kesh-db/src/errors.rs:1575-1583`). `kesh-db/src/errors.rs:1557-1559` : « Les messages `Display` sont destinés au logging serveur uniquement… Ne jamais exposer le `Display` au frontend. » La fuite est donc plus large que SQLx : noms de contrainte, de table, fragments de requête, valeurs.
- Le motif correct existe déjà dans le fichier : `classify_db_error_to_failed_proposal` (`reconciliation.rs:2889-2919`) rend `INTERNAL_ERROR` sans `details` après `tracing::error!("{context} : {err}")` pour les erreurs structurelles ; le lot de rappels fait de même (`invoice_email.rs:1090-1099`, `BatchItemError::infra` : `tracing::error!` puis code seul).
- `failed-proposal-label.ts:395-399` : `DATABASE_ERROR` a déjà son libellé fixe côté client, qui n'emploie pas `details.message` ; le code reste **`DATABASE_ERROR`** (le client, `docs/api-external.md:1410` et les tests `paypal_reconciliation_e2e.rs:2519` le connaissent ; **l'`error_code` ne change pas**).

## Inventaire clos des sites (lu le 2026-12-18)

Critère : tout site qui place dans une réponse HTTP, ou dans un `failed[]`, le `Display`/`Debug` d'une erreur interne. Balayage : `grep -rnE '"message"'`, `to_string()`/`format!("{e…}")` près de `details`/`Validation(`, sur **tout** `crates/kesh-api/src/` (pas seulement `routes/reconciliation.rs`).

### A. Dans le périmètre de #936 : `DATABASE_ERROR` avec `details.message = <Display d'une DbError / sqlx::Error>`

1. **`routes/reconciliation.rs`, 43 sites** (`grep -nE '"message": (match|[a-z]+\.to_string\(\))' ` sous la ligne 8071, début de `mod tests`), lignes : 1014 (`project_error_to_failed_proposal`, bras `_`), 2853 (`claim_account_failed_proposal`), 2917 (`classify_db_error_to_failed_proposal`, bras `other`), 3120, 3162, 3223, 3256, 3329, 3364, 3410, 3424, 3490, 3535, 3559, 3660, 3674, 3704, 3759, 3824, 3871 (`accept_one_invoice` et ses assistants), 4079 (`supplier_payment_error_to_failed_proposal`), 4108, 4154 (fermeture locale `database_error` de `accept_one_supplier_invoice`, **trois appels** : 4174, 4307, 4340), 4430, 4465, 4516, 4569, 4629, 4708, 4758, 4862, 4892, 4932 (`accept_one_split` et assistants), 5004, 5056, 5117, 5165, 5197, 5262, 5334 (**forme `match &e { DbError::Sqlx(inner) => inner.to_string(), other => other.to_string() }`**), 5358, 5401, 5437 (`accept_one_rule`).
2. **`routes/reconciliation_vat.rs:347-352`** : fonction locale `database_error(bank_transaction_id, e: &dyn Display)`, **huit appels** (448, 478, 521, 538, 584, 591, 621, 643). Même motif, même défaut, même route (`POST /reconciliation/accept`, geste du décompte de TVA).
3. **`routes/provider_accept.rs:709-722`** : `db_refusal` (forme `match &e { DbError::Sqlx(inner) => inner.to_string(), other => other.to_string() }`), seul passage des erreurs de base des routes de réconciliation PayPal, Wise et Stripe vers `failed[]` (commentaire `:707-708`). Même motif, même défaut.
4. **`routes/reconciliation_group.rs:243-262`** : **aucun site propre** ; `group_error_to_failed_proposal` délègue à `classify_db_error_to_failed_proposal` (site A.1 : 2917), donc corrigé par le même changement. Son doc-comment (`:248-249`) et celui du test `:1040-1042` décrivent l'ancien comportement : à réécrire.

Total : **43 + 1 (fonction `database_error` de reconciliation_vat) + 1 (`db_refusal`) = 45 définitions**, plus 11 appels de fermetures/fonctions locales (3 + 8) qui n'ont pas de site propre. À recompter par `grep` après le patch : le décompte attendu de `"message": <Display>` dans les trois fichiers est **zéro** (T2).

### B. Hors périmètre de #936, à nommer (issue séparée ou angle mort assumé)

- **`provider_accept.rs:1717, 1781, 1814, 2394, 2429`** : `format!("{e:?}")` d'une erreur de calcul de cours (`rate_from_chf`, `EchecCours::Invalide`, `PlanError::RateInvalid`) et `format!("{other:?}")` d'une `ConversionErrorKind` non-base (`Core`, `TransitUnbalanced`, `Validation`), dans `details.message` des refus `FX_RATE_INVALID` et `VALIDATION_ERROR` (`reason = "conversion_refused"`). `Debug` d'un enum Rust interne, **sans SQLx** : Q3 (issue séparée recommandée).
- **`reconciliation.rs:948, 958-962`** (`PROJECT_ARCHIVED`) : constante documentée, Q2.
- **`AppError::Validation(format!("… {e}"))`** (`supplier_invoices.rs:1189`, `journal_entries.rs:1102`, `services/ecritures.rs:106,119`, `services/postes_ouverts.rs:66`, `wise_imports.rs`, `provider_imports.rs`, `admin.rs:377,396`, `bank_accounts.rs:653,671`, `companies.rs:626`, `company_invoice_settings.rs:422-434`, `onboarding.rs:661`, `util.rs:281`) : tous ces `e` sont des erreurs d'**analyse d'une entrée de l'utilisateur** (IBAN, décimal, date, multipart, gabarit de numérotation) et le texte aide à corriger l'entrée ; **aucune `DbError` ni `sqlx::Error`** (relu site par site). Pas de fuite interne : hors périmètre.
- **`AdminFullImportFailed` et consorts** : leur `detail` va à `tracing::error!` et la réponse est un texte traduit fixe (`errors.rs:4766-4800`) ; test témoin `errors.rs:10521-10543`. Fermé.
- **`routes/onboarding.rs:283, 338`** (`AppError::Internal(format!("… {e}"))`) : `AppError::Internal` ne montre pas son texte au client (le détail va au journal, `errors.rs` en-tête `:1-6`). Fermé.
- **Autres lots `{ accepted, failed }`** : `vat_recoding.rs:438-448` (`code_d_element(e)` + `details_d_element`), `accounts.rs:1351-1403` (`refusal` : `e.error_code()`), `payment_batches.rs:329-336` (`PaymentBatchFailedItem`, détails contextuels), `invoice_email.rs:1090-1099` (`infra`) : **aucun ne place un `Display` dans la réponse** ; relu. Fermé. La route `stripe.rs:452-475` passe par `FailedProposal` avec des `details` contextuels seulement.
- **Chemins HTTP unitaires** (`POST /reconciliation/manual`, `/split`, rejet) : erreurs en `AppError::Database`, rendues génériquement par `errors.rs` ; hors lot, hors #936.

## Conception

1. **Un seul constructeur, DRY** : dans `routes/reconciliation.rs`, `pub(super) fn database_error_failed_proposal(bank_transaction_id: i64, context: &'static str, err: &dyn std::fmt::Display) -> FailedProposal` : `tracing::error!(bank_transaction_id, context, error = %err, "rapprochement par lot : erreur de base, proposition écartée")` puis `FailedProposal { bank_transaction_id, error_code: "DATABASE_ERROR".to_string(), details: None }`. `error_code` reste la **constante** `"DATABASE_ERROR"` (pattern batch : jamais une chaîne interpolée). `context` est un littéral qui nomme le geste et l'étape (par exemple `"accept_one_invoice : lecture de la facture"`), pour retrouver l'étape au journal sans le texte au client.
2. **Les 45 définitions du § A** appellent ce constructeur ; les fermetures et fonctions locales (`reconciliation.rs:4151-4155`, `reconciliation_vat.rs:347-352`) deviennent de minces appelants (ou disparaissent) ; `db_refusal` (`provider_accept.rs:709`) l'appelle aussi, **l'interblocage restant `Refusal::Abort`** (`:710-712`, inchangé : un interblocage est rejoué par le lot, `docs/api-external.md:1410`). Le bras structurel de `classify_db_error_to_failed_proposal` (`INTERNAL_ERROR` sans détail) est inchangé.
3. **Aucun nouveau code d'erreur, aucune clé i18n** : le libellé client de `DATABASE_ERROR` existe (`failed-proposal-label.ts:395-399` ; quatre locales déjà). Aucune migration. Le frontend n'est pas touché.
4. **Les `FailedProposal` d'autres codes gardent leurs `details` contextuels** (identifiants, dates, raisons) : seul le `Display` d'erreur interne sort.
5. **Garde contre la récidive** : un test d'architecture (voir AC5) interdit à `routes/reconciliation*.rs` et `routes/provider_accept.rs` de reconstruire `"message": …to_string()` ; il part du **symptôme** (le motif textuel), non d'une liste de sites (CLAUDE.md § *Inventorier les sites NON RÉSOLUS*).

## Critères d'acceptation

- **AC1.** Pour **chaque** forme de site du § A, une erreur de base **identifiable** (`DbError::Sqlx(sqlx::Error::Protocol("secret-interne-xyz"))`, `DbError::UniqueConstraintViolation`/équivalent portant un nom de contrainte) rend `error_code == "DATABASE_ERROR"`, **`details == null`**, et la **chaîne témoin `secret-interne-xyz` n'apparaît nulle part** dans le JSON sérialisé de la réponse. Tests unitaires du constructeur et des quatre classements (`project_error_to_failed_proposal`, `classify_db_error_to_failed_proposal` (par `lettering_error_to_failed_proposal` et `group_error_to_failed_proposal`), `claim_account_failed_proposal`, `db_refusal`, `supplier_payment_error_to_failed_proposal`, la fonction de `reconciliation_vat.rs`).
- **AC2.** **Bout en bout, `POST /reconciliation/accept`** (une proposition par type : `invoice`, `supplier_invoice`, `split`, `rule`, geste de TVA) : une panne de base provoquée en cours de lot (déclencheur `BEFORE UPDATE`/`INSERT` qui lève `SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'secret-interne-xyz'`, posé par le `#[sqlx::test]` sur la table écrite à l'étape visée) donne `200`, la proposition en `failed[]` avec `errorCode = "DATABASE_ERROR"` et `details = null`, **le corps entier ne contient pas `secret-interne-xyz`**, et les autres propositions du même lot passent. Au moins un test par type de proposition.
- **AC3.** **Le détail va au journal** : un test capture la sortie `tracing` (abonné de test) d'une panne et constate que la ligne d'erreur contient le texte interne **et** `bank_transaction_id` **et** le `context`. Le journal garde le texte ; la réponse non.
- **AC4.** **L'interblocage est inchangé** : `db_refusal` rend toujours `Refusal::Abort` pour l'erreur 1213 (test existant conservé), jamais un `failed[]`.
- **AC5.** **Garde d'architecture** : un test (dans `crates/kesh-api/tests/`, à côté de `services_motif.rs`, lisant les sources `routes/reconciliation.rs`, `reconciliation_vat.rs`, `reconciliation_group.rs`, `provider_accept.rs` avec les commentaires retirés comme le fait `sans_commentaires` de `services_motif.rs`) échoue si une ligne de production contient `"message"` à moins de trois lignes d'un `to_string()` / `{e}` / `{e:?}` / `{err}`, **sauf** les lignes déclarées exceptions nommées (Q2 : `PROJECT_ARCHIVED` ; Q3 : les `{:?}` de `provider_accept.rs` tant qu'ils ne sont pas traités). Une sonde positive prouve que la garde voit un site de test (CLAUDE.md : un contrôle « vide » se prouve).
- **AC6.** **Aucune régression de contrat sur les autres codes** : les tests existants des refus métier (`PERIOD_LOCKED`, `ACCOUNT_FROZEN`, `LATER_FISCAL_YEAR_CLOSED`, `PROJECT_ARCHIVED`, `RECONCILIATION_*`) passent inchangés ; un test de non-régression conserve les `details` de `ACCOUNT_FROZEN` et `PROJECT_ARCHIVED`.
- **AC7.** `docs/api-external.md` dit que `DATABASE_ERROR` rend `details: null` et que la cause est au journal du serveur (T8) ; `grep -n "details.message" docs/api-external.md` ne nomme plus que `PROJECT_ARCHIVED` (si Q2 reste) et `INVOICE_NOT_PDF_READY`.
- **AC8.** **Recompte** : après le patch, `grep -cE '"message": (match|[a-z]+\.to_string\(\))' crates/kesh-api/src/routes/{reconciliation,reconciliation_vat,provider_accept,reconciliation_group}.rs` donne zéro pour la production (les tests peuvent le citer en témoin). Le décompte de la tâche T2 est écrit dans le Dev Agent Record avec ses bornes.

## Tâches (tests d'abord)

- [ ] **T1. Tests rouges** : AC1 (unitaires de chaque classement), AC3 (journal), AC4, AC6 ; AC2 en e2e (`crates/kesh-api/tests/reconciliation_e2e.rs` et `reconciliation_vat_liability_e2e.rs`, déclencheurs SQL posés par le test) ; AC5 (garde, d'abord rouge sur le code actuel). Chaque test est rouge **avant** T2 (le lancer et le consigner).
- [ ] **T2. Constructeur** `database_error_failed_proposal` et remplacement des **45 définitions** (A.1, A.2, A.3) ; réécrire les doc-comments périmés (`reconciliation_group.rs:248-249`, `:1040-1042`, `reconciliation.rs` les commentaires qui annoncent « `DATABASE_ERROR` avec `details.message` »). **Mettre à jour les deux tests qui exigent aujourd'hui le message** : `reconciliation.rs:8324-8329` (`d["message"].as_str().is_some()` devient `details.is_none()`) et `reconciliation_group.rs:1057` (`sql.details.unwrap()["message"].is_string()` devient `details.is_none()`) : ces assertions **vérifient la fuite**, elles s'inversent.
- [ ] **T3.** (Seulement si Q3 est tranchée « dans #936 ») : les cinq `{:?}` de `provider_accept.rs`. Sinon : l'orchestrateur ouvre l'issue séparée (rafale limitée) et le test AC5 la nomme en exception.
- [ ] **T4. Propagation (grep du symptôme sur tout le dépôt, CLAUDE.md § *Propagation post-patch*)** : `"message": .*to_string()`, `DATABASE_ERROR` avec « message » dans les commentaires, fiches des stories 25-4, 27-4, 33-4, 71-x citant le comportement, tests du frontend simulant un `details.message` de `DATABASE_ERROR` (`frontend/tests/e2e/reconciliation-group.spec.ts:915` est un `500` de simulation, hors sujet : à confirmer au grep).
- [ ] **T5. Recette de non-fuite** (sur une installation jetable, **jamais la base du NAS**) : poser le déclencheur d'AC2 sur une base de démonstration, accepter un lot, lire le corps brut de la réponse (capture d'écran de la réponse et du journal hors dépôt, `kesh-gate-logs/e108/`). **Aucun contrôle visible nouveau** : pas de capture d'interface.
- [ ] **T6. Mutations** (voir ci-dessous), puis restauration **en touchant le fichier** (cargo garde le binaire muté).
- [ ] **T7. Manuel** : **aucune règle visible ne change pour l'utilisateur ; la tâche Manuel est vide, et c'est dit ici explicitement.** Justification : l'écran affiche déjà le libellé fixe de `DATABASE_ERROR` (`failed-proposal-label.ts:395-399`) et jamais le `details.message` ; `grep -rn "DATABASE_ERROR\|details.message" docs/manual/fr/` ne retourne **rien** (relu le 2026-12-18) ; aucun refus, borne, ordre d'imputation, effet comptable ou droit ne change. Si un doute naît en cours de story, ce serait une phrase unique dans le chapitre existant des erreurs ; ne rien écrire sinon (consigne de Guy du 2026-12-15 : pas de répétition).
- [ ] **T8. Documentation de l'API** (`docs/api-external.md`, une phrase, à côté de `:1410`) : `DATABASE_ERROR` rend `details: null` ; la cause est au journal du serveur ; seul le code fait foi. Pas d'annotation « depuis la version X » dans le corps (le CHANGELOG et l'annexe disent l'historique).
- [ ] **T9. Gates** : gate ciblé entre deux passes (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(reconciliation_e2e)'` et les binaires touchés), **gate complet** avant tout push et avant `done` (base remise à zéro d'abord). Pas d'E2E Playwright à rejouer pour un changement purement serveur *si* aucun fichier du frontend n'est touché ; l'écrire au Dev Agent Record au lieu de l'affirmer.

## Mutations (chacune doit faire rougir un test nommé)

- **M1.** Dans le constructeur, remettre `details: Some(json!({ "message": err.to_string() }))` : rouge **AC1, AC2, AC5**.
- **M2.** Retirer le `tracing::error!` du constructeur : rouge **AC3**.
- **M3.** Dans `db_refusal`, rendre l'interblocage 1213 en `Refusal::Failed(…)` au lieu de `Abort` : rouge **AC4**.
- **M4.** Dans un seul des 45 sites (par exemple `accept_one_rule`, ligne 5334), recopier l'ancienne forme `match &e { … }` : rouge **AC5** (la garde, qui part du symptôme) **et** l'e2e correspondant d'AC2.
- **M5.** Faire rendre `error_code` par une chaîne interpolée (`format!("DATABASE_ERROR:{err}")`) : rouge **AC1** (le code doit valoir la constante exacte).
- **M6.** Dans `classify_db_error_to_failed_proposal`, supprimer le bras `INTERNAL_ERROR` (tout en `DATABASE_ERROR`) : rouge `lettering_error_to_failed_proposal` (test existant `reconciliation.rs:~8300`).

## Modules touchés

`kesh-api` seul en production : `routes/reconciliation.rs`, `routes/reconciliation_vat.rs`, `routes/provider_accept.rs`, `routes/reconciliation_group.rs` (doc-comments et un test) ; tests : `crates/kesh-api/tests/` (e2e et garde d'architecture). Documentation : `docs/api-external.md`. **Un module : règle de splitting non déclenchée.** Pas de `state.pool` lu dans un handler migré (la garde `services_motif.rs` ne bouge pas : aucun handler n'est migré ici). Ni frontend, ni i18n, ni migration.

## Recoupements

- Aucun autre epic du kickoff ne déclare `routes/reconciliation*.rs` ni `provider_accept.rs` (kickoff de l'Epic 108, § *Fichiers et modules touchés*) ; l'Epic 109 (périodes déposées, contributeur) peut toucher `reconciliation_vat.rs` : **à confirmer par l'agent de Beat** avant le premier commit ; le changement y est localisé à une fonction.
- Les gardes `services_motif.rs` et `test_schema_guard.rs` ne sont pas concernées (aucun test ne monte le chemin des migrations).

## Cas rares : angles morts assumés

- Une panne de base **dans l'écriture même du journal** (`tracing`) ne se corrige pas ici.
- Un **client qui lisait** `details.message` d'un `DATABASE_ERROR` reçoit `null` : contrat non documenté (Q1) ; la phrase du guide (T8) le dit.

## Notes de version (v0.27.1, numéro provisoire)

Rapprochement bancaire par lot (et rapprochements des comptes PayPal, Wise et Stripe) : une erreur de base de données rencontrée sur une proposition ne recopie plus son texte technique dans la réponse de l'API ; la proposition est écartée avec le code `DATABASE_ERROR` (sans `details`), le détail restant au journal du serveur. L'écran affichait déjà un message fixe : rien ne change pour l'utilisateur de l'interface. Sécurité (#936). Aucune migration.

## Dev Agent Record

*(à remplir : décompte des sites recompté depuis la source avec ses bornes, sortie des mutations, gate ciblé puis complet, capture de la recette de non-fuite hors dépôt.)*

## Change Log

- 2026-12-18 : Q1 à Q3 réglées par l'orchestrateur (D1 : texte constant au lieu de `null`, ce qui ôte la question de rupture ; D2 ; D3 : issue séparée). Statut `drafted`, validation à suivre.
- 2026-12-18 : fiche créée (Sonnet 5.5), reprend la 106-10 ; inventaire relu dans le worktree ; trois questions à Guy (Q1 contrat, Q2 `PROJECT_ARCHIVED`, Q3 `{:?}` de `provider_accept.rs`).
