# 98-6 — revue de code P2 ciblée (Sonnet, contexte frais)

Story 98-6 de Kesh (champ de date au format suisse, #1978). Worktree `/home/gcorbaz/devel/kesh-98-6`. Lis `CLAUDE.md` § Review Iteration Rule, puis la fiche `_bmad-output/implementation-artifacts/98-6-champ-de-date-suisse.md` (dernière entrée du Change Log).

**Le seul commit à relire est `e53d8ae28`** (remédiation des huit LOW de la P1) ; diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/diff-rem-P1-e53d8ae28.diff` ; rapport de la P1 : `review-P1.md` dans le même dossier, à lire APRÈS le diff.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Lentille unique : chaque correction du lot est juste et ne casse rien

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. `frontend/src/routes/(app)/invoices/+page.svelte` (seul code de production) : `left-0 w-full break-words` à la place de `whitespace-nowrap` ; le message reste lié au champ (`aria-describedby`), ne recouvre ni la liste ni un autre contrôle, ne décale rien quand il apparaît ; captures à 1024 et 1280 px (`captures/`).
2. Tests : `findAllByTestId` ne rend pas un test vrai par construction ; le clic sur « Suivant » avec 21 factures prouve le gel de la page ; M21 isolée fait rougir exactement les tests annoncés (journal `mutations-1.log`).
3. Manuel `facturation.tex` (R475) : les règles ajoutées sont exactes au code de `lireDateSuisse` ; cohérentes avec l'autre chapitre.
4. Fiche : M21, M14, tâches cochées, `TOTAL_FICHIERS` cohérents avec le code.
5. `avant-apres.html` : aucune image cassée.

Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/review-P2-ciblee.md`. Réponse finale : le bilan en cinq lignes.
