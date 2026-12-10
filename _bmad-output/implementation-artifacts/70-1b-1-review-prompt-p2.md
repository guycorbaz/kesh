# 70-1b-1 — revue de code P2 (bmad-code-review), modèle Sonnet, contexte frais

Lis /home/gcorbaz/devel/kesh/CLAUDE.md (règles ; elles font foi). Worktree `/home/gcorbaz/devel/kesh-70-1b-1`,
branche story/70-1b-1-fiche-article-prix-dates ; diff à revoir : `git diff origin/epic/70-factures-recurrentes...HEAD`.
Fiche : `_bmad-output/implementation-artifacts/70-1b-1-fiche-article-prix-dates.md` (AC-1 à AC-19, MU1 à MU49, Dev Agent Record).
Lecture seule : aucun fichier écrit hors du rapport ; ni `git commit`, ni `scripts/prepare-release.sh`, ni script mutant,
ni `gh` en écriture, ni redémarrage de MariaDB. Tu peux lancer des tests en lecture (vitest ciblé, nextest ciblé).

Axes :
1. Conformité aux AC et aux décisions (deux dialogues, 409 sans fusion, relecture avant le `PUT` (Q1 option a), verrou de fermeture : `bind:open`, `escapeKeydownBehavior`/`interactOutsideBehavior` 'ignore', `showCloseButton` pendant l'envoi ; branche (i) de Q2).
2. Correction : états de chargement et d'erreur, courses (jeton, version), droits comptable/administrateur, `PRODUCT_PRICE_TODAY_LOCKED`, montants (quatre décimales, `formatPrice`), dates (fuseau suisse).
3. Tests : chaque AC couvert ; mutations déclarées rouges réellement tuées ; 28 mutations non jouées (Dev Agent Record) — en jouer un échantillon de 5 si possible ; tests qui prouvent moins (assertions vraies par construction).
4. Manuel `docs/manual/fr/` (`carnet-d-adresses.tex` et voisins), PDF compris aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toute règle visible de la story y figure, rien de faux ; gardes de `textes_coherents.rs` (G32).
5. i18n quatre locales, `lint-i18n-ownership`, `sitesTotal`, accessibilité (`<th>`, libellés), socle Epic 98 (`PageHeader`, `StatusBadge`, `ui/table`).
6. Recette visuelle : captures `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/captures/` contre les états touchés.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/review-p2.md` — findings CRITICAL/HIGH/MEDIUM/LOW avec preuve
(fichier:ligne lue) et remède ; axes **exercés et non exercés** ; décompte.

Passe P2 : la revue P1 (rapport `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/review-p1.md`, 0/0/3/7) a été remédiée
(tête 9fd433087). Vérifie que chaque finding P1 est réellement résolu et cherche d'abord les défauts nés de la remédiation :
effacement du refus serveur et `aria-invalid` du dialogue « Prix », tests du 409 et du clic extérieur, archivage révélé
(`onArchived`, liste rechargée), recompte de `sitesTotal` (4359), textes du manuel sur la correction d'un prix.
Le choix de produit de M1 (remplacer le prix du jour) est posé au Project Lead : ne le compte pas comme finding.
