# Story 118-2 : la fenêtre d'un rappel ne se ferme pas pendant l'envoi (#2155)

Status: review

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

- **D1 — Trois propriétés sur `Dialog.Content`**, dans chacune des deux fenêtres, selon `submitting` : `escapeKeydownBehavior` et `interactOutsideBehavior` à `'ignore'`, `showCloseButton` à faux. **Écart déclaré à la charte (AC6, « Échap ferme »)** : il ne vaut que le temps de l'opération ; précédent, `McpSendDetail.svelte:386-389`.
- **D2 — La garde de la page reste**, en ceinture ; son commentaire est corrigé.
- **D3 — Pas de bouton « continuer en arrière-plan ».** Le client abandonne l'envoi après 90 s, le rappel manuel après 30 s (cas rares : § *Angles morts*).
- **D4 — Le refus s'annonce.** Le bloc d'erreur des deux fenêtres n'a ni `role` ni `data-testid` (`ReminderSendDialog.svelte:327`, `ManualReminderDialog.svelte:231`), contre la charte (AC7). Il reçoit `role="alert"`, et `reminder-send-error` ou `manual-reminder-error`, dont les tests ont besoin.

## Critères d'acceptation

1. **AC1 — pendant l'envoi**, ni Échap, ni un clic hors de la fenêtre ne la ferment, et la croix est absente. Vrai pour l'envoi d'un rappel et pour le rappel manuel.
2. **AC2 — refus après une tentative de fermeture.** Échap pendant l'envoi, puis 409 `REMINDER_AMOUNTS_CHANGED` : le message est visible dans la fenêtre, en `role="alert"`, la saisie intacte. De même pour le rappel manuel avec 422 `REMINDER_SENT_BEFORE_LAST`.
3. **AC3 — après le refus**, Échap, la croix et *Annuler* ferment de nouveau. Le bouton de la ligne, et celui d'une autre ligne, rouvrent la fenêtre, sans l'ancien message. Au clavier, Tab ramène dans la fenêtre : pendant l'envoi, celle du rappel par e-mail n'a plus aucun élément actif, et le focus peut en sortir. Vérifié à la recette.
4. **AC4 — hors envoi**, rien ne change : les trois fermetures marchent dès l'ouverture.
5. **AC5 — aucun texte neuf** : catalogues inchangés, `sitesTotal` inchangé.
6. **AC6 — manuel** : la règle y est écrite.

## Tâches

- [x] **T0** — Partir de la branche d'epic après la fusion de la 118-1. Relire les lignes citées.
- [x] **T1 — Tests rouges d'abord** (commit séparé). Fichier neuf `reminders-close-while-sending-page.test.ts`, à côté de la page. Échap se simule comme dans `invoices/[id]/invoice-dialogs-reopen-page.test.ts` (`fermerParEchap`) ; la réponse est tenue par une promesse différée.
- [x] **T2 — `ReminderSendDialog.svelte`** (`:196`) et **`ManualReminderDialog.svelte`** (`:150`) : les trois propriétés, et les deux attributs du bloc d'erreur (D4).
- [x] **T3 — Commentaires de la page** (`:479`, `:484`, `:500`, `:505`) : dire ce qui retient la fenêtre, et que `onOpenChange` ne le fait pas.
- [x] **T4 — E2E**, dans `reminders.spec.ts` : clic hors de la fenêtre et Échap pendant un envoi de rappel retardé, puis refus simulé.
- [x] **T5 — Manuel. T6 — Recette visuelle.**
- [ ] **T7 — Gates** (le ciblé est vert ; le complet et l'E2E complet restent à lancer par l'orchestrateur) : ciblé (`npm run check`, vitest de la page et de `features/reminders`), `textes_coherents` ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| Vitest `envoi : Échap pendant l'envoi ne ferme pas, le refus se lit` | AC1, AC2 | M1 : `escapeKeydownBehavior` retiré de `ReminderSendDialog` |
| Vitest `rappel manuel : Échap pendant l'enregistrement ne ferme pas, le refus se lit` | AC1, AC2 | M2 : le même, retiré de `ManualReminderDialog` |
| Vitest `la croix disparaît pendant l'opération et revient après le refus` (deux fenêtres) | AC1, AC3 | M3 et M4 : `showCloseButton` retiré ; M5 : posé à faux en permanence |
| Vitest `après le refus, Échap ferme et une autre ligne rouvre sans l'ancien message` (deux fenêtres) | AC3 | M6 : `'ignore'` en permanence |
| Vitest `hors envoi, Échap et la croix ferment` (deux fenêtres) | AC4 | M5, M6 |
| Vitest `le refus est annoncé` (deux fenêtres) | AC2 | M7 : `role="alert"` retiré |
| Playwright `clic hors de la fenêtre pendant l'envoi` (envoi d'un rappel) | AC1 | M8 : `interactOutsideBehavior` retiré de `ReminderSendDialog` |

Huit mutations. Le clic extérieur sur la fenêtre du rappel manuel n'a pas de test : même propriété, contrôlée à la relecture et à la recette.

Le clic extérieur se prouve en Playwright : la bibliothèque le lit par des événements de pointeur que jsdom rend mal. À confirmer à T1.

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Rappeler les débiteurs* (`sec:relances-user`), « Règles et limites », **à la suite de la puce R344** (`:1166`, le double clic), même puce, avec le premier marqueur `R` libre :

> Pendant l'envoi d'un rappel ou l'enregistrement d'un rappel manuel, la fenêtre ne se ferme pas~: elle attend la réponse, pour vous montrer un refus. Si elle attend encore après deux minutes, rechargez la page et vérifiez comme après une réponse perdue (ci-dessus) avant de recommencer.

Contrôle : PDF aplati, « la fenêtre ne se ferme pas ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-2/`), thème clair, base de démonstration jetable. Pour chacune des deux fenêtres : avant l'envoi (croix présente) ; pendant (croix absente, *Annuler* grisé, **un clic hors de la fenêtre ne la ferme pas**) ; après un refus (message, croix revenue). Puis, au clavier seul : Tab ramène dans la fenêtre, Échap la ferme.

## Modules, version, notes de version

**Un module** : les rappels (page et `features/reminders`). Release `c` pour cette story.

*Notes de version* : **Rappels** : la fenêtre d'envoi et celle du rappel manuel ne se ferment plus pendant l'opération. Auparavant, un refus pouvait rester invisible, et l'écran n'ouvrait plus aucun envoi avant un rechargement.

## Angles morts assumés

- **Quitter ou recharger la page** pendant l'envoi reste possible ; un refus est alors perdu.
- **L'attente peut dépasser le délai du client**, dans deux cas rares : le renouvellement de session après un 401 n'a pas de délai (`api-client.ts:118`), et la lecture du corps de la réponse n'en a plus. La fenêtre ne se ferme alors plus ; il reste à recharger la page. Rien n'est faussé.
- Pendant l'enregistrement d'un rappel manuel, ses champs restent modifiables ; ce qui est tapé alors n'est pas envoyé. Préexistant, sans effet sur ce qui s'enregistre.
- **Zone défilante de la fenêtre d'envoi** (revue P2, L1) : elle peut recevoir le focus au clavier, pour défiler ; elle porte alors le cadre de focus. Gardé : sans lui, on ne la ferait plus défiler au clavier pendant l'envoi.
- **Fenêtre du rappel manuel non bornée en hauteur** (revue P2, L3, ancien) : elle tient à 720 px, refus compris ; sous 650 px environ, le titre ou les boutons pourraient sortir de l'écran.

## Périmètre : les fenêtres de la facture sont hors de la story

Deux fenêtres de la fiche d'une facture ont la même garde sans effet (`invoices/[id]/+page.svelte:2486, 2501`). Elles sont hors de la story : choix de l'orchestrateur du 2026-12-26, non une décision du Project Lead.

- **Envoi par e-mail** (`SendEmailDialog`) : [#2271](https://github.com/guycorbaz/kesh/issues/2271), qui couvre la réponse perdue et la fermeture pendant l'envoi.
- **Suspension des rappels** (`DunningPauseDialog`) : **l'échec n'est pas caché**. `handleToggleError` l'annonce toujours par un toast, fenêtre ouverte ou fermée (`:1090-1123`). Reste un effet moindre : après un échec qui laisse la fenêtre ouverte (réseau, délai, 500), `pauseOpen` est resté vrai ; *Suspendre les rappels* n'ouvre plus rien jusqu'au rechargement, et le motif saisi est perdu. Suivi par [#2276](https://github.com/guycorbaz/kesh/issues/2276).

Aucune question ouverte.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Q1 retirée : les fenêtres de la facture vont à une issue à part (choix de l'orchestrateur). Aucun critère ne change.
- **2026-12-26 — Passe 1 (Fable 5.2, complète, sur `a6a96d030`) : 0/0/0/5, LOW corrigés en un lot.** L1 : attente non bornée, écrite aux angles morts. L2 : focus, AC3 et recette. L3 : D4, refus annoncé. L4 : ancien AC5 et sa mutation retirés, déjà couverts par la 118-1. L5 : écart à la charte déclaré. Aucun finding réfuté. Critères : 7 → 6. Mutations : 10 → 8. À contrôler avec la passe 2 de la 118-1.
- **2026-12-26 — Passe 2 (Opus 5.6, complète, contexte frais, sur `3816d5c6e`) : 0/0/0/2, corrigés en un lot.** L1 : clic hors de la fenêtre à la recette, pour les deux. L2 : #2271 portée ; la suspension des rappels relue au code. Aucun finding réfuté. Critères (6) et mutations (8) inchangés.
- **2026-12-26 — Validation terminée, `ready-for-dev`.** Deux passes, Fable 5.2 puis Opus 5.6. Tendance : 0/0/0/5 → 0/0/0/2. Aucun reclassement. Le dernier lot, du texte seul, est contrôlé au `grep`.
- **2026-12-26** — #2276 portée (suspension des rappels). Aucun critère ne change.

### Dev Agent Record (2026-12-26, Opus 5.6)

**Étape 0.** Prémisses relues sur la tête de la 118-1 : toutes tiennent. Les lignes de la page ont bougé avec la 118-1, non leur contenu. Lu notamment : `bits-ui`, `dialog.svelte` (`open = v; onOpenChange(v);`) ; `McpSendDetail.svelte:386-389` (le trio) ; `ReminderSendDialog.svelte:196, 327` et `ManualReminderDialog.svelte:150, 231`.

**Fait.** T1 à T6. Les deux fenêtres posent les trois propriétés selon `submitting` ; leur refus porte `role="alert"` et un `data-testid`. La garde de la page reste, commentaire corrigé. L'en-tête du test E2E « anti-double-submit » disait la fenêtre « non fermable », vérifiée par la seule revue : corrigé aussi.

**Écarts à la fiche.**

1. **Branche** : partie de la tête de la 118-1 en `review`, non de la branche d'epic après fusion (consigne de l'orchestrateur). Elle porte donc les commits de la 118-1.
2. **Manuel** : la règle est dans la puce R344, marqueur R1988 (R1985 à R1987 sont à la 118-1).

**Mutations** (11 jouées pour les huit de la fiche : M5, M6 et M7 sur chacune des deux fenêtres) : 11 rouges, aucune survivante. M8 jouée en Playwright, sur un build muté : le clic hors de la fenêtre la ferme. Fichiers restaurés, `git diff` contrôlé.

**Ce qui a tourné.** Rouge : Vitest de la page, 6 rouges sur 10 avant le code (les 4 verts sont les non-régressions d'AC3 et d'AC4) ; le test E2E est rouge sur le build de la 118-1. Vert : Vitest de `invoices/reminders`, `features/reminders`, `lib/shared` et `components/ui` (1320 tests) ; `npm run check` (0 erreur) ; `lint-i18n-ownership` ; `textes_coherents` 81/81 ; `npm run build` ; `reminders.spec.ts` 12/12 sur une base et des ports propres à la story.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet. Les PDF des manuels ne sont pas régénérés dans la branche.

**Clavier (AC3), relevé au navigateur.** Pendant l'envoi d'un rappel, le focus tombe sur la page, comme prévu ; après le refus, un Tab le ramène dans la fenêtre, et Échap la ferme. Dans la fenêtre du rappel manuel, il ne la quitte pas.

**Captures** (hors du dépôt, `kesh-gate-logs/s118-2/`, page `avant-apres.html`) : pour chaque fenêtre, l'état d'avant la story, puis avant, pendant (après un clic au dehors) et après un refus.

**Fichiers.** `frontend/src/lib/features/reminders/ReminderSendDialog.svelte`, `ManualReminderDialog.svelte`, `frontend/src/routes/(app)/invoices/reminders/+page.svelte` (commentaires), `reminders-close-while-sending-page.test.ts` (neuf), `frontend/tests/e2e/reminders.spec.ts`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`. Catalogues et `sitesTotal` inchangés (AC5).

- **2026-12-26 — Développement terminé, `review`** (Opus 5.6). Gate ciblé vert ; gate complet et E2E complet à lancer.
- **2026-12-26 — Revue de code P1 (Fable 5.2, complète, contexte frais, sur `7e779ddc1`) : 0/0/0/4, et deux défauts d'affichage anciens (V1, V2) ; remédiés en un lot** (Opus 5.6).
  - L6 : `role="alert"` sur les deux blocs d'erreur de saisie, avec test (rouge avant le correctif).
  - L7 : **prémisse infirmée au navigateur**. Tab, huit fois dans chaque sens pendant l'envoi, n'atteint jamais la page derrière la fenêtre, déjà avant ce lot ; aucun remède, une assertion Playwright le fige.
  - L8 : lu au code, le client abandonne un envoi après 90 s (`EMAIL_SEND_TIMEOUT_MS` : la fenêtre se ferme, l'avis de la 118-1 paraît) et un rappel manuel après 30 s (message dans la fenêtre). L'attente sans fin n'arrive que si le renouvellement de session (`doRefresh`, sans délai) ou la lecture du corps se bloque. R1988 dit donc quoi faire « après deux minutes ».
  - V1 : la fenêtre d'envoi est bornée à la hauteur de l'écran ; seuls ses champs défilent, le titre, la croix, le message et les boutons restent visibles. Assertion Playwright à 1280 × 720, rouge sur le build d'avant le lot.
  - V2 : le titre des deux fenêtres laisse sa place à la croix, et le numéro n'y est pas coupé. Contrôlé sur capture, sans test.
  - L9 noté, rien à faire.
  - Contrôles du lot : Vitest ciblé (1326 tests), `npm run check`, `lint-i18n-ownership`, `npm run build`, `textes_coherents` (81/81), `reminders.spec.ts` (12/12), manuel utilisateur compilé hors du dépôt. Ni gate complet, ni E2E complet.
- **2026-12-26 — Revue de code P2 (Sonnet 5.6, ciblée, sur `19aaa5c56`, avec la 118-1) : 0/0/0/3.** L1, L3 : angles morts écrits. L2 : R1988 renvoie à la règle de la réponse perdue (R1986) au lieu de l'abréger ; texte seul, contrôlé au `grep`. **Revue terminée**, deux passes (Fable, Sonnet), tendance 0/0/0/4 → 0/0/0/3. Restent le gate complet et l'E2E complet, communs aux deux stories.
