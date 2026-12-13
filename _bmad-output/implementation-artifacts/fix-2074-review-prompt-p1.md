Tu fais la passe P1 de la revue de code de la correction **fix-2074** de Kesh. Le défaut : une recherche contenant « @ » ou « % » rend une erreur 500, parce que MariaDB rejette ces signes en BOOLEAN MODE (issue #2074, P2). La passe est complète et adversariale, en contexte frais. Suis le skill `bmad-code-review`. Écris en français soigné.

- **Worktree** : `/home/gcorbaz/devel/kesh-fix2074`, branche `fix/2074-recherche-arobase`, tête `882e04b40`. Le diff à relire : `git diff origin/main...HEAD`.
- **Fiche** : `_bmad-output/implementation-artifacts/fix-2074-recherche-arobase.md`, validée en 4 passes. Lis son Dev Agent Record et ses écarts déclarés.
- **CLAUDE.md** : lis-le avant de commencer.
- **Prompt de la passe** : avant de commencer, écris ce prompt mot pour mot dans `_bmad-output/implementation-artifacts/fix-2074-review-prompt-p1.md`. Ne le commite pas : l'orchestrateur le fera.

**Axes obligatoires**, chacun déclaré exercé ou non exercé :
1. **L'échappement est-il clos ?** Inventorie tous les `MATCH … AGAINST` du dépôt (`grep -rn "AGAINST" crates/`). Pour chacun, établis qu'il passe par `escape_boolean_ft`, ou qu'il n'est pas atteint par une saisie. Contrôle aussi la liste des 12 signes contre la documentation MariaDB des opérateurs du BOOLEAN MODE. Il reste peut-être d'autres signes : `~`, `<`, `>`, `(`, `)`, `"`, `+`, `-`, `*`. Cherche toute saisie qui rend encore un 500 : un terme fait seulement de signes, des espaces seuls, une chaîne vide après échappement, de l'Unicode.
2. **Le miroir frontend** dit-il exactement la même chose que le backend ?
3. **Les tests prouvent-ils le défaut ?** Les tests par dépôt exécutent-ils la vraie requête ? Les mutations M1 à M9 sont-elles pertinentes ? L'écart AC-5 (factures fournisseur couvertes par la route seule) est-il acceptable ?
4. **Le manuel, PDF compris.** Construis les PDF par `make user` et `make admin` dans `docs/manual`, dans le scratchpad `/tmp/claude-1000/s/771857177986/scratchpad` si possible ; sinon dans le worktree, puis restaure-les par `git checkout`. Aplatis le texte avec `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. Vérifie :
   - que la règle « dès la première lettre » est vraie au code ;
   - que les règles R1250 à R1256 ont des marqueurs uniques (`grep -rn` sur `docs/manual`) ;
   - qu'aucune promesse n'est fausse.
5. **i18n et `docs/api-external.md`** : contrôle les quatre locales.
6. **Sécurité** : l'échappement ne doit ouvrir aucune injection, et un terme ne doit pas pouvoir coûter très cher en requête.

**Interdits** :
- commit et push ;
- `docker restart`, `stop` et `compose` ;
- tout script mutant, pkill et killall ;
- toute écriture hors du prompt ci-dessus, de ton rapport `/home/gcorbaz/devel/kesh-gate-logs/fix2074/review-P1.md` et du scratchpad.

Tu peux lancer `cargo nextest` ciblé sous `scripts/mem-guard.sh`, en avant-plan, sur la base `kesh_fix2074`.

**Rendu** :
- chaque constat classé CRITICAL, HIGH, MEDIUM ou LOW, avec sa preuve (`grep -nF` cité) et une correction proposée ;
- les axes exercés et non exercés ;
- un bilan en 10 lignes.
