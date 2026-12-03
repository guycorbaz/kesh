# Story 78-3-saisie-modale-remplacer-brouillon : la modale « Remplacer le brouillon ? » devient un vrai dialogue (#1655, #1787)

Status: ready-for-dev

## Story

En tant que **comptable qui saisit une écriture avec l'assistant TVA achat**,
je veux que **la confirmation « Remplacer le brouillon ? » rende le reste de l'écran inerte et garde le clavier dans la modale**,
afin de ne jamais envoyer, ni perdre sans le vouloir, la saisie d'avant l'assistant pendant que la modale est ouverte.

- Issues : [#1655](https://github.com/guycorbaz/kesh/issues/1655) (**P3**, saisie d'écritures : usage réel) et [#1787](https://github.com/guycorbaz/kesh/issues/1787) (Ctrl+S dans la même modale : **second défaut du même composant**, voir D5). **Epic 78**, release visée v0.23.1 (milestone 2026-12-18 de #1655 : rattachement à confirmer par le Project Lead).
- **Aucune migration, aucun changement d'API, aucune clé i18n nouvelle** (les clés `vat-purchase-replace-*` et `journal-entry-form-cancel` sont réemployées).
- Modules touchés : frontend, `features/journal-entries` (`JournalEntryForm.svelte` et ses tests), un test E2E, manuel FR. Aucun epic de la release ne touche `JournalEntryForm.svelte`.

## Constat au code (2026-12-03, `origin/main` = v0.23.0, `fb291efc2`)

Les deux défauts existent encore. `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte` :

- **La modale est un `<div role="dialog" aria-modal="true">` écrit à la main** (l. 1485-1508, `{#if pendingAssistant}`), rendu **hors du `<fieldset>`** (fermé l. 1402). `aria-modal` n'y change rien en pratique : aucun piège de focus, aucun `inert`, aucun `autofocus`. Tab sort de la modale vers les champs et vers *Valider* (l. 1475), Entrée y est actif.
- **`canSubmit`** (l. 636-646) ne regarde pas `pendingAssistant` (l. 573) : `handleSubmit` (l. 676) envoie donc, modale ouverte, l'écriture d'avant l'assistant. L'effet de la l. 603-605 ne ferme la modale qu'à J2b (envoi parti) : le corps est parti, la modale se ferme après. Le commentaire du gabarit (l. 925-928) dit encore « UN `<fieldset disabled>` enveloppe tous les contrôles qui écrivent la saisie (… assistant TVA …) », ce que la confirmation, hors du fieldset, contredit.
- **#1787 : `handleKeydown`** (l. 895-907) fait `preventDefault()`, puis `blur()` de l'élément actif (l. 902), **puis** `if (pendingAssistant !== null) return;` (l. 904). Si le focus est resté sur un champ de compte derrière la modale (possible, puisque rien ne le retient), le `blur()` d'`AccountAutocomplete` **jette le brouillon du champ** (35-7). *Non constaté à l'exécution* par l'issue : la story le reproduit d'abord (tâche 1).
- **Le motif des autres dialogues du frontend** : 35 fichiers emploient `$lib/components/ui/dialog` (bits-ui : portail, piège de focus, Échap, rendu du reste inerte), par ex. `features/invoices/WriteOffDialog.svelte` (l. 118-127 : `<Dialog.Root {open} {onOpenChange}>` puis `<Dialog.Content …>`, `Dialog.Header`, `Dialog.Title`, `Dialog.Footer`), `SettleInvoiceDialog.svelte`, `SendEmailDialog.svelte`, `reconciliation/LinkSettlementModal.svelte`. Seuls **trois** endroits écrivent encore un `role="dialog"` à la main : cette modale, et deux dialogues de `routes/(app)/journal-entries/[id]/+page.svelte` (l. 799 contre-passation, l. 873 suppression), **hors périmètre** (voir « Points à confirmer »).
- **Tests existants** : `JournalEntryForm.assistant.test.ts` (53-1a) ouvre la modale par un stub d'assistant (`stub-vat-apply`) et vérifie `getByRole('dialog')`, Ctrl+S qui n'envoie rien, la fermeture à J5. E2E : `frontend/tests/e2e/vat-purchase-assistant.spec.ts` (trois tests, aucun n'ouvre la modale de remplacement).

## Décisions

- **D1 — Employer le composant de dialogue du projet.** Remplacer le `<div>` par `<Dialog.Root open={pendingAssistant !== null} onOpenChange={(v) => { if (!v) pendingAssistant = null; }}>` + `<Dialog.Content>` (`$lib/components/ui/dialog`), comme `WriteOffDialog`. Le piège de focus et le reste inerte viennent du composant, pas d'un second mécanisme maison. Titre par `Dialog.Title`, description par `Dialog.Description` (les `id` `vat-replace-title` / `-desc` disparaissent avec leurs `aria-*` manuels), pied par `Dialog.Footer`.
- **D2 — Échap et clic extérieur valent « Annuler »** (`pendingAssistant = null`, le brouillon est gardé) ; c'est sans danger. **`showCloseButton={false}`** : la modale a déjà *Annuler*, et la croix du composant porte un « Close » anglais en dur (#1727, story 78-5) qu'on n'introduit pas ici.
- **D3 — Défense en profondeur dans la logique.** `canSubmit` gagne `if (pendingAssistant !== null) return false;` : même si un jour un chemin contourne l'inertie, aucun envoi ne part, et *Valider* se grise derrière la modale. Cela remplace la garde ponctuelle de `handleKeydown`.
- **D4 — Ctrl+S : la garde précède le `blur()`.** Dans `handleKeydown`, le `return` sur `pendingAssistant !== null` passe **avant** `blur()` (c'est le remède que propose #1787) ; `preventDefault()` reste en tête, pour que le navigateur n'enregistre pas la page (acquis de #1653, test existant).
- **D5 — #1787 dans la même story.** Elle vise le **même composant, la même modale, le même fichier** ; la correction de D1 retire la cause (le focus ne peut plus rester derrière la modale) et D4 la ferme en dessous. **Proposition au Project Lead** : la garder dans cette story (le code est vraiment partagé) plutôt que d'ouvrir une seconde fiche. Si l'arbitrage est « une issue, une story », #1787 sort et se ferme avec la preuve de D1 + D4 dans une story de solde.
- **D6 — Le commentaire du gabarit (l. 925-928) est corrigé** : le fieldset enveloppe les contrôles qui écrivent la saisie ; la confirmation de remplacement est un dialogue à part, inerte par le composant. Retirer « assistant TVA » de la liste si l'assistant reste dans le fieldset, le dire exactement.
- **D7 — Rien d'autre ne change** : le texte de la modale, ses clés, le comportement « Remplacer » (`confirmAssistantReplace`), l'effet de fermeture à J2a/J2b/J3/J5/J6 (l. 603-605) et la garde de `applyAssistant` (l. 577-581) restent tels quels. Pas de refonte des deux dialogues de `[id]/+page.svelte`.

## Critères d'acceptation

1. **AC-1** — La confirmation est rendue par `Dialog.Root`/`Dialog.Content` ; plus de `role="dialog"` écrit à la main dans `JournalEntryForm.svelte` (`grep -nF 'role="dialog"' JournalEntryForm.svelte` vide).
2. **AC-2 (focus)** — modale ouverte, Tab et Maj+Tab **bouclent dans la modale** (*Annuler*, *Remplacer*) ; aucun champ, ni *Valider*, ni *Annuler* du formulaire ne reçoit le focus. À l'ouverture, le focus entre dans la modale.
3. **AC-3 (inerte)** — modale ouverte, le reste de l'écran est inerte pour le clavier et la souris : Entrée n'actionne rien derrière ; *Valider* est désactivé (D3).
4. **AC-4 (aucun envoi)** — modale ouverte, ni clic sur *Valider* (même forcé), ni Entrée, ni Ctrl+S n'appelle `createJournalEntry` ; la modale reste ouverte.
5. **AC-5 (#1787)** — le focus ne peut plus rester sur un champ de compte derrière la modale ; et, même avec un focus forcé sur un tel champ, Ctrl+S ne fait **pas** de `blur()` : le brouillon de compte tapé est conservé.
6. **AC-6 (issues de la modale)** — *Remplacer* applique l'assistant et ferme ; *Annuler*, Échap et clic extérieur ferment **sans** toucher le brouillon ; le focus revient sur un élément du formulaire (celui du bouton de l'assistant) à la fermeture.
7. **AC-7 (non-régression 53-1a)** — les tests de `JournalEntryForm.assistant.test.ts` passent : Ctrl+S sans envoi et `fireEvent.keyDown` rendu `false` (#1653), fermeture de la modale et saisie non réécrite à J5.
8. **AC-8 (commentaire)** — le commentaire du gabarit (D6) dit vrai.
9. **AC-9 (manuel)** — voir plus bas.

## Tests à écrire, en rouge d'abord

Dans `frontend/src/lib/features/journal-entries/JournalEntryForm.assistant.test.ts` (fixture `saisieAvecModale`), chacun **vu rouge sur `origin/main`** :

1. `valider reste inactif et n'envoie rien, modale ouverte` (AC-3, AC-4) : `Valider` désactivé ; clic forcé et Entrée : `createMock` jamais appelé. Rouge sur l'ancien code (le bouton y est actif).
2. `Ctrl+S, focus sur un champ de compte derrière la modale : le brouillon du champ est conservé` (AC-5) : taper un numéro partiel dans un champ de compte, forcer le focus dessus, ouvrir la modale, `keyDown` Ctrl+S ; la valeur du champ est intacte. **Doit rougir sur l'ancien ordre** (`blur()` avant `return`), c'est la demande de #1787.
3. `la modale est un dialogue du composant du projet` (AC-1, AC-2) : `getByRole('dialog')` porte `data-slot="dialog-content"` ; le focus est dans la modale à l'ouverture.
4. `Échap ferme sans toucher le brouillon` ; `Annuler ferme` ; `Remplacer applique` (AC-6).
5. Test statique (ou assertion de source) : aucun `role="dialog"` écrit à la main dans le fichier (AC-1), du même genre que les gardes lexicales du dépôt, avec sonde positive sur un fichier qui en contient (`[id]/+page.svelte` aujourd'hui).

**E2E ciblé** (`frontend/tests/e2e/vat-purchase-assistant.spec.ts`, un test de plus) : saisie non vide, assistant appliqué, modale ouverte ; **Tab ×6** : le focus reste dans la modale (`page.evaluate(() => document.activeElement.closest('[data-slot="dialog-content"]'))`) ; Entrée sur *Annuler* ferme ; le formulaire n'est pas envoyé. Le jsdom ne rejoue pas fidèlement le piège de focus : c'est ce test qui le prouve. La suite E2E complète passe à la clôture (`e35-dev-commun.md`).

## Mutations à jouer

- **M1** — retirer `pendingAssistant !== null` de `canSubmit` → le test 1 rougit.
- **M2** — remettre le `blur()` avant le `return` dans `handleKeydown` → le test 2 rougit.
- **M3** — retirer `Dialog.Root` pour un `<div>` rendu inline (ou `open` toujours vrai) → les tests 3, 4 et l'E2E rougissent.
- **M4** — `onOpenChange` ne remet plus `pendingAssistant` à `null` → « Échap ferme » rougit.
- **M5** — `confirmAssistantReplace` n'applique plus → « Remplacer applique » rougit.
- **M6** — retirer le `preventDefault()` de Ctrl+S → le test existant (#1653, `poursuivi === false`) rougit.
- Après chaque mutation : restaurer, relire le diff (`git diff --stat` vide hors fichier).

## Tâches

- [ ] Branche `story/78-3-saisie-modale-remplacer-brouillon` depuis `epic/78-bugs-simples` ; **reproduire #1787** (tâche 1 : Vitest rouge, puis, si possible, à la main sur base jetable) et consigner le constat au Dev Agent Record : reproduit ou non, ce qui oriente le résumé de D5.
- [ ] Tests 1 à 5 en rouge, puis D1 à D4, D6.
- [ ] Mutations M1 à M6.
- [ ] E2E ciblé ; **captures** ; manuel.
- [ ] Gate frontend complet (`npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`) ; E2E complet à la clôture. Pas de gate Rust : **dit au compte rendu**.
- [ ] Greper le symptôme (§ *Propagation post-patch*) : `grep -rn 'aria-modal' frontend/src` ; les deux dialogues de `[id]/+page.svelte` sont **listés, non corrigés** (voir plus bas).

## Manuel, captures

- **Manuel FR** (`docs/manual/fr/user-manual.tex`) : la règle visible est nouvelle (la confirmation de remplacement bloque tout le reste). Chercher d'abord la section de l'*Assistant TVA achat* (`grep -n "Assistant TVA" user-manual.tex`, l. 1572 en est un passage) et le PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : aucune ligne ne décrit aujourd'hui la confirmation (`grep -n "Remplacer le brouillon"` : vide). **Ajouter**, en phrases de 25 mots au plus et sans « depuis la version X » : « Si la saisie n'est pas vide, l'assistant demande de remplacer le brouillon. Tant que cette confirmation est ouverte, le reste de l'écran est inactif, et Ctrl+S n'envoie rien. » Les autres langues sont tenues par la release.
- **Captures** (§ *Recette visuelle* : un contrôle visible change), sur base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/`), jointes au Dev Agent Record et au prompt de la revue :
  1. la saisie avec brouillon, l'assistant TVA rempli, juste avant *Appliquer* ;
  2. **la modale ouverte** : voile, titre, texte, *Annuler* / *Remplacer*, focus visible sur le premier bouton, *Valider* grisé derrière ;
  3. la modale après un Tab (focus sur l'autre bouton), pour montrer qu'il ne sort pas ;
  4. l'écran après *Remplacer*, puis après *Annuler* (brouillon gardé).
  Le dialogue doit s'y lire comme les autres (même gabarit que `WriteOffDialog`) : largeur `sm:max-w-md` si le texte l'exige (l'ancienne modale était `max-w-md`).

## Notes de version

- Saisie d'écriture : la confirmation « Remplacer le brouillon ? » de l'assistant TVA achat est désormais un vrai dialogue : le reste de l'écran est inerte, Tab reste dans la modale, et ni Entrée ni Ctrl+S n'envoient la saisie pendant qu'elle est ouverte. Un champ de compte en cours de saisie n'est plus perdu par Ctrl+S dans ce cas.

## Points à confirmer par le Project Lead

- **#1787 dans cette story** (D5) : proposée comme second défaut du même composant ; sinon elle suit sa propre fiche.
- **Deux dialogues écrits à la main restent** dans `routes/(app)/journal-entries/[id]/+page.svelte` (l. 799 contre-passation, l. 873 suppression) avec le même défaut d'inertie. **Hors périmètre de cette story** (autre fichier, autre écran) ; **à tracer en issue** (une issue par problème), après recherche d'un doublon (`gh issue list --state all`), par l'orchestrateur : l'agent qui rédige cette fiche n'écrit rien sur GitHub.
- Le rattachement de #1655 (milestone 2026-12-18) et de #1787 à la release.

## Change Log

- 2026-12-03 : fiche créée (`bmad-create-story`), défauts revérifiés au code de `origin/main` (v0.23.0). Validation à lancer (§ *Review Iteration Rule*).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
