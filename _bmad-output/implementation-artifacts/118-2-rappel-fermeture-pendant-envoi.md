# Story 118-2 : la fenêtre d'un rappel ne se ferme pas pendant l'envoi (#2155)

Status: drafted

*Epic 118, story 118-2 ; issue [#2155](https://github.com/guycorbaz/kesh/issues/2155) (`bug`, **P2** : reclassée de P3 par le Project Lead le 2026-12-26 ; v0.31.0). **Sans migration, sans changement de l'API, sans code serveur.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui envoie ou enregistre un rappel,
je veux que la fenêtre reste ouverte jusqu'à la réponse,
afin de lire un refus, et de pouvoir recommencer sans recharger la page.

## Ordre : après la 118-1

Les deux stories touchent la même page et ses tests. **Elles se suivent, 118-1 d'abord.** La 118-1 simplifie celle-ci : une issue inconnue ferme alors la fenêtre elle-même et s'annonce dans la page, même si l'utilisateur l'avait fermée. Il ne reste ici que les **refus certains**, qui s'affichent dans la fenêtre. Le code tient en trois propriétés par fenêtre.

Elles restent deux stories : une issue chacune, et l'une ne corrige pas l'autre.

## Prémisses vérifiées au code

Abréviation : **page** = `frontend/src/routes/(app)/invoices/reminders/+page.svelte`.

1. **La fenêtre se ferme pendant l'envoi.** La page croit l'empêcher : `if (!o && sendingUnit) return;` (`:484`), et de même pour le rappel manuel (`:505`). Son commentaire dit « non fermable en vol » (`:479`). **C'est faux** : la bibliothèque ferme la fenêtre (`open = v`) **avant** d'appeler `onOpenChange` (`bits-ui`, `dialog.svelte`). Refuser dans `onOpenChange` ne la retient pas. Aucune des deux fenêtres n'emploie `escapeKeydownBehavior`, `interactOutsideBehavior` ni `showCloseButton`. **Prémisse de l'issue exacte.**
2. **Le refus reste invisible.** `sendOpen` est resté vrai ; le message est posé dans une fenêtre fermée. Exact.
3. **Le bouton ne rouvre plus rien.** `openSend` pose `sendOpen = true` alors qu'il l'est déjà : aucun changement, aucune ouverture. **L'issue sous-estime l'effet** : elle parle du bouton « de la ligne ». La fenêtre est unique pour la page : c'est l'envoi de **toutes** les lignes qui est mort jusqu'au rechargement. Il en va de même du rappel manuel, avec `manualOpen`.
4. **Un envoi réussi n'est pas touché** : `sendOpen` repasse à faux.
5. **Le modèle** : `features/mcp-sends/McpSendDetail.svelte:386-389`. Le même trio sert dans d'autres fenêtres (`WriteOffDialog`, `VatCodeDialog`, `AccountFreezeDialog`…).
6. *Annuler* est déjà inactif pendant l'envoi, dans les deux fenêtres. Exact.

## Décisions de conception

- **D1 — Trois propriétés sur `Dialog.Content`**, dans chacune des deux fenêtres, selon `submitting` : `escapeKeydownBehavior` et `interactOutsideBehavior` à `'ignore'`, `showCloseButton` à faux. Rien d'autre.
- **D2 — La garde de la page reste**, en ceinture ; son commentaire est corrigé.
- **D3 — Pas de bouton « continuer en arrière-plan ».** L'attente est bornée : 90 s pour l'envoi, 30 s pour le rappel manuel (délais du client).

## Critères d'acceptation

1. **AC1 — pendant l'envoi**, ni Échap, ni un clic hors de la fenêtre ne la ferment, et la croix est absente. Vrai pour l'envoi d'un rappel et pour le rappel manuel.
2. **AC2 — refus après une tentative de fermeture.** Échap pendant l'envoi, puis 409 `REMINDER_AMOUNTS_CHANGED` : le message est visible dans la fenêtre, la saisie intacte. De même pour le rappel manuel avec 422 `REMINDER_SENT_BEFORE_LAST`.
3. **AC3 — après le refus**, Échap, la croix et *Annuler* ferment de nouveau. Le bouton de la ligne, et celui d'une autre ligne, rouvrent la fenêtre, sans l'ancien message.
4. **AC4 — hors envoi**, rien ne change : les trois fermetures marchent dès l'ouverture.
5. **AC5 — avec la 118-1** : Échap pendant l'envoi, puis `TIMEOUT` : la fenêtre se ferme et l'avis `reminders-outcome-unknown` s'affiche.
6. **AC6 — aucun texte neuf** : catalogues inchangés, `sitesTotal` inchangé.
7. **AC7 — manuel** : la règle y est écrite.

## Tâches

- [ ] **T0** — Partir de la branche d'epic après la fusion de la 118-1. Relire les lignes citées.
- [ ] **T1 — Tests rouges d'abord** (commit séparé). Fichier neuf `reminders-close-while-sending-page.test.ts`, à côté de la page. Échap se simule comme dans `invoices/[id]/invoice-dialogs-reopen-page.test.ts` (`fermerParEchap`) ; la réponse est tenue par une promesse différée.
- [ ] **T2 — `ReminderSendDialog.svelte`** (`:196`) et **`ManualReminderDialog.svelte`** (`:150`) : les trois propriétés.
- [ ] **T3 — Commentaires de la page** (`:479`, `:484`, `:500`, `:505`) : dire ce qui retient la fenêtre, et que `onOpenChange` ne le fait pas.
- [ ] **T4 — E2E**, dans `reminders.spec.ts` : clic hors de la fenêtre et Échap pendant un envoi retardé, puis refus simulé.
- [ ] **T5 — Manuel. T6 — Recette visuelle.**
- [ ] **T7 — Gates** : ciblé (`npm run check`, vitest de la page et de `features/reminders`), `textes_coherents` ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| Vitest `envoi : Échap pendant l'envoi ne ferme pas, le refus se lit` | AC1, AC2 | M1 : `escapeKeydownBehavior` retiré de `ReminderSendDialog` |
| Vitest `rappel manuel : Échap pendant l'enregistrement ne ferme pas, le refus se lit` | AC1, AC2 | M2 : le même, retiré de `ManualReminderDialog` |
| Vitest `la croix disparaît pendant l'opération et revient après le refus` (deux fenêtres) | AC1, AC3 | M3 et M4 : `showCloseButton` retiré ; M5 : posé à faux en permanence |
| Vitest `après le refus, Échap ferme et une autre ligne rouvre sans l'ancien message` (deux fenêtres) | AC3 | M6 : `'ignore'` en permanence |
| Vitest `hors envoi, Échap et la croix ferment` (deux fenêtres) | AC4 | M5, M6 ; M7 : condition inversée |
| Vitest `Échap puis délai dépassé : l'avis s'affiche` | AC5 | M8 : `sendOpen = false` retiré de la branche de la 118-1 |
| Playwright `clic hors de la fenêtre pendant l'envoi` (deux fenêtres) | AC1 | M9 et M10 : `interactOutsideBehavior` retiré |

Le clic extérieur se prouve en Playwright : la bibliothèque le lit par des événements de pointeur que jsdom rend mal. À confirmer à T1.

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Rappeler les débiteurs* (`sec:relances-user`), « Règles et limites », **à la suite de la puce R344** (`:1166`, le double clic), même puce, avec le premier marqueur `R` libre :

> Pendant l'envoi d'un rappel ou l'enregistrement d'un rappel manuel, la fenêtre ne se ferme pas~: elle attend la réponse, pour vous montrer un refus.

Contrôle : PDF aplati, « la fenêtre ne se ferme pas ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-2/`), thème clair, base de démonstration jetable. Pour chacune des deux fenêtres : avant l'envoi (croix présente) ; pendant (croix absente, *Annuler* grisé) ; après un refus (message, croix revenue).

## Modules, version, notes de version

**Un module** : les rappels (page et `features/reminders`). Release `c` pour cette story.

*Notes de version* : **Rappels** : la fenêtre d'envoi et celle du rappel manuel ne se ferment plus pendant l'opération. Auparavant, un refus pouvait rester invisible, et l'écran n'ouvrait plus aucun envoi avant un rechargement.

## Angles morts assumés

- **Quitter ou recharger la page** pendant l'envoi reste possible ; un refus est alors perdu.
- **Une attente longue** retient la fenêtre jusqu'à 90 secondes.
- Pendant l'enregistrement d'un rappel manuel, ses champs restent modifiables ; ce qui est tapé alors n'est pas envoyé. Préexistant, sans effet sur ce qui s'enregistre.

## Périmètre : les fenêtres de la facture sont hors de la story

L'envoi par e-mail (`SendEmailDialog`) et la suspension des rappels (`DunningPauseDialog`) ont la même garde sans effet (`invoices/[id]/+page.svelte:2486, 2501`). **Elles vont à une issue à part** : choix de l'orchestrateur du 2026-12-26, non une décision du Project Lead. L'issue reste à ouvrir, par l'orchestrateur.

Aucune question ouverte.

## Défauts voisins, hors périmètre

- Les deux fenêtres ci-dessus. Pour l'envoi d'une facture, le commentaire de la page dit lui aussi que la fenêtre n'est pas fermable, et il se trompe.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Q1 retirée : les fenêtres de la facture vont à une issue à part (choix de l'orchestrateur). Aucun critère ne change.
