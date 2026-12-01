# Story 56-3 — revue de code P2 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-3/rapport-p<N>.md`.

Objet : **la seule remédiation de la P1** (`$GATE_LOGS/s56-dev2/revue-56-3/rapport-p1.md`, 0/0/0/5), commits
`1a89bc5a3` (tests) et `28b0c1514` (code), lus par `git show`. Les fichiers non commités de la copie de travail et le
commit `97ddd1488` (56-5) ne sont pas l'objet.
- R1-1 : `CancelReconciliationDialog.svelte` appelle `getJournalEntry` directement ; la simulation du test rend une
  promesse. Une lecture en échec, en attente, ou un dialogue refermé pendant la lecture restent-ils justes ? Un autre
  test qui monte ce dialogue sans simuler l'API peut-il lever ?
- R1-2 : `leaveWithoutSaving` désarme `bypassNext` après le `goto` (`finally`) et avale son rejet. L'exemption sert-elle
  toujours à la navigation que le `goto` déclenche (rappels de SvelteKit appelés avant la première attente de
  `goto` — vérifie dans `node_modules/@sveltejs/kit/src/runtime/client/client.js`) ? Les cas `history.go` et lien
  externe sont-ils changés ? Les tests réécrits simulent-ils fidèlement le `goto` réel ?
- R1-3 : l'assertion E2E du focus rendu au lien après *Rester* (`account-links.spec.ts`) est-elle juste et stable ?
- R1-4 : `restore` du snapshot de `bank-accounts/+page.svelte` ne relit plus à bascules inchangées. L'ordre montage /
  restore de SvelteKit rend-il ce raccourci sûr (la lecture du montage part-elle avec les bascules par défaut) ?
Vérifie toute affirmation « absent/présent » par `grep -nF`.

Rapport : findings (R2-n, sévérité, `fichier:ligne`, constat, extrait lu, correctif, touche-t-il la production), axes
exercés et non exercés, décompte C/H/M/L.
