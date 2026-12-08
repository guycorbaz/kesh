# Story 95-1-accueil-ecart-releve-manuel : plus d'écart rouge contre un relevé saisi à la main sans soldes

Status: review

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (la story se développera sur `story/95-1-accueil-ecart-releve-manuel`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issue : **#1875** (P2, `bug`, milestone v0.26.0, aucun commentaire ; ex-90-2). **Décision D1 de Guy du 2026-12-07** : ne plus afficher d'écart quand le relevé a été saisi à la main sans ses soldes.*

> ⚠️ **Constat qui change la mise en œuvre de D1** : au code, **un relevé saisi à la main ne peut pas être enregistré sans soldes**. Les deux soldes sont exigés par le serveur et par le formulaire. Le relevé « sans soldes » de l'issue est donc, dans les faits, un relevé où l'on a **tapé 0** aux deux soldes, et Kesh **ne peut pas le distinguer** d'un vrai relevé à zéro. Voir § *Ce qui se lit au code*, point 2, et la question Q1 : D1 ne s'applique pas telle quelle, un mécanisme est à choisir.

## Story

En tant que personne qui saisit un relevé bancaire à la main, je veux que **l'accueil n'affiche aucun écart contre un relevé dont je n'ai pas les soldes**, pour que je ne croie pas ma comptabilité fausse devant une alerte rouge sans cause lisible.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07. **Non** : la tuile affiche « Relevé du … : 0.00 » et « Écart : … » dès que le relevé de référence porte un solde de clôture de zéro (`BankAccountsCard.svelte:64-87`). Mais **la cause n'est pas celle que l'issue décrit** : voir le point 2.

## Ce qui se lit au code

1. **L'écart se calcule au serveur, pas dans la tuile.** `bank_accounts::statement_gap` (`crates/kesh-db/src/repositories/bank_accounts.rs:2459`) rend `solde comptable à la date du relevé − solde de clôture du relevé`, chacun arrondi au centime, `None` si l'un des deux manque ou si l'écart est nul. `GET /api/v1/bank-accounts` le sert en `statementGap` (`crates/kesh-api/src/routes/bank_accounts.rs:1318`) ; le front le lit tel quel (`homepage.ts:63-65`) et `BankAccountsCard.svelte` l'écrit en rouge (l. 82-86). Aucun calcul dans la tuile : la règle de D1 se tient au serveur ou par la donnée, non dans le Svelte.
2. **Un relevé saisi ne peut pas être « sans soldes ».** `parse_required_decimal` (`crates/kesh-core/src/bank_imports/manual.rs:385-388`) refuse un solde vide (`ManualStatementReason::Required`) ; le formulaire bloque « Enregistrer » tant qu'un solde manque (`saveBlockReason`, `frontend/src/lib/features/bank-import/manual-statement.ts:216-221`, raison `balances` ; testé à `manual-statement.test.ts:174`) ; et le solde calculé (départ + crédits − débits) doit égaler le solde d'arrivée au centime (l. 225-226). Le manuel dit la même chose : les relevés saisis « portent un solde de clôture » (`tableau-de-bord.tex`, § *Solde comptable, relevé et écart*). Le « relevé du 03.12.2026 à 0.00 » de la capture d'audit est donc un relevé saisi avec **0 et 0** (ou un solde d'arrivée de 0 et des lignes qui s'équilibrent), enregistré comme `closing_balance = 0.00`.
3. **Ce que Kesh sait déjà ignorer : un relevé sans solde stocké (`NULL`).** Un import CSV n'en porte pas (`bank_imports.closing_balance DECIMAL(18,2) NULL`, migration `20260504000001_bank_imports.sql:30`). Le relevé de référence est choisi **parmi les seuls relevés à solde** : `closing_balance IS NOT NULL` dans la sous-requête `st` (`bank_accounts.rs:2359`, `BALANCES_SQL`, partagée par la tuile et par le contrôle K3), dans la recherche du relevé précédent (`bank_imports.rs:368-374`, `previous_statement_closing`) et dans K3 (`closing_checks.rs:499,508`, motif `NO_BALANCE_STATEMENT`). **Pour un tel relevé, la tuile n'affiche déjà ni « Relevé du… » ni écart.** C'est exactement le comportement que D1 demande.
4. **Quand le compte a aussi des relevés avec soldes** : `ROW_NUMBER() OVER (PARTITION BY bank_account_id ORDER BY period_to DESC, imported_at DESC, id DESC)` ne porte que sur les relevés à solde (point 3) : le relevé sans solde est **ignoré** et la tuile reprend le plus tardif de ceux qui en ont un, à sa date, avec son écart. Rien à coder pour ce cas ; un test le fige.
5. **Les autres écrans qui montrent le même écart** : le contrôle K3 de la préparation de clôture (`FiscalYearChecks.svelte`, motif `GAP`, `closing_checks.rs:735-800`) lit **la même** fonction `statement_gap` et la même requête : tout ce que l'on change à la sélection du relevé de référence change aussi K3, ce qui est voulu (« une seule définition », commentaire de `statement_gap`). La page *Comptes bancaires* ne montre pas d'écart. Le formulaire de saisie a son propre « écart » (solde calculé − solde d'arrivée), sans rapport.
6. **Ce que la tuile montre aujourd'hui** (`BankAccountsCard.svelte:64-87`) : « Relevé du { date } : { montant } » dès qu'un solde de clôture et sa date existent, puis, si le grand livre est partagé, « Écart non calculable… », puis l'« Écart » en rouge. « Ne rien montrer » pour un relevé sans soldes revient à ne servir ni `statementClosingBalance`, ni `statementDate`, ni `statementGap` : le comportement du point 3.

## Décisions et questions

### Décision prise (Guy, 2026-12-07)

- **D1** Ne plus afficher d'écart quand le relevé a été saisi à la main sans ses soldes.

- **D2 (Guy, 2026-12-08, réponse à Q1) : voie A.** Les deux soldes d'un relevé saisi à la main deviennent facultatifs, **les deux ou aucun**.

### Choix de l'orchestrateur du 2026-12-07 (soumis à Guy, non décidés par lui)

- **C-1** La tuile ne montre **rien** à la place : ni « Relevé du… », ni écart, ni phrase. (Le plus simple, et l'état déjà obtenu pour un relevé sans solde stocké.)

### Question à Guy (tranchée le 2026-12-08 : A, voir D2)

- **Q1. Comment Kesh doit-il savoir qu'un relevé saisi n'a pas de soldes ?** Aujourd'hui il ne peut pas : la saisie exige les deux soldes. Trois voies :
  - **A (proposée) : rendre les deux soldes facultatifs à la saisie.** Ensemble (les deux ou aucun). Sans soldes, le relevé s'enregistre avec `closing_balance` et `opening_balance` à `NULL`, et **tout le circuit existant l'ignore** (tuile, K3, relevé précédent) : aucun traitement de plus pour D1. Le contrôle d'équilibre (départ + crédits − débits = arrivée) et l'avertissement « solde de départ attendu » ne s'appliquent que si les soldes sont saisis. Les relevés déjà saisis avec 0 et 0 ne changent pas (on les supprime et on les resaisit ; une phrase au manuel). ⚠️ Côté API, `openingBalance` et `closingBalance` deviennent facultatifs à `POST /bank-imports/manual` (un ajout) et `computedClosingBalance` de l'aperçu devient `null` sans solde de départ (un type qui change : à annoncer ⚠️ en tête des notes si une clé d'API le lit).
  - **B : traiter un relevé saisi à 0 et 0 comme « sans soldes ».** Un seul point de sélection à modifier (trois requêtes qui disent `closing_balance IS NOT NULL`, à tenir ensemble), aucun changement de saisie. **Risque** : un vrai relevé à zéro dont le grand livre n'est pas à zéro cache un vrai écart.
  - **C : ne rien changer au code** : écrire au manuel qu'un solde de 0 saisi est un solde, et que l'écart qui en résulte est réel.
  Je propose **A** : c'est la lecture honnête de D1 (« sans ses soldes ») et elle ne masque aucun écart réel.

## Critères d'acceptation (voie A, D2)

1. **AC1** Le formulaire *Saisie manuelle* accepte deux soldes **vides** : « Enregistrer » s'active sans eux (les deux champs portent la mention « facultatif »). **Un seul** solde saisi est refusé, côté formulaire et côté serveur, par un **motif neuf `balances_incomplete`** (« saisissez les deux soldes, ou aucun ») : `400 BANK_STATEMENT_INVALID`, `field` = le solde **manquant** (`openingBalance` ou `closingBalance`), `line` nul. `required` n'est plus rendu pour un solde (il afficherait « valeur requise » après *Vérifier*, contre « facultatif »). Sites du motif neuf : `ManualStatementReason` (`manual.rs` : `COUNT` 11 → 12, `ALL`, `index`, code) ; `manual_tests.rs` (exhaustivité, épinglage des chaînes) ; `frontend/src/lib/features/bank-import/manual-statement-reason-label.ts` et son test ; `MOTIFS_DYNAMIQUES` de `frontend/src/lib/shared/i18n-keys.test.ts` ; les quatre catalogues ; garde G24 de `crates/kesh-api/tests/textes_coherents.rs` ; `docs/api-external.md` (ensemble fermé, l. 1238).
2. **AC2** Sans soldes, le serveur enregistre le relevé avec `opening_balance` et `closing_balance` à `NULL`, ses lignes, et sa trace d'audit dont les clés `opening_balance` et `closing_balance` valent `null` (aucun solde inventé), et **ne contrôle aucun équilibre** ; avec les deux soldes, le contrôle d'avant est inchangé (`422 BANK_STATEMENT_UNBALANCED`, au centime).
3. **AC3** Contrat des soldes : un solde **absent, `null`, `""` ou fait de blancs** vaut « sans solde » (les trois formes sont acceptées ; le formulaire envoie `""`). L'aperçu sans solde de départ rend `computedClosingBalance: null` (la clé reste présente) et **aucun** avertissement « solde de départ attendu ».
4. **AC4** **Sur la tuile**, un compte dont le seul relevé est saisi sans soldes n'affiche ni « Relevé du… » ni « Écart » ; un compte qui a un relevé saisi sans soldes **et** un relevé à soldes (plus ancien ou plus récent) affiche le plus tardif **des relevés à soldes**, avec son écart ; l'ajout d'un relevé sans soldes ne change donc rien à la tuile.
5. **AC5** K3, **testé par la saisie** (modèle : `manual_statement_feeds_the_tile_and_k3`, non par un montage au niveau du dépôt, `crates/kesh-db/tests/closing_checks.rs:885` étant déjà vert) : un compte dont les seuls relevés sont sans soldes tombe dans `NO_BALANCE_STATEMENT` (non contrôlable), comme un compte à relevés CSV. **Cas mixte** : un relevé à soldes ancien et un relevé de fin d'exercice saisi sans soldes donnent `MISSING` ou `ENDS_BEFORE_YEAR_END` (`crates/kesh-db/src/repositories/closing_checks.rs:784-790`), donc un point à vérifier ; les textes de K3 disent « relevé avec solde » et non plus « relevé » (T4).
6. **AC6** **Comportement inchangé** pour un relevé saisi avec ses deux soldes et pour un CAMT.053 ; **tests adaptés au type** : `ManualStatementInput` passe à `Option` (tests de `manual_tests.rs` et `tests_arrondi_48_11` de `bank_statements_manual.rs` à ajuster ; `manual_tests.rs:252` attend un refus `required` pour un départ vide, qui devient une absence de solde).
7. **AC7** **Empreinte** (`manual_statement_canonical_bytes`) : un solde absent s'encode par un champ **vide** (`push_field(out, "")`), distinct de « 0 » ; les octets d'un relevé à deux soldes restent **identiques** à ceux d'avant (sinon un relevé enregistré avant la mise à jour n'est plus reconnu « identique »). Tests : valeur de référence d'un relevé à soldes (le test `canonical_bytes_are_stable` de `manual_tests.rs:701` ne compare aujourd'hui que deux écritures entre elles) ; absent ≠ 0/0 ; deux relevés sans soldes identiques → `BANK_IMPORT_DUPLICATE_FILE`. Le même relevé saisi sans, puis avec soldes a deux empreintes : les doublons de **lignes** prennent le relais (angle mort écrit).
8. **AC8** **Manuel** (inventaire lu au `.tex` et au PDF aplati, `docs/manual/fr/chapitres/utilisateur/`) : 
   - `import-bancaire.tex` : l. 6-7 (« le relevé saisi portent le solde de clôture ») ; l. 114 (tuile après suppression) ; l. 258-261 et 268-270 (soldes à saisir) ; l. 279-282 ; § *Le contrôle d'équilibre est exact* (l. 336 : « inactif tant qu'il manque … un solde ») ; « Solde de départ attendu » (l. 356) ; l. 395-396 (« un CAMT.053 ou un relevé saisi ») ; dire que les soldes sont facultatifs, **les deux ou aucun**, qu'un 0 saisi est un solde, ce que fait un relevé sans soldes (ni équilibre contrôlé, ni écart, ni reprise par la tuile ni par K3), et **la règle du relevé précédent** : un relevé intermédiaire sans soldes est sauté par « solde de départ attendu » (janvier clos à 1 000, février sans soldes, mars ouvert à 800 : l'avertissement attend 1 000 et le refus `422 BANK_STATEMENT_OPENING_BALANCE_GAP` demande sa confirmation, comme avec un CSV intercalé) ;
   - `exercices-comptables.tex:33` (« le relevé qui se termine au plus tard… » : le relevé **avec solde**) et `:47` : « les relevés qui portent un solde — un CAMT ou un relevé saisi à la main » ; « Un compte alimenté par CSV seulement … est dit non vérifiable » (à compléter : ou par des relevés saisis sans soldes) ; ajouter le cas mixte d'AC5 ;
   - `faq-et-depannage-utilisateur.tex:32-33` : « son solde de clôture se confronte aux livres » (vrai seulement si les soldes sont saisis) ;
   - `tableau-de-bord.tex:17` (« si un relevé a été importé ou saisi, le solde de ce relevé et l'écart » : un relevé **avec solde**) et `:109-112`, **deux** phrases : « Quand un relevé a été importé ou saisi, la tuile affiche aussi… » et « Les relevés … saisis à la main portent un solde » ;
   - renvoyer à *Corriger un relevé saisi* (`import-bancaire.tex:362`) pour les relevés déjà saisis à 0 et 0 (suppression refusée si une transaction est rapprochée : annuler d'abord le rapprochement).
   Guide de l'API (`docs/api-external.md`) : l. 1215 et 1222-1240 (corps, aperçu, ensembles fermés avec `balances_incomplete`) et 1834-1835 : les deux champs facultatifs, `computedClosingBalance` nullable.
9. **AC9** **Qualification de l'API : un ajout** (`c`, sans avertissement ⚠️ en tête des notes) : la valeur `null` de `computedClosingBalance` ne répond qu'à une requête refusée jusqu'ici, et `openingBalance` et `closingBalance` d'un import sont déjà nullables (`routes/bank_imports.rs:272-273, 307-308`).

## Tâches

**T1. Tests rouges d'abord** (commit « test rouge » avant tout correctif)
- [ ] `kesh-core` (`manual_tests.rs`, où vivent les tests de `manual.rs`) : analyse du relevé sans soldes (absent, `null`, `""`, blancs), un seul solde refusé par `balances_incomplete`, deux soldes inchangés, empreinte (AC7).
- [ ] `crates/kesh-api/tests/bank_statements_manual_e2e.rs` : AC2, AC3 (forme de la trace) ; `bank_accounts_e2e.rs` : AC4 (relevé sans soldes seul ; plus tardif qu'un relevé à soldes ; plus ancien) ; `closing_checks_e2e.rs` : AC5 par la saisie, cas mixte compris.
- [ ] AC6 : les tests existants d'un relevé à deux soldes et d'un CAMT.053 gardent leurs assertions, seuls leurs types s'adaptent ; le test de `manual_tests.rs:252`, qui attend un refus des soldes vides, change de sens.
- [ ] Vitest `manual-statement.test.ts` (AC1 : `saveBlockReason`, un seul solde, « aucun solde » jugé sur la **chaîne vide**) ; `ManualStatementForm.test.ts` ; test de `manual-statement-reason-label.ts`.
- [ ] E2E Playwright (spec de la saisie manuelle existante) : saisie sans soldes, accueil sans « Relevé du… » ni écart.

**T2. Backend** : `kesh-core` `manual.rs` (soldes facultatifs, les deux ou aucun, motif neuf, en-tête de module : « soldes à `Some` » à corriger) ; `crates/kesh-api/src/routes/bank_statements_manual.rs` (équilibre et écart de départ conditionnels, réponse d'aperçu, octets canoniques et trace d'audit sans solde inventé ; en-tête de module : « il porte un solde d'arrivée » à corriger).

**T3. Frontend** (`features/bank-import` : `manual-statement.ts`, `ManualStatementForm.svelte`, `bank-import.types.ts:175-176, 208`, `manual-statement-reason-label.ts`) : soldes facultatifs ; « aucun solde » se juge sur la **chaîne vide**, non sur `null` (`amountOf` rend `null` pour un solde vide **et** pour un solde mal formé) ; `gap === null` (`manual-statement.ts:226`) ne bloque plus sans soldes ; motif du solde isolé ; aperçu sans solde calculé.

**T4. Textes dans les quatre langues** (`npm run lint-i18n-ownership`) :
- motif `balances_incomplete`, aide du formulaire, mention « facultatif » aux deux champs ;
- `bank-import-manual-intro` (`messages.ftl:1530`, « doit donner exactement le solde d'arrivée ») et `bank-import-manual-blocked-balances` (l. 1560, « Saisissez les soldes ») ;
- **K3** (`features/fiscal-years` : replis de `closing-checks-labels.ts:137-138` et de `FiscalYearChecks.svelte:80-92`, test `FiscalYearChecks.test.ts:196`) : fr-CH l. 1197 « aucun relevé ne porte de solde (import CSV, ou relevé saisi sans soldes) » ; de/en/it l. 1126, mêmes termes ; fr-CH l. 1193 « aucun relevé avec solde arrêté dans l'exercice » et l. 1194 « le dernier relevé avec solde de l'exercice s'arrête le … », de/en/it l. 1122 et 1123, mêmes termes ; aide `fiscal-years-checks-k3-help` (fr-CH l. 1192, de/en/it, repli `closing-checks-labels.ts:59`) : « le relevé avec solde arrêté… » ; commentaires de `crates/kesh-db/src/repositories/closing_checks.rs`, l. 14, 88, 309, 732 et 734 (voir § *Modules*).

**T5. Manuel et guide de l'API** (AC8) ; les numéros de ligne d'AC8 sont indicatifs : rejouer `grep -rniE 'relevé' docs/manual/fr/chapitres | grep -iE 'solde|saisi|écart'` et juger **chaque** ligne rendue, le résultat au Dev Agent Record ; DE, IT, EN plus tard ; aucun PDF commité.

**T6. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : formulaire sans soldes ; motif du solde isolé ; tuile avec relevé sans soldes seul ; tuile avec relevé sans soldes et relevé à soldes ; préparation de clôture (K3) sur un compte à relevés saisis sans soldes.

**T7. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Saisie manuelle d'un relevé** : les soldes de départ et d'arrivée deviennent facultatifs (les deux, ou aucun). Un relevé saisi sans soldes n'est ni contrôlé en équilibre, ni comparé au grand livre : l'accueil n'affiche plus d'écart contre lui, et la préparation de clôture le range parmi les relevés non vérifiables.
- **API** (ajout, sans rupture) : `openingBalance` et `closingBalance` facultatifs à `POST /bank-imports/manual` (absents, `null`, vides ou blancs : sans solde) ; `computedClosingBalance` de l'aperçu est `null` sans solde de départ ; nouveau motif `balances_incomplete` de `BANK_STATEMENT_INVALID` pour un solde seul.

## Angles morts assumés (cas rares écrits, non codés)

- **Relevés déjà saisis avec 0 et 0** : indiscernables d'un vrai zéro ; on les supprime et on les resaisit sans soldes (*Corriger un relevé saisi*) ; **la suppression est refusée si une transaction est rapprochée** (`DeleteBankImportOutcome::HasReconciled`) : annuler d'abord le rapprochement. Une phrase au manuel.
- **Un seul solde connu** : refusé (`balances_incomplete`), non traité à moitié.
- **Relevé intermédiaire sans soldes et « solde de départ attendu »** (`previous_statement_closing`, `bank_imports.rs:368`, saute le relevé sans solde) : confirmable, daté, déjà le cas avec un CSV intercalé ; non codé, écrit au manuel (AC8).
- **Relevé sans soldes ni lignes** : compte, période et *Vérifier* suffisent à enregistrer un relevé vide (zéro ligne est admis parce que « son solde sert la tuile et K3 », `bank_statements_manual_e2e.rs:398`). Lu au code : un tel relevé n'est lu par aucun consommateur (filtré `IS NOT NULL` partout, inventaire de la validation P1), ne fausse ni comptes ni données, et se supprime (`delete_unreconciled_in_tx` : aucune transaction, donc rien de rapproché). Angle mort déclaré, sans refus (CLAUDE.md, § *Les cas rares s'écrivent*).
- **Même relevé saisi sans, puis avec soldes** : deux empreintes ; les doublons de lignes prennent le relais (AC7).
- **Migration** : aucune (colonnes déjà `NULL`) ; aucun rattrapage des relevés existants (ce serait deviner).

## Fichiers touchés (prévus)

- `crates/kesh-core/src/bank_imports/manual.rs` ; `crates/kesh-api/src/routes/bank_statements_manual.rs` ; tests `manual_tests.rs`, `bank_statements_manual_e2e.rs`, `bank_accounts_e2e.rs`, `closing_checks_e2e.rs`, `textes_coherents.rs` (G24).
- `frontend/src/lib/features/bank-import/{manual-statement.ts,ManualStatementForm.svelte,bank-import.types.ts,manual-statement-reason-label.ts}` et leurs tests ; `frontend/src/lib/features/fiscal-years/{closing-checks-labels.ts,FiscalYearChecks.svelte}` et leurs tests ; `frontend/src/lib/shared/i18n-keys.test.ts` (`MOTIFS_DYNAMIQUES`) ; spec E2E de la saisie manuelle.
- quatre `messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/{import-bancaire,tableau-de-bord,exercices-comptables,faq-et-depannage-utilisateur}.tex` ; `docs/api-external.md`.
- **Modules de production** : `kesh-core`, `kesh-api`, `kesh-i18n`, frontend `features/bank-import`, frontend `features/fiscal-years` (textes de K3) : **cinq**, dans la borne (« plus de cinq » découpe). `features/homepage` ne change pas (testé seulement). Les commentaires de `crates/kesh-db/src/repositories/closing_checks.rs` (l. 88 et 309, et l. 14, 732 et 734) se complètent aussi, texte seul : `kesh-db` ne compte pas (Q2).

## Questions au Project Lead

Q1 est tranchée (D2). Q2 (comptage des modules) est réglée par `CLAUDE.md` § *La passe ciblée* : un module compte quand son **code de production** change. Les deux commentaires de `kesh-db/src/repositories/closing_checks.rs` (l. 88 et 309) se corrigent dans la story sans compter : cinq modules, borne tenue.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : D1 de Guy reprise ; constat que la saisie exige les deux soldes (D1 ne s'applique pas telle quelle) ; trois voies, A proposée ; aucun code ; aucune écriture sur GitHub.
- 2026-12-08 — **Q1 tranchée par Guy : voie A** (D2). Fiche alignée, validation P1 à lancer (Opus, prompt `95-1-validation-prompt-p1.md`).
- 2026-12-08 (soir) — **Validation P1 (Opus 5.5, rapport `kesh-gate-logs/e95/95-1-validation-p1.md`) : 0 CRITICAL / 0 HIGH / 2 MEDIUM / 8 LOW, remédiée en un lot (Sonnet 5.5), prémisses relues au code et au manuel, aucune écartée.** M1 : AC5 et T4 complétés (textes de K3 dans quatre catalogues et repli, cas mixte) ; M2 : inventaire du manuel recopié en AC8, deux chapitres ajoutés (`exercices-comptables`, `faq-et-depannage-utilisateur`). L1 : motif neuf `balances_incomplete` et tous ses sites (AC1). L2 : absent, `null`, `""` et blancs valent absence ; ajout sans avertissement ; mention « portée à établir » retirée (AC3, AC9). L3 : écrit au manuel et en angle mort, sans code. L4 : angle mort déclaré, sans refus (relevé vide lu au code : sans effet sur les comptes, supprimable). L5 : empreinte figée (AC7). L6 : AC5/AC6 et T1 corrigés. L7 : textes, piège de `amountOf` et `gap === null`, `bank-import.types.ts` (T3, T4). L8 : angle mort de suppression, en-têtes de module, fichier d'epic aligné. Modules de production : cinq (`features/fiscal-years` en plus), dans la borne ; doute sur deux commentaires de `kesh-db` (§ *Fichiers touchés*). Passe ciblée P2 (Haiku) à lancer, prompt `95-1-validation-prompt-p2-ciblee.md`.
- 2026-12-08 — **Validation P2, passe ciblée (Haiku, rapport `kesh-gate-logs/e95/95-1-validation-p2.md`) : 0/0/3/4 rendus, 0/0/2/3 retenus**, remédiés par l'orchestrateur, prémisses lues au code. M1 **réfuté** (`kesh-db` compté comme module pour deux commentaires ; `CLAUDE.md` ne compte que le code de production), mais le paragraphe « Doute déclaré », périmé, est retiré. M2 retenu : replis de `FiscalYearChecks.svelte`, son test et les lignes de/en/it nommés en T4. M3 retenu : `tableau-de-bord.tex:17` et `exercices-comptables.tex:33` ajoutés à AC8, et un `grep` à rejouer en T5. L1 (chemin), L2 (chemin du test précisé), L3 (tâche d'AC6) corrigés ; L4 écarté : AC9 dit déjà pourquoi la valeur `null` est un ajout. Ce sont des omissions d'inventaire, non un recyclage. Passe ciblée P3 (Sonnet) à lancer sur ce commit.
- 2026-12-08 — **Validation P3, passe ciblée (Sonnet 5.5, 0/0/0/3), validation terminée**, quatre axes exercés sur quatre. Trois LOW de texte corrigés : chemin complet en AC5, commentaires voisins et aide de K3 ajoutés à T4. Axe repris par l'orchestrateur : l'Epic 82 du contributeur (828a010ad) ne partage avec la story que `docs/api-external.md` et `import-bancaire.tex`. Tendance : 0/0/2/8, 0/0/2/3 retenus (3/4 rendus), 0/0/0/3 ; modèles : Opus, Haiku, Sonnet. Statut `ready-for-dev`.
- 2026-12-08 — **Développement (Sonnet 5.5) terminé, statut `review`** : soldes facultatifs, les deux ou aucun ; aucune migration ; gates ciblés verts (612 nextest, 7031 vitest, 17 E2E) ; gate et E2E complets à jouer par l'orchestrateur ; revue P1 (Opus) à lancer : `95-1-review-prompt-p1.md`.
- 2026-12-08 — **Revue P1 (Opus 5.5, rapport `kesh-gate-logs/e95/95-1/revue-P1.md`) : 0 CRITICAL / 0 HIGH / 1 MEDIUM / 4 LOW, remédiée en un lot (Sonnet 5.5), prémisses relues au code.** M1 : « le relevé est équilibré » s'affichait sans soldes ; clé neuve `bank-import-manual-preview-ok-no-balances` (4 langues), affichée quand `computedClosingBalance` est `null` ; tests rouges d'abord (vitest, Playwright), `sitesTotal` 4282 → 4283, phrase au manuel (étape *Vérifier*), capture 95-1-03 reprise et lue ; grep du symptôme : aucun autre texte du parcours n'atteste un équilibre ou un solde sans soldes (solde calculé et solde saisi sont masqués). L1 : `exercices-comptables.tex` l. 48, « un relevé avec solde ». L2 : test de la tuile complété par un relevé à soldes plus récent. L3 : commentaire de `manual-statement.ts`. L4 : fiche corrigée (rouge E2E serveur non joué). Axe Epic 82 : repris par l'orchestrateur (fusion à blanc avec 828a010ad, conflits limités à `sprint-status.yaml` et au compteur de `i18n-keys.test.ts`). Gates ciblés rejoués : fmt, clippy, nextest 612/612, check, lint-i18n-ownership, test:unit (7032 tests, dont 1 corrigé après recompte de `sitesTotal`), build, E2E 17 passés. Passe suivante : ciblée (Haiku), `95-1-review-prompt-p2-ciblee.md`.

## Dev Agent Record

### Agent et gates

- Développement : Sonnet 5.5, worktree `/home/gcorbaz/devel/kesh-95-1`, branche `story/95-1-accueil-ecart-releve-manuel`, après fusion de `origin/main` (v0.25.1). Aucune migration, aucun PDF commité, aucun mot « depuis la version X » ajouté.
- Journal du rouge : `kesh-gate-logs/e95/95-1/journal-rouge.md` (kesh-core : rouge de compilation ; vitest : 8 échecs ; **le rouge des tests E2E serveur n'a pas été joué** : le commit 7121bcb13 les porte avant le correctif, mais kesh-core ne compilait pas à ce commit, donc aucun rouge exécuté n'est attesté pour eux ; M1 de la remédiation : rouge vitest et rouge Playwright joués avant le correctif et gardés au journal). AC7 : le test `canonical_bytes_of_a_two_balance_statement_are_pinned` (hexadécimal calculé hors du code) a été commité vert avant tout correctif (commit 069cf3d1e).
- Ce qui a tourné (rien d'autre) : `cargo fmt --check` et `clippy --workspace --all-targets -D warnings` verts ; nextest sur les binaires touchés (kesh-core, `bank_statements_manual_e2e`, `bank_accounts_e2e`, `closing_checks_e2e`, `textes_coherents`, kesh-i18n) : **612 sur 612** ; `npm run check` 0 erreur (30 avertissements préexistants) ; `lint-i18n-ownership` PASS ; `test:unit` **393 fichiers, 7031 tests verts** ; `npm run build` vert ; Playwright ciblé (base jetable `kesh_e2e_95_1`, supprimée, backend arrêté) : `bank-manual-statement.spec.ts` + `fiscal-years.spec.ts` + `credit-card-statement.spec.ts` **17 passés** (`credit-card-statement.spec.ts` rejoué sans rien y modifier, par prudence). Manuel FR compilé dans une copie jetable (`make user`, 3 passes, stable) ; la copie est supprimée, aucun PDF du dépôt touché.
- **Gate complet et E2E complet : non joués** (l'orchestrateur les joue sur le serveur).

### Recette visuelle (T6)

Captures dans `kesh-gate-logs/e95/95-1/captures/` (`95-1-01` à `95-1-06`), données inventées, toutes lues avec l'outil de lecture d'image : formulaire sans soldes (mention « facultatif » aux deux soldes et au numéro) ; solde isolé et sa raison (« Saisissez les deux soldes, ou aucun : un solde seul est refusé »), Enregistrer inactif ; relevé sans soldes vérifié ; tuile avec un relevé sans soldes seul (ni « Relevé du… » ni écart) ; tuile avec relevé à soldes antérieur et relevé sans soldes plus tardif (le relevé à soldes s'affiche, l'écart se calcule : -480.00) ; préparation de clôture (K3) : « aucun relevé ne porte de solde (import CSV, ou relevé saisi sans soldes) » et « le dernier relevé avec solde… ». Une première prise d'écran montrait « Écart non calculable : compte du grand livre partagé » : tous les comptes de test étaient liés au même compte 1000 ; la recette lie désormais chaque compte à son propre compte du grand livre.

### Grep du manuel (T5)

Grep rejoué : `grep -rniE 'relevé' docs/manual/fr/chapitres | grep -iE 'solde|saisi|écart'`, 93 lignes (brut : `kesh-gate-logs/e95/95-1/grep-manuel-t5.txt`). Jugement par groupe :

- `import-bancaire.tex` l. 5-7, 114, 255-300 (section « Saisir un relevé à la main »), 338, 349-357, 391-396 : **modifiées** (soldes facultatifs, les deux ou aucun ; solde seul refusé ; 0 saisi = un solde ; équilibre non contrôlé sans soldes ; relevé sans soldes ignoré par la tuile, K3 et le solde de départ ; relevé intermédiaire sans soldes sauté ; relevés déjà saisis à 0 et 0). l. 53, 77-117, 170, 299, 350 : décrivent l'import CAMT ou le reste de la saisie, **sans rapport**, justes. l. 402-595 (Wise, PayPal, Stripe) : **sans rapport**.
- `tableau-de-bord.tex` l. 17, 109-114 : **modifiées** (la tuile n'affiche un relevé que s'il porte un solde de clôture). l. 94, 116, 126 : **justes** (écart, dates de valeur).
- `exercices-comptables.tex` l. 33, 47 : **modifiées** (K3 : relevé « avec solde », cas des relevés saisis sans soldes) ; l. 48, 50 : **justes**.
- `faq-et-depannage-utilisateur.tex` l. 31-33 : **modifiée** (la saisie sans soldes est possible, le solde de clôture se confronte aux livres s'il est saisi) ; l. 27 : **sans rapport**.
- `comptes-bancaires.tex` l. 81-100 (carte de crédit : soldes saisis dans l'exemple) : **modifiée** (les soldes y sont facultatifs, l'exemple les saisit) ; l. 33-65, 133, 188 : **justes**.
- `plan-comptable`, `comptabilite-multi-devises`, `annexes`, `reconciliation-bancaire`, `bienvenue`, `exports-de-souverainete`, `factures-fournisseurs-et-paiements`, manuel d'administration : **sans rapport** (relevé au sens large, soldes de réconciliation, cas historiques). Le manuel d'administration décrit la route (`mise-a-jour-de-kesh.tex` l. 482) pour la 0.17.0, historique daté : laissé tel quel.
- Les PDF commités décrivent encore l'ancien comportement : attendu, ils se régénèrent à la release.

### Écarts à la fiche

- Les tests AC4 (tuile) et AC5 (K3) vivent dans `bank_statements_manual_e2e.rs` (ils passent par la saisie, comme la fiche l'exige) et non dans `bank_accounts_e2e.rs` / `closing_checks_e2e.rs` : ces deux binaires sont rejoués verts, sans modification.
- `ManualStatementSums.computed_closing_balance` : clé présente, valeur `null` sans soldes (AC9).
- `frontend/src/routes/(app)/bank-import/manual/+page.svelte` : repli du texte d'introduction aligné sur le catalogue (garde G13), non prévu à la fiche.

### Doutes

- `sitesTotal` à 4282 est la valeur lue de la garde ; à recompter après toute fusion avec un autre epic touchant les catalogues.
- Un relevé déjà saisi à 0 et 0 reste un relevé à soldes (angle mort écrit, non codé).

### File List

Voir `git diff origin/main...HEAD --stat` : kesh-core (`manual.rs`, `manual_tests.rs`), kesh-api (`bank_statements_manual.rs`, `bank_statements_manual_e2e.rs`), kesh-db (commentaires de `closing_checks.rs`), kesh-i18n (4 `messages.ftl`), frontend (`features/bank-import/*`, `features/fiscal-years/*`, `i18n-keys.test.ts`, `+page.svelte`, `bank-manual-statement.spec.ts`), `docs/api-external.md`, cinq chapitres du manuel utilisateur FR, cette fiche, `95-1-review-prompt-p1.md`, `95-1-review-prompt-p2-ciblee.md`, `sprint-status.yaml` ; remédiation P1 : `ManualStatementForm.svelte` et `.test.ts`, `manual-statement.ts`, `i18n-keys.test.ts`, 4 `messages.ftl`, `bank_statements_manual_e2e.rs`, `exercices-comptables.tex`, `import-bancaire.tex`, spec E2E.
