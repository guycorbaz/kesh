# Story 105-1 : Liste des factures — le dialogue « Supprimer » n'affiche plus l'ancien refus à la réouverture (#2107)

Status: done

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
4. Le bouton *Annuler* ferme par `onclick={() => (deleteOpen = false)}` (l. 684). Bits UI n'appelle pas `onOpenChange` pour un changement de la prop `open` venu du parent (constat de la 101-4, AC1-4, repris sans être remesuré) : **l'erreur survit à *Annuler***. `onOpenChange` (l. 643-652) n'efface (l. 649) que pour Échap, la croix et le clic sur le fond. Son commentaire (l. 645-647, « à la fermeture (Annuler, Escape, overlay) ») est donc faux pour *Annuler* : il se corrige (T3).
5. Le bloc d'erreur (`{#if deleteError}`, l. 678-682) s'affiche donc, à la réouverture, avant toute confirmation, y compris pour **une autre facture** (le dialogue est unique pour toute la liste).
6. Chemin tardif : si l'on presse Échap ou *Annuler* (non désactivé pendant l'envoi, l. 684) pendant l'envoi, le dialogue se ferme, mais `deleteTarget` est conservé (l. 650 : `!deleteSubmitting`) ; le refus qui arrive ensuite repose `deleteError` dialogue fermé ; la réouverture l'affiche. L'ouvreur corrigé couvre le cas où la réponse arrive **avant** la réouverture (AC3). Le cas où l'on rouvre **avant** la réponse reste un angle mort assumé (§ *Cas rares*).
7. **La règle des toasts n'est pas la cause.** `notify.ts` (`frontend/src/lib/shared/utils/notify.ts`, `configurerToastErreur`, `effacerErreursAuClic`) ferme les **toasts** d'erreur à tout clic de bouton ; le message du défaut est l'avis **en ligne** du dialogue (`deleteError`, l. 678-682), pas un toast. Vérifié : le toast `notifyError` (l. 344, 347) est bien effacé au clic suivant (test `notify-erreur-reel.test.ts`), c'est le texte en ligne qui reste. Aucune modification de `notify.ts`.
8. Les sélecteurs de test manquent : le dialogue, son bloc d'erreur, ses boutons *Annuler* et *Supprimer* n'ont **aucun `data-testid`** (grep `data-testid` du fichier : aucun entre l. 593 et 637 hors `invoice-open`, `invoice-pagination`) ; l'ouvreur par ligne n'a que `aria-label` (l. 615-617). Le libellé « Supprimer » est celui de l'ouvreur de chaque ligne comme du bouton de confirmation : ambigu par libellé (les tests existants le contournent par `[role="dialog"] button`, `invoices-list-page.test.ts` l. 314, 340, 554 et 671).
9. **Ensemble clos des dialogues de la page** (du symptôme, non de l'issue) : la liste n'a **qu'un** dialogue (`Dialog.Root` l. 641) ; aucun autre site `…Open = true` (grep : seul `openDelete` ouvre). Sain par construction : rien à ajouter.

## Critères d'acceptation

1. **AC1 — *Annuler*.** Après un refus de suppression (`deleteInvoice` rejette, dialogue resté ouvert, avis visible), *Annuler* puis réouverture sur la **même** facture : l'avis d'erreur est absent.
2. **AC2 — Autre facture.** Même chemin, réouverture sur **une autre ligne** : l'avis est absent **et** le dialogue rouvert nomme l'autre facture (texte du corps **lu dans le dialogue** — `invoice-list-delete-dialog` —, non dans toute la page : contact `Client 2` après un refus sur `Client 1`), faute de quoi « autre ligne » ne se distingue pas de la même.
3. **AC3 — Refus tardif.** Confirmer (promesse différée), Échap pendant l'envoi, rejet de la promesse dialogue fermé, réouverture : l'avis est absent. Le test asserte d'abord que le dialogue est **fermé** après Échap (sans quoi il passerait sans exercer le scénario ; le patron `write-off` n'asserte pas Échap).
4. **AC4 — Un refus tout juste reçu reste visible.** Après un refus, le dialogue resté ouvert affiche l'avis tant qu'on ne l'a pas fermé (seule l'**ouverture** efface ; garde contre un effacement par `$effect`).
5. **AC5 — Rien d'autre ne change** : textes, toast d'erreur (`notifyError`), fermeture sur succès, relecture de la liste, avertissement du numéro (l. 668-677) inchangés ; `notify.ts` non touché.
6. **AC6 — Pas de nouvelle chaîne** : aucune clé i18n, aucun catalogue touché. Les `data-testid` ajoutés ne changent aucun comportement.

## Tâches (tests d'abord)

- [x] **T0 — Étape 0** (tous les AC) : relire la section « Ce que le code fait aujourd'hui » au code, sur la tête de la branche ; `git log -3 -- 'frontend/src/routes/(app)/invoices/+page.svelte'` ; vérifier qu'aucune PR ouverte ne touche `invoices/+page.svelte` (`gh pr list --state open` ; la #1997 touche `invoices/[id]/+page.svelte`, pas la liste, à confirmer).
- [x] **T1 — `data-testid`** (sans changement de comportement), préfixe `invoice-list-delete-*` (les `invoice-delete-*` existent déjà sur la fiche `invoices/[id]/+page.svelte`, 101-4 : ne pas les réemployer, pour qu'un grep d'identifiant désigne un seul écran) : `invoice-list-delete-open` sur l'ouvreur de chaque ligne (l. 611-618 ; plusieurs lignes portent le même : on cible par ligne, jamais par `.first()`/`nth`), `invoice-list-delete-dialog` sur `Dialog.Content`, `invoice-list-delete-dialog-error` sur le bloc l. 679 (et non `invoice-list-delete-error`, qui est déjà une **clé i18n** de la page, l. 346), `invoice-list-delete-cancel` (l. 684), `invoice-list-delete-confirm` (l. 687). Vérifié à la rédaction : aucun de ces cinq identifiants n'existe comme `data-testid` ; le dev le re-grepe (`grep -rn 'data-testid="invoice-list-delete' frontend/`).
- [x] **T2 — Tests unitaires rouges d'abord** (AC1-AC4), dans `frontend/src/routes/(app)/invoices/invoices-list-page.test.ts` (même mocks, patron des tests de suppression l. 311-350 et 545-560, et patron à plusieurs lignes l. 666-678 : `facture({ id, contactName: \`Client ${id}\` })` ; rôle Admin) ou, si le fichier grossit trop, dans un fichier voisin `invoices-list-delete-reopen.test.ts` :
  - refus (`deleteInvoice` rejette avec un message reconnaissable) → avis visible (AC4) → *Annuler* → réouverture même ligne → absent (AC1) ; réouverture autre ligne → absent (AC2) ;
  - promesse différée, confirmer, Échap (`fireEvent.keyDown`, patron `invoices/[id]/invoice-write-off-page.test.ts:246`), rejet, réouverture → absent (AC3).
  Sélecteurs par `data-testid` (T1). Le test d'AC4 lit l'avis après `await tick()`, non par un `findBy` qui pourrait saisir un état transitoire avant le passage d'un `$effect` (mutation M3).
- [x] **T3 — Correctif** (AC1-AC3) : `openDelete` (l. 320-323) ajoute `deleteError = '';` avant `deleteOpen = true;`. **Ne pas** toucher la logique de `confirmDelete`, de `onOpenChange` ni d'*Annuler* ; seul le **commentaire** de `onOpenChange` (l. 645-647) se corrige, pour ne plus citer *Annuler* parmi les fermetures qu'il voit (par ex. « à la fermeture par Échap, la croix ou le fond ; *Annuler* ferme par la prop, l'ouvreur efface »).
- [x] **T4 — E2E**, un test : `frontend/tests/e2e/liste-factures-supprimer-reouverture.spec.ts` (patron : `liste-factures-erreur-de-chargement.spec.ts` pour le montage et `invoice-dialog-reopen.spec.ts` pour le refus simulé : `page.route` sur `DELETE /api/v1/invoices/:id` avec un 4xx au message reconnaissable ; données de démonstration seulement). Le test **crée sa propre facture** (contact au nom unique `uniq(...)`, donnée et non libellé traduit), cible **sa ligne** (recherche de la liste par ce nom, puis `page.getByRole('row').filter({ hasText: <nom> })`, le nom étant une donnée et non un libellé traduit) et vise la route simulée par un regex de **son** id : jamais le premier brouillon de la liste, partagée avec d'autres specs (le DELETE réel partirait sur un brouillon étranger). Parcours : ouvrir, confirmer, lire le refus (`invoice-list-delete-dialog-error`), *Annuler* (`invoice-list-delete-cancel`), **retirer la route**, rouvrir, `invoice-list-delete-dialog-error` absent (`toHaveCount(0)`). **Sélecteurs par `data-testid` uniquement** (garde `frontend/src/lib/shared/e2e-selecteurs-traduits.test.ts`). Le test s'assure que la route a été appelée.
- [x] **T5 — Recette visuelle** : sur une base de démonstration la suppression d'un brouillon réussit : le refus s'obtient par la spec E2E de T4 (`page.route` simulant le 4xx), qui écrit ses captures dans `KESH_E2E_CAPTURES_DIR` (comme la 101-4), pas à la main. Thème clair, captures dans `kesh-gate-logs/s105-1/` (deux captures attendues : `refus-affiche.png`, dialogue avec le refus ; `reouverture-sans-message.png`, dialogue rouvert sans message), jointes au Dev Agent Record et au prompt de revue.
- [x] **T6 — Manuel** : voir ci-dessous.
- [~] **T7 — Gate** : ciblé entre deux passes (`npm run check`, `npm run lint-i18n-ownership`, vitest du dossier `routes/(app)/invoices`, sous `scripts/mem-guard.sh`) ; gate complet frontend avant `done` ; E2E complet au dernier commit de code.
- [ ] **T8 — Revue** : boucle de § *Review Iteration Rule* ; le prompt de chaque passe nomme le manuel (PDF aplati) et exige les axes exercés / non exercés.

## Mutations (chacune doit faire rougir un test de T2)

- **M1** : retirer `deleteError = ''` de `openDelete` → AC1, AC2 et AC3 rougissent.
- **M2** : déplacer l'effacement dans *Annuler* (au lieu de l'ouvreur) → AC3 (refus tardif, fermeture par Échap) rougit ; AC1 et AC2 restent verts, ce qui est attendu.
- **M3** : ajouter `$effect(() => { if (deleteError) deleteError = ''; });` (un effet qui **lit** `deleteError` et l'efface) → AC4 rougit (le refus tout juste reçu disparaît). Un effet qui ne lit pas `deleteError` (`if (deleteOpen) deleteError = ''`) est un mutant équivalent, hors liste.
- *Non-régression, sans mutation* : Échap et la croix passent déjà par `onOpenChange` (la 101-4 a mesuré qu'ils ne prouvent pas le correctif de l'ouvreur).

## Tâche « Manuel » (T6)

**Aucune phrase au manuel**, comme à la 101-4 (décision Q6 de Guy du 2026-12-15, que cette story reprend : un message de refus périmé qui disparaît à la réouverture n'est une règle visible pour aucun utilisateur ; consigne de Guy du 2026-12-15 : dans la mesure du possible, éviter les répétitions dans le manuel ; une règle s'écrit une fois, la 101-4 l'a tranchée). Le dev le **vérifie** et l'écrit au Dev Agent Record, ligne lue citée : grep de « rouvr » et « ancien » dans `docs/manual/fr/chapitres/utilisateur/facturation.tex` (§ « Supprimer un brouillon », avant `sec:suppression-facture`, liste R392-R397), et `user-manual.pdf` aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; aucune phrase du manuel ne doit promettre autre chose pour ce dialogue. Les « rouvr » des l. 1019 (aperçu, reste dû repris) et 1153 (avis « encore validée » du dialogue d'avoir, règle voulue) portent sur d'autres dialogues et ne concernent pas celui-ci. Aucun PDF commité.

## Cas rares, angle mort

**Angle mort assumé** (décision de l'orchestrateur, règle de Guy du 2026-12-04 : un cas rare qui ne fausse ni les comptes ni les données s'écrit, il ne se code pas). Si l'on rouvre *Supprimer* (même ligne ou autre) **avant** la réponse d'une suppression laissée en vol (fermée par Échap ou *Annuler*, l. 684, non désactivé), `openDelete` a déjà effacé quand le refus arrive : l'avis s'affiche alors dans le dialogue rouvert, et peut viser la facture **précédente** et non celle qu'il nomme (`confirmDelete` l. 343 ne vérifie pas que le dialogue est celui de la tentative) ; une réussite tardive, elle, referme le dialogue rouvert (l. 333-334) avec le toast « Facture supprimée ». Sans effet sur les comptes ni les données : `deletedId` est capturé avant l'`await`, et la confirmation reste désactivée tant que `deleteSubmitting`. Pas de code, pas d'issue tant que le cas ne gêne pas à l'usage. Le cas inverse (réponse **avant** la réouverture) est codé : AC3.

## Modules (règle de splitting)

Un seul module de production : `frontend/src/routes/(app)/invoices` (fichier `+page.svelte`) ; plus tests et E2E. Sous la borne de cinq. Recoupements : les 101-2 et 101-3 ont touché la même liste (déjà dans la tête de la branche) ; aucune autre story de l'Epic 105 ne touche `invoices/+page.svelte`.

## Version, migration, contrat de l'API

Aucune migration, aucun changement d'API, aucune clé i18n. Release `c`.

## Notes de version

> **Factures** ([#2107](https://github.com/guycorbaz/kesh/issues/2107)) : dans la liste des factures, la fenêtre *Supprimer* n'affiche plus, à la réouverture, le refus de la fois précédente.

## Change Log

- 2026-12-16 — Fiche rédigée (Sonnet 5.5), `drafted` ; la validation adversariale suit, par un autre agent.
- 2026-12-16 — Validation P1 (Opus) : 0/0/2/8 ; corrections : M1 (phrases fausses corrigées, réouverture pendant l'envoi écrite en angle mort assumé, *Annuler* nommé), M2 (préfixe `invoice-list-delete-*`, l'erreur en `…-dialog-error` car `invoice-list-delete-error` est une clé i18n), L1 à L8 (M3 reformulée, AC2 nomme l'autre facture, citations de lignes, R392-R397, E2E ciblé sur la facture créée, méthode du refus en recette visuelle, correction du commentaire d'`onOpenChange`).
- 2026-12-16 — Validation P2 (Sonnet) : 0/0/0/5, LOW de texte corrigés par l'orchestrateur (Échap asserté en AC3, `Client 2` lu dans le dialogue, « rouvr » du manuel situés, ciblage de ligne et captures en T4/T5, avis pouvant viser la facture précédente, l. 611), vérifiés par grep. **Validation terminée** : P1 Opus 0/0/2/8, P2 Sonnet 0/0/0/5 ; aucun reclassement. Statut ready-for-dev.
- 2026-12-16 — Développement (Sonnet 5.5) : T0 à T6 faits, statut `review`. Gate complet et E2E complet laissés à l'orchestrateur.
- 2026-12-16 — Revue de code P1 (Opus) : 0/0/0/2, LOW de texte corrigés par l'orchestrateur (commentaire d'`onOpenChange` : phrase « deleteTarget stale » retirée ; `avant-apres.html` ne prétend plus à une capture d'avant), vérifiés par grep. **Revue terminée** ; gate complet sur le serveur d'exécution à suivre.
- 2026-12-17 — **Gate complet sur idefix** (run `20261217-062633`, tête `bed3a032c`) : gate-ci 7786 passés, 0 échoué ; E2E 778 passés, 25 sautés, 7 échecs, exactement ceux de la KF-029 (#97). **Status : done.**

## Dev Agent Record

### Étape 0
Tête de l'epic inchangée (`git merge origin/epic/105-deploiement-motifs-101` : « Déjà à jour »). Lignes relues contre l'arbre : `openDelete` à `+page.svelte:320-323` (sans effacement), `deleteError = ''` à l'envoi (l. 328), `onOpenChange` effaçant seulement à la fermeture Bits UI (l. 649), un seul `Dialog.Root`, un seul site d'ouverture (`openDelete`). Aucune prémisse fausse.

### Fichiers touchés
- `frontend/src/routes/(app)/invoices/+page.svelte` : cinq `data-testid` `invoice-list-delete-{open,dialog,dialog-error,cancel,confirm}` ; `deleteError = '';` dans `openDelete` ; commentaire d'`onOpenChange` corrigé (Annuler ferme par la prop).
- `frontend/src/routes/(app)/invoices/invoices-list-delete-reopen.test.ts` (neuf, 4 tests AC1-AC4).
- `frontend/tests/e2e/liste-factures-supprimer-reouverture.spec.ts` (neuf).
- Aucune clé i18n, `notify.ts` intact, aucun PDF.

### Ce qui a tourné
- Tests rouges d'abord (commit séparé) : AC1, AC2, AC3 rouges, AC4 vert (garde) ; après le correctif : 4/4 verts.
- Mutations (jouées sur `+page.svelte`, restauré ensuite, `git status` propre) : **M1** (retrait de l'effacement) : AC1, AC2, AC3 rougissent. **M2** (effacement dans *Annuler*) : AC3 seul rougit. **M3** (`$effect` qui lit et efface `deleteError`) : AC4 rougit (AC1 et AC2 aussi, faute d'avis à lire).
- E2E de la story seule, contre `kesh_e2e_105_1` (port 3105, montage de `docs/testing.md`, `LANG=fr_CH.UTF-8`) : 1 passé. Non rejouée sans correctif (la mutation M1 unitaire prouve la détection).
- Ciblé : `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `vitest` du dossier `routes/(app)/invoices` plus `e2e-selecteurs-traduits.test.ts` : 21 fichiers, 337 tests verts. Gate complet et E2E complet non lancés.
- Captures (thème clair, données inventées) : `/home/gcorbaz/devel/kesh-gate-logs/s105-1/` (`refus-affiche.png`, `reouverture-sans-message.png`, `avant-apres.html`).

### Manuel (T6)
Aucune phrase à ajouter. Vérifié : `facturation.tex` § « Supprimer un brouillon » (l. 1192-1209) : « Dans le brouillon ou la liste des factures, cliquez sur \emph{Supprimer}, puis confirmez. », règles R392-R397 sans promesse sur le message ; grep « rouvr » et « ancien » : aucune occurrence ne concerne ce dialogue ; `user-manual.pdf` aplati : de même.
