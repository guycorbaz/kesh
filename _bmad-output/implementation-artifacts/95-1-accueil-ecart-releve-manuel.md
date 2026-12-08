# Story 95-1-accueil-ecart-releve-manuel : plus d'écart rouge contre un relevé saisi à la main sans soldes

Status: drafted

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

1. **AC1** Le formulaire *Saisie manuelle* accepte deux soldes **vides** : « Enregistrer » s'active sans eux ; **un seul** solde saisi est refusé avec un motif nommé (« saisissez les deux soldes, ou aucun »), côté formulaire et côté serveur (`400 BANK_STATEMENT_INVALID`).
2. **AC2** Sans soldes, le serveur enregistre le relevé avec `opening_balance` et `closing_balance` à `NULL`, ses lignes, sa trace d'audit (la trace ne porte pas de solde inventé), et **ne contrôle aucun équilibre** ; avec les deux soldes, le contrôle d'avant est inchangé (`422 BANK_STATEMENT_UNBALANCED`, au centime).
3. **AC3** L'aperçu sans solde de départ rend `computedClosingBalance: null` et **aucun** avertissement « solde de départ attendu ».
4. **AC4** **Sur la tuile**, un compte dont le seul relevé est saisi sans soldes n'affiche ni « Relevé du… » ni « Écart » ; un compte qui a un relevé saisi sans soldes **et** un relevé à soldes (plus ancien ou plus récent) affiche le plus tardif **des relevés à soldes**, avec son écart ; l'ajout d'un relevé sans soldes ne change donc rien à la tuile.
5. **AC5** K3 : un compte dont les seuls relevés sont sans soldes tombe dans `NO_BALANCE_STATEMENT` (non contrôlable), comme un compte à relevés CSV.
6. **AC6** Rien ne change pour un relevé saisi avec ses deux soldes, ni pour un CAMT.053 (tests existants inchangés).
7. **AC7** Manuel : le chapitre *Import bancaire* (saisie manuelle) dit que les soldes sont facultatifs, **les deux ou aucun**, ce que fait un relevé sans soldes (ni équilibre contrôlé, ni écart, ni reprise par la tuile ni par K3), et qu'un 0 saisi est un solde ; le chapitre *Tableau de bord* (§ *Solde comptable, relevé et écart*) corrige la phrase qui dit que les relevés saisis portent un solde de clôture. Guide de l'API : les deux champs facultatifs, `computedClosingBalance` nullable.

## Tâches

**T1. Tests rouges d'abord** (commit « test rouge » avant tout correctif)
- [ ] `kesh-core` : analyse du relevé sans soldes, un seul solde refusé, deux soldes inchangés (tests de `manual.rs`).
- [ ] `crates/kesh-api/tests/bank_statements_manual_e2e.rs` : AC2, AC3 ; `bank_accounts_e2e.rs` : AC4 (relevé sans soldes seul ; relevé sans soldes plus tardif qu'un relevé à soldes ; plus ancien) ; `closing_checks` : AC5.
- [ ] Vitest `manual-statement.test.ts` (AC1 : `saveBlockReason`, un seul solde) ; `ManualStatementForm.test.ts`.
- [ ] E2E Playwright (spec de la saisie manuelle existante) : saisie sans soldes, accueil sans « Relevé du… » ni écart.

**T2. Backend** : `kesh-core` `manual.rs` (soldes facultatifs, les deux ou aucun, raison nommée) ; `crates/kesh-api/src/routes/bank_statements_manual.rs` (équilibre et écart de départ conditionnels, réponse d'aperçu, octets canoniques et trace d'audit sans solde inventé).

**T3. Frontend** (`features/bank-import` : `manual-statement.ts`, `ManualStatementForm.svelte`) : soldes facultatifs, motif du solde isolé, aperçu sans solde calculé.

**T4. Textes dans les quatre langues** : motif « les deux soldes, ou aucun », aide du formulaire ; `npm run lint-i18n-ownership`.

**T5. Manuel et guide de l'API** (AC7) ; DE, IT, EN plus tard ; aucun PDF commité.

**T6. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : formulaire sans soldes ; motif du solde isolé ; tuile avec relevé sans soldes seul ; tuile avec relevé sans soldes et relevé à soldes.

**T7. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Saisie manuelle d'un relevé** : les soldes de départ et d'arrivée deviennent facultatifs (les deux, ou aucun). Un relevé saisi sans soldes n'est ni contrôlé en équilibre, ni comparé au grand livre : l'accueil n'affiche plus d'écart contre lui.
- **API** : `openingBalance` et `closingBalance` facultatifs à `POST /bank-imports/manual` ; `computedClosingBalance` de l'aperçu est `null` sans solde de départ *(portée à établir en validation : la valeur `null` n'apparaît que pour une requête sans solde de départ, refusée jusqu'ici)*.

## Angles morts assumés (cas rares écrits, non codés)

- **Relevés déjà saisis avec 0 et 0** : indiscernables d'un vrai zéro ; on les supprime et on les resaisit sans soldes. Une phrase au manuel.
- **Un seul solde connu** : refusé, non traité à moitié.
- **Migration** : aucune (colonnes déjà `NULL`) ; aucun rattrapage des relevés existants (ce serait deviner).

## Fichiers touchés (prévus)

- `crates/kesh-core/src/bank_imports/manual.rs` ; `crates/kesh-api/src/routes/bank_statements_manual.rs` ; tests `bank_statements_manual_e2e.rs`, `bank_accounts_e2e.rs`, `closing_checks`.
- `frontend/src/lib/features/bank-import/{manual-statement.ts,ManualStatementForm.svelte}` et leurs tests ; spec E2E de la saisie manuelle.
- quatre `messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/{import-bancaire,tableau-de-bord}.tex` ; `docs/api-external.md`.
- **Modules de production** : `kesh-core`, `kesh-api`, `kesh-i18n`, frontend `features/bank-import` : **quatre**, sous la borne de cinq. `features/homepage` ne change pas (testé seulement). Avec B : un seul module (`kesh-db`, trois requêtes), mais le risque dit à Q1 ; avec C : aucun.

## Questions au Project Lead

Aucune ouverte : Q1 est tranchée (D2).

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) : D1 de Guy reprise ; constat que la saisie exige les deux soldes (D1 ne s'applique pas telle quelle) ; trois voies, A proposée ; aucun code ; aucune écriture sur GitHub.
- 2026-12-08 — **Q1 tranchée par Guy : voie A** (D2). Fiche alignée, validation P1 à lancer (Opus, prompt `95-1-validation-prompt-p1.md`).
