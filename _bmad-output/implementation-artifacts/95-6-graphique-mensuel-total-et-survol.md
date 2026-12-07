# Story 95-6-graphique-mensuel-total-et-survol : le graphique mensuel dit le total de l'exercice et montre le mois qu'on vise

Status: drafted

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/95-6-graphique-mensuel-total-et-survol`, **après l'entrée de la 95-5** dans la branche d'epic). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issues : **#1273** (total de l'exercice à droite du graphique, P4, décisions de Guy du 2026-11-18 lues dans l'issue) et **#1155** (montant et mise en évidence au survol, P4) ; milestone v0.26.0 ; #1273 porte deux commentaires de renvoi (#1155, puis #9, #164, #197), #1155 un renvoi (#1156, #1273). Aucune migration, **aucun changement de l'API** : frontend seulement.*

## Story

En tant que personne qui lit les revenus et les dépenses de l'exercice sur l'accueil, je veux **le total de l'exercice écrit à droite du graphique mensuel**, sans avoir à additionner les barres, et **voir le montant d'une barre et la barre mise en évidence quand je la vise** (souris, clavier), pour lire un chiffre exact sans ouvrir le tableau.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (v0.25.0) le 2026-12-07 :

- **#1273 : non.** `MonthlyBarsCard.svelte` ne porte aucun total à droite : le seul total de l'exercice écrit à l'écran est « Total des dépenses » au centre de l'anneau (`ExpensePieCard.svelte:46`, `totalAmount`) ; les totaux des revenus et des dépenses n'entrent que dans la description du graphique pour les lecteurs d'écran (`MonthlyBarsCard.svelte:81-94`, `desc`).
- **#1155 : en partie, par l'infobulle native.** Chaque mois est un `<g class="mark">` qui porte un `<title>` « { mois } : revenus { … }, dépenses { … } » (`MonthlyBarsCard.svelte:103-114`, clé `homepage-charts-month-mark-title`) : le navigateur l'affiche au survol à la souris, **après un délai, sans mise en forme, jamais au doigt ni au clavier**. La mise en évidence se limite à un fond de zone (`.mark:hover .hit { fill: var(--color-surface-alt) }`, l. 186-188). Aucun montant n'est écrit dans la page au survol, aucune barre n'est accentuée. Ce que l'issue demande de plus : un montant **visible tout de suite**, une **barre mise en évidence**, et (cette fiche) le clavier et le tactile.

## Ce qui se lit au code

1. **Les totaux sont déjà servis.** `HomepageSummary.total_revenues` et `total_expenses` (`crates/kesh-report/src/homepage_summary.rs:115-116`) sont **la somme des mois affichés** (l. 225-226) ; ils égalent le compte de résultat de l'exercice (invariant C-e332-10) ; le front les reçoit en chaînes décimales (`homepage-summary.api.ts:44-45`, `totalRevenues`, `totalExpenses`) et les formate par `chartAmount` (`homepage-charts.ts:276`, deux décimales, quatre pour une fraction de centime). Rien à demander à l'API.
2. **Le dessin des barres** : `monthlyBars` (`homepage-charts.ts:139`) calcule une échelle commune à tous les mois, couvrant la plus grande valeur de chaque signe, avec une ligne du zéro ; les valeurs négatives (un avoir dépasse les revenus du mois : les montants sont **signés**) descendent sous la ligne du zéro. Les barres d'un mois sont `revenue` (vert, à gauche) et `expense` (rouge, à droite) ; `BAR_REVENUE`, `BAR_EXPENSE` (`homepage-charts.ts:31-33`) portent les couleurs ; la position, la légende et **les valeurs au survol** portent ce que la couleur ne porte pas (rouge et vert se confondent en vision des couleurs : commentaire de tête, `homepage-charts.ts:17-22`).
3. **La carte** : `<div class="rounded-lg … {wide ? 'lg:col-span-2' : ''}">` (`MonthlyBarsCard.svelte:50-54`) ; titre, nom de l'exercice, légende (l. 55-66), `<svg role="img">` borné par `max-w-3xl` (ou `wide max-w-[1200px]` au-delà de douze mois, `FULL_WIDTH_ABOVE_MONTHS`, `homepage-charts.ts:54`), message « Aucun mouvement net… » (l. 138-140), `<details>` « Détail par mois » et son tableau (l. 143-168). Les deux cartes sont dans une grille `lg:grid-cols-2` (`HomepageCharts.svelte`). « Écran étroit » = fenêtre sous 1024 px (`lg:`) ; la page ne descend pas sous 1280 px (`(app)/+layout.svelte:316`).
4. **Le clavier et le tactile** : l'image n'offre **aucun arrêt de tabulation** (décision C-e332-16, commentaire en tête du composant) ; le clavier passe par les liens du tableau (`data-testid="homepage-chart-month-link"`), derrière « Détail par mois ». Le clic sur le dessin est un seul écouteur `onclick` (`followMark`, `homepage-charts.ts:267`) qui ouvre `/journal-entries?dateFrom=…&dateTo=…` pour le mois (`monthHref`, l. 252) : **au doigt, un toucher ouvre donc tout de suite les écritures du mois**, sans que le montant se lise.
5. **Les tests qui tiennent la forme actuelle** : `HomepageCharts.test.ts` (marques, `<title>`, tableau), `frontend/tests/e2e/homepage-charts.spec.ts` (scénarios 1 à 6, clic souris sur un mois, clavier par le tableau, axe).
6. **Dépendance à la 95-5** : le total est celui de **l'exercice affiché** (décision du 2026-11-18) ; la carte lit `summary` tel que la page le lui donne, donc le total suit le choix de l'exercice sans rien de plus, **à condition que la 95-5 soit entrée** (même carte, même chemin de chargement).

## Décisions et questions

### Décisions prises (Guy, 2026-11-18, issue #1273)

- **D-a** **Période** : les totaux de l'**exercice affiché**, non l'année civile.
- **D-b** **Échelle** : le résumé a **sa propre échelle**, séparée du graphique par un **trait** ; le **montant est écrit au-dessus de chaque colonne**.
- **D-c** **Contenu** : **seulement les deux montants** (revenus en vert, dépenses en rouge, couleurs et légende du graphique) ; ni résultat ni différence.
- **D-d** **Écran étroit** : le résumé passe **sous** le graphique.
- **D-e (#1155)** Au survol d'une colonne : afficher le **montant** et **mettre la colonne en évidence**.

### Choix de l'orchestrateur du 2026-12-07 (soumis à Guy, non décidés par lui)

- **C-1** **« Colonne » veut dire une barre** (l'issue #1273 emploie le mot ainsi : « deux colonnes, verte et rouge »). Le survol montre le **montant de cette barre** et **la met en évidence** ; le clic sur la barre ouvre toujours les écritures du mois (zone de clic inchangée).
- **C-2** **Le toucher ne change pas** : un toucher ouvre les écritures du mois, comme aujourd'hui ; au doigt, les montants se lisent dans le tableau « Détail par mois ». Pas de double toucher. Écrit au manuel.
- **C-3** Le montant du survol s'écrit sur **une ligne à hauteur réservée** sous la légende (« mars 2026 · revenus 1'200.00 »), sans nouveau texte au-delà d'un gabarit de ligne ; l'infobulle native du `<title>` du mois reste (nom accessible), d'où une **double infobulle possible** à la souris (angle mort, manuel).
- **C-4** **Clavier** : l'image reste sans arrêt (C-e332-16). Le focus d'un lien de mois du tableau « Détail par mois » met en évidence **les deux barres du mois** et écrit ses deux montants ; la perte du focus l'efface. Jugé simple (même état que le survol, une valeur `barre = les deux`). **Si le développement s'y révèle plus lourd, ce point passe en angle mort** et le tableau seul porte le clavier.
- **C-5** **Pas de pied « Total de l'exercice »** au tableau : non demandé, et il n'est pas nécessaire comme équivalent accessible : le résumé du total est une image nommée qui **porte les deux montants dans son nom accessible** (AC8), comme le graphique mensuel les porte déjà dans sa description.
- **C-6** Total négatif (un avoir dépasse les revenus) : colonne sous la ligne du zéro, montant écrit du côté de sa colonne ; tout à zéro : deux `0.00`, aucune colonne.

### Questions à Guy

Aucune question propre à la fiche ne reste ouverte : les choix C-1 à C-5 lui sont soumis avec la fiche.

## Critères d'acceptation

**Total de l'exercice (#1273)**
1. **AC1** À partir de 1024 px de fenêtre, le graphique mensuel porte à sa **droite** un résumé de deux colonnes : revenus (vert, `BAR_REVENUE`) à gauche, dépenses (rouge, `BAR_EXPENSE`) à droite, avec la légende existante, unique.
2. **AC2** Chaque colonne porte au-dessus d'elle son montant au format suisse (`chartAmount`) : `totalRevenues` et `totalExpenses` de l'exercice **affiché** ; ces deux montants seulement.
3. **AC3** Échelle propre au résumé : hauteurs proportionnelles à la plus grande des deux valeurs absolues, sans rapport avec l'échelle des barres mensuelles ; un trait vertical le sépare du graphique (fonction pure testée : la plus grande colonne à hauteur pleine, l'autre au prorata, aucun quotient par zéro).
4. **AC4** Les deux montants égalent la somme des barres mensuelles affichées (somme `Big` de `months[].revenues` et `.expenses`) et le total des dépenses de l'anneau : jeu à plusieurs mois, avec un avoir et un mois à zéro.
5. **AC5** Sous 1024 px de fenêtre, le résumé se place **sous** le graphique, séparé par un trait horizontal (E2E, positions à 1440 et 900 px).
6. **AC6** Cas limites (C-6) : total négatif ; tout à zéro ; un seul mois ; plus de douze mois (carte pleine largeur, résumé toujours à droite) ; fraction de centime à quatre décimales.
7. **AC7** Quand l'exercice affiché change (95-5), le résumé change avec lui (Vitest : deux `summary` successifs).
8. **AC8** Le résumé a un nom accessible qui porte l'exercice et les deux montants ; `axe-core` sans violation.

**Survol et clavier (#1155)**
9. **AC9** À la souris, viser une barre la **met en évidence** (les autres barres s'estompent ou celle-ci s'accentue ; forme fixée au développement, montrée en capture, couleurs de la légende inchangées) et écrit **le montant de cette barre** sous la légende (C-3) ; quitter la barre efface les deux. Un clic sur la barre ouvre toujours les écritures du mois.
10. **AC10** Au clavier (C-4), le focus d'un lien de mois du tableau produit la mise en évidence des deux barres du mois et l'écriture de ses deux montants ; la perte du focus l'efface. L'image n'offre toujours aucun arrêt de tabulation.
11. **AC11** **Le toucher est inchangé** (C-2) : un toucher sur un mois ouvre ses écritures (E2E `hasTouch`, un toucher).
12. **AC12** Rien n'est mis en évidence sur le nouvel exercice quand l'exercice affiché change.
13. **AC13** Manuel (chapitre *Tableau de bord*) : où est le total et ce qu'il compte (exercice affiché) ; sa propre échelle (ne pas comparer les hauteurs d'un bloc à l'autre) ; ni résultat ni différence ; sa place sur écran étroit ; ce que montre le survol d'une barre ; le clavier par le tableau ; **que le toucher ouvre le mois et que les montants se lisent au tableau** ; la double infobulle possible.

## Tâches

**T1. Tests rouges d'abord** (commit « test rouge » avant tout correctif)
- [ ] `homepage-charts.test.ts` : fonction pure du résumé (AC3, AC6).
- [ ] `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts` neuf) : AC1, AC2, AC4, AC6, AC7, AC8 ; survol d'une barre, focus d'un lien du tableau, sortie ; mutations à jouer : retirer l'effacement à la sortie, mettre en évidence la mauvaise barre.
- [ ] E2E (`homepage-charts.spec.ts`, nouveau fichier si besoin) : `page.hover` sur une barre (montant écrit, clic qui ouvre le mois) ; focus du lien du tableau ; un toucher (`hasTouch`) qui ouvre le mois ; positions du résumé à 1440 et 900 px ; total égal à la somme du tableau ; `axe-core`.

**T2. Frontend** (`MonthlyBarsCard.svelte`, `homepage-charts.ts`) : fonction pure du résumé (JSDoc, `Big` partout) ; mise en page côte à côte dès `lg:`, l'un sous l'autre en dessous ; état « actif » (mois, barre ou les deux) partagé par le survol des barres et le focus des liens ; ligne de montant à hauteur réservée ; la zone de clic du mois ne change pas.

**T3. Textes dans les quatre langues** (`messages.ftl`) : titre et nom accessible du résumé, repli Svelte de chacun, gabarit de la ligne de montant ; `npm run lint-i18n-ownership`.

**T4. Manuel** (AC13) ; DE, IT, EN plus tard ; aucun PDF commité.

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : résumé à droite (1440 px) ; résumé sous le graphique (900 px) ; total négatif ; tout à zéro ; plus de douze mois ; survol d'une barre ; focus d'un lien du tableau. Vitrine et README repris avec la 95-5.

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Tableau de bord** : le graphique « Revenus et dépenses par mois » porte à sa droite le **total de l'exercice** affiché (revenus en vert, dépenses en rouge, chacun avec son montant, sur sa propre échelle) ; sous le graphique sur un écran étroit.
- **Tableau de bord** : viser une barre la met en évidence et écrit son montant ; au clavier, le même effet suit le lien du mois du tableau.
- Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Double infobulle à la souris** (C-3) : celle du navigateur et la ligne de montant. Manuel.
- **Au doigt**, le montant ne se lit pas au dessin (C-2) : il se lit au tableau « Détail par mois ». Manuel.
- **Tableau fermé** : sans ouvrir « Détail par mois », le clavier n'atteint pas les liens de mois (décision C-e332-16, non rouverte) ; le total reste lu par le nom accessible du résumé.
- **Clavier (C-4)** : si le focus des liens se révèle lourd au développement, il sort du périmètre et s'écrit ici.
- **Comparer les hauteurs d'un bloc à l'autre** : échelle propre (D-b) ; le manuel le dit.
- **Fenêtre entre 1024 et 1280 px** : la page se parcourt de côté (`min-w-[1280px]`).
- **`PointerEvent` sous jsdom** : le survol se prouve aussi en E2E.

## Fichiers touchés (prévus)

- `frontend/src/lib/features/homepage/MonthlyBarsCard.svelte`, `homepage-charts.ts`, `homepage-charts.test.ts`, `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts`, neuf) ; `frontend/tests/e2e/homepage-charts.spec.ts` ; quatre `messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` ; `README.md`, `website/img/vitrine/accueil-graphiques.png` (avec la 95-5).
- **Modules de production** : frontend `features/homepage` et `kesh-i18n` : **deux** ; rien côté Rust (le total est déjà servi). Deux issues dans la fiche (même composant) : si la validation recycle, découpage 95-6a (total, #1273) puis 95-6b (survol, #1155).

## Questions au Project Lead

Aucune ; les choix C-1 à C-5 sont soumis à Guy avec la fiche.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), sur la base de la 95-5.
- 2026-12-07 — Révisée sur les choix de l'orchestrateur (soumis à Guy) : « colonne » = une barre (montant et mise en évidence de la barre) ; toucher inchangé ; focus clavier des liens gardé (angle mort si lourd) ; pied « Total de l'exercice » retiré (nom accessible du résumé suffisant). Retirés : double toucher, questions Q1 et Q2, critères et tâches du pied de tableau et du toucher en deux temps, mise en évidence des deux barres à la souris.
