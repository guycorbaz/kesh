# Story 101-4 : Fiche d'une facture client — les quatre dialogues n'affichent plus l'ancien refus à la réouverture (#1990)

Status: drafted

*Fiche rédigée le 2026-12-14 (`bmad-create-story`, Opus 5.5), worktree `/home/gcorbaz/devel/kesh-101-4`, branche `story/101-4-facture-dialogues-ancien-message`, partie de `epic/101-corrections-0270`, réancrée le 2026-12-15 sur sa tête `6e1fc5ec5` (main, Epics 99 et 100). Issue **#1990** (P2, `bug`, milestone v0.27.0). Fichier d'epic : `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`. Release visée : v0.27.0 (numéro provisoire).*

## Story

En tant que comptable ou administrateur qui a essuyé un refus dans l'un des dialogues de la fiche d'une facture client,
je veux que le dialogue, rouvert après correction de la cause, s'ouvre sans l'ancien message rouge,
afin de ne pas lire un refus devenu faux.

## Contexte : ce que le code fait aujourd'hui

Fichier : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (2339 lignes, relu le 2026-12-15 à `6e1fc5ec5` : les numéros de ligne de ce fichier, cités ci-dessous, sont ceux de cette tête ; l'Epic 100 et la reprise de main n'y ont changé aucune ligne). Aucun effet sur les comptes : défaut d'affichage seulement.

1. Chaque dialogue a une variable d'erreur (`validateError` l. 196, `deleteError` l. 186, `unvalidateError` l. 193, `refreezeError` l. 1124), posée dans son `confirm…` et **effacée à l'envoi suivant** (`validateError = ''` l. 605, `deleteError = ''` l. 550, `unvalidateError = ''` l. 573, `refreezeError = ''` l. 1134).
2. Elle n'est effacée à la fermeture **que dans `onOpenChange`** (l. 1930, 1977, 2032, 2087 : `if (!o) …Error = ''`). Or le bouton *Annuler* de chacun ferme en posant la variable à `false` (`refreezeOpen = false` l. 1959, `deleteOpen = false` l. 2013, `unvalidateOpen = false` l. 2068, `validateOpen = false` l. 2117) : Bits UI n'appelle pas `onOpenChange` pour un changement de la prop `open` venu du parent. L'erreur survit donc à *Annuler*.
3. *Valider* ferme aussi, sans effacer, sur plusieurs refus : `validateOpen = false` l. 635, 654, 681 (les codes `FISCAL_YEAR_INVALID`, `CONFIGURATION_REQUIRED`, `ACCOUNT_NOT_POSTABLE`, `DESIGNATED_ACCOUNT_WRONG_TYPE`, `NUMBER_FORMAT_UNRENDERABLE`, `LATER_FISCAL_YEAR_CLOSED`, et la branche l. 654, qui porte `ILLEGAL_STATE_TRANSITION` et `OPTIMISTIC_LOCK_CONFLICT`), alors que `validateError` vient d'être posé (l. 632-646) puis relu à la réouverture.
4. Les **ouvreurs** n'effacent rien : `onclick={() => (validateOpen = true)}` l. 1254, `(deleteOpen = true)` l. 1267, `(unvalidateOpen = true)` l. 1413, `(refreezeOpen = true)` l. 1225. Chacun est l'**unique** site qui ouvre son dialogue (grep `Open *=` sur le fichier : aucun autre `= true` pour ces quatre).
5. Le dialogue *Créer un avoir* a été corrigé par la 96-11 (#1878, `L3` de sa revue) : son bouton efface `creditNoteError` en fermant (l. 2315-2318). Hors de cette story.

## Le motif « nouveau message » : ce qui existe

Recherche faite : `grep -rn "errorMessage\|FormError\|notifyError" frontend/src/lib frontend/src/routes`. **Il n'existe ni composant ni fonction commune** qui efface l'erreur d'un dialogue ; l'Epic 98 porte les couleurs, la pastille, le gabarit de page, le tableau, le formulaire (98-5) et le réglage des toasts d'erreur (98-7, `98-7-erreurs-qui-restent.md`), non l'effacement de l'erreur d'un dialogue à sa réouverture ; la 98-7 ne touche à aucun des quatre dialogues de la fiche (le fichier de la fiche est inchangé depuis la rédaction). Le motif en usage **sur la même page** est l'**effacement par l'ouvreur** :

- `writeOffError = ''` puis `writeOffOpen = true` (l. 1295-1296) ;
- `sendEmailError = ''` avant `sendEmailOpen = true` (`openSendEmail`, l. 1027-1028) ;
- `cancelError = ''` avant `cancelTarget = s` (l. 1822) ; `reminderCancelError = ''` avant `reminderCancelTarget = r` (l. 1845).

La story l'applique aux quatre ouvreurs restants : **aucune abstraction neuve** (diff minimal).

## Ensemble clos des dialogues de la page (du symptôme, non de la liste de l'issue)

Symptôme : une variable d'erreur affichée dans un dialogue, qui survit à une fermeture, qu'elle se fasse sans envoi (*Annuler*, refus qui ferme) ou pendant un envoi en vol (Échap, puis réponse tardive qui repose l'erreur dialogue fermé). Tous les dialogues de la page, **treize** (sept `Dialog.Root` aux l. 1855, 1926, 1973, 2028, 2083, 2221, 2278, et six composants : Settle, ProjectReassign, WriteOff, SendEmail, DunningPause, CancelReconciliation), un par un :

| Dialogue | Variable | Ferme sans effacer ? | Verdict |
|---|---|---|---|
| Valider | `validateError` | oui (*Annuler*, refus l. 635/654/681) | **à corriger** |
| Supprimer | `deleteError` | oui (*Annuler*) | **à corriger** |
| Dévalider | `unvalidateError` | oui (*Annuler*) | **à corriger** |
| Refiger le document (« Refaire le PDF » de l'issue) | `refreezeError` | oui (*Annuler*) | **à corriger** |
| Créer un avoir | `creditNoteError` | non sans envoi (96-11, L3 : *Annuler* efface, l. 2315-2318). **Réponse tardive : oui** (voir *Angle mort assumé*) | corrigé sans envoi ; **angle mort assumé** (réponse tardive) |
| Enregistrer un règlement (`SettleInvoiceDialog`) | `markError` | non sans envoi : *Annuler* appelle `onOpenChange(false)` (composant l. 451), qui efface ; `markError = ''` au début de l'envoi ; les fermetures sur refus (l. 892, 898) ne posent pas `markError`. **Réponse tardive : oui** (voir *Angle mort assumé*) | sain sans envoi ; **angle mort assumé** (réponse tardive) |
| Solder le reste (`WriteOffDialog`) | `writeOffError` | non : *Annuler* → `onOpenChange(false)` ; l'ouvreur efface | sain |
| Envoi par e-mail (`SendEmailDialog`) | `sendEmailError` | non : *Annuler* → `onOpenChange(false)` ; `openSendEmail` efface | sain |
| Suspendre les rappels (`DunningPauseDialog`) | `pauseError` | non : la fermeture passe par `onOpenChange` (`pauseError` effacé l. 2209) ; l. 970/982 ferment sans poser `pauseError` | sain |
| Annuler un règlement | `cancelError` | l'ouvreur efface (l. 1822) | sain |
| Annuler un rappel | `reminderCancelError` | l'ouvreur efface (l. 1845) | sain |
| Compte analytique (`ProjectReassignDialog`) | — | monté seulement ouvert (`{#if reassignOpen}`), état local détruit à la fermeture | sain |
| Annulation d'un rapprochement (`CancelReconciliationDialog`) | — | monté seulement si `reconciliationTxId !== null` | sain |

**Autres pages de facture client** (relues à la validation P1) : `invoices/new` et `invoices/[id]/edit` (`frontend/src/lib/components/invoices/InvoiceForm.svelte` : le dialogue de conflit est effacé par *Annuler*, l. 1471-1472, et `reloadFromServer` l'efface avant l'envoi, l. 953), `invoices/reminders` (ouvreurs qui effacent, l. 177 et 272), `invoices/due-dates` (l'ouvreur `openMark` efface, l. 333), `credit-notes` (aucun dialogue) : saines. **Hors périmètre, décision de Guy du 2026-12-15 (Q7 = non) : le dialogue « Supprimer » de la liste des factures** (`frontend/src/routes/(app)/invoices/+page.svelte`) a un défaut voisin, aggravé : `openDelete` (l. 302-305) n'efface pas `deleteError`, *Annuler* ferme par `deleteOpen = false` (l. 652), et un refus de `confirmDelete` laisse le dialogue ouvert avec `deleteError` posé (l. 325-329, affiché l. 646-650) ; l'ancien refus s'affiche alors dans le dialogue de suppression d'une autre facture. Il se traite par l'**issue séparée #2107** (« Liste des factures : le dialogue « Supprimer » montre encore l'ancien message d'erreur à la réouverture »), et non dans cette story : la 101-4 ne touche ni ce fichier ni son commentaire (l. 611-618). Les factures fournisseurs sont hors de ce périmètre.

**Le dev rejoue ce tableau à l'étape 0** (relire chaque ligne au code) ; une ligne « sain » démentie parmi les **quatre dialogues du périmètre** (Valider, Supprimer, Dévalider, Refiger) se corrige dans la story. Une ligne démentie **hors de ces quatre** (décision Q7 : la 101-4 s'y limite) ne rejoint pas la story : elle s'écrit à la fiche comme angle mort assumé, ou, si elle fausse les comptes ou les données, se signale au Project Lead.

### Angle mort assumé : réponse tardive sur *Enregistrer un règlement* et *Créer un avoir*

Décision de l'orchestrateur du 2026-12-15, au titre de § *Les cas rares s'écrivent, ils ne se codent pas* (cas rare, qui ne fausse ni les comptes ni les données) et de Q7 (périmètre réduit aux quatre dialogues). **Pas d'issue** : on ne la traite que si elle devient gênante à l'usage.

- **Le chemin.** Envoi en cours, Échap (qui ferme), refus reçu dialogue fermé, réouverture : l'ancien refus réapparaît.
- ***Enregistrer un règlement*.** `onOpenChange` de la page n'a pas de garde (`markOpen = o; if (!o) markError = ''`, l. 2133-2136) ; `SettleInvoiceDialog.svelte` n'interdit pas l'Échap pendant l'envoi ; le refus pose `markError = err.message` (l. 901) dialogue fermé ; l'ouvreur `onclick={() => (markOpen = true)}` (l. 1284) n'efface rien. (La page garde *E-mail* et *Suspendre* contre ce cas, l. 2192 et 2207.)
- ***Créer un avoir*.** `onOpenChange` sans garde (l. 2280-2283) ; un refus `CREDIT_NOTE_INVOICE_SETTLED` (409) pose `creditNoteError` (l. 171-172) après la fermeture ; l'ouvreur ne fait que `creditNoteOpen = true` (l. 1366-1370) ; la correction de la 96-11 (l. 2315-2318) ne vaut que pour *Annuler*.
- **Motif.** Aucun effet sur les comptes ni les données : un message périmé affiché à la réouverture, dans un cas rare (refus arrivé après un Échap pendant l'envoi). Les deux dialogues sont hors des quatre de la story (Q7). Le correctif de la story (effacement par l'ouvreur) s'y appliquerait de la même façon si le cas devenait gênant.

## Critères d'acceptation

1. **AC1 — Valider.** Après un refus (n'importe lequel, qu'il ferme le dialogue ou non), fermer (*Annuler*, Échap, croix, ou fermeture par le refus) puis rouvrir : `invoice-validate-error` est absent. *Échap* et la croix passent déjà par `onOpenChange`, qui efface : leurs tests sont des **tests de non-régression**, non des tests qui rougissent sans le correctif (aucune mutation ne leur est attribuée).
2. **AC2 — Supprimer.** Idem : `deleteError` effacé à l'ouverture (brouillon, Administrateur).
3. **AC3 — Dévalider.** Idem pour `invoice-unvalidate-error`.
4. **AC4 — Refiger le document.** Idem pour `refreezeError`.
5. **AC5 — Un refus tout juste reçu reste visible.** L'erreur d'un envoi en cours ou qui vient d'échouer, dialogue **resté ouvert**, s'affiche toujours ; seule l'**ouverture** efface. (Garde contre un remède qui effacerait par un `$effect` sur `…Error`.)
6. **AC6 — Aucun autre comportement ne change** : textes, toasts (`notifyError`), fermetures sur refus, codes de la liste de `confirmValidate` inchangés (la #1997 y touche : voir Recoupement).
7. **AC7 — Pas de nouvelle chaîne** : aucune clé i18n, aucun fichier de catalogue touché.

## Tâches

- [ ] **T0 — Étape 0** (AC : tous) : relire le tableau ci-dessus au code, sur la tête de la branche ; `git log -3 -- 'frontend/src/routes/(app)/invoices/[id]/+page.svelte'` ; vérifier à nouveau le recoupement avec la PR #1997 (`git fetch origin pull/1997/head`, `git diff $(git merge-base origin/main FETCH_HEAD) FETCH_HEAD -- 'frontend/src/routes/(app)/invoices/[id]/'`) : si elle a bougé ou est fusionnée, relire la zone de `confirmValidate`.
- [ ] **T1 — Tests unitaires rouges d'abord** (AC1-AC5), dans un **nouveau fichier** `frontend/src/routes/(app)/invoices/[id]/invoice-dialogs-reopen-page.test.ts` (patron : `invoice-validate-page.test.ts` — mocks hoistés avant l'import du composant). Pour **chacun** des quatre dialogues, un test par chemin de fermeture, **chacun nommant la mutation qu'il attrape** :
  - *Valider* : (a) refus qui ferme le dialogue (`ACCOUNT_NOT_POSTABLE`) puis réouverture ; (b) refus qui laisse ouvert (`VALIDATION_ERROR` ou équivalent non listé) puis *Annuler* puis réouverture ; AC5 : le refus qui laisse ouvert reste affiché tant qu'on n'a pas fermé.
  - *Supprimer* (rôle Admin, brouillon) : `deleteInvoice` rejette → *Annuler* → réouverture.
  - *Dévalider* (Comptable, facture validée) : `unvalidateInvoice` rejette → *Annuler* → réouverture.
  - *Refiger* (Admin, `pdfGone`) : `refreezeInvoicePdf` rejette → *Annuler* → réouverture ; le moyen d'amener `pdfGone` est celui de `invoice-pdf-page.test.ts`.
  - **Chemin qui distingue l'ouvreur de la fermeture** (*Supprimer*, *Dévalider*, *Refiger*, où aucun refus ne ferme le dialogue : `confirmDelete`, `confirmUnvalidate` l. 584-596 et `confirmRefreeze` l. 1152-1155 ne posent jamais `xOpen = false` sur un refus) : promesse différée, confirmer, **Échap pendant l'envoi**, rejet de la promesse (le refus arrive dialogue fermé), réouverture, absence du message. Patron : `invoice-write-off-page.test.ts:246` (promesse différée et Échap par `fireEvent.keyDown`) ; ici l'Échap ferme (`…Submitting` ne l'interdit pas) et c'est la réouverture qui est contrôlée. Sans lui, la mutation « effacement dans *Annuler* au lieu de l'ouvreur » reste verte pour ces trois dialogues : seul ce test l'attrape. *Valider* l'est par le chemin (a), qui ferme sur refus (l. 681).
  - Tests d'*Échap* et de la croix (AC1) : **non-régression**, déclarés tels, sans mutation.
  - Mutations visées : effacement retiré de l'ouvreur ; effacement déplacé dans *Annuler* ou à la fermeture seulement (chemin ci-dessus et chemin (a) de *Valider*) ; effacement posé dans un `$effect` (AC5).
  - **Sélecteurs** : par `data-testid` quand il existe (`invoice-validate-button`, `invoice-validate-dialog`, `invoice-validate-error`, `invoice-validate-confirm`, `invoice-unvalidate-button`, `invoice-unvalidate-dialog`, `invoice-unvalidate-error`, `invoice-unvalidate-confirm`, `invoice-download-pdf`), sinon par un `data-testid` ajouté ; un sélecteur par rôle avec un libellé traduit est fragile, et le libellé « Supprimer » est celui de l'ouvreur (l. 1267) comme du bouton de confirmation (l. 2016), donc ambigu. Existent aussi, pour *Refiger* : `invoice-pdf-refreeze-button` (ouvreur, l. 1224), `invoice-pdf-refreeze-dialog` (l. 1939, sur le `<div>` du corps, qui **n'englobe pas** le bloc d'erreur l. 1953) et `invoice-pdf-refreeze-confirm` (l. 1965), déjà utilisés par `invoice-pdf-page.test.ts` l. 212-218 : ne ni les doubler (attribut en double refusé à la compilation) ni les renommer. Manquent : l'ouvreur *Supprimer* (l. 1267) ; le `Dialog.Content` de *Supprimer* ; le bloc d'erreur de *Supprimer* (`{#if deleteError}` l. 2007) et celui de *Refiger* (`{#if refreezeError}` l. 1953) ; le bouton de confirmation de *Supprimer* (l. 2016) ; les quatre boutons *Annuler* (l. 1959, 2013, 2068, 2117). **Ajouter des `data-testid` à ces éléments est permis**, sans changer aucun comportement (le dépôt le pratique partout) ; la T2 reste « ne pas toucher au comportement ». Ce qui est interdit pour les E2E (garde KF-043) est dit en T3.
- [ ] **T2 — Correctif** (AC1-AC4) : dans les quatre ouvreurs (l. 1225, 1254, 1267, 1413), passer de `onclick={() => (xOpen = true)}` à `onclick={() => { xError = ''; xOpen = true; }}`, sur le modèle de `write-off-open` (l. 1294-1297). **Ne pas modifier le comportement** de `confirmValidate`, des `onOpenChange` ni des boutons *Annuler* (diff minimal, recoupement #1997) ; seul l'ajout de `data-testid` (voir T1) y est permis.
- [ ] **T3 — E2E, un test par dialogue** (AC1-AC4) : `frontend/tests/e2e/invoice-dialog-reopen.spec.ts` (patron : `invoice-unvalidate.spec.ts` : `seedTestState('with-company')`, `createAndValidateInvoiceViaApi`, `authedApiContext`). Le refus est **simulé par `page.route`** sur la route concernée (`POST /api/v1/invoices/:id/validate`, `DELETE /api/v1/invoices/:id`, `POST /api/v1/invoices/:id/unvalidate`, `POST /api/v1/invoices/:id/pdf/refreeze` : `invoices.api.ts:98`) avec un 4xx portant un message reconnaissable ; **sélecteurs par `data-testid` uniquement** : la garde KF-043 (`frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`, qui ne parcourt que `tests/e2e/*.spec.ts`, `RACINE_E2E`) relève tout `getByRole('button', { name: 'Annuler' })` ou sélecteur par libellé traduit dans une spec E2E ; le test ouvre, confirme, lit le refus, clique *Annuler*, **retire la route**, rouvre et vérifie que le message n'y est plus (`toHaveCount(0)`). **Exception, *Valider*** : le refus simulé (`ACCOUNT_NOT_POSTABLE`, l. 681) ferme le dialogue ; il n'y a donc ni refus à lire dans le dialogue ni *Annuler* à cliquer : le test confirme, attend la fermeture (`invoice-validate-dialog` absent) et l'appel de la route, retire la route, rouvre, et vérifie `invoice-validate-error` absent. Une route qui ne correspond pas à l'URL réelle n'intercepte rien et le vrai appel part : la route de *Refiger* se vérifie donc à l'URL exacte, et le test s'assure que la route a été appelée. Pour *Refiger* : amener la fiche à `pdfGone` par un 410 simulé sur `GET /api/v1/invoices/:id/pdf` (**URL exacte, sans glob** qui couvrirait aussi `/pdf/refreeze`), avec le corps `{"error":{"code":"INVOICE_PDF_GONE",…}}`, faute de quoi `pdfGone` ne passe pas à vrai (l. 1178), **puis cliquer** sur `invoice-download-pdf` (l. 1209) : `pdfGone` ne passe à vrai que sur ce clic (`downloadPdf`), et c'est lui qui montre le bouton *Refiger le document* (`invoice-pdf-refreeze-button`). *Supprimer* : `DELETE /api/v1/invoices/:id` a la même URL que le `GET` de chargement ; la route filtre sur la méthode (`route.request().method() !== 'DELETE'` → `route.fallback()`). La facture de départ de *Supprimer* **et de *Valider*** est un **brouillon** : `createInvoiceWithLinesViaApi(page, contactId, n, 'draft')` (`helpers/api-fixtures.ts:186`, quatrième paramètre `'draft'`, `'validated'` par défaut), et non `createAndValidateInvoiceViaApi`, qui sert à *Dévalider* et à *Refiger*. Pour *Valider*, le refus simulé est un code de la liste qui **ferme** le dialogue (`ACCOUNT_NOT_POSTABLE`) : c'est le cas de l'AC1 le plus parlant. **Suite complète en local au dernier commit de code** (CLAUDE.md, § E2E) ; échecs attendus jugés contre `docs/testing.md`.
- [ ] **T4 — Recette visuelle** (CLAUDE.md, § *Recette visuelle*) : base de démonstration, thème clair ; captures dans `kesh-gate-logs/e101/101-4/`, jointes au Dev Agent Record et au prompt de revue : pour chacun des quatre dialogues, (1) le refus affiché, (2) le dialogue rouvert **sans** message ; plus un cas *Valider* fermé par le refus. Données de démonstration seulement. **Méthode pour provoquer les refus** sur une base de démonstration (410 de *Refiger*, refus de *Supprimer*) : un script Playwright qui simule la réponse par `page.route` et capture dans `KESH_E2E_CAPTURES_DIR`, comme `error-messages.spec.ts` ; aucune donnée de la base n'est altérée.
- [ ] **T5 — Manuel** (règle « toute règle visible s'écrit au manuel ») : **aucune phrase au manuel, décision de Guy du 2026-12-15 (Q6)**. Raison : un message de refus périmé qui disparaît à la réouverture n'est une règle visible pour aucun utilisateur ; aucune phrase du manuel ne promet autre chose pour ces quatre dialogues (`facturation.tex`, sous-section *Dévalider une facture*, `sec:suppression-facture`, l. 1210, et PDF `user-manual.pdf` aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : rien sur « rouvr », « ancien message »). Le dev le vérifie par ce grep et l'écrit au Dev Agent Record, ligne lue citée. **Ne pas toucher** à la ligne 1151 du même fichier (« L'avis « encore validée » reste affiché si vous rouvrez le dialogue… ») : elle décrit le dialogue *Créer un avoir*, dont l'ouvreur garde volontairement l'avis (`creditNoteOutcome`), autre dialogue, autre variable. **Aucun PDF commité.**
- [ ] **T6 — Gate** : ciblé entre deux passes (`npm run check`, `npm run lint-i18n-ownership`, vitest du dossier `routes/(app)/invoices/[id]` — sous `scripts/mem-guard.sh`) ; **gate complet frontend avant `done`** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`. Aucun code Rust : pas de gate backend ; l'écrire au Dev Agent Record.
- [ ] **T7 — Revue** : boucle de § *Review Iteration Rule* ; le prompt de chaque passe nomme le manuel (PDF aplati) et exige les axes exercés / non exercés.

## Recoupement avec la PR #1997 (Beat, branche `pr/tva-81-83`)

La PR #1997 (« Release des Epics 81, 82 et 83 … ») dépasse 300 fichiers (`gh pr diff` refuse : HTTP 406). Lue en local : `git fetch origin pull/1997/head` puis `git diff $(git merge-base origin/main FETCH_HEAD) FETCH_HEAD -- 'frontend/src/routes/(app)/invoices/[id]/'` (tête `84fae2101`, base `fded611e4`).

- **`+page.svelte` : un seul hunk, +5 lignes**, dans le `catch` de `confirmValidate` (`@@ -670,12 +670,17 @@`) : un commentaire « Story tva1-2b (#395, AC-2) » et le code `err.code === 'VAT_RATE_NOT_VALID_AT_DATE' ||` ajoutés à la liste des refus qui ferment le dialogue *Valider* (entre `NUMBER_FORMAT_UNRENDERABLE` et `LATER_FISCAL_YEAR_CLOSED`).
- **Zone commune, précisément** : la *fonction* `confirmValidate` et son dialogue *Valider*, **sans ligne commune**. Cette story ne touche que les quatre `onclick` des ouvreurs (l. 1225, 1254, 1267, 1413) : hunks disjoints, **fusion textuelle sans conflit** dans les deux ordres.
- **Interaction sans conflit de texte** (à relire à l'intégration) : le nouveau code `VAT_RATE_NOT_VALID_AT_DATE` ferme le dialogue *Valider* après avoir posé `validateError` : c'est exactement le cas de l'AC1 (refus qui ferme). **Le remède de cette story le couvre sans autre ligne**, car il efface à l'ouverture, non au site de fermeture ; c'est la raison de ne pas corriger dans `confirmValidate`.
- **Tests** : la #1997 ajoute 25 lignes à `invoice-validate-page.test.ts` et 27 à `invoice-settlements-page.test.ts` (même dossier). La 101-4 écrit ses tests dans un **fichier neuf** : aucun conflit.
- **Autres fichiers de la 101-4 hors de la #1997** : `frontend/tests/e2e/` (fichier neuf) ; aucun fichier de manuel (T5). La liste des factures (`invoices/+page.svelte`), touchée par les 101-2 et 101-3 et remaniée par l'Epic 100 (98-4), n'est **pas** un fichier de la 101-4 : aucun recoupement avec elles.
- **Ordre à l'intégration** : indifférent pour `+page.svelte`. Le second arrivé résout dans sa branche ; si c'est la 101-4, rejouer le vitest du dossier `invoices/[id]` après la fusion.

## Version, migration, contrat de l'API

Aucune migration, aucun changement d'API, aucune clé i18n. Release `c` pour cette story seule (l'epic porte la migration de la 101-9a).

## Modules (règle de splitting)

Un seul module de production : `frontend/src/routes/(app)/invoices/[id]` ; plus tests et E2E (aucun manuel : T5). Sous la borne de cinq.

## Dev Notes

- **Pourquoi à l'ouverture et non à la fermeture** : trois voies ferment sans passer par `onOpenChange` (*Annuler*, fermeture sur refus, et toute future) ; un site unique par dialogue, l'ouvreur, les couvre toutes. L'issue le prescrit ainsi.
- **Pas d'`$effect`** : il effacerait aussi un refus tout juste reçu (AC5).
- **Ne pas retirer** les effacements d'`onOpenChange` : redondants mais inoffensifs, et les retirer agrandit le diff et le recoupement.
- **Réponse tardive : cas couvert, non angle mort.** Une erreur posée par une réponse qui arrive après la fermeture (envoi en vol, Échap : `…Submitting` n'interdit pas cette fermeture pour ces quatre dialogues) repose `xError` dialogue fermé ; l'ouvreur corrigé l'efface à la réouverture. C'est le test « confirmer, Échap pendant l'envoi, refus, réouverture » (T1) qui le prouve pour *Supprimer*, *Dévalider* et *Refiger*.
- **#1845** (P4, message de dévalidation d'un exercice clos qui ne propose pas l'avoir), proposée par l'epic pour cette fiche : **hors de la story** (décision de Guy du 2026-12-15, Q5) : elle touche `errors.rs` et `kesh-i18n`, deux modules de plus, contraire au diff minimal ; elle va à l'epic de nettoyage.

## Décisions du Project Lead (questions closes le 2026-12-15, Guy)

Premier recyclage de la fiche : la **variante simple** est retenue (§ *Les cas rares s'écrivent*), sans autre passe de recyclage.

- **Q5 — #1845** : **hors de la 101-4**, laissée à l'epic de nettoyage.
- **Q6 — Manuel** : **aucune phrase** (T5) : aucune règle visible ne change.
- **Q7 — Dialogue « Supprimer » de la liste des factures** : **non** ; la 101-4 se limite aux quatre dialogues de la page d'une facture. Le défaut de la liste va à l'issue séparée #2107 (voir *Hors périmètre*, § *Ensemble clos*).

## Notes de version

> **Factures** ([#1990](https://github.com/guycorbaz/kesh/issues/1990)) : sur la fiche d'une facture, les fenêtres *Valider*, *Supprimer*, *Dévalider* et *Refiger le document* n'affichent plus, à la réouverture, le refus de la fois précédente.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-14 : fiche rédigée (Opus 5.5), `drafted`. Validation à lancer (boucle de § *Review Iteration Rule*).
- 2026-12-14 : **Validation P1 Opus : 0/0/4/6 ; remédiés ; passe P2 complète (Sonnet) à lancer.** Prémisses relues au code, toutes vraies : M1 (`invoices.api.ts:98`, route `pdf/refreeze` ; `INVOICE_PDF_GONE` l. 1178) ; M2 (aucun `xOpen = false` sur refus dans `confirmDelete`/`confirmUnvalidate`/`confirmRefreeze`) ; M3 (`catch` de `confirmRefreeze` l. 1152-1155 sans `notifyError`) ; M4 (`invoices/+page.svelte` l. 285-288, 589-591, 627) ; L1 (`if (!o)` aux l. 1930, 1977, 2032, 2087 ; `pauseError` l. 2209). Remèdes : M1 route et 410 précisés (T3) ; M2 test « Échap pendant l'envoi » ajouté (T1), Dev Note corrigée ; M3 et L5 T5 alignée sur Q2, précédent `% R032` cité ; M4 posée en **Q3** avec T2b et AC8 conditionnels (« si Q3 = oui »), aucune issue ouverte ; L2 `data-testid` autorisés (garde KF-043 pratiquée par le dépôt) ; L3 filtre de méthode et `createInvoiceWithLinesViaApi` (`api-fixtures.ts:186`) ; L4 tests d'Échap et de croix déclarés de non-régression ; L6 méthode des captures (`page.route`, `KESH_E2E_CAPTURES_DIR`). Inventaire : 13 dialogues, non 12. Aucun faux positif. Dépassement : aucun.
- 2026-12-15 : **Remédiation de la passe P2 (Sonnet, 0/0/1/8) ; réancrage ; décisions de Guy ; premier recyclage, variante simple.** Réancrage : `epic/101-corrections-0270` (`6e1fc5ec5`) fusionnée dans la branche (conflit de `sprint-status.yaml` résolu en gardant les deux côtés) ; la fiche de la facture est inchangée depuis la rédaction (toutes les lignes citées relues, exactes) ; ont bougé : `invoices/+page.svelte` (liste, remaniée par l'Epic 100), `due-dates/+page.svelte` (l. 302-303 devenues l. 333), `InvoiceForm.svelte` (déplacé en `lib/components/invoices/`, l. 1469-1472 devenues l. 1471-1472), `facturation.tex` (l. 171 devenue l. 178, l. 1129 devenue l. 1151, l. 1188 devenue l. 1210). Décisions de Guy du 2026-12-15 : Q7 = non (le dialogue de la liste sort ; T2b, AC8, la branche conditionnelle Q3, M1 et L3, L4, L8 de la P2 disparaissent avec lui, y compris le test « Échap pendant l'envoi » de la liste), Q5 (#1845 hors story), Q6 (pas de phrase au manuel). **Le recyclage de la P2 naissait de la branche conditionnelle Q3 : la variante simple la supprime ; la fiche ne se recycle plus.** Les LOW : L1 (l. 2007 et 1953 corrigées), L2 (bouton de confirmation de *Supprimer* et dialogues ajoutés à la liste des `data-testid`), L5 (garde KF-043 déplacée sur T3, portée nommée), L6 (clic sur `invoice-download-pdf` pour `pdfGone` ; facture brouillon pour *Valider* aussi, avec un refus qui ferme), L7 (T5 : aucune phrase ; ligne 1151 nommée comme à ne pas toucher). Aucun faux positif. Décomptes recomptés : 4 dialogues corrigés, 13 dialogues inventoriés (7 `Dialog.Root` : l. 1855, 1926, 1973, 2028, 2083, 2221, 2278 ; 6 composants), 7 AC (AC1 à AC7), tâches T0 à T7 sans T2b. Une passe de plus est requise (MEDIUM de la P2) : P3 à lancer, de modèle différent de Sonnet.
- 2026-12-15 : **Passe P3 (Opus) : 0/0/1/4 ; remédiés.** Prémisses relues au code, toutes vraies. **M1** (inventaire non clos sur la réponse tardive de *Enregistrer un règlement* et *Créer un avoir* : `markError` l. 901 posé dialogue fermé, ouvreur l. 1284 ; `creditNoteError` l. 171-172, ouvreur l. 1366-1370) : par décision de l'orchestrateur, selon § *Les cas rares s'écrivent* et Q7, **la story n'est pas élargie** ; section « Angle mort assumé » ajoutée (lignes citées, motif, pas d'issue) ; définition du symptôme corrigée (fermeture sans envoi **ou** pendant un envoi) ; règle de T0 restreinte aux quatre dialogues du périmètre ; verdicts des deux lignes du tableau nuancés. **L1** : `invoice-pdf-refreeze-button/-dialog/-confirm` portés dans les `data-testid` existants (le dialog n'englobe pas le bloc d'erreur) ; ne restent manquants pour *Refiger* que le bloc d'erreur et *Annuler*. **L2** : libellé réel *Refiger le document* (T3). **L3** : T3 distingue *Valider* (refus qui ferme : attendre la fermeture, retirer la route, rouvrir). **L4** : #2107 citée pour le dialogue *Supprimer* de la liste (§ Ensemble clos et Q7). Aucun faux positif. Une passe de plus est requise (MEDIUM de la P3) : P4, de modèle différent d'Opus.
