# Revue de code P1 de la story 53-5 (story de solde de l'Epic 53 : #1653, #1656, #1657) — prompt

Tu fais la **passe P1 de revue de code** de la story 53-5, dans le worktree `/home/gcorbaz/devel/kesh-53-5`, branche
`story/53-5-solde-dette-epic` (workflow `bmad-code-review` : `.claude/skills/bmad-code-review/`, couches Blind Hunter,
Edge Case Hunter, Acceptance Auditor). Contexte frais. Lis `CLAUDE.md`, `docs/agents-orchestration.md` § 6, la fiche
`_bmad-output/implementation-artifacts/53-5-solde-dette-epic.md` (dérogation du Project Lead sur le lot) et le diff
`git diff 4ac401e36...e235b3b00` (dernier commit de code `e235b3b00`). Journaux des mutations :
`/home/gcorbaz/devel/kesh-gate-logs/e53/s535/mutations/` ; journaux des gates dans le dossier parent.

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification du dépôt, aucun commit, aucun push, aucune commande `gh`
qui écrit, aucun `scripts/prepare-release.sh` ni script mutant, aucun build, test, `npm`, `cargo`, `docker`.

## Axes (tous à exercer, et à déclarer exercés ou non)

1. Conformité à la fiche : chaque AC, chaque mutation M1 à M4 et son journal (le test cité rougit-il vraiment ?).
2. #1653 : le test de Ctrl+S prouve-t-il `defaultPrevented` sans être vrai par construction ?
3. #1656 : le doc-comment dit-il vrai pour **chaque** geste (create, update, apply_groups, archive_guarded, reactivate) ? Aucune ligne de code changée dans `kesh-db` hors `///` ?
4. #1657 : la garde de niveau est-elle vraie par construction ? ses limites (1) à (7) sont-elles écrites et justes ? les sondes négatives portent-elles sur le texte réel ?
5. Gates déclarés : chiffres cohérents avec les journaux ; « exception `kesh-db` » respectée.
6. Manuel : `docs/manual/` contre le code, **PDF compris**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) — rien de visible ne devrait changer, le confirmer.
7. Qualité : DRY, doc-comments, messages de commit (`refs`, aucun mot-clé de fermeture).

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e53/s535/53-5-revue-p1.md` : findings numérotés avec sévérité et preuve ; décompte ;
axes exercés et non exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.
