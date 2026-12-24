# Story 114-3 : messages de refus et fiche d'une facture client (lot sans risque ; 5 fermes, 5 conditionnelles)

Status: ready-for-dev

*Fiche rédigée le 2026-12-24 (Opus 5.5), workflow `bmad-create-story` sans interaction, code lu dans le worktree `kesh-114-3` (tête `12fb3148e`, branche `epic/114-nettoyage` = `main` après la v0.29.0 + kickoff). Fichier d'epic : `_bmad-output/planning-artifacts/epic-114-nettoyage.md` ; notes de tri : `kesh-gate-logs/e114/verif-H.md` (toutes les issues de la fiche). Les dix issues ont été relues (`gh issue view`, lecture seule) et **chaque prémisse cherchée au code aujourd'hui** (les numéros de ligne ci-dessous sont ceux du worktree, pas ceux des issues, souvent décalés). **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : textes (quatre locales), replis, un contrôle à l'écran avant un envoi, un formatage d'affichage ; **aucune règle métier, aucune migration, aucun changement du contrat de l'API** (codes d'erreur, statuts et `details` inchangés ; seul le texte de `message` change, ce qui n'est pas un contrat). Release visée : v0.29.1.*

## Story

En tant qu'utilisateur de Kesh,
je veux que les messages de refus disent le bon geste (assistant, compte désigné de mauvais type, dévalidation sous un exercice clos, factures fournisseur d'un lot) et que la fiche d'une facture affiche ses montants tels qu'ils sont enregistrés,
afin de corriger du premier coup, sans chercher un écran qui n'existe pas ou un geste qui ne s'applique pas.

## Décompte (recompté depuis le fichier d'epic, § *114-3*)

10 issues listées = **5 fermes** (#1003, #1065, #875, #1845, #2201) + **5 conditionnelles** (#2203, #1104, #1414, #1965, #1223). Après lecture au code :

| Issue | Prio | Nature | Verdict de la fiche |
|---|---|---|---|
| #1003 | P4 | ferme | **retenue** (§ 1) |
| #1065 | P4 | ferme | **retenue** (§ 2) |
| #875 | P3 | ferme | **retenue** : R3-1, R3-2, R3-4 à faire ; R3-3 déjà réglé ; E2-7 sans objet (§ 3, Q1) |
| #1845 | P4 | ferme | **retenue** (§ 4) |
| #2201 | P3 | ferme | **retenue** (§ 5) |
| #2203 | P4 | conditionnelle | **retenue sous condition** : prémisse rejouée et confirmée, remède par liste de libellés à part (§ 6) |
| #1104 | P4 | conditionnelle | **retenue sous condition** : condition vérifiée aujourd'hui (§ 7, Q1) |
| #1414 | P4 | conditionnelle | **en question** : la condition écrite est **fausse** (les GET sont rejoués) ; un libellé neutre reste possible (§ 8, Q2) |
| #1965 | P4 | conditionnelle | **retenue sous condition** : contrôle à l'écran, refus du serveur intact (§ 9) |
| #1223 | P3 | conditionnelle | **en question** : fermer sur le texte déjà au manuel, sans code (§ 10, Q3) |

**Sorties** : aucune issue entière. Dans #875, **R3-3 est déjà réglé** : `clearCycleErrors()` → `clearRefusals()` → `clearBlockErrors()` vide `payError` et `cancelError` (`frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte:557-561`, `:573-585`) ; **E2-7** renvoie à #870, **fermée** (`gh issue view 870` : `CLOSED`).

**Stories de correction** (changement de règle, d'API ou migration) : aucune.

**Objectif de la story** : 5 fermes + les conditionnelles qui tiennent à l'étape 0 (au plus 3 sans décision : #2203, #1104, #1965) + #1414 et #1223 selon Q2 et Q3. Le nombre fermé se recompte par `gh` à la clôture.

## Questions au Project Lead (la fiche ne tranche pas)

- **Q1 — Fichiers hors de la déclaration du kickoff.** Le tableau de l'epic déclare pour la 114-3 `routes/onboarding.rs`, `kesh-api/src/errors.rs`, les catalogues, `invoices/[id]/+page.svelte`, `SettleInvoiceDialog.svelte` (c), `DegradedBanner.svelte` (c), `audit-log/+page.svelte` (c), `facturation.tex`, `factures-fournisseurs-et-paiements.tex`. Le code impose quatre fichiers de production de plus, chacun pour **une chaîne ou un commentaire** (les gardes exigent repli = catalogue fr-CH) :
  1. `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte:612` — le repli de `supplier-invoices-unvalidate-batch-warning-action` (#875 R3-2) ;
  2. `crates/kesh-api/src/routes/invoice_pdf_service.rs:1116` — le repli de `invoice-pdf-error-amount-invalid` (#1104) ;
  3. `frontend/src/lib/features/dunning/fee-income-account.ts:30-36` — le commentaire « angle mort assumé … suivi par #2203 », périmé une fois #2203 corrigée ;
  4. `_bmad-output/implementation-artifacts/v017-4b-facture-fournisseur-brouillon-ecran.md:371` — annotation datée (#875 R3-4, artefact, non du code).
  Aucune autre story de l'epic ne nomme ces fichiers (vérifié au tableau de l'epic). **Recommandation : accepter l'extension** ; à défaut, #875 et #1104 sortent du lot.
- **Q2 — #1414, bandeau « base indisponible ».** La condition du kickoff (« établir qu'aucune requête n'est rejouée ») **ne tient pas** : `fetchWithRetry` rejoue les GET et HEAD (`frontend/src/lib/shared/utils/api-client.ts:443-445`, `maxAttempts = delays.length + 1` pour une méthode idempotente) et ne rejoue jamais un POST, PUT, PATCH ou DELETE (`:428-429`, une tentative) ; le bandeau s'allume dans les deux cas (`:451`, `:479`) et reste allumé après l'abandon jusqu’au prochain succès (`:474-476`). « Réessai automatique en cours » est donc vrai pour une lecture pendant les essais, faux pour une écriture et après l'abandon. **Recommandation : un libellé qui ne promet rien** — fr-CH « Base de données temporairement indisponible. Une opération enregistrée n'est jamais renvoyée : vérifiez son résultat avant de recommencer. » (de/it/en au § 8) — et l'issue se ferme ; à défaut, #1414 sort du lot et reste ouverte.
- **Q3 — #1223, motif d'échec de la finalisation en français.** Le repli que l'issue propose (« à défaut, une demi-phrase au manuel ») **est déjà écrit** : `docs/manual/fr/chapitres/utilisateur/onboarding.tex:172` (« Il peut être en français, quelle que soit la langue. »). Le motif reste construit en dur (`crates/kesh-api/src/routes/onboarding.rs:1340-1346`, `finalize_refusal_message` ; `:1351-1354`, `finalize_refusal_phrase`). Traduire demande une clé par réglage et par cause dans quatre locales, hors lot. **Recommandation : fermer #1223 sur ce texte** (fermeture par l'orchestrateur, preuve : la ligne citée) ; aucune ligne de code dans la story.
- **Q4 — Règle de splitting.** Modules dont le code de production change : `kesh-api`, `kesh-i18n`, les factures client (`routes/(app)/invoices`, `features/invoices`), plus `supplier-invoices` (un repli, si Q1), `shared` (un repli, si Q2) et `audit-log` (#1965) : **six au plus** si tout tient (`features/dunning` ne change que d'un commentaire). Trois de ces modules ne changent que d'une chaîne. **Recommandation : dérogation** (section ci-dessous), plutôt qu'une scission qui créerait une story pour une chaîne.

## Dérogation règle de splitting (sous Q4)

Si Q1, Q2 et #1965 tiennent, la story touche six modules ; `supplier-invoices` et `shared` n'y changent qu'un repli identique au catalogue, sans logique. Scinder créerait des stories d'une chaîne, qui partageraient les mêmes catalogues et le même compteur `sitesTotal`. Signal déclaré au Project Lead (Q4) ; la validation de la fiche le réexamine.

## Ce qui se lit au code (`12fb3148e`)

### § 1 — #1003 : refus `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` à l'étape bancaire de l'assistant (ferme)

**Constat.** `POST /api/v1/onboarding/bank-account` appelle `refuse_future_claim_account` (`crates/kesh-api/src/routes/onboarding.rs:708-710`, définition `:768-793`), qui rend par `?` le `DbError::BankAccountLedgerIsClaimAccount` de `bank_accounts::refuse_if_ledger_is_claim_account` (`crates/kesh-db/src/repositories/bank_accounts.rs:2153-2168`). Ce `DbError` est rendu par `claim_configuration_response` (`crates/kesh-api/src/errors.rs:8841-8847` → `:10189-10257`) avec les clés `error-bank-account-ledger-is-receivable`/`-payable` (`messages.ftl:41-42`, quatre locales) : « … est le compte débiteurs **désigné dans Administration → Facturation** ». À l'étape 6, ces réglages n'existent pas encore (le doc-comment `onboarding.rs:739-747` le dit lui-même) : le message renvoie à un écran vide. La liste de l'écran exclut déjà ces comptes (`onboarding.tex:152`) : le refus n'est atteint que par un client de l'API ou si le rôle est posé entre-temps.

**Remède.** Même code, même statut 400, **mêmes `details`** (`accountId`, `accountNumber`, `claim`) ; message propre à l'assistant.
- `onboarding.rs` : dans `refuse_future_claim_account`, `map_err` du seul `DbError::BankAccountLedgerIsClaimAccount { account_id, account_number, claim }` vers une variante neuve d'`AppError` (par exemple `OnboardingLedgerIsClaimAccount { account_id, account_number, claim }`) ; toute autre erreur passe inchangée.
- `errors.rs` : le bras `IntoResponse` de cette variante réutilise `claim_configuration_response` (un paramètre de contexte, ou une fonction sœur qui partage la construction des `details` : **DRY**, une seule forme de `details`), avec deux clés neuves :

| Locale | `error-onboarding-bank-account-ledger-is-receivable` (`-payable` : « créanciers » / « Kreditorenkonto » / « creditori » / « payables ») |
|---|---|
| fr-CH | `Le compte { $account } sera le compte débiteurs de la facturation, désigné à la fin de la configuration : un compte bancaire doit être lié à son propre compte de banque. Choisissez un autre compte.` |
| de-CH | `Das Konto { $account } wird das Debitorenkonto der Fakturierung, das am Ende der Einrichtung festgelegt wird: Ein Bankkonto muss mit seinem eigenen Bankkonto in der Buchhaltung verknüpft werden. Wählen Sie ein anderes Konto.` |
| it-CH | `Il conto { $account } sarà il conto debitori della fatturazione, designato alla fine della configurazione: un conto bancario deve essere collegato al proprio conto di banca. Scegliete un altro conto.` |
| en-CH | `Account { $account } will be the receivables account for invoicing, designated when the setup finishes: a bank account must be linked to its own bank ledger account. Choose another account.` |

Replis Rust = texte fr-CH à l'identique. Avant d'ajouter la variante, `grep -n "AppError::" crates/kesh-api/src/errors.rs` sur les `match` exhaustifs (codes, statuts, journalisation) : chaque bras reçoit la variante.

**AC1.** Les comptes de rôle `Receivable` et `Payable` refusés à l'étape 6 rendent `400 BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT`, des `details` identiques à ceux de `POST /bank-accounts`, un message qui nomme le compte, ne contient plus « Administration » et propose d'en choisir un autre, aux quatre locales. `POST /bank-accounts` garde son message actuel.

**Preuve.** `crates/kesh-api/tests/onboarding_bank_account_e2e.rs:649-677` (`bank_step_refuses_the_claim_role_accounts`) : ajouter `assert!(!message.contains("Administration"))` et `assert!(message.contains("Choisissez un autre compte"))`, et l'égalité de `resp["error"]["details"]` avec `{accountId, accountNumber, claim}` — **rouges sans le correctif** (le message actuel contient « Administration → Facturation »). Le doc-comment du test (« avec le code et le rendu de `POST /bank-accounts` ») se réécrit (« le code et les `details` »). Le test de `bank_accounts_e2e.rs:1693-1760` reste vert, inchangé (non-régression du message général). Test unitaire de `errors.rs` (patron `:11903-11913`) sur la variante neuve : code, `details`, clé.

### § 2 — #1065 : conseil du refus d'un compte désigné de mauvais type (ferme)

**Constat.** `error-designated-account-wrong-type-action` (`messages.ftl:443`, quatre locales ; repli `crates/kesh-api/src/errors.rs:4108-4111`) met sur le même plan « désigner un compte du bon type, ou rendre au compte son type d'origine » ; la seconde voie ne vaut pas pour une désignation jamais du bon type (désignation posée par une migration). Le manuel des factures client dit déjà la bonne hiérarchie (`docs/manual/fr/chapitres/utilisateur/facturation.tex:362-370` : étapes « Désignez un compte imputable et du bon type », puis « Un compte qui a changé de type peut aussi reprendre son type d'origine ») ; celui des factures fournisseur non (`factures-fournisseurs-et-paiements.tex:178-180`, « désigner un compte du bon type, ou rendre au compte son type d'origine »).

**Remède (texte seul).**

| Locale | `error-designated-account-wrong-type-action` |
|---|---|
| fr-CH | `Rien n’a été enregistré. Un administrateur doit désigner, dans le réglage concerné, un compte du bon type — ou, si ce compte a changé de type depuis sa désignation, lui rendre son type d’origine —, puis l’opération pourra être relancée telle quelle.` |
| de-CH | `Es wurde nichts gespeichert. Eine Administratorin oder ein Administrator muss in der betreffenden Einstellung ein Konto des richtigen Typs festlegen – oder, falls das Konto seit seiner Festlegung den Typ gewechselt hat, ihm seinen ursprünglichen Typ zurückgeben –, danach kann der Vorgang unverändert erneut ausgeführt werden.` |
| it-CH | `Nulla è stato registrato. Un amministratore deve designare nell’impostazione interessata un conto del tipo giusto — oppure, se il conto ha cambiato tipo dopo la designazione, restituirgli il suo tipo d’origine —, poi l’operazione potrà essere rilanciata così com’è.` |
| en-CH | `Nothing has been saved. An administrator must designate an account of the right type in the setting concerned — or, if the account has changed type since it was designated, give it back its original type — and the operation can then be run again as it is.` |

Le repli `errors.rs:4110` suit à l'identique. Les jetons « bon type » et « type d’origine » restent : la garde négative de `crates/kesh-api/tests/invoice_vat_codes_e2e.rs:1373-1376` (refus de rôle sans conseil de type) garde son sens. Manuel : `factures-fournisseurs-et-paiements.tex:178-180`, la parenthèse devient « (désigner un compte du bon type ; un compte qui a changé de type peut aussi reprendre son type d'origine) » ; dans le même paragraphe (`:170-180`), les mentions de version du corps (« Jusqu'à la version~0.17.0 … », « \emph{Depuis la 0.17.7} ») se retirent (règle : le corps décrit la dernière version ; LOW dans le périmètre, même fichier).

**AC2.** Les quatre locales et le repli portent le nouveau texte ; le manuel des factures fournisseur dit la voie générale puis celle d'un compte retypé.

**Preuve.** Les tests qui citent l'ancienne phrase mot à mot passent au nouveau texte et **rougissent contre l'ancien catalogue** : `crates/kesh-api/tests/designated_account_type_e2e.rs:30` (`ACTION`), `crates/kesh-api/src/errors.rs:12218-12219` (`phrase_de_type`), `frontend/src/routes/(app)/invoices/[id]/invoice-validate-page.test.ts:190`. Grep du symptôme (valeur) : `grep -rn "ou rendre au compte son type\|oder dem Konto seinen ursprünglichen\|oppure restituire al conto\|or give the account back" crates frontend docs` ne rend plus rien hors historique.

### § 3 — #875 : points restants de la revue de la v017-4b (ferme ; R3-1, R3-2, R3-4)

**Constat.**
- **R3-1** : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex:476-479` : « sa fiche, **au-dessus du bouton**, nomme ce lot et sa date de confirmation, **pour tous les rôles** ». Au code (`supplier-invoices/[id]/+page.svelte:1120-1140`), le fait du lot s'affiche pour tous (`confirmedBatchFact`), mais le bouton *Repasser en brouillon* et la consigne seulement si `canManage` ; la date manque quand `confirmedAt` est nul (`:593-605`, clé `-undated`, `messages.ftl:3709`).
- **R3-2** : `supplier-invoices-unvalidate-batch-warning-action` (`fr-CH/messages.ftl:3710`) dit « elle a **peut-être** déjà été payée », `supplier-invoices-settlement-cancel-batch-warning` (`:3565`) « elle a déjà été payée », sous la même condition (« Si la banque a exécuté le paiement… ») ; même écart en de-CH (`:3660` « vielleicht » / `:3520`), it-CH (`:3661` « forse » / `:3521`), en-CH (`:3666` « may » / `:3526`). La condition porte déjà le doute : le « peut-être » est de trop. it-CH `:3661` tutoie (« verifica ») alors que l'italien de Kesh emploie « voi ».
- **R3-4** : fiche `v017-4b-facture-fournisseur-brouillon-ecran.md:371` : « S1-ftl … tuée après `48b39fbd` » ; la campagne a tourné sur l'arbre de travail, avant le commit.

**Remède.**
- R3-1 : réécrire la phrase (`:476-480`) : « sa fiche nomme ce lot, avec sa date de confirmation quand elle est connue, pour tous les rôles ; pour qui peut écrire, la fiche, au-dessus du bouton \emph{Repasser en brouillon}, et la confirmation ajoutent que si la banque a exécuté l'ordre, la facture a déjà été payée~: vérifiez le relevé avant de changer son montant. »
- R3-2 (sous Q1) : `-unvalidate-batch-warning-action` sans le « peut-être » : fr-CH « Si la banque a exécuté le paiement de cette facture, elle a déjà été payée : vérifiez le relevé avant de changer son montant. » ; de-CH « … wurde sie bereits bezahlt: Prüfen Sie … » ; it-CH « … è già stata pagata: verificate l’estratto conto prima di modificarne l’importo. » ; en-CH « … it has already been paid: check the bank statement before changing its amount. » Repli `supplier-invoices/[id]/+page.svelte:612` à l'identique ; manuel `:479` suit (déjà dans la phrase réécrite de R3-1).
- R3-4 : annotation datée en fin de la ligne 371 de la fiche v017-4b (« *2026-12-2x : la campagne a tourné sur l'arbre de travail, avant ce commit (#875 R3-4).* ») ; l'entrée d'origine ne se réécrit pas (règle *Recompter*).

**AC3.** Le manuel ne dit plus « au-dessus du bouton … pour tous les rôles » ni une date toujours présente ; les deux consignes de lot disent « a déjà été payée » aux quatre locales, it-CH au « voi » ; la fiche v017-4b porte l'annotation.

**Preuve.** `frontend/src/routes/(app)/supplier-invoices/[id]/supplier-invoice-draft-page.test.ts:536` (`CONSIGNE`) passe au nouveau texte et rougit contre l'ancien catalogue (`:568` lit la valeur fr-CH) ; étendre la même assertion aux trois autres locales (absence de « vielleicht », « forse », « may already »). Grep du symptôme : `grep -rn "peut-être déjà été payée\|vielleicht bereits bezahlt\|forse già stata pagata\|may already have been paid" crates frontend docs` vide (aujourd'hui : 7 sites — 4 catalogues, le repli, le test, le manuel).

### § 4 — #1845 : dévalidation refusée sous un exercice clos (ferme)

**Constat.** `confirmUnvalidate` (`frontend/src/routes/(app)/invoices/[id]/+page.svelte:673-712`) affiche `err.message` tel quel (`:699-701`). Sous l'exercice de la facture clos, le serveur rend `FISCAL_YEAR_CLOSED` avec `error-fiscal-year-closed-generic` (`crates/kesh-api/src/errors.rs:9379-9381`, `fr-CH/messages.ftl:430`), sans remède ; sous un exercice **postérieur** clos, `LATER_FISCAL_YEAR_CLOSED` (`errors.rs:8291-8294`, `messages.ftl:582`) conseille une « contre-passation », alors que pour une facture le geste est l'avoir. Le manuel le sait et s'en excuse : `facturation.tex:1410-1411` (« le message dit « contre-passation » : c'est l'avoir »).

**Remède (écran seul ; `routes/invoices.rs` et `errors.rs` intacts pour ces codes).** Dans le `catch` de `confirmUnvalidate`, si `isApiError(err)` et `err.code` vaut :
- `FISCAL_YEAR_CLOSED` → `i18nMsg('invoice-unvalidate-error-fiscal-year-closed', "Cette facture appartient à un exercice clôturé : elle ne peut plus repasser en brouillon. Corrigez-la par un avoir.")` ;
- `LATER_FISCAL_YEAR_CLOSED` → `i18nMsg('invoice-unvalidate-error-later-fiscal-year-closed', "Un exercice postérieur est clôturé et son bilan reprend cette facture : elle ne peut plus repasser en brouillon. Corrigez-la par un avoir, ou demandez à un administrateur de rouvrir les exercices postérieurs clôturés, du plus récent au plus ancien.")` ;
- sinon `err.message`, comme aujourd'hui (le commentaire `:696-698` se nuance : deux codes ont leur texte propre).

de-CH : « Diese Rechnung gehört zu einem abgeschlossenen Geschäftsjahr: Sie kann nicht mehr in den Entwurf zurückgesetzt werden. Korrigieren Sie sie mit einer Gutschrift. » / « Ein späteres Geschäftsjahr ist abgeschlossen, und seine Bilanz übernimmt diese Rechnung: Sie kann nicht mehr in den Entwurf zurückgesetzt werden. Korrigieren Sie sie mit einer Gutschrift, oder bitten Sie eine Administratorin oder einen Administrator, die späteren abgeschlossenen Geschäftsjahre wieder zu öffnen, beginnend mit dem jüngsten. » ; it-CH : « Questa fattura appartiene a un esercizio chiuso: non può più tornare in bozza. Correggetela con una nota di credito. » / « Un esercizio successivo è chiuso e il suo bilancio riprende questa fattura: non può più tornare in bozza. Correggetela con una nota di credito, oppure chiedete a un amministratore di riaprire gli esercizi successivi chiusi, partendo dal più recente. » ; en-CH : « This invoice belongs to a closed fiscal year: it can no longer go back to draft. Correct it with a credit note. » / « A later fiscal year is closed and its balance sheet carries this invoice: it can no longer go back to draft. Correct it with a credit note, or ask an administrator to reopen the later closed fiscal years, starting with the most recent. » (Terme « avoir » de chaque locale : reprendre celui des clés `credit-note-*` existantes, `grep -n "^credit-note-" crates/kesh-i18n/locales/*/messages.ftl`.)

**AC4.** Les deux refus affichent leur texte propre (encadré et toast) aux quatre locales ; un autre refus garde le message du serveur. Le manuel retire la parenthèse d'excuse de `facturation.tex:1411`.

**Preuve.** Test Vitest dans `invoice-validate-page.test.ts` (le mock `unvalidateInvoice` existe, `:59`) : rejet `{code:'FISCAL_YEAR_CLOSED', message:'MOTIF-SERVEUR'}` → l'encadré contient « avoir » et non « MOTIF-SERVEUR » ; idem `LATER_FISCAL_YEAR_CLOSED` ; un troisième code (`PERIOD_LOCKED` ou autre) → « MOTIF-SERVEUR ». **Rouges sans le correctif.** Grep du symptôme : `grep -rn "c'est l'avoir\|c’est l’avoir" docs/manual` vide.

### § 5 — #2201 : prix unitaire de la fiche à deux décimales (ferme)

**Constat.** `frontend/src/routes/(app)/invoices/[id]/+page.svelte:1855` : `{formatInvoiceTotal(l.unitPrice)}` (deux décimales : `invoice-helpers.ts:102-104`) ; un prix enregistré `10.0049` s'affiche `10.00`. `formatExactAmount` (`frontend/src/lib/features/invoices/invoice-helpers.ts:92-96`) rend deux décimales, ou quatre s'il y a une fraction de centime, au format suisse, et sert déjà aux autres montants de la fiche (`:1930`, `:1943`).

**Remède.** `:1855` → `{formatExactAmount(l.unitPrice)}` (import déjà présent, `:80`). Le total de ligne (`:1880`) n'est pas dans l'issue : il ne change pas. Note : l'issue évoque « au plus court » (règle de réouverture, `facturation.tex:204`) ; l'affichage de la fiche suit la règle de ses autres montants (centime, ou quatre décimales), choix du kickoff.

**AC5.** Un prix `10.0049` s'affiche `10.0049`, `1500.0000` s'affiche `1’500.00`.

**Preuve.** `invoice-display-page.test.ts` (fixture `:171`, `unitPrice: "10.00"`) : un cas `unitPrice: "10.0049"` attend `10.0049` dans la ligne — **rouge sans le correctif** (`10.00`). Contrôle E2E : aucune spec n'attend un prix à quatre décimales tronqué (`grep -rn "unitPrice" frontend/tests/e2e` : fixtures `10.00`, inchangées à l'affichage).

### § 6 — #2203 : compte des frais archivé « #id » au règlement (conditionnelle)

**Condition du kickoff** : prémisse à rejouer ; une liste de libellés à part, sinon sortie. **Rejouée aujourd'hui** : le dialogue reçoit `accounts={settleAccounts}` (`invoices/[id]/+page.svelte:2411`), chargés par `fetchAccounts(false)` (`:999-1004`), sans les archivés ; `feeAccountLabel(accounts, feeIncomeAccountId)` (`frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte:421` ; `features/dunning/fee-income-account.ts:37-42`) rend `#<id>` pour un compte absent. Passer `fetchAccounts(true)` à `accounts` changerait `receivableIds` (`SettleInvoiceDialog.svelte:146`, `accountIdsWithRole` **sans filtre `active`**, `account-options.ts:102-104`) et donc les comptes bancaires proposés (`:156`) : **non**. La page tient déjà une liste complète, archivés inclus : `accounts = await fetchAccounts(true)` (`+page.svelte:562-571`). **Condition tenue.**

**Remède.** Prop facultative `labelAccounts?: AccountResponse[]` du dialogue (défaut : `accounts`), lue seulement par `feeAccountLabel` (`:421`) ; la page passe `labelAccounts={accounts}`. Le commentaire `fee-income-account.ts:30-36` (« angle mort assumé … suivi par #2203 ») se réécrit (sous Q1). Aucun filtre, aucune liste proposable ne change.

**AC6.** Un compte des frais archivé s'affiche « numéro nom (archivé) » dans l'avis de la part des frais ; les comptes bancaires proposés sont les mêmes qu'avant.

**Preuve.** Test du dialogue (`SettleInvoiceDialog.test.ts`, existant) : `accounts` sans le compte des frais, `labelAccounts` avec ce compte `active: false` → `settle-fee-part` contient « (archivé) » et le numéro, non `#` — **rouge sans le correctif**. Étape 0 : rejouer la prémisse (`:146` toujours sans filtre `active`, `:2411` toujours `settleAccounts`) ; si elle a changé, l'issue sort.

### § 7 — #1104 : bornes du montant du PDF au format suisse (conditionnelle)

**Condition du kickoff** : aucun test ni manuel ne cite l'ancienne forme. **Vérifiée aujourd'hui** : `grep -rn "999 999 999" crates frontend docs website` ne rend que les quatre catalogues (`fr-CH/messages.ftl:1248`, `de-CH`, `it-CH`, `en-CH:1172`) et le repli `crates/kesh-api/src/routes/invoice_pdf_service.rs:1116` ; `textes_coherents.rs:1372` ne contrôle que le nombre de variables (`("invoice-pdf-error-amount-invalid", 1, &[])`). **Condition tenue.**

**Remède.** « 999 999 999.99 » → « 999’999’999.99 » (apostrophe typographique U+2019, celle des autres bornes des catalogues, par exemple `messages.ftl:2325`) aux quatre catalogues et au repli (sous Q1).

**AC7.** Plus aucun « 999 999 999 » dans le dépôt (hors historique).

**Preuve.** Assertion dans le test de table de `invoice_pdf_service.rs` (`:2240-2244`, entrée `C::MontantInvalide`) : le message rendu en fr-CH contient `999’999’999.99` — **rouge sans le correctif**. Étape 0 : rejouer le grep de la condition.

### § 8 — #1414 : bandeau « réessai automatique en cours » (conditionnelle, sous Q2)

**Constat.** `frontend/src/lib/shared/components/DegradedBanner.svelte:14-17` (clé `db-unavailable-banner`, `messages.ftl:91` des quatre locales). Comportement réel : § Q2. Le manuel en parle une fois (`facturation.tex:120`, « Un bandeau d'échec ou de réessai automatique peut s'afficher à côté de l'avis~: l'avis fait foi. »).

**Remède (si Q2 acceptée).** fr-CH « Base de données temporairement indisponible. Une opération enregistrée n'est jamais renvoyée : vérifiez son résultat avant de recommencer. » ; de-CH « Datenbank vorübergehend nicht verfügbar. Ein gespeicherter Vorgang wird nie erneut gesendet: Prüfen Sie sein Ergebnis, bevor Sie es erneut versuchen. » ; it-CH « Database temporaneamente non disponibile. Un’operazione registrata non viene mai rinviata: verificatene il risultato prima di riprovare. » ; en-CH « Database temporarily unavailable. A saved operation is never sent again: check its result before trying again. » Repli `DegradedBanner.svelte:16` identique. Manuel `facturation.tex:120` : « Un bandeau « base indisponible » peut s'afficher à côté de l'avis~: l'avis fait foi. » ; et une règle au chapitre où vit le bandeau, si elle n'y est pas (`grep -rn "indisponible" docs/manual/fr`) : « Kesh réessaie seul une lecture ; il ne renvoie jamais une écriture. »

**AC8.** Le bandeau ne promet plus de réessai, aux quatre locales ; le manuel dit la règle une fois.

**Preuve.** Test Vitest du bandeau (créer `DegradedBanner.test.ts` s'il n'existe pas) : `apiHealth.setDegraded()` → le texte ne contient pas « réessai » — rouge contre l'ancien catalogue. Le commentaire de `frontend/tests/e2e/supplier-invoice-unknown-outcome.spec.ts:162` (« bandeau « réessai automatique » ») se met à jour. Grep : `grep -rn "réessai automatique\|Wiederholungsversuch läuft\|retrying automatically\|nuovo tentativo automatico" crates frontend docs` vide.

### § 9 — #1965 : export du journal d'audit sur une période inversée (conditionnelle)

**Condition du kickoff** : le contrôle côté écran avant l'envoi, sans changer le refus du serveur. **Tenable** : `loadList` contrôle déjà `dateFrom > dateTo` à l'écran (`frontend/src/routes/(app)/audit-log/+page.svelte:89-100`, clé `audit-log-error-date-range`) ; `exportCsv` (`:195-213`) envoie sans contrôle, et le serveur refuse avec `audit-log-query-error-date-range-inverted` (« dateFrom doit être inférieur ou égal à dateTo », `crates/kesh-api/src/routes/audit_log.rs:164`, `fr-CH/messages.ftl:4330`), des noms d'API que l'écran ne montre pas. Le commentaire `:89-90` (« message non traduit ») est périmé : la clé existe aux quatre locales.

**Remède.** Extraire le contrôle en une fonction locale (par exemple `plageInversee(): string | null`) appelée par `loadList` **et** `exportCsv` ; à l'export, le texte va dans `exportError` (encadré existant `:329-333`), aucun appel au serveur. `audit_log.rs` ne change pas. Corriger le commentaire.

**AC9.** Une période inversée n'appelle pas `exportAuditLogCsv` et affiche « La date de début doit précéder ou égaler la date de fin. » ; le refus du serveur reste identique.

**Preuve.** `audit-log-page.test.ts` (mock `exportMock`, `:42-46`) : dates inversées, clic sur `audit-log-export` → `exportMock` non appelé et `audit-log-export-error` contient le texte — **rouge sans le correctif**. Étape 0 : vérifier `audit_log.rs:164` intact.

### § 10 — #1223 : motif d'échec de la finalisation (conditionnelle, sous Q3)

Constat et recommandation : Q3. Aucune tâche de code ; si Guy accepte, l'orchestrateur ferme l'issue avec la preuve `onboarding.tex:172`.

## Critères d'acceptation (récapitulatif)

AC1 à AC9 ci-dessus, plus :
- **AC10 (manuel)** : chaque règle visible touchée est au manuel FR, **une fois** (§ *Tâche manuel*) ; aucun document pour l'utilisateur ne nomme un epic (`grep -rn "Epic[ ~]*[0-9]" docs/manual/fr` sur les lignes touchées) ; `textes_coherents` vert.
- **AC11 (i18n)** : toute clé neuve ou modifiée l'est aux quatre locales (`fr-CH`, `de-CH`, `it-CH`, `en-CH`) avec un repli identique au fr-CH ; `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts:1893`, valeur 5736 au `12fb3148e`) recompté depuis la garde.
- **AC12** : aucun code d'erreur, statut ou `details` ne change (`git diff` sur `docs/api-external.md` vide).

## Tâche manuel (`docs/manual/fr/`, `.tex` seulement ; PDF régénérés à la release)

1. `factures-fournisseurs-et-paiements.tex:170-180` : conseil du compte de mauvais type (#1065) et mentions de version du corps retirées.
2. `factures-fournisseurs-et-paiements.tex:476-480` : phrase du lot confirmé (#875 R3-1, R3-2).
3. `facturation.tex:1411` : parenthèse « le message dit « contre-passation » » retirée (#1845) ; `:1410` inchangée.
4. `facturation.tex:120` et règle du bandeau (#1414, si Q2).
5. `tracabilite-journal-d-audit.tex`, § *Exporter le journal en CSV* (`:112-130`) : « Une date \emph{Du} postérieure à la date \emph{Au} est refusée à l'écran, pour la liste comme pour l'export. » (#1965 ; vérifier qu'elle n'est pas déjà au § des filtres `:78-90`, une règle s'écrit une fois.)
6. #1003 : rien à ajouter (`onboarding.tex:152` dit déjà que la liste exclut ces comptes) ; #2201 : la règle d'affichage (« La fiche affiche chaque montant au centime, ou aux quatre décimales s'il porte une fraction de centime ») s'ajoute à `facturation.tex` si elle n'y est pas (`grep -n "fraction de centime" docs/manual/fr/chapitres/utilisateur/facturation.tex`) ; #2203, #1104 : rien.
7. Passe de validation : `pdftotext <pdf> - | tr '\n' ' ' | tr -s ' '` avant de greper ; les traductions DE/IT/EN des manuels n'existent pas encore (`docs/manual/de/` ne porte qu'un README) : seul le FR change.

**Grep du symptôme, par correction (valeur, pas formulation)** : « Administration → Facturation » dans les sorties de l'onboarding ; « type d’origine » ; « peut-être déjà été payée » et jumeaux ; « contre-passation » côté facture ; `unitPrice` ; `#${id}` de `feeAccountLabel` ; « 999 999 999 » ; « réessai automatique » et jumeaux ; « dateFrom doit ». Sur tout le dépôt : code, tests, catalogues des quatre locales, replis Svelte et Rust, doc-comments, fiches, manuels, guide de l'API.

## Fichiers touchés

Déclarés par l'epic : `crates/kesh-api/src/routes/onboarding.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte` (c), `frontend/src/lib/shared/components/DegradedBanner.svelte` (c), `frontend/src/routes/(app)/audit-log/+page.svelte` (c), `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`. **Hors déclaration, sous Q1** : les quatre fichiers de Q1 ; `tracabilite-journal-d-audit.tex` (manuel, #1965). Tests : `onboarding_bank_account_e2e.rs`, `designated_account_type_e2e.rs`, `invoice_pdf_service.rs` (module de tests), `invoice-validate-page.test.ts`, `invoice-display-page.test.ts`, `SettleInvoiceDialog.test.ts`, `audit-log-page.test.ts`, `supplier-invoice-draft-page.test.ts`, `DegradedBanner.test.ts` (si Q2).

**Partagés avec les autres stories de l'epic (rédigées en parallèle)** : les quatre catalogues (114-4, 114-6, et 114-5 si #1170 tient) et `sitesTotal` d'`i18n-keys.test.ts`. La 114-3 écrit ses clés **dans son bloc** (clés voisines de celles qu'elle modifie ; les clés neuves à côté de leurs sœurs : `error-bank-account-ledger-is-*`, `invoice-unvalidate-*`) ; un conflit se résout en gardant les deux côtés ; `sitesTotal` se **recompte après chaque fusion** dans la branche d'epic, jamais additionné à la main. **Recoupements hors epic** (fichier d'epic) : `kesh-api/src/errors.rs` et `facturation.tex` avec l'Epic 70 ; `errors.rs` avec l'Epic 80 : le second arrivé résout.

## Tâches (tests d'abord)

0. [ ] **Étape 0** : rejouer les conditions — #2203 (§ 6), #1104 (§ 7), #1965 (§ 9) ; relever les réponses à Q1 à Q4 ; une conditionnelle qui ne tient pas sort du lot et se dit au Change Log.
1. [ ] #1003 : tests rouges (§ 1), puis variante d'`AppError`, bras de réponse, deux clés × quatre locales, replis.
2. [ ] #1065 : tests rouges (trois sites cités), puis catalogues et repli.
3. [ ] #875 : test rouge (`CONSIGNE`), puis catalogues, repli (Q1), annotation de la fiche v017-4b.
4. [ ] #1845 : tests Vitest rouges, puis `confirmUnvalidate`, deux clés × quatre locales.
5. [ ] #2201 : test rouge, puis `:1855`.
6. [ ] #2203 (si étape 0) : test rouge, prop `labelAccounts`, commentaire de `fee-income-account.ts`.
7. [ ] #1104 (si étape 0) : assertion rouge, catalogues, repli.
8. [ ] #1414 (si Q2) : test rouge, catalogues, repli, commentaire de la spec E2E.
9. [ ] #1965 (si étape 0) : test rouge, contrôle partagé, commentaire.
10. [ ] Tâche manuel ; grep du symptôme pour chaque correction ; `sitesTotal` recompté.
11. [ ] Recette visuelle ; gates.

## Gates

- **Entre deux passes (ciblé)** : `cargo fmt --all -- --check` ; `cargo clippy --workspace --all-targets -- -D warnings` ; `cargo nextest run -E 'binary(onboarding_bank_account_e2e) | binary(designated_account_type_e2e) | binary(invoice_vat_codes_e2e) | binary(textes_coherents) | binary(bank_accounts_e2e)'` ; `cargo nextest run -p kesh-api --lib` (tests de `errors.rs` et d'`invoice_pdf_service.rs`) ; `cargo nextest run -p kesh-i18n`. **`textes_coherents` à chaque passe** : catalogues et manuels changent (leçon de la v0.29.0 : le gate ciblé par défaut ne le lance pas).
- **Front** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous `scripts/mem-guard.sh`).
- **Clôture** : gate complet (base remise à zéro, `scripts/gate-ci.sh` ou les quatre commandes de la CI) et **E2E complet** au dernier commit de code (montage de `docs/testing.md`, `LANG=fr_CH.UTF-8`) ; vert = seulement les échecs attendus, jugés fichier par fichier.
- Aucun `kesh-db` touché : pas d'exception `kesh-db`.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e114/114-3/`, thème clair, base de démonstration)

Avant et après : la ligne d'une facture à prix `10.0049` sur sa fiche (#2201) ; l'encadré du refus de dévalidation sous un exercice clos, en français et en une autre locale (#1845) ; l'avis de la part des frais avec un compte des frais archivé (#2203) ; le bandeau « base indisponible » (#1414, si Q2) ; l'encadré du refus d'export du journal d'audit (#1965) ; le bloc du lot confirmé d'une facture fournisseur, rôle Comptable (#875 R3-2). #1003 n'a pas d'état visible à l'écran (la liste exclut ces comptes) : sa preuve est le test d'API.

## Notes de version

- Les messages de refus disent le bon geste : à l'étape du compte bancaire de l'assistant, le refus d'un futur compte débiteurs ou créanciers ne renvoie plus à des réglages qui n'existent pas encore ; le refus d'un compte désigné de mauvais type propose d'abord d'en désigner un autre ; la dévalidation d'une facture refusée par un exercice clôturé propose l'avoir ; la consigne d'une facture fournisseur d'un lot confirmé dit sans détour qu'une facture dont la banque a exécuté le paiement est payée.
- La fiche d'une facture affiche le prix unitaire tel qu'il est enregistré (jusqu'à quatre décimales) ; le dialogue de règlement nomme un compte des frais archivé au lieu de son numéro interne.
- Le journal d'audit refuse à l'écran l'export d'une période inversée, avec le même message que la liste ; les bornes du montant d'une QR-facture s'écrivent au format suisse. (Sous réserve des conditions de la fiche : le bandeau « base indisponible » ne promet plus de réessai.)
- Sans migration ; aucun code d'erreur ni champ de l'API ne change.

## Angles morts assumés

- #1003 : le refus n'est atteignable que par l'API ou après un rôle posé entre deux écrans ; aucune capture.
- #2201 : l'affichage suit la règle « centime, ou quatre décimales », non « au plus court » : `0.125` s'affiche `0.1250`. Sans effet sur les comptes.
- #1845 : un refus d'un autre motif (période verrouillée, rapprochement) garde le message du serveur.

## Hors périmètre

La traduction du motif de finalisation (#1223, Q3) ; le total de ligne de la fiche ; le message de `POST /bank-accounts` ; le refus serveur de l'export (`audit_log.rs:164`).

## Change Log

- 2026-12-24 : fiche rédigée (Opus 5.5, `bmad-create-story` sans interaction) ; aucune passe de validation encore. Décompte : 10 issues listées (5 fermes, 5 conditionnelles) ; 0 sortie entière (R3-3 de #875 réglé, E2-7 sans objet) ; 4 questions au Project Lead.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
