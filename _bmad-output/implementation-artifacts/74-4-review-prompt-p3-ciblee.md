# Prompt — revue de code P3 de la story 74-4, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation de la P2** de la story 74-4 (bulle d'information « i » d'un compte ; Kesh, comptabilité suisse, SvelteKit 5,
`bits-ui` 2.16.5, Rust/Axum). Une seule lentille, contexte frais, rapport en français.

## Ce que tu lis

Worktree `<worktree>` (donné par ton prompt d'appel).

1. **Le commit ciblé** : `git -C <worktree> show e0c174d13` (lot des LOW de la P2 et un MEDIUM de procédure). Il
   touche : `frontend/src/lib/features/reports/AccountInfo.svelte` (sélection des éléments tabulables — `hidden`, `inert`,
   `fieldset[disabled]`, `checkVisibility` —, « i » introuvable, cible qui refuse le focus), `AccountInfo.test.ts`
   (champ masqué, focus entrant), `crates/kesh-api/tests/account_summary_e2e.rs` (quatre décimales),
   `docs/manual/fr/user-manual.tex` (phrase sur le solde depuis le début de l'exercice),
   `frontend/src/lib/shared/i18n-keys.test.ts` (commentaire), les fiches et le registre.
2. Pour le contexte seulement : `AccountInfo.svelte` en entier à la tête, la source de `bits-ui` sous
   `<worktree>/frontend/node_modules/bits-ui/dist/` (`bits/popover/`, `bits/utilities/focus-scope/`,
   `bits/utilities/dismissible-layer/`, `bits/utilities/escape-layer/`) si une question d'ordre d'événements le demande,
   `lib.dom.d.ts` de `<worktree>/frontend/node_modules/typescript/lib/` pour `checkVisibility`.
3. Les rapports P2 sous `$GATE_LOGS/revue/744-review-p2-*.md` (après ta propre lecture) et les journaux
   `$GATE_LOGS/revue/mut-front-p2.out`, `vitest-cible-p2.log`, `cible-p2.log`, `latexmk-p2.log`.

## Axes

1. **Régression du correctif** : le nouveau filtre de `tabbables` peut-il écarter un élément réellement tabulable
   (élément visible dont `checkVisibility` rend faux à tort — `content-visibility`, élément dans un `<details>` fermé,
   élément d'opacité nulle) ou garder un élément non tabulable ? Le filtre s'applique **aussi** à la liste des
   éléments **dans** la bulle (`inside`) : une bulle dont un lien serait jugé invisible fermerait-elle trop tôt ?
   `checkVisibility` absent (jsdom, vieux navigateur) : comportement ?
2. **Retour du focus** : la nouvelle branche de `onCloseAutoFocus` (`cible !== button && document.activeElement !==
   cible` → `button.focus()`) est-elle juste dans tous les cas — *Tab* normal, *Maj+Tab*, *Échap*, lien suivi, clic à
   côté (`closedOutside`) ? Un `focus()` synchrone suivi d'une lecture de `document.activeElement` est-il fiable
   (focus différé, `onfocus` qui redirige, élément dans un `iframe`) ?
3. **Les tests du commit** peuvent-ils rougir sur ce qu'ils annoncent (champ masqué sauté ; focus entrant dans la
   bulle) ? Le test du focus entrant passerait-il sans `bits-ui` (focus déjà dans la bulle pour une autre raison) ?
4. **Textes** : la phrase neuve du manuel est-elle vraie au code (`account_summary.rs`, période depuis le début de
   l'exercice) ? Les retouches des fiches et du registre (C-744-24, D4 ter, AC-4 de la 74-4b, exemple du contrat)
   disent-elles ce que fait le code ? Le compte rendu P2 du Change Log (décomptes, journaux cités) est-il exact ?
   Recompte depuis les journaux.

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

Rapport unique : `$GATE_LOGS/revue/744-review-p3-T.md`. Il commence par le décompte `C/H/M/L`, puis les findings, puis
**la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette liste ne compte pas.
