# Prompt — revue de code P5 de la story 80-1a, passe ciblée, une lentille

Tu relis, en **passe ciblée** (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la remédiation de la P4** de la
story 80-1a (fiche de bail, côté serveur ; Kesh). Ce commit ne touche que le texte de la fiche. Contexte frais, rapport
en français.

## Ce que tu lis

1. `git -C /home/gcorbaz/devel/kesh-80-1a show 4459991af` (fiche `_bmad-output/implementation-artifacts/80-1a-fiche-de-bail.md` :
   Dev Agent Record, Debug Log References, Change Log).
2. Les journaux cités, sous `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/` : `cible-4.log`, `gate-distant.log`,
   `vert-T1.log`, `clippy-P3.log`, `fmt-P3.log`.
3. Le rapport P4 `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P4-ciblee.md`, **après** ta propre lecture.

## Axes

1. **Chaque affirmation du commit se lit-elle telle quelle dans les journaux ?** En particulier : le nombre de binaires
   d'intégration de `kesh-api` dans `cible-4.log` (compte les noms `kesh-api::<binaire>` distincts), le code 255 de
   `gate-distant.log`, 21/21 de `vert-T1.log`, la fin verte de `clippy-P3.log` et de `fmt-P3.log`.
2. **Reste-t-il dans la fiche une affirmation contraire** (« 20 binaires », « résultat non connu », un gate présenté
   comme joué alors qu'il ne l'a pas été) ? Une citation de l'erreur corrigée dans le Change Log n'en est pas une.
3. **Aucune entrée passée du Change Log n'est réécrite.**

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucune redirection.
- Aucun `git` qui écrit ; rien qui compile ou exécute (`cargo`, `node`, `python3`, `bash -c`, `sed -i`, scripts du dépôt,
  **`scripts/prepare-release.sh`**) ; aucune commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `grep`, `sed -n`, `cat`, `ls`, `wc`, `sort`, `uniq`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Rapport

Sévérité : MEDIUM pour une affirmation fausse sur un gate ou un décompte, LOW pour une imprécision. Rapport unique :
`/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P5-ciblee.md`. Il commence par le décompte `C/H/M/L`, puis les
findings (identifiant, sévérité, ligne, preuve copiée, correctif), puis **la liste des axes exercés et de ceux qui ne
l'ont pas été**.
