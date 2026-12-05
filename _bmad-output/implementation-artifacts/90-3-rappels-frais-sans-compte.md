# Story 90-3 : Rappels — un niveau avec frais exige le compte des frais (#1876)

Status: drafted (fiche rédigée le 2026-12-05 ; validation à faire ; **questions Q1 et Q2 à Guy**, § *Questions au Project Lead*)

*Epic 90 (corrections nées de l'audit de l'interface), première story ; issue [#1876](https://github.com/guycorbaz/kesh/issues/1876), **P2**, milestone v0.25.0. Branche `story/90-3-rappels-frais-sans-compte`, partie de `origin/epic/90-corrections-audit-interface` à `d7e4f0942` (l'epic a repris `main` v0.24.1). **Aucune migration.** Précède la 91-1a (Paramètres en onglets), qui déplace `settings/dunning`. La lecture des réglages Rappels par le Comptable (décision A3 de l'audit) est portée par la 91-1b, **pas ici**.*

## Story

En tant qu'administrateur, je veux que Kesh refuse d'enregistrer des frais de rappel tant que le compte de produit des frais n'est pas désigné, afin que le Comptable ne découvre jamais, au moment d'enregistrer un règlement, un refus qu'il ne peut pas corriger.

## Le défaut, au code (lu à `d7e4f0942`)

1. **Un niveau avec frais s'enregistre sans compte.** `create_dunning_level` (`crates/kesh-api/src/routes/dunning_levels.rs:109-155`) ne contrôle que le délai et les bornes des frais (`validate_delay`, `validate_fee`, l. 114-115, puis `dunning_levels::create_for_company`, l. 129). `update_dunning_level` (l. 158-213) fait de même (l. 164-165). Aucun des deux ne lit `company_dunning_settings.fee_income_account_id`.
2. **Le compte s'efface alors que des niveaux portent des frais.** `company_dunning_settings::update` (`crates/kesh-db/src/repositories/company_dunning_settings.rs:73-176`) contrôle un compte **désigné** (l. 106-127) ; « effacer la désignation (`Some(None)`) ne l'est pas » (commentaire l. 106-107). Rien ne regarde les niveaux.
3. **Les niveaux d'origine portent des frais, sans compte.** `DEFAULT_LEVELS = [(10, "0.00"), (10, "20.00"), (10, "40.00")]` (même fichier, l. 236), posés par `ensure_seeded_in_tx` (l. 253-299) au **premier accès**, c'est-à-dire au premier `GET /api/v1/company/dunning-settings` (`routes/company_dunning_settings.rs:65-66`) **ou** à la première liste des factures à rappeler (`crates/kesh-db/src/repositories/dunning_eligibility.rs:76`), que lit **tout rôle**. Un Comptable peut donc envoyer un rappel à 20.00 de frais sur une installation où personne n'a ouvert les réglages. Le manuel d'administration l'écrit comme un fait (`docs/manual/fr/chapitres/administration/premier-demarrage.tex:349` : « Les niveaux fournis d'origine portent des frais : l'avertissement apparaît donc sur toute installation jusqu'à la désignation du compte »).
4. **Le refus tombe trop tard, sur le mauvais rôle.** Le règlement qui porte des frais lit le compte au moment d'écrire (`fee_income_account_for_write`, `company_dunning_settings.rs:215-232`) et refuse, `DbError::DunningFeeAccountNotConfigured` → `400 DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` (`crates/kesh-api/src/errors.rs:7089-7096`) ; au rapprochement, `failed[]` (`routes/reconciliation.rs:3108-3117`, `routes/reconciliation_group.rs:488-491`). Le Comptable n'a pas accès à `settings/dunning` (garde Administrateur, `+page.ts`). Le message du serveur lui dit « choisissez-en un dans Paramètres → Rappels débiteurs » (`errors.rs:7094`, clé `error-dunning-fee-account-not-configured`, quatre catalogues, l. 401), page qu'il ne peut pas ouvrir. Les avis de l'écran renvoient déjà à l'Administrateur (`FeeAccountMissingNotice.svelte:37-43`) ; le message du serveur, non.
5. **L'écran sait, mais n'empêche rien.** `settings/dunning/+page.svelte:103-111` (`feeAccountWarning`) avertit dès qu'un niveau **enregistré** porte des frais sans compte utilisable, « sans rien bloquer » (décision D32 de la 67-1b).

**Ce qui n'ouvre pas d'autre chemin (lu)** : le rappel unitaire ne peut pas dépasser les frais de son niveau (`reminder_fee`, `routes/dunning_reminders.rs:135-145`, refus si `f > level_fee`) ; le lot prend les frais du niveau. Des niveaux tous à 0.00 ne produisent donc aucun rappel avec frais.

## Variante retenue : un refus, au serveur

La plus simple (règle « au premier recyclage, proposer la variante simple », et audit C4 approuvé par le Project Lead le 2026-12-04) : **des frais de rappel ne s'enregistrent pas sans compte de produit des frais utilisable**. Pas de compte proposé d'office, pas de création de compte, pas de correction automatique des données existantes.

**L'invariant** : *un niveau dont les frais dépassent 0.00 n'existe que si un compte de produit des frais utilisable est désigné.* Ensemble clos des sites qui écrivent un niveau ou le compte, chacun résolu ou déclaré :

| Site | Traitement |
|---|---|
| `POST /api/v1/dunning-levels`, frais > 0 | **refusé** sans compte utilisable (AC 1) |
| `PUT /api/v1/dunning-levels/{id}`, frais > 0 | **refusé** sans compte utilisable, même si seul le délai change (AC 2) |
| `PUT /api/v1/company/dunning-settings`, `feeIncomeAccountId: null` | **refusé** tant qu'un niveau porte des frais (AC 3) |
| seed des niveaux d'origine (`ensure_seeded_in_tx`) | **Q1** : niveaux d'origine à 0.00 (recommandé, AC 4) |
| `DELETE` d'un niveau ; frais ramenés à 0.00 ; grâce seule (`feeIncomeAccountId` absent) | jamais refusés |
| compte désigné archivé (confirmation `ACCOUNT_DESIGNATED_IN_SETTINGS`), rendu non imputable ou retypé après coup | **angle mort assumé, écrit au manuel** (AC 7) : l'avertissement de l'écran et le refus du règlement restent le filet |
| données existantes (installation déjà seedée, frais sans compte) | **rien n'est réécrit** ; l'avertissement de l'écran reste ; notes de version (AC 8) |
| niveaux ramenés à 0.00, compte effacé, puis règlement d'un rappel **déjà envoyé** avec frais | **angle mort assumé, écrit au manuel** (cas rare, ne fausse pas les comptes : le règlement est refusé, rien n'est écrit) |
| restauration d'une sauvegarde, import d'installation | les données entrent telles quelles ; même filet |
| course entre deux administrateurs (l'un efface le compte, l'autre ajoute des frais) | sérialisée par le verrou sentinelle (T2) ; non testée, angle mort assumé |

« Utilisable » a le sens de `fee_income_account_for_write` : désigné, de la société, actif, imputable, de produit, en CHF. Le contrôle **réutilise** cette fonction (DRY), dans la transaction de l'écriture du niveau, sous le verrou sentinelle déjà pris (`dunning_levels.rs:122`, `:172`).

## Critères d'acceptation

1. **Création refusée.** `POST /api/v1/dunning-levels` avec `feeAmount > 0` alors qu'aucun compte de produit des frais utilisable n'est désigné → **400 `DUNNING_FEE_ACCOUNT_REQUIRED`**, message traduit (AC 5) ; **rien n'est écrit** (aucun niveau, aucune ligne `dunning_level.created` au journal d'audit). Avec `feeAmount = 0.00`, la création passe (201) sans compte. Avec un compte utilisable désigné, frais > 0 → 201 comme avant.
2. **Modification refusée.** `PUT /api/v1/dunning-levels/{id}` avec `feeAmount > 0` sans compte utilisable → 400 `DUNNING_FEE_ACCOUNT_REQUIRED`, niveau et version inchangés, aucun audit. La règle juge les frais **demandés**, non leur variation : un niveau déjà enregistré à 20.00 (donnée existante) dont on ne change que le délai est refusé ; ramené à 0.00, il passe. Un compte désigné mais devenu inutilisable (archivé, non imputable…) vaut « non désigné ».
3. **Effacement du compte refusé.** `PUT /api/v1/company/dunning-settings` avec `feeIncomeAccountId: null` alors qu'au moins un niveau porte des frais > 0 → 400 `DUNNING_FEE_ACCOUNT_REQUIRED`, réglages et version inchangés, aucun audit. Tous les niveaux à 0.00 (ou aucun niveau) → l'effacement passe comme avant. `feeIncomeAccountId` **absent** (période de grâce seule) n'est jamais refusé par cette règle, même sur des données existantes qui la violent.
4. **Niveaux d'origine (selon Q1 ; recommandé)** : le seed pose les trois niveaux **à 0.00 de frais**, délais inchangés (10, 10, 10). L'administrateur fixe les frais après avoir désigné le compte. Un seed déjà fait n'est pas rejoué (`seeded_at`), et les niveaux existants ne sont pas touchés. *Si Guy choisit de garder 20.00 et 40.00 (Q1, option B), cet AC tombe et l'angle mort « installation neuve » s'écrit au manuel.*
5. **Messages.** Clé neuve `error-dunning-fee-account-required`, quatre catalogues (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), repli français dans `errors.rs`. Proposition fr-CH : « Des frais de rappel exigent un compte de produit des frais de rappel utilisable : désignez-le d'abord dans la section « Compte de produit des frais de rappel », ou laissez les frais à 0.00. » Le message `error-dunning-fee-account-not-configured` (refus du règlement) **nomme l'Administrateur comme recours** : « … aucun compte de produit des frais de rappel utilisable n'est désigné : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs. » (quatre catalogues, et le repli de `errors.rs:7094`).
6. **Écran des réglages.** Le refus du serveur s'affiche **sous le formulaire du niveau** (`dunning-form-error`, chemin déjà câblé `+page.svelte:245`), formulaire ouvert, saisie conservée ; le refus de l'effacement s'affiche sous le sélecteur du compte (`dunning-fee-account-error`, `:184`), le sélecteur revenant au compte enregistré après rechargement des réglages. Aucun contrôle neuf ; l'avertissement `dunning-fee-account-warning` reste pour les données existantes et le compte devenu inutilisable, son texte ajusté (« … tout paiement qui comprend des frais sera refusé, et les niveaux avec frais ne s'enregistrent plus, tant qu'un compte n'est pas désigné. »), quatre catalogues.
7. **Manuel** (tâche T6) : chaque règle visible ci-dessus est écrite.
8. **Contrat de l'API** : `docs/api-external.md` dit le refus neuf sur les trois routes et ajoute la ligne `DUNNING_FEE_ACCOUNT_REQUIRED` au tableau des codes (près de la l. 1767) ; les *Notes de version* de la fiche l'annoncent ⚠️ (refuser ce qui était accepté) et disent aux administrateurs d'une installation existante de désigner le compte ou de ramener les frais à 0.00.
9. **Rien d'autre ne change** : le règlement, le rapprochement, le règlement groupé, le rappel unitaire et le lot gardent leur comportement ; leurs tests passent sans modification autre que celle qu'impose l'AC 1 à 4 à leurs préparatifs (T5).

## Tâches

- [ ] **T0 — Recontrôles** : relire les lignes citées au § *Le défaut* sur la tête de la branche ; si l'Epic 91 ou un autre epic a touché `settings/dunning` ou les routes, le dire au Dev Agent Record.
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1876`) :
  - `crates/kesh-api/tests/dunning_config_e2e.rs` : création frais > 0 sans compte → 400 `DUNNING_FEE_ACCOUNT_REQUIRED`, `SELECT COUNT(*)` des niveaux et des lignes d'audit inchangé ; création à 0.00 sans compte → 201 ; création frais > 0 avec compte → 201 ; modification frais > 0 sans compte → 400, version inchangée ; modification à 0.00 → 200 ; compte désigné puis archivé (`UPDATE accounts SET active = FALSE` dans le test) → création frais > 0 refusée ; `PUT dunning-settings` à `null` avec un niveau à frais → 400, `feeIncomeAccountId` relu inchangé ; même `PUT` avec tous les niveaux à 0.00 → 200 ; `PUT` grâce seule (champ absent) sur un niveau à frais sans compte → 200.
  - `crates/kesh-db/tests/company_dunning_settings_repository.rs` (si Q1 = A) : `seed_creates_three_levels_and_stamps_seeded_at` attend trois niveaux à `0.00` (l'assertion `"40.00"`, l. 136, change).
  - `frontend/src/routes/(app)/settings/dunning/dunning-page.test.ts` : refus 400 au `POST` simulé → message sous le formulaire, formulaire ouvert, frais saisis conservés ; `dunning-fee-account-page.test.ts` : refus de l'effacement → `dunning-fee-account-error` affiché.
  - Les tests existants qui créent ou modifient un niveau à frais sans compte (`create_level_rbac`, `dunning_config_e2e.rs:190` et `:327`, d'autres à inventorier par `grep -rn 'feeAmount\|fee_amount' crates/kesh-api/tests/dunning_*`) rougissent ici : c'est attendu, ils s'adaptent en T5.
- [ ] **T2 — Serveur** (`kesh-db`, `kesh-api`) :
  - `DbError::DunningFeeAccountRequired` (`crates/kesh-db/src/errors.rs`, près de l. 1950 ; code l. 3107), mappé en 400 `DUNNING_FEE_ACCOUNT_REQUIRED` dans `errors.rs` de `kesh-api` (près de l. 7089).
  - Une fonction du repository `company_dunning_settings`, documentée, qui, dans la transaction appelante, rend `DunningFeeAccountRequired` quand `fee > 0` et que `fee_income_account_for_write` rend `DunningFeeAccountNotConfigured` (aucune autre erreur n'est convertie). Appelée par `create_dunning_level` et `update_dunning_level` **après** le verrou sentinelle et **avant** l'écriture. Le contrôle vit dans le handler, pas dans `dunning_levels::create_for_company` / `update_for_company`, que les fixtures appellent directement.
  - `company_dunning_settings::update` : quand `changes.fee_income_account_id == Some(None)` et qu'un niveau porte `fee_amount > 0` (`SELECT EXISTS(…)`), rollback et `DunningFeeAccountRequired`. La fonction prend le verrou sentinelle de la société en tête de transaction (`bank_accounts::acquire_company_sentinel_lock`, même ordre que le seed : sentinelle, puis réglages).
  - Seed (si Q1 = A) : `DEFAULT_LEVELS` à `"0.00"` pour les trois niveaux ; doc-comment et commentaire « D7 » mis à jour.
- [ ] **T3 — i18n** : clé neuve et deux textes modifiés (AC 5, AC 6), quatre catalogues ; contrôle `npm run lint-i18n-ownership` et le compteur `sitesTotal` de `i18n-keys.test.ts` s'il compte les clés du serveur.
- [ ] **T4 — Écran** : aucun changement de code attendu (les deux refus passent par les chemins existants) ; si T1 montre qu'un refus ne s'affiche pas comme l'AC 6 le dit, corriger dans `+page.svelte` seulement.
- [ ] **T5 — Préparatifs des tests existants** : les tests et specs qui posent des frais sans compte désignent d'abord le compte (aide existante `setFeeAccount`/`feeIncomeAccount` de `frontend/tests/e2e/reminder-fees.spec.ts:76-95`, fixtures Rust de `kesh_db::test_fixtures`) ; si Q1 = A, ceux qui comptent sur les frais d'origine (20.00, 40.00) les posent explicitement après le compte. Inventaire à écrire au Dev Agent Record, depuis : `grep -rn 'ensure_seeded_in_tx\|dunning-settings\|dunning-levels\|"20.00"\|"40.00"' crates/*/tests frontend/tests/e2e` (fichiers connus à la rédaction : `dunning_config_e2e.rs`, `dunning_reminders_e2e.rs`, `invoice_send_email_e2e.rs`, `admin_pat_denied_e2e.rs`, `dunning_eligibility.rs`, `dunning_fee_collection.rs`, `grouped_settlements.rs`, `payment_batches_repository.rs`, `reminder-fees.spec.ts`, `montants-ambigus.spec.ts`). Aucune assertion n'est affaiblie : seul le préparatif change.
- [ ] **T6 — Manuel** (règle « toute règle visible s'écrit au manuel ») — à lister et vérifier une à une :
  - `docs/manual/fr/chapitres/administration/premier-demarrage.tex`, § *Niveaux de rappel* (l. 337-343) et § *Compte de produit des frais de rappel* (l. 345-349) : (a) un niveau avec frais ne s'enregistre pas sans compte utilisable, message et remède ; (b) frais à 0.00 toujours acceptés ; (c) un niveau existant avec frais ne se modifie plus, même pour son délai, tant que le compte manque ; (d) le compte ne s'efface pas tant qu'un niveau porte des frais ; (e) si Q1 = A, les niveaux d'origine sont sans frais, et la phrase « Les niveaux fournis d'origine portent des frais… » (l. 349) est retirée ; (f) le compte archivé ou rendu inutilisable après coup : les niveaux restent, le règlement avec frais est refusé, l'avertissement le dit ; (g) le rappel déjà envoyé avec frais quand le compte est effacé après avoir ramené les niveaux à 0.00 : son règlement avec frais est refusé.
  - `docs/manual/fr/chapitres/utilisateur/facturation.tex`, tableau des refus (R446, l. 1036) et R424 (l. 760) : le remède nomme l'Administrateur — déjà le cas, à vérifier contre le texte neuf du serveur.
  - Le chapitre *Facturation* est réécrit (77-1a) : suivre `docs/manual/guide-de-redaction.md` et le glossaire ; numéros `% R` neufs à la suite du plus haut (`% R446` à la rédaction).
  - Manuels DE, IT, EN : selon la règle de l'Epic 77 en vigueur (traductions plus tard) ; ne pas régénérer ni commiter de PDF.
- [ ] **T7 — `docs/api-external.md`** (AC 8) : routes `dunning-levels` et `dunning-settings` (l. 986), tableau des codes.
- [ ] **T8 — Mutations** : retirer l'appel du contrôle dans `create_dunning_level` → rouge ; dans `update_dunning_level` → rouge ; retirer le refus de l'effacement → rouge ; (Q1 = A) remettre `"20.00"` au seed → rouge. Journal dans `kesh-gate-logs/e90/90-3/`.
- [ ] **T9 — Recette visuelle** (thème clair, base de démonstration jetable, captures dans `kesh-gate-logs/e90/90-3/captures/`, jointes au Dev Agent Record et au prompt de la revue) : formulaire *Ajouter un niveau* avec le refus affiché ; sélecteur du compte avec le refus de l'effacement ; la page à l'ouverture sur une installation neuve (Q1 = A : niveaux à 0.00, sans avertissement) ; l'avertissement ajusté sur des données existantes.
- [ ] **T10 — Gates** : gate complet (`kesh-db` touché : obligatoire même en cours de boucle, CLAUDE.md § *Exception `kesh-db`*), base remise à zéro d'abord ; frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; E2E complet au dernier commit de code, sous `LANG=fr_CH.UTF-8`, « vert » au sens de `docs/testing.md` § *Les échecs attendus*. Le Dev Agent Record n'affirme que ce qui a tourné.

## Questions au Project Lead

- **Q1 — Les niveaux d'origine.** Le seed pose aujourd'hui 0.00 / 20.00 / 40.00 sans compte : c'est le chemin le plus courant vers le défaut, et il s'ouvre à la première liste des rappels, par n'importe quel rôle.
  - **A (recommandée)** : niveaux d'origine **sans frais** ; l'administrateur les fixe après avoir désigné le compte. L'invariant tient dès l'installation. Coût : les tests qui comptent sur 20.00 et 40.00 posent leurs frais eux-mêmes (T5) ; une installation neuve n'a plus de frais suggérés.
  - **B** : garder 20.00 et 40.00. L'invariant est faux sur toute installation neuve jusqu'à la désignation du compte ; le refus ne protège que les saisies de l'administrateur, et l'avertissement de l'écran reste le seul signal.
  - (Une troisième voie, frais d'origine seulement si un compte est déjà désigné au moment du seed, coûte autant de tests que A pour un cas presque jamais rencontré : écartée.)
- **Q2 — L'avertissement sur la page des rappels avant l'envoi** (demandé par l'issue). **Recommandation : non dans cette story.** Avec l'invariant (et Q1 = A), un rappel avec frais sans compte ne naît plus que de données antérieures ou d'un compte archivé après coup ; la page des rappels relève de `features/reminders` et de `invoices/reminders`, hors des modules que le kickoff de l'epic déclare pour la 90-3. Si Guy le veut quand même, une issue à part (P3), à l'Epic 91.

*À signaler, sans question* : sur les installations en production, les niveaux seedés portent peut-être des frais sans compte. Rien n'est réécrit ; la note de version (AC 8) demande à l'administrateur de désigner le compte. Guy peut le vérifier sur ses propres réglages avant la mise à jour.

## Version et migration

Aucune migration : la règle est un refus à l'écriture, sans colonne ni donnée nouvelles. La story seule ne fait monter que `c`. Le milestone v0.25.0 (numéro provisoire) suppose que `b` monte pour une autre raison de la release (migration d'un autre epic) : la 90-3 n'en apporte aucune, et ce numéro se confirme au tag. Refuser ce qui était accepté s'annonce ⚠️ en tête des notes de version (kickoff de l'epic, § *Contrat de l'API*).

## Modules (règle de splitting)

Code de production : `kesh-db` (`errors.rs`, `company_dunning_settings.rs`), `kesh-api` (`dunning_levels.rs`, `errors.rs`), `kesh-i18n` (quatre catalogues), et, seulement si T4 l'impose, `features/dunning` (page `settings/dunning`). **Trois à quatre modules** : sous la borne de cinq, pas de découpage. Manuel, `docs/api-external.md` et tests ne comptent pas.

## Notes de version

- ⚠️ **Frais de rappel sans compte des frais** : un niveau de rappel avec frais ne s'enregistre plus tant qu'aucun compte de produit des frais de rappel utilisable n'est désigné, et ce compte ne s'efface plus tant qu'un niveau porte des frais (`400 DUNNING_FEE_ACCOUNT_REQUIRED`). (Si Q1 = A : les niveaux de rappel fournis à l'installation n'ont plus de frais.) **Administrateurs** : si vos niveaux portent des frais, désignez le compte dans *Paramètres → Rappels débiteurs*, ou ramenez les frais à 0.00 ; sans cela, tout règlement qui comprend des frais reste refusé. Le refus d'un tel règlement nomme désormais l'administrateur comme recours. (#1876)

## Change Log

- 2026-12-05 — fiche rédigée (`bmad-create-story`, Opus 5.5), statut `drafted`. Q1 et Q2 posées au Project Lead.
