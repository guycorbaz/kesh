# Story 95-6-graphique-mensuel-total-et-survol : le graphique mensuel dit le total de l'exercice et montre le mois qu'on vise

Status: drafted

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/95-6-graphique-mensuel-total-et-survol`, **après l'entrée de la 95-5** dans la branche d'epic). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issues : **#1273** (total de l'exercice à droite du graphique, P4, décisions de Guy du 2026-11-18 lues dans l'issue) et **#1155** (montant et mise en évidence au survol, P4) ; milestone v0.26.0 ; #1273 porte deux commentaires de renvoi (#1155, puis #9, #164, #197), #1155 un renvoi (#1156, #1273). Aucune migration, **aucun changement de l'API** : frontend seulement.*

## Story

En tant que personne qui lit les revenus et les dépenses de l'exercice sur l'accueil, je veux **le total de l'exercice écrit à droite du graphique mensuel**, sans avoir à additionner les barres, et **voir le montant d'un mois et le mois mis en évidence quand je le vise** (souris, clavier, écran tactile), pour lire un chiffre exact sans ouvrir le tableau.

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

- **D-a** **Période** : les totaux de l'**exercice affiché**, cohérents avec les barres mensuelles du même exercice, non l'année civile.
- **D-b** **Échelle** : le résumé a **sa propre échelle**, séparée du graphique par un **trait** ; le **montant est écrit au-dessus de chaque colonne**.
- **D-c** **Contenu** : **seulement les deux montants** (revenus en vert, dépenses en rouge, les couleurs et la légende du graphique) ; ni résultat ni différence.
- **D-d** **Écran étroit** : le résumé passe **sous** le graphique.
- **D-e (#1155)** Au survol d'une colonne : afficher le **montant** et **mettre la colonne en évidence**.

### Propositions de l'auteur de la fiche (à valider, non décidées)

- **P-1** Le montant du survol s'écrit sur **une ligne réservée** sous la légende (« mars 2026 : revenus 1'200.00, dépenses 800.00 »), à hauteur fixe pour que rien ne saute ; vide quand rien n'est visé. Il emploie la clé du `<title>` existante, sans nouveau texte.
- **P-2** L'infobulle native du navigateur reste (nom accessible de la marque) : **une double infobulle est possible à la souris** ; angle mort assumé, retirer le `<title>` priverait les lecteurs d'écran du nom du mois.
- **P-3** Le **clavier** : l'image reste sans arrêt (C-e332-16). Quand un lien de mois du tableau « Détail par mois » prend le focus, le mois correspondant du dessin prend la **même mise en évidence** et la même ligne de montant ; elles s'effacent à la perte du focus. Le tableau donnant déjà les montants en texte, rien de plus à lire.
- **P-4** Un **pied de tableau « Total de l'exercice »** (les deux mêmes montants, sans différence) dans « Détail par mois », pour que le total soit aussi atteignable au clavier et par un lecteur d'écran. Aucun résultat : cohérent avec D-c.
- **P-5** Le total négatif (cas d'un avoir qui dépasse les revenus) : la colonne descend sous la ligne du zéro, comme les barres mensuelles ; le montant s'écrit **du côté de sa colonne** (sous elle) ; on ne le masque pas.
- **P-6** Tous les totaux à zéro : le résumé écrit `0.00` pour chaque montant, sans colonne, et le message « Aucun mouvement net… » du graphique reste seul.

### Questions à Guy

- **Q1. « La colonne » qu'on survole : le mois entier ou une seule barre ?** Une zone de survol couvre aujourd'hui **le mois** (les deux barres, revenus et dépenses) et un clic ouvre les écritures de ce mois. Je propose de garder **le mois** : le survol met en évidence **les deux barres** et écrit **les deux montants**. L'autre lecture (la barre seule, un montant) obligerait à découper la zone de clic, et un clic sur une barre ouvrirait quand même le mois entier.
- **Q2. Au doigt, un premier toucher sur un mois doit-il seulement le montrer** (montant et mise en évidence), et un **second toucher sur le même mois** ouvrir ses écritures ? Aujourd'hui un toucher ouvre tout de suite les écritures, sans qu'on voie le montant. Le tactile n'est pas le cas d'usage de Kesh (page de 1280 px au moins), mais c'est le seul moyen d'y lire le montant. À la souris et au stylet rien ne change : un clic ouvre le mois. Si Guy préfère ne rien changer au tactile, le montant s'y lit au tableau, et l'angle mort s'écrit au manuel.

## Critères d'acceptation (proposés, sous réserve des réponses)

**Total de l'exercice (#1273)**
1. **AC1** Sur un écran de 1024 px et plus, le graphique mensuel porte à sa **droite** un résumé de deux colonnes : revenus (vert, `BAR_REVENUE`) à gauche, dépenses (rouge, `BAR_EXPENSE`) à droite, dans cet ordre, avec la légende existante (inchangée, une seule pour le graphique et le résumé).
2. **AC2** Chaque colonne porte, **au-dessus d'elle**, son montant au format suisse (`chartAmount`) : `totalRevenues` et `totalExpenses` de l'exercice **affiché** ; **seulement ces deux montants** (ni résultat ni différence).
3. **AC3** Le résumé a **sa propre échelle** : les hauteurs sont proportionnelles à la plus grande des deux valeurs absolues du résumé, **sans rapport avec l'échelle des barres mensuelles** ; un **trait vertical** le sépare du graphique (fonction pure testée : colonne la plus grande = hauteur pleine, l'autre au prorata, aucun quotient par zéro).
4. **AC4** Les deux montants **égalent la somme des barres mensuelles affichées** (somme `Big` des `months[].revenues` et `.expenses`) et le total des dépenses de l'anneau (`ExpensePieCard`) : test sur un jeu à plusieurs mois, avec un avoir (revenu mensuel négatif) et un mois à zéro.
5. **AC5** Sur un écran étroit (fenêtre sous 1024 px), le résumé se place **sous** le graphique, séparé par le même trait (horizontal). Vérifié en E2E par les positions (`boundingBox`) à 1440 et 900 px.
6. **AC6** Cas limites : total négatif (P-5) : colonne sous la ligne du zéro, montant sous la colonne ; tout à zéro (P-6) : deux `0.00`, aucune colonne ; un seul mois ; plus de douze mois (carte pleine largeur) : le résumé reste à droite du graphique ; un montant à fraction de centime s'écrit à quatre décimales, comme dans le reste du graphique.
7. **AC7** Quand l'exercice affiché change (95-5), le résumé change avec lui (test Vitest : deux jeux `summary` successifs).
8. **AC8** Accessibilité : le résumé a un nom accessible (« Total de l'exercice { année } : revenus { … }, dépenses { … } ») ; P-4 : le tableau « Détail par mois » porte un pied « Total de l'exercice » avec les mêmes deux montants ; `axe-core` sans violation, tableau fermé puis ouvert.

**Survol, clavier, tactile (#1155)**
9. **AC9** À la souris, viser un mois (Q1) **met en évidence ses deux barres** (les autres mois s'estompent, ou la barre visée s'accentue : forme à fixer au développement et à montrer en capture, sans changer les couleurs de la légende) et **écrit sous la légende** ses deux montants (P-1) ; quitter la zone efface les deux. Le clic ouvre toujours les écritures du mois.
10. **AC10** Au clavier (P-3), donner le focus à un lien de mois du tableau produit **les mêmes effets** que le survol de ce mois ; perdre le focus les efface. L'image n'offre toujours aucun arrêt de tabulation.
11. **AC11** Au toucher (Q2, si retenue) : un premier toucher sur un mois le met en évidence, écrit ses montants et **ne navigue pas** ; un second toucher sur le **même** mois ouvre ses écritures ; un toucher sur un autre mois déplace la sélection ; un toucher hors du graphique l'efface. **Souris et stylet sont inchangés.**
12. **AC12** Tout cela s'efface quand l'exercice affiché change (95-5) : aucun mois n'est mis en évidence sur le nouvel exercice.
13. **AC13** Le manuel utilisateur (chapitre *Tableau de bord*) dit chaque règle visible : où est le total et ce qu'il compte (exercice affiché) ; qu'il a sa propre échelle (ne pas comparer les hauteurs d'un bloc à l'autre) ; qu'il ne porte ni résultat ni différence ; où il passe sur écran étroit ; le survol, ce qu'il montre ; le clavier par le tableau ; le toucher (selon Q2) ; la double infobulle possible (P-2) ; le pied du tableau (P-4).

## Tâches

**T1. Tests rouges d'abord** (un commit « test rouge » avant tout correctif)
- [ ] `homepage-charts.test.ts` : fonction pure du résumé (AC3, AC6 : négatif, zéro, un seul signe, égalité des deux valeurs).
- [ ] `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts` neuf si la place manque) : AC1, AC2, AC4, AC6, AC7, AC8 (pied de tableau) ; survol, focus d'un lien du tableau, toucher en deux temps (événements `pointerenter`/`pointerleave`/`focusin`/`focusout`, `pointerType` fixé à la main : jsdom ne le renseigne pas toujours) ; mutations à jouer : retirer l'estompement, retirer l'effacement à la sortie, laisser le toucher naviguer.
- [ ] `frontend/tests/e2e/homepage-charts.spec.ts` (nouveau fichier si la spec dépasse) : `page.hover` sur une marque (montant écrit, barres accentuées, clic qui ouvre le mois) ; focus du lien du tableau ; `test.use({ hasTouch: true })` avec `page.touchscreen.tap` en deux temps ; positions du résumé à 1440 et 900 px ; total égal à la somme du tableau ; `axe-core`.

**T2. Frontend** (`frontend/src/lib/features/homepage/MonthlyBarsCard.svelte`, `homepage-charts.ts`)
- [ ] Fonction pure du résumé (`totalBars`, JSDoc), séparée du composant, `Big` partout (jamais de nombre flottant pour un montant).
- [ ] Mise en page : le dessin et le résumé côte à côte à partir de `lg:`, l'un sous l'autre en dessous ; le trait de séparation passe de vertical à horizontal.
- [ ] État `actif` (mois visé) partagé entre le survol, le focus des liens du tableau et le toucher ; ligne de montant à hauteur réservée (P-1) ; `.mark:hover .hit` remplacé ou complété.
- [ ] Pied du tableau (P-4).

**T3. Textes dans les quatre langues** (bloc de l'epic dans les quatre `messages.ftl`) : titre du résumé ; nom accessible du résumé ; « Total de l'exercice » du pied de tableau ; repli Svelte de chacun ; `npm run lint-i18n-ownership`. Grep de la valeur avant la passe : `homepage-charts-month-mark-title` (réutilisée), `homepage-charts-legend-` (non dupliquée).

**T4. Manuel** : AC13 ; chapitre `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` (sections *Les barres* et *Vers le détail*) ; DE, IT et EN viendront plus tard ; aucun PDF commité dans la branche.

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration), jointes au Dev Agent Record et au prompt de la revue : graphique avec résumé (1440 px) ; résumé sous le graphique (900 px) ; total négatif ; tout à zéro ; plus de douze mois ; survol d'un mois ; focus clavier d'un lien du tableau ; premier toucher (si Q2) ; tableau ouvert avec son pied. `website/img/vitrine/accueil-graphiques.png` et le README se reprennent avec la 95-5 (l'écran montré change), sur données de démonstration inventées.

**T6. Notes de version** (ci-dessous) ; **Dev Agent Record** ; gate ciblé entre deux passes (Vitest du dossier `homepage`, `npm run check`, lint i18n), gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Tableau de bord** : le graphique « Revenus et dépenses par mois » porte à sa droite le **total de l'exercice** affiché (revenus en vert, dépenses en rouge, chacun avec son montant et sa propre échelle) ; sous le graphique sur un écran étroit. Un pied « Total de l'exercice » complète le tableau « Détail par mois ».
- **Tableau de bord** : viser un mois met ses barres en évidence et écrit ses montants ; au clavier, le même effet suit le lien du mois du tableau ; au toucher, un premier toucher montre le mois, un second ouvre ses écritures *(selon Q2)*.
- Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Double infobulle à la souris** (P-2) : celle du navigateur (nom accessible du mois) et la ligne de montant de la page. Écrit au manuel.
- **Tableau fermé** : sans ouvrir « Détail par mois », le clavier n'atteint ni les montants du survol ni le total du pied de tableau ; le total de l'exercice reste lu à l'écran et par la description de l'image (AC8). Comportement de la décision C-e332-16, non rouvert.
- **Total négatif** (P-5) : tracé et écrit, sans message particulier.
- **Comparer les hauteurs d'un bloc à l'autre** : le résumé a son échelle (D-b) ; le manuel le dit, l'écran ne le répète pas.
- **Fenêtre entre 1024 et 1280 px** : la page se parcourt de côté (`min-w-[1280px]`) ; la place du résumé n'y est pas retouchée.
- **`PointerEvent` en environnement de test** : le tactile se prouve en E2E (Playwright `hasTouch`) ; les Vitest posent `pointerType` à la main.

## Fichiers touchés (prévus)

- `frontend/src/lib/features/homepage/MonthlyBarsCard.svelte`, `homepage-charts.ts`, `homepage-charts.test.ts`, `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts`, neuf) ; `frontend/tests/e2e/homepage-charts.spec.ts`.
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`.
- `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` ; `README.md`, `website/img/vitrine/accueil-graphiques.png` (captures, avec la 95-5).
- **Modules de production** : `frontend/…/features/homepage` et `kesh-i18n` : **deux**, sous la borne de cinq (§ *Règle de splitting préventif*). La fiche porte deux issues (même composant, demande de Guy du 2026-12-07) : si la validation recycle ses défauts, découpage proposé : 95-6a (total de l'exercice, #1273) puis 95-6b (survol, clavier, tactile, #1155).
- **Rien** côté Rust : le total est déjà servi (`totalRevenues`, `totalExpenses`).

## Questions au Project Lead

Q1 et Q2 du paragraphe *Questions à Guy* ci-dessus. Aucune n'est posée ailleurs.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`) sur la base de la 95-5 : constat au code (le montant au survol existe déjà par l'infobulle native ; ni le total, ni la mise en évidence des barres, ni le clavier, ni le tactile), décisions de Guy du 2026-11-18 reprises, deux questions ouvertes ; aucun code ; aucune écriture sur GitHub.
