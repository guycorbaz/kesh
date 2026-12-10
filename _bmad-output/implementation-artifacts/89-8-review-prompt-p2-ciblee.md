# Prompt — revue de code P2 de la story 89-8, passe ciblée, une lentille

Passe **ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), contexte frais, une seule lentille, sur **la seule
remédiation de la P1** de la story 89-8 de Kesh (comptabilité suisse ; SvelteKit 5). La story corrige le P1 #1938 : champ de
compte en lecture seule et enregistrement refusé tant que la liste des comptes n'est pas chargée. Rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-89-8`.

1. `git show 226ab9a73` (code, tests, manuel) et `git show ccb2475d5` (fiche).
2. Pour le contexte seulement : les fichiers touchés par ces commits, en entier si besoin, et leurs sorties dans
   `/home/gcorbaz/devel/kesh-gate-logs/e89/89-8/` (`mutations-p1/`, `e2e-sur-main-p1.txt`, captures 12, 13 et 15).
3. Le rapport P1, `/home/gcorbaz/devel/kesh-gate-logs/e89/89-8/revue-P1.md`, **après** ta propre lecture.

## Lentille : le correctif dit-il vrai, et ne casse-t-il rien ?

1. `canInsert` de `VatPurchaseAssistant.svelte` : la condition neuve bloque-t-elle un cas légitime ? Se lève-t-elle après un
   « Réessayer » réussi ? Le texte du manuel décrit-il exactement ce comportement ?
2. Les changements annoncés comme de pure forme (accolades, indentation, commentaires) ne changent-ils aucun comportement ?
3. Les tests neufs peuvent-ils rougir sur ce qu'ils annoncent ? Les sorties des mutations le montrent-elles ? Le scénario 3
   rougit-il sur `main` parce que « 3200 » est accepté ?
4. Manuel (`.tex`) contre code : les phrases ajoutées et celle qui est retirée.
5. La fiche : Change Log, décomptes, affirmations rectifiées.

## Interdits absolus

Lecture seule, hormis ton rapport. Aucun fichier temporaire, aucune redirection. Aucun `rm`, `kill` ; aucun `git` qui écrit ;
aucune commande `gh`, aucun réseau. Rien qui compile ou exécute (`cargo`, `node`, `npm`, `npx`, `python3`, `docker`, `make`,
`curl`, `bash -c`, `sed -i`), ni **`scripts/prepare-release.sh`**, ni aucun script. Permis : `git show`, `git diff`, `git log`,
`git grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`, et l'outil Read pour les captures. Toute affirmation de présence ou d'absence
s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (un mauvais compte peut partir), HIGH (comportement faux visible, enregistrement légitime bloqué, promesse fausse du
manuel), MEDIUM (comportement faux sans effet sur les comptes, test qui ne prouve pas ce qu'il dit), LOW (texte, style, angle
mort mineur). Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e89/89-8/revue-P2-ciblee.md` : décompte `C/H/M/L`, findings
(fichier, ligne, preuve, scénario, correctif), puis **axes exercés et non exercés**. Un « 0 finding » sans cette liste ne
compte pas.
