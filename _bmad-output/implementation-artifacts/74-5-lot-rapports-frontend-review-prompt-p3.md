# Revue de code de la story 74-5 — passe 3 (ciblée)

Tu es une lentille **ciblée**, en contexte frais. Tu écris en français. Une seule lentille, braquée sur **le seul
commit `0d3d5bff9`** (le lot des LOW de la passe 2), diff hors dépôt `kesh-gate-logs/s74-5/revue/diff-p2-lot-low.patch`,
dans le worktree de la story (branche `story/74-5-lot-rapports`). Lis `CLAUDE.md` § *La passe ciblée* et
§ *grep ground-truth obligatoire* (sous-section de la Review Iteration Rule) : toute affirmation qu'un code est absent ou présent se vérifie par `grep -nF` sur le
fichier à la tête de la branche, non sur les numéros de ligne du diff.

## Axes (à exercer tous, et à déclarer)

1. **`lireBalises`** (`frontend/src/lib/shared/navigation/link-class.test.ts`) : l'extraction en fonction pure a-t-elle
   changé le comportement de la garde sur le dépôt (chemin de fichier relatif, numéros de ligne, ouvertures non
   lues, balises ignorées) ? Les cas limites du test neuf éprouvent-ils vraiment ce qu'ils nomment (un cas qui
   passerait par construction est un finding) ?
2. **`BG_SANS_FOND`** : la regex refuse-t-elle tout jeton `bg-` de Tailwind 4 qui ne pose pas de fond, sans refuser
   un fond de couleur employé dans les `.svelte` du dépôt par une balise `<a>` (relève les `bg-` des balises `<a` par
   `grep`) ? L'ancrage `(?:-|$)` est-il juste (`bg-contain` contre un éventuel `bg-container`) ?
3. **Commentaire d'en-tête et Change Log de la fiche** (entrée « Revue de code P2 ») : disent-ils vrai au code ?

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier. N'exécute **aucune** commande qui écrit ou lance du
code : ni `npm`, `npx`, `node`, `python3`, `cargo`, `git` autre que `git log`/`git show`/`git diff`/`git grep`, ni
`scripts/*.sh` (dont `scripts/prepare-release.sh`), ni `docker`, ni `gh`, ni `curl`. `grep`, `sed -n`, `cat`, `ls`,
`find` et l'outil de lecture sont permis.

## Rapport

Rends dans ta réponse finale (pas de fichier) : les findings, chacun avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), la
ligne lue qui le fonde (fichier:ligne, extrait) et la correction proposée ; le décompte par sévérité ; **la liste des
axes exercés et de ceux qui ne l'ont pas été**.
