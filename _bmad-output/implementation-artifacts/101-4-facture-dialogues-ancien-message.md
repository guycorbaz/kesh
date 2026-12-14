# Story 101-4 : Fiche d'une facture client — les quatre dialogues n'affichent plus l'ancien refus à la réouverture (#1990)

Status: drafted

*Fiche rédigée le 2026-12-14 (`bmad-create-story`, Opus 5.5), worktree `/home/gcorbaz/devel/kesh-101-4`, branche `story/101-4-facture-dialogues-ancien-message`, partie de `epic/101-corrections-0270` (Epic 99 fusionné, `b3a771596`). Issue **#1990** (P2, `bug`, milestone v0.27.0). Fichier d'epic : `_bmad-output/planning-artifacts/epic-101-corrections-0270.md`. Release visée : v0.27.0 (numéro provisoire).*

## Story

En tant que comptable ou administrateur qui a essuyé un refus dans l'un des dialogues de la fiche d'une facture client,
je veux que le dialogue, rouvert après correction de la cause, s'ouvre sans l'ancien message rouge,
afin de ne pas lire un refus devenu faux.

## Contexte : ce que le code fait aujourd'hui

Fichier : `frontend/src/routes/(app)/invoices/[id]/+page.svelte` (2339 lignes, lu à `b3a771596`). Aucun effet sur les comptes : défaut d'affichage seulement.

1. Chaque dialogue a une variable d'erreur (`validateError` l. 196, `deleteError` l. 186, `unvalidateError` l. 193, `refreezeError` l. 1124), posée dans son `confirm…` et **effacée à l'envoi suivant** (`validateError = ''` l. 605, `deleteError = ''` l. 550, `unvalidateError = ''` l. 573, `refreezeError = ''` l. 1134).
2. Elle n'est effacée à la fermeture **que dans `onOpenChange`** (l. 1929, 1976, 2031, 2086 : `if (!o) …Error = ''`). Or le bouton *Annuler* de chacun ferme en posant la variable à `false` (`refreezeOpen = false` l. 1959, `deleteOpen = false` l. 2013, `unvalidateOpen = false` l. 2068, `validateOpen = false` l. 2117) : Bits UI n'appelle pas `onOpenChange` pour un changement de la prop `open` venu du parent. L'erreur survit donc à *Annuler*.
3. *Valider* ferme aussi, sans effacer, sur plusieurs refus : `validateOpen = false` l. 635, 654, 681 (les codes `FISCAL_YEAR_INVALID`, `CONFIGURATION_REQUIRED`, `ACCOUNT_NOT_POSTABLE`, `DESIGNATED_ACCOUNT_WRONG_TYPE`, `NUMBER_FORMAT_UNRENDERABLE`, `LATER_FISCAL_YEAR_CLOSED`, et la branche l. 654), alors que `validateError` vient d'être posé (l. 632-646) puis relu à la réouverture.
4. Les **ouvreurs** n'effacent rien : `onclick={() => (validateOpen = true)}` l. 1254, `(deleteOpen = true)` l. 1267, `(unvalidateOpen = true)` l. 1413, `(refreezeOpen = true)` l. 1225. Chacun est l'**unique** site qui ouvre son dialogue (grep `Open *=` sur le fichier : aucun autre `= true` pour ces quatre).
5. Le dialogue *Créer un avoir* a été corrigé par la 96-11 (#1878, `L3` de sa revue) : son bouton efface `creditNoteError` en fermant (l. 2315-2318). Hors de cette story.

## Le motif « nouveau message » : ce qui existe

Recherche faite : `grep -rn "errorMessage\|FormError\|notifyError" frontend/src/lib frontend/src/routes`. **Il n'existe ni composant ni fonction commune** qui efface l'erreur d'un dialogue ; l'Epic 98 (98-1 à 98-4) porte les couleurs, la pastille, le gabarit de page et le tableau, non les dialogues (les fiches 98-5 et 98-7 ne sont pas dans `_bmad-output/implementation-artifacts/`). Le motif en usage **sur la même page** est l'**effacement par l'ouvreur** :

- `writeOffError = ''` puis `writeOffOpen = true` (l. 1295-1296) ;
- `sendEmailError = ''` avant `sendEmailOpen = true` (`openSendEmail`, l. 1027-1028) ;
- `cancelError = ''` avant `cancelTarget = s` (l. 1822) ; `reminderCancelError = ''` avant `reminderCancelTarget = r` (l. 1845).

La story l'applique aux quatre ouvreurs restants : **aucune abstraction neuve** (diff minimal).

## Ensemble clos des dialogues de la page (du symptôme, non de la liste de l'issue)

Symptôme : une variable d'erreur affichée dans un dialogue, qui survit à une fermeture sans envoi. Tous les dialogues de la page, un par un :

| Dialogue | Variable | Ferme sans effacer ? | Verdict |
|---|---|---|---|
| Valider | `validateError` | oui (*Annuler*, refus l. 635/654/681) | **à corriger** |
| Supprimer | `deleteError` | oui (*Annuler*) | **à corriger** |
| Dévalider | `unvalidateError` | oui (*Annuler*) | **à corriger** |
| Refiger le document (« Refaire le PDF » de l'issue) | `refreezeError` | oui (*Annuler*) | **à corriger** |
| Créer un avoir | `creditNoteError` | non (96-11, L3) | déjà corrigé |
| Enregistrer un règlement (`SettleInvoiceDialog`) | `markError` | non : *Annuler* appelle `onOpenChange(false)` (composant l. 451), qui efface ; `markError = ''` au début de l'envoi ; les fermetures sur refus (l. 892, 898) ne posent pas `markError` | sain |
| Solder le reste (`WriteOffDialog`) | `writeOffError` | non : *Annuler* → `onOpenChange(false)` ; l'ouvreur efface | sain |
| Envoi par e-mail (`SendEmailDialog`) | `sendEmailError` | non : *Annuler* → `onOpenChange(false)` ; `openSendEmail` efface | sain |
| Suspendre les rappels (`DunningPauseDialog`) | `pauseError` | non : la fermeture passe par `onOpenChange` (l. 2208) ; l. 970/982 ferment sans poser `pauseError` | sain |
| Annuler un règlement | `cancelError` | l'ouvreur efface (l. 1822) | sain |
| Annuler un rappel | `reminderCancelError` | l'ouvreur efface (l. 1845) | sain |
| Compte analytique (`ProjectReassignDialog`) | — | monté seulement ouvert (`{#if reassignOpen}`), état local détruit à la fermeture | sain |
| Annulation d'un rapprochement (`CancelReconciliationDialog`) | — | monté seulement si `reconciliationTxId !== null` | sain |

**Le dev rejoue ce tableau à l'étape 0** (relire chaque ligne au code) ; une ligne « sain » démentie rejoint la story, sans nouvelle issue (même fichier, même défaut).

## Critères d'acceptation

1. **AC1 — Valider.** Après un refus (n'importe lequel, qu'il ferme le dialogue ou non), fermer (*Annuler*, Échap, croix, ou fermeture par le refus) puis rouvrir : `invoice-validate-error` est absent.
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
  - Mutations visées : effacement retiré de l'ouvreur ; effacement posé à la fermeture seulement ; effacement posé dans un `$effect` (AC5).
- [ ] **T2 — Correctif** (AC1-AC4) : dans les quatre ouvreurs (l. 1225, 1254, 1267, 1413), passer de `onclick={() => (xOpen = true)}` à `onclick={() => { xError = ''; xOpen = true; }}`, sur le modèle de `write-off-open` (l. 1294-1297). **Ne pas toucher** à `confirmValidate`, aux `onOpenChange` ni aux boutons *Annuler* (diff minimal, recoupement #1997).
- [ ] **T3 — E2E, un test par dialogue** (AC1-AC4) : `frontend/tests/e2e/invoice-dialog-reopen.spec.ts` (patron : `invoice-unvalidate.spec.ts` : `seedTestState('with-company')`, `createAndValidateInvoiceViaApi`, `authedApiContext`). Le refus est **simulé par `page.route`** sur la route concernée (`POST /api/v1/invoices/:id/validate`, `DELETE /api/v1/invoices/:id`, `POST …/unvalidate`, `POST …/refreeze-pdf`) avec un 4xx portant un message reconnaissable ; le test ouvre, confirme, lit le refus, clique *Annuler*, **retire la route**, rouvre et vérifie que le message n'y est plus (`toHaveCount(0)`). Pour *Refiger* : amener la fiche à `pdfGone` (410 simulé sur le téléchargement du PDF). **Suite complète en local au dernier commit de code** (CLAUDE.md, § E2E) ; échecs attendus jugés contre `docs/testing.md`.
- [ ] **T4 — Recette visuelle** (CLAUDE.md, § *Recette visuelle*) : base de démonstration, thème clair ; captures dans `kesh-gate-logs/e101/101-4/`, jointes au Dev Agent Record et au prompt de revue : pour chacun des quatre dialogues, (1) le refus affiché, (2) le dialogue rouvert **sans** message ; plus un cas *Valider* fermé par le refus. Données de démonstration seulement.
- [ ] **T5 — Manuel** (règle « toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/facturation.tex`, sous-section *Dévalider une facture* (`sec:suppression-facture`, l. 1188) et, pour *Valider*, *Supprimer* et *Refiger* (`sec:pdf-fige`, l. 612), **une phrase** : le refus s'affiche dans la fenêtre et en bandeau ; fermer la fenêtre l'efface, il faut renvoyer pour le relire. Marqueur `% R…` libre (relever le dernier de `docs/manual/` par grep avant d'écrire). Aucun texte « depuis la version X ». Aplatir le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) et grepper la phrase ; **aucun PDF commité**. Si le dev juge qu'aucune règle visible ne change (un message périmé qui disparaît n'en est pas une), il l'écrit au Dev Agent Record avec sa raison, et le premier passage de validation tranche.
- [ ] **T6 — Gate** : ciblé entre deux passes (`npm run check`, `npm run lint-i18n-ownership`, vitest du dossier `routes/(app)/invoices/[id]` — sous `scripts/mem-guard.sh`) ; **gate complet frontend avant `done`** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`. Aucun code Rust : pas de gate backend ; l'écrire au Dev Agent Record.
- [ ] **T7 — Revue** : boucle de § *Review Iteration Rule* ; le prompt de chaque passe nomme le manuel (PDF aplati) et exige les axes exercés / non exercés.

## Recoupement avec la PR #1997 (Beat, branche `pr/tva-81-83`)

La PR #1997 (« Release des Epics 81, 82 et 83 … ») dépasse 300 fichiers (`gh pr diff` refuse : HTTP 406). Lue en local : `git fetch origin pull/1997/head` puis `git diff $(git merge-base origin/main FETCH_HEAD) FETCH_HEAD -- 'frontend/src/routes/(app)/invoices/[id]/'` (tête `84fae2101`, base `fded611e4`).

- **`+page.svelte` : un seul hunk, +5 lignes**, dans le `catch` de `confirmValidate` (`@@ -670,12 +670,17 @@`) : un commentaire « Story tva1-2b (#395, AC-2) » et le code `err.code === 'VAT_RATE_NOT_VALID_AT_DATE' ||` ajoutés à la liste des refus qui ferment le dialogue *Valider* (entre `NUMBER_FORMAT_UNRENDERABLE` et `LATER_FISCAL_YEAR_CLOSED`).
- **Zone commune, précisément** : la *fonction* `confirmValidate` et son dialogue *Valider*, **sans ligne commune**. Cette story ne touche que les quatre `onclick` des ouvreurs (l. 1225, 1254, 1267, 1413) : hunks disjoints, **fusion textuelle sans conflit** dans les deux ordres.
- **Interaction sans conflit de texte** (à relire à l'intégration) : le nouveau code `VAT_RATE_NOT_VALID_AT_DATE` ferme le dialogue *Valider* après avoir posé `validateError` : c'est exactement le cas de l'AC1 (refus qui ferme). **Le remède de cette story le couvre sans autre ligne**, car il efface à l'ouverture, non au site de fermeture ; c'est la raison de ne pas corriger dans `confirmValidate`.
- **Tests** : la #1997 ajoute 25 lignes à `invoice-validate-page.test.ts` et 27 à `invoice-settlements-page.test.ts` (même dossier). La 101-4 écrit ses tests dans un **fichier neuf** : aucun conflit.
- **Autres fichiers de la 101-4 hors de la #1997** : `frontend/tests/e2e/` (fichier neuf), le chapitre `facturation.tex` (à contrôler à l'intégration : la #1997 touche des manuels ; recoupement possible sur ce fichier, résolution : garder les deux côtés, marqueurs `% R` distincts).
- **Ordre à l'intégration** : indifférent pour `+page.svelte`. Le second arrivé résout dans sa branche ; si c'est la 101-4, rejouer le vitest du dossier `invoices/[id]` après la fusion.

## Version, migration, contrat de l'API

Aucune migration, aucun changement d'API, aucune clé i18n. Release `c` pour cette story seule (l'epic porte la migration de la 101-9a).

## Modules (règle de splitting)

Un seul module de production : `frontend/src/routes/(app)/invoices/[id]` ; plus tests, E2E et manuel. Sous la borne de cinq.

## Dev Notes

- **Pourquoi à l'ouverture et non à la fermeture** : trois voies ferment sans passer par `onOpenChange` (*Annuler*, fermeture sur refus, et toute future) ; un site unique par dialogue, l'ouvreur, les couvre toutes. L'issue le prescrit ainsi.
- **Pas d'`$effect`** : il effacerait aussi un refus tout juste reçu (AC5).
- **Ne pas retirer** les effacements d'`onOpenChange` : redondants mais inoffensifs, et les retirer agrandit le diff et le recoupement.
- **Cas écarté (écrit, non codé)** : une erreur posée par une réponse qui arrive après la fermeture (envoi en vol, utilisateur qui ferme par Échap) : `…Submitting` n'interdit pas cette fermeture pour ces quatre dialogues ; l'erreur réapparaîtrait à la réouverture. Cas rare sans effet sur les comptes : angle mort assumé (décision du 2026-12-04), une phrase au Dev Agent Record.
- **#1845** (P4, message de dévalidation d'un exercice clos qui ne propose pas l'avoir), proposée par l'epic pour cette fiche : **non reprise** ici (touche `errors.rs` et `kesh-i18n`, deux modules de plus, contraire au diff minimal). Question à Guy.

## Questions au Project Lead

- **Q1** — #1845 : la reprendre dans la 101-4 (deux modules de plus : `kesh-api`/`errors.rs`, `kesh-i18n`, quatre locales) ou la laisser au lot de nettoyage ? **Recommandation : la laisser.**
- **Q2** — Le manuel : une phrase par dialogue (T5) ou rien, un message périmé qui disparaît n'étant pas une règle ? **Recommandation : une phrase en *Dévalider une facture* seulement.**

## Notes de version

> **Factures** ([#1990](https://github.com/guycorbaz/kesh/issues/1990)) : sur la fiche d'une facture, les fenêtres *Valider*, *Supprimer*, *Dévalider* et *Refiger le document* n'affichent plus, à la réouverture, le refus de la fois précédente.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-14 : fiche rédigée (Opus 5.5), `drafted`. Validation à lancer (boucle de § *Review Iteration Rule*).
