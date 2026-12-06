# Prompt — revue de code P6 de la story 80-1a, passe ciblée, une lentille : « ce que la fiche dit des gates »

Passe ciblée (`CLAUDE.md` § *La passe ciblée*), contexte frais, rapport en français. Les passes P3, P4 et P5 ont chacune
trouvé une affirmation inexacte sur les gates dans la fiche de la story 80-1a (fiche de bail, côté serveur ; Kesh). Le
dernier commit (`83f059f97`) les a relevées d'un coup. **Ta lentille unique : toute affirmation de la fiche sur un
contrôle exécuté** (gate, test, clippy, fmt, mutation, E2E, décompte de tests), dans **toute la fiche**, et non le seul
commit.

## Ce que tu lis

1. La fiche `/home/gcorbaz/devel/kesh-80-1a/_bmad-output/implementation-artifacts/80-1a-fiche-de-bail.md`, sections
   *Tâches*, *Dev Agent Record* (Debug Log References, Completion Notes) et l'**entrée la plus récente** du Change Log.
   Les entrées passées du Change Log sont de l'historique daté : ne les juge pas.
2. Le commit : `git -C /home/gcorbaz/devel/kesh-80-1a show 83f059f97`.
3. Les journaux de `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/` (tous ceux que la fiche cite).
4. Les rapports P3 à P5 (`revue-P3-ciblee.md`, `revue-P4-ciblee.md`, `revue-P5-ciblee.md`), **après** ta propre lecture.

## Axes

1. Chaque affirmation de contrôle exécuté se lit-elle **telle quelle** dans le journal cité (nombre, résultat, code de
   sortie, commit couvert) ? Recompte depuis les journaux.
2. La fiche affirme-t-elle quelque part qu'un gate complet, un E2E ou les gates du frontend ont tourné ou sont verts sur
   cette story ? (Attendu : aucun n'a abouti, ils se jouent sur la tête finale.)
3. Une case de tâche cochée affirme-t-elle un contrôle qui n'a pas tourné ?

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucune redirection.
- Aucun `git` qui écrit ; rien qui compile ou exécute (`cargo`, `node`, `python3`, `bash -c`, `sed -i`, scripts du dépôt,
  **`scripts/prepare-release.sh`**) ; aucune commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `sort`, `uniq`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Rapport

MEDIUM pour une affirmation fausse sur un contrôle, LOW pour une imprécision qui n'induit pas en erreur. Rapport unique :
`/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P6-ciblee.md`, qui commence par le décompte `C/H/M/L`, puis les
findings (identifiant, sévérité, ligne, preuve copiée, correctif), puis **la liste des axes exercés et de ceux qui ne
l'ont pas été**.
