# Revue de code P1 de la story 58-6 (tests frontend de la réconciliation, Epic 65) — prompt

Tu fais la **passe P1 de revue de code** de la story 58-6, dans le worktree `/home/gcorbaz/devel/kesh-58-6`, branche
`story/58-6-tests-frontend-reconciliation` (workflow `bmad-code-review` : `.claude/skills/bmad-code-review/`, couches Blind
Hunter, Edge Case Hunter, Acceptance Auditor). Contexte frais. Lis `CLAUDE.md`, `docs/agents-orchestration.md` § 6,
`/home/gcorbaz/devel/kesh-gate-logs/e65/e65-commun.md`, la fiche
`_bmad-output/implementation-artifacts/58-6-tests-frontend-reconciliation.md` et le diff `git diff 287deea33...d595d3fe6`
(dernier commit de code `d595d3fe6`). Mutations : `/home/gcorbaz/devel/kesh-gate-logs/e65/58-6/mutations/` (index
`LISEZMOI-mutations.md`) ; gate distant : `/home/gcorbaz/devel/kesh-gate-logs/idefix/20261128-154831-story_58-6-tests-frontend-reconciliation-tout/`.

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification du dépôt, aucun commit, aucun push, aucune commande `gh`
qui écrit, aucun `scripts/prepare-release.sh` ni script mutant, aucun build, test, `npm`, `cargo`, `docker`.

## Axes (tous à exercer, et à déclarer exercés ou non)

1. Conformité à la fiche : chaque AC (AC1 à AC20) et sa mutation ; le journal prouve-t-il le rouge du test cité ? AC8 (mutation de repli acceptée), mutant équivalent d'AC5.
2. Tests vrais par construction : un test renforcé pourrait-il passer sur le code d'avant ou sur un code faux ? vrais clics, motifs bornés, `cliquerHors` sans boucle de clics.
3. #1088 : le retrait de la garde de `confirmGesture` est-il sûr (seul code de production touché) ? doc-comment juste ?
4. Sites non résolus : `dispatchEvent('mousedown')` et `toContainText('1')` restants dans le dépôt, hors des issues #1780 et #1781.
5. Écarts déclarés : le script Python de remplacement sur `ManualMatchModal.test.ts` — relis ce diff ligne à ligne pour une altération accidentelle.
6. Manuel : `docs/manual/` contre le code, **PDF compris**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) — rien de visible ne devrait changer, le confirmer.
7. Gates déclarés contre leurs journaux ; messages de commit (`refs`, aucun mot-clé de fermeture).

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e65/58-6/58-6-revue-p1.md` : findings numérotés avec sévérité et preuve ; décompte ;
axes exercés et non exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.
