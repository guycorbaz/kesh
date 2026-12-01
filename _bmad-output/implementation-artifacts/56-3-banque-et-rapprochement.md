# Story 56-3 : banque et rapprochement — annulation d'un rapprochement et lettrage (surlignage), comptes bancaires et règles (sans)

Status: done

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, décisions D1, D3, D5, D6 et D7. Sites de
l'inventaire :
- avec surlignage : **R7** et **L2** ;
- sans surlignage : **B1**, **R9** et, depuis le 2026-11-28, **R1** (groupe E des décisions du mainteneur).

**Décisions du mainteneur du 2026-11-28** (fichier d'epic, § *Décisions du mainteneur du 2026-11-28*), versées ici le
même jour : **R1** (la contrepartie d'une proposition par règle) devient un lien sur l'exercice de la transaction
(AC-10) ; la **garde** devient un **dialogue de confirmation** (AC-9 récrite, D12 récrite) ; le compte des postes
ouverts (**L1**, groupe A) va à la **56-5**, qui pose l'icône de D14.

Issue : #À-VENIR (a). Release : celle de l'epic. **Frontend seulement.** Cette story suit la 56-2, dont elle reprend le
rendu du défilement au *Retour*.

## Story

En tant que comptable,
je veux que les comptes suivants ouvrent le grand livre de ce compte :
- le compte de l'écart d'un rapprochement à annuler ;
- le compte d'un groupe de lettrage ;
- le compte comptable lié d'un compte bancaire ;
- la contrepartie d'une règle d'affectation ;
- la contrepartie d'une proposition de rapprochement par règle,

afin de contrôler une transaction ou un solde là où je le vois, puis de revenir par *Retour*.

## Modules touchés (règle de splitting préventif)

*(Depuis D12, 2026-11-26 au soir : **six**, avec `kesh-i18n` — les textes de la garde, AC-9 ;
`lib/shared` compte déjà, par `split-around-placeholder.ts`. Déclaré au mainteneur, fichier d'epic, Q14, retirée le
2026-11-28 : la garde approuvée.)* **Six modules**, comptés selon la règle du fichier d'epic (D10) :
- `reconciliation` : `CancelReconciliationDialog.svelte`, `rules/RulesList.svelte`, `ReconciliationProposals.svelte`
  (R1, 2026-11-28) ;
- `open-items` : `LetteringGroupPanel.svelte` ;
- `bank-accounts` : `routes/(app)/bank-accounts/+page.svelte` ;
- `lib/shared` : `utils/split-around-placeholder.ts`, neuf (D7), que la 56-4 reprend, et, depuis D12,
  `navigation/unsaved-changes.svelte.ts` et `navigation/UnsavedChangesDialog.svelte`, neufs ; le dialogue est monté
  dans `routes/(app)/+layout.svelte` par un import et une balise, comptés avec `lib/shared` (D10) ;
- `kesh-i18n` : les trois textes du dialogue (AC-9) ;
- `docs/manual/fr/user-manual.tex`.

S'y ajoute `frontend/tests/e2e`.

**Aucune clé i18n neuve pour les liens** : le message de R7 est coupé sur un marqueur (D7). **Trois clés neuves pour la
garde** (AC-9, D12 récrite le 2026-11-28) : `common-unsaved-changes-title`, `common-unsaved-changes-stay` et
`common-unsaved-changes-leave`, dans l'espace `common`. *(La clé `common-unsaved-changes-blocked` de la première forme
de D12 n'est pas créée.)*

**Aucune page hôte ne charge les exercices** : `AccountLink` résout `at` (56-1). Le défilement vient de la 56-2, et les
postes ouverts tiennent leur état dans l'URL. **Une page pose un `snapshot`** : `/bank-accounts`, pour ses deux bascules
« clos » et « archivés » (AC-3).

## Ce qui se lit au code

Relevé à `origin/main` `fbfa64a27`.

- **R7 — le dialogue d'annulation.**
  - `lib/features/reconciliation/CancelReconciliationDialog.svelte:106-128` compose `groupGapText` à partir de
    `view.differenceAccount` (`{ id, number, name }`, `reconciliation.types.ts:324`), par la clé
    `reconciliation-cancel-confirm-group-gap`. Il est rendu à `:234-235`.
  - Le compte précède la virgule dans les quatre locales (`fr-CH:1839`, `de-CH`, `en-CH` et `it-CH:1756`).
  - La vue porte `matchedEntryId` (`:293`) et `bookingDate` (`:292`), mais **ni la date de valeur ni la date de
    l'écriture**.
  - Or l'écriture d'un règlement est datée de la **date de valeur** : `payment_date(tx) =
    tx.value_date.unwrap_or(tx.booking_date)` (`crates/kesh-db/src/repositories/reconciliation.rs:296-298`) et
    `entry_date: value_date` (`grouped_settlements.rs:1173`).
  - Le dialogue est monté sur `bank-import/[id]/+page.svelte:217`, où le bouton est réservé à Comptable et Admin
    (`:37-39`), et sur `invoices/[id]/+page.svelte:1537` (import à `:53`). Il n'a aucune saisie.
  - Le Vitest existant `CancelReconciliationDialog.test.ts:267-269` lit le `textContent` exact (« … passé au compte 6940
    Frais bancaires, … »).
- **L2 — le panneau d'un groupe.**
  - `lib/features/open-items/LetteringGroupPanel.svelte:68-72` montre `{g.accountNumber} {g.accountName}`.
  - `g.accountId` est connu. Chaque ligne `g.lines[]` porte `id`, `entryId` et `date` (`:95-98`).
  - Ses tests sont dans `panels.test.ts:85-86`.
  - L'URL des postes ouverts tient son état (`open-items/+page.svelte:11`).
- **B1 — le tableau des comptes bancaires.**
  - `routes/(app)/bank-accounts/+page.svelte:354-361` : `accountLabel(ba.journalAccountId)` rend « Non configuré » si le
    compte est nul, et `#id` s'il n'est pas dans la liste. Le rendu est à `:1435`, dans une cellule atténuée
    `{dimClass(ba)}` (`:1434`) pour un compte clos ou archivé.
  - La liste des comptes est chargée sans les archivés (`fetchAccounts()`) et vidée en cas d'échec (`:308-310`).
  - Ses tests sont dans `bank-accounts-page*.test.ts`.
- **R9 — la liste des règles.**
  - `rules/RulesList.svelte:27-31` : `accountLabel(r.counterpartyAccountId)`, rendu à `:181`, avec un repli en `#id`.
  - La page charge les comptes **sans les archivés** (`rules/+page.svelte:30`). Une règle dont la contrepartie est
    archivée affiche donc `#id`.

## Critères d'acceptation

1. **AC-1 — Annulation d'un rapprochement (R7).**
   - **La période.** À l'ouverture du dialogue, s'il y a un écart, le dialogue lit l'écriture
     (`GET /api/v1/journal-entries/{matchedEntryId}`, tous rôles) et prend son `fiscalYearId`.
   - **Le lien.** Le message `reconciliation-cancel-confirm-group-gap` est rendu avec un marqueur à la place de
     `{ $account }`, puis coupé par `splitAroundPlaceholder` (D7). Le compte est rendu par un `AccountLink` entre les deux
     morceaux, avec :
     - `label` = « numéro nom », comme aujourd'hui ;
     - `accountId = view.differenceAccount.id` ;
     - `entryId = view.matchedEntryId` ;
     - `at = { fiscalYearId }`.
   - **Le texte reste identique** dans les quatre locales.
   - Tant que l'écriture n'est pas lue, ou si sa lecture échoue, le compte est du texte. Un `matchedEntryId` nul avec un
     écart donne du texte, sans lecture.
   - Le clic ferme le dialogue (la page est quittée). *Retour* rend la page d'origine, dialogue fermé (D6).
   - *Constat* :
     - Vitest :
       - le `href` exact ;
       - **après** `waitFor` du lien, un `textContent` égal à celui d'aujourd'hui. La sentinelle `:267-269`, lue avant la
         lecture, reste un filet ;
       - le texte sans lien avant la lecture, et en échec.
     - Les Vitest simulent `listFiscalYears` (simulation partielle de `fiscal-years.api`) et `getJournalEntry`
       (`journal-entries.api.ts:38`). Ils posent `authState.currentUser` (`authState.login`), sans quoi il n'y a pas de
       cache et le lien reste du texte (56-1, AC-7), et appellent `resetLinkPeriodCache()` avant chaque test. Il en va de même pour `RulesList`, `panels` et la page
       des comptes bancaires.
     - `splitAroundPlaceholder(text: string, marker: string): { before: string; after: string } | null` (contrat) :
       - le marqueur est `MARKER = '\uE000'` (zone privée), exporté, passé à `i18nMsg` comme valeur de `{ $account }` ;
       - la fonction rend `null` si le marqueur est absent (traduction qui aurait perdu `{ $account }`) ou présent plus
         d'une fois ;
       - sur `null`, R7 rend `text.replaceAll(MARKER, label)` : un seul site d'appel de la clé, ce qui laisse `sitesTotal`
         et la garde « site ↔ repli » inchangés.
       - Les marques d'isolation de Fluent (FSI, PDI) sont consommées par `i18nMsg` (`i18n.svelte.ts:27`) : `before` et
         `after` n'en contiennent aucune.
     - Vitest de `splitAroundPlaceholder` : marqueur au début, au milieu, à la fin (valeurs attendues `before` et
       `after`), absent (`null`), double (`null`).
     - Un Vitest lit les quatre `messages.ftl` et vérifie que `reconciliation-cancel-confirm-group-gap` porte un et un seul
       `{ $account }` dans chaque locale.
     - **Une écriture datée de l'exercice suivant la date de comptabilisation** (Vitest du dialogue) : `bookingDate` le
       30.12, et l'écriture simulée (`getJournalEntry`) dans l'exercice suivant. Le `href` porte les bornes de l'exercice
       de l'écriture. Mutation : prendre `bookingDate`, et le test rougit.
2. **AC-2 — Groupe de lettrage (L2).**
   - Le libellé du groupe devient un `AccountLink`, avec `accountId = g.accountId`. Par `children` (56-1), le numéro garde
     son `font-mono` (`LetteringGroupPanel.svelte:70`).
   - L'écriture visée est **la plus récente du groupe** : date maximale, puis `entryId` maximal à date égale. C'est le
     défaut de Q10.
   - On prend `entryId` de cette écriture, et `at = { fiscalYearId }` de sa ligne (`LetteringDetailLine.fiscalYearId`,
     `open-items.types.ts:126`) : le grand livre de l'exercice de l'écriture.
   - Le manuel dit que le lien montre « la dernière écriture du groupe ».
   - Si le mainteneur retient « toutes les écritures » (Q10), la story s'arrête avant T3, et la 56-1 est reprise
     (`entryId` en liste).
   - *Constat* : Vitest (`panels.test.ts`) : `href`, départage à date égale, et groupe à deux exercices (exercice de la plus
     récente).
3. **AC-3 — Comptes bancaires (B1).**
   - Le libellé de la colonne « Compte comptable lié » devient un `AccountLink`, avec `label` égal au libellé
     d'aujourd'hui, `accountId = ba.journalAccountId` et `at = { today: true }`.
   - « Non configuré » reste du texte. **`#id` est lié** (D3) : c'est le cas du compte archivé, et `label` vaut `#id`.
   - **Les bascules reviennent.**
     - La page tient `includeArchived` et `includeClosed` dans un `$state` (`bank-accounts/+page.svelte:94`, `:96`), lus
       par `listBankAccounts(includeArchived, includeClosed)` (`:291`).
     - Elle pose un `snapshot` : `capture` rend les deux valeurs ; `restore` les remet, puis recharge la liste.
     - **Une réponse périmée est ignorée**, par un numéro de séquence dans `reload()` (`:290-291`). Au *Retour* et au
       rechargement, le montage lance `reload()` (`onMount`, `:324-327`), puis `restore` le relance : deux lectures
       concurrentes. Le numéro couvre aussi la clôture et la réouverture. Le commentaire B-3 (`:935-940`, « la dernière
       réponse arrivée gagne ») est récrit.
     - Comme pour le plan comptable (56-4), un rechargement de la page les garde aussi.
   - La cellule porte déjà `{dimClass(ba)}` (`opacity-50`, `:662-663`). Le lien n'en reçoit pas une seconde fois : sa
     classe est celle par défaut.
   - **Le contraste d'une ligne close** est contrôlé par `axe` sur une ligne close des données de l'E2E. S'il échoue,
     c'est un défaut de l'atténuation existante (le texte d'aujourd'hui l'est aussi). Une issue est ouverte, et la ligne
     est exclue du contrôle, avec la raison au Change Log.
   - *Constat* : Vitest dans `bank-accounts-page*.test.ts` (fichier nommé au T0), sur quatre cas :
     - le `href` ;
     - un compte archivé en `#id` ;
     - « Non configuré » ;
     - `restore({ includeClosed: true })`, qui recharge avec les comptes clos ;
     - la réponse du montage, résolue **après** celle du `restore`, est ignorée (mutation : numéro de séquence retiré).
4. **AC-4 — Règles d'affectation (R9).**
   - La contrepartie de chaque règle devient un `AccountLink`, avec `label` égal au libellé d'aujourd'hui et
     `at = { today: true }`.
   - `#id` est lié (une contrepartie archivée).
   - *Constat* : Vitest de `RulesList`, avec le cas d'une contrepartie archivée.
5. **AC-5 — *Retour*.** `axe` est sans violation sur `/bank-accounts` (bascule des clos mise), `/reconciliation/rules`,
   `/open-items` (groupe ouvert) et `/bank-import/[id]` (dialogue ouvert). Le défilement vient de la 56-2, et l'état des postes ouverts vient de l'URL.
   - *Constat* : E2E `account-links.spec.ts`, bloc `56-3`, fenêtre basse (56-2, AC-7), pages défilées à la main.
   - **Comptes bancaires**
     - Données : six comptes bancaires créés par l'API, sur le modèle de `bank-accounts-closed.spec.ts:62-123`, avec six
       IBAN valides et six comptes de liquidités du plan. L'un est clos par `POST …/close`. Rien n'est à nettoyer :
       chaque spec repart d'une base neuve (`seedTestState`).
     - Parcours : on met la bascule des clos, on défile, puis on clique sur le compte lié de la ligne close.
     - *Retour* ramène à `/bank-accounts` : la bascule est toujours mise, la ligne close à l'écran, et `window.scrollY`
       est rendu à ±2 px. Puis `page.reload()` garde la bascule.
   - **Règles d'affectation**
     - Données : douze règles par l'API.
     - Parcours : clic sur la contrepartie de la dernière, puis *Retour* → `/reconciliation/rules`, et `window.scrollY`
       rendu.
   - **Postes ouverts**
     - Données : un compte lettrable et deux écritures lettrées par l'API, sur le modèle d'`open-items.spec.ts`.
     - Parcours : groupe ouvert, clic sur le compte du groupe → grand livre, ligne surlignée → *Retour* → même URL de
       `/open-items` (compte, `asOf`, `group`), et `window.scrollY` rendu. La page normalise son URL par un `goto` du même
       chemin (`open-items/+page.svelte:11`), le cas que traite le module de *Retour*.
   - **Annulation d'un rapprochement**
     - Données : un règlement groupé avec écart, par l'API, sur le modèle de `reconciliation-group.spec.ts:198-282`
       (`differenceAccountId`).
     - Parcours : sur `/bank-import/[id]`, dialogue ouvert → clic → ligne surlignée → *Retour* → `/bank-import/<id>`,
       dialogue fermé, et `window.scrollY` rendu.
     - Le dialogue pose `overflow: hidden` et `pointer-events: none` sur le `body` (bits-ui,
       `body-scroll-lock.svelte.js:109`), sans changer `scrollY`. On le constate au T0. Si l'écart dépasse 2 px, c'est une
       limite, tracée en issue.
     - Les données viennent d'une **extraction** des fonctions locales de `reconciliation-group.spec.ts` (`openGroup`
       `:118`, `add` `:130`, `clientScene` `:141`, et `clientInvoice`, `expenseAccount` dont elles dépendent) vers `helpers/api-fixtures.ts` (DRY). Les comptes désignés posés pour le test sont restaurés
       en `afterEach`, comme à `:190-198`.
6. **AC-6 — Rien dans les modales de saisie** (D6).
   - `grep -rln "AccountLink" frontend/src/lib/features/reconciliation --include='*Modal.svelte'` est vide. C'est
     récursif, et `rules/RuleFormModal.svelte` est compris. La sortie va au Change Log.
   - Un Vitest rend chacune des cinq modales et vérifie qu'elle n'a aucun `a[href^="/reports"]` :
     `ManualMatchModal`, `TransactionSplitModal`, `GroupSettlementModal`, `LinkSettlementModal`, `RuleFormModal`.
7. **AC-7 — Wise.** Si l'Epic 39 est dans `main` à la reprise, B1 et R9 s'y appliquent, puisque ce sont les mêmes
   fichiers. Le second arrivé garde les deux intentions. Les pages de revue des prestataires (V2 à V4) restent **hors de
   la story** (Q3).
8. **AC-8 — Manuel.** Une phrase chacun :
   - § *Comptes bancaires* (`user-manual.tex:2938`), qui dit aussi que *Retour* garde les bascules « clos » et
     « archivés » ;
   - § *Règles d'affectation* (`:3867`) ; et, pour R1, la phrase sur la proposition par règle (§ relevé au T0) ;
   - § *Annuler un rapprochement* (`:3899`), où le règlement groupé « nomme l'écart et son compte » : son compte ouvre le
     grand livre de l'exercice de l'écriture, et *Retour* ramène à la page ;
   - § *Voir et défaire un groupe* (`:4103`, « La vue du groupe dit son compte »), avec « la dernière écriture du groupe ».

   - la garde : une phrase au § *Comptes bancaires* sur le dialogue « Vous avez des modifications non enregistrées » et ses
     deux boutons, et la fermeture de l'onglet qui fait paraître l'avertissement du navigateur.

   Les lignes sont celles d'`origin/main` et se relèvent au T0. Le PDF aplati est contrôlé. `.tex` seul.

9. **AC-9 — Une saisie en cours demande confirmation avant de partir** (D12, *récrite le 2026-11-28 par la décision du
   mainteneur* ; la première forme refusait le départ par un avis).
   - **Le module** `lib/shared/navigation/unsaved-changes.svelte.ts` (neuf) : `guardUnsavedChanges({ isDirty })`,
     appelée pendant l'initialisation d'une page ou d'un composant, pose un `beforeNavigate`. Quand `isDirty()` est vrai,
     que la navigation n'est pas celle que rejoue *Quitter sans enregistrer*, et que `authState.isAuthenticated` est vrai :
     - type `leave` (fermeture de l'onglet, rechargement) : `cancel()`, qui fait paraître l'avertissement standard du
       navigateur (`beforeunload`), sans dialogue de Kesh ;
     - tout autre type — `link`, `goto` (menu, onglets), `form`, `popstate` (*Retour* et *Suivant*) — : `cancel()`, puis
       le dialogue s'ouvre, la navigation retenue gardée (`to.url`, `type`, `delta`).
     - Sans saisie modifiée, ou session effacée (déconnexion forcée : `expireSession`, fermeture pour inactivité,
       session révoquée, qui appellent `authState.clearSession()` avant `window.location.replace`), rien n'est retenu.
       `api-client.ts`, `session-idle.svelte.ts` et `auth.svelte.ts` ne sont pas touchés.
     - Plusieurs gardes peuvent être posées à la fois (une page et un composant) : la navigation est retenue dès que
       l'une est sale, et le dialogue ne s'ouvre qu'une fois. Une garde se retire au démontage de son hôte.
   - **Le dialogue** `lib/shared/navigation/UnsavedChangesDialog.svelte` (neuf), monté **une fois** dans
     `routes/(app)/+layout.svelte`, sur le `Dialog` de `lib/components/ui` (ou l'`AlertDialog` s'il existe, relevé au T0) :
     - titre « **Vous avez des modifications non enregistrées** » (`common-unsaved-changes-title`), `role="alertdialog"`,
       `data-testid="unsaved-changes-dialog"` ;
     - « **Rester sur la page** » (`common-unsaved-changes-stay`, `data-testid="unsaved-changes-stay"`), **par défaut** :
       focus à l'ouverture ; Échap, le clic hors du dialogue et sa fermeture valent ce choix ; le focus revient à
       l'élément qui l'avait (le lien cliqué) ;
     - « **Quitter sans enregistrer** » (`common-unsaved-changes-leave`, `data-testid="unsaved-changes-leave"`) : la
       navigation retenue est rejouée une fois sans garde — `goto(to.url)` pour `link`, `goto` et `form`,
       `history.go(delta)` pour `popstate` ;
     - les quatre locales : de-CH « Sie haben ungespeicherte Änderungen », « Auf der Seite bleiben », « Ohne Speichern
       verlassen » ; it-CH « Ci sono modifiche non salvate », « Rimanere sulla pagina », « Uscire senza salvare » ; en-CH
       « You have unsaved changes », « Stay on this page », « Leave without saving ».
   - **« Modifié » veut dire différent de ce qui a été chargé.** Remettre la valeur d'origine lève la garde ; un
     enregistrement réussi la fait tomber.
   - **Appliqué à `/bank-accounts`** : à l'ouverture d'un formulaire en ligne (`mode.kind` vaut `create`, `edit-full`,
     `edit-journal` ou `opening-balance`, `bank-accounts/+page.svelte:96-104`), la page relève les valeurs de ses champs ;
     `isDirty` est vrai quand une valeur courante diffère de ce relevé. *Annuler* et l'enregistrement réussi (le
     formulaire se ferme) le remettent à faux. Les liens B1 des autres lignes restent cliquables, et c'est eux que la
     garde retient.
   - **Le *Retour* de la 56-2** : une navigation annulée n'a pas d'`afterNavigate` ; l'automate du module de *Retour*
     revient au repos à la navigation suivante, la navigation rejouée comprise (56-2, AC-5, note du 2026-11-28).
   - *Constat* :
     - Vitest du module : `cancel` appelé pour `link`, `goto`, `form`, `popstate` et `leave` si sale, jamais si propre ;
       jamais si `authState.isAuthenticated` est faux (mutation : test d'authentification retiré → rouge) ; le dialogue
       demandé pour tout type sauf `leave` ; *Quitter* rejoue `goto(to.url)`, ou `history.go(delta)` pour un `popstate`
       (mutation : `goto` pour un `popstate` → rouge), et la navigation rejouée n'est pas retenue ; *Rester* ne rejoue
       rien ; deux gardes sales, un seul dialogue ; garde retirée au démontage ; valeur d'origine remise → propre.
     - Vitest du dialogue : focus initial sur *Rester* ; Échap vaut *Rester* ; textes des clés.
     - Vitest de la page `/bank-accounts` : formulaire ouvert sans changement, le lien B1 part ; un champ changé, il ne
       part pas et le dialogue est demandé ; le champ remis à sa valeur, il part ; après un enregistrement réussi, il part.
     - E2E, bloc `56-3` : champ de création changé, clic sur un lien B1 → URL inchangée, dialogue visible, focus sur
       *Rester* ; *Rester* → la saisie est toujours là ; nouveau clic puis *Quitter sans enregistrer* → le grand livre ;
       *Retour* → `/bank-accounts`. Un second parcours : champ changé, *Retour* du navigateur → dialogue → *Quitter* → la
       page précédente. `axe` sans violation, dialogue ouvert.

10. **AC-10 — Proposition par règle (R1)** (groupe E des décisions du mainteneur du 2026-11-28).
   - Dans `ReconciliationProposals.svelte` (`:797-800` à la base de la branche, relevé au T0), le nom de la contrepartie
     d'une proposition par règle devient un `AccountLink`, avec :
     - `label` = le texte d'aujourd'hui, `counterpartyAccountName ?? #id` ;
     - `accountId = p.candidates[0].counterpartyAccountId` (nul : du texte) ;
     - `at = { date: p.transaction.valueDate ?? p.transaction.bookingDate }` : l'**exercice de la transaction**, à la date
       que prendra l'écriture (`accept_one_rule` date l'écriture `value_date.unwrap_or(booking_date)`,
       `crates/kesh-api/src/routes/reconciliation.rs:4489` ; même règle que R7, D3) ; la proposition n'est pas
       encore comptabilisée, rien n'est surligné ;
     - `testId = candidate-rule-counterparty-link-{p.transaction.id}` (nom relevé au T0).
   - « {règle} → » reste du texte ; le `data-testid="candidate-top-1"` et ses attributs restent sur leur `<span>`, dont le
     `textContent` est inchangé.
   - Le lien n'est pas dans un bouton ni dans un champ (relevé au T0) ; s'il l'était, l'icône de D14 le remplacerait, à
     côté.
   - *Constat* : Vitest du composant (fichier relevé au T0) : `href` sur l'exercice de la date de valeur — une transaction
     comptabilisée le 30.12 et valorisée le 2.1 donne l'exercice suivant (mutation : `bookingDate` seule → rouge) —, puis
     de `bookingDate` sans date de valeur ; `#id` lié,
     contrepartie nulle en texte, `textContent` de `candidate-top-1` inchangé. E2E : une proposition par règle, clic sur
     la contrepartie → grand livre du compte → *Retour* → `/reconciliation…` (URL d'origine), `window.scrollY` rendu.

## Tests à écrire, et la preuve du rouge

- **Vitest** : `CancelReconciliationDialog.test.ts`, `split-around-placeholder.test.ts`, `panels.test.ts`,
  `bank-accounts-page*.test.ts`, `RulesList.test.ts`, le test des modales, et depuis le 2026-11-28
  `unsaved-changes.svelte.test.ts`, `UnsavedChangesDialog.test.ts` et le Vitest de `ReconciliationProposals`.
- Rouges sans le correctif, **sauf** des filets déclarés tels, sans preuve du rouge : la sentinelle de texte `:267-269`,
  le test des modales, le test des quatre locales, « texte sans lien avant lecture ou en échec », et « Non configuré ». Journal :
  `kesh-gate-logs/s56-3/vitest-rouge-avant.log`.
- **E2E** : voir l'AC-5.

## Recette visuelle

Captures en thème clair, dans `kesh-gate-logs/s56-3/` :
- le dialogue d'annulation ;
- un groupe de lettrage ;
- les comptes bancaires, y compris une ligne atténuée ;
- les règles ;
- le grand livre d'arrivée depuis le lettrage ;
- la proposition par règle, contrepartie liée (R1) ;
- le dialogue « Vous avez des modifications non enregistrées » sur `/bank-accounts`.

## Tâches

- [ ] **T0** — Relever les lignes sur la branche. Vérifier que Q10 a été tranchée, et appliquer le défaut sinon. Nommer
      les fichiers de test réels.
- [ ] **T1** — Écrire les tests rouges.
- [ ] **T2** — `splitAroundPlaceholder` et R7, avec la lecture de l'écriture.
- [ ] **T3** — L2.
- [ ] **T4** — B1 et R9.
- [ ] **T4bis** — La garde (AC-9, D12 récrite) : module, dialogue, trois clés, `/bank-accounts`.
- [ ] **T4ter** — R1 (AC-10).
- [ ] **T5** — Manuel, E2E et captures.
- [ ] **T6** — Gates.

## Gates

- **Frontend** : les quatre commandes.
- **E2E** : `account-links.spec.ts`, `open-items.spec.ts`, `reconciliation-group.spec.ts`, `bank-accounts-crud.spec.ts`,
  `bank-accounts-closed.spec.ts`, `bank-account-journal-link.spec.ts`, `reconciliation-rules.spec.ts` et, pour R1, la
  spec des propositions par règle (relevée au T0).
- **À la clôture** : `nextest -p kesh-i18n` et `binary(textes_coherents)`, le manuel changeant.

## Note de version

*Banque et rapprochement* :
- le compte de l'écart d'un rapprochement à annuler ouvre le grand livre de l'exercice de l'écriture, la ligne surlignée ;
- le compte d'un groupe de lettrage fait de même, sur sa dernière écriture ;
- le compte comptable d'un compte bancaire, et la contrepartie d'une règle, ouvrent le grand livre de l'exercice en
  cours ; *Retour* garde les bascules « clos » et « archivés » des comptes bancaires ;
- la contrepartie d'une proposition de rapprochement par règle ouvre le grand livre de l'exercice de la transaction ;
- un formulaire de compte bancaire modifié demande confirmation avant de quitter la page (« Rester sur la page » ou
  « Quitter sans enregistrer »).

*Retour* ramène à la page. (refs #À-VENIR)

## Dev Notes

### Choix et écarts

- **C-56-3-1 — Rien dans les modales de saisie** (D6).
- **C-56-3-2 — L'écriture lue pour sa date.** L'écriture d'un règlement est datée de la date de valeur. C'est la seule
  source juste sans changer l'API.
- **C-56-3-3 — Pas de lien depuis l'import bancaire.** Il n'affiche aucun compte du plan, et son lien « Voir l'écriture »
  existe déjà.

### References

- `epic-56-liens-de-compte.md`, D3, D5, D6, D7 et Q10.
- Inventaire : R7, L2, B1 et R9.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (développement, 2026-11-28).

### Completion Notes List

**T0 — relevé à la base de la branche** (`epic/56-liens-de-compte-v2`, après la 56-2 à `c41cc4989`) :
- R7 : `CancelReconciliationDialog.svelte:106-127` (`groupGapText`), rendu `:234-236` — conformes ; `reconciliation.types.ts:291-293`
  (`bookingDate`, `matchedEntryId`, sans date de valeur) ; quatre locales, `{ $account }` une fois chacune (vérifié par le test).
- L2 : `LetteringGroupPanel.svelte:69-72` conforme ; `LetteringDetailLine.fiscalYearId` à `open-items.types.ts:126`.
  **Q10 non tranchée par le mainteneur** : le défaut est appliqué (une écriture, la plus récente, date puis identifiant).
- B1 : `bank-accounts/+page.svelte` — `accountLabel` `:355-361`, rendu `:1470` (la fiche disait `:1435`), bascules `:92` et
  `:94` (fiche `:94`, `:96`), modes `:106-114`, `reload()` `:291-301`, `onMount` `:325-328`, commentaire B-3 `:951-958`.
- R9 : `RulesList.svelte:27-31`, rendu `:181` — conformes. R1 : `ReconciliationProposals.svelte:793-801` — conforme ; le lien
  n'est ni dans un bouton ni dans un champ (cellule `<td>`).
- **`testId` de R1** : `candidate-rule-counterparty-link-{p.bankTransactionId}` — `TransactionSummary` n'a pas d'`id`
  (`reconciliation.types.ts:10-18`), l'identifiant est celui de la proposition.
- **AlertDialog** : `lib/components/ui` n'en a pas (`button`, `dialog`, `dropdown-menu`, …) ; le dialogue prend
  l'`AlertDialog` de bits-ui 2.16.5 (`role="alertdialog"`), `interactOutsideBehavior="close"` (clic hors du dialogue =
  *Rester*), la mise en forme reprise du `Dialog` de la bibliothèque.
- Spec E2E de R1 : `reconciliation-priority.spec.ts` (seule spec qui lit `candidate-rule-badge`).
- Manuel, à la branche : § *Comptes bancaires* `:3034` (fiche `:2938`), § *Règles d'affectation* `:4046` (`:3867`),
  *Application des règles* `:4071`, § *Annuler un rapprochement* `:4078` (`:3899`), *Voir et défaire un groupe* `:4282`
  (`:4103`).
- Fichiers de test réels : `bank-accounts/bank-accounts-page-links.test.ts` (neuf, à côté de `bank-accounts-page*.test.ts`),
  `reconciliation/modals-no-ledger-link.test.ts` (neuf, le filet des modales).
- LOW de validation : **V5-1** appliqué partout (`authState.login({…}, { broadcast: false })` en `beforeEach`,
  `clearSession({ broadcast: false })` en `afterEach`, précédent lu `reconciliation.api.test.ts:35-36`) ; **V5-2** appliqué
  sans limite : `reload()` abaisse lui-même `loading` à l'application de la dernière lecture lancée.
- AC-7 (Wise) : l'Epic 39 est dans la branche (`bank-accounts/+page.svelte`, `wise` de 39-11d) : B1 et R9 s'appliquent
  aux comptes Wise par les mêmes fichiers, sans code propre.
- AC-6 : `grep -rln "AccountLink" frontend/src/lib/features/reconciliation --include='*Modal.svelte'` → **vide** (rc=1).

**Ce qui a été fait**
- `lib/shared/utils/split-around-placeholder.ts` (neuf, D7) ; R7 : la phrase de l'écart rendue avec `MARKER`, coupée, le
  compte en `AccountLink` (`entryId = matchedEntryId`, `at = { fiscalYearId }` de l'écriture lue par `getJournalEntry`) ;
  texte sans lien avant la lecture, en échec, ou sans `matchedEntryId` ; repli `replaceAll` si le marqueur manque.
- L2 : `latestLine()` (date maximale, puis `entryId` maximal), `AccountLink` à `children` (numéro en `font-mono`).
- B1 : `AccountLink` à `{ today: true }`, `#id` lié, « Non configuré » en texte ; `snapshot` des deux bascules ; `reloadSeq`
  (réponse périmée ignorée ; commentaire B-3 récrit).
- R9 et R1 (`at = { date: valueDate ?? bookingDate }`, aucun `entryId`).
- La garde (AC-9) : `lib/shared/navigation/unsaved-changes.svelte.ts` (neuf), `UnsavedChangesDialog.svelte` (neuf), monté
  au layout (un import, une balise) ; trois clés `common-unsaved-changes-{title,stay,leave}` dans les quatre locales ;
  `/bank-accounts` relève les valeurs du formulaire ouvert après les présélections (`tick()`), et compare.
- Manuel (`.tex` seul) : les cinq phrases de l'AC-8, la garde au § *Comptes bancaires*, et le paragraphe « Ce que *Retour*
  ne rend pas » (`:167`) corrigé pour les bascules (propagation du symptôme).
- E2E : bloc `56-3` d'`account-links.spec.ts` (six tests) ; extraction des fonctions du règlement groupé
  (`expenseAccount`, `clientInvoice`, `sumCents`, `openGroup`, `add`, `clientScene`, type `PlanAccount`) vers
  `helpers/api-fixtures.ts`, `clientScene` prenant l'IBAN en paramètre.

**Écarts à la fiche**
- **E1 — la garde du formulaire « Lier »** (`mode.kind = 'edit-journal'`) est posée dans `BankAccountJournalLinkForm.svelte`
  (`lib/features/bank-accounts`), qui tient seul sa saisie, et non par la page : un fichier hors de la liste des modules
  (même domaine `bank-accounts`) ; un cas Vitest la couvre.
- **E2 — le cas « Lier »** et le cas « création : Annuler lève la garde » ont été ajoutés au Vitest de la page après T1
  (hors du journal du rouge).
- **E3 — PDF aplati non contrôlé** : le manuel n'est pas compilé dans la story (`.tex` seul, consigne commune) ; la garde
  `textes_coherents` a tourné.
- **E4 — `testId` de R1** sur `p.bankTransactionId` (T0).

**Tests et preuves**
- Rouge : 11 échecs sur 158 tests, 8 fichiers sur 9 en échec (les quatre modules neufs absents) ; le filet des modales
  vert, comme déclaré — `$GATE_LOGS/s56-3/vitest-rouge-avant.log`.
- Mutations (`$GATE_LOGS/s56-3/mutations.sh`, `mutations.log`) : M1 numéro de séquence retiré, M2 test d'authentification
  retiré, M3 `goto` pour un `popstate`, M4 R1 sur `bookingDate`, M5 R7 sur `bookingDate`, M6 L2 sans départage, M7 garde de
  la page retirée, M8b focus par défaut, M9 garde non retirée au démontage, M10 `restore` sans rechargement — **toutes
  rouges**. (M8, qui ne retirait que `preventDefault`, restait verte : mutation mal formée, remplacée par M8b.)
- Filet `candidate-top-1` : `textContent` relevé sur le composant d'avant la story (`Dubois\n\t×10→ 3000 Ventes`), égal après.

**Gates** (journaux sous `$GATE_LOGS/s56-dev2/56-3/` ; le développement repris le 2026-11-30 par l'orchestrateur, l'agent
de développement s'étant arrêté le 2026-11-28 à 18:01 avant de commiter ses E2E) :
- fmt vide, clippy `--workspace --all-targets -D warnings` vert (`clippy/`) ; nextest `-p kesh-i18n` 42/42 et
  `binary(textes_coherents)` 35/35 (`nextest-*.out`), à `35670bdea`.
- Frontend complet à `187ad4c90` + E2E non commités (`front-3/`) : `check` 0 erreur (30 avertissements, 4 fichiers,
  antérieurs) ; `lint-i18n-ownership` vert ; `test:unit` 6092 passés, 1 échec — la ventilation de la garde des libellés
  en dur, déplacée par la remédiation P2 de la 56-2 (`NO_ACCOUNT_LABEL`), relevée à `1a0f8aac0` (garde et
  `i18n-keys.test.ts` : 52/52, `vitest-libelle-2.log`) ; `build` vert.
- E2E `account-links.spec.ts -g 56-3` : **6 passés**, seul (`e2e-3/`). Les deux essais précédents sont faussés par
  d'autres E2E lancés en même temps sur le même port (`e2e-1` à 17:18 contre la suite complète de la 56-2 ; `e2e-2`, dont
  la copie servie a été remplacée à 18:00:26 par le rejeu de la 56-2), constat dans
  `$GATE_LOGS/s56-dev2/enquete-connexion/constat-2026-11-28.md`.
- E2E voisins (`bank-account*`, `bank-accounts-*`, `open-items`, `reconciliation-*`, 25 specs) : **86 passés**
  (`e2e-voisins/`), dont `reconciliation-group.spec.ts` (fonctions déplacées) et `reconciliation-priority.spec.ts` (R1).
- Captures (thème clair) : `$GATE_LOGS/s56-dev2/captures/56-3-1` à `56-3-7` (dialogue d'annulation, groupe de lettrage,
  ligne close, règles, grand livre depuis le lettrage, proposition par règle, dialogue des modifications non
  enregistrées).
- Suite E2E complète : à la tête de l'epic (règle D7, dernier commit de code de l'epic).

### Issues à ouvrir

Chaque point non corrigé y est écrit : sévérité, site (`chemin:ligne`), texte de l'issue, et « Epic 56, story 56-3 ».

- **P3 (a11y) — contraste d'une ligne de compte bancaire close ou archivée** — `routes/(app)/bank-accounts/+page.svelte`,
  `dimClass` (`opacity-50` des cellules) : *axe* `color-contrast` 3.04 pour 4.5 (texte `#8f949d` sur blanc) sur toute
  cellule atténuée, lien du compte lié compris. Défaut de l'atténuation de la 28-4b, antérieur à la story ; la ligne close
  est exclue du contrôle *axe* de l'E2E. Epic 56, story 56-3.
- **P4 (a11y) — pied de la liste des postes ouverts** — `lib/features/open-items/OpenItemsScreen.svelte`,
  `data-testid="open-items-footer"` : un `<dl>` contient un `<p>` (`open-items-balance-equal`), *axe* `definition-list`
  (serious). Exclu du contrôle de l'E2E. Epic 56, story 56-3.
- **P4 — la navigation rejouée par *Quitter sans enregistrer* perd les options d'un `goto` d'origine** (`replaceState`,
  `noScroll`, `keepFocus`) — `lib/shared/navigation/unsaved-changes.svelte.ts`, `leaveWithoutSaving` ; sans effet sur
  `/bank-accounts` (seuls des liens et le menu y partent). À reprendre par l'issue h). Epic 56, story 56-3.

### File List

- `frontend/src/lib/shared/utils/split-around-placeholder.ts` (neuf), `split-around-placeholder.test.ts` (neuf)
- `frontend/src/lib/shared/navigation/unsaved-changes.svelte.ts` (neuf), `unsaved-changes.svelte.test.ts` (neuf)
- `frontend/src/lib/shared/navigation/UnsavedChangesDialog.svelte` (neuf), `UnsavedChangesDialog.test.ts` (neuf)
- `frontend/src/routes/(app)/+layout.svelte` (import et balise du dialogue)
- `frontend/src/lib/features/reconciliation/CancelReconciliationDialog.svelte`, `CancelReconciliationDialog.test.ts`
- `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`, `ReconciliationProposals.test.ts`
- `frontend/src/lib/features/reconciliation/rules/RulesList.svelte`, `RulesList.test.ts`
- `frontend/src/lib/features/reconciliation/modals-no-ledger-link.test.ts` (neuf)
- `frontend/src/lib/features/open-items/LetteringGroupPanel.svelte`, `panels.test.ts`
- `frontend/src/routes/(app)/bank-accounts/+page.svelte`, `bank-accounts-page-links.test.ts` (neuf)
- `frontend/src/lib/features/bank-accounts/BankAccountJournalLinkForm.svelte`
- `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`), `i18n-libelle-en-dur.test.ts` (`CANDIDATES_ATTENDUES`)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (trois clés)
- `docs/manual/fr/user-manual.tex`
- `frontend/tests/e2e/account-links.spec.ts`, `helpers/api-fixtures.ts`, `reconciliation-group.spec.ts`

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Sonnet) 0/0/3/7, remédiée et récrite.
  - V1-1 : la date de valeur ; l'écriture est lue pour son exercice, et un test passe la borne.
  - V1-2 : la période est résolue par `AccountLink` (56-1), sans chargement par les hôtes.
  - V1-3 : `#id` est lié partout (D3), avec un test « compte archivé ».
  - V1-4 et V1-5 : l'écriture la plus récente, avec un départage, et Q10 au mainteneur.
  - V1-6 : `grep` récursif et test des modales.
  - V1-7 : coupe sur marqueur, sans clé neuve ; sentinelle `:268-270`.
  - V1-8 : montages nommés.
  - V1-9 : classe atténuée et fichiers de test réels.
  - V1-10 : montage `:1537`, lignes du manuel à `origin/main`.
- 2026-11-26 : validation P2 (Opus) 0/0/4/8, remédiée.
  - V2-1 : contrat de `splitAroundPlaceholder` (marqueur, `null`, repli).
  - V2-2 : pas de double atténuation, ligne close aux données, contraste tranché.
  - V2-3 : `scrollY` sur les quatre parcours, règles comprises, et le blocage du `body` par le dialogue.
  - V2-4 : titre du lien inchangé, juste pour l'écriture surlignée (Q10 corrigée au fichier d'epic).
  - LOW V2-5 à V2-12 repris :
    - annexe ;
    - quatre locales ;
    - filets déclarés ;
    - `children` et `fiscalYearId` pour L2 ;
    - test de la date de valeur ;
    - manuel `:4103` ;
    - données et `#id` ;
    - specs nommées.
- 2026-11-26 : validation P3 (Sonnet) 0/0/1/10, remédiée.
  - V3-1 : `snapshot` des deux bascules de `/bank-accounts`, dont le parcours passe par une ligne close.
  - LOW repris :
    - sentinelle relue après l'apparition du lien ;
    - marques FSI et PDI consommées ;
    - repli par `replaceAll` ;
    - données des comptes bancaires, sans nettoyage ;
    - repli du dialogue retiré, au profit d'une limite tracée ;
    - simulations et remise à zéro du cache ;
    - extraction des helpers du règlement groupé ;
    - pages de l'`axe` ;
    - `matchedEntryId` nul ;
    - comptage D10.
- 2026-11-26 : validation P4 ciblée (Opus) 0/0/1/5, remédiée : numéro de séquence dans `reload()` et son test, `page.reload()` à l'E2E (V4-1) ; propagation des bascules au manuel et à la note de version (V4-2) ; simulations avec utilisateur posé (V4-3) ; fonctions extraites nommées (V4-4) ; borne de la sentinelle (V4-5) ; états de l'`axe` (V4-6).
- 2026-11-26 : validation P5 ciblée (Sonnet) 0/0/0/2 — **validation terminée**. Tendance : P1 Sonnet 0/0/3/7 → P2 Opus 0/0/4/8 → P3 Sonnet 0/0/1/10 → P4 ciblée Opus 0/0/1/5 → P5 ciblée Sonnet 0/0/0/2. Les deux LOW se reprennent au **T0**, ligne lue citée au Change Log : V5-1 (`authState.login({…}, { broadcast: false })` puis `clearSession()` après chaque test, précédent `reconciliation.api.test.ts:35-36`), V5-2 (`loading` retombe à l'application de la dernière réponse, ou limite notée).
- 2026-11-26 (soir) : **D12 versée** (décision de l'utilisateur et avis UX) — une saisie en cours refuse de partir : module
  `guardUnsavedChanges`, avis `UnsavedChangesAlert`, clé `common-unsaved-changes-blocked`, appliqués à `/bank-accounts`
  (AC-9, T4bis) ; six modules, déclaré (Q14). Sans passe de remédiation (la prochaine passe serait la sixième) : une passe
  ciblée hors décompte la relit, ses points au-dessus de LOW vont au T0.
- 2026-11-28 : **décisions du mainteneur versées** (fichier d'epic, § *Décisions du mainteneur du 2026-11-28*) : AC-9
  récrite (dialogue de confirmation, trois clés `common-unsaved-changes-{title,stay,leave}`, déconnexion forcée jamais
  retenue, comparaison à la valeur chargée) ; AC-10 neuve (R1) ; L1 renvoyé à la 56-5 ; modules : six, inchangés (Q14
  retirée). Passe ciblée de validation sur le versement (`kesh-gate-logs/s56-dev2/validation-decisions/`).
- 2026-11-28 : remédiation de la passe ciblée P1 (Opus) 0/1/3/8 : V-8 (R1 à la date de valeur, comme l'écriture à venir) ;
  V-6 renvoyé au mainteneur (fichier d'epic, Q18).
- 2026-11-30 : développement terminé par l'orchestrateur (E2E commités `005c09f64`, gates au Dev Agent Record), statut
  `review`.
- 2026-11-30 : **revue de code P1** (Opus, trois lentilles, `…-revue-prompt-p1.md`) **0/0/0/5**, LOW en un lot (prémisse
  de chacun lue au code) : R1-1, la lecture de l'écriture du dialogue d'annulation redevient directe (`getJournalEntry`
  est `async`), la simulation du test rendant une promesse au lieu de `undefined` ; R1-2, `leaveWithoutSaving` désarme
  l'exemption après le `goto` rejoué (`finally`) et n'en laisse plus fuir le rejet (rouge d'abord :
  `56-3/remed-p1/vitest-rouge-r1-2.log`, 2 échecs) ; R1-3, l'E2E de la garde vérifie le focus rendu au lien après
  *Rester* ; R1-4, `restore` ne relit pas la liste à bascules inchangées (cas Vitest neuf) ; R1-5, ce Change Log et le
  § Gates. Commits `1a89bc5a3` (tests), `28b0c1514` (code). Vitest ciblé 993 passés, aucune erreur non gérée
  (`56-3/remed-p1/vitest-vert.log`).
- 2026-11-30 : **revue de code P2 ciblée** (Sonnet) **0/0/0/2** : R2-1 (commentaire du `goto` simulé : les rappels de
  SvelteKit tournent avant que `goto` se résolve, non avant sa première attente) ; R2-2 (production : l'échec du `goto`
  rejoué est tracé par `console.error`, forme d'`error-message.ts`). Commit `36fa33eb1` ; Vitest 27/27.
- 2026-11-30 : **revue de code P3 ciblée** (Haiku) **0/0/0/2** : R3-1 (test : la trace vérifiée avec son étiquette et son
  erreur, `dd8b5207c`, Vitest 21/21) ; R3-2 (repère de passe dans un commentaire, convention du fichier) laissé. Aucun
  finding au-dessus de LOW, la remédiation de la P3 ne touche aucune ligne de production : **revue de code terminée**.
  Tendance : P1 Opus 0/0/0/5 → P2 Sonnet 0/0/0/2 → P3 Haiku 0/0/0/2. Reste, avant `done` : l'E2E du bloc 56-3 (focus de
  R1-3) au dernier commit de code.
- 2026-11-30 : gates au dernier commit de code de la story, à la tête `3d25474aa` (56-5 comprise) : front complet vert
  (`check` 0 erreur, `test:unit` 6147/6147, build ; `$GATE_LOGS/s56-dev2/tete-1/front/`) ; `account-links.spec.ts`
  entier **16 passés** (blocs 56-1 à 56-3 et 56-5, focus rendu au lien après *Rester* compris ;
  `tete-1/e2e-account-links/`). Statut `done`.
