# 98-8 — validation de la fiche, P2 (passe complète, Sonnet, contexte frais)

Tu valides, en adversaire, la fiche de la story de solde 98-8 de Kesh (`_bmad-output/implementation-artifacts/98-8-solde-dette-epic.md`), selon le workflow `bmad-create-story` en mode *validate* (invoque le skill, étapes dans l'ordre). Lis d'abord `CLAUDE.md` en entier (§ Review Iteration Rule, § Priorités des défauts — story de solde, « Un LOW se corrige dans la story », « Les cas rares s'écrivent », règle de splitting, § Toute règle visible s'écrit au manuel, § Recette visuelle).

Worktree : `/home/gcorbaz/devel/kesh-98-8`, branche `story/98-8-solde-epic-100`. Issues : #2060, #2061, #2062 (`gh issue view`, lecture seule). Modèles déjà livrés : #1975 et #1976, traités par la story 98-4 (`98-4-*.md`), et `frontend/src/lib/components/ui/tableaux-inventory.test.ts`.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Périmètre** : trois issues au plus, nées de la dette de l'epic ; aucune migration, aucune API, aucune règle métier changée ; modules ≤ 5 ; ce qui est écarté l'est avec sa raison.
2. **Prémisses au code** : chaque ligne citée (`<th onclick>`, `<tr onclick>`, `Table.SortHead`, motif `IconLink` des factures fournisseurs) existe telle que la fiche le dit — `grep -nF` copié.
3. **Critères d'acceptation** : testables, complets (clavier, `aria-sort`, focus visible, souris conservée, adresse et tri inchangés, lecteur d'écran), sans contradiction avec la 98-4.
4. **Garde `tableaux-inventory`** : la fiche fait retirer les trois exemptions ; la garde rougirait si un `onclick` revenait ; aucune assertion vraie par construction.
5. **Tests et mutations** prévus : chaque test rougirait sans le code qu'il garde.
6. **i18n** : quatre catalogues, `lint-i18n-ownership`, `sitesTotal`.
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible écrite, marqueurs `% R…` libres (vérifie sur toutes les branches distantes), aucune promesse fausse ; ni numéro d'issue ni « depuis la version ».
8. **Recette visuelle** : chaque état touché listé, captures prévues.
9. **Questions au Project Lead** : bien posées, recommandation présente, aucune tranchée à la place de Guy.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Passe 2

La P1 (Opus, 0/2/4/8) a été remédiée au commit `b9a6e4094` (Change Log de la fiche). Relis la fiche entière en contexte frais, comme une première lecture ; lis le rapport de la P1 (`/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P1.md`) **après** ta propre lecture, puis dis pour chacun de ses constats s'il est bien fermé, et si sa correction en a fait naître un autre (recyclage : à nommer comme tel). Vérifie en particulier : le focus gardé au tri (C-4, AC1-bis) contre le code réel de `due-dates/+page.svelte` et de la 98-4 ; le décompte des clés i18n (`sitesTotal` 4337 → 4341) ; l'affirmation que `common-actions` n'existe pas (`grep -rnF "common-actions" crates/kesh-i18n frontend/src`).
