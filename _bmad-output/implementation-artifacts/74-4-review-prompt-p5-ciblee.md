# Prompt — revue de code P5 de la story 74-4, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation de la P2** de la story 74-4 (bulle d'information « i » d'un compte ; Kesh, comptabilité suisse, SvelteKit 5,
`bits-ui` 2.16.5, Rust/Axum). Une seule lentille, contexte frais, rapport en français.

## Ce que tu lis

Worktree `<worktree>` (donné par ton prompt d'appel).

1. **Le commit ciblé** : `git -C <worktree> show 9f6992605` (lot des LOW de la P4, test seul :
   `frontend/src/lib/features/reports/AccountInfo.test.ts` — aide `tabHorsDeLaBulle` en `try/finally` avec `unmount`,
   test du `fieldset` désactivé scindé en deux).
2. Pour le contexte : `AccountInfo.svelte` et `AccountInfo.test.ts` en entier à la tête.
3. Le rapport P4 `$GATE_LOGS/revue/744-review-p4-T.md` (après ta propre lecture), les journaux
   `$GATE_LOGS/revue/mut-front-p4.out`, `mut-front-p4/`, `vitest-cible-p4.log`, le script `$GATE_LOGS/mut-front-p4.sh`
   (à lire), et l'entrée P4 du Change Log de la fiche `74-4a-bulle-compte-donnees-et-rapports.md`.

## Axes

1. **Le `try/finally`** : un `return` dans le `try` suivi d'un `unmount()` dans le `finally` — l'élément rendu
   (`document.activeElement` lu avant) reste-t-il exploitable par les tests appelants (attribut lu sur un élément
   détaché) ? `unmount` puis `host.remove()` : double nettoyage, erreur possible, nettoyage automatique de
   `@testing-library/svelte` après le test qui démonterait une seconde fois ?
2. **Les deux tests scindés** rougissent-ils chacun sur sa mutation (journaux M20, M23 : quel test, quelle assertion) ?
   Un test peut-il dépendre de l'ordre d'exécution (éléments laissés par un test précédent) ?
3. **Le compte rendu P4** du Change Log : exact, recompté depuis les journaux ?

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. **Aucun fichier temporaire** ;
  **aucune redirection** (`>`, `>>`, `tee`, `2>`, `&>`, `> /dev/null` compris).
- Aucun `rm`, `kill`, `pkill`, `killall` ; aucun `git` qui écrit.
- **Rien qui compile ou exécute** : ni `python3`, `perl`, `node`, `npm`, `npx`, `bash -c`, `sh -c`, `jq`, `cargo`,
  `docker`, `mariadb`, `curl`, `make`, `latexmk`, `pdftotext`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun
  script du dépôt ou de `$GATE_LOGS` (ils se **lisent**). Aucune commande `gh`, aucun accès réseau.
- Permis : `git diff`, `git show`, `git log`, `git grep`, `/usr/bin/grep`, `sed -n`, `awk` (sans redirection),
  `cat`, `ls`, `find` (sans `-exec`/`-delete`), `wc`, `sort`, `uniq`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL / HIGH / MEDIUM / LOW comme à la P1 (`74-4-review-prompt-p1.md`, § *Sévérité*). Pour chaque finding :
identifiant (`T1`…), sévérité, fichier et ligne, preuve copiée, scénario, correctif, dans ou hors périmètre.

Rapport unique : `$GATE_LOGS/revue/744-review-p5-T.md`. Il commence par le décompte `C/H/M/L`, puis les findings, puis
**la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette liste ne compte pas.
