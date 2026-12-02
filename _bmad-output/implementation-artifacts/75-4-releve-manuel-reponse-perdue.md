# Story 75-4 : Relevé saisi à la main — issue inconnue de l'enregistrement (#1366)

Status: drafted

<!-- Fiche rédigée le 2026-12-02 (Sonnet 5.5, `bmad-create-story`), worktree `/home/gcorbaz/devel/kesh-75-4`, branche `story/75-4-releve-manuel-reponse-perdue`, partie de `epic/75-corrections-jeudi`. Tout le code cité est lu à `36ecc85b5` (tête de la branche à la rédaction ; aucun fichier de code ne diffère de `main` à `0865ab9f7`, release v0.22.0). Épic : `planning-artifacts/epic-75-corrections-jeudi.md` ; coupure jeudi 2026-12-03 au soir. Clé `sprint-status.yaml` : `75-4-releve-manuel-reponse-perdue`. -->

## Story

En tant que comptable de Kesh, quand la réponse à l'enregistrement d'un relevé bancaire saisi à la main se perd, je veux que l'écran se fige, relise les relevés du compte, me dise s'il en trouve un qui couvre la même période et ne me laisse recommencer qu'après vérification, pour que mon second clic ne crée pas un second relevé.

- Issue : [#1366](https://github.com/guycorbaz/kesh/issues/1366) (**P2**). **Aucune migration, aucune règle comptable, aucun changement d'API.**
- **Motif réemployé, non réécrit** : celui de la 73-1b (garde synchrone, avis « issue inconnue », relecture, `isSettlementOutcomeUnknown`, `catch` borné) et de la 48-12b (états J6/E6). La fiche `73-1b-reponses-perdues-lot-et-piece.md` (branche `epic/73-corrections-suite`, `drafted` à la rédaction) n'a pas de code à reprendre : ce sont les briques de `main` qui sont employées (tableau ci-dessous).
- **Modules de production touchés : deux** — `features/bank-import` (`ManualStatementForm.svelte`, `manual-statement.ts`) et `kesh-i18n` (quatre locales). Réemploi **en lecture seule**, sans y toucher : `shared/utils/unknown-outcome.ts` et `features/supplier-invoices/SupplierInvoiceNotice.svelte`. Hors comptage : le manuel français, le test E2E. Bien en deçà des cinq modules.

## Vérification préalable : l'issue est-elle déjà corrigée ?

**Non, elle est encore présente** (`gh issue view 1366 --json state` : `OPEN`, aucun commentaire ; `git log --since=2026-11-19` sur `ManualStatementForm.svelte`, `manual-statement.ts` et la route `bank-import/manual` : le seul commit est `2052b86dc`, l'Epic 38 (PayPal), qui ne touche pas l'enregistrement ; aucun commit ni aucune PR ne cite #1366). Les fichiers n'importent ni `isSettlementOutcomeUnknown` ni `isUnknownOutcome` (`grep -n "OutcomeUnknown" ManualStatementForm.svelte` : vide).

**L'issue décrit un code qui a bougé** (la ligne `:182` citée est aujourd'hui `:186`) **et sa conséquence est à nuancer**, comme pour #1356 : le serveur ne crée pas de second relevé **à l'aveugle**.

## Constats relus au code (`36ecc85b5`)

Chemin d'écriture : `ManualStatementForm.svelte` `save` (`:178-204`).

- **La garde synchrone existe déjà** : `if (submitting || previewing || blockReason !== null) return;` (`:179`) puis `submitting = true;` (`:180`), avant tout `await` (`:186`). Un double clic dans le même tour n'envoie qu'une requête. `frozen = previewing || submitting` (`:115`) ferme le `fieldset` (`:337`) et les deux boutons (`:667`, `:672`). **La garde n'est pourtant fixée par aucun test** (voir Tests : elle est vérifiée, non modifiée).
- **Le défaut est dans le `catch` (`:187-198`)** : toute exception, issue inconnue comprise, devient `error = { view: describeManualError(err, …) }` (`:193`) puis `submitting = false` (`:197`). Pour un délai dépassé, une coupure ou un 5xx (`ApiError` de code `TIMEOUT` / `NETWORK_ERROR`, ou statut 502/503/504), `describeManualError` rend `{ kind: 'message', message }` (`manual-statement.ts:410`) ou `unexpected` (`:388`) : **un message d'erreur ordinaire, sans dire que le relevé a peut-être été enregistré**, et le formulaire, l'aperçu et le bouton « Enregistrer » restent intacts : le second clic rejoue la création sur le même corps.
- **Ce que le serveur fait du rejeu** : `bank_statements_manual.rs:274-286` cherche un relevé de même empreinte (`find_by_company_and_hash`) et, sans `confirmDuplicateFile`, refuse en **422 `BANK_IMPORT_DUPLICATE_FILE`** ; de même pour les lignes déjà présentes (`:308-318`, `BANK_STATEMENT_DUPLICATE_LINES`). Le rejeu ne crée donc **pas** de second relevé tant que l'utilisateur ne coche rien. **Mais l'écran ne le met pas en garde** : le refus est rendu par le texte « Un relevé identique est déjà enregistré : vérifiez de nouveau le relevé, puis confirmez pour l'enregistrer quand même » (`ManualStatementForm.svelte:303-307`, clé `bank-import-manual-error-duplicate-file`), qui **invite à confirmer** ; l'aperçu tombe (`:189-196`, `NEEDS_NEW_PREVIEW` défini `:172`), l'utilisateur vérifie de nouveau, voit la case « Enregistrer quand même ce relevé » et la coche : second relevé, avec ses transactions en double à rapprocher. Le défaut qui reste est **l'absence de relecture et d'avis**, et un texte qui pousse à confirmer un doublon que la réponse perdue a créé. L'étiquette « un second relevé est créé » est à nuancer au compte rendu de la story (atteignable seulement par confirmation).
- **Hors du `try`, déjà borné** : `onSaved?.(imported)` (`:203`) est après le `catch` : une exception du rappel n'est pas lue comme un refus (commentaire `:199-202`). **À conserver** ; un test le fige (T9).
- **Le brouillon n'a pas d'équivalent de vérification** : `previewManualStatement` (`:151`) est une lecture sans écriture, sans enjeu de réponse perdue. **Hors périmètre**.
- Autre appelant de `createManualStatement` : aucun (`grep -rn createManualStatement frontend/src` : le composant, son test et `bank-import.api.ts:126`). La page `routes/(app)/bank-import/manual/+page.svelte:35-41` ne fait que notifier et naviguer ; **elle ne change pas**.
- **Relecture possible** : `listBankImports(bankAccountId, limit)` (`bank-import.api.ts:82-91`, `GET /api/v1/bank-imports?bankAccountId=…`) rend `BankImportResponse[]` (`id`, `periodFrom`, `periodTo`, `statementId` = le numéro du relevé, `importedAt`, `transactionCount`). La page `/bank-import` n'accepte aucun filtre d'URL (`grep searchParams` : vide) ; le lien de vérification est donc `/bank-import`, tel quel.

## Le motif employé — les briques existantes

| Brique | Où | Emploi |
|---|---|---|
| `isSettlementOutcomeUnknown` (tout 5xx, coupure, délai, erreur hors `ApiError`) | `shared/utils/unknown-outcome.ts:60-63` | **Le détecteur de l'issue inconnue**, importé tel quel. Pas `isUnknownOutcome` (il laisse passer un 500 ou un 503 survenu pendant le `COMMIT`). |
| `SupplierInvoiceNotice` (texte, lien ouvert dans un nouvel onglet, boutons) | `features/supplier-invoices/SupplierInvoiceNotice.svelte` | **L'avis**, importé tel quel : générique, il ne porte aucun texte propre (il le reçoit). Pas de copie ; pas non plus de déplacement vers `shared/` (la branche `epic/73-corrections-suite` modifie ce fichier : un déplacement ferait un conflit d'intégration pour rien). Un renvoi d'un module à l'autre est déclaré ici et à la PR de release. |
| Table d'états J6/E6 (figé, avis, lien, « J'ai vérifié, … reprendre la saisie ») | `journal-entries/entry-submit-state.ts:130-146` ; `SupplierInvoiceForm.svelte:1214-1262` | **Le comportement**, reproduit en deux états booléens locaux (`outcomeUnknown`) : la table complète (J5/J7…) n'a pas de sens ici, l'écran n'a qu'un refus à distinguer. |

**Aucun mécanisme neuf**, hors **une** fonction pure de comparaison (D3).

## Décisions

- **D1 — garde synchrone, fixée et étendue.** `save` garde `if (submitting || previewing || outcomeUnknown || blockReason !== null) return;` : la garde existante, plus l'état figé ; elle se lit avant tout `await`. Elle est **fixée par un test** (T1) et par la mutation M1.
- **D2 — issue inconnue : figer, relire, dire.** Dans le `catch` de `save`, si `isSettlementOutcomeUnknown(err)` : `outcomeUnknown = true` (et `error` reste `null` : pas de double message), `submitting = false`, **et la relecture est lancée** (D3). `frozen` devient `previewing || submitting || outcomeUnknown` : le `fieldset`, « Vérifier » et « Enregistrer » sont inactifs. L'avis (`SupplierInvoiceNotice`, `data-testid="bank-import-manual-unknown-outcome"`) dit « Le relevé a peut-être été enregistré. Vérifiez dans la liste des relevés avant de recommencer. », porte le lien `/bank-import` (nouvel onglet : la saisie reste à l'écran pour la comparaison) et le bouton « J'ai vérifié, il n'existe pas — reprendre la saisie » (`bank-import-manual-resume`). **Tout autre refus** (4xx lisible, dont les 422 de doublon et le 400 de validation) **reste l'erreur ordinaire**, formulaire modifiable, comportement inchangé.
- **D3 — la relecture propose, elle ne tranche pas.** `listBankImports(form.bankAccountId, 20)` est appelée **une fois** ; la fonction pure `matchingStatements(items, form)` (dans `manual-statement.ts`, testable sans rendu) rend les relevés du compte dont `periodFrom` **et** `periodTo` égalent ceux du formulaire et, **si un numéro est saisi, dont `statementId` l'égale** (comparaison après `trim`, comme la construction du corps : `buildManualStatementBody`). Le résultat est **affiché, jamais appliqué** (règle « un appariement automatique propose, il ne crée jamais ») : « Un relevé de ce compte couvre déjà cette période : n° { $id }. Ouvrez-le avant de reprendre » avec le lien `/bank-import/{id}` ; sinon « Aucun relevé de cette période n'apparaît dans la liste. » ; relecture en échec : « La liste n'a pas pu être relue : ouvrez-la avant de reprendre. ». **Dans les trois cas le bouton de reprise reste disponible** : seul l'utilisateur tranche. Une relecture qui revient après la reprise est ignorée (jeton de génération, comparé à la reprise : M7).
- **D4 — la reprise exige une nouvelle vérification.** « J'ai vérifié, … reprendre la saisie » met `outcomeUnknown = false`, **retire l'aperçu et ses cases** (`preview = null`, `resetConfirmations()`) et garde les valeurs saisies. « Enregistrer » est de nouveau inactif (raison « Vérifiez le relevé avant de l'enregistrer ») : une nouvelle vérification montre l'avertissement **« Relevé identique »** si le relevé a bien été enregistré, avec sa case, au lieu d'un second clic à l'aveugle. C'est le gain réel de la story, le serveur détectant déjà l'empreinte.
- **D5 — rien au serveur, au texte du refus de doublon ni à la page.** `BANK_IMPORT_DUPLICATE_FILE` et son texte « confirmez pour l'enregistrer quand même » restent : c'est le bon texte pour un relevé identique **voulu** (deux relevés réellement identiques). Le défaut qui reste (l'invite à confirmer **après** une réponse perdue) est traité par l'avis et par D4, pas par un texte.
- **D6 — hors périmètre, déclaré** : #1362 (clé d'idempotence durable, migration), les autres sites du même symptôme (#1354 facture, #1357 avoir : stories 75-2 et 75-3 ; #1355, #1358 à #1365, #1367 à #1373 : issues propres). Un site du même symptôme trouvé en cours de route **s'ouvre en issue** (une par problème).

## Critères d'acceptation

1. **AC1.** Deux clics sur « Enregistrer » dans le même tour d'événements n'envoient **qu'une** requête (`createManualStatement` appelé une fois).
2. **AC2.** Après une issue inconnue (`TIMEOUT`, `NETWORK_ERROR`, 502, 503, 504, 500, ou une erreur qui n'est pas une `ApiError`) : le formulaire est figé (champs, « Vérifier », « Enregistrer » inactifs), l'avis d'issue inconnue est affiché, **aucun message d'erreur ordinaire** ne l'accompagne, et la liste du compte est relue **une** fois.
3. **AC3.** Un refus 4xx lisible (422 `BANK_IMPORT_DUPLICATE_FILE`, 400 `BANK_STATEMENT_INVALID`, 409 de compte verrouillé) reste l'erreur ordinaire : formulaire modifiable, **aucun** avis d'issue inconnue, **aucune** relecture. Le comportement de ces refus est inchangé.
4. **AC4.** La relecture ne propose que les relevés **du compte, de la même période** (et du même numéro si un numéro est saisi) ; un relevé d'une autre période ou d'un autre numéro n'est pas proposé. Elle ne coche aucune case et n'enregistre rien.
5. **AC5.** Relecture en échec : l'avis le dit ; le bouton de reprise reste disponible.
6. **AC6.** La reprise garde les valeurs saisies, retire l'aperçu et ses cases ; « Enregistrer » est inactif jusqu'à une nouvelle vérification ; la vérification envoie le même corps.
7. **AC7.** Une relecture qui revient après la reprise n'affiche rien. Une exception de `onSaved` n'est pas lue comme une issue inconnue et ne rouvre pas l'écran à un second envoi.
8. **AC8.** Les textes neufs existent dans les **quatre locales** (FR, DE, IT, EN), sans clé orpheline ni repli littéral manquant (`npm run lint-i18n-ownership`, `i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, `sitesTotal` recompté depuis la source).
9. **AC9.** Recette visuelle jointe (§ ci-dessous). **AC10.** Manuel français et notes de version à jour (§ ci-dessous).

## Tests — un test rouge, puis les mutations

Les tests s'écrivent **avant** le correctif et rougissent sur `36ecc85b5` (journal de chaque rouge dans `e754/`). Fichier : `ManualStatementForm.test.ts` (existant, étendu ; mocks existants + `listBankImports`), `manual-statement.test.ts` (pure), un parcours Playwright.

| Test | AC | État sur `36ecc85b5` |
|---|---|---|
| T1 — deux clics synchrones sur « Enregistrer » : un seul appel | AC1 | **vert dès le départ** : il **fixe** la garde existante (M1 le fait rougir) |
| T2 — `createManualStatement` rejette en `TIMEOUT` (puis, en tableau, `NETWORK_ERROR`, 502, 503, 500, une `Error` simple) : champs et boutons inactifs, avis affiché, aucun `role="alert"` d'erreur ordinaire, `listBankImports` appelé une fois avec le compte | AC2 | **rouge** : message d'erreur ordinaire, bouton actif |
| T3 — 422 `BANK_IMPORT_DUPLICATE_FILE`, 400 `BANK_STATEMENT_INVALID`, 409 : erreur ordinaire, aucun avis, `listBankImports` non appelé | AC3 | vert (fixe l'existant, M3) |
| T4 — relecture avec un relevé de même période, un d'une autre période, un de même période mais d'un autre numéro (numéro saisi) : seul le premier est proposé ; sans numéro saisi, la comparaison ignore le numéro | AC4 | **rouge** (rien n'est relu) |
| T5 — relecture rejetée : « n'a pas pu être relue » ; bouton de reprise présent | AC5 | **rouge** |
| T6 — reprise : valeurs intactes, aperçu retiré, cases décochées, « Enregistrer » inactif avec la raison « vérifier » ; « Vérifier » renvoie le même corps | AC6 | **rouge** |
| T7 — relecture lente (`deferred`), reprise, puis résolution : rien ne s'affiche | AC7 | **rouge** |
| T8 — `onSaved` qui lève : aucun avis d'issue inconnue, aucun second envoi, `createManualStatement` appelé une fois | AC7 | vert (fixe le `catch` borné, M8) |
| T9 (`manual-statement.test.ts`) — `matchingStatements` : période, numéro (`trim`, `null`), liste vide, compte non choisi | AC4 | **rouge** (la fonction n'existe pas) |
| E2E (`bank-manual-statement.spec.ts`, un parcours) — `page.route` : la requête part au serveur (`route.fetch()`), la réponse est coupée (`route.abort()`) ; l'avis, la relecture qui **trouve** le relevé réellement créé, le lien, la reprise, la vérification qui montre « Relevé identique » | AC2, AC4, AC6 | **rouge** |

**Mutations** (chacune doit être **tuée** ; journal `e754/mut/`, fichier **touché après restauration** : binaire périmé sinon) :

| # | Mutation | Test qui doit rougir |
|---|---|---|
| M1 | `save` : retire `submitting` de la garde (`:179`) | T1 |
| M2 | `frozen` ne comprend plus `outcomeUnknown` | T2 |
| M3 | `isSettlementOutcomeUnknown` → `isUnknownOutcome` | T2 (503, 500, `Error`) |
| M4 | le `catch` traite l'issue inconnue comme un refus ordinaire (D2 retiré) | T2 |
| M5 | `matchingStatements` ignore la période (ou le numéro) | T4, T9 |
| M6 | la reprise garde l'aperçu | T6 |
| M7 | la relecture tardive s'applique après la reprise (jeton retiré) | T7 |
| M8 | `onSaved` déplacé dans le `try` | T8 |
| M9 | la relecture choisit seule le relevé et le propose comme « déjà enregistré » sans lien, ou coche une case | T4 |

Recontrôle à la clôture, **par `grep` du symptôme** sur tout le dépôt, jetons compris : `createManualStatement`, `isSettlementOutcomeUnknown` (autres écrans d'écriture de `features/bank-import`, p. ex. `BankImportUpload.svelte` : l'import d'un fichier a-t-il le même défaut ? Si oui, **issue**, une par problème, sans entrer ici).

## Tâches et modules

Deux modules de production.

1. Tests rouges T2, T4 à T7, T9 et E2E ; tests de fixation T1, T3, T8 (Vitest ; `scripts/mem-guard.sh`).
2. `manual-statement.ts` : `matchingStatements` (pure, documentée `///`-style JSDoc).
3. `ManualStatementForm.svelte` : garde, état `outcomeUnknown`, relecture avec jeton, avis (`SupplierInvoiceNotice`), reprise ; en-tête du composant à mettre à jour (machine d'état).
4. i18n ×4 (`bank-import-manual-unknown-outcome`, `-link`, `-found`, `-found-link`, `-not-found`, `-reread-failed`, `-resume`) ; `i18n-keys.test.ts` (`sitesTotal` recompté, commentaire de ventilation).
5. Manuel français, notes de version, captures, `README.md` (Feuille de route : rien à changer, à vérifier).

## Recette visuelle (AC9)

Contrôles visibles touchés : l'avis d'issue inconnue de `/bank-import/manual`, son lien, son bouton de reprise, l'état figé du formulaire. Captures, thème clair, base de démonstration **jetable** `kesh_e2e_754` (jamais la base du NAS), données factices, dans `/home/gcorbaz/devel/kesh-gate-logs/e754/captures/` : (1) avis, relevé de la même période trouvé à la relecture ; (2) avis, aucun relevé trouvé ; (3) avis, relecture en échec ; (4) après « J'ai vérifié… » : formulaire rouvert, « Enregistrer » inactif et sa raison ; (5) après nouvelle vérification : l'avertissement « Relevé identique » et sa case. Les issues inconnues se provoquent par interception de requête (Playwright `route`), jamais sur une base de production ; chaque prise vérifie d'abord l'état (texte de l'avis lu).

## Le manuel (`docs/manual/fr/user-manual.tex`) — chaque règle visible

Site : `\subsection{Saisir un relevé à la main}\label{sec:releve-manuel}` (`:3665`), après la liste d'étapes (item *Enregistrer*) et avant `\paragraph{Le contrôle d'équilibre est exact.}`. Un `\paragraph{Si la réponse se perd.}` dit **chacune** des règles visibles :

1. quand Kesh n'obtient pas de réponse à l'enregistrement (connexion coupée, délai dépassé, erreur du serveur), le relevé **a peut-être été enregistré** : l'écran se fige, **sans message d'erreur ordinaire**, et le dit ;
2. Kesh relit les relevés du compte et **signale** celui qui couvre la même période (et porte le même numéro s'il en a un) : c'est une **information**, il ne choisit ni n'écarte rien à votre place ;
3. le lien ouvre la liste des relevés dans un nouvel onglet ; le bouton \emph{J'ai vérifié, il n'existe pas --- reprendre la saisie} rouvre le formulaire, **valeurs conservées** ;
4. après la reprise, \emph{Enregistrer} est de nouveau inactif : \textbf{vérifiez le relevé} ; si le relevé avait bien été enregistré, la vérification signale le \emph{Relevé identique}, avec sa case : ne la cochez que si les deux relevés sont voulus ;
5. un refus lisible (relevé identique, ligne en double, valeur refusée) ne fige rien : il se lit et se corrige comme avant.

Le paragraphe \emph{Relevé identique} de la liste existante (« à confirmer ») reste exact. **DE/IT/EN** : `README.md` seul (rien à écrire). Les PDF ne se commitent pas (`.tex` seul). **Le prompt de chaque passe de revue nomme le manuel** et exige la lecture du PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) contre le code, avec les axes exercés et non exercés déclarés. À greper : `sec:releve-manuel`, « Saisie manuelle », « réponse », sur les manuels FR et l'aide en ligne.

## Notes de version (pour l'assemblage du `CHANGELOG.md` par l'orchestrateur)

*Corrigé* — « Relevé bancaire saisi à la main : après une réponse perdue à l'enregistrement, l'écran se fige, relit les relevés du compte, signale celui qui couvre la même période et invite à vérifier avant de recommencer ; la reprise demande une nouvelle vérification, qui signale le relevé identique si le premier a bien été enregistré (#1366). » **Aucune migration, aucune rupture d'API, aucun ajout d'API.**

## Ressources réservées

- Port du backend de test : **3754** ; bases : **`kesh_754`** (gate), **`kesh_e2e_754`** (E2E) ; journaux : `/home/gcorbaz/devel/kesh-gate-logs/e754/` ; verrou `flock …/.gate.lock` pour tout gate lourd ; `scripts/mem-guard.sh` pour tout travail lourd. Le conteneur MariaDB n'est ni redémarré ni recréé par l'agent (`docs/agents-orchestration.md`, `docs/testing.md` § *Base de dev jetable*).
- Gates : **ciblé** entre les passes (Vitest `ManualStatementForm.test.ts`, `manual-statement.test.ts` ; `npm run lint-i18n-ownership`) ; **complet** avant tout push et à la clôture (`scripts/test-fast.sh` : le catalogue i18n touche un crate ; `scripts/gate-ci.sh` ; frontend `check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E complet).
- E2E : un seul parcours Playwright (issue inconnue simulée par `route`), le reste en Vitest ; `KESH_COOKIE_SECURE=false`, `LANG=fr_CH.UTF-8` (locale installée).
- Intégration : si la 73-1b (`SupplierInvoiceNotice` modifié par la 73-1c) entre dans la même release, l'orchestrateur relit le fichier partagé au diff combiné.

## Change Log

- 2026-12-02 — fiche rédigée (Sonnet 5.5), `drafted`. Constats relus à `36ecc85b5` ; issue encore présente, mais **atténuée côté serveur** (`BANK_IMPORT_DUPLICATE_FILE` refuse un rejeu non confirmé) ; défaut restant : pas de relecture, pas d'avis, un texte de refus qui invite à confirmer. Motif réemployé sans copie (`isSettlementOutcomeUnknown`, `SupplierInvoiceNotice`). Validation (`bmad-create-story validate`) à lancer : première passe **complète**, jamais ciblée, jamais Haiku.
