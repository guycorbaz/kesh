# 102-3 — prompt de la revue de code P1 (Opus, complète)

Revue adversariale, contexte frais, **lecture seule**. Interdits : `git commit`, `git push`, `git stash`, `scripts/prepare-release.sh`, `scripts/recette-montee.sh`, `sqlx migrate`, tout script mutant, toute écriture sur GitHub, tout redémarrage du conteneur MariaDB. Le seul fichier que tu écris : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-3/review-p1.md`. Tu peux lancer, sous `scripts/mem-guard.sh`, `cargo nextest run -E 'binary(...)'` et `npx vitest run <fichier>` (prévois un délai de plus de 20 minutes pour une compilation).

Worktree : `/home/gcorbaz/devel/kesh-102-3`, branche `story/102-3-reinitialisation-demo-message` ; diff : `git diff origin/epic/102-correctifs-0261...HEAD`. Fiche : `_bmad-output/implementation-artifacts/102-3-reinitialisation-demo-message.md` (#1961). Lis `CLAUDE.md`. Journaux du développement : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-3/` (mutations, captures).

Axes :
1. Chaque AC et chaque tâche cochée tiennent au code ; tests rouges avant correctif réellement discriminants (mutations journalisées).
2. Justesse du code changé (cas limites, erreurs, rôles, i18n des quatre locales, replis).
3. **Manuel** (`docs/manual/`) : chaque règle visible y figure, vraie au code ; PDF aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (PDF non régénéré : dis-le).
4. Captures de la recette : chaque état touché.
5. Grep du symptôme corrigé sur tout le dépôt (code, tests, i18n, manuels, docs).
6. `sprint-status.yaml`, Change Log, Dev Agent Record : n'affirment que ce qui a tourné.

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne). Tout CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`. Termine par la liste des **axes exercés et non exercés**.
