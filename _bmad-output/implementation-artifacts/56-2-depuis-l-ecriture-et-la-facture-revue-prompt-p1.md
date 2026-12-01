# Story 56-2 — revue de code P1 (complète, trois lentilles)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-2/rapport-p<N>.md`.

Objet : les commits de la story (donnés par l'orchestrateur), fichiers hors `_bmad-output`. Fiche :
`_bmad-output/implementation-artifacts/56-2-depuis-l-ecriture-et-la-facture.md` (AC-1 à AC-9, notes du 2026-11-26 soir
et du 2026-11-28, Dev Agent Record) ; fichier d'epic : D1, D3, D5, D12. Règles : `CLAUDE.md`.

1. **Chasseur aveugle** (le diff seul) : `return-scroll.svelte.ts` (automate, `sessionStorage`, écouteurs, minuterie,
   `ResizeObserver`, démontage), son installation dans le layout, les trois vues (`AccountLink`, `label`, `at`,
   `entryId`), les helpers E2E.
2. **Cas limites** : chaque transition du tableau de l'AC-5 ; `enter` sans `from.url` ; `popstate` annulé, redirigé,
   enchaîné ; `goto` du même chemin ; table pleine, stockage en échec ; page plus courte ; `[data-scroll-target]` ;
   facture brouillon, émise, annulée, `journalEntryId` nul, « — », exercices en échec ; avoir.
3. **Auditeur des critères** : chaque AC contre le code et ses tests (les mutations nommées sont-elles tuées ?), le
   **manuel** (`docs/manual/fr/user-manual.tex`, `.tex` seul) contre le code, et le Dev Agent Record (n'affirme-t-il que ce
   qui a tourné ?). Note : la suite E2E complète du Dev Agent Record a 7 échecs hors KF-029, attribués à un build parallèle
   et rejoués seuls en vert — juge si l'attribution est étayée par les journaux `$GATE_LOGS/s56-dev2/56-2/`.

Vérifie toute affirmation « absent/présent » par `grep -nF`. Rapport : findings (R1-n, sévérité, lentille,
`fichier:ligne`, constat, extrait lu, correctif, production ou non), axes exercés et non exercés, décompte C/H/M/L.
