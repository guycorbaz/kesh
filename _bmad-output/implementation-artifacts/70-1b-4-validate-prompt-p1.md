# 70-1b-4 — prompt de la validation P1 (passe complète, contexte frais)

Modèle : Sonnet (la fiche a été écrite par Opus) ; jamais Haiku en première passe.

Dépôt : `<worktree>`, branche `story/70-1b-4-remplacer-prix`, partie de `integration/loyers-0340` (`112003d48`). Fiche :
`_bmad-output/implementation-artifacts/70-1b-4-remplacer-prix-du-jour.md`. Lis d'abord `CLAUDE.md` (§ Review Iteration Rule,
§ Qualité du code, § Les cas rares s'écrivent), la fiche, puis dans le même dossier la 70-1b-1 (E6, E8, Q2, angles morts) et la
70-1c (DP18 à DP23, matrice).

**LECTURE SEULE**, hors ton rapport. Interdits : `git commit`, `git push`, `git checkout`, `cargo`, `npm`, `npx`, `make`, `sqlx`,
`docker`, `scripts/prepare-release.sh` et tout script qui écrit, toute commande `gh` qui écrit, `pkill`, `killall`.

## Axes — déclare chacun EXERCÉ ou NON EXERCÉ

1. **Prémisses au code.** Vérifie chaque affirmation de la fiche sur l'existant : `products.rs` des deux crates, `lib.rs`,
   `errors.rs`, `audit_labels.rs`, `ProductPricesDialog.svelte`, `products/+page.svelte`, la migration `20261224000001`. Le
   chemin partagé entre `admin_routes` (`DELETE`) et `comptable_routes` (`PUT`) se fusionne-t-il, chacun gardant ses gardes ?
2. **Le piège du `PUT` de la fiche.** La fiche garde `PRODUCT_PRICE_TODAY_LOCKED` pour le comptable et n'en change que le texte.
   Est-ce juste ? Reste-t-il un chemin où un prix serait écrasé sans geste, ou une contradiction visible pour l'utilisateur ?
3. **Droits.** Rôles, clés `read` et `read-write`, clé d'un administrateur, autre société. L'ordre des refus de l'AC-3 est-il celui
   que le code produira (extracteurs, middleware, handler, dépôt) ? Un refus divulgue-t-il l'existence d'un article ?
4. **Concurrence et temps.** Verrou, lecture de l'entrée après le verrou, `version`, deux remplacements, remplacement contre retrait,
   ajout, archivage ou `PUT` de la fiche ; minuit de Zurich, été et hiver ; fenêtre ouverte avant minuit.
5. **Données.** Miroir avec et sans prix futur, factures émises et brouillons, avoirs, rappels, loyers, export, sauvegarde. « Aucune
   migration » est-il vrai ?
6. **Audit.** Action propre, ancien et nouveau montant, auteur, transaction ; registres et gardes à mettre à jour, aucun oublié.
7. **Écran.** États du panneau, exclusion mutuelle avec le retrait et la zone d'ajout, focus, refus ; règles de
   `_bmad-output/planning-artifacts/charte-interface.md`.
8. **AC, tests, mutations.** Chaque AC a un test réalisable avec les montages existants ; chaque mutation rougit un test nommé ; aucun
   test ne passerait à vide.
9. **Manuel** (`docs/manual/fr/`), **PDF compris**, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : chaque règle visible
   (droits, date, montant identique, clé, audit) a sa place, **une seule fois** ; aucune phrase actuelle ne reste fausse. De même
   `docs/api-external.md`, décompte des exceptions des clés compris. Inventorie **toutes** les phrases du dépôt qui disent qui corrige
   ou remplace un prix, et vérifie que la fiche les traite.
10. **Textes des quatre langues** : justes, parallèles, et libellés de boutons cités conformes aux catalogues.
11. **Simplicité.** Qu'est-ce qui peut se retirer ? Quel cas rare est codé alors qu'une phrase suffirait ?
12. **Décisions.** Ce que la fiche dit décidé l'est-il (source citée) ? Un choix de produit est-il tranché en silence ? Q1 et Q2
    reviennent-elles au Project Lead ?

Classe chaque constat CRITICAL, HIGH, MEDIUM ou LOW, avec `fichier:ligne` et l'extrait. Toute affirmation de présence ou d'absence
s'appuie sur la sortie copiée d'un `grep -nF`. Un « 0 constat » sans la liste des axes ne compte pas comme passe.

Rapport : `$GATE_LOGS/e70/70-1b-4/validation-P1.md` : bilan chiffré en tête, axes exercés et non exercés, constats, recommandation.
Réponse finale : le bilan en dix lignes.
