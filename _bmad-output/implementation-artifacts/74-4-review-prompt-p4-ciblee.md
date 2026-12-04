# Prompt — revue de code P4 de la story 74-4, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation de la P2** de la story 74-4 (bulle d'information « i » d'un compte ; Kesh, comptabilité suisse, SvelteKit 5,
`bits-ui` 2.16.5, Rust/Axum). Une seule lentille, contexte frais, rapport en français.

## Ce que tu lis

Worktree `<worktree>` (donné par ton prompt d'appel).

1. **Le commit ciblé** : `git -C <worktree> show 5adbc7896` (remédiation de la P3). Il touche :
   `frontend/src/lib/features/reports/AccountInfo.svelte` (filtre `tabbables` : `:disabled` au lieu de
   `fieldset[disabled]` ; repli du focus par `contains`), `AccountInfo.test.ts` (aide `tabHorsDeLaBulle`, trois tests
   neufs). Les fiches suivent dans le commit de compte rendu qui le suit.
2. Pour le contexte seulement : `AccountInfo.svelte` en entier à la tête, la source de `bits-ui` sous
   `<worktree>/frontend/node_modules/bits-ui/dist/bits/` si une question d'ordre d'événements le demande, et celle de
   jsdom (`<worktree>/frontend/node_modules/jsdom/`) pour savoir ce que les tests y mesurent réellement (`:disabled`
   d'un `fieldset`, `focus()` d'un élément, `checkVisibility`).
3. Le rapport P3 `$GATE_LOGS/revue/744-review-p3-T.md` (après ta propre lecture) et les journaux
   `$GATE_LOGS/revue/mut-front-p3.out`, `mut-front-p3/`, `vitest-cible-p3.log` ; le script `$GATE_LOGS/mut-front-p3.sh`
   (à lire). Le Change Log P3 de la fiche `74-4a-bulle-compte-donnees-et-rapports.md`.

## Axes

1. **Régression du correctif** : `el.matches(':disabled')` peut-il écarter un élément tabulable ou en garder un qui ne
   l'est pas (`<a>` dans un `fieldset` désactivé, `<legend>`, élément à `tabindex` dans un `fieldset` désactivé, élément
   personnalisé) ? Le filtre s'applique aussi aux liens **de la bulle** : un changement de comportement ?
   `cible?.contains(document.activeElement)` : `activeElement` nul, cible détachée du document, cible = la « i » ?
2. **Les trois tests neufs** peuvent-ils rougir sur ce qu'ils annoncent, et pour la bonne raison (lis les journaux de
   M20 à M22 : quel test rougit, sur quelle assertion) ? L'aide `tabHorsDeLaBulle` nettoie-t-elle le document (fuite
   d'éléments ou de composants montés entre les tests, `render` sans démontage, ordre des tests) ? Le test « lien
   d'un `fieldset` désactivé » dépend-il d'un comportement de jsdom différent de celui des navigateurs ?
3. **Le compte rendu P3** (Change Log de la fiche 74-4a) : décomptes et journaux cités exacts ? Recompte depuis les
   journaux.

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

Rapport unique : `$GATE_LOGS/revue/744-review-p4-T.md`. Il commence par le décompte `C/H/M/L`, puis les findings, puis
**la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette liste ne compte pas.
