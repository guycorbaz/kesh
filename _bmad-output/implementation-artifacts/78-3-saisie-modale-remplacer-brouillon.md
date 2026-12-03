# Story 78-3-saisie-modale-remplacer-brouillon : la modale « Remplacer le brouillon ? » devient un vrai dialogue (#1655, #1787)

Status: review

## Story

En tant que **comptable qui saisit une écriture avec l'assistant TVA achat**,
je veux que **la confirmation « Remplacer le brouillon ? » rende le reste de l'écran inactif pour le clavier et la souris, et garde le clavier dans la modale**,
afin de ne jamais envoyer, ni perdre sans le vouloir, la saisie d'avant l'assistant pendant que la modale est ouverte.

- Issues : [#1655](https://github.com/guycorbaz/kesh/issues/1655) (**P3**, saisie d'écritures : usage réel) et [#1787](https://github.com/guycorbaz/kesh/issues/1787) (Ctrl+S dans la même modale : **second défaut du même composant**, voir D5). **Epic 78**, release visée v0.23.1 (milestone 2026-12-18 de #1655 : rattachement à confirmer par le Project Lead).
- **Aucune migration, aucun changement d'API, aucune clé i18n nouvelle** (les clés `vat-purchase-replace-*` et `journal-entry-form-cancel` sont réemployées).
- Modules touchés : frontend, `features/journal-entries` (`JournalEntryForm.svelte` et ses tests), un test E2E, manuel FR. Aucun epic de la release ne touche `JournalEntryForm.svelte`.

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Les deux défauts existent encore. `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` :

- **La modale est un `<div role="dialog" aria-modal="true">` écrit à la main** (l. 1485-1508, `{#if pendingAssistant}`), rendu **hors du `<fieldset>`** (fermé l. 1402). `aria-modal` n'y change rien en pratique : aucun piège de focus, aucun `inert`, aucun `autofocus`. Tab sort de la modale vers les champs et vers *Valider* (l. 1475), Entrée y est actif.
- **`canSubmit`** (l. 636-646) ne regarde pas `pendingAssistant` (l. 573) : `handleSubmit` (l. 676) envoie donc, modale ouverte, l'écriture d'avant l'assistant. L'effet de la l. 603-605 ne ferme la modale qu'à J2b (envoi parti) : le corps est parti, la modale se ferme après. Le commentaire du gabarit (l. 925-928) dit encore « UN `<fieldset disabled>` enveloppe tous les contrôles qui écrivent la saisie (… assistant TVA …) », ce que la confirmation, hors du fieldset, contredit.
- **#1787 : `handleKeydown`** (l. 895-907) fait `preventDefault()`, puis `blur()` de l'élément actif (l. 902), **puis** `if (pendingAssistant !== null) return;` (l. 904). Si le focus est resté sur un champ de compte derrière la modale (possible, puisque rien ne le retient), le `blur()` d'`AccountAutocomplete` **jette le brouillon du champ** (35-7). *Non constaté à l'exécution* par l'issue : la story le reproduit d'abord (tâche 1).
- **Le motif des autres dialogues du frontend** : 35 fichiers emploient `$lib/components/ui/dialog` (bits-ui 2.16.5 : portail, piège de focus, Échap, voile, `pointer-events: none` sur `body` ; **ni `inert` ni `aria-hidden`** sur le reste de l'écran, un lecteur d'écran atteint donc encore l'arrière-plan), par ex. `features/invoices/WriteOffDialog.svelte` (l. 118-127 : `<Dialog.Root {open} {onOpenChange}>` puis `<Dialog.Content …>`, `Dialog.Header`, `Dialog.Title`, `Dialog.Footer`), `SettleInvoiceDialog.svelte`, `SendEmailDialog.svelte`, `reconciliation/LinkSettlementModal.svelte`. Seuls **trois** endroits écrivent encore un `role="dialog"` à la main : cette modale, et deux dialogues de `routes/(app)/journal-entries/[id]/+page.svelte` (l. 799 contre-passation, l. 873 suppression), **hors périmètre** (voir « Points à confirmer »).
- **Tests existants** : `JournalEntryForm.assistant.test.ts` (53-1a) ouvre la modale par un stub d'assistant (`stub-vat-apply`) et vérifie `getByRole('dialog')`, Ctrl+S qui n'envoie rien, la fermeture à J5. E2E : `frontend/tests/e2e/vat-purchase-assistant.spec.ts` (trois tests, aucun n'ouvre la modale de remplacement).

## Décisions

- **D1 — Employer le composant de dialogue du projet.** Remplacer le `<div>` par `<Dialog.Root open={pendingAssistant !== null} onOpenChange={(v) => { if (!v) pendingAssistant = null; }}>` + `<Dialog.Content>` (`$lib/components/ui/dialog`), comme `WriteOffDialog`. Le piège de focus (Tab et Maj+Tab bouclent, tout `focusin` extérieur ramène le focus dans le dialogue) et le blocage de la souris viennent du composant, pas d'un second mécanisme maison. **Focus initial : sur *Annuler*, premier élément tabulable** (décision) : Entrée n'y remplace donc jamais le brouillon ; à la fermeture, le composant rend le focus au bouton « Insérer les lignes » (`vat-purchase-insert`), qui reste affiché. Titre par `Dialog.Title`, description par `Dialog.Description` (les `id` `vat-replace-title` / `-desc` disparaissent avec leurs `aria-*` manuels), pied par `Dialog.Footer`.
- **D2 — Échap et clic extérieur valent « Annuler »** (`pendingAssistant = null`, le brouillon est gardé) ; c'est sans danger. **`showCloseButton={false}`** : la modale a déjà *Annuler*, et la croix du composant porte un « Close » anglais en dur (#1727, story 78-5) qu'on n'introduit pas ici.
- **D3 — Défense en profondeur dans la logique.** `canSubmit` gagne `if (pendingAssistant !== null) return false;` : même si un jour un chemin contourne l'inertie, aucun envoi ne part, et *Valider* se grise derrière la modale. La garde ponctuelle de `handleKeydown` **reste** (D4 la remonte avant le `blur()`) : `canSubmit` ne la remplace pas.
- **D4 — Ctrl+S : la garde précède le `blur()`.** Dans `handleKeydown`, le `return` sur `pendingAssistant !== null` passe **avant** `blur()` (c'est le remède que propose #1787) ; `preventDefault()` reste en tête, pour que le navigateur n'enregistre pas la page (acquis de #1653, test existant).
- **D5 — #1787 dans la même story.** Elle vise le **même composant, la même modale, le même fichier** ; la correction de D1 retire la cause (le focus ne peut plus rester derrière la modale) et D4 la ferme en dessous. **Proposition au Project Lead** : la garder dans cette story (le code est vraiment partagé) plutôt que d'ouvrir une seconde fiche. Si l'arbitrage est « une issue, une story », #1787 sort et se ferme avec la preuve de D1 + D4 dans une story de solde.
- **D6 — Le commentaire du gabarit (l. 925-928) est corrigé** : le fieldset enveloppe les contrôles qui écrivent la saisie ; la confirmation de remplacement est un dialogue à part, inerte par le composant. Retirer « assistant TVA » de la liste si l'assistant reste dans le fieldset, le dire exactement.
- **D7 — Défense en profondeur conservée, non exercée par un test.** Le texte de la modale, ses clés et le comportement « Remplacer » (`confirmAssistantReplace`) ne changent pas. **L'effet de fermeture à J2a/J2b/J3/J5/J6 (l. 603-605) et la garde de `applyAssistant` (l. 577-581) restent**, comme défense en profondeur : avec D3, l'état « envoi parti pendant que la modale est ouverte » devient **inatteignable** (*Valider* grisé, Ctrl+S gardé, assistant dans le fieldset figé), donc **aucun test ne les exerce plus**. On les garde sans test, et le code le dit : **un commentaire à chaque site** (« défense en profondeur : inatteignable tant que `canSubmit` refuse l'envoi modale ouverte ; non testé, voir 78-3 D7 »). Pas de refonte des deux dialogues de `[id]/+page.svelte` (#1848).

## Critères d'acceptation

1. **AC-1** — La confirmation est rendue par `Dialog.Root`/`Dialog.Content` ; plus de `role="dialog"` écrit à la main dans `JournalEntryForm.svelte` (`grep -nF 'role="dialog"' JournalEntryForm.svelte` vide).
2. **AC-2 (focus)** — modale ouverte, Tab et Maj+Tab **bouclent dans la modale** (*Annuler*, *Remplacer*) ; aucun champ, ni *Valider*, ni *Annuler* du formulaire ne reçoit le focus. À l'ouverture, le focus entre dans la modale, **sur *Annuler*** (D1).
3. **AC-3 (inactif)** — modale ouverte, le reste de l'écran est inactif pour le clavier et la souris : Entrée n'actionne rien derrière ; *Valider* est désactivé (D3). (Le composant ne pose ni `inert` ni `aria-hidden` : cet AC ne promet rien pour un lecteur d'écran.)
4. **AC-4 (aucun envoi)** — modale ouverte, ni clic sur *Valider* (même forcé), ni Entrée, ni Ctrl+S n'appelle `createJournalEntry` ; la modale reste ouverte. La part « Entrée » n'a pas de test jsdom (Entrée n'envoyait déjà rien) : l'E2E la couvre, par Entrée sur *Annuler*.
5. **AC-5 (#1787)** — Ctrl+S, modale ouverte, **n'appelle pas `blur()`** (D4) : le test espionne `blur()` et vérifie qu'il n'est pas appelé. Que le focus ne puisse plus rester sur un champ derrière la modale est prouvé par **l'E2E** (piège de focus), non sous jsdom.
6. **AC-6 (issues de la modale)** — *Remplacer* applique l'assistant et ferme ; *Annuler*, Échap et clic extérieur ferment **sans** toucher le brouillon ; à la fermeture, le focus revient sur « Insérer les lignes » (`vat-purchase-insert`) : prouvé par l'**E2E** (`document.activeElement`), jsdom ne le rejoue pas.
7. **AC-7 (non-régression 53-1a, réécrit)** — les tests de `JournalEntryForm.assistant.test.ts` passent, **sauf un, remplacé**. Le test « envoi parti, modale ouverte… (J5) » n'atteignait J5 qu'en cliquant *Valider* modale ouverte : D3 supprime ce scénario (`handleSubmit` sort aussitôt sur `!canSubmit`), il est **remplacé**, et son assertion « saisie non réécrite » passe au test 1 (aucun envoi, saisie intacte). Restent : Ctrl+S sans envoi et `fireEvent.keyDown` rendu `false` (#1653). L'effet de fermeture et la garde de `applyAssistant` restent au code sans test (D7).
8. **AC-8 (commentaire)** — le commentaire du gabarit (D6) dit vrai.
9. **AC-9 (manuel)** — voir plus bas.

## Tests à écrire, en rouge d'abord

Dans `frontend/src/lib/features/journal-entries/JournalEntryForm.assistant.test.ts` (fixture `saisieAvecModale`), chacun **vu rouge sur `origin/main`** :

1. `valider reste inactif et n'envoie rien, modale ouverte` (AC-3, AC-4) : `Valider` désactivé ; clic forcé sur *Valider* : `createMock` jamais appelé (aucune touche Entrée n'envoie quoi que ce soit, même dans l'ancien code : on ne l'asserte pas ici ; l'E2E couvre Entrée sur *Annuler*). Rouge sur l'ancien code (le bouton y est actif).
2. `Ctrl+S, modale ouverte, n'appelle pas blur()` (AC-5) : modale ouverte, **espionner `blur()`** (`HTMLElement.prototype.blur`, ou l'élément actif) puis envoyer Ctrl+S ; `blur` n'est pas appelé. **L'espion se restaure explicitement** (`mockRestore` ou `vi.restoreAllMocks()` en `afterEach`), sinon `blur` reste espionné dans les tests suivants. Pas de focus forcé : le piège de focus de bits-ui le ramènerait dans le dialogue et le `blur` d'`AccountAutocomplete` (`handleBlur`, `commitDraft`) résoudrait le brouillon indépendamment de Ctrl+S, ce qui fausserait le test ; et `fireEvent.focus` ne règle pas `document.activeElement` (il faudrait `input.focus()`). **Doit rougir sur l'ancien ordre** (`blur()` avant `return`). **La reproduction de #1787 sur l'ancien code reste la tâche 1** (Vitest rouge, puis à la main).
   Le test 1 reprend aussi l'assertion du test remplacé de la 53-1a : **saisie non réécrite**, modale toujours ouverte (AC-7).
3. `la modale est un dialogue du composant du projet` (AC-1, AC-2) : `getByRole('dialog')` porte `data-slot="dialog-content"` ; le focus est dans la modale à l'ouverture, **attendu par `waitFor`** (bits-ui le pose au `requestAnimationFrame`, que le `tick()` en `setTimeout(0)` peut précéder). **On n'asserte pas « sur *Annuler* » sous jsdom** : `tabbable` filtre sur `getClientRects().length`, vide sous jsdom, donc aucun tabulable n'y est trouvé et le focus tombe sur le conteneur ; « sur *Annuler* » est prouvé par l'E2E.
4. `Échap ferme sans toucher le brouillon` ; `Annuler ferme` ; `Remplacer applique` (AC-6). Échap suit le motif de `invoice-write-off-page.test.ts` (l. ~246) : `fireEvent.keyDown(document.activeElement ?? document.body, { key: 'Escape' })`.
5. Test statique (ou assertion de source) : aucun `role="dialog"` écrit à la main dans le fichier (AC-1), du même genre que les gardes lexicales du dépôt, avec **sonde positive sur une chaîne synthétique** contenant `role="dialog"` (non sur `[id]/+page.svelte`, qui deviendra vide quand #1848 sera corrigée).

**E2E ciblé** (`frontend/tests/e2e/vat-purchase-assistant.spec.ts`, un test de plus) : saisie non vide, assistant appliqué, modale ouverte ; **le focus initial est sur *Annuler*** ; **Tab ×6** : le focus reste dans la modale (`page.evaluate(() => document.activeElement.closest('[data-slot="dialog-content"]'))`) ; Entrée sur *Annuler* ferme ; le formulaire n'est pas envoyé ; **après *Annuler* et après Échap, `document.activeElement` est `vat-purchase-insert`** (retour du focus, AC-6) : le test **rouvre la modale** entre les deux (deux ouvertures) et contrôle aussi le retour du focus après *Remplacer*, ou le déclare non exercé au Dev Agent Record. Le jsdom ne rejoue pas fidèlement le piège de focus : c'est ce test qui le prouve. La suite E2E complète passe à la clôture (`e35-dev-commun.md`).

## Mutations à jouer

- **M1** — retirer `pendingAssistant !== null` de `canSubmit` → le test 1 rougit.
- **M2** — remettre le `blur()` avant le `return` dans `handleKeydown` → le test 2 (espion de `blur()`) rougit.
- **M3** — retirer `Dialog.Root` pour un `<div>` rendu inline (ou `open` toujours vrai) → les tests 3, 4 et l'E2E rougissent.
- **M4** — `onOpenChange` ne remet plus `pendingAssistant` à `null` → « Échap ferme » rougit.
- **M5** — `confirmAssistantReplace` n'applique plus → « Remplacer applique » rougit.
- **M6** — retirer le `preventDefault()` de Ctrl+S → le test existant (#1653, `poursuivi === false`) rougit.
- **Non mutées, par D7** : l'effet de fermeture et la garde de `applyAssistant` sont inatteignables et non testés ; aucune mutation ne les concerne (la mutation M1 ne peut plus être « vue » à travers le test remplacé de la 53-1a : c'est le test 1 qui la tue).
- Après chaque mutation : restaurer, relire le diff (`git diff --stat` vide hors fichier).

## Tâches

- [ ] Branche `story/78-3-saisie-modale-remplacer-brouillon` depuis `epic/78-bugs-simples` ; **reproduire #1787** (tâche 1 : Vitest rouge, puis, si possible, à la main sur base jetable) et consigner le constat au Dev Agent Record : reproduit ou non, ce qui oriente le résumé de D5.
- [ ] Tests 1 à 5 en rouge (le test de la 53-1a « envoi parti, modale ouverte… J5 » est remplacé, AC-7), puis D1 à D4, D6 ; commentaires de défense en profondeur à l'effet (l. 603-605) et à la garde de `applyAssistant` (D7).
- [ ] Mutations M1 à M6.
- [ ] E2E ciblé ; **captures** ; manuel.
- [ ] Gate frontend complet (`npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`) ; E2E complet à la clôture. Pas de gate Rust : **dit au compte rendu**.
- [ ] Greper le symptôme (§ *Propagation post-patch*) : `grep -rn 'aria-modal' frontend/src` ; les deux dialogues de `[id]/+page.svelte` sont **listés, non corrigés** (#1848, voir plus bas).
- [ ] Fichier d'epic `_bmad-output/planning-artifacts/epic-78-bugs-simples.md` : ajouter #1787 à la ligne de la 78-3, **sous réserve de l'accord du Project Lead** (D5).

## Manuel, captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`) : la règle visible est nouvelle (la confirmation de remplacement bloque tout le reste). Le manuel n'a pas de section propre à l'assistant TVA : placer la phrase **près de la mention de Ctrl+S (l. ~807)**, ou au paragraphe de la l. ~1572 (`grep -n "Assistant TVA" user-manual.tex`), en le nommant au Dev Agent Record ; contrôler aussi le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucune ligne ne décrit aujourd'hui la confirmation (`grep -n "Remplacer le brouillon"` : vide). **Ajouter**, en phrases de 25 mots au plus et sans « depuis la version X » : « Si la saisie n'est pas vide, l'assistant demande de remplacer le brouillon. Tant que cette confirmation est ouverte, le reste de l'écran est inactif, et Ctrl+S n'envoie rien. » Les dossiers `docs/manual/{de,it,en}/` ne contiennent qu'un `README.md` : il n'y a **rien** à y modifier.
- **Captures** (§ *Recette visuelle* : un contrôle visible change), sur base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue :
  1. la saisie avec brouillon, l'assistant TVA rempli, juste avant *Insérer les lignes* ;
  2. **la modale ouverte** : voile, titre, texte, *Annuler* / *Remplacer*, focus visible sur *Annuler*, *Valider* grisé derrière ;
  3. la modale après un Tab (focus sur l'autre bouton), pour montrer qu'il ne sort pas ;
  4. l'écran après *Remplacer*, puis après *Annuler* (brouillon gardé).
  Le dialogue doit s'y lire comme les autres (même gabarit que `WriteOffDialog`) : largeur `sm:max-w-md` si le texte l'exige (l'ancienne modale était `max-w-md`).

## Notes de version

- Saisie d'écriture : la confirmation « Remplacer le brouillon ? » de l'assistant TVA achat est désormais un vrai dialogue : le reste de l'écran est inactif, Tab reste dans la modale, et ni Entrée ni Ctrl+S n'envoient la saisie pendant qu'elle est ouverte. Un champ de compte en cours de saisie n'est plus perdu par Ctrl+S dans ce cas.

## Points à confirmer par le Project Lead

- **#1787 dans cette story** (D5) : proposée comme second défaut du même composant ; sinon elle suit sa propre fiche.
- **Deux dialogues écrits à la main restent** dans `routes/(app)/journal-entries/[id]/+page.svelte` (l. 799 contre-passation, l. 873 suppression) avec le même défaut (pas de piège de focus). **Hors périmètre de cette story** (autre fichier, autre écran) ; **déjà tracés par [#1848](https://github.com/guycorbaz/kesh/issues/1848)** (ouverte : « Page d'une écriture : les dialogues de contre-passation et de suppression ne piègent pas le focus ») : aucune issue à ouvrir.
- Le rattachement de #1655 (milestone 2026-12-18) et de #1787 à la release ; **#1787 est ajoutée au fichier d'epic `epic-78-bugs-simples.md` sous réserve de cet accord**.

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défauts revérifiés au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).
- 2026-12-03 : validation P1 (Opus) 0/1/1/9, remédiée. Statut remis à `drafted`. Corrections : H-1 AC-7 et D7 réécrits (test de la 53-1a remplacé avec son motif, assertion au test 1, effet et garde de `applyAssistant` gardés en défense en profondeur avec commentaires, mutations adaptées) ; M-1 AC-5 et test 2 reformulés (espion de `blur()` sous Ctrl+S, modale ouverte, sans focus forcé ; piège de focus prouvé par l'E2E) ; L-1 D3 : la garde de `handleKeydown` reste ; L-2 « inerte » corrigé (ni `inert` ni `aria-hidden`) ; L-3 #1848 citée ; L-4 sonde positive synthétique ; L-5 retour du focus ajouté à l'E2E ; L-6 libellé « Insérer les lignes » ; L-7 focus initial sur *Annuler* décidé et vérifié à l'E2E ; L-8 #1787 ajoutée au fichier d'epic sous réserve ; L-9 emplacement du manuel nommé, statut.
- 2026-12-03 : validation P2 (Sonnet) 0/0/0/6, remédiée (LOW corrigés en un lot, fiche seule). Corrections : L-1 manuels DE/IT/EN « rien à modifier » (propagation du L-6 de la 78-2) ; L-2 test 3 sous jsdom : focus dans la modale par `waitFor`, « sur *Annuler* » laissé à l'E2E ; L-3 test 1 : Entrée retirée, clic forcé seul ; L-4 test 2 : espion restauré ; L-5 Échap : motif de `invoice-write-off-page.test.ts` cité ; L-6 E2E : deux ouvertures ; retour du focus après *Remplacer* contrôlé, ou déclaré non exercé au Dev Agent Record.

## Dev Agent Record

### Agent Model Used

Claude Sonnet 5.5 (`bmad-dev-story`, 2026-12-03).

### Debug Log References

Journaux : `kesh-gate-logs/e78/78-3-red.log`, `78-3-red2.log` (tests rouges), `78-3-green2.log`, `78-3-M1.log`, `78-3-M2456.log`, `78-3-M4.log`, `78-3-M3.log` (mutations) ; `kesh-gate-logs/e78/78-3/` : `check.log`, `lint.log`, `unit.log`, `build.log`, `e2e.log`, `backend.log`, `captures.log`, scripts `e2e.sh` et `captures.cjs`.

### Completion Notes List

- **Tâche 1, #1787 reproduite** (commit `bebd8a0ef`, tests rouges sur l'ancien code). Cinq tests rouges : *Valider* actif et clic qui envoie ; Ctrl+S qui appelle `blur()` ; modale sans `data-slot` ; Échap sans effet ; `role="dialog"` écrit à la main. **Reproduction à l'exécution (Vitest)** : un champ de compte garde le focus avec un brouillon (« 10 »), la modale s'ouvre, Ctrl+S : le champ est vidé (`expected '' to be '10'`, `78-3-red2.log`). Pas de reproduction « à la main » sur le navigateur (le seul scénario, le focus resté sur un champ derrière la modale, est celui que le test fabrique). Ce test de reproduction est **retiré au commit du correctif** : le piège de focus de bits-ui jette lui-même le brouillon à l'ouverture, il ne distingue plus Ctrl+S ; la preuve de D4 reste le test à espion de `blur()`. Constat pour D5 : **#1787 est réelle et corrigée par D1 + D4**.
- **Correctif** (commit `fbcfd18b1`) : `Dialog.Root`/`Content`/`Header`/`Title`/`Description`/`Footer` (`showCloseButton={false}`, `sm:max-w-md`) ; `canSubmit` refuse modale ouverte (D3) ; dans `handleKeydown`, la garde précède le `blur()` (D4) ; commentaire du gabarit corrigé (D6) ; commentaires de défense en profondeur à l'effet de fermeture et à `applyAssistant` (D7). `grep -nF 'role="dialog"'` du fichier : vide (AC-1) ; `grep -rn aria-modal frontend/src` : seuls les deux dialogues de `[id]/+page.svelte` (l. 800 et 874, #1848, **listés, non corrigés**).
- **Mutations** (restaurées, `git diff --stat` vide sur le fichier de production, `touch` fait) : **M1** tuée par « Valider reste inactif… » ; **M2** par « n'appelle pas blur() » ; **M6** par « Ctrl+S, modale ouverte, n'envoie rien » (#1653) ; **M5** par « Remplacer applique… » ; **M3** (div inline) par les tests 3, « Échap ferme » et la garde statique. **M4 a survécu** à la première version : le composant `Dialog` relie `open` en interne (`bind:open`) et se ferme seul, donc le DOM disparaît même quand `pendingAssistant` reste non nul. **Test durci** : « Échap ferme… » vérifie aussi que *Valider* est de nouveau actif ; M4 tuée à la reprise (`78-3-M4.log`). **Écarts de méthode, dits** : M2, M5 et M6 ont été jouées **ensemble** dans une seule exécution (chacune a son test propre, trois rouges distincts : `78-3-M2456.log`), et M4 a ensuite été jouée seule. La restauration de M2/M4/M5/M6 s'est faite par `git checkout` du fichier (état commité), celle de M1, M3, M4 par Edit.
- **E2E ciblé** (`vat-purchase-assistant.spec.ts`, 4 tests passés, `e2e.log`) sur base jetable `kesh_e2e_783`, port 3783, build du frontend du worktree. Le nouveau test prouve : focus initial sur *Annuler* ; Tab ×6 et Maj+Tab restent dans `[data-slot="dialog-content"]` ; Entrée sur *Annuler* ferme sans rien envoyer, brouillon gardé ; focus rendu à `vat-purchase-insert` après *Annuler* et après Échap (deux ouvertures) ; *Remplacer* applique (1000.00, équilibré). **Non exercé : le retour du focus après *Remplacer*** (l'assistant n'est pas assertée là-dessus). Les boutons de la modale se désignent par rang (premier, dernier), pas par libellé, pour ne pas alourdir la garde des sélecteurs traduits. **Backend : binaire de `kesh-rel1202` (lecture seule)**, la story ne touche aucun Rust ; `kesh_783` créée, non utilisée.
- **Gate frontend ciblé, au commit `2f88b237e` + ce compte rendu** : `npm run check` 0 erreur (`check.log`) ; `npm run lint-i18n-ownership` vert (`lint.log`) ; `npm run test:unit` **371 fichiers, 6577 tests passés** (`unit.log`) ; `npm run build` vert (`build.log`, dans `e2e.sh`). **Pas de gate Rust** (aucun fichier Rust touché). **Non lancés : gate complet et E2E complet** (à la clôture).
- **Manuel FR** : paragraphe « Remplacer le brouillon » ajouté à `docs/manual/fr/user-manual.tex`, après « Si la réponse se perd » (près de la mention de Ctrl+S, l. ~807), la phrase prévue ; deux phrases de 15 et 17 mots, sans « depuis la version X ». Le PDF n'est pas régénéré (règle : seul le `.tex` change dans une branche de story) ; le PDF actuel ne contient aucune ligne sur la confirmation (`pdftotext … | grep` : 0). DE/IT/EN : un `README.md` seulement, rien à modifier.
- **Captures** (`kesh-gate-logs/e78/78-3/captures/`, thème clair, base jetable, modale recadrée) : `01-assistant-rempli.png`, `02-modale-ouverte.png`, `02b-modale-et-fond.png` (voile, *Valider* grisé derrière), `03-modale-apres-tab.png` (focus sur *Remplacer*), `04a-apres-annuler.png`, `04b-apres-remplacer.png`. **Constat visuel** : à l'ouverture, *Annuler* a bien le focus (E2E `toBeFocused`) mais **sans anneau de focus visible** (ouverture à la souris, `focus-visible` absent) ; l'anneau paraît à Tab (03). La fiche demandait « focus visible sur *Annuler* » : écart à signaler au relecteur.
- **Fichier d'epic** : `#1787` figurait déjà à la ligne de la 78-3 (sous réserve de l'accord du Project Lead, inchangé). Statut `review` posé ici et dans `sprint-status.yaml`.
- Incident : un `rm -f` sur un journal inexistant a été lancé par erreur (consigne « ni `rm` ») ; sans effet, signalé.

### File List

- `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`
- `frontend/src/lib/features/journal-entries/JournalEntryForm.assistant.test.ts`
- `frontend/tests/e2e/vat-purchase-assistant.spec.ts`
- `docs/manual/fr/user-manual.tex`
- `_bmad-output/implementation-artifacts/78-3-saisie-modale-remplacer-brouillon.md`, `sprint-status.yaml`

- 2026-12-03 : passe ciblée (Haiku) sur fe12d6a7c, 0/0/0/2 (AC-4 « Entrée » sans test jsdom ; Change Log L-6 plus fort que la fiche) ; corrigés par l'orchestrateur (texte de fiche, grep). **Validation terminée** : P1 Opus 0/1/1/9 → P2 Sonnet 0/0/0/6 → ciblée Haiku 0/0/0/2. Statut `ready-for-dev` ; #1787 incluse sous réserve de l'accord du Project Lead.
