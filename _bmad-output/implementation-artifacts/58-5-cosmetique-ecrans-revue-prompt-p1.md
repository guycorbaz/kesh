# Revue de code P1 de la story 58-5 (cosmétique des écrans, Epic 65) — prompt

Passe **P1 de revue de code**, worktree `/home/gcorbaz/devel/kesh-58-5`, branche `story/58-5-cosmetique-ecrans` (workflow
`bmad-code-review`, couches Blind Hunter, Edge Case Hunter, Acceptance Auditor). Contexte frais. Lis `CLAUDE.md`,
`docs/agents-orchestration.md` § 6, `/home/gcorbaz/devel/kesh-gate-logs/e65/e65-commun.md`, la fiche
`_bmad-output/implementation-artifacts/58-5-cosmetique-ecrans.md` (neuf issues ; #996 sortie) et le diff
`git diff 287deea33...9ddf55a16`. Mutations : `/home/gcorbaz/devel/kesh-gate-logs/e65/58-5/mutations/` ; captures avant/après :
`…/e65/58-5/captures/` (à lire) ; gate : `/home/gcorbaz/devel/kesh-gate-logs/idefix/20261128-163324-story_58-5-cosmetique-ecrans-tout/`.

Interdits : lecture seule, tu n'écris que ton rapport ; aucun commit, push, `gh` qui écrit, script mutant, build, test.

Axes (déclarer exercés et non exercés) : (1) conformité de chaque AC et de sa mutation ; (2) tests vrais par construction ? (le
helper neuf `colonnes-espacees.test-helper.ts`, l'AC10 mesuré autrement que la fiche, les ratios calculés hors `contrast.ts`) ;
(3) les captures montrent-elles chaque état corrigé, et l'avant le défaut ? (4) sites non résolus du même défaut dans les fichiers
touchés — dont la colonne Montant de la réconciliation qui passe à la ligne à 1280 px (relevée par l'agent) : à corriger dans la
story si c'est le même fichier et le même genre ; (5) manuel `docs/manual/` contre le code, PDF compris, aplati avant de greper
(`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) — « Proposition » à `user-manual.tex:3893` ; (6) gates contre leurs journaux,
commits (`refs`, aucun mot-clé de fermeture).

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e65/58-5/58-5-revue-p1.md` (findings, sévérité, preuve ; décompte ; axes). Réponds
par le décompte et les findings au-dessus de LOW.
