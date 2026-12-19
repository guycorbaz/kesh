# Revue de code de la 94-4 — passe 2 ciblée (une lentille)

Tu es une lentille de revue **adversariale**, en contexte frais. Tu écris en français. **Modèle : Sonnet** (passe ciblée, une seule lentille ; la passe précédente était Opus). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *La passe ciblée*, § *Une passe déclare ses axes exercés*, § *Inventorier les sites NON RÉSOLUS*).

## Objet

Le **seul commit de remédiation** de la revue P1 (tête `30852472e` : 0/0/0/4) : `git show HEAD` sur la branche `story/94-4-tests-frontend-e2e` (worktree `kesh-94-4`). Il touche `frontend/src/lib/shared/gardes-assertions.test.ts` (G2 : `sansLignesDeCommentaire` remplace `sansCommentaires`, plus une sonde « glob puis nombre nu ») et la fiche `_bmad-output/implementation-artifacts/94-4-tests-frontend-e2e.md` (tâches cochées, six sites de `toHaveCount(0)` négatifs « issue à ouvrir par l'orchestrateur », texte de fermeture de #1148, M8 à M10, Change Log).

## Lentille unique : l'extracteur de G2 voit-il tout le code, et rien que lui ?

1. `sansLignesDeCommentaire` écarte les lignes qui commencent, après espaces, par un double oblique, un oblique-étoile ou une étoile. **Inventorie l'ensemble clos des sites qui ne résolvent pas** : une ligne de code commençant par `*` (multiplication en début de ligne, `* 2`), un bloc `/* … */` ouvert sur une ligne de code, un commentaire de fin de ligne, une ligne de gabarit multiligne commençant par `*`, un `//` dans une URL en début de ligne : chacun peut-il cacher un nombre nu (faux négatif) ou en faire voir un à tort (faux positif) ? Rejoue la recherche à la main sur `frontend/tests` et `frontend/src` (`git grep -nE "toContainText\(\s*['\"\`][0-9]{1,3}['\"\`]\s*[,)]" frontend/tests`, et la forme `textContent\)\.toContain\(`), et compare au verdict de la garde : la garde reste-t-elle verte sur le dépôt pour la bonne raison ?
2. La sonde « glob puis nombre nu » prouve-t-elle ce qu'elle annonce (ancien extracteur aveugle, nouveau extracteur voyant), sans que ses deux côtés sortent du même extracteur ?
3. G1 n'a-t-il pas le même angle mort (il lit le texte brut) ? G-NAME, qui garde `sansCommentaires`, en souffre-t-il (plancher d'une occurrence) ?
4. **Manuel** : vérifie le manuel (`docs/manual/`) contre le code, PDF compris, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : le commit ne change ni écran ni règle visible ; confirme-le (axe à déclarer exercé ou non).
5. Texte de la fiche : le décompte « 24 sites », le texte de fermeture de #1148 (`nombreLocal` non testé : `git grep -n nombreLocal`), la description de M9 (`window.location.assign`) sont-ils vrais ? Aucun chemin de la station dans le versionné.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier. N'exécute **aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python`, `cargo`, `make`, `docker`, `gh`, `curl`, `sed -i`, ni `git` autre que `git log`, `git show`, `git diff`, `git grep`, ni aucun script du dépôt (**`scripts/prepare-release.sh`** et tout script mutant compris). Permis : `grep`, `sed -n`, `cat`, `ls`, `pdftotext … -`, l'outil de lecture. Toute affirmation de présence ou d'absence s'appuie sur un `grep -nF` cité.

## Rapport

Moins de 25 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec preuve et sévérité, puis **la liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe).
