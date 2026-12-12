# 98-8 — validation de la fiche, P3 (passe complète, Opus, contexte frais)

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

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P3.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.
## Passe 3

P1 (Opus, 0/2/4/8) remédiée en `b9a6e4094` ; P2 (Sonnet, 0/1/1/3) remédiée en `4a4bfaf2d`. Le HIGH de P2 était un premier recyclage (le tableau gardé pendant toute relecture défaisait la garantie « aucun Régler sur une liste non relue ») ; Guy a retenu le 2026-12-12 la **variante B** : `{#if loading}` de `due-dates/+page.svelte` reste tel quel, et le focus revient sur le bouton de l'en-tête trié une fois la liste relue. Cette décision ne se rediscute pas ; tu juges sa traduction dans la fiche.

Relis la fiche entière en contexte frais ; lis les rapports P1 et P2 (`/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P1.md`, `validation-P2.md`) **après** ta propre lecture, puis dis pour chacun de leurs constats s'il est fermé, et si sa correction en a fait naître un autre (recyclage, à nommer). Vérifie en particulier :
- C-4 et AC1-bis contre le code réel (`toggleSort`, `load()`, ses relectures concurrentes ou supplantées, `tick`, l'effet qui relit la liste) : le focus revient-il au bon bouton dans tous les chemins du tri, et jamais lors d'un filtre, d'une pagination ou d'un règlement ? Un échec de lecture ou une liste vide laisse-t-il le focus sans dommage ?
- que plus aucune phrase de la fiche ne parle d'un tableau gardé pendant la relecture ni d'un « Régler » cliquable pendant celle-ci ;
- `CLES_RELEVEES` 533 → 534 (`frontend/src/lib/shared/i18n-un-repli-par-cle.test.ts`) et `sitesTotal` 4337 → 4341 ;
- le test id `due-dates-sort-<colonne>` proposé par la fiche : existe-t-il déjà, ou faut-il le créer, et le composant `table-sort-head.svelte` le transmet-il au bouton ?
