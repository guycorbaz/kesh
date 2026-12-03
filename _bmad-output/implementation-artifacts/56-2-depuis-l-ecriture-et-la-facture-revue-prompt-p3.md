# Story 56-2 — revue de code P3 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-2/rapport-p<N>.md`.

Objet : **la seule remédiation de la P2** (`$GATE_LOGS/s56-dev2/revue-56-2/rapport-p2.md`, 0/0/0/2), commits
`35de61c60` (test) et `b1ec802df` (code), lus en un seul diff (`git diff 6dbaff53b b1ec802df`).
- R2-1 : `isChoice` (`return-scroll.svelte.ts`) exclut `pointerType === 'touch'`. Un `pointerdown` tactile pendant la
  grâce est-il ignoré, et après elle arrête-t-il l'attente ? Un stylet (`pen`), une souris, un `MouseEvent` sans
  `pointerType` (jsdom) restent-ils des choix ? Le test neuf rougit-il sans le correctif ?
- R2-2 : `NO_ACCOUNT_LABEL` exporté d'`account-label.ts`, utilisé par les deux fonctions de libellé et par
  `invoices/[id]/+page.svelte` ; reste-t-il un tiret recopié en dur comparé à un libellé (`grep -rnF "'—'"`) ? Le
  comportement des libellés est-il inchangé ?
Vérifie toute affirmation « absent/présent » par `grep -nF`.

Rapport : findings (R3-n, sévérité, `fichier:ligne`, constat, extrait lu, correctif, touche-t-il la production), axes
exercés et non exercés, décompte C/H/M/L.
