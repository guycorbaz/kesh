# Story 105-1 : Liste des factures — le dialogue « Supprimer » n'affiche plus l'ancien refus à la réouverture (#2107)

Status: drafted

*Fiche rédigée le 2026-12-16 (`bmad-create-story`, Sonnet 5.5). Worktree `/home/gcorbaz/devel/kesh-e105`, branche d'epic `epic/105-deploiement-motifs-101` (tête `8b1740936`). Issue **#2107** (`bug`, P2, milestone v0.27.0). Fichier d'epic : `_bmad-output/planning-artifacts/epic-105-deploiement-motifs-101.md`. Sans migration, sans changement d'API, sans clé i18n : frontend seulement. Tout le code cité est lu à cette tête.*

## Question ouverte (avec recommandation)

Aucune décision de produit n'est à prendre : le motif et son périmètre sont fixés par la 101-4 (Q5 à Q7 de Guy, 2026-12-15). Un point de **libellé** seulement : le titre de la story dans `sprint-status.yaml` (`…-message-efface`) dit l'inverse du défaut (le message n'est pas effacé, il **survit**). **Recommandation** : garder la clé de sprint telle quelle (la renommer n'apporte rien) ; la fiche et les notes de version disent le défaut exact.

## Story

En tant qu'administrateur qui a essuyé un refus en supprimant un brouillon depuis la liste des factures,
je veux que le dialogue « Supprimer », rouvert (pour la même facture ou une autre), s'ouvre sans l'ancien message rouge,
afin de ne pas lire un refus devenu faux.

## Le motif à reprendre (101-4, #1990)

La 101-4 (`_bmad-output/implementation-artifacts/101-4-facture-dialogues-ancien-message.md`, § *Le motif « nouveau message »*, T2 ; commits `c910371c3` tests rouges, `ec865d45f` correctif) a corrigé le **même défaut** sur la fiche d'une facture (`invoices/[id]/+page.svelte`) : **l'ouvreur efface l'erreur du dialogue**, `onclick={() => { xError = ''; xOpen = true; }}`, sur le modèle déjà en usage sur la page (`writeOffError = ''`, `sendEmailError = ''`…). Aucune abstraction neuve, aucun `$effect` (il effacerait aussi un refus tout juste reçu). Les effacements d'`onOpenChange` restent (redondants, inoffensifs). Cette story applique ce motif au seul dialogue de la **liste**, sorti de la 101-4 par Q7 (une issue par défaut).

## Ce que le code fait aujourd'hui

Fichier : `frontend/src/routes/(app)/invoices/+page.svelte` (692 lignes).

1. Variables : `deleteOpen`, `deleteTarget`, `deleteSubmitting`, `deleteError` (l. 95-98).
2. **`openDelete`** (l. 320-323) pose `deleteTarget` et `deleteOpen = true` et **n'efface pas `deleteError`**. C'est le défaut (le numéro de ligne cité par l'issue, 302-305, est antérieur à la 101-2/101-3).
3. `confirmDelete` (l. 325-352) remet `deleteError = ''` à l'envoi (l. 328), le pose sur refus (l. 343 pour une `ApiError`, l. 346 sinon) et **laisse le dialogue ouvert** sur refus ; sur succès il ferme (l. 333-334).
4. Le bouton *Annuler* ferme par `onclick={() => (deleteOpen = false)}` (l. 684). Bits UI n'appelle pas `onOpenChange` pour un changement de la prop `open` venu du parent (constat de la 101-4, AC1-4) : **l'erreur survit à *Annuler***. `onOpenChange` (l. 643-652) n'efface (l. 649) que pour Échap, la croix et le clic sur le fond.
5. Le bloc d'erreur (`{#if deleteError}`, l. 678-682) s'affiche donc, à la réouverture, avant toute confirmation, y compris pour **une autre facture** (le dialogue est unique pour toute la liste).
6. Chemin tardif : si l'on presse Échap pendant l'envoi, `onOpenChange` ferme et efface, mais `deleteTarget` est conservé (l. 650 : `!deleteSubmitting`) ; le refus qui arrive ensuite repose `deleteError` dialogue fermé ; la réouverture l'affiche. L'ouvreur corrigé couvre aussi ce cas (comme à la 101-4).
7. **La règle des toasts n'est pas la cause.** `notify.ts` (`frontend/src/lib/shared/utils/notify.ts`, `configurerToastErreur`, `effacerErreursAuClic`) ferme les **toasts** d'erreur à tout clic de bouton ; le message du défaut est l'avis **en ligne** du dialogue (`deleteError`, l. 678-682), pas un toast. Vérifié : le toast `notifyError` (l. 344, 347) est bien effacé au clic suivant (test `notify-erreur-reel.test.ts`), c'est le texte en ligne qui reste. Aucune modification de `notify.ts`.
8. Les sélecteurs de test manquent : le dialogue, son bloc d'erreur, ses boutons *Annuler* et *Supprimer* n'ont **aucun `data-testid`** (grep `data-testid` du fichier : aucun entre l. 593 et 637 hors `invoice-open`, `invoice-pagination`) ; l'ouvreur par ligne n'a que `aria-label` (l. 615-617). Le libellé « Supprimer » est celui de l'ouvreur de chaque ligne comme du bouton de confirmation : ambigu par libellé (les tests existants le contournent par `[role="dialog"] button`, `invoices-list-page.test.ts:318`, `:546`).
9. **Ensemble clos des dialogues de la page** (du symptôme, non de l'issue) : la liste n'a **qu'un** dialogue (`Dialog.Root` l. 641) ; aucun autre site `…Open = true` (grep : seul `openDelete` ouvre). Sain par construction : rien à ajouter.

## Critères d'acceptation

1. **AC1 — *Annuler*.** Après un refus de suppression (`deleteInvoice` rejette, dialogue resté ouvert, avis visible), *Annuler* puis réouverture sur la **même** facture : l'avis d'erreur est absent.
2. **AC2 — Autre facture.** Même chemin, réouverture sur **une autre ligne** : l'avis est absent.
3. **AC3 — Refus tardif.** Confirmer (promesse différée), Échap pendant l'envoi, rejet de la promesse dialogue fermé, réouverture : l'avis est absent.
4. **AC4 — Un refus tout juste reçu reste visible.** Après un refus, le dialogue resté ouvert affiche l'avis tant qu'on ne l'a pas fermé (seule l'**ouverture** efface ; garde contre un effacement par `$effect`).
5. **AC5 — Rien d'autre ne change** : textes, toast d'erreur (`notifyError`), fermeture sur succès, relecture de la liste, avertissement du numéro (l. 668-677) inchangés ; `notify.ts` non touché.
6. **AC6 — Pas de nouvelle chaîne** : aucune clé i18n, aucun catalogue touché. Les `data-testid` ajoutés ne changent aucun comportement.

## Tâches (tests d'abord)

- [ ] **T0 — Étape 0** (tous les AC) : relire la section « Ce que le code fait aujourd'hui » au code, sur la tête de la branche ; `git log -3 -- 'frontend/src/routes/(app)/invoices/+page.svelte'` ; vérifier qu'aucune PR ouverte ne touche `invoices/+page.svelte` (`gh pr list --state open` ; la #1997 touche `invoices/[id]/+page.svelte`, pas la liste, à confirmer).
- [ ] **T1 — `data-testid`** (sans changement de comportement) : `invoice-list-delete-open` sur l'ouvreur de chaque ligne (l. 612-618 ; plusieurs lignes portent le même, on cible par ligne ou `.first()`/`nth`), `invoice-delete-dialog` sur `Dialog.Content`, `invoice-delete-error` sur le bloc l. 679, `invoice-delete-cancel` (l. 684), `invoice-delete-confirm` (l. 687). Vérifier par grep qu'aucun de ces identifiants n'existe déjà.
- [ ] **T2 — Tests unitaires rouges d'abord** (AC1-AC4), dans `frontend/src/routes/(app)/invoices/invoices-list-page.test.ts` (même mocks, patron des tests de suppression l. 311-350 et 545-560 ; rôle Admin) ou, si le fichier grossit trop, dans un fichier voisin `invoices-list-delete-reopen.test.ts` :
  - refus (`deleteInvoice` rejette avec un message reconnaissable) → avis visible (AC4) → *Annuler* → réouverture même ligne → absent (AC1) ; réouverture autre ligne → absent (AC2) ;
  - promesse différée, confirmer, Échap (`fireEvent.keyDown`, patron `invoice-write-off-page.test.ts:246`), rejet, réouverture → absent (AC3).
  Sélecteurs par `data-testid` (T1).
- [ ] **T3 — Correctif** (AC1-AC3) : `openDelete` (l. 320-323) ajoute `deleteError = '';` avant `deleteOpen = true;`. **Ne pas** toucher `confirmDelete`, `onOpenChange` ni *Annuler*.
- [ ] **T4 — E2E**, un test : `frontend/tests/e2e/liste-factures-supprimer-reouverture.spec.ts` (patron : `liste-factures-erreur-de-chargement.spec.ts` pour le montage et `invoice-dialog-reopen.spec.ts` pour le refus simulé : `page.route` sur `DELETE /api/v1/invoices/:id` avec un 4xx au message reconnaissable ; données de démonstration seulement). Parcours : ouvrir, confirmer, lire le refus (`invoice-delete-error`), *Annuler* (`invoice-delete-cancel`), **retirer la route**, rouvrir, `invoice-delete-error` absent (`toHaveCount(0)`). **Sélecteurs par `data-testid` uniquement** (garde `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`). Le test s'assure que la route a été appelée.
- [ ] **T5 — Recette visuelle** : base de démonstration, thème clair, captures dans `kesh-gate-logs/s105-1/` (refus affiché ; dialogue rouvert sans message), jointes au Dev Agent Record et au prompt de revue.
- [ ] **T6 — Manuel** : voir ci-dessous.
- [ ] **T7 — Gate** : ciblé entre deux passes (`npm run check`, `npm run lint-i18n-ownership`, vitest du dossier `routes/(app)/invoices`, sous `scripts/mem-guard.sh`) ; gate complet frontend avant `done` ; E2E complet au dernier commit de code.
- [ ] **T8 — Revue** : boucle de § *Review Iteration Rule* ; le prompt de chaque passe nomme le manuel (PDF aplati) et exige les axes exercés / non exercés.

## Mutations (chacune doit faire rougir un test de T2)

- **M1** : retirer `deleteError = ''` de `openDelete` → AC1, AC2 et AC3 rougissent.
- **M2** : déplacer l'effacement dans *Annuler* (au lieu de l'ouvreur) → AC3 (refus tardif, fermeture par Échap) rougit ; AC1 reste vert, ce qui est attendu.
- **M3** : remplacer l'effacement par un `$effect` sur `deleteError` (ou l'effacer à la fermeture seulement et à l'ouverture) → AC4 rougit (le refus tout juste reçu disparaît).
- *Non-régression, sans mutation* : Échap et la croix passent déjà par `onOpenChange` (la 101-4 a mesuré qu'ils ne prouvent pas le correctif de l'ouvreur).

## Tâche « Manuel » (T6)

**Aucune phrase au manuel**, comme à la 101-4 (décision Q6 de Guy du 2026-12-15, que cette story reprend : un message de refus périmé qui disparaît à la réouverture n'est une règle visible pour aucun utilisateur ; une règle s'écrit une fois, la 101-4 l'a tranchée). Le dev le **vérifie** et l'écrit au Dev Agent Record, ligne lue citée : grep de « rouvr » et « ancien » dans `docs/manual/fr/chapitres/utilisateur/facturation.tex` (§ « Supprimer un brouillon », avant `sec:suppression-facture`, liste R393-R397), et `user-manual.pdf` aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; aucune phrase du manuel ne doit promettre autre chose pour ce dialogue. Aucun PDF commité.

## Cas rares, angle mort

Aucun cas rare nouveau : la réponse tardive (AC3) est **codée** (elle est couverte par le même ouvreur, sans code de plus).

## Modules (règle de splitting)

Un seul module de production : `frontend/src/routes/(app)/invoices` (fichier `+page.svelte`) ; plus tests et E2E. Sous la borne de cinq. Recoupements : les 101-2 et 101-3 ont touché la même liste (déjà dans la tête de la branche) ; aucune autre story de l'Epic 105 ne touche `invoices/+page.svelte`.

## Version, migration, contrat de l'API

Aucune migration, aucun changement d'API, aucune clé i18n. Release `c`.

## Notes de version

> **Factures** ([#2107](https://github.com/guycorbaz/kesh/issues/2107)) : dans la liste des factures, la fenêtre *Supprimer* n'affiche plus, à la réouverture, le refus de la fois précédente.

## Change Log

- 2026-12-16 — Fiche rédigée (Sonnet 5.5), `drafted` ; la validation adversariale suit, par un autre agent.
