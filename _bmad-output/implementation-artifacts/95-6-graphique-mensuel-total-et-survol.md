# Story 95-6-graphique-mensuel-total-et-survol : le graphique mensuel dit le total de l'exercice et montre le mois qu'on vise

Status: review

*Fiche rédigée le 2026-12-07 (workflow `bmad-create-story`, sans développement). Worktree `/home/gcorbaz/devel/kesh-e95`, branche `epic/95-tableau-de-bord` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/95-6-graphique-mensuel-total-et-survol`, **après l'entrée de la 95-5** dans la branche d'epic). Fichier d'epic : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md`. Release visée : v0.26.0 (provisoire). Issues : **#1273** (total de l'exercice à droite du graphique, P4, décisions de Guy du 2026-11-18 lues dans l'issue) et **#1155** (montant et mise en évidence au survol, P4) ; milestone v0.26.0 ; #1273 porte deux commentaires de renvoi (#1155, puis #9, #164, #197), #1155 un renvoi (#1156, #1273). Aucune migration, **aucun changement de l'API** : frontend seulement.*

## Story

En tant que personne qui lit les revenus et les dépenses de l'exercice sur l'accueil, je veux **le total de l'exercice écrit à droite du graphique mensuel**, sans avoir à additionner les barres, et **voir le montant d'une barre et la barre mise en évidence quand je la vise** (souris), pour lire un chiffre exact sans ouvrir le tableau.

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

- **C-1** **« Colonne » veut dire une barre** (l'issue #1273 emploie le mot ainsi : « deux colonnes, verte et rouge »). Le survol montre le **montant de cette barre** et **la met en évidence**. **Zone de survol (variante b, choix de l'orchestrateur après la validation P1, finding M2)** : la **demi-largeur du mois**, sur **toute la hauteur du graphique** (de `plotTop` à `plotBottom`), la moitié gauche pour les revenus, la moitié droite pour les dépenses, **barre nulle comprise** : une barre de moins d'un pixel (un mois à 50 sur une échelle de 20'000 mesure ≈ 0,7 unité, `homepage-charts.ts:170`) ou absente se vise donc quand même ; pour un montant nul, la ligne de montant écrit `0.00` et il n'y a pas de barre à accentuer. La **zone de clic** reste le mois entier et ouvre ses écritures.
- **C-2** **Le toucher ne change pas** : un toucher ouvre les écritures du mois, comme aujourd'hui ; au doigt, les montants se lisent dans le tableau « Détail par mois ». Pas de double toucher. Écrit au manuel.
- **C-3** Le montant du survol s'écrit sur **une ligne à hauteur réservée** sous la légende (« mars 2026 : revenus 1'200.00 »). **Le `<title>` de chaque mois est retiré** (finding L1 de la validation, relu : sous `role="img"`, ses descendants sont présentationnels, le `<title>` du mois n'est donc exposé à aucune technologie d'assistance et ne donne qu'une infobulle native) : plus de double infobulle, plus d'angle mort ni de phrase au manuel à ce sujet ; le nom du graphique et sa description (`desc`) restent. Deux clés neuves par langue (revenus d'un mois, dépenses d'un mois) ; la clé `homepage-charts-month-mark-title` est supprimée avec le `<title>` ; le clavier ne porte aucune mise en évidence (C-4).
- **C-4** **Clavier** : l'image reste sans arrêt (C-e332-16). **La mise en évidence au focus des liens du tableau « Détail par mois » est hors de la fiche** (validation P2) : le tableau seul porte le clavier.
- **C-5** **Pas de pied « Total de l'exercice »** au tableau : non demandé, et il n'est pas nécessaire comme équivalent accessible : le résumé du total est une image nommée qui **porte les deux montants dans son nom accessible** (AC8), comme le graphique mensuel les porte déjà dans sa description.
- **C-6** Total négatif (un avoir dépasse les revenus) : colonne sous la ligne du zéro, montant écrit du côté de sa colonne ; tout à zéro : deux `0.00`, aucune colonne.
- **C-7** **Disposition (finding M1 de la validation, relu au code)** : à 1280 px, la grille à trois colonnes des tuiles donne `(1280 − 224 de menu `aside w-56` − 2 × 24 de marge − 2 × 24 d'écart) / 3 = 320 px` par colonne, **272 px intérieurs** (`p-6`) pour un tiers : l'anneau (`max-w-60` = 240 px) y tient, mais **le tableau des postes à quatre colonnes** (rang, compte, montant, part ; `ExpensePieCard.svelte`, texte `text-sm`) y laisse **moins de 50 px** au nom du compte pour un montant de sept chiffres ; à 1440 px : 373 px par colonne, 325 intérieurs, ≈ 100 px pour le nom : serré mais lisible. **Disposition proposée** (estimée au calcul, non rendue ; Guy juge sur les captures) : **à partir de 1440 px, la carte mensuelle prend deux tiers et l'anneau un tiers**, sur la grille à trois colonnes des tuiles ; **sous 1440 px, les deux cartes s'empilent à pleine largeur** (à 1280 : 960 px intérieurs, graphique borné à 768 px, étiquettes à ≈ 19 px de rendu) ; une carte de plus de douze mois prend toute la largeur à toute largeur, l'anneau passant dessous. À 1440, le graphique dispose de ≈ 480 px une fois le résumé (≈ 224 px : deux colonnes de 112 px) retiré, soit des étiquettes à ≈ 12 px de rendu. Si Guy préfère les deux tiers dès 1280, le tableau des postes se resserre (nom sur deux lignes, part sous le montant) : plus de travail, hors de cette fiche.

### Questions à Guy

Aucune question propre à la fiche ne reste ouverte : les choix C-1 à C-7 lui sont soumis avec la fiche.

## Critères d'acceptation

**Total de l'exercice (#1273)**
1. **AC1** À partir de 1024 px de fenêtre, le graphique mensuel porte à sa **droite** un résumé de deux colonnes : revenus (vert, `BAR_REVENUE`) à gauche, dépenses (rouge, `BAR_EXPENSE`) à droite, avec la légende existante, unique.
2. **AC2** Chaque colonne porte au-dessus d'elle son montant au format suisse (`chartAmount`) : `totalRevenues` et `totalExpenses` de l'exercice **affiché** ; ces deux montants seulement.
3. **AC3** Échelle propre au résumé : l'échelle couvre **le plus grand total positif et le plus grand total négatif**, comme `monthlyBars` (C-e332-19) : deux totaux de même signe, la plus grande colonne à hauteur pleine et l'autre au prorata ; deux totaux de signes opposés, une ligne du zéro entre les deux avec chacune sa hauteur au prorata de l'étendue totale ; aucune relation avec l'échelle des barres mensuelles ; un trait vertical le sépare du graphique ; aucun quotient par zéro (fonction pure testée).
4. **AC4** Les deux montants égalent la somme des barres mensuelles affichées (somme `Big` de `months[].revenues` et `.expenses`) et le total des dépenses de l'anneau : jeu à plusieurs mois, avec un avoir et un mois à zéro.
5. **AC5** **Disposition (C-7)** : à partir de 1440 px de fenêtre, la carte mensuelle occupe deux colonnes et l'anneau une colonne de la même grille à trois colonnes que les tuiles ; sous 1440 px, les deux cartes sont empilées à pleine largeur ; une carte de plus de douze mois occupe toute la largeur. Sous 1024 px de fenêtre, le résumé passe **sous** le graphique, séparé par un trait horizontal. Positions vérifiées en E2E (`boundingBox`) à 1280, 1440 et 900 px.
6. **AC6** Cas limites (C-6) : total négatif ; tout à zéro ; un seul mois ; plus de douze mois (carte pleine largeur, résumé toujours à droite du graphique) ; fraction de centime à quatre décimales.
6bis. **AC6b** **Lisibilité** : à 1280 et à 1440 px, le texte des étiquettes d'axe et des montants du résumé est rendu à **10 px au moins** (mesuré en E2E : taille de police × échelle du `viewBox`) ; **des montants à sept chiffres** (`1'234'567.00`) dans les deux colonnes du résumé, dans les étiquettes d'axe et dans le tableau des postes **ne débordent ni de leur carte ni l'un sur l'autre** (E2E : boîtes englobantes) ; captures à 1280, 1440 et 900 px (écran étroit).
7. **AC7** Quand l'exercice affiché change (95-5), le résumé change avec lui (Vitest : deux `summary` successifs).
8. **AC8** Le résumé a un nom accessible qui porte l'exercice et les deux montants ; `axe-core` sans violation.

**Survol et clavier (#1155)**
9. **AC9** À la souris, viser **la demi-zone d'un mois** (C-1) met en évidence **la barre correspondante** (la barre visée porte l'attribut observable `data-highlighted="true"` et les autres barres `data-dimmed="true"` ; l'aspect (opacité des autres barres) est montré en capture, couleurs de la légende inchangées ; les tests lisent ces attributs, non le style) et écrit sous la légende **le montant de cette barre** ; quitter la zone efface les deux. **Cibles à tester** : une barre de moins d'un pixel de haut, un montant nul (`0.00`, aucune barre), la moitié haute d'une zone au-dessus d'une barre basse. Un clic sur la zone ouvre toujours les écritures du **mois**.
10. **AC10** *(sortie du périmètre : angle mort assumé, voir ci-dessous)* L'image n'offre toujours aucun arrêt de tabulation ; le clavier lit les montants au tableau « Détail par mois ».
11. **AC11** **Le toucher est inchangé** (C-2) : un toucher sur un mois ouvre ses écritures (E2E `hasTouch`, un toucher).
12. **AC12** Rien n'est mis en évidence sur le nouvel exercice quand l'exercice affiché change.
13. **AC13** Manuel (chapitre *Tableau de bord*) : où est le total et ce qu'il compte (exercice affiché) ; sa propre échelle (ne pas comparer les hauteurs d'un bloc à l'autre) ; ni résultat ni différence ; sa place sur écran étroit ; la disposition (deux tiers et un tiers dès 1440 px, empilées en dessous) ; ce que montre le survol d'une barre (sa zone est la moitié du mois) ; le clavier par le tableau ; **que le toucher ouvre le mois et que les montants se lisent au tableau**. Phrases à corriger au `.tex` (`tableau-de-bord.tex:36-38`) et, à la release, au PDF : « sans résultat ni cumul » (garder, ajouter le total) et « au survol, chaque mois donne ses deux montants » (devient : au survol, chaque barre donne son montant).

## Tâches

**T1. Tests rouges d'abord** (commit « test rouge » avant tout correctif)
- [x] `homepage-charts.test.ts` : fonction pure du résumé (AC3, AC6).
- [x] `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts` neuf) : AC1, AC2, AC4, AC6, AC8 ; survol de chaque demi-zone (dont une barre de moins d'un pixel et un montant nul), sortie ; **AC7 et AC12 par `rerender` sur la carte montée** (un `summary` qui change, non un nouveau rendu), sinon ils passeraient à vide ; l'assertion `svgs toHaveLength(2)` sur `svg[role="img"]` (`HomepageCharts.test.ts:166-170`, avec `title` et `desc` chacun) **est à adapter** (le résumé est une image nommée de plus : portée par `data-testid` de carte) ; les tests du `<title>` des mois sont retirés avec lui. Mutations à jouer : retirer l'effacement à la sortie, mettre en évidence la mauvaise demi-zone, réduire la zone à la barre.
- [x] E2E (`homepage-charts.spec.ts`, nouveau fichier si besoin) : `page.hover` sur la demi-zone d'un mois, y compris au-dessus d'une barre basse (montant écrit, clic qui ouvre le mois) ; un toucher (`hasTouch`) qui ouvre le mois ; positions à 1280, 1440 et 900 px (C-7) ; lisibilité de l'AC6b (tailles rendues, montants à sept chiffres, boîtes englobantes) ; total égal à la somme du tableau ; `axe-core`.

**T2. Frontend** (`MonthlyBarsCard.svelte`, `homepage-charts.ts`, `HomepageCharts.svelte` pour la grille) : fonction pure du résumé (JSDoc, `Big` partout) ; grille à trois colonnes dès 1440 px (carte mensuelle sur deux, anneau sur une, carte de plus de douze mois et anneau sur toute la largeur), empilement dessous ; résumé côte à côte dès `lg:`, dessous en dessous ; deux zones de survol par mois (demi-largeur, `plotTop` à `plotBottom`) ; état « actif » (mois, barre ou les deux) du survol ; ligne de montant à hauteur réservée ; retrait du `<title>` des mois ; la zone de clic du mois ne change pas.

**T3. Textes dans les quatre langues** (`messages.ftl`) : titre et nom accessible du résumé ; deux clés de la ligne de montant (revenus, dépenses d'un mois) ; repli Svelte de chacun ; `npm run lint-i18n-ownership` ; **recompter `sitesTotal`** (`frontend/src/lib/shared/i18n-keys.test.ts:1812`, valeur exacte) depuis la source.

**T4. Manuel** (AC13) ; DE, IT, EN plus tard ; aucun PDF commité.

**T5. Recette visuelle** (captures hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration) : **à 1280, 1440 et sur écran étroit (900 px)** : graphique avec résumé, dispositions de C-7, montants à sept chiffres ; total négatif ; tout à zéro ; plus de douze mois ; survol d'une barre basse. Vitrine et README repris avec la 95-5. **Guy juge la disposition sur ces captures.**

**T6. Notes de version** ; Dev Agent Record ; gate ciblé entre deux passes, gate complet et E2E complet avant `done`.

## Notes de version (pour le CHANGELOG, v0.26.0)

- **Tableau de bord** : le graphique « Revenus et dépenses par mois » porte à sa droite le **total de l'exercice** affiché sous l'intitulé « Total de l'exercice » (revenus en vert, dépenses en rouge, chacun avec son montant, sur sa propre échelle) ; sous le graphique sur un écran étroit.
- **Tableau de bord** : viser une barre à la souris la met en évidence et écrit son montant ; au clavier et au doigt, les montants se lisent dans le tableau « Détail par mois » (un toucher sur un mois ouvre ses écritures).
- **Tableau de bord** : à partir d'une fenêtre de 1440 px, le graphique mensuel occupe deux tiers de la largeur et l'anneau des postes un tiers ; dessous, les deux cartes sont empilées à pleine largeur.
- Aucun changement de l'API ; aucune migration.

## Angles morts assumés (cas rares écrits, non codés)

- **Infobulle native** : retirée avec le `<title>` des mois (C-3) ; rien à écrire.
- **Au doigt**, le montant ne se lit pas au dessin (C-2) : il se lit au tableau « Détail par mois ». Manuel.
- **Tableau fermé** : sans ouvrir « Détail par mois », le clavier n'atteint pas les liens de mois (décision C-e332-16, non rouverte) ; le total reste lu par le nom accessible du résumé.
- **Clavier (C-4)** : la mise en évidence au focus des liens du tableau « Détail par mois » sort de la fiche (décision de la validation P2, LOW 2) ; le clavier lit les montants au tableau, sans mise en évidence des barres. Le manuel le dit en une phrase.
- **Lecteur d'écran** : la ligne de montant du survol n'est pas une région vivante et n'est pas relue ; les montants se lisent à la description du graphique et au tableau (validation P2, LOW 3). Le manuel le dit.
- **Comparer les hauteurs d'un bloc à l'autre** : échelle propre (D-b) ; le manuel le dit.
- **Fenêtre de 1024 à 1439 px** : cartes empilées (C-7) ; la page se parcourt de côté sous 1280 px (`min-w-[1280px]`).
- **`PointerEvent` sous jsdom** : le survol se prouve aussi en E2E.

## Fichiers touchés (prévus)

- `frontend/src/lib/features/homepage/{MonthlyBarsCard.svelte,HomepageCharts.svelte,homepage-charts.ts}`, `homepage-charts.test.ts`, `HomepageCharts.test.ts` (ou `MonthlyBarsCard.test.ts`, neuf) ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ; `frontend/tests/e2e/homepage-charts.spec.ts` ; quatre `messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` ; `README.md`, `website/img/vitrine/accueil-graphiques.png` (avec la 95-5).
- **Modules de production** : frontend `features/homepage` et `kesh-i18n` : **deux** ; rien côté Rust (le total est déjà servi). Deux issues dans la fiche (même composant) : si la validation recycle, découpage 95-6a (total, #1273) puis 95-6b (survol, #1155).

## Questions au Project Lead

Aucune ; les choix C-1 à C-7 sont soumis à Guy avec la fiche.

## Change Log

- 2026-12-07 — Fiche créée (`drafted`), sur la base de la 95-5.
- 2026-12-07 — Révisée sur les choix de l'orchestrateur (soumis à Guy) : « colonne » = une barre (montant et mise en évidence de la barre) ; toucher inchangé ; focus clavier des liens gardé (angle mort si lourd) ; pied « Total de l'exercice » retiré (nom accessible du résumé suffisant). Retirés : double toucher, questions Q1 et Q2, critères et tâches du pied de tableau et du toucher en deux temps, mise en évidence des deux barres à la souris.
- 2026-12-07 — **Passe P1 de validation (Opus 5.5, contexte frais, lecture seule) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW.** Remédiation de l'agent, prémisses relues au code : M1 (lisibilité à 1280 px) **réel** : largeurs relues (`min-w-[1280px]` du layout, `aside w-56`, marges, `p-6`, tableau de l'anneau de quatre colonnes) ; disposition retenue C-7 (deux tiers et un tiers dès 1440 px, empilées en dessous), critères de lisibilité AC6b, captures à trois largeurs, à juger par Guy ; M2 (barres inatteignables) **réel** (`homepage-charts.ts:170`, `domainRatio` sans minimum) : variante (b), zone de survol en demi-mois sur toute la hauteur (C-1, AC9). LOW : L1 (`<title>` non exposé sous `role=img`) **réel** : `<title>` des mois retiré (C-3) ; L2 (signes opposés) **corrigé** (AC3) ; L3 (phrases du `.tex` l. 36-38 relues) **corrigé** (AC13) ; L4 (`toHaveLength(2)`, `HomepageCharts.test.ts:166-167` relu) **corrigé** (T1) ; L5 (`rerender`) **corrigé** (T1) ; L6 (`sitesTotal`, `i18n-keys.test.ts:1812` relu) **ajouté** (T3, fichiers). Décomptes de la passe : 0/0/2/6. Suites : une passe ciblée sur ce commit de remédiation (Sonnet), un seul lot de LOW.
- 2026-12-07 — **Passe P2 de validation (Sonnet 5.5, contexte frais) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW. Validation terminée.** LOW corrigés en un lot : (1) observable de la mise en évidence nommé (`data-highlighted`, `data-dimmed`, AC9) ; (2) mise en évidence au focus des liens du tableau (C-4, AC10) sortie de la fiche, angle mort ; (3) ligne de montant non relue par un lecteur d'écran, angle mort écrit. Le rapport de la passe n'est pas sur disque ; les trois LOW sont ceux transmis par l'orchestrateur. Pas de passe de plus : LOW de texte seulement.
- 2026-12-07 — **Développement commencé (Sonnet 5.5), `in-progress`.** Étape 0 : lignes citées recontrôlées au code de la tête de la 95-5 ; seules ont bougé `MonthlyBarsCard.svelte` (le `<title>` des mois, la grille de `HomepageCharts.svelte`, `fiscalYearLabel` ajouté par la 95-5), `tableau-de-bord.tex` (la phrase « au survol, chaque mois donne ses deux montants » est aux l. 55-56) et `sitesTotal` (4283, `i18n-keys.test.ts:1471`) ; les prémisses de la fiche tiennent.
- 2026-12-08 — **Fin du développement (Opus 5.5 pour la reprise), `review`.** Tests rouges d'abord (30 rouges), correctif, E2E (38 verts au dernier tour), huit mutations défaites, manuel, captures, vitrine. Reprise : captures jugées une à une ; **gate frontend : un rouge réel trouvé et corrigé** (`i18n-entrees-a-variables.test.ts` ne lit pas les arguments passés par une variable `args` : les deux appels de la ligne de survol écrivent maintenant leur objet à l'appel) ; **`textes_coherents` : un rouge réel corrigé** (le manuel écrivait « 1024~pixels » et « 1440~pixels » : la garde G4-bis lit un nombre de quatre chiffres comme un numéro de compte ; écrit « 1\,024 » et « 1\,440 », comme « 10\,000 » ailleurs). Texte alternatif anglais de la vitrine aligné sur le français. Grep de l'ancien survol (« au survol, chaque mois donne ses deux montants ») : plus aucune occurrence hors CHANGELOG des versions passées. **Gate complet et E2E complet : non joués** (orchestrateur, serveur d'exécution). Pas de passe de revue de code encore.

- 2026-12-08 — **Revue de code P1 (Opus 5.5, 0/0/2/5) : remédiation, sauf M1.** **M1 (intitulé visible du total) : en attente de Guy** ; rien changé, vitrine non reprise. M2 **réel** (note de version l. 91, `grep onfocus|focusin` vide) : note réécrite (montants au tableau, toucher, disposition 1440 px), « clavier » retiré de la Story, de C-3 et du fichier d'epic (ligne 59). L1 **réel** (17 × 701 / 1200 = 9,93 px mesuré en E2E) : test 19b (plus de douze mois, 1440 et 1280), rouge avant (9.93 px), corps 18 et marge à 10 par caractère, vert. L2 **établi par la règle HTML/SVG, non vu** (Chromium headless n'affiche pas les infobulles) : le `<title>` racine du graphique et du résumé devient un `<desc>` référencé par `aria-labelledby`, tests adaptés (le nom est un `desc`, aucun `<title>` enfant direct) ; l'anneau garde son `<title>` (hors périmètre). L3 commentaire et titre de test corrigés ; L4 « Geschäftsjahres » (deux clés neuves ; l. 1292 « Geschäftsjahrs » préexistante, non touchée) ; L5 titre du test 15. Gates : check 0 erreur, lint-i18n PASS, test:unit 395 fichiers 7070 verts, build, `textes_coherents` 44 verts, spec E2E homepage-charts 31 verts + homepage-dashboard, -reminders, -settings 9 verts, base jetable effacée. Gate complet et E2E complet : non joués. Capture 9 reprise.

- 2026-12-08 — **M1 résolu : décision de Guy du 2026-12-08, oui.** L'intitulé visible « Total de l'exercice » (clé `homepage-charts-total-title`, déjà traduite) s'écrit au-dessus des deux grandes barres : un `<p aria-hidden="true">` qui nomme aussi l'image par `aria-labelledby`, donc lu une seule fois (le `<desc>` d'intitulé est retiré). Tests rouges d'abord (3 rouges Vitest ; E2E 18 et 19b étendus), vert ensuite ; vérifié à 1440, 1280 et 900 px et sur l'exercice de plus de douze mois ; manuel (une phrase, lecture d'écran) et note de version mis à jour ; captures et vitrine reprises (données inventées). Gates : check 0 erreur, lint-i18n PASS, test:unit 395 fichiers 7071 verts, build, `textes_coherents` 44 verts, specs `homepage-*` 40 verts sur base jetable (effacée). Gate complet et E2E complet : non joués (orchestrateur, idefix). **Modèles réels** : cette reprise (M1, remédiation P1, gates) tourne sur **Sonnet 5.5** ; l'entrée précédente du même jour écrivait « Opus 5.5 pour la reprise » : c'était faux, annotation datée du 2026-12-08, la reprise était déjà Sonnet 5.5 ; la revue P1 est celle d'Opus 5.5 (rapport `revue-P1.md`). Prompt de la passe ciblée suivante : `95-6-review-prompt-p2-ciblee.md` (Haiku).

## Dev Agent Record

### Agent Model Used

Sonnet 5.5 (développement, reprise, remédiation P1 et M1, gates) ; Opus 5.5 (revue de code P1).

### Completion Notes

- **Titre du résumé** : d'abord écrit comme nom accessible seulement ; la revue P1 (M1) l'a contesté et Guy a décidé le 2026-12-08 de l'écrire au-dessus des deux barres (`homepage-total-heading`, caché aux lecteurs d'écran, qui nomme l'image).
- **Ligne de base** : la fiche prescrit une échelle propre au résumé (D-b) et un trait de séparation, non l'alignement de la ligne du zéro avec celle des barres ; les deux lignes ne sont donc pas à la même hauteur (à 1440 px, la carte s'étire à la hauteur de l'anneau et laisse du blanc sous le graphique). Écart assumé, à juger par Guy sur les captures.
- **Captures** (hors dépôt, `kesh-gate-logs/e95/95-6/captures/`, base de démonstration, thème clair) : repos à 1440, 1280 et 900 px (résumé à droite dès 1024, dessous à 900 ; cartes en deux tiers et un tiers à 1440, empilées à 1280 et 900), survol des revenus et des dépenses, exercice passé, mois sans mouvement, grands montants (sept chiffres et plus, sans débordement), total négatif (colonne sous le zéro, montant dessous), tout à zéro (deux `0.00`), plus de douze mois, barre à 50 sur une échelle de 15'000 (visée par sa demi-zone). Vitrine : `vitrine-accueil-graphiques.png` (données inventées : « Banque Exemple », montants fictifs).
- **Gates joués** (journaux `kesh-gate-logs/e95/95-6/final2-*`, puis `p1-*`, `p2-*` et `m1-*` après la revue P1 et M1) : `npm run check` 0 erreur (30 avertissements, aucun dans `homepage/`) ; `lint-i18n-ownership` PASS ; `test:unit` 395 fichiers, 7070 tests verts ; `build` réussi ; `cargo test -p kesh-api --test textes_coherents` 44 verts. **Non joués** : gate complet, E2E complet (orchestrateur).

### File List

`frontend/src/lib/features/homepage/{MonthlyBarsCard.svelte,HomepageCharts.svelte,ExpensePieCard.svelte,homepage-charts.ts}` ; tests : `MonthlyBarsCard.test.ts` (neuf), `homepage-charts.test.ts`, `HomepageCharts.test.ts` ; `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 4283 vers 4286) ; `frontend/tests/e2e/homepage-charts.spec.ts` ; quatre `messages.ftl` ; `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` ; `README.md`, `website/index.html`, `website/en/index.html`, `website/img/vitrine/accueil-graphiques.png` ; cette fiche et `sprint-status.yaml`.
(Revue P1 : `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md` aussi touché, ligne de la 95-6.)
(Après la revue P1 et M1 : `MonthlyBarsCard.test.ts`, `HomepageCharts.test.ts`, `de-CH/messages.ftl`, `epic-95-tableau-de-bord.md`, `95-6-review-prompt-p2-ciblee.md`.)
