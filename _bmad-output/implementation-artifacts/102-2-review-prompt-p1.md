# 102-2 — prompt de la revue de code P1 (Opus, complète)

Revue adversariale, contexte frais, **lecture seule**. Interdits : `git commit`, `git push`, `git stash`, `scripts/prepare-release.sh`, `scripts/recette-montee.sh`, tout script mutant, toute écriture sur GitHub, tout redémarrage du conteneur MariaDB. Le seul fichier que tu écris : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-2/review-p1.md`. Tu peux lancer `cargo nextest run -E 'binary(...)'` et `npx vitest run <fichier>` sous `scripts/mem-guard.sh`.

Worktree : `/home/gcorbaz/devel/kesh-102-2`, branche `story/102-2-messages-comptable-facturation` ; diff : `git diff origin/epic/102-correctifs-0261...HEAD`. Fiche : `_bmad-output/implementation-artifacts/102-2-messages-comptable-facturation.md` (#1924). Lis `CLAUDE.md`.

Axes :
1. Chaque AC et chaque tâche cochée tiennent au code ; tests rouges avant correctif réellement discriminants (mutations M1-M4, `kesh-gate-logs/e102/102-2/mutations.log`).
2. Les six messages : exacts aux quatre locales (FR/DE/IT/EN, registre de chaque catalogue), replis `errors.rs` et frontend cohérents, aucune clé orpheline, garde G9.
3. **Manuel** (`docs/manual/`) : chaque règle visible des six refus y figure (marqueurs R1205 à R1209), vraie au code ; PDF aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (le PDF n'est pas régénéré : dis-le).
4. Captures de la recette (`kesh-gate-logs/e102/102-2/captures/`) : chaque état touché ; l'état non atteint (liste des propositions de rapprochement) est-il un trou de preuve ?
5. Grep du symptôme : anciens messages techniques encore présents ailleurs (code, i18n, manuels, tests).
6. `sprint-status.yaml` et Change Log.

Rapport : findings CRITICAL/HIGH/MEDIUM/LOW avec preuve (fichier:ligne). Tout CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`. Termine par la liste des **axes exercés et non exercés**.
