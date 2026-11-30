# Revue de code P2 ciblée de la story 66-1a — prompt

Passe **ciblée**, contexte frais, une lentille : **le commit de correction des LOW de la revue P1**, `69abbb9fd`. Worktree
`/home/gcorbaz/devel/kesh-66-1`. Lis le rapport de la P1 (`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1a-revue-p1.md`),
`git show 69abbb9fd`, les journaux `…/dev-66-1a/mutations/M43*` à `M46*`, et le gate
`/home/gcorbaz/devel/kesh-gate-logs/idefix/20261129-014225-story_66-1a-email-essai-backend-tout/`.

Interdits : lecture seule ; aucun commit, push, `gh` qui écrit, build, test, script mutant.

Axes : (1) **L3** — le partage des variables avec `build_invoice_vars` change-t-il l'e-mail des **vraies factures** (même
contenu, mêmes variables, aucune régression) ? la garde rougirait-elle ? (2) L2, L5, L6 : corrects, et les tests prouvent-ils ?
(3) les quatre mutations : diff appliqué, test rouge, restauration ; (4) l'échec `fx-entries.spec.ts:454` rejoué seul vert
(`…/dev-66-1a/rejeu-fx-e2e.log`) : la pollution est-elle plausible (domaine non touché) ? (5) défaut neuf ? Déclare les axes.
Pour toute présence ou absence, copie `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1a-revue-p2-ciblee.md`. Réponds par le décompte, court.
