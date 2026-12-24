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
| #1003 | P4 | ferme | **en attente de Q5** : cas que l'écran n'atteint pas ; variante simple recommandée, sans code (§ 1, Q5) |
| #1065 | P4 | ferme | **retenue** (§ 2) |
| #875 | P3 | ferme | **retenue** : R3-1, R3-2, R3-4 à faire ; R3-3 déjà réglé ; E2-7 sans objet (§ 3, Q1) |
| #1845 | P4 | ferme | **retenue** (§ 4) |
| #2201 | P3 | ferme | **retenue** (§ 5) ; le second site du même symptôme (`ProductPicker.svelte:118`, Epic 70) est hors lot |
| #2203 | P4 | conditionnelle | **retenue sous condition** : prémisse rejouée et confirmée, remède par liste de libellés à part (§ 6) |
| #1104 | P4 | conditionnelle | **retenue sous condition** : condition vérifiée aujourd'hui (§ 7, Q1) |
| #1414 | P4 | conditionnelle | **en question** : la condition écrite est **fausse** (les GET sont rejoués) ; un libellé neutre reste possible (§ 8, Q2) |
| #1965 | P4 | conditionnelle | **retenue sous condition** : contrôle à l'écran, refus du serveur intact ; la ligne du manuel qui deviendrait fausse (R022) est dans un chapitre de la 113-3, hors lot : l'issue ne se ferme qu'avec sa réécriture dans la même release (§ 9) |
| #1223 | P3 | conditionnelle | **en question** : fermer sur le texte déjà au manuel, sans code (§ 10, Q3) |

**Sorties** : aucune issue entière. Dans #875, **R3-3 est déjà réglé** : `clearCycleErrors()` → `clearRefusals()` → `clearBlockErrors()` vide `payError` et `cancelError` (`frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte:557-561`, `:573-585`) ; **E2-7** renvoie à #870, **fermée** (`gh issue view 870` : `CLOSED`).

**Stories de correction** (changement de règle, d'API ou migration) : aucune.

**Objectif de la story** : 4 fermes sans décision (#1065, #875, #1845, #2201) + #1003 selon Q5 + les conditionnelles qui tiennent à l'étape 0 (au plus 3 sans décision : #2203, #1104, #1965 — celle-ci sous la réserve du manuel, § 9) + #1414 et #1223 selon Q2 et Q3. Le nombre fermé se recompte par `gh` à la clôture.

**Milestones (pour l'orchestrateur, constat de la passe 1)** : #1003, #875, #1845 et #1965 n'ont pas de milestone ; #1065, #2201, #2203, #1104, #1414 et #1223 sont à « Plus tard ». La règle veut le milestone de la release au kickoff ; la fiche n'écrit pas sur GitHub.

## Questions au Project Lead (la fiche ne tranche pas)

- **Q1 — Fichiers hors de la déclaration du kickoff.** Le tableau de l'epic déclare pour la 114-3 `routes/onboarding.rs`, `kesh-api/src/errors.rs`, les catalogues, `invoices/[id]/+page.svelte`, `SettleInvoiceDialog.svelte` (c), `DegradedBanner.svelte` (c), `audit-log/+page.svelte` (c), `facturation.tex`, `factures-fournisseurs-et-paiements.tex`. Hors de cette déclaration, la liste entière, recomptée (5 fichiers à trancher) :
  - **Code de production (3)**, chacun pour **une chaîne ou un commentaire** (les gardes exigent repli = catalogue fr-CH) :
    1. `frontend/src/routes/(app)/supplier-invoices/[id]/+page.svelte:612` — le repli de `supplier-invoices-unvalidate-batch-warning-action` (#875 R3-2) ;
    2. `crates/kesh-api/src/routes/invoice_pdf_service.rs:1116` — le repli de `invoice-pdf-error-amount-invalid` (#1104) ;
    3. `frontend/src/lib/features/dunning/fee-income-account.ts:30-36` — le commentaire « angle mort assumé … suivi par #2203 », périmé une fois #2203 corrigée.
  - **Manuel (1)** : `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`, près de `:121` (R7, « Un message d'erreur n'est pas une preuve ») — la règle du bandeau (#1414, seulement si Q2) ; la 114-6 touche le même fichier, bloc distinct.
  - **Artefact (1)** : `_bmad-output/implementation-artifacts/v017-4b-facture-fournisseur-brouillon-ecran.md:371` — annotation datée (#875 R3-4, non du code).
  - **Tests et specs hors déclaration** : admis par l'arbitrage de l'orchestrateur (ils ne servent qu'à prouver ou accompagner le correctif), inventoriés au § *Fichiers touchés* ; ils ne sont pas soumis ici.
  - **Écarté de la liste** : `tracabilite-journal-d-audit.tex` (R022, #1965) — chapitre tenu par la 113-3 de la même release, **hors lot** (§ 9).
  Aucune autre story de l'epic ne nomme les trois fichiers de production ni l'artefact (vérifié au tableau de l'epic). **Recommandation : accepter l'extension** ; à défaut, #875 et #1104 sortent du lot, et #1414 perd sa règle au manuel (elle sort alors elle aussi, une règle visible s'écrivant au manuel).
- **Q2 — #1414, bandeau « base indisponible ».** La condition du kickoff (« établir qu'aucune requête n'est rejouée ») **ne tient pas** : `fetchWithRetry` rejoue les GET et HEAD (`frontend/src/lib/shared/utils/api-client.ts:443-445`, `maxAttempts = delays.length + 1` pour une méthode idempotente) et ne rejoue jamais un POST, PUT, PATCH ou DELETE (`:428-429`, une tentative) ; le bandeau s'allume dans les deux cas (`:451`, `:479`) et reste allumé après l'abandon jusqu’au prochain succès (`:474-476`). « Réessai automatique en cours » est donc vrai pour une lecture pendant les essais, faux pour une écriture et après l'abandon. **Recommandation : un libellé qui ne promet rien** — fr-CH « Base de données temporairement indisponible. Vérifiez l'état de votre dernière opération avant de recommencer. » (la formule que l'issue propose ; la rédaction de la fiche initiale, « Une opération enregistrée n'est jamais renvoyée », se lisait « une opération déjà enregistrée » et a été retirée ; de/it/en au § 8) — plus une règle au manuel (`conseils-d-utilisation-au-quotidien.tex`, Q1) ; l'issue se ferme ; à défaut, #1414 sort du lot et reste ouverte. Le Project Lead tranche sur la rédaction comme sur le principe.
- **Q3 — #1223, motif d'échec de la finalisation en français.** Le repli que l'issue propose (« à défaut, une demi-phrase au manuel ») **est déjà écrit** : `docs/manual/fr/chapitres/utilisateur/onboarding.tex:172` (« Il peut être en français, quelle que soit la langue. »). Le motif reste construit en dur (`crates/kesh-api/src/routes/onboarding.rs:1340-1346`, `finalize_refusal_message` ; `:1351-1354`, `finalize_refusal_phrase`). Traduire demande une clé par réglage et par cause dans quatre locales, hors lot. **Recommandation : fermer #1223 sur ce texte** (fermeture par l'orchestrateur, preuve : la ligne citée) ; aucune ligne de code dans la story.
- **Q4 — Règle de splitting.** Modules dont le code de production change : `kesh-api`, `kesh-i18n`, les factures client (`routes/(app)/invoices`, `features/invoices`), plus `supplier-invoices` (un repli, si Q1), `shared` (un repli, si Q2) et `audit-log` (#1965) : **six au plus** si tout tient (`features/dunning` ne change que d'un commentaire ; décompte confirmé par la passe 1). Trois de ces modules ne changent que d'une chaîne. Deux voies : (a) **dérogation** (section ci-dessous) ; (b) **sans dérogation** : si Q2 est refusée, #1414 — seule issue du module `shared` — sort, et la story retombe à **cinq** modules, sous le seuil. **Recommandation : la voie (b) si Q2 est refusée, sinon la dérogation**, plutôt qu'une scission qui créerait une story pour une chaîne.
- **Q5 — #1003, refus d'un futur compte débiteurs ou créanciers à l'étape bancaire de l'assistant.** Le cas n'est pas atteint à l'écran : la liste exclut ces comptes (`frontend/src/routes/onboarding/+page.svelte:276-281`, `onboarding.tex:152`), et depuis la v0.29.0 toute clé API reçoit `403` sur `POST /onboarding/*` (`docs/api-external.md:88`). Il ne reste qu'une session d'Administrateur hors de l'écran, ou un rôle posé entre l'affichage et l'envoi. Le refus protège les données ; seul son texte renvoie à un écran vide, et personne ne le voit à l'écran. Le remède de la fiche initiale (variante neuve d'`AppError`, `errors.rs:192`, quatre `match self` à `:2367`, `:3472`, `:3495`, `:4389`, huit entrées de catalogue, un bras de réponse, dans un fichier que les Epics 70 et 80 modifient) code un cas rare sans effet sur les comptes ni sur les données (CLAUDE.md, § *Les cas rares s'écrivent, ils ne se codent pas*). **Recommandation (variante la plus simple) : aucune ligne de code ; #1003 se ferme comme angle mort écrit** (preuve : la liste de l'écran et le `403` des clés ; une phrase à l'angle mort de la fiche, le manuel disant déjà l'exclusion à `onboarding.tex:152`). À défaut, si le message doit changer : passer le contexte à `claim_configuration_response` (`errors.rs:10190`) par un paramètre depuis un `map_err` local de `refuse_future_claim_account`, sans variante neuve si le code le permet — à établir à l'étape 0, avec le nombre de bras touchés ; les deux clés de § 1 s'ajoutent alors.

## Dérogation règle de splitting (sous Q4)

Si Q1, Q2 et #1965 tiennent, la story touche six modules ; `supplier-invoices` et `shared` n'y changent qu'un repli identique au catalogue, sans logique. Scinder créerait des stories d'une chaîne, qui partageraient les mêmes catalogues et le même compteur `sitesTotal`. Signal déclaré au Project Lead (Q4, voie (a)) ; le motif tient à l'esprit de la règle (stories d'une chaîne sur les mêmes fichiers communs), non à sa lettre (cycles de dépendances, fusions intestables) : c'est pourquoi Q4 propose aussi la voie (b), sans dérogation. La validation de la fiche le réexamine.

## Ce qui se lit au code (`12fb3148e`)

### § 1 — #1003 : refus `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` à l'étape bancaire de l'assistant (ferme ; en attente de Q5)

**Constat.** `POST /api/v1/onboarding/bank-account` appelle `refuse_future_claim_account` (`crates/kesh-api/src/routes/onboarding.rs:708-710`, définition `:768-793`), qui rend par `?` le `DbError::BankAccountLedgerIsClaimAccount` de `bank_accounts::refuse_if_ledger_is_claim_account` (`crates/kesh-db/src/repositories/bank_accounts.rs:2153-2168`). Ce `DbError` est rendu par `claim_configuration_response` (`crates/kesh-api/src/errors.rs:8841-8847` → `:10189-10257`) avec les clés `error-bank-account-ledger-is-receivable`/`-payable` (`messages.ftl:41-42`, quatre locales) : « … est le compte débiteurs **désigné dans Administration → Facturation** ». À l'étape 6, ces réglages n'existent pas encore (le doc-comment `onboarding.rs:739-747` le dit lui-même) : le message renvoie à un écran vide. La liste de l'écran exclut déjà ces comptes (`frontend/src/routes/onboarding/+page.svelte:276-281`, `onboarding.tex:152`), et depuis la v0.29.0 toute clé API reçoit `403` sur `POST /onboarding/*` (`docs/api-external.md:88`) : le refus n'est atteint que par une session d'Administrateur hors de l'écran, ou si le rôle est posé entre l'affichage et l'envoi.

**Remède recommandé (Q5, variante simple) : aucune ligne de code.** #1003 se ferme comme angle mort écrit (§ *Angles morts assumés*), preuve : les deux lignes ci-dessus. La suite de ce § ne vaut que si le Project Lead veut que le message change.

**Remède de repli (seulement si Q5 le demande).** Même code, même statut 400, **mêmes `details`** (`accountId`, `accountNumber`, `claim`) ; message propre à l'assistant.
- `onboarding.rs` : dans `refuse_future_claim_account`, `map_err` local du seul `DbError::BankAccountLedgerIsClaimAccount { account_id, account_number, claim }` ; toute autre erreur passe inchangée.
- `errors.rs` : `claim_configuration_response` (`:10190`) reçoit le contexte par un paramètre, **sans variante neuve d'`AppError`** si le code le permet ; l'étape 0 l'établit et compte les bras touchés (une variante neuve toucherait `:192` et les quatre `match self`, `:2367`, `:3472`, `:3495`, `:4389`) ; une seule forme de `details` (**DRY**). Deux clés neuves :

| Locale | `error-onboarding-bank-account-ledger-is-receivable` (`-payable` : « créanciers » / « Kreditorenkonto » / « creditori » / « payables ») |
|---|---|
| fr-CH | `Le compte { $account } sera le compte débiteurs de la facturation, désigné à la fin de la configuration : un compte bancaire doit être lié à son propre compte de banque. Choisissez un autre compte.` |
| de-CH | `Das Konto { $account } wird das Debitorenkonto der Fakturierung, das am Ende der Einrichtung festgelegt wird: Ein Bankkonto muss mit seinem eigenen Bankkonto in der Buchhaltung verknüpft werden. Wählen Sie ein anderes Konto.` |
| it-CH | `Il conto { $account } sarà il conto debitori della fatturazione, designato alla fine della configurazione: un conto bancario deve essere collegato al proprio conto di banca. Scegliete un altro conto.` |
| en-CH | `Account { $account } will be the receivables account for invoicing, designated when the setup finishes: a bank account must be linked to its own bank ledger account. Choose another account.` |

Replis Rust = texte fr-CH à l'identique, et les deux clés s'inscrivent à la table fermée de `les_replis_rust_suivent_le_catalogue` (`crates/kesh-api/tests/textes_coherents.rs:849`, garde G9), faute de quoi AC11 n'est pas gardé pour elles (les clés sœurs `error-bank-account-ledger-is-*` n'y sont pas) ; fichier de test admis par l'arbitrage, modifié aussi par les Epics 70 et 80 : le second arrivé résout.

**AC1 (seulement si Q5 demande le remède de repli ; sinon : #1003 fermée sans code, aucun AC).** Les comptes de rôle `Receivable` et `Payable` refusés à l'étape 6 rendent `400 BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT`, des `details` identiques à ceux de `POST /bank-accounts`, un message qui nomme le compte, ne contient plus « Administration » et propose d'en choisir un autre, aux quatre locales. `POST /bank-accounts` garde son message actuel.

**Preuve.** `crates/kesh-api/tests/onboarding_bank_account_e2e.rs:649-677` (`bank_step_refuses_the_claim_role_accounts`) : ajouter `assert!(!message.contains("Administration"))` et `assert!(message.contains("Choisissez un autre compte"))`, et l'égalité de `resp["error"]["details"]` avec `{accountId, accountNumber, claim}` — **rouges sans le correctif** (le message actuel contient « Administration → Facturation »). Le doc-comment du test (« avec le code et le rendu de `POST /bank-accounts` ») se réécrit (« le code et les `details` »). Le test de `bank_accounts_e2e.rs:1693-1760` reste vert, inchangé (non-régression du message général). Test unitaire de `errors.rs` (patron `:11903-11913`) sur le contexte de l'assistant : code, `details`, clé.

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

**Preuve.** Les deux tests qui citent l'ancienne phrase mot à mot passent au nouveau texte et **rougissent contre l'ancien catalogue** : `crates/kesh-api/tests/designated_account_type_e2e.rs:30` (`ACTION`), `crates/kesh-api/src/errors.rs:12218-12219` (`phrase_de_type`). `frontend/src/routes/(app)/invoices/[id]/invoice-validate-page.test.ts:190` (`TYPE`) n'est que le message d'un mock (`validateInvoiceMock.mockRejectedValue({ … message: TYPE })`, `:194-197`) : il ne lit pas le catalogue et ne rougit pas ; il se met à jour comme fixture, sans compter parmi les preuves. Grep du symptôme (valeur) : `grep -rn "ou rendre au compte son type\|oder dem Konto seinen ursprünglichen\|oppure restituire al conto\|or give the account back" crates frontend docs` ne rend plus rien hors historique.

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
- `LATER_FISCAL_YEAR_CLOSED` → `i18nMsg('invoice-unvalidate-error-later-fiscal-year-closed', "L’exercice « { $name } », postérieur, est clôturé et son bilan reprend cette facture : elle ne peut plus repasser en brouillon. Corrigez-la par un avoir, ou demandez à un administrateur de rouvrir les exercices postérieurs clôturés, du plus récent au plus ancien.", { name: err.details.fiscalYearName })` — le message du serveur nomme l'exercice (`errors.rs:8288`), le texte de remplacement le garde ; `fiscalYearName` est toujours dans les `details` de ce code (`later_fiscal_year_details`, `errors.rs:3587-3590`) ;
- sinon `err.message`, comme aujourd'hui (le commentaire `:696-698` se nuance : deux codes ont leur texte propre).

de-CH : « Diese Rechnung gehört zu einem abgeschlossenen Geschäftsjahr: Sie kann nicht mehr in den Entwurf zurückgesetzt werden. Korrigieren Sie sie mit einer Gutschrift. » / « Das spätere Geschäftsjahr « { $name } » ist abgeschlossen, und seine Bilanz übernimmt diese Rechnung: Sie kann nicht mehr in den Entwurf zurückgesetzt werden. Korrigieren Sie sie mit einer Gutschrift, oder bitten Sie eine Administratorin oder einen Administrator, die späteren abgeschlossenen Geschäftsjahre wieder zu öffnen, beginnend mit dem jüngsten. » ; it-CH : « Questa fattura appartiene a un esercizio chiuso: non può più tornare in bozza. Correggetela con una nota di credito. » / « L’esercizio successivo « { $name } » è chiuso e il suo bilancio riprende questa fattura: non può più tornare in bozza. Correggetela con una nota di credito, oppure chiedete a un amministratore di riaprire gli esercizi successivi chiusi, partendo dal più recente. » ; en-CH : « This invoice belongs to a closed fiscal year: it can no longer go back to draft. Correct it with a credit note. » / « The later fiscal year “{ $name }” is closed and its balance sheet carries this invoice: it can no longer go back to draft. Correct it with a credit note, or ask an administrator to reopen the later closed fiscal years, starting with the most recent. » (Terme « avoir » de chaque locale : reprendre celui des clés `credit-note-*` existantes, `grep -n "^credit-note-" crates/kesh-i18n/locales/*/messages.ftl`.)

**AC4.** Les deux refus affichent leur texte propre (encadré et toast) aux quatre locales ; un autre refus garde le message du serveur. Le manuel retire la parenthèse d'excuse de `facturation.tex:1411`.

**Preuve.** Test Vitest dans `invoice-validate-page.test.ts` (le mock `unvalidateInvoice` existe, `:59`) : rejet `{code:'FISCAL_YEAR_CLOSED', message:'MOTIF-SERVEUR'}` → l'encadré contient « avoir » et non « MOTIF-SERVEUR » ; idem `LATER_FISCAL_YEAR_CLOSED` avec `details: { fiscalYearId: 9, fiscalYearName: "Exercice 2027" }`, et l'encadré contient aussi « Exercice 2027 » ; un troisième code (`PERIOD_LOCKED` ou autre) → « MOTIF-SERVEUR ». **Rouges sans le correctif.** Grep du symptôme : `grep -rn "c'est l'avoir\|c’est l’avoir" docs/manual` vide.

### § 5 — #2201 : prix unitaire de la fiche à deux décimales (ferme)

**Constat.** `frontend/src/routes/(app)/invoices/[id]/+page.svelte:1855` : `{formatInvoiceTotal(l.unitPrice)}` (deux décimales : `invoice-helpers.ts:102-104`) ; un prix enregistré `10.0049` s'affiche `10.00`. `formatExactAmount` (`frontend/src/lib/features/invoices/invoice-helpers.ts:92-96`) rend deux décimales, ou quatre s'il y a une fraction de centime, au format suisse, et sert déjà aux autres montants de la fiche (`:1930`, `:1943`).

**Remède.** `:1855` → `{formatExactAmount(l.unitPrice)}` (import déjà présent, `:80`). Le total de ligne (`:1880`) n'est pas dans l'issue : il ne change pas. Note : l'issue évoque « au plus court » (règle de réouverture, `facturation.tex:204`) ; l'affichage de la fiche suit la règle de ses autres montants (centime, ou quatre décimales), choix du kickoff : `0.125` s'affichera `0.1250`. Cet écart avec l'« attendu » de l'issue se redit dans le commentaire de fermeture.

**Hors lot — second site du même symptôme.** `frontend/src/lib/components/invoices/ProductPicker.svelte:118` : `{formatInvoiceTotal(p.unitPrice)} CHF` ; le prix d'un article à quatre décimales s'y lit aussi à deux. Le fichier est modifié sur `origin/epic/70-factures-recurrentes` (prix datés) et n'est pas déclaré : **la 114-3 n'y touche pas**. L'orchestrateur ouvre une issue après vérification qu'elle n'est pas déjà couverte (recherche `gh issue list --state all` sur « prix unitaire quatre décimales » le 2026-12-24 : seules #2201 et #878, fermée, autre champ), ou le signale à l'Epic 70. #2201, intitulée « Fiche d'une facture », se ferme sur la seule fiche.

**AC5 (fiche d'une facture seulement).** Un prix `10.0049` s'affiche `10.0049`, `1500.0000` s'affiche `1’500.00`.

**Preuve.** `invoice-display-page.test.ts` (fixture `:171`, `unitPrice: "10.00"`) : un cas `unitPrice: "10.0049"` attend `10.0049` dans la ligne — **rouge sans le correctif** (`10.00`). Contrôle E2E : aucune spec n'attend un prix à quatre décimales tronqué (`grep -rn "unitPrice" frontend/tests/e2e` : fixtures `10.00`, inchangées à l'affichage).

### § 6 — #2203 : compte des frais archivé « #id » au règlement (conditionnelle)

**Condition du kickoff** : prémisse à rejouer ; une liste de libellés à part, sinon sortie. **Rejouée aujourd'hui** : le dialogue reçoit `accounts={settleAccounts}` (`invoices/[id]/+page.svelte:2411`), chargés par `fetchAccounts(false)` (`:999-1004`), sans les archivés ; `feeAccountLabel(accounts, feeIncomeAccountId)` (`frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte:421` ; `features/dunning/fee-income-account.ts:37-42`) rend `#<id>` pour un compte absent. Passer `fetchAccounts(true)` à `accounts` changerait `receivableIds` (`SettleInvoiceDialog.svelte:146`, `accountIdsWithRole` **sans filtre `active`**, `account-options.ts:102-104`) et donc les comptes bancaires proposés (`:156`) : **non**. La page tient déjà une liste complète, archivés inclus : `accounts = await fetchAccounts(true)` (`+page.svelte:562-571`). **Condition tenue.**

**Remède.** Prop facultative `labelAccounts?: AccountResponse[]` du dialogue (défaut : `accounts`), lue seulement par `feeAccountLabel` (`:421`) ; la page passe `labelAccounts={accounts}`. Le commentaire `fee-income-account.ts:30-36` (« angle mort assumé … suivi par #2203 ») se réécrit (sous Q1). Aucun filtre, aucune liste proposable ne change.

**AC6.** Un compte des frais archivé s'affiche « numéro nom (archivé) » dans l'avis de la part des frais ; les comptes bancaires proposés sont les mêmes qu'avant.

**Preuve (deux tests, un par moitié du correctif).**
- **Test de page** (le défaut de l'issue est sur la page, `+page.svelte:2400-2416`, aujourd'hui `accounts={settleAccounts}` seul) : `invoice-reminder-fees-page.test.ts` (existant ; `fetchAccounts` simulé à `:91`, `feeIncomeAccountId: 77` à `:197`) : `fetchAccounts(true)` rend le compte des frais `active: false`, `fetchAccounts(false)` ne le rend pas (implémentation du mock selon l'argument) ; dialogue de règlement ouvert → `settle-fee-part` contient le numéro et « (archivé) », non `#` — **rouge sans le câblage** `labelAccounts={accounts}`.
- **Test du dialogue** (`SettleInvoiceDialog.test.ts`, existant) : `accounts` sans le compte des frais, `labelAccounts` avec ce compte `active: false` → « (archivé) » et le numéro ; sans `labelAccounts`, le libellé se lit dans `accounts` (défaut de la prop) — **rouge sans la prop**.

Étape 0 : rejouer la prémisse (`:146` toujours sans filtre `active`, `:2411` toujours `settleAccounts`) ; si elle a changé, l'issue sort.

### § 7 — #1104 : bornes du montant du PDF au format suisse (conditionnelle)

**Condition du kickoff** : aucun test ni manuel ne cite l'ancienne forme. **Vérifiée aujourd'hui** : `grep -rnF "999 999 999.99" crates frontend docs website -I` rend **5 sites** (recomptés par `| wc -l`) : les quatre catalogues (`fr-CH/messages.ftl:1248`, `de-CH:1172`, `it-CH:1172`, `en-CH:1172`) et le repli `crates/kesh-api/src/routes/invoice_pdf_service.rs:1116`. La valeur sans décimales (`"999 999 999"`) rend un sixième site, `crates/kesh-vat/tests/checks.rs:266` : un commentaire de test qui parle d'un **autre nombre** (`999 999 999 999 999 fr.`), dans le domaine de la TVA (epics du contributeur) — **hors lot, non touché** ; `textes_coherents.rs:1372` ne contrôle que le nombre de variables (`("invoice-pdf-error-amount-invalid", 1, &[])`). **Condition tenue.**

**Remède.** « 999 999 999.99 » → « 999’999’999.99 » (apostrophe typographique U+2019, celle des autres bornes des catalogues, par exemple `messages.ftl:2325`) aux quatre catalogues et au repli (sous Q1).

**AC7.** Plus aucun « 999 999 999.99 » dans le dépôt (hors historique ; `crates/kesh-vat/tests/checks.rs:266`, autre nombre, reste tel quel).

**Preuve.** Assertion dans le test de table de `invoice_pdf_service.rs` (`:2240-2244`, entrée `C::MontantInvalide`) : le message rendu en fr-CH contient `999’999’999.99` — **rouge sans le correctif**. Étape 0 : rejouer le grep de la condition.

### § 8 — #1414 : bandeau « réessai automatique en cours » (conditionnelle, sous Q2)

**Constat.** `frontend/src/lib/shared/components/DegradedBanner.svelte:14-17` (clé `db-unavailable-banner`, `messages.ftl:91` des quatre locales). Comportement réel : § Q2. Le manuel en parle une fois (`facturation.tex:120`, « Un bandeau d'échec ou de réessai automatique peut s'afficher à côté de l'avis~: l'avis fait foi. »).

**Remède (en attente de Q2 ; rédaction soumise avec elle).** fr-CH « Base de données temporairement indisponible. Vérifiez l'état de votre dernière opération avant de recommencer. » ; de-CH « Datenbank vorübergehend nicht verfügbar. Prüfen Sie den Stand Ihres letzten Vorgangs, bevor Sie es erneut versuchen. » ; it-CH « Database temporaneamente non disponibile. Verificate lo stato della vostra ultima operazione prima di riprovare. » ; en-CH « Database temporarily unavailable. Check the status of your last operation before trying again. » Repli `DegradedBanner.svelte:16` identique. Manuel `facturation.tex:120` : « Un bandeau « base indisponible » peut s'afficher à côté de l'avis~: l'avis fait foi. » ; et la règle, **une fois**, au chapitre `conseils-d-utilisation-au-quotidien.tex`, près de `:121` (R7, « Un message d'erreur n'est pas une preuve ») : aucun chapitre ne décrit aujourd'hui le bandeau (`grep -rnE "réessa|indisponible" docs/manual/fr/chapitres` : seul `facturation.tex:120` en parle) — « Quand la base ne répond pas, un bandeau le dit. Kesh réessaie seul une lecture ; il ne renvoie jamais une écriture : vérifiez l'état de votre dernière opération avant de la recommencer. » Fichier hors déclaration (Q1), touché aussi par la 114-6, bloc distinct.

**AC8.** Le bandeau ne promet plus de réessai, aux quatre locales ; le manuel dit la règle une fois.

**Preuve.** Test Vitest du bandeau (créer `DegradedBanner.test.ts`, qui n'existe pas) : `apiHealth.setDegraded()` → le texte ne contient pas « réessai » ; ce test lit le **repli** (`i18nMsg` simulé ou catalogue absent), non le catalogue : il rougit contre l'ancien repli, et c'est la garde repli = catalogue fr-CH (gardes `frontend/src/lib/shared/i18n-*.test.ts`, fichier exact à nommer à l'étape 0) qui lie le catalogue au repli. `frontend/tests/e2e/db-resilience.spec.ts:61` (« Base de données temporairement indisponible ») reste vrai avec le nouveau texte. Le commentaire de `frontend/tests/e2e/supplier-invoice-unknown-outcome.spec.ts:162` (« bandeau « réessai automatique » ») se met à jour. Grep : `grep -rn "réessai automatique\|Wiederholungsversuch läuft\|retrying automatically\|nuovo tentativo automatico" crates frontend docs` vide.

### § 9 — #1965 : export du journal d'audit sur une période inversée (conditionnelle)

**Condition du kickoff** : le contrôle côté écran avant l'envoi, sans changer le refus du serveur. **Tenable** : `loadList` contrôle déjà `dateFrom > dateTo` à l'écran (`frontend/src/routes/(app)/audit-log/+page.svelte:89-100`, clé `audit-log-error-date-range`) ; `exportCsv` (`:195-213`) envoie sans contrôle, et le serveur refuse avec `audit-log-query-error-date-range-inverted` (« dateFrom doit être inférieur ou égal à dateTo », `crates/kesh-api/src/routes/audit_log.rs:164`, `fr-CH/messages.ftl:4330`), des noms d'API que l'écran ne montre pas. Le commentaire `:89-90` (« message non traduit ») est périmé : la clé existe aux quatre locales.

**Remède.** Extraire le contrôle en une fonction locale (par exemple `plageInversee(): string | null`) appelée par `loadList` **et** `exportCsv` ; à l'export, le texte va dans `exportError` (encadré existant `:329-333`), aucun appel au serveur. `audit_log.rs` ne change pas. Corriger le commentaire.

**AC9.** Une période inversée n'appelle pas `exportAuditLogCsv` et affiche « La date de début doit précéder ou égaler la date de fin. » ; le refus du serveur reste identique.

**Preuve.** `audit-log-page.test.ts` (mock `exportMock`, `:42-46`) : dates inversées, clic sur `audit-log-export` → `exportMock` non appelé et `audit-log-export-error` contient le texte — **rouge sans le correctif**. Étape 0 : vérifier `audit_log.rs:164` intact.

**Manuel — hors lot, réserve sur la fermeture.** La règle est déjà au § des filtres : `tracabilite-journal-d-audit.tex:91` (R011, « Kesh refuse une date de début qui suit la date de fin~: «~La date de début doit précéder ou égaler la date de fin.~» ») ; rien à ajouter. Mais `:152` (R022, tableau de l'export) cite le message du serveur, « dateFrom doit être inférieur ou égal à dateTo », que l'écran n'affichera plus : après le correctif, R022 est faux (PDF compris : une occurrence de « dateFrom doit » dans `user-manual.pdf` aplati). Ce chapitre est tenu par la story 113-3 de la même release (blocs `@@ -210` et `@@ -234` sur `story/113-3-mot-de-passe-et-vol-de-jeton` ; `:152` est un bloc distinct) : **la 114-3 n'y touche pas**. Réécriture attendue de `:152`, sans répéter la règle : « une période inversée, refusée par le message de la liste (R011) » ou renvoi à `\S\ref{sec:tracabilite-consulter}`. Une promesse fausse ne part pas en release : **#1965 ne se ferme qu'avec cette réécriture dans la même release** ; l'orchestrateur en désigne le porteur (la 113-3, ou la 114-3 après la fusion de la 113-3) ; à défaut, le correctif de #1965 sort du lot et l'issue reste ouverte.

### § 10 — #1223 : motif d'échec de la finalisation (conditionnelle, sous Q3)

Constat et recommandation : Q3. Aucune tâche de code ; si Guy accepte, l'orchestrateur ferme l'issue avec la preuve `onboarding.tex:172`.

## Critères d'acceptation (récapitulatif)

AC1 à AC9 ci-dessus, plus :
- **AC10 (manuel)** : chaque règle visible touchée est au manuel FR, **une fois** (§ *Tâche manuel*) ; aucun document pour l'utilisateur ne nomme un epic (`grep -rn "Epic[ ~]*[0-9]" docs/manual/fr` sur les lignes touchées) ; `textes_coherents` vert.
- **AC11 (i18n)** : toute clé neuve ou modifiée l'est aux quatre locales (`fr-CH`, `de-CH`, `it-CH`, `en-CH`) avec un repli identique au fr-CH ; `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts:1893`, valeur 5736 au `12fb3148e`) recompté depuis la garde.
- **AC12** : aucun code d'erreur, statut ou `details` ne change (aucune ligne de `docs/api-external.md` dans les commits de la 114-3 ; la 114-1, qui tient ce fichier, y écrit de son côté).

## Tâche manuel (`docs/manual/fr/`, `.tex` seulement ; PDF régénérés à la release)

1. `factures-fournisseurs-et-paiements.tex:170-180` : conseil du compte de mauvais type (#1065) et mentions de version du corps retirées.
2. `factures-fournisseurs-et-paiements.tex:476-480` : phrase du lot confirmé (#875 R3-1, R3-2).
3. `facturation.tex:1411` : parenthèse « le message dit « contre-passation » » retirée (#1845) ; `:1410` inchangée.
4. `facturation.tex:120` et règle du bandeau à `conseils-d-utilisation-au-quotidien.tex`, près de `:121` (#1414, en attente de Q2 ; fichier sous Q1).
5. #1965 : **rien dans ce lot**. La règle est déjà à `tracabilite-journal-d-audit.tex:91` (R011) ; la ligne `:152` (R022), qui deviendrait fausse, est à réécrire dans un chapitre tenu par la 113-3, hors lot (§ 9 : porteur désigné par l'orchestrateur, condition de fermeture de l'issue).
6. #1003 : rien à ajouter (`onboarding.tex:152` dit déjà que la liste exclut ces comptes) ; #2201 : la règle d'affichage **est à écrire** (`grep -n "fraction de centime" docs/manual/fr/chapitres/utilisateur/facturation.tex` ne rend que `:1037`, le montant du règlement) : « La fiche affiche chaque montant, prix unitaire compris, au centime, ou aux quatre décimales s'il porte une fraction de centime. », une fois, au § de la fiche d'une facture ; #2203, #1104 : rien.
7. Passe de validation : `pdftotext <pdf> - | tr '\n' ' ' | tr -s ' '` avant de greper ; les traductions DE/IT/EN des manuels n'existent pas encore (`docs/manual/de/` ne porte qu'un README) : seul le FR change.

**Grep du symptôme, par correction (valeur, pas formulation)** : « Administration → Facturation » dans les sorties de l'onboarding ; « type d’origine » ; « peut-être déjà été payée » et jumeaux ; « contre-passation » côté facture ; `formatInvoiceTotal(…unitPrice)` (fiche d'une facture seulement : le site de `ProductPicker.svelte:118` est hors lot, § 5) ; `#${id}` de `feeAccountLabel` ; « 999 999 999.99 » (le commentaire de `kesh-vat/tests/checks.rs:266`, autre nombre, est hors lot) ; « réessai automatique » et jumeaux ; « dateFrom doit » (le site de `tracabilite-journal-d-audit.tex:152` est hors lot, § 9 ; le refus du serveur, `audit_log.rs:164` et ses quatre catalogues, reste). Sur tout le dépôt : code, tests, catalogues des quatre locales, replis Svelte et Rust, doc-comments, fiches, manuels, guide de l'API.

## Fichiers touchés

Déclarés par l'epic : `crates/kesh-api/src/routes/onboarding.rs`, `crates/kesh-api/src/errors.rs`, `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte` (c), `frontend/src/lib/shared/components/DegradedBanner.svelte` (c), `frontend/src/routes/(app)/audit-log/+page.svelte` (c), `docs/manual/fr/chapitres/utilisateur/{facturation,factures-fournisseurs-et-paiements}.tex`. **Hors déclaration, sous Q1** : les cinq fichiers de la liste de Q1 (3 de production, 1 de manuel, 1 artefact).

**Tests, specs et gardes hors déclaration (admis par l'arbitrage de l'orchestrateur, inventaire complet)** : `crates/kesh-api/tests/onboarding_bank_account_e2e.rs` (si Q5 demande le remède de repli) ; `crates/kesh-api/tests/designated_account_type_e2e.rs` ; `crates/kesh-api/tests/textes_coherents.rs` (table G9, si Q5 demande le remède de repli) ; les modules de tests de `errors.rs` et d'`invoice_pdf_service.rs` (dans des fichiers déjà listés) ; `frontend/src/routes/(app)/invoices/[id]/invoice-validate-page.test.ts` ; `invoice-display-page.test.ts` ; `invoice-reminder-fees-page.test.ts` ; `frontend/src/lib/features/invoices/SettleInvoiceDialog.test.ts` ; `frontend/src/routes/(app)/audit-log/audit-log-page.test.ts` ; `frontend/src/routes/(app)/supplier-invoices/[id]/supplier-invoice-draft-page.test.ts` ; `frontend/src/lib/shared/components/DegradedBanner.test.ts` (neuf, si Q2) ; `frontend/tests/e2e/supplier-invoice-unknown-outcome.spec.ts:162` (commentaire, si Q2) ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`).

**Hors lot, non touchés (sites constatés)** : `frontend/src/lib/components/invoices/ProductPicker.svelte:118` (Epic 70, § 5) ; `crates/kesh-vat/tests/checks.rs:266` (TVA, contributeur, § 7) ; `docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex:152` (113-3, § 9).

**Partagés avec les autres stories de l'epic (rédigées en parallèle)** : les quatre catalogues (114-4, 114-6, et 114-5 si #1170 tient) et `sitesTotal` d'`i18n-keys.test.ts` ; `facturation.tex` (114-5 à `:63`, si #2063 tient) et `factures-fournisseurs-et-paiements.tex` (114-5 à `:722-723`, si #2063 tient) — blocs distincts des lignes de la 114-3 ; `conseils-d-utilisation-au-quotidien.tex` (114-6 ; 114-3 près de `:121`, si Q2) et `onboarding.tex` (114-6 ; la 114-3 n'y écrit pas). La 114-3 écrit ses clés **dans son bloc** (clés voisines de celles qu'elle modifie ; les clés neuves à côté de leurs sœurs : `error-bank-account-ledger-is-*`, `invoice-unvalidate-*`) ; un conflit se résout en gardant les deux côtés ; `sitesTotal` se **recompte après chaque fusion** dans la branche d'epic, jamais additionné à la main. **Recoupements hors epic** (fichier d'epic) : `kesh-api/src/errors.rs` et `facturation.tex` avec l'Epic 70 ; `errors.rs` avec l'Epic 80 ; `textes_coherents.rs` avec les Epics 70 et 80 (non déclaré au fichier d'epic ; seulement si Q5 demande le remède de repli) : le second arrivé résout.

## Tâches (tests d'abord)

0. [ ] **Étape 0** : rejouer les conditions — #2203 (§ 6), #1104 (§ 7), #1965 (§ 9, porteur de la réécriture de R022 compris) ; relever les réponses à Q1 à Q5 ; une conditionnelle qui ne tient pas sort du lot et se dit au Change Log.
1. [ ] #1003 — **en attente de Q5**. Recommandation acceptée : aucune tâche de code, l'orchestrateur ferme l'issue avec la preuve de § 1. Remède de repli demandé : tests rouges (§ 1), puis paramètre de contexte de `claim_configuration_response` (variante neuve seulement si l'étape 0 l'impose), deux clés × quatre locales, replis, table G9.
2. [ ] #1065 : tests rouges (deux sites), fixture `TYPE` mise à jour, puis catalogues et repli.
3. [ ] #875 : test rouge (`CONSIGNE`), puis catalogues, repli (Q1), annotation de la fiche v017-4b.
4. [ ] #1845 : tests Vitest rouges, puis `confirmUnvalidate`, deux clés × quatre locales.
5. [ ] #2201 : test rouge, puis `:1855`.
6. [ ] #2203 (si étape 0) : deux tests rouges (page et dialogue), prop `labelAccounts`, câblage de la page, commentaire de `fee-income-account.ts`.
7. [ ] #1104 (si étape 0) : assertion rouge, catalogues, repli.
8. [ ] #1414 — **en attente de Q2** : test rouge, catalogues, repli, commentaire de la spec E2E, règle au manuel.
9. [ ] #1965 (si étape 0) : test rouge, contrôle partagé, commentaire ; le manuel est hors lot (§ 9).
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

- Les messages de refus disent le bon geste : (seulement si Q5 demande le remède de repli : à l'étape du compte bancaire de l'assistant, le refus d'un futur compte débiteurs ou créanciers ne renvoie plus à des réglages qui n'existent pas encore ;) le refus d'un compte désigné de mauvais type propose d'abord d'en désigner un autre ; la dévalidation d'une facture refusée par un exercice clôturé propose l'avoir, et nomme l'exercice postérieur clôturé quand c'est lui qui bloque ; la consigne d'une facture fournisseur d'un lot confirmé dit sans détour qu'une facture dont la banque a exécuté le paiement est payée.
- La fiche d'une facture affiche le prix unitaire tel qu'il est enregistré (jusqu'à quatre décimales) ; le dialogue de règlement nomme un compte des frais archivé au lieu de son numéro interne.
- Le journal d'audit refuse à l'écran l'export d'une période inversée, avec le même message que la liste ; les bornes du montant d'une QR-facture s'écrivent au format suisse. (Sous réserve des conditions de la fiche : le bandeau « base indisponible » ne promet plus de réessai.)
- Sans migration ; aucun code d'erreur ni champ de l'API ne change.

## Angles morts assumés

- #1003 (si Q5 retient la variante simple) : le refus d'un futur compte débiteurs ou créanciers à l'étape bancaire de l'assistant renvoie à *Administration → Facturation*, encore vide à ce moment ; il n'est atteint que par une session d'Administrateur hors de l'écran (la liste exclut ces comptes) ou après un rôle posé entre l'affichage et l'envoi ; les clés API reçoivent `403`. Le refus protège ; son texte reste. Aucune capture.
- #2201 : l'affichage suit la règle « centime, ou quatre décimales », non « au plus court » : `0.125` s'affiche `0.1250`. Sans effet sur les comptes. Le sélecteur d'article (`ProductPicker.svelte:118`) garde deux décimales : hors lot (§ 5).
- #1845 : un refus d'un autre motif (période verrouillée, rapprochement) garde le message du serveur.

## Hors périmètre

La traduction du motif de finalisation (#1223, Q3) ; le total de ligne de la fiche ; le message de `POST /bank-accounts` ; le refus serveur de l'export (`audit_log.rs:164`) ; les trois sites hors lot du § *Fichiers touchés* (`ProductPicker.svelte:118`, `kesh-vat/tests/checks.rs:266`, `tracabilite-journal-d-audit.tex:152`).

## Change Log

- 2026-12-24 : fiche rédigée (Opus 5.5, `bmad-create-story` sans interaction) ; aucune passe de validation encore. Décompte : 10 issues listées (5 fermes, 5 conditionnelles) ; 0 sortie entière (R3-3 de #875 réglé, E2-7 sans objet) ; 4 questions au Project Lead.
- 2026-12-24 — **Validation, passe 1 (Fable 5.2)**, rapport `kesh-gate-logs/e114/validation-114-3-p1.md` ; remédiation en un lot (Opus 5.5), fiche seule. Décompte : **0 CRITICAL, 0 HIGH, 6 MEDIUM, 9 LOW = 15** ; **15 retenus, 0 écarté** (chaque prémisse relue au worktree : `grep -nF "dateFrom doit"` → `tracabilite-journal-d-audit.tex:152` et R011 à `:91` ; `grep -rnF "999 999 999"` → 6 sites, `"999 999 999.99"` → 5 ; `ProductPicker.svelte:118` et son changement sur `origin/epic/70-factures-recurrentes` ; `+page.svelte:2411` `accounts={settleAccounts}` seul ; `onboarding/+page.svelte:276-281`, `api-external.md:88`, quatre `match self` d'`errors.rs` ; fixture `TYPE` `invoice-validate-page.test.ts:190-197` ; `errors.rs:8288` et `:3587-3590` ; `facturation.tex:1037` seul « fraction de centime » ; table fermée `textes_coherents.rs:849` ; recoupements 114-5 et 114-6 lus dans leurs fiches). Ce qui a changé :
  - **M1** (#1965, R022) : remède adapté à l'arbitrage de l'orchestrateur — le chapitre du journal d'audit est tenu par la 113-3 : aucune phrase ajoutée (R011 la porte déjà), `:152` déclarée hors lot, et #1965 ne se ferme qu'avec sa réécriture dans la même release (porteur désigné par l'orchestrateur ; à défaut, le correctif sort) ; tâche manuel 5 réécrite.
  - **M2** (#1104) : valeur resserrée à « 999 999 999.99 » (5 sites) dans la condition, AC7 et le grep du symptôme ; `kesh-vat/tests/checks.rs:266`, autre nombre, hors lot.
  - **M3** (#2201) : `ProductPicker.svelte:118` (Epic 70) écrit hors lot, issue à ouvrir par l'orchestrateur après vérification ; AC5 et le grep bornés à la fiche d'une facture.
  - **M4** (#2203) : test de page ajouté (`invoice-reminder-fees-page.test.ts`), rouge sans le câblage ; le test du dialogue garde le défaut de la prop.
  - **M5** (#1003) : constat corrigé (clés API en `403` depuis la v0.29.0) ; **Q5 ouverte**, recommandation = variante simple (aucun code, angle mort écrit) ; remède de repli sans variante neuve d'`AppError` si le code le permet ; tâche 1, AC1, notes de version et angle mort marqués « en attente de Q5 ».
  - **M6** (Q1) : une seule liste recomptée, 5 fichiers à trancher (3 de production, 1 de manuel, 1 artefact) ; tests et specs inventoriés à part, admis par l'arbitrage ; `tracabilite-journal-d-audit.tex` retiré (hors lot).
  - **L1** recoupements 114-5 (`facturation.tex:63`, `factures-fournisseurs-et-paiements.tex:722-723`) et 114-6 (`conseils-d-utilisation-au-quotidien.tex`, `onboarding.tex`) nommés ; **L2** fixture `TYPE` sortie des preuves ; **L3** l'exercice postérieur nommé (`{ $name }`, quatre locales, test) ; **L4** libellé de #1414 aligné sur l'issue, rédaction soumise avec Q2, chapitre nommé (`conseils-d-utilisation-au-quotidien.tex`, entré dans Q1) ; **L5** règle d'affichage du prix « à écrire » (le code tranche), écart avec l'issue à redire à la fermeture ; **L6** preuve du bandeau réécrite (repli, garde repli = catalogue ; `db-resilience.spec.ts:61` reste vrai) ; **L7** clés neuves de #1003 inscrites à G9 si Q5 demande le remède ; **L8** Q4 complétée de la voie sans dérogation (cinq modules sans #1414) ; **L9** milestones signalés à l'orchestrateur (aucune écriture GitHub).
  - Décomptes touchés, recomptés : objectif 4 fermes sans décision + #1003 selon Q5 + 3 conditionnelles au plus + 2 selon Q2/Q3 ; questions au Project Lead : **5** (Q1 à Q5) ; sites hors lot : 3. Une passe de plus est due.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
